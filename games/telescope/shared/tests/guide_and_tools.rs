//! Verification suite for the 36-target Field Guide, auto-logbook, and personal observing tools.

use telescope_shared::sky;

#[path = "../src/guide.rs"]
mod guide;
#[path = "../src/tools.rs"]
mod tools;

use das_entity::World;
use das_math::{Quat, Vec3};
use sky::{DEG, Optic, SkyState};
use std::collections::HashSet;

#[test]
fn catalog_has_36_unique_valid_targets_with_expected_category_counts() {
    assert_eq!(guide::TARGETS.len(), 36);

    let mut ids = HashSet::new();
    let mut counts = [0usize; 8];
    for target in &guide::TARGETS {
        assert!(!target.id.is_empty());
        assert!(!target.name.is_empty());
        assert!(!target.subtitle.is_empty());
        assert!(!target.kind.label().is_empty());
        assert!(!target.best_power.is_empty());
        assert!(!target.see.is_empty());
        assert!(ids.insert(target.id), "duplicate target id: {}", target.id);
        assert!(target.radius_deg >= 0.20 && target.radius_deg <= 1.0, "bad radius on {}", target.id);

        if let Some(body) = target.body_index {
            assert!(matches!(body, 0 | 3 | 4 | 5), "unexpected body index {body} on {}", target.id);
        } else {
            assert!((0.0..360.0).contains(&target.ra_deg), "bad RA on {}", target.id);
            assert!((-90.0..=90.0).contains(&target.dec_deg), "bad Dec on {}", target.id);
        }

        let bucket = match target.kind {
            guide::TargetKind::Moon => 0,
            guide::TargetKind::Planet => 1,
            guide::TargetKind::Galaxy => 2,
            guide::TargetKind::Nebula => 3,
            guide::TargetKind::Globular => 4,
            guide::TargetKind::OpenCluster => 5,
            guide::TargetKind::PlanetaryNebula => 6,
            guide::TargetKind::DoubleStar => 7,
        };
        counts[bucket] += 1;
    }

    assert_eq!(
        counts,
        [1, 3, 8, 7, 5, 5, 3, 4],
        "expected 4 solar + 8 gal + 7 neb + 5 glob + 5 open + 3 pn + 4 dbl"
    );
}

#[test]
fn alt_az_and_compass_are_deterministic_and_follow_north_east_south_west() {
    let cases = [
        (Vec3::new(0.0, 0.0, -1.0), 0.0, 0.0, "north", "N"),
        (Vec3::new(1.0, 0.0, 0.0), 0.0, 90.0, "east", "E"),
        (Vec3::new(0.0, 0.0, 1.0), 0.0, 180.0, "south", "S"),
        (Vec3::new(-1.0, 0.0, 0.0), 0.0, 270.0, "west", "W"),
        (Vec3::new(0.0, 1.0, 0.0), 90.0, 0.0, "north", "N"),
    ];
    for (dir, want_alt, want_az, want_full, want_short) in cases {
        let (alt, az) = guide::alt_az_deg(dir);
        assert!((alt - want_alt).abs() < 1e-4, "alt {alt} vs {want_alt}");
        if want_alt < 89.0 {
            assert!((az - want_az).abs() < 1e-4, "az {az} vs {want_az}");
            assert_eq!(guide::compass_text(az), want_full);
            assert_eq!(guide::compass_abbrev(az), want_short);
        }
    }

    assert_eq!(guide::compass_text(112.5), "east-southeast");
    assert_eq!(guide::compass_text(359.5), "north");
    assert_eq!(guide::compass_text(-45.0), "northwest");
    assert_eq!(guide::compass_abbrev(204.0), "SSW");

    assert_eq!(guide::where_text(112.5, 38.2), "38° up · east-southeast");
    assert_eq!(guide::where_text(180.0, -4.0), "below horizon");
    assert_eq!(guide::where_text(90.0, 0.0), "below horizon");
}

#[test]
fn epoch_sky_has_moon_planets_m31_m45_up_and_m42_rises_after_three_hours() {
    let epoch = SkyState::epoch();

    for id in ["Moon", "Jupiter", "Saturn", "Mars", "M31", "M45", "Polaris"] {
        let (_, spec) = guide::find_target(id).expect("target exists");
        let dir = guide::target_direction(spec, &epoch);
        assert!((dir.length() - 1.0).abs() < 1e-4, "{id} direction not unit");
        let (alt, _az) = guide::alt_az_deg(dir);
        assert!(
            alt > guide::MIN_LOG_ALT_DEG,
            "{id} should be clearly above horizon (> 5°) at epoch, got {alt:.2}°"
        );
    }

    // M42 Orion Nebula is below the eastern horizon at 20:15 MDT and rises cleanly after +3 hours.
    let (_, m42) = guide::find_target("M42").expect("M42 exists");
    let (alt_start, _) = guide::alt_az_deg(guide::target_direction(m42, &epoch));
    assert!(alt_start < 0.0, "M42 should start below horizon at 20:15 MDT, got {alt_start:.2}°");

    let mut elapsed = 0.0_f32;
    tools::advance_night(&mut elapsed, 180);
    assert_eq!(elapsed, 10_800.0);

    let later = SkyState::at(f64::from(elapsed), 0.0, 1.0);
    let (alt_later, az_later) = guide::alt_az_deg(guide::target_direction(m42, &later));
    assert!(alt_later > 0.0, "M42 should rise cleanly above horizon after +3h, got {alt_later:.2}°");
    assert!(az_later > 80.0 && az_later < 140.0, "M42 should rise in the east-southeast, got {az_later:.1}°");

    // One more hour (+4h total, 00:15 MDT) lifts M42 well above the 5° auto-log threshold.
    tools::advance_night(&mut elapsed, 60);
    let midnight_sky = SkyState::at(f64::from(elapsed), 0.0, 1.0);
    let m42_dir = guide::target_direction(m42, &midnight_sky);
    let (alt_midnight, _) = guide::alt_az_deg(m42_dir);
    assert!(alt_midnight > 10.0, "M42 should climb above 10° by +4h, got {alt_midnight:.2}°");
    let mut mask = 0u64;
    let (m42_idx, _) = guide::find_target("M42").expect("M42 index");
    assert_eq!(guide::check_logged(m42_dir, 3.0, &midnight_sky, &mut mask), Some(m42_idx));
}

#[test]
fn check_logged_enforces_focus_centering_altitude_and_no_double_trigger() {
    let sky = SkyState::epoch();
    let (saturn_idx, saturn) = guide::find_target("Saturn").expect("Saturn exists");
    let saturn_dir = guide::target_direction(saturn, &sky);
    let mut mask = 0u64;

    // Magnified optic check helper matches specification.
    assert!(!guide::is_magnified_optic(Optic::Eye));
    assert!(guide::is_magnified_optic(Optic::Finder));
    assert!(guide::is_magnified_optic(Optic::Plossl));
    assert!(guide::is_magnified_optic(Optic::Plossl9));

    // Fails when defocused (> 12 arcsec).
    assert_eq!(guide::check_logged(saturn_dir, 12.5, &sky, &mut mask), None);
    assert_eq!(mask, 0);

    // Fails when aimed off-center (2 degrees away from Saturn's 0.25° radius).
    let off_axis = Quat::around(Vec3::Y, 2.0 * DEG).turn(saturn_dir);
    assert_eq!(guide::check_logged(off_axis, 2.0, &sky, &mut mask), None);
    assert_eq!(mask, 0);

    // Fails for a target below 5° altitude (M42 at epoch).
    let (_, m42) = guide::find_target("M42").expect("M42 exists");
    let m42_dir = guide::target_direction(m42, &sky);
    assert_eq!(guide::check_logged(m42_dir, 0.0, &sky, &mut mask), None);
    assert_eq!(mask, 0);

    // Succeeds when centered and sharp (defocus <= 12 arcsec), setting Saturn's bit.
    assert_eq!(guide::check_logged(saturn_dir, 12.0, &sky, &mut mask), Some(saturn_idx));
    assert_ne!(mask & (1u64 << saturn_idx), 0);

    // Never double-triggers once logged.
    assert_eq!(guide::check_logged(saturn_dir, 0.0, &sky, &mut mask), None);
    assert_eq!(mask.count_ones(), 1);
}

#[test]
fn field_tools_headlamp_cycle_exposure_stray_and_logbook() {
    let mut world = World::new();
    tools::register(&mut world);
    let entity = world.spawn((tools::FieldTools::default(),));
    let mut ft = *world.get::<tools::FieldTools>(entity).expect("FieldTools attached");

    assert!(!ft.headlamp_owned);
    assert_eq!(ft.headlamp_mode, tools::HEADLAMP_OFF);
    assert_eq!(ft.selected_target, tools::NO_TARGET);
    assert_eq!(ft.logged_count(), 0);

    // Cycling before picking up the headlamp from the shed does nothing.
    ft.cycle_headlamp();
    assert_eq!(ft.headlamp_mode, tools::HEADLAMP_OFF);
    assert_eq!(ft.headlamp_white_exposure(), 0.0);
    assert_eq!(ft.headlamp_stray(), 0.0);

    // Pick up headlamp: cycles off -> red -> white -> off.
    ft.take_headlamp();
    assert!(ft.headlamp_owned);

    ft.cycle_headlamp();
    assert_eq!(ft.headlamp_mode, tools::HEADLAMP_RED);
    assert_eq!(ft.headlamp_white_exposure(), 0.0);
    assert_eq!(ft.headlamp_stray(), 0.0);

    ft.cycle_headlamp();
    assert_eq!(ft.headlamp_mode, tools::HEADLAMP_WHITE);
    assert!((ft.headlamp_white_exposure() - 0.90).abs() < 1e-6);
    assert!((ft.headlamp_stray() - 0.18).abs() < 1e-6);

    ft.cycle_headlamp();
    assert_eq!(ft.headlamp_mode, tools::HEADLAMP_OFF);
    assert_eq!(ft.headlamp_white_exposure(), 0.0);
    assert_eq!(ft.headlamp_stray(), 0.0);

    // Hanging headlamp back up while white turns it off immediately.
    ft.cycle_headlamp(); // red
    ft.cycle_headlamp(); // white
    assert_eq!(ft.headlamp_label(), "white");
    ft.hang_headlamp();
    assert!(!ft.headlamp_owned);
    assert_eq!(ft.headlamp_mode, tools::HEADLAMP_OFF);
    assert_eq!(ft.headlamp_label(), "not worn");
    assert_eq!(ft.headlamp_white_exposure(), 0.0);
    assert_eq!(ft.headlamp_stray(), 0.0);
    ft.toggle_headlamp_owned();
    assert!(ft.headlamp_owned);
    assert_eq!(ft.headlamp_label(), "off");
    ft.toggle_headlamp_owned();
    assert!(!ft.headlamp_owned);

    // Laser and Field Guide toggles.
    assert!(!ft.laser_on && !ft.guide_open);
    assert!(ft.toggle_laser());
    assert!(ft.laser_on);
    assert!(!ft.toggle_laser());
    assert!(ft.toggle_guide());
    assert!(ft.guide_open);
    assert!(!ft.toggle_guide());

    // Bitmask across both logged_lo (< 32) and logged_hi (>= 32).
    assert!(ft.set_logged(0));
    assert!(ft.is_logged(0));
    assert!(!ft.set_logged(0));
    assert!(ft.set_logged(35));
    assert!(ft.is_logged(35));
    assert!(!ft.set_logged(35));
    assert!(!ft.set_logged(36)); // out of range
    assert!(!ft.is_logged(36));
    assert_eq!(ft.logged_count(), 2);
    assert_eq!(ft.logged_lo, 1);
    assert_eq!(ft.logged_hi, 1 << 3);
    assert_eq!(ft.logged_mask(), (1u64 << 0) | (1u64 << 35));

    // Target selection, laser direction, and check_and_log integration.
    let sky = SkyState::epoch();
    let (m31_idx, m31) = guide::find_target("M31").expect("M31 exists");
    ft.select_target(Some(m31_idx));
    assert_eq!(ft.selected_index(), Some(m31_idx));
    assert_eq!(ft.selected_spec().map(|s| s.id), Some("M31"));
    let m31_dir = guide::target_direction(m31, &sky);
    let beam = ft.laser_direction(Vec3::new(0.0, 0.0, -1.0), &sky);
    assert!((beam - m31_dir).length() < 1e-5);
    assert_eq!(ft.check_and_log(m31_dir, 4.0, &sky), Some(m31_idx));
    assert!(ft.is_logged(m31_idx));
    assert_eq!(ft.logged_count(), 3);
    assert_eq!(ft.check_and_log(m31_dir, 0.0, &sky), None);

    // Clearing selection falls back to look_dir.
    ft.select_target(None);
    assert_eq!(ft.selected_target, tools::NO_TARGET);
    let fallback = ft.laser_direction(Vec3::new(0.0, 0.0, 1.0), &sky);
    assert!((fallback - Vec3::new(0.0, 0.0, 1.0)).length() < 1e-5);
    const { assert!(tools::SHED_HEADLAMP_HOOK.x > 6.0) };
}

#[test]
fn clock_and_watch_readout_wrap_cleanly_across_midnight() {
    assert_eq!(guide::simulated_clock_text(0.0), "20:15 MDT");
    assert_eq!(guide::simulated_clock_text(27.0 * 60.0), "20:42 MDT");
    assert_eq!(guide::simulated_clock_text(3.0 * 3600.0 + 45.0 * 60.0), "00:00 MDT");
    assert_eq!(guide::simulated_clock_text(4.0 * 3600.0 + 12.0 * 60.0), "00:27 MDT");
    assert_eq!(guide::simulated_clock_text(-60.0), "20:14 MDT");

    // Facing 204° (SSW): right-handed yaw about +Y is -204° in radians.
    let yaw_ssw = -204.0 * DEG;
    assert_eq!(
        tools::watch_readout(27.0 * 60.0, yaw_ssw, 20.8, 0.78, 2),
        "20:42 MDT · Facing SSW (204°) · SQM 20.8 · Eyes 78% · 2 lights still on"
    );

    // Past midnight, facing due south (PLAYER_SPAWN_YAW = PI), all lights off.
    assert_eq!(
        tools::watch_readout(4.0 * 3600.0, std::f32::consts::PI, 21.1, 1.0, 0),
        "00:15 MDT · Facing S (180°) · SQM 21.1 · Eyes 100% · All lights off"
    );

    // Singular light wording.
    assert_eq!(
        tools::watch_readout(0.0, 0.0, 19.5, 0.25, 1),
        "20:15 MDT · Facing N (0°) · SQM 19.5 · Eyes 25% · 1 light still on"
    );
}

#[test]
fn advance_night_supports_presets_and_caps_before_dawn() {
    assert_eq!(tools::WAIT_MINUTES, [15, 60, 180]);

    let mut elapsed = 0.0_f32;
    for minutes in tools::WAIT_MINUTES {
        tools::advance_night(&mut elapsed, minutes);
    }
    assert_eq!(elapsed, (15 + 60 + 180) as f32 * 60.0);

    // Repeated large jumps cap cleanly before dawn twilight.
    for _ in 0..10 {
        tools::advance_night(&mut elapsed, 180);
    }
    assert_eq!(elapsed, tools::MAX_NIGHT_ELAPSED_S);
    assert_eq!(guide::simulated_clock_text(elapsed), "05:45 MDT");

    let before_dawn = SkyState::at(f64::from(elapsed), 0.0, 1.0);
    let (sun_alt, _) = guide::alt_az_deg(before_dawn.sun);
    assert!(sun_alt < -12.0, "capped night clock should stay before nautical dawn, got sun {sun_alt:.2}°");
}
