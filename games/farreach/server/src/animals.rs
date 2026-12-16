//! Herds of grazers on the meadows of Moss.

use crate::Pasture;
use das_entity::{Entity, World};
use das_forces::Driven;
use das_ground::{Grown, Lands};
use das_herds::{Species, startle};
use das_math::DVec3;
use das_movement::Walker;
use das_place::Spot;
use farreach_shared::Pilot;

pub const GRAZER: Species = Species::START;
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
    let people: Vec<Entity> = world.view::<(&Walker, &Pilot)>().map(|(who, _)| who).collect();
    das_herds::settle(world, planet, (0, &GRAZER), HERDS, &people, &open);
    if world.tick.is_multiple_of(20) {
        let flying = world.view::<(&Spot, &Driven)>();
        let flying =
            flying.filter(|(_, (spot, driven))| spot.place == planet && driven.velocity.length() > 4.0);
        let flying: Vec<DVec3> = flying.map(|(_, (spot, _))| spot.at).collect();
        flying.into_iter().for_each(|at| startle(world, planet, at, SHIP, &[GRAZER]));
    }
    das_herds::live(world, &[GRAZER], &people, &suits, seconds);
}
