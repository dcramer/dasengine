use das_entity::component;
use das_math::{Quat, Vec3};

component! {
    /// Something that others bump into, stand on or hit.
    pub struct Collider: nearby {
        /// Width, height and depth of the whole, in metres.
        size: Vec3 = Vec3::new(1.0, 1.0, 1.0),
        /// From the entity's spot to the middle of the shape.
        middle: Vec3 = Vec3::ZERO,
        /// One of [`form`].
        form: u32 = form::BOX,
        /// What it is, as one or more of [`layer`]. Questions say which layers they are about.
        layers: u32 = layer::SOLID,
    }
}

component! {
    /// One of many solid shapes that a place is made of, such as the hull of a ship. A list that belongs to the place,
    /// for what would be too many entities. Not sent: both sides work it out from what they know.
    pub struct Solid {
        size: Vec3 = Vec3::new(1.0, 1.0, 1.0),
        /// Where its middle is, along the axes of the place.
        middle: Vec3 = Vec3::ZERO,
        turn: Quat = Quat::NONE,
        /// One of [`form`].
        form: u32 = form::BOX,
        layers: u32 = layer::SOLID,
    }
}

/// The shapes a [`Collider`] can have.
pub mod form {
    pub const BOX: u32 = 0;
    /// As wide as `size.x`.
    pub const BALL: u32 = 1;
    /// Upright, as wide as `size.x` and as high as `size.y`.
    pub const CAPSULE: u32 = 2;
    /// Upright, as wide as `size.x` and as high as `size.y`.
    pub const CYLINDER: u32 = 3;
    /// A ramp that rises towards the front (`-Z`), from the floor to `size.y`.
    pub const WEDGE: u32 = 4;
}

/// What a collider is. A game can use the bits from 8 upwards for its own kinds.
pub mod layer {
    /// Ground and walls: nothing passes.
    pub const SOLID: u32 = 1;
    /// People and creatures.
    pub const BODY: u32 = 2;
    /// An area that notices who is inside, but stops nobody.
    pub const AREA: u32 = 4;
    /// A solid thing that gives way to whoever comes. Together with [`SOLID`], so that it stops everything while it is
    /// shut. Paths lead through it.
    pub const DOOR: u32 = 8;
    pub const EVERYTHING: u32 = u32::MAX;
}

/// The hard middle of a shape. Its surface is `rounding` further out.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Core {
    /// An upright line of twice this length. A point if it is 0.
    Line(f32),
    /// Half its width, height and depth.
    Box(Vec3),
    Cylinder {
        radius: f32,
        half: f32,
    },
    /// Half its width, height and depth.
    Wedge(Vec3),
}

/// The shape of a body, around its middle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Form {
    pub(crate) core: Core,
    pub(crate) rounding: f32,
}

/// Thinner than this is not solid enough to be found reliably.
const THINNEST: f32 = 1e-4;
/// Nothing larger is one shape.
const LARGEST: f32 = 1e6;

impl Form {
    /// For rays.
    pub const POINT: Self = Self { core: Core::Line(0.0), rounding: 0.0 };

    pub fn ball(radius: f32) -> Self {
        Self { core: Core::Line(0.0), rounding: within(radius, THINNEST) }
    }

    /// Upright, and `height` from end to end.
    pub fn capsule(radius: f32, height: f32) -> Self {
        let radius = within(radius, THINNEST);
        Self { core: Core::Line(within(height / 2.0 - radius, 0.0)), rounding: radius }
    }

    pub fn block(size: Vec3) -> Self {
        Self { core: Core::Box(half(size)), rounding: 0.0 }
    }

    pub fn of(collider: &Collider) -> Self {
        let size = collider.size;
        match collider.form {
            form::BALL => Self::ball(size.x / 2.0),
            form::CAPSULE => Self::capsule(size.x / 2.0, size.y),
            form::CYLINDER => {
                let half = half(size);
                Self { core: Core::Cylinder { radius: half.x, half: half.y }, rounding: 0.0 }
            }
            form::WEDGE => Self { core: Core::Wedge(half(size)), rounding: 0.0 },
            _ => Self::block(size),
        }
    }

    /// The radius of a shape that can roll. 0 for all others.
    pub fn roundness(&self) -> f32 {
        match self.core {
            Core::Cylinder { radius, .. } => radius,
            _ => self.rounding,
        }
    }

    /// Half the size of a box that holds it whichever way it is turned.
    pub fn reach(&self) -> f32 {
        self.rounding + self.core.reach()
    }
}

/// From `least` to the largest. What is not a number becomes the least.
fn within(x: f32, least: f32) -> f32 {
    if x > least { x.min(LARGEST) } else { least }
}

fn half(size: Vec3) -> Vec3 {
    let part = |x: f32| within((x * 0.5).abs(), THINNEST);
    Vec3::new(part(size.x), part(size.y), part(size.z))
}

impl Core {
    pub fn reach(&self) -> f32 {
        match *self {
            Self::Line(half) => half,
            Self::Box(half) | Self::Wedge(half) => half.length(),
            Self::Cylinder { radius, half } => (radius * radius + half * half).sqrt(),
        }
    }

    /// The point furthest along `d`.
    pub fn furthest(&self, d: Vec3) -> Vec3 {
        let corner = |half: Vec3| Vec3::new(half.x.copysign(d.x), half.y.copysign(d.y), half.z.copysign(d.z));
        match *self {
            Self::Line(half) => Vec3::new(0.0, half.copysign(d.y), 0.0),
            Self::Box(half) => corner(half),
            Self::Cylinder { radius, half } => {
                let side = Vec3::new(d.x, 0.0, d.z).direction_or(Vec3::ZERO) * radius;
                Vec3::new(side.x, half.copysign(d.y), side.z)
            }
            Self::Wedge(half) => {
                let low = Vec3::new(half.x.copysign(d.x), -half.y, half.z.copysign(d.z));
                let high = Vec3::new(half.x.copysign(d.x), half.y, -half.z);
                if low.dot(d) >= high.dot(d) { low } else { high }
            }
        }
    }

    /// The directions of its straight edges. The slope of a wedge is left out, which only makes the way out
    /// a little longer.
    pub fn edges(&self) -> &'static [Vec3] {
        match self {
            Self::Line(0.0) => &[],
            Self::Line(_) | Self::Cylinder { .. } => &[Vec3::Y],
            Self::Box(_) | Self::Wedge(_) => &[Vec3::X, Vec3::Y, Vec3::Z],
        }
    }

    /// Calls `visit` with each direction in which something inside could be pushed out.
    pub fn ways_out(&self, towards: Vec3, mut visit: impl FnMut(Vec3)) {
        match *self {
            Self::Line(_) => visit(Vec3::new(towards.x, 0.0, towards.z).direction_or(Vec3::X)),
            Self::Box(_) => {
                for axis in [Vec3::X, Vec3::Y, Vec3::Z] {
                    visit(axis);
                    visit(-axis);
                }
            }
            Self::Cylinder { .. } => {
                visit(Vec3::Y);
                visit(-Vec3::Y);
                visit(Vec3::new(towards.x, 0.0, towards.z).direction_or(Vec3::X));
            }
            Self::Wedge(half) => {
                for way in [Vec3::X, -Vec3::X, -Vec3::Y, -Vec3::Z] {
                    visit(way);
                }
                visit(Vec3::new(0.0, half.z, half.y).direction_or(Vec3::Y));
            }
        }
    }
}
