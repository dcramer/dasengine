//! What a machine is made of, worked out from its list of parts: which part fills which cell, how much it weighs,
//! and what it is made of for collisions. Only what changed is worked out again.

use crate::{HOLLOW, Machine, Part, PartKind, side, turns};
use das_entity::{Derived, Entity, World};
use das_forces::Mass;
use das_math::{Quat, Vec3};
use das_physics::{Solid, form};
use das_place::Extent;
use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
    sync::OnceLock,
};

/// Cells along the side of one block of cells.
pub const SIDE: i32 = 16;
const CELLS: usize = (SIDE * SIDE * SIDE) as usize;

/// A block of cells. Each holds the id of the part that fills it, or 0.
#[derive(Clone, Debug)]
pub struct Block {
    cells: Box<[u32]>,
    used: u32,
    solids: Vec<Solid>,
    /// The parts whose lowest cell is in it, in the order of their cells.
    parts: Vec<u32>,
    mark: u64,
}

impl Block {
    /// The parts that start in this block. Each part is in the list of one block only.
    pub fn parts(&self) -> &[u32] {
        &self.parts
    }

    /// What it is made of for collisions.
    pub fn solids(&self) -> &[Solid] {
        &self.solids
    }

    /// Differs whenever it would look different, apart from harm.
    pub fn mark(&self) -> u64 {
        self.mark
    }
}

/// One machine, ready to be asked about.
#[derive(Clone, Debug, Default)]
pub struct Built {
    cell: f32,
    parts: Vec<Part>,
    /// Where each part is in the list.
    index: HashMap<u32, u32>,
    blocks: BTreeMap<[i32; 3], Block>,
    /// Two parts wanted the same cell. Only damaged data can do that.
    clash: bool,
    /// Parts that a browser has not heard about yet.
    missing: u32,
    pub kilograms: f32,
    /// Where it balances.
    pub middle: Vec3,
    pub inertia: Vec3,
    /// How far it reaches from its spot.
    pub radius: f32,
    /// The corners of the box around it, along its own axes.
    pub low: Vec3,
    pub high: Vec3,
    /// See [`sides`](Self::sides). Worked out when somebody asks.
    sides: OnceLock<[(f32, Vec3); 3]>,
}

/// Every machine. Get it with `world.derived::<Machines>()`.
#[derive(Debug, Default)]
pub struct Machines {
    kinds: BTreeMap<u16, PartKind>,
    all: BTreeMap<Entity, Built>,
}

impl Derived for Machines {
    fn refresh(&mut self, world: &World) {
        let kinds: BTreeMap<u16, PartKind> =
            world.view::<&PartKind>().map(|(_, kind)| (kind.number as u16, *kind)).collect();
        if kinds != self.kinds {
            (self.kinds, self.all) = (kinds, BTreeMap::new());
        }
        self.all.retain(|machine, _| world.has::<Machine>(*machine));
        for (entity, machine) in world.view::<&Machine>() {
            let built = self.all.entry(entity).or_default();
            built.refresh(&self.kinds, machine.cell, world.list::<Part>(entity));
        }
    }
}

impl Machines {
    pub fn kind(&self, number: u16) -> Option<&PartKind> {
        self.kinds.get(&number)
    }

    pub(crate) fn all_kinds(&self) -> &BTreeMap<u16, PartKind> {
        &self.kinds
    }

    pub fn of(&self, machine: Entity) -> Option<&Built> {
        self.all.get(&machine)
    }
}

/// The lowest cell of a part and the first one beyond it. `None` if its kind is unknown.
pub(crate) fn room(kinds: &BTreeMap<u16, PartKind>, part: &Part) -> Option<([i32; 3], [i32; 3])> {
    let kind = kinds.get(&part.kind)?;
    let size = turns::turned_size([kind.wide.into(), kind.high.into(), kind.deep.into()], part.turn);
    let low = part.at();
    Some((low, [low[0] + size[0], low[1] + size[1], low[2] + size[2]]))
}

pub(crate) fn cells(low: [i32; 3], high: [i32; 3]) -> impl Iterator<Item = [i32; 3]> {
    (low[0]..high[0])
        .flat_map(move |x| (low[1]..high[1]).flat_map(move |y| (low[2]..high[2]).map(move |z| [x, y, z])))
}

fn block_of(cell: [i32; 3]) -> ([i32; 3], usize) {
    let inside = cell.map(|part| part.rem_euclid(SIDE));
    let slot = (inside[0] * SIDE * SIDE + inside[1] * SIDE + inside[2]) as usize;
    (cell.map(|part| part.div_euclid(SIDE)), slot)
}

impl Built {
    /// The part that fills a cell, by its id.
    pub fn part_at(&self, cell: [i32; 3]) -> Option<u32> {
        let (block, slot) = block_of(cell);
        self.blocks.get(&block).map(|block| block.cells[slot]).filter(|id| *id != 0)
    }

    pub fn part(&self, id: u32) -> Option<&Part> {
        self.parts.get(*self.index.get(&id)? as usize)
    }

    /// Where it is in the list.
    pub fn index_of(&self, id: u32) -> Option<usize> {
        self.index.get(&id).map(|index| *index as usize)
    }

    /// Metres along the side of a cell.
    pub fn cell_size(&self) -> f32 {
        self.cell
    }

    pub fn parts(&self) -> &[Part] {
        &self.parts
    }

    /// The cell that a point is in, along the axes of the machine.
    pub fn cell_at(&self, at: Vec3) -> [i32; 3] {
        at.to_array().map(|part| (part / self.cell).floor() as i32)
    }

    /// How large it looks along each of its axes, in square metres, and the middle of what is seen from there.
    pub fn sides(&self) -> [(f32, Vec3); 3] {
        *self.sides.get_or_init(|| {
            let mut seen = [(); 3].map(|()| BTreeSet::new());
            for (place, block) in &self.blocks {
                for (slot, _) in block.cells.iter().enumerate().filter(|(_, id)| **id != 0) {
                    let slot = slot as i32;
                    let inside = [slot / (SIDE * SIDE), slot / SIDE % SIDE, slot % SIDE];
                    let cell: [i32; 3] = std::array::from_fn(|i| place[i] * SIDE + inside[i]);
                    for (axis, seen) in seen.iter_mut().enumerate() {
                        seen.insert((cell[(axis + 1) % 3], cell[(axis + 2) % 3]));
                    }
                }
            }
            std::array::from_fn(|axis| {
                let count = seen[axis].len().max(1) as f32;
                let sum = seen[axis].iter().fold((0.0, 0.0), |(a, b), (x, y)| (a + *x as f32, b + *y as f32));
                let mut middle = self.middle.to_array();
                middle[(axis + 1) % 3] = (sum.0 / count + 0.5) * self.cell;
                middle[(axis + 2) % 3] = (sum.1 / count + 0.5) * self.cell;
                (seen[axis].len() as f32 * self.cell * self.cell, Vec3::from_array(middle))
            })
        })
    }

    /// Its blocks of [`SIDE`] cells along each side that are not empty, and where each is. For drawing.
    pub fn blocks(&self) -> impl Iterator<Item = (&[i32; 3], &Block)> {
        self.blocks.iter()
    }

    /// The middle of a part and how it is turned.
    pub fn spot_of(&self, kinds: &Machines, part: &Part) -> Option<(Vec3, Quat)> {
        let (low, high) = room(&kinds.kinds, part)?;
        let corner = |at: [i32; 3]| Vec3::from_array(at.map(|part| part as f32 * self.cell));
        Some(((corner(low) + corner(high)) * 0.5, turns::turn(part.turn)))
    }

    /// The cells that a part fills. `None` if its kind is unknown.
    pub fn cells_of(&self, kinds: &Machines, part: &Part) -> Option<impl Iterator<Item = [i32; 3]> + use<>> {
        room(&kinds.kinds, part).map(|(low, high)| cells(low, high))
    }

    /// Whether all of it has arrived. In a browser parts come in over some time, and nobody should be moved
    /// about in a ship that is only half there. On a server it always has.
    pub fn is_whole(&self, machine: &Machine) -> bool {
        self.missing == 0 && (!self.parts.is_empty() || machine.next <= 1)
    }

    /// What it is made of, as few boxes as we could find.
    pub fn solids(&self) -> impl Iterator<Item = &Solid> {
        self.blocks.values().flat_map(|block| &block.solids)
    }

    /// The parts that this one holds on to, each once.
    pub(crate) fn neighbours(&self, kinds: &Machines, id: u32, found: &mut Vec<u32>) {
        found.clear();
        if let Some(part) = self.part(id) {
            self.around(kinds, part, found);
        }
    }

    /// Whether a part that is not there yet would hold on to something.
    pub(crate) fn would_hold(&self, kinds: &Machines, part: &Part) -> bool {
        let mut found = Vec::new();
        self.around(kinds, part, &mut found);
        !found.is_empty()
    }

    fn around(&self, kinds: &Machines, part: &Part, found: &mut Vec<u32>) {
        let Some((low, high)) = room(&kinds.kinds, part) else { return };
        let mine = joining(kinds.kinds.get(&part.kind), part.turn);
        for axis in 0..3 {
            for (up, bit) in [(true, axis * 2), (false, axis * 2 + 1)] {
                if mine >> bit & 1 == 0 {
                    continue;
                }
                let (mut from, mut to) = (low, high);
                (from[axis], to[axis]) =
                    if up { (high[axis], high[axis] + 1) } else { (low[axis] - 1, low[axis]) };
                let mut last = 0;
                for cell in cells(from, to) {
                    let Some(other) = self.part_at(cell).filter(|other| *other != last) else { continue };
                    last = other;
                    let Some(theirs) = self.part(other) else { continue };
                    // The side that faces us is the opposite one.
                    let joins = joining(kinds.kinds.get(&theirs.kind), theirs.turn) >> (bit ^ 1) & 1 == 1;
                    if joins && !found.contains(&other) {
                        found.push(other);
                    }
                }
            }
        }
    }

    fn refresh(&mut self, kinds: &BTreeMap<u16, PartKind>, cell: f32, parts: &[Part]) {
        let cell = if cell > 0.01 && cell < 100.0 { cell } else { 0.5 };
        if self.cell == cell && self.parts == parts {
            return;
        }
        if self.clash || self.cell != cell {
            *self = Self { cell, ..Self::default() };
        }
        // Only what changed. Moving the last part into a gap changes a place in the list, and nothing else.
        let mut dirty = BTreeSet::new();
        let old = std::mem::take(&mut self.parts);
        let most = old.len().max(parts.len());
        let differs = |i: &usize| old.get(*i) != parts.get(*i);
        let changed: Vec<usize> = (0..most).filter(differs).collect();
        let gone: HashMap<u32, Part> =
            changed.iter().filter_map(|i| old.get(*i)).map(|part| (part.id, *part)).collect();
        let come: HashMap<u32, Part> =
            changed.iter().filter_map(|i| parts.get(*i)).map(|part| (part.id, *part)).collect();
        let same_room = |a: &Part, b: &Part| {
            (a.at(), a.kind, a.turn, a.color, a.open) == (b.at(), b.kind, b.turn, b.color, b.open)
        };
        for part in changed.iter().filter_map(|i| old.get(*i)) {
            if come.get(&part.id).is_none_or(|new| !same_room(part, new)) {
                self.fill(kinds, part, false, &mut dirty);
                self.index.remove(&part.id);
            }
        }
        for index in changed.iter().copied().filter(|i| *i < parts.len()) {
            let part = &parts[index];
            if part.id == 0 {
                continue;
            }
            if gone.get(&part.id).is_none_or(|old| !same_room(part, old)) {
                self.fill(kinds, part, true, &mut dirty);
            }
            self.clash |= self.index.insert(part.id, index as u32).is_some_and(|other| {
                parts.get(other as usize).is_some_and(|twin| other as usize != index && twin.id == part.id)
            });
        }
        self.parts = parts.to_vec();
        self.missing = parts.iter().filter(|part| part.id == 0).count() as u32;
        self.weigh(kinds);
        self.sides = OnceLock::new();
        for place in dirty {
            if self.blocks.get(&place).is_some_and(|block| block.used == 0) {
                self.blocks.remove(&place);
                continue;
            }
            let solids = self.merge(kinds, place);
            let (parts, mark) = self.starting_in(kinds, place);
            if let Some(block) = self.blocks.get_mut(&place) {
                (block.solids, block.parts, block.mark) = (solids, parts, mark);
            }
        }
    }

    fn fill(
        &mut self,
        kinds: &BTreeMap<u16, PartKind>,
        part: &Part,
        there: bool,
        dirty: &mut BTreeSet<[i32; 3]>,
    ) {
        let Some((low, high)) = room(kinds, part).filter(|_| part.id != 0) else { return };
        for cell in cells(low, high) {
            let (place, slot) = block_of(cell);
            dirty.insert(place);
            let block = self.blocks.entry(place).or_insert_with(|| Block {
                cells: vec![0; CELLS].into_boxed_slice(),
                used: 0,
                solids: Vec::new(),
                parts: Vec::new(),
                mark: 0,
            });
            let now = &mut block.cells[slot];
            if there {
                self.clash |= *now != 0 && *now != part.id;
                block.used += u32::from(*now == 0);
                *now = part.id;
            } else if *now == part.id {
                (*now, block.used) = (0, block.used - 1);
            }
        }
    }

    fn weigh(&mut self, kinds: &BTreeMap<u16, PartKind>) {
        // Always over all of them in the same order, so that it never depends on what was there before.
        let (mut whole, mut middle, mut far) = (0.0_f64, Vec3::ZERO.wide(), 0.0_f32);
        let mut around: Option<(Vec3, Vec3)> = None;
        let shape = |part: &Part| {
            let (low, high) = room(kinds, part)?;
            let corner = |at: [i32; 3]| Vec3::from_array(at.map(|part| part as f32 * self.cell));
            Some((f64::from(kinds.get(&part.kind)?.kilograms.max(0.001)), corner(low), corner(high)))
        };
        for (kilograms, low, high) in self.parts.iter().filter_map(shape) {
            whole += kilograms;
            middle += ((low + high) * 0.5).wide() * kilograms;
            far = far.max(low.abs().max(high.abs()).length());
            around = Some(around.map_or((low, high), |(a, b)| (a.min(low), b.max(high))));
        }
        let middle = if whole > 0.0 { middle * (1.0 / whole) } else { middle };
        let mut inertia = [0.0_f64; 3];
        for (kilograms, low, high) in self.parts.iter().filter_map(shape) {
            let (off, size) = (((low + high) * 0.5).wide() - middle, (high - low).wide());
            let square = |v: das_math::DVec3| [v.x * v.x, v.y * v.y, v.z * v.z];
            let (off, size) = (square(off), square(size));
            for (axis, sum) in inertia.iter_mut().enumerate() {
                let (b, c) = ((axis + 1) % 3, (axis + 2) % 3);
                *sum += kilograms * (off[b] + off[c] + (size[b] + size[c]) / 12.0);
            }
        }
        self.kilograms = whole as f32;
        self.middle = middle.narrow();
        self.inertia = Vec3::new(inertia[0] as f32, inertia[1] as f32, inertia[2] as f32);
        self.radius = far;
        (self.low, self.high) = around.unwrap_or_default();
    }

    /// The parts that start in a block, and a number for how all in it looks.
    fn starting_in(&self, kinds: &BTreeMap<u16, PartKind>, place: [i32; 3]) -> (Vec<u32>, u64) {
        let Some(block) = self.blocks.get(&place) else { return (Vec::new(), 0) };
        let (mut parts, mut mark, mut last) = (Vec::new(), 1_u64, 0);
        for (slot, id) in block.cells.iter().enumerate().filter(|(_, id)| **id != 0) {
            if *id != last {
                last = *id;
                let Some(part) = self.part(*id) else { continue };
                let look = u64::from(part.open) << 32
                    | u64::from(part.kind) << 16
                    | u64::from(part.turn) << 8
                    | u64::from(part.color);
                mark = (mark ^ look).wrapping_mul(0x9E37_79B9_7F4A_7C15).rotate_left(29);
                if room(kinds, part).is_some_and(|(low, _)| block_of(low) == (place, slot)) {
                    parts.push(*id);
                }
            }
            mark = (mark ^ slot as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15).rotate_left(29);
        }
        (parts, mark)
    }

    /// Finds large boxes in one block of cells. The result depends only on what is in it.
    fn merge(&self, kinds: &BTreeMap<u16, PartKind>, place: [i32; 3]) -> Vec<Solid> {
        let Some(block) = self.blocks.get(&place) else { return Vec::new() };
        let mut out = Vec::new();
        let start = place.map(|part| part * SIDE);
        // Which cells are full. The others get a shape of their own, or none.
        let mut full = [false; CELLS];
        let mut last = (0, false);
        for (slot, id) in block.cells.iter().enumerate().filter(|(_, id)| **id != 0) {
            if last.0 != *id {
                let shut = self.part(*id).filter(|part| !part.open);
                let kind = shut.and_then(|part| kinds.get(&part.kind));
                last = (*id, kind.is_some_and(|kind| kind.form == form::BOX));
            }
            full[slot] = last.1;
        }
        let slot = |x: i32, y: i32, z: i32| (x * SIDE * SIDE + y * SIDE + z) as usize;
        for cell in cells([0; 3], [SIDE; 3]) {
            let [x, y, z] = cell;
            if !full[slot(x, y, z)] {
                continue;
            }
            // As far as it goes along one axis, then the next.
            let along = (z + 1..SIDE).take_while(|z| full[slot(x, y, *z)]).count() as i32 + 1;
            let row = |x: i32, y: i32| (z..z + along).all(|z| full[slot(x, y, z)]);
            let up = (y + 1..SIDE).take_while(|y| row(x, *y)).count() as i32 + 1;
            let across = (x + 1..SIDE).take_while(|x| (y..y + up).all(|y| row(*x, y))).count() as i32 + 1;
            for [x, y, z] in cells([x, y, z], [x + across, y + up, z + along]) {
                full[slot(x, y, z)] = false;
            }
            let size = Vec3::new(across as f32, up as f32, along as f32) * self.cell;
            let low = [0, 1, 2].map(|i| (start[i] + cell[i]) as f32 * self.cell);
            out.push(Solid { size, middle: Vec3::from_array(low) + size * 0.5, ..Solid::default() });
        }
        // Slopes and round ones, each in the block of its lowest cell.
        for (_, id) in block.cells.iter().enumerate().filter(|(_, id)| **id != 0) {
            let Some(part) = self.part(*id) else { continue };
            let Some((kind, (low, high))) = kinds.get(&part.kind).zip(room(kinds, part)) else { continue };
            if part.open || matches!(kind.form, form::BOX | HOLLOW) || block_of(low).0 != place {
                continue;
            }
            let corner = |at: [i32; 3]| Vec3::from_array(at.map(|part| part as f32 * self.cell));
            let middle = (corner(low) + corner(high)) * 0.5;
            let size = Vec3::new(kind.wide.into(), kind.high.into(), kind.deep.into()) * self.cell;
            let solid =
                Solid { size, middle, turn: turns::turn(part.turn), form: kind.form, ..Solid::default() };
            if !out.contains(&solid) {
                out.push(solid);
            }
        }
        out
    }
}

/// Which sides of a turned part hold on to others, as bits: up and down along each axis of the machine.
fn joining(kind: Option<&PartKind>, turn: u8) -> u16 {
    let Some(kind) = kind else { return 0 };
    if kind.joins & side::ALL == side::ALL {
        return side::ALL;
    }
    let mut out = 0;
    for (own, axis) in turns::axes(turn).into_iter().enumerate() {
        for (sign, bit) in [(1, own * 2), (-1, own * 2 + 1)] {
            if kind.joins >> bit & 1 == 1 {
                for (along, part) in axis.into_iter().enumerate().filter(|(_, part)| *part != 0) {
                    out |= 1 << (along * 2 + usize::from(part * sign < 0));
                }
            }
        }
    }
    out
}

/// Works out the hull, mass and balance of every machine. Call it first in every tick, on both sides.
pub fn prepare(world: &mut World) {
    let machines = world.refresh::<Machines>();
    let mut solids = Vec::new();
    for (entity, built) in &machines.all {
        solids.clear();
        solids.extend(built.solids().copied());
        if world.list::<Solid>(*entity) != solids {
            world.list_set(*entity, &solids);
        }
        let extent = Extent { radius: built.radius.max(0.5) };
        if world.get::<Extent>(*entity) != Some(&extent) {
            world.insert(*entity, extent);
        }
        let anchored = world.get::<Machine>(*entity).is_some_and(|machine| machine.anchored);
        if anchored || built.kilograms <= 0.0 {
            if world.has::<Mass>(*entity) {
                world.remove::<Mass>(*entity);
            }
            continue;
        }
        let (kilograms, middle, inertia) = (built.kilograms, built.middle, built.inertia);
        let old = world.get::<Mass>(*entity).copied();
        let new = Mass { kilograms, middle, inertia, ..old.unwrap_or(Mass { drag: 0.0, ..Mass::default() }) };
        if old != Some(new) {
            world.insert(*entity, new);
        }
    }
}
