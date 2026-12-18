//! Ways through caves and tunnels, where a column of land has more than one floor.
//!
//! Nothing knows the floors of a cave beforehand. So the search feels its way: from where somebody can stand to wherever a
//! step leads from there. What it finds is kept until somebody digs nearby. It ends at the goal, or where the sky is open.

use crate::{
    Close, DROP,
    search::{Body, Mix, Node, Stand, Table, Terrain, WAYS},
};
use das_math::{DVec3, Vec3};
use das_physics::Ground;
use std::{
    cell::{Cell, RefCell},
    cmp::Reverse,
    collections::BinaryHeap,
    hash::Hasher,
    sync::{Arc, Mutex, PoisonError},
};

/// Floors that are closer above each other than this are one, in metres.
const APART: f64 = 0.5;
/// A point is in a cave if there are so many metres of land over it.
const UNDER: f32 = 0.4;
/// The largest cave that is searched, in spots about a metre apart.
const MOST: usize = 5_000;

/// Somewhere to stand: a column, and which piece of its height.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Spot {
    node: Node,
    level: i32,
}

/// What does not change until somebody digs.
#[derive(Clone, Copy, Debug)]
pub struct Known {
    at: DVec3,
    /// 1 for level ground, 0 for a wall.
    level: f32,
    /// No land is over it.
    open: bool,
    /// Where a step leads to in each direction of [`WAYS`].
    next: [Option<Spot>; 8],
}

/// For a kind of body and a spot: after which changes that was, and what is there.
type Spots = Table<(u64, Spot), (u64, Arc<Known>)>;

/// Everything that is known about the caves of a land. It follows from the land alone.
#[derive(Debug, Default)]
pub struct Caves(Mutex<Spots>);

/// Where a way through a cave has to end.
#[derive(Clone, Copy, Debug)]
pub enum End {
    /// At this point.
    At(DVec3),
    /// Where the sky is open, best on the side of this point.
    Outside(DVec3),
}

/// What one question has looked at so far. It saves locks and asking for changes at every step.
pub type Near = Table<Spot, Option<Arc<Known>>>;

/// Finds ways for one body.
pub struct Under<'a> {
    pub close: &'a Close<'a>,
    pub body: &'a Body,
    pub caves: &'a Caves,
    /// How many spots may still be looked at.
    pub left: Cell<u32>,
    pub near: RefCell<Near>,
}

impl Under<'_> {
    /// Whether a point is in a cave: land is over it, but it is not inside the land itself, as somebody is for a moment who
    /// takes a straight line over a hill unseen.
    pub fn covers(&self, at: DVec3) -> bool {
        let up = self.close.shell.field().grid.up(at);
        let over = (self.close.shell.open_surface(at) - at).narrow().dot(up);
        over > UNDER && self.close.shell.distance(at).0 > -0.25 && !cfg!(fault = "caves_have_no_ways")
    }

    pub fn is_tired(&self) -> bool {
        self.left.get() == 0
    }

    /// The ground below a point, at most so many metres further down.
    fn floor(&self, from: DVec3, most: f32) -> Option<DVec3> {
        let up = self.close.shell.field().grid.up(from);
        let free = |down: f32| self.close.shell.distance(from - (up * down).wide()).0;
        let (mut down, mut open) = (0.0_f32, 0.0_f32);
        if free(0.0) <= 0.0 {
            return None;
        }
        for _ in 0..24 {
            let far = free(down);
            if far <= 0.01 {
                let (mut open, mut solid) = (open, down + 0.02);
                for _ in 0..6 {
                    let half = (open + solid) * 0.5;
                    if free(half) > 0.0 { open = half } else { solid = half }
                }
                return Some(from - (up * open).wide());
            }
            if down >= most {
                return None;
            }
            open = down;
            down = (down + (far * 0.9).max(0.05)).min(most);
        }
        None
    }

    /// The spot whose floor is this one.
    fn spot(&self, node: Node, floor: DVec3) -> Spot {
        let (zero, up) = node.middle(self.close);
        Spot { node, level: ((floor - zero).dot(up) / APART).floor() as i32 }
    }

    /// Whether somebody can stand with their feet at a point without touching the walls or the roof.
    fn has_room(&self, at: DVec3) -> bool {
        let legs = self.close.legs;
        let up = self.close.shell.field().grid.up(at);
        let low = legs.step + legs.radius + 0.1;
        let high = (legs.height - legs.radius).max(low);
        [low, (low + high) * 0.5, high].into_iter().all(|high| {
            let free = self.close.shell.distance(at + (up * high).wide()).0;
            free > legs.radius * 0.97 || cfg!(fault = "people_squeeze_through_cracks")
        })
    }

    /// Whether the whole body fits everywhere between two floors beside each other.
    fn is_open(&self, a: DVec3, b: DVec3) -> bool {
        // Over a ledge the feet are as high as its edge.
        let up = self.close.shell.field().grid.up(a);
        let rise = (b - a).narrow().dot(up);
        let (low, high) = (a + (up * rise.max(0.0)).wide(), b + (up * (-rise).max(0.0)).wide());
        self.close.is_clear(a, b)
            && [0.3, 0.6].into_iter().all(|part| {
                let straight = a + (b - a) * part;
                let over = low + (high - low) * part;
                self.has_room(straight) || self.has_room(over)
            })
    }

    /// Where somebody ends up who goes on from a spot to a column beside it.
    fn step_to(&self, at: DVec3, node: Node) -> Option<(Spot, DVec3)> {
        let (zero, up) = node.middle(self.close);
        // From as high as one can jump, if there is no roof before that.
        let own = (at - zero).dot(up);
        let highest = self.body.reaches().max(self.close.legs.step);
        let starts = [highest, highest * 0.5, self.close.legs.step + 0.1];
        let floor = starts.into_iter().find_map(|high| {
            let from = zero + up * (own + f64::from(high));
            self.floor(from, high + DROP).filter(|floor| self.has_room(*floor))
        })?;
        self.is_open(at, floor).then(|| (self.spot(node, floor), floor))
    }

    fn know(&self, spot: Spot) -> Option<Arc<Known>> {
        if let Some(known) = self.near.borrow().get(&spot) {
            return known.clone();
        }
        // What others found out before does not count, or the answer would come at another time.
        self.left.set(self.left.get().saturating_sub(1));
        let known = self.look_up(spot);
        self.near.borrow_mut().insert(spot, known.clone());
        known
    }

    fn look_up(&self, spot: Spot) -> Option<Arc<Known>> {
        let (zero, up) = spot.node.middle(self.close);
        let shell = self.close.shell;
        let top = zero + up * (f64::from(spot.level + 1) * APART + 0.05);
        let changes = if shell.is_untouched() { 0 } else { shell.changes_near(top, 5.0) };
        let legs = self.close.legs;
        let mut kind = Mix::default();
        kind.write_u64(self.body.kind());
        kind.write_u64(u64::from(legs.radius.to_bits()) << 32 | u64::from(legs.height.to_bits()));
        let key = (kind.finish(), spot);
        let known = self.caves.0.lock().unwrap_or_else(PoisonError::into_inner).get(&key).cloned();
        if let Some((then, known)) = known
            && (then == changes || cfg!(fault = "tunnels_are_forgotten_too_late"))
        {
            return Some(known);
        }
        // From the spot alone, so that it does not matter from where somebody came here first.
        let at = self.floor(top, APART as f32 + 0.1)?;
        let grid = &shell.field().grid;
        let next = WAYS.map(|(x, y)| {
            let node = spot.node.next(self.close, x, y)?;
            self.step_to(at, node).map(|(spot, _)| spot)
        });
        let up = grid.up(at);
        let level = shell.distance(at).1.dot(up);
        let open = (shell.open_surface(at) - at).narrow().dot(up) < 0.3;
        let new = Arc::new(Known { at, level, open, next });
        let mut all = self.caves.0.lock().unwrap_or_else(PoisonError::into_inner);
        all.insert(key, (changes, new.clone()));
        Some(new)
    }

    /// Water comes and goes without anybody digging, so it is asked for each time.
    fn stand(&self, known: &Known) -> Stand {
        let water = self.close.shell.water_over(known.at).unwrap_or(0.0).max(0.0);
        Stand { high: 0.0, water, level: known.level, blocked: false }
    }

    /// Whether one can walk away from a spot under the open sky. The bottom of a pit is still part of the cave.
    fn is_mouth(&self, known: &Known) -> bool {
        let good = |known: &Known| known.open && (known.level > 0.8 || self.body.floats(&self.stand(known)));
        if cfg!(fault = "a_pit_is_a_way_out") {
            return known.open;
        }
        let around = || known.next.iter().flatten().filter_map(|next| self.know(*next));
        good(known) && around().filter(|next| good(next)).count() >= 7
    }

    /// Where somebody is there: on the floor, or at the surface.
    fn top(&self, known: &Known) -> (DVec3, Vec3, Stand) {
        let stand = self.stand(known);
        let up = self.close.shell.field().grid.up(known.at);
        (known.at + (up * self.body.high(&stand)).wide(), up, stand)
    }

    fn feet(&self, known: &Known) -> DVec3 {
        let (top, up, stand) = self.top(known);
        top - (up * self.body.sunk(&stand)).wide()
    }

    /// The way from one point to an end, and whether it gets there. If somebody comes `back` along it, every step has to work
    /// the other way round. `None` if one cannot even stand at its start.
    pub fn find(&self, from: DVec3, end: End, near: f64, back: bool) -> Option<(Vec<DVec3>, bool)> {
        struct Seen {
            far: f32,
            before: Option<Spot>,
            done: bool,
        }
        let grid = &self.close.shell.field().grid;
        let start = {
            let up = grid.up(from);
            let water = self.close.shell.water_over(from).unwrap_or(0.0).max(0.0);
            // Whoever swims may have deep water below.
            let deep = if water > 0.0 { 20.0 } else { 3.0 };
            let floor = self.floor(from + (up * 0.3).wide(), deep)?;
            // Its column may have no floor right there, as beside a wall.
            let own = Node::at(self.close, from);
            let mut around = WAYS.iter().filter_map(|(x, y)| own.next(self.close, *x, *y));
            let first = self.step_to(floor, own).filter(|(spot, _)| self.know(*spot).is_some());
            first.or_else(|| around.find_map(|node| self.step_to(floor, node)))?.0
        };
        let goal = match end {
            End::At(at) | End::Outside(at) => at,
        };
        let guess = |at: DVec3| at.distance(goal) as f32;
        let whole = |far: f32| (far * 100.0) as u32;
        let mut all: Table<Spot, Seen> = Table::default();
        let mut open = BinaryHeap::new();
        let mut closest = (u32::MAX, start);
        let mut arrived = None;
        all.insert(start, Seen { far: 0.0, before: None, done: false });
        open.push((Reverse(0_u32), start));
        let mut looked = 0;
        while let Some((_, spot)) = open.pop() {
            let Some(seen) = all.get_mut(&spot).filter(|seen| !seen.done) else { continue };
            seen.done = true;
            let far = seen.far;
            let Some(known) = self.know(spot) else { continue };
            if looked > 0 && self.close.is_built_on(known.at, grid.up(known.at)) {
                continue;
            }
            // Whoever is on the slope down to a cave need not go back up to its mouth first.
            let is_there = self.feet(&known).distance(goal).min(known.at.distance(goal)) <= near.max(1.0);
            let is_end = is_there || matches!(end, End::Outside(_)) && self.is_mouth(&known);
            closest = closest.min((whole(guess(known.at)), spot));
            if is_end {
                arrived = Some(spot);
                break;
            }
            looked += 1;
            if looked >= MOST || self.is_tired() {
                break;
            }
            let mut stand = self.stand(&known);
            if looked == 1 && !cfg!(fault = "nobody_gets_off_a_steep_slope") {
                // Whoever is there stands there, however steep it is.
                stand.level = 1.0;
            }
            for next in known.next.into_iter().flatten() {
                if all.get(&next).is_some_and(|seen| seen.done) {
                    continue;
                }
                let Some(other) = self.know(next) else { continue };
                let (up, there) = (grid.up(known.at), self.stand(&other));
                let there = Stand { high: (other.at - known.at).narrow().dot(up), ..there };
                let (a, b) = ((&stand, self.top(&known).0), (&there, self.top(&other).0));
                let cost = if back { self.body.step(b, a, DROP) } else { self.body.step(a, b, DROP) };
                let Some(cost) = cost.map(|cost| far + cost) else { continue };
                let seen = all.entry(next).or_insert(Seen { far: f32::MAX, before: None, done: false });
                if cost < seen.far {
                    (seen.far, seen.before) = (cost, Some(spot));
                    open.push((Reverse(whole(cost + guess(other.at))), next));
                }
            }
        }
        let mut spots = vec![arrived.unwrap_or(closest.1)];
        while let Some(before) = all.get(spots.last()?)?.before {
            spots.push(before);
        }
        spots.reverse();
        let points: Vec<Arc<Known>> = spots.iter().filter_map(|spot| self.know(*spot)).collect();
        Some((self.straighten(&points), arrived.is_some()))
    }

    /// Leaves out every point that one can walk past in a straight line. Keeps the first one.
    fn straighten(&self, points: &[Arc<Known>]) -> Vec<DVec3> {
        let wet = |known: &Arc<Known>| self.body.floats(&self.stand(known));
        let mut out: Vec<DVec3> = points.first().map(|first| self.feet(first)).into_iter().collect();
        let mut i = 0;
        while i + 1 < points.len() {
            let mut best = i + 1;
            for length in [2, 4, 8, 12] {
                if i + length >= points.len()
                    || points[i..=i + length].iter().any(wet)
                    || !self.is_straight(points[i].at, points[i + length].at)
                {
                    break;
                }
                best = i + length;
            }
            i = best;
            out.push(self.feet(&points[i]));
        }
        out
    }

    fn is_straight(&self, from: DVec3, to: DVec3) -> bool {
        let parts = (from.distance(to) * 2.0).ceil().max(1.0) as i32;
        let step = self.close.legs.step;
        let mut before = from;
        (1..=parts).all(|part| {
            let line = from + (to - from) * (f64::from(part) / f64::from(parts));
            let up = self.close.shell.field().grid.up(line);
            // From one floor to the next, or it would count on a bridge that is not there.
            let line = line + (up * (before - line).narrow().dot(up)).wide();
            let floor = self.floor(line + (up * (step + 0.1)).wide(), step * 2.0 + 0.2);
            let good = floor.is_some_and(|floor| {
                let level = self.close.shell.distance(floor).1.dot(up);
                let stand = Stand { level, ..Stand::default() };
                let good =
                    self.body.holds(&stand) && self.has_room(floor) && self.close.is_clear(before, floor);
                before = floor;
                good
            });
            good && (part < parts || before.distance(to) < 1.0)
        })
    }
}
