//! What surroundings do to a sound: walls throw it back, and air swallows its high parts.

use das_math::{Random, exp, powf};

/// Metres that sound travels in a second.
const SPEED: f32 = 343.0;

/// What is around the ear.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Room {
    /// Metres to the walls, in the middle.
    pub size: f32,
    /// How much of what is around and above is open, from 0 in a closed room to 1 on a plain or in space.
    pub open: f32,
    /// How much the walls swallow: 0 is bare metal and 1 is a wardrobe full of coats.
    pub soft: f32,
}

impl Default for Room {
    /// Nothing around that throws anything back.
    fn default() -> Self {
        Self { size: 10.0, open: 1.0, soft: 0.3 }
    }
}

/// Echoes that are made once and mixed for each room.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Echo {
    /// A corridor, a cabin, a cupboard.
    Close,
    Room,
    Hall,
    /// Walls and slopes far away under an open sky.
    Outside,
}

impl Echo {
    pub const ALL: [Self; 4] = [Self::Close, Self::Room, Self::Hall, Self::Outside];

    /// Seconds until it cannot be heard, how quickly it dies, how dull it is at the end, and the first walls in seconds.
    fn about(self) -> (f32, f32, f32, [f32; 2]) {
        match self {
            Self::Close => (0.45, 15.0, 0.55, [0.003, 0.012]),
            Self::Room => (1.2, 5.8, 0.80, [0.009, 0.034]),
            Self::Hall => (3.2, 2.2, 0.93, [0.026, 0.095]),
            Self::Outside => (2.6, 1.9, 0.965, [0.12, 0.62]),
        }
    }

    /// What it makes of a click, for the left and the right ear.
    pub fn samples(self, rate: f32) -> [Vec<f32>; 2] {
        let (seconds, dies, dull, [first, last]) = self.about();
        let count = (rate * seconds) as usize;
        [0_u64, 1].map(|ear| {
            let mut random = Random::for_each_of(11, self as u64, ear);
            let mut low = 0.0;
            // Under the sky there is hardly anything between the single walls.
            let thick = if self == Self::Outside { 0.12 } else { 1.0 };
            let mut out: Vec<f32> = (0..count)
                .map(|i| {
                    let time = i as f32 / rate;
                    // More and more of the high parts are gone with each wall.
                    let keep = 0.25 + (dull - 0.25) * powf((time / seconds).min(1.0), 0.5);
                    low = low * keep + random.between(-1.0, 1.0) * (1.0 - keep) * (1.0 + 2.0 * keep);
                    let begins = ((time - first * 0.5) / first).clamp(0.0, 1.0);
                    low * exp(-time * dies) * begins * thick
                })
                .collect();
            // The first walls stand alone, and tell how large it is.
            for wall in 0..7 {
                let part = wall as f32 / 6.0;
                let time = first + (last - first) * part * random.between(0.8, 1.2);
                let loud =
                    random.between(0.5, 1.0) * exp(-time * dies) * if wall % 2 == 0 { 3.0 } else { -3.0 };
                let wide = (rate * if self == Self::Outside { 0.0022 } else { 0.00015 }) as usize + 1;
                for i in 0..wide {
                    if let Some(sample) = out.get_mut((time * rate) as usize + i) {
                        *sample += loud / powf(wide as f32, 0.6);
                    }
                }
            }
            // All echoes are as strong, so that only the mix decides.
            let power: f32 = out.iter().map(|s| s * s).sum::<f32>().max(1e-9);
            out.iter_mut().for_each(|s| *s /= power.sqrt());
            out
        })
    }
}

impl Room {
    /// How much of each echo is heard, in the order of [`Echo::ALL`].
    pub fn mix(&self) -> [f32; 4] {
        let open = if self.open.is_finite() { self.open.clamp(0.0, 1.0) } else { 1.0 };
        let hard = 1.0 - 0.85 * if self.soft.is_finite() { self.soft.clamp(0.0, 1.0) } else { 1.0 };
        let size = if self.size.is_finite() { self.size.clamp(0.3, 200.0) } else { 200.0 };
        // Rooms of 1.5, 4.5 and 14 metres are one kind each, and all others are between two of them.
        let place = (powf(size / 1.5, 0.5) - 1.0) / (powf(3.0, 0.5) - 1.0);
        let place = if place > 1.0 { 1.0 + (place - 1.0) / 1.732 } else { place }.clamp(0.0, 2.0);
        let near = |kind: f32| (1.0 - (place - kind).abs()).max(0.0);
        let inside = (1.0 - open) * (1.0 - open) * hard * 0.42;
        #[cfg(fault = "plains_echo")]
        let outside = 0.5;
        #[cfg(not(fault = "plains_echo"))]
        let outside = open * (1.0 - open) * hard * 1.1;
        [near(0.0) * inside, near(1.0) * inside, near(2.0) * inside * 1.15, outside]
    }
}

/// Seconds until a sound arrives.
pub fn arrives(metres: f32) -> f32 {
    if metres.is_finite() { (metres / SPEED).clamp(0.0, 12.0) } else { 0.0 }
}

/// What is above this pitch does not arrive. `dull` is how much walls take, from 0 to 1, and air takes the rest.
pub fn highest(dull: f32, metres: f32) -> f32 {
    let walls = 19_000.0 * exp(-dull.clamp(0.0, 1.0) * 3.6);
    let air = 20_000.0 / (1.0 + powf(metres.clamp(0.0, 20_000.0) / 90.0, 1.25));
    walls.min(air).max(120.0)
}
