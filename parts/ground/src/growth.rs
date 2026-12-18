//! What stands on the ground by itself: trees, bushes and stones.
//!
//! Nobody stores or sends them. Both sides work out the same ones from the recipe, and only those that somebody took
//! away are written down.

use crate::{Exposed, Field, Growth, Matter, columns::soft, layer, noise::dice, scans::Scan};
use das_math::{DVec3, Quat, Vec3, cos};
use std::{
    collections::HashMap,
    sync::{Arc, Mutex, PoisonError},
};

/// One tree, bush or stone.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Grown {
    /// Which line of the recipe it comes from, from 0.
    pub which: u16,
    /// What the game calls it. See [`Growth::number`].
    pub number: u16,
    /// Where it comes out of the ground, in the place of the land.
    pub foot: DVec3,
    /// Straight up from there, or for what lies down, straight out of the ground.
    pub up: Vec3,
    /// How large it is, compared with the recipe.
    pub size: f32,
    /// How far it is turned around `up`, in radians.
    pub turn: f32,
    /// A number of its own, to choose what it looks like.
    pub form: u32,
}

/// The part of it that nothing gets through.
#[derive(Clone, Debug)]
pub(crate) enum Stem {
    /// A post, or a log.
    Round {
        foot: Vec3,
        up: Vec3,
        tall: f32,
        radius: f32,
    },
    Scan {
        foot: Vec3,
        turn: Quat,
        size: f32,
        scan: Arc<Scan>,
    },
}

impl Stem {
    /// `origin` is what the other points are measured from.
    pub fn of(grown: &Grown, field: &Field, origin: DVec3) -> Self {
        let growth = &field.recipe().growths[usize::from(grown.which)];
        if let Some(scan) = field.scan(grown) {
            let turn = grown.stands() * scan.turn();
            return Self::Scan {
                foot: (grown.foot - origin).narrow(),
                turn,
                size: grown.size,
                scan: scan.clone(),
            };
        }
        let radius = growth.trunk * grown.size;
        #[cfg(not(fault = "logs_stand_up"))]
        if growth.long > 0.0 {
            let along = grown.stands().turn(Vec3::X);
            let half = (growth.long * grown.size * 0.5 - radius).max(0.0);
            // It has sunk in a little.
            let foot = (grown.foot - origin).narrow() + grown.up * (radius * 0.7) - along * half;
            return Self::Round { foot, up: along, tall: half * 2.0, radius };
        }
        // The end is round, so the line inside is shorter.
        let tall = (growth.tall * grown.size - radius).max(0.0);
        Self::Round { foot: (grown.foot - origin).narrow(), up: grown.up, tall, radius }
    }

    /// Metres from it, and the way out.
    pub fn distance(&self, at: Vec3) -> (f32, Vec3) {
        match self {
            Self::Round { foot, up, tall, radius } => {
                let off = at - *foot;
                let out = off - *up * off.dot(*up).clamp(0.0, *tall);
                (out.length() - radius, out.direction_or(*up))
            }
            Self::Scan { foot, turn, size, scan } => {
                let here = turn.inverse().turn(at - *foot) * (1.0 / size);
                let (far, way) = scan.distance(here, EXACT / size);
                (far * size, turn.turn(way))
            }
        }
    }
}

/// Physics wants to know how far things are within a metre.
const EXACT: f32 = 1.0;

/// Spots along the side of what is worked out together.
const BLOCK: i64 = 4;

/// So many blocks are kept at the most. A walk through a wood needs a few hundred.
const KEPT: usize = 4096;

/// A line of the recipe, a face, and which block of it.
type BlockKey = (usize, u8, [i64; 2]);
/// Everything in it, and where on the face each stands.
type Block = Arc<[([f64; 2], Grown)]>;

/// Blocks that were worked out before. All pieces of ground next to each other ask for the same ones, and a block is
/// always the same, so this only saves time.
#[derive(Clone, Debug, Default)]
pub(crate) struct Blocks(Arc<Mutex<HashMap<BlockKey, Block>>>);

impl Blocks {
    fn get(&self, key: BlockKey, find: impl FnOnce() -> Vec<([f64; 2], Grown)>) -> Block {
        #[cfg(fault = "kept_trees_forget_their_face")]
        let key = (key.0, 0, key.2);
        if let Some(known) = self.0.lock().unwrap_or_else(PoisonError::into_inner).get(&key) {
            return known.clone();
        }
        // Not while it is locked: others can go on, and at worst two find the same.
        let found: Block = find().into();
        let mut all = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if all.len() >= KEPT {
            all.clear();
        }
        all.insert(key, found.clone());
        found
    }
}

/// How much of the ground around its foot has to be whole.
pub(crate) const ROOTS: f32 = 0.15;

impl Field {
    /// Everything of one line of the recipe that stands between two columns of a face. A thing belongs to exactly one
    /// column, so pieces next to each other have all of them together, and none twice. What people did since is not in
    /// here. See [`Shell::grown`](crate::Shell::grown).
    pub fn grown(&self, which: usize, face: u8, first: [i32; 2], end: [i32; 2]) -> Vec<Grown> {
        let Some(growth) = self.recipe().growths.get(which) else { return Vec::new() };
        let step = f64::from(growth.every) / self.grid.cell;
        let end = end.map(|end| f64::from(end.min(self.grid.cells)));
        let first = first.map(|first| f64::from(first.max(0)));
        let blocks = |axis: usize| {
            let block = |at: f64| (at / (step * BLOCK as f64)).floor() as i64;
            block(first[axis])..=block(end[axis])
        };
        let mut out = Vec::new();
        for y in blocks(1) {
            for x in blocks(0) {
                #[cfg(not(fault = "trees_depend_on_who_asks"))]
                let found = self.blocks.get((which, face, [x, y]), || {
                    self.block(which, growth, face, [x, y], [[0.0; 2], [f64::from(self.grid.cells); 2]])
                });
                #[cfg(fault = "trees_depend_on_who_asks")]
                let found = self.block(which, growth, face, [x, y], [first, end]);
                let within = |x: f64, axis: usize| x >= first[axis] && x < end[axis];
                out.extend(found.iter().filter(|(at, _)| within(at[0], 0) && within(at[1], 1)).copied());
            }
        }
        out.into_iter().map(|(_, grown)| grown).collect()
    }

    /// Always works out a whole block, because rounding depends on what is worked out together. So everyone gets the
    /// same to the last bit, whichever part they asked for.
    fn block(
        &self,
        which: usize,
        growth: &Growth,
        face: u8,
        [x, y]: [i64; 2],
        [first, end]: [[f64; 2]; 2],
    ) -> Vec<([f64; 2], Grown)> {
        let seed = self.recipe().land.seed.wrapping_mul(0x9E37_79B1)
            ^ (which as u32 + 1).wrapping_mul(0xC2B2_AE35)
            ^ u32::from(face) << 24;
        let step = f64::from(growth.every) / self.grid.cell;
        // First where they would like to be, because the height of the ground costs far more than that.
        let mut wishes: Vec<([f64; 2], [f32; 4], [f32; 4])> = Vec::with_capacity((BLOCK * BLOCK) as usize);
        for j in y * BLOCK..(y + 1) * BLOCK {
            for i in x * BLOCK..(x + 1) * BLOCK {
                let own = dice([i, j, 0], seed);
                let place = |i: i64, part: f32| (i as f64 + 0.1 + 0.8 * f64::from(part)) * step;
                let at = [place(i, own[0]), place(j, own[1])];
                if (0..2).all(|axis| at[axis] >= first[axis] && at[axis] < end[axis]) {
                    wishes.push((at, own, dice([i, j, 1], seed)));
                }
            }
        }
        let Some((at, ..)) = wishes.first() else { return Vec::new() };
        let origin = self.grid.column(face, at[0], at[1]).0;
        let zero = |at: &[f64; 2], side: [f64; 2]| {
            (self.grid.column(face, at[0] + side[0], at[1] + side[1]).0 - origin).narrow()
        };
        if growth.share < 1.0 {
            let points: Vec<Vec3> = wishes.iter().map(|(at, ..)| zero(at, [0.0; 2])).collect();
            let patches = self.patches(origin, &points, growth.parts, seed);
            let limit = crate::columns::limit_for(growth.share);
            let mut patches = patches.into_iter();
            // Fewer and fewer towards the edge of a wood.
            wishes
                .retain(|(.., more)| soft(limit - 0.1, limit + 0.1, patches.next().unwrap_or(0.0)) > more[0]);
        }
        // Three points each: how high it is, and how steep.
        let sides = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]];
        let points: Vec<Vec3> = wishes.iter().flat_map(|(at, ..)| sides.map(|side| zero(at, side))).collect();
        let heights = self.heights(origin, &points, self.grid.cell as f32 * 2.0);
        let steepest = cos(growth.steepest.to_radians());
        let mut out = Vec::with_capacity(wishes.len());
        let mut spots = Vec::with_capacity(wishes.len());
        for (index, (at, [_, _, size, turn], more)) in wishes.iter().enumerate() {
            let height = heights[index * 3];
            if height < growth.low || height > growth.high {
                continue;
            }
            let (zero, up) = self.grid.column(face, at[0], at[1]);
            let up = up.narrow();
            let on = |i: usize| points[index * 3 + i] + up * heights[index * 3 + i];
            let normal = (on(2) - on(0)).cross(on(1) - on(0)).direction_or(up);
            let level = normal.dot(up);
            if level < steepest {
                continue;
            }
            let foot = zero + up.wide() * f64::from(height);
            // Nothing stands in a river.
            let wet = |water: crate::river::Water| water.far < water.half + growth.wide() + 0.3;
            if self.river_at(foot).is_some_and(wet) || self.is_kept_free(foot, growth.is_solid()) {
                continue;
            }
            let grown = Grown {
                which: which as u16,
                number: growth.number,
                foot,
                up: if growth.long > 0.0 { normal } else { up },
                // Large ones are rarer.
                size: growth.smallest + (growth.largest - growth.smallest) * size * size,
                turn: turn * std::f32::consts::TAU,
                form: (more[1] * 65_536.0) as u32,
            };
            out.push((*at, grown));
            spots.push((Exposed { at: foot, level, height, depth: 0.0 }, more[2]));
        }
        self.keep_where_it_likes(growth, &mut out, &spots);
        out
    }

    /// Around a flat place, room was made for a building or a landing. Trees would only be in the way there, and
    /// under a floor bushes are too.
    fn is_kept_free(&self, foot: DVec3, solid: bool) -> bool {
        self.recipe().layers.iter().filter(|step| step.kind == layer::FLAT).any(|step| {
            let bare = if cfg!(fault = "bushes_grow_through_floors") { 0.0 } else { step.bare };
            let free = if solid { bare.max(step.reach * 0.4) } else { bare };
            foot.distance(step.at.wide()) < f64::from(free)
        })
    }

    fn keep_where_it_likes<T>(&self, growth: &Growth, out: &mut Vec<T>, spots: &[(Exposed, f32)]) {
        let (exposed, chances): (Vec<Exposed>, Vec<f32>) = spots.iter().copied().unzip();
        let hollow = self.hollow_below(&exposed);
        let wanted = |matter: &Matter| matter.number == growth.matter;
        let on = self.recipe().matters.iter().position(wanted);
        let shares = if growth.matter > 0 { self.shares(&exposed, &[]) } else { Vec::new() };
        let mut index = 0;
        out.retain(|_| {
            let i = index;
            index += 1;
            let likes = growth.matter == 0 || on.is_some_and(|on| shares[i][on] > 0.3 + 0.5 * chances[i]);
            likes && !hollow[i]
        });
    }
}

impl Growth {
    /// Whether anything bumps into it.
    pub fn is_solid(&self) -> bool {
        self.trunk > 0.0
    }

    /// How far its solid part reaches from its foot, over the ground.
    pub(crate) fn wide(&self) -> f32 {
        self.trunk.max(self.long * 0.5) * self.largest
    }
}
