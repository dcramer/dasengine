//! Builds the hall. After that nothing happens but visitors walking about.

use das_entity::{Entity, World};
use das_game::{Lamp, Shape, Surroundings, material};
use das_ground::{Lands, Recipe};
use das_math::{DVec3, Quat, Random, Vec3};
use das_movement::{Legs, Walker};
use das_net::Everywhere;
use das_physics::{Collider, form, layer};
use das_place::{Inside, Place, Spot};
use das_server::{Account, Rules};
use gallery_shared::{Exhibit, Gallery, Guest, LAND, Vent, exhibit};

/// Half of the hall's width and length, and its height.
pub const WIDE: f32 = 8.0;
pub const LONG: f32 = 40.0;
pub const HIGH: f32 = 7.0;
/// Metres from one column to the next.
const STEP: f32 = 4.0;
/// How far the floor lies above the lawn.
const BASE: f64 = 0.9;
/// How far up its sky belongs to the land outside, in metres.
const SKY: f32 = 1200.0;

das_entity::component! {
    pub struct Hall {}
}

pub struct GalleryRules;

struct Builder<'a> {
    world: &'a mut World,
    hall: Entity,
}

impl Builder<'_> {
    fn spot(&self, at: Vec3) -> Spot {
        Spot { at: at.wide(), place: self.hall, ..Spot::default() }
    }

    fn solid(&mut self, at: Vec3, size: Vec3, look: Shape) {
        let spot = self.spot(at);
        self.world.spawn((spot, Collider { size, ..Collider::default() }, Shape { size, ..look }));
    }

    fn lamp(&mut self, at: Vec3, down: bool, lamp: Lamp) {
        let turn = if down { Quat::around(Vec3::X, -std::f32::consts::FRAC_PI_2) } else { Quat::NONE };
        let spot = Spot { turn, ..self.spot(at) };
        self.world.spawn((spot, lamp));
    }
}

impl Rules for GalleryRules {
    type Game = Gallery;

    fn start(world: &mut World) {
        world.register::<Hall>();
        let recipe = Recipe::read(LAND).unwrap_or_else(|problem| panic!("ground/garden.ground: {problem}"));
        let radius = recipe.land.radius;
        let sky = Surroundings {
            sun: Vec3::new(0.75, 0.42, 0.25),
            sun_color: Vec3::new(1.0, 0.86, 0.66),
            sun_strength: 5.0,
            sky_strength: 0.06,
            above: Vec3::new(0.10, 0.13, 0.22),
            horizon: Vec3::new(0.12, 0.13, 0.20),
            ground: Vec3::new(0.10, 0.13, 0.09),
            haze: 0.0,
            wind: Vec3::new(1.6, 0.0, 1.1),
            ..Surroundings::default()
        };
        let reach = Vec3::new(1.0, 1.0, 1.0) * (radius + SKY);
        let garden = world.spawn((
            Spot::default(),
            Place { pull: 9.81, radius, ..Place::default() },
            Inside { low: -reach, high: reach, loose: true, ..Inside::default() },
            sky,
            Everywhere {},
        ));
        recipe.put(world, garden);
        das_ground::prepare(world);
        let top = DVec3::new(0.0, f64::from(radius), 0.0);
        let lawn = world.derived::<Lands>().of(garden).map_or(top, |land| land.first_surface(top));
        // The hall is level all along, and so is its own "down".
        let place = Place { gravity: Vec3::new(0.0, -9.81, 0.0), ..Place::default() };
        let spot = Spot { place: garden, at: lawn + DVec3::Y * BASE, ..Spot::default() };
        let hall = world.spawn((spot, place, Hall {}, Everywhere {}));
        let mut build = Builder { world, hall };
        floor(&mut build);
        walls(&mut build);
        exhibits(&mut build);
        mirrors(&mut build);
        niche(&mut build);
    }

    fn join(world: &mut World, _: Account) -> Entity {
        let Some(hall) = world.only::<Hall>() else { return Entity::NONE };
        let mut random = Random::for_each_of(1, u64::from(world.tick), world.count() as u64);
        let at = DVec3::new(f64::from(random.between(-0.8, 0.8)), 0.0, f64::from(LONG) - 3.0);
        let legs = Legs::default();
        let size = Vec3::new(legs.radius * 2.0, legs.height, legs.radius * 2.0);
        let middle = Vec3::new(0.0, legs.height / 2.0, 0.0);
        let body = Collider { size, middle, form: form::CAPSULE, layers: layer::BODY };
        let color = Vec3::new(random.between(0.6, 1.0), random.between(0.6, 1.0), random.between(0.6, 1.0));
        let spot = Spot { at, place: hall, ..Spot::default() };
        world.spawn((spot, Walker::default(), legs, body, Guest { color }))
    }

    fn tick(_: &mut World, _: f32) {}
}

/// Polished stone in two colours, and a dark band along the sides.
fn floor(build: &mut Builder) {
    let under = Shape { color: Vec3::new(0.2, 0.2, 0.2), ..Shape::default() };
    build.solid(Vec3::new(0.0, -0.55, 0.0), Vec3::new(WIDE * 2.0 + 14.0, 1.0, LONG * 2.0 + 2.0), under);
    let size = Vec3::new(1.98, 0.06, 1.98);
    for x in 0..(WIDE as i32) {
        for z in 0..(LONG as i32) {
            let at = Vec3::new(x as f32 * 2.0 - WIDE + 1.0, -0.03, z as f32 * 2.0 - LONG + 1.0);
            let edge = x == 0 || x == WIDE as i32 - 1;
            let (color, roughness) = match (edge, (x + z) % 2) {
                (true, _) => (Vec3::new(0.10, 0.11, 0.12), 0.07),
                (_, 0) => (Vec3::new(0.62, 0.58, 0.52), 0.10),
                _ => (Vec3::new(0.30, 0.27, 0.25), 0.08),
            };
            let look = Shape { size, color, roughness, rounding: 0.004, ..Shape::default() };
            let spot = build.spot(at);
            build.world.spawn((spot, look));
        }
    }
    let size = Vec3::new(WIDE * 2.0, 0.06, LONG * 2.0);
    let spot = build.spot(Vec3::new(0.0, -0.03, 0.0));
    build.world.spawn((spot, Collider { size, ..Collider::default() }));
    // The terrace outside of the windows.
    let paving = Shape {
        color: Vec3::new(0.52, 0.49, 0.44),
        material: material::PAVING,
        roughness: 0.8,
        ..Shape::default()
    };
    build.solid(Vec3::new(WIDE + 4.5, -0.04, 0.0), Vec3::new(8.0, 0.08, LONG * 2.0), paving);
    // What all of it stands on, down into the lawn, and a railing around the terrace.
    let stone = Shape {
        color: Vec3::new(0.60, 0.55, 0.48),
        material: material::CONCRETE,
        roughness: 0.75,
        rounding: 0.03,
        ..Shape::default()
    };
    let edge = WIDE + 8.5;
    build.solid(Vec3::new(0.0, -1.09, 0.0), Vec3::new(edge * 2.0 + 0.8, 2.0, LONG * 2.0 + 2.0), stone);
    build.solid(Vec3::new(edge + 0.1, 0.92, 0.0), Vec3::new(0.34, 0.12, LONG * 2.0), stone);
    build.solid(Vec3::new(edge + 0.1, 0.05, 0.0), Vec3::new(0.40, 0.18, LONG * 2.0), stone);
    for i in 0..=(LONG as i32) {
        let at = Vec3::new(edge + 0.1, 0.5, i as f32 * 2.0 - LONG);
        build.solid(at, Vec3::new(0.20, 0.74, 0.20), stone);
    }
}

fn walls(build: &mut Builder) {
    let plaster = Shape { color: Vec3::new(0.78, 0.74, 0.68), roughness: 0.85, ..Shape::default() };
    let stone = Shape {
        color: Vec3::new(0.60, 0.55, 0.48),
        material: material::CONCRETE,
        roughness: 0.7,
        rounding: 0.03,
        ..Shape::default()
    };
    let brass = Shape {
        color: Vec3::new(0.86, 0.66, 0.36),
        metal: 1.0,
        roughness: 0.22,
        rounding: 0.02,
        ..Shape::default()
    };
    let glass = Shape {
        color: Vec3::new(0.80, 0.90, 0.88),
        roughness: 0.03,
        clear: 0.94,
        rounding: 0.0,
        ..Shape::default()
    };
    let whole = LONG * 2.0;
    // The niche opens in the closed side, so that wall has three parts.
    let (from, to) = (-6.0, 2.0);
    for (a, b) in [(-LONG, from), (to, LONG)] {
        build.solid(Vec3::new(-WIDE - 0.25, HIGH / 2.0, (a + b) / 2.0), Vec3::new(0.5, HIGH, b - a), plaster);
    }
    build.solid(
        Vec3::new(-WIDE - 0.25, (HIGH + 3.4) / 2.0, (from + to) / 2.0),
        Vec3::new(0.5, HIGH - 3.4, to - from),
        plaster,
    );
    for z in [-1.0, 1.0] {
        build.solid(
            Vec3::new(0.0, HIGH / 2.0, z * (LONG + 0.25)),
            Vec3::new(WIDE * 2.0 + 1.0, HIGH, 0.5),
            plaster,
        );
    }
    build.solid(Vec3::new(0.0, HIGH + 0.25, 0.0), Vec3::new(WIDE * 2.0 + 1.0, 0.5, whole), plaster);
    // Low wall, columns, glass and a lintel on the sunny side.
    build.solid(Vec3::new(WIDE + 0.25, 0.2, 0.0), Vec3::new(0.5, 0.4, whole), stone);
    build.solid(Vec3::new(WIDE + 0.25, HIGH - 0.5, 0.0), Vec3::new(0.5, 1.0, whole), plaster);
    let columns = (whole / STEP) as i32;
    for i in 0..=columns {
        let z = i as f32 * STEP - LONG;
        build.solid(Vec3::new(WIDE + 0.05, HIGH / 2.0, z), Vec3::new(0.7, HIGH, 0.7), stone);
        build.solid(Vec3::new(-WIDE + 0.12, HIGH - 0.3, z), Vec3::new(0.28, 0.6, 0.7), stone);
        for y in [0.14, HIGH - 0.72] {
            build.solid(Vec3::new(WIDE + 0.05, y, z), Vec3::new(0.80, 0.10, 0.80), brass);
        }
        if i < columns {
            let at = Vec3::new(WIDE + 0.25, (HIGH - 0.6) / 2.0, z + STEP / 2.0);
            build.solid(at, Vec3::new(0.03, HIGH - 1.4, STEP - 0.7), glass);
            // A beam across the ceiling, with a line of light in it.
            build.solid(Vec3::new(0.0, HIGH - 0.15, z + STEP / 2.0), Vec3::new(WIDE * 2.0, 0.3, 0.4), stone);
            let light = Shape {
                size: Vec3::new(4.0, 0.03, 0.12),
                color: Vec3::new(1.0, 0.9, 0.76),
                glow: 6.0,
                rounding: 0.0,
                ..Shape::default()
            };
            let spot = build.spot(Vec3::new(-2.0, HIGH - 0.32, z + STEP / 2.0));
            build.world.spawn((spot, light));
        }
    }
}

fn exhibits(build: &mut Builder) {
    let dark =
        Shape { color: Vec3::new(0.09, 0.09, 0.10), roughness: 0.12, rounding: 0.012, ..Shape::default() };
    let brass = Shape {
        color: Vec3::new(0.86, 0.66, 0.36),
        metal: 1.0,
        roughness: 0.2,
        rounding: 0.01,
        ..Shape::default()
    };
    // Kind, where along the hall, on which side, and how high and wide its plinth is.
    let places: [(usize, f32, f32, f32, f32); exhibit::NAMES.len()] = [
        (0, 31.0, -4.2, 0.35, 1.9),
        (4, 31.0, 4.2, 0.35, 1.9),
        (5, 24.5, -4.2, 1.1, 1.9),
        (13, 24.5, 4.2, 1.1, 1.9),
        (8, 18.0, -4.2, 0.2, 3.6),
        (14, 18.0, 4.2, 0.06, 2.2),
        (10, 11.5, -4.2, 0.3, 2.2),
        (9, 11.5, 4.2, 0.5, 1.9),
        (6, 5.0, -4.2, 1.15, 1.2),
        (7, 5.0, 4.2, 0.25, 2.6),
        (2, -2.0, 4.2, 0.4, 1.9),
        (15, -9.0, -4.2, 0.4, 2.6),
        (16, -9.0, 4.2, 0.95, 1.9),
        (1, -15.5, -4.2, 0.6, 1.9),
        (12, -15.5, 4.2, 0.5, 1.9),
        (3, -22.0, -4.2, 0.3, 3.0),
        (11, -22.0, 4.2, 0.2, 3.6),
    ];
    for (kind, z, x, high, wide) in places {
        build.solid(Vec3::new(x, high / 2.0, z), Vec3::new(wide, high, wide), dark);
        build.solid(Vec3::new(x, 0.03, z), Vec3::new(wide + 0.10, 0.06, wide + 0.10), brass);
        let lift = if matches!(kind, 5 | 13) { 0.45 } else { 0.0 };
        let spot = build.spot(Vec3::new(x, high + lift, z));
        build.world.spawn((spot, Exhibit { kind: kind as u32, size: exhibit::NAMES[kind].1 }));
        let color = if x < 0.0 { Vec3::new(1.0, 0.86, 0.68) } else { Vec3::new(0.78, 0.88, 1.0) };
        build.lamp(
            Vec3::new(x * 0.72, HIGH - 0.5, z),
            true,
            Lamp { color, strength: 60.0, reach: 11.0, cone: 24.0, ..Lamp::default() },
        );
    }
}

/// A row of balls from smooth to rough, of metal and of lacquer, and a mirror that fills the end of the hall.
fn mirrors(build: &mut Builder) {
    let frame = Shape {
        color: Vec3::new(0.86, 0.66, 0.36),
        metal: 1.0,
        roughness: 0.25,
        rounding: 0.03,
        ..Shape::default()
    };
    let mirror = Shape {
        color: Vec3::new(0.95, 0.95, 0.95),
        metal: 1.0,
        roughness: 0.03,
        rounding: 0.0,
        ..Shape::default()
    };
    build.solid(Vec3::new(0.0, 2.6, -LONG + 0.05), Vec3::new(9.0, 4.8, 0.10), mirror);
    for (at, size) in [
        (Vec3::new(0.0, 5.08, -LONG + 0.08), Vec3::new(9.4, 0.2, 0.2)),
        (Vec3::new(0.0, 0.12, -LONG + 0.08), Vec3::new(9.4, 0.2, 0.2)),
        (Vec3::new(-4.6, 2.6, -LONG + 0.08), Vec3::new(0.2, 5.1, 0.2)),
        (Vec3::new(4.6, 2.6, -LONG + 0.08), Vec3::new(0.2, 5.1, 0.2)),
    ] {
        build.solid(at, size, frame);
    }
    let colors =
        [(0.95, 0.94, 0.92), (0.94, 0.72, 0.42), (0.92, 0.58, 0.46), (0.75, 0.10, 0.08), (0.06, 0.22, 0.42)];
    for (i, (r, g, b)) in colors.into_iter().enumerate() {
        let metal = if i < 3 { 1.0 } else { 0.0 };
        let look = Shape {
            color: Vec3::new(r, g, b),
            metal,
            roughness: [0.03, 0.12, 0.28, 0.05, 0.3][i],
            rounding: 0.5,
            ..Shape::default()
        };
        build.solid(Vec3::new(i as f32 * 1.7 - 3.4, 0.5, -30.0), Vec3::new(1.0, 1.0, 1.0), look);
    }
}

/// A dark room to the side with coloured lamps and embers.
fn niche(build: &mut Builder) {
    let dark = Shape {
        color: Vec3::new(0.16, 0.15, 0.17),
        material: material::BRICK,
        roughness: 0.7,
        ..Shape::default()
    };
    let wet = Shape { color: Vec3::new(0.05, 0.05, 0.06), roughness: 0.06, ..Shape::default() };
    let (middle, half) = (-WIDE - 4.5, 4.0);
    build.solid(Vec3::new(middle, -0.03, -2.0), Vec3::new(8.0, 0.06, 8.0), wet);
    build.solid(Vec3::new(middle, 3.65, -2.0), Vec3::new(8.5, 0.5, 8.5), dark);
    build.solid(Vec3::new(middle - half - 0.25, 1.7, -2.0), Vec3::new(0.5, 3.4, 8.0), dark);
    for z in [-6.25, 2.25] {
        build.solid(Vec3::new(middle, 1.7, z), Vec3::new(8.5, 3.4, 0.5), dark);
    }
    for (z, color) in [
        (-4.6, Vec3::new(1.0, 0.18, 0.10)),
        (-2.0, Vec3::new(0.15, 0.9, 0.75)),
        (0.6, Vec3::new(0.45, 0.25, 1.0)),
    ] {
        let tube =
            Shape { size: Vec3::new(0.06, 2.2, 0.06), rounding: 0.03, color, glow: 7.0, ..Shape::default() };
        let spot = build.spot(Vec3::new(middle - half + 0.15, 1.6, z));
        build.world.spawn((spot, tube));
        build.lamp(
            Vec3::new(middle - half + 0.45, 1.6, z),
            false,
            Lamp { color, strength: 5.0, reach: 7.0, ..Lamp::default() },
        );
    }
    let bowl = Shape {
        color: Vec3::new(0.12, 0.11, 0.10),
        metal: 1.0,
        roughness: 0.4,
        rounding: 0.2,
        ..Shape::default()
    };
    build.solid(Vec3::new(middle, 0.3, -2.0), Vec3::new(1.2, 0.6, 1.2), bowl);
    let spot = build.spot(Vec3::new(middle, 0.62, -2.0));
    build.world.spawn((
        spot,
        Vent { kind: 0 },
        Lamp { color: Vec3::new(1.0, 0.5, 0.18), strength: 5.0, reach: 6.0, ..Lamp::default() },
    ));
}
