//! J2000 catalogue. Only the camera and the visible stars move each frame.
use das_client::Models;
use das_math::{Quat, Vec3, acos, cos, exp, powf, sin_cos, tan};
use das_render::{Body, Eye, Pack, Puff, PuffKind, Scene, named};
use std::collections::BTreeMap;
use std::f32::consts::TAU;
use telescope_shared::sky::{AXES, DEG, Optic, SkyState, equatorial};

#[derive(Clone, Copy)]
struct Star {
    eq: Vec3,
    magnitude: f32,
    bv: f32,
}

#[derive(Default)]
struct Cell {
    bright: Vec<usize>,
    axis: usize,
    // Faint stars stay packed in wasm memory, brightest first within each cell.
    faint: &'static [[u8; 4]],
}

#[derive(Default)]
pub struct Catalogue {
    epoch_light: f32,
    bright: Vec<Star>,
    cells: BTreeMap<[i32; 3], Cell>,
    lines: Vec<[Vec3; 2]>,
    yard: Pack,
    moon: Pack,
    sky: Pack,
    deep: Pack,
    atlas: Vec<Deep>,
    gaia: Vec<GaiaField>,
}

fn cell(coordinate: f32) -> i32 {
    (coordinate * 50.).floor() as i32
}

impl Cell {
    fn stars(&self, key: [i32; 3], faintest: f32) -> impl Iterator<Item = Star> {
        // sky_assets.cjs stores two 12-bit offsets. Recover the third coordinate
        // on the signed hemisphere furthest from its equator.
        let k = self.axis;
        let i = (k + 1) % 3;
        let j = (k + 2) % 3;
        let sign = if key[k] < 0 { -1. } else { 1. };
        let coordinate =
            move |axis: usize, bits: u32| (key[axis] as f32 + ((bits & 4095) as f32 + 0.5) / 4096.) / 50.;
        self.faint.iter().map(|&b| u32::from_le_bytes(b)).map_while(move |bits| {
            let magnitude = 8. + (bits >> 27) as f32 * (4.2 / 31.);
            if magnitude >= faintest {
                return None;
            }
            let mut p = [0.; 3];
            p[i] = coordinate(i, bits >> 12);
            p[j] = coordinate(j, bits);
            p[k] = sign * (1. - p[i] * p[i] - p[j] * p[j]).sqrt();
            let bv = ((bits >> 24) & 7) as f32 * (3. / 7.) - 0.5;
            Some(Star { eq: Vec3::new(p[0], p[1], p[2]), magnitude, bv })
        })
    }
}

// Orthographic offsets keep the positional precision even at the pole.
// Only decode rows in overlapping fields, stopping at the live limit.
struct GaiaField {
    centre: Vec3,
    east: Vec3,
    north: Vec3,
    radius: f32,
    rows: &'static [[u8; 6]],
}

impl GaiaField {
    fn load() -> Vec<Self> {
        let mut fields = Vec::new();
        let mut bytes = &include_bytes!("../data/gaia_fields.bin")[..];
        while let Some((header, rest)) = bytes.split_first_chunk::<16>() {
            let [ra, dec, radius, count] = *header.as_chunks::<4>().0.first_chunk::<4>().unwrap();
            let centre = equatorial(f32::from_le_bytes(ra) * DEG, f32::from_le_bytes(dec) * DEG);
            let east = Vec3::Z.cross(centre).direction().unwrap();
            let (rows, tail) = rest.split_at(u32::from_le_bytes(count) as usize * 6);
            fields.push(Self {
                centre,
                east,
                north: centre.cross(east),
                radius: f32::from_le_bytes(radius) * DEG,
                rows: rows.as_chunks().0,
            });
            bytes = tail;
        }
        fields
    }

    fn stars(&self, faintest: f32) -> impl Iterator<Item = Star> {
        self.rows.iter().map_while(move |&[a, b, c, d, e, f]| {
            let photometry = u16::from_le_bytes([e, f]);
            let magnitude = 8. + f32::from(photometry >> 7) / 50.;
            if magnitude >= faintest {
                return None;
            }
            let x = f32::from(i16::from_le_bytes([a, b])) * 1e-6;
            let y = f32::from(i16::from_le_bytes([c, d])) * 1e-6;
            let eq = self.centre * (1. - x * x - y * y).sqrt() + self.east * x + self.north * y;
            let bv = (f32::from(photometry & 127) * 8. + 3.5) / 300. - 0.5;
            Some(Star { eq, magnitude, bv })
        })
    }
}

// The bright catalogue blends the Trapezium into two stars. The reference
// pairs.ts gives separations in arcseconds and position angles east of north.
fn trapezium() -> [Star; 6] {
    let a = equatorial(83.815_92 * DEG, -5.387_306 * DEG);
    let east = Vec3::Z.cross(a).direction().unwrap();
    let north = a.cross(east);
    let offset = |seconds: f32, angle: f32| {
        let (s, c) = das_math::sin_cos(angle * DEG);
        (east * s + north * c) * (seconds * DEG / 3600.)
    };
    let c = a + offset(12.8, 132.);
    [
        (a, 6.55, 0.),
        (a + offset(8.8, 32.), 7.49, 0.04),
        (c, 5.06, -0.1),
        (a + offset(21.4, 97.), 6.38, 0.),
        (a + offset(4.5, 350.), 11.1, 0.9),
        (c + offset(4.6, 121.), 11.5, 0.1),
    ]
    .map(|(eq, magnitude, bv)| Star { eq, magnitude, bv })
}

struct Deep {
    name: &'static str,
    eq: Vec3,
    half: f32,
    peak: f32,
    line: bool,
    resolved: &'static [f32],
}

impl Deep {
    fn new(
        name: &'static str,
        ra: f32,
        dec: f32,
        half: f32,
        sb: f32,
        line: bool,
        resolved: &'static [f32],
    ) -> Self {
        Self {
            name,
            eq: equatorial(ra * DEG, dec * DEG),
            half: half * DEG / 60.,
            peak: powf(10., 0.4 * (21.9 - sb)),
            line,
            resolved,
        }
    }

    // The atlas tabulates how much cluster light individual Gaia points
    // account for, for each integer limiting magnitude starting at eight.
    fn diffuse(&self, limit: f32) -> f32 {
        if self.resolved.is_empty() {
            return self.peak;
        }
        let at = (limit - 8.).clamp(0., (self.resolved.len() - 1) as f32);
        let a = self.resolved[at.floor() as usize];
        let b = self.resolved[at.ceil() as usize];
        self.peak * (1. - a - (b - a) * at.fract())
    }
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

// The angular sizes are independent of screen resolution. This is the design
// height used for point spread and for deciding when a disc is resolvable.
const HEIGHT: f32 = 1050.;
const STAR_DISTANCE: f32 = 115.;
const BODY_DISTANCE: f32 = 122.;
const SATELLITE_DISTANCE: f32 = BODY_DISTANCE + 1.;
const DEEP_DISTANCE: f32 = 128.;
const DOME_RADIUS: f32 = 135.;
// At 1600 m the largest refraction is < 0.6 degrees. Include rounding of
// catalogue coordinates and the dot product at the field stop as well.
const MARGIN: f32 = 0.012;

struct Field {
    optic: Optic,
    forward: Vec3,
    right: Vec3,
    up: Vec3,
    slope: f32,
    edge: f32,
    defocus_arcsec: f32,
}

impl Field {
    fn new(eye: Eye, optic: Optic, defocus_arcsec: f32) -> Self {
        Self {
            optic,
            forward: eye.turn.forward(),
            right: eye.turn.right(),
            up: eye.turn.up(),
            slope: tan(eye.field_of_view * 0.5),
            edge: cos(optic.field() * 0.51),
            defocus_arcsec: defocus_arcsec.max(0.),
        }
    }

    // A conservative test in catalogue space saves refracting the entire field.
    fn equatorial(&self, sky: &SkyState) -> Self {
        Self {
            forward: sky.to_equatorial(self.forward),
            up: sky.to_equatorial(self.up),
            right: sky.to_equatorial(self.right),
            edge: cos(self.optic.field() * 0.51 + MARGIN),
            ..*self
        }
    }

    fn contains(&self, dir: Vec3, margin: f32) -> bool {
        let depth = dir.dot(self.forward);
        if self.optic != Optic::Eye {
            return depth >= self.edge;
        }
        let height = (depth + margin) * self.slope * 1.01;
        // Include 32:9 screens and a border for points straddling the edge.
        depth + margin > 0.
            && dir.dot(self.up).abs() <= height + margin
            && dir.dot(self.right).abs() <= height * 3.6 + margin
    }

    fn point(&self, at: Vec3, bv: f32, stops: f32) -> Puff {
        let flux = powf(10., 0.4 * stops);
        let fade = ((flux - 0.5) / 1.7).clamp(0., 1.);
        let visible = fade * fade * (3. - 2. * fade);
        // Point's half-maximum width is only 0.316 of the sprite diameter.
        // Roll off the core gradually so Vega still outranks Polaris.
        let (mut diameter, mut peak) = if self.optic == Optic::Eye {
            let intensity = 0.33 * powf(flux, 0.89);
            (2.65 + 0.39 * stops.clamp(0., 6.), intensity / (1. + intensity / 38.))
        } else {
            (2.5 + 0.26 * stops.clamp(0., 6.), (0.25 * powf(flux, 0.66)).min(5.))
        };
        if self.optic.is_eyepiece() && self.defocus_arcsec > 1.5 {
            let blur_rad = (self.defocus_arcsec / 3600.) * DEG;
            let blur_px = (blur_rad / (2. * self.slope)) * HEIGHT;
            // Measure the spread in units of the sharp disc. Keep the
            // peak visible even once the sprite reaches its size cap.
            let blur = (blur_px / diameter).min(8.);
            diameter = diameter.hypot(blur_px).min(56.);
            peak /= 1. + 0.35 * powf(blur, 1.5);
        }
        let tint = color(bv);
        // The brightest cores approach white after tone mapping. Retain the
        // catalogue colour in their shoulders.
        let tint = if self.optic == Optic::Eye {
            tint.blend(tint.each_times(tint), (stops / 6.).clamp(0., 1.))
        } else {
            tint
        };
        Puff {
            kind: PuffKind::Point,
            at,
            size: diameter * at.dot(self.forward) * self.slope / HEIGHT,
            color: tint,
            glow: visible * peak,
            ..Puff::default()
        }
    }
}

fn extinction(height: f32) -> f32 {
    let air = 1. / (height + 0.05 * exp(-11. * height));
    0.17 * (air.min(20.) - 1.)
}

impl Catalogue {
    pub fn load(&mut self, models: &mut Models) {
        self.epoch_light = SkyState::epoch().night.total;
        self.yard = models.pack("yard");
        self.moon = models.pack("moon");
        self.moon.ask("moon");
        self.deep = models.pack("deep");
        self.deep.ask_all();
        self.atlas = Vec::from(include!("../data/deep_atlas.rs"));
        self.gaia = GaiaField::load();
        self.sky = models.pack("sky");
        for name in ["milkyway", "jupiter", "saturn", "rings", "mars"] {
            self.sky.ask(name);
        }
        self.lines = include_bytes!("../data/lines.bin")
            .as_chunks::<16>()
            .0
            .iter()
            .map(|row| {
                let [a, b, c, d] = row.as_chunks::<4>().0.first_chunk::<4>().unwrap().map(f32::from_le_bytes);
                [equatorial(a * DEG, b * DEG), equatorial(c * DEG, d * DEG)]
            })
            .collect();
        self.bright.clear();
        self.cells.clear();
        let mut bytes = &include_bytes!("../data/sky_tiles.bin")[..];
        while let Some((&[x, y, z, axis, lo, hi], rest)) = bytes.split_first_chunk::<6>() {
            let (rows, tail) = rest.split_at(usize::from(u16::from_le_bytes([lo, hi])) * 4);
            let key = [x, y, z].map(|v| i32::from(v as i8));
            self.cells
                .insert(key, Cell { axis: usize::from(axis), faint: rows.as_chunks().0, ..Cell::default() });
            bytes = tail;
        }
        for &[a, b, c, d, e, f, g, h] in include_bytes!("../data/stars.bin").as_chunks::<8>().0 {
            let a = u32::from_le_bytes([a, b, c, d]);
            let b = u32::from_le_bytes([e, f, g, h]);
            let ra = (a >> 10) as f32 / 4194304. * 360.;
            let dec = (b >> 10) as f32 / 4194304. * 180. - 90.;
            self.bright.push(Star {
                eq: equatorial(ra * DEG, dec * DEG),
                magnitude: (a & 1023) as f32 / 50. - 2.,
                bv: (b & 1023) as f32 / 300. - 0.5,
            });
        }
        self.bright.sort_by(|a, b| a.magnitude.total_cmp(&b.magnitude));
        for (i, star) in self.bright.iter().enumerate() {
            self.cells.entry(star.eq.to_array().map(cell)).or_default().bright.push(i);
        }
    }

    fn candidates(&self, field: &Field, faintest: f32, mut visit: impl FnMut(Star)) {
        if field.optic == Optic::Eye {
            self.bright.iter().copied().take_while(|s| s.magnitude < faintest).for_each(visit);
            return;
        }
        let radius = field.optic.field() * 0.51 + MARGIN;
        let mut nearby = Vec::new();
        let members = trapezium();
        let resolved = field.optic.is_eyepiece();
        let orion = resolved && field.forward.distance(members[0].eq) < radius + DEG / 60.;
        if orion {
            members.iter().copied().filter(|s| s.magnitude < faintest).for_each(&mut visit);
        }
        let mut visit = |star: Star| {
            if !orion || !members.iter().any(|s| s.eq.distance(star.eq) < 2. * DEG / 3600.) {
                visit(star);
            }
        };
        if resolved {
            for patch in &self.gaia {
                if patch.centre.distance(field.forward) < radius + patch.radius {
                    nearby.push(patch);
                    patch.stars(faintest).for_each(&mut visit);
                }
            }
        }
        let range = |v| cell(v - radius)..=cell(v + radius);
        let z = range(field.forward.z);
        for x in range(field.forward.x) {
            for y in range(field.forward.y) {
                let row = [x, y, *z.start()]..=[x, y, *z.end()];
                for (&key, group) in self.cells.range(row) {
                    let bright = group.bright.iter().map(|&i| self.bright[i]);
                    bright.take_while(|s| s.magnitude < faintest).for_each(&mut visit);
                    // Gaia replaces Tycho inside the survey footprint.
                    group
                        .stars(key, faintest)
                        .filter(|s| !nearby.iter().any(|g| g.centre.distance(s.eq) < g.radius))
                        .for_each(&mut visit);
                }
            }
        }
    }

    #[cfg(test)]
    pub fn draw(&self, scene: &mut Scene, optic: Optic) {
        self.draw_at(scene, optic, &SkyState::epoch(), false, 0.);
    }

    /// Use the server's night clock and eye adaptation for all views. The chart
    /// toggle only overlays the reference figures, leaving star selection alone.
    #[cfg(test)]
    pub fn draw_at(
        &self,
        scene: &mut Scene,
        optic: Optic,
        sky: &SkyState,
        show_constellations: bool,
        defocus_arcsec: f32,
    ) {
        self.draw_full(scene, optic, sky, show_constellations, defocus_arcsec, None);
    }

    /// Full sky draw including optional Bahtinov 3-spike diffraction rendering on bright stars.
    pub fn draw_full(
        &self,
        scene: &mut Scene,
        optic: Optic,
        sky: &SkyState,
        show_constellations: bool,
        defocus_arcsec: f32,
        bahtinov_error_mm: Option<f32>,
    ) {
        if self.bright.is_empty() {
            return;
        }
        let field = Field::new(scene.eye, optic, defocus_arcsec);
        let eq = field.equatorial(sky);
        let limit = optic.limit(&sky.night);
        let limb = cos(sky.radius(0));
        let wash = (sky.night.moonlight * 2.).min(1.) * 2.2;
        self.beacon(scene, &field);
        self.background(scene, sky, optic);
        self.deep_sky(scene, sky, &field, limit);
        self.bodies(scene, sky, &field, limit);
        self.candidates(&eq, limit + 0.75, |star| {
            if !eq.contains(star.eq, MARGIN) {
                return;
            }
            let dir = sky.to_world(star.eq);
            let dot = dir.dot(sky.moon);
            if dir.y <= 0. || dot > limb || !field.contains(dir, 0.) {
                return;
            }
            let glare = if wash > 0. { wash * exp(-4. * acos(dot.clamp(-1., 1.))) } else { 0. };
            let stops = limit - star.magnitude - extinction(dir.y) - glare;
            if stops > -0.75 {
                let star_pos = dir * STAR_DISTANCE;
                let mut point = field.point(star_pos, star.bv, stops);
                // Lift secondary stars without changing size or limiting magnitude.
                if optic == Optic::Eye {
                    let taper = ((star.magnitude - 2.).min(5.5 - star.magnitude) * 2.).clamp(0., 1.);
                    point.glow *= 1. + 0.22 * taper;
                }
                scene.puffs.push(point);
                if let Some(error_mm) = bahtinov_error_mm
                    && optic.is_eyepiece()
                    && star.magnitude < 3.0
                {
                    bahtinov_spikes(scene, &field, dir, star_pos, star.magnitude, star.bv, error_mm);
                }
            }
        });
        if show_constellations {
            self.figures(scene, sky, &field);
        }
    }

    fn beacon(&self, scene: &mut Scene, field: &Field) {
        let Some(mesh) = self.yard.mesh("horizon", 0.) else { return };
        let Some(horizon) = scene.bodies.iter_mut().find(|body| body.mesh == mesh) else { return };
        // Only the two mast lamps emit in the horizon batch. Keep their
        // physical lenses below the exposure that washes red out to amber.
        horizon.glow = 0.065;
        // yard_models.py scales the reference mast to one eighth. Project
        // from the actual eye, including the offset of the optical axis.
        let tip = Vec3::new(-250., 62., 560.) * 0.125 - scene.eye.at.narrow();
        let dir = tip.direction_or(Vec3::Y);
        if !field.contains(dir, 0.) {
            return;
        }
        let pulse = 0.5 + 0.5 * cos((scene.seconds % 2.) as f32 * TAU / 2.);
        scene.puffs.push(Puff {
            kind: PuffKind::Point,
            // Just clear the 128 mm lens radius without shifting its bearing.
            at: tip - dir * 0.18,
            size: 0.26,
            soft: 0.01,
            color: Vec3::new(1., 0.05, 0.03),
            glow: 0.5 + 0.55 * pulse * pulse,
            ..Puff::default()
        });
    }

    fn background(&self, scene: &mut Scene, sky: &SkyState, optic: Optic) {
        // Preserve the yard's epoch lighting scale, compress brighter twilight without washing out.
        scene.sky.strength *= powf((sky.night.total / self.epoch_light).clamp(0.15, 14.0), 0.42);
        let darkness = ((sky.night.sqm - 19.35) / 1.65).clamp(0., 1.) * sky.adapt;
        if darkness > 0.
            && let Some(mesh) = self.sky.mesh("milkyway", 0.)
        {
            let [x, y, z] = sky.axes;
            scene.bodies.push(Body {
                id: named("milky way", 0),
                mesh,
                turn: Quat::from_axes(x, y, z),
                scale: Vec3::new(DOME_RADIUS, DOME_RADIUS, DOME_RADIUS),
                // The clear pass adds emission over the yard's horizon gradient.
                clear: 1.,
                casts: false,
                tint: Vec3::new(0.9, 0.95, 1.),
                glow: darkness * if optic == Optic::Eye { 0.155 } else { 0.034 },
                ..Body::default()
            });
        }
    }

    fn deep_sky(&self, scene: &mut Scene, sky: &SkyState, field: &Field, limit: f32) {
        // As in the reference light.ts, compress sky brightness for the
        // adapted eye, then express map peaks relative to a 21.9 SQM sky.
        let background = 34.08 * exp(20.7233 - 0.92104 * sky.night.sqm);
        let seen = 0.0029 * powf(background / 130., 0.42);
        let gain = seen / (1. + seen / 0.3) * (65. / background);
        let (view, depth) = if field.optic == Optic::Eye {
            (0.3 + 0.7 * sky.adapt, 0.2)
        } else {
            let aperture = field.optic.aperture_mm();
            let pupil = aperture / field.optic.power();
            let brightness = 1.25 * powf(pupil.min(7.) / 5., 1.35) * (5. / pupil).sqrt().max(1.);
            let depth = (0.25 + (aperture - 80.) / 500. - 0.4 * (1. - sky.adapt)).clamp(0., 1.);
            (brightness * (0.35 + 0.65 * sky.adapt), depth)
        };
        let gain = gain * view * (0.75 + 0.55 * depth);
        for object in &self.atlas {
            let dir = sky.to_world(object.eq);
            if dir.y <= 0. {
                continue;
            }
            // Include partial discs, e.g. when looking along Andromeda's arms.
            let inside = if field.optic == Optic::Eye {
                field.contains(dir, object.half)
            } else {
                dir.dot(field.forward) >= cos(field.optic.field() * 0.5 + object.half)
            };
            if !inside {
                continue;
            }
            let Some(mesh) = self.deep.mesh(object.name, 0.) else { continue };
            let air = exp(-0.14 * (1. / (dir.y + 0.06) - 1.).max(0.));
            let glow = object.diffuse(limit) * gain * air;
            let radius = DEEP_DISTANCE * tan(object.half);
            let neutral = Vec3::new(0.92, 0.98, 1.);
            let tint = if object.line {
                neutral.blend(Vec3::new(0.78, 1., 0.92), (glow * 4.).min(0.45))
            } else {
                neutral
            };
            scene.bodies.push(Body {
                id: named(object.name, 0),
                mesh,
                at: dir * DEEP_DISTANCE,
                turn: Quat::facing(dir, sky.axes[2]),
                scale: Vec3::new(radius, radius, radius),
                clear: 1.,
                casts: false,
                glow,
                tint,
                ..Body::default()
            });
        }
    }

    fn bodies(&self, scene: &mut Scene, sky: &SkyState, field: &Field, limit: f32) {
        if sky.moon.y > -sky.radius(0)
            && let Some(mesh) = self.moon.mesh("moon", 0.)
        {
            let r = BODY_DISTANCE * tan(sky.radius(0));
            // The lunar map was baked with the yard zenith up at the epoch.
            let [x, y, z] = sky.axes;
            let up = x * AXES[0].y + y * AXES[1].y + z * AXES[2].y;
            let gain = if field.optic == Optic::Eye { 2. } else { 0.48 };
            scene.bodies.push(Body {
                id: named("lunar disc", 0),
                mesh,
                at: sky.moon * BODY_DISTANCE,
                turn: Quat::facing(-sky.moon, up),
                scale: Vec3::new(r, r, r),
                glow: gain * (0.85 + sky.night.moonlight * 3.),
                casts: false,
                ..Body::default()
            });
        }
        for (i, bv) in [0.9, 0.65, 1.45, 0.85, 1., 0.1, 0.].into_iter().enumerate() {
            let index = i + 1;
            let (dir, mag) = sky.body(index);
            if dir.y <= 0. || !field.contains(dir, 0.) || dir.dot(sky.moon) > cos(sky.radius(0)) {
                continue;
            }
            let stops = limit - mag - extinction(dir.y);
            if stops <= -0.75 {
                continue;
            }
            let radius = tan(sky.radius(index));
            let pixels = radius * HEIGHT / field.slope;
            if field.optic != Optic::Eye && pixels >= 1.25 {
                let name = ["mars", "jupiter", "saturn"][index - 3];
                if let Some(mesh) = self.sky.mesh(name, 0.) {
                    let r = radius * BODY_DISTANCE;
                    let disc = Body {
                        id: named(name, 0),
                        mesh,
                        at: dir * BODY_DISTANCE,
                        turn: Quat::facing(-dir, sky.axes[2]),
                        scale: Vec3::new(r, r, r),
                        glow: 2.2 * powf(10., -0.4 * extinction(dir.y)),
                        casts: false,
                        ..Body::default()
                    };
                    if index == 5
                        && let Some(mesh) = self.sky.mesh("rings", 0.)
                    {
                        scene.bodies.push(Body {
                            id: named("rings", 0),
                            mesh,
                            glow: disc.glow * 2.,
                            ..disc.clone()
                        });
                    }
                    scene.bodies.push(disc);
                    continue;
                }
            }
            scene.puffs.push(field.point(dir * BODY_DISTANCE, bv, stops));
        }
        if field.optic != Optic::Eye {
            // At this epoch Ganymede is behind Jupiter. Let the resolved
            // disc mask it until it emerges, including at the field edge.
            for (dir, mag) in sky.galilean() {
                let stops = limit - mag - extinction(dir.y);
                if dir.y > 0. && field.contains(dir, 0.) && stops > -0.75 {
                    scene.puffs.push(field.point(dir * SATELLITE_DISTANCE, 0.7, stops));
                }
            }
        }
    }

    fn figures(&self, scene: &mut Scene, sky: &SkyState, field: &Field) {
        for &[a, b] in &self.lines {
            let (mut a, mut b) = (sky.to_world(a), sky.to_world(b));
            if a.y <= 0. && b.y <= 0. {
                continue;
            }
            if a.y < 0. {
                a = a.blend(b, -a.y / (b.y - a.y));
            }
            if b.y < 0. {
                b = b.blend(a, -b.y / (a.y - b.y));
            }
            // Project the chord tangent to the star sphere. Even the
            // middle of a long or horizon-clipped line stays behind the hills.
            let a = a.direction_or(b);
            let b = b.direction_or(a);
            let scale = STAR_DISTANCE / ((a + b) * 0.5).length();
            let gap = (0.012 / a.distance(b)).min(0.3);
            let at = (a + b) * (0.5 * scale);
            let depth = at.dot(field.forward);
            if depth <= 0. {
                continue;
            }
            scene.puffs.push(Puff {
                kind: PuffKind::Spark,
                at,
                way: (b - a) * (scale * (1. - 2. * gap)),
                size: depth * field.slope * 2.2 / HEIGHT,
                color: Vec3::new(0.32, 0.56, 1.),
                glow: 0.19,
                ..Puff::default()
            });
        }
    }
}

/// Emit 3 crisp Bahtinov diffraction spikes on bright stars: two fixed X-spikes at ±20°
/// plus a central horizontal spike that slides off-center proportionally to `error_mm`.
fn bahtinov_spikes(
    scene: &mut Scene,
    field: &Field,
    dir: Vec3,
    star_pos: Vec3,
    magnitude: f32,
    bv: f32,
    error_mm: f32,
) {
    let depth = star_pos.dot(field.forward);
    if depth <= 0.0 {
        return;
    }
    let right = (field.right - dir * field.right.dot(dir)).direction_or(field.right);
    let up = right.cross(dir).direction_or(field.up);
    let px = depth * field.slope / HEIGHT;
    let brightness = ((3.0 - magnitude) / 3.0).clamp(0.15, 1.0);
    let half_len_px = 42.0 + 78.0 * brightness;
    let len = 2.0 * half_len_px * px;
    let width = (1.8 + 1.0 * brightness) * px;
    let white = Vec3::new(1., 1., 1.);
    let tint = color(bv).blend(white, 0.2);
    let (s20, c20) = sin_cos(20.0 * DEG);

    for sign in [1.0_f32, -1.0] {
        let axis = right * c20 + up * (sign * s20);
        scene.puffs.push(Puff {
            kind: PuffKind::Spark,
            at: star_pos,
            way: axis * len,
            size: width,
            color: tint,
            alpha: 0.72,
            glow: 0.45 + 0.85 * brightness,
            ..Puff::default()
        });
    }

    let shift_px = (error_mm * 14.0).clamp(-half_len_px * 0.75, half_len_px * 0.75);
    scene.puffs.push(Puff {
        kind: PuffKind::Spark,
        at: star_pos + up * (shift_px * px),
        way: right * (len * 1.08),
        size: width * 1.1,
        color: tint.blend(white, 0.25),
        alpha: 0.85,
        glow: 0.60 + 1.0 * brightness,
        ..Puff::default()
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use das_math::atan2;
    use das_render::{MeshId, NoCard};
    use std::io::Read;
    use telescope_shared::sky::{BODIES, moon_radius, pointing};

    fn load() -> Catalogue {
        let mut catalogue = Catalogue::default();
        catalogue.load(&mut Models::finished(&mut |_| MeshId::made(0)));
        catalogue
    }

    fn view(tube: Quat, optic: Optic) -> Scene {
        Scene::empty(Eye { at: Vec3::ZERO.wide(), turn: optic.turn(tube), field_of_view: optic.fov() })
    }

    fn all(catalogue: &Catalogue) -> impl Iterator<Item = Star> {
        catalogue
            .bright
            .iter()
            .copied()
            .chain(catalogue.cells.iter().flat_map(|(&key, cell)| cell.stars(key, f32::INFINITY)))
    }

    #[test]
    fn indexed_views_match_a_full_scan_of_the_sky() {
        let catalogue = load();
        let key = |at: Vec3| at.to_array().map(f32::to_bits);
        let members = trapezium();
        let blended = |eq: Vec3| members.iter().any(|s| s.eq.distance(eq) < 2. * DEG / 3600.);
        // Build the combined catalogue independently of the camera and field index.
        // Each entry is available to both views, only the eyepieces, or only wide views.
        let base = all(&catalogue).enumerate().map(|(i, s)| {
            let covered = i >= catalogue.bright.len()
                && catalogue.gaia.iter().any(|g| g.centre.distance(s.eq) < g.radius);
            (s, (covered || blended(s.eq)).then_some(false))
        });
        let gaia = catalogue
            .gaia
            .iter()
            .flat_map(|g| g.stars(f32::INFINITY))
            .filter(|s| !blended(s.eq))
            .chain(members)
            .map(|s| (s, Some(true)));
        let combined: Vec<_> = base.chain(gaia).collect();
        for hours in [0., 1., 6.] {
            let sky = SkyState::at(hours * 3600., 0., 1.);
            // Refract every star first, without cell bounds or an equatorial
            // field cut. Keep only stars that clear the horizon and lunar disc.
            let limb = cos(sky.radius(0));
            let wash = (sky.night.moonlight * 2.).min(1.) * 2.2;
            let mut visible = Vec::new();
            for &(star, scope) in &combined {
                let dir = sky.to_world(star.eq);
                let dot = dir.dot(sky.moon);
                if dir.y > 0. && dot <= limb {
                    visible.push((
                        dir,
                        star.magnitude,
                        extinction(dir.y),
                        wash * exp(-4. * acos(dot.clamp(-1., 1.))),
                        STAR_DISTANCE,
                        scope,
                    ));
                }
            }
            // No meshes have arrived in this test. Planets must fall back to points.
            for index in 1..BODIES.len() {
                let (dir, mag) = sky.body(index);
                if dir.y > 0. && dir.dot(sky.moon) <= limb {
                    visible.push((dir, mag, extinction(dir.y), 0., BODY_DISTANCE, None));
                }
            }
            for (dir, mag) in sky.galilean() {
                if dir.y > 0. {
                    visible.push((dir, mag, extinction(dir.y), 0., SATELLITE_DISTANCE, None));
                }
            }
            for tube in [
                Quat::facing(sky.to_world(members[0].eq), Vec3::Y),
                Quat::facing(sky.body(4).0, Vec3::Y),
                Quat::facing(sky.moon, Vec3::Y),
                pointing(213.0 * DEG, 17.0 * DEG),
                pointing(359.98 * DEG, 89.95 * DEG),
                pointing(0.02 * DEG, 40.0 * DEG),
                pointing(90.0 * DEG, -4.0 * DEG),
                pointing(315. * DEG, 0.1 * DEG),
            ] {
                for optic in [Optic::Eye, Optic::Finder, Optic::Plossl, Optic::Plossl9] {
                    let mut scene = view(tube, optic);
                    catalogue.draw_at(&mut scene, optic, &sky, false, 0.);
                    let mut actual: Vec<_> = scene.puffs.iter().map(|p| key(p.at)).collect();
                    let mut expected = Vec::new();
                    let turn = scene.eye.turn;
                    let limit = optic.limit(&sky.night);
                    let slope = tan(optic.fov() / 2.) * 1.01;
                    let edge = cos(0.51 * optic.field());
                    let resolved = matches!(optic, Optic::Plossl | Optic::Plossl9);
                    for &(dir, mag, air, glare, distance, scope) in &visible {
                        if scope.is_some_and(|only| only != resolved) {
                            continue;
                        }
                        if optic == Optic::Eye && distance == SATELLITE_DISTANCE {
                            continue;
                        }
                        if limit - mag - air - glare <= -0.75 {
                            continue;
                        }
                        let depth = turn.forward().dot(dir);
                        let inside = if optic == Optic::Eye {
                            let height = depth * slope;
                            dir.dot(turn.up()).abs() <= height && dir.dot(turn.right()).abs() <= 3.6 * height
                        } else {
                            depth >= edge
                        };
                        if inside {
                            expected.push(key(dir * distance));
                        }
                    }
                    actual.sort_unstable();
                    expected.sort_unstable();
                    assert_eq!(actual, expected, "{optic:?} at {tube:?} after {hours}h");
                }
            }
        }
    }

    #[test]
    fn the_beacon_tracks_the_physical_tip_from_every_optic() {
        let catalogue = load();
        let mut bytes = Vec::new();
        flate2::read::GzDecoder::new(&include_bytes!("../assets/yard.pack")[..])
            .read_to_end(&mut bytes)
            .unwrap();
        catalogue.yard.ask("horizon");
        catalogue.yard.more(&bytes).unwrap();
        let mut card = NoCard::default();
        while catalogue.yard.take_one(&mut card).unwrap() {}
        let mesh = catalogue.yard.mesh("horizon", 0.).unwrap();
        let tip = Vec3::new(-31.25, 7.75, 70.);
        for optic in [Optic::Eye, Optic::Finder, Optic::Plossl] {
            let eye = if optic == Optic::Eye { Vec3::new(4., 1.65, 0.) } else { telescope_shared::BEARING };
            let ray = (tip - eye).direction().unwrap();
            let mut scene = view(Quat::facing(ray, Vec3::Y), optic);
            scene.eye.at = eye.wide();
            scene.bodies.push(Body { mesh, ..Body::default() });
            let field = Field::new(scene.eye, optic, 0.);
            for seconds in [0., 1.] {
                scene.seconds = seconds;
                catalogue.beacon(&mut scene, &field);
            }
            let [bright, dim] = scene.puffs.as_slice() else { panic!("expected one beacon per frame") };
            assert!(bright.glow > dim.glow && dim.glow > 0.);
            assert_eq!(bright.color, Vec3::new(1., 0.05, 0.03));
            assert_eq!(bright.kind, PuffKind::Point);
            assert!(bright.at.direction().unwrap().distance(ray) < 1e-6);
            assert!((tip - eye).length() - bright.at.length() > 0.128 + bright.soft);
        }
    }

    #[test]
    fn star_points_and_entire_figure_chords_clear_the_ridges() {
        let catalogue = load();
        for heading in [0., 90., 180., 270.] {
            let mut scene = view(pointing(heading * DEG, 15. * DEG), Optic::Eye);
            catalogue.draw_at(&mut scene, Optic::Eye, &SkyState::epoch(), true, 0.);
            let mut stars = 0;
            let mut lines = 0;
            for p in scene.puffs {
                assert!(p.at.length() >= 114.);
                if p.kind == PuffKind::Spark {
                    let t = (-p.at.dot(p.way) / p.way.length_squared()).clamp(-0.5, 0.5);
                    assert!((p.at + p.way * t).length() >= 114.);
                    lines += 1;
                } else if p.kind == PuffKind::Point && (p.at.length() - 115.).abs() < 0.001 {
                    stars += 1;
                }
            }
            assert!(stars > 100 && lines > 10);
        }
    }

    #[test]
    fn plossl_frames_the_four_galilean_moons_as_ganymede_emerges() {
        let catalogue = load();
        catalogue.sky.more(&pack_bytes()).unwrap();
        let mut card = NoCard::default();
        while catalogue.sky.take_one(&mut card).unwrap() {}
        for (hours, offsets) in [(0., [76.84, 172.29, 13.48, 495.27]), (1.75, [53.28, 163.67, 30.48, 490.74])]
        {
            let sky = SkyState::at(hours * 3600., 0., 1.);
            let planet = sky.body(4).0;
            let mut scene = view(Quat::facing(planet, Vec3::Y), Optic::Plossl);
            catalogue.draw_at(&mut scene, Optic::Plossl, &sky, false, 0.);
            let disc = scene.bodies.iter().find(|b| b.id == named("jupiter", 0)).unwrap();
            assert!((disc.at.length() - 122.).abs() < 0.001);
            for ((dir, _), expected) in sky.galilean().into_iter().zip(offsets) {
                let p = scene.puffs.iter().find(|p| p.at.direction().unwrap().distance(dir) < 1e-6).unwrap();
                assert!(p.kind == PuffKind::Point && p.glow > 0.);
                assert!(p.at.length() > disc.at.length());
                let offset = dir.distance(planet) * 3600. / DEG;
                println!("+{hours}h satellite offset {offset:.2} arcsec");
                // Differential refraction compresses the line low over the horizon.
                assert!((offset - expected).abs() < 0.15);
                if hours == 1.75 {
                    assert!((30.0..600.0).contains(&offset));
                }
            }
        }
    }

    #[test]
    fn faint_stars_across_the_observable_sky() {
        let catalogue = load();
        assert_eq!(catalogue.bright.len(), 45310);
        assert_eq!(all(&catalogue).count(), 1_900_814);
        for (name, ra, dec) in [
            ("Moon", 281.51, -25.54),
            ("Vega", 279.23, 38.78),
            ("Polaris", 37.95, 89.264),
            ("Orion", 83.82, -5.39),
            ("M31", 10.68, 41.27),
            ("Southern horizon", 0., -49.9),
        ] {
            let target = equatorial(ra * DEG, dec * DEG);
            let edge = cos(Optic::Plossl.field() / 2.);
            let count = all(&catalogue).filter(|s| s.magnitude > 8.5 && s.eq.dot(target) > edge).count();
            assert!(count > 10, "{name} only has {count} faint stars");
        }
    }

    #[test]
    fn local_tiles_cover_the_whole_finder_while_approaching_the_moon() {
        let catalogue = load();
        let sky = SkyState::epoch();
        let moon = sky.moon;
        let axis = Quat::facing(moon, Vec3::Y);
        let mut around = [0; 16];
        for star in all(&catalogue) {
            if star.eq.distance(BODIES[0].0) > 8. * DEG {
                continue;
            }
            let dir = sky.to_world(star.eq);
            let d = dir.distance(moon);
            if star.magnitude > 8.5 && d > 5. * DEG && d < 6. * DEG {
                let v = axis.inverse().turn(dir);
                let angle = atan2(v.y, v.x) / DEG;
                around[((angle + 180.) / 22.5) as usize % 16] += 1;
            }
        }
        assert!(around.iter().all(|&n| n > 5), "empty faint-star sector {around:?}");
        for optic in [Optic::Finder, Optic::Plossl] {
            let mut scene = view(axis, optic);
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

    #[test]
    fn eye_points_keep_brightness_and_colour_separate_from_diameter() {
        let mut scene = view(Quat::NONE, Optic::Eye);
        let field = Field::new(scene.eye, Optic::Eye, 0.);
        for (stops, bv) in [(6., 0.), (4., 1.5), (1., 0.), (0., 0.)] {
            scene.puffs.push(field.point(-Vec3::Z * STAR_DISTANCE, bv, stops));
        }
        let p = &scene.puffs;
        assert!(p[0].glow > 2. * p[1].glow && p[1].glow > 5. * p[2].glow && p[2].glow > p[3].glow);
        assert!(p[0].color.z > p[0].color.x && p[1].color.x > p[1].color.z);
        let diameter = p[0].size * HEIGHT / (STAR_DISTANCE * field.slope);
        assert!((diameter - 4.99).abs() < 1e-5 && diameter < 5.);
    }

    fn pack_bytes() -> Vec<u8> {
        let mut plain = Vec::new();
        flate2::read::GzDecoder::new(&include_bytes!("../assets/sky.pack")[..])
            .read_to_end(&mut plain)
            .unwrap();
        plain
    }

    #[test]
    fn milky_way_uvs_are_equatorial_and_face_inward_after_import() {
        use das_asset::{Arriving, POINT_BYTES, Part, UV_REACH};
        let parts = Arriving::default().more(&pack_bytes()).unwrap();
        let Some(Part::Contents(contents)) = parts.first() else { panic!("missing sky pack directory") };
        let mesh = parts
            .iter()
            .find_map(|part| match part {
                Part::Level { shape, level: 0, mesh } if contents.shapes[*shape].name == "milkyway" => {
                    Some(mesh)
                }
                _ => None,
            })
            .unwrap();
        let mut positions = Vec::new();
        for point in mesh.points.as_chunks::<POINT_BYTES>().0 {
            let f = |i: usize| f32::from_le_bytes(point[i..i + 4].try_into().unwrap());
            let uv = |i: usize| f32::from(i16::from_le_bytes([point[i], point[i + 1]])) * UV_REACH / 32767.;
            let p = Vec3::new(f(0), f(4), f(8));
            let expected = equatorial((0.5 - uv(20)) * 360. * DEG, (0.5 - uv(22)) * 180. * DEG);
            assert!(p.distance(expected) < 0.001);
            positions.push(p);
        }
        for &[i, j, k] in mesh.order.as_chunks::<3>().0 {
            let [a, b, c] = [i, j, k].map(|n| positions[n as usize]);
            assert!((b - a).cross(c - a).dot(a) < 0.);
        }
    }

    #[test]
    fn the_pack_resolves_planets_and_rotates_the_dome_and_figures() {
        let catalogue = load();
        catalogue.sky.more(&pack_bytes()).unwrap();
        let mut card = NoCard::default();
        while catalogue.sky.take_one(&mut card).unwrap() {}
        assert!(catalogue.sky.is_whole());
        let sky = SkyState::epoch();
        for (i, name, arcsec) in [(3, "mars", 21.57), (4, "jupiter", 38.01), (5, "saturn", 16.61)] {
            let dir = sky.body(i).0;
            let axis = Quat::facing(dir, Vec3::Y);
            for optic in [Optic::Eye, Optic::Finder, Optic::Plossl, Optic::Plossl9] {
                let mut scene = view(axis, optic);
                catalogue.draw_at(&mut scene, optic, &sky, false, 0.);
                let body = |name| scene.bodies.iter().find(|b| b.id == named(name, 0));
                let resolved =
                    matches!(optic, Optic::Plossl | Optic::Plossl9) || (optic == Optic::Finder && i == 4);
                assert_eq!(body(name).is_some(), resolved);
                assert_eq!(body("rings").is_some(), resolved && i == 5);
                assert_eq!(
                    scene.puffs.iter().any(|p| p.at.distance(dir * BODY_DISTANCE) < 0.0001),
                    !resolved
                );
                if let Some(disc) = body(name) {
                    let diameter = 2. * atan2(disc.scale.x, disc.at.length()) / DEG * 3600.;
                    assert!((diameter - arcsec).abs() < 0.02, "{name} {diameter}");
                    assert!(disc.turn.forward().distance(-dir) < 1e-6);
                    assert!(disc.turn.up().dot(sky.axes[2]) > 0.9);
                }
            }
        }
        let rings = catalogue.sky.outline("rings").unwrap();
        assert!(rings.high.z > 2. && rings.low.z < -2.);
        assert!((rings.high.x - 2.31).abs() < 0.02 && (rings.high.y - 0.93).abs() < 0.02);
        let mut glow = Vec::new();
        for (hours, lamps) in [(5., 0.), (0., 0.), (5., 1.), (-2., 0.)] {
            let sky = SkyState::at(hours * 3600., lamps, 1.);
            let mut scene = view(pointing(0., 0.9), Optic::Eye);
            catalogue.draw_at(&mut scene, Optic::Eye, &sky, true, 0.);
            assert!(scene.puffs.iter().any(|p| p.kind == PuffKind::Spark));
            let dome = scene.bodies.iter().find(|b| b.id == named("milky way", 0));
            if let Some(b) = dome {
                assert_eq!(b.at, Vec3::ZERO);
                assert_eq!(b.scale, Vec3::new(135., 135., 135.));
                assert!(b.turn.turn(Vec3::X).distance(sky.axes[0]) < 1e-6);
                assert!(b.turn.turn(Vec3::Z).distance(sky.axes[2]) < 1e-6);
            }
            glow.push(dome.map_or(0., |b| b.glow));
        }
        assert!(glow[0] > glow[1] && glow[1] > glow[2] && glow[3] == 0., "{glow:?}");
    }

    fn deep_bytes() -> Vec<u8> {
        let mut bytes = Vec::new();
        flate2::read::GzDecoder::new(&include_bytes!("../assets/deep.pack")[..])
            .read_to_end(&mut bytes)
            .unwrap();
        bytes
    }

    #[test]
    fn imported_maps_keep_west_to_the_right_and_north_at_the_top() {
        use das_asset::{Arriving, POINT_BYTES, Part, UV_REACH};
        let mut count = 0;
        for part in Arriving::default().more(&deep_bytes()).unwrap() {
            let Part::Level { level: 0, mesh, .. } = part else { continue };
            count += 1;
            let mut positions = Vec::new();
            let mut texture = Vec::new();
            for p in mesh.points.as_chunks::<POINT_BYTES>().0 {
                let f = |i: usize| f32::from_le_bytes(p[i..i + 4].try_into().unwrap());
                let uv = |i: usize| f32::from(i16::from_le_bytes([p[i], p[i + 1]])) * UV_REACH / 32767.;
                assert_eq!(f(8), 0.);
                positions.push(Vec3::new(f(0), f(4), f(8)));
                texture.push(Vec3::new(uv(20), -uv(22), 0.));
            }
            // A map covers the entire skin or a quarter, without a flip or rotation.
            let full = [0.25, 0.5].into_iter().any(|scale| {
                let origin = texture[0] - positions[0] * scale;
                positions.iter().zip(&texture).all(|(&p, &uv)| (origin + p * scale).distance(uv) < 0.001)
            });
            assert!(full);
            for &[i, j, k] in mesh.order.as_chunks::<3>().0 {
                let [a, b, c] = [i, j, k].map(|i| positions[i as usize]);
                assert!((b - a).cross(c - a).z > 0.);
            }
        }
        assert_eq!(count, 66);
    }

    fn deep_catalogue() -> Catalogue {
        let catalogue = load();
        catalogue.deep.more(&deep_bytes()).unwrap();
        let mut card = NoCard::default();
        while catalogue.deep.take_one(&mut card).unwrap() {}
        assert!(catalogue.deep.is_whole());
        assert_eq!(catalogue.deep.names().len(), 66);
        assert_eq!(catalogue.atlas.len(), 66);
        catalogue
    }

    fn aimed(catalogue: &Catalogue, sky: &SkyState, optic: Optic, ra: f32, dec: f32) -> Scene {
        let dir = sky.to_world(equatorial(ra * DEG, dec * DEG));
        let mut scene = view(Quat::facing(dir, Vec3::Y), optic);
        catalogue.draw_at(&mut scene, optic, sky, false, 0.);
        scene
    }

    #[test]
    fn deep_maps_face_the_eye_with_north_up_and_west_right_between_hills_and_dome() {
        let catalogue = deep_catalogue();
        let hours: Vec<_> = (0..24).map(|h| SkyState::at(f64::from(h) * 3600., 0., 1.)).collect();
        for object in &catalogue.atlas {
            let altitude = |sky: &SkyState| sky.to_world(object.eq).y;
            let sky = hours.iter().max_by(|a, b| altitude(a).total_cmp(&altitude(b))).unwrap();
            let dir = sky.to_world(object.eq);
            let mut scene = view(Quat::facing(dir, Vec3::Y), Optic::Plossl9);
            catalogue.draw_at(&mut scene, Optic::Plossl9, sky, false, 0.);
            let body = scene.bodies.iter().find(|b| b.id == named(object.name, 0)).unwrap();
            assert_eq!(Some(body.mesh), catalogue.deep.mesh(object.name, 0.));
            assert!(body.at.length() > 110. && (body.at.length() - 128.).abs() < 0.001);
            assert!(body.at.length().hypot(body.scale.x) < DOME_RADIUS);
            let west = object.eq.cross(Vec3::Z).direction().unwrap();
            assert!(sky.to_equatorial(body.turn.right()).dot(west) > 0.9999);
            assert!(sky.to_equatorial(body.turn.up()).dot(west.cross(object.eq)) > 0.9999);
            assert!(body.turn.forward().distance(dir) < 1e-5);
            assert!(body.glow > 0. && body.clear == 1. && !body.casts);
        }
        for (id, ra, dec, hours) in [
            ("M31", 10.685, 41.269, 4.),
            ("M42", 83.819, -5.39, 8.),
            ("M57", 283.396, 33.03, 0.),
            ("M27", 299.9, 22.72, 0.),
            ("M13", 250.42, 36.46, 0.),
        ] {
            let sky = SkyState::at(hours * 3600., 0., 1.);
            let scene = aimed(&catalogue, &sky, Optic::Plossl9, ra, dec);
            let body = scene.bodies.iter().find(|b| b.id == named(id, 0)).unwrap();
            assert!(body.at.direction().unwrap().distance(scene.eye.turn.forward()) < 0.03 * DEG, "{id}");
            assert!(scene.bodies.iter().all(|b| b.at.y > 0. && b.at.dot(scene.eye.turn.forward()) > 0.));
        }
    }

    #[test]
    fn deep_sky_fades_in_glare_and_in_a_small_exit_pupil() {
        let catalogue = deep_catalogue();
        let glow = |hours, lamps, adapt, optic, ra| {
            let sky = SkyState::at(hours * 3600., lamps, adapt);
            let scene = aimed(&catalogue, &sky, optic, ra, -5.39);
            scene.bodies.iter().find(|b| b.id == named("M42", 0)).map_or(0., |b| b.glow)
        };
        let peak = glow(8., 0., 1., Optic::Plossl, 83.82);
        assert!(peak > glow(8., 1., 1., Optic::Plossl, 83.82));
        assert!(peak > glow(8., 0., 0., Optic::Plossl, 83.82));
        assert!(peak > glow(8., 0., 1., Optic::Plossl9, 83.82));
        assert!(glow(8., 0., 1., Optic::Plossl9, 84.5) > 0.); // only the wing in view
        assert_eq!(glow(8., 0., 1., Optic::Plossl9, 86.), 0.);
        assert_eq!(glow(0., 0., 1., Optic::Plossl, 83.82), 0.); // below horizon
    }

    #[test]
    fn gaia_resolves_faint_members_of_both_clusters_in_perseus_orion_and_messier_fields() {
        let catalogue = load();
        assert_eq!(catalogue.gaia.len(), 90);
        assert_eq!(catalogue.gaia.iter().map(|g| g.rows.len()).sum::<usize>(), 194_201);
        for (name, ra, dec, hours, minimum) in [
            ("M13", 250.425, 36.467, 0., 80),
            ("M15", 322.49, 12.17, 1., 60),
            ("M45", 56.75, 24.117, 6., 12),
            ("NGC869", 34.75, 57.14, 5., 100),
            ("NGC884", 35.6, 57.14, 5., 100),
            ("M42", 83.8186, -5.3897, 8., 35),
        ] {
            let sky = SkyState::at(hours * 3600., 0., 1.);
            let optic = Optic::Plossl9;
            let scene = aimed(&catalogue, &sky, optic, ra, dec);
            let limit = optic.limit(&sky.night);
            let target = equatorial(ra * DEG, dec * DEG);
            let patch = catalogue.gaia.iter().find(|g| g.centre.distance(target) < g.radius).unwrap();
            let faint = patch
                .stars(limit)
                .filter(|star| {
                    let dir = sky.to_world(star.eq);
                    star.magnitude > 12.2
                        && star.magnitude + extinction(dir.y) < limit
                        && dir.dot(scene.eye.turn.forward()) > cos(optic.field() / 2.)
                        && scene.puffs.iter().any(|p| p.at == dir * STAR_DISTANCE && p.glow > 0.)
                })
                .count();
            println!("{name}: {faint} visible Gaia stars beyond 12.2, limit {limit:.2}");
            assert!(faint >= minimum, "{name} resolved only {faint}");
            if name == "M42" {
                for member in trapezium() {
                    let at = sky.to_world(member.eq) * STAR_DISTANCE;
                    assert_eq!(
                        scene
                            .puffs
                            .iter()
                            .filter(|p| p.at.distance(at) < STAR_DISTANCE * 2. * DEG / 3600.)
                            .count(),
                        1
                    );
                }
            }
        }
    }

    #[test]
    fn vega_retains_a_luminous_disc_at_the_focuser_stop() {
        use telescope_shared::items::{FOCUS_MAX_MM, PART_EYEPIECE_9, PART_EYEPIECE_32, defocus_arcsec};
        let catalogue = load();
        let sky = SkyState::epoch();
        let vega = sky.to_world(equatorial(279.235 * DEG, 38.784 * DEG));
        for (optic, kind) in [(Optic::Plossl, PART_EYEPIECE_32), (Optic::Plossl9, PART_EYEPIECE_9)] {
            let point = |blur| {
                let mut scene = view(Quat::facing(vega, Vec3::Y), optic);
                catalogue.draw_at(&mut scene, optic, &sky, false, blur);
                scene
                    .puffs
                    .into_iter()
                    .find(|p| p.at.distance(vega * STAR_DISTANCE) < STAR_DISTANCE * 0.002 * DEG)
                    .unwrap()
            };
            let sharp = point(0.);
            let soft = point(defocus_arcsec(kind, FOCUS_MAX_MM));
            assert!(soft.size > 10. * sharp.size);
            assert!(soft.glow > sharp.glow * 0.1 && soft.glow < sharp.glow);
        }
    }

    #[test]
    fn defocus_blur_broadens_eyepiece_stars_and_attenuates_peak_glow() {
        for optic in [Optic::Plossl, Optic::Plossl9] {
            let scene = view(Quat::NONE, optic);
            let sharp = Field::new(scene.eye, optic, 0.0).point(-Vec3::Z * STAR_DISTANCE, 0.2, 4.0);
            let slight = Field::new(scene.eye, optic, 25.0).point(-Vec3::Z * STAR_DISTANCE, 0.2, 4.0);
            let heavy = Field::new(scene.eye, optic, 100.0).point(-Vec3::Z * STAR_DISTANCE, 0.2, 4.0);
            assert!(slight.size > sharp.size && heavy.size > slight.size);
            assert!(slight.glow < sharp.glow && heavy.glow < slight.glow && heavy.glow > 0.0);
        }
    }
}
