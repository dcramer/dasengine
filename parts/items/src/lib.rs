//! Items, the bags they are in, and what can be made of them.
//!
//! A game writes its items and recipes as text:
//!
//! ```text
//! // The number is kept in saved worlds, so do not change it later.
//! item 1 ore "Iron ore" stack 50 heavy 2
//! item 2 plate "Iron plate" stack 20 heavy 5
//! make plate 1 from ore 3 seconds 2 at furnace
//! ```
//!
//! Anything can have a [`Bag`]: a player, a chest, a ship. Only its owner is told what is in it. For a chest that somebody has
//! open, that is whoever `OwnedBy` names. Their browser keeps what it was told after they closed it, but hears nothing new. All of this belongs on the server, because a browser that guessed it could show
//! things that nobody has.
//!
//! Two people can [`ask`] each other to swap things. See [`Trade`].

mod catalog;
mod make;
mod swap;

pub use catalog::{Catalog, Item, Recipe};
pub use make::{Made, cancel, make, work};
pub use swap::{Offer, Offered, Trade, agree, ask, leave, offer, trade, watch};

use das_entity::{Entity, World, component};

component! {
    /// Lets something hold items. They are in its list of [`Slot`]s.
    pub struct Bag: owner {
        slots: u32 = 24,
        /// The most it can carry, in kilograms.
        most: f32 = 100.0,
    }

    /// What is in one slot of a bag. Kind 0 is nothing.
    pub struct Slot: owner {
        /// The number of an [`Item`].
        kind: u16 = 0,
        count: u16 = 0,
        /// How used it is, from 0 to 1. Only the same can be on one stack.
        wear: f32 = 0.0,
    }

    /// Somebody makes something, and what it takes is out of their bag already.
    pub struct Making: owner {
        /// The place of the [`Recipe`] in the text, from 0.
        recipe: u32 = 0,
        /// The tick in which it is ready.
        ready: u32 = 0,
    }
}

/// No bag has more slots.
pub const MOST_SLOTS: u32 = 512;

pub fn register(world: &mut World) {
    world.register::<Bag>();
    world.register::<Making>();
    world.register_list::<Slot>();
    swap::register(world);
}

/// Why something with items did not happen. Its text is for the player.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Why {
    NoBag,
    Empty,
    TooHeavy,
    NoRoom,
    Missing(u16),
    WrongPlace,
    Busy,
    Unknown,
    NoTrade,
    Changed,
}

impl std::fmt::Display for Why {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(match self {
            Self::NoBag => "There is no bag",
            Self::Empty => "There is nothing",
            Self::TooHeavy => "That is too heavy",
            Self::NoRoom => "There is no room",
            Self::Missing(_) => "Something is missing",
            Self::WrongPlace => "That cannot be made here",
            Self::Busy => "Something else is being made",
            Self::Unknown => "There is no such thing",
            Self::NoTrade => "Nobody is trading",
            Self::Changed => "The offer has changed",
        })
    }
}

/// The slots of a bag, exactly as many as it has.
fn slots(world: &World, who: Entity) -> Option<Vec<Slot>> {
    let count = world.get::<Bag>(who)?.slots.min(MOST_SLOTS) as usize;
    let mut slots = world.list::<Slot>(who).to_vec();
    // A bag that became smaller still has what was in it, until that is taken out.
    let used = slots.iter().rposition(|slot| slot.count > 0).map_or(0, |last| last + 1);
    slots.resize(count.max(used), Slot::default());
    Some(slots)
}

fn put(world: &mut World, who: Entity, slots: &[Slot]) {
    let clean = |slot: &Slot| if slot.count == 0 { Slot::default() } else { *slot };
    world.list_set(who, &slots.iter().map(clean).collect::<Vec<_>>());
}

/// Kilograms in a bag.
pub fn weight(world: &World, catalog: &Catalog, who: Entity) -> f32 {
    let each = world.list::<Slot>(who).iter().map(|slot| catalog.heavy(slot.kind) * f32::from(slot.count));
    // The sum of nothing is -0, and nobody wants to read that.
    each.sum::<f32>() + 0.0
}

pub fn count(world: &World, who: Entity, kind: u16) -> u32 {
    let of_kind = world.list::<Slot>(who).iter().filter(|slot| slot.kind == kind && kind != 0);
    of_kind.map(|slot| u32::from(slot.count)).sum()
}

/// How many more of a kind a bag can carry.
fn liftable(world: &World, catalog: &Catalog, who: Entity, kind: u16) -> u32 {
    let (most, each) = (world.get_or_default::<Bag>(who).most, catalog.heavy(kind));
    if each <= 0.0 {
        return u32::MAX;
    }
    // A little more, because sums of weights are never exact.
    ((most - weight(world, catalog, who)) / each + 1e-3).max(0.0) as u32
}

/// Puts items into a bag: on stacks of the same first, then into empty slots. Returns how many did not fit.
pub fn give(world: &mut World, catalog: &Catalog, who: Entity, kind: u16, count: u32) -> u32 {
    let (Some(item), Some(mut slots)) = (catalog.item(kind), slots(world, who)) else { return count };
    let room = world.get_or_default::<Bag>(who).slots.min(MOST_SLOTS) as usize;
    let fits = count.min(liftable(world, catalog, who, kind));
    let mut left = fits;
    for empty in [false, true] {
        for slot in slots.iter_mut().take(room) {
            let same = slot.kind == kind && slot.count > 0 && slot.wear == 0.0;
            if left > 0 && (if empty { slot.count == 0 } else { same }) {
                let more = left.min(u32::from(item.stack.saturating_sub(slot.count))) as u16;
                *slot = Slot { kind, count: slot.count + more, wear: 0.0 };
                left -= u32::from(more);
            }
        }
    }
    put(world, who, &slots);
    count - fits + left
}

/// Takes items out of a bag, the smallest stacks first. All of them or, if there are not enough, none.
pub fn take(world: &mut World, who: Entity, kind: u16, wanted: u32) -> bool {
    let Some(mut slots) = slots(world, who) else { return false };
    if kind == 0 || count(world, who, kind) < wanted {
        return false;
    }
    let mut order: Vec<usize> = (0..slots.len()).filter(|i| slots[*i].kind == kind).collect();
    order.sort_by_key(|i| (slots[*i].count, *i));
    let mut left = wanted;
    for i in order {
        let some = left.min(u32::from(slots[i].count)) as u16;
        slots[i].count -= some;
        left -= u32::from(some);
    }
    put(world, who, &slots);
    true
}

/// Moves up to `most` items from one slot to another, in the same bag or in another. Two different stacks change places if all
/// of the first one is moved. Returns how many went. The numbers can come from a browser: ones that make no sense do nothing.
///
/// # Errors
/// If nothing can be moved. Then nothing has changed.
pub fn shift(
    world: &mut World,
    catalog: &Catalog,
    from: (Entity, usize),
    to: (Entity, usize),
    most: u16,
) -> Result<u16, Why> {
    let mut source = slots(world, from.0).ok_or(Why::NoBag)?;
    let mut target = slots(world, to.0).ok_or(Why::NoBag)?;
    let one = from.0 == to.0;
    let room = world.get_or_default::<Bag>(to.0).slots as usize;
    let moved = source.get(from.1).copied().filter(|slot| slot.count > 0 && most > 0).ok_or(Why::Empty)?;
    let there = target.get(to.1).copied().filter(|_| to.1 < room).ok_or(Why::NoRoom)?;
    let item = catalog.item(moved.kind).ok_or(Why::Unknown)?;
    if one && from.1 == to.1 {
        return Ok(0);
    }
    let wanted = moved.count.min(most);
    let same = there.kind == moved.kind && there.wear == moved.wear;
    let (gone, arrived, back) = if there.count == 0 || same {
        let some = wanted.min(item.stack.saturating_sub(there.count));
        if some == 0 {
            return Err(Why::NoRoom);
        }
        let lift = if one { u32::MAX } else { liftable(world, catalog, to.0, moved.kind) };
        let some = u32::from(some).min(lift) as u16;
        if some == 0 {
            return Err(Why::TooHeavy);
        }
        let arrived = Slot { count: there.count + some, ..moved };
        (some, arrived, Slot { count: moved.count - some, ..moved })
    } else if wanted == moved.count {
        // They change places, if each bag can carry what it gets.
        let heavy = |slot: &Slot| catalog.heavy(slot.kind) * f32::from(slot.count);
        let more = heavy(&moved) - heavy(&there);
        let fits = |who: Entity, more: f32| {
            more <= 0.0 || weight(world, catalog, who) + more <= world.get_or_default::<Bag>(who).most + 1e-3
        };
        if !one && !(fits(to.0, more) && fits(from.0, -more)) {
            return Err(Why::TooHeavy);
        }
        (moved.count, moved, there)
    } else {
        return Err(Why::NoRoom);
    };
    #[cfg(fault = "items_are_copied")]
    let back = moved;
    source[from.1] = back;
    if one {
        source[to.1] = arrived;
    } else {
        target[to.1] = arrived;
        put(world, to.0, &target);
    }
    put(world, from.0, &source);
    Ok(gone)
}

/// Uses an item up a little. Returns true when that was the end of it.
pub fn wear(world: &mut World, who: Entity, slot: usize, amount: f32) -> bool {
    let Some(mut slots) = slots(world, who) else { return false };
    let Some(used) = slots.get(slot).copied().filter(|used| used.count > 0) else { return false };
    let wear = used.wear + if amount.is_finite() { amount.max(0.0) } else { 0.0 };
    // A stack has one number for all, so things that wear out should have a stack of 1.
    let over = wear >= 1.0;
    slots[slot] =
        if over { Slot { count: used.count - 1, wear: 0.0, ..used } } else { Slot { wear, ..used } };
    put(world, who, &slots);
    over
}
