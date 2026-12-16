//! Trees that fall. A tree that stands costs nothing, because nobody stores it. When something breaks its trunk, it
//! becomes a thing of its own that falls over, rolls and can be pushed.

use crate::{Grown, Lands, Recipe, change::fell};
use das_entity::{Entity, World, component};
use das_forces::{Mass, Moving};
use das_math::{DVec3, Quat, Vec3};
use das_physics::{Collider, form};
use das_place::Spot;

component! {
    /// A tree that fell. Its spot is the middle of its trunk.
    pub struct Fallen: nearby {
        /// How large it is, compared with the recipe.
        size: f32 = 1.0,
        /// What it looks like. See [`Grown::form`].
        form: u32 = 0,
        /// Which line of the recipe of its place it comes from, from 0.
        which: u16 = 0,
        spare: u16 = 0,
    }

    /// When a fallen tree goes away.
    pub struct Rots {
        seconds: f32 = 0.0,
    }
}

/// Kilograms of a cubic metre of wood that just stood there.
const WOOD: f32 = 750.0;
/// Seconds that a trunk stays. Everyone nearby is sent every one of them.
const STAYS: f32 = 90.0;
/// Joules that break a square metre of trunk.
const BREAKS: f32 = 3.0e5;

impl Grown {
    /// How many joules it takes to break it. `None` for what is not a tree.
    pub fn strength(&self, recipe: &Recipe) -> Option<f32> {
        let growth = recipe.growths.get(usize::from(self.which))?;
        let radius = growth.trunk * self.size;
        (growth.trunk > 0.0 && growth.tall > growth.trunk * 6.0)
            .then_some(radius * radius * std::f32::consts::PI * BREAKS)
    }

    /// How a model stands that grows along `+Y`.
    pub fn stands(&self) -> Quat {
        Quat::between(Vec3::Y, self.up) * Quat::around(Vec3::Y, self.turn)
    }
}

/// Breaks the tree nearest to a point, if there is one within `reach` metres that `joules` can break. It falls the way
/// that `push` points. Returns the trunk. What is no tree, such as a stone, stays.
pub fn topple(
    world: &mut World,
    place: Entity,
    at: DVec3,
    reach: f32,
    push: Vec3,
    joules: f32,
) -> Result<Option<Entity>, String> {
    let lands = world.derived_before::<Lands>();
    let Some(shell) = lands.as_ref().and_then(|lands| lands.of(place)).cloned() else {
        return Err(format!("{place:?} has no ground, so no trees grow there"));
    };
    let field = shell.field().clone();
    let gives_way = |tree: &Grown| tree.strength(field.recipe()).is_some_and(|strength| strength <= joules);
    let Some(tree) = shell.nearest_that(at, reach, gives_way) else { return Ok(None) };
    #[cfg(not(fault = "a_fallen_tree_still_stands"))]
    let Some(tree) = fell(world, place, tree.foot, 0.05)? else { return Ok(None) };
    let growth = field.recipe().growths[usize::from(tree.which)];
    let (radius, tall) = (growth.trunk * tree.size, growth.tall * tree.size);
    let push = push - tree.up * push.dot(tree.up);
    let way = push.direction_or(tree.stands().turn(Vec3::X));
    let size = Vec3::new(radius * 2.0, tall, radius * 2.0);
    let collider = Collider { size, form: form::CAPSULE, ..Collider::default() };
    let kilograms = (radius * radius * std::f32::consts::PI * tall * WOOD).clamp(5.0, 20_000.0);
    // Just enough to get it over the edge of its stump. Its own weight does the rest.
    let lean = Quat::between(tree.up, (tree.up + way * 0.06).direction_or(tree.up));
    let turn = (lean * tree.stands()).normalized();
    let middle = tree.foot + (turn.turn(Vec3::Y) * (tall * 0.5) + tree.up * 0.05).wide();
    let tips = (push.length() / tall.max(1.0)).clamp(0.12, 1.2);
    let moving =
        Moving { velocity: way * (tips * tall * 0.5), spin: tree.up.cross(way) * tips, ..Moving::default() };
    let fallen = Fallen { size: tree.size, form: tree.form, which: tree.which, spare: 0 };
    // It drags its crown along, which nothing else knows about.
    let mass = Mass { kilograms, friction: 0.9, bounce: 0.0, drag: 0.35, ..Mass::default() };
    let spot = Spot { at: middle, place, turn };
    Ok(Some(world.spawn((spot, collider, mass, moving, fallen, Rots { seconds: STAYS }))))
}

/// Breaks every tree within `reach` metres of a point that `joules` can break, up to `most`, away from there.
pub fn topple_around(
    world: &mut World,
    place: Entity,
    at: DVec3,
    reach: f32,
    joules: f32,
    most: usize,
) -> usize {
    let lands = world.derived_before::<Lands>();
    let Some(shell) = lands.as_ref().and_then(|lands| lands.of(place)) else { return 0 };
    let recipe = shell.field().recipe();
    let mut taken: Vec<DVec3> = Vec::new();
    while taken.len() < most {
        // Nobody works out before the next tick that one is gone.
        let gives_way = |tree: &Grown| {
            tree.strength(recipe).is_some_and(|strength| strength <= joules) && !taken.contains(&tree.foot)
        };
        let Some(tree) = shell.nearest_that(at, reach, gives_way) else { break };
        let push = (tree.foot - at).narrow().direction_or(Vec3::X) * 6.0;
        taken.push(tree.foot);
        if topple(world, place, tree.foot, 0.05, push, joules).is_err() {
            break;
        }
    }
    taken.len()
}

/// Takes away trunks that have lain around for long enough. Call it once in every tick of the server.
pub fn rot(world: &mut World, seconds: f32) {
    let all: Vec<(Entity, Rots)> = world.view::<&Rots>().map(|(trunk, rots)| (trunk, *rots)).collect();
    for (trunk, rots) in all {
        if rots.seconds <= seconds {
            world.despawn(trunk);
        } else {
            world.insert(trunk, Rots { seconds: rots.seconds - seconds });
        }
    }
}
