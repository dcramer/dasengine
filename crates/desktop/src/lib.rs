//! Plays a game in a window of its own, with its server inside. No browser and no network.
//!
//! ```ignore
//! fn main() -> std::process::ExitCode {
//!     das_desktop::run::<MyView, MyRules>(&das_desktop::Config {
//!         name: "my_game",
//!         page: include_str!("../../client/page/page.html"),
//!         icon: None,
//!     })
//! }
//! ```
//!
//! - The window, the player and the graphics card are on the main thread. The world has a thread of its own, and both talk as
//!   a browser and a server do: [`das_server::link`].
//! - Files come from the disk with [`AssetStore`], and other threads make meshes and sounds.
//! - What the page says goes to a [`UiLayer`]: the system's own web view, with the game's `page.html`, clear where the page is
//!   clear, over the picture. Windows has one, and a Mac. Elsewhere, and without the feature `ui`, nothing is shown.
//! - What it plays goes to an [`AudioOut`]: `CpalAudio`, which mixes it as a browser does and plays it on the loudspeaker of this
//!   computer, or [`SilentAudio`] with `--shot`, with `--silent` and without the feature `audio`.
//! - `--shot a.png --frames 120` plays without a window and writes a picture. `--help` lists the rest.

mod assets;
mod audio;
mod folders;
mod grip;
mod hands;
mod helpers;
// Where nothing shows a page, only the tests use them.
#[cfg_attr(not(all(feature = "ui", any(windows, target_os = "macos"))), allow(dead_code))]
mod html;
mod inside;
mod packs;
mod player;
mod queue;
mod settings;
mod shot;
mod stop;
#[cfg_attr(not(all(feature = "ui", any(windows, target_os = "macos"))), allow(dead_code))]
mod talk;
mod terminal;
mod ui;
#[cfg(test)]
mod walk;
#[cfg_attr(not(all(feature = "ui", any(windows, target_os = "macos"))), allow(dead_code))]
mod web;
mod window;
mod wish;

pub use assets::AssetStore;
pub use audio::{AudioOut, Note, SilentAudio, Voice};
#[cfg(feature = "audio")]
pub use audio::{CpalAudio, OfflineAudio};
pub use ui::{NoopUi, Touch, UiLayer};

use das_client::View;
use das_server::Rules;
use std::{process::ExitCode, sync::OnceLock, time::Instant};

/// Seconds since the program first asked.
fn clock() -> f64 {
    static START: OnceLock<Instant> = OnceLock::new();
    START.get_or_init(Instant::now).elapsed().as_secs_f64()
}

/// What the window has to know of a game.
#[derive(Clone, Copy, Debug)]
pub struct Config {
    /// That of the game's folder in `games/`, and of the folders in which this computer keeps worlds and settings.
    pub name: &'static str,
    /// What the game adds to the page: the text of its `client/page/page.html`. Empty for a game without words.
    pub page: &'static str,
    /// The window icon as an 8-bit RGBA PNG, or None for the system default.
    pub icon: Option<&'static [u8]>,
}

/// Plays until the window is closed.
pub fn run<V: View, R: Rules<Game = V::Game>>(config: &Config) -> ExitCode {
    let name = config.name;
    clock();
    terminal::find();
    let words: Vec<String> = std::env::args().skip(1).collect();
    let done = wish::Wish::read(&words).and_then(|wish| {
        if wish.help {
            println!("{}", wish::USE);
            return Ok(());
        }
        let store = AssetStore::find(name, wish.assets.as_deref())?;
        if wish.shot.is_some() || wish.frames.is_some() {
            shot::play::<V, R>(name, &wish, &store)
        } else {
            window::play::<V, R>(config, &wish, &store)
        }
    });
    match done {
        Ok(()) => ExitCode::SUCCESS,
        Err(problem) => {
            terminal::fail(<V::Game as das_game::Game>::NAME, &problem);
            ExitCode::FAILURE
        }
    }
}
