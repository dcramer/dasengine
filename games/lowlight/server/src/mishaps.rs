//! What goes wrong in the station by itself, and what that does. What can, and how often, is in
//! `lowlight.incidents`, and the engine's `das_incidents` keeps its pace.

use crate::{builds, team};
use das_combat::Health;
use das_doors::Door;
use das_entity::{Entity, World};
use das_incidents::{Incident, News, cause, is_on};
use das_math::{DVec3, Vec3};
use das_physics::{Collider, form};
use das_place::Spot;
use lowlight_shared::{
    BROOD, Building, InRoom, Match, Player, Team, WARDENS,
    failure::{self, PAYS},
    kinds, map,
    mishaps::{BOOK, CLOUD, Mishap, REACH, STEAM},
    side_of,
    studies::gift,
};

/// What each gets who helped to mend something.
const THANKS: f32 = 3.0;

pub fn begin(world: &mut World) {
    das_incidents::begin(world, &BOOK);
    let clouds: Vec<_> = world.view::<&Cloud>().map(|(who, _)| who).collect();
    for who in clouds {
        world.despawn(who);
    }
}

das_entity::component! {
    /// Steam before a burst pipe, which nobody sees through.
    pub struct Cloud {
        of: Entity = Entity::NONE,
    }
}

fn station_spot(world: &World, at: Vec3) -> Spot {
    Spot { at: at.wide(), place: crate::station(world), ..Spot::default() }
}

fn spots(world: &World, name: &str) -> Vec<(u32, Spot)> {
    let home = crate::team(world, lowlight_shared::WARDENS).map_or(1, |(_, team)| team.home);
    let boxes = || {
        let all = world.view::<(&Building, &Spot)>();
        let works = all.filter(|(_, (it, _))| it.kind == kinds::POWER && it.done >= 1.0);
        works.map(|(_, (it, spot))| (it.room, *spot)).filter(|(room, _)| *room != home)
    };
    match name {
        "pipe" => {
            let pipes = map::leaks().into_iter().filter(|leak| leak.kind == "leak");
            pipes
                .map(|leak| {
                    (
                        map::room_at(leak.at.x + leak.way.x, leak.at.z + leak.way.z),
                        station_spot(world, leak.at),
                    )
                })
                .collect()
        }
        // Only one that nobody goes through just now, or it would shut in their face.
        "door" => {
            let doors = world.view::<(&Door, &InRoom, &Spot)>();
            doors
                .filter(|(_, (door, ..))| door.open == 0.0 && door.powered && !door.locked)
                .map(|(_, (_, of, spot))| (of.room, *spot))
                .collect()
        }
        "machine" => (3..=map::ROOMS.len() as u32)
            .filter(|room| gift(*room).is_some() && world.view::<&Team>().any(|(_, team)| team.holds(*room)))
            .filter_map(|room| {
                let [x, z] = map::ROOMS.get(room as usize - 1)?.well;
                Some((room, station_spot(world, Vec3::new(x, 0.0, z))))
            })
            .collect(),
        "short" => boxes().collect(),
        "reactor" => vec![(0, station_spot(world, failure::PANEL.narrow()))],
        _ => Vec::new(),
    }
}

/// Whether nobody gets anything out of a room for now.
pub fn is_broken(world: &World, room: u32) -> bool {
    is_on(world, &BOOK, "machine", room)
}

/// Whether a short circuit took the power of a room.
pub fn is_shorted(world: &World, room: u32) -> bool {
    is_on(world, &BOOK, "short", room)
}

/// For a story or a test: makes it happen now, in the first place where it can.
pub fn happens(world: &mut World, name: &str) -> Option<Entity> {
    let (area, spot) = *spots(world, name).first()?;
    let who = cause(world, &BOOK, name, area, spot)?;
    prepare(world, who);
    Some(who)
}

/// Whom it concerns, so that they can mend it.
pub fn may_mend(world: &World, incident: &Incident, side: u32) -> bool {
    match Mishap::of(incident) {
        Some(Mishap::Machine) => {
            team(world, side).is_some_and(|(_, team)| team.holds(incident.area)) || {
                // Broken, it is not held by anybody. Whoever has the well has the machine.
                let mut wells = world.view::<(&Building, &das_combat::Side)>();
                wells.any(|(_, (it, of))| {
                    it.room == incident.area
                        && of.number == side
                        && matches!(it.kind, kinds::PUMP | kinds::ROOT)
                })
            }
        }
        Some(Mishap::Short | Mishap::Reactor) => side == WARDENS,
        Some(Mishap::Pipe) => true,
        _ => false,
    }
}

/// The reactor's warning is known to everybody, also to what only asks the match.
fn prepare(world: &mut World, who: Entity) {
    let Some(incident) = world.get::<Incident>(who).copied() else { return };
    if Mishap::of(&incident) == Some(Mishap::Reactor) {
        world.each::<&mut Match>(|_, mut game| (game.fails_at, game.restarted) = (incident.starts, 0.0));
    }
}

fn starts(world: &mut World, who: Entity) {
    let (Some(incident), Some(spot)) = (world.get::<Incident>(who).copied(), world.get::<Spot>(who).copied())
    else {
        return;
    };
    match Mishap::of(&incident) {
        Some(Mishap::Pipe) => {
            let leak = map::leaks().into_iter().find(|leak| leak.at.wide().distance(spot.at) < 0.1);
            let way =
                leak.map_or(Vec3::Y, |leak| Vec3::new(leak.way.x, 0.0, leak.way.z).direction_or(Vec3::Y));
            let at = DVec3::new(spot.at.x, 0.0, spot.at.z) + (way * (CLOUD * 0.5)).wide();
            let size = Vec3::new(CLOUD, CLOUD * 0.8, CLOUD);
            let middle = Vec3::new(0.0, size.y * 0.5, 0.0);
            world.spawn((
                Spot { at, ..spot },
                Collider { size, middle, form: form::CAPSULE, layers: STEAM },
                Cloud { of: who },
            ));
        }
        Some(Mishap::Short) => builds::light_up(world),
        _ => {}
    }
}

/// Whether the door here is jammed.
pub fn jams(world: &World, at: DVec3) -> bool {
    world.view::<(&Incident, &Spot)>().any(|(_, (it, spot))| {
        it.started && Mishap::of(it) == Some(Mishap::Door) && spot.at.distance(at) < 0.1
    })
}

fn ends(world: &mut World, incident: &Incident, mended: bool) {
    match Mishap::of(incident) {
        Some(Mishap::Pipe) => {
            let clouds =
                world.view::<&Cloud>().filter(|(_, cloud)| world.get::<Incident>(cloud.of).is_none());
            let clouds: Vec<_> = clouds.map(|(who, _)| who).collect();
            for who in clouds {
                world.despawn(who);
            }
        }
        Some(Mishap::Reactor) => {
            let winner = if mended { WARDENS } else { BROOD };
            world.each::<&mut Match>(|_, mut game| (game.fails_at, game.restarted) = (0, 0.0));
            world.each::<&mut Team>(|_, mut team| {
                if team.side == winner {
                    team.ore += PAYS;
                }
            });
        }
        _ => {}
    }
    builds::light_up(world);
}

pub fn work(world: &mut World, seconds: f32) {
    hands(world, seconds);
    for news in das_incidents::advance(world, &BOOK, &spots) {
        match news {
            News::Warns(who) => prepare(world, who),
            News::Starts(who) => starts(world, who),
            News::Ends { incident, mended, .. } => ends(world, &incident, mended),
        }
    }
    // Rooms follow each other when the reactor fails, and before that the light sags.
    let game = world.view::<&Match>().next().map(|(_, game)| *game).unwrap_or_default();
    if failure::power(&game, world.tick) != failure::Power::Good && world.tick.is_multiple_of(3) {
        builds::light_up(world);
    }
}

/// Whoever stands at something that is broken mends it. Two are twice as fast, and more do not help.
fn hands(world: &mut World, seconds: f32) {
    let all = world.view::<(&Incident, &Spot)>().filter(|(_, (it, _))| it.started);
    let all: Vec<_> = all.map(|(who, (it, spot))| (who, *it, spot.at)).collect();
    for (who, incident, at) in all {
        let reactor = Mishap::of(&incident) == Some(Mishap::Reactor);
        let reach = if reactor { failure::NEAR } else { REACH };
        let near = world.view::<(&Player, &Health, &Spot)>().filter(|(_, (player, _, spot))| {
            // A pipe may be up on a wall.
            let off = spot.at - at;
            !player.oversees && off.x.hypot(off.z) < reach && off.y.abs() < 5.0
        });
        let near: Vec<Entity> = near
            .map(|(who, _)| who)
            .filter(|person| may_mend(world, &incident, side_of(world, *person)))
            .collect();
        if near.is_empty() || !das_incidents::mend(world, &BOOK, who, near.len().min(2) as f32 * seconds) {
            continue;
        }
        let mended = world.get::<Incident>(who).map_or(0.0, |it| it.mended);
        if reactor {
            world.each::<&mut Match>(|_, mut game| game.restarted = mended);
        }
        if mended >= 1.0 {
            for person in near {
                if let Some(mut player) = world.get_mut::<Player>(person) {
                    player.points += THANKS;
                }
            }
        }
    }
}

/// The nearest thing that this side can mend, for a bot that has nothing better to do.
pub fn nearest(world: &World, side: u32, from: DVec3, far: f64) -> Option<DVec3> {
    let all = world
        .view::<(&Incident, &Spot)>()
        .filter(|(_, (it, spot))| it.started && spot.at.distance(from) < far && may_mend(world, it, side));
    let ats = all.map(|(_, (_, spot))| DVec3::new(spot.at.x, 0.0, spot.at.z));
    ats.min_by(|a, b| a.distance(from).total_cmp(&b.distance(from)))
}
