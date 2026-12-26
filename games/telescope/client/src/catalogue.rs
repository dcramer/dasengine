//! Decoders from stars.ts. One immutable list of refracted, extinguished directions for all views.
use das_client::Models;
use das_math::{Quat, Vec3, acos, cos, exp, powf, tan};
use das_render::{Body, Pack, Puff, PuffKind, Scene, named};
use std::collections::BTreeMap;
use telescope_shared::sky::{BODIES, DEG, Night, Optic, equatorial, moon_radius, observation, to_world};

struct Star {
    dir: Vec3,
    magnitude: f32,
    color: Vec3,
}

#[derive(Default)]
pub struct Catalogue {
    night: Option<Night>,
    stars: Vec<Star>,
    cells: BTreeMap<[i32; 3], Vec<usize>>,
    moon: Pack,
}

// Cubes on the unit sphere avoid seams at north and singularities at the zenith.
fn cell(coordinate: f32) -> i32 {
    (coordinate / 0.03).floor() as i32
}

fn color(index: f32) -> Vec3 {
    let table = [
        (-0.4, Vec3::new(0.58, 0.7, 1.0)),
        (0.0, Vec3::new(0.75, 0.84, 1.0)),
        (0.4, Vec3::new(0.96, 0.96, 1.0)),
        (0.65, Vec3::new(1.0, 0.95, 0.86)),
        (1.0, Vec3::new(1.0, 0.84, 0.64)),
        (1.5, Vec3::new(1.0, 0.7, 0.42)),
        (2.2, Vec3::new(1.0, 0.52, 0.26)),
        (3.0, Vec3::new(1.0, 0.4, 0.18)),
    ];
    for [(a, lo), (b, hi)] in table.array_windows() {
        if index <= *b {
            return lo.blend(*hi, ((index - a) / (b - a)).max(0.0));
        }
    }
    table[7].1
}

impl Catalogue {
    pub fn load(&mut self, models: &mut Models) {
        self.moon = models.pack("moon");
        self.moon.ask("moon");
        self.stars.clear();
        self.cells.clear();
        let night = observation();
        let moon = BODIES[0].0;
        let mut put = |eq: Vec3, mag: f32, bv: f32| {
            let dir = to_world(eq);
            let dot = eq.dot(moon);
            if dir.y <= 0.0 || dot > cos(moon_radius()) {
                return;
            }
            let air = 1.0 / (dir.y + 0.05 * exp(-11.0 * dir.y));
            let wash = (night.moonlight * 2.0).min(1.0) * 2.2 * exp(-4.0 * acos(dot.clamp(-1.0, 1.0)));
            let magnitude = mag + 0.17 * (air.min(20.0) - 1.0) + wash;
            self.stars.push(Star { dir, magnitude, color: color(bv) });
        };
        for &[a, b, c, d, e, f, g, h] in include_bytes!("../data/stars.bin").as_chunks::<8>().0 {
            let a = u32::from_le_bytes([a, b, c, d]);
            let b = u32::from_le_bytes([e, f, g, h]);
            let ra = (a >> 10) as f32 / 4194304.0 * 360.0;
            let dec = (b >> 10) as f32 / 4194304.0 * 180.0 - 90.0;
            put(
                equatorial(ra * DEG, dec * DEG),
                (a & 1023) as f32 / 50.0 - 2.0,
                (b & 1023) as f32 / 300.0 - 0.5,
            );
        }
        // Nine Tycho tiles covering the Moon's neighbourhood, down to roughly magnitude 12.
        macro_rules! tiles {
            ($($band:literal-$col:literal),*)=>{[$(($band as f32,$col as f32,
                &include_bytes!(concat!("../data/sky/",stringify!($band),"-",stringify!($col),".bin"))[..])),*]};
        }
        for (band, col, data) in
            tiles!(5 - 21, 5 - 22, 5 - 23, 6 - 24, 6 - 25, 6 - 26, 7 - 26, 7 - 27, 7 - 28)
        {
            let width = 360.0 / (36.0 * cos((band * 10.0 - 85.0) * DEG)).round();
            for &[a, b, c, d, m, ci] in data.as_chunks::<6>().0 {
                let part = |x, y| (f32::from(u16::from_le_bytes([x, y])) + 0.5) / 65536.0;
                let ra = (col + part(a, b)) * width;
                let dec = (band + part(c, d)) * 10.0 - 90.0;
                put(equatorial(ra * DEG, dec * DEG), 8.0 + f32::from(m) / 60.0, f32::from(ci) / 85.0 - 0.5);
            }
        }
        for (&(dir, mag), bv) in BODIES[1..].iter().zip([0.9, 0.65, 1.45, 0.85, 1.0, 0.1, 0.0]) {
            put(dir, mag, bv);
        }
        self.night = Some(night);
        self.stars.sort_by(|a, b| a.magnitude.total_cmp(&b.magnitude));
        for (i, star) in self.stars.iter().enumerate() {
            self.cells.entry(star.dir.to_array().map(cell)).or_default().push(i);
        }
    }

    fn candidates(&self, optic: Optic, forward: Vec3, faintest: f32, mut visit: impl FnMut(&Star)) {
        // The naked eye needs only the bright end of the whole catalogue.
        if optic == Optic::Eye {
            self.stars.iter().take_while(|s| s.magnitude < faintest).for_each(visit);
            return;
        }
        // Each coordinate difference is at most the chord, which is shorter than the
        // angle in radians. Allow for rounding at the padded field stop.
        let radius = optic.field() * 0.52;
        let range = |v| cell(v - radius)..=cell(v + radius);
        let z = range(forward.z);
        for x in range(forward.x) {
            for y in range(forward.y) {
                let row = [x, y, *z.start()]..=[x, y, *z.end()];
                for (_, indices) in self.cells.range(row) {
                    let stars = indices.iter().map(|&i| &self.stars[i]);
                    stars.take_while(|s| s.magnitude < faintest).for_each(&mut visit);
                }
            }
        }
    }

    pub fn draw(&self, scene: &mut Scene, optic: Optic) {
        let Some(night) = &self.night else { return };
        let eye = scene.eye;
        let moon = to_world(BODIES[0].0);
        // Eye-relative distances put the yard in front without giving the sky any parallax.
        let distance = 120.0;
        let radius = distance * tan(moon_radius());
        if let Some(mesh) = self.moon.mesh("moon", 0.0) {
            scene.bodies.push(Body {
                id: named("lunar disc", 0),
                mesh,
                at: moon * distance,
                // The importer turns glTF +Z to the engine model’s forward (-Z).
                turn: Quat::facing(-moon, Vec3::Y),
                scale: Vec3::new(radius, radius, radius),
                glow: if optic == Optic::Eye { 2.0 } else { 0.48 },
                casts: false,
                ..Body::default()
            });
        }
        let forward = eye.turn.forward();
        let limit = optic.limit(night);
        let slope = tan(eye.field_of_view / 2.0);
        let edge = cos(optic.field() * 0.51);
        let up = eye.turn.up();
        let right = eye.turn.right();
        self.candidates(optic, forward, limit + 0.75, |star| {
            let depth = star.dir.dot(forward);
            if depth <= 0.0
                || (optic != Optic::Eye && depth < edge)
                || star.dir.dot(up).abs() > depth * (slope * 1.01)
                // No canvas size here. Allow for 32:9 screens and a border for stars at the edge.
                || star.dir.dot(right).abs() > depth * (slope * 1.01 * 3.6)
            {
                return;
            }
            // Set the width in fractions of the picture height. More flux changes brightness first.
            let flux = powf(10.0, 0.4 * (limit - star.magnitude));
            let stops = (limit - star.magnitude).clamp(0.0, 6.0);
            let diameter = (2.5 + 0.26 * stops) / 1050.0;
            let fade = ((flux - 0.5) / 1.7).clamp(0.0, 1.0);
            let visible = fade * fade * (3.0 - 2.0 * fade);
            scene.puffs.push(Puff {
                kind: PuffKind::Point,
                at: star.dir * 80.0,
                size: diameter * 80.0 * depth * slope,
                color: star.color,
                glow: visible * (0.25 * powf(flux, 0.66)).min(4.0),
                ..Puff::default()
            });
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use das_math::atan2;
    use das_render::{Eye, MeshId};
    use telescope_shared::sky::pointing;

    #[test]
    fn indexed_views_match_a_full_scan_of_the_sky() {
        let mut catalogue = Catalogue::default();
        catalogue.load(&mut Models::finished(&mut |_| MeshId::made(0)));
        let night = observation();
        let moon = Quat::facing(to_world(BODIES[0].0), Vec3::Y);
        let key = |at: Vec3| at.to_array().map(f32::to_bits);
        for tube in [
            moon,
            pointing(213.0 * DEG, 17.0 * DEG),
            pointing(359.98 * DEG, 89.95 * DEG),
            pointing(0.02 * DEG, 40.0 * DEG),
            pointing(90.0 * DEG, -4.0 * DEG),
        ] {
            for optic in [Optic::Eye, Optic::Finder, Optic::Plossl] {
                let turn = optic.turn(tube);
                let mut scene = Scene::empty(Eye { at: Vec3::ZERO.wide(), turn, field_of_view: optic.fov() });
                catalogue.draw(&mut scene, optic);
                let mut actual: Vec<_> = scene.puffs.iter().map(|p| key(p.at)).collect();

                // Scan every direction, including the border for points straddling the edge.
                let mut expected = Vec::new();
                let faintest = optic.limit(&night) + 0.75;
                for star in &catalogue.stars {
                    if star.magnitude >= faintest {
                        continue;
                    }
                    let local = turn.inverse().turn(star.dir);
                    let visible = if optic == Optic::Eye {
                        let height = -local.z * tan(optic.fov() / 2.0) * 1.01;
                        local.y.abs() <= height && local.x.abs() <= 3.6 * height
                    } else {
                        -local.z >= cos(0.51 * optic.field())
                    };
                    if visible {
                        expected.push(key(star.dir * 80.0));
                    }
                }
                actual.sort_unstable();
                expected.sort_unstable();
                assert_eq!(actual, expected, "{optic:?} at {tube:?}");
            }
        }
    }

    #[test]
    fn local_tiles_cover_the_whole_finder_while_approaching_the_moon() {
        let mut catalogue = Catalogue::default();
        catalogue.load(&mut Models::finished(&mut |_| MeshId::made(0)));
        let moon = to_world(BODIES[0].0);
        let axis = Quat::facing(moon, Vec3::Y);
        let mut around = [0; 16];
        for star in &catalogue.stars {
            let d = star.dir.distance(moon);
            if star.magnitude > 8.5 && d > 5. * DEG && d < 6. * DEG {
                let v = axis.inverse().turn(star.dir);
                let angle = atan2(v.y, v.x) / DEG;
                around[((angle + 180.) / 22.5) as usize % 16] += 1;
            }
        }
        assert!(around.iter().all(|&n| n > 5), "empty faint-star sector {around:?}");
        for optic in [Optic::Finder, Optic::Plossl] {
            let mut scene = Scene::empty(Eye {
                turn: optic.turn(axis),
                field_of_view: optic.fov(),
                at: Vec3::ZERO.wide(),
            });
            catalogue.draw(&mut scene, optic);
            assert!(!scene.puffs.is_empty());
            for p in scene.puffs {
                assert_eq!(p.kind, PuffKind::Point);
                let depth = p.at.dot(moon);
                let width = p.size * 1050. / (depth * tan(optic.fov() / 2.));
                assert!((2.49..4.07).contains(&width));
                assert!(p.at.direction().unwrap().distance(moon) >= moon_radius() - 0.0001);
            }
        }
    }
}
