//! How far apart two shapes are, and when a moving one arrives.
//!
//! The distance search is the well-known method of Gilbert, Johnson and Keerthi: walk over the difference of
//! the two shapes, always towards the origin, with at most four of its corners in hand.

use crate::collider::{Core, Form};
use das_math::{Quat, Vec3};

/// A form somewhere. Positions are relative to a point nearby, so that 32 bits are enough.
#[derive(Clone, Copy, Debug)]
pub struct Placed {
    pub form: Form,
    pub at: Vec3,
    pub turn: Quat,
}

/// Between the surfaces of two shapes, `a` and `b`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Gap {
    /// In metres. Negative if they overlap.
    pub distance: f32,
    /// From `b` towards `a`.
    pub normal: Vec3,
    /// On the surface of `b`.
    pub point: Vec3,
}

/// Where a moving shape first touches another.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Touch {
    /// How much of the way it got, from 0 to 1.
    pub part: f32,
    /// Away from the surface that was hit.
    pub normal: Vec3,
    pub point: Vec3,
}

impl Placed {
    /// The point of the surface that is furthest along a direction.
    pub fn furthest_point(&self, way: Vec3) -> Vec3 {
        self.furthest(way) + way.direction_or(Vec3::ZERO) * self.form.rounding
    }

    fn furthest(&self, d: Vec3) -> Vec3 {
        self.at + self.turn.turn(self.form.core.furthest(self.turn.inverse().turn(d)))
    }

    fn moved(&self, by: Vec3) -> Self {
        Self { at: self.at + by, ..*self }
    }
}

/// A corner of the difference `a - b`, and the corner of `b` it came from.
#[derive(Clone, Copy, Default)]
struct Corner {
    apart: Vec3,
    on_b: Vec3,
}

/// Up to four corners, and how much of each makes up the nearest point.
#[derive(Clone, Copy, Default)]
struct Simplex {
    corners: [Corner; 4],
    share: [f32; 4],
    count: usize,
}

impl Simplex {
    fn keep(&mut self, kept: &[(usize, f32)]) {
        let old = self.corners;
        self.count = kept.len();
        for (place, (index, share)) in kept.iter().enumerate() {
            (self.corners[place], self.share[place]) = (old[*index], *share);
        }
    }

    fn mix(&self, part: impl Fn(&Corner) -> Vec3) -> Vec3 {
        (0..self.count).fold(Vec3::ZERO, |sum, i| sum + part(&self.corners[i]) * self.share[i])
    }

    /// Drops the corners that do not matter. False if the origin is inside.
    fn reduce(&mut self) -> bool {
        let p = |i: usize| self.corners[i].apart;
        match self.count {
            1 => self.keep(&[(0, 1.0)]),
            2 => {
                let (kept, count) = nearest_on_line(p(0), p(1), [0, 1]);
                self.keep(&kept[..count]);
            }
            3 => {
                let (kept, count) = nearest_on_triangle(p(0), p(1), p(2), [0, 1, 2]);
                self.keep(&kept[..count]);
            }
            _ => {
                let mut best: Option<(f32, Kept)> = None;
                for (a, b, c, d) in [(0, 1, 2, 3), (0, 2, 3, 1), (0, 3, 1, 2), (1, 3, 2, 0)] {
                    let normal = (p(b) - p(a)).cross(p(c) - p(a));
                    let (origin, inside) = (-p(a).dot(normal), (p(d) - p(a)).dot(normal));
                    // Beyond this face is only the outside, unless all corners are almost in one plane.
                    if origin * inside > 0.0 && inside.abs() > 1e-5 * normal.length() {
                        continue;
                    }
                    let (kept, count) = nearest_on_triangle(p(a), p(b), p(c), [a, b, c]);
                    let at = kept[..count].iter().fold(Vec3::ZERO, |sum, (i, share)| sum + p(*i) * *share);
                    let far = at.length_squared();
                    if best.is_none_or(|(least, _)| far < least) {
                        best = Some((far, (kept, count)));
                    }
                }
                let Some((_, (kept, count))) = best else { return false };
                self.keep(&kept[..count]);
            }
        }
        true
    }
}

/// Up to three corners by name, how much of each, and how many there are.
type Kept = ([(usize, f32); 3], usize);

fn nearest_on_line(a: Vec3, b: Vec3, names: [usize; 2]) -> Kept {
    let along = b - a;
    let part = -a.dot(along) / along.length_squared().max(1e-30);
    if part <= 0.0 {
        ([(names[0], 1.0), (0, 0.0), (0, 0.0)], 1)
    } else if part >= 1.0 {
        ([(names[1], 1.0), (0, 0.0), (0, 0.0)], 1)
    } else {
        ([(names[0], 1.0 - part), (names[1], part), (0, 0.0)], 2)
    }
}

fn nearest_on_triangle(a: Vec3, b: Vec3, c: Vec3, names: [usize; 3]) -> Kept {
    let (ab, ac) = (b - a, c - a);
    let (d1, d2) = (-ab.dot(a), -ac.dot(a));
    let (d3, d4) = (-ab.dot(b), -ac.dot(b));
    let (d5, d6) = (-ab.dot(c), -ac.dot(c));
    let (va, vb, vc) = (d3 * d6 - d5 * d4, d5 * d2 - d1 * d6, d1 * d4 - d3 * d2);
    let total = va + vb + vc;
    if va > 0.0 && vb > 0.0 && vc > 0.0 && total > 1e-30 {
        let (v, w) = (vb / total, vc / total);
        return ([(names[0], 1.0 - v - w), (names[1], v), (names[2], w)], 3);
    }
    // On an edge, or the triangle has no area. The nearest of its three edges is right for both.
    let edges = [(a, b, [names[0], names[1]]), (b, c, [names[1], names[2]]), (c, a, [names[2], names[0]])];
    let mut best = (f32::MAX, ([(0, 0.0); 3], 0));
    for (from, to, pair) in edges {
        let (kept, count) = nearest_on_line(from, to, pair);
        let at = kept[..count]
            .iter()
            .fold(Vec3::ZERO, |sum, (name, share)| sum + if *name == pair[0] { from } else { to } * *share);
        if at.length_squared() < best.0 {
            best = (at.length_squared(), (kept, count));
        }
    }
    best.1
}

/// Boxes longer than this many times what is next to them are cut before they are compared.
const LONG: f32 = 8.0;

/// The part of a large box that can be nearest to something small. The nearest point of a box to any point is that point
/// moved into the box along each of its axes, so what is further along an axis than the small thing never counts. With
/// corners a kilometre away, 32 bits would not be enough for the search. `None` if it is not that large.
fn cut(large: &Placed, small: &Placed) -> Option<Placed> {
    let Core::Box(half) = large.form.core else { return None };
    let reach = small.form.core.reach() + 0.01;
    let most = half.x.max(half.y).max(half.z);
    #[cfg(fault = "large_boxes_are_vague")]
    let most = most * 0.0;
    if most <= reach * LONG {
        return None;
    }
    let from = large.turn.inverse().turn(small.at - large.at).to_array();
    let half = half.to_array();
    let ends: [(f32, f32); 3] = std::array::from_fn(|i| {
        let near = from[i].clamp(-half[i], half[i]);
        ((near - reach).max(-half[i]), (near + reach).min(half[i]))
    });
    let middle = Vec3::from_array(ends.map(|(low, high)| (low + high) * 0.5));
    let half = Vec3::from_array(ends.map(|(low, high)| (high - low) * 0.5));
    let form = Form { core: Core::Box(half), rounding: large.form.rounding };
    Some(Placed { form, at: large.at + large.turn.turn(middle), turn: large.turn })
}

/// The distance between two shapes, and the direction of the shortest way between them.
pub fn gap(a: &Placed, b: &Placed) -> Gap {
    let (whole_a, whole_b) = (a, b);
    let (cut_a, cut_b) = (cut(a, b), cut(b, a));
    let (a, b) = (cut_a.as_ref().unwrap_or(a), cut_b.as_ref().unwrap_or(b));
    let rounding = a.form.rounding + b.form.rounding;
    let mut simplex = Simplex::default();
    let mut nearest = (a.at - b.at).direction_or(Vec3::Y);
    let mut least = f32::MAX;
    // The best direction so far in which they are truly apart, and by how much. Only this is reported, so
    // rounding errors can make the answer a little too small, but never claim an overlap that is not there.
    let mut proven = (f32::MIN, nearest);
    for _ in 0..48 {
        let on_b = b.furthest(nearest);
        let apart = a.furthest(-nearest) - on_b;
        let length = nearest.length();
        let proof = nearest.dot(apart) / length;
        if proof > proven.0 {
            proven = (proof, nearest * (1.0 / length));
        }
        // No direction can do better than the nearest point we have.
        if least < f32::MAX && length - proven.0 <= 1e-6 + length * 1e-6 {
            break;
        }
        if simplex.corners[..simplex.count].iter().any(|corner| corner.apart == apart) {
            break;
        }
        let before = simplex;
        simplex.corners[simplex.count] = Corner { apart, on_b };
        simplex.count += 1;
        if !simplex.reduce() {
            break;
        }
        let next = simplex.mix(|corner| corner.apart);
        let far = next.length_squared();
        if far >= least {
            simplex = before; // Rounding errors are all that is left.
            break;
        }
        (nearest, least) = (next, far);
        if least < 1e-12 {
            break;
        }
    }
    let (distance, normal) = proven;
    if distance <= 1e-6 {
        let depth = normal.dot(whole_a.furthest(-normal) - whole_b.furthest(normal));
        return overlap(whole_a, whole_b, rounding, (depth, normal));
    }
    let point = simplex.mix(|corner| corner.on_b) + normal * b.form.rounding;
    Gap { distance: distance - rounding, normal, point }
}

/// The hard middles overlap. Finds the shortest way out: past a face of either, or past two edges that
/// cross. `known` is a direction that was tried already, and how far apart they are that way.
fn overlap(a: &Placed, b: &Placed, rounding: f32, known: (f32, Vec3)) -> Gap {
    let mut best = (-known.0, known.1.direction_or(Vec3::Y));
    let mut consider = |normal: Vec3| {
        let depth = b.furthest(normal).dot(normal) - a.furthest(-normal).dot(normal);
        if depth < best.0 {
            best = (depth, normal);
        }
    };
    let apart = a.at - b.at;
    b.form.core.ways_out(b.turn.inverse().turn(apart), |way| consider(b.turn.turn(way)));
    if !matches!(a.form.core, Core::Line(_)) {
        a.form.core.ways_out(a.turn.inverse().turn(-apart), |way| consider(-a.turn.turn(way)));
    }
    for one in a.form.core.edges() {
        for two in b.form.core.edges() {
            if let Some(normal) = a.turn.turn(*one).cross(b.turn.turn(*two)).direction() {
                consider(normal);
                consider(-normal);
            }
        }
    }
    let (depth, normal) = best;
    let depth = depth.max(0.0);
    let point = a.furthest(-normal) + normal * (depth + b.form.rounding);
    Gap { distance: -depth - rounding, normal, point }
}

/// Closer than this to the wanted distance counts as there.
const CLOSE: f32 = 1e-4;

/// Moves `a` along `way` until it is `margin` away from `b`. `None` if it never gets that close, or if it is
/// already that close and moving away.
pub fn sweep(a: &Placed, b: &Placed, way: Vec3, margin: f32) -> Option<Touch> {
    let length = way.length();
    if length <= 0.0 {
        return None;
    }
    let mut part = 0.0;
    for _ in 0..32 {
        let gap = gap(&a.moved(way * part), b);
        let nearing = -way.dot(gap.normal);
        // A plane with this normal lies between them. Moving along it or away from it never gets closer.
        if nearing <= length * 1e-4 {
            return None;
        }
        let left = gap.distance - margin;
        if left <= CLOSE {
            return Some(Touch { part, normal: gap.normal, point: gap.point });
        }
        // A hair short, because the direction between surfaces that just touch is anyone's guess.
        part += (left - CLOSE * 0.5) / nearing;
        if part > 1.0 {
            return None;
        }
    }
    // Grazing a curve. It is close enough to count, and stopping early is safe.
    let gap = gap(&a.moved(way * part), b);
    Some(Touch { part, normal: gap.normal, point: gap.point })
}

/// A sweep for questions, where starting inside something counts as meeting it at once.
pub(crate) fn arrive(a: &Placed, b: &Placed, way: Vec3) -> Option<Touch> {
    let start = gap(a, b);
    if start.distance <= 0.0 {
        return Some(Touch { part: 0.0, normal: start.normal, point: start.point });
    }
    sweep(a, b, way, 0.0)
}

/// A ray against a shape, exact for all of them. Starting inside counts as a hit at once.
pub(crate) fn ray(from: Vec3, b: &Placed, way: Vec3) -> Option<Touch> {
    let back = b.turn.inverse();
    let mut span =
        Span { start: back.turn(from - b.at), way: back.turn(way), enter: 0.0, leave: 1.0, side: None };
    let radius = b.form.rounding;
    match b.form.core {
        Core::Line(half) => {
            // A capsule is two balls and the tube between them. The first of the three counts.
            let ends = if half > 0.0 { &[-1.0, 1.0][..] } else { &[0.0] };
            let balls = ends.iter().filter_map(|end| span.ball(Vec3::new(0.0, half * end, 0.0), radius));
            let tube = (half > 0.0).then(|| {
                let mut tube = span;
                (tube.between(Vec3::Y, half) && tube.tube(radius)).then_some(tube)
            });
            span = balls.chain(tube.flatten()).min_by(|a, b| a.enter.total_cmp(&b.enter))?;
        }
        Core::Box(half) => {
            let inside = span.between(Vec3::X, half.x) && span.between(Vec3::Y, half.y);
            (inside && span.between(Vec3::Z, half.z)).then_some(())?;
        }
        Core::Cylinder { radius, half } => {
            (span.between(Vec3::Y, half) && span.tube(radius)).then_some(())?;
        }
        Core::Wedge(half) => {
            let slope = Vec3::new(0.0, half.z, half.y).direction_or(Vec3::Y);
            let inside = span.between(Vec3::X, half.x) && span.below(-Vec3::Y, half.y);
            (inside && span.below(-Vec3::Z, half.z) && span.below(slope, 0.0)).then_some(())?;
        }
    }
    let normal = span.side.map_or_else(|| -way.direction_or(Vec3::Y), |side| b.turn.turn(side));
    Some(Touch { part: span.enter, normal, point: from + way * span.enter })
}

/// The part of a line that is inside a shape, in the axes of that shape.
#[derive(Clone, Copy)]
struct Span {
    start: Vec3,
    way: Vec3,
    enter: f32,
    leave: f32,
    /// The direction out of the surface where it enters. `None` if it starts inside.
    side: Option<Vec3>,
}

impl Span {
    /// Keeps what is below a plane. False if nothing is left.
    fn below(&mut self, normal: Vec3, height: f32) -> bool {
        let (above, climb) = (self.start.dot(normal) - height, self.way.dot(normal));
        if climb.abs() < 1e-12 {
            return above <= 0.0;
        }
        let at = -above / climb;
        if climb > 0.0 {
            self.leave = self.leave.min(at);
        } else if at > self.enter {
            (self.enter, self.side) = (at, Some(normal));
        }
        self.enter <= self.leave
    }

    fn between(&mut self, axis: Vec3, half: f32) -> bool {
        self.below(axis, half) && self.below(-axis, half)
    }

    /// Keeps what is within `radius` of a point.
    fn ball(mut self, middle: Vec3, radius: f32) -> Option<Self> {
        let start = self.start - middle;
        self.round(start, self.way, radius).then_some(self)
    }

    /// Keeps what is within `radius` of the upright axis.
    fn tube(&mut self, radius: f32) -> bool {
        let flat = |v: Vec3| Vec3::new(v.x, 0.0, v.z);
        self.round(flat(self.start), flat(self.way), radius)
    }

    fn round(&mut self, start: Vec3, way: Vec3, radius: f32) -> bool {
        let fast = way.length_squared();
        if fast < 1e-24 {
            return start.length_squared() <= radius * radius;
        }
        // From the point nearest to the axis, which loses far less to rounding than from the start.
        let middle = -start.dot(way) / fast;
        let nearest = start + way * middle;
        let room = radius * radius - nearest.length_squared();
        if room < 0.0 {
            return false;
        }
        let half = (room / fast).sqrt();
        if middle - half > self.enter {
            self.enter = middle - half;
            self.side = (nearest - way * half).direction();
        }
        self.leave = self.leave.min(middle + half);
        self.enter <= self.leave
    }
}
