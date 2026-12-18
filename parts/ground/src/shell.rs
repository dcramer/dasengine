//! Ground that is ready to be asked how far away it is. Works out small pieces when somebody comes near, and keeps
//! them for a while.

use crate::{
    Columns, Dam, Exposed, Field, Grown, Land, Recipe, Region, Stroke, Stroke3,
    columns::{COUNTS, UNEVEN},
    dam,
    flood::{Basin, Column, Pool, column_at, middle, open_ground},
    growth::{ROOTS, Stem},
    river::{self, Water},
    scans::Scans,
};
use das_entity::{Derived, Entity, World};
use das_math::{DVec3, Vec3};
use das_physics::{Ground, Grounds};
use std::{
    collections::{BTreeMap, HashMap},
    fmt,
    sync::{
        Arc, Mutex, MutexGuard, PoisonError,
        atomic::{AtomicU32, Ordering},
    },
};

/// Cells along the side of a patch, and in the height of a brick.
const SIDE: i32 = 8;
/// Columns before the first one of a patch, which only help to find slopes.
const EDGE: usize = 2;
const WIDE: usize = SIDE as usize + 1 + 2 * EDGE;
/// Samples along each side of a brick, with one more at each end.
const TALL: usize = SIDE as usize + 3;
/// Metres along the side of a region of strokes.
pub(crate) const REGION: f64 = 32.0;
/// Nobody fills up higher than this above the first surface.
pub(crate) const HIGHEST_FILL: f32 = 40.0;
/// Pieces that nobody asked about for so many refreshes are forgotten, once there are more than [`MANY`].
const PATIENCE: u32 = 600;
const MANY: usize = 20_000;
/// Where something was filled up near a patch, nothing counts as further away than this.
const CAREFUL: f32 = 4.0;
/// A patch knows every tree and stone within this many metres of it, and says nothing about those further away.
const AROUND: f32 = 5.0;
/// The matter of a stroke that only takes away what grew at its middle.
pub(crate) const FELLED: u16 = u16::MAX;

/// A square of columns.
struct Patch {
    columns: Arc<Columns>,
    strokes: Vec<Stroke3>,
    /// What grows in it and around it, whether somebody took it away or not.
    grown: Arc<[Grown]>,
    stems: Vec<Stem>,
    /// Something was filled up close by.
    careful: bool,
    /// A river may have cut through it.
    valley: bool,
    used: AtomicU32,
}

/// A cube of samples in a patch. `None` if there are no caves or holes in it, so the columns alone say it all.
struct Brick {
    values: Option<Box<[f32]>>,
    used: AtomicU32,
}

type PatchKey = (u8, i32, i32);

#[derive(Default)]
struct Pieces {
    patches: HashMap<PatchKey, Arc<Patch>>,
    bricks: HashMap<(PatchKey, i32), Arc<Brick>>,
}

/// What people did to a land, by region.
#[derive(Clone, Debug, Default)]
pub(crate) struct Strokes {
    regions: BTreeMap<[i32; 3], Held>,
    /// The highest point that was filled up, in metres above the zero level.
    top: f32,
}

#[derive(Clone, Debug)]
struct Held {
    holder: Entity,
    strokes: Vec<Stroke3>,
    pools: Vec<Pool>,
}

pub(crate) fn region_of(at: DVec3) -> [i32; 3] {
    [at.x, at.y, at.z].map(|part| (part / REGION).floor() as i32)
}

pub(crate) fn middle_of([x, y, z]: [i32; 3]) -> DVec3 {
    DVec3::new(f64::from(x) + 0.5, f64::from(y) + 0.5, f64::from(z) + 0.5) * REGION
}

impl Strokes {
    /// Every stroke that comes within `margin` of a box, in the order they were made.
    fn near(&self, low: DVec3, high: DVec3, margin: f64) -> Vec<Stroke3> {
        let mut found = self.all_near(low, high, margin);
        found.retain(|stroke| stroke.matter != FELLED);
        found
    }

    fn all_near(&self, low: DVec3, high: DVec3, margin: f64) -> Vec<Stroke3> {
        let mut found = Vec::new();
        if self.regions.is_empty() {
            return found;
        }
        let reach = f64::from(crate::DEEPEST_STROKE) + margin;
        let reach = DVec3::new(reach, reach, reach);
        let (from, to) = (region_of(low - reach), region_of(high + reach));
        let mut look = |held: &Held| {
            for stroke in &held.strokes {
                let nearest = stroke.at.max(low).min(high);
                if nearest.distance(stroke.at) <= f64::from(stroke.radius + UNEVEN) + margin {
                    found.push(*stroke);
                }
            }
        };
        let inside = |key: &[i32; 3]| (0..3).all(|axis| (from[axis]..=to[axis]).contains(&key[axis]));
        let boxes: i64 = (0..3).map(|axis| i64::from(to[axis] - from[axis]) + 1).product();
        if boxes > self.regions.len() as i64 {
            self.regions.iter().filter(|(key, _)| inside(key)).for_each(|(_, held)| look(held));
        } else {
            for x in from[0]..=to[0] {
                for y in from[1]..=to[1] {
                    let regions = self.regions.range([x, y, from[2]]..=[x, y, to[2]]);
                    regions.for_each(|(_, held)| look(held));
                }
            }
        }
        found.sort_by_key(|stroke| stroke.order);
        found
    }
}

/// One land with everything that was done to it.
pub struct Shell {
    field: Arc<Field>,
    strokes: Arc<Strokes>,
    /// Water that people let loose: how high it stands and how deep it is.
    pools: BTreeMap<Basin, (f32, f32)>,
    pub(crate) dams: Vec<Dam>,
    pieces: Mutex<Pieces>,
    /// Goes up with every change.
    version: u32,
    now: AtomicU32,
}

impl fmt::Debug for Shell {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "ground with {} regions that were changed", self.strokes.regions.len())
    }
}

/// Between four numbers at the corners of a cell.
fn blend4(values: &[f32], at: usize, wide: usize, x: f32, y: f32) -> f32 {
    let low = values[at] + (values[at + 1] - values[at]) * x;
    let high = values[at + wide] + (values[at + wide + 1] - values[at + wide]) * x;
    low + (high - low) * y
}

impl Shell {
    /// Ground that nobody has touched.
    pub fn new(recipe: Recipe) -> Self {
        Self::of(Field::new(recipe))
    }

    /// Without anything that people did.
    pub fn of(field: Field) -> Self {
        Self::with(Arc::new(field), Arc::default(), Vec::new(), Pieces::default(), 1)
    }

    fn with(field: Arc<Field>, strokes: Arc<Strokes>, dams: Vec<Dam>, pieces: Pieces, version: u32) -> Self {
        let pools = strokes.regions.values().flat_map(|held| &held.pools);
        let pools = pools
            .map(|pool| ((pool.face as u8, pool.x, pool.y, pool.floor), (pool.level, pool.deep)))
            .collect();
        Self { field, strokes, pools, dams, pieces: Mutex::new(pieces), version, now: AtomicU32::new(0) }
    }

    /// The river or lake at a point as it is just now, behind and below dams.
    pub(crate) fn river_at(&self, at: DVec3) -> Option<Water> {
        if self.dams.is_empty() {
            return self.field.river_at(at);
        }
        let (bend, zero) = self.field.nearest_bend(at).unzip();
        let [river, lake] = self.field.waters_at(at);
        let river = match (river, bend, zero) {
            (Some(water), Some(bend), Some(zero)) => {
                dam::changed(&self.field.recipe().bends, &self.dams, bend, zero, water)
            }
            _ => river,
        };
        [river, lake].into_iter().flatten().min_by(|a, b| a.side().total_cmp(&b.side()))
    }

    pub fn field(&self) -> &Arc<Field> {
        &self.field
    }

    /// Goes up whenever someone digs or fills.
    pub fn version(&self) -> u32 {
        self.version
    }

    /// What was done within `margin` metres of a box in the place, in the order it was done.
    pub fn strokes(&self, low: DVec3, high: DVec3, margin: f64) -> Vec<Stroke3> {
        self.strokes.near(low, high, margin)
    }

    /// A number that changes when anyone digs, fills or fells something within `reach` metres of a point.
    pub fn changes_near(&self, at: DVec3, reach: f64) -> u64 {
        let around = DVec3::new(reach, reach, reach);
        self.strokes.all_near(at - around, at + around, 0.0).iter().fold(0, |sum: u64, stroke| {
            (sum.rotate_left(7) ^ u64::from(stroke.order)).wrapping_mul(0x9E37_79B9_7F4A_7C15)
        })
    }

    /// Whether nobody has dug, filled or felled anything on this land yet.
    pub fn is_untouched(&self) -> bool {
        self.strokes.regions.values().all(|held| held.strokes.is_empty())
    }

    /// Every stroke on this land, in no order that matters.
    pub(crate) fn all_strokes(&self) -> impl Iterator<Item = &Stroke3> {
        self.strokes.regions.values().flat_map(|held| &held.strokes)
    }

    /// Water that people let loose, to draw it: for each wet column its middle on the surface of the water, how deep
    /// it is, and which column it is. The last number is 0 on the open ground, and another one for each hollow below it.
    /// [`Shell::pool_corner`] gives the corners.
    pub fn pools(&self) -> impl Iterator<Item = ((u8, i32, i32, i16), DVec3, f32)> {
        self.pools.iter().map(|(key, (level, deep))| {
            let (zero, up) = middle(self, key.0, f64::from(key.1), f64::from(key.2));
            (*key, zero + up * f64::from(*level), *deep)
        })
    }

    /// How high the water of a column stands, in metres above the zero level.
    pub fn pool_level(&self, column: (u8, i32, i32, i16)) -> Option<f32> {
        self.pools.get(&column).map(|(level, _)| *level)
    }

    /// The corner of a column with the lowest numbers, so many metres above the zero level.
    pub fn pool_corner(&self, (face, x, y): (u8, i32, i32), level: f32) -> DVec3 {
        let (zero, up) = middle(self, face, f64::from(x) - 0.5, f64::from(y) - 0.5);
        zero + up * f64::from(level)
    }

    /// All water of a column.
    fn pools_of(&self, (face, x, y): Column) -> impl Iterator<Item = (f32, f32)> {
        self.pools.range((face, x, y, i16::MIN)..=(face, x, y, i16::MAX)).map(|(_, pool)| *pool)
    }

    /// The water that a point is in or over, and not what is above the roof of its cave.
    fn pool_at(&self, at: DVec3) -> Option<(Column, f32, f32)> {
        if self.pools.is_empty() {
            return None;
        }
        let key = column_at(self, at);
        let height = self.field.grid.locate(at).height as f32;
        // Below its bed it is dry, as in a cave.
        let pools = self.pools_of(key).filter(|(level, deep)| level - height < deep + 0.6);
        pools.max_by(|a, b| a.0.total_cmp(&b.0)).map(|(level, deep)| (key, level, deep))
    }

    pub(crate) fn holder(&self, region: [i32; 3]) -> Option<Entity> {
        self.strokes.regions.get(&region).map(|held| held.holder)
    }

    fn pieces(&self) -> MutexGuard<'_, Pieces> {
        self.pieces.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn patch(&self, key: PatchKey) -> Arc<Patch> {
        let now = self.now.load(Ordering::Relaxed);
        if let Some(patch) = self.pieces().patches.get(&key) {
            patch.used.store(now, Ordering::Relaxed);
            return patch.clone();
        }
        let (face, x, y) = key;
        let first = [x * SIDE - EDGE as i32, y * SIDE - EDGE as i32];
        let columns = Arc::new(self.field.columns(face, first, 1, WIDE, WIDE));
        let grown = self.grown_around(face, [x * SIDE, y * SIDE]);
        let patch = Arc::new(self.finish(columns, grown, now));
        self.pieces().patches.insert(key, patch.clone());
        patch
    }

    /// Adds what was done there.
    fn finish(&self, columns: Arc<Columns>, grown: Arc<[Grown]>, now: u32) -> Patch {
        let (mut low, mut high) = (columns.origin, columns.origin);
        let deepest = self.field.recipe().land.diggable + crate::DEEPEST_STROKE;
        for i in 0..columns.foot.len() {
            for off in [-deepest, HIGHEST_FILL] {
                let at = columns.origin + (columns.foot[i] + columns.up[i] * (columns.rise[i] + off)).wide();
                (low, high) = (low.min(at), high.max(at));
            }
        }
        let strokes = self.strokes.near(low, high, f64::from(COUNTS));
        let careful = self.strokes.near(low, high, 24.0).iter().any(|stroke| stroke.matter > 0);
        let stands = |grown: &&Grown| self.stands(grown);
        let stem = |grown: &Grown| Stem::of(grown, &self.field, columns.origin);
        let stems = grown.iter().filter(stands).map(stem).collect();
        let wide = (high - low).length() * 0.5;
        let valley = !self
            .field
            .rivers
            .around(columns.origin - columns.up[0].wide() * columns.base, wide as f32)
            .is_empty();
        Patch { columns, strokes, grown, stems, careful, valley, used: AtomicU32::new(now) }
    }

    /// What is solid and grows on a patch, or up to [`AROUND`] metres from it.
    fn grown_around(&self, face: u8, first: [i32; 2]) -> Arc<[Grown]> {
        let field = &self.field;
        let solid: Vec<usize> = (0..field.recipe().growths.len())
            .filter(|which| field.recipe().growths[*which].is_solid())
            .collect();
        if solid.is_empty() {
            return Arc::default();
        }
        // Cells are up to a third smaller than they should be in some corners of a ball.
        let more = (f64::from(AROUND + field.widest) / field.grid.cell * 1.45).ceil() as i32;
        let mut squares: Vec<(u8, [i32; 2], [i32; 2])> = Vec::new();
        let (low, high) = (first.map(|at| at - more), first.map(|at| at + SIDE + more));
        if low.iter().all(|low| *low >= 0) && high.iter().all(|high| *high <= field.grid.cells) {
            squares.push((face, low, high));
        } else if field.grid.radius > 0.0 && !cfg!(fault = "woods_end_at_a_corner") {
            // Around the corner the next face counts its cells another way.
            const STEPS: i32 = 8;
            let wide = (high[0] - low[0]) / STEPS + 2;
            for i in 0..=STEPS {
                for j in 0..=STEPS {
                    let part = |axis: usize, i: i32| {
                        f64::from(low[axis])
                            + f64::from(high[axis] - low[axis]) * f64::from(i) / f64::from(STEPS)
                    };
                    let there = field.grid.locate(field.grid.column(face, part(0, i), part(1, j)).0);
                    let at = [there.x as i32, there.y as i32];
                    match squares.iter_mut().find(|(known, ..)| *known == there.face) {
                        Some((_, low, high)) => {
                            for axis in 0..2 {
                                low[axis] = low[axis].min(at[axis] - wide);
                                high[axis] = high[axis].max(at[axis] + wide);
                            }
                        }
                        None => squares.push((there.face, at.map(|at| at - wide), at.map(|at| at + wide))),
                    }
                }
            }
        } else {
            squares.push((face, low, high));
        }
        let all = squares.into_iter().flat_map(|(face, low, high)| {
            solid.iter().flat_map(move |which| field.grown(*which, face, low, high))
        });
        all.collect()
    }

    /// Whether nobody felled it or dug its ground away.
    pub fn stands(&self, grown: &Grown) -> bool {
        if self.strokes.regions.is_empty() {
            return true;
        }
        let near = self.strokes.all_near(grown.foot, grown.foot, f64::from(ROOTS));
        !near.iter().any(|stroke| {
            let far = stroke.at.distance(grown.foot) as f32;
            #[cfg(fault = "felled_trees_stay_solid")]
            let felled = false;
            #[cfg(not(fault = "felled_trees_stay_solid"))]
            let felled = far < 0.05;
            if stroke.matter == FELLED { felled } else { far < stroke.radius + ROOTS }
        })
    }

    /// What of one line of the recipe stands between two columns of a face now. See [`Field::grown`].
    pub fn grown(&self, which: usize, face: u8, first: [i32; 2], end: [i32; 2]) -> Vec<Grown> {
        let mut found = self.field.grown(which, face, first, end);
        found.retain(|grown| self.stands(grown));
        found
    }

    /// The tree, bush or stone that is nearest to a point, if it is within `reach` metres. A ray that hits ground can
    /// ask what it hit.
    pub fn nearest_grown(&self, at: DVec3, reach: f32) -> Option<Grown> {
        self.nearest_that(at, reach, |_| true)
    }

    /// The same, but only what `suits`.
    pub fn nearest_that(&self, at: DVec3, reach: f32, suits: impl Fn(&Grown) -> bool) -> Option<Grown> {
        let there = self.field.grid.locate(at);
        let growths = &self.field.recipe().growths;
        let mut best: Option<(f32, Grown)> = None;
        let mut offer = |grown: &Grown| {
            let far = Stem::of(grown, &self.field, at).distance(Vec3::ZERO).0;
            if far <= reach && best.is_none_or(|(least, _)| far < least) && suits(grown) && self.stands(grown)
            {
                best = Some((far, *grown));
            }
        };
        let (patch, ..) = self.cell(&there);
        patch.grown.iter().for_each(&mut offer);
        // What nobody bumps into is in no list, and the list only has what is close by.
        let more = (f64::from(reach) / self.field.grid.cell * 1.45).ceil().min(200.0) as i32 + 1;
        let mut middles = vec![there];
        // A round world is made of six faces, and another one may begin within reach.
        #[cfg(not(fault = "searches_end_at_an_edge"))]
        for side in [Vec3::X, -Vec3::X, Vec3::Y, -Vec3::Y, Vec3::Z, -Vec3::Z] {
            let next = self.field.grid.locate(at + (side * reach).wide());
            if middles.iter().all(|known| known.face != next.face) {
                middles.push(next);
            }
        }
        for which in (0..growths.len()).filter(|which| reach > 1.0 || !growths[*which].is_solid()) {
            for middle in &middles {
                let (x, y) = (middle.x as i32, middle.y as i32);
                let found = self.field.grown(which, middle.face, [x - more, y - more], [x + more, y + more]);
                found.iter().for_each(&mut offer);
            }
        }
        best.map(|(_, grown)| grown)
    }

    fn brick(&self, key: PatchKey, patch: &Patch, level: i32) -> Arc<Brick> {
        let now = self.now.load(Ordering::Relaxed);
        if let Some(brick) = self.pieces().bricks.get(&(key, level)) {
            brick.used.store(now, Ordering::Relaxed);
            return brick.clone();
        }
        let first = level * SIDE - 1;
        let columns = &patch.columns;
        let mut values = vec![0.0; TALL * TALL * TALL];
        let mut special = false;
        for y in 0..TALL {
            for x in 0..TALL {
                let column = (y + EDGE - 1) * WIDE + x + EDGE - 1;
                let out = &mut values[(y * TALL + x) * TALL..][..TALL];
                self.field.along(columns, column, first, 1, &patch.strokes, out);
                for (i, value) in out.iter().enumerate() {
                    let height = (f64::from(first + i as i32) * self.field.grid.cell - columns.base) as f32;
                    special |= *value != (height - columns.rise[column]) * columns.tilt[column];
                }
            }
        }
        let values = special.then(|| values.into_boxed_slice());
        let brick = Arc::new(Brick { values, used: AtomicU32::new(now) });
        self.pieces().bricks.insert((key, level), brick.clone());
        brick
    }

    /// Whether a point is in a hole that somebody dug, below where the ground first was.
    pub fn is_dug(&self, at: DVec3) -> bool {
        let holes = self.strokes(at, at, f64::from(UNEVEN));
        let inside = |stroke: &Stroke3| stroke.at.distance(at) < f64::from(stroke.radius + UNEVEN);
        holes.iter().any(|stroke| stroke.matter == 0 && inside(stroke)) && self.above_first(at) < 0.0
    }

    /// Whether the sea is at a point below its level. It is not in a hole, unless that is in the bottom of the sea. What
    /// runs into other holes is in [`Shell::pools`].
    fn sea_is_at(&self, at: DVec3, height: f64) -> bool {
        if cfg!(fault = "the_sea_is_in_every_cave") || !self.is_dug(at) {
            return true;
        }
        let first = height as f32 - self.above_first(at);
        let up = self.field.grid.up(at);
        first < self.field.recipe().land.sea
            && open_ground(self, at - up.wide() * height, up) < height as f32 + 0.1
    }

    /// Holes that go through the level of the sea without the sea in them: their middles and how wide they are. Those
    /// nearest to a point come first, and none is further away than `reach` metres.
    pub fn holes_in_the_sea(&self, near: DVec3, reach: f64) -> Vec<(DVec3, f32)> {
        let sea = self.field.recipe().land.sea;
        if sea <= NO_SEA {
            return Vec::new();
        }
        let around = DVec3::new(reach, reach, reach);
        let mut found = self.strokes(near - around, near + around, 0.0);
        found.retain(|stroke| {
            let height = self.field.grid.locate(stroke.at).height as f32;
            if stroke.matter != 0 || (height - sea).abs() >= stroke.radius || stroke.at.distance(near) > reach
            {
                return false;
            }
            // On a shore a part of it is in the sea.
            let up = self.field.grid.up(stroke.at);
            let on = stroke.at + (up * (sea - height)).wide();
            let across = if up.y.abs() < 0.9 { Vec3::Y } else { Vec3::X };
            let side = up.cross(across).direction_or(Vec3::X) * stroke.radius;
            let other = up.cross(side);
            [Vec3::ZERO, side, -side, other, -other].iter().all(|off| self.above_first(on + off.wide()) < 0.0)
        });
        found.sort_by(|a, b| a.at.distance(near).total_cmp(&b.at.distance(near)));
        found.into_iter().map(|stroke| (stroke.at, stroke.radius + UNEVEN)).collect()
    }

    /// Metres from the first surface, straight up, before anyone dug. Less than 0 below it.
    pub fn above_first(&self, at: DVec3) -> f32 {
        let found = self.field.grid.locate(at);
        let (patch, cell, (x, y)) = self.cell(&found);
        (found.height - patch.columns.base) as f32 - blend4(&patch.columns.rise, cell, WIDE, x, y)
    }

    /// The patch for a point, the first of the four columns around it, and how far it is between them.
    fn cell(&self, found: &crate::Located) -> (Arc<Patch>, usize, (f32, f32)) {
        let (x, y) = (found.x.floor(), found.y.floor());
        let (cell_x, cell_y) = (x as i32, y as i32);
        let patch = self.patch((found.face, cell_x.div_euclid(SIDE), cell_y.div_euclid(SIDE)));
        let inside = |cell: i32| cell.rem_euclid(SIDE) as usize + EDGE;
        (patch, inside(cell_y) * WIDE + inside(cell_x), ((found.x - x) as f32, (found.y - y) as f32))
    }

    /// The point on the ground that is straight above or below another one, before anyone dug.
    pub fn first_surface(&self, at: DVec3) -> DVec3 {
        at - self.field.grid.up(at).wide() * f64::from(self.above_first(at))
    }

    /// The same after everybody dug and filled: where rain from above would fall.
    pub fn open_surface(&self, at: DVec3) -> DVec3 {
        let up = self.field.grid.up(at);
        let first = self.first_surface(at);
        let height =
            if self.field.grid.radius > 0.0 { first.length() - self.field.grid.radius } else { first.y };
        let zero = first - up.wide() * height;
        zero + up.wide() * f64::from(open_ground(self, zero, up))
    }

    /// What the ground is made of at a point. See [`Matter::number`](crate::Matter).
    pub fn matter_at(&self, at: DVec3) -> u16 {
        let found = self.field.grid.locate(at);
        let above = self.above_first(at);
        let level = self.distance(at).1.dot(self.field.grid.up(at));
        let spot = Exposed { at, level, height: found.height as f32, depth: -above };
        self.field.matter_at(spot, &self.strokes.near(at, at, 0.5))
    }

    /// Takes over what is still right from an older one.
    fn take_from(&mut self, old: &Self, changed: &[Stroke3]) {
        let mut pieces = std::mem::take(&mut *old.pieces());
        self.now = AtomicU32::new(old.now.load(Ordering::Relaxed));
        if changed.is_empty() {
            // Only water moved.
            *self.pieces() = pieces;
            return;
        }
        let cell = self.field.grid.cell;
        let mut stale: Vec<PatchKey> = Vec::new();
        for (key, patch) in &pieces.patches {
            let near = |stroke: &Stroke3| {
                let off = (stroke.at - patch.columns.origin).narrow();
                let up = patch.columns.up[patch.columns.up.len() / 2];
                let side = (off - up * off.dot(up)).length();
                side < stroke.radius + 26.0 + (f64::from(WIDE as u32) * cell) as f32
            };
            #[cfg(fault = "dug_ground_is_kept")]
            let near = |stroke: &Stroke3| near(stroke) && false;
            if changed.iter().any(near) {
                stale.push(*key);
            }
        }
        for key in stale {
            let Some(old) = pieces.patches.remove(&key) else { continue };
            let used = old.used.load(Ordering::Relaxed);
            pieces.patches.insert(key, Arc::new(self.finish(old.columns.clone(), old.grown.clone(), used)));
        }
        pieces.bricks.retain(|((face, x, y), level), _| {
            let middle = |i: i32| (f64::from(i) + 0.5) * f64::from(SIDE);
            let height = middle(*level) * cell;
            let middle =
                self.field.grid.point(crate::Located { face: *face, x: middle(*x), y: middle(*y), height });
            // From the middle of a cube of samples to its corner, where cells are largest.
            let reach = cell * f64::from(TALL as u32) * 1.2;
            changed
                .iter()
                .all(|stroke| stroke.at.distance(middle) > f64::from(stroke.radius + COUNTS) + reach)
        });
        *self.pieces() = pieces;
    }

    /// Forgets what nobody needs any more.
    fn tidy(&self) {
        let now = self.now.fetch_add(1, Ordering::Relaxed).wrapping_add(1);
        let mut pieces = self.pieces();
        let fresh = |used: &AtomicU32| now.wrapping_sub(used.load(Ordering::Relaxed)) < PATIENCE;
        if pieces.patches.len() > MANY && now.is_multiple_of(64) {
            pieces.patches.retain(|_, patch| fresh(&patch.used));
        }
        if pieces.bricks.len() > MANY && now % 64 == 32 {
            pieces.bricks.retain(|_, brick| fresh(&brick.used));
        }
    }
}

impl Ground for Shell {
    fn distance(&self, at: DVec3) -> (f32, Vec3) {
        let found = self.field.grid.locate(at);
        let up = self.field.grid.up(at);
        let top = self.field.high.max(self.strokes.top) + self.field.tallest;
        let over = (found.height - f64::from(top)) as f32;
        if over > 2.0 {
            return (over, up);
        }
        let (patch, cell, part) = self.cell(&found);
        let (mut far, mut way) = self.land(at, &found, &patch, cell, part);
        if self.field.tallest > 0.0 && far > -1.0 {
            let here = (at - patch.columns.origin).narrow();
            for stem in &patch.stems {
                let (stem_far, out) = stem.distance(here);
                if stem_far < far {
                    (far, way) = (stem_far, out);
                }
            }
            if far > AROUND {
                // There may be more of them just outside the patch.
                let rise = blend4(&patch.columns.rise, cell, WIDE, part.0, part.1);
                let above = (found.height - patch.columns.base) as f32 - rise;
                far = far.min(AROUND.max(self.field.clear((above - self.field.tallest).max(0.0))));
            }
        }
        (far, way)
    }

    fn reach(&self) -> f64 {
        let top = f64::from(self.field.high.max(self.strokes.top) + self.field.tallest);
        // Flat land goes on forever.
        if self.field.grid.radius > 0.0 { self.field.grid.radius + top } else { 1e9 }
    }

    fn water_over(&self, at: DVec3) -> Option<f32> {
        let (grid, sea) = (&self.field.grid, self.field.recipe().land.sea);
        let height = if grid.radius > 0.0 { at.length() - grid.radius } else { at.y };
        let over = (f64::from(sea) - height) as f32;
        let sea = (sea > NO_SEA && (over <= 0.0 || self.sea_is_at(at, height))).then_some(over);
        // Only what is in its bed is in the river. A cave below it is dry.
        let river = self.river_at(at).filter(|water| water.far < water.half);
        let river = river.map(|water| (f64::from(water.level) - height, water.deep));
        let river = river.filter(|(over, deep)| *over < f64::from(*deep) + 1.0).map(|(over, _)| over as f32);
        let pool = self.pool_at(at).map(|(_, level, _)| (f64::from(level) - height) as f32);
        sea.into_iter().chain(river).chain(pool).reduce(f32::max)
    }

    fn water_flow(&self, at: DVec3) -> Vec3 {
        // Slower along its banks.
        let across = |water: &Water| (water.far / water.half.max(0.1)).min(1.0);
        let river = self.river_at(at).filter(|water| water.far < water.half);
        if let Some(water) = river {
            return water.flow * (1.0 - across(&water) * across(&water) * 0.8);
        }
        let Some(((face, x, y), level, _)) = self.pool_at(at) else { return Vec3::ZERO };
        // Downhill, and the quicker the steeper.
        let slope = |one: Column, other: Column| {
            let high = |key: &Column| {
                // The same water there, which in a cave can be on another floor.
                let all = self.pools_of(*key).map(|(level, _)| level);
                all.min_by(|a, b| (a - level).abs().total_cmp(&(b - level).abs())).unwrap_or(level)
            };
            high(&one) - high(&other)
        };
        let point = |x: f64, y: f64| middle(self, face, x, y).0;
        let (here_x, here_y) = (f64::from(x), f64::from(y));
        let way = |dx: f64, dy: f64| {
            (point(here_x + dx, here_y + dy) - point(here_x - dx, here_y - dy))
                .narrow()
                .direction_or(Vec3::ZERO)
        };
        let flow = way(1.0, 0.0) * slope((face, x - 1, y), (face, x + 1, y))
            + way(0.0, 1.0) * slope((face, x, y - 1), (face, x, y + 1));
        (flow * 3.0).shortened_to(4.0)
    }
}

/// A sea lower than this is none.
pub(crate) const NO_SEA: f32 = -1e5;

impl Shell {
    /// Metres from the ground itself, without what grows on it.
    fn land(
        &self,
        at: DVec3,
        found: &crate::Located,
        patch: &Patch,
        cell: usize,
        (x, y): (f32, f32),
    ) -> (f32, Vec3) {
        let up = self.field.grid.up(at);
        let columns = &patch.columns;
        let height = (found.height - columns.base) as f32;
        let corner = |i: usize| (height - columns.rise[i]) * columns.tilt[i];
        // The same as between the samples of a column, because they are on a straight line.
        let low = corner(cell) + (corner(cell + 1) - corner(cell)) * x;
        let high = corner(cell + WIDE) + (corner(cell + WIDE + 1) - corner(cell + WIDE)) * x;
        let plain = low + (high - low) * y;
        let normal = |i: usize| columns.normal[i];
        let facing = normal(cell).blend(normal(cell + 1), x);
        let facing = facing.blend(normal(cell + WIDE).blend(normal(cell + WIDE + 1), x), y).direction_or(up);
        // How far the nearest thing is that somebody filled up.
        let filled = patch.strokes.iter().filter(|stroke| stroke.matter > 0);
        let filled = filled.map(|s| s.at.distance(at) as f32 - s.radius - UNEVEN).fold(f32::MAX, f32::min);
        if plain > 1.0 && filled > 1.0 {
            let above = height - blend4(&columns.rise, cell, WIDE, x, y);
            // The walls of a valley are steeper than the hills that `clear` knows.
            #[cfg(not(fault = "rays_miss_the_walls_of_a_valley"))]
            let clear = if patch.valley {
                self.field.clear(above).min(above / (1.0 + river::WALLS))
            } else {
                self.field.clear(above)
            };
            #[cfg(fault = "rays_miss_the_walls_of_a_valley")]
            let clear = self.field.clear(above);
            let free = clear.max(1.0).min(plain).min(filled);
            return (if patch.careful { free.min(CAREFUL) } else { free }, facing);
        }
        let reached = |stroke: &Stroke3| stroke.at.distance(at) as f32 <= stroke.radius + 1.5 + UNEVEN;
        let caves = self.field.caves > 0.0 && plain > -self.field.caves;
        if !caves && !patch.strokes.iter().any(reached) {
            return (plain, facing);
        }
        let level = (found.height / self.field.grid.cell).floor();
        let key = (
            found.face,
            (found.x.floor() as i32).div_euclid(SIDE),
            (found.y.floor() as i32).div_euclid(SIDE),
        );
        let brick = self.brick(key, patch, (level as i32).div_euclid(SIDE));
        let Some(values) = &brick.values else { return (plain, facing) };
        let inside = |cell: f64| (cell as i32).rem_euclid(SIDE) as usize + 1;
        let (i, j, k) = (inside(found.x.floor()), inside(found.y.floor()), inside(level));
        let z = (found.height / self.field.grid.cell - level) as f32;
        let slot = |i: usize, j: usize, k: usize| (j * TALL + i) * TALL + k;
        // The distance and its slope between the eight samples around the point.
        let (mut distance, mut slope) = (0.0, Vec3::ZERO);
        for corner in 0..8 {
            let [a, b, c] = [corner & 1, corner >> 1 & 1, corner >> 2];
            let part = |far: usize, t: f32| if far == 1 { t } else { 1.0 - t };
            let share = part(a, x) * part(b, y) * part(c, z);
            let (i, j, k) = (i + a, j + b, k + c);
            distance += share * values[slot(i, j, k)];
            slope += Vec3::new(
                values[slot(i + 1, j, k)] - values[slot(i - 1, j, k)],
                values[slot(i, j + 1, k)] - values[slot(i, j - 1, k)],
                values[slot(i, j, k + 1)] - values[slot(i, j, k - 1)],
            ) * share;
        }
        // From steps along the grid to directions in the place.
        let near = cell + usize::from(x > 0.5) + if y > 0.5 { WIDE } else { 0 };
        let along = columns.foot[near + 1] - columns.foot[near - 1];
        let across = columns.foot[near + WIDE] - columns.foot[near - WIDE];
        let rise = columns.up[near] * (2.0 * self.field.grid.cell as f32);
        let way = across.cross(rise) * slope.x + rise.cross(along) * slope.y + along.cross(across) * slope.z;
        // The grid turns the other way round, so everything points in.
        let way = if along.cross(across).dot(rise) < 0.0 { -way } else { way };
        (if filled > 1.0 { distance.min(filled) } else { distance }, way.direction_or(facing))
    }
}

/// Every land. Get it with `world.derived::<Lands>()`.
#[derive(Debug, Default)]
pub struct Lands {
    all: BTreeMap<Entity, Arc<Shell>>,
    /// When each holder of strokes was last looked at.
    seen: BTreeMap<Entity, u32>,
}

impl Lands {
    pub fn of(&self, place: Entity) -> Option<&Arc<Shell>> {
        self.all.get(&place)
    }

    pub fn all(&self) -> impl Iterator<Item = (Entity, &Arc<Shell>)> {
        self.all.iter().map(|(place, shell)| (*place, shell))
    }

    /// Tells physics.
    pub(crate) fn offer(&self, world: &mut World) {
        let shells = self.all.iter().map(|(place, shell)| (*place, shell.clone() as Arc<dyn Ground>));
        world.set_derived(Grounds(shells.collect()));
    }
}

impl Derived for Lands {
    fn refresh(&mut self, world: &World) {
        self.all.retain(|place, _| world.has::<Land>(*place));
        for (place, _) in world.view::<&Land>() {
            let Some(recipe) = Recipe::of(world, place) else { continue };
            let known = self.all.get(&place).is_some_and(|shell| *shell.field.recipe() == recipe);
            // A recipe that makes no sense changes nothing. `Recipe::check` says what is wrong with it.
            if !known && recipe.check().is_ok() {
                let version = self.all.get(&place).map_or(1, |shell| shell.version + 1);
                self.all.insert(
                    place,
                    Arc::new(Shell::with(
                        Arc::new(Field::with(recipe, world.derived_before::<Scans>().as_deref())),
                        Arc::default(),
                        dam::of(world, place),
                        Pieces::default(),
                        version,
                    )),
                );
                self.seen.clear();
            }
        }
        // What people did since the last time.
        let mut changed: BTreeMap<Entity, BTreeMap<[i32; 3], Option<Held>>> = BTreeMap::new();
        let mut present: BTreeMap<Entity, usize> = BTreeMap::new();
        for (holder, (region, spot)) in world.view::<(&Region, &das_place::Spot)>() {
            *present.entry(spot.place).or_default() += 1;
            let when = world.list_changed::<Stroke>(holder).max(world.list_changed::<Pool>(holder));
            if self.seen.get(&holder).is_some_and(|seen| when < *seen) {
                continue;
            }
            self.seen.insert(holder, world.tick);
            let Some(shell) = self.all.get(&spot.place) else { continue };
            let key = [region.x, region.y, region.z];
            let place = |stroke: &Stroke| Stroke3 {
                at: middle_of(key) + stroke.at.wide(),
                radius: stroke.radius.clamp(0.0, crate::DEEPEST_STROKE),
                order: stroke.order,
                matter: stroke.matter,
            };
            let mut strokes: Vec<Stroke3> = world.list::<Stroke>(holder).iter().map(place).collect();
            strokes.retain(|stroke| stroke.at.is_finite());
            strokes.sort_by_key(|stroke| stroke.order);
            let mut pools = world.list::<Pool>(holder).to_vec();
            pools.retain(|pool| pool.level.is_finite() && pool.deep.is_finite());
            if shell
                .strokes
                .regions
                .get(&key)
                .is_none_or(|held| held.strokes != strokes || held.holder != holder || held.pools != pools)
            {
                changed.entry(spot.place).or_default().insert(key, Some(Held { holder, strokes, pools }));
            }
        }
        for (place, shell) in &self.all {
            if shell.strokes.regions.len() > present.get(place).copied().unwrap_or(0) {
                for (key, held) in &shell.strokes.regions {
                    if !world.has::<Region>(held.holder) {
                        self.seen.remove(&held.holder);
                        changed.entry(*place).or_default().entry(*key).or_insert(None);
                    }
                }
            }
        }
        for (place, regions) in changed {
            let Some(old) = self.all.get(&place) else { continue };
            let mut strokes = (*old.strokes).clone();
            let mut moved: Vec<Stroke3> = Vec::new();
            for (key, held) in regions {
                let before = strokes.regions.remove(&key).map(|held| held.strokes).unwrap_or_default();
                let after = held.as_ref().map(|held| held.strokes.as_slice()).unwrap_or_default();
                moved.extend(before.iter().filter(|stroke| !after.contains(stroke)));
                moved.extend(after.iter().filter(|stroke| !before.contains(stroke)));
                strokes.regions.extend(held.map(|held| (key, held)));
            }
            let filled = strokes.regions.values().flat_map(|held| &held.strokes);
            let filled = filled.filter(|s| s.matter > 0 && s.matter != FELLED);
            let top = |s: &Stroke3| old.field.grid.locate(s.at).height as f32 + s.radius + UNEVEN;
            strokes.top = filled.map(top).fold(f32::MIN, f32::max);
            // Water is no change of the ground.
            let version = old.version + u32::from(!moved.is_empty());
            let mut shell = Shell::with(
                old.field.clone(),
                Arc::new(strokes),
                old.dams.clone(),
                Pieces::default(),
                version,
            );
            shell.take_from(old, &moved);
            self.all.insert(place, Arc::new(shell));
        }
        for (place, old) in &mut self.all {
            let dams = dam::of(world, *place);
            if old.dams != dams {
                let (field, strokes) = (old.field.clone(), old.strokes.clone());
                let mut shell = Shell::with(field, strokes, dams, Pieces::default(), old.version);
                shell.take_from(old, &[]);
                *old = Arc::new(shell);
            }
        }
        self.all.values().for_each(|shell| shell.tidy());
    }
}
