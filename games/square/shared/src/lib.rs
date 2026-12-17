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
        /// The colour of what they wear.
        color: Vec3 = Vec3::new(1.0, 1.0, 1.0),
        /// 0 for a light suit and 1 for a heavy one.
        kind: u32 = 0,
    }
}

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
