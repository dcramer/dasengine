//! Cooled CMOS/IR live-stacking camera physics, multi-site dark-sky observatory progression,
//! and Astronomy Club quest chains for Telescope Simulator (Gap #11 Core).
//!
//! Pure deterministic Rust built on `das_entity` and `das_math` (zero `HashMap`, zero platform
//! transcendentals, zero threads or clocks). Designed for authoritative server execution and
//! fixed-size, zero-padding `repr(C)` `Audience::Nearby` network replication.
//!
//! Covers three tightly coupled endgame systems:
//! 1. **Cooled CMOS & Narrowband / Near-Infrared Live-Stacking Physics**:
//!    - Peltier TEC sensor cooling (`+6°C` ambient → `-10°C` regulated at `1.2°C/s`), cutting
//!      thermal dark current by an exact `8×` via the CMOS Arrhenius doubling law.
//!    - Four spectral sensor filter modes (`RgbBroadband`, `HAlpha` `656.3 nm`, `OiiiNarrowband`
//!      `500.7 nm`, `NearInfrared` `850 nm`) with authentic target contrast boosts, Bortle/moonlight
//!      glare rejection, and `45%` near-IR atmospheric seeing improvement.
//!    - Radiometric sub-frame accumulation (`2s / 5s / 15s / 30s`) with exact `√N` SNR scaling,
//!      polar-error / unguided star-trailing penalties beyond `1.5″`, Pogson faint magnitude reach
//!      (`16.5 → 19.5+ mag`), and `Bronze / Silver / Gold / APOD` quality grading.
//! 2. **Multi-Site Dark-Sky Observing Locations**:
//!    - `BackyardPatio` (Boulder, CO — Bortle 4, SQM `21.1`, seeing `1.6″`, default)
//!    - `FoothillsOverlook` (Nederland Ridge — Bortle 3, SQM `21.6`, seeing `1.3″`, Quest/credits)
//!    - `HighDesertMesa` (San Luis Valley — Bortle 1, SQM `21.95`, seeing `1.0″`, zodiacal light)
//!    - `MountainObservatory` (Domed Research Observatory — Bortle 1, SQM `22.0`, seeing `0.65″`,
//!      slit-dome wind shielding + permanent heavy EQ pier)
//! 3. **Astronomy Club Quest Chains**:
//!    - 8 curated progression quests uniting visual observing, 3-stage polar alignment, high-power
//!      double-star splitting, Messier logging, verified bench repairs, ISS sightings, narrowband
//!      imaging, and APOD deep-sky mastery.

use crate::{
    Aim, guide, items,
    sky::{self, SkyState},
};
use das_entity::{World, component};
use das_math::{ln, mixed, powf};
use std::f32::consts::{LN_10, PI};
use std::fmt;

/// Degrees-to-radians conversion factor.
pub const DEG: f32 = PI / 180.0;

// ---- Sensor cooling & noise constants ----------------------------------------------------------
/// Default Boulder backyard night ambient temperature (`+6°C`).
pub const AMBIENT_TEMP_C: f32 = 6.0;
/// Regulated Peltier TEC cooler setpoint (`-10°C`).
pub const COOLER_TARGET_C: f32 = -10.0;
/// Minimum allowable manual cooler setpoint (`-20°C`).
pub const COOLER_MIN_TARGET_C: f32 = -20.0;
/// Maximum allowable manual cooler setpoint (`+15°C`).
pub const COOLER_MAX_TARGET_C: f32 = 15.0;
/// Deterministic cooler temperature ramp rate (`1.2°C/s` cooling or warming).
pub const COOLER_RAMP_C_PER_S: f32 = 1.2;
/// Thermal dark-current reduction factor at `-10°C` vs `+6°C` (`8.0×`).
pub const DARK_CURRENT_COOLED_FACTOR: f32 = 8.0;
/// CMOS dark-current doubling temperature interval (`(6 - (-10)) / 3 = 5.333...°C` → exact `8×` at `-10°C`).
pub const DARK_DOUBLING_C: f32 = (AMBIENT_TEMP_C - COOLER_TARGET_C) / 3.0;
/// Uncooled sensor dark current at ambient `+6°C`, in electrons/pixel/second.
pub const DARK_CURRENT_AT_AMBIENT_E_S: f32 = 0.80;
/// Modern back-illuminated CMOS read noise (RMS electrons per sub-frame).
pub const READ_NOISE_E: f32 = 1.6;

// ---- Filter & radiometric live-stacking constants ----------------------------------------------
/// H-α (`656.3 nm`) emission nebula contrast multiplier (M42, M8, M20, M17, NGC 7000).
pub const HALPHA_CONTRAST_BOOST: f32 = 3.2;
/// H-α (`656.3 nm`) moonlight & Bortle skyglow reduction fraction (`85%` cut → `0.15` transmission).
pub const HALPHA_GLARE_REDUCTION: f32 = 0.85;
/// O-III (`500.7 nm`) planetary nebula / SNR contrast multiplier (M57, M27, M1, NGC 7662).
pub const OIII_CONTRAST_BOOST: f32 = 3.0;
/// O-III (`500.7 nm`) moonlight & Bortle skyglow reduction fraction (`82%` cut → `0.18` transmission).
pub const OIII_GLARE_REDUCTION: f32 = 0.82;
/// Near-Infrared (`850 nm`) dust-lane piercing contrast multiplier (M31, M45, Milky Way core).
pub const NIR_DUST_CONTRAST_BOOST: f32 = 2.4;
/// Near-Infrared (`850 nm`) moonlight & Bortle skyglow reduction fraction (`60%` cut → `0.40` transmission).
pub const NIR_GLARE_REDUCTION: f32 = 0.60;
/// Near-Infrared (`850 nm`) atmospheric seeing improvement fraction (`45%` calmer → `0.55×` FWHM).
pub const NIR_SEEING_IMPROVEMENT: f32 = 0.45;

/// Reference imaging telescope aperture in mm (`80 mm` apochromatic refractor baseline).
pub const REF_APERTURE_MM: f32 = 80.0;
/// Reference target photoelectron rate at `80 mm` aperture (`e⁻/s` per resolution element).
pub const BASE_SIGNAL_RATE_E_S: f32 = 2.4;
/// Moonless sky background photoelectron rate at SQM `21.0` and `80 mm` aperture (`e⁻/s`).
pub const BASE_SKY_RATE_AT_21_E_S: f32 = 1.6;
/// Additional broadband skyglow rate at Full Moon (`moon_phase = 1.0`, `e⁻/s`).
pub const FULL_MOON_SKY_RATE_E_S: f32 = 5.5;

/// Sidereal sky drift rate at celestial equator (`15.041″/s`).
pub const SIDEREAL_ARCSEC_PER_S: f32 = (sky::SIDEREAL * 3600.0).to_degrees() as f32;
/// Equatorial tracking drift per degree of polar alignment error (`ω · π/180 ≈ 0.2625″/s/deg`).
pub const POLAR_DRIFT_ARCSEC_PER_S_PER_DEG: f32 = SIDEREAL_ARCSEC_PER_S * DEG;
/// Maximum sub-frame angular drift before stars elongate and SNR quality drops (`1.5″`).
pub const STAR_TRAILING_THRESHOLD_ARCSEC: f32 = 1.5;

/// Baseline single-frame limiting stellar magnitude at Backyard Patio (`16.5 mag`).
pub const BASE_MAG_LIMIT: f32 = 16.5;
/// Ultra-faint deep-sky magnitude reach milestone (`19.5 mag`).
pub const DEEP_MAG_TARGET: f32 = 19.5;
/// Upper physical limiting magnitude cap for amateur/observatory CMOS live stacks (`19.8 mag`).
pub const MAX_MAG_LIMIT: f32 = 19.8;

// ---- Quality grade thresholds ------------------------------------------------------------------
pub const SILVER_MIN_SUBS: u32 = 3;
pub const SILVER_MIN_SNR: f32 = 10.0;
pub const SILVER_MAX_ELONGATION: f32 = 1.80;

pub const GOLD_MIN_SUBS: u32 = 6;
pub const GOLD_MIN_SNR: f32 = 22.0;
pub const GOLD_MAX_ELONGATION: f32 = 1.45;

pub const APOD_MIN_SUBS: u32 = 12;
pub const APOD_MIN_SNR: f32 = 40.0;
pub const APOD_MAX_ELONGATION: f32 = 1.25;

// ---- Multi-site & Astronomy Club quest constants -----------------------------------------------
/// Number of multi-site observing locations.
pub const SITE_COUNT: usize = 4;
/// Number of curated Astronomy Club progression quests.
pub const QUEST_COUNT: usize = 8;
/// Credit cost to alternatively unlock `FoothillsOverlook` before completing Quest #4.
pub const FOOTHILLS_UNLOCK_CREDITS: u32 = 450;

/// Maximum 3-stage EQ polar error (degrees) for Quest #2 (*Precision Polar*).
pub const POLAR_QUEST_THRESHOLD_DEG: f32 = 0.15;
/// Minimum magnification required to cleanly split `ε¹` & `ε² Lyrae` (2.3″ pair) for Quest #3.
pub const DOUBLE_DOUBLE_MIN_POWER: f32 = 120.0;
/// Maximum atmospheric seeing (arcseconds) permitting a clean split of `ε¹` & `ε² Lyrae`.
pub const DOUBLE_DOUBLE_MAX_SEEING_ARCSEC: f32 = 2.2;
/// Distinct Messier objects required for Quest #4 (*Messier Apprentice*).
pub const MESSIER_QUEST_TARGET: u16 = 10;
/// Verified bench repairs with star-test required for Quest #5 (*Master Technician*).
pub const REPAIR_QUEST_TARGET: u8 = 3;
/// Prerequisite completed quests (excluding itself) for Quest #8 (*Observatory Key*).
pub const OBSERVATORY_QUEST_PREREQ_COUNT: u32 = 6;

// ---- Visual milestone flag bits in `ObservatoryProgress::visual_flags` -------------------------
pub const VISUAL_FLAG_MOON: u8 = 1 << 0;
pub const VISUAL_FLAG_JUPITER: u8 = 1 << 1;
pub const VISUAL_FLAG_DOUBLE_DOUBLE: u8 = 1 << 2;
pub const VISUAL_FLAG_ISS: u8 = 1 << 3;

/// Deterministic base-10 logarithm computed via `das_math::ln`.
#[inline]
fn log10_det(x: f32) -> f32 {
    if !x.is_finite() || x <= 0.0 {
        return 0.0;
    }
    ln(x) / LN_10
}

/// Deterministic 32-bit stable identifier hash for a target catalog string (e.g. `"M42"`).
pub fn target_hash(target_id: &str) -> u32 {
    let mut acc = 0x517C_C1B7_2722_0A95_u64;
    for &b in target_id.as_bytes() {
        acc = mixed(acc, u64::from(b));
    }
    let h = (acc ^ (acc >> 32)) as u32;
    if h == 0 { 1 } else { h }
}

/// Reasons the server can refuse an observation or a pointing command.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum ObservationIssue {
    BelowHorizon = 1,
    NoCamera,
    Capped,
    Obstructed,
    LowAltitude,
    Defocused,
    OffTarget,
}

impl ObservationIssue {
    pub const fn message(self) -> &'static str {
        match self {
            Self::BelowHorizon => "Target is below the horizon. Choose a visible target or advance time.",
            Self::NoCamera => "Fit the CMOS camera and open its live view",
            Self::Capped => "Remove the objective cap before exposing",
            Self::Obstructed => "View obstructed. Move to a clear line of sight",
            Self::LowAltitude => "Point the camera above the horizon",
            Self::Defocused => "Focus the camera until stars are sharp",
            Self::OffTarget => "Center a guide target on the sensor",
        }
    }

    pub fn from_code(code: u8) -> Option<Self> {
        use ObservationIssue::*;
        [BelowHorizon, NoCamera, Capped, Obstructed, LowAltitude, Defocused, OffTarget]
            .into_iter()
            .find(|issue| *issue as u8 == code)
    }
}

/// Actionable error type explaining what went wrong and how to fix it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ObservatoryError {
    Observation(ObservationIssue),
    /// Attempted to travel to an observing site that has not been unlocked yet.
    SiteLocked {
        site: SiteId,
        required_quest: Option<QuestId>,
        credit_option: Option<u32>,
    },
    /// Attempted to buy a credit-unlockable site without enough credits.
    InsufficientCredits {
        site: SiteId,
        have: u32,
        need: u32,
    },
    /// Attempted to buy a quest-only site with credits.
    SiteRequiresQuest {
        site: SiteId,
        quest: QuestId,
    },
    /// Attempted to purchase a site that is already unlocked.
    AlreadyUnlocked {
        site: SiteId,
    },
    /// Tried to log the Double-Double split at insufficient magnification.
    InsufficientPowerForDoubleDouble {
        power: f32,
        min_power: f32,
    },
    /// Tried to log the Double-Double split in unsteady seeing too poor to separate 2.3″ pairs.
    PoorSeeingForDoubleDouble {
        seeing_arcsec: f32,
        max_seeing_arcsec: f32,
    },
    /// Supplied a non-finite or non-positive simulation parameter.
    InvalidInput(&'static str),
}

impl fmt::Display for ObservatoryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::Observation(issue) => f.write_str(issue.message()),
            Self::SiteLocked { site, required_quest, credit_option } => {
                write!(f, "{} is still locked.", site.spec().name)?;
                match (required_quest, credit_option) {
                    (Some(q), Some(cost)) => write!(
                        f,
                        " Complete Club Quest \"{}\" or spend {} credits to unlock it.",
                        q.spec().title,
                        cost
                    ),
                    (Some(q), None) => {
                        write!(f, " Complete Club Quest \"{}\" to unlock it.", q.spec().title)
                    }
                    (None, Some(cost)) => write!(f, " Spend {cost} credits to unlock it."),
                    (None, None) => write!(f, " Unlock this site before traveling."),
                }
            }
            Self::InsufficientCredits { site, have, need } => write!(
                f,
                "Cannot unlock {}: need {} credits but only have {} (earn {} more from Astronomy Club quests or repairs).",
                site.spec().name,
                need,
                have,
                need.saturating_sub(have)
            ),
            Self::SiteRequiresQuest { site, quest } => write!(
                f,
                "{} cannot be unlocked with credits alone; complete Club Quest \"{}\" ({}).",
                site.spec().name,
                quest.spec().title,
                quest.spec().objective
            ),
            Self::AlreadyUnlocked { site } => {
                write!(f, "{} is already unlocked; travel there directly.", site.spec().name)
            }
            Self::InsufficientPowerForDoubleDouble { power, min_power } => write!(
                f,
                "Magnification {power:.0}× is too low to split ε¹ & ε² Lyrae; use at least {min_power:.0}× (9 mm eyepiece or 2× Barlow)."
            ),
            Self::PoorSeeingForDoubleDouble { seeing_arcsec, max_seeing_arcsec } => write!(
                f,
                "Atmospheric seeing ({seeing_arcsec:.2}″) is too turbulent to resolve ε¹ & ε² Lyrae; wait for calmer air or move to a steadier site (<= {max_seeing_arcsec:.1}″)."
            ),
            Self::InvalidInput(msg) => write!(f, "Invalid observatory input: {msg}."),
        }
    }
}

impl std::error::Error for ObservatoryError {}

// ================================================================================================
// 1. Cooled CMOS & Narrowband / Near-Infrared Live-Stacking Physics
// ================================================================================================

/// Spectral imaging filter mode for the cooled CMOS / Near-IR camera.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum SensorMode {
    /// Full-spectrum `400–700 nm` natural color deep-sky imaging.
    #[default]
    RgbBroadband = 0,
    /// `656.3 nm` Hydrogen-alpha crimson narrowband (`3.2×` emission contrast, `85%` glare cut).
    HAlpha = 1,
    /// `500.7 nm` Doubly-ionized Oxygen emerald-teal narrowband (`3.0×` planetary/SNR contrast).
    OiiiNarrowband = 2,
    /// `850 nm` Near-Infrared research mode (pierces dust lanes & improves seeing by `45%`).
    NearInfrared = 3,
}

impl SensorMode {
    pub const ALL: [Self; 4] = [Self::RgbBroadband, Self::HAlpha, Self::OiiiNarrowband, Self::NearInfrared];

    pub const fn as_u8(self) -> u8 {
        self as u8
    }

    pub const fn from_u8(raw: u8) -> Self {
        match raw {
            0 => Self::RgbBroadband,
            1 => Self::HAlpha,
            2 => Self::OiiiNarrowband,
            3 => Self::NearInfrared,
            _ => Self::RgbBroadband,
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::RgbBroadband => "RGB Broadband",
            Self::HAlpha => "H-α Narrowband (656.3 nm)",
            Self::OiiiNarrowband => "O-III Narrowband (500.7 nm)",
            Self::NearInfrared => "Near-Infrared (850 nm)",
        }
    }

    /// Center passband wavelength in nanometres.
    pub const fn wavelength_nm(self) -> f32 {
        match self {
            Self::RgbBroadband => 550.0,
            Self::HAlpha => 656.3,
            Self::OiiiNarrowband => 500.7,
            Self::NearInfrared => 850.0,
        }
    }

    /// Whether this mode is a narrowband emission-line filter (`H-α` or `O-III`).
    pub const fn is_narrowband(self) -> bool {
        matches!(self, Self::HAlpha | Self::OiiiNarrowband)
    }

    /// Fraction of moonlight and Bortle light-pollution skyglow transmitted (`0.15` = `85%` cut).
    pub const fn skyglow_transmission(self) -> f32 {
        match self {
            Self::RgbBroadband => 1.0,
            Self::HAlpha => 1.0 - HALPHA_GLARE_REDUCTION,
            Self::OiiiNarrowband => 1.0 - OIII_GLARE_REDUCTION,
            Self::NearInfrared => 1.0 - NIR_GLARE_REDUCTION,
        }
    }

    /// Fraction of moonlight & Bortle glare blocked (`0.0` for RGB, `0.85` for H-α).
    pub const fn glare_reduction_frac(self) -> f32 {
        1.0 - self.skyglow_transmission()
    }

    /// Multiplier applied to site atmospheric seeing FWHM (`0.55` in Near-IR = `45%` improvement).
    pub const fn seeing_multiplier(self) -> f32 {
        match self {
            Self::RgbBroadband | Self::HAlpha | Self::OiiiNarrowband => 1.0,
            Self::NearInfrared => 1.0 - NIR_SEEING_IMPROVEMENT,
        }
    }

    /// Representative linear RGB display palette tint for live-stack preview rendering.
    pub const fn palette_rgb(self) -> [f32; 3] {
        match self {
            Self::RgbBroadband => [1.0, 1.0, 1.0],
            Self::HAlpha => [1.0, 0.22, 0.28],
            Self::OiiiNarrowband => [0.16, 0.92, 0.82],
            Self::NearInfrared => [0.92, 0.78, 0.62],
        }
    }

    /// Contrast multiplier for a spectral target class under this filter mode.
    pub const fn spectral_contrast_multiplier(self, class: TargetSpectralClass) -> f32 {
        match (self, class) {
            (Self::RgbBroadband, _) => 1.0,
            (Self::HAlpha, TargetSpectralClass::EmissionNebula) => HALPHA_CONTRAST_BOOST,
            (Self::HAlpha, TargetSpectralClass::PlanetaryRemnant) => 2.0,
            (Self::HAlpha, TargetSpectralClass::BroadbandDeepSky | TargetSpectralClass::DustyCore) => 0.65,
            (Self::OiiiNarrowband, TargetSpectralClass::PlanetaryRemnant) => OIII_CONTRAST_BOOST,
            (Self::OiiiNarrowband, TargetSpectralClass::EmissionNebula) => 1.8,
            (
                Self::OiiiNarrowband,
                TargetSpectralClass::BroadbandDeepSky | TargetSpectralClass::DustyCore,
            ) => 0.60,
            (Self::NearInfrared, TargetSpectralClass::DustyCore) => NIR_DUST_CONTRAST_BOOST,
            (Self::NearInfrared, TargetSpectralClass::BroadbandDeepSky) => 1.4,
            (Self::NearInfrared, TargetSpectralClass::EmissionNebula) => 0.85,
            (Self::NearInfrared, TargetSpectralClass::PlanetaryRemnant) => 0.75,
        }
    }

    /// Contrast multiplier for a named catalog object (e.g. `"M42"`, `"M57"`, `"M31"`).
    pub fn target_contrast_multiplier(self, target_id: &str) -> f32 {
        self.spectral_contrast_multiplier(TargetSpectralClass::from_target_id(target_id))
    }
}

/// Dominant spectral/dust emission category of an astronomical imaging target.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum TargetSpectralClass {
    /// Broadband starlight continuum (general galaxies, globular & open clusters).
    #[default]
    BroadbandDeepSky = 0,
    /// H-α rich hydrogen emission nebulae (`M42`, `M8`, `M20`, `M17`, `NGC7000`).
    EmissionNebula = 1,
    /// O-III rich planetary nebulae & supernova remnants (`M57`, `M27`, `M1`, `NGC7662`, `NGC6960`).
    PlanetaryRemnant = 2,
    /// Dust-rich galaxies, reflection clouds & galactic core (`M31`, `M45`, `MilkyWay`, `M82`, `M104`).
    DustyCore = 3,
}

impl TargetSpectralClass {
    pub const fn as_u8(self) -> u8 {
        self as u8
    }

    pub const fn from_u8(raw: u8) -> Self {
        match raw {
            0 => Self::BroadbandDeepSky,
            1 => Self::EmissionNebula,
            2 => Self::PlanetaryRemnant,
            3 => Self::DustyCore,
            _ => Self::BroadbandDeepSky,
        }
    }

    /// Map a catalog identifier from Telescope Simulator's sky atlas to its spectral class.
    pub fn from_target_id(target_id: &str) -> Self {
        match target_id {
            "M42" | "M8" | "M20" | "M17" | "NGC7000" => Self::EmissionNebula,
            "M57" | "M27" | "M1" | "NGC7662" | "NGC6960" => Self::PlanetaryRemnant,
            "M31" | "M45" | "MilkyWay" | "MilkyWayCore" | "M82" | "M104" | "NGC253" => Self::DustyCore,
            _ => Self::BroadbandDeepSky,
        }
    }
}

/// Curated sub-frame exposure durations supported by the live-stacking camera (`2s / 5s / 15s / 30s`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum ExposurePreset {
    Sec2 = 0,
    #[default]
    Sec5 = 1,
    Sec15 = 2,
    Sec30 = 3,
}

impl ExposurePreset {
    pub const ALL: [Self; 4] = [Self::Sec2, Self::Sec5, Self::Sec15, Self::Sec30];

    pub const fn seconds(self) -> f32 {
        match self {
            Self::Sec2 => 2.0,
            Self::Sec5 => 5.0,
            Self::Sec15 => 15.0,
            Self::Sec30 => 30.0,
        }
    }

    /// Snap any finite exposure length to the nearest supported camera preset.
    pub fn nearest(seconds: f32) -> Self {
        if !seconds.is_finite() || seconds <= 3.5 {
            Self::Sec2
        } else if seconds <= 10.0 {
            Self::Sec5
        } else if seconds <= 22.5 {
            Self::Sec15
        } else {
            Self::Sec30
        }
    }
}

/// Live-stack image quality tier combining SNR depth, frame count, and star roundness.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
pub enum QualityGrade {
    #[default]
    None = 0,
    Bronze = 1,
    Silver = 2,
    Gold = 3,
    Apod = 4,
}

impl QualityGrade {
    pub const fn as_u8(self) -> u8 {
        self as u8
    }

    pub const fn from_u8(raw: u8) -> Self {
        match raw {
            1 => Self::Bronze,
            2 => Self::Silver,
            3 => Self::Gold,
            4 => Self::Apod,
            _ => Self::None,
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::None => "No Data",
            Self::Bronze => "Bronze",
            Self::Silver => "Silver",
            Self::Gold => "Gold",
            Self::Apod => "APOD",
        }
    }
}

/// Evaluate the deterministic quality grade from stack frame count, cumulative SNR, and star elongation.
pub fn evaluate_quality_grade(sub_count: u32, snr: f32, elongation: f32) -> QualityGrade {
    if sub_count == 0 || !snr.is_finite() || snr <= 0.0 {
        return QualityGrade::None;
    }
    let elong = if elongation.is_finite() && elongation >= 1.0 { elongation } else { 1.0 };
    if sub_count >= APOD_MIN_SUBS && snr >= APOD_MIN_SNR && elong <= APOD_MAX_ELONGATION {
        QualityGrade::Apod
    } else if sub_count >= GOLD_MIN_SUBS && snr >= GOLD_MIN_SNR && elong <= GOLD_MAX_ELONGATION {
        QualityGrade::Gold
    } else if sub_count >= SILVER_MIN_SUBS && snr >= SILVER_MIN_SNR && elong <= SILVER_MAX_ELONGATION {
        QualityGrade::Silver
    } else {
        QualityGrade::Bronze
    }
}

/// Thermal dark current (`e⁻/pixel/s`) at `temp_c` using the CMOS doubling law.
///
/// Calibrated so `-10°C` (`0.10 e⁻/s`) slashes dark current by an exact `8.0×` vs `+6°C` (`0.80 e⁻/s`).
pub fn dark_current_e_per_s(temp_c: f32) -> f32 {
    let clamped = if temp_c.is_finite() { temp_c.clamp(-40.0, 45.0) } else { AMBIENT_TEMP_C };
    let exponent = (clamped - AMBIENT_TEMP_C) / DARK_DOUBLING_C;
    DARK_CURRENT_AT_AMBIENT_E_S * powf(2.0, exponent)
}

/// Ratio of uncooled ambient (`+6°C`) dark current to dark current at `temp_c`.
/// Returns `1.0` at `+6°C` and `8.0` at `-10°C`.
pub fn thermal_noise_reduction_factor(temp_c: f32) -> f32 {
    let dc = dark_current_e_per_s(temp_c);
    if dc > 1e-9 { DARK_CURRENT_AT_AMBIENT_E_S / dc } else { 1.0 }
}

/// Advance sensor temperature linearly toward `target_c` at `COOLER_RAMP_C_PER_S` (`1.2°C/s`).
pub fn ramp_sensor_temp(current_c: f32, target_c: f32, dt_s: f32) -> f32 {
    if !current_c.is_finite() {
        return AMBIENT_TEMP_C;
    }
    if !target_c.is_finite() || !dt_s.is_finite() || dt_s <= 0.0 {
        return current_c;
    }
    let max_step = COOLER_RAMP_C_PER_S * dt_s;
    let delta = target_c - current_c;
    if delta.abs() <= max_step {
        target_c
    } else if delta > 0.0 {
        current_c + max_step
    } else {
        current_c - max_step
    }
}

/// Effective seeing FWHM (arcseconds) at a site given the active `SensorMode` and target altitude.
pub fn effective_seeing_arcsec(site_seeing_arcsec: f32, mode: SensorMode, altitude_deg: f32) -> f32 {
    let base =
        if site_seeing_arcsec.is_finite() && site_seeing_arcsec > 0.1 { site_seeing_arcsec } else { 1.6 };
    let alt = if altitude_deg.is_finite() { altitude_deg.clamp(10.0, 90.0) } else { 60.0 };
    // Mild Kolmogorov airmass degradation below zenith (zenith = 1.0×, 45° ≈ 1.15×, 30° ≈ 1.32×).
    let sin_alt = das_math::sin(alt * DEG).max(0.18);
    let airmass = 1.0 / sin_alt;
    let airmass_factor = powf(airmass, 0.40);
    // Reference altitude for quoted site seeing is 60° (airmass ~1.155); normalize there so
    // high targets match quoted site seeing and Near-IR improves seeing by an exact 45%.
    let ref_airmass = powf(1.0 / das_math::sin(60.0 * DEG), 0.40);
    let normalized_airmass = (airmass_factor / ref_airmass).max(0.88);
    base * normalized_airmass * mode.seeing_multiplier()
}

/// Compute sub-frame angular star drift (arcseconds) from polar error, tracking state, and site pier/dome.
pub fn subframe_drift_arcsec(
    site: SiteSpec,
    exposure_s: f32,
    polar_err_deg: f32,
    tracking_enabled: bool,
    unguided_drift_arcsec_s: f32,
    wind_drift_arcsec_s: f32,
) -> f32 {
    // Use a representative 30° declination when no target was supplied.
    drift_at_declination(
        site,
        exposure_s,
        polar_err_deg,
        tracking_enabled,
        unguided_drift_arcsec_s,
        wind_drift_arcsec_s,
        30.0,
    )
}

fn drift_at_declination(
    site: SiteSpec,
    exposure_s: f32,
    polar_err_deg: f32,
    tracking_enabled: bool,
    unguided_drift_arcsec_s: f32,
    wind_drift_arcsec_s: f32,
    dec_deg: f32,
) -> f32 {
    if !exposure_s.is_finite() || exposure_s <= 0.0 {
        return 0.0;
    }
    let polar_abs = if polar_err_deg.is_finite() { polar_err_deg.abs() } else { 0.0 };
    let unguided = if unguided_drift_arcsec_s.is_finite() && unguided_drift_arcsec_s > 0.0 {
        unguided_drift_arcsec_s
    } else {
        0.0
    };
    let wind =
        if wind_drift_arcsec_s.is_finite() && wind_drift_arcsec_s > 0.0 { wind_drift_arcsec_s } else { 0.0 };

    // Permanent heavy EQ pier cuts residual mechanical/periodic drift; dome slit shields wind gusts.
    let pier_factor = if site.has_permanent_pier { 0.20 } else { 1.0 };
    let wind_residual = wind * (1.0 - site.wind_shielding.clamp(0.0, 1.0));

    let tracking_rate = if tracking_enabled {
        POLAR_DRIFT_ARCSEC_PER_S_PER_DEG * polar_abs + unguided * pier_factor
    } else {
        // Exposures and mechanical noise use wall seconds. The sky runs at 6×.
        SIDEREAL_ARCSEC_PER_S * sky::TIME_SCALE * das_math::cos(dec_deg * DEG).abs() + unguided
    };

    (tracking_rate + wind_residual) * exposure_s
}

/// Convert angular sub-frame drift and effective seeing into `(fwhm_arcsec, elongation, trailing_penalty)`.
///
/// Drift `<= 1.5″` incurs zero penalty (`elongation = 1.0`, `trailing_penalty = 1.0`).
/// Drift `> 1.5″` elongates stars and reduces effective SNR quality.
pub fn trailing_metrics(drift_arcsec: f32, seeing_arcsec: f32) -> (f32, f32, f32) {
    let seeing = if seeing_arcsec.is_finite() && seeing_arcsec > 0.2 { seeing_arcsec } else { 1.0 };
    let drift = if drift_arcsec.is_finite() && drift_arcsec > 0.0 { drift_arcsec } else { 0.0 };
    let excess = (drift - STAR_TRAILING_THRESHOLD_ARCSEC).max(0.0);
    if excess <= 0.0 {
        return (seeing, 1.0, 1.0);
    }
    let fwhm = (seeing * seeing + excess * excess).sqrt();
    let elongation = 1.0 + excess / seeing.max(0.4);
    let penalty = (1.0 / (1.0 + 0.65 * excess)).clamp(0.10, 1.0);
    (fwhm, elongation, penalty)
}

/// Physical capture parameters for one sub-frame exposure.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CaptureInput {
    /// Stable 32-bit target catalog identifier hash (`target_hash("M42")`).
    pub target_hash: u32,
    /// Spectral emission / dust category of the target.
    pub target_class: TargetSpectralClass,
    /// Telescope optical aperture diameter in millimetres (default `80.0 mm`).
    pub aperture_mm: f32,
    /// Relative target surface brightness multiplier (`1.0` = typical Messier DSO).
    pub target_flux_scale: f32,
    /// Current 3-stage EQ mount polar alignment error in degrees.
    pub polar_err_deg: f32,
    /// Whether sidereal RA tracking (EQ motor / GoTo) is active.
    pub tracking_enabled: bool,
    /// Additional unguided / periodic mount drift rate (`arcsec/s`).
    pub unguided_drift_arcsec_s: f32,
    /// Ambient wind gust disturbance rate (`arcsec/s`, suppressed by dome wind shielding).
    pub wind_drift_arcsec_s: f32,
    /// Lunar illumination fraction (`0.0` New Moon → `1.0` Full Moon).
    pub moon_phase: f32,
    /// Target altitude above horizon in degrees (strictly positive).
    pub altitude_deg: f32,
}

impl Default for CaptureInput {
    fn default() -> Self {
        Self {
            target_hash: target_hash("M31"),
            target_class: TargetSpectralClass::DustyCore,
            aperture_mm: REF_APERTURE_MM,
            target_flux_scale: 1.0,
            polar_err_deg: 0.08,
            tracking_enabled: true,
            unguided_drift_arcsec_s: 0.0,
            wind_drift_arcsec_s: 0.0,
            moon_phase: 0.0,
            altitude_deg: 60.0,
        }
    }
}

impl CaptureInput {
    fn from_view(
        aim: Aim,
        sky: &SkyState,
        unobstructed: bool,
        polar_err_deg: f32,
    ) -> Result<(Self, f32), ObservatoryError> {
        let target = validate_capture(aim, sky, unobstructed)?;
        let dir = guide::target_direction(target, sky);
        let dec_deg = if target.body_index.is_some() {
            das_math::asin(sky.to_equatorial(dir).z.clamp(-1., 1.)) / DEG
        } else {
            target.dec_deg
        };
        Ok((
            Self {
                aperture_mm: aim.optic().aperture_mm(),
                polar_err_deg,
                tracking_enabled: aim.is_tracking(),
                moon_phase: if sky.moon_visible() { sky.phase } else { 0. },
                altitude_deg: guide::alt_az_deg(dir).0,
                ..Self::for_target(target.id)
            },
            dec_deg,
        ))
    }

    fn validate(self) -> Result<(), ObservatoryError> {
        if self.target_hash == 0 || !(self.altitude_deg > 0. && self.altitude_deg <= 90.) {
            return Err(ObservatoryError::InvalidInput("center a target above the horizon"));
        }
        Ok(())
    }

    // Radiometry-only callers have no live ephemeris for moving objects.
    fn catalog_declination(self) -> f32 {
        guide::TARGETS
            .iter()
            .find(|t| t.body_index.is_none() && target_hash(t.id) == self.target_hash)
            .map_or(30., |t| t.dec_deg)
    }

    /// Build a default well-tracked capture input configured for a named catalog object.
    pub fn for_target(target_id: &str) -> Self {
        Self {
            target_hash: target_hash(target_id),
            target_class: TargetSpectralClass::from_target_id(target_id),
            ..Self::default()
        }
    }
}

/// Resolve the closest guide object whose center is on the sensor. Never substitute
/// a selected object or a default target for an empty field.
pub fn validate_capture(
    aim: Aim,
    sky: &SkyState,
    unobstructed: bool,
) -> Result<&'static guide::TargetSpec, ObservatoryError> {
    use ObservatoryError::Observation;
    let optic = aim.optic();
    if !optic.is_camera() || !aim.has_cmos() {
        return Err(Observation(ObservationIssue::NoCamera));
    }
    if aim.cap_blocked() {
        return Err(Observation(ObservationIssue::Capped));
    }
    if !aim.alt.is_finite() || aim.alt <= 0. || aim.alt > PI * 0.5 {
        return Err(Observation(ObservationIssue::LowAltitude));
    }
    if !unobstructed {
        return Err(Observation(ObservationIssue::Obstructed));
    }
    let blur = items::tube_defocus_arcsec(aim.tube_kind(), items::PART_CMOS_CAMERA, aim.focus_mm);
    if !blur.is_finite() || blur > guide::MAX_LOG_DEFOCUS_ARCSEC {
        return Err(Observation(ObservationIssue::Defocused));
    }
    let radius = optic.field() * 0.5;
    guide::nearest_visible_target(aim.tube().forward(), sky, 0., |_, _| radius)
        .map(|idx| &guide::TARGETS[idx])
        .ok_or(Observation(ObservationIssue::OffTarget))
}

/// Detailed physical radiometry report produced by capturing a single live-stack sub-frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SubframeReport {
    /// A rejected radiometry input yields no frame, integration time or grade.
    pub rejection: Option<ObservatoryError>,
    pub sub_index: u32,
    pub exposure_s: f32,
    pub sensor_temp_c: f32,
    pub dark_current_e_s: f32,
    pub contrast_mult: f32,
    pub skyglow_transmission: f32,
    pub effective_seeing_arcsec: f32,
    pub drift_arcsec: f32,
    pub fwhm_arcsec: f32,
    pub elongation: f32,
    pub trailing_penalty: f32,
    pub sub_signal_e: f32,
    pub sub_sky_e: f32,
    pub sub_dark_e: f32,
    pub sub_noise_var_e2: f32,
    pub sub_snr: f32,
    pub stack_snr: f32,
    pub stack_mag_limit: f32,
    pub grade: QualityGrade,
}

/// Read-only live-stacking camera state snapshot derived from `ObservatoryProgress`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct StackState {
    pub sensor_mode: SensorMode,
    pub target_class: TargetSpectralClass,
    pub target_hash: u32,
    pub sub_exposure_s: f32,
    pub sub_elapsed_s: f32,
    pub sub_count: u32,
    pub total_exposure_s: u32,
    pub snr: f32,
    pub signal_e: f32,
    pub noise_var_e2: f32,
    pub fwhm_arcsec: f32,
    pub elongation: f32,
    pub mag_limit: f32,
    pub grade: QualityGrade,
    pub active: bool,
}

impl StackState {
    /// Total integrated exposure time across all stacked sub-frames, in seconds.
    pub const fn total_integration_s(&self) -> f32 {
        self.total_exposure_s as f32
    }

    /// Evaluate the quality grade (`Bronze / Silver / Gold / APOD`) of this live stack.
    pub fn quality_grade(&self) -> QualityGrade {
        evaluate_quality_grade(self.sub_count, self.snr, self.elongation)
    }
}

// ================================================================================================
// 2. Multi-Site Observing Locations
// ================================================================================================

/// Unlockable dark-sky observing locations for Telescope Simulator's endgame observatory loop.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum SiteId {
    /// Boulder, CO backyard patio (Bortle 4, SQM `21.1`, seeing `1.6″`, unlocked by default).
    #[default]
    BackyardPatio = 0,
    /// Nederland Ridge foothills overlook (Bortle 3, SQM `21.6`, seeing `1.3″`, Quest #4 or credits).
    FoothillsOverlook = 1,
    /// San Luis Valley high desert mesa (Bortle 1, SQM `21.95`, seeing `1.0″`, zodiacal light).
    HighDesertMesa = 2,
    /// Domed Research Observatory (Bortle 1, SQM `22.0`, seeing `0.65″`, slit-dome + heavy EQ pier).
    MountainObservatory = 3,
}

impl SiteId {
    pub const ALL: [Self; SITE_COUNT] =
        [Self::BackyardPatio, Self::FoothillsOverlook, Self::HighDesertMesa, Self::MountainObservatory];

    pub const fn as_u8(self) -> u8 {
        self as u8
    }

    pub const fn from_u8(raw: u8) -> Self {
        match raw {
            0 => Self::BackyardPatio,
            1 => Self::FoothillsOverlook,
            2 => Self::HighDesertMesa,
            3 => Self::MountainObservatory,
            _ => Self::BackyardPatio,
        }
    }

    pub const fn bit(self) -> u8 {
        1u8 << (self as u8)
    }

    pub const fn spec(self) -> SiteSpec {
        SITES[self as usize]
    }
}

/// Static sky quality, atmospheric seeing, and facility metadata for an observing site.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SiteSpec {
    pub id: SiteId,
    pub name: &'static str,
    pub location: &'static str,
    pub bortle: u8,
    /// Zenith dark-sky quality in mag/arcsec² (SQM).
    pub sqm: f32,
    /// Typical atmospheric seeing FWHM in arcseconds at 60° altitude.
    pub seeing_arcsec: f32,
    /// Elevation above sea level in metres.
    pub elevation_m: f32,
    /// Typical night ambient air temperature in °C.
    pub ambient_temp_c: f32,
    /// Wind-gust shielding fraction (`0.0` exposed → `1.0` full observatory slit dome).
    pub wind_shielding: f32,
    /// Whether the site features a permanent heavy-duty equatorial concrete pier.
    pub has_permanent_pier: bool,
    /// Whether faint zodiacal light cone is visible along the ecliptic.
    pub zodiacal_light: bool,
    /// Normalized Milky Way visual prominence (`0.0..=1.0`).
    pub milky_way_vividness: f32,
    /// Club Quest that automatically unlocks this site, if any.
    pub unlock_quest: Option<QuestId>,
    /// Alternative credit purchase cost, if this site may also be unlocked with credits.
    pub unlock_cost_credits: Option<u32>,
    pub description: &'static str,
}

/// Curated progression of four dark-sky Colorado observing locations.
pub const SITES: [SiteSpec; SITE_COUNT] = [
    SiteSpec {
        id: SiteId::BackyardPatio,
        name: "Backyard Patio",
        location: "Boulder, CO",
        bortle: 4,
        sqm: 21.1,
        seeing_arcsec: 1.6,
        elevation_m: 1600.0,
        ambient_temp_c: 6.0,
        wind_shielding: 0.0,
        has_permanent_pier: false,
        zodiacal_light: false,
        milky_way_vividness: 0.45,
        unlock_quest: None,
        unlock_cost_credits: None,
        description: "Flagstone backyard patio beside the workshop shed with Front Range suburban skyglow.",
    },
    SiteSpec {
        id: SiteId::FoothillsOverlook,
        name: "Foothills Overlook",
        location: "Nederland Ridge, CO",
        bortle: 3,
        sqm: 21.6,
        seeing_arcsec: 1.3,
        elevation_m: 2590.0,
        ambient_temp_c: 2.0,
        wind_shielding: 0.20,
        has_permanent_pier: false,
        zodiacal_light: false,
        milky_way_vividness: 0.72,
        unlock_quest: Some(QuestId::MessierApprentice),
        unlock_cost_credits: Some(FOOTHILLS_UNLOCK_CREDITS),
        description: "High pine ridge above Boulder's light dome with crisp mountain transparency.",
    },
    SiteSpec {
        id: SiteId::HighDesertMesa,
        name: "High Desert Mesa",
        location: "San Luis Valley, CO",
        bortle: 1,
        sqm: 21.95,
        seeing_arcsec: 1.0,
        elevation_m: 2350.0,
        ambient_temp_c: 0.0,
        wind_shielding: 0.35,
        has_permanent_pier: false,
        zodiacal_light: true,
        milky_way_vividness: 0.95,
        unlock_quest: Some(QuestId::NarrowbandNebulae),
        unlock_cost_credits: None,
        description: "Bortle 1 high-desert dark-sky sanctuary showcasing zodiacal light and an ultra-vivid Milky Way.",
    },
    SiteSpec {
        id: SiteId::MountainObservatory,
        name: "Mountain Observatory",
        location: "Domed Research Observatory",
        bortle: 1,
        sqm: 22.0,
        seeing_arcsec: 0.65,
        elevation_m: 3420.0,
        ambient_temp_c: -2.0,
        wind_shielding: 1.0,
        has_permanent_pier: true,
        zodiacal_light: true,
        milky_way_vividness: 1.0,
        unlock_quest: Some(QuestId::ObservatoryKey),
        unlock_cost_credits: None,
        description: "Laminar sub-arcsecond summit dome with full slit-dome wind shielding and a permanent heavy EQ pier.",
    },
];

// ================================================================================================
// 3. Astronomy Club Quest Chains
// ================================================================================================

/// Eight curated Astronomy Club progression quests bridging visual, mechanical, and CMOS imaging mastery.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum QuestId {
    /// 1. Log Moon & Jupiter visually (`+150 cr`).
    FirstLight = 0,
    /// 2. Achieve `< 0.15°` 3-stage EQ polar alignment (`+200 cr`).
    PrecisionPolar = 1,
    /// 3. Resolve `ε¹` & `ε² Lyrae` at high power (`+200 cr`).
    SplitDoubleDouble = 2,
    /// 4. Log 10 distinct Messier objects (`+300 cr`, unlocks `FoothillsOverlook`).
    MessierApprentice = 3,
    /// 5. Complete 3 verified bench repairs with star-test (`+350 cr`).
    MasterTechnician = 4,
    /// 6. Observe an ISS pass or Lunar Transit (`+300 cr`).
    IssHunter = 5,
    /// 7. Capture a Gold-grade stacked `H-α` or `O-III` image (`+400 cr`, unlocks `HighDesertMesa`).
    NarrowbandNebulae = 6,
    /// 8. Complete 6 quests & achieve an `APOD`-grade deep-sky stack (`+600 cr`, unlocks `MountainObservatory`).
    ObservatoryKey = 7,
}

impl QuestId {
    pub const ALL: [Self; QUEST_COUNT] = [
        Self::FirstLight,
        Self::PrecisionPolar,
        Self::SplitDoubleDouble,
        Self::MessierApprentice,
        Self::MasterTechnician,
        Self::IssHunter,
        Self::NarrowbandNebulae,
        Self::ObservatoryKey,
    ];

    pub const fn as_u8(self) -> u8 {
        self as u8
    }

    pub const fn from_u8(raw: u8) -> Option<Self> {
        match raw {
            0 => Some(Self::FirstLight),
            1 => Some(Self::PrecisionPolar),
            2 => Some(Self::SplitDoubleDouble),
            3 => Some(Self::MessierApprentice),
            4 => Some(Self::MasterTechnician),
            5 => Some(Self::IssHunter),
            6 => Some(Self::NarrowbandNebulae),
            7 => Some(Self::ObservatoryKey),
            _ => None,
        }
    }

    pub const fn bit(self) -> u8 {
        1u8 << (self as u8)
    }

    pub const fn spec(self) -> ClubQuest {
        QUESTS[self as usize]
    }
}

/// Static specification of one Astronomy Club progression quest.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ClubQuest {
    pub id: QuestId,
    pub title: &'static str,
    pub objective: &'static str,
    pub reward_credits: u32,
    pub unlocks_site: Option<SiteId>,
}

/// All 8 curated Astronomy Club quests in progression order.
pub const QUESTS: [ClubQuest; QUEST_COUNT] = [
    ClubQuest {
        id: QuestId::FirstLight,
        title: "First Light",
        objective: "Log Moon & Jupiter visually",
        reward_credits: 150,
        unlocks_site: None,
    },
    ClubQuest {
        id: QuestId::PrecisionPolar,
        title: "Precision Polar",
        objective: "Achieve < 0.15° 3-stage EQ polar alignment",
        reward_credits: 200,
        unlocks_site: None,
    },
    ClubQuest {
        id: QuestId::SplitDoubleDouble,
        title: "Split the Double-Double",
        objective: "Resolve ε¹ & ε² Lyrae at high power",
        reward_credits: 200,
        unlocks_site: None,
    },
    ClubQuest {
        id: QuestId::MessierApprentice,
        title: "Messier Apprentice",
        objective: "Log 10 distinct Messier objects",
        reward_credits: 300,
        unlocks_site: Some(SiteId::FoothillsOverlook),
    },
    ClubQuest {
        id: QuestId::MasterTechnician,
        title: "Master Technician",
        objective: "Complete 3 verified bench repairs with star-test",
        reward_credits: 350,
        unlocks_site: None,
    },
    ClubQuest {
        id: QuestId::IssHunter,
        title: "ISS Hunter",
        objective: "Observe an ISS pass or Lunar Transit",
        reward_credits: 300,
        unlocks_site: None,
    },
    ClubQuest {
        id: QuestId::NarrowbandNebulae,
        title: "Narrowband Nebulae",
        objective: "Capture a Gold-grade stacked H-α or O-III image",
        reward_credits: 400,
        unlocks_site: Some(SiteId::HighDesertMesa),
    },
    ClubQuest {
        id: QuestId::ObservatoryKey,
        title: "Observatory Key",
        objective: "Complete 6 quests & achieve an APOD-grade deep-sky stack",
        reward_credits: 600,
        unlocks_site: Some(SiteId::MountainObservatory),
    },
];

/// Summary of newly unlocked quests, credits, and observing sites from a progression event.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct QuestProgressDelta {
    pub newly_completed_mask: u8,
    pub credits_awarded: u32,
    pub newly_unlocked_sites_mask: u8,
}

impl QuestProgressDelta {
    pub const fn any(&self) -> bool {
        self.newly_completed_mask != 0 || self.credits_awarded != 0 || self.newly_unlocked_sites_mask != 0
    }

    pub const fn completed_quest(&self, quest: QuestId) -> bool {
        (self.newly_completed_mask & quest.bit()) != 0
    }

    pub const fn unlocked_site(&self, site: SiteId) -> bool {
        (self.newly_unlocked_sites_mask & site.bit()) != 0
    }
}

// ================================================================================================
// 4. Replicated Network Component (`ObservatoryProgress`)
// ================================================================================================

component! {
    /// Authoritative, network-replicated endgame observatory, cooled CMOS/IR live-stacking,
    /// multi-site travel, and Astronomy Club quest progression state.
    ///
    /// Fixed-size 84-byte `repr(C)` layout with zero internal or trailing padding (`Audience::Nearby`).
    pub struct ObservatoryProgress: nearby {
        /// Current CMOS sensor temperature in °C (starts at `+6°C` ambient, cools to `-10°C`).
        sensor_temp_c: f32 = AMBIENT_TEMP_C,
        /// Regulated Peltier TEC cooler setpoint in °C (default `-10°C`).
        target_temp_c: f32 = COOLER_TARGET_C,
        /// Current site night ambient temperature in °C.
        ambient_temp_c: f32 = AMBIENT_TEMP_C,
        /// Selected sub-frame exposure duration (`2.0 / 5.0 / 15.0 / 30.0` seconds).
        sub_exposure_s: f32 = 5.0,
        /// Accumulated elapsed time inside the current in-progress sub-frame (seconds).
        sub_elapsed_s: f32 = 0.0,
        /// Cumulative live-stack signal-to-noise ratio (`√N` scaling across identical subs).
        stack_snr: f32 = 0.0,
        /// Cumulative effective target photoelectrons across the live stack.
        stack_signal: f32 = 0.0,
        /// Cumulative noise variance (`e⁻²`) across the live stack.
        stack_noise_var: f32 = 0.0,
        /// Running mean star FWHM across stacked sub-frames (arcseconds).
        stack_fwhm_arcsec: f32 = 0.0,
        /// Running mean star elongation across stacked sub-frames (`1.0` = round).
        stack_elongation: f32 = 0.0,
        /// Current faint limiting stellar magnitude reached by the live stack (`16.5 → 19.5+`).
        stack_mag_limit: f32 = BASE_MAG_LIMIT,
        /// Best achieved 3-stage EQ polar alignment error in degrees (`< 0.15°` completes Quest #2).
        best_polar_err_deg: f32 = 99.0,
        /// Highest cumulative deep-sky SNR achieved across all stacks.
        best_apod_snr: f32 = 0.0,
        /// Astronomy Club & observatory credits wallet.
        credits: u32 = 0,
        /// Number of sub-frames stacked in the current live exposure session.
        sub_count: u32 = 0,
        /// Stable 32-bit hash of the current live-stack target (`0` = none).
        stack_target_hash: u32 = 0,
        /// Whole seconds integrated across accepted subs, independent of the next preset.
        total_exposure_s: u32 = 0,
        /// Total lifetime stacks finalized/saved (`sub_count > 0`).
        total_stacks_captured: u16 = 0,
        /// Eight quests fit in one byte per mask, keeping the replicated component at 84 bytes.
        quest_completed_mask: u8 = 0,
        quest_claimed_mask: u8 = 0,
        /// There are 110 distinct Messier objects.
        messier_logged_count: u8 = 0,
        /// Currently active observing location (`SiteId::as_u8()`).
        site_id: u8 = 0,
        /// Bitmask of unlocked observing locations (`bit 0 = BackyardPatio` unlocked by default).
        unlocked_sites_mask: u8 = 1,
        /// Active camera spectral filter (`SensorMode::as_u8()`).
        sensor_mode: u8 = 0,
        /// Whether the Peltier TEC sensor cooler is powered on.
        cooler_enabled: bool = false,
        /// Whether live-stacking sub-frame capture is currently active.
        stacking_active: bool = false,
        /// Spectral target class of the active live stack (`TargetSpectralClass::as_u8()`).
        stack_target_class: u8 = 0,
        /// Best overall stack `QualityGrade` achieved (`QualityGrade::as_u8()`).
        best_grade: u8 = 0,
        /// Best narrowband (`H-α` or `O-III`) stack `QualityGrade` achieved.
        best_narrowband_grade: u8 = 0,
        /// Visual observing quest flags (`VISUAL_FLAG_*`).
        visual_flags: u8 = 0,
        /// Count of verified bench repairs passed with night star-test (`>= 3` completes Quest #5).
        verified_repairs: u8 = 0,
        /// Display-only shadow lift. Grades and measured electrons are always linear.
        auto_stretch: bool = true,
    }
}

/// Register the `ObservatoryProgress` component with a `World`.
pub fn register(world: &mut World) {
    world.register::<ObservatoryProgress>();
}

impl ObservatoryProgress {
    /// Active observing location enum.
    pub const fn site(&self) -> SiteId {
        SiteId::from_u8(self.site_id)
    }

    /// Static specification of the currently active observing site.
    pub const fn site_spec(&self) -> SiteSpec {
        self.site().spec()
    }

    /// Active CMOS/IR spectral filter mode.
    pub const fn mode(&self) -> SensorMode {
        SensorMode::from_u8(self.sensor_mode)
    }

    /// Current live-stack quality grade (`Bronze / Silver / Gold / APOD`).
    pub fn quality_grade(&self) -> QualityGrade {
        evaluate_quality_grade(self.sub_count, self.stack_snr, self.stack_elongation)
    }

    /// Best overall stack quality grade ever achieved.
    pub const fn best_quality_grade(&self) -> QualityGrade {
        QualityGrade::from_u8(self.best_grade)
    }

    /// Best narrowband (`H-α` / `O-III`) stack quality grade ever achieved.
    pub const fn best_narrowband_quality_grade(&self) -> QualityGrade {
        QualityGrade::from_u8(self.best_narrowband_grade)
    }

    /// Read-only snapshot of the active live-stacking session.
    pub fn stack_state(&self) -> StackState {
        StackState {
            sensor_mode: self.mode(),
            target_class: TargetSpectralClass::from_u8(self.stack_target_class),
            target_hash: self.stack_target_hash,
            sub_exposure_s: self.sub_exposure_s,
            sub_elapsed_s: self.sub_elapsed_s,
            sub_count: self.sub_count,
            total_exposure_s: self.total_exposure_s,
            snr: self.stack_snr,
            signal_e: self.stack_signal,
            noise_var_e2: self.stack_noise_var,
            fwhm_arcsec: self.stack_fwhm_arcsec,
            elongation: self.stack_elongation,
            mag_limit: self.stack_mag_limit,
            grade: self.quality_grade(),
            active: self.stacking_active,
        }
    }

    /// Current sensor dark current in `e⁻/px/s`.
    pub fn dark_current_e_per_s(&self) -> f32 {
        dark_current_e_per_s(self.sensor_temp_c)
    }

    /// Current dark-current noise reduction factor relative to uncooled `+6°C` ambient (`8.0×` at `-10°C`).
    pub fn thermal_noise_reduction_factor(&self) -> f32 {
        thermal_noise_reduction_factor(self.sensor_temp_c)
    }

    /// Whether the sensor has reached within `0.1°C` of its regulated cooler setpoint.
    pub fn is_cooler_regulated(&self) -> bool {
        self.cooler_enabled && (self.sensor_temp_c - self.target_temp_c).abs() <= 0.1
    }

    /// Power the Peltier TEC cooler on or off.
    pub fn set_cooler_enabled(&mut self, enabled: bool) {
        self.cooler_enabled = enabled;
    }

    /// Set the cooler target temperature (clamped to `-20°C..=+15°C`).
    pub fn set_cooler_target_c(&mut self, target_c: f32) -> Result<(), ObservatoryError> {
        if !target_c.is_finite() {
            return Err(ObservatoryError::InvalidInput(
                "cooler target temperature must be finite; provide a value in -20°C..=+15°C",
            ));
        }
        self.target_temp_c = target_c.clamp(COOLER_MIN_TARGET_C, COOLER_MAX_TARGET_C);
        Ok(())
    }

    /// Deterministically advance sensor thermal cooling (or ambient warm-up if cooler is off) at `1.2°C/s`.
    pub fn tick_cooler(&mut self, dt_s: f32) {
        if !dt_s.is_finite() || dt_s <= 0.0 {
            return;
        }
        let goal = if self.cooler_enabled { self.target_temp_c } else { self.ambient_temp_c };
        self.sensor_temp_c = ramp_sensor_temp(self.sensor_temp_c, goal, dt_s);
    }

    /// Switch spectral sensor filter mode (`RgbBroadband / HAlpha / OiiiNarrowband / NearInfrared`).
    /// Switching filter resets the current live stack so incompatible passbands are never mixed.
    pub fn set_sensor_mode(&mut self, mode: SensorMode) {
        if self.mode() != mode {
            self.sensor_mode = mode.as_u8();
            self.reset_stack();
        }
    }

    /// Select one of the camera's curated sub-frame exposure presets (`2s / 5s / 15s / 30s`).
    pub fn set_exposure_preset(&mut self, preset: ExposurePreset) {
        self.sub_exposure_s = preset.seconds();
        self.sub_elapsed_s = 0.0;
    }

    /// Start or pause live-stacking capture.
    pub fn set_stacking_active(&mut self, active: bool) {
        self.stacking_active = active;
        if !active {
            self.sub_elapsed_s = 0.0;
        }
    }

    /// Clear the active live-stack buffer (saving completed count if `sub_count > 0`).
    pub fn reset_stack(&mut self) {
        if self.sub_count > 0 {
            self.total_stacks_captured = self.total_stacks_captured.saturating_add(1);
        }
        self.sub_count = 0;
        self.total_exposure_s = 0;
        self.sub_elapsed_s = 0.0;
        self.stack_snr = 0.0;
        self.stack_signal = 0.0;
        self.stack_noise_var = 0.0;
        self.stack_fwhm_arcsec = 0.0;
        self.stack_elongation = 0.0;
        self.stack_mag_limit = BASE_MAG_LIMIT;
        self.stack_target_class = TargetSpectralClass::default().as_u8();
        self.stack_target_hash = 0;
    }

    /// Stretch normalized live preview luminance with a soft shoulder at white.
    pub fn preview_stretch(&self, linear: f32) -> f32 {
        let x = linear.clamp(0., 1.);
        if self.auto_stretch { 4. * x / (1. + 3. * x) } else { x }
    }

    /// Display a saved stack only while its original target is visible on the sensor.
    pub fn stack_for_view(&self, aim: Aim, sky: &SkyState, unobstructed: bool) -> Option<StackState> {
        if self.sub_count == 0 {
            return None;
        }
        let target = validate_capture(aim, sky, unobstructed).ok()?;
        (target_hash(target.id) == self.stack_target_hash).then(|| self.stack_state())
    }

    /// Server entry point for a single manual exposure.
    pub fn accept_sub(
        &mut self,
        aim: Aim,
        sky: &SkyState,
        unobstructed: bool,
        polar_err_deg: f32,
    ) -> Result<SubframeReport, ObservatoryError> {
        let (input, dec) = CaptureInput::from_view(aim, sky, unobstructed, polar_err_deg)?;
        self.bind_target(input);
        Ok(self.accumulate(input, dec))
    }

    /// Validate every live tick, including capped or obstructed intervals. Losing the
    /// field discards the partial sub without changing previously integrated signal.
    pub fn tick_capture(
        &mut self,
        dt_s: f32,
        aim: Aim,
        sky: &SkyState,
        unobstructed: bool,
        polar_err_deg: f32,
    ) -> Result<Option<SubframeReport>, ObservatoryError> {
        self.tick_cooler(dt_s);
        if !self.stacking_active || !dt_s.is_finite() || dt_s <= 0. {
            return Ok(None);
        }
        let (input, dec) = CaptureInput::from_view(aim, sky, unobstructed, polar_err_deg)
            .inspect_err(|_| self.sub_elapsed_s = 0.)?;
        Ok(self.advance_exposure(dt_s, input, dec))
    }

    /// Simulate a known, centered radiometry input. Live views must use `tick_capture`.
    pub fn tick_stacking(&mut self, dt_s: f32, input: CaptureInput) -> Option<SubframeReport> {
        if !dt_s.is_finite() || dt_s <= 0.0 {
            return None;
        }
        self.tick_cooler(dt_s);
        if !self.stacking_active {
            return None;
        }
        if input.validate().is_err() {
            self.sub_elapsed_s = 0.;
            return None;
        }
        self.advance_exposure(dt_s, input, input.catalog_declination())
    }

    fn bind_target(&mut self, input: CaptureInput) {
        // Bind even the first partial sub so changing targets cannot transfer time.
        if self.stack_target_hash != input.target_hash {
            self.reset_stack();
            self.stack_target_hash = input.target_hash;
        }
        self.stack_target_class = input.target_class.as_u8();
    }

    fn advance_exposure(&mut self, dt_s: f32, input: CaptureInput, dec: f32) -> Option<SubframeReport> {
        self.bind_target(input);
        let exp_s = ExposurePreset::nearest(self.sub_exposure_s).seconds();
        self.sub_exposure_s = exp_s;
        self.sub_elapsed_s += dt_s;
        if self.sub_elapsed_s + 1e-5 >= exp_s {
            self.sub_elapsed_s = (self.sub_elapsed_s - exp_s).max(0.0);
            Some(self.accumulate(input, dec))
        } else {
            None
        }
    }

    /// Simulate one centered CMOS/IR sub-frame. Live views must use `accept_sub`.
    ///
    /// Models:
    /// - Target spectral contrast boost (`H-α 3.2×`, `O-III 3.0×`, `Near-IR 2.4×`)
    /// - Site SQM & moonlight skyglow attenuated by filter passband (`H-α` cuts glare by `85%`)
    /// - Temperature-dependent CMOS dark current (`8×` lower at `-10°C` vs `+6°C`) + read noise
    /// - Sub-frame tracking drift star-trailing penalty beyond `1.5″`
    /// - Exact `√N` SNR scaling across stacked frames & Pogson faint magnitude reach (`16.5 → 19.5+`)
    /// - Automatic Astronomy Club quest evaluation (`NarrowbandNebulae`, `ObservatoryKey`)
    pub fn capture_subframe(&mut self, input: CaptureInput) -> SubframeReport {
        if let Err(error) = input.validate() {
            return SubframeReport { rejection: Some(error), ..SubframeReport::default() };
        }
        self.bind_target(input);
        self.accumulate(input, input.catalog_declination())
    }

    fn accumulate(&mut self, input: CaptureInput, dec_deg: f32) -> SubframeReport {
        let site = self.site_spec();
        let mode = self.mode();
        let exp_s = ExposurePreset::nearest(self.sub_exposure_s).seconds();
        self.sub_exposure_s = exp_s;

        let aperture_mm = if input.aperture_mm.is_finite() && input.aperture_mm >= 30.0 {
            input.aperture_mm.clamp(30.0, 1000.0)
        } else {
            REF_APERTURE_MM
        };
        let aperture_ratio = aperture_mm / REF_APERTURE_MM;
        let aperture_gain = aperture_ratio * aperture_ratio;

        let flux_scale = if input.target_flux_scale.is_finite() && input.target_flux_scale > 0.0 {
            input.target_flux_scale.clamp(0.05, 25.0)
        } else {
            1.0
        };
        let moon = if input.moon_phase.is_finite() { input.moon_phase.clamp(0.0, 1.0) } else { 0.0 };

        let contrast_mult = mode.spectral_contrast_multiplier(input.target_class);
        let skyglow_transmission = mode.skyglow_transmission();
        let eff_seeing = effective_seeing_arcsec(site.seeing_arcsec, mode, input.altitude_deg);

        let drift_arcsec = drift_at_declination(
            site,
            exp_s,
            input.polar_err_deg,
            input.tracking_enabled,
            input.unguided_drift_arcsec_s,
            input.wind_drift_arcsec_s,
            dec_deg,
        );
        let (fwhm_arcsec, elongation, trailing_penalty) = trailing_metrics(drift_arcsec, eff_seeing);

        // Sharper seeing concentrates target light into a tighter PSF relative to 1.6″ backyard baseline.
        let seeing_signal_gain = (1.6 / eff_seeing.max(0.35)).clamp(0.65, 1.85);
        let sub_signal_e = BASE_SIGNAL_RATE_E_S
            * flux_scale
            * aperture_gain
            * contrast_mult
            * seeing_signal_gain
            * trailing_penalty
            * exp_s;

        // Sky background follows Pogson magnitude scaling from SQM 21.0 plus lunar glare.
        let bortle_sky_rate = BASE_SKY_RATE_AT_21_E_S * powf(10.0, -0.4 * (site.sqm - 21.0));
        let moon_sky_rate = FULL_MOON_SKY_RATE_E_S * moon * moon;
        let sub_sky_e = (bortle_sky_rate + moon_sky_rate) * skyglow_transmission * aperture_gain * exp_s;

        let dc_rate = dark_current_e_per_s(self.sensor_temp_c);
        let sub_dark_e = dc_rate * exp_s;
        let read_var = READ_NOISE_E * READ_NOISE_E;

        let sub_noise_var_e2 = sub_signal_e + sub_sky_e + sub_dark_e + read_var;
        let sub_snr = if sub_noise_var_e2 > 1e-9 { sub_signal_e / sub_noise_var_e2.sqrt() } else { 0.0 };

        let prev_n = self.sub_count as f32;
        let new_n = self.sub_count.saturating_add(1);
        let new_n_f = new_n as f32;

        self.sub_count = new_n;
        self.total_exposure_s = self.total_exposure_s.saturating_add(exp_s as u32);
        self.stack_signal += sub_signal_e;
        self.stack_noise_var += sub_noise_var_e2;
        self.stack_snr =
            if self.stack_noise_var > 1e-9 { self.stack_signal / self.stack_noise_var.sqrt() } else { 0.0 };

        self.stack_fwhm_arcsec = (self.stack_fwhm_arcsec * prev_n + fwhm_arcsec) / new_n_f;
        self.stack_elongation = (self.stack_elongation * prev_n + elongation) / new_n_f;

        // Faint limiting magnitude reach: 16.5 baseline → 19.5+ deep cooled stacked reach.
        let site_sqm_bonus = 0.50 * (site.sqm - 21.1).max(0.0);
        let exposure_bonus = 1.25 * log10_det(self.total_exposure_s as f32 / 2.0);
        let seeing_bonus = 0.65 * (1.6 - self.stack_fwhm_arcsec).max(0.0);
        let cooling_bonus = 0.25
            * ((AMBIENT_TEMP_C - self.sensor_temp_c) / (AMBIENT_TEMP_C - COOLER_TARGET_C)).clamp(0.0, 1.0);
        let trailing_mag_loss = 1.50 * log10_det(self.stack_elongation.max(1.0));
        self.stack_mag_limit =
            (BASE_MAG_LIMIT + site_sqm_bonus + exposure_bonus + seeing_bonus + cooling_bonus
                - trailing_mag_loss)
                .clamp(15.0, MAX_MAG_LIMIT);

        let grade = evaluate_quality_grade(self.sub_count, self.stack_snr, self.stack_elongation);

        if grade.as_u8() > self.best_grade {
            self.best_grade = grade.as_u8();
        }
        if mode.is_narrowband() && grade.as_u8() > self.best_narrowband_grade {
            self.best_narrowband_grade = grade.as_u8();
        }
        if self.stack_snr > self.best_apod_snr {
            self.best_apod_snr = self.stack_snr;
        }

        self.evaluate_quests();

        SubframeReport {
            rejection: None,
            sub_index: new_n,
            exposure_s: exp_s,
            sensor_temp_c: self.sensor_temp_c,
            dark_current_e_s: dc_rate,
            contrast_mult,
            skyglow_transmission,
            effective_seeing_arcsec: eff_seeing,
            drift_arcsec,
            fwhm_arcsec,
            elongation,
            trailing_penalty,
            sub_signal_e,
            sub_sky_e,
            sub_dark_e,
            sub_noise_var_e2,
            sub_snr,
            stack_snr: self.stack_snr,
            stack_mag_limit: self.stack_mag_limit,
            grade,
        }
    }

    // ---- Multi-Site Unlock & Travel ------------------------------------------------------------

    /// Whether `site` is unlocked for travel.
    pub const fn is_site_unlocked(&self, site: SiteId) -> bool {
        (self.unlocked_sites_mask & site.bit()) != 0
    }

    /// Travel to an unlocked observing location.
    ///
    /// Resets any active live stack and updates `ambient_temp_c` to the destination's night air.
    pub fn travel_to_site(&mut self, site: SiteId) -> Result<SiteSpec, ObservatoryError> {
        let spec = site.spec();
        if !self.is_site_unlocked(site) {
            return Err(ObservatoryError::SiteLocked {
                site,
                required_quest: spec.unlock_quest,
                credit_option: spec.unlock_cost_credits,
            });
        }
        if self.site() != site {
            self.reset_stack();
            self.site_id = site.as_u8();
            self.ambient_temp_c = spec.ambient_temp_c;
            if !self.cooler_enabled {
                self.sensor_temp_c = spec.ambient_temp_c;
            }
        }
        Ok(spec)
    }

    /// Unlock a credit-purchasable observing location (such as `FoothillsOverlook`) using credits.
    pub fn unlock_site_with_credits(&mut self, site: SiteId) -> Result<SiteSpec, ObservatoryError> {
        let spec = site.spec();
        if self.is_site_unlocked(site) {
            return Err(ObservatoryError::AlreadyUnlocked { site });
        }
        let Some(cost) = spec.unlock_cost_credits else {
            let quest = spec.unlock_quest.unwrap_or(QuestId::ObservatoryKey);
            return Err(ObservatoryError::SiteRequiresQuest { site, quest });
        };
        if self.credits < cost {
            return Err(ObservatoryError::InsufficientCredits { site, have: self.credits, need: cost });
        }
        self.credits -= cost;
        self.unlocked_sites_mask |= site.bit();
        Ok(spec)
    }

    // ---- Astronomy Club Quest Progress Recorders -----------------------------------------------

    /// Whether `quest` has been completed.
    pub const fn is_quest_completed(&self, quest: QuestId) -> bool {
        (self.quest_completed_mask & quest.bit()) != 0
    }

    /// Total number of completed Astronomy Club quests (`0..=8`).
    pub const fn completed_quest_count(&self) -> u32 {
        self.quest_completed_mask.count_ones()
    }

    /// Record a visual observation of a target by catalog ID (e.g. `"Moon"`, `"Jupiter"`, `"M31"`).
    pub fn record_visual_target(&mut self, target_id: &str) -> QuestProgressDelta {
        match target_id {
            "Moon" => self.visual_flags |= VISUAL_FLAG_MOON,
            "Jupiter" => self.visual_flags |= VISUAL_FLAG_JUPITER,
            _ => {}
        }
        self.evaluate_quests()
    }

    /// Update the total distinct Messier objects logged visually (Quest #4 needs `>= 10`).
    pub fn record_messier_count(&mut self, distinct_messier_count: u16) -> QuestProgressDelta {
        self.messier_logged_count = self.messier_logged_count.max(distinct_messier_count.min(110) as u8);
        self.evaluate_quests()
    }

    /// Record a completed 3-stage equatorial polar alignment error in degrees (Quest #2 needs `< 0.15°`).
    pub fn record_polar_alignment_deg(
        &mut self,
        polar_err_deg: f32,
    ) -> Result<QuestProgressDelta, ObservatoryError> {
        if !polar_err_deg.is_finite() || polar_err_deg < 0.0 {
            return Err(ObservatoryError::InvalidInput(
                "polar alignment error must be finite and non-negative",
            ));
        }
        if polar_err_deg < self.best_polar_err_deg {
            self.best_polar_err_deg = polar_err_deg;
        }
        Ok(self.evaluate_quests())
    }

    /// Record splitting `ε¹` & `ε² Lyrae` (the Double-Double) at high magnification (Quest #3).
    pub fn record_double_double_split(
        &mut self,
        magnification: f32,
        seeing_arcsec: f32,
    ) -> Result<QuestProgressDelta, ObservatoryError> {
        if !magnification.is_finite() || magnification <= 0.0 {
            return Err(ObservatoryError::InvalidInput(
                "magnification must be finite and positive; fit a 9 mm eyepiece or 2× Barlow",
            ));
        }
        if !seeing_arcsec.is_finite() || seeing_arcsec <= 0.0 {
            return Err(ObservatoryError::InvalidInput("seeing_arcsec must be finite and positive"));
        }
        if magnification < DOUBLE_DOUBLE_MIN_POWER {
            return Err(ObservatoryError::InsufficientPowerForDoubleDouble {
                power: magnification,
                min_power: DOUBLE_DOUBLE_MIN_POWER,
            });
        }
        if seeing_arcsec > DOUBLE_DOUBLE_MAX_SEEING_ARCSEC {
            return Err(ObservatoryError::PoorSeeingForDoubleDouble {
                seeing_arcsec,
                max_seeing_arcsec: DOUBLE_DOUBLE_MAX_SEEING_ARCSEC,
            });
        }
        self.visual_flags |= VISUAL_FLAG_DOUBLE_DOUBLE;
        Ok(self.evaluate_quests())
    }

    /// Record a completed workbench telescope repair that passed patio night star-test verification (Quest #5).
    pub fn record_verified_repair(&mut self) -> QuestProgressDelta {
        self.verified_repairs = self.verified_repairs.saturating_add(1);
        self.evaluate_quests()
    }

    /// Record observing an ISS overhead pass or high-power Lunar Transit (Quest #6).
    pub fn record_iss_observation(&mut self, _in_lunar_transit: bool) -> QuestProgressDelta {
        self.visual_flags |= VISUAL_FLAG_ISS;
        self.evaluate_quests()
    }

    /// Check whether a single quest's completion requirements are currently satisfied.
    pub fn quest_requirements_met(&self, quest: QuestId) -> bool {
        match quest {
            QuestId::FirstLight => {
                (self.visual_flags & (VISUAL_FLAG_MOON | VISUAL_FLAG_JUPITER))
                    == (VISUAL_FLAG_MOON | VISUAL_FLAG_JUPITER)
            }
            QuestId::PrecisionPolar => {
                self.best_polar_err_deg.is_finite() && self.best_polar_err_deg < POLAR_QUEST_THRESHOLD_DEG
            }
            QuestId::SplitDoubleDouble => (self.visual_flags & VISUAL_FLAG_DOUBLE_DOUBLE) != 0,
            QuestId::MessierApprentice => u16::from(self.messier_logged_count) >= MESSIER_QUEST_TARGET,
            QuestId::MasterTechnician => self.verified_repairs >= REPAIR_QUEST_TARGET,
            QuestId::IssHunter => (self.visual_flags & VISUAL_FLAG_ISS) != 0,
            QuestId::NarrowbandNebulae => self.best_narrowband_quality_grade() >= QualityGrade::Gold,
            QuestId::ObservatoryKey => {
                let other_completed =
                    (self.quest_completed_mask & !QuestId::ObservatoryKey.bit()).count_ones();
                other_completed >= OBSERVATORY_QUEST_PREREQ_COUNT
                    && self.best_quality_grade() >= QualityGrade::Apod
            }
        }
    }

    /// Evaluate all 8 Astronomy Club quests deterministically to a fixed point, awarding credits
    /// and unlocking sites exactly once per quest.
    pub fn evaluate_quests(&mut self) -> QuestProgressDelta {
        let mut delta = QuestProgressDelta::default();
        // Two passes handle chained completion (e.g. Quest #7 becoming the 6th quest for Quest #8).
        for _ in 0..2 {
            let mut changed = false;
            for quest in QUESTS {
                let bit = quest.id.bit();
                if (self.quest_completed_mask & bit) != 0 {
                    continue;
                }
                if self.quest_requirements_met(quest.id) {
                    self.quest_completed_mask |= bit;
                    delta.newly_completed_mask |= bit;
                    changed = true;

                    if (self.quest_claimed_mask & bit) == 0 {
                        self.quest_claimed_mask |= bit;
                        self.credits = self.credits.saturating_add(quest.reward_credits);
                        delta.credits_awarded = delta.credits_awarded.saturating_add(quest.reward_credits);
                    }
                    if let Some(site) = quest.unlocks_site {
                        let sbit = site.bit();
                        if (self.unlocked_sites_mask & sbit) == 0 {
                            self.unlocked_sites_mask |= sbit;
                            delta.newly_unlocked_sites_mask |= sbit;
                        }
                    }
                }
            }
            if !changed {
                break;
            }
        }
        delta
    }
}
