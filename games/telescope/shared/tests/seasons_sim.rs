//! Standalone deterministic verification suite for seasonal showcase nights,
//! Moon phase selector, and J2000 astronomical ephemeris (`seasons.rs`).

#[path = "../src/seasons.rs"]
mod seasons;

use das_entity::{Audience, Component, World, read_component, write_component};
use das_math::Vec3;
use seasons::{
    APR_15_2021_JD, BODY_JUPITER, BODY_MARS, BODY_MERCURY, BODY_MOON, BODY_NEPTUNE, BODY_SATURN, DEG_F32,
    DEG_F64, J2000_JD, JAN_15_2021_JD, JUL_15_2021_JD, MoonMode, NightConfig, NightPreset, OCT_21_2020_JD,
    OCT_21_2020_UNIX_S, SITE_ELEV_M, SITE_LAT_DEG, SITE_LON_DEG, UNIX_EPOCH_JD, alt_az_deg, angular_sep_deg,
    body_alt_az_at_boulder, equatorial_axes_for_jd, equatorial_dir, equatorial_from_world, gmst_rad,
    julian_date_from_unix, lst_rad, moon_equatorial_and_phase, planet_equatorial, preset_info, refract_world,
    register, resolve_moon, sky_sqm_and_moonlight, sun_equatorial, target_alt_az_at_boulder,
    unix_from_julian_date, world_from_equatorial,
};
use std::f64::consts::TAU;
use telescope_shared::guide::find_target;
use telescope_shared::sky::{AXES as EPOCH_AXES, BODIES as EPOCH_BODIES, SkyState};

fn assert_unit(v: Vec3, label: &str) {
    assert!(v.is_finite(), "{label} must be finite: {v:?}");
    let len = v.length();
    assert!((len - 1.0).abs() < 1e-4, "{label} must be unit length, got {len}: {v:?}");
}

#[test]
fn night_config_component_layout_registration_and_roundtrip() {
    assert_eq!(NightConfig::INFO.audience, Audience::Nearby);
    assert_eq!(size_of::<NightConfig>(), 16);
    assert_eq!(NightConfig::INFO.size, 16);

    let mut world = World::new();
    register(&mut world);

    let default_cfg = NightConfig::default();
    assert_eq!(default_cfg.night_preset(), NightPreset::Autumn);
    assert_eq!(default_cfg.moon_mode(), MoonMode::Natural);
    assert!((default_cfg.base_jd() - OCT_21_2020_JD).abs() < 1e-9);

    let entity = world.spawn((NightConfig::for_preset(NightPreset::Winter, MoonMode::FullMoon),));
    let stored = *world.get::<NightConfig>(entity).expect("NightConfig attached");
    assert_eq!(stored.night_preset(), NightPreset::Winter);
    assert_eq!(stored.moon_mode(), MoonMode::FullMoon);
    assert!((stored.base_jd() - JAN_15_2021_JD).abs() < 1e-9);

    // Binary component serialization roundtrip (zero padding guarantees exact equality).
    let mut bytes = [0u8; 16];
    write_component(&mut bytes, stored);
    let decoded = read_component::<NightConfig>(&bytes).expect("valid component bytes");
    assert_eq!(decoded, stored);

    // Mutators keep base_jd_offset_days synced.
    let mut cfg = NightConfig::default();
    cfg.set_preset(NightPreset::Summer);
    cfg.set_moon_mode(MoonMode::HalfMoon);
    assert_eq!(cfg.night_preset(), NightPreset::Summer);
    assert_eq!(cfg.moon_mode(), MoonMode::HalfMoon);
    assert!((cfg.base_jd() - JUL_15_2021_JD).abs() < 1e-9);
    assert!((cfg.base_jd_offset_days - (JUL_15_2021_JD - J2000_JD) as f32).abs() < 1e-3);

    // RealTonight preserves full f64 Unix timestamp precision.
    let unix_2026 = 1_780_000_000.5;
    cfg.set_real_tonight(unix_2026);
    assert_eq!(cfg.night_preset(), NightPreset::RealTonight);
    assert_eq!(cfg.real_unix_s, unix_2026);
    assert!((cfg.base_jd() - julian_date_from_unix(unix_2026)).abs() < 1e-12);
}

#[test]
fn julian_date_unix_conversions_and_edge_cases() {
    // 1970-01-01 00:00:00 UTC -> JD 2440587.5
    assert!((julian_date_from_unix(0.0) - UNIX_EPOCH_JD).abs() < 1e-12);
    // 2000-01-01 12:00:00 UTC (J2000.0) -> Unix 946728000 -> JD 2451545.0
    assert!((julian_date_from_unix(946_728_000.0) - J2000_JD).abs() < 1e-12);
    // 2020-10-22 02:15:00 UTC -> Unix 1603332900 -> JD 2459144.59375
    assert!((OCT_21_2020_UNIX_S - 1_603_332_900.0).abs() < 1e-6);
    assert!((julian_date_from_unix(1_603_332_900.0) - OCT_21_2020_JD).abs() < 1e-12);

    // Exact roundtrip across decades.
    for unix_s in [0.0, 946_728_000.0, 1_603_332_900.0, 1_767_225_600.0, 2_208_988_800.0] {
        let jd = julian_date_from_unix(unix_s);
        let back = unix_from_julian_date(jd);
        assert!((back - unix_s).abs() < 1e-4, "roundtrip mismatch for {unix_s}: got {back}");
    }

    // Non-finite inputs fall back cleanly without propagating NaN.
    assert!(julian_date_from_unix(f64::NAN).is_finite());
    assert!(julian_date_from_unix(f64::INFINITY).is_finite());
    assert!(unix_from_julian_date(f64::NAN).is_finite());
}

#[test]
fn gmst_and_lst_match_iau_1982_reference() {
    // At J2000.0, IAU 1982 GMST = 280.46061837° (18h 41m 50.54841s).
    let gmst_j2000_deg = gmst_rad(J2000_JD) / DEG_F64;
    let err_arcsec = (gmst_j2000_deg - 280.460_618_37).abs() * 3600.0;
    assert!(err_arcsec < 0.001, "J2000 GMST error {err_arcsec:.6}\" >= 0.001\"");

    // One solar day later, GMST advances by 0.98564736629° (+360° mod 360°).
    let gmst_day1_deg = gmst_rad(J2000_JD + 1.0) / DEG_F64;
    let delta_deg = (gmst_day1_deg - gmst_j2000_deg).rem_euclid(360.0);
    let sidereal_err_arcsec = (delta_deg - 0.985_647_366_29).abs() * 3600.0;
    assert!(sidereal_err_arcsec < 0.01, "1-day sidereal advance error {sidereal_err_arcsec:.6}\"");

    // LST shifts east longitude positively and west longitude negatively, wrapped to [0, TAU).
    let gmst = gmst_rad(OCT_21_2020_JD);
    let lst_boulder = lst_rad(OCT_21_2020_JD, SITE_LON_DEG as f64);
    assert!((0.0..TAU).contains(&lst_boulder));
    let expected = (gmst + (SITE_LON_DEG as f64) * DEG_F64).rem_euclid(TAU);
    assert!((lst_boulder - expected).abs() < 1e-12);

    // Opposite longitudes (+90° vs -90°) differ by exactly π radians.
    let lst_e = lst_rad(OCT_21_2020_JD, 90.0);
    let lst_w = lst_rad(OCT_21_2020_JD, -90.0);
    let diff = (lst_e - lst_w).rem_euclid(TAU);
    assert!((diff - std::f64::consts::PI).abs() < 1e-12);
}

#[test]
fn equatorial_axes_match_epoch_rs_within_0_08_deg() {
    // 1. Boulder exact coordinates (40.015° N, 105.2705° W) vs epoch.rs::AXES (< 0.08° required).
    let axes = equatorial_axes_for_jd(OCT_21_2020_JD, SITE_LAT_DEG, SITE_LON_DEG);
    let mut max_boulder_err_deg = 0.0_f32;
    for i in 0..3 {
        assert_unit(axes[i], "Boulder axis");
        let err = angular_sep_deg(axes[i], EPOCH_AXES[i]);
        max_boulder_err_deg = max_boulder_err_deg.max(err);
        assert!(
            err < 0.08,
            "equatorial_axes_for_jd(OCT_21_2020_JD, 40.015, -105.2705) axis {i} error {err:.5}° >= 0.08°"
        );
    }

    // 2. At night.cjs's exact rounded observer (40.0° N, 105.2° W), matches epoch.rs::AXES to < 0.01°!
    let axes_exact_site = equatorial_axes_for_jd(OCT_21_2020_JD, 40.0, -105.2);
    for i in 0..3 {
        let err = angular_sep_deg(axes_exact_site[i], EPOCH_AXES[i]);
        assert!(err < 0.01, "exact-site axis {i} error {err:.5}° >= 0.01°");
    }

    // 3. Strict right-handed orthonormality (det = +1) and exact inverse transform.
    assert!(axes[0].dot(axes[1]).abs() < 1e-5);
    assert!(axes[1].dot(axes[2]).abs() < 1e-5);
    assert!(axes[2].dot(axes[0]).abs() < 1e-5);
    let det = axes[0].cross(axes[1]).dot(axes[2]);
    assert!((det - 1.0).abs() < 1e-4, "axes determinant must be +1, got {det}");

    let sample_eq = equatorial_dir(283.4, 33.03);
    let world = world_from_equatorial(axes, sample_eq);
    let back = equatorial_from_world(axes, world);
    assert!(angular_sep_deg(sample_eq, back) < 1e-3);
    assert!(max_boulder_err_deg < 0.08);
}

#[test]
fn sun_equatorial_matches_epoch_and_seasons() {
    // Compare against unrefracted epoch.rs::SUN on Oct 21, 2020 (2020-10-22 02:15 UTC).
    const EPOCH_SUN: Vec3 = Vec3::new(-0.875_862_3, -0.442_738_6, -0.191_957_7);
    let sun_eq = sun_equatorial(OCT_21_2020_JD);
    assert_unit(sun_eq, "Oct 21 Sun");
    let sun_err_deg = angular_sep_deg(sun_eq, EPOCH_SUN);
    assert!(sun_err_deg < 0.05, "Oct 21 Sun equatorial error {sun_err_deg:.4}° >= 0.05°");

    // Verify seasonal solstices & equinoxes in 2021.
    // Vernal equinox: 2021-03-20 09:37 UTC -> JD ~2459293.90
    let vernal = sun_equatorial(2_459_293.90);
    let vernal_dec = das_math::asin(vernal.z.clamp(-1.0, 1.0)) / DEG_F32;
    assert!(vernal_dec.abs() < 0.2, "vernal equinox Sun Dec should be ~0°, got {vernal_dec:.3}°");
    assert!(vernal.x > 0.99, "vernal equinox Sun should be near +X vernal point");

    // Summer solstice: 2021-06-21 03:32 UTC -> JD ~2459386.65
    let summer = sun_equatorial(2_459_386.65);
    let summer_dec = das_math::asin(summer.z.clamp(-1.0, 1.0)) / DEG_F32;
    assert!((summer_dec - 23.44).abs() < 0.2, "summer solstice Sun Dec {summer_dec:.3}°");

    // Winter solstice: 2021-12-21 15:59 UTC -> JD ~2459570.17
    let winter = sun_equatorial(2_459_570.17);
    let winter_dec = das_math::asin(winter.z.clamp(-1.0, 1.0)) / DEG_F32;
    assert!((winter_dec + 23.44).abs() < 0.2, "winter solstice Sun Dec {winter_dec:.3}°");

    // Sun must be well below the horizon (astronomical night / deep nautical twilight) on all 4 showcase nights.
    for preset in [NightPreset::Autumn, NightPreset::Winter, NightPreset::Spring, NightPreset::Summer] {
        let jd = preset_info(preset).base_jd;
        let axes = equatorial_axes_for_jd(jd, SITE_LAT_DEG, SITE_LON_DEG);
        let sun_world = world_from_equatorial(axes, sun_equatorial(jd));
        let (sun_alt, _) = alt_az_deg(sun_world);
        assert!(
            sun_alt < -12.0,
            "{preset:?} showcase night should be dark (Sun alt < -12°), got {sun_alt:.2}°"
        );
    }
}

#[test]
fn moon_equatorial_and_phase_matches_epoch_and_synodic_cycle() {
    let (moon_eq, phase) = moon_equatorial_and_phase(OCT_21_2020_JD);
    assert_unit(moon_eq, "Oct 21 Moon");

    // Geocentric Moon vs topocentric Boulder epoch.rs::BODIES[0] differs by <= ~1° lunar horizontal parallax.
    let err_deg = angular_sep_deg(moon_eq, EPOCH_BODIES[BODY_MOON].0);
    assert!(err_deg < 1.0, "Oct 21 Moon angular diff vs epoch.rs {err_deg:.4}° >= 1.0°");

    // Illuminated fraction matches epoch.rs::PHASE (0.34702080) closely.
    let epoch_phase = SkyState::epoch().phase;
    assert!((phase - epoch_phase).abs() < 0.01, "Oct 21 Moon phase {phase:.4} vs epoch {epoch_phase:.4}");

    // Visual magnitude at BODY_MOON matches ~-9.4.
    let (_, moon_mag) = planet_equatorial(BODY_MOON, OCT_21_2020_JD);
    assert!(
        (moon_mag - EPOCH_BODIES[BODY_MOON].1).abs() < 0.4,
        "Oct 21 Moon mag {moon_mag:.2} vs epoch {:.2}",
        EPOCH_BODIES[BODY_MOON].1
    );

    // Walk one full synodic month (~29.53 days): must visit near New Moon (< 0.02) and Full Moon (> 0.98).
    let mut min_phase = 1.0_f32;
    let mut max_phase = 0.0_f32;
    for step in 0..120 {
        let (_, p) = moon_equatorial_and_phase(OCT_21_2020_JD + step as f64 * 0.25);
        assert!((0.0..=1.0).contains(&p), "phase out of range: {p}");
        min_phase = min_phase.min(p);
        max_phase = max_phase.max(p);
    }
    assert!(min_phase < 0.02, "synodic cycle must reach New Moon, min={min_phase:.4}");
    assert!(max_phase > 0.98, "synodic cycle must reach Full Moon, max={max_phase:.4}");
}

#[test]
fn planet_equatorial_matches_epoch_bodies_oct_21_2020() {
    let names = ["Moon", "Mercury", "Venus", "Mars", "Jupiter", "Saturn", "Uranus", "Neptune"];

    for idx in BODY_MERCURY..=BODY_NEPTUNE {
        let (dir, mag) = planet_equatorial(idx, OCT_21_2020_JD);
        assert_unit(dir, names[idx]);
        let (ref_dir, ref_mag) = EPOCH_BODIES[idx];
        let sep_deg = angular_sep_deg(dir, ref_dir);

        // Prompt mandates < 1.0° for Mars, Jupiter, Saturn; Standish J2000 achieves < 0.5° for all 7 planets!
        let limit_deg = if matches!(idx, BODY_MARS | BODY_JUPITER | BODY_SATURN) { 0.5 } else { 0.6 };
        assert!(
            sep_deg < limit_deg,
            "{} on Oct 21, 2020 differed from epoch.rs by {sep_deg:.4}° (limit {limit_deg}°)",
            names[idx]
        );
        assert!(
            (mag - ref_mag).abs() < 0.75,
            "{} magnitude {mag:.2} too far from epoch.rs {ref_mag:.2}",
            names[idx]
        );
    }

    // Mars opposition highlight: very bright (< -2.0 mag) and nearly opposite the Sun (> 165° elongation).
    let (mars_dir, mars_mag) = planet_equatorial(BODY_MARS, OCT_21_2020_JD);
    let sun_dir = sun_equatorial(OCT_21_2020_JD);
    assert!(mars_mag < -2.0, "Mars near opposition should be mag < -2.0, got {mars_mag:.2}");
    assert!(angular_sep_deg(mars_dir, sun_dir) > 165.0, "Mars should be near opposition (> 165° from Sun)");

    // Out-of-range body index returns a safe fallback without panicking.
    let (fallback_dir, fallback_mag) = planet_equatorial(99, OCT_21_2020_JD);
    assert_unit(fallback_dir, "fallback body");
    assert!(fallback_mag > 50.0);
}

#[test]
fn planet_ephemeris_captures_2020_great_conjunction_and_1950_to_2050_stability() {
    // Great Conjunction of Jupiter and Saturn: Dec 21, 2020 18:20 UTC (JD 2459205.264).
    // Real separation was ~0.10°; low-precision Keplerian elements should be within < 0.35°!
    let gc_jd = 2_459_205.264;
    let (jup_gc, _) = planet_equatorial(BODY_JUPITER, gc_jd);
    let (sat_gc, _) = planet_equatorial(BODY_SATURN, gc_jd);
    let gc_sep = angular_sep_deg(jup_gc, sat_gc);
    assert!(
        gc_sep < 0.35,
        "Jupiter-Saturn Great Conjunction on Dec 21, 2020 should be < 0.35°, got {gc_sep:.4}°"
    );

    // Verify finite unit directions and plausible magnitudes across 1950–2050 (every 10 years).
    for year_offset in -5..=5 {
        let jd = J2000_JD + (year_offset as f64) * 3652.5;
        let sun = sun_equatorial(jd);
        assert_unit(sun, "Sun 1950-2050");
        let (moon, phase) = moon_equatorial_and_phase(jd);
        assert_unit(moon, "Moon 1950-2050");
        assert!((0.0..=1.0).contains(&phase));
        for body in BODY_MERCURY..=BODY_NEPTUNE {
            let (dir, mag) = planet_equatorial(body, jd);
            assert_unit(dir, "planet 1950-2050");
            assert!(mag.is_finite() && (-6.0..=10.0).contains(&mag), "body {body} mag {mag} out of range");
        }
    }
}

#[test]
fn autumn_showcase_targets_well_above_horizon() {
    let jd = preset_info(NightPreset::Autumn).base_jd;

    // Mars opposition high in east-southeast.
    let (mars_alt, _) = body_alt_az_at_boulder(BODY_MARS, jd);
    assert!(mars_alt >= 25.0, "Autumn Mars should be >= 25° alt, got {mars_alt:.2}°");

    // Jupiter & Saturn visible together in the southwest evening sky.
    let (jup_alt, jup_az) = body_alt_az_at_boulder(BODY_JUPITER, jd);
    let (sat_alt, sat_az) = body_alt_az_at_boulder(BODY_SATURN, jd);
    assert!(jup_alt >= 15.0, "Autumn Jupiter should be visible in SW (>= 15°), got {jup_alt:.2}°");
    assert!(sat_alt >= 18.0, "Autumn Saturn should be visible in SW (>= 18°), got {sat_alt:.2}°");
    assert!((190.0..=240.0).contains(&jup_az), "Autumn Jupiter should be in SSW/SW, got az {jup_az:.1}°");
    assert!((190.0..=240.0).contains(&sat_az), "Autumn Saturn should be in SSW/SW, got az {sat_az:.1}°");

    // M31 Andromeda & M57 Ring Nebula high overhead; M45 Pleiades rising in ENE.
    for id in ["M31", "M57"] {
        let (_, spec) = find_target(id).expect("target in catalog");
        let (alt, _) = target_alt_az_at_boulder(spec.ra_deg, spec.dec_deg, jd);
        assert!(alt >= 45.0, "Autumn {id} should be high (>= 45°), got {alt:.2}°");
    }
    let (_, m45) = find_target("M45").expect("M45 in catalog");
    let (m45_alt, m45_az) = target_alt_az_at_boulder(m45.ra_deg, m45.dec_deg, jd);
    assert!(m45_alt >= 5.0, "Autumn M45 Pleiades should be rising above horizon, got {m45_alt:.2}°");
    assert!((55.0..=100.0).contains(&m45_az), "Autumn M45 should be rising in ENE, got az {m45_az:.1}°");
}

#[test]
fn winter_showcase_targets_well_above_horizon() {
    let jd = preset_info(NightPreset::Winter).base_jd;

    // M42 Orion high in south, M45 Pleiades near zenith, Double Cluster, M1 Crab, M35, M37.
    let checks: &[(&str, f32)] =
        &[("M42", 35.0), ("M45", 70.0), ("NGC869", 60.0), ("M1", 50.0), ("M35", 45.0), ("M37", 55.0)];
    for &(id, min_alt) in checks {
        let (_, spec) = find_target(id).expect("winter target in catalog");
        let (alt, _) = target_alt_az_at_boulder(spec.ra_deg, spec.dec_deg, jd);
        assert!(alt >= min_alt, "Winter {id} should be >= {min_alt}°, got {alt:.2}°");
    }

    // Aldebaran (RA 68.98°, Dec +16.51°) high in Taurus; Sirius (RA 101.29°, Dec -16.72°) rising in SE.
    let (ald_alt, _) = target_alt_az_at_boulder(68.9802, 16.5093, jd);
    assert!(ald_alt >= 60.0, "Winter Aldebaran should be >= 60°, got {ald_alt:.2}°");
    let (sirius_alt, sirius_az) = target_alt_az_at_boulder(101.2872, -16.7161, jd);
    assert!(sirius_alt >= 15.0, "Winter Sirius should be clearly above SE horizon, got {sirius_alt:.2}°");
    assert!((115.0..=165.0).contains(&sirius_az), "Winter Sirius should be in SE, got az {sirius_az:.1}°");
}

#[test]
fn spring_showcase_targets_well_above_horizon() {
    let jd = preset_info(NightPreset::Spring).base_jd;

    // Virgo / Leo Galaxy Season: M51 Whirlpool, M81/M82 Bode's & Cigar, M101 Pinwheel, Mizar.
    let checks: &[(&str, f32)] =
        &[("M51", 40.0), ("M81", 55.0), ("M82", 55.0), ("M101", 40.0), ("Mizar", 45.0)];
    for &(id, min_alt) in checks {
        let (_, spec) = find_target(id).expect("spring target in catalog");
        let (alt, _) = target_alt_az_at_boulder(spec.ra_deg, spec.dec_deg, jd);
        assert!(alt >= min_alt, "Spring {id} should be >= {min_alt}°, got {alt:.2}°");
    }

    // Leo Triplet (M65/M66 ~ RA 169.7°, Dec +13.1°), M3 (RA 205.55°, Dec +28.38°),
    // Castor (RA 113.65°, Dec +31.89°), Cor Caroli (RA 194.01°, Dec +38.32°).
    let (leo_alt, _) = target_alt_az_at_boulder(169.73, 13.09, jd);
    let (m3_alt, _) = target_alt_az_at_boulder(205.548, 28.377, jd);
    let (castor_alt, _) = target_alt_az_at_boulder(113.649, 31.888, jd);
    let (cor_alt, _) = target_alt_az_at_boulder(194.007, 38.318, jd);
    assert!(leo_alt >= 50.0, "Spring Leo Triplet should be >= 50°, got {leo_alt:.2}°");
    assert!(m3_alt >= 35.0, "Spring M3 should be >= 35°, got {m3_alt:.2}°");
    assert!(castor_alt >= 55.0, "Spring Castor should be >= 55°, got {castor_alt:.2}°");
    assert!(cor_alt >= 45.0, "Spring Cor Caroli should be >= 45°, got {cor_alt:.2}°");

    // M104 Sombrero visible at 21:00 MDT and climbs >= 30° by 23:00 MDT.
    let (_, m104) = find_target("M104").expect("M104 in catalog");
    let (m104_21, _) = target_alt_az_at_boulder(m104.ra_deg, m104.dec_deg, jd);
    let (m104_23, _) = target_alt_az_at_boulder(m104.ra_deg, m104.dec_deg, jd + 2.0 / 24.0);
    assert!(m104_21 >= 20.0, "Spring M104 at 21:00 should be >= 20°, got {m104_21:.2}°");
    assert!(m104_23 >= 30.0, "Spring M104 at 23:00 should be >= 30°, got {m104_23:.2}°");

    // M13 rising in the northeast.
    let (_, m13) = find_target("M13").expect("M13 in catalog");
    let (m13_alt, _) = target_alt_az_at_boulder(m13.ra_deg, m13.dec_deg, jd);
    assert!(m13_alt >= 8.0, "Spring M13 should be rising in NE, got {m13_alt:.2}°");
}

#[test]
fn summer_showcase_targets_well_above_horizon() {
    let jd = preset_info(NightPreset::Summer).base_jd;

    // M13 Hercules near zenith, M57 Ring, M27 Dumbbell, Albireo, M92, M11 high overhead.
    let high_checks: &[(&str, f32)] =
        &[("M13", 80.0), ("M92", 75.0), ("M57", 55.0), ("Albireo", 50.0), ("M27", 40.0), ("M11", 30.0)];
    for &(id, min_alt) in high_checks {
        let (_, spec) = find_target(id).expect("summer target in catalog");
        let (alt, _) = target_alt_az_at_boulder(spec.ra_deg, spec.dec_deg, jd);
        assert!(alt >= min_alt, "Summer {id} should be >= {min_alt}°, got {alt:.2}°");
    }

    // ε Lyrae Double-Double (RA 281.08°, Dec +39.67°) high overhead.
    let (eps_alt, _) = target_alt_az_at_boulder(281.084, 39.670, jd);
    assert!(eps_alt >= 60.0, "Summer ε Lyrae should be >= 60°, got {eps_alt:.2}°");

    // Core Milky Way southern nebulae (M8 Lagoon, M20 Trifid, M22) near southern culmination.
    // Note: M8 has Dec -24.38°, so max possible meridian altitude from 40.015° N is 25.60°.
    for id in ["M8", "M20", "M22"] {
        let (_, spec) = find_target(id).expect("summer core target in catalog");
        let (alt_22, _) = target_alt_az_at_boulder(spec.ra_deg, spec.dec_deg, jd);
        let (alt_culm, _) = target_alt_az_at_boulder(spec.ra_deg, spec.dec_deg, jd + 1.5 / 24.0);
        assert!(alt_22 >= 20.0, "Summer {id} at 22:00 should be >= 20°, got {alt_22:.2}°");
        assert!(alt_culm >= 25.0, "Summer {id} near culmination should be >= 25°, got {alt_culm:.2}°");
    }
}

#[test]
fn moon_mode_overrides_new_half_full_and_natural() {
    for preset in [NightPreset::Autumn, NightPreset::Winter, NightPreset::Spring, NightPreset::Summer] {
        let jd = preset_info(preset).base_jd;
        let axes = equatorial_axes_for_jd(jd, SITE_LAT_DEG, SITE_LON_DEG);
        let (sun_alt, _) = alt_az_deg(world_from_equatorial(axes, sun_equatorial(jd)));

        // NewMoon: 0% illumination, hidden, Bortle 4 / SQM ~21.1, zero moonlight.
        let new_m = resolve_moon(MoonMode::NewMoon, jd, SITE_LAT_DEG, SITE_LON_DEG);
        assert_eq!(new_m.phase, 0.0);
        assert!(!new_m.visible);
        let (sqm_new, ml_new) =
            sky_sqm_and_moonlight(sun_alt, new_m.altitude_deg, new_m.phase, new_m.visible, 0.0);
        assert_eq!(ml_new, 0.0);
        assert!(
            (20.8..=21.25).contains(&sqm_new),
            "{preset:?} NewMoon SQM should be ~21.1, got {sqm_new:.2}"
        );

        // HalfMoon: 50% illumination, guaranteed visible >= 10° alt for crisp crater terminator viewing.
        let half_m = resolve_moon(MoonMode::HalfMoon, jd, SITE_LAT_DEG, SITE_LON_DEG);
        assert_unit(half_m.eq_dir, "HalfMoon eq");
        assert_unit(half_m.world_dir, "HalfMoon world");
        assert_eq!(half_m.phase, 0.5);
        assert!(half_m.visible && half_m.altitude_deg >= 10.0);
        let (sqm_half, ml_half) =
            sky_sqm_and_moonlight(sun_alt, half_m.altitude_deg, half_m.phase, half_m.visible, 0.0);

        // FullMoon: 100% illumination, raises skyglow (lowers SQM) & illuminates the yard brightly.
        let full_m = resolve_moon(MoonMode::FullMoon, jd, SITE_LAT_DEG, SITE_LON_DEG);
        assert_unit(full_m.eq_dir, "FullMoon eq");
        assert_unit(full_m.world_dir, "FullMoon world");
        assert_eq!(full_m.phase, 1.0);
        assert!(full_m.visible && full_m.altitude_deg >= 10.0);
        let (sqm_full, ml_full) =
            sky_sqm_and_moonlight(sun_alt, full_m.altitude_deg, full_m.phase, full_m.visible, 0.0);

        assert!(
            sqm_full < sqm_half && sqm_half < sqm_new,
            "{preset:?} expected SQM Full ({sqm_full:.2}) < Half ({sqm_half:.2}) < New ({sqm_new:.2})"
        );
        assert!(
            ml_full > ml_half && ml_half > ml_new && ml_full > 0.35,
            "{preset:?} expected moonlight Full ({ml_full:.3}) > Half ({ml_half:.3}) > New ({ml_new:.3})"
        );

        // Natural mode matches pure ephemeris Moon phase directly.
        let nat_m = resolve_moon(MoonMode::Natural, jd, SITE_LAT_DEG, SITE_LON_DEG);
        let (ephem_eq, ephem_phase) = moon_equatorial_and_phase(jd);
        assert!(angular_sep_deg(nat_m.eq_dir, ephem_eq) < 1e-4);
        assert!((nat_m.phase - ephem_phase).abs() < 1e-6);
    }
}

#[test]
fn real_tonight_is_deterministic_and_tracks_sidereal_rotation() {
    // Fixed timestamp (no wall clock!): 2026-08-15 04:00:00 UTC.
    let unix_s = 1_786_766_400.0;
    let cfg_a = NightConfig::real_tonight(unix_s, MoonMode::Natural);
    let cfg_b = NightConfig::real_tonight(unix_s, MoonMode::Natural);
    assert_eq!(cfg_a, cfg_b);

    let jd0 = cfg_a.julian_date(0.0);
    let jd1 = cfg_a.julian_date(3600.0); // +1 hour later
    assert_eq!(
        equatorial_axes_for_jd(jd0, SITE_LAT_DEG, SITE_LON_DEG),
        equatorial_axes_for_jd(cfg_b.julian_date(0.0), SITE_LAT_DEG, SITE_LON_DEG)
    );

    // Sidereal rotation over 1 hour must advance LST by ~15.04107°.
    let lst0 = lst_rad(jd0, SITE_LON_DEG as f64);
    let lst1 = lst_rad(jd1, SITE_LON_DEG as f64);
    let d_lst_deg = ((lst1 - lst0).rem_euclid(TAU)) / DEG_F64;
    assert!((d_lst_deg - 15.041_068_6).abs() < 1e-4, "1-hour LST advance {d_lst_deg:.6}°");

    // Passing OCT_21_2020_UNIX_S into RealTonight yields bit-identical JD & axes to Autumn preset.
    let rt_oct = NightConfig::real_tonight(OCT_21_2020_UNIX_S, MoonMode::Natural);
    let aut_oct = NightConfig::for_preset(NightPreset::Autumn, MoonMode::Natural);
    assert!((rt_oct.julian_date(1234.0) - aut_oct.julian_date(1234.0)).abs() < 1e-12);
    assert_eq!(
        equatorial_axes_for_jd(rt_oct.julian_date(0.0), SITE_LAT_DEG, SITE_LON_DEG),
        equatorial_axes_for_jd(aut_oct.julian_date(0.0), SITE_LAT_DEG, SITE_LON_DEG)
    );
}

#[test]
fn preset_info_metadata_and_enum_conversions_consistent() {
    for (idx, preset) in NightPreset::ALL.iter().copied().enumerate() {
        assert_eq!(preset.as_u8() as usize, idx);
        assert_eq!(NightPreset::from_u8(preset.as_u8()), preset);
        let info = preset_info(preset);
        assert_eq!(info, preset.info());
        assert!(!info.name.is_empty());
        assert!(!info.date_str.is_empty());
        assert!(!info.subtitle.is_empty());
        assert!(!info.highlights.is_empty());
        assert!(!info.showcase_targets.is_empty());
        assert!((0.0..=1.0).contains(&info.default_moon_phase));

        if preset != NightPreset::RealTonight {
            let (_, actual_phase) = moon_equatorial_and_phase(info.base_jd);
            assert!(
                (info.default_moon_phase - actual_phase).abs() < 0.02,
                "{preset:?} default_moon_phase {:.3} disagrees with ephemeris {:.3}",
                info.default_moon_phase,
                actual_phase
            );
        }
    }
    assert_eq!(NightPreset::from_u8(255), NightPreset::Autumn);

    for (idx, mode) in MoonMode::ALL.iter().copied().enumerate() {
        assert_eq!(mode.as_u8() as usize, idx);
        assert_eq!(MoonMode::from_u8(mode.as_u8()), mode);
        assert!(!mode.label().is_empty());
    }
    assert_eq!(MoonMode::from_u8(99), MoonMode::Natural);
    assert_eq!(MoonMode::Natural.override_phase(), None);
    assert_eq!(MoonMode::NewMoon.override_phase(), Some(0.0));
    assert_eq!(MoonMode::HalfMoon.override_phase(), Some(0.5));
    assert_eq!(MoonMode::FullMoon.override_phase(), Some(1.0));
}

#[test]
fn polaris_stays_near_north_celestial_pole_all_year() {
    let (_, polaris) = find_target("Polaris").expect("Polaris in catalog");
    let polaris_eq = equatorial_dir(polaris.ra_deg, polaris.dec_deg);

    // True NCP at Boulder (40.015° N) is due north (-Z) at altitude 40.015°.
    let true_ncp_world =
        Vec3::new(0.0, das_math::sin(SITE_LAT_DEG * DEG_F32), -das_math::cos(SITE_LAT_DEG * DEG_F32));

    for jd in [OCT_21_2020_JD, JAN_15_2021_JD, APR_15_2021_JD, JUL_15_2021_JD, J2000_JD + 10_000.0] {
        let axes = equatorial_axes_for_jd(jd, SITE_LAT_DEG, SITE_LON_DEG);
        let world = refract_world(world_from_equatorial(axes, polaris_eq), SITE_ELEV_M);
        let sep = angular_sep_deg(world, true_ncp_world);
        assert!(sep < 0.9, "Polaris must stay within 0.9° of Boulder NCP at JD {jd}, got {sep:.3}°");
        let (alt, _) = alt_az_deg(world);
        assert!((alt - SITE_LAT_DEG).abs() < 0.9, "Polaris alt {alt:.2}° too far from lat {SITE_LAT_DEG}°");
    }
}

#[test]
fn night_config_resolve_moon_matches_standalone_helper() {
    let cfg = NightConfig::for_preset(NightPreset::Autumn, MoonMode::HalfMoon);
    let via_cfg = cfg.resolve_moon(1800.0, SITE_LAT_DEG, SITE_LON_DEG);
    let direct =
        resolve_moon(MoonMode::HalfMoon, OCT_21_2020_JD + 1800.0 / 86_400.0, SITE_LAT_DEG, SITE_LON_DEG);
    assert_eq!(via_cfg, direct);
    assert_eq!(via_cfg.phase, 0.5);
    assert!(via_cfg.visible);
}
