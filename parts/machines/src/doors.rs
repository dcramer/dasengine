//! Doors: parts that people walk through while they are open.

use crate::{Machines, Part, built::room};
use das_entity::{Entity, World, component};
use das_math::Vec3;
use das_physics::Collider;
use das_place::Spot;

component! {
    /// Makes a kind of part a door. Goes on the same entity as its [`PartKind`](crate::PartKind).
    pub struct DoorKind: nearby {}
}

/// Opens or closes a door. Says whether it did. It does not close while somebody stands in it.
pub fn open_door(world: &mut World, machine: Entity, part: u32, open: bool) -> bool {
    let machines = world.derived::<Machines>();
    let Some(built) = machines.of(machine) else { return false };
    let Some((index, own)) = built.index_of(part).zip(built.part(part)) else { return false };
    let is_door =
        world.view::<(&DoorKind, &crate::PartKind)>().any(|(_, (_, kind))| kind.number == own.kind.into());
    if !is_door || (!open && somebody_in(world, machine, &machines, own)) {
        return false;
    }
    let differs = world.list::<Part>(machine).get(index).is_some_and(|part| part.open != open);
    if differs {
        world.list_edit::<Part>(machine, index, |part| part.open = open);
    }
    differs
}

fn somebody_in(world: &World, machine: Entity, machines: &Machines, door: &Part) -> bool {
    let Some(built) = machines.of(machine) else { return false };
    let Some((low, high)) = room(machines.all_kinds(), door) else { return false };
    let corner = |at: [i32; 3]| Vec3::from_array(at.map(|part| part as f32 * built.cell_size()));
    let (low, high) = (corner(low), corner(high));
    if cfg!(fault = "doors_close_on_people") {
        return false;
    }
    world.view::<(&Collider, &Spot)>().any(|(_, (body, spot))| {
        let (at, half) = (spot.at.narrow() + spot.turn.turn(body.middle), body.size * 0.5);
        // However it is turned.
        let wide = half.x.max(half.z);
        let half = Vec3::new(wide, half.y, wide);
        let (a, b) = (at + half - low, high - (at - half));
        spot.place == machine && a.x.min(a.y).min(a.z).min(b.x).min(b.y).min(b.z) > 0.0
    })
}
