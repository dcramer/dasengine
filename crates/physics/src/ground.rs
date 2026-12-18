//! Ground that is worked out where someone asks, and not built from shapes: hills, planets, caves.
//!
//! It only has to say how far a point is from its surface. A smooth distance has no edges inside it, so nothing trips
//! over the border between two triangles.

use crate::{
    collider::{Core, Form},
    gap::{Gap, Placed, Touch},
    patch::Patch,
};
use das_entity::{Derived, Entity, World};
use das_math::{DVec3, Vec3, cos, sin};
use das_place::Frame;
use std::{collections::BTreeMap, fmt, sync::Arc};

/// The ground of one place.
pub trait Ground: fmt::Debug + Send + Sync {
    /// Metres from the surface at a point of its place, less than 0 below it, and the way up from the surface, which
    /// has a length of 1. Exact within a metre of the surface. Further above it may say less, but never more. Further
    /// below it only has to be less than -1, because nothing ever is there.
    fn distance(&self, at: DVec3) -> (f32, Vec3);
    /// Nothing of it is further from the middle of its place.
    fn reach(&self) -> f64;
    /// Metres from a point up to the surface of the water over it, less than 0 above that. `None` for ground without
    /// water. Water is everywhere below one level, in caves as well.
    fn water_over(&self, _: DVec3) -> Option<f32> {
        None
    }
    /// Where the water at a point goes, in metres a second.
    fn water_flow(&self, _: DVec3) -> Vec3 {
        Vec3::ZERO
    }
}

/// The same for the ground of a place, if it has any. A ship is another place than the sea around it, so it is dry
/// inside.
pub fn water_over(world: &World, place: Entity, at: DVec3) -> Option<f32> {
    world.derived_before::<Grounds>()?.0.get(&place)?.water_over(at)
}

/// Where the water at a point goes, in metres a second. Whatever floats or swims there goes with it.
pub fn water_flow(world: &World, place: Entity, at: DVec3) -> Vec3 {
    let Some(grounds) = world.derived_before::<Grounds>() else { return Vec3::ZERO };
    grounds.0.get(&place).map_or(Vec3::ZERO, |ground| ground.water_flow(at))
}

/// Which place has which ground. Whoever makes ground puts it here with [`World::set_derived`] in `Game::prepare`, and
/// [`Space`](crate::Space) finds it. It stays until it is replaced.
#[derive(Clone, Debug, Default)]
pub struct Grounds(pub BTreeMap<Entity, Arc<dyn Ground>>);

impl Derived for Grounds {
    fn refresh(&mut self, _: &World) {}
}

/// Ground, seen from somewhere near it.
#[derive(Clone, Debug)]
pub(crate) struct GroundHere {
    pub ground: Arc<dyn Ground>,
    /// From the axes of the question to those of the ground.
    frame: Frame,
    /// Where the question starts, in the place of the ground.
    start: DVec3,
}

/// Points of a shape are no further apart than this, so ground can only come up a little between them.
const STEP: f32 = 0.7;
/// Closer than this to the wanted distance counts as there.
const CLOSE: f32 = 1e-3;

/// Calls `visit` with points on the hard middle of a shape. What is flat can only meet smooth ground near one of them.
/// `down` is the way to the ground, along the axes of the shape.
fn feelers(form: &Form, down: Vec3, mut visit: impl FnMut(Vec3)) {
    let count = |length: f32| ((length / STEP).ceil() as i32).clamp(1, 8);
    let at = |i: i32, count: i32, half: f32| half * (2.0 * i as f32 / count as f32 - 1.0);
    match form.core {
        Core::Line(0.0) => visit(Vec3::ZERO),
        Core::Line(half) => {
            let count = count(half * 2.0).max(2);
            (0..=count).for_each(|i| visit(Vec3::Y * at(i, count, half)));
        }
        Core::Box(half) => {
            let counts = [half.x, half.y, half.z].map(|half| count(half * 2.0));
            let edge = |i: i32, count: i32| i == 0 || i == count;
            for x in 0..=counts[0] {
                for y in 0..=counts[1] {
                    for z in 0..=counts[2] {
                        if edge(x, counts[0]) || edge(y, counts[1]) || edge(z, counts[2]) {
                            let [cx, cy, cz] = counts;
                            visit(Vec3::new(at(x, cx, half.x), at(y, cy, half.y), at(z, cz, half.z)));
                        }
                    }
                }
            }
        }
        Core::Cylinder { radius, half } => {
            let count = count(half * 2.0);
            for i in 0..=count {
                for around in 0..12 {
                    let angle = around as f32 * std::f32::consts::FRAC_PI_6;
                    visit(Vec3::new(cos(angle) * radius, at(i, count, half), sin(angle) * radius));
                }
            }
            // The lowest point of a tilted rim is seldom one of those twelve.
            visit(form.core.furthest(down));
        }
        Core::Wedge(half) => {
            let (across, back) = (count(half.x * 2.0), count(half.z * 2.0));
            for x in 0..=across {
                for z in 0..=back {
                    let (x, z) = (at(x, across, half.x), at(z, back, half.z));
                    visit(Vec3::new(x, -half.y, z));
                    visit(Vec3::new(x, -z / half.z * half.y, z));
                }
            }
        }
    }
}

impl GroundHere {
    /// `frame` is how the place of the question sits in that of the ground, and `start` is where it starts there.
    pub fn new(ground: Arc<dyn Ground>, frame: Frame, start: DVec3) -> Self {
        Self { ground, frame, start }
    }

    fn distance(&self, at: Vec3) -> (f32, Vec3) {
        let (far, up) = self.ground.distance(self.start + self.frame.turn.turn(at).wide());
        (far, self.frame.turn.inverse().turn(up))
    }

    /// False if nothing of it is within so many metres of where the question starts.
    pub fn may_reach(&self, reach: f32) -> bool {
        self.distance(Vec3::ZERO).0 <= reach
    }

    /// How far a body is from it. `None` if that is certainly more than `margin`.
    pub fn gap(&self, body: &Placed, margin: f32) -> Option<Gap> {
        let (far, up) = self.distance(body.at);
        if far > body.form.reach() + margin {
            return None;
        }
        let mut best: Option<Gap> = None;
        feelers(&body.form, body.turn.inverse().turn(-up), |point| {
            let at = body.at + body.turn.turn(point);
            let (far, normal) = self.distance(at);
            if best.is_none_or(|best| far - body.form.rounding < best.distance) {
                best = Some(Gap { distance: far - body.form.rounding, normal, point: at - normal * far });
            }
        });
        best.filter(|gap| gap.distance <= margin)
    }

    /// The smallest gap, and how many metres it can surely move along `ahead` before any part of it is `margin` away.
    /// What only slides past comes no closer, however near it is: a wheel beside a trunk would need hundreds of steps if
    /// each were as short as the gap.
    fn free_way(&self, body: &Placed, ahead: Vec3, margin: f32) -> Option<(Gap, f32)> {
        /// The ground may bend, so nothing is trusted for longer than this.
        const TRUSTED: f32 = 0.02;
        let up = self.distance(body.at).1;
        let (mut best, mut free): (Option<Gap>, f32) = (None, f32::MAX);
        feelers(&body.form, body.turn.inverse().turn(-up), |point| {
            let at = body.at + body.turn.turn(point);
            let (far, normal) = self.distance(at);
            let distance = far - body.form.rounding;
            if best.is_none_or(|best| distance < best.distance) {
                best = Some(Gap { distance, normal, point: at - normal * far });
            }
            let (left, closes) = (distance - margin, -ahead.dot(normal));
            let slides = left.max(CLOSE * 0.5) / closes.max(CLOSE);
            let slides = if cfg!(fault = "what_slides_past_creeps") { 0.0 } else { slides };
            free = free.min(left.max(slides.min(TRUSTED)));
        });
        Some((best?, free))
    }

    /// A sweep for questions, where starting inside counts as meeting it at once.
    pub fn arrive(&self, body: &Placed, way: Vec3) -> Option<Touch> {
        if let Some(gap) = self.gap(body, 0.0) {
            return Some(Touch { part: 0.0, normal: gap.normal, point: gap.point });
        }
        self.sweep(body, way, 0.0)
    }

    /// Moves a body along `way` until it is `margin` away. `None` if it never gets that close, or if it is already
    /// that close and moves away.
    pub fn sweep(&self, body: &Placed, way: Vec3, margin: f32) -> Option<Touch> {
        let length = way.length();
        if length <= 0.0 {
            return None;
        }
        let reach = body.form.reach() + margin;
        let mut part = 0.0;
        let mut before: Option<(f32, f32)> = None;
        for _ in 0..200 {
            let moved = Placed { at: body.at + way * part, ..*body };
            // From far away, one question is enough.
            let far = self.distance(moved.at).0 - reach;
            let left = if far > 1.0 {
                far
            } else {
                let (gap, free) = self.free_way(&moved, way * (1.0 / length), margin)?;
                let left = gap.distance - margin;
                let comes = -way.dot(gap.normal) > length * 1e-4;
                if left <= CLOSE && comes {
                    // Between the last two steps, in case it went in.
                    let back = before.filter(|(_, last)| left < 0.0 && *last > 0.0);
                    let part = back.map_or(part, |(at, last)| at + (part - at) * (last / (last - left)));
                    return Some(Touch { part, normal: gap.normal, point: gap.point });
                }
                free
            };
            if part >= 1.0 {
                return None;
            }
            before = Some((part, left));
            // Grazing takes many steps, so they grow with the way. A ray over a hundred metres may be a little less exact.
            part = (part + left.max(CLOSE * 0.5 + part * length * 2e-4) / length).min(1.0);
        }
        None
    }

    /// Where this ground, which must be round, touches another: up to four points, and the way out for this one.
    pub fn meet(&self, other: &Self, margin: f32, mut visit: impl FnMut(Patch)) {
        /// Ways from the middle on which feelers begin, and how often each looks for a place that is closer.
        const FEELERS: usize = 32;
        const LOOKS: usize = 14;
        let middle = self.frame.turn.inverse().turn((-self.start).narrow());
        let reach = self.ground.reach() as f32;
        let (far, up) = other.distance(middle);
        if far > reach + margin {
            return;
        }
        let mut found: Vec<(Vec3, f32, Vec3)> = Vec::new();
        let (side, ahead) = {
            let side = up.cross(if up.y.abs() < 0.9 { Vec3::Y } else { Vec3::X }).direction_or(Vec3::X);
            (side, side.cross(up))
        };
        for i in 0..FEELERS {
            // Spread evenly over the half that is towards the other one.
            let down = 1.0 - (i as f32 + 0.5) / FEELERS as f32;
            let (wide, around) = ((1.0 - down * down).max(0.0).sqrt(), i as f32 * 2.399_963);
            let way = side * (cos(around) * wide) + ahead * (sin(around) * wide) - up * down;
            // In from outside, down to our own surface.
            let mut at = middle + way * reach;
            // Nothing meets on this side. To ask our own ground here could mean working it out first.
            if other.distance(at).0 > reach * 0.35 + margin {
                continue;
            }
            for _ in 0..12 {
                let left = self.distance(at).0;
                at -= way * left.max(-1.0);
                if left.abs() < 0.01 {
                    break;
                }
            }
            // Then along it to where the other one is closest.
            let mut step = reach * 0.15;
            let mut best = (other.distance(at), at);
            for _ in 0..LOOKS {
                let ((_, normal), at) = best;
                let own = self.distance(at).1;
                let along = normal - own * normal.dot(own);
                let next = at - along.direction_or(Vec3::ZERO) * step;
                let (left, own) = self.distance(next);
                let next = next - own * left;
                let seen = other.distance(next);
                if seen.0 < best.0.0 && self.distance(next).0.abs() < 0.2 {
                    best = (seen, next);
                } else {
                    step *= 0.5;
                }
            }
            let ((apart, normal), at) = best;
            if apart <= margin && self.distance(at).0.abs() < 0.2 {
                found.push((at - normal * (apart * 0.5), apart, normal));
            }
        }
        found.sort_by(|a, b| a.1.total_cmp(&b.1));
        let mut held: Vec<Vec3> = Vec::new();
        for (at, apart, normal) in found {
            if held.len() < 4 && held.iter().all(|other| other.distance(at) > reach * 0.04) {
                held.push(at);
                visit(Patch::point(normal, at, apart));
            }
        }
    }

    /// Where a shape rests on it: up to four points, each with its own way up.
    pub fn patches(&self, body: &Placed, margin: f32, mut visit: impl FnMut(Patch)) {
        let (far, up) = self.distance(body.at);
        if far > body.form.reach() + margin {
            return;
        }
        let mut found: Vec<(Vec3, f32, Vec3)> = Vec::new();
        feelers(&body.form, body.turn.inverse().turn(-up), |point| {
            let at = body.at + body.turn.turn(point);
            let (far, normal) = self.distance(at);
            let apart = far - body.form.rounding;
            if apart <= margin {
                found.push((at - normal * (body.form.rounding + apart * 0.5), apart, normal));
            }
        });
        let Some(deepest) = best(&found, |(_, apart, _)| -apart) else { return };
        // A corner that is almost as deep holds better than the middle of a side.
        let least = found[deepest].1 + 0.002;
        let out = |(at, apart, _): &(Vec3, f32, Vec3)| {
            (*at - body.at).length_squared() - (apart - least).max(0.0) * 1e9
        };
        let deepest = best(&found, out).unwrap_or(deepest);
        let a = found[deepest].0;
        let second = best(&found, |(at, ..)| (*at - a).length_squared()).unwrap_or(deepest);
        let across = (found[second].0 - a).cross(found[deepest].2);
        let third = best(&found, |(at, ..)| (*at - a).dot(across)).unwrap_or(deepest);
        let fourth = best(&found, |(at, ..)| -(*at - a).dot(across)).unwrap_or(deepest);
        let mut done: Vec<usize> = Vec::with_capacity(4);
        for i in [deepest, second, third, fourth] {
            if !done.contains(&i) {
                done.push(i);
                let (at, apart, normal) = found[i];
                visit(Patch::point(normal, at, apart));
            }
        }
    }
}

/// The first one that is worth most.
fn best(found: &[(Vec3, f32, Vec3)], worth: impl Fn(&(Vec3, f32, Vec3)) -> f32) -> Option<usize> {
    let better = |best: usize, i: usize| if worth(&found[i]) > worth(&found[best]) { i } else { best };
    (!found.is_empty()).then(|| (1..found.len()).fold(0, better))
}
