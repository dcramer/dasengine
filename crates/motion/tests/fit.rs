//! Movements of one body on another. Theirs is tall and rests with its arms aside, ours is short and lets them hang.

use das_asset::{Bone, PER_SECOND, Take, small_turn};
use das_math::{Quat, Vec3, sin};
use das_motion::{Pose, Rig, fit};
use std::f32::consts::{PI, TAU};

const PAIRS: [(&str, &str); 14] = [
    ("Hips", "hips"),
    ("Chest", "chest"),
    ("Head", "head"),
    ("ArmR", "arm.r"),
    ("ElbowR", "elbow.r"),
    ("HandR", "hand.r"),
    ("LegR", "leg.r"),
    ("KneeR", "knee.r"),
    ("FootR", "foot.r"),
    ("LegL", "leg.l"),
    ("KneeL", "knee.l"),
    ("FootL", "foot.l"),
    ("Low", "belly"),
    ("ToeR", "toe.r"),
];

fn bones(list: &[(&str, &str, [f32; 3])]) -> Vec<Bone> {
    let find = |name: &str| list.iter().position(|bone| bone.0 == name);
    let bone = |(name, parent, at): &(&str, &str, [f32; 3])| Bone {
        name: (*name).to_owned(),
        parent: find(parent),
        at: Vec3::new(at[0], at[1], at[2]),
    };
    list.iter().map(bone).collect()
}

fn theirs() -> Vec<Bone> {
    bones(&[
        ("Hips", "", [0.0, 1.10, 0.0]),
        ("Low", "Hips", [0.0, 1.25, 0.0]),
        ("Chest", "Low", [0.0, 1.40, 0.0]),
        ("Head", "Chest", [0.0, 1.70, 0.0]),
        ("ArmR", "Chest", [0.20, 1.55, 0.0]),
        ("ElbowR", "ArmR", [0.50, 1.55, 0.0]),
        ("HandR", "ElbowR", [0.78, 1.55, 0.0]),
        ("LegR", "Hips", [0.10, 1.05, 0.0]),
        ("KneeR", "LegR", [0.10, 0.60, -0.01]),
        ("FootR", "KneeR", [0.10, 0.10, 0.0]),
        ("ToeR", "FootR", [0.10, 0.02, -0.15]),
        ("LegL", "Hips", [-0.10, 1.05, 0.0]),
        ("KneeL", "LegL", [-0.10, 0.60, -0.01]),
        ("FootL", "KneeL", [-0.10, 0.10, 0.0]),
    ])
}

/// Its hips hang on a bone of their own, its legs have other lengths, and it has a tail that no recording knows.
fn ours() -> Vec<Bone> {
    bones(&[
        ("root", "", [0.0, 0.0, 0.0]),
        ("hips", "root", [0.0, 0.66, 0.0]),
        ("tail", "hips", [0.0, 0.66, 0.2]),
        ("belly", "hips", [0.0, 0.75, 0.0]),
        ("chest", "belly", [0.0, 0.85, 0.02]),
        ("head", "chest", [0.0, 1.10, 0.0]),
        ("arm.r", "chest", [0.18, 0.95, 0.0]),
        ("elbow.r", "arm.r", [0.21, 0.74, 0.0]),
        ("hand.r", "elbow.r", [0.23, 0.55, 0.0]),
        ("leg.r", "hips", [0.09, 0.63, 0.0]),
        ("knee.r", "leg.r", [0.09, 0.30, -0.01]),
        ("foot.r", "knee.r", [0.09, 0.08, 0.0]),
        ("toe.r", "foot.r", [0.09, 0.02, -0.10]),
        ("leg.l", "hips", [-0.09, 0.63, 0.0]),
        ("knee.l", "leg.l", [-0.09, 0.30, -0.01]),
        ("foot.l", "knee.l", [-0.09, 0.08, 0.0]),
    ])
}

fn number(bones: &[Bone], name: &str) -> usize {
    bones.iter().position(|bone| bone.name == name).unwrap()
}

/// Four seconds of a walk in a wide circle. Whichever foot is down does not move. The right arm goes up, and stays there.
fn walk() -> Take {
    let bones = theirs();
    let (rig, moments) = (Rig::of(&bones), 121);
    let bone = |name: &str| number(&bones, name);
    let (mut turns, mut hips) = (vec![Vec::new(); bones.len()], Vec::new());
    let way = |seconds: f32| {
        let turn = Quat::around(Vec3::Y, seconds * 0.4);
        (turn, turn.turn(Vec3::new(3.0, 0.0, 0.0)) - Vec3::X * 3.0)
    };
    for m in 0..moments {
        let seconds = m as f32 / PER_SECOND;
        let (turn, at) = way(seconds);
        let mut pose = Pose::rest(&rig);
        pose.shift(&rig, 0, at + Vec3::Y * (-0.06 + 0.01 * sin(seconds * TAU * 2.0)));
        pose.turn(&rig, 0, turn);
        pose.turn(&rig, bone("ArmR"), Quat::around(turn.turn(Vec3::Z), PI / 2.0));
        for (side, [leg, knee, foot], late) in
            [(0.1, ["LegR", "KneeR", "FootR"], 0.0), (-0.1, ["LegL", "KneeL", "FootL"], 0.5)]
        {
            // Half a second on the ground, and half a second to the next place.
            let step = seconds + late;
            let (whole, part) = (step.floor(), step.fract());
            let place = |number: f32| {
                let (turn, at) = way(number - late + 0.25);
                at + turn.turn(Vec3::new(side, 0.10, 0.0))
            };
            let goes = ((part - 0.5) * 2.0).clamp(0.0, 1.0);
            let goal = place(whole).blend(place(whole + 1.0), goes) + Vec3::Y * (0.1 * sin(goes * PI));
            let bend = turn.turn(-Vec3::Z);
            pose.reach(&rig, [bone(leg), bone(knee)], bones[bone(foot)].at, goal, bend);
            pose.face(&rig, bone(foot), turn, PI);
        }
        hips.push(pose.at[0] - bones[0].at);
        for (i, turns) in turns.iter_mut().enumerate() {
            let above = bones[i].parent.map_or(Quat::NONE, |parent| pose.turn[parent]);
            turns.push(small_turn((above.inverse() * pose.turn[i]).normalized()));
        }
    }
    Take { name: "walk".to_owned(), moments, pace: 0.0, turns, shifts: vec![(0, hips)] }
}

#[test]
fn a_recording_of_somebody_tall_fits_somebody_short() {
    let (take, theirs, ours) = (walk(), theirs(), ours());
    let made = fit(&take, &theirs, &ours, &PAIRS).unwrap();
    assert_eq!((made.name.as_str(), made.moments), ("walk", take.moments));
    let (tall, short) = (Rig::of(&theirs), Rig::of(&ours));
    let size = 0.66 / 1.10;
    let mut stood = 0;
    let mut last: Option<(Pose, Pose)> = None;
    for m in 0..take.moments {
        let seconds = m as f32 / PER_SECOND;
        let (a, b) = (Pose::of_take(&tall, &take, seconds), Pose::of_take(&short, &made, seconds));
        let went = (a.at[0] - theirs[0].at) * size;
        let hips = number(&ours, "hips");
        assert!((b.at[hips] - ours[hips].at).distance(went) < 1e-3, "it goes as far as its legs are long");
        for (foot, own) in [("FootR", "foot.r"), ("FootL", "foot.l")] {
            let (foot, own) = (number(&theirs, foot), number(&ours, own));
            if let Some((before, now)) = &last
                && before.at[foot].distance(a.at[foot]) < 1e-3
            {
                let slid = now.at[own].distance(b.at[own]);
                assert!(slid < 0.006, "a foot that stands slid {slid} m at {seconds} s");
                assert!((b.at[own].y - 0.08).abs() < 0.004, "it stands {} m high", b.at[own].y);
                stood += 1;
            }
        }
        // Its arm rests hanging down, and still goes up when theirs does.
        let arm = b.at[number(&ours, "hand.r")] - b.at[number(&ours, "arm.r")];
        assert!(arm.direction_or(Vec3::Z).y > 0.98, "the arm points along {arm:?}");
        let tail = b.turn[number(&ours, "tail")].angle_to(b.turn[hips]);
        assert!(tail < 0.01, "what nobody moves hangs on");
        last = Some((a, b));
    }
    assert!(stood > 80, "feet stood for {stood} moments only");
}

#[test]
fn a_body_fits_itself() {
    let (take, theirs) = (walk(), theirs());
    let names: Vec<(&str, &str)> =
        theirs.iter().map(|bone| (bone.name.as_str(), bone.name.as_str())).collect();
    let made = fit(&take, &theirs, &theirs, &names).unwrap();
    let rig = Rig::of(&theirs);
    for m in 0..take.moments {
        let seconds = m as f32 / PER_SECOND;
        let (a, b) = (Pose::of_take(&rig, &take, seconds), Pose::of_take(&rig, &made, seconds));
        let off = a.at.iter().zip(&b.at).map(|(a, b)| a.distance(*b)).fold(0.0, f32::max);
        assert!(off < 0.003, "off by {off} m at {seconds} s");
    }
}

#[test]
fn pairs_that_cannot_be_are_explained() {
    let (take, theirs, ours) = (walk(), theirs(), ours());
    let why = |pairs: &[(&str, &str)]| fit(&take, &theirs, &ours, pairs).unwrap_err();
    let problem = why(&[("Hips", "pelvis")]);
    assert!(problem.contains("our body has no bone pelvis") && problem.contains("belly"), "{problem}");
    assert!(why(&[("Pelvis", "hips")]).contains("the recording has no bone Pelvis"));
    assert!(why(&[]).contains("the hips"));
    assert!(why(&[("Hips", "root")]).contains("above the ground"));
}
