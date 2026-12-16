use crate::{Model, solid};
use das_asset::{POINT_BYTES, Packed, Paint, put_point};
use das_math::Vec3;
use solid::Solid;
use std::collections::HashMap;

/// One point of a [`Mesh`].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MeshPoint {
    pub at: Vec3,
    pub facing: Vec3,
    /// Red, green and blue as the eye sees them, from 0 to 1.
    pub color: Vec3,
    pub roughness: f32,
    pub metal: f32,
    /// Light it gives off itself, up to 8.
    pub glow: f32,
    /// See [`material`](crate::material).
    pub material: u32,
    /// 1 on a sharp edge, 0 where it is flat and -1 in a sharp hollow. Edges wear off, and hollows gather dirt.
    pub edge: f32,
    /// Up to four bones that move it, and how much each does. No weight at all means the first bone.
    pub bones: [u8; 4],
    pub weights: [f32; 4],
}

/// Any shape made of triangles.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mesh {
    pub points: Vec<MeshPoint>,
    /// Three points for each triangle, anticlockwise from outside.
    pub order: Vec<u32>,
}

impl From<&Mesh> for Packed {
    fn from(mesh: &Mesh) -> Self {
        let small = |value: f32| (value.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
        let mut points = Vec::with_capacity(mesh.points.len() * POINT_BYTES);
        for p in &mesh.points {
            let sum: f32 = p.weights.iter().sum();
            let paint = Paint {
                color: [small(p.color.x), small(p.color.y), small(p.color.z), 255],
                stuff: [small(p.roughness), small(p.metal), small(p.glow / 8.0), p.material as u8],
                bones: p.bones,
                weights: if sum > 0.0 { p.weights.map(|w| small(w / sum)) } else { [255, 0, 0, 0] },
            };
            put_point(&mut points, p.at, p.facing, [p.edge, 0.0], &paint);
        }
        let reach = mesh.points.iter().map(|p| p.at.length()).fold(0.0, f32::max);
        Self { points, order: mesh.order.clone(), reach, levels: Vec::new() }
    }
}

/// Steps of the grid along each side of a block. Whole blocks are skipped when no surface can be in them.
const BLOCK: i32 = 8;
/// No model may need more steps than this along one side.
const MOST_STEPS: f32 = 900.0;

/// Finds the surface with a net: one point in each small cube that it passes through, and a square around each
/// edge that it crosses.
pub fn make(model: &Model, coarse: f32) -> Mesh {
    let solids: Vec<Solid> = model.parts.iter().map(|part| Solid::new(*part)).collect();
    let mut bounds = solids.iter().filter(|solid| !solid.part.cut).map(Solid::bounds);
    let Some(first) = bounds.next() else { return Mesh::default() };
    let (low, high) = bounds.fold(first, |(low, high), (a, b)| (low.min(a), high.max(b)));
    let size = high - low;
    let step = (model.fine * coarse.max(0.1)).max(size.x.max(size.y).max(size.z) / MOST_STEPS);
    let most_blend = solids.iter().map(|solid| solid.part.blend).fold(0.0, f32::max);
    let room = Vec3::new(1.0, 1.0, 1.0) * (step * 2.0 + most_blend * 0.25);
    let low = low - room;
    let size = high + room - low;
    let blocks = size.to_array().map(|side| (side / (step * BLOCK as f32)).ceil() as i32);
    let at = |cell: [i32; 3]| low + Vec3::new(cell[0] as f32, cell[1] as f32, cell[2] as f32) * step;

    let mut mesh = Mesh::default();
    // Which point lies in which small cube.
    let mut found: HashMap<[i32; 3], u32> = HashMap::new();
    let mut crossed: Vec<([i32; 3], usize, bool)> = Vec::new();
    // From the middle of a block to its corner, with one step around it.
    let half = step * (BLOCK as f32 + 2.0) * 0.5;
    let reach = half * 1.733;
    let boxes: Vec<_> = solids.iter().map(Solid::bounds).collect();
    let mut close: Vec<&Solid> = Vec::with_capacity(solids.len());
    let edge = (BLOCK + 1) as usize;
    let mut field = vec![0.0; edge * edge * edge];
    for z in 0..blocks[2] {
        for y in 0..blocks[1] {
            for x in 0..blocks[0] {
                let start = [x * BLOCK, y * BLOCK, z * BLOCK];
                let middle = at(start) + Vec3::new(1.0, 1.0, 1.0) * (step * BLOCK as f32 * 0.5);
                // Only what is near can matter, and its order stays.
                close.clear();
                close.extend(solids.iter().zip(&boxes).filter_map(|(solid, (low, high))| {
                    let far = (*low - middle).max(middle - *high).max(Vec3::ZERO);
                    let room = reach + solid.part.blend + most_blend;
                    (far.length_squared() <= room * room).then_some(solid)
                }));
                // A block deep inside or well outside has no surface. Flat balls measure too short, never too
                // long, and blends only bring the surface nearer.
                if close.is_empty() || solid::distance(&close, middle).abs() > reach * 1.05 + most_blend {
                    continue;
                }
                for (i, value) in field.iter_mut().enumerate() {
                    let i = i as i32;
                    let side = BLOCK + 1;
                    let cell =
                        [start[0] + i % side, start[1] + i / side % side, start[2] + i / (side * side)];
                    *value = solid::distance(&close, at(cell));
                }
                let inside = |cell: [i32; 3]| field[((cell[2] * 9 + cell[1]) * 9 + cell[0]) as usize];
                for i in 0..BLOCK * BLOCK * BLOCK {
                    let cell = [i % BLOCK, i / BLOCK % BLOCK, i / (BLOCK * BLOCK)];
                    let corner = |n: i32| [cell[0] + (n & 1), cell[1] + (n >> 1 & 1), cell[2] + (n >> 2)];
                    let values: [f32; 8] = std::array::from_fn(|n| inside(corner(n as i32)));
                    let below = values.iter().filter(|value| **value < 0.0).count();
                    if below == 0 || below == 8 {
                        continue;
                    }
                    let own = std::array::from_fn(|n| start[n] + cell[n]);
                    let mut sum = Vec3::ZERO;
                    let mut count = 0.0;
                    for a in 0..8 {
                        for axis in 0..3 {
                            let b = a | 1 << axis;
                            if b == a || (values[a] < 0.0) == (values[b] < 0.0) {
                                continue;
                            }
                            let part = values[a] / (values[a] - values[b]);
                            let ends = [a, b]
                                .map(|n| Vec3::new((n & 1) as f32, (n >> 1 & 1) as f32, (n >> 2) as f32));
                            sum += ends[0].blend(ends[1], part);
                            count += 1.0;
                            if a == 0 {
                                crossed.push((own, axis, values[0] < 0.0));
                            }
                        }
                    }
                    let guess = at(own) + sum * (step / count);
                    // Which way the distance grows, from the corners. Good enough to find the surface with.
                    let side = |axis: usize| {
                        let sum = (0..8).map(|n| if n >> axis & 1 == 1 { values[n] } else { -values[n] });
                        sum.sum::<f32>() * 0.25 / step
                    };
                    let steep = Vec3::new(side(0), side(1), side(2));
                    let point = finished(model, &close, guess, steep, step);
                    found.insert(own, mesh.points.len() as u32);
                    mesh.points.push(point);
                }
            }
        }
    }
    for (cell, axis, inside) in crossed {
        let (u, v) = ((axis + 1) % 3, (axis + 2) % 3);
        let beside = |along_u: i32, along_v: i32| {
            let mut other = cell;
            other[u] -= along_u;
            other[v] -= along_v;
            found.get(&other).copied()
        };
        let around = [beside(1, 1), beside(0, 1), beside(0, 0), beside(1, 0)];
        let [Some(a), Some(b), Some(c), Some(d)] = around else { continue };
        let inside = inside || cfg!(fault = "faces_turned_in");
        let [a, b, c, d] = if inside { [a, b, c, d] } else { [d, c, b, a] };
        // Along the shorter way across, which follows the shape better.
        let far = |i: u32, j: u32| mesh.points[i as usize].at.distance(mesh.points[j as usize].at);
        if far(a, c) <= far(b, d) {
            mesh.order.extend([a, b, c, a, c, d]);
        } else {
            mesh.order.extend([a, b, d, b, c, d]);
        }
    }
    mesh
}

/// Puts a point onto the surface, and gives it the colour and the bones of what is there.
fn finished(model: &Model, close: &[&Solid], guess: Vec3, steep: Vec3, step: f32) -> MeshPoint {
    let mut at = guess;
    for _ in 0..2 {
        let off = solid::distance(close, at) / steep.length_squared().max(0.25);
        at -= (steep * off).shortened_to(step * 0.5);
    }
    // It may not leave its cube by much, or squares fold over.
    let at = guess + (at - guess).shortened_to(step * 0.75);
    // Four corners of a small pyramid tell the slope with four questions and not six.
    let small = step * 0.25;
    let mut facing = Vec3::ZERO;
    for [x, y, z] in [[1.0, -1.0, -1.0], [-1.0, -1.0, 1.0], [-1.0, 1.0, -1.0], [1.0, 1.0, 1.0]] {
        let way = Vec3::new(x, y, z);
        facing += way * solid::distance(close, at + way * small);
    }
    let facing = facing.direction_or(steep.direction_or(Vec3::Y));

    // Beside an edge there is only air, and beside a hollow more of the shape.
    let wide = step * 2.5;
    let across = facing.cross(if facing.x.abs() < 0.6 { Vec3::X } else { Vec3::Y }).direction_or(Vec3::Z);
    let here = solid::distance(close, at);
    let ways = [across, -across, facing.cross(across), across.cross(facing)];
    let beside: f32 = ways.into_iter().map(|way| solid::distance(close, at + way * wide) - here).sum();
    let edge = (beside / (wide * 1.2)).clamp(-1.0, 1.0);

    // How much of the surface here belongs to each part. Shares fall evenly with distance over a little more than
    // one step, so that a border between two paints is a straight line between points and not a saw.
    let border = step * 1.2;
    // For each solid that is not a hole: how far away it is, and the paint and share of a hole's edge in it.
    let mut parts: Vec<(f32, usize, f32)> = Vec::with_capacity(close.len());
    for solid in close {
        let own = solid.distance(at);
        if solid.part.cut {
            for (off, paint, share) in &mut parts {
                // Nothing is left inside the hole of what came before. What comes later is not cut.
                #[cfg(not(fault = "holes_paint_what_is_in_them"))]
                let own = {
                    *off = off.max(-own);
                    own.abs()
                };
                let edge = 1.0 - ((own - step * 0.1) / border).clamp(0.0, 1.0);
                if edge > *share {
                    (*paint, *share) = (solid.part.paint, edge);
                }
            }
        } else {
            // What is added on top of an edge covers it.
            if own < -step * 0.1 {
                parts.iter_mut().for_each(|(_, _, share)| *share = 0.0);
            }
            parts.push((own, 0, 0.0));
        }
    }
    let nearest = parts.iter().map(|(off, ..)| *off).fold(f32::MAX, f32::min);
    // Red, green and blue, roughness, metal, glow, and all shares together.
    let mut mix = (Vec3::ZERO, [0.0_f32; 3], 0.0_f32);
    let mut add = |paint: usize, share: f32| {
        let paint = &model.paints[paint];
        mix.0 += paint.color * share;
        for (sum, own) in mix.1.iter_mut().zip([paint.roughness, paint.metal, paint.glow]) {
            *sum += own * share;
        }
        mix.2 += share;
    };
    let mut best = (f32::MAX, 0);
    let mut pulls: Vec<(usize, f32)> = Vec::with_capacity(8);
    for (solid, (off, cut_paint, cut_share)) in close.iter().filter(|solid| !solid.part.cut).zip(parts) {
        let part = &solid.part;
        let off = off - nearest;
        let share = 1.0 - (off / (part.blend * 0.5 + border)).min(1.0);
        if share > 0.0 {
            add(part.paint, share * (1.0 - cut_share));
            add(cut_paint, share * cut_share);
        }
        if off < best.0 {
            best = (off, if cut_share > 0.5 { cut_paint } else { part.paint });
        }
        // Bones pull a little further than colours reach, so that joints bend softly.
        let pull = 1.0 - (off / (part.blend + step * 2.0)).min(1.0);
        if pull > 0.0 {
            match pulls.iter_mut().find(|(bone, _)| *bone == part.bone) {
                Some((_, all)) => *all = all.max(pull * pull),
                None => pulls.push((part.bone, pull * pull)),
            }
        }
    }
    let (color, [roughness, metal, glow], whole) = mix;
    pulls.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    let mut bones = [pulls.first().map_or(0, |pull| pull.0 as u8); 4];
    let mut weights = [0.0; 4];
    let sum: f32 = pulls.iter().take(4).map(|pull| pull.1).sum();
    for (i, (bone, pull)) in pulls.iter().take(4).enumerate() {
        (bones[i], weights[i]) = (*bone as u8, pull / sum);
    }
    let whole = if whole > 0.0 { 1.0 / whole } else { 0.0 };
    MeshPoint {
        at,
        facing,
        color: color * whole,
        roughness: roughness * whole,
        metal: metal * whole,
        glow: glow * whole,
        material: model.paints[best.1].material,
        edge,
        bones,
        weights,
    }
}
