//! What a fight looks like: muzzle fire, tracers, shells, chips, blood, explosions, smoke, steam and the marks they leave.
//! Also [`Flashlight`]s, and [`Thrown`] things that fly at once instead of when the server answers. Only for the eye.
//!
//! ```text
//! effects.shot(muzzle, way, 1.0);          // when something is fired
//! effects.chip(hit.at, hit.normal, 1.0);   // where it lands
//! effects.explode(at, 5.0);
//! effects.within(ship).explode(at, 5.0);   // in another place than the eye's, such as a ship that flies past
//! effects.show(world, seconds, &eye, scene);   // in every picture, last
//! ```

mod flashlight;
mod thrown;

pub use flashlight::Flashlight;
pub use thrown::Thrown;

use das_client::{Burst, Bursts};
use das_entity::{Entity, World};
use das_math::{DVec3, Quat, Random, Vec3, exp, sin};
use das_physics::{Space, What, layer};
use das_place::{Frame, Spot, between, gravity_at};
use das_render::{Item, Jet, Light, MarkKind, Puff, PuffKind, Scene, SpeckKind};
use std::{collections::VecDeque, sync::Arc};

const MOST_BITS: usize = 1600;
const MOST_MARKS: usize = 260;
const MOST_SHELLS: usize = 36;

/// One small thing that flies, grows and fades.
#[derive(Clone, Copy)]
pub struct Bit {
    /// What it moves along with. `at` and `velocity` are along the axes of it.
    pub place: Entity,
    pub kind: PuffKind,
    pub at: DVec3,
    pub velocity: Vec3,
    /// Metres, and metres more each second.
    pub size: f32,
    pub grows: f32,
    pub color: Vec3,
    pub alpha: f32,
    pub glow: f32,
    pub life: f32,
    /// 1 falls like a stone, less than 0 rises.
    pub falls: f32,
    /// How quickly the air stops it.
    pub drag: f32,
    /// A streak this many seconds long.
    pub streak: f32,
    pub age: f32,
    pub seed: f32,
}

const BIT: Bit = Bit {
    place: Entity::NONE,
    kind: PuffKind::Smoke,
    at: DVec3::ZERO,
    velocity: Vec3::ZERO,
    size: 0.1,
    grows: 0.0,
    color: Vec3::new(0.6, 0.6, 0.6),
    alpha: 0.5,
    glow: 0.0,
    life: 1.0,
    falls: 0.0,
    drag: 1.0,
    streak: 0.0,
    age: 0.0,
    seed: 0.0,
};

struct Mark {
    place: Entity,
    kind: MarkKind,
    at: DVec3,
    way: Vec3,
    size: f32,
    color: Vec3,
    alpha: f32,
    turn: f32,
    seed: f32,
    age: f32,
}

/// A flash that is weaker than this has no shadows.
const THROWS_SHADOWS: f32 = 30.0;
/// No thing in a world has this number.
const FLASH_ID: u64 = u64::MAX - 77;

struct Flash {
    place: Entity,
    at: DVec3,
    color: Vec3,
    strength: f32,
    reach: f32,
    life: f32,
    age: f32,
}

struct Shell {
    place: Entity,
    at: DVec3,
    velocity: Vec3,
    turn: Quat,
    spin: Vec3,
    /// Metres to the floor.
    above: f32,
    size: Vec3,
    color: Vec3,
    age: f32,
}

/// Blood.
pub const RED: Vec3 = Vec3::new(0.32, 0.02, 0.02);
/// One that begins with the next picture, when it is known where down is.
struct Blast {
    place: Entity,
    at: DVec3,
    reach: f32,
}

/// Something that goes on for as long as it is asked for.
struct Pour {
    place: Entity,
    id: u64,
    kind: Arc<SpeckKind>,
    /// `None` for all around the eye.
    at: Option<DVec3>,
    way: Vec3,
    power: f32,
}

const FIRE: Vec3 = Vec3::new(1.0, 0.62, 0.26);

pub struct Effects {
    bits: Vec<Bit>,
    marks: VecDeque<Mark>,
    flashes: Vec<Flash>,
    shells: VecDeque<Shell>,
    blasts: Vec<Blast>,
    bursts: Bursts,
    pours: Vec<Pour>,
    /// Where the next things happen, and up there. The place of the eye, if nobody says anything else.
    place: Entity,
    up: Vec3,
    random: Random,
}

impl Default for Effects {
    fn default() -> Self {
        Self {
            bits: Vec::new(),
            marks: VecDeque::new(),
            flashes: Vec::new(),
            shells: VecDeque::new(),
            blasts: Vec::new(),
            bursts: Bursts::read(include_str!("../looks/effects.specks"))
                .unwrap_or_else(|problem| panic!("looks/effects.specks: {problem}")),
            pours: Vec::new(),
            place: Entity::NONE,
            up: Vec3::Y,
            random: Random::new(77),
        }
    }
}

/// Up is against the pull. Zero where nothing pulls.
fn up_of(pull: Vec3) -> Vec3 {
    (-pull).direction_or(Vec3::ZERO)
}

/// Where things in any place are from the eye. Most follow others from the same place, so the last one is kept.
struct Seen<'a> {
    world: &'a World,
    eye: Spot,
    last: Option<(Entity, Frame, Vec3)>,
}

impl Seen<'_> {
    /// How a place sits, and the pull in it, as it is near the eye.
    fn from(&mut self, place: Entity) -> (Frame, Vec3) {
        if let Some((_, frame, pull)) = self.last.filter(|last| last.0 == place) {
            return (frame, pull);
        }
        let frame = between(self.world, place, self.eye.place);
        #[cfg(fault = "smoke_stays_behind")]
        let frame = Frame::SAME;
        let near = between(self.world, self.eye.place, place).point(self.eye.at);
        let pull = gravity_at(self.world, place, near);
        self.last = Some((place, frame, pull));
        (frame, pull)
    }

    fn at(&mut self, place: Entity, at: DVec3) -> (Vec3, Quat) {
        let (frame, _) = self.from(place);
        ((frame.point(at) - self.eye.at).narrow(), frame.turn)
    }
}

impl Effects {
    /// What starts from now until the next picture happens in this place, and goes along with it.
    pub fn within(&mut self, place: Entity) -> &mut Self {
        self.place = place;
        self
    }

    fn scatter(&mut self, amount: f32) -> Vec3 {
        let r = &mut self.random;
        Vec3::new(r.between(-amount, amount), r.between(-amount, amount), r.between(-amount, amount))
    }

    fn start(&mut self, name: &str, at: DVec3, way: Vec3, power: f32, color: Option<Vec3>) {
        let burst = Burst { power, color, ..Burst::default() };
        self.bursts.start(name, Spot { at, place: self.place, ..Spot::default() }, way, burst);
    }

    fn add(&mut self, bit: Bit) {
        if self.bits.len() < MOST_BITS {
            let seed = self.random.between(0.0, 1000.0);
            self.bits.push(Bit { seed, place: self.place, ..bit });
        }
    }

    pub fn flash(&mut self, at: DVec3, color: Vec3, strength: f32, reach: f32, life: f32) {
        if self.flashes.len() < 24 {
            self.flashes.push(Flash { place: self.place, at, color, strength, reach, life, age: 0.0 });
        }
    }

    pub fn mark(&mut self, kind: MarkKind, at: DVec3, way: Vec3, size: f32, color: Vec3, alpha: f32) {
        if self.marks.len() >= MOST_MARKS {
            self.marks.pop_front();
        }
        let (turn, seed) =
            (self.random.between(0.0, std::f32::consts::TAU), self.random.between(0.0, 1000.0));
        self.marks.push_back(Mark {
            place: self.place,
            kind,
            at,
            way,
            size,
            color,
            alpha,
            turn,
            seed,
            age: 0.0,
        });
    }

    /// Fire at the end of a barrel, and a line of light to where it hit.
    pub fn shot(&mut self, muzzle: DVec3, way: Vec3, big: f32) {
        let size = 0.085 * big * self.random.between(0.8, 1.25);
        let flash = Bit { kind: PuffKind::Flash, at: muzzle, color: FIRE, alpha: 1.0, life: 0.045, ..BIT };
        self.add(Bit { size, glow: 16.0, ..flash });
        self.add(Bit { size: size * 0.7, at: muzzle + (way * (0.10 * big)).wide(), glow: 11.0, ..flash });
        for _ in 0..(2.0 * big) as u32 {
            let velocity = way * self.random.between(1.0, 3.2) + self.scatter(0.4);
            let (size, alpha) = (0.035 * big, 0.16);
            self.add(Bit {
                at: muzzle,
                velocity,
                size,
                grows: 0.28,
                alpha,
                life: 0.5,
                drag: 5.0,
                falls: -0.05,
                ..BIT
            });
        }
        // As far ahead that it lights the room more than the gun.
        self.flash(muzzle + (way * 0.45).wide(), FIRE, 40.0 * big.sqrt(), 20.0, 0.07);
    }

    pub fn tracer(&mut self, from: DVec3, to: DVec3, color: Vec3) {
        let way = (to - from).narrow();
        let far = way.length();
        if far < 2.0 {
            return;
        }
        let speed = 190.0;
        let way = way * (1.0 / far);
        // It starts a little way out, where the eye can follow it.
        let start = self.random.between(0.0, (far * 0.3).min(4.0));
        self.add(Bit {
            kind: PuffKind::Spark,
            at: from + (way * start).wide(),
            velocity: way * speed,
            size: 0.012,
            color,
            alpha: 0.9,
            glow: 9.0,
            life: (far - start) / speed,
            drag: 0.0,
            streak: 0.016,
            ..BIT
        });
    }

    /// An empty shell that falls to a floor so many metres below.
    pub fn shell(&mut self, at: DVec3, velocity: Vec3, turn: Quat, above: f32, big: bool) {
        if self.shells.len() >= MOST_SHELLS {
            self.shells.pop_front();
        }
        let spin = self.scatter(24.0);
        let size = if big { Vec3::new(0.018, 0.018, 0.055) } else { Vec3::new(0.0075, 0.0075, 0.03) };
        let color = if big { Vec3::new(0.62, 0.12, 0.08) } else { Vec3::new(0.80, 0.62, 0.30) };
        let velocity = velocity + self.scatter(0.35);
        let place = self.place;
        self.shells.push_back(Shell { place, at, velocity, turn, spin, above, size, color, age: 0.0 });
    }

    /// A bullet on something hard.
    pub fn chip(&mut self, at: DVec3, way: Vec3, amount: f32) {
        self.start("chips", at + (way * 0.01).wide(), way, amount, None);
        self.start("grit", at + (way * 0.01).wide(), way, amount, None);
        for _ in 0..2 {
            let velocity = way * self.random.between(0.4, 1.6) + self.scatter(0.35);
            let color = Vec3::new(0.56, 0.54, 0.51);
            let (size, life) = (0.05 * amount, self.random.between(0.5, 1.1));
            self.add(Bit {
                at,
                velocity,
                size,
                grows: 0.35,
                color,
                alpha: 0.22,
                life,
                drag: 3.5,
                falls: 0.03,
                ..BIT
            });
        }
        self.mark(MarkKind::Hole, at, way, 0.05 * amount, Vec3::new(0.40, 0.39, 0.36), 0.95);
        if self.random.chance(0.4) {
            self.flash(at + (way * 0.1).wide(), FIRE, 4.0, 4.0, 0.05);
        }
    }

    pub fn bleed(&mut self, at: DVec3, way: Vec3, amount: f32, color: Vec3) {
        self.start("drops", at, way, amount, Some(color));
        let (velocity, size) = (way * 0.7, 0.05 + 0.05 * amount);
        self.add(Bit { at, velocity, size, grows: 0.5, color, alpha: 0.42, life: 0.35, drag: 4.0, ..BIT });
    }

    /// Fire, smoke and splinters, and soot on what is below. Where nothing pulls it goes out evenly.
    pub fn explode(&mut self, at: DVec3, reach: f32) {
        self.blasts.push(Blast { place: self.place, at, reach });
    }

    fn burst(&mut self, world: &World, Blast { place, at, reach }: Blast) {
        self.place = place;
        let pull = gravity_at(world, place, at);
        self.up = up_of(pull);
        let up = self.up;
        self.flash(at, FIRE, 320.0, reach * 6.0, 0.35);
        self.add(Bit {
            kind: PuffKind::Flash,
            at,
            size: reach * 0.45,
            color: FIRE,
            alpha: 1.0,
            glow: 26.0,
            life: 0.09,
            ..BIT
        });
        for _ in 0..16 {
            let velocity = self.scatter(5.5) + up * 1.5;
            let (size, life) = (reach * self.random.between(0.08, 0.17), self.random.between(0.25, 0.6));
            self.add(Bit {
                at,
                velocity,
                size,
                grows: 1.7,
                color: FIRE,
                alpha: 0.85,
                glow: 7.0,
                life,
                drag: 5.0,
                ..BIT
            });
        }
        for _ in 0..22 {
            let velocity = self.scatter(4.0) + up * 1.2;
            let shade = self.random.between(0.10, 0.28);
            let color = Vec3::new(shade, shade * 0.97, shade * 0.93);
            let (size, life) = (reach * self.random.between(0.12, 0.22), self.random.between(1.6, 4.0));
            let falls = -0.06;
            self.add(Bit {
                at,
                velocity,
                size,
                grows: 0.55,
                color,
                alpha: 0.85,
                life,
                drag: 3.0,
                falls,
                ..BIT
            });
        }
        self.start("fire", at, up.direction_or(Vec3::Y), reach / 6.0, None);
        self.start("splinters", at, up.direction_or(Vec3::Y), reach / 3.0, None);
        let from = Spot { at: at + (up * 0.1).wide(), place, ..Spot::default() };
        let space = world.derived_before::<Space>().filter(|_| up != Vec3::ZERO);
        let below = space.and_then(|space| space.ray(world, &from, -up * reach, What::layers(layer::SOLID)));
        if let Some(floor) = below {
            let on = from.at - (up * (reach * floor.part)).wide();
            self.mark(MarkKind::Soot, on, up, reach * 0.32, Vec3::new(0.03, 0.03, 0.03), 0.9);
        }
    }

    /// Ground that is dug up or thrown out, in its own colour.
    pub fn earth(&mut self, at: DVec3, out: Vec3, radius: f32, color: Vec3) {
        self.start("splinters", at, out, radius * 0.7, Some(color));
        self.start("dust", at, out, radius * 0.7, Some(color));
        for _ in 0..9 {
            let velocity = (self.scatter(0.8) + out) * (radius * 2.6);
            self.add(Bit {
                at,
                velocity,
                size: radius * 0.35,
                grows: radius * 0.35,
                color: color * 0.9,
                alpha: 0.30,
                life: 1.8,
                drag: 2.5,
                ..BIT
            });
        }
    }

    /// Blue fire where a torch works.
    pub fn weld(&mut self, at: DVec3, way: Vec3) {
        let blue = Vec3::new(0.45, 0.80, 1.0);
        let strength = self.random.between(2.5, 6.5);
        self.flash(at + (way * 0.12).wide(), blue, strength, 6.0, 0.13);
        let (alpha, glow) = (1.0, 18.0);
        self.add(Bit { kind: PuffKind::Point, at, size: 0.05, color: blue, alpha, glow, life: 0.06, ..BIT });
        self.start("welding", at, way, 1.0, None);
    }

    /// Sparks alone, such as from a torn cable. Give what makes them one steady light: a flash for each spark throws the shadows
    /// of a whole room about.
    pub fn sparks(&mut self, at: DVec3, way: Vec3) {
        self.start("welding", at, way, 1.0, None);
    }

    /// Green mist that mends the brood.
    pub fn mist(&mut self, at: DVec3, way: Vec3) {
        for _ in 0..7 {
            let velocity = way * self.random.between(2.5, 6.5) + self.scatter(1.1);
            let color = Vec3::new(0.42, 0.72, 0.26);
            let life = self.random.between(0.4, 0.9);
            self.add(Bit {
                at,
                velocity,
                size: 0.09,
                grows: 0.7,
                color,
                alpha: 0.30,
                glow: 0.25,
                life,
                drag: 3.5,
                ..BIT
            });
        }
    }

    pub fn trail(&mut self, at: DVec3, color: Vec3, glow: f32) {
        let velocity = self.scatter(0.25);
        self.add(Bit {
            at,
            velocity,
            size: 0.05,
            grows: 0.22,
            color,
            alpha: 0.35,
            glow,
            life: 0.55,
            drag: 1.0,
            ..BIT
        });
    }

    pub fn splash(&mut self, at: DVec3, way: Vec3) {
        let green = Vec3::new(0.50, 0.85, 0.20);
        for _ in 0..9 {
            let velocity = (way + self.scatter(0.9)) * self.random.between(1.0, 4.0);
            let life = self.random.between(0.25, 0.6);
            self.add(Bit {
                at,
                velocity,
                size: 0.05,
                grows: 0.3,
                color: green,
                alpha: 0.6,
                glow: 0.8,
                life,
                falls: 0.7,
                ..BIT
            });
        }
        self.flash(at + (way * 0.1).wide(), green, 2.5, 4.0, 0.18);
        self.mark(MarkKind::Wet, at, way, 0.24, green * 0.55, 0.75);
    }

    pub fn dust(&mut self, at: DVec3, amount: f32) {
        for _ in 0..(2.0 + amount * 6.0) as u32 {
            let velocity = self.scatter(1.0).along_plane(self.up) * amount + self.up * 0.2;
            let life = self.random.between(0.6, 1.4);
            let color = Vec3::new(0.50, 0.49, 0.47);
            self.add(Bit {
                at,
                velocity,
                size: 0.10,
                grows: 0.35,
                color,
                alpha: 0.16 * amount.min(1.5),
                life,
                drag: 2.5,
                ..BIT
            });
        }
    }

    /// Warm breath of machines and creatures in cold air. Call it in every picture.
    pub fn steam(&mut self, at: DVec3, seconds: f32, amount: f32) {
        if self.random.chance(seconds * 5.0 * amount) {
            let velocity = self.up * self.random.between(0.3, 0.8) + self.scatter(0.12);
            let life = self.random.between(1.6, 3.2);
            let color = Vec3::new(0.70, 0.74, 0.78);
            self.add(Bit {
                at,
                velocity,
                size: 0.13,
                grows: 0.24,
                color,
                alpha: 0.12,
                life,
                falls: -0.02,
                drag: 0.4,
                ..BIT
            });
        }
    }

    /// Thick steam or smoke that fills a corner, `wide` metres across, until nobody sees through it. Call it in every
    /// picture for as long as it goes on, with the middle of its foot.
    pub fn billow(&mut self, at: DVec3, wide: f32, seconds: f32, color: Vec3) {
        // As many as it takes to cover it, whatever its size.
        let mut more = seconds * 13.0;
        while more > 0.0 && self.random.chance(more) {
            more -= 1.0;
            let off = self.scatter(wide * 0.36);
            let high = self.random.between(0.05, 0.62) * wide;
            let grey = self.random.between(0.72, 1.0);
            let velocity = self.scatter(0.35) + self.up * self.random.between(0.05, 0.4);
            let (life, size) = (self.random.between(2.4, 4.2), self.random.between(0.16, 0.30) * wide);
            self.add(Bit {
                at: at + (off - self.up * off.dot(self.up) + self.up * high).wide(),
                velocity,
                size,
                grows: 0.05 * wide,
                color: color * grey,
                alpha: 0.52,
                life,
                falls: -0.01,
                drag: 0.5,
                ..BIT
            });
        }
    }

    /// What floats in the air around the eye: "motes" in a room, "frost" in a cold one, "cinders" near a fire, or a kind
    /// of [`Effects::specks`]. Light makes it visible. Call it in every picture.
    ///
    /// # Panics
    /// If no kind has this name.
    pub fn drift(&mut self, name: &str, amount: f32) {
        let kind = self.bursts.kind(name).clone();
        let id = name.bytes().fold(0xD21F, |id: u64, letter| id.rotate_left(8) ^ u64::from(letter));
        self.pours.push(Pour { place: self.place, id, kind, at: None, way: Vec3::ZERO, power: amount });
    }

    /// Something that streams out there without end, such as "steam" from a pipe, "embers" or "cinders". `id` is a number
    /// that nothing else in the world has. Call it in every picture for as long as it goes on.
    ///
    /// # Panics
    /// If no kind has this name.
    pub fn pour(&mut self, name: &str, id: u64, at: DVec3, way: Vec3, power: f32) {
        let kind = self.bursts.kind(name).clone();
        self.pours.push(Pour { place: self.place, id: !id, kind, at: Some(at), way, power });
    }

    /// In every picture, after everything that may start something.
    pub fn show(&mut self, world: &World, seconds: f32, from: &Spot, scene: &mut Scene) {
        for blast in std::mem::take(&mut self.blasts) {
            self.burst(world, blast);
        }
        let mut seen = Seen { world, eye: *from, last: None };
        self.bursts.show(world, from, scene);
        for Pour { place, id, kind, at, way, power } in self.pours.drain(..) {
            let (pull, (at, turn)) = match at {
                Some(at) => (seen.from(place).1, seen.at(place, at)),
                None => (seen.from(from.place).1, (Vec3::ZERO, Quat::NONE)),
            };
            #[cfg(fault = "a_pipe_steams_where_the_eye_is")]
            let at = Vec3::ZERO;
            let way = turn.turn(way).direction_or(Vec3::Y);
            scene.jets.push(Jet { id, kind, at, way, moves: Vec3::ZERO, pull, power });
        }
        for bit in &mut self.bits {
            let pull = seen.from(bit.place).1;
            bit.age += seconds;
            bit.velocity += pull * (bit.falls * seconds);
            bit.velocity = bit.velocity * exp(-bit.drag * seconds);
            bit.at += (bit.velocity * seconds).wide();
            bit.size += bit.grows * seconds;
        }
        #[cfg(not(fault = "smoke_never_ends"))]
        self.bits.retain(|bit| bit.age < bit.life);
        for bit in &self.bits {
            let left = 1.0 - bit.age / bit.life;
            let streaks = bit.kind == PuffKind::Spark;
            // Streaks keep their strength, and smoke thins out from the start.
            let alpha = if streaks { bit.alpha * (left * 3.0).min(1.0) } else { bit.alpha * left.sqrt() };
            let begins = if streaks || matches!(bit.kind, PuffKind::Flash | PuffKind::Point) {
                1.0
            } else {
                (bit.age * 14.0).min(1.0)
            };
            let (at, turn) = seen.at(bit.place, bit.at);
            scene.puffs.push(Puff {
                kind: bit.kind,
                at,
                size: bit.size,
                color: bit.color,
                alpha: alpha * begins,
                way: if streaks { turn.turn(bit.velocity) * bit.streak } else { Vec3::Y },
                turn: bit.seed + bit.age * 0.3,
                glow: bit.glow * left,
                seed: bit.seed,
                ..Puff::default()
            });
        }
        for mark in &mut self.marks {
            mark.age += seconds;
        }
        self.marks.retain(|mark| mark.age < 50.0);
        for mark in &self.marks {
            let (at, turn) = seen.at(mark.place, mark.at);
            scene.marks.push(das_render::Mark {
                kind: mark.kind,
                at,
                size: [mark.size; 2],
                deep: mark.size.max(0.08),
                color: mark.color,
                alpha: mark.alpha * ((50.0 - mark.age) * 0.2).min(1.0),
                way: turn.turn(mark.way),
                turn: mark.turn,
                seed: mark.seed,
                ..das_render::Mark::default()
            });
        }
        self.flashes.retain(|flash| flash.age < flash.life);
        // The brightest one throws shadows. More would cost too much, and nobody could tell them apart.
        let now = |flash: &Flash| {
            let left = 1.0 - flash.age / flash.life;
            flash.strength * left * left
        };
        let brightest = (0..self.flashes.len())
            .max_by(|a, b| now(&self.flashes[*a]).total_cmp(&now(&self.flashes[*b])))
            .filter(|index| now(&self.flashes[*index]) > THROWS_SHADOWS);
        scene.lights.extend(self.flashes.iter().enumerate().map(|(index, flash)| {
            let shadows = brightest == Some(index);
            Light {
                id: if shadows { FLASH_ID } else { 0 },
                at: seen.at(flash.place, flash.at).0,
                color: flash.color,
                strength: now(flash),
                reach: flash.reach,
                size: flash.reach * 0.06,
                way: -Vec3::Y,
                cone: 10.0,
                shadows,
                ..Light::default()
            }
        }));
        // Only now, so that the first picture has all of it.
        self.flashes.iter_mut().for_each(|flash| flash.age += seconds);
        self.roll(&mut seen, seconds);
        scene.items.extend(self.shells.iter().map(|shell| Item {
            at: seen.at(shell.place, shell.at).0,
            turn: seen.at(shell.place, shell.at).1 * shell.turn,
            size: shell.size,
            rounding: shell.size.x * 0.45,
            color: shell.color,
            roughness: 0.3,
            metal: if shell.size.x > 0.015 { 0.0 } else { 1.0 },
            ..Item::default()
        }));
        (self.place, self.up) = (from.place, up_of(seen.from(from.place).1));
    }

    fn roll(&mut self, seen: &mut Seen, seconds: f32) {
        for shell in &mut self.shells {
            shell.age += seconds;
            if shell.spin == Vec3::ZERO {
                continue;
            }
            let pull = seen.from(shell.place).1;
            let up = up_of(pull);
            shell.velocity += pull * seconds;
            shell.at += (shell.velocity * seconds).wide();
            shell.above += shell.velocity.dot(up) * seconds;
            shell.turn = shell.turn.spun(shell.spin, seconds);
            if up != Vec3::ZERO && shell.above < 0.008 {
                shell.at += (up * (0.008 - shell.above)).wide();
                shell.above = 0.008;
                let bounce = -shell.velocity.dot(up) * 0.35;
                shell.velocity = shell.velocity.along_plane(up) * 0.6 + up * bounce;
                shell.spin = shell.spin * 0.6;
                if bounce < 0.35 {
                    // It lies flat.
                    let along = shell.turn.forward().along_plane(up).direction_or(Vec3::X);
                    (shell.spin, shell.turn) = (Vec3::ZERO, Quat::facing(along, up));
                }
            }
        }
        self.shells.retain(|shell| shell.age < 9.0);
    }

    /// Between 0 and 1, never still, and never faster than three times a second. For flames and lamps that fail.
    pub fn flicker(seconds: f64) -> f32 {
        let t = (seconds % 1000.0) as f32;
        (0.6 + 0.28 * sin(t * 9.1) + 0.22 * sin(t * 17.3 + 1.3)).clamp(0.0, 1.0)
    }
}
