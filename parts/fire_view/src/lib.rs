//! What fire looks and sounds like: flames that lean with the wind, smoke, light on everything around, and black ground.
//!
//! ```ignore
//! page.load_sounds(das_fire_view::SOUNDS)?;
//! // In every picture, for the place that burns:
//! let air = Outside { up, wind };
//! let burning = das_fire_view::show(world, land, session.eye_in(&eye, land, now), session.time(now), tick, &air, scene);
//! das_fire_view::listen(&burning, eye.turn, page);
//! ```

use das_client::{Heard, Page};
use das_entity::{Entity, World};
use das_fire::{CELL, Seen, flames};
use das_math::{DVec3, Quat, Vec3, cos, exp, mixed, sin};
use das_render::{Light, Mark, MarkKind, Puff, PuffKind, Scene};
use std::{collections::BTreeMap, f32::consts::TAU};

/// The sounds, for `page.load_sounds`. To change one, load a text of your own with the same names instead.
pub const SOUNDS: &str = include_str!("fire.sounds");

/// Sounds that go on are numbered from here.
const FIRST: u32 = 1 << 26;
/// Fire further away than this is not drawn.
const FAR: f64 = 140.0;
/// From here on, one large flame stands for several.
const NEAR: f32 = 35.0;
/// Of each there are never more in a picture.
const MOST_FLAMES: usize = 420;
const MOST_SMOKE: usize = 260;
const MOST_LIGHTS: usize = 10;
const MOST_BLACK: usize = 500;
const MOST_SOUNDS: usize = 4;
/// Metres along the side of what lights and sounds as one.
const GROUP: f64 = 6.0;

/// What the air around a fire does, along the axes of the picture.
#[derive(Clone, Copy, Debug)]
pub struct Outside {
    /// Where hot air goes. Zero where nothing pulls.
    pub up: Vec3,
    /// Metres a second.
    pub wind: Vec3,
}

/// Flames close together, which light and sound as one.
#[derive(Clone, Copy, Debug)]
pub struct Burning {
    /// The same in every picture, for as long as it burns there.
    pub id: u32,
    /// From the eye.
    pub at: Vec3,
    /// How many flames of dry grass it is worth.
    pub strong: f32,
}

/// A number from 0 to 1 that always belongs to the same cell.
fn dice(at: DVec3, which: u64) -> f32 {
    let cell = [at.x, at.y, at.z].map(|part| (part / CELL).floor() as i64 as u64);
    let all = cell.iter().fold(which, |sum, part| mixed(sum, *part));
    (all >> 40) as f32 / (1_u64 << 24) as f32
}

/// Draws all fire of a place around the eye, and says where it burns. The eye is what `session.eye_in` says about the
/// place, `seconds` is `session.time(now)`, and `tick` how long a tick is.
pub fn show(
    world: &World,
    place: Entity,
    (eye, turn): (DVec3, Quat),
    seconds: f64,
    tick: f32,
    air: &Outside,
    scene: &mut Scene,
) -> Vec<Burning> {
    let mut all: Vec<(f32, Vec3, Seen)> = flames(world, place, eye, FAR, seconds / f64::from(tick), tick)
        .into_iter()
        .map(|seen| {
            let at = turn.turn((seen.at - eye).narrow());
            (at.length(), at, seen)
        })
        .collect();
    all.sort_by(|a, b| a.0.total_cmp(&b.0));
    blacken(&all, seconds / f64::from(tick), tick, air.up, scene);
    all.retain(|(.., seen)| seen.strong > 0.01);
    let (mut fires, mut smokes) = (0, 0);
    for (far, at, seen) in &all {
        // Every flame close by, and one in four further away, twice as large.
        let coarse = *far > NEAR;
        if coarse && dice(seen.at, 1) > 0.25 {
            continue;
        }
        let large = if coarse { 1.9 } else { 1.0 };
        if fires < MOST_FLAMES {
            fires += flame(*at, seen, large, air, scene);
        }
        if smokes < MOST_SMOKE && dice(seen.at, 2) < if coarse { 0.8 } else { 0.35 } {
            smokes += smoke(*at, seen, seconds, large, air, scene);
        }
    }
    let burning = groups(&all);
    for (i, one) in burning.iter().take(MOST_LIGHTS).enumerate() {
        let own = one.id as f32;
        let t = (seconds % 3600.0) as f32;
        // Many flames flicker less than one.
        let flicker = (sin(t * 13.0 + own) + sin(t * 21.7 + own * 1.7) + sin(t * 7.3 + own * 0.3)) / 3.0;
        let strength = 26.0 * one.strong.sqrt() * (1.0 + flicker * 0.35 / one.strong.max(1.0).sqrt());
        scene.lights.push(Light {
            id: u64::from(one.id) ^ 9 << 60,
            at: one.at + air.up * (0.8 + 0.12 * one.strong.min(10.0)),
            color: Vec3::new(1.0, 0.46, 0.14),
            strength,
            reach: 9.0 + 2.5 * one.strong.sqrt().min(6.0),
            way: Vec3::Y,
            cone: 7.0,
            shadows: i < 3,
            ..Light::default()
        });
    }
    burning
}

/// Two tongues from different spots of a cell. Says how many flames that were.
fn flame(at: Vec3, seen: &Seen, large: f32, air: &Outside, scene: &mut Scene) -> usize {
    let side = air.up.cross(at).direction_or(Vec3::X);
    let ahead = side.cross(air.up);
    for i in 0..2_u64 {
        let own = |which: u64| dice(seen.at, 10 + i * 8 + which);
        let tall = (0.5 + 1.15 * seen.strong) * (0.7 + 0.6 * own(0)) * large;
        // It leans as far as the wind blows sideways while the fire goes up.
        let lean = air.wind * (tall * 0.16);
        let lean = lean * (1.0 / (1.0 + lean.length() / tall.max(0.1)));
        let way = air.up * tall + lean;
        let way = if air.up == Vec3::ZERO { Vec3::Y * tall * 0.5 } else { way };
        let foot = at + side * (own(1) - 0.5) + ahead * (own(2) - 0.5) - air.up * (0.4 * CELL as f32);
        scene.puffs.push(Puff {
            kind: PuffKind::Flame,
            at: foot + way * 0.5,
            way,
            size: (0.42 + 0.16 * seen.strong) * large,
            color: Vec3::new(1.0, 1.0, 1.0),
            alpha: (seen.strong * 3.0).min(1.0),
            glow: 2.4,
            seed: own(3) * 40.0,
            soft: 0.25,
            ..Puff::default()
        });
    }
    2
}

/// A column over a cell. What rises starts again at the bottom. Says how many puffs that were.
fn smoke(at: Vec3, seen: &Seen, seconds: f64, large: f32, air: &Outside, scene: &mut Scene) -> usize {
    const EACH: usize = 6;
    for i in 0..EACH {
        let start = dice(seen.at, 40) + i as f32 / EACH as f32;
        let part = (seconds * 0.16 + f64::from(start)).fract() as f32;
        let age = part * 6.2;
        let round = dice(seen.at, 50 + i as u64) * TAU;
        let off = Vec3::new(cos(round), 0.0, sin(round)) * (0.2 + 0.35 * age);
        let (comes, goes) = ((part * 6.0).min(1.0), (1.0 - part) * (1.0 - part));
        // Fast while it is hot, then as fast as the wind.
        let rises = 1.0 + 5.5 * (1.0 - exp(-age * 0.5));
        scene.puffs.push(Puff {
            at: at + air.up * rises + air.wind * (age * 0.75) + off,
            size: (0.45 + 0.42 * age) * large,
            color: Vec3::new(0.30, 0.29, 0.28),
            alpha: 0.5 * comes * goes * seen.strong.min(1.0),
            way: air.up,
            turn: round + age * 0.25,
            seed: round * 3.0,
            soft: 0.6,
            ..Puff::default()
        });
    }
    EACH
}

/// Black ground, from the moment it burns until it is forgotten.
fn blacken(all: &[(f32, Vec3, Seen)], tick: f64, seconds: f32, up: Vec3, scene: &mut Scene) {
    for (_, at, seen) in all.iter().take(MOST_BLACK) {
        let old = (tick - f64::from(seen.flame.since)) as f32 * seconds;
        let black = (old / (seen.flame.seconds * 0.6).max(0.5)).clamp(0.0, 1.0);
        let own = dice(seen.at, 70);
        scene.marks.push(Mark {
            kind: MarkKind::Burnt,
            at: *at,
            way: up.direction_or(Vec3::Y),
            size: [1.0 + 0.3 * own; 2],
            deep: 0.9,
            turn: own * TAU,
            top: Vec3::ZERO,
            color: Vec3::new(0.018, 0.016, 0.014),
            alpha: 0.9 * black,
            glow: 0.0,
            roughness: Some(0.95),
            seed: own * 90.0,
        });
    }
}

/// The nearest come first.
fn groups(all: &[(f32, Vec3, Seen)]) -> Vec<Burning> {
    let mut found: BTreeMap<[i64; 3], (Vec3, f32)> = BTreeMap::new();
    for (_, at, seen) in all {
        let key = [seen.at.x, seen.at.y, seen.at.z].map(|part| (part / GROUP).floor() as i64);
        let (sum, strong) = found.entry(key).or_default();
        *sum += *at * seen.strong;
        *strong += seen.strong;
    }
    let one = |(key, (sum, strong)): ([i64; 3], (Vec3, f32))| {
        let id = key.iter().fold(7, |id, part| mixed(id, *part as u64)) as u32 >> 8;
        Burning { id, at: sum * (1.0 / strong), strong }
    };
    let mut burning: Vec<Burning> = found.into_iter().map(one).collect();
    burning.sort_by(|a, b| a.at.length().total_cmp(&b.at.length()).then(a.id.cmp(&b.id)));
    burning
}

/// Lets the nearest fires crackle. `looks` is how the eye is turned in the picture.
pub fn listen(burning: &[Burning], looks: Quat, page: &mut Page) {
    for one in burning.iter().take(MOST_SOUNDS) {
        let loud = (0.35 * one.strong.sqrt()).min(1.4);
        let heard = Heard { loud, ..Heard::from(looks.inverse().turn(one.at)) };
        page.keep_playing(FIRST | (one.id & 0xFF_FFFF), "fire", heard);
    }
}
