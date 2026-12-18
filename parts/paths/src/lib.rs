//! Finds the way.
//!
//! Give a place a [`Walkable`] box. The engine then keeps a map of every floor in it, with stairs, ramps and
//! several storeys, and updates only what changes when something is built or breaks. [`go`] sends someone
//! somewhere, [`plan`] finds the ways for all of them once in every tick, and [`follow`] turns that into a
//! [`Wish`](das_movement::Wish). So a bot moves exactly as a player does. [`make_way`] lets a crowd walk around each other.
//!
//! For tests and tools, [`Floors::survey`] says what nobody can reach, where people get stuck and how long each walk is,
//! and [`Floors::sights`] from where somebody sees very far.

mod crowd;
mod floors;
mod follow;
mod survey;

pub use crowd::make_way;
pub use floors::{Floors, Traveller, Way};
pub use survey::{Patch, Sight, Survey};

/// Metres. Two points on one floor are never further apart in height than this.
pub(crate) const LEVEL: f32 = 1.3;
pub use follow::{Answer, Asks, Finds, Goal, Waypoint, follow, go, look_at, plan, plan_with, stop};

use das_entity::{World, component};
use das_math::Vec3;

component! {
    /// The part of a place where someone may need to find the way.
    pub struct Walkable {
        low: Vec3 = Vec3::new(-50.0, -5.0, -50.0),
        high: Vec3 = Vec3::new(50.0, 20.0, 50.0),
        /// Metres between two points of the map. Doors must be wider than twice this.
        cell: f32 = 0.5,
        /// The size of who walks here.
        height: f32 = 1.8,
        radius: f32 = 0.35,
        /// Metres. A higher step is a wall for someone who walks.
        step: f32 = 0.5,
    }
}

/// Call once where the game registers its components. Only the server needs it.
pub fn register(world: &mut World) {
    world.register::<Walkable>();
    world.register::<Goal>();
    world.register_list::<Waypoint>();
    world.register_derived::<Floors>();
}
