//! What bots do together. First they spread over the wells. Then squads meet at a building of their own and go for one of
//! the enemy's from there, while one squad stays with what the side has. The last blow is for a side that is strong.
//! Most follow their overseer most of the time, and a few go their own way.

use crate::{people, team};
use das_combat::Side;
use das_entity::{Entity, World};
use das_math::{DVec3, Random};
use das_place::Spot;
use lowlight_shared::{
    BROOD, Building, Match, Player, Sent, WARDENS, Well, enemy,
    failure::{self, Power},
    kinds,
};
use std::collections::BTreeMap;

use crate::bots::Bot;

/// How many go together.
const SQUAD: usize = 3;
/// Ticks after which a squad thinks again, and for how many of them it gathers first.
const PLAN: u32 = 60 * 50;
const GATHERS: u32 = 60 * 14;
/// Seconds in which nobody attacks unless they meet.
pub const QUIET: u32 = 150;
/// With this many wells, and more than the enemy, a side goes for the last blow.
const STRONG: usize = 4;
/// Minutes before which nobody does so, and after which any lead is enough.
const EARLY: u32 = 8;
const LATE: u32 = 11;
/// One in so many goes its own way.
const LONERS: f32 = 0.2;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Task {
    pub to: DVec3,
    pub why: &'static str,
}

/// Whether a side has what it takes to go for the enemy's core or heart.
pub fn is_strong(world: &World, side: u32) -> bool {
    let wells = |side| team(world, side).map_or(0, |(_, team)| team.wells as usize);
    let (own, theirs) = (wells(side), wells(enemy(side)));
    let after =
        |minutes: u32| world.view::<&Match>().any(|(_, game)| world.tick > game.since + minutes * 3600);
    own > theirs && (own >= STRONG && after(EARLY) || after(LATE))
        || world.view::<&Match>().any(|(_, game)| world.tick > game.wears_from)
}

/// Whether the sides are still building up, and nobody looks for a fight.
pub fn is_quiet(world: &World) -> bool {
    world.view::<&Match>().any(|(_, game)| world.tick < game.since + QUIET * 60)
}

/// How likely this one is to do what it is told, from 0.6 to 0.95. The same for as long as it is here.
fn obeys(who: Entity) -> f32 {
    Random::for_each_of(71, 0, who.to_bits()).between(0.6, 0.95)
}

fn is_loner(who: Entity) -> bool {
    Random::for_each_of(72, 0, who.to_bits()).chance(LONERS)
}

struct Known {
    kind: u32,
    side: u32,
    at: DVec3,
}

/// What each bot has to do now. Whoever is not in it goes its own way.
pub fn tasks(world: &World) -> BTreeMap<Entity, Task> {
    let since = world.view::<&Match>().next().map_or(0, |(_, game)| game.since);
    let buildings: Vec<Known> = world
        .view::<(&Building, &Spot, &Side)>()
        .filter(|(_, (building, ..))| building.kind != kinds::POWER && building.done > 0.0)
        .map(|(_, (building, spot, side))| Known { kind: building.kind, side: side.number, at: spot.at })
        .collect();
    let mut wells: Vec<DVec3> = world.view::<(&Well, &Spot)>().map(|(_, (_, spot))| spot.at).collect();
    wells.retain(|well| !buildings.iter().any(|building| building.at.distance(*well) < 1.0));
    let mut tasks = BTreeMap::new();
    for side in [WARDENS, BROOD] {
        let all = world.view::<(&Bot, &Player, &Side)>().filter(|(_, (_, _, of))| of.number == side);
        let mut all: Vec<Entity> = all.map(|(who, _)| who).collect();
        all.sort();
        let called =
            team(world, side).filter(|(_, team)| team.calls_until > world.tick).map(|(_, team)| team);
        let age = world.tick.saturating_sub(since);
        let plan = age / PLAN;
        let (loners, squads): (Vec<Entity>, Vec<Entity>) = all.into_iter().partition(|who| is_loner(*who));
        let mut give = |who: Entity, own: Option<Task>| {
            // An overseer sent this one, or calls everyone. Each decides once for each call.
            let sent = world.get::<Sent>(who).filter(|sent| sent.until > world.tick);
            let told = sent.map(|sent| (sent.to, sent.until, "goes where the overseer sent it"));
            let told =
                told.or(called.map(|team| (team.rally, team.calls_until, "goes where the overseer calls")));
            let does =
                |until: u32| Random::for_each_of(73, u64::from(until), who.to_bits()).chance(obeys(who));
            let told = told.filter(|(_, until, _)| does(*until)).map(|(to, _, why)| Task { to, why });
            if let Some(task) = told.or(own) {
                tasks.insert(who, task);
            }
        };
        for (number, squad) in squads.chunks(SQUAD).enumerate() {
            let task = task_of(world, side, number, plan, age, &buildings, &wells);
            squad.iter().for_each(|who| give(*who, task));
        }
        for (number, who) in loners.into_iter().enumerate() {
            // They too wait until there is something to look at.
            let first = if age < QUIET * 60 {
                task_of(world, side, number + 1, plan, age, &buildings, &wells)
            } else {
                None
            };
            give(who, first);
        }
    }
    tasks
}

fn task_of(
    world: &World,
    side: u32,
    number: usize,
    plan: u32,
    age: u32,
    buildings: &[Known],
    wells: &[DVec3],
) -> Option<Task> {
    let home = people::home(world, side, None)?;
    let foe_home = people::home(world, enemy(side), None)?;
    let own: Vec<DVec3> = buildings.iter().filter(|of| of.side == side).map(|of| of.at).collect();
    let near_own = |at: DVec3| own.iter().map(|own| own.distance(at)).fold(f64::MAX, f64::min);
    let mut random = Random::for_each_of(
        74 + u64::from(side),
        u64::from(plan) << 8 | number as u64,
        u64::from(age / 1_000_000),
    );
    // Wells that nobody has, those nearer to their own home first. In the beginning each side keeps to its own half.
    let quiet = age < QUIET * 60;
    let game = world.view::<&Match>().next().map(|(_, game)| *game).unwrap_or_default();
    let gone = failure::power(&game, world.tick) == Power::Gone;
    if gone && number == 0 {
        // The first squad of each side fights for the reactor.
        let why = if side == WARDENS { "starts the reactor again" } else { "keeps wardens from the reactor" };
        return Some(Task { to: failure::PANEL, why });
    }
    let more = if quiet { -8.0 } else { 15.0 };
    let mut free: Vec<DVec3> =
        wells.iter().copied().filter(|at| at.distance(home) < at.distance(foe_home) + more).collect();
    free.sort_by(|a, b| a.distance(home).total_cmp(&b.distance(home)));
    let front = || own.iter().copied().min_by(|a, b| a.distance(foe_home).total_cmp(&b.distance(foe_home)));
    if quiet {
        let at = free.get(number % free.len().max(1)).copied().or_else(front)?;
        return Some(Task { to: at, why: "holds the next well while the side builds" });
    }
    // One of three squads stays with what the side has.
    let guards = (number + plan as usize) % 3 == 2;
    // In the dark the brood attacks at once.
    let hunts = gone && side == BROOD;
    if guards {
        let at = if random.chance(0.5) { free.first().copied().or_else(front)? } else { front()? };
        return Some(Task { to: at, why: "holds the front with its squad" });
    }
    let strong = is_strong(world, side);
    let is_home = |kind: u32| matches!(kind, kinds::CORE | kinds::HEART);
    let mut targets: Vec<(f64, DVec3)> = buildings
        .iter()
        .filter(|of| of.side != side && (strong || !is_home(of.kind)))
        // What is near their own is easier to hold. A little chance keeps squads from always choosing alike.
        .map(|of| {
            let worth = if strong && is_home(of.kind) { 35.0 } else { 0.0 };
            (near_own(of.at) - worth + f64::from(random.between(0.0, 25.0)), of.at)
        })
        .collect();
    targets.sort_by(|a, b| a.0.total_cmp(&b.0));
    let target = targets.first().map(|(_, at)| *at)?;
    if age % PLAN < GATHERS && !hunts {
        let meets = own.iter().copied().min_by(|a, b| a.distance(target).total_cmp(&b.distance(target)))?;
        return Some(Task { to: meets, why: "meets its squad before they attack" });
    }
    Some(Task { to: target, why: "attacks with its squad" })
}
