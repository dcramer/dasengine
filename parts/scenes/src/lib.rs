//! Scenes that people watch: a camera, actors, words and sounds, written as text.
//!
//! ```text
//! // Times are in seconds from the start. Places are metres from where the scene is set: to the right, up, and back.
//! scene 1 welcome
//!   lasts 12
//!   camera 0 at 6 2.5 5 to 0 1 0 view 50
//!   camera 5 at 2 1.6 2.4 to keeper view 35
//!   cut 7 at -2 1.2 1 to keeper view 28
//!   actor keeper
//!     starts -4 0 0 faces 90
//!     walks 1 to 4 at 0 0 0
//!     turns 4.2 180
//!     does 6 works
//!     says 5 for 3 "There you are." feels joy 0.4
//!   sound 2 door loud 0.8 at -5 1 0
//!   shake 9 0.5
//!   dark 0 1
//!   dark 1.5 0
//!   tells 11 open-gate
//! ```
//!
//! - `camera` glides from where the last one was, and `cut` jumps, also at the end of a glide. `to` is a point or an actor, whose eyes it looks at.
//!   `view` is how much it sees from top to bottom, in degrees. A small number is a close look from far away.
//! - `faces` and `turns` are degrees to the left of straight ahead (`-Z`).
//! - `does` is a word for the picture, and holds until the next. `feels` is as in das_stories.
//! - `dark` is how black the picture is at that time. It changes evenly from one to the next.
//! - `tells` are words for the rules. They are told once and never left out, also when everybody skips the scene.
//! - `whole` on a line of its own means that nobody may skip it.
//!
//! The server runs a scene. It moves the real actors, so whoever stands beside them sees them as well. What the camera
//! does is worked out in the browser of everyone who watches, from the same text.
//!
//! 1. A rule starts it with [`begin`], and calls [`run`] once in each tick. Whoever watches should not walk or shoot: ask
//!    [`watched_by`] in `Game::act`, and call [`skip`] there when they have had enough.
//! 2. The view asks [`shot`] for the camera and the words, [`acting`] for what an actor does, and [`Sounds`] for what is
//!    heard.
//!
//! The camera shows only what the browser of that player knows, which is what is near the player and not what is near the
//! camera. Set a scene where its audience is.

mod play;
mod read;
mod shot;

pub use play::{Cue, begin, run, skip, watched_by};
pub use read::{Act, Actor, Aim, Camera, Line, Move, Scene, Scenes, Sound};
pub use shot::{Part, Shot, Sounds, acting, shot};

use das_entity::{Entity, World, component};

component! {
    /// A scene that is on. Its spot is where the scene is set.
    pub struct Stage: nearby {
        /// The number of the scene.
        scene: u32 = 0,
        /// The tick in which it began.
        began: u32 = 0,
    }

    /// On a player who watches one.
    pub struct Watching: owner {
        stage: Entity = Entity::NONE,
    }

    /// On whoever plays a part.
    pub struct Acting: nearby {
        stage: Entity = Entity::NONE,
        /// Their place in the list of actors.
        actor: u32 = 0,
        spare: u32 = 0,
    }

    /// How many words for the rules a scene has told.
    pub struct Told {
        count: u32 = 0,
    }
}

pub fn register(world: &mut World) {
    world.register::<Stage>();
    world.register::<Watching>();
    world.register::<Acting>();
    world.register::<Told>();
}
