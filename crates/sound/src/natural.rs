//! Sounds from how things move: what is struck rings in its own pitches, a blast is a wave of pressure and hot gas, debris
//! is many small blows, and a throat is a pulse in a tube. All of them fill a list with samples whose loudest is 1.
//!
//! After van den Doel and others, "FoleyAutomatic", 2001 (struck, scraped and falling things), the wave of Friedlander for
//! blasts, and Fant's source and filter for voices.

use crate::{Layer, RATE, Stuff};
use das_math::{Random, cos, exp, powf, sin};
use std::f32::consts::{PI, TAU};

/// What a material does to a blow.
struct Rings {
    /// The lowest pitch of a piece that is one metre large.
    pitch: f32,
    /// How quickly it dies away: each second, and more so for each kilohertz.
    dies: [f32; 2],
    /// How much of the blow is a dull knock without any pitch.
    knock: f32,
    /// Its pitches are so many.
    pitches: usize,
}

fn rings(stuff: Stuff) -> Rings {
    let of = |pitch, dies, knock, pitches| Rings { pitch, dies, knock, pitches };
    match stuff {
        Stuff::Steel => of(230.0, [3.5, 1.6], 0.10, 40),
        Stuff::Sheet => of(95.0, [9.0, 2.6], 0.22, 48),
        Stuff::Glass => of(420.0, [7.0, 1.4], 0.08, 30),
        Stuff::Wood => of(105.0, [38.0, 14.0], 0.35, 24),
        Stuff::Plastic => of(120.0, [55.0, 22.0], 0.40, 22),
        Stuff::Stone => of(260.0, [70.0, 16.0], 0.45, 26),
        Stuff::Concrete => of(150.0, [110.0, 26.0], 0.65, 24),
        Stuff::Earth => of(40.0, [95.0, 120.0], 0.90, 10),
        Stuff::Flesh => of(26.0, [60.0, 160.0], 0.85, 10),
        Stuff::Bone => of(190.0, [60.0, 12.0], 0.30, 24),
    }
}

/// Everything that is struck here, as a row of pitches that ring by themselves.
struct Bank {
    /// Two numbers that make one ring on, and how loud each is.
    keep: Vec<[f32; 2]>,
    share: Vec<f32>,
    last: Vec<[f32; 2]>,
}

impl Bank {
    /// `thing` decides its pitches, so all blows on one thing fit together. `random` decides where it is struck.
    fn new(stuff: Stuff, size: f32, most: usize, thing: &mut Random, random: &mut Random) -> Self {
        let own = rings(stuff);
        let lowest = own.pitch / size.max(0.004);
        let [x, y] = [random.between(0.12, 0.45), random.between(0.12, 0.45)];
        let mut all: Vec<(f32, f32)> = Vec::new();
        for m in 1..=8 {
            for n in 1..=8 {
                // A plate whose sides are as 1 to 1.37, and no two pieces are alike.
                let (a, b) = (m as f32, n as f32 * 0.73);
                let ratio = (a * a + b * b) / (1.0 + 0.73 * 0.73) * thing.between(0.965, 1.035);
                let share = (sin(PI * x * m as f32) * sin(PI * y * n as f32)).abs();
                all.push((lowest * ratio, share));
            }
        }
        all.sort_by(|a, b| a.0.total_cmp(&b.0));
        let rate = RATE as f32;
        let mut bank = Self { keep: Vec::new(), share: Vec::new(), last: Vec::new() };
        for (pitch, share) in
            all.into_iter().take(own.pitches.min(most)).filter(|(pitch, _)| *pitch < rate * 0.42)
        {
            let dies = own.dies[0] + own.dies[1] * pitch / 1000.0;
            let r = exp(-dies / rate);
            let turn = TAU * pitch / rate;
            bank.keep.push([2.0 * r * cos(turn), -r * r]);
            // So that all pitches are as loud for the same blow.
            bank.share.push(share * sin(turn) / powf(pitch / lowest, 0.35));
            bank.last.push([0.0; 2]);
        }
        bank
    }

    fn step(&mut self, blow: f32) -> f32 {
        let mut sum = 0.0;
        for ((keep, share), last) in self.keep.iter().zip(&self.share).zip(&mut self.last) {
            let now = keep[0] * last[0] + keep[1] * last[1] + blow * share;
            *last = [now, last[0]];
            sum += now;
        }
        // Numbers that are hardly there would make it slow.
        if sum.abs() < 1e-12 { 0.0 } else { sum }
    }
}

/// How hard two things touch, over time. A soft blow is long and has no high parts.
fn blow(hard: f32) -> Vec<f32> {
    let long = 0.0045 * powf(0.022, hard.clamp(0.0, 1.0));
    let count = ((long * RATE as f32) as usize).max(2);
    let all: Vec<f32> = (0..count).map(|i| sin(PI * (i as f32 + 0.5) / count as f32)).collect();
    let sum: f32 = all.iter().sum();
    all.into_iter().map(|v| v / sum).collect()
}

/// The loudest becomes 1.
fn even(mut out: Vec<f32>) -> Vec<f32> {
    let most = out.iter().fold(0.0_f32, |most, v| most.max(v.abs()));
    if most > 1e-9 && most.is_finite() {
        out.iter_mut().for_each(|v| *v /= most);
    } else {
        out.fill(0.0);
    }
    out
}

/// Low noise that is louder the lower it is, as wind and rumble are.
struct Rumble([f32; 3]);

impl Rumble {
    fn step(&mut self, white: f32) -> f32 {
        let Self([a, b, c]) = self;
        *a = 0.997 * *a + white * 0.0299;
        *b = 0.963 * *b + white * 0.0870;
        *c = 0.570 * *c + white * 0.2700;
        *a + *b + *c + white * 0.06
    }
}

/// One thing hits another. `bounces` more come after it, each sooner and softer.
pub fn struck(layer: &Layer, count: usize, thing: &mut Random, random: &mut Random) -> Vec<f32> {
    let mut bank = Bank::new(layer.stuff, layer.size, 48, thing, random);
    let rate = RATE as f32;
    let mut push = vec![0.0; count];
    let mut knock = vec![0.0; count];
    let (mut at, mut loud, mut wait) = (0.0, 1.0, random.between(0.07, 0.11) * (1.0 + layer.size));
    for _ in 0..=(layer.many as usize).min(40) {
        let start = (at * rate) as usize;
        for (i, v) in blow((layer.hard * random.between(0.9, 1.05)).min(1.0)).into_iter().enumerate() {
            if let Some(push) = push.get_mut(start + i) {
                *push += v * loud;
            }
        }
        let dies = exp(-1.0 / (rate * (0.012 - 0.009 * layer.hard.min(1.0))));
        let mut left = loud;
        for v in knock.iter_mut().skip(start).take((rate * 0.06) as usize) {
            *v += left * random.between(-1.0, 1.0);
            left *= dies;
        }
        at += wait * random.between(0.85, 1.15);
        wait *= 0.72;
        loud *= 0.62;
    }
    let ring: Vec<f32> = push.into_iter().map(|v| bank.step(v)).collect();
    let mut low = 0.0;
    let open = 0.06 + 0.7 * layer.hard.min(1.0);
    let knock: Vec<f32> = knock
        .into_iter()
        .map(|v| {
            low += (v - low) * open;
            low
        })
        .collect();
    let part = rings(layer.stuff).knock;
    let mixed =
        even(ring).into_iter().zip(even(knock)).map(|(ring, knock)| ring * (1.0 - part) + knock * part);
    even(mixed.collect())
}

/// Many small pieces, most of them at the beginning: gravel, shards, debris, dry leaves.
pub fn grains(layer: &Layer, count: usize, thing: &mut Random, random: &mut Random) -> Vec<f32> {
    let rate = RATE as f32;
    let mut out = vec![0.0; count];
    let seconds = count as f32 / rate;
    // A few pieces of different size, struck again and again, sound like many.
    let sizes: Vec<f32> = (0..4).map(|i| layer.size * (0.6 + 0.28 * i as f32)).collect();
    let mut push = vec![vec![0.0; count]; sizes.len()];
    for _ in 0..(layer.many.max(1.0) as usize).min(3000) {
        let when = powf(random.unit(), 1.0 + layer.rough * 2.5) * seconds;
        let which = random.below(sizes.len() as u32) as usize;
        let loud = powf(random.unit(), 1.4) * (1.0 - 0.7 * when / seconds);
        let start = (when * rate) as usize;
        for (i, v) in blow((layer.hard * random.between(0.75, 1.1)).min(1.0)).into_iter().enumerate() {
            if let Some(push) = push[which].get_mut(start + i) {
                *push += v * loud * sizes[which] / layer.size;
            }
        }
    }
    let knock = rings(layer.stuff).knock;
    for (size, push) in sizes.into_iter().zip(push) {
        let mut bank = Bank::new(layer.stuff, size, 12, thing, random);
        let mut puff = 0.0;
        for (out, push) in out.iter_mut().zip(push) {
            puff = puff * 0.985 + push * knock * 0.8;
            *out += bank.step(push) + puff * random.between(-0.12, 0.12);
        }
    }
    even(out)
}

/// One thing slides over another. `rough` is how much it catches.
pub fn scrape(layer: &Layer, count: usize, thing: &mut Random, random: &mut Random) -> Vec<f32> {
    let mut bank = Bank::new(layer.stuff, layer.size, 48, thing, random);
    let (mut soft, mut speed) = (0.0, 0.5);
    let open = 0.05 + 0.75 * layer.hard.min(1.0);
    let out = (0..count).map(|_| {
        speed += (random.unit() - speed) * 0.0006;
        let catches =
            if random.chance(0.0004 + 0.004 * layer.rough) { random.between(2.0, 9.0) } else { 0.0 };
        soft += (random.between(-1.0, 1.0) * (0.4 + speed) + catches * layer.rough - soft) * open;
        bank.step(soft * 0.05) + soft * 0.004 * rings(layer.stuff).knock
    });
    even(out.collect())
}

/// Gas that was let go at once. `size` is how much: 0.1 for a pistol, 0.2 for a rifle, 1 for a grenade and 5 for a ship.
pub fn blast(layer: &Layer, count: usize, random: &mut Random) -> Vec<f32> {
    let rate = RATE as f32;
    let size = layer.size.clamp(0.02, 30.0);
    // The wave of pressure: a jump, a fall below nothing, and back.
    let push = 0.00055 * powf(size / 0.1, 0.62);
    // Then hot gas, whose high parts are over first.
    let gas = 0.030 * powf(size / 0.1, 0.55);
    let deep = 78.0 * powf(size / 0.1, -0.24);
    let (mut fine, mut low, mut low2, mut phase) = (0.0, 0.0, 0.0, 0.0);
    let mut rumble = Rumble([0.0; 3]);
    // How each part dies away, from one sample to the next. A small blast is mostly crack, and a large one mostly thump.
    let fades = [gas * 0.16, gas * 0.75, gas, gas * 4.5, gas * 9.0, gas * 1.1, gas * 2.4]
        .map(|s| exp(-1.0 / (s * rate)));
    let mut left = [1.0_f32; 7];
    let large = powf(size / 0.1, 0.17);
    let mut open = 0.0;
    let mut out: Vec<f32> = (0..count)
        .map(|i| {
            let t = i as f32 / rate;
            left.iter_mut().zip(fades).for_each(|(left, fade)| *left *= fade);
            let wave = if t < push * 9.0 { (1.0 - t / push) * exp(-1.6 * t / push) } else { 0.0 };
            let white = random.between(-1.0, 1.0);
            fine = white - fine * 0.35;
            let crack = fine * left[0] * 1.5 / large;
            if i % 16 == 0 {
                open = 1.0 - exp(-TAU * (240.0 + 8200.0 * left[1]) / large / rate);
            }
            low += (white - low) * open;
            low2 += (low - low2) * open;
            let roar = low2 * (left[2] * 2.0 + left[3] * 0.5);
            let after = rumble.step(white) * left[4] * 0.20 * large;
            phase = (phase + deep * (0.45 + 1.2 * left[5]) / rate).fract();
            let body = sin(phase * TAU) * left[6] * (t / 0.0025).min(1.0);
            wave * 1.3 + crack + roar + after + body * 0.42 * large
        })
        .collect();
    // Air this loud cannot follow, and bends every wave.
    let push_hard = 1.6 + layer.rough * 3.0;
    out.iter_mut().for_each(|v| *v = v.signum() * (1.0 - exp(-v.abs() * push_hard)));
    // No loudspeaker moves this slowly, and it would only take room from what can be heard.
    let slow = 1.0 - exp(-TAU * 70.0 / powf(large, 1.6) / rate);
    let (mut under, mut under2) = (0.0, 0.0);
    for v in &mut out {
        under += (*v - under) * slow;
        under2 += (*v - under - under2) * slow;
        *v -= under + under2;
    }
    // The ground and whatever stands around send some of it back, a little later and duller.
    let bare = out.clone();
    for i in 0..5 {
        let far = (0.0035 + 0.0105 * i as f32) * random.between(0.75, 1.3) * powf(size / 0.1, 0.25);
        let (from, loud, mut dull) = ((far * rate) as usize, 0.42 / (1.0 + i as f32 * 0.55), 0.0);
        for j in from..out.len() {
            dull += (bare[j - from] - dull) * (0.55 - 0.08 * i as f32);
            out[j] += dull * loud * if i % 2 == 0 { 1.0 } else { -1.0 };
        }
    }
    even(out)
}

/// A throat. `from` and `to` are its pitch, `size` how large the animal is compared with a person, `mouth` how far it is
/// open, and `rough` how much it growls.
pub fn voice(layer: &Layer, count: usize, random: &mut Random) -> Vec<f32> {
    let rate = RATE as f32;
    let tube = 1.0 / layer.size.clamp(0.1, 12.0);
    let mut all = [[0.0_f32; 2]; 5];
    let (mut phase, mut drift, mut half, mut last) = (0.0_f32, 0.0, 1.0, 0.0);
    let (mut shake, mut breath) = (0.0, 0.0);
    let mut talk = (layer.many >= 1.0).then(|| Talk::new(layer, count, random));
    let mut rings = [[0.0_f32; 3]; 5];
    let mut hiss = 0.0_f32;
    let out = (0..count).map(|i| {
        let part = i as f32 / count as f32;
        let time = i as f32 / rate;
        let says = talk.as_mut().map(|talk| talk.at(i));
        drift += (random.between(-1.0, 1.0) - drift) * 0.0009;
        let wobble = 1.0 + layer.wobble[1] * sin(TAU * (layer.wobble[0] * time).fract());
        let [from, to] = layer.pitch;
        let pitch = from
            * powf(to.max(1.0) / from.max(1.0), part)
            * says.map_or(1.0, |says| says.pitch)
            * wobble
            * (1.0 + drift * (0.5 + layer.rough * 2.2));
        phase += pitch / rate;
        if phase >= 1.0 {
            phase = phase.fract();
            // Every other pulse is weaker in a growl, which adds a pitch below it.
            half = if half > 0.99 { 1.0 - 0.65 * layer.rough * random.unit() } else { 1.0 };
            shake = random.between(-1.0, 1.0) * layer.rough;
        }
        // Air comes in a pulse that ends at once, and that end is what one hears.
        let open = 0.62 + 0.1 * shake;
        let flow = if phase < open {
            let x = phase / open;
            x * x * (3.0 - 2.0 * x) * (1.0 - x * x * x)
        } else {
            0.0
        };
        let pulse = (flow - last) * rate / pitch.max(20.0) * half;
        last = flow;
        breath += (random.between(-1.0, 1.0) - breath) * 0.55;
        let air = breath * (0.10 + 0.55 * layer.rough) * (0.35 + flow * 2.0);
        let source = (pulse * 0.4 + air) * says.map_or(1.0, |says| says.loud);
        let along = says.map_or(part, |says| says.mouth);
        let mouth = layer.mouth[0] + (layer.mouth[1] - layer.mouth[0]) * along;
        // Where a tube with that mouth rings.
        let places = [
            (280.0 + 520.0 * mouth, 80.0, 1.0),
            (
                says.map_or(900.0 + 650.0 * mouth * (1.0 - 0.3 * mouth), |says| 850.0 + 1300.0 * says.front),
                110.0,
                0.8,
            ),
            (2350.0 + 250.0 * mouth, 170.0, 0.45),
            (3400.0, 260.0, 0.25),
            (4600.0, 400.0, 0.12),
        ];
        // A mouth moves slowly, so three thousand times a second is enough for where it rings.
        if i % 16 == 0 {
            for ((place, wide, _), ring) in places.into_iter().zip(&mut rings) {
                let place = (place * tube).min(rate * 0.4);
                let r = exp(-PI * wide * powf(tube, 0.6) * (1.0 + layer.rough) / rate);
                *ring = [2.0 * r * cos(TAU * place / rate), r * r, (1.0 - r) * 2.0];
            }
        }
        let mut sum = source * 0.05 + says.map_or(0.0, |says| says.hiss * random_hiss(&mut hiss, random));
        for (((_, _, share), ring), last) in places.into_iter().zip(&rings).zip(&mut all) {
            let now = ring[0] * last[0] - ring[1] * last[1] + source * ring[2];
            *last = [now, last[0]];
            sum += now * share;
        }
        sum
    });
    even(out.collect())
}

/// Only the high part of noise, as between teeth.
fn random_hiss(last: &mut f32, random: &mut Random) -> f32 {
    let now = random.between(-1.0, 1.0);
    let high = now - *last;
    *last = now;
    high * 0.5
}

/// What a mouth does at one moment.
#[derive(Clone, Copy, Default)]
struct Says {
    loud: f32,
    /// A factor.
    pitch: f32,
    /// How far open it is, from 0 to 1.
    mouth: f32,
    /// How far in front the tongue is, from 0 for "oo" to 1 for "ee".
    front: f32,
    hiss: f32,
}

struct Syllable {
    from: usize,
    to: usize,
    /// Its middle.
    says: Says,
    /// Samples of hiss before it.
    hisses: usize,
}

/// Somebody who talks, in no language: phrases of a few syllables, with pauses, that go down towards their end.
struct Talk {
    syllables: Vec<Syllable>,
    next: usize,
    now: Says,
}

impl Talk {
    fn new(layer: &Layer, count: usize, random: &mut Random) -> Self {
        let many = layer.many.min(2000.0);
        // Pauses take about a quarter of the time.
        let long = count as f32 / (many * 1.33).max(1.0);
        let (mut syllables, mut at, mut left, mut whole) = (Vec::new(), 0.0_f32, 0_u32, 1_u32);
        while (at as usize) < count && syllables.len() < many as usize {
            if left == 0 {
                whole = 3 + random.below(7);
                left = whole;
                at += long * random.between(0.6, 3.0) * f32::from(!syllables.is_empty());
            }
            let last = left == 1;
            let takes = long * random.between(0.65, 1.3) * if last { 1.5 } else { 1.0 };
            let done = 1.0 - left as f32 / whole as f32;
            let stressed = random.unit() < 0.35;
            let says = Says {
                loud: if stressed { 1.0 } else { random.between(0.45, 0.8) },
                pitch: (1.14 - 0.26 * done) * if stressed { 1.14 } else { random.between(0.94, 1.05) },
                mouth: random.unit(),
                front: random.unit(),
                hiss: 0.0,
            };
            let hisses = if random.unit() < 0.3 { (takes * 0.35) as usize } else { 0 };
            syllables.push(Syllable { from: at as usize, to: (at + takes) as usize, says, hisses });
            (at, left) = (at + takes, left - 1);
        }
        let now = Says { pitch: 1.0, mouth: 0.3, front: 0.4, ..Says::default() };
        Self { syllables, next: 0, now }
    }

    fn at(&mut self, sample: usize) -> Says {
        while self.syllables.get(self.next).is_some_and(|one| one.to <= sample) {
            self.next += 1;
        }
        let one = self.syllables.get(self.next).filter(|one| one.from <= sample);
        let (mut goal, mut hiss) = (Says { loud: 0.0, ..self.now }, 0.0);
        if cfg!(fault = "nobody_takes_a_breath") {
            goal.loud = 0.8;
        }
        if let Some(one) = one {
            let into = sample - one.from;
            let part = into as f32 / (one.to - one.from).max(1) as f32;
            goal = one.says;
            // Each one glides down a little, and strong ones more.
            goal.pitch *= 1.0 + (0.06 + 0.10 * one.says.loud) * (0.4 - part);
            if into < one.hisses {
                (goal.loud, hiss) = (0.0, 0.35);
            } else if part > 0.8 {
                // Lips and tongue close a little before the next.
                goal.loud *= 0.15;
            }
        }
        let near = |now: &mut f32, goal: f32, quick: f32| *now += (goal - *now) * quick;
        near(&mut self.now.loud, goal.loud, 0.0016);
        near(&mut self.now.pitch, goal.pitch, 0.0004);
        near(&mut self.now.mouth, goal.mouth, 0.0009);
        near(&mut self.now.front, goal.front, 0.0009);
        near(&mut self.now.hiss, hiss, 0.003);
        self.now
    }
}

/// Air that streams. `from` and `to` are where it whistles, and `rough` how much it comes in gusts.
pub fn air(layer: &Layer, count: usize, random: &mut Random) -> Vec<f32> {
    let rate = RATE as f32;
    let mut rumble = Rumble([0.0; 3]);
    let (mut gust, mut slow, mut lean) = (0.5, 0.5, 0.0);
    let mut tubes = [[0.0_f32; 2]; 3];
    let out = (0..count).map(|i| {
        let part = i as f32 / count as f32;
        // Two slow drifts, one after the other, so that it swells and never jumps.
        slow += (random.unit() - slow) * 0.00012 * 6.0;
        gust += ((slow - 0.5) * 9.0 + 0.5 - gust) * 0.00025;
        lean += (random.between(-1.0, 1.0) - lean) * 0.0004;
        let [from, to] = layer.pitch;
        let place =
            from * powf(to.max(1.0) / from.max(1.0), part) * (1.0 + (gust - 0.5) * layer.rough * 0.9 + lean);
        let white = random.between(-1.0, 1.0);
        let source = rumble.step(white);
        let mut sum = source * 0.35;
        for (j, last) in tubes.iter_mut().enumerate() {
            let place = (place * [1.0, 1.73, 2.61][j]).clamp(20.0, rate * 0.4);
            let r = exp(-PI * place * 0.34 / rate);
            let now = 2.0 * r * cos(TAU * place / rate) * last[0] - r * r * last[1] + white * (1.0 - r);
            *last = [now, last[0]];
            sum += now * [1.0, 0.45, 0.2][j];
        }
        sum * (1.0 + (gust - 0.5) * 2.0 * layer.rough).max(0.05)
    });
    even(out.collect())
}
