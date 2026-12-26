//! What is true in Rooms.

use das_behaviours::{Around, Behaves, Book, Takes, Word, Words};
use das_doors::Door;
use das_entity::{Entity, World, component};
use das_game::{Lamp, Shape, Surroundings, material};
use das_incidents::{Book as Mishaps, Incident, News, advance};
use das_math::{DVec3, Quat, Random, Vec3};
use das_movement::{Legs, Walker, walk_all};
use das_physics::{Collider, form, layer};
use das_place::{Inside, Place, Spot, move_places, offset};
use das_placing::PlacingRules;
use das_server::{Account, Rules};
use rooms_shared::{Guest, Rock, Rooms};
use std::sync::LazyLock;

component! {
    /// Goes up and down between two heights, in metres over the ground of the place it is in.
    pub struct Lift {
        low: f32 = 0.0,
        high: f32 = 4.0,
        speed: f32 = 0.8,
    }

    /// Where new players appear.
    pub struct Start {}
}

/// How bright the lamp in the turning room is.
const LAMP: f32 = 9.0;
/// Everything is this far from the middle of the world: 100,000 km. It must make no difference.
pub const FAR: f64 = 1e8;
/// Radians a second: 30 degrees.
pub const TURNING: f32 = std::f32::consts::FRAC_PI_6;

/// What `yard.behaviours` can say besides the words of the engine.
const WORDS: Words = Words {
    groups: &["player", "anyone"],
    does: &[Word { name: "glow", takes: &[Takes::Number], says: "shines so brightly" }],
    ..Words::NONE
};

/// What the guests and the springboard do.
pub static BOOK: LazyLock<Book> = LazyLock::new(|| {
    Book::read(include_str!("../yard.behaviours"), &WORDS)
        .unwrap_or_else(|problem| panic!("yard.behaviours: {problem}"))
});

/// What goes wrong now and then.
pub static MISHAPS: LazyLock<Mishaps> = LazyLock::new(|| {
    Mishaps::read(include_str!("../rooms.incidents"))
        .unwrap_or_else(|problem| panic!("rooms.incidents: {problem}"))
});

pub struct RoomsRules;

fn solid(world: &mut World, place: Entity, at: [f32; 3], size: [f32; 3], look: Shape) -> Entity {
    let size = Vec3::from_array(size);
    let at = Vec3::from_array(at).wide();
    let collider = Collider { size, ..Collider::default() };
    world.spawn((Spot { at, place, ..Spot::default() }, collider, Shape { size, ..look }))
}

fn paint(red: f32, green: f32, blue: f32) -> Shape {
    Shape { color: Vec3::new(red, green, blue), ..Shape::default() }
}

/// A person or a bot.
pub fn someone(world: &mut World, place: Entity, at: DVec3, color: Vec3) -> Entity {
    let legs = Legs::default();
    let size = Vec3::new(legs.radius * 2.0, legs.height, legs.radius * 2.0);
    let middle = Vec3::new(0.0, legs.height / 2.0, 0.0);
    let body = Collider { size, middle, form: form::CAPSULE, layers: layer::BODY };
    world.spawn((Spot { at, place, ..Spot::default() }, Walker::default(), legs, body, Guest { color }))
}

/// Of a coat.
fn color(random: &mut Random) -> Vec3 {
    let third = [random.between(0.4, 0.8), random.between(0.25, 0.5), random.between(0.15, 0.3)];
    let turn = random.below(6) as usize;
    let pick = |i: usize| if turn < 3 { third[(i + turn) % 3] } else { third[(8 - i - turn) % 3] };
    Vec3::new(pick(0), pick(1), pick(2))
}

impl Rules for RoomsRules {
    type Game = Rooms;
    const PAUSE_WHEN_EMPTY: bool = true;

    fn start(world: &mut World) {
        let earth = Place { gravity: Vec3::new(0.0, -9.81, 0.0), ..Place::default() };
        let light = Surroundings {
            sun: Vec3::new(-0.7, 0.35, -0.5),
            sun_strength: 4.0,
            air: 1.0,
            clouds: 0.3,
            ..Surroundings::default()
        };
        let yard =
            world.spawn((Spot { at: DVec3::new(FAR, 0.0, 0.0), ..Spot::default() }, earth, light, Start {}));
        let paving = Shape { roughness: 0.7, material: material::PAVING, ..paint(0.52, 0.51, 0.49) };
        solid(world, yard, [0.0, -0.5, 0.0], [60.0, 1.0, 60.0], paving);
        for side in [-1.0, 1.0] {
            let edge = Shape { roughness: 0.8, material: material::BRICK, ..paint(0.62, 0.33, 0.24) };
            solid(world, yard, [side * 30.0, 0.6, 0.0], [0.4, 1.2, 60.4], edge);
            solid(world, yard, [0.0, 0.6, side * 30.0], [60.4, 1.2, 0.4], edge);
        }
        for i in 0..6 {
            let i = i as f32;
            let wood = Shape { rounding: 0.05, material: material::WOOD, ..paint(0.62, 0.47, 0.30) };
            solid(world, yard, [-12.0 + i * 1.3, 0.15 + i * 0.15, 12.0], [1.3, 0.3 + i * 0.3, 3.0], wood);
        }
        boxes(world, yard);
        let mut random = Random::new(4);

        // One scanned rock, large enough to climb.
        let turn = Quat::around(Vec3::Y, 0.6);
        world.spawn((Spot { at: DVec3::new(-15.0, -0.1, 2.0), place: yard, turn }, Rock { size: 2.2 }));

        // The room that turns. Its floor is a low step up from the yard.
        let room = world.spawn((
            Spot { at: DVec3::new(0.0, 0.0, -14.0), place: yard, turn: Quat::NONE },
            Place { spin: Vec3::new(0.0, TURNING, 0.0), ..earth },
            Inside { low: Vec3::new(-5.0, -0.2, -5.0), high: Vec3::new(5.0, 4.6, 5.0), ..Inside::default() },
        ));
        let boards = Shape { roughness: 0.5, material: material::WOOD, ..paint(0.55, 0.42, 0.28) };
        solid(world, room, [0.0, 0.1, 0.0], [10.0, 0.2, 10.0], boards);
        solid(
            world,
            room,
            [0.0, 4.4, 0.0],
            [10.0, 0.3, 10.0],
            Shape { roughness: 0.8, material: material::CONCRETE, ..paint(0.80, 0.80, 0.82) },
        );
        for (x, z) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
            // Two walls to each corner, which leaves a wide door in the middle of every side.
            let wall = Shape { roughness: 0.8, material: material::CONCRETE, ..paint(0.18, 0.42, 0.45) };
            solid(world, room, [x * 3.6, 2.2, z * 4.9], [2.8, 4.1, 0.2], wall);
            solid(world, room, [x * 4.9, 2.2, z * 3.6], [0.2, 4.1, 2.8], wall);
        }
        solid(
            world,
            room,
            [0.0, 0.6, 0.0],
            [1.2, 0.8, 1.2],
            Shape { rounding: 0.1, material: material::WOOD, ..paint(0.62, 0.47, 0.30) },
        );
        // Doors on two sides. The other two are always open.
        for (z, turn) in [(-4.9, 0.0), (4.9, std::f32::consts::PI)] {
            let spot = Spot { at: DVec3::new(0.0, 0.2, z), place: room, turn: Quat::around(Vec3::Y, turn) };
            let door = das_doors::spawn(world, spot, Vec3::new(4.4, 4.0, 0.12));
            let steel =
                Shape { roughness: 0.4, metal: 0.6, material: material::PLATES, ..paint(0.62, 0.40, 0.16) };
            for leaf in das_doors::leaves(world, door) {
                let Some(solid) = world.get::<Collider>(leaf).copied() else { continue };
                world.insert(leaf, Shape { size: solid.size, middle: solid.middle, ..steel });
            }
        }
        let lamp = Lamp { color: Vec3::new(1.0, 0.75, 0.45), strength: LAMP, reach: 9.0, ..Lamp::default() };
        let bulb = Shape { size: Vec3::new(0.4, 0.4, 0.4), rounding: 0.2, glow: 6.0, ..paint(1.0, 0.8, 0.5) };
        world.spawn((Spot { at: DVec3::new(0.0, 3.6, 0.0), place: room, turn: Quat::NONE }, lamp, bulb));

        for i in 0..12_u32 {
            let at = DVec3::new(f64::from(i % 4) * 3.0 - 5.0, 0.0, f64::from(i / 4) * 3.0 - 2.0);
            let color = color(&mut random);
            let bot = someone(world, yard, at, color);
            world.insert(bot, Behaves::new("guest", i.into()));
        }
        let board = Shape { rounding: 0.05, roughness: 0.4, glow: 0.4, ..paint(1.0, 0.55, 0.15) };
        let board = solid(world, yard, [17.0, 0.05, -5.0], [1.5, 0.1, 1.5], board);
        world.insert(board, Behaves::new("springboard", 0));
        lift(world, yard, earth);
    }

    fn join(world: &mut World, _: Account) -> Entity {
        let yard = world.only::<Start>().unwrap_or(Entity::NONE);
        let mut random = Random::for_each_of(9, u64::from(world.tick), world.count() as u64);
        let at = DVec3::new(f64::from(random.between(-3.0, 3.0)), 0.0, f64::from(random.between(5.0, 9.0)));
        let color = color(&mut random);
        someone(world, yard, at, color)
    }

    fn tick(world: &mut World, seconds: f32) {
        behave(world, seconds);
        steer_lifts(world);
        let guests: Vec<Entity> = world.view::<&Guest>().map(|(who, _)| who).collect();
        das_doors::advance(world, &guests, seconds);
        go_wrong(world);
        // Last, so that everyone who acted in this tick did so where they saw the lift.
        move_places(world, seconds);
    }
}

/// Steel boxes to climb on, as many on both sides, and none where the room turns.
fn boxes(world: &mut World, yard: Entity) {
    const RULES: &str = "
        put box
          at yard
          not middle
          count 12 to 14
          even east west 0
          apart 3.4
    ";
    let rules = PlacingRules::read(RULES).expect("rules that are right");
    let mut random = Random::new(4);
    let spots = (0..160).map(|_| {
        let (x, z) = (random.between(-26.0, 26.0), random.between(14.0, 27.0));
        let mut spot = das_placing::Spot::new(
            Vec3::new(x, 0.0, if x > 0.0 { z } else { -z }),
            &["yard", if x > 0.0 { "east" } else { "west" }],
        );
        if x.abs() < 10.0 {
            spot.tags.push("middle".to_owned());
        }
        spot
    });
    let spots: Vec<_> = spots.collect();
    let placed = rules.solve(4, &spots, &|_| true).expect("rules that can be kept");
    for spot in placed.of("box") {
        let size = random.between(0.8, 2.2);
        let steel =
            Shape { rounding: 0.04, roughness: 0.5, material: material::PLATES, ..paint(0.3, 0.42, 0.5) };
        solid(world, yard, [spot.at.x, size / 2.0, spot.at.z], [size; 3], steel);
    }
}

/// A lift is a place of its own. Whoever steps into its `Inside` comes along with it, without any rule for that.
fn lift(world: &mut World, yard: Entity, earth: Place) {
    let lift = world.spawn((
        Spot { at: DVec3::new(9.0, 0.0, 6.0), place: yard, ..Spot::default() },
        earth,
        Inside { low: Vec3::new(-1.5, 0.0, -1.5), high: Vec3::new(1.5, 3.0, 1.5), ..Inside::default() },
        Lift::default(),
    ));
    let steel = Shape { roughness: 0.4, material: material::GRATE, ..paint(0.3, 0.42, 0.5) };
    solid(world, lift, [0.0, 0.1, 0.0], [3.0, 0.2, 3.0], steel);
}

/// Turns lifts around at both ends, and when somebody is under them.
fn steer_lifts(world: &mut World) {
    let people: Vec<Spot> = world.view::<(&Spot, &Walker)>().map(|(_, (spot, _))| *spot).collect();
    for (lift, spot, rules) in
        world.view::<(&Spot, &Lift)>().map(|(lift, (spot, rules))| (lift, *spot, *rules)).collect::<Vec<_>>()
    {
        let under = |body: &&Spot| {
            let way = offset(world, &Spot { place: lift, ..Spot::default() }, body);
            body.place != lift && way.x.abs() < 1.9 && way.z.abs() < 1.9 && (-2.2..-0.3).contains(&way.y)
        };
        let blocked = people.iter().find(under).is_some();
        let Some(mut place) = world.get_mut::<Place>(lift) else { continue };
        let height = spot.at.y as f32;
        if height >= rules.high && place.velocity.y >= 0.0 {
            place.velocity = Vec3::Y * -rules.speed;
        } else if height <= rules.low || blocked {
            place.velocity = Vec3::Y * rules.speed;
        }
    }
}

/// The lamp in the turning room goes out for a while, or one of its doors is stuck.
fn go_wrong(world: &mut World) {
    let spots = |world: &World, name: &str| -> Vec<(u32, Spot)> {
        match name {
            "dark" => {
                let inside =
                    world.view::<(&Lamp, &Spot)>().filter(|(_, (_, spot))| world.has::<Inside>(spot.place));
                inside.map(|(_, (_, spot))| (1, *spot)).collect()
            }
            _ => world.view::<(&Door, &Spot)>().map(|(_, (_, spot))| (1, *spot)).collect(),
        }
    };
    for news in advance(world, &MISHAPS, &spots) {
        let (incident, spot, on) = match news {
            News::Warns(_) => continue,
            News::Starts(who) => {
                (world.get_or_default::<Incident>(who), world.get_or_default::<Spot>(who), true)
            }
            News::Ends { incident, spot, .. } => (incident, spot, false),
        };
        let here = |other: &Spot| other.place == spot.place && other.at.distance(spot.at) < 0.1;
        if MISHAPS.kind(&incident).is_some_and(|kind| kind.name == "dark") {
            let (strength, glow) = if on { (0.0, 0.0) } else { (LAMP, 6.0) };
            world.each::<(&mut Lamp, &mut Shape, &Spot)>(|_, (mut lamp, mut bulb, there)| {
                if here(there) {
                    (lamp.strength, bulb.glow) = (strength, glow);
                }
            });
        } else {
            world.each::<(&mut Door, &Spot)>(|_, (mut door, there)| {
                if here(there) {
                    door.locked = on;
                }
            });
        }
    }
}

/// Guests and things do what `yard.behaviours` says.
fn behave(world: &mut World, seconds: f32) {
    let all: Vec<Entity> = world.view::<&Guest>().map(|(who, _)| who).collect();
    let players: Vec<Entity> = all.iter().copied().filter(|who| !world.has::<Behaves>(*who)).collect();
    let around =
        Around { groups: &[("player", &players), ("anyone", &all)], watch: &players, ..Around::NOBODY };
    let done = das_behaviours::live(world, &BOOK, &around, seconds);
    for order in done.orders {
        if let ("glow", Some(mut shape)) = (order.word, world.get_mut::<Shape>(order.who)) {
            shape.glow = order.numbers[0];
        }
    }
    walk_all(world, &done.wishes, seconds);
}
