//! What bots do together. An overseer chooses a play for its side: to bring a builder to a well, to hold, to lure and strike
//! elsewhere, to come from two sides, to lie in wait. Squads carry it out: they meet, wait for each other and go at the same
//! moment. Whatever a person asks for comes first. Most follow most of the time, and a few go their own way.

use crate::{people, sight, team};
use das_combat::Side;
use das_entity::{Entity, World};
use das_math::{DVec3, Random, Vec3};
use das_place::Spot;
use lowlight_shared::{
    BROOD, Building, Match, PHRASES, Player, Sent, WARDENS, enemy,
    failure::{self, Power},
    kinds,
    welds::{blast, may_cut},
};
use std::collections::BTreeMap;

use crate::bots::Bot;

/// How many go together.
const SQUAD: usize = 3;
/// Ticks that a play lasts at the least and at the most, and how long squads wait for the last ones at a meeting point.
const LASTS: [u32; 2] = [60 * 40, 60 * 80];
const GATHERS: u32 = 60 * 20;
/// Those who strike wait so many ticks longer than those who lure.
const LURES: u32 = 60 * 9;
/// Somebody is at a meeting point when so many metres away.
const MET: f64 = 9.0;
/// Seconds in which nobody attacks unless they meet.
pub const QUIET: u32 = 240;
/// With this many wells, and more than the enemy, a side goes for the last blow.
const STRONG: usize = 4;
/// Minutes before which nobody does so, and after which any lead is enough.
const EARLY: u32 = 13;
const LATE: u32 = 16;
/// Ticks at the start of a match in which even the brood stays at home.
const CALM: u32 = 60 * 40;
/// One in so many goes its own way.
const LONERS: f32 = 0.2;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Task {
    pub to: DVec3,
    pub why: &'static str,
    /// Keeps still there, and lets nobody know.
    pub hides: bool,
    /// Goes together with the others of this squad. 0 for alone.
    pub squad: u32,
}

/// What a side does now.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum Play {
    /// Nothing yet.
    #[default]
    None,
    /// All around whoever builds at the next well.
    Escort,
    /// Two squads stand where the enemy comes from.
    Hold,
    /// Everybody at one place, at one moment.
    Strike,
    /// One squad is loud at one place, and then the others strike at another.
    Feint,
    /// Two squads come from two sides at the same moment.
    Pincer,
    /// Hidden where the enemy has to pass.
    Ambush,
    /// One squad looks for where the other side lives, and the others keep what they have.
    Scout,
    /// Wardens cut the blast door open, and the others keep the brood away from them.
    Breach,
}

impl Play {
    const ALL: [Self; 8] = [
        Self::Escort,
        Self::Hold,
        Self::Strike,
        Self::Feint,
        Self::Pincer,
        Self::Ambush,
        Self::Scout,
        Self::Breach,
    ];

    fn of(number: u32) -> Self {
        Self::ALL.into_iter().find(|play| *play as u32 == number).unwrap_or(Self::None)
    }
}

das_entity::component! {
    /// What the overseer of a side wants from its bots, on the entity of its team.
    pub struct Plan {
        /// One of [`Play`].
        play: u32 = 0,
        from: u32 = 0,
        until: u32 = 0,
        /// When the squads go from where they meet. 0 while they wait.
        goes: u32 = 0,
        /// What it is about, and the other place of a play that has two.
        at: DVec3 = DVec3::ZERO,
        other: DVec3 = DVec3::ZERO,
        /// Where each of two squads meets.
        meets: DVec3 = DVec3::ZERO,
        meets_too: DVec3 = DVec3::ZERO,
        /// How many it had when it began.
        many: u32 = 0,
        /// How hard it was hit lately, less what it did to the enemy. It fades within a minute or so.
        pressed: f32 = 0.0,
    }

    /// Goes with somebody who asked for it.
    pub struct Follows {
        who: Entity = Entity::NONE,
        until: u32 = 0,
        spare: u32 = 0,
    }
}

/// Whether a side has what it takes to go for the enemy's core or heart.
pub fn is_strong(world: &World, side: u32) -> bool {
    let wells = |side| team(world, side).map_or(0, |(_, team)| team.wells as usize);
    let (own, theirs) = (wells(side), wells(enemy(side)));
    let after =
        |minutes: u32| world.view::<&Match>().any(|(_, game)| world.tick > game.since + minutes * 3600);
    own > theirs && (own >= STRONG && after(EARLY) || after(LATE))
        || world.view::<&Match>().any(|(_, game)| world.tick > game.wears_from)
}

/// Whether the sides are still building up, and nobody looks for a fight.
pub fn is_quiet(world: &World) -> bool {
    world.view::<&Match>().any(|(_, game)| world.tick < game.since + QUIET * 60)
}

/// How likely this one is to do what it is told, from 0.6 to 0.95. The same for as long as it is here.
fn obeys(who: Entity) -> f32 {
    Random::for_each_of(71, 0, who.to_bits()).between(0.6, 0.95)
}

fn is_loner(who: Entity) -> bool {
    Random::for_each_of(72, 0, who.to_bits()).chance(LONERS)
}

/// How bold somebody is, from 0 to 1. Bold ones stay longer in a fight and go further for one.
pub fn boldness(who: Entity) -> f32 {
    Random::for_each_of(75, 0, who.to_bits()).between(0.0, 1.0)
}

struct Known {
    kind: u32,
    side: u32,
    at: DVec3,
}

struct Station {
    buildings: Vec<Known>,
    free: Vec<DVec3>,
    wells: Vec<DVec3>,
    /// A point in each room that nobody has looked into.
    unseen: Vec<DVec3>,
}

impl Station {
    /// As a side knows it: what is its own, and what it has seen.
    fn of(world: &World, side: u32) -> Self {
        let all = world.view::<(&Building, &Spot, &Side)>();
        let all = all.filter(|(who, (building, _, of))| {
            let known = of.number == side || sight::is_noted(world, side, *who);
            building.kind != kinds::POWER && building.done > 0.0 && known
        });
        let known = all.map(|(_, (it, spot, side))| Known { kind: it.kind, side: side.number, at: spot.at });
        let buildings: Vec<Known> = known.collect();
        let wells = sight::wells(world, side);
        let used = |well: &DVec3| buildings.iter().any(|building| building.at.distance(*well) < 1.0);
        let free = wells.iter().copied().filter(|well| !used(well)).collect();
        Self { buildings, free, wells, unseen: sight::unseen(world, side) }
    }

    fn of_side(&self, side: u32) -> impl Iterator<Item = &Known> {
        self.buildings.iter().filter(move |it| it.side == side)
    }
}

fn near(a: DVec3, b: DVec3) -> f64 {
    let apart = a - b;
    apart.x.hypot(apart.z)
}

/// Those of a side who go together, in the order of their squads, and those who go alone.
fn people_of(world: &World, side: u32) -> (Vec<Entity>, Vec<Entity>) {
    let all = world.view::<(&Bot, &Player, &Side)>().filter(|(_, (_, _, of))| of.number == side);
    let mut all: Vec<Entity> = all.map(|(who, _)| who).collect();
    all.sort();
    all.into_iter().partition(|who| !is_loner(*who))
}

/// How a side thinks that it goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mood {
    /// It loses more than it takes, so it holds on to what it has.
    Crushed,
    Even,
    /// The enemy gives way, so it goes after them.
    Winning,
}

pub fn mood(world: &World, side: u32) -> Mood {
    let (Some((own, ours)), Some((_, theirs))) = (team(world, side), team(world, enemy(side))) else {
        return Mood::Even;
    };
    let behind = (theirs.wells as f32 - ours.wells as f32) * 0.5;
    match behind + world.get_or_default::<Plan>(own).pressed {
        bad if bad > 2.0 => Mood::Crushed,
        bad if bad < -2.0 => Mood::Winning,
        _ => Mood::Even,
    }
}

/// Somebody or something of this side fell.
pub fn mourn(world: &mut World, side: u32, building: bool) {
    let weight = if building { 1.0 } else { 0.2 };
    for (of, weight) in [(side, weight), (enemy(side), -weight)] {
        if let Some((entity, _)) = team(world, of) {
            let mut plan = world.get_or_default::<Plan>(entity);
            plan.pressed = (plan.pressed + weight).clamp(-4.0, 4.0);
            world.insert(entity, plan);
        }
    }
}

/// Chooses what a side does next, and tells it. For an overseer that nobody plays.
pub fn lead(world: &mut World, side: u32) {
    let Some((entity, _)) = team(world, side) else { return };
    let mut plan = world.get_or_default::<Plan>(entity);
    // Every one and a half seconds. Half of it is gone after 45 seconds.
    plan.pressed *= 0.977;
    world.insert(entity, plan);
    let (all, _) = people_of(world, side);
    let alive = all.iter().filter(|who| world.has::<das_combat::Health>(**who)).count() as u32;
    let now = Play::of(plan.play);
    let strikes = matches!(now, Play::Strike | Play::Feint | Play::Pincer);
    if plan.play != 0 && plan.goes == 0 && strikes {
        // They go when everybody is there, or when they have waited long enough.
        let there = |at: DVec3| {
            let at_it = |who: &&Entity| world.get::<Spot>(**who).is_some_and(|spot| near(spot.at, at) < MET);
            all.iter().filter(at_it).count() as u32
        };
        let met = there(plan.meets) + if plan.meets == plan.meets_too { 0 } else { there(plan.meets_too) };
        if met >= alive.max(1) || world.tick > plan.from + GATHERS {
            plan.goes = world.tick;
            world.insert(entity, plan);
            tell(world, &all, "attack", Some(plan.at));
        }
        return;
    }
    let station = Station::of(world, side);
    let found = sight::foe_home(world, side).is_some_and(|(_, sure)| sure);
    let stands = |at: DVec3| station.buildings.iter().any(|it| it.side != side && near(it.at, at) < 1.5);
    let done = match now {
        Play::None => true,
        Play::Escort => {
            // Built, or there was no ore after all.
            let is_goal = |at: &DVec3| near(*at, plan.at) < 1.5;
            let built = station.of_side(side).any(|it| is_goal(&it.at)) && world.tick > plan.from + 1200;
            built || !station.wells.iter().chain(&station.unseen).any(is_goal)
        }
        Play::Strike | Play::Feint | Play::Pincer => !stands(plan.at),
        Play::Hold | Play::Ambush => false,
        // Found, or seen to be empty: then it is another place that they look at next.
        Play::Scout => found || sight::foe_home(world, side).is_none_or(|(at, _)| near(at, plan.at) > 1.0),
        Play::Breach => blast(world).is_none(),
    };
    // A squad that has lost most of its people is no squad any more.
    let beaten = strikes && plan.many >= 3 && alive * 3 <= plan.many;
    if !done && !beaten && world.tick < plan.until {
        return;
    }
    if beaten {
        tell(world, &all, "back", None);
    }
    let Some(new) = choose(world, side, now, beaten, &station, alive) else { return };
    world.insert(entity, Plan { pressed: plan.pressed, ..new });
    let what = match Play::of(new.play) {
        Play::Escort => "build",
        Play::Hold => "hold",
        Play::Ambush => "ambush",
        Play::Scout => "scout",
        Play::Breach => "attack",
        Play::Feint => "lure",
        Play::Strike | Play::Pincer => "wait",
        Play::None => return,
    };
    let at = match Play::of(new.play) {
        Play::Strike | Play::Pincer => new.meets,
        Play::Feint => new.other,
        _ => new.at,
    };
    tell(world, &all, what, Some(at));
}

/// The first of them who lives says it, so that everybody near knows what comes, also people.
fn tell(world: &mut World, all: &[Entity], what: &str, at: Option<DVec3>) {
    let speaker = all.iter().copied().find(|who| world.has::<das_combat::Health>(*who));
    if let (Some(speaker), Ok(number)) = (speaker, PHRASES.number(what)) {
        crate::orders::tell(world, speaker, number, at, 0);
    }
}

fn choose(
    world: &World,
    side: u32,
    before: Play,
    beaten: bool,
    station: &Station,
    alive: u32,
) -> Option<Plan> {
    let home = people::home(world, side, None)?;
    let (foe_home, found) = sight::foe_home(world, side)?;
    let game = world.view::<&Match>().next().map(|(_, game)| *game).unwrap_or_default();
    let mut random = Random::for_each_of(74 + u64::from(side), u64::from(world.tick), 0);
    let own: Vec<DVec3> = station.of_side(side).map(|it| it.at).collect();
    let near_own = |at: DVec3| own.iter().map(|own| near(*own, at)).fold(f64::MAX, f64::min);
    let quiet = is_quiet(world);
    let mood = mood(world, side);
    let strong = is_strong(world, side);
    // Free wells, those nearer to their own home first. In the beginning each side keeps to its own half.
    let more = if quiet { -4.0 } else { 15.0 };
    // Where nobody has looked yet there may be ore as well.
    let mut free = station.free.clone();
    free.retain(|at| near(*at, home) < near(*at, foe_home) + more);
    if free.is_empty() {
        free.extend(station.unseen.iter().filter(|at| near(**at, home) < near(**at, foe_home) + more));
    }
    free.sort_by(|a, b| near(*a, home).total_cmp(&near(*b, home)));
    // What the enemy has, the easiest first: near what we hold, and a little by chance.
    let is_home = |kind: u32| matches!(kind, kinds::CORE | kinds::HEART);
    let mut targets: Vec<(f64, DVec3)> = station
        .of_side(enemy(side))
        .filter(|it| strong || !is_home(it.kind))
        .map(|it| {
            let worth = if strong && is_home(it.kind) { 45.0 } else { 0.0 };
            (near_own(it.at) - worth + f64::from(random.between(0.0, 30.0)), it.at)
        })
        .collect();
    targets.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut fronts = own.clone();
    fronts.sort_by(|a, b| near(*a, foe_home).total_cmp(&near(*b, foe_home)));
    let may_attack = !quiet && alive >= 3 && !beaten && !targets.is_empty();
    let dark = failure::power(&game, world.tick) == Power::Gone;
    let worth = |play: Play| {
        let worth = match play {
            Play::None => 0.0,
            Play::Escort if free.is_empty() => 0.0,
            Play::Escort => {
                if quiet {
                    3.0
                } else {
                    1.6
                }
            }
            Play::Hold => {
                if beaten {
                    3.0
                } else if side == WARDENS {
                    1.2
                } else {
                    0.5
                }
            }
            Play::Ambush => match (side, quiet) {
                // Nobody meets anybody in the first moments.
                (BROOD, true) if world.tick < game.since + CALM => 0.0,
                (BROOD, true) => 4.0,
                (BROOD, false) => 1.6,
                _ => 0.0,
            },
            // Who does not know where the others live plans in the dark. The longer it takes, the more it matters.
            Play::Scout if !found && world.tick > game.since + CALM => {
                if strong {
                    6.0
                } else {
                    2.2
                }
            }
            Play::Breach
                if side == WARDENS
                    && !beaten
                    && alive >= 3
                    && blast(world).is_some()
                    && may_cut(world, side) =>
            {
                4.0
            }
            Play::Strike if may_attack => {
                if strong {
                    4.0
                } else {
                    1.2
                }
            }
            Play::Feint if may_attack && targets.len() > 1 => 1.5,
            Play::Pincer if may_attack => 1.6,
            _ => 0.0,
        };
        // Never the same twice in a row, as far as there is a choice, and the dark is a gift for the brood.
        let again = if play == before { 0.15 } else { 1.0 };
        let gift =
            if dark && side == BROOD && matches!(play, Play::Strike | Play::Pincer) { 3.0 } else { 1.0 };
        let fits = match (mood, play) {
            (Mood::Crushed, Play::Hold) => 4.0,
            // One hard blow at a place where they do not expect it can turn a match.
            (Mood::Crushed, Play::Feint) => 1.0,
            (Mood::Crushed, Play::Strike | Play::Pincer | Play::Breach) => 0.3,
            (Mood::Winning, Play::Strike | Play::Pincer | Play::Breach) => 2.0,
            (Mood::Winning, Play::Hold) => 0.3,
            _ => 1.0,
        };
        worth * again * gift * fits
    };
    let all = Play::ALL.map(|play| (play, worth(play)));
    let sum: f32 = all.iter().map(|(_, worth)| worth).sum();
    let mut left = random.between(0.0, sum);
    let play = all.iter().find(|(_, worth)| {
        left -= worth;
        left <= 0.0 && *worth > 0.0
    });
    let play = play.map_or(Play::Hold, |(play, _)| *play);
    let mut plan = Plan {
        play: play as u32,
        from: world.tick,
        until: world.tick + LASTS[0] + random.below(LASTS[1] - LASTS[0]),
        many: alive,
        ..Plan::default()
    };
    // Whatever a side holds is a place to meet, and so is a well on the way that nobody has.
    let meet = |at: DVec3, not: Option<DVec3>| {
        let places = own.iter().chain(&station.free).copied();
        let mut fit: Vec<(f64, DVec3)> = places
            .filter(|place| (12.0..60.0).contains(&near(*place, at)))
            .map(|place| {
                let apart = not.map_or(0.0, |not| {
                    // From another side: the angle between both ways in.
                    let (a, b) = ((place - at).narrow(), (not - at).narrow());
                    let (a, b) = (Vec3::new(a.x, 0.0, a.z), Vec3::new(b.x, 0.0, b.z));
                    f64::from(a.direction_or(Vec3::X).dot(b.direction_or(Vec3::X))) * 40.0
                });
                (near(place, at) + near(place, home) * 0.3 + apart, place)
            })
            .collect();
        fit.sort_by(|a, b| a.0.total_cmp(&b.0));
        fit.first().map_or(home, |(_, place)| *place)
    };
    match play {
        Play::None => return None,
        Play::Escort => {
            plan.at = *free.first()?;
            // The other squad stands between it and the enemy.
            plan.other = plan.at + (foe_home - plan.at) * (9.0 / near(foe_home, plan.at).max(9.0));
        }
        Play::Hold => {
            plan.at = *fronts.first()?;
            plan.other = *fronts.iter().find(|at| near(**at, plan.at) > 12.0).unwrap_or(&plan.at);
        }
        Play::Ambush => {
            // Where they want to build next, or else in front of what they have.
            let mut theirs = station.free.clone();
            theirs.sort_by(|a, b| near(*a, foe_home).total_cmp(&near(*b, foe_home)));
            let pick = random.below(2) as usize;
            plan.at = theirs.get(pick).or(theirs.first()).copied().or(targets.first().map(|it| it.1))?;
            plan.other = *theirs.get(1 - pick).unwrap_or(&plan.at);
        }
        Play::Scout => {
            plan.at = foe_home;
            plan.other = *fronts.first()?;
        }
        Play::Breach => {
            let (_, _, door) = blast(world)?;
            // On the side of the ring, not of the brood.
            let way = (home - door.at) * (1.0 / near(home, door.at).max(1.0));
            plan.at = door.at + way * 2.6;
            plan.other = door.at + way * 9.0;
            // It takes a while, and what is cut stays cut.
            plan.until += LASTS[0];
        }
        Play::Strike => {
            plan.at = targets.first()?.1;
            (plan.meets, plan.meets_too) = (meet(plan.at, None), meet(plan.at, None));
        }
        Play::Feint => {
            plan.at = targets.first()?.1;
            plan.other = targets.iter().map(|it| it.1).find(|at| near(*at, plan.at) > 15.0)?;
            (plan.meets, plan.meets_too) = (meet(plan.at, None), meet(plan.other, None));
        }
        Play::Pincer => {
            plan.at = targets.first()?.1;
            plan.meets = meet(plan.at, None);
            plan.meets_too = meet(plan.at, Some(plan.meets));
        }
    }
    Some(plan)
}

/// What a squad has to do in a play.
fn part_of(plan: &Plan, squad: usize, tick: u32) -> Option<Task> {
    let task = |to, why, hides| Some(Task { to, why, hides, squad: squad as u32 + 1 });
    let second = squad % 2 == 1;
    let place = if second { plan.other } else { plan.at };
    let meets = if second { plan.meets_too } else { plan.meets };
    let went = plan.goes > 0;
    match Play::of(plan.play) {
        Play::None => None,
        Play::Escort if second => task(place, "stands between the enemy and those who build", false),
        Play::Escort => task(place, "goes with those who build at the next well", false),
        Play::Hold => task(place, "holds a place that the enemy has to pass", false),
        Play::Scout if second => task(place, "holds a place that the enemy has to pass", false),
        Play::Scout => task(place, "looks for where the enemy lives", false),
        Play::Breach if second => task(place, "keeps the brood away from those who cut", false),
        Play::Breach => task(place, "cuts the blast door open", false),
        Play::Ambush => task(place, "lies in wait where the enemy wants to go", true),
        Play::Feint if second && went => task(plan.other, "lures the enemy away from the others", false),
        Play::Feint if went && tick > plan.goes + LURES => {
            task(plan.at, "strikes while the enemy looks elsewhere", false)
        }
        Play::Strike | Play::Pincer if went => {
            task(plan.at, "attacks at the same moment as the others", false)
        }
        Play::Feint => task(meets, "waits for the moment to strike", true),
        Play::Strike | Play::Pincer => task(meets, "waits for the others before they attack", false),
    }
}

/// What each bot has to do now. Whoever is not in it goes its own way.
pub fn tasks(world: &World) -> BTreeMap<Entity, Task> {
    let game = world.view::<&Match>().next().map(|(_, game)| *game).unwrap_or_default();
    let dark = failure::power(&game, world.tick) == Power::Gone;
    let mut tasks = BTreeMap::new();
    for side in [WARDENS, BROOD] {
        let station = Station::of(world, side);
        let Some((entity, team)) = team(world, side) else { continue };
        let plan = world.get_or_default::<Plan>(entity);
        let called = (team.calls_until > world.tick).then_some((team.rally, team.calls_until));
        let (squads, loners) = people_of(world, side);
        let mut give = |who: Entity, own: Option<Task>| {
            let alone = |to, why| Task { to, why, hides: false, squad: 0 };
            // Whom somebody asked in person, whom the overseer sent, and then whom it calls. Each decides once for each call.
            let follows = world.get::<Follows>(who).filter(|it| it.until > world.tick);
            let follows = follows.and_then(|it| world.get::<Spot>(it.who));
            let sent = world.get::<Sent>(who).filter(|sent| sent.until > world.tick);
            let heeds =
                |until: u32| Random::for_each_of(73, u64::from(until), who.to_bits()).chance(obeys(who));
            let told = follows
                .map(|spot| alone(spot.at, "goes with somebody who asked for it"))
                .or(sent.map(|sent| alone(sent.to, "goes where it was sent")))
                .or(called
                    .filter(|(_, until)| heeds(*until))
                    .map(|(to, _)| alone(to, "goes where the overseer calls")));
            if let Some(task) = told.or(own) {
                tasks.insert(who, task);
            }
        };
        for (number, squad) in squads.chunks(SQUAD).enumerate() {
            // The first squad of each side fights for the reactor.
            let task = if dark && number == 0 {
                let why = if side == WARDENS {
                    "starts the reactor again"
                } else {
                    "keeps wardens from the reactor"
                };
                Some(Task { to: failure::PANEL, why, hides: false, squad: 1 })
            } else {
                part_of(&plan, number, world.tick)
            };
            squad.iter().for_each(|who| give(*who, task));
        }
        for who in loners {
            // They look around at wells, never for long at the same one.
            let slice = (world.tick + who.to_bits() as u32 * 611) / (60 * 35);
            let mut random = Random::for_each_of(76, u64::from(slice), who.to_bits());
            let home = people::home(world, side, None).unwrap_or_default();
            // Half of the time they look into rooms where nobody has been.
            let new = !station.unseen.is_empty() && random.chance(0.6);
            let mut wells = if new { station.unseen.clone() } else { station.wells.clone() };
            wells.sort_by(|a, b| near(*a, home).total_cmp(&near(*b, home)));
            if is_quiet(world) {
                wells.truncate(if side == BROOD { 7 } else { 3 });
            }
            let at = wells.get(random.below(wells.len().max(1) as u32) as usize);
            // Nobody comes by in the first moments, so they look around and do not hide.
            let hides = side == BROOD && world.tick > game.since + CALM * 2 && random.chance(0.5);
            give(
                who,
                at.map(|to| Task { to: *to, why: "goes its own way, to look at a well", hides, squad: 0 }),
            );
        }
    }
    tasks
}

/// Those who should wait for the rest of their squad, because they are far ahead of them.
pub fn ahead(world: &World, tasks: &BTreeMap<Entity, Task>) -> Vec<Entity> {
    let mut squads = BTreeMap::<(u32, u32), Vec<(Entity, DVec3, f64)>>::new();
    for (who, task) in tasks.iter().filter(|(_, task)| task.squad > 0) {
        if let (Some(spot), true) = (world.get::<Spot>(*who), world.has::<das_combat::Health>(*who)) {
            let all = squads.entry((crate::side_of(world, *who), task.squad)).or_default();
            all.push((*who, spot.at, near(spot.at, task.to)));
        }
    }
    let mut out = Vec::new();
    for all in squads.values() {
        for (who, at, left) in all {
            // Whoever is very far behind has just come back to life. Nobody waits for them.
            let behind = all
                .iter()
                .any(|(_, other, more)| more - left > 8.0 && (8.0..26.0).contains(&near(*at, *other)));
            if behind && *left > 6.0 {
                out.push(*who);
            }
        }
    }
    out.sort();
    out
}

/// A person called for something. Those who are near and free come.
pub fn hear(world: &mut World, caller: Entity, what: &str, at: Option<DVec3>) {
    let Some(from) = world.get::<Spot>(caller).map(|spot| spot.at) else { return };
    let side = crate::side_of(world, caller);
    let (to, many, seconds) = match (what, at) {
        ("help" | "follow", _) => (from, 3, 30),
        ("here" | "enemy" | "attack", Some(at)) => (at, 3, 20),
        ("hold" | "ambush" | "wait", Some(at)) => (at, 3, 45),
        ("build", Some(at)) => (at, 2, 40),
        _ => return,
    };
    let all = world.view::<(&Bot, &Spot, &das_combat::Health, &Side)>();
    let mut near_ones: Vec<(f64, Entity)> = all
        .filter(|(_, (.., of))| of.number == side)
        .map(|(who, (_, spot, ..))| (near(spot.at, from), who))
        .filter(|(far, _)| *far < 45.0)
        .collect();
    near_ones.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    let until = world.tick + seconds * 60;
    let mut first = true;
    for (_, who) in near_ones.into_iter().take(many) {
        // Now and then somebody has other plans.
        if !Random::for_each_of(77, u64::from(world.tick), who.to_bits()).chance(obeys(who).max(0.8)) {
            continue;
        }
        if matches!(what, "follow" | "help") {
            world.insert(who, Follows { who: caller, until, ..Follows::default() });
        } else {
            world.insert(who, Sent { to, until, spare: 0 });
        }
        if std::mem::take(&mut first) {
            answer(world, who);
        }
    }
}

/// Says that it comes.
pub fn answer(world: &mut World, who: Entity) {
    if let Ok(number) = PHRASES.number("onway") {
        crate::orders::tell(world, who, number, None, 0);
    }
}
