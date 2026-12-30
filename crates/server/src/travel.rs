//! One world over several servers. Each runs a part of it that cannot affect the others, such as a star system. A ship
//! goes from one to another with everything and everyone inside.
//!
//! Nothing is ever lost or there twice, also when a server dies on the way. What leaves is packed and stays in the old
//! world until the new one has it on its disk. Every parcel to a neighbour has a number, one more than the last, and only
//! one is under way at a time. So whoever gets one a second time knows it.

use crate::{Movable, Skill, balance, host::Rules, sim::Visitor};
use das_entity::{Entity, Party, World};
use das_math::Fingerprint;
use das_net::{Account, name_from};
use das_place::{Place, Spot};
use std::collections::BTreeSet;

das_entity::component! {
    /// The name of the server that runs this world, if it has neighbours. It is there before [`Rules::start`]. See
    /// [`name_of`](crate::name_of).
    pub struct Here {
        name: u64 = 0,
        /// Percent of the time for a tick that it needs. It is only told in steps of 5, and only if there are neighbours.
        busy: u32 = 0,
        /// Seconds for which it has been too busy, and seconds until it may send away something again.
        hot: u32 = 0,
        rests: u32 = 0,
        spare: u32 = 0,
    }

    /// The way to a neighbour.
    pub struct Route {
        to: u64 = 0,
        /// What the last parcel that came from there was like.
        last: u64 = 0,
        /// The numbers of the last parcel to there, and from there.
        sent: u32 = 0,
        came: u32 = 0,
        /// The tick when the last one to there was settled.
        settled: u32 = 0,
        /// Whether it answers. Only then can anything depart.
        open: bool = false,
        /// As in [`Here`], for the neighbour.
        busy: u8 = 0,
        spare: u16 = 0,
    }

    /// A parcel that has not arrived yet, as far as we know. What is in it is a list of [`Eight`] bytes.
    pub struct Leaving {
        to: u64 = 0,
        number: u32 = 0,
        kind: u32 = 0,
        size: u32 = 0,
        since: u32 = 0,
    }

    /// Eight packed bytes. Not one `u64`, so that forgetting an account never changes a parcel on its way.
    pub struct Eight {
        first: u32 = 0,
        second: u32 = 0,
    }

    /// Somebody went to a neighbour, and is sent on when they come here.
    pub struct Gone {
        account: u64 = 0,
        to: u64 = 0,
        number: u32 = 0,
        spare: u32 = 0,
    }
}

pub(crate) const THINGS: u32 = 0;
pub(crate) const FORGET: u32 = 1;

/// Tell this with [`World::tell`], and at the end of the tick something leaves for a neighbour, with everything that is
/// inside it. If there is no open [`Route`], it stays, and that is named as a mistake.
#[derive(Clone, Debug, PartialEq)]
pub struct Depart {
    pub what: Entity,
    pub to: u64,
    /// What else goes along because it belongs to them, and is not inside.
    pub with: Vec<Entity>,
}

/// What has come from a neighbour. See [`Rules::arrive`].
#[derive(Clone, Debug, PartialEq)]
pub struct Arrived {
    pub from: u64,
    /// It could not go there, and is back.
    pub is_back: bool,
    /// The first is what departed.
    pub party: Party,
}

/// What goes from one server to another.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Parcel {
    pub number: u32,
    pub kind: u32,
    /// The tick when it was put out. Only its sender cares.
    pub since: u32,
    /// What shows that somebody is one of those in it.
    pub tickets: Vec<(Entity, String)>,
    pub bytes: Vec<u8>,
}

/// What became of a parcel.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Answer {
    Kept,
    /// It has to come back. `came` is the last number that was right.
    Refused {
        came: u32,
        why: String,
    },
}

/// Something that departed, and who of it.
pub(crate) struct Departed {
    pub to: u64,
    pub number: u32,
    pub who: Vec<Entity>,
}

/// What came in a tick, and what to tell the neighbour.
pub(crate) enum Came {
    Things(Arrived, u32),
    Answer { from: u64, number: u32, answer: Answer },
}

pub(crate) fn register(world: &mut World) {
    world.register::<Here>();
    world.register::<Route>();
    world.register::<Leaving>();
    world.register::<Gone>();
    world.register_list::<Eight>();
    balance::register(world);
}

pub(crate) fn route(world: &World, to: u64) -> Option<(Entity, Route)> {
    world.view::<&Route>().find(|(_, route)| route.to == to).map(|(who, route)| (who, *route))
}

/// The server where somebody went, and the number of the parcel they were in.
pub(crate) fn gone(world: &World, who: Account) -> Option<(Entity, Gone)> {
    let mut all = world.view::<&Gone>();
    all.find(|(_, gone)| !who.is_guest() && gone.account == who.0).map(|(record, gone)| (record, *gone))
}

pub(crate) fn neighbour(world: &mut World, to: u64, open: bool) {
    match route(world, to) {
        Some((who, route)) => world.insert(who, Route { open, ..route }),
        None => !world.spawn(Route { to, open, ..Route::default() }).is_none(),
    };
}

/// Something and everything inside it, however deep.
pub fn all_inside(world: &World, what: Entity) -> Vec<Entity> {
    let mut all = vec![what];
    let mut places = BTreeSet::from([what]);
    let mut from = 0;
    while from < all.len() {
        from = all.len();
        let new: Vec<Entity> = world
            .view::<&Spot>()
            .filter(|(who, spot)| *who != what && places.contains(&spot.place) && !places.contains(who))
            .map(|(who, _)| who)
            .collect();
        // Only what is a place itself can have more inside.
        places = new.iter().copied().filter(|who| world.has::<Place>(*who)).collect();
        all.extend(new);
        if places.is_empty() {
            break;
        }
    }
    all
}

fn stamp(kind: u32, bytes: &[u8]) -> u64 {
    let mut print = Fingerprint::new();
    print.add_u32(kind);
    print.add_bytes(bytes);
    print.finish()
}

/// Puts a parcel where it waits until the neighbour has it. Returns its number.
fn put_out(world: &mut World, (who, route): (Entity, Route), kind: u32, bytes: &[u8]) -> u32 {
    let number = route.sent + 1;
    world.insert(who, Route { sent: number, ..route });
    let parcel = Leaving { to: route.to, number, kind, size: bytes.len() as u32, since: world.tick };
    let parcel = world.spawn(parcel);
    let eights = bytes.chunks(8).map(|part| {
        let mut eight = [0; 8];
        eight[..part.len()].copy_from_slice(part);
        let both = u64::from_le_bytes(eight);
        Eight { first: both as u32, second: (both >> 32) as u32 }
    });
    world.list_set(parcel, &eights.collect::<Vec<_>>());
    number
}

pub(crate) fn contents(world: &World, parcel: Entity, size: u32) -> Vec<u8> {
    let both = |eight: &Eight| (u64::from(eight.second) << 32 | u64::from(eight.first)).to_le_bytes();
    let mut bytes: Vec<u8> = world.list::<Eight>(parcel).iter().flat_map(both).collect();
    bytes.truncate(size as usize);
    bytes
}

fn accounts(world: &World, all: impl Iterator<Item = Entity>) -> Vec<u64> {
    all.filter_map(|who| world.get::<Visitor>(who))
        .map(|visitor| visitor.account)
        .filter(|who| *who != 0)
        .collect()
}

/// Packs what the rules want to send away.
pub(crate) fn depart(world: &mut World, problems: &mut Vec<String>) -> Vec<Departed> {
    let mut departed = Vec::new();
    for Depart { what, to, with } in world.hear::<Depart>() {
        let open = route(world, to).filter(|(_, route)| route.open);
        let Some(way) = open.filter(|_| world.is_alive(what)) else {
            let why =
                "there is nothing to depart, or no open Route to there. Look for one with open == true first";
            problems.push(format!("{what} cannot depart to \"{}\": {why}", name_from(to)));
            continue;
        };
        let mut all = all_inside(world, what);
        for more in with {
            if world.is_alive(more) && !all.contains(&more) {
                all.push(more);
            }
        }
        let bytes = world.pack(&all);
        let number = put_out(world, way, THINGS, &bytes);
        for account in accounts(world, all.iter().copied()) {
            if let Some((old, _)) = gone(world, Account(account)) {
                world.despawn(old);
            }
            world.spawn(Gone { account, to, number, spare: 0 });
        }
        if let Some(name) = world.get::<Movable>(what).map(|movable| movable.name) {
            balance::note(world, name, Some(to));
        }
        all.iter().for_each(|who| _ = world.despawn(*who));
        departed.push(Departed { to, number, who: all });
    }
    departed
}

/// Lets something in, or says why not.
fn unpack<R: Rules>(world: &mut World, from: u64, bytes: &[u8], is_back: bool) -> Result<Arrived, String> {
    let party = world.unpack(bytes)?;
    if party.all.is_empty() {
        return Err("nothing was in it".to_owned());
    }
    // Whoever comes back was here a moment ago, so they always may.
    if !is_back && world.view::<&Visitor>().count() > R::MOST_PLAYERS {
        party.all.iter().for_each(|(_, new)| _ = world.despawn(*new));
        return Err("too many people are there".to_owned());
    }
    for account in accounts(world, party.all.iter().map(|(_, new)| *new)) {
        if let Some((record, _)) = gone(world, Account(account)) {
            world.despawn(record);
        }
    }
    let parts = party.all.iter().filter_map(|(_, new)| world.get::<Movable>(*new));
    let parts: Vec<u64> = parts.map(|movable| movable.name).collect();
    if !parts.is_empty() {
        parts.into_iter().for_each(|name| balance::note(world, name, None));
        balance::rest(world);
    }
    let arrived = Arrived { from, is_back, party };
    R::arrive(world, &arrived);
    Ok(arrived)
}

/// A parcel from a neighbour, perhaps not for the first time.
pub(crate) fn arrive<R: Rules>(
    world: &mut World,
    (from, number, kind): (u64, u32, u32),
    bytes: &[u8],
) -> Vec<Came> {
    let answer = |answer| Came::Answer { from, number, answer };
    // Whoever may send something is checked before. A server that has just started has not heard from them yet.
    if route(world, from).is_none() {
        neighbour(world, from, false);
    }
    let Some((who, route)) = route(world, from) else { return Vec::new() };
    let stamp = stamp(kind, bytes);
    #[cfg(not(fault = "a_ship_arrives_twice"))]
    if number == route.came && stamp == route.last {
        return vec![answer(Answer::Kept)];
    }
    #[cfg(not(fault = "a_ship_arrives_twice"))]
    if number <= route.came {
        let why = "its numbers have been used before. One of the two worlds is an older copy".to_owned();
        return vec![answer(Answer::Refused { came: route.came, why })];
    }
    let mut out = Vec::new();
    if kind == THINGS {
        match unpack::<R>(world, from, bytes, false) {
            Ok(arrived) => out.push(Came::Things(arrived, number)),
            Err(why) => return vec![answer(Answer::Refused { came: route.came, why })],
        }
    }
    world.insert(who, Route { came: number, last: stamp, ..route });
    out.push(answer(Answer::Kept));
    out
}

/// The neighbour has answered. What it did not want comes back.
pub(crate) fn settle<R: Rules>(
    world: &mut World,
    (to, number): (u64, u32),
    kept: bool,
    came: u32,
) -> Vec<Came> {
    let parcel = world.view::<&Leaving>().find(|(_, leaving)| leaving.to == to && leaving.number == number);
    let Some((parcel, leaving)) = parcel.map(|(parcel, leaving)| (parcel, *leaving)) else {
        return Vec::new();
    };
    let bytes = contents(world, parcel, leaving.size);
    world.despawn(parcel);
    if let Some((who, route)) = route(world, to) {
        world.insert(who, Route { sent: route.sent.max(came), settled: world.tick, ..route });
    }
    if kept {
        return Vec::new();
    }
    if leaving.kind == FORGET {
        // They promised to forget somebody, so this has to get there.
        if let Some(way) = route(world, to) {
            put_out(world, way, FORGET, &bytes);
        }
        return Vec::new();
    }
    let back = unpack::<R>(world, to, &bytes, true).expect("we packed it ourselves");
    vec![Came::Things(back, number)]
}

/// Tells the neighbours to forget somebody. `from` is who told us, or 0 if they asked here.
pub(crate) fn spread_forget(world: &mut World, who: Account, from: u64) {
    let trace = gone(world, who);
    if let Some((record, _)) = trace {
        world.despawn(record);
    }
    // Where nothing is known, nobody has to be told, so this ends.
    if from != 0 && trace.is_none() {
        return;
    }
    let ways: Vec<(Entity, Route)> = world.view::<&Route>().map(|(who, route)| (who, *route)).collect();
    for way in ways.into_iter().filter(|(_, route)| route.to != from) {
        put_out(world, way, FORGET, &who.0.to_le_bytes());
    }
}

/// The oldest parcel to a neighbour, if that was put out by this tick. The one before it must have been settled by then.
/// Otherwise a server that dies now would send that again after this one, and the neighbour would no longer know it.
pub(crate) fn first_out(world: &World, to: u64, by: u32) -> Option<(Entity, Leaving)> {
    let mine = world.view::<&Leaving>().filter(|(_, leaving)| leaving.to == to);
    let first = mine.min_by_key(|(_, leaving)| leaving.number)?;
    #[cfg(not(fault = "the_next_ship_does_not_wait"))]
    let settled = route(world, to).map_or(0, |(_, route)| route.settled);
    #[cfg(fault = "the_next_ship_does_not_wait")]
    let settled = 0;
    (first.1.since.max(settled) <= by).then_some((first.0, *first.1))
}

/// How good those are who came.
pub(crate) fn skills(world: &World, arrived: &Arrived) -> Vec<(Account, Skill)> {
    let all = arrived.party.all.iter().filter_map(|(_, who)| {
        Some((Account(world.get::<Visitor>(*who)?.account), *world.get::<Skill>(*who)?))
    });
    all.filter(|(who, _)| !who.is_guest()).collect()
}
