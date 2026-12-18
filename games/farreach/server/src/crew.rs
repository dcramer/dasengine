//! The crew of the station. Each has a routine, see `story/farreach.routines`.

use das_entity::{Entity, World};
use das_math::{DVec3, Quat, Vec3};
use das_movement::{Legs, Walker, walk_all};
use das_paths::Walkable;
use das_physics::{Collider, form, layer};
use das_place::Spot;
use das_residents::{Now, Post, Resident, live};
use farreach_shared::{
    Pilot, Suit,
    tale::{Crew, ROUTINES},
};

/// Minutes that a day on the station takes.
const DAY: f64 = 24.0;
/// The world begins in the morning.
const MORNING: f64 = 8.0;
/// Metres. Further away nobody sees whether they really walk.
const NEAR: f32 = 80.0;

/// The kind of a post, where it is, and which way to look from there, in degrees to the left of -Z.
const POSTS: [(&str, [f64; 2], f32); 9] = [
    ("stores", [-6.6, 4.8], 180.0),
    ("stores", [-5.0, 7.0], 90.0),
    ("stores", [4.0, 3.6], 180.0),
    ("lookout", [8.0, -4.0], -90.0),
    ("lookout", [8.0, 1.0], -90.0),
    ("bench", [-7.2, -1.0], -90.0),
    ("rest", [6.0, 8.0], 60.0),
    ("rest", [4.6, 8.0], -60.0),
    ("rest", [5.3, 6.9], 180.0),
];

pub fn settle(world: &mut World, station: Entity) {
    let (low, high) = (Vec3::new(-11.0, -0.5, -11.0), Vec3::new(11.0, 5.0, 11.0));
    world.insert(station, Walkable { low, high, ..Walkable::default() });
    for (name, [x, z], left) in POSTS {
        // A little down, at what they do there.
        let down = Quat::around(Vec3::X, if name == "lookout" { 0.0 } else { -0.45 });
        let turn = Quat::around(Vec3::Y, left.to_radians()) * down;
        let kind = ROUTINES.post(name).unwrap_or_default();
        world.spawn((
            Spot { at: DVec3::new(x, 0.5, z), place: station, turn },
            Post { kind, ..Post::default() },
        ));
    }
    let colors = [Vec3::new(0.55, 0.78, 0.92), Vec3::new(1.0, 0.86, 0.45), Vec3::new(0.62, 0.86, 0.62)];
    for (i, color) in colors.into_iter().enumerate() {
        let spot = Spot { at: DVec3::new(5.0 + i as f64, 0.5, 5.5), place: station, ..Spot::default() };
        let who = person(world, spot, color);
        world.insert(who, Resident { routine: 1 + i as u32 % 2, ..Resident::default() });
        world.insert(who, Crew {});
    }
}

/// Somebody who walks in no hurry.
pub fn person(world: &mut World, spot: Spot, color: Vec3) -> Entity {
    let legs = Legs { walk: 1.5, ..Legs::default() };
    let size = Vec3::new(legs.radius * 2.0, legs.height, legs.radius * 2.0);
    let middle = Vec3::Y * (legs.height / 2.0);
    let body = Collider { size, middle, form: form::CAPSULE, layers: layer::BODY };
    world.spawn((spot, Walker::default(), legs, body, Suit { color }))
}

pub fn work(world: &mut World, seconds: f32) {
    let people: Vec<Entity> = world.view::<&Pilot>().map(|(who, _)| who).collect();
    let hours = MORNING + f64::from(world.tick) / 60.0 / (DAY * 60.0) * 24.0;
    // On the station from floor to floor, and on a planet over the land.
    das_treks::plan(world);
    let mut wishes = live(world, &ROUTINES, Now { hours, people: &people, near: NEAR }, seconds);
    das_paths::make_way(world, &mut wishes);
    walk_all(world, &wishes, seconds);
}
