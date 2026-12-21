//! What the brood's nest spreads over floors and walls. It is only for the eye, and follows from the buildings that a player
//! knows of, so it gives nothing away.

use das_client::Models;
use das_entity::{Entity, World};
use das_math::{Quat, Random, Vec3};
use das_place::Spot;
use das_render::{Copied, Copies, Pack, Scene, named};
use lowlight_shared::{BROOD, Building, Match, kinds, map, side_of};
use std::{collections::BTreeMap, f32::consts::FRAC_PI_2, sync::Arc};

/// The names in the pack. The first three lie on the floor, the next two climb walls.
const PIECES: [&str; 6] = ["mat-1", "mat-2", "mat-3", "climb-1", "climb-2", "sacks"];
/// Metres between two pieces on the floor.
const APART: f32 = 1.2;
/// How much of itself a nest grows in a second, and how much it loses when its building is gone.
const GROWS: f32 = 0.22;
const DIES: f32 = 0.05;

/// How far around a building the nest reaches, in metres.
fn reach(kind: u32) -> f32 {
    match kind {
        kinds::HEART => 14.0,
        kinds::WOMB => 6.5,
        kinds::ROOT => 6.0,
        kinds::SPIKER => 3.0,
        _ => 0.0,
    }
}

#[derive(Clone, Copy)]
struct Patch {
    at: Vec3,
    reach: f32,
    /// From 0 to 1.
    grown: f32,
}

/// A place where a piece can be.
struct Bed {
    piece: usize,
    at: Vec3,
    turn: Quat,
    size: f32,
    room: u32,
    /// The nest has to be this strong here before the piece comes out.
    from: f32,
}

pub struct Nest {
    pack: Pack,
    beds: Vec<Bed>,
    patches: BTreeMap<Entity, Patch>,
    number: u32,
    /// What the lists were made from: the version of the pack, and how grown everything was.
    made: (usize, f32, usize),
    kinds: Arc<Vec<das_render::CopyKind>>,
    lists: Vec<(Vec3, f32, Arc<Vec<Copied>>)>,
}

fn beds() -> Vec<Bed> {
    let mut random = Random::new(77);
    let mut out = Vec::new();
    let steps = (kinds::EDGE * 2.0 / APART) as i32;
    for step in 0..steps * steps {
        let mut place = |n: i32| n as f32 * APART - kinds::EDGE + random.between(-0.45, 0.45);
        let at = Vec3::new(place(step % steps), 0.0, place(step / steps));
        let (turn, size) = (random.between(0.0, std::f32::consts::TAU), random.between(0.75, 1.25));
        let (kind, from) = (random.below(3) as usize, random.between(0.0, 0.45));
        let sacks = random.chance(0.05);
        let room = map::room_at(at.x, at.z);
        if room == 0 {
            continue;
        }
        let turn = Quat::around(Vec3::Y, turn);
        // A little below the floor, each at its own height, so that no two of them flicker.
        let low = Vec3::Y * (-0.012 + 0.010 * (step % 7) as f32 / 7.0);
        out.push(Bed { piece: kind, at: at + low, turn, size, room, from });
        if sacks {
            out.push(Bed { piece: 5, at, turn, size: size * 0.9, room, from: 0.45 + from * 0.5 });
        }
    }
    for dress in map::dress(0) {
        let wall = dress.model.starts_with("bay") || dress.model.starts_with("ice-");
        if !wall || dress.at.y > 0.5 || dress.hangs {
            continue;
        }
        let (size, from) = (random.between(0.85, 1.3), random.between(0.0, 0.3));
        let turn = Quat::around(Vec3::Y, dress.quarters * FRAC_PI_2);
        out.push(Bed {
            piece: 3 + random.below(2) as usize,
            at: dress.at,
            turn,
            size,
            room: dress.room,
            from,
        });
    }
    out
}

impl Nest {
    pub fn load(models: &mut Models) -> Self {
        Self {
            pack: models.pack("growth"),
            beds: beds(),
            patches: BTreeMap::new(),
            number: 0,
            made: (usize::MAX, 0.0, 0),
            kinds: Arc::default(),
            lists: Vec::new(),
        }
    }

    fn follow(&mut self, world: &World, seconds: f32) {
        let number = world.view::<&Match>().next().map_or(0, |(_, game)| game.number);
        if number != self.number {
            self.number = number;
            self.patches.clear();
        }
        for (who, (building, spot)) in world.view::<(&Building, &Spot)>() {
            let reach = reach(building.kind);
            if reach == 0.0 || side_of(world, who) != BROOD {
                continue;
            }
            // What was already there when somebody came to see it does not grow before their eyes.
            let new = Patch { at: spot.at.narrow(), reach, grown: building.done };
            let patch = self.patches.entry(who).or_insert(new);
            patch.grown = (patch.grown + (GROWS + DIES) * seconds).min(building.done + DIES * seconds);
        }
        for patch in self.patches.values_mut() {
            patch.grown -= DIES * seconds;
        }
        self.patches.retain(|_, patch| patch.grown > 0.0);
    }

    /// How strong the nest is somewhere, from 0 to 1.
    fn strength(&self, at: Vec3) -> f32 {
        let of = |patch: &Patch| {
            let far = patch.at.distance(at) / (patch.reach * patch.grown.max(0.05));
            (1.0 - far).max(0.0)
        };
        self.patches.values().map(of).fold(0.0, f32::max)
    }

    fn renew(&mut self) {
        let kinds: Vec<_> = PIECES.iter().map(|name| self.pack.kind(name)).collect();
        self.lists.clear();
        for room in 0..crate::rooms::ROOMS as u32 {
            let mut list: Vec<(usize, &Bed, f32)> = Vec::new();
            for bed in self.beds.iter().filter(|bed| bed.room == room && kinds[bed.piece].is_some()) {
                let part = ((self.strength(bed.at) - bed.from * 0.8) * 5.0).clamp(0.0, 1.0);
                if part > 0.02 {
                    list.push((bed.piece, bed, part * (2.0 - part)));
                }
            }
            if list.is_empty() {
                continue;
            }
            let sum = list.iter().fold(Vec3::ZERO, |sum, (_, bed, _)| sum + bed.at);
            let middle = sum * (1.0 / list.len() as f32);
            let far = list.iter().map(|(_, bed, _)| bed.at.distance(middle)).fold(0.0, f32::max);
            let one = |(piece, bed, part): &(usize, &Bed, f32)| {
                let tone = 0.75 + 0.35 * bed.from;
                let tint = Vec3::new(tone, tone, tone);
                Copied::new(*piece as u8, bed.at - middle, bed.turn, bed.size * part, tint)
            };
            self.lists.push((middle, far + 2.0, Arc::new(list.iter().map(one).collect())));
        }
        let plain = |kind: Option<das_render::CopyKind>| {
            let mut kind = kind.unwrap_or_default();
            // Too thin for light to bounce off.
            kind.rough.clear();
            kind
        };
        self.kinds = Arc::new(kinds.into_iter().map(plain).collect());
    }

    pub fn show(&mut self, world: &World, eye: &Spot, seconds: f32, scene: &mut Scene) {
        self.follow(world, seconds);
        let grown: f32 = self.patches.values().map(|patch| patch.grown).sum();
        let now = (self.pack.version(), grown, self.patches.len());
        if now.0 != self.made.0 || now.2 != self.made.2 || (now.1 - self.made.1).abs() > 0.02 {
            self.made = now;
            self.renew();
        }
        for (index, (middle, reach, list)) in self.lists.iter().enumerate() {
            scene.copies.push(Copies {
                id: named("nest", index as u64),
                at: *middle - eye.at.narrow(),
                turn: Quat::NONE,
                reach: *reach,
                kinds: self.kinds.clone(),
                list: list.clone(),
            });
        }
    }
}
