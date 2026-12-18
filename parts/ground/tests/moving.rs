//! Land that flies: asteroids that are pushed, dug and hit like anything else with a mass.

use das_entity::{Entity, World};
use das_forces::{Bump, Mass, Moving, step};
use das_ground::{Lands, Recipe, Shell, dig, prepare, register};
use das_math::{DVec3, Vec3};
use das_physics::{Collider, Form, Space, What, form, layer};
use das_place::{Place, Spot, move_places};
use std::sync::Arc;

const TICK: f32 = 1.0 / 60.0;
const ROCK: &str =
    "radius 60\nseed 3\nhills scale 24 height 5\ncraters scale 22 height 3 share 0.5\nmatter 1";
/// About as heavy as a ball of rock of that size.
const HEAVY: f32 = 2.2e9;

struct Sky {
    world: World,
    space: Entity,
}

impl Sky {
    fn new() -> Self {
        let mut world = World::new();
        world.register::<Spot>();
        world.register::<Place>();
        das_physics::register(&mut world);
        das_forces::register(&mut world);
        register(&mut world);
        world.tick = 1;
        let space = world.spawn((Spot::default(), Place::default()));
        Self { world, space }
    }

    fn spot(&self, at: [f64; 3]) -> Spot {
        Spot { at: DVec3::new(at[0], at[1], at[2]), place: self.space, ..Spot::default() }
    }

    fn rock(&mut self, at: [f64; 3], velocity: Vec3, spin: Vec3) -> Entity {
        let recipe = Recipe::read(ROCK).unwrap();
        let turns = HEAVY * 0.4 * 60.0 * 60.0;
        let mass =
            Mass { kilograms: HEAVY, inertia: Vec3::new(turns, turns, turns), drag: 0.0, ..Mass::default() };
        let place = Place { velocity, spin, ..Place::default() };
        let rock = self.world.spawn((self.spot(at), place, mass));
        recipe.put(&mut self.world, rock);
        prepare(&mut self.world);
        rock
    }

    fn ball(&mut self, at: [f64; 3], velocity: Vec3, size: f32, kilograms: f32) -> Entity {
        let collider =
            Collider { size: Vec3::new(size, size, size), form: form::BALL, ..Collider::default() };
        let mass = Mass { kilograms, drag: 0.0, ..Mass::default() };
        let moving = Moving { velocity, ..Moving::default() };
        self.world.spawn((self.spot(at), collider, mass, moving))
    }

    fn ticks(&mut self, count: u32) -> Vec<Bump> {
        let mut bumps = Vec::new();
        for _ in 0..count {
            self.world.tick += 1;
            prepare(&mut self.world);
            self.world.refresh_all();
            step(&mut self.world, TICK);
            bumps.extend(self.world.hear::<Bump>());
            move_places(&mut self.world, TICK);
            self.world.forget_mail();
        }
        bumps
    }

    fn at(&self, who: Entity) -> DVec3 {
        self.world.get::<Spot>(who).unwrap().at
    }

    fn speed(&self, who: Entity) -> Vec3 {
        self.world.get::<Place>(who).unwrap().velocity
    }

    fn shell(&self, rock: Entity) -> Arc<Shell> {
        self.world.derived_before::<Lands>().unwrap().of(rock).unwrap().clone()
    }
}

/// How far above the first surface somebody stands who is dropped on it.
fn stands(sky: &mut Sky, rock: Entity) -> f32 {
    let on = sky.shell(rock).first_surface(DVec3::new(0.0, 60.0, 0.0));
    let spot = Spot { at: on + DVec3::new(0.0, 6.0, 0.0), place: rock, ..Spot::default() };
    let space = sky.world.derived::<Space>();
    let way = Vec3::new(0.0, -20.0, 0.0);
    let hit = space.sweep(&sky.world, Form::capsule(0.35, 1.8), &spot, way, What::layers(layer::SOLID));
    6.0 - 20.0 * hit.unwrap().part
}

#[test]
fn whoever_stands_on_a_fast_rock_can_dig_it() {
    let mut sky = Sky::new();
    let rock = sky.rock([0.0; 3], Vec3::new(400.0, 0.0, 90.0), Vec3::new(0.0, 0.3, 0.1));
    let before = stands(&mut sky, rock);
    sky.ticks(600);
    assert!(sky.at(rock).length() > 4000.0);
    assert!((stands(&mut sky, rock) - before).abs() < 1e-3);
    let on = sky.shell(rock).first_surface(DVec3::new(0.0, 60.0, 0.0));
    dig(&mut sky.world, rock, on, 3.0).unwrap();
    sky.ticks(2);
    assert!(stands(&mut sky, rock) < before - 2.0);
}

#[test]
fn a_ball_hits_a_rock_that_flies_and_pushes_it() {
    let mut sky = Sky::new();
    let rock = sky.rock([0.0; 3], Vec3::new(30.0, 0.0, 0.0), Vec3::ZERO);
    let ball = sky.ball([100.0, 0.0, 0.0], Vec3::ZERO, 6.0, HEAVY * 0.1);
    let bumps = sky.ticks(180);
    println!("ball {:?} rock {:?} {:?}", sky.world.get::<Moving>(ball), sky.speed(rock), bumps.first());
    assert!(!bumps.is_empty());
    let (a, b) = (sky.speed(rock), sky.world.get::<Moving>(ball).unwrap().velocity);
    let sum = a + b * 0.1;
    assert!((sum.x - 30.0).abs() < 0.3 && sum.y.abs() < 0.3, "momentum {sum:?}");
    assert!(a.x < 29.0 && b.x > a.x - 0.5, "{a:?} {b:?}");
}

#[test]
fn a_rock_does_not_fly_through_a_wall() {
    let mut sky = Sky::new();
    let rock = sky.rock([0.0; 3], Vec3::new(20.0, 0.0, 0.0), Vec3::ZERO);
    let collider = Collider { size: Vec3::new(10.0, 200.0, 200.0), ..Collider::default() };
    sky.world.spawn((sky.spot([100.0, 0.0, 0.0]), collider));
    sky.ticks(400);
    println!("rock at {:?} {:?}", sky.at(rock), sky.speed(rock));
    assert!(sky.at(rock).x < 41.0, "{:?}", sky.at(rock));
}

#[test]
fn two_rocks_push_each_other_away() {
    let mut sky = Sky::new();
    let a = sky.rock([0.0; 3], Vec3::new(15.0, 0.0, 0.0), Vec3::ZERO);
    let b = sky.rock([140.0, 8.0, 0.0], Vec3::ZERO, Vec3::ZERO);
    let mut nearest = f64::MAX;
    for _ in 0..80 {
        sky.ticks(10);
        nearest = nearest.min(sky.at(a).distance(sky.at(b)));
    }
    println!("nearest {nearest} {:?} {:?}", sky.speed(a), sky.speed(b));
    assert!(nearest > 112.0, "{nearest}");
    let sum = sky.speed(a) + sky.speed(b);
    assert!((sum - Vec3::new(15.0, 0.0, 0.0)).length() < 0.2, "{sum:?}");
}

/// Two mountains that touch are the most that one pair can cost.
#[test]
#[ignore = "budget: run in release by cargo xtask check"]
fn budget_two_rocks_that_touch() {
    let mut sky = Sky::new();
    let a = sky.rock([0.0; 3], Vec3::new(4.0, 0.0, 0.0), Vec3::ZERO);
    let _ = sky.rock([128.0, 8.0, 0.0], Vec3::ZERO, Vec3::ZERO);
    let mut all = Vec::new();
    for _ in 0..600 {
        let start = std::time::Instant::now();
        sky.ticks(1);
        all.push(start.elapsed().as_secs_f64() * 1e3);
    }
    let first = all[0];
    all.sort_by(f64::total_cmp);
    println!(
        "two rocks that touch: {:.2} ms in a typical tick, {first:.1} when they first come close",
        all[300]
    );
    assert!(sky.speed(a).x < 3.9, "they never touched");
    assert!(all[300] < 0.8 && first < 25.0, "{} {first}", all[300]);
}
