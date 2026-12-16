//! Bones and recorded movement of imported models.

use das_math::{Quat, Vec3};

/// Something that can turn, with everything that hangs on it.
#[derive(Clone, Debug, PartialEq)]
pub struct Bone {
    pub name: String,
    /// The bone it hangs on. Always earlier in the list.
    pub parent: Option<usize>,
    /// Where it turns, when the model is at rest.
    pub at: Vec3,
}

/// Pictures of a movement in a second. What is between two of them is worked out.
pub const PER_SECOND: f32 = 30.0;

/// Movement that was recorded from an actor or made in another program, for the bones of one model.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Take {
    pub name: String,
    /// How many moments there are, at least one, [`PER_SECOND`].
    pub moments: usize,
    /// How fast it walks, in metres a second, if it is played at its own speed. 0 for what stays in one place. The body
    /// itself never gets anywhere in a take, because the game says where it is.
    pub pace: f32,
    /// For each bone how it is turned, seen from the bone it hangs on. One for each moment, or a single one for a bone that
    /// keeps still.
    pub turns: Vec<Vec<[i16; 4]>>,
    /// Bones that also move away from where they hang, and how far in each moment. Most often only the hips.
    pub shifts: Vec<(usize, Vec<Vec3>)>,
}

/// The turn in small numbers. It is off by less than a hundredth of a degree.
pub fn small_turn(turn: Quat) -> [i16; 4] {
    [turn.x, turn.y, turn.z, turn.w].map(|v| (v.clamp(-1.0, 1.0) * 32767.0).round() as i16)
}

fn large_turn(small: [i16; 4]) -> Quat {
    let [x, y, z, w] = small.map(|v| f32::from(v) / 32767.0);
    Quat { x, y, z, w }.normalized()
}

impl Take {
    pub fn seconds(&self) -> f32 {
        self.moments.saturating_sub(1) as f32 / PER_SECOND
    }

    /// The two moments around a time, and how far it is from the first to the second.
    fn between(&self, seconds: f32) -> (usize, usize, f32) {
        let last = self.moments.saturating_sub(1);
        let at = (seconds * PER_SECOND).clamp(0.0, last as f32);
        let first = at as usize;
        (first, (first + 1).min(last), at - first as f32)
    }

    /// How a bone is turned at a time, seen from the bone it hangs on.
    pub fn turn(&self, bone: usize, seconds: f32) -> Quat {
        let Some(all) = self.turns.get(bone).filter(|all| !all.is_empty()) else { return Quat::NONE };
        let (first, second, part) = self.between(seconds);
        let get = |moment: usize| large_turn(all[moment.min(all.len() - 1)]);
        if all.len() == 1 { get(0) } else { get(first).blend(get(second), part) }
    }

    /// How far a bone is from where it hangs at a time, along the axes of the bone it hangs on.
    pub fn shift(&self, bone: usize, seconds: f32) -> Vec3 {
        let Some((_, all)) = self.shifts.iter().find(|(number, all)| *number == bone && !all.is_empty())
        else {
            return Vec3::ZERO;
        };
        let (first, second, part) = self.between(seconds);
        let get = |moment: usize| all[moment.min(all.len() - 1)];
        get(first).blend(get(second), part)
    }
}
