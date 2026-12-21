//! What a picture of a fight has in it.

use das_effects::{Effects, Flashlight};
use das_entity::World;
use das_math::{DVec3, Quat, Vec3};
use das_physics::{Collider, Space};
use das_place::{Place, Spot};
use das_render::{Eye, Scene};

const TICK: f32 = 1.0 / 60.0;

fn empty() -> Scene {
    Scene::empty(Eye { turn: Quat::NONE, field_of_view: 1.2, at: DVec3::ZERO })
}

/// A place with a wall so many metres ahead.
fn room(wall: f64) -> (World, Spot) {
    let mut world = World::new();
    world.register::<Spot>();
    world.register::<Place>();
    das_physics::register(&mut world);
    let place = world.spawn((Spot::default(), Place::default()));
    let size = Vec3::new(10.0, 10.0, 0.2);
    world.spawn((
        Spot { at: DVec3::new(0.0, 0.0, -wall - 0.1), place, ..Spot::default() },
        Collider { size, ..Collider::default() },
    ));
    world.refresh_all();
    (world, Spot { place, ..Spot::default() })
}

#[test]
fn a_shot_lights_the_room_for_a_moment() {
    let (world, eye) = room(5.0);
    let mut effects = Effects::default();
    effects.shot(DVec3::new(0.0, 0.0, -1.0), -Vec3::Z, 1.0);
    let mut scene = empty();
    effects.show(&world, TICK, &eye, &mut scene);
    assert!(scene.lights.iter().any(|light| light.strength > 5.0) && !scene.puffs.is_empty());
    (0..60).for_each(|_| effects.show(&world, TICK, &eye, &mut empty()));
    let mut later = empty();
    effects.show(&world, TICK, &eye, &mut later);
    assert!(later.lights.is_empty(), "it still shines after a second");
}

#[test]
fn a_flashlight_dims_before_a_wall() {
    let strength = |wall: f64| {
        let (mut world, eye) = room(wall);
        let space = world.derived::<Space>();
        let (mut flashlight, mut scene) = (Flashlight::default(), empty());
        for _ in 0..60 {
            scene = empty();
            flashlight.show(1, (&world, Some(&space)), &eye, (Vec3::ZERO, -Vec3::Z), TICK, &mut scene);
        }
        scene.lights[0].strength
    };
    let (near, far) = (strength(1.5), strength(20.0));
    assert!(far > 100.0 && near < far * 0.1, "{near} near a wall and {far} in the open");
    // The same light on it from 2 metres and from 12.
    let on_wall = |wall: f64| strength(wall) / (wall * wall) as f32;
    let (close, off) = (on_wall(2.0), on_wall(12.0));
    assert!((close / off - 1.0).abs() < 0.25 && close < 2.5, "{close} on a wall 2 m away and {off} at 12 m");
}

/// Before one's feet it has to show the floor, which is dark and lit at an angle.
#[test]
fn a_flashlight_shows_the_floor_before_the_feet() {
    let strength = |turned: Quat| {
        let mut world = World::new();
        world.register::<Spot>();
        world.register::<Place>();
        das_physics::register(&mut world);
        let place = world.spawn((Spot::default(), Place::default()));
        // 1.6 m below the eye, or the same slab as a wall, just as far along the look.
        let size = Vec3::new(40.0, 0.2, 40.0);
        let off = turned.turn(Vec3::new(0.0, -1.7, 0.0)).wide();
        world.spawn((Spot { at: off, turn: turned, place }, Collider { size, ..Collider::default() }));
        world.refresh_all();
        let space = world.derived::<Space>();
        let way = turned.turn(Vec3::new(0.0, -0.6, -0.8));
        let (mut flashlight, mut scene) = (Flashlight::default(), empty());
        let eye = Spot { place, ..Spot::default() };
        flashlight.show(1, (&world, Some(&space)), &eye, (Vec3::ZERO, way), TICK, &mut scene);
        scene.lights[0].strength
    };
    let (floor, wall) = (strength(Quat::NONE), strength(Quat::around(Vec3::X, -std::f32::consts::FRAC_PI_2)));
    assert!(floor > wall * 2.5 && floor < wall * 6.0, "{floor} on the floor and {wall} on a wall");
}

/// Before a wall it is as weak in its first picture as later, also after it shone far away and was off for a while.
#[test]
fn a_flashlight_does_not_dazzle_when_it_is_switched_on() {
    let (mut near, eye) = room(1.5);
    let (mut far, _) = room(20.0);
    let mut flashlight = Flashlight::default();
    let mut shine = |world: &mut das_entity::World, tick: u32| {
        world.tick = tick;
        let (space, mut scene) = (world.derived::<Space>(), empty());
        flashlight.show(1, (world, Some(&space)), &eye, (Vec3::ZERO, -Vec3::Z), TICK, &mut scene);
        scene.lights[0].strength
    };
    let first = shine(&mut near, 100);
    let settled = (101..160).map(|tick| shine(&mut near, tick)).last().unwrap();
    let open = (160..260).map(|tick| shine(&mut far, tick)).last().unwrap();
    let again = shine(&mut near, 400);
    assert!(open > settled * 10.0, "{open} in the open and {settled} near a wall");
    assert!(
        first < settled * 1.1 && again < settled * 1.1,
        "{first}, later {again}, and {settled} once settled"
    );
}

#[test]
fn our_own_beam_does_not_light_the_fog_we_look_through() {
    let (world, eye) = room(20.0);
    let mut scene = empty();
    let mut flashlight = Flashlight::default();
    flashlight.show(1, (&world, None), &eye, (Vec3::ZERO, -Vec3::Z), TICK, &mut scene);
    flashlight.show_others(vec![(2, Vec3::X * 5.0, Vec3::Z)], 1, &mut scene);
    let (own, other) = (scene.lights[0], scene.lights[1]);
    assert!(own.air < 0.1 && other.air > 0.5, "own {} and other {}", own.air, other.air);
}

#[test]
fn smoke_goes_along_with_a_ship() {
    let (mut world, eye) = room(30.0);
    let ship = world.spawn((
        Spot { at: DVec3::new(100.0, 0.0, 0.0), place: eye.place, ..Spot::default() },
        Place::default(),
    ));
    world.refresh_all();
    let mut effects = Effects::default();
    effects.within(ship).explode(DVec3::new(0.0, 2.0, 0.0), 3.0);
    let middle = |effects: &mut Effects, world: &World| {
        let mut scene = empty();
        effects.show(world, TICK, &eye, &mut scene);
        scene.puffs.iter().map(|puff| puff.at.x).sum::<f32>() / scene.puffs.len() as f32
    };
    let first = middle(&mut effects, &world);
    world.get_mut::<Spot>(ship).expect("it is there").at.x = 200.0;
    let then = middle(&mut effects, &world);
    assert!((first - 100.0).abs() < 2.0 && (then - 200.0).abs() < 2.0, "{first}, then {then}");
}

#[test]
fn soot_lies_on_what_is_below() {
    let (mut world, eye) = room(30.0);
    world.get_mut::<Place>(eye.place).expect("it is there").gravity = Vec3::new(-9.8, 0.0, 0.0);
    let wall = Spot { at: DVec3::new(-2.1, 0.0, -5.0), place: eye.place, ..Spot::default() };
    world.spawn((wall, Collider { size: Vec3::new(0.2, 8.0, 8.0), ..Collider::default() }));
    world.refresh_all();
    drop(world.derived::<Space>());
    let (mut effects, mut scene) = (Effects::default(), empty());
    effects.within(eye.place).explode(DVec3::new(0.0, 0.0, -5.0), 4.0);
    effects.show(&world, TICK, &eye, &mut scene);
    let soot = scene.marks.first().expect("there is no soot");
    assert!((soot.at.x + 2.0).abs() < 0.05 && soot.way.x > 0.99, "at {:?}, facing {:?}", soot.at, soot.way);
}

/// Nine shots a second from 30 guns, and a burst every second, for ten seconds.
#[test]
fn a_long_fight_costs_no_more_than_it_may() {
    let (world, eye) = room(30.0);
    let mut effects = Effects::default();
    for tick in 0..600 {
        for gun in (0..30).filter(|gun| (tick + gun) % 7 == 0) {
            let at = DVec3::new(f64::from(gun) - 15.0, 0.0, -10.0);
            effects.shot(at, -Vec3::Z, 1.0);
            effects.chip(at - DVec3::Z * 10.0, Vec3::Z, 1.0);
        }
        if tick % 60 == 0 {
            effects.explode(DVec3::new(0.0, 0.0, -15.0), 5.0);
        }
        let mut scene = empty();
        effects.show(&world, TICK, &eye, &mut scene);
        assert!(scene.puffs.len() < 6000 && scene.lights.len() <= 24 && scene.marks.len() <= 260);
    }
    // A minute of quiet later nothing flies any more.
    (0..3600).for_each(|_| effects.show(&world, TICK, &eye, &mut empty()));
    let mut scene = empty();
    effects.show(&world, TICK, &eye, &mut scene);
    assert!(scene.puffs.is_empty(), "{} puffs are left", scene.puffs.len());
}

#[test]
fn a_pipe_steams_for_as_long_as_it_is_asked_to_and_motes_go_with_the_eye() {
    let (world, eye) = room(5.0);
    let mut effects = Effects::default();
    let mut picture = |steams: bool| {
        effects.drift("motes", 1.0);
        if steams {
            effects.pour("leak", 7, DVec3::new(2.0, 1.0, -3.0), Vec3::X, 1.0);
        }
        let mut scene = empty();
        effects.show(&world, TICK, &eye, &mut scene);
        scene.jets
    };
    let (first, second, after) = (picture(true), picture(true), picture(false));
    assert_eq!((first.len(), after.len()), (2, 1));
    assert_eq!(first[1].id, second[1].id, "it is the same one in every picture");
    assert!(first[0].at.length() < 0.01, "motes are all around the eye");
    assert!(first[1].at.distance(Vec3::new(2.0, 1.0, -3.0)) < 0.01, "{:?}", first[1].at);
}

#[test]
fn steam_fills_a_corner_and_clears_when_it_ends() {
    let (world, eye) = room(5.0);
    let mut effects = Effects::default();
    let mut puffs = |steams: bool, seconds: u32| {
        let mut scene = empty();
        for _ in 0..seconds * 60 {
            if steams {
                effects.billow(DVec3::new(0.0, 0.0, -6.0), 5.0, TICK, Vec3::new(0.7, 0.7, 0.7));
            }
            scene = empty();
            effects.show(&world, TICK, &eye, &mut scene);
        }
        scene.puffs.len()
    };
    let (soon, later, after) = (puffs(true, 5), puffs(true, 20), puffs(false, 8));
    assert!((20..90).contains(&soon) && (20..90).contains(&later), "{soon} and {later} puffs");
    assert_eq!(after, 0);
}
