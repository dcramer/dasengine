//! What stands on the deck of the station. Along the edges, where nobody walks.

use das_entity::{Entity, World};
use das_game::Lamp;
use das_math::{DVec3, Quat, Vec3};
use das_physics::Collider;
use das_place::Spot;
use farreach_shared::{FITTINGS, Fitting};

/// The top of the deck.
const TOP: f64 = 0.5;

/// Name, where on the deck, and how far it is turned to the left in degrees. At 0 its front looks to -Z.
const THINGS: [(&str, [f64; 2], f32); 11] = [
    ("mast", [-9.7, -9.7], 180.0),
    ("mast", [-3.9, -9.7], 180.0),
    ("mast", [3.9, -9.7], 180.0),
    ("mast", [9.7, -9.7], 180.0),
    ("mast", [-9.7, -1.7], -90.0),
    ("mast", [9.7, -1.7], 90.0),
    ("wing", [-9.7, -7.4], 180.0),
    ("wing", [-9.7, -4.0], 180.0),
    ("tanks", [-7.7, -5.4], 0.0),
    ("power", [-7.0, -8.9], 180.0),
    ("dish", [7.4, -7.8], -25.0),
];
/// The middles of railings of two metres, on the front, the left and the back edge. There are gaps for ships and wings.
const FRONT: [f64; 6] = [-8.6, -6.6, -4.9, 4.9, 6.6, 8.6];
const LEFT: [f64; 3] = [-5.7, -2.7, 0.3];
const BACK: [f64; 5] = [0.0, 2.0, 4.0, 6.0, 8.0];

fn put(world: &mut World, station: Entity, name: &str, [x, z]: [f64; 2], left: f32) {
    let kind = FITTINGS.iter().position(|(own, ..)| *own == name).expect("it is a fitting");
    let (_, size, middle) = FITTINGS[kind];
    let turn = Quat::around(Vec3::Y, left.to_radians());
    let spot = Spot { at: DVec3::new(x, TOP, z), place: station, turn };
    world.spawn((spot, Fitting { kind: kind as u32 }, Collider { size, middle, ..Collider::default() }));
    if name == "mast" {
        // Before and below its two floodlights, or they would throw a shadow on everything.
        let at = spot.at + turn.turn(Vec3::new(0.0, 3.45, -0.45)).wide();
        let lamp = Lamp { color: Vec3::new(1.0, 0.86, 0.66), strength: 26.0, reach: 15.0, ..Lamp::default() };
        world.spawn((Spot { at, ..spot }, lamp));
    }
}

pub fn furnish(world: &mut World, station: Entity) {
    for (name, at, left) in THINGS {
        put(world, station, name, at, left);
    }
    FRONT.into_iter().for_each(|x| put(world, station, "rail", [x, -9.93], 0.0));
    LEFT.into_iter().for_each(|z| put(world, station, "rail", [-9.93, z], 90.0));
    BACK.into_iter().for_each(|x| put(world, station, "rail", [x, 9.93], 180.0));
}
