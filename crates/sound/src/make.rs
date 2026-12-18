use crate::{Clip, Clips, Kind, Layer, RATE, Shape, Sound, natural};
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

/// A recording, as fast as the layer wants it. What lasts longer than it does starts again without a seam.
fn recorded(layer: &Layer, count: usize, clip: Option<&Clip>) -> Vec<f32> {
    let Some(clip) = clip else { return vec![0.0; count] };
    let mut samples = clip.samples();
    let step = clip.rate as f32 / RATE as f32;
    let around =
        samples.len() > 8 && layer.lasts * layer.speed[0].max(layer.speed[1]) > clip.seconds() * 1.001;
    if around {
        close(&mut samples, clip.rate);
    }
    let at = |i: isize| {
        let long = samples.len() as isize;
        let i = if around { i.rem_euclid(long) } else { i };
        usize::try_from(i).ok().and_then(|i| samples.get(i)).copied().unwrap_or(0.0)
    };
    let mut place = 0.0_f64;
    let mut out = Vec::with_capacity(count);
    for i in 0..count {
        let (whole, part) = (place.floor() as isize, place.fract() as f32);
        // A curve through four samples.
        let [a, b, c, d] = [-1, 0, 1, 2].map(|j| at(whole + j));
        let bend = [c - a, 2.0 * a - 5.0 * b + 4.0 * c - d, 3.0 * (b - c) + d - a];
        out.push(b + 0.5 * part * (bend[0] + part * (bend[1] + part * bend[2])));
        place += f64::from(step * between(layer.speed, i as f32 / count as f32));
        if around && place >= samples.len() as f64 {
            place -= samples.len() as f64;
        }
    }
    out
}

/// Lets the end of a loop flow into its beginning.
fn close(out: &mut Vec<f32>, rate: u32) {
    let seam = ((SEAM * rate as f32) as usize).min(out.len() / 3);
    let keep = out.len() - seam;
    for i in 0..seam {
        let part = i as f32 / seam as f32;
        // Even power, not even height, because the two have nothing in common.
        out[i] = out[i] * part.sqrt() + out[keep + i] * (1.0 - part).sqrt();
    }
    out.truncate(keep);
}

/// `thing` is the same for all takes: it is one bell, struck in different ways.
fn add(layer: &Layer, clip: Option<&Clip>, thing: u64, seed: u64, out: &mut [f32]) {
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
        Kind::Recorded(_) => recorded(layer, count, clip),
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
            Kind::Recorded(_) => natural[i],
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

pub fn make(sound: &Sound, take: usize, clips: &Clips) -> Vec<f32> {
    // Which version of a recording each layer gets, and how long it is.
    let layers = sound.layers.iter().enumerate().map(|(i, layer)| {
        let Kind::Recorded(which) = layer.kind else { return (*layer, None) };
        let mut all: Vec<&Clip> =
            sound.clips.get(usize::from(which)).into_iter().flat_map(|name| clips.called(name)).collect();
        // By number, so that it does not matter how the file was made.
        all.sort_by(|a, b| a.name.len().cmp(&b.name.len()).then_with(|| a.name.cmp(&b.name)));
        #[cfg(not(fault = "every_take_is_the_same_recording"))]
        let clip = all.get((take + i) % all.len().max(1)).copied();
        #[cfg(fault = "every_take_is_the_same_recording")]
        let clip = all.get(i % all.len().max(1)).copied();
        let whole = clip.map_or(0.0, |clip| clip.seconds() * 2.0 / (layer.speed[0] + layer.speed[1]));
        (Layer { lasts: if layer.lasts > 0.0 { layer.lasts } else { whole }, ..*layer }, clip)
    });
    let layers: Vec<(Layer, Option<&Clip>)> = layers.collect();
    let long = layers.iter().map(|(layer, _)| layer).map(|layer| layer.at + layer.lasts).fold(0.0, f32::max);
    let mut out = vec![0.0; (long * RATE as f32) as usize + 1];
    // The name decides the noise, so that a sound stays the same when others are added before it.
    let name =
        sound.name.bytes().fold(7_u64, |sum, byte| sum.wrapping_mul(1_099_511_628_211) ^ u64::from(byte));
    for (i, (layer, clip)) in layers.iter().enumerate() {
        let thing = name.wrapping_add(i as u64 * 977);
        let seed = thing.wrapping_add((take as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15));
        // People and machines never do the same twice, not even as loud and as soon.
        let mut human = Random::new(seed ^ 0x55);
        let mut own = *layer;
        if take > 0 {
            own.loud *= human.between(0.86, 1.08);
            own.at *= human.between(0.92, 1.10);
            own.size *= human.between(0.985, 1.015);
            own.hard = (own.hard * human.between(0.92, 1.06)).min(1.0);
        }
        add(&own, *clip, thing, seed, &mut out);
    }
    #[cfg(not(fault = "loops_click"))]
    if sound.loops {
        close(&mut out, RATE);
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
