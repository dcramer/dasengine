//! Triangles with leaves on them.

use das_math::{Vec3, cos, sin};
use das_render::{Packed, material};

/// A point of a plant.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Leafy {
    pub at: Vec3,
    pub facing: Vec3,
    pub color: Vec3,
    pub roughness: f32,
    /// One of [`material`].
    pub material: u32,
    /// How many metres it can bend in a storm, up to 1, and when it does, from 0 to 1.
    pub bends: f32,
    pub when: f32,
    /// How high it stands over the ground, for grass that sinks into it at the end of the view. 0 for everything else.
    pub over: f32,
    /// How many metres away that is.
    pub ends: f32,
    /// Where on its twig it is, from 0 to 1, across and along.
    pub on: (f32, f32),
    /// How many leaves the twig has. See [`NEEDLES`]. 0 if it is no twig.
    pub leaves: u8,
}

/// Added to the number of leaves on a twig, this makes them needles.
pub const NEEDLES: u8 = 64;
/// The same for a whole pine and a whole round crown on four corners.
pub(crate) const PINE: u8 = 128;
pub(crate) const CROWN: u8 = 192;

/// Points and triangles of a plant.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Shape {
    pub points: Vec<Leafy>,
    pub order: Vec<u32>,
}

impl Shape {
    /// As the graphics card wants it.
    pub fn pack(&self) -> Packed {
        let small = |value: f32| (value.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
        let mut points = Vec::with_capacity(self.points.len() * 40);
        let mut reach = 0.0_f32;
        for p in &self.points {
            for part in p.at.to_array().into_iter().chain(p.facing.to_array()) {
                points.extend(part.to_le_bytes());
            }
            points.extend([small(p.color.x), small(p.color.y), small(p.color.z), 255]);
            points.extend([small(p.roughness), 0, 0, p.material as u8]);
            points.extend([p.ends.clamp(0.0, 255.0) as u8, small(p.on.0), small(p.on.1), p.leaves]);
            let grass = if p.ends > 0.0 { 255 } else { 0 };
            points.extend([small(p.bends), small(p.when), small(p.over / 2.0), grass]);
            reach = reach.max(p.at.length());
        }
        Packed { points, order: self.order.clone(), reach, ..Packed::default() }
    }

    /// A round tube along points with a radius each. Its texture runs along `inside`, as for every model.
    pub(crate) fn tube(
        &mut self,
        line: &[(Vec3, f32)],
        sides: u32,
        skin: &Leafy,
        bends: impl Fn(f32) -> f32,
    ) {
        if line.len() < 2 {
            return;
        }
        let first = self.points.len() as u32;
        let mut side = Vec3::ZERO;
        for (i, (at, radius)) in line.iter().enumerate() {
            let along =
                (line[(i + 1).min(line.len() - 1)].0 - line[i.saturating_sub(1)].0).direction_or(Vec3::Y);
            // The same side all along, or the tube would be twisted.
            let try_side = side - along * side.dot(along);
            side = if try_side.length() > 0.1 {
                try_side.direction_or(Vec3::X)
            } else {
                along.cross(if along.x.abs() > 0.8 { Vec3::Z } else { Vec3::X }).direction_or(Vec3::Z)
            };
            let other = along.cross(side);
            for i in 0..sides {
                let angle = i as f32 / sides as f32 * std::f32::consts::TAU;
                let facing = side * cos(angle) + other * sin(angle);
                let part = i as f32 / line.len() as f32;
                self.points.push(Leafy { at: *at + facing * *radius, facing, bends: bends(part), ..*skin });
            }
        }
        for ring in 0..line.len() as u32 - 1 {
            for i in 0..sides {
                let (a, b) = (first + ring * sides + i, first + ring * sides + (i + 1) % sides);
                self.order.extend([a, b, b + sides, a, b + sides, a + sides]);
            }
        }
    }

    /// A twig with leaves on both sides, seen from above and below. `soft` is the way out of the crown: a crown looks
    /// round only if its leaves shine as if they were its skin.
    pub(crate) fn twig(
        &mut self,
        at: Vec3,
        along: Vec3,
        facing: Vec3,
        (long, wide): (f32, f32),
        skin: &Leafy,
        soft: Vec3,
    ) {
        let across = along.cross(facing).direction_or(Vec3::X) * (wide * 0.5);
        let facing = across.cross(along).direction_or(facing);
        // Its end hangs down a little.
        let tip = at + along * long - facing * (long * 0.10);
        let corners = [at - across, at + across, tip + across, tip - across];
        let on = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
        for (way, order) in [(1.0, [0, 1, 2, 0, 2, 3]), (-1.0, [0, 2, 1, 0, 3, 2])] {
            let first = self.points.len() as u32;
            let shines = (facing * way * 0.45 + soft).direction_or(soft);
            for (at, on) in corners.into_iter().zip(on) {
                // Darker where it hangs on its branch.
                let color = skin.color * if on.1 < 0.5 { 0.75 } else { 1.05 };
                self.points.push(Leafy { at, facing: shines, color, on, ..*skin });
            }
            self.order.extend(order.map(|i| first + i));
        }
    }

    /// A whole crown on cards that stand in each other. `half` is how far it reaches from its middle.
    pub(crate) fn crown(&mut self, middle: Vec3, half: Vec3, turn: f32, leaves: u8, skin: &Leafy) {
        let cards = if leaves >= CROWN { 4 } else { 3 };
        for i in 0..cards {
            let angle = turn + i as f32 * std::f32::consts::FRAC_PI_3;
            let side = Vec3::new(cos(angle) * half.x, 0.0, sin(angle) * half.z);
            // The last one lies flat, for whoever looks from above.
            let (side, top) =
                if i == 3 { (Vec3::X * half.x, Vec3::Z * half.z) } else { (side, Vec3::Y * half.y) };
            let facing = side.cross(top).direction_or(Vec3::Y);
            for (way, order) in [(1.0, [0, 1, 2, 0, 2, 3]), (-1.0, [0, 2, 1, 0, 3, 2])] {
                let first = self.points.len() as u32;
                for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
                    let off = side * x + top * y;
                    // As round as the crown that it stands for.
                    let out = Vec3::new(off.x / half.x, off.y / half.y * 0.7 + 0.35, off.z / half.z);
                    let shines = (out + facing * way * 0.5).direction_or(Vec3::Y);
                    let color = skin.color * (0.82 + 0.18 * y);
                    let on = (x * 0.5 + 0.5, y * 0.5 + 0.5);
                    self.points.push(Leafy { at: middle + off, facing: shines, color, on, leaves, ..*skin });
                }
                self.order.extend(order.map(|i| first + i));
            }
        }
    }
}

/// What a leaf and a piece of bark have in common.
pub(crate) fn skin(color: Vec3, roughness: f32, material: u32) -> Leafy {
    Leafy {
        at: Vec3::ZERO,
        facing: Vec3::Y,
        color,
        roughness,
        material,
        bends: 0.0,
        when: 0.0,
        over: 0.0,
        ends: 0.0,
        on: (0.0, 0.0),
        leaves: 0,
    }
}

pub(crate) fn leaf_skin(color: Vec3) -> Leafy {
    skin(color, 0.62, material::LEAF)
}
