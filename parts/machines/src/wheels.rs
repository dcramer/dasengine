//! Wheels: springs, grip, motors and brakes.
//!
//! A wheel does not collide like a part. It is a round thing that is moved down from its part until it meets something.
//! How far it got says how hard its spring pushes, and that says how much it can hold on. What all wheels do is worked
//! out together, so a parked car stays where it is, also on a slope.

use crate::{Built, Machine, Machines, PartKind};
use das_entity::{Entity, World, component};
use das_forces::{Blown, Driven, Mass, Moving, push, speed_at, wake};
use das_math::{DVec3, Quat, Vec3, atan2};
use das_physics::{Collider, Form, Space, What, form, layer};
use das_place::{Place, Spot, gravity_at};
use std::collections::BTreeMap;

component! {
    /// Makes a kind of part a wheel. Goes on the same entity as its [`PartKind`], whose form should be
    /// [`HOLLOW`](crate::HOLLOW). It rolls along its own front and hangs down along its own down.
    pub struct WheelKind: nearby {
        /// Metres.
        radius: f32 = 0.5,
        wide: f32 = 0.35,
        /// Metres that it hangs down from the middle of its part when nothing pushes it up.
        travel: f32 = 0.35,
        /// How often in a second the springs would swing. 1.2 is a soft bus, 2.5 a hard racing car.
        firm: f32 = 1.8,
        /// How soon they stop swinging. 1 is as soon as possible.
        calm: f32 = 0.5,
        /// 0.1 is ice, 0.6 is loose earth, 1 is a tyre on a dry road.
        grip: f32 = 1.0,
        /// The most that its motor pushes, in newtons. 0 for a wheel that only rolls.
        force: f32 = 4000.0,
        /// The most that its motor gives, in watts. It says how fast the car gets.
        power: f32 = 40_000.0,
        brake: f32 = 9000.0,
        /// How far it can be turned, in radians. One behind the wheels that do not turn goes the other way.
        steers: f32 = 0.0,
        /// From 0 to 1. At 0 a car leans in a bend and can fall over, at 1 it never does.
        steady: f32 = 0.7,
    }

    /// What a driver does with a machine that has wheels. Without it the brakes are on.
    pub struct Steering: nearby predicted {
        /// From -1, which is back, to 1. Against the way that it rolls it brakes first.
        ahead: f32 = 0.0,
        /// From -1, which is left, to 1.
        right: f32 = 0.0,
        /// From 0 to 1.
        brake: f32 = 0.0,
        /// How far the wheels have been turned by now. [`blow`](crate::blow) writes it.
        turned: f32 = 0.0,
        /// Which way is ahead, along the axes of the machine.
        front: Vec3 = Vec3::new(0.0, 0.0, -1.0),
    }
}

/// What is no number becomes the least.
fn within(x: f32, least: f32, most: f32) -> f32 {
    if x > least { x.min(most) } else { least }
}

impl WheelKind {
    /// Without what no wheel can be.
    fn tidy(&self) -> Self {
        Self {
            radius: within(self.radius, 0.05, 20.0),
            wide: within(self.wide, 0.02, 20.0),
            travel: within(self.travel, 0.01, 10.0),
            firm: within(self.firm, 0.2, 5.0),
            calm: within(self.calm, 0.0, 1.5),
            grip: within(self.grip, 0.0, 10.0),
            force: within(self.force, 0.0, 1e9),
            power: within(self.power, 0.0, 1e12),
            brake: within(self.brake, 0.0, 1e9),
            steers: within(self.steers, 0.0, 1.2),
            steady: within(self.steady, 0.0, 1.0),
        }
    }
}

impl Steering {
    fn tidy(&self) -> Self {
        let from = |x: f32, least: f32| if x.is_nan() { 0.0 } else { within(x, least, 1.0) };
        Self {
            ahead: from(self.ahead, -1.0),
            right: from(self.right, -1.0),
            brake: from(self.brake, 0.0),
            turned: from(self.turned, -1.0),
            front: Some(self.front)
                .filter(|front| front.is_finite())
                .unwrap_or_default()
                .direction_or(-Vec3::Z),
        }
    }
}

/// How much of the way from left to right a driver turns the wheels in a second.
const TURNS: f32 = 3.5;
/// Metres a second below which gas against the way that it rolls is no longer meant as braking.
const SLOW: f32 = 0.6;
/// What rolling itself takes, as a part of the load.
const ROLLING: f32 = 0.012;
/// How often the wheels are asked what the others did.
const ROUNDS: usize = 8;
/// Steeper than this, what it met is a wall and carries nothing.
const WALL: f32 = 0.3;
/// Sleeping cars look whether the ground is still there every this many ticks.
const LOOKS: u32 = 8;

/// One wheel as it is now, along the axes of its machine.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wheel {
    /// Its part.
    pub part: u32,
    pub kind: WheelKind,
    /// The middle of the wheel.
    pub at: Vec3,
    /// How it is turned, without its rolling.
    pub turn: Quat,
    /// How fast the ground goes by, along its own front, in metres a second.
    pub speed: f32,
    /// What it stands on. None in the air.
    pub on: Entity,
}

/// What a wheel met.
struct Hold {
    kind: WheelKind,
    /// From where the machine balances to where it touches.
    arm: Vec3,
    normal: Vec3,
    ahead: Vec3,
    /// Away from what it hangs towards.
    up: Vec3,
    /// How fast what it stands on moves.
    under: Vec3,
    on: Entity,
    /// How far its spring is pressed together, in metres.
    pressed: f32,
    /// What it has done in this tick: up, ahead, aside. Newton seconds.
    done: Vec3,
}

pub(crate) type Kinds = BTreeMap<u16, WheelKind>;

pub(crate) fn wheel_kinds(world: &World) -> Kinds {
    world
        .view::<(&WheelKind, &PartKind)>()
        .map(|(_, (wheel, kind))| (kind.number as u16, wheel.tidy()))
        .collect()
}

/// How far each wheel is turned, so that all of them roll around the same point.
fn angles(wheels: &[(Vec3, WheelKind)], steering: &Steering, velocity: f32, pull: f32) -> Vec<f32> {
    let right = steering.front.cross(Vec3::Y).direction_or(Vec3::X);
    let along = |at: Vec3| at.dot(steering.front);
    let still = || wheels.iter().filter(|(_, kind)| kind.steers <= 0.0);
    let (sum, count) = still().fold((0.0, 0.0), |(sum, n), (at, _)| (sum + along(*at), n + 1.0));
    let all: f32 = wheels.iter().map(|(at, _)| along(*at)).sum();
    let axis = if count > 0.0 { sum / count } else { all / wheels.len().max(1) as f32 };
    // The bend that the wheel that has to turn furthest can take: the one in front on the inside.
    let bends = wheels.iter().filter(|(_, kind)| kind.steers > 0.0).map(|(at, kind)| {
        let far = (along(*at) - axis).abs().max(0.05);
        let (sin, cos) = das_math::sin_cos(kind.steers);
        // Faster than this, turning them further would only make them slide.
        let holds = kind.grip * pull.max(0.5) / (velocity * velocity).max(1e-3);
        (sin / (far * cos + at.dot(right).abs() * sin)).min(holds)
    });
    let bend = bends.fold(f32::INFINITY, f32::min);
    let bend = if bend.is_finite() { bend * steering.turned } else { 0.0 };
    let angle = |(at, kind): &(Vec3, WheelKind)| {
        if kind.steers <= 0.0 {
            return 0.0;
        }
        #[cfg(not(fault = "all_wheels_turn_alike"))]
        let from = along(*at) - axis;
        #[cfg(fault = "all_wheels_turn_alike")]
        let from = (along(*at) - axis).abs();
        atan2(bend * from, (1.0 - bend * at.dot(right)).max(0.05)).clamp(-kind.steers, kind.steers)
    };
    wheels.iter().map(angle).collect()
}

/// The machine that a wheel is on, for asking what is below.
struct Car<'a> {
    machine: Entity,
    spot: Spot,
    middle: Vec3,
    velocity: Vec3,
    spin: Vec3,
    kinds: &'a Kinds,
    steering: Steering,
    /// Metres a second in each second that things fall there.
    pull: f32,
}

impl Car<'_> {
    /// Where each wheel is, and what it stands on.
    fn wheels(&self, world: &World, machines: &Machines, built: &Built) -> Vec<(Wheel, Option<Hold>)> {
        let mut parts = Vec::new();
        for part in built.parts() {
            let Some(kind) = self.kinds.get(&part.kind) else { continue };
            let Some((at, turn)) = built.spot_of(machines, part) else { continue };
            // Whichever way round it was put on, ahead is ahead.
            let turned = turn.forward().dot(self.steering.front) < 0.0;
            let turn = if turned { turn * Quat::around(Vec3::Y, std::f32::consts::PI) } else { turn };
            parts.push((part.id, at, turn, *kind));
        }
        if parts.is_empty() {
            return Vec::new();
        }
        let space = world.derived_before::<Space>();
        let from: Vec<(Vec3, WheelKind)> =
            parts.iter().map(|(_, at, _, kind)| (*at - self.middle, *kind)).collect();
        let angles = angles(&from, &self.steering, self.velocity.length(), self.pull);
        let along = |(part, at, turn, kind): (u32, Vec3, Quat, WheelKind), angle: f32| {
            let turn = (turn * Quat::around(Vec3::Y, -angle)).normalized();
            let up = turn.up();
            // It starts a little higher, to notice when it has been pressed in all the way.
            let more = kind.travel * 0.5 + 0.05;
            let start = self.spot.turn.turn(at + up * more);
            let way = -up * (kind.travel + more);
            let lying = Quat::around(Vec3::Z, std::f32::consts::FRAC_PI_2);
            let size = Vec3::new(kind.radius * 2.0, kind.wide, kind.radius * 2.0);
            let round = Form::of(&Collider { form: form::CYLINDER, size, ..Collider::default() });
            let spot = Spot {
                at: self.spot.at + start.wide(),
                turn: (self.spot.turn * turn * lying).normalized(),
                place: self.spot.place,
            };
            let what = What::layers(layer::SOLID).but(self.machine);
            let hit = space
                .as_ref()
                .and_then(|space| space.sweep(world, round, &spot, self.spot.turn.turn(way), what));
            let hub = at + up * more + way * hit.map_or(1.0, |hit| hit.part);
            let mut wheel = Wheel { part, kind, at: hub, turn, speed: 0.0, on: Entity::NONE };
            let point = |at: Vec3| self.velocity + self.spin.cross(at - self.middle);
            wheel.speed = point(hub).dot(turn.forward());
            let Some(hit) = hit else { return (wheel, None) };
            let normal = self.spot.turn.inverse().turn(hit.normal);
            // From the hub outwards in the plane of the wheel, against the surface.
            let axle = turn.right();
            let flat = (normal - axle * normal.dot(axle)).direction_or(up);
            let touches = hub - flat * kind.radius;
            let ahead = turn.forward();
            let ahead = (ahead - normal * ahead.dot(normal)).direction_or(ahead);
            let on = if hit.entity == self.spot.place {
                Vec3::ZERO
            } else {
                let same = world.get::<Spot>(hit.entity).is_some_and(|spot| spot.place == self.spot.place);
                let at: DVec3 = self.spot.at + self.spot.turn.turn(touches).wide();
                if same { self.spot.turn.inverse().turn(speed_at(world, hit.entity, at)) } else { Vec3::ZERO }
            };
            wheel.speed = (point(touches) - on).dot(ahead);
            wheel.on = hit.entity;
            let hold = Hold {
                kind,
                arm: touches - self.middle,
                normal,
                ahead,
                up,
                under: on,
                on: hit.entity,
                pressed: kind.travel - (kind.travel + more) * hit.part + more,
                done: Vec3::ZERO,
            };
            (wheel, Some(hold))
        };
        parts.into_iter().zip(angles).map(|(part, angle)| along(part, angle)).collect()
    }
}

fn car<'a>(world: &World, built: &Built, kinds: &'a Kinds, machine: Entity) -> Option<Car<'a>> {
    let (spot, place) = (*world.get::<Spot>(machine)?, world.get::<Place>(machine)?);
    let told = world.get::<Driven>(machine).map(|driven| driven.velocity);
    let spun = place.velocity + place.spin.cross(spot.turn.turn(built.middle));
    let velocity = told.or(world.get::<Moving>(machine).map(|moving| moving.velocity)).unwrap_or(spun);
    let back = spot.turn.inverse();
    let steering =
        world.get::<Steering>(machine).copied().unwrap_or(Steering { brake: 1.0, ..Steering::default() });
    let steering = steering.tidy();
    let middle = spot.at + spot.turn.turn(built.middle).wide();
    Some(Car {
        machine,
        spot,
        middle: built.middle,
        velocity: back.turn(velocity),
        spin: back.turn(place.spin),
        kinds,
        steering,
        pull: gravity_at(world, spot.place, middle).length(),
    })
}

/// Every wheel of a machine, for drawing it and for sounds.
pub fn wheels_of(world: &World, machine: Entity) -> Vec<Wheel> {
    let kinds = wheel_kinds(world);
    let Some(machines) = world.derived_before::<Machines>().filter(|_| !kinds.is_empty()) else {
        return Vec::new();
    };
    let Some(built) = machines.of(machine) else { return Vec::new() };
    let Some(car) = car(world, built, &kinds, machine) else { return Vec::new() };
    car.wheels(world, &machines, built).into_iter().map(|(wheel, _)| wheel).collect()
}

/// What the wheels of one machine do in this tick. `air` is what the air does.
struct Turned {
    force: Vec3,
    twist: Vec3,
    /// Newton seconds on what they stand on, and where, along the axes of the place.
    under: Vec<(Entity, DVec3, Vec3)>,
    /// How fast it is after this tick.
    fast: f32,
}

fn work(car: &Car, holds: &mut [Hold], built: &Built, pull: Vec3, air: Blown, seconds: f32) -> Turned {
    let light = 1.0 / built.kilograms.max(1e-3);
    let inertia = built.inertia.to_array().map(|part| 1.0 / part.max(built.kilograms * 1e-5));
    let loose = |v: Vec3| {
        let v = v.to_array();
        Vec3::new(v[0] * inertia[0], v[1] * inertia[1], v[2] * inertia[2])
    };
    let mut velocity = car.velocity + (pull + air.force * light) * seconds;
    let mut spin = car.spin + loose(air.twist) * seconds;
    let share = built.kilograms / holds.len().max(1) as f32;
    let weighs = |arm: Vec3, way: Vec3| {
        let turned = arm.cross(way);
        1.0 / (light + turned.dot(loose(turned)))
    };
    let (mut force, mut twist) = (Vec3::ZERO, Vec3::ZERO);
    let mut hit = |velocity: &mut Vec3, spin: &mut Vec3, arm: Vec3, impulse: Vec3| {
        *velocity += impulse * light;
        *spin += loose(arm.cross(impulse));
        force += impulse;
        twist += arm.cross(impulse);
    };
    // The springs first. They say how much each wheel can hold.
    let (before, turning) = (velocity, spin);
    for hold in holds.iter_mut() {
        let closing = -(before + turning.cross(hold.arm) - hold.under).dot(hold.normal);
        let swing = std::f32::consts::TAU * hold.kind.firm;
        let spring = swing * swing * hold.pressed.clamp(0.0, hold.kind.travel);
        let calms = 2.0 * hold.kind.calm * swing * closing;
        let mut up = ((spring + calms) * share * seconds).max(0.0);
        if hold.normal.dot(hold.up) < WALL {
            up = 0.0;
        }
        // Pressed in all the way, it is as hard as the ground.
        let over = hold.pressed - hold.kind.travel;
        if over > 0.0 || up == 0.0 {
            let stops = closing + (over.max(0.0) * 0.2 / seconds).min(2.0);
            up = up.max(weighs(hold.arm, hold.normal) * stops * 0.5);
        }
        hold.done.x = up.max(0.0);
        hit(&mut velocity, &mut spin, hold.arm, hold.normal * hold.done.x);
    }
    let steering = &car.steering;
    let count = holds.len().max(1);
    for round in 0..ROUNDS {
        for at in 0..count.min(holds.len()) {
            // Once from the front and once from the back, so that no wheel is always first.
            let at = if round % 2 == 0 { at } else { count - 1 - at };
            let hold = &mut holds[at];
            let kind = hold.kind;
            let aside = hold.ahead.cross(hold.normal);
            // Where it holds on, seen from the side. Nearer to where it balances it leans less.
            let arm = hold.arm - hold.up * (hold.arm.dot(hold.up) * kind.steady);
            let slides = velocity + spin.cross(arm) - hold.under;
            let (rolls, slips) = (slides.dot(hold.ahead), slides.dot(aside));
            // The motor.
            let against = steering.ahead * rolls < 0.0 && rolls.abs() > SLOW;
            let gas = if against { 0.0 } else { steering.ahead };
            let motor = kind.force.min(kind.power / rolls.abs().max(0.5)) * gas * seconds;
            // The brakes only ever slow it down.
            let brake = steering.brake.max(if against { steering.ahead.abs() } else { 0.0 });
            // A motor without gas slows a little, and holds nothing.
            let idle = if gas == 0.0 { kind.force * 0.06 } else { 0.0 };
            let slows = (brake * kind.brake + idle) * seconds + ROLLING * hold.done.x;
            let stop = (hold.done.y - motor - weighs(arm, hold.ahead) * rolls).clamp(-slows, slows);
            let side = hold.done.z - weighs(arm, aside) * slips;
            // It cannot do more than it holds, in all directions together.
            let most = kind.grip * hold.done.x;
            let (mut ahead, mut side) = (motor + stop, side);
            let all = (ahead * ahead + side * side).sqrt();
            #[cfg(not(fault = "wheels_never_slip"))]
            if all > most {
                (ahead, side) = (ahead * most / all, side * most / all);
            }
            #[cfg(fault = "wheels_never_slip")]
            let _ = (all, most);
            let more = hold.ahead * (ahead - hold.done.y) + aside * (side - hold.done.z);
            (hold.done.y, hold.done.z) = (ahead, side);
            hit(&mut velocity, &mut spin, arm, more);
        }
    }
    let under = holds.iter().map(|hold| {
        let aside = hold.ahead.cross(hold.normal);
        let all = hold.normal * hold.done.x + hold.ahead * hold.done.y + aside * hold.done.z;
        let at = car.spot.at + car.spot.turn.turn(hold.arm + car.middle).wide();
        (hold.on, at, -car.spot.turn.turn(all))
    });
    let under = under.collect();
    Turned { force: force / seconds, twist: twist / seconds, under, fast: velocity.length() + spin.length() }
}

/// Lets the wheels of a machine work. Adds what they do to what the air does.
pub(crate) fn drive(
    world: &mut World,
    machines: &Machines,
    kinds: &Kinds,
    machine: Entity,
    air: Option<Blown>,
    seconds: f32,
) -> Option<Blown> {
    let built = machines.of(machine)?;
    if kinds.is_empty() || !built.parts().iter().any(|part| kinds.contains_key(&part.kind)) {
        return air;
    }
    if world.get::<Machine>(machine).is_none_or(|machine| machine.anchored) || !world.has::<Mass>(machine) {
        return air;
    }
    // Only whoever is told what the driver wants turns the wheels further.
    if let Some(old) = world.get::<Steering>(machine).copied() {
        let steering = old.tidy();
        let step = TURNS * seconds;
        let turned = steering.turned + (steering.right - steering.turned).clamp(-step, step);
        if turned != old.turned {
            world.insert(machine, Steering { turned, ..old });
        }
    }
    let car = car(world, built, kinds, machine)?;
    let asleep = world.get::<Moving>(machine).is_some_and(Moving::is_asleep);
    let wants = car.steering.ahead != 0.0 && car.steering.brake < 1.0;
    if asleep && !wants && !(world.tick + machine.to_bits() as u32).is_multiple_of(LOOKS) {
        return air;
    }
    let mut holds: Vec<Hold> =
        car.wheels(world, machines, built).into_iter().filter_map(|(_, hold)| hold).collect();
    let middle = car.spot.at + car.spot.turn.turn(car.middle).wide();
    let pull = car.spot.turn.inverse().turn(gravity_at(world, car.spot.place, middle));
    let turned = work(&car, &mut holds, built, pull, air.unwrap_or_default(), seconds);
    if asleep {
        #[cfg(not(fault = "parked_cars_hang_in_the_air"))]
        if wants || turned.fast > 0.08 {
            wake(world, machine);
        }
        return air;
    }
    // A browser does not know how others move, and is told.
    if world.has::<Moving>(machine) {
        let felt = |on: Entity| on != car.spot.place && world.has::<Mass>(on);
        let under: Vec<_> = turned.under.into_iter().filter(|(on, ..)| felt(*on)).collect();
        under.into_iter().for_each(|(on, at, impulse)| push(world, on, at, impulse));
    }
    let air = air.unwrap_or_default();
    let stands = !holds.is_empty();
    Some(Blown { force: air.force + turned.force, twist: air.twist + turned.twist, stands, ..air })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wheels_behind_steer_the_other_way() {
        let wheel = |x: f32, z: f32, steers: f32| {
            (Vec3::new(x, 0.0, z), WheelKind { steers, ..WheelKind::default() })
        };
        // Three axles. The one in the middle does not turn.
        let all: Vec<_> = [(-2.0, 0.5), (0.0, 0.0), (2.0, 0.5)]
            .into_iter()
            .flat_map(|(z, steers)| [wheel(-1.0, z, steers), wheel(1.0, z, steers)])
            .collect();
        let right = Steering { turned: 1.0, ..Steering::default() };
        let turned = angles(&all, &right, 0.0, 9.81);
        println!("{turned:?}");
        assert!(turned[0] > 0.2 && turned[1] > turned[0], "in front, more on the inside");
        assert!(turned[2] == 0.0 && turned[3] == 0.0);
        assert!((turned[4] + turned[0]).abs() < 1e-5 && (turned[5] + turned[1]).abs() < 1e-5, "behind");
        // Their axles all point at the same point.
        for ((at, _), angle) in all.iter().zip(&turned).filter(|(_, angle)| **angle != 0.0) {
            let round = at.x - at.z / das_math::sin(*angle) * das_math::cos(*angle);
            assert!((round - (2.0 / das_math::tan(0.5) + 1.0)).abs() < 0.01, "{round}");
        }
        // When it is fast, a full turn of the wheel is a gentle one.
        assert!(angles(&all, &right, 30.0, 9.81)[1] < 0.05);
    }
}
