//! Creatures that nobody wrote. The seed of a world makes its kinds: how large and what colour they are, how fast, and above
//! all what they do. The same seed always makes the same ones, so a new world needs no new file.

use das_behaviours::{Around, Behaves, Book, Call, Kind, Need, Row, Step, When, Words, number, warn};
use das_entity::{Entity, World};
use das_ground::{Land, Lands, Recipe};
use das_math::{DVec3, Quat, Random, Vec3, cos, sin};
use das_movement::{Legs, Walker, walk_all};
use das_physics::{Collider, Ground, form, layer, water_over};
use das_place::{Spot, seen_from, up_at};
use farreach_shared::{CINDER, Creature, MOSS, Pilot, shows};
use std::sync::LazyLock;

const WORDS: Words = Words {
    groups: &["person"],
    shows: &[("grazes", shows::GRAZES), ("stalks", shows::STALKS), ("threatens", shows::THREATENS)],
    ..Words::NONE
};

/// How a kind meets whoever comes near. A world has some of these, and never the same one twice.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Temper {
    /// Runs early, and warns the others.
    Shy,
    /// Comes to look, walks around you, and jumps back if you come too close.
    Curious,
    /// Turns to you, then charges. It lets go if you leave its land.
    Proud,
    /// Notices you when you nearly step on it.
    Drowsy,
    /// Walks behind another kind.
    Loyal,
    /// Lives on another kind.
    Hunting,
}

const TEMPERS: [Temper; 6] =
    [Temper::Shy, Temper::Curious, Temper::Proud, Temper::Drowsy, Temper::Loyal, Temper::Hunting];
/// Kinds in a world.
const KINDS: usize = 3;

fn call<const N: usize>(word: &str, with: [&str; N]) -> Call {
    // A number that is written as a word is a number.
    Call::new(word, with.map(|word| word.parse::<f32>().map_or_else(|_| word.into(), Into::into)))
}

fn when(event: Call, steps: Vec<Step>, again: Option<f32>) -> When {
    When { event, steps, again: again.map(Into::into) }
}

/// A name from the seed, such as `moru`.
fn name(random: &mut Random) -> String {
    let mut name = String::new();
    for _ in 0..2 + random.below(2) {
        name.push(b"bdfgklmnprstvz"[random.below(14) as usize].into());
        name.push(b"aeiou"[random.below(5) as usize].into());
    }
    name
}

/// The kinds of one world.
pub fn invent(seed: u32) -> Vec<Kind> {
    let mut random = Random::for_each_of(4401, u64::from(seed), 0);
    let mut left = TEMPERS.to_vec();
    let tempers: Vec<Temper> =
        (0..KINDS).map(|_| left.swap_remove(random.below(left.len() as u32) as usize)).collect();
    let mut names: Vec<String> = Vec::new();
    while names.len() < KINDS {
        let new = name(&mut random);
        if !names.contains(&new) {
            names.push(new);
        }
    }
    // One colour of the world, and each kind a little off.
    let hue = Vec3::new(random.between(0.4, 1.0), random.between(0.4, 1.0), random.between(0.4, 1.0));
    let mut kinds: Vec<Kind> = Vec::new();
    for (i, temper) in tempers.iter().enumerate() {
        let hunts = *temper == Temper::Hunting;
        let size = if hunts { random.between(0.9, 1.6) } else { random.between(0.45, 1.5) };
        let mut kind = Kind::new(&names[i])
            .set("size", size * 0.85, size * 1.15)
            .set("form", f32::from(u8::from(hunts || random.chance(0.3))), 1.0)
            .set("group", 1.0 + random.below(3) as f32, 3.0 + random.below(5) as f32)
            .set("quick", random.between(5.0, 7.0), random.between(7.0, 10.0))
            .set("slow", 0.8, 1.6);
        kind.sets[1].high = kind.sets[1].low;
        for (channel, part) in ["red", "green", "blue"].iter().zip(hue.to_array()) {
            let tone = (part * random.between(0.6, 1.3)).min(1.3);
            kind = kind.set(channel, tone * 0.92, tone * 1.08);
        }
        let fills = random.between(50.0, 140.0);
        kind.needs.push(Need { name: "hunger".to_owned(), low: fills, high: fills * 1.6 });
        behave(&mut kind, *temper, &names[(i + 1) % KINDS], &mut random);
        kinds.push(kind);
    }
    // Whoever is hunted knows by whom.
    if let Some(hunter) = tempers.iter().position(|temper| *temper == Temper::Hunting) {
        let flee = Row::new("escape", call("flee", ["quick"]))
            .when(call("near", [names[hunter].as_str(), "18"]))
            .lasts(3.0);
        kinds[(hunter + 1) % KINDS].rows.insert(0, flee);
    }
    kinds
}

/// What it does, from its temper. `other` is the kind it lives with, or on.
fn behave(kind: &mut Kind, temper: Temper, other: &str, random: &mut Random) {
    let far = |random: &mut Random, low: f32, high: f32| {
        let least = random.between(low, high);
        (least, least * 1.4)
    };
    let mut set = |name: &str, (low, high): (f32, f32)| {
        *kind = std::mem::take(kind).set(name, low, high);
    };
    let warned = Row::new("warned", call("flee", ["quick"])).when(call("hurt", ["7"]));
    let eat = Row::new("eat", call("rest", []))
        .when(call("wants", ["hunger", "0.6"]))
        .meets("hunger", random.between(12.0, 30.0))
        .shows("grazes");
    let roam = Row::new("roam", call("wander", ["22", "slow"]));
    let mut rows = Vec::new();
    match temper {
        Temper::Shy => {
            set("shy", far(random, 16.0, 26.0));
            rows.push(
                Row::new("flee", call("flee", ["quick"])).when(call("near", ["person", "shy"])).lasts(3.0),
            );
            rows.push(warned);
        }
        Temper::Curious => {
            set("sees", far(random, 28.0, 40.0));
            set("keeps", far(random, 5.0, 8.0));
            rows.push(warned);
            rows.push(
                Row::new("jump-back", call("flee", ["quick"])).when(call("near", ["person", "3"])).lasts(1.2),
            );
            let looks = Row::new("watch", call("look", [])).when(call("near", ["person", "keeps"]));
            rows.push(looks.when(call("sometimes", ["0.5", "9"])).lasts(2.0));
            let circles = Row::new("circle", call("circle", ["keeps", "2.2"]));
            rows.push(
                circles.when(call("near", ["person", "sees"])).unless(call("wants", ["hunger", "0.8"])),
            );
        }
        Temper::Proud => {
            set("land", far(random, 12.0, 18.0));
            // It is not afraid of a noise, and lets go far from home.
            let charge = Row::new("charge", call("go-to", ["0.8", "quick"])).unless(call("away", ["40"]));
            rows.push(charge.when(call("near", ["person", "land"])).lasts(1.5).shows("stalks"));
            rows.push(Row::new("return", call("home", ["2"])).when(call("away", ["30"])).lasts(4.0));
            let warns = Row::new("threaten", call("look", [])).when(call("near", ["person", "32"]));
            rows.push(warns.lasts(1.5).shows("threatens"));
            let push = vec![Step::Do(call("push", ["2.5", "6"]))];
            kind.whens.push(when(call("near", ["person", "1.9"]), push, Some(1.5)));
        }
        Temper::Drowsy => {
            rows.push(warned);
            rows.push(
                Row::new("trot-off", call("flee", ["3"])).when(call("near", ["person", "4"])).lasts(2.0),
            );
            let sleeps = Row::new("doze", call("rest", [])).when(call("sometimes", ["0.6", "40"]));
            rows.push(sleeps.lasts(5.0));
        }
        Temper::Loyal => {
            rows.push(
                Row::new("flee", call("flee", ["quick"])).when(call("near", ["person", "9"])).lasts(2.0),
            );
            rows.push(warned);
            let follows = Row::new("follow", call("go-to", ["5", "3"])).when(call("near", [other, "60"]));
            rows.push(follows.unless(call("wants", ["hunger", "0.6"])).unless(call("near", [other, "6"])));
        }
        Temper::Hunting => {
            // It fears nobody who stands, and leaves whoever is large and loud.
            rows.push(warned);
            let hungry = call("wants", ["hunger", "0.5"]);
            let hunt = Row::new("hunt", call("go-to", ["1", "quick"])).when(call("near", [other, "14"]));
            rows.push(hunt.when(hungry.clone()).lasts(2.0).meets("hunger", 9.0));
            let stalk = Row::new("stalk", call("go-to", ["1", "1.5"])).when(call("near", [other, "70"]));
            rows.push(stalk.when(hungry).shows("stalks"));
        }
    }
    if temper != Temper::Hunting {
        rows.push(eat);
    }
    rows.push(roam);
    if rows.iter().any(|row| row.name == "flee") {
        let alarm = vec![Step::Do(call("alarm", ["30"]))];
        kind.whens.push(when(call("starts", ["flee"]), alarm, Some(4.0)));
    }
    kind.rows = rows;
}

/// The kinds of one world as a book of their own, to look at.
///
/// # Errors
/// If the seed made something that cannot be. It says what.
pub fn book_of(seed: u32) -> Result<Book, String> {
    Book::new(invent(seed), &WORDS)
}

struct Fauna {
    book: Book,
    /// The seed of a world, and the names of its kinds.
    worlds: Vec<(u32, Vec<String>)>,
}

/// For every world with a recipe that has air to breathe and ground to stand on.
static FAUNA: LazyLock<Fauna> = LazyLock::new(|| {
    let (mut kinds, mut worlds) = (Vec::new(), Vec::new());
    for recipe in [CINDER, MOSS] {
        // The planet itself says so louder if it cannot be read.
        let Ok(recipe) = Recipe::read(recipe) else { continue };
        let own = invent(recipe.land.seed);
        worlds.push((recipe.land.seed, own.iter().map(|kind| kind.name.clone()).collect()));
        kinds.extend(own);
    }
    let book = Book::new(kinds, &WORDS)
        .unwrap_or_else(|problem| panic!("the seed made a creature that cannot be: {problem}"));
    Fauna { book, worlds }
});

/// All kinds of all worlds. `text()` shows what the seeds have made.
pub fn book() -> &'static Book {
    &FAUNA.book
}

/// The names of the kinds that live in a world with this seed.
pub fn kinds_of(seed: u32) -> &'static [String] {
    FAUNA.worlds.iter().find(|(own, _)| *own == seed).map_or(&[], |(_, names)| names)
}

/// They appear this far from somebody, and are gone when everybody is further away than the last. Metres.
const APPEARS: [f32; 2] = [45.0, 120.0];
const GONE: f64 = 240.0;
/// How many live around each person, and in all worlds together.
const AROUND: usize = 12;
const MOST: usize = 90;

/// Whoever hears something terrible within `reach` metres is warned.
pub fn scare(world: &mut World, at: &Spot, reach: f32) {
    let near = world
        .view::<(&Creature, &Spot)>()
        .filter(|(_, (_, spot))| spot.place == at.place && spot.at.distance(at.at) < f64::from(reach));
    let near: Vec<Entity> = near.map(|(who, _)| who).collect();
    near.into_iter().for_each(|who| warn(world, who, Entity::NONE, at.at));
}

pub fn live(world: &mut World, seconds: f32) {
    let people: Vec<Entity> = world.view::<(&Walker, &Pilot)>().map(|(who, _)| who).collect();
    let lands = world.derived::<Lands>();
    // On dry ground that is not steep.
    let suits = |world: &World, place: Entity, at: DVec3| {
        let land = lands.of(place)?;
        let ground = land.first_surface(at);
        let up = ground.narrow().direction_or(Vec3::Y);
        let slope = land.distance(ground + (up * 0.4).wide()).1;
        let dry = water_over(world, place, ground).is_none_or(|water| water < 0.0);
        (dry && slope.dot(up) > 0.75).then_some(ground)
    };
    if world.tick.is_multiple_of(40) {
        settle(world, &people, &suits);
    }
    let around = Around { groups: &[("person", &people)], watch: &people, suits: &suits, ..Around::NOBODY };
    let done = das_behaviours::live(world, book(), &around, seconds);
    walk_all(world, &done.wishes, seconds);
}

/// Brings creatures to where people walk, and takes away those that nobody is near to.
fn settle(world: &mut World, people: &[Entity], suits: das_behaviours::Suits) {
    let planets: Vec<(Entity, u32)> =
        world.view::<&Land>().map(|(planet, land)| (planet, land.seed)).collect();
    let mut random = Random::for_each_of(4402, u64::from(world.tick), 0);
    for (planet, seed) in planets {
        let kinds = kinds_of(seed);
        if kinds.is_empty() {
            continue;
        }
        let here: Vec<DVec3> = people
            .iter()
            .filter_map(|who| Some(seen_from(world, world.get::<Spot>(*who)?, planet).0))
            .collect();
        let all: Vec<(Entity, DVec3)> = world
            .view::<(&Creature, &Spot)>()
            .filter(|(_, (_, spot))| spot.place == planet)
            .map(|(who, (_, spot))| (who, spot.at))
            .collect();
        let nearest = |at: DVec3| here.iter().map(|who| who.distance(at)).fold(f64::MAX, f64::min);
        for (who, _) in all.iter().filter(|(_, at)| nearest(*at) > GONE) {
            world.despawn(*who);
        }
        for who in &here {
            let near = all.iter().filter(|(_, at)| at.distance(*who) < f64::from(APPEARS[1]) * 1.5).count();
            if near >= AROUND || world.view::<&Creature>().count() >= MOST {
                continue;
            }
            let Some(at) = aside(world, planet, *who, APPEARS, &mut random) else { continue };
            let Some(at) = suits(world, planet, at).filter(|at| nearest(*at) > f64::from(APPEARS[0]) * 0.8)
            else {
                continue;
            };
            let kind = &kinds[random.below(kinds.len() as u32) as usize];
            let first = appear(world, planet, at, kind, random.next_u64());
            let more = number(world, book(), first, "group").map_or(0, |group| group as u32);
            for _ in 1..more {
                let beside = aside(world, planet, at, [2.0, 9.0], &mut random);
                if let Some(at) = beside.and_then(|at| suits(world, planet, at)) {
                    appear(world, planet, at, kind, random.next_u64());
                }
            }
        }
    }
}

/// A point over the ground beside another one. `None` high above a world, where nobody walks.
fn aside(
    world: &World,
    planet: Entity,
    at: DVec3,
    [low, high]: [f32; 2],
    random: &mut Random,
) -> Option<DVec3> {
    let radius = f64::from(world.get::<Land>(planet)?.radius);
    if at.length() > radius + 250.0 {
        return None;
    }
    let up = up_at(world, planet, at)?;
    let (far, around) = (random.between(low, high), random.between(0.0, std::f32::consts::TAU));
    let way = Quat::between(Vec3::Y, up).turn(Vec3::new(sin(around) * far, 0.0, cos(around) * far));
    Some(at + way.wide())
}

/// One creature of a kind. Its seed says the rest.
pub fn appear(world: &mut World, planet: Entity, at: DVec3, kind: &str, seed: u64) -> Entity {
    let up = up_at(world, planet, at).unwrap_or(Vec3::Y);
    let turn = Quat::between(Vec3::Y, up) * Quat::around(Vec3::Y, seed as u8 as f32 * 0.0245);
    let who = world.spawn((Spot { at, turn: turn.normalized(), place: planet }, Behaves::new(kind, seed)));
    let own = |name: &str, or: f32| number(world, book(), who, name).unwrap_or(or);
    let (size, form) = (own("size", 1.0), own("form", 0.0) as u32);
    let color = Vec3::new(own("red", 1.0), own("green", 1.0), own("blue", 1.0));
    let model = if form == 1 { das_herds::Species::PACK.legs } else { das_herds::Species::START.legs };
    let legs = Legs {
        height: model.height * size,
        radius: (model.radius * size).max(0.15),
        eyes: model.eyes * size,
        step: 0.5,
        ..model
    };
    let body = Vec3::new(legs.radius * 2.0, legs.height, legs.radius * 2.0);
    let middle = Vec3::new(0.0, legs.height / 2.0, 0.0);
    world.insert(who, Collider { size: body, middle, form: form::CAPSULE, layers: layer::BODY });
    world.insert(who, legs);
    world.insert(who, Walker::default());
    world.insert(who, Creature { size, color, form });
    who
}
