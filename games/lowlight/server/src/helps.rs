//! What overseers give at once: rounds, medicine, a look into a room, or the dark.

use crate::{builds, pay, station};
use das_entity::{Entity, World};
use das_game::{Lamp, Shape};
use das_math::{DVec3, Vec3};
use das_place::Spot;
use lowlight_shared::{
    Given,
    helps::{self, Does, REACH},
    map, note,
};

/// An overseer wants it there. Says how that went, as a [`note`].
pub fn give(world: &mut World, side: u32, number: u32, point: DVec3) -> u32 {
    let Some(help) = helps::help(number).filter(|help| help.side == side) else { return note::NOT_HERE };
    let room = map::room_at(point.x as f32, point.z as f32);
    if room == 0 {
        return note::NOT_HERE;
    }
    // Twice the same in one room is only a mistake.
    if world.view::<&Given>().any(|(_, given)| {
        given.help == number && given.room == room && matches!(help.does, Does::Shows | Does::Dark)
    }) {
        return note::TAKEN;
    }
    // The ring has power of its own.
    if help.does == Does::Dark && room == map::RING {
        return note::NOT_HERE;
    }
    if !pay(world, side, help.cost) {
        return note::TOO_POOR;
    }
    // A flare hangs under the roof, everything else lies on the floor.
    let up = if help.does == Does::Shows { 2.6 } else { 0.25 };
    let size =
        if help.does == Does::Rounds { Vec3::new(0.5, 0.3, 0.35) } else { Vec3::new(0.22, 0.22, 0.22) };
    let until = world.tick + help.seconds * 60;
    world.spawn((
        Spot { at: DVec3::new(point.x, up, point.z), place: station(world), ..Spot::default() },
        Given { help: number, side, room, until },
        Lamp {
            color: help.color,
            strength: help.bright,
            reach: if help.bright > 20.0 { 22.0 } else { 7.0 },
            ..Lamp::default()
        },
        Shape { size, rounding: 0.08, color: help.color, glow: 9.0, ..Shape::default() },
    ));
    if help.does == Does::Dark {
        builds::light_up(world);
    }
    note::DONE
}

/// Whether somebody took the power of a room for a while.
pub fn is_dark(world: &World, room: u32) -> bool {
    let mut all = world.view::<&Given>();
    all.any(|(_, given)| {
        given.room == room && helps::help(given.help).is_some_and(|help| help.does == Does::Dark)
    })
}

/// Where a side sees more for a while.
pub fn looks(world: &World) -> Vec<(Entity, u32, Spot)> {
    let all = world
        .view::<(&Given, &Spot)>()
        .filter(|(_, (given, _))| helps::help(given.help).is_some_and(|help| help.does == Does::Shows));
    all.map(|(who, (given, spot))| (who, given.side, *spot)).collect()
}

pub fn work(world: &mut World) {
    let all: Vec<_> = world.view::<&Given>().map(|(who, given)| (who, *given)).collect();
    for (who, given) in all {
        let Some(help) = helps::help(given.help) else { continue };
        if world.tick >= given.until {
            world.despawn(who);
            if help.does == Does::Dark {
                builds::light_up(world);
            }
            continue;
        }
        let left = given.until - world.tick;
        match help.does {
            Does::Rounds if left % 180 == 60 => builds::serve(world, who, given.side, REACH, 0.0, true),
            Does::Mends(more) if left.is_multiple_of(60) => {
                builds::serve(world, who, given.side, REACH, more, false);
            }
            _ => {}
        }
    }
}
