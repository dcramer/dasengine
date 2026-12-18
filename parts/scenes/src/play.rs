//! What the server does.

use crate::{Acting, Scene, Scenes, Stage, Told, Watching};
use das_entity::{Entity, World};
use das_movement::Walker;
use das_place::Spot;

/// Words that a scene had for the rules.
#[derive(Clone, Debug, PartialEq)]
pub struct Cue {
    pub stage: Entity,
    pub words: String,
    /// Everybody who watches.
    pub watchers: Vec<Entity>,
}

/// Starts a scene at a spot. `cast` says who plays each of its actors. Whoever watches another scene leaves that one.
///
/// # Errors
/// If there is no such scene, or if somebody is missing. It says who.
pub fn begin(
    world: &mut World,
    scenes: &Scenes,
    name: &str,
    spot: Spot,
    watchers: &[Entity],
    cast: &[(&str, Entity)],
) -> Result<Entity, String> {
    let scene = scenes.called(name)?;
    let mut actors = Vec::new();
    for actor in &scene.actors {
        let who = cast.iter().find(|(name, who)| *name == actor.name && world.is_alive(*who));
        let Some((_, who)) = who else {
            return Err(format!("nobody plays {} in the scene {name}", actor.name));
        };
        if world.get::<Acting>(*who).is_some_and(|acting| world.has::<Stage>(acting.stage)) {
            return Err(format!("whoever should play {} is in another scene", actor.name));
        }
        actors.push(*who);
    }
    let stage = Stage { scene: scene.number, began: world.tick };
    let stage = world.spawn((spot, stage, Told::default()));
    for (who, actor) in actors.into_iter().zip(0..) {
        world.insert(who, Acting { stage, actor, ..Acting::default() });
    }
    for who in watchers {
        world.insert(*who, Watching { stage });
    }
    Ok(stage)
}

/// The scene that somebody watches.
pub fn watched_by(world: &World, player: Entity) -> Option<Entity> {
    world.get::<Watching>(player).map(|watching| watching.stage).filter(|stage| world.has::<Stage>(*stage))
}

/// Somebody has seen enough. Says whether that is allowed. When nobody is left, the scene ends in the next [`run`].
pub fn skip(world: &mut World, scenes: &Scenes, player: Entity) -> bool {
    let stage = watched_by(world, player).and_then(|stage| world.get::<Stage>(stage).copied());
    let free = stage.and_then(|stage| scenes.number(stage.scene)).is_some_and(|scene| !scene.whole);
    if free {
        world.remove::<Watching>(player);
    }
    free
}

/// Moves the actors of every scene, and says what is there for the rules to do. Call it once in each tick, and give the
/// seconds of a tick.
pub fn run(world: &mut World, scenes: &Scenes, seconds: f32) -> Vec<Cue> {
    let mut cues = Vec::new();
    let mut stages: Vec<(Entity, Stage)> = world.view::<&Stage>().map(|(at, stage)| (at, *stage)).collect();
    stages.sort_unstable_by_key(|(at, _)| *at);
    for (at, stage) in stages {
        let mut watchers: Vec<Entity> =
            world.view::<&Watching>().filter(|(_, one)| one.stage == at).map(|(who, _)| who).collect();
        watchers.sort_unstable();
        let (scene, spot) = (scenes.number(stage.scene), world.get::<Spot>(at).copied());
        let (Some(scene), Some(spot)) = (scene, spot) else {
            // The text has changed since this world was saved.
            end(world, at);
            continue;
        };
        let time = world.tick.wrapping_sub(stage.began) as f32 * seconds;
        let over = time >= scene.seconds || watchers.is_empty();
        let time = if over { scene.seconds } else { time };
        act(world, scene, at, &spot, time, if over { 0.0 } else { seconds });
        let told = world.get_or_default::<Told>(at).count as usize;
        #[cfg(not(fault = "whoever_skips_misses_what_happens"))]
        let new: Vec<&String> = scene
            .tells
            .iter()
            .skip(told)
            .take_while(|(when, _)| *when <= time)
            .map(|(_, words)| words)
            .collect();
        #[cfg(fault = "whoever_skips_misses_what_happens")]
        let new: Vec<&String> = if watchers.is_empty() {
            Vec::new()
        } else {
            scene
                .tells
                .iter()
                .skip(told)
                .take_while(|(when, _)| *when <= time)
                .map(|(_, words)| words)
                .collect()
        };
        if !new.is_empty() {
            world.insert(at, Told { count: (told + new.len()) as u32 });
        }
        cues.extend(new.into_iter().map(|words| Cue {
            stage: at,
            words: words.clone(),
            watchers: watchers.clone(),
        }));
        if over {
            end(world, at);
        }
    }
    cues
}

/// Puts everybody where the text has them. `seconds` is 0 for those who stand still from now on.
fn act(world: &mut World, scene: &Scene, stage: Entity, spot: &Spot, time: f32, seconds: f32) {
    let mut cast: Vec<(Entity, u32)> = world
        .view::<&Acting>()
        .filter(|(_, acting)| acting.stage == stage)
        .map(|(who, acting)| (who, acting.actor))
        .collect();
    cast.sort_unstable();
    for (who, actor) in cast {
        let Some(actor) = scene.actors.get(actor as usize) else { continue };
        let (at, turn) = actor.spot(time);
        let new = Spot {
            at: spot.at + spot.turn.turn(at).wide(),
            turn: (spot.turn * turn).normalized(),
            place: spot.place,
        };
        if world.get::<Spot>(who) != Some(&new) {
            world.insert(who, new);
        }
        // For their legs.
        if let Some(walker) = world.get::<Walker>(who).copied() {
            let before = actor.spot(time - seconds).0;
            let velocity =
                if seconds > 0.0 { spot.turn.turn(at - before) / seconds } else { das_math::Vec3::ZERO };
            let new = Walker { velocity, pitch: 0.0, ..walker };
            if new != walker {
                world.insert(who, new);
            }
        }
    }
}

fn end(world: &mut World, stage: Entity) {
    let watching: Vec<Entity> =
        world.view::<&Watching>().filter(|(_, one)| one.stage == stage).map(|(who, _)| who).collect();
    let acting: Vec<Entity> =
        world.view::<&Acting>().filter(|(_, one)| one.stage == stage).map(|(who, _)| who).collect();
    watching.into_iter().for_each(|who| _ = world.remove::<Watching>(who));
    acting.into_iter().for_each(|who| _ = world.remove::<Acting>(who));
    world.despawn(stage);
}
