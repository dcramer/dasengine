//! Calls: short set phrases that players give each other, most often about a point in the world: "Enemy here", "Follow me",
//! "Thank you". Nobody can write anything of their own, so there is nothing to insult anyone with, nothing to watch over, and
//! everyone reads each call in their own language.
//!
//! A game writes its calls as text:
//!
//! ```text
//! // The number is what travels, so do not change it later.
//! call 1 enemy "Enemy here" lasts 6 marks
//! call 2 thanks "Thank you" lasts 3
//! ```
//!
//! `marks` is for those that are about a point. The server gives a call with [`call`], and says who hears it, such as everyone
//! on the same side. Browsers put each [`Said`] on a [`Board`], which knows what to show.

mod board;

pub use board::{Board, Shown};

use das_entity::{
    Entity, World, component,
    text::{number, words},
};
use das_math::DVec3;
use das_place::Spot;

component! {
    /// Lets somebody give calls. How many more they may give at once grows back with time.
    pub struct Caller: owner {
        left: f32 = 4.0,
        /// The tick of their last call.
        tick: u32 = 0,
    }

    /// Somebody whose calls this player does not want to hear. A list.
    pub struct Muted: owner {
        who: Entity = Entity::NONE,
    }

    /// A call, as those hear it who may.
    pub struct Said: nearby {
        /// What it is about: a point in this place. No place if it is about nothing.
        at: DVec3 = DVec3::ZERO,
        place: Entity = Entity::NONE,
        by: Entity = Entity::NONE,
        /// The number of a [`Phrase`].
        what: u32 = 0,
        /// What stands there, as the game numbers such things, or 0. The server says it, so nobody can lie about it.
        thing: u32 = 0,
    }
}

/// So many calls at once, and then one every so many seconds.
const AT_ONCE: f32 = 4.0;
const EVERY: f32 = 2.0;
/// Nobody can mute more than this many. The oldest are let in again.
pub const MOST_MUTED: usize = 64;

pub fn register(world: &mut World) {
    world.register::<Caller>();
    world.register::<Said>();
    world.register_list::<Muted>();
}

/// One thing that can be said.
#[derive(Clone, Debug, PartialEq)]
pub struct Phrase {
    pub number: u32,
    /// For the code.
    pub name: String,
    /// For the player. The page translates it.
    pub says: String,
    /// Seconds that it can be seen.
    pub lasts: f32,
    /// Whether it is about a point.
    pub marks: bool,
}

/// Everything that can be said in a game, in the order of the text.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Phrases {
    all: Vec<Phrase>,
}

impl Phrases {
    /// Reads the lines that start with `call`. The start of this crate has an example.
    ///
    /// # Errors
    /// If a line means nothing. It says which, and what it could be.
    pub fn read(text: &str) -> Result<Self, String> {
        let mut all: Vec<Phrase> = Vec::new();
        for (i, line) in text.lines().enumerate() {
            let wrong = |what: String| format!("line {}: {what}\n  {}", i + 1, line.trim());
            let words = words(line).map_err(wrong)?;
            match words.first().copied() {
                None => {}
                Some("call") => {
                    let new = phrase(&words[1..]).map_err(wrong)?;
                    if all.iter().any(|old| old.number == new.number || old.name == new.name) {
                        return Err(wrong(format!("{} or its number is there already", new.name)));
                    }
                    all.push(new);
                }
                Some(other) => {
                    return Err(wrong(format!("{other} is not known here. Lines start with call")));
                }
            }
        }
        Ok(Self { all })
    }

    pub fn all(&self) -> &[Phrase] {
        &self.all
    }

    pub fn get(&self, number: u32) -> Option<&Phrase> {
        self.all.iter().find(|phrase| phrase.number == number)
    }

    /// The number of a call, for the code: `phrases.number("enemy")`.
    ///
    /// # Errors
    /// If there is none with this name. It says which there are.
    pub fn number(&self, name: &str) -> Result<u32, String> {
        self.all.iter().find(|phrase| phrase.name == name).map(|phrase| phrase.number).ok_or_else(|| {
            let names: Vec<_> = self.all.iter().map(|phrase| phrase.name.as_str()).collect();
            format!("there is no call {name}. There is {}", names.join(", "))
        })
    }
}

fn phrase(words: &[&str]) -> Result<Phrase, String> {
    let mut words = words.iter().copied();
    let example = "such as call 1 enemy \"Enemy here\" lasts 6 marks";
    let number_of = number(&mut words, "call", 1..=9999)?;
    let mut next = |what: &str| {
        words.next().filter(|word| !word.is_empty()).ok_or_else(|| format!("a call needs {what}, {example}"))
    };
    let (name, says) = (next("a name after its number")?, next("what it says after its name")?);
    let mut new =
        Phrase { number: number_of, name: name.into(), says: says.into(), lasts: 4.0, marks: false };
    while let Some(word) = words.next() {
        match word {
            "lasts" => new.lasts = number(&mut words, "lasts", 0.5..=60.0)?,
            "marks" => new.marks = true,
            _ => return Err(format!("{word} is not known here. Use lasts or marks, {example}")),
        }
    }
    Ok(new)
}

/// What a call is about.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct About {
    pub spot: Spot,
    /// What stands there, as the game numbers such things, or 0.
    pub thing: u32,
}

impl From<Spot> for About {
    fn from(spot: Spot) -> Self {
        Self { spot, thing: 0 }
    }
}

/// Why a call was not given.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Why {
    /// There is no such call, or whoever wants to give it cannot.
    Unknown,
    /// It needs a point, and there is none.
    NoPoint,
    /// They gave too many.
    TooOften,
}

/// Tells a call to `hearers`, and to whoever gives it. `about` is the point it is about. Let the server find that itself, such
/// as with a ray from the eyes: a point from a browser could be one that its player cannot see.
///
/// # Errors
/// If it was not given. Then nobody hears of it.
pub fn call(
    world: &mut World,
    phrases: &Phrases,
    by: Entity,
    what: u32,
    about: Option<About>,
    hearers: impl IntoIterator<Item = Entity>,
    ticks_a_second: f32,
) -> Result<(), Why> {
    let phrase = phrases.get(what).ok_or(Why::Unknown)?;
    let mut caller = *world.get::<Caller>(by).ok_or(Why::Unknown)?;
    let about = about.filter(|_| phrase.marks);
    if phrase.marks && !about.is_some_and(|about| about.spot.at.is_finite() && !about.spot.place.is_none()) {
        return Err(Why::NoPoint);
    }
    let since = world.tick.saturating_sub(caller.tick) as f32 / ticks_a_second.max(1.0);
    let left = (caller.left.max(0.0) + since / EVERY).min(AT_ONCE);
    if left < 1.0 && !cfg!(fault = "anyone_can_flood") {
        return Err(Why::TooOften);
    }
    caller = Caller { left: left - 1.0, tick: world.tick };
    world.insert(by, caller);
    let about = about.unwrap_or_default();
    let thing = if cfg!(fault = "nobody_says_what_it_is") { 0 } else { about.thing };
    let said = Said { by, what, place: about.spot.place, at: about.spot.at, thing };
    let mut told: Vec<Entity> = hearers.into_iter().chain([by]).collect();
    told.sort_unstable();
    told.dedup();
    for hearer in told {
        if !is_muted(world, hearer, by) || cfg!(fault = "the_muted_are_heard") {
            das_net::announce_to(world, hearer, said);
        }
    }
    Ok(())
}

/// Whether `hearer` does not want to hear `who`.
pub fn is_muted(world: &World, hearer: Entity, who: Entity) -> bool {
    world.list::<Muted>(hearer).iter().any(|muted| muted.who == who)
}

/// Stops the calls of `who` for `hearer`, or lets them in again. It ends when `who` leaves the world.
pub fn mute(world: &mut World, hearer: Entity, who: Entity, muted: bool) {
    let mut all: Vec<Muted> = world.list::<Muted>(hearer).to_vec();
    all.retain(|old| old.who != who && world.is_alive(old.who));
    if muted && who != hearer && world.is_alive(who) {
        all.push(Muted { who });
    }
    let first = all.len().saturating_sub(MOST_MUTED);
    world.list_set(hearer, &all[first..]);
}
