//! Reference ephem.ts, orbits.ts, light.ts and optics.ts, restricted to the first observation.
pub use crate::epoch::{AXES, BODIES};
use crate::epoch::{DISTANCE_AU, SUN};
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
    let w = AXES[0] * d.x + AXES[1] * d.y + AXES[2] * d.z;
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
    Finder,
    Plossl,
}

impl Optic {
    pub fn power(self) -> f32 {
        match self {
            Self::Eye => 1.0,
            Self::Finder => 8.0,
            Self::Plossl => 1200.0 / 32.0,
        }
    }

    /// True field inside the stop, distinct from the angle covered by the canvas.
    pub fn field(self) -> f32 {
        match self {
            Self::Eye => 62.0 * DEG,
            Self::Finder => 7.0 * DEG,
            Self::Plossl => 50.0 * DEG / self.power(),
        }
    }

    pub fn fov(self) -> f32 {
        2.0 * atan2(tan(31.0 * DEG), self.power())
    }

    pub fn turn(self, tube: Quat) -> Quat {
        // Both the straight-through 8×50 and the Newtonian invert the image.
        if self == Self::Eye { tube } else { tube * Quat { x: 0., y: 0., z: 1., w: 0. } }
    }

    pub fn limit(self, sky: &Night) -> f32 {
        let aperture = match self {
            Self::Eye => return sky.faintest,
            Self::Finder => 50.0,
            Self::Plossl => 203.0,
        };
        limiting_magnitude(sky, aperture, self.power())
    }
}

fn limiting_magnitude(sky: &Night, aperture: f32, power: f32) -> f32 {
    // Only the part of the exit pupil that fits through a dark-adapted eye collects light.
    let exit = aperture / power;
    let effective = aperture * (7.0 / exit).min(1.0);
    let bonus = (0.35 * ln((power / 30.0).max(1.0)) / LN_10).min(0.5);
    let optical = 2.3 + 5.0 * ln(effective) / LN_10 + bonus;
    let background = sky.sqm - 5.0 * ln(exit.min(7.0) / 7.0) / LN_10;
    optical.min(faintest(background) + 5.0 * ln(effective / 7.0) / LN_10 - 0.4)
}

#[test]
fn extra_aperture_and_power_stop_helping_at_the_pupil_and_optical_limits() {
    let sky = observation();
    assert_eq!(limiting_magnitude(&sky, 140.0, 10.0), limiting_magnitude(&sky, 70.0, 10.0));
    let limit = limiting_magnitude(&sky, 100.0, 1200.0);
    assert!((limit - 12.8).abs() < 1e-5, "{limit}");
}

pub struct Night {
    pub total: f32,
    pub sqm: f32,
    pub faintest: f32,
    pub moonlight: f32,
}

pub fn observation() -> Night {
    night_light(angles(to_world(SUN)).1, angles(to_world(BODIES[0].0)).1, crate::epoch::PHASE, 0.0)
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
    let a = acos((phase * 2.0 - 1.0).clamp(-1.0, 1.0)) / DEG;
    let up = ((moon / DEG + 0.6) / 2.5).clamp(0.0, 1.0);
    let intensity = powf(10.0, -0.4 * (3.84 + 0.026 * a + 4e-9 * a * a * a * a)) * up;
    let h = sin(moon).max(0.0);
    let air = 1.0 / (1.0 - 0.96 * (1.0 - h * h)).sqrt();
    let extinction = |x: f32| powf(10.0, -0.4 * 0.172 * x);
    let scatter = powf(10.0, 5.36) * (1.06 + h * h) + powf(10.0, 6.15 - (90.0 - moon / DEG).max(8.0) / 40.0);
    let glow = scatter * intensity * extinction(air) * (1.0 - extinction(1.0));
    let total = 65.0 + 62.0 + glow + dusk(sun).max(0.0) + lamps * 420.0;
    let sqm = (20.7233 - ln(total / 34.08)) / 0.92104;
    let moonlight = intensity / powf(10.0, -0.4 * 3.84) * extinction(air - 1.0) * powf(h, 0.4);
    Night { total, sqm, moonlight, faintest: faintest(sqm) }
}
