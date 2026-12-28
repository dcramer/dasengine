//! Seasonal showcase nights, Moon phase selector, and deterministic J2000 astronomical
//! ephemeris for Telescope Simulator.
//!
//! Pure deterministic Rust built on `das_entity` and `das_math` (no wall-clock reads, no
//! `HashMap`, no platform transcendentals). Supports four curated Boulder, CO (`40.015° N,
//! 105.2705° W`) seasonal showcase nights plus `RealTonight` driven by a caller-supplied
//! Unix epoch timestamp.

use das_entity::{World, component};
use das_math::{Vec3, acos, asin, atan2, exp, ln, powf, sin_cos, tan};
use std::f32::consts::{LN_10, PI as PI_F32};
use std::f64::consts::{PI as PI_F64, TAU as TAU_F64};

pub const DEG_F32: f32 = PI_F32 / 180.0;
pub const DEG_F64: f64 = PI_F64 / 180.0;
pub const ARCSEC_TO_RAD_F64: f64 = PI_F64 / (180.0 * 3600.0);

/// Boulder, Colorado observing site geodetic latitude (degrees north).
pub const SITE_LAT_DEG: f32 = 40.015;
/// Boulder, Colorado observing site longitude (degrees east; west is negative).
pub const SITE_LON_DEG: f32 = -105.2705;
/// Boulder, Colorado observing site elevation above sea level (metres).
pub const SITE_ELEV_M: f32 = 1600.0;

/// Julian Date of J2000.0 (`2000-01-01 12:00:00 TT/UTC`).
pub const J2000_JD: f64 = 2_451_545.0;
/// Julian Date of Unix epoch (`1970-01-01 00:00:00 UTC`).
pub const UNIX_EPOCH_JD: f64 = 2_440_587.5;
/// Seconds in one Julian day.
pub const SECONDS_PER_DAY: f64 = 86_400.0;
/// Mean obliquity of the ecliptic at J2000.0, in radians (`23.4392911°`).
pub const OBLIQUITY_J2000_RAD: f64 = 23.439_291_1 * DEG_F64;

/// Curated Autumn showcase night: Oct 21, 2020 — 20:15 MDT (`2020-10-22 02:15:00 UTC`).
pub const OCT_21_2020_JD: f64 = 2_459_144.593_75;
/// Unix timestamp (seconds) corresponding to `OCT_21_2020_JD`.
pub const OCT_21_2020_UNIX_S: f64 = (OCT_21_2020_JD - UNIX_EPOCH_JD) * SECONDS_PER_DAY;
/// Days elapsed from J2000.0 to `OCT_21_2020_JD`.
pub const OCT_21_2020_J2000_DAYS: f32 = (OCT_21_2020_JD - J2000_JD) as f32;

/// Curated Winter showcase night: Jan 15, 2021 — 20:00 MST (`2021-01-16 03:00:00 UTC`).
pub const JAN_15_2021_JD: f64 = 2_459_230.625;
/// Curated Spring showcase night: Apr 15, 2021 — 21:00 MDT (`2021-04-16 03:00:00 UTC`).
pub const APR_15_2021_JD: f64 = 2_459_320.625;
/// Curated Summer showcase night: Jul 15, 2021 — 22:00 MDT (`2021-07-16 04:00:00 UTC`).
pub const JUL_15_2021_JD: f64 = 2_459_411.5 + 4.0 / 24.0;

/// Body indices matching `epoch::BODIES` and `guide::TargetSpec::body_index`.
pub const BODY_MOON: usize = 0;
pub const BODY_MERCURY: usize = 1;
pub const BODY_VENUS: usize = 2;
pub const BODY_MARS: usize = 3;
pub const BODY_JUPITER: usize = 4;
pub const BODY_SATURN: usize = 5;
pub const BODY_URANUS: usize = 6;
pub const BODY_NEPTUNE: usize = 7;

/// Four curated Boulder seasonal showcase nights plus deterministic `RealTonight`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum NightPreset {
    /// Oct 21, 2020 — 20:15 MDT: Mars opposition, Jupiter & Saturn, M31, M57, M45 rising.
    #[default]
    Autumn = 0,
    /// Jan 15, 2021 — 20:00 MST: M42 Orion high in south, M45 near zenith, Double Cluster, M1.
    Winter = 1,
    /// Apr 15, 2021 — 21:00 MDT: Virgo/Leo Galaxy Season (M51, M81/M82, M104, Leo Triplet).
    Spring = 2,
    /// Jul 15, 2021 — 22:00 MDT: Core Milky Way, M8 Lagoon, M20, M22, M13 zenith, M57, M27.
    Summer = 3,
    /// Live real-world night driven by an externally provided Unix epoch timestamp.
    RealTonight = 4,
}

impl NightPreset {
    pub const ALL: [Self; 5] = [Self::Autumn, Self::Winter, Self::Spring, Self::Summer, Self::RealTonight];

    pub const fn as_u8(self) -> u8 {
        self as u8
    }

    pub const fn from_u8(raw: u8) -> Self {
        match raw {
            0 => Self::Autumn,
            1 => Self::Winter,
            2 => Self::Spring,
            3 => Self::Summer,
            4 => Self::RealTonight,
            _ => Self::Autumn,
        }
    }

    pub const fn info(self) -> NightInfo {
        preset_info(self)
    }
}

/// Moon phase override mode for any chosen observing night.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum MoonMode {
    /// True ephemeris Moon position and illuminated fraction for the chosen night.
    #[default]
    Natural = 0,
    /// Dark sky (`0%` illumination, Bortle 4 / SQM ~21.1, no moonlight glare).
    NewMoon = 1,
    /// First Quarter (`50%` illumination, crisp crater terminator relief).
    HalfMoon = 2,
    /// Full Moon (`100%` illumination, bright moonlit yard and elevated skyglow).
    FullMoon = 3,
}

impl MoonMode {
    pub const ALL: [Self; 4] = [Self::Natural, Self::NewMoon, Self::HalfMoon, Self::FullMoon];

    pub const fn as_u8(self) -> u8 {
        self as u8
    }

    pub const fn from_u8(raw: u8) -> Self {
        match raw {
            0 => Self::Natural,
            1 => Self::NewMoon,
            2 => Self::HalfMoon,
            3 => Self::FullMoon,
            _ => Self::Natural,
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Natural => "Natural Moon",
            Self::NewMoon => "New Moon (Dark Sky)",
            Self::HalfMoon => "Half Moon (First Quarter)",
            Self::FullMoon => "Full Moon",
        }
    }

    /// Explicit phase override (`0.0..=1.0`), or `None` when using the natural ephemeris phase.
    pub const fn override_phase(self) -> Option<f32> {
        match self {
            Self::Natural => None,
            Self::NewMoon => Some(0.0),
            Self::HalfMoon => Some(0.5),
            Self::FullMoon => Some(1.0),
        }
    }
}

/// Descriptive metadata and astronomical anchor for a seasonal night preset.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NightInfo {
    pub preset: NightPreset,
    pub name: &'static str,
    pub date_str: &'static str,
    pub tz_label: &'static str,
    pub utc_offset_hours: i32,
    pub start_minute_local: i32,
    pub subtitle: &'static str,
    pub highlights: &'static str,
    pub base_jd: f64,
    /// Seconds from astronomical dusk to the preset start time (positive = after dusk).
    pub dusk_offset_s: f32,
    /// Natural Moon illuminated fraction (`0.0..=1.0`) at `base_jd`.
    pub default_moon_phase: f32,
    /// Representative showcase target IDs high in the sky on this night.
    pub showcase_targets: &'static [&'static str],
}

const AUTUMN_TARGETS: &[&str] = &["Mars", "Jupiter", "Saturn", "M31", "M57", "M45"];
const WINTER_TARGETS: &[&str] = &["M42", "M45", "NGC869", "M1", "M35", "M37"];
const SPRING_TARGETS: &[&str] = &["M51", "M81", "M82", "M104", "M101", "Mizar"];
const SUMMER_TARGETS: &[&str] = &["M13", "M57", "M27", "Albireo", "M8", "M20", "M22"];
const REAL_TARGETS: &[&str] = &["Moon", "Jupiter", "Saturn", "Mars", "M31", "M42", "M13"];

/// Return static metadata and astronomical base Julian Date for a `NightPreset`.
pub const fn preset_info(preset: NightPreset) -> NightInfo {
    match preset {
        NightPreset::Autumn => NightInfo {
            preset: NightPreset::Autumn,
            name: "Autumn — Planets & Andromeda",
            date_str: "Oct 21, 2020 · 20:15 MDT",
            tz_label: "MDT",
            utc_offset_hours: -6,
            start_minute_local: 20 * 60 + 15,
            subtitle: "Mars opposition, Jupiter & Saturn in evening sky",
            highlights: "Mars near opposition, Jupiter & Saturn in the southwest, M31 Andromeda high east, M57 Ring Nebula, M45 Pleiades rising",
            base_jd: OCT_21_2020_JD,
            dusk_offset_s: 2_100.0,
            default_moon_phase: 0.347,
            showcase_targets: AUTUMN_TARGETS,
        },
        NightPreset::Winter => NightInfo {
            preset: NightPreset::Winter,
            name: "Winter — Orion & Pleiades",
            date_str: "Jan 15, 2021 · 20:00 MST",
            tz_label: "MST",
            utc_offset_hours: -7,
            start_minute_local: 20 * 60,
            subtitle: "M42 Orion high in south, M45 Pleiades near zenith",
            highlights: "M42 Orion Nebula & Trapezium, M45 Pleiades near zenith, NGC 869/884 Double Cluster, Aldebaran, Sirius rising, M1 Crab Nebula",
            base_jd: JAN_15_2021_JD,
            dusk_offset_s: 5_400.0,
            default_moon_phase: 0.082,
            showcase_targets: WINTER_TARGETS,
        },
        NightPreset::Spring => NightInfo {
            preset: NightPreset::Spring,
            name: "Spring — Galaxy Season",
            date_str: "Apr 15, 2021 · 21:00 MDT",
            tz_label: "MDT",
            utc_offset_hours: -6,
            start_minute_local: 21 * 60,
            subtitle: "Virgo & Leo galaxies overhead in a dark spring sky",
            highlights: "M51 Whirlpool, M81/M82 Bode's & Cigar, M104 Sombrero, M65/M66 Leo Triplet, M3 & M13 rising, Castor & Cor Caroli doubles",
            base_jd: APR_15_2021_JD,
            dusk_offset_s: 900.0,
            default_moon_phase: 0.132,
            showcase_targets: SPRING_TARGETS,
        },
        NightPreset::Summer => NightInfo {
            preset: NightPreset::Summer,
            name: "Summer — Milky Way Core",
            date_str: "Jul 15, 2021 · 22:00 MDT",
            tz_label: "MDT",
            utc_offset_hours: -6,
            start_minute_local: 22 * 60,
            subtitle: "Milky Way overhead, Hercules zenith, Sagittarius nebulae",
            highlights: "Core Milky Way overhead, M8 Lagoon, M20 Trifid, M22, M13 Hercules at zenith, M57 Ring, M27 Dumbbell, Albireo & ε Lyrae",
            base_jd: JUL_15_2021_JD,
            dusk_offset_s: 600.0,
            default_moon_phase: 0.362,
            showcase_targets: SUMMER_TARGETS,
        },
        NightPreset::RealTonight => NightInfo {
            preset: NightPreset::RealTonight,
            name: "Real Tonight",
            date_str: "Live UTC Ephemeris",
            tz_label: "UTC",
            utc_offset_hours: 0,
            start_minute_local: 0,
            subtitle: "Real-time planetary, solar, lunar & sidereal sky",
            highlights: "Live J2000 GMST, solar/lunar position & phase, and Keplerian ephemerides for Mercury through Neptune",
            base_jd: OCT_21_2020_JD,
            dusk_offset_s: 0.0,
            default_moon_phase: 0.5,
            showcase_targets: REAL_TARGETS,
        },
    }
}

/// Atmospheric weather & seeing condition codes (Antoniadi I–IV).
pub const WEATHER_CRYSTAL: u8 = 0;
pub const WEATHER_GOOD: u8 = 1;
pub const WEATHER_AVERAGE: u8 = 2;
pub const WEATHER_POOR: u8 = 3;

/// Deterministic atmospheric weather, seeing, transparency, and humidity presets (Antoniadi I–IV).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum WeatherMode {
    /// Antoniadi I — laminar crystal air (`0.7″` zenith seeing, `96%` transparency, dry).
    Crystal = 0,
    /// Antoniadi II — crisp clear night (`1.2″` zenith seeing, `88%` transparency, default).
    #[default]
    Good = 1,
    /// Antoniadi III — moderate jet-stream shimmer (`2.1″` zenith seeing, `78%` transparency).
    Average = 2,
    /// Antoniadi IV — turbulent humid night (`3.4″` zenith seeing, `62%` transparency, fast dew).
    Poor = 3,
}

impl WeatherMode {
    pub const ALL: [Self; 4] = [Self::Crystal, Self::Good, Self::Average, Self::Poor];

    pub const fn as_u8(self) -> u8 {
        self as u8
    }

    pub const fn from_u8(raw: u8) -> Self {
        match raw {
            0 => Self::Crystal,
            1 => Self::Good,
            2 => Self::Average,
            3 => Self::Poor,
            _ => Self::Good,
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Crystal => "Crystal (Antoniadi I)",
            Self::Good => "Good (Antoniadi II)",
            Self::Average => "Average (Antoniadi III)",
            Self::Poor => "Poor (Antoniadi IV)",
        }
    }

    pub const fn short_label(self) -> &'static str {
        match self {
            Self::Crystal => "Crystal",
            Self::Good => "Good",
            Self::Average => "Average",
            Self::Poor => "Poor",
        }
    }

    pub const fn antoniadi(self) -> &'static str {
        match self {
            Self::Crystal => "Antoniadi I",
            Self::Good => "Antoniadi II",
            Self::Average => "Antoniadi III",
            Self::Poor => "Antoniadi IV",
        }
    }

    /// Zenith atmospheric seeing FWHM in arcseconds.
    pub const fn seeing_arcsec(self) -> f32 {
        match self {
            Self::Crystal => 0.7,
            Self::Good => 1.2,
            Self::Average => 2.1,
            Self::Poor => 3.4,
        }
    }

    /// Atmospheric sky transparency fraction (`0.0..=1.0`).
    pub const fn transparency(self) -> f32 {
        match self {
            Self::Crystal => 0.96,
            Self::Good => 0.88,
            Self::Average => 0.78,
            Self::Poor => 0.62,
        }
    }

    /// Relative outdoor humidity / dew buildup multiplier (`> 1.0` builds dew faster).
    pub const fn humidity_scale(self) -> f32 {
        match self {
            Self::Crystal => 0.65,
            Self::Good => 1.00,
            Self::Average => 1.45,
            Self::Poor => 2.40,
        }
    }
}

component! {
    /// Replicated observing night preset, Moon phase override, weather/seeing mode, and
    /// deterministic Real Tonight epoch.
    ///
    /// Strictly 16 bytes, `repr(C)`, zero implicit padding, replicated to `Audience::Nearby`.
    pub struct NightConfig: nearby {
        /// External Unix epoch timestamp (seconds) used when `preset == NightPreset::RealTonight`.
        real_unix_s: f64 = OCT_21_2020_UNIX_S,
        /// Days from J2000.0 for the active base night (kept synced for compact HUD/tools).
        base_jd_offset_days: f32 = OCT_21_2020_J2000_DAYS,
        /// `NightPreset` discriminant (`0=Autumn, 1=Winter, 2=Spring, 3=Summer, 4=RealTonight`).
        preset: u8 = 0,
        /// `MoonMode` discriminant (`0=Natural, 1=NewMoon, 2=HalfMoon, 3=FullMoon`).
        moon_mode: u8 = 0,
        /// `WeatherMode` discriminant (`0=Crystal, 1=Good [default], 2=Average, 3=Poor`).
        weather: u8 = WEATHER_GOOD,
        /// Explicit tail padding for zero-gap `repr(C)` layout.
        spare: u8 = 0,
    }
}

/// Register the `NightConfig` component with a `World`.
pub fn register(world: &mut World) {
    world.register::<NightConfig>();
}

impl NightConfig {
    /// Construct a `NightConfig` for one of the curated seasonal presets.
    pub fn for_preset(preset: NightPreset, moon_mode: MoonMode) -> Self {
        let base_jd = preset_info(preset).base_jd;
        Self {
            real_unix_s: unix_from_julian_date(base_jd),
            base_jd_offset_days: (base_jd - J2000_JD) as f32,
            preset: preset.as_u8(),
            moon_mode: moon_mode.as_u8(),
            weather: WEATHER_GOOD,
            spare: 0,
        }
    }

    /// Construct a deterministic `RealTonight` configuration from an explicit Unix timestamp.
    pub fn real_tonight(unix_seconds: f64, moon_mode: MoonMode) -> Self {
        let safe_unix = if unix_seconds.is_finite() { unix_seconds } else { OCT_21_2020_UNIX_S };
        let jd = julian_date_from_unix(safe_unix);
        Self {
            real_unix_s: safe_unix,
            base_jd_offset_days: (jd - J2000_JD) as f32,
            preset: NightPreset::RealTonight.as_u8(),
            moon_mode: moon_mode.as_u8(),
            weather: WEATHER_GOOD,
            spare: 0,
        }
    }

    pub const fn night_preset(&self) -> NightPreset {
        NightPreset::from_u8(self.preset)
    }

    pub const fn moon_mode(&self) -> MoonMode {
        MoonMode::from_u8(self.moon_mode)
    }

    pub const fn weather_mode(&self) -> WeatherMode {
        WeatherMode::from_u8(self.weather)
    }

    pub fn set_preset(&mut self, preset: NightPreset) {
        self.preset = preset.as_u8();
        let jd = self.base_jd();
        self.base_jd_offset_days = (jd - J2000_JD) as f32;
    }

    pub fn set_real_tonight(&mut self, unix_seconds: f64) {
        let safe_unix = if unix_seconds.is_finite() { unix_seconds } else { OCT_21_2020_UNIX_S };
        self.preset = NightPreset::RealTonight.as_u8();
        self.real_unix_s = safe_unix;
        self.base_jd_offset_days = (julian_date_from_unix(safe_unix) - J2000_JD) as f32;
    }

    pub fn set_moon_mode(&mut self, mode: MoonMode) {
        self.moon_mode = mode.as_u8();
    }

    pub fn set_weather_mode(&mut self, mode: WeatherMode) {
        self.weather = mode.as_u8();
    }

    /// Exact double-precision Julian Date of the active night's starting instant (`elapsed = 0`).
    pub fn base_jd(&self) -> f64 {
        match self.night_preset() {
            NightPreset::RealTonight => julian_date_from_unix(self.real_unix_s),
            other => preset_info(other).base_jd,
        }
    }

    /// Exact Julian Date after advancing `elapsed_seconds` from the active night's starting instant.
    pub fn julian_date(&self, elapsed_seconds: f64) -> f64 {
        let dt = if elapsed_seconds.is_finite() { elapsed_seconds } else { 0.0 };
        self.base_jd() + dt / SECONDS_PER_DAY
    }

    /// Resolve Moon direction, phase, and skyglow visibility for this config at `elapsed_seconds`.
    pub fn resolve_moon(&self, elapsed_seconds: f64, lat_deg: f32, lon_deg: f32) -> ResolvedMoon {
        resolve_moon(self.moon_mode(), self.julian_date(elapsed_seconds), lat_deg, lon_deg)
    }
}

/// Resolved Moon state after applying `MoonMode` overrides.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ResolvedMoon {
    /// J2000 equatorial unit direction of the Moon.
    pub eq_dir: Vec3,
    /// Local world unit direction (`+X` east, `+Y` up, `-Z` north) without refraction.
    pub world_dir: Vec3,
    /// Illuminated fraction in `[0.0, 1.0]`.
    pub phase: f32,
    /// Altitude above horizon in degrees.
    pub altitude_deg: f32,
    /// `false` in `MoonMode::NewMoon` or when the natural Moon is below the horizon.
    pub visible: bool,
}

// ============================================================================
// Pure deterministic math helpers (zero platform transcendentals)
// ============================================================================

/// Wrap an angle in radians to `(-π, π]` using exact `f64` modular arithmetic.
fn wrap_pm_pi(rad: f64) -> f64 {
    let r = rad.rem_euclid(TAU_F64);
    if r > PI_F64 { r - TAU_F64 } else { r }
}

/// Deterministic `sin` and `cos` for an `f64` angle in radians via `das_math::sin_cos`.
///
/// Range-reduces in `f64` to `(-π, π]` before evaluating `libm::sinf/cosf`, achieving
/// `< 2.5e-7 rad` (`< 0.05 arcsec`) accuracy identically on server and browser.
fn sin_cos_d(rad: f64) -> (f64, f64) {
    let (s, c) = sin_cos(wrap_pm_pi(rad) as f32);
    (s as f64, c as f64)
}

fn sin_d(rad: f64) -> f64 {
    sin_cos_d(rad).0
}

fn cos_d(rad: f64) -> f64 {
    sin_cos_d(rad).1
}

/// Convert a Unix epoch timestamp (seconds since `1970-01-01 00:00:00 UTC`) to Julian Date.
pub fn julian_date_from_unix(unix_seconds: f64) -> f64 {
    if !unix_seconds.is_finite() {
        return OCT_21_2020_JD;
    }
    UNIX_EPOCH_JD + unix_seconds / SECONDS_PER_DAY
}

/// Inverse of [`julian_date_from_unix`]: convert Julian Date to Unix epoch seconds.
pub fn unix_from_julian_date(jd: f64) -> f64 {
    if !jd.is_finite() {
        return OCT_21_2020_UNIX_S;
    }
    (jd - UNIX_EPOCH_JD) * SECONDS_PER_DAY
}

/// IAU 1982 Greenwich Mean Sidereal Time (GMST) in radians in `[0, 2π)`, accurate to `< 0.1"`.
pub fn gmst_rad(jd: f64) -> f64 {
    let jd = if jd.is_finite() { jd } else { J2000_JD };
    let d = jd - J2000_JD;
    let t = d / 36_525.0;
    // Split integer days out of the 360°/day term to preserve full f64 precision far from J2000.
    let frac_day = d - d.floor();
    let deg = 280.460_618_37 + 360.0 * frac_day + 0.985_647_366_29 * d + 0.000_387_933 * t * t
        - (t * t * t) / 38_710_000.0;
    deg.rem_euclid(360.0) * DEG_F64
}

/// Local Mean Sidereal Time (LST) in radians in `[0, 2π)` for east longitude `lon_deg`
/// (west longitudes are negative, e.g. `-105.2705` for Boulder, CO).
pub fn lst_rad(jd: f64, lon_deg: f64) -> f64 {
    let lon = if lon_deg.is_finite() { lon_deg } else { 0.0 };
    (gmst_rad(jd) + lon * DEG_F64).rem_euclid(TAU_F64)
}

/// Unit J2000 equatorial vector `(cos dec cos ra, cos dec sin ra, sin dec)` from degrees.
pub fn equatorial_dir(ra_deg: f32, dec_deg: f32) -> Vec3 {
    let (sd, cd) = sin_cos(dec_deg * DEG_F32);
    let (sr, cr) = sin_cos(ra_deg * DEG_F32);
    Vec3::new(cd * cr, cd * sr, sd)
}

/// Rotate a J2000 equatorial vector into the local world frame `(East, Up, South)`.
pub fn world_from_equatorial(axes: [Vec3; 3], eq: Vec3) -> Vec3 {
    axes[0] * eq.x + axes[1] * eq.y + axes[2] * eq.z
}

/// Inverse of [`world_from_equatorial`]: local world `(East, Up, South)` to J2000 equatorial.
pub fn equatorial_from_world(axes: [Vec3; 3], world: Vec3) -> Vec3 {
    Vec3::new(axes[0].dot(world), axes[1].dot(world), axes[2].dot(world))
}

/// Standard Bennett atmospheric refraction (radians) at altitude `alt_rad` and site elevation `elev_m`.
pub fn refraction_rad(alt_rad: f32, elev_m: f32) -> f32 {
    let x = (alt_rad / DEG_F32).max(-1.9);
    (1.02 / tan((x + 10.3 / (x + 5.11)) * DEG_F32)).max(0.0) * DEG_F32 / 60.0 * exp(-elev_m / 8400.0)
}

/// Apply atmospheric refraction to a local world unit direction (`+Y` up).
pub fn refract_world(w: Vec3, elev_m: f32) -> Vec3 {
    let up = Vec3::Y - w * w.y;
    if up.length() < 1e-3 {
        return w;
    }
    let r = refraction_rad(asin(w.y.clamp(-1.0, 1.0)), elev_m);
    (w + up * (tan(r) / up.length())).direction_or(w)
}

/// Convert a local world direction (`+X` east, `+Y` up, `-Z` north) to `(altitude_deg, azimuth_deg)`
/// where `0° = North, 90° = East, 180° = South, 270° = West`.
pub fn alt_az_deg(world_dir: Vec3) -> (f32, f32) {
    let u = world_dir.direction_or(Vec3::new(0.0, 0.0, -1.0));
    let az = (atan2(u.x, -u.z) / DEG_F32).rem_euclid(360.0);
    let alt = asin(u.y.clamp(-1.0, 1.0)) / DEG_F32;
    (alt, if az >= 360.0 { 0.0 } else { az })
}

/// Build a local world unit vector from `(altitude_deg, azimuth_deg)` (`0° = N, 90° = E`).
pub fn world_from_alt_az(alt_deg: f32, az_deg: f32) -> Vec3 {
    let (sa, ca) = sin_cos(alt_deg * DEG_F32);
    let (sz, cz) = sin_cos(az_deg * DEG_F32);
    Vec3::new(ca * sz, sa, -ca * cz)
}

// ============================================================================
// IAU 1976 (Lieske) J2000 <-> Mean-of-Date Precession & Nutation
// ============================================================================

/// 3×3 orthogonal precession matrix `P` mapping J2000 equatorial vectors to mean-of-date
/// equatorial vectors (`r_date = P * r_j2000`). Stored in row-major order.
fn precession_matrix_j2000_to_date(t: f64) -> [[f64; 3]; 3] {
    let t2 = t * t;
    let t3 = t2 * t;
    let zeta = (2306.2181 * t + 0.30188 * t2 + 0.017_998 * t3) * ARCSEC_TO_RAD_F64;
    let z = (2306.2181 * t + 1.09468 * t2 + 0.018_203 * t3) * ARCSEC_TO_RAD_F64;
    let theta = (2004.3109 * t - 0.42665 * t2 - 0.041_833 * t3) * ARCSEC_TO_RAD_F64;

    let (s_zeta, c_zeta) = sin_cos_d(zeta);
    let (s_z, c_z) = sin_cos_d(z);
    let (s_th, c_th) = sin_cos_d(theta);

    [
        [c_z * c_th * c_zeta - s_z * s_zeta, -c_z * c_th * s_zeta - s_z * c_zeta, -c_z * s_th],
        [s_z * c_th * c_zeta + c_z * s_zeta, -s_z * c_th * s_zeta + c_z * c_zeta, -s_z * s_th],
        [s_th * c_zeta, -s_th * s_zeta, c_th],
    ]
}

fn mat3_mul_transpose(p: &[[f64; 3]; 3], v: [f64; 3]) -> [f64; 3] {
    [
        p[0][0] * v[0] + p[1][0] * v[1] + p[2][0] * v[2],
        p[0][1] * v[0] + p[1][1] * v[1] + p[2][1] * v[2],
        p[0][2] * v[0] + p[1][2] * v[1] + p[2][2] * v[2],
    ]
}

/// Leading nutation terms `(delta_psi_rad, delta_eps_rad, mean_eps_rad)` for epoch `t` (Julian centuries).
fn nutation_and_obliquity(t: f64) -> (f64, f64, f64) {
    // Ascending node of the Moon's mean orbit and Sun's mean longitude (degrees).
    let omega = (125.044_52 - 1_934.136_261 * t) * DEG_F64;
    let l_sun = (280.4665 + 36_000.769_8 * t) * DEG_F64;
    let l_moon = (218.3165 + 481_267.881_3 * t) * DEG_F64;
    let (s_om, c_om) = sin_cos_d(omega);
    let (s_2ls, c_2ls) = sin_cos_d(2.0 * l_sun);
    let (s_2lm, c_2lm) = sin_cos_d(2.0 * l_moon);

    let d_psi = (-17.20 * s_om - 1.32 * s_2ls - 0.23 * s_2lm) * ARCSEC_TO_RAD_F64;
    let d_eps = (9.20 * c_om + 0.57 * c_2ls + 0.10 * c_2lm) * ARCSEC_TO_RAD_F64;
    let eps0 = (23.439_291_1 - 0.013_004_167 * t - 1.64e-7 * t * t) * DEG_F64;
    (d_psi, d_eps, eps0)
}

/// Exact `[X, Y, Z]` world frame axes for transforming J2000 equatorial unit directions into the
/// local horizontal world frame (`+X` = East, `+Y` = Up, `-Z` = North, `+Z` = South), matching
/// `games/telescope/shared/src/sky.rs::AXES`.
///
/// Incorporates IAU 1982 GMST, equation of the equinoxes (GAST), and IAU 1976 precession +
/// nutation from J2000.0 to `jd`, so `world = axes[0]*eq.x + axes[1]*eq.y + axes[2]*eq.z`.
pub fn equatorial_axes_for_jd(jd: f64, lat_deg: f32, lon_deg: f32) -> [Vec3; 3] {
    let jd = if jd.is_finite() { jd } else { OCT_21_2020_JD };
    let lat = if lat_deg.is_finite() { (lat_deg as f64).clamp(-90.0, 90.0) } else { SITE_LAT_DEG as f64 };
    let lon = if lon_deg.is_finite() { lon_deg as f64 } else { SITE_LON_DEG as f64 };
    let t = (jd - J2000_JD) / 36_525.0;

    let p = precession_matrix_j2000_to_date(t);
    let (d_psi, d_eps, eps0) = nutation_and_obliquity(t);
    let (s_eps, c_eps) = sin_cos_d(eps0);
    let eq_equinox = d_psi * c_eps;

    // First-order nutation matrix N (mean-of-date -> true-of-date, exact to < 0.01").
    let n =
        [[1.0, -d_psi * c_eps, -d_psi * s_eps], [d_psi * c_eps, 1.0, -d_eps], [d_psi * s_eps, d_eps, 1.0]];

    // Combine M = N * P (J2000 -> true equatorial of date).
    let mut m = [[0.0_f64; 3]; 3];
    for r in 0..3 {
        for c in 0..3 {
            m[r][c] = n[r][0] * p[0][c] + n[r][1] * p[1][c] + n[r][2] * p[2][c];
        }
    }

    // Local Apparent Sidereal Time (LAST) and site latitude.
    let last = lst_rad(jd, lon) + eq_equinox;
    let (s_lst, c_lst) = sin_cos_d(last);
    let (s_lat, c_lat) = sin_cos_d(lat * DEG_F64);

    // True-of-date equatorial -> world (East, Up, South) basis columns:
    let h =
        [[-s_lst, c_lat * c_lst, s_lat * c_lst], [c_lst, c_lat * s_lst, s_lat * s_lst], [0.0, s_lat, -c_lat]];

    let col = |j: usize| {
        let ex = h[0][0] * m[0][j] + h[1][0] * m[1][j] + h[2][0] * m[2][j];
        let ey = h[0][1] * m[0][j] + h[1][1] * m[1][j] + h[2][1] * m[2][j];
        let ez = h[0][2] * m[0][j] + h[1][2] * m[1][j] + h[2][2] * m[2][j];
        Vec3::new(ex as f32, ey as f32, ez as f32).direction_or(Vec3::X)
    };
    [col(0), col(1), col(2)]
}

// ============================================================================
// Solar, Lunar & Planetary J2000 Ephemerides (1950–2050)
// ============================================================================

/// Geocentric J2000 equatorial unit direction of the Sun at Julian Date `jd` (accurate to `< 0.02°`).
pub fn sun_equatorial(jd: f64) -> Vec3 {
    let jd = if jd.is_finite() { jd } else { OCT_21_2020_JD };
    let t = (jd - J2000_JD) / 36_525.0;
    let t2 = t * t;

    // Meeus Ch. 25 solar geometric longitude (mean equinox of date).
    let l0 = (280.466_46 + 36_000.769_83 * t + 0.000_303_2 * t2).rem_euclid(360.0);
    let m_deg = (357.529_11 + 35_999.050_29 * t - 0.000_153_7 * t2).rem_euclid(360.0);
    let m = m_deg * DEG_F64;

    let c_deg = (1.914_602 - 0.004_817 * t - 0.000_014 * t2) * sin_d(m)
        + (0.019_993 - 0.000_101 * t) * sin_d(2.0 * m)
        + 0.000_289 * sin_d(3.0 * m);
    // Apply constant of aberration (-20.49" = -0.00569°) for apparent direction matching epoch::SUN.
    let lambda = (l0 + c_deg - 0.005_69) * DEG_F64;
    let (_, _, eps0) = nutation_and_obliquity(t);

    let (s_lam, c_lam) = sin_cos_d(lambda);
    let (s_eps, c_eps) = sin_cos_d(eps0);
    let eq_date = [c_lam, s_lam * c_eps, s_lam * s_eps];

    // Rotate from mean equinox of date back to J2000 equatorial.
    let p = precession_matrix_j2000_to_date(t);
    let eq_j2000 = mat3_mul_transpose(&p, eq_date);
    Vec3::new(eq_j2000[0] as f32, eq_j2000[1] as f32, eq_j2000[2] as f32).direction_or(Vec3::X)
}

/// Geocentric J2000 equatorial unit direction and illuminated phase fraction (`0.0..=1.0`)
/// of the Moon at Julian Date `jd` (truncated Meeus Ch. 47 ELP-2000, accurate to `< 0.05°`).
pub fn moon_equatorial_and_phase(jd: f64) -> (Vec3, f32) {
    let (eq, dist_km) = moon_equatorial_and_dist_km(jd);
    let sun = sun_equatorial(jd);
    let cos_elong = (eq.dot(sun) as f64).clamp(-1.0, 1.0);
    let elong = acos(cos_elong as f32) as f64;
    // Finite Earth-Moon / Earth-Sun distance parallax correction on solar phase angle.
    let sun_dist_km = 149_597_870.7;
    let (s_el, c_el) = sin_cos_d(elong);
    let phase_angle = atan2((sun_dist_km * s_el) as f32, (dist_km - sun_dist_km * c_el) as f32);
    let phase = (0.5 * (1.0 + cos_d(phase_angle as f64) as f32)).clamp(0.0, 1.0);
    (eq, phase)
}

fn moon_equatorial_and_dist_km(jd: f64) -> (Vec3, f64) {
    let jd = if jd.is_finite() { jd } else { OCT_21_2020_JD };
    let t = (jd - J2000_JD) / 36_525.0;
    let t2 = t * t;
    let t3 = t2 * t;

    let lp = (218.316_447_7 + 481_267.881_234_21 * t - 0.001_578_6 * t2 + t3 / 538_841.0).rem_euclid(360.0);
    let d = (297.850_192_1 + 445_267.111_403_4 * t - 0.001_881_9 * t2 + t3 / 545_868.0).rem_euclid(360.0)
        * DEG_F64;
    let m = (357.529_109_2 + 35_999.050_290_9 * t - 0.000_153_6 * t2).rem_euclid(360.0) * DEG_F64;
    let mp = (134.963_396_4 + 477_198.867_505_5 * t + 0.008_741_4 * t2 + t3 / 69_699.0).rem_euclid(360.0)
        * DEG_F64;
    let f = (93.272_095_0 + 483_202.017_523_3 * t - 0.003_653_9 * t2).rem_euclid(360.0) * DEG_F64;

    let d_lon_deg = 6.288_774 * sin_d(mp)
        + 1.274_027 * sin_d(2.0 * d - mp)
        + 0.658_314 * sin_d(2.0 * d)
        + 0.213_618 * sin_d(2.0 * mp)
        - 0.185_116 * sin_d(m)
        - 0.114_332 * sin_d(2.0 * f)
        + 0.058_793 * sin_d(2.0 * d - 2.0 * mp)
        + 0.057_066 * sin_d(2.0 * d - m - mp)
        + 0.053_322 * sin_d(2.0 * d + mp)
        + 0.045_758 * sin_d(2.0 * d - m)
        - 0.040_923 * sin_d(m - mp)
        - 0.034_720 * sin_d(d)
        - 0.030_383 * sin_d(m + mp)
        + 0.015_327 * sin_d(2.0 * d - 2.0 * f)
        - 0.012_528 * sin_d(mp + 2.0 * f)
        + 0.010_980 * sin_d(mp - 2.0 * f)
        + 0.010_675 * sin_d(4.0 * d - mp)
        + 0.010_034 * sin_d(3.0 * mp);

    let lat_deg = 5.128_122 * sin_d(f)
        + 0.280_602 * sin_d(mp + f)
        + 0.277_693 * sin_d(mp - f)
        + 0.173_237 * sin_d(2.0 * d - f)
        + 0.055_413 * sin_d(2.0 * d - mp + f)
        + 0.046_271 * sin_d(2.0 * d - mp - f)
        + 0.032_573 * sin_d(2.0 * d + f)
        + 0.017_198 * sin_d(2.0 * mp + f)
        + 0.009_266 * sin_d(2.0 * d + mp - f)
        + 0.008_822 * sin_d(2.0 * mp - f);

    let dist_km = 385_000.56
        - 20_905.355 * cos_d(mp)
        - 3_699.111 * cos_d(2.0 * d - mp)
        - 2_955.968 * cos_d(2.0 * d)
        - 569.925 * cos_d(2.0 * mp);

    let lon = (lp + d_lon_deg) * DEG_F64;
    let lat = lat_deg * DEG_F64;
    let (_, _, eps0) = nutation_and_obliquity(t);

    let (s_lon, c_lon) = sin_cos_d(lon);
    let (s_lat, c_lat) = sin_cos_d(lat);
    let (s_eps, c_eps) = sin_cos_d(eps0);

    let x_ecl = c_lat * c_lon;
    let y_ecl = c_lat * s_lon;
    let z_ecl = s_lat;

    let eq_date = [x_ecl, y_ecl * c_eps - z_ecl * s_eps, y_ecl * s_eps + z_ecl * c_eps];
    let p = precession_matrix_j2000_to_date(t);
    let eq_j2000 = mat3_mul_transpose(&p, eq_date);
    let dir = Vec3::new(eq_j2000[0] as f32, eq_j2000[1] as f32, eq_j2000[2] as f32).direction_or(Vec3::X);
    (dir, dist_km)
}

/// JPL Standish (1992) Table 1 J2000 Keplerian orbital elements (valid 1800 AD – 2050 AD).
#[derive(Clone, Copy)]
struct OrbitalElements {
    a0: f64,
    a_dot: f64,
    e0: f64,
    e_dot: f64,
    i0: f64,
    i_dot: f64,
    l0: f64,
    l_dot: f64,
    w_bar0: f64,
    w_bar_dot: f64,
    node0: f64,
    node_dot: f64,
}

const EARTH_ELEMENTS: OrbitalElements = OrbitalElements {
    a0: 1.000_002_61,
    a_dot: 0.000_005_62,
    e0: 0.016_711_23,
    e_dot: -0.000_043_92,
    i0: -0.000_015_31,
    i_dot: -0.012_946_68,
    l0: 100.464_571_66,
    l_dot: 35_999.372_449_81,
    w_bar0: 102.937_681_93,
    w_bar_dot: 0.323_273_64,
    node0: 0.0,
    node_dot: 0.0,
};

/// Indexed `0..7` for Mercury, Venus, Mars, Jupiter, Saturn, Uranus, Neptune.
const PLANET_ELEMENTS: [OrbitalElements; 7] = [
    // Mercury
    OrbitalElements {
        a0: 0.387_099_27,
        a_dot: 0.000_000_37,
        e0: 0.205_635_93,
        e_dot: 0.000_019_06,
        i0: 7.004_979_02,
        i_dot: -0.005_947_49,
        l0: 252.250_323_50,
        l_dot: 149_472.674_111_75,
        w_bar0: 77.457_796_28,
        w_bar_dot: 0.160_476_89,
        node0: 48.330_765_93,
        node_dot: -0.125_340_81,
    },
    // Venus
    OrbitalElements {
        a0: 0.723_335_66,
        a_dot: 0.000_003_90,
        e0: 0.006_776_72,
        e_dot: -0.000_041_07,
        i0: 3.394_676_05,
        i_dot: -0.000_788_90,
        l0: 181.979_099_50,
        l_dot: 58_517.815_387_29,
        w_bar0: 131.602_467_18,
        w_bar_dot: 0.002_683_29,
        node0: 76.679_842_55,
        node_dot: -0.277_694_18,
    },
    // Mars
    OrbitalElements {
        a0: 1.523_710_34,
        a_dot: 0.000_018_47,
        e0: 0.093_394_10,
        e_dot: 0.000_078_82,
        i0: 1.849_691_42,
        i_dot: -0.008_131_31,
        l0: -4.553_432_05,
        l_dot: 19_140.302_684_99,
        w_bar0: -23.943_629_59,
        w_bar_dot: 0.444_410_88,
        node0: 49.559_538_91,
        node_dot: -0.292_573_43,
    },
    // Jupiter
    OrbitalElements {
        a0: 5.202_887_00,
        a_dot: -0.000_116_07,
        e0: 0.048_386_24,
        e_dot: -0.000_132_53,
        i0: 1.304_396_95,
        i_dot: -0.001_837_14,
        l0: 34.396_440_51,
        l_dot: 3_034.746_127_75,
        w_bar0: 14.728_479_83,
        w_bar_dot: 0.212_526_68,
        node0: 100.473_909_09,
        node_dot: 0.204_691_06,
    },
    // Saturn
    OrbitalElements {
        a0: 9.536_675_94,
        a_dot: -0.001_250_60,
        e0: 0.053_861_79,
        e_dot: -0.000_509_91,
        i0: 2.485_991_87,
        i_dot: 0.001_936_09,
        l0: 49.954_244_23,
        l_dot: 1_222.493_622_01,
        w_bar0: 92.598_878_31,
        w_bar_dot: -0.418_972_16,
        node0: 113.662_424_48,
        node_dot: -0.288_677_94,
    },
    // Uranus
    OrbitalElements {
        a0: 19.189_164_64,
        a_dot: -0.001_961_76,
        e0: 0.047_257_44,
        e_dot: -0.000_043_97,
        i0: 0.772_637_83,
        i_dot: -0.002_429_39,
        l0: 313.238_104_51,
        l_dot: 428.482_027_85,
        w_bar0: 170.954_276_30,
        w_bar_dot: 0.408_052_81,
        node0: 74.016_925_03,
        node_dot: 0.042_405_89,
    },
    // Neptune
    OrbitalElements {
        a0: 30.069_922_76,
        a_dot: 0.000_262_91,
        e0: 0.008_590_48,
        e_dot: 0.000_051_05,
        i0: 1.770_043_47,
        i_dot: 0.000_353_72,
        l0: -55.120_029_69,
        l_dot: 218.459_453_25,
        w_bar0: 44.964_762_27,
        w_bar_dot: -0.322_414_64,
        node0: 131.784_225_74,
        node_dot: -0.005_086_64,
    },
];

/// Compute heliocentric J2000 ecliptic position `(x, y, z)` in AU from JPL Standish elements.
fn heliocentric_ecliptic_au(el: &OrbitalElements, t: f64) -> [f64; 3] {
    let a = el.a0 + el.a_dot * t;
    let e = (el.e0 + el.e_dot * t).clamp(0.0, 0.99);
    let inc = (el.i0 + el.i_dot * t) * DEG_F64;
    let l = el.l0 + el.l_dot * t;
    let w_bar = el.w_bar0 + el.w_bar_dot * t;
    let node = (el.node0 + el.node_dot * t) * DEG_F64;

    let omega = (w_bar - (el.node0 + el.node_dot * t)) * DEG_F64;
    let m = wrap_pm_pi((l - w_bar) * DEG_F64);

    // Solve Kepler's equation E - e * sin(E) = M via Newton-Raphson (converges in <= 6 steps).
    let mut ecc = m + e * sin_d(m);
    for _ in 0..6 {
        let (s_e, c_e) = sin_cos_d(ecc);
        let d_e = (ecc - e * s_e - m) / (1.0 - e * c_e);
        ecc -= d_e;
        if d_e.abs() < 1e-7 {
            break;
        }
    }

    let (s_e, c_e) = sin_cos_d(ecc);
    let x_orb = a * (c_e - e);
    let y_orb = a * (1.0 - e * e).sqrt() * s_e;

    let (s_om, c_om) = sin_cos_d(omega);
    let (s_nd, c_nd) = sin_cos_d(node);
    let (s_i, c_i) = sin_cos_d(inc);

    let x_ecl = (c_om * c_nd - s_om * s_nd * c_i) * x_orb + (-s_om * c_nd - c_om * s_nd * c_i) * y_orb;
    let y_ecl = (c_om * s_nd + s_om * c_nd * c_i) * x_orb + (-s_om * s_nd + c_om * c_nd * c_i) * y_orb;
    let z_ecl = (s_om * s_i) * x_orb + (c_om * s_i) * y_orb;
    [x_ecl, y_ecl, z_ecl]
}

fn vec3_len_d(v: [f64; 3]) -> f64 {
    (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt()
}

fn log10_f32(x: f32) -> f32 {
    ln(x.max(1e-12)) / LN_10
}

/// Geocentric J2000 equatorial unit direction and visual magnitude for Solar System bodies
/// matching `epoch::BODIES` ordering:
/// `0 = Moon, 1 = Mercury, 2 = Venus, 3 = Mars, 4 = Jupiter, 5 = Saturn, 6 = Uranus, 7 = Neptune`.
///
/// Uses JPL Standish (1992) J2000 Keplerian elements for Mercury–Neptune (accurate to `< 0.5°`
/// across 1950–2050) and truncated ELP-2000 for the Moon.
pub fn planet_equatorial(body_index: usize, jd: f64) -> (Vec3, f32) {
    if body_index == BODY_MOON {
        let (dir, phase) = moon_equatorial_and_phase(jd);
        let phase_deg = acos((phase * 2.0 - 1.0).clamp(-1.0, 1.0)) / DEG_F32;
        let p2 = phase_deg * phase_deg;
        let mag = -12.73 + 0.026 * phase_deg + 4.0e-9 * p2 * p2;
        return (dir, mag);
    }
    if body_index > BODY_NEPTUNE {
        return (Vec3::X, 99.0);
    }

    let jd = if jd.is_finite() { jd } else { OCT_21_2020_JD };
    let t = (jd - J2000_JD) / 36_525.0;
    let earth = heliocentric_ecliptic_au(&EARTH_ELEMENTS, t);
    let planet = heliocentric_ecliptic_au(&PLANET_ELEMENTS[body_index - 1], t);

    let geo_ecl = [planet[0] - earth[0], planet[1] - earth[1], planet[2] - earth[2]];
    let r = vec3_len_d(planet).max(1e-6);
    let delta = vec3_len_d(geo_ecl).max(1e-6);

    // Rotate geocentric J2000 ecliptic vector into J2000 equatorial coordinates.
    let (s_eps, c_eps) = sin_cos_d(OBLIQUITY_J2000_RAD);
    let eq_x = geo_ecl[0];
    let eq_y = geo_ecl[1] * c_eps - geo_ecl[2] * s_eps;
    let eq_z = geo_ecl[1] * s_eps + geo_ecl[2] * c_eps;
    let dir =
        Vec3::new((eq_x / delta) as f32, (eq_y / delta) as f32, (eq_z / delta) as f32).direction_or(Vec3::X);

    // Phase angle i (degrees): angle Sun-Planet-Earth.
    let cos_i = ((planet[0] * geo_ecl[0] + planet[1] * geo_ecl[1] + planet[2] * geo_ecl[2]) / (r * delta))
        .clamp(-1.0, 1.0);
    let i_deg = acos(cos_i as f32) / DEG_F32;
    let dist_term = 5.0 * log10_f32((r * delta) as f32);

    let mag = match body_index {
        BODY_MERCURY => {
            let i2 = i_deg * i_deg;
            -0.60 + dist_term + 0.0380 * i_deg - 0.000_273 * i2 + 2.0e-6 * i2 * i_deg
        }
        BODY_VENUS => {
            let i2 = i_deg * i_deg;
            -4.40 + dist_term + 0.0009 * i_deg + 0.000_239 * i2 - 6.5e-7 * i2 * i_deg
        }
        BODY_MARS => -1.52 + dist_term + 0.016 * i_deg,
        BODY_JUPITER => -9.40 + dist_term + 0.005 * i_deg,
        BODY_SATURN => {
            // Saturn's north rotational pole in J2000 (RA 40.589°, Dec 83.537°) for ring brightness.
            let saturn_pole = equatorial_dir(40.589, 83.537);
            let sin_b = dir.dot(saturn_pole).abs().clamp(0.0, 1.0);
            let ring_term = -2.60 * sin_b + 1.25 * sin_b * sin_b;
            -8.88 + dist_term + 0.044 * i_deg + ring_term
        }
        BODY_URANUS => -7.19 + dist_term + 0.0028 * i_deg,
        BODY_NEPTUNE => -6.87 + dist_term,
        _ => 99.0,
    };

    (dir, mag)
}

// ============================================================================
// Moon Phase Override & Sky Brightness Helper
// ============================================================================

/// Resolve Moon position, illuminated phase, and visibility for `mode` at Julian Date `jd` and site.
///
/// - `Natural`: true ephemeris Moon direction & phase.
/// - `NewMoon`: `0.0` illumination, `visible = false` (Bortle 4 dark sky, SQM ~21.1).
/// - `HalfMoon`: `0.5` illumination (First Quarter crater terminator); if the natural Moon is
///   low or set (`alt < 10°`), places a showcase Moon in the south-southwest (`az 210°, alt 32°`).
/// - `FullMoon`: `1.0` illumination; if the natural Moon is low or set (`alt < 10°`), places a
///   showcase Full Moon in the south-southeast (`az 145°, alt 36°`) to illuminate the yard & sky.
pub fn resolve_moon(mode: MoonMode, jd: f64, lat_deg: f32, lon_deg: f32) -> ResolvedMoon {
    let axes = equatorial_axes_for_jd(jd, lat_deg, lon_deg);
    let (nat_eq, nat_phase) = moon_equatorial_and_phase(jd);
    let nat_world = world_from_equatorial(axes, nat_eq).direction_or(Vec3::Y);
    let (nat_alt, _) = alt_az_deg(nat_world);

    match mode {
        MoonMode::Natural => ResolvedMoon {
            eq_dir: nat_eq,
            world_dir: nat_world,
            phase: nat_phase,
            altitude_deg: nat_alt,
            visible: nat_alt > -0.6,
        },
        MoonMode::NewMoon => ResolvedMoon {
            eq_dir: nat_eq,
            world_dir: nat_world,
            phase: 0.0,
            altitude_deg: nat_alt,
            visible: false,
        },
        MoonMode::HalfMoon => {
            if nat_alt >= 10.0 {
                ResolvedMoon {
                    eq_dir: nat_eq,
                    world_dir: nat_world,
                    phase: 0.5,
                    altitude_deg: nat_alt,
                    visible: true,
                }
            } else {
                let world_dir = world_from_alt_az(32.0, 210.0);
                let eq_dir = equatorial_from_world(axes, world_dir).direction_or(nat_eq);
                ResolvedMoon { eq_dir, world_dir, phase: 0.5, altitude_deg: 32.0, visible: true }
            }
        }
        MoonMode::FullMoon => {
            if nat_alt >= 10.0 {
                ResolvedMoon {
                    eq_dir: nat_eq,
                    world_dir: nat_world,
                    phase: 1.0,
                    altitude_deg: nat_alt,
                    visible: true,
                }
            } else {
                let world_dir = world_from_alt_az(36.0, 145.0);
                let eq_dir = equatorial_from_world(axes, world_dir).direction_or(nat_eq);
                ResolvedMoon { eq_dir, world_dir, phase: 1.0, altitude_deg: 36.0, visible: true }
            }
        }
    }
}

/// Krisciunas & Schaefer zenith sky brightness `(sqm, moonlight)` matching `sky.rs::night_light`,
/// accounting for `MoonMode` visibility (`moon_visible = false` yields Bortle 4 / SQM `~21.1`).
pub fn sky_sqm_and_moonlight(
    sun_alt_deg: f32,
    moon_alt_deg: f32,
    moon_phase: f32,
    moon_visible: bool,
    lamps: f32,
) -> (f32, f32) {
    let nanolamberts = |sqm: f32| 34.08 * exp(20.7233 - 0.92104 * sqm);
    let dusk_glow = {
        let s = -sun_alt_deg;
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
    };

    let (moon_glow, moonlight) = if !moon_visible || moon_phase <= 0.0 {
        (0.0, 0.0)
    } else {
        let phase = moon_phase.clamp(0.0, 1.0);
        let a = acos((phase * 2.0 - 1.0).clamp(-1.0, 1.0)) / DEG_F32;
        let a2 = a * a;
        let up = ((moon_alt_deg + 0.6) / 2.5).clamp(0.0, 1.0);
        let intensity = powf(10.0, -0.4 * (3.84 + 0.026 * a + 4e-9 * a2 * a2)) * up;
        let h = sin_cos(moon_alt_deg * DEG_F32).0.max(0.0);
        let air = 1.0 / (1.0 - 0.96 * (1.0 - h * h)).sqrt();
        let extinction = |x: f32| powf(10.0, -0.4 * 0.172 * x);
        let scatter =
            powf(10.0, 5.36) * (1.06 + h * h) + powf(10.0, 6.15 - (90.0 - moon_alt_deg).max(8.0) / 40.0);
        let glow = scatter * intensity * extinction(air) * (1.0 - extinction(1.0));
        let ml = intensity / powf(10.0, -0.4 * 3.84) * extinction(air - 1.0) * powf(h, 0.4);
        (glow, ml)
    };

    let total = 65.0 + 62.0 + moon_glow + dusk_glow.max(0.0) + lamps.max(0.0) * 420.0;
    let sqm = (20.7233 - ln(total / 34.08)) / 0.92104;
    (sqm, moonlight)
}

/// Compute the angular separation in degrees between two directions (numerically stable
/// down to sub-arcsecond angles via `atan2(|a × b|, a · b)`).
pub fn angular_sep_deg(a: Vec3, b: Vec3) -> f32 {
    let ua = a.direction_or(Vec3::X);
    let ub = b.direction_or(Vec3::X);
    atan2(ua.cross(ub).length(), ua.dot(ub)) / DEG_F32
}

/// Convenience helper: compute `(altitude_deg, azimuth_deg)` for a J2000 `(ra_deg, dec_deg)` target
/// at Julian Date `jd` from Boulder, CO (including atmospheric refraction).
pub fn target_alt_az_at_boulder(ra_deg: f32, dec_deg: f32, jd: f64) -> (f32, f32) {
    let axes = equatorial_axes_for_jd(jd, SITE_LAT_DEG, SITE_LON_DEG);
    let world = refract_world(world_from_equatorial(axes, equatorial_dir(ra_deg, dec_deg)), SITE_ELEV_M);
    alt_az_deg(world)
}

/// Convenience helper: compute `(altitude_deg, azimuth_deg)` for a Solar System body (`0..=7`)
/// at Julian Date `jd` from Boulder, CO (including atmospheric refraction).
pub fn body_alt_az_at_boulder(body_index: usize, jd: f64) -> (f32, f32) {
    let axes = equatorial_axes_for_jd(jd, SITE_LAT_DEG, SITE_LON_DEG);
    let (eq, _) = planet_equatorial(body_index, jd);
    let world = refract_world(world_from_equatorial(axes, eq), SITE_ELEV_M);
    alt_az_deg(world)
}
