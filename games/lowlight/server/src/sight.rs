//! What a side has not seen never leaves the server.

use das_calls::About;
use das_combat::{Projectile, Side};
use das_entity::{Entity, World};
use das_math::DVec3;
use das_physics::{Collider, layer};
use das_place::Spot;
use das_sight::{Sight, Thing};
use lowlight_shared::mishaps::STEAM;
use lowlight_shared::{
    Building, Match, PHRASES, Player, Team, Weld, Well, enemy, kinds, litter::Danger, map, side_of, sights,
};

das_entity::component! {
    /// Which sides have ever seen this building. Bots plan with it, and players never get it.
    pub struct Noted {
        by: u32 = 0,
    }
}

const SIGHT: Sight =
    Sight { far: 55.0, heard: 5.0, every: 5, kept: 40, beside: 0.9, blocks: layer::SOLID | STEAM };

pub fn may_know(world: &World, player: Entity, thing: Entity) -> bool {
    let mine = side_of(world, player);
    if let Some(team) = world.get::<Team>(thing) {
        return team.side == mine;
    }
    if let Some(well) = world.get::<Well>(thing) {
        // Whoever stands in the room sees it. Everybody else has to be told.
        let told = crate::team(world, mine).is_some_and(|(_, team)| team.told & 1 << well.room != 0);
        return told || room_of(world, player) == well.room;
    }
    let Some(side) = world.get::<Side>(thing) else { return true };
    side.number == mine
        || side.number == 0
        || world.has::<Projectile>(thing)
        || das_sight::knows(world, mine, thing)
}

/// Lets everyone look about.
pub fn look(world: &mut World) {
    let mut things = Vec::new();
    for (who, (spot, side, collider)) in world.view::<(&Spot, &Side, &Collider)>() {
        // What is still being built sees nothing.
        let sees = world.get::<Building>(who).is_none_or(|building| building.done >= 1.0);
        let eye = das_sight::eye_of(spot, collider.size.y * 0.85);
        things.push(Thing { who, side: side.number, eye, wide: collider.size.x / 2.0, sees });
    }
    // A flare sees everything around it.
    for (who, side, spot) in crate::helps::looks(world) {
        things.push(Thing { who, side, eye: spot, wide: 0.1, sees: true });
    }
    das_sight::look(world, &things, &SIGHT);
    // Who fell and comes back is a stranger again.
    let gone = world.view::<&Player>().filter(|(_, player)| player.back_at > 0);
    let gone: Vec<_> = gone.map(|(who, _)| who).collect();
    gone.into_iter().for_each(|who| das_sight::forget(world, who));
}

/// This near to where the other side might have begun, one sees whether it did. In metres.
const LOOKED: f64 = 11.0;

/// Bots call out what they see from this near, in metres.
const CALLS_OUT: f64 = 13.0;

fn room_of(world: &World, who: Entity) -> u32 {
    let at = world.get::<Spot>(who).filter(|_| world.get::<Player>(who).is_some_and(|it| !it.oversees));
    at.map_or(0, |spot| map::room_at(spot.at.x as f32, spot.at.z as f32))
}

/// What of the known buildings stands at a point of the map.
pub fn stands_at(world: &World, player: Entity, at: DVec3) -> Option<Entity> {
    let all = world.view::<(&Building, &Spot)>().filter(|(who, _)| may_know(world, player, *who));
    let all = all.map(|(who, (_, spot))| ((spot.at.x - at.x).hypot(spot.at.z - at.z), who));
    all.filter(|(far, _)| *far < 2.5).min_by(|a, b| a.0.total_cmp(&b.0)).map(|(_, who)| who)
}

/// Ore, a welded door or something dangerous, close to the line that somebody looks along, before a wall `far` away.
pub fn along(world: &World, who: Entity, eye: &Spot, far: f32) -> Option<About> {
    let way = eye.turn.forward();
    let off = |at: DVec3| {
        let to = (at - eye.at).narrow();
        let along = to.dot(way);
        let beside = (to - way * along).length();
        (along > 0.0 && along < far + 1.5 && beside < 0.7 + along * 0.06).then_some(beside)
    };
    let mut best: Option<(f32, About)> = None;
    let mut take = |at: DVec3, high: f64, thing: u32| {
        let middle = at + DVec3::new(0.0, high, 0.0);
        if let Some(beside) = off(middle)
            && best.is_none_or(|(old, _)| beside < old)
        {
            best = Some((beside, About { spot: Spot { at: middle, ..*eye }, thing }));
        }
    };
    let room = room_of(world, who);
    for (_, (well, spot)) in world.view::<(&Well, &Spot)>() {
        if well.room == room {
            take(spot.at, 0.4, sights::ORE);
        }
    }
    for (_, (weld, spot)) in world.view::<(&Weld, &Spot)>() {
        if weld.shut {
            take(spot.at, 1.2, sights::WELD);
        }
    }
    for hazard in crate::chance::hazards(world) {
        let thing = if hazard.kind == Danger::Fire { sights::FIRE } else { sights::CABLE };
        take(hazard.at.wide(), 0.5, thing);
    }
    best.map(|(_, about)| about)
}

/// Somebody told their side what they see. From now on everybody knows of it.
pub fn report(world: &mut World, side: u32, thing: u32, at: DVec3) {
    let Some((entity, mut team)) = crate::team(world, side) else { return };
    let was = team;
    let room = map::room_at(at.x as f32, at.z as f32);
    match thing {
        sights::ORE => team.told |= 1 << room,
        kinds::CORE | kinds::HEART if room != team.home => team.found = room,
        _ => {}
    }
    if team != was {
        world.insert(entity, team);
    }
}

/// Bots say what they find, each thing once.
fn call_out(world: &mut World) {
    let bots = world.view::<(&crate::bots::Bot, &Spot, &Side, &das_combat::Health)>();
    let bots: Vec<_> = bots.map(|(who, (_, spot, side, _))| (who, spot.at, side.number)).collect();
    let wells: Vec<_> =
        world.view::<(&Well, &Spot)>().map(|(_, (well, spot))| (well.room, spot.at)).collect();
    let homes = world.view::<(&Building, &Spot, &Side)>();
    let homes = homes.filter(|(_, (it, ..))| matches!(it.kind, kinds::CORE | kinds::HEART));
    let homes: Vec<_> = homes.map(|(who, (it, spot, side))| (who, it.kind, spot.at, side.number)).collect();
    for (bot, at, side) in bots {
        let Some((_, team)) = crate::team(world, side) else { continue };
        let ore = wells
            .iter()
            .find(|(room, well)| team.told & 1 << room == 0 && well.distance(at) < CALLS_OUT)
            .map(|(_, well)| ("ore", sights::ORE, *well));
        let home = homes.iter().find(|(who, _, home, of)| {
            *of != side && team.found == 0 && is_noted(world, side, *who) && home.distance(at) < 45.0
        });
        let home = home.map(|(_, kind, home, _)| ("enemy", *kind, *home));
        for (what, thing, at) in ore.into_iter().chain(home) {
            if let Ok(number) = PHRASES.number(what) {
                crate::orders::tell(world, bot, number, Some(at), thing);
            }
            report(world, side, thing, at);
        }
    }
}

/// What each side has found out about where the other one lives. Whoever sees it has to say so.
pub fn scout(world: &mut World) {
    if !world.tick.is_multiple_of(12) {
        return;
    }
    let buildings: Vec<_> = world.view::<&Building>().map(|(who, _)| who).collect();
    for who in buildings {
        let was = world.get_or_default::<Noted>(who).by;
        let seen = |side: u32| if das_sight::has_seen(world, side, who) { 1 << side } else { 0 };
        let by = was | seen(1) | seen(2);
        if by != was {
            world.insert(who, Noted { by });
        }
    }
    let homes: Vec<(Entity, u32, u32)> = world
        .view::<(&Building, &Side)>()
        .filter(|(_, (it, _))| matches!(it.kind, kinds::CORE | kinds::HEART))
        .map(|(who, (it, side))| (who, side.number, it.room))
        .collect();
    let people = world.view::<(&Player, &Spot, &Side, &das_combat::Health)>();
    let people: Vec<_> = people
        .filter(|(_, (it, ..))| !it.oversees)
        .map(|(_, (_, at, side, _))| (side.number, at.at))
        .collect();
    let teams: Vec<(Entity, Team)> = world.view::<&Team>().map(|(who, team)| (who, *team)).collect();
    for (entity, mut team) in teams {
        let was = team;
        team.seen |= 1 << team.home;
        team.told |= 1 << team.home;
        for (_, at) in people.iter().filter(|(side, _)| *side == team.side) {
            team.seen |= 1 << map::room_at(at.x as f32, at.z as f32);
        }
        if team.found > 0 {
            if team != was {
                world.insert(entity, team);
            }
            continue;
        }
        let places = map::may_be_at(team.side, team.home, is_near(world));
        for home in places
            .iter()
            .filter(|home| !homes.iter().any(|(_, side, room)| *side != team.side && *room == home.room))
        {
            let [x, z] = home.at.map(f64::from);
            if people.iter().any(|(side, at)| *side == team.side && (at.x - x).hypot(at.z - z) < LOOKED) {
                team.empty |= 1 << home.room;
            }
        }
        world.insert(entity, team);
    }
    call_out(world);
}

fn is_near(world: &World) -> bool {
    world.view::<&crate::Match>().any(|(_, game)| game.near == 1)
}

/// Where a side thinks that the other one lives, and whether it is sure.
pub fn foe_home(world: &World, side: u32) -> Option<(DVec3, bool)> {
    let (entity, team) = crate::team(world, side)?;
    if team.found > 0 {
        return crate::people::home(world, enemy(side), None).map(|at| (at, true));
    }
    let mut places = map::may_be_at(side, team.home, is_near(world));
    places.retain(|home| team.empty & 1 << home.room == 0);
    // Which of them they try first is a guess, another one in each match.
    let game = world.view::<&Match>().next().map_or(0, |(_, game)| game.since);
    let first = das_math::Random::for_each_of(82, u64::from(game), entity.to_bits())
        .below(places.len().max(1) as u32);
    let home = places.get(first as usize).or(places.first())?;
    let [x, z] = home.at.map(f64::from);
    Some((DVec3::new(x, 0.0, z), false))
}

/// Whether a side has ever seen this building.
pub fn is_noted(world: &World, side: u32, building: Entity) -> bool {
    world.get::<Noted>(building).is_some_and(|noted| noted.by & 1 << side != 0)
}

/// The wells that somebody of a side has called out.
pub fn wells(world: &World, side: u32) -> Vec<DVec3> {
    let told = crate::team(world, side).map_or(0, |(_, team)| team.told);
    let all = world.view::<(&Well, &Spot)>().filter(|(_, (well, _))| told & 1 << well.room != 0);
    all.map(|(_, (_, spot))| spot.at).collect()
}

/// Where somebody has to go to find out whether there is ore: a point in each room that nobody of a side has been in.
pub fn unseen(world: &World, side: u32) -> Vec<DVec3> {
    let seen = crate::team(world, side).map_or(0, |(_, team)| team.seen);
    let rooms = map::ROOMS.iter().enumerate().filter(|(index, _)| seen & 1 << (index + 1) == 0);
    rooms.map(|(_, room)| DVec3::new(f64::from(room.well[0]), 0.0, f64::from(room.well[1]))).collect()
}
