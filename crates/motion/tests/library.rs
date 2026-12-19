//! Choosing among many recordings. The recordings here are made by formula: hips and two feet that step.

use das_asset::{Bone, PER_SECOND, Take, small_turn};
use das_math::{Quat, Random, Vec3, cos, sin};
use das_motion::{Chooser, Library, Moment, Pose, Rig, Wanted};
use std::{f32::consts::TAU, hint::black_box, time::Instant};

const FEET: [usize; 2] = [1, 2];

fn rig() -> Rig {
    Rig::of(&rig_bones())
}

fn rig_bones() -> Vec<Bone> {
    let bone = |name: &str, parent, at| Bone { name: name.to_owned(), parent, at };
    vec![
        bone("hips", None, Vec3::new(0.0, 1.0, 0.0)),
        bone("foot.r", Some(0), Vec3::new(0.12, 0.1, 0.0)),
        bone("foot.l", Some(0), Vec3::new(-0.12, 0.1, 0.0)),
    ]
}

/// `way` gives the speed, seen from the body, and how many radians it turns in a second.
fn take(name: &str, seconds: f32, way: impl Fn(f32) -> (Vec3, f32)) -> Take {
    let moments = (seconds * PER_SECOND) as usize + 1;
    let (mut at, mut yaw, mut step) = (Vec3::ZERO, 0.0_f32, 0.0_f32);
    let (mut turns, mut hips, mut feet) = (Vec::new(), Vec::new(), [Vec::new(), Vec::new()]);
    for m in 0..moments {
        let (speed, turning) = way(m as f32 / PER_SECOND);
        let turn = Quat::around(Vec3::Y, yaw);
        // Real hips turn with each step.
        let sway = 0.1 * sin(step * TAU) * speed.length().min(1.0);
        turns.push(small_turn(turn * Quat::around(Vec3::Y, sway)));
        hips.push(at + Vec3::Y * (0.02 * cos(step * 2.0 * TAU)));
        for (side, foot) in feet.iter_mut().enumerate() {
            let round = (step + side as f32 * 0.5) * TAU;
            foot.push(
                speed * (0.22 * sin(round)) + Vec3::Y * (0.1 * cos(round).max(0.0) * speed.length().min(1.0)),
            );
        }
        at += turn.turn(speed) * (1.0 / PER_SECOND);
        yaw += turning / PER_SECOND;
        // Whole steps fit into each loop.
        let quick = if speed.length() > 3.0 { 1.5 } else { 1.25 };
        step += if speed.length() > 0.05 { quick / PER_SECOND } else { 0.0 };
    }
    let still = vec![small_turn(Quat::NONE); moments];
    let [right, left] = feet;
    Take {
        name: name.to_owned(),
        moments,
        pace: 0.0,
        turns: vec![turns, still.clone(), still],
        shifts: vec![(0, hips), (1, right), (2, left)],
    }
}

fn takes() -> Vec<(Take, bool)> {
    let go = |x: f32, z: f32| move |_: f32| (Vec3::new(x, 0.0, z), 0.0);
    vec![
        (take("rest", 2.0, go(0.0, 0.0)), true),
        (take("walk", 3.2, go(0.0, -1.4)), true),
        (take("run", 2.0, go(0.0, -5.0)), true),
        (take("left", 3.2, go(-1.4, 0.0)), true),
        (take("right", 3.2, go(1.4, 0.0)), true),
        (take("back", 3.2, go(0.0, 1.4)), true),
        (
            take("walk around a corner", 2.5, |t| {
                (Vec3::new(0.0, 0.0, -1.4), if (0.5..1.5).contains(&t) { 1.6 } else { 0.0 })
            }),
            false,
        ),
        (take("start", 2.0, |t| (Vec3::new(0.0, 0.0, -1.4 * ((t - 0.4) * 2.0).clamp(0.0, 1.0)), 0.0)), false),
        (
            take("stop", 2.0, |t| (Vec3::new(0.0, 0.0, -1.4 * (1.0 - (t - 0.6) * 2.0).clamp(0.0, 1.0)), 0.0)),
            false,
        ),
    ]
}

fn library() -> Library {
    Library::new(&rig(), 0, 0, FEET, takes()).unwrap()
}

/// Shows a wish for some seconds, and gives the names of what was shown.
fn show(chooser: &mut Chooser, library: &Library, wanted: Wanted, seconds: f32) -> (Vec<String>, Vec<Pose>) {
    let rig = rig();
    let mut names: Vec<String> = Vec::new();
    let mut poses = Vec::new();
    for _ in 0..(seconds * 60.0) as usize {
        poses.push(chooser.step(&rig, library, &wanted, 1.0 / 60.0));
        let name = &library.takes()[chooser.now().take].name;
        if names.last() != Some(name) {
            names.push(name.clone());
        }
    }
    (names, poses)
}

const AHEAD: Vec3 = Vec3::new(0.0, 0.0, -1.0);

#[test]
fn a_body_finds_the_movement_that_goes_where_it_wants() {
    let library = library();
    let mut chooser = Chooser::default();
    for (soon, name) in [
        (Vec3::ZERO, "rest"),
        (AHEAD * 1.4, "walk"),
        (AHEAD * 5.0, "run"),
        (Vec3::X * -1.4, "left"),
        (Vec3::X * 1.4, "right"),
        (AHEAD * -1.4, "back"),
        (AHEAD * 1.4, "walk"),
        (Vec3::ZERO, "rest"),
    ] {
        // It has got the speed it wanted by now.
        let (names, _) = show(&mut chooser, &library, Wanted::new(soon, soon, AHEAD), 2.5);
        assert_eq!(names.last().map(String::as_str), Some(name), "wanted {soon:?}, and it showed {names:?}");
    }
}

/// Movements from other programs often walk on the spot, and only their speed is known.
#[test]
fn who_walks_on_the_spot_goes_where_the_standing_foot_says() {
    let on_the_spot = |name: &str, way: Vec3| {
        let mut take = take(name, 3.2, |_| (way, 0.0));
        take.pace = way.length();
        let hips = &mut take.shifts[0].1;
        hips.iter_mut().enumerate().for_each(|(m, at)| *at -= way * (m as f32 / PER_SECOND));
        (take, true)
    };
    let ways =
        [("walk", AHEAD * 1.4), ("back", AHEAD * -1.4), ("left", Vec3::X * -1.4), ("right", Vec3::X * 1.4)];
    let mut takes: Vec<_> = ways.iter().map(|(name, way)| on_the_spot(name, *way)).collect();
    takes.push((take("rest", 2.0, |_| (Vec3::ZERO, 0.0)), true));
    let library = Library::new(&rig(), 0, 0, FEET, takes).unwrap();
    let mut chooser = Chooser::default();
    for (name, soon) in ways {
        let (names, poses) = show(&mut chooser, &library, Wanted::new(soon, soon, AHEAD), 2.5);
        assert_eq!(names.last().map(String::as_str), Some(name), "wanted {soon:?}, and it showed {names:?}");
        let off = poses.iter().map(|pose| pose.at[0].along_plane(Vec3::Y).length()).fold(0.0, f32::max);
        assert!(off < 0.12, "{name} leaves its spot by {off} m");
    }
}

/// Next to a run, a slow walk is almost a rest.
#[test]
fn a_slow_walk_is_found_next_to_a_run() {
    let go = |z: f32| move |_: f32| (Vec3::new(0.0, 0.0, z), 0.0);
    // Somebody who is slow still lifts the feet.
    let slow = |name: &str, z: f32| {
        let mut take = take(name, 3.2, go(z));
        take.shifts[1..].iter_mut().flat_map(|(_, foot)| foot).for_each(|at| *at = *at * 3.0);
        (take, true)
    };
    let mut takes = vec![(take("rest", 2.0, go(0.0)), true), slow("creep", -0.5), slow("back", 0.5)];
    takes.extend([5.0, 6.0, 7.0].map(|pace| (take("run", 2.0, go(-pace)), true)));
    let library = Library::new(&rig(), 0, 0, FEET, takes).unwrap();
    let mut chooser = Chooser::default();
    for (name, soon) in
        [("creep", AHEAD * 0.5), ("rest", Vec3::ZERO), ("back", AHEAD * -0.5), ("run", AHEAD * 7.0)]
    {
        let (names, _) = show(&mut chooser, &library, Wanted::new(soon, soon, AHEAD), 2.5);
        assert_eq!(names.last().map(String::as_str), Some(name), "wanted {soon:?}, and it showed {names:?}");
    }
}

/// Whoever runs to the side turns the hips there, and looks ahead.
#[test]
fn the_chest_says_where_a_body_faces() {
    let mut bones = rig_bones();
    bones.push(Bone { name: "chest".to_owned(), parent: Some(0), at: Vec3::new(0.0, 1.4, 0.0) });
    let rig = Rig::of(&bones);
    let twisted = |name: &str, x: f32| {
        // Radians to the left.
        let twist = -1.2 * x.signum();
        let mut take = take(name, 2.0, |_| (Vec3::new(x, 0.0, 0.0), 0.0));
        let still = vec![small_turn(Quat::around(Vec3::Y, twist)); take.moments];
        take.turns[0] = still;
        take.turns.push(vec![small_turn(Quat::around(Vec3::Y, -twist)); take.moments]);
        (take, true)
    };
    let mut ahead = take("run", 2.0, |_| (AHEAD * 4.0, 0.0));
    ahead.turns.push(vec![small_turn(Quat::NONE); ahead.moments]);
    let library =
        Library::new(&rig, 0, 3, FEET, vec![(ahead, true), twisted("left", -4.0), twisted("right", 4.0)])
            .unwrap();
    for (name, soon) in [("run", AHEAD * 4.0), ("left", Vec3::X * -4.0), ("right", Vec3::X * 4.0)] {
        let mut chooser = Chooser::default();
        let wanted = Wanted::new(soon, soon, AHEAD);
        let pose = (0..120).map(|_| chooser.step(&rig, &library, &wanted, 1.0 / 60.0)).last().unwrap();
        assert_eq!(library.takes()[chooser.now().take].name, name);
        let faces = pose.turn[3].turn(AHEAD);
        assert!(faces.z < -0.99, "with {name} the chest faces {faces:?}");
    }
}

#[test]
fn starting_stopping_and_turning_are_found_without_being_told() {
    let library = library();
    let mut chooser = Chooser::default();
    let walk = AHEAD * 1.4;
    show(&mut chooser, &library, Wanted::new(Vec3::ZERO, Vec3::ZERO, AHEAD), 1.0);
    let (names, _) = show(&mut chooser, &library, Wanted::new(Vec3::ZERO, walk, AHEAD), 0.4);
    assert!(names.contains(&"start".to_owned()), "{names:?}");
    show(&mut chooser, &library, Wanted::new(walk, walk, AHEAD), 2.0);
    // Left, as seen from above: against the clock.
    let left = Vec3::new(-1.0, 0.0, 0.0);
    let (names, _) = show(&mut chooser, &library, Wanted::new(walk, left * 1.4, left), 0.4);
    assert!(names.contains(&"walk around a corner".to_owned()), "{names:?}");
    show(&mut chooser, &library, Wanted::new(walk, walk, AHEAD), 2.0);
    let (names, _) = show(&mut chooser, &library, Wanted::new(walk, Vec3::ZERO, AHEAD), 0.4);
    assert!(names.contains(&"stop".to_owned()), "{names:?}");
}

#[test]
fn a_body_stays_on_its_spot_and_never_jumps() {
    let library = library();
    let mut chooser = Chooser::default();
    let mut random = Random::new(5);
    let mut last: Option<Pose> = None;
    let mut now = Vec3::ZERO;
    for _ in 0..60 {
        let soon = Vec3::new(random.between(-2.0, 2.0), 0.0, random.between(-5.0, 1.5));
        let faces = Vec3::new(random.between(-1.0, 1.0), 0.0, -1.0);
        for pose in show(&mut chooser, &library, Wanted::new(now, soon, faces), 0.7).1 {
            assert!(pose.at[0].along_plane(Vec3::Y).length() < 0.12, "hips at {:?}", pose.at[0]);
            let faces = pose.turn[0].turn(AHEAD);
            assert!(faces.z < -0.8, "it faces {faces:?}");
            if let Some(last) = &last {
                let most = pose.at.iter().zip(&last.at).map(|(a, b)| a.distance(*b)).fold(0.0, f32::max);
                // The feet of the run are at most 7.9 m/s quick, which is 0.13 m in a picture.
                assert!(most < 0.2, "a bone went {most} m in one picture");
            }
            last = Some(pose);
        }
        now = soon;
    }
}

#[test]
fn the_quick_search_finds_what_the_slow_one_does() {
    let library = library();
    let mut random = Random::new(9);
    for _ in 0..2000 {
        let mut way = |far: f32| Vec3::new(random.between(-far, far), 0.0, random.between(-far, far));
        let wanted = Wanted::new(way(4.0), way(4.0), way(1.0));
        let take = random.below(library.takes().len() as u32) as usize;
        let from = Moment { take, seconds: random.between(0.0, library.takes()[take].seconds()) };
        let (quick, slow) = (library.best(from, &wanted), library.best_slowly(from, &wanted));
        assert!((quick.1 - slow.1).abs() < 1e-4, "from {from:?} with {wanted:?}: {quick:?}, not {slow:?}");
    }
}

#[test]
fn an_empty_library_says_what_it_needs() {
    let why = Library::new(&rig(), 0, 0, FEET, Vec::new()).err().unwrap();
    assert!(why.contains("at least one take"), "{why}");
    let why = Library::new(&rig(), 0, 0, [1, 9], takes()).err().unwrap();
    assert!(why.contains("bone 9") && why.contains("has 3"), "{why}");
}

#[test]
#[ignore = "measures time"]
fn budget_200_people_choose_from_ten_minutes() {
    let mut random = Random::new(3);
    let many = (0..120).map(|i| {
        let mut any = |far: f32| random.between(-far, far);
        let (a, b) = (Vec3::new(any(2.0), 0.0, any(5.0)), Vec3::new(any(2.0), 0.0, any(5.0)));
        let turning = any(1.5);
        (take(&format!("take {i}"), 5.0, move |t| (a.blend(b, t / 5.0), turning)), false)
    });
    let rig = rig();
    let start = Instant::now();
    let library = Library::new(&rig, 0, 0, FEET, many.collect()).unwrap();
    println!(
        "a library of {} moments is made in {:.0} ms",
        library.moments(),
        start.elapsed().as_secs_f64() * 1e3
    );
    let mut all: Vec<Chooser> = vec![Chooser::default(); 200];
    all.iter_mut().enumerate().for_each(|(i, one)| one.wait(i as f32 / 200.0));
    let mut took: Vec<f64> = Vec::new();
    for picture in 0..240 {
        let start = Instant::now();
        for (i, one) in all.iter_mut().enumerate() {
            let turn = (picture / 60) as f32 * 1.9 + i as f32;
            let way = Vec3::new(sin(turn), 0.0, cos(turn));
            black_box(one.step(&rig, &library, &Wanted::new(way * 2.0, way * 3.0, way), 1.0 / 60.0));
        }
        took.push(start.elapsed().as_secs_f64() * 1e3);
    }
    took.sort_by(f64::total_cmp);
    println!("200 people in a picture: {:.2} ms, slowest 1 in 100 {:.2} ms", took[120], took[237]);
    assert!(took[120] < 1.5, "over 1.5 ms: {:.2}", took[120]);
}
