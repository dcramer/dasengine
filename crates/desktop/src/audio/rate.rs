//! From 48,000 samples a second to what a loudspeaker takes. A sound keeps its pitch that way.

use das_math::{cos, sin};
use std::f32::consts::PI;

/// Samples that each new one is made of.
const WIDE: usize = 32;
/// Places between two samples for which the weights are known. Between those it is a straight line.
const PLACES: usize = 256;

pub struct Rate {
    /// Samples of ours for each one of theirs.
    step: f64,
    /// Where the next one is, after the middle of what is kept.
    at: f64,
    /// `None` when both rates are the same.
    weights: Option<Vec<[f32; WIDE]>>,
    /// Twice after each other, so that all are in one piece wherever the newest is.
    past: [[f32; 2 * WIDE]; 2],
    newest: usize,
}

impl Rate {
    pub fn to(rate: u32) -> Self {
        #[cfg(fault = "every_loudspeaker_is_the_same")]
        let rate = if rate > 0 { das_sound::RATE } else { rate };
        let step = f64::from(das_sound::RATE) / f64::from(rate.max(1));
        let weights = (rate != das_sound::RATE).then(|| {
            // What the loudspeaker cannot play must go, or it comes back at another pitch.
            let highest = (1.0 / step as f32).min(1.0) * 0.95;
            (0..=PLACES)
                .map(|place| {
                    let between = place as f32 / PLACES as f32;
                    let mut row: [f32; WIDE] = std::array::from_fn(|i| {
                        let off = i as f32 - (WIDE / 2 - 1) as f32 - between;
                        let x = PI * off * highest;
                        let wave = if x.abs() < 1e-4 { 1.0 } else { sin(x) / x };
                        let part = off / (WIDE / 2) as f32;
                        // Blackman's window.
                        let window = 0.42 + 0.5 * cos(PI * part) + 0.08 * cos(2.0 * PI * part);
                        if part.abs() < 1.0 { wave * window } else { 0.0 }
                    });
                    let sum: f32 = row.iter().sum();
                    row.iter_mut().for_each(|weight| *weight /= sum);
                    row
                })
                .collect()
        });
        Self { step, at: 0.0, weights, past: [[0.0; 2 * WIDE]; 2], newest: 0 }
    }

    /// The next sample for both ears.
    pub fn next(&mut self, mut ours: impl FnMut() -> [f32; 2]) -> [f32; 2] {
        let Some(weights) = &self.weights else { return ours() };
        while self.at >= 1.0 {
            self.at -= 1.0;
            for (past, sample) in self.past.iter_mut().zip(ours()) {
                past[self.newest] = sample;
                past[self.newest + WIDE] = sample;
            }
            self.newest = (self.newest + 1) % WIDE;
        }
        let place = self.at as f32 * PLACES as f32;
        let row = (place as usize).min(PLACES - 1);
        let part = place - row as f32;
        let (low, high) = (&weights[row], &weights[row + 1]);
        self.at += self.step;
        self.past.each_ref().map(|past| {
            let past = &past[self.newest..self.newest + WIDE];
            past.iter()
                .zip(low.iter().zip(high))
                .map(|(s, (low, high))| s * (low + (high - low) * part))
                .sum()
        })
    }
}
