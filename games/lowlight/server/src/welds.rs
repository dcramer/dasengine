//! See `lowlight_shared::welds`.

use das_combat::{Arms, Health, Hurt};
use das_doors::{Door, Leaf};
use das_entity::{Entity, World};
use das_math::{DVec3, Quat, Vec3};
use das_movement::{Legs, Walker, eyes};
use das_physics::{Collider, layer};
use das_place::Spot;
use lowlight_shared::{
    Blast, Player, WARDENS, Weld, map,
    welds::{BLAST, CUTS, CUTS_OLD, CUTTERS, HOLDS, LASTS, MOST, TAKES, before, blast, may_cut},
};

/// How deep a door is, and one that was sealed.
const THIN: f32 = 0.16;
const THICK: f32 = 0.9;
/// Seconds without a torch after which the next touch is a new one. So nobody cuts open what they have just closed.
const APART: f32 = 0.5;

/// Every torch that is on, and every seam that gets old.
pub fn work(world: &mut World, seconds: f32) {
    let all = world.view::<(&Player, &Arms, &Spot, &Walker, &Legs)>().filter(|(_, (_, arms, ..))| arms.held);
    let all: Vec<Entity> = all
        .filter_map(|(who, (_, _, spot, walker, legs))| {
            before(world, who, eyes(spot, walker, legs).turn.forward())
        })
        .collect();
    cut(world, &all, seconds);
    let mut touched: Vec<Entity> = all.into_iter().filter(|door| !world.has::<Blast>(*door)).collect();
    touched.sort();
    touched.dedup();
    let shut = world.view::<&Weld>().filter(|(_, weld)| weld.shut && !weld.old).count();
    for door in &touched {
        let weld = world.get::<Weld>(*door).copied().unwrap_or_default();
        let new = weld.rests > APART;
        let mut weld = Weld { rests: 0.0, ..weld };
        let cuts = if weld.old { CUTS_OLD } else { CUTS };
        if weld.shut {
            weld.cuts |= new;
            weld.done -= if weld.cuts { seconds / cuts } else { 0.0 };
        } else if shut < MOST && !weld.cuts {
            weld.done += seconds / TAKES;
            if weld.done >= 1.0 {
                weld = Weld { done: 1.0, shut: true, left: LASTS, holds: HOLDS, ..weld };
                can_be_hit(world, *door, true);
            }
        }
        world.insert(*door, weld);
    }
    let olds: Vec<_> = world.view::<&Weld>().map(|(door, weld)| (door, *weld)).collect();
    for (door, mut weld) in olds {
        if !touched.contains(&door) {
            weld.rests += seconds;
            // What is not finished cools and comes apart. A cut that is not finished closes again.
            weld.done += if weld.shut { seconds / CUTS } else { -seconds / TAKES };
        }
        if weld.shut && !weld.old {
            weld.left -= seconds;
        }
        weld.done = weld.done.min(1.0);
        let opens = weld.shut && (weld.done <= 0.0 || weld.left <= 0.0 || weld.holds <= 0.0);
        if opens {
            if weld.old {
                thicken(world, door, THIN);
            }
            can_be_hit(world, door, false);
        }
        if opens || weld.done <= 0.0 {
            // Whoever still holds the torch has to let go first.
            if touched.contains(&door) && weld.shut {
                world.insert(door, Weld { done: 0.0, shut: false, cuts: true, ..weld });
            } else if !touched.contains(&door) {
                world.remove::<Weld>(door);
            }
            continue;
        }
        world.insert(door, weld);
    }
}

/// Torches on the blast door. What they have cut stays cut.
fn cut(world: &mut World, touched: &[Entity], seconds: f32) {
    let Some((door, mut blast, _)) = blast(world) else { return };
    let torches = touched.iter().filter(|other| **other == door).count().min(CUTTERS);
    if torches > 0 && may_cut(world, WARDENS) {
        blast.cut += torches as f32 * seconds / BLAST;
        blast.rests = 0.0;
    } else if blast.rests < 100.0 {
        blast.rests += seconds;
    } else {
        return;
    }
    if blast.cut >= 1.0 {
        take_away(world, door);
    } else {
        world.insert(door, blast);
    }
}

/// What was sealed long ago is a wall as thick as the hull, until it is cut open.
fn thicken(world: &mut World, door: Entity, deep: f32) {
    for leaf in das_doors::leaves(world, door) {
        if let Some(mut solid) = world.get_mut::<das_physics::Collider>(leaf) {
            solid.size.z = deep;
        }
    }
}

fn take_away(world: &mut World, door: Entity) {
    for leaf in das_doors::leaves(world, door) {
        world.despawn(leaf);
    }
    world.despawn(door);
}

/// Shuts the den of the brood, for a new match.
pub fn shut_the_den(world: &mut World) {
    if let Some((door, ..)) = blast(world) {
        take_away(world, door);
    }
    let door = map::blast_door();
    let turn = Quat::around(Vec3::Y, door.quarters * std::f32::consts::FRAC_PI_2);
    let spot = Spot { at: door.at.wide(), turn, place: crate::station(world) };
    let who = das_doors::spawn(world, spot, Vec3::new(door.wide, door.high, THICK));
    if let Some(mut door) = world.get_mut::<Door>(who) {
        door.locked = true;
    }
    world.insert(who, Blast::default());
}

/// Weapons only reach what has health. How much of it is left is up to [`struck`].
fn can_be_hit(world: &mut World, door: Entity, can: bool) {
    for leaf in das_doors::leaves(world, door) {
        if let Some(mut solid) = world.get_mut::<Collider>(leaf) {
            solid.layers = if can { solid.layers | layer::BODY } else { solid.layers & !layer::BODY };
        }
        if can {
            world.insert(leaf, Health { now: HOLDS, most: HOLDS, ..Health::default() });
        } else {
            world.remove::<Health>(leaf);
        }
    }
}

/// As if somebody had finished it, for tests.
pub fn finish(world: &mut World, door: Entity, weld: Weld) {
    if weld.old {
        thicken(world, door, THICK);
    }
    world.insert(door, weld);
    can_be_hit(world, door, true);
}

/// A new match begins with open doors.
pub fn open(world: &mut World, door: Entity) {
    can_be_hit(world, door, false);
    world.remove::<Weld>(door);
}

/// Whether a door has to stay shut because of it, also while somebody is still at it.
pub fn holds(world: &World, door: Entity) -> bool {
    world.get::<Weld>(door).is_some_and(|weld| weld.done > 0.0)
}

/// Something hit a door. Returns whether it was one.
pub fn struck(world: &mut World, hurt: &Hurt) -> bool {
    let Some(door) = world.get::<Leaf>(hurt.who).map(|leaf| leaf.door) else { return false };
    if let Some(mut weld) = world.get_mut::<Weld>(door)
        && weld.shut
        && hurt.amount > 0.0
    {
        weld.holds -= hurt.amount;
    }
    true
}

/// How a door is locked now: by a weld, or because it is jammed.
pub fn lock(world: &mut World) {
    let changed: Vec<_> = world
        .view::<(&Door, &Spot)>()
        .map(|(who, (door, spot))| {
            (
                who,
                door.locked,
                world.has::<Blast>(who) || holds(world, who) || crate::mishaps::jams(world, spot.at),
            )
        })
        .filter(|(_, was, is)| was != is)
        .collect();
    for (who, _, is) in changed {
        if let Some(mut door) = world.get_mut::<Door>(who) {
            door.locked = is;
        }
    }
}

/// One half of the nearest door that is welded shut.
pub fn nearest_leaf(world: &World, from: DVec3, far: f64) -> Option<Entity> {
    let shut = world.view::<(&Weld, &Spot)>().filter(|(_, (weld, _))| weld.shut);
    let near = shut.map(|(door, (_, spot))| (spot.at.distance(from), door)).filter(|(off, _)| *off < far);
    let (_, door) = near.min_by(|a, b| a.0.total_cmp(&b.0))?;
    das_doors::leaves(world, door).first().copied()
}
