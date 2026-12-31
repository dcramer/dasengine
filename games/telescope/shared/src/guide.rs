//! 36-target Boulder observing Field Guide, extended observatory reference catalog,
//! sky geometry helpers, and auto-logbook.

use crate::sky::{DEG, Optic, SkyState, angles, equatorial};
use crate::{Aim, items, optics_sim::RigOptics, tools::FieldTools};
use das_math::{Vec3, atan2};

/// Epoch local time in Boulder, Colorado: 2020-10-21 20:15 MDT (`2020-10-22 02:15 UTC`).
pub const EPOCH_MINUTE_MDT: i64 = 20 * 60 + 15;
const MINUTES_PER_DAY: i64 = 24 * 60;

/// Maximum optical defocus blur (arcseconds) allowed for auto-logging a target.
pub const MAX_LOG_DEFOCUS_ARCSEC: f32 = 12.0;

/// Minimum altitude above the horizon (degrees) required for auto-logging a target.
pub const MIN_LOG_ALT_DEG: f32 = 5.0;

/// Categories for objects in the Field Guide and observatory reference catalog.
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

/// Static catalog entry for one celestial target (audited J2000 IAU / Messier / NGC / WDS metadata).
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
    /// Index into `SkyState::body(idx)` for Moon/planets (`0 = Moon, 1..=7 = Mercury..Neptune`).
    pub body_index: Option<usize>,
    /// Angular acceptance cone radius (degrees) for auto-logging.
    pub radius_deg: f32,
    /// Apparent visual magnitude (integrated V-band for DSOs/doubles; typical epoch V mag for planets/Moon).
    pub mag: f32,
    /// Real angular dimensions or double-star separation (`′` / `″`).
    pub size_text: &'static str,
    /// Mean/core visual surface brightness in `mag/arcsec²` (`0.0` for point sources / open clusters).
    pub surface_brightness: f32,
    /// Standard IAU 3-letter constellation abbreviation (`"Sol"` for solar-system bodies).
    pub constellation: &'static str,
    /// Recommended magnification range for an 8″ telescope (`37.5×` low power to `267×` planetary/detail).
    pub best_power: &'static str,
    /// Authentic astronomer's eyepiece observing notes (resolution by magnification, filter response, separations).
    pub see: &'static str,
}

#[allow(clippy::too_many_arguments)]
const fn body(
    id: &'static str,
    subtitle: &'static str,
    kind: TargetKind,
    body_index: usize,
    radius_deg: f32,
    mag: f32,
    size_text: &'static str,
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
        mag,
        size_text,
        surface_brightness: 0.0,
        constellation: "Sol",
        best_power,
        see,
    }
}

const fn dso(
    info: (&'static str, &'static str, &'static str, TargetKind),
    coords: (f32, f32, f32),
    astro: (f32, &'static str, f32, &'static str),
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
        mag: astro.0,
        size_text: astro.1,
        surface_brightness: astro.2,
        constellation: astro.3,
        best_power,
        see,
    }
}

/// 36 curated real celestial targets visible from Boulder (40°N) across all four seasons.
/// All coordinates, visual magnitudes, angular dimensions, and surface brightness values are
/// audited against IAU / SIMBAD / Messier / NGC / WDS J2000 reference data (`0.01°` precision).
#[rustfmt::skip]
pub const TARGETS: [TargetSpec; 36] = [
    // Solar System (4)
    body("Moon", "Earth's moon · Lunar", TargetKind::Moon, 0, 0.45, -10.5, "31.1′", "37.5×–267×",
        "Low power frames the whole disc; 133×–267× resolves terraced crater rims, central peaks, and wrinkle ridges along the terminator (ND25 eases glare)."),
    body("Jupiter", "Gas giant · Jovian system", TargetKind::Planet, 4, 0.25, -2.2, "38.0″", "133×–267×",
        "Four Galilean moons align along the equator at 37.5×; 133×–267× in steady seeing resolves warm equatorial belts, festoons, and the Great Red Spot."),
    body("Saturn", "Ringed planet · Cronian system", TargetKind::Planet, 5, 0.25, 0.4, "16.6″ (38″ rings)", "133×–267×",
        "Crisp tilted rings stand out even at 37.5×; 133×–267× splits the Cassini Division, shadow across the globe, and golden mag 8.4 Titan nearby."),
    body("Mars", "Red planet · Oct 2020 opposition", TargetKind::Planet, 3, 0.25, -2.4, "21.6″", "133×–267×",
        "A brilliant rust-orange disc; high power (133×–267×) in Antoniadi I–II air reveals dark basaltic Syrtis Major markings and the bright south polar cap."),

    // Galaxies (8)
    dso(("M31", "Andromeda Galaxy", "M31 · NGC 224 · Andromeda", TargetKind::Galaxy),
        (10.6847, 41.2688, 0.85), (3.4, "178′ × 63′", 16.6, "And"), "19×–75×",
        "Spans 3° across the sky; wide low power frames the blazing core, dual dust lanes, and satellite galaxies M32 (24′ S) and M110 (37′ NW)."),
    dso(("M33", "Triangulum Galaxy", "M33 · NGC 598 · Triangulum", TargetKind::Galaxy),
        (23.4621, 30.6602, 0.55), (5.7, "73′ × 45′", 20.2, "Tri"), "19×–60×",
        "A vast, low-surface-brightness face-on spiral that vanishes in yard glare; dark skies and low power reveal broad S-shaped arms and H II knot NGC 604."),
    dso(("M51", "Whirlpool Galaxy", "M51 · NGC 5194/5195 · Canes Venatici", TargetKind::Galaxy),
        (202.4696, 47.1953, 0.30), (8.4, "11.2′ × 6.9′", 18.0, "CVn"), "75×–150×",
        "Paired cores of NGC 5194 and companion NGC 5195 show at 37.5×; 90×–150× under dark skies traces the sweeping tidal bridge and grand-design spiral arms."),
    dso(("M81", "Bode's Galaxy", "M81 · NGC 3031 · Ursa Major", TargetKind::Galaxy),
        (148.8882, 69.0653, 0.35), (6.9, "26.9′ × 14.1′", 17.0, "UMa"), "37.5×–133×",
        "A luminous oval spiral with a stellar nucleus; 37.5× frames M81 and starburst neighbor M82 together just 38′ apart in the same field."),
    dso(("M82", "Cigar Galaxy", "M82 · NGC 3034 · Ursa Major", TargetKind::Galaxy),
        (148.9697, 69.6794, 0.30), (8.4, "11.2′ × 4.3′", 17.6, "UMa"), "90×–200×",
        "High-surface-brightness edge-on starburst spindle; 133× resolves dark vertical dust notches slicing across its bright mottled core."),
    dso(("M101", "Pinwheel Galaxy", "M101 · NGC 5457 · Ursa Major", TargetKind::Galaxy),
        (210.8023, 54.3488, 0.40), (7.9, "28.8′ × 26.9′", 18.4, "UMa"), "37.5×–75×",
        "Large, gossamer face-on spiral demanding dark adaptation and Bortle 1–4 skies; low power with averted vision brings out patchy spiral arms."),
    dso(("M104", "Sombrero Galaxy", "M104 · NGC 4594 · Virgo", TargetKind::Galaxy),
        (189.9976, -11.6231, 0.28), (8.0, "8.7′ × 3.5′", 16.6, "Vir"), "100×–180×",
        "A crisp, bright edge-on halo with an intense central bulge sliced lengthwise by a razor-sharp dark equatorial dust lane at medium-high power."),
    dso(("NGC253", "Sculptor Galaxy", "NGC 253 · Silver Dollar · Sculptor", TargetKind::Galaxy),
        (11.8880, -25.2882, 0.40), (7.2, "27.5′ × 6.8′", 17.4, "Scl"), "37.5×–133×",
        "A long, silver-mottled edge-on starburst spindle skimming the southern horizon; 75×–133× reveals dark clumpy dust lanes along its core."),

    // Nebulae (7)
    dso(("M42", "Orion Nebula", "M42 · NGC 1976 · Orion", TargetKind::Nebula),
        (83.8186, -5.3897, 0.55), (4.0, "85′ × 60′", 16.2, "Ori"), "37.5×–200×",
        "Sweeping blue-green Huygens wings frame the tight Trapezium quartet (A–D, 8.7″–21.5″); UHC sharpens dark Fish's Mouth lanes and outer loops."),
    dso(("M1", "Crab Nebula", "M1 · NGC 1952 · Taurus", TargetKind::Nebula),
        (83.6331, 22.0145, 0.25), (8.4, "6.0′ × 4.0′", 20.0, "Tau"), "90×–150×",
        "A subtle, S-edged oval supernova remnant from AD 1054; medium-high power and averted vision show faint mottling, responding modestly to UHC."),
    dso(("M8", "Lagoon Nebula", "M8 · NGC 6523 · Sagittarius", TargetKind::Nebula),
        (270.95, -24.38, 0.55), (6.0, "90′ × 40′", 18.3, "Sgr"), "37.5×–75×",
        "A sprawling glowing cloud bisected by a dark dust lagoon beside sparkling cluster NGC 6530; UHC dramatically boosts the bright Hourglass core."),
    dso(("M17", "Omega Nebula", "M17 · NGC 6618 · Swan · Sagittarius", TargetKind::Nebula),
        (275.1958, -16.1717, 0.40), (6.0, "20′ × 15′", 18.0, "Sgr"), "60×–133×",
        "A brilliant luminous bar with a graceful hooked swan's neck; UHC brings out intricate dark bays and faint outer loops against rich Sagittarius starfields."),
    dso(("M20", "Trifid Nebula", "M20 · NGC 6514 · Sagittarius", TargetKind::Nebula),
        (270.6755, -22.9719, 0.35), (6.3, "28′ × 28′", 21.9, "Sgr"), "60×–133×",
        "Three misty emission lobes parted by dark trisecting dust lanes around central triple star HN 40; UHC highlights the southern lobes while unfiltered shows the blue reflection halo."),
    dso(("NGC7000", "North America Nebula", "NGC 7000 · Cygnus", TargetKind::Nebula),
        (314.8214, 44.5288, 0.85), (4.0, "120′ × 100′", 21.1, "Cyg"), "19×–37.5×",
        "An immense low-surface-brightness hydrogen wall east of Deneb; requires widest low power, dark skies, and UHC to trace the bright Cygnus Wall and Gulf of Mexico."),
    dso(("NGC6960", "Veil Nebula (West)", "NGC 6960 · Witch's Broom · Cygnus", TargetKind::Nebula),
        (311.4924, 30.5951, 0.65), (7.0, "70′ × 6′", 20.3, "Cyg"), "37.5×–75×",
        "Delicate, ghostly braided shockwave filaments sweeping past bright mag 4.2 star 52 Cygni; nearly invisible unfiltered in town, electric through a UHC filter."),

    // Planetary Nebulae (3)
    dso(("M57", "Ring Nebula", "M57 · NGC 6720 · Lyra", TargetKind::PlanetaryNebula),
        (283.3962, 33.0292, 0.25), (8.8, "86″ × 62″", 17.6, "Lyr"), "133×–267×",
        "Tiny oval at 37.5×; 133×–267× reveals a crisp, glowing elliptical smoke ring with brighter long sides and hazy interior (UHC boosts rim contrast)."),
    dso(("M27", "Dumbbell Nebula", "M27 · NGC 6853 · Vulpecula", TargetKind::PlanetaryNebula),
        (299.9014, 22.7211, 0.28), (7.5, "8.0′ × 5.7′", 19.0, "Vul"), "60×–150×",
        "Bright hourglass apple-core glowing against dense Milky Way stars; 133× and UHC reveal the fainter outer 'ears' completing an elliptical shell."),
    dso(("NGC7662", "Blue Snowball", "NGC 7662 · Andromeda", TargetKind::PlanetaryNebula),
        (351.4749, 42.5349, 0.25), (8.3, "32″ × 28″", 15.8, "And"), "133×–267×",
        "Intense, high-surface-brightness turquoise disc appearing starlike at 37.5×; 200×–267× resolves its slightly oval double-shell ring structure."),

    // Globular Clusters (5)
    dso(("M13", "Great Hercules Cluster", "M13 · NGC 6205 · Hercules", TargetKind::Globular),
        (250.4235, 36.4613, 0.30), (5.8, "20′", 18.2, "Her"), "90×–200×",
        "A blazing cotton ball at 37.5× that explodes at 133×–200× into hundreds of pinpoint stars, spidery chains, and the subtle dark Y-shaped Propeller SE of center."),
    dso(("M15", "Great Pegasus Cluster", "M15 · NGC 7078 · Pegasus", TargetKind::Globular),
        (322.493, 12.167, 0.28), (6.2, "18′", 17.2, "Peg"), "133×–200×",
        "A core-collapsed globular with an intensely bright, almost starlike central cusp surrounded by a sparkling frost of resolved mag 12–14 halo stars."),
    dso(("M2", "M2", "NGC 7089 · Aquarius Globular", TargetKind::Globular),
        (323.3626, -0.8233, 0.28), (6.5, "16′", 15.8, "Aqr"), "133×–200×",
        "A richly concentrated, symmetrical sphere of ancient stars; 133×–200× resolves a fine grainy skirt of stars around its dense luminous core."),
    dso(("M22", "Great Sagittarius Cluster", "M22 · NGC 6656 · Sagittarius", TargetKind::Globular),
        (279.0998, -23.9048, 0.32), (5.1, "32′", 18.9, "Sgr"), "60×–150×",
        "Larger and easier to resolve than M13; even 60×–133× breaks its elliptical halo into golden and white mag 11–13 stars right across the core."),
    dso(("M92", "M92", "NGC 6341 · Hercules Globular", TargetKind::Globular),
        (259.2808, 43.1359, 0.28), (6.4, "14′", 15.5, "Her"), "133×–200×",
        "Often overlooked beside M13, yet fiercely concentrated with a blazing nucleus and delicate outer sprays resolving cleanly at 133×–200×."),

    // Open Clusters (5)
    dso(("M45", "Pleiades", "M45 · Seven Sisters · Taurus", TargetKind::OpenCluster),
        (56.7500, 24.1167, 0.85), (1.6, "110′", 0.0, "Tau"), "10×–37.5×",
        "Too grand for high power; 10×50 binoculars or 19×–37.5× frames the blazing blue-white Seven Sisters and subtle Merope reflection nebulosity."),
    dso(("NGC869", "Double Cluster", "NGC 869 & 884 · h & χ Persei", TargetKind::OpenCluster),
        (34.7500, 57.1300, 0.65), (3.7, "60′ × 30′", 0.0, "Per"), "19×–60×",
        "Twin jewel boxes spanning 1° across Perseus; low power frames both rich cores studded with blue-white suns and contrasting ruby M-supergiants."),
    dso(("M35", "M35", "NGC 2168 · Gemini Open Cluster", TargetKind::OpenCluster),
        (92.2500, 24.3500, 0.40), (5.1, "28′", 0.0, "Gem"), "37.5×–75×",
        "A generous, Moon-sized spray of sweeping star chains filling the 32 mm field, with tiny distant open cluster NGC 2158 glowing softly 25′ SW."),
    dso(("M37", "M37", "NGC 2099 · Auriga Open Cluster", TargetKind::OpenCluster),
        (88.0750, 32.5533, 0.35), (5.6, "24′", 0.0, "Aur"), "60×–133×",
        "The richest of the Auriga trio: hundreds of uniform pinpoint stars forming a shimmering carpet around a warm central mag 9.2 red giant."),
    dso(("M11", "Wild Duck Cluster", "M11 · NGC 6705 · Scutum", TargetKind::OpenCluster),
        (282.7708, -6.2700, 0.30), (5.8, "14′", 0.0, "Sct"), "75×–150×",
        "One of the densest open clusters in the sky—globular-like at 37.5×, bursting at 133× into a tight fan-shaped flock led by a bright mag 8.5 apex star."),

    // Double & Notable Stars (4)
    dso(("Polaris", "Polaris", "α UMi · North Star · 18.2″ pair", TargetKind::DoubleStar),
        (37.9546, 89.2641, 0.25), (2.0, "18.2″ sep", 0.0, "UMi"), "75×–150×",
        "Anchored 0.66° from the North Celestial Pole; mag 2.0 yellow supergiant pairs with a delicate mag 9.1 pale-blue companion 18.2″ away at PA 234°."),
    dso(("Albireo", "Albireo", "β Cygni · 34.3″ gold & blue pair", TargetKind::DoubleStar),
        (292.6803, 27.9597, 0.25), (3.1, "34.3″ sep", 0.0, "Cyg"), "37.5×–133×",
        "The finest color-contrast double in the sky: mag 3.1 amber-gold K-giant cleanly split 34.3″ (PA 54°) from its mag 5.1 sapphire-blue companion."),
    dso(("Mizar", "Mizar & Alcor", "ζ Ursae Majoris · 14.4″ pair", TargetKind::DoubleStar),
        (200.9814, 54.9254, 0.30), (2.2, "14.4″ sep (Alcor 11.8′)", 0.0, "UMa"), "60×–133×",
        "Wide binocular companion Alcor sits 11.8′ NE, while 60×–133× cleanly splits Mizar A (mag 2.2) and Mizar B (mag 3.9) by 14.4″ at PA 153°."),
    dso(("Almach", "Almach", "γ Andromedae · 9.4″ gold & teal pair", TargetKind::DoubleStar),
        (30.9748, 42.3297, 0.25), (2.2, "9.4″ sep", 0.0, "And"), "100×–200×",
        "A tighter autumn rival to Albireo: glowing mag 2.2 golden primary separated 9.4″ (PA 63°) from a striking mag 4.9 turquoise-blue secondary."),
];

/// Extended observatory reference catalog covering additional hero Messier, NGC, double-star,
/// and solar-system targets rendered in `catalogue.rs` (`deep_atlas.rs` + `double_stars()` + `trapezium()`).
/// Accessible via [`debug_target`], [`find_any_target`], and the `F9` / `?debug=1` Diagnostics Inspector.
#[rustfmt::skip]
pub const EXTRA_CATALOG: [TargetSpec; 32] = [
    // Additional Solar System Bodies (4)
    body("Mercury", "Innermost rocky planet", TargetKind::Planet, 1, 0.20, 3.4, "10.0″", "133×–267×",
        "Swift inner planet hugging the twilight horizon; high power shows crisp crescent-to-gibbous phases."),
    body("Venus", "Cloud-shrouded inner planet", TargetKind::Planet, 2, 0.25, -4.0, "13.8″", "75×–200×",
        "Dazzling white cloud deck displaying dramatic phases from slender 60″ crescent to compact 10″ gibbous disc."),
    body("Uranus", "Ice giant · Seventh planet", TargetKind::Planet, 6, 0.20, 5.7, "3.8″", "150×–267×",
        "A tiny, unmistakably non-stellar pale sea-green 3.8″ disc at high magnification."),
    body("Neptune", "Outer ice giant · Eighth planet", TargetKind::Planet, 7, 0.20, 7.8, "2.3″", "200×–267×",
        "A faint azure-blue 2.3″ pinhead requiring steady seeing and high power to distinguish from surrounding stars."),

    // Hero Globular Clusters (3)
    dso(("M3", "M3", "NGC 5272 · Canes Venatici Globular", TargetKind::Globular),
        (205.5484, 28.3773, 0.30), (6.2, "18′", 16.7, "CVn"), "100×–200×",
        "Half a million stars packed into a blazing spring sphere; 133×–200× resolves delicate chains across a dazzling core."),
    dso(("M5", "M5", "NGC 5904 · Serpens Globular", TargetKind::Globular),
        (229.6384, 2.0810, 0.30), (5.7, "23′", 18.0, "Ser"), "90×–200×",
        "Rivals M13 as the finest northern globular; 133× resolves curved outer streamers and a brilliant, tightly packed core."),
    dso(("M4", "M4", "NGC 6121 · Cat's Eye Globular · Scorpius", TargetKind::Globular),
        (245.8968, -26.5257, 0.35), (5.6, "36′", 18.0, "Sco"), "60×–133×",
        "One of the closest globulars (7,200 ly), just 1.3° west of Antares; even 60× resolves its signature central bar of bright stars."),

    // Hero Galaxies (9)
    dso(("M32", "M32", "NGC 221 · Andromeda Companion", TargetKind::Galaxy),
        (10.6743, 40.8652, 0.20), (8.1, "8.7′ × 6.5′", 16.5, "And"), "75×–150×",
        "Compact, intensely bright elliptical satellite nestled 24′ south of M31's core, easily mistaken for an out-of-focus star at low power."),
    dso(("M110", "M110", "NGC 205 · Andromeda Companion", TargetKind::Galaxy),
        (10.0920, 41.6853, 0.28), (8.5, "21.9′ × 11.0′", 21.8, "And"), "37.5×–90×",
        "Larger, softer elliptical companion 37′ NW of M31's nucleus; low power and dark skies best reveal its broad, gentle oval glow."),
    dso(("M65", "M65", "NGC 3623 · Leo Triplet", TargetKind::Galaxy),
        (169.7332, 13.0922, 0.25), (9.3, "9.8′ × 2.9′", 18.1, "Leo"), "60×–133×",
        "Slender tilted spiral forming the western third of the Leo Triplet; 37.5× frames M65, M66, and edge-on NGC 3628 together."),
    dso(("M66", "M66", "NGC 3627 · Leo Triplet", TargetKind::Galaxy),
        (170.0625, 12.9915, 0.25), (8.9, "9.1′ × 4.2′", 17.9, "Leo"), "75×–150×",
        "Brightest member of the Leo Triplet; 133× reveals its elongated bar and asymmetric, tidally warped spiral arms."),
    dso(("NGC3628", "Hamburger Galaxy", "NGC 3628 · Sarah's Galaxy · Leo", TargetKind::Galaxy),
        (170.0707, 13.5897, 0.28), (9.5, "14.8′ × 3.0′", 18.6, "Leo"), "60×–133×",
        "Wide edge-on ghost completing the Leo Triplet 35′ north of M66; dark skies reveal a thick equatorial dust band splitting its disc."),
    dso(("M84", "M84", "NGC 4374 · Markarian's Chain · Virgo", TargetKind::Galaxy),
        (186.2656, 12.8870, 0.25), (9.1, "6.5′ × 5.6′", 17.7, "Vir"), "75×–133×",
        "Bright lenticular anchor at the western end of Markarian's Chain, paired just 17′ west of twin giant M86."),
    dso(("M86", "M86", "NGC 4406 · Markarian's Chain · Virgo", TargetKind::Galaxy),
        (186.5489, 12.9462, 0.25), (8.9, "8.9′ × 5.8′", 17.8, "Vir"), "75×–133×",
        "Luminous oval lenticular at the heart of the Virgo Cluster; sweep NE from M84/M86 through The Eyes (NGC 4435/4438)."),
    dso(("M87", "Virgo A", "M87 · NGC 4486 · Supergiant Elliptical", TargetKind::Galaxy),
        (187.7059, 12.3911, 0.25), (8.6, "7.2′ × 6.8′", 18.0, "Vir"), "90×–180×",
        "Supergiant Virgo elliptical hosting a 6.5-billion-solar-mass black hole; shows a dense blazing core fading into a smooth round halo."),
    dso(("NGC4565", "Needle Galaxy", "NGC 4565 · Coma Berenices", TargetKind::Galaxy),
        (189.0866, 25.9877, 0.28), (9.6, "15.9′ × 1.9′", 18.3, "Com"), "90×–180×",
        "The textbook razor-thin edge-on spiral; 133× traces its long silver needle and dark dust lane bisecting the central bulge."),

    // Hero Nebulae & Planetary Nebulae (10)
    dso(("NGC6992", "Eastern Veil Nebula", "NGC 6992/6995 · Network · Cygnus", TargetKind::Nebula),
        (313.99, 31.35, 0.65), (7.0, "60′ × 8′", 19.7, "Cyg"), "37.5×–90×",
        "Brighter eastern arc of the Cygnus Loop supernova remnant; UHC reveals sweeping, fibrous lacework curving 1° across the field."),
    dso(("M16", "Eagle Nebula", "M16 · NGC 6611 · Serpens", TargetKind::Nebula),
        (274.7007, -13.8072, 0.40), (6.0, "35′ × 28′", 22.0, "Ser"), "37.5×–90×",
        "Bright young open cluster embedded in a glowing H II cloud; UHC brings out the surrounding nebula and dark silhouette near its core."),
    dso(("M43", "De Mairan's Nebula", "M43 · NGC 1982 · Orion", TargetKind::Nebula),
        (83.8808, -5.2675, 0.22), (9.0, "20′ × 15′", 17.2, "Ori"), "75×–150×",
        "Comma-shaped H II nebula just 7′ NE of M42's Trapezium, separated by a dark dust lane and centered on mag 6.9 star NU Orionis."),
    dso(("M78", "M78", "NGC 2068 · Orion Reflection Nebula", TargetKind::Nebula),
        (86.6909, 0.0793, 0.25), (8.3, "8.0′ × 6.0′", 19.0, "Ori"), "75×–133×",
        "Brightest diffuse reflection nebula in the sky—looks like a twin-headed comet; observe unfiltered since UHC dims continuum starlight."),
    dso(("NGC7293", "Helix Nebula", "NGC 7293 · Aquarius", TargetKind::PlanetaryNebula),
        (337.4107, -20.8373, 0.40), (7.6, "16′ × 12′", 20.2, "Aqr"), "37.5×–75×",
        "Nearest large planetary nebula (half the Moon's width!); its low surface brightness rewards low power, dark skies, and a UHC filter."),
    dso(("M76", "Little Dumbbell", "M76 · NGC 650/651 · Perseus", TargetKind::PlanetaryNebula),
        (25.5820, 51.5755, 0.22), (10.1, "2.7′ × 1.8′", 19.2, "Per"), "100×–200×",
        "Compact cork-shaped twin-lobed planetary nebula; 133× and UHC clearly show its pinched waist and brighter double knots."),
    dso(("M97", "Owl Nebula", "M97 · NGC 3587 · Ursa Major", TargetKind::PlanetaryNebula),
        (168.6988, 55.0190, 0.25), (9.9, "3.4′ × 3.3′", 20.5, "UMa"), "75×–150×",
        "A large, ghostly pale-green round disc; UHC and averted vision at 100×–133× tease out the twin dark 'owl eyes' inside."),
    dso(("NGC6543", "Cat's Eye Nebula", "NGC 6543 · Draco", TargetKind::PlanetaryNebula),
        (269.6391, 66.6332, 0.20), (8.1, "23″ × 17″", 12.9, "Dra"), "150×–267×",
        "Blazing high-surface-brightness emerald-blue planetary near the north ecliptic pole; high power shows its bright oval shell and mag 11 central star."),
    dso(("NGC2392", "Eskimo Nebula", "NGC 2392 · Clownface · Gemini", TargetKind::PlanetaryNebula),
        (112.2948, 20.9118, 0.20), (9.1, "48″ × 44″", 14.8, "Gem"), "150×–267×",
        "Vivid concentric blue-green planetary; high power (200×–267×) reveals a bright blinking central star ringed by a textured outer 'parka hood'."),
    dso(("NGC7009", "Saturn Nebula", "NGC 7009 · Aquarius", TargetKind::PlanetaryNebula),
        (316.045, -11.3633, 0.20), (8.0, "41″ × 35″", 14.4, "Aqr"), "150×–267×",
        "Intense pale-turquoise planetary disc; 200×–267× in calm seeing hints at its faint opposite ansae extending like tiny Saturnian rings."),

    // Hero Open Cluster & Double / Multiple Stars (6)
    dso(("NGC884", "Chi Persei", "NGC 884 · East Double Cluster · Perseus", TargetKind::OpenCluster),
        (35.5750, 57.1500, 0.45), (4.4, "30′", 0.0, "Per"), "37.5×–90×",
        "Eastern half of the Double Cluster, slightly looser than NGC 869 with a striking pentagon of bright stars and vivid ruby-orange supergiants."),
    dso(("EpsLyr", "Double-Double", "ε¹ & ε² Lyrae · 2.3″ & 2.4″ quad", TargetKind::DoubleStar),
        (281.09, 39.6415, 0.25), (4.7, "208″ / 2.3″ & 2.4″", 0.0, "Lyr"), "133×–267×",
        "Classic seeing and collimation test near Vega: wide 208″ binocular pair splits at 133×–267× into two crisp orthogonal pairs (2.3″ at PA 345°, 2.4″ at PA 75°)."),
    dso(("Castor", "Castor", "α Geminorum · 5.5″ white pair", TargetKind::DoubleStar),
        (113.6494, 31.8883, 0.25), (1.6, "5.5″ sep", 0.0, "Gem"), "133×–267×",
        "Brilliant twin blue-white headlights (mag 1.9 & 3.0) cleanly separated by 5.5″ at PA 52°, with distant red dwarf Castor C 71″ away."),
    dso(("Trapezium", "Trapezium", "θ¹ Orionis · A–F multiple in M42", TargetKind::DoubleStar),
        (83.8186, -5.3897, 0.20), (4.6, "8.7″–21.5″ (E/F 4.5″)", 0.0, "Ori"), "133×–267×",
        "Four blazing hot young stars (A–D) illuminating M42's core; steady seeing at 150×–267× in an 8″ scope picks out faint mag 11.1/11.5 components E & F."),
    dso(("61Cyg", "61 Cygni", "Flying Star · 31.8″ orange pair", TargetKind::DoubleStar),
        (316.7248, 38.7494, 0.25), (4.8, "31.8″ sep", 0.0, "Cyg"), "37.5×–133×",
        "First star to have its distance measured by parallax (11.4 ly): twin warm K-dwarf embers (mag 5.4 & 6.1) cleanly split 31.8″ at PA 153°."),
    dso(("Achird", "Achird", "η Cassiopeiae · 13.4″ gold & garnet", TargetKind::DoubleStar),
        (12.2762, 57.8152, 0.25), (3.4, "13.4″ sep", 0.0, "Cas"), "75×–150×",
        "Nearby Sun-like mag 3.5 yellow-white primary paired 13.4″ (PA 327°) with a deep garnet-red mag 7.4 dwarf companion."),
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

/// Look up a target index and specification in the 36-target Field Guide by its catalog ID (e.g., `"Saturn"`, `"M31"`).
pub fn find_target(id: &str) -> Option<(usize, &'static TargetSpec)> {
    TARGETS.iter().enumerate().find(|(_, spec)| spec.id == id)
}

/// Total number of catalog entries available to the Debug Inspector (`TARGETS.len() + EXTRA_CATALOG.len()`).
pub const fn debug_target_count() -> usize {
    TARGETS.len() + EXTRA_CATALOG.len()
}

/// Look up a target across the full catalog (`0..TARGETS.len()` = Field Guide, `TARGETS.len()..` = extended catalog).
pub fn debug_target(index: usize) -> Option<&'static TargetSpec> {
    if index < TARGETS.len() { Some(&TARGETS[index]) } else { EXTRA_CATALOG.get(index - TARGETS.len()) }
}

/// Look up a target by catalog ID across both `TARGETS` and `EXTRA_CATALOG`.
pub fn find_any_target(id: &str) -> Option<(usize, &'static TargetSpec)> {
    if let Some(found) = find_target(id) {
        return Some(found);
    }
    EXTRA_CATALOG
        .iter()
        .enumerate()
        .find(|(_, spec)| spec.id == id)
        .map(|(i, spec)| (TARGETS.len() + i, spec))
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

/// Magnified optics with a field stop, including the CMOS sensor.
pub const fn is_magnified_optic(optic: Optic) -> bool {
    !matches!(optic, Optic::Eye | Optic::RedDot)
}

/// Resolve small angular distances with the cross product so arcminute fields
/// retain precision. A zero acceptance radius excludes an object.
pub(crate) fn nearest_visible_target(
    aim_dir: Vec3,
    sky: &SkyState,
    min_alt_deg: f32,
    radius: impl Fn(usize, &TargetSpec) -> f32,
) -> Option<usize> {
    let aim = aim_dir.direction()?;
    if aim.y <= 0. {
        return None;
    }
    let mut best = None;
    let mut nearest = f32::INFINITY;
    for (idx, target) in TARGETS.iter().enumerate() {
        let limit = radius(idx, target);
        if limit <= 0. || (target.body_index == Some(0) && !sky.moon_visible()) {
            continue;
        }
        let dir = target_direction(target, sky);
        if alt_az_deg(dir).0 <= min_alt_deg {
            continue;
        }
        let distance = atan2(aim.cross(dir).length(), aim.dot(dir));
        if distance < limit && distance < nearest {
            best = Some(idx);
            nearest = distance;
        }
    }
    best
}

impl TargetSpec {
    /// Use the minor diameter from the guide for a conservative circular footprint.
    /// Doubles must show the primary. Solar-system discs vary with distance.
    fn visible_radius_rad(&self, sky: &SkyState) -> f32 {
        if let Some(body) = self.body_index {
            return sky.body_radius(body);
        }
        let diameter_arcmin = match self.id {
            "M31" => 63.,
            "M33" => 45.,
            "M51" => 6.9,
            "M81" => 14.1,
            "M82" => 4.3,
            "M101" => 26.9,
            "M104" => 3.5,
            "NGC253" => 6.8,
            "M42" => 60.,
            "M1" => 4.,
            "M8" => 40.,
            "M17" => 15.,
            "M20" | "M35" => 28.,
            "NGC7000" => 100.,
            "NGC6960" => 6.,
            "M57" => 62. / 60.,
            "M27" => 5.7,
            "NGC7662" => 28. / 60.,
            "M13" => 20.,
            "M15" => 18.,
            "M2" => 16.,
            "M22" => 32.,
            "M92" | "M11" => 14.,
            "M45" => 110.,
            "NGC869" => 30.,
            "M37" => 24.,
            _ => 0.,
        };
        diameter_arcmin * DEG / 120.
    }
}

impl FieldTools {
    /// Log through the active field stop using the same finder offset as the renderer.
    /// The server supplies the optical train's defocus and scene line of sight.
    pub fn check_and_log_view(
        &mut self,
        aim: Aim,
        optics: &RigOptics,
        defocus_arcsec: f32,
        sky: &SkyState,
        unobstructed: bool,
    ) -> Option<usize> {
        let optic = aim.optic();
        if !unobstructed || aim.cap_blocked() || !is_magnified_optic(optic) {
            return None;
        }
        let axis = if optic == Optic::Finder { optics.apply_finder_offset(aim.tube()) } else { aim.tube() };
        let mut mask = self.logged_mask();
        let idx = log_in_field(axis.forward(), optic.field() * 0.5, defocus_arcsec, sky, &mut mask)?;
        self.set_logged_mask(mask);
        Some(idx)
    }
}

/// Compatibility for direction-only callers with a clear line of sight. Assume
/// the narrowest supported stop. Live callers should use FieldTools::check_and_log_view.
pub fn check_logged(
    aim_dir: Vec3,
    defocus_arcsec: f32,
    sky: &SkyState,
    logged_mask: &mut u64,
) -> Option<usize> {
    let narrowest = Optic::Custom {
        tube_kind: items::PART_MERIDIAN_8,
        eyepiece_kind: items::PART_EYEPIECE_6,
        barlow: true,
        diagonal: false,
    };
    log_in_field(aim_dir, narrowest.field() * 0.5, defocus_arcsec, sky, logged_mask)
}

fn log_in_field(
    aim_dir: Vec3,
    field_radius: f32,
    defocus_arcsec: f32,
    sky: &SkyState,
    logged_mask: &mut u64,
) -> Option<usize> {
    if !defocus_arcsec.is_finite() || defocus_arcsec.abs() > MAX_LOG_DEFOCUS_ARCSEC {
        return None;
    }
    let idx = nearest_visible_target(aim_dir, sky, MIN_LOG_ALT_DEG, |idx, target| {
        if *logged_mask & (1u64 << idx) != 0 {
            return 0.;
        }
        (target.radius_deg * DEG).min(field_radius + target.visible_radius_rad(sky))
    })?;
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

#[cfg(test)]
mod catalog_audit_tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn catalog_entries_have_valid_bounds_unique_ids_and_complete_metadata() {
        assert_eq!(TARGETS.len(), 36);
        assert_eq!(debug_target_count(), TARGETS.len() + EXTRA_CATALOG.len());

        let mut seen_ids = BTreeSet::new();
        for idx in 0..debug_target_count() {
            let spec = debug_target(idx).expect("index in bounds");
            assert!(seen_ids.insert(spec.id), "duplicate catalog id: {}", spec.id);
            assert!(!spec.id.is_empty() && !spec.name.is_empty() && !spec.subtitle.is_empty());
            assert!(!spec.size_text.is_empty(), "{} missing angular size", spec.id);
            assert!(!spec.constellation.is_empty(), "{} missing constellation", spec.id);
            assert!(!spec.best_power.is_empty(), "{} missing best_power", spec.id);
            assert!(spec.see.len() >= 32, "{} observing notes too short", spec.id);
            assert!(spec.radius_deg > 0.0 && spec.radius_deg <= 1.5, "{} invalid radius", spec.id);
            assert!(spec.mag.is_finite() && (-15.0..=15.0).contains(&spec.mag), "{} invalid mag", spec.id);
            assert!(
                spec.surface_brightness.is_finite()
                    && (spec.surface_brightness == 0.0 || (11.0..=26.0).contains(&spec.surface_brightness)),
                "{} invalid surface brightness {}",
                spec.id,
                spec.surface_brightness
            );
            if let Some(bi) = spec.body_index {
                assert!(bi <= 7, "{} invalid body index {bi}", spec.id);
                assert_eq!(spec.constellation, "Sol");
            } else {
                assert!(
                    spec.ra_deg.is_finite() && (0.0..360.0).contains(&spec.ra_deg),
                    "{} invalid J2000 RA {}",
                    spec.id,
                    spec.ra_deg
                );
                assert!(
                    spec.dec_deg.is_finite() && (-90.0..=90.0).contains(&spec.dec_deg),
                    "{} invalid J2000 Dec {}",
                    spec.id,
                    spec.dec_deg
                );
            }
        }
    }

    #[test]
    fn hero_targets_match_iau_simbad_j2000_reference_within_0_01_deg() {
        // Authoritative IAU / SIMBAD / WDS J2000 reference positions (degrees).
        let reference: &[(&str, f32, f32)] = &[
            ("M31", 10.6847, 41.2688),
            ("M32", 10.6743, 40.8652),
            ("M110", 10.0920, 41.6853),
            ("M33", 23.4621, 30.6602),
            ("M42", 83.8186, -5.3897),
            ("Trapezium", 83.8186, -5.3897),
            ("M1", 83.6331, 22.0145),
            ("M13", 250.4235, 36.4613),
            ("M3", 205.5484, 28.3773),
            ("M5", 229.6384, 2.0810),
            ("M15", 322.493, 12.167),
            ("M22", 279.0998, -23.9048),
            ("M51", 202.4696, 47.1953),
            ("M81", 148.8882, 69.0653),
            ("M82", 148.9697, 69.6794),
            ("M57", 283.3962, 33.0292),
            ("M27", 299.9014, 22.7211),
            ("M8", 270.95, -24.38),
            ("M17", 275.1958, -16.1717),
            ("M20", 270.6755, -22.9719),
            ("NGC6960", 311.4924, 30.5951),
            ("NGC6992", 313.99, 31.35),
            ("NGC869", 34.7500, 57.1300),
            ("NGC884", 35.5750, 57.1500),
            ("M45", 56.7500, 24.1167),
            ("M35", 92.2500, 24.3500),
            ("Albireo", 292.6803, 27.9597),
            ("EpsLyr", 281.09, 39.6415),
            ("Mizar", 200.9814, 54.9254),
            ("Castor", 113.6494, 31.8883),
            ("Almach", 30.9748, 42.3297),
            ("Polaris", 37.9546, 89.2641),
        ];
        for &(id, ref_ra, ref_dec) in reference {
            let (_, spec) = find_any_target(id).unwrap_or_else(|| panic!("missing hero target {id}"));
            let d_ra = (spec.ra_deg - ref_ra).abs();
            let d_dec = (spec.dec_deg - ref_dec).abs();
            assert!(
                d_ra <= 0.01 && d_dec <= 0.01,
                "{id} J2000 mismatch: got ({}, {}), ref ({ref_ra}, {ref_dec})",
                spec.ra_deg,
                spec.dec_deg
            );
        }
        // Verify all 8 solar-system bodies are addressable via find_any_target.
        for body_id in ["Moon", "Mercury", "Venus", "Mars", "Jupiter", "Saturn", "Uranus", "Neptune"] {
            let (_, spec) = find_any_target(body_id).unwrap_or_else(|| panic!("missing {body_id}"));
            assert!(spec.body_index.is_some(), "{body_id} must carry a solar-system body_index");
        }
    }
}
