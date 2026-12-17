use crate::{Kind, Layer, RATE, Shape, Sound, natural};
use das_math::{Random, exp, powf, sin, tan};
use std::f32::consts::{PI, TAU};

/// Seconds at the end of a loop that flow into its beginning.
const SEAM: f32 = 0.25;
/// The pitches in struck metal, compared with its lowest.
const METAL: [f32; 6] = [1.0, 2.76, 5.40, 8.93, 1.51, 3.89];

/// Keeps what is below or above a pitch.
#[derive(Default)]
struct Filter {
    a: f32,
    b: f32,
}

impl Filter {
    /// Gives what is below and what is above.
    fn pass(&mut self, input: f32, pitch: f32) -> (f32, f32) {
        let g = tan(PI * (pitch / RATE as f32).clamp(0.0003, 0.45));
        let k = 1.2;
        let a1 = 1.0 / (1.0 + g * (g + k));
        let v3 = input - self.b;
        let v1 = a1 * self.a + g * a1 * v3;
        let v2 = self.b + g * v1;
        (self.a, self.b) = (2.0 * v1 - self.a, 2.0 * v2 - self.b);
        (v2, input - k * v1 - v2)
    }
}

/// From one pitch to another, evenly to the ear.
fn between([from, to]: [f32; 2], part: f32) -> f32 {
    if from == to || from <= 0.0 || to <= 0.0 {
        from + (to - from) * part
    } else {
        from * powf(to / from, part)
    }
}

/// `thing` is the same for all takes: it is one bell, struck in different ways.
fn add(layer: &Layer, thing: u64, seed: u64, out: &mut [f32]) {
    let rate = RATE as f32;
    let start = (layer.at * rate) as usize;
    let count = (layer.lasts * rate) as usize;
    let mut random = Random::new(seed);
    let (mut low, mut low2, mut high) = (Filter::default(), Filter::default(), Filter::default());
    let mut phase = 0.0_f32;
    let mut own = Random::new(thing);
    let natural = match layer.kind {
        Kind::Struck => natural::struck(layer, count, &mut own, &mut random),
        Kind::Grains => natural::grains(layer, count, &mut own, &mut random),
        Kind::Scrape => natural::scrape(layer, count, &mut own, &mut random),
        Kind::Blast => natural::blast(layer, count, &mut random),
        Kind::Voice => natural::voice(layer, count, &mut random),
        Kind::Air => natural::air(layer, count, &mut random),
        Kind::Tone(_) | Kind::Noise | Kind::Ring => Vec::new(),
    };
    let mut phases = METAL.map(|_| random.unit());
    for i in 0..count.min(out.len().saturating_sub(start)) {
        let time = i as f32 / rate;
        let part = i as f32 / count as f32;
        let wobble = 1.0 + layer.wobble[1] * sin(TAU * (layer.wobble[0] * time).fract());
        let pitch = between(layer.pitch, part) * wobble;
        phase = (phase + pitch / rate).fract();
        let mut value = match layer.kind {
            Kind::Noise => random.between(-1.0, 1.0),
            Kind::Struck | Kind::Grains | Kind::Scrape | Kind::Blast | Kind::Voice | Kind::Air => natural[i],
            Kind::Tone(Shape::Sine) => sin(phase * TAU),
            Kind::Tone(Shape::Triangle) => (phase * 4.0 - 2.0).abs() - 1.0,
            Kind::Tone(Shape::Saw) => phase * 2.0 - 1.0,
            Kind::Tone(Shape::Square) => {
                if phase < 0.5 {
                    0.7
                } else {
                    -0.7
                }
            }
            Kind::Ring => {
                let mut sum = 0.0;
                for (j, (own, metal)) in phases.iter_mut().zip(METAL).enumerate() {
                    let pitch = pitch * metal;
                    if pitch < rate * 0.45 {
                        *own = (*own + pitch / rate).fract();
                        // Higher ones die sooner.
                        sum += sin(*own * TAU) * exp(-time * metal * 3.0) / (1.0 + j as f32 * 0.6);
                    }
                }
                sum * 0.5
            }
        };
        if let Some(pitch) = layer.low {
            let pitch = between(pitch, part);
            value = low2.pass(low.pass(value, pitch).0, pitch).0;
        }
        if let Some(pitch) = layer.high {
            value = high.pass(value, between(pitch, part)).1;
        }
        if layer.drive > 0.0 {
            let driven = value * (1.0 + layer.drive);
            value = driven / (1.0 + driven.abs());
        }
        let rise = if layer.rise > 0.0 { (time / layer.rise).min(1.0) } else { 1.0 };
        let fade = exp(-(time - layer.rise).max(0.0) * layer.fade);
        // Nothing stops with a click.
        let end = ((count - i) as f32 / (rate * 0.004)).min(1.0);
        let begin = ((i + 1) as f32 / (rate * 0.0005)).min(1.0);
        out[start + i] += value * layer.loud * rise * fade * end * begin;
    }
}

pub fn make(sound: &Sound, take: usize) -> Vec<f32> {
    let long = sound.layers.iter().map(|layer| layer.at + layer.lasts).fold(0.0, f32::max);
    let mut out = vec![0.0; (long * RATE as f32) as usize + 1];
    // The name decides the noise, so that a sound stays the same when others are added before it.
    let name =
        sound.name.bytes().fold(7_u64, |sum, byte| sum.wrapping_mul(1_099_511_628_211) ^ u64::from(byte));
    for (i, layer) in sound.layers.iter().enumerate() {
        let thing = name.wrapping_add(i as u64 * 977);
        let seed = thing.wrapping_add(take as u64 * 0x9E37_79B9_7F4A_7C15);
        // People and machines never do the same twice, not even as loud and as soon.
        let mut human = Random::new(seed ^ 0x55);
        let mut own = *layer;
        if take > 0 {
            own.loud *= human.between(0.86, 1.08);
            own.at *= human.between(0.92, 1.10);
            own.size *= human.between(0.985, 1.015);
            own.hard = (own.hard * human.between(0.92, 1.06)).min(1.0);
        }
        add(&own, thing, seed, &mut out);
    }
    #[cfg(not(fault = "loops_click"))]
    if sound.loops {
        let seam = ((SEAM * RATE as f32) as usize).min(out.len() / 3);
        let keep = out.len() - seam;
        for i in 0..seam {
            let part = i as f32 / seam as f32;
            // Even power, not even height, because the two have nothing in common.
            out[i] = out[i] * part.sqrt() + out[keep + i] * (1.0 - part).sqrt();
        }
        out.truncate(keep);
    }
    // Never louder than a speaker can be, and bent there and not cut off.
    for value in &mut out {
        let over = value.abs() - 0.8;
        if over > 0.0 {
            *value = value.signum() * (0.8 + 0.2 * over / (over + 0.2));
        }
    }
    out
}
