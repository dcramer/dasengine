//! Shapes that rays can hit, for what a mirror shows beyond the edge of the picture. A browser has no ray tracing
//! hardware, so trees of boxes lead a ray to the few triangles that it could hit.
//!
//! One buffer holds everything: a header, the things of this picture with their tree, and then the shapes, which stay.

use crate::{Bone, Gpu, kit, mesh::Loaded, renderer::Thing};
use das_asset::{Level, POINT_BYTES, Packed};
use das_math::{Quat, Vec3};
use std::collections::BTreeMap;

/// Nothing further from the eye than this is found.
const REACH: f32 = 90.0;
/// Things in one picture, the nearest first.
const MOST: usize = 2048;
/// Triangles of one shape. A mirror needs no more, so a coarser level will do.
pub const ENOUGH: u32 = 3000;
/// Whatever has more than this even in its coarsest level is left out.
const TOO_MANY: u32 = 12_000;
/// Rows of four numbers: the header, the things, the nodes over them, and the shapes from here on.
const ROW: usize = 16;
const THINGS: usize = 1;
const NODES: usize = THINGS + MOST * 4;
const SHAPES: usize = NODES + MOST * 4;
const ROWS: usize = 8 * 1024 * 1024 / ROW;
pub const BYTES: u64 = (ROWS * ROW) as u64;

type Row = [f32; 4];
type Bounds = (Vec3, Vec3);

/// What rays can hit of a mesh, with a tree over it, or several if it has bones: each bone carries its own part. Making
/// it takes longer than all else about a new mesh, so whoever makes meshes on another thread makes this there too.
#[derive(Debug, Default, PartialEq)]
pub struct Shape {
    parts: Vec<Part>,
    /// Nodes of all parts, and then the triangles.
    rows: Vec<Row>,
    triangles: usize,
}

#[derive(Debug, PartialEq)]
struct Part {
    bone: usize,
    node: usize,
    bounds: Bounds,
}

fn row(v: Vec3, last: u32) -> Row {
    [v.x, v.y, v.z, f32::from_bits(last)]
}

fn around(list: &[Bounds], which: &[u32]) -> Bounds {
    let far = Vec3::new(f32::MAX, f32::MAX, f32::MAX);
    which.iter().map(|i| list[*i as usize]).fold((far, -far), |(a, b), (c, d)| (a.min(c), b.max(d)))
}

fn area((low, high): Bounds) -> f32 {
    let size = high - low;
    size.x * size.y + size.y * size.z + size.z * size.x
}

/// Splits where rays have the least to look at. Returns how many go to the first side.
fn split(list: &[Bounds], which: &mut [u32]) -> usize {
    const BINS: usize = 12;
    let middle = |i: u32| ((list[i as usize].0 + list[i as usize].1) * 0.5).to_array();
    let mut best = (f32::MAX, 0, 0.0);
    for axis in 0..3 {
        let (low, high) = which
            .iter()
            .map(|i| middle(*i)[axis])
            .fold((f32::MAX, f32::MIN), |(a, b), m| (a.min(m), b.max(m)));
        if high - low < 1e-5 {
            continue;
        }
        let bin = |i: u32| (((middle(i)[axis] - low) / (high - low) * BINS as f32) as usize).min(BINS - 1);
        let far = Vec3::new(f32::MAX, f32::MAX, f32::MAX);
        let mut bins = [((far, -far), 0_usize); BINS];
        for i in which.iter() {
            let (own, count) = &mut bins[bin(*i)];
            *own = (own.0.min(list[*i as usize].0), own.1.max(list[*i as usize].1));
            *count += 1;
        }
        let add = |sum: &mut (Bounds, usize), (own, count): (Bounds, usize)| {
            *sum = ((sum.0.0.min(own.0), sum.0.1.max(own.1)), sum.1 + count);
            Some(if sum.1 == 0 { 0.0 } else { area(sum.0) * sum.1 as f32 })
        };
        let left: Vec<f32> = bins.iter().copied().scan(((far, -far), 0), |s, b| add(s, b)).collect();
        let mut right: Vec<f32> =
            bins.iter().rev().copied().scan(((far, -far), 0), |s, b| add(s, b)).collect();
        right.reverse();
        for at in 1..BINS {
            let cost = left[at - 1] + right[at];
            if cost < best.0 {
                best = (cost, axis, low + (high - low) * at as f32 / BINS as f32);
            }
        }
    }
    let (_, axis, at) = best;
    which.sort_by(|a, b| middle(*a)[axis].total_cmp(&middle(*b)[axis]).then(a.cmp(b)));
    let first = which.partition_point(|i| middle(*i)[axis] < at);
    if first == 0 || first == which.len() { which.len() / 2 } else { first }
}

/// A tree over boxes. Each node has both of its children's boxes in it: where they begin with the child's number, and where
/// they end with how many it holds. None means that the child is a node. `which` comes out in the order of the leaves.
fn tree(list: &[Bounds], which: &mut [u32], leaf: usize) -> Vec<Row> {
    let nowhere = Vec3::new(1e30, 1e30, 1e30);
    let mut nodes = vec![row(nowhere, 0), row(nowhere, 1), row(nowhere, 0), row(nowhere, 1)];
    // The node and its side, and the part of the list below it.
    let mut work = Vec::new();
    if which.len() > 1 {
        let first = split(list, which);
        work.extend([(0, 0, 0, first), (0, 1, first, which.len())]);
    } else if which.len() == 1 {
        work.push((0, 0, 0, 1));
    }
    while let Some((node, side, first, end)) = work.pop() {
        let (low, high) = around(list, &which[first..end]);
        let place = node * 4 + side * 2;
        if end - first <= leaf {
            nodes[place] = row(low, first as u32);
            nodes[place + 1] = row(high, (end - first) as u32);
            continue;
        }
        let own = nodes.len() / 4;
        nodes[place] = row(low, own as u32);
        nodes[place + 1] = row(high, 0);
        nodes.extend([row(nowhere, 0), row(nowhere, 1), row(nowhere, 0), row(nowhere, 1)]);
        let cut = first + split(list, &mut which[first..end]);
        work.extend([(own, 0, first, cut), (own, 1, cut, end)]);
    }
    nodes
}

struct Corner {
    at: Vec3,
    facing: [i16; 2],
    uv: u32,
    color: u32,
    stuff: u32,
    bone: u8,
}

/// A direction as a place on a square.
fn folded(way: Vec3) -> [i16; 2] {
    let sum = (way.x.abs() + way.y.abs() + way.z.abs()).max(1e-6);
    let (mut x, mut y) = (way.x / sum, way.y / sum);
    if way.z < 0.0 {
        (x, y) = ((1.0 - y.abs()) * 1_f32.copysign(x), (1.0 - x.abs()) * 1_f32.copysign(y));
    }
    [x, y].map(|v| (v * 32767.0).round() as i16)
}

fn corner(point: &[u8; POINT_BYTES]) -> Corner {
    let word = |i: usize| u32::from_le_bytes([point[i], point[i + 1], point[i + 2], point[i + 3]]);
    let small = |i: usize| f32::from(i16::from_le_bytes([point[i], point[i + 1]])) / 32767.0;
    let most = (0..4).max_by_key(|i| (point[36 + i], 4 - i)).unwrap_or(0);
    Corner {
        at: Vec3::new(f32::from_bits(word(0)), f32::from_bits(word(4)), f32::from_bits(word(8))),
        facing: folded(Vec3::new(small(12), small(14), small(16))),
        uv: word(20),
        color: word(24),
        stuff: word(28),
        // Ground has its surfaces where others have bones.
        bone: if point[31] == crate::GROUND { 0 } else { point[32 + most] },
    }
}

impl Shape {
    pub fn of(mesh: &Packed) -> Self {
        let whole = [Level { first: 0, count: mesh.order.len() as u32, off: 0.0 }];
        Self::new(mesh, if mesh.levels.is_empty() { &whole } else { &mesh.levels })
    }

    /// As numbers, on the way to another thread.
    pub fn to_words(&self) -> Vec<u32> {
        let mut out = Vec::with_capacity(2 + self.parts.len() * 8 + self.rows.len() * 4);
        out.extend([self.parts.len() as u32, self.triangles as u32]);
        for Part { bone, node, bounds: (low, high) } in &self.parts {
            out.extend([*bone as u32, *node as u32]);
            out.extend([low, high].iter().flat_map(|corner| corner.to_array()).map(f32::to_bits));
        }
        out.extend(self.rows.iter().flatten().map(|number| number.to_bits()));
        out
    }

    /// `None` if these are not the numbers of a shape.
    pub fn from_words(words: &[u32]) -> Option<Self> {
        let ([parts, triangles], rest) = words.split_first_chunk::<2>()?;
        let (parts, rows) = rest.split_at_checked((*parts as usize).checked_mul(8)?)?;
        let part = |words: &[u32; 8]| {
            let at = |i: usize| f32::from_bits(words[i]);
            let bounds = (Vec3::new(at(2), at(3), at(4)), Vec3::new(at(5), at(6), at(7)));
            Part { bone: words[0] as usize, node: words[1] as usize, bounds }
        };
        Some(Self {
            parts: parts.as_chunks::<8>().0.iter().map(part).collect(),
            rows: rows.as_chunks::<4>().0.iter().map(|row| row.map(f32::from_bits)).collect(),
            triangles: *triangles as usize,
        })
    }

    fn new(mesh: &Packed, levels: &[Level]) -> Self {
        let small = levels.iter().find(|level| level.count / 3 <= ENOUGH).or(levels.last());
        let Some(level) = small.filter(|level| level.count > 0 && level.count / 3 <= TOO_MANY) else {
            return Self::default();
        };
        let points = mesh.points.as_chunks::<POINT_BYTES>().0;
        let order = &mesh.order[level.first as usize..][..level.count as usize];
        let triangles: Vec<[Corner; 3]> =
            order.as_chunks::<3>().0.iter().map(|t| t.map(|i| corner(&points[i as usize]))).collect();
        let bounds: Vec<Bounds> =
            triangles.iter().map(|[a, b, c]| (a.at.min(b.at).min(c.at), a.at.max(b.at).max(c.at))).collect();
        let mut by_bone: BTreeMap<u8, Vec<u32>> = BTreeMap::new();
        for (i, [a, ..]) in triangles.iter().enumerate() {
            by_bone.entry(a.bone).or_default().push(i as u32);
        }
        let (mut rows, mut parts, mut sorted) = (Vec::new(), Vec::new(), Vec::new());
        for (bone, mut which) in by_bone {
            let mut nodes = tree(&bounds, &mut which, 3);
            // Leaves count from the first triangle of the whole shape.
            for half in nodes.as_chunks_mut::<2>().0 {
                if half[1][3].to_bits() > 0 {
                    half[0][3] = f32::from_bits(half[0][3].to_bits() + sorted.len() as u32);
                }
            }
            parts.push(Part { bone: bone.into(), node: rows.len(), bounds: around(&bounds, &which) });
            rows.extend(nodes);
            sorted.extend(which);
        }
        let first = rows.len();
        for i in sorted {
            let [a, b, c] = &triangles[i as usize];
            rows.extend([a, b, c].map(|corner| row(corner.at, corner.uv)));
            let pair = |[x, y]: [i16; 2]| f32::from_bits(u32::from(x as u16) | u32::from(y as u16) << 16);
            rows.push([pair(a.facing), pair(b.facing), pair(c.facing), 0.0]);
            rows.push([f32::from_bits(a.color), f32::from_bits(a.stuff), 0.0, 0.0]);
        }
        Self { parts, rows, triangles: first }
    }
}

/// From the shape to the place around the eye: three rows.
type Pose = Bone;

fn pose(at: Vec3, turn: Quat, size: Vec3) -> Pose {
    let (x, y, z) = (turn.turn(Vec3::X) * size.x, turn.turn(Vec3::Y) * size.y, turn.turn(Vec3::Z) * size.z);
    [[x.x, y.x, z.x, at.x], [x.y, y.y, z.y, at.y], [x.z, y.z, z.z, at.z]]
}

/// First `b`, then `a`.
fn after(a: &Pose, b: &Pose) -> Pose {
    a.map(|a| {
        std::array::from_fn(|i| {
            a[0] * b[0][i] + a[1] * b[1][i] + a[2] * b[2][i] + if i == 3 { a[3] } else { 0.0 }
        })
    })
}

fn moved(m: &Pose, v: Vec3) -> Vec3 {
    let [x, y, z] = m.map(|r| r[0] * v.x + r[1] * v.y + r[2] * v.z + r[3]);
    Vec3::new(x, y, z)
}

fn back(m: &Pose) -> Option<Pose> {
    let column = |i: usize| Vec3::new(m[0][i], m[1][i], m[2][i]);
    let (a, b, c, at) = (column(0), column(1), column(2), column(3));
    let volume = a.dot(b.cross(c));
    if volume.abs() < 1e-12 || !volume.is_finite() {
        return None;
    }
    let rows = [b.cross(c), c.cross(a), a.cross(b)].map(|r| r / volume);
    Some(rows.map(|r| [r.x, r.y, r.z, -r.dot(at)]))
}

fn moved_bounds(m: &Pose, (low, high): Bounds) -> Bounds {
    let (middle, half) = (moved(m, (low + high) * 0.5), (high - low) * 0.5);
    let [x, y, z] = m.map(|r| r[0].abs() * half.x + r[1].abs() * half.y + r[2].abs() * half.z);
    let reach = Vec3::new(x, y, z) + Vec3::new(1e-4, 1e-4, 1e-4);
    (middle - reach, middle + reach)
}

pub(crate) struct Rays {
    pub buffer: wgpu::Buffer,
    /// Where each shape lies, by the version of its mesh.
    there: BTreeMap<u32, usize>,
    end: usize,
}

impl Rays {
    pub fn new(gpu: &Gpu) -> Self {
        let buffer = kit::buffer(&gpu.device, "rays", BYTES, wgpu::BufferUsages::STORAGE);
        Self { buffer, there: BTreeMap::new(), end: SHAPES }
    }

    /// Writes everything around the eye that a ray can hit. `bodies` says for each thing after the boxes what its shape is,
    /// and where its bones are.
    pub fn write<'a>(
        &mut self,
        gpu: &Gpu,
        things: &[Thing],
        bodies: impl Fn(usize) -> Option<(&'a Loaded, &'a [Bone])>,
    ) {
        let mut near: Vec<(f32, usize)> = things
            .iter()
            .enumerate()
            .filter(|(_, thing)| !thing.clear && (thing.casts || thing.is_box))
            .map(|(i, thing)| (thing.at.length() - thing.reach, i))
            .filter(|(far, _)| *far < REACH)
            .collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        near.truncate(MOST);
        let shapes: Vec<_> =
            near.iter().map(|(_, i)| if things[*i].is_box { None } else { bodies(*i) }).collect();
        self.make_room(gpu, shapes.iter().flatten().map(|(mesh, _)| *mesh));

        let (mut rows, mut bounds) = (Vec::with_capacity(near.len() * 4), Vec::with_capacity(near.len()));
        let mut put = |m: &Pose, own: Bounds, what: [u32; 4]| {
            if bounds.len() < MOST
                && let Some(inverse) = back(m)
            {
                rows.push([inverse[0], inverse[1], inverse[2], what.map(f32::from_bits)]);
                bounds.push(moved_bounds(m, own));
            }
        };
        for ((_, i), shape) in near.iter().zip(shapes) {
            let (i, thing) = (*i, &things[*i]);
            let whole = pose(thing.at, thing.turn, thing.size);
            let Some((mesh, bones)) = shape else {
                if thing.is_box {
                    let half = Vec3::new(0.5, 0.5, 0.5);
                    put(&whole, (-half, half), [0, 0, i as u32, 0]);
                }
                continue;
            };
            let Some(first) = self.there.get(&mesh.version) else { continue };
            for part in &mesh.shape.parts {
                let own = bones.get(part.bone).map(|bone| after(&whole, bone));
                let what = [first + part.node, first + mesh.shape.triangles, i, 1].map(|n| n as u32);
                put(own.as_ref().unwrap_or(&whole), part.bounds, what);
            }
        }
        let mut which: Vec<u32> = (0..rows.len() as u32).collect();
        let nodes = tree(&bounds, &mut which, 1);
        let mut out: Vec<Row> = vec![[f32::from_bits(rows.len() as u32), REACH, 0.0, 0.0]];
        out.extend(which.iter().flat_map(|i| rows[*i as usize]));
        gpu.queue.write_buffer(&self.buffer, 0, kit::bytes(&out));
        gpu.queue.write_buffer(&self.buffer, (NODES * ROW) as u64, kit::bytes(&nodes));
    }

    /// Hands over the shapes that are not there yet. If they do not fit, only those of this picture stay, near ones first.
    fn make_room<'a>(&mut self, gpu: &Gpu, meshes: impl Iterator<Item = &'a Loaded> + Clone) {
        for again in [false, true] {
            for mesh in meshes.clone() {
                let rows = &mesh.shape.rows;
                if rows.is_empty() || self.there.contains_key(&mesh.version) {
                    continue;
                }
                if self.end + rows.len() > ROWS {
                    if again {
                        continue;
                    }
                    break;
                }
                gpu.queue.write_buffer(&self.buffer, (self.end * ROW) as u64, kit::bytes(rows));
                self.there.insert(mesh.version, self.end);
                self.end += rows.len();
            }
            let all = |mesh: &Loaded| mesh.shape.rows.is_empty() || self.there.contains_key(&mesh.version);
            if again || meshes.clone().all(all) {
                return;
            }
            self.there.clear();
            self.end = SHAPES;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_box_is_in_the_tree_once_and_inside_of_those_above_it() {
        let mut seed = 1;
        let mut dice = || {
            seed = das_math::mixed(seed, 7);
            (seed >> 40) as f32 / (1_u64 << 24) as f32
        };
        for count in [0_usize, 1, 2, 3, 50, 777] {
            let list: Vec<Bounds> = (0..count)
                .map(|_| {
                    let at = Vec3::new(dice(), dice(), dice()) * 20.0;
                    (at, at + Vec3::new(dice(), dice(), dice()))
                })
                .collect();
            let mut which: Vec<u32> = (0..count as u32).collect();
            let nodes = tree(&list, &mut which, 3);
            let mut found = vec![0; count];
            let far = Vec3::new(1e31, 1e31, 1e31);
            let mut work = vec![(0_usize, (-far, far))];
            while let Some((node, above)) = work.pop() {
                for half in nodes[node * 4..][..4].as_chunks::<2>().0 {
                    let at = |r: Row| Vec3::new(r[0], r[1], r[2]);
                    let own = (at(half[0]), at(half[1]));
                    let (link, holds) = (half[0][3].to_bits() as usize, half[1][3].to_bits() as usize);
                    if own.0.x >= 1e30 {
                        continue;
                    }
                    assert!(own.0.min(above.0) == above.0 && own.1.max(above.1) == above.1);
                    if holds == 0 {
                        work.push((link, own));
                    }
                    for i in &which[link..link + holds] {
                        found[*i as usize] += 1;
                        let item = list[*i as usize];
                        assert!(item.0.min(own.0) == own.0 && item.1.max(own.1) == own.1);
                    }
                }
            }
            assert!(found.iter().all(|times| *times == 1), "{count} boxes: {found:?}");
        }
    }

    #[test]
    fn a_pose_and_its_way_back_cancel_out() {
        let there = pose(
            Vec3::new(3.0, -2.0, 7.0),
            Quat::around(Vec3::new(0.6, 0.8, 0.0), 1.1),
            Vec3::new(2.0, 0.5, 3.0),
        );
        let v = Vec3::new(0.3, 0.7, -0.2);
        assert!((moved(&back(&there).unwrap(), moved(&there, v)) - v).length() < 1e-5);
        assert!((moved(&after(&there, &there), v) - moved(&there, moved(&there, v))).length() < 1e-4);
    }

    #[test]
    fn a_shape_comes_back_the_same_from_another_thread() {
        let mut mesh = Packed { order: (0..60).collect(), ..Packed::default() };
        for i in 0..60 {
            let at = Vec3::new(i as f32 * 0.3, (i % 7) as f32, (i % 3) as f32);
            let paint = das_asset::Paint { bones: [(i / 30) as u8, 0, 0, 0], ..das_asset::Paint::default() };
            das_asset::put_point(&mut mesh.points, at, Vec3::Y, [0.2, 0.7], &paint);
        }
        let shape = Shape::of(&mesh);
        assert!(shape.rows.len() > 20 * 5);
        let words = shape.to_words();
        assert_eq!(Shape::from_words(&words).map(|back| back.to_words()), Some(words));
        assert!(Shape::from_words(&[]).is_none() && Shape::from_words(&[9, 0, 1]).is_none());
        assert_eq!(Shape::from_words(&Shape::default().to_words()), Some(Shape::default()));
    }
}
