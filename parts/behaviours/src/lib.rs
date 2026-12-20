//! What creatures, items, traps and machines do, as data. People write it as a text, and code can make the same values from
//! a seed, so a game can invent creatures that nobody wrote.
//!
//! ```text
//! kind deer
//!   set shy 9 to 14                 // a number of its own, picked by the seed of each one
//!   set quick 6 to 8
//!   need hunger fills 90 to 200     // seconds from none to all
//!   row flee if near person shy do flee quick for 3
//!   row warned if hurt 8 do flee quick
//!   row eat if wants hunger 0.7 do rest meets hunger 12
//!   row walk do wander 20 1.2
//!   when starts flee do alarm 25
//!
//! kind stag like deer
//!   set shy 3 to 5
//!   row flee if near person shy do go-to 1 quick   // in the place of the other one
//!
//! kind mine
//!   when near person 2 wait 0.5 do push 8 3 do vanish
//! ```
//!
//! **Rows** say what it does. The first one whose conditions all hold has its turn, so it is easy to say why something does
//! what it does. A row that has begun goes on for at least a second, or as long as `for` says, and lets go a little later
//! than it began: at a distance a quarter larger, or when a need is met. So nobody turns back and forth at an edge. **Needs**
//! grow by themselves and are met by rows. It **remembers** whom it saw and who hurt it.
//!
//! **Events** say what happens after something else, one thing after the other, with waits. Something with events and no rows
//! needs no body: a trap, a door, a potion.
//!
//! [`ASKS`], [`GOES`] and [`DOES`] list the words that every game has. A game adds its own with [`Words`]: conditions that it
//! answers, and effects that come back to it as [`Order`]s. No name of a creature is known here.
//!
//! In every tick, on the server only:
//!
//! 1. `das_paths::plan` or `das_treks::plan`, if creatures walk where there is a map.
//! 2. [`live`]. It gives back wishes for `das_movement::walk_all`, and orders for the game.
//! 3. `das_combat::apply` comes after it, if things can be hurt.
//!
//! Give something a [`Behaves`] with the name of its kind and a seed. The rest it finds out by itself. The world only keeps
//! numbers made from names, so another [`Book`] can take the place of the first while the world runs: whoever is in a row that
//! is still there goes on with it.
//!
//! `cargo das look why e12` says what it does and why. [`explain`] says it row by row.

mod book;
mod think;
mod walk;
mod words;

pub use book::{Arg, Ask, Book, Call, Kind, Need, Row, Set, Step, When, number_of};
pub use think::{Around, Asked, Live, Order, Suits, explain, live, number};
pub use words::{ASKS, DOES, GOES, Takes, Word, Words};

use das_entity::{Entity, World, component};
use das_math::{DVec3, Vec3};

component! {
    /// It does what its kind does.
    pub struct Behaves {
        /// Picks its own numbers from the ranges of the kind.
        seed: u64 = 0,
        /// See [`number_of`].
        kind: u32 = 0,
        spare: u32 = 0,
    }

    /// What it is doing. It comes by itself.
    pub struct Busy {
        /// Where it was first, in `home_in`. [`Busy`] can be put in by the game to say something else.
        home: DVec3 = DVec3::ZERO,
        home_in: Entity = Entity::NONE,
        /// Whom its row is about, and where they were when it last knew.
        whom: Entity = Entity::NONE,
        at: DVec3 = DVec3::ZERO,
        /// Where it wanders to.
        to: DVec3 = DVec3::ZERO,
        way: Vec3 = Vec3::ZERO,
        /// Metres a second. 0 only turns there.
        fast: f32 = 0.0,
        /// The number of the row's name. 0 is none.
        row: u32 = 0,
        since: u32 = 0,
        /// Until then the row goes on, whatever its conditions say.
        until: u32 = 0,
        /// The tick of its last thought. 0 before the first.
        thought: u32 = 0,
        /// When it goes somewhere else.
        goes: u32 = 0,
        /// 0 next to people, 1 further away, 2 where nobody sees it.
        pace: u32 = 0,
    }

    /// How much it needs something, from 0 to 1. One for each need.
    pub struct Craving {
        need: u32 = 0,
        level: f32 = 0.0,
    }

    /// Somebody it saw or was hurt by.
    pub struct Memory {
        who: Entity = Entity::NONE,
        at: DVec3 = DVec3::ZERO,
        /// Ticks. 0 is never.
        seen: u32 = 0,
        hurt: u32 = 0,
    }

    /// Something that happened to it and that it has not heard of yet.
    pub struct Told {
        by: Entity = Entity::NONE,
        event: u32 = 0,
        spare: u32 = 0,
    }

    /// The rest of what an event does, for later.
    pub struct Due {
        by: Entity = Entity::NONE,
        when: u32 = 0,
        step: u32 = 0,
        tick: u32 = 0,
        spare: u32 = 0,
    }

    /// When an event can happen again, and whether somebody is still near.
    pub struct Armed {
        when: u32 = 0,
        next: u32 = 0,
        inside: u32 = 0,
    }

    /// What the browser may show of it: the number of what its row `shows`. See [`Words::shows`].
    pub struct Shown: nearby {
        what: u32 = 0,
    }
}

/// Call once where the game registers its components. The browser needs the same.
pub fn register(world: &mut World) {
    world.register::<Behaves>();
    world.register::<Busy>();
    world.register::<Shown>();
    world.register_list::<Craving>();
    world.register_list::<Memory>();
    world.register_list::<Told>();
    world.register_list::<Due>();
    world.register_list::<Armed>();
}

impl Behaves {
    pub fn new(kind: &str, seed: u64) -> Self {
        Self { seed, kind: number_of(kind), spare: 0 }
    }
}

/// There is danger at a point of its place, such as a blast. For the condition `hurt` it is as if `by` had hurt it there.
/// `by` can be nobody.
pub fn warn(world: &mut World, who: Entity, by: Entity, at: DVec3) {
    if world.has::<Behaves>(who) {
        think::remember(world, who, by, at, true);
    }
}

/// Nothing hears of more than this in one tick.
const MOST_NEWS: usize = 32;

/// Something happened to somebody: `used`, `hit`, or an event of the game. `by` is who did it, or nobody. It takes effect in
/// the next [`live`]. Harm of `das_combat` is noticed without this.
pub fn happen(world: &mut World, who: Entity, event: &str, by: Entity) {
    if world.has::<Behaves>(who) && world.list::<Told>(who).len() < MOST_NEWS {
        world.list_push(who, Told { by, event: number_of(event), spare: 0 });
    }
}
