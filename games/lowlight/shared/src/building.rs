//! Where a building may stand. The server decides with it, and the overseer's page shows it beforehand.

use crate::{BROOD, Building, WARDENS, Well, kinds::Plan, map, side_of};
use das_combat::Health;
use das_entity::{Entity, World};
use das_math::{DVec3, Quat, Vec3};
use das_movement::{Legs, Walker};
use das_physics::{Form, Space, What, layer};
use das_place::Spot;

/// A friend must be this close to where something is placed.
const NEAR: f64 = 16.0;
/// How far the brood's own buildings reach, for new ones.
const GROWS: f64 = 18.0;
/// Pumps and roots go onto a well that is this close.
const ON_WELL: f64 = 3.0;

/// Where it would really stand if somebody pointed here: on the floor, or on the well.
pub fn stands_at(world: &World, plan: &Plan, point: DVec3) -> Option<DVec3> {
    let at = DVec3::new(point.x, 0.0, point.z);
    if !plan.on_well {
        return Some(at);
    }
    let wells = world.view::<(&Well, &Spot)>().map(|(_, (_, spot))| spot.at);
    let near = wells.min_by(|a, b| a.distance(at).total_cmp(&b.distance(at)));
    near.filter(|well| well.distance(at) <= ON_WELL)
}

pub fn can_stand(world: &World, space: &Space, plan: &Plan, side: u32, at: DVec3, station: Entity) -> bool {
    if map::room_at(at.x as f32, at.z as f32) == 0 {
        return false;
    }
    let friend = |(who, (spot, _)): (Entity, (&Spot, &Health))| {
        let near = if side == BROOD && !plan.on_well { GROWS } else { NEAR };
        let building = world.get::<Building>(who);
        // The brood grows from what has grown. The wardens build where one of them stands.
        let counts = building
            .map_or(side == WARDENS || plan.on_well, |building| side == BROOD && building.done >= 1.0);
        counts && side_of(world, who) == side && spot.at.distance(at) < near
    };
    let near = world.view::<(&Spot, &Health)>().any(friend);
    // Whoever of the own side stands on a well steps aside. An enemy on it is in the way.
    near && blockers(world, space, at, Quat::NONE, plan.size, station)
        .iter()
        .all(|who| plan.on_well && world.has::<Walker>(*who) && side_of(world, *who) == side)
}

/// Those of the own side who stand where something is about to be, and where each can go instead.
pub fn steps_aside(
    world: &World,
    space: &Space,
    plan: &Plan,
    at: DVec3,
    station: Entity,
) -> Vec<(Entity, DVec3)> {
    let on_it = blockers(world, space, at, Quat::NONE, plan.size, station);
    let people = on_it.into_iter().filter(|who| world.has::<Walker>(*who));
    people
        .filter_map(|who| {
            let (spot, legs) = (world.get::<Spot>(who)?, world.get::<Legs>(who)?);
            let away = plan.size.x.max(plan.size.z) * 0.5 + legs.radius + 0.35;
            let around = (0..16).map(|n| {
                let angle = n as f32 / 16.0 * std::f32::consts::TAU;
                let to = Vec3::new(das_math::cos(angle), 0.0, das_math::sin(angle)) * away;
                DVec3::new(at.x, spot.at.y, at.z) + to.wide()
            });
            let size = Vec3::new(legs.radius * 2.0, legs.height, legs.radius * 2.0);
            let free = around.filter(|to| {
                blockers(world, space, *to, Quat::NONE, size, station).iter().all(|other| *other == who)
            });
            free.min_by(|a, b| a.distance(spot.at).total_cmp(&b.distance(spot.at))).map(|to| (who, to))
        })
        .collect()
}

/// Whether a body of this size fits somewhere, feet first.
pub fn fits(world: &World, space: &Space, at: DVec3, turn: Quat, size: Vec3, station: Entity) -> bool {
    blockers(world, space, at, turn, size, station).is_empty()
}

fn blockers(world: &World, space: &Space, at: DVec3, turn: Quat, size: Vec3, station: Entity) -> Vec<Entity> {
    let small = size - Vec3::new(0.02, 0.06, 0.02);
    let middle = at + DVec3::new(0.0, f64::from(size.y / 2.0) + 0.02, 0.0);
    let spot = Spot { at: middle, turn, place: station };
    space
        .touching(world, Form::block(small), &spot, 0.0, What::layers(layer::SOLID | layer::BODY))
        .into_iter()
        .map(|touch| touch.entity)
        .collect()
}
