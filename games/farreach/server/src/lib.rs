//! What is true in Farreach.

pub mod animals;
mod crew;
mod deck;
pub mod fauna;
pub mod fires;
mod keeper;
mod orders;
mod rangers;
mod ships;
mod stars;
pub mod works;

pub use ships::{fit, use_arm, use_door};

use das_entity::{Entity, World, component};
use das_forces::{Bump, Driven, Mass, step};
use das_game::{Shape, Surroundings, material};
use das_ground::{Land, Recipe, topple};
use das_machines::{Air, Broken, CameLoose, DoorKind, Machine, Part, PartKind, Plan, crash, work_arms};
use das_math::{DVec3, Quat, Random, Vec3, cos, sin};
use das_movement::{Legs, Rider, Walker, shove};
use das_net::{Everywhere, announce};
use das_physics::{Collider, Form, Space as Solids, What, form, layer};
use das_place::{Extent, Inside, Place, Spot, move_places, seen_from};
use das_server::{Account, Arrived, Rules, Visitor};
use das_weather::Climate;
use farreach_shared::{
    CINDER, Crate, DRIFTER, Farreach, Haul, MOSS, Noise, Pilot, Rock, Suit, Walked, Wreck, kinds, noise, tale,
};
use std::collections::BTreeMap;

component! {
    /// Where everything floats.
    pub struct Space {}

    /// Where players appear.
    pub struct Station {}

    /// The one to land on.
    pub struct Planet {}

    /// Animals live here.
    pub struct Pasture {}

    /// Came off something. If it is small it goes away after a while.
    pub struct Loose {
        since: u32 = 0,
    }

    /// When someone may fire the next charge.
    pub struct Charges {
        ready: u32 = 0,
    }

    /// Someone who is not here now: where they were. What they carried is beside it. It has no spot, so nobody sees it.
    pub struct Away {
        account: u64 = 0,
        place: Entity = Entity::NONE,
        at: DVec3 = DVec3::ZERO,
        turn: Quat = Quat::NONE,
    }
}

/// How much of a blow, in joules, takes 1 from the strength of a part.
const JOULES: f32 = 700.0;
/// Newtons that a person can push with.
const PERSON: f32 = 600.0;
/// Ticks after which small pieces are gone, and how many parts count as small.
const PIECES_LAST: u32 = 60 * 25;
const SMALL: usize = 6;
/// There are never more machines than this. The smallest loose ones go first.
const MOST_MACHINES: usize = 120;

pub struct FarreachRules;

/// Every kind of part by its name, for plans.
pub fn kinds_by_name() -> BTreeMap<String, PartKind> {
    let all = kinds::KINDS.iter().zip(1..);
    all.map(|(kind, number)| (kind.name.to_owned(), kind.part_kind(number))).collect()
}

fn plan(name: &str, text: &str) -> Plan {
    Plan::read(text, &kinds_by_name()).unwrap_or_else(|problem| panic!("plans/{name}.plan: {problem}"))
}

pub fn skiff() -> Plan {
    plan("skiff", include_str!("../plans/skiff.plan"))
}

pub fn rover() -> Plan {
    plan("rover", include_str!("../plans/rover.plan"))
}

pub fn station() -> Plan {
    plan("station", include_str!("../plans/station.plan"))
}

/// Puts a ship somewhere, ready to fly.
pub fn launch(world: &mut World, plan: &Plan, spot: Spot, shift: [i16; 3]) -> Entity {
    let down = Place { gravity: Vec3::new(0.0, -9.81, 0.0), ..Place::default() };
    let ship = plan.found(world, spot, down, shift, false);
    ships::fit_out(world, ship);
    ship
}

pub fn someone(world: &mut World, place: Entity, at: DVec3, color: Vec3) -> Entity {
    let legs = Legs { thrust: 6.0, ..Legs::default() };
    let size = Vec3::new(legs.radius * 2.0, legs.height, legs.radius * 2.0);
    let middle = Vec3::new(0.0, legs.height / 2.0, 0.0);
    let shape = Suit { color };
    let body = Collider { size, middle, form: form::CAPSULE, layers: layer::BODY };
    let spot = Spot { at, place, ..Spot::default() };
    let player = world.spawn((
        spot,
        Walker::default(),
        legs,
        body,
        shape,
        Pilot::default(),
        Charges::default(),
        Haul::default(),
    ));
    world.insert(player, Rider::default());
    world.insert(player, das_items::Bag { slots: 12, most: keeper::CARRIES });
    player
}

/// A crate that can be pushed about.
pub fn crate_at(world: &mut World, place: Entity, at: DVec3, size: f32) -> Entity {
    let size = Vec3::new(size, size, size);
    let look = Shape {
        size,
        rounding: 0.03,
        color: Vec3::new(0.72, 0.52, 0.26),
        roughness: 0.7,
        material: material::WORN,
        ..Shape::default()
    };
    let mass = Mass { kilograms: size.x * size.y * size.z * 120.0, ..Mass::default() };
    let collider = Collider { size, ..Collider::default() };
    world.spawn((Spot { at, place, turn: Quat::NONE }, collider, mass, look, Crate {}))
}

/// How far up from the zero level of a planet its place begins, in metres.
const SKY: f32 = 460.0;

/// A world to land on.
struct Globe<'a> {
    name: &'a str,
    recipe: &'a str,
    at: DVec3,
    /// Metres a second, each second, at its zero level.
    pull: f32,
    ground: Vec3,
    /// Which way from its middle a second ship waits.
    ship: DVec3,
    /// Seconds from one noon to the next. 0 for a world that always shows the sun the same side.
    day: f32,
    weather: Option<Climate>,
    /// Kilograms of air in a cubic metre on the ground.
    air: f32,
}

/// Below the station, and behind it.
const PLANETS: [Globe; 2] = [
    Globe {
        name: "cinder",
        recipe: CINDER,
        at: DVec3::new(0.0, -2300.0, -700.0),
        pull: 5.5,
        ground: Vec3::new(0.24, 0.20, 0.16),
        ship: DVec3::Y,
        day: 0.0,
        weather: None,
        air: 0.35,
    },
    Globe {
        name: "moss",
        recipe: MOSS,
        at: DVec3::new(2600.0, -900.0, 2400.0),
        pull: 7.0,
        ground: Vec3::new(0.10, 0.13, 0.09),
        ship: DVec3::Y,
        day: 900.0,
        weather: Some(SHOWERS),
        air: 1.3,
    },
];

/// The second star has one large green world right under the station, and a dark one behind it.
const EMBER: [Globe; 2] = [
    Globe { name: "moss", at: DVec3::new(-500.0, -2500.0, -900.0), day: 0.0, ..PLANETS[1] },
    Globe { name: "cinder", at: DVec3::new(-2900.0, 300.0, 1700.0), ..PLANETS[0] },
];

/// Weather that changes every few minutes, because a day is short here. Clouds go around the world in half an hour.
const SHOWERS: Climate = Climate {
    clearest: 0.15,
    cloudiest: 0.92,
    rainy: 0.4,
    lasts: 200.0,
    changes: 50.0,
    wind: 3.5e-3,
    seed: 5,
    ..Climate::START
};

fn planet(world: &mut World, space: Entity, what: &Globe, light: Surroundings) -> Entity {
    let name = what.name;
    let recipe =
        Recipe::read(what.recipe).unwrap_or_else(|problem| panic!("ground/{name}.ground: {problem}"));
    let radius = recipe.land.radius;
    let reach = Vec3::new(1.0, 1.0, 1.0) * (radius + SKY);
    // The colours of the day come from the air, which is in the recipe.
    let day = Surroundings {
        sun: Vec3::ZERO,
        ground: what.ground,
        wind: Vec3::new(2.4, 0.3, 1.8),
        darkest: 0.09,
        ..light
    };
    let spot = Spot { at: what.at, place: space, ..Spot::default() };
    let axis = Vec3::new(0.42, 0.88, 0.2).direction_or(Vec3::Y);
    let spin = if what.day > 0.0 { axis * (std::f32::consts::TAU / what.day) } else { Vec3::ZERO };
    let place = Place { pull: what.pull, radius, spin, ..Place::default() };
    let inside = Inside { low: -reach, high: reach, loose: true, ..Inside::default() };
    let extent = Extent { radius: radius + 150.0 };
    let planet = world.spawn((spot, place, inside, extent, day, Planet {}, Everywhere {}));
    recipe.put(world, planet);
    // Its sky ends where next to nothing is left.
    world.insert(planet, Air { density: what.air, ground: radius, thins: SKY / 4.0, ..Air::default() });
    if let Some(climate) = what.weather {
        world.insert(planet, climate);
        world.insert(planet, Pasture {});
    }
    das_ground::prepare(world);
    let lands = world.derived::<das_ground::Lands>();
    if let Some(land) = lands.of(planet) {
        let ground = land.first_surface(what.ship * f64::from(radius));
        // Right on it: a ship without a pilot holds itself up, and would take a while to come down.
        let spot = Spot { at: ground + DVec3::new(0.0, 0.02, 0.0), place: planet, ..Spot::default() };
        launch(world, &skiff(), spot, [-10, 0, -14]);
        let beside = land.first_surface(ground + DVec3::new(-12.0, 0.0, 2.0));
        let spot = Spot { at: beside + DVec3::new(0.0, 1.0, 0.0), place: planet, ..Spot::default() };
        launch(world, &rover(), spot, [-3, 0, -6]);
        for (x, z, size) in [(6.0, 4.0, 1.0), (7.1, 3.4, 0.8), (6.4, 5.4, 0.7)] {
            let at = land.first_surface(ground + DVec3::new(x, 0.0, z));
            crate_at(world, planet, at + DVec3::new(0.0, f64::from(size) / 2.0 + 0.1, 0.0), size);
        }
        if what.weather.is_some() {
            rangers::settle(world, planet, ground);
        }
    }
    planet
}

/// Where the [`DRIFTER`] is at first.
const DRIFTS: DVec3 = DVec3::new(-190.0, 30.0, -250.0);

/// A large rock that turns, can be dug from every side, and gives way when something heavy hits it.
fn drifter(world: &mut World, space: Entity, light: Surroundings) {
    let recipe = Recipe::read(DRIFTER).unwrap_or_else(|problem| panic!("ground/drifter.ground: {problem}"));
    let radius = recipe.land.radius;
    let kilograms = radius * radius * radius * 11_000.0;
    let round = kilograms * 0.4 * radius * radius;
    let mass = Mass { kilograms, inertia: Vec3::new(round, round, round), drag: 0.0, ..Mass::default() };
    // Its own small pull holds whoever walks on it.
    let place = Place { pull: 1.8, radius, spin: Vec3::new(0.006, 0.02, 0.004), ..Place::default() };
    let reach = Vec3::new(1.0, 1.0, 1.0) * (radius + 30.0);
    let inside = Inside { low: -reach, high: reach, loose: true, ..Inside::default() };
    let light = Surroundings { sun: Vec3::ZERO, ..light };
    let spot = Spot { at: DRIFTS, place: space, ..Spot::default() };
    let rock =
        world.spawn((spot, place, mass, inside, Extent { radius: radius + 60.0 }, light, Everywhere {}));
    recipe.put(world, rock);
    das_ground::prepare(world);
}

/// The light of space: one sun, and next to nothing from everywhere else.
fn outside() -> Surroundings {
    Surroundings {
        sun: SUN,
        sun_color: Vec3::new(1.0, 0.95, 0.88),
        sun_strength: 4.0,
        sky_strength: 0.06,
        above: Vec3::new(0.10, 0.13, 0.22),
        horizon: Vec3::new(0.12, 0.13, 0.20),
        ground: Vec3::new(0.10, 0.10, 0.14),
        haze: 0.0,
        darkest: 0.12,
        ..Surroundings::default()
    }
}

/// An old and red star, low over everything.
fn ember_light() -> Surroundings {
    Surroundings {
        sun: Vec3::new(-0.62, 0.30, 0.52),
        sun_color: Vec3::new(1.0, 0.56, 0.30),
        sun_strength: 3.6,
        above: Vec3::new(0.20, 0.11, 0.12),
        horizon: Vec3::new(0.24, 0.12, 0.09),
        ground: Vec3::new(0.14, 0.09, 0.08),
        ..outside()
    }
}

/// Towards the sun, seen from anywhere here.
const SUN: Vec3 = Vec3::new(0.55, 0.42, 0.35);

fn rocks(world: &mut World, space: Entity, seed: u64) {
    let mut random = Random::new(seed);
    for i in 0..60 {
        // A ring around the station, with a gap to fly through.
        let around = random.between(0.0, std::f32::consts::TAU);
        let far = random.between(140.0, 900.0);
        let radius = if i % 7 == 0 { random.between(14.0, 34.0) } else { random.between(2.0, 9.0) };
        let at = Vec3::new(sin(around) * far, random.between(-0.12, 0.12) * far - 20.0, cos(around) * far);
        let turn = Quat::around(
            Vec3::new(random.between(-1.0, 1.0), 1.0, random.between(-1.0, 1.0)).direction_or(Vec3::Y),
            random.between(0.0, 6.0),
        );
        let size = Vec3::new(radius, radius, radius) * 2.0;
        let mass = Mass { kilograms: radius * radius * radius * 9000.0, drag: 0.0, ..Mass::default() };
        let collider = Collider { size, form: form::BALL, ..Collider::default() };
        let spot = Spot { at: at.wide(), turn, place: space };
        if spot.at.distance(DRIFTS) < f64::from(radius) + 100.0 {
            continue;
        }
        let extent = Extent { radius };
        world.spawn((spot, collider, mass, Rock { radius, form: random.below(3) }, extent));
    }
}

impl Rules for FarreachRules {
    type Game = Farreach;

    fn start(world: &mut World) {
        das_paths::register(world);
        das_treks::register(world);
        for (kind, number) in kinds::KINDS.iter().zip(1..) {
            let kind = world.spawn((kind.part_kind(number), Everywhere {}));
            if let Some(arm) = kinds::arm_kind(number) {
                world.insert(kind, arm);
            }
            if let Some(wing) = kinds::wing_kind(number) {
                world.insert(kind, wing);
            }
            if let Some(wheel) = kinds::wheel_kind(number) {
                world.insert(kind, wheel);
            }
            if number == kinds::DOOR {
                world.insert(kind, DoorKind {});
            }
            if number == kinds::VENT {
                world.insert(kind, das_rooms::VentKind { flow: 4.0 });
            }
        }
        let ember = stars::is_ember(world);
        let light = if ember { ember_light() } else { outside() };
        let space = world.spawn((Spot::default(), Place::default(), light, Space {}, Everywhere {}));
        let down = Place { gravity: Vec3::new(0.0, -9.81, 0.0), ..Place::default() };
        let here = |at: DVec3| Spot { at, place: space, ..Spot::default() };
        let station = station().found(world, here(DVec3::ZERO), down, [-20, 0, -20], true);
        world.insert(station, Station {});
        ships::fit_out(world, station);
        deck::furnish(world, station);
        works::settle(world, here(DVec3::new(10.0, 0.0, -12.0)), down);
        // Its back touches the front of the deck, so that you can walk in.
        let ship = launch(world, &skiff(), here(DVec3::new(0.0, 0.0, -17.1)), [-10, 0, -14]);
        for (x, z, size) in [(1.6, 1.0, 0.7), (1.7, 2.1, 0.8), (-1.7, 1.4, 0.6), (-1.6, 3.0, 0.9)] {
            crate_at(world, ship, DVec3::new(x, 0.5 + f64::from(size) / 2.0, z), size);
        }
        for (x, z) in [(-7.0, 7.0), (-6.0, 7.2), (-6.6, 6.0), (4.0, 5.0)] {
            crate_at(world, station, DVec3::new(x, 1.0, z), 1.0);
        }
        keeper::settle(world, station);
        crew::settle(world, station);
        rocks(world, space, if ember { 31 } else { 12 });
        drifter(world, space, light);
        for what in if ember { &EMBER } else { &PLANETS } {
            planet(world, space, what, light);
        }
    }

    fn join(world: &mut World, who: Account) -> Entity {
        let station = world.only::<Station>().unwrap_or(Entity::NONE);
        let mut random = Random::for_each_of(9, u64::from(world.tick), world.count() as u64);
        let color = kinds::COLORS[1 + random.below(5) as usize];
        let player = someone(world, station, start(&mut random), color);
        come_back(world, player, who);
        player
    }

    fn leave(world: &mut World, player: Entity) {
        // What lies on the bench goes back into the bag first.
        das_items::cancel(world, &tale::ITEMS, player);
        let account = world.get::<Visitor>(player).map_or(0, |visitor| visitor.account);
        let spot = world.get::<Spot>(player).copied();
        if let Some(Spot { place, at, turn }) = spot.filter(|_| account != 0) {
            let haul = world.get::<Haul>(player).copied().unwrap_or_default();
            let record = world.spawn((Away { account, place, at, turn }, haul));
            tale::copy(world, player, record);
        }
        world.despawn(player);
    }

    /// What they built stays. Nobody ever knew whose it was.
    fn forget(world: &mut World, who: Account) {
        let theirs: Vec<Entity> = world
            .view::<&Away>()
            .filter(|(_, away)| away.account == who.0)
            .map(|(record, _)| record)
            .collect();
        for record in theirs {
            world.despawn(record);
        }
    }

    fn arrive(world: &mut World, what: &Arrived) {
        stars::arrive(world, what);
    }

    fn tick(world: &mut World, seconds: f32) {
        orders::carry_out(world);
        keeper::live(world, seconds);
        crew::work(world, seconds);
        stars::jump(world, seconds);
        ships::rest(world, seconds);
        das_weather::pass(world, seconds);
        das_ground::rot(world, seconds);
        fires::burn(world, seconds);
        das_ground::run_water(world);
        animals::live(world, seconds);
        fauna::live(world, seconds);
        for Walked { player, wish } in world.hear::<Walked>() {
            shove(world, player, &wish, PERSON, seconds);
        }
        works::work(world);
        work_arms(world, seconds);
        das_machines::blow(world, seconds);
        das_rooms::carry(world, farreach_shared::PULLS, seconds);
        step(world, seconds);
        clatter(world);
        break_trees(world);
        crash(world, JOULES);
        pick_up_the_pieces(world);
        // Slower than in reality, so that there is time to do something about a hole.
        das_rooms::run(world, seconds, 0.2);
        move_places(world, seconds);
    }
}

/// What hits a trunk hard enough goes through it.
fn break_trees(world: &mut World) {
    let bumps = world.hear::<Bump>();
    for bump in &bumps {
        let Some(spot) = world.get::<Spot>(bump.who).copied() else { continue };
        let land = if world.has::<Land>(bump.other) { bump.other } else { spot.place };
        if bump.speed < 2.0 || !world.has::<Land>(land) {
            continue;
        }
        let at = seen_from(world, &Spot { at: bump.at, ..spot }, land).0;
        let joules = bump.impulse * bump.speed * 0.5;
        let _ = topple(world, land, at, 0.4, bump.normal * -bump.speed.min(12.0), joules);
    }
    // Others want to hear them too.
    bumps.into_iter().for_each(|bump| world.tell(bump));
}

/// Gives someone back what they had at their last visit, and puts them where they were if that is still there and free.
fn come_back(world: &mut World, player: Entity, who: Account) {
    let mine = world.view::<&Away>().find(|(_, away)| !who.is_guest() && away.account == who.0);
    let Some((record, away)) = mine.map(|(record, away)| (record, *away)) else { return };
    let haul = world.get::<Haul>(record).copied().unwrap_or_default();
    tale::copy(world, record, player);
    keeper::fit(world, player);
    world.despawn(record);
    world.insert(player, haul);
    let spot = Spot { place: away.place, at: away.at, turn: away.turn };
    let there = away.place.is_none() || world.has::<Place>(away.place);
    if there && has_room(world, player, &spot) {
        world.insert(player, spot);
    }
}

/// While they were away, somebody may have built a wall there.
fn has_room(world: &mut World, player: Entity, spot: &Spot) -> bool {
    let legs = world.get::<Legs>(player).copied().unwrap_or_default();
    let body = Form::capsule(legs.radius * 0.9, legs.height * 0.95);
    let middle = spot.at + spot.turn.turn(Vec3::Y * (legs.height / 2.0)).wide();
    let space = world.derived::<Solids>();
    let what = What::layers(layer::SOLID).but(player);
    space.near(world, &Spot { at: middle, ..*spot }, legs.height, what).is_free(body, spot.turn, middle)
}

/// Where someone appears on the station.
pub fn start(random: &mut Random) -> DVec3 {
    DVec3::new(f64::from(random.between(-2.0, 2.0)), 0.5, f64::from(random.between(-3.0, 1.0)))
}

/// What hits hard can be heard.
fn clatter(world: &mut World) {
    let bumps = world.hear::<Bump>();
    let mut heard: Vec<(DVec3, Entity)> = Vec::new();
    for bump in bumps.iter().filter(|bump| bump.speed > 1.5) {
        let Some(place) = world.get::<Spot>(bump.who).map(|spot| spot.place) else { continue };
        // One sound for each place in each tick is enough.
        if heard.len() < 6 && !heard.iter().any(|(at, there)| *there == place && at.distance(bump.at) < 3.0) {
            heard.push((bump.at, place));
            let loud = (bump.impulse / 4000.0).max(0.05).sqrt().min(2.0);
            let spot = Spot { at: bump.at, place, ..Spot::default() };
            announce(world, spot, 20.0 + loud * 60.0, Entity::NONE, Noise { what: noise::BUMP, loud });
        }
    }
    // Others want to hear them too.
    bumps.into_iter().for_each(|bump| world.tell(bump));
}

/// Pieces that came loose fly on, and small ones go away.
fn pick_up_the_pieces(world: &mut World) {
    let tick = world.tick;
    for CameLoose { piece, parts, .. } in world.hear::<CameLoose>() {
        world.insert(piece, Loose { since: tick });
        if parts > SMALL as u32
            && let Some(spot) = world.get::<Spot>(piece).copied()
        {
            announce(world, spot, 200.0, Entity::NONE, Noise { what: noise::BROKE, loud: 1.0 });
        }
    }
    // Nobody counts the shards of more than this.
    for Broken { part, spot, speed, .. } in world.hear::<Broken>().into_iter().take(40) {
        announce(
            world,
            spot,
            150.0,
            Entity::NONE,
            Wreck { kind: part.kind.into(), color: part.color.into(), speed },
        );
    }
    // A piece with a helm is a ship of its own.
    ships::find_ships(world);
    if !tick.is_multiple_of(30) {
        return;
    }
    let mut loose: Vec<(usize, Entity, u32)> = Vec::new();
    for (entity, (loose_since, _)) in world.view::<(&Loose, &Machine)>() {
        loose.push((world.list::<Part>(entity).len(), entity, loose_since.since));
    }
    loose.sort_unstable();
    let mut too_many = world.view::<&Machine>().count().saturating_sub(MOST_MACHINES);
    for (parts, entity, since) in loose {
        let aboard = world.view::<(&Spot, &Walker)>().any(|(_, (spot, _))| spot.place == entity);
        let flown = world.has::<Driven>(entity);
        if !aboard && !flown && (too_many > 0 || parts <= SMALL && tick > since + PIECES_LAST) {
            too_many = too_many.saturating_sub(1);
            let inside = world.view::<&Spot>().filter(|(_, spot)| spot.place == entity);
            let inside: Vec<Entity> = inside.map(|(inside, _)| inside).collect();
            for gone in inside.into_iter().chain([entity]) {
                world.despawn(gone);
            }
        }
    }
}
