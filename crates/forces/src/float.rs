//! What water does to whatever is in it: it carries it, holds it back and puts it upright.

use crate::{Mass, Moving, step::Weight};
use das_entity::{Entity, World};
use das_math::{DVec3, Vec3};
use das_physics::{Collider, form, water_flow, water_over};
use das_place::{Inside, Spot};

/// Kilograms in a cubic metre of water.
const WATER: f32 = 1000.0;
/// The part of its box that a hull keeps dry.
const HULL: f32 = 0.4;
/// The part of the speed of the water it pushes away that it loses in a second.
const HOLDS: f32 = 1.4;

/// All that water does to one thing in one tick.
pub(crate) struct Lift {
    /// Newtons, and newton metres around where it balances.
    force: Vec3,
    twist: Vec3,
    /// Kilograms of water that it pushes away.
    pushed: f32,
    /// Where the water goes.
    flow: Vec3,
}

impl Lift {
    pub fn act(&self, moving: &mut Moving, weight: &Weight, seconds: f32) {
        moving.velocity += self.force * (weight.lightness * seconds);
        moving.spin += weight.loose.of(self.twist) * seconds;
        // Written so that it can only slow down, however light the thing is.
        let keeps = 1.0 / (1.0 + HOLDS * self.pushed * weight.lightness * seconds);
        // It slows down until it goes with the water.
        moving.velocity = self.flow + (moving.velocity - self.flow) * keeps;
        moving.spin = moving.spin * keeps;
    }
}

/// The box around something, from its spot along its own axes, and how much of the box is dry.
fn hull(world: &World, who: Entity) -> Option<(Vec3, Vec3, f32)> {
    if let Some(inside) = world.get::<Inside>(who) {
        return Some((inside.low, inside.high, HULL));
    }
    let collider = world.get::<Collider>(who)?;
    let part = match collider.form {
        form::BALL => 0.52,
        form::CYLINDER | form::CAPSULE => 0.78,
        form::WEDGE => 0.5,
        _ => 1.0,
    };
    let half = collider.size * 0.5;
    Some((collider.middle - half, collider.middle + half, part))
}

/// `None` for what is dry. The box is cut into eight, so that it lies level when it floats.
pub(crate) fn lift(
    world: &World,
    who: Entity,
    spot: &Spot,
    mass: &Mass,
    gravity: Vec3,
    middle: DVec3,
) -> Option<Lift> {
    if mass.floats < 0.0 {
        return None;
    }
    let over = water_over(world, spot.place, middle)?;
    let (low, high, part) = hull(world, who)?;
    let size = high - low;
    if over < -size.length() || !size.is_finite() {
        return None;
    }
    let volume = if mass.floats > 0.0 { mass.floats } else { size.x * size.y * size.z * part };
    let up = (-gravity).direction()?;
    let own = spot.turn.inverse().turn(up).abs();
    // How far each of the eight reaches up and down from its middle.
    let reach = (size * 0.25).dot(own).max(1e-3);
    let mut lift = Lift { force: Vec3::ZERO, twist: Vec3::ZERO, pushed: 0.0, flow: Vec3::ZERO };
    for i in 0..8 {
        let along = |bit: i32, low: f32, size: f32| low + size * if i & bit == 0 { 0.25 } else { 0.75 };
        let at = Vec3::new(along(1, low.x, size.x), along(2, low.y, size.y), along(4, low.z, size.z));
        let at = spot.at + spot.turn.turn(at).wide();
        let over = water_over(world, spot.place, at)?;
        let under = (0.5 + over / (reach * 2.0)).clamp(0.0, 1.0);
        if under > 0.0 {
            let pushed = volume * 0.125 * under * WATER;
            let force = gravity * -pushed;
            lift.force += force;
            lift.twist += (at - middle).narrow().cross(force);
            lift.pushed += pushed;
        }
    }
    lift.flow = water_flow(world, spot.place, middle);
    (lift.pushed > 0.0).then_some(lift)
}
