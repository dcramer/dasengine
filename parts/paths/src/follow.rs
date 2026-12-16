use crate::{Floors, LEVEL, Traveller};
use das_entity::{Entity, World, ask_few, component};
use das_math::{DVec3, Quat, Vec3, atan2};
use das_movement::{Legs, Walker, Wish};
use das_place::Spot;

/// Plans again after this many ticks, because the world changes.
const PLAN_EVERY: u32 = 120;
/// Ways that are found in one tick. With 500 bots about 10 are needed.
const MOST_PLANS: usize = 24;
/// Whoever waits for so many ticks finds the way alone.
const FORGOTTEN: u32 = 30;
/// Without getting closer for this many seconds, it is stuck.
const STUCK: f32 = 1.0;

component! {
    /// Where someone is going.
    pub struct Goal {
        at: DVec3 = DVec3::ZERO,
        /// Where it was when the way was found. A target that runs does not need a new way for every step.
        planned_for: DVec3 = DVec3::ZERO,
        /// Near enough, in metres.
        near: f32 = 0.6,
        /// The next of its waypoints.
        next: u32 = 0,
        planned: u32 = 0,
        /// Since when it wants a new way. 0 if it has one.
        wants: u32 = 0,
        /// Metres to the next waypoint at best, and the seconds since that got less.
        best: f32 = 1e9,
        stuck: f32 = 0.0,
        /// It has arrived, or nobody can walk in this place at all.
        done: bool = false,
        reached: bool = false,
        /// There is no way there. It goes as close as it can, and tries again now and then.
        cut_off: bool = false,
        spare: bool = false,
        spare_2: u32 = 0,
    }

    /// A corner on the way. A list that belongs to who walks.
    pub struct Waypoint {
        at: DVec3 = DVec3::ZERO,
    }
}

/// Sends someone to a point in the place they are in. Cheap to call in every tick, also with a point that moves: the way
/// stays the same until the point has moved by a good part of what is left to go.
pub fn go(world: &mut World, who: Entity, at: DVec3, near: f32) {
    let tick = world.tick.max(1);
    let left = world.get::<Spot>(who).map_or(0.0, |spot| spot.at.distance(at));
    let Some(mut goal) = world.get_mut::<Goal>(who) else {
        world.insert(who, Goal { at, planned_for: at, near, wants: tick, ..Goal::default() });
        return;
    };
    let mut new = *goal;
    let same = goal.planned_for.distance(at) < (left * 0.25).max(1.0);
    let tries_again = goal.done && !goal.reached && tick > goal.planned + PLAN_EVERY;
    if !same || tries_again {
        // It goes on along the old way until there is a new one, or a crowd that chases somebody would stand still.
        (new.planned_for, new.done, new.reached) = (at, false, false);
        new.wants = if goal.wants == 0 { tick } else { goal.wants };
    } else if goal.reached && goal.at.distance(at) >= 1.0 {
        (new.done, new.reached) = (false, false);
    }
    (new.at, new.near) = (at, near);
    if new != *goal {
        *goal = new;
    }
}

pub fn stop(world: &mut World, who: Entity) {
    if world.has::<Goal>(who) {
        world.remove::<Goal>(who);
        while world.list_remove::<Waypoint>(who, 0).is_some() {}
    }
}

/// Finds a way for everyone who needs one. Call it once in every tick, before anyone [`follow`]s. The questions go to
/// several cores, and in a rush the last ones wait for a tick or two.
pub fn plan(world: &mut World) {
    let tick = world.tick;
    let mut due: Vec<(u32, Entity)> = Vec::new();
    for (who, goal) in world.view::<&Goal>().filter(|(_, goal)| !goal.done) {
        // Everyone looks for a better way at another moment, or a crowd would stop the world.
        let turn = who.to_bits() as u32 % PLAN_EVERY == tick % PLAN_EVERY;
        if goal.wants > 0 {
            due.push((goal.wants, who));
        } else if turn && tick > goal.planned + PLAN_EVERY / 2 {
            due.push((tick, who));
        }
    }
    // Whoever waits longest comes first.
    due.sort_unstable();
    #[cfg(not(fault = "a_rush_stops_the_world"))]
    due.truncate(MOST_PLANS);
    plan_for(world, &due.into_iter().map(|(_, who)| who).collect::<Vec<_>>());
}

fn plan_for(world: &mut World, all: &[Entity]) {
    if all.is_empty() {
        return;
    }
    let floors = world.derived::<Floors>();
    let ways = ask_few(all, |who| {
        let (goal, spot) = (world.get::<Goal>(*who)?, world.get::<Spot>(*who)?);
        let climbs = world.get::<Legs>(*who)?.clings;
        floors.find(spot.place, spot.at, goal.at, goal.near, Traveller { climbs })
    });
    let tick = world.tick;
    for (who, way) in all.iter().zip(ways) {
        let (way, arrives) = way.map_or((Vec::new(), false), |way| (way.corners, way.arrives));
        world.note(*who, "way", || {
            let at = world.get::<Goal>(*who).map_or(DVec3::ZERO, |goal| goal.at).narrow();
            match (way.is_empty(), arrives) {
                (true, _) => "has no way at all: it stands where nobody can walk".to_owned(),
                (_, true) => "found a way to where it wants to be".to_owned(),
                (_, false) => format!(
                    "found no way to {:.0}, {:.0}, {:.0}, so it goes as near as it can",
                    at.x, at.y, at.z
                ),
            }
        });
        if let Some(mut goal) = world.get_mut::<Goal>(*who) {
            (goal.done, goal.cut_off) = (way.is_empty(), !arrives);
            (goal.next, goal.planned, goal.wants) = (0, tick, 0);
            (goal.best, goal.stuck, goal.planned_for) = (f32::MAX, 0.0, goal.at);
        }
        let way: Vec<Waypoint> = way.into_iter().map(|at| Waypoint { at }).collect();
        world.list_set(*who, &way);
    }
}

/// What to do in this tick to get to the [`Goal`]. `None` if there is no goal, it is reached, or there is no way yet or at
/// all. Looks where it goes, unless the caller changes that.
pub fn follow(world: &mut World, who: Entity, seconds: f32) -> Option<Wish> {
    let mut goal = *world.get::<Goal>(who)?;
    let spot = *world.get::<Spot>(who)?;
    let arrived = |at: DVec3, near: f32| {
        let apart = (at - spot.at).narrow();
        apart.along_plane(Vec3::Y).length() <= near && apart.y.abs() < LEVEL
    };
    if goal.done && !goal.reached {
        return None;
    }
    goal.reached = arrived(goal.at, goal.near);
    goal.done = goal.reached;
    if !goal.done && goal.wants > 0 && world.tick > goal.wants + FORGOTTEN {
        // Nobody calls `plan`. It works like this too, only slower.
        plan_for(world, &[who]);
        goal = *world.get::<Goal>(who)?;
    }
    if !goal.done && world.list::<Waypoint>(who).is_empty() {
        return None;
    }
    let mut wish = None;
    if !goal.done {
        let way = world.list::<Waypoint>(who);
        while way.get(goal.next as usize + 1).is_some() && arrived(way[goal.next as usize].at, 0.45) {
            goal.next += 1;
            goal.best = f32::MAX;
        }
        let next = way.get(goal.next as usize).map_or(goal.at, |step| step.at);
        let last = goal.next as usize + 1 >= way.len();
        let target = if last && goal.at.distance(next) < 1.5 { goal.at } else { next };
        let apart = (target - spot.at).narrow();
        let far = apart.length();
        if far < goal.best - 0.05 {
            (goal.best, goal.stuck) = (far, 0.0);
        } else {
            goal.stuck += seconds;
        }
        let jump = goal.stuck > STUCK;
        if goal.stuck > STUCK * 2.0 {
            world.note(who, "way", || {
                "got no further for two seconds, so it looks for another way".to_owned()
            });
            (goal.wants, goal.stuck) = (world.tick.max(1), 0.0); // Try another way.
        }
        wish = Some(towards(&spot, apart, jump));
    }
    if let Some(mut slot) = world.get_mut::<Goal>(who)
        && *slot != goal
    {
        *slot = goal;
    }
    wish
}

/// Walks along the body's own axes, so it works on a wall as well as on the floor.
fn towards(spot: &Spot, way: Vec3, jump: bool) -> Wish {
    let inside = spot.turn.inverse().turn(way);
    let level = Vec3::new(inside.x, 0.0, inside.z);
    let Some(ahead) = level.direction() else { return Wish { jump, ..Wish::default() } };
    let left = atan2(-ahead.x, -ahead.z).clamp(-0.2, 0.2);
    let mut wish = Wish { right: ahead.x, ahead: -ahead.z, jump, run: true, ..Wish::default() };
    turn_first(&mut wish, left);
    wish
}

/// The body turns before it walks, and then walks along its new axes. This keeps it on its way.
fn turn_first(wish: &mut Wish, left: f32) {
    let back = Quat::around(Vec3::Y, wish.look_left - left).turn(Vec3::new(wish.right, 0.0, -wish.ahead));
    (wish.right, wish.ahead, wish.look_left) = (back.x, -back.z, left);
}

/// Turns to look at a point, no faster than `most` radians in this tick. Keeps walking the same way.
pub fn look_at(wish: &mut Wish, eyes: &Spot, spot: &Spot, walker: &Walker, at: DVec3, most: f32) {
    let way = spot.turn.inverse().turn((at - eyes.at).narrow());
    let level = Vec3::new(way.x, 0.0, way.z).length();
    let left = if level > 0.01 { atan2(-way.x, -way.z).clamp(-most, most) } else { 0.0 };
    wish.look_up = (atan2(way.y, level) - walker.pitch).clamp(-most, most);
    turn_first(wish, left);
}
