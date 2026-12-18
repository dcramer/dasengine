//! The models of what stands about in the station, and of what its walls and ceilings carry. The server knows only boxes, and
//! those are what everybody bumps into.

use das_client::Models;
use das_math::{Quat, Random, Vec3};
use das_place::Spot;
use das_render::{Copied, Copies, Pack, Scene};
use lowlight_shared::map::{self, Dress};
use std::{collections::HashSet, f32::consts::FRAC_PI_2, sync::Arc};

/// An overseer looks in at this height. See `open_roof`.
const CUT: f32 = 3.0;
/// What makes a noise all the time: the model, its sound, how loud, from how far away, and whether it needs power.
const NOISES: [(&str, &str, f32, f32, bool); 3] = [
    ("duct", "vent", 1.0, 11.0, true),
    ("pipes", "pipes", 0.8, 7.0, false),
    ("lamp", "buzz", 0.7, 6.0, true),
];
/// Seconds between two noises of the hull.
const QUIET: [f32; 2] = [7.0, 24.0];

/// Its number if it goes on, its name, where it is, its pitch, and how loud it is.
pub type Noise = (Option<u32>, &'static str, Vec3, f32, f32);

/// Rooms get a list each, so that whole lists can be left out.
const ROOMS: usize = 10;

struct List {
    middle: Vec3,
    reach: f32,
    list: Arc<Vec<Copied>>,
}

pub struct Rooms {
    pack: Pack,
    all: Vec<Dress>,
    version: Option<usize>,
    random: Random,
    /// Seconds until the hull is heard again.
    until: f32,
    kinds: Arc<Vec<das_render::CopyKind>>,
    /// First everything, then only what an overseer sees.
    lists: [Vec<List>; 2],
    /// Boxes that are not shown any more, by where they are, in the same two ways.
    boxes: [HashSet<[i32; 3]>; 2],
}

fn key(at: Vec3) -> [i32; 3] {
    at.to_array().map(|part| (part * 20.0).round() as i32)
}

impl Rooms {
    pub fn load(models: &mut Models) -> Self {
        let none = || [Vec::new(), Vec::new()];
        Self {
            pack: models.pack("rooms"),
            all: map::dress(),
            version: None,
            random: Random::new(3),
            until: QUIET[0],
            kinds: Arc::default(),
            lists: none(),
            boxes: Default::default(),
        }
    }

    /// Takes what has arrived since the last time.
    fn renew(&mut self) {
        let mut names: Vec<&str> = self.all.iter().map(|dress| dress.model).collect();
        names.sort_unstable();
        names.dedup();
        let kinds: Vec<_> = names.iter().map(|name| self.pack.kind(name)).collect();
        let place = |name: &str| names.iter().position(|other| *other == name).unwrap_or_default();
        let tall = |dress: &Dress| kinds[place(dress.model)].as_ref().map_or(0.0, |kind| kind.reach);
        for (above, (lists, boxes)) in self.lists.iter_mut().zip(&mut self.boxes).enumerate() {
            lists.clear();
            boxes.clear();
            let shows = |dress: &&Dress| {
                let high = map::pieces_height(dress.model).unwrap_or(tall(dress));
                kinds[place(dress.model)].is_some()
                    && (above == 0 || !dress.hangs && dress.at.y + high <= CUT)
            };
            for room in 0..ROOMS as u32 {
                let here: Vec<&Dress> =
                    self.all.iter().filter(|dress| dress.room == room).filter(shows).collect();
                if here.is_empty() {
                    continue;
                }
                let middle =
                    here.iter().fold(Vec3::ZERO, |sum, dress| sum + dress.at) * (1.0 / here.len() as f32);
                let one = |dress: &&Dress| {
                    let turn = Quat::around(Vec3::Y, f32::from(dress.quarters) * FRAC_PI_2);
                    Copied::new(
                        place(dress.model) as u8,
                        dress.at - middle,
                        turn,
                        1.0,
                        Vec3::new(1.0, 1.0, 1.0),
                    )
                };
                let reach = here.iter().map(|dress| dress.at.distance(middle)).fold(0.0, f32::max);
                lists.push(List { middle, reach, list: Arc::new(here.iter().map(one).collect()) });
                boxes.extend(here.iter().filter_map(|dress| {
                    let high = map::pieces_height(dress.model)?;
                    Some(key(dress.at + Vec3::Y * (high * 0.5)))
                }));
            }
        }
        let kinds = names.iter().zip(kinds).map(|(name, kind)| {
            let mut kind = kind.unwrap_or_default();
            // The light sits inside of it, and would throw its shadow over the whole room.
            kind.casts = *name != "lamp";
            // Light bounces off what stands about. What hangs on walls is too thin to matter, and a gate would count as a
            // closed box.
            if map::pieces_height(name).is_none() {
                kind.rough.clear();
            }
            kind
        });
        self.kinds = Arc::new(kinds.collect());
    }

    /// What is heard of the station itself, where somebody stands.
    pub fn noises(&mut self, eye: Vec3, lit: bool, seconds: f32) -> Vec<Noise> {
        let mut out = Vec::new();
        for (model, name, loud, far, power) in NOISES {
            if power && !lit {
                continue;
            }
            // The nearest one is enough. All of them together would only be louder.
            let all = self.all.iter().enumerate().filter(|(_, dress)| dress.model == model);
            let near = all.map(|(i, dress)| (i, dress.at, dress.at.distance(eye)));
            let Some((i, at, metres)) = near.min_by(|a, b| a.2.total_cmp(&b.2)) else { continue };
            // It fades towards its end, so that nobody hears it begin.
            let part = (1.0 - metres / far).clamp(0.0, 1.0);
            if part > 0.0 {
                let pitch = 0.92 + 0.16 * ((i * 7 % 11) as f32 / 10.0);
                // One number for each of the few that can be near at a time, and high, so that no other loop has it.
                out.push((Some(0xF000_0000 | i as u32), name, at, pitch, loud * part));
            }
        }
        self.until -= seconds;
        if self.until < 0.0 {
            self.until = self.random.between(QUIET[0], QUIET[1]);
            let name = if self.random.between(0.0, 1.0) < 0.6 { "knock" } else { "groan" };
            let round = self.random.between(0.0, std::f32::consts::TAU);
            let way = Quat::around(Vec3::Y, round).turn(Vec3::Z) * self.random.between(6.0, 22.0);
            let at = eye + way + Vec3::Y * 3.0;
            out.push((None, name, at, self.random.between(0.85, 1.15), self.random.between(0.5, 1.0)));
        }
        out
    }

    pub fn show(&mut self, eye: &Spot, above: bool, scene: &mut Scene) {
        if self.version != Some(self.pack.version()) {
            self.version = Some(self.pack.version());
            self.renew();
        }
        let from = eye.at.narrow();
        let boxes = &self.boxes[usize::from(above)];
        if !boxes.is_empty() {
            scene.items.retain(|item| !boxes.contains(&key(item.at + from)));
        }
        for (index, list) in self.lists[usize::from(above)].iter().enumerate() {
            scene.copies.push(Copies {
                id: 1 << 57 | index as u64,
                at: list.middle - from,
                turn: Quat::NONE,
                reach: list.reach,
                kinds: self.kinds.clone(),
                list: list.list.clone(),
            });
        }
    }
}
