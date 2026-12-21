//! What one sees through the windows: a ring far larger than the station turns around it, with wings that drink the sun, and
//! ice drifts along. Nobody can go there, so that the server knows nothing about it.

use das_client::Models;
use das_math::{Quat, Random, Vec3};
use das_render::{Copied, Copies, Pack, Scene, named};
use std::{f32::consts::TAU, sync::Arc};

/// The models are made this much smaller.
const TIMES: f32 = 9.5;
const RADIUS: f32 = 20.0 * TIMES;
const PARTS: usize = 24;
const SPOKES: usize = 6;
/// Degrees that the ring turns in a second, and how much it leans, so that it does not lie level with the windows.
const TURNS: f32 = 0.35;
const LEANS: f32 = -0.14;
const MODELS: [&str; 7] = ["hull", "spoke", "wing", "dish", "floe", "works", "wreck"];
/// The parts of the ring that have no windows, and the one that the ice hit.
const WORKS: [usize; 6] = [3, 7, 11, 14, 18, 21];
const WRECK: usize = 9;

pub struct Outside {
    pack: Pack,
    version: usize,
    kinds: Arc<Vec<das_render::CopyKind>>,
    /// The ring with everything on it, and the ice.
    lists: [Arc<Vec<Copied>>; 2],
}

fn around(angle: f32) -> Quat {
    Quat::around(Vec3::Y, angle)
}

impl Outside {
    pub fn load(models: &mut Models) -> Self {
        Self {
            pack: models.pack("outside"),
            version: usize::MAX,
            kinds: Arc::default(),
            lists: Default::default(),
        }
    }

    fn renew(&mut self) {
        let kinds: Vec<_> = MODELS.iter().map(|name| self.pack.kind(name)).collect();
        let there = |kind: u8| kinds[kind as usize].is_some();
        let white = Vec3::new(1.0, 1.0, 1.0);
        let mut ring = Vec::new();
        let mut add = |kind: u8, at: Vec3, turn: Quat| {
            if there(kind) {
                ring.push(Copied::new(kind, at, turn, TIMES, white));
            }
        };
        for part in 0..PARTS {
            let turn = around(part as f32 / PARTS as f32 * TAU);
            let kind = if part == WRECK {
                6
            } else if WORKS.contains(&part) {
                5
            } else {
                0
            };
            add(kind, turn.turn(Vec3::Z * RADIUS), turn);
            if part.is_multiple_of(PARTS / SPOKES) {
                // Inwards, and it ends well before the station.
                add(1, turn.turn(Vec3::Z * (RADIUS - 8.0)), turn * around(TAU * 0.5));
            } else if part % 4 == 2 {
                add(2, turn.turn(Vec3::new(0.0, 8.0, RADIUS)), turn * around(0.5));
            } else if part % 8 == 5 {
                add(3, turn.turn(Vec3::new(0.0, 8.0, RADIUS)), turn);
            }
        }
        let mut random = Random::new(41);
        let mut ice = Vec::new();
        for _ in 0..70 {
            let far = random.between(RADIUS * 1.15, RADIUS * 2.6);
            let at =
                around(random.between(0.0, TAU)).turn(Vec3::Z * far) + Vec3::Y * random.between(-80.0, 90.0);
            let turn = around(random.between(0.0, TAU)) * Quat::around(Vec3::X, random.between(0.0, TAU));
            if there(4) {
                // Many small ones and a few large ones.
                let part = random.between(0.0, 1.0);
                ice.push(Copied::new(4, at, turn, 0.8 + 11.0 * part * part * part, white));
            }
        }
        self.lists = [Arc::new(ring), Arc::new(ice)];
        self.kinds = Arc::new(kinds.into_iter().map(Option::unwrap_or_default).collect());
    }

    pub fn show(&mut self, eye: Vec3, now: f64, scene: &mut Scene) {
        if self.version != self.pack.version() {
            self.version = self.pack.version();
            self.renew();
        }
        let turned = |speed: f32| around((now * f64::from(speed)).rem_euclid(360.0).to_radians() as f32);
        let lean = Quat::around(Vec3::new(0.7507, 0.0, 0.6606), LEANS);
        let turns = [lean * turned(TURNS), turned(TURNS * 0.15)];
        for (index, (list, turn)) in self.lists.iter().zip(turns).enumerate() {
            if !list.is_empty() {
                scene.copies.push(Copies {
                    id: named("outside", index as u64),
                    at: Vec3::Y * 4.0 - eye,
                    turn,
                    reach: RADIUS * 2.8,
                    kinds: self.kinds.clone(),
                    list: list.clone(),
                });
            }
        }
    }
}
