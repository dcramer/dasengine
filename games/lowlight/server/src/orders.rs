//! What players ask for: bodies, weapons, buildings and the overseer's seat.

use crate::{builds, helps, people, station, studies, team};
use das_calls::About;
use das_combat::{Arms, Health, weapon};
use das_entity::{Entity, World};
use das_math::{DVec3, Vec3};
use das_movement::{Legs, Walker, eyes};
use das_net::announce_to;
use das_physics::{Space, What, layer};
use das_place::Spot;
use lowlight_shared::{
    BROOD, Blast, Building, Cocoon, Note, Order, PHRASES, Player, Sent, Team, enemy, kinds, note, order,
    side_of, sights, studies::Gives,
};

/// How close to a core or a heart its overseer must stand to take the seat.
const SEAT: f32 = 7.0;
/// How close to a supply or a core someone must stand to buy.
const SHOP: f32 = 7.0;
/// Whoever was sent somewhere goes there for so many ticks, or until they are sent somewhere else.
const SENT: u32 = 3600;
/// Ticks after a wound until somebody can change their body.
const CALM: u32 = 240;
/// Ticks in a cocoon.
const GROWING: u32 = 150;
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
    if world.has::<Cocoon>(who) && wanted.order != order::RALLY {
        return None; // It cannot do anything until it is out.
    }
    match wanted.order {
        order::START => {
            crate::start_it(world);
            None
        }
        order::OVERSEE if player.oversees => {
            people::leave_seat(world, who);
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
            let near = world.view::<(&crate::bots::Bot, &Health)>().map(|(bot, _)| bot);
            let first = near.into_iter().find(|bot| side_of(world, *bot) == side);
            if let Some(first) = first {
                crate::squads::answer(world, first);
            }
            Some(note::DONE)
        }
        order::SEND if player.oversees => {
            let theirs = world.has::<Player>(wanted.target) && side_of(world, wanted.target) == side;
            if theirs && wanted.point.is_finite() {
                let until = world.tick + SENT;
                world.insert(wanted.target, Sent { to: wanted.point, until, spare: 0 });
                if world.has::<crate::bots::Bot>(wanted.target) {
                    crate::squads::answer(world, wanted.target);
                }
            }
            None
        }
        order::SWITCH => {
            people::switch(world, who, enemy(side));
            Some(note::DONE)
        }
        order::MUTE => {
            let muted = das_calls::is_muted(world, who, wanted.target);
            das_calls::mute(world, who, wanted.target, !muted);
            None
        }
        order if order > order::HELP => {
            let may = player.oversees && wanted.point.is_finite();
            Some(if may {
                helps::give(world, side, order - order::HELP, wanted.point)
            } else {
                note::NOT_HERE
            })
        }
        order if order > order::STUDY => {
            let may = player.oversees;
            Some(if may { studies::begin(world, side, order - order::STUDY) } else { note::NOT_HERE })
        }
        order if order > order::CALL => say(world, who, &player, order - order::CALL, wanted.point),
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

/// How far away somebody can point at something, in metres.
const POINTS: f32 = 90.0;
/// A call reaches the overseer and this many of the nearest. If hundreds heard each one, nobody could listen.
const HEARERS: usize = 16;

/// Tells a call to those of their side who are near. What it is about is what the server knows them to look at, and an enemy there is called one.
fn say(world: &mut World, who: Entity, player: &Player, mut number: u32, point: DVec3) -> Option<u32> {
    let side = side_of(world, who);
    let about = if player.oversees {
        // They look at the map from above, and what they point at is only a point of the floor.
        world.refresh::<Space>();
        let inside = point.is_finite() && point.x.abs().max(point.z.abs()) <= f64::from(kinds::EDGE);
        let at = DVec3::new(point.x, 0.0, point.z);
        let near = inside.then(|| crate::sight::stands_at(world, who, at)).flatten();
        let thing = near.map_or(0, |near| thing_of(world, near));
        inside.then(|| About { spot: Spot { at, place: station(world), ..Spot::default() }, thing })
    } else {
        let spot = *world.get::<Spot>(who)?;
        let eye = eyes(&spot, world.get::<Walker>(who)?, world.get::<Legs>(who)?);
        let way = eye.turn.forward() * POINTS;
        let what = What::layers(layer::SOLID | layer::BODY).but(who);
        world.refresh::<Space>();
        let hit = world.derived_before::<Space>().and_then(|space| space.ray(world, &eye, way, what));
        if hit.is_some_and(|hit| side_of(world, hit.entity) == enemy(side))
            && PHRASES.number("here") == Ok(number)
        {
            number = PHRASES.number("enemy").ok()?;
        }
        let far = hit.map_or(POINTS, |hit| hit.part * POINTS);
        let thing = hit.map_or(0, |hit| thing_of(world, hit.entity));
        // Ore, seams and dangers are thin, or nothing that a ray meets: whatever is close to where they look.
        let close = if thing == 0 { crate::sight::along(world, who, &eye, far) } else { None };
        close.or_else(|| {
            hit.map(|hit| About { spot: Spot { at: eye.at + (way * hit.part).wide(), ..eye }, thing })
        })
    };
    if let Some(about) = about
        && about.thing == sights::ORE
        && PHRASES.number("here") == Ok(number)
    {
        number = PHRASES.number("ore").ok()?;
    }
    let from = world.get::<Spot>(who)?.at;
    let friends = world.view::<(&Player, &Spot)>().filter(|(other, _)| side_of(world, *other) == side);
    let (above, below): (Vec<_>, Vec<_>) = friends.partition(|(_, (player, _))| player.oversees);
    let mut below: Vec<_> = below.iter().map(|(other, (_, spot))| (spot.at.distance(from), *other)).collect();
    below.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    let near = below.iter().take(HEARERS).map(|(_, other)| *other);
    let friends: Vec<Entity> = above.iter().map(|(other, _)| *other).chain(near).collect();
    let said = das_calls::call(world, &PHRASES, who, number, about, friends, 60.0);
    if let (Ok(()), Some(about)) = (said, about) {
        crate::sight::report(world, side, about.thing, about.spot.at);
    }
    if said.is_ok()
        && !world.has::<crate::bots::Bot>(who)
        && let Some(phrase) = PHRASES.get(number)
    {
        crate::squads::hear(world, who, &phrase.name, about.map(|about| about.spot.at));
    }
    said.is_err().then_some(note::NOT_HERE)
}

/// The number of what players would call it, or 0 for a wall and the like.
fn thing_of(world: &World, what: Entity) -> u32 {
    if let Some(building) = world.get::<Building>(what) {
        building.kind
    } else if let Some(player) = world.get::<Player>(what) {
        sights::BODY + player.kind
    } else if world.has::<Blast>(what) {
        sights::BLAST
    } else {
        0
    }
}

/// A bot says something about a point that it knows of, wherever it looks.
pub fn tell(world: &mut World, who: Entity, number: u32, at: Option<DVec3>, thing: u32) {
    let side = side_of(world, who);
    let friends = world.view::<&Player>().map(|(other, _)| other).filter(|other| {
        // Bots need no telling.
        side_of(world, *other) == side && !world.has::<crate::bots::Bot>(*other)
    });
    let friends: Vec<Entity> = friends.collect();
    let place = station(world);
    let about = at.map(|at| About { spot: Spot { at, place, ..Spot::default() }, thing });
    // Whoever has said too much lately keeps quiet.
    let _ = das_calls::call(world, &PHRASES, who, number, about, friends, 60.0);
}

fn may_have(world: &World, side: u32, gives: Gives) -> bool {
    team(world, side).is_some_and(|(_, team)| team.may_have(gives))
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
    if !may_have(world, side_of(world, who), Gives::Arm(number)) {
        return note::LOCKED;
    }
    if player.points < arm.cost {
        return note::TOO_POOR;
    }
    let rounds = weapon(world, number).map_or(0, |weapon| weapon.rounds as u16);
    // A shotgun takes the rifle's place. A launcher is carried as well.
    if number == kinds::SHOTGUN {
        (arms.weapon_0, arms.rounds_0, arms.spare_0) = (number, rounds, rounds * kinds::MAGAZINES[0]);
    } else {
        (arms.weapon_3, arms.rounds_3, arms.spare_3) = (number, rounds, rounds * kinds::GRENADES[0]);
    }
    world.insert(who, arms);
    if let Some(mut player) = world.get_mut::<Player>(who) {
        player.points -= arm.cost;
    }
    note::DONE
}

/// The nearest point where something of this size fits, a few steps away at most and not behind a wall.
pub fn free_near(world: &mut World, spot: &Spot, size: Vec3) -> Option<DVec3> {
    let eye = Spot { at: spot.at + DVec3::Y * 0.6, ..*spot };
    let steps = (0..=5).flat_map(|ring| (0..if ring == 0 { 1 } else { 10 }).map(move |turn| (ring, turn)));
    for (ring, turn) in steps {
        let around = turn as f32 * std::f32::consts::TAU / 10.0;
        let way = Vec3::new(das_math::sin(around), 0.0, das_math::cos(around)) * (ring as f32 * 0.5);
        let open = ring == 0 || {
            let space = world.derived::<Space>();
            space.ray(world, &eye, way, What::layers(layer::SOLID)).is_none()
        };
        // A little higher, because the floor is not flat everywhere.
        for up in [0.0, 0.12] {
            let at = spot.at + way.wide() + DVec3::Y * up;
            if open && crate::fits(world, at, spot.turn, size) {
                return Some(at);
            }
        }
    }
    None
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
    if !may_have(world, BROOD, Gives::Body(kind)) {
        return note::LOCKED;
    }
    let Some(spot) = world.get::<Spot>(who).copied().filter(|_| world.has::<Health>(who)) else {
        return note::NOT_HERE;
    };
    if player.points < body.cost {
        return note::TOO_POOR;
    }
    // Nobody changes in the middle of a fight.
    if world.get::<people::Fought>(who).is_some_and(|fought| world.tick < fought.tick + CALM) {
        return note::HURT;
    }
    // Only on a floor, and with room for the new body. Its own old body does not count.
    let size = Vec3::new(body.legs.radius * 2.0, body.legs.height, body.legs.radius * 2.0);
    let old = world.remove::<das_physics::Collider>(who);
    world.refresh::<das_physics::Space>();
    let free = free_near(world, &spot, size);
    if let Some(old) = old {
        world.insert(who, old);
    }
    if free.is_none() || world.get_or_default::<Walker>(who).surface.y <= 0.7 {
        return note::NOT_HERE;
    }
    if let Some(mut slot) = world.get_mut::<Player>(who) {
        slot.points -= body.cost;
    }
    if let Some(mut walker) = world.get_mut::<Walker>(who) {
        walker.velocity = Vec3::ZERO;
    }
    let until = world.tick + GROWING;
    world.insert(who, Cocoon { kind, until });
    note::DONE
}
