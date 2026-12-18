//! People who live by the clock. A text says who is where at which hour:
//!
//! ```text
//! // The numbers are kept in saved worlds, so do not change them later.
//! post 1 bed
//! post 2 forge
//! post 3 table
//! post 4 stall
//!
//! // Everyone with it is up to 20 minutes early or late.
//! routine 1 smith spread 20
//!   6:30 at forge
//!   12:00 at table
//!   13:00 at forge
//!   18:00 at stall or table every 25
//!   22:00 at bed
//! ```
//!
//! - A [`Post`] is a spot in the world with something to do for one person. One with an owner is only for them.
//! - After `or` comes what to do if all others are taken. With `every`, somebody goes on to another one after so many
//!   minutes.
//! - The last line of a day goes on until the first one of the next.
//!
//! The game says what hour it is, so days can be as long as it likes. [`Doing`] tells the browser what to show.
//!
//! Where nobody is near, people still go everywhere at their own pace and along the same ways, but they do not walk step by
//! step. So a town of thousands is alive, and costs little.

mod read;

pub use read::{Book, Entry, Routine};

use das_entity::{Entity, World, component};
use das_math::{DVec3, Quat, Random, atan2};
use das_movement::{Legs, Walker, Wish, eyes};
use das_paths::{Goal, Waypoint, follow, go, look_at, stop};
use das_place::{Spot, seen_from, up_at};
use std::collections::BTreeSet;

/// Everyone thinks every this many ticks, and goes on so often if nobody is near.
const THINKS: u32 = 20;
/// Radians a second.
const TURNS: f32 = 3.0;
/// Ticks until somebody tries again to get to a post that they could not reach.
const BARRED: u32 = 2400;
/// Near enough to a post, in metres.
const NEAR: f32 = 0.5;

component! {
    /// Somewhere to be, with something to do. Its spot says where to stand and which way to look.
    pub struct Post {
        /// Only for this one. For everyone if there is none.
        owner: Entity = Entity::NONE,
        /// Its number in the [`Book`].
        kind: u32 = 0,
        spare: u32 = 0,
    }

    /// Somebody with a routine. They also need a `Spot`, a `Walker` and `Legs`.
    pub struct Resident {
        /// The number of the routine in the [`Book`].
        routine: u32 = 0,
        /// The line of the routine, and how often they have changed their post in it.
        line: u32 = u32::MAX,
        turn: u32 = 0,
        /// The game has other plans for them until this tick. See [`call_away`].
        away_until: u32 = 0,
        /// Where they are or want to be.
        post: Entity = Entity::NONE,
    }

    /// A post that somebody could not get to. After a while they try again, because doors open and walls fall.
    pub struct Barred {
        post: Entity = Entity::NONE,
        until: u32 = 0,
        spare: u32 = 0,
    }

    /// What somebody is doing now, for the browser.
    pub struct Doing: nearby {
        post: Entity = Entity::NONE,
        /// The kind of the post that they have reached. 0 on the way.
        kind: u32 = 0,
        spare: u32 = 0,
    }
}

/// Call once where the game registers its components. The browser needs the same for [`Doing`].
pub fn register(world: &mut World) {
    world.register::<Post>();
    world.register::<Resident>();
    world.register::<Doing>();
    world.register_list::<Barred>();
}

/// What time it is, and who is there to see it.
#[derive(Clone, Copy, Debug)]
pub struct Now<'a> {
    /// All hours since the world began, also those of earlier days.
    pub hours: f64,
    /// People walk step by step if one of these is nearer than `near` metres.
    pub people: &'a [Entity],
    pub near: f32,
}

/// Lets the game do something else with somebody for so many ticks, such as talk, flee or fight. After that they go back
/// to what they should be doing at that hour.
pub fn call_away(world: &mut World, who: Entity, ticks: u32) {
    let until = world.tick + ticks;
    if let Some(mut resident) = world.get_mut::<Resident>(who) {
        resident.away_until = until;
        resident.post = Entity::NONE;
    } else {
        return;
    }
    stop(world, who);
    show(world, who, Entity::NONE, 0);
    world.note(who, "routine", || format!("was called away for {ticks} ticks"));
}

/// Everyone thinks and goes on for one tick. Call `das_paths::plan` before, and give the wishes to
/// `das_movement::walk_all`.
pub fn live(world: &mut World, book: &Book, now: Now, seconds: f32) -> Vec<(Entity, Wish)> {
    let tick = world.tick;
    let all: Vec<(Entity, Resident)> =
        world.view::<(&Resident, &Spot, &Walker, &Legs)>().map(|(who, (own, ..))| (who, *own)).collect();
    let mut taken: BTreeSet<Entity> =
        all.iter().map(|(_, own)| own.post).filter(|post| !post.is_none()).collect();
    let mut wishes = Vec::new();
    for (who, own) in all {
        if tick < own.away_until {
            continue;
        }
        let thinks = (tick + who.slot() as u32).is_multiple_of(THINKS);
        if thinks {
            think(world, book, now.hours, who, &mut taken);
        }
        let Some(spot) = world.get::<Spot>(who).copied() else { continue };
        let near = |person: &Entity| {
            let theirs = world.get::<Spot>(*person);
            let near = f64::from(now.near);
            theirs.is_some_and(|theirs| seen_from(world, theirs, spot.place).0.distance(spot.at) < near)
        };
        let seen = now.people.iter().any(near);
        if !seen {
            if thinks && !cfg!(fault = "nobody_goes_on_unseen") {
                glide(world, who, seconds * THINKS as f32);
            }
        } else if let Some(mut wish) = follow(world, who, seconds) {
            wish.run = false;
            wishes.push((who, wish));
        } else {
            // Stands, and looks where the post does.
            wishes.push((who, turn_to_post(world, who, &spot, TURNS * seconds).unwrap_or_default()));
        }
        arrive(world, who);
    }
    wishes
}

/// Where somebody should be now: the line of the routine, and how often they should have changed their post in it.
fn line_at(routine: &Routine, who: Entity, hours: f64) -> (u32, u32) {
    let mut random = Random::for_each_of(91, who.to_bits(), 0);
    let hour = (hours + routine.spread * f64::from(random.between(-1.0, 1.0))).rem_euclid(24.0);
    let last = routine.entries.len() - 1;
    let line = routine.entries.iter().rposition(|entry| entry.from <= hour).unwrap_or(last);
    let entry = &routine.entries[line];
    let since = (hour - entry.from).rem_euclid(24.0);
    let turn = if entry.every > 0.0 { (since / entry.every) as u32 } else { 0 };
    (line as u32, turn)
}

fn think(world: &mut World, book: &Book, hours: f64, who: Entity, taken: &mut BTreeSet<Entity>) {
    let Some(mut own) = world.get::<Resident>(who).copied() else { return };
    let Some(routine) = book.routine(own.routine).filter(|routine| !routine.entries.is_empty()) else {
        world.note(who, "routine", || format!("has routine {}, which is not in the book", own.routine));
        return;
    };
    let before = own;
    let (line, turn) = line_at(routine, who, hours);
    let entry = &routine.entries[line as usize];
    // The oldest is first.
    while world.list::<Barred>(who).first().is_some_and(|barred| barred.until <= world.tick) {
        world.list_remove::<Barred>(who, 0);
    }
    let place = world.get::<Spot>(who).map_or(Entity::NONE, |spot| spot.place);
    if world.get::<Goal>(who).is_some_and(|goal| goal.cut_off) && !own.post.is_none() {
        let post = own.post;
        let until = world.tick + BARRED;
        world.list_push(who, Barred { post, until, ..Barred::default() });
        world.note(who, "way", || format!("cannot get to {post}, and looks for another"));
        taken.remove(&post);
        own.post = Entity::NONE;
    }
    // It may have been taken away, moved elsewhere, or been given to somebody.
    let good = |world: &World, post: Entity| {
        let here = world.get::<Spot>(post).is_some_and(|spot| spot.place == place);
        let what = world.get::<Post>(post).filter(|_| here);
        what.is_some_and(|what| entry.at.contains(&what.kind) && (what.owner.is_none() || what.owner == who))
    };
    let stays = (own.line, own.turn) == (line, turn) && good(world, own.post);
    // Whoever has only found the second best looks again now and then.
    let second = stays && world.get::<Post>(own.post).is_some_and(|post| post.kind != entry.at[0]);
    let again = second && entry.every == 0.0 && (world.tick / THINKS + who.slot() as u32).is_multiple_of(15);
    if !stays || again {
        let changes = own.line == line && own.turn != turn;
        (own.line, own.turn) = (line, turn);
        let mut random = Random::for_each_of(92, who.to_bits(), (hours * 60.0) as u64);
        let found = choose(world, who, entry, taken, changes.then_some(own.post), &mut random);
        let best = |post: Entity| {
            let kind = world.get::<Post>(post).map(|post| post.kind);
            entry.at.iter().position(|own| Some(*own) == kind).unwrap_or(usize::MAX)
        };
        match found {
            // Only for something better.
            Some(post) if !stays || best(post) < best(own.post) => {
                taken.remove(&own.post);
                taken.insert(post);
                own.post = post;
            }
            None if !good(world, own.post) => {
                taken.remove(&own.post);
                own.post = Entity::NONE;
            }
            _ => {}
        }
    }
    let at = world.get::<Spot>(own.post).map(|spot| spot.at);
    match at {
        Some(at) => go(world, who, at, NEAR),
        None => stop(world, who),
    }
    if own.post != before.post || own.post.is_none() {
        show(world, who, own.post, 0);
        world.note(who, "routine", || {
            let names: Vec<&str> = entry.at.iter().map(|kind| book.called(*kind)).collect();
            let since = clock(entry.from);
            match world.get::<Post>(own.post) {
                Some(post) => {
                    let what = book.called(post.kind);
                    format!("goes to {what} {}, as {} says from {since}", own.post, routine.name)
                }
                None => format!(
                    "stands around, because no {} is free and can be reached. It should be there from {since}",
                    names.join(" or ")
                ),
            }
        });
    }
    if own != before {
        world.insert(who, own);
    }
}

fn clock(hour: f64) -> String {
    let minutes = (hour * 60.0).round() as u32;
    format!("{}:{:02}", minutes / 60, minutes % 60)
}

/// The nearest free post of the best kind, and first of all an own one. Whoever changes takes any other.
fn choose(
    world: &World,
    who: Entity,
    entry: &Entry,
    taken: &BTreeSet<Entity>,
    not: Option<Entity>,
    random: &mut Random,
) -> Option<Entity> {
    let spot = world.get::<Spot>(who)?;
    let barred = world.list::<Barred>(who);
    let mut free: Vec<(usize, bool, f64, Entity)> = Vec::new();
    for (post, (what, at)) in world.view::<(&Post, &Spot)>() {
        let Some(kind) = entry.at.iter().position(|kind| *kind == what.kind) else { continue };
        let theirs = !what.owner.is_none() && what.owner != who;
        let full = taken.contains(&post) && !cfg!(fault = "two_in_one_bed");
        if theirs || full || at.place != spot.place || Some(post) == not {
            continue;
        }
        if barred.iter().any(|barred| barred.post == post) {
            continue;
        }
        free.push((kind, what.owner.is_none(), at.at.distance(spot.at), post));
    }
    if entry.every > 0.0 {
        free.sort_by_key(|(.., post)| *post);
        return free.get(random.below(free.len() as u32) as usize).map(|(.., post)| *post);
    }
    let order = |a: &&(usize, bool, f64, Entity), b: &&(usize, bool, f64, Entity)| {
        (a.0, a.1).cmp(&(b.0, b.1)).then(a.2.total_cmp(&b.2)).then(a.3.cmp(&b.3))
    };
    free.iter().min_by(order).map(|(.., post)| *post)
}

fn show(world: &mut World, who: Entity, post: Entity, kind: u32) {
    let doing = Doing { post, kind, ..Doing::default() };
    if world.get::<Doing>(who) != Some(&doing) {
        world.insert(who, doing);
    }
}

/// Tells the browser once somebody is where they want to be.
fn arrive(world: &mut World, who: Entity) {
    let there = world.get::<Goal>(who).is_some_and(|goal| goal.reached);
    let Some(post) = world.get::<Resident>(who).map(|own| own.post).filter(|post| !post.is_none()) else {
        return;
    };
    let kind = world.get::<Post>(post).map_or(0, |post| post.kind);
    show(world, who, post, if there { kind } else { 0 });
}

fn turn_to_post(world: &World, who: Entity, spot: &Spot, most: f32) -> Option<Wish> {
    let post = world.get::<Resident>(who)?.post;
    let ahead = world.get::<Spot>(post)?.turn.forward();
    let (walker, legs) = (world.get::<Walker>(who)?, world.get::<Legs>(who)?);
    let from = eyes(spot, walker, legs);
    let mut wish = Wish::default();
    look_at(&mut wish, &from, spot, walker, from.at + (ahead * 10.0).wide(), most);
    Some(wish)
}

/// Goes on along the way without walking, for those whom nobody sees.
fn glide(world: &mut World, who: Entity, seconds: f32) {
    let (Some(mut goal), Some(mut spot)) = (world.get::<Goal>(who).copied(), world.get::<Spot>(who).copied())
    else {
        return;
    };
    let mut left = f64::from(world.get::<Legs>(who).map_or(0.0, |legs| legs.walk) * seconds);
    let way: Vec<DVec3> = world.list::<Waypoint>(who).iter().map(|corner| corner.at).collect();
    if goal.done || way.is_empty() {
        return;
    }
    let before = spot.at;
    while left > 0.0 {
        // The last corner is where the floor ends, and the post may stand a little beside that.
        let Some(next) = way.get(goal.next as usize) else { break };
        let far = next.distance(spot.at);
        if far > left {
            spot.at = spot.at + (*next - spot.at) * (left / far);
            break;
        }
        (spot.at, left) = (*next, left - far);
        goal.next += 1;
    }
    let way_there = (goal.at - spot.at).narrow();
    let up = spot.turn.up();
    goal.reached = way_there.along_plane(up).length() <= goal.near.max(1.0) && way_there.dot(up).abs() < 1.0;
    goal.done = goal.reached;
    goal.next = goal.next.min(way.len() as u32 - 1);
    // On a planet, up is another way further on.
    if let Some(up) = up_at(world, spot.place, spot.at)
        && !cfg!(fault = "they_lean_over_on_a_planet")
    {
        spot.turn = (Quat::between(spot.turn.up(), up) * spot.turn).normalized();
    }
    let ahead = spot.turn.inverse().turn((spot.at - before).narrow());
    if ahead.x * ahead.x + ahead.z * ahead.z > 1e-4 {
        spot.turn = (spot.turn * Quat::around(das_math::Vec3::Y, atan2(-ahead.x, -ahead.z))).normalized();
    }
    world.insert(who, goal);
    world.insert(who, spot);
}
