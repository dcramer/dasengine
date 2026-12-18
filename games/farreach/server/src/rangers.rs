//! Rangers on the green planet. They walk from one lookout to the next, over hills and around lakes and trees.

use crate::crew::person;
use das_entity::{Entity, World};
use das_ground::Lands;
use das_math::{DVec3, Quat, Vec3, cos, sin};
use das_physics::{Ground, water_over};
use das_place::Spot;
use das_residents::{Post, Resident};
use farreach_shared::tale::ROUTINES;

/// Metres from the ship to the lookouts. They lie in a spiral around it.
const NEAREST: f32 = 30.0;
const FURTHEST: f32 = 210.0;
const LOOKOUTS: usize = 9;
/// The routine of a ranger, see `story/farreach.routines`.
const RANGER: u32 = 3;

/// `ship` is a point on the ground.
pub fn settle(world: &mut World, planet: Entity, ship: DVec3) {
    let mut places = Vec::new();
    {
        let lands = world.derived::<Lands>();
        let Some(land) = lands.of(planet) else { return };
        let up = land.field().grid.up(ship);
        let ahead = up.cross(Vec3::X).direction_or(Vec3::Z);
        let side = up.cross(ahead);
        for turn in 0..200 {
            let part = places.len() as f32 / (LOOKOUTS - 1) as f32;
            let far = NEAREST + (FURTHEST - NEAREST) * part;
            let around = turn as f32 * 0.7;
            let at = land.first_surface(ship + ((ahead * cos(around) + side * sin(around)) * far).wide());
            let up = land.field().grid.up(at);
            // On dry and level ground with nothing right next to it.
            let (free, slope) = land.distance(at + (up * 1.2).wide());
            let dry = water_over(world, planet, at).is_none_or(|water| water < 0.0);
            if dry && free > 0.9 && slope.dot(up) > 0.9 {
                places.push((at, up, around));
            }
            if places.len() == LOOKOUTS {
                break;
            }
        }
    }
    for (i, (at, up, around)) in places.iter().enumerate() {
        let name = if i < 2 { "camp" } else { "hilltop" };
        let turn = Quat::between(Vec3::Y, *up) * Quat::around(Vec3::Y, -around);
        let kind = ROUTINES.post(name).unwrap_or_default();
        world.spawn((Spot { at: *at, place: planet, turn }, Post { kind, ..Post::default() }));
    }
    for (at, up, _) in places.iter().take(2) {
        let turn = Quat::between(Vec3::Y, *up);
        let spot = Spot { at: *at + (*up * 0.1).wide(), place: planet, turn };
        let ranger = person(world, spot, Vec3::new(0.92, 0.45, 0.20));
        world.insert(ranger, Resident { routine: RANGER, ..Resident::default() });
    }
}
