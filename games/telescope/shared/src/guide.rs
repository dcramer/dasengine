//! 36-target Boulder observing Field Guide, sky geometry helpers, and auto-logbook.

use crate::sky::{DEG, Optic, SkyState, angles, equatorial};
use das_math::{Vec3, cos};

/// Epoch local time in Boulder, Colorado: 2020-10-21 20:15 MDT (`2020-10-22 02:15 UTC`).
pub const EPOCH_MINUTE_MDT: i64 = 20 * 60 + 15;
const MINUTES_PER_DAY: i64 = 24 * 60;

/// Maximum optical defocus blur (arcseconds) allowed for auto-logging a target.
pub const MAX_LOG_DEFOCUS_ARCSEC: f32 = 12.0;

/// Minimum altitude above the horizon (degrees) required for auto-logging a target.
pub const MIN_LOG_ALT_DEG: f32 = 5.0;

/// Categories for objects in the Field Guide.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TargetKind {
    Moon,
    Planet,
    Galaxy,
    Nebula,
    Globular,
    OpenCluster,
    PlanetaryNebula,
    DoubleStar,
}

impl TargetKind {
    /// Human-readable category label for Field Guide headings and summaries.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Moon => "Moon",
            Self::Planet => "Planet",
            Self::Galaxy => "Galaxy",
            Self::Nebula => "Nebula",
            Self::Globular => "Globular cluster",
            Self::OpenCluster => "Open cluster",
            Self::PlanetaryNebula => "Planetary nebula",
            Self::DoubleStar => "Double star",
        }
    }
}

/// Static catalog entry for one Field Guide target.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TargetSpec {
    pub id: &'static str,
    pub name: &'static str,
    pub subtitle: &'static str,
    pub kind: TargetKind,
    /// J2000 right ascension in degrees (`0.0` for solar-system bodies).
    pub ra_deg: f32,
    /// J2000 declination in degrees (`0.0` for solar-system bodies).
    pub dec_deg: f32,
    /// Index into `SkyState::body(idx)` for Moon/planets (`0 = Moon, 3 = Mars, 4 = Jupiter, 5 = Saturn`).
    pub body_index: Option<usize>,
    /// Angular acceptance cone radius (degrees) for auto-logging.
    pub radius_deg: f32,
    /// Recommended magnification range for the Borealis Big Tub 8″ Dobsonian (`TeleVew 32 mm = 37.5×`, `TeleVew 9 mm = 133×`).
    pub best_power: &'static str,
    /// Evocative one-sentence astronomer's eyepiece description.
    pub see: &'static str,
}

const fn body(
    id: &'static str,
    subtitle: &'static str,
    kind: TargetKind,
    body_index: usize,
    radius_deg: f32,
    best_power: &'static str,
    see: &'static str,
) -> TargetSpec {
    TargetSpec {
        id,
        name: id,
        subtitle,
        kind,
        ra_deg: 0.0,
        dec_deg: 0.0,
        body_index: Some(body_index),
        radius_deg,
        best_power,
        see,
    }
}

const fn dso(
    info: (&'static str, &'static str, &'static str, TargetKind),
    coords: (f32, f32, f32),
    best_power: &'static str,
    see: &'static str,
) -> TargetSpec {
    TargetSpec {
        id: info.0,
        name: info.1,
        subtitle: info.2,
        kind: info.3,
        ra_deg: coords.0,
        dec_deg: coords.1,
        body_index: None,
        radius_deg: coords.2,
        best_power,
        see,
    }
}

/// 36 curated real celestial targets visible from Boulder (40°N) across autumn and winter nights.
/// Coordinates match the J2000 Messier, NGC, and double-star atlas.
#[rustfmt::skip]
pub const TARGETS: [TargetSpec; 36] = [
    // Solar System (4)
    body("Moon", "Earth's moon", TargetKind::Moon, 0, 0.45, "37.5×–133×",
        "Trace the shadow line across crater walls and dark lava seas where relief stands tallest."),
    body("Jupiter", "Gas giant", TargetKind::Planet, 4, 0.25, "133×",
        "Bright cloud bands and four Galilean moons strung along its equator."),
    body("Saturn", "Ringed planet", TargetKind::Planet, 5, 0.25, "133×",
        "Crisp tilted rings casting a hairline shadow, with golden Titan glowing nearby."),
    body("Mars", "Red planet", TargetKind::Planet, 3, 0.25, "133×",
        "A rust-orange disc showing dusky albedo markings and a pale polar cap in steady air."),

    // Galaxies (8)
    dso(("M31", "Andromeda Galaxy", "M31 · Andromeda", TargetKind::Galaxy), (10.6751, 41.2667, 0.85), "37.5×",
        "A vast silver-white spindle with a bright core and companion M32 tucked alongside."),
    dso(("M33", "Triangulum Galaxy", "M33 · Triangulum", TargetKind::Galaxy), (23.4750, 30.6500, 0.55), "37.5×",
        "A broad, ghostly face-on glow that rewards dark-adapted eyes once every yard light is out."),
    dso(("M51", "Whirlpool Galaxy", "M51 · Canes Venatici", TargetKind::Galaxy), (202.4749, 47.2000, 0.30), "37.5×–133×",
        "Two soft luminous knots nearly touching, hinting at curved spiral arms in a dark sky."),
    dso(("M81", "Bode's Galaxy", "M81 · Ursa Major", TargetKind::Galaxy), (148.8996, 69.0667, 0.35), "37.5×–133×",
        "A smooth, bright oval halo anchored by a condensed core sharing the wide field with M82."),
    dso(("M82", "Cigar Galaxy", "M82 · Ursa Major", TargetKind::Galaxy), (148.968, 69.68, 0.30), "133×",
        "A slender edge-on sliver of mottled light bisected by a dark dust notch."),
    dso(("M101", "Pinwheel Galaxy", "M101 · Ursa Major", TargetKind::Galaxy), (210.8023, 54.3489, 0.40), "37.5×",
        "A wide, low-surface-brightness mist that emerges slowly with averted vision."),
    dso(("M104", "Sombrero Galaxy", "M104 · Virgo", TargetKind::Galaxy), (190.0000, -11.6167, 0.28), "133×",
        "A sharp needle of starlight sliced lengthwise by a dark equatorial dust lane."),
    dso(("NGC253", "Sculptor Galaxy", "NGC 253 · Sculptor", TargetKind::Galaxy), (11.8880, -25.2882, 0.40), "37.5×–133×",
        "A long, silvery edge-on streak swimming low above the southern horizon."),

    // Nebulae (7)
    dso(("M42", "Orion Nebula", "M42 · Orion", TargetKind::Nebula), (83.8186, -5.3897, 0.55), "37.5×–133×",
        "Sweeping pale-green wings of glowing gas wrapped around the tight Trapezium quartet."),
    dso(("M1", "Crab Nebula", "M1 · Taurus", TargetKind::Nebula), (83.6250, 22.0167, 0.25), "133×",
        "A subtle, ragged oval cloud marking the expanding remnant of the 1054 supernova."),
    dso(("M8", "Lagoon Nebula", "M8 · Sagittarius", TargetKind::Nebula), (270.95, -24.3833, 0.55), "37.5×",
        "A rich glowing cloud parted by a dark dust channel beside a sparkling open star cluster."),
    dso(("M17", "Omega Nebula", "M17 · Sagittarius", TargetKind::Nebula), (275.2, -16.1833, 0.40), "37.5×–133×",
        "A bright luminous bar with a graceful hooked neck floating like a swan on dark water."),
    dso(("M20", "Trifid Nebula", "M20 · Sagittarius", TargetKind::Nebula), (270.6755, -22.9719, 0.35), "37.5×–133×",
        "Soft misty lobes quartered by faint dark lanes cradling a crisp central multiple star."),
    dso(("NGC7000", "North America Nebula", "NGC 7000 · Cygnus", TargetKind::Nebula), (314.8214, 44.5288, 0.85), "37.5×",
        "A vast faint shelf of glowing hydrogen curving around the dark bay east of Deneb."),
    dso(("NGC6960", "Veil Nebula", "NGC 6960/6992 · Cygnus", TargetKind::Nebula), (311.4924, 30.5951, 0.65), "37.5×",
        "Delicate, ghostly filaments of ancient supernova shockwave drifting past bright 52 Cygni."),

    // Planetary Nebulae (3)
    dso(("M57", "Ring Nebula", "M57 · Lyra", TargetKind::PlanetaryNebula), (283.3999, 33.0333, 0.25), "133×",
        "A crisp tiny smoke ring suspended cleanly between two Lyra stars."),
    dso(("M27", "Dumbbell Nebula", "M27 · Vulpecula", TargetKind::PlanetaryNebula), (299.8999, 22.7167, 0.28), "37.5×–133×",
        "A bright apple-core silhouette of glowing gas floating against a rich Milky Way backdrop."),
    dso(("NGC7662", "Blue Snowball", "NGC 7662 · Andromeda", TargetKind::PlanetaryNebula), (351.475, 42.535, 0.25), "133×",
        "A vivid, compact turquoise disc that refuses to sharpen to a pinpoint at high power."),

    // Globular Clusters (5)
    dso(("M13", "Great Hercules Cluster", "M13 · Hercules", TargetKind::Globular), (250.425, 36.4667, 0.30), "133×",
        "A dazzling sphere of hundreds of thousands of stars resolving into sparkling chains at the rim."),
    dso(("M15", "Pegasus Cluster", "M15 · Pegasus", TargetKind::Globular), (322.5, 12.1667, 0.28), "133×",
        "An intensely bright, starlike core wrapped in a frosty halo of pinpoint outer stars."),
    dso(("M2", "M2", "Aquarius Globular", TargetKind::Globular), (323.3625, -0.8233, 0.28), "133×",
        "A smooth, symmetrical ball of ancient stars with a dense glowing center and grainy edge."),
    dso(("M22", "M22", "Sagittarius Cluster", TargetKind::Globular), (279.1001, -23.9000, 0.32), "37.5×–133×",
        "A sprawling, richly resolved cluster of bright stars sitting low above the southern skyline."),
    dso(("M92", "M92", "Hercules Globular", TargetKind::Globular), (259.2803, 43.1365, 0.28), "133×",
        "A compact, fiercely concentrated golden-white core bursting with fine stellar dust."),

    // Open Clusters (5)
    dso(("M45", "Pleiades", "M45 · Taurus", TargetKind::OpenCluster), (56.7500, 24.1167, 0.85), "37.5×",
        "Seven brilliant blue-white sisters and dozens of diamond companions spilling across the field."),
    dso(("NGC869", "Double Cluster", "NGC 869/884 · Perseus", TargetKind::OpenCluster), (35.1500, 57.1400, 0.65), "37.5×",
        "Twin jewel boxes of hot blue stars dusted with warm ruby supergiants side by side."),
    dso(("M35", "M35", "Gemini Open Cluster", TargetKind::OpenCluster), (92.2249, 24.3333, 0.40), "37.5×",
        "A generous spray of curved star chains filling the low-power eyepiece evenly."),
    dso(("M37", "M37", "Auriga Open Cluster", TargetKind::OpenCluster), (88.0765, 32.5530, 0.35), "37.5×–133×",
        "A shimmering carpet of fine pinpoint stars centered around a single warm orange beacon."),
    dso(("M11", "Wild Duck Cluster", "M11 · Scutum", TargetKind::OpenCluster), (282.775, -6.2667, 0.30), "37.5×–133×",
        "A dense wedge of hundreds of uniform stars led by one bright star at its apex."),

    // Double & Notable Stars (4)
    dso(("Polaris", "Polaris", "North Star · α UMi", TargetKind::DoubleStar), (37.9546, 89.2641, 0.25), "133×",
        "Steady at true north all night, revealing a faint pale-blue companion tucked beside the bright primary."),
    dso(("Albireo", "Albireo", "β Cygni · gold & blue pair", TargetKind::DoubleStar), (292.6803, 27.9597, 0.25), "37.5×–133×",
        "A textbook double star pairing a warm amber-gold jewel cleanly beside a sapphire companion."),
    dso(("Mizar", "Mizar & Alcor", "ζ Ursae Majoris", TargetKind::DoubleStar), (200.9814, 54.9254, 0.30), "37.5×–133×",
        "The naked-eye Big Dipper pair splits further into two crisp white suns beside distant Alcor."),
    dso(("Almach", "Almach", "γ Andromedae", TargetKind::DoubleStar), (30.9748, 42.3297, 0.25), "133×",
        "A rich golden primary paired tightly with a smaller, striking turquoise-blue companion."),
];

const COMPASS_FULL: [&str; 16] = [
    "north",
    "north-northeast",
    "northeast",
    "east-northeast",
    "east",
    "east-southeast",
    "southeast",
    "south-southeast",
    "south",
    "south-southwest",
    "southwest",
    "west-southwest",
    "west",
    "west-northwest",
    "northwest",
    "north-northwest",
];

const COMPASS_SHORT: [&str; 16] =
    ["N", "NNE", "NE", "ENE", "E", "ESE", "SE", "SSE", "S", "SSW", "SW", "WSW", "W", "WNW", "NW", "NNW"];

fn compass_index(az_deg: f32) -> usize {
    let norm = if az_deg.is_finite() { az_deg.rem_euclid(360.0) } else { 0.0 };
    (((norm + 11.25) / 22.5).floor() as usize) % 16
}

/// Look up a target index and specification by its catalog ID (e.g., `"Saturn"`, `"M31"`).
pub fn find_target(id: &str) -> Option<(usize, &'static TargetSpec)> {
    TARGETS.iter().enumerate().find(|(_, spec)| spec.id == id)
}

/// Live apparent world unit direction vector for a target at `sky`'s instant.
pub fn target_direction(target: &TargetSpec, sky: &SkyState) -> Vec3 {
    if let Some(body) = target.body_index {
        sky.body(body).0
    } else {
        sky.to_world(equatorial(target.ra_deg * DEG, target.dec_deg * DEG))
    }
}

/// Convert a world direction vector (`+X` east, `+Y` up, `-Z` north) into
/// `(altitude_deg, azimuth_deg)` where `0° = North`, `90° = East`, `180° = South`, `270° = West`.
pub fn alt_az_deg(dir: Vec3) -> (f32, f32) {
    let unit = dir.direction_or(Vec3::new(0.0, 0.0, -1.0));
    let (az_rad, alt_rad) = angles(unit);
    let az_deg = (az_rad / DEG).rem_euclid(360.0);
    let alt_deg = alt_rad / DEG;
    (alt_deg, if az_deg >= 360.0 { 0.0 } else { az_deg })
}

/// 16-point lowercase compass rose name for an azimuth in degrees.
pub fn compass_text(az_deg: f32) -> &'static str {
    COMPASS_FULL[compass_index(az_deg)]
}

/// 16-point abbreviated compass bearing (`"N"`, `"SSW"`, ...) for an azimuth in degrees.
pub fn compass_abbrev(az_deg: f32) -> &'static str {
    COMPASS_SHORT[compass_index(az_deg)]
}

/// Concise sky-location label, e.g. `"38° up · east-southeast"` or `"below horizon"`.
pub fn where_text(az_deg: f32, alt_deg: f32) -> String {
    if !alt_deg.is_finite() || alt_deg <= 0.0 {
        "below horizon".to_string()
    } else {
        let rounded = alt_deg.round().clamp(0.0, 90.0) as i32;
        format!("{rounded}° up · {}", compass_text(az_deg))
    }
}

/// Returns true for optics that qualify for auto-logging (`8×50`, `32 mm`, or `9 mm`).
pub const fn is_magnified_optic(optic: Optic) -> bool {
    !matches!(optic, Optic::Eye | Optic::RedDot)
}

/// Check whether an aimed, magnified, reasonably focused view (`defocus_arcsec <= 12.0`)
/// centers an unlogged target above `5°` altitude within its acceptance cone.
/// If so, sets its bit in `logged_mask` and returns `Some(target_index)`.
pub fn check_logged(
    aim_dir: Vec3,
    defocus_arcsec: f32,
    sky: &SkyState,
    logged_mask: &mut u64,
) -> Option<usize> {
    if !defocus_arcsec.is_finite() || defocus_arcsec.abs() > MAX_LOG_DEFOCUS_ARCSEC {
        return None;
    }
    let aim = aim_dir.direction()?;

    let mut best: Option<(usize, f32)> = None;
    for (idx, target) in TARGETS.iter().enumerate() {
        if (*logged_mask & (1u64 << idx)) != 0 {
            continue;
        }
        let dir = target_direction(target, sky);
        let (alt_deg, _) = alt_az_deg(dir);
        if alt_deg <= MIN_LOG_ALT_DEG {
            continue;
        }
        let dot = aim.dot(dir);
        let min_dot = cos(target.radius_deg * DEG);
        if dot >= min_dot && best.is_none_or(|(_, best_dot)| dot > best_dot) {
            best = Some((idx, dot));
        }
    }

    let (idx, _) = best?;
    *logged_mask |= 1u64 << idx;
    Some(idx)
}

/// Format the simulated Boulder local night clock from the epoch (`2020-10-21 20:15 MDT` + `elapsed_s`),
/// wrapping cleanly across midnight.
pub fn simulated_clock_text(elapsed_s: f32) -> String {
    let seconds = if elapsed_s.is_finite() { elapsed_s } else { 0.0 };
    let delta_minutes = (seconds / 60.0).floor() as i64;
    let total_minutes = (EPOCH_MINUTE_MDT + delta_minutes).rem_euclid(MINUTES_PER_DAY);
    let hour = total_minutes / 60;
    let minute = total_minutes % 60;
    format!("{hour:02}:{minute:02} MDT")
}

/// Deterministic Gregorian `(year, month, day)` from days since `1970-01-01` (Howard Hinnant algorithm).
fn civil_from_days(days_since_unix: i64) -> (i64, u32, u32) {
    let z = days_since_unix + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = (yoe as i64) + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = (if mp < 10 { mp + 3 } else { mp - 9 }) as u32;
    let year = y + i64::from(m <= 2);
    (year, m, d)
}

const MONTH_ABBREV: [&str; 12] =
    ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

/// Total minutes-of-day (`0..1440`) for the active observing night at `elapsed_s`.
pub fn night_clock_minutes(elapsed_s: f32, night: &crate::seasons::NightConfig) -> u32 {
    let seconds = if elapsed_s.is_finite() { f64::from(elapsed_s) } else { 0.0 };
    match night.night_preset() {
        crate::seasons::NightPreset::RealTonight => {
            let total_s = (night.real_unix_s + seconds).floor() as i64;
            let day_min = total_s.div_euclid(60).rem_euclid(MINUTES_PER_DAY);
            day_min as u32
        }
        preset => {
            let info = crate::seasons::preset_info(preset);
            let delta_minutes = (seconds / 60.0).floor() as i64;
            let total_minutes =
                (i64::from(info.start_minute_local) + delta_minutes).rem_euclid(MINUTES_PER_DAY);
            total_minutes as u32
        }
    }
}

/// Format the live local/UTC clock readout for the active observing night.
pub fn clock_text_for_night(elapsed_s: f32, night: &crate::seasons::NightConfig) -> String {
    let mins = night_clock_minutes(elapsed_s, night);
    let hour = mins / 60;
    let minute = mins % 60;
    let tz = crate::seasons::preset_info(night.night_preset()).tz_label;
    format!("{hour:02}:{minute:02} {tz}")
}

/// Format the Field Guide header date + live clock for the active observing night.
pub fn night_header_text(elapsed_s: f32, night: &crate::seasons::NightConfig) -> String {
    let clock = clock_text_for_night(elapsed_s, night);
    match night.night_preset() {
        crate::seasons::NightPreset::Autumn => format!("Oct 21–22, 2020 · {clock}"),
        crate::seasons::NightPreset::Winter => format!("Jan 15–16, 2021 · {clock}"),
        crate::seasons::NightPreset::Spring => format!("Apr 15–16, 2021 · {clock}"),
        crate::seasons::NightPreset::Summer => format!("Jul 15–16, 2021 · {clock}"),
        crate::seasons::NightPreset::RealTonight => {
            let seconds = if elapsed_s.is_finite() { f64::from(elapsed_s) } else { 0.0 };
            let total_s = (night.real_unix_s + seconds).floor() as i64;
            let days = total_s.div_euclid(86_400);
            let (year, month, day) = civil_from_days(days);
            let m_str = MONTH_ABBREV[((month.saturating_sub(1)) as usize).min(11)];
            format!("Real Tonight · {m_str} {day}, {year} · {clock}")
        }
    }
}
