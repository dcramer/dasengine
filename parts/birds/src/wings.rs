use crate::Bird;
use das_math::{Quat, Vec3, sin};
use das_model::Model;
use das_motion::{Pose, Rig};

/// The bones of a bird: `body`, `head` and `tail`, and with `.r` and `.l` after them `wing` and `tip`. The model has its
/// wings spread to the sides.
pub struct Wings {
    rig: Rig,
    head: usize,
    tail: usize,
    /// On the right and on the left.
    wings: [[usize; 2]; 2],
}

impl Wings {
    /// # Errors
    /// If a bone is missing. It says which.
    pub fn new(model: &Model) -> Result<Self, String> {
        let bone = |name: &str| {
            model.bone(name).ok_or_else(|| {
                let names: Vec<_> = model.bones.iter().map(|bone| bone.name.as_str()).collect();
                format!("a bird needs a bone {name}. This model has {}", names.join(", "))
            })
        };
        bone("body")?;
        Ok(Self {
            rig: Rig::new(model),
            head: bone("head")?,
            tail: bone("tail")?,
            wings: [[bone("wing.r")?, bone("tip.r")?], [bone("wing.l")?, bone("tip.l")?]],
        })
    }

    /// The bones of one bird, for `Loaded::show`.
    pub fn pose(&self, bird: &Bird) -> Vec<(Quat, Vec3)> {
        let rig = &self.rig;
        let mut pose = Pose::rest(rig);
        let spread = 1.0 - bird.folded;
        for ([wing, tip], side) in self.wings.into_iter().zip([1.0, -1.0]) {
            // The outer half comes a little later, as a wing bends.
            let up = (0.12 + 0.75 * bird.effort * sin(bird.stroke)) * spread;
            let bends = 0.65 * bird.effort * sin(bird.stroke - 1.1) * spread;
            let back = Quat::around(Vec3::Y, -1.35 * side * bird.folded);
            pose.turn(rig, wing, Quat::around(Vec3::Z, (up - 0.25 * bird.folded) * side) * back);
            let home = Quat::around(Vec3::Y, 2.75 * side * bird.folded);
            pose.turn(rig, tip, Quat::around(Vec3::Z, bends * side) * home);
        }
        pose.turn(rig, self.head, Quat::around(Vec3::X, -1.1 * bird.pecks));
        pose.turn(rig, self.tail, Quat::around(Vec3::X, 0.18 * bird.effort - 0.25 * bird.folded));
        pose.bones(rig).collect()
    }
}
