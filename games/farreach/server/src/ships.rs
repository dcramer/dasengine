//! Ships: their working parts, and what they do when nobody flies them.

use das_entity::{Entity, World};
use das_forces::Driven;
use das_game::Lamp;
use das_machines::{Arm, Machine, Machines, Part, PartOf, Steering, extend, open_door, send};
use das_math::{Quat, Vec3};
use das_net::announce;
use das_place::Spot;
use farreach_shared::{Helm, Noise, Pilot, fly, kinds, noise};
use std::collections::BTreeSet;

/// Adds the working parts of a new machine: helms and lamps.
pub fn fit_out(world: &mut World, machine: Entity) {
    let ids: Vec<u32> = world.list::<Part>(machine).iter().map(|part| part.id).collect();
    ids.into_iter().for_each(|id| fit(world, machine, id));
    find_ships(world);
}

/// Adds what works in one part.
pub fn fit(world: &mut World, machine: Entity, id: u32) {
    let machines = world.refresh::<Machines>();
    let Some(built) = machines.of(machine) else { return };
    let Some((part, (at, turn))) =
        built.part(id).and_then(|part| Some((part, built.spot_of(&machines, part)?)))
    else {
        return;
    };
    let spot = Spot { at: at.wide(), turn, place: machine };
    match part.kind {
        kinds::HELM => {
            world.spawn((spot, PartOf { part: id }, Helm {}));
        }
        kinds::LAMP => {
            let lamp =
                Lamp { color: Vec3::new(1.0, 0.86, 0.66), strength: 14.0, reach: 11.0, ..Lamp::default() };
            world.spawn((spot, PartOf { part: id }, lamp));
        }
        kinds::PISTON | kinds::ROTOR => {
            // Without room for its head it stays a block.
            let _ = extend(world, machine, id);
        }
        _ => {}
    }
}

/// Sends a piston out or back, and lets a rotor turn or stop.
pub fn use_arm(world: &mut World, arm: Entity) {
    let Some(Arm { goal, low, high, speed, .. }) = world.get::<Arm>(arm).copied() else { return };
    let far = if low < high { [low, high] } else { [0.0, speed] };
    let goal = if goal > (far[0] + far[1]) / 2.0 { far[0] } else { far[1] };
    send(world, arm, goal);
}

/// Opens or closes a door, and the ones right beside it with it.
pub fn use_door(world: &mut World, ship: Entity, door: u32) {
    let machines = world.derived::<Machines>();
    let Some(built) = machines.of(ship) else { return };
    let Some(own) = built.part(door).copied() else { return };
    let mut all = vec![own];
    let mut next = 0;
    while let Some(one) = all.get(next).copied() {
        next += 1;
        let cells: Vec<_> = built.cells_of(&machines, &one).into_iter().flatten().collect();
        for part in built.parts().iter().filter(|part| part.kind == kinds::DOOR) {
            let mut other = built.cells_of(&machines, part).into_iter().flatten();
            let beside =
                |a: [i32; 3]| cells.iter().any(|b| (0..3).map(|i| a[i].abs_diff(b[i])).sum::<u32>() == 1);
            if !all.iter().any(|known| known.id == part.id) && other.any(beside) {
                all.push(*part);
            }
        }
    }
    let mut moved = false;
    for part in &all {
        moved |= open_door(world, ship, part.id, !own.open);
    }
    if let Some((middle, _)) = built.spot_of(&machines, &own).filter(|_| moved) {
        let spot = Spot { at: middle.wide(), place: ship, ..Spot::default() };
        announce(world, spot, 40.0, Entity::NONE, Noise { what: noise::DOOR, loud: 0.8 });
    }
}

/// Whatever floats and has a helm can be flown.
pub fn find_ships(world: &mut World) {
    let with_helm: BTreeSet<Entity> =
        world.view::<(&Helm, &Spot)>().map(|(_, (_, spot))| spot.place).collect();
    for ship in with_helm {
        let floats = world.get::<Machine>(ship).is_some_and(|machine| !machine.anchored);
        if floats && !world.has::<Driven>(ship) {
            world.insert(ship, Driven::default());
        }
    }
}

/// Ships that nobody flies come to a stop.
pub fn rest(world: &mut World, seconds: f32) {
    let flown: BTreeSet<Entity> = world
        .view::<&Pilot>()
        .filter_map(|(player, _)| fly::flies(world, player))
        .map(|(ship, _)| ship)
        .collect();
    let idle: Vec<Entity> =
        world.view::<&Driven>().map(|(ship, _)| ship).filter(|s| !flown.contains(s)).collect();
    for ship in idle {
        if world.has::<Steering>(ship) {
            // Whoever got off has put the brake on.
            world.remove::<Steering>(ship);
        }
        if fly::rolls(world, ship) {
            continue;
        }
        let slow = |v: Vec3| v.length() < 0.02;
        let still = world.get::<Driven>(ship).is_some_and(|driven| slow(driven.velocity));
        let still = still && world.get::<das_place::Place>(ship).is_some_and(|place| slow(place.spin));
        if still {
            let old = world.get_or_default::<Driven>(ship);
            if old.drives() {
                world.insert(ship, Driven { force: Vec3::ZERO, twist: Vec3::ZERO, ..old });
            }
        } else {
            fly::drive(world, ship, Quat::NONE, Vec3::ZERO, Vec3::ZERO, seconds);
        }
    }
}
