//! Models as text.
//!
//! A model is a list of simple solids that flow into each other, on a set of bones. That is easy to write, to
//! read, to compare and to change for an agent, and small to send. It becomes a smooth mesh when a game starts.
//!
//! ```text
//! fine 0.02                                     the size of the smallest detail in metres
//! paint suit 0.3 0.35 0.4 rough 0.7 material cloth
//! paint visor 1 0.6 0.2 glow 3
//! bone hips at 0 1 0                            a bone, and where it turns
//! bone head in hips at 0 1.6 0                  another one that hangs on it
//! limb hips suit from 0 1 0 to 0 1.4 0 thick 0.16 0.2
//! ball head suit at 0 1.7 0 size 0.24 0.3 0.28 blend 0.05
//! cut box head visor at 0 1.72 -0.15 size 0.2 0.06 0.1 round 0.02
//! both limb hips suit from 0.1 0.95 0 to 0.1 0.5 0 thick 0.09 0.07      on both sides
//! spot eyes in head at 0 1.72 -0.1              a place to hang things on
//! ```
//!
//! Things face `-Z`, with `+X` to their right and `+Y` up. After `both`, bones and spots get `.r` and `.l` at
//! the end of their names, and a part on bone `arm` belongs to `arm.r` on the right and `arm.l` on the left.

pub mod layers;
mod mesh;
mod read;
mod solid;

pub use das_asset::Bone;
pub use mesh::{Mesh, MeshPoint};

use das_math::{Quat, Vec3};

/// What things can be made of. The colour is always their own.
pub mod material {
    /// Smooth and even.
    pub const PLAIN: u32 = 0;
    /// Painted panels with seams and bolts.
    pub const PANELS: u32 = 1;
    /// Metal floor plates with a tread.
    pub const PLATES: u32 = 2;
    pub const CONCRETE: u32 = 3;
    /// Painted metal that has seen use.
    pub const WORN: u32 = 4;
    pub const ICE: u32 = 5;
    pub const ROCK: u32 = 6;
    /// The hard skin of a creature.
    pub const SHELL: u32 = 7;
    pub const FLESH: u32 = 8;
    pub const CLOTH: u32 = 9;
    pub const BRUSHED: u32 = 10;
    pub const GRATE: u32 = 11;
    /// Rubber and plastic.
    pub const RUBBER: u32 = 12;
    pub const SOIL: u32 = 13;
    pub const SAND: u32 = 14;
    pub const SNOW: u32 = 15;
    /// Short grass and moss.
    pub const GRASS: u32 = 16;
    pub const BARK: u32 = 17;
    /// Thin and green: light comes through from behind.
    pub const LEAF: u32 = 18;
    pub const BRICK: u32 = 19;
    /// Round stones side by side.
    pub const PAVING: u32 = 20;
    /// Boards.
    pub const WOOD: u32 = 21;
    /// Those that have a pattern. A leaf is too small for one, and plain has none.
    pub const COUNT: u32 = 20;
    pub const NAMES: [&str; 22] = [
        "plain", "panels", "plates", "concrete", "worn", "ice", "rock", "shell", "flesh", "cloth", "brushed",
        "grate", "rubber", "soil", "sand", "snow", "grass", "bark", "leaf", "brick", "paving", "wood",
    ];
}

/// A named place on a model: where the shot leaves, or where a hand goes.
#[derive(Clone, Debug, PartialEq)]
pub struct Named {
    pub name: String,
    pub bone: usize,
    pub at: Vec3,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Paint {
    pub color: Vec3,
    pub roughness: f32,
    pub metal: f32,
    pub glow: f32,
    pub material: u32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Form {
    /// Half its size along each axis.
    Ball {
        half: Vec3,
    },
    /// From one point to another along its own axes, with a radius at each.
    Limb {
        to: Vec3,
        thick: [f32; 2],
    },
    Box {
        half: Vec3,
        round: f32,
    },
    /// With flat ends.
    Tube {
        to: Vec3,
        thick: f32,
        round: f32,
    },
    /// Around its own `Y`.
    Ring {
        radius: f32,
        thick: f32,
    },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Part {
    pub form: Form,
    pub at: Vec3,
    pub turn: Quat,
    pub bone: usize,
    pub paint: usize,
    /// It flows into what comes before it over this many metres.
    pub blend: f32,
    /// Takes away and does not add.
    pub cut: bool,
}

/// What a text describes.
#[derive(Clone, Debug, PartialEq)]
pub struct Model {
    pub fine: f32,
    pub paints: Vec<Paint>,
    pub bones: Vec<Bone>,
    pub parts: Vec<Part>,
    pub spots: Vec<Named>,
}

impl Model {
    /// Reads a text. Says which line is wrong, and how to put it right.
    pub fn read(text: &str) -> Result<Self, String> {
        read::read(text, &layers::Materials::default())
    }

    /// The same, for a game that has materials of its own.
    ///
    /// # Errors
    /// As in [`read`](Self::read).
    pub fn read_with(text: &str, materials: &layers::Materials) -> Result<Self, String> {
        read::read(text, materials)
    }

    pub fn bone(&self, name: &str) -> Option<usize> {
        self.bones.iter().position(|bone| bone.name == name)
    }

    pub fn spot(&self, name: &str) -> Option<&Named> {
        self.spots.iter().find(|spot| spot.name == name)
    }

    /// Its surface. A larger `coarse` gives fewer triangles: 1 is as fine as the text says, 3 is good for far away.
    pub fn mesh(&self, coarse: f32) -> Mesh {
        mesh::make(self, coarse)
    }
}
