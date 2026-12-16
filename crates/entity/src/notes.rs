use crate::{Entity, World};
use std::{
    collections::BTreeMap,
    fmt,
    sync::{Mutex, PoisonError},
};

/// Changes that are remembered about one entity, and entities that are remembered.
const MOST_ABOUT_ONE: usize = 40;
const MOST_ENTITIES: usize = 4000;

/// Why something does what it does, in words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Note {
    /// What it is about, such as "goal" or "aim". A new note takes the place of the last one with the same topic.
    pub topic: &'static str,
    pub text: String,
    /// The ticks when it was first and last said, and how often. The same again is not a new note.
    pub from: u32,
    pub to: u32,
    pub times: u32,
}

type About = BTreeMap<Entity, Vec<Note>>;

/// Everything that rules have noted. Not part of the world: it is not saved, not sent and not compared, and a copy of the
/// world starts without any. Nothing in the world may depend on it.
#[derive(Default)]
pub struct Notes(Option<Mutex<About>>);

impl Clone for Notes {
    fn clone(&self) -> Self {
        Self::default()
    }
}

impl fmt::Debug for Notes {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", if self.0.is_some() { "notes" } else { "no notes" })
    }
}

impl Notes {
    /// Forgets everything after a tick, because the world went back to it.
    pub fn cut(&mut self, tick: u32) {
        #[cfg(fault = "reasons_from_a_lost_future_stay")]
        let tick = tick.saturating_mul(1000);
        let Some(about) = &mut self.0 else { return };
        about.get_mut().unwrap_or_else(PoisonError::into_inner).retain(|_, notes| {
            notes.retain(|note| note.from <= tick);
            notes.iter_mut().for_each(|note| note.to = note.to.min(tick));
            !notes.is_empty()
        });
    }
}

impl World {
    /// Says why something does what it does, for whoever asks with `cargo das look why e12`. The text is only made while
    /// somebody records the world, so a rule can explain itself in every tick, and it costs nothing when nobody looks.
    ///
    /// ```
    /// # use das_entity::World;
    /// # let mut world = World::new();
    /// # let (bot, well) = (world.spawn(()), 12);
    /// world.note(bot, "goal", || format!("goes to the well at {well} m, because it is the nearest"));
    /// ```
    pub fn note(&self, who: Entity, topic: &'static str, text: impl FnOnce() -> String) {
        let Some(about) = &self.notes.0 else { return };
        let (text, tick) = (text(), self.tick);
        let mut about = about.lock().unwrap_or_else(PoisonError::into_inner);
        if about.len() >= MOST_ENTITIES && !about.contains_key(&who) {
            // Whoever was silent for longest.
            let last = |notes: &Vec<Note>| notes.iter().map(|note| note.to).max();
            if let Some(oldest) = about.iter().min_by_key(|(_, notes)| last(notes)).map(|(who, _)| *who) {
                about.remove(&oldest);
            }
        }
        let notes = about.entry(who).or_default();
        if let Some(last) = notes.iter_mut().rfind(|note| note.topic == topic)
            && last.text == text
        {
            last.times += u32::from(last.to != tick);
            last.to = tick;
            return;
        }
        if notes.len() >= MOST_ABOUT_ONE {
            // The oldest that something newer has replaced, so that every topic keeps its last word.
            let replaced = |i: &usize| notes[i + 1..].iter().any(|later| later.topic == notes[*i].topic);
            let oldest = (0..notes.len()).find(replaced).unwrap_or(0);
            notes.remove(oldest);
        }
        notes.push(Note { topic, text, from: tick, to: tick, times: 1 });
    }

    /// Starts to keep notes, or goes on with those of another world.
    pub fn keep_notes(&mut self, notes: Notes) {
        self.notes = Notes(Some(notes.0.unwrap_or_default()));
    }

    /// For another world that goes on from here. A copy of the world itself starts without any.
    pub fn copy_notes(&self) -> Notes {
        let copy = |about: &Mutex<About>| about.lock().unwrap_or_else(PoisonError::into_inner).clone();
        Notes(self.notes.0.as_ref().map(|about| Mutex::new(copy(about))))
    }

    /// What was noted about an entity, the oldest first. It may be gone by now.
    pub fn notes_about(&self, who: Entity) -> Vec<Note> {
        let read =
            |about: &Mutex<About>| about.lock().unwrap_or_else(PoisonError::into_inner).get(&who).cloned();
        self.notes.0.as_ref().and_then(read).unwrap_or_default()
    }

    /// Everyone with notes, and the tick of the last one.
    pub fn noted(&self) -> Vec<(Entity, u32)> {
        let Some(about) = &self.notes.0 else { return Vec::new() };
        let about = about.lock().unwrap_or_else(PoisonError::into_inner);
        let last = |notes: &Vec<Note>| notes.iter().map(|note| note.from).max().unwrap_or(0);
        about.iter().map(|(who, notes)| (*who, last(notes))).collect()
    }
}
