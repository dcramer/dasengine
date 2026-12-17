//! The works: a deck beside the station where machines run by themselves. A wheel, four lifts to ride, and a crane whose
//! arm carries another arm. Everything is made of the same parts that players have, so they can change or break it.

use crate::ships;
use das_entity::{Entity, World};
use das_machines::{Arm, Part, TURNS, arm_of, build, found, send, turn};
use das_math::{Vec3, cos, sin};
use das_place::{Place, Spot};
use farreach_shared::kinds;
use std::collections::BTreeSet;
use std::f32::consts::TAU;

das_entity::component! {
    /// Keeps an arm moving.
    pub struct Keeps {
        /// Seconds for once there and back. 0 to turn on and on.
        period: f32 = 0.0,
        /// Where in that it begins, from 0 to 1.
        phase: f32 = 0.0,
        /// What part of its reach or of its speed it uses.
        part: f32 = 1.0,
    }
}

/// Cells along each side of the deck, and of one floor.
const WIDE: i16 = 48;
const TILE: i16 = 4;
/// The floors that go up and down.
const LIFTS: [[i16; 2]; 4] = [[8, 28], [16, 28], [24, 28], [32, 28]];
const YELLOW: u8 = 2;
const RED: u8 = 1;
const WHITE: u8 = 0;

/// A part to build: its kind, its lowest cell, how it is turned and its colour.
type Slab = (u16, [i16; 3], u8, u8);

struct Yard<'a> {
    world: &'a mut World,
    machine: Entity,
}

impl Yard<'_> {
    /// Builds a part with its lowest cell there. Says its number if there was room.
    fn put(&mut self, kind: u16, [x, y, z]: [i16; 3], turn: u8, color: u8) -> Option<u32> {
        let anchor = kind == kinds::FLOOR && y == 0;
        let part = Part { kind, x, y, z, turn, color, anchor, ..Part::default() };
        let id = build(self.world, self.machine, part).ok()?;
        if matches!(kind, kinds::LAMP) {
            ships::fit(self.world, self.machine, id);
        }
        Some(id)
    }

    /// Builds many parts in any order, as long as all of them hang together in the end.
    /// What is listed twice is built once.
    fn put_all(&mut self, mut open: Vec<Slab>) {
        let mut known = BTreeSet::new();
        open.retain(|(_, at, ..)| known.insert(*at));
        loop {
            let before = open.len();
            open.retain(|(kind, at, turn, color)| self.put(*kind, *at, *turn, *color).is_none());
            if open.is_empty() || open.len() == before {
                break;
            }
        }
        debug_assert!(open.is_empty(), "no room for {open:?}");
    }

    /// Builds an arm that keeps moving, and hands over what it carries.
    fn arm(&mut self, kind: u16, at: [i16; 3], turn: u8, keeps: Keeps) -> Option<Yard<'_>> {
        let id = self.put(kind, at, turn, 0)?;
        ships::fit(self.world, self.machine, id);
        let arm = arm_of(self.world, self.machine, id)?;
        self.world.insert(arm, keeps);
        let machine = self.world.get::<Arm>(arm)?.head;
        Some(Yard { world: self.world, machine })
    }
}

/// How a part has to be turned so that its top is that way.
fn with_top(way: Vec3) -> u8 {
    (0..TURNS).find(|number| turn(*number).up().dot(way) > 0.9).unwrap_or(0)
}

/// Builds all of it. `corner` is the lowest corner of its deck.
pub fn settle(world: &mut World, corner: Spot, down: Place) -> Entity {
    world.register::<Keeps>();
    let machine = found(world, corner, down, 0.5, true);
    das_machines::prepare(world);
    let mut yard = Yard { world, machine };
    for x in (0..WIDE).step_by(TILE as usize) {
        for z in (0..WIDE).step_by(TILE as usize) {
            if !LIFTS.contains(&[x, z]) {
                yard.put(kinds::FLOOR, [x, 0, z], 0, 0);
            }
        }
    }
    for (i, at) in LIFTS.into_iter().enumerate() {
        lift(&mut yard, at, i as f32 / 4.0);
    }
    wheel(&mut yard, [38, 16, 24]);
    crane(&mut yard, [18, 1, 9]);
    for [x, z] in [[1, 1], [46, 1], [1, 46], [46, 46], [24, 46]] {
        for y in 1..7 {
            yard.put(kinds::BLOCK, [x, y, z], 0, YELLOW);
        }
        yard.put(kinds::LAMP, [x, 7, z], 0, 0);
    }
    das_machines::prepare(world);
    machine
}

/// A floor that goes up three metres and comes back. Its piston hangs under the deck.
fn lift(yard: &mut Yard, [x, z]: [i16; 2], phase: f32) {
    for at in
        [[x + 4, -1, z + 1], [x + 4, -2, z + 1], [x + 4, -3, z + 1], [x + 3, -3, z + 1], [x + 2, -3, z + 1]]
    {
        yard.put(kinds::BLOCK, at, 0, YELLOW);
    }
    let keeps = Keeps { period: 14.0, phase, ..Keeps::default() };
    if let Some(mut top) = yard.arm(kinds::PISTON, [x + 1, -3, z + 1], 0, keeps) {
        top.put(kinds::FLOOR, [x, 0, z], 0, 0);
    }
}

/// Which way a slope has to be turned to be full on those two sides.
fn slope_with(foot: Vec3, back: Vec3) -> u8 {
    let fits = |number: &u8| {
        let turn = turn(*number);
        turn.up().dot(foot) < -0.9 && turn.turn(Vec3::Z).dot(back) < -0.9
    };
    (0..TURNS).find(fits).unwrap_or(0)
}

/// Metres from the middle of the wheel to its rim, and half of each straight side.
const RIM: i16 = 6;
const SIDE: i16 = 3;

/// A wheel with eight sides that stands upright on the side of a tower.
fn wheel(yard: &mut Yard, [x, y, z]: [i16; 3]) {
    for up in 1..=y + 1 {
        for (a, b) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
            yard.put(kinds::BLOCK, [x + 2 + a, up, z + b], 0, WHITE);
        }
    }
    for (b, back) in [(-2, Vec3::Z), (2, -Vec3::Z)] {
        yard.put(kinds::SLOPE, [x + 2, 1, z + b], slope_with(-Vec3::Y, back), YELLOW);
    }
    let keeps = Keeps { part: 0.4, ..Keeps::default() };
    let Some(mut hub) = yard.arm(kinds::ROTOR, [x + 1, y, z], with_top(-Vec3::X), keeps) else { return };
    // In squares of a metre, but with only half a metre in the middle, so that it hangs in balance.
    let cells = |square: i16| match square {
        0 => 0..1,
        1.. => square * 2 - 1..square * 2 + 1,
        _ => square * 2..square * 2 + 2,
    };
    // From the hub outwards, because each part has to hold on to one that is there.
    let mut squares: Vec<(i16, i16, u8)> = Vec::new();
    for out in 1..RIM {
        squares.extend([(out, 0), (-out, 0), (0, out), (0, -out)].map(|(a, b)| (a, b, WHITE)));
    }
    let straight = (0..=SIDE).map(|along| (RIM, along));
    let corner = (1..RIM - SIDE).map(|step| (RIM - step, SIDE + step));
    let quarter: Vec<(i16, i16)> = straight.chain(corner).chain((0..=SIDE).map(|b| (b, RIM))).collect();
    let mut slopes = Vec::new();
    for (up, right) in [(1, 1), (1, -1), (-1, 1), (-1, -1)] {
        let color = if up == right { RED } else { YELLOW };
        squares.extend(quarter.iter().map(|(a, b)| (a * up, b * right, color)));
        for step in 0..RIM - SIDE {
            // Outside each step, and inside it.
            slopes.push(((RIM - step) * up, (SIDE + step + 1) * right, -up, -right, color));
            slopes.push(((RIM - step - 1) * up, (SIDE + step) * right, up, right, color));
        }
    }
    let mut open: Vec<Slab> = Vec::new();
    for (a, b, color) in squares {
        for up in cells(a) {
            for right in cells(b) {
                open.extend([0, -1].map(|deep| (kinds::BLOCK, [x + deep, y + up, z + right], 0, color)));
            }
        }
    }
    for (a, b, foot, back, color) in slopes {
        let turn = slope_with(Vec3::Y * f32::from(foot), Vec3::Z * f32::from(back));
        open.push((kinds::SLOPE, [x - 1, y + cells(a).start, z + cells(b).start], turn, color));
    }
    open.push((kinds::BLOCK, [x - 1, y, z], 0, WHITE));
    for (a, b) in [(9, 1), (-9, -1), (1, -9), (-1, 9)] {
        open.push((kinds::LAMP, [x, y + a, z + b], 0, WHITE));
    }
    hub.put_all(open);
}

/// It swings back and forth, while the piston on its end goes down and up.
fn crane(yard: &mut Yard, [x, y, z]: [i16; 3]) {
    let mut foot = Vec::new();
    for (a, b) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
        foot.extend([0, 1].map(|up| (kinds::BLOCK, [x + a, y + up, z + b], 0, YELLOW)));
    }
    for (a, b, back) in [(-2, 0, Vec3::X), (2, 0, -Vec3::X), (0, -2, Vec3::Z), (0, 2, -Vec3::Z)] {
        foot.push((kinds::SLOPE, [x + a, y, z + b], slope_with(-Vec3::Y, back), YELLOW));
    }
    yard.put_all(foot);
    let swings = Keeps { period: 26.0, part: 0.45, ..Keeps::default() };
    let Some(mut mast) = yard.arm(kinds::ROTOR, [x, y + 2, z], 0, swings) else { return };
    let top = y + 14;
    let mut frames: Vec<Slab> =
        (y + 4..=top).step_by(2).map(|up| (kinds::FRAME, [x, up, z], 0, WHITE)).collect();
    for out in (2..=12).step_by(2) {
        frames.push((kinds::FRAME, [x + out, top, z], 0, WHITE));
        if out <= 6 {
            frames.push((kinds::FRAME, [x - out, top, z], 0, WHITE));
        }
    }
    // The weight behind it, with its edges cut.
    for (a, b, c) in [
        (-6, -1, 0),
        (-5, -1, 0),
        (-6, -2, 0),
        (-5, -2, 0),
        (-6, -1, 1),
        (-5, -1, 1),
        (-6, -2, 1),
        (-5, -2, 1),
    ] {
        frames.push((kinds::BLOCK, [x + a, top + b, z + c], 0, RED));
    }
    frames.push((kinds::SLOPE, [x - 4, top - 2, z], slope_with(Vec3::Y, -Vec3::X), RED));
    frames.push((kinds::LAMP, [x + 6, top - 1, z], 0, WHITE));
    mast.put_all(frames);
    let dips = Keeps { period: 13.0, part: 0.9, ..Keeps::default() };
    let Some(mut hand) = mast.arm(kinds::PISTON, [x + 12, top - 2, z], with_top(-Vec3::Y), dips) else {
        return;
    };
    // Its head is one block. Four claws around it.
    let low = top - 3;
    let claws = [(1, 0, -Vec3::X), (-2, 0, Vec3::X)];
    hand.put_all(
        claws
            .map(|(a, b, back)| (kinds::SLOPE, [x + 12 + a, low - 1, z + b], slope_with(Vec3::Y, back), RED))
            .into(),
    );
}

/// Sends every arm on its way. Call it before `das_machines::work_arms`.
pub fn work(world: &mut World) {
    let time = f64::from(world.tick) / 60.0;
    let all: Vec<(Entity, Keeps, Arm)> =
        world.view::<(&Keeps, &Arm)>().map(|(arm, (keeps, own))| (arm, *keeps, *own)).collect();
    for (arm, keeps, own) in all {
        let turn = if keeps.period > 0.0 {
            (time / f64::from(keeps.period) + f64::from(keeps.phase)).fract() as f32 * TAU
        } else {
            TAU / 4.0
        };
        let goal = if own.low < own.high {
            own.low + (own.high - own.low) * keeps.part * (0.5 - 0.5 * cos(turn))
        } else {
            own.speed * keeps.part * sin(turn)
        };
        if (goal - own.goal).abs() > 1e-4 {
            send(world, arm, goal);
        }
    }
}
