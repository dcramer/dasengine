use crate::{Pose, Rig, Spring3};
use das_asset::Take;
use das_math::{Quat, Vec3, acos, sin};

/// How quickly a body leaves its old movement for a new one, in swings a second. It takes about a third of a second.
const LEAVES: f32 = 1.6;

impl Pose {
    /// What a take says about a moment.
    pub fn of_take(rig: &Rig, take: &Take, seconds: f32) -> Self {
        Self::hanging(rig, &told(rig, take, seconds))
    }

    pub(crate) fn hanging(rig: &Rig, all: &[Hangs]) -> Self {
        let mut pose = Self::rest(rig);
        all.iter().enumerate().for_each(|(bone, now)| pose.hang(rig, bone, now.turn, now.shift));
        pose
    }

    /// Puts a bone where it hangs. Those before it have to be right already.
    fn hang(&mut self, rig: &Rig, bone: usize, turn: Quat, shift: Vec3) {
        (self.turn[bone], self.at[bone]) = match rig.parents[bone] {
            Some(parent) => {
                let above = self.turn[parent];
                let away = rig.rest[bone] - rig.rest[parent] + shift;
                ((above * turn).normalized(), self.at[parent] + above.turn(away))
            }
            None => (turn, rig.rest[bone] + shift),
        };
    }

    pub(crate) fn hanging_from(&self, rig: &Rig, bone: usize) -> Hangs {
        let (turn, shift) = self.hangs(rig, bone);
        Hangs { turn, shift }
    }

    /// The other way round: how a bone is turned and shifted, seen from the one it hangs on.
    fn hangs(&self, rig: &Rig, bone: usize) -> (Quat, Vec3) {
        match rig.parents[bone] {
            Some(parent) => {
                let above = self.turn[parent].inverse();
                let away = above.turn(self.at[bone] - self.at[parent]);
                ((above * self.turn[bone]).normalized(), away - (rig.rest[bone] - rig.rest[parent]))
            }
            None => (self.turn[bone], self.at[bone] - rig.rest[bone]),
        }
    }
}

/// How every bone hangs at a moment of a take.
pub(crate) fn told(rig: &Rig, take: &Take, seconds: f32) -> Vec<Hangs> {
    let hangs = |bone: usize| Hangs { turn: take.turn(bone, seconds), shift: Vec3::ZERO };
    let mut all: Vec<Hangs> = (0..rig.len()).map(hangs).collect();
    for (bone, _) in &take.shifts {
        if let Some(now) = all.get_mut(*bone) {
            now.shift = take.shift(*bone, seconds);
        }
    }
    all
}

/// A turn as an axis that is as long as the angle.
fn axis(turn: Quat) -> Vec3 {
    let turn = if turn.w < 0.0 { Quat { x: -turn.x, y: -turn.y, z: -turn.z, w: -turn.w } } else { turn };
    let axis = Vec3::new(turn.x, turn.y, turn.z);
    let half = acos(turn.w.min(1.0));
    // A small angle is as large as its sine.
    if half < 1e-3 { axis * 2.0 } else { axis * (2.0 * half / sin(half)) }
}

fn turn_of(axis: Vec3) -> Quat {
    let angle = axis.length();
    if angle < 1e-6 { Quat::NONE } else { Quat::around(axis * (1.0 / angle), angle) }
}

/// How a bone is turned and shifted, seen from the one it hangs on.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Hangs {
    pub(crate) turn: Quat,
    pub(crate) shift: Vec3,
}

impl Hangs {
    /// How fast it turned and moved to get here from there. `quick` is one over the seconds between them.
    fn speed_from(self, before: Self, quick: f32) -> [Vec3; 2] {
        [axis(self.turn * before.turn.inverse()) * quick, (self.shift - before.shift) * quick]
    }
}

#[derive(Clone, Copy, Debug, Default)]
struct Bone {
    /// Where it was meant to be in the last picture.
    meant: Hangs,
    /// Where it was shown then, and in the picture before.
    shown: Hangs,
    before: Hangs,
    /// How fast it turned and moved when its movement changed.
    speed: [Vec3; 2],
    /// How far what is shown is from what is meant.
    off_turn: Spring3,
    off_shift: Spring3,
}

/// Makes one movement flow into the next. A body that changes its movement keeps its swing and gives it up little by
/// little, so nothing jumps and only one movement has to be worked out at a time.
#[derive(Clone, Debug, Default)]
pub struct Flow {
    bones: Vec<Bone>,
    /// Pictures since the movement changed.
    since: u32,
    /// Seconds since then.
    after: f32,
    /// How long the last picture was shown.
    seconds: f32,
}

/// After so many seconds nothing is left of the old movement: less than a thousandth of a degree.
const GONE: f32 = 2.0;

impl Flow {
    /// The next pose belongs to another movement.
    pub fn change(&mut self) {
        (self.since, self.after) = (0, 0.0);
    }

    /// Takes the pose that is meant, and makes it the one to show.
    pub fn smooth(&mut self, rig: &Rig, pose: &mut Pose, seconds: f32) {
        let hangs = |bone: usize| {
            let (turn, shift) = pose.hangs(rig, bone);
            Hangs { turn, shift }
        };
        let mut all: Vec<Hangs> = (0..rig.len()).map(hangs).collect();
        self.smooth_all(&mut all, seconds);
        all.iter().enumerate().for_each(|(bone, now)| pose.hang(rig, bone, now.turn, now.shift));
    }

    pub(crate) fn smooth_all(&mut self, all: &mut [Hangs], seconds: f32) {
        if self.bones.len() != all.len() {
            // Nothing was shown before.
            let bone = |now: &Hangs| Bone { meant: *now, shown: *now, before: *now, ..Bone::default() };
            self.bones = all.iter().map(bone).collect();
            (self.since, self.after, self.seconds) = (2, GONE, seconds);
            return;
        }
        let quick = 1.0 / seconds.max(1e-3);
        let quick_before = 1.0 / self.seconds.max(1e-3);
        self.after += seconds;
        for (bone, now) in self.bones.iter_mut().zip(all) {
            let meant = *now;
            if self.since == 0 && !cfg!(fault = "movements_are_cut_hard") {
                // It goes on as it did. How fast the new movement is shows only in the next picture.
                bone.speed = bone.shown.speed_from(bone.before, quick_before);
                let goes_on = turn_of(bone.speed[0] * seconds) * bone.shown.turn;
                bone.off_turn = Spring3::at(axis(goes_on * meant.turn.inverse()));
                bone.off_shift = Spring3::at(bone.shown.shift + bone.speed[1] * seconds - meant.shift);
            } else if self.after < GONE {
                if self.since == 1 {
                    let own = meant.speed_from(bone.meant, quick);
                    bone.off_turn.speed = bone.speed[0] - own[0];
                    bone.off_shift.speed = bone.speed[1] - own[1];
                }
                bone.off_turn.follow(Vec3::ZERO, LEAVES, 1.0, seconds);
                bone.off_shift.follow(Vec3::ZERO, LEAVES, 1.0, seconds);
            }
            if self.after < GONE {
                now.turn = (turn_of(bone.off_turn.value) * meant.turn).normalized();
                now.shift = meant.shift + bone.off_shift.value;
            }
            (bone.meant, bone.before, bone.shown) = (meant, bone.shown, *now);
        }
        self.since = self.since.saturating_add(1);
        self.seconds = seconds;
    }
}

/// Plays takes, one at a time, and flows from each into the next.
#[derive(Clone, Debug, Default)]
pub struct Player {
    take: Option<usize>,
    /// Seconds into the take.
    pub at: f32,
    /// Plays so many times as fast as it was recorded.
    pub speed: f32,
    loops: bool,
    ended: bool,
    flow: Flow,
}

impl Player {
    /// Plays a take from its start, unless it is playing already.
    pub fn play(&mut self, take: usize, loops: bool) {
        if self.take != Some(take) || self.ended && !self.loops && loops {
            self.start(take, loops);
        }
    }

    /// Plays a take from its start in any case.
    pub fn start(&mut self, take: usize, loops: bool) {
        (self.take, self.at, self.speed, self.loops, self.ended) = (Some(take), 0.0, 1.0, loops, false);
        self.flow.change();
    }

    /// Walks with the one of these takes that fits `pace`, in metres a second, and plays it so fast that the feet do not
    /// slide. From one walk to the next, the feet stay in step.
    pub fn walk(&mut self, takes: &[Take], walks: &[usize], pace: f32) {
        let own = |take: usize| takes.get(take).map_or(0.0, |take| take.pace);
        let fit = |take: usize| {
            let ratio = pace.max(0.05) / own(take);
            if ratio > 1.0 { ratio } else { 1.0 / ratio }
        };
        let walks = walks.iter().copied().filter(|take| own(*take) > 0.0);
        let Some(best) = walks.min_by(|a, b| fit(*a).total_cmp(&fit(*b))) else { return };
        // Without this a pace between two walks would change them all the time.
        let stays = self.take.filter(|take| own(*take) > 0.0 && self.loops && fit(*take) < fit(best) * 1.15);
        let take = stays.unwrap_or(best);
        if self.take != Some(take) {
            let step = self.take.filter(|old| self.loops && own(*old) > 0.0);
            let part = step.map_or(0.0, |old| self.at / takes[old].seconds().max(1e-3));
            self.start(take, true);
            self.at = part * takes[take].seconds();
        }
        self.speed = pace.max(0.0) / own(take);
    }

    /// Which take is playing.
    pub fn take(&self) -> Option<usize> {
        self.take
    }

    /// Whether a take that does not loop is over. It stays in its last moment.
    pub fn ended(&self) -> bool {
        self.ended
    }

    /// The pose after some more seconds.
    pub fn step(&mut self, rig: &Rig, takes: &[Take], seconds: f32) -> Pose {
        let seconds = if seconds.is_finite() { seconds.clamp(0.0, 0.25) } else { 0.0 };
        let Some(take) = self.take.and_then(|take| takes.get(take)) else { return Pose::rest(rig) };
        let long = take.seconds();
        self.at += seconds * if self.speed.is_finite() { self.speed } else { 0.0 };
        if self.at >= long {
            self.ended = !self.loops;
            self.at = if self.loops && long > 0.0 { self.at % long } else { long };
        }
        let mut all = told(rig, take, self.at.max(0.0));
        self.flow.smooth_all(&mut all, seconds);
        Pose::hanging(rig, &all)
    }
}
