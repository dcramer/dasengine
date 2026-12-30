//! What the walls throw back: every [`Echo`] of `das_sound`, each as loud as the room says.
//!
//! An echo has up to 150,000 samples for each ear, and each sample of the game meets all of them. That is only possible in
//! stretches, with [`Fourier`]. The first 2,048 samples are done in short stretches, so that the echo is never late. The rest
//! is done in long ones, a little of it in each block, so that no block takes much longer than another.

use super::{
    fourier::{Fourier, Wave},
    mixer::BLOCK,
    slide::Slide,
};
use das_sound::{Echo, RATE};
use std::sync::Arc;

/// Samples in a long stretch.
const LONG: usize = 1024;
/// Blocks in a long stretch.
const TURNS: usize = LONG / BLOCK;
/// Where the long stretches begin: one is needed to hear it, and one to work it out.
const EARLY: usize = 2 * LONG;
/// Seconds that a change of the room takes.
const CHANGES: f32 = 0.15;
/// What is quieter than this is not heard.
const SILENT: f32 = 1e-5;

/// Both ears of an echo, taken apart: the left one is real and the right one imaginary, so that one step makes both.
struct Shape {
    early: Vec<Wave>,
    late: Vec<Wave>,
}

/// All echoes, ready to use. They take a while to make, so this happens on no thread that must be in time.
pub struct Walls {
    short: Fourier,
    long: Fourier,
    shapes: Vec<Shape>,
}

impl Walls {
    pub fn new() -> Self {
        let (short, long) = (Fourier::new(2 * BLOCK), Fourier::new(2 * LONG));
        let shapes = Echo::ALL.map(|echo| Shape::new(&echo.samples(RATE as f32), &short, &long));
        Self { short, long, shapes: shapes.into() }
    }
}

impl Shape {
    fn new(ears: &[Vec<f32>; 2], short: &Fourier, long: &Fourier) -> Self {
        let part = |from: usize, size: usize, fourier: &Fourier| {
            let mut wave = Wave::new(2 * size);
            let to = (from + size).min(ears[0].len());
            wave.re[..to - from].copy_from_slice(&ears[0][from..to]);
            wave.im[..to - from].copy_from_slice(&ears[1][from..to]);
            fourier.apart(&mut wave);
            // Putting together makes everything that much stronger.
            let less = 1.0 / (2 * size) as f32;
            wave.re.iter_mut().chain(&mut wave.im).for_each(|part| *part *= less);
            wave
        };
        let long_ago = ears[0].len();
        Self {
            early: (0..EARLY.min(long_ago)).step_by(BLOCK).map(|from| part(from, BLOCK, short)).collect(),
            late: (EARLY..long_ago).step_by(LONG).map(|from| part(from, LONG, long)).collect(),
        }
    }
}

/// The last stretches of what went to the walls, taken apart, and whether there was anything in them.
struct Past {
    waves: Vec<(Wave, bool)>,
    newest: usize,
    /// The stretch before the next one. Each is taken apart together with it.
    before: Vec<f32>,
}

impl Past {
    fn new(count: usize, size: usize) -> Self {
        let wave = (Wave::new(2 * size), false);
        Self { waves: vec![wave; count.max(1)], newest: 0, before: vec![0.0; size] }
    }

    fn add(&mut self, stretch: &[f32], fourier: &Fourier) {
        self.newest = (self.newest + 1) % self.waves.len();
        let (wave, sounds) = &mut self.waves[self.newest];
        *sounds = self.before.iter().chain(stretch).any(|sample| *sample != 0.0);
        if *sounds {
            let (first, second) = wave.re.split_at_mut(stretch.len());
            first.copy_from_slice(&self.before);
            second.copy_from_slice(stretch);
            wave.im.fill(0.0);
            fourier.apart(wave);
        }
        self.before.copy_from_slice(stretch);
    }

    /// The one that is so many stretches old, unless it is silent.
    fn ago(&self, count: usize) -> Option<&Wave> {
        let (wave, sounds) = &self.waves[(self.newest + self.waves.len() - count) % self.waves.len()];
        sounds.then_some(wave)
    }
}

/// One of the echoes at work.
struct Kind {
    share: Slide,
    /// Blocks until its late part is there. It is not heard before, or that part would come in with a click.
    waits: usize,
    /// What is worked out, and whether there is anything in it.
    sum: Wave,
    sounds: bool,
    /// What is heard meanwhile.
    heard: Wave,
    heard_sounds: bool,
}

impl Kind {
    fn is_on(&self) -> bool {
        self.share.goal() > SILENT || self.share.now() > SILENT
    }
}

pub struct Rooms {
    walls: Arc<Walls>,
    early: Past,
    late: Past,
    kinds: Vec<Kind>,
    /// The long stretch that is being heard now, and how many blocks of it.
    stretch: Vec<f32>,
    turn: usize,
    /// How much of the work on the long stretches is done.
    done: usize,
    sum: Wave,
    /// Whether nothing was mixed yet.
    new: bool,
}

impl Rooms {
    pub fn new(walls: Arc<Walls>) -> Self {
        let most = |count: fn(&Shape) -> usize| walls.shapes.iter().map(count).max().unwrap_or_default();
        let kind = || Kind {
            share: Slide::new(0.0, CHANGES),
            waits: 0,
            sum: Wave::new(2 * LONG),
            sounds: false,
            heard: Wave::new(2 * LONG),
            heard_sounds: false,
        };
        Self {
            early: Past::new(most(|shape| shape.early.len()), BLOCK),
            late: Past::new(most(|shape| shape.late.len()), LONG),
            kinds: walls.shapes.iter().map(|_| kind()).collect(),
            stretch: vec![0.0; LONG],
            turn: 0,
            done: 0,
            sum: Wave::new(2 * BLOCK),
            new: true,
            walls,
        }
    }

    /// How much of each echo is heard.
    pub fn mix(&mut self, shares: [f32; 4]) {
        for (kind, share) in self.kinds.iter_mut().zip(shares) {
            if self.new {
                kind.share.jump(share);
            } else if !kind.is_on() && share > SILENT {
                kind.waits = 2 * TURNS;
            }
            kind.share.to(share);
        }
    }

    /// Takes what goes to the walls, and adds what comes back in the same moment.
    pub fn add(&mut self, sent: &[f32; BLOCK], out: &mut [[f32; BLOCK]; 2]) {
        self.new = false;
        self.early.add(sent, &self.walls.short);
        if self.turn == 0 {
            for kind in &mut self.kinds {
                std::mem::swap(&mut kind.sum, &mut kind.heard);
                kind.heard_sounds = std::mem::take(&mut kind.sounds);
                kind.sum.clear();
            }
            self.late.add(&self.stretch, &self.walls.long);
            self.done = 0;
        }
        self.work();
        for (kind, shape) in self.kinds.iter_mut().zip(&self.walls.shapes) {
            if !kind.is_on() {
                continue;
            }
            if kind.waits > 0 {
                kind.waits -= 1;
                continue;
            }
            let share = kind.share.step();
            let mut sounds = false;
            for (count, part) in shape.early.iter().enumerate() {
                if let Some(wave) = self.early.ago(count) {
                    if !std::mem::replace(&mut sounds, true) {
                        self.sum.clear();
                    }
                    self.sum.add_product(wave, part);
                }
            }
            if sounds {
                self.walls.short.together(&mut self.sum);
                for (ear, from) in out.iter_mut().zip([&self.sum.re, &self.sum.im]) {
                    // The first half is what goes round, and means nothing.
                    for (i, (out, sample)) in ear.iter_mut().zip(&from[BLOCK..]).enumerate() {
                        *out += sample * share.at(i);
                    }
                }
            }
            if kind.heard_sounds {
                let from = LONG + self.turn * BLOCK;
                for (ear, wave) in out.iter_mut().zip([&kind.heard.re, &kind.heard.im]) {
                    for (i, (out, sample)) in ear.iter_mut().zip(&wave[from..from + BLOCK]).enumerate() {
                        *out += sample * share.at(i);
                    }
                }
            }
        }
        self.stretch[self.turn * BLOCK..][..BLOCK].copy_from_slice(sent);
        self.turn = (self.turn + 1) % TURNS;
    }

    /// Does this block's share of the long stretches. All of them are done with the last block.
    fn work(&mut self) {
        // Each echo has one more step, which puts it together. That is as long as several others.
        const TOGETHER: usize = 8;
        let all: usize = self.walls.shapes.iter().map(|shape| shape.late.len() + TOGETHER).sum();
        let until = all * (self.turn + 1) / TURNS;
        let mut first = 0;
        for (kind, shape) in self.kinds.iter_mut().zip(&self.walls.shapes) {
            let count = shape.late.len();
            let on = kind.is_on();
            for step in self.done.max(first)..until.min(first + count) {
                let part = step - first;
                if on && let Some(wave) = self.late.ago(part) {
                    kind.sum.add_product(wave, &shape.late[part]);
                    kind.sounds = true;
                }
            }
            let last = first + count;
            if (self.done..until).contains(&last) && kind.sounds {
                self.walls.long.together(&mut kind.sum);
            }
            first = last + TOGETHER;
        }
        self.done = until;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The slow way must give the same.
    #[test]
    fn the_echo_of_a_click_is_the_echo_that_das_sound_makes() {
        let walls = Arc::new(Walls::new());
        for (number, echo) in Echo::ALL.into_iter().enumerate() {
            let mut rooms = Rooms::new(walls.clone());
            let mut shares = [0.0; 4];
            shares[number] = 0.5;
            rooms.mix(shares);
            let ears = echo.samples(RATE as f32);
            // Not at the edge of a block, and with a second one that lies in another long stretch.
            let clicks = [(700_usize, 1.0_f32), (2_345, -0.5)];
            let mut most = 0.0_f32;
            for block in 0..ears[0].len() / BLOCK + 30 {
                let mut sent = [0.0; BLOCK];
                for (at, loud) in clicks {
                    if at / BLOCK == block {
                        sent[at % BLOCK] = loud;
                    }
                }
                let mut out = [[0.0; BLOCK]; 2];
                rooms.add(&sent, &mut out);
                for (ear, samples) in out.iter().zip(&ears) {
                    for (i, sample) in ear.iter().enumerate() {
                        let now = block * BLOCK + i;
                        let right: f32 = clicks
                            .iter()
                            .filter_map(|(at, loud)| Some(samples.get(now.checked_sub(*at)?)? * loud * 0.5))
                            .sum();
                        most = most.max((sample - right).abs());
                    }
                }
            }
            assert!(most < 1e-5, "{echo:?} is off by {most}");
        }
    }
}
