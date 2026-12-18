use crate::{
    codec::{Detail, put_component, put_entity, put_varint, varint_bytes},
    nearby::{Head, Nearby},
};
use das_entity::{Audience, Entity, World};
use das_math::Fingerprint;
use std::collections::{BTreeMap, VecDeque};

/// What was in a packet is sent again if nothing was heard for a little longer than it usually takes. This many
/// ticks at first, and never less than the least or more than the most.
const FIRST_WAIT: f32 = 12.0;
const LEAST_WAIT: f32 = 6.0;
const MOST_WAIT: f32 = 60.0;
/// Packets we still hope to hear about.
const MOST_WAITING: usize = 256;
/// Room for this many things in a packet from the start. More may still follow.
const MOST_AT_ONCE: usize = 128;

/// What one player knows about one entity.
#[derive(Clone, Copy, Debug, Default)]
struct Known {
    /// The player certainly has every change up to this tick.
    confirmed: u32,
    /// Everything up to this tick has been sent at least once.
    sent: u32,
    /// Which components the player certainly has, as one number. 0 when we cannot be sure.
    shape: u64,
    /// The set of components we last sent, and the first packet of the unbroken run that had that set. Only
    /// a packet from that run can prove what the player has, because a later one may still change it.
    sent_shape: u64,
    run: u32,
    /// One more than the tick up to which the player certainly has the finer numbers of what stands still.
    finer: u32,
    /// When they were last sent, and the first packet that can prove they arrived.
    finer_sent: u32,
    finer_since: u32,
    /// Our knowledge began with this packet. Confirmations of older ones say nothing about now.
    since: u32,
    /// Grows until the entity is sent, so that unimportant things are late but never forgotten.
    waiting: f32,
    /// It should no longer be seen, and the player has yet to confirm that.
    leaving: bool,
    /// We told the player that it is gone.
    dismissed: bool,
}

/// What one player knows about one block of a list.
#[derive(Clone, Copy, Debug, Default)]
struct KnownBlock {
    confirmed: u32,
    sent: u32,
}

struct Packet {
    number: u32,
    tick: u32,
    /// Each with where it was in the list of what is known, which it mostly still is when we hear that it arrived.
    entities: Vec<(Entity, u32, Contents)>,
}

#[derive(Clone, Copy, PartialEq)]
enum Contents {
    ChangesUpTo(u32, u64),
    /// Better numbers for what they have already, as of this tick.
    Finer(u32),
    /// A block of a list, and the tick when it was sent.
    Block(u16, u32, u32),
    Gone,
}

impl KnownBlock {
    fn is_behind(&self, changed: u32, tick: u32, wait: u32) -> bool {
        changed > self.confirmed && (changed > self.sent || tick - self.sent > wait)
    }
}

/// What a packet cost, for the performance tools.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sent {
    pub bytes: usize,
    /// Things, and blocks of their lists.
    pub entities: usize,
    /// Had news, but did not fit. They go first next time.
    pub left_out: usize,
}

/// How far the server is with a player's inputs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Used {
    pub last_input: u32,
    /// Arrived, but for a later tick. The browser runs a little slower or faster to keep this small.
    pub waiting: u8,
}

/// More than anything ever waits for.
const LEAST_URGENT: f32 = 1e9;

/// How many bytes the ids in a packet can take at most. The exact number is only known once all are chosen.
#[derive(Clone, Copy, Default)]
struct IdBytes {
    count: usize,
    highest: u32,
    lives: usize,
    /// If each slot were written in full.
    full: usize,
}

impl IdBytes {
    fn with(self, slot: u32, life: u32) -> Self {
        Self {
            count: self.count + 1,
            highest: self.highest.max(slot),
            lives: self.lives + varint_bytes(life.into()),
            full: self.full + varint_bytes(slot.into()),
        }
    }

    /// A gap takes one byte, and another only when it skips at least 128 slots.
    fn most(self) -> usize {
        self.lives + self.full.min(self.count + self.highest as usize / 128)
    }
}

/// Where the number for the components of a player's own things starts. It differs from what everyone else
/// has, so that a new owner is sent all of it again, this time exactly.
fn own_shape() -> Fingerprint {
    let mut shape = Fingerprint::new();
    shape.add_u64(u64::MAX);
    shape
}

/// How many parts follow, whether they are all there are, and whether they have every bit. 0 is for what is gone.
fn head_of(count: usize, complete: bool, exact: bool) -> u64 {
    ((count as u64) << 2 | u64::from(complete) << 1 | u64::from(exact)) + 1
}

fn put_finer(out: &mut Vec<u8>, nearby: &Nearby, entity: Entity) {
    let parts = || nearby.packed(entity).filter(|part| !part.finer.is_empty());
    put_varint(out, head_of(parts().count(), false, true));
    parts().for_each(|part| out.extend(&part.finer));
}

/// Puts things into a list, where both are sorted and share none. From the back, so each moves only once.
fn put_in(all: &mut Vec<(Entity, Known)>, new: &[(Entity, Known)]) {
    let (mut old, mut left) = (all.len(), new.len());
    all.resize(old + left, (Entity::NONE, Known::default()));
    while left > 0 {
        let from_old = old > 0 && all[old - 1].0 > new[left - 1].0;
        all[old + left - 1] = if from_old { all[old - 1] } else { new[left - 1] };
        if from_old { old -= 1 } else { left -= 1 }
    }
}

/// Things that are put in order at once, most urgent first. Few packets need more.
const SORTED_AT_ONCE: usize = 96;

/// Decides what one player is sent.
pub struct Viewer {
    pub player: Entity,
    /// Sorted by id.
    known: Vec<(Entity, Known)>,
    blocks: BTreeMap<(Entity, u16), Vec<KnownBlock>>,
    waiting: VecDeque<Packet>,
    next_number: u32,
    start: u8,
    /// The tick of the last packet.
    now: u32,
    /// Ticks from sending something until we hear that it arrived.
    round_trip: f32,
    pub last: Sent,
}

impl Viewer {
    pub fn new(player: Entity) -> Self {
        Self {
            player,
            known: Vec::new(),
            blocks: BTreeMap::new(),
            waiting: VecDeque::new(),
            next_number: 1,
            start: 0,
            now: 0,
            round_trip: FIRST_WAIT,
            last: Sent::default(),
        }
    }

    /// Makes the next packet. `relevant` comes from [`Nearby::to`]: what this player could soon see or hear,
    /// and how much each matters. Never includes more than `limit` bytes.
    pub fn update(
        &mut self,
        world: &World,
        nearby: &Nearby,
        relevant: &[(Entity, f32)],
        used: Used,
        limit: usize,
    ) -> Vec<u8> {
        self.waiting.truncate(MOST_WAITING);
        self.now = world.tick;
        self.know(world, relevant);

        let mut out = Vec::with_capacity(limit + 64);
        out.extend(self.next_number.to_le_bytes());
        out.extend(world.tick.to_le_bytes());
        out.extend(used.last_input.to_le_bytes());
        out.push(used.waiting);
        out.push(self.start);
        let lists = self.lists_with_news(world, nearby);
        // A long list may take a while, but nothing else may stop it. Every fourth packet is all for lists, for blocks
        // that need more than their usual share.
        let whole = limit;
        let limit = match self.next_number % 4 {
            _ if lists.is_empty() => limit,
            0 => 0,
            _ => limit - limit / 3,
        };

        let mut order: Vec<(f32, u32)> = Vec::with_capacity(self.known.len());
        for (index, (entity, known)) in self.known.iter().enumerate() {
            if known.leaving {
                // What must disappear goes first: it is tiny, and a ghost is worse than a late arrival.
                order.push((f32::MAX, index as u32));
                continue;
            }
            // Looked up once: hundreds of players ask about hundreds of things.
            let head = nearby.head(*entity);
            if self.has_news(world, head, *entity, known) {
                order.push((known.waiting, index as u32));
            } else if head.finer > known.finer && self.wants_finer(world, head, *entity, known) {
                // Better numbers for what they have already come last, in room that is left over.
                order.push((known.waiting - LEAST_URGENT, index as u32));
            }
        }
        // Ties are broken by id, so the result never depends on chance.
        let first = |a: &(f32, u32), b: &(f32, u32)| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1));
        let mut sorted = 0;

        let mut packet = Packet {
            number: self.next_number,
            tick: world.tick,
            entities: Vec::with_capacity(order.len().min(MOST_AT_ONCE)),
        };
        let mut bodies = Vec::with_capacity(limit + 64);
        // Slot, life, and where its body is. Written in the order of the slots, which makes the ids short.
        let mut chosen: Vec<(u32, u32, std::ops::Range<usize>)> =
            Vec::with_capacity(order.len().min(MOST_AT_ONCE));
        let mut ids = IdBytes::default();
        let mut misses = 0;
        for next in 0..order.len() {
            if next == sorted {
                // Most of what has news does not fit, so its order is never asked for.
                let rest = &mut order[sorted..];
                let count = rest.len().min(SORTED_AT_ONCE);
                if count < rest.len() {
                    rest.select_nth_unstable_by(count, first);
                }
                rest[..count].sort_unstable_by(first);
                sorted += count;
            }
            let (urgent, index) = order[next];
            let start = bodies.len();
            let (entity, known) = self.known[index as usize];
            let contents = if known.leaving {
                put_varint(&mut bodies, 0);
                Contents::Gone
            } else if urgent < 0.0 {
                put_finer(&mut bodies, nearby, entity);
                Contents::Finer(world.tick)
            } else {
                Contents::ChangesUpTo(
                    world.tick,
                    self.put_changes(&mut bodies, world, nearby, entity, &known),
                )
            };
            let (slot, life) = (entity.to_bits() as u32, (entity.to_bits() >> 32) as u32);
            let more = ids.with(slot, life);
            // Three bytes for how many there are.
            if out.len() + 3 + more.most() + bodies.len() > limit {
                bodies.truncate(start);
                misses += 1;
                if misses > 8 {
                    break;
                }
                continue; // Something smaller may still fit.
            }
            ids = more;
            chosen.push((slot, life, start..bodies.len()));
            packet.entities.push((entity, index, contents));
            let known = &mut self.known[index as usize].1;
            known.waiting = 0.0;
            if let Contents::Finer(tick) = contents {
                known.finer_sent = tick;
                continue;
            }
            known.sent = world.tick;
            if let Contents::ChangesUpTo(_, shape) = contents {
                // If this overtakes finer numbers that are on their way, the player ignores those.
                (known.finer_sent, known.finer_since) = (0, self.next_number);
                if known.confirmed == 0 || known.shape != shape {
                    known.finer = 0;
                }
            }
            match contents {
                // This may arrive or not, so until it is confirmed we do not know what they have.
                Contents::ChangesUpTo(_, shape) if shape != known.sent_shape => {
                    (known.sent_shape, known.run, known.shape) = (shape, self.next_number, 0);
                }
                Contents::ChangesUpTo(..) | Contents::Block(..) | Contents::Finer(_) => {}
                Contents::Gone => known.dismissed = true,
            }
        }
        chosen.sort_unstable_by_key(|(slot, life, _)| (*slot, *life));
        let mut previous = 0;
        put_varint(&mut out, chosen.len() as u64);
        for (slot, life, body) in chosen {
            put_varint(&mut out, u64::from(slot - previous));
            put_varint(&mut out, u64::from(life));
            out.extend(&bodies[body]);
            previous = slot;
        }
        let left_out = order.len() - packet.entities.len();
        let late = self.put_blocks(&mut out, &mut packet, world, nearby, lists, whole);
        self.last = Sent { bytes: out.len(), entities: packet.entities.len(), left_out: left_out + late };
        self.waiting.push_front(packet);
        self.next_number += 1;
        out
    }

    /// Brings what we track in line with what is relevant now. Both lists are sorted, so one pass is enough.
    fn know(&mut self, world: &World, relevant: &[(Entity, f32)]) {
        let since = self.next_number;
        // Hardly anything comes or goes from one packet to the next, so the list stays where it is.
        let mut new: Vec<(Entity, Known)> = Vec::new();
        let mut index = 0;
        for (entity, matters) in relevant.iter().filter(|(entity, _)| world.is_alive(*entity)) {
            let matters = matters.max(0.001);
            while let Some((_, gone)) = self.known.get_mut(index).filter(|(other, _)| other < entity) {
                gone.leaving = true;
                index += 1;
            }
            let Some((_, known)) = self.known.get_mut(index).filter(|(other, _)| other == entity) else {
                new.push((*entity, Known { since, waiting: matters, ..Known::default() }));
                continue;
            };
            if known.dismissed {
                // Back again. Whether the player removed it or not, start over.
                *known = Known { since, waiting: known.waiting, ..Known::default() };
            }
            known.leaving = false;
            known.waiting += matters;
            index += 1;
        }
        self.known[index..].iter_mut().for_each(|(_, gone)| gone.leaving = true);
        if !new.is_empty() {
            put_in(&mut self.known, &new);
        }
        // Whoever starts over with an entity starts over with its lists.
        let known = &self.known;
        self.blocks.retain(|(entity, _), _| {
            let index = known.binary_search_by_key(entity, |(entity, _)| *entity);
            index.is_ok_and(|index| known[index].1.since != since && !known[index].1.dismissed)
        });
    }

    /// The player says which packets arrived.
    pub fn confirm(&mut self, newest: u32, before: u32) {
        let arrived = |number: u32| match newest.checked_sub(number) {
            Some(0) => true,
            Some(age @ 1..=32) => before >> (age - 1) & 1 == 1,
            _ => false,
        };
        let known = &mut self.known;
        let mut slowest: Option<u32> = None;
        self.waiting.retain(|packet| {
            if !arrived(packet.number) {
                return true;
            }
            let took = self.now.saturating_sub(packet.tick);
            slowest = Some(slowest.map_or(took, |slowest| slowest.max(took)));
            for (entity, index, contents) in &packet.entities {
                let index = Some(*index as usize)
                    .filter(|index| known.get(*index).is_some_and(|(other, _)| other == entity))
                    .or_else(|| known.binary_search_by_key(entity, |(entity, _)| *entity).ok());
                let Some(index) = index else { continue };
                let entry = &mut known[index].1;
                if packet.number < entry.since {
                    continue;
                }
                if let Contents::Block(list, block, tick) = contents {
                    let blocks = self.blocks.get_mut(&(*entity, *list));
                    if let Some(block) = blocks.and_then(|blocks| blocks.get_mut(*block as usize)) {
                        block.confirmed = block.confirmed.max(*tick);
                    }
                    continue;
                }
                match contents {
                    Contents::ChangesUpTo(tick, shape) if *tick >= entry.confirmed => {
                        entry.confirmed = *tick;
                        if packet.number >= entry.run {
                            entry.shape = *shape;
                        }
                    }
                    Contents::Finer(tick) if packet.number >= entry.finer_since => {
                        entry.finer = entry.finer.max(*tick + 1);
                    }
                    Contents::ChangesUpTo(..) | Contents::Block(..) | Contents::Finer(_) => {}
                    Contents::Gone => {
                        known.remove(index);
                    }
                }
            }
            false
        });
        // Slower counts at once, faster only little by little.
        if let Some(took) = slowest {
            let took = took as f32;
            let next =
                if took > self.round_trip { took } else { self.round_trip + (took - self.round_trip) * 0.1 };
            self.round_trip = next.clamp(LEAST_WAIT, MOST_WAIT);
        }
    }

    fn wait(&self) -> u32 {
        #[cfg(fault = "slow_lines_are_flooded")]
        return 3;
        #[cfg(not(fault = "slow_lines_are_flooded"))]
        return (self.round_trip * 1.15 + 2.0) as u32;
    }

    /// Starts over, because the world was changed as a whole. Packet numbers go on, so that late
    /// confirmations of old packets mean nothing.
    pub fn restart(&mut self, player: Entity) {
        (self.player, self.known, self.waiting) = (player, Vec::new(), VecDeque::new());
        self.blocks.clear();
        self.start = self.start.wrapping_add(1);
    }

    /// How often it started over. The welcome has to say it, because packets that overtake the welcome are void.
    pub fn start(&self) -> u8 {
        self.start
    }

    /// The number that the next packet will have.
    pub fn next_number(&self) -> u32 {
        self.next_number
    }

    /// The lists that have something new, those of the most important things first.
    fn lists_with_news(&mut self, world: &World, nearby: &Nearby) -> Vec<(Entity, u16)> {
        let mut found = Vec::new();
        let wait = self.wait();
        for (entity, known) in &self.known {
            // The thing itself must be there first.
            if known.confirmed == 0 || known.leaving || !nearby.head(*entity).has_lists {
                continue;
            }
            let head = nearby.head(*entity);
            let owns = *entity == self.player || head.owner == self.player;
            // Whoever owned it before keeps what they were told. They hear no more of it.
            for (number, list) in nearby.lists(*entity).filter(|(_, list)| owns || !list.private) {
                let blocks = self.blocks.entry((*entity, number)).or_default();
                blocks.resize(list.blocks.len(), KnownBlock::default());
                let mut news = blocks
                    .iter()
                    .zip(&list.blocks)
                    .filter(|(block, (changed, _))| block.is_behind(*changed, world.tick, wait));
                if news.next().is_some() {
                    found.push((*entity, number));
                }
            }
        }
        found
    }

    /// Returns how many blocks did not fit.
    fn put_blocks(
        &mut self,
        out: &mut Vec<u8>,
        packet: &mut Packet,
        world: &World,
        nearby: &Nearby,
        lists: Vec<(Entity, u16)>,
        limit: usize,
    ) -> usize {
        let (mut late, wait) = (0, self.wait());
        for (entity, number) in lists {
            let Some((_, list)) = nearby.lists(entity).find(|(other, _)| *other == number) else { continue };
            let Some(known) = self.blocks.get_mut(&(entity, number)) else { continue };
            for (index, (block, (changed, bytes))) in known.iter_mut().zip(&list.blocks).enumerate() {
                if !block.is_behind(*changed, world.tick, wait) {
                    continue;
                }
                let start = out.len();
                put_entity(out, entity);
                put_varint(out, u64::from(number));
                put_varint(out, list.count as u64);
                put_varint(out, index as u64);
                out.extend(bytes);
                // One that never fits goes alone, or it would never arrive.
                let alone = packet.entities.is_empty() && bytes.len() + 48 > limit;
                if out.len() > limit && !alone {
                    out.truncate(start);
                    late += 1;
                    continue;
                }
                block.sent = world.tick;
                packet.entities.push((entity, u32::MAX, Contents::Block(number, index as u32, world.tick)));
            }
        }
        late
    }

    /// How many entities this player knows about.
    pub fn knows(&self) -> usize {
        self.known.len()
    }

    fn owns(&self, head: &Head, entity: Entity) -> bool {
        entity == self.player || head.owner == self.player
    }

    /// Whether the player has rounded numbers for something that stands still, and everything else about it.
    fn wants_finer(&self, world: &World, head: &Head, entity: Entity, known: &Known) -> bool {
        !self.owns(head, entity)
            && (known.finer_sent == 0 || world.tick - known.finer_sent > self.wait())
            && known.shape == head.shape
            && head.changed <= known.confirmed
    }

    fn has_news(&self, world: &World, head: &Head, entity: Entity, known: &Known) -> bool {
        let late = world.tick - known.sent > self.wait();
        if known.confirmed == 0 {
            return known.sent == 0 || late;
        }
        let (mut changed, mut shape) = (head.changed, head.shape);
        if self.owns(head, entity) {
            let mut print = own_shape();
            changed = 0;
            for (id, info, _, when) in world.parts(entity) {
                if info.audience != Audience::Nobody {
                    print.add_u64(u64::from(id.number()));
                    changed = changed.max(when);
                }
            }
            shape = print.finish();
        }
        // Not again while the last one may still be on its way.
        let behind = shape != known.shape || changed > known.confirmed;
        behind && (shape != known.sent_shape || changed > known.sent || late)
    }

    /// One entity: a small head, then its components. If the player has the same set of components, only
    /// those that changed. Otherwise all of them, and the player drops any others.
    fn put_changes(
        &self,
        out: &mut Vec<u8>,
        world: &World,
        nearby: &Nearby,
        entity: Entity,
        known: &Known,
    ) -> u64 {
        let shared = nearby.head(entity);
        if !self.owns(shared, entity) {
            // The same for everyone, so it was packed once for all of them.
            let complete = known.confirmed == 0 || known.shape != shared.shape;
            let news = nearby.packed(entity).filter(|part| complete || part.changed > known.confirmed);
            put_varint(out, head_of(news.clone().count(), complete, shared.exact));
            news.for_each(|part| out.extend(&part.bytes));
            return shared.shape;
        }
        // A player's browser continues from its own numbers, so those must be the server's exactly.
        let all: Vec<_> =
            world.parts(entity).filter(|(_, info, ..)| info.audience != Audience::Nobody).collect();
        let mut shape = own_shape();
        all.iter().for_each(|(id, ..)| shape.add_u64(u64::from(id.number())));
        let complete = known.confirmed == 0 || known.shape != shape.finish();
        let news = || all.iter().filter(|(_, _, _, changed)| complete || *changed > known.confirmed);
        put_varint(out, head_of(news().count(), complete, true));
        for (id, info, bytes, _) in news() {
            put_varint(out, u64::from(id.number()));
            put_component(out, info, bytes, Detail::Exact);
        }
        shape.finish()
    }
}
