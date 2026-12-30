//! A number that never jumps, because a jump in loudness is heard as a click.

use super::mixer::BLOCK;
use das_math::exp;

#[derive(Clone, Copy, Debug, Default)]
pub struct Slide {
    now: f32,
    goal: f32,
    /// The part of the way to the goal that it goes in one block.
    pull: f32,
}

/// What it does within one block: straight from here to there.
#[derive(Clone, Copy, Debug)]
pub struct Ramp {
    pub from: f32,
    pub step: f32,
}

impl Ramp {
    pub fn is_flat(self) -> bool {
        self.step == 0.0
    }

    /// At this sample of the block. The first one has moved already, and the last one is there.
    pub fn at(self, i: usize) -> f32 {
        self.from + self.step * (i + 1) as f32
    }

    pub fn end(self) -> f32 {
        self.at(BLOCK - 1)
    }
}

impl Slide {
    /// Stands there, and later goes 63 % of any way within so many seconds.
    pub fn new(at: f32, seconds: f32) -> Self {
        let pull = 1.0 - exp(-(BLOCK as f32) / (seconds * das_sound::RATE as f32));
        Self { now: at, goal: at, pull }
    }

    pub fn to(&mut self, goal: f32) {
        self.goal = goal;
    }

    pub fn jump(&mut self, there: f32) {
        (self.now, self.goal) = (there, there);
    }

    pub fn now(&self) -> f32 {
        self.now
    }

    pub fn goal(&self) -> f32 {
        self.goal
    }

    /// Goes on by one block.
    pub fn step(&mut self) -> Ramp {
        let from = self.now;
        let way = self.goal - from;
        // The last hundred thousandth is not heard, and would take forever.
        self.now =
            if way.abs() <= 1e-5 * self.goal.abs().max(1.0) { self.goal } else { from + way * self.pull };
        Ramp { from, step: (self.now - from) / BLOCK as f32 }
    }
}
