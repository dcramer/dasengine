//! What people bump into: a few boxes that fill a model.

use das_asset::Corner;
use das_math::Vec3;
use std::fmt::Write as _;

/// Cells along the longest side.
const FINE: usize = 48;
/// Boxes are added until so much of the model is inside of them.
const ENOUGH: f32 = 0.985;

pub struct Boxes {
    /// The lowest and highest corner of each.
    pub all: Vec<[Vec3; 2]>,
    /// How much of its volume they fill.
    pub part: f32,
    /// How far the model's surface is from theirs, for 95 of 100 points, and at the worst one.
    pub off: [f32; 2],
    /// The lowest and highest corner of the model itself.
    pub model: [Vec3; 2],
}

struct Grid {
    low: Vec3,
    high: Vec3,
    cell: f32,
    size: [usize; 3],
    solid: Vec<bool>,
    /// Solid, or next to it. A box may reach this far, or few would fit into anything round.
    near: Vec<bool>,
    /// The part of each cell that the surface reaches, if it is in there.
    reached: Vec<Option<[Vec3; 2]>>,
}

/// Points all over the surface, never further than `step` apart.
fn points(corners: &[Corner], order: &[u32], step: f32, mut visit: impl FnMut(Vec3)) {
    for triangle in order.as_chunks::<3>().0 {
        let [a, b, c] = triangle.map(|i| corners[i as usize].at);
        let long = (b - a).length().max((c - a).length()).max((c - b).length());
        let count = (long / step).ceil().clamp(1.0, 4096.0) as usize;
        for i in 0..=count {
            for j in 0..=count - i {
                visit(a + (b - a) * (i as f32 / count as f32) + (c - a) * (j as f32 / count as f32));
            }
        }
    }
}

impl Grid {
    fn new(corners: &[Corner], order: &[u32]) -> Option<Self> {
        let at = || corners.iter().map(|corner| corner.at);
        let (low, high) = (at().reduce(Vec3::min)?, at().reduce(Vec3::max)?);
        let long = (high - low).to_array().into_iter().fold(0.0, f32::max);
        if long <= 0.0 || !long.is_finite() {
            return None;
        }
        let cell = long / FINE as f32;
        let size = (high - low).to_array().map(|side| ((side / cell).ceil() as usize).clamp(1, FINE));
        let count = size[0] * size[1] * size[2];
        let mut grid = Self {
            low,
            high,
            cell,
            size,
            solid: vec![false; count],
            near: Vec::new(),
            reached: vec![None; count],
        };
        points(corners, order, cell * 0.4, |at| {
            let place = ((at - low) / cell).to_array();
            let place: [usize; 3] = std::array::from_fn(|i| (place[i].max(0.0) as usize).min(size[i] - 1));
            let index = grid.index(place);
            let old = grid.reached[index].unwrap_or([at, at]);
            grid.reached[index] = Some([old[0].min(at), old[1].max(at)]);
        });
        grid.fill();
        Some(grid)
    }

    fn index(&self, [x, y, z]: [usize; 3]) -> usize {
        (y * self.size[2] + z) * self.size[0] + x
    }

    /// Whatever cannot be reached from the sides or from above is inside. Many scans have no underside.
    fn fill(&mut self) {
        let mut outside = vec![false; self.solid.len()];
        let mut open = Vec::new();
        let edge =
            |place: [usize; 3]| (0..3).any(|i| place[i] == 0 && i != 1 || place[i] + 1 == self.size[i]);
        for y in 0..self.size[1] {
            for z in 0..self.size[2] {
                open.extend((0..self.size[0]).map(|x| [x, y, z]).filter(|place| edge(*place)));
            }
        }
        while let Some(place) = open.pop() {
            let index = self.index(place);
            if outside[index] || self.reached[index].is_some() {
                continue;
            }
            outside[index] = true;
            for axis in 0..3 {
                for step in [-1, 1] {
                    let mut next = place;
                    let Some(to) = place[axis].checked_add_signed(step).filter(|to| *to < self.size[axis])
                    else {
                        continue;
                    };
                    next[axis] = to;
                    open.push(next);
                }
            }
        }
        self.solid = outside.into_iter().map(|outside| !outside).collect();
        self.near = self.solid.clone();
        for y in 0..self.size[1] {
            for z in 0..self.size[2] {
                for x in 0..self.size[0] {
                    let place = [x, y, z];
                    let beside = (0..3).any(|axis| {
                        [-1, 1].into_iter().any(|step| {
                            let to = place[axis].checked_add_signed(step).filter(|to| *to < self.size[axis]);
                            to.is_some_and(|to| {
                                let mut next = place;
                                next[axis] = to;
                                self.solid[self.index(next)]
                            })
                        })
                    });
                    let index = self.index(place);
                    self.near[index] |= beside;
                }
            }
        }
    }

    /// The box of cells in or beside the model that holds the most cells which `left` still names, as its first and last cell.
    fn largest(&self, left: &[bool]) -> Option<([usize; 3], [usize; 3], usize)> {
        let [wide, high, deep] = self.size;
        let mut best: Option<([usize; 3], [usize; 3], usize)> = None;
        for low in 0..high {
            let mut whole = vec![true; wide * deep];
            let mut wanted = vec![0_usize; wide * deep];
            for top in low..high {
                for z in 0..deep {
                    for x in 0..wide {
                        let index = self.index([x, top, z]);
                        whole[z * wide + x] &= self.near[index];
                        wanted[z * wide + x] += usize::from(left[index]);
                    }
                }
                // Sums from the corner, to count any rectangle at once.
                let mut sums = vec![0_usize; (wide + 1) * (deep + 1)];
                for z in 0..deep {
                    for x in 0..wide {
                        let at = (z + 1) * (wide + 1) + x + 1;
                        sums[at] =
                            wanted[z * wide + x] + sums[at - 1] + sums[at - wide - 1] - sums[at - wide - 2];
                    }
                }
                let mut long = vec![0_usize; wide];
                for z in 0..deep {
                    for x in 0..wide {
                        long[x] = if whole[z * wide + x] { long[x] + 1 } else { 0 };
                    }
                    for x in 0..wide {
                        let mut least = usize::MAX;
                        for first in (0..=x).rev() {
                            least = least.min(long[first]);
                            if least == 0 {
                                break;
                            }
                            let from = z + 1 - least;
                            let count = sums[(z + 1) * (wide + 1) + x + 1] + sums[from * (wide + 1) + first]
                                - sums[(z + 1) * (wide + 1) + first]
                                - sums[from * (wide + 1) + x + 1];
                            if count > best.map_or(0, |best| best.2) {
                                best = Some(([first, low, from], [x, top, z], count));
                            }
                        }
                    }
                }
            }
        }
        best
    }

    /// How many cells of this box are among `these`.
    fn count(&self, first: [usize; 3], last: [usize; 3], these: &[bool]) -> usize {
        let row = |y: usize, z: usize| {
            let from = self.index([first[0], y, z]);
            these[from..=from + last[0] - first[0]].iter().filter(|cell| **cell).count()
        };
        (first[1]..=last[1])
            .flat_map(|y| (first[2]..=last[2]).map(move |z| (y, z)))
            .map(|(y, z)| row(y, z))
            .sum()
    }

    /// Without the outer layers that are mostly beside the model, such as the one below a table top.
    fn trimmed(&self, mut first: [usize; 3], mut last: [usize; 3]) -> ([usize; 3], [usize; 3]) {
        loop {
            let before = (first, last);
            for axis in 0..3 {
                for upper in [false, true] {
                    let (mut low, mut high) = (first, last);
                    if first[axis] == last[axis] {
                        continue;
                    }
                    if upper {
                        low[axis] = last[axis]
                    } else {
                        high[axis] = first[axis]
                    }
                    let all: usize = (0..3).map(|i| high[i] + 1 - low[i]).product();
                    if self.count(low, high, &self.solid) * 2 < all {
                        if upper { last[axis] -= 1 } else { first[axis] += 1 }
                    }
                }
            }
            if before == (first, last) {
                return before;
            }
        }
    }

    /// Whether the model goes on all around this spot, so that nobody can see or touch it.
    fn is_hidden(&self, at: Vec3) -> bool {
        let place = ((at - self.low) / self.cell).to_array();
        let place: [usize; 3] = std::array::from_fn(|i| (place[i].max(0.0) as usize).min(self.size[i] - 1));
        (0..3).all(|axis| {
            [-1, 1].into_iter().all(|step| {
                let to = place[axis].checked_add_signed(step).filter(|to| *to < self.size[axis]);
                to.is_some_and(|to| {
                    let mut next = place;
                    next[axis] = to;
                    self.solid[self.index(next)]
                })
            })
        })
    }

    /// The box around these cells, no larger than what the surface reaches in the outer ones.
    fn tight(&self, first: [usize; 3], last: [usize; 3]) -> [Vec3; 2] {
        let mut out = [[f32::MAX; 3], [f32::MIN; 3]];
        for y in first[1]..=last[1] {
            for z in first[2]..=last[2] {
                for x in first[0]..=last[0] {
                    let place = [x, y, z];
                    if !self.solid[self.index(place)] {
                        continue;
                    }
                    let cell = self.low + Vec3::from_array(place.map(|i| i as f32)) * self.cell;
                    let whole = [cell, cell + Vec3::new(self.cell, self.cell, self.cell)];
                    let [low, high] = self.reached[self.index(place)].unwrap_or(whole).map(|v| v.to_array());
                    for i in 0..3 {
                        out[0][i] = out[0][i].min(low[i]);
                        out[1][i] = out[1][i].max(high[i]);
                    }
                }
            }
        }
        out.map(Vec3::from_array)
    }
}

/// Metres from a point to the surface of the nearest box.
fn distance(all: &[[Vec3; 2]], at: Vec3) -> f32 {
    let mut inside = 0.0_f32;
    let mut near = f32::MAX;
    for [low, high] in all {
        let out = (*low - at).max(at - *high);
        let far = out.max(Vec3::ZERO).length();
        near = near.min(far);
        inside = inside.max(-out.x.max(out.y).max(out.z));
    }
    if near > 0.0 { near } else { inside }
}

/// `None` for a model without any size.
pub fn boxes(corners: &[Corner], order: &[u32], most: usize) -> Option<Boxes> {
    let grid = Grid::new(corners, order)?;
    let mut left = grid.solid.clone();
    let whole = left.iter().filter(|cell| **cell).count();
    let (mut all, mut done) = (Vec::new(), 0);
    while all.len() < most && (done as f32) < whole as f32 * ENOUGH {
        let Some((mut first, mut last, mut count)) = grid.largest(&left) else { break };
        let small = grid.trimmed(first, last);
        let fewer = grid.count(small.0, small.1, &left);
        // Every box has to bring something new, or this would never end.
        if fewer > 0 {
            (first, last, count) = (small.0, small.1, fewer);
        }
        for y in first[1]..=last[1] {
            for z in first[2]..=last[2] {
                for x in first[0]..=last[0] {
                    left[grid.index([x, y, z])] = false;
                }
            }
        }
        done += count;
        let [low, high] = grid.tight(first, last);
        // A sheet of paper has no thickness, but something has to be there.
        let thin = Vec3::new(0.005, 0.005, 0.005);
        let (middle, half) = ((low + high) * 0.5, ((high - low) * 0.5).max(thin));
        all.push([middle - half, middle + half]);
    }
    let mut off = Vec::new();
    points(corners, order, grid.cell, |at| {
        if !grid.is_hidden(at) {
            off.push(distance(&all, at));
        }
    });
    if off.is_empty() {
        off.push(0.0);
    }
    off.sort_unstable_by(f32::total_cmp);
    let off = [off[(off.len() - 1) * 95 / 100], off[off.len() - 1]];
    Some(Boxes { all, part: done as f32 / whole.max(1) as f32, off, model: [grid.low, grid.high] })
}

/// As `das_physics::Shapes` reads it.
pub fn write(out: &mut String, name: &str, boxes: &Boxes) {
    let _ = writeln!(out, "{name}");
    let [low, high] = boxes.model;
    let _ = writeln!(
        out,
        "  from {:.4} {:.4} {:.4} to {:.4} {:.4} {:.4}",
        low.x, low.y, low.z, high.x, high.y, high.z
    );
    for [low, high] in &boxes.all {
        let (at, size) = ((*low + *high) * 0.5, *high - *low);
        let _ = writeln!(
            out,
            "  box at {:.3} {:.3} {:.3} size {:.3} {:.3} {:.3}",
            at.x, at.y, at.z, size.x, size.y, size.z
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Twelve triangles around each of these boxes.
    fn made_of(all: &[[Vec3; 2]]) -> (Vec<Corner>, Vec<u32>) {
        let (mut corners, mut order) = (Vec::new(), Vec::new());
        for [low, high] in all {
            let first = corners.len() as u32;
            for i in 0..8 {
                let pick = |bit: u32, low: f32, high: f32| if i & bit == 0 { low } else { high };
                let at = Vec3::new(pick(1, low.x, high.x), pick(2, low.y, high.y), pick(4, low.z, high.z));
                corners.push(Corner { at, ..Corner::default() });
            }
            for [a, b, c, d] in
                [[0, 1, 3, 2], [4, 5, 7, 6], [0, 1, 5, 4], [2, 3, 7, 6], [0, 2, 6, 4], [1, 3, 7, 5]]
            {
                order.extend([a, b, c, a, c, d].map(|i: u32| first + i));
            }
        }
        (corners, order)
    }

    #[test]
    fn a_table_is_solid_where_it_is_and_open_below() {
        let leg = |x: f32, z: f32| [Vec3::new(x, 0.0, z), Vec3::new(x + 0.1, 0.75, z + 0.1)];
        let top = [Vec3::new(0.0, 0.7, 0.0), Vec3::new(1.6, 0.8, 0.8)];
        let table = [top, leg(0.0, 0.0), leg(1.5, 0.0), leg(0.0, 0.7), leg(1.5, 0.7)];
        let (corners, order) = made_of(&table);
        let found = boxes(&corners, &order, 24).unwrap();
        assert!(found.all.len() <= 8, "{} boxes for a table", found.all.len());
        // One cell is 1.6 m / 48.
        assert!(found.off[1] < 0.034, "{:?}", found.off);
        let inside = |at: Vec3| found.all.iter().any(|[low, high]| at.max(*low) == at && at.min(*high) == at);
        assert!(inside(Vec3::new(0.8, 0.75, 0.4)), "the top is solid");
        assert!(inside(Vec3::new(0.05, 0.3, 0.05)), "a leg is solid");
        for x in [0.3, 0.8, 1.3] {
            assert!(!inside(Vec3::new(x, 0.3, 0.4)), "one can crawl below it");
        }
        let low = found.all.iter().map(|b| b[0]).reduce(Vec3::min).unwrap();
        let high = found.all.iter().map(|b| b[1]).reduce(Vec3::max).unwrap();
        assert!((low - Vec3::ZERO).length() < 0.002 && (high - Vec3::new(1.6, 0.8, 0.8)).length() < 0.002);
    }

    #[test]
    fn a_flat_sheet_and_nothing_at_all_are_harmless() {
        let (corners, order) = made_of(&[[Vec3::ZERO, Vec3::new(2.0, 0.0, 1.0)]]);
        let found = boxes(&corners, &order, 24).unwrap();
        assert!(found.all.iter().all(|[low, high]| high.y - low.y >= 0.009));
        assert!(boxes(&[], &[], 24).is_none());
        let point = vec![Corner::default(); 3];
        assert!(boxes(&point, &[0, 1, 2], 24).is_none());
    }
}
