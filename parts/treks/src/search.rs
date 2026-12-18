//! The search itself, the same for rough and for exact ways.

use das_ground::Grid;
use das_math::{DVec3, cos, tan};
use das_movement::Legs;
use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap},
    hash::{BuildHasherDefault, Hasher},
};

/// A square of land. Which one depends on [`Terrain::grid`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Node {
    pub face: u8,
    pub x: i32,
    pub y: i32,
}

/// What is in one square.
#[derive(Clone, Copy, Debug, Default)]
pub struct Stand {
    /// Metres above the zero level.
    pub high: f32,
    /// How deep the water is there.
    pub water: f32,
    /// 1 for level ground, 0 for a wall.
    pub level: f32,
    pub blocked: bool,
}

pub trait Terrain {
    /// The grid of the land, and how many of its cells are along one side of a square.
    fn grid(&self) -> (&Grid, i32);
    fn look(&self, node: Node) -> Stand;
    /// Where somebody is who stands or swims in a square.
    fn place(&self, node: Node, stand: &Stand, body: &Body) -> DVec3 {
        let (zero, up) = node.middle(self);
        zero + up * f64::from(body.high(stand))
    }

    /// What it costs to go on to the square in the direction `way` of [`WAYS`], or `None` if one cannot.
    fn cost(&self, from: (Node, &Stand, DVec3), way: usize, to: (&Stand, DVec3), body: &Body) -> Option<f32> {
        let _ = way;
        body.step((from.1, from.2), to, self.drop())
    }

    /// Whether nothing thin stands between two points on the ground that are about a square apart.
    fn is_clear(&self, from: DVec3, to: DVec3) -> bool {
        let _ = (from, to);
        true
    }

    /// Whether the search has to stop for now, because it has looked at too much.
    fn is_tired(&self) -> bool {
        false
    }

    /// How far down one may go from one square to the next where it is too steep to walk.
    fn drop(&self) -> f32;
}

impl Node {
    pub fn at(terrain: &(impl Terrain + ?Sized), at: DVec3) -> Self {
        let (grid, side) = terrain.grid();
        let found = grid.locate(at);
        let part = |along: f64| (along / f64::from(side)).floor() as i32;
        Self { face: found.face, x: part(found.x), y: part(found.y) }
    }

    /// Its middle at the zero level, and the way up there.
    pub fn middle(self, terrain: &(impl Terrain + ?Sized)) -> (DVec3, DVec3) {
        let (grid, side) = terrain.grid();
        let part = |i: i32| (f64::from(i) + 0.5) * f64::from(side);
        grid.column(self.face, part(self.x), part(self.y))
    }

    /// The one next to it, also around the edge of a square of a planet. `None` where flat land ends.
    pub fn next(self, terrain: &(impl Terrain + ?Sized), x: i32, y: i32) -> Option<Self> {
        Self { x: self.x + x, y: self.y + y, ..self }.inside(terrain)
    }

    /// The same square under its right name, if it lies beyond the edge of a side of a planet.
    pub fn inside(self, terrain: &(impl Terrain + ?Sized)) -> Option<Self> {
        let (grid, side) = terrain.grid();
        let count = grid.cells / side;
        if (0..count).contains(&self.x) && (0..count).contains(&self.y) {
            return Some(self);
        }
        (grid.radius > 0.0).then(|| Self::at(terrain, self.middle(terrain).0))
    }
}

/// Metres between two points along the ground, within a few parts in a hundred. Through a planet it would be shorter.
pub fn apart(grid: &Grid, a: DVec3, b: DVec3) -> f64 {
    let straight = a.distance(b);
    if grid.radius <= 0.0 {
        return straight;
    }
    let part = (straight / (2.0 * grid.radius)).min(1.0);
    straight * (1.0 + (std::f64::consts::FRAC_PI_2 - 1.0) * part * part * part)
}

/// Numbers that are only looked up, never listed, so their order does not matter.
#[derive(Default)]
pub struct Mix(u64);

impl Hasher for Mix {
    fn finish(&self) -> u64 {
        self.0 ^ self.0 >> 29
    }
    fn write(&mut self, bytes: &[u8]) {
        bytes.iter().for_each(|byte| self.write_u64(u64::from(*byte)));
    }
    fn write_u8(&mut self, n: u8) {
        self.write_u64(u64::from(n));
    }
    fn write_i32(&mut self, n: i32) {
        self.write_u64(u64::from(n as u32));
    }
    fn write_u64(&mut self, n: u64) {
        self.0 = (self.0.rotate_left(23) ^ n).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    }
}

pub type Table<K, T> = HashMap<K, T, BuildHasherDefault<Mix>>;

pub struct Found {
    /// From the start to the end.
    pub nodes: Vec<Node>,
    pub arrives: bool,
    /// It stopped before it had looked everywhere.
    pub gave_up: bool,
    all: Table<Node, Known>,
}

impl Found {
    /// Whether it could get to a point, or right next to it.
    pub fn knows(&self, terrain: &impl Terrain, at: DVec3) -> bool {
        let node = Node::at(terrain, at);
        let close = WAYS.iter().filter_map(|(x, y)| node.next(terrain, *x, *y)).chain([node]);
        close.into_iter().any(|node| self.all.get(&node).is_some_and(|known| known.far < f32::MAX))
    }
}

pub const WAYS: [(i32, i32); 8] = [(1, 0), (0, 1), (-1, 0), (0, -1), (1, 1), (-1, 1), (-1, -1), (1, -1)];

struct Known {
    stand: Stand,
    /// Where it is, on the ground or on the water.
    at: DVec3,
    far: f32,
    before: Option<Node>,
    done: bool,
}

/// What somebody can do on land.
#[derive(Clone, Copy, Debug)]
pub struct Body {
    /// The deepest water it walks through, in metres.
    wades: f32,
    swims: bool,
    /// How far below the surface the feet of a swimmer are.
    hangs: f32,
    clings: bool,
    /// A step, and what it can jump onto.
    step: f32,
    jumps: f32,
    /// The steepest slope as metres up for each metre ahead, and as a [`Stand::level`].
    slope: f32,
    level: f32,
}

impl Body {
    /// `gravity` is in metres a second each second.
    pub fn new(legs: &Legs, gravity: f32) -> Self {
        // Not to the very limit, or a small bump would stop it.
        let most = legs.steepest.clamp(5.0, 80.0).to_radians() * 0.95;
        Self {
            wades: legs.height * 0.55,
            swims: legs.swim > 0.0,
            hangs: legs.height * das_movement::AFLOAT,
            clings: legs.clings,
            step: legs.step,
            // In whole decimetres, so that a planet's own bumps do not make a new kind of body.
            jumps: ((legs.jump * legs.jump / (2.0 * gravity.max(0.5))).min(6.0) * 8.0).round() * 0.1,
            slope: tan(most),
            level: cos(most),
        }
    }

    /// The same number for bodies that can do the same.
    pub fn kind(&self) -> u64 {
        let mut mix = Mix::default();
        for part in [self.wades, self.step, self.jumps, self.slope, self.level] {
            mix.write_u64(u64::from(part.to_bits()));
        }
        mix.write_u8(u8::from(self.swims) * 2 + u8::from(self.clings));
        mix.finish()
    }

    /// How high it can jump, in metres.
    pub fn reaches(&self) -> f32 {
        self.jumps
    }

    pub fn floats(&self, stand: &Stand) -> bool {
        self.swims && stand.water > self.wades
    }

    /// How far below that surface the feet are, in metres. 0 for whoever walks.
    pub fn sunk(&self, stand: &Stand) -> f32 {
        let swims = self.floats(stand) && !cfg!(fault = "swimmers_are_sent_into_the_air");
        if swims { self.hangs.min(stand.water) } else { 0.0 }
    }

    /// Where the feet of a walker or the surface above a swimmer are, in metres above the zero level.
    pub fn high(&self, stand: &Stand) -> f32 {
        stand.high + if self.floats(stand) { stand.water } else { 0.0 }
    }

    /// Whether it can stand there without sliding.
    pub fn holds(&self, stand: &Stand) -> bool {
        self.clings
            || self.floats(stand)
            || stand.level > self.level
            || cfg!(fault = "steep_slopes_are_crossed")
    }

    /// What it costs to go from one square to the next, in metres of level ground. `None` if it cannot.
    pub fn step(&self, a: (&Stand, DVec3), b: (&Stand, DVec3), drop: f32) -> Option<f32> {
        if b.0.blocked && !a.0.blocked || b.0.water > self.wades && !self.swims {
            return None;
        }
        let far = a.1.distance(b.1) as f32;
        if self.clings || cfg!(fault = "cliffs_are_stairs") {
            return Some(far);
        }
        let rise = self.high(b.0) - self.high(a.0);
        let flat = (far * far - rise * rise).max(0.01).sqrt();
        let slope = rise / flat;
        let mut cost = far * (1.0 + slope.max(0.0) * 1.5 + (-slope - 0.6).max(0.0));
        if !(self.holds(a.0) && self.holds(b.0)) {
            // Straight across a steep slope is level, but nobody can stand there. One only slides down, who knows where to.
            if slope > -0.5 {
                return None;
            }
            cost += far * 8.0;
        }
        if slope > self.slope && rise > self.step {
            if rise > self.jumps {
                return None;
            }
            cost += 8.0;
        } else if slope < -self.slope && -rise > drop {
            return None;
        }
        // Swimming takes much longer.
        Some(cost + if self.floats(b.0) { far * 4.0 } else { 0.0 })
    }
}

/// The cheapest way between two points, or as close as it gets.
pub fn search(
    terrain: &impl Terrain,
    from: DVec3,
    to: DVec3,
    near: f64,
    body: &Body,
    most: usize,
) -> Option<Found> {
    let mut all: Table<Node, Known> = Table::default();
    let mut open = BinaryHeap::new();
    let start = Node::at(terrain, from);
    let learn = |node: Node| {
        let stand = terrain.look(node);
        let (zero, up) = node.middle(terrain);
        Known {
            stand,
            at: zero + up * f64::from(body.high(&stand)),
            far: f32::MAX,
            before: None,
            done: false,
        }
    };
    // Heights are left out: what is above or below is no way ahead.
    let goal = Node::at(terrain, to);
    let end = learn(goal).at;
    let (grid, _) = terrain.grid();
    let guess = |at: DVec3| apart(grid, at, end) as f32;
    // Whole centimetres, so that the order never depends on rounding.
    let whole = |far: f32| (far * 100.0) as u32;
    let mut first = learn(start);
    // Whoever is there stands there, however steep it is.
    if !cfg!(fault = "nobody_gets_off_a_steep_slope") {
        first.stand.level = 1.0;
    }
    first.far = 0.0;
    let mut closest = (whole(guess(first.at)), start);
    open.push((Reverse(whole(guess(first.at))), start));
    all.insert(start, first);
    let mut arrived = None;
    let mut looked = 0;
    while let Some((_, node)) = open.pop() {
        let Some(known) = all.get_mut(&node).filter(|known| !known.done) else { continue };
        known.done = true;
        let (stand, at, far) = (known.stand, known.at, known.far);
        let left = guess(at);
        if node == goal || f64::from(left) <= near {
            arrived = Some(node);
            break;
        }
        closest = closest.min((whole(left), node));
        looked += 1;
        if looked >= most || terrain.is_tired() {
            break;
        }
        for (way, (x, y)) in WAYS.into_iter().enumerate() {
            let Some(next) = node.next(terrain, x, y) else { continue };
            let other = all.entry(next).or_insert_with(|| learn(next));
            if other.done {
                continue;
            }
            let Some(cost) = terrain.cost((node, &stand, at), way, (&other.stand, other.at), body) else {
                continue;
            };
            if far + cost < other.far && (stand.blocked || terrain.is_clear(at, other.at)) {
                (other.far, other.before) = (far + cost, Some(node));
                // A little greedy: nobody walks the very best way over hills.
                open.push((Reverse(whole(far + cost + guess(other.at) * 1.3)), next));
            }
        }
    }
    let mut nodes = vec![arrived.unwrap_or(closest.1)];
    while let Some(before) = all.get(nodes.last()?)?.before {
        nodes.push(before);
    }
    nodes.reverse();
    Some(Found { nodes, arrives: arrived.is_some(), gave_up: arrived.is_none() && !open.is_empty(), all })
}

/// Leaves out every corner that one can walk past in a straight line.
pub fn straighten(terrain: &impl Terrain, from: DVec3, nodes: &[Node], body: &Body) -> Vec<DVec3> {
    /// No straight piece is longer than so many squares.
    const LONGEST: usize = 16;
    let mut known: Table<Node, (Stand, DVec3)> = Table::default();
    let mut look = |node: Node| {
        *known.entry(node).or_insert_with(|| {
            let stand = terrain.look(node);
            (stand, terrain.place(node, &stand, body))
        })
    };
    let (grid, side) = terrain.grid();
    let pace = grid.cell * f64::from(side);
    let mut corners = Vec::new();
    let (mut at, mut i) = (from, 0);
    while i + 1 < nodes.len() {
        let mut best = i + 1;
        let mut length = 2;
        while length <= LONGEST && i + length < nodes.len() {
            let to = look(nodes[i + length]).1;
            let parts = (at.distance(to) / pace * 1.5).ceil().max(1.0) as i32;
            let mut before = look(nodes[i]);
            let mut last = at;
            let mut clear = true;
            for part in 1..=parts {
                let line = at + (to - at) * (f64::from(part) / f64::from(parts));
                let here = look(Node::at(terrain, line));
                let up = grid.up(line);
                let on = line + (up * (here.1 - line).narrow().dot(up)).wide();
                // Nor through water that the way goes around.
                let wet = here.0.water > body.wades && before.0.water <= body.wades;
                let same = here.1 == before.1;
                clear = !wet
                    && (before.0.blocked || terrain.is_clear(last, on))
                    && (same
                        || body.step((&before.0, before.1), (&here.0, here.1), terrain.drop()).is_some());
                if !clear {
                    break;
                }
                (before, last) = (here, on);
            }
            if !clear {
                break;
            }
            best = i + length;
            length *= 2;
        }
        i = best;
        let stand;
        (stand, at) = look(nodes[i]);
        corners.push(at - (grid.up(at) * body.sunk(&stand)).wide());
    }
    if corners.is_empty() {
        corners.extend(nodes.last().map(|node| {
            let (stand, at) = look(*node);
            at - (grid.up(at) * body.sunk(&stand)).wide()
        }));
    }
    corners
}
