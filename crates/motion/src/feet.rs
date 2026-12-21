use das_math::{DVec3, Quat, Vec3, cos, powf, sin};
use std::f32::consts::{PI, TAU};

/// Where a foot belongs and when it moves.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Foot {
    /// Where it stands at rest, in the model.
    pub home: Vec3,
    /// Its turn in a step of the whole body, from 0 to 1. Two legs have 0 and 0.5.
    pub offset: f32,
}

/// How something walks.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Gait {
    /// Metres that the body goes with every foot moved once, at a slow and at a quick pace.
    pub stride: [f32; 2],
    /// Metres a second at which a quick pace begins.
    pub quick: f32,
    /// The share of time that a foot is in the air at a slow and at a quick pace.
    pub air: [f32; 2],
    /// How high feet are lifted at a slow and at a quick pace, in metres.
    pub lift: [f32; 2],
    /// How much nearer to the middle feet come down at a quick pace. 0 for creatures, about 0.6 for people.
    pub narrow: f32,
    /// How far up and down it looks for the ground, from where the foot belongs.
    pub reach: f32,
    /// A foot that is this far from home steps back, even when the body stands still.
    pub loose: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct State {
    at: DVec3,
    from: DVec3,
    /// From 0 to 1 through the air. 1 on the ground.
    swing: f32,
    /// Seconds that this step takes.
    takes: f32,
    up: Vec3,
}

/// See [`Feet::sway`].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sway {
    /// Up, from -1 to 1 when somebody walks. Who runs goes further.
    pub rise: f32,
    /// To the right, over the foot that stands. From -1 to 1.
    pub aside: f32,
    /// 1 when the right foot is furthest ahead, and -1 when the left one is. For hips, shoulders and arms.
    pub ahead: f32,
}

fn smooth(part: f32) -> f32 {
    let part = part.clamp(0.0, 1.0);
    part * part * (3.0 - 2.0 * part)
}

/// The feet of one body. A foot that stands does not slide.
#[derive(Clone, Debug, PartialEq)]
pub struct Feet {
    states: Vec<State>,
    /// Goes from 0 to 1 while every foot moves once.
    pub phase: f32,
    /// 0 when it stands, 1 when it walks.
    pub going: f32,
    walks: bool,
    /// From 0, slow, to 1, quick.
    pace: f32,
    /// The share of time that a foot is in the air.
    air: f32,
    /// 1 when the toes point where the body goes, -1 when the heels do.
    ahead: f32,
    offsets: Vec<f32>,
    /// Nobody has asked yet where the ground is.
    new: bool,
}

impl Feet {
    /// Standing at home around a body.
    pub fn new(feet: &[Foot], at: DVec3, turn: Quat) -> Self {
        let state = |foot: &Foot| {
            let at = at + turn.turn(foot.home).wide();
            State { at, from: at, swing: 1.0, takes: 0.2, up: turn.up() }
        };
        Self {
            states: feet.iter().map(state).collect(),
            phase: 0.0,
            going: 0.0,
            walks: false,
            pace: 0.0,
            air: 0.4,
            ahead: 1.0,
            offsets: feet.iter().map(|foot| foot.offset).collect(),
            new: true,
        }
    }

    /// One picture further. `at` and `turn` are the body's, in its place, and `velocity` is along the ground
    /// there. `ground` is asked for the first solid point on a line, and which way it faces.
    #[expect(
        clippy::too_many_arguments,
        reason = "a body's motion is this many things, and they change together"
    )]
    pub fn walk(
        &mut self,
        feet: &[Foot],
        gait: &Gait,
        at: DVec3,
        turn: Quat,
        velocity: Vec3,
        on_ground: bool,
        seconds: f32,
        ground: impl Fn(DVec3, DVec3) -> Option<(DVec3, Vec3)>,
    ) {
        let up = turn.up();
        let along = velocity.along_plane(up);
        let speed = along.length();
        let pace = (speed / gait.quick.max(0.1)).clamp(0.0, 1.0);
        let mix = |[slow, quick]: [f32; 2]| slow + (quick - slow) * pace;
        // Feet cannot move quicker than this many times a second.
        // Very slow bodies also take shorter steps.
        let short = 0.55 + 0.45 * (speed / (gait.quick * 0.35).max(0.1)).min(1.0);
        // Steps get longer slowly at first and quickly later. For people this gives 1.3 strides a second at a slow run and 1.5 at
        // a quick one, as measured: see "How people run" in docs/research/simulation-systems.md.
        let [slow, quick] = gait.stride;
        let stride = slow + (quick - slow) * powf(pace, 1.5);
        let whole = (stride * short / speed.max(0.01)).max(0.24);
        let air = mix(gait.air).clamp(0.1, 0.9);
        // Only who really runs brings their heels up.
        let high_at = gait.lift[0] + (gait.lift[1] - gait.lift[0]) * smooth((pace - 0.3) / 0.5);
        let walks = speed > 0.35 && on_ground;
        let goal = if walks { 1.0 } else { 0.0 };
        // Both change slowly, so that nothing jumps when somebody starts to run.
        let share = (seconds * 10.0).min(1.0);
        self.pace += (pace - self.pace) * share;
        self.air += (air - self.air) * share;
        if walks {
            let faces = turn.turn(-Vec3::Z);
            self.ahead += (along.direction_or(faces).dot(faces) - self.ahead) * share;
        }
        self.going += (goal - self.going) * (seconds * 8.0).min(1.0);
        let mut before = self.phase;
        if walks && !self.walks {
            // The foot that is furthest behind goes first, and right away.
            let behind = |state: &State, foot: &Foot| {
                (state.at - at).narrow().dot(along) - turn.turn(foot.home).dot(along)
            };
            let all = self.states.iter().zip(feet).map(|(state, foot)| (behind(state, foot), foot.offset));
            if let Some((_, offset)) = all.min_by(|a, b| a.0.total_cmp(&b.0)) {
                (self.phase, before) = (offset, offset - 1e-3);
            }
        }
        self.walks = walks;
        if walks {
            self.phase = (self.phase + seconds / whole).fract();
        }
        if self.states.len() != feet.len() || self.states.iter().any(|foot| foot.at.distance(at) > 8.0) {
            let (pace, air, ahead) = (self.pace, self.air, self.ahead);
            *self = Self {
                phase: self.phase,
                going: self.going,
                walks,
                pace,
                air,
                ahead,
                ..Self::new(feet, at, turn)
            };
        }
        let steps = self.states.iter().filter(|state| state.swing < 1.0).count();
        let mut free = (feet.len() / 2).max(1).saturating_sub(steps);
        let new = std::mem::take(&mut self.new) && on_ground;
        for (state, foot) in self.states.iter_mut().zip(feet) {
            let reach = up * gait.reach;
            if new && let Some((land, facing)) = ground(state.at + reach.wide(), state.at - reach.wide()) {
                (state.at, state.from, state.up) = (land, land, facing);
            }
            let home = turn.turn(foot.home);
            if !on_ground {
                // Hanging, a little drawn in.
                let hang = at + (home + up * (gait.lift[1] * 0.6) + along * 0.01).wide();
                let share = f64::from((seconds * 14.0).min(1.0));
                *state = State { at: state.at.blend(hang, share), swing: 1.0, up, ..*state };
                state.from = state.at;
                continue;
            }
            let own = |phase: f32| (phase + 2.0 - foot.offset).fract();
            let starts = walks && own(self.phase) < own(before);
            let off = (state.at - at).narrow().distance(home);
            let lost = !walks && off > gait.loose && free > 0;
            if state.swing >= 1.0
                && (starts
                    || lost
                    || off > (gait.loose * 6.0).max(if walks { whole * speed * 0.6 } else { 0.0 }))
            {
                (state.swing, state.from) = (0.0, state.at);
                state.takes = if walks { whole * air } else { 0.22 };
                free = free.saturating_sub(1);
            }
            #[cfg(fault = "feet_slide")]
            if state.swing >= 1.0 && walks {
                state.at += (along * seconds * 0.2).wide();
            }
            if state.swing < 1.0 {
                let swing = state.swing + seconds / state.takes.max(0.05);
                // Below 0 when it came down between two pictures. Without that it would land as far ahead as the body went since.
                let left = state.takes * (1.0 - swing);
                state.swing = swing.min(1.0);
                // It lands ahead of home by less than half of what the body goes while it stands. Who runs lands closer.
                let lands = 0.44 - 0.10 * pace;
                let ahead = if walks { along * (left + whole * (1.0 - air) * lands) } else { along * left };
                let home =
                    turn.turn(Vec3::new(foot.home.x * (1.0 - gait.narrow * pace), foot.home.y, foot.home.z));
                let wanted = at + (home + ahead).wide();
                let (land, facing) =
                    ground(wanted + reach.wide(), wanted - reach.wide()).unwrap_or((wanted, up));
                let s = state.swing;
                let eased = s * s * (3.0 - 2.0 * s);
                // Highest soon after it leaves the ground, and gentle when it comes down.
                let early = powf(s, 0.85 - 0.2 * pace);
                let high = powf(sin(early * PI).max(0.0), 1.0 + s * 0.2) * high_at;
                state.at = state.from.blend(land, f64::from(eased)) + (up * high).wide();
                state.up = state.up.blend(facing, s).direction_or(up);
            }
        }
    }

    /// Where a foot is, in the place.
    pub fn at(&self, foot: usize) -> DVec3 {
        self.states[foot].at
    }

    /// Which way the ground under it faces.
    pub fn up(&self, foot: usize) -> Vec3 {
        self.states[foot].up
    }

    /// 0 on the ground, 1 in the middle of a step.
    pub fn lifted(&self, foot: usize) -> f32 {
        sin(self.states[foot].swing * PI).max(0.0)
    }

    /// 0 at a slow pace, and 1 at a quick one.
    pub fn pace(&self) -> f32 {
        self.pace
    }

    /// How much of the body stands on a foot, from 0 to 1. It changes little by little, also before it comes down.
    pub fn weight(&self, foot: usize) -> f32 {
        let swing = self.states[foot].swing;
        smooth((swing - 0.4) / 0.6).max(smooth(1.0 - swing / 0.35))
    }

    /// Feet that came down in this picture. For steps that can be heard.
    pub fn landed(&self) -> impl Iterator<Item = usize> + '_ {
        let landed =
            |(i, state): (usize, &State)| (state.swing == 1.0 && state.from != state.at).then_some(i);
        self.states.iter().enumerate().filter_map(landed)
    }

    /// Call after [`landed`](Self::landed), so that a step is heard once.
    pub fn hush(&mut self) {
        for state in self.states.iter_mut().filter(|state| state.swing == 1.0) {
            state.from = state.at;
        }
    }

    /// How far a foot of somebody who walks is rolled, in radians: above 0 with the heel up, and below 0 with the toes
    /// up. It comes down on its heel, lies flat, and leaves over its toes. Who runs kicks the heel up high.
    pub fn roll(&self, foot: usize) -> f32 {
        let state = &self.states[foot];
        // From 0 to 1 while it stands, and from 1 to 2 through the air.
        let time = if state.swing < 1.0 {
            1.0 + state.swing
        } else {
            let own = (self.phase + 2.0 - self.offsets[foot]).fract();
            ((own - self.air) / (1.0 - self.air)).clamp(0.0, 1.0)
        };
        let runs = smooth((self.pace - 0.25) / 0.4);
        // Measured on people who walk: the heel stays down until the foot is well behind.
        let mix = |walk: f32, run: f32| walk + (run - walk) * runs;
        let at = |time: f32| {
            let keys = [
                (0.0, mix(-0.40, -0.12)),
                (mix(0.18, 0.12), 0.0),
                (mix(0.72, 0.42), 0.0),
                (1.0, mix(0.42, 0.85)),
                (mix(1.30, 1.28), mix(1.02, 1.25)),
                (mix(1.78, 1.72), 0.0),
                (1.96, mix(-0.40, -0.12)),
                (2.0, mix(-0.40, -0.12)),
            ];
            let next = keys.iter().position(|key| key.0 > time).unwrap_or(keys.len() - 1).max(1);
            let ((from, a), (to, b)) = (keys[next - 1], keys[next]);
            a + (b - a) * smooth((time - from) / (to - from))
        };
        // Backward it is the same the other way round, and smaller: toes first, and off over the heel.
        let turned = if time < 1.0 { 1.0 - time } else { 3.0 - time };
        let roll = at(time) * self.ahead.max(0.0) + at(turned) * 0.6 * (-self.ahead).max(0.0);
        #[cfg(fault = "feet_do_not_roll")]
        let roll = roll * 0.0;
        roll * self.going
    }

    /// How the middle of the body moves with the steps. The foot with the offset 0 should be on the right.
    pub fn sway(&self) -> Sway {
        // The middle of the time that the right foot stands.
        let middle = self.air + (1.0 - self.air) * 0.5;
        // Who walks is highest over a foot that stands, and who runs is lowest there.
        let bounce = 1.0 - 2.8 * smooth((self.pace - 0.25) / 0.35);
        let aside = cos((self.phase - middle) * TAU) * self.going;
        #[cfg(fault = "weight_on_the_wrong_foot")]
        let aside = -aside;
        Sway {
            rise: cos((self.phase - middle) * 2.0 * TAU) * bounce * self.going,
            aside,
            ahead: cos((self.phase - self.air) * TAU) * self.going,
        }
    }
}
