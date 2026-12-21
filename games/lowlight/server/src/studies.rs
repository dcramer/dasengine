//! Learning: a side pays with ore, waits, and is stronger from then on.

use crate::{pay, settings, side_of, team};
use das_combat::{Health, Side};
use das_entity::{Entity, World};
use das_net::announce_to;
use das_place::Spot;
use lowlight_shared::{
    BROOD, Building, Match, Note, Player, Team, WARDENS, kinds, map, note,
    order::STUDY,
    stage,
    studies::{self, Gives},
};

/// An overseer wants to begin. Says how that went, as a [`note`].
pub fn begin(world: &mut World, side: u32, number: u32) -> u32 {
    let Some((entity, team)) = team(world, side) else { return note::NOT_HERE };
    let Some(study) = studies::study(number) else { return note::NOT_HERE };
    if team.study != 0 || team.knows(number) {
        return note::TAKEN;
    }
    if !team.may_study().any(|open| open == number) || !can_study(world, side) {
        return note::NOT_HERE;
    }
    if !pay(world, side, study.cost) {
        return note::TOO_POOR;
    }
    if let Some(mut team) = world.get_mut::<Team>(entity) {
        (team.study, team.studied) = (number, 0.0);
    }
    note::DONE
}

/// It needs one place that works.
fn can_study(world: &World, side: u32) -> bool {
    let place = studies::place_of(side);
    world.view::<(&Building, &Side)>().any(|(_, (building, of))| {
        of.number == side && building.kind == place && building.works && building.done >= 1.0
    })
}

/// The sum of what a side has of one sort.
macro_rules! sum {
    ($team:expr, $sort:ident) => {
        $team.sum(
            |gives| if let lowlight_shared::studies::Gives::$sort(more) = gives { Some(more) } else { None },
        )
    };
}
pub(crate) use sum;

/// The part of the damage that somebody does. After the last blow nobody does any: everybody reads how it went.
pub fn harm(world: &World, by: Entity, to: Entity) -> f32 {
    if world.view::<&Match>().any(|(_, game)| game.stage == stage::OVER) {
        return 0.0;
    }
    let theirs = team(world, side_of(world, to)).map(|(_, team)| team);
    let Some((_, team)) = team(world, side_of(world, by)) else { return 1.0 };
    let mut part = 1.0 + sum!(team, Damage);
    if world.has::<Building>(by) {
        part += sum!(team, Guards);
    }
    let (lit, dark) = (sum!(team, Lit), sum!(team, Dark));
    if (lit > 0.0 || dark > 0.0)
        && let Some(spot) = world.get::<Spot>(to)
    {
        let room = map::room_at(spot.at.x as f32, spot.at.z as f32) as usize;
        part += if crate::builds::powered(world)[room] { lit } else { dark };
    }
    if world.has::<Building>(to) {
        part += sum!(team, Siege);
        part *= 1.0 - theirs.map_or(0.0, |team| sum!(team, Tough)).min(0.5);
    }
    part
}

/// Whoever drinks gets back a part of the harm that it does to a body.
pub fn drink(world: &mut World, by: Entity, to: Entity, amount: f32) {
    if world.has::<Building>(to) || world.has::<Building>(by) || side_of(world, by) == side_of(world, to) {
        return;
    }
    let part = team(world, side_of(world, by)).map_or(0.0, |(_, team)| sum!(team, Drinks));
    if part > 0.0
        && let Some(mut health) = world.get_mut::<Health>(by)
        && health.now > 0.0
    {
        health.now = (health.now + amount * part).min(health.most);
    }
}

/// More health and more armour for a new body of this side.
pub fn more(world: &World, side: u32) -> [f32; 2] {
    let Some((_, team)) = team(world, side) else { return [0.0; 2] };
    [sum!(team, Health), sum!(team, Armour)]
}

pub fn advance(world: &mut World) {
    // Every second is often enough, and keeps the network quiet.
    if !world.tick.is_multiple_of(60) {
        return;
    }
    let pace = settings(world).pace;
    let wears = world.view::<&Match>().any(|(_, game)| world.tick > game.wears_from);
    for side in [WARDENS, BROOD] {
        let Some((entity, now)) = team(world, side) else { continue };
        if let Some(study) = studies::study(now.study)
            && can_study(world, side)
        {
            let studied = now.studied + pace * (1.0 + sum!(now, Learns));
            let done = studied >= study.seconds;
            if let Some(mut team) = world.get_mut::<Team>(entity) {
                team.studied = studied;
                if done {
                    team.knows |= 1 << now.study;
                    (team.study, team.studied) = (0, 0.0);
                }
            }
            if done {
                learned(world, side, now.study, study.gives);
            }
        }
        let heals = sum!(now, Heals);
        // Once everything wears down, nothing mends itself any more, or a match would never end.
        let mends = sum!(now, Mends);
        let mends = if wears { 0.0 } else { mends };
        if heals > 0.0 || mends > 0.0 {
            world.each::<(&mut Health, &Side, Option<&Building>)>(|_, (mut health, of, building)| {
                let more = match building {
                    Some(building) if building.done >= 1.0 => mends,
                    Some(_) => 0.0,
                    None => heals,
                };
                if of.number == side && more > 0.0 && health.now > 0.0 && health.now < health.most {
                    health.now = (health.now + more).min(health.most);
                }
            });
        }
    }
}

/// Everyone alive has it at once, and hears of it.
fn learned(world: &mut World, side: u32, number: u32, gives: Gives) {
    let all = world.view::<(&Player, &Side)>().filter(|(_, (_, of))| of.number == side);
    let all: Vec<Entity> = all.map(|(who, _)| who).collect();
    for who in all {
        if let Some(mut health) = world.get_mut::<Health>(who) {
            match gives {
                Gives::Armour(more) => {
                    health.most_armour += more;
                    health.armour += more;
                }
                Gives::Health(more) => {
                    health.most += more;
                    health.now += more;
                }
                _ => {}
            }
        }
        announce_to(world, who, Note { what: note::LEARNED, about: STUDY + number });
    }
    if let Gives::Grows(kind) = gives {
        let first = kinds::plan(kind).map_or(0.0, |plan| plan.health);
        world.each::<(&mut Health, &Side, &mut Building)>(|_, (mut health, of, mut building)| {
            if of.number == side && building.kind == kind && health.now > 0.0 {
                health.most += first * studies::STURDIER;
                health.now += first * studies::STURDIER;
                building.level += 1;
            }
        });
    }
}
