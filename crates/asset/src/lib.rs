//! Models and pictures from other programs, in the form that a graphics card takes them.
//!
//! `cargo das import` makes one file from any number of models. It has every model in several levels of detail and its
//! pictures in all sizes, from coarse to fine, so that a game can show something before all of it has arrived.

pub mod blocks;
mod clump;
mod file;
mod levels;
mod mesh;
mod overlap;
mod simplify;
mod skin;
mod take;

pub use clump::{Clumped, clump, clump_to};
pub use file::{
    Arriving, Contents, FIRST_SKIN, Later, MOST_BONES, Of, Outline, Part, Piece, Sealed, apart, write,
};
pub use levels::Level;
pub use mesh::{Corner, POINT_BYTES, Packed, Paint, UV_REACH, extra, put_point};
pub use overlap::Overlap;
pub use simplify::{Simplifier, tidy};
pub use skin::{Picture, Pictures, SIZES, SKIN, Size, holes_and_glow, skin};
pub use take::{Bone, PER_SECOND, Take, small_turn};
