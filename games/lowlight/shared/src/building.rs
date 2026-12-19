//! Where a building may stand. The server decides with it, and the overseer's page shows it beforehand.

use crate::{BROOD, Building, WARDENS, Well, kinds::Plan, map, side_of};
use das_combat::Health;
use das_entity::{Entity, World};
use das_math::{DVec3, Quat, Vec3};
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
    near && fits(world, space, at, Quat::NONE, plan.size, station)
}

/// Whether a body of this size fits somewhere, feet first.
pub fn fits(world: &World, space: &Space, at: DVec3, turn: Quat, size: Vec3, station: Entity) -> bool {
    let small = size - Vec3::new(0.02, 0.06, 0.02);
    let middle = at + DVec3::new(0.0, f64::from(size.y / 2.0) + 0.02, 0.0);
    let spot = Spot { at: middle, turn, place: station };
    space.touching(world, Form::block(small), &spot, 0.0, What::layers(layer::SOLID | layer::BODY)).is_empty()
}
