//! Fire, smoke, blood, sparks and marks. Only for the eye.

use das_math::{DVec3, Quat, Random, Vec3, exp, sin};
use das_render::{Item, Light, MarkKind, Puff, PuffKind, Scene};
use std::collections::VecDeque;

const MOST_BITS: usize = 1600;
const MOST_MARKS: usize = 260;
const MOST_SHELLS: usize = 36;
const DOWN: f32 = 9.8;

/// One small thing that flies, grows and fades.
#[derive(Clone, Copy)]
pub struct Bit {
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

struct Flash {
    at: DVec3,
    color: Vec3,
    strength: f32,
    reach: f32,
    life: f32,
    age: f32,
}

struct Shell {
    at: DVec3,
    velocity: Vec3,
    turn: Quat,
    spin: Vec3,
    floor: f64,
    size: Vec3,
    color: Vec3,
    age: f32,
}

pub const RED: Vec3 = Vec3::new(0.32, 0.02, 0.02);
/// The brood does not bleed red.
pub const AMBER: Vec3 = Vec3::new(0.62, 0.42, 0.05);
const FIRE: Vec3 = Vec3::new(1.0, 0.62, 0.26);

pub struct Effects {
    bits: Vec<Bit>,
    marks: VecDeque<Mark>,
    flashes: Vec<Flash>,
    shells: VecDeque<Shell>,
    random: Random,
}

impl Default for Effects {
    fn default() -> Self {
        Self {
            bits: Vec::new(),
            marks: VecDeque::new(),
            flashes: Vec::new(),
            shells: VecDeque::new(),
            random: Random::new(77),
        }
    }
}

impl Effects {
    fn scatter(&mut self, amount: f32) -> Vec3 {
        let r = &mut self.random;
        Vec3::new(r.between(-amount, amount), r.between(-amount, amount), r.between(-amount, amount))
    }

    fn add(&mut self, bit: Bit) {
        if self.bits.len() < MOST_BITS {
            let seed = self.random.between(0.0, 1000.0);
            self.bits.push(Bit { seed, ..bit });
        }
    }

    pub fn flash(&mut self, at: DVec3, color: Vec3, strength: f32, reach: f32, life: f32) {
        if self.flashes.len() < 24 {
            self.flashes.push(Flash { at, color, strength, reach, life, age: 0.0 });
        }
    }

    pub fn mark(&mut self, kind: MarkKind, at: DVec3, way: Vec3, size: f32, color: Vec3, alpha: f32) {
        if self.marks.len() >= MOST_MARKS {
            self.marks.pop_front();
        }
        let (turn, seed) =
            (self.random.between(0.0, std::f32::consts::TAU), self.random.between(0.0, 1000.0));
        self.marks.push_back(Mark { kind, at, way, size, color, alpha, turn, seed, age: 0.0 });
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
        self.flash(muzzle + (way * 0.15).wide(), FIRE, 7.0 * big, 9.0, 0.06);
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

    pub fn shell(&mut self, at: DVec3, velocity: Vec3, turn: Quat, floor: f64, big: bool) {
        if self.shells.len() >= MOST_SHELLS {
            self.shells.pop_front();
        }
        let spin = self.scatter(24.0);
        let size = if big { Vec3::new(0.018, 0.018, 0.055) } else { Vec3::new(0.0075, 0.0075, 0.03) };
        let color = if big { Vec3::new(0.62, 0.12, 0.08) } else { Vec3::new(0.80, 0.62, 0.30) };
        let velocity = velocity + self.scatter(0.35);
        self.shells.push_back(Shell { at, velocity, turn, spin, floor, size, color, age: 0.0 });
    }

    /// A bullet on something hard.
    pub fn chip(&mut self, at: DVec3, way: Vec3, amount: f32) {
        for _ in 0..(5.0 * amount) as u32 {
            let velocity = (way + self.scatter(0.8)) * self.random.between(1.5, 6.0);
            let life = self.random.between(0.08, 0.4);
            self.add(Bit {
                kind: PuffKind::Spark,
                at: at + (way * 0.01).wide(),
                velocity,
                size: 0.006,
                color: FIRE,
                alpha: 1.0,
                glow: 8.0,
                life,
                falls: 1.0,
                streak: 0.022,
                ..BIT
            });
        }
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
            self.flash(at + (way * 0.1).wide(), FIRE, 1.2, 2.5, 0.05);
        }
    }

    pub fn bleed(&mut self, at: DVec3, way: Vec3, amount: f32, color: Vec3) {
        for _ in 0..(3.0 + amount * 7.0) as u32 {
            let velocity = (way + self.scatter(0.9)) * self.random.between(0.6, 3.4);
            let life = self.random.between(0.25, 0.7);
            let size = self.random.between(0.008, 0.025);
            self.add(Bit {
                kind: PuffKind::Spark,
                at,
                velocity,
                size,
                color,
                alpha: 0.9,
                life,
                falls: 1.0,
                streak: 0.03,
                ..BIT
            });
        }
        let (velocity, size) = (way * 0.7, 0.05 + 0.05 * amount);
        self.add(Bit { at, velocity, size, grows: 0.5, color, alpha: 0.42, life: 0.35, drag: 4.0, ..BIT });
    }

    pub fn explode(&mut self, at: DVec3, reach: f32) {
        self.flash(at, FIRE, 90.0, reach * 4.5, 0.35);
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
            let velocity = self.scatter(5.5) + Vec3::Y * 1.5;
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
            let velocity = self.scatter(4.0) + Vec3::Y * 1.2;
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
        for _ in 0..42 {
            let velocity = self.scatter(13.0) + Vec3::Y * 3.5;
            let life = self.random.between(0.3, 1.1);
            self.add(Bit {
                kind: PuffKind::Spark,
                at,
                velocity,
                size: 0.011,
                color: FIRE,
                alpha: 1.0,
                glow: 11.0,
                life,
                falls: 1.0,
                drag: 0.9,
                streak: 0.03,
                ..BIT
            });
        }
        self.mark(
            MarkKind::Soot,
            DVec3::new(at.x, 0.012, at.z),
            Vec3::Y,
            reach * 0.32,
            Vec3::new(0.03, 0.03, 0.03),
            0.9,
        );
    }

    /// Blue fire where a torch works.
    pub fn weld(&mut self, at: DVec3, way: Vec3) {
        let blue = Vec3::new(0.45, 0.80, 1.0);
        let strength = self.random.between(2.5, 6.5);
        self.flash(at + (way * 0.12).wide(), blue, strength, 6.0, 0.13);
        let (alpha, glow) = (1.0, 18.0);
        self.add(Bit { kind: PuffKind::Flash, at, size: 0.05, color: blue, alpha, glow, life: 0.06, ..BIT });
        for _ in 0..4 {
            let velocity = (way + self.scatter(1.0)) * self.random.between(1.0, 3.4);
            let life = self.random.between(0.15, 0.6);
            self.add(Bit {
                kind: PuffKind::Spark,
                at,
                velocity,
                size: 0.006,
                color: Vec3::new(0.8, 0.92, 1.0),
                alpha: 1.0,
                glow: 12.0,
                life,
                falls: 1.0,
                streak: 0.025,
                ..BIT
            });
        }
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
            let velocity = self.scatter(1.0).along_plane(Vec3::Y) * amount + Vec3::Y * 0.2;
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
            let velocity = Vec3::Y * self.random.between(0.3, 0.8) + self.scatter(0.12);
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

    pub fn show(&mut self, seconds: f32, eye: DVec3, scene: &mut Scene) {
        for bit in &mut self.bits {
            bit.age += seconds;
            bit.velocity += Vec3::Y * (-DOWN * bit.falls * seconds);
            bit.velocity = bit.velocity * exp(-bit.drag * seconds);
            bit.at += (bit.velocity * seconds).wide();
            bit.size += bit.grows * seconds;
        }
        self.bits.retain(|bit| bit.age < bit.life);
        for bit in &self.bits {
            let left = 1.0 - bit.age / bit.life;
            let streaks = bit.kind == PuffKind::Spark;
            // Streaks keep their strength, and smoke thins out from the start.
            let alpha = if streaks { bit.alpha * (left * 3.0).min(1.0) } else { bit.alpha * left.sqrt() };
            let begins = if streaks || bit.kind == PuffKind::Flash { 1.0 } else { (bit.age * 14.0).min(1.0) };
            scene.puffs.push(Puff {
                kind: bit.kind,
                at: (bit.at - eye).narrow(),
                size: bit.size,
                color: bit.color,
                alpha: alpha * begins,
                way: if streaks { bit.velocity * bit.streak } else { Vec3::Y },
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
        scene.marks.extend(self.marks.iter().map(|mark| das_render::Mark {
            kind: mark.kind,
            at: (mark.at - eye).narrow(),
            size: [mark.size; 2],
            deep: mark.size.max(0.08),
            color: mark.color,
            alpha: mark.alpha * ((50.0 - mark.age) * 0.2).min(1.0),
            way: mark.way,
            turn: mark.turn,
            seed: mark.seed,
            ..das_render::Mark::default()
        }));
        for flash in &mut self.flashes {
            flash.age += seconds;
        }
        self.flashes.retain(|flash| flash.age < flash.life);
        scene.lights.extend(self.flashes.iter().map(|flash| {
            let left = 1.0 - flash.age / flash.life;
            Light {
                id: 0,
                at: (flash.at - eye).narrow(),
                color: flash.color,
                strength: flash.strength * left * left,
                reach: flash.reach,
                way: -Vec3::Y,
                cone: 10.0,
                shadows: false,
            }
        }));
        self.roll(seconds);
        scene.items.extend(self.shells.iter().map(|shell| Item {
            at: (shell.at - eye).narrow(),
            turn: shell.turn,
            size: shell.size,
            rounding: shell.size.x * 0.45,
            color: shell.color,
            roughness: 0.3,
            metal: if shell.size.x > 0.015 { 0.0 } else { 1.0 },
            ..Item::default()
        }));
    }

    fn roll(&mut self, seconds: f32) {
        for shell in &mut self.shells {
            shell.age += seconds;
            if shell.spin == Vec3::ZERO {
                continue;
            }
            shell.velocity += Vec3::Y * (-DOWN * seconds);
            shell.at += (shell.velocity * seconds).wide();
            shell.turn = shell.turn.spun(shell.spin, seconds);
            if shell.at.y < shell.floor + 0.008 {
                shell.at.y = shell.floor + 0.008;
                let bounce = -shell.velocity.y * 0.35;
                shell.velocity = Vec3::new(shell.velocity.x * 0.6, bounce, shell.velocity.z * 0.6);
                shell.spin = shell.spin * 0.6;
                if bounce < 0.35 {
                    // It lies flat.
                    let along = shell.turn.forward().along_plane(Vec3::Y).direction_or(Vec3::X);
                    (shell.spin, shell.turn) = (Vec3::ZERO, Quat::facing(along, Vec3::Y));
                }
            }
        }
        self.shells.retain(|shell| shell.age < 9.0);
    }

    /// Between 0 and 1, never still. For flames and lamps that fail.
    pub fn flicker(seconds: f64) -> f32 {
        let t = (seconds % 1000.0) as f32;
        (0.6 + 0.25 * sin(t * 23.0) + 0.25 * sin(t * 41.0 + 1.3)).clamp(0.0, 1.0)
    }
}
