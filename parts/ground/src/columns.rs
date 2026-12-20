//! The shape of the land: how high it is, where caves run through it, what was dug, and what it is made of.
//!
//! Everything here is a pure answer to "what is at this point?", so it does not matter who asks, when, or in which
//! order.

use crate::{
    Grid, Layer, Matter, Recipe, layer,
    noise::{LANES, Points, dice, noise},
    recipe::MOST_MATTERS,
    river::{Fall, Rivers, Water, cut_both, falls},
    scans::{FORMS, Scan, Scans},
};
use das_math::{DVec3, Vec3, acos, ln};
use std::sync::Arc;

/// A stroke, with its middle in the place of the land.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stroke3 {
    pub at: DVec3,
    pub radius: f32,
    pub order: u32,
    /// 0 for a hole.
    pub matter: u16,
}

/// Metres from its edge up to which a stroke counts. Further away it says nothing about how far the ground is.
pub(crate) const COUNTS: f32 = 2.0;

/// Metres. Only hills larger than this make a hillside that crags stand on.
const SIDES: f32 = 20.0;

/// Adds how steep one more hill is.
fn follow(lean: &mut [[f32; LANES]; 3], rise: &[[f32; LANES]; 3], by: f32, share: &[f32; LANES]) {
    for (lean, rise) in lean.iter_mut().zip(rise) {
        for lane in 0..LANES {
            lean[lane] += rise[lane] * by * share[lane];
        }
    }
}

/// How uneven the walls of a hole are, in metres.
pub(crate) const UNEVEN: f32 = 0.12;

/// A recipe that is ready to be asked.
#[derive(Clone, Debug)]
pub struct Field {
    recipe: Recipe,
    /// For each growth and each of its looks, if it has a shape of its own.
    scans: Vec<Option<Arc<Scan>>>,
    /// Nothing that grows is taller than this. 0 if nothing solid grows here.
    pub tallest: f32,
    /// Nor thicker than this, from its middle.
    pub(crate) widest: f32,
    pub grid: Grid,
    /// No ground is higher or lower than this, in metres above the zero level.
    pub high: f32,
    pub low: f32,
    /// How deep caves go below the surface. 0 if there are none.
    pub caves: f32,
    /// Where noise must be higher, so that the wanted part of the land is.
    limits: Vec<f32>,
    matter_limits: Vec<f32>,
    /// For a point so many metres above the ground, 0.25 doubled again and again: the part of that which is certainly
    /// free around it.
    clear: Vec<f32>,
    pub(crate) rivers: Rivers,
    falls: Vec<Fall>,
    pub(crate) blocks: crate::growth::Blocks,
}

/// A rectangle of columns. The outermost ones only help the others: their `tilt` and `normal` are rough.
#[derive(Clone, Debug, Default)]
pub struct Columns {
    pub wide: usize,
    pub deep: usize,
    /// What the other points are measured from, in the place of the land.
    pub origin: DVec3,
    /// The height of `origin`, in metres above the zero level.
    pub base: f64,
    /// Where each column is at the height `base`, and which way it goes.
    pub foot: Vec<Vec3>,
    pub up: Vec<Vec3>,
    /// Metres from `base` to the ground.
    pub rise: Vec<f32>,
    /// How much a metre of height counts: 1 where it is flat, less on a slope.
    pub tilt: Vec<f32>,
    pub normal: Vec<Vec3>,
}

/// A point that can be seen, to ask what it is made of.
#[derive(Clone, Copy, Debug, Default)]
pub struct Exposed {
    pub at: DVec3,
    /// How level the surface is: 1 for a floor, 0 for a wall.
    pub level: f32,
    /// Metres above the zero level.
    pub height: f32,
    /// Metres below the first surface.
    pub depth: f32,
}

/// From 0 to 1 between two edges, softly.
pub(crate) fn soft(low: f32, high: f32, x: f32) -> f32 {
    let t = ((x - low) / (high - low)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Noise is above this on so large a part of the land.
pub(crate) fn limit_for(share: f32) -> f32 {
    if share >= 1.0 {
        -9.0
    } else if share <= 0.0 {
        9.0
    } else {
        0.154 * ln((1.0 - share) / share)
    }
}

/// How much of a slope counts at most: noise is hardly ever steeper than this.
const STEEP: f32 = 2.6;

struct Crater {
    at: DVec3,
    radius: f32,
    depth: f32,
}

impl Field {
    /// The recipe must have passed [`Recipe::check`].
    pub fn new(recipe: Recipe) -> Self {
        Self::with(recipe, None)
    }

    /// The same, where what grows has the shapes of imported models.
    pub fn with(recipe: Recipe, scans: Option<&Scans>) -> Self {
        let land = &recipe.land;
        let grid = Grid::new(f64::from(land.radius), f64::from(land.wide), f64::from(land.cell));
        let limits = recipe.layers.iter().map(|step| limit_for(step.share)).collect();
        let matter_limits = recipe.matters.iter().map(|matter| limit_for(matter.share)).collect();
        // What each step adds: half of its height, and how steep that is.
        let mut steps: Vec<(f32, f32)> = Vec::new();
        let (mut high, mut low, mut caves, mut bent) = (0.0_f32, 0.0_f32, 0.0_f32, 1.0_f32);
        for step in &recipe.layers {
            let height = step.height.abs();
            let masked = if step.share < 1.0 { STEEP * 4.0 / step.parts } else { 0.0 }
                + if step.reach > 0.0 { 5.0 / step.reach } else { 0.0 };
            match step.kind {
                layer::HILLS | layer::MOUNTAINS => {
                    let ridged = step.kind == layer::MOUNTAINS;
                    let (mut part, mut scale) = (height * 0.7, step.scale);
                    let all = part / (1.0 - step.rough);
                    (high, low) = (high + all, low - all);
                    while scale > land.cell * 2.0 {
                        let steep = STEEP * if ridged { 1.5 } else { 1.0 } * part / scale;
                        steps.push((part, (steep + part * masked) * bent));
                        (part, scale) = (part * step.rough, scale * 0.5);
                    }
                }
                layer::CRATERS => {
                    (high, low) = (high + height * 0.3, low - height);
                    steps.push((height, height * 10.0 / step.scale * bent));
                }
                layer::TERRACES => {
                    let all: f32 = steps.iter().map(|(_, steep)| steep).sum();
                    steps.push((height * 0.5, all * 4.0));
                }
                layer::FLAT => {
                    let far = (high - step.height).abs().max((low - step.height).abs());
                    (high, low) = (high.max(step.height), low.min(step.height));
                    steps.push((far * 0.5, far * 4.0 / step.reach));
                }
                layer::CRAGS => {
                    (high, low) = (high + height * 1.5, low - height * 1.5);
                    // The front of a ledge is 3.4 times as steep as the hill, and it winds from side to side as well.
                    let winds = STEEP * 20.0 * height / step.scale * bent;
                    for size in [1.0, 0.31] {
                        let all: f32 = steps.iter().map(|(_, steep)| steep).sum();
                        steps.push((height * size, all * 3.4 + winds));
                    }
                }
                layer::BEND => bent *= 1.0 + STEEP * 1.5 * height / step.scale,
                _ => caves = caves.max(step.depth + step.height),
            }
        }
        // How much higher the ground can be so many metres to the side?
        let climb = |side: f32| steps.iter().map(|(part, steep)| (side * steep).min(part * 2.0)).sum::<f32>();
        let clear = (0..18).map(|i| {
            let above = 0.25 * (1_u32 << i) as f32;
            let free = (0..=64).map(|i| {
                let side = above * i as f32 / 64.0;
                let left = (above - climb(side)).max(0.0);
                (side * side + left * left).sqrt()
            });
            free.fold(above, f32::min) / above
        });
        let clear = clear.collect();
        let solid = recipe.growths.iter().filter(|growth| growth.is_solid());
        let kind = recipe.land.kind;
        let of = |growth: &crate::Growth| scans.map(|scans| scans.of(kind, growth)).unwrap_or_default();
        let shapes: Vec<_> = recipe.growths.iter().flat_map(of).collect();
        // The largest of them, in all their looks.
        let most = |part: fn(&Scan) -> f32| {
            let each = shapes.iter().enumerate().filter_map(|(i, scan)| {
                Some(part(scan.as_ref()?) * recipe.growths[i / FORMS as usize].largest)
            });
            each.fold(0.0, f32::max)
        };
        let tallest =
            solid.clone().map(|growth| growth.tall * growth.largest).fold(most(|scan| scan.tall), f32::max);
        let widest = solid.map(crate::Growth::wide).fold(most(|scan| scan.wide), f32::max);
        Self {
            tallest,
            widest,
            grid,
            high: high + 1.0,
            low: low - 1.0,
            caves,
            limits,
            matter_limits,
            clear,
            rivers: Rivers::new(&recipe.bends),
            falls: falls(&grid, &recipe.bends),
            scans: shapes,
            blocks: crate::growth::Blocks::default(),
            recipe,
        }
    }

    /// The shape of something that grows, if it is an imported model.
    pub(crate) fn scan(&self, grown: &crate::Grown) -> Option<&Arc<Scan>> {
        if cfg!(fault = "stones_are_posts") {
            return None;
        }
        let look = usize::from(grown.which) * FORMS as usize + (grown.form % FORMS) as usize;
        self.scans.get(look)?.as_ref()
    }

    /// Where its rivers fall.
    pub fn falls(&self) -> &[Fall] {
        &self.falls
    }

    pub fn recipe(&self) -> &Recipe {
        &self.recipe
    }

    /// A distance that is certainly free around a point so many metres straight above the ground.
    pub(crate) fn clear(&self, above: f32) -> f32 {
        let mut step = 0;
        while step + 2 < self.clear.len() && 0.25 * (2_u32 << step) as f32 <= above {
            step += 1;
        }
        above * self.clear[step].min(self.clear[step + 1])
    }

    /// Columns with `step` cells between them, `wide` by `deep`, from the lowest `x` and `y` on. Hills that are too
    /// small to show at that distance are left out.
    pub fn columns(&self, face: u8, at: [i32; 2], step: i32, wide: usize, deep: usize) -> Columns {
        let place = |x: usize, y: usize| {
            let along = |first: i32, i: usize| f64::from(first) + i as f64 * f64::from(step);
            self.grid.column(face, along(at[0], x), along(at[1], y))
        };
        let (middle, middle_up) = place(wide / 2, deep / 2);
        let count = wide * deep;
        let mut found = Columns { wide, deep, ..Columns::default() };
        found.foot.reserve(count);
        found.up.reserve(count);
        for y in 0..deep {
            for x in 0..wide {
                let (foot, up) = place(x, y);
                found.foot.push((foot - middle).narrow());
                found.up.push(up.narrow());
            }
        }
        let finest = self.grid.cell as f32 * step as f32 * 2.0;
        found.rise = self.heights(middle, &found.foot, finest);
        // From here on everything is measured from the ground in the middle.
        found.base = f64::from(found.rise[count / 2].floor());
        found.origin = middle + middle_up * found.base;
        let lift = (middle_up * found.base).narrow();
        for i in 0..count {
            found.foot[i] = found.foot[i] - lift + (found.up[i].wide() * found.base).narrow();
            found.rise[i] -= found.base as f32;
        }
        found.normal = vec![Vec3::Y; count];
        found.tilt = vec![1.0; count];
        let on =
            |x: usize, y: usize| found.foot[y * wide + x] + found.up[y * wide + x] * found.rise[y * wide + x];
        for y in 0..deep {
            for x in 0..wide {
                let along = on((x + 1).min(wide - 1), y) - on(x.saturating_sub(1), y);
                let across = on(x, (y + 1).min(deep - 1)) - on(x, y.saturating_sub(1));
                let i = y * wide + x;
                found.normal[i] = across.cross(along).direction_or(found.up[i]);
                found.tilt[i] = found.normal[i].dot(found.up[i]).max(0.05);
            }
        }
        #[cfg(not(fault = "a_ledge_is_further_than_it_looks"))]
        if self.recipe.layers.iter().any(|step| step.kind == layer::CRAGS) {
            // The front of a ledge is closer to somebody at its foot than the level ground they stand on says.
            let own = found.tilt.clone();
            for y in 0..deep {
                for x in 0..wide {
                    let rows = y.saturating_sub(1)..(y + 2).min(deep);
                    let near = rows
                        .flat_map(|y| (x.saturating_sub(1)..(x + 2).min(wide)).map(move |x| y * wide + x));
                    let least = near.map(|i| own[i]).fold(1.0, f32::min);
                    found.tilt[y * wide + x] = least;
                }
            }
        }
        found
    }

    /// Noise with patches so many metres apart.
    pub(crate) fn patches(&self, origin: DVec3, points: &[Vec3], parts: f32, seed: u32) -> Vec<f32> {
        let groups = points.chunks(LANES).map(|group| {
            let values = noise::<false>(&Points::new(origin, group), 1.0 / f64::from(parts), seed).value;
            values.into_iter().take(group.len()).collect::<Vec<_>>()
        });
        groups.flatten().collect()
    }

    /// Whether there is a cave right below the surface.
    pub fn hollow_below(&self, spots: &[Exposed]) -> Vec<bool> {
        let mut out = vec![false; spots.len()];
        let Some(first) = spots.first().filter(|_| self.caves > 0.0) else { return out };
        for depth in [0.2, 0.9] {
            for (group, out) in spots.chunks(LANES).zip(out.chunks_mut(LANES)) {
                let below = |spot: &Exposed| (spot.at - first.at).narrow() - self.grid.up(spot.at) * depth;
                let points: Vec<Vec3> = group.iter().map(below).collect();
                let before = [-depth; LANES];
                let mut carved = before;
                self.carve(&Points::new(first.at, &points), &before, 1.0, 1, &mut carved);
                out.iter_mut().zip(carved).for_each(|(out, carved)| *out |= carved > -0.12);
            }
        }
        out
    }

    /// How high the ground is above the zero level, straight above or below a point, before anyone dug. For searches over
    /// a whole land. Where people walk, [`Shell::first_surface`](crate::Shell::first_surface) knows it to the last bit,
    /// but the first question about a new area costs it a hundred times more.
    pub fn height_at(&self, at: DVec3) -> f32 {
        let finest =
            if cfg!(fault = "quick_heights_leave_out_hills") { 200.0 } else { self.grid.cell as f32 };
        self.heights(self.on_zero(at), &[Vec3::ZERO], finest)[0]
    }

    /// The same as a point, and the number of the matter that lies there. For many places far from each other, such as those
    /// where birds could sit. A few centimetres off from where people walk.
    pub fn ground_at(&self, at: DVec3) -> (DVec3, u16) {
        let up = self.grid.up(at);
        let across = up.cross(if up.x.abs() < 0.9 { Vec3::X } else { Vec3::Z }).direction_or(Vec3::Z);
        let step = self.grid.cell as f32;
        let zero = self.on_zero(at);
        let off = [Vec3::ZERO, across * step, up.cross(across) * step];
        let finest = self.grid.cell as f32;
        let [height, one, two] = self.heights(zero, &off, finest)[..] else { return (zero, 0) };
        let steep = Vec3::new((one - height) / step, 0.0, (two - height) / step).length();
        let ground = zero + up.wide() * f64::from(height);
        let level = 1.0 / (1.0 + steep * steep).sqrt();
        (ground, self.matter_at(Exposed { at: ground, level, height, depth: 0.0 }, &[]))
    }

    /// Metres above the zero level, at points on it that are given from `origin`.
    pub(crate) fn heights(&self, origin: DVec3, points: &[Vec3], finest: f32) -> Vec<f32> {
        let craters: Vec<Vec<Crater>> =
            self.recipe.layers.iter().map(|step| self.craters(step, origin, points, finest)).collect();
        let mut out = Vec::with_capacity(points.len());
        let craggy = self.recipe.layers.iter().any(|step| step.kind == layer::CRAGS);
        for group in points.chunks(LANES) {
            let start = Points::new(origin, group);
            // Metres up for each metre along each axis. Only followed where crags ask for it.
            let mut lean = [[0.0_f32; LANES]; 3];
            let mut at = start;
            let mut height = [0.0_f32; LANES];
            for (index, step) in self.recipe.layers.iter().enumerate() {
                let seed = self.seed(index);
                let mut share = [1.0_f32; LANES];
                // Craters use their share one by one.
                if step.share < 1.0 && step.kind != layer::CRATERS && step.kind != layer::CAVES {
                    let there = noise::<false>(&at, 1.0 / f64::from(step.parts), seed ^ 0x5157).value;
                    let limit = self.limits[index];
                    for lane in 0..LANES {
                        share[lane] = soft(limit - 0.06, limit + 0.06, there[lane]);
                    }
                }
                if step.reach > 0.0 {
                    let middle = self.on_zero(step.at.wide());
                    let off = (origin - middle).narrow();
                    // What has a place is there, whatever bends the land around it.
                    #[cfg(not(fault = "places_wander"))]
                    let at = &start;
                    for lane in 0..LANES {
                        let point = Vec3::new(at.off[0][lane], at.off[1][lane], at.off[2][lane]);
                        share[lane] *= 1.0 - soft(0.65, 1.0, (point + off).length() / step.reach);
                    }
                }
                if share.iter().all(|share| *share <= 0.0) {
                    continue;
                }
                match step.kind {
                    layer::HILLS => {
                        let (mut part, mut scale) = (step.height * 0.7, step.scale);
                        let mut octave = 0;
                        while scale >= finest {
                            // Small hills are no hillsides.
                            let hill = if craggy && scale > SIDES {
                                let hill = noise::<true>(&at, 1.0 / f64::from(scale), seed + octave);
                                follow(&mut lean, &hill.rise, part / scale, &share);
                                hill.value
                            } else {
                                noise::<false>(&at, 1.0 / f64::from(scale), seed + octave).value
                            };
                            for lane in 0..LANES {
                                height[lane] += hill[lane] * part * share[lane];
                            }
                            (part, scale, octave) = (part * step.rough, scale * 0.5, octave + 1);
                        }
                    }
                    layer::MOUNTAINS => {
                        // What is steep already gets no more detail, as if it had worn off and settled in the valleys.
                        let (mut part, mut scale) = (step.height, step.scale);
                        let mut steep = [[0.0_f32; LANES]; 3];
                        let mut octave = 0;
                        while scale >= finest {
                            let hill = noise::<true>(&at, 1.0 / f64::from(scale), seed + octave);
                            if craggy && scale > SIDES {
                                let mut by = [0.0; LANES];
                                for lane in 0..LANES {
                                    let ridge =
                                        if octave == 0 { -1.1 * hill.value[lane].signum() } else { 0.75 };
                                    let all: f32 = steep.iter().map(|axis| axis[lane] * axis[lane]).sum();
                                    by[lane] = ridge * share[lane] / (1.0 + all * 0.55);
                                }
                                follow(&mut lean, &hill.rise, part / scale, &by);
                            }
                            for lane in 0..LANES {
                                let mut all = 0.0;
                                for axis in 0..3 {
                                    steep[axis][lane] +=
                                        hill.rise[axis][lane] * if octave == 0 { 0.6 } else { 0.8 };
                                    all += steep[axis][lane] * steep[axis][lane];
                                }
                                let ridge = if octave == 0 {
                                    0.55 - hill.value[lane].abs() * 1.1
                                } else {
                                    hill.value[lane] * 0.75
                                };
                                height[lane] += ridge * part * share[lane] / (1.0 + all * 0.55);
                            }
                            (part, scale, octave) = (part * step.rough, scale * 0.5, octave + 1);
                        }
                    }
                    layer::CRATERS => {
                        for crater in &craters[index] {
                            let off = (origin - crater.at).narrow();
                            for lane in 0..LANES {
                                let point = Vec3::new(at.off[0][lane], at.off[1][lane], at.off[2][lane]);
                                let t = (point + off).length() / crater.radius;
                                let rim = 0.3 * crater.depth;
                                if t < 1.0 {
                                    let up = soft(0.25, 1.05, t);
                                    height[lane] += (-crater.depth + (crater.depth + rim) * up) * share[lane];
                                } else if t < 1.7 {
                                    let down = 1.0 - (t - 1.0) / 0.7;
                                    height[lane] += rim * down * down * share[lane];
                                }
                            }
                        }
                    }
                    layer::TERRACES => {
                        for lane in 0..LANES {
                            let steps = height[lane] / step.height;
                            let floor = steps.floor();
                            let stepped = (floor + soft(0.55, 0.95, steps - floor)) * step.height;
                            height[lane] += (stepped - height[lane]) * share[lane];
                        }
                    }
                    layer::FLAT => {
                        for lane in 0..LANES {
                            let over = height[lane] - step.height;
                            height[lane] -= over * share[lane];
                            lean.iter_mut().for_each(|axis| axis[lane] *= 1.0 - share[lane]);
                            if craggy {
                                // The slope between what was levelled and the land around it.
                                let off =
                                    Vec3::new(start.off[0][lane], start.off[1][lane], start.off[2][lane])
                                        + (origin - self.on_zero(step.at.wide())).narrow();
                                let far = off.length().max(1e-3);
                                let part = ((far / step.reach - 0.65) / 0.35).clamp(0.0, 1.0);
                                let by = over * 6.0 * part * (1.0 - part) / (0.35 * step.reach * far);
                                for (axis, off) in lean.iter_mut().zip(off.to_array()) {
                                    axis[lane] += off * by;
                                }
                            }
                        }
                    }
                    layer::CRAGS => {
                        let round = self.grid.radius > 0.0;
                        let mut on = [0.0_f32; LANES];
                        for lane in 0..LANES {
                            let point = Vec3::new(start.off[0][lane], start.off[1][lane], start.off[2][lane]);
                            let up = if round {
                                (origin + point.wide()).narrow().direction_or(Vec3::Y)
                            } else {
                                Vec3::Y
                            };
                            let lean = Vec3::new(lean[0][lane], lean[1][lane], lean[2][lane]);
                            let steep = (lean - up * lean.dot(up)).length();
                            #[cfg(fault = "crags_stand_in_meadows")]
                            let steep = steep + 1.0;
                            on[lane] = soft(0.28, 0.75, steep) * share[lane];
                        }
                        if on.iter().all(|on| *on <= 0.0) {
                            continue;
                        }
                        // Large ledges, and small ones on them.
                        for (size, seed, rare) in [(1.0, seed, -0.35), (0.31, seed + 3, -0.05)] {
                            let (tall, wide) = (step.height * size, f64::from(step.scale * size));
                            // Where the points are too far apart to show a ledge, there would be a pattern instead.
                            #[cfg(not(fault = "far_crags_are_a_pattern"))]
                            let seen = 1.0 - soft(tall * 0.28, tall * 0.62, finest * 0.5);
                            #[cfg(fault = "far_crags_are_a_pattern")]
                            let seen = 1.0;
                            if seen <= 0.0 {
                                continue;
                            }
                            let gully = noise::<false>(&at, 1.0 / wide, seed).value;
                            let split = noise::<false>(&at, 2.7 / wide, seed + 1).value;
                            let broken = noise::<false>(&at, 0.6 / wide, seed + 2).value;
                            for lane in 0..LANES {
                                // Ledges are cut by gullies, end somewhere, and are not all as high.
                                let cut = 1.0 - (gully[lane].abs() * 2.6).min(1.0);
                                let shifted = height[lane] / tall
                                    + broken[lane] * 3.1
                                    + gully[lane] * 1.3
                                    + split[lane] * 0.8;
                                let floor = shifted.floor();
                                let part = shifted - floor;
                                let ledge = soft(0.45, 0.9, part) - part;
                                let there = soft(rare, rare + 0.6, broken[lane] + split[lane] * 0.6);
                                let rock = ledge * there + split[lane] * 0.3 - cut * cut * 0.55;
                                height[lane] += rock * tall * on[lane] * seen;
                            }
                        }
                    }
                    layer::BEND => {
                        let bend = noise::<true>(&at, 1.0 / f64::from(step.scale), seed);
                        for axis in 0..3 {
                            for lane in 0..LANES {
                                at.off[axis][lane] += bend.rise[axis][lane] * step.height * 0.4 * share[lane];
                            }
                        }
                    }
                    _ => {}
                }
            }
            out.extend_from_slice(&height[..group.len()]);
        }
        self.cut_rivers(origin, points, finest, &mut out);
        out
    }

    /// Rivers cut through whatever the layers made.
    fn cut_rivers(&self, origin: DVec3, points: &[Vec3], finest: f32, out: &mut [f32]) {
        if self.rivers.is_empty() {
            return;
        }
        let around = points.iter().fold(0.0_f32, |far, point| far.max(point.length()));
        let near = self.rivers.around(origin, around);
        if near.is_empty() {
            return;
        }
        for (point, height) in points.iter().zip(out) {
            // From far away the columns are further apart than a river is wide, and would show it in pieces.
            let shown = |water: &Water| water.half * 8.0 > finest;
            let river = self.rivers.at(origin, *point, &near).filter(shown);
            *height = cut_both(*height, river, self.rivers.lake(origin, *point, &near).filter(shown));
        }
    }

    /// The river or lake at a point, whatever its height. `None` where no river changed the land.
    pub(crate) fn river_at(&self, at: DVec3) -> Option<Water> {
        if self.rivers.is_empty() {
            return None;
        }
        self.waters_at(at).into_iter().flatten().min_by(|a, b| a.side().total_cmp(&b.side()))
    }

    /// The river and the lake at a point.
    pub(crate) fn waters_at(&self, at: DVec3) -> [Option<Water>; 2] {
        let zero = self.on_zero(at);
        let near = self.rivers.around(zero, 0.0);
        [self.rivers.at(zero, Vec3::ZERO, &near), self.rivers.lake(zero, Vec3::ZERO, &near)]
    }

    /// The bend before the nearest point of a river, and the point at the zero level where this was asked.
    pub(crate) fn nearest_bend(&self, at: DVec3) -> Option<(usize, DVec3)> {
        let zero = self.on_zero(at);
        Some((self.rivers.nearest(zero, &self.rivers.around(zero, 0.0))?, zero))
    }

    fn seed(&self, index: usize) -> u32 {
        (self.recipe.land.seed.wrapping_mul(0x9E37_79B1) ^ (index as u32 + 1).wrapping_mul(0x85EB_CA77)) & !31
    }

    /// The point at the zero level right above or below another one.
    fn on_zero(&self, at: DVec3) -> DVec3 {
        let radius = self.grid.radius;
        if radius > 0.0 { at.direction_or(DVec3::Y) * radius } else { DVec3::new(at.x, 0.0, at.z) }
    }

    /// The craters that reach any of the points.
    fn craters(&self, step: &Layer, origin: DVec3, points: &[Vec3], finest: f32) -> Vec<Crater> {
        let mut found = Vec::new();
        if step.kind != layer::CRATERS || step.scale < finest {
            return found;
        }
        let around = points.iter().fold(0.0_f32, |far, point| far.max(point.length()));
        let (scale, index) =
            (f64::from(step.scale), self.recipe.layers.iter().position(|other| other == step));
        let seed = self.seed(index.unwrap_or(0));
        // The largest one reaches this far with its rim.
        let reach = f64::from(around) + scale * 0.8;
        let range = |x: f64| ((x - reach) / scale).floor() as i64..=((x + reach) / scale).floor() as i64;
        let flat = self.grid.radius <= 0.0;
        for x in range(origin.x) {
            for y in if flat { 0..=0 } else { range(origin.y) } {
                for z in range(origin.z) {
                    let [a, b, c, size] = dice([x, y, z], seed);
                    let [exists, ..] = dice([x, y, z], seed ^ 0x00C0_FFEE);
                    if exists >= step.share {
                        continue;
                    }
                    let part = |cell: i64, part: f32| (cell as f64 + f64::from(part)) * scale;
                    let there = DVec3::new(part(x, a), if flat { 0.0 } else { part(y, b) }, part(z, c));
                    let at = self.on_zero(there);
                    // Small ones are more common. On a ball, some are strewn above or below its surface.
                    let full = step.scale * (0.1 + 0.35 * size * size);
                    let off = at.distance(there) as f32;
                    let radius = (full * full - off * off).max(0.0).sqrt();
                    if radius > finest * 0.5 && at.distance(origin) as f32 <= around + radius * 1.7 {
                        found.push(Crater { at, radius, depth: step.height * radius / (0.45 * step.scale) });
                    }
                }
            }
        }
        found
    }

    /// Fills `out` with distances along one column, from cell `first` above the zero level on. Below 0 is inside.
    pub fn along(
        &self,
        columns: &Columns,
        column: usize,
        first: i32,
        step: i32,
        strokes: &[Stroke3],
        out: &mut [f32],
    ) {
        let (foot, up) = (columns.foot[column], columns.up[column]);
        let (rise, tilt) = (columns.rise[column], columns.tilt[column]);
        let height = |i: usize| (f64::from(first + i as i32 * step) * self.grid.cell - columns.base) as f32;
        for (group, out) in out.chunks_mut(LANES).enumerate() {
            let mut heights = [0.0_f32; LANES];
            let mut distance = [0.0_f32; LANES];
            for lane in 0..LANES {
                heights[lane] = height(group * LANES + lane);
                distance[lane] = (heights[lane] - rise) * tilt;
            }
            let mut points = Points { origin: columns.origin, off: [[0.0; LANES]; 3] };
            for lane in 0..LANES {
                let at = foot + up * heights[lane];
                (points.off[0][lane], points.off[1][lane], points.off[2][lane]) = (at.x, at.y, at.z);
            }
            if self.caves > 0.0 && distance.iter().any(|distance| (-self.caves..1.5).contains(distance)) {
                let mut carved = distance;
                self.carve(&points, &distance, tilt, step, &mut carved);
                distance = carved;
            }
            if !strokes.is_empty() {
                stroke(&points, strokes, &mut distance);
            }
            out.copy_from_slice(&distance[..out.len()]);
        }
    }

    /// Whether any cave is large enough to show with so many cells from one sample to the next.
    pub fn has_caves_at(&self, step: i32) -> bool {
        self.recipe.layers.iter().any(|cave| cave.kind == layer::CAVES && self.shows(cave, step))
    }

    fn shows(&self, cave: &Layer, step: i32) -> bool {
        cave.height * 2.0 >= self.grid.cell as f32 * step as f32 * 1.5
    }

    /// Takes the caves out.
    fn carve(&self, points: &Points, distance: &[f32; LANES], tilt: f32, step: i32, out: &mut [f32; LANES]) {
        for (index, cave) in
            self.recipe.layers.iter().enumerate().filter(|(_, step)| step.kind == layer::CAVES)
        {
            // Too small to show.
            if !self.shows(cave, step) {
                continue;
            }
            let seed = self.seed(index);
            let per_metre = 1.0 / f64::from(cave.scale);
            // Two soft walls that wind through the ground. Where they cross is a tunnel.
            let one = noise::<true>(points, per_metre, seed);
            let two = noise::<true>(points, per_metre, seed + 1);
            // Only some regions have them, and they end at some depth.
            let there = if cave.share < 1.0 {
                noise::<false>(points, 1.0 / f64::from(cave.parts), seed + 2).value
            } else {
                [1.0; LANES]
            };
            let limit = self.limits[index];
            for lane in 0..LANES {
                let (a, b) = (one.value[lane], two.value[lane]);
                let far = (a * a + b * b).sqrt().max(1e-6);
                let mut steep = 0.0;
                for axis in 0..3 {
                    let rise = (a * one.rise[axis][lane] + b * two.rise[axis][lane]) / far;
                    steep += rise * rise;
                }
                let steep = steep.sqrt().max(0.6) / cave.scale;
                let mut wide = cave.height * soft(limit - 0.05, limit + 0.05, there[lane]);
                let depth = -distance[lane] / tilt;
                wide *= 1.0 - soft(cave.depth * 0.75, cave.depth, depth);
                if cave.reach > 0.0 {
                    let at = Vec3::new(points.off[0][lane], points.off[1][lane], points.off[2][lane]);
                    let off = (points.origin - cave.at.wide()).narrow();
                    wide *= 1.0 - soft(0.7, 1.0, (at + off).length() / cave.reach);
                }
                // As wide everywhere, however steep the walls are. And nowhere wider than twice that.
                let carved = (wide * 1.6 / cave.scale - far) / steep;
                // The walls are round, so further away this is too much.
                let carved = if carved > 1.0 { 1.0 + (carved - 1.0) * 0.55 } else { carved };
                out[lane] = out[lane].max(if wide > 0.3 { carved } else { f32::MIN });
            }
        }
    }

    /// Metres to the water of the nearest river, less than 0 in it. Only worked out when some matter needs to know.
    fn water_near(&self, spots: &[Exposed]) -> [f32; LANES] {
        let mut out = [f32::MAX; LANES];
        if self.recipe.matters.iter().any(|matter| matter.shore > 0.0) {
            for (out, spot) in out.iter_mut().zip(spots) {
                *out = self.river_at(spot.at).map_or(f32::MAX, |water| water.far - water.half);
            }
        }
        out
    }

    /// How much of each matter is at each point. The numbers for one point add up to 1.
    pub fn shares(&self, spots: &[Exposed], strokes: &[Stroke3]) -> Vec<[f32; MOST_MATTERS]> {
        let mut out = Vec::with_capacity(spots.len());
        let Some(first) = spots.first() else { return out };
        let seed = self.recipe.land.seed.wrapping_mul(0x9E37_79B1) ^ 0x0BAD_CAFE;
        for group in spots.chunks(LANES) {
            let near: Vec<Vec3> = group.iter().map(|spot| (spot.at - first.at).narrow()).collect();
            let points = Points::new(first.at, &near);
            // No border is a straight line.
            let wide = noise::<false>(&points, 1.0 / 9.0, seed).value;
            let fine = noise::<false>(&points, 1.0 / 1.7, seed + 1).value;
            let mut shares = [[0.0_f32; MOST_MATTERS]; LANES];
            let water_near = self.water_near(group);
            for (index, matter) in self.recipe.matters.iter().enumerate().take(MOST_MATTERS) {
                let patches = (matter.share < 1.0).then(|| {
                    noise::<false>(&points, 1.0 / f64::from(matter.parts), seed + 2 + index as u32).value
                });
                for (lane, spot) in group.iter().enumerate() {
                    let uneven = wide[lane] * 0.6 + fine[lane] * 0.4;
                    let mut share = fits(matter, spot, uneven);
                    if let Some(patches) = patches {
                        let limit = self.matter_limits[index];
                        share *= soft(limit - 0.05, limit + 0.05, patches[lane] + fine[lane] * 0.05);
                    }
                    if matter.shore > 0.0 {
                        share *= 1.0 - soft(-0.4, 0.4, water_near[lane] + uneven * 0.8 - matter.shore);
                    }
                    if share > 0.0 {
                        shares[lane][..index].iter_mut().for_each(|before| *before *= 1.0 - share);
                        shares[lane][index] = share;
                    }
                }
            }
            for (lane, spot) in group.iter().enumerate() {
                for stroke in strokes.iter().filter(|stroke| stroke.matter > 0) {
                    let inside = stroke.radius - stroke.at.distance(spot.at) as f32;
                    let index = self.recipe.matters.iter().position(|matter| matter.number == stroke.matter);
                    if let Some(index) = index.filter(|_| inside > -0.3) {
                        let share = soft(-0.3, 0.0, inside);
                        shares[lane].iter_mut().for_each(|before| *before *= 1.0 - share);
                        shares[lane][index] += share;
                    }
                }
                out.push(shares[lane]);
            }
        }
        out
    }

    /// The number of the matter that there is most of at a point. 0 if the recipe names none.
    pub fn matter_at(&self, spot: Exposed, strokes: &[Stroke3]) -> u16 {
        let shares = self.shares(&[spot], strokes);
        let mut best = (0.0, 0);
        for (matter, share) in self.recipe.matters.iter().zip(shares.first().into_iter().flatten()) {
            if *share > best.0 {
                best = (*share, matter.number);
            }
        }
        best.1
    }
}

/// Whether a matter may be at a point, softly from 0 to 1.
fn fits(matter: &Matter, spot: &Exposed, uneven: f32) -> f32 {
    let between = |x: f32, low: f32, high: f32, edge: f32| {
        let above = if low <= -1e6 { 1.0 } else { soft(low - edge, low + edge, x) };
        above * if high >= 1e6 { 1.0 } else { 1.0 - soft(high - edge, high + edge, x) }
    };
    let mut share = between(spot.height + uneven * 14.0, matter.low, matter.high, 1.5);
    share *= between(spot.depth + uneven * 0.5, matter.shallowest, matter.deepest, 0.12);
    // How steep it is matters for what lies on the ground, not for what is in it.
    if spot.depth < 0.6 && (matter.flattest > 0.0 || matter.steepest < 90.0) {
        let angle = acos(spot.level.clamp(-1.0, 1.0)).to_degrees() + uneven * 9.0;
        let low = if matter.flattest <= 0.0 { -1e6 } else { matter.flattest };
        share *= between(angle, low, if matter.steepest >= 90.0 { 1e6 } else { matter.steepest }, 2.5);
    }
    share
}

/// Digs holes and fills them, one after the other.
fn stroke(points: &Points, strokes: &[Stroke3], distance: &mut [f32; LANES]) {
    let mut uneven: Option<[f32; LANES]> = None;
    for stroke in strokes {
        let off = (points.origin - stroke.at).narrow();
        let mut inside = [0.0_f32; LANES];
        for lane in 0..LANES {
            let at = Vec3::new(points.off[0][lane], points.off[1][lane], points.off[2][lane]);
            inside[lane] = stroke.radius - (at + off).length();
        }
        if inside.iter().any(|inside| inside.abs() < 1.5) {
            let uneven = uneven.get_or_insert_with(|| noise::<false>(points, 0.9, 0x0D16).value);
            for lane in 0..LANES {
                inside[lane] += uneven[lane] * UNEVEN;
            }
        }
        for lane in 0..LANES {
            if inside[lane] > -COUNTS {
                distance[lane] = if stroke.matter == 0 {
                    distance[lane].max(inside[lane])
                } else {
                    distance[lane].min(-inside[lane])
                };
            }
        }
    }
}
