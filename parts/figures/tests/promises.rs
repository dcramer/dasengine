//! Tests behind the promises in trust.toml.

use das_entity::Entity;
use das_figures::{Act, Aims, Build, Fallen, Figures, Now};
use das_math::{DVec3, Quat, Vec3};
use das_model::Model;
use das_motion::Rig;
use das_movement::Walker;
use das_place::Spot;

const PERSON: &str = "
fine 0.05
paint cloth 0.5 0.5 0.5
bone hips at 0 1.00 0
bone spine in hips at 0 1.12 0.01
bone chest in spine at 0 1.30 0.02
bone neck in chest at 0 1.55 0.01
bone head in neck at 0 1.62 0
both bone arm in chest at 0.215 1.475 0.02
both bone fore in arm at 0.4212 1.276 0.03
both bone hand in fore at 0.596 1.083 0.0
both bone leg in hips at 0.105 0.97 0
both bone shin in leg at 0.115 0.53 -0.01
both bone foot in shin at 0.12 0.10 0.03
ball hips cloth at 0 1 0 size 0.3 0.3 0.3
both spot palm in hand at 0.6226 1.047 -0.03
";
const SECONDS: f32 = 1.0 / 60.0;

struct Test {
    model: Model,
    build: Build,
    figures: Figures,
    who: Entity,
    now: Now,
    /// Metres up for each metre to -Z.
    slope: f32,
    bones: Vec<(Quat, Vec3)>,
}

impl Test {
    fn new(slope: f32) -> Self {
        let model = Model::read(PERSON).unwrap();
        let build = Build::new(&model).unwrap();
        let walker = Walker { surface: Vec3::Y, ..Walker::default() };
        let now = Now { spot: Spot::default(), walker, act: Act::Free };
        let who = "e5".parse().unwrap();
        Self { model, build, figures: Figures::default(), who, now, slope, bones: Vec::new() }
    }

    fn walk(&mut self, ahead: f32) {
        self.go(Vec3::new(0.0, ahead * self.slope, -ahead));
    }

    fn go(&mut self, velocity: Vec3) {
        self.now.walker.velocity = velocity;
        self.now.spot.at += (self.now.walker.velocity * SECONDS).wide();
        let slope = f64::from(self.slope);
        let ground = |from: DVec3, to: DVec3| {
            let high = -from.z * slope;
            let up = Vec3::new(0.0, 1.0, self.slope).direction_or(Vec3::Y);
            (from.y >= high && to.y <= high).then_some((DVec3::new(from.x, high, from.z), up))
        };
        self.bones = self.figures.show(&self.build, self.who, &self.now, SECONDS, ground);
        self.figures.forget(SECONDS);
    }

    /// Where a point of the resting model is now, in the place.
    fn point(&self, bone: &str, rest: Vec3) -> DVec3 {
        let (turn, shift) = self.bones[self.model.bone(bone).unwrap()];
        let own = turn.turn(rest) + shift;
        self.now.spot.at + self.figures.turn(self.who).unwrap().turn(own).wide()
    }

    /// Where a foot rolls off.
    fn sole(&self, side: &str) -> DVec3 {
        self.under(side, -0.13)
    }

    fn heel(&self, side: &str) -> DVec3 {
        self.under(side, 0.11)
    }

    fn under(&self, side: &str, z: f32) -> DVec3 {
        let x = if side == ".r" { 0.12 } else { -0.12 };
        self.point(&format!("foot{side}"), Vec3::new(x, 0.0, z))
    }

    fn palm(&self, side: &str) -> DVec3 {
        let at = self.model.spot(&format!("palm{side}")).unwrap().at;
        self.point(&format!("hand{side}"), at)
    }
}

#[test]
fn feet_stand_on_the_ground_and_do_not_slide() {
    for slope in [0.0, 0.25] {
        for (speed, least) in
            [(0.0, 1.0), (0.8, 1.0), (1.5, 1.0), (2.3, 0.85), (3.0, 0.7), (4.5, 0.5), (5.6, 0.4), (6.6, 0.35)]
        {
            let mut test = Test::new(slope);
            (0..90).for_each(|_| test.walk(speed));
            let over = |at: DVec3| at.y + at.z * f64::from(slope);
            let (mut stood, mut worst) = (0, 0.0_f64);
            for _ in 0..240 {
                let ends = |test: &Test, side| [test.heel(side), test.sole(side)];
                let before = [".r", ".l"].map(|side| ends(&test, side));
                test.walk(speed);
                let mut stands = false;
                for (side, before) in [".r", ".l"].into_iter().zip(before) {
                    for (now, before) in ends(&test, side).into_iter().zip(before) {
                        assert!(over(now) > -0.02, "a foot is {} m in the ground at {speed} m/s", over(now));
                        // Whichever end was on the ground and still is.
                        if over(now) < 0.0005 && over(before) < 0.0005 {
                            stands = true;
                            worst = worst.max(now.distance(before));
                        }
                    }
                }
                stood += u32::from(stands);
            }
            let share = stood as f32 / 240.0;
            println!("slope {slope}, {speed} m/s: {share:.2} of the time on the ground, slides {worst:.4} m");
            assert!(share >= least * 0.97, "on the ground only {share} of the time at {speed} m/s");
            assert!(worst < 0.012, "a foot on the ground slides {worst} m in a picture at {speed} m/s");
        }
    }
}

/// What makes a walk look like one: the heel comes first, the toes go last, and nothing jumps.
#[test]
fn a_step_goes_from_the_heel_over_the_toes() {
    for speed in [1.5, 3.0, 4.0, 4.5, 5.6, 6.6] {
        let mut test = Test::new(0.0);
        (0..90).for_each(|_| test.walk(speed));
        let (mut heel_first, mut toes_last) = (0, 0);
        let (mut jerk, mut knee) = (0.0_f64, 0.0_f64);
        let hips = |test: &Test| test.point("hips", Vec3::new(0.0, 1.0, 0.0)) - test.now.spot.at;
        let knees = |test: &Test| test.point("shin.r", Vec3::new(0.115, 0.53, -0.01)) - test.now.spot.at;
        let touches = |at: DVec3| at.y < 0.004;
        let (mut last_hips, mut last_knee) = (hips(&test), knees(&test));
        for _ in 0..240 {
            let (heel, sole) = (touches(test.heel(".r")), touches(test.sole(".r")));
            test.walk(speed);
            let (heel_now, sole_now) = (touches(test.heel(".r")), touches(test.sole(".r")));
            heel_first += u32::from(!heel && !sole && heel_now && !sole_now);
            toes_last += u32::from(!heel && sole && !heel_now && !sole_now);
            jerk = jerk.max((hips(&test) - last_hips).length());
            knee = knee.max((knees(&test) - last_knee).length());
            (last_hips, last_knee) = (hips(&test), knees(&test));
        }
        println!(
            "{speed} m/s: {heel_first} heels first, {toes_last} toes last, hips {jerk:.3} m, knees {knee:.3} m"
        );
        assert!(heel_first >= 3 && toes_last >= 3, "{heel_first} {toes_last} at {speed} m/s");
        assert!(jerk < 0.03, "the hips jump by {jerk} m in a picture at {speed} m/s");
        assert!(knee < 0.05 + f64::from(speed) * 0.02, "a knee jumps by {knee} m at {speed} m/s");
    }
}

/// Measured on a person who walks: the knee is almost straight while the body goes over the foot, the heel stays down
/// until the foot is well behind, and the knee bends far while the foot comes ahead.
#[test]
fn legs_are_almost_straight_under_who_walks() {
    for speed in [0.8, 1.5] {
        let mut test = Test::new(0.0);
        (0..90).for_each(|_| test.walk(speed));
        let (mut straight, mut bent, mut flat_until) = (180.0_f64, 0.0_f64, 0.0_f64);
        for _ in 0..240 {
            test.walk(speed);
            let hip = test.point("leg.r", Vec3::new(0.105, 0.97, 0.0));
            let knee = test.point("shin.r", Vec3::new(0.115, 0.53, -0.01));
            let ankle = test.point("foot.r", Vec3::new(0.12, 0.10, 0.03));
            let (upper, lower) = ((knee - hip).narrow(), (ankle - knee).narrow());
            let cos = upper.direction_or(Vec3::Y).dot(lower.direction_or(Vec3::Y));
            let bends = f64::from(das_math::acos(cos.clamp(-1.0, 1.0)).to_degrees());
            (straight, bent) = (straight.min(bends), bent.max(bends));
            if test.heel(".r").y < 0.004 && test.sole(".r").y < 0.004 {
                flat_until = flat_until.max(ankle.z - hip.z);
            }
        }
        println!("{speed} m/s: knee {straight:.0} to {bent:.0} degrees, flat until {flat_until:.2} m behind");
        assert!(straight < 12.0, "the knee stays bent by {straight} degrees at {speed} m/s");
        assert!((55.0..80.0).contains(&bent), "the knee bends by {bent} degrees at {speed} m/s");
        assert!(flat_until > 0.10, "the heel comes up {flat_until} m behind the hip at {speed} m/s");
    }
}

/// Also measured on a person. Nobody leans back to go back, and who goes sideways keeps their feet near the ground.
#[test]
fn nobody_leans_back_to_go_back_or_kicks_their_heels_to_the_side() {
    for speed in [0.8, 1.5, 3.0] {
        let (mut back, mut aside) = (Test::new(0.0), Test::new(0.0));
        let mut high = 0.0_f64;
        for picture in 0..300 {
            back.go(Vec3::new(0.0, 0.0, speed));
            aside.go(Vec3::new(speed, 0.0, 0.0));
            if picture > 90 {
                high = high.max(aside.heel(".r").y);
            }
        }
        let (turn, _) = back.bones[back.model.bone("chest").unwrap()];
        let ahead = -turn.up().z;
        println!("{speed} m/s: leans {ahead:.3} forward going back, heels {high:.2} m high to the side");
        assert!((0.03..0.3).contains(&ahead), "leans {ahead} forward going back at {speed} m/s");
        assert!(high < 0.17 + 0.03 * f64::from(speed), "a heel is {high} m high at {speed} m/s to the side");
    }
}

#[test]
fn arms_swing_against_the_legs_and_hands_work() {
    let mut test = Test::new(0.0);
    let (mut together, mut most) = (0.0, 0.0_f64);
    for _ in 0..300 {
        test.walk(3.0);
        let ahead = |at: DVec3| test.now.spot.at.z - at.z;
        let (hands, feet) = (
            ahead(test.palm(".r")) - ahead(test.palm(".l")),
            ahead(test.sole(".r")) - ahead(test.sole(".l")),
        );
        together += hands * feet;
        most = most.max(hands.abs());
    }
    assert!(together < 0.0 && most > 0.15, "{together} {most}");
    // Then they stand and work at something as high as a table.
    test.now.act = Act::Works { high: 1.0 };
    (0..180).for_each(|_| test.walk(0.0));
    for side in [".r", ".l"] {
        let palm = test.palm(side) - test.now.spot.at;
        assert!((0.98..1.2).contains(&palm.y) && palm.z < -0.3, "{palm:?}");
    }
    // And sit down. The hips are over what they sit on, and the feet hang beside it.
    test.now.act = Act::Rides { high: 0.8, wide: 0.5 };
    (0..180).for_each(|_| test.walk(0.0));
    let hips = test.point("hips", Vec3::new(0.0, 1.0, 0.0)) - test.now.spot.at;
    let foot = test.sole(".r") - test.now.spot.at;
    assert!((0.85..1.0).contains(&hips.y) && foot.y < 0.3 && foot.x > 0.25, "{hips:?} {foot:?}");
}

#[test]
fn heads_look_where_eyes_look() {
    let mut test = Test::new(0.0);
    for pitch in [-0.8, 0.0, 0.8] {
        test.now.walker.pitch = pitch;
        (0..120).for_each(|_| test.walk(0.0));
        let (turn, _) = test.bones[test.model.bone("head").unwrap()];
        let looks = turn.forward().y;
        assert!((looks - das_math::sin(pitch * 0.9)).abs() < 0.06, "{pitch}: {looks}");
    }
}

#[test]
fn strange_numbers_do_not_break_a_body() {
    let mut test = Test::new(0.0);
    for velocity in [Vec3::new(f32::NAN, 0.0, 0.0), Vec3::new(1e30, 0.0, f32::INFINITY), Vec3::ZERO] {
        for act in [Act::Works { high: 1e6 }, Act::Rides { high: -4.0, wide: 0.0 }, Act::Free] {
            test.now.act = act;
            test.now.walker.velocity = velocity;
            let bones = test.figures.show(&test.build, test.who, &test.now, f32::NAN, |_, _| None);
            let good = |(turn, shift): &(Quat, Vec3)| {
                turn.to_array().iter().all(|part| part.is_finite()) && shift.length().is_finite()
            };
            assert!(bones.iter().all(good), "{velocity:?} {act:?} {bones:?}");
        }
    }
    (0..60).for_each(|_| test.walk(1.0));
    // Somebody who went away for a while is not remembered, and is there again at once.
    (0..400).for_each(|_| test.figures.forget(SECONDS));
    assert!(test.figures.turn(test.who).is_none());
}

#[test]
fn a_model_without_the_right_bones_says_so() {
    let without = |line: &str| {
        let text: Vec<&str> = PERSON.lines().filter(|own| !own.contains(line)).collect();
        Build::new(&Model::read(&text.join("\n")).unwrap()).err().unwrap()
    };
    let bone = without("bone head");
    assert!(bone.contains("needs a bone head. This model has hips, spine"), "{bone}");
    assert!(without("spot palm").contains("needs a spot palm.r"));
}

#[test]
fn hands_stay_on_what_points_where_eyes_look() {
    let mut test = Test::new(0.0);
    let left = Vec3::new(-0.02, 0.01, -0.28);
    let aims = Aims { hold: Vec3::new(-0.03, -0.09, -0.25), left, turn: Quat::NONE, low: false };
    test.now.act = Act::Aims(aims);
    for pitch in [-0.6, 0.0, 0.6] {
        test.now.walker.pitch = pitch;
        (0..120).for_each(|_| test.walk(1.5));
        let (at, turn) = test.figures.held(test.who).unwrap();
        let (looks, points) = (Quat::around(Vec3::X, pitch).forward(), turn.forward());
        assert!(looks.dot(points) > 0.999, "eyes look along {looks:?} and it points along {points:?}");
        let world = |point: Vec3| test.now.spot.at + test.figures.turn(test.who).unwrap().turn(point).wide();
        for (side, goal) in [(".r", at), (".l", at + turn.turn(left))] {
            let off = test.palm(side).distance(world(goal));
            assert!(off < 0.03, "palm{side} is {off} m off at {pitch}");
        }
    }
    // It kicks back, and comes to rest.
    let ahead = |test: &Test| test.figures.held(test.who).unwrap().0.z;
    let rests = ahead(&test);
    test.figures.kick(test.who, 7.0);
    (0..4).for_each(|_| test.walk(0.0));
    assert!(ahead(&test) > rests + 0.01, "it does not kick");
}

#[test]
fn who_falls_lies_on_the_ground_and_no_deeper() {
    let mut test = Test::new(0.0);
    (0..60).for_each(|_| test.walk(4.0));
    let (rig, chest) = (Rig::new(&test.model), test.model.bone("chest").unwrap());
    let pose = test.figures.pose(test.who).unwrap();
    let spot = Spot { turn: test.figures.turn(test.who).unwrap(), ..test.now.spot };
    let velocity = Vec3::new(0.0, 0.0, -4.0);
    let mut fallen = Fallen::new(&rig, pose, spot, velocity, Vec3::X).thick(chest, 0.15);
    let floor = |from: DVec3, to: DVec3| {
        (from.y >= 0.0 && to.y <= 0.0).then_some((DVec3::new(from.x, 0.0, from.z), Vec3::Y))
    };
    (0..300).for_each(|_| fallen.advance(Vec3::Y * -9.8, SECONDS, floor));
    let pose = fallen.pose(&rig);
    let head = pose.at[test.model.bone("head").unwrap()].y;
    println!("chest {} m, head {head} m", pose.at[chest].y);
    assert!(head < 0.45, "the head is still {head} m up");
    assert!((0.13..0.5).contains(&pose.at[chest].y), "the chest is {} m up", pose.at[chest].y);
}
