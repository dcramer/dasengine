//! Tests behind the promises in trust.toml.

use das_entity::{Entity, World};
use das_math::{DVec3, Fingerprint, Quat, Random, Vec3};
use das_place::{Frame, Place, Spot, between, cross_over, gravity_at, move_places, offset, seen_from, up_at};
use std::time::Instant;

const TICK: f32 = 1.0 / 60.0;

fn vector(random: &mut Random, size: f32) -> Vec3 {
    let mut part = || random.between(-size, size);
    Vec3::new(part(), part(), part())
}

fn turn(random: &mut Random) -> Quat {
    Quat::around(vector(random, 1.0).direction_or(Vec3::Y), random.between(-3.0, 3.0))
}

fn place(world: &mut World, random: &mut Random, parent: Entity, distance: f32) -> Entity {
    let spot = Spot { at: vector(random, distance).wide(), place: parent, turn: turn(random) };
    let (velocity, spin) = (vector(random, 20.0), vector(random, 0.5));
    world.spawn((spot, Place { velocity, spin, ..Place::default() }))
}

#[test]
fn walking_in_a_moving_room_is_walking_in_a_still_one() {
    // The same steps in a room that stands still at the centre, and in one that moves and turns
    // 100,000 km out. Inside, there must be no difference at all.
    let walk = |start: Spot, room: Place| {
        let mut world = World::new();
        let room = world.spawn((start, room));
        let at = DVec3::new(3.0, 0.0, -2.0);
        let walker = world.spawn(Spot { place: room, at, ..Spot::default() });
        let mut print = Fingerprint::new();
        for tick in 0..10_000 {
            move_places(&mut world, TICK);
            let mut spot = world.get_mut::<Spot>(walker).unwrap();
            spot.turn = spot.turn.spun(Vec3::Y * das_math::sin(tick as f32 * 0.01), TICK);
            let step = spot.turn.forward() * (4.0 * TICK);
            spot.at += step.wide();
            print.add_dvec3(spot.at);
        }
        print.finish()
    };
    let still = walk(Spot::default(), Place::default());
    let far = Spot { at: DVec3::new(1e8, -4e7, 2e7), ..Spot::default() };
    let moving =
        Place { velocity: Vec3::new(90.0, 5.0, -30.0), spin: Vec3::new(0.1, 0.5, 0.0), ..Place::default() };
    assert_eq!(still, walk(far, moving));
}

#[test]
fn there_and_back_changes_nothing() {
    let mut random = Random::new(4);
    for _ in 0..2_000 {
        let frame = Frame {
            at: vector(&mut random, 1000.0).wide(),
            turn: turn(&mut random),
            velocity: vector(&mut random, 50.0),
            spin: vector(&mut random, 1.0),
        };
        let both = frame.inverse().with(&frame);
        assert!(both.at.length() < 1e-3 && both.turn.angle_to(Quat::NONE) < 2e-3, "{both:?}");
        assert!(both.velocity.length() < 0.01 && both.spin.length() < 1e-4, "{both:?}");
        let point = vector(&mut random, 30.0).wide();
        assert!(frame.inverse().point(frame.point(point)).distance(point) < 1e-3);
    }
}

#[test]
fn nested_places_agree_with_the_long_way() {
    let mut random = Random::new(5);
    for _ in 0..300 {
        let mut world = World::new();
        let planet = place(&mut world, &mut random, Entity::NONE, 50_000.0);
        let ship = place(&mut world, &mut random, planet, 500.0);
        let lift = place(&mut world, &mut random, ship, 20.0);
        let other = place(&mut world, &mut random, planet, 500.0);
        let inside = Spot { at: vector(&mut random, 3.0).wide(), place: lift, turn: turn(&mut random) };
        // The long way goes out to open space and back in.
        let out = between(&world, lift, Entity::NONE);
        let long = between(&world, other, Entity::NONE).inverse().with(&out);
        let short = between(&world, lift, other);
        assert!(long.at.distance(short.at) < 0.05, "{long:?} {short:?}");
        assert!(long.velocity.distance(short.velocity) < 0.05, "{long:?} {short:?}");
        // Speed must match what really happens when time moves on a little.
        let (before, _) = seen_from(&world, &inside, other);
        move_places(&mut world, 0.001);
        let (after, _) = seen_from(&world, &inside, other);
        let measured = (after - before).narrow() * 1000.0;
        assert!(measured.distance(short.velocity_at(inside.at)) < 0.8, "{measured:?} {short:?}");
    }
}

#[test]
fn crossing_over_keeps_position_and_speed() {
    let mut random = Random::new(6);
    for _ in 0..500 {
        let mut world = World::new();
        let planet = place(&mut world, &mut random, Entity::NONE, 10_000.0);
        let ship = place(&mut world, &mut random, planet, 50.0);
        let start = Spot { at: vector(&mut random, 5.0).wide(), place: ship, turn: turn(&mut random) };
        let speed = vector(&mut random, 6.0);
        let (outside, faster) = cross_over(&world, &start, speed, planet);
        assert!(offset(&world, &start, &outside).length() < 1e-3);
        let (back, same) = cross_over(&world, &outside, faster, ship);
        assert!(back.at.distance(start.at) < 1e-3 && same.distance(speed) < 1e-3, "{speed:?} {same:?}");
        assert!(back.turn.angle_to(start.turn) < 2e-3);
        // Seen from the planet, a moment later both descriptions still agree.
        let stayed = Spot { at: start.at + (speed * 0.001).wide(), ..start };
        let stepped = Spot { at: outside.at + (faster * 0.001).wide(), ..outside };
        move_places(&mut world, 0.001);
        assert!(offset(&world, &stayed, &stepped).length() < 2e-3);
    }
}

#[test]
fn gravity_points_the_right_way() {
    let mut world = World::new();
    let far = Spot { at: DVec3::new(2e9, 0.0, 0.0), ..Spot::default() };
    let planet = world.spawn((far, Place { pull: 9.8, radius: 60_000.0, ..Place::default() }));
    let near = |a: Vec3, b: Vec3| a.distance(b) < 0.01;
    // On the ground, on the far side, high up, and halfway to the middle.
    assert!(near(gravity_at(&world, planet, DVec3::new(0.0, 60_000.0, 0.0)), Vec3::new(0.0, -9.8, 0.0)));
    assert!(near(gravity_at(&world, planet, DVec3::new(0.0, -60_000.0, 0.0)), Vec3::new(0.0, 9.8, 0.0)));
    assert!(near(gravity_at(&world, planet, DVec3::new(120_000.0, 0.0, 0.0)), Vec3::new(-2.45, 0.0, 0.0)));
    assert!(near(gravity_at(&world, planet, DVec3::new(0.0, 0.0, 30_000.0)), Vec3::new(0.0, 0.0, -4.9)));

    // A lift lying on its side on the planet: the planet's "down" is the lift's "sideways".
    let on_ground = DVec3::new(0.0, 60_000.0, 0.0);
    let tipped = Quat::around(Vec3::Z, std::f32::consts::FRAC_PI_2);
    let lift = world.spawn((Spot { at: on_ground, place: planet, turn: tipped }, Place::default()));
    assert!(near(gravity_at(&world, lift, DVec3::ZERO), Vec3::new(-9.8, 0.0, 0.0)));

    // A ship with its own gravity does not care which way the planet is.
    let own = Place { gravity: Vec3::new(0.0, -9.8, 0.0), inherits_gravity: false, ..Place::default() };
    let ship = world.spawn((Spot { at: on_ground, place: planet, turn: tipped }, own));
    assert!(near(gravity_at(&world, ship, DVec3::ZERO), Vec3::new(0.0, -9.8, 0.0)));
    assert_eq!(up_at(&world, Entity::NONE, DVec3::ZERO), None);
}

#[test]
fn loops_and_lost_places_are_harmless() {
    let mut world = World::new();
    let a = world.spawn((Spot::default(), Place::default()));
    let b = world.spawn((Spot { place: a, ..Spot::default() }, Place::default()));
    world.get_mut::<Spot>(a).unwrap().place = b;
    assert!(between(&world, a, Entity::NONE).at.is_finite());
    assert!(gravity_at(&world, b, DVec3::X).is_finite());
    let inside = Spot { place: b, at: DVec3::X, ..Spot::default() };
    world.despawn(b);
    assert_eq!(seen_from(&world, &inside, Entity::NONE).0, DVec3::X);
}

#[test]
#[ignore = "budget: run in release by cargo xtask check"]
fn budget_1_000_places() {
    let (mut world, mut random) = (World::new(), Random::new(1));
    let planet = place(&mut world, &mut random, Entity::NONE, 1e6);
    let ships: Vec<_> = (0..1_000).map(|_| place(&mut world, &mut random, planet, 1e4)).collect();
    let mut best = f64::MAX;
    for _ in 0..50 {
        let start = Instant::now();
        move_places(&mut world, TICK);
        let total: f64 = ships.iter().map(|ship| between(&world, *ship, ships[0]).at.x).sum();
        std::hint::black_box(total);
        best = best.min(start.elapsed().as_secs_f64() * 1e3);
    }
    println!("moved and compared 1,000 places in {best:.3} ms");
    assert!(best < 0.5, "over budget: {best:.3} ms");
}
