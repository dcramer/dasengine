//! What happens when a machine no longer hangs together.

use crate::{Built, CameLoose, Machine, Machines, Part, PartOf, build::settle};
use das_entity::{Entity, World};
use das_place::{Place, Spot, cross_over};
use std::collections::{BTreeSet, HashMap};

/// Looks outwards from several parts at once. Where two searches meet they are one. A search that runs out has
/// found a piece of its own. So the cost depends on the smaller pieces, and not on the whole machine.
fn pieces(built: &Built, machines: &Machines, from: &[u32], anchored: bool) -> Vec<Vec<u32>> {
    struct Search {
        found: Vec<u32>,
        next: usize,
        /// Part of another one now.
        joined: Option<usize>,
        held: bool,
    }
    let mut owner: HashMap<u32, usize> = HashMap::new();
    let mut all: Vec<Search> = Vec::new();
    let is_held = |id: u32| anchored && built.part(id).is_some_and(|part| part.anchor);
    for id in from {
        if built.part(*id).is_some() && !owner.contains_key(id) {
            owner.insert(*id, all.len());
            all.push(Search { found: vec![*id], next: 0, joined: None, held: is_held(*id) });
        }
    }
    let root = |all: &[Search], mut one: usize| {
        while let Some(other) = all[one].joined {
            one = other;
        }
        one
    };
    let mut near = Vec::new();
    loop {
        let runs = |search: &Search| search.joined.is_none() && search.next < search.found.len();
        let open = |search: &Search| if anchored { runs(search) && !search.held } else { runs(search) };
        let running: Vec<usize> = (0..all.len()).filter(|i| open(&all[*i])).collect();
        // The last one that still goes on is the machine itself, unless something has to hold it.
        if running.len() <= usize::from(!anchored) {
            break;
        }
        for one in running {
            // A few steps each, in turn.
            for _ in 0..8 {
                if all[one].joined.is_some() || all[one].next >= all[one].found.len() {
                    break;
                }
                let id = all[one].found[all[one].next];
                all[one].next += 1;
                built.neighbours(machines, id, &mut near);
                for other in &near {
                    let Some(theirs) = owner.get(other).copied() else {
                        // This search may have joined another one a moment ago.
                        #[cfg(not(fault = "some_parts_are_forgotten"))]
                        let one = root(&all, one);
                        owner.insert(*other, one);
                        all[one].found.push(*other);
                        all[one].held |= is_held(*other);
                        continue;
                    };
                    let theirs = root(&all, theirs);
                    let mine = root(&all, one);
                    if theirs != mine {
                        // The earlier one takes over, with everything the other has yet to look at.
                        let (keep, end) = (theirs.min(mine), theirs.max(mine));
                        let done = all[end].next;
                        let mut found = std::mem::take(&mut all[end].found);
                        let rest = found.split_off(done);
                        let at = all[keep].next;
                        all[keep].found.splice(at..at, found);
                        all[keep].next += done;
                        all[keep].found.extend(rest);
                        all[keep].held |= all[end].held;
                        all[end].joined = Some(keep);
                    }
                }
            }
        }
    }
    let ended =
        |search: &Search| search.joined.is_none() && search.next >= search.found.len() && !search.held;
    let mut out: Vec<Vec<u32>> =
        all.iter().filter(|search| ended(search)).map(|search| search.found.clone()).collect();
    // If nothing would be left, the largest piece stays the machine.
    if out.iter().map(Vec::len).sum::<usize>() >= built.parts().len() {
        out.sort_by_key(Vec::len);
        out.pop();
    }
    out
}

pub(crate) fn come_apart(world: &mut World, machine: Entity, gone: &[u32], suspects: &[u32]) -> Vec<Entity> {
    let machines = world.refresh::<Machines>();
    let Some(built) = machines.of(machine) else { return Vec::new() };
    let Some(settings) = world.get::<Machine>(machine).copied() else { return Vec::new() };
    let gone: BTreeSet<u32> = gone.iter().copied().collect();
    let mut tied: Vec<(Entity, u32)> = Vec::new();
    let mut aboard: Vec<(Entity, Spot)> = Vec::new();
    for (entity, (spot, part)) in
        world.view::<(&Spot, Option<&PartOf>)>().filter(|(_, (s, _))| s.place == machine)
    {
        match part {
            Some(part) => tied.push((entity, part.part)),
            None => aboard.push((entity, *spot)),
        }
    }
    tied.sort_unstable();
    aboard.sort_unstable_by_key(|(entity, _)| *entity);
    for (entity, _) in tied.iter().filter(|(_, part)| gone.contains(part)) {
        world.despawn(*entity);
    }
    if built.parts().is_empty() {
        // Whoever was aboard floats on by themselves.
        let outside = world.get::<Spot>(machine).map_or(Entity::NONE, |spot| spot.place);
        for (entity, spot) in aboard {
            let (spot, _) = cross_over(world, &spot, das_math::Vec3::ZERO, outside);
            world.insert(entity, spot);
        }
        world.despawn(machine);
        settle(world);
        return Vec::new();
    }
    let pieces = pieces(built, &machines, suspects, settings.anchored);
    let left = |part: &&Part| part.anchor && !pieces.iter().any(|piece| piece.contains(&part.id));
    if settings.anchored && !built.parts().iter().any(|part| left(&part)) {
        // Nothing holds it any more.
        if let Some(mut machine) = world.get_mut::<Machine>(machine) {
            machine.anchored = false;
        }
    }
    let mut new = Vec::new();
    // Which piece each part is in. Not there means it stays.
    let mut piece_of: HashMap<u32, usize> = HashMap::new();
    for (index, piece) in pieces.iter().enumerate() {
        piece_of.extend(piece.iter().map(|id| (*id, index)));
    }
    for piece in &pieces {
        let (Some(spot), Some(place)) =
            (world.get::<Spot>(machine).copied(), world.get::<Place>(machine).copied())
        else {
            continue;
        };
        // In the same spot, with the same axes. So nothing that belongs to it moves, and nothing jumps.
        let entity = world.spawn((spot, place, Machine { anchored: false, ..settings }));
        let mut ids = piece.clone();
        ids.sort_unstable();
        for id in &ids {
            if let Some(part) = built.part(*id) {
                world.list_push(entity, Part { anchor: false, ..*part });
            }
        }
        world.tell(CameLoose { from: machine, piece: entity, parts: ids.len() as u32 });
        new.push(entity);
    }
    if !new.is_empty() {
        let staying: Vec<Part> =
            built.parts().iter().filter(|part| !piece_of.contains_key(&part.id)).copied().collect();
        world.list_set(machine, &staying);
        for (entity, part) in tied {
            if let (Some(piece), Some(mut spot)) = (piece_of.get(&part), world.get_mut::<Spot>(entity)) {
                spot.place = new[*piece];
            }
        }
        for (entity, spot) in aboard {
            let stands_on = nearest(built, &spot);
            #[cfg(fault = "the_crew_is_left_behind")]
            let stands_on = stands_on.filter(|_| false);
            if let Some(piece) = stands_on.and_then(|id| piece_of.get(&id))
                && let Some(mut spot) = world.get_mut::<Spot>(entity)
            {
                spot.place = new[*piece];
            }
        }
    }
    drop(machines);
    settle(world);
    new
}

/// The part that something stands on or is closest to, within a few metres.
fn nearest(built: &Built, spot: &Spot) -> Option<u32> {
    let (at, down) = (spot.at.narrow(), -spot.turn.up());
    let cell = built.cell_size();
    // Straight down first, because that is what people stand on.
    for step in 0..(3.0 / cell) as i32 {
        if let Some(id) = built.part_at(built.cell_at(at + down * (cell * (step as f32 + 0.1)))) {
            return Some(id);
        }
    }
    let here = built.cell_at(at);
    let reach = ((4.0 / cell) as i32).min(12);
    let far = |cell: [i32; 3]| (0..3).map(|i| (cell[i] - here[i]).pow(2)).sum::<i32>();
    let around = crate::built::cells(here.map(|part| part - reach), here.map(|part| part + reach + 1));
    around.filter_map(|cell| Some((far(cell), built.part_at(cell)?))).min().map(|(_, id)| id)
}
