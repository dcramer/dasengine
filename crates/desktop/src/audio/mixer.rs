//! Mixes all that is heard, 48,000 times a second, on the thread of the loudspeaker.
//!
//! That thread must never wait, or there is a gap in the sound. So nothing in here asks for memory, gives any back, takes a
//! lock or reads a file: all room is made in [`Mixer::new`], what is to be done comes through a line without locks, and whoever
//! sends a sound keeps it until the mixer is gone.
//!
//! What a sound goes through is what it goes through in the browser, in the same order:
//!
//! ```text
//! sound → dull → loud ┬→ ears ─────────→ all → limit → ceiling → loudspeaker
//!                     └→ walls → echoes ↗
//! note  → loud → music ────────────────↗
//! ```

use super::{
    ears::{Ears, Way},
    echo::{Rooms, Walls},
    limit::{Limit, ceiling},
    slide::Slide,
};
use das_math::{Vec3, sin_cos};
use das_sound::RATE;
use rtrb::{Consumer, Producer, RingBuffer};
use std::{
    f32::consts::PI,
    sync::{
        Arc,
        atomic::{AtomicU32, AtomicU64, Ordering::Relaxed},
    },
};

/// Samples that are mixed together. 2.7 ms.
pub const BLOCK: usize = 128;
/// So many can sound at once, and a few more can end.
const MOST: usize = 160;
const PLACES: usize = 192;
/// Orders that can wait. A picture has at most some dozens.
const ORDERS: usize = 4096;
/// Seconds in which the volume changes, and in which a sound that has to make room for another ends.
const QUICK: f32 = 0.005;
pub const MAKES_ROOM: f32 = 0.03;
/// Seconds in which a sound that goes on begins, and in which all of it stops and comes back when the window is hidden.
const BEGINS: f32 = 0.01;
/// Blocks that a filter and the way round the head go on after the last sample.
const RINGS: u8 = 4;

/// How a sound is heard. Every number in it is a number, and in bounds.
#[derive(Clone, Copy, Debug)]
pub struct How {
    pub loud: f32,
    pub pitch: f32,
    /// Hertz. What is above it is gone.
    pub highest: f32,
    /// How much louder it is at the walls than at the ear.
    pub walls: f32,
    pub at: Vec3,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Once(Way),
    /// Over and over, until it is ended.
    On(Way),
    /// Straight to the music.
    Note,
}

pub enum Order {
    Begin {
        number: u64,
        /// Whoever sends it keeps another one, so that it is never given back here.
        samples: Arc<[f32]>,
        kind: Kind,
        /// On which sample, counted from the first that was ever mixed. If that has gone by, at once.
        from: u64,
        how: How,
    },
    Change {
        number: u64,
        how: How,
    },
    End {
        number: u64,
        seconds: f32,
    },
    Room([f32; 4]),
    /// As factors.
    Volume {
        all: f32,
        music: f32,
    },
    Rest(bool),
}

/// What the mixer tells the other side.
#[derive(Debug, Default)]
pub struct Told {
    /// Samples mixed.
    pub mixed: AtomicU64,
    /// The loudest since somebody looked, as the bits of a number.
    pub loudest: AtomicU32,
    /// The most that sounded at once since somebody looked.
    pub sounding: AtomicU32,
    /// Sounds for which there was no room.
    pub dropped: AtomicU32,
    /// The bits of how many samples the clock of this program is ahead of the mixer. 0 while nobody measured.
    ahead: AtomicU64,
}

impl Told {
    /// Call it at this time whenever a loudspeaker took something.
    pub fn look_at_the_clock(&self, seconds: f64) {
        let new = seconds * f64::from(RATE) - self.mixed.load(Relaxed) as f64;
        let old = f64::from_bits(self.ahead.load(Relaxed));
        // A loudspeaker does not take its samples evenly, and that must not be heard in the music. After a rest all is new.
        let near = old != 0.0 && (new - old).abs() < 0.05 * f64::from(RATE);
        self.ahead.store((if near { old + (new - old) * 0.05 } else { new }).to_bits(), Relaxed);
    }

    /// The sample that is now, at this time.
    pub fn now(&self, seconds: f64) -> u64 {
        let mixed = self.mixed.load(Relaxed);
        let ahead = f64::from_bits(self.ahead.load(Relaxed));
        if ahead == 0.0 {
            return mixed;
        }
        let now = seconds * f64::from(RATE) - ahead;
        (now.max(0.0) as u64).clamp(mixed, mixed + u64::from(RATE) / 10)
    }
}

/// Through four points that are equally far apart, between the middle two.
pub fn curve([a, b, c, d]: [f32; 4], part: f32) -> f32 {
    let one = 0.5 * (c - a);
    let two = a - 2.5 * b + 2.0 * c - 0.5 * d;
    let three = 0.5 * (d - a) + 1.5 * (b - c);
    ((three * part + two) * part + one) * part + b
}

/// Takes the high part away, in the way that a browser does.
#[derive(Clone, Copy, Debug, Default)]
pub struct Dull {
    past: [f32; 2],
}

impl Dull {
    /// The numbers of the filter for this pitch.
    pub fn numbers(highest: f32) -> [f32; 5] {
        // A little louder right at the edge: 1 decibel, as it is in a browser if nobody says anything else.
        const EDGE: f32 = 1.122_018_5;
        let half = RATE as f32 / 2.0;
        if highest >= half || cfg!(fault = "walls_let_everything_through") {
            return [1.0, 0.0, 0.0, 0.0, 0.0];
        }
        let (sin, cos) = sin_cos(PI * highest.max(10.0) / half);
        let wide = sin / (2.0 * EDGE);
        let less = 1.0 / (1.0 + wide);
        let middle = (1.0 - cos) * less;
        [middle * 0.5, middle, middle * 0.5, -2.0 * cos * less, (1.0 - wide) * less]
    }

    pub fn change(&mut self, sound: &mut [f32; BLOCK], mut numbers: [f32; 5], steps: Option<[f32; 5]>) {
        let [mut one, mut two] = self.past;
        for sample in sound {
            if let Some(steps) = steps {
                numbers.iter_mut().zip(steps).for_each(|(number, step)| *number += step);
            }
            let [b0, b1, b2, a1, a2] = numbers;
            let out = b0 * *sample + one;
            one = b1 * *sample - a1 * out + two;
            two = b2 * *sample - a2 * out;
            *sample = out;
        }
        // Tiny numbers are slow, and nobody hears them.
        self.past = [one, two].map(|part| if part.abs() < 1e-15 { 0.0 } else { part });
    }
}

struct Playing {
    number: u64,
    samples: Arc<[f32]>,
    kind: Kind,
    from: u64,
    /// Which sample is next, and how far between it and the one after.
    at: f64,
    pitch: Slide,
    loud: Slide,
    highest: Slide,
    walls: Slide,
    numbers: [f32; 5],
    dull: Dull,
    ears: Ears,
    /// From 0 to 1, and what it changes by with each sample. It ends when it is at 0.
    fade: f32,
    fades: f32,
    /// Blocks until it is over, once there are no more samples.
    rings: u8,
}

impl Playing {
    fn ends(&self) -> bool {
        self.fades < 0.0
    }

    fn end(&mut self, seconds: f32) {
        let step = -1.0 / (seconds * RATE as f32).max(1.0);
        self.fades = if self.ends() { self.fades.min(step) } else { step };
    }

    fn change(&mut self, how: How) {
        self.loud.to(how.loud);
        self.pitch.to(how.pitch);
        self.highest.to(how.highest);
        self.walls.to(how.walls);
        self.ears.place(how.at);
    }

    /// The next samples at its own pitch. False when it is over.
    fn read(&mut self, into: &mut [f32]) -> bool {
        let pitch = self.pitch.step();
        let (samples, count) = (&*self.samples, self.samples.len());
        if self.kind_goes_on() {
            for (i, out) in into.iter_mut().enumerate() {
                let (now, part) = (self.at as usize, self.at.fract() as f32);
                let four = if now > 0 && now + 2 < count {
                    [samples[now - 1], samples[now], samples[now + 1], samples[now + 2]]
                } else {
                    [count - 1, 0, 1, 2].map(|off| samples[(now + off) % count])
                };
                *out = curve(four, part);
                self.at = (self.at + f64::from(pitch.at(i))) % count as f64;
            }
            return true;
        }
        let known = |at: Option<usize>| at.and_then(|at| samples.get(at)).copied().unwrap_or_default();
        for (i, out) in into.iter_mut().enumerate() {
            let (now, part) = (self.at as usize, self.at.fract() as f32);
            if now >= count {
                self.rings = self.rings.saturating_sub(1);
                break;
            }
            let four = if now > 0 && now + 2 < count {
                [samples[now - 1], samples[now], samples[now + 1], samples[now + 2]]
            } else {
                [known(now.checked_sub(1)), known(Some(now)), known(Some(now + 1)), known(Some(now + 2))]
            };
            *out = curve(four, part);
            self.at += f64::from(pitch.at(i));
        }
        self.rings > 0
    }

    fn kind_goes_on(&self) -> bool {
        matches!(self.kind, Kind::On(_))
    }
}

/// All that goes together before it is heard.
struct Buses {
    ears: [[f32; BLOCK]; 2],
    walls: [f32; BLOCK],
    music: [f32; BLOCK],
}

impl Playing {
    /// Adds its part of a block that begins with this sample. False when it is over.
    fn add(&mut self, now: u64, buses: &mut Buses) -> bool {
        #[cfg(fault = "music_comes_at_once")]
        let now = if self.kind == Kind::Note { now.max(self.from) } else { now };
        if self.from >= now + BLOCK as u64 {
            return !self.ends();
        }
        let mut sound = [0.0; BLOCK];
        let mut goes_on = self.read(&mut sound[self.from.saturating_sub(now) as usize..]);
        let loud = self.loud.step();
        if self.kind != Kind::Note {
            let was = self.highest.now();
            let highest = self.highest.step();
            let old = self.numbers;
            let steps = (!highest.is_flat() || was != highest.end()).then(|| {
                self.numbers = Dull::numbers(self.highest.now());
                std::array::from_fn(|i| (self.numbers[i] - old[i]) / BLOCK as f32)
            });
            self.dull.change(&mut sound, old, steps);
        }
        for (i, sample) in sound.iter_mut().enumerate() {
            *sample *= loud.at(i) * self.fade;
            self.fade = (self.fade + self.fades).clamp(0.0, 1.0);
        }
        if self.fades > 0.0 && self.fade == 1.0 {
            self.fades = 0.0;
        }
        goes_on &= !(self.ends() && self.fade == 0.0);
        if self.kind == Kind::Note {
            buses.music.iter_mut().zip(sound).for_each(|(bus, sample)| *bus += sample);
        } else {
            let walls = self.walls.step();
            buses.walls.iter_mut().zip(sound).enumerate().for_each(|(i, (bus, s))| *bus += s * walls.at(i));
            self.ears.add(&sound, &mut buses.ears);
        }
        goes_on
    }
}

/// See the top of this file.
pub struct Mixer {
    orders: Consumer<Order>,
    told: Arc<Told>,
    playing: Vec<Playing>,
    rooms: Rooms,
    all: Slide,
    music: Slide,
    limit: Limit,
    /// How much of it is there while the window is hidden and comes back.
    awake: f32,
    rests: bool,
    /// Samples mixed. It stands still while the mixer rests, and so does all music.
    now: u64,
    buses: Box<Buses>,
    /// How much of the finished block is taken.
    taken: usize,
}

/// A mixer, and the line on which it gets its orders.
pub fn mixer(walls: Arc<Walls>) -> (Producer<Order>, Arc<Told>, Mixer) {
    let (to, orders) = RingBuffer::new(ORDERS);
    let told = Arc::new(Told::default());
    let mixer = Mixer {
        orders,
        told: told.clone(),
        playing: Vec::with_capacity(PLACES),
        rooms: Rooms::new(walls),
        all: Slide::new(0.0, QUICK),
        music: Slide::new(0.0, QUICK),
        limit: Limit::new(),
        awake: 1.0,
        rests: false,
        now: 0,
        buses: Box::new(Buses { ears: [[0.0; BLOCK]; 2], walls: [0.0; BLOCK], music: [0.0; BLOCK] }),
        taken: BLOCK,
    };
    (to, told, mixer)
}

impl Mixer {
    /// The next sample for both ears. Never beyond 1, and always a number.
    pub fn next(&mut self) -> [f32; 2] {
        if self.taken == BLOCK {
            self.block();
            self.taken = 0;
        }
        let at = self.taken;
        self.taken += 1;
        [self.buses.ears[0][at], self.buses.ears[1][at]]
    }

    fn find(&mut self, number: u64) -> Option<&mut Playing> {
        self.playing.iter_mut().find(|one| one.number == number)
    }

    fn take(&mut self, order: Order) {
        match order {
            Order::Begin { number, samples, kind, from, how } => {
                self.begin(number, samples, kind, from, how);
            }
            Order::Change { number, how } => {
                if let Some(one) = self.find(number) {
                    one.change(how);
                }
            }
            Order::End { number, seconds } => {
                if let Some(one) = self.find(number) {
                    one.end(if cfg!(fault = "a_sound_ends_with_a_click") { 0.0 } else { seconds });
                }
            }
            Order::Room(shares) => self.rooms.mix(shares),
            Order::Volume { all, music } => {
                self.all.to(all);
                self.music.to(music);
                if self.now == 0 {
                    self.all.jump(all);
                    self.music.jump(music);
                }
            }
            Order::Rest(rests) => self.rests = rests,
        }
    }

    fn begin(&mut self, number: u64, samples: Arc<[f32]>, kind: Kind, from: u64, how: How) {
        if samples.is_empty() {
            return;
        }
        if self.playing.iter().filter(|one| !one.ends()).count() >= MOST {
            // The quietest makes room. What goes on would never come back, so it stays.
            let quietest = self
                .playing
                .iter_mut()
                .filter(|one| !one.ends() && !one.kind_goes_on())
                .min_by(|a, b| a.loud.now().total_cmp(&b.loud.now()));
            if let Some(one) = quietest {
                one.end(MAKES_ROOM);
            }
        }
        if self.playing.len() == PLACES {
            self.told.dropped.fetch_add(1, Relaxed);
            return;
        }
        let way = match kind {
            Kind::Once(way) | Kind::On(way) => way,
            Kind::Note => Way::Far,
        };
        let goes_on = matches!(kind, Kind::On(_));
        self.playing.push(Playing {
            number,
            samples,
            kind,
            from,
            at: 0.0,
            // As quickly as in the browser.
            pitch: Slide::new(how.pitch, 0.05),
            loud: Slide::new(how.loud, 0.08),
            highest: Slide::new(how.highest, 0.08),
            walls: Slide::new(how.walls, 0.08),
            numbers: Dull::numbers(how.highest),
            dull: Dull::default(),
            ears: Ears::new(way, how.at),
            fade: if goes_on { 0.0 } else { 1.0 },
            fades: if goes_on { 1.0 / (BEGINS * RATE as f32) } else { 0.0 },
            rings: RINGS,
        });
    }

    fn block(&mut self) {
        while let Ok(order) = self.orders.pop() {
            self.take(order);
        }
        let Buses { ears, walls, music } = &mut *self.buses;
        *ears = [[0.0; BLOCK]; 2];
        if self.rests && self.awake == 0.0 {
            return;
        }
        (*walls, *music) = ([0.0; BLOCK], [0.0; BLOCK]);
        let now = self.now;
        let mut i = 0;
        while i < self.playing.len() {
            if self.playing[i].add(now, &mut self.buses) {
                i += 1;
            } else {
                self.playing.swap_remove(i);
            }
        }
        let Buses { ears, walls, music } = &mut *self.buses;
        self.rooms.add(walls, ears);
        let (loud, louder) = (self.all.step(), self.music.step());
        for ear in ears.iter_mut() {
            for (i, (sample, note)) in ear.iter_mut().zip(music.iter()).enumerate() {
                *sample = (*sample + note * louder.at(i)) * loud.at(i);
            }
        }
        self.limit.press(ears);
        if !self.limit.is_well() {
            self.limit = Limit::new();
        }
        let step = 1.0 / (BEGINS * RATE as f32) * if self.rests { -1.0 } else { 1.0 };
        let mut loudest = 0.0_f32;
        for i in 0..BLOCK {
            self.awake = (self.awake + step).clamp(0.0, 1.0);
            for ear in ears.iter_mut() {
                // Whatever went wrong before, a loudspeaker gets a number that it can play.
                let sample = ceiling(ear[i]) * self.awake;
                ear[i] = if sample.is_finite() { sample.clamp(-1.0, 1.0) } else { 0.0 };
                loudest = loudest.max(ear[i].abs());
            }
        }
        self.now += BLOCK as u64;
        self.told.mixed.store(self.now, Relaxed);
        self.told.sounding.fetch_max(self.playing.len() as u32, Relaxed);
        // These are all above 0, and the bits of such numbers are in the same order as they are.
        self.told.loudest.fetch_max(loudest.to_bits(), Relaxed);
    }
}
