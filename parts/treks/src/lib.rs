//! Ways over natural land: around cliffs, lakes, woods and holes, on a plain or halfway around a planet.
//!
//! `das_paths` knows the floors of a building. Land is too large for such a map, so here a way is found in two steps: first a
//! rough one over the whole distance, from heights that are worked out once and kept, and then an exact one for the next
//! [`AHEAD`] metres, which knows every trunk, hole and wall. Whoever walks finds the next piece as they get there.
//!
//! In caves and tunnels neither works, because there one floor lies above another. There a way is felt from floor to floor.
//!
//! Call [`plan`] in every tick in place of `das_paths::plan`. It does all that one does, so indoors nothing changes.
//! `go`, `follow` and `stop` of `das_paths` stay the same.

mod caves;
mod rough;
mod search;

pub use rough::Heights;

use caves::{End, Under};
use das_entity::{Entity, World};
use das_ground::{Lands, Shell};
use das_math::{DVec3, Quat, Vec3};
use das_movement::Legs;
use das_paths::{Answer, Asks, Finds, Way};
use das_physics::{Form, Placed, Space, What, gap, layer};
use das_place::Spot;
use search::{Body, Found, Node, Stand, Terrain, search, straighten};
use std::{
    cell::{Cell, RefCell},
    sync::Arc,
};

/// Metres of the way that are found exactly.
pub const AHEAD: f64 = 30.0;
/// Metres between two points of the exact way.
const FINE: f64 = 1.0;
/// How many points a search looks at before it gives up.
const FEW: usize = 1_600;
/// How many rough ways are tried until one of them can be walked.
const TRIES: usize = 6;
/// How many squares of the rough map one question may look at each time it is asked. New ones take about 0.05 ms.
const IN_A_TICK: u32 = 70;
/// The same for spots in a cave, which take about 0.1 ms when they are new.
const IN_A_CAVE: u32 = 60;
/// Metres between two points that are felt for all the way, if no map helps.
const FELT: f64 = 100.0;
/// Nobody drops further than this, in metres.
const DROP: f32 = 2.0;

/// Call once where the game registers its components. Only the server needs it.
pub fn register(world: &mut World) {
    world.register_derived::<Heights>();
}

/// Finds a way for everyone who needs one, as `das_paths::plan` does, also over land.
pub fn plan(world: &mut World) {
    let finder = Finder { heights: world.derived::<Heights>(), space: world.derived::<Space>() };
    das_paths::plan_with(world, &finder);
}

/// The way over the land of a place at once, whatever it costs, or `None` if it has none. For everyone with a goal, [`plan`]
/// does this over several ticks.
pub fn find(world: &World, asks: &Asks) -> Option<Way> {
    let space = world.derived_before::<Space>()?;
    let heights = world.derived_before::<Heights>()?;
    match (Finder { heights, space }).find(world, &Asks { put_off: u32::MAX, ..*asks }) {
        Answer::Way(way) => Some(way),
        _ => None,
    }
}

/// What [`plan`] gets to hear when it asks for one way in one tick: the way, or that it takes longer.
pub fn ask(world: &World, asks: &Asks) -> Answer {
    let (Some(space), Some(heights)) = (world.derived_before::<Space>(), world.derived_before::<Heights>())
    else {
        return Answer::Nothing;
    };
    Finder { heights, space }.find(world, asks)
}

struct Finder<H, S> {
    heights: H,
    space: S,
}

impl<H, S> Finds for Finder<H, S>
where
    H: std::ops::Deref<Target = Heights> + Sync,
    S: std::ops::Deref<Target = Space> + Sync,
{
    fn find(&self, world: &World, asks: &Asks) -> Answer {
        let tired = Cell::new(false);
        let way = self.look(world, asks, &tired);
        if tired.get() { Answer::Later } else { way.map_or(Answer::Nothing, Answer::Way) }
    }
}

impl<H, S> Finder<H, S>
where
    H: std::ops::Deref<Target = Heights> + Sync,
    S: std::ops::Deref<Target = Space> + Sync,
{
    fn look(&self, world: &World, asks: &Asks, tired: &Cell<bool>) -> Option<Way> {
        let lands = world.derived_before::<Lands>()?;
        let shell = lands.of(asks.place)?;
        if !is_on(&shell.field().grid, asks.from) || !is_on(&shell.field().grid, asks.to) {
            return None;
        }
        let close = Close { world, space: &self.space, shell, place: asks.place, legs: asks.legs };
        let body = Body::new(asks.legs, das_place::gravity_at(world, asks.place, asks.from).length());
        let left = Cell::new(asks.put_off.saturating_add(1).saturating_mul(IN_A_CAVE));
        let under = Under {
            close: &close,
            body: &body,
            caves: self.heights.caves(asks.place)?,
            left,
            near: RefCell::default(),
        };
        // In the air or against a wall there may be no way for a moment. Then it asks again later.
        let stays = Way { corners: vec![asks.from], arrives: false };
        if under.covers(asks.from) || under.covers(asks.to) {
            let mut way = self.look_under(world, asks, tired, &under, false);
            // Whoever hangs on a ledge right over a corner has it behind them.
            if let Some(way) = &mut way {
                let up = shell.field().grid.up(asks.from);
                let beside = |at: &DVec3| (*at - asks.from).narrow().along_plane(up).length() > 0.45;
                let passed = way.corners.iter().position(beside).unwrap_or(way.corners.len());
                way.corners.drain(..passed.min(way.corners.len().saturating_sub(1)));
            }
            return (!tired.get()).then(|| way.unwrap_or(stays));
        }
        let way = self.look_over(world, asks, tired);
        if tired.get() || way.as_ref().is_some_and(|way| way.arrives) {
            return way;
        }
        let felt = self.feel(asks, &under).or_else(|| {
            // One of them may be at the bottom of a pit, with a way out below the ground.
            let way = self.look_under(world, asks, tired, &under, true);
            way.filter(|way| way.arrives)
        });
        tired.set(tired.get() || under.is_tired());
        (!tired.get()).then(|| felt.or(way).unwrap_or(stays))
    }

    /// The way from floor to floor, wherever they are. Between a cave and the open land may be a pit, where the map of the
    /// land knows no way.
    fn feel(&self, asks: &Asks, under: &Under) -> Option<Way> {
        if asks.from.distance(asks.to) > FELT {
            return None;
        }
        let near = f64::from(asks.near).max(1.5);
        let (corners, arrives) = under.find(asks.from, End::At(asks.to), near, false)?;
        arrives.then_some(Way { corners, arrives })
    }

    /// A way over open land.
    fn look_over(&self, world: &World, asks: &Asks, tired: &Cell<bool>) -> Option<Way> {
        let lands = world.derived_before::<Lands>()?;
        let shell = lands.of(asks.place)?;
        let grid = &shell.field().grid;
        let far = search::apart(grid, asks.from, asks.to);
        let close = Close { world, space: &self.space, shell, place: asks.place, legs: asks.legs };
        let near = f64::from(asks.near).max(FINE);
        let body = Body::new(asks.legs, das_place::gravity_at(world, asks.place, asks.from).length());
        if far <= AHEAD {
            let fine = search(&close, asks.from, asks.to, near, &body, FEW)?;
            if fine.arrives {
                return Some(Way {
                    corners: straighten(&close, asks.from, &fine.nodes, &body),
                    arrives: true,
                });
            }
        }
        // The rough way does not change while we walk along it.
        let same = asks.old.last().is_some_and(|last| last.distance(asks.to) < near.max(far * 0.1));
        let kept = same && !cfg!(fault = "the_rough_way_is_found_again_and_again");
        let mut land = self.heights.of(asks.place, shell, &body, close.grid().1)?;
        let size = land.size();
        land.may_spend(asks.put_off.saturating_add(1).saturating_mul(IN_A_TICK));
        if cfg!(fault = "unknown_land_stops_the_world") {
            land.may_spend(u32::MAX);
        }
        let rough = |shut: &[DVec3]| {
            if kept && shut.is_empty() {
                return Some(Way { corners: asks.old.to_vec(), arrives: true });
            }
            land.shut(shut, asks.from, asks.to);
            let enough = |land: &rough::Known, found: Option<Way>| {
                tired.set(land.is_tired());
                found.filter(|_| !land.is_tired())
            };
            let mut ahead = rough::KNOWN * 0.7;
            if far <= rough::KNOWN {
                let (found, corners) = land.find(asks.from, asks.to, near)?;
                if !found.gave_up
                    || land.is_tired()
                    || land.is_closed_in(asks.to)
                    || cfg!(fault = "a_lake_is_too_much")
                {
                    return enough(&land, Some(Way { corners, arrives: found.arrives }));
                }
                // There is too much land around it, as on the shore of a lake. Larger squares show the way.
                ahead = far * 0.4;
            }
            let wide = land.far(asks.from, asks.to, near)?;
            let (target, rest) = along(asks.from, &wide.corners, ahead);
            let (found, mut corners) =
                land.find(asks.from, target, if rest < wide.corners.len() { size * 8.0 } else { near })?;
            if found.arrives {
                corners.extend(wide.corners.iter().skip(rest));
            }
            enough(&land, Some(Way { corners, arrives: found.arrives && wide.arrives }))
        };
        around(
            asks,
            rough,
            |target, last| {
                // A rough way may lead over a rock that nobody can stand on, so close to it is good enough.
                let fine = search(&close, asks.from, target, if last { near } else { size }, &body, FEW)?;
                let corners = straighten(&close, asks.from, &fine.nodes, &body);
                Some((corners, fine))
            },
            |fine, at| fine.knows(&close, at),
        )
    }
}

impl<H, S> Finder<H, S>
where
    H: std::ops::Deref<Target = Heights> + Sync,
    S: std::ops::Deref<Target = Space> + Sync,
{
    /// A way of which one or both ends are in a cave: through it, or out of it, over the land and into the other one.
    fn look_under(
        &self,
        world: &World,
        asks: &Asks,
        tired: &Cell<bool>,
        under: &Under,
        in_pits: bool,
    ) -> Option<Way> {
        let near = f64::from(asks.near);
        let enough = |way: Way| {
            tired.set(tired.get() || under.is_tired());
            (!tired.get()).then_some(way)
        };
        let starts_under = in_pits || under.covers(asks.from);
        let ends_under = in_pits || under.covers(asks.to);
        // Backwards from the goal, because that end is in the cave for sure and the other one may be far away.
        let into = if ends_under {
            let one_cave = starts_under && !in_pits;
            let end = if one_cave { End::At(asks.from) } else { End::Outside(asks.from) };
            let found = under.find(asks.to, end, 1.5, true);
            let Some((mut way, arrives)) = found.filter(|(_, arrives)| *arrives || one_cave) else {
                // It stays where it is, and asks again later: somebody may dig.
                return enough(Way { corners: vec![asks.from], arrives: false });
            };
            way.reverse();
            if one_cave && arrives {
                return enough(Way { corners: way, arrives: true });
            }
            if one_cave {
                // They are in two caves.
                let (mut way, arrives) = under.find(asks.to, End::Outside(asks.from), 1.5, true)?;
                way.reverse();
                arrives.then_some(way)
            } else {
                Some(way)
            }
        } else {
            None
        };
        if under.is_tired() {
            tired.set(true);
            return None;
        }
        let mut corners = Vec::new();
        let mut from = asks.from;
        if starts_under {
            let towards = into.as_ref().and_then(|way| way.first().copied()).unwrap_or(asks.to);
            let (way, arrives) = under.find(asks.from, End::Outside(towards), near, false)?;
            from = *way.last()?;
            corners = way;
            // Whoever cannot get out goes as near as they can.
            if !arrives || ends_under && into.is_none() {
                return enough(Way { corners, arrives: false });
            }
        }
        if under.is_tired() {
            tired.set(true);
            return None;
        }
        let mouth = into.as_ref().and_then(|way| way.first().copied());
        let to = mouth.unwrap_or(asks.to);
        // At the mouth of a cave a little land may still be overhead.
        let near = if mouth.is_some() { 1.5 } else { asks.near };
        if from.distance(to) > f64::from(near) {
            let over = Asks { from, to, near, old: &[], ..*asks };
            let way = self.look_over(world, &over, tired)?;
            if !way.arrives {
                if !in_pits && let Some(way) = self.feel(asks, under) {
                    return enough(way);
                }
                corners.extend(way.corners);
                return enough(Way { corners, arrives: false });
            }
            corners.extend(way.corners);
        }
        corners.extend(into.into_iter().flatten());
        enough(Way { corners, arrives: true })
    }
}

/// Finds the next piece of a rough way exactly. Where that does not work, the next rough way has to go around the spot.
fn around(
    asks: &Asks,
    mut rough: impl FnMut(&[DVec3]) -> Option<Way>,
    exact: impl Fn(DVec3, bool) -> Option<(Vec<DVec3>, Found)>,
    knows: impl Fn(&Found, DVec3) -> bool,
) -> Option<Way> {
    let mut shut = Vec::new();
    let mut best: Option<(f64, Way)> = None;
    for _ in 0..TRIES {
        let wide = rough(&shut)?;
        let (target, rest) = along(asks.from, &wide.corners, AHEAD);
        let (mut corners, fine) = exact(target, wide.arrives && rest >= wide.corners.len())?;
        if fine.arrives {
            corners.extend(wide.corners.iter().skip(rest));
        }
        let way = Way { corners, arrives: wide.arrives && fine.arrives };
        if way.arrives {
            return Some(way);
        }
        let left = way.corners.last().map_or(f64::MAX, |last| last.distance(asks.to));
        if best.as_ref().is_none_or(|(least, _)| left < *least) {
            best = Some((left, way));
        }
        if fine.arrives || cfg!(fault = "the_same_dead_end_again") {
            break;
        }
        let mut before = asks.from;
        let gap = (1..=(AHEAD / 2.0) as usize)
            .map(|part| along(asks.from, &wide.corners, part as f64 * 2.0).0)
            .find(|at| {
                let missed = !knows(&fine, *at);
                if !missed {
                    before = *at;
                }
                missed
            });
        shut.push(gap.map_or(target, |at| before + (at - before) * 0.75));
        // All of this piece that nobody gets to, or a closed yard would take a try for each of its corners.
        let missed = (1..=AHEAD as usize).map(|part| along(asks.from, &wide.corners, part as f64).0);
        shut.extend(missed.filter(|at| !knows(&fine, *at)));
    }
    best.map(|(_, way)| way)
}

/// Whether a point is over or under some land.
fn is_on(grid: &das_ground::Grid, at: DVec3) -> bool {
    let found = grid.locate(at);
    let inside = |along: f64| (0.0..=f64::from(grid.cells)).contains(&along);
    at.is_finite() && inside(found.x) && inside(found.y)
}

/// The point so many metres along a way, and which corner comes after it.
fn along(from: DVec3, way: &[DVec3], metres: f64) -> (DVec3, usize) {
    let (mut at, mut left) = (from, metres);
    for (i, corner) in way.iter().enumerate() {
        let far = at.distance(*corner);
        if far > left {
            return (at + (*corner - at) * (left / far), i);
        }
        (at, left) = (*corner, left - far);
    }
    (at, way.len())
}

/// The ground close by, as it is felt.
struct Close<'a> {
    world: &'a World,
    space: &'a Space,
    shell: &'a Arc<Shell>,
    place: Entity,
    legs: &'a Legs,
}

impl Terrain for Close<'_> {
    fn grid(&self) -> (&das_ground::Grid, i32) {
        let grid = &self.shell.field().grid;
        (grid, ((FINE / grid.cell).round().max(1.0) as u32).next_power_of_two() as i32)
    }

    fn drop(&self) -> f32 {
        DROP
    }

    fn is_clear(&self, from: DVec3, to: DVec3) -> bool {
        let legs = self.legs;
        let hips = (self.shell.field().grid.up(from) * (legs.step + legs.radius + 0.1)).wide();
        let far = from.distance(to) as f32;
        let mut gone = 0.0;
        // As far on each time as there is certainly nothing.
        for _ in 0..12 {
            let at = from + hips + (to - from) * f64::from(gone / far.max(0.01));
            let free = das_physics::Ground::distance(&**self.shell, at).0 - legs.radius * 0.8;
            if free < 0.0 && !cfg!(fault = "trunks_are_air") {
                return false;
            }
            gone += free.max(0.2);
            if gone >= far {
                break;
            }
        }
        true
    }

    fn look(&self, node: Node) -> Stand {
        let (zero, up) = node.middle(self);
        let on = self.shell.open_surface(zero);
        let up = up.narrow();
        let high = (on - zero).narrow().dot(up);
        let water = das_physics::Ground::water_over(&**self.shell, on).unwrap_or(0.0).max(0.0);
        let legs = self.legs;
        // A trunk, a stone or a steep side of a hole.
        let hips = on + (up * (legs.step + legs.radius + 0.1)).wide();
        let free = das_physics::Ground::distance(&**self.shell, hips).0;
        let trunk = free < legs.radius * 0.9 && !cfg!(fault = "trunks_are_air");
        // Next to a trunk it would be how steep the bark is.
        let level = if trunk { 1.0 } else { das_physics::Ground::distance(&**self.shell, on).1.dot(up) };
        Stand { high, water, level, blocked: trunk || self.is_built_on(on, up) }
    }
}

impl Close<'_> {
    /// Whether a ship, a wall or a crate is where somebody would stand.
    pub(crate) fn is_built_on(&self, on: DVec3, up: Vec3) -> bool {
        let legs = self.legs;
        let tall = (legs.height - legs.step).max(legs.radius * 2.0);
        let middle = on + (up * (legs.step + tall / 2.0)).wide();
        let spot = Spot { at: middle, place: self.place, turn: Quat::NONE };
        let what = What { ground_within: 0.0, ..What::layers(layer::SOLID) };
        let near = self.space.near(self.world, &spot, tall / 2.0, what);
        let me = Placed {
            form: Form::capsule(legs.radius, tall),
            at: Vec3::ZERO,
            turn: Quat::between(Vec3::Y, up),
        };
        near.things().iter().any(|(_, thing)| gap(&me, thing).distance < 0.02)
    }
}
