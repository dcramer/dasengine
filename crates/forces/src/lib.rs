//! Lets things fall, stack, roll, hang and be pushed.
//!
//! Give anything with a [`Collider`](das_physics::Collider) a [`Mass`] and call [`step`] once in every tick. What
//! has come to rest sleeps and costs next to nothing, until something touches it. A place can have a mass as well:
//! then everything solid inside is its hull, and it moves as one, with everyone aboard. [`Joint`]s hold two things
//! together.
//!
//! Runs on the server. Browsers are told where things are, and need only [`Mass`] and [`Joint`].
//!
//! The method is the one that Box2D and Box3D have published: a few small steps in each tick, contacts that give
//! a little, and forces that are remembered from one tick to the next. Those are part of the world, so a loaded
//! or rewound world goes on exactly as before.

mod cross;
mod float;
mod hold;
mod meet;
mod push;
mod solve;
mod step;

use das_entity::{Entity, World, component};
use das_math::{Quat, Vec3};

pub use push::{burst, push, speed_at, wake};
pub use step::{glide, step};

component! {
    /// Makes a collider move by itself.
    pub struct Mass: nearby {
        kilograms: f32 = 10.0,
        /// From the spot to where it balances, along its own axes. Worked out from the collider if it is zero.
        middle: Vec3 = Vec3::ZERO,
        /// How hard it is to turn around each of its own axes, in kilograms times square metres. Worked out from
        /// the collider if it is zero. A place needs it.
        inertia: Vec3 = Vec3::ZERO,
        /// 0 slides like wet ice, 0.6 is wood on wood, 1 is rubber.
        friction: f32 = 0.6,
        /// The part of its speed it keeps when it hits something, from 0 to 1.
        bounce: f32 = 0.05,
        /// The part of its speed that the air takes in a second.
        drag: f32 = 0.05,
        /// The part of gravity that it feels.
        weight: f32 = 1.0,
        /// No turning, only moving. For things that must stay upright.
        upright: bool = false,
        spare_a: bool = false,
        spare_b: u16 = 0,
        /// Cubic metres of water that it pushes away when all of it is under. Worked out if it is zero: all of a collider,
        /// or the walls of a ship and most of what is between them. Less than zero if it lets the water in.
        floats: f32 = 0.0,
    }

    /// How something with a mass is moving: the point where it balances. A place moves as its `Place` says, which is
    /// about its spot.
    pub struct Moving {
        /// Metres a second, along the axes of its place.
        velocity: Vec3 = Vec3::ZERO,
        /// An axis times radians a second.
        spin: Vec3 = Vec3::ZERO,
        /// Seconds since it last really moved. It sleeps after [`SLEEPS_AFTER`].
        still_for: f32 = 0.0,
        /// The tick in which it fell asleep.
        asleep_since: u32 = 0,
        /// For a place: what we wrote into it. If it is something else now, a rule has changed it.
        given: Vec3 = Vec3::ZERO,
        /// For a place: where it balanced then. Parts may have come or gone.
        balanced: Vec3 = Vec3::ZERO,
    }

    /// Something that drives itself, such as a ship. A game's rules set how hard. Whoever steers it can guess with
    /// [`glide`] where it will be.
    pub struct Driven: nearby predicted {
        /// In newtons, along its own axes, at the point where it balances. Works for as long as it is set.
        force: Vec3 = Vec3::ZERO,
        /// Newton metres around its own axes.
        twist: Vec3 = Vec3::ZERO,
        /// How the point where it balances moves. [`step`] writes this.
        velocity: Vec3 = Vec3::ZERO,
        /// It touches something, or hangs on something that does or that is no place, so a browser cannot know how it
        /// goes on. [`step`] writes this.
        held: bool = false,
        spare_a: bool = false,
        spare_b: u16 = 0,
    }

    /// A place that hangs on a [`Joint`] without driving itself, such as the head of a crane on a ship. [`step`] adds
    /// and removes it, so that a browser can guess with [`glide`] how all of them move together.
    pub struct Swung: nearby predicted {
        /// As in [`Driven`].
        velocity: Vec3 = Vec3::ZERO,
        held: u32 = 0,
    }

    /// What air, water or wheels do to something in this tick, in newtons and newton metres along its own axes. A rule writes it
    /// before [`step`] or [`glide`], on each side for itself.
    pub struct Blown {
        force: Vec3 = Vec3::ZERO,
        twist: Vec3 = Vec3::ZERO,
        /// It stands on something that is no contact, such as wheels, so it may fall asleep.
        stands: bool = false,
        spare_a: bool = false,
        spare_b: u16 = 0,
    }

    /// A force where something touches, kept for the next tick. A list that belongs to what is held.
    pub struct Grip {
        other: Entity = Entity::NONE,
        /// Where, along the axes of what is held.
        at: Vec3 = Vec3::ZERO,
        push: f32 = 0.0,
        slide: Vec3 = Vec3::ZERO,
        spare: f32 = 0.0,
    }

    /// Holds two things together. An entity of its own. A browser hears of it only if it has a `Spot` as well.
    pub struct Joint: nearby {
        a: Entity = Entity::NONE,
        /// None if `a` is held by the place it is in.
        b: Entity = Entity::NONE,
        /// Where it sits on each, along the axes of each, from the spot.
        at_a: Vec3 = Vec3::ZERO,
        at_b: Vec3 = Vec3::ZERO,
        /// How the joint is turned on each. Its axis is `X`.
        turn_a: Quat = Quat::NONE,
        turn_b: Quat = Quat::NONE,
        /// One of [`joint`].
        kind: u32 = joint::BALL,
        /// The least and the most, in radians for a hinge and in metres for a slider and a rope. Without a limit
        /// if `low` is not below `high`.
        low: f32 = 0.0,
        high: f32 = 0.0,
        /// A motor: how fast it wants to move, and the most force it has for that.
        speed: f32 = 0.0,
        power: f32 = 0.0,
        /// Breaks above this force, in newtons. 0 if it never does.
        breaks: f32 = 0.0,
        /// Swings a second of a spring, for a soft joint. 0 if it is stiff.
        soft: f32 = 0.0,
        /// So many metres around the joint the two do not touch each other. For a head that sits right on its base.
        clear: f32 = 0.0,
    }

    /// The forces in a joint, kept for the next tick.
    pub struct Strain {
        pull: Vec3 = Vec3::ZERO,
        twist: Vec3 = Vec3::ZERO,
        motor: f32 = 0.0,
        limit: f32 = 0.0,
    }
}

/// The kinds of [`Joint`].
pub mod joint {
    /// Turns every way around one point, as a shoulder does.
    pub const BALL: u32 = 0;
    /// Turns around one axis, as a door or a wheel does.
    pub const HINGE: u32 = 1;
    /// Holds both as one.
    pub const WELD: u32 = 2;
    /// Moves along one axis, as a drawer does.
    pub const SLIDER: u32 = 3;
    /// Never further apart than `high`.
    pub const ROPE: u32 = 4;
}

/// Told by [`step`] when a [`Joint`] has given way. The joint is gone by then.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Broke {
    pub joint: Entity,
    pub a: Entity,
    pub b: Entity,
}

/// Told by [`step`] when two things hit each other hard enough to hear.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bump {
    /// The one with a mass.
    pub who: Entity,
    pub other: Entity,
    /// Where, in the place of `who`.
    pub at: das_math::DVec3,
    /// Away from `other`.
    pub normal: Vec3,
    /// How fast they met, in metres a second.
    pub speed: f32,
    /// Kilograms times metres a second.
    pub impulse: f32,
}

/// Seconds without moving after which something sleeps.
pub const SLEEPS_AFTER: f32 = 0.5;

/// Call once where the game registers its components. The browser needs the same.
pub fn register(world: &mut World) {
    world.register::<Mass>();
    world.register::<Moving>();
    world.register::<Driven>();
    world.register::<Swung>();
    world.register::<Blown>();
    world.register::<Joint>();
    world.register::<Strain>();
    world.register_list::<Grip>();
    world.register::<das_place::Inside>();
}

impl Driven {
    pub fn drives(&self) -> bool {
        self.force != Vec3::ZERO || self.twist != Vec3::ZERO
    }
}

impl Moving {
    pub fn is_asleep(&self) -> bool {
        self.still_for >= SLEEPS_AFTER
    }
}
