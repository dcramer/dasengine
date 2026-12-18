//! What is true in Rounds. Browsers never see this code, and cannot change anything but through their input.

use das_entity::{Entity, World};
use das_game::{Lamp, Shape, Surroundings};
use das_math::{DVec3, Random, Vec3};
use das_movement::{Legs, Walker};
use das_net::{Everywhere, announce};
use das_physics::{Collider, form, layer};
use das_place::{Place, Spot, offset};
use das_server::{Account, Rules};
use rounds_shared::{Gathered, Orb, Points, Round, Rounds};

/// How far the field reaches from its middle, in metres.
pub const FIELD: f32 = 20.0;
/// How many orbs there are at any time.
pub const ORBS: usize = 12;
/// Closer than this and an orb is gathered.
pub const GRASP: f32 = 1.1;

das_entity::component! {
    /// Where players start. Without a word after its name, a component never leaves the server.
    pub struct Field {}
}

pub struct RoundsRules;

impl Rules for RoundsRules {
    type Game = Rounds;

    /// Fills the empty world.
    fn start(world: &mut World) {
        world.register::<Field>();
        // Everything is in some place, and the place says where down is.
        let gravity = Vec3::new(0.0, -9.81, 0.0);
        let light = Surroundings {
            sun: Vec3::new(-0.7, 0.35, -0.5),
            sun_strength: 4.0,
            air: 1.0,
            clouds: 0.3,
            ..Surroundings::default()
        };
        let field = world.spawn((Spot::default(), Place { gravity, ..Place::default() }, light, Field {}));
        let grass =
            Shape { color: Vec3::new(0.34, 0.42, 0.28), lines: 1.0, roughness: 0.9, ..Shape::default() };
        solid(world, field, Vec3::new(0.0, -0.5, 0.0), Vec3::new(FIELD * 2.0, 1.0, FIELD * 2.0), grass);
        let wall = Shape { color: Vec3::new(0.62, 0.55, 0.46), roughness: 0.8, ..Shape::default() };
        for side in [-1.0, 1.0] {
            let (at, long) = (side * (FIELD + 0.25), FIELD * 2.0 + 1.0);
            solid(world, field, Vec3::new(at, 1.0, 0.0), Vec3::new(0.5, 2.0, long), wall);
            solid(world, field, Vec3::new(0.0, 1.0, at), Vec3::new(long, 2.0, 0.5), wall);
        }
        world.spawn((Round::default(), Everywhere {}));
        for number in 0..ORBS {
            place_orb(world, field, number as u64);
        }
    }

    /// Makes something for a new player to control.
    fn join(world: &mut World, _: Account) -> Entity {
        let Some(field) = world.only::<Field>() else { return Entity::NONE };
        let mut random = Random::for_each_of(1, u64::from(world.tick), world.count() as u64);
        let at = DVec3::new(f64::from(random.between(-3.0, 3.0)), 0.0, f64::from(random.between(-3.0, 3.0)));
        let legs = Legs::default();
        let size = Vec3::new(legs.radius * 2.0, legs.height, legs.radius * 2.0);
        let middle = Vec3::new(0.0, legs.height / 2.0, 0.0);
        let color = Vec3::new(random.between(0.3, 0.9), random.between(0.3, 0.9), random.between(0.3, 0.9));
        let shape = Shape { size, middle, rounding: legs.radius, color, ..Shape::default() };
        let body = Collider { size, middle, form: form::CAPSULE, layers: layer::BODY };
        let spot = Spot { at, place: field, ..Spot::default() };
        world.spawn((spot, Walker::default(), legs, body, shape, Points::default()))
    }

    /// Everything that happens in one tick, after the players have moved. 60 times a second.
    fn tick(world: &mut World, seconds: f32) {
        gather(world);
        count_down(world, seconds);
    }
}

/// Ends the round when its time is up: names the winner, and lets everyone start again from nothing.
fn count_down(world: &mut World, seconds: f32) {
    let Some(round) = world.only::<Round>() else { return };
    let left = world.get_or_default::<Round>(round).seconds_left - seconds;
    if left > 0.0 {
        world.get_mut::<Round>(round).unwrap().seconds_left = left;
        return;
    }
    let mut winner = (0, Entity::NONE);
    let mut players = Vec::new();
    world.each::<(&Points,)>(|player, (points,)| {
        players.push(player);
        if points.points > winner.0 {
            winner = (points.points, player);
        }
    });
    for player in players {
        world.insert(player, Points::default());
    }
    world.insert(round, Round { winner: winner.1, ..Round::default() });
}

/// Something that nobody walks through.
fn solid(world: &mut World, place: Entity, at: Vec3, size: Vec3, look: Shape) {
    let spot = Spot { at: at.wide(), place, ..Spot::default() };
    world.spawn((spot, Collider { size, ..Collider::default() }, Shape { size, ..look }));
}

/// `number` makes two orbs of the same tick land in different places. The same tick and number always give the same
/// place, so a replay shows the same match.
fn place_orb(world: &mut World, field: Entity, number: u64) {
    let mut random = Random::for_each_of(2, u64::from(world.tick), number);
    let mut within = || f64::from(random.between(1.0 - FIELD, FIELD - 1.0));
    let at = DVec3::new(within(), 0.9, within());
    let color = Vec3::new(1.0, 0.72, 0.3);
    let size = Vec3::new(0.4, 0.4, 0.4);
    let look = Shape { size, rounding: 0.2, color, glow: 5.0, ..Shape::default() };
    let light = Lamp { color, strength: 2.0, reach: 5.0, ..Lamp::default() };
    world.spawn((Spot { at, place: field, ..Spot::default() }, look, light, Orb::default()));
}

/// Whoever touches an orb gets its points, and a new one appears somewhere else.
fn gather(world: &mut World) {
    let mut orbs = Vec::new();
    world.each::<(&Spot, &Orb)>(|orb, (spot, value)| orbs.push((orb, *spot, value.worth)));
    let mut players = Vec::new();
    world.each::<(&Spot, &Points)>(|player, (spot, _)| players.push((player, *spot)));
    for (orb, spot, worth) in orbs {
        let near = |body: &Spot| offset(world, body, &spot).length() < GRASP;
        let Some((player, _)) = players.iter().find(|(_, body)| near(body)) else { continue };
        if let Some(mut points) = world.get_mut::<Points>(*player) {
            points.points += worth;
        }
        world.despawn(orb);
        announce(world, spot, 40.0, Entity::NONE, Gathered { worth });
        place_orb(world, spot.place, orb.to_bits());
    }
}
