//! Bodies that nothing holds up any more, of people, animals and anything else with bones.

use das_math::{DVec3, Quat, Vec3};
use das_motion::{Limp, Pose, Rig};
use das_place::Spot;

/// Seconds without a move after which a body stays as it is.
const STILL: f32 = 0.6;

/// A body that fell. It begins as it stood, and comes to rest on whatever is there.
pub struct Fallen {
    limp: Limp,
    /// Where it stood. Its bones are seen from there, also after it slid away.
    pub spot: Spot,
    /// Seconds since it fell.
    pub age: f32,
}

impl Fallen {
    /// `spot` and `pose` are as it was drawn last. `velocity` is its own, and `push` that of what hit it, both along the
    /// axes of its place.
    pub fn new(rig: &Rig, pose: &Pose, spot: Spot, velocity: Vec3, push: Vec3) -> Self {
        let inward = |way: Vec3| spot.turn.inverse().turn(way);
        let hit = pose.at[rig.len().min(3) - 1];
        Self { limp: Limp::new(rig, pose, inward(velocity), inward(push), hit), spot, age: 0.0 }
    }

    /// Keeps a bone so many metres from what it lies on. For a chest or a belly, which would sink in otherwise.
    #[must_use]
    pub fn thick(mut self, bone: usize, metres: f32) -> Self {
        self.limp.thicken(bone, metres);
        self
    }

    /// Tips it over to its right, or to its left with less than 0, so that it does not sink onto its own feet. Metres a
    /// second at its highest point.
    #[must_use]
    pub fn tipped(mut self, right: f32) -> Self {
        self.limp.tip(Vec3::X * right);
        self
    }

    /// One picture further. `gravity` and `ground` are those of its place.
    pub fn advance(
        &mut self,
        gravity: Vec3,
        seconds: f32,
        ground: impl Fn(DVec3, DVec3) -> Option<(DVec3, Vec3)>,
    ) {
        self.age += seconds;
        if self.limp.still >= STILL {
            return;
        }
        let (at, turn, back) = (self.spot.at, self.spot.turn, self.spot.turn.inverse());
        self.limp.fall(back.turn(gravity), seconds, |from, to| {
            let world = |point: Vec3| at + turn.turn(point).wide();
            let (hit, facing) = ground(world(from), world(to))?;
            Some((back.turn((hit - at).narrow()), back.turn(facing)))
        });
    }

    pub fn pose(&self, rig: &Rig) -> Pose {
        self.limp.pose(rig)
    }

    /// Gives the turn and the shift of every bone, for a body at [`spot`](Self::spot).
    pub fn bones(&self, rig: &Rig) -> Vec<(Quat, Vec3)> {
        self.pose(rig).bones(rig).collect()
    }
}
