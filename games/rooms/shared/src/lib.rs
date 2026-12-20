//! Rooms, the first sample: walk about a yard, climb its stairs, and step into a room that turns.

use das_entity::{Entity, World, component};
use das_game::Game;
use das_math::Vec3;
use das_movement::{Wish, walk};
use das_physics::{Shapes, Solid};
use das_place::Spot;
use std::{collections::BTreeMap, sync::LazyLock};

component! {
    /// One tick's wish. Looking is a change, not a direction, so that it still fits after stepping into a
    /// place that is turned differently.
    pub struct Input {
        right: f32 = 0.0,
        ahead: f32 = 0.0,
        look_left: f32 = 0.0,
        look_up: f32 = 0.0,
        /// See [`button`].
        buttons: u32 = 0,
    }

    /// Somebody who walks about, and the colour of their coat.
    pub struct Guest: nearby {
        color: Vec3 = Vec3::new(1.0, 1.0, 1.0),
    }

    /// A scanned rock. People bump into the boxes that the import made for it.
    pub struct Rock: nearby {
        /// How many times as large as the scan.
        size: f32 = 1.0,
    }
}

pub mod button {
    pub const JUMP: u32 = 1;
    pub const RUN: u32 = 2;
    pub const CROUCH: u32 = 4;
}

/// What imported models are made of, for whoever bumps into them.
static SHAPES: LazyLock<Shapes> =
    LazyLock::new(|| Shapes::read(include_str!("../yard.solids")).unwrap_or_default());

pub struct Rooms;

impl Game for Rooms {
    const NAME: &'static str = "Rooms";
    type Input = Input;

    fn register(world: &mut World) {
        das_physics::register(world);
        das_movement::register(world);
        das_doors::register(world);
        das_incidents::register(world);
        das_behaviours::register(world);
        world.register::<Rock>();
        world.register::<Guest>();
    }

    /// Rocks are not sent box by box: both sides know the file.
    fn prepare(world: &mut World) {
        let mut solids = BTreeMap::<Entity, Vec<Solid>>::new();
        for (_, (spot, rock)) in world.view::<(&Spot, &Rock)>() {
            let at: Vec3 = spot.at.narrow();
            let found = SHAPES.placed("rock", at, spot.turn, rock.size);
            solids.entry(spot.place).or_default().extend(found.unwrap_or_default());
        }
        for (place, solids) in solids {
            if world.list::<Solid>(place) != solids {
                world.list_set(place, &solids);
            }
        }
    }

    fn act(world: &mut World, player: Entity, input: &Input, seconds: f32) {
        let pressed = |button| input.buttons & button != 0;
        let wish = Wish {
            right: input.right,
            ahead: input.ahead,
            look_left: input.look_left,
            look_up: input.look_up,
            jump: pressed(button::JUMP),
            run: pressed(button::RUN),
            crouch: pressed(button::CROUCH),
            ..Wish::default()
        };
        walk(world, player, &wish, seconds);
    }
}
