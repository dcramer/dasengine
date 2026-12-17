//! Moves parts of a world to a neighbour that has less to do. A game says which parts nothing outside can affect, and
//! the rest happens by itself: they travel as a ship does, with everyone inside, and are never lost or there twice.

use crate::{
    host::Rules,
    sim::Visitor,
    travel::{self, Depart, Here, Leaving, Route, all_inside},
};
use das_entity::{Entity, World};

das_entity::component! {
    /// A part of the world that may run on any of its servers, such as a star with its planets, a dungeon or an arena.
    /// It is a place without a place around it, and nothing outside may affect it or name anything in it. Set it in
    /// [`Rules::start`] on one of the servers. [`Rules::may_move`] can keep it where it is for a while.
    pub struct Movable {
        /// What it is called on all servers, from [`name_of`](crate::name_of).
        name: u64 = 0,
    }

    /// A [`Movable`] was here, and has gone to a neighbour.
    pub struct Elsewhere {
        name: u64 = 0,
        to: u64 = 0,
    }
}

/// Where a [`Movable`] is, as far as this server knows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Whereabouts {
    Here(Entity),
    /// This neighbour had it last. If it has gone on from there, that one knows where.
    There(u64),
    /// It has never been here. Ask the server where it started.
    Unknown,
}

/// Percent of a tick. A server that needs more than this looks for help, and one that has more to do gives none.
const HOT: u32 = 70;
/// So many seconds in a row, because a short peak passes by itself.
const FOR_LONG: u32 = 10;
/// Seconds until the next one may go. By then both servers know how much they have to do now.
const RESTS: u32 = 60;
/// Percent by which the busier of the two has to be better off. Otherwise parts would go back and forth.
const WORTH_IT: f32 = 10.0;
/// Somebody who plays costs about as much as so many things.
const PLAYER: f32 = 100.0;

pub(crate) fn register(world: &mut World) {
    world.register::<Movable>();
    world.register::<Elsewhere>();
}

/// Where a part of the world is that may have moved.
pub fn whereabouts(world: &World, name: u64) -> Whereabouts {
    if let Some((who, _)) = world.view::<&Movable>().find(|(_, movable)| movable.name == name) {
        return Whereabouts::Here(who);
    }
    let record = world.view::<&Elsewhere>().find(|(_, record)| record.name == name);
    record.map_or(Whereabouts::Unknown, |(_, record)| Whereabouts::There(record.to))
}

/// It has left for there, or with `None`, it has come.
pub(crate) fn note(world: &mut World, name: u64, to: Option<u64>) {
    let old = world.view::<&Elsewhere>().find(|(_, record)| record.name == name).map(|(who, _)| who);
    if let Some(old) = old {
        world.despawn(old);
    }
    if let Some(to) = to {
        world.spawn(Elsewhere { name, to });
    }
}

/// How busy a server is, in percent of the time that it has for a tick.
pub(crate) fn hear(world: &mut World, server: u64, percent: u8) {
    if let Some((who, here)) = here(world).filter(|(_, here)| here.name == server) {
        world.insert(who, Here { busy: percent.into(), ..here });
    } else if let Some((who, route)) = travel::route(world, server) {
        world.insert(who, Route { busy: percent, ..route });
    }
}

fn here(world: &World) -> Option<(Entity, Here)> {
    world.view::<&Here>().next().map(|(who, here)| (who, *here))
}

fn weight(world: &World, all: impl Iterator<Item = Entity>) -> f32 {
    all.map(|who| if world.has::<Visitor>(who) { PLAYER } else { 1.0 }).sum()
}

/// Call once a second. If this server has had too much to do for a while, it sends away what helps most.
pub(crate) fn balance<R: Rules>(world: &mut World) {
    let Some((who, old)) = here(world) else { return };
    let hot = if old.busy >= HOT { (old.hot + 1).min(FOR_LONG) } else { 0 };
    let rests = old.rests.saturating_sub(1);
    let now = Here { hot, rests, ..old };
    if now != old {
        world.insert(who, now);
    }
    #[cfg(not(fault = "parts_move_at_every_peak"))]
    if hot < FOR_LONG || rests > 0 {
        return;
    }
    let under_way = world.view::<&Leaving>().any(|(_, parcel)| parcel.kind == travel::THINGS);
    let open = world.view::<&Route>().filter(|(_, route)| route.open);
    let Some(to) = open.map(|(_, route)| *route).min_by_key(|route| (route.busy, route.to)) else { return };
    if under_way {
        return;
    }
    let mut parts: Vec<(u64, Entity)> =
        world.view::<&Movable>().map(|(part, movable)| (movable.name, part)).collect();
    parts.sort_unstable();
    let whole = weight(world, world.entities());
    let (ours, theirs) = (now.busy as f32, f32::from(to.busy));
    let mut best: Option<(f32, Entity)> = None;
    for (_, part) in parts {
        let share = ours * weight(world, all_inside(world, part).into_iter()) / whole.max(1.0);
        let busier = (ours - share).max(theirs + share);
        #[cfg(fault = "a_part_goes_where_it_is_no_better")]
        let busier = busier - 100.0;
        if busier <= ours - WORTH_IT
            && best.is_none_or(|(least, _)| busier < least)
            && R::may_move(world, part)
        {
            best = Some((busier, part));
        }
    }
    if let Some((_, what)) = best {
        world.insert(who, Here { hot: 0, rests: RESTS, ..now });
        world.tell(Depart { what, to: to.to, with: Vec::new() });
    }
}

/// Something came that will change how much there is to do, so nothing leaves before that is known.
pub(crate) fn rest(world: &mut World) {
    if let Some((who, old)) = here(world) {
        world.insert(who, Here { hot: 0, rests: RESTS, ..old });
    }
}
