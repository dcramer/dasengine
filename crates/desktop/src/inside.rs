//! The world of a game, in the same program as the window. They talk as over a network, so a game cannot tell the difference.

use crate::clock;
use das_game::seconds_per_tick;
use das_server::{Host, Keeping, Link, Rules};
use std::{
    path::PathBuf,
    sync::mpsc::{Receiver, Sender, TryRecvError, channel},
    thread::JoinHandle,
    time::Duration,
};

/// A world with somebody who runs its ticks.
pub struct World<R: Rules> {
    host: Host<R>,
    keeping: Option<Keeping>,
    /// Those who want in. Their other end is gone when the game is over.
    arrivals: Receiver<Link>,
    /// Problems of the rules that were said already.
    told: usize,
}

impl<R: Rules> World<R> {
    /// With a file it goes on where it was, and is kept there.
    pub fn open(keep: Option<&PathBuf>, arrivals: Receiver<Link>) -> Result<Self, String> {
        let (host, keeping) = match keep {
            Some(file) => {
                let folder = file.parent().filter(|folder| !folder.as_os_str().is_empty());
                folder.map_or(Ok(()), std::fs::create_dir_all).map_err(|error| {
                    format!(
                        "cannot make the folder for {} ({error}). Is there room, and may you write there?",
                        file.display()
                    )
                })?;
                let (host, keeper) = Host::open(file, 0)?;
                (host, Some(Keeping::new(keeper, clock())))
            }
            None => (Host::new(), None),
        };
        Ok(Self { host: host.with_clock(clock), keeping, arrivals, told: 0 })
    }

    /// One tick, unless nobody is there and the game stands still then. False if the game is over.
    pub fn step(&mut self) -> bool {
        loop {
            match self.arrivals.try_recv() {
                Ok(link) => self.host.connect(link),
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => return false,
            }
        }
        if !R::PAUSE_WHEN_EMPTY || self.host.has_connections() {
            self.host.step();
        }
        self.host.problems.iter().skip(self.told).for_each(|problem| eprintln!("PROBLEM: {problem}"));
        self.told = self.host.problems.len();
        // How good somebody is matters only where one plays against others.
        self.host.learned();
        match &mut self.keeping {
            Some(keeping) => _ = keeping.look(&mut self.host, clock()),
            None => self.host.goodbyes().say(),
        }
        true
    }

    /// Returns once everything is on the disk.
    pub fn finish(mut self) -> Result<(), String> {
        self.host.say_goodbye();
        #[cfg(not(fault = "the_last_seconds_are_lost"))]
        if let Some(keeping) = self.keeping {
            return keeping.finish(&mut self.host);
        }
        Ok(())
    }
}

/// Such a world on a thread of its own, which runs its ticks at their time.
pub struct Running {
    arrive: Sender<Link>,
    thread: JoinHandle<Result<(), String>>,
}

impl Running {
    pub fn start<R: Rules>(keep: Option<PathBuf>) -> Result<Self, String> {
        let (arrive, arrivals) = channel();
        let work = move || {
            let mut world = World::<R>::open(keep.as_ref(), arrivals)?;
            let tick = f64::from(seconds_per_tick::<R::Game>());
            let mut next = clock();
            while world.step() {
                next += tick;
                let now = clock();
                if next > now {
                    std::thread::sleep(Duration::from_secs_f64(next - now));
                } else if now - next > 0.25 {
                    // Too far behind to catch up, or the computer was asleep. Slower is better than ever later.
                    next = now;
                }
            }
            world.finish()
        };
        let thread = std::thread::Builder::new().name("world".to_owned()).spawn(work);
        let thread =
            thread.map_err(|error| format!("the world got no thread ({error}). Close other programs"))?;
        Ok(Self { arrive, thread })
    }

    /// Whoever sends a [`Link`] here comes into the world.
    pub fn door(&self) -> Sender<Link> {
        self.arrive.clone()
    }

    /// Whether it ended by itself, which it never should. [`finish`](Self::finish) says why.
    pub fn is_over(&self) -> bool {
        self.thread.is_finished()
    }

    /// Ends it, and returns once it is kept. All [doors](Self::door) have to be gone before.
    pub fn finish(self) -> Result<(), String> {
        drop(self.arrive);
        self.thread.join().unwrap_or_else(|_| {
            Err("the world stopped because of an error in the rules of the game. The lines above say where".to_owned())
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::walk::{Step, Steps, Walk, WalkRules};
    use das_client::Session;
    use das_server::{OtherEnd, link};

    /// Plays until this many steps are taken, by our own guess, which is a little ahead of the world, and says how many there were at first.
    fn walk(door: &Sender<Link>, steps: u32) -> u32 {
        let (own, OtherEnd { from, to }) = link();
        door.send(own).unwrap();
        let mut session = Session::<Walk>::new();
        session.key = [7; 16];
        to.send(session.hello()).unwrap();
        let mut first = None;
        for _ in 0..5000 {
            for message in from.try_iter() {
                if let Some(answer) = session.receive(&message, clock()).unwrap() {
                    to.send(answer).unwrap();
                }
            }
            assert_eq!(session.refused, None);
            let taken = session.world.get::<Steps>(session.me).map(|steps| steps.taken);
            first = first.or(taken);
            if taken.is_some_and(|taken| taken >= steps) {
                return first.unwrap_or(0);
            }
            if let Some(inputs) = session.act(clock(), |_, _| Step { by: 1 }) {
                to.send(inputs).unwrap();
            }
            std::thread::sleep(Duration::from_millis(2));
        }
        panic!("the world has not let us in, or does not hear us");
    }

    #[test]
    fn a_window_and_its_world_play_together_and_the_world_is_kept() {
        let folder = std::env::temp_dir().join(format!("das_desktop-inside-{}", std::process::id()));
        let file = folder.join("deep/walk.world");
        for (before, after) in [(0, 40), (20, 60)] {
            let world = Running::start::<WalkRules>(Some(file.clone())).unwrap();
            let door = world.door();
            let first = walk(&door, after);
            assert!(first >= before && first < after, "{first} steps, and at least {before} were kept");
            assert!(before > 0 || first == 0, "a new world begins with nothing");
            assert!(!world.is_over());
            drop(door);
            world.finish().unwrap();
        }
        // Without a file everybody begins anew.
        let world = Running::start::<WalkRules>(None).unwrap();
        assert_eq!(walk(&world.door(), 40), 0);
        // One who broke off can come back into the same world.
        assert!(walk(&world.door(), 60) >= 20);
        world.finish().unwrap();
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_world_that_cannot_be_kept_says_so() {
        let file = std::env::temp_dir().join(format!("das_desktop-damaged-{}", std::process::id()));
        std::fs::write(&file, "this is no world at all, but somebody's letter").unwrap();
        let world = Running::start::<WalkRules>(Some(file.clone())).unwrap();
        while !world.is_over() {
            std::thread::sleep(Duration::from_millis(1));
        }
        let problem = world.finish().unwrap_err();
        assert!(problem.contains(&*file.to_string_lossy()), "{problem}");
        assert!(std::fs::read(&file).unwrap().starts_with(b"this is no world"), "and leaves the file alone");
        std::fs::remove_file(file).unwrap();
    }
}
