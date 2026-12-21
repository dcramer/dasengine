//! Points of a mesh as a graphics card reads them.

use crate::{FIRST_SKIN, Level};
use das_math::Vec3;

/// Bytes of one point: where it is, which way it faces, its place in the texture, colour, surface, and bones.
pub const POINT_BYTES: usize = 40;
/// Texture places go from minus this to this. One is the whole texture once.
pub const UV_REACH: f32 = 4.0;

/// What the skin after a point's own is for. See [`holes_and_glow`](crate::holes_and_glow).
pub mod extra {
    /// There is nothing more to this skin.
    pub const NONE: u8 = 255;
    pub const GLOWS: u8 = 254;
    /// It may glow too.
    pub const HOLES: u8 = 253;
    /// There is nothing more to it, and it keeps its own colour when a body has a tint: straps and rubber on a suit in the
    /// colour of a team.
    pub const KEEPS: u8 = 252;
    /// The same for a skin that glows.
    pub const KEEPS_AND_GLOWS: u8 = 251;
    /// From 1 to this: there is nothing more to it, but light goes into it and comes out red, as with the skin of people. This
    /// much is all of it. It keeps its own colour too.
    pub const SOFTEST: u8 = 100;

    /// This and the number of a material, such as rock: from close by, its pattern lies on the skin. So stones, trunks and
    /// hulls that are larger than their picture stay sharp.
    pub const CLOSE: u8 = 120;
    /// The same for a skin whose own picture is as fine as a skin can be. It says enough by itself from a few metres on, so
    /// the pattern is only worked out from closer.
    pub const CLOSE_ON_FINE: u8 = 160;

    /// Whether another skin follows for holes and glow.
    pub fn follows(more: u8) -> bool {
        matches!(more, HOLES | GLOWS | KEEPS_AND_GLOWS)
    }
}

/// Everything about how a point looks that comes after its position.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Paint {
    /// The last is one of the [`extra`] numbers, for a point that wears a skin.
    pub color: [u8; 4],
    /// Roughness, metal, glow and material.
    pub stuff: [u8; 4],
    pub bones: [u8; 4],
    pub weights: [u8; 4],
}

/// One corner of an imported mesh.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Corner {
    pub at: Vec3,
    pub facing: Vec3,
    pub uv: [f32; 2],
    pub paint: Paint,
}

/// Adds a point to a mesh.
pub fn put_point(out: &mut Vec<u8>, at: Vec3, facing: Vec3, uv: [f32; 2], paint: &Paint) {
    let small = |v: f32| (v.clamp(-1.0, 1.0) * 32767.0).round() as i16;
    at.to_array().iter().for_each(|part| out.extend(part.to_le_bytes()));
    [facing.x, facing.y, facing.z, 0.0, uv[0] / UV_REACH, uv[1] / UV_REACH]
        .iter()
        .for_each(|part| out.extend(small(*part).to_le_bytes()));
    [paint.color, paint.stuff, paint.bones, paint.weights].iter().for_each(|part| out.extend(part));
}

/// A mesh in the form that a graphics card takes. Making it can happen on another thread.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Packed {
    pub points: Vec<u8>,
    pub order: Vec<u32>,
    /// From the middle to the furthest point.
    pub reach: f32,
    /// Which parts of the order are which level of detail, the finest first. Empty if all of it is one. See
    /// [`Packed::with_levels`].
    pub levels: Vec<Level>,
    /// What another thread found out when that was not a mesh. Then there are no points.
    pub facts: Vec<u8>,
}

impl Packed {
    /// Whether one can see through some of it, which takes longer to draw.
    pub fn has_holes(&self) -> bool {
        self.points
            .as_chunks::<POINT_BYTES>()
            .0
            .iter()
            .any(|point| point[27] == extra::HOLES && point[31] >= FIRST_SKIN)
    }
}
