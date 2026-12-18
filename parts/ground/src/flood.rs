//! Water that runs where people dig. A river, a lake or the sea next to a hole fills it, runs over its edge and on
//! downhill, until it finds other water or the ground has taken it all.
//!
//! The land is divided into columns about a metre wide. In each, water can stand on the open ground and in every hollow
//! below it, so it runs into caves and tunnels too. Only those that are wet or next to something wet are looked
//! at. Rivers, lakes and seas give and take as much as is needed and stand as high as before. Only a dam changes a river: see
//! `dam.rs`.

use crate::{
    Dam, Lands, Shell,
    change::holder,
    dam,
    shell::{FELLED, HIGHEST_FILL, NO_SEA, middle_of, region_of},
};
use das_entity::{Derived, Entity, World};
use das_math::{DVec3, Vec3};
use das_physics::Ground;
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::{Mutex, PoisonError},
};

das_entity::component! {
    /// Water in one column of a land. Those of a region are in a list of whoever keeps its strokes.
    pub struct Pool: nearby {
        /// Which column, in steps of [`side`] cells.
        x: i32 = 0,
        y: i32 = 0,
        /// The surface, in metres above the zero level.
        level: f32 = 0.0,
        deep: f32 = 0.0,
        face: u16 = 0,
        /// 0 on the open ground, and in a hollow how high its floor is, in quarters of a metre.
        floor: i16 = 0,
    }

    /// What only the server knows about a column with water in it, or where water could go next.
    pub struct Run {
        x: i32 = 0,
        y: i32 = 0,
        deep: f32 = 0.0,
        /// The level that everybody was told last. 0 if it is dry for them.
        told: f32 = 0.0,
        region_x: i32 = 0,
        region_y: i32 = 0,
        region_z: i32 = 0,
        east: f32 = 0.0,
        west: f32 = 0.0,
        south: f32 = 0.0,
        north: f32 = 0.0,
        floor: i16 = 0,
        spare_2: u16 = 0,
        face: u8 = 0,
        still: u8 = 0,
        moves: u8 = 0,
        spare: u8 = 0,
    }

    /// Air in one column that has no way out, because water is before every one. Only the server needs it.
    pub struct Trapped {
        x: i32 = 0,
        y: i32 = 0,
        /// In cubic metres, as it was before anything pressed on it.
        amount: f32 = 0.0,
        /// How hard it presses, in metres of water.
        press: f32 = 0.0,
        face: u16 = 0,
        floor: i16 = 0,
        spare: u32 = 0,
    }

    /// The strokes before this one were already looked at for water. Only the server needs it.
    pub struct Looked {
        next: u32 = 0,
    }
}

/// Which column: the face of the land, and steps along both sides.
pub(crate) type Column = (u8, i32, i32);
/// A column and one of its floors: 0 for the open ground, see [`Pool::floor`].
pub(crate) type Basin = (u8, i32, i32, i16);

fn column((face, x, y, _): Basin) -> Column {
    (face, x, y)
}

/// Ticks from one step of the water to the next.
const EVERY: u32 = 6;
/// The same in seconds.
const STEP: f32 = 0.1;
const FALLS: f32 = 9.8;
/// The part of its speed that water keeps from step to step.
const KEEPS: f32 = 0.94;
/// Metres a second, and how much of deep water takes part.
const FASTEST: f32 = 4.0;
const SURFACE: f32 = 2.0;
/// Water that is no deeper stays where it is, in metres.
const HOLDS: f32 = 0.03;
/// What the ground takes in one step, where it is no deeper than that.
const SOAKS: f32 = 0.0006;
const SOAKED: f32 = 0.06;
/// When less than this changes for so many steps, a column is at rest.
const QUIET: f32 = 0.0002;
const REST: u8 = 15;
/// Shallower water is not told to anybody, and a level that changed less isn't either.
const FILM: f32 = 0.02;
const TOLD: f32 = 0.025;
/// A land has no more wet columns than this. Then water stops at their edge.
const MOST: usize = 5000;

/// Water goes from one column to the next only through what is at least this high, in metres.
const GAP: f32 = 0.25;
/// Metres between two looks for a hollow.
const PROBE: f32 = 0.4;
/// Air goes from one column to the next through what is at least this high, in metres.
const DRAUGHT: f32 = 0.1;
/// Less air than this gets out as bubbles, in cubic metres. Otherwise it would throw the water about forever.
const BUBBLE: f32 = 4.0;
/// The weight of the air outside, in metres of water.
const OUTSIDE: f32 = 10.3;
/// A hollow with more columns of air than this counts as open.
const VAST: usize = 3000;
/// Nobody looks for hollows deeper than this. Metres.
const DEEPEST: f32 = 120.0;

/// How many cells of the grid a column is wide.
pub fn side(cell: f64) -> i32 {
    (1.0 / cell).round().max(1.0) as i32
}

pub(crate) fn column_at(shell: &Shell, at: DVec3) -> Column {
    let grid = &shell.field().grid;
    let found = grid.locate(at);
    let side = f64::from(side(grid.cell));
    (found.face, (found.x / side).floor() as i32, (found.y / side).floor() as i32)
}

/// The middle of a column at the zero level, and the way up there. `x` and `y` in columns.
pub(crate) fn middle(shell: &Shell, face: u8, x: f64, y: f64) -> (DVec3, DVec3) {
    let grid = &shell.field().grid;
    let side = f64::from(side(grid.cell));
    grid.column(face, (x + 0.5) * side, (y + 0.5) * side)
}

/// Beyond the edge of a face comes a column of the next one.
fn beside(shell: &Shell, (face, x, y): Column) -> [Column; 4] {
    let grid = &shell.field().grid;
    let most = grid.cells / side(grid.cell);
    [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)].map(|(x, y)| {
        if grid.radius > 0.0 && (x < 0 || y < 0 || x >= most || y >= most) {
            column_at(shell, middle(shell, face, f64::from(x), f64::from(y)).0)
        } else {
            (face, x, y)
        }
    })
}

#[derive(Clone, Copy, Debug)]
struct Cell {
    /// The ground, in metres above the zero level.
    ground: f32,
    /// What is over it, or infinity. Water that is pressed against it has a level that is higher.
    roof: f32,
    deep: f32,
    /// How high the river, lake or sea stands that is here anyway.
    source: Option<f32>,
    /// What everybody was told last.
    told: f32,
    region: [i32; 3],
    still: u8,
    /// How fast it goes to each of the four beside it, in metres a second. Only one of two neighbours knows.
    speed: [f32; 4],
}

/// See [`Trapped`].
#[derive(Clone, Copy, Debug)]
struct Shut {
    amount: f32,
    press: f32,
}

impl Cell {
    fn new(shell: &Shell, (face, x, y): Column, Floor { number, ground, roof }: Floor) -> Self {
        let (zero, up) = middle(shell, face, f64::from(x), f64::from(y));
        let at = zero + up * f64::from(ground);
        let land = &shell.field().recipe().land;
        // The sea is where the land was open for it before anyone dug. Into holes it has to run.
        let by_nature =
            if number == 0 { -shell.above_first(zero) < land.sea } else { !shell.is_dug(at + up * 0.15) };
        let sea = (land.sea > NO_SEA && by_nature).then_some(land.sea);
        let river = shell.river_at(at).filter(|water| water.far < water.half);
        // Only what is in its bed is in the river.
        let river = river.filter(|water| water.level - ground < water.deep + 8.0).map(|water| water.level);
        // What of a river is in a hollow came from outside.
        let river = river.filter(|_| number == 0);
        let source = sea.into_iter().chain(river).reduce(f32::max).filter(|level| *level > ground + 0.02);
        let region = region_of(at);
        let (told, speed) = (0.0, [0.0; 4]);
        Self { ground, roof, deep: 0.0, source, told, region, still: 0, speed }
    }

    /// Where the water can be seen.
    fn surface(&self) -> f32 {
        self.source.unwrap_or(self.ground + self.deep)
    }
}

/// Where water can stand in a column.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Floor {
    number: i16,
    ground: f32,
    roof: f32,
}

/// The open ground of a column, and every hollow below it.
fn floors(shell: &Shell, (face, x, y): Column) -> Vec<Floor> {
    let (zero, up) = middle(shell, face, f64::from(x), f64::from(y));
    let first = open_ground(shell, zero, up.narrow());
    let mut found = vec![Floor { number: 0, ground: first, roof: f32::INFINITY }];
    if cfg!(fault = "water_stays_out_of_caves") {
        return found;
    }
    let field = shell.field();
    let at = |height: f32| zero + up * f64::from(height);
    let around = DVec3::new(1.0, 1.0, 1.0) * f64::from(side(field.grid.cell)) * field.grid.cell;
    let dug = shell.strokes(
        at(first - DEEPEST).min(at(first)) - around,
        at(first - DEEPEST).max(at(first)) + around,
        0.0,
    );
    let dug = dug.iter().filter(|stroke| stroke.matter == 0);
    let dug = dug
        .map(|stroke| field.grid.locate(stroke.at).height as f32 - stroke.radius - 1.0)
        .fold(f32::MAX, f32::min);
    let caves = if field.caves > 0.0 { first - field.caves } else { f32::MAX };
    let lowest = dug.min(caves).max(first - DEEPEST);
    let is_open = |height: f32| shell.distance(at(height)).0 > 0.0;
    // Between two heights, one of them in the ground and one not.
    let edge = |mut open: f32, mut solid: f32| {
        for _ in 0..4 {
            let half = (open + solid) * 0.5;
            if is_open(half) { open = half } else { solid = half }
        }
        (open + solid) * 0.5
    };
    let mut height = first - PROBE;
    let mut roof = None;
    // A hollow that goes on below is followed to its end.
    while height > lowest || (roof.is_some() && height > first - DEEPEST) {
        match (is_open(height), roof) {
            (true, None) => roof = Some(edge(height, height + PROBE)),
            (false, Some(top)) => {
                let ground = edge(height + PROBE, height);
                let number = ((ground * 4.0).round().clamp(-32000.0, 32000.0) as i16).max(-32000);
                if top - ground > GAP {
                    found.push(Floor { number: if number == 0 { 1 } else { number }, ground, roof: top });
                }
                roof = None;
            }
            _ => {}
        }
        height -= PROBE;
    }
    found
}

/// Whether a river, a lake or the sea could reach a hole of this size.
fn water_near(shell: &Shell, at: DVec3, radius: f32) -> bool {
    let sea = shell.field().recipe().land.sea;
    let bottom = shell.field().grid.locate(at).height as f32 - radius;
    (sea > NO_SEA && sea > bottom) || shell.river_at(at).is_some_and(|water| water.far - water.half < radius)
}

/// How high the ground is that rain would reach, with holes and what was filled up.
pub(crate) fn open_ground(shell: &Shell, zero: DVec3, up: Vec3) -> f32 {
    let first = -shell.above_first(zero);
    let at = |height: f32| zero + up.wide() * f64::from(height);
    let around = DVec3::new(1.0, 1.0, 1.0) * f64::from(HIGHEST_FILL);
    let near = shell.strokes(at(first) - around, at(first) + around, 0.0);
    if near.is_empty() {
        return first;
    }
    let filled = near.iter().any(|stroke| stroke.matter > 0 && stroke.matter != FELLED);
    let mut height = first + if filled { HIGHEST_FILL } else { 0.3 };
    let lowest = first - shell.field().recipe().land.diggable - 8.0;
    for _ in 0..80 {
        let (far, _) = shell.distance(at(height));
        if far < 0.02 || height < lowest {
            break;
        }
        height -= far.max(0.03);
    }
    height
}

/// The water of one land as the server works on it. All of it can be made again from what is written down.
#[derive(Debug, Default)]
struct Flood {
    cells: BTreeMap<Basin, Cell>,
    moves: BTreeSet<Basin>,
    air: BTreeMap<Basin, Shut>,
    /// Where water could stand. It follows from the ground alone, and is only kept to save work.
    floors: BTreeMap<Column, Vec<Floor>>,
    /// The strokes before this one were already looked at.
    next: u32,
    wet: usize,
}

/// The water of every land, and when it was written down.
#[derive(Debug, Default)]
pub(crate) struct Floods(Mutex<BTreeMap<Entity, (u32, Flood)>>);

impl Derived for Floods {
    fn refresh(&mut self, _: &World) {}
}

impl Flood {
    /// Everything that is written down about a land.
    fn remember(world: &World, shell: &Shell, place: Entity) -> Self {
        let mut flood = Self { next: world.get_or_default::<Looked>(place).next, ..Self::default() };
        for run in world.list::<Run>(place) {
            let key = (run.face, run.x, run.y, run.floor);
            #[cfg(fault = "water_forgets_its_speed")]
            let run = &Run { east: 0.0, west: 0.0, south: 0.0, north: 0.0, ..*run };
            let (deep, told, region) = (run.deep, run.told, [run.region_x, run.region_y, run.region_z]);
            let floors = flood.floors.entry(column(key)).or_insert_with(|| floors(shell, column(key)));
            // One that is gone holds nothing, and is only still there to tell everybody so.
            let gone = Floor { number: run.floor, ground: 0.0, roof: 0.0 };
            let floor = floors.iter().find(|floor| floor.number == run.floor).copied().unwrap_or(gone);
            flood.cells.insert(
                key,
                Cell {
                    deep,
                    told,
                    region,
                    still: run.still,
                    speed: [run.east, run.west, run.south, run.north],
                    ..Cell::new(shell, column(key), floor)
                },
            );
            if run.moves != 0 {
                flood.moves.insert(key);
            }
        }
        for one in world.list::<Trapped>(place) {
            let shut = Shut { amount: one.amount, press: one.press };
            flood.air.insert((one.face as u8, one.x, one.y, one.floor), shut);
        }
        flood.count();
        flood
    }

    fn count(&mut self) {
        self.wet = self.cells.values().filter(|cell| cell.deep > 0.0).count();
    }

    /// Whether a column is written down. All others follow from the ground.
    fn matters(&self, key: &Basin) -> bool {
        self.moves.contains(key)
            || self.cells.get(key).is_some_and(|cell| cell.deep > 0.0 || cell.told != 0.0)
    }

    fn write_down(&self, world: &mut World, place: Entity) {
        let all = self.cells.iter().filter(|(key, _)| self.matters(key));
        let all: Vec<Run> = all
            .map(|(key, cell)| Run {
                x: key.1,
                y: key.2,
                deep: cell.deep,
                told: cell.told,
                region_x: cell.region[0],
                region_y: cell.region[1],
                region_z: cell.region[2],
                east: cell.speed[0],
                west: cell.speed[1],
                south: cell.speed[2],
                north: cell.speed[3],
                floor: key.3,
                spare_2: 0,
                face: key.0,
                still: cell.still,
                moves: u8::from(self.moves.contains(key)),
                spare: 0,
            })
            .collect();
        world.list_set(place, &all);
        let all = self.air.iter().map(|((face, x, y, floor), air)| Trapped {
            x: *x,
            y: *y,
            amount: air.amount,
            press: air.press,
            face: u16::from(*face),
            floor: *floor,
            spare: 0,
        });
        let all: Vec<Trapped> = all.collect();
        world.list_set(place, &all);
    }

    /// Looks at the ground again where somebody dug or filled.
    fn wake(&mut self, shell: &Shell) {
        let new: Vec<_> = shell.all_strokes().filter(|stroke| stroke.order >= self.next).copied().collect();
        for stroke in new {
            self.next = self.next.max(stroke.order + 1);
            if stroke.matter == FELLED || (cfg!(fault = "water_runs_through_dams") && stroke.matter > 0) {
                continue;
            }
            let steps = stroke.radius.ceil() as i32 + 2;
            let (face, x, y) = column_at(shell, stroke.at);
            let all = (x - steps..=x + steps).flat_map(|x| (y - steps..=y + steps).map(move |y| (x, y)));
            // Around a corner of a round land it is another face.
            let all: Vec<Column> = all
                .map(|(x, y)| column_at(shell, middle(shell, face, f64::from(x), f64::from(y)).0))
                .collect();
            // Most holes are far from any water.
            if !water_near(shell, stroke.at, stroke.radius + 3.0)
                && !all.iter().any(|key| self.of(*key).any(|key| self.matters(&key)))
            {
                self.cells.retain(|key, _| !all.contains(&column(*key)));
                all.iter().for_each(|key| drop(self.floors.remove(key)));
                continue;
            }
            for place in all {
                let mut before: Vec<(Basin, Cell)> =
                    self.of(place).map(|key| (key, self.cells[&key])).collect();
                let floors = floors(shell, place);
                for floor in &floors {
                    let key = (place.0, place.1, place.2, floor.number);
                    let mut cell = Cell::new(shell, place, *floor);
                    // The same one, or in a hollow the one that was nearest to it.
                    let same = before.iter().position(|(old, _)| *old == key).or_else(|| {
                        let near = |(_, (old, one)): &(usize, &(Basin, Cell))| {
                            old.3 != 0 && one.deep > 0.0 && (one.ground - floor.ground).abs() < 2.0
                        };
                        before.iter().enumerate().find(near).map(|(index, _)| index)
                    });
                    if let Some((old, one)) = same.map(|index| before.remove(index)) {
                        // As much water as before, only higher or lower. It stays in the list where it is.
                        cell = Cell { deep: one.deep, ..cell };
                        if old == key {
                            cell = Cell { told: one.told, region: one.region, speed: one.speed, ..cell };
                        } else {
                            before.push((old, Cell { deep: 0.0, ..one }));
                        }
                    }
                    self.cells.insert(key, cell);
                    self.moves.insert(key);
                }
                let (face, x, y) = place;
                let gone = self.air.range((face, x, y, i16::MIN)..=(face, x, y, i16::MAX));
                let gone = gone.map(|(key, _)| *key);
                let gone = gone.filter(|key| floors.iter().all(|floor| floor.number != key.3));
                for key in gone.collect::<Vec<_>>() {
                    self.air.remove(&key);
                }
                // What is no more. Everybody has to hear that its water is gone.
                for (key, old) in before {
                    self.cells.insert(key, Cell { deep: 0.0, roof: old.ground, source: None, ..old });
                    self.moves.insert(key);
                }
                self.floors.insert(place, floors);
            }
        }
    }

    /// The rivers stand higher or lower than before, so whatever touches one may move again.
    fn rouse(&mut self) {
        self.cells.retain(|_, cell| cell.source.is_none());
        let wet = self.cells.iter_mut().filter(|(_, cell)| cell.deep > 0.0);
        for (key, cell) in wet {
            cell.still = 0;
            self.moves.insert(*key);
        }
    }

    /// Air that has no way out presses on the water below it. Its amount stays the same, so it presses harder the less room it
    /// has. Looks at every hollow in which something moves.
    fn press(&mut self, shell: &Shell) {
        if cfg!(fault = "air_gives_way_to_water") {
            return;
        }
        let starts: Vec<Basin> = self.moves.iter().filter(|key| key.3 != 0).copied().collect();
        // A column that has filled up gives its air to one beside it.
        for key in &starts {
            let full = self.cells.get(key).is_some_and(|cell| cell.roof - cell.surface() <= DRAUGHT);
            let Some(old) = self.air.get(key).copied().filter(|_| full) else { continue };
            self.air.remove(key);
            let other = beside(shell, column(*key)).into_iter().find_map(|(face, x, y)| {
                let all = (face, x, y, i16::MIN)..=(face, x, y, i16::MAX);
                let fits = |key: &&Basin| {
                    self.cells.get(key).is_none_or(|cell| cell.roof - cell.surface() > DRAUGHT)
                };
                self.air.range(all).map(|(key, _)| key).find(fits).copied()
            });
            if let Some(there) = other.and_then(|other| self.air.get_mut(&other)) {
                there.amount += old.amount;
            }
        }
        let mut seen: BTreeSet<Basin> = BTreeSet::new();
        for start in starts {
            let wet = |cell: &&Cell| cell.deep > 0.0 && cell.source.is_none();
            let Some(first) = self.cells.get(&start) else { continue };
            let matters = wet(&first) || self.air.contains_key(&start);
            if !matters || first.roof - first.surface() <= DRAUGHT || !seen.insert(start) {
                continue;
            }
            // All air that hangs together with it, whether there is water below or not.
            let mut open = vec![(start, first.roof, first.surface())];
            let mut inside: Vec<(Basin, f32)> = Vec::new();
            let (mut is_open, mut room, mut amount, mut press) = (false, 0.0, 0.0, 0.0);
            let (mut known, mut over_water) = (false, 0.0);
            while let Some((key, roof, surface)) = open.pop() {
                // The sky, or so much that it makes no difference.
                if key.3 == 0 || inside.len() > VAST {
                    is_open = true;
                    break;
                }
                let own = roof - surface;
                room += own;
                inside.push((key, own));
                match self.air.get(&key) {
                    Some(air) => {
                        known = true;
                        (amount, press) = (amount + air.amount, press + air.press * air.amount);
                    }
                    None if self.cells.get(&key).is_some_and(|cell| wet(&cell)) => over_water += own,
                    // It is shut in only now, with air as there is outside.
                    None => amount += own,
                }
                for other in beside(shell, column(key)) {
                    let floors = self.floors.entry(other).or_insert_with(|| floors(shell, other));
                    for floor in floors {
                        let next = (other.0, other.1, other.2, floor.number);
                        let there = self.cells.get(&next).map_or(floor.ground, Cell::surface);
                        if roof.min(floor.roof) - surface.max(there) > DRAUGHT && seen.insert(next) {
                            open.push((next, floor.roof, there));
                        }
                    }
                }
            }
            // Next to air that was shut in before, such a column was full a moment ago, and brings none.
            amount += if known { 0.0 } else { over_water };
            if is_open || amount < BUBBLE {
                for (key, _) in inside {
                    self.air.remove(&key);
                }
                continue;
            }
            let before = press / amount.max(1e-3);
            let to = (OUTSIDE * (amount / room.max(0.05) - 1.0)).clamp(-OUTSIDE, 60.0);
            // Not all at once, or a small room would throw its water about.
            let press = before + (to - before) * 0.3;
            for (key, own) in inside {
                self.air.insert(key, Shut { amount: amount * own / room, press });
            }
        }
    }

    /// How high water would stand in a column if only the open sky were over it. It runs from where that is higher.
    fn level(&self, key: &Basin, cell: &Cell) -> f32 {
        cell.surface() + self.air.get(key).map_or(0.0, |air| air.press)
    }

    /// One step. Gives every column that everybody has to hear about.
    fn step(&mut self, shell: &Shell) -> Vec<Basin> {
        // What goes from where to where.
        let mut runs: Vec<(Basin, Basin, f32)> = Vec::new();
        let mut leaves: BTreeMap<Basin, f32> = BTreeMap::new();
        for one in &self.moves.clone() {
            for (way, other, floor) in self.ways(shell, *one) {
                if self.moves.contains(&other) && other < *one {
                    continue;
                }
                let Some(here) = self.cells.get(one).copied() else { continue };
                let there =
                    *self.cells.entry(other).or_insert_with(|| Cell::new(shell, column(other), floor));
                let (sill, lintel) = (here.ground.max(there.ground), here.roof.min(there.roof));
                if lintel - sill < GAP {
                    continue;
                }
                // The one that is no river remembers the speed, or the first of the two.
                let (owner, slot, sign) = match (here.source, there.source) {
                    (Some(_), Some(_)) => continue,
                    (None, Some(_)) => (*one, way, 1.0),
                    (None, None) if *one < other => (*one, way, 1.0),
                    _ => {
                        let back = beside(shell, column(other)).iter().position(|next| *next == column(*one));
                        (other, back.unwrap_or(way ^ 1), -1.0)
                    }
                };
                let before = self.cells[&owner].speed[slot] * sign;
                let (up, down) = (self.level(one, &here), self.level(&other, &there));
                let speed = (before + FALLS * STEP * (up - down)) * KEEPS;
                let speed = speed.clamp(-FASTEST, FASTEST);
                let (from, to, high, low) =
                    if speed > 0.0 { (*one, other, here, there) } else { (other, *one, there, here) };
                let dry = low.deep <= 0.0 && low.source.is_none();
                let holds = if dry { HOLDS } else { 0.0 };
                let deep = high.surface() - sill - holds;
                let goes = deep > 0.0 && !(dry && self.wet >= MOST);
                let run = if goes { speed.abs() * STEP * deep.min(SURFACE).min(lintel - sill) } else { 0.0 };
                if let Some(cell) = self.cells.get_mut(&owner) {
                    cell.speed[slot] = if goes { speed * sign } else { 0.0 };
                }
                if run > 0.0 {
                    runs.push((from, to, run));
                    *leaves.entry(from).or_default() += run;
                }
            }
        }
        let mut change: BTreeMap<Basin, f32> = BTreeMap::new();
        for (from, to, run) in runs {
            let cell = &self.cells[&from];
            // Nobody gives more than there is.
            let share = if cell.source.is_some() { 1.0 } else { (cell.deep / leaves[&from]).min(1.0) };
            *change.entry(from).or_default() -= run * share;
            *change.entry(to).or_default() += run * share;
        }
        let mut told = Vec::new();
        let mut moves = BTreeSet::new();
        let looked = std::mem::take(&mut self.moves);
        for key in looked.into_iter().chain(change.keys().copied()).collect::<BTreeSet<_>>() {
            let Some(cell) = self.cells.get_mut(&key) else { continue };
            if cell.source.is_some() {
                // It became part of a river, or always was.
                if cell.told != 0.0 {
                    told.push(key);
                }
                continue;
            }
            let before = cell.deep;
            let sum = change.get(&key).copied().unwrap_or(0.0);
            cell.deep = (before + sum - if before + sum < SOAKED { SOAKS } else { 0.0 }).max(0.0);
            cell.still = if (cell.deep - before).abs() < QUIET { cell.still.saturating_add(1) } else { 0 };
            if cell.still < REST {
                moves.insert(key);
            } else if cell.deep <= 0.0 {
                // Nobody writes it down, so it has nothing to remember.
                (cell.still, cell.speed) = (0, [0.0; 4]);
            }
            let wet = cell.deep > FILM;
            if wet != (cell.told != 0.0) || (wet && (cell.surface() - cell.told).abs() > TOLD) {
                told.push(key);
            }
        }
        self.moves = moves;
        self.count();
        told
    }

    /// Every floor of a column that is known.
    fn of(&self, (face, x, y): Column) -> impl Iterator<Item = Basin> {
        self.cells.range((face, x, y, i16::MIN)..=(face, x, y, i16::MAX)).map(|(key, _)| *key)
    }

    /// Where water of one column could go: to which side, and onto which floor there.
    fn ways(&mut self, shell: &Shell, one: Basin) -> Vec<(usize, Basin, Floor)> {
        let Some(here) = self.cells.get(&one).copied() else { return Vec::new() };
        let mut ways = Vec::new();
        for (way, other) in beside(shell, column(one)).into_iter().enumerate() {
            let floors = self.floors.entry(other).or_insert_with(|| floors(shell, other));
            let open = floors
                .iter()
                .filter(|floor| here.roof.min(floor.roof) - here.ground.max(floor.ground) >= GAP);
            ways.extend(open.map(|floor| (way, (other.0, other.1, other.2, floor.number), *floor)));
        }
        ways
    }

    /// Forgets dry columns that are at rest.
    fn tidy(&mut self) {
        let moves = &self.moves;
        self.cells.retain(|key, cell| cell.deep > 0.0 || cell.told != 0.0 || moves.contains(key));
        if self.floors.len() > MOST * 3 {
            self.floors.clear();
        }
    }
}

/// Lets rivers rise behind dams, and looks for new ones.
fn hold_back(world: &mut World, place: Entity, shell: &Shell, flood: &mut Flood) {
    let new = shell.all_strokes().filter(|stroke| stroke.order >= flood.next && stroke.matter != FELLED);
    let mut new: Vec<_> = new.collect();
    new.sort_unstable_by_key(|stroke| stroke.order);
    let new: Vec<_> = new.into_iter().map(|stroke| (stroke.at, stroke.radius, stroke.matter > 0)).collect();
    let mut dams = world.list::<Dam>(place).to_vec();
    let mut changed = !new.is_empty() && dam::look(shell, &mut dams, &new);
    if !dams.is_empty() && world.tick.is_multiple_of(EVERY * 5) {
        dam::pass(shell, &mut dams, STEP * 5.0);
        changed = world.list::<Dam>(place) != dams;
    }
    // Not each time, because then nothing next to a river would ever be at rest.
    if world.tick.is_multiple_of(EVERY * 50) && world.tick < world.list_changed::<Dam>(place) + EVERY * 60 {
        flood.rouse();
    }
    if changed {
        world.list_set(place, &dams);
    }
}

/// Lets water run where people dug. Call it on the server in every tick.
pub fn run_water(world: &mut World) {
    if !world.tick.is_multiple_of(EVERY) {
        return;
    }
    let Some(lands) = world.derived_before::<Lands>() else { return };
    let floods = world.derived::<Floods>();
    let mut floods = floods.0.lock().unwrap_or_else(PoisonError::into_inner);
    floods.retain(|place, _| lands.of(*place).is_some());
    for (place, shell) in lands.all() {
        let when =
            |world: &World| world.list_changed::<Run>(place).max(world.changed::<Looked>(place).unwrap_or(0));
        // Unless this is another world, or somebody went back in time.
        let known = floods.remove(&place).filter(|(written, _)| *written == when(world));
        let mut flood = known.map_or_else(|| Flood::remember(world, shell, place), |(_, flood)| flood);
        hold_back(world, place, shell, &mut flood);
        let before = flood.next;
        flood.wake(shell);
        if flood.next != before {
            world.insert(place, Looked { next: flood.next });
        }
        if flood.moves.is_empty() {
            floods.insert(place, (when(world), flood));
            continue;
        }
        flood.press(shell);
        let told = flood.step(shell);
        // By region, so that each list is looked through once.
        let mut lists: BTreeMap<[i32; 3], Vec<Basin>> = BTreeMap::new();
        for key in told {
            lists.entry(flood.cells[&key].region).or_default().push(key);
        }
        for keys in lists.into_values() {
            let holder = holder(world, shell, place, middle_of(flood.cells[&keys[0]].region));
            let mut known: BTreeMap<Basin, usize> = BTreeMap::new();
            for (index, pool) in world.list::<Pool>(holder).iter().enumerate() {
                known.insert((pool.face as u8, pool.x, pool.y, pool.floor), index);
            }
            let mut gone = Vec::new();
            for key in keys {
                let Some(cell) = flood.cells.get_mut(&key) else { continue };
                let wet = cell.source.is_none() && cell.deep > FILM;
                cell.told = if wet { cell.surface() } else { 0.0 };
                let pool = Pool {
                    face: u16::from(key.0),
                    x: key.1,
                    y: key.2,
                    level: cell.told,
                    deep: cell.deep,
                    floor: key.3,
                };
                match (known.get(&key), wet) {
                    (Some(index), true) => {
                        world.list_edit::<Pool>(holder, *index, |old| *old = pool);
                    }
                    (None, true) => {
                        world.list_push(holder, pool);
                    }
                    (Some(index), false) => gone.push(*index),
                    (None, false) => {}
                }
            }
            // From the end on, because the last one takes the place of the one that goes.
            gone.sort_unstable();
            for index in gone.into_iter().rev() {
                world.list_remove::<Pool>(holder, index);
            }
        }
        if world.tick.is_multiple_of(EVERY * 32) {
            flood.tidy();
        }
        flood.write_down(world, place);
        floods.insert(place, (when(world), flood));
    }
}
