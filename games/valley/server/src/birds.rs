//! Birds that flee from people and stones, and stones that people throw at them.

use crate::Home;
use das_birds::{Birds, Wild, asleep};
use das_entity::{Entity, World};
use das_game::Surroundings;
use das_ground::Lands;
use das_math::{DVec3, Vec3};
use das_movement::{Legs, Walker, eyes};
use das_net::announce;
use das_physics::{Ground, Space, What, layer};
use das_place::{Spot, gravity_at, seen_from};
use valley_shared::{Guest, Stone, Struck, roosts};

/// Metres a second, and how wide a stone is.
const THROW: f32 = 27.0;
const WIDE: f32 = 0.12;
/// Ticks between two throws, and how long a stone lies there.
const EVERY: u32 = 30;
const LIES: u32 = 1200;
/// A stone that comes down this near makes them fly up.
const FRIGHT: f32 = 22.0;

das_entity::component! {
    /// When somebody can throw again.
    pub struct Arm {
        ready: u32 = 0,
    }
}

pub fn throw(world: &mut World, player: Entity) {
    let tick = world.tick;
    if world.get_or_default::<Arm>(player).ready > tick {
        return;
    }
    let Some(body) = world.get::<Spot>(player) else { return };
    let (walker, legs) = (world.get_or_default::<Walker>(player), world.get_or_default::<Legs>(player));
    let eyes = eyes(body, &walker, &legs);
    // From the right hand to what is in the middle of the picture, and a little up, because it falls on its way.
    let hand = eyes.turn.turn(Vec3::new(0.25, -0.1, -0.5));
    let velocity = eyes.turn.turn(Vec3::new(-0.01, 0.06, -1.0)) * THROW + walker.velocity;
    let spot = Spot { at: eyes.at + hand.wide(), ..eyes };
    world.spawn((spot, Stone { velocity, by: player, since: tick }));
    world.insert(player, Arm { ready: tick + EVERY });
}

pub fn live(world: &mut World, seconds: f32) {
    let Some(home) = world.only::<Home>() else { return };
    let lands = world.derived::<Lands>();
    let Some(land) = lands.of(home) else { return };
    let ground = |at: DVec3| roosts(land, at);
    let people: Vec<(DVec3, f32)> = world
        .view::<(&Spot, &Walker, &Guest)>()
        .filter(|(_, (spot, ..))| spot.place == home)
        .map(|(_, (spot, walker, _))| (spot.at, walker.velocity.length()))
        .collect();
    let now = f64::from(world.tick) * f64::from(seconds);
    // The sun stays, and the world turns, so the hour is another at each place.
    let sun =
        world.get::<Spot>(home).and_then(|spot| world.get::<Surroundings>(spot.place)).map(|light| light.sun);
    let sun = sun.unwrap_or(Vec3::Y);
    let turn = world.get_or_default::<Spot>(home).turn;
    let wild = |at: DVec3| {
        let sleep = asleep(sun.dot(turn.turn(at.narrow().direction_or(Vec3::Y))));
        Wild { place: home, kind: &Birds::START, now, sleep, ground: &ground }
    };
    // Ten times a second is soon enough for whoever walks.
    if world.tick.is_multiple_of(6) {
        for (at, fast) in &people {
            wild(*at).startle(world, *at, 14.0 + fast * 2.5);
        }
    }
    let stones: Vec<(Entity, Spot, Stone)> =
        world.view::<(&Spot, &Stone)>().map(|(who, (spot, stone))| (who, *spot, *stone)).collect();
    for (who, mut spot, mut stone) in stones {
        if stone.velocity == Vec3::ZERO {
            if world.tick > stone.since + LIES {
                world.despawn(who);
            }
            continue;
        }
        stone.velocity += gravity_at(world, spot.place, spot.at) * seconds;
        let way = stone.velocity * seconds;
        let from = seen_from(world, &spot, home).0;
        let wild = wild(from);
        if let Some(bird) = wild.hit(world, from, way, WIDE) {
            wild.fell(world, &bird, stone.velocity * 0.25);
            announce(world, Spot { at: bird.at, ..spot }, 120.0, Entity::NONE, Struck { bird: true });
            wild.startle(world, bird.at, FRIGHT * 2.0);
            stone.velocity = stone.velocity * 0.2;
        }
        let space = world.derived::<Space>();
        let hit = space.ray(world, &spot, way, What::layers(layer::SOLID | layer::BODY).but(stone.by));
        let drowns = land.water_over(from).is_some_and(|over| over > 0.0);
        if let Some(hit) = hit {
            spot.at += (way * hit.part + hit.normal * (WIDE / 2.0)).wide();
            stone.velocity = Vec3::ZERO;
            announce(world, spot, 60.0, Entity::NONE, Struck::default());
            wild.startle(world, from, FRIGHT);
        } else if drowns || world.tick > stone.since + LIES {
            world.despawn(who);
            continue;
        } else {
            spot.at += way.wide();
        }
        world.insert(who, spot);
        world.insert(who, stone);
    }
    let people: Vec<DVec3> = people.into_iter().map(|(at, _)| at).collect();
    wild(DVec3::ZERO).live(world, &people, seconds);
}
