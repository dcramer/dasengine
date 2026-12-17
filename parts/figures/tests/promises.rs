//! Tests behind the promises in trust.toml.

use das_entity::Entity;
use das_figures::{Act, Build, Figures, Now};
use das_math::{DVec3, Quat, Vec3};
use das_model::Model;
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
        self.now.walker.velocity = Vec3::new(0.0, ahead * self.slope, -ahead);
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

    /// Where a foot bends at the toes.
    fn sole(&self, side: &str) -> DVec3 {
        let x = if side == ".r" { 0.12 } else { -0.12 };
        self.point(&format!("foot{side}"), Vec3::new(x, 0.0, -0.10))
    }

    fn palm(&self, side: &str) -> DVec3 {
        let at = self.model.spot(&format!("palm{side}")).unwrap().at;
        self.point(&format!("hand{side}"), at)
    }
}

#[test]
fn feet_stand_on_the_ground_and_do_not_slide() {
    for slope in [0.0, 0.25] {
        let mut worst = (0.0_f64, 0.0_f64);
        for speed in [0.0, 1.5, 4.5] {
            let mut test = Test::new(slope);
            (0..60).for_each(|_| test.walk(speed));
            let mut stood = 0;
            for _ in 0..240 {
                let before = [".r", ".l"].map(|side| test.sole(side));
                test.walk(speed);
                for (side, before) in [".r", ".l"].into_iter().zip(before) {
                    let now = test.sole(side);
                    let over = |at: DVec3| at.y + at.z * f64::from(slope);
                    assert!(over(now) > -0.02, "a foot is {} m in the ground at {speed} m/s", over(now));
                    let moved = now.distance(before);
                    // One that hardly moves is standing.
                    if moved < 0.001 {
                        stood += 1;
                        worst = (worst.0.max(over(now).abs()), worst.1.max(moved));
                    }
                }
            }
            assert!(stood > 180, "only {stood} pictures with a foot on the ground at {speed} m/s");
        }
        println!("slope {slope}: {:.4} m over the ground, moves {:.4} m", worst.0, worst.1);
        assert!(worst.0 < 0.01, "{worst:?}");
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
