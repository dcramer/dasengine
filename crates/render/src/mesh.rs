//! Shapes: one for every rounded box, and any number of models.

use crate::{Gpu, kit};
use das_asset::{Level, Packed};
use das_math::Vec3;

/// Steps from the middle of a face to its edge.
const STEPS: usize = 5;

/// Six numbers a point: which way it faces, and which corner of the box it belongs to.
/// A point ends up at `corner * (half size - rounding) + facing * rounding`.
pub fn rounded_box() -> (Vec<f32>, Vec<u32>) {
    let (mut points, mut order): (Vec<f32>, Vec<u32>) = (Vec::new(), Vec::new());
    // Zero comes twice, once for each half. Between them lies the flat part of the face.
    let line: Vec<(f32, f32)> = (0..=STEPS)
        .rev()
        .map(|i| (-(i as f32) / STEPS as f32, -1.0))
        .chain((0..=STEPS).map(|i| (i as f32 / STEPS as f32, 1.0)))
        .collect();
    let faces = [Vec3::X, -Vec3::X, Vec3::Y, -Vec3::Y, Vec3::Z, -Vec3::Z];
    for out in faces {
        let side = if out.y.abs() > 0.5 { Vec3::Z } else { Vec3::Y };
        let across = side.cross(out);
        let first = (points.len() / 6) as u32;
        for (v, v_side) in &line {
            for (u, u_side) in &line {
                // Even angles, not even distances, make rounder corners.
                let bend = |x: f32| das_math::tan(x * std::f32::consts::FRAC_PI_4);
                let facing = (out + across * bend(*u) + side * bend(*v)).direction_or(out);
                let corner = out + across * *u_side + side * *v_side;
                points.extend(facing.to_array().into_iter().chain(corner.to_array()));
            }
        }
        let wide = line.len() as u32;
        for v in 0..wide - 1 {
            for u in 0..wide - 1 {
                let at = first + v * wide + u;
                order.extend([at, at + 1, at + wide + 1, at, at + wide + 1, at + wide]);
            }
        }
    }
    (points, order)
}

/// A box with sharp edges has 12 triangles and not 1,452. Most of a building is made of these.
pub fn sharp_box() -> (Vec<f32>, Vec<u32>) {
    let (mut points, mut order): (Vec<f32>, Vec<u32>) = (Vec::new(), Vec::new());
    for out in [Vec3::X, -Vec3::X, Vec3::Y, -Vec3::Y, Vec3::Z, -Vec3::Z] {
        let side = if out.y.abs() > 0.5 { Vec3::Z } else { Vec3::Y };
        let across = side.cross(out);
        let first = (points.len() / 6) as u32;
        for (u, v) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            let corner = out + across * u + side * v;
            points.extend(out.to_array().into_iter().chain(corner.to_array()));
        }
        order.extend([0, 1, 2, 0, 2, 3].map(|i| first + i));
    }
    (points, order)
}

/// A [`Mesh`] that the graphics card knows. See [`Renderer::add_mesh`](crate::Renderer::add_mesh).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MeshId(pub u32);

impl MeshId {
    /// One that the game makes while it runs, and numbers itself. See [`Scene::meshes`](crate::Scene::meshes).
    pub fn made(number: u32) -> Self {
        Self(number | Self::MADE)
    }

    const MADE: u32 = 1 << 31;

    pub(crate) fn made_number(self) -> Option<u32> {
        (self.0 & Self::MADE != 0).then_some(self.0 & !Self::MADE)
    }
}

pub(crate) struct Loaded {
    pub points: wgpu::Buffer,
    pub order: wgpu::Buffer,
    pub count: u32,
    /// Its levels of detail from fine to coarse. At least one.
    pub levels: Vec<Level>,
    pub form: wgpu::IndexFormat,
    /// Nothing is further from its middle than this.
    pub reach: f32,
    /// Its skin has holes, so it needs a slower way of drawing.
    pub holes: bool,
    /// Rays hit this one instead.
    pub mirrored: Option<MeshId>,
    /// What rays hit.
    pub shape: crate::rays::Shape,
    /// Never the same for two meshes.
    pub version: u32,
    pub worn: Vec<crate::skins::Worn>,
}

/// The material of ground: up to four surfaces in one mesh. The bones of a point say which, and its weights how much of
/// each.
pub const GROUND: u8 = 255;

/// Metres until every size of the surfaces of ground repeats. The tint of a piece says where its middle is, within this.
pub const GROUND_REPEATS: f64 = 512.0;

impl Loaded {
    /// The coarsest level that is off by no more than so many metres.
    pub fn level(&self, may_be_off: f32) -> u8 {
        if cfg!(fault = "everything_is_drawn_in_full") {
            return 0;
        }
        let may_be_off =
            if cfg!(fault = "coarse_levels_come_too_close") { may_be_off * 40.0 } else { may_be_off };
        self.levels.iter().rposition(|level| level.off <= may_be_off).unwrap_or(0) as u8
    }
}

pub(crate) fn load_model(gpu: &Gpu, mesh: &Packed, version: u32) -> Loaded {
    load_shaped(gpu, mesh, crate::rays::Shape::of(mesh), version)
}

pub(crate) fn load_shaped(gpu: &Gpu, mesh: &Packed, shape: crate::rays::Shape, version: u32) -> Loaded {
    let whole = Level { first: 0, count: mesh.order.len() as u32, off: 0.0 };
    let levels = if mesh.levels.is_empty() { vec![whole] } else { mesh.levels.clone() };
    let count = levels[0].count;
    Loaded {
        version,
        shape,
        count,
        levels,
        holes: mesh.has_holes(),
        ..load(gpu, &mesh.points, &mesh.order, mesh.reach)
    }
}

pub(crate) fn load(gpu: &Gpu, points: &[u8], order: &[u32], reach: f32) -> Loaded {
    let make = |label, data: &[u8], usage| {
        let buffer = kit::buffer(&gpu.device, label, data.len() as u64, usage);
        if !data.is_empty() {
            gpu.queue.write_buffer(&buffer, 0, data);
        }
        buffer
    };
    // Half the memory, if the numbers are small enough. Buffers are written four bytes at a time.
    let short = order.iter().all(|i| *i < 0xFFFF);
    let order_buffer = if short {
        let pairs = order.chunks(2).map(|pair| pair[0] | pair.get(1).copied().unwrap_or(0) << 16);
        make("order", kit::bytes(&pairs.collect::<Vec<u32>>()), wgpu::BufferUsages::INDEX)
    } else {
        make("order", kit::bytes(order), wgpu::BufferUsages::INDEX)
    };
    Loaded {
        points: make("points", points, wgpu::BufferUsages::VERTEX),
        order: order_buffer,
        count: order.len() as u32,
        levels: vec![Level { first: 0, count: order.len() as u32, off: 0.0 }],
        form: if short { wgpu::IndexFormat::Uint16 } else { wgpu::IndexFormat::Uint32 },
        reach,
        holes: false,
        mirrored: None,
        shape: Default::default(),
        version: 0,
        worn: crate::skins::worn(points, order),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_triangle_faces_out() {
        for (points, order) in [rounded_box(), sharp_box()] {
            let at = |i: u32| {
                let p = &points[i as usize * 6..][..6];
                Vec3::new(p[3], p[4], p[5]) * 0.4 + Vec3::new(p[0], p[1], p[2]) * 0.1
            };
            for t in order.chunks(3) {
                let (a, b, c) = (at(t[0]), at(t[1]), at(t[2]));
                let out = (b - a).cross(c - a);
                assert!(out.length() > 0.0, "a triangle has no area");
                assert!(out.dot(a + b + c) > 0.0, "a triangle faces in");
            }
        }
    }
}
