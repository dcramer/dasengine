//! Levels of detail inside of one mesh. All of them use the same points, so a level is only another list of triangles,
//! and each knows how far off it is. Whoever draws it takes the coarsest that is off by less than a pixel.

use crate::{
    Corner, FIRST_SKIN, Packed, Paint, Simplifier,
    mesh::{POINT_BYTES, UV_REACH},
    tidy,
};
use das_math::Vec3;

/// One level: which part of the order it is, and how many metres its surface is off at most.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Level {
    pub first: u32,
    pub count: u32,
    pub off: f32,
}

/// Below this, fewer triangles save nothing.
const FEWEST: usize = 40;
/// How much of its size a shape may be off at the coarsest level.
const COARSEST: f32 = 0.08;

pub(crate) fn corner(point: &[u8; POINT_BYTES]) -> Corner {
    let part = |i: usize| f32::from_le_bytes([point[i], point[i + 1], point[i + 2], point[i + 3]]);
    let four = |i: usize| [point[i], point[i + 1], point[i + 2], point[i + 3]];
    let mut paint = Paint { color: four(24), stuff: four(28), bones: four(32), weights: four(36) };
    if paint.stuff[3] < FIRST_SKIN && !cfg!(fault = "levels_smear_edges") {
        // Without a skin, that place says how sharp the edge is there, and it must stay there as colours do.
        let edge = i16::from_le_bytes([point[20], point[21]]);
        paint.color[3] = 128_u8.saturating_add_signed((f32::from(edge) * UV_REACH / 32767.0 * 127.0) as i8);
    }
    // Which way it faces and its place in the texture stay as they are, so nobody asks for them here.
    Corner { at: Vec3::new(part(0), part(4), part(8)), paint, ..Corner::default() }
}

impl Packed {
    /// Adds coarser levels, each with less than half of the triangles of the last. A mesh that has some already, or
    /// that is too simple for it, stays as it is.
    #[must_use]
    pub fn with_levels(mut self) -> Self {
        if !self.levels.is_empty() || self.order.len() < FEWEST * 6 {
            return self;
        }
        let corners: Vec<Corner> = self.points.as_chunks::<POINT_BYTES>().0.iter().map(corner).collect();
        let mut simplifier = Simplifier::new(&corners, &self.order);
        let mut levels = vec![Level { first: 0, count: self.order.len() as u32, off: 0.0 }];
        loop {
            let last = levels[levels.len() - 1].count as usize / 3;
            let left = simplifier.reduce((last * 2 / 5).max(FEWEST), self.reach * COARSEST);
            // A level that is hardly smaller is not worth it.
            if left.is_empty() || left.len() / 3 * 5 > last * 4 {
                break;
            }
            let (order, kept) = tidy(&left, corners.len());
            let first = self.order.len() as u32;
            self.order.extend(order.iter().map(|i| kept[*i as usize]));
            levels.push(Level { first, count: order.len() as u32, off: simplifier.error });
            if left.len() / 3 <= FEWEST {
                break;
            }
        }
        if levels.len() > 1 {
            self.levels = levels;
        }
        self
    }
}
