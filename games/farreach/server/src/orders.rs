//! What players ask for.

use crate::{Charges, Station, animals, keeper, ships, stars, start};
use das_entity::{Entity, World};
use das_forces::burst;
use das_ground::{Land, dig, fill, topple, topple_around};
use das_machines::{Why, blast, build, look_at, remove};
use das_math::Random;
use das_movement::Walker;
use das_net::{announce, announce_to};
use das_physics::{Space, What, layer};
use das_place::{Spot, seen_from};
use farreach_shared::{
    Asked, Boom, Dug, FAR, Haul, Mounts, Noise, Note, Pilot, REACH, SuitLamp, WOOD, arm_ahead, button,
    door_ahead, noise, sight, why,
};

/// Ticks between two charges.
const RELOAD: u32 = 45;
/// Metres.
const BLAST: f32 = 3.2;

pub fn carry_out(world: &mut World) {
    for Mounts { player, mount } in world.hear::<Mounts>() {
        das_movement::get_on(world, player, mount);
    }
    for asked in world.hear::<Asked>() {
        let on = |button: u32| asked.buttons & button != 0;
        if on(button::HOME) {
            go_home(world, asked.player);
            continue;
        }
        if on(button::USE) {
            keeper::greet(world, asked.player);
            if let Some(arm) = arm_ahead(world, asked.player) {
                ships::use_arm(world, arm);
            } else if let Some((ship, door)) = door_ahead(world, asked.player) {
                ships::use_door(world, ship, door);
            }
        }
        if on(button::STAR) {
            stars::ask(world, asked.player);
            continue;
        }
        if on(button::LAMP) && world.remove::<SuitLamp>(asked.player).is_none() {
            world.insert(asked.player, SuitLamp {});
        }
        let Some(eyes) = sight(world, asked.player) else { continue };
        if on(button::BUILD) || on(button::TAKE) {
            let done = if on(button::BUILD) { put(world, &eyes, asked) } else { take(world, &eyes) };
            match done {
                Ok(what) => {
                    let ahead = Spot { at: eyes.at + (eyes.turn.forward() * 2.0).wide(), ..eyes };
                    announce(world, ahead, 40.0, Entity::NONE, Noise { what, loud: 1.0 });
                }
                Err(why) => announce_to(world, asked.player, Note { why }),
            }
        }
        if on(button::DIG) || on(button::POUR) {
            work_the_ground(world, asked.player, &eyes, on(button::POUR));
        }
        if on(button::BLAST) {
            fire(world, asked.player, &eyes);
        }
    }
}

fn put(world: &mut World, eyes: &Spot, asked: Asked) -> Result<u32, u32> {
    let target = look_at(world, eyes, eyes.turn.forward() * REACH).ok_or(why::NOTHING_THERE)?;
    let part = asked.choice.part(&target).ok_or(why::NOTHING_THERE)?;
    match build(world, target.machine, part) {
        Ok(id) => {
            ships::fit(world, target.machine, id);
            ships::find_ships(world);
            Ok(noise::BUILT)
        }
        Err(Why::Taken(_)) => Err(why::NO_ROOM),
        Err(Why::InTheWay(_)) => Err(why::SOMEONE_THERE),
        Err(Why::NothingToHold) => Err(why::NOTHING_TO_HOLD),
        Err(Why::NoMachine | Why::UnknownKind(_)) => Err(why::NOTHING_THERE),
    }
}

fn take(world: &mut World, eyes: &Spot) -> Result<u32, u32> {
    let target = look_at(world, eyes, eyes.turn.forward() * REACH).ok_or(why::NOTHING_THERE)?;
    remove(world, target.machine, &[target.part]);
    Ok(noise::TAKEN)
}

/// Ticks between two bites of the drill, and how large they are.
const BITES: u32 = 10;
const BITE: f32 = 1.5;
const POURED: f32 = 1.3;

/// The drill and what it throws out again. It works for as long as the button is down.
fn work_the_ground(world: &mut World, player: Entity, eyes: &Spot, pours: bool) {
    let tick = world.tick;
    if world.get::<Charges>(player).is_some_and(|charges| charges.ready > tick) {
        return;
    }
    world.insert(player, Charges { ready: tick + BITES });
    match bite(world, player, eyes, pours) {
        Ok((spot, dug)) => announce(world, spot, 120.0, Entity::NONE, dug),
        Err(why) => {
            // Not ten times a second.
            world.insert(player, Charges { ready: tick + BITES * 4 });
            announce_to(world, player, Note { why });
        }
    }
}

fn bite(world: &mut World, player: Entity, eyes: &Spot, pours: bool) -> Result<(Spot, Dug), u32> {
    let way = eyes.turn.forward() * REACH;
    let space = world.derived::<Space>();
    let hit = space.ray(world, eyes, way, What::layers(layer::SOLID).but(player)).ok_or(why::NO_GROUND)?;
    let planet = hit.entity;
    if !world.has::<Land>(planet) {
        return Err(why::NO_GROUND);
    }
    let spot = Spot { at: eyes.at + (way * hit.part).wide(), ..*eyes };
    // Whoever drills into a trunk wants the tree, not the ground under it.
    if !pours {
        let (at, turn) = seen_from(world, &spot, planet);
        let push = turn.forward() * 3.0;
        if topple(world, planet, at, 0.35, push, f32::MAX).is_ok_and(|trunk| trunk.is_some()) {
            keeper::found(world, player, "log", 1);
            return Ok((spot, Dug { matter: WOOD, radius: 0.5, out: hit.normal }));
        }
    }
    let ahead =
        if pours { hit.normal * (POURED * 0.3) } else { way.direction_or(-hit.normal) * (BITE * 0.35) };
    let middle = seen_from(world, &Spot { at: spot.at + ahead.wide(), ..spot }, planet).0;
    let mut haul = world.get_or_default::<Haul>(player);
    let before = haul;
    let changed = if pours {
        let near = |(_, (walker, _)): &(Entity, (&Spot, &Walker))| {
            seen_from(world, walker, planet).0.distance(middle) < f64::from(POURED) + 1.6
        };
        if world.view::<(&Spot, &Walker)>().any(|one| near(&one)) {
            return Err(why::SOMEONE_THERE);
        }
        let most = haul.most();
        // A little less than a whole ball is enough, because ground is never dug out quite evenly.
        if *haul.of(most) < 3.0 {
            return Err(why::NOTHING_TO_POUR);
        }
        fill(world, planet, middle, POURED, most)
    } else {
        dig(world, planet, middle, BITE)
    };
    let changed = changed.map_err(|_| why::TOO_DEEP)?;
    for (matter, much) in &changed.matters {
        let hold = haul.of(*matter);
        *hold = (*hold + if pours { -much } else { *much }).max(0.0);
    }
    world.insert(player, haul);
    // Whole cubic metres leave a good piece.
    for (name, now, before) in [("stone", haul.rock, before.rock), ("ore", haul.ore, before.ore)] {
        keeper::found(world, player, name, (now.floor() - before.floor()).max(0.0) as u32);
    }
    let most = changed.matters.iter().max_by(|a, b| a.1.total_cmp(b.1)).map_or(1, |(matter, _)| *matter);
    let radius = if pours { POURED } else { BITE };
    Ok((spot, Dug { matter: u32::from(most), radius, out: hit.normal }))
}

/// A charge that flies so fast that it is there at once.
fn fire(world: &mut World, player: Entity, eyes: &Spot) {
    let tick = world.tick;
    if world.get::<Charges>(player).is_some_and(|charges| charges.ready > tick) {
        return;
    }
    world.insert(player, Charges { ready: tick + RELOAD });
    let space = world.derived::<Space>();
    let way = eyes.turn.forward() * FAR;
    let hit = space.ray(world, eyes, way, What::layers(layer::SOLID | layer::BODY).but(player));
    let part = hit.as_ref().map_or(1.0, |hit| hit.part);
    let flyer = animals::hit(world, eyes, way * part);
    let spot = match (&flyer, &hit) {
        (Some(flyer), _) => Spot { at: flyer.at, ..*eyes },
        // A little out of the wall, so that it reaches both sides.
        (None, Some(hit)) => Spot { at: eyes.at + (way * hit.part + hit.normal * 0.2).wide(), ..*eyes },
        (None, None) => return,
    };
    if let Some(hit) = hit.filter(|hit| flyer.is_none() && world.has::<Land>(hit.entity)) {
        // A crater. Where nobody can dig, a charge cannot either.
        let middle = seen_from(world, &spot, hit.entity).0;
        crate::fires::set(world, hit.entity, middle, BLAST * 1.4);
        topple_around(world, hit.entity, middle, BLAST * 1.5, 4e5, 12);
        if dig(world, hit.entity, middle, BLAST).is_ok_and(|dug| !dug.matters.is_empty()) {
            let matter = 1;
            announce(world, spot, 400.0, Entity::NONE, Dug { matter, radius: BLAST, out: hit.normal });
        }
    }
    blast(world, &spot, BLAST, 900.0, 6000.0);
    burst(world, &spot, BLAST * 1.5, 500.0);
    animals::blast(world, &spot, BLAST * 1.5);
    announce(world, spot, 400.0, Entity::NONE, Boom { size: BLAST });
}

fn go_home(world: &mut World, player: Entity) {
    let station = world.only::<Station>().unwrap_or(Entity::NONE);
    let mut random = Random::for_each_of(5, u64::from(world.tick), player.to_bits());
    let at = start(&mut random);
    das_movement::let_go(world, player);
    world.insert(player, Pilot::default());
    world.insert(player, Walker::default());
    world.insert(player, Spot { at, place: station, ..Spot::default() });
}
