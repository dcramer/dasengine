//! Drag, wings, and air that gets thinner.

use das_entity::{Entity, World};
use das_forces::{Driven, step};
use das_machines::{Air, Machines, Part, PartKind, WingKind, blow, build, found, prepare, register};
use das_math::{DVec3, Quat, Vec3};
use das_place::{Place, Spot, move_places};

const TICK: f32 = 1.0 / 60.0;
const BLOCK: u16 = 1;
const WING: u16 = 2;
const TAIL: u16 = 3;
const G: f32 = 9.81;

fn world(air: Air) -> (World, Entity) {
    let mut world = World::new();
    world.register::<Spot>();
    world.register::<Place>();
    das_physics::register(&mut world);
    das_forces::register(&mut world);
    register(&mut world);
    world.tick = 1;
    world.spawn(PartKind { number: BLOCK.into(), kilograms: 60.0, ..PartKind::default() });
    let wing = PartKind { number: WING.into(), kilograms: 20.0, wide: 4, deep: 2, ..PartKind::default() };
    world.spawn((wing, WingKind { area: 4.0, tipped: 0.05 }));
    // As on a real glider, the tail is small and tipped down. It holds the nose up.
    let tail = PartKind { number: TAIL.into(), ..wing };
    world.spawn((tail, WingKind { area: 1.0, tipped: -0.15 }));
    let sky = Place { gravity: Vec3::new(0.0, -G, 0.0), ..Place::default() };
    let sky = world.spawn((Spot::default(), sky, air));
    (world, sky)
}

/// Its parts: kind and cell.
fn craft(world: &mut World, sky: Entity, turn: Quat, parts: &[(u16, [i16; 3])]) -> Entity {
    let spot = Spot { at: DVec3::new(0.0, 3000.0, 0.0), turn, place: sky };
    let craft = found(world, spot, Place::default(), 0.5, false);
    world.refresh_all();
    for (i, (kind, [x, y, z])) in parts.iter().enumerate() {
        build(world, craft, Part { kind: *kind, x: *x, y: *y, z: *z, anchor: i == 0, ..Part::default() })
            .unwrap();
    }
    world.insert(craft, Driven::default());
    craft
}

fn run(world: &mut World, seconds: f32) {
    for _ in 0..(seconds / TICK).round() as u32 {
        world.tick += 1;
        prepare(world);
        world.refresh_all();
        blow(world, TICK);
        step(world, TICK);
        move_places(world, TICK);
    }
}

fn velocity(world: &World, craft: Entity) -> Vec3 {
    world.get::<Driven>(craft).unwrap().velocity
}

#[test]
fn what_falls_reaches_the_speed_that_physics_says() {
    let (mut world, sky) = world(Air::default());
    let cube = craft(&mut world, sky, Quat::NONE, &[(BLOCK, [0, 0, 0])]);
    run(&mut world, 30.0);
    // Half of density, form, area and the square of the speed is as much as its weight.
    let expected = (2.0 * 60.0 * G / (1.2 * 0.9 * 0.25)).sqrt();
    let falls = -velocity(&world, cube).y;
    println!("it falls at {falls:.1} m/s, and should at {expected:.1}");
    assert!((falls - expected).abs() < expected * 0.02);
    // Where there is no air it just falls.
    let nothing = Air { density: 0.0, ..Air::default() };
    let (mut world, sky) = self::world(nothing);
    let cube = craft(&mut world, sky, Quat::NONE, &[(BLOCK, [0, 0, 0])]);
    run(&mut world, 10.0);
    assert!((velocity(&world, cube).y + 10.0 * G).abs() < 1.0);
}

/// A body of eight blocks, a wing on each side of where it balances, and a small one at the tail.
const GLIDER: [(u16, [i16; 3]); 14] = [
    (BLOCK, [0, 0, 0]),
    (BLOCK, [0, 0, 1]),
    (BLOCK, [0, 0, 2]),
    (BLOCK, [0, 0, 3]),
    (BLOCK, [0, 0, 4]),
    (BLOCK, [0, 0, 5]),
    (BLOCK, [0, 0, 6]),
    (BLOCK, [0, 0, 7]),
    (BLOCK, [0, 1, 0]),
    (BLOCK, [0, 1, 1]),
    (WING, [1, 0, 2]),
    (WING, [-4, 0, 2]),
    (TAIL, [1, 0, 7]),
    (TAIL, [-4, 0, 7]),
];

#[test]
fn a_glider_glides_and_a_brick_does_not() {
    let glide = |parts: &[(u16, [i16; 3])]| {
        let (mut world, sky) = world(Air::default());
        let craft = craft(&mut world, sky, Quat::NONE, parts);
        prepare(&mut world);
        world.refresh_all();
        let start = Vec3::new(0.0, 0.0, -45.0);
        world.insert(craft, Driven { velocity: start, ..Driven::default() });
        world.get_mut::<Place>(craft).unwrap().velocity = start;
        let from = world.get::<Spot>(craft).unwrap().at;
        run(&mut world, 20.0);
        let spot = *world.get::<Spot>(craft).unwrap();
        let gone = spot.at - from;
        println!("{gone:?} after 20 s, its nose at {:?}, {:?}", spot.turn.forward(), velocity(&world, craft));
        (-gone.z, -gone.y, spot.turn.forward())
    };
    let (far, down, nose) = glide(&GLIDER);
    assert!(far > down * 3.0 && far > 300.0, "{far} m far and {down} m down");
    assert!(nose.dot(Vec3::new(0.0, 0.0, -1.0)) > 0.7, "it tumbles: {nose:?}");
    let (far, down, _) = glide(&GLIDER[..10]);
    assert!(down > far, "a brick glides: {far} m far and {down} m down");
}

#[test]
fn wind_takes_along_what_floats() {
    let wind = Vec3::new(6.0, 0.0, 0.0);
    let (mut world, sky) = world(Air { wind, ..Air::default() });
    world.get_mut::<Place>(sky).unwrap().gravity = Vec3::ZERO;
    let cube = craft(&mut world, sky, Quat::NONE, &[(BLOCK, [0, 0, 0])]);
    for seconds in [1.0, 60.0, 240.0] {
        run(&mut world, seconds);
        let now = velocity(&world, cube);
        // What it still lacks shrinks by its own square.
        let time = (world.tick - 1) as f32 * TICK;
        let lacks = 1.0 / (1.0 / 6.0 + 0.5 * 1.2 * 0.9 * 0.25 / 60.0 * time);
        println!("{now:?} after {time:.0} s, and it should lack {lacks:.2}");
        assert!((wind.x - now.x - lacks).abs() < 0.06 && now.y.abs() + now.z.abs() < 0.01);
    }
}

#[test]
fn a_machine_knows_how_broad_it_is() {
    let (mut world, sky) = world(Air::default());
    let craft = craft(&mut world, sky, Quat::NONE, &GLIDER[..10]);
    let machines = world.refresh::<Machines>();
    let [x, y, z] = machines.of(craft).unwrap().sides();
    // Eight along the keel and two on top, each a quarter of a square metre.
    assert_eq!([x.0, y.0, z.0], [2.5, 2.0, 0.5]);
    assert!((z.1 - Vec3::new(0.25, 0.5, z.1.z)).length() < 1e-5);
}
