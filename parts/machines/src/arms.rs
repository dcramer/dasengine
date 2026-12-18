//! Parts that move others: pistons, rotors and wheels.
//!
//! Such a part has an [`ArmKind`] on the entity of its kind. What it moves is a machine of its own that starts with one
//! part, the head, on top of the first. A joint holds the two together. So everything that works for machines works for
//! what an arm carries: it can be built on, walked on and broken.

use crate::{Machine, Machines, Part, PartOf, Why, build, found};
use das_entity::{Entity, World, component};
use das_forces::{Joint, joint, wake};
use das_math::{Quat, Vec3, atan2};
use das_place::{Place, Spot, between, cross_over};

component! {
    /// Makes a kind of part an arm. Goes on the same entity as its [`PartKind`](crate::PartKind).
    pub struct ArmKind: nearby {
        /// `das_forces::joint::SLIDER` for a piston, `HINGE` for a rotor. Both along the part's own up.
        moves: u32 = joint::SLIDER,
        /// The kind of the part on its end.
        head: u32 = 1,
        /// The least and the most, in metres or in radians. Without a limit if `low` is not below `high`.
        low: f32 = 0.0,
        high: f32 = 2.0,
        /// The fastest it moves, in metres or radians a second.
        speed: f32 = 0.5,
        /// The most force that it has, in newtons or newton metres.
        power: f32 = 50_000.0,
        /// Breaks off above this force. 0 if it never does.
        breaks: f32 = 0.0,
        spare: f32 = 0.0,
    }

    /// A working arm. It is inside the machine it is part of, tied to its part.
    pub struct Arm: nearby {
        /// What it moves. None after that broke off.
        head: Entity = Entity::NONE,
        joint: Entity = Entity::NONE,
        /// Where it should go, from `low` to `high`. For one without limits, how fast it should turn.
        goal: f32 = 0.0,
        /// As in its [`ArmKind`].
        moves: u32 = 0,
        low: f32 = 0.0,
        high: f32 = 0.0,
        speed: f32 = 0.0,
        spare: u32 = 0,
    }

    /// Where an arm holds a machine: tied to a part of that.
    pub struct ArmEnd {
        arm: Entity = Entity::NONE,
        joint: Entity = Entity::NONE,
    }
}

/// How quickly an arm nears its goal at the end, as a part of what is left in a second.
const SETTLES: f32 = 6.0;

/// Makes an arm of a part that was just built, with its head on top. Give the part's id. `Ok(None)` if it is no arm.
///
/// # Errors
/// If there is no room for the head. The part itself stays.
pub fn extend(world: &mut World, machine: Entity, id: u32) -> Result<Option<Entity>, Why> {
    let machines = world.refresh::<Machines>();
    let built = machines.of(machine).ok_or(Why::NoMachine)?;
    let Some(part) = built.part(id).copied() else { return Ok(None) };
    let Some(settings) = arm_kind(world, part.kind) else { return Ok(None) };
    let (middle, turn) = built.spot_of(&machines, &part).ok_or(Why::UnknownKind(part.kind))?;
    let kind = *machines.kind(part.kind).ok_or(Why::UnknownKind(part.kind))?;
    let head_number = settings.head as u16;
    let head_kind = *machines.kind(head_number).ok_or(Why::UnknownKind(head_number))?;
    let cell = built.cell_size();
    let up = turn.up();
    let top = middle + up * (f32::from(kind.high) * cell * 0.5);
    // Its lowest corner, so that its foot is in the middle of the top.
    let size = Vec3::new(head_kind.wide.into(), head_kind.high.into(), head_kind.deep.into()) * cell;
    let turned = turn.turn(size);
    let half = Vec3::new(turned.x.abs(), turned.y.abs(), turned.z.abs()) * 0.5;
    let low = top + up * (size.y * 0.5) - half;
    let [x, y, z] = low.to_array().map(|along| (along / cell).round() as i16);
    let (Some(spot), Some(place)) =
        (world.get::<Spot>(machine).copied(), world.get::<Place>(machine).copied())
    else {
        return Err(Why::NoMachine);
    };
    drop(machines);
    // In the same spot, with the same axes. So both have the same cells, and one more part always fits.
    let head = found(world, spot, place, cell, false);
    world.refresh::<Machines>();
    let on = Part { kind: head_number, x, y, z, turn: part.turn, color: part.color, ..Part::default() };
    let foot = match build(world, head, on) {
        Ok(foot) => foot,
        Err(why) => {
            world.despawn(head);
            world.refresh::<Machines>();
            return Err(why);
        }
    };
    // The axis of a joint is X.
    let axis = Quat::between(Vec3::X, up);
    let joint = world.spawn(Joint {
        a: head,
        b: machine,
        at_a: top,
        at_b: top,
        turn_a: axis,
        turn_b: axis,
        kind: settings.moves,
        low: settings.low,
        high: settings.high,
        power: settings.power,
        breaks: settings.breaks,
        // Half of a cell's diagonal is 0.71 of its side.
        clear: if cfg!(fault = "heads_grind_on_their_base") { 0.0 } else { cell * 0.8 },
        ..Joint::default()
    });
    let ArmKind { moves, low, high, speed, .. } = settings;
    let at = |place: Entity| Spot { at: top.wide(), turn, place };
    // Browsers hear of what is somewhere.
    world.insert(joint, at(machine));
    world.insert(joint, PartOf { part: id });
    let arm = world.spawn((
        at(machine),
        PartOf { part: id },
        Arm { head, joint, moves, low, high, speed, ..Arm::default() },
    ));
    world.spawn((at(head), PartOf { part: foot }, ArmEnd { arm, joint }));
    crate::prepare(world);
    Ok(Some(arm))
}

fn arm_kind(world: &World, number: u16) -> Option<ArmKind> {
    let mut all = world.view::<(&crate::PartKind, &ArmKind)>();
    all.find(|(_, (kind, _))| kind.number == u32::from(number)).map(|(_, (_, arm))| *arm)
}

/// The two ends of what is between an arm and its head, in the place that both are in. Works in a browser too.
pub fn ends_of(world: &World, arm: Entity) -> Option<[Spot; 2]> {
    let (own, at) = (world.get::<Arm>(arm)?, *world.get::<Spot>(arm)?);
    let (base, head) = (world.get::<Spot>(at.place)?, world.get::<Spot>(own.head)?);
    // Both machines have the same cells, so what is on top of the arm in one is the foot of the head in the other.
    let end = |of: &Spot| Spot {
        at: of.at + of.turn.turn(at.at.narrow()).wide(),
        turn: (of.turn * at.turn).normalized(),
        place: of.place,
    };
    (base.place == head.place).then(|| [end(base), end(head)])
}

/// How far out an arm is, in metres or in radians. `None` if it holds nothing.
pub fn reach_of(world: &World, arm: Entity) -> Option<f32> {
    let [from, to] = ends_of(world, arm)?;
    if world.get::<Arm>(arm)?.moves == joint::SLIDER {
        return Some(from.turn.up().dot((to.at - from.at).narrow()));
    }
    let ahead = from.turn.inverse().turn(to.turn.turn(Vec3::X));
    Some(atan2(-ahead.z, ahead.x))
}

/// The arm that a part of a machine is.
pub fn arm_of(world: &World, machine: Entity, part: u32) -> Option<Entity> {
    let mut all = world.view::<(&Arm, &PartOf, &Spot)>();
    all.find(|(_, (_, of, spot))| of.part == part && spot.place == machine).map(|(arm, _)| arm)
}

/// Tells an arm where to go. For one without limits, how fast to turn, in radians a second.
pub fn send(world: &mut World, arm: Entity, goal: f32) {
    if let Some(mut arm) = world.get_mut::<Arm>(arm)
        && goal.is_finite()
    {
        let Arm { low, high, speed, .. } = *arm;
        arm.goal = if low < high { goal.clamp(low, high) } else { goal.clamp(-speed.abs(), speed.abs()) };
    }
}

/// Moves all arms, and lets go of what broke off. Call it in every tick before `das_forces::step`.
pub fn work_arms(world: &mut World, seconds: f32) {
    let mut ends: Vec<(Entity, ArmEnd, Entity)> =
        world.view::<(&ArmEnd, &Spot)>().map(|(end, (of, spot))| (end, *of, spot.place)).collect();
    ends.sort_unstable_by_key(|(end, ..)| *end);
    let mut arms: Vec<(Entity, Arm, Entity)> =
        world.view::<(&Arm, &Spot)>().map(|(entity, (arm, spot))| (entity, *arm, spot.place)).collect();
    arms.sort_unstable_by_key(|(entity, ..)| *entity);
    // The arm is gone, so nothing holds the head any more. A joint that belonged to a lost part is gone already.
    for (end, of, head) in &ends {
        if world.get::<Arm>(of.arm).is_none() {
            #[cfg(not(fault = "heads_hang_on_nothing"))]
            world.despawn(of.joint);
            world.despawn(*end);
            wake(world, *head);
        }
    }
    for (entity, arm, base) in arms {
        if arm.head.is_none() {
            continue;
        }
        let end = ends.iter().find(|(_, of, _)| of.arm == entity).copied();
        let joint = world.get::<Joint>(arm.joint).copied();
        let (Some((_, _, head)), Some(mut joint)) = (end, joint) else {
            // The head is gone, or was torn off.
            world.despawn(arm.joint);
            if let Some((end, ..)) = end {
                world.despawn(end);
            }
            world.insert(entity, Arm { head: Entity::NONE, joint: Entity::NONE, ..arm });
            continue;
        };
        // Either side may be part of another piece now. Pieces keep the axes of the machine they came from.
        (joint.a, joint.b) = (head, base);
        if arm.head != head {
            world.insert(entity, Arm { head, ..arm });
        }
        // One of them went into another place first, such as onto a planet.
        let place_of = |who: Entity| world.get::<Spot>(who).map(|spot| spot.place);
        if let (Some(from), Some(to)) = (place_of(head), place_of(base))
            && from != to
            && let Some(spot) = world.get::<Spot>(head).copied()
            && let Some(mut place) = world.get::<Place>(head).copied()
        {
            let (spot, velocity) = cross_over(world, &spot, place.velocity, to);
            (place.velocity, place.spin) = (velocity, between(world, from, to).turn.turn(place.spin));
            world.insert(head, spot);
            world.insert(head, place);
        }
        let speed = if arm.low < arm.high {
            let left = reach_of(world, entity).map_or(0.0, |now| arm.goal - now);
            // Slower at the end, and never so fast that it passes its goal within a tick.
            let wanted = (left * SETTLES).clamp(-arm.speed, arm.speed);
            if left.abs() < 0.002 { 0.0 } else { wanted.clamp(-left.abs() / seconds, left.abs() / seconds) }
        } else {
            arm.goal
        };
        joint.speed = speed;
        if world.get::<Joint>(arm.joint) != Some(&joint) {
            world.insert(arm.joint, joint);
        }
    }
}

/// What an arm of a machine carries, and what that carries, and so on. With the machine itself first.
pub fn whole(world: &World, machine: Entity) -> Vec<Entity> {
    let mut all = vec![machine];
    let mut next = 0;
    while let Some(one) = all.get(next).copied() {
        next += 1;
        let mut more: Vec<Entity> = world
            .view::<(&Arm, &Spot)>()
            .filter(|(_, (_, spot))| spot.place == one)
            .map(|(_, (arm, _))| arm.head)
            .filter(|head| !head.is_none() && world.has::<Machine>(*head))
            .collect();
        more.sort_unstable();
        all.extend(more.into_iter().filter(|head| *head != machine));
        all.dedup();
        if all.len() > 1000 {
            break;
        }
    }
    all
}
