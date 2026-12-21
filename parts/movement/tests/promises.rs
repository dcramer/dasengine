//! Tests behind the promises in trust.toml.

use das_entity::{Entity, World};
use das_math::{DVec3, Quat, Random, Vec3};
use das_movement::{
    Legs, Rider, Saddle, Walker, Wish, eyes, get_off, get_on, mount_of, own_what_is_ridden, register, ride,
    rider_of, saddle_near, shove, walk,
};
use das_physics::{Collider, Form, Space, What, form, layer};
use das_place::{Inside, Place, Spot, move_places};
use std::time::Instant;

const TICK: f32 = 1.0 / 60.0;
const G: f32 = 9.81;

struct Scene {
    world: World,
    room: Entity,
}

impl Scene {
    fn new(place: Place) -> Self {
        let mut world = World::new();
        world.register::<Spot>();
        world.register::<Place>();
        das_physics::register(&mut world);
        register(&mut world);
        world.register::<das_net::OwnedBy>();
        world.tick = 1;
        let room = world.spawn((Spot::default(), place));
        Self { world, room }
    }

    fn flat() -> Self {
        let mut scene = Self::new(Place { gravity: Vec3::new(0.0, -G, 0.0), ..Place::default() });
        scene.block(Vec3::new(0.0, -0.5, 0.0), Vec3::new(200.0, 1.0, 200.0));
        scene
    }

    fn put(&mut self, at: Vec3, turn: Quat, collider: Collider) -> Entity {
        self.world.spawn((Spot { at: at.wide(), turn, place: self.room }, collider))
    }

    fn block(&mut self, at: Vec3, size: Vec3) -> Entity {
        self.put(at, Quat::NONE, Collider { size, ..Collider::default() })
    }

    fn person(&mut self, at: Vec3) -> Entity {
        self.someone(at, Legs::default())
    }

    fn climber(&mut self, at: Vec3) -> Entity {
        self.someone(at, Legs { height: 0.8, radius: 0.4, eyes: 0.5, clings: true, ..Legs::default() })
    }

    fn someone(&mut self, at: Vec3, legs: Legs) -> Entity {
        self.world.spawn((
            Spot { at: at.wide(), place: self.room, ..Spot::default() },
            Walker::default(),
            legs,
        ))
    }

    fn step(&mut self, who: Entity, wish: Wish) {
        self.world.tick += 1;
        // So that no loop below can wait for ever.
        assert!(self.world.tick < 6000, "it never happens: {:?} {:?}", self.at(who), self.walker(who));
        self.world.refresh_all();
        walk(&mut self.world, who, &wish, TICK);
    }

    fn go(&mut self, who: Entity, wish: Wish, seconds: f32) {
        (0..(seconds / TICK).round() as u32).for_each(|_| self.step(who, wish));
    }

    fn at(&self, who: Entity) -> Vec3 {
        self.world.get::<Spot>(who).unwrap().at.narrow()
    }

    fn turn(&self, who: Entity) -> Quat {
        self.world.get::<Spot>(who).unwrap().turn
    }

    fn walker(&self, who: Entity) -> Walker {
        *self.world.get::<Walker>(who).unwrap()
    }
}

const AHEAD: Wish = Wish {
    ahead: 1.0,
    right: 0.0,
    rise: 0.0,
    look_left: 0.0,
    look_up: 0.0,
    roll: 0.0,
    jump: false,
    run: false,
    crouch: false,
    climb: false,
};

const CLIMB: Wish = Wish { climb: true, ..AHEAD };
const STAY: Wish = Wish { ahead: 0.0, ..AHEAD };

#[test]
fn walking_reaches_the_set_speed_and_stops() {
    let mut scene = Scene::flat();
    let who = scene.person(Vec3::new(0.0, 0.5, 0.0));
    scene.go(who, STAY, 1.0);
    assert!(scene.at(who).y.abs() < 0.01 && scene.walker(who).air_time == 0.0, "{:?}", scene.at(who));
    scene.go(who, AHEAD, 1.0);
    assert!((scene.walker(who).velocity.length() - 4.5).abs() < 1e-3, "{:?}", scene.walker(who));
    scene.go(who, Wish { run: true, ..AHEAD }, 1.0);
    assert!((scene.walker(who).velocity.length() - 7.0).abs() < 1e-3);
    // Ahead is -Z, and stays that when looking up.
    let (x, z) = (scene.at(who).x, scene.at(who).z);
    assert!(x.abs() < 1e-3 && (-11.6..-10.8).contains(&z), "{x} {z}");
    scene.go(who, STAY, 0.5);
    assert_eq!(scene.walker(who).velocity.length(), 0.0);
    // Diagonal is not faster.
    scene.go(who, Wish { right: 1.0, ..AHEAD }, 1.0);
    assert!((scene.walker(who).velocity.length() - 4.5).abs() < 1e-3);
    // Turning left turns ahead to the left.
    scene.go(who, STAY, 0.5);
    let before = scene.at(who);
    scene.step(who, Wish { look_left: std::f32::consts::FRAC_PI_2, ..STAY });
    scene.go(who, AHEAD, 1.0);
    let moved = scene.at(who) - before;
    assert!(moved.x < -4.0 && moved.z.abs() < 0.01, "{moved:?}");
}

/// Whoever comes down from a leap slides on, if they go on that way. Whoever stops or turns has their full grip.
#[test]
fn a_leap_carries_on_over_the_ground() {
    let after = |skids: f32, clings: bool, wish: Wish| {
        let mut scene = Scene::flat();
        let who = scene.someone(Vec3::ZERO, Legs { skids, clings, ..Legs::default() });
        scene.go(who, STAY, 0.5);
        scene.world.get_mut::<Walker>(who).unwrap().velocity = Vec3::new(0.0, 0.0, -14.0);
        scene.go(who, wish, 0.3);
        scene.walker(who).velocity
    };
    for clings in [false, true] {
        assert!((after(0.0, clings, AHEAD).z + 4.5).abs() < 0.01, "without it nothing changes");
        let slides = after(10.0, clings, AHEAD);
        assert!((-11.3..-10.7).contains(&slides.z), "{slides:?}");
        assert!(after(10.0, clings, STAY).length() < 1.0, "whoever lets go of the key stops");
        assert!(after(10.0, clings, Wish { ahead: -1.0, ..AHEAD }).z > -1.0, "whoever turns back brakes");
    }
}

#[test]
fn stairs_are_walked_up_and_down_without_flying() {
    let mut scene = Scene::flat();
    // Ten steps of 0.18 m up, a landing, and the same down again.
    for i in 0..10 {
        let high = 0.18 * (i + 1) as f32;
        let deep = 0.3;
        for z in [-3.0 - deep * i as f32, -10.0 + deep * i as f32] {
            scene.block(Vec3::new(0.0, high / 2.0, z), Vec3::new(4.0, high, deep));
        }
    }
    scene.block(Vec3::new(0.0, 0.9, -6.5), Vec3::new(4.0, 1.8, 1.6));
    let who = scene.person(Vec3::ZERO);
    let (mut highest, mut in_air) = (0.0_f32, 0);
    for _ in 0..240 {
        scene.step(who, AHEAD);
        highest = highest.max(scene.at(who).y);
        in_air += u32::from(scene.walker(who).air_time > 0.0);
    }
    assert!((highest - 1.8).abs() < 0.02, "{highest}");
    assert!(scene.at(who).y.abs() < 0.02 && scene.at(who).z < -12.0, "{:?}", scene.at(who));
    assert_eq!(in_air, 0, "it stays on the stairs both ways");
    // A step that is too high is a wall.
    scene.block(Vec3::new(0.0, 0.3, -25.0), Vec3::new(4.0, 0.6, 2.0));
    scene.go(who, AHEAD, 4.0);
    assert!(scene.at(who).z > -23.7 && scene.at(who).y < 0.02, "{:?}", scene.at(who));
}

#[test]
fn steep_slopes_stop_you_and_gentle_ones_do_not() {
    for (degrees, climbs) in [(20.0_f32, true), (40.0, true), (55.0, false), (75.0, false)] {
        let mut scene = Scene::flat();
        let tilt = Quat::around(Vec3::X, degrees.to_radians());
        let long = Vec3::new(20.0, 1.0, 30.0);
        // Its upper edge starts at the floor, at z = -2.
        let middle = Vec3::new(0.0, 0.0, -2.0) + tilt.turn(Vec3::new(0.0, -0.5, -15.0));
        scene.put(middle, tilt, Collider { size: long, ..Collider::default() });
        let who = scene.person(Vec3::ZERO);
        scene.go(who, AHEAD, 2.5);
        let high = scene.at(who).y;
        assert_eq!(high > 2.0, climbs, "{degrees} degrees: {high} m");
        if climbs {
            // As fast along the slope as on the flat, and standing on it needs no effort.
            assert!((scene.walker(who).velocity.length() - 4.5).abs() < 0.01);
            scene.go(who, STAY, 0.5);
            let rest = scene.at(who);
            scene.go(who, STAY, 2.0);
            assert!(scene.at(who).distance(rest) < 1e-3, "it slides");
        }
    }
}

#[test]
fn a_jump_is_as_high_as_the_numbers_say() {
    let mut scene = Scene::flat();
    let who = scene.person(Vec3::ZERO);
    scene.go(who, STAY, 0.1);
    let mut highest = 0.0_f32;
    let mut ticks = 0;
    // Holding the button gives one jump after another, not a rocket.
    scene.step(who, Wish { jump: true, ..STAY });
    while scene.walker(who).air_time > 0.0 {
        highest = highest.max(scene.at(who).y);
        scene.step(who, Wish { jump: true, ..STAY });
        ticks += 1;
        assert!(ticks < 200);
    }
    let wanted = 4.6 * 4.6 / (2.0 * G);
    assert!((highest - wanted).abs() < 0.06, "{highest} instead of {wanted}");
    // Just after walking off an edge it still works. Long after, it does not.
    for (late, works) in [(3, true), (15, false)] {
        let mut scene = Scene::flat();
        scene.block(Vec3::new(0.0, 5.0, 0.0), Vec3::new(4.0, 1.0, 4.0));
        let who = scene.person(Vec3::new(0.0, 5.6, 0.0));
        while scene.walker(who).air_time == 0.0 || scene.at(who).y > 5.52 {
            scene.step(who, AHEAD);
        }
        (1..late).for_each(|_| scene.step(who, AHEAD));
        scene.step(who, Wish { jump: true, ..AHEAD });
        assert_eq!(scene.walker(who).velocity.y > 0.0, works, "{late} ticks late");
    }
}

/// A closed room, 10 m wide and 5 m high.
fn hall() -> Scene {
    let mut scene = Scene::flat();
    scene.block(Vec3::new(0.0, 5.5, 0.0), Vec3::new(12.0, 1.0, 12.0));
    for (x, z) in [(5.5, 0.0), (-5.5, 0.0), (0.0, 5.5), (0.0, -5.5)] {
        let size = Vec3::new(if x == 0.0 { 12.0 } else { 1.0 }, 5.0, if z == 0.0 { 12.0 } else { 1.0 });
        scene.block(Vec3::new(x, 2.5, z), size);
    }
    scene
}

/// Turns around on the spot.
fn turn_back(scene: &mut Scene, who: Entity) {
    scene.step(who, Wish { look_left: std::f32::consts::PI - 0.001, climb: true, ..STAY });
}

#[test]
fn nobody_climbs_a_wall_who_does_not_ask_to() {
    let mut scene = hall();
    let who = scene.climber(Vec3::ZERO);
    scene.go(who, AHEAD, 2.0);
    assert!(scene.at(who).y < 0.05 && scene.at(who).z < -4.0, "{:?}", scene.at(who));
    // Then it does, and falls when it stops asking.
    scene.go(who, CLIMB, 0.7);
    assert!(scene.at(who).y > 2.0, "{:?}", scene.at(who));
    scene.go(who, STAY, 1.5);
    assert!(scene.at(who).y < 0.05, "{:?}", scene.at(who));
}

#[test]
fn a_climber_goes_up_the_wall_and_across_the_ceiling_and_its_view_stays_upright() {
    let mut scene = hall();
    let who = scene.climber(Vec3::ZERO);
    let start = scene.turn(who);
    scene.go(who, CLIMB, 3.0);
    // In the corner under the ceiling it waits.
    assert!(scene.at(who).y > 3.9 && scene.at(who).z < -4.4, "{:?}", scene.at(who));
    let waits = scene.at(who);
    scene.go(who, CLIMB, 0.5);
    assert!(scene.at(who).distance(waits) < 0.02, "it trembles: {:?}", scene.at(who));
    assert!(scene.turn(who).angle_to(start) < 0.01, "the wall turned its view: {:?}", scene.turn(who));
    // It looks up and back into the room, and goes there along the ceiling.
    turn_back(&mut scene, who);
    scene.go(who, Wish { look_up: 0.1, climb: true, ..STAY }, 0.2);
    scene.go(who, CLIMB, 0.6);
    let walker = scene.walker(who);
    assert!(walker.surface.y < -0.99 && scene.at(who).z > -3.5, "{:?} {walker:?}", scene.at(who));
    assert!((walker.velocity.length() - 4.5).abs() < 0.05, "{walker:?}");
    assert!(scene.turn(who).up().y > 0.999);
    scene.go(who, STAY, 1.5);
    assert!(scene.at(who).y < 0.05, "{:?}", scene.at(who));
}

#[test]
fn a_climber_goes_where_it_looks_along_a_wall() {
    let mut scene = hall();
    let who = scene.climber(Vec3::ZERO);
    while scene.at(who).y < 2.0 {
        scene.step(who, CLIMB);
    }
    scene.go(who, Wish { climb: true, ..STAY }, 0.3);
    let high = scene.at(who).y;
    // The wall is at -Z. It looks to the right along it, and then down at it.
    scene.step(who, Wish { look_left: -1.571, climb: true, ..STAY });
    scene.go(who, CLIMB, 0.6);
    assert!(scene.at(who).x > 1.8 && (scene.at(who).y - high).abs() < 0.15, "{:?}", scene.at(who));
    scene.step(who, Wish { look_left: 1.571, look_up: -1.3, climb: true, ..STAY });
    scene.go(who, CLIMB, 0.3);
    assert!(scene.at(who).y < high - 0.8, "{:?}", scene.at(who));
}

#[test]
fn a_climber_goes_around_outer_edges() {
    let mut scene = Scene::flat();
    // A block in the air. It must go down its side and underneath without falling off.
    scene.block(Vec3::new(0.0, 10.0, 0.0), Vec3::new(6.0, 3.0, 3.0));
    let who = scene.climber(Vec3::new(0.0, 11.55, 0.0));
    scene.go(who, Wish { climb: true, ..STAY }, 0.2);
    scene.go(who, CLIMB, 1.6);
    assert!((7.5..9.0).contains(&scene.at(who).y), "it should wait at the lower edge: {:?}", scene.at(who));
    turn_back(&mut scene, who);
    scene.go(who, Wish { look_up: -0.1, climb: true, ..STAY }, 0.1);
    let mut under = false;
    for _ in 0..90 {
        scene.step(who, CLIMB);
        under |= scene.walker(who).surface.y < -0.99 && scene.at(who).z.abs() < 0.5;
        assert!(scene.at(who).y > 7.0, "it fell: {:?} {:?}", scene.at(who), scene.walker(who));
    }
    assert!(under, "it never went underneath: {:?}", scene.at(who));
}

#[test]
fn a_climber_leaps_from_a_wall_and_hopping_does_not_make_it_faster() {
    let mut scene = hall();
    let who = scene.climber(Vec3::ZERO);
    while scene.at(who).y < 2.5 {
        scene.step(who, CLIMB);
    }
    // On the wall at -Z. It looks back into the room, and leaps.
    turn_back(&mut scene, who);
    scene.step(who, Wish { jump: true, climb: true, ..STAY });
    assert!(scene.walker(who).velocity.z > 2.0, "{:?}", scene.walker(who));
    scene.go(who, STAY, 0.3);
    assert!(scene.at(who).z > -4.0, "{:?}", scene.at(who));
    let mut scene = Scene::flat();
    let who = scene.climber(Vec3::ZERO);
    let mut fastest = 0.0_f32;
    for _ in 0..900 {
        scene.step(who, Wish { jump: true, ..CLIMB });
        fastest = fastest.max(scene.walker(who).velocity.along_plane(Vec3::Y).length());
    }
    assert!(fastest < 4.5 * 1.45, "{fastest} m/s after many hops");
}

#[test]
fn you_can_walk_around_a_small_planet() {
    let radius = 20.0;
    let mut scene = Scene::new(Place { pull: G, radius, ..Place::default() });
    let ball =
        Collider { size: Vec3::new(radius, radius, radius) * 2.0, form: form::BALL, ..Collider::default() };
    scene.put(Vec3::ZERO, Quat::NONE, ball);
    let who = scene.person(Vec3::new(0.0, radius + 0.1, 0.0));
    // Its middle is what moves at the set speed, and that has a little further to go than its feet.
    let around = 2.0 * std::f32::consts::PI * (radius + 0.9);
    for tick in 0..(around / 4.5 / TICK) as u32 {
        scene.step(who, AHEAD);
        let high = scene.at(who).length() - radius;
        assert!(high.abs() < 0.12, "tick {tick}: {high} m above the ground");
        assert!(tick < 60 || scene.walker(who).air_time == 0.0, "tick {tick}");
        let up = scene.at(who).direction().unwrap();
        assert!(scene.turn(who).up().dot(up) > 0.999);
    }
    assert!(
        scene.at(who).distance(Vec3::new(0.0, radius, 0.0)) < 2.0,
        "back where it began: {:?}",
        scene.at(who)
    );
}

#[test]
fn a_turning_ship_feels_like_still_ground() {
    let mut random = Random::new(3);
    let mut scenes = [0.0, 0.7].map(|spin| {
        let mut scene = Scene::flat();
        *scene.world.get_mut::<Place>(scene.room).unwrap() = Place {
            gravity: Vec3::new(0.0, -G, 0.0),
            spin: Vec3::new(spin, spin * 0.5, 0.0),
            velocity: Vec3::new(spin * 1000.0, 0.0, 0.0),
            ..Place::default()
        };
        for x in 0..5 {
            scene.block(Vec3::new(x as f32 * 3.0 - 6.0, 0.2, -4.0), Vec3::new(1.0, 0.4, 1.0));
        }
        let who = scene.person(Vec3::ZERO);
        (scene, who)
    });
    for _ in 0..600 {
        let wish = Wish {
            right: random.between(-1.0, 1.0),
            look_left: random.between(-0.1, 0.1),
            jump: random.chance(0.02),
            ..AHEAD
        };
        for (scene, who) in &mut scenes {
            scene.step(*who, wish);
            move_places(&mut scene.world, TICK);
        }
    }
    let [(still, a), (turning, b)] = &scenes;
    assert_eq!(still.at(*a), turning.at(*b));
}

#[test]
fn stepping_into_a_moving_place_keeps_you_moving() {
    let mut scene = Scene::flat();
    // A lift car that drifts sideways, with a floor and its own gravity.
    let car = scene.world.spawn((
        Spot { at: DVec3::new(0.0, 0.05, -5.0), place: scene.room, ..Spot::default() },
        Place {
            velocity: Vec3::new(1.0, 0.0, 0.0),
            gravity: Vec3::new(0.0, -G, 0.0),
            inherits_gravity: false,
            ..Place::default()
        },
        Inside { low: Vec3::new(-2.0, -0.1, -2.0), high: Vec3::new(2.0, 3.0, 2.0), ..Inside::default() },
    ));
    scene.world.spawn((
        Spot { at: DVec3::new(0.0, -0.05, 0.0), place: car, ..Spot::default() },
        Collider { size: Vec3::new(4.0, 0.1, 4.0), ..Collider::default() },
    ));
    let who = scene.person(Vec3::ZERO);
    while scene.world.get::<Spot>(who).unwrap().place != car {
        scene.step(who, AHEAD);
        move_places(&mut scene.world, TICK);
        assert!(scene.world.tick < 200, "it never got in: {:?}", scene.at(who));
    }
    scene.go(who, AHEAD, 0.2);
    let inside = scene.at(who);
    for _ in 0..120 {
        scene.step(who, STAY);
        move_places(&mut scene.world, TICK);
    }
    assert!(scene.at(who).distance(inside) < 0.7, "it stands still inside, and moves along");
    let (at, _) = das_place::seen_from(&scene.world, scene.world.get::<Spot>(who).unwrap(), scene.room);
    assert!(at.x > 2.0, "{at:?}");
}

#[test]
fn you_can_step_from_a_station_into_a_ship_beside_it_and_back() {
    let down = Place { gravity: Vec3::new(0.0, -G, 0.0), ..Place::default() };
    let mut scene = Scene::new(Place::default());
    let space = scene.room;
    let station =
        Inside { low: Vec3::new(-10.0, -1.0, -10.0), high: Vec3::new(10.0, 8.0, 10.0), ..Inside::default() };
    let station = scene.world.spawn((Spot { place: space, ..Spot::default() }, down, station));
    // The ship lies on the edge of the deck, a little turned, and partly in the space of the station.
    let turn = Quat::around(Vec3::Y, 0.2);
    let hull =
        Inside { low: Vec3::new(-2.0, -0.1, -4.0), high: Vec3::new(2.0, 3.0, 4.0), ..Inside::default() };
    let spot = Spot { at: DVec3::new(0.0, 0.0, -10.0), turn, place: space };
    let ship = scene.world.spawn((spot, down, hull));
    for (place, size) in [(station, Vec3::new(20.0, 1.0, 20.0)), (ship, Vec3::new(4.0, 1.0, 8.0))] {
        scene.room = place;
        scene.block(Vec3::new(0.0, -0.5, 0.0), size);
    }
    scene.room = station;
    let who = scene.person(Vec3::new(0.0, 0.0, 2.0));
    let outside =
        |scene: &Scene| das_place::seen_from(&scene.world, scene.world.get::<Spot>(who).unwrap(), space).0;
    let (mut places, mut before) = (Vec::new(), outside(&scene));
    for ahead in [1.0, -1.0] {
        for _ in 0..150 {
            scene.step(who, Wish { ahead, ..Wish::default() });
            let place = scene.world.get::<Spot>(who).unwrap().place;
            if places.last() != Some(&place) {
                places.push(place);
            }
            assert!(outside(&scene).distance(before) < 0.1, "a jump on the way");
            before = outside(&scene);
        }
    }
    assert_eq!(places.first(), Some(&station));
    assert_eq!(places.last(), Some(&station));
    // Once in and once out, with at most a moment in the space around both.
    assert_eq!(places.iter().filter(|place| **place == ship).count(), 1, "{places:?}");
    assert!(places.len() <= 4, "{places:?}");
}

#[test]
fn floating_drifts_on_and_pushes_every_way() {
    let mut scene = Scene::new(Place::default());
    let who = scene.someone(Vec3::ZERO, Legs { thrust: 3.0, ..Legs::default() });
    scene.go(who, Wish { rise: 1.0, ..STAY }, 1.0);
    assert!(scene.walker(who).velocity.distance(Vec3::new(0.0, 3.0, 0.0)) < 0.01);
    scene.go(who, STAY, 1.0);
    assert!(scene.walker(who).velocity.distance(Vec3::new(0.0, 3.0, 0.0)) < 0.01, "nothing slows it");
    // Looking up, ahead is up.
    scene.go(who, Wish { look_up: 0.1, ..STAY }, 0.2);
    let before = scene.walker(who).velocity;
    scene.go(who, AHEAD, 1.0);
    assert!((scene.walker(who).velocity - before).normalized_y() > 0.9);
}

trait NormalizedY {
    fn normalized_y(self) -> f32;
}
impl NormalizedY for Vec3 {
    fn normalized_y(self) -> f32 {
        self.direction().map_or(0.0, |way| way.y)
    }
}

#[test]
fn low_ceilings_keep_you_low() {
    let mut scene = Scene::flat();
    scene.block(Vec3::new(0.0, 2.35, -5.0), Vec3::new(4.0, 2.0, 4.0)); // 1.35 m of room
    let who = scene.person(Vec3::ZERO);
    scene.go(who, AHEAD, 2.0);
    assert!(scene.at(who).z > -2.7, "too tall to get in: {:?}", scene.at(who));
    scene.go(who, Wish { crouch: true, ..AHEAD }, 1.5);
    assert!(scene.at(who).z < -4.0, "{:?}", scene.at(who));
    scene.go(who, STAY, 1.0);
    assert!(scene.walker(who).crouch > 0.6, "no room to stand up");
    let (spot, walker) = (*scene.world.get::<Spot>(who).unwrap(), scene.walker(who));
    let high = eyes(&spot, &walker, &Legs::default()).at.y;
    assert!((0.9..1.3).contains(&high), "{high}");
    scene.go(who, AHEAD, 2.5);
    assert_eq!(scene.walker(who).crouch, 0.0, "it stands up outside");
}

fn random_wish(random: &mut Random) -> Wish {
    Wish {
        right: random.between(-1.0, 1.0),
        ahead: random.between(-0.5, 1.0),
        rise: random.between(-1.0, 1.0),
        look_left: random.between(-0.3, 0.3),
        look_up: random.between(-0.2, 0.2),
        roll: random.between(-0.1, 0.1),
        jump: random.chance(0.05),
        run: random.chance(0.5),
        crouch: random.chance(0.05),
        climb: false,
    }
}

fn clutter(random: &mut Random, seed: u32) -> Scene {
    let mut scene = hall();
    let pull = [Vec3::new(0.0, -G, 0.0), Vec3::ZERO, Vec3::new(3.0, 8.0, 2.0)][seed as usize % 3];
    scene.world.get_mut::<Place>(scene.room).unwrap().gravity = pull;
    for _ in 0..14 {
        let mut part = |most: f32| random.between(-most, most);
        let at = Vec3::new(part(4.5), part(2.5) + 2.5, part(4.5));
        let turn = Quat::around(Vec3::new(part(1.0), part(1.0), part(1.0)).direction_or(Vec3::Y), part(3.0));
        let size = Vec3::new(part(1.0) + 1.2, part(1.0) + 1.2, part(1.0) + 1.2);
        scene.put(at, turn, Collider { size, form: random.below(5), ..Collider::default() });
    }
    scene
}

#[test]
fn random_wishes_never_leave_the_room() {
    for seed in 0..24 {
        let mut random = Random::new(100 + u64::from(seed));
        let mut scene = clutter(&mut random, seed);
        let legs = if seed % 2 == 0 {
            Legs { thrust: 6.0, ..Legs::default() }
        } else {
            Legs { height: 0.8, radius: 0.4, clings: true, walk: 9.0, ..Legs::default() }
        };
        let who = scene.someone(Vec3::new(4.0, 0.1, 4.0), legs);
        let mut wish = Wish::default();
        for tick in 0..1500 {
            if tick % 7 == 0 {
                wish = random_wish(&mut random);
            }
            // Now and then it lets go.
            scene.step(who, Wish { climb: tick % 210 > 60, ..wish });
            let (spot, walker) = (*scene.world.get::<Spot>(who).unwrap(), scene.walker(who));
            assert!(spot.at.is_finite() && walker.velocity.is_finite(), "seed {seed}, tick {tick}");
            let height = legs.height_at(walker.crouch);
            let middle = spot.at + (spot.turn.up() * (height / 2.0)).wide();
            let within = middle.x.abs() < 5.0 && middle.z.abs() < 5.0 && middle.y > 0.0 && middle.y < 5.0;
            assert!(within, "seed {seed}, tick {tick}: it left the room to {middle:?}");
            let space = scene.world.derived::<Space>();
            let here = Spot { at: middle, ..spot };
            let body = Form::capsule(legs.radius, height);
            let touching =
                space.touching(&scene.world, body, &here, 0.0, What::layers(layer::SOLID).but(who));
            // Turning over in a tight spot can press it a little into something, but never far.
            let deepest = touching.first().map_or(0.0, |contact| contact.gap);
            assert!(deepest > -0.12, "seed {seed}, tick {tick}: {deepest} m inside something");
        }
    }
}

#[test]
fn the_same_wishes_give_the_same_walk() {
    let run = || {
        let mut random = Random::new(5);
        let mut scene = clutter(&mut random, 0);
        let who = scene.person(Vec3::new(4.0, 0.1, 4.0));
        for _ in 0..500 {
            let wish = random_wish(&mut random);
            scene.step(who, wish);
        }
        scene.world.fingerprint()
    };
    assert_eq!(run(), run());
}

#[test]
fn a_crowd_in_one_place_makes_room() {
    let mut scene = Scene::flat();
    // A wall next to them, which nobody may be pushed through.
    scene.put(
        Vec3::new(1.0, 1.5, 0.0),
        Quat::NONE,
        Collider { size: Vec3::new(0.4, 3.0, 40.0), ..Collider::default() },
    );
    let all: Vec<Entity> = (0..12)
        .map(|_| {
            let who = scene.person(Vec3::new(0.2, 0.01, 0.0));
            let (size, middle) = (Vec3::new(0.7, 1.8, 0.7), Vec3::new(0.0, 0.9, 0.0));
            let body = Collider { size, middle, form: form::CAPSULE, layers: layer::BODY };
            scene.world.insert(who, body);
            who
        })
        .collect();
    for _ in 0..180 {
        scene.world.tick += 1;
        scene.world.refresh_all();
        for who in &all {
            walk(&mut scene.world, *who, &Wish::default(), TICK);
        }
    }
    let at: Vec<_> = all.iter().map(|who| scene.world.get::<Spot>(*who).unwrap().at).collect();
    for (index, a) in at.iter().enumerate() {
        assert!(a.x < 0.46 && a.y.abs() < 0.05, "pushed into the wall or off the floor: {a:?}");
        for b in &at[index + 1..] {
            assert!(a.distance(*b) > 0.6, "still in one place: {a:?} and {b:?}");
        }
    }
}

#[test]
fn people_push_what_is_light_and_not_what_is_heavy() {
    let push = |kilograms: f32| {
        let mut scene = Scene::flat();
        das_forces::register(&mut scene.world);
        let who = scene.person(Vec3::new(0.0, 0.0, 0.0));
        let mass = das_forces::Mass { kilograms, ..Default::default() };
        let crate_ = scene.block(Vec3::new(0.0, 0.4, -2.0), Vec3::new(0.8, 0.8, 0.8));
        scene.world.insert(crate_, mass);
        let ahead = Wish { ahead: 1.0, ..Wish::default() };
        for _ in 0..180 {
            scene.step(who, ahead);
            shove(&mut scene.world, who, &ahead, 500.0, TICK);
            das_forces::step(&mut scene.world, TICK);
            scene.world.forget_mail();
        }
        // It turns a little while it is pushed, so they are not always one behind the other.
        let apart = scene.at(crate_) - scene.at(who);
        (-2.0 - scene.at(crate_).z, Vec3::new(apart.x, 0.0, apart.z).length())
    };
    let (light, near) = push(20.0);
    assert!(light > 4.0 && (0.6..1.0).contains(&near), "20 kg moved {light} m, {near} m from the pusher");
    let (some, _) = push(70.0);
    assert!(some > 0.5 && some < light, "70 kg moved {some} m");
    let (heavy, _) = push(2000.0);
    assert!(heavy < 0.05, "2000 kg moved {heavy} m");
}

#[test]
#[ignore = "budget: run in release by cargo xtask check"]
fn budget_500_walkers() {
    let mut random = Random::new(8);
    let mut scene = Scene::flat();
    for _ in 0..3_000 {
        let at =
            Vec3::new(random.between(-80.0, 80.0), random.between(0.0, 3.0), random.between(-80.0, 80.0));
        let size = Vec3::new(random.between(0.3, 3.0), random.between(0.3, 3.0), random.between(0.3, 3.0));
        scene.put(
            at,
            Quat::around(Vec3::Y, random.between(0.0, 6.0)),
            Collider { size, ..Collider::default() },
        );
    }
    let all: Vec<Entity> = (0..500)
        .map(|i| {
            let at = Vec3::new(random.between(-70.0, 70.0), 4.0, random.between(-70.0, 70.0));
            if i % 2 == 0 { scene.person(at) } else { scene.climber(at) }
        })
        .collect();
    let mut least = f64::MAX;
    for _ in 0..200 {
        scene.world.tick += 1;
        let start = Instant::now();
        scene.world.refresh_all();
        for who in &all {
            let wish = Wish { look_left: random.between(-0.1, 0.1), jump: random.chance(0.01), ..AHEAD };
            walk(&mut scene.world, *who, &wish, TICK);
        }
        least = least.min(start.elapsed().as_secs_f64() * 1e3);
    }
    println!("500 walkers among 3,000 blocks: {least:.2} ms");
    assert!(least < 4.0, "500 walkers are over their budget of 4 ms: {least:.2}");
}

/// Water up to 0, over a bottom 6 m deep.
#[derive(Debug)]
struct Pool;

impl das_physics::Ground for Pool {
    fn distance(&self, at: DVec3) -> (f32, Vec3) {
        ((at.y + 6.0) as f32, Vec3::Y)
    }
    fn reach(&self) -> f64 {
        1e4
    }
    fn water_over(&self, at: DVec3) -> Option<f32> {
        Some(-at.y as f32)
    }
}

/// The same with a current.
#[derive(Debug)]
struct River;

impl das_physics::Ground for River {
    fn distance(&self, at: DVec3) -> (f32, Vec3) {
        Pool.distance(at)
    }
    fn reach(&self) -> f64 {
        1e4
    }
    fn water_over(&self, at: DVec3) -> Option<f32> {
        Pool.water_over(at)
    }
    fn water_flow(&self, _: DVec3) -> Vec3 {
        Vec3::X * 1.5
    }
}

#[test]
fn a_current_takes_swimmers_along_and_they_can_swim_across() {
    let mut scene = pool();
    let ground = std::sync::Arc::new(River) as std::sync::Arc<dyn das_physics::Ground>;
    scene.world.set_derived(das_physics::Grounds([(scene.room, ground)].into()));
    let who = scene.person(Vec3::new(0.0, -1.0, 0.0));
    scene.go(who, STAY, 4.0);
    let velocity = scene.walker(who).velocity;
    assert!((velocity.x - 1.5).abs() < 0.03, "it does not carry them: {velocity:?}");
    let start = scene.at(who);
    scene.go(who, AHEAD, 4.0);
    let way = scene.at(who) - start;
    assert!((5.5..6.5).contains(&way.x) && (-13.0..-10.0).contains(&way.z), "{way:?}");
}

fn pool() -> Scene {
    let mut scene = Scene::new(Place { gravity: Vec3::new(0.0, -G, 0.0), ..Place::default() });
    let ground = std::sync::Arc::new(Pool) as std::sync::Arc<dyn das_physics::Ground>;
    scene.world.set_derived(das_physics::Grounds([(scene.room, ground)].into()));
    scene
}

#[test]
fn whoever_falls_into_water_comes_up_and_swims_where_they_look() {
    let mut scene = pool();
    let who = scene.person(Vec3::new(0.0, 3.0, 0.0));
    scene.go(who, STAY, 8.0);
    let eyes_at = |scene: &Scene| {
        let world = &scene.world;
        let (spot, walker) = (world.get::<Spot>(who).unwrap(), world.get::<Walker>(who).unwrap());
        eyes(spot, walker, world.get::<Legs>(who).unwrap()).at.y
    };
    // The eyes are out of the water, and it lies still.
    let afloat = eyes_at(&scene);
    assert!((0.02..0.35).contains(&afloat), "eyes {afloat} m over the water");
    assert!(scene.walker(who).velocity.length() < 0.02, "{:?}", scene.walker(who));
    let start = scene.at(who);
    scene.go(who, AHEAD, 4.0);
    let swum = start.z - scene.at(who).z;
    assert!((10.0..13.0).contains(&swum), "{swum} m in 4 seconds at 3.2 m a second");
    assert!((eyes_at(&scene) - afloat).abs() < 0.05, "{} m", eyes_at(&scene));
    // Down to the bottom, by looking there.
    scene.step(who, Wish { look_up: -1.4, ..STAY });
    scene.go(who, AHEAD, 4.0);
    assert!((-6.1..-5.5).contains(&scene.at(who).y), "{:?}", scene.at(who));
    // And up again, but never out into the air.
    scene.step(who, Wish { look_up: 2.8, ..STAY });
    for _ in 0..240 {
        scene.step(who, Wish { run: true, ..AHEAD });
        assert!(eyes_at(&scene) < 0.7, "{} m over the water", eyes_at(&scene));
    }
    assert!(eyes_at(&scene) > 0.0);
}

#[test]
fn you_climb_out_of_the_water_and_wade_slowly() {
    let mut scene = pool();
    // A quay, 0.5 m over the water, and behind the swimmer a place where it is 1 m deep.
    scene.block(Vec3::new(0.0, -2.75, -34.0), Vec3::new(20.0, 6.5, 60.0));
    scene.block(Vec3::new(0.0, -3.5, 14.0), Vec3::new(20.0, 5.0, 16.0));
    let who = scene.person(Vec3::new(0.0, -1.6, 0.0));
    scene.go(who, Wish { jump: true, ..AHEAD }, 5.0);
    scene.go(who, STAY, 0.5);
    let at = scene.at(who);
    assert!((at.y - 0.5).abs() < 0.02 && scene.walker(who).air_time == 0.0, "never out of the water: {at:?}");
    let wader = scene.person(Vec3::new(0.0, -1.0, 20.0));
    scene.go(wader, AHEAD, 1.0);
    let speed = scene.walker(wader).velocity.length();
    assert!((2.5..3.6).contains(&speed), "{speed} m a second with water up to the hips");
}

/// A person beside something to ride.
fn stable(scene: &mut Scene) -> (Entity, Entity) {
    let legs = Legs { height: 1.5, radius: 0.4, walk: 1.5, run: 11.0, grip: 18.0, ..Legs::default() };
    let horse = scene.someone(Vec3::new(0.0, 0.0, 0.0), legs);
    let middle = Vec3::new(0.0, 0.75, 0.0);
    let size = Vec3::new(0.8, 1.5, 0.8);
    scene.world.insert(horse, Collider { size, middle, form: form::CAPSULE, layers: layer::BODY });
    scene.world.insert(horse, Saddle::default());
    let who = scene.person(Vec3::new(1.2, 0.0, 0.0));
    let (middle, size) = (Vec3::new(0.0, 0.9, 0.0), Vec3::new(0.7, 1.8, 0.7));
    scene.world.insert(who, Collider { size, middle, form: form::CAPSULE, layers: layer::BODY });
    scene.world.insert(who, Rider::default());
    (who, horse)
}

fn rides(scene: &mut Scene, who: Entity, wish: Wish, ticks: u32) {
    for _ in 0..ticks {
        scene.world.tick += 1;
        scene.world.refresh_all();
        assert!(ride(&mut scene.world, who, &wish, TICK), "they fell off");
    }
}

#[test]
fn a_rider_goes_where_they_look_and_gets_off_beside() {
    let mut scene = Scene::flat();
    let (who, horse) = stable(&mut scene);
    assert_eq!(saddle_near(&scene.world, who, 2.0), Some(horse));
    assert_eq!(saddle_near(&scene.world, who, 1.0), None);
    assert!(get_on(&mut scene.world, who, horse));
    assert_eq!((mount_of(&scene.world, who), rider_of(&scene.world, horse)), (Some(horse), Some(who)));
    let other = scene.person(Vec3::new(-1.2, 0.0, 0.0));
    scene.world.insert(other, Rider::default());
    assert!(!get_on(&mut scene.world, other, horse) && saddle_near(&scene.world, other, 2.0).is_none());
    // Looking about while it stands does not turn it.
    rides(&mut scene, who, Wish { look_left: 1.5 / 30.0, ..Wish::default() }, 30);
    let at = |scene: &Scene, who| *scene.world.get::<Spot>(who).unwrap();
    assert!(at(&scene, horse).turn.forward().dot(-Vec3::Z) > 0.999);
    assert!((at(&scene, who).turn.forward().dot(-Vec3::X)) > 0.99);
    // When it goes, it goes there, and fast.
    rides(&mut scene, who, Wish { ahead: 1.0, run: true, ..Wish::default() }, 240);
    let (mount, rider) = (at(&scene, horse), at(&scene, who));
    assert!(mount.at.x < -25.0 && mount.turn.forward().dot(-Vec3::X) > 0.99, "{mount:?}");
    assert!((rider.at - mount.at).narrow().distance(Vec3::new(0.0, 0.5, 0.0)) < 1e-3, "{rider:?}");
    let speed = scene.world.get::<Walker>(horse).unwrap().velocity.length();
    assert!((speed - 11.0).abs() < 0.3, "{speed} m/s");
    rides(&mut scene, who, Wish::default(), 120);
    assert!(get_off(&mut scene.world, who) && mount_of(&scene.world, who).is_none());
    let far = at(&scene, who).at.distance(at(&scene, horse).at);
    assert!((0.7..1.2).contains(&far), "{far} m beside it");
    assert!(!ride(&mut scene.world, who, &Wish::default(), TICK));
    // If it is gone, its rider is simply on foot.
    assert!(get_on(&mut scene.world, who, horse));
    scene.world.despawn(horse);
    assert!(!ride(&mut scene.world, who, &Wish::default(), TICK));
    assert_eq!(scene.world.get::<Rider>(who), Some(&Rider::default()));
}

#[test]
fn a_low_roof_stops_a_rider_but_not_a_horse() {
    let mut scene = Scene::flat();
    let (who, horse) = stable(&mut scene);
    // Two metres high: enough for each of them alone.
    scene.block(Vec3::new(0.0, 2.5, -20.0), Vec3::new(20.0, 1.0, 10.0));
    assert!(get_on(&mut scene.world, who, horse));
    let ahead = Wish { ahead: 1.0, run: true, ..Wish::default() };
    rides(&mut scene, who, ahead, 300);
    let z = scene.world.get::<Spot>(horse).unwrap().at.z;
    assert!((-15.0..-14.0).contains(&z), "it stands at {z}");
    assert!(get_off(&mut scene.world, who));
    let z = |scene: &Scene| scene.world.get::<Spot>(horse).unwrap().at.z;
    for _ in 0..200 {
        if z(&scene) > -20.0 {
            scene.step(horse, ahead);
        }
    }
    assert!((-21.0..-20.0).contains(&z(&scene)), "without a rider it stopped at {}", z(&scene));
    assert!(!get_on(&mut scene.world, who, horse), "there is no room up there");
}

#[test]
fn what_is_ridden_belongs_to_its_rider() {
    let mut scene = Scene::flat();
    let (who, horse) = stable(&mut scene);
    let owner = |scene: &mut Scene| {
        own_what_is_ridden(&mut scene.world);
        scene.world.get::<das_net::OwnedBy>(horse).map(|owned| owned.player)
    };
    assert_eq!(owner(&mut scene), None);
    assert!(get_on(&mut scene.world, who, horse));
    assert_eq!(owner(&mut scene), Some(who));
    assert!(get_off(&mut scene.world, who));
    assert_eq!(owner(&mut scene), None);
}

#[test]
fn stairs_do_not_jolt_the_eye_and_slopes_are_left_alone() {
    let mut now = 5.0;
    let mut look = |eased: &das_movement::EasedSteps, spot: &Spot, surface| {
        now += 1.0 / 60.0;
        let first = eased.at(spot, surface, now);
        assert_eq!(first, eased.at(spot, surface, now), "asked twice in one picture");
        first
    };
    // Up ten steps of a stair, each at once.
    let (eased, mut spot, mut before) = (das_movement::EasedSteps::default(), Spot::default(), 0.0);
    let mut roughest = 0.0_f64;
    for number in 1..=140 {
        spot.at.z -= 0.075;
        if number % 6 == 0 && number <= 60 {
            spot.at.y += 0.25;
        }
        let eye = spot.at.y + f64::from(look(&eased, &spot, Vec3::Y).y);
        roughest = roughest.max((eye - before).abs());
        before = eye;
    }
    assert!(roughest < 0.09, "the eye jumps by {roughest} m in one picture");
    assert!((before - spot.at.y).abs() < 0.01, "it never arrives");
    // Up a slope of 30 degrees, then a jump and a landing: nothing to do.
    let surface = Vec3::new(0.0, 0.866, 0.5);
    for _ in 0..60 {
        spot.at += DVec3::new(0.0, 0.05 * 0.5774, -0.05);
        assert!(look(&eased, &spot, surface).length() < 0.002);
    }
    for _ in 0..20 {
        spot.at.y += 0.05;
        assert!(look(&eased, &spot, Vec3::ZERO).length() < 0.002);
    }
    assert!(look(&eased, &spot, Vec3::Y).length() < 0.002);
}

#[test]
fn the_eye_glides_from_one_view_to_another() {
    let eased = das_movement::EasedView::default();
    let own = |mouse: f32| Spot { at: DVec3::Y * 1.7, turn: Quat::around(Vec3::Y, mouse), ..Spot::default() };
    let seat = Spot { at: DVec3::new(2.0, 1.2, 0.5), turn: Quat::around(Vec3::Y, 1.5), ..Spot::default() };
    let mut now = 5.0;
    let mut look = |view, spot| {
        now += 1.0 / 60.0;
        let eye = eased.at(view, spot, now);
        assert_eq!(eye, eased.at(view, spot, now), "asked twice in one picture");
        eye
    };
    // With its own eyes the mouse is followed at once.
    for number in 0..20 {
        let spot = own(number as f32 * 0.1);
        assert_eq!(look(1, spot), spot);
    }
    let mut before = look(1, own(0.0));
    for (view, spot) in [(2, seat), (1, own(0.0))] {
        for _ in 0..30 {
            let eye = look(view, spot);
            assert!(eye.at.distance(before.at) < 0.16, "it jumps by {} m", eye.at.distance(before.at));
            assert!(eye.turn.angle_to(before.turn) < 0.12, "it jerks by {}", eye.turn.angle_to(before.turn));
            before = eye;
        }
        assert_eq!(before, spot, "it never arrives");
    }
    // The view changes first, and the body comes there 0.2 seconds later.
    for number in 0..50 {
        let spot = if number < 12 { Spot { at: own(0.0).at, ..seat } } else { seat };
        let eye = look(2, spot);
        assert!(
            eye.at.distance(before.at) < 0.16,
            "a late body moves it by {} m",
            eye.at.distance(before.at)
        );
        before = eye;
    }
    assert_eq!(before, seat);
    // Somewhere else is a cut.
    let far = Spot { at: DVec3::X * 50.0, ..seat };
    assert_eq!(look(2, far), far);
}
