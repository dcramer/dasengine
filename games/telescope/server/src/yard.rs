//! Footprints from world/yard.ts and world/house.ts. Every solid comes with its collider.
use das_entity::{Entity, World};
use das_game::{Lamp, Shape, Surroundings, material};
use das_math::Vec3;
use das_physics::Collider;
use das_place::{Place, Spot};
use telescope_shared::sky::{BODIES, observation, to_world};

pub fn build(world: &mut World) -> Entity {
    let night = observation();
    let light = Surroundings {
        above: Vec3::new(0.055, 0.10, 0.21),
        horizon: Vec3::new(0.24, 0.28, 0.41),
        ground: Vec3::new(0.09, 0.11, 0.16),
        sky_strength: 0.23 * night.total / 130.0,
        // The built-in sun disc is much wider than the Moon. Use only the sky and local lamps.
        sun: to_world(BODIES[0].0),
        sun_strength: 0.0,
        sun_color: Vec3::new(0.66, 0.78, 1.0),
        stars: 0.0,
        haze: 0.0,
        adapts: 0.5,
        ..Surroundings::default()
    };
    let place = world.spawn((
        Spot::default(),
        Place { gravity: Vec3::new(0.0, -9.81, 0.0), ..Place::default() },
        light,
    ));
    let at = |p: Vec3| Spot { at: p.wide(), place, ..Spot::default() };
    let mut solid = |p: [f32; 3], s: [f32; 3], kind, color: [f32; 3]| {
        let v = |[x, y, z]: [f32; 3]| Vec3::new(x, y, z);
        let shape =
            Shape { size: v(s), material: kind, color: v(color), rounding: 0.006, ..Shape::default() };
        world.spawn((at(v(p)), shape, Collider { size: v(s), ..Collider::default() }));
    };
    let wood = material::WOOD;
    let plank = [0.49, 0.34, 0.23];
    let siding = [0.28, 0.44, 0.44];
    let dark = [0.16, 0.19, 0.23];
    let trim = [0.81, 0.73, 0.57];
    solid([0.0, -0.25, 0.0], [80.0, 0.5, 80.0], material::GRASS, [0.24, 0.38, 0.24]);
    solid([0.0, 0.015, 0.0], [4.6, 0.04, 4.6], material::PAVING, [0.53, 0.54, 0.57]);
    for x in [-12.6, 12.6] {
        solid([x, 0.875, 1.55], [0.14, 1.75, 25.2], wood, plank);
    }
    for z in [-11.0, 14.1] {
        solid([0.0, 0.875, z], [25.2, 1.75, 0.14], wood, plank);
    }
    solid([-0.8, 1.54, -14.0], [14.4, 3.08, 8.0], material::BRICK, [0.52, 0.33, 0.27]);
    solid([-0.8, 3.15, -14.0], [15.0, 0.2, 8.7], wood, dark);
    solid([-0.8, 0.06, -9.15], [14.4, 0.12, 1.7], wood, plank);
    // Walk-in shed with a 1.90 m opening facing the stone pad.
    solid([8.6, 0.02, -0.7], [5.2, 0.05, 5.0], wood, plank);
    for z in [-3.2, 1.8] {
        solid([8.6, 1.35, z], [5.2, 2.7, 0.1], wood, siding);
    }
    solid([11.2, 1.35, -0.7], [0.1, 2.7, 5.0], wood, siding);
    for z in [-2.425, 1.025] {
        solid([6.0, 1.35, z], [0.12, 2.7, 1.55], wood, siding);
    }
    solid([6.0, 2.39, -0.7], [0.12, 0.62, 1.9], wood, trim);
    solid([8.6, 2.73, -0.7], [5.85, 0.16, 5.6], wood, dark);
    solid([10.6, 0.42, -0.7], [0.95, 0.8, 3.6], wood, plank);
    // The two optical parts lie on the observing case beside the rocker.
    solid([0.78, 0.48, -2.06], [1.02, 0.89, 0.46], material::BRUSHED, dark);
    let mut lamp = |p: Vec3, color: Vec3, strength, reach| {
        world.spawn((at(p), Lamp { color, strength, reach, ..Lamp::default() }));
    };
    lamp(Vec3::new(9.0, 2.38, -0.7), Vec3::new(1.0, 0.72, 0.42), 12.0, 5.8);
    lamp(Vec3::new(5.66, 2.22, -0.7), Vec3::new(1.0, 0.48, 0.18), 3.5, 5.5);
    lamp(Vec3::new(0.77, 1.48, -2.19), Vec3::new(1.0, 0.17, 0.065), 0.62, 3.25);
    // Keep the proxy inside the distant trees. The stock sun also draws an oversized daylight disc.
    lamp(to_world(BODIES[0].0) * 16.0, Vec3::new(0.62, 0.74, 1.0), 2400.0 * night.moonlight, 40.0);
    place
}
