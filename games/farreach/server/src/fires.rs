//! What burns on Moss: grass quickly, trees for a long time, until they fall.

use crate::animals;
use das_entity::{Entity, World};
use das_fire::{Burns, Fuel, ignite};
use das_ground::{Lands, topple};
use das_math::{DVec3, Vec3};
use das_physics::Ground;
use das_place::Spot;
use das_weather::Weather;
use farreach_shared::{GRASS, breeze};

const MEADOW: Fuel = Fuel { seconds: 14.0, catches: 8.0, hot: 1.0, kind: 1 };
const TRUNK: Fuel = Fuel { seconds: 45.0, catches: 16.0, hot: 1.7, kind: 2 };
/// Metres up a tree that burn.
const UP: f32 = 7.0;

pub struct Green;

impl Burns for Green {
    fn fuel(&self, world: &World, place: Entity, at: DVec3) -> Option<Fuel> {
        let lands = world.derived_before::<Lands>()?;
        let land = lands.of(place)?;
        let high = land.distance(at).0;
        if !(-0.5..UP).contains(&high) {
            return None;
        }
        let recipe = land.field().recipe();
        let wood = |tree: &das_ground::Grown| tree.strength(recipe).is_some();
        // The middle of a cell can be this far from a trunk that goes through it.
        if land.nearest_that(at, 0.6, wood).is_some() {
            return Some(TRUNK);
        }
        (high < 0.5 && land.matter_at(land.first_surface(at)) == GRASS).then_some(MEADOW)
    }

    fn wind(&self, world: &World, place: Entity, at: DVec3) -> Vec3 {
        world.get::<Weather>(place).map_or(Vec3::ZERO, |weather| breeze(weather, at))
    }

    fn wet(&self, world: &World, place: Entity, _: DVec3) -> f32 {
        world.get::<Weather>(place).map_or(0.0, |weather| weather.rain.max(weather.wet * 0.5))
    }

    /// Only where there is weather there is air.
    fn air(&self, world: &World, place: Entity, _: DVec3) -> f32 {
        f32::from(world.has::<Weather>(place))
    }
}

/// Sets what grows around a point on fire.
pub fn set(world: &mut World, land: Entity, at: DVec3, reach: f32) -> usize {
    ignite(world, &Green, land, at, reach)
}

pub fn burn(world: &mut World, seconds: f32) {
    let news = das_fire::run(world, &Green, seconds);
    // Whoever stands near it runs away.
    if let Some(first) = news.iter().find(|news| !news.over) {
        animals::scare(world, &Spot { at: first.at, place: first.place, ..Spot::default() }, 25.0);
    }
    for news in news.iter().filter(|news| news.over && news.kind == TRUNK.kind) {
        let high =
            world.derived_before::<Lands>().and_then(|lands| Some(lands.of(news.place)?.distance(news.at).0));
        if high.is_some_and(|high| high < 0.5) {
            let push = Green.wind(world, news.place, news.at);
            // Several cells touch one trunk. The first that is burnt through lets it fall.
            let _ = topple(world, news.place, news.at, 0.6, push, f32::MAX);
        }
    }
}
