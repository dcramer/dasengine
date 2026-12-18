use crate::{Phrase, Phrases, Said};
use das_entity::Entity;

/// A call that can be seen now.
#[derive(Clone, Copy, Debug)]
pub struct Shown<'a> {
    pub said: &'a Said,
    pub phrase: &'a Phrase,
    /// How much of its time is over, from 0 to 1.
    pub part: f32,
}

/// The calls that a player heard lately, for the picture. Each caller has one at a time.
#[derive(Clone, Debug, Default)]
pub struct Board {
    all: Vec<(Said, f64)>,
}

impl Board {
    /// More calls than this at once would hide the game. The oldest go first.
    pub const MOST: usize = 12;

    /// A call arrived. `now` is a clock in seconds.
    pub fn hear(&mut self, said: Said, now: f64) {
        if !cfg!(fault = "calls_pile_up") {
            self.all.retain(|(old, _)| old.by != said.by);
        }
        self.all.push((said, now));
        let first = self.all.len().saturating_sub(Self::MOST);
        self.all.drain(..first);
    }

    /// What can be seen now, the oldest first.
    pub fn shown<'a>(&'a self, phrases: &'a Phrases, now: f64) -> impl Iterator<Item = Shown<'a>> {
        self.all.iter().filter_map(move |(said, since)| {
            let phrase = phrases.get(said.what)?;
            let part = ((now - since) / f64::from(phrase.lasts)) as f32;
            (part < 1.0).then_some(Shown { said, phrase, part: part.max(0.0) })
        })
    }

    /// Forgets the calls of somebody, such as when they are muted.
    pub fn forget(&mut self, who: Entity) {
        self.all.retain(|(said, _)| said.by != who);
    }
}
