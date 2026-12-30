//! A world that goes on where it was, from a file on disk.

use crate::{Goodbyes, Here, Host, Rules};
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

/// Seconds between two times that the world is kept. More often after a [`KeepNow`](crate::KeepNow).
const EVERY: f64 = 5.0;

/// Keeps a running world on disk, for whoever runs its ticks. `now` is any clock in seconds that only goes forward.
pub struct Keeping {
    keeper: Keeper,
    kept_at: f64,
    /// Whose accounts are deleted, and how many writes it takes until the disk has forgotten them too.
    goodbyes: Vec<(u64, Goodbyes)>,
    trouble: Option<String>,
}

impl Keeping {
    pub fn new(keeper: Keeper, now: f64) -> Self {
        Self { keeper, kept_at: now, goodbyes: Vec::new(), trouble: None }
    }

    /// Call it after every tick. When it is time, it hands over what changed, and returns how many writes it takes until that
    /// is safe. Compare it with [`written`](Self::written).
    pub fn look<R: Rules>(&mut self, host: &mut Host<R>, now: f64) -> Option<u64> {
        // A slow disk gets fewer and larger pieces, and never a long queue.
        let due = host.keep_now || now - self.kept_at > EVERY;
        let handed_over = (due && self.keeper.progress().waiting < 2).then(|| {
            self.kept_at = now;
            let leaving = host.goodbyes();
            self.keeper.write(host.changes());
            let Progress { waiting, written, .. } = self.keeper.progress();
            if !leaving.is_empty() {
                self.goodbyes.push((written + waiting, leaving));
            }
            written + waiting
        });
        let written = self.written();
        self.goodbyes.extract_if(.., |(needed, _)| *needed <= written).for_each(|(_, leaving)| leaving.say());
        let problem = self.keeper.problem();
        if problem != self.trouble {
            eprintln!("{}", problem.as_deref().unwrap_or("The world is being kept again."));
            self.trouble = problem;
        }
        handed_over
    }

    /// How many writes are safely on the disk.
    pub fn written(&self) -> u64 {
        self.keeper.progress().written
    }

    /// Whether nobody waits to hear that the disk has forgotten them.
    pub fn is_settled(&self) -> bool {
        self.goodbyes.is_empty()
    }

    /// The world ends here. Returns once everything is on the disk.
    ///
    /// # Errors
    /// If something could not be written. Then the file has the world as it was a little earlier.
    pub fn finish<R: Rules>(self, host: &mut Host<R>) -> Result<(), String> {
        let leaving = host.goodbyes();
        self.keeper.write(host.changes());
        self.keeper.finish()?;
        self.goodbyes.into_iter().map(|(_, leaving)| leaving).chain([leaving]).for_each(Goodbyes::say);
        Ok(())
    }
}
