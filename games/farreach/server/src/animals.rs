//! Herds of grazers on the meadows of Moss, and packs that hunt them.

use crate::Pasture;
use das_entity::{Entity, World};
use das_forces::Driven;
use das_ground::{Grown, Lands};
use das_herds::{Animal, Species, Tame, startle, tame};
use das_math::{DVec3, Vec3};
use das_movement::{Saddle, Walker, own_what_is_ridden, rider_of};
use das_place::Spot;
use farreach_shared::Pilot;

/// Grazers, and those that live on them.
pub const KINDS: [Species; 2] = [Species::START, Species::PACK];
/// How many packs there are around everyone.
const PACKS: usize = 1;
/// Where the feet of a rider hang.
const SEAT: Vec3 = Vec3::new(0.0, 0.42, 0.06);
/// The number of grass in the recipe of Moss.
const GRASS: u16 = 6;
/// Where a herd settles, nothing higher than this grows within so many metres.
const CLEAR: f32 = 3.0;
const CLEARING: f32 = 12.0;
/// How many herds there are around everyone.
const HERDS: usize = 4;
/// A ship that flies this near scares them, in metres.
const SHIP: f32 = 70.0;

pub fn live(world: &mut World, seconds: f32) {
    let Some(planet) = world.only::<Pasture>() else { return };
    let lands = world.derived::<Lands>();
    let Some(land) = lands.of(planet) else { return };
    // On grass, and that is never under water.
    let suits = |_: &World, _: Entity, at: DVec3| {
        let ground = land.first_surface(at);
        (land.matter_at(ground) == GRASS).then_some(ground)
    };
    // They settle in clearings, where there is grass to eat and danger can be seen.
    let growths = &land.field().recipe().growths;
    let tree = |grown: &Grown| growths[usize::from(grown.which)].tall > CLEAR;
    let open = |world: &World, place: Entity, at: DVec3| {
        suits(world, place, at).filter(|at| land.nearest_that(*at, CLEARING, tree).is_none())
    };
    let wild = world.view::<&Animal>().filter(|(one, animal)| animal.kind == 0 && !world.has::<Saddle>(*one));
    let wild: Vec<Entity> = wild.map(|(one, _)| one).collect();
    for one in wild {
        world.insert(one, Saddle { seat: SEAT, ..Saddle::default() });
    }
    // Whoever gets on one has tamed it.
    let ridden: Vec<(Entity, Entity)> = world
        .view::<(&Animal, &Saddle)>()
        .filter_map(|(one, _)| Some((one, rider_of(world, one)?)))
        .filter(|(one, who)| world.get::<Tame>(*one).is_none_or(|tame| tame.by != *who))
        .collect();
    ridden.into_iter().for_each(|(one, who)| tame(world, one, who));
    own_what_is_ridden(world);
    let people: Vec<Entity> = world.view::<(&Walker, &Pilot)>().map(|(who, _)| who).collect();
    das_herds::settle(world, planet, (0, &KINDS[0]), HERDS, &people, &open);
    das_herds::settle(world, planet, (1, &KINDS[1]), PACKS, &people, &open);
    if world.tick.is_multiple_of(20) {
        let flying = world.view::<(&Spot, &Driven)>();
        let flying =
            flying.filter(|(_, (spot, driven))| spot.place == planet && driven.velocity.length() > 4.0);
        let flying: Vec<DVec3> = flying.map(|(_, (spot, _))| spot.at).collect();
        flying.into_iter().for_each(|at| startle(world, planet, at, SHIP, &KINDS));
    }
    // Whoever keeps low is not noticed. So one can get close enough to ride.
    let low = |who: &Entity| world.get::<Walker>(*who).is_some_and(|walker| walker.crouch > 0.8);
    let seen: Vec<Entity> = people.into_iter().filter(|who| !low(who)).collect();
    das_herds::live(world, &KINDS, &seen, &suits, seconds);
}
