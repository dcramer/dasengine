//! Ships and loose things that get inside another place, such as the space around a planet, or out of it.

use crate::{Driven, Mass, Moving, step::balance};
use das_entity::{Entity, World};
use das_math::{DVec3, Vec3};
use das_place::{Inside, Place, Spot, between, seen_from};

/// How far out something has to be before it belongs to the place around, in metres. Or it would go back and forth.
const PAST: f64 = 0.5;

/// Lets everything loose go over into the place that it is in now. Seen from outside, nothing changes.
pub(crate) fn cross_places(world: &mut World) {
    let open = world.view::<(&Inside, &Spot, &Place)>().filter(|(_, (inside, ..))| inside.loose);
    let open: Vec<(Entity, Inside, Entity)> =
        open.map(|(place, (inside, spot, _))| (place, *inside, spot.place)).collect();
    if open.is_empty() {
        return;
    }
    let mut going: Vec<(Entity, Entity)> = Vec::new();
    for (who, (_, spot)) in world.view::<(&Mass, &Spot)>() {
        let own = open.iter().find(|(place, ..)| *place == spot.place);
        let out = own.filter(|(_, inside, _)| !inside.holds(spot.at, PAST)).map(|(.., around)| *around);
        let into = || {
            let near = open.iter().filter(|(place, _, around)| *around == spot.place && *place != who);
            let mut near =
                near.filter(|(place, inside, _)| inside.holds(seen_from(world, spot, *place).0, 0.0));
            near.next().map(|(place, ..)| *place)
        };
        if let Some(to) = out.or_else(into) {
            going.push((who, to));
        }
    }
    going.sort_unstable();
    for (who, to) in going {
        cross(world, who, to);
    }
}

fn cross(world: &mut World, who: Entity, to: Entity) {
    let Some(spot) = world.get::<Spot>(who).copied() else { return };
    let mass = world.get_or_default::<Mass>(who);
    let frame = between(world, spot.place, to);
    let faster = |at: DVec3, velocity: Vec3| frame.velocity_at(at) + frame.direction(velocity);
    #[cfg(fault = "ships_stop_at_a_planet")]
    let faster = |at: DVec3, _: Vec3| frame.velocity_at(at);
    let middle = spot.at + spot.turn.turn(balance(world, who, &mass)).wide();
    let place = world.get::<Place>(who).copied();
    if let Some(mut moving) = world.get::<Moving>(who).copied() {
        moving.velocity = faster(middle, moving.velocity);
        moving.spin = frame.spin + frame.direction(moving.spin);
        if let Some(place) = place {
            // What a rule changed since the last tick stays changed.
            moving.given = faster(spot.at, place.velocity) - frame.direction(place.velocity - moving.given);
        }
        world.insert(who, moving);
    }
    if let Some(driven) = world.get::<Driven>(who).copied() {
        world.insert(who, Driven { velocity: faster(middle, driven.velocity), ..driven });
    }
    if let Some(place) = place {
        let (velocity, spin) = (faster(spot.at, place.velocity), frame.spin + frame.direction(place.spin));
        world.insert(who, Place { velocity, spin, ..place });
    }
    let turn = (frame.turn * spot.turn).normalized();
    world.insert(who, Spot { at: frame.point(spot.at), place: to, turn });
}
