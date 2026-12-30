//! Keeps many loud sounds together from being more than a loudspeaker can do. All of it as in Chrome, whose compressor and
//! curve the browser's version of a game goes through, so that both sound alike.

use super::mixer::BLOCK;
use das_math::{asin, exp, ln, powf, sin};
use std::f32::consts::FRAC_PI_2;

/// Decibels above which it presses, and how many above that it takes until it presses with full force.
const FROM: f32 = -14.0;
const KNEE: f32 = 30.0;
/// So many decibels more become one.
const RATIO: f32 = 6.0;
/// Seconds to press, and to let go.
const ATTACK: f32 = 0.002;
const RELEASE: f32 = 0.18;
/// It hears everything 6 ms before the player does, so that it is there in time.
const AHEAD: usize = 288;
/// It thinks again after so many samples.
const STEP: usize = 32;

fn decibels(part: f32) -> f32 {
    ln(part) * 8.685_89
}

fn part(decibels: f32) -> f32 {
    exp(decibels * 0.115_129_255)
}

/// How loud something may be that is so loud.
#[derive(Clone, Copy)]
struct Curve {
    from: f32,
    bend: f32,
    /// Where the knee ends, and how loud that becomes, in decibels.
    knee: f32,
    end: [f32; 2],
}

impl Curve {
    fn new() -> Self {
        let from = part(FROM);
        // The bend that is as steep at the end of the knee as the line behind it.
        let steep = |bend: f32| {
            let at = part(FROM + KNEE);
            let to = at * 1.001;
            (decibels(bent(to, from, bend)) - decibels(bent(at, from, bend))) / (decibels(to) - decibels(at))
        };
        let (mut low, mut high, mut bend) = (0.1_f32, 10_000.0_f32, 5.0_f32);
        for _ in 0..15 {
            if steep(bend) < 1.0 / RATIO {
                high = bend;
            } else {
                low = bend;
            }
            bend = (low * high).sqrt();
        }
        let knee = part(FROM + KNEE);
        Self { from, bend, knee, end: [FROM + KNEE, decibels(bent(knee, from, bend))] }
    }

    fn of(&self, loud: f32) -> f32 {
        if loud < self.knee {
            bent(loud, self.from, self.bend)
        } else {
            part(self.end[1] + (decibels(loud) - self.end[0]) / RATIO)
        }
    }
}

fn bent(loud: f32, from: f32, bend: f32) -> f32 {
    if loud < from { loud } else { from + (1.0 - exp(-bend * (loud - from))) / bend }
}

pub struct Limit {
    curve: Curve,
    /// What it adds to everything, since it takes from what is loud.
    more: f32,
    past: [[f32; AHEAD]; 2],
    at: usize,
    /// How much it should leave of the sound, and how much it does.
    wants: f32,
    leaves: f32,
    /// The furthest that both were apart since it began to press. Below 0 when it does not press.
    apart: f32,
}

impl Limit {
    pub fn new() -> Self {
        let curve = Curve::new();
        let more = powf(1.0 / curve.of(1.0), 0.6);
        Self { curve, more, past: [[0.0; AHEAD]; 2], at: 0, wants: 1.0, leaves: 1.0, apart: -1.0 }
    }

    /// How quickly it moves for the next few samples: below 1 the part of the way down that it goes with each, and above 1 what it
    /// grows by.
    fn pace(&mut self, goal: f32) -> f32 {
        let apart = decibels(self.leaves / goal.max(1e-9));
        if goal > self.leaves {
            self.apart = -1.0;
            // The more it has to let go, the quicker.
            let x = 0.25 * (apart.clamp(-12.0, 0.0) + 12.0);
            let [a, b, c, d, e] = LETS_GO;
            let samples = RELEASE * das_sound::RATE as f32 * (a + x * (b + x * (c + x * (d + x * e))));
            part(5.0 / samples)
        } else {
            self.apart = self.apart.max(apart);
            1.0 - powf(0.25 / self.apart.max(0.5), 1.0 / (ATTACK * das_sound::RATE as f32))
        }
    }

    pub fn press(&mut self, ears: &mut [[f32; BLOCK]; 2]) {
        for from in (0..BLOCK).step_by(STEP) {
            let goal = asin(self.wants.clamp(0.0, 1.0)) / FRAC_PI_2;
            let pace = self.pace(goal);
            for i in from..from + STEP {
                let loud = ears[0][i].abs().max(ears[1][i].abs());
                let leave = if loud <= 1e-4 { 1.0 } else { self.curve.of(loud) / loud };
                if leave > self.wants {
                    // 2.5 ms for this many decibels.
                    let back = (-decibels(leave)).max(2.0) / (0.0025 * das_sound::RATE as f32);
                    self.wants += (leave - self.wants) * (part(back) - 1.0);
                } else {
                    self.wants = leave;
                }
                self.wants = self.wants.min(1.0);
                if pace < 1.0 {
                    self.leaves += (goal - self.leaves) * pace;
                } else {
                    self.leaves = (self.leaves * pace).min(1.0);
                }
                let leaves = self.more * sin(FRAC_PI_2 * self.leaves);
                for (ear, past) in ears.iter_mut().zip(&mut self.past) {
                    ear[i] = std::mem::replace(&mut past[self.at], ear[i]) * leaves;
                }
                self.at = (self.at + 1) % AHEAD;
            }
        }
    }

    /// Whether all its numbers are numbers.
    pub fn is_well(&self) -> bool {
        self.wants.is_finite() && self.leaves.is_finite() && self.apart.is_finite()
    }
}

/// How long it takes to let go, as a part of [`RELEASE`]: a curve through 0.09 far down, 0.16, 0.42, and 0.98 at the end, for
/// 0 to 3 with these before its powers.
const LETS_GO: [f32; 5] = [0.0900000, 0.0059888, 0.0504095, 0.0126554, 0.0009463];

/// The loudest that the last step takes, compared to the loudest that a loudspeaker can do.
const HEADROOM: f32 = 6.0;

/// Straight up to 0.6, and from there bent towards 0.97.
pub fn ceiling(sample: f32) -> f32 {
    #[cfg(fault = "loud_sounds_are_cut_off")]
    return sample;
    #[cfg(not(fault = "loud_sounds_are_cut_off"))]
    {
        let (from, most) = (0.6, 0.97);
        let far = sample.abs().min(HEADROOM);
        let over = ((far - from) / (most - from)).max(0.0);
        (far.min(from) + (most - from) * over / (1.0 + over)).copysign(sample)
    }
}
