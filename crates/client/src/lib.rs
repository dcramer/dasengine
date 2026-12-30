//! Plays a game in the browser.
//!
//! - [`Session`] is everything but the browser: the copy of the world, the guess at your own movement, and
//!   smooth movement for everyone else. Tests run it against a real [`Host`](../das_server) at any speed.
//! - [`Page`] is what a game tells the page around the picture: words, menus and sounds.
//! - `browser` holds the threads: the page thread takes input, and the render thread does the rest.
//! - [`age`], [`allowance`], [`batches`], [`pad`] and [`voices`] decide things for whatever shows the game. They know
//!   nothing of a browser, so a window of its own uses the same.

pub mod age;
pub mod allowance;
pub mod batches;
#[cfg(target_arch = "wasm32")]
pub mod browser;
mod bursts;
mod film;
mod keys;
pub mod memory;
mod mix;
mod models;
pub mod pad;
mod page;
mod session;
mod smooth;
mod view;
pub mod voices;
mod words;

pub use bursts::{Burst, Bursts};
pub use film::Film;
pub use keys::{Action, Keys};
pub use models::{Loaded, Models};
pub use page::{Heard, News, Page, Room, Take};
pub use session::{Corrections, Session};
pub use view::{Camera, Controls, Key, View, scene, still};
pub use words::{Words, best, texts_of};

/// The page around a game before the game adds its own part, with `GAME`, `BUILD` and `<!--PAGE-->` still in it.
pub const SHELL: &str = include_str!("../page/index.html");
