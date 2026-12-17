//! Sounds as text.
//!
//! ```text
//! sound shot vary 0.05                    each time up to 5% higher or lower
//! noise for 0.06 loud 1 fade 60 high 900              a crack
//! noise for 0.4 loud 0.5 fade 14 low 5000 600         that gets duller
//! tone  for 0.2 loud 0.9 fade 18 from 190 to 45       a thump
//! ring  at 0.05 for 0.3 loud 0.1 fade 20 from 2100    a click of metal
//!
//! sound hum loop                          goes round without a seam
//! tone for 2 loud 0.2 from 50 shape saw low 300
//!
//! sound crate_falls vary 0.05               a different one each time
//! struck for 0.8 loud 0.8 stuff wood size 0.6 hard 0.5 many 3
//! grains for 0.5 loud 0.2 stuff steel size 0.03 many 12
//!
//! sound grenade vary 0.04
//! blast for 2.5 loud 1 size 1.2
//! grains at 0.25 for 1.6 loud 0.25 stuff concrete size 0.05 many 90
//!
//! sound growl vary 0.06
//! voice for 0.9 loud 0.7 from 80 to 55 size 1.8 mouth 0.2 0.7 rough 0.7
//! ```
//!
//! The first three make tones, and are right for machines, menus and music. The others follow how things really sound:
//! `struck`, `grains` and `scrape` know their `stuff` (steel, sheet, glass, wood, plastic, stone, concrete, earth, flesh,
//! bone), their `size` in metres, and how `hard` the blow is, from 0 to 1. A `blast` has a `size`: 0.1 for a pistol, 0.2
//! for a rifle, 1 for a grenade. A `voice` has a pitch, a `mouth` that opens and closes, and is `rough` when it growls.
//! With `many` it talks, in no language: that many syllables in phrases, each with a vowel of its own. Several of them
//! in one sound are a crowd. `air` streams, whistles at a pitch and is `rough` when it comes in gusts.
//!
//! Recordings are layers too. They come from a file that `cargo das import a.clips` makes:
//!
//! ```text
//! sound step vary 0.06
//! recorded step_concrete loud 0.7                     any of step_concrete_1, step_concrete_2 and so on
//! grains for 0.1 loud 0.05 stuff concrete size 0.01 many 9
//! ```
//!
//! Without `for` one lasts as long as it was recorded. `speed 0.8` plays it slower and lower.
//!
//! Each line after `sound NAME` is a layer. `at` is when it starts and `for` how long it lasts, in seconds.
//! `rise` is how long it takes to reach full loudness, and `fade` how quickly it dies away after that: 7 is
//! about a second, 70 a tenth. `from` and `to` are its pitch in hertz. `low` and `high` keep what is below or
//! above a pitch, and two numbers go from the first to the second. `wobble` is how many times a second and how
//! much the pitch goes up and down. `drive` makes it rough.
//!
//! A line `says A door opens` is shown to players who want captions. For music see [`Piece::read`].

mod clips;
mod make;
mod music;
mod natural;
mod read;
mod room;

pub use clips::{Clip, Clips, LONGEST as LONGEST_CLIP};
pub use music::{Music, Note, Piece};
pub use room::{Echo, Room, arrives, highest};

/// Samples in each second.
pub const RATE: u32 = 48_000;
/// How many different takes there are of a sound that varies.
const TAKES: usize = 4;
/// The same if there are recordings in it: they come in several versions, and are made in no time.
const RECORDED_TAKES: usize = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Tone(Shape),
    Noise,
    /// A few pitches that do not fit together, as in struck metal.
    Ring,
    /// One thing hits another.
    Struck,
    /// Many small pieces fall.
    Grains,
    /// One thing slides over another.
    Scrape,
    /// Gas that is let go at once: shots and explosions.
    Blast,
    /// A throat.
    Voice,
    /// Wind, steam and breath.
    Air,
    /// Real sound. Which of the [`Sound::clips`] it is.
    Recorded(u16),
}

/// What is struck, scraped or falls.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stuff {
    Steel,
    /// Thin metal, such as a locker or a roof.
    Sheet,
    Glass,
    Wood,
    Plastic,
    Stone,
    Concrete,
    /// Soil and sand.
    Earth,
    Flesh,
    Bone,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    Sine,
    Triangle,
    Saw,
    Square,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layer {
    pub kind: Kind,
    pub at: f32,
    pub lasts: f32,
    pub loud: f32,
    pub rise: f32,
    pub fade: f32,
    pub pitch: [f32; 2],
    pub low: Option<[f32; 2]>,
    pub high: Option<[f32; 2]>,
    pub wobble: [f32; 2],
    pub drive: f32,
    pub stuff: Stuff,
    /// Metres. For a blast how strong it is, and for a voice how large the animal is, where 1 is a person.
    pub size: f32,
    /// From 0, a glove, to 1, steel on steel.
    pub hard: f32,
    /// How many pieces, or how often it bounces.
    pub many: f32,
    pub rough: f32,
    /// How far a mouth is open, at the beginning and at the end.
    pub mouth: [f32; 2],
    /// How fast a recording plays, at the beginning and at the end.
    pub speed: [f32; 2],
}

#[derive(Clone, Debug, PartialEq)]
pub struct Sound {
    pub name: String,
    pub vary: f32,
    pub loops: bool,
    /// What it is, for those who do not hear it.
    pub says: String,
    /// The names of all recordings in it.
    pub clips: Vec<String>,
    pub layers: Vec<Layer>,
}

impl Sound {
    /// Reads any number of sounds. Says which line is wrong, and how to put it right.
    pub fn read(text: &str) -> Result<Vec<Self>, String> {
        read::read(text)
    }

    /// Its samples, from -1 to 1. The same every time and everywhere.
    pub fn samples(&self) -> Vec<f32> {
        self.take(0)
    }

    /// The same sound as often as it is worth: nobody strikes twice in the same way. Those that vary have a few takes, and
    /// all others have one.
    pub fn takes(&self) -> usize {
        match self.vary > 0.0 && !self.loops {
            true if self.clips.is_empty() => TAKES,
            true => RECORDED_TAKES,
            false => 1,
        }
    }

    /// The samples of one take. The first is the same as [`samples`](Self::samples).
    pub fn take(&self, take: usize) -> Vec<f32> {
        make::make(self, take, &Clips::default())
    }

    /// The same with recordings. Those that are missing are silent.
    pub fn take_with(&self, take: usize, clips: &Clips) -> Vec<f32> {
        make::make(self, take, clips)
    }
}
