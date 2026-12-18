//! What is known about whole lands, and the rough ways over them.
//!
//! For ways of up to about a kilometre the land is seen as squares of some 4 m. Which of them one can really walk between is
//! worked out once from the ground every metre, and kept until somebody digs there. Beyond that, larger squares do.

use crate::caves::Caves;
use crate::search::{Body, Found, Node, Stand, Table, Terrain, WAYS, apart, search, straighten};
use das_entity::{Derived, Entity, World};
use das_ground::{Field, Grid, Lands, Shell};
use das_math::{DVec3, Vec3};
use das_paths::Way;
use das_physics::Ground;
use std::{
    cell::{Cell, RefCell},
    cmp::Reverse,
    collections::{BTreeMap, BinaryHeap},
    sync::{Arc, Mutex, PoisonError},
};

/// Points along one side of a square of the known land. They are [`FINE`](crate::FINE) apart.
const POINTS: i32 = 4;
/// Metres of a way that are found in squares whose connections are known.
pub const KNOWN: f64 = 700.0;
/// A way over larger squares is at least so many of them long.
const LONG: f64 = 220.0;
/// Points along one side of what is worked out at once.
const PATCH: i32 = 16;
const MOST: usize = 9_000;

/// What is at one point: the ground there, where that is, and the way up.
type Point = (Stand, DVec3, Vec3);
/// All points of one patch, and after which changes that was.
type Patch = (u64, Arc<Vec<Point>>);
type Patches = Table<(i32, u8, i32, i32), Patch>;
type Squares = Table<(u64, Node), (u64, Arc<Square>)>;

/// Everything somebody needed to know before, for each land. It follows from the land alone, so it does not matter who
/// asked first.
#[derive(Debug, Default)]
pub struct Heights {
    lands: BTreeMap<Entity, (Arc<Field>, Kept)>,
}

#[derive(Debug, Default)]
struct Kept {
    patches: Mutex<Patches>,
    squares: Mutex<Squares>,
    caves: Caves,
}

impl Derived for Heights {
    fn refresh(&mut self, world: &World) {
        let Some(lands) = world.derived_before::<Lands>() else { return };
        self.lands.retain(|place, (field, _)| {
            lands.of(*place).is_some_and(|shell| Arc::ptr_eq(field, shell.field()))
        });
        for (place, shell) in lands.all() {
            self.lands.entry(place).or_insert_with(|| (shell.field().clone(), Kept::default()));
        }
    }
}

impl Heights {
    pub(crate) fn caves(&self, place: Entity) -> Option<&Caves> {
        self.lands.get(&place).map(|(_, kept)| &kept.caves)
    }

    /// The land of a place for one kind of body. `None` if nobody has looked at the place yet.
    pub(crate) fn of<'a>(
        &'a self,
        place: Entity,
        shell: &'a Shell,
        body: &Body,
        pace: i32,
    ) -> Option<Known<'a>> {
        let (_, kept) = self.lands.get(&place)?;
        let side = pace.min(shell.field().grid.cells / POINTS).max(1);
        let untouched = shell.is_untouched();
        let open = Open { kept, shell, side, untouched, near: RefCell::default() };
        Some(Known {
            open,
            body: *body,
            kind: body.kind(),
            shut: Vec::new(),
            near: RefCell::default(),
            spots: RefCell::default(),
            left: Cell::new(u32::MAX),
        })
    }
}

/// The ground without trunks and buildings, in squares of any size. Holes count where the squares are small.
struct Open<'a> {
    kept: &'a Kept,
    shell: &'a Shell,
    side: i32,
    untouched: bool,
    /// What this question has used so far. It saves asking for changes and locks at every step.
    near: RefCell<Table<(u8, i32, i32), Patch>>,
}

impl Terrain for Open<'_> {
    fn grid(&self) -> (&Grid, i32) {
        (&self.shell.field().grid, self.side)
    }

    fn drop(&self) -> f32 {
        crate::DROP
    }

    fn look(&self, node: Node) -> Stand {
        self.point(node).0
    }

    fn place(&self, node: Node, stand: &Stand, body: &Body) -> DVec3 {
        let (_, at, up) = self.point(node);
        at + (up * (body.high(stand) - stand.high)).wide()
    }
}

impl Open<'_> {
    fn point(&self, node: Node) -> Point {
        let inside = |along: i32| along.rem_euclid(PATCH) as usize;
        self.patch(node).1[inside(node.y) * PATCH as usize + inside(node.x)]
    }

    fn patch(&self, node: Node) -> Patch {
        let patch = |along: i32| along.div_euclid(PATCH);
        let near = (node.face, patch(node.x), patch(node.y));
        if let Some(known) = self.near.borrow().get(&near) {
            return known.clone();
        }
        let key = (self.side, near.0, near.1, near.2);
        let changes = self.changes(node);
        let known = self.kept.patches.lock().unwrap_or_else(PoisonError::into_inner).get(&key).cloned();
        // Two may work out the same one at once. Both get the same.
        let patch = known.filter(|(then, _)| *then == changes).map_or_else(
            || {
                let new = Arc::new(self.work_out(key, changes != 0));
                let mut all = self.kept.patches.lock().unwrap_or_else(PoisonError::into_inner);
                all.insert(key, (changes, new.clone()));
                new
            },
            |(_, patch)| patch,
        );
        self.near.borrow_mut().insert(near, (changes, patch.clone()));
        (changes, patch)
    }

    /// Another number after each time somebody dug or filled in the patch around a point. 0 if nobody did.
    fn changes(&self, node: Node) -> u64 {
        let grid = &self.shell.field().grid;
        let wide = f64::from(PATCH * self.side) * grid.cell;
        if self.untouched || wide > 100.0 || cfg!(fault = "holes_are_not_on_the_map") {
            return 0;
        }
        let middle = |along: i32| f64::from((along.div_euclid(PATCH) * PATCH + PATCH / 2) * self.side);
        let (zero, _) = grid.column(node.face, middle(node.x), middle(node.y));
        self.shell.changes_near(self.shell.first_surface(zero), wide)
    }

    fn work_out(&self, (side, face, x, y): (i32, u8, i32, i32), changed: bool) -> Vec<Point> {
        let field = self.shell.field();
        let first = |along: i32| along * PATCH * side + side / 2;
        let found = field.columns(face, [first(x), first(y)], side, PATCH as usize, PATCH as usize);
        (0..found.rise.len())
            .map(|i| {
                let mut at = found.origin + (found.foot[i] + found.up[i] * found.rise[i]).wide();
                let mut high = found.base as f32 + found.rise[i];
                let mut level = found.tilt[i];
                if changed {
                    let open = self.shell.open_surface(at);
                    let deeper = (open - at).narrow().dot(found.up[i]);
                    if deeper.abs() > 0.1 {
                        (at, high) = (open, high + deeper);
                        level = self.shell.distance(open).1.dot(found.up[i]);
                    }
                }
                let water = self.shell.water_over(at).unwrap_or(0.0).max(0.0);
                (Stand { high, water, level, blocked: false }, at, found.up[i])
            })
            .collect()
    }
}

/// One square of the known land.
#[derive(Clone, Copy, Debug)]
struct Square {
    stand: Stand,
    /// Where one stands best in it.
    at: DVec3,
    /// What it costs to get to where one stands best in each square around it, in the order of [`WAYS`].
    costs: [f32; 8],
}

/// Squares of which it is known where one can walk between them.
pub struct Known<'a> {
    open: Open<'a>,
    body: Body,
    kind: u64,
    shut: Vec<Node>,
    near: RefCell<Table<Node, Arc<Square>>>,
    spots: RefCell<Table<Node, (Stand, DVec3)>>,
    /// How much may still be looked at.
    left: Cell<u32>,
}

impl Terrain for Known<'_> {
    fn grid(&self) -> (&Grid, i32) {
        (self.open.grid().0, self.open.side * POINTS)
    }

    fn drop(&self) -> f32 {
        crate::DROP
    }

    fn look(&self, node: Node) -> Stand {
        Stand { blocked: self.shut.contains(&node), ..self.square(node).stand }
    }

    fn place(&self, node: Node, _: &Stand, _: &Body) -> DVec3 {
        self.square(node).at
    }

    fn is_tired(&self) -> bool {
        self.left.get() == 0
    }

    fn cost(&self, from: (Node, &Stand, DVec3), way: usize, to: (&Stand, DVec3), _: &Body) -> Option<f32> {
        let cost = self.square(from.0).costs[way];
        (cost < f32::MAX && !to.0.blocked).then_some(cost)
    }
}

/// The points of the known land, for straight pieces that keep out of what is shut.
struct Around<'a, 'b>(&'a Known<'b>);

impl Terrain for Around<'_, '_> {
    fn grid(&self) -> (&Grid, i32) {
        self.0.open.grid()
    }

    fn drop(&self) -> f32 {
        self.0.open.drop()
    }

    fn look(&self, node: Node) -> Stand {
        self.0.open.look(node)
    }

    fn place(&self, node: Node, stand: &Stand, body: &Body) -> DVec3 {
        self.0.open.place(node, stand, body)
    }

    fn is_clear(&self, _: DVec3, to: DVec3) -> bool {
        self.0.shut.is_empty() || !self.0.shut.contains(&Node::at(self.0, to))
    }
}

impl Known<'_> {
    /// Where one stands best in a square: on level and dry ground close to its middle.
    fn best(&self, node: Node) -> (Stand, DVec3) {
        if let Some(best) = self.spots.borrow().get(&node) {
            return *best;
        }
        let points = (0..POINTS * POINTS).map(|i| {
            let (x, y) = (i % POINTS, i / POINTS);
            let point = Node { face: node.face, x: node.x * POINTS + x, y: node.y * POINTS + y };
            let stand = self.open.look(point);
            let off = (2 * x + 1 - POINTS).abs() + (2 * y + 1 - POINTS).abs();
            let bad = i32::from(!self.body.holds(&stand)) * 100 + i32::from(self.body.floats(&stand)) * 50;
            (bad + off, i, stand, point)
        });
        let best = points.min_by_key(|(bad, i, ..)| (*bad, *i));
        let (_, _, stand, point) = best.unwrap_or((0, 0, Stand::default(), node));
        let best = (stand, self.open.place(point, &stand, &self.body));
        self.spots.borrow_mut().insert(node, best);
        best
    }

    fn square(&self, node: Node) -> Arc<Square> {
        if let Some(square) = self.near.borrow().get(&node) {
            return square.clone();
        }
        // What others found out before does not count, or the answer would come at another time.
        self.left.set(self.left.get().saturating_sub(1));
        let square = self.look_up(node);
        self.near.borrow_mut().insert(node, square.clone());
        square
    }

    fn look_up(&self, node: Node) -> Arc<Square> {
        // All that is looked at for it lies in the patches of its corners.
        let corner =
            |x: i32, y: i32| Node { face: node.face, x: node.x * POINTS + x, y: node.y * POINTS + y };
        const LAST: i32 = POINTS * 2 - 1;
        let untouched = self.open.untouched;
        let changes = [(-POINTS, -POINTS), (LAST, -POINTS), (-POINTS, LAST), (LAST, LAST)]
            .iter()
            .filter(|_| !untouched)
            .filter_map(|(x, y)| corner(*x, *y).inside(&self.open))
            .fold(0_u64, |sum, corner| sum.rotate_left(17).wrapping_add(self.open.patch(corner).0));
        let key = (self.kind, node);
        let known = self.open.kept.squares.lock().unwrap_or_else(PoisonError::into_inner).get(&key).cloned();
        if let Some((then, square)) = known
            && then == changes
        {
            return square;
        }
        let new = Arc::new(self.work_out(node));
        let mut all = self.open.kept.squares.lock().unwrap_or_else(PoisonError::into_inner);
        all.insert(key, (changes, new.clone()));
        new
    }

    /// Walks from where one stands best to everywhere in the nine squares around it.
    fn work_out(&self, node: Node) -> Square {
        const WIDE: i32 = POINTS * 3;
        const ALL: usize = (WIDE * WIDE) as usize;
        let (stand, at) = self.best(node);
        let mut points = [(Stand::default(), DVec3::ZERO); ALL];
        for (i, point) in points.iter_mut().enumerate() {
            let (x, y) = (i as i32 % WIDE - POINTS, i as i32 / WIDE - POINTS);
            let here = Node { face: node.face, x: node.x * POINTS + x, y: node.y * POINTS + y };
            // Around the edge of a side of a planet, and nowhere beyond the end of flat land.
            let Some(here) = here.inside(&self.open) else {
                point.0.blocked = true;
                continue;
            };
            let (stand, at, up) = self.open.point(here);
            *point = (stand, at + (up * (self.body.high(&stand) - stand.high)).wide());
        }
        // In the square so many further on. The other name of a square of a planet has its points elsewhere.
        let nearest = |to: DVec3, x: i32, y: i32| {
            let (low_x, low_y) = ((x + 1) * POINTS, (y + 1) * POINTS);
            let inside =
                (0..POINTS * POINTS).map(|i| ((low_y + i / POINTS) * WIDE + low_x + i % POINTS) as usize);
            let far = |i: &usize| points[*i].1.distance(to);
            inside.filter(|i| !points[*i].0.blocked).min_by(|a, b| far(a).total_cmp(&far(b)))
        };
        let ends = WAYS.map(|(x, y)| node.next(self, x, y).and_then(|next| nearest(self.best(next).1, x, y)));
        let mut left = ends.iter().flatten().count();
        let mut costs = [f32::MAX; ALL];
        let mut open = BinaryHeap::new();
        if let Some(start) = nearest(at, 0, 0) {
            costs[start] = 0.0;
            open.push((Reverse(0_u32), start));
        }
        let mut done = [false; ALL];
        while let Some((_, i)) = open.pop() {
            let far = costs[i];
            if std::mem::replace(&mut done[i], true) {
                continue;
            }
            left -= ends.iter().filter(|end| **end == Some(i)).count();
            if left == 0 {
                break;
            }
            let (x, y) = (i as i32 % WIDE, i as i32 / WIDE);
            for (along, across) in WAYS {
                let (x, y) = (x + along, y + across);
                if !(0..WIDE).contains(&x) || !(0..WIDE).contains(&y) {
                    continue;
                }
                let next = (y * WIDE + x) as usize;
                let (a, b) = (&points[i], &points[next]);
                let Some(cost) = self.body.step((&a.0, a.1), (&b.0, b.1), self.open.drop()) else { continue };
                if far + cost < costs[next] {
                    costs[next] = far + cost;
                    open.push((Reverse((costs[next] * 1000.0) as u32), next));
                }
            }
        }
        let costs = ends.map(|end| end.map_or(f32::MAX, |end| costs[end]));
        Square { stand, at, costs }
    }

    /// Not through the squares with these points, unless somebody starts or ends there.
    pub fn shut(&mut self, points: &[DVec3], from: DVec3, to: DVec3) {
        let ends = [Node::at(self, from), Node::at(self, to)];
        self.shut = points.iter().map(|at| Node::at(self, *at)).filter(|node| !ends.contains(node)).collect();
    }

    pub fn find(&self, from: DVec3, to: DVec3, near: f64) -> Option<(Found, Vec<DVec3>)> {
        let near = near.max(self.size());
        let found = search(self, from, to, near, &self.body, MOST)?;
        let points: Vec<Node> =
            found.nodes.iter().map(|node| Node::at(&self.open, self.square(*node).at)).collect();
        let corners = straighten(&Around(self), from, &points, &self.body);
        Some((found, corners))
    }

    /// Whether nobody can get to a point from further away, as on an island or behind a ring of cliffs. Looks backwards from
    /// there, so it is quick where the way to it is long.
    pub fn is_closed_in(&self, at: DVec3) -> bool {
        /// Whatever is larger is a land of its own.
        const LARGE: usize = 500;
        let goal = Node::at(self, at);
        let mut known: Table<Node, ()> = Table::default();
        known.insert(goal, ());
        let mut open = vec![goal];
        while let Some(node) = open.pop() {
            if known.len() > LARGE {
                return false;
            }
            for (x, y) in WAYS {
                let Some(from) = node.next(self, x, y).filter(|from| !known.contains_key(from)) else {
                    continue;
                };
                let costs = self.square(from).costs;
                // Beyond the edge of a side of a planet, back has another name.
                let back = WAYS.iter().position(|(x, y)| from.next(self, *x, *y) == Some(node));
                if back.is_some_and(|back| costs[back] < f32::MAX) {
                    known.insert(from, ());
                    open.push(from);
                }
            }
        }
        true
    }

    pub fn may_spend(&self, squares: u32) {
        self.left.set(squares);
    }

    /// The length of one side of a square, in metres.
    pub fn size(&self) -> f64 {
        let (grid, side) = self.grid();
        grid.cell * f64::from(side)
    }

    /// A way over any distance in large squares, only from how high and how steep the land is there.
    pub fn far(&self, from: DVec3, to: DVec3, near: f64) -> Option<Way> {
        let (grid, mut side) = self.grid();
        side *= 4;
        while f64::from(side) * grid.cell * LONG < apart(grid, from, to) && side < grid.cells {
            side *= 2;
        }
        let (kept, shell) = (self.open.kept, self.open.shell);
        let far = Open {
            kept,
            shell,
            side: side.min(grid.cells),
            untouched: self.open.untouched,
            near: RefCell::default(),
        };
        let found = search(&far, from, to, near.max(f64::from(far.side) * grid.cell), &self.body, MOST)?;
        Some(Way { corners: straighten(&far, from, &found.nodes, &self.body), arrives: found.arrives })
    }
}
