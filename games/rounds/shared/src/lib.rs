//! Rounds: what the server and the browser both know. The start of a new game: walk about and gather glowing orbs.

use das_entity::{Entity, World, component};
use das_game::Game;
use das_movement::{Wish, walk};

component! {
    /// What a player wants in one tick. This is all that a browser ever tells the server.
    pub struct Input {
        right: f32 = 0.0,
        ahead: f32 = 0.0,
        /// Radians that the head turned since the last tick.
        look_left: f32 = 0.0,
        look_up: f32 = 0.0,
        /// See [`button`].
        buttons: u32 = 0,
    }

    /// Something to gather. `nearby` sends it to every player close enough to see it.
    pub struct Orb: nearby {
        worth: u32 = 1,
    }

    /// What a player has. Everyone nearby may know. `owner` instead of `nearby` would tell only the player.
    pub struct Points: nearby {
        points: u32 = 0,
    }

    /// How the match stands. There is one, and everybody knows it.
    pub struct Round: nearby {
        /// Who won the last round. NONE before the first one ends, or when nobody had a point.
        winner: Entity = Entity::NONE,
        seconds_left: f32 = 60.0,
        spare: u32 = 0,
    }

    /// Something that happens in a moment and is over: an orb was gathered here.
    pub struct Gathered: nearby {
        worth: u32 = 0,
    }
}

pub mod button {
    pub const JUMP: u32 = 1;
    pub const RUN: u32 = 2;
}

pub struct Rounds;

impl Game for Rounds {
    const NAME: &'static str = "Rounds";
    type Input = Input;

    /// Every component has to be here, or in the `start` of the rules if only the server knows it.
    fn register(world: &mut World) {
        das_physics::register(world);
        das_movement::register(world);
        world.register::<Orb>();
        world.register::<Points>();
        world.register::<Gathered>();
        world.register::<Round>();
    }

    /// What a player's own input does. It runs on the server, and in the player's browser as a guess, so that moving
    /// feels instant. Only put here what has to feel instant: everything else belongs in the server's `tick`.
    fn act(world: &mut World, player: Entity, input: &Input, seconds: f32) {
        let wish = Wish {
            right: input.right,
            ahead: input.ahead,
            look_left: input.look_left,
            look_up: input.look_up,
            jump: input.buttons & button::JUMP != 0,
            run: input.buttons & button::RUN != 0,
            ..Wish::default()
        };
        walk(world, player, &wish, seconds);
    }
}
