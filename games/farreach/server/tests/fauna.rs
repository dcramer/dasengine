//! The creatures that the seeds of the worlds have made.

use das_behaviours::{Behaves, Busy, number_of};
use das_entity::{Entity, World};
use das_ground::{Land, Lands};
use das_math::{DVec3, Vec3};
use das_movement::Walker;
use das_physics::Ground;
use das_place::Spot;
use das_server::Host;
use farreach_server::{FarreachRules, fauna, someone};
use farreach_shared::Creature;
use std::collections::BTreeSet;

const CINDER: u32 = 5;
const MOSS: u32 = 11;

fn rows_of(seed: u32) -> BTreeSet<String> {
    let kinds = fauna::invent(seed);
    kinds.iter().flat_map(|kind| kind.rows.iter().map(|row| row.name.clone())).collect()
}

#[test]
fn every_seed_makes_creatures_that_can_live() {
    let mut worlds = BTreeSet::new();
    for seed in 0..300 {
        let book = fauna::book_of(seed).unwrap_or_else(|problem| panic!("seed {seed}: {problem}"));
        assert_eq!(book.text(), fauna::book_of(seed).unwrap().text());
        worlds.insert(rows_of(seed));
    }
    assert!(worlds.len() >= 15, "only {} worlds behave differently", worlds.len());
}

#[test]
fn the_two_planets_are_told_apart_by_what_lives_there() {
    for seed in [CINDER, MOSS] {
        println!("seed {seed}\n{}", fauna::book_of(seed).unwrap().text());
    }
    let (cinder, moss) = (rows_of(CINDER), rows_of(MOSS));
    assert!(cinder.symmetric_difference(&moss).count() >= 4, "{cinder:?}\n{moss:?}");
}

fn planet(world: &World, seed: u32) -> Entity {
    world.view::<&Land>().find(|(_, land)| land.seed == seed).unwrap().0
}

fn ground(world: &mut World, planet: Entity, at: DVec3) -> DVec3 {
    world.derived::<Lands>().of(planet).unwrap().first_surface(at)
}

#[test]
fn they_live_around_whoever_walks_there() {
    for seed in [CINDER, MOSS] {
        let mut host = Host::<FarreachRules>::new();
        let planet = planet(&host.world, seed);
        assert_eq!(host.world.view::<&Creature>().count(), 0);
        let radius = f64::from(host.world.get::<Land>(planet).unwrap().radius);
        let at = ground(&mut host.world, planet, DVec3::new(0.0, radius, 30.0));
        let who = someone(&mut host.world, planet, at + DVec3::Y * 0.3, Vec3::new(1.0, 1.0, 1.0));
        let mut done = BTreeSet::new();
        let names: Vec<String> = rows_of(seed).into_iter().collect();
        for tick in 0..60 * 100 {
            host.step();
            if tick % 1200 == 1199 {
                // Goes right up to one of them.
                let near = host.world.view::<(&Creature, &Spot)>().map(|(_, (_, spot))| spot.at).next();
                if let Some(at) = near {
                    let at = ground(&mut host.world, planet, at + DVec3::new(4.0, 0.0, 0.0));
                    host.world.get_mut::<Spot>(who).unwrap().at = at + DVec3::Y * 0.3;
                }
            }
            for (_, (mind, _)) in host.world.view::<(&Busy, &Creature)>() {
                done.extend(names.iter().filter(|name| number_of(name) == mind.row));
            }
        }
        let all: Vec<(Entity, Spot, String)> = host
            .world
            .view::<(&Creature, &Spot, &Behaves)>()
            .map(|(one, (_, spot, behaves))| {
                let name = fauna::kinds_of(seed).iter().find(|name| number_of(name) == behaves.kind);
                (one, *spot, name.expect("it is from this world").clone())
            })
            .collect();
        println!("seed {seed}: {} creatures did {done:?}", all.len());
        assert!((6..=40).contains(&all.len()), "{} creatures", all.len());
        for (one, spot, name) in &all {
            // On the ground, or in a cave, and never in the rock.
            let up = spot.at.narrow().direction_or(Vec3::Y);
            let lands = host.world.derived::<Lands>();
            let free = lands.of(planet).unwrap().distance(spot.at + (up * 0.4).wide()).0;
            let below = lands.of(planet).unwrap().first_surface(spot.at);
            let high = spot.at.length() - below.length();
            assert!(
                free > 0.0 && high < 3.0,
                "{one}, a {name}, is {high} m over the ground, {free} m from it"
            );
            assert!(host.world.get::<Walker>(*one).unwrap().velocity.is_finite());
        }
        assert!(done.len() >= 4, "they only did {done:?}");
        // Nobody is left where nobody is.
        host.world.despawn(who);
        (0..120).for_each(|_| host.step());
        assert_eq!(host.world.view::<&Creature>().count(), 0);
    }
}
