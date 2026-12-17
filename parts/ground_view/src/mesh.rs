//! One piece of ground as triangles.
//!
//! Every cell that the surface runs through gets one point, in the middle of where it crosses the cell's edges, and
//! neighbours are joined. That is known as surface nets, and it is always smooth. Two pieces with the same step work
//! out the same points along their border, so they fit. Where steps differ, a skirt hangs down behind the border.

use crate::{MatterLook, Tile};
use das_asset::{POINT_BYTES, Paint, put_point};
use das_ground::{Columns, Exposed, Field, Recipe, Stroke3, TILE};
use das_math::{DVec3, Vec3};
use das_render::{GROUND, Packed};

const NONE: u32 = u32::MAX;
/// Columns around the piece that only help.
const EDGE: i32 = 2;
const WIDE: usize = (TILE + 2 * EDGE + 1) as usize;
/// Cells along each side, with one more at the low end that the neighbour has as well. At the end of a face there is
/// also one at the high end, because the next face counts its cells another way and cannot fill that gap.
const CELLS: usize = TILE as usize + 2;

/// Everything another thread needs to know to make one piece.
#[derive(Clone, Debug, PartialEq)]
pub struct Order {
    pub recipe: Recipe,
    /// For each matter of the recipe.
    pub looks: Vec<MatterLook>,
    pub tile: Tile,
    /// The middle of the piece, which its points are measured from.
    pub middle: DVec3,
    pub strokes: Vec<Stroke3>,
}

/// The cells of one column that may have the surface in them, and the point in each of them.
#[derive(Clone, Default)]
struct Shaft {
    low: i32,
    points: Vec<u32>,
}

/// The samples of one column.
#[derive(Clone, Default)]
struct Samples {
    low: i32,
    values: Vec<f32>,
    /// Caves or holes changed it.
    special: bool,
}

struct Net<'a> {
    columns: &'a Columns,
    /// Metres between two samples.
    step: f32,
    /// The first cell along each side that belongs to someone else.
    end: [i32; 2],
    shafts: Vec<Shaft>,
    samples: Vec<Samples>,
    at: Vec<Vec3>,
    facing: Vec<Vec3>,
    spots: Vec<Exposed>,
    /// Which sides of the piece a point lies on: one bit each.
    sides: Vec<u8>,
    order: Vec<u32>,
}

/// Where column `x`, `y` of the piece is in the list of all of them.
fn column(x: i32, y: i32) -> usize {
    (y + EDGE) as usize * WIDE + (x + EDGE) as usize
}

fn cell(x: i32, y: i32) -> usize {
    (y + 1) as usize * CELLS + (x + 1) as usize
}

/// Between four corners.
fn blend(corner: impl Fn(usize) -> Vec3, x: f32, y: f32) -> Vec3 {
    corner(0).blend(corner(1), x).blend(corner(WIDE).blend(corner(WIDE + 1), x), y)
}

impl Order {
    pub fn make(&self) -> Result<Packed, String> {
        self.recipe.check()?;
        let field = Field::new(self.recipe.clone());
        let (grid, tile) = (field.grid, self.tile);
        let across = 1_i32 << grid.levels.saturating_sub(u32::from(tile.level)).min(30);
        let inside = |at: i32| (0..across).contains(&at);
        if u32::from(tile.level) > grid.levels
            || tile.face >= grid.faces()
            || !inside(tile.x)
            || !inside(tile.y)
        {
            return Err(format!("{tile:?} is no piece of this land"));
        }
        let step = 1 << self.tile.level;
        let first = [self.tile.x * TILE * step - EDGE * step, self.tile.y * TILE * step - EDGE * step];
        let columns = field.columns(self.tile.face, first, step, WIDE, WIDE);
        let mut net = Net {
            columns: &columns,
            step: field.grid.cell as f32 * step as f32,
            end: [self.tile.x, self.tile.y].map(|at| {
                let last = (at + 1) * TILE * step >= field.grid.cells;
                TILE + i32::from(last && !cfg!(fault = "squares_do_not_meet"))
            }),
            shafts: vec![Shaft::default(); CELLS * CELLS],
            samples: vec![Samples::default(); WIDE * WIDE],
            at: Vec::new(),
            facing: Vec::new(),
            spots: Vec::new(),
            sides: Vec::new(),
            order: Vec::new(),
        };
        net.take_samples(&field, &self.strokes, step);
        net.set_points();
        net.join();
        net.hang_skirts();
        Ok(self.pack(&field, &net))
    }

    fn pack(&self, field: &Field, net: &Net) -> Packed {
        let shares = field.shares(&net.spots, &self.strokes);
        // Up to four surfaces share a piece, and every point says how much of each it has. A land can have more, so a
        // piece takes those that it has most of.
        let mut much: Vec<(u8, f32)> = Vec::new();
        for (index, look) in self.looks.iter().enumerate() {
            let own: f32 = shares.iter().map(|shares| shares[index]).sum();
            match much.iter_mut().find(|(surface, _)| *surface == look.surface) {
                Some((_, sum)) => *sum += own,
                None => much.push((look.surface, own)),
            }
        }
        #[cfg(not(fault = "the_fifth_surface_is_black"))]
        much.sort_by(|a, b| b.1.total_cmp(&a.1));
        much.truncate(4);
        let surfaces: Vec<u8> = much.into_iter().map(|(surface, _)| surface).collect();
        let shift = (net.columns.origin - self.middle).narrow();
        let small = |value: f32| (value.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
        let mut packed = Packed { order: net.order.clone(), ..Packed::default() };
        packed.points.reserve(net.at.len() * POINT_BYTES);
        for (i, at) in net.at.iter().enumerate() {
            let at = *at + shift;
            packed.reach = packed.reach.max(at.length());
            let (mut color, mut rough, mut glow, mut mix) = (Vec3::ZERO, 0.0, 0.0, [0.0_f32; 4]);
            for (look, share) in self.looks.iter().zip(shares[i]) {
                color += look.color * share;
                rough += look.roughness * share;
                glow += look.glow * share;
                if let Some(slot) = surfaces.iter().position(|surface| *surface == look.surface) {
                    mix[slot] += share;
                }
            }
            // What found no room leaves its share to the others.
            let all: f32 = mix.iter().sum();
            if all > 0.01 {
                mix = mix.map(|part| part / all);
            } else if !cfg!(fault = "the_fifth_surface_is_black") {
                mix[0] = 1.0;
            }
            let paint = Paint {
                color: [small(color.x), small(color.y), small(color.z), 255],
                stuff: [small(rough), 0, small(glow / 8.0), GROUND],
                bones: [0, 1, 2, 3].map(|slot| surfaces.get(slot).copied().unwrap_or(0)),
                weights: mix.map(small),
            };
            put_point(&mut packed.points, at, net.facing[i], [0.0; 2], &paint);
        }
        packed
    }
}

impl Net<'_> {
    fn take_samples(&mut self, field: &Field, strokes: &[Stroke3], step: i32) {
        let columns = self.columns;
        let to_cell =
            |height: f32| ((f64::from(height) + columns.base) / f64::from(self.step)).floor() as i32;
        let caves = if field.has_caves_at(step) { field.caves } else { 0.0 };
        // Which cells of each column of cells could have the surface in them?
        for y in -1..self.end[1] {
            for x in -1..self.end[0] {
                let corners = [0, 1, WIDE, WIDE + 1].map(|i| columns.rise[column(x, y) + i]);
                let (mut low, mut high) = corners
                    .iter()
                    .fold((f32::MAX, f32::MIN), |(low, high), rise| (low.min(*rise), high.max(*rise)));
                low -= caves;
                let foot = columns.foot[column(x, y)];
                let up = columns.up[column(x, y)];
                for stroke in strokes {
                    let off = (stroke.at - columns.origin).narrow() - foot;
                    let height = off.dot(up);
                    if (off - up * height).length() < stroke.radius + self.step * 2.0 {
                        low = low.min(height - stroke.radius - 0.5);
                        high = high.max(height + stroke.radius + 0.5);
                    }
                }
                let low = to_cell(low) - 1;
                // Nothing is this tall. It only keeps damaged numbers from filling the memory.
                let count = (to_cell(high) + 2 - low).clamp(1, 4000) as usize;
                self.shafts[cell(x, y)] = Shaft { low, points: vec![NONE; count] };
            }
        }
        for y in -1..=self.end[1] {
            for x in -1..=self.end[0] {
                let around = [(x - 1, y - 1), (x, y - 1), (x - 1, y), (x, y)];
                let around = around
                    .into_iter()
                    .filter(|(x, y)| (-1..self.end[0]).contains(x) && (-1..self.end[1]).contains(y));
                let (mut low, mut high) = (i32::MAX, i32::MIN);
                for (x, y) in around {
                    let shaft = &self.shafts[cell(x, y)];
                    low = low.min(shaft.low);
                    high = high.max(shaft.low + shaft.points.len() as i32);
                }
                let mut values = vec![0.0; (high - low + 1) as usize];
                let i = column(x, y);
                field.along(columns, i, low * step, step, strokes, &mut values);
                let plain = |k: usize| {
                    let height = (f64::from((low + k as i32) * step) * field.grid.cell - columns.base) as f32;
                    (height - columns.rise[i]) * columns.tilt[i]
                };
                let special = values.iter().enumerate().any(|(k, value)| *value != plain(k));
                self.samples[i] = Samples { low, values, special };
            }
        }
    }

    fn value(&self, x: i32, y: i32, z: i32) -> f32 {
        let samples = &self.samples[column(x, y)];
        // Below all of them is ground, and above is air.
        let outside = if z < samples.low { -1.0 } else { 1.0 };
        usize::try_from(z - samples.low).ok().and_then(|i| samples.values.get(i)).copied().unwrap_or(outside)
    }

    /// One point in each cell that the surface runs through.
    fn set_points(&mut self) {
        for y in -1..self.end[1] {
            for x in -1..self.end[0] {
                let shaft = &self.shafts[cell(x, y)];
                let (low, count) = (shaft.low, shaft.points.len());
                for i in 0..count {
                    let z = low + i as i32;
                    let corner = |c: i32| self.value(x + (c & 1), y + (c >> 1 & 1), z + (c >> 2));
                    let values: [f32; 8] = std::array::from_fn(|c| corner(c as i32));
                    let inside = values.iter().filter(|value| **value < 0.0).count();
                    if inside == 0 || inside == 8 {
                        continue;
                    }
                    let point = self.at.len() as u32;
                    self.shafts[cell(x, y)].points[i] = point;
                    self.set_point([x, y, z], &values);
                }
            }
        }
    }

    fn set_point(&mut self, [x, y, z]: [i32; 3], values: &[f32; 8]) {
        let (mut sum, mut count) = (Vec3::ZERO, 0.0);
        for a in 0..8_usize {
            for axis in 0..3 {
                let b = a | 1 << axis;
                if b == a || (values[a] < 0.0) == (values[b] < 0.0) {
                    continue;
                }
                let corner = |c: usize| Vec3::new((c & 1) as f32, (c >> 1 & 1) as f32, (c >> 2) as f32);
                sum += corner(a).blend(corner(b), values[a] / (values[a] - values[b]));
                count += 1.0;
            }
        }
        let part = sum * (1.0 / count);
        let (columns, first) = (self.columns, column(x, y));
        let foot = blend(|i| columns.foot[first + i], part.x, part.y);
        let up = blend(|i| columns.up[first + i], part.x, part.y);
        let height = ((f64::from(z) + f64::from(part.z)) * f64::from(self.step) - columns.base) as f32;
        let rise = blend(|i| Vec3::new(columns.rise[first + i], 0.0, 0.0), part.x, part.y).x;
        let special = [0, 1, WIDE, WIDE + 1].iter().any(|i| self.samples[first + i].special);
        let facing = if special {
            // How the distance changes along the three edges of the cell.
            let mut slope = Vec3::ZERO;
            for (c, value) in values.iter().enumerate() {
                let share = |bit: usize, t: f32| if c & bit != 0 { t } else { 1.0 - t };
                let sign = |bit: usize| if c & bit != 0 { *value } else { -value };
                let (sx, sy, sz) = (share(1, part.x), share(2, part.y), share(4, part.z));
                slope += Vec3::new(sign(1) * sy * sz, sign(2) * sx * sz, sign(4) * sx * sy);
            }
            let along = columns.foot[first + 1] - columns.foot[first];
            let across = columns.foot[first + WIDE] - columns.foot[first];
            let rise = up * self.step;
            // `across`, `along` and up are a right-handed set.
            rise.cross(across) * slope.x + along.cross(rise) * slope.y + across.cross(along) * slope.z
        } else {
            blend(|i| columns.normal[first + i], part.x, part.y)
        };
        let facing = facing.direction_or(up);
        let at = foot + up * height;
        self.at.push(at);
        self.facing.push(facing);
        let side = |at: i32, end: i32, low: u8, high: u8| {
            if at == -1 {
                low
            } else if at == end - 1 {
                high
            } else {
                0
            }
        };
        self.sides.push(side(x, self.end[0], 1, 2) | side(y, self.end[1], 4, 8));
        self.spots.push(Exposed {
            at: columns.origin + at.wide(),
            level: facing.dot(up),
            height: (columns.base + f64::from(height)) as f32,
            depth: rise - height,
        });
    }

    fn point(&self, x: i32, y: i32, z: i32) -> u32 {
        let shaft = &self.shafts[cell(x, y)];
        usize::try_from(z - shaft.low).ok().and_then(|i| shaft.points.get(i)).copied().unwrap_or(NONE)
    }

    /// Four cells around every edge that goes through the surface make two triangles.
    fn join(&mut self) {
        let mut order = Vec::with_capacity(self.at.len() * 6);
        for y in 0..self.end[1] {
            for x in 0..self.end[0] {
                let samples = &self.samples[column(x, y)];
                let (low, count) = (samples.low, samples.values.len() as i32);
                for z in low..low + count {
                    let here = self.value(x, y, z) < 0.0;
                    let mut quad = |other: f32, cells: [[i32; 3]; 4]| {
                        if (other < 0.0) != here {
                            let points = cells.map(|[x, y, z]| self.point(x, y, z));
                            if !points.contains(&NONE) {
                                // Out of the ground, whichever side that is.
                                let [a, b, c, d] = points;
                                let quad = if here { [a, b, c, d] } else { [a, d, c, b] };
                                // The shorter way across bends less.
                                let far = |i: usize, j: usize| {
                                    self.at[quad[i] as usize].distance(self.at[quad[j] as usize])
                                };
                                let flip = usize::from(far(1, 3) < far(0, 2));
                                order.extend([0, 1, 2, 0, 2, 3].map(|i| quad[(i + flip) % 4]));
                            }
                        }
                    };
                    quad(
                        self.value(x + 1, y, z),
                        [[x, y - 1, z - 1], [x, y - 1, z], [x, y, z], [x, y, z - 1]],
                    );
                    quad(
                        self.value(x, y + 1, z),
                        [[x - 1, y, z - 1], [x, y, z - 1], [x, y, z], [x - 1, y, z]],
                    );
                    if z + 1 < low + count {
                        quad(
                            self.value(x, y, z + 1),
                            [[x - 1, y - 1, z], [x - 1, y, z], [x, y, z], [x, y - 1, z]],
                        );
                    }
                }
            }
        }
        self.order = order;
    }

    /// A strip behind every border, so that a coarser neighbour leaves no gap.
    fn hang_skirts(&mut self) {
        #[cfg(fault = "pieces_have_no_skirts")]
        return;
        #[allow(unreachable_code)]
        let mut below = vec![NONE; self.at.len()];
        // While land loads, a neighbour can be four times as coarse.
        let drop = self.step * 3.0;
        for triangle in self.order.clone().chunks(3) {
            for i in 0..3 {
                let (a, b) = (triangle[i], triangle[(i + 1) % 3]);
                if self.sides[a as usize] & self.sides[b as usize] == 0 {
                    continue;
                }
                let [under_a, under_b] = [a, b].map(|point| {
                    if below[point as usize] == NONE {
                        below[point as usize] = self.at.len() as u32;
                        let i = point as usize;
                        self.at.push(self.at[i] - self.facing[i] * drop);
                        self.facing.push(self.facing[i]);
                        self.spots.push(self.spots[i]);
                        self.sides.push(0);
                    }
                    below[point as usize]
                });
                // Only from outside the piece can anyone look below its border.
                self.order.extend([a, under_a, b, b, under_a, under_b]);
            }
        }
    }
}
