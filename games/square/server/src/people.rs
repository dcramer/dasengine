//! Those who live here. They stroll from one sight to the next, stand there for a while and look at it.

use crate::{HEAD_START, Town};
use das_entity::{Entity, World};
use das_math::{DVec3, Quat, Random, Vec3, atan2};
use das_movement::{Legs, Walker, Wish, walk_all};
use das_paths::{follow, go, make_way, plan, stop};
use das_place::Spot;
use square_shared::{KINDS, Person};

das_entity::component! {
    /// How many people there are. Try `cargo das edit` while it runs.
    pub struct Crowd {
        people: u32 = 250,
    }

    /// Something to go to and to look at.
    pub struct Sight {
        /// How far from its middle people stand.
        around: f32 = 1.5,
    }

    /// Somebody who strolls about.
    pub struct Stroller {
        sight: Entity = Entity::NONE,
        /// The tick in which they go on.
        until: u32 = 0,
        /// How many sights they have been to.
        seen: u32 = 0,
    }
}

/// Radians a second.
const TURNS: f32 = 3.5;
/// Ticks after which somebody who does not get there goes elsewhere.
const PATIENCE: u32 = 60 * 60;

/// Coats for an evening in autumn: camel, navy, bottle green, wine, cream, grey, rust and charcoal.
const COLORS: [Vec3; 8] = [
    Vec3::new(0.86, 0.60, 0.36),
    Vec3::new(0.13, 0.18, 0.32),
    Vec3::new(0.15, 0.28, 0.20),
    Vec3::new(0.40, 0.09, 0.11),
    Vec3::new(1.00, 0.94, 0.80),
    Vec3::new(0.50, 0.52, 0.55),
    Vec3::new(0.70, 0.30, 0.14),
    Vec3::new(0.15, 0.15, 0.16),
];

pub fn person(world: &mut World, place: Entity, at: DVec3, number: u64) -> Entity {
    let mut random = Random::for_each_of(2, number, 0);
    let legs = Legs { walk: random.between(1.15, 1.75), ..Legs::default() };
    let turn = Quat::around(Vec3::Y, random.between(-3.1, 3.1));
    let color = COLORS[random.below(COLORS.len() as u32) as usize] * random.between(0.85, 1.0);
    let kind = random.below(KINDS.len() as u32);
    world.spawn((Spot { at, place, turn }, Walker::default(), legs, Person { color, kind }))
}

/// Brings people in or sends some away until there are as many as there should be.
pub fn fill(world: &mut World) {
    let (Some(town), Some(crowd)) = (world.only::<Town>(), world.only::<Crowd>()) else { return };
    let wanted = world.get_or_default::<Crowd>(crowd).people.min(1000) as usize;
    let all: Vec<Entity> = world.view::<&Stroller>().map(|(who, _)| who).collect();
    for who in all.iter().skip(wanted) {
        world.despawn(*who);
    }
    // They start all over the square, so that it is busy at once.
    for number in all.len()..wanted {
        let mut random = Random::for_each_of(3, u64::from(world.tick), number as u64);
        let at = loop {
            let at = Vec3::new(random.between(-26.0, 26.0), 0.0, random.between(-18.0, 18.0));
            if at.length() > 5.5 {
                break at;
            }
        };
        let who = person(world, town, at.wide(), number as u64);
        world.insert(who, Stroller::default());
    }
}

/// One tick for all of them.
pub fn stroll(world: &mut World, seconds: f32) {
    let tick = world.tick;
    let sights: Vec<Entity> = world.view::<&Sight>().map(|(sight, _)| sight).collect();
    let all: Vec<(Entity, Stroller)> = world.view::<&Stroller>().map(|(who, own)| (who, *own)).collect();
    if sights.is_empty() {
        return;
    }
    for (who, own) in &all {
        if tick >= own.until {
            next(world, &sights, *who, *own);
        }
    }
    plan(world);
    let mut wishes = Vec::with_capacity(all.len());
    for (who, own) in &all {
        let wish = match follow(world, *who, seconds) {
            Some(wish) => Wish { run: false, jump: false, ..wish },
            None => arrived(world, *who, *own, seconds),
        };
        wishes.push((*who, wish));
    }
    make_way(world, &mut wishes);
    walk_all(world, &wishes, seconds);
}

/// Chooses where to go. Most sights are near, and now and then one is not.
fn next(world: &mut World, sights: &[Entity], who: Entity, own: Stroller) {
    let mut random = Random::for_each_of(4, who.to_bits(), u64::from(own.seen));
    let at = world.get_or_default::<Spot>(who).at;
    let mut best = (f64::MAX, Entity::NONE, DVec3::ZERO);
    for _ in 0..3 {
        let sight = sights[random.below(sights.len() as u32) as usize];
        let (spot, own) = (world.get_or_default::<Spot>(sight), world.get_or_default::<Sight>(sight));
        let side = Quat::around(Vec3::Y, random.between(-1.25, 1.25)).turn(Vec3::Z);
        let to = spot.at + (spot.turn.turn(side) * (own.around + random.between(0.0, 1.6))).wide();
        if to.distance(at) < best.0 && to.distance(at) > 4.0 {
            best = (to.distance(at), sight, to);
        }
    }
    let (_, sight, to) = best;
    // The first round is short, so that not everybody sets out in the same moment.
    let until = world.tick + if own.seen == 0 { random.below(HEAD_START) } else { PATIENCE };
    if let Some(mut slot) = world.get_mut::<Stroller>(who) {
        *slot = Stroller { sight, until, seen: own.seen + 1 };
    }
    if own.seen > 0 && !sight.is_none() {
        go(world, who, to, 0.6);
    }
}

/// Turns to what there is to see, and stays for a while.
fn arrived(world: &mut World, who: Entity, own: Stroller, seconds: f32) -> Wish {
    if own.seen > 1 && own.until > world.tick + PATIENCE / 5 && !on_the_way(world, who) {
        let mut random = Random::for_each_of(5, who.to_bits(), u64::from(own.seen));
        let until = world.tick + 120 + random.below(PATIENCE / 6);
        if let Some(mut slot) = world.get_mut::<Stroller>(who) {
            slot.until = until;
        }
        stop(world, who);
    }
    let (spot, sight) = (world.get_or_default::<Spot>(who), world.get_or_default::<Spot>(own.sight));
    let way = spot.turn.inverse().turn((sight.at - spot.at).narrow());
    let most = TURNS * seconds;
    Wish { look_left: atan2(-way.x, -way.z).clamp(-most, most), ..Wish::default() }
}

fn on_the_way(world: &World, who: Entity) -> bool {
    world.get::<das_paths::Goal>(who).is_some_and(|goal| !goal.done)
}
