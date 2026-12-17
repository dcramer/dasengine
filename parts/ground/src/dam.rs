//! What a river does when somebody fills its bed from side to side. Its water rises behind the dam and the bed below runs
//! dry, until it stands as high as the lowest point where it can get over or around. Then the river goes on as before.

use crate::{
    Bend, Shell,
    flood::open_ground,
    river::{Water, river_speed},
};
use das_entity::{Entity, World};
use das_math::{DVec3, Vec3};
use das_physics::Ground;

das_entity::component! {
    /// A place where the bed of a river was filled from side to side. A land has a list of them.
    pub struct Dam: nearby {
        /// The bend before it, in the list of the recipe.
        bend: u32 = 0,
        /// How far it is from there to the next bend, from 0 to 1.
        part: f32 = 0.0,
        /// How high the water behind it stands, and how high it can get before it runs over. Metres above the zero level.
        level: f32 = 0.0,
        crest: f32 = 0.0,
        /// How much of the water below it is gone, from 0 to 1.
        dry: f32 = 0.0,
    }
}

/// Metres to the side of a river, for each metre that it rose, where its water can be.
const WIDENS: f32 = 3.0;
/// Two dams that are nearer to each other are one. Metres.
const TOGETHER: f32 = 12.0;
/// How far beyond the banks a way around is looked for, and how far up the river. Metres.
const AROUND: f32 = 14.0;
const UP: f32 = 80.0;
/// Seconds in which the bed below a dam runs dry, and in which it fills again.
const DRIES: f32 = 15.0;
/// Metres a second. However small the room behind a dam is, nobody is surprised by the water.
const RISES: f32 = 0.06;
/// Metres a second at which the water goes when a dam is broken.
const BREAKS: f32 = 0.4;

/// A point on a river: metres from its first bend, and what it is like there without any dam.
#[derive(Clone, Copy, Debug)]
struct Point {
    along: f32,
    at: DVec3,
    way: Vec3,
    level: f32,
    wide: f32,
    deep: f32,
    fall: f32,
}

/// One river with the number of its first bend.
#[derive(Clone, Copy)]
struct River<'a> {
    bends: &'a [Bend],
    first: usize,
}

impl<'a> River<'a> {
    /// The one that a bend belongs to. Nothing for lakes.
    fn of(all: &'a [Bend], bend: usize) -> Option<Self> {
        let number = all.get(bend)?.river;
        let first = all[..bend].iter().rposition(|other| other.river != number).map_or(0, |last| last + 1);
        let end = all[bend..]
            .iter()
            .position(|other| other.river != number)
            .map_or(all.len(), |count| bend + count);
        (end > first + 1).then(|| Self { bends: &all[first..end], first })
    }

    fn long(&self) -> f32 {
        self.bends.windows(2).map(|pair| pair[0].at.distance(pair[1].at) as f32).sum()
    }

    fn along(&self, bend: usize, part: f32) -> f32 {
        let bend = bend.saturating_sub(self.first).min(self.bends.len() - 2);
        let before: f32 =
            self.bends[..=bend].windows(2).map(|pair| pair[0].at.distance(pair[1].at) as f32).sum();
        before + self.bends[bend].at.distance(self.bends[bend + 1].at) as f32 * part.clamp(0.0, 1.0)
    }

    /// Which stretch it is, by its first bend, and the part of that.
    fn stretch(&self, along: f32) -> (usize, f32) {
        let mut left = along.max(0.0);
        for (index, pair) in self.bends.windows(2).enumerate() {
            let long = pair[0].at.distance(pair[1].at) as f32;
            if left <= long || index + 2 == self.bends.len() {
                return (index, (left / long.max(0.01)).min(1.0));
            }
            left -= long;
        }
        (0, 0.0)
    }

    fn point(&self, along: f32) -> Point {
        let (index, part) = self.stretch(along);
        let (a, b) = (&self.bends[index], &self.bends[index + 1]);
        let blend = |a: f32, b: f32| a + (b - a) * part;
        let way = (b.at - a.at).narrow();
        Point {
            along,
            at: a.at.blend(b.at, f64::from(part)),
            way: way.direction_or(Vec3::X),
            level: blend(a.level, b.level),
            wide: blend(a.wide, b.wide),
            deep: blend(a.deep, b.deep),
            fall: ((a.level - b.level) / way.length().max(0.1)).max(0.0),
        }
    }

    /// The nearest point to one at the zero level, and how far it is.
    fn nearest(&self, at: DVec3) -> (f32, f32) {
        let mut found = (0.0, f32::MAX);
        let mut before = 0.0;
        for pair in self.bends.windows(2) {
            let (from, way) = ((at - pair[0].at).narrow(), (pair[1].at - pair[0].at).narrow());
            let part = (from.dot(way) / way.length_squared().max(1e-6)).clamp(0.0, 1.0);
            let far = (from - way * part).length();
            if far < found.1 {
                found = (before + way.length() * part, far);
            }
            before += way.length();
        }
        found
    }
}

/// The dams of one river, with where they are along it.
fn on<'a>(river: &'a River<'a>, dams: &'a [Dam]) -> impl Iterator<Item = (f32, &'a Dam)> {
    let own = river.first..river.first + river.bends.len() - 1;
    let own = dams.iter().filter(move |dam| own.contains(&(dam.bend as usize)));
    own.map(|dam| (river.along(dam.bend as usize, dam.part), dam))
}

/// How many metres higher the water stands at a point of a river than it would without dams. `None` where it is dry.
fn change<'a>(dams: impl Iterator<Item = (f32, &'a Dam)>, along: f32, level: f32, deep: f32) -> Option<f32> {
    let (mut dry, mut high) = (0.0_f32, f32::MIN);
    for (at, dam) in dams {
        if along <= at {
            high = high.max(dam.level);
        } else {
            dry = dry.max(dam.dry);
        }
    }
    #[cfg(fault = "rivers_run_on_below_a_dam")]
    let dry = dry * 0.0;
    let sinks = -(deep + 0.1) * dry;
    let change = (high - level).max(sinks);
    (dry < 1.0 || change > sinks).then_some(change)
}

/// A river as it is behind and below dams. `zero` is right above or below the point in question.
pub(crate) fn changed(all: &[Bend], dams: &[Dam], bend: usize, zero: DVec3, water: Water) -> Option<Water> {
    let Some(river) = River::of(all, bend) else { return Some(water) };
    let mut own = on(&river, dams).peekable();
    if own.peek().is_none() {
        return Some(water);
    }
    let (along, _) = river.nearest(zero);
    let change = change(own, along, water.level, water.deep)?;
    let rise = change.max(0.0);
    let half = water.half + rise * WIDENS;
    // The same water goes through a wider and deeper bed.
    let slower = water.half * water.deep / (half * (water.deep + rise)).max(0.01);
    let deep = (water.deep + change).max(0.0);
    Some(Water { half, level: water.level + change, deep, flow: water.flow * slower, ..water })
}

/// The surface of a river for drawing it, bend by bend. `true` where it starts, at its spring or below a dam.
pub(crate) fn surface(all: &[Bend], dams: &[Dam], first: usize) -> Vec<(Bend, bool)> {
    let Some(river) = River::of(all, first) else { return Vec::new() };
    let own: Vec<(f32, &Dam)> = on(&river, dams).collect();
    if own.is_empty() {
        return river.bends.iter().enumerate().map(|(i, bend)| (*bend, i == 0)).collect();
    }
    // Where it is, and whether it is the end of what is behind a dam.
    let mut points: Vec<(f32, Bend)> = Vec::new();
    let mut along = 0.0;
    for (index, bend) in river.bends.iter().enumerate() {
        if index > 0 {
            along += river.bends[index - 1].at.distance(bend.at) as f32;
        }
        points.push((along, *bend));
    }
    for (at, _) in &own {
        // Right behind it and right below it.
        for at in [*at, *at + 0.05] {
            let point = river.point(at);
            let bend = Bend {
                at: point.at,
                level: point.level,
                wide: point.wide,
                deep: point.deep,
                river: river.bends[0].river,
            };
            points.push((at, bend));
        }
    }
    points.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut out: Vec<(Bend, bool)> = Vec::new();
    let mut starts = true;
    for (along, bend) in points {
        let Some(change) = change(own.iter().copied(), along, bend.level, bend.deep) else {
            starts = true;
            continue;
        };
        starts |= own.iter().any(|(at, _)| along > *at && along <= *at + 0.06);
        let wide = bend.wide + change.max(0.0) * WIDENS * 2.0;
        out.push((Bend { level: bend.level + change, wide, ..bend }, starts));
        starts = false;
    }
    out
}

/// How high water has to stand to get past a line across the river: over what was filled up, or around it.
fn section(shell: &Shell, point: &Point) -> f32 {
    let up = shell.field().grid.up(point.at);
    let across = point.way.cross(up).direction_or(Vec3::X);
    let natural =
        |zero: DVec3| shell.field().heights(zero, &[Vec3::ZERO], shell.field().grid.cell as f32 * 2.0)[0];
    let mut lowest = f32::MAX;
    for side in [-1.0, 1.0] {
        // What the water has to rise over behind the dam to get so far to the side.
        let mut bank = f32::MIN;
        let mut x = 0.0;
        while x < point.wide * 0.5 + AROUND && bank < lowest {
            let there = shell.field().grid.locate(point.at + (across * (x * side)).wide());
            let (zero, up) = shell.field().grid.column(there.face, there.x, there.y);
            bank = bank.max(natural(zero));
            lowest = lowest.min(bank.max(open_ground(shell, zero, up.narrow())));
            x += 0.7;
        }
    }
    lowest
}

/// How high the lower of the two banks is.
fn banks(shell: &Shell, point: &Point) -> f32 {
    let up = shell.field().grid.up(point.at);
    let across = point.way.cross(up).direction_or(Vec3::X);
    let high = |side: f32| {
        let steps = (0..=(AROUND / 1.4) as u32).map(|step| point.wide * 0.5 + step as f32 * 1.4);
        let heights = steps.map(|x| {
            let there = shell.field().grid.locate(point.at + (across * (x * side)).wide());
            let (zero, up) = shell.field().grid.column(there.face, there.x, there.y);
            open_ground(shell, zero, up.narrow())
        });
        heights.fold(f32::MIN, f32::max)
    };
    high(-1.0).min(high(1.0))
}

/// Looks for the line that holds the most water near a point of a river.
fn best(shell: &Shell, river: &River, around: f32, reach: f32) -> Option<(f32, f32)> {
    let steps = (reach / 0.7).ceil() as i32;
    let lines = (-steps..=steps)
        .map(|step| around + step as f32 * 0.7)
        .filter(|along| (0.0..=river.long()).contains(along));
    let lines = lines.map(|along| (along, river.point(along)));
    let lines = lines.map(|(along, point)| (along, section(shell, &point), point.level));
    let (along, crest, level) = lines.max_by(|a, b| (a.1 - a.2).total_cmp(&(b.1 - b.2)))?;
    if crest < level + 0.08 {
        return None;
    }
    // Further up the river the banks may be lower than the dam.
    let mut crest = crest;
    let mut back = 6.0;
    while back < UP && back < along {
        let point = river.point(along - back);
        if point.level > crest {
            break;
        }
        crest = crest.min(banks(shell, &point).max(level));
        back += 6.0;
    }
    Some((along, crest))
}

/// Looks at what was dug and filled since the last time, and says whether a dam came, went or changed.
pub(crate) fn look(shell: &Shell, dams: &mut Vec<Dam>, strokes: &[(DVec3, f32, bool)]) -> bool {
    let all = &shell.field().recipe().bends;
    let mut changed = false;
    for (at, radius, filled) in strokes {
        let Some((bend, zero)) = shell.field().nearest_bend(*at) else { continue };
        let Some(river) = River::of(all, bend) else { continue };
        let (along, far) = river.nearest(zero);
        let own = |dam: &Dam| {
            let near = on(&river, std::slice::from_ref(dam)).next();
            near.is_some_and(|(at, _)| (at - along).abs() < TOGETHER + radius)
        };
        let known = dams.iter().position(own);
        if far > river.point(along).wide * 0.5 + radius + AROUND || (known.is_none() && !filled) {
            continue;
        }
        let around = known.map_or(along, |index| river.along(dams[index].bend as usize, dams[index].part));
        let found = best(shell, &river, around, if known.is_some() { TOGETHER * 0.5 } else { *radius });
        match (known, found) {
            (Some(index), Some((_, crest))) => {
                dams[index].crest = crest;
                changed = true;
            }
            (Some(index), None) => {
                // Broken. It is forgotten once its water is gone.
                dams[index].crest = f32::MIN;
                changed = true;
            }
            (None, Some(_)) if cfg!(fault = "nobody_notices_a_dam") => {}
            (None, Some((along, crest))) => {
                let (bend, part) = river.stretch(along);
                let level = river.point(along).level;
                dams.push(Dam { bend: (river.first + bend) as u32, part, level, crest, dry: 0.0 });
                changed = true;
            }
            (None, None) => {}
        }
    }
    changed
}

/// Lets the water behind dams rise and what is below them run away.
pub(crate) fn pass(shell: &Shell, dams: &mut Vec<Dam>, seconds: f32) {
    let all = &shell.field().recipe().bends;
    dams.retain_mut(|dam| {
        let Some(river) = River::of(all, dam.bend as usize) else { return false };
        let along = river.along(dam.bend as usize, dam.part);
        let point = river.point(along);
        let holds = dam.crest > point.level;
        if !holds || dam.level > dam.crest {
            dam.level = (dam.level - BREAKS * seconds).max(dam.crest.max(point.level));
        }
        if holds && dam.level < dam.crest {
            // What comes down the river, over all that it has to cover.
            let comes = point.wide * point.deep * 0.6 * river_speed(point.fall);
            let mut covers = point.wide * 6.0;
            let mut back = 5.0;
            while back < point.along {
                let there = river.point(point.along - back);
                if there.level > dam.level + 0.05 {
                    break;
                }
                covers += (there.wide + (dam.level - there.level) * WIDENS * 2.0) * 5.0;
                back += 5.0;
            }
            dam.level = (dam.level + (comes / covers).min(RISES) * seconds).min(dam.crest);
        }
        let runs_over = !holds || dam.level >= dam.crest - 0.01;
        dam.dry = (dam.dry + if runs_over { -seconds / DRIES } else { seconds / DRIES }).clamp(0.0, 1.0);
        holds || dam.dry > 0.0 || dam.level > point.level + 0.01
    });
}

impl Shell {
    /// The dams across its rivers.
    pub fn dams(&self) -> &[Dam] {
        &self.dams
    }

    /// The surfaces of all rivers, for drawing them: their bends as high and as wide as the water is just now, with `true`
    /// where a new piece starts. A lake is one bend alone.
    pub fn surfaces(&self) -> Vec<(Bend, bool)> {
        let all = &self.field().recipe().bends;
        let mut out = Vec::new();
        let mut first = 0;
        for river in all.chunk_by(|a, b| a.river == b.river) {
            if river.len() > 1 {
                out.extend(surface(all, &self.dams, first));
            }
            first += river.len();
        }
        out
    }

    /// Whether the river here has run dry below a dam.
    pub fn is_dry(&self, at: DVec3) -> bool {
        !self.dams.is_empty()
            && self.water_over(at - self.field().grid.up(at).wide() * 0.2).is_none_or(|over| over < 0.0)
    }
}

pub(crate) fn of(world: &World, place: Entity) -> Vec<Dam> {
    let mut dams = world.list::<Dam>(place).to_vec();
    dams.retain(|dam| dam.level.is_finite() && dam.part.is_finite() && dam.dry.is_finite());
    dams
}
