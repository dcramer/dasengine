//! What air does to a machine: it holds back what is broad, and wings carry.

use crate::{
    Built, Machine, Machines, PartKind,
    wheels::{drive, wheel_kinds},
};
use das_entity::{Entity, World, component};
use das_forces::{Blown, Driven, Mass, Moving};
use das_math::{Vec3, atan2, exp, sin};
use das_place::{Place, Spot};
use std::collections::BTreeMap;

component! {
    /// A place with air in it. On a planet it gets thinner with height.
    pub struct Air: nearby {
        /// Kilograms in a cubic metre, where it is densest.
        density: f32 = 1.2,
        /// Metres from the middle of a planet to where that is. 0 for a flat place or a hall, where it is the same
        /// everywhere.
        ground: f32 = 0.0,
        /// After so many metres up, a third of it is left.
        thins: f32 = 400.0,
        /// Metres a second, along the axes of the place.
        wind: Vec3 = Vec3::ZERO,
    }

    /// Makes a kind of part a wing. Goes on the same entity as its [`PartKind`]. It lies flat, so its thin side is
    /// along its own up.
    pub struct WingKind: nearby {
        /// Square metres. More than the part really has lets small wings carry heavy ships.
        area: f32 = 4.0,
        /// Its front is tipped up by this many radians, so it already carries when it flies straight ahead.
        tipped: f32 = 0.05,
    }
}

/// How much a box of 1 square metre holds the air back.
const BLUNT: f32 = 0.9;
/// Lift for each radian that a wing is tipped against the air.
const LIFTS: f32 = 4.5;
/// Tipped further than this, a wing stalls. Radians.
const STALLS: f32 = 0.27;
/// Slower than this, nothing is worth working out. Metres a second.
const STILL: f32 = 0.05;

/// How dense the air is at a point of a place.
pub fn density(air: &Air, at: Vec3) -> f32 {
    if air.ground <= 0.0 {
        return air.density;
    }
    let high = (at.length() - air.ground).max(0.0) / air.thins.max(1.0);
    // Beyond that there is so little that nobody feels it.
    if high > 7.0 { 0.0 } else { air.density * exp(-high) }
}

/// What a wing gets for one pascal and square metre: along the flow, and across it. `tipped` is how far it is turned
/// against the air.
fn wing(tipped: f32) -> (f32, f32) {
    let flat = sin(tipped);
    // A flat board, which every wing is when it has stalled.
    let (board_back, board_up) = (2.0 * flat * flat + 0.03, sin(2.0 * tipped));
    let up = LIFTS * tipped;
    let (wing_back, wing_up) = (0.025 + 0.05 * up * up, up);
    // It does not stop carrying from one moment to the next.
    let stalled = ((tipped.abs() - STALLS) / 0.12).clamp(0.0, 1.0);
    #[cfg(fault = "wings_never_stall")]
    let stalled = 0.0 * stalled;
    (wing_back + (board_back - wing_back) * stalled, wing_up + (board_up - wing_up) * stalled)
}

/// What air does to a machine that moves through it: newtons at the point where it balances, and newton metres. All of
/// it, and the movement, is along the machine's own axes. `velocity` is against the air.
pub fn in_air(
    built: &Built,
    machines: &Machines,
    wings: &BTreeMap<u16, WingKind>,
    density: f32,
    velocity: Vec3,
    spin: Vec3,
    seconds: f32,
) -> Blown {
    let mut sum = Blown::default();
    let mut add = |at: Vec3, force: Vec3| {
        sum.force += force;
        sum.twist += at.cross(force);
    };
    // Never so hard that it would turn a movement round, or light things would shake.
    let most = |fast: f32, share: f32| fast * built.kilograms * share / seconds;
    for (axis, (area, middle)) in built.sides().into_iter().enumerate() {
        let at = middle - built.middle;
        let there = velocity + spin.cross(at);
        let along = there.to_array()[axis];
        let hard = (0.5 * density * BLUNT * area * along.abs() * there.length()).min(most(along.abs(), 0.3));
        let mut force = [0.0; 3];
        force[axis] = -hard * along.signum();
        add(at, Vec3::from_array(force));
    }
    if !wings.is_empty() {
        for part in built.parts() {
            let Some(kind) = wings.get(&part.kind) else { continue };
            let Some((at, turn)) = built.spot_of(machines, part) else { continue };
            let at = at - built.middle;
            let there = velocity + spin.cross(at);
            let (up, ahead) = (turn.up(), turn.forward());
            // Air that goes along a wing does nothing to it.
            let flow = there - turn.right() * there.dot(turn.right());
            let fast = flow.length();
            if fast < STILL {
                continue;
            }
            let way = flow / fast;
            let front = way.dot(ahead);
            let tipped = atan2(-way.dot(up), front.abs()) + kind.tipped * front;
            let (back, lift) = wing(tipped);
            let push = 0.5 * density * kind.area * fast * fast;
            let across = (up - way * up.dot(way)).direction_or(Vec3::ZERO);
            let force = across * (push * lift) - way * (push * back);
            add(at, force.shortened_to(most(fast, 0.3)));
        }
    }
    // Whatever is long and turns has to push air aside with its ends.
    let ends = built.radius * built.radius * built.radius * 0.1;
    let sides: f32 = built.sides().iter().map(|(area, _)| area).sum();
    let slows = 0.5 * density * BLUNT * sides * ends * spin.length();
    let inertia = built.inertia.to_array();
    let turning = spin.to_array();
    let twist: [f32; 3] = std::array::from_fn(|i| -turning[i] * slows.min(inertia[i] * 0.3 / seconds));
    sum.twist += Vec3::from_array(twist);
    sum
}

/// The kinds of parts that are wings.
fn wings(world: &World) -> BTreeMap<u16, WingKind> {
    world.view::<(&WingKind, &PartKind)>().map(|(_, (wing, kind))| (kind.number as u16, *wing)).collect()
}

/// What the air of its place does to one machine now. `None` if that is nothing. An autopilot that knows it does not
/// climb when wings carry its ship.
pub fn air_on(world: &World, machine: Entity, seconds: f32) -> Option<Blown> {
    let machines = world.derived_before::<Machines>()?;
    felt(world, &machines, &wings(world), machine, seconds)
}

fn felt(
    world: &World,
    machines: &Machines,
    wings: &BTreeMap<u16, WingKind>,
    machine: Entity,
    seconds: f32,
) -> Option<Blown> {
    let (spot, place) = (world.get::<Spot>(machine)?, world.get::<Place>(machine)?);
    let (air, built) = (world.get::<Air>(spot.place)?, machines.of(machine)?);
    let (driven, moving) = (world.get::<Driven>(machine), world.get::<Moving>(machine));
    let asleep = moving.is_some_and(Moving::is_asleep) && !driven.is_some_and(Driven::drives);
    if asleep || !world.has::<Mass>(machine) {
        return None;
    }
    let velocity = driven.map(|driven| driven.velocity).or(moving.map(|moving| moving.velocity))?;
    let density = density(air, spot.at.narrow());
    let (back, against) = (spot.turn.inverse(), velocity - air.wind);
    let spin = back.turn(place.spin);
    let moves = against.length() > STILL || spin.length() > 1e-3;
    (density > 1e-3 && moves)
        .then(|| in_air(built, machines, wings, density, back.turn(against), spin, seconds))
}

/// Lets the air of every place with [`Air`] work on the machines in it, and the ground on those with wheels. Call it on both sides after the pilots have
/// said what they want: on the server before `das_forces::step`, and in `Game::guess` before `das_forces::glide`.
pub fn blow(world: &mut World, seconds: f32) {
    let wings = wings(world);
    let Some(machines) = world.derived_before::<Machines>() else { return };
    let rolling = wheel_kinds(world);
    let mut all: Vec<(Entity, Option<Blown>)> = Vec::new();
    let mut every: Vec<Entity> = world.view::<&Machine>().map(|(machine, _)| machine).collect();
    every.sort_unstable();
    for machine in every {
        let new = felt(world, &machines, &wings, machine, seconds);
        let new = drive(world, &machines, &rolling, machine, new, seconds);
        if new.as_ref() != world.get::<Blown>(machine) {
            all.push((machine, new));
        }
    }
    for (machine, new) in all {
        match new {
            Some(new) => _ = world.insert(machine, new),
            None => _ = world.remove::<Blown>(machine),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wing_carries_until_it_stalls() {
        let up = |degrees: f32| wing(degrees.to_radians()).1;
        assert!(up(0.0).abs() < 1e-6 && up(5.0) > 0.35 && up(14.0) > 1.0);
        assert!(up(25.0) < up(14.0) && up(90.0).abs() < 0.01, "a board across the wind carries nothing");
        assert!((up(-8.0) + up(8.0)).abs() < 1e-6, "upside down it is the same");
        let back = |degrees: f32| wing(degrees.to_radians()).0;
        assert!(back(3.0) < 0.05 && back(90.0) > 1.9);
    }

    #[test]
    fn air_gets_thinner() {
        let air = Air { ground: 600.0, thins: 100.0, ..Air::default() };
        assert_eq!(density(&air, Vec3::Y * 500.0), 1.2);
        assert!((density(&air, Vec3::X * 700.0) - 1.2 / std::f32::consts::E).abs() < 1e-3);
        assert_eq!(density(&air, Vec3::X * 2000.0), 0.0);
    }
}
