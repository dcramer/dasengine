//! Things that players build from parts: ships, bases and everything that breaks into pieces.
//!
//! A machine is one entity, with its parts in a list. Parts sit in cells, any number of cells large, turned one of 24
//! ways. Each kind of part is an entity with a [`PartKind`], which every player knows, so changing a number on a
//! running server changes every such part at once. Working parts such as doors and turrets are entities of their own
//! inside the machine, tied to a part with [`PartOf`].
//!
//! In each tick:
//! 1. Both sides call [`prepare`] first. It works out what the machine is made of: its hull, mass and balance.
//! 2. The server may [`build`], [`remove`] and [`harm`]. What no longer hangs together becomes machines of its own,
//!    with whoever stood on it.
//! 3. The server calls [`work_arms`] if there are pistons or rotors. See [`ArmKind`].
//! 4. Both sides call [`blow`] if there is [`Air`] or something with wheels. See [`WheelKind`]. The browser does so in `Game::guess`.
//! 5. The server calls `das_forces::step`, which moves each machine as one thing.

mod air;
mod arms;
mod build;
mod built;
mod doors;
mod plan;
mod split;
mod turns;
mod wheels;

pub use air::{Air, WingKind, air_on, blow, density, in_air};
pub use arms::{Arm, ArmEnd, ArmKind, arm_of, ends_of, extend, reach_of, send, whole, work_arms};
pub use build::{Target, Why, blast, build, can_build, crash, found, harm, look_at, remove};
pub use built::{Block, Built, Machines, SIDE, prepare};
pub use doors::{DoorKind, open_door};
pub use plan::Plan;
pub use turns::{TURNS, turn, turned_size};
pub use wheels::{Steering, Wheel, WheelKind, wheels_of};

use das_entity::{Entity, World, component};
use das_math::Vec3;
use das_place::Spot;

component! {
    /// One kind of part. Give it `Everywhere` from das_net as well, so that every player knows it.
    pub struct PartKind: nearby {
        /// What a [`Part`] calls it. From 1.
        number: u32 = 0,
        kilograms: f32 = 50.0,
        /// How much harm it takes before it is gone.
        strength: f32 = 100.0,
        /// One of `das_physics::form`, or [`HOLLOW`] if people walk through it.
        form: u32 = das_physics::form::BOX,
        /// Its size in cells, along its own axes.
        wide: u16 = 1,
        high: u16 = 1,
        deep: u16 = 1,
        /// Which of its sides hold on to other parts. One or more of [`side`].
        joins: u16 = side::ALL,
    }

    /// Something built from parts. It is a place, so people can be inside.
    pub struct Machine: nearby {
        /// Metres along the side of one cell.
        cell: f32 = 0.5,
        /// The id for the next part. Ids are never used again.
        next: u32 = 1,
        /// What is not held by an anchored part falls down. Without this it floats free.
        anchored: bool = false,
        spare_a: bool = false,
        spare_b: u16 = 0,
    }

    /// One part of a machine. A list that belongs to it.
    pub struct Part: nearby {
        id: u32 = 0,
        kind: u16 = 0,
        /// The lowest cell that it fills, along the axes of the machine.
        x: i16 = 0,
        y: i16 = 0,
        z: i16 = 0,
        /// How much of its strength is gone, from 0 to 65,535.
        harm: u16 = 0,
        /// One of the 24 ways it can be turned. See [`turn`].
        turn: u8 = 0,
        /// Which colour. What that means is the game's business.
        color: u8 = 0,
        /// Holds on to the ground around an anchored machine.
        anchor: bool = false,
        /// A door that is open, so nothing holds people or air back. See [`open_door`].
        open: bool = false,
        spare_b: u16 = 0,
    }

    /// Ties something inside a machine to one of its parts: a door, a turret, a lamp. It ends when the part does.
    pub struct PartOf: nearby {
        part: u32 = 0,
    }
}

/// The form of a part that takes up its cells but stops nobody.
pub const HOLLOW: u32 = 100;

/// The sides of a part, along its own axes.
pub mod side {
    pub const RIGHT: u16 = 1;
    pub const LEFT: u16 = 2;
    pub const TOP: u16 = 4;
    pub const BOTTOM: u16 = 8;
    pub const BACK: u16 = 16;
    pub const FRONT: u16 = 32;
    pub const ALL: u16 = 63;
}

/// Told when a part is gone because it took too much harm.
#[derive(Clone, Copy, Debug)]
pub struct Broken {
    pub machine: Entity,
    pub part: Part,
    /// Where its middle was, in the place that the machine is in, and how fast that moved.
    pub spot: Spot,
    pub speed: Vec3,
}

/// Told when something came loose from a machine.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CameLoose {
    pub from: Entity,
    /// The new machine.
    pub piece: Entity,
    pub parts: u32,
}

/// Call once where the game registers its components.
pub fn register(world: &mut World) {
    world.register::<PartKind>();
    world.register::<DoorKind>();
    world.register::<Machine>();
    world.register::<PartOf>();
    world.register::<ArmKind>();
    world.register::<Arm>();
    world.register::<Air>();
    world.register::<WingKind>();
    world.register::<WheelKind>();
    world.register::<Steering>();
    world.register::<ArmEnd>();
    world.register_list::<Part>();
    world.register::<das_place::Extent>();
    world.register_derived::<Machines>();
}

impl Part {
    pub fn at(&self) -> [i32; 3] {
        [self.x.into(), self.y.into(), self.z.into()]
    }

    /// From 0 for untouched to 1.
    pub fn worn(&self) -> f32 {
        f32::from(self.harm) / 65_535.0
    }
}
