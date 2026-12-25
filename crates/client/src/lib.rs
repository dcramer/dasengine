//! Plays a game in the browser.
//!
//! - [`Session`] is everything but the browser: the copy of the world, the guess at your own movement, and
//!   smooth movement for everyone else. Tests run it against a real [`Host`](../das_server) at any speed.
//! - [`Page`] is what a game tells the page around the picture: words, menus and sounds.
//! - `browser` holds the threads: the page thread takes input, and the render thread does the rest.

#[cfg(any(target_arch = "wasm32", test))]
mod age;
#[cfg(any(target_arch = "wasm32", test))]
mod allowance;
#[cfg(any(target_arch = "wasm32", test))]
mod batches;
#[cfg(target_arch = "wasm32")]
pub mod browser;
mod bursts;
mod film;
mod keys;
#[cfg(any(target_arch = "wasm32", test))]
mod memory;
mod mix;
mod models;
#[cfg(any(target_arch = "wasm32", test))]
mod pad;
mod page;
mod session;
mod smooth;
mod view;
#[cfg(any(target_arch = "wasm32", test))]
mod voices;
mod words;

pub use bursts::{Burst, Bursts};
pub use film::Film;
pub use keys::{Action, Keys};
pub use models::{Loaded, Models};
pub use page::{Heard, Page, Room};
pub use session::{Corrections, Session};
pub use view::{Camera, Controls, Key, View, scene, still};
pub use words::{Words, best, texts_of};
