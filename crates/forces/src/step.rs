//! One tick for everything that has a mass.

use crate::{
    Blown, Broke, Bump, Driven, Grip, Joint, Mass, Moving, SLEEPS_AFTER, Strain, Swung,
    hold::{Bars, End, bars, strain},
    meet::{Meeting, Owner, carried, contact, meetings, owner},
    solve::{Bar, Contact, Rows, STEPS, Solid, solve},
};
use das_entity::{Entity, World};
use das_math::{DVec3, Quat, Vec3};
use das_physics::{
    Collider, Form, Grounds, Placed, SKIN, Solid as PartSolid, Space, What, form, layer, sweep,
};
use das_place::{Place, Spot, between, gravity_at};
use std::collections::{BTreeMap, BTreeSet};

/// Slower than this, in metres a second, counts as still.
const STILL: f32 = 0.05;
/// Something that moved less than this many seconds ago wakes what it touches.
const LIVELY: f32 = 0.1;
/// Nothing moves or turns faster than this.
const FASTEST: f32 = 500.0;
const FASTEST_SPIN: f32 = 60.0;
/// Sleeping things look whether they still lie on something every this many ticks.
const LOOKS: u32 = 8;

/// How hard something is to move, for the solver.
pub struct Weight {
    pub lightness: f32,
    pub loose: Rows,
}

/// `None` if it has no useful mass.
pub fn weigh(world: &World, who: Entity, spot: &Spot, mass: &Mass) -> Option<Weight> {
    let kilograms = mass.kilograms;
    if !(kilograms > 1e-6 && kilograms < 1e15) {
        return None;
    }
    let mut inertia = mass.inertia;
    if !(inertia.x > 0.0 && inertia.y > 0.0 && inertia.z > 0.0 && inertia.is_finite()) {
        let collider = world.get::<Collider>(who).copied().unwrap_or_default();
        inertia = shape_of_mass(&collider) * kilograms;
    }
    let least = kilograms * 1e-5;
    let along = |x: f32| if mass.upright { 0.0 } else { 1.0 / x.max(least) };
    let along = Vec3::new(along(inertia.x), along(inertia.y), along(inertia.z));
    Some(Weight { lightness: 1.0 / kilograms, loose: Rows::turned(along, spot.turn) })
}

/// Where something balances, from its spot, along its own axes.
pub fn balance(world: &World, who: Entity, mass: &Mass) -> Vec3 {
    if mass.middle != Vec3::ZERO && mass.middle.is_finite() {
        return mass.middle;
    }
    world.get::<Collider>(who).map_or(Vec3::ZERO, |collider| {
        // A wedge is heavier where it is thick.
        let thick = Vec3::new(0.0, -collider.size.y, -collider.size.z) * (1.0 / 6.0);
        collider.middle + if collider.form == form::WEDGE { thick } else { Vec3::ZERO }
    })
}

/// From 0 to `most`, whatever nonsense it was.
fn within(x: f32, most: f32) -> f32 {
    if x > 0.0 { x.min(most) } else { 0.0 }
}

/// The inertia of one kilogram in the shape of a collider.
fn shape_of_mass(collider: &Collider) -> Vec3 {
    let (x, y, z) = (collider.size.x, collider.size.y, collider.size.z);
    let round = x * x / 4.0;
    match collider.form {
        form::BALL => Vec3::new(1.0, 1.0, 1.0) * (0.4 * round),
        form::CYLINDER | form::CAPSULE => {
            let side = round / 4.0 + y * y / 12.0;
            Vec3::new(side, round / 2.0, side)
        }
        _ => Vec3::new(y * y + z * z, x * x + z * z, x * x + y * y) * (1.0 / 12.0),
    }
}

/// Something that moves in this tick.
struct Mover {
    who: Entity,
    spot: Spot,
    mass: Mass,
    moving: Moving,
    is_place: bool,
    /// Where it balances.
    middle: DVec3,
    solid: usize,
    /// How it would move now if only its own engines and the wind acted on it, and nothing of the place it is in.
    alone: (Vec3, Vec3),
    /// Which others it hangs together with.
    group: usize,
}

struct Held {
    joint: Entity,
    settings: Joint,
    pin: Option<usize>,
    first: usize,
    count: usize,
}

struct Touching {
    who: Entity,
    other: Entity,
    turn: Quat,
    origin: DVec3,
}

/// Moves everything that has a [`Mass`] by one tick. Tells [`Bump`] and [`Broke`]. Call it before
/// `move_places`, which then moves the places among them.
pub fn step(world: &mut World, seconds: f32) {
    let space = world.derived::<Space>();
    let mut run = Run::new(world, &space, seconds);
    let joints = run.start();
    let (mut contacts, touching) = run.meet();
    let (mut parts, held) = run.join(joints);
    let mut bars: Vec<Bar> = parts.all.iter().map(|(bar, _)| *bar).collect();
    solve(&mut run.solids, &mut contacts, &mut parts.pins, &mut bars, seconds);
    parts.all.iter_mut().zip(bars).for_each(|(part, bar)| part.0 = bar);
    run.finish(&contacts, &touching, &parts, &held);
    crate::cross::cross_places(world);
}

/// How the point where it balances moves, and whether it is held, of something that a browser may guess.
fn told(world: &World, who: Entity) -> Option<(Vec3, bool)> {
    let driven = world.get::<Driven>(who).map(|driven| (driven.velocity, driven.held));
    driven.or_else(|| world.get::<Swung>(who).map(|swung| (swung.velocity, swung.held != 0)))
}

/// What a browser can guess of [`step`]: how everything [`Driven`] goes on that touches nothing, with all that hangs
/// on it. Call it in `Game::guess`. It may use only what a browser knows.
pub fn glide(world: &mut World, seconds: f32) {
    let free = world.view::<(&Driven, &Place, &Mass)>().filter(|(_, (driven, ..))| !driven.held);
    let mut free: Vec<Entity> = free.map(|(who, _)| who).collect();
    if free.is_empty() {
        return;
    }
    let mut joints: Vec<_> = world.view::<&Joint>().map(|(entity, joint)| (entity, *joint)).collect();
    joints.sort_unstable_by_key(|(entity, _)| *entity);
    // Whatever hangs on them comes along. If we have not heard of all of it, they wait for the server.
    #[cfg(fault = "arms_are_not_guessed")]
    joints.clear();
    let known = |who: Entity| {
        let whole = world.has::<Place>(who) && world.has::<Mass>(who) && world.has::<Spot>(who);
        whole && told(world, who).is_some_and(|(_, held)| !held)
    };
    let mut unknown: BTreeSet<Entity> = BTreeSet::new();
    let mut next = 0;
    while let Some(who) = free.get(next).copied() {
        next += 1;
        for (_, joint) in joints.iter().filter(|(_, joint)| joint.a == who || joint.b == who) {
            let other = if joint.a == who { joint.b } else { joint.a };
            if !known(other) {
                unknown.insert(who);
            } else if !free.contains(&other) {
                free.push(other);
            }
        }
    }
    spread(&mut unknown, joints.iter().map(|(_, joint)| joint));
    free.retain(|who| !unknown.contains(who));
    free.sort_unstable();
    let space = world.derived::<Space>();
    let mut run = Run { guesses: true, ..Run::new(world, &space, seconds) };
    for who in free {
        run.wake(who);
    }
    let (mut parts, held) = run.join(joints);
    let mut bars: Vec<Bar> = parts.all.iter().map(|(bar, _)| *bar).collect();
    solve(&mut run.solids, &mut [], &mut parts.pins, &mut bars, seconds);
    parts.all.iter_mut().zip(bars).for_each(|(part, bar)| part.0 = bar);
    run.finish(&[], &[], &parts, &held);
}

/// Adds everything that hangs together with one of `some`.
fn spread<'a>(some: &mut BTreeSet<Entity>, joints: impl Iterator<Item = &'a Joint> + Clone) {
    let mut more = !some.is_empty();
    while more {
        more = false;
        for joint in joints.clone() {
            if some.contains(&joint.a) != some.contains(&joint.b) {
                some.extend([joint.a, joint.b]);
                more = true;
            }
        }
    }
}

struct Run<'a> {
    world: &'a mut World,
    space: &'a Space,
    seconds: f32,
    movers: Vec<Mover>,
    /// Where each is in `movers`.
    known: BTreeMap<Entity, usize>,
    solids: Vec<Solid>,
    /// We are a browser, and know only what is sent.
    guesses: bool,
}

/// Whether all of where two things touch is so close to their joint that it does not count.
fn on_joint(joint: &Joint, who: Entity, spot: &Spot, meeting: &Meeting) -> bool {
    let own = if joint.a == who { joint.at_a } else { joint.at_b };
    let middle = (spot.at + spot.turn.turn(own).wide() - meeting.origin).narrow();
    meeting.patch.points().iter().all(|(at, _)| at.distance(middle) < joint.clear)
}

/// Whether a motor moves what this joint holds.
fn works(joint: &Joint) -> bool {
    joint.power > 0.0 && joint.speed != 0.0
}

impl<'a> Run<'a> {
    fn new(world: &'a mut World, space: &'a Space, seconds: f32) -> Self {
        let solids = vec![Solid::FIXED];
        Self { world, space, seconds, movers: Vec::new(), known: BTreeMap::new(), solids, guesses: false }
    }
}

impl Run<'_> {
    /// Everything that is awake, in the order of their ids.
    fn start(&mut self) -> Vec<(Entity, Joint)> {
        let tick = self.world.tick;
        let mut awake = Vec::new();
        let all = self.world.view::<(&Mass, &Spot, Option<&Moving>, Option<&Driven>)>();
        for (who, (_, spot, moving, driven)) in all {
            let asleep = moving.is_some_and(Moving::is_asleep) && !driven.is_some_and(Driven::drives);
            let looks = asleep && (tick + who.to_bits() as u32).is_multiple_of(LOOKS);
            if !asleep || looks && self.lost_its_hold(who, spot, moving.map_or(0, |m| m.asleep_since)) {
                awake.push(who);
            }
        }
        awake.sort_unstable();
        for who in awake {
            self.wake(who);
        }
        let mut joints: Vec<_> =
            self.world.view::<&Joint>().map(|(entity, joint)| (entity, *joint)).collect();
        joints.sort_unstable_by_key(|(entity, _)| *entity);
        // Whoever is held by something awake is awake too, along whole chains.
        let mut more = true;
        while more {
            more = false;
            for (_, joint) in &joints {
                let driven = works(joint);
                let lively = |who: Entity| {
                    self.known.get(&who).is_some_and(|i| self.movers[*i].moving.still_for < LIVELY)
                };
                if driven || lively(joint.a) || lively(joint.b) {
                    for who in [joint.a, joint.b] {
                        more |= !self.known.contains_key(&who) && self.wake(who).is_some();
                    }
                }
            }
        }
        joints
    }

    /// Whether what it lay on has moved or is gone.
    fn lost_its_hold(&self, who: Entity, spot: &Spot, since: u32) -> bool {
        #[cfg(fault = "sleepers_hang_in_the_air")]
        let who = if since > 0 { Entity::NONE } else { who };
        let Some(id) = self.world.registry().id_of::<Spot>() else { return false };
        let grounds = self.world.derived_before::<Grounds>();
        self.world.list::<Grip>(who).iter().any(|grip| {
            let world = &self.world;
            if let Some(ground) = grounds.as_ref().and_then(|all| all.0.get(&grip.other)) {
                // Somebody may have dug it away.
                let at = spot.at + spot.turn.turn(grip.at).wide();
                return grip.other != spot.place || ground.distance(at).0 > 0.05;
            }
            let hull = world.list_changed::<PartSolid>(grip.other);
            // The ship around us may fly, but what we lie on in it stays where it is.
            let moved = grip.other != spot.place
                && world.bytes(grip.other, id).is_none_or(|(_, changed)| changed > since);
            moved
                || hull > since
                || !world.has::<Collider>(grip.other) && world.list::<PartSolid>(grip.other).is_empty()
                || carried(self.world, owner(self.world, grip.other, spot.place), spot.place)
                    .is_some_and(|(velocity, spin, _)| velocity.length() + spin.length() > STILL)
        })
    }

    /// Adds something to what moves in this tick. `None` if it cannot move.
    fn wake(&mut self, who: Entity) -> Option<usize> {
        if let Some(index) = self.known.get(&who) {
            return Some(*index);
        }
        let world = &*self.world;
        let (spot, mut mass) = (*world.get::<Spot>(who)?, *world.get::<Mass>(who)?);
        let weight = weigh(world, who, &spot, &mass)?;
        mass.middle = balance(world, who, &mass);
        let mut moving = world.get_or_default::<Moving>(who);
        let place = world.get::<Place>(who).copied();
        if let Some(place) = place {
            let from = spot.turn.turn(mass.middle);
            // What a rule added to the place counts for the whole.
            let told = told(world, who).filter(|_| self.guesses);
            moving.velocity = if let Some((velocity, _)) = told {
                velocity
            } else if world.has::<Moving>(who) {
                let shift = spot.turn.turn(mass.middle - moving.balanced);
                moving.velocity + (place.velocity - moving.given) + place.spin.cross(shift)
            } else {
                place.velocity + place.spin.cross(from)
            };
            moving.spin = place.spin;
        }
        // Metres a second in each second. It works against gravity all the time, so that what hovers stands still.
        let mut pushed = Vec3::ZERO;
        if let Some(driven) = world.get::<Driven>(who).filter(|driven| driven.drives()) {
            pushed += spot.turn.turn(driven.force) * weight.lightness;
            moving.spin += weight.loose.of(spot.turn.turn(driven.twist)) * self.seconds;
            moving.still_for = 0.0;
        }
        if let Some(blown) = world.get::<Blown>(who) {
            pushed += spot.turn.turn(blown.force) * weight.lightness;
            moving.spin += weight.loose.of(spot.turn.turn(blown.twist)) * self.seconds;
        }
        if moving.is_asleep() || self.guesses {
            moving.still_for = 0.0;
        }
        let tidy = |v: Vec3, most: f32| if v.is_finite() { v.shortened_to(most) } else { Vec3::ZERO };
        (moving.velocity, moving.spin) = (tidy(moving.velocity, FASTEST), tidy(moving.spin, FASTEST_SPIN));
        let middle = spot.at + spot.turn.turn(mass.middle).wide();
        let small = self.seconds / STEPS as f32;
        let gravity = gravity_at(world, spot.place, middle) * mass.weight;
        let alone = (moving.velocity + pushed * self.seconds, moving.spin);
        #[cfg(not(fault = "ships_sink"))]
        if let Some(lift) =
            crate::float::lift(world, who, &spot, &mass, gravity_at(world, spot.place, middle), middle)
        {
            lift.act(&mut moving, &weight, self.seconds);
        }
        self.solids.push(Solid {
            velocity: moving.velocity,
            spin: if mass.upright { Vec3::ZERO } else { moving.spin },
            lightness: weight.lightness,
            loose: weight.loose,
            pull: (tidy(gravity, 1000.0) + tidy(pushed, 1e5)) * small,
            keeps: 1.0 / (1.0 + within(mass.drag, 100.0) * small),
            ..Solid::FIXED
        });
        let index = self.movers.len();
        self.known.insert(who, index);
        let (solid, group, is_place) = (self.solids.len() - 1, index, place.is_some());
        self.movers.push(Mover { who, spot, mass, moving, is_place, middle, solid, alone, group });
        Some(index)
    }

    /// The contacts of everything that moves. What gets hit by something lively wakes up and is added.
    fn meet(&mut self) -> (Vec<Contact>, Vec<Touching>) {
        let mut contacts = Vec::new();
        let mut touching = Vec::new();
        let mut carriers = BTreeMap::<(Entity, Owner), (usize, DVec3)>::new();
        let mut found: Vec<Meeting> = Vec::new();
        let mut clear: BTreeMap<[Entity; 2], Vec<Joint>> = BTreeMap::new();
        for (_, joint) in self.world.view::<&Joint>().filter(|(_, joint)| joint.clear > 0.0) {
            clear.entry([joint.a.min(joint.b), joint.a.max(joint.b)]).or_default().push(*joint);
        }
        let mut index = 0;
        while index < self.movers.len() {
            let mover = &self.movers[index];
            let (who, spot, lively) = (mover.who, mover.spot, mover.moving.still_for < LIVELY);
            let (solid, middle, mass) = (mover.solid, mover.middle, mover.mass);
            let velocity = mover.moving.velocity;
            let speed = velocity.length() + self.solids[solid].pull.length() * STEPS as f32;
            found.clear();
            // Seen from the other side already.
            let seen = |other: Entity| self.known.get(&other).is_some_and(|other| *other < index);
            meetings(self.world, self.space, (who, &spot), speed * self.seconds, &seen, &mut found);
            for meeting in &found {
                let other = match meeting.owner {
                    Owner::Loose(other)
                        if clear.get(&[who.min(other), who.max(other)]).is_some_and(|joints| {
                            joints.iter().any(|joint| on_joint(joint, who, &spot, meeting))
                        }) =>
                    {
                        continue;
                    }
                    Owner::Loose(other) => {
                        let closing = -velocity.dot(meeting.patch.normal) * self.seconds;
                        let reach = closing.max(0.0) + 0.02;
                        let close = meeting.patch.points().iter().any(|(_, apart)| *apart < reach);
                        let known = self.known.get(&other).copied();
                        let known = known.or_else(|| (lively && close).then(|| self.wake(other)).flatten());
                        match known {
                            Some(other) => {
                                self.join_groups(index, other);
                                (self.movers[other].solid, self.movers[other].middle)
                            }
                            None => (0, spot.at),
                        }
                    }
                    Owner::Walker(other) => {
                        *carriers.entry((spot.place, meeting.owner)).or_insert_with(|| {
                            let collider = self.world.get::<Collider>(other).copied().unwrap_or_default();
                            let size = collider.size;
                            // As heavy as something of that size that is alive.
                            let kilograms = (size.x * size.y * size.z * 500.0).max(1.0);
                            self.solids.push(Solid { lightness: 1.0 / kilograms, ..Solid::FIXED });
                            let theirs = self.world.get::<Spot>(other).copied().unwrap_or(spot);
                            (self.solids.len() - 1, theirs.at + theirs.turn.turn(collider.middle).wide())
                        })
                    }
                    owner => *carriers.entry((spot.place, owner)).or_insert_with(|| {
                        let Some((velocity, spin, at)) = carried(self.world, owner, spot.place) else {
                            return (0, spot.at);
                        };
                        self.solids.push(Solid { velocity, spin, ..Solid::FIXED });
                        (self.solids.len() - 1, at)
                    }),
                };
                // Everything still shares one solid, so its arms are measured from close by.
                let other = if other.0 == 0 { (0, spot.at) } else { other };
                let theirs = match meeting.owner {
                    Owner::Loose(other) => self.world.get::<Mass>(other).copied(),
                    _ => None,
                };
                let rough =
                    theirs.map_or(mass.friction, |other| (mass.friction * other.friction).max(0.0).sqrt());
                let bounce = theirs.map_or(mass.bounce, |other| mass.bounce.max(other.bounce));
                let mut contact =
                    contact(meeting, (solid, middle), other, within(rough, 10.0), within(bounce, 1.0));
                self.remember(who, meeting.other, &spot, middle, &mut contact);
                contacts.push(contact);
                touching.push(Touching { who, other: meeting.other, turn: spot.turn, origin: middle });
            }
            index += 1;
        }
        (contacts, touching)
    }

    /// Starts from the forces of the last tick, which are nearly right.
    fn remember(&self, who: Entity, other: Entity, spot: &Spot, middle: DVec3, contact: &mut Contact) {
        #[cfg(fault = "forces_are_forgotten")]
        let who = Entity::NONE;
        let grips = self.world.list::<Grip>(who);
        let back = spot.turn.inverse();
        let from = (middle - spot.at).narrow();
        for point in &mut contact.points[..contact.count] {
            let at = back.turn(point.arm_a + from);
            let near = grips.iter().filter(|grip| grip.other == other && grip.at.distance(at) < 0.05);
            let nearest = near.min_by(|a, b| a.at.distance(at).total_cmp(&b.at.distance(at)));
            if let Some(grip) = nearest {
                point.push = grip.push.max(0.0);
                point.slide = [grip.slide.dot(contact.ways[0]), grip.slide.dot(contact.ways[1])];
            }
        }
    }

    fn root(&self, mut index: usize) -> usize {
        while self.movers[index].group != index {
            index = self.movers[index].group;
        }
        index
    }

    fn join_groups(&mut self, a: usize, b: usize) {
        let (a, b) = (self.root(a), self.root(b));
        self.movers[a.max(b)].group = a.min(b);
    }

    fn join(&mut self, joints: Vec<(Entity, Joint)>) -> (Bars, Vec<Held>) {
        let (mut parts, mut held) = (Bars::default(), Vec::new());
        let numbers = |joint: &Joint| {
            let near = |at: Vec3| at.length_squared() < 1e12;
            let points = near(joint.at_a) && near(joint.at_b) && joint.soft.is_finite();
            points
                && joint.a != joint.b
                && joint.low.is_finite()
                && joint.high.is_finite()
                && joint.speed.is_finite()
        };
        for (entity, settings) in joints.into_iter().filter(|(_, joint)| numbers(joint)) {
            let Some(a) = self.known.get(&settings.a).copied() else {
                continue;
            };
            let place = self.movers[a].spot.place;
            let end = |run: &Self, index: usize, at: Vec3, turn: Quat| {
                let mover = &run.movers[index];
                let at = mover.spot.at + mover.spot.turn.turn(at).wide();
                End {
                    solid: mover.solid,
                    middle: mover.middle,
                    at,
                    turn: (mover.spot.turn * turn).normalized(),
                }
            };
            let first = end(self, a, settings.at_a, settings.turn_a);
            let second = if let Some(b) = self.known.get(&settings.b).copied() {
                if self.movers[b].spot.place != place {
                    continue;
                }
                self.join_groups(a, b);
                end(self, b, settings.at_b, settings.turn_b)
            } else {
                let base = self.world.get::<Spot>(settings.b).filter(|spot| spot.place == place);
                let base = base.copied().unwrap_or_default();
                let at = base.at + base.turn.turn(settings.at_b).wide();
                End { solid: 0, middle: at, at, turn: (base.turn * settings.turn_b).normalized() }
            };
            let strain = self.world.get_or_default::<Strain>(entity);
            let (start, pins) = (parts.all.len(), parts.pins.len());
            bars(&settings, &strain, first, second, self.seconds, &mut parts);
            let pin = (parts.pins.len() > pins).then_some(pins);
            held.push(Held { joint: entity, settings, pin, first: start, count: parts.all.len() - start });
        }
        (parts, held)
    }

    fn finish(&mut self, contacts: &[Contact], touching: &[Touching], parts: &Bars, held: &[Held]) {
        let tick = self.world.tick;
        let mut touched = vec![false; self.solids.len()];
        for contact in contacts {
            if contact.points[..contact.count].iter().any(|point| point.given > 0.0) {
                (touched[contact.a], touched[contact.b]) = (true, true);
            }
        }
        // What a joint holds goes where the other end lets it. A browser knows that only of places that touch nothing.
        let mut stuck: BTreeSet<Entity> = BTreeSet::new();
        for joint in held {
            let ends = [joint.settings.a, joint.settings.b];
            let free = |who: &Entity| {
                let mover = self.known.get(who).map(|index| &self.movers[*index]);
                mover.is_some_and(|mover| mover.is_place && !touched[mover.solid])
            };
            if !ends.iter().all(free) {
                stuck.extend(ends);
            }
        }
        spread(&mut stuck, held.iter().map(|joint| &joint.settings));
        for who in &stuck {
            if let Some(index) = self.known.get(who) {
                touched[self.movers[*index].solid] = true;
            }
        }
        // A motor may need a while to get something heavy going, and that must not fall asleep before.
        let mut worked = vec![false; self.solids.len()];
        #[cfg(not(fault = "heavy_wheels_never_start"))]
        for joint in held.iter().filter(|joint| works(&joint.settings)) {
            for who in [joint.settings.a, joint.settings.b] {
                if let Some(index) = self.known.get(&who) {
                    worked[self.movers[*index].solid] = true;
                }
            }
        }
        // A group sleeps when all of it has been still for long enough.
        let mut least = vec![f32::MAX; self.movers.len()];
        for index in 0..self.movers.len() {
            let (solid, mass) = (&self.solids[self.movers[index].solid], &self.movers[index].mass);
            let reach = if mass.upright { 0.0 } else { 0.5 };
            let still = solid.velocity.length() < STILL && solid.spin.length() * reach < STILL;
            // Wind takes a while to move what floats freely, and it must not fall asleep before that.
            let drifts = !touched[self.movers[index].solid]
                && self
                    .world
                    .get::<Blown>(self.movers[index].who)
                    .is_some_and(|b| !b.stands && b.force != Vec3::ZERO);
            let still = still && !drifts && !worked[self.movers[index].solid];
            let mover = &mut self.movers[index];
            mover.moving.still_for = if still { mover.moving.still_for + self.seconds } else { 0.0 };
            let still_for = mover.moving.still_for;
            let root = self.root(index);
            least[root] = least[root].min(still_for);
        }
        let mut grips: BTreeMap<Entity, Vec<Grip>> = BTreeMap::new();
        for (contact, touching) in contacts.iter().zip(touching) {
            let mover = &self.movers[self.known[&touching.who]];
            let (back, from) = (touching.turn.inverse(), (touching.origin - mover.spot.at).narrow());
            let list = grips.entry(touching.who).or_default();
            let (mut whole, mut met, mut at) = (0.0, 0.0_f32, Vec3::ZERO);
            for point in contact.points[..contact.count].iter().filter(|point| point.given > 0.0) {
                let slide = contact.ways[0] * point.slide[0] + contact.ways[1] * point.slide[1];
                let at_own = back.turn(point.arm_a + from);
                list.push(Grip { other: touching.other, at: at_own, push: point.push, slide, spare: 0.0 });
                whole += point.given;
                if -point.met > met {
                    (met, at) = (-point.met, point.arm_a);
                }
            }
            if met > 1.0 {
                let at = touching.origin + at.wide();
                let (who, other, normal) = (touching.who, touching.other, contact.normal);
                self.world.tell(Bump { who, other, at, normal, speed: met, impulse: whole });
            }
        }
        let sleeps: Vec<bool> =
            (0..self.movers.len()).map(|index| least[self.root(index)] >= SLEEPS_AFTER).collect();
        self.hold_each_other(&sleeps, contacts, touching, &mut grips);
        for (index, sleeps) in sleeps.into_iter().enumerate() {
            self.settle(index, sleeps, tick);
        }
        self.push_back();
        let on_joints: BTreeSet<Entity> =
            held.iter().flat_map(|joint| [joint.settings.a, joint.settings.b]).collect();
        for mover in &self.movers {
            let now = grips.remove(&mover.who).unwrap_or_default();
            if let Some(driven) = self.world.get::<Driven>(mover.who).copied() {
                let moving = self.world.get_or_default::<Moving>(mover.who);
                let held = touched[mover.solid] || moving.is_asleep();
                let new = Driven { velocity: moving.velocity, held, ..driven };
                if new != driven {
                    self.world.insert(mover.who, new);
                }
            }
            if self.guesses {
                if let Some(mut swung) = self.world.get_mut::<Swung>(mover.who) {
                    swung.velocity = self.solids[mover.solid].velocity;
                }
                continue;
            }
            self.world.list_set(mover.who, &now);
            let hangs =
                mover.is_place && !self.world.has::<Driven>(mover.who) && on_joints.contains(&mover.who);
            let moving = self.world.get_or_default::<Moving>(mover.who);
            let held = u32::from(touched[mover.solid] || moving.is_asleep());
            let swung = hangs.then_some(Swung { velocity: moving.velocity, held });
            match swung {
                Some(new) if self.world.get::<Swung>(mover.who) != Some(&new) => {
                    self.world.insert(mover.who, new);
                }
                None if self.world.has::<Swung>(mover.who) => _ = self.world.remove::<Swung>(mover.who),
                _ => {}
            }
        }
        for held in held {
            let all = &parts.all[held.first..held.first + held.count];
            let strain = strain(held.pin.map(|pin| &parts.pins[pin]), all);
            let force = strain.pull.length().max(strain.twist.length()).max(strain.limit.abs());
            let force = force * STEPS as f32 / self.seconds;
            if !self.guesses && held.settings.breaks > 0.0 && force > held.settings.breaks {
                let (a, b) = (held.settings.a, held.settings.b);
                self.world.despawn(held.joint);
                self.world.tell(Broke { joint: held.joint, a, b });
            } else if self.world.get::<Strain>(held.joint) != Some(&strain) {
                self.world.insert(held.joint, strain);
            }
        }
        if self.guesses {
            return;
        }
        let gone: Vec<_> = self
            .world
            .view::<&Joint>()
            .filter(|(_, joint)| {
                !self.world.is_alive(joint.a) || !joint.b.is_none() && !self.world.is_alive(joint.b)
            })
            .map(|(entity, _)| entity)
            .collect();
        for joint in gone {
            self.world.despawn(joint);
        }
    }

    /// Whatever pulls, holds or stops something in a ship or on a flying mountain is pushed the other way itself. For what
    /// lies there, its pull and its floor cancel out.
    fn push_back(&mut self) {
        if self.guesses || cfg!(fault = "nobody_moves_what_they_stand_on") {
            return;
        }
        // For each: the push, how it turns, and how much hangs on it.
        let mut all: BTreeMap<Entity, (Vec3, Vec3, f32)> = BTreeMap::new();
        for mover in &self.movers {
            let mut around = mover.spot.place;
            while !around.is_none() && !self.world.has::<Mass>(around) {
                around = self.world.get::<Spot>(around).map_or(Entity::NONE, |spot| spot.place);
            }
            let Some((spot, mass)) = self.world.get::<Spot>(around).zip(self.world.get::<Mass>(around))
            else {
                continue;
            };
            let solid = &self.solids[mover.solid];
            let kilograms = mover.mass.kilograms;
            let push = (mover.alone.0 - solid.velocity) * kilograms;
            let turns = if mover.mass.upright {
                Vec3::ZERO
            } else {
                solid.loose.inverse().of(mover.alone.1 - solid.spin)
            };
            if !(push.is_finite() && turns.is_finite()) {
                continue;
            }
            let frame = between(self.world, mover.spot.place, spot.place);
            let middle = spot.at + spot.turn.turn(balance(self.world, around, mass)).wide();
            let arm = (frame.point(mover.middle) - middle).narrow();
            let push = frame.direction(push);
            let sum = all.entry(around).or_default();
            sum.0 += push;
            sum.1 += arm.cross(push) + frame.direction(turns);
            sum.2 += kilograms;
        }
        for (around, (push, turns, inside)) in all {
            let Some((spot, mass)) =
                self.world.get::<Spot>(around).copied().zip(self.world.get::<Mass>(around).copied())
            else {
                continue;
            };
            // What is inside comes along, so it has to be moved too.
            let share = mass.kilograms / (mass.kilograms + inside);
            let faster = push.length() * share / mass.kilograms;
            // What lies on something is held by it, and does not wake up from a loose crate.
            let lies = self.world.get::<Moving>(around).is_some_and(Moving::is_asleep)
                && !self.world.list::<Grip>(around).is_empty();
            if faster > if lies { STILL } else { 1e-6 } {
                crate::push::push_and_turn(self.world, around, &spot, &mass, push * share, turns * share);
            }
        }
    }

    /// Of two that touch, one remembers it. Before they sleep the other has to know as well, to notice when what
    /// it lies on is taken away.
    fn hold_each_other(
        &self,
        sleeps: &[bool],
        contacts: &[Contact],
        touching: &[Touching],
        grips: &mut BTreeMap<Entity, Vec<Grip>>,
    ) {
        for (contact, touching) in contacts.iter().zip(touching) {
            let Some(index) = self.known.get(&touching.other).copied().filter(|index| sleeps[*index]) else {
                continue;
            };
            let mover = &self.movers[index];
            let (back, from) = (mover.spot.turn.inverse(), (mover.middle - mover.spot.at).narrow());
            for point in contact.points[..contact.count].iter().filter(|point| point.given > 0.0) {
                let slide = contact.ways[0] * -point.slide[0] - contact.ways[1] * point.slide[1];
                let at = back.turn(point.arm_b + from);
                let grip = Grip { other: touching.who, at, push: point.push, slide, spare: 0.0 };
                grips.entry(mover.who).or_default().push(grip);
            }
        }
    }

    /// Writes down where one of them is now.
    fn settle(&mut self, index: usize, sleeps: bool, tick: u32) {
        let mover = &self.movers[index];
        let (who, mut moving, mut solid) = (mover.who, mover.moving, self.solids[mover.solid]);
        // Better to stop dead than to be nowhere, and to take everything along that it touches.
        if !(solid.velocity.is_finite() && solid.spin.is_finite() && solid.moved.is_finite()) {
            solid = Solid::FIXED;
        }
        (moving.velocity, moving.spin) = (solid.velocity, solid.spin);
        if sleeps {
            (moving.velocity, moving.spin, moving.asleep_since) = (Vec3::ZERO, Vec3::ZERO, tick);
        } else {
            moving.still_for = moving.still_for.min(SLEEPS_AFTER * 0.999);
        }
        if mover.is_place {
            // The place is moved by its spot. That has to end up where the turning around the middle takes it.
            let turned = mover.spot.turn.spun(solid.spin, self.seconds);
            let end = solid.moved - turned.turn(mover.mass.middle) + mover.spot.turn.turn(mover.mass.middle);
            let velocity = if sleeps { Vec3::ZERO } else { end * (1.0 / self.seconds) };
            let spin = moving.spin;
            (moving.given, moving.balanced) = (velocity, mover.mass.middle);
            if let Some(mut place) = self.world.get_mut::<Place>(who)
                && (place.velocity, place.spin) != (velocity, spin)
            {
                (place.velocity, place.spin) = (velocity, spin);
            }
        } else {
            let mut spot = mover.spot;
            spot.turn = (solid.turned * spot.turn).normalized();
            let middle = mover.middle + solid.moved.wide();
            spot.at = middle - spot.turn.turn(mover.mass.middle).wide();
            self.stop_at_walls(mover, &mut spot);
            if spot != mover.spot
                && !sleeps
                && let Some(mut slot) = self.world.get_mut::<Spot>(who)
            {
                *slot = spot;
            }
        }
        self.world.insert(who, moving);
    }

    /// Something fast and small could end up behind a thin wall.
    fn stop_at_walls(&self, mover: &Mover, spot: &mut Spot) {
        let Some(collider) = self.world.get::<Collider>(mover.who) else { return };
        let way = (spot.at - mover.spot.at).narrow();
        let size = collider.size.abs();
        let thin = if collider.form == form::BALL { size.x } else { size.x.min(size.y).min(size.z) };
        #[cfg(fault = "fast_things_go_through_walls")]
        let thin = thin + 1e9;
        if way.length() < thin * 0.25 {
            return;
        }
        let shape = Form::of(collider);
        let start = Spot { at: mover.spot.at + mover.spot.turn.turn(collider.middle).wide(), ..mover.spot };
        // Only its middle, because the rest may already touch something.
        let core = Placed { form: Form::ball((thin * 0.4).max(0.001)), at: Vec3::ZERO, turn: Quat::NONE };
        let what = What::layers(layer::SOLID).but(mover.who);
        let near = self.space.near(self.world, &start, way.length() + thin, what);
        let mut first = f32::MAX;
        for (thing, placed) in near.things() {
            let part = sweep(&core, placed, way, SKIN).map(|touch| touch.part).filter(|part| *part > 0.0);
            let Some(part) = part.filter(|part| *part < first) else { continue };
            // What is loose gives way, and the solver has seen to that.
            if matches!(owner(self.world, *thing, mover.spot.place), Owner::Fixed(_) | Owner::Outside(_)) {
                first = part;
            }
        }
        if let Some(touch) = near.sweep_ground(&core, way, SKIN).filter(|touch| touch.part > 0.0) {
            first = first.min(touch.part);
        }
        // Until its surface is there, and not only its middle.
        let deep = (shape.reach().min(thin) - thin * 0.4 + SKIN).max(0.0);
        let part = (first - deep / way.length()).clamp(0.0, 1.0);
        if part < 1.0 {
            spot.at = mover.spot.at + (way * part).wide();
        }
    }
}
