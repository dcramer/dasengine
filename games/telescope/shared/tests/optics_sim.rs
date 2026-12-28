//! Standalone deterministic verification suite for the beyond-parity optical and mechanical
//! observatory physics module (`optics_sim.rs`).

#[allow(dead_code)]
#[path = "../src/optics_sim.rs"]
mod optics_sim;

use das_entity::{Audience, Component, World, read_component, write_component};
use das_math::{Quat, Vec3, acos, cos, exp};
use optics_sim::{
    COLLIM_TOLERANCE_ARCMIN, DEC_BALANCE_TOLERANCE_NM, DEC_SLIDE_MAX_M, DEC_SLIDE_MIN_M, DEG, EYEPIECE_9,
    EYEPIECE_32, FILTER_MOON, FILTER_NONE, FILTER_UHC, FINDER_ALIGN_TOLERANCE_ARCMIN, GOTO_ABORTED,
    GOTO_ARRIVED, GOTO_IDLE, GOTO_OBSTRUCTED, GOTO_SLEW_RATE_DEG_S, GOTO_SLEWING, INIT_FINDER_ERR_DEG,
    LOCK_SCREWS_TOTAL, RigOptics, SHED_WARM_DELTA_C, THERMAL_TAU_S, TUBE_BIG_TUB_8, TUBE_LARKSPUR_80,
    airmass, check_tripod_clash, filter_effect, filter_focus_shift_mm, register, seeing_arcsec,
    shortest_angle_diff,
};
use std::f32::consts::TAU;

#[test]
fn finder_alignment_thumbscrews_offset_and_knock_disturbance() {
    let mut opt = RigOptics::default();

    // Fresh finder starts ~0.75° (45') off-axis — well outside the < 4.0' aligned window.
    assert!((opt.finder_error_arcmin() - INIT_FINDER_ERR_DEG * 60.0).abs() < 1e-3);
    assert!(!opt.is_finder_aligned());

    // Optical-axis quaternion shifts tube pointing cleanly by the exact finder error angle.
    let tube_turn = Quat::around(Vec3::Y, -1.2) * Quat::around(Vec3::X, 0.55);
    let finder_turn = opt.apply_finder_offset(tube_turn);
    let sep_rad = acos(tube_turn.forward().dot(finder_turn.forward()).clamp(-1.0, 1.0));
    assert!((sep_rad - opt.finder_error_rad()).abs() < 1e-3, "sep {sep_rad} vs {}", opt.finder_error_rad());

    // Coarse thumbscrews pull alignment close, then fine screws bring error cleanly < 4.0'.
    opt.adjust_finder(-6.0, 4.0, false);
    assert!(
        opt.finder_error_arcmin() < 6.0,
        "expected <6' after coarse, got {:.2}'",
        opt.finder_error_arcmin()
    );
    opt.adjust_finder(0.0, 3.0, true);
    assert!(
        opt.is_finder_aligned(),
        "expected aligned < {FINDER_ALIGN_TOLERANCE_ARCMIN}', got {:.2}'",
        opt.finder_error_arcmin()
    );

    // Zeroing error makes apply_finder_offset an exact identity on tube_turn.
    opt.finder_x_rad = 0.0;
    opt.finder_y_rad = 0.0;
    let exact = opt.apply_finder_offset(tube_turn);
    assert!(tube_turn.forward().dot(exact.forward()) > 0.999_999);

    // Hard knock disturbs an aligned finder off-axis; fitting a new finder also misaligns 0.75°.
    opt.knock_finder(42, 1.0);
    assert!(!opt.is_finder_aligned(), "severity 1.0 knock must throw finder off alignment");
    assert!(opt.finder_error_arcmin() >= 20.0);

    opt.fit_finder(99);
    assert!((opt.finder_error_arcmin() - 45.0).abs() < 1e-2);
}

#[test]
fn newtonian_collimation_coma_blur_sharpens_to_zero_while_refractor_unaffected() {
    let mut opt = RigOptics::equilibrated();
    assert!(opt.is_collimated());
    assert_eq!(opt.collimation_blur_arcsec(TUBE_BIG_TUB_8), 0.0);
    assert_eq!(opt.collimation_blur_arcsec(TUBE_LARKSPUR_80), 0.0);

    // Knock disturbs Big Tub 8 mirrors, producing visible coma blur and off-center donut.
    opt.knock_collimation(777, 1.2);
    assert!(!opt.is_collimated());
    let err0 = opt.collim_error_arcmin();
    assert!(err0 > 5.0, "expected significant mirror knock >5', got {err0:.2}'");

    let newt_blur = opt.collimation_blur_arcsec(TUBE_BIG_TUB_8);
    assert!(newt_blur > 3.0, "miscollimated Newtonian must show coma blur >3\", got {newt_blur:.2}\"");
    let (dx, dy) = opt.collimation_donut_offset(TUBE_BIG_TUB_8);
    assert!((dx * dx + dy * dy).sqrt() > 0.15);

    // Larkspur 80 ED refractor is factory-collimated and completely unaffected.
    assert_eq!(opt.collimation_blur_arcsec(TUBE_LARKSPUR_80), 0.0);
    assert_eq!(opt.collimation_donut_offset(TUBE_LARKSPUR_80), (0.0, 0.0));

    // Turn collimation screws (R + WASD) monotonically until < 0.8' -> coma blur sharpens to 0".
    let mut prev_blur = newt_blur;
    for _ in 0..40 {
        if opt.is_collimated() {
            break;
        }
        let step_x = -opt.collim_x_arcmin.signum();
        let step_y = -opt.collim_y_arcmin.signum();
        let fine = opt.collim_error_arcmin() < 2.5;
        opt.adjust_collimation(step_x, step_y, fine);
        let blur = opt.collimation_blur_arcsec(TUBE_BIG_TUB_8);
        assert!(blur <= prev_blur + 1e-4, "blur should decrease monotonically: {blur} vs {prev_blur}");
        prev_blur = blur;
    }
    assert!(
        opt.collim_error_arcmin() < COLLIM_TOLERANCE_ARCMIN,
        "failed to collimate: {:.2}'",
        opt.collim_error_arcmin()
    );
    assert!(opt.is_collimated());
    assert_eq!(opt.collimation_blur_arcsec(TUBE_BIG_TUB_8), 0.0);
}

#[test]
fn dec_saddle_balance_lock_screws_bump_and_tripod_clash() {
    let mut opt = RigOptics::default();

    // Bare Larkspur 80 starts objective-heavy (+torque) at neutral slide.
    let bare_nm = opt.dec_torque_nm(TUBE_LARKSPUR_80, false, false, false, false);
    assert!(bare_nm > 0.5, "bare refractor should be front-heavy, got {bare_nm:.3} N·m");
    assert!(!opt.is_dec_balanced(TUBE_LARKSPUR_80, false, false, false, false));

    // Slide tube back in Vixen dovetail to balance bare tube cleanly.
    let ideal_bare = RigOptics::ideal_dec_slide_m(TUBE_LARKSPUR_80, false, false, false, false);
    opt.slide_saddle(ideal_bare, false);
    assert!(opt.is_dec_balanced(TUBE_LARKSPUR_80, false, false, false, false));

    // Adding an eyepiece + 2× Barlow shifts torque decisively negative (eyepiece-heavy).
    let loaded_nm = opt.dec_torque_nm(TUBE_LARKSPUR_80, false, true, true, false);
    assert!(
        loaded_nm < -DEC_BALANCE_TOLERANCE_NM,
        "eyepiece + Barlow must make balanced refractor eyepiece-heavy, got {loaded_nm:.3} N·m"
    );
    assert!(!opt.is_dec_balanced(TUBE_LARKSPUR_80, false, true, true, false));

    // Slide saddle forward smoothly to restore DEC balance within ±0.18 N·m.
    let ideal_loaded = RigOptics::ideal_dec_slide_m(TUBE_LARKSPUR_80, false, true, true, false);
    opt.slide_saddle((ideal_loaded - opt.dec_slide_m) / 0.2, true);
    assert!(opt.is_dec_balanced(TUBE_LARKSPUR_80, false, true, true, false));
    assert!(opt.dec_torque_nm(TUBE_LARKSPUR_80, false, true, true, false).abs() < 1e-4);

    // Newtonian (Big Tub 8) focuser is near the front mouth, so eyepiece + Barlow shifts torque positive.
    opt.dec_slide_m = 0.0;
    let dob_bare = opt.dec_torque_nm(TUBE_BIG_TUB_8, false, false, false, false);
    let dob_loaded = opt.dec_torque_nm(TUBE_BIG_TUB_8, true, true, true, false);
    assert!(dob_loaded > dob_bare + 2.0, "Newtonian front accessories should shift torque positive");

    // Saddle clamps strictly to -0.08..=0.08 m.
    assert_eq!(opt.slide_saddle(1.0, false), DEC_SLIDE_MAX_M);
    assert_eq!(opt.slide_saddle(-1.0, false), DEC_SLIDE_MIN_M);

    // Four under-mount lock screws (0..=4) and loose-screw mount slip.
    assert_eq!(opt.screws_tight(), 0);
    assert!(!opt.are_screws_tight());
    let (slip_az, slip_alt) = opt.apply_loose_screw_slip(101);
    assert!(slip_az.abs() > 0.5 && slip_alt.abs() > 0.2);
    assert!(opt.polar_bump_error_deg() > 0.5);

    for expected in 1..=LOCK_SCREWS_TOTAL {
        assert_eq!(opt.tighten_screw(), expected);
    }
    assert_eq!(opt.tighten_screw(), LOCK_SCREWS_TOTAL);
    assert!(opt.are_screws_tight());
    assert_eq!(opt.apply_loose_screw_slip(202), (0.0, 0.0));
    assert_eq!(opt.loosen_screw(), 3);
    assert!(!opt.are_screws_tight());

    // Tripod bump below threshold is ignored; walking bump shifts polar error & cancels GoTo.
    opt.clear_polar_bump();
    opt.plug_goto(true);
    assert!(opt.start_slew(1.0, 0.7, 0.0, 1));
    assert_eq!(opt.apply_tripod_bump(0.3), (0.0, 0.0));
    assert!(opt.goto_active);
    let (baz, balt) = opt.apply_tripod_bump(1.8);
    assert!(baz > 0.2 && balt < -0.1);
    assert!(opt.polar_bump_error_deg() > 0.25);
    assert!(!opt.goto_active);

    // Tripod-leg clash: steep southern meridian & zenith collide on EQ, clear at moderate altitudes
    // and clear on alt-az/Dobsonian mounts.
    assert!(check_tripod_clash(180.0 * DEG, 76.0 * DEG, true), "steep southern meridian must clash");
    assert!(check_tripod_clash(180.0 * DEG, 86.0 * DEG, true), "near-zenith meridian must clash");
    assert!(!check_tripod_clash(180.0 * DEG, 42.0 * DEG, true), "moderate southern alt must be clear");
    assert!(!check_tripod_clash(90.0 * DEG, 45.0 * DEG, true), "moderate eastern alt must be clear");
    assert!(!check_tripod_clash(180.0 * DEG, 76.0 * DEG, false), "alt-az/Dob must not tripod-clash");
}

#[test]
fn eyepiece_filters_persist_across_swaps_and_match_optical_profiles() {
    let mut opt = RigOptics::default();

    // Unfiltered baseline.
    let none = filter_effect(FILTER_NONE);
    assert_eq!(none.moon_transmission, 1.0);
    assert_eq!(none.star_transmission, 1.0);
    assert_eq!(none.sky_glow_transmission, 1.0);
    assert_eq!(none.nebula_contrast_boost, 1.0);
    assert_eq!(filter_focus_shift_mm(FILTER_NONE), 0.0);

    // Screw Moon filter onto 9 mm and UHC filter onto 32 mm; each stays on its eyepiece.
    assert!(opt.set_filter(EYEPIECE_9, FILTER_MOON));
    assert!(opt.set_filter(EYEPIECE_32, FILTER_UHC));
    assert_eq!(opt.filter_for(EYEPIECE_9), FILTER_MOON);
    assert_eq!(opt.filter_for(EYEPIECE_32), FILTER_UHC);

    // Moon filter (ND25): cuts lunar glare to 0.25×.
    let moon = opt.active_filter_effect(EYEPIECE_9);
    assert_eq!(moon.moon_transmission, 0.25);
    assert_eq!(filter_focus_shift_mm(FILTER_MOON), 0.15);

    // UHC Nebula filter: cuts sky glow to 0.22×, dims stars to 0.55×, boosts nebulae 2.6× with teal tint.
    let uhc = opt.active_filter_effect(EYEPIECE_32);
    assert_eq!(uhc.sky_glow_transmission, 0.22);
    assert_eq!(uhc.star_transmission, 0.55);
    assert_eq!(uhc.nebula_contrast_boost, 2.6);
    assert!(uhc.tint.y > uhc.tint.x && uhc.tint.z > uhc.tint.x, "UHC should have teal-cyan tint");

    // Moving the single physical UHC filter onto 9 mm automatically unthreads it from 32 mm.
    assert!(opt.set_filter(EYEPIECE_9, FILTER_UHC));
    assert_eq!(opt.filter_for(EYEPIECE_9), FILTER_UHC);
    assert_eq!(opt.filter_for(EYEPIECE_32), FILTER_NONE);
    assert!(!opt.set_filter(EYEPIECE_9, 99));
}

#[test]
fn thermal_cooldown_decays_exponentially_and_dew_builds_and_clears() {
    let mut opt = RigOptics::default();
    assert_eq!(opt.mirror_delta_c, SHED_WARM_DELTA_C);
    assert_eq!(opt.dew_fraction, 0.0);
    assert_eq!(opt.dew_contrast_factor(), 1.0);

    let warm_thermal = opt.thermal_seeing_arcsec();
    let warm_seeing = opt.total_seeing_arcsec(75.0 * DEG, TUBE_LARKSPUR_80);
    assert!(warm_thermal > 1.5, "warm shed mirror must add tube currents, got {warm_thermal:.2}\"");

    // Outdoors for one time constant (180 s): ΔT drops to 6.5 * e^-1 and seeing improves.
    opt.tick_environment(THERMAL_TAU_S, true, false);
    let expected_dt = SHED_WARM_DELTA_C * exp(-1.0);
    assert!(
        (opt.mirror_delta_c - expected_dt).abs() < 1e-4,
        "expected {expected_dt:.4}°C after tau, got {:.4}°C",
        opt.mirror_delta_c
    );
    assert!(opt.thermal_seeing_arcsec() < warm_thermal * 0.4);
    assert!(opt.total_seeing_arcsec(75.0 * DEG, TUBE_LARKSPUR_80) < warm_seeing);

    // Leaving the dust cap OFF outdoors for 1.5 hours builds noticeable dew haze.
    for _ in 0..54 {
        opt.tick_environment(100.0, true, false);
    }
    assert!(opt.mirror_delta_c < 1e-4, "mirror should be thermally equilibrated after 1.5 h");
    assert!(
        opt.dew_fraction > 0.65 && opt.dew_fraction <= 1.0,
        "expected dew >0.65, got {}",
        opt.dew_fraction
    );
    let hazy_contrast = opt.dew_contrast_factor();
    assert!(hazy_contrast < 0.60, "dew haze must lower contrast, got {hazy_contrast:.3}");

    // Putting dust cap on outdoors clears dew slowly; bringing indoors clears dew rapidly & warms mirror.
    let before_cap = opt.dew_fraction;
    opt.tick_environment(120.0, true, true);
    assert!(opt.dew_fraction < before_cap, "capping outdoors must reduce dew");

    opt.tick_environment(240.0, false, true);
    assert_eq!(opt.dew_fraction, 0.0, "warming indoors must completely clear dew");
    assert_eq!(opt.dew_contrast_factor(), 1.0);
    assert!(opt.mirror_delta_c > 3.5, "mirror should re-warm indoors toward +6.5°C");
}

#[test]
fn atmospheric_seeing_worsens_predictably_at_low_altitude_vs_zenith() {
    let zenith_air = airmass(90.0 * DEG);
    let high_air = airmass(80.0 * DEG);
    let low_air = airmass(10.0 * DEG);
    assert!((zenith_air - 1.0).abs() < 1e-5);
    assert!(low_air > 5.0 * high_air);

    let see_80 = seeing_arcsec(80.0 * DEG, 0.0);
    let see_45 = seeing_arcsec(45.0 * DEG, 0.0);
    let see_10 = seeing_arcsec(10.0 * DEG, 0.0);
    let see_horizon = seeing_arcsec(2.0 * DEG, 0.0);

    assert!((see_80 - 0.91).abs() < 0.05, "expected ~0.9\" at 80°, got {see_80:.2}\"");
    assert!(see_45 > see_80 && see_10 > see_45, "seeing must worsen monotonically toward horizon");
    assert!(see_10 > 2.2 && see_10 < 3.0, "expected ~2.4\" at 10°, got {see_10:.2}\"");
    assert!((2.7..=3.3).contains(&see_horizon), "expected ~2.9\" near horizon, got {see_horizon:.2}\"");

    // Warm mirror currents further degrade seeing at any altitude.
    let see_80_warm = seeing_arcsec(80.0 * DEG, SHED_WARM_DELTA_C);
    assert!(see_80_warm > see_80 + 0.8);
}

#[test]
fn goto_hand_controller_slews_shortest_arc_with_polar_error_realism() {
    let mut opt = RigOptics::equilibrated();
    assert!(!opt.goto_plugged && !opt.goto_active);

    // Cannot slew while unplugged.
    assert!(!opt.start_slew(10.0 * DEG, 45.0 * DEG, 0.0, 1));
    opt.plug_goto(true);

    // Poor polar alignment (3.8°) misses the target by > 1.5° (outside a 9 mm eyepiece FOV!).
    let target_az = 10.0 * DEG;
    let target_alt = 45.0 * DEG;
    assert!(opt.start_slew(target_az, target_alt, 3.8, 12345));
    let miss_az = shortest_angle_diff(target_az, opt.goto_target_az) * cos(target_alt);
    let miss_alt = opt.goto_target_alt - target_alt;
    let miss_deg = (miss_az * miss_az + miss_alt * miss_alt).sqrt() / DEG;
    assert!(miss_deg > 1.5, "poor polar alignment should miss 9 mm FOV (>1.5°), got {miss_deg:.2}°");

    // Cancel and start with exact polar alignment (0.0°): nails target dead-center across 0°/360° seam.
    assert_eq!(opt.goto_status, GOTO_SLEWING);
    opt.cancel_slew();
    assert!(!opt.goto_active);
    assert_eq!(opt.goto_status, GOTO_ABORTED);
    assert!(opt.start_slew(target_az, target_alt, 0.0, 12345));
    assert_eq!(opt.goto_status, GOTO_SLEWING);
    assert!(shortest_angle_diff(opt.goto_target_az, target_az).abs() < 1e-6);
    assert!((opt.goto_target_alt - target_alt).abs() < 1e-6);

    // Start at az = 350°, alt = 45°: shortest arc to 10° is +20° (2.5 s at 8°/s), NOT -340°.
    let mut az = 350.0 * DEG;
    let mut alt = 45.0 * DEG;
    let (az1, alt1, arrived1) = opt.step_slew(az, alt, 1.0);
    assert!(!arrived1);
    assert_eq!(opt.goto_status, GOTO_SLEWING);
    assert!((az1 / DEG - (350.0 + GOTO_SLEW_RATE_DEG_S)).abs() < 1e-3, "got {:.2}°", az1 / DEG);
    assert!((alt1 - alt).abs() < 1e-5);
    az = az1;
    alt = alt1;

    // Crosses 360° -> 0° cleanly and arrives at 2.5 s total.
    let (az2, _, arrived2) = opt.step_slew(az, alt, 1.0);
    assert!(!arrived2);
    assert!((az2 / DEG - 6.0).abs() < 1e-3, "expected 6°, got {:.2}°", az2 / DEG);

    let (az3, alt3, arrived3) = opt.step_slew(az2, alt, 0.55);
    assert!(arrived3);
    assert!(!opt.goto_active);
    assert_eq!(opt.goto_status, GOTO_ARRIVED);
    assert!(shortest_angle_diff(az3, target_az).abs() < 1e-5);
    assert!((alt3 - target_alt).abs() < 1e-5);
    assert!((0.0..TAU).contains(&az3));

    // Halting on a tripod-leg obstruction transitions strictly to GOTO_OBSTRUCTED (not GOTO_ARRIVED).
    assert!(opt.start_slew(180.0 * DEG, 78.0 * DEG, 0.0, 5));
    assert!(opt.goto_active);
    assert_eq!(opt.goto_status, GOTO_SLEWING);
    opt.halt_goto_obstructed();
    assert!(!opt.goto_active);
    assert_eq!(opt.goto_status, GOTO_OBSTRUCTED);
    assert!(opt.goto_obstructed());
    assert!(!opt.goto_aborted());
    assert_ne!(opt.goto_status, GOTO_ARRIVED);

    // Unplugging cancels an active slew cleanly to GOTO_ABORTED, and unplugging while idle resets to GOTO_IDLE.
    assert!(opt.start_slew(120.0 * DEG, 30.0 * DEG, 0.05, 7));
    assert!(opt.goto_active);
    assert_eq!(opt.goto_status, GOTO_SLEWING);
    opt.plug_goto(false);
    assert!(!opt.goto_active);
    assert_eq!(opt.goto_status, GOTO_ABORTED);
    assert!(opt.goto_aborted());
    assert!(!opt.goto_obstructed());
    opt.plug_goto(true);
    opt.plug_goto(false);
    assert_eq!(opt.goto_status, GOTO_IDLE);
}

#[test]
fn rig_optics_registers_replicates_and_is_bitwise_deterministic() {
    assert_eq!(RigOptics::INFO.audience, Audience::Nearby);
    let mut world = World::new();
    register(&mut world);

    let simulate = || {
        let mut o = RigOptics::default();
        o.fit_finder(55);
        o.adjust_finder(-3.0, 2.0, false);
        o.knock_collimation(77, 0.9);
        o.adjust_collimation(-2.0, 1.0, false);
        o.slide_saddle(-0.025, false);
        o.tighten_screw();
        o.tighten_screw();
        let slip = o.apply_loose_screw_slip(88);
        let bump = o.apply_tripod_bump(1.4);
        o.set_filter(EYEPIECE_32, FILTER_UHC);
        o.set_filter(EYEPIECE_9, FILTER_MOON);
        o.tick_environment(240.0, true, false);
        o.plug_goto(true);
        o.start_slew(15.0 * DEG, 50.0 * DEG, 0.12, 99);
        let step = o.step_slew(355.0 * DEG, 40.0 * DEG, 1.25);
        let status = o.optics_status(TUBE_BIG_TUB_8, 50.0 * DEG);
        (o, slip, bump, step, status)
    };

    let run_a = simulate();
    let run_b = simulate();
    assert_eq!(run_a, run_b, "RigOptics simulation must be bitwise deterministic");

    // Round-trip through World storage and wire serialization (`das_entity`).
    let entity = world.spawn((run_a.0,));
    let stored = *world.get::<RigOptics>(entity).expect("RigOptics stored in World");
    assert_eq!(stored, run_a.0);

    let mut bytes = vec![0u8; size_of::<RigOptics>()];
    write_component(&mut bytes, stored);
    let decoded = read_component::<RigOptics>(&bytes).expect("RigOptics wire decode");
    assert_eq!(decoded, stored);
}

#[test]
fn three_rear_collimation_knobs_steer_along_120_degree_vectors() {
    use optics_sim::{COLLIM_KNOB_COUNT, COLLIM_KNOB_MAX_STEPS, COLLIM_KNOB_STEP_ARCMIN};

    let mut o = RigOptics::default();
    assert_eq!(o.collim_knob_steps_array(), [0, 0, 0]);
    for i in 0..COLLIM_KNOB_COUNT {
        assert_eq!(o.collim_knob_steps(i), 0);
        assert_eq!(o.collim_knob_turns(i), 0.0);
    }

    // Knob 0 (0°): CW shifts +X by COLLIM_KNOB_STEP_ARCMIN.
    assert!(o.turn_collim_knob(0, true));
    assert_eq!(o.collim_knob_steps(0), 1);
    assert!((o.collim_knob_turns(0) - 0.125).abs() < 1e-6);
    assert!((o.collim_x_arcmin - COLLIM_KNOB_STEP_ARCMIN).abs() < 1e-4);
    assert!(o.collim_y_arcmin.abs() < 1e-4);

    // Turning Knob 1 (120°) and Knob 2 (240°) CW equally cancels tilt (piston-only motion)!
    assert!(o.turn_collim_knob(1, true));
    assert!(o.turn_collim_knob(2, true));
    assert_eq!(o.collim_knob_steps_array(), [1, 1, 1]);
    assert!(o.collim_error_arcmin() < 1e-4, "equal turns on all 3 knobs must cancel tilt");

    // Reversing Knob 1 CCW restores exact opposite 120° vector.
    assert!(o.turn_collim_knob(1, false));
    assert_eq!(o.collim_knob_steps(1), 0);
    assert!(o.collim_x_arcmin > 0.0 && o.collim_y_arcmin < 0.0);

    // Clamps cleanly at ±COLLIM_KNOB_MAX_STEPS.
    for _ in 0..40 {
        o.turn_collim_knob(0, true);
    }
    assert_eq!(o.collim_knob_steps(0), COLLIM_KNOB_MAX_STEPS);
    assert!(!o.turn_collim_knob(0, true));
}

#[test]
fn collim_knob_stud_seats_inside_rear_plate_and_rotates_clockwise() {
    use das_math::{Quat, Vec3};
    use telescope_shared::items::{COLLIM_KNOB_REAR_Z_M, collim_knob_local_pos, collim_knob_pose_on_tube};

    const DOB_REAR_PLATE_Z_M: f32 = 0.5680;
    const STUD_LEN_M: f32 = 0.018;

    assert!((COLLIM_KNOB_REAR_Z_M - 0.5735).abs() < 1e-6);

    // Across the full ±4 turn travel range, the 18 mm stud must penetrate solidly inside
    // Big Tub 8's rear mirror cell plate (Z <= 0.5680) with zero floating gap!
    for turns in [-4.0_f32, -3.0, -1.0, 0.0, 1.0, 3.0, 4.0] {
        for idx in 0..3 {
            let local = collim_knob_local_pos(idx, turns);
            let stud_tip_z = local.z - STUD_LEN_M;
            assert!(
                stud_tip_z <= DOB_REAR_PLATE_Z_M - 0.005,
                "knob {idx} at {turns} turns: stud tip Z={stud_tip_z:.4} must penetrate >= 5 mm inside rear plate {DOB_REAR_PLATE_Z_M}"
            );
            assert!(
                local.z >= DOB_REAR_PLATE_Z_M,
                "knob {idx} collar Z={:.4} must stay proud of rear plate {DOB_REAR_PLATE_Z_M}",
                local.z
            );
        }
    }

    // Facing the rear mirror cell (looking along -Z toward front of tube, +Y up, +X right),
    // pressing E (+1/8 turn CW) must rotate a 12 o'clock (+Y) index mark CLOCKWISE toward +X (1:30),
    // and pressing X (-1/8 turn CCW) must rotate it COUNTERCLOCKWISE toward -X (10:30)!
    let pose_0 = collim_knob_pose_on_tube(Vec3::ZERO, Quat::NONE, 0, 0.0);
    let pose_cw = collim_knob_pose_on_tube(Vec3::ZERO, Quat::NONE, 0, 0.125);
    let pose_ccw = collim_knob_pose_on_tube(Vec3::ZERO, Quat::NONE, 0, -0.125);

    let mark_0 = pose_0.turn.turn(Vec3::Y);
    let mark_cw = pose_cw.turn.turn(Vec3::Y);
    let mark_ccw = pose_ccw.turn.turn(Vec3::Y);

    assert!((mark_0 - Vec3::Y).length() < 1e-5);
    assert!(
        mark_cw.x > 0.70 && mark_cw.y > 0.70,
        "CW (+1/8 turn) facing rear cell must move +Y index mark to +X/+Y (1:30), got {mark_cw:?}"
    );
    assert!(
        mark_ccw.x < -0.70 && mark_ccw.y > 0.70,
        "CCW (-1/8 turn) facing rear cell must move +Y index mark to -X/+Y (10:30), got {mark_ccw:?}"
    );
}
