//! What is there for a moment: explosions, and the fire of engines.

use crate::looks::{CELL, throttle};
use das_client::{Heard, Page};
use das_entity::{Entity, World};
use das_machine_view::Shards;
use das_machines::Machines;
use das_math::{Quat, Random, Vec3};
use das_place::{Spot, seen_from};
use das_render::{Light, Puff, PuffKind, Scene};
use farreach_shared::{Dug, Wreck, kinds};

/// Seconds.
const BOOM: f32 = 2.4;

/// Seconds that dust hangs about.
const DUST: f32 = 1.8;
/// There is never more dust than this from one place to another.
const MOST_DUST: usize = 24;

struct Dust {
    spot: Spot,
    out: Vec3,
    radius: f32,
    color: Vec3,
    start: f64,
    seed: u64,
}

struct Explosion {
    spot: Spot,
    size: f32,
    start: f64,
    seed: u64,
}

#[derive(Default)]
pub struct Effects {
    booms: Vec<Explosion>,
    dust: Vec<Dust>,
    shards: Shards,
    count: u64,
}

impl Effects {
    pub fn boom(&mut self, spot: Spot, size: f32, now: f64) {
        self.count += 1;
        self.booms.push(Explosion { spot, size, start: now, seed: self.count });
    }

    /// Ground that was dug up or poured out.
    pub fn dust(&mut self, spot: Spot, dug: &Dug, color: Vec3, now: f64) {
        self.count += 1;
        if self.dust.len() >= MOST_DUST {
            self.dust.remove(0);
        }
        self.dust.push(Dust { spot, out: dug.out, radius: dug.radius, color, start: now, seed: self.count });
    }

    fn show_dust(&mut self, world: &World, eye: &Spot, now: f64, scene: &mut Scene) {
        self.dust.retain(|dust| now - dust.start < f64::from(DUST));
        for dust in &self.dust {
            let age = (now - dust.start) as f32;
            let (at, turn) = seen_from(world, &dust.spot, eye.place);
            let (at, out) = ((at - eye.at).narrow(), turn.turn(dust.out));
            let mut random = Random::new(dust.seed);
            for i in 0..9 {
                let mut part = || random.between(-1.0, 1.0);
                let way = turn.turn(Vec3::new(part(), part(), part())) * 0.8 + out;
                let left = (1.0 - age / DUST).max(0.0);
                let far = dust.radius * (0.3 + 1.1 * (1.0 - das_math::exp(-age * 2.5)));
                scene.puffs.push(Puff {
                    kind: PuffKind::Smoke,
                    at: at + way * far,
                    size: dust.radius * (0.35 + 0.5 * age.sqrt()),
                    color: dust.color * 0.9,
                    alpha: 0.30 * left * left,
                    turn: i as f32,
                    seed: i as f32 + dust.seed as f32,
                    ..Puff::default()
                });
            }
            for i in 0..12 {
                let mut part = || random.between(-1.0, 1.0);
                let way = turn.turn(Vec3::new(part(), part(), part())) * 1.4 + out * 2.6;
                let fallen = out * (2.75 * age * age);
                if age < 0.8 {
                    scene.puffs.push(Puff {
                        kind: PuffKind::Spark,
                        at: at + way * (age + 0.05) - fallen,
                        way: way * 0.02,
                        size: 0.03 + 0.03 * (i % 3) as f32,
                        color: dust.color * 0.7,
                        alpha: 1.0,
                        seed: i as f32,
                        ..Puff::default()
                    });
                }
            }
        }
    }

    /// Shards of a part. They fly away from the explosion that broke it, or in all directions.
    pub fn wreck(&mut self, world: &World, spot: Spot, wreck: &Wreck, now: f64) {
        let Some(kind) = kinds::kind(wreck.kind as u16) else { return };
        let size = Vec3::from_array(kind.size.map(f32::from)) * CELL;
        let chosen = kinds::COLORS[wreck.color as usize % kinds::COLORS.len()];
        let color = if kind.painted { kind.color.each_times(chosen) } else { kind.color };
        let last = self.booms.last().filter(|boom| now - boom.start < 0.1);
        let from = last.map(|boom| seen_from(world, &boom.spot, spot.place).0);
        let force = if last.is_some() { 9.0 } else { 2.5 };
        self.shards.add((spot, wreck.speed), size, color, from, force, now);
    }

    pub fn show(&mut self, world: &World, eye: &Spot, now: f64, scene: &mut Scene) {
        self.shards.show(world, eye, now, scene);
        self.show_dust(world, eye, now, scene);
        self.booms.retain(|boom| now - boom.start < f64::from(BOOM));
        for boom in &self.booms {
            let age = (now - boom.start) as f32;
            // Where it was, on the ship that it hit.
            let (at, turn) = seen_from(world, &boom.spot, eye.place);
            let at = (at - eye.at).narrow();
            let mut random = Random::new(boom.seed);
            let mut way = || {
                let mut part = || random.between(-1.0, 1.0);
                (turn.turn(Vec3::new(part(), part(), part())).direction_or(Vec3::Y), random.between(0.4, 1.0))
            };
            for i in 0..14 {
                let (way, fast) = way();
                // Fast at first. Nothing slows it down later, because there is no air.
                let far = boom.size * fast * (0.25 + 0.9 * (1.0 - das_math::exp(-age * 3.0)) + age * 0.35);
                let left = (1.0 - age / BOOM).max(0.0);
                let hot = (1.0 - age * 2.6).max(0.0);
                scene.puffs.push(Puff {
                    kind: PuffKind::Smoke,
                    at: at + way * far,
                    size: boom.size * (0.25 + 0.35 * age.sqrt()) * fast,
                    color: Vec3::new(0.22, 0.21, 0.20) + Vec3::new(1.0, 0.45, 0.12) * hot,
                    alpha: 0.55 * left * left,
                    glow: hot * 9.0,
                    turn: i as f32,
                    seed: i as f32 + boom.seed as f32,
                    ..Puff::default()
                });
            }
            for i in 0..26 {
                let (way, fast) = way();
                if age < 0.9 * fast {
                    let speed = 22.0 * fast;
                    scene.puffs.push(Puff {
                        kind: PuffKind::Spark,
                        at: at + way * (speed * age + 0.3),
                        way: way * 0.7,
                        size: 0.025,
                        color: Vec3::new(1.0, 0.72, 0.35),
                        alpha: 1.0 - age / (0.9 * fast),
                        glow: 14.0,
                        seed: i as f32,
                        ..Puff::default()
                    });
                }
            }
            if age < 0.35 {
                let strength = 160.0 * (1.0 - age / 0.35);
                scene.lights.push(Light {
                    id: boom.seed ^ 5 << 60,
                    at,
                    color: Vec3::new(1.0, 0.62, 0.3),
                    strength,
                    reach: boom.size * 7.0,
                    way: Vec3::Y,
                    cone: 7.0,
                    shadows: false,
                });
            }
        }
    }

    /// Fire behind each engine at work, and its hum.
    #[allow(clippy::too_many_arguments)]
    pub fn engines(
        &self,
        world: &World,
        machines: &Machines,
        ships: &[(Entity, Vec3, Quat)],
        eye: Quat,
        scene: &mut Scene,
        page: &mut Page,
        now: f64,
    ) {
        for (ship, at, turn) in ships {
            let Some(built) = machines.of(*ship) else { continue };
            for part in built.parts().iter().filter(|part| part.kind == kinds::ENGINE) {
                let throttle = throttle(world, *ship, part);
                let Some((middle, own)) = built.spot_of(machines, part).filter(|_| throttle > 0.02) else {
                    continue;
                };
                let back = (*turn * own).turn(Vec3::Z);
                let nozzle = *at + turn.turn(middle) + back * 1.5;
                let flicker = 0.9 + 0.1 * das_math::sin(now as f32 * 61.0 + part.id as f32);
                for i in 0..7 {
                    let far = i as f32 / 7.0;
                    scene.puffs.push(Puff {
                        kind: PuffKind::Smoke,
                        at: nozzle + back * (far * 3.4 * throttle * flicker),
                        size: 0.72 * (1.0 - far * 0.72),
                        color: Vec3::new(0.30, 0.55, 1.0) + Vec3::new(0.5, 0.35, 0.0) * (1.0 - far),
                        alpha: 0.42 * throttle * (1.0 - far),
                        glow: 7.0 * throttle,
                        turn: now as f32 * 9.0 + i as f32,
                        seed: i as f32 + part.id as f32,
                        ..Puff::default()
                    });
                }
                scene.lights.push(Light {
                    id: das_math::mixed(ship.to_bits(), u64::from(part.id)),
                    at: nozzle + back * 0.8,
                    color: Vec3::new(0.45, 0.68, 1.0),
                    strength: 26.0 * throttle * flicker,
                    reach: 13.0,
                    way: back,
                    cone: 7.0,
                    shadows: false,
                });
                let heard = Heard {
                    loud: throttle * 0.9,
                    pitch: 0.8 + 0.4 * throttle,
                    ..Heard::from(eye.inverse().turn(nozzle))
                };
                page.keep_playing(ship.to_bits() as u32 ^ part.id << 20, "engine", heard);
            }
        }
    }
}
