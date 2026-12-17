use das_math::{DVec3, Quat, Vec3, cos, sin};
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
    /// How high feet are lifted, in metres.
    pub lift: f32,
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

/// The feet of one body. A foot that stands does not slide.
#[derive(Clone, Debug, PartialEq)]
pub struct Feet {
    states: Vec<State>,
    /// Goes from 0 to 1 while every foot moves once.
    pub phase: f32,
    /// 0 when it stands, 1 when it walks.
    pub going: f32,
    walks: bool,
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
        Self { states: feet.iter().map(state).collect(), phase: 0.0, going: 0.0, walks: false, new: true }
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
        let whole = (mix(gait.stride) * short / speed.max(0.01)).max(0.24);
        let air = mix(gait.air).clamp(0.1, 0.9);
        let walks = speed > 0.35 && on_ground;
        let goal = if walks { 1.0 } else { 0.0 };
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
            *self = Self { phase: self.phase, going: self.going, walks, ..Self::new(feet, at, turn) };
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
                let hang = at + (home + up * (gait.lift * 0.8) + along * 0.01).wide();
                let share = f64::from((seconds * 14.0).min(1.0));
                *state = State { at: state.at.blend(hang, share), swing: 1.0, up, ..*state };
                state.from = state.at;
                continue;
            }
            let own = |phase: f32| (phase + 2.0 - foot.offset).fract();
            let starts = walks && own(self.phase) < own(before);
            let off = (state.at - at).narrow().distance(home);
            let lost = !walks && off > gait.loose && free > 0;
            if state.swing >= 1.0 && (starts || lost || off > gait.loose * 6.0) {
                (state.swing, state.from) = (0.0, state.at);
                state.takes = if walks { whole * air } else { 0.22 };
                free = free.saturating_sub(1);
            }
            #[cfg(fault = "feet_slide")]
            if state.swing >= 1.0 && walks {
                state.at += (along * seconds * 0.2).wide();
            }
            if state.swing < 1.0 {
                state.swing = (state.swing + seconds / state.takes.max(0.05)).min(1.0);
                let left = state.takes * (1.0 - state.swing);
                // It lands ahead of home by half of what the body goes while it stands.
                let ahead = if walks { along * (left + whole * (1.0 - air) * 0.5) } else { along * left };
                let wanted = at + (home + ahead).wide();
                let (land, facing) =
                    ground(wanted + reach.wide(), wanted - reach.wide()).unwrap_or((wanted, up));
                let s = state.swing;
                let eased = s * s * (3.0 - 2.0 * s);
                let high = sin(s * PI) * gait.lift * (0.5 + 0.5 * pace);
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

    /// How far the middle of the body is up (from -1 to 1) and to the right as it walks.
    pub fn sway(&self) -> (f32, f32) {
        (-cos(self.phase * 2.0 * TAU) * self.going, sin(self.phase * TAU) * self.going)
    }
}
