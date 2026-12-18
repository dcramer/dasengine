//! Fire that spreads: with the wind, uphill, and for as long as something burns.
//!
//! A place is divided into cells, one metre wide. A cell that burns warms those around it, and once they are hot enough
//! they burn too. What can burn, how long and how well, only the game knows: it says so with [`Burns`].
//!
//! 1. [`register`], and [`run`] on the server in each tick. It returns what caught fire and what is burnt, so that the
//!    rules can fell a tree or break a part.
//! 2. [`ignite`] starts a fire, and [`douse`] puts it out.
//! 3. [`heat_at`] says how hot it is somewhere, in kilowatts for each square metre. Skin hurts from 2 and burns in seconds
//!    from 20.
//! 4. [`flames`] gives all flames near a point for the picture and for sound. A browser knows how strong each is from the
//!    clock alone, so a fire costs nothing to send while it burns.
//!
//! A cell that is burnt cannot burn again until it is forgotten.

mod spread;

pub use spread::{News, douse, ignite, run};

use das_entity::{Entity, World, component};
use das_math::{DVec3, Vec3};
use das_place::Spot;

/// Metres along the side of a cell.
pub const CELL: f64 = 1.0;
/// Cells along each side of one [`Blaze`].
pub(crate) const SIDE: i32 = 32;

component! {
    /// All that burns or is burnt in a block of cells. Its spot is the low corner of the block.
    pub struct Blaze: nearby {}

    /// A cell that burns or is burnt. A list that belongs to a [`Blaze`].
    pub struct Flame: nearby {
        /// The tick in which it caught fire.
        since: u32 = 0,
        /// How long it burns.
        seconds: f32 = 0.0,
        /// How hot it burns: 1 is dry grass.
        hot: f32 = 1.0,
        /// From the corner of the block.
        x: u8 = 0,
        y: u8 = 0,
        z: u8 = 0,
        /// What burns. The game knows what that means.
        kind: u8 = 0,
    }

    /// A cell that gets hot, or that cannot burn. Only the server knows it.
    pub struct Warm {
        /// Seconds beside one flame. Below 0 it cannot burn.
        heat: f32 = 0.0,
        /// The tick in which it was last warmed.
        when: u32 = 0,
        x: u8 = 0,
        y: u8 = 0,
        z: u8 = 0,
        spare: u8 = 0,
    }
}

/// What is there to burn in a cell.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fuel {
    /// How long it burns.
    pub seconds: f32,
    /// How long one flame beside it takes to set it on fire, without wind and when it is dry.
    pub catches: f32,
    /// How hot it burns: 1 is dry grass.
    pub hot: f32,
    /// Any number of the game, for its picture.
    pub kind: u8,
}

/// What a game knows about its places.
pub trait Burns {
    /// What can burn in the cell around a point.
    fn fuel(&self, world: &World, place: Entity, at: DVec3) -> Option<Fuel>;

    /// Metres a second, along the axes of the place.
    fn wind(&self, _world: &World, _place: Entity, _at: DVec3) -> Vec3 {
        Vec3::ZERO
    }

    /// How wet it is, from 0 to 1. Rain puts fires out.
    fn wet(&self, _world: &World, _place: Entity, _at: DVec3) -> f32 {
        0.0
    }

    /// How much air there is: 1 as on the ground. Without it nothing burns.
    fn air(&self, _world: &World, _place: Entity, _at: DVec3) -> f32 {
        1.0
    }
}

/// Call once where the game registers its components.
pub fn register(world: &mut World) {
    world.register::<Blaze>();
    world.register_list::<Flame>();
    world.register_list::<Warm>();
}

impl Flame {
    /// How strongly it burns after some seconds: from 0 to 1, times how hot it is. 0 when it is burnt.
    pub fn strength(&self, seconds: f32) -> f32 {
        let whole = self.seconds.max(1e-3);
        if !(0.0..whole).contains(&seconds) {
            return 0.0;
        }
        // It is there quickly and dies down slowly.
        let grows = (seconds / (whole * 0.1).min(1.0)).min(1.0);
        let dies = ((whole - seconds) / (whole * 0.45)).min(1.0);
        self.hot * grows * dies
    }

    /// The middle of its cell, from the corner of its block.
    fn middle(&self) -> DVec3 {
        let part = |cell: u8| (f64::from(cell) + 0.5) * CELL;
        DVec3::new(part(self.x), part(self.y), part(self.z))
    }
}

/// A flame somewhere.
#[derive(Clone, Copy, Debug)]
pub struct Seen {
    /// The middle of its cell, in the place.
    pub at: DVec3,
    /// See [`Flame::strength`]. 0 if it is burnt.
    pub strong: f32,
    pub flame: Flame,
}

/// Everything that burns or is burnt within `reach` metres. `tick` can be between two ticks. `seconds` is how long one is.
pub fn flames(world: &World, place: Entity, near: DVec3, reach: f64, tick: f64, seconds: f32) -> Vec<Seen> {
    let mut all = Vec::new();
    for (blaze, (_, spot)) in world.view::<(&Blaze, &Spot)>() {
        let half = f64::from(SIDE) * CELL / 2.0;
        let middle = spot.at + DVec3::new(half, half, half);
        if spot.place != place || middle.distance(near) > reach + half * 1.75 {
            continue;
        }
        for flame in world.list::<Flame>(blaze) {
            let at = spot.at + flame.middle();
            if at.distance(near) <= reach {
                let old = (tick - f64::from(flame.since)) as f32 * seconds;
                all.push(Seen { at, strong: flame.strength(old), flame: *flame });
            }
        }
    }
    all
}

/// How hot it is at a point, in kilowatts for each square metre. `seconds` is how long a tick is.
pub fn heat_at(world: &World, place: Entity, at: DVec3, seconds: f32) -> f32 {
    let near = flames(world, place, at, 12.0, f64::from(world.tick), seconds);
    let one = |seen: &Seen| {
        let far = seen.at.distance(at) as f32;
        // A flame of dry grass a metre wide gives off about 100 kilowatts, and a third of it as light and heat.
        seen.strong * 33.0 / (4.0 * std::f32::consts::PI * (far * far).max(0.12))
    };
    near.iter().map(one).sum()
}
