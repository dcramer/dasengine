//! Everything in the world is an **entity**: an id with **components** (small groups of fields) attached.
//!
//! - Components are plain data, described by name, so tools can read and change any field.
//! - Each rule asks only for the components it uses. That keeps rules fast to rebuild.
//! - Order is always the same for the same history, so replays match.

mod component;
mod derived;
mod entity;
mod helpers;
mod keep;
mod kinds;
mod later;
mod list;
mod mail;
mod notes;
mod party;
mod query;
mod save;
mod schedule;
mod share;
mod table;
pub mod text;
mod value;
mod world;

pub use component::{
    Audience, Component, Field, FieldKind, Info, Kind, audience_of, is_predicted, missing_bytes,
    read_component, write_component,
};
pub use derived::Derived;
pub use entity::Entity;
pub use keep::{Changes, Kept, Piece, Whole};
pub use kinds::Kinds;
pub use later::{Later, System};
pub use list::{BLOCK, Blocks};
pub use notes::{Note, Notes};
pub use party::Party;
pub use query::{Changed, Fetch, Has, Mut, With, Without};
pub use save::Reader;
pub use schedule::Schedule;
pub use share::{ask_all, ask_few, change_all};
pub use value::Value;
pub use world::{Bundle, ComponentId, Registry, World};
