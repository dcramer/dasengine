//! Tactile equatorial mount setup physics for Telescope Simulator.
//!
//! Pure deterministic Rust built on `das_entity` and `das_math` (no `HashMap`, no platform
//! transcendentals, no clocks). Models the four-step equatorial setup ritual for `PART_TRIPOD`,
//! `PART_EQ_HEAD`, `PART_CW5`, and `PART_LARKSPUR_80` at Boulder, CO (`40.015° N`):
//! 1. Tripod circular spirit bubble leveling (`±0.5°` green bullseye).
//! 2. Sliding 5 kg counterweight RA torque balance (`±0.35 N·m`) & unlocked gravity sag/flop.
//! 3. RA, Dec, and dovetail saddle hand-clutch lock screws engaging the sidereal worm drive.
//! 4. Polar scope alignment on Polaris's `0.66°` hour-angle ring & exact sidereal drift rate.

use das_entity::{World, component};
use das_math::{Quat, Vec3, acos, atan2, cos, sin, sin_cos};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

pub const DEG: f32 = PI / 180.0;
pub const RAD_TO_ARCSEC: f32 = (180.0 / PI) * 3600.0;
/// Observing site latitude for Boulder, Colorado (`40.015° N`, matches `sky.rs`).
pub const SITE_LAT_DEG: f32 = 40.015;
/// Earth's sidereal rotation rate in rad/s (`1.0027379 * 2π / 86400`).
pub const SIDEREAL_RAD_PER_SEC: f32 = 1.002_737_9 * TAU / 86_400.0;
/// Uncompensated equatorial sky drift rate in arcsec/min (`≈ 902.46"/min`).
pub const SIDEREAL_ARCSEC_PER_MIN: f32 = SIDEREAL_RAD_PER_SEC * 60.0 * RAD_TO_ARCSEC;
pub const GRAVITY_M_S2: f32 = 9.81;

/// Half-width of the square stone observing patio (`4.6 m × 4.6 m` centered at origin).
pub const PATIO_HALF_EXTENT_M: f32 = 2.3;
pub const GRASS_INIT_LEVEL_X_DEG: f32 = 2.4;
pub const GRASS_INIT_LEVEL_Z_DEG: f32 = -1.8;
pub const PATIO_INIT_LEVEL_X_DEG: f32 = 0.3;
pub const PATIO_INIT_LEVEL_Z_DEG: f32 = -0.2;
pub const LEVEL_TOLERANCE_DEG: f32 = 0.5;
pub const LEVEL_RETICLE_MAX_DEG: f32 = 3.5;
pub const LEVEL_MAX_TILT_DEG: f32 = 4.5;
pub const LEVEL_COARSE_STEP_DEG: f32 = 1.0;
pub const LEVEL_FINE_STEP_DEG: f32 = 0.15;

/// Counterweight slide travel along the 32 cm steel shaft, in metres.
pub const CW_MIN_POS_M: f32 = 0.05;
pub const CW_MAX_POS_M: f32 = 0.25;
/// Initial counterweight position near the head (starts Larkspur 80 at `+1.35 N·m` tube-heavy).
pub const CW_DEFAULT_POS_M: f32 = 0.134;
pub const CW_SHAFT_LENGTH_M: f32 = 0.32;
pub const CW_SHAFT_MASS_KG: f32 = 0.55;
pub const CW5_MASS_KG: f32 = 5.0;
pub const CW5_THICKNESS_M: f32 = 0.048;
pub const CW25_MASS_KG: f32 = 2.5;
pub const CW25_THICKNESS_M: f32 = 0.034;
pub const CW15_MASS_KG: f32 = 1.5;
pub const CW15_THICKNESS_M: f32 = 0.028;
/// Maximum number of counterweight discs that may be stacked on `PART_EQ_HEAD`'s bar.
pub const MAX_CW_STACK: usize = 3;
/// Bare mass of `PART_LARKSPUR_80` (matches `items.rs`) and effective OTA saddle lever arm.
/// Tuned so 80–127 mm OTAs (3.2–4.6 kg) balance mid-shaft with 1 × 5 kg or 2.5 + 1.5 kg, while
/// the heavy 8" SCT (`Meridian 8`, 5.7–6.8+ kg) genuinely requires 5.0 + 2.5 kg or 2 × 5.0 kg.
pub const LARKSPUR_MASS_KG: f32 = 3.2;
pub const TUBE_LEVER_ARM_M: f32 = 0.28;
pub const BALANCE_TOLERANCE_NM: f32 = 0.35;
/// Torque threshold above which the mount is considered severely unbalanced and GoTo/tracking reject.
pub const SEVERE_IMBALANCE_NM: f32 = 2.0;
/// Maximum angular speed for smooth joint-space meridian flip slew on classic GEM (`18°/s`).
pub const MERIDIAN_FLIP_MAX_RATE_DEG_S: f32 = 18.0;
pub const MERIDIAN_FLIP_MAX_RATE_RAD_S: f32 = MERIDIAN_FLIP_MAX_RATE_DEG_S * DEG;
/// Maximum angular speed for smooth joint-space meridian flip slew on strain-wave harmonic mount (`24°/s`).
pub const HARMONIC_MERIDIAN_FLIP_MAX_RATE_DEG_S: f32 = 24.0;
pub const HARMONIC_MERIDIAN_FLIP_MAX_RATE_RAD_S: f32 = HARMONIC_MERIDIAN_FLIP_MAX_RATE_DEG_S * DEG;
/// Smooth acceleration/deceleration ramp duration for joint-space meridian flips (seconds).
pub const MERIDIAN_FLIP_RAMP_S: f32 = 0.5;
pub const RA_STOP_RAD: f32 = 105.0 * DEG;
/// Maximum smooth angular speed of unlocked RA gravity sag (rad/s) for heavy steel-mount feel.
pub const RA_MAX_VEL_RAD_S: f32 = 1.35;
/// Maximum damped declination balance sag angle when the DEC clutch is unlocked.
pub const DEC_SAG_MAX_RAD: f32 = 40.0 * DEG;
/// Declination balance tolerance in `N·m` below which bearing stiction holds the tube steady.
pub const DEC_BALANCE_TOLERANCE_NM: f32 = 0.18;
/// Maximum smooth angular speed of unlocked DEC gravity swing (rad/s).
pub const DEC_MAX_VEL_RAD_S: f32 = 1.15;

const RA_HEAD_INERTIA_KG_M2: f32 = 0.35;
const RA_BEARING_STICTION_NM: f32 = 0.27;
const RA_VISCOUS_DAMPING: f32 = 1.72;
const RA_STOP_CUSHION_RAD: f32 = 8.0 * DEG;
const RA_STOP_CUSHION_DAMP: f32 = 6.0;
const DEC_SADDLE_INERTIA_KG_M2: f32 = 0.12;
const DEC_TUBE_GYRATION_SQ_M2: f32 = 0.055;
const DEC_BEARING_STICTION_NM: f32 = DEC_BALANCE_TOLERANCE_NM;
const DEC_VISCOUS_DAMPING: f32 = 0.72;
const DEC_STOP_CUSHION_RAD: f32 = 7.0 * DEG;
const DEC_STOP_CUSHION_DAMP: f32 = 5.5;
const DEC_CENTER_OMEGA: f32 = 3.6;
const FRICTION_VEL_EPS: f32 = 0.015;
const MAX_SUBSTEP_S: f32 = 0.02;

/// Initial polar offsets when setting up the mount (~`3.8°` combined error when leveled).
pub const INIT_POLAR_AZ_ERR_DEG: f32 = 3.8;
pub const INIT_POLAR_ALT_ERR_DEG: f32 = 2.4;
/// Realistic unaligned rough polar offsets when first seating the EQ head on the tripod:
/// `42°` East of True North (`042° NE`) and `31.0°` latitude (`9.015°` below Boulder's `40.015°`).
pub const ROUGH_POLAR_AZ_ERR_DEG: f32 = 42.0;
pub const ROUGH_POLAR_ALT_ERR_DEG: f32 = 31.0 - SITE_LAT_DEG;
/// Mechanical latitude jack-screw stops (`20°..=60°`).
pub const LAT_MIN_DEG: f32 = 20.0;
pub const LAT_MAX_DEG: f32 = 60.0;
/// Stage 1 Rough North acceptance threshold (`±2.0°` of True North — guarantees Polaris inside 6° polar scope).
pub const ROUGH_NORTH_TOLERANCE_DEG: f32 = 2.0;
/// Stage 2 Latitude Dial acceptance threshold (`±1.05°` of Boulder's `40.015°` — accepts
/// `39.000°..=41.000°` without HUD rounding ambiguity while keeping Polaris inside the 6° polar scope).
pub const LAT_STAGE_TOLERANCE_DEG: f32 = 1.05;
/// Realistic fine azimuth tangent-bolt travel limit (`±8.0°`) inside Stage 3 Polar Scope.
pub const BOLT_AZ_LIMIT_DEG: f32 = 8.0;
/// Alias for `BOLT_AZ_LIMIT_DEG` retained for backward compatibility.
pub const POLAR_BOLT_AZ_LIMIT_DEG: f32 = BOLT_AZ_LIMIT_DEG;
/// Polar alignment threshold (`< 0.15°` keeps targets dead-center for 10+ minutes).
pub const POLAR_ALIGN_TOLERANCE_DEG: f32 = 0.15;
pub const POLAR_AZ_LIMIT_DEG: f32 = 180.0;
pub const POLAR_ALT_LIMIT_DEG: f32 = 30.0;
pub const POLAR_COARSE_STEP_DEG: f32 = 0.5;
pub const POLAR_FINE_STEP_DEG: f32 = 0.05;
/// Polaris's real separation from the North Celestial Pole (`0.66°`) and J2000 RA (`37.9546°`).
pub const POLARIS_NCP_OFFSET_DEG: f32 = 0.66;
pub const POLARIS_RA_RAD: f32 = 37.9546 * DEG;

component! {
    /// Replicated tactile setup state for an equatorial mount (tripod level, counterweight
    /// torque & balance flop, RA/Dec/saddle clutches, and 3-stage polar alignment).
    pub struct EqSetup: nearby {
        level_x_deg: f32 = GRASS_INIT_LEVEL_X_DEG,
        level_z_deg: f32 = GRASS_INIT_LEVEL_Z_DEG,
        cw_pos: f32 = CW_DEFAULT_POS_M,
        polar_az_err_deg: f32 = INIT_POLAR_AZ_ERR_DEG,
        polar_alt_err_deg: f32 = INIT_POLAR_ALT_ERR_DEG,
        bolt_az_deg: f32 = 0.0,
        ra_angle_rad: f32 = 0.0,
        ra_vel_rad_s: f32 = 0.0,
        dec_angle_rad: f32 = 0.0,
        dec_vel_rad_s: f32 = 0.0,
        ra_locked: bool = false,
        dec_locked: bool = false,
        saddle_locked: bool = false,
        spare: u8 = 0,
    }
}

/// Register the `EqSetup` component with a `World`.
pub fn register(world: &mut World) {
    world.register::<EqSetup>();
}

/// True when `pos` lies on the flat `4.6 m × 4.6 m` flagstone observing patio.
pub fn is_on_patio(pos: Vec3) -> bool {
    pos.x.abs() <= PATIO_HALF_EXTENT_M && pos.z.abs() <= PATIO_HALF_EXTENT_M
}

impl EqSetup {
    /// Fresh equatorial mount placed on uneven backyard grass (`+2.4°`, `-1.8°` tilt).
    pub fn on_grass() -> Self {
        Self::default()
    }

    /// Fresh equatorial mount placed on the flat stone patio (`+0.3°`, `-0.2°` tilt).
    pub fn on_patio() -> Self {
        Self { level_x_deg: PATIO_INIT_LEVEL_X_DEG, level_z_deg: PATIO_INIT_LEVEL_Z_DEG, ..Self::default() }
    }

    /// Fresh equatorial mount initialized from the ground surface at world position `pos`.
    pub fn placed_at(pos: Vec3) -> Self {
        if is_on_patio(pos) { Self::on_patio() } else { Self::on_grass() }
    }

    /// Re-initializes tripod tilt and polar offsets when the tripod is moved to a new surface.
    pub fn reset_on_surface(&mut self, on_patio: bool) {
        let fresh = if on_patio { Self::on_patio() } else { Self::on_grass() };
        self.level_x_deg = fresh.level_x_deg;
        self.level_z_deg = fresh.level_z_deg;
        self.polar_az_err_deg = fresh.polar_az_err_deg;
        self.polar_alt_err_deg = fresh.polar_alt_err_deg;
        self.bolt_az_deg = 0.0;
        self.ra_vel_rad_s = 0.0;
        self.dec_vel_rad_s = 0.0;
    }

    // ---- 1. Tripod bubble leveling -------------------------------------------------------------

    /// Combined tripod tilt magnitude away from vertical, in degrees.
    pub fn tilt_deg(&self) -> f32 {
        (self.level_x_deg * self.level_x_deg + self.level_z_deg * self.level_z_deg).sqrt()
    }

    /// True when the tripod spirit bubble sits inside the `±0.5°` green bullseye.
    pub fn is_level(&self) -> bool {
        self.tilt_deg() <= LEVEL_TOLERANCE_DEG
    }

    /// Adjusts tripod leg trim by `(dx, dz)` (coarse or fine step), clamped to leg travel.
    pub fn trim_level(&mut self, dx: f32, dz: f32, fine: bool) {
        let step = if fine { LEVEL_FINE_STEP_DEG } else { LEVEL_COARSE_STEP_DEG };
        self.level_x_deg += dx * step;
        self.level_z_deg += dz * step;
        let mag = self.tilt_deg();
        if mag > LEVEL_MAX_TILT_DEG {
            let s = LEVEL_MAX_TILT_DEG / mag;
            self.level_x_deg *= s;
            self.level_z_deg *= s;
        }
    }

    /// Spirit-level bubble offset `(bx, bz)` in normalized `[-1.0, 1.0]` reticle coordinates.
    pub fn bubble_offset(&self) -> (f32, f32) {
        let mut bx = self.level_z_deg / LEVEL_RETICLE_MAX_DEG;
        let mut bz = -self.level_x_deg / LEVEL_RETICLE_MAX_DEG;
        let len = (bx * bx + bz * bz).sqrt();
        if len > 1.0 {
            bx /= len;
            bz /= len;
        }
        (bx, bz)
    }

    // ---- 2. Counterweight slide, RA torque balance & gravity sag -------------------------------

    /// Sets the counterweight position along the 32 cm shaft, clamped to `0.05..=0.30` m.
    pub fn set_cw_pos(&mut self, pos_m: f32) -> f32 {
        self.cw_pos = pos_m.clamp(CW_MIN_POS_M, CW_MAX_POS_M);
        self.cw_pos
    }

    /// Slides the counterweight along the shaft by `delta_m` metres, clamped to `0.05..=0.30` m.
    pub fn slide_cw(&mut self, delta_m: f32) -> f32 {
        self.set_cw_pos(self.cw_pos + delta_m)
    }

    /// Exact counterweight position in `0.05..=0.25` m that zeroes RA torque for `tube_mass_kg`
    /// and a stack of arbitrary `(mass_kg, thickness_m)` discs seated flush along the shaft.
    pub fn ideal_cw_pos_discs(tube_mass_kg: f32, discs: &[(f32, f32)]) -> f32 {
        if discs.is_empty() {
            return CW_MIN_POS_M;
        }
        let mut total_mass = 0.0_f32;
        let mut offset = 0.0_f32;
        let mut offset_moment = 0.0_f32;
        for (i, &(mass_kg, thick_m)) in discs.iter().enumerate() {
            let m = mass_kg.max(0.0);
            if i > 0 {
                offset += 0.5 * (discs[i - 1].1.max(0.0) + thick_m.max(0.0));
            }
            total_mass += m;
            offset_moment += m * offset;
        }
        if total_mass <= 1e-6 {
            return CW_MIN_POS_M;
        }
        let shaft_moment = CW_SHAFT_MASS_KG * (CW_SHAFT_LENGTH_M * 0.5);
        let needed_kg_m = tube_mass_kg.max(0.0) * TUBE_LEVER_ARM_M - shaft_moment;
        ((needed_kg_m - offset_moment) / total_mass).clamp(CW_MIN_POS_M, CW_MAX_POS_M)
    }

    /// Exact counterweight position in `0.05..=0.25` m that zeroes RA torque for `tube_mass_kg`
    /// and `cw_count` 5 kg discs (accounting for counterweight shaft mass).
    pub fn ideal_cw_pos(tube_mass_kg: f32, cw_count: u32) -> f32 {
        const CW5_STACK: [(f32, f32); 8] = [(CW5_MASS_KG, CW5_THICKNESS_M); 8];
        let count = (cw_count as usize).min(CW5_STACK.len());
        Self::ideal_cw_pos_discs(tube_mass_kg, &CW5_STACK[..count])
    }

    /// Recommended total counterweight mass in kg from the standard 4-disc kit
    /// (`1.5 / 2.5 / 5.0 / 5.0 kg`, up to 3 stacked discs) that balances `tube_mass_kg`
    /// within the counterweight bar travel.
    pub fn recommended_cw_kg(tube_mass_kg: f32) -> f32 {
        if tube_mass_kg <= 0.0 {
            return 0.0;
        }
        const STANDARD_STACKS: [&[(f32, f32)]; 10] = [
            &[(CW15_MASS_KG, CW15_THICKNESS_M)],
            &[(CW25_MASS_KG, CW25_THICKNESS_M)],
            &[(CW25_MASS_KG, CW25_THICKNESS_M), (CW15_MASS_KG, CW15_THICKNESS_M)],
            &[(CW5_MASS_KG, CW5_THICKNESS_M)],
            &[(CW5_MASS_KG, CW5_THICKNESS_M), (CW15_MASS_KG, CW15_THICKNESS_M)],
            &[(CW5_MASS_KG, CW5_THICKNESS_M), (CW25_MASS_KG, CW25_THICKNESS_M)],
            &[
                (CW5_MASS_KG, CW5_THICKNESS_M),
                (CW25_MASS_KG, CW25_THICKNESS_M),
                (CW15_MASS_KG, CW15_THICKNESS_M),
            ],
            &[(CW5_MASS_KG, CW5_THICKNESS_M), (CW5_MASS_KG, CW5_THICKNESS_M)],
            &[
                (CW5_MASS_KG, CW5_THICKNESS_M),
                (CW5_MASS_KG, CW5_THICKNESS_M),
                (CW15_MASS_KG, CW15_THICKNESS_M),
            ],
            &[
                (CW5_MASS_KG, CW5_THICKNESS_M),
                (CW5_MASS_KG, CW5_THICKNESS_M),
                (CW25_MASS_KG, CW25_THICKNESS_M),
            ],
        ];
        let probe = Self { cw_pos: CW_MAX_POS_M, ..Self::default() };
        for stack in STANDARD_STACKS {
            if probe.ra_imbalance_nm_discs(tube_mass_kg, stack) <= BALANCE_TOLERANCE_NM {
                return stack.iter().map(|&(m, _)| m).sum();
            }
        }
        let shaft_moment = CW_SHAFT_MASS_KG * (CW_SHAFT_LENGTH_M * 0.5);
        ((tube_mass_kg * TUBE_LEVER_ARM_M - shaft_moment) / CW_MAX_POS_M).max(0.0)
    }

    /// Recommended number of 5 kg counterweight discs (`1` for light/medium OTAs, `2` for heavy
    /// 8" SCT rigs like `Meridian 8` that cannot balance within `CW_MAX_POS_M` on a single disc).
    pub fn recommended_cw_count(tube_mass_kg: f32) -> u32 {
        let probe = Self { cw_pos: CW_MAX_POS_M, ..Self::default() };
        if probe.ra_imbalance_nm(tube_mass_kg, 1) > BALANCE_TOLERANCE_NM { 2 } else { 1 }
    }

    /// True when the mount has zero counterweights or multi-disc RA torque imbalance exceeds `±2.0 N·m`.
    /// GoTo slewing and sidereal tracking refuse to operate while severely unbalanced.
    pub fn is_severely_unbalanced_discs(&self, tube_mass_kg: f32, discs: &[(f32, f32)]) -> bool {
        discs.is_empty() || self.ra_imbalance_nm_discs(tube_mass_kg, discs).abs() > SEVERE_IMBALANCE_NM
    }

    /// True when the mount has zero counterweights or RA torque imbalance exceeds `±2.0 N·m`.
    /// GoTo slewing and sidereal tracking refuse to operate while severely unbalanced.
    pub fn is_severely_unbalanced(&self, tube_mass_kg: f32, cw_count: u32) -> bool {
        const CW5_STACK: [(f32, f32); 8] = [(CW5_MASS_KG, CW5_THICKNESS_M); 8];
        let count = (cw_count as usize).min(CW5_STACK.len());
        self.is_severely_unbalanced_discs(tube_mass_kg, &CW5_STACK[..count])
    }

    /// Net RA axis torque imbalance in `N·m` (`> 0` tube-heavy, `< 0` counterweight-heavy) for
    /// stacked counterweight discs `(mass_kg, thickness_m)` seated flush along the shaft.
    pub fn ra_imbalance_nm_discs(&self, tube_mass_kg: f32, discs: &[(f32, f32)]) -> f32 {
        let tube_moment = tube_mass_kg.max(0.0) * TUBE_LEVER_ARM_M;
        let mut cw_moment = CW_SHAFT_MASS_KG * (CW_SHAFT_LENGTH_M * 0.5);
        let mut offset = 0.0_f32;
        for (i, &(mass_kg, thick_m)) in discs.iter().enumerate() {
            if i > 0 {
                offset += 0.5 * (discs[i - 1].1.max(0.0) + thick_m.max(0.0));
            }
            let pos = (self.cw_pos + offset).min(CW_SHAFT_LENGTH_M);
            cw_moment += mass_kg.max(0.0) * pos;
        }
        (tube_moment - cw_moment) * GRAVITY_M_S2
    }

    /// Net RA axis torque imbalance in `N·m` (`> 0` tube-heavy, `< 0` counterweight-heavy).
    pub fn ra_imbalance_nm(&self, tube_mass_kg: f32, cw_count: u32) -> f32 {
        const CW5_STACK: [(f32, f32); 8] = [(CW5_MASS_KG, CW5_THICKNESS_M); 8];
        let count = (cw_count as usize).min(CW5_STACK.len());
        self.ra_imbalance_nm_discs(tube_mass_kg, &CW5_STACK[..count])
    }

    /// True when multi-disc RA torque imbalance is within `±0.35 N·m`.
    pub fn is_balanced_discs(&self, tube_mass_kg: f32, discs: &[(f32, f32)]) -> bool {
        self.ra_imbalance_nm_discs(tube_mass_kg, discs).abs() <= BALANCE_TOLERANCE_NM
    }

    /// True when RA torque imbalance is within `±0.35 N·m`.
    pub fn is_balanced(&self, tube_mass_kg: f32, cw_count: u32) -> bool {
        const CW5_STACK: [(f32, f32); 8] = [(CW5_MASS_KG, CW5_THICKNESS_M); 8];
        let count = (cw_count as usize).min(CW5_STACK.len());
        self.is_balanced_discs(tube_mass_kg, &CW5_STACK[..count])
    }

    /// Effective moment of inertia about the RA axis in `kg·m²` for stacked `(mass_kg, thickness_m)` discs.
    pub fn ra_inertia_kg_m2_discs(&self, tube_mass_kg: f32, discs: &[(f32, f32)]) -> f32 {
        let tube_i = tube_mass_kg.max(0.0) * TUBE_LEVER_ARM_M * TUBE_LEVER_ARM_M;
        let shaft_i = CW_SHAFT_MASS_KG * CW_SHAFT_LENGTH_M * CW_SHAFT_LENGTH_M / 3.0;
        let mut cw_i = 0.0_f32;
        let mut offset = 0.0_f32;
        for (i, &(mass_kg, thick_m)) in discs.iter().enumerate() {
            if i > 0 {
                offset += 0.5 * (discs[i - 1].1.max(0.0) + thick_m.max(0.0));
            }
            let pos = (self.cw_pos + offset).min(CW_SHAFT_LENGTH_M);
            cw_i += mass_kg.max(0.0) * pos * pos;
        }
        RA_HEAD_INERTIA_KG_M2 + tube_i + shaft_i + cw_i
    }

    /// Effective moment of inertia about the RA axis in `kg·m²`.
    pub fn ra_inertia_kg_m2(&self, tube_mass_kg: f32, cw_count: u32) -> f32 {
        const CW5_STACK: [(f32, f32); 8] = [(CW5_MASS_KG, CW5_THICKNESS_M); 8];
        let count = (cw_count as usize).min(CW5_STACK.len());
        self.ra_inertia_kg_m2_discs(tube_mass_kg, &CW5_STACK[..count])
    }

    /// Effective moment of inertia about the DEC axis in `kg·m²` (saddle casting + optical tube).
    pub fn dec_inertia_kg_m2(&self, tube_mass_kg: f32) -> f32 {
        DEC_SADDLE_INERTIA_KG_M2 + tube_mass_kg.max(0.0) * DEC_TUBE_GYRATION_SQ_M2
    }

    /// Advances unlocked RA 2nd-order rigid-body pendulum dynamics (`α = τ_net / I`) by `dt`
    /// seconds for arbitrary stacked `(mass_kg, thickness_m)` discs and returns `Δra_angle_rad`.
    /// Models bearing stiction, smooth kinetic friction, viscous oil damping, gravity torque
    /// `τ_imb * cos(lat) * cos(ra)`, and cushioned stop deceleration near `±RA_STOP_RAD`.
    /// When `ra_locked` is `true`, holds steady (`ra_vel_rad_s = 0`).
    pub fn tick_balance_drift_discs(&mut self, dt: f32, tube_mass_kg: f32, discs: &[(f32, f32)]) -> f32 {
        if dt <= 0.0 {
            return 0.0;
        }
        if self.ra_locked {
            self.ra_vel_rad_s = 0.0;
            return 0.0;
        }
        let start = self.ra_angle_rad;
        let imbalance = self.ra_imbalance_nm_discs(tube_mass_kg, discs);
        let inertia = self.ra_inertia_kg_m2_discs(tube_mass_kg, discs);
        let cos_lat = cos(SITE_LAT_DEG * DEG);
        let steps = ((dt / MAX_SUBSTEP_S).ceil() as u32).max(1);
        let h = dt / steps as f32;

        for _ in 0..steps {
            let grav = imbalance * cos_lat * cos(self.ra_angle_rad);
            if self.ra_vel_rad_s.abs() < 1e-4 && grav.abs() <= RA_BEARING_STICTION_NM {
                self.ra_vel_rad_s = 0.0;
                continue;
            }
            let vel = self.ra_vel_rad_s;
            let kinetic_fric = if vel.abs() >= 1e-4 {
                (RA_BEARING_STICTION_NM * 0.48) * (vel / (vel.abs() + FRICTION_VEL_EPS))
            } else {
                (RA_BEARING_STICTION_NM * 0.48) * if grav > 0.0 { 1.0 } else { -1.0 }
            };
            let dist_to_stop = (RA_STOP_RAD - self.ra_angle_rad.abs()).max(0.0);
            let cushion = if dist_to_stop < RA_STOP_CUSHION_RAD && self.ra_angle_rad * vel > 0.0 {
                let frac = 1.0 - dist_to_stop / RA_STOP_CUSHION_RAD;
                RA_STOP_CUSHION_DAMP * frac * vel
            } else {
                0.0
            };
            let net_torque = grav - kinetic_fric - RA_VISCOUS_DAMPING * vel - cushion;
            let mut next_vel = (vel + (net_torque / inertia) * h).clamp(-RA_MAX_VEL_RAD_S, RA_MAX_VEL_RAD_S);
            // Catch static friction cleanly on zero-crossing when gravity torque is below stiction.
            if vel * next_vel <= 0.0 && grav.abs() <= RA_BEARING_STICTION_NM {
                next_vel = 0.0;
            }
            self.ra_vel_rad_s = next_vel;
            let next = self.ra_angle_rad + self.ra_vel_rad_s * h;
            if next.abs() >= RA_STOP_RAD {
                self.ra_angle_rad = next.clamp(-RA_STOP_RAD, RA_STOP_RAD);
                self.ra_vel_rad_s = 0.0;
            } else {
                self.ra_angle_rad = next;
            }
        }
        self.ra_angle_rad - start
    }

    /// Advances unlocked RA 2nd-order rigid-body pendulum dynamics (`α = τ_net / I`) by `dt`
    /// seconds for `cw_count` 5 kg discs and returns `Δra_angle_rad`.
    pub fn tick_balance_drift(&mut self, dt: f32, tube_mass_kg: f32, cw_count: u32) -> f32 {
        const CW5_STACK: [(f32, f32); 8] = [(CW5_MASS_KG, CW5_THICKNESS_M); 8];
        let count = (cw_count as usize).min(CW5_STACK.len());
        self.tick_balance_drift_discs(dt, tube_mass_kg, &CW5_STACK[..count])
    }

    /// Advances unlocked DEC 2nd-order rigid-body rotational dynamics (`α = τ_net / I`) using
    /// explicit `tube_mass_kg`, modeling moment of inertia, bearing stiction, viscous oil damping,
    /// gravity pendulum torque `sign * dec_torque_nm * cos(dec_angle_rad)`, and smooth cushioned
    /// end-stop deceleration. When `settle_to_zero` is `true` (inside `VIEW_EQ_BALANCE`) and DEC
    /// is balanced within `±0.18 N·m`, a critically-damped return guides `dec_angle_rad` back to `0`.
    pub fn tick_dec_balance_drift_with_mass(
        &mut self,
        dt: f32,
        dec_torque_nm: f32,
        tube_mass_kg: f32,
        settle_to_zero: bool,
    ) -> f32 {
        if dt <= 0.0 {
            return 0.0;
        }
        if self.dec_locked {
            self.dec_vel_rad_s = 0.0;
            return 0.0;
        }
        let start = self.dec_angle_rad;
        let inertia = self.dec_inertia_kg_m2(tube_mass_kg);
        let sign = if self.ra_angle_rad < -0.05 { 1.0 } else { -1.0 };
        let limit = if self.dec_angle_rad.abs() <= DEC_SAG_MAX_RAD + 1e-4 { DEC_SAG_MAX_RAD } else { PI };
        let balanced = dec_torque_nm.abs() <= DEC_BALANCE_TOLERANCE_NM;
        let steps = ((dt / MAX_SUBSTEP_S).ceil() as u32).max(1);
        let h = dt / steps as f32;

        for _ in 0..steps {
            if balanced && settle_to_zero {
                // Critically-damped 2nd-order centering return while hand-checking balance.
                let k = inertia * DEC_CENTER_OMEGA * DEC_CENTER_OMEGA;
                let c = 2.0 * inertia * DEC_CENTER_OMEGA;
                let net_torque = -k * self.dec_angle_rad - c * self.dec_vel_rad_s;
                self.dec_vel_rad_s = (self.dec_vel_rad_s + (net_torque / inertia) * h)
                    .clamp(-DEC_MAX_VEL_RAD_S, DEC_MAX_VEL_RAD_S);
                self.dec_angle_rad = (self.dec_angle_rad + self.dec_vel_rad_s * h).clamp(-PI, PI);
                if self.dec_angle_rad.abs() < 1e-4 && self.dec_vel_rad_s.abs() < 1e-4 {
                    self.dec_angle_rad = 0.0;
                    self.dec_vel_rad_s = 0.0;
                }
                continue;
            }

            let grav = sign * dec_torque_nm * cos(self.dec_angle_rad);
            if self.dec_vel_rad_s.abs() < 1e-4 && grav.abs() <= DEC_BEARING_STICTION_NM {
                self.dec_vel_rad_s = 0.0;
                continue;
            }
            let vel = self.dec_vel_rad_s;
            let kinetic_fric = if vel.abs() >= 1e-4 {
                (DEC_BEARING_STICTION_NM * 0.48) * (vel / (vel.abs() + FRICTION_VEL_EPS))
            } else {
                (DEC_BEARING_STICTION_NM * 0.48) * if grav > 0.0 { 1.0 } else { -1.0 }
            };
            let dist_to_stop = (limit - self.dec_angle_rad.abs()).max(0.0);
            let cushion = if dist_to_stop < DEC_STOP_CUSHION_RAD && self.dec_angle_rad * vel > 0.0 {
                let frac = 1.0 - dist_to_stop / DEC_STOP_CUSHION_RAD;
                DEC_STOP_CUSHION_DAMP * frac * vel
            } else {
                0.0
            };
            let net_torque = grav - kinetic_fric - DEC_VISCOUS_DAMPING * vel - cushion;
            let mut next_vel =
                (vel + (net_torque / inertia) * h).clamp(-DEC_MAX_VEL_RAD_S, DEC_MAX_VEL_RAD_S);
            if vel * next_vel <= 0.0 && grav.abs() <= DEC_BEARING_STICTION_NM {
                next_vel = 0.0;
            }
            self.dec_vel_rad_s = next_vel;
            let next = self.dec_angle_rad + self.dec_vel_rad_s * h;
            if next.abs() >= limit {
                self.dec_angle_rad = next.clamp(-limit, limit);
                self.dec_vel_rad_s = 0.0;
            } else {
                self.dec_angle_rad = next;
            }
        }
        self.dec_angle_rad - start
    }

    /// Advances unlocked DEC 2nd-order rigid-body rotational dynamics using default Larkspur 80 mass.
    pub fn tick_dec_balance_drift(&mut self, dt: f32, dec_torque_nm: f32, settle_to_zero: bool) -> f32 {
        self.tick_dec_balance_drift_with_mass(dt, dec_torque_nm, LARKSPUR_MASS_KG, settle_to_zero)
    }

    // ---- 3. Hand clutch lock screws & sidereal tracking ----------------------------------------

    /// Locks RA and Dec clutches, engaging the sidereal worm drive and halting any sag.
    pub fn lock_clutches(&mut self) {
        self.ra_locked = true;
        self.dec_locked = true;
        self.ra_vel_rad_s = 0.0;
        self.dec_vel_rad_s = 0.0;
    }

    /// Unlocks RA and Dec clutches for manual balance checks and slewing.
    pub fn unlock_clutches(&mut self) {
        self.ra_locked = false;
        self.dec_locked = false;
    }

    /// Locks or unlocks the Vixen dovetail saddle clamp screw.
    pub fn set_saddle_locked(&mut self, locked: bool) {
        self.saddle_locked = locked;
    }

    pub fn clutches_locked(&self) -> bool {
        self.ra_locked && self.dec_locked
    }

    pub fn is_tracking_engaged(&self) -> bool {
        self.clutches_locked()
    }

    /// Advances the RA sidereal worm drive by `dt` seconds when tracking is engaged.
    pub fn tick_sidereal(&mut self, dt: f32) -> f32 {
        if dt <= 0.0 || !self.is_tracking_engaged() {
            return 0.0;
        }
        let start = self.ra_angle_rad;
        self.ra_vel_rad_s = 0.0;
        self.ra_angle_rad = (self.ra_angle_rad - SIDEREAL_RAD_PER_SEC * dt).clamp(-RA_STOP_RAD, RA_STOP_RAD);
        self.ra_angle_rad - start
    }

    // ---- 4. Polar scope alignment (40.015° N) & tracking drift ---------------------------------

    /// True North Celestial Pole unit direction at `40.015° N` (`+X` east, `+Y` up, `-Z` north).
    pub fn true_ncp() -> Vec3 {
        let (s, c) = sin_cos(SITE_LAT_DEG * DEG);
        Vec3::new(0.0, s, -c)
    }

    /// World-space polar axis direction combining tripod tilt and polar az/alt adjustments.
    pub fn polar_axis(&self) -> Vec3 {
        let tilt =
            Quat::around(Vec3::X, self.level_x_deg * DEG) * Quat::around(Vec3::Z, self.level_z_deg * DEG);
        let az = Quat::around(Vec3::Y, -self.polar_az_err_deg * DEG);
        let alt = Quat::around(Vec3::X, -(FRAC_PI_2 - SITE_LAT_DEG * DEG) + self.polar_alt_err_deg * DEG);
        (tilt * az * alt).turn(Vec3::Y).direction_or(Self::true_ncp())
    }

    /// Total angular polar alignment error between the mount axis and true NCP, in degrees.
    pub fn polar_error_deg(&self) -> f32 {
        acos(self.polar_axis().dot(Self::true_ncp()).clamp(-1.0, 1.0)) / DEG
    }

    /// True when total polar error is `< 0.15°` (keeps targets dead-center for 10+ minutes).
    pub fn is_polar_aligned(&self) -> bool {
        self.polar_error_deg() < POLAR_ALIGN_TOLERANCE_DEG
    }

    /// Sets realistic rough unaligned offsets (`az = 42°` NE, `latitude = 31.0°`) when first
    /// mounting the EQ head onto the steel tripod.
    pub fn set_rough_unaligned(&mut self) {
        self.polar_az_err_deg = ROUGH_POLAR_AZ_ERR_DEG;
        self.bolt_az_deg = 0.0;
        self.polar_alt_err_deg = ROUGH_POLAR_ALT_ERR_DEG;
    }

    /// Coarse mount base azimuth offset from True North (`azimuth_deg - bolt_az_deg`), in degrees.
    pub fn rough_az_deg(&self) -> f32 {
        self.polar_az_err_deg - self.bolt_az_deg
    }

    /// Total mount polar azimuth error from True North (`rough_az_deg + bolt_az_deg`), in degrees.
    pub fn azimuth_deg(&self) -> f32 {
        self.polar_az_err_deg
    }

    /// Compass heading of the mount polar axis in `[0, 360)` degrees (`0° = N`, `90° = E`).
    pub fn heading_deg(&self) -> f32 {
        let h = self.polar_az_err_deg.rem_euclid(360.0);
        if h >= 360.0 { 0.0 } else { h }
    }

    /// Live latitude scale reading on `eq_cradle`'s engraved side dial (`15°..=68°`).
    pub fn latitude_deg(&self) -> f32 {
        (SITE_LAT_DEG + self.polar_alt_err_deg).clamp(LAT_MIN_DEG, LAT_MAX_DEG)
    }

    /// True when Stage 1 Rough North is within `±2.0°` of True North.
    pub fn is_rough_north_set(&self) -> bool {
        self.polar_az_err_deg.abs() <= ROUGH_NORTH_TOLERANCE_DEG
    }

    /// True when Stage 2 Side Latitude Dial is within `±1.05°` of Boulder's `40.015°` latitude.
    pub fn is_latitude_set(&self) -> bool {
        (self.latitude_deg() - SITE_LAT_DEG).abs() <= LAT_STAGE_TOLERANCE_DEG
    }

    /// True when the Stage 3 fine azimuth tangent bolt is hard against its `±14°` stop.
    pub fn at_az_bolt_stop(&self) -> bool {
        self.bolt_az_deg.abs() >= POLAR_BOLT_AZ_LIMIT_DEG - 0.05
    }

    /// Stage 1 (`VIEW_EQ_AIM`): swings the whole EQ mount head azimuth smoothly toward True North
    /// and resets fine azimuth tangent-bolt deflection (`bolt_az_deg = 0.0`).
    pub fn adjust_rough_az_deg(&mut self, d_az_deg: f32) {
        self.bolt_az_deg = 0.0;
        let mut next = (self.polar_az_err_deg + d_az_deg).rem_euclid(360.0);
        if next > 180.0 {
            next -= 360.0;
        }
        self.polar_az_err_deg = next;
    }

    /// Stage 2 (`VIEW_EQ_TILT`): cranks the altitude jack screw across `15°..=68°`, physically
    /// pitching `eq_cradle` and the entire upper mount assembly.
    pub fn adjust_latitude_deg(&mut self, d_lat_deg: f32) {
        let next_lat = (self.latitude_deg() + d_lat_deg).clamp(LAT_MIN_DEG, LAT_MAX_DEG);
        self.polar_alt_err_deg = next_lat - SITE_LAT_DEG;
    }

    /// Sets the altitude jack screw directly to `lat_deg` (clamped to `15°..=68°`).
    pub fn set_latitude_deg(&mut self, lat_deg: f32) {
        self.polar_alt_err_deg = lat_deg.clamp(LAT_MIN_DEG, LAT_MAX_DEG) - SITE_LAT_DEG;
    }

    /// Stage 3 (`VIEW_EQ_POLAR`): adjusts fine azimuth tangent bolts within `[-14°, +14°]`
    /// and fine-tunes latitude elevation. Returns `true` if azimuth hit the `±14°` mechanical stop.
    pub fn adjust_polar_bolt_deg(&mut self, d_az_deg: f32, d_alt_deg: f32) -> bool {
        let rough = self.polar_az_err_deg - self.bolt_az_deg;
        let desired_bolt = self.bolt_az_deg + d_az_deg;
        let hit_stop = desired_bolt.abs() > POLAR_BOLT_AZ_LIMIT_DEG && d_az_deg.abs() > 1e-6;
        self.bolt_az_deg = desired_bolt.clamp(-POLAR_BOLT_AZ_LIMIT_DEG, POLAR_BOLT_AZ_LIMIT_DEG);
        self.polar_az_err_deg = (rough + self.bolt_az_deg).clamp(-POLAR_AZ_LIMIT_DEG, POLAR_AZ_LIMIT_DEG);
        if d_alt_deg.abs() > 1e-6 {
            self.adjust_latitude_deg(d_alt_deg);
        }
        hit_stop
    }

    /// Directly adjusts polar azimuth and altitude error in degrees, clamped to mechanical limits.
    pub fn adjust_polar_deg(&mut self, d_az_deg: f32, d_alt_deg: f32) {
        self.polar_az_err_deg =
            (self.polar_az_err_deg + d_az_deg).clamp(-POLAR_AZ_LIMIT_DEG, POLAR_AZ_LIMIT_DEG);
        let min_alt_err = (LAT_MIN_DEG - SITE_LAT_DEG).max(-POLAR_ALT_LIMIT_DEG);
        let max_alt_err = (LAT_MAX_DEG - SITE_LAT_DEG).min(POLAR_ALT_LIMIT_DEG);
        self.polar_alt_err_deg = (self.polar_alt_err_deg + d_alt_deg).clamp(min_alt_err, max_alt_err);
    }

    /// Turns polar azimuth knobs and latitude altitude bolts (`fine` for precision).
    pub fn adjust_polar(&mut self, d_az: f32, d_alt: f32, fine: bool) {
        let step = if fine { POLAR_FINE_STEP_DEG } else { POLAR_COARSE_STEP_DEG };
        self.adjust_polar_deg(d_az * step, d_alt * step);
    }

    /// Target position `(x_deg, y_deg)` of Polaris on the polar scope's `0.66°` hour-angle circle
    /// at Local Sidereal Time `lst_rad` (`+x` east/right, `+y` up).
    pub fn polaris_ring_target(lst_rad: f32) -> (f32, f32) {
        let (s, c) = sin_cos(lst_rad - POLARIS_RA_RAD);
        (-POLARIS_NCP_OFFSET_DEG * s, POLARIS_NCP_OFFSET_DEG * c)
    }

    /// Apparent offset `(x_deg, y_deg)` of Polaris relative to the polar scope crosshair at
    /// Local Sidereal Time `lst_rad`. Converges onto `polaris_ring_target(lst_rad)` as error -> 0.
    pub fn polaris_reticle_offset(&self, lst_rad: f32) -> (f32, f32) {
        let pole = Self::true_ncp();
        let axis = self.polar_axis();
        let right = Vec3::Y.cross(-axis).direction_or(Vec3::X);
        let up = right.cross(axis).direction_or(Vec3::Y);
        let ncp_x = atan2(pole.dot(right), pole.dot(axis)) / DEG;
        let ncp_y = atan2(pole.dot(up), pole.dot(axis)) / DEG;
        let (ring_x, ring_y) = Self::polaris_ring_target(lst_rad);
        (ncp_x + ring_x, ncp_y + ring_y)
    }

    /// Sidereal tracking drift rate `(ra_arcsec_per_min, dec_arcsec_per_min)` from total polar error.
    pub fn tracking_drift_arcsec_per_min(&self) -> (f32, f32) {
        let pole = Self::true_ncp();
        let axis = self.polar_axis();
        let pole_east = Vec3::X;
        let pole_up = pole_east.cross(pole).direction_or(Vec3::Y);
        let err_az_rad = atan2(axis.dot(pole_east), axis.dot(pole));
        let err_alt_rad = atan2(axis.dot(pole_up), axis.dot(pole));
        (err_alt_rad * SIDEREAL_ARCSEC_PER_MIN, err_az_rad * SIDEREAL_ARCSEC_PER_MIN)
    }

    /// Scalar sidereal tracking drift magnitude in arcseconds per minute.
    pub fn tracking_drift_magnitude(&self) -> f32 {
        let (ra, dec) = self.tracking_drift_arcsec_per_min();
        (ra * ra + dec * dec).sqrt()
    }

    /// Effective eyepiece sky drift `(ra, dec)` in arcsec/min: uncompensated sky rotation
    /// (`902.46"/min`) when unlocked, or polar-error tracking drift once clutches are locked.
    pub fn effective_sky_drift_arcsec_per_min(&self) -> (f32, f32) {
        if self.is_tracking_engaged() {
            self.tracking_drift_arcsec_per_min()
        } else {
            (SIDEREAL_ARCSEC_PER_MIN, 0.0)
        }
    }

    // ---- 5. HUD / Field Guide status summary ---------------------------------------------------

    /// True when all four setup steps (level, balance, saddle & clutches, polar alignment) are done
    /// for stacked counterweight discs `(mass_kg, thickness_m)`.
    pub fn is_setup_complete_discs(&self, tube_mass_kg: f32, discs: &[(f32, f32)]) -> bool {
        self.is_level()
            && self.is_balanced_discs(tube_mass_kg, discs)
            && self.saddle_locked
            && self.clutches_locked()
            && self.is_polar_aligned()
    }

    /// True when all four setup steps (level, balance, saddle & clutches, polar alignment) are done.
    pub fn is_setup_complete(&self, tube_mass_kg: f32, cw_count: u32) -> bool {
        const CW5_STACK: [(f32, f32); 8] = [(CW5_MASS_KG, CW5_THICKNESS_M); 8];
        let count = (cw_count as usize).min(CW5_STACK.len());
        self.is_setup_complete_discs(tube_mass_kg, &CW5_STACK[..count])
    }

    /// Concise status readout or actionable next setup step for stacked `(mass_kg, thickness_m)` discs.
    pub fn setup_status_discs(&self, tube_mass_kg: f32, discs: &[(f32, f32)]) -> String {
        if !self.is_level() {
            return format!("Level tripod — bubble off by {:.1}°", self.tilt_deg());
        }
        if !self.is_balanced_discs(tube_mass_kg, discs) {
            let nm = self.ra_imbalance_nm_discs(tube_mass_kg, discs);
            if discs.is_empty() && nm > 0.0 {
                let rec = Self::recommended_cw_kg(tube_mass_kg);
                return format!("Add counterweight ({rec:.1} kg rec.) — tube-heavy (+{nm:.1} N·m)");
            }
            let total_kg: f32 = discs.iter().map(|&(m, _)| m).sum();
            let rec = Self::recommended_cw_kg(tube_mass_kg);
            if total_kg + 1e-3 < rec && nm > 0.0 && self.cw_pos >= CW_MAX_POS_M - 0.01 {
                return format!("Add more counterweight ({rec:.1} kg rec.) — tube-heavy (+{nm:.1} N·m)");
            }
            return if nm > 0.0 {
                format!("Slide counterweight out — tube-heavy (+{nm:.1} N·m)")
            } else {
                format!("Slide counterweight in — counterweight-heavy ({nm:.1} N·m)")
            };
        }
        if !self.saddle_locked {
            return "Lock dovetail saddle clamp".into();
        }
        if !self.clutches_locked() {
            return match (self.ra_locked, self.dec_locked) {
                (false, false) => "Lock RA & Dec clutches to engage tracking".into(),
                (false, true) => "Lock RA clutch to engage sidereal tracking".into(),
                (true, false) => "Lock Dec clutch to steady the tube".into(),
                (true, true) => unreachable!(),
            };
        }
        let polar_err = self.polar_error_deg();
        if !self.is_polar_aligned() {
            return format!(
                "Polar align mount — error {polar_err:.2}° (aim for < {POLAR_ALIGN_TOLERANCE_DEG:.2}°)"
            );
        }
        format!("Level ✓ · Balanced ✓ · Clutches locked · Polar error {polar_err:.2}°")
    }

    /// Concise status readout or actionable next setup step for the HUD and Field Guide.
    pub fn setup_status(&self, tube_mass_kg: f32, cw_count: u32) -> String {
        if !self.is_level() {
            return format!("Level tripod — bubble off by {:.1}°", self.tilt_deg());
        }
        if !self.is_balanced(tube_mass_kg, cw_count) {
            let nm = self.ra_imbalance_nm(tube_mass_kg, cw_count);
            if cw_count == 0 && nm > 0.0 {
                return format!("Add 5 kg counterweight — tube-heavy (+{nm:.1} N·m)");
            }
            if cw_count < Self::recommended_cw_count(tube_mass_kg)
                && nm > 0.0
                && self.cw_pos >= CW_MAX_POS_M - 0.01
            {
                return format!("Add 2nd 5 kg counterweight — tube-heavy (+{nm:.1} N·m)");
            }
            return if nm > 0.0 {
                format!("Slide counterweight out — tube-heavy (+{nm:.1} N·m)")
            } else {
                format!("Slide counterweight in — counterweight-heavy ({nm:.1} N·m)")
            };
        }
        if !self.saddle_locked {
            return "Lock dovetail saddle clamp".into();
        }
        if !self.clutches_locked() {
            return match (self.ra_locked, self.dec_locked) {
                (false, false) => "Lock RA & Dec clutches to engage tracking".into(),
                (false, true) => "Lock RA clutch to engage sidereal tracking".into(),
                (true, false) => "Lock Dec clutch to steady the tube".into(),
                (true, true) => unreachable!(),
            };
        }
        let polar_err = self.polar_error_deg();
        if !self.is_polar_aligned() {
            return format!(
                "Polar align mount — error {polar_err:.2}° (aim for < {POLAR_ALIGN_TOLERANCE_DEG:.2}°)"
            );
        }
        format!("Level ✓ · Balanced ✓ · Clutches locked · Polar error {polar_err:.2}°")
    }
}

/// Total duration in seconds for a smooth S-curve joint-space meridian flip from
/// `(start_ra, start_dec)` to `(target_ra, target_dec)` capped at `max_rate_deg_s`.
pub fn meridian_flip_duration_with_rate_s(
    start_ra: f32,
    start_dec: f32,
    target_ra: f32,
    target_dec: f32,
    max_rate_deg_s: f32,
) -> f32 {
    let d_ra = target_ra - start_ra;
    let d_dec = target_dec - start_dec;
    let dist = (d_ra * d_ra + d_dec * d_dec).sqrt();
    if dist < 1e-6 {
        return 0.0;
    }
    let v = (max_rate_deg_s.max(1.0)) * DEG;
    if dist <= v * MERIDIAN_FLIP_RAMP_S {
        (dist * (PI * 0.5) / v).max(0.25)
    } else {
        MERIDIAN_FLIP_RAMP_S + dist / v
    }
}

/// Total duration in seconds for a smooth S-curve joint-space meridian flip from
/// `(start_ra, start_dec)` to `(target_ra, target_dec)` capped at `<= 18°/s`.
pub fn meridian_flip_duration_s(start_ra: f32, start_dec: f32, target_ra: f32, target_dec: f32) -> f32 {
    meridian_flip_duration_with_rate_s(
        start_ra,
        start_dec,
        target_ra,
        target_dec,
        MERIDIAN_FLIP_MAX_RATE_DEG_S,
    )
}

/// Evaluates continuous joint-space `(ra_rad, dec_rad, arrived)` at `elapsed_s` along a smooth
/// velocity-ramped meridian flip capped at `max_rate_deg_s` (zero `±π` wrap discontinuity).
pub fn sample_meridian_flip_with_rate(
    start_ra: f32,
    start_dec: f32,
    target_ra: f32,
    target_dec: f32,
    elapsed_s: f32,
    duration_s: f32,
    max_rate_deg_s: f32,
) -> (f32, f32, bool) {
    if duration_s <= 1e-6 || elapsed_s >= duration_s {
        return (target_ra, target_dec, true);
    }
    let t = elapsed_s.max(0.0);
    let d_ra = target_ra - start_ra;
    let d_dec = target_dec - start_dec;
    let dist = (d_ra * d_ra + d_dec * d_dec).sqrt();
    if dist < 1e-6 {
        return (target_ra, target_dec, true);
    }
    let v = (max_rate_deg_s.max(1.0)) * DEG;
    let r = MERIDIAN_FLIP_RAMP_S;
    let s = if dist <= v * r {
        let frac = (t / duration_s).clamp(0.0, 1.0);
        0.5 * (1.0 - cos(PI * frac))
    } else {
        let t_cruise = (duration_s - 2.0 * r).max(0.0);
        let traveled = if t < r {
            0.5 * v * (t - (r / PI) * sin(PI * t / r))
        } else if t <= r + t_cruise {
            0.5 * v * r + v * (t - r)
        } else {
            let u = (duration_s - t).max(0.0);
            dist - 0.5 * v * (u - (r / PI) * sin(PI * u / r))
        };
        (traveled / dist).clamp(0.0, 1.0)
    };
    (start_ra + d_ra * s, start_dec + d_dec * s, false)
}

/// Evaluates continuous joint-space `(ra_rad, dec_rad, arrived)` at `elapsed_s` along a smooth
/// velocity-ramped meridian flip (`<= 18°/s`, zero `±π` wrap discontinuity).
pub fn sample_meridian_flip(
    start_ra: f32,
    start_dec: f32,
    target_ra: f32,
    target_dec: f32,
    elapsed_s: f32,
    duration_s: f32,
) -> (f32, f32, bool) {
    sample_meridian_flip_with_rate(
        start_ra,
        start_dec,
        target_ra,
        target_dec,
        elapsed_s,
        duration_s,
        MERIDIAN_FLIP_MAX_RATE_DEG_S,
    )
}
