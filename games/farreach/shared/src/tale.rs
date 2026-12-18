//! The keeper, bags and tasks: what the server and the browser both know of them.

use das_bonuses::Bonus;
use das_entity::{Entity, World, component};
use das_items::{Catalog, Slot, Trade};
use das_movement::Walker;
use das_place::Spot;
use das_stories::{Story, Tally, Task};
use std::sync::LazyLock;

component! {
    /// Somebody to talk with.
    pub struct Keeper: nearby {}

    /// Somebody who works on a station. What they do is in `das_residents::Doing`.
    pub struct Crew: nearby {}

    /// Things can be made next to it.
    pub struct Bench: nearby {}
}

/// Every item and recipe.
pub static ITEMS: LazyLock<Catalog> = LazyLock::new(|| {
    let text = include_str!("../story/farreach.items");
    Catalog::read(text).unwrap_or_else(|problem| panic!("story/farreach.items: {problem}"))
});
/// Every task, and what the keeper says.
pub static STORY: LazyLock<Story> = LazyLock::new(|| {
    let text = include_str!("../story/farreach.story");
    Story::read(text).unwrap_or_else(|problem| panic!("story/farreach.story: {problem}"))
});

/// Seconds of a tick.
pub const TICK: f32 = 1.0 / <crate::Farreach as das_game::Game>::TICKS_PER_SECOND as f32;

/// What people can watch.
pub static SCENES: LazyLock<das_scenes::Scenes> = LazyLock::new(|| {
    let text = include_str!("../story/farreach.scenes");
    das_scenes::Scenes::read(text).unwrap_or_else(|problem| panic!("story/farreach.scenes: {problem}"))
});

/// What the crew does at which hour.
pub static ROUTINES: LazyLock<das_residents::Book> = LazyLock::new(|| {
    let text = include_str!("../story/farreach.routines");
    das_residents::Book::read(text).unwrap_or_else(|problem| panic!("story/farreach.routines: {problem}"))
});

/// Values that bonuses change.
pub mod value {
    /// How hard the jets of a suit push.
    pub const JETS: u16 = 1;
    /// How much somebody can carry.
    pub const ARMS: u16 = 2;
}

/// What a player chose in a menu, as one number of the input. A browser can send any, so the server checks all of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Order {
    None,
    /// An answer, by its number.
    Say(usize),
    /// Ends the talk, or the scene that they watch.
    Leave,
    /// Makes something, by the place of its recipe.
    Make(usize),
    /// From one slot of the bag to another.
    Move(usize, usize),
    /// Asks whoever is next to them to trade, or says yes.
    Trade,
    /// Puts so many of what is in a slot on the table.
    Offer(usize, usize),
    /// Agrees to what is on the table, by the last digits of its version.
    Agree(usize),
    /// Ends the trade.
    NoTrade,
}

impl Order {
    pub fn packed(self) -> u32 {
        let put = |kind: u32, a: usize, b: usize| kind << 24 | (a as u32 & 0xfff) << 12 | b as u32 & 0xfff;
        match self {
            Self::None => 0,
            Self::Say(answer) => put(1, answer, 0),
            Self::Leave => put(2, 0, 0),
            Self::Make(recipe) => put(3, recipe, 0),
            Self::Move(from, to) => put(4, from, to),
            Self::Trade => put(5, 0, 0),
            Self::Offer(slot, count) => put(6, slot, count),
            Self::Agree(version) => put(7, version, 0),
            Self::NoTrade => put(8, 0, 0),
        }
    }

    pub fn from_packed(all: u32) -> Self {
        let (a, b) = ((all >> 12 & 0xfff) as usize, (all & 0xfff) as usize);
        match all >> 24 {
            1 => Self::Say(a),
            2 => Self::Leave,
            3 => Self::Make(a),
            4 => Self::Move(a, b),
            5 => Self::Trade,
            6 => Self::Offer(a, b),
            7 => Self::Agree(a),
            8 => Self::NoTrade,
            _ => Self::None,
        }
    }
}

pub fn register(world: &mut World) {
    das_items::register(world);
    das_bonuses::register(world);
    das_stories::register(world);
    das_scenes::register(world);
    world.register::<Keeper>();
    world.register::<Bench>();
    world.register::<Crew>();
    das_residents::register(world);
}

/// How far an arm reaches to a keeper or a bench, in metres.
const ARM: f64 = 3.2;

/// The nearest `T` that somebody can reach.
pub fn near<T: das_entity::Component>(world: &World, who: Entity) -> Option<Entity> {
    let here = world.get::<Spot>(who)?;
    let all = world.view::<(&T, &Spot)>().filter(|(_, (_, spot))| spot.place == here.place);
    let all = all.map(|(thing, (_, spot))| (thing, spot.at.distance(here.at)));
    all.filter(|(_, far)| *far < ARM)
        .min_by(|a, b| a.1.total_cmp(&b.1).then(a.0.cmp(&b.0)))
        .map(|(thing, _)| thing)
}

/// Whoever is near enough to trade with. If somebody has asked already, them.
pub fn partner(world: &World, who: Entity) -> Option<Entity> {
    if let Some(own) = world.get::<Trade>(who) {
        return Some(own.with);
    }
    let here = world.get::<Spot>(who)?;
    let all = world.view::<(&Walker, &Spot)>();
    let all = all.filter(|(other, (_, spot))| *other != who && spot.place == here.place);
    let all = all.map(|(other, (_, spot))| (other, spot.at.distance(here.at))).filter(|(_, far)| *far < ARM);
    all.min_by(|a, b| a.1.total_cmp(&b.1).then(a.0.cmp(&b.0))).map(|(other, _)| other)
}

/// Whether two people are near enough to go on with a trade.
pub fn within_reach(world: &World, a: Entity, b: Entity) -> bool {
    let (Some(a), Some(b)) = (world.get::<Spot>(a), world.get::<Spot>(b)) else { return false };
    a.place == b.place && a.at.distance(b.at) < ARM + 1.0
}

/// Answers what the story asks: `has stone 10`, and `told storm-light 1` for a task that is at that step.
pub fn asks(world: &World, who: Entity, words: &str) -> bool {
    let words: Vec<&str> = words.split(' ').collect();
    let &[what, name, number] = &words[..] else { return false };
    let Ok(number) = number.parse::<u32>() else { return false };
    match what {
        "has" => ITEMS.number(name).is_ok_and(|kind| das_items::count(world, who, kind) >= number),
        "told" => STORY.number(name).is_ok_and(|task| {
            das_stories::open(world, &STORY, who)
                .any(|(text, step)| text.number == task && step as u32 >= number)
        }),
        _ => false,
    }
}

/// Copies everything that is kept about somebody's bag and tasks, for when they are away.
pub fn copy(world: &mut World, from: Entity, to: Entity) {
    let (slots, bonuses) = (world.list::<Slot>(from).to_vec(), world.list::<Bonus>(from).to_vec());
    let (tasks, tallies) = (world.list::<Task>(from).to_vec(), world.list::<Tally>(from).to_vec());
    world.list_set(to, &slots);
    world.list_set(to, &bonuses);
    world.list_set(to, &tasks);
    world.list_set(to, &tallies);
}
