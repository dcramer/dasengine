//! What das_motion promises. See trust.toml.

use das_math::{DVec3, Quat, Random, Vec3};
use das_model::Model;
use das_motion::{Clip, Feet, Foot, Gait, Hips, Limp, Pose, Rig, Spring};

const PERSON: &str = "paint a 1 1 1\nbone hips at 0 1 0\nbone chest in hips at 0 1.3 0\nbone head in chest at 0 1.6 0\n\
    both bone arm in chest at 0.2 1.5 0\nboth bone fore in arm at 0.2 1.2 0\nboth bone leg in hips at 0.1 0.95 0\n\
    both bone shin in leg at 0.1 0.5 0\nball hips a at 0 1 0 size 0.3";

fn person() -> (Model, Rig) {
    let model = Model::read(PERSON).unwrap();
    let rig = Rig::new(&model);
    (model, rig)
}

fn bones(model: &Model, names: [&str; 2]) -> [usize; 2] {
    names.map(|name| model.bone(name).unwrap())
}

const GAIT: Gait = Gait {
    stride: [1.3, 2.6],
    quick: 5.0,
    air: [0.4, 0.6],
    lift: [0.05, 0.15],
    narrow: 0.0,
    reach: 0.8,
    loose: 0.12,
};
const TWO: [Foot; 2] = [
    Foot { home: Vec3::new(0.1, 0.0, 0.0), offset: 0.0 },
    Foot { home: Vec3::new(-0.1, 0.0, 0.0), offset: 0.5 },
];

fn flat(from: DVec3, to: DVec3) -> Option<(DVec3, Vec3)> {
    (from.y >= 0.0 && to.y <= 0.0).then(|| (from.blend(to, from.y / (from.y - to.y)), Vec3::Y))
}

#[test]
fn a_limb_reaches_its_goal_and_keeps_its_length() {
    let (model, rig) = person();
    let [arm, fore] = bones(&model, ["arm.r", "fore.r"]);
    let tip = Vec3::new(0.2, 0.9, 0.0);
    let mut random = Random::new(7);
    for _ in 0..500 {
        let mut pose = Pose::rest(&rig);
        let mut some = || random.between(-1.0, 1.0);
        pose.turn(&rig, 1, Quat::around(Vec3::Y, some()));
        let goal =
            pose.at[arm] + Vec3::new(some(), some(), some()).direction_or(Vec3::X) * (0.3 + 0.25 * some());
        let bend = Vec3::new(some(), -1.0, some());
        pose.reach(&rig, [arm, fore], tip, goal, bend);
        let way = (goal - pose.at[arm]).direction_or(Vec3::X);
        assert!((pose.at[fore] - pose.at[arm]).along_plane(way).dot(bend) > -1e-4, "it bends backwards");
        let end = pose.point(&rig, fore, tip);
        assert!(end.distance(goal) < 0.002, "{end:?} is not at {goal:?}");
        assert!((pose.at[arm].distance(pose.at[fore]) - 0.3).abs() < 1e-3);
        assert!((pose.at[fore].distance(end) - 0.3).abs() < 1e-3);
    }
    // Too far away: it points there and does not come apart.
    let mut pose = Pose::rest(&rig);
    let goal = Vec3::new(5.0, 1.5, 0.0);
    pose.reach(&rig, [arm, fore], tip, goal, -Vec3::Y);
    let end = pose.point(&rig, fore, tip);
    assert!((end.x - 0.8).abs() < 0.01 && (end.y - 1.5).abs() < 0.05, "{end:?}");
    // Right at its own root: it folds up, and nothing turns into nonsense.
    let mut pose = Pose::rest(&rig);
    let goal = pose.at[arm];
    pose.reach(&rig, [arm, fore], tip, goal, -Vec3::Y);
    let end = pose.point(&rig, fore, tip);
    assert!(end.distance(goal) < 0.01, "{end:?} is not at {goal:?}");
}

#[test]
fn feet_that_stand_do_not_slide() {
    for speed in [0.8_f32, 2.0, 4.6, 7.0] {
        let mut feet = Feet::new(&TWO, DVec3::ZERO, Quat::NONE);
        let (mut at, seconds) = (DVec3::ZERO, 1.0 / 60.0);
        let mut steps = 0;
        let mut lagged: f32 = 0.0;
        for tick in 0..600 {
            let velocity = Vec3::new(0.0, 0.0, -speed);
            at += (velocity * seconds).wide();
            let before = [feet.at(0), feet.at(1)];
            let stood = [feet.lifted(0), feet.lifted(1)];
            feet.walk(&TWO, &GAIT, at, Quat::NONE, velocity, true, seconds, flat);
            for foot in 0..2 {
                if stood[foot] < 1e-3 && feet.lifted(foot) < 1e-3 {
                    assert!(
                        feet.at(foot).distance(before[foot]) < 1e-6,
                        "a standing foot slid at {speed} m/s"
                    );
                    assert!(feet.at(foot).y.abs() < 1e-6, "a standing foot is not on the ground");
                }
                if tick > 60 {
                    lagged = lagged.max((feet.at(foot) - at).narrow().length());
                }
            }
            steps += feet.landed().count();
            feet.hush();
        }
        assert!(steps > 6, "only {steps} steps at {speed} m/s");
        assert!(lagged < 0.45 + speed * 0.22, "a foot was {lagged} m from the body at {speed} m/s");
    }
}

#[test]
fn feet_come_home_when_a_body_stops() {
    let mut feet = Feet::new(&TWO, DVec3::ZERO, Quat::NONE);
    let turned = Quat::around(Vec3::Y, 1.5);
    let at = DVec3::new(0.3, 0.0, 0.2);
    for _ in 0..90 {
        feet.walk(&TWO, &GAIT, at, turned, Vec3::ZERO, true, 1.0 / 60.0, flat);
    }
    for (i, foot) in TWO.iter().enumerate() {
        let off = (feet.at(i) - at).narrow().distance(turned.turn(foot.home));
        assert!(off < 0.125, "foot {i} stayed {off} m from home");
    }
}

#[test]
fn a_spring_does_not_depend_on_the_length_of_pictures() {
    let after = |steps: u32, damping: f32| {
        let mut spring = Spring { value: 1.0, speed: 3.0 };
        for _ in 0..steps {
            spring.follow(0.2, 2.0, damping, 0.4 / steps as f32);
        }
        spring
    };
    for damping in [0.2, 0.7, 1.0] {
        let (few, many) = (after(3, damping), after(200, damping));
        assert!((few.value - many.value).abs() < 1e-3, "{few:?} and {many:?} with damping {damping}");
        assert!((few.speed - many.speed).abs() < 2e-2);
    }
    let mut spring = Spring::at(5.0);
    spring.follow(1.0, 3.0, 1.0, 0.25);
    (0..40).for_each(|_| _ = spring.follow(1.0, 3.0, 1.0, 0.05));
    assert!((spring.value - 1.0).abs() < 1e-3);
}

#[test]
fn a_limp_body_falls_comes_to_rest_and_holds_together() {
    let (_, rig) = person();
    let ground = |from: Vec3, to: Vec3| {
        (from.y >= 0.0 && to.y < 0.0).then(|| (from.blend(to, from.y / (from.y - to.y)), Vec3::Y))
    };
    for seed in 0..20 {
        let mut random = Random::new(seed);
        let mut some = || random.between(-1.0, 1.0);
        let start = Pose::rest(&rig);
        let velocity = Vec3::new(some() * 5.0, some() * 3.0, some() * 5.0);
        let push = Vec3::new(some(), some(), some()) * 8.0;
        let mut limp = Limp::new(&rig, &start, velocity, push, Vec3::new(0.0, 1.4, 0.0));
        for _ in 0..600 {
            limp.fall(Vec3::new(0.0, -9.81, 0.0), 1.0 / 60.0, ground);
        }
        let pose = limp.pose(&rig);
        for bone in 0..rig.len() {
            assert!(
                pose.at[bone].is_finite() && pose.at[bone].y > -0.05,
                "seed {seed}: a bone is in the ground"
            );
            assert!(pose.at[bone].y < 0.75, "seed {seed}: a bone stayed in the air");
            if let Some(parent) = rig.parents[bone] {
                let (now, rest) =
                    (pose.at[bone].distance(pose.at[parent]), rig.rest[bone].distance(rig.rest[parent]));
                assert!((now - rest).abs() < 0.06, "seed {seed}: a joint came apart by {} m", now - rest);
            }
        }
        assert!(limp.still > 0.5, "seed {seed}: it never lies still");
    }
}

#[test]
fn a_limp_body_rolls_with_its_shoulders() {
    // On four legs. A back that lies lengthwise only rolls when it falls.
    let text = "paint a 1 1 1\nbone body at 0 1 0.6\nbone chest in body at 0 1 -0.4\nbone neck in chest at 0 1.3 -0.8
        both bone fore1 in chest at 0.18 0.9 -0.4\nboth bone fore2 in fore1 at 0.18 0.45 -0.4
        both bone hind1 in body at 0.18 0.9 0.6\nboth bone hind2 in hind1 at 0.18 0.45 0.6\nball body a at 0 1 0 size 0.3";
    let model = Model::read(text).unwrap();
    let rig = Rig::new(&model);
    let ground = |from: Vec3, to: Vec3| {
        (from.y >= 0.0 && to.y < 0.0).then(|| (from.blend(to, from.y / (from.y - to.y)), Vec3::Y))
    };
    let [chest, right, left] = ["chest", "fore1.r", "fore1.l"].map(|name| model.bone(name).unwrap());
    for side in [-3.0, 3.0] {
        let mut limp = Limp::new(&rig, &Pose::rest(&rig), Vec3::ZERO, Vec3::ZERO, Vec3::ZERO);
        limp.tip(Vec3::X * side);
        (0..300).for_each(|_| limp.fall(Vec3::Y * -9.81, 1.0 / 60.0, ground));
        let pose = limp.pose(&rig);
        let is = (pose.at[right] - pose.at[left]).direction_or(Vec3::X);
        let drawn = pose.turn[chest].turn(rig.rest[right] - rig.rest[left]).direction_or(Vec3::X);
        assert!(is.y.abs() > 0.3, "it did not go onto its side: {is:?}");
        assert!(is.dot(drawn) > 0.95, "its shoulders lie along {is:?} and are drawn along {drawn:?}");
    }
}

#[test]
fn the_same_steps_make_the_same_motion() {
    let run = || {
        let (_, rig) = person();
        let mut feet = Feet::new(&TWO, DVec3::ZERO, Quat::NONE);
        let mut limp = Limp::new(&rig, &Pose::rest(&rig), Vec3::new(1.0, 0.0, 2.0), Vec3::Y, Vec3::ZERO);
        for i in 0..200 {
            let velocity = Vec3::new(1.0, 0.0, 3.0);
            let at = DVec3::new(f64::from(i) / 60.0, 0.0, f64::from(i) / 20.0);
            feet.walk(&TWO, &GAIT, at, Quat::NONE, velocity, true, 1.0 / 60.0, flat);
            limp.fall(Vec3::new(0.0, -9.81, 0.0), 1.0 / 60.0, |_, _| None);
        }
        (feet, limp)
    };
    assert!(run() == run());
}

#[test]
fn clips_are_read_and_mistakes_explained() {
    let clip = Clip::read("seconds 2\ngun.turn 0 0 0 0 | 1 10 0 0 # half way\nleft.at 0.5 1 2 3").unwrap();
    assert_eq!(clip.seconds, 2.0);
    assert_eq!(clip.at("gun.turn", 0.5).x, 5.0);
    assert_eq!(clip.at("gun.turn", 9.0).x, 10.0);
    assert_eq!(clip.at("left.at", 0.0), Vec3::new(1.0, 2.0, 3.0));
    assert_eq!(clip.at("nothing", 0.0), Vec3::ZERO);
    for (text, told) in [
        ("seconds x", "how long"),
        ("a 0 1 2", "a time and three numbers"),
        ("a 1 0 0 0 | 1 0 0 0", "later than the one before"),
    ] {
        assert!(Clip::read(text).unwrap_err().contains(told));
    }
}

#[test]
fn strange_numbers_do_no_harm() {
    let (_, rig) = person();
    let mut feet = Feet::new(&TWO, DVec3::ZERO, Quat::NONE);
    // It jumps to another place, and pictures take no time or very long.
    for (i, seconds) in [0.0, 5.0, 1e-9, 0.016].into_iter().cycle().take(200).enumerate() {
        let at = DVec3::new(if i % 7 == 0 { 1e6 } else { 0.0 }, 0.0, 0.0);
        feet.walk(&TWO, &GAIT, at, Quat::NONE, Vec3::new(400.0, 0.0, 0.0), i % 3 != 0, seconds, flat);
        assert!(feet.at(0).is_finite() && feet.phase.is_finite());
    }
    let mut pose = Pose::rest(&rig);
    let root = pose.at[3];
    pose.reach(&rig, [3, 5], rig.rest[5], root, Vec3::ZERO);
    assert!(pose.at.iter().all(|at| at.is_finite()));
}

/// 200 people who walk, turn to look, and put down both feet.
#[test]
#[ignore = "for release builds: cargo das check runs it"]
fn budget_200_people() {
    let (model, rig) = person();
    let legs = [bones(&model, ["leg.r", "shin.r"]), bones(&model, ["leg.l", "shin.l"])];
    let arms = [bones(&model, ["arm.r", "fore.r"]), bones(&model, ["arm.l", "fore.l"])];
    let mut all: Vec<Feet> = (0..200).map(|_| Feet::new(&TWO, DVec3::ZERO, Quat::NONE)).collect();
    let mut times = Vec::new();
    for tick in 0..120 {
        let start = std::time::Instant::now();
        let at = DVec3::new(0.0, 0.0, f64::from(tick) * 0.07);
        for feet in &mut all {
            feet.walk(&TWO, &GAIT, at, Quat::NONE, Vec3::new(0.0, 0.0, 4.2), true, 1.0 / 60.0, flat);
            let mut pose = Pose::rest(&rig);
            pose.shift(&rig, 0, Vec3::new(0.0, feet.sway().rise * 0.03, 0.0));
            pose.turn(&rig, 1, Quat::around(Vec3::Y, 0.4));
            for (i, leg) in legs.into_iter().enumerate() {
                let tip = Vec3::new(rig.rest[leg[1]].x, 0.05, 0.0);
                pose.reach(&rig, leg, tip, (feet.at(i) - at).narrow(), -Vec3::Z);
            }
            for arm in arms {
                pose.reach(&rig, arm, Vec3::new(0.2, 0.9, 0.0), Vec3::new(0.0, 1.3, -0.4), -Vec3::Y);
            }
            assert!(pose.bones(&rig).count() == rig.len());
        }
        times.push(start.elapsed().as_secs_f32() * 1000.0);
    }
    times.sort_by(f32::total_cmp);
    println!("200 people: {:.2} ms a picture", times[60]);
    assert!(times[60] < 1.5, "200 people took {} ms, and 1.5 is the most", times[60]);
}

/// Somebody looks ahead and goes sideways, backward and all ways between. Their legs are never in each other's way.
#[test]
fn legs_do_not_cross_when_somebody_walks_sideways() {
    let feet = [
        Foot { home: Vec3::new(0.11, 0.0, 0.0), offset: 0.0 },
        Foot { home: Vec3::new(-0.11, 0.0, 0.0), offset: 0.5 },
    ];
    let gait = Gait {
        stride: [1.3, 2.7],
        quick: 5.6,
        air: [0.4, 0.6],
        lift: [0.03, 0.13],
        narrow: 0.0,
        reach: 0.8,
        loose: 0.12,
    };
    for eighth in 0..8 {
        let (s, c) = das_math::sin_cos(eighth as f32 * std::f32::consts::TAU / 8.0);
        let velocity = Vec3::new(s, 0.0, -c) * 3.0;
        let (mut at, mut hips) = (DVec3::ZERO, Hips::default());
        let mut walk = Feet::new(&feet, at, Quat::NONE);
        let mut least = f32::MAX;
        for picture in 0..600 {
            hips.follow(velocity, 1.0 / 60.0);
            at += (velocity / 60.0).wide();
            walk.walk(&feet, &hips.gait(&gait), at, hips.turn(), velocity, true, 1.0 / 60.0, flat);
            // Only once it goes at its usual pace.
            if picture > 90 {
                let apart = hips.turn().inverse().turn((walk.at(0) - walk.at(1)).narrow());
                least = least.min(apart.x);
            }
        }
        let turned = hips.turn().forward();
        println!("{}°: the right foot is at least {least:.2} m to the right", eighth * 45);
        assert!(least > -0.12, "{}°: the legs cross by {:.2} m", eighth * 45, -least);
        assert!(turned.z < -0.4, "nobody can turn their hips that far: {turned:?}");
        // They go forward or backward, and not to the side.
        assert!(turned.dot(velocity).abs() > 3.0 * 0.85, "{}°: the hips face {turned:?}", eighth * 45);
    }
}

/// People lean forward whichever way they go, less so backward, and roll their feet less when their hips are turned.
#[test]
fn who_goes_back_still_leans_forward() {
    let hips = |velocity: Vec3| {
        let mut hips = Hips::default();
        (0..120).for_each(|_| hips.follow(velocity, 1.0 / 60.0));
        hips
    };
    let (ahead, back) = (hips(Vec3::new(0.0, 0.0, -3.0)), hips(Vec3::new(0.0, 0.0, 3.0)));
    assert_eq!(ahead.leans(0.4), 0.4);
    assert!((0.05..0.3).contains(&back.leans(0.4)), "{}", back.leans(0.4));
    let aside = hips(Vec3::new(3.0, 0.0, 0.0));
    assert!(ahead.rolls() == 1.0 && back.rolls() == 1.0 && aside.rolls() < 0.6, "{}", aside.rolls());
}

/// Who walks has their weight over the foot that stands, and is highest there.
#[test]
fn hips_go_over_the_foot_that_stands() {
    let gait = Gait {
        stride: [1.0, 3.6],
        quick: 5.6,
        air: [0.38, 0.77],
        lift: [0.03, 0.12],
        narrow: 0.5,
        reach: 0.8,
        loose: 0.12,
    };
    let (mut at, mut feet) = (DVec3::ZERO, Feet::new(&TWO, DVec3::ZERO, Quat::NONE));
    let velocity = Vec3::new(0.0, 0.0, -1.3);
    let (mut over, mut alone) = (0, 0);
    for picture in 0..600 {
        at += (velocity / 60.0).wide();
        feet.walk(&TWO, &gait, at, Quat::NONE, velocity, true, 1.0 / 60.0, flat);
        // Only one foot stands, and the other passes it.
        for (foot, side) in [(0, 1.0), (1, -1.0)] {
            if picture > 90 && feet.lifted(foot) < 1e-3 && feet.lifted(1 - foot) > 0.95 {
                alone += 1;
                over += u32::from(feet.sway().aside * side > 0.7 && feet.sway().rise > 0.5);
            }
        }
    }
    assert!(alone > 40 && over == alone, "over the foot that stands in {over} of {alone} pictures");
}

/// It comes down with its toes up, lies flat, and leaves with its heel up. Backward it is the other way round.
#[test]
fn a_foot_lands_on_its_heel_and_leaves_over_its_toes() {
    for (speed, back) in [(1.3, false), (5.0, false), (1.3, true)] {
        let (mut at, mut feet) = (DVec3::ZERO, Feet::new(&TWO, DVec3::ZERO, Quat::NONE));
        let velocity = Vec3::new(0.0, 0.0, if back { speed } else { -speed });
        let (mut lands, mut flat_for, mut leaves) = (0.0, 0, 0.0);
        for picture in 0..400 {
            let (stood, rolled) = (feet.lifted(0) < 1e-3, feet.roll(0));
            at += (velocity / 60.0).wide();
            feet.walk(&TWO, &GAIT, at, Quat::NONE, velocity, true, 1.0 / 60.0, flat);
            let stands = feet.lifted(0) < 1e-3;
            if picture > 120 {
                flat_for += u32::from(stands && feet.roll(0).abs() < 0.03);
                match (stood, stands) {
                    (false, true) => lands = feet.roll(0),
                    (true, false) => leaves = rolled,
                    _ => {}
                }
            }
        }
        println!(
            "{speed} m/s, back {back}: lands at {lands:.2}, is flat for {flat_for}, leaves at {leaves:.2}"
        );
        assert!(flat_for > 20, "it is never flat");
        let right = if back { lands > 0.1 && leaves < -0.05 } else { lands < -0.05 && leaves > 0.4 };
        assert!(right, "it lands at {lands} and leaves at {leaves}");
    }
}
