//! Standalone deterministic verification suite for the tactile equatorial mount setup physics
//! module (`eq_sim.rs`).

#[allow(dead_code)]
#[path = "../src/eq_sim.rs"]
mod eq_sim;

use das_entity::{Audience, Component, World};
use das_math::Vec3;
use eq_sim::{
    BALANCE_TOLERANCE_NM, CW_DEFAULT_POS_M, CW_MAX_POS_M, CW_MIN_POS_M, EqSetup, GRASS_INIT_LEVEL_X_DEG,
    GRASS_INIT_LEVEL_Z_DEG, LARKSPUR_MASS_KG, LEVEL_MAX_TILT_DEG, LEVEL_RETICLE_MAX_DEG, LEVEL_TOLERANCE_DEG,
    PATIO_INIT_LEVEL_X_DEG, PATIO_INIT_LEVEL_Z_DEG, POLAR_ALIGN_TOLERANCE_DEG, POLARIS_NCP_OFFSET_DEG,
    POLARIS_RA_RAD, RA_STOP_RAD, SIDEREAL_ARCSEC_PER_MIN, SIDEREAL_RAD_PER_SEC, is_on_patio, register,
};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

#[test]
fn component_registers_and_replicates_to_nearby() {
    assert_eq!(EqSetup::INFO.audience, Audience::Nearby);
    let mut world = World::new();
    register(&mut world);
    let eq = world.spawn((EqSetup::on_grass(),));
    let stored = world.get::<EqSetup>(eq).expect("EqSetup attached");
    assert_eq!(stored.level_x_deg, GRASS_INIT_LEVEL_X_DEG);
    assert_eq!(stored.level_z_deg, GRASS_INIT_LEVEL_Z_DEG);
    assert_eq!(stored.cw_pos, CW_DEFAULT_POS_M);
    assert!(!stored.ra_locked && !stored.dec_locked && !stored.saddle_locked);
}

#[test]
fn tripod_starts_tilted_on_grass_and_levels_into_green_bullseye() {
    let grass_pos = Vec3::new(4.2, 0.0, 3.1);
    let patio_pos = Vec3::new(1.2, 0.035, -0.8);
    assert!(!is_on_patio(grass_pos));
    assert!(is_on_patio(patio_pos));

    // Flat stone patio starts already inside the ±0.5° green bullseye.
    let patio_eq = EqSetup::placed_at(patio_pos);
    assert_eq!(patio_eq.level_x_deg, PATIO_INIT_LEVEL_X_DEG);
    assert_eq!(patio_eq.level_z_deg, PATIO_INIT_LEVEL_Z_DEG);
    assert!(patio_eq.is_level(), "patio tilt {:.2}° should be within ±0.5°", patio_eq.tilt_deg());
    let (pbx, pbz) = patio_eq.bubble_offset();
    let patio_r = (pbx * pbx + pbz * pbz).sqrt();
    assert!(patio_r <= LEVEL_TOLERANCE_DEG / LEVEL_RETICLE_MAX_DEG + 1e-5);

    // Uneven grass starts noticeably tilted (+2.4°, -1.8° -> 3.0° combined) and outside bullseye.
    let mut eq = EqSetup::placed_at(grass_pos);
    assert!(!eq.is_level());
    assert!((eq.tilt_deg() - 3.0).abs() < 1e-4);
    let (bx0, bz0) = eq.bubble_offset();
    assert!(bx0.abs() <= 1.0 && bz0.abs() <= 1.0);
    assert!((bx0 * bx0 + bz0 * bz0).sqrt() > 0.8);
    assert!(eq.setup_status(LARKSPUR_MASS_KG, 1).contains("Level tripod"));

    // Coarse trim brings tilt to the edge of the bullseye, then fine trim centers it cleanly.
    eq.trim_level(-2.0, 1.5, false);
    assert!((eq.level_x_deg - 0.4).abs() < 1e-4);
    assert!((eq.level_z_deg - (-0.3)).abs() < 1e-4);
    assert!((eq.tilt_deg() - 0.5).abs() < 1e-4);

    eq.trim_level(-2.0, 2.0, true);
    assert!(eq.is_level(), "fine trim should place bubble inside ±0.5°, got {:.3}°", eq.tilt_deg());
    assert!(eq.tilt_deg() < 0.15, "fine trim should center bubble, got {:.3}°", eq.tilt_deg());
    let (bx1, bz1) = eq.bubble_offset();
    assert!((bx1 * bx1 + bz1 * bz1).sqrt() < 0.05);

    // Extreme trim clamps cleanly to mechanical leg travel & unit bubble radius.
    let mut extreme = EqSetup::on_grass();
    extreme.trim_level(20.0, -20.0, false);
    assert!((extreme.tilt_deg() - LEVEL_MAX_TILT_DEG).abs() < 1e-4);
    let (ex, ez) = extreme.bubble_offset();
    assert!((ex * ex + ez * ez).sqrt() <= 1.0 + 1e-5);

    // Re-placing onto flat stone patio resets tilt cleanly.
    extreme.reset_on_surface(true);
    assert!(extreme.is_level());
    extreme.reset_on_surface(false);
    assert!(!extreme.is_level());
}

#[test]
fn counterweight_slide_finds_larkspur_balance_and_unlocked_mount_sags_toward_heavy_side() {
    let mut eq = EqSetup::on_patio();
    let tube_mass = LARKSPUR_MASS_KG;

    // Without any counterweight, Larkspur 80 is strongly tube-heavy.
    assert_eq!(EqSetup::ideal_cw_pos(tube_mass, 0), CW_MIN_POS_M);
    let no_cw_nm = eq.ra_imbalance_nm(tube_mass, 0);
    assert!(no_cw_nm > 4.0, "expected >4 N·m without CW, got {no_cw_nm}");
    assert!(eq.setup_status(tube_mass, 0).contains("Add 5 kg counterweight"));

    // At default 0.07 m with 1×5 kg CW, Larkspur 80 starts tube-heavy (~+1.4 N·m).
    let init_nm = eq.ra_imbalance_nm(tube_mass, 1);
    assert!((init_nm - 1.354).abs() < 0.05, "expected ~+1.4 N·m initially, got {init_nm:.3}");
    assert!(!eq.is_balanced(tube_mass, 1));
    assert_eq!(eq.setup_status(tube_mass, 1), "Slide counterweight out — tube-heavy (+1.4 N·m)");

    // Unlocked & tube-heavy -> gravity sags RA angle positively (tube drops).
    let mut sag_tube = eq;
    for _ in 0..60 {
        sag_tube.tick_balance_drift(1.0 / 60.0, tube_mass, 1);
    }
    assert!(
        sag_tube.ra_angle_rad > 0.30 && sag_tube.ra_angle_rad <= RA_STOP_RAD,
        "tube-heavy unlocked mount should sag positively, got {:.3} rad",
        sag_tube.ra_angle_rad
    );
    assert!(sag_tube.ra_vel_rad_s > 0.0 || sag_tube.ra_angle_rad > 1.0);

    // Sliding counterweight far out (CW_MAX_POS_M) makes it strongly counterweight-heavy -> flops negatively.
    let mut sag_cw = eq;
    assert_eq!(sag_cw.slide_cw(0.50), CW_MAX_POS_M);
    assert!(sag_cw.ra_imbalance_nm(tube_mass, 1) < -4.0);
    assert!(sag_cw.setup_status(tube_mass, 1).contains("Slide counterweight in — counterweight-heavy"));
    let delta_cw = sag_cw.tick_balance_drift(0.6, tube_mass, 1);
    assert!(delta_cw < -0.35, "CW-heavy unlocked mount should flop negatively, got {delta_cw:.3}");
    assert!(sag_cw.ra_angle_rad < -0.35);

    // Sliding to exact neutral balance point for Larkspur 80 (3.2 kg) zeroes torque & stops sag!
    let neutral = EqSetup::ideal_cw_pos(tube_mass, 1);
    assert!(neutral > CW_MIN_POS_M && neutral < CW_MAX_POS_M, "neutral {neutral} out of bar range");
    eq.set_cw_pos(neutral);
    assert!(eq.ra_imbalance_nm(tube_mass, 1).abs() < 1e-4);
    assert!(eq.is_balanced(tube_mass, 1));

    // With accessories (+0.6 kg eyepiece/barlow/finder), inertia grows and ideal CW shifts outward.
    let loaded_mass = tube_mass + 0.6;
    assert!(EqSetup::ideal_cw_pos(loaded_mass, 1) > neutral);
    assert!(eq.ra_inertia_kg_m2(loaded_mass, 1) > eq.ra_inertia_kg_m2(tube_mass, 1));

    // Balanced mount holds completely steady even with RA clutch unlocked!
    let d_balanced = eq.tick_balance_drift(2.0, tube_mass, 1);
    assert_eq!(d_balanced, 0.0);
    assert_eq!(eq.ra_angle_rad, 0.0);
    assert_eq!(eq.ra_vel_rad_s, 0.0);

    // Confirm boundary: just inside ±0.35 N·m is balanced; clearly outside is unbalanced.
    eq.set_cw_pos(neutral + 0.005);
    assert!(eq.ra_imbalance_nm(tube_mass, 1).abs() <= BALANCE_TOLERANCE_NM);
    assert!(eq.is_balanced(tube_mass, 1));
    eq.set_cw_pos(neutral + 0.025);
    assert!(!eq.is_balanced(tube_mass, 1));
}

#[test]
fn locking_clutches_holds_tube_steady_and_engages_sidereal_tracking() {
    let mut eq = EqSetup::on_patio();
    // Leave mount intentionally unbalanced (+1.4 N·m) and check clutch lock behavior.
    assert!(!eq.clutches_locked());
    assert!(!eq.is_tracking_engaged());

    // Unlocked: no sidereal tracking (full 902.5"/min uncompensated sky drift) and tick_sidereal is 0.
    assert_eq!(eq.tick_sidereal(60.0), 0.0);
    let (untracked_ra, untracked_dec) = eq.effective_sky_drift_arcsec_per_min();
    assert!((untracked_ra - SIDEREAL_ARCSEC_PER_MIN).abs() < 1e-3);
    assert_eq!(untracked_dec, 0.0);

    // Let it start sagging slightly while unlocked, then lock clutches!
    let sag = eq.tick_balance_drift(0.25, LARKSPUR_MASS_KG, 1);
    assert!(sag > 0.0 && eq.ra_vel_rad_s > 0.0);
    let angle_at_lock = eq.ra_angle_rad;

    eq.lock_clutches();
    assert!(eq.clutches_locked());
    assert!(eq.is_tracking_engaged());
    assert_eq!(eq.ra_vel_rad_s, 0.0);

    // Locked clutches hold the unbalanced tube rock steady against gravity flop.
    assert_eq!(eq.tick_balance_drift(2.0, LARKSPUR_MASS_KG, 1), 0.0);
    assert_eq!(eq.ra_angle_rad, angle_at_lock);
    assert_eq!(eq.ra_vel_rad_s, 0.0);

    // Sidereal worm drive now steps smoothly at Earth's exact sidereal rate!
    let step_60s = eq.tick_sidereal(60.0);
    let expected = -SIDEREAL_RAD_PER_SEC * 60.0;
    assert!((step_60s - expected).abs() < 1e-6, "got {step_60s}, expected {expected}");
    assert!((eq.ra_angle_rad - (angle_at_lock + expected)).abs() < 1e-6);

    // Unlocking disengages tracking again and status reflects partial lock states cleanly.
    eq.set_cw_pos(EqSetup::ideal_cw_pos(LARKSPUR_MASS_KG, 1));
    assert_eq!(eq.setup_status(LARKSPUR_MASS_KG, 1), "Lock dovetail saddle clamp");
    eq.set_saddle_locked(true);
    eq.unlock_clutches();
    assert!(!eq.is_tracking_engaged());
    assert!(eq.setup_status(LARKSPUR_MASS_KG, 1).contains("Lock RA & Dec clutches"));
    eq.ra_locked = true;
    assert!(eq.setup_status(LARKSPUR_MASS_KG, 1).contains("Lock Dec clutch"));
    eq.ra_locked = false;
    eq.dec_locked = true;
    assert!(eq.setup_status(LARKSPUR_MASS_KG, 1).contains("Lock RA clutch"));
}

#[test]
fn polar_scope_alignment_cuts_drift_below_one_arcsec_per_min_and_centers_polaris_on_ring() {
    // 1. Tripod tilt on grass worsens initial polar alignment error; leveling reduces it to ~3.8°.
    let mut eq = EqSetup::on_grass();
    let grass_err = eq.polar_error_deg();
    assert!(grass_err > 5.0, "unleveled grass polar error should exceed 5°, got {grass_err:.2}°");

    // Level the tripod to dead-zero.
    eq.trim_level(-GRASS_INIT_LEVEL_X_DEG, -GRASS_INIT_LEVEL_Z_DEG, false);
    assert!(eq.tilt_deg() < 1e-4);
    let leveled_err = eq.polar_error_deg();
    assert!(
        (leveled_err - 3.8).abs() < 0.15,
        "leveled initial polar error should be ~3.8°, got {leveled_err:.2}°"
    );
    assert!(leveled_err < grass_err);
    assert!(!eq.is_polar_aligned());

    // Unaligned drift must exceed 30 arcsec/min.
    let unaligned_drift = eq.tracking_drift_magnitude();
    assert!(
        unaligned_drift > 30.0,
        "unaligned tracking drift should be >30\"/min, got {unaligned_drift:.1}\"/min"
    );

    // 2. Polaris reticle ring rotates cleanly at exact 0.66° radius with Local Sidereal Time.
    for quarter in 0..4 {
        let lst = POLARIS_RA_RAD + quarter as f32 * FRAC_PI_2;
        let (rx, ry) = EqSetup::polaris_ring_target(lst);
        let r = (rx * rx + ry * ry).sqrt();
        assert!((r - POLARIS_NCP_OFFSET_DEG).abs() < 1e-5, "ring radius {r} != 0.66°");
    }
    // At upper culmination (LST == RA_Polaris), Polaris sits directly above NCP at (0, +0.66°).
    let (ux, uy) = EqSetup::polaris_ring_target(POLARIS_RA_RAD);
    assert!(ux.abs() < 1e-5 && (uy - POLARIS_NCP_OFFSET_DEG).abs() < 1e-5);
    // At lower culmination (+12 h = +π), Polaris sits directly below NCP at (0, -0.66°).
    let (lx, ly) = EqSetup::polaris_ring_target(POLARIS_RA_RAD + PI);
    assert!(lx.abs() < 1e-5 && (ly + POLARIS_NCP_OFFSET_DEG).abs() < 1e-5);

    // Before alignment, Polaris is far off the hour-angle target circle.
    let lst = POLARIS_RA_RAD + 1.15;
    let target = EqSetup::polaris_ring_target(lst);
    let dist_to_target = |s: &EqSetup| {
        let (px, py) = s.polaris_reticle_offset(lst);
        let dx = px - target.0;
        let dy = py - target.1;
        (dx * dx + dy * dy).sqrt()
    };
    let start_dist = dist_to_target(&eq);
    assert!(start_dist > 3.5, "unaligned Polaris should be >3.5° from ring target, got {start_dist:.2}°");

    // 3. Turn azimuth & altitude knobs step-by-step and confirm smooth monotonic convergence!
    let mut prev_dist = start_dist;
    for _ in 0..7 {
        eq.adjust_polar(-1.0, -0.6, false);
        let d = dist_to_target(&eq);
        assert!(d < prev_dist, "Polaris should move monotonically toward ring: {d:.3}° vs {prev_dist:.3}°");
        prev_dist = d;
    }
    // Fine-adjust remaining error down to ~0.04° (< 0.15° threshold and < 1 arcsec/min drift!).
    eq.adjust_polar(-eq.polar_az_err_deg / 0.05 + 0.6, -eq.polar_alt_err_deg / 0.05, true);

    let final_err = eq.polar_error_deg();
    assert!(final_err < POLAR_ALIGN_TOLERANCE_DEG, "expected <0.15°, got {final_err:.3}°");
    assert!(eq.is_polar_aligned());

    let final_dist = dist_to_target(&eq);
    assert!(final_dist < 0.05, "Polaris should sit right on hour-angle circle, off by {final_dist:.4}°");

    let (ra_drift, dec_drift) = eq.tracking_drift_arcsec_per_min();
    let aligned_drift = eq.tracking_drift_magnitude();
    assert!(
        aligned_drift < 1.0,
        "polar-aligned drift must be <1\"/min, got {aligned_drift:.3}\"/min (ra={ra_drift:.3}, dec={dec_drift:.3})"
    );
    // Over 10 minutes at <1"/min, total drift is <10" (dead-center in a 9 mm eyepiece!).
    assert!(aligned_drift * 10.0 < 10.0);

    // 4. Complete full setup and verify HUD summary string and effective sky drift.
    eq.set_cw_pos(EqSetup::ideal_cw_pos(LARKSPUR_MASS_KG, 1));
    eq.set_saddle_locked(true);
    eq.lock_clutches();
    assert!(eq.is_setup_complete(LARKSPUR_MASS_KG, 1));
    assert_eq!(eq.effective_sky_drift_arcsec_per_min(), (ra_drift, dec_drift));

    let hud = eq.setup_status(LARKSPUR_MASS_KG, 1);
    assert!(
        hud.starts_with("Level ✓ · Balanced ✓ · Clutches locked · Polar error "),
        "unexpected complete HUD status: {hud}"
    );
    // Check LST rotation stays locked on the 0.66° ring across a full 24-hour sidereal cycle.
    for step in 0..8 {
        let t = step as f32 * (TAU / 8.0);
        let (px, py) = eq.polaris_reticle_offset(t);
        let (tx, ty) = EqSetup::polaris_ring_target(t);
        let sep = ((px - tx) * (px - tx) + (py - ty) * (py - ty)).sqrt();
        assert!(sep < 0.06, "Polaris left ring at step {step}: sep={sep:.4}°");
    }
}

#[test]
fn setup_physics_is_bitwise_deterministic() {
    let run = || {
        let mut eq = EqSetup::on_grass();
        eq.trim_level(-2.2, 1.7, false);
        eq.trim_level(-1.0, 0.5, true);
        eq.slide_cw(0.08);
        for _ in 0..40 {
            eq.tick_balance_drift(1.0 / 60.0, LARKSPUR_MASS_KG, 1);
        }
        eq.set_cw_pos(EqSetup::ideal_cw_pos(LARKSPUR_MASS_KG, 1));
        eq.set_saddle_locked(true);
        eq.lock_clutches();
        eq.adjust_polar(-7.0, -4.5, false);
        eq.adjust_polar(-6.0, -3.0, true);
        eq.tick_sidereal(120.0);
        (
            eq,
            eq.bubble_offset(),
            eq.ra_imbalance_nm(LARKSPUR_MASS_KG, 1),
            eq.polaris_reticle_offset(2.1),
            eq.tracking_drift_arcsec_per_min(),
        )
    };
    let a = run();
    let b = run();
    assert_eq!(a, b, "EqSetup simulation must be bitwise deterministic across runs");
}

#[test]
fn unlocked_ra_and_dec_sag_are_smoothly_damped_capped_and_bounce_free() {
    use eq_sim::{DEC_SAG_MAX_RAD, RA_MAX_VEL_RAD_S};

    // Heavy CW imbalance must never exceed RA_MAX_VEL_RAD_S and settles smoothly near -90° equilibrium.
    let mut eq = EqSetup::on_patio();
    eq.set_cw_pos(CW_MAX_POS_M);
    for _ in 0..240 {
        eq.tick_balance_drift(1.0 / 60.0, LARKSPUR_MASS_KG, 1);
        assert!(
            eq.ra_vel_rad_s.abs() <= RA_MAX_VEL_RAD_S + 1e-5,
            "RA angular speed exceeded cap: {}",
            eq.ra_vel_rad_s
        );
        assert!(eq.ra_angle_rad.abs() <= RA_STOP_RAD + 1e-5);
    }
    assert!(
        (eq.ra_angle_rad + FRAC_PI_2).abs() < 0.12,
        "heavily CW-heavy mount should settle smoothly near -90° equilibrium, got {}",
        eq.ra_angle_rad
    );

    // Hitting the mechanical stop at ±RA_STOP_RAD clamps cleanly with zero elastic bounce.
    let mut stop_eq = EqSetup::on_patio();
    stop_eq.ra_angle_rad = -(RA_STOP_RAD - 0.02);
    stop_eq.ra_vel_rad_s = -RA_MAX_VEL_RAD_S;
    stop_eq.tick_balance_drift(0.1, LARKSPUR_MASS_KG, 1);
    assert!((stop_eq.ra_angle_rad + RA_STOP_RAD).abs() < 1e-5);
    assert_eq!(stop_eq.ra_vel_rad_s, 0.0, "RA stop must have zero elastic bounce");

    // Unlocked DEC sags smoothly under front-heavy torque, respects DEC_SAG_MAX_RAD, and settles back to 0 when balanced.
    let mut dec_eq = EqSetup::on_patio();
    for _ in 0..60 {
        dec_eq.tick_dec_balance_drift(1.0 / 60.0, 0.80, true);
    }
    assert!(
        dec_eq.dec_angle_rad < -0.25 && dec_eq.dec_angle_rad >= -DEC_SAG_MAX_RAD - 1e-5,
        "front-heavy DEC should sag smoothly within stop, got {}",
        dec_eq.dec_angle_rad
    );
    // Balancing DEC torque to 0.05 N·m gently settles dec_angle_rad back to 0.0 in balance mode.
    for _ in 0..240 {
        dec_eq.tick_dec_balance_drift(1.0 / 60.0, 0.05, true);
    }
    assert!(dec_eq.dec_angle_rad.abs() < 1e-3, "balanced DEC must settle to 0, got {}", dec_eq.dec_angle_rad);

    // Locked DEC clutch prevents all DEC sag.
    dec_eq.lock_clutches();
    assert_eq!(dec_eq.tick_dec_balance_drift(1.0, 1.5, true), 0.0);
}

#[test]
fn three_stage_polar_alignment_rough_north_latitude_and_bolt_stops() {
    use eq_sim::{LAT_MAX_DEG, LAT_MIN_DEG, POLAR_BOLT_AZ_LIMIT_DEG, ROUGH_POLAR_AZ_ERR_DEG, SITE_LAT_DEG};

    let mut eq = EqSetup::on_patio();
    eq.level_x_deg = 0.0;
    eq.level_z_deg = 0.0;
    eq.set_rough_unaligned();

    // Fresh mounted EQ head starts 42° East of North (042° NE) at 31.0° latitude with bolt_az_deg = 0.
    assert!((eq.azimuth_deg() - ROUGH_POLAR_AZ_ERR_DEG).abs() < 1e-4);
    assert!((eq.rough_az_deg() - 42.0).abs() < 1e-4);
    assert!((eq.bolt_az_deg - 0.0).abs() < 1e-4);
    assert!((eq.heading_deg() - 42.0).abs() < 1e-4);
    assert!((eq.latitude_deg() - 31.0).abs() < 1e-3);
    assert!(!eq.is_rough_north_set());
    assert!(!eq.is_latitude_set());
    assert!(!eq.at_az_bolt_stop());

    // Skipping Stage 1 and cranking fine azimuth bolts in Stage 3 hits the -8° mechanical stop!
    let hit = eq.adjust_polar_bolt_deg(-20.0, 0.0);
    assert!(hit, "exceeding ±8° fine azimuth bolt travel must report stop");
    assert!((eq.bolt_az_deg + POLAR_BOLT_AZ_LIMIT_DEG).abs() < 1e-4);
    assert!((eq.azimuth_deg() - 34.0).abs() < 1e-4, "42° - 8° = 34° remaining error");
    assert!(eq.at_az_bolt_stop());
    assert!(!eq.is_polar_aligned());

    // Stage 1: Rough North swings total azimuth smoothly to 0° and resets bolt_az_deg = 0.0!
    eq.adjust_rough_az_deg(-33.5);
    assert_eq!(eq.bolt_az_deg, 0.0, "Stage 1 Rough North must reset fine bolt_az_deg");
    assert!((eq.azimuth_deg() - 0.5).abs() < 1e-4);
    assert!((eq.rough_az_deg() - 0.5).abs() < 1e-4);
    assert!(eq.is_rough_north_set());
    assert!(!eq.at_az_bolt_stop());

    // Stage 2: Side latitude dial cranks across 15°..=68° and stops cleanly at both mechanical limits.
    eq.adjust_latitude_deg(-30.0);
    assert!((eq.latitude_deg() - LAT_MIN_DEG).abs() < 1e-4);
    eq.adjust_latitude_deg(80.0);
    assert!((eq.latitude_deg() - LAT_MAX_DEG).abs() < 1e-4);
    eq.set_latitude_deg(40.2);
    assert!((eq.latitude_deg() - 40.2).abs() < 1e-4);
    assert!(eq.is_latitude_set());

    // Stage 3: Fine polar scope bolts now easily center Polaris (< 0.15°) well inside ±14° stops!
    let hit_fine = eq.adjust_polar_bolt_deg(-0.5, SITE_LAT_DEG - 40.2);
    assert!(!hit_fine);
    assert!((eq.bolt_az_deg + 0.5).abs() < 1e-4);
    assert!(!eq.at_az_bolt_stop());
    assert!(eq.polar_error_deg() < 0.02, "got {:.4}°", eq.polar_error_deg());
    assert!(eq.is_polar_aligned());
}

#[test]
fn latitude_tolerance_accepts_39_000_through_41_000_without_rounding_ambiguity() {
    assert!((eq_sim::LAT_STAGE_TOLERANCE_DEG - 1.05).abs() < 1e-6);

    let mut eq = EqSetup::on_patio();
    eq.level_x_deg = 0.0;
    eq.level_z_deg = 0.0;
    for lat in [39.000_f32, 39.015, 40.000, 40.015, 41.000] {
        eq.set_latitude_deg(lat);
        assert!(
            eq.is_latitude_set(),
            "latitude {lat:.3}° must pass is_latitude_set() cleanly with ±1.05° tolerance"
        );
    }
    for lat in [38.800_f32, 41.200] {
        eq.set_latitude_deg(lat);
        assert!(!eq.is_latitude_set(), "latitude {lat:.3}° outside ±1.05° must fail");
    }
}

#[test]
fn second_order_ra_and_dec_pendulum_inertia_stiction_cushioned_stops_and_lock_zeroing() {
    use eq_sim::{DEC_BALANCE_TOLERANCE_NM, DEC_MAX_VEL_RAD_S, DEC_SAG_MAX_RAD, RA_MAX_VEL_RAD_S};
    use std::mem::size_of;

    // Zero-padding repr(C) component size with dec_vel_rad_s added (10 f32s + 3 bools + 1 u8 = 44 B).
    assert_eq!(size_of::<EqSetup>(), 44);
    assert_eq!(EqSetup::on_patio().dec_vel_rad_s, 0.0);

    // 1. DEC moment of inertia scales physically with optical tube mass (Meridian 8 > Larkspur 80).
    let base = EqSetup::on_patio();
    let i_lark = base.dec_inertia_kg_m2(LARKSPUR_MASS_KG);
    let i_meridian = base.dec_inertia_kg_m2(5.7);
    assert!(i_lark > 0.20 && i_meridian > i_lark, "I_lark={i_lark}, I_meridian={i_meridian}");

    // 2. Genuine 2nd-order DEC acceleration from rest: velocity ramps smoothly from 0 under gravity,
    //    heavier tube accelerates slower under equal torque, and cushions smoothly to stop with zero bounce.
    let mut light = EqSetup::on_patio();
    let mut heavy = EqSetup::on_patio();
    let mut dec_vels = Vec::new();
    for _ in 0..8 {
        light.tick_dec_balance_drift_with_mass(1.0 / 60.0, 0.85, LARKSPUR_MASS_KG, false);
        heavy.tick_dec_balance_drift_with_mass(1.0 / 60.0, 0.85, 5.7, false);
        dec_vels.push(light.dec_vel_rad_s.abs());
    }
    assert!(
        dec_vels[0] > 0.0
            && dec_vels[0] < dec_vels[1]
            && dec_vels[1] < dec_vels[2]
            && dec_vels[2] < dec_vels[3],
        "2nd-order DEC velocity must ramp smoothly from rest, got {dec_vels:?}"
    );
    assert!(
        heavy.dec_vel_rad_s.abs() < light.dec_vel_rad_s.abs(),
        "heavier tube (higher I_dec) must accelerate more slowly under identical torque: heavy={} light={}",
        heavy.dec_vel_rad_s,
        light.dec_vel_rad_s
    );
    for _ in 0..240 {
        light.tick_dec_balance_drift_with_mass(1.0 / 60.0, 0.85, LARKSPUR_MASS_KG, false);
        assert!(light.dec_vel_rad_s.abs() <= DEC_MAX_VEL_RAD_S + 1e-5);
        assert!(light.dec_angle_rad.abs() <= DEC_SAG_MAX_RAD + 1e-5);
    }
    assert!(
        (light.dec_angle_rad + DEC_SAG_MAX_RAD).abs() < 0.02 && light.dec_vel_rad_s.abs() < 1e-3,
        "DEC must cushion cleanly into stop without bounce: angle={}, vel={}",
        light.dec_angle_rad,
        light.dec_vel_rad_s
    );

    // 3. Balanced unlocked mount holds wherever posed on BOTH RA & DEC via bearing stiction!
    let mut posed = EqSetup::on_patio();
    posed.set_cw_pos(EqSetup::ideal_cw_pos(LARKSPUR_MASS_KG, 1));
    posed.ra_angle_rad = 0.42;
    posed.dec_angle_rad = 0.35;
    assert_eq!(posed.tick_balance_drift(2.0, LARKSPUR_MASS_KG, 1), 0.0);
    assert_eq!(
        posed.tick_dec_balance_drift_with_mass(2.0, DEC_BALANCE_TOLERANCE_NM * 0.8, LARKSPUR_MASS_KG, false),
        0.0
    );
    assert_eq!(posed.ra_angle_rad, 0.42);
    assert_eq!(posed.dec_angle_rad, 0.35);
    assert_eq!(posed.ra_vel_rad_s, 0.0);
    assert_eq!(posed.dec_vel_rad_s, 0.0);

    // 4. Cushioned RA stop decelerates smoothly before ±RA_STOP_RAD and sticks with zero bounce.
    let mut ra_cushion = EqSetup::on_patio();
    ra_cushion.ra_angle_rad = 98.0 * eq_sim::DEG;
    ra_cushion.ra_vel_rad_s = RA_MAX_VEL_RAD_S * 0.85;
    let vel_before = ra_cushion.ra_vel_rad_s;
    ra_cushion.tick_balance_drift(1.0 / 60.0, LARKSPUR_MASS_KG, 1);
    assert!(
        ra_cushion.ra_vel_rad_s < vel_before,
        "cushion zone near +RA_STOP_RAD must smoothly decelerate RA speed: {vel_before} -> {}",
        ra_cushion.ra_vel_rad_s
    );
    for _ in 0..60 {
        ra_cushion.tick_balance_drift(1.0 / 60.0, LARKSPUR_MASS_KG, 1);
    }
    assert!(ra_cushion.ra_angle_rad <= RA_STOP_RAD + 1e-5);

    // 5. Locking clutches cleanly zeroes BOTH ra_vel_rad_s and dec_vel_rad_s!
    let mut moving = EqSetup::on_patio();
    moving.tick_balance_drift(0.25, LARKSPUR_MASS_KG, 1);
    moving.tick_dec_balance_drift_with_mass(0.25, 0.90, LARKSPUR_MASS_KG, false);
    assert!(moving.ra_vel_rad_s.abs() > 0.1 && moving.dec_vel_rad_s.abs() > 0.1);
    moving.lock_clutches();
    assert_eq!(moving.ra_vel_rad_s, 0.0);
    assert_eq!(moving.dec_vel_rad_s, 0.0);
}

#[test]
fn two_star_pointing_tracks_the_apparent_sky_in_both_rigs() {
    use das_math::{Quat, atan2};
    use telescope_shared::{
        eq_sim::EqSetup as Mount,
        goto_pad::{self, AlignmentMode, GotoPad, PadAction, PadKey},
        guide, items,
        sky::{self, DEG, SkyState},
    };
    let mut worst = 0.0_f32;
    for harmonic in [false, true] {
        for residual in [0.0, 1.5] {
            let mut eq = Mount::on_patio();
            eq.level_x_deg = 0.0;
            eq.level_z_deg = 0.0;
            eq.polar_az_err_deg = residual;
            eq.polar_alt_err_deg = -0.5 * residual;
            eq.lock_clutches();
            let pose = if harmonic { items::harmonic_rig_pose } else { items::eq_rig_pose };
            let cradle = pose(Vec3::ZERO, Quat::NONE, eq, 0.0).cradle_turn;
            let mut pad = GotoPad::new_plugged();
            pad.align_plan = 2;
            // Confirm precisely centered, refracted stars six sky minutes apart.
            for (t, name, mode) in
                [(60., "Vega", AlignmentMode::OneStar), (420., "Alpheratz", AlignmentMode::TwoStar)]
            {
                let sky = SkyState::at(t, 0., 1.);
                let (idx, star) = goto_pad::find_align_star(name).unwrap();
                pad.screen = goto_pad::SCREEN_ALIGN_SELECT;
                pad.align_step = goto_pad::ALIGN_STEP_CENTER;
                pad.target_index = idx as u8;
                let (az, alt) = sky::angles(star.world_dir(&sky));
                assert_eq!(pad.press_key(PadKey::Enter, az, alt, &eq, &sky), PadAction::Aligned(mode));
            }
            for (i, name) in
                ["Vega", "Alpheratz", "Deneb", "M13", "Albireo", "Saturn", "M31"].into_iter().enumerate()
            {
                let sky = SkyState::at(480. + i as f64 * 360., 0., 1.);
                let (ra, dec, target) = if let Some((_, star)) = goto_pad::find_align_star(name) {
                    (star.ra_deg * DEG, star.dec_deg * DEG, star.world_dir(&sky))
                } else {
                    let (idx, spec) = guide::find_target(name).unwrap();
                    let (ra, dec) = goto_pad::guide_target_ra_dec(idx, &sky).unwrap();
                    (ra, dec, guide::target_direction(spec, &sky))
                };
                assert!(target.y > 0.);
                let cmd = pad.commanded_goto_world(ra, dec, &eq, &sky);
                let east = goto_pad::nominal_pier_side(ra, &sky) == goto_pad::PierSide::East;
                (eq.ra_angle_rad, eq.dec_angle_rad) =
                    items::solve_eq_angles_for_pier(cradle, cmd, east, eq.ra_angle_rad);
                let tube = pose(Vec3::ZERO, Quat::NONE, eq, 0.).tube_turn.forward();
                let arcmin = atan2(tube.cross(target).length(), tube.dot(target)) * 60. / DEG;
                eprintln!("harmonic={harmonic} residual={residual} {name} {arcmin:.4} arcmin");
                worst = worst.max(arcmin);
            }
        }
    }
    assert!(worst < 2., "worst live pointing error {worst:.4} arcmin");
}

#[test]
fn pad_and_direction_keys_share_angular_rates_at_high_power() {
    use das_game::{Game, new_world};
    use telescope_shared::{
        AIM_BARLOW, AIM_EQ_LOCKED, AIM_EQ_MOUNTED, AIM_MERIDIAN, Aim, FINE, Input, Telescope,
        goto_pad::{GotoPad, PadKey, SlewRate},
        items,
        sky::DEG,
    };
    let mut world = new_world::<Telescope>();
    let root = world.spawn((GotoPad::default(),));
    let player = world.spawn((Aim::default(),));
    for (rate, expected) in
        [(SlewRate::Fine, 0.1), (SlewRate::Center, 0.5), (SlewRate::Find, 2.0), (SlewRate::Fast, 7.5)]
    {
        assert_eq!(rate.next().previous(), rate);
        assert_eq!(rate.previous().next(), rate);
        let pad = GotoPad { slew_rate: rate.as_u8(), ..GotoPad::default() };
        world.insert(root, pad);
        let (_, dy) = pad.manual_nudge(PadKey::Up, 0.5, 1.);
        assert!((dy / DEG - expected).abs() < 1e-4);
        for flags in [0, AIM_MERIDIAN, AIM_MERIDIAN | AIM_EQ_MOUNTED | AIM_EQ_LOCKED] {
            let start = Aim {
                flags: flags | AIM_BARLOW,
                view: 2,
                eyepiece: items::PART_EYEPIECE_6,
                alt: 0.5,
                ..Aim::default()
            };
            for (buttons, dps) in [(0, expected), (FINE, 0.08)] {
                world.insert(player, start);
                Telescope::act(&mut world, player, &Input { ahead: 1., buttons, ..Input::default() }, 1.);
                let after = world.get::<Aim>(player).unwrap();
                assert!(
                    ((after.alt - start.alt).abs() / DEG - dps).abs() < 0.001,
                    "{rate:?} {flags} expected {dps}°/s"
                );
            }
        }
    }
}
