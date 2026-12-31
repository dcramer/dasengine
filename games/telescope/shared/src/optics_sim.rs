//! Beyond-parity optical and mechanical observatory physics for Telescope Simulator.
//!
//! Pure deterministic Rust built on `das_entity` and `das_math` (zero `HashMap`, zero platform
//! transcendentals, zero threads or clocks). Covers seven coupled observing systems:
//! 1. Finder scope alignment thumbscrews, impact knock disturbance, and optical-axis offset.
//! 2. Newtonian primary mirror collimation (`Big Tub 8`) and off-axis coma blur.
//! 3. Two-axis Vixen DEC saddle balance, 4 under-mount lock screws, loose-screw slip, tripod
//!    bump perturbation, and 3D German-equatorial tripod-leg clash detection.
//! 4. Threaded eyepiece filters (ND25 Moon filter and UHC OIII/H-beta nebula filter).
//! 5. Thermal mirror cooldown from the warm shed and outdoor objective/secondary dew buildup.
//! 6. Airmass-dependent Kolmogorov atmospheric seeing combined with tube thermal currents.
//! 7. Equatorial GoTo hand controller with polar-error pointing realism and shortest-arc slewing.

use das_entity::{World, component};
use das_math::{Quat, Random, Vec3, cos, exp, powf, sin, sin_cos};
use std::f32::consts::{PI, TAU};

pub const DEG: f32 = PI / 180.0;
pub const ARCMIN_RAD: f32 = DEG / 60.0;
pub const RAD_TO_ARCMIN: f32 = (180.0 / PI) * 60.0;
pub const GRAVITY_M_S2: f32 = 9.81;

/// Tube and eyepiece part kinds matching `items.rs`.
pub const TUBE_BIG_TUB_8: u32 = 1;
pub const TUBE_LARKSPUR_80: u32 = 10;
pub const TUBE_BURROW_127: u32 = 15;
pub const TUBE_MERIDIAN_8: u32 = 16;
pub const EYEPIECE_32: u32 = 3;
pub const EYEPIECE_9: u32 = 4;
pub const EYEPIECE_40: u32 = 18;
pub const EYEPIECE_20: u32 = 19;
pub const EYEPIECE_13: u32 = 20;
pub const EYEPIECE_6: u32 = 21;

// ---- 1. Finder scope alignment constants -------------------------------------------------------
/// Initial finder misalignment when newly fitted (`0.75°` = `45'` combined 3-4-5 offset).
pub const INIT_FINDER_ERR_DEG: f32 = 0.75;
pub const INIT_FINDER_X_RAD: f32 = 0.60 * DEG;
pub const INIT_FINDER_Y_RAD: f32 = -0.45 * DEG;
pub const FINDER_ALIGN_TOLERANCE_ARCMIN: f32 = 4.0;
pub const FINDER_MAX_OFFSET_RAD: f32 = 4.0 * DEG;
pub const FINDER_COARSE_STEP_RAD: f32 = 6.0 * ARCMIN_RAD;
pub const FINDER_FINE_STEP_RAD: f32 = 1.0 * ARCMIN_RAD;

// ---- 2. Newtonian primary mirror collimation constants -----------------------------------------
pub const COLLIM_TOLERANCE_ARCMIN: f32 = 0.8;
pub const COLLIM_MAX_ARCMIN: f32 = 25.0;
pub const COLLIM_COARSE_STEP_ARCMIN: f32 = 1.5;
pub const COLLIM_FINE_STEP_ARCMIN: f32 = 0.2;
pub const COLLIM_KNOB_COUNT: usize = 3;
/// Primary mirror tilt step in arcminutes per 1/8 turn (`E` CW / `X` CCW) of one rear collimation knob.
pub const COLLIM_KNOB_STEP_ARCMIN: f32 = 0.9;
/// Neutral offset encoding 0 turns inside `u8` (`128` = 0 steps, `104..=152` = `±24` eighth-turns).
pub const COLLIM_KNOB_ZERO: u8 = 128;
/// Maximum ±3 full turns (`±24` eighth-turn clicks) of physical rear knob thread travel.
pub const COLLIM_KNOB_MAX_STEPS: i32 = 24;
const COLLIM_COMA_ARCSEC_PER_ARCMIN: f32 = 0.65;
const COLLIM_DEFOCUS_QUAD_ARCSEC: f32 = 0.04;

// ---- 3. DEC saddle balance, lock screws, bump & tripod clash constants -------------------------
pub const DEC_SLIDE_MIN_M: f32 = -0.08;
pub const DEC_SLIDE_MAX_M: f32 = 0.08;
pub const DEC_SLIDE_FINE_SCALE: f32 = 0.2;
pub const DEC_BALANCE_TOLERANCE_NM: f32 = 0.18;
const LARKSPUR_MASS_KG: f32 = 3.2;
const LARKSPUR_CG_M: f32 = 0.035;
const BIG_TUB_MASS_KG: f32 = 9.5;
const BIG_TUB_CG_M: f32 = -0.020;
const FINDER_MASS_KG: f32 = 0.48;
const BARLOW_MASS_KG: f32 = 0.16;
const EYEPIECE_MASS_KG: f32 = 0.14;
const BAHTINOV_MASS_KG: f32 = 0.22;
const DIAGONAL_MASS_KG: f32 = 0.19;
const CMOS_CAMERA_MASS_KG: f32 = 0.42;

pub const LOCK_SCREWS_TOTAL: u8 = 4;
pub const TRIPOD_BUMP_THRESHOLD_MPS: f32 = 0.6;
pub const POLAR_BUMP_MAX_DEG: f32 = 10.0;

// ---- 4. Eyepiece optical filter constants ------------------------------------------------------
pub const FILTER_NONE: u8 = 0;
pub const FILTER_MOON: u8 = 1;
pub const FILTER_UHC: u8 = 2;

// ---- 5 & 6. Thermal cooldown, dew & atmospheric seeing constants -------------------------------
/// Warm shed excess temperature above cold Colorado night air (`+6.5°C`), `tau = 180 s`.
pub const SHED_WARM_DELTA_C: f32 = 6.5;
pub const THERMAL_TAU_S: f32 = 180.0;
pub const THERMAL_WARMUP_TAU_S: f32 = 240.0;
pub const THERMAL_SEEING_ARCSEC_PER_C: f32 = 0.28;
pub const DEW_BUILDUP_RATE_PER_S: f32 = 1.0 / 7200.0;
pub const DEW_CLEAR_CAPPED_RATE_PER_S: f32 = 1.0 / 600.0;
pub const DEW_CLEAR_INDOORS_RATE_PER_S: f32 = 1.0 / 120.0;
pub const ZENITH_SEEING_ARCSEC: f32 = 0.9;
pub const AIRMASS_MIN_SIN_ALT: f32 = 0.12;
const KOLMOGOROV_EXPONENT: f32 = 0.56;
/// Atmospheric airmass seeing power-law exponent `sec(z)^0.6` used by weather-aware seeing.
pub const AIRMASS_SEEING_EXPONENT: f32 = 0.6;

/// Atmospheric weather condition seeing FWHM at zenith (`Antoniadi I–IV`, arcseconds).
pub const fn weather_seeing_arcsec(weather: u8) -> f32 {
    match weather {
        0 => 0.7, // Crystal (Antoniadi I)
        1 => 1.2, // Good (Antoniadi II, default)
        2 => 2.1, // Average (Antoniadi III)
        3 => 3.4, // Poor (Antoniadi IV)
        _ => 1.2,
    }
}

/// Atmospheric sky transparency fraction in `(0, 1]` for a `WeatherMode` code (`0..=3`).
pub const fn weather_transparency(weather: u8) -> f32 {
    match weather {
        0 => 0.96, // Crystal
        1 => 0.88, // Good
        2 => 0.78, // Average
        3 => 0.62, // Poor
        _ => 0.88,
    }
}

/// Multiplicative humidity / dew-rate scale factor for a `WeatherMode` code (`0..=3`).
/// Humid/poor nights drive faster outdoor dew buildup on uncapped objectives and correctors.
pub const fn weather_humidity_scale(weather: u8) -> f32 {
    match weather {
        0 => 0.65, // Crystal (dry mountain air)
        1 => 1.00, // Good (baseline)
        2 => 1.45, // Average (moderate humidity)
        3 => 2.40, // Poor (damp / fast dew)
        _ => 1.00,
    }
}

// ---- 7. GoTo hand controller constants ---------------------------------------------------------
pub const GOTO_IDLE: u8 = 0;
pub const GOTO_SLEWING: u8 = 1;
pub const GOTO_ARRIVED: u8 = 2;
pub const GOTO_OBSTRUCTED: u8 = 3;
pub const GOTO_ABORTED: u8 = 4;
pub const GOTO_UNBALANCED: u8 = 5;

pub const GOTO_SLEW_RATE_DEG_S: f32 = 8.0;
pub const GOTO_SLEW_RATE_RAD_S: f32 = GOTO_SLEW_RATE_DEG_S * DEG;
/// Fast GoTo slew speed on the classic German Equatorial mount (`18.0°/s`).
pub const EQ_GOTO_SLEW_RATE_DEG_S: f32 = 18.0;
/// Faster zero-backlash GoTo slew speed on the strain-wave harmonic equatorial mount (`24.0°/s`).
pub const HARMONIC_GOTO_SLEW_RATE_DEG_S: f32 = 24.0;
pub const GOTO_ARRIVE_TOL_RAD: f32 = 1e-4;
pub const GOTO_MIN_ALT_RAD: f32 = -4.0 * DEG;
pub const GOTO_MAX_ALT_RAD: f32 = 89.5 * DEG;

component! {
    /// Replicated optical and mechanical observatory state for a telescope rig.
    /// Fixed-size `f32`/`u8`/`bool`/`u16` layout with zero internal or trailing padding.
    pub struct RigOptics: nearby {
        finder_x_rad: f32 = INIT_FINDER_X_RAD,
        finder_y_rad: f32 = INIT_FINDER_Y_RAD,
        collim_x_arcmin: f32 = 0.0,
        collim_y_arcmin: f32 = 0.0,
        dec_slide_m: f32 = 0.0,
        mirror_delta_c: f32 = SHED_WARM_DELTA_C,
        dew_fraction: f32 = 0.0,
        goto_target_az: f32 = 0.0,
        goto_target_alt: f32 = 0.0,
        polar_bump_az_deg: f32 = 0.0,
        polar_bump_alt_deg: f32 = 0.0,
        lock_screws: u8 = 0,
        filter_32: u8 = FILTER_NONE,
        filter_9: u8 = FILTER_NONE,
        filter_40: u8 = FILTER_NONE,
        filter_20: u8 = FILTER_NONE,
        filter_13: u8 = FILTER_NONE,
        filter_6: u8 = FILTER_NONE,
        goto_status: u8 = GOTO_IDLE,
        goto_plugged: bool = false,
        goto_active: bool = false,
        cap_on: bool = true,
        indoors: bool = true,
        spare: u8 = 0,
        collim_knob_0: u8 = COLLIM_KNOB_ZERO,
        collim_knob_1: u8 = COLLIM_KNOB_ZERO,
        collim_knob_2: u8 = COLLIM_KNOB_ZERO,
    }
}

/// Optical transmission and contrast properties for a threaded eyepiece filter.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FilterEffect {
    pub moon_transmission: f32,
    pub star_transmission: f32,
    pub sky_glow_transmission: f32,
    pub nebula_contrast_boost: f32,
    pub tint: Vec3,
}

/// Register the `RigOptics` component with a `World`.
pub fn register(world: &mut World) {
    world.register::<RigOptics>();
}

/// True for Newtonian reflectors (`Big Tub 8`) whose primary mirror requires collimation.
pub const fn is_newtonian(tube_kind: u32) -> bool {
    tube_kind == TUBE_BIG_TUB_8
}

/// Optical transmission and emission-nebula contrast profile for a filter code.
pub const fn filter_effect(filter: u8) -> FilterEffect {
    match filter {
        FILTER_MOON => FilterEffect {
            moon_transmission: 0.25,
            star_transmission: 0.25,
            sky_glow_transmission: 0.25,
            nebula_contrast_boost: 1.0,
            tint: Vec3::new(0.95, 0.97, 1.0),
        },
        FILTER_UHC => FilterEffect {
            moon_transmission: 0.35,
            star_transmission: 0.55,
            sky_glow_transmission: 0.22,
            nebula_contrast_boost: 2.6,
            tint: Vec3::new(0.76, 1.0, 0.96),
        },
        _ => FilterEffect {
            moon_transmission: 1.0,
            star_transmission: 1.0,
            sky_glow_transmission: 1.0,
            nebula_contrast_boost: 1.0,
            tint: Vec3::new(1.0, 1.0, 1.0),
        },
    }
}

/// Drawtube focal-plane shift in millimetres introduced by a threaded glass filter.
pub const fn filter_focus_shift_mm(filter: u8) -> f32 {
    if filter == FILTER_MOON || filter == FILTER_UHC { 0.15 } else { 0.0 }
}

/// Plane-parallel atmospheric airmass `1 / sin(alt).max(0.12)` (`1.0` at zenith, `8.33` at horizon).
pub fn airmass(altitude_rad: f32) -> f32 {
    1.0 / sin(altitude_rad.clamp(0.0, PI * 0.5)).max(AIRMASS_MIN_SIN_ALT)
}

/// Combined atmospheric + tube thermal-current seeing FWHM in arcseconds.
/// Crisp `0.9"` near zenith once equilibrated, worsening toward `~2.8"` low near the horizon.
pub fn seeing_arcsec(altitude_rad: f32, mirror_delta_c: f32) -> f32 {
    seeing_arcsec_at_site(altitude_rad, mirror_delta_c, 1.6)
}

/// Site-aware atmospheric + tube thermal-current seeing FWHM in arcseconds.
/// Scales zenith seeing linearly from the `1.6"` Boulder backyard baseline down to
/// `0.65"` laminar sub-arcsecond summit air at `MountainObservatory`.
pub fn seeing_arcsec_at_site(altitude_rad: f32, mirror_delta_c: f32, site_seeing_arcsec: f32) -> f32 {
    let site_scale = (site_seeing_arcsec / 1.6).clamp(0.35, 2.0);
    let atm = (ZENITH_SEEING_ARCSEC * site_scale) * powf(airmass(altitude_rad), KOLMOGOROV_EXPONENT);
    let thermal = mirror_delta_c.abs() * THERMAL_SEEING_ARCSEC_PER_C;
    (atm * atm + thermal * thermal).sqrt()
}

/// Weather- and site-aware atmospheric + tube thermal-current seeing FWHM in arcseconds.
/// Combines site baseline (`site_seeing_arcsec`), atmospheric weather condition (`weather`:
/// `0=Crystal`, `1=Good`, `2=Average`, `3=Poor`), Kolmogorov airmass `sec(z)^0.6`, and tube
/// thermal delta (`mirror_delta_c`).
pub fn seeing_arcsec_with_weather(
    altitude_rad: f32,
    mirror_delta_c: f32,
    site_seeing_arcsec: f32,
    weather: u8,
) -> f32 {
    let site_scale = (site_seeing_arcsec / 1.6).clamp(0.35, 2.0);
    let weather_base = weather_seeing_arcsec(weather);
    let atm = (weather_base * site_scale) * powf(airmass(altitude_rad), AIRMASS_SEEING_EXPONENT);
    let thermal = mirror_delta_c.abs() * THERMAL_SEEING_ARCSEC_PER_C;
    (atm * atm + thermal * thermal).sqrt()
}

/// Shortest signed angular difference `to - from` wrapped into `(-π, π]`.
pub fn shortest_angle_diff(from_rad: f32, to_rad: f32) -> f32 {
    (to_rad - from_rad + PI).rem_euclid(TAU) - PI
}

/// Clamps a 2D vector `(x, y)` inside a disc of radius `limit`.
fn clamp_disc(x: &mut f32, y: &mut f32, limit: f32) {
    let r = (*x * *x + *y * *y).sqrt();
    if r > limit {
        let s = limit / r;
        *x *= s;
        *y *= s;
    }
}

/// Shortest Euclidean distance between two 3D line segments `[p1, q1]` and `[p2, q2]`.
fn segment_distance(p1: Vec3, q1: Vec3, p2: Vec3, q2: Vec3) -> f32 {
    let (d1, d2, r) = (q1 - p1, q2 - p2, p1 - p2);
    let (a, e, f) = (d1.dot(d1), d2.dot(d2), d2.dot(r));
    if a <= 1e-12 && e <= 1e-12 {
        return r.length();
    }
    let (s, t) = if a <= 1e-12 {
        (0.0, (f / e).clamp(0.0, 1.0))
    } else {
        let c = d1.dot(r);
        if e <= 1e-12 {
            ((-c / a).clamp(0.0, 1.0), 0.0)
        } else {
            let b = d1.dot(d2);
            let denom = a * e - b * b;
            let mut s = if denom > 1e-9 { ((b * f - c * e) / denom).clamp(0.0, 1.0) } else { 0.0 };
            let mut t = (b * s + f) / e;
            if t < 0.0 {
                t = 0.0;
                s = (-c / a).clamp(0.0, 1.0);
            } else if t > 1.0 {
                t = 1.0;
                s = ((b - c) / a).clamp(0.0, 1.0);
            }
            (s, t)
        }
    };
    ((p1 + d1 * s) - (p2 + d2 * t)).length()
}

/// Detects whether aiming a German equatorial mount at `(az_rad, alt_rad)` without a meridian flip
/// would physically collide the rear optical tube with the central tripod pier or one of the 3
/// splayed steel tripod legs (North `0°`, ESE `120°`, WSW `240°`).
pub fn check_tripod_clash(az_rad: f32, alt_rad: f32, is_equatorial: bool) -> bool {
    if !is_equatorial {
        return alt_rad < -15.0 * DEG;
    }
    if alt_rad < -8.0 * DEG {
        return true;
    }
    let (sin_az, cos_az) = sin_cos(az_rad);
    let (sin_alt, cos_alt) = sin_cos(alt_rad.clamp(-PI * 0.5, PI * 0.5));
    let dir = Vec3::new(sin_az * cos_alt, sin_alt, -cos_az * cos_alt);

    let saddle = Vec3::new(0.0, 1.18, -0.06);
    let tube_front = saddle + dir * 0.40;
    let tube_rear = saddle - dir * 0.52;
    let tube_r = 0.075;
    if tube_rear.y < 0.06 || tube_front.y < 0.06 {
        return true;
    }
    if segment_distance(tube_front, tube_rear, Vec3::new(0.0, 0.92, 0.0), Vec3::ZERO) < tube_r + 0.045 {
        return true;
    }
    for i in 0..3 {
        let (ls, lc) = sin_cos((i as f32) * (TAU / 3.0));
        let top = Vec3::new(0.09 * ls, 0.88, -0.09 * lc);
        let foot = Vec3::new(0.56 * ls, 0.0, -0.56 * lc);
        if segment_distance(tube_front, tube_rear, top, foot) < tube_r + 0.032 {
            return true;
        }
    }
    false
}

/// `(total_mass_kg, base_moment_kg_m)` at `dec_slide_m == 0` (`+` front-heavy, `-` eyepiece-heavy).
fn dec_mass_and_moment_full(
    tube_kind: u32,
    has_finder: bool,
    has_barlow: bool,
    has_eyepiece: bool,
    has_bahtinov: bool,
    has_diagonal: bool,
    has_camera: bool,
) -> (f32, f32) {
    let (tube_mass, tube_cg, finder_arm, barlow_arm, ep_arm, ep_shift, mask_arm, diag_arm, cam_arm) =
        if is_newtonian(tube_kind) {
            (BIG_TUB_MASS_KG, BIG_TUB_CG_M, 0.36, 0.44, 0.44, 0.06, 0.58, 0.44, 0.46)
        } else if tube_kind == TUBE_BURROW_127 {
            // Burrow 127 mm Mak-Cass
            (3.6, 0.015, -0.10, -0.18, -0.22, -0.05, 0.18, -0.20, -0.23)
        } else if tube_kind == TUBE_MERIDIAN_8 {
            // Meridian 8" SCT
            (5.7, 0.010, -0.12, -0.21, -0.25, -0.05, 0.22, -0.23, -0.26)
        } else {
            // Larkspur 80 mm ED refractor
            (LARKSPUR_MASS_KG, LARKSPUR_CG_M, -0.22, -0.38, -0.38, -0.06, 0.39, -0.39, -0.41)
        };
    let mut mass = tube_mass;
    let mut moment = tube_mass * tube_cg;
    if has_finder {
        mass += FINDER_MASS_KG;
        moment += FINDER_MASS_KG * finder_arm;
    }
    if has_diagonal {
        mass += DIAGONAL_MASS_KG;
        moment += DIAGONAL_MASS_KG * diag_arm;
    }
    if has_barlow {
        mass += BARLOW_MASS_KG;
        moment += BARLOW_MASS_KG * barlow_arm;
    }
    if has_eyepiece {
        mass += EYEPIECE_MASS_KG;
        moment += EYEPIECE_MASS_KG * if has_barlow { ep_arm + ep_shift } else { ep_arm };
    }
    if has_camera {
        mass += CMOS_CAMERA_MASS_KG;
        moment += CMOS_CAMERA_MASS_KG * if has_barlow { cam_arm + ep_shift } else { cam_arm };
    }
    if has_bahtinov {
        mass += BAHTINOV_MASS_KG;
        moment += BAHTINOV_MASS_KG * mask_arm;
    }
    (mass, moment)
}

impl RigOptics {
    /// Fully equilibrated, aligned, locked outdoor observatory baseline.
    pub fn equilibrated() -> Self {
        Self {
            finder_x_rad: 0.0,
            finder_y_rad: 0.0,
            mirror_delta_c: 0.0,
            lock_screws: LOCK_SCREWS_TOTAL,
            cap_on: false,
            indoors: false,
            ..Self::default()
        }
    }

    // ---- 1. Finder scope alignment -------------------------------------------------------------

    /// Sets a realistic initial `0.75°` off-axis misalignment when clipping on a finder scope.
    pub fn fit_finder(&mut self, seed: u64) {
        let mut rng = Random::new(seed);
        let (s, c) = sin_cos(rng.between(0.0, TAU));
        let err = INIT_FINDER_ERR_DEG * DEG;
        self.finder_x_rad = c * err;
        self.finder_y_rad = s * err;
    }

    /// Disturbs finder alignment after a hard knock or drop (`severity` in `0.0..=2.0`).
    pub fn knock_finder(&mut self, seed: u64, severity: f32) {
        let sev = severity.clamp(0.0, 2.0);
        if sev <= 0.0 {
            return;
        }
        let mut rng = Random::new(seed);
        let (s, c) = sin_cos(rng.between(0.0, TAU));
        let kick = (0.35 + 0.85 * rng.unit()) * sev * DEG;
        self.finder_x_rad += c * kick;
        self.finder_y_rad += s * kick;
        clamp_disc(&mut self.finder_x_rad, &mut self.finder_y_rad, FINDER_MAX_OFFSET_RAD);
    }

    /// Turns the finder bracket thumbscrews smoothly (`fine` for precision centering).
    pub fn adjust_finder(&mut self, dx: f32, dy: f32, fine: bool) {
        let step = if fine { FINDER_FINE_STEP_RAD } else { FINDER_COARSE_STEP_RAD };
        self.finder_x_rad += dx * step;
        self.finder_y_rad += dy * step;
        clamp_disc(&mut self.finder_x_rad, &mut self.finder_y_rad, FINDER_MAX_OFFSET_RAD);
    }

    pub fn finder_error_rad(&self) -> f32 {
        (self.finder_x_rad * self.finder_x_rad + self.finder_y_rad * self.finder_y_rad).sqrt()
    }

    pub fn finder_error_arcmin(&self) -> f32 {
        self.finder_error_rad() * RAD_TO_ARCMIN
    }

    /// True when the finder optical axis sits within `< 4.0'` of the main telescope axis.
    pub fn is_finder_aligned(&self) -> bool {
        self.finder_error_arcmin() < FINDER_ALIGN_TOLERANCE_ARCMIN
    }

    /// Applies `(finder_x_rad, finder_y_rad)` misalignment to the main tube rotation.
    pub fn apply_finder_offset(&self, tube_turn: Quat) -> Quat {
        let local = Quat::around(Vec3::Y, -self.finder_x_rad) * Quat::around(Vec3::X, self.finder_y_rad);
        (tube_turn * local).normalized()
    }

    // ---- 2. Newtonian primary mirror collimation -----------------------------------------------

    /// Disturbs `Big Tub 8`'s primary mirror alignment from a drop or bump.
    pub fn knock_collimation(&mut self, seed: u64, severity: f32) {
        let sev = severity.clamp(0.0, 2.0);
        if sev <= 0.0 {
            return;
        }
        let mut rng = Random::new(seed);
        let (s, c) = sin_cos(rng.between(0.0, TAU));
        let kick = (4.5 + 8.5 * rng.unit()) * sev;
        self.collim_x_arcmin += c * kick;
        self.collim_y_arcmin += s * kick;
        clamp_disc(&mut self.collim_x_arcmin, &mut self.collim_y_arcmin, COLLIM_MAX_ARCMIN);
    }

    /// Adjusts primary mirror collimation screws (holding `R + WASD` at the eyepiece).
    pub fn adjust_collimation(&mut self, dx: f32, dy: f32, fine: bool) {
        let step = if fine { COLLIM_FINE_STEP_ARCMIN } else { COLLIM_COARSE_STEP_ARCMIN };
        self.collim_x_arcmin += dx * step;
        self.collim_y_arcmin += dy * step;
        clamp_disc(&mut self.collim_x_arcmin, &mut self.collim_y_arcmin, COLLIM_MAX_ARCMIN);
    }

    /// Physical 1/8-turn step count for rear `Big Tub 8` collimation knob `index` (`0..3`, spaced `120°`).
    pub fn collim_knob_steps(&self, index: usize) -> i32 {
        let raw = match index {
            0 => self.collim_knob_0,
            1 => self.collim_knob_1,
            2 => self.collim_knob_2,
            _ => COLLIM_KNOB_ZERO,
        };
        i32::from(raw) - i32::from(COLLIM_KNOB_ZERO)
    }

    /// All 3 rear collimation knob 1/8-turn step counts as an array.
    pub fn collim_knob_steps_array(&self) -> [i32; COLLIM_KNOB_COUNT] {
        [self.collim_knob_steps(0), self.collim_knob_steps(1), self.collim_knob_steps(2)]
    }

    /// Cumulative turns (`steps * 0.125`) of rear collimation knob `index` (`0..3`).
    pub fn collim_knob_turns(&self, index: usize) -> f32 {
        (self.collim_knob_steps(index) as f32) * 0.125
    }

    /// Turn one of the 3 rear `Big Tub 8` primary mirror collimation knobs (`0°`, `120°`, `240°`)
    /// by `+1/8` turn CW (`cw = true`, `E`) or `-1/8` turn CCW (`cw = false`, `X`), updating
    /// `(collim_x_arcmin, collim_y_arcmin)` along its exact 120° unit vector.
    pub fn turn_collim_knob(&mut self, index: usize, cw: bool) -> bool {
        let cur = self.collim_knob_steps(index);
        let next = (cur + if cw { 1 } else { -1 }).clamp(-COLLIM_KNOB_MAX_STEPS, COLLIM_KNOB_MAX_STEPS);
        if next == cur {
            return false;
        }
        let encoded = (next + i32::from(COLLIM_KNOB_ZERO)) as u8;
        match index {
            0 => self.collim_knob_0 = encoded,
            1 => self.collim_knob_1 = encoded,
            2 => self.collim_knob_2 = encoded,
            _ => return false,
        }
        let angle = (index as f32) * (120.0 * DEG);
        let (s, c) = sin_cos(angle);
        let sign = if cw { 1.0 } else { -1.0 };
        self.collim_x_arcmin += sign * COLLIM_KNOB_STEP_ARCMIN * c;
        self.collim_y_arcmin += sign * COLLIM_KNOB_STEP_ARCMIN * s;
        clamp_disc(&mut self.collim_x_arcmin, &mut self.collim_y_arcmin, COLLIM_MAX_ARCMIN);
        true
    }

    pub fn collim_error_arcmin(&self) -> f32 {
        (self.collim_x_arcmin * self.collim_x_arcmin + self.collim_y_arcmin * self.collim_y_arcmin).sqrt()
    }

    /// True when the Newtonian primary mirror is within the `< 0.8'` diffraction-limited zone.
    pub fn is_collimated(&self) -> bool {
        self.collim_error_arcmin() < COLLIM_TOLERANCE_ARCMIN
    }

    /// Off-axis coma and asymmetric defocus blur in arcseconds. Only affects Newtonian reflectors
    /// (`TUBE_BIG_TUB_8`); ED refractors (`TUBE_LARKSPUR_80`) are factory-collimated (`0.0"`).
    pub fn collimation_blur_arcsec(&self, tube_kind: u32) -> f32 {
        if !is_newtonian(tube_kind) {
            return 0.0;
        }
        let excess = (self.collim_error_arcmin() - COLLIM_TOLERANCE_ARCMIN).max(0.0);
        if excess <= 0.0 {
            return 0.0;
        }
        excess * COLLIM_COMA_ARCSEC_PER_ARCMIN + excess * excess * COLLIM_DEFOCUS_QUAD_ARCSEC
    }

    /// Normalized `[-1, 1]` secondary-shadow offset for defocused star-test collimation rendering.
    pub fn collimation_donut_offset(&self, tube_kind: u32) -> (f32, f32) {
        if !is_newtonian(tube_kind) {
            return (0.0, 0.0);
        }
        (
            (self.collim_x_arcmin / COLLIM_MAX_ARCMIN).clamp(-1.0, 1.0),
            (self.collim_y_arcmin / COLLIM_MAX_ARCMIN).clamp(-1.0, 1.0),
        )
    }

    // ---- 3. DEC saddle balance, lock screws & tripod bump --------------------------------------

    /// Front-vs-back torque around the declination saddle in `N·m` (`> 0` front-heavy,
    /// `< 0` eyepiece-heavy for refractors), including optional star diagonal & cooled CMOS camera.
    #[allow(clippy::too_many_arguments)]
    pub fn dec_torque_nm_full(
        &self,
        tube_kind: u32,
        has_finder: bool,
        has_barlow: bool,
        has_eyepiece: bool,
        has_bahtinov: bool,
        has_diagonal: bool,
        has_camera: bool,
    ) -> f32 {
        let (mass, moment) = dec_mass_and_moment_full(
            tube_kind,
            has_finder,
            has_barlow,
            has_eyepiece,
            has_bahtinov,
            has_diagonal,
            has_camera,
        );
        (moment + mass * self.dec_slide_m) * GRAVITY_M_S2
    }

    /// Front-vs-back torque around the declination saddle in `N·m` (`> 0` front-heavy,
    /// `< 0` eyepiece-heavy for refractors).
    pub fn dec_torque_nm(
        &self,
        tube_kind: u32,
        has_finder: bool,
        has_barlow: bool,
        has_eyepiece: bool,
        has_bahtinov: bool,
    ) -> f32 {
        self.dec_torque_nm_full(tube_kind, has_finder, has_barlow, has_eyepiece, has_bahtinov, false, false)
    }

    /// Exact Vixen dovetail slide position in `-0.08..=0.08` m that zeroes DEC torque,
    /// including optional star diagonal & cooled CMOS camera.
    pub fn ideal_dec_slide_m_full(
        tube_kind: u32,
        has_finder: bool,
        has_barlow: bool,
        has_eyepiece: bool,
        has_bahtinov: bool,
        has_diagonal: bool,
        has_camera: bool,
    ) -> f32 {
        let (mass, moment) = dec_mass_and_moment_full(
            tube_kind,
            has_finder,
            has_barlow,
            has_eyepiece,
            has_bahtinov,
            has_diagonal,
            has_camera,
        );
        (-moment / mass.max(0.01)).clamp(DEC_SLIDE_MIN_M, DEC_SLIDE_MAX_M)
    }

    /// Exact Vixen dovetail slide position in `-0.08..=0.08` m that zeroes DEC torque.
    pub fn ideal_dec_slide_m(
        tube_kind: u32,
        has_finder: bool,
        has_barlow: bool,
        has_eyepiece: bool,
        has_bahtinov: bool,
    ) -> f32 {
        Self::ideal_dec_slide_m_full(
            tube_kind,
            has_finder,
            has_barlow,
            has_eyepiece,
            has_bahtinov,
            false,
            false,
        )
    }

    /// Slides the tube forward (`+`) or backward (`-`) in the Vixen dovetail clamp.
    pub fn slide_saddle(&mut self, delta_m: f32, fine: bool) -> f32 {
        let scale = if fine { DEC_SLIDE_FINE_SCALE } else { 1.0 };
        self.dec_slide_m = (self.dec_slide_m + delta_m * scale).clamp(DEC_SLIDE_MIN_M, DEC_SLIDE_MAX_M);
        self.dec_slide_m
    }

    /// True when DEC saddle torque imbalance is within `±0.18 N·m`, including diagonal & CMOS camera.
    #[allow(clippy::too_many_arguments)]
    pub fn is_dec_balanced_full(
        &self,
        tube_kind: u32,
        has_finder: bool,
        has_barlow: bool,
        has_eyepiece: bool,
        has_bahtinov: bool,
        has_diagonal: bool,
        has_camera: bool,
    ) -> bool {
        self.dec_torque_nm_full(
            tube_kind,
            has_finder,
            has_barlow,
            has_eyepiece,
            has_bahtinov,
            has_diagonal,
            has_camera,
        )
        .abs()
            <= DEC_BALANCE_TOLERANCE_NM
    }

    /// True when DEC saddle torque imbalance is within `±0.18 N·m`.
    pub fn is_dec_balanced(
        &self,
        tube_kind: u32,
        has_finder: bool,
        has_barlow: bool,
        has_eyepiece: bool,
        has_bahtinov: bool,
    ) -> bool {
        self.dec_torque_nm(tube_kind, has_finder, has_barlow, has_eyepiece, has_bahtinov).abs()
            <= DEC_BALANCE_TOLERANCE_NM
    }

    pub fn tighten_screw(&mut self) -> u8 {
        self.lock_screws = (self.lock_screws + 1).min(LOCK_SCREWS_TOTAL);
        self.lock_screws
    }

    pub fn loosen_screw(&mut self) -> u8 {
        self.lock_screws = self.lock_screws.saturating_sub(1);
        self.lock_screws
    }

    pub fn screws_tight(&self) -> u8 {
        self.lock_screws.min(LOCK_SCREWS_TOTAL)
    }

    pub fn are_screws_tight(&self) -> bool {
        self.screws_tight() == LOCK_SCREWS_TOTAL
    }

    /// Applies mount-head slip `(d_az_deg, d_alt_deg)` when a tube is loaded with loose screws.
    pub fn apply_loose_screw_slip(&mut self, seed: u64) -> (f32, f32) {
        if self.are_screws_tight() {
            return (0.0, 0.0);
        }
        let loose_frac = f32::from(LOCK_SCREWS_TOTAL - self.screws_tight()) / f32::from(LOCK_SCREWS_TOTAL);
        let mut rng = Random::new(seed);
        let d_az = (if rng.chance(0.5) { 1.0 } else { -1.0 }) * (1.2 + 2.4 * rng.unit()) * loose_frac;
        let d_alt = (if rng.chance(0.5) { 1.0 } else { -1.0 }) * (0.6 + 1.4 * rng.unit()) * loose_frac;
        self.add_polar_bump(d_az, d_alt);
        if self.goto_active {
            self.goto_status = GOTO_ABORTED;
        }
        self.goto_active = false;
        (d_az, d_alt)
    }

    /// Perturbs polar alignment `(d_az_deg, d_alt_deg)` when a player walks into the tripod.
    pub fn apply_tripod_bump(&mut self, impulse_mps: f32) -> (f32, f32) {
        if impulse_mps < TRIPOD_BUMP_THRESHOLD_MPS {
            return (0.0, 0.0);
        }
        let excess = (impulse_mps - TRIPOD_BUMP_THRESHOLD_MPS).min(4.0);
        let d_az = 0.22 * excess + 0.08 * excess * excess;
        let d_alt = -(0.11 * excess + 0.03 * excess * excess);
        self.add_polar_bump(d_az, d_alt);
        if impulse_mps >= 1.0 {
            if self.goto_active {
                self.goto_status = GOTO_ABORTED;
            }
            self.goto_active = false;
        }
        (d_az, d_alt)
    }

    fn add_polar_bump(&mut self, d_az_deg: f32, d_alt_deg: f32) {
        self.polar_bump_az_deg =
            (self.polar_bump_az_deg + d_az_deg).clamp(-POLAR_BUMP_MAX_DEG, POLAR_BUMP_MAX_DEG);
        self.polar_bump_alt_deg =
            (self.polar_bump_alt_deg + d_alt_deg).clamp(-POLAR_BUMP_MAX_DEG, POLAR_BUMP_MAX_DEG);
    }

    pub fn polar_bump_error_deg(&self) -> f32 {
        (self.polar_bump_az_deg * self.polar_bump_az_deg + self.polar_bump_alt_deg * self.polar_bump_alt_deg)
            .sqrt()
    }

    pub fn clear_polar_bump(&mut self) {
        self.polar_bump_az_deg = 0.0;
        self.polar_bump_alt_deg = 0.0;
    }

    // ---- 4. Eyepiece optical filters -----------------------------------------------------------

    /// A physical filter follows its eyepiece across swaps and can only be fitted once.
    pub fn set_filter(&mut self, eyepiece_kind: u32, filter: u8) -> bool {
        if filter > FILTER_UHC {
            return false;
        }
        let mut slots = [
            (EYEPIECE_40, &mut self.filter_40),
            (EYEPIECE_32, &mut self.filter_32),
            (EYEPIECE_20, &mut self.filter_20),
            (EYEPIECE_13, &mut self.filter_13),
            (EYEPIECE_9, &mut self.filter_9),
            (EYEPIECE_6, &mut self.filter_6),
        ];
        let Some(index) = slots.iter().position(|(kind, _)| *kind == eyepiece_kind) else {
            return false;
        };
        for (_, slot) in &mut slots {
            if **slot == filter {
                **slot = FILTER_NONE;
            }
        }
        *slots[index].1 = filter;
        true
    }

    pub fn filter_for(&self, eyepiece_kind: u32) -> u8 {
        match eyepiece_kind {
            EYEPIECE_40 => self.filter_40,
            EYEPIECE_32 => self.filter_32,
            EYEPIECE_20 => self.filter_20,
            EYEPIECE_13 => self.filter_13,
            EYEPIECE_9 => self.filter_9,
            EYEPIECE_6 => self.filter_6,
            _ => FILTER_NONE,
        }
    }

    pub fn active_filter_effect(&self, eyepiece_kind: u32) -> FilterEffect {
        filter_effect(self.filter_for(eyepiece_kind))
    }

    // ---- 5 & 6. Thermal cooldown, dew buildup & seeing -----------------------------------------

    /// Tube-current seeing shimmer in arcseconds caused by `mirror_delta_c`.
    pub fn thermal_seeing_arcsec(&self) -> f32 {
        self.mirror_delta_c.abs() * THERMAL_SEEING_ARCSEC_PER_C
    }

    /// Multiplicative image contrast factor in `0.35..=1.0` degraded by optical dew haze.
    pub fn dew_contrast_factor(&self) -> f32 {
        1.0 - 0.65 * self.dew_fraction.clamp(0.0, 1.0)
    }

    /// Advances mirror thermal equilibration and objective/secondary dew state by `dt` seconds
    /// using baseline `Good` weather humidity (`1.0×`).
    pub fn tick_environment(&mut self, dt: f32, outdoors: bool, cap_on: bool) {
        self.tick_environment_with_weather(dt, outdoors, cap_on, 1);
    }

    /// Advances mirror thermal equilibration and objective/secondary dew state by `dt` seconds,
    /// scaling outdoor dew buildup by `weather_humidity_scale(weather)`.
    pub fn tick_environment_with_weather(&mut self, dt: f32, outdoors: bool, cap_on: bool, weather: u8) {
        if dt <= 0.0 {
            return;
        }
        self.indoors = !outdoors;
        self.cap_on = cap_on;
        if outdoors {
            self.mirror_delta_c *= exp(-dt / THERMAL_TAU_S);
            if self.mirror_delta_c.abs() < 1e-6 {
                self.mirror_delta_c = 0.0;
            }
        } else {
            let decay = exp(-dt / THERMAL_WARMUP_TAU_S);
            self.mirror_delta_c = SHED_WARM_DELTA_C - (SHED_WARM_DELTA_C - self.mirror_delta_c) * decay;
        }
        let dew_delta = if outdoors && !cap_on {
            let cool = 1.0 - 0.5 * (self.mirror_delta_c / SHED_WARM_DELTA_C).clamp(0.0, 1.0);
            DEW_BUILDUP_RATE_PER_S * weather_humidity_scale(weather) * cool * dt
        } else if !outdoors {
            -DEW_CLEAR_INDOORS_RATE_PER_S * dt
        } else {
            -DEW_CLEAR_CAPPED_RATE_PER_S * dt
        };
        self.dew_fraction = (self.dew_fraction + dew_delta).clamp(0.0, 1.0);
    }

    /// Total optical blur FWHM in arcseconds combining seeing, thermal currents, and coma.
    pub fn total_seeing_arcsec(&self, altitude_rad: f32, tube_kind: u32) -> f32 {
        self.total_seeing_arcsec_at_site(altitude_rad, tube_kind, 1.6)
    }

    /// Site-aware total optical blur FWHM in arcseconds combining seeing, thermal currents, and coma.
    pub fn total_seeing_arcsec_at_site(
        &self,
        altitude_rad: f32,
        tube_kind: u32,
        site_seeing_arcsec: f32,
    ) -> f32 {
        let see = seeing_arcsec_at_site(altitude_rad, self.mirror_delta_c, site_seeing_arcsec);
        let col = self.collimation_blur_arcsec(tube_kind);
        (see * see + col * col).sqrt()
    }

    /// Weather- and site-aware total optical blur FWHM in arcseconds combining site baseline,
    /// atmospheric weather condition (`0=Crystal..3=Poor`), airmass `sec(z)^0.6`, tube thermal
    /// currents, and Newtonian coma blur.
    pub fn total_seeing_with_weather(
        &self,
        altitude_rad: f32,
        tube_kind: u32,
        site_seeing_arcsec: f32,
        weather: u8,
    ) -> f32 {
        let see = seeing_arcsec_with_weather(altitude_rad, self.mirror_delta_c, site_seeing_arcsec, weather);
        let col = self.collimation_blur_arcsec(tube_kind);
        (see * see + col * col).sqrt()
    }

    // ---- 7. Equatorial GoTo hand controller ----------------------------------------------------

    pub fn plug_goto(&mut self, plugged: bool) {
        self.goto_plugged = plugged;
        if !plugged {
            self.goto_status = if self.goto_active { GOTO_ABORTED } else { GOTO_IDLE };
            self.goto_active = false;
        }
    }

    /// Starts a GoTo slew toward `(target_az, target_alt)` with pointing offset proportional
    /// to `polar_error_deg`. Returns `false` if the controller is not plugged in.
    pub fn start_slew(&mut self, target_az: f32, target_alt: f32, polar_error_deg: f32, seed: u64) -> bool {
        if !self.goto_plugged {
            return false;
        }
        let err_rad = polar_error_deg.abs() * DEG;
        let (off_az, off_alt) = if err_rad <= 1e-6 {
            (0.0, 0.0)
        } else {
            let mut rng = Random::new(seed);
            let (s, c) = sin_cos(rng.between(0.0, TAU));
            let mag = err_rad * rng.between(0.45, 0.85);
            ((mag * c) / cos(target_alt).max(0.15), mag * s)
        };
        self.goto_target_az = (target_az + off_az).rem_euclid(TAU);
        self.goto_target_alt = (target_alt + off_alt).clamp(GOTO_MIN_ALT_RAD, GOTO_MAX_ALT_RAD);
        self.goto_active = true;
        self.goto_status = GOTO_SLEWING;
        true
    }

    pub fn cancel_slew(&mut self) {
        self.goto_active = false;
        self.goto_status = GOTO_ABORTED;
    }

    /// Halts an active (or blocked) GoTo slew due to a German-equatorial tripod-leg obstruction.
    pub fn halt_goto_obstructed(&mut self) {
        self.goto_active = false;
        self.goto_status = GOTO_OBSTRUCTED;
    }

    /// Rejects or halts a GoTo slew because the equatorial rig is severely unbalanced.
    pub fn halt_goto_unbalanced(&mut self) {
        self.goto_active = false;
        self.goto_status = GOTO_UNBALANCED;
    }

    /// True when the last GoTo slew was halted by a German-equatorial tripod-leg obstruction.
    pub const fn goto_obstructed(&self) -> bool {
        self.goto_status == GOTO_OBSTRUCTED
    }

    /// True when the last GoTo slew was rejected because the equatorial mount is severely unbalanced.
    pub const fn goto_unbalanced(&self) -> bool {
        self.goto_status == GOTO_UNBALANCED
    }

    /// True when the last GoTo slew was cancelled or aborted before arriving.
    pub const fn goto_aborted(&self) -> bool {
        self.goto_status == GOTO_ABORTED
    }

    /// Advances an active GoTo slew by `dt` seconds at `rate_deg_s` along the shortest azimuth arc.
    pub fn step_slew_with_rate(
        &mut self,
        current_az: f32,
        current_alt: f32,
        dt: f32,
        rate_deg_s: f32,
    ) -> (f32, f32, bool) {
        let az = current_az.rem_euclid(TAU);
        if !self.goto_active || !self.goto_plugged || dt <= 0.0 {
            return (az, current_alt, false);
        }
        let d_az = shortest_angle_diff(az, self.goto_target_az);
        let d_alt = self.goto_target_alt - current_alt;
        let dist = (d_az * d_az + d_alt * d_alt).sqrt();
        let max_step = rate_deg_s.max(0.1) * DEG * dt;
        if dist <= max_step || dist <= GOTO_ARRIVE_TOL_RAD {
            self.goto_active = false;
            self.goto_status = GOTO_ARRIVED;
            return (self.goto_target_az, self.goto_target_alt, true);
        }
        let frac = max_step / dist;
        let new_az = (az + d_az * frac).rem_euclid(TAU);
        let new_alt = (current_alt + d_alt * frac).clamp(GOTO_MIN_ALT_RAD, GOTO_MAX_ALT_RAD);
        (new_az, new_alt, false)
    }

    /// Advances an active GoTo slew by `dt` seconds at `8°/s` along the shortest azimuth arc.
    pub fn step_slew(&mut self, current_az: f32, current_alt: f32, dt: f32) -> (f32, f32, bool) {
        self.step_slew_with_rate(current_az, current_alt, dt, GOTO_SLEW_RATE_DEG_S)
    }

    /// Concise observatory optics status readout for the HUD or Field Guide.
    pub fn optics_status(&self, tube_kind: u32, altitude_rad: f32) -> String {
        let see = self.total_seeing_arcsec(altitude_rad, tube_kind);
        let finder = if self.is_finder_aligned() { "Finder ✓" } else { "Finder off" };
        let mirror =
            if !is_newtonian(tube_kind) || self.is_collimated() { "Optics ✓" } else { "Collimate mirror" };
        format!(
            "{finder} · {mirror} · Seeing {see:.1}\" · ΔT {:+.1}°C · Dew {:.0}%",
            self.mirror_delta_c,
            self.dew_fraction * 100.0
        )
    }
}
