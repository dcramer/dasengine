use crate::{Floors, LEVEL, Traveller, Way};
use das_entity::{Entity, World, ask_few, component};
use das_math::{DVec3, Quat, Random, Vec3, atan2};
use das_movement::{Legs, Walker, Wish};
use das_place::Spot;

/// Plans again after this many ticks, because the world changes.
const PLAN_EVERY: u32 = 120;
/// Ways that are found in one tick. With 500 bots about 10 are needed.
const MOST_PLANS: usize = 24;
/// How many of them are in places without a map. Such a question costs more. With 500 walkers about 5 are needed.
const MOST_ELSEWHERE: usize = 8;
/// Whoever waits for so many ticks finds the way alone.
const FORGOTTEN: u32 = 30;
/// Whoever cannot get there asks again only after so many ticks. Such a question takes longest, because it looks everywhere.
const HOPELESS: u32 = PLAN_EVERY * 5;
/// Without getting closer for this many seconds, it is stuck.
const STUCK: f32 = 1.0;
/// Whoever has not moved by [`MOVED`] metres for this many seconds is caught where no other way helps, such as on a shelf.
/// Then it lets go of whatever it clings to and steps away blindly, for so many seconds.
const CAUGHT: f32 = 5.0;
const BLINDLY: f32 = 1.6;
const MOVED: f64 = 1.0;

component! {
    /// Where someone is going.
    pub struct Goal {
        at: DVec3 = DVec3::ZERO,
        /// Where it was when the way was found. A target that runs does not need a new way for every step.
        planned_for: DVec3 = DVec3::ZERO,
        /// Where it was when it last got anywhere, and the seconds since then.
        was: DVec3 = DVec3::ZERO,
        still: f32 = 0.0,
        spare_b: u32 = 0,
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
        /// How often the question for a way was put off after it was looked at.
        put_off: u32 = 0,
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
    let tries_again = goal.done && !goal.reached && tick > goal.planned + HOPELESS;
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

/// What somebody wants to know who looks for a way.
#[derive(Clone, Copy, Debug)]
pub struct Asks<'a> {
    pub place: Entity,
    pub from: DVec3,
    pub to: DVec3,
    /// Near enough, in metres.
    pub near: f32,
    pub legs: &'a Legs,
    /// What is left of the last way, if it went to about the same point.
    pub old: &'a [DVec3],
    /// How often this question was put off so far. See [`Answer::Later`].
    pub put_off: u32,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Answer {
    /// This place is not its business.
    Nothing,
    /// It needs more work than one tick has room for. It is asked again in the next one. When that is may depend only on
    /// the question and the world, never on what was found out for others before.
    Later,
    Way(Way),
}

/// Something else that finds ways, where there is no [`Walkable`](crate::Walkable), such as over natural land. See
/// [`plan_with`].
pub trait Finds: Sync {
    fn find(&self, world: &World, asks: &Asks) -> Answer;
}

struct Nobody;

impl Finds for Nobody {
    fn find(&self, _: &World, _: &Asks) -> Answer {
        Answer::Nothing
    }
}

/// Finds a way for everyone who needs one. Call it once in every tick, before anyone [`follow`]s. The questions go to
/// several cores, and in a rush the last ones wait for a tick or two.
pub fn plan(world: &mut World) {
    plan_with(world, &Nobody);
}

/// The same with somebody who knows the way where no map does.
pub fn plan_with(world: &mut World, others: &dyn Finds) {
    let tick = world.tick;
    let mut due: Vec<(u32, Entity)> = Vec::new();
    for (who, goal) in world.view::<&Goal>().filter(|(_, goal)| !goal.done) {
        // Everyone looks for a better way at another moment, or a crowd would stop the world.
        let turn = who.to_bits() as u32 % PLAN_EVERY == tick % PLAN_EVERY;
        if goal.wants > 0 {
            due.push((goal.wants, who));
        } else if turn && tick > goal.planned + if goal.cut_off { HOPELESS } else { PLAN_EVERY } / 2 {
            due.push((tick, who));
        }
    }
    // Whoever waits longest comes first.
    due.sort_unstable();
    #[cfg(not(fault = "a_rush_stops_the_world"))]
    {
        let floors = world.derived::<Floors>();
        let mut elsewhere = 0;
        due.retain(|(_, who)| {
            let mapped = world.get::<Spot>(*who).is_some_and(|spot| floors.knows(spot.place));
            elsewhere += usize::from(!mapped);
            mapped || elsewhere <= MOST_ELSEWHERE
        });
        due.truncate(MOST_PLANS);
    }
    plan_for(world, &due.into_iter().map(|(_, who)| who).collect::<Vec<_>>(), others);
}

fn plan_for(world: &mut World, all: &[Entity], others: &dyn Finds) {
    if all.is_empty() {
        return;
    }
    let floors = world.derived::<Floors>();
    let tick = world.tick;
    let answers = ask_few(all, |who| {
        let (Some(goal), Some(spot), Some(legs)) =
            (world.get::<Goal>(*who), world.get::<Spot>(*who), world.get::<Legs>(*who))
        else {
            return Answer::Nothing;
        };
        if floors.knows(spot.place) {
            let way = floors.find(spot.place, spot.at, goal.at, goal.near, Traveller { climbs: legs.clings });
            return way.map_or(Answer::Nothing, Answer::Way);
        }
        let old: Vec<DVec3> =
            world.list::<Waypoint>(*who).iter().skip(goal.next as usize).map(|step| step.at).collect();
        let (from, to, near) = (spot.at, goal.at, goal.near);
        let put_off = goal.put_off;
        others.find(world, &Asks { place: spot.place, from, to, near, legs, old: &old, put_off })
    });
    for (who, answer) in all.iter().zip(answers) {
        let (way, arrives) = match answer {
            Answer::Nothing => (Vec::new(), false),
            Answer::Way(way) => (way.corners, way.arrives),
            Answer::Later => {
                if let Some(mut goal) = world.get_mut::<Goal>(*who) {
                    goal.wants = if goal.wants == 0 { tick.max(1) } else { goal.wants };
                    goal.put_off += 1;
                }
                continue;
            }
        };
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
            (goal.next, goal.planned, goal.wants, goal.put_off) = (0, tick, 0, 0);
            (goal.best, goal.stuck, goal.planned_for) = (f32::MAX, 0.0, goal.at);
        }
        let way: Vec<Waypoint> = way.into_iter().map(|at| Waypoint { at }).collect();
        world.list_set(*who, &way);
    }
}

/// How many metres above somebody the next corner is at least, if a wall is on the way to it.
const CLIMBS: f32 = 0.7;

/// What to do in this tick to get to the [`Goal`]. `None` if there is no goal, it is reached, or there is no way yet or at
/// all. Looks where it goes, unless the caller changes that.
pub fn follow(world: &mut World, who: Entity, seconds: f32) -> Option<Wish> {
    let mut goal = *world.get::<Goal>(who)?;
    let spot = *world.get::<Spot>(who)?;
    // On a planet everyone has a way up of their own.
    let mapped = world.derived_before::<Floors>().is_some_and(|floors| floors.knows(spot.place));
    let up = if mapped { Vec3::Y } else { spot.turn.up() };
    let arrived = |at: DVec3, near: f32| {
        let apart = (at - spot.at).narrow();
        apart.along_plane(up).length() <= near && apart.dot(up).abs() < LEVEL
    };
    if let Some(wish) = break_free(world, who, &mut goal, &spot, seconds) {
        world.insert(who, goal);
        return Some(wish);
    }
    if goal.done && !goal.reached {
        if let Some(mut slot) = world.get_mut::<Goal>(who) {
            (slot.was, slot.still) = (goal.was, goal.still);
        }
        return None;
    }
    goal.reached = arrived(goal.at, goal.near);
    goal.done = goal.reached;
    if mapped && !goal.done && goal.wants > 0 && world.tick > goal.wants + FORGOTTEN {
        // Nobody calls `plan`. It works like this too, only slower.
        plan_for(world, &[who], &Nobody);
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
        let asks_again = !goal.cut_off || world.tick > goal.planned + HOPELESS;
        if goal.stuck > STUCK * 2.0 && asks_again {
            world.note(who, "way", || {
                "got no further for two seconds, so it looks for another way".to_owned()
            });
            (goal.wants, goal.stuck) = (world.tick.max(1), 0.0); // Try another way.
        }
        // Whoever clings to every wall it touches ends up under the ceiling, and stays there.
        let climb = apart.dot(up) > CLIMBS || cfg!(fault = "climbers_take_every_wall");
        wish = Some(towards(&spot, apart, jump, climb));
    }
    if let Some(mut slot) = world.get_mut::<Goal>(who)
        && *slot != goal
    {
        *slot = goal;
    }
    wish
}

/// Looks whether it still gets anywhere, and what to do if it does not.
fn break_free(world: &World, who: Entity, goal: &mut Goal, spot: &Spot, seconds: f32) -> Option<Wish> {
    // Who cannot get there at all waits longer, because there may be nothing better than here.
    let caught = if goal.cut_off { CAUGHT * 2.0 } else { CAUGHT };
    // Once it steps away it does so for its whole time, or it would walk right back into the same corner.
    if goal.reached || goal.still < caught && spot.at.distance(goal.was) > MOVED {
        (goal.was, goal.still) = (spot.at, 0.0);
        return None;
    }
    goal.still += seconds;
    if goal.still < caught || cfg!(fault = "caught_walkers_stay_caught") {
        return None;
    }
    if goal.still > caught + BLINDLY {
        (goal.was, goal.still, goal.done, goal.wants) = (spot.at, 0.0, false, world.tick.max(1));
        return None;
    }
    world.note(who, "way", || "is caught here, so it lets go and steps away blindly".to_owned());
    // Another direction each time, and the same one for as long as it tries.
    let turn = u64::from(((world.tick as f32 - goal.still / seconds.max(1e-3)) / 60.0) as u32);
    let angle = Random::for_each_of(83, turn, who.to_bits()).between(0.0, std::f32::consts::TAU);
    let way = Quat::around(Vec3::Y, angle).turn(Vec3::X);
    let jump = goal.still > caught + BLINDLY * 0.5;
    Some(Wish { right: way.x, ahead: -way.z, jump, run: true, ..Wish::default() })
}

/// Walks along the body's own axes. What clings takes a wall only if the way leads up, and lets go of it after that.
fn towards(spot: &Spot, way: Vec3, jump: bool, climb: bool) -> Wish {
    let inside = spot.turn.inverse().turn(way);
    let level = Vec3::new(inside.x, 0.0, inside.z);
    let Some(ahead) = level.direction() else { return Wish { jump, ..Wish::default() } };
    let left = atan2(-ahead.x, -ahead.z).clamp(-0.2, 0.2);
    let mut wish = Wish { right: ahead.x, ahead: -ahead.z, jump, run: true, climb, ..Wish::default() };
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
