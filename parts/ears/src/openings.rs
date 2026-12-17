//! Where a sound can come through: openings in walls and the ends of them.

use das_entity::{Entity, World};
use das_math::{DVec3, Vec3, cos, sin};
use das_physics::{Space, What};
use das_place::Spot;

/// Ways around in one ring.
const RING: usize = 48;
/// Rays in each picture.
const AT_ONCE: usize = 8;
const FAR: f32 = 60.0;
/// Where the next way goes this much further, in metres, there is an edge.
const JUMP: f32 = 1.2;
/// So far behind the edge one looks around it.
const PAST: f32 = 0.7;
/// Edges that count, for the ear and for each of those.
const MOST: usize = 6;

/// What can be seen around one point.
#[derive(Clone, Debug)]
struct Ring {
    at: DVec3,
    walls: [f32; RING],
    /// How many of its ways have been looked at.
    known: usize,
}

impl Ring {
    fn new(at: DVec3) -> Self {
        Self { at, walls: [0.0; RING], known: 0 }
    }

    fn way(i: usize) -> Vec3 {
        let round = i as f32 * std::f32::consts::TAU / RING as f32;
        Vec3::new(cos(round), 0.0, sin(round))
    }

    fn look(&mut self, world: &World, space: &Space, place: Entity, what: What) {
        let from = Spot { at: self.at, place, ..Spot::default() };
        let hit = space.ray(world, &from, Self::way(self.known % RING) * FAR, what);
        self.walls[self.known % RING] = hit.map_or(FAR, |hit| hit.part * FAR);
        self.known += 1;
    }

    /// Points a little past each edge. The widest openings come first.
    fn edges(&self) -> Vec<DVec3> {
        let mut all: Vec<(f32, DVec3)> = (0..RING)
            .filter_map(|i| {
                let next = (i + 1) % RING;
                let (a, b) = (self.walls[i], self.walls[next]);
                let (short, long, way) = if a < b { (a, b, next) } else { (b, a, i) };
                let past = Self::way(way) * (short + PAST);
                (long - short > JUMP).then(|| (long - short, self.at + past.wide()))
            })
            .collect();
        all.sort_by(|a, b| b.0.total_cmp(&a.0));
        all.truncate(MOST);
        all.into_iter().map(|(_, at)| at).collect()
    }
}

/// The way of a sound around corners.
pub struct Way {
    /// Where it arrives from.
    pub first: Vec3,
    pub metres: f32,
    pub corners: u32,
}

#[derive(Clone, Debug, Default)]
pub struct Openings {
    place: Entity,
    /// The ring around the ear that is being looked at.
    looking: Option<Ring>,
    /// The same around each edge.
    further: Vec<Ring>,
    /// Each edge, and the edges that can be seen from there. This is what counts until all rings are done again.
    edges: Vec<(DVec3, Vec<DVec3>)>,
}

impl Openings {
    /// Looks a little further. `ear` is upright.
    pub fn look(&mut self, world: &World, space: &Space, ear: &Spot, what: What) {
        if ear.place != self.place || !ear.at.is_finite() {
            *self = Self { place: ear.place, ..Self::default() };
        }
        if !ear.at.is_finite() {
            return;
        }
        // At first a whole ring, so that the first sound behind a wall is right.
        let count = if self.edges.is_empty() && self.looking.is_none() { RING } else { AT_ONCE };
        for _ in 0..count {
            let ring = self.looking.get_or_insert_with(|| Ring::new(ear.at));
            if ring.known < RING {
                ring.look(world, space, ear.place, what);
                if ring.known == RING {
                    let edges = ring.edges();
                    self.further = edges.iter().map(|at| Ring::new(*at)).collect();
                    // Whoever walks needs the near edges at once. What was seen from the old ones is still about right.
                    let old = std::mem::take(&mut self.edges);
                    let near = |at: DVec3| {
                        let known = old.iter().filter(|(old, _)| old.distance(at) < 2.0);
                        known
                            .min_by(|a, b| a.0.distance(at).total_cmp(&b.0.distance(at)))
                            .map_or_else(Vec::new, |(_, beyond)| beyond.clone())
                    };
                    self.edges = edges.into_iter().map(|at| (at, near(at))).collect();
                }
            } else if let Some(i) = self.further.iter().position(|ring| ring.known < RING) {
                self.further[i].look(world, space, ear.place, what);
                if self.further[i].known == RING {
                    self.edges[i].1 = self.further[i].edges();
                }
            } else {
                self.looking = None;
            }
        }
    }

    /// The shortest way to `end` around one corner, or else around two.
    pub fn way_to(&self, ear: &Spot, end: DVec3, free: &impl Fn(DVec3, DVec3) -> bool) -> Option<Way> {
        if ear.place != self.place {
            return None;
        }
        let long =
            |points: &[DVec3]| -> f64 { points.windows(2).map(|pair| pair[0].distance(pair[1])).sum() };
        let way = |points: &[DVec3]| Way {
            first: (points[1] - ear.at).narrow().direction_or(Vec3::Z),
            metres: long(points) as f32,
            corners: points.len() as u32 - 2,
        };
        let mut one: Vec<_> = self.edges.iter().map(|(at, _)| [ear.at, *at, end]).collect();
        one.sort_by(|a, b| long(a).total_cmp(&long(b)));
        // The ear may have moved since, so the way to the edge is looked at as well.
        if let Some(points) = one.iter().find(|p| free(p[1], p[2]) && free(p[0], p[1])) {
            return Some(way(points));
        }
        #[cfg(fault = "sound_turns_only_one_corner")]
        return None;
        #[cfg(not(fault = "sound_turns_only_one_corner"))]
        {
            let pairs =
                self.edges.iter().flat_map(|(at, beyond)| beyond.iter().map(move |next| (*at, *next)));
            let mut two: Vec<_> = pairs.map(|(at, next)| [ear.at, at, next, end]).collect();
            two.sort_by(|a, b| long(a).total_cmp(&long(b)));
            let found = two.iter().take(MOST).find(|p| free(p[2], p[3]) && free(p[0], p[1]));
            found.map(|points| way(points))
        }
    }
}
