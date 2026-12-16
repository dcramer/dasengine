use crate::{
    Broken, Built, Machine, Machines, Part, PartKind,
    built::{cells, prepare, room},
    split,
};
use das_entity::{Entity, World};
use das_forces::{Bump, push, speed_at};
use das_math::{Quat, Vec3};
use das_physics::{Form, Space, What, layer};
use das_place::{Place, Spot, between, seen_from};
use std::fmt;

/// Why a part cannot be built somewhere.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Why {
    NoMachine,
    UnknownKind(u16),
    /// By the part with this id.
    Taken(u32),
    /// Nothing there to hold on to.
    NothingToHold,
    /// Somebody or something is in the way.
    InTheWay(Entity),
}

impl fmt::Display for Why {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::NoMachine => write!(f, "there is no machine here. Start one with das_machines::found"),
            Self::UnknownKind(kind) => {
                write!(f, "there is no part of kind {kind}. Each kind is an entity with a PartKind")
            }
            Self::Taken(part) => write!(f, "part {part} is there already"),
            Self::NothingToHold => write!(f, "it would not hold on to anything. Put it against another part"),
            Self::InTheWay(who) => write!(f, "{who} is in the way"),
        }
    }
}

/// What someone looks at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Target {
    pub machine: Entity,
    pub part: u32,
    /// The cell in front of it, where another part could go.
    pub free: [i32; 3],
    /// Away from the part, along the axes of the machine.
    pub out: [i32; 3],
}

/// Starts a machine that has no parts yet.
pub fn found(world: &mut World, spot: Spot, place: Place, cell: f32, anchored: bool) -> Entity {
    world.spawn((spot, place, Machine { cell, anchored, ..Machine::default() }))
}

/// Whether a part could be built. Its id does not matter. A browser can ask as well, to show where it would go.
pub fn can_build(world: &World, machine: Entity, part: &Part) -> Result<(), Why> {
    let machines = world.derived_before::<Machines>().ok_or(Why::NoMachine)?;
    let space = world.derived_before::<Space>().ok_or(Why::NoMachine)?;
    let built = machines.of(machine).ok_or(Why::NoMachine)?;
    let (low, high) = room(machines.kinds(), part).ok_or(Why::UnknownKind(part.kind))?;
    if let Some(taken) = cells(low, high).find_map(|cell| built.part_at(cell)) {
        return Err(Why::Taken(taken));
    }
    if !built.parts().is_empty() && !built.would_hold(&machines, part) {
        return Err(Why::NothingToHold);
    }
    let cell = world.get::<Machine>(machine).map_or(0.5, |machine| machine.cell);
    let corner = |at: [i32; 3]| Vec3::from_array(at.map(|part| part as f32 * cell));
    let (low, high) = (corner(low), corner(high));
    let spot = Spot { at: ((low + high) * 0.5).wide(), turn: Quat::NONE, place: machine };
    // A little smaller, because what only touches is not in the way.
    let form = Form::block(high - low - Vec3::new(0.04, 0.04, 0.04));
    let what = What::layers(layer::SOLID | layer::BODY).but(machine);
    match space.touching(world, form, &spot, 0.0, what).first() {
        Some(near) => Err(Why::InTheWay(near.entity)),
        None => Ok(()),
    }
}

/// Builds a part and gives it an id.
pub fn build(world: &mut World, machine: Entity, part: Part) -> Result<u32, Why> {
    // Both exist after the first tick. Rules can build before that.
    let _ = (world.derived::<Space>(), world.derived::<Machines>());
    can_build(world, machine, &part)?;
    let Some(id) = world.get_mut::<Machine>(machine).map(|mut machine| {
        let id = machine.next.max(1);
        machine.next = id + 1;
        id
    }) else {
        return Err(Why::NoMachine);
    };
    world.list_push(machine, Part { id, ..part });
    world.refresh::<Machines>();
    Ok(id)
}

/// Takes parts away. What no longer hangs together comes loose. Returns the new machines.
pub fn remove(world: &mut World, machine: Entity, ids: &[u32]) -> Vec<Entity> {
    let before = world.derived::<Machines>();
    let Some(built) = before.of(machine) else { return Vec::new() };
    let (mut suspects, mut near, mut places) = (Vec::new(), Vec::new(), Vec::new());
    for id in ids {
        let Some(place) = built.index_of(*id) else { continue };
        places.push(place);
        built.neighbours(&before, *id, &mut near);
        suspects.extend(near.iter().copied());
    }
    // From the end, because the last one moves into each gap.
    places.sort_unstable();
    places.dedup();
    for place in places.iter().rev() {
        world.list_remove::<Part>(machine, *place);
    }
    suspects.sort_unstable();
    suspects.dedup();
    suspects.retain(|id| !ids.contains(id));
    drop(before);
    split::come_apart(world, machine, ids, &suspects)
}

/// Harms parts, each by so much of the strength of its kind. Those that are used up are gone. Returns the new machines.
pub fn harm(world: &mut World, machine: Entity, harms: &[(u32, f32)]) -> Vec<Entity> {
    let machines = world.derived::<Machines>();
    let Some(built) = machines.of(machine) else { return Vec::new() };
    let mut gone = Vec::new();
    for (id, amount) in harms {
        let Some((index, part)) = built.index_of(*id).zip(built.part(*id)) else { continue };
        let Some(kind) = machines.kind(part.kind) else { continue };
        // The list knows harm from earlier in this tick.
        let already = world.list::<Part>(machine).get(index).map_or(0, |part| part.harm);
        let more = within(amount / kind.strength.max(0.001) * 65_535.0, 70_000.0) as u32;
        let harm = u32::from(already) + more;
        if harm >= 65_535 {
            gone.push(*id);
            let own = world.get::<Spot>(machine).copied().unwrap_or_default();
            let (middle, turn) = built.spot_of(&machines, part).unwrap_or_default();
            let at = own.at + own.turn.turn(middle).wide();
            let spot = Spot { at, turn: own.turn * turn, ..own };
            world.tell(Broken { machine, part: *part, spot, speed: speed_at(world, machine, at) });
        }
        if more > 0 {
            world.list_edit::<Part>(machine, index, |part| part.harm = harm.min(65_535) as u16);
        }
    }
    if gone.is_empty() {
        return Vec::new();
    }
    gone.sort_unstable();
    gone.dedup();
    remove(world, machine, &gone)
}

/// What a line from a spot meets first, if that is a machine.
pub fn look_at(world: &World, from: &Spot, way: Vec3) -> Option<Target> {
    let space = world.derived_before::<Space>()?;
    let hit = space.ray(world, from, way, What::layers(layer::SOLID))?;
    let machines = world.derived_before::<Machines>()?;
    let built = machines.of(hit.entity)?;
    let frame = between(world, from.place, hit.entity);
    let at = frame.point(from.at + (way * hit.part).wide()).narrow();
    let normal = frame.direction(hit.normal);
    let step = world.get::<Machine>(hit.entity)?.cell * 0.3;
    let part = built.part_at(built.cell_at(at - normal * step))?;
    // The side of the cell that faces us most.
    let parts = normal.to_array();
    let axis = (1..3).fold(0, |best, i| if parts[i].abs() > parts[best].abs() { i } else { best });
    let mut out = [0; 3];
    out[axis] = if parts[axis] < 0.0 { -1 } else { 1 };
    let free = built.cell_at(at + normal * step);
    Some(Target { machine: hit.entity, part, free, out })
}

/// Harms everything built within `radius` metres, less the further away, and pushes it. `harm` is what a part right
/// there takes, and `strength` is as in `das_forces::burst`. Returns the new machines.
pub fn blast(world: &mut World, spot: &Spot, radius: f32, harm_there: f32, strength: f32) -> Vec<Entity> {
    let radius = within(radius, 100.0);
    let machines = world.derived::<Machines>();
    let mut new = Vec::new();
    let all: Vec<Entity> = world.view::<&Machine>().map(|(machine, _)| machine).collect();
    for machine in all {
        let Some(built) = machines.of(machine) else { continue };
        let at = seen_from(world, spot, machine).0;
        if at.length() > f64::from(built.radius + radius) {
            continue;
        }
        let at = at.narrow();
        let harms = built.within(at, radius);
        if harms.is_empty() {
            continue;
        }
        let nearest = harms.iter().map(|(_, far)| *far).fold(f32::MAX, f32::min);
        let harms: Vec<(u32, f32)> =
            harms.into_iter().map(|(id, far)| (id, harm_there * (1.0 - far / radius).max(0.0))).collect();
        let pieces = harm(world, machine, &harms);
        for piece in pieces.iter().copied().chain([machine]) {
            shove_away(world, piece, spot, radius, strength * (1.0 - nearest / radius).max(0.0));
        }
        new.extend(pieces);
    }
    new
}

fn shove_away(world: &mut World, machine: Entity, from: &Spot, radius: f32, strength: f32) {
    let Some(spot) = world.get::<Spot>(machine).copied() else { return };
    let machines = world.derived::<Machines>();
    let Some(built) = machines.of(machine) else { return };
    let middle = spot.at + spot.turn.turn(built.middle).wide();
    let at = seen_from(world, from, spot.place).0;
    let way = (middle - at).narrow();
    // It cannot be pushed on more than what faces it.
    let wide = (built.radius * 0.7).min(radius);
    let area = wide * wide;
    push(world, machine, at.blend(middle, 0.5), way.direction_or(Vec3::Y) * (strength * area));
}

/// Turns hard bumps from `das_forces::step` into harm. `joules` is how much of a blow takes 1 from the strength of a
/// part. Call it after the step. Returns the new machines.
pub fn crash(world: &mut World, joules: f32) -> Vec<Entity> {
    let mut new = Vec::new();
    for bump in world.hear::<Bump>() {
        // Below walking speed nothing breaks.
        let energy = bump.impulse * (bump.speed - 2.0).max(0.0) * 0.5;
        let Some(place) = world.get::<Spot>(bump.who).map(|spot| spot.place) else { continue };
        let spot = Spot { at: bump.at, place, ..Spot::default() };
        for machine in [bump.who, bump.other] {
            let machines = world.derived::<Machines>();
            let Some(built) = machines.of(machine) else { continue };
            let mut left = energy / joules.max(0.001);
            if left < 1.0 {
                continue;
            }
            let at = seen_from(world, &spot, machine).0.narrow();
            let reach = (left / 100.0).max(1.0).cbrt().min(12.0) * 0.8 + 0.5;
            let mut near = built.within(at, reach);
            near.sort_by(|a, b| a.1.total_cmp(&b.1).then(a.0.cmp(&b.0)));
            // The nearest give way first, and pass on what is left.
            let mut harms = Vec::new();
            for (id, _) in near {
                let strength = built.part(id).and_then(|part| {
                    machines.kind(part.kind).map(|kind| kind.strength * (1.0 - part.worn()))
                });
                let takes = strength.unwrap_or(0.0).min(left) + 0.01;
                harms.push((id, takes));
                left -= takes;
                if left <= 0.0 {
                    break;
                }
            }
            new.extend(harm(world, machine, &harms));
        }
    }
    new
}

impl Built {
    /// Every part within `radius` metres of a point, and how far its nearest cell is.
    fn within(&self, at: Vec3, radius: f32) -> Vec<(u32, f32)> {
        let around = Vec3::new(radius, radius, radius);
        let cell = self.cell_size();
        let (low, high) = (self.cell_at(at - around), self.cell_at(at + around));
        let mut found: std::collections::BTreeMap<u32, f32> = std::collections::BTreeMap::new();
        for here in cells(low, high.map(|part| part + 1)) {
            let Some(id) = self.part_at(here) else { continue };
            let start = Vec3::from_array(here.map(|part| part as f32 * cell));
            let end = start + Vec3::new(cell, cell, cell);
            let far = (at.max(start).min(end) - at).length();
            if far <= radius {
                found.entry(id).and_modify(|least| *least = least.min(far)).or_insert(far);
            }
        }
        found.into_iter().collect()
    }
}

/// From 0 to `most`, whatever nonsense it was.
fn within(x: f32, most: f32) -> f32 {
    if x > 0.0 { x.min(most) } else { 0.0 }
}

/// For the split: brings everything in line at once, so that the rest of this tick sees the pieces.
pub(crate) fn settle(world: &mut World) {
    prepare(world);
    world.refresh::<Space>();
}

impl Machines {
    pub(crate) fn kinds(&self) -> &std::collections::BTreeMap<u16, PartKind> {
        self.all_kinds()
    }
}
