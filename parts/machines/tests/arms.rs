//! Pistons and rotors.

use das_entity::{Entity, World};
use das_forces::{Driven, Joint, Swung, joint, step};
use das_machines::{
    Arm, ArmKind, Machine, Part, PartKind, build, extend, found, prepare, reach_of, register, remove, send,
    turn, whole, work_arms,
};
use das_math::{DVec3, Vec3};
use das_place::{Place, Spot, move_places};

const TICK: f32 = 1.0 / 60.0;
const BLOCK: u16 = 1;
const PISTON: u16 = 2;
const ROTOR: u16 = 3;

fn world() -> World {
    let mut world = World::new();
    world.register::<Spot>();
    world.register::<Place>();
    das_physics::register(&mut world);
    das_forces::register(&mut world);
    register(&mut world);
    world.tick = 1;
    let kind = |number: u16| PartKind { number: number.into(), ..PartKind::default() };
    world.spawn(kind(BLOCK));
    let piston = ArmKind { high: 3.0, speed: 1.0, ..ArmKind::default() };
    world.spawn((PartKind { high: 2, ..kind(PISTON) }, piston));
    let rotor = ArmKind { moves: joint::HINGE, high: 0.0, speed: 2.0, ..ArmKind::default() };
    world.spawn((kind(ROTOR), rotor));
    world
}

fn part(kind: u16, x: i16, y: i16, z: i16) -> Part {
    Part { kind, x, y, z, anchor: true, ..Part::default() }
}

/// A row of five blocks, and an arm on the first.
fn with_arm(world: &mut World, kind: u16, anchored: bool) -> (Entity, Entity, Arm) {
    let place = Place { gravity: Vec3::new(0.0, -9.81, 0.0), ..Place::default() };
    let ground = if anchored { world.spawn((Spot::default(), place)) } else { Entity::NONE };
    let base = found(world, Spot { place: ground, ..Spot::default() }, Place::default(), 0.5, anchored);
    world.refresh_all();
    for x in 0..5 {
        build(world, base, part(BLOCK, x, 0, 0)).unwrap();
    }
    let id = build(world, base, part(kind, 0, 1, 0)).unwrap();
    let arm = extend(world, base, id).unwrap().expect("it is an arm");
    (base, arm, *world.get::<Arm>(arm).unwrap())
}

fn run(world: &mut World, seconds: f32) {
    for _ in 0..(seconds / TICK).round() as u32 {
        world.tick += 1;
        prepare(world);
        world.refresh_all();
        work_arms(world, TICK);
        step(world, TICK);
        move_places(world, TICK);
    }
}

fn reach(world: &World, arm: Entity) -> f32 {
    reach_of(world, arm).unwrap()
}

#[test]
fn a_piston_lifts_what_is_built_on_it() {
    let mut world = world();
    let (_, arm, Arm { head, .. }) = with_arm(&mut world, PISTON, true);
    // The head is at 0, 3, 0. A tower of ten blocks, 500 kg.
    for y in 4..14 {
        build(&mut world, head, part(BLOCK, 0, y, 0)).unwrap();
    }
    run(&mut world, 1.0);
    assert!(reach(&world, arm).abs() < 0.02, "it moves by itself: {}", reach(&world, arm));
    send(&mut world, arm, 2.0);
    run(&mut world, 1.0);
    let half_way = reach(&world, arm);
    assert!((0.7..1.1).contains(&half_way), "a metre a second, but it went {half_way}");
    run(&mut world, 3.0);
    let (far, spot) = (reach(&world, arm), *world.get::<Spot>(head).unwrap());
    println!("after 4 s it is {far:.3} m out, and the tower is at {:?}", spot.at);
    assert!((far - 2.0).abs() < 0.02 && (spot.at.y - 2.0).abs() < 0.02 && spot.at.x.abs() < 0.02);
    // Not further than it goes, and back again.
    send(&mut world, arm, 99.0);
    run(&mut world, 4.0);
    assert!((reach(&world, arm) - 3.0).abs() < 0.02);
    send(&mut world, arm, 0.0);
    run(&mut world, 5.0);
    assert!(reach(&world, arm).abs() < 0.02);
}

#[test]
fn a_rotor_turns_and_both_sides_feel_it() {
    let mut world = world();
    let (base, arm, Arm { head, .. }) = with_arm(&mut world, ROTOR, false);
    for x in 1..4 {
        build(&mut world, head, part(BLOCK, x, 2, 0)).unwrap();
    }
    send(&mut world, arm, 1.0);
    run(&mut world, 2.0);
    // Along the axis, which tumbles with the base.
    let up = world.get::<Spot>(base).unwrap().turn.up();
    let spin = |world: &World, who: Entity| world.get::<Place>(who).unwrap().spin.dot(up);
    let (a, b) = (spin(&world, head), spin(&world, base));
    println!("the head turns at {a:.3} and the base at {b:.3}");
    assert!((a - b - 1.0).abs() < 0.03, "it should turn at 1 from one to the other");
    assert!(a.abs() > 0.05 && b.abs() > 0.05 && a * b < 0.0, "what floats free turns against it");
    // They still sit on each other.
    let top = |who: Entity| {
        let spot = world.get::<Spot>(who).unwrap();
        spot.at + spot.turn.turn(Vec3::new(0.25, 1.0, 0.25)).wide()
    };
    assert!(top(head).distance(top(base)) < 0.02, "the head left the base");
    assert_eq!(whole(&world, base), [base, head]);
}

#[test]
fn a_head_that_turns_on_its_base_does_not_hold_it() {
    let mut world = world();
    let (base, arm, Arm { head, joint, .. }) = with_arm(&mut world, ROTOR, false);
    world.insert(base, Driven::default());
    send(&mut world, arm, 1.0);
    for _ in 0..60 {
        run(&mut world, TICK);
        assert!(!world.get::<Driven>(base).unwrap().held && world.get::<Swung>(head).unwrap().held == 0);
    }
    assert_eq!(world.get::<Spot>(joint).unwrap().place, base, "browsers hear of the joint with the base");
}

#[test]
fn an_arm_goes_with_its_piece_and_its_head_is_free_without_it() {
    let mut world = world();
    let (base, arm, Arm { head, .. }) = with_arm(&mut world, PISTON, false);
    send(&mut world, arm, 1.0);
    run(&mut world, 2.0);
    // Cut the row in two. The larger piece may stay, and the arm goes with its own.
    remove(&mut world, base, &[2]);
    run(&mut world, 1.0);
    let own = world.get::<Spot>(arm).unwrap().place;
    let joint = *world.get::<Joint>(world.get::<Arm>(arm).unwrap().joint).unwrap();
    assert_eq!((joint.a, joint.b), (head, own));
    assert!((reach(&world, arm) - 1.0).abs() < 0.02);
    // Now the arm's own part goes.
    let id = world.list::<Part>(own).iter().find(|part| part.kind == PISTON).unwrap().id;
    remove(&mut world, own, &[id]);
    run(&mut world, 0.1);
    assert!(!world.is_alive(arm) && world.has::<Machine>(head));
    assert_eq!(world.view::<&Joint>().count(), 0, "a joint is left over");
    // Somebody ends only the arm, as `cargo das edit end` can. Both machines live on, and nothing joins them any more.
    let mut world = self::world();
    let (base, arm, Arm { head, .. }) = with_arm(&mut world, PISTON, false);
    world.despawn(arm);
    run(&mut world, 0.1);
    assert!(world.has::<Machine>(base) && world.has::<Machine>(head));
    assert_eq!(world.view::<&Joint>().count(), 0, "the head still hangs on a joint without an arm");
    // And the head by itself.
    let mut world = self::world();
    let (_, arm, Arm { head, .. }) = with_arm(&mut world, PISTON, true);
    let foot = world.list::<Part>(head)[0].id;
    remove(&mut world, head, &[foot]);
    run(&mut world, 0.1);
    assert!(world.get::<Arm>(arm).unwrap().head.is_none());
    assert_eq!(world.view::<&Joint>().count(), 0);
}

#[test]
fn an_arm_follows_its_machine_into_another_place() {
    let mut world = world();
    let (base, arm, Arm { head, .. }) = with_arm(&mut world, PISTON, false);
    run(&mut world, 0.5);
    let at = Spot { at: DVec3::new(40.0, 5.0, 0.0), turn: turn(5), ..Spot::default() };
    let planet = world.spawn((at, Place::default()));
    let (spot, _) =
        das_place::cross_over(&world, &world.get::<Spot>(base).copied().unwrap(), Vec3::ZERO, planet);
    world.insert(base, spot);
    run(&mut world, 0.5);
    assert_eq!(world.get::<Spot>(head).unwrap().place, planet);
    assert!(reach(&world, arm).abs() < 0.02, "it moved by {}", reach(&world, arm));
}
