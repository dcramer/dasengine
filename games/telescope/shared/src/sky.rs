//! Reference ephem.ts, orbits.ts, light.ts and optics.ts, for the Boulder observing night.
use crate::astro_cam::SiteId;
pub use crate::epoch::{AXES, BODIES};
use crate::epoch::{DISTANCE_AU, GALILEAN, MOTION, OBSERVER_AU, PHASE, PHASE_CHANGE, POLE, RADII, SUN};
use crate::items;
use crate::seasons::{self, MoonMode, NightConfig, NightPreset, OCT_21_2020_JD, SITE_LAT_DEG, SITE_LON_DEG};
use das_math::{Quat, Vec3, acos, asin, atan2, cos, exp, ln, powf, sin, sin_cos, tan};
use std::f32::consts::{LN_10, PI, TAU};

pub const DEG: f32 = PI / 180.0;

pub fn equatorial(ra: f32, dec: f32) -> Vec3 {
    let (s, c) = sin_cos(dec);
    Vec3::new(c * cos(ra), c * sin(ra), s)
}

pub fn refraction(alt: f32, metres: f32) -> f32 {
    let x = (alt / DEG).max(-1.9);
    (1.02 / tan((x + 10.3 / (x + 5.11)) * DEG)).max(0.0) * DEG / 60.0 * exp(-metres / 8400.0)
}

/// The same rotation and refraction for every star, every body and every instrument.
/// North is -Z. The original horizontal frame was north, west, up.
pub fn to_world(d: Vec3) -> Vec3 {
    SkyState::epoch().to_world(d)
}

pub const SIDEREAL: f64 = 1.00273790935 * std::f64::consts::TAU / 86400.0;

/// Unified universe time-acceleration factor (simulated sky seconds per real second).
///
/// Changing this single constant scales the entire universe uniformly at the exact same
/// relative speed: Earth sidereal rotation, yard sky clock, eyepiece drift, EQ sidereal
/// tracking, planet rotation, Galilean moons, watch clock, and ISS passes.
pub const TIME_SCALE: f32 = 6.0;

/// Astronomical unit in kilometres (IAU 2012 exact definition).
const AU_KM: f32 = 149_597_870.7;

/// A snapshot of the observing night. Directions in the yard are east, up, south.
#[derive(Clone, Copy, Debug)]
pub struct SkyState {
    pub axes: [Vec3; 3],
    pub sun: Vec3,
    pub moon: Vec3,
    pub phase: f32,
    pub night: Night,
    pub adapt: f32,
    rotation: Quat,
    days: f32,
    positions: [Vec3; 8],
    distances: [f32; 8],
    sun_distance: f32,
    magnitudes: [f32; 8],
    moon_visible: bool,
}

impl SkyState {
    pub fn epoch() -> Self {
        Self::at(0.0, 0.0, 1.0)
    }

    /// Seconds from 02:15 UTC, negative at dusk. The caller supplies the eye's
    /// recovery from white light (0 to 1) separately from the sky's lamp glow.
    pub fn at(elapsed_seconds: f64, lamps: f32, adapt: f32) -> Self {
        let days = (elapsed_seconds / 86400.0) as f32;
        let angle = (elapsed_seconds * SIDEREAL) as f32;
        // Retain the original rounded-site zero point (40 N, 105.2 W) for the
        // Horizons fixtures. Rotate around local true north at 40.015 N.
        let (s, c) = sin_cos(40.015 * DEG);
        let rotation = Quat::around(Vec3::new(0., s, -c), -angle);
        let axes = AXES.map(|a| rotation.turn(a));
        // The site at 105.2705 W moves east in J2000. This daily parallax
        // matters especially for the Moon, even within an hour.
        let shift = Quat::around(POLE, angle).turn(OBSERVER_AU) - OBSERVER_AU;
        let relative = |i: usize, dir: Vec3| {
            let (au, [a, b, c]) = MOTION[i];
            dir + (((c * days + b) * days + a) * days - shift) / au
        };
        let mut distances = [1.; 8];
        let positions = std::array::from_fn(|i| {
            let p = relative(i, BODIES[i].0);
            distances[i] = p.length();
            if days == 0. { p } else { p / distances[i] }
        });
        let magnitudes = std::array::from_fn(|i| BODIES[i].1);
        let sun_rel = relative(8, SUN);
        let sun_distance = sun_rel.length();
        let sun = refract(rotate(axes, sun_rel.direction_or(SUN)));
        let moon = refract(rotate(axes, positions[0]));
        let [a, b, c] = PHASE_CHANGE.to_array();
        let phase = (PHASE + days * (a + days * (b + days * c))).clamp(0., 1.);
        let mut night = night_light(angles(sun).1, angles(moon).1, phase, lamps.max(0.));
        let adapt = adapt.clamp(0., 1.);
        night.faintest -= 2.5 * (1. - adapt);
        Self {
            axes,
            sun,
            moon,
            phase,
            night,
            adapt,
            rotation,
            days,
            positions,
            distances,
            sun_distance,
            magnitudes,
            moon_visible: true,
        }
    }

    /// Snapshot of any seasonal showcase night (`Autumn`, `Winter`, `Spring`, `Summer`,
    /// or `RealTonight`) with optional `MoonMode` phase override (`Natural`, `NewMoon`,
    /// `HalfMoon`, `FullMoon`).
    ///
    /// For `NightPreset::Autumn` + `MoonMode::Natural`, delegates directly to [`Self::at`]
    /// so the high-precision Horizons epoch table remains bit-for-bit identical.
    pub fn at_night(elapsed_seconds: f64, lamps: f32, adapt: f32, night_cfg: NightConfig) -> Self {
        let preset = night_cfg.night_preset();
        let moon_mode = night_cfg.moon_mode();
        if preset == NightPreset::Autumn && moon_mode == MoonMode::Natural {
            return Self::at(elapsed_seconds, lamps, adapt);
        }

        let jd = night_cfg.julian_date(elapsed_seconds);
        let adapt = adapt.clamp(0.0, 1.0);
        let clean_lamps = lamps.max(0.0);

        if preset == NightPreset::Autumn {
            // Retain exact Horizons planets & axes, overriding only the Moon phase/visibility.
            let mut base = Self::at(elapsed_seconds, clean_lamps, adapt);
            let resolved = seasons::resolve_moon(moon_mode, jd, SITE_LAT_DEG, SITE_LON_DEG);
            base.phase = resolved.phase;
            base.moon_visible = resolved.visible;
            if !resolved.visible {
                base.moon = -Vec3::Y;
                base.night = night_light(angles(base.sun).1, -90.0 * DEG, 0.0, clean_lamps);
            } else {
                // If the natural Horizons Moon is well up (>= 10°), keep its exact Horizons spot
                // and override its phase; otherwise use the showcase Moon position from `resolve_moon`.
                let nat_alt_deg = angles(base.moon).1 / DEG;
                if nat_alt_deg < 10.0 {
                    base.positions[0] = resolved.eq_dir;
                    base.moon = refract(rotate(base.axes, resolved.eq_dir));
                }
                base.night = night_light(angles(base.sun).1, angles(base.moon).1, base.phase, clean_lamps);
            }
            base.night.faintest -= 2.5 * (1.0 - adapt);
            return base;
        }

        let axes = seasons::equatorial_axes_for_jd(jd, SITE_LAT_DEG, SITE_LON_DEG);
        let angle = (elapsed_seconds * SIDEREAL) as f32;
        let (s, c) = sin_cos(SITE_LAT_DEG * DEG);
        let rotation = Quat::around(Vec3::new(0.0, s, -c), -angle);
        let days = (jd - OCT_21_2020_JD) as f32;

        let mut positions = [Vec3::X; 8];
        let mut magnitudes = [0.0_f32; 8];
        for i in 0..8 {
            let (dir, mag) = seasons::planet_equatorial(i, jd);
            positions[i] = dir;
            magnitudes[i] = mag;
        }
        let distances = [1.0; 8];

        let sun_eq = seasons::sun_equatorial(jd);
        let sun = refract(rotate(axes, sun_eq));

        let resolved = seasons::resolve_moon(moon_mode, jd, SITE_LAT_DEG, SITE_LON_DEG);
        let phase = resolved.phase;
        let moon_visible = resolved.visible;
        positions[0] = resolved.eq_dir;
        let moon = if moon_visible { refract(rotate(axes, resolved.eq_dir)) } else { -Vec3::Y };

        let mut night = if !moon_visible || phase <= 0.0 {
            night_light(angles(sun).1, -90.0 * DEG, 0.0, clean_lamps)
        } else {
            night_light(angles(sun).1, angles(moon).1, phase, clean_lamps)
        };
        night.faintest -= 2.5 * (1.0 - adapt);

        Self {
            axes,
            sun,
            moon,
            phase,
            night,
            adapt,
            rotation,
            days,
            positions,
            distances,
            sun_distance: 1.0,
            magnitudes,
            moon_visible,
        }
    }

    pub const fn moon_visible(&self) -> bool {
        self.moon_visible
    }

    /// Snapshot of any seasonal night at one of the 4 multi-site dark-sky locations.
    ///
    /// `SiteId::BackyardPatio` delegates directly to [`Self::at_night`] (bit-for-bit identical).
    /// Darker sites (`FoothillsOverlook`, `HighDesertMesa`, `MountainObservatory`) suppress
    /// suburban town skyglow and backyard house lamps so zenith SQM deepens to Bortle 3 / Bortle 1.
    pub fn at_site(
        elapsed_seconds: f64,
        lamps: f32,
        adapt: f32,
        night_cfg: NightConfig,
        site: SiteId,
    ) -> Self {
        if site == SiteId::BackyardPatio {
            return Self::at_night(elapsed_seconds, lamps, adapt, night_cfg);
        }
        let mut base = Self::at_night(elapsed_seconds, 0.0, adapt, night_cfg);
        let natural_base_nl = match site {
            SiteId::BackyardPatio => 127.0,
            SiteId::FoothillsOverlook => 80.5,
            SiteId::HighDesertMesa => 57.5,
            SiteId::MountainObservatory => 54.5,
        };
        let moon_alt = if base.moon_visible && base.phase > 0.0 { angles(base.moon).1 } else { -90.0 * DEG };
        let phase = if base.moon_visible { base.phase } else { 0.0 };
        let mut night = night_light_with_base(angles(base.sun).1, moon_alt, phase, 0.0, natural_base_nl);
        night.faintest -= 2.5 * (1.0 - base.adapt);
        base.night = night;
        base
    }

    /// Rigid sidereal rotation of the sky since epoch, in world coordinates.
    ///
    /// Pass this to `scene.sky.turn` so temporal reprojection follows drifting
    /// stars and deep-sky objects cleanly across frames.
    pub fn rotation(&self) -> Quat {
        self.rotation
    }

    pub fn to_world(&self, eq: Vec3) -> Vec3 {
        refract(rotate(self.axes, eq))
    }

    /// Inverse of the rigid part of the sky transform, for view axes.
    pub fn to_equatorial(&self, world: Vec3) -> Vec3 {
        Vec3::new(self.axes[0].dot(world), self.axes[1].dot(world), self.axes[2].dot(world))
    }

    /// Apparent world direction and visual magnitude, in BODIES order.
    pub fn body(&self, index: usize) -> (Vec3, f32) {
        (self.to_world(self.positions[index]), self.magnitudes[index])
    }

    /// Apparent directions and magnitudes of Io, Europa, Ganymede and Callisto.
    /// Advance each orbit relative to the moving planet before applying refraction.
    pub fn galilean(&self) -> [(Vec3, f32); 4] {
        let jupiter = self.positions[4] * (self.distances[4] * MOTION[4].0);
        GALILEAN.map(|(position, quadrature, period, magnitude)| {
            let (s, c) = sin_cos(TAU * self.days / period);
            let relative = position * c + quadrature * s;
            (self.to_world((jupiter + relative).direction_or(self.positions[4])), magnitude)
        })
    }

    /// Geocentric/topocentric distance in AU for all 9 solar-system bodies:
    /// `0=Moon, 1=Mercury, 2=Venus, 3=Mars, 4=Jupiter, 5=Saturn, 6=Uranus, 7=Neptune, 8=Sun`.
    pub fn distance_au(&self, index: usize) -> f32 {
        match index {
            0..=7 => self.distances[index] * MOTION[index].0,
            8 => self.sun_distance * MOTION[8].0,
            _ => 0.0,
        }
    }

    /// Apparent angular radius in radians for all 8 solar-system bodies (`0..=7`):
    /// Moon (`1737.4 km`), Mercury (`2439.7 km`), Venus (`6051.8 km`), Mars (`3396.2 km`),
    /// Jupiter (`71492 km`), Saturn (`60268 km`), Uranus (`25559 km`), Neptune (`24764 km`).
    ///
    /// Moon, Mars, Jupiter, and Saturn match [`Self::radius`] bit-for-bit.
    pub fn body_radius(&self, index: usize) -> f32 {
        match index {
            0 => asin(1737.4 / (DISTANCE_AU * self.distances[0] * 149_597_870.0)),
            1 => 2_439.7 / (self.distance_au(1) * AU_KM),
            2 => 6_051.8 / (self.distance_au(2) * AU_KM),
            3..=5 => RADII[index - 3] / self.distances[index],
            6 => 25_559.0 / (self.distance_au(6) * AU_KM),
            7 => 24_764.0 / (self.distance_au(7) * AU_KM),
            _ => 0.,
        }
    }

    /// Angular radius for the resolved bodies, in radians.
    ///
    /// NOTE(14A+14D merge): Once Astra 14A's `catalogue.rs` replaces the 3-element
    /// `["mars", "jupiter", "saturn"][index - 3]` table so Mercury/Venus/Uranus/Neptune
    /// are handled directly, this can delegate straight to [`Self::body_radius`].
    pub fn radius(&self, index: usize) -> f32 {
        match index {
            0 => self.body_radius(0),
            3..=5 => self.body_radius(index),
            _ => 0.,
        }
    }
}

fn rotate(axes: [Vec3; 3], d: Vec3) -> Vec3 {
    axes[0] * d.x + axes[1] * d.y + axes[2] * d.z
}

fn refract(w: Vec3) -> Vec3 {
    let up = Vec3::Y - w * w.y;
    if up.length() < 1e-3 {
        return w;
    }
    (w + up * (tan(refraction(asin(w.y.clamp(-1.0, 1.0)), 1600.0)) / up.length())).direction_or(w)
}

pub fn angles(w: Vec3) -> (f32, f32) {
    (atan2(w.x, -w.z).rem_euclid(TAU), asin(w.y.clamp(-1.0, 1.0)))
}

pub fn moon_radius() -> f32 {
    asin(1737.4 / (DISTANCE_AU * 149_597_870.0))
}

/// The Dobsonian turns about the vertical, then about its two side bearings.
pub fn pointing(az: f32, alt: f32) -> Quat {
    Quat::around(Vec3::Y, -az) * Quat::around(Vec3::X, alt.clamp(-4.0 * DEG, 90.0 * DEG))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Optic {
    Eye,
    RedDot,
    Binoculars,
    Finder,
    Plossl,
    Plossl9,
    PlosslBarlow,
    Plossl9Barlow,
    Larkspur32,
    Larkspur9,
    Larkspur32Barlow,
    Larkspur9Barlow,
    /// General optical train covering all 4 tubes (`Big Tub 8`, `Larkspur 80`, `Burrow 127`,
    /// `Meridian 8`), all 6 eyepieces (`40/32/20/13/9/6 mm`), optional `2× Barlow`, and optional
    /// `90° Star Diagonal` (upright & mirror-flipped vs straight-through inverted).
    Custom {
        tube_kind: u32,
        eyepiece_kind: u32,
        barlow: bool,
        diagonal: bool,
    },
    /// Cooled CMOS/IR astrophotography sensor mounted at prime focus of `tube_kind`.
    Camera {
        tube_kind: u32,
        barlow: bool,
    },
}

impl Optic {
    pub const fn is_eyepiece(self) -> bool {
        !matches!(self, Self::Eye | Self::RedDot | Self::Binoculars | Self::Finder)
    }

    pub const fn is_camera(self) -> bool {
        matches!(self, Self::Camera { .. })
    }

    pub const fn is_naked_eye(self) -> bool {
        matches!(self, Self::Eye | Self::RedDot)
    }

    /// True when the optical view is 180° inverted (Newtonians, optical finder, or straight-through
    /// refractor/Mak/SCT without a 90° star diagonal).
    pub const fn is_inverted(self) -> bool {
        match self {
            Self::Finder | Self::Plossl | Self::Plossl9 | Self::PlosslBarlow | Self::Plossl9Barlow => true,
            Self::Custom { tube_kind, diagonal, .. } => tube_kind == items::PART_BIG_TUB_8 || !diagonal,
            _ => false,
        }
    }

    /// True when a 90° mirror star diagonal yields an upright, left-right mirror-flipped view.
    pub const fn is_mirror_flipped(self) -> bool {
        matches!(self, Self::Custom { tube_kind, diagonal: true, .. } if tube_kind != items::PART_BIG_TUB_8)
    }

    pub const fn aperture_mm(self) -> f32 {
        match self {
            Self::Eye | Self::RedDot => 7.0,
            Self::Binoculars | Self::Finder => 50.0,
            Self::Plossl | Self::Plossl9 | Self::PlosslBarlow | Self::Plossl9Barlow => 203.0,
            Self::Larkspur32 | Self::Larkspur9 | Self::Larkspur32Barlow | Self::Larkspur9Barlow => 80.0,
            Self::Custom { tube_kind, .. } | Self::Camera { tube_kind, .. } => {
                items::tube_aperture_mm(tube_kind)
            }
        }
    }

    pub fn power(self) -> f32 {
        match self {
            Self::Eye | Self::RedDot => 1.0,
            Self::Binoculars => 10.0,
            Self::Finder => 8.0,
            Self::Plossl => 1200.0 / 32.0,
            Self::Plossl9 => 1200.0 / 9.0,
            Self::PlosslBarlow => 2400.0 / 32.0,
            Self::Plossl9Barlow => 2400.0 / 9.0,
            Self::Larkspur32 => 600.0 / 32.0,
            Self::Larkspur9 => 600.0 / 9.0,
            Self::Larkspur32Barlow => 1200.0 / 32.0,
            Self::Larkspur9Barlow => 1200.0 / 9.0,
            Self::Custom { tube_kind, eyepiece_kind, barlow, .. } => {
                items::tube_magnification(tube_kind, eyepiece_kind, barlow)
            }
            Self::Camera { tube_kind, barlow } => {
                let fl = items::tube_focal_mm(tube_kind) * if barlow { 2.0 } else { 1.0 };
                // Effective imaging magnification equivalent to a 14 mm vertical CMOS sensor height.
                (tan(31.0 * DEG) * fl / 7.0).max(12.0)
            }
        }
    }

    /// True field inside the stop, distinct from the angle covered by the canvas.
    pub fn field(self) -> f32 {
        match self {
            Self::Eye => 62.0 * DEG,
            Self::RedDot => 34.0 * DEG,
            Self::Binoculars => 6.5 * DEG,
            Self::Finder => 7.0 * DEG,
            Self::Plossl | Self::PlosslBarlow | Self::Larkspur32 | Self::Larkspur32Barlow => {
                50.0 * DEG / self.power()
            }
            Self::Plossl9 | Self::Plossl9Barlow | Self::Larkspur9 | Self::Larkspur9Barlow => {
                60.0 * DEG / self.power()
            }
            Self::Custom { eyepiece_kind, .. } => {
                items::eyepiece_afov_deg(eyepiece_kind) * DEG / self.power()
            }
            Self::Camera { .. } => self.fov(),
        }
    }

    /// Vertical camera angle. Keep the naked-eye plate scale at the selected
    /// power until the circular stop would run off the top and bottom of
    /// the frame (82° ultrawide). Then fit the whole stop on the short axis
    /// of a landscape view. This changes framing, never power or exit pupil.
    pub fn fov(self) -> f32 {
        match self {
            Self::RedDot => 34.0 * DEG,
            Self::Binoculars => 7.8 * DEG,
            Self::Camera { tube_kind, barlow } => {
                let fl = items::tube_focal_mm(tube_kind) * if barlow { 2.0 } else { 1.0 };
                2.0 * atan2(7.0, fl)
            }
            _ => {
                let vertical = 2.0 * atan2(tan(31.0 * DEG), self.power());
                vertical.max(self.field())
            }
        }
    }

    pub fn turn(self, tube: Quat) -> Quat {
        // Straight-through 8×50, Newtonian, and no-diagonal views invert; 1× sight, red-dot,
        // binoculars, camera, and 90° diagonal views stay upright.
        if self.is_inverted() { tube * Quat { x: 0., y: 0., z: 1., w: 0. } } else { tube }
    }

    pub fn limit(self, sky: &Night) -> f32 {
        if self.is_naked_eye() {
            return sky.faintest;
        }
        limiting_magnitude(sky, self.aperture_mm(), self.power())
    }
}

fn limiting_magnitude(sky: &Night, aperture: f32, power: f32) -> f32 {
    // Only the part of the exit pupil that fits through a dark-adapted eye collects light.
    let exit = aperture / power;
    let effective = aperture * (7.0 / exit).min(1.0);
    let bonus = (0.35 * ln((power / 30.0).max(1.0)) / LN_10).min(0.5);
    let optical = 2.3 + 5.0 * ln(effective) / LN_10 + bonus;
    let background = sky.sqm - 5.0 * ln(exit.min(7.0) / 7.0) / LN_10;
    let adaptation_loss = faintest(sky.sqm) - sky.faintest;
    optical.min(faintest(background) + 5.0 * ln(effective / 7.0) / LN_10 - 0.4) - adaptation_loss
}

#[test]
fn extra_aperture_and_power_stop_helping_at_the_pupil_and_optical_limits() {
    let sky = observation();
    assert_eq!(limiting_magnitude(&sky, 140.0, 10.0), limiting_magnitude(&sky, 70.0, 10.0));
    let limit = limiting_magnitude(&sky, 100.0, 1200.0);
    assert!((limit - 12.8).abs() < 1e-5, "{limit}");
}

#[test]
fn sky_rotation_reprojects_drifting_stars_to_previous_frame() {
    let epoch = SkyState::epoch();
    assert_eq!(epoch.rotation(), Quat::NONE);

    // Match das_render's exact sky_moved formula: sky_turn_before * sky_turn_now.inverse()
    let t_before = 120.0;
    let t_now = 120.0 + 6.0 / 60.0;
    let sky_before = SkyState::at(t_before, 0.0, 1.0);
    let sky_now = SkyState::at(t_now, 0.0, 1.0);
    let sky_moved = sky_before.rotation() * sky_now.rotation().inverse();

    let vega_eq = equatorial(279.234_73 * DEG, 38.783_69 * DEG);
    let vega_before = sky_before.to_world(vega_eq);
    let vega_now = sky_now.to_world(vega_eq);
    let reprojected = sky_moved.turn(vega_now);

    // At 267x (fov = 0.0045 rad, 2100 px tall), 1 px is ~2.14e-6 rad.
    // Reprojection must match to a tiny fraction of a pixel (only differential refraction remains).
    let err_rad = reprojected.distance(vega_before);
    assert!(err_rad < 1e-7, "sky_moved must map Vega(t_now) back to Vega(t_before), err={err_rad:.3e} rad");
}

#[test]
fn body_radius_and_distance_au_cover_all_solar_system_bodies_and_sun() {
    let sky = SkyState::epoch();
    assert!(TIME_SCALE > 0.0 && TIME_SCALE.is_finite());

    // Sun distance at index 8 (~0.9952 AU in late October).
    let sun_au = sky.distance_au(8);
    assert!((sun_au - 0.9952).abs() < 0.002, "expected Sun ~0.9952 AU, got {sun_au}");
    assert_eq!(sky.distance_au(9), 0.0);

    // Existing resolved bodies match radius() bit-for-bit.
    for idx in [0, 3, 4, 5] {
        assert_eq!(sky.body_radius(idx), sky.radius(idx));
    }

    // All 8 bodies (Moon + 7 planets) have physically exact positive angular radii in radians.
    let rad_to_arcsec = (180.0 / PI) * 3600.0;
    let diam_arcsec = |idx| 2.0 * sky.body_radius(idx) * rad_to_arcsec;
    assert!((diam_arcsec(0) - 1909.0).abs() < 40.0, "Moon diam {}", diam_arcsec(0));
    assert!((diam_arcsec(1) - 9.96).abs() < 0.3, "Mercury diam {}", diam_arcsec(1));
    assert!((diam_arcsec(2) - 13.78).abs() < 0.3, "Venus diam {}", diam_arcsec(2));
    assert!((diam_arcsec(3) - 21.57).abs() < 0.3, "Mars diam {}", diam_arcsec(3));
    assert!((diam_arcsec(4) - 38.00).abs() < 0.5, "Jupiter diam {}", diam_arcsec(4));
    assert!((diam_arcsec(5) - 16.61).abs() < 0.3, "Saturn diam {}", diam_arcsec(5));
    assert!((diam_arcsec(6) - 3.75).abs() < 0.2, "Uranus diam {}", diam_arcsec(6));
    assert!((diam_arcsec(7) - 2.34).abs() < 0.2, "Neptune diam {}", diam_arcsec(7));
    assert_eq!(sky.body_radius(8), 0.0);
}

#[derive(Clone, Copy, Debug)]
pub struct Night {
    pub total: f32,
    pub sqm: f32,
    pub faintest: f32,
    pub moonlight: f32,
}

pub fn observation() -> Night {
    SkyState::epoch().night
}

fn nanolamberts(sqm: f32) -> f32 {
    34.08 * exp(20.7233 - 0.92104 * sqm)
}

fn faintest(sqm: f32) -> f32 {
    let dark = 7.93 - 5.0 * ln(powf(10.0, 4.316 - sqm / 5.0) + 1.0) / LN_10;
    let day =
        -16.57 - 2.5 * ln(4.4668e-9 * powf(1.0 + (1.2589e-6 * nanolamberts(sqm)).sqrt(), 2.0)) / LN_10 - 0.9;
    ln(exp(dark * 4.0) + exp(day.min(3.1) * 4.0)) / 4.0
}

fn dusk(sun: f32) -> f32 {
    let s = -sun / DEG;
    let fit = |x: f32| nanolamberts(11.84 + 1.518 * x - 0.057 * x * x);
    if s <= 0.0 {
        nanolamberts(7.3) * powf(10.0, 0.12 * (-s).min(12.0))
    } else if s < 5.0 {
        nanolamberts(7.3 + 0.908 * s)
    } else if s < 13.0 {
        fit(s - 5.0) - 65.0 * (s - 5.0) / 8.0
    } else if s < 19.0 {
        (fit(8.0) - 65.0) * exp(-0.95 * (s - 13.0)) * (19.0 - s).min(1.0)
    } else {
        0.0
    }
}

/// Krisciunas and Schaefer moon glow at zenith, plus starlight, town and local lamps.
pub fn night_light(sun: f32, moon: f32, phase: f32, lamps: f32) -> Night {
    night_light_with_base(sun, moon, phase, lamps, 65.0 + 62.0)
}

fn night_light_with_base(sun: f32, moon: f32, phase: f32, lamps: f32, base_nl: f32) -> Night {
    let a = acos((phase * 2.0 - 1.0).clamp(-1.0, 1.0)) / DEG;
    let up = ((moon / DEG + 0.6) / 2.5).clamp(0.0, 1.0);
    let intensity = powf(10.0, -0.4 * (3.84 + 0.026 * a + 4e-9 * a * a * a * a)) * up;
    let h = sin(moon).max(0.0);
    let air = 1.0 / (1.0 - 0.96 * (1.0 - h * h)).sqrt();
    let extinction = |x: f32| powf(10.0, -0.4 * 0.172 * x);
    let scatter = powf(10.0, 5.36) * (1.06 + h * h) + powf(10.0, 6.15 - (90.0 - moon / DEG).max(8.0) / 40.0);
    let glow = scatter * intensity * extinction(air) * (1.0 - extinction(1.0));
    let total = base_nl + glow + dusk(sun).max(0.0) + lamps * 420.0;
    let sqm = (20.7233 - ln(total / 34.08)) / 0.92104;
    let moonlight = intensity / powf(10.0, -0.4 * 3.84) * extinction(air - 1.0) * powf(h, 0.4);
    Night { total, sqm, moonlight, faintest: faintest(sqm) }
}
