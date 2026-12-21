//! Cameras that are not in somebody's eyes.
//!
//! [`Follow`] stands behind a person, a vehicle or a creature. Nothing comes between them, because it moves in as soon as
//! something would. [`Shake`] is for explosions, landings and engines. [`Director`] is for those who only watch: it finds
//! where something happens. All are only for the picture: keep them in the view,
//! call their `step` once for each picture, and ask them in `View::camera`. `View::sees_itself` then draws the player's own
//! body. Rooms does all of it.

mod director;

pub use director::{Director, Seen};

use das_entity::{Entity, World};
use das_math::{Quat, Vec3, exp, sin};
use das_physics::{Form, Space, What};
use das_place::Spot;

/// Part of the way that is left after some time, for something that comes closer ever more slowly.
fn left_after(seconds: f32, slowness: f32) -> f32 {
    if slowness <= 0.0 { 0.0 } else { exp(-seconds.max(0.0) / slowness) }
}

/// A camera behind something.
#[derive(Clone, Copy, Debug)]
pub struct Follow {
    /// Where it stands, seen from what it follows: to the right, up and back, in metres.
    pub offset: Vec3,
    /// Free room that it needs around it. More than the distance at which the picture starts, or corners show inside walls.
    pub room: f32,
    /// Seconds until it is most of the way back after something was between them.
    pub returns: f32,
    /// Seconds that it turns behind. 0 for people, who aim with it, and about 0.2 for vehicles.
    pub late: f32,
    /// What may not be between them: [`layer`](das_physics::layer)s.
    pub layers: u32,
    /// Looks past the other side where this one has no room, as in a door or next to a wall. For cameras over a shoulder.
    pub swaps: bool,
    /// Where it is just now. Leave this to the camera.
    pub now: Now,
}

#[derive(Clone, Copy, Debug)]
pub struct Now {
    /// How much of the way back it has.
    part: f32,
    /// How it is turned, and in which place.
    turned: Option<(Entity, Quat)>,
    /// From 1, the side it was given, to -1, the other one, and which of them it goes to.
    side: f32,
    to: f32,
}

impl Default for Now {
    fn default() -> Self {
        Self { part: 1.0, turned: None, side: 1.0, to: 1.0 }
    }
}

impl Default for Follow {
    fn default() -> Self {
        Self {
            offset: Vec3::new(0.45, 0.25, 2.8),
            room: 0.2,
            returns: 0.35,
            late: 0.0,
            layers: das_physics::layer::SOLID,
            swaps: false,
            now: Now::default(),
        }
    }
}

impl Follow {
    /// `eyes` is what it looks past, and turned the way that `who` looks. Straight from the player's hands, so that a turn
    /// shows at once.
    pub fn spot(&self, world: &World, eyes: &Spot, who: Entity) -> Spot {
        let turn = match self.now.turned {
            Some((place, turned)) if place == eyes.place && self.late > 0.0 => turned,
            _ => eyes.turn,
        };
        let way = turn.turn(self.beside(self.now.side));
        let way = way * self.now.part.min(self.free(world, eyes, way, who));
        Spot { at: eyes.at + way.wide(), turn, place: eyes.place }
    }

    /// Once for each picture, with the seconds since the last one.
    pub fn step(&mut self, world: &World, eyes: &Spot, who: Entity, seconds: f32) {
        let seconds = if seconds.is_finite() { seconds } else { 0.0 };
        self.now.turned = Some(match self.now.turned {
            // Somebody who steps into a ship goes on looking where they looked.
            Some((place, turned)) => {
                let turned = if place == eyes.place {
                    turned
                } else {
                    das_place::between(world, place, eyes.place).turn * turned
                };
                (eyes.place, eyes.turn.blend(turned, left_after(seconds, self.late)).normalized())
            }
            None => (eyes.place, eyes.turn),
        });
        let turn = self.now.turned.map_or(eyes.turn, |(_, turned)| turned);
        if self.swaps {
            let free = |side: f32| self.free(world, eyes, turn.turn(self.beside(side)), who);
            // Only for much more room, so that it does not go to and fro.
            if free(self.now.to) < 0.6 && free(-self.now.to) > free(self.now.to) + 0.25 {
                self.now.to = -self.now.to;
            }
            self.now.side = self.now.to + (self.now.side - self.now.to) * left_after(seconds, 0.12);
        }
        let free = self.free(world, eyes, turn.turn(self.beside(self.now.side)), who);
        self.now.part = if free < self.now.part {
            free
        } else {
            free + (self.now.part - free) * left_after(seconds, self.returns)
        };
    }

    /// Forgets where it was, after a jump to somewhere else.
    pub fn cut(&mut self) {
        self.now = Now::default();
    }

    fn beside(&self, side: f32) -> Vec3 {
        Vec3::new(self.offset.x * side, self.offset.y, self.offset.z)
    }

    /// How much of the way back is free.
    fn free(&self, world: &World, eyes: &Spot, way: Vec3, who: Entity) -> f32 {
        if cfg!(fault = "cameras_go_through_walls") {
            return 1.0;
        }
        if way.length_squared() <= 0.0 || !way.length_squared().is_finite() {
            return 1.0;
        }
        let form = Form::ball(self.room);
        let hit = world
            .derived_before::<Space>()
            .and_then(|space| space.sweep(world, form, eyes, way, What::layers(self.layers).but(who)));
        hit.map_or(1.0, |hit| hit.part)
    }
}

/// A picture that shakes.
#[derive(Clone, Copy, Debug, Default)]
pub struct Shake {
    /// From 0 to 1. What is seen grows faster than this, so that small blows add up to a strong one.
    amount: f32,
    time: f32,
}

/// Seconds for the strongest shake to end.
const LASTS: f32 = 1.1;

impl Shake {
    /// 0.2 is a heavy landing, and 0.8 an explosion next to you.
    pub fn add(&mut self, amount: f32) {
        if amount.is_finite() {
            self.amount = (self.amount + amount).clamp(0.0, 1.0);
        }
    }

    pub fn step(&mut self, seconds: f32) {
        if seconds.is_finite() {
            // Starting again keeps the numbers small, and nobody sees it while nothing shakes.
            self.time = if self.amount > 0.0 { self.time + seconds } else { 0.0 };
            self.amount = (self.amount - seconds.max(0.0) / LASTS).max(0.0);
        }
    }

    /// Comes after the camera's own turn: `spot.turn = spot.turn * shake.turn(1.0)`. `strength` can be a setting, because
    /// shaking makes some people ill.
    pub fn turn(&self, strength: f32) -> Quat {
        let much = self.amount * self.amount * 0.06 * strength.clamp(0.0, 1.0);
        // Three rhythms that never meet, on each axis others.
        let swing = |a: f32, b: f32| (sin(self.time * a) + sin(self.time * b + a)) * 0.5 * much;
        Quat::around(Vec3::X, swing(41.0, 67.0))
            * Quat::around(Vec3::Y, swing(37.0, 59.0))
            * Quat::around(Vec3::Z, swing(31.0, 53.0) * 1.4)
    }
}
