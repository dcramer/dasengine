//! Where two shapes touch. One point is enough to know that they do, but not to rest on each other.
//!
//! Takes the flat side of each that faces the other, and cuts one to the outline of the other.

use crate::{
    Placed,
    collider::Core,
    gap::{Gap, gap},
};
use das_math::{Vec3, cos, sin};

/// Up to four points that hold one shape on another.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Patch {
    /// From `b` towards `a`.
    pub normal: Vec3,
    points: [(Vec3, f32); 4],
    count: usize,
}

impl Patch {
    /// Each point halfway between the surfaces, and how far apart they are there. Negative if they overlap.
    pub fn points(&self) -> &[(Vec3, f32)] {
        &self.points[..self.count]
    }

    /// The same, seen from the other side.
    pub fn flipped(self) -> Self {
        Self { normal: -self.normal, ..self }
    }

    /// One point halfway between two surfaces that are `apart` metres from each other.
    pub(crate) fn point(normal: Vec3, at: Vec3, apart: f32) -> Self {
        let mut points = [(Vec3::ZERO, 0.0); 4];
        points[0] = (at, apart);
        Self { normal, points, count: 1 }
    }

    /// The one point where a corner or two edges meet.
    fn one(a: &Placed, b: &Placed, gap: Gap) -> Self {
        let mut gap = gap;
        // When the hard middles overlap, the way out is known, but not where. Just apart, both are.
        if gap.distance <= 1e-6 - a.form.rounding - b.form.rounding {
            // Rounding can hide a very small distance, so it tries a little more.
            for apart in [0.001, 0.004, 0.016] {
                let freed = Placed { at: a.at + gap.normal * (apart - gap.distance), ..*a };
                let now = crate::gap(&freed, b);
                gap.point = now.point;
                if now.distance > apart * 0.5 {
                    break;
                }
            }
        }
        let mut points = [(Vec3::ZERO, 0.0); 4];
        points[0] = (gap.point + gap.normal * (gap.distance / 2.0), gap.distance);
        Self { normal: gap.normal, points, count: 1 }
    }
}

/// A flat side, an edge or a corner. Its points go around it, seen from outside to the left.
#[derive(Clone, Copy)]
struct Side {
    points: [Vec3; 8],
    count: usize,
    normal: Vec3,
}

impl Side {
    fn of(points: &[Vec3], normal: Vec3) -> Self {
        let mut all = [Vec3::ZERO; 8];
        all[..points.len()].copy_from_slice(points);
        Self { points: all, count: points.len(), normal }
    }

    /// The four corners of a flat side, from its middle and half its width and height.
    fn flat(middle: Vec3, right: Vec3, up: Vec3, normal: Vec3) -> Self {
        let corners = [middle - right - up, middle + right - up, middle + right + up, middle - right + up];
        // To the left, seen from outside.
        if right.cross(up).dot(normal) >= 0.0 {
            Self::of(&corners, normal)
        } else {
            Self::of(&[corners[3], corners[2], corners[1], corners[0]], normal)
        }
    }

    fn slice(&self) -> &[Vec3] {
        &self.points[..self.count]
    }
}

impl Core {
    /// The side that faces a direction most.
    fn side(&self, d: Vec3) -> Side {
        let (x, y, z) = (Vec3::X, Vec3::Y, Vec3::Z);
        match *self {
            Self::Line(half) if half > 0.0 && d.y.abs() < 0.5 => {
                Side::of(&[y * -half, y * half], Vec3::new(d.x, 0.0, d.z).direction_or(x))
            }
            Self::Line(_) => Side::of(&[self.furthest(d)], d),
            Self::Box(half) => {
                let a = d.abs();
                if a.y >= a.x && a.y >= a.z {
                    let out = y * 1.0_f32.copysign(d.y);
                    Side::flat(out * half.y, x * half.x, z * half.z, out)
                } else if a.x >= a.z {
                    let out = x * 1.0_f32.copysign(d.x);
                    Side::flat(out * half.x, y * half.y, z * half.z, out)
                } else {
                    let out = z * 1.0_f32.copysign(d.z);
                    Side::flat(out * half.z, x * half.x, y * half.y, out)
                }
            }
            Self::Cylinder { radius, half } => {
                if d.y.abs() < 0.7 {
                    let out = Vec3::new(d.x, 0.0, d.z).direction_or(x);
                    return Side::of(&[out * radius - y * half, out * radius + y * half], out);
                }
                let up = 1.0_f32.copysign(d.y);
                let mut points = [Vec3::ZERO; 8];
                for (i, point) in points.iter_mut().enumerate() {
                    let angle = -up * i as f32 * std::f32::consts::FRAC_PI_4;
                    *point = Vec3::new(cos(angle) * radius, up * half, sin(angle) * radius);
                }
                Side { points, count: 8, normal: y * up }
            }
            Self::Wedge(half) => {
                let slope = Vec3::new(0.0, half.z, half.y).direction_or(y);
                let ways = [-y, -z, slope, x, -x];
                let most = |best: usize, i: usize| if ways[i].dot(d) > ways[best].dot(d) { i } else { best };
                match (1..5).fold(0, most) {
                    0 => Side::flat(y * -half.y, x * half.x, z * half.z, -y),
                    1 => Side::flat(z * -half.z, x * half.x, y * half.y, -z),
                    2 => Side::flat(Vec3::ZERO, x * half.x, Vec3::new(0.0, half.y, -half.z), slope),
                    side => {
                        let out = if side == 3 { half.x } else { -half.x };
                        let corner = |up: f32, back: f32| Vec3::new(out, up * half.y, back * half.z);
                        let points = [corner(-1.0, 1.0), corner(-1.0, -1.0), corner(1.0, -1.0)];
                        if side == 3 {
                            Side::of(&points, x)
                        } else {
                            Side::of(&[points[2], points[1], points[0]], -x)
                        }
                    }
                }
            }
        }
    }
}

impl Placed {
    fn side(&self, way: Vec3) -> Side {
        let mut side = self.form.core.side(self.turn.inverse().turn(way));
        for point in &mut side.points[..side.count] {
            *point = self.at + self.turn.turn(*point);
        }
        side.normal = self.turn.turn(side.normal);
        side
    }
}

/// Less in line than this with the way out, a flat side is not what touches. About 14 degrees.
const FLAT: f32 = 0.97;

/// Where two shapes touch or are within `margin` of each other. `None` if they are further apart.
pub fn patch(a: &Placed, b: &Placed, margin: f32) -> Option<Patch> {
    let gap = gap(a, b);
    if gap.distance > margin || !gap.distance.is_finite() {
        return None;
    }
    let (mine, theirs) = (a.side(-gap.normal), b.side(gap.normal));
    let flat = |side: &Side, way: Vec3| if side.count >= 3 { side.normal.dot(way) } else { -1.0 };
    let (flat_a, flat_b) = (flat(&mine, -gap.normal), flat(&theirs, gap.normal));
    #[cfg(fault = "things_rest_on_one_point")]
    let flat_a = flat_a.min(0.0) + flat_b.min(0.0) - 1.0;
    #[cfg(fault = "things_rest_on_one_point")]
    let flat_b = flat_a;
    if flat_a.max(flat_b) < FLAT {
        return Some(Patch::one(a, b, gap));
    }
    // The same one of the two as long as it hardly matters, or the points would jump about.
    let b_is_base = flat_b >= flat_a - 0.01;
    let (base, other, base_round, other_round) = if b_is_base {
        (theirs, mine, b.form.rounding, a.form.rounding)
    } else {
        (mine, theirs, a.form.rounding, b.form.rounding)
    };
    let mut points = [Vec3::ZERO; 16];
    points[..other.count].copy_from_slice(other.slice());
    let mut count = other.count;
    for i in 0..base.count {
        let (from, to) = (base.points[i], base.points[(i + 1) % base.count]);
        // Out of the side, along its own plane.
        let out = (to - from).cross(base.normal).direction_or(Vec3::ZERO);
        count = cut(&mut points, count, from, out);
    }
    let mut found = [(Vec3::ZERO, 0.0); 16];
    let mut kept = 0;
    for point in &points[..count] {
        let apart = (*point - base.points[0]).dot(base.normal) - base_round - other_round;
        if apart <= margin {
            found[kept] = (*point - base.normal * (other_round + apart / 2.0), apart);
            kept += 1;
        }
    }
    let one = |gap| Patch::one(a, b, gap);
    if kept == 0 {
        return Some(one(gap));
    }
    // A round side is only an outline of eight points, and a tilted one may be cut off. The closest point counts.
    let least = found[..kept].iter().map(|(_, apart)| *apart).fold(f32::MAX, f32::min);
    if least > gap.distance + 0.004 && kept < found.len() {
        found[kept] = one(gap).points[0];
        kept += 1;
    }
    let normal = if b_is_base { base.normal } else { -base.normal };
    let (points, count) = best_four(&found[..kept], normal);
    Some(Patch { normal, points, count })
}

/// Cuts a shape along a line and keeps what is not beyond it. Returns how many points are left.
fn cut(points: &mut [Vec3; 16], count: usize, from: Vec3, out: Vec3) -> usize {
    let old = *points;
    let beyond = |point: Vec3| (point - from).dot(out);
    let mut kept = 0;
    let mut keep = |point: Vec3| {
        if kept < points.len() {
            points[kept] = point;
            kept += 1;
        }
    };
    // Two points are a line and not a loop.
    let pairs = if count == 2 { 1 } else { count };
    if count == 1 || count == 2 {
        if beyond(old[0]) <= 1e-5 {
            keep(old[0]);
        }
        if count == 1 {
            return kept;
        }
    }
    for i in 0..pairs {
        let (a, b) = (old[i], old[(i + 1) % count]);
        let (off_a, off_b) = (beyond(a), beyond(b));
        if off_a > 1e-5 && off_b < -1e-5 || off_a < -1e-5 && off_b > 1e-5 {
            keep(a.blend(b, off_a / (off_a - off_b)));
        }
        if off_b <= 1e-5 {
            keep(b);
        }
    }
    kept
}

/// The deepest, and then those that are widest apart.
fn best_four(found: &[(Vec3, f32)], normal: Vec3) -> ([(Vec3, f32); 4], usize) {
    let mut out = [(Vec3::ZERO, 0.0); 4];
    if found.len() <= 4 {
        out[..found.len()].copy_from_slice(found);
        return (out, found.len());
    }
    let pick = |worth: &dyn Fn(Vec3, f32) -> f32| {
        let better = |best: usize, i: usize| {
            if worth(found[i].0, found[i].1) > worth(found[best].0, found[best].1) { i } else { best }
        };
        (1..found.len()).fold(0, better)
    };
    // A little less deep but further out is just as good, and jumps about less.
    let first = pick(&|_, apart| -apart);
    let a = found[first].0;
    let second = pick(&|at, _| (at - a).length_squared());
    let b = found[second].0;
    let across = (b - a).cross(normal);
    let (third, fourth) = (pick(&|at, _| (at - a).dot(across)), pick(&|at, _| -(at - a).dot(across)));
    let mut count = 0;
    for i in [first, second, third, fourth] {
        if !out[..count].contains(&found[i]) {
            out[count] = found[i];
            count += 1;
        }
    }
    (out, count)
}
