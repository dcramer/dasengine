//! Birds as the rules know them: in the same places as everybody sees them, afraid for everybody, and gone once they fell.

use das_birds::{Birds, Downed, Flocks, Flushed, Sky, Wild, asleep, register};
use das_entity::{Entity, World};
use das_math::{DVec3, Vec3, sin};
use das_place::{Place, Spot};

const KIND: Birds = Birds { often: 1.0, ..Birds::START };
const TICK: f32 = 1.0 / 60.0;

fn hills(at: DVec3) -> Option<(DVec3, Vec3)> {
    let high = 40.0 * sin(at.x as f32 * 0.02) * sin(at.z as f32 * 0.017);
    Some((DVec3::new(at.x, f64::from(high), at.z), Vec3::Y))
}

fn world() -> (World, Entity) {
    let mut world = World::new();
    register(&mut world);
    let gravity = Vec3::Y * -9.8;
    let place = world.spawn((Spot::default(), Place { gravity, ..Place::default() }));
    (world, place)
}

fn wild(place: Entity, now: f64, sleep: f32) -> Wild<'static> {
    Wild { place, kind: &KIND, now, sleep, ground: &hills }
}

fn sky(place: Entity, now: f64, sleep: f32) -> Sky {
    Sky { place: place.to_bits(), eye: DVec3::new(10.0, 5.0, -20.0), now, seconds: TICK, sleep }
}

#[test]
fn the_rules_know_where_everybody_sees_them() {
    let (mut world, place) = world();
    let (mut first, mut second) = (Flocks::default(), Flocks::default());
    let mut compared = 0;
    let mut in_fear = 0;
    for tick in 0..3600 {
        let now = 500.0 + f64::from(tick) / 60.0;
        let wild = wild(place, now, 1.0);
        if tick == 1500 {
            let there = wild.near(&world, DVec3::new(10.0, 5.0, -20.0), 300.0)[0].at;
            wild.startle(&mut world, there, 60.0);
        }
        wild.live(&mut world, &[], TICK);
        first.follow(&world, place);
        let seen = first.show(&KIND, &sky(place, now, 1.0), hills);
        // One comes when they are in the air already.
        let late = (tick > 1700).then(|| {
            second.follow(&world, place);
            second.show(&KIND, &sky(place, now, 1.0), hills)
        });
        if tick < 1200 || tick % 100 != 0 {
            continue;
        }
        let known = wild.near(&world, DVec3::new(10.0, 5.0, -20.0), 250.0);
        assert!(known.len() > 50, "{} birds", known.len());
        in_fear += known.iter().filter(|bird| bird.folded < 0.5).count();
        for bird in known {
            let sees = |all: &[das_birds::Bird]| all.iter().find(|other| other.id == bird.id).unwrap().at;
            let far = sees(&seen).distance(bird.at);
            assert!(far < 0.05, "after {tick} ticks one is {far} m from where somebody sees it");
            if let Some(late) = late.as_ref().filter(|_| tick > 1700 + 1200) {
                assert!(sees(late).distance(bird.at) < 0.05, "or from where somebody else does");
            }
            compared += 1;
        }
    }
    assert!(compared > 1000 && in_fear > 50, "{compared}, {in_fear} in the air");
    assert_eq!(world.view::<&Flushed>().count(), 0, "they are calm again, and nothing is left of it");
}

#[test]
fn who_is_hit_falls_and_is_gone_for_everybody() {
    let (mut world, place) = world();
    let mut flocks = Flocks::default();
    let now = 520.0;
    let wild_now = wild(place, now, 0.0);
    let bird = wild_now
        .near(&world, DVec3::new(10.0, 5.0, -20.0), 250.0)
        .into_iter()
        .find(|bird| bird.folded == 0.0);
    let bird = bird.expect("one flies");
    // A stone passes 40 cm beside it, and one 10 cm beside it.
    let way = bird.turn.right() * 4.0;
    let from = bird.at - (way * 0.5).wide() + (bird.turn.up() * 0.4).wide();
    assert_eq!(wild_now.hit(&world, from, way, 0.1).map(|hit| hit.id == bird.id), None, "0.4 m is a miss");
    let from = bird.at - (way * 0.5).wide() + (bird.turn.up() * 0.1).wide();
    let hit = wild_now.hit(&world, from, way, 0.1).expect("0.1 m is a hit");
    assert_eq!(hit.id, bird.id);
    assert!(
        wild_now.hit(&world, bird.at + DVec3::new(0.0, 500.0, 0.0), way, 0.1).is_none(),
        "nothing is up there"
    );
    let body = wild_now.fell(&mut world, &hit, Vec3::X);
    assert!(
        wild_now.hit(&world, from, way, 0.1).is_none_or(|other| other.id != bird.id),
        "it is not hit twice"
    );
    for tick in 0..600 {
        wild(place, now + f64::from(tick) / 60.0, 0.0).live(&mut world, &[], TICK);
    }
    let (spot, fallen) = (*world.get::<Spot>(body).unwrap(), *world.get::<Downed>(body).unwrap());
    assert!(
        fallen.lies && (spot.at.y - hills(spot.at).unwrap().0.y).abs() < 0.1,
        "it lies on the ground: {spot:?}"
    );
    flocks.follow(&world, place);
    let seen = flocks.show(&KIND, &sky(place, now + 10.0, 0.0), hills);
    assert!(seen.len() > 50 && seen.iter().all(|other| other.id != bird.id), "it still flies");
    // While somebody is there it goes on lying there. Later its flock has another.
    wild(place, now + 400.0, 0.0).live(&mut world, &[spot.at], TICK);
    assert!(world.is_alive(body));
    wild(place, now + 400.0, 0.0).live(&mut world, &[], TICK);
    assert!(!world.is_alive(body));
}

#[test]
fn nobody_asks_the_rules_too_much() {
    let (mut world, place) = world();
    let wild = wild(place, 1.0, 0.5);
    let nowhere = DVec3::new(f64::NAN, 0.0, 0.0);
    wild.startle(&mut world, nowhere, 5.0);
    wild.startle(&mut world, DVec3::ZERO, f32::INFINITY);
    assert!(wild.hit(&world, nowhere, Vec3::X, 0.1).is_none());
    assert!(wild.hit(&world, DVec3::ZERO, Vec3::X * f32::NAN, 0.1).is_none());
    assert!(wild.near(&world, nowhere, 5.0).is_empty());
    assert_eq!(world.view::<&Flushed>().count(), 0);
    assert_eq!([asleep(1.0), asleep(-1.0), asleep(f32::NAN)], [0.0, 1.0, 0.0]);
}
