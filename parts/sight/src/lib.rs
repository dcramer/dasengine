//! Who has seen whom, for games with sides that hide from each other.
//!
//! A server that sends everything lets cheats see through walls. So [`look`] finds out in every tick what each side can
//! see, and [`knows`] says whether a player may be told about something.
//!
//! ```text
//! // In every tick, with everything that can be seen or that sees:
//! das_sight::look(world, &things, &Sight::default());
//!
//! // In the game's rules:
//! fn may_know(world: &World, player: Entity, thing: Entity) -> bool {
//!     das_sight::knows(world, side_of(player), thing)
//! }
//! ```
//!
//! It is made for hundreds on each side. Most of what was seen a moment ago is seen again by the same eye, so that one is
//! asked first. Whoever is still hidden needs an answer from everyone near, and those questions go to several cores.

use das_entity::{Entity, World, ask_all, component};
use das_math::{DVec3, Vec3};
use das_physics::{Space, What, layer};
use das_place::{Spot, up_at};

/// The highest number of a side. 0 is nobody's.
pub const SIDES: usize = 4;

component! {
    /// When each side last saw something. 0 for never.
    pub struct Seen {
        /// Who saw it last. They are asked first the next time.
        eye_1: Entity = Entity::NONE,
        eye_2: Entity = Entity::NONE,
        eye_3: Entity = Entity::NONE,
        eye_4: Entity = Entity::NONE,
        tick_1: u32 = 0,
        tick_2: u32 = 0,
        tick_3: u32 = 0,
        tick_4: u32 = 0,
        /// It stays known until so many ticks later.
        kept: u32 = 0,
        spare: u32 = 0,
    }
}

impl Seen {
    fn by(&self, side: u32) -> (Entity, u32) {
        match side {
            1 => (self.eye_1, self.tick_1),
            2 => (self.eye_2, self.tick_2),
            3 => (self.eye_3, self.tick_3),
            4 => (self.eye_4, self.tick_4),
            _ => (Entity::NONE, 0),
        }
    }

    fn set(&mut self, side: u32, eye: Entity, tick: u32) {
        match side {
            1 => (self.eye_1, self.tick_1) = (eye, tick),
            2 => (self.eye_2, self.tick_2) = (eye, tick),
            3 => (self.eye_3, self.tick_3) = (eye, tick),
            4 => (self.eye_4, self.tick_4) = (eye, tick),
            _ => {}
        }
    }

    pub fn is_known(&self, side: u32, tick: u32) -> bool {
        let (_, seen) = self.by(side);
        seen > 0 && seen + self.kept >= tick
    }
}

/// How well everyone sees.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sight {
    /// How far anyone sees, in metres.
    pub far: f32,
    /// Closer than this, everyone hears everyone, also through walls.
    pub heard: f32,
    /// Everyone looks about once in so many ticks.
    pub every: u32,
    /// What was seen stays known for so many ticks, so that nobody flickers at a corner.
    pub kept: u32,
    /// So many metres beside something count as well. Whoever is about to come round a corner is then known in time, before
    /// a slow connection has told about it.
    pub beside: f32,
    /// What blocks the view: [`layer`]s.
    pub blocks: u32,
}

impl Default for Sight {
    fn default() -> Self {
        Self { far: 60.0, heard: 5.0, every: 5, kept: 40, beside: 0.9, blocks: layer::SOLID }
    }
}

/// Something that can be seen, that can see, or both.
#[derive(Clone, Copy, Debug)]
pub struct Thing {
    pub who: Entity,
    /// From 1 to [`SIDES`]. What belongs to nobody needs no hiding.
    pub side: u32,
    /// Its place, and the point it looks from and that others look for.
    pub eye: Spot,
    /// Half its width in metres.
    pub wide: f32,
    pub sees: bool,
}

pub fn register(world: &mut World) {
    world.register::<Seen>();
}

/// Whether a side knows where something is now. What was never looked for is no secret.
pub fn knows(world: &World, side: u32, thing: Entity) -> bool {
    world.get::<Seen>(thing).is_none_or(|seen| seen.is_known(side, world.tick))
}

/// Whether a side has really seen something lately. The same as [`knows`], but what was never looked for is not known.
pub fn has_seen(world: &World, side: u32, thing: Entity) -> bool {
    world.get::<Seen>(thing).is_some_and(|seen| seen.is_known(side, world.tick))
}

/// Something is a stranger again, as after coming back to life somewhere else.
pub fn forget(world: &mut World, thing: Entity) {
    if world.has::<Seen>(thing) {
        world.insert(thing, Seen::default());
    }
}

/// Whether nothing solid is between two points. `but` are the two that look at each other.
pub fn is_clear(world: &World, space: &Space, from: &Spot, to: &Spot, but: [Entity; 2], blocks: u32) -> bool {
    let way = das_place::offset(world, from, to);
    space.is_clear(world, from, way, What::layers(blocks), &but)
}

/// Lets everyone look about. Call it once in every tick.
pub fn look(world: &mut World, things: &[Thing], sight: &Sight) {
    let space = world.derived::<Space>();
    // In the order of their ids, to find one quickly, and so that the order they came in makes no difference.
    let mut things = things.to_vec();
    #[cfg(not(fault = "the_order_in_the_list_matters"))]
    things.sort_by_key(|thing| thing.who);
    let mut eyes: [Vec<&Thing>; SIDES + 1] = Default::default();
    let turn =
        |who: Entity| (who.to_bits() as u32).wrapping_add(world.tick).is_multiple_of(sight.every.max(1));
    for thing in things.iter().filter(|thing| thing.sees && turn(thing.who)) {
        if let Some(side) = eyes.get_mut(thing.side as usize) {
            side.push(thing);
        }
    }
    let sides = 1..=SIDES as u32;
    // A side without anyone who sees has seen nothing new. Most games have two sides.
    let looks: [bool; SIDES + 1] =
        std::array::from_fn(|side| things.iter().any(|thing| thing.sees && thing.side as usize == side));
    let mut questions = Vec::new();
    let mut strangers = Vec::new();
    for thing in things.iter().filter(|thing| sides.contains(&thing.side)) {
        let known = world.get::<Seen>(thing.who).copied();
        if known.is_none() {
            strangers.push(thing.who);
        }
        let seen = known.unwrap_or_default();
        for side in sides.clone().filter(|side| *side != thing.side && looks[*side as usize]) {
            let (eye, tick) = seen.by(side);
            // Known well enough for now.
            if tick == 0 || tick + sight.every <= world.tick {
                // Whoever saw it before looks again, whether it is their turn or not.
                let before = things.binary_search_by(|other| other.who.cmp(&eye)).ok().map(|at| &things[at]);
                questions.push((thing, side, before.filter(|other| other.side == side && other.sees)));
            }
        }
    }
    let answers = ask_all(&questions, |(thing, side, before)| {
        let mut wall = Entity::NONE;
        let mut sees = |eye: &Thing| sees(world, &space, eye, thing, sight, &mut wall);
        if let Some(eye) = before.filter(|eye| sees(eye)) {
            return Some(eye.who);
        }
        // The nearest sees it most likely.
        let mut near: Vec<(f32, &Thing)> = eyes[*side as usize]
            .iter()
            .map(|eye| (das_place::offset(world, &eye.eye, &thing.eye).length_squared(), *eye))
            .filter(|(far, _)| *far <= sight.far * sight.far)
            .collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.who.cmp(&b.1.who)));
        near.iter().find(|(_, eye)| sees(eye)).map(|(_, eye)| eye.who)
    });
    let (tick, kept) = (world.tick.max(1), sight.kept);
    #[cfg(fault = "nobody_is_forgotten")]
    let kept = kept * 1000;
    // Everything that can hide gets one, also if nobody has seen it yet. Without one it would be no secret.
    for who in strangers {
        world.insert(who, Seen { kept, ..Seen::default() });
    }
    for ((thing, side, _), eye) in questions.iter().zip(answers) {
        let had = world.get::<Seen>(thing.who).copied();
        let mut seen = had.unwrap_or_default();
        seen.kept = kept;
        if let Some(eye) = eye {
            seen.set(*side, eye, tick);
        }
        if had != Some(seen) {
            world.insert(thing.who, seen);
        }
    }
}

/// Whether one can see another. A step to each side of it counts too. `wall` is what was in the way the last time, and
/// most likely is again.
fn sees(world: &World, space: &Space, eye: &Thing, thing: &Thing, sight: &Sight, wall: &mut Entity) -> bool {
    let way = das_place::offset(world, &eye.eye, &thing.eye);
    let far = way.length();
    if far > sight.far {
        return false;
    }
    if far < sight.heard {
        return true;
    }
    let up = up_at(world, eye.eye.place, eye.eye.at).unwrap_or(Vec3::Y);
    let side = way.cross(up).direction_or(Vec3::X) * (thing.wide + sight.beside);
    #[cfg(fault = "nobody_comes_round_a_corner")]
    let side = side * 0.0;
    let but = [eye.who, thing.who];
    [Vec3::ZERO, side, -side].into_iter().any(|off| {
        let what = What::layers(sight.blocks);
        match space.blocker(world, &eye.eye, way + off, what, &but, *wall) {
            Some(blocker) => *wall = blocker,
            None => return true,
        }
        false
    })
}

/// The point at a part of the height of something that stands at a spot. For [`Thing::eye`].
pub fn eye_of(spot: &Spot, high: f32) -> Spot {
    let up: DVec3 = spot.turn.turn(Vec3::new(0.0, high, 0.0)).wide();
    Spot { at: spot.at + up, ..*spot }
}
