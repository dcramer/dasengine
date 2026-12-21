//! Bots. They walk, look and fire through the same inputs as players, and know only what their side knows.

use crate::{
    builds,
    orders::CALL,
    people, settings,
    squads::{self, Mood},
    team,
};
use das_combat::{Arms, Health, Side, weapon};
use das_dark::{BEAM, DARK, Lights};
use das_entity::{Entity, World, ask_all, component};
use das_game::Game;
use das_math::{DVec3, Random, Vec3};
use das_movement::{Legs, Walker, Wish, eyes};
use das_paths::{follow, go, look_at, stop};
use das_physics::{Collider, Space, What, layer};
use das_place::Spot;
use lowlight_shared::{
    BROOD, Building, Input, Lowlight, Order, PHRASES, Player, Sent, Team, WARDENS, button, enemy,
    helps::{self, Does},
    kinds, map, order, side_of,
    studies::{self, Gives},
    welds,
};

use std::collections::BTreeMap;

/// Each thinks every this many ticks. What it does in between follows from what it thought.
const THINKS: u32 = 15;
/// How fast a bot can turn, in radians a second.
const TURNS: f32 = 5.0;
/// How many bots work on the same building.
const BUILDERS: usize = 2;
/// How far from where it wants to be a bot looks for a fight, in metres.
const LEASH: f32 = 24.0;

component! {
    pub struct Bot {
        /// Who it fights.
        foe: Entity = Entity::NONE,
        /// The building it works on.
        job: Entity = Entity::NONE,
        /// Where it wants to be when it has nothing better to do.
        errand: DVec3 = DVec3::ZERO,
        /// Until when.
        errand_until: u32 = 0,
        /// When it was last hurt, and by whom.
        hurt_at: u32 = 0,
        hurt_by: Entity = Entity::NONE,
        /// How far off it aims, in parts of the distance.
        off: Vec3 = Vec3::ZERO,
        /// Which way it dodges.
        dodge: f32 = 1.0,
        /// When it first saw who it fights.
        foe_since: u32 = 0,
        /// When it last asked its side for help.
        asked_at: u32 = 0,
        /// Wants its flashlight on, because it is dark where it goes.
        lamp: bool = false,
        /// Waits for its squad, which is behind.
        waits: bool = false,
        /// Keeps still where it is, and strikes when somebody is near.
        hides: bool = false,
        spare_b: u8 = 0,
        /// When it goes on to the next end of its beat.
        stroll_at: u32 = 0,
        /// The end of its beat that it goes to while it has nothing to do but be there.
        stroll: DVec3 = DVec3::ZERO,
    }
}

/// How far somebody who has a place to be goes from it, to a free spot, and at most, to a door.
const STROLL: f32 = 9.0;
const BEAT: f64 = 17.0;

/// What something is called in the reasons for `cargo das look why`.
fn called(world: &World, who: Entity) -> String {
    let building =
        world.get::<Building>(who).and_then(|building| kinds::plan(building.kind)).map(|plan| plan.name);
    let name = building.or_else(|| world.get::<Player>(who).map(|player| kinds::body(player.kind).name));
    format!("{} {who}", name.unwrap_or("something"))
}

/// Whoever lies in wait leaps at what is nearer than this, in metres.
const POUNCES: f64 = 10.0;

fn near(a: DVec3, b: DVec3) -> f64 {
    let apart = a - b;
    apart.x.hypot(apart.z)
}

/// How near a welded door has to be for the brood to tear at it, in metres.
const TEARS: f64 = 9.0;

/// A bot asks for help again after so many ticks.
const ASKS: u32 = 1800;

/// Someone is hurt, and turns round to see who did it.
pub fn notice(world: &mut World, who: Entity, by: Entity) {
    let tick = world.tick;
    if world.has::<Player>(who) {
        world.insert(who, crate::people::Fought { tick });
    }
    if let Some(mut bot) = world.get_mut::<Bot>(who) {
        (bot.hurt_at, bot.hurt_by) = (tick, by);
    }
}

/// Whoever was just hurt badly asks their side for help.
fn ask(world: &World, who: Entity, bot: &mut Bot) -> Option<Order> {
    let health = world.get::<Health>(who)?;
    let just = bot.hurt_at > 0 && world.tick < bot.hurt_at + 60;
    if !just || health.now > health.most * 0.35 || world.tick < bot.asked_at + ASKS {
        return None;
    }
    bot.asked_at = world.tick;
    let order = order::CALL + PHRASES.number("help").ok()?;
    Some(Order { player: who, order, target: Entity::NONE, point: DVec3::ZERO })
}

fn middle(world: &World, who: Entity) -> Option<DVec3> {
    let (spot, collider) = (world.get::<Spot>(who)?, world.get::<Collider>(who)?);
    Some(spot.at + spot.turn.turn(collider.middle).wide())
}

/// How far a weapon is of use, in metres.
fn useful(world: &World, who: Entity) -> f32 {
    let arms = world.get_or_default::<Arms>(who);
    weapon(world, arms.in_hand()).map_or(1.0, |weapon| weapon.range.min(28.0))
}

pub fn act(world: &mut World, seconds: f32) {
    let inputs = inputs(world, seconds);
    Lowlight::act_all(world, &inputs, seconds);
}

/// What every bot wants to do in this tick, as if it held a mouse and a keyboard.
pub fn inputs(world: &mut World, seconds: f32) -> Vec<(Entity, Input)> {
    let bots: Vec<_> = world.view::<(&Bot, &Walker)>().map(|(who, _)| who).collect();
    let space = world.derived::<Space>();
    let due = |who: &&Entity| (world.tick + who.to_bits() as u32).is_multiple_of(THINKS);
    let thinkers: Vec<Entity> = bots.iter().filter(due).copied().collect();
    if !thinkers.is_empty() {
        let news = News::of(world);
        // They only look at the world, so they can all think at the same time.
        let thoughts = ask_all(&thinkers, |who| think(world, &space, &news, *who));
        for (who, (bot, order)) in thinkers.iter().zip(thoughts).filter_map(|(who, all)| Some((who, all?))) {
            world.insert(*who, bot);
            order.into_iter().for_each(|order| world.tell(order));
        }
    }
    das_paths::plan(world);
    bots.into_iter().map(|who| (who, decide(world, &space, who, seconds))).collect()
}

/// An enemy that somebody's side knows about.
struct Foe {
    who: Entity,
    /// The side that looks for it.
    wanted_by: u32,
    at: DVec3,
    is_building: bool,
    /// A core or a heart.
    is_home: bool,
}

/// What every bot wants to know, worked out once for all of them.
struct News {
    foes: Vec<Foe>,
    /// Whether each side goes for the last blow yet, and whether both still build up.
    strong: [bool; 2],
    quiet: bool,
    /// How many work on each building.
    busy: BTreeMap<Entity, usize>,
    lights: Lights,
    /// Where each flashlight that is on is, and which way it shines.
    beams: Vec<(DVec3, Vec3)>,
    /// What each does with its squad, and who of them is too far ahead.
    tasks: BTreeMap<Entity, squads::Task>,
    ahead: Vec<Entity>,
}

impl News {
    fn of(world: &World) -> Self {
        let mut foes = Vec::new();
        for (who, (_, side)) in world.view::<(&Health, &Side)>() {
            let wanted_by = enemy(side.number);
            let building = world.get::<Building>(who);
            if das_sight::has_seen(world, wanted_by, who)
                && building.is_none_or(|building| building.done > 0.0)
                && let Some(at) = middle(world, who)
            {
                let is_home = building.is_some_and(|it| matches!(it.kind, kinds::CORE | kinds::HEART));
                foes.push(Foe { who, wanted_by, at, is_building: building.is_some(), is_home });
            }
        }
        let mut busy = BTreeMap::new();
        for (_, bot) in world.view::<&Bot>().filter(|(_, bot)| !bot.job.is_none()) {
            *busy.entry(bot.job).or_default() += 1;
        }
        let people = world.view::<(&Player, &Spot, &Walker, &Legs)>().filter(|(_, (player, ..))| player.lamp);
        let beams = people.map(|(_, (_, spot, walker, legs))| {
            let eye = eyes(spot, walker, legs);
            (eye.at, eye.turn.forward())
        });
        let beams = beams.collect();
        let strong = [WARDENS, BROOD].map(|side| squads::is_strong(world, side));
        let quiet = squads::is_quiet(world);
        let tasks = squads::tasks(world);
        let ahead = squads::ahead(world, &tasks);
        Self { strong, quiet, foes, busy, lights: Lights::of(world), beams, tasks, ahead }
    }
}

/// Chooses a foe, a job and an errand, and maybe something to buy.
fn think(world: &World, space: &Space, news: &News, who: Entity) -> Option<(Bot, Option<Order>)> {
    let mut bot = *world.get::<Bot>(who)?;
    let spot = *world.get::<Spot>(who)?;
    let eye = eyes(&spot, world.get::<Walker>(who)?, world.get::<Legs>(who)?);
    let random = &mut Random::for_each_of(31, u64::from(world.tick), who.to_bits());
    let (tick, side) = (world.tick, side_of(world, who));
    let skill = settings(world).skill.clamp(0.0, 1.0);
    let ours = |other: Entity| side_of(world, other) == side;
    // The nearest enemy it sees. People count more than buildings.
    let mut foes: Vec<(f32, &Foe)> = Vec::new();
    let strong = news.strong[(side as usize - 1).min(1)];
    for foe in news.foes.iter().filter(|foe| foe.wanted_by == side) {
        let far = foe.at.distance(eye.at) as f32;
        let hurts = foe.who == bot.hurt_by && tick < bot.hurt_at + 180;
        // Nobody runs after an enemy across the whole station, and a core or a heart is for those who are ready for it.
        let bold = squads::boldness(who);
        let astray = f64::from(if news.quiet && side == WARDENS { 12.0 } else { LEASH * (0.6 + 0.8 * bold) });
        let away = far > 12.0 && !bot.errand.eq(&DVec3::ZERO) && foe.at.distance(bot.errand) > astray;
        if !hurts && (away || foe.is_home && !strong) {
            continue;
        }
        let mut worth = far + if foe.is_building { 14.0 } else { 0.0 };
        if foe.who == bot.foe {
            worth -= 4.0; // Changing its mind all the time would look silly.
        }
        if foe.who == bot.hurt_by && tick < bot.hurt_at + 180 {
            worth -= 6.0;
        }
        if far < 32.0 {
            foes.push((worth, foe));
        }
    }
    foes.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.who.cmp(&b.1.who)));
    // In the dark a warden only sees what is close or in the beam of a flashlight, whoever holds it. The brood smells
    // warm bodies.
    let shows = |foe: &Foe| {
        side == BROOD
            // What the brood grows glows a little.
            || foe.at.distance(eye.at) < if foe.is_building { 14.0 } else { 7.0 }
            || foe.who == bot.hurt_by && tick < bot.hurt_at + 120
            || news.lights.at(foe.at) > DARK
            || news.beams.iter().any(|(from, way)| BEAM.shows(*from, *way, foe.at))
    };
    let sees = |foe: &Foe| shows(foe) && sees(world, space, who, &eye, foe.at, foe.who);
    let foe = foes.iter().find(|(_, foe)| sees(foe)).map_or(Entity::NONE, |(_, foe)| foe.who);
    // A door that was welded shut is torn open by whoever of the brood comes to it.
    let foe = if foe == Entity::NONE && side == BROOD {
        crate::welds::nearest_leaf(world, spot.at, TEARS).unwrap_or(foe)
    } else {
        foe
    };
    // Light shows where it comes from, so it is on only where it is needed.
    let ahead = Vec3::new(eye.turn.forward().x, 0.0, eye.turn.forward().z).direction_or(Vec3::X) * 5.0;
    let light = news.lights.at(spot.at).min(news.lights.at(spot.at + ahead.wide()));
    bot.lamp = side == WARDENS && light < if bot.lamp { DARK * 2.5 } else { DARK };
    // Whoever lies in wait lets them come close, unless they have been found.
    let task = news.tasks.get(&who);
    bot.hides = task.is_some_and(|task| task.hides) && near(bot.errand, spot.at) < 9.0;
    let found = bot.hurt_at > 0 && tick < bot.hurt_at + 240;
    let foe = match middle(world, foe) {
        Some(at) if bot.hides && !found && at.distance(eye.at) > POUNCES => Entity::NONE,
        _ => foe,
    };
    bot.waits = news.ahead.binary_search(&who).is_ok();
    if bot.foe != foe {
        (bot.foe, bot.foe_since) = (foe, tick);
    }
    // The hand wanders, and never quite settles.
    let wobble = 0.012 + (1.0 - skill) * 0.07;
    let fresh =
        Vec3::new(random.between(-1.0, 1.0), random.between(-1.0, 1.0), random.between(-1.0, 1.0)) * wobble;
    bot.off = bot.off * 0.4 + fresh;
    if random.chance(0.3) {
        bot.dodge = [-1.0, 0.0, 1.0][random.below(3) as usize];
    }
    // Something to build or mend.
    let before = std::mem::replace(&mut bot.job, Entity::NONE);
    if side == WARDENS {
        let busy = |job: Entity| news.busy.get(&job).map_or(0, |count| count - usize::from(job == before));
        let rooms = pumped(world);
        let mut nearest = 45.0;
        for (building, (state, health, at)) in world.view::<(&Building, &Health, &Spot)>() {
            let broken = health.now < health.most * 0.7 || state.done < 1.0;
            // A dark room is only worth it with a pump in it.
            let wanted = state.kind != kinds::POWER || rooms[state.room as usize] || state.done > 0.0;
            let far = at.at.distance(spot.at);
            if broken && wanted && far < nearest && ours(building) && busy(building) < BUILDERS {
                (nearest, bot.job) = (far, building);
            }
        }
    }
    // The blast door is work like any other, for whoever was sent to it.
    let cuts = news.tasks.get(&who).filter(|task| task.why.starts_with("cuts"));
    if cuts.is_some_and(|task| near(task.to, spot.at) < 7.0)
        && bot.foe == Entity::NONE
        && let Some((door, ..)) = welds::blast(world)
    {
        let halves = das_doors::leaves(world, door);
        bot.job = halves.get(who.to_bits() as usize % halves.len().max(1)).copied().unwrap_or(bot.job);
    }
    let arrived = bot.errand.distance(spot.at) < 3.0;
    // Something is broken nearby, and nobody shoots at it. Some do not care.
    let mends = Random::for_each_of(33, 0, who.to_bits()).chance(0.6) && bot.foe == Entity::NONE;
    let broken = crate::mishaps::nearest(world, side, spot.at, 16.0).filter(|_| mends);
    if let Some(at) = broken {
        (bot.errand, bot.errand_until) = (at, tick + 60);
        world.note(who, "errand", || "mends what broke nearby".to_owned());
    } else if let Some(task) = news.tasks.get(&who) {
        (bot.errand, bot.errand_until) = (task.to, tick + 60);
        world.note(who, "errand", || task.why.to_owned());
    } else if bot.errand_until <= tick || arrived && random.chance(0.05) {
        bot.errand = errand(world, who, side, random);
        bot.errand_until = tick + 60 * (15 + random.below(20));
    }
    // Whoever has a place to be goes to and fro in it: to the doors, to look out, and between them. They stop for a moment at
    // each end.
    let there = near(bot.stroll, spot.at) < 1.6;
    let astray = near(bot.stroll, bot.errand) > BEAT;
    if astray || there && bot.stroll_at > tick + 60 * 4 {
        bot.stroll_at = tick + random.below(150);
    }
    if astray || bot.stroll_at <= tick {
        bot.stroll = beat(world, space, who, &eye, bot.errand, random);
        // Until it is there, or until it has tried for long enough.
        bot.stroll_at = tick + 60 * 12;
    }
    // Better bodies and guns, as soon as it can pay.
    let order = spend(world, who, side, bot.foe == Entity::NONE, random);
    let order = order.or_else(|| ask(world, who, &mut bot));
    Some((bot, order))
}

/// The next end of a beat around a place: a door to look out of, or a free spot.
fn beat(world: &World, space: &Space, who: Entity, eye: &Spot, around: DVec3, random: &mut Random) -> DVec3 {
    let doors = map::doorways().iter().map(|door| door.at.wide());
    let doors: Vec<DVec3> = doors.filter(|at| (4.0..BEAT - 2.0).contains(&near(*at, around))).collect();
    if random.chance(0.45)
        && let Some(door) = doors.get(random.below(doors.len().max(1) as u32) as usize)
    {
        // Two steps on this side of it, and not in everybody's way.
        let back = (around - *door).narrow().direction_or(Vec3::X);
        let aside = Vec3::new(-back.z, 0.0, back.x) * random.between(-1.2, 1.2);
        return *door + (back * 2.0 + aside).wide();
    }
    // The first free way of a few.
    for _ in 0..4 {
        let angle = random.between(0.0, std::f32::consts::TAU);
        let out = Vec3::new(das_math::cos(angle), 0.0, das_math::sin(angle)) * random.between(3.0, STROLL);
        let to = around + out.wide();
        let way = (DVec3::new(to.x, eye.at.y, to.z) - eye.at).narrow();
        if way.length() < 20.0 && space.is_clear(world, eye, way, What::layers(layer::SOLID), &[who]) {
            return to;
        }
    }
    around
}

/// Whether nothing solid is between a pair of eyes and a point of something else.
fn sees(world: &World, space: &Space, who: Entity, eye: &Spot, at: DVec3, other: Entity) -> bool {
    space.is_clear(
        world,
        eye,
        (at - eye.at).narrow(),
        What::layers(layer::SOLID | lowlight_shared::mishaps::STEAM),
        &[who, other],
    )
}

/// Rooms where a side of wardens has a pump.
fn pumped(world: &World) -> [bool; map::NUMBERS] {
    let mut rooms = [false; map::NUMBERS];
    rooms[team(world, WARDENS).map_or(1, |(_, team)| team.home) as usize] = true;
    for (_, building) in world.view::<&Building>() {
        rooms[building.room as usize] |= building.kind == kinds::PUMP;
    }
    rooms
}

fn sent(world: &World, who: Entity) -> Option<Sent> {
    world.get::<Sent>(who).copied().filter(|sent| sent.until > world.tick)
}

/// The nearest place that hands out rounds.
fn shelf(world: &World, side: u32, from: DVec3) -> Option<DVec3> {
    let all = world.view::<(&Building, &Spot)>().filter(|(who, (building, _))| {
        building.works && matches!(building.kind, kinds::SUPPLY | kinds::CORE) && side_of(world, *who) == side
    });
    all.map(|(_, (_, spot))| spot.at).min_by(|a, b| a.distance(from).total_cmp(&b.distance(from)))
}

/// Rounds in one magazine of the first weapon.
fn hand_0(world: &World, arms: &Arms) -> Option<u32> {
    weapon(world, arms.weapon_0).map(|weapon| weapon.rounds).filter(|rounds| *rounds > 0)
}

/// Somewhere useful to be: where the overseer calls, or something of the enemy's.
fn errand(world: &World, who: Entity, side: u32, random: &mut Random) -> DVec3 {
    let at = world.get_or_default::<Spot>(who).at;
    // Whoever goes alone looks around at wells, or lies in wait there, and leaves cores and hearts to the others.
    if random.chance(0.5) {
        let wells = crate::sight::wells(world, side);
        if let Some(well) = wells.get(random.below(wells.len().max(1) as u32) as usize) {
            world.note(who, "errand", || "goes its own way, to look at a well".to_owned());
            return *well;
        }
    }
    let strong = squads::is_strong(world, side);
    let mut goals = Vec::new();
    for (building, (state, spot)) in world.view::<(&Building, &Spot)>() {
        let home = matches!(state.kind, kinds::CORE | kinds::HEART);
        if side_of(world, building) == enemy(side) && state.done > 0.0 && (strong || !home) {
            // Near ones come up more often.
            let times = if spot.at.distance(at) < 45.0 { 3 } else { 1 };
            goals.extend(std::iter::repeat_n((building, spot.at), times));
        }
    }
    let pick = random.below(goals.len().max(1) as u32) as usize;
    let goal = goals.get(pick).copied();
    world.note(who, "errand", || match goal {
        Some((building, _)) => {
            format!("goes to destroy the {}, which it picked at random", self::called(world, building))
        }
        None => "stays where it is, because the enemy has no buildings".to_owned(),
    });
    goal.map_or(at, |(_, at)| at)
}

fn spend(world: &World, who: Entity, side: u32, calm: bool, random: &mut Random) -> Option<Order> {
    if !calm || !random.chance(0.1) {
        return None;
    }
    let player = world.get_or_default::<Player>(who);
    let ours = team(world, side)?.1;
    let may = |gives| ours.may_have(gives);
    let order = if side == BROOD {
        match player.kind {
            kinds::SKITTER if player.points > 60.0 && may(Gives::Body(kinds::BRUTE)) => 100 + kinds::BRUTE,
            kinds::SKITTER
                if player.points > 26.0 && may(Gives::Body(kinds::SPITTER)) && random.chance(0.12) =>
            {
                100 + kinds::SPITTER
            }
            _ => return None,
        }
    } else {
        match random.below(2) {
            0 if player.points > 25.0 && may(Gives::Arm(kinds::SHOTGUN)) => 200 + kinds::SHOTGUN,
            1 if player.points > 40.0 && may(Gives::Arm(kinds::LAUNCHER)) => 200 + kinds::LAUNCHER,
            _ => return None,
        }
    };
    Some(Order { player: who, order, target: Entity::NONE, point: DVec3::ZERO })
}

/// One tick's input, from what it thought last.
fn decide(world: &mut World, space: &Space, who: Entity, seconds: f32) -> Input {
    let (Some(bot), Some(spot), Some(legs), Some(walker), Some(arms), Some(health)) = (
        world.get::<Bot>(who).copied(),
        world.get::<Spot>(who).copied(),
        world.get::<Legs>(who).copied(),
        world.get::<Walker>(who).copied(),
        world.get::<Arms>(who).copied(),
        world.get::<Health>(who).copied(),
    ) else {
        return Input::default();
    };
    let side = side_of(world, who);
    let eye = eyes(&spot, &walker, &legs);
    let hand = weapon(world, arms.in_hand());
    let mut input = Input::default();
    // Careful ones look after themselves early, and bold ones hardly ever.
    let bold = squads::boldness(who);
    let hurt = health.now < health.most * (0.6 - 0.4 * bold);
    let foe = middle(world, bot.foe).filter(|_| world.has::<Health>(bot.foe));
    let job = middle(world, bot.job).filter(|_| foe.is_none());
    let mut wish;
    if let Some(at) = foe {
        let far = at.distance(eye.at) as f32;
        let reach = useful(world, who);
        let melee = reach < 6.0;
        let is_person = world.has::<Walker>(bot.foe);
        // A weapon that fits the distance.
        let (rounds, spare) = arms.rounds();
        let empty = hand.is_some_and(|hand| hand.rounds > 0) && rounds == 0;
        if side == WARDENS {
            let launcher = !is_person && arms.weapon_3 != 0 && arms.rounds_3 + arms.spare_3 > 0 && far > 7.0;
            input.choose = match arms.slot {
                0 if empty && far < 14.0 && arms.rounds_1 > 0 => 2,
                1 if rounds == 0 => 1,
                2 => 1,
                3 if !launcher || empty && spare == 0 => 1,
                0 if launcher => 4,
                _ => 0,
            };
        }
        let retreats = hurt && side == BROOD && is_person;
        let close_in = melee || far > reach * 0.6;
        world.note(who, "goal", || {
            let foe = called(world, bot.foe);
            if retreats {
                format!(
                    "runs home from the {foe}, because it has {:.0} of {:.0} health left",
                    health.now, health.most
                )
            } else {
                format!("fights the {foe}, the best enemy that it sees")
            }
        });
        if retreats {
            let home = people::home(world, side, Some(spot.at)).unwrap_or(spot.at);
            go(world, who, home, 4.0);
            wish = follow(world, who, seconds).unwrap_or_default();
        } else if melee && far < 9.0 && sees(world, space, who, &eye, at, bot.foe) {
            // Straight at it, with a little weaving.
            let way = spot.turn.inverse().turn((at - spot.at).narrow());
            let ahead = Vec3::new(way.x, 0.0, way.z).direction_or(-Vec3::Z);
            let weave = if far > 2.5 && is_person { bot.dodge * 0.8 } else { 0.0 };
            let stop = far < reach * 0.6 + 0.4;
            let push = if stop { 0.1 } else { 1.0 };
            wish = Wish {
                right: ahead.x * push - ahead.z * weave,
                ahead: -ahead.z * push - ahead.x * weave,
                run: true,
                ..Wish::default()
            };
        } else if close_in {
            let mut foot = world.get_or_default::<Spot>(bot.foe).at;
            // Not all from the front: some go round, so that nobody can watch everybody.
            let slice = u64::from(world.tick / 200);
            let mut random = Random::for_each_of(78, slice, who.to_bits());
            if melee && is_person && far > 11.0 && random.chance(0.55) {
                let way = (foot - spot.at).narrow().direction_or(Vec3::X);
                let aside = Vec3::new(-way.z, 0.0, way.x) * if random.chance(0.5) { 7.0 } else { -7.0 };
                let from = Spot { at: foot + DVec3::Y * 0.6, ..spot };
                if space.is_clear(world, &from, aside, What::layers(layer::SOLID), &[bot.foe, who]) {
                    foot += aside.wide();
                }
            }
            let wide = world.get_or_default::<Collider>(bot.foe).size.x / 2.0;
            go(world, who, foot, wide + if melee { 0.9 } else { reach * 0.5 });
            wish = follow(world, who, seconds).unwrap_or_default();
        } else {
            // In range: sideways, and back when it comes too close.
            let back = if far < 7.0 && is_person { -0.8 } else { 0.0 };
            wish = Wish { right: bot.dodge, ahead: back, ..Wish::default() };
        }
        // Nobody follows a moving target without falling behind.
        let skill = settings(world).skill.clamp(0.0, 1.0);
        let lag = 0.08 + (1.0 - skill) * 0.2;
        let moves = world.get_or_default::<Walker>(bot.foe).velocity - walker.velocity;
        let lag = if melee { 0.0 } else { lag };
        let aim = at + (bot.off * far - moves * lag).wide();
        let before = wish;
        look_at(&mut wish, &eye, &spot, &walker, aim, TURNS * seconds);
        if retreats {
            wish = before;
        }
        let way = (at - eye.at).narrow().direction_or(-Vec3::Z);
        let aligned = way.dot(eye.turn.forward()) > if far < 4.0 { 0.8 } else { 0.985 };
        let in_reach = far < reach + if melee { 0.9 } else { 0.0 };
        let reacts = world.tick >= bot.foe_since + 10 + ((1.0 - skill) * 30.0) as u32;
        let clear = aligned && in_reach && !retreats && reacts;
        world.note(who, "trigger", || {
            let why = match (retreats, reacts, in_reach, aligned) {
                (true, ..) => "does not fire: it runs",
                (_, false, ..) => "does not fire: it has only just seen it",
                (_, _, false, _) => "does not fire: too far away for this weapon",
                (.., false) => "does not fire: it does not aim at it yet",
                _ if arms.reloading > 0.0 => "does not fire: it reloads",
                _ => "fires",
            };
            why.to_owned()
        });
        // Not every weapon fires while it is held.
        let pulse = hand.is_none_or(|hand| hand.automatic) || !arms.held;
        if clear && pulse {
            input.buttons |= button::FIRE;
        }
        // Skitters and brutes leap at what is a little further off.
        let leaps = side == BROOD && matches!(arms.weapon_1, kinds::LEAP | kinds::CHARGE);
        if leaps && aligned && (3.5..9.5).contains(&far) && arms.energy > 60.0 && !arms.held && !retreats {
            input.buttons |= button::SECOND;
        } else if leaps && arms.slot != 0 {
            input.choose = 1;
        }
    } else if let Some(at) = job {
        input.choose = u32::from(arms.slot != 2) * 3;
        world.note(who, "goal", || {
            format!("builds or mends the {}, the nearest that needs it", called(world, bot.job))
        });
        let foot = world.get_or_default::<Spot>(bot.job).at;
        let wide = world.get_or_default::<Collider>(bot.job).size.x / 2.0;
        let apart = (at - eye.at).narrow();
        let near = Vec3::new(apart.x, 0.0, apart.z).length() < wide + 1.5;
        if near {
            stop(world, who);
            wish = Wish::default();
            look_at(&mut wish, &eye, &spot, &walker, at, TURNS * seconds);
            if apart.direction_or(Vec3::Y).dot(eye.turn.forward()) > 0.9 {
                input.buttons |= button::FIRE;
            }
        } else {
            go(world, who, foot, f32::max(wide, 0.5) + 0.8);
            wish = follow(world, who, seconds).unwrap_or(Wish { ahead: 1.0, ..Wish::default() });
        }
    } else {
        let empty = hand.is_some_and(|hand| u32::from(arms.rounds().0) * 2 < hand.rounds);
        if empty {
            input.buttons |= button::RELOAD;
        }
        if arms.slot > 1 || side == BROOD && arms.slot != 0 {
            input.choose = 1;
        }
        let few =
            |most: u32| hand_0(world, &arms).is_some_and(|rounds| u32::from(arms.spare_0) <= rounds * most);
        let shelf = (side == WARDENS).then(|| shelf(world, side, spot.at)).flatten();
        // Once there it fills up, instead of going off with a single magazine.
        let there = shelf.is_some_and(|at| at.distance(spot.at) < 4.5);
        let dry = side == WARDENS && few(if there { u32::from(kinds::MAGAZINES[1]) - 1 } else { 0 });
        let back = shelf.filter(|_| dry).or_else(|| people::home(world, side, Some(spot.at)));
        let home = (hurt || dry).then_some(back).flatten();
        world.note(who, "goal", || {
            let why = match home {
                None => "sees no enemy and has nothing to mend, so it does its errand",
                Some(_) if hurt => "goes home, because it is hurt",
                Some(_) => "goes home, because it has no rounds left",
            };
            why.to_owned()
        });
        // Once it is where it should be it goes on its beat, slower than on the way.
        let on_beat = home.is_none() && !bot.hides && near(bot.errand, spot.at) < BEAT;
        let to = if on_beat { bot.stroll } else { home.unwrap_or(bot.errand) };
        go(
            world,
            who,
            to,
            if on_beat {
                1.2
            } else if home.is_some() {
                3.5
            } else {
                4.0
            },
        );
        let on_its_way = follow(world, who, seconds).map(|wish| {
            let slow = if on_beat { 0.62 } else { 1.0 };
            Wish { ahead: wish.ahead * slow, right: wish.right * slow, run: wish.run && !on_beat, ..wish }
        });
        // Together or not at all. Whoever waits looks around.
        let on_its_way = if bot.waits && home.is_none() {
            let look = das_math::sin((world.tick % 240) as f32 / 240.0 * std::f32::consts::TAU);
            Some(Wish { look_left: look * 0.012, ..Wish::default() })
        } else {
            on_its_way
        };
        // At the end of a beat it looks around, at its own pace.
        let look = das_math::sin(world.tick as f32 * 0.021 + who.to_bits() as f32 % 7.0) * 0.022;
        let around = if on_beat { Wish { look_left: look, ..Wish::default() } } else { Wish::default() };
        wish = on_its_way.unwrap_or(around);
        // Someone who was shot from behind turns round.
        let since = world.tick.saturating_sub(bot.hurt_at);
        if let Some(at) = middle(world, bot.hurt_by).filter(|_| bot.hurt_at > 0 && since < 60) {
            look_at(&mut wish, &eye, &spot, &walker, at, TURNS * seconds);
        } else {
            wish.look_up = (-walker.pitch).clamp(-0.05, 0.05);
        }
    }
    (input.right, input.ahead) = (wish.right.clamp(-1.0, 1.0), wish.ahead.clamp(-1.0, 1.0));
    (input.look_left, input.look_up) = (wish.look_left, wish.look_up);
    input.buttons |= u32::from(bot.lamp) * button::LAMP;
    // What clings climbs with the button that others run with.
    let run = if legs.clings { wish.climb } else { wish.run };
    input.buttons |= u32::from(wish.jump) * button::JUMP + u32::from(run) * button::RUN;
    input
}

/// Where no player looks down on the map, a bot does it: wells first, then what protects them.
pub fn oversee(world: &mut World) {
    if world.tick % 90 != 7 {
        return;
    }
    for side in [WARDENS, BROOD] {
        // Also where a person oversees: whom they send somewhere goes there, and the others know what to do.
        squads::lead(world, side);
        let human =
            world.view::<&Player>().any(|(who, player)| player.oversees && side_of(world, who) == side);
        if !human {
            command(world, side);
        }
    }
}

/// How many are sent back to a building in need, for how many ticks, and from how far away.
const GUARDS: usize = 3;
const GUARD_FOR: u32 = 900;
const GUARDS_FROM: f64 = 45.0;

fn send_guards(world: &mut World, side: u32) {
    let hurt = world.view::<(&Building, &Side, &Spot, &Health)>().filter(|(_, (building, of, _, health))| {
        of.number == side && building.done >= 1.0 && health.now < health.most * 0.8
    });
    let worst = hurt.min_by(|(_, (.., a)), (_, (.., b))| (a.now / a.most).total_cmp(&(b.now / b.most)));
    let Some(at) = worst.map(|(_, (_, _, spot, _))| spot.at) else { return };
    let all = world.view::<(&Bot, &Side, &Spot, &Health)>().filter(|(_, (_, of, ..))| of.number == side);
    let mut near: Vec<_> = all.map(|(who, (_, _, spot, _))| (spot.at.distance(at), who)).collect();
    near.retain(|(far, _)| *far < GUARDS_FROM);
    near.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    for (_, who) in
        near.into_iter().take(if squads::mood(world, side) == Mood::Crushed { GUARDS + 2 } else { GUARDS })
    {
        if sent(world, who).is_none() {
            let until = world.tick + GUARD_FOR;
            world.insert(who, Sent { to: at, until, spare: 0 });
        }
    }
}

/// Gives what is needed at once, to whoever needs it most.
fn assist(world: &mut World, side: u32, ore: f32, random: &mut Random) {
    let can = |does: fn(Does) -> bool| {
        helps::of(side).find(|number| helps::help(*number).is_some_and(|it| does(it.does) && it.cost <= ore))
    };
    let own = |world: &World| {
        let all = world.view::<(&Player, &Spot, &Health, &Side)>();
        let all = all.filter(|(_, (player, _, _, of))| of.number == side && !player.oversees);
        all.map(|(who, (_, spot, health, _))| (who, spot.at, health.now / health.most)).collect::<Vec<_>>()
    };
    let all = own(world);
    let near = |at: DVec3| all.iter().filter(move |(_, other, _)| other.distance(at) < 5.0);
    // Two who are hurt next to each other are worth the ore.
    let hurt =
        all.iter().find(|(_, at, health)| *health < 0.6 && near(*at).filter(|it| it.2 < 0.7).count() >= 2);
    let dry = all.iter().find(|(who, at, _)| {
        let arms = world.get_or_default::<Arms>(*who);
        side == WARDENS && arms.spare_0 == 0 && near(*at).count() >= 2
    });
    // A look into the room, or the dark, for a squad that is about to go in.
    let target = world
        .view::<(&Building, &Spot, &Side)>()
        .filter(|(_, (it, _, of))| of.number == enemy(side) && it.kind != kinds::POWER && it.done > 0.0);
    let target: Vec<DVec3> = target.map(|(_, (_, spot, _))| spot.at).collect();
    let mut target = target
        .into_iter()
        .filter(|at| all.iter().filter(|(_, own, _)| own.distance(*at) < 16.0).count() >= 3);
    let target = target.next().filter(|_| random.chance(0.35));
    let wanted = if let Some((_, at, _)) = hurt {
        can(|does| matches!(does, Does::Mends(_))).map(|number| (number, *at))
    } else if let Some((_, at, _)) = dry {
        can(|does| does == Does::Rounds).map(|number| (number, *at))
    } else if let Some(at) = target {
        let dark = can(|does| does == Does::Dark).filter(|_| random.chance(0.6));
        dark.or_else(|| can(|does| does == Does::Shows)).map(|number| (number, at))
    } else {
        None
    };
    if let Some((number, at)) = wanted {
        crate::helps::give(world, side, number, at);
    }
}

fn command(world: &mut World, side: u32) {
    let Some((entity, ours)) = team(world, side) else { return };
    let mut random = Random::for_each_of(33, u64::from(world.tick), u64::from(side));
    let [pump, guard, helper] = if side == BROOD {
        [kinds::ROOT, kinds::SPIKER, kinds::WOMB]
    } else {
        [kinds::PUMP, kinds::TURRET, kinds::SUPPLY]
    };
    // What nobody has begun to build is only an idea.
    let buildings: Vec<_> = world
        .view::<(&Building, &Spot, &Side)>()
        .filter(|(_, (building, ..))| building.kind != kinds::POWER || building.done > 0.0)
        .map(|(_, (building, spot, side))| (building.kind, spot.at, side.number))
        .collect();
    let mine =
        |kind: u32| buildings.iter().filter(move |(k, _, s)| *k == kind && *s == side).map(|(_, at, _)| *at);
    let home = people::home(world, side, None).unwrap_or_default();
    let mut free = crate::sight::wells(world, side);
    free.retain(|well| !buildings.iter().any(|(_, at, _)| at.distance(*well) < 1.0));
    free.sort_by(|a, b| a.distance(home).total_cmp(&b.distance(home)));
    let cost = |kind: u32| kinds::plan(kind).map_or(f32::MAX, |plan| plan.cost);
    let mood = squads::mood(world, side);
    // Whoever is being crushed first makes sure that something is left.
    let at_home = mine(guard).filter(|at| near(*at, home) < 16.0).count();
    let digs_in = mood == Mood::Crushed
        && at_home < 3
        && kinds::plan(guard).is_some_and(|plan| ours.wells >= plan.wells);
    if ours.ore >= cost(pump) && !digs_in {
        let ready = kinds::plan(pump)
            .and_then(|plan| free.iter().copied().find(|well| builds::can_place(world, plan, side, *well)));
        if let Some(well) = ready {
            builds::order(world, pump, side, well);
            return;
        }
    }
    assist(world, side, ours.ore - 6.0, &mut random);
    // A few of those who are near go back for whatever is being torn down.
    send_guards(world, side);
    // Everyone together is for the last blow, and now and then, so that it is a push and no
    // stream of single ones.
    let rested = world.tick > ours.calls_until + CALL;
    if rested && squads::is_strong(world, side) {
        let to = crate::sight::foe_home(world, side).filter(|(_, sure)| *sure).map(|(at, _)| at);
        let until = world.tick + CALL;
        if let (Some(to), Some(mut team)) = (to, world.get_mut::<Team>(entity)) {
            (team.rally, team.calls_until) = (to, until);
        }
    }
    // Every other quarter of a minute it saves for something to learn.
    // New weapons and bodies come first, more often than not.
    let opens = |number: &u32| {
        studies::study(*number).is_some_and(|study| {
            matches!(study.gives, Gives::Arm(_) | Gives::Body(_) | Gives::Cuts | Gives::Grows(_))
        })
    };
    let new = ours.may_study().find(opens).filter(|_| random.chance(0.6));
    let next =
        new.or_else(|| ours.may_study().nth(random.below(3) as usize)).or_else(|| ours.may_study().next());
    // Hard skin for those who lose, and sharper weapons for those who win.
    let suits = |number: &u32| {
        studies::study(*number).is_some_and(|study| match mood {
            Mood::Crushed => matches!(
                study.gives,
                Gives::Armour(_)
                    | Gives::Health(_)
                    | Gives::Mends(_)
                    | Gives::Heals(_)
                    | Gives::Guards(_)
                    | Gives::Tough(_)
            ),
            Mood::Winning => {
                matches!(study.gives, Gives::Damage(_) | Gives::Siege(_) | Gives::Cuts | Gives::Body(_))
            }
            Mood::Even => false,
        })
    };
    let next = ours.may_study().find(suits).filter(|_| random.chance(0.7)).or(next);
    if ours.study == 0
        && !digs_in
        && (ours.wells >= 2 || ours.ore > 30.0)
        && (world.tick / 900).is_multiple_of(2)
        && let Some(next) = next
    {
        // If it is not enough yet, it is not spent on anything else either.
        crate::studies::begin(world, side, next);
        return;
    }
    // Something next to each pump, but always with enough left for the next well.
    let spare = ours.ore - if free.is_empty() || mood == Mood::Crushed { 0.0 } else { cost(pump) };
    // Without any of these a side learns nothing, and wardens have no rounds away from home.
    let first = mine(helper).next().is_none();
    // What is nearest to the enemy is defended first, or home if it goes badly.
    let mut pumps: Vec<_> = if first { vec![home] } else { mine(pump).chain([home]).collect() };
    let foe_home = crate::sight::foe_home(world, side).map_or(DVec3::ZERO, |(at, _)| at);
    let danger = |at: &DVec3| if mood == Mood::Crushed { near(*at, home) } else { near(*at, foe_home) };
    pumps.sort_by(|a, b| danger(a).total_cmp(&danger(b)));
    // One guard each, two when it goes badly, and hardly any when it goes well.
    let guards = match mood {
        Mood::Crushed => 3,
        Mood::Even => 1,
        Mood::Winning => 0,
    };
    let guarded = kinds::plan(guard).is_some_and(|plan| ours.wells >= plan.wells);
    let guards = if guarded { guards } else { 0 };
    for at in pumps {
        let around = |kind: u32| mine(kind).filter(|other| other.distance(at) < 11.0).count();
        let wanted = if first {
            helper
        } else if around(guard) < guards {
            guard
        } else if around(helper) < 1 && mine(helper).count() < 3 {
            helper
        } else if guarded && around(guard) < 1 {
            guard
        } else if ours.study == 0 && ours.may_study().next().is_some() {
            // Enough for now: the rest is for learning.
            continue;
        } else if guarded && around(guard) < 2 {
            guard
        } else if around(helper) < 1 {
            helper
        } else {
            continue;
        };
        if spare < cost(wanted) && !first || ours.ore < cost(wanted) {
            continue;
        }
        for _ in 0..6 {
            let (far, around) = (random.between(3.0, 7.0), random.between(0.0, std::f32::consts::TAU));
            let off = Vec3::new(das_math::sin(around), 0.0, das_math::cos(around)) * far;
            if builds::order(world, wanted, side, at + off.wide()) == lowlight_shared::note::DONE {
                return;
            }
        }
    }
}
