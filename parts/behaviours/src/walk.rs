//! From what it wants to where it steps.

use crate::Busy;
use crate::think::Suits;
use das_entity::{Entity, World};
use das_math::{DVec3, Quat, Random, Vec3, atan2, cos, sin};
use das_movement::{Legs, Wish};
use das_paths::{Walkable, go, stop};
use das_place::{Spot, up_at};
use std::f32::consts::{PI, TAU};

/// What a row does with its body, with its numbers filled in.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Goes {
    Rest,
    Look,
    Wander { far: f32, fast: f32 },
    Home { fast: f32 },
    To { near: f32, fast: f32 },
    Circle { far: f32, fast: f32 },
    Flee { fast: f32 },
}

/// Works out the way for the next few ticks. `kin` are those of its kind nearby, whom it does not walk into.
pub(crate) fn choose(
    world: &mut World,
    who: Entity,
    mind: &mut Busy,
    goes: Goes,
    kin: &[DVec3],
    suits: Suits,
    seconds: f32,
) {
    let Some(spot) = world.get::<Spot>(who).copied() else { return };
    let up = up_at(world, spot.place, spot.at).unwrap_or(Vec3::Y);
    let level = |to: DVec3| (to - spot.at).narrow().along_plane(up);
    let mapped = world.has::<Walkable>(spot.place);
    let tick = world.tick;
    let mut random = Random::for_each_of(91, u64::from(tick), who.to_bits());
    // Where it can go by a way that somebody finds, and how near is near enough.
    let mut to = None;
    (mind.way, mind.fast) = (Vec3::ZERO, 0.0);
    match goes {
        Goes::Rest => {}
        Goes::Look => mind.way = level(mind.at),
        Goes::Flee { fast } => {
            (mind.way, mind.fast) = (level(mind.at).direction_or(spot.turn.forward()) * -1.0, fast);
        }
        Goes::To { near, fast } => {
            // Stops where it is near enough, and starts again a little further away.
            let moves =
                world.get::<das_movement::Walker>(who).is_some_and(|walker| walker.velocity.length() > 0.3);
            let far = level(mind.at).length();
            mind.way = level(mind.at);
            if far > near * if moves { 1.0 } else { 1.25 } {
                (mind.fast, to) = (fast, Some((mind.at, near)));
            }
        }
        Goes::Home { fast } => {
            if level(mind.home).length() > 1.0 {
                (mind.way, mind.fast, to) = (level(mind.home), fast, Some((mind.home, 0.8)));
            }
        }
        Goes::Circle { far, fast } => {
            let away = level(mind.at) * -1.0;
            let out = away.direction_or(spot.turn.forward());
            // Everybody has a side of their own.
            let side = if who.slot().is_multiple_of(2) { 1.0 } else { -1.0 };
            mind.way =
                up.cross(out) * side + out * ((far - away.length()) / far.max(1.0) * 2.0).clamp(-1.0, 1.0);
            mind.fast = fast;
        }
        Goes::Wander { far, fast } => {
            let there = level(mind.to).length() < 1.0;
            if tick >= mind.goes || mind.goes == 0 || (there && mind.to != DVec3::ZERO) {
                // Stands for a while in between.
                let stands = mind.to == DVec3::ZERO;
                let ticks = |seconds_: f32| (seconds_ / seconds) as u32;
                if stands {
                    let around = random.between(0.0, TAU);
                    let turn = Quat::between(Vec3::Y, up);
                    let reach = far * random.unit().sqrt();
                    let at = mind.home
                        + turn.turn(Vec3::new(sin(around) * reach, 0.0, cos(around) * reach)).wide();
                    if let Some(at) = suits(world, spot.place, at) {
                        mind.to = at;
                    }
                    mind.goes = tick + ticks(2.0 + far * 2.0 / fast.max(0.2));
                } else {
                    mind.to = DVec3::ZERO;
                    mind.goes = tick + ticks(random.between(1.0, 6.0));
                }
            }
            if mind.to != DVec3::ZERO {
                (mind.way, mind.fast, to) = (level(mind.to), fast, Some((mind.to, 0.8)));
            }
        }
    }
    if let Some((at, near)) = to.filter(|_| mapped) {
        go(world, who, at, near);
        return;
    }
    stop(world, who);
    if mind.fast <= 0.0 {
        return;
    }
    let apart = world.get::<Legs>(who).map_or(1.0, |legs| legs.radius * 3.0 + 0.3);
    let mut way = mind.way.direction_or(Vec3::ZERO);
    for other in kin {
        let away = level(*other) * -1.0;
        let far = away.length();
        if far < apart && far > 0.0 {
            way += away * ((1.0 - far / apart) * 0.9 / far);
        }
    }
    mind.way = around(world, spot.place, spot.at, up, way, mind.fast.clamp(1.5, 7.0), suits);
}

/// The way that is meant, or the one nearest to it that leads to where it can live.
fn around(world: &World, place: Entity, at: DVec3, up: Vec3, way: Vec3, far: f32, suits: Suits) -> Vec3 {
    let Some(ahead) = way.direction() else { return way };
    if cfg!(fault = "it_walks_where_it_cannot_live") {
        return ahead;
    }
    for turn in [0.0_f32, 0.6, -0.6, 1.2, -1.2, 2.0, -2.0, PI] {
        let ahead = Quat::around(up, turn).turn(ahead);
        if suits(world, place, at + (ahead * far).wide()).is_some() {
            return ahead;
        }
    }
    ahead
}

/// How far its legs should go for a speed: the part of a walk or a run.
fn pace(legs: &Legs, fast: f32) -> (f32, bool) {
    let run = fast > legs.walk;
    let most = if run { legs.run } else { legs.walk };
    ((fast / most.max(0.1)).min(1.0), run)
}

/// For one tick: turns towards where it wants to go, and goes when it faces there.
pub(crate) fn wish(world: &mut World, who: Entity, mind: &Busy, seconds: f32) -> Option<Wish> {
    let (spot, legs) = (*world.get::<Spot>(who)?, *world.get::<Legs>(who)?);
    let (part, run) = pace(&legs, mind.fast);
    if world.has::<das_paths::Goal>(who) {
        let mut wish = das_paths::follow(world, who, seconds).unwrap_or_default();
        (wish.ahead, wish.right, wish.run) = (wish.ahead * part, wish.right * part, run);
        return Some(wish);
    }
    let way = spot.turn.inverse().turn(mind.way);
    if way.x * way.x + way.z * way.z < 1e-4 {
        return Some(Wish::default());
    }
    let left = atan2(-way.x, -way.z);
    let quick = if run { 6.0 } else { 2.5 };
    let ahead = if mind.fast > 0.0 { cos(left).max(0.0) * part } else { 0.0 };
    Some(Wish { look_left: left.clamp(-quick * seconds, quick * seconds), ahead, run, ..Wish::default() })
}
