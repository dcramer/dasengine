use crate::{DVec3, Vec3, acos, sin, sin_cos};
use std::ops::Mul;

/// A rotation. `a * b` turns by `b` first, then by `a`.
#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
pub struct Quat {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub w: f32,
}

impl Default for Quat {
    fn default() -> Self {
        Self::NONE
    }
}

impl Quat {
    /// No rotation at all.
    pub const NONE: Self = Self { x: 0.0, y: 0.0, z: 0.0, w: 1.0 };

    /// `axis` has length 1. The angle is in radians.
    pub fn around(axis: Vec3, angle: f32) -> Self {
        let (sin, cos) = sin_cos(angle * 0.5);
        Self { x: axis.x * sin, y: axis.y * sin, z: axis.z * sin, w: cos }
    }

    /// The shortest turn that takes one direction to another. Both have length 1.
    pub fn between(from: Vec3, to: Vec3) -> Self {
        // For nearly opposite directions, `1 + dot` would lose most of its digits. The same number
        // worked out from their sum does not.
        let sum = from + to;
        let w = sum.length_squared() * 0.5;
        if w < 1e-9 {
            // Exactly opposite: any axis at a right angle will do.
            let axis = if from.x.abs() < 0.8 { from.cross(Vec3::X) } else { from.cross(Vec3::Y) };
            return Self::around(axis.direction_or(Vec3::Y), std::f32::consts::PI);
        }
        let axis = from.cross(to);
        Self { x: axis.x, y: axis.y, z: axis.z, w }.normalized()
    }

    /// Faces `forward` with its top towards `up`. Forward is `-Z`, as for a camera.
    pub fn facing(forward: Vec3, up: Vec3) -> Self {
        let back = (-forward).direction_or(Vec3::Z);
        let right = up.cross(back).direction_or_else(|| Vec3::X.cross(back).direction_or(Vec3::Y));
        let top = back.cross(right);
        Self::from_axes(right, top, back)
    }

    /// From three directions at right angles, each with length 1.
    pub fn from_axes(x: Vec3, y: Vec3, z: Vec3) -> Self {
        let trace = x.x + y.y + z.z;
        let q = if trace > 0.0 {
            let s = (trace + 1.0).sqrt() * 2.0;
            Self { x: (y.z - z.y) / s, y: (z.x - x.z) / s, z: (x.y - y.x) / s, w: s * 0.25 }
        } else if x.x > y.y && x.x > z.z {
            let s = (1.0 + x.x - y.y - z.z).sqrt() * 2.0;
            Self { x: s * 0.25, y: (y.x + x.y) / s, z: (z.x + x.z) / s, w: (y.z - z.y) / s }
        } else if y.y > z.z {
            let s = (1.0 + y.y - x.x - z.z).sqrt() * 2.0;
            Self { x: (y.x + x.y) / s, y: s * 0.25, z: (z.y + y.z) / s, w: (z.x - x.z) / s }
        } else {
            let s = (1.0 + z.z - x.x - y.y).sqrt() * 2.0;
            Self { x: (z.x + x.z) / s, y: (z.y + y.z) / s, z: s * 0.25, w: (x.y - y.x) / s }
        };
        q.normalized()
    }

    pub fn dot(self, o: Self) -> f32 {
        self.x * o.x + self.y * o.y + self.z * o.z + self.w * o.w
    }

    /// Rotations drift from length 1 as they are multiplied. This puts them back.
    pub fn normalized(self) -> Self {
        let length = self.dot(self).sqrt();
        if length > 1e-12 && length.is_finite() {
            let s = 1.0 / length;
            Self { x: self.x * s, y: self.y * s, z: self.z * s, w: self.w * s }
        } else {
            Self::NONE
        }
    }

    /// The same turn, backwards.
    pub fn inverse(self) -> Self {
        Self { x: -self.x, y: -self.y, z: -self.z, w: self.w }
    }

    pub fn turn(self, v: Vec3) -> Vec3 {
        let q = Vec3::new(self.x, self.y, self.z);
        let t = q.cross(v) * 2.0;
        v + t * self.w + q.cross(t)
    }

    /// For positions. Works in 64 bits, and corrects for the rotation's own rounding.
    pub fn turn_wide(self, v: DVec3) -> DVec3 {
        let q = DVec3::new(f64::from(self.x), f64::from(self.y), f64::from(self.z));
        let w = f64::from(self.w);
        let s = 2.0 / (q.dot(q) + w * w);
        let t = q.cross(v) * s;
        v + t * w + q.cross(t)
    }

    pub fn right(self) -> Vec3 {
        self.turn(Vec3::X)
    }

    pub fn up(self) -> Vec3 {
        self.turn(Vec3::Y)
    }

    pub fn forward(self) -> Vec3 {
        self.turn(-Vec3::Z)
    }

    /// Part of the way to another rotation, along the shortest path and at an even speed.
    pub fn blend(self, other: Self, amount: f32) -> Self {
        let mut dot = self.dot(other);
        let mut to = other;
        if dot < 0.0 {
            dot = -dot;
            to = Self { x: -to.x, y: -to.y, z: -to.z, w: -to.w };
        }
        let (a, b) = if dot > 0.9995 {
            (1.0 - amount, amount)
        } else {
            let angle = acos(dot);
            let s = 1.0 / sin(angle);
            (sin(angle * (1.0 - amount)) * s, sin(angle * amount) * s)
        };
        Self {
            x: self.x * a + to.x * b,
            y: self.y * a + to.y * b,
            z: self.z * a + to.z * b,
            w: self.w * a + to.w * b,
        }
        .normalized()
    }

    /// The angle between two rotations, in radians.
    pub fn angle_to(self, other: Self) -> f32 {
        2.0 * acos(self.dot(other).abs().min(1.0))
    }

    /// Turn at `spin` (an axis times radians a second) for a time.
    pub fn spun(self, spin: Vec3, seconds: f32) -> Self {
        let angle = spin.length() * seconds;
        match spin.direction() {
            Some(axis) => (Self::around(axis, angle) * self).normalized(),
            None => self,
        }
    }

    pub fn to_array(self) -> [f32; 4] {
        [self.x, self.y, self.z, self.w]
    }
}

impl Mul for Quat {
    type Output = Self;
    fn mul(self, o: Self) -> Self {
        Self {
            x: self.w * o.x + self.x * o.w + self.y * o.z - self.z * o.y,
            y: self.w * o.y - self.x * o.z + self.y * o.w + self.z * o.x,
            z: self.w * o.z + self.x * o.y - self.y * o.x + self.z * o.w,
            w: self.w * o.w - self.x * o.x - self.y * o.y - self.z * o.z,
        }
    }
}

impl Vec3 {
    fn direction_or_else(self, fallback: impl FnOnce() -> Self) -> Self {
        self.direction().unwrap_or_else(fallback)
    }
}
