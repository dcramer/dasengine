//! Trees, pines, bushes, ferns, stones and grass, grown from one line of text each.
//!
//! ```text
//! plant 1 tree leaves 0.24 0.36 0.10 bark 0.32 0.26 0.20 leaf 0.24 crown 0.42 start 0.35
//! plant 2 stone color 0.45 0.43 0.40 surface rock
//! ```
//!
//! No two of them are the same: the number of a plant decides how its branches turn. Every plant can be made in four
//! levels, from every single leaf to a rough shape for the far side of a valley, and they look alike from where they
//! are used. A mesh is the same on every machine, and takes a few milliseconds, so make them on another thread.

mod grass;
mod mesh;
mod stone;
mod tree;

pub use grass::Blades;
pub use mesh::{Leafy, NEEDLES, Shape};

use das_math::Vec3;
use das_render::material;
use std::collections::BTreeMap;

/// Levels from the finest to the coarsest.
pub const LEVELS: u8 = 4;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Kind {
    /// With branches that spread, and a round crown.
    #[default]
    Tree,
    /// A straight trunk with rings of branches that get shorter to the top.
    Pine,
    /// Many thin stems from the ground.
    Bush,
    /// Long leaves that bend out from the middle.
    Fern,
    Stone,
}

const KINDS: [(&str, Kind); 5] = [
    ("tree", Kind::Tree),
    ("pine", Kind::Pine),
    ("bush", Kind::Bush),
    ("fern", Kind::Fern),
    ("stone", Kind::Stone),
];

/// What one kind of plant looks like.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plant {
    pub kind: Kind,
    /// As the eye sees them, from 0 to 1.
    pub leaves: Vec3,
    /// The bark of a tree, or all of a stone.
    pub bark: Vec3,
    /// Metres from one end of a twig with leaves to the other.
    pub leaf: f32,
    /// How far the crown reaches to each side, as a part of how tall it is.
    pub crown: f32,
    /// How far up the first branches are, from 0 to 1.
    pub start: f32,
    /// How many leaves there are, compared with a healthy one.
    pub full: f32,
    /// What bark and stones are made of. See [`material`].
    pub surface: u32,
}

impl Default for Plant {
    fn default() -> Self {
        Self {
            kind: Kind::Tree,
            leaves: Vec3::new(0.24, 0.36, 0.12),
            bark: Vec3::new(0.34, 0.28, 0.22),
            leaf: 0.5,
            crown: 0.42,
            start: 0.35,
            full: 1.0,
            surface: material::BARK,
        }
    }
}

/// How large a plant is, as the land says.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Size {
    pub tall: f32,
    /// The radius of its trunk at the ground, or of a stone.
    pub trunk: f32,
}

impl Plant {
    /// Reads the lines of a text that start with `plant`. Other lines are for others.
    pub fn read(text: &str) -> Result<BTreeMap<u16, Self>, String> {
        let mut plants = BTreeMap::new();
        for (number, line) in text.lines().enumerate() {
            let words: Vec<&str> =
                line.split_whitespace().take_while(|word| !word.starts_with("//")).collect();
            if words.first() == Some(&"plant") {
                let read =
                    Self::read_line(&words[1..]).map_err(|what| format!("line {}: {what}", number + 1))?;
                plants.insert(read.0, read.1);
            }
        }
        Ok(plants)
    }

    fn read_line(words: &[&str]) -> Result<(u16, Self), String> {
        let number = words.first().and_then(|word| word.parse().ok());
        let number = number.ok_or("plant needs a number and a kind, such as plant 1 tree")?;
        let name = words.get(1).copied().unwrap_or("nothing");
        let kind = KINDS.iter().find(|(known, _)| *known == name).ok_or_else(|| {
            format!("{name} is no kind of plant. There is {}", KINDS.map(|(name, _)| name).join(", "))
        })?;
        let mut plant = Self { kind: kind.1, ..Self::default() };
        if kind.1 == Kind::Stone {
            (plant.surface, plant.bark) = (material::ROCK, Vec3::new(0.46, 0.44, 0.41));
        }
        let mut words = words[2..].iter();
        while let Some(word) = words.next() {
            if *word == "surface" {
                let name = words.next().copied().unwrap_or("nothing");
                let found = material::NAMES.iter().position(|known| *known == name);
                plant.surface = found.ok_or_else(|| {
                    format!("{name} is not a surface. There is {}", material::NAMES.join(", "))
                })? as u32;
                continue;
            }
            let mut number = |low: f32, high: f32| {
                let next = words.next().and_then(|word| word.parse::<f32>().ok());
                let next = next.ok_or_else(|| format!("{word} needs a number"))?;
                if (low..=high).contains(&next) {
                    Ok(next)
                } else {
                    Err(format!("{word} is {next}, and must be from {low} to {high}"))
                }
            };
            let mut color =
                || Ok::<_, String>(Vec3::new(number(0.0, 1.0)?, number(0.0, 1.0)?, number(0.0, 1.0)?));
            match *word {
                "leaves" => plant.leaves = color()?,
                "bark" | "color" => plant.bark = color()?,
                "leaf" => plant.leaf = number(0.02, 3.0)?,
                "crown" => plant.crown = number(0.05, 3.0)?,
                "start" => plant.start = number(0.0, 0.9)?,
                "full" => plant.full = number(0.0, 4.0)?,
                _ => {
                    return Err(format!(
                        "{word} is not known here. Use leaves, bark, color, leaf, crown, start, full or surface"
                    ));
                }
            }
        }
        Ok((number, plant))
    }

    /// Its mesh. Level 0 has every leaf, and [`LEVELS`]` - 1` is only a rough shape. Plants with another `form` have
    /// other branches.
    pub fn grow(&self, size: Size, form: u32, level: u8) -> Shape {
        let level = level.min(LEVELS - 1);
        let sound =
            |value: f32, low: f32, high: f32| if value.is_finite() { value.clamp(low, high) } else { low };
        let size = Size { tall: sound(size.tall, 0.02, 200.0), trunk: sound(size.trunk, 0.0, 20.0) };
        match self.kind {
            Kind::Tree => tree::tree(self, size, form, level),
            Kind::Pine => tree::pine(self, size, form, level),
            Kind::Bush => tree::bush(self, size, form, level),
            Kind::Fern => tree::fern(self, size, form, level),
            Kind::Stone => stone::stone(self, size, form, level),
        }
    }

    /// Up to how many metres away each level looks right, for a plant that is so many metres tall.
    pub fn distances(tall: f32) -> [f32; LEVELS as usize] {
        // Fine enough means that nothing of it is larger than a few pixels.
        let near = (tall * 2.6).clamp(5.0, 30.0);
        [near, near * 2.8, near * 7.0, near * 40.0]
    }

    /// How many bytes [`Plant::to_bytes`] takes.
    pub const BYTES: usize = 42;

    /// For sending it to another thread.
    pub fn to_bytes(&self) -> [u8; Self::BYTES] {
        let mut out = [0; Self::BYTES];
        out[0] = self.kind as u8;
        out[1] = self.surface as u8;
        let (leaves, bark) = (self.leaves, self.bark);
        let numbers = [
            leaves.x, leaves.y, leaves.z, bark.x, bark.y, bark.z, self.leaf, self.crown, self.start,
            self.full,
        ];
        for (out, number) in out[2..].as_chunks_mut::<4>().0.iter_mut().zip(numbers) {
            *out = number.to_bits().to_le_bytes();
        }
        out
    }

    /// `None` if these bytes are no plant.
    pub fn from_bytes(bytes: &[u8]) -> Option<Self> {
        if bytes.len() != Self::BYTES {
            return None;
        }
        let kind = KINDS.iter().find(|(_, kind)| *kind as u8 == bytes[0])?.1;
        let mut n = [0.0_f32; 10];
        for (n, bytes) in n.iter_mut().zip(bytes[2..].as_chunks::<4>().0) {
            *n = f32::from_bits(u32::from_le_bytes(*bytes));
        }
        let sound = n.iter().all(|n| n.is_finite() && (0.0..=10.0).contains(n)) && n[6] >= 0.02;
        sound.then_some(Self {
            kind,
            leaves: Vec3::new(n[0], n[1], n[2]),
            bark: Vec3::new(n[3], n[4], n[5]),
            leaf: n[6],
            crown: n[7],
            start: n[8],
            full: n[9],
            surface: u32::from(bytes[1]),
        })
    }
}
