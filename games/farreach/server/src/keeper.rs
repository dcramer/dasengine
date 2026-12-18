//! The keeper of the station, with things to do and a bench to make things.

use das_bonuses::{Bonus, value as worth};
use das_entity::{Entity, World};
use das_game::{Shape, material};
use das_items::{Bag, Trade, cancel, give, make, shift, take, work};
use das_math::{DVec3, Quat, Vec3};
use das_movement::{Legs, Walker};
use das_net::{announce, announce_to};
use das_physics::{Collider, form, layer};
use das_place::Spot;
use das_scenes::Acting;
use das_stories::{News, Talking, answer, begin, stop, tell};
use farreach_shared::{
    Noise, Note, Ordered, Suit, noise,
    tale::{Bench, ITEMS, Keeper, Order, SCENES, STORY, asks, near, partner, value, within_reach},
    why,
};

/// Kilograms that somebody can carry, and how hard their jets push, before anybody helps them.
pub const CARRIES: f32 = 60.0;
const JETS: f32 = 6.0;
/// Where the keeper stands on the station.
const HOME: DVec3 = DVec3::new(-4.6, 0.5, -1.0);

pub fn settle(world: &mut World, station: Entity) {
    let size = Vec3::new(0.7, 1.7, 0.7);
    let middle = Vec3::new(0.0, 0.85, 0.0);
    let spot = |x: f64, y: f64, z: f64| Spot {
        at: DVec3::new(x, y, z),
        place: station,
        // Towards where people arrive.
        turn: Quat::around(Vec3::Y, -std::f32::consts::FRAC_PI_2),
    };
    let look = Suit { color: Vec3::new(1.0, 0.60, 0.30) };
    let body = Collider { size, middle, form: form::CAPSULE, layers: layer::SOLID };
    world.spawn((spot(HOME.x, HOME.y, HOME.z), look, body, Keeper {}, Walker::default()));
    let size = Vec3::new(2.0, 0.82, 0.8);
    let look = Shape {
        size,
        rounding: 0.03,
        color: Vec3::new(0.34, 0.36, 0.38),
        roughness: 0.45,
        metal: 1.0,
        material: material::WORN,
        ..Shape::default()
    };
    world.spawn((spot(-6.2, 0.91, -1.0), look, Collider { size, ..Collider::default() }, Bench {}));
}

/// Somebody next to the keeper wants to talk, or has enough of it.
pub fn greet(world: &mut World, player: Entity) {
    if world.has::<Talking>(player) {
        stop(world, player);
    } else if let Some(keeper) = near::<Keeper>(world, player).filter(|keeper| !world.has::<Acting>(*keeper))
    {
        let _ = begin(world, &STORY, player, keeper, "keeper");
    }
}

/// Something for the bag. What does not fit is left behind.
pub fn found(world: &mut World, player: Entity, name: &str, count: u32) {
    let Ok(kind) = ITEMS.number(name) else { return };
    if count > 0 && give(world, &ITEMS, player, kind, count) > 0 {
        announce_to(world, player, Note { why: why::TOO_FULL });
    }
}

/// Brings what somebody can do in line with the bonuses they have.
pub fn fit(world: &mut World, player: Entity) {
    let (jets, arms) = (worth(world, player, value::JETS, JETS), worth(world, player, value::ARMS, CARRIES));
    if let Some(mut legs) = world.get_mut::<Legs>(player) {
        legs.thrust = jets;
    }
    if let Some(mut bag) = world.get_mut::<Bag>(player) {
        bag.most = arms;
    }
}

/// The keeper shows somebody around. Everybody else who talks with them has to wait.
fn show_around(world: &mut World, player: Entity) {
    let Some(keeper) = near::<Keeper>(world, player) else { return };
    let Some(place) = world.get::<Spot>(keeper).map(|spot| spot.place) else { return };
    let talking = world.view::<&Talking>().filter(|(_, talking)| talking.with == keeper);
    for who in talking.map(|(who, _)| who).collect::<Vec<_>>() {
        stop(world, who);
    }
    let set = Spot { place, ..Spot::default() };
    if let Err(problem) = das_scenes::begin(world, &SCENES, "around", set, &[player], &[("keeper", keeper)]) {
        eprintln!("the keeper cannot show anybody around: {problem}");
    }
}

pub fn live(world: &mut World, seconds: f32) {
    // This scene has no words for the rules.
    das_scenes::run(world, &SCENES, seconds);
    for Ordered { player, order } in world.hear::<Ordered>() {
        carry_out(world, player, order);
    }
    for made in work(world, &ITEMS) {
        let recipe = &ITEMS.recipes[made.recipe];
        for (kind, count) in &recipe.makes {
            let name = ITEMS.item(*kind).map_or("", |item| item.name.as_str());
            happened(world, made.who, &format!("{name}-made"), *count);
        }
        if let Some(spot) = world.get::<Spot>(made.who).copied() {
            announce(world, spot, 40.0, Entity::NONE, Noise { what: noise::BUILT, loud: 0.7 });
        }
        if !made.left.is_empty() {
            announce_to(world, made.who, Note { why: why::TOO_FULL });
        }
    }
    das_items::watch(world, within_reach);
    // Whoever walks away has stopped talking, and lets go of what was on the bench.
    let talking: Vec<Entity> = world.view::<&Talking>().map(|(who, _)| who).collect();
    for who in talking.into_iter().filter(|who| near::<Keeper>(world, *who).is_none()).collect::<Vec<_>>() {
        stop(world, who);
    }
    let making: Vec<Entity> = world.view::<&das_items::Making>().map(|(who, _)| who).collect();
    for who in making.into_iter().filter(|who| near::<Bench>(world, *who).is_none()).collect::<Vec<_>>() {
        cancel(world, &ITEMS, who);
    }
}

fn carry_out(world: &mut World, player: Entity, order: Order) {
    match order {
        Order::None => {}
        Order::Leave => {
            if !das_scenes::skip(world, &SCENES, player) {
                stop(world, player);
            }
        }
        Order::Say(number) => {
            let does = answer(world, &STORY, player, number, |world, words| asks(world, player, words));
            for words in does.unwrap_or_default() {
                obey(world, player, &words);
            }
        }
        Order::Make(recipe) => {
            let at: &[&str] = if near::<Bench>(world, player).is_some() { &["bench"] } else { &[] };
            if make(world, &ITEMS, player, recipe, at, 60.0).is_err() {
                announce_to(world, player, Note { why: why::CANNOT_MAKE });
            }
        }
        Order::Move(from, to) => {
            let _ = shift(world, &ITEMS, (player, from), (player, to), u16::MAX);
        }
        Order::Trade => {
            let Some(other) = partner(world, player) else { return };
            let new = !world.has::<Trade>(player);
            if das_items::ask(world, player, other).is_ok() && new {
                announce_to(world, other, Note { why: why::WANTS_TO_TRADE });
            }
        }
        Order::Offer(slot, count) => {
            let _ = das_items::offer(world, player, slot, u16::try_from(count).unwrap_or(u16::MAX));
        }
        Order::Agree(seen) => {
            let Some(own) = world.get::<Trade>(player).copied() else { return };
            // The input has room for the last digits only.
            if own.version as usize & 0xfff != seen {
                return;
            }
            match das_items::agree(world, &ITEMS, player, own.version) {
                Ok(true) => {
                    for who in [player, own.with] {
                        announce_to(world, who, Note { why: why::TRADED });
                    }
                }
                Ok(false) | Err(das_items::Why::Changed) => {}
                Err(_) => {
                    for who in [player, own.with] {
                        announce_to(world, who, Note { why: why::CANNOT_CARRY });
                    }
                }
            }
        }
        Order::NoTrade => das_items::leave(world, player),
    }
}

/// Words of the story for the game.
fn obey(world: &mut World, player: Entity, words: &str) {
    match words.split(' ').collect::<Vec<_>>()[..] {
        ["hand-over", name, count] => {
            let (Ok(kind), Ok(count)) = (ITEMS.number(name), count.parse()) else { return };
            if take(world, player, kind, count) {
                happened(world, player, &format!("{name}-given"), count);
            }
        }
        ["show-around"] => show_around(world, player),
        ["stronger-jets"] => {
            das_bonuses::give(world, player, Bonus { amount: 2.0, ..Bonus::times(value::JETS) })
        }
        ["stronger-arms"] => {
            das_bonuses::give(world, player, Bonus { amount: 2.0, ..Bonus::times(value::ARMS) })
        }
        _ => {}
    }
    fit(world, player);
}

fn happened(world: &mut World, player: Entity, what: &str, times: u32) {
    for news in tell(world, &STORY, player, what, times) {
        if let News::Done(_, then) = news {
            then.iter().for_each(|words| obey(world, player, words));
        }
    }
}

/// Every word that the story has for the game, for a test that it is understood.
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_game_understands_its_story() {
        let does = STORY.talks.iter().flat_map(|talk| &talk.parts).flat_map(|part| &part.answers);
        let does: Vec<&String> = does.flat_map(|answer| &answer.does).collect();
        for words in does.into_iter().chain(STORY.tasks.iter().flat_map(|task| &task.then)) {
            let words: Vec<&str> = words.split(' ').collect();
            let known = match words[..] {
                ["hand-over", name, count] => ITEMS.number(name).is_ok() && count.parse::<u32>().is_ok(),
                ["stronger-jets" | "stronger-arms" | "show-around"] => true,
                _ => false,
            };
            assert!(known, "nothing happens at: {words:?}");
        }
    }

    #[test]
    fn the_keeper_is_back_at_work_when_a_scene_is_over() {
        for scene in &SCENES.all {
            let keeper = scene.actors.iter().find(|actor| actor.name == "keeper").unwrap();
            for time in [0.0, scene.seconds] {
                let (at, turn) = keeper.spot(time);
                assert!((at.wide() - HOME).length() < 0.01, "{} at {time} s: {at:?}", scene.name);
                assert!(turn.forward().x > 0.98, "{} at {time} s: {:?}", scene.name, turn.forward());
            }
        }
    }
}
