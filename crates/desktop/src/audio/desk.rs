//! The other end of the mixer's line: it knows all sounds, and decides which may begin.

use super::{
    AudioOut, Note, Voice,
    ears::Way,
    mixer::{How, Kind, MAKES_ROOM, Order, Told},
};
use crate::clock;
use das_client::{Heard, voices::Voices};
use das_math::{Random, Vec3};
use das_sound::{RATE, arrives, highest};
use rtrb::Producer;
use std::{
    collections::BTreeMap,
    sync::{Arc, atomic::Ordering::Relaxed},
};

/// Sounds that start in the same picture and are this many or more are too many to tell apart.
const MOST_AT_ONCE: usize = 24;
/// Louder than this, a sound is worth the better way of the [ears](super::ears).
const NEAR: f32 = 0.25;
/// Seconds that a sound takes to end when it goes on no more.
const ENDS: f32 = 0.3;
/// The numbers of sounds that go on begin here, so that they are never the same as those that play once.
const ON: u64 = 1 << 63;

#[derive(Default)]
struct Takes {
    all: Vec<Arc<[f32]>>,
    last: usize,
}

struct Line {
    to: Producer<Order>,
    told: Arc<Told>,
}

pub struct Desk {
    /// `None` while there is no loudspeaker.
    line: Option<Line>,
    /// What did not fit on the line, and must arrive.
    late: Vec<Order>,
    /// Kept for as long as there is a mixer: the last one to let go of samples gives back their memory, and that takes time.
    takes: Vec<Takes>,
    random: Random,
    voices: Voices,
    /// Those that go on, and the mixer's numbers for them.
    on: BTreeMap<u32, u64>,
    count: u64,
    room: [f32; 4],
    volume: [f32; 2],
    rests: bool,
    began: u32,
}

impl Desk {
    pub fn new() -> Self {
        Self {
            line: None,
            late: Vec::new(),
            takes: Vec::new(),
            random: Random::new(5),
            voices: Voices::default(),
            on: BTreeMap::new(),
            count: 0,
            room: [0.0; 4],
            volume: [0.0; 2],
            rests: false,
            began: 0,
        }
    }

    /// There is a new mixer. It is told how things stand, and all that goes on begins again with the next picture.
    pub fn plug_in(&mut self, to: Producer<Order>, told: Arc<Told>) {
        self.line = Some(Line { to, told });
        self.late.clear();
        self.on.clear();
        self.voices = Voices::default();
        let [all, music] = self.volume;
        self.must(Order::Volume { all, music });
        self.must(Order::Room(self.room));
        self.must(Order::Rest(self.rests));
    }

    /// Whether anybody hears it. Without a mixer, or once its thread is gone, nothing is worth sending.
    fn is_heard(&mut self) -> bool {
        if self.line.as_ref().is_some_and(|line| line.to.is_abandoned()) {
            self.line = None;
            self.late.clear();
        }
        self.line.is_some()
    }

    /// False if the line is full. Then the mixer stands still, and what was to begin is long over when it goes on.
    fn may(&mut self, order: Order) -> bool {
        let Some(line) = &mut self.line else { return false };
        let mut late = std::mem::take(&mut self.late).into_iter();
        while let Some(old) = late.next() {
            if let Err(rtrb::PushError::Full(old)) = line.to.push(old) {
                self.late = std::iter::once(old).chain(late).collect();
                return false;
            }
        }
        line.to.push(order).is_ok()
    }

    /// Sends it later if the line is full.
    fn must(&mut self, order: Order) {
        let again = match &order {
            Order::End { number, seconds } => Order::End { number: *number, seconds: *seconds },
            Order::Room(shares) => Order::Room(*shares),
            Order::Volume { all, music } => Order::Volume { all: *all, music: *music },
            Order::Rest(rests) => Order::Rest(*rests),
            // What begins or changes is sent again with every picture, or is not worth it.
            Order::Begin { .. } | Order::Change { .. } => return,
        };
        if !self.may(order) && self.line.is_some() {
            self.late.push(again);
        }
    }

    /// Never the same take twice in a row, if there are more. `None` while none is made yet.
    fn next_take(&mut self, sound: usize) -> Option<Arc<[f32]>> {
        let Takes { all, last } = self.takes.get_mut(sound)?;
        if all.len() > 1 {
            *last = (*last + 1 + self.random.below(all.len() as u32 - 1) as usize) % all.len();
        }
        all.get(*last).cloned()
    }

    fn begin(&mut self, number: u64, sound: usize, kind: Kind, after: f32, how: How) -> bool {
        let Some(samples) = self.next_take(sound) else { return false };
        let Some(line) = &self.line else { return false };
        // Notes are planned, and must come evenly. All else is late already, and begins as soon as the mixer hears of it.
        let now = if kind == Kind::Note { line.told.now(clock()) } else { line.told.mixed.load(Relaxed) };
        let from = now + (f64::from(clean(after, 0.0, 60.0)) * f64::from(RATE)).round() as u64;
        let begins = self.may(Order::Begin { number, samples, kind, from, how });
        self.began += u32::from(begins && kind != Kind::Note);
        begins
    }
}

/// A number between these two, and the lower one if it is none.
fn clean(number: f32, low: f32, high: f32) -> f32 {
    if number.is_finite() { number.clamp(low, high) } else { low }
}

/// The way to the ear takes more from a sound than the way to all walls, so what is far away is mostly echo.
fn to_walls(metres: f32) -> f32 {
    (Heard::NEAR + metres) / (Heard::NEAR + metres * 0.45)
}

fn how(voice: &Voice) -> (How, f32) {
    let at =
        Vec3::new(clean(voice.at.x, -1e5, 1e5), clean(voice.at.y, -1e5, 1e5), clean(voice.at.z, -1e5, 1e5));
    let metres = at.length();
    let how = How {
        loud: clean(voice.loud, 0.0, 16.0),
        pitch: clean(voice.pitch, 0.0, 16.0),
        highest: highest(clean(voice.dull, 0.0, 1.0), metres),
        walls: to_walls(metres),
        at,
    };
    (how, metres)
}

fn way(how: &How) -> Way {
    if how.loud > NEAR { Way::Near } else { Way::Far }
}

impl AudioOut for Desk {
    fn add(&mut self, sound: usize, samples: Vec<f32>) {
        if self.takes.len() <= sound {
            self.takes.resize_with(sound + 1, Takes::default);
        }
        let samples =
            samples.into_iter().map(|sample| if sample.is_finite() { sample.clamp(-8.0, 8.0) } else { 0.0 });
        self.takes[sound].all.push(samples.collect());
    }

    fn play(&mut self, voices: &[Voice]) {
        // Behind a hidden window time stands still for the mixer, and all of them would come at once later.
        if !self.is_heard() || self.rests {
            return;
        }
        let mut voices: Vec<&Voice> = voices.iter().collect();
        voices.sort_by(|a, b| b.loud.total_cmp(&a.loud));
        let Some(now) = self.line.as_ref().map(|line| line.told.now(clock()) as f64 / f64::from(RATE)) else {
            return;
        };
        for voice in voices.into_iter().take(MOST_AT_ONCE) {
            let (how, metres) = how(voice);
            let Some(Takes { all, last }) = self.takes.get(voice.sound) else { continue };
            let Some(take) = all.get(*last) else { continue };
            // One sees a far explosion before one hears it.
            let after = arrives(metres);
            let lasts = take.len() as f32 / RATE as f32 / how.pitch.max(0.1) + after;
            let Some(new) = self.voices.ask(now, voice.sound as u32, how.loud, f64::from(lasts)) else {
                continue;
            };
            if let Some(number) = new.instead_of {
                self.must(Order::End { number, seconds: MAKES_ROOM });
            }
            self.begin(new.number, voice.sound, Kind::Once(way(&how)), after, how);
        }
    }

    fn keep(&mut self, voices: &[Voice]) {
        if !self.is_heard() {
            return;
        }
        let gone: Vec<(u32, u64)> = self
            .on
            .iter()
            .filter(|(id, _)| !voices.iter().any(|voice| voice.id == **id))
            .map(|(id, number)| (*id, *number))
            .collect();
        for (id, number) in gone {
            self.on.remove(&id);
            self.must(Order::End { number, seconds: ENDS });
        }
        for voice in voices {
            let (how, _) = how(voice);
            if let Some(number) = self.on.get(&voice.id) {
                let number = *number;
                self.may(Order::Change { number, how });
                continue;
            }
            self.count += 1;
            let number = ON + self.count;
            if self.begin(number, voice.sound, Kind::On(way(&how)), 0.0, how) {
                self.on.insert(voice.id, number);
            }
        }
    }

    fn notes(&mut self, notes: &[Note]) {
        if !self.is_heard() || self.rests {
            return;
        }
        for note in notes {
            let how = How {
                loud: clean(note.loud, 0.0, 16.0),
                pitch: clean(note.pitch, 0.0, 16.0),
                highest: RATE as f32,
                walls: 0.0,
                at: Vec3::ZERO,
            };
            self.begin(0, note.sound, Kind::Note, note.after, how);
        }
    }

    fn room(&mut self, mix: [f32; 4]) {
        self.room = mix.map(|share| clean(share, 0.0, 4.0));
        self.must(Order::Room(self.room));
    }

    fn volume(&mut self, all: f32, music: f32) {
        // Twice as far on the slider is about twice as loud to an ear.
        self.volume = [all, music].map(|part| clean(part, 0.0, 1.0)).map(|part| part * part);
        let [all, music] = self.volume;
        self.must(Order::Volume { all, music });
    }

    fn rest(&mut self, rests: bool) {
        self.rests = rests;
        self.must(Order::Rest(rests));
    }

    fn report(&mut self) -> String {
        let made: usize = self.takes.iter().map(|takes| takes.all.len()).sum();
        let began = std::mem::take(&mut self.began);
        if !self.is_heard() {
            return format!("sound: no loudspeaker, {made} takes made");
        }
        let Some(line) = &self.line else { return String::new() };
        let loudest = f32::from_bits(line.told.loudest.swap(0, Relaxed));
        let (sounding, dropped) = (line.told.sounding.swap(0, Relaxed), line.told.dropped.swap(0, Relaxed));
        let loud = if loudest > 1e-5 {
            format!("{:.0} dB at most", das_math::ln(loudest) * 8.685_89)
        } else {
            "silence".to_owned()
        };
        let dropped = if dropped > 0 { format!(", {dropped} had no room") } else { String::new() };
        let room = self.room.map(|share| format!("{share:.2}")).join(" ");
        format!("sound: {began} began, {sounding} at once{dropped}, {loud}, {made} takes made, echo {room}")
    }
}
