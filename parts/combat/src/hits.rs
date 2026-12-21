use crate::{Died, Fired, Health, Hurt, Impact, Past, Pounces, Projectile, Side, Weapon, weapon};
use das_entity::{Entity, World};
use das_math::{DVec3, Quat, Random, Vec3, cos, sin};
use das_movement::Walker;
use das_net::announce;
use das_physics::{Collider, Form, Placed, Space, What, layer, sweep};
use das_place::{Spot, gravity_at, seen_from};

/// Ticks of the past that are kept.
const KEPT: usize = 32;
/// Nobody may shoot at a past further back than this many ticks: a quarter of a second at 60.
const MOST_BACK: f64 = 15.0;
/// Ticks after a leap in which it still hurts whoever is in its way.
const POUNCES: u32 = 40;
/// How far an impact can be noticed, in metres.
const NOTICED: f32 = 70.0;

/// Someone fired. Told by [`operate`](crate::operate).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Shot {
    pub who: Entity,
    pub eye: Spot,
    pub weapon: u32,
    pub uses: u32,
    pub seen: f64,
    pub aimed: bool,
}

/// Someone who can be hit, as they are now.
struct Target {
    who: Entity,
    collider: Collider,
    form: Form,
    spot: Spot,
    side: u32,
}

/// Remembers where everyone is. Call at the end of each tick, after everything has moved.
pub fn remember(world: &mut World) {
    let tick = world.tick;
    let bodies = world.view::<(&Health, &Collider, &Spot)>();
    let bodies = bodies.filter(|(_, (_, collider, _))| collider.layers & layer::BODY != 0);
    let now: Vec<(Entity, Past)> = bodies
        .map(|(who, (_, _, spot))| {
            (who, Past { at: spot.at, place: spot.place, turn: spot.turn, tick, spare: 0 })
        })
        .collect();
    for (who, past) in now {
        let index = tick as usize % KEPT;
        while world.list::<Past>(who).len() < KEPT {
            world.list_push(who, past);
        }
        world.list_edit::<Past>(who, index, |slot| *slot = past);
    }
}

/// Where someone was at a tick, which may lie between two. Now, if that is not known.
fn back_then(world: &World, target: &Target, tick: f64) -> Spot {
    let past = world.list::<Past>(target.who);
    let whole = tick.floor();
    let at =
        |tick: f64| past.get(tick.max(0.0) as usize % KEPT).filter(|past| past.tick == tick.max(0.0) as u32);
    let Some(before) = at(whole) else { return target.spot };
    let after = at(whole + 1.0).filter(|after| after.place == before.place).unwrap_or(before);
    let part = tick - whole;
    Spot {
        at: before.at.blend(after.at, part),
        turn: before.turn.blend(after.turn, part as f32),
        place: before.place,
    }
}

fn targets(world: &World) -> Vec<Target> {
    let all = world.view::<(&Health, &Collider, &Spot, Option<&Side>)>();
    all.filter(|(_, (health, collider, ..))| health.now > 0.0 && collider.layers & layer::BODY != 0)
        .map(|(who, (_, collider, spot, side))| Target {
            who,
            collider: *collider,
            form: Form::of(collider),
            spot: *spot,
            side: side.map_or(0, |side| side.number),
        })
        .collect()
}

fn side_of(world: &World, who: Entity) -> u32 {
    world.get::<Side>(who).map_or(0, |side| side.number)
}

/// Whether a weapon does anything to someone. Friends are only mended, others only hurt.
fn concerns(weapon: &Weapon, mine: u32, theirs: u32) -> bool {
    let friends = mine != 0 && mine == theirs;
    if weapon.damage < 0.0 { friends } else { !friends }
}

/// What a straight shot meets first.
struct Strike {
    who: Option<Entity>,
    part: f32,
    normal: Vec3,
}

/// Decides what every shot of this tick hit, and moves projectiles. Only the server does this.
pub fn resolve(world: &mut World, seconds: f32) {
    let shots = world.hear::<Shot>();
    let nobody = world.view::<&Projectile>().next().is_none() && world.view::<&Pounces>().next().is_none();
    let targets = if shots.is_empty() && nobody {
        return;
    } else {
        targets(world)
    };
    let space = world.derived::<Space>();
    for shot in shots {
        let Some(weapon) = weapon(world, shot.weapon) else { continue };
        let side = side_of(world, shot.who);
        // The shooter saw a picture of the past. It is judged by that picture, within limits.
        let now = f64::from(world.tick);
        let seen = if shot.seen > 0.0 { shot.seen.clamp(now - MOST_BACK, now) } else { now };
        #[cfg(fault = "shots_are_judged_now")]
        let seen = now;
        if weapon.damage == 0.0 {
            continue; // Only moves its user.
        }
        if weapon.lunge > 0.0 {
            world.insert(shot.who, Pounces { weapon: shot.weapon, until: world.tick + POUNCES });
            continue;
        }
        for pellet in 0..weapon.pellets.clamp(1, 64) {
            let way = scattered(&shot, &weapon, pellet);
            if weapon.speed > 0.0 {
                launch(world, &shot, &weapon, way);
                continue;
            }
            let whole = way * weapon.range;
            let strike = strike(world, &space, &targets, &shot, &weapon, whole, (side, seen));
            let Some(strike) = strike else { continue };
            let at = shot.eye.at + (whole * strike.part).wide();
            let far = strike.part * weapon.range;
            land(world, &space, &targets, &weapon, (shot.who, side), Spot { at, ..shot.eye }, strike, far);
        }
    }
    fly(world, &space, &targets, seconds);
    pounce(world, &space, &targets, seconds);
}

/// Whoever leaps at somebody hurts them, once, when they get there.
fn pounce(world: &mut World, space: &Space, targets: &[Target], seconds: f32) {
    let all: Vec<_> = world
        .view::<(&Pounces, &Spot, &Walker, &Collider)>()
        .map(|(who, (it, spot, walker, body))| (who, *it, *spot, walker.velocity, *body))
        .collect();
    for (who, it, spot, velocity, body) in all {
        let weapon = weapon(world, it.weapon).filter(|weapon| velocity.length() > weapon.lunge * 0.4);
        let Some(weapon) = weapon.filter(|_| world.tick < it.until) else {
            world.remove::<Pounces>(who);
            continue;
        };
        let middle = Spot { at: spot.at + spot.turn.turn(body.middle).wide(), ..spot };
        let shot = Shot { who, eye: middle, weapon: it.weapon, uses: 0, seen: 0.0, aimed: false };
        let reach = body.size.x.max(body.size.z) * 0.5 + 0.4;
        let way = velocity * seconds + velocity.direction_or(Vec3::Z) * reach;
        let side = side_of(world, who);
        let hit = strike(world, space, targets, &shot, &weapon, way, (side, f64::from(world.tick)));
        let Some(hit) =
            hit.filter(|hit| hit.who.is_some_and(|other| concerns(&weapon, side, side_of(world, other))))
        else {
            continue;
        };
        let at = middle.at + (way * hit.part).wide();
        #[cfg(not(fault = "a_leap_hurts_again_and_again"))]
        world.remove::<Pounces>(who);
        land(world, space, targets, &weapon, (who, side), Spot { at, ..middle }, hit, 0.0);
    }
}

/// The same on server and browser, so the browser shows bullets where they really went.
fn scattered(shot: &Shot, weapon: &Weapon, pellet: u32) -> Vec3 {
    if weapon.spread <= 0.0 {
        return shot.eye.turn.forward();
    }
    let mut random = Random::for_each_of(u64::from(shot.uses), shot.who.to_bits(), u64::from(pellet));
    let (far, around) = (random.unit().sqrt(), random.between(0.0, std::f32::consts::TAU));
    let left = if shot.aimed && !cfg!(fault = "aiming_changes_nothing") { weapon.aimed } else { 1.0 };
    let off = das_math::tan((weapon.spread * left).to_radians()) * far;
    let ahead = Vec3::new(cos(around) * off, sin(around) * off, -1.0);
    shot.eye.turn.turn(ahead).direction_or(-Vec3::Z)
}

fn strike(
    world: &World,
    space: &Space,
    targets: &[Target],
    shot: &Shot,
    weapon: &Weapon,
    way: Vec3,
    (side, seen): (u32, f64),
) -> Option<Strike> {
    let solid = What::layers(layer::SOLID).but(shot.who);
    let wall = space.ray(world, &shot.eye, way, solid);
    let mut best = wall.map(|hit| Strike {
        who: world.has::<Health>(hit.entity).then_some(hit.entity),
        part: hit.part,
        normal: hit.normal,
    });
    let form = if weapon.width > 0.0 { Form::ball(weapon.width) } else { Form::POINT };
    let bullet = Placed { form, at: Vec3::ZERO, turn: Quat::NONE };
    // Even at full speed nobody gets further than this in the time we go back.
    let slack = 12.0 + weapon.width;
    for target in
        targets.iter().filter(|target| target.who != shot.who && concerns(weapon, side, target.side))
    {
        let rough = to_target(world, &shot.eye, &target.spot, &target.collider).0;
        let part = (rough.dot(way) / way.length_squared()).clamp(0.0, 1.0);
        if (rough - way * part).length() > target.form.reach() + slack {
            continue;
        }
        let (at, turn) = to_target(world, &shot.eye, &back_then(world, target, seen), &target.collider);
        let touch = sweep(&bullet, &Placed { form: target.form, at, turn }, way, 0.0);
        if let Some(touch) = touch
            && best.as_ref().is_none_or(|best| touch.part < best.part)
        {
            best = Some(Strike { who: Some(target.who), part: touch.part, normal: touch.normal });
        }
    }
    best
}

/// From a point to the middle of a body, along the axes of the point's place.
fn to_target(world: &World, eye: &Spot, spot: &Spot, collider: &Collider) -> (Vec3, Quat) {
    let middle = Spot { at: spot.at + spot.turn.turn(collider.middle).wide(), ..*spot };
    let (at, turn) = seen_from(world, &middle, eye.place);
    ((at - eye.at).narrow(), turn)
}

/// A shot or a projectile arrives.
#[allow(clippy::too_many_arguments)]
fn land(
    world: &mut World,
    space: &Space,
    targets: &[Target],
    weapon: &Weapon,
    (by, side): (Entity, u32),
    spot: Spot,
    strike: Strike,
    far: f32,
) {
    if weapon.burst > 0.0 {
        // A little away from the surface, or the surface itself would be in the way.
        let spot = Spot { at: spot.at + (strike.normal * 0.05).wide(), ..spot };
        blast(world, space, targets, weapon, (by, side), spot);
        return;
    }
    let past = ((far - weapon.full_until) / (weapon.range - weapon.full_until).max(0.01)).clamp(0.0, 1.0);
    let amount = weapon.damage * (1.0 + (weapon.far_part - 1.0) * past);
    let who = strike.who.filter(|who| concerns(weapon, side, side_of(world, *who)));
    if let Some(who) = who {
        world.tell(Hurt { who, by, weapon: weapon.number, amount });
    }
    let impact = Impact {
        who: who.unwrap_or(Entity::NONE),
        by,
        normal: strike.normal,
        weapon: weapon.number,
        damage: if who.is_some() { amount } else { 0.0 },
        burst: 0.0,
    };
    announce(world, spot, NOTICED, Entity::NONE, impact);
}

/// Hurts everything near a point that nothing solid protects. `weapon` gives the damage and how far it reaches.
pub fn burst(world: &mut World, weapon: &Weapon, by: Entity, spot: Spot) {
    let space = world.derived::<Space>();
    let (targets, side) = (targets(world), side_of(world, by));
    blast(world, &space, &targets, weapon, (by, side), spot);
}

fn blast(
    world: &mut World,
    space: &Space,
    targets: &[Target],
    weapon: &Weapon,
    (by, side): (Entity, u32),
    spot: Spot,
) {
    let reach = weapon.burst.max(0.01);
    let mut hurt = Vec::new();
    let bodies = targets.iter().map(|target| (target.who, target.side));
    let near = space.touching(world, Form::ball(0.01), &spot, reach, What::layers(layer::EVERYTHING));
    let near: Vec<_> = near.into_iter().map(|contact| (contact.entity, contact.gap)).collect();
    let built = near.iter().filter(|(who, _)| {
        world.has::<Health>(*who) && world.get::<Collider>(*who).is_some_and(|c| c.layers & layer::BODY == 0)
    });
    let built: Vec<_> = built.map(|(who, _)| (*who, side_of(world, *who))).collect();
    for (who, their_side) in bodies.chain(built) {
        let Some((_, gap)) = near.iter().find(|(other, _)| *other == who) else { continue };
        if !concerns(weapon, side, their_side) && who != by {
            continue;
        }
        let (Some(at), Some(collider)) = (world.get::<Spot>(who), world.get::<Collider>(who)) else {
            continue;
        };
        let way = to_target(world, &spot, at, collider).0;
        let wall = space.ray(world, &spot, way, What::layers(layer::SOLID).but(who));
        if wall.is_some_and(|wall| wall.part < 0.98) {
            continue;
        }
        let amount = weapon.damage * (1.0 - 0.8 * (gap.max(0.0) / reach).min(1.0));
        hurt.push(Hurt { who, by, weapon: weapon.number, amount });
        // So that the one who fired sees whom it hit, and the one who is hit sees from where.
        let middle = Spot { at: spot.at + way.wide(), ..spot };
        let normal = (-way).direction_or(Vec3::Y);
        let impact = Impact { who, by, normal, weapon: weapon.number, damage: amount, ..Impact::default() };
        announce(world, middle, NOTICED, Entity::NONE, impact);
    }
    hurt.into_iter().for_each(|hurt| world.tell(hurt));
    let impact =
        Impact { by, weapon: weapon.number, damage: weapon.damage, burst: reach, ..Impact::default() };
    announce(world, spot, NOTICED * 2.0, Entity::NONE, impact);
}

fn launch(world: &mut World, shot: &Shot, weapon: &Weapon, way: Vec3) {
    let velocity = way * weapon.speed;
    let projectile = Projectile {
        velocity,
        weapon: weapon.number,
        by: shot.who,
        left: weapon.range / weapon.speed,
        flown: 0.0,
    };
    world.spawn((shot.eye, projectile, Side { number: side_of(world, shot.who) }));
}

fn fly(world: &mut World, space: &Space, targets: &[Target], seconds: f32) {
    let all: Vec<(Entity, Spot, Projectile)> =
        world.view::<(&Spot, &Projectile)>().map(|(e, (spot, p))| (e, *spot, *p)).collect();
    for (entity, mut spot, mut projectile) in all {
        let Some(weapon) = weapon(world, projectile.weapon) else {
            world.despawn(entity);
            continue;
        };
        let side = side_of(world, entity);
        if weapon.falls != 0.0 {
            projectile.velocity += gravity_at(world, spot.place, spot.at) * (weapon.falls * seconds);
        }
        let way = projectile.velocity * seconds;
        let shot =
            Shot { who: projectile.by, eye: spot, weapon: weapon.number, uses: 0, seen: 0.0, aimed: false };
        let hit = strike(world, space, targets, &shot, &weapon, way, (side, f64::from(world.tick)));
        projectile.left -= seconds;
        projectile.flown += way.length();
        let ends = projectile.left <= 0.0;
        let hit = hit.or_else(|| {
            // At the end of its time an explosive goes off where it is.
            (ends && weapon.burst > 0.0).then_some(Strike { who: None, part: 1.0, normal: Vec3::ZERO })
        });
        if let Some(hit) = hit {
            spot.at += (way * hit.part).wide();
            let far = projectile.flown;
            land(world, space, targets, &weapon, (projectile.by, side), spot, hit, far);
            world.despawn(entity);
        } else if ends {
            world.despawn(entity);
        } else {
            spot.at += way.wide();
            if let Some(mut slot) = world.get_mut::<Spot>(entity) {
                *slot = spot;
            }
            if let Some(mut slot) = world.get_mut::<Projectile>(entity) {
                *slot = projectile;
            }
        }
    }
}

/// Takes all the harm of this tick off the health. Tells [`Died`] once for each that has none left.
pub fn apply(world: &mut World) {
    for hurt in world.hear::<Hurt>() {
        let Some(mut health) = world.get_mut::<Health>(hurt.who) else { continue };
        if health.now <= 0.0 || !hurt.amount.is_finite() {
            continue;
        }
        if hurt.amount < 0.0 {
            // Mending: first the armour, then the body.
            let armour = (-hurt.amount).min(health.most_armour - health.armour).max(0.0);
            health.armour += armour;
            health.now = (health.now - hurt.amount - armour).min(health.most.max(health.now));
            continue;
        }
        let soaked = (hurt.amount * 0.6).min(health.armour.max(0.0));
        health.armour -= soaked;
        health.now = (health.now - (hurt.amount - soaked)).max(0.0);
        let left = health.now;
        world.note(hurt.who, "harm", || {
            let Hurt { by, weapon, amount, .. } = hurt;
            format!("lost {:.0} to {by} with weapon {weapon}, and {left:.0} is left", amount - soaked)
        });
        if left <= 0.0 {
            world.tell(Died { who: hurt.who, by: hurt.by, weapon: hurt.weapon });
        }
    }
}

/// Where one pellet of an announced shot went, so that a browser can show it. The same as on the server.
pub fn path_of(weapon: &Weapon, fired: &Fired, pellet: u32) -> Vec3 {
    let eye = Spot { at: DVec3::ZERO, turn: fired.turn, place: Entity::NONE };
    scattered(
        &Shot { who: fired.who, eye, weapon: fired.weapon, uses: fired.uses, seen: 0.0, aimed: fired.aimed },
        weapon,
        pellet,
    )
}
