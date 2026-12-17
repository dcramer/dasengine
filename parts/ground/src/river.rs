//! Rivers and lakes: where they are, and the bed they cut.
//!
//! A river needs to know the land all the way to the sea, so its course cannot be worked out point by point as hills are.
//! It is traced once, when the recipe is read. After that it is data like the rest of the recipe, and everyone cuts the
//! same bed from it. A lake is a river with a single bend.

use crate::{Bend, Field, columns::soft, noise::dice};
use das_math::{DVec3, Vec3, cos, sin};
use std::{
    cmp::Reverse,
    collections::{BTreeMap, BinaryHeap},
};

/// A line of a recipe that starts with `river`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Spring {
    /// Somewhere above or below it.
    pub at: Vec3,
    /// In metres, where it ends. It starts with less than half of that.
    pub wide: f32,
    pub deep: f32,
    /// It gathers its height for falls of so many metres. 0 for rapids.
    pub falls: f32,
}

/// Points of the land that are looked at to find a way to the sea. Enough for a river of about 100 km.
const MOST_STEPS: usize = 400_000;
pub(crate) const MOST_BENDS: usize = 4000;
/// Metres along the side of a cell of the index.
const CELL: f64 = 128.0;
/// Valleys end this far from the water, plus a few times its width.
const VALLEY: f32 = 50.0;
/// Its walls are never steeper than this many metres up for one to the side.
pub(crate) const WALLS: f32 = 5.0;

/// How the land falls to its rivers.
#[derive(Clone, Debug, Default)]
pub(crate) struct Rivers {
    bends: Vec<Bend>,
    /// For each bend whether it is a lake.
    lakes: Vec<bool>,
    /// The lakes, and the stretches, by the number of their first bend, in every cell that they could change.
    near: BTreeMap<[i32; 3], Vec<u32>>,
}

/// The nearest water of a river, or what several of them make together.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Water {
    /// Metres to the middle of the river, over the ground.
    pub far: f32,
    /// Half of its width there.
    pub half: f32,
    /// The same for a river. The land around a large lake is shaped as around a river of 20 metres.
    pub banks: f32,
    /// Its surface, in metres above the zero level.
    pub level: f32,
    pub deep: f32,
    /// How fast it goes there and which way, in metres a second.
    pub flow: Vec3,
}

fn cell(at: DVec3) -> [i32; 3] {
    at.to_array().map(|part| (part / CELL).floor() as i32)
}

fn reach(bend: &Bend) -> f32 {
    VALLEY + bend.wide * 3.0
}

/// Lakes have uneven shores. This is how much slower the way to the water grows, so that walls stay as steep as they were.
const UNEVEN_SHORE: f32 = 1.3;
/// The numbers of lakes start here, and those of rivers at 0.
const FIRST_LAKE: u32 = 1 << 16;

fn lake_banks(lake: &Bend) -> f32 {
    (lake.wide * 0.5).min(10.0)
}

/// From the middle of a lake to where it changes nothing any more.
fn lake_reach(lake: &Bend) -> f32 {
    lake.wide * 0.55 + (VALLEY + lake_banks(lake) * 4.0) * UNEVEN_SHORE
}

/// What a lake is for a point so far from its middle.
fn lake_at(lake: &Bend, off: Vec3) -> Water {
    let half = lake.wide * 0.5;
    // Three long waves from different sides.
    let wave = |way: Vec3, long: f32, first: f32| {
        sin(off.dot(way) * std::f32::consts::TAU / (half * long) + first + lake.river as f32 * 2.4)
    };
    let waves = wave(Vec3::new(0.8, 0.3, -0.52), 1.9, 0.4)
        + wave(Vec3::new(-0.44, 0.6, -0.67), 1.6, 2.1) * 0.7
        + wave(Vec3::new(0.3, -0.52, -0.8), 1.2, 4.4) * 0.35;
    let far = off.length() + waves * half * 0.035;
    let far = half + (far - half) / UNEVEN_SHORE;
    Water { far, half, banks: lake_banks(lake), level: lake.level, deep: lake.deep, flow: Vec3::ZERO }
}

impl Rivers {
    pub fn new(bends: &[Bend]) -> Self {
        let mut near: BTreeMap<[i32; 3], Vec<u32>> = BTreeMap::new();
        let number = |index: usize| bends.get(index).map(|bend| bend.river);
        let alone = |index: usize| {
            let own = number(index);
            number(index + 1) != own && (index == 0 || number(index - 1) != own)
        };
        let lakes: Vec<bool> = (0..bends.len()).map(alone).collect();
        for index in 0..bends.len() {
            let pair = if lakes[index] {
                [bends[index]; 2]
            } else if number(index + 1) == number(index) {
                [bends[index], bends[index + 1]]
            } else {
                continue;
            };
            let more = if lakes[index] { lake_reach(&pair[0]) } else { reach(&pair[0]).max(reach(&pair[1])) };
            let more = f64::from(more);
            let more = DVec3::new(more, more, more);
            let low = cell(pair[0].at.min(pair[1].at) - more);
            let high = cell(pair[0].at.max(pair[1].at) + more);
            for x in low[0]..=high[0] {
                for y in low[1]..=high[1] {
                    for z in low[2]..=high[2] {
                        near.entry([x, y, z]).or_default().push(index as u32);
                    }
                }
            }
        }
        Self { bends: bends.to_vec(), lakes, near }
    }

    pub fn is_empty(&self) -> bool {
        self.near.is_empty()
    }

    /// The stretches that could change anything within `around` metres of a point at the zero level, in order.
    pub fn around(&self, at: DVec3, around: f32) -> Vec<u32> {
        if self.is_empty() {
            return Vec::new();
        }
        let more = f64::from(around);
        let more = DVec3::new(more, more, more);
        let (low, high) = (cell(at - more), cell(at + more));
        let mut found: Vec<u32> = Vec::new();
        let count = (0..3).map(|axis| (high[axis] - low[axis] + 1) as f64).product::<f64>();
        if count > self.near.len() as f64 {
            found.extend(self.near.values().flatten());
        } else {
            for x in low[0]..=high[0] {
                for y in low[1]..=high[1] {
                    for z in low[2]..=high[2] {
                        found.extend(self.near.get(&[x, y, z]).into_iter().flatten());
                    }
                }
            }
        }
        found.sort_unstable();
        found.dedup();
        // Most of what shares a cell is still too far away.
        found.retain(|index| {
            if self.lakes[*index as usize] {
                let lake = &self.bends[*index as usize];
                return lake.at.distance(at) <= f64::from(around + lake_reach(lake));
            }
            let (a, b) = self.stretch(*index);
            let half = a.at.distance(b.at) * 0.5;
            let far = ((a.at + b.at) * 0.5).distance(at) - half;
            far <= f64::from(around + reach(a).max(reach(b)))
        });
        found
    }

    /// The first bend of the stretch that is nearest to a point at the zero level.
    pub fn nearest(&self, at: DVec3, stretches: &[u32]) -> Option<usize> {
        let far = |index: &u32| {
            let (a, b) = self.stretch(*index);
            let (from, way) = ((at - a.at).narrow(), (b.at - a.at).narrow());
            let part = (from.dot(way) / way.length_squared().max(1e-6)).clamp(0.0, 1.0);
            (from - way * part).length()
        };
        let rivers = stretches.iter().filter(|index| !self.lakes[**index as usize]);
        rivers.min_by(|a, b| far(a).total_cmp(&far(b))).map(|index| *index as usize)
    }

    fn stretch(&self, index: u32) -> (&Bend, &Bend) {
        (&self.bends[index as usize], &self.bends[index as usize + 1])
    }

    /// The lake nearest to a point, as [`Rivers::at`] says for rivers.
    pub fn lake(&self, origin: DVec3, off: Vec3, near: &[u32]) -> Option<Water> {
        let lakes = near.iter().map(|index| *index as usize).filter(|index| self.lakes[*index]);
        let lakes = lakes.map(|index| &self.bends[index]).filter_map(|lake| {
            let off = off - (lake.at - origin).narrow();
            (off.length() < lake_reach(lake)).then(|| lake_at(lake, off))
        });
        lakes.min_by(|a, b| a.side().total_cmp(&b.side()))
    }

    /// The river nearest to a point, which is `off` metres from `origin` at the zero level. `None` outside of all valleys.
    ///
    /// Where two stretches are near, both count, the nearer one far more. So the land has no edge halfway between them.
    pub fn at(&self, origin: DVec3, off: Vec3, stretches: &[u32]) -> Option<Water> {
        let mut sum = 0.0_f32;
        let mut all = Water { far: f32::MAX, half: 0.0, banks: 0.0, level: 0.0, deep: 0.0, flow: Vec3::ZERO };
        for index in stretches.iter().filter(|index| !self.lakes[**index as usize]) {
            let (a, b) = self.stretch(*index);
            let from = off - (a.at - origin).narrow();
            let along = (b.at - a.at).narrow();
            let whole = from.dot(along) / along.length_squared().max(1e-6);
            let part = whole.clamp(0.0, 1.0);
            // Metres before its start or past its end. There the next stretch counts, or a fall would be worn away.
            let past = (whole - part).abs() * along.length();
            let past = if cfg!(fault = "falls_are_worn_away") { 0.0 } else { past };
            let far = (from - along * part).length();
            let blend = |a: f32, b: f32| a + (b - a) * part;
            if far >= blend(reach(a), reach(b)) {
                continue;
            }
            // Water is what matters inside of it, so its edge is where all of them would be equal.
            let near = 1.0 / (far * far + 0.01);
            let next = 1.0 / (1.0 + past * past * 4.0);
            let weight = near * near * next * next;
            sum += weight;
            all.far = all.far.min(far);
            all.half += blend(a.wide, b.wide) * 0.5 * weight;
            all.level += blend(a.level, b.level) * weight;
            all.deep += blend(a.deep, b.deep) * weight;
            let fall = ((a.level - b.level) / along.length().max(0.1)).max(0.0);
            all.flow += along.direction_or(Vec3::ZERO) * (river_speed(fall) * weight);
        }
        (sum > 0.0).then(|| Water {
            far: all.far,
            half: all.half / sum,
            banks: all.half / sum,
            level: all.level / sum,
            deep: all.deep / sum,
            flow: all.flow / sum,
        })
    }
}

/// Metres a second in the middle, for so many metres down in one along.
pub fn river_speed(fall: f32) -> f32 {
    (0.5 + 7.0 * fall.sqrt()).min(4.0)
}

impl Water {
    /// Metres to the water, less than 0 in it.
    pub fn side(&self) -> f32 {
        self.far - self.half
    }

    /// How high the land is once the water has cut through it. `other` is how far other water is, which no bank may
    /// keep out.
    pub fn cut(&self, land: f32, other: f32) -> f32 {
        let side = self.side();
        if side <= 0.0 {
            let across = self.far / self.half.max(0.1);
            return self.level - self.deep * (1.0 - across * across);
        }
        // Up from the water to both sides: first a bank, then walls that get steeper.
        let most = self.level + side * 0.35 + side * side / 24.0;
        // And where the land is lower than the water, a bank keeps it in.
        let bank = 0.6 + self.banks * 0.4;
        let past = (side - bank).max(0.0);
        let least = self.level + side.min(1.0).min(other.max(0.0)) * 0.3 - past * 0.4 - past * past / 24.0;
        let edge = VALLEY + self.banks * 4.0;
        let share = 1.0 - soft(edge * 0.7, edge, side);
        land + (land.clamp(least, most) - land) * share
    }
}

/// The land where a lake and a river may both be near.
pub(crate) fn cut_both(land: f32, river: Option<Water>, lake: Option<Water>) -> f32 {
    let far = |water: &Option<Water>| water.map_or(f32::MAX, |water| water.side());
    let (to_river, to_lake) = (far(&river), far(&lake));
    let bed = |water: &Option<Water>| {
        water.filter(|water| water.side() <= 0.0).map_or(f32::MAX, |water| water.cut(land, f32::MAX))
    };
    if cfg!(fault = "lakes_are_dammed_up") {
        let land = river.map_or(land, |water| water.cut(land, f32::MAX));
        return lake.map_or(land, |water| water.cut(land, f32::MAX));
    }
    if to_river.min(to_lake) <= 0.0 {
        // Where a river runs into a lake the deeper bed counts, and there are no banks between them.
        return bed(&river).min(bed(&lake));
    }
    let land = lake.map_or(land, |water| water.cut(land, to_river));
    river.map_or(land, |water| water.cut(land, to_lake))
}

/// Finds how high each lake can stand before it runs over: a little below the lowest point around it.
fn fill(field: &Field, lakes: &[Spring]) -> Result<Vec<Bend>, String> {
    let mut found: Vec<Bend> = Vec::new();
    for (number, lake) in lakes.iter().enumerate() {
        let fail = |what: &str| Err(format!("lake {}, counted from 1: {what}", number + 1));
        let middle = field.grid.locate(lake.at.wide());
        let (at, up) = field.grid.column(middle.face, middle.x, middle.y);
        let up = up.narrow();
        let along = up.cross(Vec3::X);
        let along = if along.length() > 0.1 { along } else { up.cross(Vec3::Z) }.direction_or(Vec3::X);
        let across = up.cross(along);
        let rim = |i: usize| {
            let angle = i as f32 / 64.0 * std::f32::consts::TAU;
            let half = lake.wide * 0.5;
            let way = along * cos(angle) + across * sin(angle);
            // On a planet the shore is lower than the plane through the middle.
            let there = field.grid.locate(at + (way * (half * 1.12)).wide());
            field.grid.column(there.face, there.x, there.y).0
        };
        let height = |at: DVec3| field.heights(at, &[Vec3::ZERO], field.grid.cell as f32 * 2.0)[0];
        let level = (0..64).map(|i| height(rim(i))).fold(f32::MAX, f32::min) - 0.3;
        if level < field.recipe().land.sea + 0.5 {
            return fail("the land around it is not above the sea. Choose higher land, or make it smaller");
        }
        let apart = |other: &Bend| other.at.distance(at) as f32 > (other.wide + lake.wide) * 0.6;
        if !found.iter().all(apart) {
            return fail("it runs into another lake. Move it away, or make one of them smaller");
        }
        found.push(Bend { at, level, wide: lake.wide, deep: lake.deep, river: FIRST_LAKE + number as u32 });
    }
    Ok(found)
}

/// Fills the lakes, and finds a way to the sea or to a lake for each spring. Says which one has none.
pub(crate) fn trace(field: &Field, springs: &[Spring], lakes: &[Spring]) -> Result<Vec<Bend>, String> {
    let lakes = fill(field, lakes)?;
    let mut bends: Vec<Bend> = Vec::new();
    for (number, spring) in springs.iter().enumerate() {
        let way = course(field, spring, &bends, &lakes)
            .map_err(|problem| format!("river {}, counted from 1: {problem}", number + 1))?;
        bends.extend(shape(field, spring, number as u32, way));
        if bends.len() > MOST_BENDS {
            return Err(format!("the rivers have more than {MOST_BENDS} bends. Use fewer, or wider ones"));
        }
    }
    bends.extend(lakes);
    Ok(bends)
}

/// Where a river ends, and how high the water is there.
struct Course {
    points: Vec<DVec3>,
    end: f32,
    /// The lakes that it comes from and goes to.
    from: Option<Bend>,
    to: Option<Bend>,
}

/// Fills the land from the spring on, always at its lowest edge, as water would. The way back from where that meets the
/// sea or another river goes through the lowest passes there are.
fn course(field: &Field, spring: &Spring, others: &[Bend], lakes: &[Bend]) -> Result<Course, String> {
    type Node = (u8, i32, i32);
    let grid = &field.grid;
    let sea = field.recipe().land.sea;
    let step = (f64::from(spring.wide) * 1.5 / grid.cell).round().max(2.0);
    let wide = (step * grid.cell) as f32;
    let point = |(face, x, y): Node| grid.column(face, f64::from(x) * step, f64::from(y) * step).0;
    let node = |at: DVec3| {
        let found = grid.locate(at);
        (found.face, (found.x / step).round() as i32, (found.y / step).round() as i32)
    };
    let last = (f64::from(grid.cells) / step).floor() as i32;
    let inside = |x: i32, y: i32| (0..=last).contains(&x) && (0..=last).contains(&y);
    let start = node(spring.at.wide());
    if !inside(start.1, start.2) {
        return Err("it starts outside of the land".to_owned());
    }
    let whole = |height: f32| (height * 1000.0) as i64;
    let first = field.heights(point(start), &[Vec3::ZERO], wide)[0];
    if first <= sea {
        return Err("it starts in the sea. Choose a point on higher land".to_owned());
    }
    let in_lake = |at: DVec3| lakes.iter().find(|lake| lake.at.distance(at) < f64::from(lake.wide) * 0.45);
    let from = in_lake(point(start));
    let joins = |at: DVec3| {
        if let Some(lake) = in_lake(at).filter(|lake| from.is_none_or(|from| from.river != lake.river)) {
            return Some((at, lake.level, Some(*lake)));
        }
        let near = others.iter().find(|bend| bend.at.distance(at) < f64::from(wide.max(bend.wide)));
        near.map(|bend| (bend.at, bend.level, None))
    };
    let mut before: BTreeMap<Node, Node> = BTreeMap::from([(start, start)]);
    let mut open = BinaryHeap::from([Reverse((whole(first), 0_u32, start))]);
    let mut count = 0;
    let mut end = None;
    while let Some(Reverse((height, _, here))) = open.pop() {
        let at = point(here);
        if let Some((mouth, level, lake)) = joins(at) {
            end = Some((here, Some(mouth), level, lake));
            break;
        }
        if height <= whole(sea) {
            end = Some((here, None, sea, None));
            break;
        }
        let mut next: Vec<Node> = Vec::with_capacity(8);
        for (dx, dy) in [(1, 0), (0, 1), (-1, 0), (0, -1), (1, 1), (-1, 1), (-1, -1), (1, -1)] {
            let (x, y) = (here.1 + dx, here.2 + dy);
            let there = if inside(x, y) {
                (here.0, x, y)
            } else if grid.radius > 0.0 {
                // Around the corner the next face counts its points another way.
                node(grid.column(here.0, f64::from(x) * step, f64::from(y) * step).0)
            } else {
                continue;
            };
            if inside(there.1, there.2) && !before.contains_key(&there) && !next.contains(&there) {
                next.push(there);
            }
        }
        let offs: Vec<Vec3> = next.iter().map(|there| (point(*there) - at).narrow()).collect();
        for (there, height) in next.iter().zip(field.heights(at, &offs, wide)) {
            count += 1;
            before.insert(*there, here);
            open.push(Reverse((whole(height), count, *there)));
        }
        if before.len() > MOST_STEPS {
            break;
        }
    }
    let Some((mut here, mouth, level, to)) = end else {
        return Err(
            "it finds no way to the sea. Give the land a sea, or start the river closer to it".to_owned()
        );
    };
    let mut points = Vec::from_iter(mouth);
    points.push(point(here));
    while before[&here] != here {
        here = before[&here];
        points.push(point(here));
    }
    points.reverse();
    let mut points = shortened(points, f64::from(wide) * 1.6);
    if let Some(lake) = from {
        // It begins at the shore.
        let last = points.iter().rposition(|at| lake.at.distance(*at) < f64::from(lake.wide) * 0.45);
        points.drain(..last.unwrap_or(0));
    }
    Ok(Course { points, end: level, from: from.copied(), to })
}

/// A flood wanders about on level ground. Whenever the way comes back to where it was, the loop is left out.
fn shortened(points: Vec<DVec3>, near: f64) -> Vec<DVec3> {
    let mut out = Vec::with_capacity(points.len());
    let mut at = 0;
    while at < points.len() {
        out.push(points[at]);
        let ahead =
            (at + 2..points.len().min(at + 40)).rev().find(|i| points[*i].distance(points[at]) < near);
        at = ahead.unwrap_or(at + 1);
    }
    out
}

/// Rounds the corners, and lets the water fall from the spring to the end and never rise.
fn shape(field: &Field, spring: &Spring, river: u32, course: Course) -> Vec<Bend> {
    let Course { mut points, end, from, to } = course;
    let zero = |at: DVec3| {
        let found = field.grid.locate(at);
        field.grid.column(found.face, found.x, found.y).0
    };
    let count = points.len();
    if count < 2 {
        return Vec::new();
    }
    for _ in 0..4 {
        let old = points.clone();
        for i in 1..count - 1 {
            points[i] = zero(old[i - 1] * 0.25 + old[i] * 0.5 + old[i + 1] * 0.25);
        }
    }
    let part = |i: usize| (i as f32 / (count - 1) as f32).sqrt();
    let deep = |i: usize| spring.deep * (0.4 + 0.6 * part(i));
    let mut levels = Vec::with_capacity(count);
    let mut lowest = from.map_or(f32::MAX, |lake| lake.level);
    for (i, at) in points.iter().enumerate() {
        let land = field.heights(*at, &[Vec3::ZERO], field.grid.cell as f32 * 2.0)[0];
        lowest = lowest.min(land - deep(i) * 0.3);
        levels.push(lowest.max(end));
    }
    // Rapids instead of steps. The average of what only falls only falls as well.
    for _ in 0..6 {
        let old = levels.clone();
        for i in 1..count - 1 {
            levels[i] = (old[i - 1] + old[i] * 2.0 + old[i + 1]) * 0.25;
        }
    }
    // It is a part of the lake until it is well past the shore.
    let near = |lake: &Option<Bend>, at: DVec3| {
        lake.is_some_and(|lake| lake.at.distance(at) < f64::from(lake.wide * 0.58 + spring.wide))
    };
    let leaves = points.iter().take_while(|at| near(&from, **at)).count().max(usize::from(from.is_some()));
    let arrives = points.iter().rev().take_while(|at| near(&to, **at)).count();
    levels[..leaves].fill(from.map_or(0.0, |lake| lake.level));
    levels[count - arrives.min(count - leaves)..].fill(end);
    // No river has the same width everywhere.
    let dice = |i: usize| dice([i as i64, i64::from(river), 0], field.recipe().land.seed)[0];
    let uneven: Vec<f32> = (0..count).map(|i| 0.8 + 0.25 * (dice(i / 2) + dice(i.div_ceil(2)))).collect();
    let bend = |i: usize| Bend {
        at: points[i],
        level: levels[i],
        wide: spring.wide * (0.4 + 0.6 * part(i)) * uneven[i],
        deep: deep(i),
        river,
    };
    let bends: Vec<Bend> = (0..count).map(bend).collect();
    if spring.falls > 0.0 { with_falls(bends, spring.falls) } else { bends }
}

/// Metres down for one along, where water falls.
const STEEP: f32 = 4.0;

/// Seen from the end, the water stays nearly level until the land has risen by a whole fall. So a river has eaten its way
/// back into the land, and drops into its own gorge.
fn with_falls(mut bends: Vec<Bend>, falls: f32) -> Vec<Bend> {
    let mut low = bends.last().map_or(0.0, |bend| bend.level);
    let mut jumps = vec![false; bends.len()];
    let count = bends.len();
    // What is as high as the start stays so, because that may be a lake.
    let first = bends[0].level;
    let level_start = bends.iter().take_while(|bend| bend.level > first - 1e-3).count();
    for i in (0..count).rev() {
        let level = bends[i].level;
        if level - low >= falls && i + 1 < count {
            low = level;
            jumps[i] = true;
        }
        bends[i].level = if i < level_start { level } else { low + (level - low) * 0.12 };
    }
    // Where the start is higher than what follows, that is a fall too.
    let edge = level_start - 1;
    jumps[edge] |= level_start < count && bends[edge].level - bends[level_start].level > 1.5;
    let mut out = Vec::with_capacity(count + 8);
    for i in 0..count {
        out.push(bends[i]);
        if !jumps[i] || i + 1 == count {
            continue;
        }
        let (a, b) = (bends[i], bends[i + 1]);
        let far = a.at.distance(b.at) as f32;
        let part = ((a.level - b.level) / STEEP / far.max(0.1)).min(0.8) * 0.5;
        let between = |part: f32| Bend {
            at: a.at + (b.at - a.at) * f64::from(part),
            wide: a.wide + (b.wide - a.wide) * part,
            ..a
        };
        out.push(between(0.5 - part));
        // What falls digs a pool.
        out.push(Bend { level: b.level, deep: b.deep * 1.5, ..between(0.5 + part) });
    }
    out
}

/// The widest lake, in metres.
pub(crate) const MOST_WIDE: f32 = 1000.0;

/// A place where a river falls.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fall {
    /// The middle of its foot, on the water.
    pub at: DVec3,
    pub up: Vec3,
    /// The way that the river goes, along the ground.
    pub along: Vec3,
    /// In metres.
    pub tall: f32,
    pub wide: f32,
}

/// Every place where water drops by more than 1.5 metres, and steeply.
pub(crate) fn falls(grid: &crate::Grid, bends: &[Bend]) -> Vec<Fall> {
    let pairs = bends.windows(2).filter(|pair| pair[0].river == pair[1].river);
    let fall = |pair: &[Bend]| {
        let (a, b) = (pair[0], pair[1]);
        let tall = a.level - b.level;
        let up = grid.up(b.at);
        let steep = tall > 1.5 && tall > a.at.distance(b.at) as f32 * 2.0;
        steep.then(|| Fall {
            at: b.at + up.wide() * f64::from(b.level),
            up,
            along: (b.at - a.at).narrow().direction_or(Vec3::X),
            tall,
            wide: b.wide,
        })
    };
    pairs.filter_map(fall).collect()
}

/// What a world must not have, whoever sent it.
pub(crate) fn check(bends: &[Bend]) -> Result<(), String> {
    if bends.len() > MOST_BENDS {
        return Err(format!("there can be up to {MOST_BENDS} bends of rivers"));
    }
    let fine = |bend: &Bend| {
        bend.at.is_finite()
            && bend.at.length() < 1e8
            && bend.level.is_finite()
            && (0.1..=MOST_WIDE).contains(&bend.wide)
            && (0.0..=50.0).contains(&bend.deep)
    };
    if !bends.iter().all(fine) {
        return Err("a bend of a river has numbers that make no sense".to_owned());
    }
    let long = bends
        .windows(2)
        .any(|pair| pair[0].river == pair[1].river && pair[0].at.distance(pair[1].at) > 2000.0);
    if long { Err("two bends of a river are more than 2 km apart".to_owned()) } else { Ok(()) }
}
