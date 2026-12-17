//! Two people swap things. Either everything changes hands or nothing does.

use crate::{Bag, Catalog, MOST_SLOTS, Slot, Why, put, slots, weight};
use das_entity::{Entity, World, component};

component! {
    /// Somebody trades, or wants to. The other one has the same.
    pub struct Trade: owner {
        with: Entity = Entity::NONE,
        /// One of [`trade`].
        state: u16 = trade::ASKS,
        agreed: bool = false,
        they_agreed: bool = false,
        /// Goes up each time that anything on the table changes. [`agree`] needs it, so that nobody says yes to
        /// something they have not seen.
        version: u32 = 1,
    }

    /// What somebody has put on the table. It stays in their bag until both have agreed.
    pub struct Offer: owner {
        slot: u16 = 0,
        count: u16 = 0,
        kind: u16 = 0,
        spare: u16 = 0,
        wear: f32 = 0.0,
    }

    /// What the other one has put on the table.
    pub struct Offered: owner {
        kind: u16 = 0,
        count: u16 = 0,
        wear: f32 = 0.0,
    }
}

/// How far a trade is.
pub mod trade {
    /// This one asked, and waits.
    pub const ASKS: u16 = 1;
    /// This one was asked. [`ask`](crate::ask) back to begin, or [`leave`](crate::leave).
    pub const ASKED: u16 = 2;
    pub const OPEN: u16 = 3;
}

pub(crate) fn register(world: &mut World) {
    world.register::<Trade>();
    world.register_list::<Offer>();
    world.register_list::<Offered>();
}

/// Asks somebody to trade, or says yes to somebody who asked. The game decides who is near enough.
///
/// # Errors
/// If one of them has no bag or is busy with somebody else.
pub fn ask(world: &mut World, who: Entity, other: Entity) -> Result<(), Why> {
    if who == other || !world.has::<Bag>(who) || !world.has::<Bag>(other) {
        return Err(Why::NoBag);
    }
    let state = match (world.get::<Trade>(who).copied(), world.get::<Trade>(other).copied()) {
        (None, None) => [trade::ASKS, trade::ASKED],
        (Some(own), Some(_)) if own.with == other && own.state == trade::ASKED => [trade::OPEN; 2],
        // Asking twice does nothing.
        (Some(own), _) if own.with == other => return Ok(()),
        _ => return Err(Why::Busy),
    };
    for (one, with, state) in [(who, other, state[0]), (other, who, state[1])] {
        world.insert(one, Trade { with, state, ..Trade::default() });
    }
    Ok(())
}

/// Ends a trade, or says no to one. Nothing changes hands.
pub fn leave(world: &mut World, who: Entity) {
    let Some(own) = world.get::<Trade>(who).copied() else { return };
    let theirs = world.get::<Trade>(own.with).is_some_and(|theirs| theirs.with == who);
    for one in [Some(who), theirs.then_some(own.with)].into_iter().flatten() {
        world.remove::<Trade>(one);
        world.list_set::<Offer>(one, &[]);
        world.list_set::<Offered>(one, &[]);
    }
}

fn opened(world: &World, who: Entity) -> Result<Trade, Why> {
    world.get::<Trade>(who).copied().filter(|own| own.state == trade::OPEN).ok_or(Why::NoTrade)
}

/// Lays out what somebody offers, for both to see. Whatever either has agreed to before no longer counts.
fn lay_out(world: &mut World, who: Entity, other: Entity, offers: &[Offer]) {
    world.list_set(who, offers);
    let seen = offers.iter().map(|offer| Offered { kind: offer.kind, count: offer.count, wear: offer.wear });
    world.list_set(other, &seen.collect::<Vec<_>>());
    for one in [who, other] {
        if let Some(mut own) = world.get_mut::<Trade>(one) {
            own.version += 1;
            #[cfg(not(fault = "a_yes_stays_when_the_offer_changes"))]
            {
                (own.agreed, own.they_agreed) = (false, false);
            }
        }
    }
}

/// Puts some of what is in a slot on the table, or takes it back with 0.
///
/// # Errors
/// If there is no trade, or nothing in the slot.
pub fn offer(world: &mut World, who: Entity, slot: usize, count: u16) -> Result<(), Why> {
    let own = opened(world, who)?;
    let there = world.list::<Slot>(who).get(slot).copied().unwrap_or_default();
    let number = u16::try_from(slot).map_err(|_| Why::Empty)?;
    let count = count.min(there.count);
    let mut offers = world.list::<Offer>(who).to_vec();
    let before = offers.clone();
    offers.retain(|offer| offer.slot != number);
    if count > 0 {
        offers.push(Offer { slot: number, count, kind: there.kind, wear: there.wear, spare: 0 });
    } else if offers.len() == before.len() {
        return Err(Why::Empty);
    }
    offers.sort_unstable_by_key(|offer| offer.slot);
    if offers != before {
        lay_out(world, who, own.with, &offers);
    }
    Ok(())
}

/// Says yes to what is on the table at this [`Trade::version`]. Returns true if the other one has too, and then
/// everything has changed hands.
///
/// # Errors
/// If something changed meanwhile, or one of them cannot carry what they would get. Then nothing has moved, and
/// both have to agree again.
pub fn agree(world: &mut World, catalog: &Catalog, who: Entity, version: u32) -> Result<bool, Why> {
    let mut own = opened(world, who)?;
    let other = own.with;
    tidy(world, who, other);
    if world.get::<Trade>(who).is_none_or(|now| now.version != version) {
        return Err(Why::Changed);
    }
    own.agreed = true;
    world.insert(who, own);
    let mut theirs = opened(world, other)?;
    theirs.they_agreed = true;
    world.insert(other, theirs);
    if !theirs.agreed {
        return Ok(false);
    }
    match swap(world, catalog, who, other) {
        Ok(()) => {
            leave(world, who);
            Ok(true)
        }
        Err(why) => {
            let offers = world.list::<Offer>(who).to_vec();
            lay_out(world, who, other, &offers);
            Err(why)
        }
    }
}

/// Works out both bags on the side, and puts them in place only if both are right.
fn swap(world: &mut World, catalog: &Catalog, a: Entity, b: Entity) -> Result<(), Why> {
    let mut bags = [slots(world, a).ok_or(Why::NoBag)?, slots(world, b).ok_or(Why::NoBag)?];
    let offers = [world.list::<Offer>(a).to_vec(), world.list::<Offer>(b).to_vec()];
    for (bag, offers) in bags.iter_mut().zip(&offers) {
        for offer in offers {
            let slot = bag.get_mut(usize::from(offer.slot)).ok_or(Why::Changed)?;
            slot.count = slot.count.checked_sub(offer.count).ok_or(Why::Changed)?;
        }
    }
    for (who, bag, gets) in [(a, 0, &offers[1]), (b, 1, &offers[0])] {
        let own = world.get_or_default::<Bag>(who);
        for offer in gets {
            let item = catalog.item(offer.kind).ok_or(Why::Unknown)?;
            fill(&mut bags[bag], own.slots.min(MOST_SLOTS) as usize, item.stack, offer)?;
        }
        let heavy = |slot: &Slot| catalog.heavy(slot.kind) * f32::from(slot.count);
        let now: f32 = bags[bag].iter().map(heavy).sum();
        // Whoever carries too much already may still give some of it away.
        if now > own.most + 1e-3 && now > weight(world, catalog, who) + 1e-3 {
            return Err(Why::TooHeavy);
        }
    }
    let [first, second] = bags;
    put(world, a, &first);
    put(world, b, &second);
    Ok(())
}

/// Puts what was offered on stacks of the same, and then into empty slots.
fn fill(bag: &mut [Slot], room: usize, stack: u16, offer: &Offer) -> Result<(), Why> {
    let mut left = offer.count;
    for empty in [false, true] {
        for slot in bag.iter_mut().take(room) {
            let same = slot.count > 0 && slot.kind == offer.kind && slot.wear == offer.wear;
            if left > 0 && (if empty { slot.count == 0 } else { same }) {
                let more = left.min(stack.saturating_sub(slot.count));
                *slot = Slot { kind: offer.kind, count: slot.count + more, wear: offer.wear };
                left -= more;
            }
        }
    }
    if left == 0 { Ok(()) } else { Err(Why::NoRoom) }
}

/// Takes back what is no longer in its slot, such as something that was used meanwhile.
fn tidy(world: &mut World, a: Entity, b: Entity) {
    for (who, other) in [(a, b), (b, a)] {
        let before = world.list::<Offer>(who).to_vec();
        let mut offers = before.clone();
        offers.retain(|offer| {
            let there = world.list::<Slot>(who).get(usize::from(offer.slot)).copied().unwrap_or_default();
            there.count >= offer.count && there.kind == offer.kind && there.wear == offer.wear
        });
        if offers != before {
            lay_out(world, who, other, &offers);
        }
    }
}

/// Ends trades with somebody who is gone or for whom `may` says no, such as because they walked away, and takes
/// back offers of what is no longer there. Call it once each tick.
pub fn watch(world: &mut World, may: impl Fn(&World, Entity, Entity) -> bool) {
    let mut all: Vec<(Entity, Trade)> = world.view::<&Trade>().map(|(who, own)| (who, *own)).collect();
    all.sort_unstable_by_key(|(who, _)| *who);
    for (who, Trade { with, .. }) in all {
        let theirs = world.get::<Trade>(with).is_some_and(|theirs| theirs.with == who);
        if !theirs || !may(world, who, with) {
            leave(world, who);
        } else if who < with {
            tidy(world, who, with);
        }
    }
}
