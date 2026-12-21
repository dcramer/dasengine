//! Buildings, power, light and money.

use crate::studies::sum;
use crate::{settings, station, team};
use das_combat::{Aim, Arms, Health, Side, Trigger, operate};
use das_entity::{Entity, World};
use das_game::{Lamp, Shape};
use das_math::{DVec3, Quat, Vec3, atan2};
use das_movement::Walker;
use das_physics::{Collider, Space, What, form, layer};
use das_place::Spot;
use lowlight_shared::map::Fixture;
use lowlight_shared::{
    BROOD, Building, InRoom, Match, Player, Team, WARDENS, building, enemy, failure, kinds, map, note,
    side_of,
};

/// `Plan::takes` is right for a team of so many.
const USUAL_TEAM: f32 = 8.0;
const SUPPLIES: f64 = 4.5;
const MENDS: f64 = 9.0;
/// Light left in a room without power.
const DARK: f32 = 0.0;
/// The same of lamps that hang on the supply of the ring. Enough to see that there is a room, and no more: power has to make
/// a difference that everybody sees.
const FAINT: f32 = 0.10;
/// Lamps on batteries only show the way.
const BATTERY: f32 = 0.30;
/// Radians a turret turns in a second.
const TURNS: f32 = 4.5;

/// Puts up a building. `done` of 1 is finished.
pub fn place(world: &mut World, kind: u32, side: u32, at: DVec3, turn: f32, done: f32) -> Entity {
    let Some(plan) = kinds::plan(kind) else { return Entity::NONE };
    let form = if side == BROOD { form::CYLINDER } else { form::BOX };
    let middle = Vec3::new(0.0, plan.size.y / 2.0, 0.0);
    let start = done.max(0.05);
    let (level, stands) =
        crate::team(world, side).map_or((1, 1.0), |(_, team)| (team.level(kind) as u16, team.stands(kind)));
    let most = plan.health * stands;
    let health = Health { now: most * start, most, armour: plan.armour * done, most_armour: plan.armour };
    let room = map::room_at(at.x as f32, at.z as f32);
    let works = done >= 1.0 && !plan.needs_power;
    let entity = world.spawn((
        Spot { at, turn: Quat::around(Vec3::Y, turn), place: station(world) },
        Collider { size: plan.size, middle, form, layers: layer::SOLID },
        Building { kind, done, room, works, level, ..Building::default() },
        health,
        Side { number: side },
    ));
    if plan.weapon > 0 {
        world.insert(entity, Arms { weapon_0: plan.weapon, ..Arms::default() });
        world.insert(entity, Aim { at: Vec3::new(0.0, plan.size.y - 0.2, 0.0), ..Aim::default() });
    }
    entity
}

/// Checks the wish of an overseer, and pays. Says how it went.
pub fn order(world: &mut World, kind: u32, side: u32, point: DVec3) -> u32 {
    let Some(plan) = kinds::plan(kind).filter(|plan| plan.side == side && plan.cost > 0.0) else {
        return note::NOT_HERE;
    };
    if crate::team(world, side).is_none_or(|(_, team)| team.wells < plan.wells) {
        return note::LOCKED;
    }
    let Some(at) = building::stands_at(world, plan, point) else { return note::NOT_HERE };
    if !can_place(world, plan, side, at) {
        return note::NOT_HERE;
    }
    if !crate::pay(world, side, plan.cost) {
        return note::TOO_POOR;
    }
    let space = world.derived::<Space>();
    for (who, to) in building::steps_aside(world, &space, plan, at, station(world)) {
        if let Some(mut spot) = world.get_mut::<Spot>(who) {
            spot.at = to;
        }
    }
    place(world, kind, side, at, 0.0, 0.01);
    note::DONE
}

pub fn can_place(world: &mut World, plan: &kinds::Plan, side: u32, at: DVec3) -> bool {
    let space = world.derived::<Space>();
    building::can_stand(world, &space, plan, side, at, station(world))
}

/// Someone works on a building that is not done.
pub fn help(world: &mut World, entity: Entity, amount: f32) {
    // A torch mends 60 a second, and that is one builder.
    grow(world, entity, amount / 60.0 * haste(world, side_of(world, entity)));
}

/// How much faster than usual one builder is. The brood's buildings grow alone, but one builder is a quarter of a team of
/// four and hardly missed in one of thirty. Without this a small team of wardens nearly always loses.
fn haste(world: &World, side: u32) -> f32 {
    let team = world.view::<(&Player, &Side)>().filter(|(_, (_, s))| s.number == side).count();
    das_math::powf(USUAL_TEAM / team.max(1) as f32, 1.5).clamp(0.5, 4.0)
}

/// Brings a building closer to done, by one builder's seconds.
fn grow(world: &mut World, entity: Entity, seconds: f32) {
    let Some(building) = world.get::<Building>(entity).copied() else { return };
    let Some(plan) = kinds::plan(building.kind) else { return };
    let faster = team(world, side_of(world, entity)).map_or(0.0, |(_, team)| sum!(team, Builds));
    let more = (seconds * (1.0 + faster) / plan.takes).min(1.0 - building.done);
    if more <= 0.0 {
        return;
    }
    if let Some(mut building) = world.get_mut::<Building>(entity) {
        building.done = if building.done + more > 0.999 { 1.0 } else { building.done + more };
    }
    if let Some(mut health) = world.get_mut::<Health>(entity) {
        health.now = (health.now + health.most * more).min(health.most);
        health.armour = (health.armour + plan.armour * more).min(plan.armour);
    }
    if building.done + more > 0.999 && building.kind == kinds::POWER {
        light_up(world);
    }
}

/// A building has no health left. A power box stays as a wreck that can be mended.
pub fn ruin(world: &mut World, entity: Entity) {
    let kind = world.get_or_default::<Building>(entity).kind;
    if kind != kinds::POWER {
        world.despawn(entity);
        return;
    }
    if let Some(mut building) = world.get_mut::<Building>(entity) {
        (building.done, building.works) = (0.0, false);
    }
    if let Some(mut health) = world.get_mut::<Health>(entity) {
        (health.now, health.armour) = (health.most * 0.05, 0.0);
    }
    light_up(world);
}

/// Which rooms have power, by number.
pub fn powered(world: &World) -> [bool; map::NUMBERS] {
    let mut rooms = [false; map::NUMBERS];
    let game = world.view::<&Match>().next().map(|(_, game)| *game).unwrap_or_default();
    let fails = |room: u32| failure::is_dark(&game, world.tick, room);
    rooms[map::RING as usize] = !fails(map::RING);
    for (_, building) in world.view::<&Building>() {
        if building.kind == kinds::POWER && building.done >= 1.0 {
            let dark = crate::helps::is_dark(world, building.room)
                || crate::mishaps::is_shorted(world, building.room);
            rooms[building.room as usize] = !dark && !fails(building.room);
        }
    }
    rooms
}

/// Puts up a lamp of the station.
pub fn hang_up(world: &mut World, place: Entity, light: &map::Light) {
    let map::Light { color, bright, reach, cone, flicker, swing, works, own, backup, .. } = *light;
    let up = if light.way.y.abs() > 0.99 { Vec3::X } else { Vec3::Y };
    let spot = Spot { at: light.at.wide(), turn: Quat::facing(light.way, up), place };
    let black =
        Shape { color: Vec3::new(0.05, 0.05, 0.055), roughness: 0.5, rounding: 0.02, ..Shape::default() };
    let lamp = Lamp { color, strength: bright, reach, cone, flicker, swing, ..Lamp::default() };
    let (glass, lamp) = match light.fixture {
        Fixture::Ceiling => (Shape { size: Vec3::new(1.2, 0.3, 0.08), glow: 24.0, ..Shape::default() }, lamp),
        Fixture::Cable(cable) => {
            let glass =
                Shape { size: Vec3::new(0.5, 0.5, 0.05), rounding: 0.024, glow: 20.0, ..Shape::default() };
            (glass, Lamp { cable, ..lamp })
        }
        Fixture::Flood => {
            let behind = Spot { at: spot.at - (light.way * 0.13).wide(), ..spot };
            world.spawn((
                behind,
                Shape { size: Vec3::new(0.46, 0.36, 0.16), ..black },
                crate::chance::ThisMatch::default(),
            ));
            (Shape { size: Vec3::new(0.36, 0.26, 0.06), glow: 16.0, ..Shape::default() }, lamp)
        }
        Fixture::Beacon => {
            let below = Spot { at: spot.at - Vec3::new(0.0, 0.17, 0.0).wide(), turn: Quat::NONE, ..spot };
            world.spawn((
                below,
                Shape { size: Vec3::new(0.24, 0.12, 0.24), ..black },
                crate::chance::ThisMatch::default(),
            ));
            let glass =
                Shape { size: Vec3::new(0.17, 0.24, 0.17), rounding: 0.08, glow: 7.0, ..Shape::default() };
            (glass, Lamp { turns: 210.0, ..lamp })
        }
        Fixture::Crack => (Shape { size: Vec3::new(0.5, 0.18, 0.04), glow: 14.0, ..Shape::default() }, lamp),
    };
    if works {
        let (room, faint) = (light.room, own);
        let of = InRoom { room, bright, glows: glass.glow, backup, faint, ..InRoom::default() };
        world.spawn((spot, lamp, Shape { color, ..glass }, of, crate::chance::ThisMatch::default()));
    } else {
        world.spawn((
            spot,
            Shape { color: color * 0.25, glow: 0.0, ..glass },
            crate::chance::ThisMatch::default(),
        ));
    }
}

/// Turns every lamp on or off, as its room has power.
pub fn light_up(world: &mut World) {
    let powered = powered(world);
    let game = world.view::<&Match>().next().map(|(_, game)| *game).unwrap_or_default();
    let sags = failure::strength(&game, world.tick);
    let ring = powered[map::RING as usize];
    let part = |of: &InRoom| match (powered[of.room as usize], of.backup) {
        (false, false) if of.faint && ring => FAINT * sags,
        (true, false) => sags,
        (false, true) => BATTERY,
        (true, true) => 0.0,
        (false, false) => DARK,
    };
    world.each::<(&mut Lamp, &InRoom)>(|_, (mut lamp, of)| {
        let bright = of.bright * part(of);
        if lamp.strength != bright {
            lamp.strength = bright;
        }
    });
    world.each::<(&mut Shape, &InRoom)>(|_, (mut glass, of)| {
        let glow = of.glows * part(of);
        if glass.glow != glow {
            glass.glow = glow;
        }
    });
}

/// Seconds between two magazines from a supply or a core.
const HANDS_OUT: u32 = 3;

/// Everything that buildings do.
pub fn work(world: &mut World, seconds: f32) {
    let powered = powered(world);
    let all: Vec<_> =
        world.view::<(&Building, &Side)>().map(|(e, (building, side))| (e, *building, side.number)).collect();
    for (entity, building, side) in all {
        let Some(plan) = kinds::plan(building.kind) else { continue };
        if side == BROOD && building.done < 1.0 {
            grow(world, entity, seconds);
        }
        let works = building.done >= 1.0 && (!plan.needs_power || powered[building.room as usize]);
        if works != building.works
            && let Some(mut building) = world.get_mut::<Building>(entity)
        {
            building.works = works;
        }
        world.note(entity, "works", || {
            let why = match (building.done >= 1.0, works) {
                (false, _) => "does nothing: it is not finished",
                (_, true) => "works",
                (_, false) => "does nothing: its room has no power",
            };
            why.to_owned()
        });
        if !works {
            continue;
        }
        if plan.weapon > 0 {
            guard(world, entity, side, seconds);
        }
        // Once a second, each at another moment.
        let moment = world.tick + entity.to_bits() as u32;
        if moment.is_multiple_of(60) {
            let rounds = moment.is_multiple_of(60 * HANDS_OUT);
            match building.kind {
                kinds::SUPPLY => serve(world, entity, side, SUPPLIES, 6.0, rounds),
                kinds::CORE => serve(world, entity, side, SUPPLIES + 1.5, 6.0, rounds),
                kinds::WOMB => serve(world, entity, side, MENDS, 7.0, false),
                kinds::HEART => serve(world, entity, side, MENDS, 12.0, false),
                _ => {}
            }
        }
    }
}

/// Mends every friend near a building, and fills their magazines.
pub fn serve(world: &mut World, from: Entity, side: u32, reach: f64, mends: f32, rounds: bool) {
    let at = world.get_or_default::<Spot>(from).at;
    let near: Vec<_> = world
        .view::<(&Spot, &Health, &Player)>()
        .filter(|(who, (spot, ..))| spot.at.distance(at) < reach && side_of(world, *who) == side)
        .map(|(who, _)| who)
        .collect();
    let packs = team(world, side).map_or(0.0, |(_, team)| sum!(team, Rounds)) as u16;
    for who in near {
        if let Some(mut health) = world.get_mut::<Health>(who)
            && (health.now < health.most || health.armour < health.most_armour)
        {
            health.now = (health.now + mends).min(health.most);
            health.armour = (health.armour + mends * 0.5).min(health.most_armour);
        }
        let Some(arms) = world.get::<Arms>(who).copied().filter(|_| rounds) else { continue };
        let clip = arms
            .weapons()
            .map(|number| das_combat::weapon(world, number).map_or(0, |weapon| weapon.rounds as u16));
        let mut more = arms;
        // One magazine at a time, so that whoever fills up is off the front for a while.
        let [most, grenades] = [kinds::MAGAZINES[1] + packs, kinds::GRENADES[1] + packs];
        more.spare_0 = (more.spare_0 + clip[0]).min(clip[0] * most).max(arms.spare_0);
        more.spare_1 = (more.spare_1 + clip[1]).min(clip[1] * most).max(arms.spare_1);
        more.spare_3 = (more.spare_3 + clip[3]).min(clip[3] * grenades).max(arms.spare_3);
        if more != arms {
            world.insert(who, more);
        }
    }
}

/// A turret turns to the nearest enemy it sees, and fires.
fn guard(world: &mut World, entity: Entity, side: u32, seconds: f32) {
    let (Some(spot), Some(aim), Some(arms)) = (
        world.get::<Spot>(entity).copied(),
        world.get::<Aim>(entity).copied(),
        world.get::<Arms>(entity).copied(),
    ) else {
        return;
    };
    let range = das_combat::weapon(world, arms.in_hand()).map_or(0.0, |weapon| weapon.range);
    let eye = spot.at + aim.at.wide();
    let space = world.derived::<Space>();
    let solid = What::layers(layer::SOLID);
    let mut best: Option<(f64, DVec3, Vec3)> = None;
    for (who, (other, body, health, walker)) in world.view::<(&Spot, &Collider, &Health, &Walker)>() {
        let middle = other.at + other.turn.turn(body.middle).wide();
        let far = middle.distance(eye);
        let is_target = side_of(world, who) == enemy(side) && health.now > 0.0;
        if is_target
            && far < f64::from(range) * 0.95
            && best.is_none_or(|(least, ..)| far < least)
            && space.is_clear(world, &Spot { at: eye, ..spot }, (middle - eye).narrow(), solid, &[entity])
        {
            best = Some((far, middle, walker.velocity));
        }
    }
    let mut trigger = Trigger::default();
    if let Some((far, at, velocity)) = best {
        // Aims where they will be when a slow shot arrives.
        let speed = das_combat::weapon(world, arms.in_hand()).map_or(0.0, |weapon| weapon.speed);
        let ahead = if speed > 0.0 { velocity * (far as f32 / speed) } else { Vec3::ZERO };
        let way = (at - eye).narrow() + ahead;
        let wanted = Quat::around(Vec3::Y, atan2(-way.x, -way.z))
            * Quat::around(Vec3::X, atan2(way.y, Vec3::new(way.x, 0.0, way.z).length()));
        let wanted = spot.turn.inverse() * wanted;
        let off = wanted.forward().dot(aim.turn.forward()).clamp(-1.0, 1.0);
        let angle = das_math::acos(off);
        let part = (TURNS * seconds / angle.max(1e-4)).min(1.0);
        let turn = aim.turn.blend(wanted, part);
        if let Some(mut aim) = world.get_mut::<Aim>(entity)
            && aim.turn != turn
        {
            aim.turn = turn;
        }
        trigger.fire = angle < 0.12;
    }
    if trigger.fire || arms.wait > 0.0 || arms.held {
        operate(world, entity, &trigger, seconds);
    }
}

/// Ore comes up, and everyone gets their part.
pub fn earn(world: &mut World, seconds: f32) {
    let (mut wells, mut holds) = ([0, 0], [0, 0]);
    for (_, (building, side)) in world.view::<(&Building, &Side)>() {
        if building.works && matches!(building.kind, kinds::PUMP | kinds::ROOT) {
            let side = (side.number as usize - 1).min(1);
            wells[side] += 1;
            if !crate::mishaps::is_broken(world, building.room) {
                holds[side] |= 1 << building.room;
            }
        }
    }
    let pace = settings(world).pace;
    let mine = |side: u32| wells[(side as usize - 1).min(1)];
    // Every second is often enough, and keeps the network quiet.
    if !world.tick.is_multiple_of(60) {
        return;
    }
    let second = seconds * 60.0 * pace;
    for side in [WARDENS, BROOD] {
        let Some((entity, _)) = team(world, side) else { continue };
        if let Some(mut team) = world.get_mut::<Team>(entity) {
            (team.wells, team.holds) = (mine(side), holds[(side as usize - 1).min(1)]);
            let more = 1.0 + sum!(team, Ore);
            // A little even without any, so that nobody is stuck.
            team.ore = (team.ore + second * (0.08 + 0.14 * mine(side) as f32 * more)).min(200.0);
        }
    }
    let players: Vec<_> =
        world.view::<(&Player, &Side)>().map(|(who, (_, side))| (who, side.number)).collect();
    let more =
        [WARDENS, BROOD].map(|side| 1.0 + team(world, side).map_or(0.0, |(_, team)| sum!(team, Points)));
    for (who, side) in players {
        let more = more[(side as usize - 1).min(1)];
        if let Some(mut player) = world.get_mut::<Player>(who) {
            player.points = (player.points + second * 0.035 * (1 + mine(side)) as f32 * more).min(100.0);
        }
    }
}
