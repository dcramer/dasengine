//! The models of what stands about in the station, and of what its walls and ceilings carry. The server knows only boxes, and
//! those are what everybody bumps into.

use das_client::Models;
use das_math::{Quat, Random, Vec3};
use das_place::Spot;
use das_render::{Copied, Copies, Light, Pack, Scene};
use lowlight_shared::map::{self, Dress};
use std::{collections::HashSet, f32::consts::FRAC_PI_2, sync::Arc};

/// An overseer looks in at this height. See `open_roof`.
const CUT: f32 = 3.0;
/// What makes a noise all the time: the model, its sound, how loud, from how far away, and whether it needs power.
/// The landmarks of the rooms can be heard from outside, so that people find their way with their ears as well.
const NOISES: [(&str, &str, f32, f32, bool); 9] = [
    ("duct", "vent", 0.5, 11.0, true),
    ("pipes", "pipes", 0.8, 7.0, false),
    ("lamp", "buzz", 0.7, 6.0, true),
    ("reactor", "reactor", 2.4, 30.0, false),
    ("cryo", "cryo", 2.0, 22.0, false),
    ("press", "press", 1.5, 22.0, true),
    ("pump-wheel", "wheel", 2.6, 26.0, false),
    ("window", "cabin", 1.6, 16.0, true),
    ("crystals", "ice", 2.2, 12.0, false),
];
/// The light strips in the walls: how many of the nearest shine, and how far away they may be.
const STRIPS: usize = 14;
const STRIPS_FAR: f32 = 26.0;
/// What the landmarks of the rooms shine with: the model, where its light is, its colour and its strength.
const SHINING: [(&str, [f32; 3], [f32; 3], f32); 6] = [
    ("reactor", [0.0, 2.6, -1.6], [0.25, 1.0, 0.72], 26.0),
    ("cryo", [0.0, 2.0, -1.4], [0.30, 0.70, 1.0], 20.0),
    ("pump-wheel", [0.0, 2.4, -1.4], [0.30, 0.66, 1.0], 20.0),
    ("window", [0.0, 2.2, -1.2], [0.55, 0.78, 1.0], 18.0),
    ("crystals", [0.0, 1.0, -0.7], [0.26, 0.64, 1.0], 5.0),
    ("drill", [0.0, 1.0, 0.0], [1.0, 0.62, 0.25], 16.0),
];
/// Seconds between two noises of the hull.
const QUIET: [f32; 2] = [7.0, 24.0];

/// Its number if it goes on, its name, where it is, its pitch, and how loud it is.
pub type Noise = (Option<u32>, &'static str, Vec3, f32, f32);

/// Rooms get a list each, so that whole lists can be left out.
pub const ROOMS: usize = map::NUMBERS;

struct List {
    middle: Vec3,
    reach: f32,
    list: Arc<Vec<Copied>>,
}

pub struct Rooms {
    /// See [`pack_of`].
    packs: [Pack; 3],
    all: Vec<Dress>,
    version: Option<[usize; 3]>,
    random: Random,
    /// Seconds until the hull is heard again.
    until: f32,
    kinds: Arc<Vec<das_render::CopyKind>>,
    /// First everything, then only what an overseer sees.
    lists: [Vec<List>; 2],
    /// Boxes that are not shown any more, by where they are, in the same two ways.
    boxes: [HashSet<[i32; 3]>; 2],
}

/// Which of the packs has a model: what stands about, what covers the walls, or what is made of ice.
fn pack_of(model: &str) -> usize {
    const WALLS: [&str; 10] =
        ["bay", "upper", "sign", "drill", "door-bay", "reactor", "cryo", "press", "pump-wheel", "window"];
    const ICE: [&str; 6] = ["ice-", "icicles", "berg", "lump", "column", "crystals"];
    let any = |starts: &[&str]| starts.iter().any(|start| model.starts_with(start));
    if any(&ICE) { 2 } else { usize::from(any(&WALLS)) }
}

/// The colour of whatever is painted on the walls of a room.
fn paint(room: u32) -> Vec3 {
    let [r, g, b] = match room {
        3 => [1.0, 0.70, 0.36],
        4 => [0.58, 0.86, 0.76],
        5 => [0.66, 0.84, 1.0],
        6 => [1.0, 0.56, 0.30],
        7 => [0.42, 0.62, 0.84],
        8 => [1.0, 0.84, 0.64],
        _ => [1.0, 1.0, 1.0],
    };
    Vec3::new(r, g, b)
}

fn key(at: Vec3) -> [i32; 3] {
    at.to_array().map(|part| (part * 20.0).round() as i32)
}

impl Rooms {
    pub fn load(models: &mut Models) -> Self {
        let none = || [Vec::new(), Vec::new()];
        Self {
            packs: ["rooms", "walls", "cave"].map(|name| models.pack(name)),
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
        let kinds: Vec<_> = names.iter().map(|name| self.packs[pack_of(name)].kind(name)).collect();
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
                    let turn = Quat::around(Vec3::Y, dress.quarters * FRAC_PI_2);
                    Copied::new(
                        place(dress.model) as u8,
                        dress.at - middle,
                        turn,
                        1.0,
                        if pack_of(dress.model) == 1 { paint(room) } else { Vec3::new(1.0, 1.0, 1.0) },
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

    /// The strips in the walls run on batteries when the power is out. Then they are what is left, and red.
    fn shine(&self, eye: Vec3, lit: &[bool; ROOMS], scene: &mut Scene) {
        let strips = self.all.iter().filter(|dress| dress.model == "bay-light");
        let mut near: Vec<(f32, &Dress)> = strips.map(|dress| (dress.at.distance(eye), dress)).collect();
        near.retain(|(far, _)| *far < STRIPS_FAR);
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (far, dress) in near.into_iter().take(STRIPS) {
            let turn = Quat::around(Vec3::Y, dress.quarters * FRAC_PI_2);
            // Fading in with the distance, so that nobody sees one begin.
            let part = ((STRIPS_FAR - far) / 6.0).min(1.0);
            scene.lights.push(Light {
                at: dress.at + turn.turn(Vec3::new(0.0, 1.35, -0.45)) - eye,
                color: if lit[dress.room as usize % ROOMS] {
                    Vec3::new(1.0, 0.66, 0.32)
                } else {
                    Vec3::new(1.0, 0.16, 0.05)
                },
                strength: if lit[dress.room as usize % ROOMS] { 1.1 } else { 1.5 } * part,
                reach: 4.5,
                shadows: false,
                ..Light::default()
            });
        }
    }

    /// The landmarks have a power of their own, so that people find their way in the dark.
    fn shine_far(&self, eye: Vec3, scene: &mut Scene) {
        for (index, dress) in self.all.iter().enumerate() {
            let Some((_, at, color, strength)) = SHINING.iter().find(|(model, ..)| *model == dress.model)
            else {
                continue;
            };
            let turn = Quat::around(Vec3::Y, dress.quarters * FRAC_PI_2);
            scene.lights.push(Light {
                id: 3 << 55 | index as u64,
                at: dress.at + turn.turn(Vec3::from_array(*at)) - eye,
                color: Vec3::from_array(*color),
                strength: *strength,
                reach: 15.0,
                ..Light::default()
            });
        }
    }

    pub fn show(&mut self, eye: &Spot, above: bool, lit: &[bool; ROOMS], scene: &mut Scene) {
        let version = std::array::from_fn(|index| self.packs[index].version());
        if self.version != Some(version) {
            self.version = Some(version);
            self.renew();
        }
        let from = eye.at.narrow();
        let boxes = &self.boxes[usize::from(above)];
        if !boxes.is_empty() {
            scene.items.retain(|item| !boxes.contains(&key(item.at + from)));
        }
        self.shine(from, lit, scene);
        self.shine_far(from, scene);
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
