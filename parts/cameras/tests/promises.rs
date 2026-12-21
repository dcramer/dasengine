//! Tests behind the promises in trust.toml.

use das_cameras::{Director, Follow, Seen, Shake};
use das_entity::{Entity, World};
use das_math::{DVec3, Quat, Vec3};
use das_physics::{Collider, Form, Space, What, layer};
use das_place::{Place, Spot};

struct Scene {
    world: World,
    ship: Entity,
}

impl Scene {
    /// A corridor 1.6 metres wide, with a crate in it, in a tilted ship.
    fn new() -> Self {
        let mut world = World::new();
        world.register::<Spot>();
        world.register::<Place>();
        das_physics::register(&mut world);
        let spot =
            Spot { at: DVec3::new(5e6, 0.0, 0.0), turn: Quat::around(Vec3::X, 0.7), ..Spot::default() };
        let ship = world.spawn((spot, Place::default()));
        for (at, size) in [
            ([-0.9, 1.5, 0.0], [0.2, 3.0, 30.0]),
            ([0.9, 1.5, 0.0], [0.2, 3.0, 30.0]),
            ([0.0, -0.1, 0.0], [4.0, 0.2, 30.0]),
            ([0.0, 2.7, 0.0], [4.0, 0.2, 30.0]),
            ([0.0, 1.0, 2.5], [0.7, 2.0, 0.7]),
        ] {
            world.spawn((
                Spot { at: Vec3::from_array(at).wide(), place: ship, ..Spot::default() },
                Collider { size: Vec3::from_array(size), ..Collider::default() },
            ));
        }
        world.refresh_all();
        Self { world, ship }
    }

    fn eyes(&self, z: f64, left: f32, up: f32) -> Spot {
        let turn = Quat::around(Vec3::Y, left) * Quat::around(Vec3::X, up);
        Spot { at: DVec3::new(0.0, 1.65, z), turn, place: self.ship }
    }
}

#[test]
fn it_is_never_in_a_wall_or_behind_one() {
    let scene = Scene::new();
    let mut follow = Follow::default();
    let (mut close, mut far) = (0, 0);
    let space = scene.world.derived_before::<Space>().unwrap();
    for i in 0..720 {
        let eyes = scene.eyes(0.0, i as f32 * 0.0349, (i % 7) as f32 * 0.3 - 0.9);
        // Asked before the step as well, because a turn shows before the next picture is worked out.
        let spot = follow.spot(&scene.world, &eyes, Entity::NONE);
        follow.step(&scene.world, &eyes, Entity::NONE, 0.016);
        let what = What::layers(layer::SOLID);
        assert!(
            space.touching(&scene.world, Form::ball(0.15), &spot, 0.0, what).is_empty(),
            "in a wall at {i}"
        );
        let way = (spot.at - eyes.at).narrow();
        assert!(
            way.length() < 0.01 || space.is_clear(&scene.world, &eyes, way, what, &[]),
            "behind one at {i}"
        );
        // One that had time to go back as far as it can.
        let rested = Follow::default().spot(&scene.world, &eyes, Entity::NONE);
        let length = (rested.at - eyes.at).length();
        assert!(f64::from(way.length()) <= length + 1e-3);
        close += u32::from(length < 1.0);
        far += u32::from(length > 1.8);
    }
    assert!(close > 50 && far > 20, "walls push it in, and along the corridor it is free: {close}, {far}");
}

#[test]
fn it_comes_in_at_once_and_goes_back_slowly() {
    let scene = Scene::new();
    let mut follow = Follow { offset: Vec3::new(0.0, 0.0, 2.8), ..Follow::default() };
    let far = |follow: &Follow, z| {
        let eyes = scene.eyes(z, 0.0, 0.0);
        (follow.spot(&scene.world, &eyes, Entity::NONE).at - eyes.at).length() as f32
    };
    follow.step(&scene.world, &scene.eyes(-5.0, 0.0, 0.0), Entity::NONE, 0.016);
    assert!((far(&follow, -5.0) - 2.8).abs() < 1e-3);
    // The crate is right behind now.
    let near = far(&follow, 1.0);
    assert!(near < 1.0, "{near}");
    follow.step(&scene.world, &scene.eyes(1.0, 0.0, 0.0), Entity::NONE, 0.016);
    let mut last = far(&follow, -5.0);
    assert!(last < 1.1, "it does not jump back: {last}");
    for _ in 0..120 {
        follow.step(&scene.world, &scene.eyes(-5.0, 0.0, 0.0), Entity::NONE, 0.016);
        let now = far(&follow, -5.0);
        assert!(now >= last && now - last < 0.12);
        last = now;
    }
    assert!(last > 2.75, "{last}");
}

#[test]
fn it_follows_a_turning_ship_a_little_late() {
    let scene = Scene::new();
    let angle = |a: Quat, b: Quat| a.forward().dot(b.forward()).clamp(-1.0, 1.0);
    let mut late = Follow { late: 0.2, ..Follow::default() };
    let mut quick = Follow::default();
    late.step(&scene.world, &scene.eyes(-5.0, 0.0, 0.0), Entity::NONE, 0.016);
    let eyes = scene.eyes(-5.0, 1.0, 0.0);
    late.step(&scene.world, &eyes, Entity::NONE, 0.016);
    quick.step(&scene.world, &eyes, Entity::NONE, 0.016);
    let turn = |follow: &Follow| follow.spot(&scene.world, &eyes, Entity::NONE).turn;
    assert!(angle(turn(&late), eyes.turn) < 0.75 && angle(turn(&quick), eyes.turn) > 0.9999);
    for _ in 0..90 {
        late.step(&scene.world, &eyes, Entity::NONE, 0.016);
    }
    assert!(angle(turn(&late), eyes.turn) > 0.999);
    // Out of the ship, which is tilted. Seen from outside, the picture does not turn.
    let outside = Spot { place: Entity::NONE, turn: Quat::around(Vec3::X, 0.7) * eyes.turn, ..eyes };
    late.step(&scene.world, &outside, Entity::NONE, 0.016);
    let turn = late.spot(&scene.world, &outside, Entity::NONE).turn;
    assert!(angle(turn, outside.turn) > 0.999, "it swings around at the door");
}

#[test]
fn a_shake_ends() {
    let mut shake = Shake::default();
    let much = |shake: &Shake| shake.turn(1.0).forward().distance(Quat::NONE.forward());
    assert_eq!(much(&shake), 0.0);
    shake.add(0.8);
    let mut most = 0.0_f32;
    for _ in 0..30 {
        shake.step(0.016);
        most = most.max(much(&shake));
        assert_eq!(shake.turn(0.0), Quat::NONE, "it can be turned off");
    }
    assert!(most > 0.01 && most < 0.1, "{most}");
    for _ in 0..60 {
        shake.step(0.016);
    }
    assert_eq!(much(&shake), 0.0);
}

#[test]
fn strange_numbers_are_no_problem() {
    let scene = Scene::new();
    let eyes = scene.eyes(0.0, 0.0, 0.0);
    for offset in [Vec3::ZERO, Vec3::new(f32::NAN, 0.0, 1.0)] {
        let mut follow = Follow { offset, late: -1.0, returns: 0.0, ..Follow::default() };
        for seconds in [0.0, -1.0, f32::NAN, 1e9] {
            follow.step(&scene.world, &eyes, Entity::NONE, seconds);
        }
        assert!(offset != Vec3::ZERO || follow.spot(&scene.world, &eyes, Entity::NONE).at == eyes.at);
    }
    let mut shake = Shake::default();
    shake.add(f32::NAN);
    shake.step(f32::INFINITY);
    assert_eq!(shake.turn(1.0), Quat::NONE);
}

#[test]
fn over_a_shoulder_it_takes_the_side_that_has_room() {
    let scene = Scene::new();
    // Close to the wall on the right.
    let eyes = Spot { at: DVec3::new(0.62, 1.65, -8.0), ..scene.eyes(0.0, 0.0, 0.0) };
    let offset = Vec3::new(0.6, 0.2, 2.4);
    let mut far = [false, true].map(|swaps| {
        let mut follow = Follow { offset, swaps, room: 0.1, ..Follow::default() };
        (0..300).for_each(|_| follow.step(&scene.world, &eyes, Entity::NONE, 0.016));
        let first = follow.spot(&scene.world, &eyes, Entity::NONE);
        (0..300).for_each(|_| follow.step(&scene.world, &eyes, Entity::NONE, 0.016));
        let second = follow.spot(&scene.world, &eyes, Entity::NONE);
        assert!((first.at - second.at).length() < 0.01, "it stays there");
        (first.at - eyes.at).length()
    });
    println!("{far:?} m away");
    far[0] += 1.0;
    assert!(far[1] > far[0], "{far:?}");
}

fn seen(who: u32, side: u32, eyes: Spot) -> Seen {
    Seen { who: format!("e{who}").parse().unwrap(), side, eyes, busy: 0.0 }
}

#[test]
fn a_director_finds_the_fight_and_stays_with_it() {
    let scene = Scene::new();
    let mut director = Director::default();
    // Two who are alone, and two opponents close to each other.
    let mut all = vec![
        seen(10, 0, scene.eyes(14.0, 0.0, 0.0)),
        seen(11, 0, scene.eyes(-4.0, 0.0, 0.0)),
        seen(12, 1, scene.eyes(-7.0, 3.1, 0.0)),
    ];
    assert!(director.step(&scene.world, &all, 0.016));
    let first = director.who().unwrap();
    assert!(first != all[0].who, "it shows somebody who is alone");
    assert!(director.spot(&scene.world, &all).unwrap().at.distance(all[1].eyes.at) < 6.0);
    // Something else begins at once, and it is not torn away. It goes there when the time has come.
    all[0].busy = 1.0;
    all[1].eyes = scene.eyes(5.0, 0.0, 0.0);
    all[2].eyes = scene.eyes(-13.0, 0.0, 0.0);
    let mut waited = 0.0;
    while !director.step(&scene.world, &all, 0.1) {
        waited += 0.1;
        assert!(waited < 20.0, "it never leaves");
    }
    assert!((3.5..5.0).contains(&waited), "it left after {waited} seconds");
    assert_eq!(director.who(), Some(all[0].who));
    // Between two who are alike it does not go to and fro.
    all[1].busy = 1.0;
    let cuts = (0..600).filter(|i| {
        all[1].busy = 0.95 + 0.05 * (i % 2) as f32;
        director.step(&scene.world, &all, 0.1)
    });
    assert!((1..=6).contains(&cuts.count()), "one cut in 10 to 60 seconds");
    // Whoever is gone is left at once, and an empty world is no problem.
    let who = director.who().unwrap();
    all.retain(|seen| seen.who != who);
    assert!(director.step(&scene.world, &all, 0.016));
    director.step(&scene.world, &[], f32::NAN);
    assert!(director.who().is_none() && director.spot(&scene.world, &[]).is_none());
}

#[test]
fn a_fight_behind_a_wall_is_none() {
    let scene = Scene::new();
    // Three metres apart with a wall between them, and eight metres apart with none.
    let mut outside = scene.eyes(-10.0, 0.0, 0.0);
    outside.at.x = 3.0;
    let all = [
        seen(10, 0, scene.eyes(-10.0, 0.0, 0.0)),
        seen(11, 1, outside),
        seen(12, 0, scene.eyes(6.0, 0.0, 0.0)),
        seen(13, 1, scene.eyes(14.0, 0.0, 0.0)),
    ];
    let mut director = Director::default();
    director.near = 12.0;
    director.step(&scene.world, &all, 0.016);
    assert!(director.who() == Some(all[2].who) || director.who() == Some(all[3].who), "{:?}", director.who());
}
