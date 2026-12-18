//! Loose things on ground that is not made of shapes.

use das_entity::{Entity, World};
use das_forces::{Driven, Mass, Moving, register, step};
use das_math::{DVec3, Quat, Vec3, cos, sin};
use das_physics::{Collider, Ground, Grounds, form};
use das_place::{Inside, Place, Spot, move_places, seen_from};
use std::{collections::BTreeMap, sync::Arc};

/// A bowl, 40 m across and as deep as `deep`, with ripples in it.
#[derive(Debug)]
struct Bowl {
    ripples: f32,
}

impl Ground for Bowl {
    fn distance(&self, at: DVec3) -> (f32, Vec3) {
        let at = at.narrow();
        let height = (at.x * at.x + at.z * at.z) * 0.01 + self.ripples * sin(at.x * 3.0) * cos(at.z * 3.0);
        let slope_x = at.x * 0.02 + self.ripples * 3.0 * cos(at.x * 3.0) * cos(at.z * 3.0);
        let slope_z = at.z * 0.02 - self.ripples * 3.0 * sin(at.x * 3.0) * sin(at.z * 3.0);
        let slope = Vec3::new(-slope_x, 1.0, -slope_z);
        ((at.y - height) / slope.length(), slope.direction_or(Vec3::Y))
    }
    fn reach(&self) -> f64 {
        1e3
    }
}

fn world(ripples: f32) -> (World, Entity) {
    let mut world = World::new();
    world.register::<Spot>();
    world.register::<Place>();
    das_physics::register(&mut world);
    register(&mut world);
    world.tick = 1;
    let place =
        world.spawn((Spot::default(), Place { gravity: Vec3::new(0.0, -9.8, 0.0), ..Place::default() }));
    world.set_derived(Grounds(BTreeMap::from([(place, Arc::new(Bowl { ripples }) as Arc<dyn Ground>)])));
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

#[test]
fn what_lies_on_ground_sleeps_until_the_ground_is_dug_away() {
    let (mut world, place) = world(0.0);
    let mass = Mass { kilograms: 80.0, ..Mass::default() };
    let at = DVec3::new(0.0, 0.6, 0.0);
    let thing = world.spawn((Spot { at, place, ..Spot::default() }, Collider::default(), mass));
    ticks(&mut world, 200);
    let slept = *world.get::<Moving>(thing).unwrap();
    ticks(&mut world, 200);
    let after = *world.get::<Moving>(thing).unwrap();
    assert!(after.is_asleep() && after.asleep_since == slept.asleep_since, "{slept:?}, then {after:?}");
    let before = world.get::<Spot>(thing).unwrap().at.y;
    world.set_derived(Grounds(BTreeMap::from([(place, Arc::new(Deep) as Arc<dyn Ground>)])));
    ticks(&mut world, 120);
    let fallen = before - world.get::<Spot>(thing).unwrap().at.y;
    assert!((fallen - 3.0).abs() < 0.05, "{fallen} m");
}

/// Flat, and 3 m lower than the middle of a bowl.
#[derive(Debug)]
struct Deep;

impl Ground for Deep {
    fn distance(&self, at: DVec3) -> (f32, Vec3) {
        ((at.y + 3.0) as f32, Vec3::Y)
    }
    fn reach(&self) -> f64 {
        1e3
    }
}

#[test]
fn things_come_to_rest_on_ground_and_not_in_it() {
    let (mut world, place) = world(0.05);
    let mut things = Vec::new();
    for i in 0..40 {
        let at =
            DVec3::new(f64::from(i % 8) * 2.0 - 7.0, 6.0 + f64::from(i % 3), f64::from(i / 8) * 2.5 - 5.0);
        let form = [form::BOX, form::BALL, form::CYLINDER, form::CAPSULE][i as usize % 4];
        let size = if form == form::CAPSULE { Vec3::new(0.4, 1.2, 0.4) } else { Vec3::new(0.7, 0.7, 0.7) };
        let turn = Quat::around(Vec3::new(1.0, 0.3, 0.5).direction_or(Vec3::Y), i as f32);
        let collider = Collider { form, size, ..Collider::default() };
        let mass = Mass { kilograms: 80.0, ..Mass::default() };
        things.push(world.spawn((Spot { at, turn, place }, collider, mass)));
    }
    ticks(&mut world, 1200);
    let bowl = Bowl { ripples: 0.05 };
    let mut moving = 0;
    for thing in &things {
        let at = world.get::<Spot>(*thing).unwrap().at;
        let far = bowl.distance(at).0;
        assert!(far > 0.15 && at.y < 6.0, "{thing:?} is {far} m from the ground, at {at:?}");
        moving += usize::from(world.get_or_default::<Moving>(*thing).velocity.length() > 0.05);
    }
    // A ball may still roll a little on ripples.
    assert!(moving <= 3, "{moving} of 40 still move after 20 seconds");
}

#[test]
fn a_ball_rolls_to_the_lowest_point() {
    let (mut world, place) = world(0.0);
    let collider = Collider { form: form::BALL, size: Vec3::new(0.6, 0.6, 0.6), ..Collider::default() };
    let at = DVec3::new(8.0, 0.64 + 0.32, 0.0);
    let mass = Mass { drag: 0.0, bounce: 0.0, ..Mass::default() };
    let ball = world.spawn((Spot { at, place, ..Spot::default() }, collider, mass));
    // A rolling ball swings as if it had 7/5 of its mass: sqrt(1.4 / (2 * 0.01 * 9.8)) radians per second.
    let quarter = std::f32::consts::FRAC_PI_2 * (1.4_f32 / (0.02 * 9.8)).sqrt();
    ticks(&mut world, (quarter * 60.0) as u32);
    let now = world.get::<Spot>(ball).unwrap().at;
    assert!(now.x.abs() < 0.7, "{now:?} after {quarter} seconds");
    assert!(world.get::<Moving>(ball).unwrap().velocity.x < -2.0);
}

#[test]
fn a_fast_ball_does_not_fly_through_the_ground() {
    let (mut world, place) = world(0.02);
    let collider = Collider { form: form::BALL, size: Vec3::new(0.1, 0.1, 0.1), ..Collider::default() };
    let spot = Spot { at: DVec3::new(0.3, 30.0, 0.2), place, ..Spot::default() };
    let ball = world.spawn((spot, collider, Mass::default()));
    world.insert(ball, Moving { velocity: Vec3::new(5.0, -300.0, 2.0), ..Moving::default() });
    ticks(&mut world, 120);
    let at = world.get::<Spot>(ball).unwrap().at;
    assert!(Bowl { ripples: 0.02 }.distance(at).0 > 0.0, "{at:?}");
}

/// A planet far from the middle of space, which may turn, and a ship on its way there.
fn near_a_planet(spin: Vec3) -> (World, Entity, Entity) {
    let (mut world, space) = world(0.0);
    world.set_derived(Grounds(BTreeMap::new()));
    world.insert(space, Place::default());
    let inside = Inside {
        low: Vec3::new(-300.0, -300.0, -300.0),
        high: Vec3::new(300.0, 300.0, 300.0),
        loose: true,
        ..Inside::default()
    };
    let at = DVec3::new(20_000.0, -5000.0, 400.0);
    let turn = Quat::around(Vec3::new(0.6, 0.8, 0.0), 1.1);
    let planet = world.spawn((Spot { at, place: space, turn }, Place { spin, ..Place::default() }, inside));
    let mass = Mass {
        kilograms: 5000.0,
        inertia: Vec3::new(9e3, 9e3, 9e3),
        middle: Vec3::new(0.4, 0.2, -0.6),
        drag: 0.0,
        ..Mass::default()
    };
    let spot = Spot { at: at + DVec3::new(0.0, 0.0, 430.0), place: space, ..Spot::default() };
    let ship = world.spawn((
        spot,
        Place { velocity: Vec3::new(8.0, 3.0, -60.0), spin: Vec3::new(0.0, 0.2, 0.0), ..Place::default() },
        mass,
        Driven::default(),
    ));
    (world, planet, ship)
}

#[test]
fn a_ship_enters_a_planet_and_leaves_it_as_if_there_were_no_border() {
    for spin in [Vec3::ZERO, Vec3::new(0.0, 0.004, 0.002)] {
        let (mut world, planet, ship) = near_a_planet(spin);
        let space = world.get::<Spot>(ship).unwrap().place;
        let seen = |world: &World| seen_from(world, world.get::<Spot>(ship).unwrap(), space);
        let (mut places, mut before, mut fast) = (vec![space], seen(&world), None::<Vec3>);
        for tick in 0..900 {
            ticks(&mut world, 1);
            let now = seen(&world);
            let velocity = (now.0 - before.0).narrow() * 60.0;
            if let Some(fast) = fast {
                // A place that turns pushes what is in it aside, but slowly. Nothing jumps.
                let bends = 0.02 + spin.length() * 70.0 * 0.05;
                let change = velocity.distance(fast);
                assert!(change < bends, "in tick {tick} it went from {fast:?} to {velocity:?}, by {change}");
                assert!(now.1.angle_to(before.1) < 0.006, "it turned at once in tick {tick}");
            }
            (before, fast) = (now, Some(velocity));
            let place = world.get::<Spot>(ship).unwrap().place;
            if places.last() != Some(&place) {
                places.push(place);
            }
        }
        assert_eq!(places, [space, planet, space], "it goes in once, and out once");
        assert!(world.get::<Driven>(ship).unwrap().velocity.length() > 40.0);
    }
}

/// A round world of 20 m that has a mass, as an asteroid does.
#[derive(Debug)]
struct Globe;

impl Ground for Globe {
    fn distance(&self, at: DVec3) -> (f32, Vec3) {
        (at.length() as f32 - 20.0, at.narrow().direction_or(Vec3::Y))
    }
    fn reach(&self) -> f64 {
        20.0
    }
}

#[test]
fn a_heavy_land_stops_at_a_wall() {
    let (mut world, room) = world(0.0);
    let spot = |x: f64| Spot { at: DVec3::new(x, 60.0, 0.0), place: room, ..Spot::default() };
    let mass = Mass {
        kilograms: 1e7,
        inertia: Vec3::new(1.6e9, 1.6e9, 1.6e9),
        weight: 0.0,
        drag: 0.0,
        ..Mass::default()
    };
    let flies = Place { velocity: Vec3::new(12.0, 0.0, 0.0), ..Place::default() };
    let (land, other) =
        (world.spawn((spot(0.0), flies, mass)), world.spawn((spot(60.0), Place::default(), mass)));
    let wall = Collider { size: Vec3::new(2.0, 80.0, 80.0), ..Collider::default() };
    world.spawn((spot(110.0), wall));
    let globe = || Arc::new(Globe) as Arc<dyn Ground>;
    world.set_derived(Grounds(BTreeMap::from([(land, globe()), (other, globe())])));
    ticks(&mut world, 900);
    let at = |who| world.get::<Spot>(who).unwrap().at.x;
    // The first pushes the second, and that one comes to rest at the wall.
    println!("{} and {}", at(land), at(other));
    assert!(at(other) - at(land) > 39.5, "{} and {}", at(land), at(other));
    assert!((70.0..89.5).contains(&at(other)), "{}", at(other));
}

/// A mountain of 100 t that floats in empty space and pulls at what is near, and a thing of 10 t in it.
fn a_mountain_with_a_thing(at: DVec3, pull: f32) -> (World, Entity, Entity) {
    let (mut world, space) = world(0.0);
    world.insert(space, Place::default());
    let inside = Inside {
        low: Vec3::new(-40.0, -40.0, -40.0),
        high: Vec3::new(40.0, 40.0, 40.0),
        loose: true,
        ..Inside::default()
    };
    let round = |kilograms: f32, size: f32| Mass {
        kilograms,
        inertia: Vec3::new(1.0, 1.0, 1.0) * (kilograms * size * size * 0.4),
        drag: 0.0,
        ..Mass::default()
    };
    let turn = Quat::around(Vec3::new(0.6, 0.0, 0.8), 0.7);
    let place = Place { gravity: Vec3::new(0.0, -pull, 0.0), ..Place::default() };
    let spot = Spot { at: DVec3::new(300.0, 40.0, -7.0), place: space, turn };
    let land = world.spawn((spot, place, inside, round(1e5, 20.0)));
    let collider = Collider { form: form::BALL, size: Vec3::new(2.0, 2.0, 2.0), ..Collider::default() };
    let thing = world.spawn((
        Spot { at, place: land, ..Spot::default() },
        collider,
        round(1e4, 1.0),
        Driven::default(),
    ));
    world.set_derived(Grounds(BTreeMap::from([(land, Arc::new(Globe) as Arc<dyn Ground>)])));
    (world, land, thing)
}

#[test]
fn whoever_pushes_a_mountain_from_its_ground_moves_it() {
    // It stands on the ground and pushes down on it, with 20 kN on 110 t.
    let (mut world, land, thing) = a_mountain_with_a_thing(DVec3::Y * 21.0, 0.0);
    world.insert(thing, Driven { force: Vec3::new(0.0, -2e4, 0.0), ..Driven::default() });
    let (from, turn) = (world.get::<Spot>(land).unwrap().at, world.get::<Spot>(land).unwrap().turn);
    ticks(&mut world, 600);
    let moved = (world.get::<Spot>(land).unwrap().at - from).narrow();
    let should = turn.turn(Vec3::new(0.0, -2e4 / 1.1e5 * 0.5 * 100.0, 0.0));
    println!("it moved {moved:?}, and should have {should:?}");
    assert!(moved.distance(should) < should.length() * 0.03, "{moved:?}, not {should:?}");
}

#[test]
fn what_falls_on_a_mountain_does_not_drive_it_through_space() {
    let (mut world, land, thing) = a_mountain_with_a_thing(DVec3::Y * 24.0, 4.0);
    let from = world.get::<Spot>(land).unwrap().at;
    let mut fastest = 0.0_f32;
    let mut far = 0.0_f64;
    for _ in 0..900 {
        ticks(&mut world, 1);
        fastest = fastest.max(world.get::<Place>(land).unwrap().velocity.length());
        far = far.max((world.get::<Spot>(land).unwrap().at - from).length());
    }
    // It comes 3 m closer from both sides, the light one eleven times as much, and then both are at rest.
    let end = world.get::<Place>(land).unwrap().velocity.length();
    println!("fastest {fastest} m/s, {far} m, and {end} m/s in the end");
    assert!(fastest > 0.3, "it comes to meet it: {fastest}");
    assert!((far - 3.0 / 11.0).abs() < 0.03 && end < 0.01, "{far} m, and {end} m/s in the end");
    assert!(world.get::<Spot>(thing).unwrap().at.length() < 21.1);
}
