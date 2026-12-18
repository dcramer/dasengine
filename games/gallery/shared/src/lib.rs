//! Gallery: a hall to walk through that shows what the engine draws. This is what the server and the browser both know.

use das_entity::{Entity, World, component};
use das_game::Game;
use das_ground::Scans;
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

    /// A model that stands on its plinth and turns slowly.
    pub struct Exhibit: nearby {
        /// One of [`exhibit::NAMES`].
        kind: u32 = 0,
        size: f32 = 1.0,
    }

    /// The colour of a visitor's suit.
    pub struct Guest: nearby {
        color: Vec3 = Vec3::new(1.0, 1.0, 1.0),
    }

    /// Embers or steam that rise here.
    pub struct Vent: nearby {
        kind: u32 = 0,
    }
}

/// The land that the hall stands on, and the shapes of the stones that lie about on it.
pub const LAND: &str = include_str!("../ground/garden.ground");
const SCANS: &str = include_str!("../../../farreach/shared/ground/nature.solids");

pub mod exhibit {
    /// These two move by themselves, and are no models from a file.
    pub const WOMAN: usize = 6;
    pub const EGG: usize = 14;
    /// What the sign says, and how large it stands there.
    pub const NAMES: [(&str, f32); 17] = [
        ("Space suit", 1.0),
        ("Skitter", 1.3),
        ("Spitter", 1.0),
        ("Brute", 0.8),
        ("Warden", 1.0),
        ("Rifle", 2.0),
        ("A face and hair. She sees you", 1.0),
        ("Grazer", 1.0),
        ("Reactor core", 1.0),
        ("Turret", 1.3),
        ("Ore pump", 1.0),
        ("Heart of the brood", 0.9),
        ("Spiker", 1.3),
        ("Shotgun", 2.0),
        ("Soft egg. Walk into it", 1.0),
        ("Ship engine", 1.0),
        ("Helm", 1.0),
    ];
}

pub mod button {
    pub const JUMP: u32 = 1;
    pub const RUN: u32 = 2;
}

pub struct Gallery;

impl Game for Gallery {
    const NAME: &'static str = "Gallery";
    type Input = Input;

    fn register(world: &mut World) {
        das_physics::register(world);
        das_movement::register(world);
        das_ground::register(world);
        world.set_derived(Scans::read(&[LAND], SCANS).unwrap_or_default());
        world.register::<Exhibit>();
        world.register::<Guest>();
        world.register::<Vent>();
    }

    fn prepare(world: &mut World) {
        das_ground::prepare(world);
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
