//! Tests behind the promises in trust.toml. Numbers are compared with what physics says, not with old results.

use das_entity::{Entity, World};
use das_forces::{
    Broke, Bump, Driven, Joint, Mass, Moving, Swung, burst, glide, joint, push, register, speed_at, step,
};
use das_math::{DVec3, Quat, Random, Vec3, cos, sin};
use das_physics::{Collider, Form, Solid, Space, What, form, layer};
use das_place::{Place, Spot, move_places};
use std::time::Instant;

const TICK: f32 = 1.0 / 60.0;
const G: f32 = 9.81;

struct Scene {
    world: World,
    room: Entity,
}

impl Scene {
    fn new(gravity: f32) -> Self {
        let mut world = World::new();
        world.register::<Spot>();
        world.register::<Place>();
        das_physics::register(&mut world);
        register(&mut world);
        world.tick = 1;
        let place = Place { gravity: Vec3::new(0.0, -gravity, 0.0), ..Place::default() };
        let room = world.spawn((Spot::default(), place));
        Self { world, room }
    }

    fn with_floor() -> Self {
        let mut scene = Self::new(G);
        scene.wall([0.0, -0.5, 0.0], [60.0, 1.0, 60.0], Quat::NONE);
        scene
    }

    fn spot(&self, at: [f32; 3], turn: Quat) -> Spot {
        Spot { at: Vec3::from_array(at).wide(), turn, place: self.room }
    }

    fn wall(&mut self, at: [f32; 3], size: [f32; 3], turn: Quat) -> Entity {
        let collider = Collider { size: Vec3::from_array(size), ..Collider::default() };
        self.world.spawn((self.spot(at, turn), collider))
    }

    fn thing(&mut self, at: [f32; 3], turn: Quat, size: [f32; 3], form: u32, mass: Mass) -> Entity {
        let collider = Collider { size: Vec3::from_array(size), form, ..Collider::default() };
        self.world.spawn((self.spot(at, turn), collider, mass))
    }

    fn cube(&mut self, at: [f32; 3], size: f32) -> Entity {
        let kilograms = size * size * size * 500.0;
        self.thing(at, Quat::NONE, [size; 3], form::BOX, Mass { kilograms, ..Mass::default() })
    }

    fn tick(&mut self) {
        self.world.tick += 1;
        self.world.refresh_all();
        step(&mut self.world, TICK);
        move_places(&mut self.world, TICK);
    }

    fn ticks(&mut self, count: u32) {
        for _ in 0..count {
            self.tick();
            self.world.forget_mail();
        }
    }

    fn at(&self, who: Entity) -> DVec3 {
        self.world.get::<Spot>(who).unwrap().at
    }

    fn turn(&self, who: Entity) -> Quat {
        self.world.get::<Spot>(who).unwrap().turn
    }

    fn moving(&self, who: Entity) -> Moving {
        self.world.get_or_default(who)
    }

    fn set_speed(&mut self, who: Entity, velocity: Vec3, spin: Vec3) {
        self.world.insert(who, Moving { velocity, spin, ..Moving::default() });
    }
}

fn smooth() -> Mass {
    Mass { drag: 0.0, bounce: 0.0, ..Mass::default() }
}

#[test]
fn things_fall_as_fast_as_they_should() {
    let mut scene = Scene::new(G);
    let who = scene.thing([0.0, 100.0, 0.0], Quat::NONE, [1.0; 3], form::BOX, smooth());
    let half =
        scene.thing([5.0, 100.0, 0.0], Quat::NONE, [1.0; 3], form::BALL, Mass { weight: 0.5, ..smooth() });
    scene.ticks(120);
    let fallen = 100.0 - scene.at(who).y;
    assert!((fallen - 0.5 * 9.81 * 4.0).abs() < 0.1, "{fallen} m in two seconds");
    assert!((100.0 - scene.at(half).y - fallen / 2.0).abs() < 0.05);
}

#[test]
fn what_lies_still_sleeps_and_nothing_changes_any_more() {
    let mut scene = Scene::with_floor();
    let all = [
        scene.cube([0.0, 0.6, 0.0], 1.0),
        scene.thing([3.0, 1.0, 0.0], Quat::around(Vec3::X, 0.4), [0.6, 1.2, 0.8], form::BOX, Mass::default()),
        scene.thing(
            [6.0, 1.0, 0.0],
            Quat::around(Vec3::Z, 1.5),
            [0.5, 1.4, 0.5],
            form::CAPSULE,
            Mass::default(),
        ),
        scene.thing([9.0, 1.0, 0.0], Quat::NONE, [1.0, 0.5, 1.0], form::CYLINDER, Mass::default()),
        scene.thing([12.0, 1.0, 0.0], Quat::NONE, [1.0, 1.0, 2.0], form::WEDGE, Mass::default()),
        scene.thing([15.0, 1.0, 0.0], Quat::NONE, [0.5; 3], form::BALL, Mass::default()),
    ];
    scene.ticks(600);
    for who in all {
        let collider = *scene.world.get::<Collider>(who).unwrap();
        let spot = *scene.world.get::<Spot>(who).unwrap();
        let space = scene.world.refresh::<Space>();
        let what = What::layers(layer::SOLID).but(who);
        let touching = space.touching(&scene.world, Form::of(&collider), &spot, 0.02, what);
        assert!(scene.moving(who).is_asleep(), "{collider:?} is still moving: {:?}", scene.moving(who));
        assert!(touching.first().is_some_and(|near| near.gap.abs() < 0.006), "{collider:?}: {touching:?}");
    }
    let before = scene.world.fingerprints();
    scene.ticks(60);
    assert_eq!(scene.world.fingerprints(), before);
}

#[test]
fn a_tower_stands_and_falls_when_its_foot_is_taken_away() {
    let mut scene = Scene::with_floor();
    let tower: Vec<_> = (0..12).map(|i| scene.cube([0.0, 0.5 + i as f32, 0.0], 1.0)).collect();
    // A heavy one on a light one is the hard case.
    let light = scene.cube([5.0, 0.25, 0.0], 0.5);
    let heavy =
        scene.thing([5.0, 1.0, 0.0], Quat::NONE, [1.0; 3], form::BOX, Mass { kilograms: 2000.0, ..smooth() });
    scene.ticks(900);
    for (i, who) in tower.iter().enumerate() {
        let off = scene.at(*who) - DVec3::new(0.0, 0.5 + i as f64, 0.0);
        assert!(off.length() < 0.04, "number {i} is {off:?} off");
        assert!(scene.moving(*who).is_asleep());
    }
    assert!((scene.at(heavy).y - 1.0).abs() < 0.02 && (scene.at(light).y - 0.25).abs() < 0.02);
    scene.world.despawn(tower[0]);
    scene.ticks(120);
    let top = scene.at(tower[11]);
    assert!((top.y - 10.5).abs() < 0.1, "it came down by one: {top:?}");
}

#[test]
fn slopes_hold_what_is_rough_enough() {
    for (angle, friction, slides) in
        [(20.0_f32, 0.6, false), (28.0, 0.6, false), (40.0, 0.6, true), (20.0, 0.1, true)]
    {
        let mut scene = Scene::new(G);
        let tilt = Quat::around(Vec3::Z, angle.to_radians());
        scene.wall([0.0, 0.0, 0.0], [80.0, 1.0, 10.0], tilt);
        let at = tilt.turn(Vec3::new(0.0, 1.0, 0.0)).to_array();
        let mass = Mass { friction, ..smooth() };
        let who = scene.thing(at, tilt, [1.0; 3], form::BOX, mass);
        scene.ticks(120);
        let slid = scene.at(who).distance(Vec3::from_array(at).wide());
        let (s, c) = (sin(angle.to_radians()), cos(angle.to_radians()));
        let expected = f64::from(0.5 * G * (s - friction * c) * 4.0);
        if slides {
            assert!((slid - expected).abs() < expected * 0.04, "{angle} degrees: {slid} m, not {expected}");
        } else {
            assert!(slid < 0.02, "{angle} degrees: slid {slid} m");
        }
    }
}

#[test]
fn a_ball_bounces_as_high_as_it_should_and_rolls_as_fast() {
    let mut scene = Scene::with_floor();
    let mass = Mass { bounce: 0.7, ..smooth() };
    let ball = scene.thing([0.0, 3.2, 0.0], Quat::NONE, [0.4; 3], form::BALL, mass);
    let mut highest = 0.0_f64;
    let mut heard = Vec::new();
    for _ in 0..110 {
        scene.tick();
        heard.extend(scene.world.hear::<Bump>());
        if !heard.is_empty() {
            highest = highest.max(scene.at(ball).y - 0.2);
        }
    }
    let expected = 3.0 * 0.49;
    assert!((highest - expected).abs() < 0.12, "{highest} m, not {expected}");
    let speed = (2.0 * G * 3.0).sqrt();
    assert!((heard[0].speed - speed).abs() < 0.3 && heard[0].who == ball, "{heard:?}");
    assert!((heard[0].impulse - 10.0 * speed * 1.7).abs() < 15.0, "{heard:?}");
    // Down a slope a ball that does not slip gets 5/7 of the speed of one that slides.
    let mut scene = Scene::new(G);
    let tilt = Quat::around(Vec3::Z, 0.2);
    scene.wall([0.0, 0.0, 0.0], [80.0, 1.0, 10.0], tilt);
    let at = tilt.turn(Vec3::new(0.0, 0.7, 0.0));
    let ball = scene.thing(at.to_array(), Quat::NONE, [0.4; 3], form::BALL, smooth());
    scene.ticks(120);
    let (rolled, expected) =
        (scene.at(ball).distance(at.wide()), f64::from(0.5 * G * sin(0.2) * 4.0 * 5.0 / 7.0));
    assert!((rolled - expected).abs() < expected * 0.03, "{rolled} m, not {expected}");
}

#[test]
fn nothing_gets_lost_when_things_collide_in_space() {
    let mut random = Random::new(4);
    for case in 0..40 {
        let mut scene = Scene::new(0.0);
        let mut some = |most: f32| {
            Vec3::new(random.between(-most, most), random.between(-most, most), random.between(-most, most))
        };
        let turn = Quat::around(some(1.0).direction_or(Vec3::Y), 1.0);
        let a = scene.thing(
            [-2.0, 0.0, 0.0],
            turn,
            [1.0, 0.7, 1.4],
            form::BOX,
            Mass { kilograms: 30.0, ..smooth() },
        );
        let b = scene.thing(
            [2.0, 0.2, 0.1],
            Quat::NONE,
            [1.0; 3],
            case % 5,
            Mass { kilograms: 12.0, bounce: 0.5, ..smooth() },
        );
        scene.set_speed(a, Vec3::new(6.0, 0.0, 0.0) + some(0.5), Vec3::ZERO);
        scene.set_speed(b, Vec3::new(-3.0, 0.0, 0.0) + some(0.5), Vec3::ZERO);
        // Neither turns at first, so all of the turning later must come from how they pass each other.
        let sum = |scene: &Scene| {
            [(a, 30.0), (b, 12.0)].into_iter().fold((Vec3::ZERO, 0.0), |(sum, energy), (who, kilograms)| {
                let velocity = scene.moving(who).velocity;
                (sum + velocity * kilograms, energy + velocity.length_squared() * kilograms / 2.0)
            })
        };
        let before = sum(&scene);
        let mut met = 0;
        for _ in 0..90 {
            scene.tick();
            met += scene.world.hear::<Bump>().len();
        }
        let after = sum(&scene);
        assert!(met > 0, "case {case}: they missed");
        assert!(before.0.distance(after.0) < 0.05, "case {case}: {before:?} became {after:?}");
        assert!(after.1 < before.1, "case {case}: energy out of nowhere, {before:?} became {after:?}");
    }
}

#[test]
fn fast_things_do_not_get_through_thin_walls() {
    let mut random = Random::new(9);
    for case in 0..200 {
        let mut scene = Scene::new(G);
        scene.wall([10.0, 0.0, 0.0], [0.05, 30.0, 30.0], Quat::NONE);
        let size = random.between(0.05, 0.6);
        let mass = Mass { bounce: random.between(0.0, 1.0), ..Mass::default() };
        let who = scene.thing([random.between(0.0, 9.0), 0.0, 0.0], Quat::NONE, [size; 3], case % 2, mass);
        let speed = random.between(20.0, 400.0);
        scene.set_speed(who, Vec3::new(speed, 3.0, 2.0), Vec3::new(9.0, 5.0, 20.0));
        for _ in 0..60 {
            scene.ticks(1);
            assert!(scene.at(who).x < 10.0, "case {case}: {size} m at {speed} m/s got through");
        }
        // Something at rest that is hit becomes fast in the middle of a tick.
        let mut scene = Scene::new(0.0);
        scene.wall([1.0, 0.0, 0.0], [0.05, 30.0, 30.0], Quat::NONE);
        let rests =
            scene.thing([0.6, 0.0, 0.0], Quat::NONE, [0.2; 3], case % 2, Mass { kilograms: 0.5, ..smooth() });
        let comes = scene.thing(
            [-3.0, 0.0, 0.0],
            Quat::NONE,
            [0.3; 3],
            case % 2,
            Mass { kilograms: 50.0, ..smooth() },
        );
        scene.set_speed(comes, Vec3::new(speed, 0.0, 0.0), Vec3::ZERO);
        for _ in 0..60 {
            scene.ticks(1);
            let (x, other) = (scene.at(rests).x, scene.at(comes).x);
            assert!(x < 1.0 && other < 1.0, "case {case}: hit at {speed} m/s, it got through: {x}, {other}");
        }
    }
}

#[test]
fn joints_hold() {
    // A pendulum swings as often as its length says.
    let mut scene = Scene::new(G);
    let bob = scene.thing([0.3, -1.98, 0.0], Quat::NONE, [0.1; 3], form::BALL, smooth());
    let at_a = Vec3::new(-0.3, 1.98, 0.0);
    scene.world.spawn(Joint { a: bob, at_a, ..Joint::default() });
    let (mut crossings, mut before) = (Vec::new(), 0.3);
    for tick in 0..900 {
        scene.ticks(1);
        let x = scene.at(bob).x;
        if x < 0.0 && before >= 0.0 {
            crossings.push(tick);
        }
        before = x;
        let long = scene.at(bob).length();
        assert!((long - 2.0025).abs() < 0.01, "the string is {long} m long");
    }
    let period =
        f64::from(crossings[crossings.len() - 1] - crossings[0]) / 60.0 / (crossings.len() - 1) as f64;
    let expected = f64::from(std::f32::consts::TAU * (2.0025_f32 / G).sqrt()) * (1.0 + 0.15 * 0.15 / 16.0);
    assert!((period - expected).abs() < 0.03, "{period} s, not {expected}");

    // A door turns around its hinge, and only as far as it may.
    let mut scene = Scene::new(G);
    let door = scene.thing([0.5, 1.0, 0.0], Quat::NONE, [1.0, 2.0, 0.05], form::BOX, smooth());
    let up = Quat::between(Vec3::X, Vec3::Y);
    let hinge = Joint {
        a: door,
        at_a: Vec3::new(-0.5, 0.0, 0.0),
        at_b: Vec3::new(0.0, 1.0, 0.0),
        turn_a: up,
        turn_b: up,
        kind: joint::HINGE,
        low: -0.1,
        high: 1.2,
        ..Joint::default()
    };
    let hinge = scene.world.spawn(hinge);
    push(&mut scene.world, door, DVec3::new(1.0, 1.0, 0.0), Vec3::new(0.0, 0.0, -30.0));
    let mut widest = 0.0_f32;
    for _ in 0..300 {
        scene.ticks(1);
        let ahead = scene.turn(door).turn(Vec3::X);
        widest = widest.max(das_math::atan2(-ahead.z, ahead.x));
        assert!(ahead.y.abs() < 0.02, "it sags: {ahead:?}");
        let edge = scene.at(door) - (ahead * 0.5).wide();
        assert!(edge.distance(DVec3::new(0.0, 1.0, 0.0)) < 0.02, "it came off: {edge:?}");
    }
    assert!((1.1..1.25).contains(&widest), "it opened {widest}");
    // With a motor it turns by itself.
    let mut settings = *scene.world.get::<Joint>(hinge).unwrap();
    (settings.low, settings.high, settings.speed, settings.power) = (0.0, 0.0, 2.0, 500.0);
    scene.world.insert(hinge, settings);
    scene.ticks(120);
    assert!((scene.moving(door).spin.y - 2.0).abs() < 0.05, "{:?}", scene.moving(door));

    // A chain of ropes and a weld carry a weight, until it is too much.
    let mut scene = Scene::new(G);
    let beam = scene.thing([1.0, 0.0, 0.0], Quat::NONE, [2.0, 0.2, 0.2], form::BOX, smooth());
    let weld = Joint {
        a: beam,
        at_a: Vec3::new(-1.0, 0.0, 0.0),
        kind: joint::WELD,
        breaks: 1000.0,
        ..Joint::default()
    };
    let weld = scene.world.spawn(weld);
    let load =
        scene.thing([2.0, -1.9, 0.0], Quat::NONE, [0.4; 3], form::BOX, Mass { kilograms: 20.0, ..smooth() });
    let rope = Joint {
        a: load,
        b: beam,
        at_b: Vec3::new(1.0, 0.0, 0.0),
        kind: joint::ROPE,
        high: 1.9,
        ..Joint::default()
    };
    scene.world.spawn(rope);
    scene.ticks(600);
    let hangs = scene.at(load);
    assert!((hangs.y + 1.9).abs() < 0.15 && scene.at(beam).y > -0.15, "{hangs:?}, {:?}", scene.at(beam));
    scene.world.get_mut::<Mass>(load).unwrap().kilograms = 400.0;
    das_forces::wake(&mut scene.world, load);
    let mut broke = Vec::new();
    for _ in 0..120 {
        scene.tick();
        broke.extend(scene.world.hear::<Broke>());
    }
    assert_eq!(broke, [Broke { joint: weld, a: beam, b: Entity::NONE }]);
    assert!(scene.at(load).y < -10.0, "both fall");
}

#[test]
fn a_ship_is_one_thing_with_its_walls_and_whoever_is_inside_stays_there() {
    let mut scene = Scene::with_floor();
    let mass = Mass { kilograms: 20_000.0, inertia: Vec3::new(5e4, 9e4, 7e4), ..Mass::default() };
    let gravity = Vec3::new(0.0, -G, 0.0);
    let place = Place { gravity, inherits_gravity: false, ..Place::default() };
    let ship = scene.world.spawn((scene.spot([0.0, 4.0, 0.0], Quat::around(Vec3::Z, 0.15)), place, mass));
    let plate = |at: [f32; 3], size: [f32; 3]| {
        let spot = Spot { at: Vec3::from_array(at).wide(), place: ship, turn: Quat::NONE };
        (spot, Collider { size: Vec3::from_array(size), ..Collider::default() })
    };
    // A floor of many pieces, with walls.
    for x in -2..=2 {
        for z in -3..=3 {
            scene.world.spawn(plate([x as f32 * 2.0, 0.0, z as f32 * 2.0], [2.0, 0.2, 2.0]));
        }
        scene.world.spawn(plate([x as f32 * 2.0, 1.0, 7.0], [2.0, 2.0, 0.2]));
    }
    scene.world.spawn(plate([-5.1, 1.0, 0.0], [0.2, 2.2, 14.0]));
    let inside = plate([1.0, 0.6, 2.0], [1.0; 3]);
    let crate_ = scene.world.spawn((inside.0, inside.1, Mass::default()));
    scene.ticks(400);
    let at = scene.at(ship);
    assert!((at.y - 0.1).abs() < 0.03, "it lies on its floor: {at:?}");
    assert!(scene.moving(ship).is_asleep(), "{:?}", scene.moving(ship));
    let spot = *scene.world.get::<Spot>(crate_).unwrap();
    assert!(spot.place == ship && spot.at.distance(DVec3::new(1.0, 0.6, 2.0)) < 0.05, "{spot:?}");
    // Something heavy runs into it, and it gives way. What lies on its floor does not notice.
    let ball = scene.thing(
        [-12.0, 1.0, 0.0],
        Quat::NONE,
        [2.0; 3],
        form::BALL,
        Mass { kilograms: 9000.0, ..smooth() },
    );
    scene.set_speed(ball, Vec3::new(20.0, 0.0, 0.0), Vec3::ZERO);
    scene.ticks(90);
    assert!(scene.at(ship).x > 0.4, "{:?}", scene.at(ship));
}

#[test]
fn a_box_slides_over_a_floor_of_many_pieces_without_tripping() {
    let slide = |pieces: bool| {
        let mut scene = Scene::new(G);
        if pieces {
            for i in 0..40 {
                scene.wall([i as f32 * 0.5, -0.5, 0.0], [0.5, 1.0, 6.0], Quat::NONE);
            }
        } else {
            scene.wall([9.75, -0.5, 0.0], [20.0, 1.0, 6.0], Quat::NONE);
        }
        let who = scene.thing(
            [1.0, 0.25, 0.0],
            Quat::NONE,
            [0.5; 3],
            form::BOX,
            Mass { friction: 0.3, ..smooth() },
        );
        scene.set_speed(who, Vec3::new(7.0, 0.0, 0.0), Vec3::ZERO);
        scene.ticks(200);
        (scene.at(who), scene.turn(who).up())
    };
    let ((whole, _), (split, up)) = (slide(false), slide(true));
    let expected = 1.0 + 49.0 / (2.0 * 0.3 * 9.81);
    assert!((whole.x - expected).abs() < 0.15, "{whole:?}, not {expected}");
    assert!((split.x - whole.x).abs() < 0.1 && up.y > 0.999, "{split:?} instead of {whole:?}");
}

#[test]
fn bursts_throw_what_is_near_and_not_what_is_behind_a_wall() {
    let mut scene = Scene::with_floor();
    let near = scene.cube([2.0, 0.5, 0.0], 1.0);
    let far = scene.cube([5.0, 0.5, 0.0], 1.0);
    scene.wall([-2.0, 1.0, 0.0], [0.3, 3.0, 4.0], Quat::NONE);
    let hidden = scene.cube([-3.5, 0.5, 0.0], 1.0);
    scene.ticks(60);
    let spot = scene.spot([0.0, 0.6, 0.0], Quat::NONE);
    burst(&mut scene.world, &spot, 6.0, 4000.0);
    let speed = |who: Entity| speed_at(&scene.world, who, scene.at(who)).length();
    assert!(speed(near) > 3.0 && speed(far) > 0.5 && speed(near) > speed(far) * 1.8);
    assert_eq!(speed(hidden), 0.0);
}

#[test]
fn people_stop_a_box_but_not_a_ship() {
    let mut scene = Scene::with_floor();
    let person = |scene: &Scene, x: f32| {
        let collider = Collider {
            size: Vec3::new(0.7, 1.8, 0.7),
            form: form::CAPSULE,
            layers: layer::BODY,
            ..Collider::default()
        };
        (scene.spot([x, 0.9, 0.0], Quat::NONE), collider)
    };
    scene.world.spawn(person(&scene, 0.0));
    scene.world.spawn(person(&scene, 10.0));
    let light =
        scene.thing([0.0, 2.1, 0.0], Quat::NONE, [0.4; 3], form::BOX, Mass { kilograms: 8.0, ..smooth() });
    let heavy = scene.thing(
        [10.0, 3.0, 0.0],
        Quat::NONE,
        [2.0; 3],
        form::BOX,
        Mass { kilograms: 9000.0, ..smooth() },
    );
    scene.ticks(60);
    assert!(scene.at(light).y > 1.95, "it lies on a head: {:?}", scene.at(light));
    assert!(scene.at(heavy).y < 1.5, "nobody can carry that: {:?}", scene.at(heavy));
}

#[test]
fn a_hull_of_many_parts_flies_around_its_middle_and_lands() {
    let mut scene = Scene::with_floor();
    let place = Place { gravity: Vec3::new(0.0, -G, 0.0), inherits_gravity: false, ..Place::default() };
    // Everything lies far from its spot, so that turning around the wrong point shows.
    let middle = Vec3::new(20.0, 3.0, 0.0);
    let mass = Mass { kilograms: 5000.0, middle, inertia: Vec3::new(2e4, 3e4, 2e4), ..smooth() };
    let ship = scene.world.spawn((scene.spot([0.0, 40.0, 0.0], Quat::NONE), place, mass));
    for x in 0..10 {
        for z in 0..10 {
            let at = Vec3::new(x as f32 - 4.5, -0.6, z as f32 - 4.5);
            let solid = Solid { size: Vec3::new(1.0, 0.2, 1.0), middle: middle + at, ..Solid::default() };
            scene.world.list_push(ship, solid);
        }
    }
    let on_board = Spot { at: (middle + Vec3::new(1.0, 0.0, 1.0)).wide(), place: ship, ..Spot::default() };
    let crate_ = scene.world.spawn((on_board, Collider::default(), Mass::default()));
    scene.ticks(60);
    scene.world.get_mut::<Place>(ship).unwrap().spin = Vec3::new(0.0, 1.0, 0.0);
    let balance = |scene: &Scene| scene.at(ship) + scene.turn(ship).turn(middle).wide();
    let start = balance(&scene);
    scene.ticks(60);
    let end = balance(&scene);
    assert!((end.x - start.x).abs() < 0.02 && (end.z - start.z).abs() < 0.02, "{start:?} became {end:?}");
    assert!(scene.turn(ship).angle_to(Quat::NONE) > 0.9);
    assert!(scene.moving(crate_).is_asleep(), "a crate on board sleeps while the ship falls and turns");
    scene.ticks(600);
    let end = balance(&scene);
    assert!((end.y - 0.7).abs() < 0.05 && scene.moving(ship).is_asleep(), "{end:?} {:?}", scene.moving(ship));
    assert!(scene.at(crate_).distance(on_board.at) < 0.05);
    // Its floor goes away under the crate.
    for index in (0..100).rev() {
        if scene.world.list::<Solid>(ship)[index].middle.distance(middle + Vec3::new(1.0, -0.6, 1.0)) < 1.6 {
            scene.world.list_remove::<Solid>(ship, index);
        }
    }
    scene.ticks(60);
    assert!(scene.at(crate_).y < on_board.at.y - 0.1, "it fell through the hole: {:?}", scene.at(crate_));
}

/// A ship as heavy as a van, that balances away from its spot.
fn ship(scene: &mut Scene) -> Entity {
    let middle = Vec3::new(1.0, 0.5, -3.0);
    let inertia = Vec3::new(9000.0, 12000.0, 5000.0);
    let mass = Mass { kilograms: 3000.0, middle, inertia, drag: 0.0, ..Mass::default() };
    let hull = [Solid { size: Vec3::new(4.0, 3.0, 9.0), middle, ..Solid::default() }];
    let spot =
        scene.spot([0.0, 20.0, 0.0], Quat::around(Vec3::new(0.3, 1.0, 0.2).direction_or(Vec3::Y), 0.7));
    let ship = scene.world.spawn((spot, Place::default(), mass, Driven::default()));
    scene.world.list_set(ship, &hull);
    ship
}

#[test]
fn a_push_on_a_ship_counts_once_whether_it_moves_or_not() {
    let mut scene = Scene::new(0.0);
    let ship = ship(&mut scene);
    let balance = |world: &World| {
        let (spot, mass) = (world.get::<Spot>(ship).unwrap(), world.get::<Mass>(ship).unwrap());
        spot.at + spot.turn.turn(mass.middle).wide()
    };
    for round in 1..4 {
        // Two metres beside the middle, so that it turns as well.
        let at = balance(&scene.world) + DVec3::new(2.0, 0.0, 0.0);
        push(&mut scene.world, ship, at, Vec3::new(0.0, 0.0, 3000.0));
        let before = balance(&scene.world);
        scene.ticks(60);
        let moved = (balance(&scene.world) - before).narrow();
        assert!((moved.z - round as f32).abs() < 0.02, "push {round}: {moved:?} in a second");
        assert!(moved.x.abs() + moved.y.abs() < 0.02, "{moved:?}");
    }
    assert!(scene.world.get::<Place>(ship).unwrap().spin.length() > 0.3);
}

#[test]
fn a_browser_guesses_a_ship_as_the_server_moves_it() {
    let mut server = Scene::new(2.0);
    let ship = ship(&mut server);
    server.ticks(2);
    let mut worst = 0.0_f64;
    for burn in 0..6 {
        // The browser knows what it is told, which is not everything.
        let mut browser = Scene::new(2.0);
        let told = self::ship(&mut browser);
        browser.world.insert(told, *server.world.get::<Spot>(ship).unwrap());
        browser.world.insert(told, *server.world.get::<Place>(ship).unwrap());
        browser.world.insert(told, *server.world.get::<Driven>(ship).unwrap());
        for tick in 0..30 {
            let force = Vec3::new(0.0, 9000.0, -20000.0 * f32::from(burn % 2 == 0));
            let twist = Vec3::new(3000.0, -8000.0, 4000.0) * if tick < 15 { 1.0 } else { -0.5 };
            for (world, ship) in [(&mut server.world, ship), (&mut browser.world, told)] {
                let mut driven = world.get_mut::<Driven>(ship).unwrap();
                (driven.force, driven.twist) = (force, twist);
            }
            server.tick();
            browser.world.tick += 1;
            glide(&mut browser.world, TICK);
            move_places(&mut browser.world, TICK);
            let (a, b) = (server.world.get::<Spot>(ship).unwrap(), browser.world.get::<Spot>(told).unwrap());
            // The balance, and the end of a long ship.
            for far in [Vec3::new(1.0, 0.5, -3.0), Vec3::new(20.0, 0.0, 20.0)] {
                let [a, b] = [a, b].map(|spot| spot.at + spot.turn.turn(far).wide());
                worst = worst.max(a.distance(b));
            }
        }
    }
    let speed = server.world.get::<Driven>(ship).unwrap().velocity.length();
    println!("half a second ahead of the server the guess is off by {:.3} mm at {speed:.0} m/s", worst * 1e3);
    assert!(worst < 0.001 && speed > 5.0, "{worst} at {speed} m/s");
}

#[test]
fn a_landed_ship_is_not_guessed_to_fall() {
    let mut scene = Scene::with_floor();
    let ship = ship(&mut scene);
    scene.ticks(1);
    assert!(!scene.world.get::<Driven>(ship).unwrap().held, "it flies");
    scene.ticks(600);
    assert!(scene.world.get::<Driven>(ship).unwrap().held);
    let before = *scene.world.get::<Spot>(ship).unwrap();
    for _ in 0..30 {
        glide(&mut scene.world, TICK);
        move_places(&mut scene.world, TICK);
    }
    assert!(before.at.distance(scene.world.get::<Spot>(ship).unwrap().at) < 0.01);
    // Its engines wake it up.
    scene.world.get_mut::<Driven>(ship).unwrap().force =
        before.turn.inverse().turn(Vec3::new(0.0, 60_000.0, 0.0));
    scene.ticks(60);
    assert!(scene.at(ship).y > before.at.y + 3.0);
}

fn heap(seed: u64, count: u32) -> Scene {
    let mut random = Random::new(seed);
    let mut scene = Scene::with_floor();
    for side in [-1.0, 1.0] {
        scene.wall([side * 6.0, 2.0, 0.0], [1.0, 6.0, 13.0], Quat::NONE);
        scene.wall([0.0, 2.0, side * 6.0], [13.0, 6.0, 1.0], Quat::NONE);
    }
    for i in 0..count {
        let mut side = || random.between(0.3, 1.0);
        let size = [side(), side(), side()];
        let (x, z) = (random.between(-4.5, 4.5), random.between(-4.5, 4.5));
        let turn = Quat::around(Vec3::new(x, 1.0, z).direction_or(Vec3::Y), random.between(0.0, 6.0));
        let mass = Mass { kilograms: size[0] * size[1] * size[2] * 400.0, ..Mass::default() };
        scene.thing([x, 1.0 + i as f32 * 0.12, z], turn, size, random.below(5), mass);
    }
    scene
}

#[test]
fn a_heap_comes_to_rest_and_nobody_leaves_the_box() {
    let mut scene = heap(3, 120);
    scene.ticks(1200);
    let space = scene.world.refresh::<Space>();
    let (mut asleep, mut deepest) = (0, 0.0_f32);
    for (who, (spot, collider, moving, _)) in scene.world.view::<(&Spot, &Collider, &Moving, &Mass)>() {
        let DVec3 { x, y, z } = spot.at;
        assert!(x.abs() < 5.6 && z.abs() < 5.6 && y > -0.02, "one got out: {spot:?}");
        let what = What::layers(layer::SOLID).but(who);
        let first = space
            .touching(&scene.world, Form::of(collider), spot, 0.0, what)
            .first()
            .map_or(0.0, |near| near.gap);
        deepest = deepest.min(first);
        asleep += u32::from(moving.is_asleep());
    }
    println!("{asleep} of 120 sleep, the deepest overlap is {} mm", -deepest * 1000.0);
    assert!(asleep >= 110 && deepest > -0.03, "{asleep} sleep, {deepest} m inside each other");
}

#[test]
fn the_same_start_gives_the_same_end_and_a_loaded_world_goes_on_as_before() {
    let mut one = heap(5, 40);
    let mut two = heap(5, 40);
    one.ticks(90);
    two.ticks(90);
    assert_eq!(one.world.fingerprint(), two.world.fingerprint());
    let saved = one.world.save();
    let mut loaded = heap(5, 0);
    loaded.world.load(&saved).unwrap();
    for tick in 0..120 {
        one.ticks(1);
        loaded.ticks(1);
        assert_eq!(one.world.fingerprints(), loaded.world.fingerprints(), "different after {tick} ticks");
    }
}

#[test]
fn nonsense_is_harmless() {
    let bad = [0.0, -1.0, f32::NAN, f32::INFINITY, 1e30, 1e-30];
    for value in bad {
        let mut scene = Scene::with_floor();
        let good = scene.cube([0.0, 0.5, 0.0], 1.0);
        let mass = Mass { kilograms: value, ..Mass::default() };
        let odd = scene.thing([0.2, 1.6, 0.1], Quat::NONE, [1.0; 3], form::BOX, mass);
        let flat = scene.thing([0.1, 2.8, 0.0], Quat::NONE, [1.0, value, 1.0], form::BOX, Mass::default());
        let rough = Mass {
            friction: value,
            bounce: value,
            drag: value,
            inertia: Vec3::new(value, 1.0, 1.0),
            ..Mass::default()
        };
        let rough = scene.thing([4.0, 1.0, 0.0], Quat::NONE, [1.0; 3], form::BOX, rough);
        scene.set_speed(flat, Vec3::new(value, 0.0, 0.0), Vec3::new(0.0, value, 0.0));
        scene.world.spawn(Joint {
            a: rough,
            b: odd,
            kind: 99,
            at_a: Vec3::new(value, 0.0, 0.0),
            soft: value,
            ..Joint::default()
        });
        scene.world.spawn(Joint { a: good, b: good, kind: joint::WELD, ..Joint::default() });
        push(&mut scene.world, rough, DVec3::ZERO, Vec3::new(value, value, 0.0));
        scene.ticks(60);
        for who in [good, odd, flat, rough] {
            assert!(
                scene.at(who).is_finite() && scene.turn(who).to_array().iter().all(|part| part.is_finite()),
                "{value}: {who:?} of {:?} is at {:?}",
                [good, odd, flat, rough],
                scene.at(who)
            );
        }
    }
}

#[test]
#[ignore = "budget: run in release by cargo xtask check"]
fn budget_500_awake() {
    let mut scene = heap(8, 500);
    scene.ticks(150);
    let mut times: Vec<(f64, usize)> = Vec::new();
    for _ in 0..200 {
        scene.world.tick += 1;
        scene.world.refresh_all();
        let start = Instant::now();
        step(&mut scene.world, TICK);
        let time = start.elapsed().as_secs_f64() * 1e3;
        let awake = scene.world.view::<&Moving>().filter(|(_, moving)| !moving.is_asleep()).count();
        times.push((time, awake));
        scene.world.forget_mail();
    }
    times.sort_by(|a, b| a.0.total_cmp(&b.0));
    let (typical, awake) = times[100];
    println!("{awake} things in a heap, all touching: {typical:.2} ms, slowest {:.2} ms", times[199].0);
    assert!(typical < 6.0, "over the budget of 6 ms: {typical:.2} ms");
}

#[test]
fn a_browser_does_not_guess_what_hangs_on_a_joint() {
    let mut scene = Scene::new(0.0);
    let ship = scene.thing([0.0; 3], Quat::NONE, [1.0; 3], form::BOX, smooth());
    let alone = scene.thing([9.0, 0.0, 0.0], Quat::NONE, [1.0; 3], form::BOX, smooth());
    let crane = scene.thing([0.0, 3.0, 0.0], Quat::NONE, [1.0; 3], form::BOX, smooth());
    for who in [ship, alone] {
        scene.world.insert(who, Driven { force: Vec3::new(500.0, 0.0, 0.0), ..Driven::default() });
    }
    let at_b = Vec3::new(0.0, 3.0, 0.0);
    let joint = scene.world.spawn(Joint { a: crane, b: ship, at_b, ..Joint::default() });
    scene.ticks(5);
    let held = |scene: &Scene, who| scene.world.get::<Driven>(who).unwrap().held;
    assert!(held(&scene, ship) && !held(&scene, alone));
    scene.world.despawn(joint);
    scene.ticks(5);
    assert!(!held(&scene, ship), "the crane is gone, so its way can be guessed again");
}

/// A ship with a heavy wheel on a motor on top, and a mast on the wheel.
fn ship_with_a_wheel(scene: &mut Scene) -> (Entity, [Entity; 2]) {
    let ship = ship(scene);
    let spot = *scene.world.get::<Spot>(ship).unwrap();
    let on = |scene: &mut Scene, up: f32, size: Vec3| {
        let inertia = Vec3::new(1.0, 1.0, 1.0) * (400.0 * size.length_squared() / 12.0);
        let mass = Mass { kilograms: 400.0, middle: Vec3::Y * 0.2, inertia, drag: 0.0, ..Mass::default() };
        let at = spot.at + spot.turn.turn(Vec3::Y * up).wide();
        let who = scene.world.spawn((Spot { at, ..spot }, Place::default(), mass));
        scene.world.list_set(who, &[Solid { size, ..Solid::default() }]);
        who
    };
    let wheel = on(scene, 3.0, Vec3::new(4.0, 0.5, 1.0));
    let mast = on(scene, 5.0, Vec3::new(0.3, 2.0, 0.3));
    let up = Quat::around(Vec3::Z, std::f32::consts::FRAC_PI_2);
    let joint = |a, b, high: f32| Joint {
        a,
        b,
        at_b: Vec3::Y * high,
        turn_a: up,
        turn_b: up,
        kind: joint::HINGE,
        ..Joint::default()
    };
    scene.world.spawn(Joint { speed: 1.5, power: 40_000.0, ..joint(wheel, ship, 3.0) });
    scene.world.spawn(Joint { kind: joint::WELD, ..joint(mast, wheel, 2.0) });
    (ship, [wheel, mast])
}

#[test]
fn a_browser_guesses_a_ship_with_what_turns_on_it() {
    let mut server = Scene::new(2.0);
    let (ship, [wheel, mast]) = ship_with_a_wheel(&mut server);
    server.ticks(60);
    assert!(!server.world.get::<Driven>(ship).unwrap().held, "nothing holds it");
    let mut worst = 0.0_f64;
    for burn in 0..6 {
        let mut browser = Scene::new(2.0);
        let (told, [their_wheel, their_mast]) = ship_with_a_wheel(&mut browser);
        let pairs = [(ship, told), (wheel, their_wheel), (mast, their_mast)];
        for (ours, theirs) in pairs {
            browser.world.insert(theirs, *server.world.get::<Spot>(ours).unwrap());
            browser.world.insert(theirs, *server.world.get::<Place>(ours).unwrap());
            if let Some(swung) = server.world.get::<Swung>(ours).copied() {
                browser.world.insert(theirs, swung);
            }
        }
        browser.world.insert(told, *server.world.get::<Driven>(ship).unwrap());
        for tick in 0..30 {
            let force = Vec3::new(0.0, 9000.0, -20000.0 * f32::from(burn % 2 == 0));
            let twist = Vec3::new(3000.0, -8000.0, 4000.0) * if tick < 15 { 1.0 } else { -0.5 };
            for (world, ship) in [(&mut server.world, ship), (&mut browser.world, told)] {
                let mut driven = world.get_mut::<Driven>(ship).unwrap();
                (driven.force, driven.twist) = (force, twist);
            }
            server.tick();
            browser.world.tick += 1;
            glide(&mut browser.world, TICK);
            move_places(&mut browser.world, TICK);
            for (ours, theirs) in pairs {
                let (a, b) =
                    (server.world.get::<Spot>(ours).unwrap(), browser.world.get::<Spot>(theirs).unwrap());
                for far in [Vec3::ZERO, Vec3::new(2.0, 0.0, 2.0)] {
                    let [a, b] = [a, b].map(|spot| spot.at + spot.turn.turn(far).wide());
                    worst = worst.max(a.distance(b));
                }
            }
        }
    }
    let turns =
        server.world.get::<Place>(wheel).unwrap().spin - server.world.get::<Place>(ship).unwrap().spin;
    println!("half a second ahead, the ship and its wheel are off by {:.3} mm", worst * 1e3);
    assert!((turns.length() - 1.5).abs() < 0.05, "the wheel turns at {}", turns.length());
    assert!(worst < 0.02, "{worst} m");
    // As soon as the mast touches something, nobody can know.
    let spot = *server.world.get::<Spot>(mast).unwrap();
    let way = server.world.get::<Swung>(mast).unwrap().velocity.direction_or(Vec3::X);
    let wall = spot.at + (way * 3.0).wide();
    server.wall(wall.to_array().map(|x| x as f32), [2.0; 3], Quat::NONE);
    let held = |world: &World| {
        [
            world.get::<Driven>(ship).unwrap().held,
            world.get::<Swung>(wheel).unwrap().held == 1,
            world.get::<Swung>(mast).unwrap().held == 1,
        ]
    };
    let hit = (0..60).any(|_| {
        server.tick();
        held(&server.world) == [true; 3]
    });
    assert!(hit, "{:?}", held(&server.world));
}

#[test]
fn a_weak_motor_gets_a_heavy_wheel_going() {
    let mut scene = Scene::new(G);
    let heavy = Mass { kilograms: 20_000.0, friction: 0.0, drag: 0.0, ..Mass::default() };
    let wheel = scene.thing([0.0; 3], Quat::NONE, [1.0, 10.0, 10.0], form::BOX, heavy);
    let hinge = Joint { a: wheel, kind: joint::HINGE, speed: 0.36, power: 20_000.0, ..Joint::default() };
    let hinge = scene.world.spawn(hinge);
    // Its inertia is 20,000 kg * (100 + 100) / 12, so it gains 0.06 rad/s in a second.
    scene.ticks(180);
    let early = scene.moving(wheel).spin.x;
    assert!((early - 0.18).abs() < 0.01, "after 3 s it turns at {early}");
    scene.ticks(420);
    let late = scene.moving(wheel).spin.x;
    assert!((late - 0.36).abs() < 0.002, "in the end it turns at {late}");
    // And without work to do it may stop and sleep.
    scene.world.get_mut::<Joint>(hinge).unwrap().speed = 0.0;
    scene.ticks(900);
    assert!(scene.moving(wheel).is_asleep(), "{:?}", scene.moving(wheel));
}
