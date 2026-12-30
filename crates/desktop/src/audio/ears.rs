//! Where a sound comes from, as two ears hear it.
//!
//! Chrome has two ways, and the browser's version of a game takes the better one for the few loud sounds. So does this:
//!
//! - **[`Way::Near`]:** the far ear hears it up to 0.7 ms later and duller, because the head is in between, and what is behind
//!   is duller than what is in front. Chrome plays recordings of a real head for that. Here it is a delay and one filter for
//!   each ear, set to what Chrome was measured to do. See the test below for how close that is.
//! - **[`Way::Far`]:** only louder in one ear than in the other.

use super::{
    mixer::{BLOCK, curve},
    slide::Slide,
};
use das_math::{Vec3, asin, exp, sin_cos};
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, TAU};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    Near,
    Far,
}

/// Seconds that a direction takes to change.
const TURNS: f32 = 0.01;
/// Samples that a sound needs around a quarter of the head, divided by [`FRAC_PI_2`] + 1.
const HEAD: f32 = 13.6;
/// Samples that both ears wait, so that there is always one after the one that is read.
const LEAST: f32 = 2.0;
/// More than the longest way.
const PAST: usize = 64;
/// Between the low part, which goes round the head, and the high part, which does not.
const BETWEEN: f32 = 500.0;

/// What one ear hears.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Heard {
    /// How loud the low part is.
    pub loud: f32,
    /// How much of the high part is there, compared to the low one.
    pub high: f32,
    /// Samples later.
    pub late: f32,
}

/// What the left and the right ear hear of something in this direction: to the right, up, and back.
pub fn heard(way: Way, at: Vec3) -> [Heard; 2] {
    // Something right at the ear has no direction. Straight ahead is the same to both ears.
    let ahead = Vec3::new(0.0, 0.0, -1.0);
    let close = at.x.abs() < 0.02 && at.y.abs() < 0.02 && at.z.abs() < 0.02;
    let at = if close { ahead } else { at.direction_or(ahead) };
    #[cfg(fault = "left_is_right")]
    let at = Vec3::new(-at.x, at.y, at.z);
    match way {
        // The numbers are the ones that come closest to what was measured. `side` is 1 for something right in front of this ear.
        Way::Near => [-at.x, at.x].map(|side| {
            let loud = 2.7 + 1.7 * side - 0.3 * at.z;
            let high = -7.1 + 14.6 * side - 9.3 * side * side - 1.35 * at.z;
            let part = |decibels: f32| exp(decibels * 0.115_129_255);
            let far = (-side).clamp(0.0, 1.0);
            Heard { loud: part(loud), high: part(high - loud), late: LEAST + HEAD * (asin(far) + far) }
        }),
        Way::Far => {
            let flat = (at.x * at.x + at.z * at.z).sqrt();
            let side = if flat > 1e-6 { (at.x / flat).clamp(-1.0, 1.0) } else { 0.0 };
            let (right, left) = sin_cos((asin(side) / FRAC_PI_2 + 1.0) * FRAC_PI_4);
            [left, right].map(|loud| Heard { loud, high: 1.0, late: 0.0 })
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct Ear {
    loud: Slide,
    high: Slide,
    late: Slide,
    low: f32,
}

#[derive(Clone, Debug)]
pub struct Ears {
    way: Way,
    ears: [Ear; 2],
    /// What was heard before this block, and then this block.
    past: [f32; PAST + BLOCK],
}

impl Ears {
    pub fn new(way: Way, at: Vec3) -> Self {
        let ears = heard(way, at).map(|heard| Ear {
            loud: Slide::new(heard.loud, TURNS),
            high: Slide::new(heard.high, TURNS),
            late: Slide::new(heard.late, TURNS),
            low: 0.0,
        });
        Self { way, ears, past: [0.0; PAST + BLOCK] }
    }

    pub fn place(&mut self, at: Vec3) {
        for (ear, heard) in self.ears.iter_mut().zip(heard(self.way, at)) {
            ear.loud.to(heard.loud);
            ear.high.to(heard.high);
            ear.late.to(heard.late);
        }
    }

    pub fn add(&mut self, sound: &[f32; BLOCK], out: &mut [[f32; BLOCK]; 2]) {
        if self.way == Way::Far {
            for (ear, out) in self.ears.iter_mut().zip(out) {
                let loud = ear.loud.step();
                out.iter_mut().zip(sound).enumerate().for_each(|(i, (out, s))| *out += s * loud.at(i));
            }
            return;
        }
        self.past.copy_within(BLOCK.., 0);
        self.past[PAST..].copy_from_slice(sound);
        let pull = 1.0 - exp(-TAU * BETWEEN / das_sound::RATE as f32);
        for (ear, out) in self.ears.iter_mut().zip(out) {
            let (loud, high, late) = (ear.loud.step(), ear.high.step(), ear.late.step());
            for (i, out) in out.iter_mut().enumerate() {
                let at = (PAST + i) as f32 - late.at(i).clamp(LEAST, (PAST - 2) as f32);
                let from = at as usize;
                let [a, b, c, d] =
                    [from - 1, from, from + 1, from + 2].map(|i| self.past[i.min(PAST + BLOCK - 1)]);
                let sample = curve([a, b, c, d], at - from as f32);
                ear.low += (sample - ear.low) * pull;
                *out += (ear.low + (sample - ear.low) * high.at(i)) * loud.at(i);
            }
            // A silent sound must not become a tail of tiny numbers, which are slow.
            if ear.low.abs() < 1e-15 {
                ear.low = 0.0;
            }
        }
    }
}
