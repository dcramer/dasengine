//! Shapes for far away. [`Simplifier`](crate::Simplifier) keeps every bolt, seam and loose plate whole, so a model with
//! thousands of them soon has nothing left that may go. From far away nobody sees them. So here all points in one small
//! box become one, and whatever is smaller than a box is gone. After Rossignac and Borrel, "Multi-resolution 3D
//! approximations for rendering complex scenes", 1993.

use crate::{Corner, simplify::Wrong};
use das_math::Vec3;
use std::collections::HashMap;

/// A shape of its own: it has fewer points than what it was made from, and none in the same place in the list.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Clumped {
    pub corners: Vec<Corner>,
    pub order: Vec<u32>,
    /// How far its surface is off, in metres, measured as [`Simplifier`](crate::Simplifier) does.
    pub error: f32,
}

/// The corner that all of a group are named after. Groups are never deep, because each look makes them flatter.
fn head(groups: &mut [u32], of: u32) -> u32 {
    let mut at = of;
    while groups[at as usize] != at {
        groups[at as usize] = groups[groups[at as usize] as usize];
        at = groups[at as usize];
    }
    at
}

/// The bone that holds a corner most.
fn held_by(corner: &Corner) -> u8 {
    let paint = &corner.paint;
    let most = (0..4).max_by_key(|i| (paint.weights[*i], 3 - *i)).unwrap_or(0);
    if paint.weights[most] == 0 || cfg!(fault = "clumps_join_limbs") { 0 } else { paint.bones[most] }
}

/// All points in one box of `side` metres become one. Limbs stay apart, because a point only joins those that the same bone
/// holds, and so do pieces of the texture.
pub fn clump(corners: &[Corner], order: &[u32], side: f32) -> Clumped {
    // Tables are only asked, never walked through, so the same shape always comes out the same.
    let mut spots: HashMap<[u32; 3], u32> = HashMap::new();
    let mut spot = vec![u32::MAX; corners.len()];
    let mut places: Vec<u32> = Vec::new();
    for corner in order {
        if spot[*corner as usize] == u32::MAX {
            let at = corners[*corner as usize].at.to_array().map(|v| (v + 0.0).to_bits());
            spot[*corner as usize] = *spots.entry(at).or_insert_with(|| {
                places.push(*corner);
                places.len() as u32 - 1
            });
        }
    }
    // Which box each place is in, and all the surface that meets there.
    let mut boxes: HashMap<([i32; 3], u8), u32> = HashMap::new();
    let mut surface: Vec<Wrong> = Vec::new();
    let inside: Vec<u32> = places
        .iter()
        .map(|corner| {
            let corner = &corners[*corner as usize];
            let key = (corner.at.to_array().map(|v| (v / side).floor() as i32), held_by(corner));
            *boxes.entry(key).or_insert_with(|| {
                surface.push(Wrong::default());
                surface.len() as u32 - 1
            })
        })
        .collect();
    for t in order.as_chunks::<3>().0 {
        let [a, b, c] = t.map(|i| corners[i as usize].at);
        let across = (b - a).cross(c - a);
        let plane = Wrong::plane(across.direction_or(Vec3::Y), a, f64::from(across.length()) * 0.5);
        t.iter().for_each(|i| surface[inside[spot[*i as usize] as usize] as usize].add(&plane));
    }
    // The place that is the least off from all of that stands for the box. Going along a surface changes nothing.
    let mut stands = vec![(f64::MAX, Vec3::ZERO); surface.len()];
    for (corner, number) in places.iter().zip(&inside) {
        let at = corners[*corner as usize].at;
        let off = surface[*number as usize].at(at);
        if off < stands[*number as usize].0 {
            stands[*number as usize] = (off, at);
        }
    }
    let error = stands.iter().map(|(off, _)| off.max(0.0).sqrt() as f32).fold(0.0, f32::max);
    // Corners that belong to one piece of the texture. Sharp edges cut the list of corners, but not the piece.
    let mut pieces: Vec<u32> = (0..corners.len() as u32).collect();
    let mut join = |a: u32, b: u32| {
        let (a, b) = (head(&mut pieces, a), head(&mut pieces, b));
        pieces[a.max(b) as usize] = a.min(b);
    };
    let mut same: HashMap<(u32, [u32; 2], u8), u32> = HashMap::new();
    for t in order.as_chunks::<3>().0 {
        join(t[0], t[1]);
        join(t[1], t[2]);
        for i in t {
            let corner = &corners[*i as usize];
            let key = (spot[*i as usize], corner.uv.map(|v| (v + 0.0).to_bits()), corner.paint.stuff[3]);
            join(*i, *same.entry(key).or_insert(*i));
        }
    }
    // Layers that lie on each other now are one: a painted plate, its lining, and what is under it. The outermost is the one
    // that was seen, unless it is only a bolt on a plate.
    let mut known: HashMap<[u32; 3], u32> = HashMap::new();
    let mut layers: Vec<(f32, f32, [u32; 3])> = Vec::new();
    let mut under: Vec<([u32; 3], u32, f32)> = Vec::new();
    for t in order.as_chunks::<3>().0 {
        let numbers = t.map(|i| inside[spot[i as usize] as usize]);
        if numbers[0] == numbers[1] || numbers[1] == numbers[2] || numbers[0] == numbers[2] {
            continue;
        }
        // It starts with its lowest number, and still faces the same way.
        let least = (0..3).min_by_key(|i| numbers[*i]).unwrap_or(0);
        let layer = *known.entry([0, 1, 2].map(|i| numbers[(least + i) % 3])).or_insert_with(|| {
            layers.push((0.0, f32::MIN, *t));
            layers.len() as u32 - 1
        });
        let [a, b, c] = t.map(|i| corners[i as usize].at);
        let area = (b - a).cross(c - a).length();
        layers[layer as usize].0 = layers[layer as usize].0.max(area);
        under.push((*t, layer, area));
    }
    for (t, layer, area) in under {
        let (largest, out, seen) = &mut layers[layer as usize];
        let [a, b, c] = t.map(|i| corners[i as usize].at);
        let far = (b - a).cross(c - a).direction_or(Vec3::Y).dot(a + b + c);
        if area >= *largest * 0.25 && far > *out && !cfg!(fault = "clumps_show_the_lining") {
            (*out, *seen) = (far, t);
        }
    }
    let mut made: HashMap<(u32, u32), u32> = HashMap::new();
    let mut out = Clumped { error, ..Clumped::default() };
    let mut nearest: Vec<f32> = Vec::new();
    let mut facing: Vec<Vec3> = Vec::new();
    let mut taken = vec![false; corners.len()];
    let mut goes = vec![0_u32; corners.len()];
    for (_, _, t) in &layers {
        for i in t {
            if !std::mem::replace(&mut taken[*i as usize], true) {
                let (corner, number) = (corners[*i as usize], inside[spot[*i as usize] as usize]);
                let piece = if cfg!(fault = "clumps_smear_pictures") { 0 } else { head(&mut pieces, *i) };
                let at = stands[number as usize].1;
                let new = *made.entry((number, piece)).or_insert_with(|| {
                    out.corners.push(Corner::default());
                    nearest.push(f32::MAX);
                    facing.push(Vec3::ZERO);
                    out.corners.len() as u32 - 1
                });
                let off = (corner.at - at).length();
                if off < nearest[new as usize] {
                    nearest[new as usize] = off;
                    out.corners[new as usize] = Corner { at, ..corner };
                }
                facing[new as usize] = facing[new as usize] + corner.facing;
                goes[*i as usize] = new;
            }
            out.order.push(goes[*i as usize]);
        }
    }
    for (corner, facing) in out.corners.iter_mut().zip(facing) {
        corner.facing = facing.direction_or(corner.facing);
    }
    if cfg!(fault = "clumps_are_kept_quiet") {
        out.error = 0.0;
    }
    out
}

/// The finest that has at most `count` triangles. `None` if that would be more than `most` metres off.
pub fn clump_to(corners: &[Corner], order: &[u32], count: usize, most: f32) -> Option<Clumped> {
    let (mut low, mut high) = (most / 64.0, most * 8.0);
    let mut best = None;
    for _ in 0..9 {
        let side = (low * high).sqrt();
        let new = clump(corners, order, side);
        if new.order.len() / 3 > count {
            low = side;
        } else {
            (high, best) = (side, Some(new));
        }
    }
    best.filter(|best| best.error <= most && !best.order.is_empty())
}
