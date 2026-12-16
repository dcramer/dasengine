use crate::{
    Everywhere, KeptSecret, OwnedBy,
    codec::{Detail, loses, put_component, put_items, put_varint},
};
use das_entity::{Audience, BLOCK, Entity, World};
use das_math::{DVec3, Fingerprint};
use das_place::{Extent, Place, Spot, seen_from};
use std::collections::{BTreeMap, HashMap};

/// Metres along the side of one cell.
const CELL: f64 = 24.0;
/// This many of the nearest things that are changing go into every packet.
const NEAREST: usize = 20;
/// Things up to this many metres away all matter the same. Further away, less and less.
const CLOSE: f64 = 40.0;
/// Something large is sent from this many times its radius away.
const FAR: f64 = 40.0;
/// Something that changed within this many ticks is still busy.
const BUSY: u32 = 15;

type Cell = [i32; 3];

/// Everything in one place, sorted into cells.
struct Grid {
    /// What is there, where, and when it last changed.
    cells: HashMap<Cell, Vec<(Entity, DVec3, u32)>>,
    low: DVec3,
    high: DVec3,
}

/// One component, ready to be sent.
#[derive(Clone, Debug)]
pub(crate) struct Part {
    number: u16,
    pub changed: u32,
    /// With its number in front.
    pub bytes: Vec<u8>,
    /// The same with every bit, for what stands still and lost something above. Empty for all others.
    pub finer: Vec<u8>,
}

/// What every packet has to know about every entity. Small and side by side, because hundreds of players ask about
/// hundreds of entities, on many cores at once.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Head {
    pub entity: Entity,
    /// The player it belongs to, or [`Entity::NONE`].
    pub owner: Entity,
    /// Which components it has, as one number.
    pub shape: u64,
    /// When anything about it last changed.
    pub changed: u32,
    pub exact: bool,
    /// One more than the tick when anything that has a [`Part::finer`] last changed. 0 if nothing has.
    pub finer: u32,
    pub has_lists: bool,
}

/// One entity as everyone but its owner may see it.
#[derive(Clone, Debug, Default)]
struct Packed {
    /// The tick when it was last packed.
    at: u32,
    still: bool,
    parts: Vec<Part>,
}

/// What every viewer needs to know about one tick, worked out once for all of them: what is where, and
/// each entity packed for sending. Keep it from tick to tick, because only what changed is packed again.
///
/// Finding works in three dimensions, because ships and stairs do.
#[derive(Default)]
pub struct Nearby {
    // Sorted, so that nothing depends on the order of a hash map.
    places: BTreeMap<Entity, Grid>,
    /// Both by slot.
    heads: Vec<Head>,
    packed: Vec<Packed>,
    everywhere: Vec<Entity>,
    /// All of [`Self::heads`] in the order of their ids, and where each slot is in that.
    order: Vec<Entity>,
    ranks: Vec<u32>,
    lists: BTreeMap<(Entity, u16), PackedList>,
    lists_at: u32,
    /// Things that can be seen from far away, and how far they reach.
    large: Vec<(Entity, Spot, f64)>,
}

/// A list of one entity, ready to be sent block by block.
#[derive(Clone, Debug, Default)]
pub(crate) struct PackedList {
    pub count: usize,
    /// The tick when anything in it last changed.
    pub changed: u32,
    /// Only for whoever owns the entity.
    pub private: bool,
    /// For each block when it changed, and its items.
    pub blocks: Vec<(u32, Vec<u8>)>,
}

const NOTHING: Head = Head {
    entity: Entity::NONE,
    owner: Entity::NONE,
    shape: 0,
    changed: 0,
    exact: false,
    finer: 0,
    has_lists: false,
};

fn cell(at: DVec3) -> Cell {
    at.to_array().map(|part| (part / CELL).floor() as i32)
}

impl Nearby {
    pub fn of(world: &World) -> Self {
        let mut nearby = Self::default();
        nearby.refresh(world);
        nearby
    }

    /// Brings it up to date. Call once, before sending anything in a tick.
    pub fn refresh(&mut self, world: &World) {
        for grid in self.places.values_mut() {
            grid.cells.values_mut().for_each(Vec::clear);
            (grid.low, grid.high) =
                (DVec3::new(f64::MAX, f64::MAX, f64::MAX), -DVec3::new(f64::MAX, f64::MAX, f64::MAX));
        }
        #[cfg(not(fault = "secrets_are_told"))]
        let secret: Vec<Entity> = world.view::<&KeptSecret>().map(|(entity, _)| entity).collect();
        #[cfg(fault = "secrets_are_told")]
        let secret: Vec<Entity> = Vec::new();
        // There are few, and most games have none.
        let told = |entity: &Entity| secret.is_empty() || !world.has::<KeptSecret>(*entity);
        for (entity, spot) in world.view::<&Spot>().filter(|(entity, _)| told(entity)) {
            let grid = self.places.entry(spot.place).or_insert_with(|| Grid {
                cells: HashMap::new(),
                low: spot.at,
                high: spot.at,
            });
            (grid.low, grid.high) = (grid.low.min(spot.at), grid.high.max(spot.at));
            let head = pack(&mut self.heads, &mut self.packed, world, entity);
            grid.cells.entry(cell(spot.at)).or_default().push((entity, spot.at, head.changed));
        }
        self.everywhere = world.view::<&Everywhere>().map(|(entity, _)| entity).filter(told).collect();
        for entity in &self.everywhere {
            pack(&mut self.heads, &mut self.packed, world, *entity);
        }
        self.places.retain(|_, grid| {
            grid.cells.retain(|_, things| !things.is_empty());
            !grid.cells.is_empty()
        });
        let large = world.view::<(&Extent, &Spot)>();
        self.large = large
            .filter(|(entity, _)| told(entity))
            .map(|(entity, (extent, spot))| (entity, *spot, f64::from(extent.radius)))
            .collect();
        self.pack_lists(world);
        self.put_in_order();
    }

    /// Once for all players, who would otherwise each sort the same things.
    fn put_in_order(&mut self) {
        let same = self.heads.len() == self.ranks.len()
            && self.heads.iter().zip(&self.ranks).all(|(head, rank)| {
                self.order.get(*rank as usize).map_or(head.entity.is_none(), |known| *known == head.entity)
            });
        if same {
            return;
        }
        self.order = self.by_slot().filter(|entity| !entity.is_none()).collect();
        self.order.sort_unstable();
        self.ranks = vec![u32::MAX; self.heads.len()];
        for (rank, entity) in self.order.iter().enumerate() {
            self.ranks[entity.slot()] = rank as u32;
        }
    }

    /// Sorts by id, and keeps the highest number of whatever is there more than once.
    fn sorted(&self, mut found: Vec<(Entity, f32)>) -> Vec<(Entity, f32)> {
        // Only worth it if most things are near. In a large world that is rare.
        if found.len() * 4 > self.order.len() {
            let mut highest = vec![f32::MIN; self.order.len()];
            let known = found.iter().all(|(entity, matters)| {
                let rank = self.ranks.get(entity.slot()).map_or(usize::MAX, |rank| *rank as usize);
                let known = self.order.get(rank) == Some(entity);
                if known {
                    highest[rank] = highest[rank].max(*matters);
                }
                known
            });
            // Somebody who is nowhere yet is not in the order.
            if known {
                found.clear();
                let all = self.order.iter().zip(highest);
                found.extend(
                    all.filter(|(_, matters)| *matters > f32::MIN)
                        .map(|(entity, matters)| (*entity, matters)),
                );
                return found;
            }
        }
        found.sort_unstable_by(|a, b| a.0.cmp(&b.0).then(b.1.total_cmp(&a.1)));
        found.dedup_by_key(|(entity, _)| *entity);
        found
    }

    fn pack_lists(&mut self, world: &World) {
        let mut old = std::mem::take(&mut self.lists);
        for (number, info) in world.list_kinds().filter(|(_, info)| info.audience != Audience::Nobody) {
            for (entity, list) in world.lists_of_kind(number) {
                let mut packed = old.remove(&(entity, number)).unwrap_or_default();
                packed.blocks.resize(list.changed.len(), (0, Vec::new()));
                for (block, (changed, bytes)) in packed.blocks.iter_mut().enumerate() {
                    let now = list.changed[block];
                    // As with components, a change in the very tick it was packed may have come after.
                    if now != *changed || now >= self.lists_at {
                        let start = (block * BLOCK * info.size).min(list.items.len());
                        let end = (start + BLOCK * info.size).min(list.items.len());
                        *changed = now;
                        bytes.clear();
                        put_items(bytes, info, &list.items[start..end]);
                    }
                }
                packed.private = info.audience == Audience::Owner && !cfg!(fault = "bags_are_open");
                packed.count = list.count;
                packed.changed = list.changed.iter().copied().max().unwrap_or(0);
                self.lists.insert((entity, number), packed);
                if let Some(head) = self.heads.get_mut(entity.slot()) {
                    head.has_lists |= head.entity == entity;
                }
            }
        }
        self.lists_at = world.tick;
    }

    /// The lists of an entity, by number.
    pub(crate) fn lists(&self, entity: Entity) -> impl Iterator<Item = (u16, &PackedList)> {
        self.lists.range((entity, 0)..=(entity, u16::MAX)).map(|((_, number), list)| (*number, list))
    }

    /// Everything that somebody could be told about, in the order of [`Entity::slot`]. Empty places are
    /// [`Entity::NONE`], and some may be gone.
    pub fn by_slot(&self) -> impl Iterator<Item = Entity> {
        self.heads.iter().map(|head| head.entity)
    }

    pub(crate) fn head(&self, entity: Entity) -> &Head {
        self.heads.get(entity.slot()).filter(|head| head.entity == entity).unwrap_or(&NOTHING)
    }

    pub(crate) fn packed(&self, entity: Entity) -> impl Iterator<Item = &Part> + Clone {
        let packed = self.packed.get(entity.slot()).filter(|_| self.head(entity).entity == entity);
        packed.map_or(&[][..], |packed| &packed.parts).iter()
    }

    /// What a player at `eye` could soon see or hear: everything within `reach` metres, and the places
    /// those things are in. Each with how much it matters, in the order of their ids.
    pub fn to(&self, world: &World, player: Entity, eye: &Spot, reach: f32) -> Vec<(Entity, f32)> {
        // Room for all at once. Lists that grow ask for memory again and again, and then the cores wait for each other:
        // with 500 players that took three times as long.
        let mut found = Vec::with_capacity(self.heads.len() + 64);
        found.push((player, 10.0_f32));
        let mut busy = Vec::with_capacity(self.heads.len());
        let mut inside = Vec::with_capacity(16);
        inside.push(eye.place);
        let reach = f64::from(reach);
        for (place, grid) in &self.places {
            let at = if *place == eye.place { eye.at } else { seen_from(world, eye, *place).0 };
            let outside = at - at.max(grid.low).min(grid.high);
            if outside.length_squared() > reach * reach {
                continue;
            }
            let before = found.len();
            let mut take = |things: &[(Entity, DVec3, u32)]| {
                for (entity, spot, changed) in things {
                    let distance = (*spot - at).length_squared();
                    if distance <= reach * reach && *entity != player {
                        // An edit between two ticks counts as part of the next, so it can be newer than now.
                        if world.tick.saturating_sub(*changed) <= BUSY {
                            busy.push((distance, *entity, found.len()));
                        }
                        found.push((*entity, (CLOSE * CLOSE / distance.max(CLOSE * CLOSE)) as f32));
                    }
                }
            };
            let around = DVec3::new(reach, reach, reach);
            let (low, high) = (cell((at - around).max(grid.low)), cell((at + around).min(grid.high)));
            let count = |i: usize| (high[i] - low[i] + 1).max(0) as usize;
            if count(0).saturating_mul(count(1)).saturating_mul(count(2)) > grid.cells.len() {
                grid.cells.values().for_each(|things| take(things));
            } else {
                for x in low[0]..=high[0] {
                    for y in low[1]..=high[1] {
                        for z in low[2]..=high[2] {
                            grid.cells.get(&[x, y, z]).into_iter().for_each(|things| take(things));
                        }
                    }
                }
            }
            if found.len() > before {
                inside.push(*place);
            }
        }
        for (entity, spot, radius) in &self.large {
            let at = if spot.place == eye.place { eye.at } else { seen_from(world, eye, spot.place).0 };
            let distance = (spot.at.distance(at) - radius).max(0.0);
            // Something large is seen from further away, and what is in it does not matter from there.
            if distance <= reach.max(radius * FAR) && *entity != player {
                found.push((
                    *entity,
                    (CLOSE / (distance / (radius / CLOSE).max(1.0)).max(CLOSE)).powi(2) as f32,
                ));
                inside.push(spot.place);
            }
        }
        // Still things do not count, or a pile of crates would push out the person behind it.
        if busy.len() > NEAREST {
            busy.select_nth_unstable_by(NEAREST, |a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
            busy.truncate(NEAREST);
        }
        busy.iter().for_each(|(_, _, index)| found[*index].1 = 10.0);
        // Nothing makes sense without the place it is in.
        for mut place in inside {
            for _ in 0..16 {
                let Some(spot) = world.get::<Spot>(place) else { break };
                found.push((place, 20.0));
                place = spot.place;
            }
        }
        found.extend(self.everywhere.iter().map(|entity| (*entity, 5.0)));
        self.sorted(found)
    }
}

/// Ticks without a change after which something stands still.
const STILL: u32 = 60;

fn is_still(world: &World, entity: Entity) -> bool {
    if cfg!(fault = "walls_are_rounded") {
        return false;
    }
    world.changed::<Spot>(entity).is_some_and(|changed| world.tick.saturating_sub(changed) >= STILL)
}

/// Gets one entity ready to be sent, and says what matters about it.
fn pack<'a>(heads: &'a mut Vec<Head>, packed: &mut Vec<Packed>, world: &World, entity: Entity) -> &'a Head {
    if entity.slot() >= heads.len() {
        heads.resize(entity.slot() + 1, NOTHING);
        packed.resize(entity.slot() + 1, Packed::default());
    }
    let (head, packed) = (&mut heads[entity.slot()], &mut packed[entity.slot()]);
    // Where a place is matters to the last bit: a tiny error in its rotation moves the far end of a ship.
    let exact = world.has::<Place>(entity);
    packed.refresh(world, entity, exact, head.entity != entity || head.exact != exact);
    let mut shape = Fingerprint::new();
    packed.parts.iter().for_each(|part| shape.add_u64(u64::from(part.number)));
    // So does where a wall is that people walk along, or the browser bumps into another one than the server. Whatever
    // moves is wrong by more than rounding anyway, because news of it takes time.
    packed.refine(world, entity, !exact && is_still(world, entity));
    let finer = packed.parts.iter().filter(|part| !part.finer.is_empty()).map(|part| part.changed + 1);
    *head = Head {
        entity,
        owner: world.get::<OwnedBy>(entity).map_or(Entity::NONE, |owned| owned.player),
        shape: shape.finish(),
        finer: finer.max().unwrap_or(0),
        changed: packed.parts.iter().map(|part| part.changed).max().unwrap_or(0),
        exact,
        has_lists: false,
    };
    head
}

impl Packed {
    /// Gets ready what a player is sent once there is room for it. Only when something has come to rest, or changed.
    fn refine(&mut self, world: &World, entity: Entity, still: bool) {
        if still == self.still {
            return;
        }
        self.still = still;
        self.parts.iter_mut().for_each(|part| part.finer.clear());
        if !still {
            return;
        }
        for part in &mut self.parts {
            let all = world.parts(entity).find(|(id, ..)| id.number() == part.number);
            let Some((_, info, bytes, _)) = all.filter(|(_, info, bytes, _)| loses(info, bytes)) else {
                continue;
            };
            put_varint(&mut part.finer, u64::from(part.number));
            put_component(&mut part.finer, info, bytes, Detail::Exact);
        }
    }

    fn refresh(&mut self, world: &World, entity: Entity, exact: bool, new: bool) {
        let mut count = 0;
        for (id, info, bytes, changed) in world.parts(entity) {
            #[cfg(not(fault = "secrets_are_sent"))]
            if info.audience != Audience::Nearby {
                continue;
            }
            #[cfg(fault = "secrets_are_sent")]
            let _ = Audience::Nearby;
            if count == self.parts.len() {
                self.parts.push(Part {
                    number: id.number(),
                    changed: 0,
                    bytes: Vec::new(),
                    finer: Vec::new(),
                });
            }
            let part = &mut self.parts[count];
            count += 1;
            // A change in the very tick it was packed may have come before or after. So pack it once more.
            if new || part.number != id.number() || changed >= self.at || part.bytes.is_empty() {
                (part.number, part.changed) = (id.number(), changed);
                part.bytes.clear();
                part.finer.clear();
                self.still = false;
                put_varint(&mut part.bytes, u64::from(id.number()));
                put_component(
                    &mut part.bytes,
                    info,
                    bytes,
                    if exact { Detail::Exact } else { Detail::Compact },
                );
            }
        }
        self.parts.truncate(count);
        self.at = world.tick;
    }
}
