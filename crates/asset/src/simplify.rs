//! Coarser versions of a mesh. Points are only ever moved onto one of their neighbours, so what is left are points of
//! the original with everything that belongs to them. How wrong that makes the surface is measured as in Garland and
//! Heckbert, "Surface simplification using quadric error metrics", 1997.

use crate::mesh::{Corner, Paint};
use das_math::Vec3;
use std::collections::HashMap;

/// The sum of squared distances to many planes, each counted by its area.
#[derive(Clone, Copy, Default)]
pub(crate) struct Wrong {
    // Of the symmetric 4 by 4 matrix.
    xx: f64,
    xy: f64,
    xz: f64,
    yy: f64,
    yz: f64,
    zz: f64,
    x: f64,
    y: f64,
    z: f64,
    one: f64,
    area: f64,
}

impl Wrong {
    pub(crate) fn plane(n: Vec3, at: Vec3, area: f64) -> Self {
        let [x, y, z] = n.to_array().map(f64::from);
        let d = -f64::from(n.dot(at));
        let s = area;
        Self {
            xx: x * x * s,
            xy: x * y * s,
            xz: x * z * s,
            yy: y * y * s,
            yz: y * z * s,
            zz: z * z * s,
            x: x * d * s,
            y: y * d * s,
            z: z * d * s,
            one: d * d * s,
            area,
        }
    }

    pub(crate) fn add(&mut self, o: &Self) {
        self.xx += o.xx;
        self.xy += o.xy;
        self.xz += o.xz;
        self.yy += o.yy;
        self.yz += o.yz;
        self.zz += o.zz;
        self.x += o.x;
        self.y += o.y;
        self.z += o.z;
        self.one += o.one;
        self.area += o.area;
    }

    /// The mean squared distance of a point to all of the planes.
    pub(crate) fn at(&self, p: Vec3) -> f64 {
        let [x, y, z] = p.to_array().map(f64::from);
        let sum = self.xx * x * x
            + self.yy * y * y
            + self.zz * z * z
            + 2.0 * (self.xy * x * y + self.xz * x * z + self.yz * y * z)
            + 2.0 * (self.x * x + self.y * y + self.z * z)
            + self.one;
        sum.max(0.0) / self.area.max(1e-30)
    }
}

/// Which way a point may go.
#[derive(Clone, Copy, PartialEq)]
enum Kind {
    /// Surface all around it.
    Free,
    /// At an open edge. It may only go along that.
    Edge,
    /// Where two pieces of the texture meet. It may only go along that, and both sides go together.
    Seam,
    /// More than two pieces meet.
    Fixed,
}

fn squared(far: f32) -> f64 {
    f64::from(far) * f64::from(far)
}

/// How different two paints look, from 0 to 1.
fn repainted(a: &Paint, b: &Paint) -> f32 {
    if a.stuff[3] != b.stuff[3] {
        return 1.0;
    }
    let most = |a: &[u8], b: &[u8]| a.iter().zip(b).map(|(a, b)| a.abs_diff(*b)).max().unwrap_or(0);
    let glow = u16::from(a.stuff[2].abs_diff(b.stuff[2])) * 4;
    let shine = most(&a.stuff[..2], &b.stuff[..2]) / 2;
    f32::from(u16::from(most(&a.color, &b.color).max(shine)).max(glow).min(255)) / 255.0
}

/// How differently bones move two points, from 0 to 1.
fn bent(a: &Paint, b: &Paint) -> f32 {
    let held = |paint: &Paint, bone: u8| -> i32 {
        paint
            .bones
            .iter()
            .zip(paint.weights)
            .filter(|(own, _)| **own == bone)
            .map(|(_, held)| i32::from(held))
            .sum()
    };
    let mut change = 0;
    for (i, bone) in a.bones.iter().enumerate().filter(|(i, _)| a.weights[*i] > 0) {
        if !a.bones[..i].contains(bone) {
            change += (held(a, *bone) - held(b, *bone)).max(0);
        }
    }
    change.min(255) as f32 / 255.0
}

pub struct Simplifier<'a> {
    corners: &'a [Corner],
    /// For each corner the first one at the same position.
    spot: Vec<u32>,
    wrong: Vec<Wrong>,
    /// How much the paint changes from each spot to those around it, from 0 to 1.
    border: Vec<f32>,
    /// How far colours have moved there already, in metres. Many small steps make a large one.
    slid: Vec<f32>,
    order: Vec<u32>,
    /// The largest mistake so far, in metres.
    pub error: f32,
}

impl<'a> Simplifier<'a> {
    pub fn new(corners: &'a [Corner], order: &[u32]) -> Self {
        let mut first: HashMap<[u32; 3], u32> = HashMap::new();
        let spot: Vec<u32> = corners
            .iter()
            .enumerate()
            .map(|(i, corner)| {
                *first.entry(corner.at.to_array().map(|v| (v + 0.0).to_bits())).or_insert(i as u32)
            })
            .collect();
        let mut new = Self {
            corners,
            spot,
            wrong: vec![Wrong::default(); corners.len()],
            border: vec![0.0; corners.len()],
            slid: vec![0.0; corners.len()],
            order: Vec::new(),
            error: 0.0,
        };
        new.order = order.as_chunks::<3>().0.iter().filter(|t| new.is_real(**t)).flatten().copied().collect();
        for t in new.order.as_chunks::<3>().0 {
            let spots = t.map(|i| new.spot[i as usize]);
            let [a, b, c] = spots.map(|i| corners[i as usize].at);
            let across = (b - a).cross(c - a);
            let area = f64::from(across.length()) * 0.5;
            let plane = Wrong::plane(across.direction_or(Vec3::Y), a, area);
            spots.iter().for_each(|i| new.wrong[*i as usize].add(&plane));
        }
        // Where two corners are at one spot, two pieces of the texture meet.
        let mut one = vec![u32::MAX; corners.len()];
        let mut seam = vec![false; corners.len()];
        for corner in &new.order {
            let spot = new.spot[*corner as usize] as usize;
            seam[spot] |= one[spot] != u32::MAX && one[spot] != *corner;
            one[spot] = *corner;
        }
        // Open edges and seams would shrink otherwise, because nothing holds them from the side.
        #[cfg_attr(fault = "the_order_of_a_table_matters", allow(unused_mut))]
        let mut edges: Vec<_> = new.edges().into_iter().collect();
        // Sums depend on their order, and a table has another one each time.
        #[cfg(not(fault = "the_order_of_a_table_matters"))]
        edges.sort_unstable_by_key(|(edge, _)| *edge);
        for ((a, b), (count, across)) in edges {
            let change = repainted(&corners[a as usize].paint, &corners[b as usize].paint);
            for spot in [a, b].map(|spot| spot as usize) {
                new.border[spot] = new.border[spot].max(change);
            }
            let (from, to) = (corners[a as usize].at, corners[b as usize].at);
            if count == 1 || seam[a as usize] && seam[b as usize] {
                let along = to - from;
                let side = along.cross(across).direction_or(Vec3::Y);
                let plane = Wrong::plane(
                    side,
                    from,
                    f64::from(along.dot(along)) * if count == 1 { 4.0 } else { 0.5 },
                );
                new.wrong[a as usize].add(&plane);
                new.wrong[b as usize].add(&plane);
            }
        }
        new
    }

    /// How far colours and joints have moved in all when one spot goes to another, in metres.
    fn smears(&self, from: u32, to: u32, around: &[u32]) -> f32 {
        if cfg!(fault = "levels_smear_colours") {
            return 0.0;
        }
        let (a, b) = (&self.corners[from as usize], &self.corners[to as usize]);
        // Where two colours meet, a spot may go along that line, but not away from it.
        let change = repainted(&a.paint, &b.paint);
        let along = change < 0.02 && self.border[to as usize] >= self.border[from as usize];
        let paint = if along { 0.0 } else { self.border[from as usize] };
        let mut step = (a.at - b.at).length() * (paint + bent(&a.paint, &b.paint) * 0.3);
        if change >= 0.02 {
            // The new colour reaches as far as the triangles around this spot do.
            let ends = around.iter().flat_map(|t| &self.order[*t as usize * 3..][..3]);
            let far = ends.map(|i| (self.corners[*i as usize].at - a.at).length()).fold(0.0, f32::max);
            step = step.max(far * change);
        }
        if step > 0.0 { self.slid[from as usize] + step } else { 0.0 }
    }

    fn is_real(&self, t: [u32; 3]) -> bool {
        let [a, b, c] = t.map(|i| self.spot[i as usize]);
        a != b && b != c && a != c
    }

    /// Every edge between two spots, with how many triangles it has and the way that one of them faces.
    fn edges(&self) -> HashMap<(u32, u32), (u32, Vec3)> {
        let mut edges = HashMap::with_capacity(self.order.len());
        for t in self.order.as_chunks::<3>().0 {
            let spots = t.map(|i| self.spot[i as usize]);
            let [a, b, c] = spots.map(|i| self.corners[i as usize].at);
            let across = (b - a).cross(c - a).direction_or(Vec3::Y);
            for (i, j) in [(0, 1), (1, 2), (2, 0)] {
                let key = (spots[i].min(spots[j]), spots[i].max(spots[j]));
                edges.entry(key).or_insert((0, across)).0 += 1;
            }
        }
        edges
    }

    /// Takes points away until only `count` triangles are left, or until nothing more can go without a mistake larger
    /// than `most` metres.
    pub fn reduce(&mut self, count: usize, most: f32) -> Vec<u32> {
        let most = f64::from(most) * f64::from(most);
        for _ in 0..64 {
            let left = self.order.len() / 3;
            if left <= count || !self.pass(left - count, most) {
                break;
            }
        }
        self.order.clone()
    }

    fn pass(&mut self, extra: usize, most: f64) -> bool {
        let edges = self.edges();
        let total = self.corners.len();
        // Which corners are in use at each spot, and which triangles meet there.
        let mut used: Vec<[u32; 2]> = vec![[u32::MAX; 2]; total];
        let mut kinds = vec![Kind::Free; total];
        let mut around: Vec<Vec<u32>> = vec![Vec::new(); total];
        for (t, corners) in self.order.as_chunks::<3>().0.iter().enumerate() {
            for corner in corners {
                let spot = self.spot[*corner as usize] as usize;
                around[spot].push(t as u32);
                let list = &mut used[spot];
                if list[0] == u32::MAX {
                    list[0] = *corner;
                } else if list[0] != *corner && list[1] == u32::MAX {
                    list[1] = *corner;
                    kinds[spot] = Kind::Seam;
                } else if list[0] != *corner && list[1] != *corner {
                    kinds[spot] = Kind::Fixed;
                }
            }
        }
        for ((a, b), (count, _)) in &edges {
            for spot in [*a, *b].map(|spot| spot as usize) {
                kinds[spot] = match (count, kinds[spot]) {
                    (2, kind) => kind,
                    (1, Kind::Free | Kind::Edge) => Kind::Edge,
                    _ => Kind::Fixed,
                };
            }
        }
        let mut ways: Vec<(f64, u32, u32)> = Vec::with_capacity(edges.len());
        for ((a, b), (count, _)) in &edges {
            let mut best: Option<(f64, u32, u32)> = None;
            for (from, to) in [(*a, *b), (*b, *a)] {
                let fits = match kinds[from as usize] {
                    Kind::Free => true,
                    Kind::Edge => *count == 1,
                    Kind::Seam => kinds[to as usize] != Kind::Free,
                    Kind::Fixed => false,
                };
                if !fits {
                    continue;
                }
                let mut sum = self.wrong[from as usize];
                sum.add(&self.wrong[to as usize]);
                let off = sum.at(self.corners[to as usize].at)
                    + squared(self.smears(from, to, &around[from as usize]));
                if best.is_none_or(|(least, ..)| off < least) {
                    best = Some((off, from, to));
                }
            }
            ways.extend(best.filter(|(off, ..)| *off <= most));
        }
        ways.sort_by(|a, b| a.0.total_cmp(&b.0).then((a.1, a.2).cmp(&(b.1, b.2))));
        let mut touched = vec![false; total];
        let mut goes: Vec<u32> = (0..total as u32).collect();
        let (mut gone, mut moved) = (0, 0);
        // The worst of what this pass could do waits for the next one, when better ways may have opened.
        let limit = ways
            .get((ways.len() / 3).max(extra / 2).min(ways.len().saturating_sub(1)))
            .map_or(0.0, |way| way.0);
        for (off, from, to) in ways {
            if gone >= extra || off > limit.max(1e-14) {
                break;
            }
            if touched[from as usize] || touched[to as usize] {
                continue;
            }
            let Some(pairs) = self.pairs(from, to, &used[from as usize], &around[from as usize]) else {
                continue;
            };
            if self.flips(from, to, &around[from as usize]) {
                continue;
            }
            for (corner, other) in pairs.into_iter().flatten() {
                goes[corner as usize] = other;
            }
            for t in &around[from as usize] {
                let corners = &self.order[*t as usize * 3..][..3];
                for spot in corners.iter().map(|corner| self.spot[*corner as usize]) {
                    touched[spot as usize] = true;
                }
                gone += usize::from(corners.iter().any(|corner| self.spot[*corner as usize] == to));
            }
            let own = self.wrong[from as usize];
            self.wrong[to as usize].add(&own);
            // Whoever takes over is at the edge of the colour now, and as far from where that was.
            let slid = self.smears(from, to, &around[from as usize]).max(self.slid[from as usize]);
            self.slid[to as usize] = self.slid[to as usize].max(slid);
            self.border[to as usize] = self.border[to as usize].max(self.border[from as usize]);
            #[cfg(not(fault = "mistakes_are_kept_quiet"))]
            {
                self.error = self.error.max(off.sqrt() as f32);
            }
            moved += 1;
        }
        let order: Vec<u32> = self.order.iter().map(|corner| goes[*corner as usize]).collect();
        self.order =
            order.as_chunks::<3>().0.iter().filter(|t| self.is_real(**t)).flatten().copied().collect();
        moved > 0
    }

    /// Which corner at the new spot takes over for each corner at the old one: the one that it shares a triangle with.
    fn pairs(&self, from: u32, to: u32, used: &[u32; 2], around: &[u32]) -> Option<[Option<(u32, u32)>; 2]> {
        let mut pairs = [None; 2];
        for t in around {
            let corners = &self.order[*t as usize * 3..][..3];
            let at = |spot: u32| corners.iter().copied().find(|corner| self.spot[*corner as usize] == spot);
            let (Some(own), Some(other)) = (at(from), at(to)) else { continue };
            let slot = usize::from(own != used[0]);
            match pairs[slot] {
                None => pairs[slot] = Some((own, other)),
                Some((_, known)) if known == other => {}
                // The texture is cut right there.
                Some(_) => return None,
            }
        }
        let complete = pairs[0].is_some() && (used[1] == u32::MAX || pairs[1].is_some());
        complete.then_some(pairs)
    }

    /// Whether a triangle would turn over or become a needle.
    fn flips(&self, from: u32, to: u32, around: &[u32]) -> bool {
        if cfg!(fault = "triangles_turn_over") {
            return false;
        }
        let new = self.corners[to as usize].at;
        around.iter().any(|t| {
            let spots: [u32; 3] =
                std::array::from_fn(|i| self.spot[self.order[*t as usize * 3 + i] as usize]);
            if spots.contains(&to) {
                return false;
            }
            let [a, b, c] = spots.map(|spot| self.corners[spot as usize].at);
            let [d, e, f] = spots.map(|spot| if spot == from { new } else { self.corners[spot as usize].at });
            let (before, after) = ((b - a).cross(c - a), (e - d).cross(f - d));
            let longest = (e - d).length().max((f - e).length()).max((d - f).length());
            before.dot(after) <= 0.25 * before.length() * after.length()
                || after.length() < longest * longest * 0.02
        })
    }
}

/// Puts triangles in an order in which a graphics card can use most points twice, and points in the order in which they
/// are first used. After Sander, Nehab and Barczak, "Fast triangle reordering", 2007.
pub fn tidy(order: &[u32], corners: usize) -> (Vec<u32>, Vec<u32>) {
    const REMEMBERS: u32 = 16;
    let mut starts = vec![0_u32; corners + 1];
    order.iter().for_each(|i| starts[*i as usize + 1] += 1);
    for i in 0..corners {
        starts[i + 1] += starts[i];
    }
    let (mut next, mut lists) = (starts.clone(), vec![0_u32; order.len()]);
    for (at, i) in order.iter().enumerate() {
        lists[next[*i as usize] as usize] = at as u32 / 3;
        next[*i as usize] += 1;
    }
    let mut left: Vec<u32> = (0..corners).map(|i| starts[i + 1] - starts[i]).collect();
    let (mut seen, mut done) = (vec![0_u32; corners], vec![false; order.len() / 3]);
    let (mut time, mut look, mut dead) = (REMEMBERS + 1, 0, Vec::new());
    let mut out = Vec::with_capacity(order.len());
    let mut middle = order.first().copied();
    while let Some(at) = middle {
        let mut close = Vec::new();
        for t in &lists[starts[at as usize] as usize..starts[at as usize + 1] as usize] {
            if std::mem::replace(&mut done[*t as usize], true) {
                continue;
            }
            for i in &order[*t as usize * 3..][..3] {
                out.push(*i);
                dead.push(*i);
                close.push(*i);
                left[*i as usize] -= 1;
                if time - seen[*i as usize] > REMEMBERS {
                    seen[*i as usize] = time;
                    time += 1;
                }
            }
        }
        let score = |i: u32| {
            let age = time - seen[i as usize];
            if age + 2 * left[i as usize] <= REMEMBERS { age } else { 0 }
        };
        middle =
            close.into_iter().filter(|i| left[*i as usize] > 0).max_by_key(|i| (score(*i), u32::MAX - i));
        while middle.is_none() {
            match dead.pop() {
                Some(i) if left[i as usize] > 0 => middle = Some(i),
                Some(_) => {}
                None => {
                    while look < corners && left[look] == 0 {
                        look += 1;
                    }
                    if look == corners {
                        break;
                    }
                    middle = Some(look as u32);
                }
            }
        }
    }
    let (mut new, mut kept) = (vec![u32::MAX; corners], Vec::new());
    for i in &mut out {
        if new[*i as usize] == u32::MAX {
            new[*i as usize] = kept.len() as u32;
            kept.push(*i);
        }
        *i = new[*i as usize];
    }
    (out, kept)
}
