//! Flocks of birds. Nobody sends them, and still everybody sees the same birds in the same places: where a flock is follows
//! from the seed and the time of the world.
//!
//! ```text
//! let wings = Wings::new(&loaded.model)?;                                  // once
//! flocks.scare(at, 25.0);                                                  // for whoever walks about, and for shots
//! for bird in flocks.show(&Birds::START, &sky, ground) {                   // once in every picture
//!     loaded.show(scene, body_at(bird.at, bird.turn), wings.pose(&bird));
//! }
//! ```
//!
//! That is all that birds for the picture need. If they can be hunted, or should flee from the same things for everybody,
//! the rules ask the same birds through [`Wild`], and each browser calls [`Flocks::follow`] instead of `scare`:
//!
//! ```text
//! let wild = Wild { place, kind: &Birds::START, now, sleep: asleep(sun), ground: &ground };
//! wild.startle(world, at, 25.0);                                           // for whoever walks about, and for shots
//! if let Some(bird) = wild.hit(world, from, way, 0.1) {                    // for a stone, an arrow, a shot
//!     wild.fell(world, &bird, way);
//! }
//! wild.live(world, &people, seconds);                                      // once in each tick
//! ```

mod wild;
mod wings;

pub use wild::{Downed, Flushed, Wild, register};
pub use wings::Wings;

use das_entity::{Entity, World};
use das_math::{DVec3, Quat, Random, Vec3, exp, mixed, sin, sin_cos};
use das_place::Spot;
use std::cell::Cell;
use std::collections::{BTreeSet, HashMap};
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
    /// Metres from the middle of one that still hit it.
    pub body: f32,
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
        body: 0.16,
    };

    fn is_sensible(&self) -> bool {
        self.square > 1.0 && self.far.is_finite() && self.fast > 0.0 && self.wide[0] > 0.0
    }
}

/// How deep birds sleep, from 0 to 1, when the sun is this high: the part of its way that points up. They settle as it sets.
pub fn asleep(sun: f32) -> f32 {
    if sun.is_finite() { ((0.04 - sun) / 0.06).clamp(0.0, 1.0) } else { 0.0 }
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
    /// How deep they sleep on the ground. See [`asleep`].
    pub sleep: f32,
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

/// Where a flock lives.
struct Roost {
    id: u64,
    random: Random,
    middle: DVec3,
    up: Vec3,
    level: [Vec3; 2],
}

#[derive(Clone, Copy)]
struct Moment {
    now: f64,
    sleep: f32,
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
    /// The part of its fright that is only known here.
    own: f32,
    /// 0 when calm and 1 when all have to be in the air, and how quickly that changes.
    fright: f32,
    rises: f32,
}

/// How often the ground is asked in one picture for places where flocks could live. Then the rest waits for the next one.
const ASKS: usize = 4;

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
    /// What the server says: flocks in fear, and birds that fell.
    flushed: HashMap<u64, (f64, f64, f32)>,
    fallen: BTreeSet<u64>,
}

impl Flocks {
    /// Everybody that sits within so many metres takes off in the next picture.
    pub fn scare(&mut self, at: DVec3, metres: f32) {
        if at.is_finite() && metres.is_finite() {
            self.frights.push((at, metres));
        }
    }

    /// Takes over what the rules say about the birds of a place: who is afraid, and who fell. Once in every picture, before
    /// [`show`](Self::show).
    pub fn follow(&mut self, world: &World, place: Entity) {
        let flushed = world.view::<(&Spot, &Flushed)>().filter(|(_, (spot, _))| spot.place == place);
        self.flushed = flushed.map(|(_, (_, one))| (one.flock, (one.first, one.last, one.lands))).collect();
        self.fallen = world.view::<&Downed>().map(|(_, one)| one.bird).collect();
    }

    /// Where flocks took off in fright in the last picture, for the sound of their wings.
    pub fn left(&self) -> &[DVec3] {
        &self.left
    }

    /// All birds that can be seen. `ground` gives the ground under or over a point and what is up there, or nothing
    /// where birds do not live. It is asked only once for each flock, and for only a few in
    /// one picture. So it takes about a second until all are there.
    pub fn show(
        &mut self,
        kind: &Birds,
        sky: &Sky,
        ground: impl Fn(DVec3) -> Option<(DVec3, Vec3)>,
    ) -> Vec<Bird> {
        self.left.clear();
        let frights = std::mem::take(&mut self.frights);
        if !kind.is_sensible() || !sky.eye.is_finite() || !sky.now.is_finite() {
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
        let sleep = if sky.sleep.is_finite() { sky.sleep.clamp(0.0, 1.0) } else { 0.0 };
        // Also when a game lets the night fall at once.
        self.sleep += (sleep - self.sleep).clamp(-seconds / DUSK, seconds / DUSK);
        let square = f64::from(kind.square);
        let cell = |at: DVec3| at.to_array().map(|v| (v / square).floor() as i32);
        let own = cell(sky.eye);
        let reach = ((kind.far / kind.square).ceil() as i32).clamp(1, 4);
        let mut seen = Vec::new();
        // The nearest first. To ask for all the ground around at once would make a picture late.
        let asks = Cell::new(ASKS);
        #[cfg(fault = "all_flocks_come_at_once")]
        let asks = Cell::new(usize::MAX);
        for here in self.unknown(own, reach) {
            if asks.get() == 0 {
                break;
            }
            let roost = Flock::roost(kind, here, &|at| {
                asks.set(asks.get().saturating_sub(1));
                ground(at)
            });
            let flock = roost.map(|roost| {
                #[cfg(not(fault = "all_flocks_come_at_once"))]
                asks.set(0);
                Flock::new(kind, roost, &ground)
            });
            self.known.insert(here, flock);
        }
        for x in -reach..=reach {
            for y in -reach..=reach {
                for z in -reach..=reach {
                    let here = [own[0] + x, own[1] + y, own[2] + z];
                    let Some(Some(flock)) = self.known.get_mut(&here) else { continue };
                    if flock.middle.distance(sky.eye) > f64::from(kind.far) {
                        continue;
                    }
                    let told = self.flushed.get(&flock.id).copied();
                    if flock.settle_down(kind, sky, seconds, &frights, told) {
                        self.left.push(flock.middle);
                    }
                    let now = Moment { now: sky.now, sleep: self.sleep };
                    seen.extend(flown(flock, kind, now).filter(|bird| !self.fallen.contains(&bird.id)));
                }
            }
        }
        seen
    }

    /// The cubes around one of them that nobody has looked at, the nearest first.
    fn unknown(&self, own: [i32; 3], reach: i32) -> Vec<[i32; 3]> {
        let all = (-reach..=reach)
            .flat_map(|x| (-reach..=reach).flat_map(move |y| (-reach..=reach).map(move |z| [x, y, z])));
        let mut all: Vec<[i32; 3]> =
            all.filter(|[x, y, z]| !self.known.contains_key(&[own[0] + x, own[1] + y, own[2] + z])).collect();
        all.sort_by_key(|off| off.iter().map(|v| v * v).sum::<i32>());
        all.into_iter().map(|[x, y, z]| [own[0] + x, own[1] + y, own[2] + z]).collect()
    }
}

fn flown(flock: &Flock, kind: &Birds, now: Moment) -> impl Iterator<Item = Bird> {
    flock.birds.iter().enumerate().map(move |(number, one)| flock.bird(kind, number, one, now))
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
    /// Where a flock lives in one cube of the world, if there is one.
    fn roost(
        kind: &Birds,
        here: [i32; 3],
        ground: &impl Fn(DVec3) -> Option<(DVec3, Vec3)>,
    ) -> Option<Roost> {
        let id = here.iter().fold(kind.seed, |all, v| mixed(all, u64::from(v.cast_unsigned())));
        let mut random = Random::new(id);
        if !random.chance(kind.often) {
            return None;
        }
        let square = f64::from(kind.square);
        let middle = DVec3::new(f64::from(here[0]), f64::from(here[1]), f64::from(here[2]));
        let middle = (middle + DVec3::new(0.5, 0.5, 0.5)) * square;
        // Each piece of ground belongs to one cube only.
        let cell = |at: DVec3| at.to_array().map(|v| (v / square).floor() as i32);
        let (_, up) = ground(middle).filter(|(at, _)| cell(*at) == here)?;
        let away = kind.square * 0.4;
        let level = Quat::between(Vec3::Y, up);
        let mut level = [level.right(), level.forward()];
        let shift = level[0] * random.between(-away, away) + level[1] * random.between(-away, away);
        let (middle, up) = ground(middle + shift.wide())?;
        level = level.map(|way| way.along_plane(up).direction_or(way));
        Some(Roost { id, random, middle, up, level })
    }

    fn new(kind: &Birds, roost: Roost, ground: &impl Fn(DVec3) -> Option<(DVec3, Vec3)>) -> Self {
        let Roost { id, mut random, middle, up, level } = roost;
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
        Self {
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
            own: 0.0,
            fright: 0.0,
            rises: 0.0,
        }
    }

    /// Follows its fear. Says whether it takes off in fright now.
    fn settle_down(
        &mut self,
        kind: &Birds,
        sky: &Sky,
        seconds: f32,
        frights: &[(DVec3, f32)],
        told: Option<(f64, f64, f32)>,
    ) -> bool {
        let near = |(at, metres): &(DVec3, f32)| at.distance(self.middle) < f64::from(*metres);
        let frightened = frights.iter().any(near);
        #[cfg(fault = "birds_fear_nobody")]
        let frightened = frightened && kind.seed == u64::MAX;
        if frightened {
            self.scared = sky.now;
        }
        let calm = self.fright == 0.0;
        let goal = if sky.now - self.scared < SCARED { 1.0 } else { 0.0 };
        let most = if goal > self.own { seconds / (self.lands * LEAVES) } else { seconds / self.lands };
        let change = (goal - self.own).clamp(-most, most);
        self.own += change;
        self.fright = self.own;
        self.rises = if seconds > 0.0 { change / seconds } else { 0.0 };
        let fear = |by: f64| told.map_or(0.0, |told| wild::fright(told, sky.now + by));
        if fear(0.0) > self.own {
            self.fright = fear(0.0);
            self.rises = (fear(APART) - fear(-APART)) / (2.0 * APART as f32);
        }
        let sat = self.sits(kind, sky.now, 0.0).max(sky.sleep);
        calm && self.fright > 0.0 && sat > 0.5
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

    fn bird(&self, kind: &Birds, number: usize, one: &One, Moment { now, sleep }: Moment) -> Bird {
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
