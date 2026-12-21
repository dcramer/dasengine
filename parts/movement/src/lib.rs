//! Moves people and creatures.
//!
//! "Up" is never assumed. It comes from the place. So the same
//! code walks in a turning ship, around a small planet and across a ceiling. Runs on the server, and in the
//! browser to guess the player's own movement.
//!
//! An entity needs a [`Spot`], a [`Walker`] and [`Legs`]. Its spot is where its feet are, and its rotation
//! says which way its body faces and which way is up for it. Where it looks also needs `Walker::pitch`.

mod climb;
mod eased;
mod ride;
mod shove;
mod step;

use das_entity::{Entity, World, component};
use das_math::{Quat, Vec3};
use das_place::{Inside, Place, Spot, cross_over, seen_from};

pub use climb::{clinging, way_on};
pub use eased::{EasedSteps, EasedView};
pub use ride::{
    Rider, Saddle, get_off, get_on, let_go, mount_of, own_what_is_ridden, ride, rider_of, saddle_near,
};
pub use shove::shove;
pub use step::{AFLOAT, walk, walk_all, wet};

component! {
    /// How something is moving.
    pub struct Walker: nearby predicted {
        /// Metres a second, along the axes of its place.
        velocity: Vec3 = Vec3::ZERO,
        /// Away from what it stands on or clings to. Zero in the air.
        surface: Vec3 = Vec3::ZERO,
        /// Up and down, in radians. Left and right turn the whole body.
        pitch: f32 = 0.0,
        /// Seconds since it last stood on or clung to something. 0 while it does.
        air_time: f32 = 0.0,
        /// From 0, standing, to 1, as low as it gets.
        crouch: f32 = 0.0,
        /// Seconds until it can cling again after letting go.
        letting_go: f32 = 0.0,
    }

    /// What a body can do.
    pub struct Legs: nearby {
        /// Metres from the feet to the top of the head. Creatures that cling should be as high as wide.
        height: f32 = 1.8,
        radius: f32 = 0.35,
        /// Metres from the feet to the eyes.
        eyes: f32 = 1.65,
        /// The part of its height that is left when crouching.
        crouched: f32 = 0.65,
        /// Metres a second.
        walk: f32 = 4.5,
        run: f32 = 7.0,
        creep: f32 = 2.2,
        /// How fast its speed changes, in metres a second each second.
        grip: f32 = 45.0,
        air_grip: f32 = 9.0,
        /// Metres a second. The speed when leaving the ground.
        jump: f32 = 4.6,
        /// Metres. What is lower than this is a step, not a wall.
        step: f32 = 0.45,
        /// Degrees. Anything steeper is a wall.
        steepest: f32 = 46.0,
        /// Can walk on walls and ceilings.
        clings: bool = false,
        spare_a: bool = false,
        spare_b: u16 = 0,
        /// How fast it can push itself where nothing pulls, or upwards with a jetpack. 0 if it cannot.
        thrust: f32 = 0.0,
        /// Radians a second. How fast its body turns when up changes.
        righting: f32 = 9.0,
        /// Metres a second in water. 0 if it sinks.
        swim: f32 = 3.2,
        /// How fast it loses what is quicker than it can run, in metres a second each second, as long as it goes on that way.
        /// A leap then carries on over the ground. 0 is as fast as `grip`.
        skids: f32 = 0.0,
    }

}

/// What someone wants to do in one tick. Make it from the game's own input.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Wish {
    /// From -1 to 1.
    pub right: f32,
    pub ahead: f32,
    /// Only where nothing pulls, in water, or with thrust.
    pub rise: f32,
    /// Radians in this tick. A change, not a direction, so that it still fits after up has changed.
    pub look_left: f32,
    pub look_up: f32,
    pub roll: f32,
    pub jump: bool,
    pub run: bool,
    pub crouch: bool,
    /// Hold on to walls and ceilings, for a body whose [`Legs`] cling. Without it such a body walks like any other.
    pub climb: bool,
}

/// Call once where the game registers its components. The browser needs the same.
pub fn register(world: &mut World) {
    world.register::<Walker>();
    world.register::<Legs>();
    world.register::<Inside>();
    world.register::<Saddle>();
    world.register::<Rider>();
}

impl Legs {
    /// How high the body is right now.
    pub fn height_at(&self, crouch: f32) -> f32 {
        self.height
            * (1.0 - crouch.clamp(0.0, 1.0) * (1.0 - self.crouched)).max(self.radius * 2.0 / self.height)
    }

    pub fn eyes_at(&self, crouch: f32) -> f32 {
        self.eyes * self.height_at(crouch) / self.height
    }
}

/// Straight up or down is where left and right stop meaning anything.
pub(crate) const STEEPEST_LOOK: f32 = 1.55;

/// The eyes: where they are and which way they look.
pub fn eyes(spot: &Spot, walker: &Walker, legs: &Legs) -> Spot {
    eyes_after(spot, walker, legs, 0.0, 0.0)
}

/// The eyes after looking left and up a little more. A browser shows that at once, before the next tick.
pub fn eyes_after(spot: &Spot, walker: &Walker, legs: &Legs, left: f32, up: f32) -> Spot {
    let pitch = (walker.pitch + up).clamp(-STEEPEST_LOOK, STEEPEST_LOOK);
    let turn = spot.turn * Quat::around(Vec3::Y, left) * Quat::around(Vec3::X, pitch);
    let at = spot.at + (spot.turn.up() * legs.eyes_at(walker.crouch)).wide();
    Spot { at, turn: turn.normalized(), place: spot.place }
}

/// Into a place that begins here, or out of the one we are in. Nothing jumps, seen from outside.
pub fn step_across(world: &World, who: Entity, spot: &mut Spot, walker: &mut Walker) {
    let volume = |space: &Inside| {
        let size = space.high - space.low;
        size.x * size.y * size.z
    };
    // A ship that lies at a station is next to it, and not in it. Of the two the smaller one counts.
    let ours = world.get::<Inside>(spot.place).map(volume);
    let around = world.get::<Spot>(spot.place).map(|around| around.place);
    let entered = world.view::<(&Inside, &Spot, &Place)>().filter(|(place, (space, outside, _))| {
        let beside = around == Some(outside.place) && ours.is_some_and(|ours| volume(space) < ours);
        #[cfg(fault = "no_way_from_ship_to_ship")]
        let beside = false;
        (outside.place == spot.place || beside)
            && *place != who
            && *place != spot.place
            && space.holds(seen_from(world, spot, *place).0, 0.0)
    });
    let entered = entered.min_by(|a, b| volume(a.1.0).total_cmp(&volume(b.1.0)).then(a.0.cmp(&b.0)));
    let to = if let Some((place, _)) = entered {
        place
    } else if world.get::<Inside>(spot.place).is_some_and(|space| !space.holds(spot.at, 0.1)) {
        world.get::<Spot>(spot.place).map_or(Entity::NONE, |around| around.place)
    } else {
        return;
    };
    let turned = das_place::between(world, spot.place, to).turn;
    (*spot, walker.velocity) = cross_over(world, spot, walker.velocity, to);
    walker.surface = turned.turn(walker.surface);
}
