//! Looks over a whole map: what nobody can reach, how long the walks are, and from where somebody sees too much.

use crate::{
    Floors, Traveller,
    floors::{Map, Node},
};
use das_entity::{Entity, World};
use das_math::{DVec3, Quat, Vec3};
use das_physics::{Space, What, layer};
use das_place::Spot;
use std::{cmp::Reverse, collections::BinaryHeap, fmt::Write as _};

/// Some floor that belongs together.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Patch {
    /// A point on it.
    pub at: DVec3,
    pub square_metres: f32,
    /// Nothing is above it. In a building that is the roof, and nobody has to get there.
    pub open: bool,
}

/// How far somebody at a point sees.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sight {
    pub at: DVec3,
    /// Metres, and the way it goes.
    pub longest: f32,
    pub way: Vec3,
    /// How far they see on average, all around.
    pub usual: f32,
}

/// What [`Floors::survey`] found.
#[derive(Clone, Debug, PartialEq)]
pub struct Survey {
    pub square_metres: f32,
    /// Floor that none of the starts leads to, the largest first. Tops of walls and crates are among them.
    pub cut_off: Vec<Patch>,
    /// Floor that people get to but not back from, such as a pit that is too deep.
    pub traps: Vec<Patch>,
    /// For each start, the metres to each point of the map. More than any walk if there is no way.
    walks: Vec<Vec<f32>>,
}

const EYES: f32 = 1.6;
const AROUND: usize = 48;
/// Nobody looks further than this, in metres.
const FARTHEST: f32 = 300.0;

impl Map {
    /// Metres from `start` to every point. With `back`, from every point to `start`.
    fn walks(&self, start: Node, traveller: Traveller, back: Option<&[Vec<(Node, f32)>]>) -> Vec<f32> {
        let mut all = vec![f32::MAX; self.levels.len()];
        let mut open = BinaryHeap::from([(Reverse(0_u32), start)]);
        all[start as usize] = 0.0;
        let whole = |far: f32| (far * 1000.0) as u32;
        while let Some((Reverse(far), node)) = open.pop() {
            let here = all[node as usize];
            if far > whole(here) {
                continue;
            }
            let mut visit = |next: Node, step: f32| {
                let there = here + step;
                if whole(there) < whole(all[next as usize].min(1e6)) {
                    all[next as usize] = there;
                    open.push((Reverse(whole(there)), next));
                }
            };
            match back {
                None => self.neighbours(node, traveller, visit),
                Some(back) => back[node as usize].iter().for_each(|(next, step)| visit(*next, *step)),
            }
        }
        all
    }

    /// Every step the other way round.
    fn backwards(&self, traveller: Traveller) -> Vec<Vec<(Node, f32)>> {
        let mut back = vec![Vec::new(); self.levels.len()];
        for node in 0..self.levels.len() as Node {
            self.neighbours(node, traveller, |next, step| back[next as usize].push((node, step)));
        }
        back
    }

    /// The points for which `is` says yes, gathered into patches. The largest first.
    fn patches(
        &self,
        traveller: Traveller,
        back: &[Vec<(Node, f32)>],
        is: impl Fn(Node) -> bool,
    ) -> Vec<Patch> {
        let mut seen = vec![false; self.levels.len()];
        let mut found = Vec::new();
        for first in 0..self.levels.len() as Node {
            if seen[first as usize] || !is(first) {
                continue;
            }
            let (mut open, mut all) = (vec![first], Vec::new());
            seen[first as usize] = true;
            while let Some(node) = open.pop() {
                all.push(node);
                let mut visit = |next: Node, _| {
                    if !seen[next as usize] && is(next) {
                        seen[next as usize] = true;
                        open.push(next);
                    }
                };
                self.neighbours(node, traveller, &mut visit);
                back[node as usize].iter().for_each(|(next, step)| visit(*next, *step));
            }
            let middle = all.iter().fold(Vec3::ZERO, |sum, node| sum + self.point(*node)) / all.len() as f32;
            let far = |node: &Node| self.point(*node).distance(middle);
            let near = all.iter().min_by(|a, b| far(a).total_cmp(&far(b)).then(a.cmp(b)));
            let at = near.map_or(middle, |node| self.point(*node)).wide();
            // A map looks for ceilings up to 100 metres over its box.
            // A roof may go on a little under the edge of a higher one.
            let under = all.iter().filter(|node| self.levels[**node as usize].room <= 100.0).count();
            let open = under * 20 <= all.len();
            found.push(Patch { at, square_metres: self.square() * all.len() as f32, open });
        }
        found.sort_by(|a, b| b.square_metres.total_cmp(&a.square_metres));
        found
    }

    fn square(&self) -> f32 {
        self.area.cell * self.area.cell
    }
}

impl Floors {
    /// Looks over the whole map of a place, for people who begin at one of `starts`. Takes a while for a large map,
    /// so it is for tests and tools. `None` if the place has no map, or there is no floor near a start.
    pub fn survey(&self, place: Entity, starts: &[DVec3], traveller: Traveller) -> Option<Survey> {
        let map = self.maps.get(&place)?;
        let starts: Option<Vec<Node>> = starts.iter().map(|at| map.nearest(at.narrow())).collect();
        let starts = starts.filter(|starts| !starts.is_empty())?;
        let back = map.backwards(traveller);
        let walks: Vec<_> = starts.iter().map(|start| map.walks(*start, traveller, None)).collect();
        let homes: Vec<_> = starts.iter().map(|start| map.walks(*start, traveller, Some(&back))).collect();
        let leads = |all: &[Vec<f32>], node: Node| all.iter().any(|walk| walk[node as usize] < f32::MAX);
        #[cfg(not(fault = "a_pit_is_no_trap"))]
        let is_trap = |node| leads(&walks, node) && !leads(&homes, node);
        #[cfg(fault = "a_pit_is_no_trap")]
        let is_trap = |node| leads(&homes, node) && !leads(&homes, node);
        Some(Survey {
            square_metres: map.square() * map.levels.len() as f32,
            cut_off: map.patches(traveller, &back, |node| !leads(&walks, node)),
            traps: map.patches(traveller, &back, is_trap),
            walks,
        })
    }

    /// How far people see from where they can get to, at one point every `apart` metres. The longest first.
    pub fn sights(&self, survey: &Survey, world: &World, place: Entity, apart: f32) -> Vec<Sight> {
        let Some(map) = self.maps.get(&place) else { return Vec::new() };
        let mut space = Space::default();
        das_entity::Derived::refresh(&mut space, world);
        let every = ((apart / map.area.cell).round() as usize).max(1);
        let mut all = Vec::new();
        for node in 0..map.levels.len() as Node {
            let column = map.column_of[node as usize] as usize;
            if survey.walks.iter().all(|walk| walk[node as usize] == f32::MAX)
                || !(column % map.wide).is_multiple_of(every)
                || !(column / map.wide).is_multiple_of(every)
            {
                continue;
            }
            let at = map.point(node).wide();
            let eyes = Spot { at: at + (Vec3::Y * EYES).wide(), place, ..Spot::default() };
            let mut sight = Sight { at, longest: 0.0, way: Vec3::ZERO, usual: 0.0 };
            for i in 0..AROUND {
                // Not at even angles, which slip through the very edge where two walls touch.
                let way = Quat::around(Vec3::Y, (i as f32 + 0.37) / AROUND as f32 * std::f32::consts::TAU)
                    .forward();
                let hit = space.ray(world, &eyes, way * FARTHEST, What::layers(layer::SOLID));
                let far = FARTHEST * hit.map_or(1.0, |hit| hit.part);
                sight.usual += far / AROUND as f32;
                if far > sight.longest {
                    (sight.longest, sight.way) = (far, way);
                }
            }
            all.push(sight);
        }
        all.sort_by(|a, b| b.longest.total_cmp(&a.longest));
        all
    }

    /// Metres to walk from one of the survey's starts, by its number, to a point.
    pub fn walk(&self, survey: &Survey, place: Entity, start: usize, to: DVec3) -> Option<f32> {
        let node = self.maps.get(&place)?.nearest(to.narrow())?;
        survey.walks.get(start)?.get(node as usize).copied().filter(|far| *far < f32::MAX)
    }

    /// The map from above as text, up to `wide` letters across: the number of the start that is nearest, `=` where two
    /// are as far, `!` for a trap, `x` for what is cut off, and nothing where there is no floor. +Z is down.
    pub fn drawn(&self, survey: &Survey, place: Entity, wide: usize) -> String {
        let Some(map) = self.maps.get(&place) else { return String::new() };
        let every = map.wide.div_ceil(wide.max(1));
        let is_trap = |at: DVec3| survey.traps.iter().any(|trap| trap.at.distance(at) < 0.1);
        let mut text = String::new();
        for z in (0..map.deep).step_by(every) {
            let mut row = String::new();
            for x in (0..map.wide).step_by(every) {
                let mut mark = ' ';
                for node in map.nodes(z * map.wide + x) {
                    let mut far: Vec<(f32, usize)> = survey
                        .walks
                        .iter()
                        .zip(1..)
                        .map(|(walk, number)| (walk[node as usize], number))
                        .collect();
                    far.sort_by(|a, b| a.0.total_cmp(&b.0));
                    mark = match far[..] {
                        _ if is_trap(map.point(node).wide()) => '!',
                        [(least, _), ..] if least == f32::MAX && mark == ' ' => 'x',
                        [(least, _), ..] if least == f32::MAX => mark,
                        [(a, _), (b, _), ..] if b - a < map.area.cell * 2.0 => '=',
                        [(_, number), ..] => char::from_digit(number as u32, 36).unwrap_or('?'),
                        [] => mark,
                    };
                }
                row.push(mark);
            }
            let _ = writeln!(text, "{}", row.trim_end());
        }
        text
    }
}

impl Survey {
    /// The findings in words, with patches of at least `least` square metres.
    pub fn told(&self, least: f32) -> String {
        let mut text = format!("{:.0} m² of floor\n", self.square_metres);
        for (what, patches) in
            [("nobody can get to", &self.cut_off), ("there is no way back from", &self.traps)]
        {
            let large: Vec<_> = patches.iter().filter(|patch| patch.square_metres >= least).collect();
            let small = patches.len() - large.len();
            for Patch { at, square_metres, open } in large {
                let sky = if *open { ", with nothing above" } else { "" };
                let (x, y, z) = (at.x, at.y, at.z);
                let _ = writeln!(text, "{what} {square_metres:.0} m² at {x:.1} {y:.1} {z:.1}{sky}");
            }
            if small > 0 {
                let _ = writeln!(text, "{what} {small} patches smaller than {least} m²");
            }
        }
        text
    }
}
