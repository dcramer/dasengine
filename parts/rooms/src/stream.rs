//! What a stream of air does.

use crate::{Leak, Rooms};
use das_entity::{Entity, World};
use das_forces::{Blown, Mass};
use das_machines::Machine;
use das_math::Vec3;
use das_physics::Collider;
use das_place::Spot;

/// Air is never faster than this, in metres a second.
const FASTEST: f32 = 200.0;
/// Further from a hole than this, nobody feels it. Metres.
const FAR: f32 = 15.0;
/// Less than this moves nothing. Metres a second.
const STILL: f32 = 0.5;

/// How fast the air is at a point of a machine, along its axes. Near a hole all of it goes there, from every side, and
/// on the other side out of it.
pub fn wind_at(world: &World, machine: Entity, at: Vec3) -> Vec3 {
    let leaks = world.list::<Leak>(machine);
    if leaks.is_empty() || !at.is_finite() {
        return Vec3::ZERO;
    }
    let Some(rooms) = world.derived_before::<Rooms>() else { return Vec3::ZERO };
    let own = rooms.of(machine).and_then(|map| map.room_at(at)).map_or(0, |room| room as u32 + 1);
    let one = |leak: &Leak| {
        let off = leak.at - at;
        let far = off.length();
        let before = off.dot(leak.way) >= 0.0;
        // Nothing is sucked out of a room next to it.
        if far > FAR || leak.flow <= 0.0 || (before && own != leak.room) {
            return Vec3::ZERO;
        }
        // Through half a ball around the hole goes as much as through the hole.
        let ball = (std::f32::consts::TAU * far * far).max(leak.area.max(0.01));
        let way = if before {
            off.direction_or(leak.way)
        } else {
            (leak.way - off * (1.0 / far.max(1e-3))).direction_or(leak.way)
        };
        way * (leak.flow / ball).min(FASTEST)
    };
    leaks.iter().map(one).fold(Vec3::ZERO, |sum, one| sum + one)
}

/// How much faster a stream makes something in some seconds. `velocity` is how fast it goes along the axes of the machine,
/// `area` how large it looks in square metres, and `strong` how much harder it pulls than in reality.
pub fn drag(
    world: &World,
    machine: Entity,
    at: Vec3,
    velocity: Vec3,
    (kilograms, area): (f32, f32),
    strong: f32,
    seconds: f32,
) -> Vec3 {
    let wind = wind_at(world, machine, at);
    if wind.length() < STILL {
        return Vec3::ZERO;
    }
    let against = wind - velocity;
    let more = 0.5 * 1.2 * area * strong * against.length() / kilograms.max(0.1) * seconds;
    // It never gets faster than the air.
    against * more.min(1.0)
}

/// Lets streams carry loose things along. Call it before `das_forces::step`. See [`drag`] for `strong`.
pub fn carry(world: &mut World, strong: f32, seconds: f32) {
    let mut blown = Vec::new();
    for (who, (spot, mass, body)) in world.view::<(&Spot, &Mass, &Collider)>() {
        if world.has::<Machine>(who) || !world.has::<Machine>(spot.place) {
            continue;
        }
        let area = (body.size.x * body.size.y + body.size.y * body.size.z + body.size.z * body.size.x) / 3.0;
        let at = spot.at.narrow() + spot.turn.turn(body.middle);
        let velocity = world.get::<das_forces::Moving>(who).map_or(Vec3::ZERO, |moving| moving.velocity);
        let faster = drag(world, spot.place, at, velocity, (mass.kilograms, area), strong, seconds);
        let force = spot.turn.inverse().turn(faster * (mass.kilograms / seconds.max(1e-6)));
        if force != Vec3::ZERO || world.has::<Blown>(who) {
            blown.push((who, force));
        }
    }
    for (who, force) in blown {
        if force == Vec3::ZERO {
            world.remove::<Blown>(who);
        } else {
            world.insert(who, Blown { force, ..Blown::default() });
        }
    }
}
