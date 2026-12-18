//! What wheels leave behind on soft ground: tracks, and dust when they go fast. Only to look at. Nothing on the server
//! knows them, so somebody who comes later sees none.

use das_entity::{Entity, World};
use das_machines::Wheel;
use das_math::{Quat, Random, Vec3};
use das_place::{Spot, gravity_at, seen_from};
use das_render::{Mark, MarkKind, Puff, Scene};
use std::collections::{BTreeMap, VecDeque};

/// Metres that one print is long.
const LONG: f32 = 0.6;
/// A wheel that is further than this from its last print was put there, and did not roll.
const JUMP: f32 = 3.0;
/// Prints and clouds at the most. The oldest go first.
const MOST_PRINTS: usize = 1200;
const MOST_DUST: usize = 160;
/// Seconds that a print stays, and over how many of them it fades.
const STAYS: f64 = 90.0;
const FADES: f64 = 20.0;
/// Seconds that dust hangs about.
const HANGS: f32 = 1.6;
/// Metres a second from which wheels raise dust, and at which there is the most of it.
const DUSTY: f32 = 2.0;
const DUSTIEST: f32 = 12.0;
/// Further away than this nothing is drawn.
const FAR: f32 = 110.0;

struct Print {
    /// In the place that the machine was in.
    spot: Spot,
    wide: f32,
    color: Vec3,
    start: f64,
    seed: u64,
}

struct Dust {
    spot: Spot,
    speed: Vec3,
    size: f32,
    color: Vec3,
    thick: f32,
    start: f64,
    seed: u64,
}

/// Keep one for as long as the game runs.
#[derive(Default)]
pub struct Trails {
    /// Where the last print of each wheel ended.
    ends: BTreeMap<(Entity, u32), Spot>,
    prints: VecDeque<Print>,
    dust: VecDeque<Dust>,
    count: u64,
}

impl Trails {
    /// Follows these wheels, as [`MachineView::wheels`](crate::MachineView::wheels) has them. `soft` says for what a wheel
    /// stands on, and where, which colour the ground has. None is hard ground, which keeps no tracks.
    pub fn follow(
        &mut self,
        world: &World,
        wheels: &[(Entity, Wheel)],
        soft: impl Fn(Entity, &Spot) -> Option<Vec3>,
        now: f64,
    ) {
        let mut ends = BTreeMap::new();
        for (machine, wheel) in wheels {
            let Some(body) = world.get::<Spot>(*machine).filter(|_| !wheel.on.is_none()) else { continue };
            let turn = body.turn * wheel.turn;
            let below = wheel.at - wheel.turn.up() * wheel.kind.radius;
            let here = Spot { at: body.at + body.turn.turn(below).wide(), turn, place: body.place };
            let key = (*machine, wheel.part);
            let Some(end) = self.ends.get(&key).filter(|end| end.place == here.place).copied() else {
                ends.insert(key, here);
                continue;
            };
            let gone = (here.at - end.at).narrow();
            let far = gone.length();
            if far > JUMP && !cfg!(fault = "a_jump_leaves_tracks") {
                ends.insert(key, here);
                continue;
            }
            if far < LONG {
                ends.insert(key, end);
                continue;
            }
            // As many whole prints as fit. The next one begins where the last one ends, however fast it goes.
            let prints = (far / LONG).floor();
            let part = gone * (LONG / far);
            #[cfg(not(fault = "fast_wheels_leave_gaps"))]
            let last = Spot { at: end.at + (part * prints).wide(), ..here };
            #[cfg(fault = "fast_wheels_leave_gaps")]
            let last = here;
            ends.insert(key, last);
            let ground = soft(wheel.on, &here);
            #[cfg(fault = "hard_ground_keeps_tracks")]
            let ground = ground.or(Some(Vec3::ZERO));
            let Some(color) = ground else { continue };
            // It lies along the way that the wheel went, which is not always where it points.
            let up = turn.up();
            let ahead = (gone - up * gone.dot(up)).direction_or(turn.forward());
            for i in 0..prints as u32 {
                self.count += 1;
                self.prints.push_back(Print {
                    spot: Spot {
                        at: end.at + (part * (i as f32 + 0.5)).wide(),
                        turn: Quat::from_axes(ahead.cross(up), up, ahead * -1.0),
                        ..here
                    },
                    wide: wheel.kind.wide,
                    color,
                    start: now,
                    seed: self.count,
                });
            }
            let fast = ((wheel.speed.abs() - DUSTY) / (DUSTIEST - DUSTY)).clamp(0.0, 1.0);
            if fast > 0.0 {
                self.dust.push_back(Dust {
                    spot: here,
                    speed: turn.forward() * (wheel.speed * 0.22) + up * (0.5 + 0.9 * fast),
                    size: wheel.kind.wide * (0.7 + 0.5 * fast),
                    color,
                    thick: 0.10 + 0.26 * fast,
                    start: now,
                    seed: self.count,
                });
            }
        }
        self.ends = ends;
        while self.prints.len() > MOST_PRINTS {
            self.prints.pop_front();
        }
        while self.dust.len() > MOST_DUST {
            self.dust.pop_front();
        }
    }

    /// How many prints there are.
    pub fn len(&self) -> usize {
        self.prints.len()
    }

    pub fn is_empty(&self) -> bool {
        self.prints.is_empty()
    }

    pub fn show(&mut self, world: &World, eye: &Spot, now: f64, scene: &mut Scene) {
        self.prints.retain(|print| now - print.start < STAYS && world.is_alive(print.spot.place));
        self.dust.retain(|dust| now - dust.start < f64::from(HANGS) && world.is_alive(dust.spot.place));
        for print in &self.prints {
            let (at, turn) = seen_from(world, &print.spot, eye.place);
            let at = (at - eye.at).narrow();
            if at.length() > FAR {
                continue;
            }
            let left = ((STAYS - (now - print.start)) / FADES).min(1.0) as f32;
            scene.marks.push(Mark {
                kind: MarkKind::Track,
                at,
                way: turn.up(),
                top: turn.forward(),
                size: [print.wide * 0.5, LONG * 0.5],
                // Ground is not flat, and the springs are drawn a little later than they are worked out.
                deep: 0.35,
                color: print.color * 0.5,
                alpha: 0.75 * left,
                seed: (print.seed % 64) as f32,
                ..Mark::default()
            });
        }
        for dust in &self.dust {
            let age = (now - dust.start) as f32;
            let (at, turn) = seen_from(world, &dust.spot, eye.place);
            let at = (at - eye.at).narrow();
            if at.length() > FAR {
                continue;
            }
            // Thrown up, slowed down by what is around it, and then it sinks a little.
            let slowed = (1.0 - das_math::exp(-age * 2.2)) / 2.2;
            let pull = gravity_at(world, dust.spot.place, dust.spot.at) * (0.012 * age * age);
            let back = turn * dust.spot.turn.inverse();
            let off = back.turn(dust.speed * slowed + pull);
            let left = (1.0 - age / HANGS).max(0.0);
            let mut random = Random::new(dust.seed);
            for _ in 0..2 {
                let mut part = || random.between(-1.0, 1.0);
                let aside = Vec3::new(part(), part(), part()) * (dust.size * (0.4 + 0.7 * age));
                scene.puffs.push(Puff {
                    at: at + off + aside,
                    size: dust.size * (0.55 + 1.5 * age.max(0.0).sqrt()),
                    // Fine grains are paler than the ground they come from.
                    color: dust.color * 1.2,
                    alpha: dust.thick * left * (age * 8.0).clamp(0.0, 1.0),
                    turn: part() * 3.0,
                    seed: (dust.seed % 97) as f32 + part(),
                    ..Puff::default()
                });
            }
        }
    }
}
