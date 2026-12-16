use das_math::{Quat, Vec3, acos};
use das_model::{Bone, Model};

/// The bones of a model at rest, ready for quick work.
#[derive(Clone, Debug, PartialEq)]
pub struct Rig {
    pub parents: Vec<Option<usize>>,
    /// Where each bone turns, in the model.
    pub rest: Vec<Vec3>,
    /// For each bone, everything that hangs on it, itself first.
    hang: Vec<Vec<usize>>,
}

impl Rig {
    pub fn new(model: &Model) -> Self {
        Self::of(&model.bones)
    }

    /// The same for the bones of an imported model.
    pub fn of(bones: &[Bone]) -> Self {
        let parents: Vec<_> = bones.iter().map(|bone| bone.parent).collect();
        let mut hang: Vec<Vec<usize>> = (0..parents.len()).map(|bone| vec![bone]).collect();
        for bone in 0..parents.len() {
            let mut above = parents[bone];
            while let Some(parent) = above {
                hang[parent].push(bone);
                above = parents[parent];
            }
        }
        Self { parents, rest: bones.iter().map(|bone| bone.at).collect(), hang }
    }

    pub fn len(&self) -> usize {
        self.rest.len()
    }

    pub fn is_empty(&self) -> bool {
        self.rest.is_empty()
    }
}

/// Where the bones are now, in the model's own space. Work from the middle of the body outwards.
#[derive(Clone, Debug, PartialEq)]
pub struct Pose {
    pub at: Vec<Vec3>,
    pub turn: Vec<Quat>,
}

impl Pose {
    pub fn rest(rig: &Rig) -> Self {
        Self { at: rig.rest.clone(), turn: vec![Quat::NONE; rig.len()] }
    }

    /// Moves a bone and all that hangs on it.
    pub fn shift(&mut self, rig: &Rig, bone: usize, by: Vec3) {
        for i in &rig.hang[bone] {
            self.at[*i] += by;
        }
    }

    /// Turns a bone around its joint, with all that hangs on it.
    pub fn turn(&mut self, rig: &Rig, bone: usize, by: Quat) {
        let joint = self.at[bone];
        for i in &rig.hang[bone] {
            self.at[*i] = joint + by.turn(self.at[*i] - joint);
            self.turn[*i] = (by * self.turn[*i]).normalized();
        }
    }

    /// Where a point of the resting model is now, if `bone` carries it.
    pub fn point(&self, rig: &Rig, bone: usize, rest: Vec3) -> Vec3 {
        self.at[bone] + self.turn[bone].turn(rest - rig.rest[bone])
    }

    /// Bends two joints so that `tip`, a point of the resting model on the bone `lower`, comes to `goal`. The
    /// joint between them points towards `bend`. If the goal is too far away, it reaches as far as it can.
    pub fn reach(&mut self, rig: &Rig, [upper, lower]: [usize; 2], tip: Vec3, goal: Vec3, bend: Vec3) {
        let root = self.at[upper];
        let (a, b) = (root.distance(self.at[lower]), rig.rest[lower].distance(tip));
        let way = goal - root;
        let far = way.length().max(1e-4);
        let way = way.direction_or(-Vec3::Y);
        let aside = bend.along_plane(way).direction_or(way.cross(Vec3::X).direction_or(Vec3::Z));
        #[cfg(fault = "limbs_bend_backwards")]
        let aside = -aside;
        // The angle at the root, from the three sides.
        let c = ((a * a + far * far - b * b) / (2.0 * a * far)).clamp(-1.0, 1.0);
        let s = (1.0 - c * c).max(0.0).sqrt();
        let joint = root + way * (a * c) + aside * (a * s);
        let now = (self.at[lower] - root).direction_or(way);
        self.turn(rig, upper, Quat::between(now, (joint - root).direction_or(way)));
        let end = self.point(rig, lower, tip);
        let now = (end - self.at[lower]).direction_or(way);
        let wanted = (root + way * far - self.at[lower]).direction_or(way);
        self.turn(rig, lower, Quat::between(now, wanted));
    }

    /// Turns a bone until its turn in the model is `goal`, but never by more than `most` radians.
    pub fn face(&mut self, rig: &Rig, bone: usize, goal: Quat, most: f32) {
        let by = goal * self.turn[bone].inverse();
        let angle = 2.0 * acos(by.w.abs().clamp(0.0, 1.0));
        let by = if angle > most { Quat::NONE.blend(by, most / angle) } else { by };
        self.turn(rig, bone, by);
    }

    /// What a renderer needs: the turn and the shift that take each resting bone to where it is now.
    pub fn bones<'a>(&'a self, rig: &'a Rig) -> impl Iterator<Item = (Quat, Vec3)> + 'a {
        rig.rest
            .iter()
            .zip(self.at.iter().zip(&self.turn))
            .map(|(rest, (at, turn))| (*turn, *at - turn.turn(*rest)))
    }

    /// Part of the way to another pose.
    pub fn blend(&mut self, other: &Self, amount: f32) {
        for (at, to) in self.at.iter_mut().zip(&other.at) {
            *at = at.blend(*to, amount);
        }
        for (turn, to) in self.turn.iter_mut().zip(&other.turn) {
            *turn = turn.blend(*to, amount);
        }
    }
}
