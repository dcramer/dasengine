//! Square: an evening among hundreds of people. This is what the server and the browser both know.

use das_entity::{Entity, World, component};
use das_game::Game;
use das_math::Vec3;
use das_movement::{Wish, walk};

component! {
    pub struct Input {
        right: f32 = 0.0,
        ahead: f32 = 0.0,
        /// Radians that the head turned since the last tick.
        look_left: f32 = 0.0,
        look_up: f32 = 0.0,
        /// See [`button`].
        buttons: u32 = 0,
    }

    /// Somebody on the square: a visitor, or one of those who live here.
    pub struct Person: nearby {
        /// The colour of their coat.
        color: Vec3 = Vec3::new(1.0, 1.0, 1.0),
        /// Who they are and what they wear, one of [`KINDS`].
        kind: u32 = 0,
    }
}

component! {
    /// A piece of the front of a house: a window, a door, a shop. The street is on its -Z side.
    pub struct Front: nearby {
        /// One of [`FRONTS`].
        kind: u32 = 0,
        /// The colour of its painted wood.
        color: Vec3 = Vec3::new(1.0, 1.0, 1.0),
    }
}

/// The names of the models of all pieces. Those of windows come in twos: dark, and with a light behind curtains.
pub const FRONTS: [&str; 10] = [
    "window",
    "window-lit",
    "shutters",
    "shutters-lit",
    "rail",
    "rail-lit",
    "cornice",
    "ledge",
    "shop",
    "door",
];

/// The names of the models of people.
pub const KINDS: [&str; 4] = ["coat", "jacket", "scarf", "lady"];

pub mod button {
    pub const JUMP: u32 = 1;
    pub const RUN: u32 = 2;
}

pub struct Square;

impl Game for Square {
    const NAME: &'static str = "Square";
    type Input = Input;

    fn register(world: &mut World) {
        das_physics::register(world);
        das_movement::register(world);
        world.register::<Person>();
        world.register::<Front>();
    }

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
