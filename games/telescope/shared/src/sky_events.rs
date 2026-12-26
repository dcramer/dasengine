//! Deterministic living night sky phenomena and telescopic Easter eggs for the
//! Boulder observing night (`2020-10-21 20:15 MDT` / `2020-10-22 02:15 UTC`).
//!
//! Every sighting is a pure function of `elapsed: f64` (seconds from epoch) and
//! `sky: &SkyState`, using `das_math` and seeded `Random` streams so server and
//! browser compute identical sky trajectories with zero mutable state.

use crate::sky::{DEG, SkyState, angles, equatorial};
use das_math::{Random, Vec3, asin, atan2, sin, sin_cos};
use std::f32::consts::PI;

/// Real ISS orbital period in seconds (~92.7 minutes).
pub const ISS_ORBITAL_PERIOD_S: f64 = 5562.0;

/// Pass 1: Early-evening high WSW → ENE overhead pass (`20:19–20:24 MDT`).
pub const ISS_PASS_1_START_S: f64 = 240.0;
pub const ISS_PASS_1_PEAK_S: f64 = 390.0;
pub const ISS_PASS_1_END_S: f64 = 540.0;

/// Pass 2: High-power ISS Lunar Transit Easter egg (`20:57–21:02 MDT`),
/// engineered to cross directly across the Moon's apparent disc at `t = 2670 s`.
pub const ISS_PASS_2_START_S: f64 = 2520.0;
pub const ISS_PASS_2_PEAK_S: f64 = 2670.0;
pub const ISS_PASS_2_END_S: f64 = 2820.0;

/// Orionid meteor shower radiant near Orion's club (J2000 degrees, Oct 21–22 peak).
pub const ORIONID_RADIANT_RA_DEG: f32 = 95.0;
pub const ORIONID_RADIANT_DEC_DEG: f32 = 16.0;

/// Comet C/2020 M3 (ATLAS) J2000 coordinates at epoch (northern Lepus, below Orion)
/// plus its late-October 2020 daily motion in degrees/day.
const COMET_EPOCH_RA_DEG: f32 = 80.2;
const COMET_EPOCH_DEC_DEG: f32 = -13.8;
const COMET_DRA_DEG_PER_DAY: f32 = 0.22;
const COMET_DDEC_DEG_PER_DAY: f32 = 1.18;

const METEOR_SLOT_S: f64 = 32.0;
const METEOR_SEED: u64 = 0x0C72_1202_0001_A7E5;

const AIRCRAFT_CYCLE_S: f64 = 360.0;
const AIRCRAFT_ACTIVE_S: f64 = 260.0;

/// Live apparent state of the International Space Station during an evening pass.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct IssSighting {
    /// Unit direction on the sky dome in the yard frame (`+X` east, `+Y` up, `-Z` north).
    pub dir: Vec3,
    /// Unit tangent direction along orbital motion (orients the H-shaped solar wing silhouette).
    pub vel_dir: Vec3,
    /// Visual magnitude (`~ -3.2` when sunlit at peak, fading smoothly to `+6.0` in Earth's shadow).
    pub mag: f32,
    /// Apparent wingspan in arcseconds (`~45–63"` near high culmination, `>= 35"` in lunar transit).
    pub angular_size_arcsec: f32,
    /// `true` while the ISS crosses directly in front of the Moon's apparent disc.
    pub in_lunar_transit: bool,
    /// Fraction of sunlight illuminating the station (`1.0` fully sunlit → `0.0` in Earth's umbra).
    pub sunlit: f32,
}

/// Active meteor streak on the sky dome (Orionid shower or sporadic).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MeteorStreak {
    /// Leading point of the meteor on the sky dome (unit vector, farther from radiant than `tail`).
    pub head: Vec3,
    /// Trailing point of the luminous wake (unit vector).
    pub tail: Vec3,
    /// Linear RGB tint (warm white for normal meteors, `[O I]` green-white for bright bolides).
    pub color: Vec3,
    /// Peak apparent visual magnitude (bright bolides reach `-2.5`).
    pub mag: f32,
    /// Current opacity (`0.0..=1.0`), peaking rapidly then fading along the ionization trail.
    pub alpha: f32,
    /// Normalized lifetime progress (`0.0..=1.0`).
    pub age_frac: f32,
    /// `true` for Orionid shower meteors radiating from `orionid_radiant(sky)`.
    pub is_orionid: bool,
    /// `true` for bright green-white oxygen-line bolides with lingering trails.
    pub is_bolide: bool,
}

/// Steady sunlit low-Earth-orbit satellite crossing the evening sky.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SatelliteDot {
    /// Stable catalog slot index (`0..4`).
    pub id: u8,
    /// Real-world LEO satellite name.
    pub name: &'static str,
    /// Unit direction on the sky dome in the yard frame.
    pub dir: Vec3,
    /// Unit tangent direction along orbital motion.
    pub vel_dir: Vec3,
    /// Apparent visual magnitude (`+2.2` to `+4.5` when sunlit, dimming into shadow).
    pub mag: f32,
    /// Sunlight fraction (`0.0..=1.0`), fading smoothly into Earth's shadow above ~2.5 h past dusk.
    pub sunlit: f32,
    /// Steady angular velocity across the sky dome in degrees per second (`0.4..=0.9°/s`).
    pub angular_speed_deg_s: f32,
}

/// Distant high-altitude commercial jet cruising along the Front Range horizon (`alt 6°–14°`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AircraftLight {
    /// Unit direction on the sky dome in the yard frame.
    pub dir: Vec3,
    /// Unit tangent direction along flight path.
    pub vel_dir: Vec3,
    /// Apparent altitude above the horizon in degrees (`6.0..=14.0`).
    pub altitude_deg: f32,
    /// Alternating port-red / starboard-green wingtip navigation light RGB tint.
    pub nav_color: Vec3,
    /// White anti-collision wingtip strobe pulse intensity (`0.0..=1.0`).
    pub strobe_white: f32,
    /// Red belly/tail anti-collision beacon pulse intensity (`0.0..=1.0`).
    pub beacon_red: f32,
    /// Instantaneous apparent magnitude (brightening briefly on strobe flashes).
    pub mag: f32,
}

/// Live apparent state of Comet C/2020 M3 (ATLAS), visible in late October 2020 near Lepus/Orion.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CometSighting {
    /// Unit direction of the comet's coma in the yard frame.
    pub dir: Vec3,
    /// Unit tangent vector on the sky dome pointing strictly away from the Sun (anti-solar tail).
    pub tail_dir: Vec3,
    /// Apparent turquoise-green C₂ coma diameter in arcminutes.
    pub coma_arcmin: f32,
    /// Delicate dust/ion tail angular length in degrees.
    pub tail_deg: f32,
    /// Integrated apparent visual magnitude.
    pub mag: f32,
    /// Apparent altitude above the horizon in degrees (`> 0.0`).
    pub altitude_deg: f32,
    /// Linear RGB tint of the ghostly turquoise-green C₂ coma.
    pub color: Vec3,
}

/// Accurate angular separation (in radians) between two unit directions, stable for tiny angles.
pub fn angular_separation(a: Vec3, b: Vec3) -> f32 {
    let ua = a.direction_or(Vec3::Y);
    let ub = b.direction_or(Vec3::Y);
    2.0 * asin(((ua - ub).length() * 0.5).clamp(0.0, 1.0))
}

/// Unit yard-frame direction from `(alt_rad, az_rad)` where `az = 0` is North (`-Z`), `90°` is East (`+X`).
fn from_alt_az(alt_rad: f32, az_rad: f32) -> Vec3 {
    let (sa, ca) = sin_cos(alt_rad);
    let (sz, cz) = sin_cos(az_rad);
    Vec3::new(ca * sz, sa, -ca * cz)
}

fn rotate_axes(axes: [Vec3; 3], eq: Vec3) -> Vec3 {
    (axes[0] * eq.x + axes[1] * eq.y + axes[2] * eq.z).direction_or(Vec3::Y)
}

fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Time in seconds until the next scheduled ISS highlight, plus whether that event
/// is the high-power Lunar Transit (`true`, counting down to `ISS_PASS_2_PEAK_S`)
/// or the early-evening overhead pass (`false`, counting down to `ISS_PASS_1_START_S`).
pub fn next_pass_in_s(elapsed: f64) -> Option<(f64, bool)> {
    if !elapsed.is_finite() {
        return None;
    }
    if elapsed < ISS_PASS_1_START_S {
        Some((ISS_PASS_1_START_S - elapsed, false))
    } else if elapsed < ISS_PASS_2_PEAK_S {
        Some((ISS_PASS_2_PEAK_S - elapsed, true))
    } else {
        None
    }
}

/// Live Field Guide countdown / status phase for the two scheduled evening ISS passes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum IssCountdown {
    /// Before Pass 1 rises (`elapsed < 240 s`): seconds remaining until Pass 1 rise.
    BeforePass1(f64),
    /// During Pass 1 overhead (`240..=540 s`).
    Pass1Overhead,
    /// Between Pass 1 and Pass 2 rise (`540 < elapsed < 2520 s`): seconds until exact lunar transit (`2670 s`).
    BeforeLunarTransitRise(f64),
    /// Pass 2 has risen (`2520 <= elapsed < 2668.5 s`): seconds until exact lunar transit crossing (`2670 s`).
    LunarTransitApproaching(f64),
    /// Within `±1.5 s` of exact lunar disc crossing (`2668.5..=2671.5 s`).
    LunarTransitNow,
    /// After crossing the Moon until Pass 2 sets (`2671.5 < elapsed <= 2820 s`).
    LunarTransitDescending,
    /// No further scheduled ISS passes tonight (`elapsed > 2820 s` or non-finite).
    Done,
}

/// Exact ISS status and lunar-transit countdown phase at `elapsed` seconds from epoch.
///
/// For Pass 2, counts down strictly to `ISS_PASS_2_PEAK_S` (`2670 s`), keeping the countdown
/// live after the station rises at `2520 s` until the actual crossing across the lunar disc.
pub fn next_iss_countdown(elapsed: f64) -> IssCountdown {
    if !elapsed.is_finite() {
        return IssCountdown::Done;
    }
    if elapsed < ISS_PASS_1_START_S {
        IssCountdown::BeforePass1(ISS_PASS_1_START_S - elapsed)
    } else if elapsed <= ISS_PASS_1_END_S {
        IssCountdown::Pass1Overhead
    } else if elapsed < ISS_PASS_2_START_S {
        IssCountdown::BeforeLunarTransitRise(ISS_PASS_2_PEAK_S - elapsed)
    } else if (elapsed - ISS_PASS_2_PEAK_S).abs() <= 1.5 {
        IssCountdown::LunarTransitNow
    } else if elapsed < ISS_PASS_2_PEAK_S {
        IssCountdown::LunarTransitApproaching(ISS_PASS_2_PEAK_S - elapsed)
    } else if elapsed <= ISS_PASS_2_END_S {
        IssCountdown::LunarTransitDescending
    } else {
        IssCountdown::Done
    }
}

/// Evaluate the International Space Station during its two scheduled evening passes.
///
/// - **Pass 1 (`240..=540 s`)**: Bright WSW → ENE pass peaking at `58°` altitude (`mag -3.2`),
///   then gliding smoothly into Earth's umbra shadow in the eastern sky (`sunlit: 1.0 → 0.0`).
/// - **Pass 2 (`2520..=2820 s`)**: Descending WNW → SSE pass engineered to cross directly across
///   the Moon's apparent disc at `t = 2670 s` in ~`0.75 s` real time (`angular_size_arcsec >= 35"`).
pub fn iss_pass(elapsed: f64, sky: &SkyState) -> Option<IssSighting> {
    if !elapsed.is_finite() {
        return None;
    }

    if (ISS_PASS_1_START_S..=ISS_PASS_1_END_S).contains(&elapsed) {
        let half_span = (ISS_PASS_1_END_S - ISS_PASS_1_START_S) * 0.5;
        let u = ((elapsed - ISS_PASS_1_PEAK_S) / half_span) as f32;
        // Perspective-compressed pass angle: peaks at 58° alt in SSE, spans WSW → ENE cleanly.
        let alpha = atan2(4.2 * u, 1.0);
        let (sa, ca) = sin_cos(alpha);
        let peak_dir = from_alt_az(58.0 * DEG, 155.0 * DEG);
        let tangent = from_alt_az(0.0, 65.0 * DEG);
        let dir = (peak_dir * ca + tangent * sa).direction_or(peak_dir);
        let vel_dir = (tangent * ca - peak_dir * sa).direction_or(tangent);

        // Graceful entry into Earth's umbra shadow across the eastern half of the pass.
        let sunlit = 1.0 - smoothstep(440.0, 485.0, elapsed as f32);
        let sunlit_mag = -3.2 + 1.8 * (1.0 - ca);
        let mag = 6.0 + (sunlit_mag - 6.0) * sunlit;
        // ~58" at 58° culmination (63" zenith equivalent), tapering toward the low endpoints.
        let angular_size_arcsec = 58.0 * (0.48 + 0.52 * ca);
        let in_lunar_transit = angular_separation(dir, sky.moon) <= sky.radius(0);

        return Some(IssSighting { dir, vel_dir, mag, angular_size_arcsec, in_lunar_transit, sunlit });
    }

    if (ISS_PASS_2_START_S..=ISS_PASS_2_END_S).contains(&elapsed) {
        let half_span = (ISS_PASS_2_END_S - ISS_PASS_2_START_S) * 0.5;
        let u = ((elapsed - ISS_PASS_2_PEAK_S) / half_span) as f32;
        // k = 1.833 gives d(alpha)/dt = 0.70°/s at u = 0, crossing the 0.53° Moon in ~0.75 s.
        let alpha = atan2(1.833 * u, 1.0);
        let (sa, ca) = sin_cos(alpha);
        let moon = sky.moon.direction_or(from_alt_az(10.8 * DEG, 225.0 * DEG));
        // Descending prograde WNW → SW (Moon) → SSE tangent orthogonal to moon and vertical.
        let tangent = Vec3::Y.cross(moon).direction_or(Vec3::X);
        let dir = (moon * ca + tangent * sa).direction_or(moon);
        let vel_dir = (tangent * ca - moon * sa).direction_or(tangent);

        // Sunlit on approach and across the Moon, then fading into Earth's shadow toward SSE.
        let sunlit = 1.0 - smoothstep(2730.0, 2785.0, elapsed as f32);
        let sunlit_mag = -2.1 + 1.5 * (1.0 - ca);
        let mag = 6.0 + (sunlit_mag - 6.0) * sunlit;
        // ~44" across the lunar disc (clearly resolves the H-shaped solar wings in 9 mm / Barlow).
        let angular_size_arcsec = 44.0 * (0.55 + 0.45 * ca);
        let in_lunar_transit = angular_separation(dir, sky.moon) <= sky.radius(0);

        return Some(IssSighting { dir, vel_dir, mag, angular_size_arcsec, in_lunar_transit, sunlit });
    }

    None
}

/// Live yard-frame unit direction of the Orionid meteor shower radiant (`RA 95.0°, Dec +16.0°`).
pub fn orionid_radiant(sky: &SkyState) -> Vec3 {
    rotate_axes(sky.axes, equatorial(ORIONID_RADIANT_RA_DEG * DEG, ORIONID_RADIANT_DEC_DEG * DEG))
}

/// Evaluate all currently glowing Orionid shower and sporadic meteor streaks at `elapsed`.
pub fn active_meteors(elapsed: f64, sky: &SkyState) -> Vec<MeteorStreak> {
    if !elapsed.is_finite() {
        return Vec::new();
    }
    let radiant = orionid_radiant(sky);
    // Upward-aligned orthonormal basis around the Orionid radiant.
    let rad_up = Vec3::Y.along_plane(radiant).direction_or(Vec3::X);
    let rad_side = radiant.cross(rad_up).direction_or(Vec3::Z);
    // Activity increases as Orion rises above the eastern horizon (~1 every 25–45 s).
    let orion_rise = ((radiant.y + 0.12) / 0.65).clamp(0.0, 1.0);
    let spawn_prob = 0.72 + 0.20 * orion_rise;

    let base_slot = (elapsed / METEOR_SLOT_S).floor() as i64;
    let mut streaks = Vec::new();

    for slot in (base_slot - 1)..=(base_slot + 1) {
        let mut rng = Random::for_each_of(METEOR_SEED, slot as u64, 0x4F52_494F);
        if rng.unit() > spawn_prob {
            continue;
        }
        let t_start = (slot as f64) * METEOR_SLOT_S + f64::from(rng.between(1.5, 29.5));
        let is_bolide = rng.chance(0.16);
        let is_orionid = is_bolide || rng.chance(0.82);
        let duration_s = if is_bolide { rng.between(0.90, 1.40) } else { rng.between(0.55, 0.95) };
        let dt = elapsed - t_start;
        if dt < 0.0 || dt > f64::from(duration_s) {
            continue;
        }

        let age_frac = (dt as f32 / duration_s).clamp(0.0, 1.0);
        let (head, tail) = if is_orionid {
            orionid_streak_endpoints(radiant, rad_up, rad_side, is_bolide, age_frac, &mut rng)
        } else {
            sporadic_streak_endpoints(age_frac, &mut rng)
        };

        let mag = if is_bolide { rng.between(-2.8, -2.0) } else { rng.between(0.4, 3.0) };
        let color = if is_bolide {
            // Classic [O I] 557.7 nm green-white oxygen emission line of fast 66 km/s Orionids.
            Vec3::new(0.72, 1.0, 0.84)
        } else if is_orionid {
            Vec3::new(0.90, 0.97, 1.0)
        } else {
            Vec3::new(1.0, 0.94, 0.84)
        };
        let fade_in = smoothstep(0.0, 0.10, age_frac);
        let fade_out = (1.0 - age_frac) * (1.0 - age_frac);
        let alpha = (fade_in * fade_out * 1.25).clamp(0.0, 1.0);

        streaks.push(MeteorStreak { head, tail, color, mag, alpha, age_frac, is_orionid, is_bolide });
    }

    streaks
}

fn orionid_streak_endpoints(
    radiant: Vec3,
    rad_up: Vec3,
    rad_side: Vec3,
    is_bolide: bool,
    age_frac: f32,
    rng: &mut Random,
) -> (Vec3, Vec3) {
    // Pick a great-circle ray from the radiant with positive upward amplitude so both
    // pre-rise Earth-grazers and high-elevation shower meteors remain cleanly above horizon.
    let phi_lim = if radiant.y >= 0.40 { 1.25 } else { 0.92 };
    let phi = rng.between(-phi_lim, phi_lim);
    let (sp, cp) = sin_cos(phi);
    let ray_u = (rad_up * cp + rad_side * sp).direction_or(rad_up);

    // Along C(psi) = radiant * cos(psi) + ray_u * sin(psi), altitude peaks at psi_peak.
    let psi_peak = atan2(ray_u.y.max(0.01), radiant.y);
    let center = psi_peak.clamp(24.0 * DEG, 126.0 * DEG);
    let total_arc = if is_bolide { rng.between(14.0, 22.0) * DEG } else { rng.between(7.0, 14.0) * DEG };
    let psi_start = (center + rng.between(-26.0, 6.0) * DEG).clamp(14.0 * DEG, 132.0 * DEG - total_arc);

    let head_frac = (age_frac / 0.62).min(1.0);
    let tail_frac = ((age_frac - 0.14) / 0.86).clamp(0.0, 0.86);
    let psi_tail = psi_start + total_arc * tail_frac;
    let psi_head = (psi_start + total_arc * head_frac).max(psi_tail + 0.012);

    let (sh, ch) = sin_cos(psi_head);
    let (st, ct) = sin_cos(psi_tail);
    let head = (radiant * ch + ray_u * sh).direction_or(Vec3::Y);
    let tail = (radiant * ct + ray_u * st).direction_or(Vec3::Y);
    (head, tail)
}

fn sporadic_streak_endpoints(age_frac: f32, rng: &mut Random) -> (Vec3, Vec3) {
    let start_alt = rng.between(22.0, 74.0) * DEG;
    let start_az = rng.between(0.0, 360.0) * DEG;
    let origin = from_alt_az(start_alt, start_az);
    let east = Vec3::Y.cross(origin).direction_or(Vec3::X);
    let north = origin.cross(east).direction_or(Vec3::Z);
    let heading = rng.between(0.0, 360.0) * DEG;
    let (sh, ch) = sin_cos(heading);
    let tangent = (east * ch + north * sh).direction_or(east);

    let total_arc = rng.between(6.0, 12.0) * DEG;
    let head_arc = total_arc * (age_frac / 0.65).min(1.0);
    let tail_arc = total_arc * ((age_frac - 0.15) / 0.85).clamp(0.0, 0.85);
    let head_arc = head_arc.max(tail_arc + 0.012);

    let (sha, cha) = sin_cos(head_arc);
    let (sta, cta) = sin_cos(tail_arc);
    let head = (origin * cha + tangent * sha).direction_or(origin);
    let tail = (origin * cta + tangent * sta).direction_or(origin);
    (head, tail)
}

struct SatOrbit {
    id: u8,
    name: &'static str,
    peak_alt_deg: f32,
    peak_az_deg: f32,
    /// Tangent azimuth at culmination (must be `peak_az_deg ± 90°` for orthogonality).
    travel_az_deg: f32,
    /// Half-arc visible above horizon (degrees).
    half_arc_deg: f32,
    /// Steady angular velocity in degrees per second (`0.4..=0.9°/s`).
    speed_deg_s: f32,
    /// Visual magnitude when sunlit at culmination (`+2.2..=+4.2`).
    base_mag: f32,
    /// Repeat period of passes in seconds.
    cycle_s: f64,
    /// Phase offset at epoch in seconds so several satellites glide at `t = 0`.
    phase_s: f64,
}

const LEO_SATELLITES: [SatOrbit; 4] = [
    SatOrbit {
        id: 0,
        name: "NOAA-19",
        peak_alt_deg: 70.0,
        peak_az_deg: 270.0,
        travel_az_deg: 180.0, // Polar N → S
        half_arc_deg: 72.0,
        speed_deg_s: 0.64,
        base_mag: 2.5,
        cycle_s: 360.0,
        phase_s: 110.0,
    },
    SatOrbit {
        id: 1,
        name: "MetOp-B",
        peak_alt_deg: 62.0,
        peak_az_deg: 95.0,
        travel_az_deg: 5.0, // Polar S → N
        half_arc_deg: 68.0,
        speed_deg_s: 0.56,
        base_mag: 3.1,
        cycle_s: 410.0,
        phase_s: 90.0,
    },
    SatOrbit {
        id: 2,
        name: "Ajisai",
        peak_alt_deg: 54.0,
        peak_az_deg: 148.0,
        travel_az_deg: 58.0, // Inclined SW → NE
        half_arc_deg: 64.0,
        speed_deg_s: 0.48,
        base_mag: 2.2,
        cycle_s: 450.0,
        phase_s: 210.0,
    },
    SatOrbit {
        id: 3,
        name: "Envisat",
        peak_alt_deg: 46.0,
        peak_az_deg: 205.0,
        travel_az_deg: 115.0, // Inclined WNW → ESE
        half_arc_deg: 60.0,
        speed_deg_s: 0.82,
        base_mag: 3.9,
        cycle_s: 330.0,
        phase_s: 55.0,
    },
];

/// Evaluate the 4 deterministic polar/inclined LEO satellites currently sunlit above the horizon.
///
/// Satellites glide at steady `0.4–0.9°/s` with zero flicker and smoothly fade into Earth's
/// shadow once the Sun sinks deep below the horizon (> ~2.5 hours past dusk).
pub fn active_satellites(elapsed: f64, sky: &SkyState) -> Vec<SatelliteDot> {
    if !elapsed.is_finite() {
        return Vec::new();
    }
    // Sun altitude in degrees: ~ -24° at epoch (20:15 MDT), ~ -43° at 22:15 MDT (~2.5 h past dusk),
    // ~ -58° at midnight. High LEO satellites fade into Earth's shadow between -38° and -50°.
    let sun_alt_deg = angles(sky.sun).1 / DEG;
    let shadow_sunlit = smoothstep(-50.0, -38.0, sun_alt_deg);
    if shadow_sunlit <= 0.01 {
        return Vec::new();
    }

    let mut dots = Vec::with_capacity(LEO_SATELLITES.len());
    for sat in &LEO_SATELLITES {
        let pass_duration_s = f64::from(2.0 * sat.half_arc_deg / sat.speed_deg_s);
        let cycle_t = (elapsed + sat.phase_s).rem_euclid(sat.cycle_s);
        if cycle_t > pass_duration_s {
            continue;
        }
        let alpha_deg = -sat.half_arc_deg + (cycle_t as f32) * sat.speed_deg_s;
        let alpha = alpha_deg * DEG;
        let (sa, ca) = sin_cos(alpha);
        let peak_dir = from_alt_az(sat.peak_alt_deg * DEG, sat.peak_az_deg * DEG);
        let tangent = from_alt_az(0.0, sat.travel_az_deg * DEG);
        let dir = (peak_dir * ca + tangent * sa).direction_or(peak_dir);
        if dir.y <= 0.05 {
            continue;
        }
        let vel_dir = (tangent * ca - peak_dir * sa).direction_or(tangent);

        // Mild slant-range dimming near endpoints keeps sunlit mag strictly in +2.2..+4.5.
        let horizon_dim = 0.45 * (1.0 - ca);
        let sunlit_mag = (sat.base_mag + horizon_dim).clamp(2.2, 4.5);
        // Smoothly dim toward invisibility as Earth's shadow overtakes the orbit.
        let mag = sunlit_mag + 3.0 * (1.0 - shadow_sunlit);

        dots.push(SatelliteDot {
            id: sat.id,
            name: sat.name,
            dir,
            vel_dir,
            mag,
            sunlit: shadow_sunlit,
            angular_speed_deg_s: sat.speed_deg_s,
        });
    }

    dots
}

/// Evaluate a subtle high-altitude distant jet cruising along the eastern/southern horizon
/// (`alt 6°–14°`) with realistic alternating red/green wingtip nav lights and white strobe.
pub fn active_aircraft(elapsed: f64) -> Option<AircraftLight> {
    if !elapsed.is_finite() {
        return None;
    }
    let cycle_idx = (elapsed / AIRCRAFT_CYCLE_S).floor() as i64;
    let cycle_t = elapsed.rem_euclid(AIRCRAFT_CYCLE_S);
    if cycle_t > AIRCRAFT_ACTIVE_S {
        return None;
    }

    // Alternate between two distant Front Range corridors (SE and ENE) each cycle.
    let progress = (cycle_t / AIRCRAFT_ACTIVE_S) as f32;
    let eastbound = (cycle_idx & 1) == 0;
    let (az_start, az_end, alt_min, alt_max) =
        if eastbound { (118.0_f32, 168.0_f32, 7.2_f32, 12.6_f32) } else { (108.0, 58.0, 6.8, 11.4) };

    // Smooth arch across the distant horizon strictly inside 6°–14° altitude.
    let arch = sin(progress * PI);
    let altitude_deg = (alt_min + (alt_max - alt_min) * arch).clamp(6.0, 14.0);
    let az_deg = az_start + (az_end - az_start) * progress;
    let dir = from_alt_az(altitude_deg * DEG, az_deg * DEG);

    let p0 = (progress - 0.0025).max(0.0);
    let p1 = (progress + 0.0025).min(1.0);
    let alt0 = (alt_min + (alt_max - alt_min) * sin(p0 * PI)).clamp(6.0, 14.0);
    let alt1 = (alt_min + (alt_max - alt_min) * sin(p1 * PI)).clamp(6.0, 14.0);
    let dir0 = from_alt_az(alt0 * DEG, az_start + (az_end - az_start) * p0);
    let dir1 = from_alt_az(alt1 * DEG, az_start + (az_end - az_start) * p1);
    let vel_dir = (dir1 - dir0).along_plane(dir).direction_or(Vec3::X);

    // Realistic aviation pulse cadence: 1.0 Hz crisp white wingtip strobe + 0.8 Hz red beacon.
    let strobe_phase = (elapsed.rem_euclid(1.0)) as f32;
    let strobe_white = if strobe_phase < 0.07 {
        1.0 - smoothstep(0.03, 0.07, strobe_phase)
    } else if (0.14..0.20).contains(&strobe_phase) {
        0.75 * (1.0 - smoothstep(0.16, 0.20, strobe_phase))
    } else {
        0.0
    };

    let beacon_phase = ((elapsed + 0.45).rem_euclid(1.25)) as f32;
    let beacon_red = if beacon_phase < 0.14 { sin((beacon_phase / 0.14) * PI) } else { 0.0 };

    // Wingtip nav color subtly shifts red (port) vs green (starboard) across heading & aspect.
    let wingtip_blend = 0.5 + 0.5 * sin((elapsed as f32) * 0.7 + if eastbound { 0.0 } else { PI });
    let red_wing = Vec3::new(1.0, 0.16, 0.10);
    let green_wing = Vec3::new(0.16, 1.0, 0.36);
    let nav_color = red_wing.blend(green_wing, wingtip_blend);

    // Subtle faint distant jet: mag ~ +3.4 baseline, flashing up to ~ +1.6 on the white strobe.
    let mag = 3.4 - 1.8 * strobe_white - 0.6 * beacon_red;

    Some(AircraftLight { dir, vel_dir, altitude_deg, nav_color, strobe_white, beacon_red, mag })
}

/// Evaluate Comet C/2020 M3 (ATLAS), a historically real late-October 2020 binocular and
/// telescopic comet gliding northward from Lepus into Orion.
///
/// Returns `None` while the comet is below the horizon (`altitude_deg <= 0.0`).
pub fn comet_state(elapsed: f64, sky: &SkyState) -> Option<CometSighting> {
    if !elapsed.is_finite() {
        return None;
    }
    let days = (elapsed / 86400.0) as f32;
    let ra_rad = (COMET_EPOCH_RA_DEG + COMET_DRA_DEG_PER_DAY * days) * DEG;
    let dec_rad = (COMET_EPOCH_DEC_DEG + COMET_DDEC_DEG_PER_DAY * days) * DEG;
    let dir = sky.to_world(equatorial(ra_rad, dec_rad));
    let altitude_deg = angles(dir).1 / DEG;
    if altitude_deg <= 0.0 {
        return None;
    }

    // Comet dust/ion tail points strictly anti-solar on the sky dome tangent plane.
    let tail_dir = (-sky.sun).along_plane(dir).direction_or(Vec3::Y);

    Some(CometSighting {
        dir,
        tail_dir,
        coma_arcmin: 8.5,
        tail_deg: 0.65,
        mag: 8.2,
        altitude_deg,
        color: Vec3::new(0.42, 0.96, 0.78),
    })
}
