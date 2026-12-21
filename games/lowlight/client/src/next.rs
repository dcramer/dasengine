//! What somebody could do next, in a few words and as one place on the picture. Somebody who has never played finds
//! their way by it.

use das_combat::Health;
use das_entity::{Entity, World};
use das_incidents::Incident;
use das_math::DVec3;
use das_place::Spot;
use lowlight_shared::{mishaps::Mishap, *};

/// With this many wells, a side is rich enough to attack.
const ENOUGH_WELLS: usize = 4;
/// A building stands on a well when it is this near, in metres.
const ON_WELL: f64 = 3.0;
/// So many seconds something stays under attack after it was last hurt.
const ALARM: f32 = 6.0;
/// This near to a home of the other side, nothing else matters.
const AT_THE_GATES: f64 = 25.0;
/// Another place must be this much nearer, or the words would jump to and fro.
const NEARER: f64 = 12.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Step {
    pub does: &'static str,
    pub room: u32,
    pub at: DVec3,
}

#[derive(Default)]
pub struct Next {
    pub step: Option<Step>,
    /// Where else it would be worth going, the nearest first. None while something is urgent.
    pub others: Vec<Step>,
    /// How sound each home was, and for how long it is still under attack.
    homes: Vec<(Entity, f32, f32)>,
}

impl Next {
    pub fn think(&mut self, world: &World, me: Entity, side: u32, seconds: f32) {
        self.watch(world, side, seconds);
        let step = world.get::<Spot>(me).and_then(|spot| self.choose(world, side, spot.at));
        let from = world.get::<Spot>(me).map_or(DVec3::ZERO, |spot| spot.at);
        self.decide(world, side, from, step);
        let first = self.step.map(|step| step.room);
        self.others = if self.step.is_some_and(|step| is_urgent(step.does)) {
            Vec::new()
        } else {
            let mut all = free_wells(world);
            all.extend(raids(world, side));
            if all.len() < OTHERS {
                all.extend(unseen(world, side));
            }
            all.retain(|step| Some(step.room) != first);
            all.sort_by(|a, b| a.at.distance(from).total_cmp(&b.at.distance(from)));
            all.truncate(OTHERS);
            all
        };
    }

    fn decide(&mut self, world: &World, side: u32, from: DVec3, step: Option<Step>) {
        // Between two that are about as near, it keeps to the one from before.
        if let (Some(new), Some(old)) = (step, self.step)
            && new.does == old.does
            && self.still(world, side, &old)
            && old.at.distance(from) < new.at.distance(from) + NEARER
        {
            return;
        }
        self.step = step;
    }

    pub fn defends(&self) -> bool {
        self.homes.iter().any(|home| home.2 > 0.0)
    }

    fn watch(&mut self, world: &World, side: u32, seconds: f32) {
        let before = std::mem::take(&mut self.homes);
        let fails = world.view::<&Match>().any(|(_, game)| world.tick > game.wears_from + FAILS_AFTER);
        for (home, (building, health)) in world.view::<(&Building, &Health)>() {
            if !is_home(building.kind) || side_of(world, home) != side {
                continue;
            }
            let (was, alarm) =
                before.iter().find(|old| old.0 == home).map_or((health.now, 0.0), |old| (old.1, old.2));
            // Late in a match homes fail by themselves, a little every second. That is no attack.
            let little = if fails { health.most / 100.0 } else { 0.5 };
            let alarm = if health.now < was - little { ALARM } else { (alarm - seconds).max(0.0) };
            self.homes.push((home, health.now, alarm));
        }
    }

    fn choose(&self, world: &World, side: u32, from: DVec3) -> Option<Step> {
        let nearest = |steps: Vec<Step>| {
            steps.into_iter().min_by(|a, b| a.at.distance(from).total_cmp(&b.at.distance(from)))
        };
        let attacked = self.homes.iter().filter(|home| home.2 > 0.0).filter_map(|home| {
            let (building, spot) = (world.get::<Building>(home.0)?, world.get::<Spot>(home.0)?);
            let does = if side == WARDENS { "Defend the core" } else { "Defend the heart" };
            Some(Step { does, room: building.room, at: spot.at })
        });
        if let Some(step) = nearest(attacked.collect()) {
            return Some(step);
        }
        let does = if side == WARDENS { "Destroy the heart" } else { "Destroy the core" };
        let finds = if side == WARDENS { FIND_HEART } else { FIND_CORE };
        let team = team_of(world, side)?;
        let near = world.view::<&Match>().any(|(_, game)| game.near == 1);
        // Nobody knows where the others live before somebody has looked.
        let at = |home: map::Home| DVec3::new(f64::from(home.at[0]), 0.0, f64::from(home.at[1]));
        let first =
            map::home_in(enemy(side), team.found).map(|home| Step { does, room: home.room, at: at(home) });
        let first = first.or_else(|| {
            let mut places = map::may_be_at(side, team.home, near);
            places.retain(|home| team.empty & 1 << home.room == 0);
            nearest(
                places.into_iter().map(|home| Step { does: finds, room: home.room, at: at(home) }).collect(),
            )
        });
        // Whoever stands before one that is there, or has seen another, goes to it.
        let seen = world
            .view::<(&Building, &Spot)>()
            .filter(|(who, (building, _))| is_home(building.kind) && side_of(world, *who) != side);
        let seen = seen.map(|(_, (building, spot))| Step { does, room: building.room, at: spot.at });
        let homes = nearest(seen.collect());
        if homes.is_some_and(|home| home.at.distance(from) < AT_THE_GATES) {
            return homes;
        }
        // While the station is dark, the reactor decides who gets something out of it.
        let game = world.view::<&Match>().next().map(|(_, game)| *game).unwrap_or_default();
        if failure::power(&game, world.tick) == failure::Power::Gone {
            let does = if side == WARDENS { RESTART } else { "Keep wardens from the reactor" };
            return Some(Step { does, room: 4, at: failure::PANEL });
        }
        // Something broke right here.
        let broken = world.view::<(&Incident, &Spot)>().filter(|(_, (it, spot))| {
            it.started && spot.at.distance(from) < BROKEN_NEAR && mends(it, side, world).is_some()
        });
        let broken = broken.filter_map(|(_, (it, spot))| {
            Some(Step {
                does: mends(it, side, world)?,
                room: map::room_at(spot.at.x as f32, spot.at.z as f32),
                at: DVec3::new(spot.at.x, 0.0, spot.at.z),
            })
        });
        if let Some(step) = nearest(broken.collect()) {
            return Some(step);
        }
        // What the brood plants grows by itself.
        if side == WARDENS
            && let Some(step) = nearest(unfinished(world, side))
        {
            return Some(step);
        }
        let own = world.view::<&Building>().filter(|(who, building)| {
            matches!(building.kind, kinds::PUMP | kinds::ROOT) && side_of(world, *who) == side
        });
        let own_wells = own.count();
        if own_wells < ENOUGH_WELLS
            && let Some(step) = nearest(free_wells(world))
        {
            return Some(step);
        }
        if own_wells < ENOUGH_WELLS
            && let Some(step) = nearest(unseen(world, side))
        {
            return Some(step);
        }
        homes.or(first)
    }

    /// Whether what was said is still to be done.
    fn still(&self, world: &World, side: u32, old: &Step) -> bool {
        let there = |steps: Vec<Step>| steps.iter().any(|step| step.at.distance(old.at) < 0.5);
        match old.does {
            FREE => there(free_wells(world)),
            BUILD => there(unfinished(world, side)),
            _ => false,
        }
    }
}

/// So near somebody is told to mend what broke, in metres.
const BROKEN_NEAR: f64 = 18.0;

/// What this side can do about something that is broken.
fn mends(it: &Incident, side: u32, world: &World) -> Option<&'static str> {
    match Mishap::of(it)? {
        Mishap::Pipe => Some("Close the valve"),
        Mishap::Short if side == WARDENS => Some("Mend the power box"),
        Mishap::Machine => {
            let mut own = world.view::<&Building>();
            own.any(|(who, of)| {
                of.room == it.area
                    && matches!(of.kind, kinds::PUMP | kinds::ROOT)
                    && side_of(world, who) == side
            })
            .then_some("Mend the machine")
        }
        _ => None,
    }
}

/// How far somebody is with mending what they were told to, from 0 to 1.
pub fn mended(world: &World, step: &Step) -> f32 {
    if step.does == RESTART {
        return world.view::<&Match>().next().map_or(0.0, |(_, game)| game.restarted);
    }
    let all = world.view::<(&Incident, &Spot)>();
    let near = all.filter(|(_, (_, spot))| (spot.at.x - step.at.x).hypot(spot.at.z - step.at.z) < 0.1);
    near.map(|(_, (it, _))| it.mended).fold(0.0, f32::max)
}

pub const RESTART: &str = "Restart the reactor";
const FIND_HEART: &str = "Look for the heart";
const FIND_CORE: &str = "Look for the core";
const LOOK: &str = "Look for ore";
const FREE: &str = "Take the well";
const BUILD: &str = "Build with the torch";

/// So many other places are named.
const OTHERS: usize = 2;

/// Whether everybody is needed for it, so that nothing else should be on anybody's mind.
fn is_urgent(does: &str) -> bool {
    does == RESTART || does.starts_with("Defend") || does.starts_with("Keep")
}

/// Wells of the other side that this side knows about.
fn raids(world: &World, side: u32) -> Vec<Step> {
    let theirs = world.view::<(&Building, &Spot)>().filter(|(who, (it, _))| {
        matches!(it.kind, kinds::PUMP | kinds::ROOT) && it.done > 0.0 && side_of(world, *who) != side
    });
    let does = if side == WARDENS { "Burn out the root" } else { "Break the pump" };
    theirs.map(|(_, (it, spot))| Step { does, room: it.room, at: spot.at }).collect()
}

fn is_home(kind: u32) -> bool {
    matches!(kind, kinds::CORE | kinds::HEART)
}

fn unfinished(world: &World, side: u32) -> Vec<Step> {
    let own = || world.view::<&Building>().filter(|(who, _)| side_of(world, *who) == side).map(|(_, it)| *it);
    // Light is only worth its while where the side has something.
    let used = |room| own().any(|it| it.kind != kinds::POWER && it.room == room);
    let all =
        world.view::<(&Building, &Spot)>().filter(|(_, (it, _))| it.kind != kinds::POWER || used(it.room));
    all.filter(|(who, (building, _))| building.done < 1.0 && side_of(world, *who) == side)
        .map(|(_, (building, spot))| Step { does: BUILD, room: building.room, at: spot.at })
        .collect()
}

/// Wells where nothing stands, as far as this side knows.
fn free_wells(world: &World) -> Vec<Step> {
    let taken: Vec<DVec3> = world.view::<(&Building, &Spot)>().map(|(_, (_, spot))| spot.at).collect();
    let wells = world.view::<(&Well, &Spot)>();
    wells
        .filter(|(_, (_, spot))| taken.iter().all(|at| at.distance(spot.at) > ON_WELL))
        .map(|(_, (well, spot))| Step { does: FREE, room: well.room, at: spot.at })
        .collect()
}

/// Rooms where nobody of this side has been, so that nobody knows whether there is ore.
fn unseen(world: &World, side: u32) -> Vec<Step> {
    let Some(team) = team_of(world, side) else { return Vec::new() };
    let rooms = map::ROOMS.iter().zip(1..).filter(|(_, number)| team.seen & 1 << number == 0);
    rooms
        .map(|(room, number)| {
            let at = DVec3::new(f64::from(room.well[0]), 0.0, f64::from(room.well[1]));
            Step { does: LOOK, room: number, at }
        })
        .collect()
}

/// Whose a well is: `own`, `foe` or `free`, as far as this side knows.
pub fn holds(world: &World, side: u32, well: DVec3) -> &'static str {
    let on = world.view::<(&Building, &Spot)>().find(|(_, (_, spot))| spot.at.distance(well) < ON_WELL);
    on.map_or("free", |(who, _)| if side_of(world, who) == side { "own" } else { "foe" })
}
