//! Players and bots: how they come, fall, come back and go.

use crate::{bots::Bot, settings, station};
use das_calls::Caller;
use das_combat::{Arms, Health, Side};
use das_entity::{Entity, World};
use das_math::{DVec3, Quat, Random, Vec3};
use das_movement::{Legs, Walker};
use das_net::{Everywhere, announce_to};
use das_physics::{Collider, form, layer};
use das_place::Spot;
use das_server::{MatchOver, Skill, fair_sides};
use lowlight_shared::{
    BROOD, Building, Cocoon, Note, Player, Score, View, WARDENS, kinds, map, note, side_of,
};

fn count(world: &World, side: u32, bots: bool) -> usize {
    world
        .view::<(&Player, &Side)>()
        .filter(|(who, (_, s))| s.number == side && world.has::<Bot>(*who) == bots)
        .count()
}

das_entity::component! {
    /// When a player came. Whoever sees only the end of a match has not lost it.
    pub struct Came {
        tick: u32 = 0,
    }
}

das_entity::component! {
    /// When somebody was hurt last.
    pub struct Fought {
        tick: u32 = 0,
    }

    /// The body that an overseer comes back to. Their weapons they keep.
    pub struct Seated {
        health: f32 = 1.0,
    }
}

/// Everyone who was there for at least half of the match that is over, the winners first.
pub fn judged(world: &World, winner: u32, since: u32) -> MatchOver {
    let half = since + world.tick.saturating_sub(since) / 2;
    let of = |wins: bool| {
        let all = world.view::<(&Player, &Side, &Came)>();
        let there = all.filter(|(who, (_, side, came))| {
            (side.number == winner) == wins && came.tick <= half && !world.has::<Bot>(*who)
        });
        there.map(|(who, _)| who).collect()
    };
    MatchOver { sides: vec![of(true), of(false)], draw: false }
}

/// Shares the people out anew, so that both sides are about as good. As few as possible have to change.
pub fn even_out(world: &mut World) {
    let all = world.view::<(&Player, &Side)>().filter(|(who, _)| !world.has::<Bot>(*who));
    let people: Vec<(Entity, u32)> = all.map(|(who, (_, side))| (who, side.number)).collect();
    let skills: Vec<Skill> = people.iter().map(|(who, _)| world.get_or_default::<Skill>(*who)).collect();
    let of = fair_sides(&skills, 2);
    let side = |half: usize, turned: bool| if (half == 0) == turned { BROOD } else { WARDENS };
    let changes =
        |turned| people.iter().zip(&of).filter(|((_, now), half)| side(**half, turned) != *now).count();
    let turned = changes(true) < changes(false);
    for ((who, now), half) in people.iter().zip(&of) {
        let number = side(*half, turned);
        if number != *now {
            world.insert(*who, Side { number });
            announce_to(world, *who, Note { what: note::SIDE, about: number });
            let score = world.get_or_default::<Player>(*who).score;
            if let Some(mut score) = world.get_mut::<Score>(score) {
                score.side = number;
            }
        }
    }
}

/// Someone new, on the side that needs them more.
pub fn join(world: &mut World, bot_for: Option<u32>) -> Entity {
    let side = bot_for.unwrap_or_else(|| {
        if count(world, BROOD, false) < count(world, WARDENS, false) { BROOD } else { WARDENS }
    });
    let mut random = Random::for_each_of(21, u64::from(world.tick), world.count() as u64);
    let player = world.spawn((
        Spot { place: station(world), ..Spot::default() },
        Player::default(),
        Side { number: side },
        Caller::default(),
    ));
    let bot = bot_for.is_some();
    // A name that nobody has yet, as long as there are any.
    let used: Vec<u32> = world.view::<&Score>().map(|(_, score)| score.name).collect();
    let first = random.below(kinds::names() as u32);
    let mut names = (0..kinds::names() as u32).map(|i| (first + i) % kinds::names() as u32);
    let name = names.find(|name| !used.contains(name)).unwrap_or(first);
    let score = Score { player, side, name, bot, ..Score::default() };
    let score = world.spawn((score, Everywhere {}));
    if let Some(mut player) = world.get_mut::<Player>(player) {
        player.score = score;
    }
    if bot {
        world.insert(player, Bot::default());
    }
    world.insert(player, Came { tick: world.tick });
    reset(world, player);
    player
}

pub fn forget(world: &mut World, player: Entity) {
    world.despawn(world.get_or_default::<Player>(player).score);
    world.despawn(player);
}

/// As at the start of a match.
pub fn reset(world: &mut World, player: Entity) {
    let kind = if side_of(world, player) == BROOD { kinds::SKITTER } else { kinds::WARDEN };
    leave_body(world, player);
    let score = world.get_or_default::<Player>(player).score;
    world.insert(player, Player { kind, points: 10.0, score, ..Player::default() });
    if let Some(mut score) = world.get_mut::<Score>(score) {
        (score.kills, score.deaths) = (0, 0);
    }
    wake(world, player);
}

/// Only a player without a body is left.
pub fn leave_body(world: &mut World, player: Entity) {
    world.remove::<Collider>(player);
    world.remove::<Health>(player);
    world.remove::<Walker>(player);
    world.remove::<Legs>(player);
    world.remove::<Arms>(player);
    world.remove::<Cocoon>(player);
    das_paths::stop(world, player);
}

/// Opens the cocoons whose time has come. One without room for the new body waits until there is some.
pub fn hatch(world: &mut World) {
    let tick = world.tick;
    let due: Vec<(Entity, u32)> = world
        .view::<(&Cocoon, &Health)>()
        .filter(|(_, (cocoon, _))| cocoon.until <= tick)
        .map(|(who, (cocoon, _))| (who, cocoon.kind))
        .collect();
    for (who, kind) in due {
        let Some(spot) = world.get::<Spot>(who).copied() else { continue };
        let legs = kinds::body(kind).legs;
        let old = world.remove::<Collider>(who);
        world.refresh::<das_physics::Space>();
        let size = Vec3::new(legs.radius * 2.0, legs.height, legs.radius * 2.0);
        let free = crate::orders::free_near(world, &spot, size);
        if let Some(old) = old {
            world.insert(who, old);
        }
        let Some(at) = free else { continue };
        if let Some(mut spot) = world.get_mut::<Spot>(who) {
            spot.at = at;
        }
        if let Some(mut slot) = world.get_mut::<Player>(who) {
            slot.kind = kind;
        }
        world.remove::<Cocoon>(who);
        let health = world.get_or_default::<Health>(who);
        put_in_body(world, who, (health.now / health.most.max(1.0)).max(0.3));
    }
}

/// Gives a player the body of their kind, where they stand.
pub fn put_in_body(world: &mut World, player: Entity, part: f32) {
    let body = kinds::body(world.get_or_default::<Player>(player).kind);
    let legs = body.legs;
    let size = Vec3::new(legs.radius * 2.0, legs.height, legs.radius * 2.0);
    let middle = Vec3::new(0.0, legs.height / 2.0, 0.0);
    world.insert(player, legs);
    world.insert(player, Walker::default());
    world.insert(player, Collider { size, middle, form: form::CAPSULE, layers: layer::BODY });
    let [health, armour] = crate::studies::more(world, side_of(world, player));
    let (most, most_armour) = (body.health + health, body.armour + armour);
    world.insert(player, Health { now: most * part, most, armour: most_armour * part, most_armour });
    let arms = Arms::with(world, body.weapons, kinds::MAGAZINES[0]);
    world.insert(player, arms);
}

/// Where a side comes back to life: its core or its hearts and wombs. `towards` picks the nearest.
pub fn home(world: &World, side: u32, towards: Option<DVec3>) -> Option<DVec3> {
    let all = world.view::<(&Building, &Side, &Spot)>();
    let homes = all.filter(|(_, (building, s, _))| {
        s.number == side
            && building.done >= 1.0
            && matches!(building.kind, kinds::CORE | kinds::HEART | kinds::WOMB)
    });
    let homes = homes.map(|(_, (.., spot))| spot.at);
    match towards {
        Some(to) => homes.min_by(|a, b| a.distance(to).total_cmp(&b.distance(to))),
        None => homes.into_iter().next(),
    }
}

/// Puts a player back into the station with a new body. If there is no room near home, they wait a moment longer.
pub fn wake(world: &mut World, player: Entity) {
    let side = side_of(world, player);
    let rally = crate::team(world, side)
        .filter(|(_, team)| team.calls_until > world.tick)
        .map(|(_, team)| team.rally);
    let Some(home) = home(world, side, rally) else { return };
    let mut random = Random::for_each_of(22, u64::from(world.tick), player.to_bits());
    let size = kinds::body(world.get_or_default::<Player>(player).kind).legs;
    let size = Vec3::new(size.radius * 2.0, size.height, size.radius * 2.0);
    let place = station(world);
    let mut free = None;
    for attempt in 0..24 {
        let (far, around) =
            (random.between(2.6, 4.0 + attempt as f32 * 0.2), random.between(0.0, std::f32::consts::TAU));
        let way = Vec3::new(das_math::sin(around), 0.0, das_math::cos(around));
        let at = home + (way * far).wide() + DVec3::new(0.0, 0.05, 0.0);
        // Someone who just came may not be known yet, so nobody lands on the same point twice.
        let taken = world
            .view::<(&Walker, &Spot)>()
            .any(|(who, (_, other))| who != player && other.at.distance(at) < 0.9);
        // Behind a wall there is nothing in the way either, but no way out.
        let inside = map::room_at(at.x as f32, at.z as f32) > 0;
        if inside && crate::fits(world, at, Quat::NONE, size) {
            // With their eyes on the way out.
            let out = map::way_out(at.x as f32, at.z as f32).unwrap_or(home.narrow());
            let ahead = (out - at.narrow()).along_plane(Vec3::Y).direction_or(way * -1.0);
            free = Some(Spot { at, place, turn: Quat::facing(ahead, Vec3::Y) });
            if !taken {
                break;
            }
        }
    }
    let Some(spot) = free else {
        let soon = world.tick + 10;
        if let Some(mut player) = world.get_mut::<Player>(player) {
            player.back_at = soon;
        }
        return;
    };
    world.insert(player, spot);
    if let Some(mut player) = world.get_mut::<Player>(player) {
        (player.back_at, player.oversees) = (0, false);
    }
    put_in_body(world, player, 1.0);
}

pub fn fall(world: &mut World, player: Entity) {
    let sooner = |side| crate::team(world, side).map_or(0.0, |(_, team)| crate::studies::sum!(team, Back));
    let after = (settings(world).back_after - sooner(side_of(world, player))).max(3.0);
    let back_at = world.tick + (after * 60.0) as u32;
    let side = side_of(world, player);
    let Some(mut slot) = world.get_mut::<Player>(player) else { return };
    slot.back_at = back_at;
    // A better body is lost with its life.
    slot.kind = if side == BROOD { kinds::SKITTER } else { kinds::WARDEN };
    let score = slot.score;
    if let Some(mut score) = world.get_mut::<Score>(score) {
        score.deaths += 1;
    }
    leave_body(world, player);
}

pub fn reward(world: &mut World, player: Entity, points: f32, kill: bool) {
    let Some(mut slot) = world.get_mut::<Player>(player) else { return };
    slot.points = (slot.points + points).min(100.0);
    let score = slot.score;
    if kill && let Some(mut score) = world.get_mut::<Score>(score) {
        score.kills += 1;
    }
}

pub fn come_back(world: &mut World) {
    let tick = world.tick;
    let due: Vec<_> = world
        .view::<&Player>()
        .filter(|(_, player)| player.back_at > 0 && player.back_at <= tick)
        .map(|(who, _)| who)
        .collect();
    due.into_iter().for_each(|player| wake(world, player));
}

/// Steps out of the body and looks down on the map.
pub fn oversee(world: &mut World, player: Entity) {
    let at = world.get_or_default::<Spot>(player).at;
    let (arms, health) = (world.get::<Arms>(player).copied(), world.get_or_default::<Health>(player));
    leave_body(world, player);
    if let Some(arms) = arms {
        world.insert(player, arms);
        world.insert(player, Seated { health: (health.now / health.most.max(1.0)).clamp(0.05, 1.0) });
    }
    world.insert(player, View { at, ..View::default() });
    if let Some(mut player) = world.get_mut::<Player>(player) {
        player.oversees = true;
    }
}

/// Back into the body, as it was.
pub fn leave_seat(world: &mut World, player: Entity) {
    let (arms, seated) = (world.get::<Arms>(player).copied(), world.remove::<Seated>(player));
    wake(world, player);
    if !world.has::<Health>(player) {
        return; // There was no room, and it comes back a moment later.
    }
    if let Some((arms, seated)) = arms.zip(seated) {
        world.insert(player, arms);
        if let Some(mut health) = world.get_mut::<Health>(player) {
            (health.now, health.armour) = (health.most * seated.health, health.most_armour * seated.health);
        }
    }
}

/// Bots take every seat that no player wants.
pub fn fill_up(world: &mut World) {
    let most = settings(world).each_side.min(125) as usize;
    for side in [WARDENS, BROOD] {
        let (people, bots) = (count(world, side, false), count(world, side, true));
        if people + bots < most {
            join(world, Some(side));
        } else if bots > 0 && people + bots > most {
            let mut all = world.view::<(&Bot, &Side)>().filter(|(_, (_, s))| s.number == side);
            let last = all.next().map(|(who, _)| who);
            drop(all);
            last.into_iter().for_each(|bot| forget(world, bot));
        }
    }
}

/// Changes a player's side. Their line on the board stays.
pub fn switch(world: &mut World, player: Entity, side: u32) {
    world.insert(player, Side { number: side });
    let score = world.get_or_default::<Player>(player).score;
    if let Some(mut score) = world.get_mut::<Score>(score) {
        score.side = side;
    }
    let health = world.get_or_default::<Health>(player);
    let since = world.get::<Fought>(player).map_or(u32::MAX, |fought| world.tick - fought.tick);
    let back_at = world.get_or_default::<Player>(player).back_at;
    let calm = world.has::<Health>(player) && health.now >= health.most && since > 600;
    reset(world, player);
    if !calm {
        // It is no way around the wait.
        leave_body(world, player);
        let later = world.tick + (settings(world).back_after * 60.0) as u32;
        if let Some(mut slot) = world.get_mut::<Player>(player) {
            slot.back_at = if back_at > 0 { back_at } else { later };
        }
    }
}
