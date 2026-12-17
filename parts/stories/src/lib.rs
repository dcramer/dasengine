//! Tasks and conversations, written as text.
//!
//! ```text
//! // The number is kept in saved worlds, so do not change it later.
//! task 1 first-ore "A first load"
//!   step "Bring three ore to the smith"
//!     count ore-given 3
//!   step "Tell the captain"
//!     count captain-told 1
//!   then give plate 2
//! task 2 long-way "The long way"
//!   after first-ore
//!   step "Walk to the pole"
//!     count at-pole 1
//!
//! talk 1 smith
//!   part start "Good day. The furnace is cold."
//!     answer "What do you need?" if can first-ore to need
//!     answer "Here is your ore." if on first-ore if has ore 3 to thanks do hand-over ore 3
//!     answer "Goodbye."
//!   part need "Three ore, and I make you a plate."
//!     answer "I will bring them." do start first-ore
//!   part thanks "That will do." feels joy 0.5
//!     answer "Goodbye."
//! ```
//!
//! - After `if`, `can`, `on` and `done` ask about a task. `not` turns the next one around. Anything else is a question for
//!   the game, such as `has ore 3`.
//! - After `do` and `then` come words for the game, except `start` and a task.
//! - After `feels` come words for the face of whoever says it, such as those of `das_motion::Mood`.
//! - An answer without `to` ends the conversation.
//!
//! The server and the browser read the same text, and the server decides. Only the player knows about their own tasks.

mod read;
mod talk;
mod task;

pub use read::{Answer, Ask, Conversation, Count, Part, Step, Story, TaskText, What};
pub use talk::{answer, answers, begin, said, stop};
pub use task::{News, can, counted, is_done, is_on, open, start, tell};

use das_entity::{Entity, World, component};

component! {
    /// A task that somebody has or had.
    pub struct Task: owner {
        /// The tick in which this step began.
        since: u32 = 0,
        number: u16 = 0,
        /// From 0. As many as there are when it is done.
        step: u16 = 0,
    }

    /// How far somebody is with one count of a step.
    pub struct Tally: owner {
        count: u32 = 0,
        task: u16 = 0,
        /// Its place in the step.
        place: u16 = 0,
    }

    /// Somebody is in a conversation.
    pub struct Talking: owner {
        with: Entity = Entity::NONE,
        /// The number of the conversation, and the place of the part in it.
        talk: u32 = 0,
        part: u32 = 0,
    }
}

pub fn register(world: &mut World) {
    world.register::<Talking>();
    world.register_list::<Task>();
    world.register_list::<Tally>();
}

/// Why something did not happen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Why {
    /// There is none, or not for this player now.
    NotNow,
    Unknown,
}
