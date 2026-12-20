//! The rough grid of the world around the eye that bounced light travels through.

use crate::{
    copies::{Copies, rough_blocks, rough_lists, stamp},
    renderer::Thing,
};
use das_math::{DVec3, Quat, Vec3, mixed, powf};

/// Cells along each axis, and metres in each.
pub const GRID: [i32; 3] = [96, 32, 96];
pub const CELL: f32 = 0.5;
/// Cells that the grid moves by when the eye does. A whole number of the points that gather light.
const STEP: i32 = 8;
/// Pictures between two looks at what changed.
const PATIENCE: u32 = 4;

pub struct Volume {
    /// The lowest cell, counted from the middle of the eye's place.
    pub start: [i32; 3],
    known: u64,
    filled_at: u32,
    pub cells: Vec<u8>,
}

/// Something that light bounces off, from the eye.
pub struct Block {
    pub at: Vec3,
    pub turn: Quat,
    pub size: Vec3,
    pub color: Vec3,
    pub glow: f32,
    /// What part of the light through it is stopped.
    pub stops: f32,
    pub leaves: bool,
}

/// What a picture has to do for it.
pub struct Refill {
    pub start_before: [i32; 3],
    /// Everything is new, so nothing is worth keeping.
    pub anew: bool,
}

impl Volume {
    pub fn new() -> Self {
        let count = GRID.iter().product::<i32>() as usize * 4;
        Self { start: [i32::MIN / 2; 3], known: 0, filled_at: 0, cells: vec![0; count] }
    }

    /// The low corner, from the eye.
    pub fn corner(&self, eye: DVec3) -> Vec3 {
        let at = |i: usize| f64::from(self.start[i]) * f64::from(CELL);
        (DVec3::new(at(0), at(1), at(2)) - eye).narrow()
    }

    /// Follows the eye, and fills the grid again if anything still has changed.
    pub fn follow<'a>(
        &mut self,
        eye: DVec3,
        things: impl Iterator<Item = &'a Thing> + Clone,
        copies: &[Copies],
        glass: Option<&[&Thing]>,
        picture: u32,
    ) -> Option<Refill> {
        let middle = eye.to_array().map(|at| (at / f64::from(CELL * STEP as f32)).round() as i32 * STEP);
        let wanted: [i32; 3] = std::array::from_fn(|i| middle[i] - GRID[i] / 2);
        // Stay until the eye is well past the middle of the next step, so that it does not go back and forth.
        let far = |i: usize| {
            let own = f64::from(self.start[i] + GRID[i] / 2) * f64::from(CELL);
            (eye.to_array()[i] - own).abs() > f64::from(CELL * STEP as f32) * 0.75
        };
        let moves = (0..3).any(far);
        if !moves && picture < self.filled_at + PATIENCE {
            return None;
        }
        let start_before = self.start;
        if moves {
            self.start = wanted;
        }
        let corner = self.corner(eye);
        let middle = corner + Vec3::new(GRID[0] as f32, GRID[1] as f32, GRID[2] as f32) * (CELL / 2.0);
        let half = Vec3::new(GRID[0] as f32, GRID[1] as f32, GRID[2] as f32) * (CELL / 2.0);
        let counts = |thing: &&Thing| {
            let apart = (thing.at - middle).abs() - half;
            let near = apart.x < thing.reach && apart.y < thing.reach && apart.z < thing.reach;
            near && thing.still && thing.is_box && blocks(thing.size, thing.glow)
        };
        let panes = || glass.unwrap_or(&[]).iter().filter(|pane| counts(pane));
        let known = things.clone().filter(counts).fold(1_u64, |sum, thing| sum.wrapping_add(thing.stamp));
        let known = panes().fold(known, |sum, pane| sum.wrapping_add(pane.stamp.rotate_left(7)));
        #[cfg(fault = "woods_send_no_light")]
        let copies = &copies[..0];
        let known =
            rough_lists(copies, middle, half).fold(known, |sum, list| sum.wrapping_add(stamp(list, eye, 0)));
        self.filled_at = picture;
        if known == self.known && !moves {
            return None;
        }
        self.known = known;
        self.cells.fill(0);
        for thing in things.filter(counts) {
            let Thing { at, turn, size, color, glow, .. } = *thing;
            self.fill(&Block { at, turn, size, color, glow, stops: 1.0, leaves: false }, corner);
        }
        for block in rough_lists(copies, middle, half).flat_map(rough_blocks) {
            let (apart, reach) = ((block.at - middle).abs() - half, block.size.length() * 0.5);
            if apart.x < reach && apart.y < reach && apart.z < reach && blocks(block.size, 0.0) {
                self.fill(&block, corner);
            }
        }
        if glass.is_some() {
            let solid: Vec<bool> = self.cells.iter().skip(3).step_by(4).map(|cell| *cell > 0).collect();
            for pane in panes() {
                let Thing { at, turn, size, color, .. } = **pane;
                self.fill(&Block { at, turn, size, color, glow: 0.0, stops: 1.0, leaves: false }, corner);
            }
            self.find_indoors(&solid);
        }
        let shift = (0..3).any(|i| (self.start[i] - start_before[i]).abs() >= GRID[i]);
        Some(Refill { start_before, anew: shift })
    }

    /// Marks the cells that have something solid on both sides, along at least two axes. Glass counts here, but light goes
    /// through it, so after this it is air again.
    fn find_indoors(&mut self, solid: &[bool]) {
        // Two for each axis: one for each side. The end of the grid may be anything.
        let mut closed = vec![0_u8; solid.len()];
        let steps = [1, GRID[0], GRID[0] * GRID[1]];
        for axis in 0..3 {
            let (a, b) = ((axis + 1) % 3, (axis + 2) % 3);
            for line in 0..GRID[a] * GRID[b] {
                let first = line % GRID[a] * steps[a] + line / GRID[a] * steps[b];
                let place = |i: i32| {
                    let slot = (self.start[axis] + i).rem_euclid(GRID[axis]);
                    (first + slot * steps[axis]) as usize
                };
                let mut mark = |cells: &mut dyn Iterator<Item = i32>| {
                    let mut found = false;
                    for cell in cells.map(place) {
                        found |= self.cells[cell * 4 + 3] > 0;
                        closed[cell] += u8::from(found) << (axis * 2);
                    }
                };
                mark(&mut (0..GRID[axis]));
                mark(&mut (0..GRID[axis]).rev());
            }
        }
        for (cell, (closed, solid)) in
            self.cells.as_chunks_mut::<4>().0.iter_mut().zip(closed.iter().zip(solid))
        {
            if !solid {
                let sides = (0..3).filter(|axis| closed >> (axis * 2) & 3 == 2).count();
                *cell = [if sides >= 2 { 255 } else { 0 }, 0, 0, 0];
            }
        }
    }

    fn fill(&mut self, thing: &Block, corner: Vec3) {
        let back = thing.turn.inverse();
        let half = thing.size * 0.5 + Vec3::new(CELL, CELL, CELL) * 0.5;
        let axes = [Vec3::X, Vec3::Y, Vec3::Z].map(|axis| thing.turn.turn(axis).abs());
        let reach = axes[0] * half.x + axes[1] * half.y + axes[2] * half.z;
        let (low, high) = ((thing.at - reach - corner).to_array(), (thing.at + reach - corner).to_array());
        let low: [i32; 3] = std::array::from_fn(|i| ((low[i] / CELL).floor() as i32).clamp(0, GRID[i]));
        let high: [i32; 3] = std::array::from_fn(|i| ((high[i] / CELL).ceil() as i32).clamp(0, GRID[i]));
        let part = |value: f32| (value.clamp(0.0, 1.0) * 255.0) as u8;
        // 0 is air, 1 is solid, 2 is leaves, and more than that glows.
        let glow = match thing.glow {
            _ if thing.leaves => 2.0,
            glow if glow > 0.0 => 2.0 + (glow / 12.0).clamp(0.005, 1.0) * 253.0,
            _ => 1.0,
        };
        let own = [part(thing.color.x), part(thing.color.y), part(thing.color.z), glow as u8];
        // Every cell on the way through takes its share.
        let deep = (thing.size.x + thing.size.y + thing.size.z) / 3.0;
        let full = 1.0 - powf(1.0 - thing.stops.clamp(0.0, 1.0), CELL / deep.max(CELL));
        for y in low[1]..high[1] {
            for z in low[2]..high[2] {
                for x in low[0]..high[0] {
                    let at = corner + Vec3::new(x as f32 + 0.5, y as f32 + 0.5, z as f32 + 0.5) * CELL;
                    let inside = back.turn(at - thing.at).abs();
                    if inside.x < half.x
                        && inside.y < half.y
                        && inside.z < half.z
                        && self.is_there([x, y, z], full)
                    {
                        let slot = |i: usize, at: i32| (self.start[i] + at).rem_euclid(GRID[i]);
                        let index = (slot(2, z) * GRID[1] + slot(1, y)) * GRID[0] + slot(0, x);
                        self.cells[index as usize * 4..][..4].copy_from_slice(&own);
                    }
                }
            }
        }
    }

    /// Whether a cell of something with gaps is one of the solid ones. It stays the same when the grid moves.
    fn is_there(&self, cell: [i32; 3], full: f32) -> bool {
        let [x, y, z]: [u64; 3] = std::array::from_fn(|i| u64::from((self.start[i] + cell[i]) as u32));
        full >= 1.0 || (mixed(mixed(x, y), z) >> 40) as f32 / (1_u64 << 24) as f32 <= full
    }
}

/// Thin bars let light by, and lamps would light themselves.
fn blocks(size: Vec3, glow: f32) -> bool {
    let mut size = size.to_array();
    size.sort_by(f32::total_cmp);
    size[1] >= 0.3 && !(glow > 0.0 && size[2] < 1.5)
}
