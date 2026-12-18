//! Everything that `trust.toml` promises about birds.

use das_birds::{Bird, Birds, Flocks, Sky, Wings};
use das_math::{DVec3, Quat, Vec3, sin};
use das_model::Model;

const TICK: f32 = 1.0 / 60.0;
const EVERYWHERE: Birds = Birds { often: 1.0, ..Birds::START };

/// Hills up to 40 m high, and a sea without ground beyond 2 km.
fn hills(at: DVec3) -> Option<(DVec3, Vec3)> {
    let high = 40.0 * sin(at.x as f32 * 0.02) * sin(at.z as f32 * 0.017);
    (at.length() < 2000.0).then(|| (DVec3::new(at.x, f64::from(high), at.z), Vec3::Y))
}

fn sky(now: f64) -> Sky {
    Sky { place: 3, eye: DVec3::new(10.0, 5.0, -20.0), now, seconds: TICK, sleep: 0.0 }
}

/// Looks at them 60 times a second from one time to another, once all are there.
fn watch(flocks: &mut Flocks, from: f64, to: f64) -> Vec<Vec<Bird>> {
    (0..300).for_each(|_| _ = flocks.show(&EVERYWHERE, &Sky { seconds: 0.0, ..sky(from) }, hills));
    let count = ((to - from) * 60.0) as u32;
    (0..=count).map(|i| flocks.show(&EVERYWHERE, &sky(from + f64::from(i) / 60.0), hills)).collect()
}

#[test]
fn whoever_arrives_does_not_wait_for_the_birds() {
    let asked = std::cell::Cell::new(0);
    let ground = |at: DVec3| {
        asked.set(asked.get() + 1);
        hills(at)
    };
    let (mut flocks, mut most, mut counts) = (Flocks::default(), 0, Vec::new());
    for i in 0..300 {
        asked.set(0);
        counts.push(flocks.show(&EVERYWHERE, &sky(f64::from(i) / 60.0), ground).len());
        most = most.max(asked.get());
    }
    let (all, soon) = (counts[299], counts[90]);
    println!("{most} questions in one picture, {soon} of {all} birds after 1.5 s");
    // One flock, and no more.
    assert!(most < 110, "the ground was asked {most} times in one picture");
    assert!(all > 100 && soon * 2 > all, "{soon} of {all} birds after 1.5 s");
}

#[test]
fn everybody_sees_the_same_birds() {
    let one = watch(&mut Flocks::default(), 100.0, 140.0).pop().unwrap();
    let two = watch(&mut Flocks::default(), 130.0, 140.0).pop().unwrap();
    assert!(one.len() > 100, "{} birds", one.len());
    assert_eq!(one.len(), two.len());
    for (one, two) in one.iter().zip(&two) {
        assert_eq!(one.id, two.id);
        assert!(one.at.distance(two.at) < 0.01, "{:?} and {:?}", one.at, two.at);
    }
    let mut ids: Vec<u64> = one.iter().map(|bird| bird.id).collect();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), one.len(), "each has a number of its own");
}

#[test]
fn they_fly_forward_and_stay_out_of_hills() {
    let seen = watch(&mut Flocks::default(), 0.0, 120.0);
    let (mut lowest, mut fastest, mut flew) = (f64::MAX, 0.0_f64, 0);
    for pair in seen.windows(2) {
        for (before, after) in pair[0].iter().zip(&pair[1]) {
            let way = after.at - before.at;
            fastest = fastest.max(way.length() * 60.0);
            if after.folded > 0.0 {
                continue;
            }
            let over = after.at.y - hills(after.at).unwrap().0.y;
            lowest = lowest.min(over);
            if way.length() * 60.0 > 3.0 {
                flew += 1;
                let ahead = way.narrow().direction_or(Vec3::ZERO).dot(after.turn.forward());
                assert!(ahead > 0.9, "a bird flies sideways: {ahead}");
            }
        }
    }
    println!("{flew} looks, at least {lowest:.1} m over the ground, at most {fastest:.1} m/s");
    assert!(flew > 100_000);
    assert!(lowest > -0.3, "a bird was {lowest} m over the ground");
    assert!(fastest < 40.0, "a bird flew at {fastest} m/s");
}

#[test]
fn they_land_and_sit_where_the_ground_is() {
    let seen = watch(&mut Flocks::default(), 0.0, 130.0);
    let sat = seen.iter().flatten().filter(|bird| bird.folded == 1.0);
    let off = sat.map(|bird| (bird.at.y - hills(bird.at).unwrap().0.y).abs()).collect::<Vec<_>>();
    let all: usize = seen.iter().map(Vec::len).sum();
    let share = off.len() as f32 / all as f32;
    println!("{share:.2} of the time on the ground");
    assert!(share > 0.1 && share < 0.5, "{share} of the time on the ground");
    assert!(off.iter().all(|off| *off < 0.02), "one sits in the air or in the ground");
    // At night all of them do.
    let mut flocks = Flocks::default();
    let mut last = Vec::new();
    for i in 0..1800 {
        last = flocks.show(&EVERYWHERE, &Sky { sleep: 1.0, ..sky(f64::from(i) / 60.0) }, hills);
    }
    assert!(last.iter().all(|bird| bird.folded == 1.0 && bird.pecks == 0.0), "one is awake at night");
}

#[test]
fn they_take_off_when_somebody_comes() {
    let mut flocks = Flocks::default();
    let night = |i: u32| Sky { sleep: 1.0, ..sky(f64::from(i) / 60.0) };
    let mut birds = Vec::new();
    for i in 0..1800 {
        birds = flocks.show(&EVERYWHERE, &night(i), hills);
    }
    let there = birds[0].at;
    let near = |bird: &&Bird| bird.at.distance(there) < 15.0;
    let ids: Vec<u64> = birds.iter().filter(near).map(|bird| bird.id).collect();
    let mut left = 0;
    for i in 1800..2100 {
        flocks.scare(there, 25.0);
        birds = flocks.show(&EVERYWHERE, &night(i), hills);
        left += flocks.left().len();
    }
    assert_eq!(left, 1, "one flock takes off, and once");
    let up = birds.iter().filter(|bird| ids.contains(&bird.id));
    assert!(up.clone().count() > 5);
    assert!(up.clone().all(|bird| bird.folded == 0.0 && bird.at.y - hills(bird.at).unwrap().0.y > 8.0));
    assert!(birds.iter().any(|bird| bird.folded == 1.0), "those far away sleep on");
    for i in 2100..4800 {
        birds = flocks.show(&EVERYWHERE, &night(i), hills);
    }
    assert!(birds.iter().all(|bird| bird.folded == 1.0), "they come back when it is quiet");
}

const BIRD: &str = "
paint coat 0.1 0.1 0.1
bone body at 0 0.15 0
bone head in body at 0 0.2 -0.1
bone tail in body at 0 0.15 0.1
both bone wing in body at 0.04 0.17 0
both bone tip in wing at 0.22 0.17 0
ball body coat at 0 0.15 0 size 0.1 0.1 0.2
";

#[test]
fn wings_beat_in_the_air_and_fold_on_the_ground() {
    let wings = Wings::new(&Model::read(BIRD).unwrap()).unwrap();
    let flying = Bird {
        id: 1,
        at: DVec3::ZERO,
        turn: Quat::NONE,
        stroke: std::f32::consts::FRAC_PI_2,
        effort: 1.0,
        folded: 0.0,
        pecks: 0.0,
    };
    // Where the ends of the wings are, which are 0.42 m to the side in the model.
    let model = Model::read(BIRD).unwrap();
    let ends = |bird: &Bird| {
        let pose = wings.pose(bird);
        [("tip.r", 0.42), ("tip.l", -0.42)].map(|(name, x)| {
            let (turn, shift) = pose[model.bone(name).unwrap()];
            turn.turn(Vec3::new(x, 0.17, 0.0)) + shift
        })
    };
    let [right, left] = ends(&flying);
    assert!(right.y > 0.35 && left.y > 0.35, "both go up: {right:?} {left:?}");
    let [right, left] = ends(&Bird { stroke: -std::f32::consts::FRAC_PI_2, ..flying });
    assert!(right.y < 0.05 && left.y < 0.05, "both go down: {right:?} {left:?}");
    let [right, left] = ends(&Bird { folded: 1.0, effort: 0.0, ..flying });
    assert!(right.x < 0.16 && left.x > -0.16, "both are at its sides: {right:?} {left:?}");
}

#[test]
fn a_model_without_wings_says_so() {
    let model = Model::read(&BIRD.replace("both bone tip", "both bone hand")).unwrap();
    assert!(Wings::new(&model).err().unwrap().contains("a bird needs a bone tip.r"));
}

#[test]
fn strange_numbers_give_no_birds() {
    let mut flocks = Flocks::default();
    flocks.scare(DVec3::X * f64::NAN, 5.0);
    assert!(flocks.show(&Birds { square: 0.0, ..EVERYWHERE }, &sky(0.0), hills).is_empty());
    assert!(flocks.show(&EVERYWHERE, &sky(f64::NAN), hills).is_empty());
    assert!(flocks.show(&EVERYWHERE, &Sky { eye: DVec3::X * f64::INFINITY, ..sky(0.0) }, hills).is_empty());
    let birds = flocks.show(&EVERYWHERE, &Sky { seconds: f32::NAN, ..sky(1e9) }, hills);
    assert!(!birds.is_empty() && birds.iter().all(|bird| bird.at.is_finite() && bird.turn.w.is_finite()));
}
