//! Plays a game in a window of its own, with its server inside. No browser and no network.
//!
//! ```ignore
//! fn main() -> std::process::ExitCode {
//!     das_desktop::run::<MyView, MyRules>("my_game")
//! }
//! ```
//!
//! - The window, the player and the graphics card are on the main thread. The world has a thread of its own, and both talk as
//!   a browser and a server do: [`das_server::link`].
//! - Files come from the disk with [`AssetStore`], and other threads make meshes and sounds.
//! - What the page says goes to a [`UiLayer`], and what it plays to an [`AudioOut`]. So far there are only ones that show and
//!   play nothing.
//! - `--shot a.png --frames 120` plays without a window and writes a picture. `--help` lists the rest.

mod assets;
mod audio;
mod folders;
mod grip;
mod hands;
mod helpers;
mod inside;
mod packs;
mod player;
mod queue;
mod settings;
mod shot;
mod stop;
mod ui;
#[cfg(test)]
mod walk;
mod window;
mod wish;

pub use assets::AssetStore;
pub use audio::{AudioOut, Note, SilentAudio, Voice};
pub use ui::{NoopUi, UiLayer};

use das_client::View;
use das_server::Rules;
use std::{process::ExitCode, sync::OnceLock, time::Instant};

/// Seconds since the program first asked.
fn clock() -> f64 {
    static START: OnceLock<Instant> = OnceLock::new();
    START.get_or_init(Instant::now).elapsed().as_secs_f64()
}

/// Plays until the window is closed. `name` is that of the game's folder in `games/`, and of the folders in which this computer
/// keeps worlds and settings.
pub fn run<V: View, R: Rules<Game = V::Game>>(name: &str) -> ExitCode {
    clock();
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
            window::play::<V, R>(name, &wish, &store)
        }
    });
    match done {
        Ok(()) => ExitCode::SUCCESS,
        Err(problem) => {
            eprintln!("FAILED: {problem}");
            ExitCode::FAILURE
        }
    }
}
