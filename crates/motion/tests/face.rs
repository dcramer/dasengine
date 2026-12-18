//! Faces look at what they should, blink, speak and show how somebody feels.

use das_math::{Quat, Vec3};
use das_model::Model;
use das_motion::{Face, FaceRig, Features, Mood};

const HEAD: &str = "paint a 1 1 1\nbone chest at 0 1.3 0\nbone head in chest at 0 1.62 0\nbone jaw in head at 0 1.725 0\nbone lip in head at 0 1.69 -0.09\n\
    both bone eye in head at 0.032 1.756 -0.07\nboth bone lid in head at 0.032 1.756 -0.07\nboth bone low in head at 0.032 1.756 -0.07\n\
    both bone brow in head at 0.034 1.777 -0.085\nboth bone corner in head at 0.0245 1.687 -0.09\nball head a at 0 1.75 0 size 0.2";
const EYE: Vec3 = Vec3::new(0.032, 1.756, -0.07);
const DAY: Mood = Mood { joy: 0.0, anger: 0.0, sorrow: 0.0, fear: 0.0 };

fn apart(a: Vec3, b: Vec3) -> f32 {
    das_math::atan2(a.cross(b).length(), a.dot(b))
}

struct Stage {
    model: Model,
    rig: FaceRig,
    face: Face,
    head: (Quat, Vec3),
}

impl Stage {
    fn new(seed: u64) -> Self {
        let model = Model::read(HEAD).unwrap();
        let rig = FaceRig::new(&model).unwrap();
        Self { model, rig, face: Face::new(seed), head: (Quat::NONE, Vec3::ZERO) }
    }

    fn step(&mut self, at: Option<Vec3>, mood: &Mood) -> Vec<(Quat, Vec3)> {
        let mut bones = vec![self.head; self.model.bones.len()];
        self.face.step(&self.rig, at, mood, 1.0 / 60.0, &mut bones);
        bones
    }

    fn point(&self, bones: &[(Quat, Vec3)], bone: &str, at: Vec3) -> Vec3 {
        let (turn, shift) = bones[self.model.bone(bone).unwrap()];
        turn.turn(at) + shift
    }
}

#[test]
fn both_eyes_look_at_the_same_point_however_the_head_is_turned() {
    let mut stage = Stage::new(3);
    let turn = Quat::around(Vec3::Y, 0.7) * Quat::around(Vec3::X, -0.3);
    let neck = Vec3::new(0.0, 1.62, 0.0);
    stage.head = (turn, neck - turn.turn(neck) + Vec3::new(0.1, 0.0, 0.2));
    let head = stage.head;
    // 40 cm before the nose, a little aside, so that both have to turn in.
    let target = head.0.turn(Vec3::new(0.08, 1.80, -0.47)) + head.1;
    let mut worst = 0.0_f32;
    for i in 0..600 {
        let bones = stage.step(Some(target), &DAY);
        for (name, side) in [("eye.r", 1.0), ("eye.l", -1.0)] {
            let own = Vec3::new(EYE.x * side, EYE.y, EYE.z);
            let at = stage.point(&bones, name, own);
            assert!(at.distance(head.0.turn(own) + head.1) < 1e-4, "an eye stays in its socket");
            let ahead = stage.point(&bones, name, own - Vec3::Z) - at;
            if i > 30 {
                worst = worst.max(apart(ahead, target - at).to_degrees());
            }
        }
    }
    assert!(worst < 2.5, "at most {worst} degrees beside it");
}

#[test]
fn eyes_never_turn_further_than_eyes_can() {
    let mut stage = Stage::new(5);
    for _ in 0..120 {
        let bones = stage.step(Some(Vec3::new(0.3, 9.0, 4.0)), &DAY);
        let at = stage.point(&bones, "eye.r", EYE);
        let ahead = stage.point(&bones, "eye.r", EYE - Vec3::Z) - at;
        assert!(apart(ahead, -Vec3::Z) < 0.75, "{ahead:?}");
    }
}

#[test]
fn somebody_blinks_as_often_as_people_do() {
    let mut stage = Stage::new(8);
    let edge = EYE - Vec3::Z * 0.0136;
    let (mut blinks, mut was_shut, mut shut_for) = (0, false, 0);
    for _ in 0..60 * 120 {
        let bones = stage.step(Some(Vec3::new(0.0, 1.756, -3.0)), &DAY);
        let shut = stage.point(&bones, "lid.r", edge).y < EYE.y - 0.0060;
        blinks += u32::from(shut && !was_shut);
        shut_for += u32::from(shut);
        was_shut = shut;
    }
    println!(
        "{blinks} blinks in two minutes, shut for {:.3} s each",
        shut_for as f32 / 60.0 / blinks.max(1) as f32
    );
    assert!((18..60).contains(&blinks), "{blinks} in two minutes");
    assert!(shut_for < 60 * 8, "mostly they are open");
}

#[test]
fn the_mouth_follows_what_is_said() {
    let mut stage = Stage::new(1);
    let chin = Vec3::new(0.0, 1.65, -0.095);
    let lowest = |stage: &mut Stage, text: &str| {
        stage.face.say(text);
        let (mut low, mut pictures) = (0.0_f32, 0);
        while stage.face.speaks() {
            let bones = stage.step(None, &DAY);
            low = low.max(chin.y - stage.point(&bones, "jaw", chin).y);
            pictures += 1;
            assert!(pictures < 6000, "it ends");
        }
        (low, pictures as f32 / 60.0)
    };
    let (wide, _) = lowest(&mut stage, "aaaa");
    let (closed, _) = lowest(&mut stage, "mmmmmm");
    assert!(wide > 0.008 && wide < 0.03, "for an a the chin goes down by {wide} m");
    assert!(closed < wide * 0.7, "and lips meet for an m: {closed} m");
    let (_, long) = lowest(
        &mut stage,
        "Good to see you. The pump on the lower deck is dry again, and nobody goes down there alone.",
    );
    assert!((4.5..9.0).contains(&long), "a person needs about 6 s for that, and this took {long}");
    for _ in 0..60 {
        stage.step(None, &DAY);
    }
    let bones = stage.step(None, &DAY);
    assert!(chin.y - stage.point(&bones, "jaw", chin).y < 0.001, "then it is shut");
    stage.face.say("nobody wants to hear this");
    stage.face.hush();
    assert!(!stage.face.speaks());
}

#[test]
fn moods_can_be_told_apart() {
    let after = |mood: Mood| {
        let mut stage = Stage::new(2);
        let mut bones = Vec::new();
        for _ in 0..240 {
            bones = stage.step(Some(Vec3::new(0.0, 1.756, -3.0)), &mood);
        }
        let corner = Vec3::new(0.0245, 1.687, -0.09);
        let (inner, outer) = (Vec3::new(0.012, 1.777, -0.09), Vec3::new(0.055, 1.777, -0.07));
        let up = |bone: &str, at: Vec3| stage.point(&bones, bone, at).y - at.y;
        (up("corner.r", corner), up("brow.r", inner), up("brow.r", outer))
    };
    let (calm, glad) = (after(DAY), after(Mood { joy: 1.0, ..DAY }));
    let (angry, sad) = (after(Mood { anger: 1.0, ..DAY }), after(Mood { sorrow: 1.0, ..DAY }));
    let afraid = after(Mood { fear: 1.0, ..DAY });
    assert!(glad.0 > calm.0 + 0.004 && sad.0 < calm.0 - 0.003, "a smile goes up: {glad:?} {sad:?}");
    assert!(angry.1 < angry.2 - 0.004, "angry brows are low inside: {angry:?}");
    assert!(sad.1 > sad.2 + 0.004, "sad ones are high inside: {sad:?}");
    assert!(afraid.1 > 0.004 && afraid.2 > 0.0, "and somebody who is afraid lifts them: {afraid:?}");
}

#[test]
fn many_people_share_a_head_and_each_has_their_own_face() {
    let model = Model::read(&format!(
        "{HEAD}\nbone nose in head at 0 1.72 -0.1\nbone chin in jaw at 0 1.65 -0.08\n\
        both bone cheek in head at 0.05 1.73 -0.05\nboth bone jowl in jaw at 0.055 1.69 0"
    ))
    .unwrap();
    let rig = FaceRig::new(&model).unwrap();
    let points = ["nose", "chin", "cheek.r", "cheek.l", "jowl.r", "jowl.l", "brow.r", "corner.r"];
    let shape = |features: Features, text: &str| -> Vec<Vec3> {
        let mut face = Face::new(3).with(features);
        face.say(text);
        let mut bones = vec![(Quat::NONE, Vec3::ZERO); model.bones.len()];
        for _ in 0..20 {
            face.step(&rig, Some(Vec3::new(0.0, 1.756, -3.0)), &DAY, 1.0 / 60.0, &mut bones);
        }
        let at = |name: &&str| {
            let bone = model.bone(name).unwrap();
            bones[bone].0.turn(model.bones[bone].at) + bones[bone].1
        };
        points.iter().map(at).collect()
    };
    let far = |a: &[Vec3], b: &[Vec3]| a.iter().zip(b).map(|(a, b)| (*a - *b).length()).fold(0.0, f32::max);
    let everybody: Vec<_> = (0..40).map(|who| shape(Features::of(who), "")).collect();
    let plain = shape(Features::default(), "");
    for (i, one) in everybody.iter().enumerate() {
        assert!(far(one, &plain) < 0.012, "{i} still has the face of a person");
        for (k, other) in everybody.iter().enumerate().skip(i + 1) {
            assert!(far(one, other) > 0.0008, "{i} and {k} look the same");
        }
        assert_eq!(one, &shape(Features::of(i as u64), ""), "somebody is always the same");
        // Both halves belong together.
        assert!((one[2].x + one[3].x).abs() < 1e-5 && (one[4].x + one[5].x).abs() < 1e-5, "{one:?}");
    }
    // A chin goes with the jaw, whoever has it.
    let drop = |who| shape(who, "").get(1).unwrap().y - shape(who, "aaaaaaaa").get(1).unwrap().y;
    assert!(drop(Features::default()) > 0.005 && drop(Features::of(5)) > 0.005);
    let odd = Features { nose_out: f32::NAN, chin_long: 1e30, ..Features::default() };
    assert!(far(&shape(odd, ""), &plain) < 0.012, "strange numbers do no harm");
}

#[test]
fn a_face_goes_on_with_strange_numbers_and_few_bones() {
    let model = Model::read("paint a 1 1 1\nbone head at 0 1.6 0\nball head a at 0 1.75 0 size 0.2\nboth bone eye in head at 0.03 1.7 -0.07").unwrap();
    let rig = FaceRig::new(&model).unwrap();
    let mut face = Face::new(1);
    face.say("\u{0}\u{1F600} ß 漢字 ???");
    for seconds in [f32::NAN, f32::INFINITY, -1.0, 0.0, 1e9, 0.016] {
        for at in [f32::NAN, f32::INFINITY, 1e30, 0.0] {
            let mut bones = vec![(Quat::NONE, Vec3::ZERO); model.bones.len()];
            face.step(&rig, Some(Vec3::new(at, 1.7, at)), &Mood { joy: at, ..DAY }, seconds, &mut bones);
            assert!(bones.iter().all(|(turn, shift)| turn.x.is_finite() && shift.is_finite()), "{bones:?}");
        }
    }
    face.step(&rig, None, &DAY, 0.016, &mut []);
}

#[test]
fn moods_are_read_and_mistakes_explained() {
    assert_eq!(Mood::read("joy 0.5 fear").unwrap(), Mood { joy: 0.5, fear: 1.0, ..DAY });
    assert_eq!(Mood::read("").unwrap(), DAY);
    let wrong = |text| Mood::read(text).unwrap_err();
    assert_eq!(wrong("glad"), "glad is no mood. There are joy, anger, sorrow and fear");
    assert_eq!(wrong("0.5"), "0.5 needs a mood before it, such as joy 0.5");
    assert_eq!(wrong("joy 7"), "a mood goes from 0 to 1, and not to 7");
}

#[test]
fn a_model_without_eyes_says_so() {
    let model = Model::read(
        "paint a 1 1 1\nbone head at 0 1.6 0\nball head a at 0 1.75 0 size 0.2\nbone jaw in head at 0 1.6 0",
    )
    .unwrap();
    assert_eq!(FaceRig::new(&model).unwrap_err(), "a face needs a bone eye.r. This model has head, jaw");
}
