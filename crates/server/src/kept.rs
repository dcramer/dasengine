//! A world that goes on where it was, from a file on disk.

use crate::{Here, Host, Rules};
use das_game::Game;
pub use das_keep::{Keeper, Progress};
use das_net::name_from;
use std::path::Path;

impl<R: Rules> Host<R> {
    /// The world in this file, or a new one if there is none yet, and what keeps it there. Give [`Host::changes`](Self::changes) to
    /// [`Keeper::write`] every few seconds, and call [`Keeper::finish`] at the end. `here` is the name of this server among its
    /// neighbours, and 0 without any.
    ///
    /// # Errors
    /// If the file cannot be used, or belongs to another game or another server.
    pub fn open(path: &Path, here: u64) -> Result<(Self, Keeper), String> {
        let (keeper, found) = Keeper::open(path, R::Game::NAME, R::VERSION)?;
        let host = match found {
            Some(found) => {
                println!("Going on with the world in {}, at tick {}", path.display(), found.world.tick);
                Self::from_kept(&found.world, found.version)?
            }
            None => Self::named(here),
        };
        let kept = host.world.only::<Here>().map_or(0, |who| host.world.get_or_default::<Here>(who).name);
        if kept != here {
            let (kept, here) = (name_from(kept), name_from(here));
            return Err(format!(
                "the world in {} belongs to a server with --here \"{kept}\", not \"{here}\"",
                path.display()
            ));
        }
        Ok((host, keeper))
    }
}
