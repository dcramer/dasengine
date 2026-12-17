//! Flocks of birds, for the picture alone. The server knows nothing about them, and still everybody sees the same birds
//! in the same places: where a flock is follows from the seed and the time of the world.
//!
//! ```text
//! let wings = Wings::new(&loaded.model)?;                                  // once
//! flocks.scare(at, 25.0);                                                  // for whoever walks about, and for shots
//! for bird in flocks.show(&Birds::START, &sky, ground) {                   // once in every picture
//!     loaded.show(scene, body_at(bird.at, bird.turn), wings.pose(&bird));
//! }
//! ```

mod wings;

pub use wings::Wings;

use das_math::{DVec3, Quat, Random, Vec3, exp, mixed, sin, sin_cos};
use std::collections::HashMap;
use std::f64::consts::TAU;

/// The fewest seconds in which a flock lands. A wide circle takes longer.
const LANDS: f32 = 7.0;
/// Taking off takes this much of the time that landing does.
const LEAVES: f32 = 0.75;
/// Seconds in which all go to sleep.
const DUSK: f32 = 18.0;
/// Seconds that a flock stays in the air after a fright.
const SCARED: f64 = 20.0;
/// Between two looks at a path, to see where a bird is heading. Seconds.
const APART: f64 = 0.06;
/// More places than this are not remembered.
const REMEMBERED: usize = 6000;

/// One kind of bird, and how it lives.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Birds {
    pub seed: u64,
    /// The land is divided into squares this wide, in metres, and in each there is a flock this often, from 0 to 1.
    pub square: f32,
    pub often: f32,
    /// The fewest and the most in a flock.
    pub flock: [u32; 2],
    /// Metres between birds in the air.
    pub apart: f32,
    /// How wide their circles are, and how high they fly over the highest ground below. Metres.
    pub wide: [f32; 2],
    pub high: [f32; 2],
    /// Metres a second.
    pub fast: f32,
    /// Strokes of the wings in a second.
    pub strokes: f32,
    /// Seconds in the air, and then on the ground.
    pub flies: f32,
    pub sits: f32,
    /// None are shown further away than this. Metres.
    pub far: f32,
}

impl Birds {
    /// As large as crows.
    pub const START: Self = Self {
        seed: 1,
        square: 170.0,
        often: 0.4,
        flock: [25, 70],
        apart: 1.5,
        wide: [28.0, 55.0],
        high: [15.0, 30.0],
        fast: 11.0,
        strokes: 3.2,
        flies: 75.0,
        sits: 40.0,
        far: 380.0,
    };
}

/// The moment of a picture.
#[derive(Clone, Copy, Debug)]
pub struct Sky {
    /// The number of the place, so that they start anew in another.
    pub place: u64,
    /// The eye in that place.
    pub eye: DVec3,
    /// Seconds of the world, the same for everybody.
    pub now: f64,
    /// Seconds since the last picture.
    pub seconds: f32,
    /// They sleep on the ground.
    pub night: bool,
}

/// One bird in one picture.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bird {
    /// Different for each, and the same in every picture.
    pub id: u64,
    pub at: DVec3,
    pub turn: Quat,
    /// Where its wings are in their stroke, in radians, and how far they go, from 0 for gliding to 1.
    pub stroke: f32,
    pub effort: f32,
    /// 0 with its wings spread, 1 with them at its sides.
    pub folded: f32,
    /// How deep its head is down to peck, from 0 to 1.
    pub pecks: f32,
}

struct One {
    seat: DVec3,
    faces: Quat,
    /// It flies this many seconds behind the first.
    behind: f64,
    beside: Vec3,
    own: f32,
}

struct Flock {
    id: u64,
    middle: DVec3,
    up: Vec3,
    level: [Vec3; 2],
    wide: f32,
    high: f32,
    /// Where it is in its circles and in its day, when the world begins.
    begins: f64,
    /// Seconds that landing takes.
    lands: f32,
    bends: [f32; 2],
    birds: Vec<One>,
    scared: f64,
    /// 0 when calm and 1 when all have to be in the air, and how quickly that changes.
    fright: f32,
    rises: f32,
}

/// All flocks around one pair of eyes.
#[derive(Default)]
pub struct Flocks {
    place: u64,
    kind: Option<Birds>,
    /// The time that they fly by. It follows the world's, which can be uneven.
    time: f64,
    known: HashMap<[i32; 3], Option<Flock>>,
    sleep: f32,
    frights: Vec<(DVec3, f32)>,
    left: Vec<DVec3>,
}

impl Flocks {
    /// Everybody that sits within so many metres takes off in the next picture.
    pub fn scare(&mut self, at: DVec3, metres: f32) {
        if at.is_finite() && metres.is_finite() {
            self.frights.push((at, metres));
        }
    }

    /// Where flocks took off in fright in the last picture, for the sound of their wings.
    pub fn left(&self) -> &[DVec3] {
        &self.left
    }

    /// All birds that can be seen. `ground` gives the ground under or over a point and what is up there, or nothing
    /// where birds do not live. It is asked only once for each flock.
    pub fn show(
        &mut self,
        kind: &Birds,
        sky: &Sky,
        ground: impl Fn(DVec3) -> Option<(DVec3, Vec3)>,
    ) -> Vec<Bird> {
        self.left.clear();
        let frights = std::mem::take(&mut self.frights);
        let sensible = kind.square > 1.0 && kind.far.is_finite() && kind.fast > 0.0 && kind.wide[0] > 0.0;
        if !sensible || !sky.eye.is_finite() || !sky.now.is_finite() {
            return Vec::new();
        }
        if self.place != sky.place || self.kind != Some(*kind) || self.known.len() > REMEMBERED {
            self.known.clear();
            (self.place, self.kind) = (sky.place, Some(*kind));
        }
        let seconds = if sky.seconds.is_finite() { sky.seconds.clamp(0.0, 0.1) } else { 0.0 };
        let due = self.time + f64::from(seconds);
        let off = sky.now - due;
        self.time = if off.abs() > 1.0 { sky.now } else { due + off * f64::from(seconds) };
        let sky = &Sky { now: self.time, ..*sky };
        let night = if sky.night { 1.0 } else { 0.0 };
        self.sleep += (night - self.sleep).clamp(-seconds / DUSK, seconds / DUSK);
        let square = f64::from(kind.square);
        let cell = |at: DVec3| at.to_array().map(|v| (v / square).floor() as i32);
        let own = cell(sky.eye);
        let reach = ((kind.far / kind.square).ceil() as i32).clamp(1, 4);
        let mut seen = Vec::new();
        for x in -reach..=reach {
            for y in -reach..=reach {
                for z in -reach..=reach {
                    let here = [own[0] + x, own[1] + y, own[2] + z];
                    let settle = || {
                        let middle = DVec3::new(f64::from(here[0]), f64::from(here[1]), f64::from(here[2]));
                        let middle = (middle + DVec3::new(0.5, 0.5, 0.5)) * square;
                        // Each piece of ground belongs to one cube only.
                        ground(middle).filter(|(at, _)| cell(*at) == here)?;
                        Flock::new(kind, here, middle, &ground)
                    };
                    let flock = self.known.entry(here).or_insert_with(settle);
                    let Some(flock) = flock else { continue };
                    if flock.middle.distance(sky.eye) > f64::from(kind.far) {
                        continue;
                    }
                    if flock.settle_down(kind, sky, seconds, &frights) {
                        self.left.push(flock.middle);
                    }
                    let now = (sky.now, self.sleep);
                    seen.extend(flock.birds.iter().enumerate().map(|(i, one)| flock.bird(kind, i, one, now)));
                }
            }
        }
        seen
    }
}

fn smooth(part: f32) -> f32 {
    let part = part.clamp(0.0, 1.0);
    part * part * (3.0 - 2.0 * part)
}

/// An angle that goes round this quickly, exact however old the world is.
fn angle(now: f64, speed: f32) -> f32 {
    (now * f64::from(speed)).rem_euclid(TAU) as f32
}

impl Flock {
    fn new(
        kind: &Birds,
        here: [i32; 3],
        middle: DVec3,
        ground: &impl Fn(DVec3) -> Option<(DVec3, Vec3)>,
    ) -> Option<Self> {
        let id = here.iter().fold(kind.seed, |all, v| mixed(all, u64::from(v.cast_unsigned())));
        let mut random = Random::new(id);
        if !random.chance(kind.often) {
            return None;
        }
        let (_, up) = ground(middle)?;
        let away = kind.square * 0.4;
        let level = Quat::between(Vec3::Y, up);
        let mut level = [level.right(), level.forward()];
        let shift = level[0] * random.between(-away, away) + level[1] * random.between(-away, away);
        let (middle, up) = ground(middle + shift.wide())?;
        level = level.map(|way| way.along_plane(up).direction_or(way));
        let wide = random.between(kind.wide[0], kind.wide[1]);
        // As high as the highest ground under its circles, so that nobody flies into a hill.
        let mut highest = 0.0_f32;
        for step in 0..24 {
            let (s, c) = sin_cos(step as f32 * std::f32::consts::TAU / 8.0);
            let out = wide * [0.5, 1.0, 1.5][step / 8];
            if let Some((at, _)) = ground(middle + (level[0] * (c * out) + level[1] * (s * out)).wide()) {
                highest = highest.max((at - middle).narrow().dot(up));
            }
        }
        #[cfg(fault = "birds_fly_into_hills")]
        let highest = highest * 0.0;
        let count = kind.flock[0] + random.below(kind.flock[1].saturating_sub(kind.flock[0]) + 1);
        // More of them need more room.
        let room = kind.apart * das_math::powf(count.max(1) as f32, 0.4);
        let mut birds = Vec::new();
        for _ in 0..count {
            let mut out = || random.between(-1.0, 1.0);
            let sits = (level[0] * out() + level[1] * out()) * (room * 0.9);
            let beside = Vec3::new(out(), out() * 0.45, out()) * room;
            let (seat, over) = ground(middle + sits.wide()).unwrap_or((middle, up));
            let faces = Quat::between(Vec3::Y, over) * Quat::around(Vec3::Y, out() * std::f32::consts::PI);
            birds.push(One {
                seat,
                faces,
                behind: f64::from(random.unit() * 1.6),
                beside,
                own: random.unit(),
            });
        }
        let high = highest + random.between(kind.high[0], kind.high[1]);
        Some(Self {
            id,
            lands: ((wide * 1.35 + high) / kind.fast).max(LANDS),
            middle,
            up,
            level,
            wide,
            high,
            begins: f64::from(random.unit()) * 1000.0,
            bends: [random.between(0.0, 6.0), random.between(0.0, 6.0)],
            birds,
            scared: f64::NEG_INFINITY,
            fright: 0.0,
            rises: 0.0,
        })
    }

    /// Follows its fear. Says whether it takes off in fright now.
    fn settle_down(&mut self, kind: &Birds, sky: &Sky, seconds: f32, frights: &[(DVec3, f32)]) -> bool {
        let near = |(at, metres): &(DVec3, f32)| at.distance(self.middle) < f64::from(*metres);
        let frightened = frights.iter().any(near);
        #[cfg(fault = "birds_fear_nobody")]
        let frightened = frightened && kind.seed == u64::MAX;
        let mut leaves = false;
        if frightened {
            let sat = self.sits(kind, sky.now, 0.0).max(if sky.night { 1.0 } else { 0.0 });
            leaves = self.fright == 0.0 && sat > 0.5;
            self.scared = sky.now;
        }
        let goal = if sky.now - self.scared < SCARED { 1.0 } else { 0.0 };
        let most = if goal > self.fright { seconds / (self.lands * LEAVES) } else { seconds / self.lands };
        let change = (goal - self.fright).clamp(-most, most);
        self.fright += change;
        self.rises = if seconds > 0.0 { change / seconds } else { 0.0 };
        leaves
    }

    /// How much of it is on the ground, by the hour alone.
    fn sits(&self, kind: &Birds, now: f64, late: f32) -> f32 {
        let (flies, sits) = (kind.flies.max(self.lands), kind.sits.max(0.0));
        if sits < self.lands {
            return 0.0;
        }
        let at = (now + self.begins - f64::from(late)).rem_euclid(f64::from(flies + sits)) as f32;
        if at < flies { 1.0 - smooth(at / (self.lands * LEAVES)) } else { smooth((at - flies) / self.lands) }
    }

    /// Where one is, and how much it sits.
    fn at(&self, kind: &Birds, one: &One, now: f64, sleep: f32, fright: f32) -> (DVec3, f32) {
        let late = one.own * 2.5;
        let sits = self.sits(kind, now, late).max(smooth(sleep * 1.3 - one.own * 0.3));
        let sits = sits * (1.0 - smooth(fright * 1.3 - one.own * 0.3));
        let time = now + self.begins - one.behind;
        let round = kind.fast / (self.wide * 1.15);
        let (s, c) = sin_cos(angle(time, round));
        let x = c + 0.35 * sin(angle(time, round * 2.3) + self.bends[0]);
        let z = s + 0.35 * sin(angle(time, round * 1.7) + self.bends[1]);
        let rises = 0.16 * sin(angle(time, round * 1.3) + self.bends[1]);
        // It drifts about among the others.
        let own = one.own * 6.0;
        let drift = Vec3::new(
            sin(angle(now, 0.31) + own),
            sin(angle(now, 0.43) + own * 2.0) * 0.5,
            sin(angle(now, 0.37) + own * 3.0),
        );
        let beside = one.beside + drift * (kind.apart * 0.7);
        let flat = self.level[0] * (x * self.wide + beside.x) + self.level[1] * (z * self.wide + beside.z);
        let air = self.middle + (flat + self.up * (self.high * (1.0 + rises) + beside.y)).wide();
        (air.blend(one.seat, f64::from(sits)), sits)
    }

    fn bird(&self, kind: &Birds, number: usize, one: &One, (now, sleep): (f64, f32)) -> Bird {
        let look = |by: f64| self.at(kind, one, now + by, sleep, self.fright + self.rises * by as f32);
        let ((before, _), (at, sits), (after, _)) = (look(-APART), look(0.0), look(APART));
        let apart = APART as f32;
        let velocity = (after - before).narrow() / (2.0 * apart);
        let pull = ((after - at) - (at - before)).narrow() / (apart * apart);
        let ahead = velocity.direction_or(one.faces.forward());
        // It leans into a curve, as far as that pulls.
        let lean = (self.up * 9.8 + pull.along_plane(ahead)).direction_or(self.up);
        let flying = Quat::facing(ahead, lean);
        let grounded = smooth((sits - 0.96) / 0.04);
        let climbs = velocity.dot(self.up);
        let slow = 1.0 - (velocity.length() / kind.fast).min(1.0);
        // Going down it glides, and it works when it climbs or brakes.
        let rest = sin(angle(now, 0.9) + one.own * 40.0) * 0.5;
        let effort = (0.55 + climbs * 0.25 + slow * 0.9 + rest).clamp(0.06, 1.0) * (1.0 - grounded);
        let pecking = sin(angle(now, 1.1) + one.own * 50.0) + sin(angle(now, 2.9) + one.own * 9.0);
        Bird {
            id: mixed(self.id, number as u64),
            at,
            turn: flying.blend(one.faces, grounded),
            stroke: angle(now, kind.strokes * (0.92 + 0.16 * one.own) * std::f32::consts::TAU)
                + one.own * 20.0,
            effort,
            folded: grounded,
            pecks: grounded * (1.0 - sleep) * (1.0 - exp(-(pecking - 0.6).max(0.0) * 6.0)),
        }
    }
}
