//! Shadow maps for lamps. All lamps share one big picture, and a map is only drawn again when something near its
//! lamp has moved.

use crate::{Light, renderer::Thing};
use das_math::{DVec3, Vec3, cos, sin};
use std::collections::BTreeMap;

/// Pixels along each side of one map, and maps along each side of the big picture.
pub const TILE: u32 = 256;
pub const TILES: u32 = 16;
/// Each has three maps beside each other and three below them. The same as in light_read.wgsl.
const ACROSS: u32 = TILES / 3;
pub const MOST: usize = (ACROSS * (TILES / 2)) as usize;
/// A lamp with a narrower beam than this, in radians, has a single map that is as wide as its beam. It has four times the
/// pixels of one of six, so what moves before a flashlight throws a sharp shadow.
const NARROW: f32 = 1.0;
/// Lamps whose maps are drawn again in one picture, and how many things may be drawn into them. In a crowd nearly every
/// lamp has somebody moving below it, and a shadow that is one or two pictures old is hard to see.
const EACH_PICTURE: usize = 10;
const DRAWN: usize = 350;
/// Smoke never stands still, but it is slow and soft. So lamps near it are drawn again only once in so many pictures.
const SMOKE_STAYS: u64 = 4;
pub const NEAR: f32 = 0.05;

/// Forward, right and up for each of the six maps. The same as `cube_face` in light_read.wgsl.
pub const FACES: [[Vec3; 3]; 6] = [
    [Vec3::X, Vec3::Z, Vec3::Y],
    [Vec3::new(-1.0, 0.0, 0.0), Vec3::new(0.0, 0.0, -1.0), Vec3::Y],
    [Vec3::Y, Vec3::X, Vec3::Z],
    [Vec3::new(0.0, -1.0, 0.0), Vec3::new(-1.0, 0.0, 0.0), Vec3::Z],
    [Vec3::Z, Vec3::new(-1.0, 0.0, 0.0), Vec3::Y],
    [Vec3::new(0.0, 0.0, -1.0), Vec3::X, Vec3::Y],
];

/// The single map of a lamp that shines one way: where it looks, and how wide, as the tangent of half its angle.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Aim {
    pub way: Vec3,
    /// 0 for a lamp with six maps.
    pub wide: f32,
}

impl Aim {
    fn of(light: &Light) -> Self {
        if light.cone >= NARROW || cfg!(fault = "a_beam_has_coarse_shadows") {
            return Self::default();
        }
        // A little more than its light, for the soft edge.
        let half = light.cone.max(0.02) * 1.04;
        Self { way: light.way.direction_or(-Vec3::Y), wide: sin(half) / cos(half) }
    }

    /// Forward, right and up. The same as `lamp_reaching` in light_read.wgsl.
    fn axes(&self) -> [Vec3; 3] {
        let side = if self.way.y.abs() > 0.9 { Vec3::X } else { Vec3::Y };
        let right = self.way.cross(side).direction_or(Vec3::X);
        [self.way, right, right.cross(self.way)]
    }
}

/// Where the maps of a lamp are, and what they were drawn with.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Held {
    pub slot: u32,
    pub aim: Aim,
}

#[derive(Clone, Copy, Default)]
struct Slot {
    lamp: u64,
    aim: Aim,
    /// What the map was drawn from. 0 if it never was.
    stamp: u64,
    /// Pictures since it went out of date.
    waits: u32,
}

#[derive(Default)]
pub struct Lamps {
    slots: Vec<Slot>,
    picture: u64,
}

/// One map to draw again.
pub struct Job {
    /// Its corner and its side in the big picture, in pixels.
    pub corner: [u32; 2],
    pub side: u32,
    pub light: usize,
    /// Forward, right and up, and how wide it is as in [`Aim`].
    pub axes: [Vec3; 3],
    pub wide: f32,
    /// Which things cast shadows in it.
    pub casters: Vec<u32>,
}

/// Two numbers as one that looks random.
pub fn stirred(a: u64, b: u64) -> u64 {
    let x = (a ^ b.rotate_left(32)).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    (x ^ (x >> 29)).wrapping_mul(0xBF58_476D_1CE4_E5B9) ^ (x >> 32)
}

/// A place in the world to the nearest half millimetre.
pub fn place_stamp(at: DVec3) -> u64 {
    at.to_array().into_iter().fold(7, |sum, part| stirred(sum, (part * 2048.0).round() as i64 as u64))
}

impl Lamps {
    /// Gives the most important lamps a place, and finds which maps are out of date. Returns the place of each
    /// light, or `None` for no shadows.
    ///
    /// `woods` are lists of copies: where they are, how far they reach, and their stamp. `smoke` is where some is and
    /// how large.
    pub fn plan(
        &mut self,
        lights: &[Light],
        things: &[Thing],
        woods: &[(Vec3, f32, u64)],
        smoke: &[(Vec3, f32)],
        eye: DVec3,
    ) -> (Vec<Option<Held>>, Vec<Job>) {
        self.slots.resize(MOST, Slot::default());
        self.picture += 1;
        let mut wanted: Vec<usize> = (0..lights.len())
            .filter(|i| lights[*i].shadows && lights[*i].id != 0 && lights[*i].strength > 0.0)
            .collect();
        let far = |i: &usize| lights[*i].at.length() - lights[*i].reach;
        wanted.sort_by(|a, b| far(a).total_cmp(&far(b)).then(lights[*a].id.cmp(&lights[*b].id)));
        wanted.truncate(MOST);
        let keep: BTreeMap<u64, usize> = wanted.iter().map(|i| (lights[*i].id, *i)).collect();
        let mut places = vec![None; lights.len()];
        let mut free = Vec::new();
        for (slot, state) in self.slots.iter_mut().enumerate() {
            match keep.get(&state.lamp) {
                Some(light) => places[*light] = Some(Held { slot: slot as u32, aim: state.aim }),
                None => {
                    *state = Slot::default();
                    free.push(slot as u32);
                }
            }
        }
        // Everything that is out of date, and how much it matters.
        let mut old = Vec::new();
        for i in wanted {
            let light = &lights[i];
            let Some(slot) = places[i].map(|held| held.slot).or_else(|| free.pop()) else { continue };
            let near: Vec<u32> = (0..things.len() as u32)
                .filter(|t| {
                    let thing = &things[*t as usize];
                    let reach = light.reach + thing.reach;
                    thing.casts && (thing.at - light.at).length_squared() < reach * reach
                })
                .collect();
            let own = stirred(place_stamp(eye + light.at.wide()), u64::from(light.reach.to_bits()));
            let own = if light.cone < 3.2 {
                stirred(own, place_stamp(light.way.wide()) ^ u64::from(light.cone.to_bits()))
            } else {
                own
            };
            let woods = woods.iter().filter(|(at, reach, _)| {
                let reach = light.reach + reach;
                (*at - light.at).length_squared() < reach * reach
            });
            let own = woods.fold(own, |sum, (_, _, stamp)| stirred(sum, *stamp));
            let smoky = smoke.iter().any(|(at, size)| {
                let reach = light.reach + size;
                (*at - light.at).length_squared() < reach * reach
            });
            // Not all of them in the same picture.
            let own =
                if smoky { stirred(own, 1 + (self.picture + u64::from(slot)) / SMOKE_STAYS) } else { own };
            let stamp = near.iter().fold(own, |sum, t| sum.wrapping_add(things[*t as usize].stamp)).max(1);
            let state = &mut self.slots[slot as usize];
            state.lamp = light.id;
            if state.stamp == stamp {
                state.waits = 0;
            } else {
                state.waits += 1;
                // One that was never drawn gives no light in the right places, so it goes before all others.
                let new = if state.stamp == 0 { 1000.0 } else { 0.0 };
                #[cfg(not(fault = "far_lamps_wait_forever"))]
                let waits = state.waits as f32;
                #[cfg(fault = "far_lamps_wait_forever")]
                let waits = 1.0;
                old.push((new + waits / (1.0 + far(&i).max(0.0) / 6.0), i, slot, stamp, near));
            }
            places[i] = (state.stamp != 0).then_some(Held { slot, aim: state.aim });
        }
        // The sort keeps the nearest first among equals.
        old.sort_by(|a, b| b.0.total_cmp(&a.0));
        let mut jobs = Vec::new();
        let mut drawn = 0;
        for (_, i, slot, stamp, near) in old.into_iter().take(EACH_PICTURE) {
            // The first one always, however much stands around it.
            if drawn > 0 && drawn + near.len() > DRAWN {
                continue;
            }
            let light = &lights[i];
            // At least one, so that it counts.
            drawn += near.len().max(1);
            let state = &mut self.slots[slot as usize];
            let aim = Aim::of(light);
            (state.stamp, state.waits, state.aim) = (stamp, 0, aim);
            places[i] = Some(Held { slot, aim });
            let first = [slot % ACROSS * 3 * TILE, slot / ACROSS * 2 * TILE];
            let one = [aim.axes()];
            let (faces, side, wide) =
                if aim.wide > 0.0 { (&one[..], TILE * 2, aim.wide) } else { (&FACES[..], TILE, 1.0) };
            for (face, axes) in faces.iter().enumerate() {
                let [ahead, right, up] = axes;
                let corner = [first[0] + face as u32 % 3 * TILE, first[1] + face as u32 / 3 * TILE];
                // The corner of one of six maps is 54.7 degrees from its middle.
                let lit = aim.wide > 0.0
                    || light.cone > 3.2
                    || das_math::acos(light.way.dot(*ahead).clamp(-1.0, 1.0)) < light.cone + 0.956;
                let sees = |t: &&u32| {
                    let thing = &things[**t as usize];
                    let to = thing.at - light.at;
                    let deep = to.dot(*ahead) * wide;
                    let edge = (1.0 + wide * wide).sqrt() * thing.reach;
                    to.dot(*right).abs() - deep < edge && to.dot(*up).abs() - deep < edge
                };
                let casters = if lit { near.iter().filter(sees).copied().collect() } else { Vec::new() };
                jobs.push(Job { corner, side, light: i, axes: *axes, wide, casters });
            }
        }
        (places, jobs)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use das_math::Quat;

    fn someone(at: Vec3, picture: u64) -> Thing {
        Thing {
            at,
            turn: Quat::NONE,
            size: Vec3::new(0.5, 1.8, 0.5),
            color: Vec3::ZERO,
            glow: 0.0,
            reach: 1.0,
            still: false,
            is_box: false,
            casts: true,
            clear: false,
            hidden: false,
            // They move in every picture.
            stamp: stirred(place_stamp(at.wide()), picture),
        }
    }

    #[test]
    fn a_crowd_costs_no_more_than_it_may_and_every_lamp_gets_its_turn() {
        let lights: Vec<Light> = (0..30)
            .map(|i| Light {
                id: i + 1,
                at: Vec3::new(i as f32 * 5.0, 3.0, 0.0),
                reach: 9.0,
                ..Light::default()
            })
            .collect();
        let mut lamps = Lamps::default();
        let mut last = vec![0; lights.len()];
        let mut times = vec![0; lights.len()];
        let mut longest = vec![0; lights.len()];
        for picture in 1..400_u64 {
            let crowd: Vec<Thing> =
                (0..600).map(|i| someone(Vec3::new((i / 4) as f32, 0.0, (i % 4) as f32), picture)).collect();
            let (places, jobs) = lamps.plan(&lights, &crowd, &[], &[], DVec3::ZERO);
            let mut now: Vec<usize> = jobs.iter().map(|job| job.light).collect();
            now.dedup();
            let near =
                |light: usize| crowd.iter().filter(|t| (t.at - lights[light].at).length() < 10.0).count();
            let drawn: usize = now.iter().map(|light| near(*light)).sum();
            assert!(drawn <= DRAWN && now.len() <= EACH_PICTURE && !now.is_empty(), "{drawn} for {now:?}");
            for light in now {
                (last[light], times[light]) = (picture, times[light] + 1);
            }
            for light in 0..lights.len() {
                longest[light] = longest[light].max(picture - last[light]);
            }
            // From then on every one of them has its shadows.
            assert!(picture < 15 || places.iter().all(Option::is_some));
        }
        assert!(
            times[0] > 2 * times[29] && longest[0] <= 6,
            "the nearest matter most: {times:?} {longest:?}"
        );
        assert!(longest.iter().all(|pictures| *pictures <= 45), "one waits for too long: {longest:?}");
    }

    #[test]
    fn a_beam_has_one_sharp_map_that_goes_with_it() {
        let beam = |way: Vec3| [Light { id: 1, reach: 20.0, cone: 0.5, way, ..Light::default() }];
        let crowd = [someone(-Vec3::Z * 5.0, 1), someone(Vec3::Z * 5.0, 1)];
        let mut lamps = Lamps::default();
        for way in [-Vec3::Z, Vec3::new(0.3, -0.1, -1.0).direction_or(Vec3::X), -Vec3::Y, Vec3::Y] {
            let (places, jobs) = lamps.plan(&beam(way), &crowd, &[], &[], DVec3::ZERO);
            assert_eq!((jobs.len(), jobs[0].side), (1, TILE * 2), "one large map");
            let [ahead, right, up] = jobs[0].axes;
            let off =
                [ahead.dot(right), ahead.dot(up), right.dot(up), ahead.dot(way) - 1.0, up.length() - 1.0];
            assert!(off.iter().all(|off| off.abs() < 1e-5), "{off:?}");
            assert_eq!(places[0].expect("it was drawn").aim.way, ahead);
        }
        let ahead = lamps.plan(&beam(-Vec3::Z), &crowd, &[], &[], DVec3::ZERO).1;
        assert_eq!(ahead[0].casters, [0], "nobody behind it");
        // All around it takes six, and none of them lie over those of another lamp.
        let lights: Vec<Light> =
            (0..MOST as u64).map(|i| Light { id: i + 1, reach: 3.0, ..Light::default() }).collect();
        let mut lamps = Lamps::default();
        let mut seen = std::collections::BTreeSet::new();
        for _ in 0..MOST {
            for job in lamps.plan(&lights, &[], &[], &[], DVec3::ZERO).1 {
                assert!(job.corner.iter().all(|at| at + job.side <= TILE * TILES));
                assert!(seen.insert(job.corner), "two maps at {:?}", job.corner);
            }
        }
        assert_eq!(seen.len(), MOST * 6);
    }

    #[test]
    fn a_lamp_where_nothing_moves_costs_nothing() {
        let light = [Light { id: 1, reach: 9.0, ..Light::default() }];
        let crowd: Vec<Thing> = (0..900).map(|i| someone(Vec3::new((i % 9) as f32, -2.0, 0.0), 1)).collect();
        let mut lamps = Lamps::default();
        // More than may be drawn, but nobody else needs it.
        const NONE: &[(Vec3, f32)] = &[];
        let far = (Vec3::new(90.0, 0.0, 0.0), 20.0, 5);
        let wood = |stamp| [(Vec3::new(12.0, 0.0, 0.0), 5.0, stamp), far];
        assert_eq!(lamps.plan(&light, &crowd, &wood(1), NONE, DVec3::ZERO).1.len(), 6);
        assert!(lamps.plan(&light, &crowd, &wood(1), NONE, DVec3::ZERO).1.is_empty());
        assert_eq!(lamps.plan(&light, &crowd, &wood(2), NONE, DVec3::ZERO).1.len(), 6, "a tree fell");
        // Smoke moves all the time, and stops the light only a few times in a second.
        let smoke = [(Vec3::new(0.0, 2.0, 0.0), 1.0)];
        let drawn: usize =
            (0..40).map(|_| lamps.plan(&light, &crowd, &wood(2), &smoke, DVec3::ZERO).1.len() / 6).sum();
        assert!((10..=11).contains(&drawn), "drawn {drawn} times in 40 pictures");
        // Once more without it, and then never again.
        assert_eq!(lamps.plan(&light, &crowd, &wood(2), NONE, DVec3::ZERO).1.len(), 6);
        assert!(lamps.plan(&light, &crowd, &wood(2), NONE, DVec3::ZERO).1.is_empty());
    }
}
