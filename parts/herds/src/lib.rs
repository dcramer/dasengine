//! Animals that live in herds. They graze, keep together, wander on now and then, and run when danger comes near.
//! Others hunt them in packs: see [`Hunt`].
//!
//! A world can be as large as a planet, so there are only herds where people are. [`settle`] brings some in, out of
//! sight, and takes away those that everyone has left. [`live`] lets them do what they do.
//!
//! ```text
//! // In every tick. `suits` says where an animal can stand near a point, or None.
//! das_herds::settle(world, planet, &DEER, 1, &people, &suits);
//! das_herds::live(world, &[DEER], &people, &suits, seconds);
//! ```
//!
//! What an animal looks like is for the game. It sees [`Animal`] with its kind and its mood.

use das_entity::{Entity, World, component};
use das_math::{DVec3, Quat, Random, Vec3, atan2, cos, sin};
use das_movement::{Legs, Walker, Wish, rider_of, walk_all};
use das_physics::{Collider, form, layer};
use das_place::{Spot, seen_from, up_at};
use std::collections::BTreeMap;

component! {
    /// Something that lives in a herd.
    pub struct Animal: nearby {
        /// The place of its [`Species`] in the game's list, from 0.
        kind: u32 = 0,
        /// See [`mood`].
        mood: u32 = 0,
    }

    /// It has left its herd and stays with somebody. If they are gone, so is it, soon.
    pub struct Tame: nearby {
        by: Entity = Entity::NONE,
    }

    /// What it has in mind.
    pub struct Mind {
        herd: Entity = Entity::NONE,
        /// Where it wants to go, along the axes of its place. Zero to stand.
        way: Vec3 = Vec3::ZERO,
        /// The tick in which it stops to graze or starts to move again.
        until: u32 = 0,
    }

    /// A herd. An entity of its own, that nobody sees.
    pub struct Herd {
        place: Entity = Entity::NONE,
        /// Where it lives now. It wanders from there to other places nearby.
        home: DVec3 = DVec3::ZERO,
        kind: u32 = 0,
        /// When it wanders on.
        wanders: u32 = 0,
        /// Until when it runs, and from where.
        runs: u32 = 0,
        danger: Vec3 = Vec3::ZERO,
        /// Whom it hunts.
        prey: Entity = Entity::NONE,
        /// When it is hungry again, until when it still has breath to run, and until when it eats.
        hungry: u32 = 0,
        breath: u32 = 0,
        eats: u32 = 0,
        spare: u32 = 0,
    }

    /// Lies where it was caught, until the pack has eaten. It has no [`Mind`] any more.
    pub struct Killed: nearby {
        until: u32 = 0,
    }
}

/// Told when a pack has caught somebody.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Caught {
    pub prey: Entity,
    pub by: Entity,
}

pub mod mood {
    /// Stands and eats.
    pub const GRAZE: u32 = 0;
    pub const WALK: u32 = 1;
    /// Stands and looks at what may be a danger.
    pub const LOOK: u32 = 2;
    pub const RUN: u32 = 3;
    /// Goes low and slowly towards its prey.
    pub const STALK: u32 = 4;
}

/// How a kind of animal lives. Distances are in metres.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Species {
    pub legs: Legs,
    /// The fewest and the most in a herd.
    pub herd: [u32; 2],
    /// How far they keep from each other while they graze.
    pub apart: f32,
    /// How far from the middle of the herd they graze.
    pub spread: f32,
    /// How far the herd wanders at a time.
    pub wanders: f32,
    /// They look up when somebody is this near, and run when somebody is half as near.
    pub sees: f32,
    /// Seconds that they run.
    pub runs: f32,
    /// If they live on others.
    pub hunts: Option<Hunt>,
}

/// How a pack hunts. It finds a herd, creeps up to it, and runs after the nearest one until it is out of breath.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hunt {
    /// The kind of animal, by its place in the game's list.
    pub kind: u32,
    /// From how far away it finds one. Metres.
    pub smells: f32,
    /// It walks until it is this near, and creeps from there.
    pub creeps: f32,
    /// It runs when it is this near.
    pub dashes: f32,
    /// How near is caught.
    pub reach: f32,
    /// Seconds that it can run, that it eats, and that it is not hungry after either.
    pub breath: f32,
    pub eats: f32,
    pub rests: f32,
}

impl Hunt {
    pub const START: Self = Self {
        kind: 0,
        smells: 350.0,
        creeps: 75.0,
        dashes: 27.0,
        reach: 1.7,
        breath: 11.0,
        eats: 40.0,
        rests: 90.0,
    };
}

impl Species {
    pub const START: Self = Self {
        legs: Legs {
            skids: 0.0,
            height: 1.5,
            radius: 0.4,
            eyes: 1.4,
            crouched: 0.65,
            walk: 1.3,
            run: 11.0,
            creep: 1.0,
            grip: 18.0,
            air_grip: 3.0,
            jump: 4.6,
            step: 0.5,
            steepest: 46.0,
            clings: false,
            spare_a: false,
            spare_b: 0,
            thrust: 0.0,
            righting: 9.0,
            swim: 2.0,
        },
        herd: [5, 11],
        apart: 2.6,
        spread: 11.0,
        wanders: 45.0,
        sees: 46.0,
        runs: 7.0,
        hunts: None,
    };
}

impl Species {
    /// A pack that lives on the first kind in the game's list.
    pub const PACK: Self = Self {
        legs: Legs {
            height: 0.95,
            radius: 0.32,
            eyes: 0.9,
            walk: 1.7,
            run: 14.0,
            grip: 22.0,
            ..Self::START.legs
        },
        herd: [3, 5],
        apart: 1.7,
        spread: 7.0,
        wanders: 80.0,
        sees: 30.0,
        runs: 5.0,
        hunts: Some(Hunt::START),
    };
}

/// Says where an animal can stand near a point of a place, or `None` where it cannot live.
pub type Suits<'a> = &'a (dyn Fn(&World, Entity, DVec3) -> Option<DVec3> + Sync);

/// New herds appear this far from the nearest person, and are gone when everyone is further away than the last number.
const APPEARS: [f32; 2] = [130.0, 210.0];
const GONE: f64 = 330.0;
/// An animal thinks once in so many ticks. Its legs move in every one.
const THINKS: u32 = 8;
/// There are never more herds than this in a world.
const MOST_HERDS: usize = 60;

/// Call once where the game registers its components. The browser needs the same.
pub fn register(world: &mut World) {
    world.register::<Animal>();
    world.register::<Tame>();
    world.register::<Mind>();
    world.register::<Herd>();
    world.register::<Killed>();
}

/// Where a point is that lies so far away over the ground, in a direction from 0 to a full turn.
fn aside(world: &World, place: Entity, at: DVec3, far: f32, around: f32) -> DVec3 {
    let up = up_at(world, place, at).unwrap_or(Vec3::Y);
    let turn = Quat::between(Vec3::Y, up);
    at + turn.turn(Vec3::new(sin(around) * far, 0.0, cos(around) * far)).wide()
}

/// Brings herds of a kind to a place until there are `most` near everyone, and takes away those that nobody is near to.
/// `kind` is the place of the species in the game's list. Only does something twice a second.
pub fn settle(
    world: &mut World,
    place: Entity,
    (kind, species): (u32, &Species),
    most: usize,
    people: &[Entity],
    suits: Suits,
) {
    if !world.tick.is_multiple_of(30) {
        return;
    }
    // Also those in a ship that stands there or flies over it.
    let here = |who: &Entity| world.get::<Spot>(*who).map(|spot| seen_from(world, spot, place).0);
    let people: Vec<DVec3> = people.iter().filter_map(here).collect();
    let nearest = |at: DVec3| people.iter().map(|who| who.distance(at)).fold(f64::MAX, f64::min);
    let mut herds: Vec<(Entity, DVec3)> = Vec::new();
    let mut left = Vec::new();
    for (herd, about) in world.view::<&Herd>() {
        if about.place != place || about.kind != kind {
            continue;
        }
        let gone = nearest(about.home) > GONE;
        #[cfg(fault = "herds_stay_for_nobody")]
        let gone = false;
        if gone { left.push(herd) } else { herds.push((herd, about.home)) }
    }
    if !left.is_empty() {
        let theirs = world.view::<&Mind>().filter(|(_, mind)| left.contains(&mind.herd));
        let theirs: Vec<Entity> = theirs.map(|(who, _)| who).collect();
        theirs.into_iter().chain(left).for_each(|who| {
            world.despawn(who);
        });
    }
    let all = world.view::<&Herd>().count();
    let mut random = Random::for_each_of(77, u64::from(world.tick), place.to_bits() ^ u64::from(kind));
    for who in &people {
        let near = herds.iter().filter(|(_, home)| home.distance(*who) < f64::from(APPEARS[1]) * 1.3).count();
        if near >= most || all + herds.len() >= MOST_HERDS * 2 {
            continue;
        }
        // One attempt each time is enough. There is another one soon.
        let far = random.between(APPEARS[0], APPEARS[1]);
        let at = aside(world, place, *who, far, random.between(0.0, std::f32::consts::TAU));
        let Some(home) = suits(world, place, at).filter(|at| nearest(*at) > f64::from(APPEARS[0]) * 0.8)
        else {
            continue;
        };
        let herd = found(world, place, home, (kind, species), &mut random, suits);
        herds.push((herd, home));
    }
}

/// Puts a herd somewhere. Those that find no room are left out.
pub fn found(
    world: &mut World,
    place: Entity,
    home: DVec3,
    (kind, species): (u32, &Species),
    random: &mut Random,
    suits: Suits,
) -> Entity {
    let tick = world.tick;
    let wanders = tick + 600 + random.below(1800);
    // Most packs have eaten not long ago.
    let hungry = species.hunts.map_or(0, |hunt| tick + (hunt.rests * 60.0 * random.unit()) as u32);
    let herd = world.spawn(Herd { place, home, kind, wanders, hungry, ..Herd::default() });
    let [few, many] = species.herd;
    let legs = species.legs;
    let mut taken: Vec<DVec3> = Vec::new();
    for _ in 0..few + random.below(many.saturating_sub(few) + 1) {
        // A few attempts to find a free spot for this one.
        for _ in 0..6 {
            let far = species.spread * random.unit().sqrt();
            let at = aside(world, place, home, far, random.between(0.0, std::f32::consts::TAU));
            let Some(at) = suits(world, place, at) else { continue };
            if taken.iter().any(|other| other.distance(at) < f64::from(species.apart) * 0.7) {
                continue;
            }
            taken.push(at);
            let up = up_at(world, place, at).unwrap_or(Vec3::Y);
            let turn = Quat::between(Vec3::Y, up)
                * Quat::around(Vec3::Y, random.between(0.0, std::f32::consts::TAU));
            let size = Vec3::new(legs.radius * 2.0, legs.height, legs.radius * 2.0);
            let middle = Vec3::new(0.0, legs.height / 2.0, 0.0);
            let body = Collider { size, middle, form: form::CAPSULE, layers: layer::BODY };
            let mind = Mind { herd, way: Vec3::ZERO, until: tick + random.below(400) };
            let spot = Spot { at, turn: turn.normalized(), place };
            world.spawn((spot, Walker::default(), legs, body, Animal { kind, mood: mood::GRAZE }, mind));
            break;
        }
    }
    herd
}

/// Something loud or terrible happened. Every herd that is nearer than `reach` runs from it.
pub fn startle(world: &mut World, place: Entity, at: DVec3, reach: f32, species: &[Species]) {
    let tick = world.tick;
    world.each::<&mut Herd>(|_, mut herd| {
        let Some(kind) = species.get(herd.kind as usize) else { return };
        if herd.place == place && herd.home.distance(at) < f64::from(reach + kind.spread) {
            herd.runs = tick + (kind.runs * 60.0) as u32;
            herd.danger = at.narrow();
        }
    });
}

/// Lets an animal leave its herd and stay with somebody. It comes along when they walk away.
pub fn tame(world: &mut World, animal: Entity, by: Entity) {
    if world.has::<Animal>(animal) {
        world.remove::<Mind>(animal);
        world.insert(animal, Tame { by });
    }
}

/// A tame one stands until its person is this far away, then comes this near. Metres.
const FOLLOWS: [f32; 2] = [9.0, 3.5];
/// Further away than this it runs.
const HURRIES: f32 = 16.0;

/// What tame animals do. Those with a rider go where the rider wants, and only look alive here.
fn tamed(world: &mut World, seconds: f32) -> Vec<(Entity, Wish)> {
    let all: Vec<(Entity, Entity)> =
        world.view::<(&Tame, &Animal)>().map(|(who, (tame, _))| (who, tame.by)).collect();
    let mut wishes = Vec::new();
    for (who, by) in all {
        if !world.is_alive(by) {
            // Nobody's. `think` takes away those without a herd.
            world.remove::<Tame>(who);
            world.insert(who, Mind::default());
            continue;
        }
        let (Some(spot), Some(mut animal)) =
            (world.get::<Spot>(who).copied(), world.get::<Animal>(who).copied())
        else {
            continue;
        };
        let before = animal.mood;
        if rider_of(world, who).is_some() {
            let fast = world.get::<Walker>(who).map_or(0.0, |walker| walker.velocity.length());
            animal.mood =
                [mood::LOOK, mood::WALK, mood::RUN][usize::from(fast > 0.3) + usize::from(fast > 3.0)];
        } else {
            let theirs = world.get::<Spot>(by).filter(|theirs| theirs.place == spot.place);
            let way = theirs.map_or(Vec3::ZERO, |theirs| (theirs.at - spot.at).narrow());
            let own = spot.turn.inverse().turn(way);
            let far = Vec3::new(own.x, 0.0, own.z).length();
            let comes = before == mood::WALK || before == mood::RUN;
            animal.mood = if far < if comes { FOLLOWS[1] } else { FOLLOWS[0] } {
                mood::GRAZE
            } else if far > HURRIES {
                mood::RUN
            } else {
                mood::WALK
            };
            let goes = animal.mood != mood::GRAZE;
            let wish = if goes { towards(own, 1.0, animal.mood, seconds) } else { Wish::default() };
            wishes.push((who, wish));
        }
        if animal.mood != before {
            world.insert(who, animal);
        }
    }
    wishes
}

struct Hunter {
    who: Entity,
    at: DVec3,
    place: Entity,
    /// The kind that it hunts.
    of: u32,
    quiet: f32,
}

struct One {
    who: Entity,
    herd: Entity,
    at: DVec3,
}

/// Lets every animal think and walk for one tick. `people` are those that they run from.
pub fn live(world: &mut World, species: &[Species], people: &[Entity], suits: Suits, seconds: f32) {
    let tick = world.tick;
    let all: Vec<One> = world
        .view::<(&Spot, &Mind, &Animal)>()
        .map(|(who, (spot, mind, _))| One { who, herd: mind.herd, at: spot.at })
        .collect();
    let gone: Vec<Entity> =
        world.view::<&Killed>().filter(|(_, killed)| tick > killed.until).map(|(who, _)| who).collect();
    gone.into_iter().for_each(|who| {
        world.despawn(who);
    });
    let hunters: Vec<Hunter> = world
        .view::<(&Spot, &Mind, &Animal)>()
        .filter_map(|(who, (spot, _, animal))| {
            let hunt = species.get(animal.kind as usize)?.hunts?;
            // Whoever lies in the grass is seen late.
            let quiet = if animal.mood == mood::STALK { 0.6 } else { 0.0 };
            Some(Hunter { who, at: spot.at, place: spot.place, of: hunt.kind, quiet })
        })
        .collect();
    let tame = tamed(world, seconds);
    if all.is_empty() && tame.is_empty() {
        return;
    }
    let mut herds: BTreeMap<Entity, Vec<usize>> = BTreeMap::new();
    for (index, one) in all.iter().enumerate() {
        herds.entry(one.herd).or_default().push(index);
    }
    for (herd, members) in &herds {
        // Each herd in its own tick, so that they do not all think at once.
        if (tick + herd.slot() as u32).is_multiple_of(THINKS) {
            let members: Vec<&One> = members.iter().map(|index| &all[*index]).collect();
            think(world, *herd, &members, species, (people, &hunters), suits);
        }
    }
    let wishes = all.iter().filter_map(|one| Some((one.who, wish(world, one.who, seconds)?)));
    let wishes: Vec<(Entity, Wish)> = wishes.chain(tame).collect();
    walk_all(world, &wishes, seconds);
}

/// Turns towards where it wants to go, and goes when it faces there.
fn wish(world: &World, who: Entity, seconds: f32) -> Option<Wish> {
    let (spot, mind) = (world.get::<Spot>(who)?, world.get::<Mind>(who)?);
    let mood = world.get::<Animal>(who)?.mood;
    Some(towards(spot.turn.inverse().turn(mind.way), mind.way.length(), mood, seconds))
}

/// `way` is along its own axes.
fn towards(way: Vec3, hurry: f32, mood: u32, seconds: f32) -> Wish {
    if way.x * way.x + way.z * way.z < 1e-6 {
        return Wish::default();
    }
    let left = atan2(-way.x, -way.z);
    let quick = if mood == mood::RUN { 5.5 } else { 1.6 };
    let turns = left.clamp(-quick * seconds, quick * seconds);
    let ahead = if mood == mood::LOOK { 0.0 } else { cos(left).max(0.0) * hurry.min(1.0) };
    Wish { look_left: turns, ahead, run: mood == mood::RUN, ..Wish::default() }
}

fn think(
    world: &mut World,
    herd: Entity,
    members: &[&One],
    species: &[Species],
    (people, hunters): (&[Entity], &[Hunter]),
    suits: Suits,
) {
    let tick = world.tick;
    let Some(mut about) = world.get::<Herd>(herd).copied() else {
        // Its herd was taken away by something else. It goes too.
        members.iter().for_each(|one| {
            world.despawn(one.who);
        });
        return;
    };
    let Some(species) = species.get(about.kind as usize) else { return };
    let mut random = Random::for_each_of(78, u64::from(tick), herd.to_bits());
    let place = about.place;
    let count = members.len() as f64;
    let middle = members.iter().fold(DVec3::ZERO, |sum, one| sum + one.at) * (1.0 / count);

    // Who is near, and how near to the nearest of us?
    let near = |who: &Entity| {
        let at = seen_from(world, world.get::<Spot>(*who)?, place).0;
        let far = members.iter().map(|one| one.at.distance(at)).fold(f64::MAX, f64::min);
        let quiet = world.get::<Walker>(*who).map_or(0.0, |walker| walker.crouch);
        // Somebody who keeps low gets nearer.
        Some((far as f32 * (1.0 + quiet), at, *who))
    };
    let hunters = hunters.iter().filter(|hunter| {
        hunter.of == about.kind && hunter.place == place && !cfg!(fault = "nobody_fears_a_pack")
    });
    let hunters = hunters.map(|hunter| {
        let far = members.iter().map(|one| one.at.distance(hunter.at)).fold(f64::MAX, f64::min);
        (far as f32 * (1.0 + hunter.quiet), hunter.at, hunter.who)
    });
    let nearest = people.iter().filter_map(near).chain(hunters).min_by(|a, b| a.0.total_cmp(&b.0));
    let mut why = Entity::NONE;
    if let Some((far, at, who)) = nearest
        && far < species.sees * if tick < about.runs { 0.8 } else { 0.5 }
        && !cfg!(fault = "nobody_is_afraid")
    {
        about.runs = tick + (species.runs * 60.0) as u32;
        about.danger = at.narrow();
        why = who;
    }
    let runs = tick < about.runs;
    let looks = nearest.filter(|(far, ..)| !runs && *far < species.sees).map(|(_, at, _)| at);
    if runs {
        // Where it ends up is its new home.
        about.home = middle;
        about.wanders = tick + 900;
    } else if tick > about.wanders {
        about.wanders = tick + 4000 + random.below(6000);
        let far = species.wanders * random.between(0.5, 1.0);
        let at = aside(world, place, about.home, far, random.between(0.0, std::f32::consts::TAU));
        about.home = suits(world, place, at).unwrap_or(about.home);
    }
    let hunt = species.hunts.and_then(|hunt| hunts(world, &mut about, &hunt, members, middle, runs));
    if let Some(mut slot) = world.get_mut::<Herd>(herd) {
        *slot = about;
    }

    let up = up_at(world, place, middle).unwrap_or(Vec3::Y);
    let flee = (middle - about.danger.wide()).narrow().along_plane(up).direction_or(Vec3::Z);
    for one in members {
        let Some(mut mind) = world.get::<Mind>(one.who).copied() else { continue };
        let up = up_at(world, place, one.at).unwrap_or(up);
        let home = (about.home - one.at).narrow().along_plane(up);
        // Away from those that are too close.
        let apart = if runs { species.apart * 0.8 } else { species.apart };
        let mut push = Vec3::ZERO;
        for other in members.iter().filter(|other| other.who != one.who) {
            let away = (one.at - other.at).narrow().along_plane(up);
            let far = away.length();
            if far < apart {
                push += away.direction_or(Vec3::X) * (1.0 - far / apart);
            }
        }
        // On the way home it goes on until it is well inside, or it would stop and start at the edge.
        let walked = world.get::<Animal>(one.who).is_some_and(|animal| animal.mood == mood::WALK);
        let mut mood = mood::GRAZE;
        let mut way = Vec3::ZERO;
        if runs {
            mood = mood::RUN;
            let together = (middle - one.at).narrow().along_plane(up) * (0.4 / species.spread);
            let own = (one.at - about.danger.wide()).narrow().along_plane(up).direction_or(flee);
            way = flee * 0.6 + own * 0.6 + together + push * 0.9;
        } else if let Some((prey, how)) = hunt {
            mood = how;
            let dashes = how == mood::RUN;
            let to = (prey - one.at).narrow().along_plane(up);
            // Side by side, and together only at the end.
            way = to.direction_or(Vec3::Z) + push * if dashes { 0.3 } else { 0.9 };
        } else if tick < about.eats {
            if home.length() > 2.0 {
                (mood, way) = (mood::WALK, home.direction_or(Vec3::Z) + push * 0.2);
            }
        } else if let Some(at) = looks {
            mood = mood::LOOK;
            way = (at - one.at).narrow().along_plane(up);
        } else if home.length() > species.spread * if walked { 0.6 } else { 1.0 } || push.length() > 0.35 {
            mood = mood::WALK;
            way =
                home.direction_or(Vec3::ZERO) * (home.length() / species.spread).clamp(0.4, 1.0) + push * 1.5;
        } else if tick > mind.until {
            // Eats for a while, then goes a few steps to where the grass is fresh.
            let walks = mind.way == Vec3::ZERO;
            mind.until = tick + if walks { 60 + random.below(150) } else { 200 + random.below(700) };
            if walks {
                let far = aside(world, place, one.at, 1.0, random.between(0.0, std::f32::consts::TAU));
                (mood, way) = (mood::WALK, (far - one.at).narrow() * 0.7);
            }
        } else if mind.way != Vec3::ZERO && walked {
            (mood, way) = (mood::WALK, mind.way);
        }
        if matches!(mood, mood::RUN | mood::WALK | mood::STALK) {
            way = around(world, place, one.at, up, way, if mood == mood::RUN { 7.0 } else { 2.0 }, suits);
        }
        mind.way = if mood == mood::RUN { way.direction_or(flee) } else { way.shortened_to(1.0) };
        if let Some(mut slot) = world.get_mut::<Mind>(one.who) {
            *slot = mind;
        }
        let before = world.get::<Animal>(one.who).map_or(mood, |animal| animal.mood);
        if before != mood {
            if let Some(mut animal) = world.get_mut::<Animal>(one.who) {
                animal.mood = mood;
            }
            world.note(one.who, "mood", || match mood {
                mood::RUN if hunt.is_some() => format!("runs after {}", about.prey),
                mood::WALK if hunt.is_some() => format!("follows {}, which it wants to catch", about.prey),
                mood::STALK => format!("creeps up to {}", about.prey),
                mood::RUN if why.is_none() => "runs from a noise or with its herd".to_owned(),
                mood::RUN => format!("runs from {why}, which came too near to its herd"),
                mood::LOOK => format!("looks at somebody nearer than {} m", species.sees),
                mood::WALK => format!("walks, {:.0} m from the middle of its herd's home", home.length()),
                _ if tick < about.eats => "eats what the pack has caught".to_owned(),
                _ => "grazes".to_owned(),
            });
        }
    }
}

/// What a pack does about its hunger. Gives where its prey is and how it goes there.
fn hunts(
    world: &mut World,
    about: &mut Herd,
    hunt: &Hunt,
    members: &[&One],
    middle: DVec3,
    scared: bool,
) -> Option<(DVec3, u32)> {
    let tick = world.tick;
    let later = |seconds: f32| tick + (seconds * 60.0) as u32;
    let gives_up = |about: &mut Herd| {
        (about.prey, about.breath, about.hungry) = (Entity::NONE, 0, later(hunt.rests));
        None
    };
    if scared {
        about.eats = 0;
        return if about.prey.is_none() { None } else { gives_up(about) };
    }
    if tick < about.eats || tick < about.hungry {
        return None;
    }
    let near = |at: DVec3| members.iter().map(|one| one.at.distance(at)).fold(f64::MAX, f64::min) as f32;
    let place = about.place;
    // The nearest one, always. So the pack stays behind whoever falls back.
    let found = world
        .view::<(&Spot, &Mind, &Animal)>()
        .filter(|(_, (spot, _, animal))| spot.place == place && animal.kind == hunt.kind)
        .map(|(who, (spot, ..))| (near(spot.at), who, spot.at))
        .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    let Some((far, prey, at)) = found.filter(|(far, ..)| *far < hunt.smells) else {
        return if about.prey.is_none() { None } else { gives_up(about) };
    };
    about.prey = prey;
    about.home = middle;
    about.wanders = tick + 900;
    if about.breath == 0 {
        if far > hunt.dashes {
            return Some((at, if far > hunt.creeps { mood::WALK } else { mood::STALK }));
        }
        about.breath = later(hunt.breath);
    }
    if far < hunt.reach {
        let by = members.iter().min_by(|a, b| a.at.distance(at).total_cmp(&b.at.distance(at)))?.who;
        world.remove::<Mind>(prey);
        // Nobody bumps into it any more.
        world.remove::<Collider>(prey);
        world.insert(prey, Walker::default());
        world.insert(prey, Killed { until: later(hunt.eats) });
        world.tell(Caught { prey, by });
        world.note(prey, "mood", || format!("was caught by {by}"));
        (about.prey, about.breath) = (Entity::NONE, 0);
        (about.home, about.eats, about.hungry) = (at, later(hunt.eats), later(hunt.eats + hunt.rests));
        return None;
    }
    if tick > about.breath && !cfg!(fault = "packs_never_tire") {
        return gives_up(about);
    }
    Some((at, mood::RUN))
}

/// The way that is meant, or the one nearest to it that does not lead into water, over an edge or into a wood.
fn around(world: &World, place: Entity, at: DVec3, up: Vec3, way: Vec3, far: f32, suits: Suits) -> Vec3 {
    let Some(ahead) = way.direction() else { return way };
    if cfg!(fault = "they_walk_into_the_sea") {
        return way;
    }
    for turn in [0.0_f32, 0.6, -0.6, 1.2, -1.2, 2.0, -2.0, std::f32::consts::PI] {
        let ahead = Quat::around(up, turn).turn(ahead);
        if suits(world, place, at + (ahead * far).wide()).is_some() {
            return ahead * way.length();
        }
    }
    way
}
