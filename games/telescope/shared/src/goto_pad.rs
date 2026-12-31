//! Physical Equatorial GoTo Hand Controller simulation for Telescope Simulator.
//!
//! Pure deterministic Rust built on `das_entity` and `das_math` (zero `HashMap`, zero platform
//! transcendentals, zero threads or clocks, fixed-size zero-padding replicated `Component`).
//! Models a classic 4-line × 20-character red-backlit monochrome astronomer hand controller
//! (SynScan / NexStar style) with:
//! 1. Curated bright alignment stars dynamically filtered above `15°` altitude via `SkyState`.
//! 2. Physical mount kinematics (polar axis tilt from `EqSetup` + home encoder index offset),
//!    1-Star index calibration, full 2-Star TRIAD 3D attitude + Dec-index solver with live
//!    polar alignment error estimation, and local target Sync.
//! 3. German-equatorial pier-side tracking, meridian-flip detection, and 3D tripod-leg clash
//!    checks along slews (`optics_sim::check_tripod_clash`).
//! 4. Interactive keypad (`PadKey`) and 4×20 LCD state machine (`PadScreen`).

use crate::eq_sim::{self, EqSetup};
use crate::guide::{self, TargetKind};
use crate::optics_sim::{self, GOTO_ARRIVE_TOL_RAD, GOTO_MAX_ALT_RAD, GOTO_MIN_ALT_RAD, shortest_angle_diff};
use crate::sky::{DEG, SkyState, angles, equatorial};
use das_entity::{World, component};
use das_math::{Quat, Vec3, acos, asin, atan2, cos, sin_cos};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

pub const RAD_TO_DEG: f32 = 180.0 / PI;
/// Monochrome hand-controller LCD dimensions (4 lines × 20 characters).
pub const LCD_ROWS: usize = 4;
pub const LCD_COLS: usize = 20;

/// Minimum altitude above the horizon (degrees) for a star to be offered for alignment.
pub const MIN_ALIGN_STAR_ALT_DEG: f32 = 15.0;
/// Minimum angular separation (degrees) between Star 1 and Star 2 in 2-Star alignment.
pub const MIN_TWO_STAR_SEP_DEG: f32 = 10.0;
/// Maximum angular separation (degrees) between Star 1 and Star 2 to avoid antipodal degeneracy.
pub const MAX_TWO_STAR_SEP_DEG: f32 = 170.0;
/// German-equatorial hour-angle allowance past the meridian before requiring a meridian flip.
pub const MERIDIAN_LIMIT_DEG: f32 = 10.0;
/// Maximum angular separation (degrees) from the apparent alignment star
/// allowed when confirming alignment via `Enter` / `ConfirmAlign`.
pub const ALIGN_CONFIRM_MAX_ERR_DEG: f32 = 2.0 / 60.0;

/// Realistic default unaligned mount home index error (~12.0° combined sky pointing miss).
pub const UNALIGNED_ERR_RA_DEG: f32 = 10.5;
pub const UNALIGNED_ERR_DEC_DEG: f32 = -5.8;
pub const UNALIGNED_ERR_RA_RAD: f32 = UNALIGNED_ERR_RA_DEG * DEG;
pub const UNALIGNED_ERR_DEC_RAD: f32 = UNALIGNED_ERR_DEC_DEG * DEG;

/// Home park position: optical tube pointed due North at local latitude (`40.015°` alt).
pub const PARK_AZ_RAD: f32 = 0.0;
pub const PARK_ALT_RAD: f32 = eq_sim::SITE_LAT_DEG * DEG;

/// Sidereal rate in degrees per second (`~0.004178°/s` = `15.04"/s`).
pub const SIDEREAL_DEG_PER_S: f32 = eq_sim::SIDEREAL_RAD_PER_SEC * RAD_TO_DEG;
/// Four selectable hand-controller slew speeds: `1×`, `8×`, `64×` sidereal, and `MAX` (`8°/s`).
pub const SLEW_RATE_1X_DEG_S: f32 = SIDEREAL_DEG_PER_S;
pub const SLEW_RATE_8X_DEG_S: f32 = SIDEREAL_DEG_PER_S * 8.0;
pub const SLEW_RATE_64X_DEG_S: f32 = SIDEREAL_DEG_PER_S * 64.0;
pub const SLEW_RATE_MAX_DEG_S: f32 = optics_sim::GOTO_SLEW_RATE_DEG_S;

/// Default manual button-tap duration (seconds) when nudging via discrete `press_key` events.
pub const MANUAL_TAP_DT_S: f32 = 0.1;

/// Sentinel index for unset star/target slots inside the fixed-size `GotoPad` component.
pub const NO_INDEX: u8 = u8::MAX;

// Compact wire-stable discriminant codes stored in `GotoPad`.
pub const SCREEN_HOME: u8 = 0;
pub const SCREEN_ALIGN_SELECT: u8 = 1;
pub const SCREEN_CATALOG_BROWSE: u8 = 2;
pub const SCREEN_SLEWING: u8 = 3;
pub const SCREEN_MERIDIAN_FLIP: u8 = 4;
pub const SCREEN_UTILITY: u8 = 5;

pub const ALIGN_UNALIGNED: u8 = 0;
pub const ALIGN_ONE_STAR: u8 = 1;
pub const ALIGN_TWO_STAR: u8 = 2;

pub const ALIGN_STEP_MODE: u8 = 0;
pub const ALIGN_STEP_PICK_STAR: u8 = 1;
pub const ALIGN_STEP_CENTER: u8 = 2;
/// A physical halt stays blocked even if a subsequent status message replaces the warning.
pub const ALIGN_STEP_OBSTRUCTED: u8 = 3;

pub const CATALOG_STEP_CATEGORY: u8 = 0;
pub const CATALOG_STEP_TARGET: u8 = 1;

pub const CAT_SOLAR_SYSTEM: u8 = 0;
pub const CAT_MESSIER: u8 = 1;
pub const CAT_DOUBLE_STARS: u8 = 2;
pub const CAT_NAMED_STARS: u8 = 3;

pub const RATE_1X: u8 = 0;
pub const RATE_8X: u8 = 1;
pub const RATE_64X: u8 = 2;
pub const RATE_MAX: u8 = 3;
/// Until the first rate selection, keep unrestricted rough aiming by hand.
pub const RATE_AUTO: u8 = 8;

pub const PIER_EAST: u8 = 0;
pub const PIER_WEST: u8 = 1;

pub const TARGET_NONE: u8 = 0;
pub const TARGET_GUIDE: u8 = 1;
pub const TARGET_ALIGN_STAR: u8 = 2;
pub const TARGET_PARK: u8 = 3;

pub const FLIP_NONE: u8 = 0;
pub const FLIP_MERIDIAN: u8 = 1;
pub const FLIP_TRIPOD_CLASH: u8 = 2;

pub const NOTICE_NONE: u8 = 0;
pub const NOTICE_ALIGN_REQUIRED: u8 = 1;
pub const NOTICE_BELOW_HORIZON: u8 = 2;
pub const NOTICE_NOT_PLUGGED_IN: u8 = 3;
pub const NOTICE_STARS_TOO_CLOSE: u8 = 4;
pub const NOTICE_ONE_STAR_OK: u8 = 5;
pub const NOTICE_TWO_STAR_OK: u8 = 6;
pub const NOTICE_SYNCED: u8 = 7;
pub const NOTICE_SLEW_ARRIVED: u8 = 8;
pub const NOTICE_SLEW_ABORTED: u8 = 9;
pub const NOTICE_PARKED: u8 = 10;
pub const NOTICE_ALIGN_CLEARED: u8 = 11;
pub const NOTICE_MERIDIAN_LIMIT: u8 = 12;
pub const NOTICE_MOUNT_OBSTRUCTED: u8 = 13;
pub const NOTICE_STAR_BLOCKED: u8 = 14;
pub const NOTICE_UNBALANCED: u8 = 15;
pub const NOTICE_CENTER_STAR: u8 = 16;

/// Number of curated bright alignment stars in `ALIGN_STARS`.
pub const ALIGN_STAR_COUNT: usize = 12;

/// Static catalog entry for a bright J2000 alignment star.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AlignStar {
    pub name: &'static str,
    pub designation: &'static str,
    pub constellation: &'static str,
    /// J2000 right ascension in degrees (`0..360`).
    pub ra_deg: f32,
    /// J2000 declination in degrees (`-90..=90`).
    pub dec_deg: f32,
    /// Visual magnitude (`V`).
    pub mag: f32,
}

impl AlignStar {
    /// J2000 equatorial unit vector for this alignment star.
    pub fn equatorial_vec(self) -> Vec3 {
        equatorial(self.ra_deg * DEG, self.dec_deg * DEG)
    }

    /// Apparent world direction at `sky`'s observing instant.
    pub fn world_dir(self, sky: &SkyState) -> Vec3 {
        sky.to_world(self.equatorial_vec())
    }

    /// Apparent `(altitude_deg, azimuth_deg)` at `sky`'s observing instant.
    pub fn alt_az_deg(self, sky: &SkyState) -> (f32, f32) {
        guide::alt_az_deg(self.world_dir(sky))
    }
}

/// Curated bright alignment stars for Boulder autumn & seasonal nights (J2000 coordinates).
/// Includes stars high at the Oct 21–22 20:15 MDT epoch (Vega, Altair, Deneb, Fomalhaut,
/// Alpheratz, Mirfak, Capella) plus winter/spring stars that rise later or sit below the horizon.
#[rustfmt::skip]
pub const ALIGN_STARS: [AlignStar; ALIGN_STAR_COUNT] = [
    AlignStar { name: "Vega",       designation: "α Lyr", constellation: "Lyr", ra_deg: 279.2347, dec_deg:  38.7837, mag:  0.03 },
    AlignStar { name: "Altair",     designation: "α Aql", constellation: "Aql", ra_deg: 297.6958, dec_deg:   8.8683, mag:  0.76 },
    AlignStar { name: "Deneb",      designation: "α Cyg", constellation: "Cyg", ra_deg: 310.358,  dec_deg:  45.2803, mag:  1.25 },
    AlignStar { name: "Fomalhaut",  designation: "α PsA", constellation: "PsA", ra_deg: 344.4127, dec_deg: -29.6222, mag:  1.16 },
    AlignStar { name: "Alpheratz",  designation: "α And", constellation: "And", ra_deg:   2.0969, dec_deg:  29.0904, mag:  2.06 },
    AlignStar { name: "Mirfak",     designation: "α Per", constellation: "Per", ra_deg:  51.0807, dec_deg:  49.8612, mag:  1.79 },
    AlignStar { name: "Capella",    designation: "α Aur", constellation: "Aur", ra_deg:  79.1723, dec_deg:  45.9980, mag:  0.08 },
    AlignStar { name: "Aldebaran",  designation: "α Tau", constellation: "Tau", ra_deg:  68.9802, dec_deg:  16.5093, mag:  0.86 },
    AlignStar { name: "Betelgeuse", designation: "α Ori", constellation: "Ori", ra_deg:  88.7929, dec_deg:   7.4071, mag:  0.50 },
    AlignStar { name: "Rigel",      designation: "β Ori", constellation: "Ori", ra_deg:  78.6345, dec_deg:  -8.2016, mag:  0.13 },
    AlignStar { name: "Sirius",     designation: "α CMa", constellation: "CMa", ra_deg: 101.2872, dec_deg: -16.7161, mag: -1.46 },
    AlignStar { name: "Arcturus",   designation: "α Boo", constellation: "Boo", ra_deg: 213.9153, dec_deg:  19.1824, mag: -0.05 },
];

/// Stack-allocated filtered list of alignment star indices (zero heap allocation).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VisibleStars {
    pub indices: [u8; ALIGN_STAR_COUNT],
    pub count: usize,
}

impl VisibleStars {
    pub fn as_slice(&self) -> &[u8] {
        &self.indices[..self.count]
    }

    pub const fn len(&self) -> usize {
        self.count
    }

    pub const fn is_empty(&self) -> bool {
        self.count == 0
    }
}

/// Alignment calibration state of the GoTo sky model.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AlignmentMode {
    #[default]
    Unaligned,
    OneStar,
    TwoStar,
}

impl AlignmentMode {
    pub const fn as_u8(self) -> u8 {
        match self {
            Self::Unaligned => ALIGN_UNALIGNED,
            Self::OneStar => ALIGN_ONE_STAR,
            Self::TwoStar => ALIGN_TWO_STAR,
        }
    }

    pub const fn from_u8(raw: u8) -> Self {
        match raw {
            ALIGN_ONE_STAR => Self::OneStar,
            ALIGN_TWO_STAR => Self::TwoStar,
            _ => Self::Unaligned,
        }
    }

    pub const fn lcd_tag(self) -> &'static str {
        match self {
            Self::Unaligned => "UNALIGNED",
            Self::OneStar => "1-STAR OK",
            Self::TwoStar => "2-STAR OK",
        }
    }
}

/// Active screen of the 4-line hand-controller LCD state machine.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PadScreen {
    #[default]
    Home,
    AlignSelect,
    CatalogBrowse,
    Slewing,
    MeridianFlipPrompt,
    Utility,
}

impl PadScreen {
    pub const fn as_u8(self) -> u8 {
        match self {
            Self::Home => SCREEN_HOME,
            Self::AlignSelect => SCREEN_ALIGN_SELECT,
            Self::CatalogBrowse => SCREEN_CATALOG_BROWSE,
            Self::Slewing => SCREEN_SLEWING,
            Self::MeridianFlipPrompt => SCREEN_MERIDIAN_FLIP,
            Self::Utility => SCREEN_UTILITY,
        }
    }

    pub const fn from_u8(raw: u8) -> Self {
        match raw {
            SCREEN_ALIGN_SELECT => Self::AlignSelect,
            SCREEN_CATALOG_BROWSE => Self::CatalogBrowse,
            SCREEN_SLEWING => Self::Slewing,
            SCREEN_MERIDIAN_FLIP => Self::MeridianFlipPrompt,
            SCREEN_UTILITY => Self::Utility,
            _ => Self::Home,
        }
    }
}

/// Physical buttons on the GoTo hand controller keypad.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PadKey {
    Up,
    Down,
    Left,
    Right,
    Enter,
    Back,
    Rate,
    Menu,
    Stop,
}

/// Target catalog categories browsable on the hand controller.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CatalogCategory {
    #[default]
    SolarSystem,
    Messier,
    DoubleStars,
    NamedStars,
}

impl CatalogCategory {
    pub const ALL: [Self; 4] = [Self::SolarSystem, Self::Messier, Self::DoubleStars, Self::NamedStars];

    pub const fn as_u8(self) -> u8 {
        match self {
            Self::SolarSystem => CAT_SOLAR_SYSTEM,
            Self::Messier => CAT_MESSIER,
            Self::DoubleStars => CAT_DOUBLE_STARS,
            Self::NamedStars => CAT_NAMED_STARS,
        }
    }

    pub const fn from_u8(raw: u8) -> Self {
        match raw {
            CAT_MESSIER => Self::Messier,
            CAT_DOUBLE_STARS => Self::DoubleStars,
            CAT_NAMED_STARS => Self::NamedStars,
            _ => Self::SolarSystem,
        }
    }

    pub const fn lcd_label(self) -> &'static str {
        match self {
            Self::SolarSystem => "SOLAR SYSTEM",
            Self::Messier => "MESSIER",
            Self::DoubleStars => "DOUBLE STARS",
            Self::NamedStars => "NAMED STARS",
        }
    }
}

/// The original sidereal handset codes and the shared observing presets.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum SlewRate {
    Rate1x,
    Rate8x,
    Rate64x,
    #[default]
    RateMax,
    Fine,
    Center,
    Find,
    Fast,
}

impl SlewRate {
    pub const fn as_u8(self) -> u8 {
        self as u8
    }

    pub const fn from_u8(raw: u8) -> Self {
        match raw {
            RATE_1X => Self::Rate1x,
            RATE_8X => Self::Rate8x,
            RATE_64X => Self::Rate64x,
            RATE_MAX => Self::RateMax,
            4 => Self::Fine,
            5 => Self::Center,
            6 | RATE_AUTO => Self::Find,
            7 => Self::Fast,
            _ => Self::RateMax,
        }
    }

    // The standalone sidereal handset and the observing presets each
    // occupy four consecutive wire codes. Stay in the selected group.
    pub const fn next(self) -> Self {
        Self::from_u8((self.as_u8() & 4) | ((self.as_u8() + 1) & 3))
    }

    pub const fn previous(self) -> Self {
        Self::from_u8((self.as_u8() & 4) | ((self.as_u8() + 3) & 3))
    }

    pub const fn description(self) -> &'static str {
        match self {
            Self::Fine => "Fine 0.1°/s",
            Self::Center => "Center 0.5°/s",
            Self::Find => "Find 2°/s",
            Self::Fast => "Fast 7.5°/s",
            _ => self.label(),
        }
    }

    pub const fn deg_per_sec(self) -> f32 {
        match self {
            Self::Rate1x => SLEW_RATE_1X_DEG_S,
            Self::Rate8x => SLEW_RATE_8X_DEG_S,
            Self::Rate64x => SLEW_RATE_64X_DEG_S,
            Self::RateMax => SLEW_RATE_MAX_DEG_S,
            Self::Fine => 0.1,
            Self::Center => 0.5,
            Self::Find => 2.,
            Self::Fast => 7.5,
        }
    }

    pub const fn rad_per_sec(self) -> f32 {
        self.deg_per_sec() * DEG
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Rate1x => "1×",
            Self::Rate8x => "8×",
            Self::Rate64x => "64×",
            Self::RateMax => "MAX",
            Self::Fine => "Fine",
            Self::Center => "Center",
            Self::Find => "Find",
            Self::Fast => "Fast",
        }
    }
}

/// German equatorial pier side (which side of the central pier the optical tube sits on).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PierSide {
    /// Optical tube on the East side of the pier (counterweight West, standard for Western sky).
    #[default]
    East,
    /// Optical tube on the West side of the pier (counterweight East, standard for Eastern sky).
    West,
}

impl PierSide {
    pub const fn as_u8(self) -> u8 {
        match self {
            Self::East => PIER_EAST,
            Self::West => PIER_WEST,
        }
    }

    pub const fn from_u8(raw: u8) -> Self {
        match raw {
            PIER_WEST => Self::West,
            _ => Self::East,
        }
    }

    pub const fn opposite(self) -> Self {
        match self {
            Self::East => Self::West,
            Self::West => Self::East,
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::East => "EAST",
            Self::West => "WEST",
        }
    }
}

/// Result of checking a target or slew path against German-equatorial meridian & tripod limits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MeridianCheck {
    Clear,
    FlipRequired { target_pier: PierSide },
    TripodClash { target_pier: PierSide },
}

/// Status or warning notice shown on the hand controller LCD and HUD.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PadNotice {
    #[default]
    None,
    AlignRequired,
    BelowHorizon,
    NotPluggedIn,
    StarsTooClose,
    OneStarComplete,
    TwoStarComplete,
    Synced,
    SlewArrived,
    SlewAborted,
    MountParked,
    AlignCleared,
    MeridianLimitHit,
    MountObstructed,
    StarBlocked,
    Unbalanced,
    CenterStar,
}

impl PadNotice {
    pub const fn as_u8(self) -> u8 {
        match self {
            Self::None => NOTICE_NONE,
            Self::AlignRequired => NOTICE_ALIGN_REQUIRED,
            Self::BelowHorizon => NOTICE_BELOW_HORIZON,
            Self::NotPluggedIn => NOTICE_NOT_PLUGGED_IN,
            Self::StarsTooClose => NOTICE_STARS_TOO_CLOSE,
            Self::OneStarComplete => NOTICE_ONE_STAR_OK,
            Self::TwoStarComplete => NOTICE_TWO_STAR_OK,
            Self::Synced => NOTICE_SYNCED,
            Self::SlewArrived => NOTICE_SLEW_ARRIVED,
            Self::SlewAborted => NOTICE_SLEW_ABORTED,
            Self::MountParked => NOTICE_PARKED,
            Self::AlignCleared => NOTICE_ALIGN_CLEARED,
            Self::MeridianLimitHit => NOTICE_MERIDIAN_LIMIT,
            Self::MountObstructed => NOTICE_MOUNT_OBSTRUCTED,
            Self::StarBlocked => NOTICE_STAR_BLOCKED,
            Self::Unbalanced => NOTICE_UNBALANCED,
            Self::CenterStar => NOTICE_CENTER_STAR,
        }
    }

    pub const fn from_u8(raw: u8) -> Self {
        match raw {
            NOTICE_ALIGN_REQUIRED => Self::AlignRequired,
            NOTICE_BELOW_HORIZON => Self::BelowHorizon,
            NOTICE_NOT_PLUGGED_IN => Self::NotPluggedIn,
            NOTICE_STARS_TOO_CLOSE => Self::StarsTooClose,
            NOTICE_ONE_STAR_OK => Self::OneStarComplete,
            NOTICE_TWO_STAR_OK => Self::TwoStarComplete,
            NOTICE_SYNCED => Self::Synced,
            NOTICE_SLEW_ARRIVED => Self::SlewArrived,
            NOTICE_SLEW_ABORTED => Self::SlewAborted,
            NOTICE_PARKED => Self::MountParked,
            NOTICE_ALIGN_CLEARED => Self::AlignCleared,
            NOTICE_MERIDIAN_LIMIT => Self::MeridianLimitHit,
            NOTICE_MOUNT_OBSTRUCTED => Self::MountObstructed,
            NOTICE_STAR_BLOCKED => Self::StarBlocked,
            NOTICE_UNBALANCED => Self::Unbalanced,
            NOTICE_CENTER_STAR => Self::CenterStar,
            _ => Self::None,
        }
    }

    /// Full human-readable explanation for HUD / logs.
    pub const fn message(self) -> &'static str {
        match self {
            Self::None => "",
            Self::AlignRequired => "Align 1-Star or 2-Star first",
            Self::BelowHorizon => "Target is below the horizon",
            Self::NotPluggedIn => "Plug GoTo hand controller into the EQ mount first",
            Self::StarsTooClose => "Stars too close (<10°) — choose a distant 2nd star",
            Self::OneStarComplete => "1-Star alignment complete",
            Self::TwoStarComplete => "2-Star alignment complete",
            Self::Synced => "Mount synced to target",
            Self::SlewArrived => "Slew complete — check centering",
            Self::SlewAborted => "Slew aborted",
            Self::MountParked => "Mount parked at home",
            Self::AlignCleared => "Alignment model cleared",
            Self::MeridianLimitHit => "Meridian limit reached — flip required",
            Self::MountObstructed => "Mount obstructed — pick a clear star or flip pier",
            Self::StarBlocked => "Star blocked by tripod — pick another",
            Self::Unbalanced => "UNBALANCED: Add/slide counterweight!",
            Self::CenterStar => "Center the star in the finder, then in the eyepiece within 2′ and retry",
        }
    }

    /// Compact 20-character LCD notice line.
    pub const fn lcd_line(self) -> &'static str {
        match self {
            Self::None => "",
            Self::AlignRequired => "ALIGN 1/2-STAR FIRST",
            Self::BelowHorizon => "TARGET BELOW HORIZON",
            Self::NotPluggedIn => "CONNECT HAND PAD",
            Self::StarsTooClose => "STARS TOO CLOSE!",
            Self::OneStarComplete => "1-STAR ALIGN OK!",
            Self::TwoStarComplete => "2-STAR ALIGN OK!",
            Self::Synced => "SYNCED TO TARGET",
            Self::SlewArrived => "SLEW COMPLETE",
            Self::SlewAborted => "SLEW ABORTED",
            Self::MountParked => "MOUNT PARKED",
            Self::AlignCleared => "ALIGNMENT CLEARED",
            Self::MeridianLimitHit => "MERIDIAN LIMIT HIT!",
            Self::MountObstructed => "MOUNT OBSTRUCTED!",
            Self::StarBlocked => "STAR BLOCKED TRIPOD!",
            Self::Unbalanced => "UNBALANCED: ADD CW!",
            Self::CenterStar => "CENTER STAR FIRST",
        }
    }
}

/// High-level action emitted by keypad presses so server rules can drive the mount actuators.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PadAction {
    None,
    StartSlew { az_rad: f32, alt_rad: f32 },
    ManualNudge { d_az_rad: f32, d_alt_rad: f32 },
    StopSlew,
    MeridianFlip { new_pier: PierSide, az_rad: f32, alt_rad: f32 },
    ParkMount { az_rad: f32, alt_rad: f32 },
    Aligned(AlignmentMode),
    Synced,
    Warning(PadNotice),
}

component! {
    /// Network-replicated state of the physical equatorial GoTo hand controller.
    /// Fixed-size zero-padding `repr(C)` layout (`104` bytes) with no heap allocations.
    pub struct GotoPad: nearby {
        /// Solved 2-star sky-to-mount 3D attitude quaternion (`true_eq -> mount_eq`).
        model_quat: Quat = Quat::NONE,
        /// 1-star RA index offset in radians.
        offset_ra_rad: f32 = 0.0,
        /// 1-star Dec offset or 2-star solved Dec index offset in radians.
        offset_dec_rad: f32 = 0.0,
        /// Local RA sync residual trim in radians.
        sync_ra_rad: f32 = 0.0,
        /// Local Dec sync residual trim in radians.
        sync_dec_rad: f32 = 0.0,
        /// Saved Star 1 apparent local longitude (rad) during 2-star calibration.
        star1_true_ra: f32 = 0.0,
        /// Saved Star 1 apparent local Dec (rad) during 2-star calibration.
        star1_true_dec: f32 = 0.0,
        /// Saved Star 1 measured mount encoder RA (rad) during 2-star calibration.
        star1_mount_ra: f32 = 0.0,
        /// Saved Star 1 measured mount encoder Dec (rad) during 2-star calibration.
        star1_mount_dec: f32 = 0.0,
        /// Physical mount unaligned home RA encoder offset (rad).
        home_err_ra_rad: f32 = UNALIGNED_ERR_RA_RAD,
        /// Physical mount unaligned home Dec encoder offset (rad).
        home_err_dec_rad: f32 = UNALIGNED_ERR_DEC_RAD,
        /// Measured polar alignment error estimate from the 2-star solution (degrees).
        polar_error_est_deg: f32 = 0.0,
        /// Active GoTo or pending flip target true J2000 RA (rad).
        target_ra_rad: f32 = 0.0,
        /// Active GoTo or pending flip target true J2000 Dec (rad).
        target_dec_rad: f32 = 0.0,
        /// Commanded physical world azimuth (rad) for the active/pending slew.
        slew_cmd_az_rad: f32 = 0.0,
        /// Commanded physical world altitude (rad) for the active/pending slew.
        slew_cmd_alt_rad: f32 = 0.0,
        /// Live angular distance remaining during an active slew (degrees).
        slew_remaining_deg: f32 = 0.0,
        screen: u8 = SCREEN_HOME,
        prev_screen: u8 = SCREEN_HOME,
        align_mode: u8 = ALIGN_UNALIGNED,
        align_plan: u8 = 1,
        align_step: u8 = ALIGN_STEP_MODE,
        align_stars_done: u8 = 0,
        align_star_1: u8 = NO_INDEX,
        align_star_2: u8 = NO_INDEX,
        cursor: u8 = 0,
        catalog_step: u8 = CATALOG_STEP_CATEGORY,
        catalog_cat: u8 = CAT_SOLAR_SYSTEM,
        slew_rate: u8 = RATE_AUTO,
        pier_side: u8 = PIER_EAST,
        pending_pier_side: u8 = PIER_EAST,
        target_kind: u8 = TARGET_NONE,
        target_index: u8 = NO_INDEX,
        notice: u8 = NOTICE_NONE,
        flip_reason: u8 = FLIP_NONE,
        plugged_in: bool = false,
        tracking: bool = true,
        slewing: bool = false,
        parked: bool = false,
        meridian_warning: bool = false,
        allow_unaligned_goto: bool = false,
    }
}

/// Register the `GotoPad` component with a `World`.
pub fn register(world: &mut World) {
    world.register::<GotoPad>();
}

// ---- Pure Astronomy & Coordinate Helpers -------------------------------------------------------

/// Rigid world direction (`+X` east, `+Y` up, `+Z` south) from `(az_rad, alt_rad)`.
pub fn world_from_az_alt(az_rad: f32, alt_rad: f32) -> Vec3 {
    let (s_az, c_az) = sin_cos(az_rad);
    let (s_alt, c_alt) = sin_cos(alt_rad.clamp(-FRAC_PI_2, FRAC_PI_2));
    Vec3::new(s_az * c_alt, s_alt, -c_az * c_alt)
}

/// Converts a J2000 equatorial unit vector into `(ra_rad, dec_rad)` with `ra_rad` in `[0, 2π)`.
pub fn vec_to_ra_dec(v: Vec3) -> (f32, f32) {
    let u = v.direction_or(Vec3::Z);
    let ra = atan2(u.y, u.x).rem_euclid(TAU);
    let dec = asin(u.z.clamp(-1.0, 1.0));
    (if ra >= TAU { 0.0 } else { ra }, dec)
}

/// Unrefracted J2000 direction for geometric encoder calibration.
fn rigid_to_world(sky: &SkyState, v: Vec3) -> Vec3 {
    (sky.axes[0] * v.x + sky.axes[1] * v.y + sky.axes[2] * v.z).direction_or(Vec3::Y)
}

/// A fixed equatorial basis at the mount. Longitude is -HA, so the polar
/// tilt and encoder zeroes stay fixed as the sky turns between observations.
fn local_equatorial(world: Vec3) -> (f32, f32) {
    let pole = EqSetup::true_ncp();
    vec_to_ra_dec(Vec3::new(world.dot(Vec3::X.cross(pole)), world.x, world.dot(pole)))
}

fn local_to_world(longitude: f32, dec: f32) -> Vec3 {
    let pole = EqSetup::true_ncp();
    let v = equatorial(longitude, dec);
    Vec3::X.cross(pole) * v.x + Vec3::X * v.y + pole * v.z
}

/// Angular separation in degrees between two direction vectors.
pub fn angular_separation_deg(a: Vec3, b: Vec3) -> f32 {
    let ua = a.direction_or(Vec3::Y);
    let ub = b.direction_or(Vec3::Y);
    atan2(ua.cross(ub).length(), ua.dot(ub)) * RAD_TO_DEG
}

/// Local Sidereal Time (LST) in radians `[0, 2π)` extracted directly from `SkyState`.
pub fn lst_rad(sky: &SkyState) -> f32 {
    let z_eq = sky.to_equatorial(Vec3::Y);
    let lst = atan2(z_eq.y, z_eq.x).rem_euclid(TAU);
    if lst >= TAU { 0.0 } else { lst }
}

/// Signed hour angle `LST - RA` wrapped into `(-π, π]` (`> 0` West of meridian, `< 0` East).
pub fn hour_angle_rad(ra_rad: f32, lst_rad: f32) -> f32 {
    shortest_angle_diff(ra_rad, lst_rad)
}

/// Look up an alignment star index by exact name (e.g., `"Vega"`, `"Alpheratz"`).
pub fn find_align_star(name: &str) -> Option<(usize, &'static AlignStar)> {
    ALIGN_STARS.iter().enumerate().find(|(_, star)| star.name == name)
}

/// Returns all alignment stars currently at or above `MIN_ALIGN_STAR_ALT_DEG` (`15°`).
pub fn visible_align_stars(sky: &SkyState) -> VisibleStars {
    visible_align_stars_excluding(sky, None)
}

/// Returns visible alignment stars (`>= 15°` alt), optionally excluding `star1` and any star
/// closer than `MIN_TWO_STAR_SEP_DEG` to `star1` (used when selecting the 2nd alignment star).
pub fn visible_align_stars_excluding(sky: &SkyState, exclude_star: Option<usize>) -> VisibleStars {
    let mut out = VisibleStars { indices: [NO_INDEX; ALIGN_STAR_COUNT], count: 0 };
    let ref_vec = exclude_star.and_then(|i| ALIGN_STARS.get(i)).map(|s| s.equatorial_vec());
    for (i, star) in ALIGN_STARS.iter().enumerate() {
        if exclude_star == Some(i) {
            continue;
        }
        let (alt_deg, _) = star.alt_az_deg(sky);
        if alt_deg < MIN_ALIGN_STAR_ALT_DEG {
            continue;
        }
        if let Some(rv) = ref_vec {
            let sep = angular_separation_deg(rv, star.equatorial_vec());
            if !(MIN_TWO_STAR_SEP_DEG..=MAX_TWO_STAR_SEP_DEG).contains(&sep) {
                continue;
            }
        }
        out.indices[out.count] = i as u8;
        out.count += 1;
    }
    out
}

/// Lists target indices belonging to `category` (indices into `guide::TARGETS` for Solar System,
/// Messier, Double Stars; or indices into `ALIGN_STARS` for Named Stars).
pub fn catalog_entries(category: CatalogCategory) -> ([u8; 36], usize) {
    let mut list = [NO_INDEX; 36];
    let mut count = 0usize;
    match category {
        CatalogCategory::NamedStars => {
            for (i, slot) in list.iter_mut().take(ALIGN_STAR_COUNT).enumerate() {
                *slot = i as u8;
            }
            count = ALIGN_STAR_COUNT;
        }
        CatalogCategory::SolarSystem => {
            for (i, t) in guide::TARGETS.iter().enumerate() {
                if matches!(t.kind, TargetKind::Moon | TargetKind::Planet) {
                    list[count] = i as u8;
                    count += 1;
                }
            }
        }
        CatalogCategory::DoubleStars => {
            for (i, t) in guide::TARGETS.iter().enumerate() {
                if matches!(t.kind, TargetKind::DoubleStar) {
                    list[count] = i as u8;
                    count += 1;
                }
            }
        }
        CatalogCategory::Messier => {
            for (i, t) in guide::TARGETS.iter().enumerate() {
                if matches!(
                    t.kind,
                    TargetKind::Galaxy
                        | TargetKind::Nebula
                        | TargetKind::Globular
                        | TargetKind::OpenCluster
                        | TargetKind::PlanetaryNebula
                ) {
                    list[count] = i as u8;
                    count += 1;
                }
            }
        }
    }
    (list, count)
}

/// True J2000 `(ra_rad, dec_rad)` for a `guide::TARGETS` entry at `sky`'s instant.
pub fn guide_target_ra_dec(guide_idx: usize, sky: &SkyState) -> Option<(f32, f32)> {
    let spec = guide::TARGETS.get(guide_idx)?;
    if spec.body_index.is_some() {
        // body() already includes refraction. Undo it before converting to
        // catalogue coordinates, since to_world will apply it at slew time.
        let (az, apparent) = angles(guide::target_direction(spec, sky));
        let mut alt = apparent;
        for _ in 0..5 {
            alt = apparent - crate::sky::refraction(alt, 1600.);
        }
        let eq = sky.to_equatorial(world_from_az_alt(az, alt));
        Some(vec_to_ra_dec(eq))
    } else {
        Some(((spec.ra_deg * DEG).rem_euclid(TAU), spec.dec_deg * DEG))
    }
}

/// Nominal German-equatorial pier side for a target at `ra_rad` (`HA < 0` East -> `West` pier;
/// `HA >= 0` West -> `East` pier).
pub fn nominal_pier_side(ra_rad: f32, sky: &SkyState) -> PierSide {
    let ha = hour_angle_rad(ra_rad, lst_rad(sky));
    if ha < 0.0 { PierSide::West } else { PierSide::East }
}

/// Returns `true` if the direct shortest-arc slew path from `(current_az, current_alt)` to
/// `(target_az, target_alt)` collides with the German-equatorial tripod pier or legs.
pub fn slew_path_clashes(current_az: f32, current_alt: f32, target_az: f32, target_alt: f32) -> bool {
    let d_az = shortest_angle_diff(current_az, target_az);
    let d_alt = target_alt - current_alt;
    for step in 1..=8 {
        let t = step as f32 / 8.0;
        let az = (current_az + d_az * t).rem_euclid(TAU);
        let alt = (current_alt + d_alt * t).clamp(GOTO_MIN_ALT_RAD, GOTO_MAX_ALT_RAD);
        if optics_sim::check_tripod_clash(az, alt, true) {
            return true;
        }
    }
    false
}

/// Checks whether slewing from `(current_az, current_alt)` to `(target_ra, target_az, target_alt)`
/// on `current_pier` crosses the meridian limit or would collide the OTA with the tripod legs.
pub fn check_meridian_flip(
    current_pier: PierSide,
    current_az: f32,
    current_alt: f32,
    target_ra: f32,
    target_az: f32,
    target_alt: f32,
    sky: &SkyState,
) -> MeridianCheck {
    let ha_deg = hour_angle_rad(target_ra, lst_rad(sky)) * RAD_TO_DEG;
    let preferred = if ha_deg < 0.0 { PierSide::West } else { PierSide::East };

    // Sample the direct slew path for 3D tripod-pier / tripod-leg collisions.
    if slew_path_clashes(current_az, current_alt, target_az, target_alt) {
        return MeridianCheck::TripodClash { target_pier: current_pier.opposite() };
    }

    // Check German-equatorial meridian crossing beyond the ±MERIDIAN_LIMIT_DEG allowance.
    let crossed = match current_pier {
        PierSide::West => ha_deg > MERIDIAN_LIMIT_DEG,
        PierSide::East => ha_deg < -MERIDIAN_LIMIT_DEG,
    };
    if crossed && preferred != current_pier {
        return MeridianCheck::FlipRequired { target_pier: preferred };
    }

    MeridianCheck::Clear
}

// ---- 2-Star TRIAD + Dec-Index Alignment Math ---------------------------------------------------

/// Constructs the exact 3D rotation quaternion mapping `(u1, u2)` to `(m1, m2)` via symmetric TRIAD.
fn triad_rotation(u1: Vec3, u2: Vec3, m1: Vec3, m2: Vec3) -> Option<Quat> {
    let b_u = (u1 + u2).direction()?;
    let n_u = u1.cross(u2).direction()?;
    let t_u = b_u.cross(n_u).direction()?;

    let b_m = (m1 + m2).direction()?;
    let n_m = m1.cross(m2).direction()?;
    let t_m = b_m.cross(n_m).direction()?;

    let q_u = Quat::from_axes(b_u, n_u, t_u);
    let q_m = Quat::from_axes(b_m, n_m, t_m);
    Some((q_m * q_u.inverse()).normalized())
}

/// Wraps an angle into `(-π/2, π/2]` for declination-offset candidate evaluation.
fn wrap_half_pi(a: f32) -> f32 {
    let mut x = a;
    while x > FRAC_PI_2 {
        x -= PI;
    }
    while x <= -FRAC_PI_2 {
        x += PI;
    }
    x
}

/// Solves `(model_quat, dec_index_rad, polar_error_est_deg)` from two well-separated star
/// correspondences `(true_ra, true_dec) -> (enc_ra, enc_dec)`.
fn solve_two_star_model(
    true1: (f32, f32),
    enc1: (f32, f32),
    true2: (f32, f32),
    enc2: (f32, f32),
) -> Option<(Quat, f32, f32)> {
    let u1 = equatorial(true1.0, true1.1);
    let u2 = equatorial(true2.0, true2.1);
    let sep_deg = angular_separation_deg(u1, u2);
    if !(MIN_TWO_STAR_SEP_DEG..=MAX_TWO_STAR_SEP_DEG).contains(&sep_deg) {
        return None;
    }

    let cos_true = u1.dot(u2).clamp(-1.0, 1.0);
    let d_ra_enc = enc1.0 - enc2.0;
    let cos_dra = cos(d_ra_enc);
    let denom = 1.0 - cos_dra;
    let avg_dec_off = 0.5 * ((enc1.1 - true1.1) + (enc2.1 - true2.1));

    // Closed-form exact declination-index invariant:
    // cos(dec1_e + dec2_e - 2*ddec) = [(1 + cos_dra)*cos(dec1_e - dec2_e) - 2*(u1·u2)] / (1 - cos_dra)
    // Almost equal hour angles cannot constrain the Dec zero. Include
    // the nominal factory index instead of silently dropping the full offset.
    let mut candidates = [0., UNALIGNED_ERR_DEC_RAD, 0., 0.];
    let mut n_cand = 2usize;
    if denom.abs() > 0.03 {
        let k = ((1.0 + cos_dra) * cos(enc1.1 - enc2.1) - 2.0 * cos_true) / denom;
        if k.abs() <= 1.0 + 1e-4 {
            let phi = acos(k.clamp(-1.0, 1.0));
            let s = enc1.1 + enc2.1;
            let c1 = wrap_half_pi(0.5 * (s - phi));
            let c2 = wrap_half_pi(0.5 * (s + phi));
            let max_dec_idx = 30.0 * DEG;
            if c1.abs() <= max_dec_idx {
                candidates[n_cand] = c1;
                n_cand += 1;
            }
            if c2.abs() <= max_dec_idx {
                candidates[n_cand] = c2;
                n_cand += 1;
            }
        }
    }

    let mut best: Option<(f32, Quat, f32, f32)> = None;
    for &ddec in &candidates[..n_cand] {
        let m1 = equatorial(enc1.0, (enc1.1 - ddec).clamp(-FRAC_PI_2, FRAC_PI_2));
        let m2 = equatorial(enc2.0, (enc2.1 - ddec).clamp(-FRAC_PI_2, FRAC_PI_2));
        let Some(q) = triad_rotation(u1, u2, m1, m2) else { continue };

        // Evaluate star fit residual + physical polar axis tilt.
        let fit_err = angular_separation_deg(q.turn(u1), m1) + angular_separation_deg(q.turn(u2), m2);
        let pole_est = q.inverse().turn(Vec3::Z);
        let polar_err_deg = angular_separation_deg(pole_est, Vec3::Z);
        let dec_prior = (ddec - avg_dec_off).abs() * RAD_TO_DEG;
        // Strongly prefer solutions that fit both stars exactly, then smallest physical polar tilt.
        let score = fit_err * 50.0 + polar_err_deg + 0.15 * dec_prior;
        if best.is_none_or(|(bs, _, _, _)| score < bs) {
            best = Some((score, q, ddec, polar_err_deg));
        }
    }

    best.map(|(_, q, ddec, polar_err_deg)| (q, ddec, polar_err_deg))
}

// ---- LCD Formatting Helpers --------------------------------------------------------------------

/// Pads or truncates text cleanly to exactly `LCD_COLS` (`20`) characters.
pub fn lcd_line(text: &str) -> String {
    let mut out = String::with_capacity(LCD_COLS + 4);
    let mut chars = 0usize;
    for ch in text.chars() {
        if chars >= LCD_COLS {
            break;
        }
        out.push(ch);
        chars += 1;
    }
    while chars < LCD_COLS {
        out.push(' ');
        chars += 1;
    }
    out
}

/// Formats an RA or LST angle in radians as `"HH:MM"` (`00:00`..`23:59`).
pub fn format_ra_hm(ra_rad: f32) -> String {
    let total_min = ((ra_rad.rem_euclid(TAU) / TAU) * 1440.0).floor() as i32;
    let wrapped = total_min.rem_euclid(1440);
    format!("{:02}:{:02}", wrapped / 60, wrapped % 60)
}

/// Formats a declination angle in radians as `"+DD.D°"` or `"-DD.D°"`.
pub fn format_dec_deg(dec_rad: f32) -> String {
    let deg = (dec_rad * RAD_TO_DEG).clamp(-90.0, 90.0);
    format!("{deg:+05.1}°")
}

// ---- GotoPad Implementation --------------------------------------------------------------------

impl GotoPad {
    /// Standalone powered handset using the original sidereal rate presets.
    pub fn new_plugged() -> Self {
        Self { plugged_in: true, slew_rate: RATE_MAX, ..Self::default() }
    }

    /// Plugs or unplugs the coiled RJ-12 hand controller cable.
    pub fn plug(&mut self, plugged: bool) {
        self.plugged_in = plugged;
        if !plugged {
            self.slewing = false;
            self.screen = PadScreen::Home.as_u8();
            self.notice = PadNotice::NotPluggedIn.as_u8();
        } else if self.notice() == PadNotice::NotPluggedIn {
            self.notice = PadNotice::None.as_u8();
        }
    }

    /// Configures the mount's unaligned mechanical home encoder offset in degrees.
    pub fn set_home_error_deg(&mut self, ra_deg: f32, dec_deg: f32) {
        self.home_err_ra_rad = ra_deg * DEG;
        self.home_err_dec_rad = dec_deg * DEG;
    }

    /// Clears the 1-star / 2-star sky model and returns to `Unaligned`.
    pub fn clear_alignment(&mut self) {
        self.model_quat = Quat::NONE;
        self.offset_ra_rad = 0.0;
        self.offset_dec_rad = 0.0;
        self.sync_ra_rad = 0.0;
        self.sync_dec_rad = 0.0;
        self.star1_true_ra = 0.0;
        self.star1_true_dec = 0.0;
        self.star1_mount_ra = 0.0;
        self.star1_mount_dec = 0.0;
        self.polar_error_est_deg = 0.0;
        self.align_mode = AlignmentMode::Unaligned.as_u8();
        self.align_stars_done = 0;
        self.align_star_1 = NO_INDEX;
        self.align_star_2 = NO_INDEX;
        self.notice = PadNotice::AlignCleared.as_u8();
    }

    pub const fn screen(&self) -> PadScreen {
        PadScreen::from_u8(self.screen)
    }

    pub const fn alignment_mode(&self) -> AlignmentMode {
        AlignmentMode::from_u8(self.align_mode)
    }

    pub const fn is_aligned(&self) -> bool {
        self.align_mode != ALIGN_UNALIGNED
    }

    pub const fn slew_rate(&self) -> SlewRate {
        SlewRate::from_u8(self.slew_rate)
    }

    pub const fn pier_side(&self) -> PierSide {
        PierSide::from_u8(self.pier_side)
    }

    pub const fn notice(&self) -> PadNotice {
        PadNotice::from_u8(self.notice)
    }

    pub const fn catalog_category(&self) -> CatalogCategory {
        CatalogCategory::from_u8(self.catalog_cat)
    }

    /// Cycle the active hand-controller slew presets.
    pub fn cycle_slew_rate(&mut self) -> SlewRate {
        let next = self.slew_rate().next();
        self.slew_rate = next.as_u8();
        next
    }

    /// Returns the short uppercase name of the active/pending target for the LCD.
    pub fn active_target_name(&self) -> &'static str {
        match self.target_kind {
            TARGET_GUIDE => guide::TARGETS.get(self.target_index as usize).map_or("TARGET", |t| t.id),
            TARGET_ALIGN_STAR => ALIGN_STARS.get(self.target_index as usize).map_or("STAR", |s| s.name),
            TARGET_PARK => "PARK HOME",
            _ => "NONE",
        }
    }

    // ---- Physical Mount Kinematics & Sky Model -------------------------------------------------

    /// Reads the mount's mechanical encoder `(enc_ra_rad, enc_dec_rad)` corresponding to a tube
    /// physically aimed at `actual_world_dir` on an EQ mount with `eq`'s polar axis tilt.
    pub fn actual_world_to_mount_enc(&self, actual_world_dir: Vec3, eq: &EqSetup) -> (f32, f32) {
        let q_polar = Quat::between(EqSetup::true_ncp(), eq.polar_axis());
        let un_tilted = q_polar.inverse().turn(actual_world_dir.direction_or(Vec3::Y));
        let (mech_ra, mech_dec) = local_equatorial(un_tilted);
        let enc_ra = (mech_ra + self.home_err_ra_rad).rem_euclid(TAU);
        let enc_dec = (mech_dec + self.home_err_dec_rad).clamp(-FRAC_PI_2, FRAC_PI_2);
        (enc_ra, enc_dec)
    }

    /// Physical world direction the optical tube actually points when the mount moves its
    /// encoders to `(enc_ra_rad, enc_dec_rad)` under `eq`'s polar axis tilt and home index error.
    pub fn mount_enc_to_actual_world(&self, enc_ra_rad: f32, enc_dec_rad: f32, eq: &EqSetup) -> Vec3 {
        let mech_ra = (enc_ra_rad - self.home_err_ra_rad).rem_euclid(TAU);
        let mech_dec = (enc_dec_rad - self.home_err_dec_rad).clamp(-FRAC_PI_2, FRAC_PI_2);
        let w_ideal = local_to_world(mech_ra, mech_dec);
        let q_polar = Quat::between(EqSetup::true_ncp(), eq.polar_axis());
        q_polar.turn(w_ideal).direction_or(w_ideal)
    }

    /// Applies the active alignment model (`Unaligned`, `OneStar`, or `TwoStar` + Sync trim)
    /// to convert apparent local `(true_ra, true_dec)` into commanded mount encoder coordinates.
    pub fn predict_mount_enc(&self, true_ra: f32, true_dec: f32) -> (f32, f32) {
        match self.alignment_mode() {
            AlignmentMode::Unaligned => (true_ra.rem_euclid(TAU), true_dec.clamp(-FRAC_PI_2, FRAC_PI_2)),
            AlignmentMode::OneStar => (
                (true_ra + self.offset_ra_rad + self.sync_ra_rad).rem_euclid(TAU),
                (true_dec + self.offset_dec_rad + self.sync_dec_rad).clamp(-FRAC_PI_2, FRAC_PI_2),
            ),
            AlignmentMode::TwoStar => {
                let v_pred = self.model_quat.turn(equatorial(true_ra, true_dec));
                let (ra, dec) = vec_to_ra_dec(v_pred);
                (
                    (ra + self.sync_ra_rad).rem_euclid(TAU),
                    (dec + self.offset_dec_rad + self.sync_dec_rad).clamp(-FRAC_PI_2, FRAC_PI_2),
                )
            }
        }
    }

    /// Computes the actual world direction where the physical mount lands when GoTo commands
    /// true J2000 `(true_ra, true_dec)` under the active alignment model.
    pub fn commanded_goto_world(&self, true_ra: f32, true_dec: f32, eq: &EqSetup, sky: &SkyState) -> Vec3 {
        self.command_direction(sky.to_world(equatorial(true_ra, true_dec)), eq)
    }

    fn command_direction(&self, world: Vec3, eq: &EqSetup) -> Vec3 {
        let (lon, dec) = local_equatorial(world);
        let (enc_ra, enc_dec) = self.predict_mount_enc(lon, dec);
        self.mount_enc_to_actual_world(enc_ra, enc_dec, eq)
    }

    /// Apply the nominal factory index when acquiring the first star. Polar
    /// tilt and deviations from the factory zero still need manual centering.
    fn acquisition_world(&self, ra: f32, dec: f32, eq: &EqSetup, sky: &SkyState) -> Vec3 {
        if self.is_aligned() {
            return self.commanded_goto_world(ra, dec, eq, sky);
        }
        // Coarse compass and latitude scale readings get an unaligned
        // head into finder range without knowing its precise polar error.
        let rough = EqSetup {
            level_x_deg: 0.,
            level_z_deg: 0.,
            polar_az_err_deg: (eq.azimuth_deg() / 5.).round() * 5.,
            polar_alt_err_deg: (eq.polar_alt_err_deg / 5.).round() * 5.,
            ..EqSetup::default()
        };
        let tilt = Quat::between(EqSetup::true_ncp(), rough.polar_axis());
        let (lon, lat) = local_equatorial(tilt.inverse().turn(sky.to_world(equatorial(ra, dec))));
        self.mount_enc_to_actual_world(lon + UNALIGNED_ERR_RA_RAD, lat + UNALIGNED_ERR_DEC_RAD, eq)
    }

    /// Resolve a celestial destination at the instant the axes will reach it.
    /// Park and mechanical flips have fixed horizontal endpoints.
    pub fn refresh_destination(&mut self, eq: &EqSetup, sky: &SkyState) -> bool {
        let ra = self.target_ra_rad;
        let dec = self.target_dec_rad;
        let world = match self.target_kind {
            TARGET_GUIDE => {
                let Some(spec) = guide::TARGETS.get(self.target_index as usize) else { return false };
                self.command_direction(guide::target_direction(spec, sky), eq)
            }
            TARGET_ALIGN_STAR if self.align_step == ALIGN_STEP_CENTER => {
                self.acquisition_world(ra, dec, eq, sky)
            }
            TARGET_ALIGN_STAR => self.commanded_goto_world(ra, dec, eq, sky),
            _ => return false,
        };
        let (az, alt) = angles(world);
        self.slew_cmd_az_rad = az;
        self.slew_cmd_alt_rad = alt.clamp(GOTO_MIN_ALT_RAD, GOTO_MAX_ALT_RAD);
        true
    }

    /// Geometric pointing error in degrees between the physical GoTo landing direction and the true
    /// sky direction of `(true_ra, true_dec)` under the current alignment model.
    pub fn pointing_error_deg(&self, true_ra: f32, true_dec: f32, eq: &EqSetup, sky: &SkyState) -> f32 {
        let true_world = rigid_to_world(sky, equatorial(true_ra, true_dec));
        let landed = self.command_direction(true_world, eq);
        angular_separation_deg(landed, true_world)
    }

    // ---- 1-Star / 2-Star Alignment & Sync ------------------------------------------------------

    /// Confirms centering an alignment star (`star_idx` in `ALIGN_STARS`) when the tube is
    /// aimed at an unrefracted geometric direction. Live keypad observations use the apparent star.
    /// - For the 1st star: computes the exact RA/Dec index offset (`AlignmentMode::OneStar`).
    /// - For the 2nd star (in 2-Star plan or upgrading from 1-Star): solves the full 2-Star
    ///   3D sky model (`model_quat` + Dec index) and estimates polar alignment error.
    pub fn confirm_align_star(
        &mut self,
        star_idx: usize,
        actual_world_dir: Vec3,
        eq: &EqSetup,
        sky: &SkyState,
    ) -> Result<AlignmentMode, PadNotice> {
        let Some(star) = ALIGN_STARS.get(star_idx) else {
            return Err(PadNotice::AlignRequired);
        };
        self.confirm_direction(
            star_idx,
            rigid_to_world(sky, star.equatorial_vec()),
            actual_world_dir,
            eq,
            sky,
        )
    }

    fn confirm_direction(
        &mut self,
        star_idx: usize,
        reference: Vec3,
        actual_world_dir: Vec3,
        eq: &EqSetup,
        sky: &SkyState,
    ) -> Result<AlignmentMode, PadNotice> {
        // Only a measured direction at the star can constrain the pointing model.
        if !actual_world_dir
            .direction()
            .is_some_and(|dir| angular_separation_deg(dir, reference) <= ALIGN_CONFIRM_MAX_ERR_DEG)
        {
            self.notice = NOTICE_CENTER_STAR;
            return Err(PadNotice::CenterStar);
        }
        let star = ALIGN_STARS[star_idx];
        let (true_ra, true_dec) = local_equatorial(reference);
        let (enc_ra, enc_dec) = self.actual_world_to_mount_enc(actual_world_dir, eq);

        // First alignment star (or 1-star calibration).
        if self.align_stars_done == 0 || self.align_plan <= 1 {
            self.star1_true_ra = true_ra;
            self.star1_true_dec = true_dec;
            self.star1_mount_ra = enc_ra;
            self.star1_mount_dec = enc_dec;
            self.align_star_1 = star_idx as u8;
            self.align_star_2 = NO_INDEX;
            self.offset_ra_rad = shortest_angle_diff(true_ra, enc_ra);
            self.offset_dec_rad = enc_dec - true_dec;
            self.sync_ra_rad = 0.0;
            self.sync_dec_rad = 0.0;
            self.model_quat = Quat::NONE;
            self.polar_error_est_deg = 0.0;
            self.align_stars_done = 1;
            self.align_mode = ALIGN_ONE_STAR;
            self.pier_side = nominal_pier_side(star.ra_deg * DEG, sky).as_u8();
            self.notice = NOTICE_ONE_STAR_OK;
            return Ok(AlignmentMode::OneStar);
        }

        // Second alignment star -> solve full 2-star model.
        let Some((q, dec_idx, polar_est)) = solve_two_star_model(
            (self.star1_true_ra, self.star1_true_dec),
            (self.star1_mount_ra, self.star1_mount_dec),
            (true_ra, true_dec),
            (enc_ra, enc_dec),
        ) else {
            self.notice = NOTICE_STARS_TOO_CLOSE;
            return Err(PadNotice::StarsTooClose);
        };

        self.model_quat = q;
        self.offset_dec_rad = dec_idx;
        self.sync_ra_rad = 0.0;
        self.sync_dec_rad = 0.0;
        self.polar_error_est_deg = polar_est;
        self.align_star_2 = star_idx as u8;
        self.align_stars_done = 2;
        self.align_mode = ALIGN_TWO_STAR;
        self.pier_side = nominal_pier_side(star.ra_deg * DEG, sky).as_u8();
        self.notice = NOTICE_TWO_STAR_OK;
        Ok(AlignmentMode::TwoStar)
    }

    /// Syncs the mount model to any known celestial target `(true_ra, true_dec)` currently
    /// centered at `actual_world_dir`.
    pub fn sync_to_star(
        &mut self,
        true_ra: f32,
        true_dec: f32,
        actual_world_dir: Vec3,
        eq: &EqSetup,
        sky: &SkyState,
    ) -> PadNotice {
        self.sync_direction(rigid_to_world(sky, equatorial(true_ra, true_dec)), actual_world_dir, eq)
    }

    fn sync_direction(&mut self, reference: Vec3, actual_world_dir: Vec3, eq: &EqSetup) -> PadNotice {
        let (true_ra, true_dec) = local_equatorial(reference);
        let (enc_ra, enc_dec) = self.actual_world_to_mount_enc(actual_world_dir, eq);
        match self.alignment_mode() {
            AlignmentMode::Unaligned => {
                self.star1_true_ra = true_ra.rem_euclid(TAU);
                self.star1_true_dec = true_dec;
                self.star1_mount_ra = enc_ra;
                self.star1_mount_dec = enc_dec;
                self.offset_ra_rad = shortest_angle_diff(true_ra, enc_ra);
                self.offset_dec_rad = enc_dec - true_dec;
                self.sync_ra_rad = 0.0;
                self.sync_dec_rad = 0.0;
                self.align_stars_done = 1;
                self.align_mode = ALIGN_ONE_STAR;
            }
            AlignmentMode::OneStar => {
                self.offset_ra_rad = shortest_angle_diff(true_ra, enc_ra);
                self.offset_dec_rad = enc_dec - true_dec;
                self.sync_ra_rad = 0.0;
                self.sync_dec_rad = 0.0;
            }
            AlignmentMode::TwoStar => {
                let v_pred = self.model_quat.turn(equatorial(true_ra, true_dec));
                let (pred_ra, pred_dec) = vec_to_ra_dec(v_pred);
                self.sync_ra_rad = shortest_angle_diff(pred_ra, enc_ra);
                self.sync_dec_rad = enc_dec - (pred_dec + self.offset_dec_rad);
            }
        }
        self.notice = NOTICE_SYNCED;
        PadNotice::Synced
    }

    // ---- GoTo Slewing, Meridian Flip & Tracking ------------------------------------------------

    /// Requests a GoTo slew to an equatorial target, checking cable connection, horizon limit,
    /// alignment status, meridian-flip requirement, and tripod-leg clash.
    #[allow(clippy::too_many_arguments)]
    pub fn request_goto_equatorial(
        &mut self,
        target_kind: u8,
        target_index: u8,
        true_ra: f32,
        true_dec: f32,
        current_az: f32,
        current_alt: f32,
        eq: &EqSetup,
        sky: &SkyState,
    ) -> PadAction {
        if !self.plugged_in {
            self.notice = NOTICE_NOT_PLUGGED_IN;
            return PadAction::Warning(PadNotice::NotPluggedIn);
        }

        let true_world = sky.to_world(equatorial(true_ra, true_dec));
        let (true_alt_deg, _) = guide::alt_az_deg(true_world);
        if true_alt_deg <= 0.0 {
            self.notice = NOTICE_BELOW_HORIZON;
            return PadAction::Warning(PadNotice::BelowHorizon);
        }

        if !self.is_aligned() && !self.allow_unaligned_goto {
            self.notice = NOTICE_ALIGN_REQUIRED;
            return PadAction::Warning(PadNotice::AlignRequired);
        }

        let cmd_world = self.commanded_goto_world(true_ra, true_dec, eq, sky);
        let (cmd_az, cmd_alt) = angles(cmd_world);
        let cmd_alt = cmd_alt.clamp(GOTO_MIN_ALT_RAD, GOTO_MAX_ALT_RAD);

        self.target_kind = target_kind;
        self.target_index = target_index;
        self.target_ra_rad = true_ra.rem_euclid(TAU);
        self.target_dec_rad = true_dec;
        self.slew_cmd_az_rad = cmd_az;
        self.slew_cmd_alt_rad = cmd_alt;
        self.parked = false;

        match check_meridian_flip(self.pier_side(), current_az, current_alt, true_ra, cmd_az, cmd_alt, sky) {
            MeridianCheck::FlipRequired { target_pier } => {
                self.prev_screen = self.screen;
                self.screen = SCREEN_MERIDIAN_FLIP;
                self.pending_pier_side = target_pier.as_u8();
                self.flip_reason = FLIP_MERIDIAN;
                self.slewing = false;
                self.meridian_warning = true;
                PadAction::None
            }
            MeridianCheck::TripodClash { target_pier } => {
                self.prev_screen = self.screen;
                self.screen = SCREEN_MERIDIAN_FLIP;
                self.pending_pier_side = target_pier.as_u8();
                self.flip_reason = FLIP_TRIPOD_CLASH;
                self.slewing = false;
                self.meridian_warning = true;
                PadAction::None
            }
            MeridianCheck::Clear => {
                self.begin_slew_internal(current_az, current_alt);
                PadAction::StartSlew { az_rad: self.slew_cmd_az_rad, alt_rad: self.slew_cmd_alt_rad }
            }
        }
    }

    /// Convenience helper to request a GoTo slew to any of the 36 `guide::TARGETS`.
    pub fn request_goto_guide_target(
        &mut self,
        guide_idx: usize,
        current_az: f32,
        current_alt: f32,
        eq: &EqSetup,
        sky: &SkyState,
    ) -> PadAction {
        let Some((ra, dec)) = guide_target_ra_dec(guide_idx, sky) else {
            return PadAction::None;
        };
        self.request_goto_equatorial(TARGET_GUIDE, guide_idx as u8, ra, dec, current_az, current_alt, eq, sky)
    }

    fn begin_slew_internal(&mut self, current_az: f32, current_alt: f32) {
        let cur_dir = world_from_az_alt(current_az, current_alt);
        let dst_dir = world_from_az_alt(self.slew_cmd_az_rad, self.slew_cmd_alt_rad);
        self.slew_remaining_deg = angular_separation_deg(cur_dir, dst_dir);
        self.slewing = true;
        self.meridian_warning = false;
        self.flip_reason = FLIP_NONE;
        self.notice = NOTICE_NONE;
        self.screen = SCREEN_SLEWING;
    }

    /// Records that a tripod-leg obstruction halted the active slew so alignment cannot be
    /// confirmed until the player picks a clear star or flips the pier.
    pub fn mark_obstructed(&mut self) {
        self.slewing = false;
        if self.screen == SCREEN_ALIGN_SELECT && self.align_step == ALIGN_STEP_CENTER {
            self.align_step = ALIGN_STEP_OBSTRUCTED;
        }
        self.notice = NOTICE_MOUNT_OBSTRUCTED;
    }

    /// Records that the equatorial mount is severely unbalanced and rejected a GoTo slew.
    pub fn mark_unbalanced(&mut self) {
        self.slewing = false;
        if self.screen == SCREEN_SLEWING {
            self.screen = SCREEN_HOME;
        }
        self.notice = NOTICE_UNBALANCED;
    }

    /// Both types of slew return to the centering prompt during alignment.
    pub fn finish_slew(&mut self) {
        self.slewing = false;
        self.slew_remaining_deg = 0.0;
        if self.screen == SCREEN_SLEWING {
            self.screen = if self.target_kind == TARGET_ALIGN_STAR && self.align_step == ALIGN_STEP_CENTER {
                SCREEN_ALIGN_SELECT
            } else {
                SCREEN_HOME
            };
        }
        self.notice = if self.target_kind == TARGET_PARK { NOTICE_PARKED } else { NOTICE_SLEW_ARRIVED };
    }

    /// Confirms a pending meridian flip, swaps pier side, and begins slewing to the target.
    pub fn confirm_meridian_flip(&mut self, current_az: f32, current_alt: f32) -> PadAction {
        if self.screen != SCREEN_MERIDIAN_FLIP {
            return PadAction::None;
        }
        // A manual pier change has no new catalogue target.
        if self.flip_reason == FLIP_NONE {
            self.target_kind = TARGET_NONE;
        }
        let new_pier = PierSide::from_u8(self.pending_pier_side);
        self.pier_side = new_pier.as_u8();
        if self.target_kind == TARGET_ALIGN_STAR && self.prev_screen == SCREEN_ALIGN_SELECT {
            self.align_step = ALIGN_STEP_CENTER;
        }
        self.begin_slew_internal(current_az, current_alt);
        PadAction::MeridianFlip { new_pier, az_rad: self.slew_cmd_az_rad, alt_rad: self.slew_cmd_alt_rad }
    }

    /// Advances an active GoTo slew by `dt` seconds at `max_rate_deg_s` along the shortest azimuth arc.
    /// Returns `(new_az_rad, new_alt_rad, arrived)`.
    pub fn tick_slew_with_rate(
        &mut self,
        current_az: f32,
        current_alt: f32,
        dt: f32,
        max_rate_deg_s: f32,
    ) -> (f32, f32, bool) {
        let az = current_az.rem_euclid(TAU);
        if !self.slewing || !self.plugged_in || dt <= 0.0 {
            return (az, current_alt, false);
        }
        let d_az = shortest_angle_diff(az, self.slew_cmd_az_rad);
        let d_alt = self.slew_cmd_alt_rad - current_alt;
        let dist = (d_az * d_az + d_alt * d_alt).sqrt();
        // Brake through the last fraction of a second without coasting
        // asymptotically behind a moving star.
        let cruise = max_rate_deg_s.max(0.1) * DEG;
        let max_step = cruise.min((2. * cruise * dist / 0.3).sqrt()) * dt;
        if dist <= max_step || dist <= GOTO_ARRIVE_TOL_RAD {
            self.finish_slew();
            return (self.slew_cmd_az_rad, self.slew_cmd_alt_rad, true);
        }
        let frac = max_step / dist;
        let new_az = (az + d_az * frac).rem_euclid(TAU);
        let new_alt = (current_alt + d_alt * frac).clamp(GOTO_MIN_ALT_RAD, GOTO_MAX_ALT_RAD);
        let cur_dir = world_from_az_alt(new_az, new_alt);
        let dst_dir = world_from_az_alt(self.slew_cmd_az_rad, self.slew_cmd_alt_rad);
        self.slew_remaining_deg = angular_separation_deg(cur_dir, dst_dir);
        (new_az, new_alt, false)
    }

    /// Advances an active GoTo slew by `dt` seconds along the shortest azimuth arc.
    /// Returns `(new_az_rad, new_alt_rad, arrived)`.
    pub fn tick_slew(&mut self, current_az: f32, current_alt: f32, dt: f32) -> (f32, f32, bool) {
        self.tick_slew_with_rate(current_az, current_alt, dt, SLEW_RATE_MAX_DEG_S)
    }

    /// Checks whether sidereal tracking at `(current_az, current_alt)` has carried the tube past
    /// the German-equatorial meridian safety limit (`+MERIDIAN_LIMIT_DEG` while on `PierSide::West`).
    /// Returns `true` and transitions to `MeridianFlipPrompt` when a flip is required.
    pub fn tick_tracking(&mut self, current_az: f32, current_alt: f32, sky: &SkyState) -> bool {
        if !self.plugged_in || !self.tracking || self.slewing || self.parked {
            return false;
        }
        let dir = world_from_az_alt(current_az, current_alt);
        let (ra, dec) = vec_to_ra_dec(sky.to_equatorial(dir));
        let ha_deg = hour_angle_rad(ra, lst_rad(sky)) * RAD_TO_DEG;
        let hit_limit = self.pier_side() == PierSide::West && ha_deg > MERIDIAN_LIMIT_DEG;
        let hit_clash = optics_sim::check_tripod_clash(current_az, current_alt, true);
        if hit_limit || hit_clash {
            self.tracking = false;
            self.meridian_warning = true;
            self.target_ra_rad = ra;
            self.target_dec_rad = dec;
            self.slew_cmd_az_rad = current_az.rem_euclid(TAU);
            self.slew_cmd_alt_rad = current_alt.clamp(GOTO_MIN_ALT_RAD, GOTO_MAX_ALT_RAD);
            self.pending_pier_side = self.pier_side().opposite().as_u8();
            self.flip_reason = if hit_clash { FLIP_TRIPOD_CLASH } else { FLIP_MERIDIAN };
            self.prev_screen = self.screen;
            self.screen = SCREEN_MERIDIAN_FLIP;
            self.notice = NOTICE_MERIDIAN_LIMIT;
            return true;
        }
        false
    }

    /// Computes manual directional slewing `(d_az_rad, d_alt_rad)` at the current `SlewRate`.
    pub fn manual_nudge(&self, key: PadKey, current_alt: f32, dt: f32) -> (f32, f32) {
        let step = self.slew_rate().rad_per_sec() * dt.max(0.0);
        let az_scale = 1.0 / cos(current_alt).max(0.15);
        match key {
            PadKey::Up => (0.0, step),
            PadKey::Down => (0.0, -step),
            PadKey::Right => (step * az_scale, 0.0),
            PadKey::Left => (-step * az_scale, 0.0),
            _ => (0.0, 0.0),
        }
    }

    /// Parks the mount at the North polar home position (`az = 0°`, `alt = 40.015°`).
    pub fn park_mount(&mut self, current_az: f32, current_alt: f32) -> PadAction {
        self.tracking = false;
        self.parked = true;
        self.target_kind = TARGET_PARK;
        self.target_index = NO_INDEX;
        self.slew_cmd_az_rad = PARK_AZ_RAD;
        self.slew_cmd_alt_rad = PARK_ALT_RAD;
        self.begin_slew_internal(current_az, current_alt);
        PadAction::ParkMount { az_rad: PARK_AZ_RAD, alt_rad: PARK_ALT_RAD }
    }

    // ---- Keypad State Machine ------------------------------------------------------------------

    /// Processes a physical button press on the GoTo hand controller.
    pub fn press_key(
        &mut self,
        key: PadKey,
        current_az: f32,
        current_alt: f32,
        eq: &EqSetup,
        sky: &SkyState,
    ) -> PadAction {
        if !self.plugged_in {
            self.notice = NOTICE_NOT_PLUGGED_IN;
            return PadAction::Warning(PadNotice::NotPluggedIn);
        }

        // Global keys active across all screens.
        match key {
            PadKey::Rate => {
                self.cycle_slew_rate();
                return PadAction::None;
            }
            PadKey::Stop => {
                let was_slewing = self.slewing;
                self.slewing = false;
                if self.screen == SCREEN_SLEWING || self.screen == SCREEN_MERIDIAN_FLIP {
                    self.screen =
                        if self.screen == SCREEN_MERIDIAN_FLIP { self.prev_screen } else { SCREEN_HOME };
                }
                self.flip_reason = FLIP_NONE;
                self.notice = NOTICE_SLEW_ABORTED;
                return if was_slewing { PadAction::StopSlew } else { PadAction::None };
            }
            PadKey::Menu => {
                let was_slewing = self.slewing;
                self.slewing = false;
                self.screen = SCREEN_HOME;
                self.align_step = ALIGN_STEP_MODE;
                self.cursor = 0;
                self.notice = NOTICE_NONE;
                return if was_slewing { PadAction::StopSlew } else { PadAction::None };
            }
            _ => {}
        }

        match self.screen() {
            PadScreen::Home => self.handle_home_key(key),
            PadScreen::AlignSelect => self.handle_align_key(key, current_az, current_alt, eq, sky),
            PadScreen::CatalogBrowse => self.handle_catalog_key(key, current_az, current_alt, eq, sky),
            PadScreen::Slewing => {
                if key == PadKey::Back {
                    self.slewing = false;
                    self.screen = SCREEN_HOME;
                    self.notice = NOTICE_SLEW_ABORTED;
                    PadAction::StopSlew
                } else {
                    PadAction::None
                }
            }
            PadScreen::MeridianFlipPrompt => match key {
                PadKey::Enter => {
                    self.tracking = true;
                    self.confirm_meridian_flip(current_az, current_alt)
                }
                PadKey::Back => {
                    self.screen = self.prev_screen;
                    self.flip_reason = FLIP_NONE;
                    self.notice = NOTICE_SLEW_ABORTED;
                    PadAction::None
                }
                _ => PadAction::None,
            },
            PadScreen::Utility => self.handle_utility_key(key, current_az, current_alt, eq, sky),
        }
    }

    fn handle_home_key(&mut self, key: PadKey) -> PadAction {
        self.notice = NOTICE_NONE;
        match key {
            PadKey::Up | PadKey::Left => {
                self.cursor = if self.cursor == 0 { 2 } else { self.cursor - 1 };
                PadAction::None
            }
            PadKey::Down | PadKey::Right => {
                self.cursor = (self.cursor + 1) % 3;
                PadAction::None
            }
            PadKey::Enter => {
                match self.cursor {
                    0 => {
                        self.screen = SCREEN_ALIGN_SELECT;
                        self.align_step = ALIGN_STEP_MODE;
                        self.cursor = if self.align_plan >= 2 { 1 } else { 0 };
                    }
                    1 => {
                        self.screen = SCREEN_CATALOG_BROWSE;
                        self.catalog_step = CATALOG_STEP_CATEGORY;
                        self.cursor = self.catalog_cat.min(3);
                    }
                    _ => {
                        self.screen = SCREEN_UTILITY;
                        self.cursor = 0;
                    }
                }
                PadAction::None
            }
            PadKey::Back => {
                self.tracking = !self.tracking;
                PadAction::None
            }
            _ => PadAction::None,
        }
    }

    fn handle_align_key(
        &mut self,
        key: PadKey,
        current_az: f32,
        current_alt: f32,
        eq: &EqSetup,
        sky: &SkyState,
    ) -> PadAction {
        match self.align_step {
            ALIGN_STEP_MODE => match key {
                PadKey::Up | PadKey::Down | PadKey::Left | PadKey::Right => {
                    self.cursor = 1 - (self.cursor & 1);
                    PadAction::None
                }
                PadKey::Enter => {
                    self.align_plan = if self.cursor == 0 { 1 } else { 2 };
                    self.align_stars_done = 0;
                    self.align_star_1 = NO_INDEX;
                    self.align_star_2 = NO_INDEX;
                    self.align_step = ALIGN_STEP_PICK_STAR;
                    self.cursor = 0;
                    self.notice = NOTICE_NONE;
                    PadAction::None
                }
                PadKey::Back => {
                    self.screen = SCREEN_HOME;
                    self.cursor = 0;
                    PadAction::None
                }
                _ => PadAction::None,
            },
            ALIGN_STEP_PICK_STAR => {
                let exclude = if self.align_stars_done == 1 && self.align_star_1 != NO_INDEX {
                    Some(self.align_star_1 as usize)
                } else {
                    None
                };
                let visible = visible_align_stars_excluding(sky, exclude);
                match key {
                    PadKey::Up | PadKey::Left => {
                        if !visible.is_empty() {
                            let c = (self.cursor as usize).min(visible.len() - 1);
                            self.cursor = if c == 0 { visible.len() - 1 } else { c - 1 } as u8;
                        }
                        PadAction::None
                    }
                    PadKey::Down | PadKey::Right => {
                        if !visible.is_empty() {
                            self.cursor = ((self.cursor as usize + 1) % visible.len()) as u8;
                        }
                        PadAction::None
                    }
                    PadKey::Enter => {
                        if visible.is_empty() {
                            self.notice = NOTICE_BELOW_HORIZON;
                            return PadAction::Warning(PadNotice::BelowHorizon);
                        }
                        let idx = visible.indices[(self.cursor as usize).min(visible.len() - 1)];
                        let star = ALIGN_STARS[idx as usize];
                        let true_ra = (star.ra_deg * DEG).rem_euclid(TAU);
                        let true_dec = star.dec_deg * DEG;
                        let cmd_world = self.acquisition_world(true_ra, true_dec, eq, sky);
                        let (cmd_az, cmd_alt) = angles(cmd_world);
                        let cmd_alt = cmd_alt.clamp(GOTO_MIN_ALT_RAD, GOTO_MAX_ALT_RAD);
                        self.target_kind = TARGET_ALIGN_STAR;
                        self.target_index = idx;
                        self.target_ra_rad = true_ra;
                        self.target_dec_rad = true_dec;
                        self.slew_cmd_az_rad = cmd_az;
                        self.slew_cmd_alt_rad = cmd_alt;
                        if slew_path_clashes(current_az, current_alt, cmd_az, cmd_alt) {
                            self.prev_screen = SCREEN_ALIGN_SELECT;
                            self.screen = SCREEN_MERIDIAN_FLIP;
                            self.pending_pier_side = self.pier_side().opposite().as_u8();
                            self.flip_reason = FLIP_TRIPOD_CLASH;
                            self.slewing = false;
                            self.meridian_warning = true;
                            self.notice = NOTICE_STAR_BLOCKED;
                            return PadAction::Warning(PadNotice::StarBlocked);
                        }
                        self.pier_side = nominal_pier_side(true_ra, sky).as_u8();
                        self.align_step = ALIGN_STEP_CENTER;
                        self.slewing = true;
                        self.notice = NOTICE_NONE;
                        PadAction::StartSlew { az_rad: self.slew_cmd_az_rad, alt_rad: self.slew_cmd_alt_rad }
                    }
                    PadKey::Back => {
                        self.align_step = ALIGN_STEP_MODE;
                        self.cursor = if self.align_plan >= 2 { 1 } else { 0 };
                        PadAction::None
                    }
                    _ => PadAction::None,
                }
            }
            _ => {
                // ALIGN_STEP_CENTER: nudge tube with directional keys, Enter to confirm star!
                match key {
                    PadKey::Up | PadKey::Down | PadKey::Left | PadKey::Right => {
                        let (d_az_rad, d_alt_rad) = self.manual_nudge(key, current_alt, MANUAL_TAP_DT_S);
                        PadAction::ManualNudge { d_az_rad, d_alt_rad }
                    }
                    PadKey::Enter => {
                        if self.align_step == ALIGN_STEP_OBSTRUCTED
                            || self.notice() == PadNotice::MountObstructed
                        {
                            return PadAction::Warning(PadNotice::MountObstructed);
                        }
                        let star_idx = self.target_index as usize;
                        let actual_world = world_from_az_alt(current_az, current_alt);
                        let Some(star) = ALIGN_STARS.get(star_idx) else {
                            return PadAction::Warning(PadNotice::AlignRequired);
                        };
                        let reference = star.world_dir(sky);
                        match self.confirm_direction(star_idx, reference, actual_world, eq, sky) {
                            Ok(mode) => {
                                if self.align_plan >= 2 && self.align_stars_done < 2 {
                                    self.align_step = ALIGN_STEP_PICK_STAR;
                                    self.cursor = 0;
                                } else {
                                    self.screen = SCREEN_HOME;
                                    self.align_step = ALIGN_STEP_MODE;
                                    self.cursor = 1; // Ready to browse Catalog next!
                                    self.tracking = true;
                                }
                                PadAction::Aligned(mode)
                            }
                            Err(notice) => PadAction::Warning(notice),
                        }
                    }
                    PadKey::Back => {
                        self.align_step = ALIGN_STEP_PICK_STAR;
                        self.cursor = 0;
                        self.notice = NOTICE_NONE;
                        PadAction::None
                    }
                    _ => PadAction::None,
                }
            }
        }
    }

    fn handle_catalog_key(
        &mut self,
        key: PadKey,
        current_az: f32,
        current_alt: f32,
        eq: &EqSetup,
        sky: &SkyState,
    ) -> PadAction {
        match self.catalog_step {
            CATALOG_STEP_CATEGORY => match key {
                PadKey::Up | PadKey::Left => {
                    self.cursor = if self.cursor == 0 { 3 } else { self.cursor - 1 };
                    PadAction::None
                }
                PadKey::Down | PadKey::Right => {
                    self.cursor = (self.cursor + 1) % 4;
                    PadAction::None
                }
                PadKey::Enter => {
                    self.catalog_cat = CatalogCategory::from_u8(self.cursor).as_u8();
                    self.catalog_step = CATALOG_STEP_TARGET;
                    self.cursor = 0;
                    self.notice = PadNotice::None.as_u8();
                    PadAction::None
                }
                PadKey::Back => {
                    self.screen = SCREEN_HOME;
                    self.cursor = 1;
                    PadAction::None
                }
                _ => PadAction::None,
            },
            _ => {
                let cat = self.catalog_category();
                let (entries, count) = catalog_entries(cat);
                match key {
                    PadKey::Up | PadKey::Left => {
                        if count > 0 {
                            let c = (self.cursor as usize).min(count - 1);
                            self.cursor = if c == 0 { count - 1 } else { c - 1 } as u8;
                        }
                        self.notice = NOTICE_NONE;
                        PadAction::None
                    }
                    PadKey::Down | PadKey::Right => {
                        if count > 0 {
                            self.cursor = ((self.cursor as usize + 1) % count) as u8;
                        }
                        self.notice = NOTICE_NONE;
                        PadAction::None
                    }
                    PadKey::Enter => {
                        if count == 0 {
                            return PadAction::None;
                        }
                        let raw_idx = entries[(self.cursor as usize).min(count - 1)];
                        match cat {
                            CatalogCategory::NamedStars => {
                                let star = ALIGN_STARS[raw_idx as usize];
                                self.request_goto_equatorial(
                                    TARGET_ALIGN_STAR,
                                    raw_idx,
                                    (star.ra_deg * DEG).rem_euclid(TAU),
                                    star.dec_deg * DEG,
                                    current_az,
                                    current_alt,
                                    eq,
                                    sky,
                                )
                            }
                            _ => self.request_goto_guide_target(
                                raw_idx as usize,
                                current_az,
                                current_alt,
                                eq,
                                sky,
                            ),
                        }
                    }
                    PadKey::Back => {
                        self.catalog_step = CATALOG_STEP_CATEGORY;
                        self.cursor = self.catalog_cat.min(3);
                        self.notice = NOTICE_NONE;
                        PadAction::None
                    }
                    _ => PadAction::None,
                }
            }
        }
    }

    fn handle_utility_key(
        &mut self,
        key: PadKey,
        current_az: f32,
        current_alt: f32,
        eq: &EqSetup,
        sky: &SkyState,
    ) -> PadAction {
        // 0 = PARK MOUNT, 1 = CLEAR ALIGN, 2 = SYNC TARGET
        match key {
            PadKey::Up | PadKey::Left => {
                self.cursor = if self.cursor == 0 { 2 } else { self.cursor - 1 };
                PadAction::None
            }
            PadKey::Down | PadKey::Right => {
                self.cursor = (self.cursor + 1) % 3;
                PadAction::None
            }
            PadKey::Enter => match self.cursor {
                0 => self.park_mount(current_az, current_alt),
                1 => {
                    self.clear_alignment();
                    self.screen = SCREEN_HOME;
                    self.cursor = 0;
                    PadAction::None
                }
                _ => {
                    let (ra, dec) = match self.target_kind {
                        TARGET_GUIDE => guide_target_ra_dec(self.target_index as usize, sky)
                            .unwrap_or((self.target_ra_rad, self.target_dec_rad)),
                        TARGET_ALIGN_STAR => ALIGN_STARS
                            .get(self.target_index as usize)
                            .map_or((self.target_ra_rad, self.target_dec_rad), |s| {
                                ((s.ra_deg * DEG).rem_euclid(TAU), s.dec_deg * DEG)
                            }),
                        _ => (self.target_ra_rad, self.target_dec_rad),
                    };
                    let world = world_from_az_alt(current_az, current_alt);
                    self.sync_direction(sky.to_world(equatorial(ra, dec)), world, eq);
                    self.screen = SCREEN_HOME;
                    PadAction::Synced
                }
            },
            PadKey::Back => {
                self.screen = SCREEN_HOME;
                self.cursor = 2;
                PadAction::None
            }
            _ => PadAction::None,
        }
    }

    // ---- 4-Line × 20-Character Monochrome Astronomer LCD Renderer ------------------------------

    /// Renders the 4-line × 20-character red-backlit monochrome hand-controller LCD.
    /// Every returned string is guaranteed to have length `LCD_COLS` (`20`) characters.
    pub fn render_lcd(&self, sky: &SkyState, current_az: f32, current_alt: f32) -> [String; LCD_ROWS] {
        let cur_world = world_from_az_alt(current_az, current_alt);
        let (cur_ra, cur_dec) = vec_to_ra_dec(sky.to_equatorial(cur_world));
        let ra_s = format_ra_hm(cur_ra);
        let dec_s = format_dec_deg(cur_dec);

        match self.screen() {
            PadScreen::Home => {
                let track = if self.tracking { "SIDEREAL" } else { "STOP" };
                let l0 = format!("{:<11} {:>8}", self.alignment_mode().lcd_tag(), track);
                let l1 = format!("RA {ra_s}  DEC {dec_s}");
                let notice = self.notice();
                let l2 = if notice != PadNotice::None {
                    notice.lcd_line().to_string()
                } else {
                    let c0 = if self.cursor == 0 { '>' } else { ' ' };
                    let c1 = if self.cursor == 1 { '>' } else { ' ' };
                    format!("{c0}1:ALIGN  {c1}2:CATALOG")
                };
                let c2 = if self.cursor == 2 { '>' } else { ' ' };
                let l3 = format!("{c2}3:UTILITY {:>8}", self.slew_rate().label());
                [lcd_line(&l0), lcd_line(&l1), lcd_line(&l2), lcd_line(&l3)]
            }

            PadScreen::AlignSelect => match self.align_step {
                ALIGN_STEP_MODE => {
                    let c0 = if self.cursor == 0 { '>' } else { ' ' };
                    let c1 = if self.cursor == 1 { '>' } else { ' ' };
                    [
                        lcd_line("== ALIGNMENT MODE =="),
                        lcd_line(&format!("{c0}1-STAR ALIGN")),
                        lcd_line(&format!("{c1}2-STAR ALIGN")),
                        lcd_line("[ENT]SEL   [BCK]HOME"),
                    ]
                }
                ALIGN_STEP_PICK_STAR => {
                    let exclude = if self.align_stars_done == 1 && self.align_star_1 != NO_INDEX {
                        Some(self.align_star_1 as usize)
                    } else {
                        None
                    };
                    let visible = visible_align_stars_excluding(sky, exclude);
                    let star_num = (self.align_stars_done + 1).min(self.align_plan.max(1));
                    let total = self.align_plan.max(1);
                    let l0 = format!("ALIGN STAR {star_num}/{total} ({})", visible.len());
                    if visible.is_empty() {
                        [
                            lcd_line(&l0),
                            lcd_line("NO STARS >15° ALT!"),
                            lcd_line("WAIT OR CHECK TIME"),
                            lcd_line("[BCK]MODE"),
                        ]
                    } else {
                        let idx = visible.indices[(self.cursor as usize).min(visible.len() - 1)] as usize;
                        let star = ALIGN_STARS[idx];
                        let (alt_deg, az_deg) = star.alt_az_deg(sky);
                        let up_name = star.name.to_ascii_uppercase();
                        let l1 = format!(">{up_name:<10} m{:+.1} {}", star.mag, star.constellation);
                        let l2 = format!(
                            "ALT {:>2.0}° AZ {:>3.0}° {:<3}",
                            alt_deg.round(),
                            az_deg.round(),
                            guide::compass_abbrev(az_deg)
                        );
                        [lcd_line(&l0), lcd_line(&l1), lcd_line(&l2), lcd_line("[ENT]SLEW  [BCK]MODE")]
                    }
                }
                _ => {
                    if self.align_step == ALIGN_STEP_OBSTRUCTED || self.notice() == PadNotice::MountObstructed
                    {
                        [
                            lcd_line("MOUNT OBSTRUCTED!"),
                            lcd_line("TRIPOD LEG BLOCKED"),
                            lcd_line("PICK CLEAR STAR/FLIP"),
                            lcd_line("[BCK]PICK OTHER STAR"),
                        ]
                    } else {
                        let name = self.active_target_name().to_ascii_uppercase();
                        let l0 = if self.notice() == PadNotice::CenterStar {
                            format!("CENTER {name} FIRST")
                        } else {
                            format!("SLEW TO {name}")
                        };
                        let l3 = format!("{:<8} [BCK]ABORT", self.slew_rate().label());
                        [
                            lcd_line(&l0),
                            lcd_line("CENTER IN EYEPIECE"),
                            lcd_line(if self.notice() == PadNotice::CenterStar {
                                "WITHIN 2' THEN ENTER"
                            } else {
                                "PRESS ENTER TO ALIGN"
                            }),
                            lcd_line(&l3),
                        ]
                    }
                }
            },

            PadScreen::CatalogBrowse => match self.catalog_step {
                CATALOG_STEP_CATEGORY => {
                    let cur = (self.cursor as usize).min(3);
                    let top = if cur >= 2 { 2 } else { 0 };
                    let cat_a = CatalogCategory::ALL[top];
                    let cat_b = CatalogCategory::ALL[top + 1];
                    let (_, cnt_a) = catalog_entries(cat_a);
                    let (_, cnt_b) = catalog_entries(cat_b);
                    let ca = if cur == top { '>' } else { ' ' };
                    let cb = if cur == top + 1 { '>' } else { ' ' };
                    [
                        lcd_line("== TARGET CATALOG =="),
                        lcd_line(&format!("{ca}{:<13} ({:>2})", cat_a.lcd_label(), cnt_a)),
                        lcd_line(&format!("{cb}{:<13} ({:>2})", cat_b.lcd_label(), cnt_b)),
                        lcd_line("[ENT]OPEN  [BCK]HOME"),
                    ]
                }
                _ => {
                    let cat = self.catalog_category();
                    let (entries, count) = catalog_entries(cat);
                    let pos = if count == 0 { 0 } else { (self.cursor as usize).min(count - 1) };
                    let l0 = format!("{:<12} ({:>2}/{:>2})", cat.lcd_label(), pos + 1, count);
                    if count == 0 {
                        [lcd_line(&l0), lcd_line("EMPTY"), lcd_line(""), lcd_line("[BCK]CATEGORIES")]
                    } else {
                        let raw_idx = entries[pos] as usize;
                        let (label, alt_deg, az_deg) = match cat {
                            CatalogCategory::NamedStars => {
                                let star = ALIGN_STARS[raw_idx];
                                let (alt, az) = star.alt_az_deg(sky);
                                (star.name.to_ascii_uppercase(), alt, az)
                            }
                            _ => {
                                let spec = &guide::TARGETS[raw_idx];
                                let dir = guide::target_direction(spec, sky);
                                let (alt, az) = guide::alt_az_deg(dir);
                                (spec.id.to_ascii_uppercase(), alt, az)
                            }
                        };
                        let l1 = format!(">{label}");
                        let l2 = format!(
                            "ALT {:>+3.0}° AZ {:>3.0}° {:<3}",
                            alt_deg.round(),
                            az_deg.round(),
                            guide::compass_abbrev(az_deg)
                        );
                        let l3 = if self.notice() == PadNotice::AlignRequired {
                            self.notice().lcd_line().to_string()
                        } else if alt_deg <= 0.0 {
                            "BELOW HORIZON".to_string()
                        } else {
                            "OK TO SLEW [ENT]GOTO".to_string()
                        };
                        [lcd_line(&l0), lcd_line(&l1), lcd_line(&l2), lcd_line(&l3)]
                    }
                }
            },

            PadScreen::Slewing => {
                let name = self.active_target_name().to_ascii_uppercase();
                let l0 = format!("SLEWING: {name}");
                let l1 = format!("DIST: {:>5.1}°  {:<3}", self.slew_remaining_deg, self.slew_rate().label());
                let l2 = format!("RA {ra_s}  DEC {dec_s}");
                [lcd_line(&l0), lcd_line(&l1), lcd_line(&l2), lcd_line("[STOP] ABORT SLEW")]
            }

            PadScreen::MeridianFlipPrompt => {
                let header = if self.flip_reason == FLIP_TRIPOD_CLASH {
                    "PIER CLASH - FLIP?"
                } else {
                    "MERIDIAN FLIP REQ"
                };
                let name = self.active_target_name().to_ascii_uppercase();
                let from_p = self.pier_side().label();
                let to_p = PierSide::from_u8(self.pending_pier_side).label();
                [
                    lcd_line(header),
                    lcd_line(&format!("TARGET: {name}")),
                    lcd_line(&format!("PIER: {from_p} -> {to_p}")),
                    lcd_line("[ENT]FLIP  [BCK]CANC"),
                ]
            }

            PadScreen::Utility => {
                let lst_s = format_ra_hm(lst_rad(sky));
                let err_s = if self.alignment_mode() == AlignmentMode::TwoStar {
                    format!("{:>4.2}°", self.polar_error_est_deg.min(99.99))
                } else {
                    " --.-°".to_string()
                };
                let l0 = format!("LST {lst_s} ERR {err_s}");
                let l1 = format!(
                    "SPEED: {:<3} ({:>4.2}°/s)",
                    self.slew_rate().label(),
                    self.slew_rate().deg_per_sec()
                );
                let items = ["PARK MOUNT", "CLEAR ALIGN", "SYNC TARGET"];
                let cur = (self.cursor as usize).min(2);
                let next = (cur + 1) % 3;
                let l2 = format!(">{:<13} [ENT]", items[cur]);
                let l3 = format!(" {:<13} [BCK]", items[next]);
                [lcd_line(&l0), lcd_line(&l1), lcd_line(&l2), lcd_line(&l3)]
            }
        }
    }
}
