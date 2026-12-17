//! Water that runs where people dig. A river, a lake or the sea next to a hole fills it, runs over its edge and on
//! downhill, until it finds other water or the ground has taken it all.
//!
//! The land is divided into columns about a metre wide, and only those that are wet or next to something wet are looked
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
        spare: u16 = 0,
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
        face: u8 = 0,
        still: u8 = 0,
        moves: u8 = 0,
        spare: u8 = 0,
    }

    /// The strokes before this one were already looked at for water. Only the server needs it.
    pub struct Looked {
        next: u32 = 0,
    }
}

/// Which column: the face of the land, and steps along both sides.
pub(crate) type Column = (u8, i32, i32);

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

impl Cell {
    fn new(shell: &Shell, (face, x, y): Column) -> Self {
        let (zero, up) = middle(shell, face, f64::from(x), f64::from(y));
        let ground = open_ground(shell, zero, up.narrow());
        let at = zero + up * f64::from(ground);
        let land = &shell.field().recipe().land;
        let sea = (land.sea > NO_SEA).then_some(land.sea);
        let river = shell.river_at(at).filter(|water| water.far < water.half);
        // Only what is in its bed is in the river.
        let river = river.filter(|water| water.level - ground < water.deep + 8.0).map(|water| water.level);
        let source = sea.into_iter().chain(river).reduce(f32::max).filter(|level| *level > ground + 0.02);
        Self { ground, deep: 0.0, source, told: 0.0, region: region_of(at), still: 0, speed: [0.0; 4] }
    }

    fn level(&self) -> f32 {
        self.source.unwrap_or(self.ground + self.deep)
    }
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
    cells: BTreeMap<Column, Cell>,
    moves: BTreeSet<Column>,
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
            let key = (run.face, run.x, run.y);
            #[cfg(fault = "water_forgets_its_speed")]
            let run = &Run { east: 0.0, west: 0.0, south: 0.0, north: 0.0, ..*run };
            let (deep, told, region) = (run.deep, run.told, [run.region_x, run.region_y, run.region_z]);
            flood.cells.insert(
                key,
                Cell {
                    deep,
                    told,
                    region,
                    still: run.still,
                    speed: [run.east, run.west, run.south, run.north],
                    ..Cell::new(shell, key)
                },
            );
            if run.moves != 0 {
                flood.moves.insert(key);
            }
        }
        flood.count();
        flood
    }

    fn count(&mut self) {
        self.wet = self.cells.values().filter(|cell| cell.deep > 0.0).count();
    }

    /// Whether a column is written down. All others follow from the ground.
    fn matters(&self, key: &Column) -> bool {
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
                face: key.0,
                still: cell.still,
                moves: u8::from(self.moves.contains(key)),
                spare: 0,
            })
            .collect();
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
            if !water_near(shell, stroke.at, stroke.radius + 3.0) && !all.iter().any(|key| self.matters(key))
            {
                self.cells.retain(|key, _| !all.contains(key));
                continue;
            }
            for key in all {
                let mut cell = Cell::new(shell, key);
                if let Some(old) = self.cells.get(&key) {
                    // As much water as before, only higher or lower. It stays in the list where it is.
                    cell =
                        Cell { deep: old.deep, told: old.told, region: old.region, speed: old.speed, ..cell };
                }
                self.cells.insert(key, cell);
                self.moves.insert(key);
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

    /// One step. Gives every column that everybody has to hear about.
    fn step(&mut self, shell: &Shell) -> Vec<Column> {
        // What goes from where to where.
        let mut runs: Vec<(Column, Column, f32)> = Vec::new();
        let mut leaves: BTreeMap<Column, f32> = BTreeMap::new();
        for one in &self.moves.clone() {
            for (way, other) in beside(shell, *one).into_iter().enumerate() {
                if self.moves.contains(&other) && other < *one {
                    continue;
                }
                let Some(here) = self.cells.get(one).copied() else { continue };
                let there = *self.cells.entry(other).or_insert_with(|| Cell::new(shell, other));
                // The one that is no river remembers the speed, or the first of the two.
                let (owner, slot, sign) = match (here.source, there.source) {
                    (Some(_), Some(_)) => continue,
                    (None, Some(_)) => (*one, way, 1.0),
                    (None, None) if *one < other => (*one, way, 1.0),
                    _ => {
                        let back = beside(shell, other).iter().position(|next| next == one);
                        (other, back.unwrap_or(way ^ 1), -1.0)
                    }
                };
                let before = self.cells[&owner].speed[slot] * sign;
                let speed = (before + FALLS * STEP * (here.level() - there.level())) * KEEPS;
                let speed = speed.clamp(-FASTEST, FASTEST);
                let (from, to, high, low) =
                    if speed > 0.0 { (*one, other, here, there) } else { (other, *one, there, here) };
                let dry = low.deep <= 0.0 && low.source.is_none();
                let holds = if dry { HOLDS } else { 0.0 };
                let deep = high.level() - high.ground.max(low.ground) - holds;
                let goes = deep > 0.0 && !(dry && self.wet >= MOST);
                let run = if goes { speed.abs() * STEP * deep.min(SURFACE) } else { 0.0 };
                if let Some(cell) = self.cells.get_mut(&owner) {
                    cell.speed[slot] = if goes { speed * sign } else { 0.0 };
                }
                if run > 0.0 {
                    runs.push((from, to, run));
                    *leaves.entry(from).or_default() += run;
                }
            }
        }
        let mut change: BTreeMap<Column, f32> = BTreeMap::new();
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
            cell.still = if (cell.deep - before).abs() < QUIET { cell.still + 1 } else { 0 };
            if cell.still < REST {
                moves.insert(key);
            } else if cell.deep <= 0.0 {
                // Nobody writes it down, so it has nothing to remember.
                (cell.still, cell.speed) = (0, [0.0; 4]);
            }
            let wet = cell.deep > FILM;
            if wet != (cell.told != 0.0) || (wet && (cell.level() - cell.told).abs() > TOLD) {
                told.push(key);
            }
        }
        self.moves = moves;
        self.count();
        told
    }

    /// Forgets dry columns that are at rest.
    fn tidy(&mut self) {
        let moves = &self.moves;
        self.cells.retain(|key, cell| cell.deep > 0.0 || cell.told != 0.0 || moves.contains(key));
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
        let told = flood.step(shell);
        // By region, so that each list is looked through once.
        let mut lists: BTreeMap<[i32; 3], Vec<Column>> = BTreeMap::new();
        for key in told {
            lists.entry(flood.cells[&key].region).or_default().push(key);
        }
        for keys in lists.into_values() {
            let holder = holder(world, shell, place, middle_of(flood.cells[&keys[0]].region));
            let mut known: BTreeMap<Column, usize> = BTreeMap::new();
            for (index, pool) in world.list::<Pool>(holder).iter().enumerate() {
                known.insert((pool.face as u8, pool.x, pool.y), index);
            }
            let mut gone = Vec::new();
            for key in keys {
                let Some(cell) = flood.cells.get_mut(&key) else { continue };
                let wet = cell.source.is_none() && cell.deep > FILM;
                cell.told = if wet { cell.level() } else { 0.0 };
                let pool = Pool {
                    face: u16::from(key.0),
                    x: key.1,
                    y: key.2,
                    level: cell.told,
                    deep: cell.deep,
                    spare: 0,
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
