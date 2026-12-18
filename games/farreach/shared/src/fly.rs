//! Flying. The server and the pilot's browser both run this, so the ship answers at once.

use crate::{Helm, Input, Pilot, bow, kinds, seat};
use das_entity::{Entity, World};
use das_forces::{Driven, Mass};
use das_machines::{Built, Machines, Steering, air_on};
use das_math::{Quat, Vec3};
use das_movement::Walker;
use das_place::{Place, Spot, gravity_at};

/// Newtons of one engine, away from its nozzle.
const ENGINE: f32 = 240_000.0;
/// The part of all engines together that small nozzles can give in any direction.
const SIDEWAYS: f32 = 0.6;
/// Newton metres that turn the ship.
const TWIST: f32 = 900_000.0;
/// Metres a second. Engines give up beyond this.
const FASTEST: f32 = 140.0;
/// Radians a second for each radian that the pilot looks aside.
const FOLLOWS: f32 = 2.2;
const FASTEST_TURN: f32 = 1.2;
/// How far a pilot can look aside before the ship has to follow.
const LOOK: f32 = 1.1;
/// How far a helm can be reached from, in metres.
const ARM: f32 = 2.2;

/// The ship that someone flies, and the helm they sit at.
pub fn flies(world: &World, player: Entity) -> Option<(Entity, Spot)> {
    let helm = world.get::<Pilot>(player)?.helm;
    let spot = world.get::<Helm>(helm).and_then(|_| world.get::<Spot>(helm))?;
    Some((spot.place, *spot))
}

/// The helm that someone could sit down at.
pub fn helm_near(world: &World, player: Entity) -> Option<Entity> {
    let spot = world.get::<Spot>(player)?;
    let taken = |helm: Entity| world.view::<&Pilot>().any(|(who, pilot)| who != player && pilot.helm == helm);
    let near = world.view::<(&Helm, &Spot)>().filter(|(_, (_, helm))| helm.place == spot.place);
    let near = near.map(|(helm, (_, theirs))| (helm, theirs.at.distance(spot.at)));
    let near = near.filter(|(helm, far)| *far < f64::from(ARM) && !taken(*helm));
    near.min_by(|a, b| a.1.total_cmp(&b.1).then(a.0.cmp(&b.0))).map(|(helm, _)| helm)
}

pub fn sit_or_stand(world: &mut World, player: Entity) {
    let new = if let Some((ship, _)) = flies(world, player) {
        if let Some(mut driven) = world.get_mut::<Driven>(ship) {
            (driven.force, driven.twist) = (Vec3::ZERO, Vec3::ZERO);
        }
        Pilot::default()
    } else {
        Pilot { helm: helm_near(world, player).unwrap_or(Entity::NONE), ..Pilot::default() }
    };
    world.insert(player, new);
}

/// How hard a ship can push itself along each of its axes, forwards and back.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Power {
    pub more: Vec3,
    pub less: Vec3,
}

pub fn power(built: &Built) -> Power {
    let (mut more, mut less, mut all) = (Vec3::ZERO, Vec3::ZERO, 0.0);
    for part in built.parts().iter().filter(|part| part.kind == kinds::ENGINE) {
        let push = das_machines::turn(part.turn).forward() * ENGINE;
        more += push.max(Vec3::ZERO);
        less += (-push).max(Vec3::ZERO);
        all += ENGINE;
    }
    let sideways = Vec3::new(1.0, 1.0, 1.0) * (all * SIDEWAYS);
    Power { more: more + sideways, less: less + sideways }
}

/// How far a driver can look aside. Nothing has to follow.
const LOOK_ABOUT: f32 = 2.4;

/// Whether it drives on wheels. With an engine it flies, and the wheels are for landing.
pub fn rolls(world: &World, ship: Entity) -> bool {
    let Some(machines) = world.derived_before::<Machines>() else { return false };
    let has = |built: &Built, kinds: &[u16]| built.parts().iter().any(|part| kinds.contains(&part.kind));
    machines
        .of(ship)
        .is_some_and(|built| has(built, &[kinds::WHEEL, kinds::FRONT_WHEEL]) && !has(built, &[kinds::ENGINE]))
}

/// Lets a player at a helm fly for one tick. Returns whether they do.
pub fn steer(world: &mut World, player: Entity, input: &Input, seconds: f32) -> bool {
    let Some((ship, helm)) = flies(world, player) else { return false };
    let Some(old) = world.get::<Pilot>(player).copied() else { return false };
    let mut pilot = old;
    let bow = bow(&helm);
    // Along the axes of the helm.
    let spin = match (world.get::<Spot>(ship), world.get::<Place>(ship)) {
        (Some(spot), Some(place)) => (spot.turn * bow).inverse().turn(place.spin),
        _ => Vec3::ZERO,
    };
    // What the ship has turned, the pilot no longer needs to look aside.
    pilot.left = (pilot.left + input.look_left - spin.y * seconds).clamp(-LOOK, LOOK);
    pilot.up = (pilot.up + input.look_up - spin.x * seconds).clamp(-LOOK, LOOK);
    if rolls(world, ship) {
        pilot.left = (old.left + input.look_left).clamp(-LOOK_ABOUT, LOOK_ABOUT);
        pilot.up = (old.up + input.look_up).clamp(-LOOK, LOOK);
        let Steering { turned, .. } = world.get_or_default(ship);
        let (ahead, right, brake) = (input.ahead, input.right, input.rise.max(0.0));
        world.insert(ship, Steering { ahead, right, brake, turned, front: bow.forward() });
        sit(world, player, &helm, pilot);
        return true;
    }
    let wish = Vec3::new(input.right, input.rise, -input.ahead);
    let turning = Vec3::new(pilot.up, pilot.left, 0.0) * FOLLOWS + Vec3::Z * (input.roll * 0.9);
    drive(world, ship, bow, wish.shortened_to(1.0), turning.shortened_to(FASTEST_TURN), seconds);
    sit(world, player, &helm, pilot);
    true
}

/// Keeps whoever steers in their seat, looking where they look.
fn sit(world: &mut World, player: Entity, helm: &Spot, pilot: Pilot) {
    let seat = seat(helm);
    let turn = (seat.turn * Quat::around(Vec3::Y, pilot.left)).normalized();
    if let Some(mut spot) = world.get_mut::<Spot>(player) {
        *spot = Spot { turn, ..seat };
    }
    if let Some(mut walker) = world.get_mut::<Walker>(player) {
        *walker = Walker { pitch: pilot.up, ..Walker::default() };
    }
    world.insert(player, pilot);
}

/// Sets what the engines of a ship do. `wish` and `turning` are along the axes of `bow`. Where there is no wish, the
/// ship brakes.
pub fn drive(world: &mut World, ship: Entity, bow: Quat, wish: Vec3, turning: Vec3, seconds: f32) {
    let Some(machines) = world.derived_before::<Machines>() else { return };
    let (Some(built), Some(spot), Some(place), Some(mass), Some(driven)) = (
        machines.of(ship),
        world.get::<Spot>(ship).copied(),
        world.get::<Place>(ship).copied(),
        world.get::<Mass>(ship).copied(),
        world.get::<Driven>(ship).copied(),
    ) else {
        return;
    };
    let back = spot.turn.inverse();
    let (power, wish) = (power(built), bow.turn(wish).to_array());
    let velocity = back.turn(driven.velocity).to_array();
    let middle = spot.at + spot.turn.turn(mass.middle).wide();
    let pull = back.turn(gravity_at(world, spot.place, middle)).to_array();
    let (more, less) = (power.more.to_array(), power.less.to_array());
    let air = air_on(world, ship, seconds).unwrap_or_default();
    let blown = air.force.to_array();
    let force: [f32; 3] = std::array::from_fn(|i| {
        let fast = velocity[i] * wish[i].signum() > FASTEST;
        let wanted = if wish[i].abs() > 0.02 {
            if fast { 0.0 } else { wish[i] * if wish[i] > 0.0 { more[i] } else { less[i] } }
        } else {
            // Not harder than stops it in this tick, or it would shake.
            -velocity[i] * mass.kilograms * (1.6_f32).min(1.0 / seconds)
        };
        // Wings carry a part of it. What holds the ship back, engines have to beat only where it should not slow down.
        let helps = if wish[i].abs() > 0.02 { 0.0 } else { blown[i] };
        (wanted - pull[i] * mass.kilograms - helps).clamp(-less[i], more[i])
    });
    let missing = (bow.turn(turning) - back.turn(place.spin)).to_array();
    let (inertia, turned) = (mass.inertia.to_array(), air.twist.to_array());
    let twist: [f32; 3] =
        std::array::from_fn(|i| (missing[i] * inertia[i] * 6.0 - turned[i]).clamp(-TWIST, TWIST));
    let new = Driven { force: Vec3::from_array(force), twist: Vec3::from_array(twist), ..driven };
    if new != driven {
        world.insert(ship, new);
    }
}
