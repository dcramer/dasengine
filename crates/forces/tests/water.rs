//! What floats, what sinks, and what a ship does when it comes down on the sea.

use das_entity::{Entity, World};
use das_forces::{Mass, Moving, register, step};
use das_math::{DVec3, Quat, Vec3};
use das_physics::{Collider, Ground, Grounds, form};
use das_place::{Inside, Place, Spot, move_places};
use std::{collections::BTreeMap, sync::Arc};

/// A flat bottom 30 m under a sea whose level is 0.
#[derive(Debug)]
struct Sea;

impl Ground for Sea {
    fn distance(&self, at: DVec3) -> (f32, Vec3) {
        ((at.y + 30.0) as f32, Vec3::Y)
    }
    fn reach(&self) -> f64 {
        1e4
    }
    fn water_over(&self, at: DVec3) -> Option<f32> {
        Some(-at.y as f32)
    }
}

/// The same, but it goes along x.
#[derive(Debug)]
struct River;

impl Ground for River {
    fn distance(&self, at: DVec3) -> (f32, Vec3) {
        Sea.distance(at)
    }
    fn reach(&self) -> f64 {
        1e4
    }
    fn water_over(&self, at: DVec3) -> Option<f32> {
        Sea.water_over(at)
    }
    fn water_flow(&self, _: DVec3) -> Vec3 {
        Vec3::X * 2.0
    }
}

#[test]
fn a_river_takes_along_what_floats_on_it() {
    let (mut world, place) = world();
    world.set_derived(Grounds(BTreeMap::from([(place, Arc::new(River) as Arc<dyn Ground>)])));
    let log = cube(&mut world, place, DVec3::ZERO, 400.0);
    ticks(&mut world, 600);
    let velocity = world.get::<Moving>(log).unwrap().velocity;
    assert!((velocity.x - 2.0).abs() < 0.1 && velocity.z.abs() < 0.01, "{velocity:?}");
    assert!((15.0..20.1).contains(&world.get::<Spot>(log).unwrap().at.x));
}

fn world() -> (World, Entity) {
    let mut world = World::new();
    world.register::<Spot>();
    world.register::<Place>();
    das_physics::register(&mut world);
    register(&mut world);
    world.tick = 1;
    let gravity = Vec3::new(0.0, -9.8, 0.0);
    let place = world.spawn((Spot::default(), Place { gravity, ..Place::default() }));
    world.set_derived(Grounds(BTreeMap::from([(place, Arc::new(Sea) as Arc<dyn Ground>)])));
    (world, place)
}

fn ticks(world: &mut World, count: u32) {
    for _ in 0..count {
        world.tick += 1;
        world.refresh_all();
        step(world, 1.0 / 60.0);
        move_places(world, 1.0 / 60.0);
        world.forget_mail();
    }
}

fn cube(world: &mut World, place: Entity, at: DVec3, kilograms: f32) -> Entity {
    let collider = Collider { form: form::BOX, size: Vec3::new(1.0, 1.0, 1.0), ..Collider::default() };
    world.spawn((Spot { at, place, ..Spot::default() }, collider, Mass { kilograms, ..Mass::default() }))
}

#[test]
fn light_things_float_as_deep_as_they_are_heavy_and_heavy_ones_sink() {
    let (mut world, place) = world();
    let light = cube(&mut world, place, DVec3::new(0.0, 4.0, 0.0), 300.0);
    let half = cube(&mut world, place, DVec3::new(5.0, -9.0, 0.0), 500.0);
    let heavy = cube(&mut world, place, DVec3::new(10.0, 1.0, 0.0), 2500.0);
    ticks(&mut world, 1500);
    let height = |who: Entity| world.get::<Spot>(who).unwrap().at.y;
    // A cube of 1 m that weighs 300 kg pushes away 0.3 cubic metres.
    assert!((height(light) - 0.2).abs() < 0.03, "{}", height(light));
    assert!(height(half).abs() < 0.03, "{}", height(half));
    assert!((height(heavy) + 29.5).abs() < 0.05, "{}", height(heavy));
    for who in [light, half, heavy] {
        let moving = world.get::<Moving>(who).unwrap();
        assert!(moving.is_asleep(), "{who:?} still bobs after 25 seconds: {moving:?}");
    }
}

#[test]
fn a_ship_that_comes_down_on_the_sea_stays_up_and_puts_itself_upright() {
    let (mut world, place) = world();
    let turn = Quat::around(Vec3::Z, 0.5) * Quat::around(Vec3::X, 0.3);
    let hull =
        Inside { low: Vec3::new(-3.0, -1.0, -6.0), high: Vec3::new(3.0, 2.0, 6.0), ..Inside::default() };
    let mass = Mass {
        kilograms: 20_000.0,
        middle: Vec3::new(0.0, -0.3, 0.0),
        inertia: Vec3::new(2.5e5, 3.0e5, 8.0e4),
        ..Mass::default()
    };
    let spot = Spot { at: DVec3::new(0.0, 12.0, 0.0), turn, place };
    let ship = world.spawn((spot, Place::default(), hull, mass));
    let leaky = Mass { floats: -1.0, ..mass };
    let far = Spot { at: DVec3::new(60.0, 12.0, 0.0), ..spot };
    let wreck = world.spawn((far, Place::default(), hull, leaky));
    let mut deepest = f64::MAX;
    for _ in 0..1800 {
        ticks(&mut world, 1);
        deepest = deepest.min(world.get::<Spot>(ship).unwrap().at.y);
    }
    let spot = *world.get::<Spot>(ship).unwrap();
    println!("went {deepest:.2} m deep, lies at {:.2} m", spot.at.y);
    assert!((-8.0..-0.5).contains(&deepest), "{deepest}");
    assert!((-2.0..1.0).contains(&spot.at.y), "{:?}", spot.at);
    assert!(spot.turn.up().y > 0.995, "{:?}", spot.turn.up());
    // It has no walls to stop at the bottom, but it did not stay up.
    assert!(world.get::<Spot>(wreck).unwrap().at.y < -20.0);
}

#[test]
fn nonsense_in_water_is_harmless() {
    let (mut world, place) = world();
    let odd = [f32::NAN, f32::INFINITY, -1.0, 0.0, 1e30];
    let mut all = Vec::new();
    for (i, x) in odd.into_iter().enumerate() {
        for (k, floats) in odd.into_iter().enumerate() {
            let at = DVec3::new(i as f64 * 4.0, -1.0, k as f64 * 4.0);
            let collider = Collider { size: Vec3::new(1.0, x, 1.0), ..Collider::default() };
            let mass = Mass { floats, kilograms: 1.0, ..Mass::default() };
            all.push(world.spawn((Spot { at, place, ..Spot::default() }, collider, mass)));
        }
    }
    let good = cube(&mut world, place, DVec3::new(-20.0, 0.0, 0.0), 500.0);
    ticks(&mut world, 200);
    for who in all {
        let spot = world.get::<Spot>(who).unwrap();
        assert!(spot.at.narrow().is_finite() && spot.turn.up().is_finite(), "{spot:?}");
    }
    assert!(world.get::<Spot>(good).unwrap().at.y.abs() < 0.1);
}
