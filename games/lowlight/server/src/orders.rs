//! What players ask for: bodies, weapons, buildings and the overseer's seat.

use crate::{builds, people, team};
use das_combat::{Arms, Health, weapon};
use das_entity::{Entity, World};
use das_math::Vec3;
use das_net::announce_to;
use das_place::Spot;
use lowlight_shared::{BROOD, Building, Note, Order, Player, Team, enemy, kinds, note, order, side_of};

/// How close to a core or a heart its overseer must stand to take the seat.
const SEAT: f32 = 7.0;
/// How close to a supply or a core someone must stand to buy.
const SHOP: f32 = 7.0;
/// An overseer's call holds for this many ticks.
pub const CALL: u32 = 60 * 25;

pub fn obey(world: &mut World) {
    for wanted in world.hear::<Order>() {
        if let Some(what) = answer(world, &wanted) {
            announce_to(world, wanted.player, Note { what, about: wanted.order });
        }
    }
}

/// The nearest finished building of a side with one of these kinds, and how far it is.
fn nearest(world: &World, who: Entity, wanted: &[u32]) -> Option<(Entity, f32)> {
    let (at, side) = (world.get::<Spot>(who)?.at, side_of(world, who));
    let all = world.view::<(&Building, &Spot)>();
    let fit = all.filter(|(entity, (building, _))| {
        building.works && wanted.contains(&building.kind) && side_of(world, *entity) == side
    });
    fit.map(|(entity, (_, spot))| (entity, spot.at.distance(at) as f32)).min_by(|a, b| a.1.total_cmp(&b.1))
}

fn answer(world: &mut World, wanted: &Order) -> Option<u32> {
    let who = wanted.player;
    let player = *world.get::<Player>(who)?;
    let side = side_of(world, who);
    let alive = world.has::<Health>(who);
    match wanted.order {
        order::OVERSEE if player.oversees => {
            people::wake(world, who);
            Some(note::DONE)
        }
        order::OVERSEE => {
            let taken = world
                .view::<&Player>()
                .any(|(other, player)| player.oversees && side_of(world, other) == side);
            if taken {
                return Some(note::TAKEN);
            }
            let near = nearest(world, who, &[kinds::CORE, kinds::HEART]).is_some_and(|(_, far)| far < SEAT);
            if !alive || !near {
                return Some(note::NOT_HERE);
            }
            people::oversee(world, who);
            Some(note::DONE)
        }
        order::RALLY if player.oversees => {
            let (entity, _) = team(world, side)?;
            let until = world.tick + CALL;
            let mut team = world.get_mut::<Team>(entity)?;
            (team.rally, team.calls_until) = (wanted.point, until);
            Some(note::DONE)
        }
        order::SWITCH => {
            people::switch(world, who, enemy(side));
            Some(note::DONE)
        }
        order if order > order::PLACE => {
            if !player.oversees || !wanted.point.is_finite() {
                return Some(note::NOT_HERE);
            }
            Some(builds::order(world, order - order::PLACE, side, wanted.point))
        }
        order if order > order::BUY => Some(buy(world, who, &player, order - order::BUY)),
        order if order > order::BECOME => Some(become_(world, who, &player, order - order::BECOME)),
        _ => None,
    }
}

fn buy(world: &mut World, who: Entity, player: &Player, number: u32) -> u32 {
    let Some(arm) = kinds::arm(number).filter(|arm| arm.cost > 0.0) else { return note::NOT_HERE };
    let near = nearest(world, who, &[kinds::SUPPLY, kinds::CORE]).is_some_and(|(_, far)| far < SHOP);
    let (Some(mut arms), true, true) = (world.get::<Arms>(who).copied(), near, player.kind == kinds::WARDEN)
    else {
        return note::NOT_HERE;
    };
    if arms.weapons().contains(&number) {
        return note::TAKEN;
    }
    if player.points < arm.cost {
        return note::TOO_POOR;
    }
    let rounds = weapon(world, number).map_or(0, |weapon| weapon.rounds as u16);
    // A shotgun takes the rifle's place. A launcher is carried as well.
    if number == kinds::SHOTGUN {
        (arms.weapon_0, arms.rounds_0, arms.spare_0) = (number, rounds, rounds * 5);
    } else {
        (arms.weapon_3, arms.rounds_3, arms.spare_3) = (number, rounds, rounds * 3);
    }
    world.insert(who, arms);
    if let Some(mut player) = world.get_mut::<Player>(who) {
        player.points -= arm.cost;
    }
    note::DONE
}

fn become_(world: &mut World, who: Entity, player: &Player, kind: u32) -> u32 {
    let body = kinds::body(kind);
    if kind == 0
        || kind as usize > kinds::BODIES.len()
        || body.side != side_of(world, who)
        || body.side != BROOD
    {
        return note::NOT_HERE;
    }
    if player.kind == kind {
        return note::TAKEN;
    }
    let (Some(health), Some(spot)) = (world.get::<Health>(who).copied(), world.get::<Spot>(who).copied())
    else {
        return note::NOT_HERE;
    };
    if player.points < body.cost {
        return note::TOO_POOR;
    }
    // Only upright, and with room for the new body. Its own old body does not count.
    let size = Vec3::new(body.legs.radius * 2.0, body.legs.height, body.legs.radius * 2.0);
    let old = world.remove::<das_physics::Collider>(who);
    world.refresh::<das_physics::Space>();
    let fits = spot.turn.up().y > 0.9 && crate::fits(world, spot.at, spot.turn, size);
    if let Some(old) = old {
        world.insert(who, old);
    }
    if !fits {
        return note::NOT_HERE;
    }
    if let Some(mut slot) = world.get_mut::<Player>(who) {
        slot.points -= body.cost;
        slot.kind = kind;
    }
    people::put_in_body(world, who, (health.now / health.most).max(0.3));
    note::DONE
}
