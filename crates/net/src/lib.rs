//! Keeps every player's view of the world up to date.
//!
//! The server owns the world. Each player has a [`Viewer`], which decides what to send them: only what
//! changed, only what they may see, the most important first, within a limit. A [`Receiver`] in the
//! browser writes it into a copy of the world.
//!
//! Nothing here touches a network, so tests can lose, delay and reorder packets at will.

#[cfg(not(target_arch = "wasm32"))]
mod account;
mod announce;
mod codec;
mod message;
mod name;
mod nearby;
mod parts;
mod receiver;
mod viewer;
#[cfg(not(target_arch = "wasm32"))]
pub mod websocket;

#[cfg(not(target_arch = "wasm32"))]
pub use account::Account;
pub use announce::{Announcement, announce, announce_to};
pub use codec::{
    Detail, get_component, get_entity, get_items, get_varint, put_component, put_entity, put_items,
    put_varint,
};
pub use message::{FromPlayer, Key, MOST_INPUTS, ToPlayer, protocol};
pub use name::{name_from, name_of};
pub use nearby::Nearby;
pub use parts::{Parts, split};
pub use receiver::{Receiver, Update};
pub use viewer::{Sent, Used, Viewer};

use das_entity::Entity;

das_entity::component! {
    /// Which player controls something. That player's browser may guess what it does next.
    pub struct OwnedBy: nearby {
        player: Entity = Entity::NONE,
    }

    /// Every player always knows about this, wherever they are, and it needs no spot. For what is few and
    /// changes rarely, such as the score or the settings of each kind of weapon.
    pub struct Everywhere: nearby {}

    /// No player is told about this, not even that it is there: a trap, or somebody who hides. Take it away, and those
    /// who are near get it. Without this, a thing with a secret component still sends its [`Spot`](das_place::Spot).
    pub struct KeptSecret {}
}
