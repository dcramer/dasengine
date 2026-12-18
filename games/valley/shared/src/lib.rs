//! Valley: a green world to walk through that shows what the engine draws outdoors. This is what the server and the
//! browser both know.

use das_entity::{Entity, World, component};
use das_game::Game;
use das_ground::{Lands, Scans, Shell};
use das_math::{DVec3, Vec3};
use das_movement::{Wish, walk};
use das_physics::Ground;
use das_place::Spot;

component! {
    pub struct Input {
        right: f32 = 0.0,
        ahead: f32 = 0.0,
        /// Radians that the head turned since the last tick.
        look_left: f32 = 0.0,
        look_up: f32 = 0.0,
        /// See [`button`].
        buttons: u32 = 0,
        /// The view to go to, from 1. 0 stays here.
        view: u32 = 0,
    }

    /// A stone that somebody threw.
    pub struct Stone: nearby {
        by: Entity = Entity::NONE,
        /// Metres a second. Zero once it lies.
        velocity: Vec3 = Vec3::ZERO,
        since: u32 = 0,
    }

    /// A stone came down here, or hit a bird.
    pub struct Struck: nearby {
        bird: bool = false,
    }

    /// Somebody who walks here, and the colour of their suit.
    pub struct Guest: nearby {
        color: Vec3 = Vec3::new(1.0, 1.0, 1.0),
    }
}

/// The land, and the shapes of the stones and trunks that lie about on it.
pub const LAND: &str = include_str!("../ground/valley.ground");
const SCANS: &str = include_str!("../../../farreach/shared/ground/nature.solids");

/// Where one can go with a key, from 1.
pub const VIEWS: [&str; 5] = ["Meadow", "Waterfall", "Coast", "Wood", "Heights"];

pub mod button {
    pub const JUMP: u32 = 1;
    pub const RUN: u32 = 2;
    /// Three hours later.
    pub const LATER: u32 = 4;
    pub const THROW: u32 = 8;
}

/// The ground that birds sit on: dry land.
pub fn roosts(shell: &Shell, at: DVec3) -> Option<(DVec3, Vec3)> {
    let (ground, _) = shell.field().ground_at(at);
    let dry = shell.water_over(ground).is_none_or(|over| over < 0.0);
    dry.then(|| (ground, ground.narrow().direction_or(Vec3::Y)))
}

/// Somebody asked for another view or another hour, or throws a stone. Only the server listens.
#[derive(Clone, Copy, Debug)]
pub struct Asked {
    pub player: Entity,
    pub view: u32,
    pub later: bool,
    pub throws: bool,
}

pub struct Valley;

impl Game for Valley {
    const NAME: &'static str = "Valley";
    type Input = Input;

    fn register(world: &mut World) {
        das_physics::register(world);
        das_movement::register(world);
        das_ground::register(world);
        world.set_derived(Scans::read(&[LAND], SCANS).unwrap_or_default());
        das_weather::register(world);
        das_herds::register(world);
        das_birds::register(world);
        world.register::<Stone>();
        world.register::<Struck>();
        world.register::<Guest>();
    }

    fn prepare(world: &mut World) {
        das_ground::prepare(world);
    }

    fn act(world: &mut World, player: Entity, input: &Input, seconds: f32) {
        // Nobody walks before the land has arrived.
        let place = world.get::<Spot>(player).map_or(Entity::NONE, |spot| spot.place);
        if world.derived_before::<Lands>().is_none_or(|lands| lands.of(place).is_none()) {
            return;
        }
        let pressed = |button| input.buttons & button != 0;
        let (later, throws) = (pressed(button::LATER), pressed(button::THROW));
        if input.view != 0 || later || throws {
            world.tell(Asked { player, view: input.view, later, throws });
        }
        let wish = Wish {
            right: input.right,
            ahead: input.ahead,
            look_left: input.look_left,
            look_up: input.look_up,
            jump: pressed(button::JUMP),
            run: pressed(button::RUN),
            ..Wish::default()
        };
        walk(world, player, &wish, seconds);
    }
}
