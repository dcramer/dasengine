//! Which cell of a machine belongs to which room.

use crate::{Hole, Room, Wall};
use das_entity::{Derived, Entity, World};
use das_machines::{Built, HOLLOW, Machine, Machines, Part};
use das_math::Vec3;
use std::collections::{BTreeMap, BTreeSet};

pub(crate) const OUTSIDE: u16 = 0;
pub(crate) const TIGHT: u16 = u16::MAX;
pub(crate) const HOLE: u16 = u16::MAX - 1;
const UNKNOWN: u16 = u16::MAX - 2;
/// Cells in the box around a machine. Larger ones have no rooms.
const MOST: usize = 16_000_000;

/// The six cells around one.
pub(crate) fn around([x, y, z]: [i32; 3]) -> [[i32; 3]; 6] {
    [[x + 1, y, z], [x - 1, y, z], [x, y + 1, z], [x, y - 1, z], [x, y, z + 1], [x, y, z - 1]]
}

/// The rooms of one machine.
#[derive(Clone, Debug, Default)]
pub struct Map {
    cell: f32,
    /// What it was worked out from.
    parts: Vec<Part>,
    holes: BTreeSet<[i32; 3]>,
    /// The first cell of the box, and how many there are along each side. There is a layer of nothing all around.
    low: [i32; 3],
    size: [i32; 3],
    labels: Vec<u16>,
    rooms: Vec<Room>,
}

/// The rooms of every machine. Get it with `world.derived::<Rooms>()`.
#[derive(Debug, Default)]
pub struct Rooms {
    all: BTreeMap<Entity, Map>,
}

impl Derived for Rooms {
    fn refresh(&mut self, world: &World) {
        let Some(machines) = world.derived_before::<Machines>() else { return };
        self.all.retain(|machine, _| world.has::<Machine>(*machine));
        for (entity, _) in world.view::<&Machine>() {
            let Some(built) = machines.of(entity) else { continue };
            let holes: BTreeSet<_> = world.list::<Hole>(entity).iter().map(Hole::cell).collect();
            if !self.all.get(&entity).is_some_and(|map| map.is_of(built, &holes)) {
                self.all.insert(entity, Map::new(built, &machines, &holes));
            }
        }
    }
}

impl Rooms {
    pub fn of(&self, machine: Entity) -> Option<&Map> {
        self.all.get(&machine)
    }
}

impl Map {
    pub(crate) fn is_of(&self, built: &Built, holes: &BTreeSet<[i32; 3]>) -> bool {
        self.cell == built.cell_size() && self.holes == *holes && self.parts == built.parts()
    }

    pub(crate) fn new(built: &Built, machines: &Machines, holes: &BTreeSet<[i32; 3]>) -> Self {
        Self::tight(built, machines).with(holes)
    }

    /// Only what is tight, for [`with`](Self::with).
    pub(crate) fn tight(built: &Built, machines: &Machines) -> Self {
        let cell = built.cell_size();
        let corner = |at: Vec3, more: f32| at.to_array().map(|part| (part / cell + more).round() as i32);
        let (low, high) = (corner(built.low, -1.0), corner(built.high, 1.0));
        let size: [i32; 3] = std::array::from_fn(|i| (high[i] - low[i]).max(0));
        let mut map = Self { cell, parts: built.parts().to_vec(), low, size, ..Self::default() };
        let count = size.iter().map(|part| *part as usize).product::<usize>();
        if built.parts().is_empty() || count > MOST {
            return map;
        }
        map.labels = vec![UNKNOWN; count];
        for part in built.parts() {
            let kind = machines.kind(part.kind).filter(|kind| kind.form != HOLLOW && !part.open);
            let Some(room) = kind.and_then(|_| built.cells_of(machines, part)) else { continue };
            for cell in room {
                map.set(cell, TIGHT);
            }
        }
        map
    }

    /// Finds the rooms.
    pub(crate) fn with(mut self, holes: &BTreeSet<[i32; 3]>) -> Self {
        self.holes = holes.clone();
        let mut map = self;
        if map.labels.is_empty() {
            return map;
        }
        for cell in holes {
            if map.label(*cell) != TIGHT {
                map.set(*cell, HOLE);
            }
        }
        // The first cell is always outside.
        map.flood(0, OUTSIDE);
        for slot in 0..map.labels.len() {
            if map.labels[slot] != UNKNOWN {
                continue;
            }
            // More rooms than numbers: the rest is as good as solid.
            let label = u16::try_from(map.rooms.len() + 1).ok().filter(|label| *label < UNKNOWN);
            let Some(label) = label else {
                map.labels[slot] = TIGHT;
                continue;
            };
            let room = map.flood(slot, label);
            map.rooms.push(room);
        }
        map
    }

    fn slot(&self, cell: [i32; 3]) -> Option<usize> {
        let at: [i32; 3] = std::array::from_fn(|i| cell[i].saturating_sub(self.low[i]));
        let inside = (0..3).all(|i| at[i] >= 0 && at[i] < self.size[i]);
        inside.then(|| ((at[0] * self.size[1] + at[1]) * self.size[2] + at[2]) as usize)
    }

    fn cell_of(&self, slot: usize) -> [i32; 3] {
        let (high, deep) = (self.size[1] as usize, self.size[2] as usize);
        let at = [slot / deep / high, slot / deep % high, slot % deep];
        std::array::from_fn(|i| at[i] as i32 + self.low[i])
    }

    fn set(&mut self, cell: [i32; 3], label: u16) {
        if let Some(slot) = self.slot(cell) {
            self.labels[slot] = label;
        }
    }

    fn flood(&mut self, first: usize, label: u16) -> Room {
        let start = self.cell_of(first);
        let (mut low, mut high, mut count) = (start, start, 0);
        self.labels[first] = label;
        let mut next = vec![first];
        let steps = [self.size[1] * self.size[2], self.size[2], 1].map(|step| step as usize);
        while let Some(slot) = next.pop() {
            count += 1;
            let cell = self.cell_of(slot);
            for i in 0..3 {
                (low[i], high[i]) = (low[i].min(cell[i]), high[i].max(cell[i]));
                let at = cell[i] - self.low[i];
                let up = (at + 1 < self.size[i]).then(|| slot + steps[i]);
                let down = (at > 0).then(|| slot - steps[i]);
                for other in [up, down].into_iter().flatten() {
                    if self.labels[other] == UNKNOWN {
                        self.labels[other] = label;
                        next.push(other);
                    }
                }
            }
        }
        let [x, y, z] = start.map(|part| part as i16);
        let [low_x, low_y, low_z] = low.map(|part| part as i16);
        let [high_x, high_y, high_z] = high.map(|part| part as i16 + 1);
        Room { cells: count, x, y, z, low_x, low_y, low_z, high_x, high_y, high_z, ..Room::default() }
    }

    /// The rooms that a part touches.
    pub(crate) fn touching(&self, built: &Built, machines: &Machines, part: &Part) -> BTreeSet<u16> {
        let cells = built.cells_of(machines, part).into_iter().flatten();
        let labels = cells.flat_map(around).map(|cell| self.label(cell));
        labels.filter(|label| *label != OUTSIDE && *label < UNKNOWN).collect()
    }

    /// 0 outside, and the place in the list of [`Room`]s plus one inside.
    pub(crate) fn label(&self, cell: [i32; 3]) -> u16 {
        self.slot(cell).and_then(|slot| self.labels.get(slot).copied()).unwrap_or(OUTSIDE)
    }

    /// Where the room at a point is in the list of [`Room`]s. `None` outside, and inside walls and holes.
    pub fn room_at(&self, at: Vec3) -> Option<usize> {
        let label = self.label(self.cell_at(at));
        (label != OUTSIDE && label < UNKNOWN).then(|| usize::from(label) - 1)
    }

    /// Whether these are its rooms, whatever air is in them.
    pub(crate) fn has(&self, rooms: &[Room]) -> bool {
        let same = |(own, room): (&Room, &Room)| Room { air: own.air, ..*room } == *own;
        self.rooms.len() == rooms.len() && self.rooms.iter().zip(rooms).all(same)
    }

    /// The rooms, without their air.
    pub(crate) fn rooms(&self) -> &[Room] {
        &self.rooms
    }

    pub(crate) fn cell_at(&self, at: Vec3) -> [i32; 3] {
        at.to_array().map(|part| (part / self.cell.max(1e-3)).floor() as i32)
    }

    pub(crate) fn cell_size(&self) -> f32 {
        self.cell
    }

    /// Everything tight that a room touches.
    pub(crate) fn walls(&self) -> Vec<Wall> {
        if self.rooms.is_empty() {
            return Vec::new();
        }
        let steps = [self.size[1] * self.size[2], self.size[2], 1].map(|step| step as usize);
        let is_room = |slot: Option<usize>| {
            slot.and_then(|slot| self.labels.get(slot))
                .is_some_and(|label| *label != OUTSIDE && *label < UNKNOWN)
        };
        // There is nothing at the edges of the box, so a step to the side never leaves it.
        let touches = |slot: usize| {
            steps.iter().any(|step| is_room(slot.checked_sub(*step)) || is_room(slot.checked_add(*step)))
        };
        let tight = self.labels.iter().enumerate().filter(|(_, label)| **label == TIGHT);
        let wall = |(slot, _): (usize, &u16)| {
            let [x, y, z] = self.cell_of(slot).map(|part| part as i16);
            Wall { x, y, z, spare: 0 }
        };
        tight.filter(|(slot, _)| touches(*slot)).map(wall).collect()
    }
}
