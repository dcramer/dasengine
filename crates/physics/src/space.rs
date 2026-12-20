use crate::{
    Collider, Form, Placed, Solid, Touch,
    gap::{arrive, gap, ray},
    ground::{Ground, GroundHere, Grounds},
    layer,
    near::Near,
    tree::{Bounds, Tree},
};
use das_entity::{Derived, Entity, World};
use das_math::{DVec3, Quat, Vec3};
use das_place::{Frame, Place, Spot, frame_of};
use std::{collections::BTreeMap, sync::Arc};

/// Things that have not moved for this many ticks go into the tree that is rarely rebuilt.
const SETTLED: u16 = 60;
/// This many new things at once are a map being loaded, not people arriving.
const CROWD: usize = 64;
/// Refreshes between two rebuilds of a tree of still things, unless a map is loaded.
const PATIENCE: u32 = 30;
/// More levels of places than any real case needs.
const DEEPEST: usize = 16;

/// What a question is about.
#[derive(Clone, Copy, Debug)]
pub struct What {
    /// Only colliders in one of these [`layer`](crate::layer)s.
    pub layers: u32,
    /// Never a collider that is in one of these as well. See [`without`](Self::without).
    pub not: u32,
    /// Never this one. Usually whoever asks.
    pub except: Entity,
    /// Lines meet the ground only within so many metres. See [`near_ground`](Self::near_ground).
    pub ground_within: f32,
}

impl What {
    pub fn layers(layers: u32) -> Self {
        Self { layers, not: 0, except: Entity::NONE, ground_within: f32::INFINITY }
    }

    pub fn but(self, except: Entity) -> Self {
        Self { except, ..self }
    }

    /// As if everything in these [`layer`](crate::layer)s were not there, such as doors for somebody who plans a way.
    pub fn without(self, not: u32) -> Self {
        Self { not, ..self }
    }

    /// Whether something in these layers counts.
    pub(crate) fn takes(&self, layers: u32) -> bool {
        self.layers & layers != 0 && (self.not & layers == 0 || cfg!(fault = "doors_wall_people_in"))
    }

    /// Lines meet the ground only within so many metres from their start. Ground is worked out where somebody asks, and
    /// a long line that wanders over new land asks for a lot of it. For questions where far hills do not matter.
    pub fn near_ground(self, metres: f32) -> Self {
        Self { ground_within: metres, ..self }
    }

    /// The part of a way that the ground can stop.
    fn on_ground(&self, way: Vec3) -> f32 {
        #[cfg(not(fault = "every_line_asks_for_all_ground"))]
        return (self.ground_within / way.length().max(1e-6)).min(1.0);
        #[cfg(fault = "every_line_asks_for_all_ground")]
        1.0
    }
}

/// The first thing in the way.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hit {
    pub entity: Entity,
    /// How much of the way was free, from 0 to 1.
    pub part: f32,
    /// Away from the surface, along the axes of the place where the question started.
    pub normal: Vec3,
}

/// Something close by.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Contact {
    pub entity: Entity,
    /// Metres between the surfaces. Negative if they overlap.
    pub gap: f32,
    /// From the thing towards whoever asked, along the axes of the place where the question started.
    pub normal: Vec3,
    /// On the surface of the thing, in the place where the question started.
    pub point: DVec3,
}

#[derive(Clone, Copy, Debug)]
struct Item {
    entity: Entity,
    spot: Spot,
    collider: Collider,
    form: Form,
    /// The middle of its shape, in its place.
    middle: DVec3,
    bounds: Bounds,
    /// The refresh that last saw it.
    seen: u32,
    still_for: u16,
    /// Found through the tree of still things.
    settled: bool,
}

/// Everything in one place.
#[derive(Clone, Debug, Default)]
struct Pile {
    still: Tree,
    busy: Tree,
    /// Things to put into `busy`. Only used during a refresh.
    busy_now: Vec<(u32, Bounds)>,
    /// Some busy things have settled, or a map was loaded.
    ready: usize,
    rebuilt: u32,
    /// What the place itself is made of.
    hull: Tree,
    parts: Vec<Item>,
    made_from: Vec<Solid>,
    /// The ground of this place, and which place that is.
    ground: Option<(Entity, Arc<dyn Ground>)>,
}

/// The trees of a [`Pile`].
#[derive(Clone, Copy, PartialEq)]
enum Which {
    Still,
    Busy,
    Hull,
}

impl Pile {
    fn trees(&self) -> [(&Tree, Which); 3] {
        [(&self.still, Which::Still), (&self.busy, Which::Busy), (&self.hull, Which::Hull)]
    }

    /// The ground here, if the question is about it. Ground is always solid.
    fn ground_for(&self, frame: &Frame, start: DVec3, what: What) -> Option<(Entity, GroundHere)> {
        let (entity, ground) = self.ground.as_ref()?;
        let asked = what.layers & layer::SOLID != 0 && *entity != what.except;
        asked.then(|| (*entity, GroundHere::new(ground.clone(), *frame, start)))
    }

    fn make_hull(&mut self, place: Entity, solids: &[Solid]) {
        if self.made_from == solids {
            return;
        }
        self.made_from = solids.to_vec();
        let part = |solid: &Solid| {
            let spot = Spot { at: solid.middle.wide(), turn: solid.turn, place };
            let (size, form, layers) = (solid.size, solid.form, solid.layers);
            Item::new(place, &spot, &Collider { size, form, layers, middle: Vec3::ZERO })
        };
        self.parts = solids.iter().map(part).collect();
        self.hull.build(self.parts.iter().enumerate().map(|(index, item)| (index as u32, item.bounds)));
    }
}

/// Search trees over every collider in the world. Get it with `world.derived::<Space>()`.
#[derive(Debug, Default)]
pub struct Space {
    /// By the slot of the entity.
    items: Vec<Option<Item>>,
    piles: BTreeMap<Entity, Pile>,
    /// The places inside each place that have something in them, and how far from their middle it reaches.
    inner: BTreeMap<Entity, Vec<(Entity, f64)>>,
    refreshes: u32,
}

fn slot(entity: Entity) -> usize {
    entity.to_bits() as u32 as usize
}

impl Item {
    fn new(entity: Entity, spot: &Spot, collider: &Collider) -> Self {
        let form = Form::of(collider);
        let middle = spot.at + spot.turn.turn(collider.middle).wide();
        // As tight as the axes allow, plus a little for rounding.
        let placed = Placed { form, at: Vec3::ZERO, turn: spot.turn };
        let wide = |axis: Vec3| placed.furthest_point(axis).dot(axis) + 0.001;
        let half = Vec3::new(
            wide(Vec3::X).max(wide(-Vec3::X)),
            wide(Vec3::Y).max(wide(-Vec3::Y)),
            wide(Vec3::Z).max(wide(-Vec3::Z)),
        );
        let bounds = Bounds { low: middle - half.wide(), high: middle + half.wide() };
        let (spot, collider) = (*spot, *collider);
        Self { entity, spot, collider, form, middle, bounds, seen: 0, still_for: 0, settled: false }
    }
}

impl Derived for Space {
    fn refresh(&mut self, world: &World) {
        self.refreshes = self.refreshes.wrapping_add(1);
        let now = self.refreshes;
        for pile in self.piles.values_mut() {
            pile.busy_now.clear();
            pile.ready = 0;
        }
        let mut fresh = BTreeMap::<Entity, usize>::new();
        for (entity, (spot, collider)) in world.view::<(&Spot, &Collider)>() {
            if slot(entity) >= self.items.len() {
                self.items.resize(slot(entity) + 1, None);
            }
            let item = &mut self.items[slot(entity)];
            match item {
                Some(item) if item.entity == entity && item.spot == *spot && item.collider == *collider => {
                    item.still_for = item.still_for.saturating_add(1);
                }
                _ => {
                    let known = item.is_some_and(|item| item.entity == entity);
                    *fresh.entry(spot.place).or_default() += usize::from(!known);
                    *item = Some(Item::new(entity, spot, collider));
                }
            }
            let Some(item) = item else { continue };
            item.seen = now;
            if !item.settled {
                let pile = self.piles.entry(spot.place).or_default();
                pile.busy_now.push((slot(entity) as u32, item.bounds));
                pile.ready += usize::from(item.still_for >= SETTLED);
            }
        }
        // Whatever was not seen is gone.
        for item in &mut self.items {
            if item.is_some_and(|item| item.seen != now) {
                *item = None;
            }
        }
        for (place, pile) in &mut self.piles {
            let loaded = fresh.get(place).is_some_and(|count| *count > CROWD);
            if loaded || pile.ready > 0 && now.wrapping_sub(pile.rebuilt) > PATIENCE {
                pile.rebuilt = now;
                let settles = |item: &Item| item.settled || loaded || item.still_for >= SETTLED;
                for item in self.items.iter_mut().flatten().filter(|item| item.spot.place == *place) {
                    item.settled = settles(item);
                }
                let items = self.items.iter().enumerate();
                let still = items.filter_map(|(slot, item)| {
                    item.filter(|item| item.settled && item.spot.place == *place)
                        .map(|item| (slot as u32, item.bounds))
                });
                pile.still.build(still);
                let items = &self.items;
                pile.busy_now.retain(|(slot, _)| items[*slot as usize].is_some_and(|item| !item.settled));
            }
            pile.busy.build(pile.busy_now.iter().copied());
            // Whoever lost its list is a plain place again.
            pile.make_hull(*place, world.list::<Solid>(*place));
        }
        for (place, solids) in world.lists::<Solid>().filter(|(_, solids)| !solids.is_empty()) {
            self.piles.entry(place).or_default().make_hull(place, solids);
        }
        let grounds = world.derived_before::<Grounds>();
        for pile in self.piles.values_mut() {
            pile.ground = None;
        }
        for (place, ground) in grounds.iter().flat_map(|grounds| &grounds.0) {
            self.piles.entry(*place).or_default().ground = Some((*place, ground.clone()));
        }
        self.find_inner(world);
    }
}

impl Space {
    /// Which places hold something, worked out from the innermost to the outermost.
    fn find_inner(&mut self, world: &World) {
        let mut reach: BTreeMap<Entity, f64> = BTreeMap::new();
        for (place, pile) in &self.piles {
            let bounds = pile.still.bounds().with(&pile.busy.bounds()).with(&pile.hull.bounds());
            let ground = pile.ground.as_ref().map_or(0.0, |(_, ground)| ground.reach());
            let empty = bounds.low.x > bounds.high.x;
            if empty && ground <= 0.0 {
                continue;
            }
            let far = if empty { 0.0 } else { bounds.low.abs().max(bounds.high.abs()).length() };
            let mut far = far.max(ground);
            // It also makes every place around it reach that far.
            let mut place = *place;
            for _ in 0..DEEPEST {
                let known = reach.entry(place).or_insert(0.0);
                *known = known.max(far);
                let Some(spot) = world.get::<Spot>(place).filter(|_| world.has::<Place>(place)) else {
                    break;
                };
                #[cfg(fault = "places_in_places_are_missed")]
                if far > 0.0 {
                    break;
                }
                far += spot.at.length();
                place = spot.place;
            }
        }
        self.inner.clear();
        for (place, far) in reach {
            if let Some(spot) = world.get::<Spot>(place).filter(|_| world.has::<Place>(place)) {
                self.inner.entry(spot.place).or_default().push((place, far));
            }
        }
    }

    /// Calls `visit` for every place that comes within `reach` of a point, with how the place where the
    /// question starts sits in it. Uses where places are now, not where they were at the refresh.
    fn each_place(
        &self,
        world: &World,
        place: Entity,
        at: DVec3,
        reach: f64,
        mut visit: impl FnMut(&Pile, &Frame, DVec3),
    ) {
        // Inwards from here, then one step out and inwards from there, and so on.
        let (mut place, mut frame, mut from) = (place, Frame::SAME, Entity::NONE);
        for _ in 0..DEEPEST {
            self.inwards(world, place, &frame, at, reach, from, 0, &mut visit);
            let Some(out) = frame_of(world, place) else { return };
            let Some(spot) = world.get::<Spot>(place) else { return };
            frame = out.with(&frame);
            (from, place) = (place, spot.place);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn inwards(
        &self,
        world: &World,
        place: Entity,
        frame: &Frame,
        at: DVec3,
        reach: f64,
        except: Entity,
        depth: usize,
        visit: &mut impl FnMut(&Pile, &Frame, DVec3),
    ) {
        let here = frame.point(at);
        if let Some(pile) = self.piles.get(&place) {
            visit(pile, frame, here);
        }
        if depth >= DEEPEST {
            return;
        }
        for (inner, far) in self.inner.get(&place).into_iter().flatten().filter(|(inner, _)| *inner != except)
        {
            let Some(sits) = frame_of(world, *inner) else { continue };
            if (here - sits.at).length_squared() <= (far + reach) * (far + reach) {
                let frame = sits.inverse().with(frame);
                self.inwards(world, *inner, &frame, at, reach, Entity::NONE, depth + 1, visit);
            }
        }
    }

    fn item<'a>(&'a self, pile: &'a Pile, which: Which, slot: u32, what: What) -> Option<&'a Item> {
        let item = match which {
            Which::Hull => pile.parts.get(slot as usize)?,
            // A thing that moved since is in the other tree as well, with its new spot.
            _ => self.items[slot as usize].as_ref().filter(|item| item.settled == (which == Which::Still))?,
        };
        (what.takes(item.collider.layers) && item.entity != what.except).then_some(item)
    }

    /// The first thing that a straight line from a spot meets.
    pub fn ray(&self, world: &World, from: &Spot, way: Vec3, what: What) -> Option<Hit> {
        let me = Placed { form: Form::POINT, at: Vec3::ZERO, turn: UPRIGHT };
        self.first(world, from, way, &me, what, |thing| ray(Vec3::ZERO, thing, way))
    }

    /// Something that is in the way of a straight line, apart from what is in `but`. Quicker than [`ray`](Self::ray),
    /// because it stops at the first thing it finds and not at the nearest. `try_first` is asked before everything else:
    /// whoever asks about many lines side by side can give what was in the way of the last one.
    pub fn blocker(
        &self,
        world: &World,
        from: &Spot,
        way: Vec3,
        what: What,
        but: &[Entity],
        try_first: Entity,
    ) -> Option<Entity> {
        let length = way.length_squared();
        if length <= 0.0 {
            return None;
        }
        let blocks = |item: &Item, back: Quat, start: DVec3| {
            let at = back.turn((item.middle - start).narrow());
            // The nearest the line gets to its middle.
            let nearest = way * (at.dot(way) / length).clamp(0.0, 1.0);
            let close = item.form.reach() + 0.001;
            (at - nearest).length_squared() <= close * close && {
                let turn = (back * item.spot.turn).normalized();
                ray(Vec3::ZERO, &Placed { form: item.form, at, turn }, way).is_some()
            }
        };
        let fits = |item: &&Item| what.takes(item.collider.layers) && item.entity != what.except;
        let first = self.items.get(slot(try_first)).and_then(Option::as_ref);
        let first = first.filter(|item| item.entity == try_first && item.spot.place == from.place);
        let first = first.filter(fits).filter(|_| !but.contains(&try_first));
        #[cfg(not(fault = "the_last_wall_is_everywhere"))]
        let first = first.filter(|item| blocks(item, UPRIGHT, from.at));
        if first.is_some() {
            return Some(try_first);
        }
        let mut found = None;
        self.each_place(world, from.place, from.at, f64::from(way.length()), |pile, frame, start| {
            let (back, along) = (frame.turn.inverse(), frame.turn.turn(way).wide());
            for (tree, which) in pile.trees() {
                if found.is_some() {
                    return;
                }
                tree.each_along(start, along, 0.0, 1.0, |slot| {
                    let item = self.item(pile, which, slot, what).filter(|item| !but.contains(&item.entity));
                    if found.is_none() {
                        found = item.filter(|item| blocks(item, back, start)).map(|item| item.entity);
                    }
                    // Nothing behind it matters any more.
                    if found.is_none() { 1.0 } else { -1.0 }
                });
            }
            if let Some((entity, ground)) = pile.ground_for(frame, start, what)
                && found.is_none()
                && !but.contains(&entity)
            {
                let me = Placed { form: Form::POINT, at: Vec3::ZERO, turn: UPRIGHT };
                found = ground.arrive(&me, way * what.on_ground(way)).map(|_| entity);
            }
        });
        found
    }

    /// Whether nothing is in the way of a straight line. See [`blocker`](Self::blocker).
    pub fn is_clear(&self, world: &World, from: &Spot, way: Vec3, what: What, but: &[Entity]) -> bool {
        self.blocker(world, from, way, what, but, Entity::NONE).is_none()
    }

    /// The first thing that a form meets when it moves in a straight line, without turning. At once, if it
    /// starts inside something.
    pub fn sweep(&self, world: &World, form: Form, from: &Spot, way: Vec3, what: What) -> Option<Hit> {
        // The turn is given in the place of the question. Each place needs it in its own axes, and gets it
        // by turning the thing instead: see `first`.
        let me = Placed { form, at: Vec3::ZERO, turn: from.turn };
        self.first(world, from, way, &me, what, |thing| arrive(&me, thing, way))
    }

    /// Works in the axes of the place where the question starts, around its starting point.
    fn first(
        &self,
        world: &World,
        from: &Spot,
        way: Vec3,
        me: &Placed,
        what: What,
        mut test: impl FnMut(&Placed) -> Option<Touch>,
    ) -> Option<Hit> {
        let wider = f64::from(me.form.reach());
        let mut best: Option<Hit> = None;
        if way.length_squared() <= 0.0 {
            return None;
        }
        let reach = f64::from(way.length()) + wider;
        self.each_place(world, from.place, from.at, reach, |pile, frame, start| {
            let back = frame.turn.inverse();
            let along = frame.turn.turn(way).wide();
            let mut limit = best.map_or(1.0, |hit| f64::from(hit.part));
            for (tree, which) in pile.trees() {
                tree.each_along(start, along, wider, limit, |slot| {
                    if let Some(item) = self.item(pile, which, slot, what) {
                        let at = back.turn((item.middle - start).narrow());
                        // The nearest the line gets to its middle. Most of what is near a long line is not on it.
                        let nearest = way * (at.dot(way) / way.length_squared()).clamp(0.0, 1.0);
                        let close = item.form.reach() + wider as f32 + 0.001;
                        if (at - nearest).length_squared() > close * close {
                            return best.map_or(1.0, |hit| f64::from(hit.part));
                        }
                        let turn = (back * item.spot.turn).normalized();
                        let touch = test(&Placed { form: item.form, at, turn });
                        let better = |touch: &Touch| {
                            let new = (touch.part, item.entity);
                            best.is_none_or(|hit| new.0 < hit.part || new.0 == hit.part && new.1 < hit.entity)
                        };
                        if let Some(touch) = touch.filter(better) {
                            best = Some(Hit { entity: item.entity, part: touch.part, normal: touch.normal });
                        }
                    }
                    best.map_or(1.0, |hit| f64::from(hit.part))
                });
                limit = best.map_or(1.0, |hit| f64::from(hit.part));
            }
            if let Some((entity, ground)) = pile.ground_for(frame, start, what) {
                // No further than what was hit already.
                let share = best.map_or(1.0, |hit| hit.part).min(what.on_ground(way));
                if let Some(touch) = ground.arrive(me, way * share) {
                    best = Some(Hit { entity, part: touch.part * share, normal: touch.normal });
                }
            }
        });
        best
    }

    /// Everything within `margin` of a form, the closest or deepest first.
    pub fn touching(&self, world: &World, form: Form, from: &Spot, margin: f32, what: What) -> Vec<Contact> {
        let near = self.near(world, from, form.reach() + margin, what);
        let me = Placed { form, at: Vec3::ZERO, turn: from.turn };
        let contact = |(entity, thing): &(Entity, Placed)| {
            let gap = gap(&me, thing);
            let point = from.at + gap.point.wide();
            Contact { entity: *entity, gap: gap.distance, normal: gap.normal, point }
        };
        let mut found: Vec<Contact> = near.things.iter().map(contact).filter(|c| c.gap <= margin).collect();
        for (entity, ground) in &near.grounds {
            if let Some(gap) = ground.gap(&me, margin) {
                let point = from.at + gap.point.wide();
                found.push(Contact { entity: *entity, gap: gap.distance, normal: gap.normal, point });
            }
        }
        found.sort_by(|a, b| a.gap.total_cmp(&b.gap).then(a.entity.cmp(&b.entity)));
        found
    }

    /// Collects what is within `reach` metres of a spot, to ask many questions about it cheaply.
    pub fn near(&self, world: &World, around: &Spot, reach: f32, what: What) -> Near {
        let mut near = Near { origin: around.at, things: Vec::new(), grounds: Vec::new() };
        let reach = f64::from(reach);
        self.each_place(world, around.place, around.at, reach, |pile, frame, start| {
            let (back, bounds) = (frame.turn.inverse(), Bounds::around(start, reach));
            for (tree, which) in pile.trees() {
                tree.each_in(&bounds, |slot| {
                    if let Some(item) = self.item(pile, which, slot, what) {
                        let at = back.turn((item.middle - start).narrow());
                        let turn = (back * item.spot.turn).normalized();
                        near.things.push((item.entity, Placed { form: item.form, at, turn }));
                    }
                });
            }
            if let Some((entity, ground)) = pile.ground_for(frame, start, what)
                && ground.may_reach(reach as f32)
            {
                near.grounds.push((entity, ground));
            }
        });
        // The trees may find things in any order. The answer must not depend on it. The parts of one hull come in the
        // same order every time, and keep it.
        near.things.sort_by_key(|(entity, _)| *entity);
        near
    }

    /// How far from its middle the solid things in a place reach, in metres. 0 if there are none.
    pub fn reach_of(&self, place: Entity) -> f64 {
        let inner = self.inner.values().flatten().find(|(inner, _)| *inner == place);
        inner.map_or(0.0, |(_, far)| *far)
    }

    /// How many colliders there are, for tools.
    pub fn count(&self) -> usize {
        self.items.iter().flatten().count() + self.piles.values().map(|pile| pile.parts.len()).sum::<usize>()
    }
}

/// Unchanged rotation, for forms that look the same from every side.
pub(crate) const UPRIGHT: Quat = Quat::NONE;
