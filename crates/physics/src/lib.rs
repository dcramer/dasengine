//! What is here, and can this move there?
//!
//! Anything with a [`Collider`] can be hit. [`Space`] answers questions about all of them: [`Space::ray`],
//! [`Space::sweep`] and [`Space::touching`]. A question may start in one place and reach into others, so a
//! shot from the ground can hit someone inside a passing ship. [`Near::slide`] moves a body along whatever
//! it bumps into.
//!
//! Every place has its own search trees in its own coordinates. So a moving ship costs nothing, and a
//! browser that guesses a few ticks ahead does not have to rebuild anything.

mod collider;
mod gap;
mod ground;
mod near;
mod patch;
mod shapes;
mod space;
mod tree;

pub use collider::{Collider, Form, Solid, form, layer};
pub use gap::{Gap, Placed, Touch, gap, sweep};
pub use ground::{Ground, Grounds, water_flow, water_over};
pub use near::{Near, SKIN, Slid};
pub use patch::{Patch, patch};
pub use shapes::Shapes;
pub use space::{Contact, Hit, Space, What};

/// Registers what this crate adds to a world.
pub fn register(world: &mut das_entity::World) {
    world.register::<Collider>();
    world.register_list::<Solid>();
    world.register_derived::<Space>();
}
