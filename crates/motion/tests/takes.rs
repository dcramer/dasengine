//! Takes: movement that was recorded or made in another program.

use das_asset::{Bone, PER_SECOND, Take, small_turn};
use das_math::{Quat, Random, Vec3, sin};
use das_motion::{Player, Pose, Rig};
use std::{hint::black_box, time::Instant};

/// A chain of bones that all hang on each other, and some takes in which they swing.
fn chain(bones: usize) -> (Rig, Vec<Take>) {
    let bone = |i: usize| Bone {
        name: i.to_string(),
        parent: i.checked_sub(1),
        at: Vec3::new(0.0, 1.0 + i as f32 * 0.1, 0.0),
    };
    let rig = Rig::of(&(0..bones).map(bone).collect::<Vec<_>>());
    let take = |name: &str, seconds: f32, swing: f32, pace: f32| {
        let moments = (seconds * PER_SECOND) as usize + 1;
        let turn = |bone: usize, m: usize| {
            let round = m as f32 / (moments - 1) as f32 * std::f32::consts::TAU;
            small_turn(Quat::around(Vec3::X, swing * sin(round + bone as f32)))
        };
        let shift = (0..moments).map(|m| Vec3::new(0.0, 0.05 * sin(m as f32), 0.0)).collect();
        Take {
            name: name.to_owned(),
            moments,
            pace,
            turns: (0..bones).map(|bone| (0..moments).map(|m| turn(bone, m)).collect()).collect(),
            shifts: vec![(0, shift)],
        }
    };
    let takes = vec![
        take("rest", 2.0, 0.05, 0.0),
        take("walk", 1.0, 0.3, 1.5),
        take("run", 0.6, 0.6, 4.5),
        take("hit", 0.5, 1.0, 0.0),
    ];
    (rig, takes)
}

fn lengths(rig: &Rig, pose: &Pose) -> Vec<f32> {
    (1..rig.len()).map(|bone| pose.at[bone].distance(pose.at[bone - 1])).collect()
}

/// The fastest that any bone gets from one picture to the next, in metres.
fn largest_step(from: &Pose, to: &Pose) -> f32 {
    from.at.iter().zip(&to.at).map(|(a, b)| a.distance(*b)).fold(0.0, f32::max)
}

#[test]
fn a_take_is_shown_as_it_was_recorded() {
    let (rig, takes) = chain(4);
    let mut player = Player::default();
    player.play(1, true);
    for _ in 0..45 {
        player.step(&rig, &takes, 1.0 / 60.0);
    }
    // 45 pictures at 60 a second are moment 22.5. Halfway between two moments is halfway between their turns.
    let pose = player.step(&rig, &takes, 0.0);
    let turn = |m: f32| 0.3 * sin(m / 30.0 * std::f32::consts::TAU);
    let expected = Quat::around(Vec3::X, (turn(22.0) + turn(23.0)) / 2.0);
    assert!(pose.turn[0].angle_to(expected) < 1e-3, "{:?} should be {expected:?}", pose.turn[0]);
    // The next bone hangs on it and is turned with it.
    let next = pose.at[0] + pose.turn[0].turn(Vec3::new(0.0, 0.1, 0.0));
    assert!(pose.at[1].distance(next) < 1e-5);
}

#[test]
fn one_movement_flows_into_the_next() {
    let (rig, takes) = chain(8);
    let long = lengths(&rig, &Pose::rest(&rig));
    let mut random = Random::new(4);
    let (mut own, mut most) = (0.0_f32, 0.0_f32);
    for take in 0..takes.len() {
        let mut player = Player::default();
        player.play(take, true);
        let mut before = player.step(&rig, &takes, 1.0 / 60.0);
        for _ in 0..240 {
            let pose = player.step(&rig, &takes, 1.0 / 60.0);
            own = own.max(largest_step(&before, &pose));
            before = pose;
        }
    }
    let mut player = Player::default();
    player.play(0, true);
    let mut before = player.step(&rig, &takes, 1.0 / 60.0);
    for _ in 0..3000 {
        if random.chance(0.05) {
            player.start(random.below(4) as usize, random.chance(0.7));
        }
        let pose = player.step(&rig, &takes, 1.0 / 60.0);
        most = most.max(largest_step(&before, &pose));
        for (now, long) in lengths(&rig, &pose).iter().zip(&long) {
            assert!((now - long).abs() < 1e-4, "a bone of {long} m is {now} m long");
        }
        before = pose;
    }
    println!("{:.1} cm in a picture at most, and {:.1} cm within one movement", most * 100.0, own * 100.0);
    assert!(most < own * 1.7, "it jumps {most} m, but moves {own} m on its own");
}

#[test]
fn a_new_movement_is_reached_soon() {
    let (rig, takes) = chain(6);
    let mut player = Player::default();
    player.play(2, true);
    for _ in 0..50 {
        player.step(&rig, &takes, 1.0 / 60.0);
    }
    player.play(3, false);
    let mut pose = Pose::rest(&rig);
    for _ in 0..60 {
        pose = player.step(&rig, &takes, 1.0 / 60.0);
    }
    assert!(player.ended(), "it takes half a second and does not loop");
    let end = Pose::of_take(&rig, &takes[3], takes[3].seconds());
    let off = largest_step(&pose, &end);
    assert!(off < 0.01, "after a second it is still {off} m off");
}

#[test]
fn feet_keep_the_pace_of_the_body() {
    let (_, takes) = chain(2);
    let mut player = Player::default();
    let walks = [1, 2];
    let mut changes = 0;
    let mut last = None;
    for pace in [1.0, 2.0, 2.5, 2.7, 2.5, 2.7, 2.5, 4.0, 6.0] {
        player.walk(&takes, &walks, pace);
        let take = player.take().unwrap();
        let shown = takes[take].pace * player.speed;
        assert!((shown - pace).abs() < 1e-4, "the feet go {shown} m/s and the body {pace}");
        changes += u32::from(last.is_some_and(|last| last != take));
        last = Some(take);
    }
    assert_eq!(changes, 1, "between two walks it must not go back and forth");
    // Halfway through a step it is halfway through the step of the other walk.
    let mut player = Player::default();
    player.walk(&takes, &walks, 1.5);
    player.at = takes[1].seconds() * 0.4;
    player.walk(&takes, &walks, 5.0);
    assert!((player.at / takes[2].seconds() - 0.4).abs() < 1e-4);
}

#[test]
fn strange_takes_do_no_harm() {
    let (rig, takes) = chain(3);
    let empty = Take::default();
    let bad = [f32::NAN, f32::INFINITY, -1.0, 1e30, 0.0];
    for speed in bad {
        for seconds in bad {
            let mut player = Player::default();
            player.play(1, true);
            player.speed = speed;
            let pose = player.step(&rig, &takes, seconds);
            assert!(pose.at.iter().all(|at| at.is_finite()), "speed {speed}, {seconds} s: {:?}", pose.at);
            player.walk(&takes, &[0, 1, 9], speed);
            player.step(&rig, &takes, 0.01);
        }
    }
    let pose = Pose::of_take(&rig, &empty, 3.0);
    assert_eq!(pose, Pose::rest(&rig), "a take that says nothing leaves a body at rest");
    let mut player = Player::default();
    player.play(77, true);
    player.step(&rig, &takes, 0.1);
}

#[test]
#[ignore = "measures time, run by cargo das check"]
fn budget_200_recorded_people() {
    let (rig, takes) = chain(60);
    let mut players = vec![Player::default(); 200];
    for (i, player) in players.iter_mut().enumerate() {
        player.play(i % 4, true);
        player.at = i as f32 * 0.003;
    }
    let mut times = Vec::new();
    for picture in 0..200 {
        let start = Instant::now();
        for (i, player) in players.iter_mut().enumerate() {
            if (picture + i) % 30 == 0 {
                player.start((picture + i) % 4, true);
            }
            black_box(player.step(&rig, &takes, 1.0 / 60.0));
        }
        times.push(start.elapsed().as_secs_f64() * 1000.0);
    }
    times.sort_by(f64::total_cmp);
    println!("200 people of 60 bones: {:.2} ms", times[100]);
    assert!(times[100] < 4.0, "{:.2} ms", times[100]);
}
