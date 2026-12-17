//! Digging holes and filling them. Only the server does this. The browser hears about it and works out the same.

use crate::{
    Exposed, Grown, Lands, NextStroke, Region, Shell, Stroke,
    shell::{FELLED, HIGHEST_FILL, REGION, middle_of, region_of},
};
use das_entity::{Entity, World};
use das_math::DVec3;
use das_physics::Ground;
use das_place::{Extent, Spot};
use std::{collections::BTreeMap, sync::Arc};

/// The largest radius of a hole, in metres. Larger ones take several.
pub const DEEPEST_STROKE: f32 = 8.0;
const SMALLEST: f32 = 0.5;
/// A region holds no more than this many. By then it is nothing but holes.
const MOST: usize = 1000;
/// Holes sit on a fine grid, so that digging at the same spot again makes no new one.
const STEP: f64 = 0.125;

/// What digging or filling did.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Changed {
    /// Cubic metres of each matter that were taken out, or that were put in. By [`Matter::number`](crate::Matter).
    pub matters: BTreeMap<u16, f32>,
}

impl Changed {
    /// Cubic metres of everything together.
    pub fn total(&self) -> f32 {
        self.matters.values().sum()
    }
}

/// Takes a ball out of the ground around a point in a place. Everyone sees it, and physics knows about it from the
/// next tick on. If there was nothing to take out, nothing happens, and that is no error.
pub fn dig(world: &mut World, place: Entity, at: DVec3, radius: f32) -> Result<Changed, String> {
    change(world, place, at, radius, 0)
}

/// Fills a ball of space around a point with some matter.
pub fn fill(
    world: &mut World,
    place: Entity,
    at: DVec3,
    radius: f32,
    matter: u16,
) -> Result<Changed, String> {
    if matter == 0 || matter == FELLED {
        return Err(
            "fill needs the number of a matter from the recipe, and 0 is none. Use dig to make a hole"
                .to_owned(),
        );
    }
    change(world, place, at, radius, matter)
}

fn change(world: &mut World, place: Entity, at: DVec3, radius: f32, matter: u16) -> Result<Changed, String> {
    let lands = world.derived_before::<Lands>();
    let shell = lands.as_ref().and_then(|lands| lands.of(place)).cloned().ok_or_else(|| {
        format!(
            "{place:?} has no ground. Give it one with Recipe::put, and call das_ground::prepare in Game::prepare"
        )
    })?;
    if !at.is_finite() || !(SMALLEST..=DEEPEST_STROKE).contains(&radius) {
        return Err(format!(
            "the radius is {radius}, and must be from {SMALLEST} to {DEEPEST_STROKE} metres"
        ));
    }
    let above = shell.above_first(at);
    let land = shell.field().recipe().land;
    if matter == 0 && -above + radius > land.diggable {
        return Err(format!(
            "nobody can dig deeper than {} metres here. Land.diggable sets that",
            land.diggable
        ));
    }
    if matter > 0 && above + radius > HIGHEST_FILL {
        return Err(format!("nobody can fill higher than {HIGHEST_FILL} metres above the first surface"));
    }
    let round = |x: f64| (x / STEP).round() * STEP;
    let at = DVec3::new(round(at.x), round(at.y), round(at.z));
    let radius = (f64::from(radius) / STEP).round() as f32 * STEP as f32;
    let changed = count(&shell, at, radius, matter);
    if changed.matters.is_empty() {
        return Ok(changed);
    }
    let holder = holder(world, &shell, place, at);
    let new = (at - middle_of(region_of(at))).narrow();
    // What lies all inside the new one makes no difference any more.
    let mut index = 0;
    while let Some(old) = world.list::<Stroke>(holder).get(index) {
        #[cfg(not(fault = "old_holes_come_back"))]
        let covered = old.at.distance(new) + old.radius + 0.3 < radius;
        #[cfg(fault = "old_holes_come_back")]
        let covered = old.at.distance(new) < radius;
        if covered {
            world.list_remove::<Stroke>(holder, index);
        } else {
            index += 1;
        }
    }
    write_down(world, place, holder, Stroke { at: new, radius, matter, ..Stroke::default() })?;
    Ok(changed)
}

/// Takes away the tree, bush or stone that stands nearest to a point, if there is one within `reach` metres. Says what
/// it was, so that the game can let a trunk fall over there.
pub fn fell(world: &mut World, place: Entity, at: DVec3, reach: f32) -> Result<Option<Grown>, String> {
    let lands = world.derived_before::<Lands>();
    let Some(shell) = lands.as_ref().and_then(|lands| lands.of(place)).cloned() else {
        return Err(format!("{place:?} has no ground, so nothing grows there"));
    };
    let Some(found) = shell.nearest_grown(at, reach) else { return Ok(None) };
    let holder = holder(world, &shell, place, found.foot);
    let from = middle_of(region_of(found.foot));
    let new = (found.foot - from).narrow();
    // Twice in one tick, before anyone has worked out that it is gone.
    if world.list::<Stroke>(holder).iter().any(|old| old.matter == FELLED && old.at.distance(new) < 0.01) {
        return Ok(None);
    }
    write_down(
        world,
        place,
        holder,
        Stroke { at: new, radius: SMALLEST, matter: FELLED, ..Stroke::default() },
    )?;
    Ok(Some(found))
}

fn write_down(world: &mut World, place: Entity, holder: Entity, stroke: Stroke) -> Result<(), String> {
    if world.list::<Stroke>(holder).len() >= MOST {
        return Err(format!(
            "{MOST} changes in one place are enough. Go somewhere else, or make larger holes"
        ));
    }
    let next = world.get_or_default::<NextStroke>(place).order;
    world.insert(place, NextStroke { order: next + 1 });
    world.list_push(holder, Stroke { order: next, ..stroke });
    Ok(())
}

/// Who keeps the strokes around a point.
pub(crate) fn holder(world: &mut World, shell: &Shell, place: Entity, at: DVec3) -> Entity {
    let key = region_of(at);
    let holder = shell.holder(key).filter(|holder| world.is_alive(*holder)).or_else(|| {
        // It may be so new that nobody has worked it out yet.
        let wanted = Region { x: key[0], y: key[1], z: key[2] };
        let mut all = world.view::<(&Region, &Spot)>();
        all.find(|(_, (region, spot))| **region == wanted && spot.place == place).map(|(holder, _)| holder)
    });
    holder.unwrap_or_else(|| {
        let spot = Spot { at: middle_of(key), place, ..Spot::default() };
        let region = Region { x: key[0], y: key[1], z: key[2] };
        world.spawn((spot, region, Extent { radius: REGION as f32 * 0.87 }))
    })
}

/// How much there is to take out or to fill.
fn count(shell: &Arc<Shell>, at: DVec3, radius: f32, matter: u16) -> Changed {
    let field = shell.field();
    let step = (radius / 5.0).max(0.2);
    let steps = (radius / step).ceil() as i32;
    let mut spots: Vec<Exposed> = Vec::new();
    for x in -steps..=steps {
        for y in -steps..=steps {
            for z in -steps..=steps {
                let off = das_math::Vec3::new(x as f32, y as f32, z as f32) * step;
                if off.length() > radius {
                    continue;
                }
                let there = at + off.wide();
                let (distance, _) = shell.distance(there);
                // What is there already does not count twice.
                if (distance < 0.0) == (matter == 0) {
                    let height = field.grid.locate(there).height as f32;
                    spots.push(Exposed { at: there, level: 1.0, height, depth: -shell.above_first(there) });
                }
            }
        }
    }
    let one = step * step * step;
    let mut changed = Changed::default();
    if matter > 0 {
        if !spots.is_empty() {
            changed.matters.insert(matter, one * spots.len() as f32);
        }
        return changed;
    }
    let reach = f64::from(radius) + 0.5;
    let reach = DVec3::new(reach, reach, reach);
    let strokes = shell.strokes(at - reach, at + reach, 0.5);
    let matters = &field.recipe().matters;
    for shares in field.shares(&spots, &strokes) {
        for (matter, share) in matters.iter().zip(shares).filter(|(_, share)| *share > 0.0) {
            *changed.matters.entry(matter.number).or_default() += share * one;
        }
        if matters.is_empty() {
            *changed.matters.entry(0).or_default() += one;
        }
    }
    changed
}
