//! Sound that belongs where it is. Call [`Ears::listen`] in every picture, give the answer to `page.room`, and get what
//! `page.play` needs from [`Ears::heard`]:
//!
//! ```ignore
//! page.room(self.ears.listen(world, &space, eye, now, solid));
//! page.play("shot", self.ears.heard(world, Some(&space), eye, at, 1.0, solid));
//! ```
//!
//! What is hidden behind walls is heard from the doorway it comes through, around up to two corners. For that the ears look
//! for openings, a little in each picture.

mod openings;

use das_client::{Heard, Room};
use das_entity::World;
use das_math::{DVec3, Quat, Vec3, cos, exp, sin};
use das_physics::{Space, What};
use das_place::{Place, Spot};
use openings::Openings;

/// Ways that are looked at, a few in each picture.
const WAYS: usize = 32;
const AT_ONCE: usize = 4;
/// A wall further away than this throws nothing back that one would notice.
const FAR: f32 = 120.0;
/// Nor does ground, unless it is close.
const GROUND: f32 = 25.0;
/// How far a sound gets around an edge, in metres.
const AROUND: f32 = 1.1;
/// Metres a second of the ship or car around the ears, from which on what is outside goes by too fast.
const FAST: f32 = 5.0;
/// Metres at which a sound is half as loud as at the ear, as in the browser.
const NEAR: f32 = 5.0;
/// Nobody hears what is further away, unless it is very loud.
const DEAF: f32 = 4000.0;

/// What one pair of ears knows about where it is.
#[derive(Clone, Debug)]
pub struct Ears {
    /// Metres to the wall in each way. `None` is open.
    walls: [Option<f32>; WAYS],
    next: usize,
    room: Room,
    /// When we listened last, in seconds.
    last: Option<f64>,
    openings: Openings,
}

impl Default for Ears {
    fn default() -> Self {
        Self {
            walls: [None; WAYS],
            next: 0,
            room: Room::default(),
            last: None,
            openings: Openings::default(),
        }
    }
}

/// All around and up. What is below is always near, and says nothing.
fn way(i: usize) -> Vec3 {
    let up = -0.15 + 1.1 * (i as f32 + 0.5) / WAYS as f32;
    let round = i as f32 * 2.399_963;
    let wide = (1.0 - up * up).max(0.0).sqrt();
    Vec3::new(wide * cos(round), up, wide * sin(round))
}

impl Ears {
    /// Looks around a little, and says what the room is like. `eye` must stand upright in its place as people do; for one
    /// that does not, only the turn of the place counts.
    pub fn listen(&mut self, world: &World, space: &Space, eye: &Spot, now: f64, what: What) -> Room {
        let from = Spot { turn: Quat::NONE, ..*eye };
        // Whoever drives past everything hears no echo of the ground, and each new piece of it would have to be worked out
        // first. The walls of the ship or car count as always.
        let fast = world.get::<Place>(eye.place).is_some_and(|place| place.velocity.length() > FAST);
        let what = what.near_ground(if fast { 0.0 } else { GROUND });
        // At first all at once. Later the ways take turns.
        let count = if self.last.is_none() { WAYS } else { AT_ONCE };
        for _ in 0..count {
            // Steps of 5 spread the ways of each picture over all sides.
            self.next = (self.next + 5) % WAYS;
            let hit = space.ray(world, &from, way(self.next) * FAR, what);
            self.walls[self.next] = hit.map(|hit| hit.part * FAR);
        }
        // Under the open sky only buildings have doorways. In a cave the ground has them as well.
        let doorways = if self.room.open > 0.5 { what.near_ground(0.0) } else { what };
        self.openings.look(world, space, &from, doorways);
        let hits = self.walls.iter().flatten();
        let count = hits.clone().count();
        let open = 1.0 - count as f32 / WAYS as f32;
        // The middle one of all walls: one long corridor does not make a hall.
        let mut far: Vec<f32> = hits.copied().collect();
        far.sort_by(f32::total_cmp);
        let size = far.get(count / 2).copied().unwrap_or(FAR);
        let seconds = self.last.map_or(f64::INFINITY, |last| now - last) as f32;
        let step = if seconds < 1.0 { 1.0 - exp(-seconds.max(0.0) * 5.0) } else { 1.0 };
        self.last = Some(now);
        self.room.size += (size - self.room.size) * step;
        self.room.open += (open - self.room.open) * step;
        self.room
    }

    /// How something at `at`, in the place of the eye, is heard. `loud` is 1 for as loud as its text says.
    pub fn heard(
        &self,
        world: &World,
        space: Option<&Space>,
        eye: &Spot,
        at: DVec3,
        loud: f32,
        what: What,
    ) -> Heard {
        let way = (at - eye.at).narrow();
        let seen = Heard { loud, ..Heard::from(eye.turn.inverse().turn(way)) };
        let metres = way.length();
        let Some(space) = space.filter(|_| metres > 0.8 && metres < DEAF) else { return seen };
        // A little short of both ends, which may touch a wall.
        let ahead = way * (1.0 / metres);
        let free = |from: DVec3, to: DVec3| {
            let start = Spot { at: from, place: eye.place, turn: Quat::NONE };
            space.is_clear(world, &start, (to - from).narrow(), what, &[])
        };
        let end = at - (ahead * (metres * 0.1).min(0.3)).wide();
        if free(eye.at, end) {
            return seen;
        }
        // It comes around edges, but not all of it.
        let side = ahead.cross(Vec3::Y).direction_or(Vec3::X);
        let up = side.cross(ahead);
        let ways = [side, -side, up, -up].map(|way| eye.at + (way * AROUND).wide());
        let around = ways.into_iter().filter(|ear| free(eye.at, *ear) && free(*ear, end)).count();
        #[cfg(fault = "walls_are_air")]
        let around = around + 4;
        let behind = 1.0 - (around as f32 * 0.3).min(1.0);
        let through = Heard { loud: loud * (0.85 - 0.35 * behind), dull: 0.12 + 0.5 * behind, ..seen };
        if behind <= 0.5 {
            return through;
        }
        // Or it comes through a door. That way is longer, but nothing is in it.
        let Some(way) = self.openings.way_to(eye, end, &free) else { return through };
        let corners = way.corners as f32;
        let round = Heard {
            loud: loud * (1.0 - 0.12 * corners),
            dull: 0.10 + 0.14 * corners,
            ..Heard::from(eye.turn.inverse().turn(way.first * way.metres))
        };
        let strong = |heard: &Heard, metres: f32| heard.loud * (1.0 - heard.dull) / (NEAR + metres);
        if strong(&round, way.metres) > strong(&through, metres) { round } else { through }
    }
}
