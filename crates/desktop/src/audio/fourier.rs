//! Takes a stretch of sound apart into its pitches and puts it together again. Echoes of seconds are cheap only that way.
//!
//! The pitches are in an order of their own, which costs least. Whoever multiplies two such stretches does not notice.

use das_math::sin_cos;
use std::f32::consts::TAU;

pub struct Fourier {
    /// The turns of each step, one step after the other, the largest first.
    turns: [Vec<f32>; 2],
}

/// Many complex numbers, with all real parts together, because the processor takes several at once that way.
#[derive(Clone, Debug, Default)]
pub struct Wave {
    pub re: Vec<f32>,
    pub im: Vec<f32>,
}

impl Wave {
    pub fn new(size: usize) -> Self {
        Self { re: vec![0.0; size], im: vec![0.0; size] }
    }

    pub fn clear(&mut self) {
        self.re.fill(0.0);
        self.im.fill(0.0);
    }

    /// Adds the product of two others.
    pub fn add_product(&mut self, a: &Self, b: &Self) {
        let size = self.re.len();
        let (re, im) = (&mut self.re[..size], &mut self.im[..size]);
        let (ar, ai, br, bi) = (&a.re[..size], &a.im[..size], &b.re[..size], &b.im[..size]);
        for i in 0..size {
            re[i] += ar[i] * br[i] - ai[i] * bi[i];
            im[i] += ar[i] * bi[i] + ai[i] * br[i];
        }
    }
}

impl Fourier {
    /// For stretches of so many samples, a power of two.
    pub fn new(size: usize) -> Self {
        let mut turns = [Vec::new(), Vec::new()];
        let mut half = size / 2;
        while half > 0 {
            for i in 0..half {
                let (sin, cos) = sin_cos(-TAU * i as f32 / (2 * half) as f32);
                turns[0].push(cos);
                turns[1].push(sin);
            }
            half /= 2;
        }
        Self { turns }
    }

    /// Into pitches.
    pub fn apart(&self, wave: &mut Wave) {
        let (mut half, mut from) = (wave.re.len() / 2, 0);
        while half > 0 {
            let (cos, sin) = (&self.turns[0][from..from + half], &self.turns[1][from..from + half]);
            for (re, im) in wave.re.chunks_exact_mut(2 * half).zip(wave.im.chunks_exact_mut(2 * half)) {
                let ((ar, br), (ai, bi)) = (re.split_at_mut(half), im.split_at_mut(half));
                for i in 0..half {
                    let (r, m) = (ar[i] - br[i], ai[i] - bi[i]);
                    ar[i] += br[i];
                    ai[i] += bi[i];
                    br[i] = r * cos[i] - m * sin[i];
                    bi[i] = r * sin[i] + m * cos[i];
                }
            }
            from += half;
            half /= 2;
        }
    }

    /// Back into samples, `size` times as strong.
    pub fn together(&self, wave: &mut Wave) {
        let size = wave.re.len();
        let (mut half, mut from) = (1, size - 1);
        while half < size {
            from -= half;
            let (cos, sin) = (&self.turns[0][from..from + half], &self.turns[1][from..from + half]);
            for (re, im) in wave.re.chunks_exact_mut(2 * half).zip(wave.im.chunks_exact_mut(2 * half)) {
                let ((ar, br), (ai, bi)) = (re.split_at_mut(half), im.split_at_mut(half));
                for i in 0..half {
                    let r = br[i] * cos[i] + bi[i] * sin[i];
                    let m = bi[i] * cos[i] - br[i] * sin[i];
                    br[i] = ar[i] - r;
                    bi[i] = ai[i] - m;
                    ar[i] += r;
                    ai[i] += m;
                }
            }
            half *= 2;
        }
    }
}

#[test]
fn sound_is_taken_apart_and_put_together_again() {
    let mut random = das_math::Random::new(3);
    for size in [8_usize, 256, 2048] {
        let fourier = Fourier::new(size);
        let sound: Vec<[f32; 2]> =
            (0..size).map(|_| [random.between(-1.0, 1.0), random.between(-1.0, 1.0)]).collect();
        let mut wave = Wave::new(size);
        for (i, [re, im]) in sound.iter().enumerate() {
            (wave.re[i], wave.im[i]) = (*re, *im);
        }
        fourier.apart(&mut wave);
        // The slow way, from the definition. Pitch k stands where its bits say when they are read backwards.
        for k in (0..size).step_by(size / 8) {
            let mut slow = [0.0_f32; 2];
            for (i, [re, im]) in sound.iter().enumerate() {
                let (sin, cos) = sin_cos(-TAU * ((i * k) % size) as f32 / size as f32);
                slow[0] += re * cos - im * sin;
                slow[1] += re * sin + im * cos;
            }
            let place = k.reverse_bits() >> (usize::BITS - size.trailing_zeros());
            let off = (wave.re[place] - slow[0]).abs() + (wave.im[place] - slow[1]).abs();
            assert!(off < 1e-3 * size as f32 / 8.0, "pitch {k} of {size} is off by {off}");
        }
        fourier.together(&mut wave);
        for (i, [re, im]) in sound.iter().enumerate() {
            let off = (wave.re[i] / size as f32 - re).abs() + (wave.im[i] / size as f32 - im).abs();
            assert!(off < 1e-5, "sample {i} of {size} is off by {off}");
        }
    }
}
