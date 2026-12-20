use crate::{LEVEL, Walkable};
use das_entity::{Derived, Entity, World};
use das_math::{DVec3, Quat, Vec3};
use das_physics::{Collider, Form, Space, What, layer};
use das_place::Spot;
use std::{
    cell::RefCell,
    cmp::Reverse,
    collections::{BTreeMap, BTreeSet, BinaryHeap},
};

/// Someone who walks can drop this far, in metres. Up is another matter.
const DROP: f32 = 3.5;
/// How high a creature climbs between two floors, in metres.
const CLIMB: f32 = 12.0;
const MOST_LEVELS: usize = 8;
/// The four straight ways to the next column.
const WAYS: [(isize, isize); 4] = [(1, 0), (0, 1), (-1, 0), (0, -1)];

/// Who is looking for a way.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Traveller {
    /// Walks up walls.
    pub climbs: bool,
}

/// A floor someone fits on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Level {
    high: f32,
    /// Free height above it.
    pub(crate) room: f32,
    /// How high the wall next to it goes without a hole, towards +X, +Z, -X and -Z.
    walls: [f32; 4],
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Solid {
    entity: Entity,
    spot: Spot,
    collider: Collider,
}

/// The floors of one place.
#[derive(Debug)]
pub(crate) struct Map {
    pub(crate) area: Walkable,
    pub(crate) wide: usize,
    pub(crate) deep: usize,
    columns: Vec<Vec<Level>>,
    /// All of `columns` one after another, which is much faster to search.
    pub(crate) levels: Vec<Level>,
    /// The column of each level.
    pub(crate) column_of: Vec<u32>,
    /// Where each column starts in `levels`, and where the last one ends.
    starts: Vec<u32>,
    /// By slot, with the refresh that last saw each.
    solids: Vec<Option<(Solid, u32)>>,
    /// What the place itself is made of, such as the parts of a ship.
    hull: Vec<das_physics::Solid>,
    refreshes: u32,
}

/// A map of every floor in every [`Walkable`] place. Get it with `world.derived::<Floors>()`.
#[derive(Debug, Default)]
pub struct Floors {
    pub(crate) maps: BTreeMap<Entity, Map>,
}

/// One level of one column, as its place in the flat list.
pub(crate) type Node = u32;
/// No node before this one.
const NOWHERE: Node = Node::MAX;

impl Derived for Floors {
    fn refresh(&mut self, world: &World) {
        self.maps.retain(|place, map| world.get::<Walkable>(*place) == Some(&map.area));
        let mut space = None;
        for (place, area) in world.view::<&Walkable>() {
            let map = self.maps.entry(place).or_insert_with(|| Map::new(*area));
            map.refresh(world, place, &mut space);
        }
    }
}

impl Map {
    fn new(area: Walkable) -> Self {
        let across =
            |low: f32, high: f32| (((high - low) / area.cell.max(0.1)).ceil() as usize).clamp(1, 2048);
        let (wide, deep) = (across(area.low.x, area.high.x), across(area.low.z, area.high.z));
        let columns = vec![Vec::new(); wide * deep];
        let starts = vec![0; wide * deep + 1];
        Self {
            area,
            wide,
            deep,
            columns,
            levels: Vec::new(),
            column_of: Vec::new(),
            starts,
            solids: Vec::new(),
            hull: Vec::new(),
            refreshes: 0,
        }
    }

    /// Looks again only where something solid came, went or moved.
    fn refresh(&mut self, world: &World, place: Entity, space: &mut Option<Space>) {
        let all = world.view::<(&Spot, &Collider)>();
        let here = all.filter(|(_, (spot, collider))| {
            spot.place == place && collider.layers & (layer::SOLID | layer::DOOR) == layer::SOLID
        });
        let mut dirty = Vec::new();
        self.refreshes = self.refreshes.wrapping_add(1);
        let now = self.refreshes;
        for (entity, (spot, collider)) in here {
            let slot = entity.to_bits() as u32 as usize;
            if slot >= self.solids.len() {
                self.solids.resize(slot + 1, None);
            }
            let solid = Solid { entity, spot: *spot, collider: *collider };
            let known = &mut self.solids[slot];
            if known.is_none_or(|(old, _)| old != solid) {
                dirty.extend(known.map(|(old, _)| old));
                dirty.push(solid);
            }
            *known = Some((solid, now));
        }
        for known in &mut self.solids {
            if let Some((gone, _)) = known.take_if(|(_, seen)| *seen != now) {
                dirty.push(gone);
            }
        }
        #[cfg(not(fault = "nobody_sees_a_ship_being_built"))]
        self.look_at_hull(world, place, &mut dirty);
        if dirty.is_empty() {
            return;
        }
        let space = space.get_or_insert_with(|| {
            let mut space = Space::default();
            space.refresh(world);
            space
        });
        let mut again = vec![false; self.columns.len()];
        for solid in dirty {
            let middle = (solid.spot.at + solid.spot.turn.turn(solid.collider.middle).wide()).narrow();
            let reach = Form::of(&solid.collider).reach() + self.area.radius + self.area.cell;
            let (low, high) = (
                self.column(middle.x - reach, middle.z - reach),
                self.column(middle.x + reach, middle.z + reach),
            );
            for z in low.1..=high.1 {
                again[z * self.wide + low.0..=z * self.wide + high.0].fill(true);
            }
        }
        for index in (0..again.len()).filter(|index| again[*index]) {
            self.columns[index] = self.look(world, space, place, index);
        }
        self.levels.clear();
        self.column_of.clear();
        for (index, column) in self.columns.iter().enumerate() {
            self.starts[index] = self.levels.len() as u32;
            self.levels.extend(column);
            self.column_of.extend(column.iter().map(|_| index as u32));
        }
        self.starts[self.columns.len()] = self.levels.len() as u32;
    }

    /// Finds the parts of the place that came or went.
    fn look_at_hull(&mut self, world: &World, place: Entity, dirty: &mut Vec<Solid>) {
        let now = world.list::<das_physics::Solid>(place);
        if self.hull == now {
            return;
        }
        let key = |solid: &das_physics::Solid| {
            let [x, y, z, w] = solid.turn.to_array();
            let numbers = [solid.middle.to_array(), solid.size.to_array(), [x, y, z]];
            (numbers.map(|three| three.map(f32::to_bits)), w.to_bits(), solid.form, solid.layers)
        };
        let (old, new): (BTreeSet<_>, BTreeSet<_>) =
            (self.hull.iter().map(key).collect(), now.iter().map(key).collect());
        let gone = self.hull.iter().filter(|solid| !new.contains(&key(solid)));
        let came = now.iter().filter(|solid| !old.contains(&key(solid)));
        for solid in gone.chain(came).filter(|solid| solid.layers & layer::SOLID != 0) {
            let spot = Spot { at: solid.middle.wide(), turn: solid.turn, place };
            let (size, form, layers) = (solid.size, solid.form, solid.layers);
            dirty.push(Solid {
                entity: place,
                spot,
                collider: Collider { size, form, layers, middle: Vec3::ZERO },
            });
        }
        self.hull = now.to_vec();
    }

    pub(crate) fn nodes(&self, column: usize) -> std::ops::Range<Node> {
        self.starts[column]..self.starts[column + 1]
    }

    /// The nearest column to a point.
    fn column(&self, x: f32, z: f32) -> (usize, usize) {
        let along = |at: f32, low: f32, count: usize| {
            (((at - low) / self.area.cell).floor().max(0.0) as usize).min(count - 1)
        };
        (along(x, self.area.low.x, self.wide), along(z, self.area.low.z, self.deep))
    }

    pub(crate) fn point(&self, node: Node) -> Vec3 {
        let at = self.point_of_column(self.column_of[node as usize] as usize);
        Vec3::new(at.x, self.levels[node as usize].high, at.z)
    }

    /// Every floor in one column where someone fits.
    fn look(&self, world: &World, space: &Space, place: Entity, column: usize) -> Vec<Level> {
        let area = &self.area;
        let mut at = self.point_of_column(column);
        let solid = What::layers(layer::SOLID).without(layer::DOOR);
        let mut found = Vec::new();
        let spot = |at: Vec3| Spot { at: at.wide(), place, turn: Quat::NONE };
        let mut ceiling = area.high.y + 100.0;
        for _ in 0..64 {
            let down = at.y - area.low.y;
            if down <= 0.01 || found.len() == MOST_LEVELS {
                break;
            }
            let Some(hit) = space.ray(world, &spot(at), Vec3::new(0.0, -down, 0.0), solid) else { break };
            let high = at.y - down * hit.part;
            if hit.part <= 0.0 {
                at.y -= 0.25; // Inside something.
                ceiling = at.y;
                continue;
            }
            let room = ceiling - high;
            // Its feet may cut into a slope or a step, so only what is above that must be free.
            let body = Form::capsule(area.radius, (area.height - area.step).max(area.radius * 2.0));
            let middle = high + area.step + (area.height - area.step).max(area.radius * 2.0) / 2.0;
            if hit.normal.y > 0.65
                && room >= area.height
                && space.touching(world, body, &spot(Vec3::new(at.x, middle, at.z)), 0.0, solid).is_empty()
            {
                let foot = Vec3::new(at.x, high, at.z);
                let walls = WAYS.map(|way| self.wall(world, space, &spot(foot), way, room));
                found.push(Level { high, room, walls });
            }
            at.y = high - 0.05;
            ceiling = high;
        }
        found
    }

    /// How far up a wall next to a floor goes without a hole.
    fn wall(&self, world: &World, space: &Space, foot: &Spot, (x, z): (isize, isize), room: f32) -> f32 {
        let way = Vec3::new(x as f32, 0.0, z as f32) * (self.area.cell * 2.0);
        let mut high = 0.0;
        while high < CLIMB.min(room) {
            let at = foot.at + DVec3::new(0.0, f64::from(high + 0.4), 0.0);
            if space
                .ray(world, &Spot { at, ..*foot }, way, What::layers(layer::SOLID).without(layer::DOOR))
                .is_none()
            {
                break;
            }
            high += 0.8;
        }
        high
    }

    fn point_of_column(&self, column: usize) -> Vec3 {
        let (x, z) = (column % self.wide, column / self.wide);
        let at = |low: f32, index: usize| low + (index as f32 + 0.5) * self.area.cell;
        Vec3::new(at(self.area.low.x, x), self.area.high.y, at(self.area.low.z, z))
    }

    /// The floor nearest to a point, looking a few columns around.
    pub(crate) fn nearest(&self, at: Vec3) -> Option<Node> {
        let (x, z) = self.column(at.x, at.z);
        let mut best: Option<(f32, Node)> = None;
        for reach in 0..6_usize {
            for nz in z.saturating_sub(reach)..=(z + reach).min(self.deep - 1) {
                for nx in x.saturating_sub(reach)..=(x + reach).min(self.wide - 1) {
                    let column = nz * self.wide + nx;
                    for node in self.nodes(column) {
                        let apart = self.point(node) - at;
                        // A floor above the head is no use, and one below the feet costs less.
                        let up = if apart.y > 1.0 { apart.y * 4.0 } else { apart.y.abs() };
                        let far = apart.along_plane(Vec3::Y).length() * 1.5 + up;
                        if best.is_none_or(|(least, _)| far < least) {
                            best = Some((far, node));
                        }
                    }
                }
            }
            if best.is_some_and(|(far, _)| far < 1.5) {
                break;
            }
        }
        best.map(|(_, node)| node)
    }

    /// Going from one floor to the next column's, in one of the [`WAYS`]. The cost in metres, or `None` if there is no way.
    fn step(&self, from: Level, to: Level, way: usize, traveller: Traveller) -> Option<f32> {
        let up = to.high - from.high;
        if up.abs() <= self.area.step {
            Some(up.abs() * 0.5)
        } else if traveller.climbs && up > 0.0 {
            (from.walls[way] >= up - 0.8 && from.room > up + 0.9).then_some(up)
        } else if traveller.climbs {
            (to.room > -up + 0.9).then_some(-up * 0.5)
        } else if (-DROP..0.0).contains(&up) {
            (to.room > -up + self.area.height).then_some(-up + 1.0)
        } else {
            None
        }
    }

    pub(crate) fn neighbours(&self, node: Node, traveller: Traveller, mut visit: impl FnMut(Node, f32)) {
        let column = self.column_of[node as usize] as usize;
        let (x, z) = ((column % self.wide) as isize, (column / self.wide) as isize);
        let here = self.levels[node as usize];
        let at = |x: isize, z: isize| {
            let inside = x >= 0 && z >= 0 && x < self.wide as isize && z < self.deep as isize;
            inside.then(|| self.nodes(z as usize * self.wide + x as usize))
        };
        let is_level = |there: &Level| (there.high - here.high).abs() <= self.area.step;
        // The four straight ways first. A slanted one needs both of its neighbours, so it never cuts a corner.
        let mut open = [false; 4];
        for (index, (dx, dz)) in WAYS.into_iter().enumerate() {
            for next in at(x + dx, z + dz).unwrap_or_default() {
                let there = self.levels[next as usize];
                open[index] |= is_level(&there);
                if let Some(cost) = self.step(here, there, index, traveller) {
                    visit(next, self.area.cell + cost);
                }
            }
            // Nobody fits right next to a wall, so what is on top of it, or at its foot, is one column further.
            if !open[index] && (traveller.climbs || here.walls[index] == 0.0) {
                for next in at(x + dx * 2, z + dz * 2).unwrap_or_default() {
                    let there = self.levels[next as usize];
                    if !is_level(&there)
                        && (traveller.climbs || there.high < here.high)
                        && let Some(cost) = self.step(here, there, index, traveller)
                    {
                        visit(next, self.area.cell * 2.0 + cost);
                    }
                }
            }
        }
        for (index, (dx, dz)) in [(1, 1), (-1, 1), (-1, -1), (1, -1)].into_iter().enumerate() {
            if !open[index] || !open[(index + 1) % 4] {
                continue;
            }
            for next in at(x + dx, z + dz).unwrap_or_default() {
                let there = self.levels[next as usize];
                if is_level(&there) {
                    let up = (there.high - here.high).abs() * 0.5;
                    visit(next, self.area.cell * std::f32::consts::SQRT_2 + up);
                }
            }
        }
    }

    fn find(&self, from: Vec3, to: Vec3, near: f32, traveller: Traveller) -> Option<Way> {
        // Each core keeps its notes for the next search. A new table for every search takes longer than the search.
        thread_local! {
            static NOTES: RefCell<Notes> = RefCell::default();
        }
        NOTES.with_borrow_mut(|notes| self.find_with(notes, from, to, near, traveller))
    }

    fn find_with(
        &self,
        notes: &mut Notes,
        from: Vec3,
        to: Vec3,
        near: f32,
        traveller: Traveller,
    ) -> Option<Way> {
        let (start, goal) = (self.nearest(from)?, self.nearest(to)?);
        // What is near enough can be this much closer than the goal's own point.
        let end = self.point(goal);
        let slack = if near > 0.0 { near + end.distance(to) } else { 0.0 };
        let arrives = |node: Node| {
            let apart = self.point(node) - to;
            #[cfg(fault = "near_enough_is_ignored")]
            let near = near.min(0.0);
            node == goal || apart.along_plane(Vec3::Y).length() <= near && apart.y.abs() < LEVEL
        };
        // The shortest there could be on a grid with eight directions. Never more than the truth.
        let guess = |node: Node| {
            let apart = (self.point(node) - end).abs();
            let whole = apart.x.max(apart.z) + apart.x.min(apart.z) * (std::f32::consts::SQRT_2 - 1.0);
            (whole - slack * 1.1).max(0.0)
        };
        let far_off = |node: Node| {
            let apart = self.point(node) - to;
            apart.along_plane(Vec3::Y).length() + apart.y.abs() * 2.0
        };
        let mut closest = (f32::MAX, start);
        let mut arrived = false;
        // Whole millimetres, so that the order never depends on rounding.
        let whole = |far: f32| (far * 1000.0) as u32;
        notes.begin(self.levels.len());
        notes.set(start, 0, NOWHERE);
        let mut open = std::mem::take(&mut notes.open);
        open.push((Reverse(whole(guess(start))), 0, start));
        while let Some((_, far, node)) = open.pop() {
            if far > notes.get(node).0 {
                continue; // A better way here was found since.
            }
            if arrives(node) {
                closest.1 = node;
                arrived = true;
                break;
            }
            let off = far_off(node);
            if off < closest.0 {
                closest = (off, node);
            }
            self.neighbours(node, traveller, |next, step| {
                let there = far + whole(step).max(1);
                if there < notes.get(next).0 {
                    notes.set(next, there, node);
                    open.push((Reverse(there + whole(guess(next))), there, next));
                }
            });
        }
        open.clear();
        notes.open = open;
        let mut node = closest.1;
        let mut way = vec![node];
        while notes.get(node).1 != NOWHERE {
            node = notes.get(node).1;
            way.push(node);
        }
        way.reverse();
        let corners = self.straightened(&way).into_iter().map(Vec3::wide).collect();
        Some(Way { corners, arrives: arrived })
    }

    /// Leaves out every corner that is not needed.
    fn straightened(&self, way: &[Node]) -> Vec<Vec3> {
        let mut out = Vec::new();
        let mut at = 0;
        while at + 1 < way.len() {
            let mut next = at + 1;
            let mut far = 2;
            // Doubling, then the last that works. Long halls need few checks.
            while at + far < way.len() && self.is_straight(way[at], way[at + far]) {
                next = at + far;
                far += (far / 2).max(1);
            }
            out.push(self.point(way[next]));
            at = next;
        }
        if out.is_empty() {
            out.extend(way.last().map(|node| self.point(*node)));
        }
        out
    }

    /// Whether someone can walk from one to the other without a turn, a drop or a climb.
    fn is_straight(&self, from: Node, to: Node) -> bool {
        let (a, b) = (self.point(from), self.point(to));
        let steps = (a.along_plane(Vec3::Y).distance(b.along_plane(Vec3::Y)) / (self.area.cell * 0.5)).ceil()
            as usize;
        let mut high = a.y;
        // Every point of the map has room for a body already. A little to each side is for rounding.
        let side = (b - a).cross(Vec3::Y).direction_or(Vec3::ZERO) * (self.area.cell * 0.2);
        for i in 1..=steps {
            let at = a.blend(b, i as f32 / steps as f32);
            let mut found = None;
            for off in [Vec3::ZERO, side, -side] {
                let (x, z) = self.column(at.x + off.x, at.z + off.z);
                let near = |level: &&Level| (level.high - high).abs() <= self.area.step;
                let level = self.columns[z * self.wide + x].iter().find(near);
                let Some(level) = level else { return false };
                found.get_or_insert(level.high);
            }
            high = found.unwrap_or(high);
        }
        (high - b.y).abs() <= self.area.step
    }
}

/// What a search knows about each node: the cost to get there, and from where. Old notes are not wiped, because each says
/// which search it is from.
#[derive(Default)]
struct Notes {
    search: u32,
    /// The search, the cost and the node before.
    nodes: Vec<(u32, u32, Node)>,
    open: BinaryHeap<(Reverse<u32>, u32, Node)>,
}

impl Notes {
    fn begin(&mut self, count: usize) {
        self.search = self.search.wrapping_add(1);
        if self.search == 0 {
            // After four billion searches the numbers come round again.
            self.nodes.clear();
            self.search = 1;
        }
        if self.nodes.len() < count {
            self.nodes.resize(count, (0, 0, NOWHERE));
        }
        self.open.clear();
    }

    fn get(&self, node: Node) -> (u32, Node) {
        let (search, cost, before) = self.nodes[node as usize];
        if search == self.search { (cost, before) } else { (u32::MAX, NOWHERE) }
    }

    fn set(&mut self, node: Node, cost: u32, before: Node) {
        self.nodes[node as usize] = (self.search, cost, before);
    }
}

/// How to get somewhere.
#[derive(Clone, Debug, PartialEq)]
pub struct Way {
    /// The corners to walk to, one after the other.
    pub corners: Vec<DVec3>,
    /// Whether it ends near enough. If not, there is no way there, and this is as close as it gets.
    pub arrives: bool,
}

impl Floors {
    /// The way from one point to another in the same place. `None` if the place has no map.
    pub fn find(
        &self,
        place: Entity,
        from: DVec3,
        to: DVec3,
        near: f32,
        traveller: Traveller,
    ) -> Option<Way> {
        self.maps.get(&place)?.find(from.narrow(), to.narrow(), near, traveller)
    }

    /// Whether a place has a map.
    pub fn knows(&self, place: Entity) -> bool {
        self.maps.contains_key(&place)
    }

    /// The nearest point where someone can stand.
    pub fn nearest(&self, place: Entity, at: DVec3) -> Option<DVec3> {
        let map = self.maps.get(&place)?;
        Some(map.point(map.nearest(at.narrow())?).wide())
    }

    /// How many points the map of a place has, for tools.
    pub fn count(&self, place: Entity) -> usize {
        self.maps.get(&place).map_or(0, |map| map.levels.len())
    }
}
