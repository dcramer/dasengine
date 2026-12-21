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

/// The end of a barrel is 60 cm ahead. Close to a wall or a window the lamp was inside of it, and it was dark.
#[test]
fn a_flashlight_stays_on_this_side_of_a_wall() {
    for wall in [0.35, 0.5, 0.8, 3.0] {
        let (mut world, eye) = room(wall);
        let space = world.derived::<Space>();
        let (mut scene, at) = (empty(), Vec3::new(0.12, -0.12, -0.6));
        Flashlight::default().show(1, (&world, Some(&space)), &eye, (at, -Vec3::Z), &mut scene);
        let lamp = scene.lights[0].at;
        let off = wall as f32 + lamp.z;
        assert!(off > 0.2, "the lamp is {off} m before a wall {wall} m away");
        assert!(wall < 1.0 || lamp.distance(at) < 0.001, "nothing is in its way, but it moved to {lamp:?}");
        assert!(scene.lights[0].strength > 1000.0, "it dims before a wall");
    }
}

#[test]
fn our_own_beam_does_not_light_the_fog_we_look_through() {
    let (world, eye) = room(20.0);
    let (mut scene, flashlight) = (empty(), Flashlight::default());
    flashlight.show(1, (&world, None), &eye, (Vec3::ZERO, -Vec3::Z), &mut scene);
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
