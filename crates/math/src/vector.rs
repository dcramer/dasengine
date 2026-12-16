use std::ops::{Add, AddAssign, Div, Mul, Neg, Sub, SubAssign};

macro_rules! vector {
    ($(#[$note:meta])* $name:ident, $number:ident) => {
        $(#[$note])*
        #[derive(Clone, Copy, Debug, Default, PartialEq)]
        #[repr(C)]
        pub struct $name {
            pub x: $number,
            pub y: $number,
            pub z: $number,
        }

        impl $name {
            pub const ZERO: Self = Self::new(0.0, 0.0, 0.0);
            pub const X: Self = Self::new(1.0, 0.0, 0.0);
            pub const Y: Self = Self::new(0.0, 1.0, 0.0);
            pub const Z: Self = Self::new(0.0, 0.0, 1.0);

            pub const fn new(x: $number, y: $number, z: $number) -> Self {
                Self { x, y, z }
            }

            pub fn dot(self, other: Self) -> $number {
                self.x * other.x + self.y * other.y + self.z * other.z
            }

            pub fn cross(self, other: Self) -> Self {
                Self::new(
                    self.y * other.z - self.z * other.y,
                    self.z * other.x - self.x * other.z,
                    self.x * other.y - self.y * other.x,
                )
            }

            pub fn length_squared(self) -> $number {
                self.dot(self)
            }

            pub fn length(self) -> $number {
                self.dot(self).sqrt()
            }

            pub fn distance(self, other: Self) -> $number {
                (self - other).length()
            }

            /// The direction, with length 1. Gives `None` when there is no direction to speak of.
            pub fn direction(self) -> Option<Self> {
                let length = self.length();
                (length > 1e-12 && length.is_finite()).then(|| self * (1.0 / length))
            }

            pub fn direction_or(self, fallback: Self) -> Self {
                self.direction().unwrap_or(fallback)
            }

            pub fn blend(self, other: Self, amount: $number) -> Self {
                self + (other - self) * amount
            }

            /// The part of this vector that does not point along `normal`, which has length 1.
            pub fn along_plane(self, normal: Self) -> Self {
                self - normal * self.dot(normal)
            }

            pub fn shortened_to(self, limit: $number) -> Self {
                let length = self.length();
                if length > limit { self * (limit / length) } else { self }
            }

            pub fn min(self, other: Self) -> Self {
                Self::new(self.x.min(other.x), self.y.min(other.y), self.z.min(other.z))
            }

            pub fn max(self, other: Self) -> Self {
                Self::new(self.x.max(other.x), self.y.max(other.y), self.z.max(other.z))
            }

            /// Each part times the same part of the other, such as a colour in coloured light.
            pub fn each_times(self, other: Self) -> Self {
                Self::new(self.x * other.x, self.y * other.y, self.z * other.z)
            }

            pub fn abs(self) -> Self {
                Self::new(self.x.abs(), self.y.abs(), self.z.abs())
            }

            pub fn is_finite(self) -> bool {
                self.x.is_finite() && self.y.is_finite() && self.z.is_finite()
            }

            pub fn to_array(self) -> [$number; 3] {
                [self.x, self.y, self.z]
            }

            pub const fn from_array(v: [$number; 3]) -> Self {
                Self::new(v[0], v[1], v[2])
            }
        }

        impl Add for $name {
            type Output = Self;
            fn add(self, o: Self) -> Self {
                Self::new(self.x + o.x, self.y + o.y, self.z + o.z)
            }
        }
        impl Sub for $name {
            type Output = Self;
            fn sub(self, o: Self) -> Self {
                Self::new(self.x - o.x, self.y - o.y, self.z - o.z)
            }
        }
        impl Mul<$number> for $name {
            type Output = Self;
            fn mul(self, s: $number) -> Self {
                Self::new(self.x * s, self.y * s, self.z * s)
            }
        }
        /// Part by part, for scaling.
        impl Mul for $name {
            type Output = Self;
            fn mul(self, o: Self) -> Self {
                Self::new(self.x * o.x, self.y * o.y, self.z * o.z)
            }
        }
        impl Div<$number> for $name {
            type Output = Self;
            fn div(self, s: $number) -> Self {
                Self::new(self.x / s, self.y / s, self.z / s)
            }
        }
        impl Neg for $name {
            type Output = Self;
            fn neg(self) -> Self {
                Self::new(-self.x, -self.y, -self.z)
            }
        }
        impl AddAssign for $name {
            fn add_assign(&mut self, o: Self) {
                *self = *self + o;
            }
        }
        impl SubAssign for $name {
            fn sub_assign(&mut self, o: Self) {
                *self = *self - o;
            }
        }
    };
}

vector!(
    /// Three 32-bit numbers: directions, speeds, sizes and short distances.
    Vec3,
    f32
);
vector!(
    /// Three 64-bit numbers: positions. Exact to a fraction of a millimetre across a star system.
    DVec3,
    f64
);

impl Vec3 {
    pub fn wide(self) -> DVec3 {
        DVec3::new(f64::from(self.x), f64::from(self.y), f64::from(self.z))
    }
}

impl DVec3 {
    /// Only for short distances. Subtract two positions first, then narrow the result.
    pub fn narrow(self) -> Vec3 {
        Vec3::new(self.x as f32, self.y as f32, self.z as f32)
    }
}
