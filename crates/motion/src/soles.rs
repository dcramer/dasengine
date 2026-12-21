use crate::{Feet, Hips, Pose, Rig};
use das_math::{DVec3, Quat, Vec3};

/// A heel comes up no further than this, in radians.
const MOST_ROLL: f32 = 1.15;

/// The two legs of somebody whose feet have a heel and toes.
///
/// [`Feet`] says where each foot stands and how far it rolls. This makes ankles of that, brings the hips down so that a
/// foot that stands can stay where it is, and bends the knees.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Soles {
    /// Upper leg, lower leg and foot, on the right and on the left.
    pub legs: [[usize; 3]; 2],
    /// Metres from under the ankle back to where the heel touches the ground.
    pub heel: f32,
    /// Metres from under the ankle ahead to where the foot rolls off.
    pub tip: f32,
}

/// Where somebody stands: the point between their feet and which way the body faces, in their place.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stand {
    pub at: DVec3,
    pub turn: Quat,
}

impl Soles {
    /// Where the ankle of a leg belongs and how its foot turns, along the body's own axes. Give it the pose with the
    /// hips where they should be: a foot that is left behind lifts its heel further, until the leg is long enough.
    pub fn ankle(
        &self,
        rig: &Rig,
        pose: &Pose,
        feet: &Feet,
        hips: &Hips,
        stand: &Stand,
        leg: usize,
    ) -> (Vec3, Quat) {
        let [upper, _, foot] = self.legs[leg];
        let rest = rig.rest[foot];
        let turned = hips.turn();
        let axes = (stand.turn * turned).inverse();
        let at = axes.turn((feet.at(leg) - stand.at).narrow());
        let up = axes.turn(feet.up(leg)).direction_or(Vec3::Y);
        let flat = Quat::between(Vec3::Y, up);
        let ankle = |roll: f32| {
            // It turns around its heel or its tip, and that stays on the ground.
            let around = Vec3::Z * if roll > 0.0 { -self.tip } else { self.heel };
            let rolled = Quat::around(Vec3::X, -roll);
            let ankle = around + rolled.turn(Vec3::Y * rest.y - around);
            (turned.turn(at + flat.turn(ankle)), turned * flat * rolled)
        };
        let roll = feet.roll(leg) * hips.rolls();
        let root = pose.at[upper];
        let over = |roll: f32| (ankle(roll).0 - root).length() - self.long(rig, leg);
        let behind = at.z > rest.z + 0.1;
        if !behind || over(roll) <= 0.0 {
            return ankle(roll);
        }
        // The least that is enough, found by halving.
        let (mut low, mut high) = (roll, MOST_ROLL.max(roll));
        for _ in 0..8 {
            let middle = (low + high) * 0.5;
            if over(middle) > 0.0 { low = middle } else { high = middle }
        }
        ankle(high)
    }

    /// From the hip to the ankle. A leg that is left behind is almost straight: its knee bends by 7 degrees.
    fn long(&self, rig: &Rig, leg: usize) -> f32 {
        let [upper, lower, foot] = self.legs[leg].map(|bone| rig.rest[bone]);
        (upper.distance(lower) + lower.distance(foot)) * 0.998
    }

    /// How far the hips must come down so that every foot that stands can stay where it is.
    pub fn dip(&self, rig: &Rig, pose: &Pose, feet: &Feet, hips: &Hips, stand: &Stand) -> f32 {
        let short = |leg: usize| {
            let long = self.long(rig, leg);
            let way = self.ankle(rig, pose, feet, hips, stand, leg).0 - pose.at[self.legs[leg][0]];
            let flat = way.x * way.x + way.z * way.z;
            let reaches = (long * long - flat).max(0.0).sqrt();
            let short = (-way.y - reaches) * feet.weight(leg);
            // A foot that pushes off leaves the ground a little sooner, and does not pull the body down.
            if hips.turn().inverse().turn(way).z > 0.0 {
                short.min(0.10 * (1.0 - feet.pace()))
            } else {
                short
            }
        };
        short(0).max(short(1)).clamp(0.0, 0.25)
    }

    /// Bends a leg so that its foot is at `ankle`, turned by `turn`. `knee` is where the knee points.
    pub fn bend(&self, rig: &Rig, pose: &mut Pose, leg: usize, (ankle, turn): (Vec3, Quat), knee: Vec3) {
        let [upper, lower, foot] = self.legs[leg];
        pose.reach(rig, [upper, lower], rig.rest[foot], ankle, knee);
        pose.face(rig, foot, turn, 1.5);
    }
}
