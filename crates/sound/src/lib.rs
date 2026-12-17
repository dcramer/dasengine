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
//! ```
//!
//! Each line after `sound NAME` is a layer. `at` is when it starts and `for` how long it lasts, in seconds.
//! `rise` is how long it takes to reach full loudness, and `fade` how quickly it dies away after that: 7 is
//! about a second, 70 a tenth. `from` and `to` are its pitch in hertz. `low` and `high` keep what is below or
//! above a pitch, and two numbers go from the first to the second. `wobble` is how many times a second and how
//! much the pitch goes up and down. `drive` makes it rough.
//!
//! A line `says A door opens` is shown to players who want captions. For music see [`Piece::read`].

mod make;
mod music;
mod read;

pub use music::{Music, Note, Piece};

/// Samples in each second.
pub const RATE: u32 = 32_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Tone(Shape),
    Noise,
    /// A few pitches that do not fit together, as in struck metal.
    Ring,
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
}

#[derive(Clone, Debug, PartialEq)]
pub struct Sound {
    pub name: String,
    pub vary: f32,
    pub loops: bool,
    /// What it is, for those who do not hear it.
    pub says: String,
    pub layers: Vec<Layer>,
}

impl Sound {
    /// Reads any number of sounds. Says which line is wrong, and how to put it right.
    pub fn read(text: &str) -> Result<Vec<Self>, String> {
        read::read(text)
    }

    /// Its samples, from -1 to 1. The same every time and everywhere.
    pub fn samples(&self) -> Vec<f32> {
        make::make(self)
    }
}
