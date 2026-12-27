//! Standalone deterministic verification suite for the shed workbench telescope repair,
//! disassembly, physical 1.25″ laser collimation, patio night star-test, and economy module
//! (`repair_sim.rs`).

#[path = "../src/repair_sim.rs"]
mod repair_sim;

use das_entity::{Audience, Component, World, read_component, write_component};
use repair_sim::{
    ARCMIN_RAD, CELL_BOLT_COUNT, COMMISSION_COUNT, CUSTOMER_TICKETS, CradleState, DEFAULT_OWNED_UPGRADES,
    FaultFlags, FaultKind, JobStage, KNOB_ANGLES_DEG, LASER_PINHOLE_DIAMETER_MM, LASER_RETURN_ALIGN_MM,
    LASER_SEC_ALIGN_MM, NO_ACTIVE_TICKET, PRI_KNOB_ARCMIN_PER_TURN, RepairError, SEC_SCREW_ARCMIN_PER_TURN,
    UpgradeId, UpgradeTree, WorkshopState, daily_queue, generate_job, knob_direction, knobs_to_tilt_arcmin,
    laser_collimator_hits, register, tilt_to_knobs_zero_piston,
};
use std::f32::consts::SQRT_2;

fn assert_close(a: f32, b: f32, eps: f32) {
    assert!((a - b).abs() <= eps, "expected {a} to be within {eps} of {b}");
}

/// Helper: aligns both secondary and primary mirrors to exact zero using the 3-screw / 3-knob kinematics.
fn collimate_with_knobs(ws: &mut WorkshopState) {
    let (sec_turns, pri_turns) = ws.suggest_collimation_turns();
    for (i, &dt) in sec_turns.iter().enumerate() {
        ws.turn_secondary_screw(i, dt).expect("turn secondary screw");
    }
    for (i, &dt) in pri_turns.iter().enumerate() {
        ws.turn_primary_knob(i, dt).expect("turn primary knob");
    }
}

#[test]
fn workshop_state_component_layout_zero_padding_and_byte_roundtrip() {
    assert_eq!(size_of::<WorkshopState>(), 120);
    assert_eq!(align_of::<WorkshopState>(), 8);
    assert_eq!(WorkshopState::INFO.size, 120);
    assert_eq!(WorkshopState::INFO.audience, Audience::Nearby);
    assert!(!WorkshopState::INFO.predicted);
    let mut expected_offset = 0usize;
    for field in WorkshopState::INFO.fields {
        assert_eq!(field.offset, expected_offset, "padding gap before field {}", field.name);
        expected_offset += field.kind.size();
    }
    assert_eq!(expected_offset, WorkshopState::INFO.size, "trailing padding bytes in WorkshopState");
    assert_eq!(WorkshopState::INFO.fields.len(), 37);

    let mut world = World::new();
    register(&mut world);

    let mut ws = WorkshopState::default();
    assert_eq!(ws.ticket_id, NO_ACTIVE_TICKET);
    assert_eq!(ws.stage(), JobStage::Idle);
    assert_eq!(ws.cradle(), CradleState::Empty);
    assert_eq!(ws.owned_upgrades, DEFAULT_OWNED_UPGRADES);
    assert!(ws.has_upgrade(UpgradeId::LaserCollimator));
    assert_eq!(ws.day, 1);
    assert_eq!(ws.credits, 0);

    ws.accept_job(0, 0xCAFE_BABE).expect("accept ticket 0");
    ws.credits = 425;
    ws.reputation = 30;
    ws.completed_jobs = 2;

    let mut bytes = [0u8; 120];
    write_component(&mut bytes, ws);
    let decoded: WorkshopState = read_component(&bytes).expect("valid WorkshopState bytes");
    assert_eq!(decoded, ws);

    let e = world.spawn((ws,));
    assert_eq!(world.get::<WorkshopState>(e).copied(), Some(ws));

    // Byte-for-byte determinism across an independent replay with the same inputs.
    let mut replay = WorkshopState::default();
    replay.accept_job(0, 0xCAFE_BABE).expect("replay accept");
    replay.credits = 425;
    replay.reputation = 30;
    replay.completed_jobs = 2;
    let mut replay_bytes = [0u8; 120];
    write_component(&mut replay_bytes, replay);
    assert_eq!(bytes, replay_bytes, "identical inputs must yield identical replicated bytes");
}

#[test]
fn curated_tickets_and_seeded_daily_queue_determinism() {
    assert_eq!(CUSTOMER_TICKETS.len(), COMMISSION_COUNT);
    assert_eq!(COMMISSION_COUNT, 8);

    // Every fault kind must appear in at least one curated customer ticket.
    let mut covered = FaultFlags::NONE;
    for (idx, ticket) in CUSTOMER_TICKETS.iter().enumerate() {
        assert_eq!(usize::from(ticket.id), idx);
        assert!(!ticket.customer_name.is_empty());
        assert!(!ticket.complaint.is_empty());
        assert!(ticket.base_credits >= 150);
        assert!(ticket.precision_bonus > 0);
        assert!(ticket.star_test_bonus > 0);
        assert!(ticket.reputation_reward > 0);
        assert!(ticket.primary_to_secondary_mm < ticket.focal_length_mm);
        assert!(!ticket.faults.is_empty());
        covered = covered.union(ticket.faults);
    }
    for kind in FaultKind::ALL {
        assert!(covered.contains(kind.flag()), "fault {kind:?} missing from curated ticket pool");
        assert!(!kind.label().is_empty());
    }
    assert_eq!(covered.without(FaultFlags::DUSTY_MIRROR).count(), 6);

    // Seeded daily queue picks 3 unique tickets deterministically.
    let q1 = daily_queue(1337, 1);
    let q1_repeat = daily_queue(1337, 1);
    assert_eq!(q1, q1_repeat, "daily_queue must be strictly deterministic");
    assert_ne!(q1[0].ticket_id, q1[1].ticket_id);
    assert_ne!(q1[0].ticket_id, q1[2].ticket_id);
    assert_ne!(q1[1].ticket_id, q1[2].ticket_id);

    let q2 = daily_queue(1337, 2);
    assert_ne!(q1, q2, "subsequent day should roll a fresh queue");
}

#[test]
fn job_intake_initializes_active_faults_and_guards_double_accept() {
    let mut ws = WorkshopState::default();
    assert_eq!(ws.accept_job(99, 1), Err(RepairError::InvalidTicket(99)));

    // Ticket 0: trunk-dropped Dobsonian (secondary + primary collimation only).
    let job = ws.accept_job(0, 42).expect("accept ticket 0");
    assert_eq!(job.ticket_id, 0);
    assert_eq!(ws.stage(), JobStage::OnBench);
    assert_eq!(ws.cradle(), CradleState::TubeOnBench);
    assert!(ws.all_cell_bolts_tight());
    assert!(ws.sec_tilt_error_arcmin() >= 6.5);
    assert!(ws.pri_tilt_error_arcmin() >= 5.5);
    assert_eq!(ws.dust_level, 0.0);
    assert_eq!(ws.clip_pinch, 0.0);
    assert_eq!(ws.focuser_slip, 0.0);
    assert_eq!(ws.eq_backlash_arcmin, 0.0);
    assert_eq!(ws.finder_error_arcmin(), 0.0);

    // Double accept must be blocked cleanly.
    let err = ws.accept_job(1, 43).unwrap_err();
    assert_eq!(err, RepairError::JobAlreadyActive);
    assert!(err.to_string().contains("already active"));
}

#[test]
fn disassembly_guard_blocks_primary_removal_until_all_three_bolts_unscrewed() {
    let mut ws = WorkshopState::default();
    ws.accept_job(1, 101).expect("accept dusty/pinched ticket");

    // All 3 bolts tight -> blocked on bolt #1 (index 0).
    let err0 = ws.remove_primary_mirror().unwrap_err();
    assert_eq!(err0, RepairError::CellBoltsStillTight { bolt_index: 0, progress_pct: 100 });
    assert!(err0.to_string().contains("bolt #1"));

    // Unscrew bolts 0 and 1, leave bolt 2 half-tight -> blocked on bolt #3 (index 2).
    ws.turn_cell_bolt(0, -1.0).expect("unscrew bolt 0");
    ws.turn_cell_bolt(1, -1.0).expect("unscrew bolt 1");
    ws.turn_cell_bolt(2, -0.5).expect("half unscrew bolt 2");
    let err2 = ws.remove_primary_mirror().unwrap_err();
    assert_eq!(err2, RepairError::CellBoltsStillTight { bolt_index: 2, progress_pct: 50 });
    assert!(err2.to_string().contains("bolt #3"));

    // Unscrew final bolt completely -> primary mirror removes cleanly.
    ws.turn_cell_bolt(2, -0.5).expect("finish bolt 2");
    assert!(ws.all_cell_bolts_removed());
    ws.remove_primary_mirror().expect("remove primary mirror");
    assert_eq!(ws.cradle(), CradleState::PrimaryRemoved);

    // Cannot tighten bolts or remove again while primary is out.
    assert_eq!(ws.turn_cell_bolt(0, 0.5), Err(RepairError::PrimaryMirrorRemoved));
    assert_eq!(ws.remove_primary_mirror(), Err(RepairError::PrimaryMirrorRemoved));
}

#[test]
fn disassembly_guard_blocks_laser_collimation_while_primary_mirror_removed() {
    let mut ws = WorkshopState::default();
    ws.accept_job(1, 202).expect("accept ticket 1");

    // Insert and turn on laser while tube is intact.
    ws.insert_laser_collimator().expect("insert laser");
    ws.set_laser_on(true).expect("laser on");
    assert!(ws.current_laser_hits().is_ok());

    // Unscrew all 3 rear bolts and remove primary mirror -> laser automatically switches off.
    for i in 0..CELL_BOLT_COUNT {
        ws.turn_cell_bolt(i, -1.0).expect("loosen bolt");
    }
    ws.remove_primary_mirror().expect("remove primary");
    assert!(!ws.laser_on, "removing primary must extinguish laser beam");

    // Every laser-collimation and mirror-knob operation must be rejected while primary is out.
    assert_eq!(ws.insert_laser_collimator(), Err(RepairError::PrimaryMirrorRemoved));
    assert_eq!(ws.set_laser_on(true), Err(RepairError::PrimaryMirrorRemoved));
    assert_eq!(ws.current_laser_hits(), Err(RepairError::PrimaryMirrorRemoved));
    assert_eq!(ws.turn_secondary_screw(0, 0.25), Err(RepairError::PrimaryMirrorRemoved));
    assert_eq!(ws.turn_primary_knob(0, 0.25), Err(RepairError::PrimaryMirrorRemoved));

    // Reinstalling primary restores laser collimation capability.
    ws.reinstall_primary_mirror().expect("reinstall primary");
    ws.set_laser_on(true).expect("laser back on");
    assert!(ws.current_laser_hits().is_ok());
}

#[test]
fn mirror_cleaning_and_clip_pinch_relief_require_primary_removed_and_tool_boost() {
    let mut ws = WorkshopState::default();
    ws.accept_job(1, 303).expect("accept ticket 1");
    let start_dust = ws.dust_level;
    let start_pinch = ws.clip_pinch;
    assert!(start_dust >= 0.55);
    assert!(start_pinch >= 0.55);

    // Must pull primary cell first.
    assert_eq!(ws.clean_primary_mirror(0.5), Err(RepairError::PrimaryMirrorNotRemoved));
    assert_eq!(ws.relieve_mirror_clips(0.5), Err(RepairError::PrimaryMirrorNotRemoved));

    for i in 0..CELL_BOLT_COUNT {
        ws.turn_cell_bolt(i, -1.0).expect("unscrew bolt");
    }
    ws.remove_primary_mirror().expect("pull primary cell");

    // Baseline cleaning without LensCleaningKit reduces dust by 1.0x effort.
    let after_half = ws.clean_primary_mirror(0.3).expect("clean dust");
    assert_close(after_half, (start_dust - 0.3).max(0.0), 1e-5);

    // Unlocking LensCleaningKit gives 1.5x cleaning speed.
    ws.credits = 200;
    ws.buy_upgrade(UpgradeId::LensCleaningKit).expect("buy cleaning kit");
    let after_boosted = ws.clean_primary_mirror(0.2).expect("boosted clean");
    assert_close(after_boosted, (after_half - 0.3).max(0.0), 1e-5);
    ws.clean_primary_mirror(1.0).expect("finish clean");
    assert_eq!(ws.dust_level, 0.0);

    // Relieve pinched mirror clips to 0.0.
    ws.relieve_mirror_clips(1.0).expect("relieve clips");
    assert_eq!(ws.clip_pinch, 0.0);

    // Reinstall primary, collimate, and verify loose bolts still block taking to patio.
    ws.reinstall_primary_mirror().expect("reinstall");
    collimate_with_knobs(&mut ws);
    assert!(!ws.bench_diagnostics().bolts_secured);
    assert_eq!(ws.stage(), JobStage::OnBench);
    assert_eq!(
        ws.take_to_patio_for_star_test(),
        Err(RepairError::CellBoltsNotTight { bolt_index: 0, progress_pct: 0 })
    );

    // Tighten all 3 bolts -> job automatically advances to ReadyForStarTest.
    for i in 0..CELL_BOLT_COUNT {
        ws.turn_cell_bolt(i, 1.0).expect("tighten bolt");
    }
    assert!(ws.bench_diagnostics().ready_for_star_test);
    assert_eq!(ws.stage(), JobStage::ReadyForStarTest);
}

#[test]
fn three_knob_120_degree_kinematics_piston_invariance_and_exact_inverse() {
    assert_eq!(KNOB_ANGLES_DEG, [0.0, 120.0, 240.0]);

    // Turning all 3 knobs equally yields exact zero tilt (pure axial mirror-cell piston).
    for piston in [-2.5_f32, -0.5, 0.75, 3.0] {
        let tilt = knobs_to_tilt_arcmin([piston, piston, piston], PRI_KNOB_ARCMIN_PER_TURN);
        assert_close(tilt[0], 0.0, 1e-5);
        assert_close(tilt[1], 0.0, 1e-5);
    }

    // Individual knob directions match 0°, 120°, 240°.
    let d0 = knob_direction(0).expect("knob 0");
    let d1 = knob_direction(1).expect("knob 1");
    let d2 = knob_direction(2).expect("knob 2");
    assert_close(d0[0], 1.0, 1e-6);
    assert_close(d0[1], 0.0, 1e-6);
    assert_close(d1[0], -0.5, 1e-6);
    assert_close(d1[1], 3.0_f32.sqrt() * 0.5, 1e-6);
    assert_close(d2[0], -0.5, 1e-6);
    assert_close(d2[1], -3.0_f32.sqrt() * 0.5, 1e-6);
    assert_eq!(knob_direction(3), None);

    // Exact inverse round-trip with zero net piston across multiple arbitrary 2D tilts.
    for target in [[12.5, -7.25], [-18.0, 9.5], [0.0, 14.0], [-4.2, -11.8]] {
        let turns = tilt_to_knobs_zero_piston(target, SEC_SCREW_ARCMIN_PER_TURN);
        assert_close(turns[0] + turns[1] + turns[2], 0.0, 1e-5);
        let recovered = knobs_to_tilt_arcmin(turns, SEC_SCREW_ARCMIN_PER_TURN);
        assert_close(recovered[0], target[0], 1e-4);
        assert_close(recovered[1], target[1], 1e-4);
    }
}

#[test]
fn laser_collimator_ray_bounce_physics_matches_paraxial_newtonian_geometry() {
    // Big Tub 8: F = 1200 mm, L_ps = 1020 mm, L_fs = 180 mm.
    let f = 1200.0;
    let l_ps = 1020.0;

    // Dead-zero tilt hits exact center of both primary donut and 45° bullseye.
    let zero = laser_collimator_hits([0.0, 0.0], [0.0, 0.0], f, l_ps);
    assert_close(zero.sec_err_mm, 0.0, 1e-6);
    assert_close(zero.return_err_mm, 0.0, 1e-6);
    assert!(zero.fully_collimated);
    assert!(zero.on_bullseye_face);

    // Pure secondary tilt of (+10', 0') -> forward beam shifts by 2 * 1020 * 10' = +5.9341 mm.
    let sec_only = laser_collimator_hits([10.0, 0.0], [0.0, 0.0], f, l_ps);
    let expected_fwd = 2.0 * l_ps * 10.0 * ARCMIN_RAD;
    assert_close(sec_only.sec_hit_mm[0], expected_fwd, 1e-4);
    assert_close(sec_only.sec_hit_mm[1], 0.0, 1e-6);
    assert!(!sec_only.sec_aligned);
    assert!(!sec_only.fully_collimated);

    // Pure primary tilt of (0', -5') with aligned secondary -> forward hit is 0, return hits -2 * F * 5'.
    let pri_only = laser_collimator_hits([0.0, 0.0], [0.0, -5.0], f, l_ps);
    let expected_ret = -2.0 * f * 5.0 * ARCMIN_RAD;
    assert!(pri_only.sec_aligned);
    assert_close(pri_only.return_hit_mm[0], 0.0, 1e-6);
    assert_close(pri_only.return_hit_mm[1], expected_ret, 1e-4);
    assert_close(pri_only.bullseye_face_mm[1], expected_ret * SQRT_2, 1e-4);
    assert!(!pri_only.return_aligned);

    // Shorter focal length Heron 150 (F = 750, L_ps = 610) produces proportionally smaller mm shift.
    let heron = laser_collimator_hits([10.0, 0.0], [0.0, 0.0], 750.0, 610.0);
    assert!(heron.sec_err_mm < sec_only.sec_err_mm);
    assert_close(heron.sec_err_mm, 2.0 * 610.0 * 10.0 * ARCMIN_RAD, 1e-4);
}

#[test]
fn laser_collimation_real_world_coupling_requires_secondary_before_primary() {
    let f = 1200.0;
    let l_ps = 1020.0;
    let l_fs = f - l_ps;

    // Secondary tilted by (+8', -4'), primary mis-tilted specifically to retroreflect return dot into bullseye!
    let sec = [8.0_f32, -4.0_f32];
    let retro_scale = -(f + l_fs) / f;
    let fooled_pri = [sec[0] * retro_scale, sec[1] * retro_scale];

    let fooled = laser_collimator_hits(sec, fooled_pri, f, l_ps);
    // Return dot sits dead center on the 45° bullseye, yet forward beam is way off the primary donut!
    assert_close(fooled.return_err_mm, 0.0, 1e-4);
    assert!(fooled.return_aligned);
    assert!(fooled.sec_err_mm > 5.0, "forward beam must still miss primary donut by > 5 mm");
    assert!(!fooled.sec_aligned);
    assert!(!fooled.fully_collimated, "return-only alignment must NOT pass full collimation");
}

#[test]
fn interactive_three_knob_steering_collimates_trunk_dropped_dobsonian() {
    let mut ws = WorkshopState::default();
    ws.accept_job(0, 777).expect("accept trunk-dropped Dobsonian");
    ws.insert_laser_collimator().expect("insert laser");
    ws.set_laser_on(true).expect("laser on");

    let before = ws.current_laser_hits().expect("initial laser hits");
    assert!(!before.sec_aligned, "trunk-dropped secondary should miss primary donut");
    assert!(!before.fully_collimated);
    assert_eq!(ws.stage(), JobStage::OnBench);

    // Step 1: Turn the 3 secondary tilt screws (0°, 120°, 240°) to center forward beam on primary donut.
    let (sec_turns, _) = ws.suggest_collimation_turns();
    for (i, &dt) in sec_turns.iter().enumerate() {
        ws.turn_secondary_screw(i, dt).expect("turn secondary screw");
    }
    let mid = ws.current_laser_hits().expect("mid laser hits");
    assert!(
        mid.sec_err_mm <= LASER_SEC_ALIGN_MM,
        "forward dot must land on primary donut (got {:.3} mm)",
        mid.sec_err_mm
    );
    assert!(mid.sec_aligned);
    assert!(!mid.return_aligned, "primary mirror is still tilted after secondary alignment");

    // Step 2: Turn the 3 rear primary collimation knobs (0°, 120°, 240°) to steer return dot into bullseye.
    let (_, pri_turns) = ws.suggest_collimation_turns();
    for (i, &dt) in pri_turns.iter().enumerate() {
        ws.turn_primary_knob(i, dt).expect("turn primary knob");
    }
    let after = ws.current_laser_hits().expect("final laser hits");
    assert_eq!(LASER_PINHOLE_DIAMETER_MM, 2.0);
    assert!(
        after.return_err_mm <= LASER_RETURN_ALIGN_MM,
        "return dot must enter {LASER_PINHOLE_DIAMETER_MM}mm bullseye pinhole (got {:.3} mm)",
        after.return_err_mm
    );
    assert!(after.fully_collimated);
    assert!(ws.is_precision_collimated());
    assert!(ws.sec_screws().iter().any(|&t| t.abs() > 0.01));
    assert!(ws.pri_knobs().iter().any(|&t| t.abs() > 0.01));
    assert_eq!(ws.stage(), JobStage::ReadyForStarTest);
}

#[test]
fn laser_collimator_requires_ownership_insertion_power_and_removal_before_patio() {
    let mut ws = WorkshopState::default();
    ws.accept_job(0, 55).expect("accept job");

    // Removing LaserCollimator upgrade blocks insertion cleanly.
    ws.owned_upgrades = 0;
    let missing_err = ws.insert_laser_collimator().unwrap_err();
    assert_eq!(missing_err, RepairError::MissingUpgrade(UpgradeId::LaserCollimator));
    assert!(missing_err.to_string().contains("Laser Collimator"));

    // Restore ownership and test insertion + power sequencing.
    ws.owned_upgrades = DEFAULT_OWNED_UPGRADES;
    assert_eq!(ws.set_laser_on(true), Err(RepairError::LaserNotInserted));
    assert_eq!(ws.current_laser_hits(), Err(RepairError::LaserNotInserted));

    ws.insert_laser_collimator().expect("insert laser");
    assert_eq!(ws.current_laser_hits(), Err(RepairError::LaserNotOn));
    ws.set_laser_on(true).expect("power on");
    assert!(ws.current_laser_hits().is_ok());

    // Finish collimation but leave laser inside the focuser -> taking to patio must fail.
    collimate_with_knobs(&mut ws);
    assert_eq!(ws.stage(), JobStage::ReadyForStarTest);
    let err = ws.take_to_patio_for_star_test().unwrap_err();
    assert_eq!(err, RepairError::LaserStillInserted);
    assert!(err.to_string().contains("Remove the 1.25\" laser collimator"));

    // Remove laser -> taking to patio succeeds cleanly.
    ws.remove_laser_collimator();
    assert!(!ws.laser_inserted && !ws.laser_on);
    ws.take_to_patio_for_star_test().expect("carry to patio");
    assert_eq!(ws.cradle(), CradleState::OnPatioForStarTest);
}

#[test]
fn focuser_tension_eq_backlash_and_finder_bench_repairs_with_torque_wrench() {
    // Ticket 3: Larkspur 80 with EQ RA worm backlash + finder offset.
    let mut ws = WorkshopState::default();
    ws.accept_job(3, 909).expect("accept EQ/finder ticket");
    let initial_backlash = ws.eq_backlash_arcmin;
    assert!(initial_backlash >= 6.0);
    assert!(ws.finder_error_arcmin() >= 45.0);

    // Baseline EQ backlash reduction without TorqueWrench (1.0x).
    let after_plain = ws.tune_eq_backlash(2.0).expect("tune backlash");
    assert_close(after_plain, initial_backlash - 2.0, 1e-5);

    // Owning TorqueWrench speeds EQ worm and focuser tension tuning by 1.5x.
    ws.credits = 300;
    ws.buy_upgrade(UpgradeId::TorqueWrench).expect("buy torque wrench");
    let after_wrench = ws.tune_eq_backlash(2.0).expect("boosted tune");
    assert_close(after_wrench, (after_plain - 3.0).max(0.0), 1e-5);
    ws.tune_eq_backlash(20.0).expect("zero backlash");
    assert_eq!(ws.eq_backlash_arcmin, 0.0);

    // Align finder onto main optical axis.
    let err_vec = ws.finder_err_arcmin();
    ws.align_finder_bench(-err_vec[0], -err_vec[1]).expect("align finder");
    assert_close(ws.finder_error_arcmin(), 0.0, 1e-4);
    assert_eq!(ws.stage(), JobStage::ReadyForStarTest);
    assert!(ws.earns_precision_bonus());

    // Verify Ticket 2 slipping Crayford focuser repair.
    let mut ws2 = WorkshopState::default();
    ws2.accept_job(2, 808).expect("accept slipping focuser ticket");
    assert!(ws2.focuser_slip >= 0.50);
    ws2.tighten_focuser_tension(1.0).expect("tighten focuser");
    assert_eq!(ws2.focuser_slip, 0.0);
    collimate_with_knobs(&mut ws2);
    assert_eq!(ws2.stage(), JobStage::ReadyForStarTest);
}

#[test]
fn patio_star_test_verification_enforces_night_altitude_power_focus_and_symmetry() {
    let mut ws = WorkshopState::default();
    ws.accept_job(0, 1234).expect("accept ticket 0");
    collimate_with_knobs(&mut ws);

    // Still on bench -> NotOnPatio.
    assert_eq!(ws.verify_star_test(true, 45.0, 133.0, 0.05, 1.0), Err(RepairError::NotOnPatio));

    ws.take_to_patio_for_star_test().expect("carry to patio");

    // Daytime rejected.
    assert_eq!(ws.verify_star_test(false, 45.0, 133.0, 0.05, 1.0), Err(RepairError::StarTestRequiresNight));
    // Altitude < 25° rejected.
    assert_eq!(
        ws.verify_star_test(true, 18.5, 133.0, 0.05, 1.0),
        Err(RepairError::StarTestTooLow { alt_deg: 18.5 })
    );
    // Low magnification < 100x rejected.
    assert_eq!(
        ws.verify_star_test(true, 45.0, 37.5, 0.05, 1.0),
        Err(RepairError::StarTestLowPower { magnification: 37.5 })
    );
    // Out of focus > 0.35 mm rejected.
    assert_eq!(
        ws.verify_star_test(true, 45.0, 133.0, 0.80, 1.0),
        Err(RepairError::StarTestOutOfFocus { focus_error_mm: 0.80 })
    );

    // Extreme seeing turbulence (> 16") or residual aberration fails symmetry check.
    assert!(matches!(
        ws.verify_star_test(true, 45.0, 133.0, 0.05, 20.0),
        Err(RepairError::StarTestAsymmetric { .. })
    ));

    // Clean high-altitude high-power night star-test succeeds!
    let report = ws.verify_star_test(true, 54.0, 133.3, 0.04, 1.1).expect("pass star-test");
    assert!(report.passed);
    assert!(report.precision_collimated);
    assert!(report.airy_asymmetry < 0.05);
    assert!(ws.star_test_verified);
    assert_eq!(ws.stage(), JobStage::VerifiedReadyForReturn);
}

#[test]
fn payout_precision_bonus_distinguishes_standard_pass_from_sub_arcmin_collimation() {
    let mut ws = WorkshopState::default();
    let job = ws.accept_job(0, 5150).expect("accept ticket 0");
    collimate_with_knobs(&mut ws);

    // Introduce 1.3' secondary tilt: on Big Tub 8 (L_ps = 1020 mm), forward hit = 0.771 mm <= 1.0 mm,
    // and compensate primary by -0.25' so return hit = 2*1200*(-0.25') + 2*1380*(1.3') -> let's compute exact!
    // Put secondary at 0.3' (fwd = 0.178 mm <= 1.0 mm) and primary at 1.05' (ret = 0.733 + 0.24 = 0.97? Too big).
    // Even simpler: sec = (0.0', 0.0'), pri = (1.05', 0.0') -> fwd = 0.0 mm <= 1.0 mm,
    // return = 2 * 1200 * 1.05 * ARCMIN_RAD = 0.733 mm <= 0.8 mm! Passes bench laser, yet 1.05' >= 1.0'!
    let pri_nudge = tilt_to_knobs_zero_piston([1.05, 0.0], PRI_KNOB_ARCMIN_PER_TURN);
    for (i, &dt) in pri_nudge.iter().enumerate() {
        ws.turn_primary_knob(i, dt).expect("nudge primary to 1.05'");
    }
    assert_close(ws.pri_tilt_error_arcmin(), 1.05, 1e-3);
    assert!(ws.bench_diagnostics().ready_for_star_test, "1.05' return hit (0.73 mm) passes <= 0.8 mm");
    assert!(!ws.is_precision_collimated(), "1.05' must NOT earn < 1.0' precision bonus");

    ws.take_to_patio_for_star_test().expect("carry to patio");
    ws.verify_star_test(true, 50.0, 150.0, 0.02, 1.0).expect("pass standard star-test");
    let standard = ws.preview_payout().expect("preview standard payout");
    assert_eq!(standard.base_credits, job.base_credits);
    assert_eq!(standard.precision_bonus, 0);
    assert_eq!(standard.star_test_bonus, job.star_test_bonus);
    assert_eq!(standard.total_credits, job.base_credits + job.star_test_bonus);

    // Return to bench, dial primary down inside < 1.0' precision zone, re-verify star-test -> earns full bonus!
    ws.return_tube_to_bench().expect("back to bench");
    collimate_with_knobs(&mut ws);
    assert!(ws.is_precision_collimated());
    ws.take_to_patio_for_star_test().expect("carry to patio again");
    ws.verify_star_test(true, 50.0, 150.0, 0.02, 1.0).expect("pass precision star-test");
    let precise = ws.preview_payout().expect("preview precision payout");
    assert_eq!(precise.precision_bonus, job.precision_bonus);
    assert_eq!(precise.total_credits, job.base_credits + job.precision_bonus + job.star_test_bonus);
}

#[test]
fn next_day_return_gating_wallet_accumulation_and_bench_reset() {
    let mut ws = WorkshopState::default();
    assert_eq!(ws.complete_return_and_pay(), Err(RepairError::NoActiveJob));

    let job = ws.accept_job(4, 2026).expect("accept ticket 4");
    assert!(matches!(ws.complete_return_and_pay(), Err(RepairError::BenchRepairsIncomplete(_))));

    // Fix finder + primary collimation -> ReadyForStarTest, still gated until patio star-test!
    let ferr = ws.finder_err_arcmin();
    ws.align_finder_bench(-ferr[0], -ferr[1]).expect("align finder");
    collimate_with_knobs(&mut ws);
    assert_eq!(ws.stage(), JobStage::ReadyForStarTest);
    assert_eq!(ws.complete_return_and_pay(), Err(RepairError::StarTestRequired));

    // Patio night star-test -> VerifiedReadyForReturn -> next-day payout succeeds!
    ws.take_to_patio_for_star_test().expect("patio");
    ws.verify_star_test(true, 60.0, 133.0, 0.0, 1.0).expect("star test");
    let receipt = ws.complete_return_and_pay().expect("next day return");

    assert_eq!(receipt.ticket_id, 4);
    assert_eq!(receipt.day_completed, 2);
    assert_eq!(receipt.total_credits, job.base_credits + job.precision_bonus + job.star_test_bonus);
    assert_eq!(ws.credits, receipt.total_credits);
    assert_eq!(ws.completed_jobs, 1);
    assert_eq!(ws.reputation, job.reputation_reward);
    assert_eq!(ws.day, 2);
    assert_eq!(ws.stage(), JobStage::Idle);
    assert_eq!(ws.cradle(), CradleState::Empty);
    assert_eq!(ws.ticket_id, NO_ACTIVE_TICKET);
}

#[test]
fn two_upgrade_trees_purchase_economy_and_error_messages() {
    let mut workshop_tools = 0usize;
    let mut observatory_gear = 0usize;
    let mut seen_bits = 0u32;
    for (idx, &u) in UpgradeId::ALL.iter().enumerate() {
        assert_eq!(usize::from(u.as_u8()), idx);
        assert_eq!(UpgradeId::from_u8(idx as u8), Some(u));
        assert!(!u.name().is_empty());
        assert_eq!(seen_bits & u.bit(), 0, "duplicate upgrade bit for {u:?}");
        seen_bits |= u.bit();
        match u.tree() {
            UpgradeTree::WorkshopTools => workshop_tools += 1,
            UpgradeTree::PersonalObservatoryGear => observatory_gear += 1,
        }
    }
    assert_eq!(workshop_tools, 5);
    assert_eq!(observatory_gear, 8);
    assert_eq!(UpgradeId::from_u8(13), None);

    let mut ws = WorkshopState::default();
    // Starter laser collimator is already owned.
    let owned_err = ws.buy_upgrade(UpgradeId::LaserCollimator).unwrap_err();
    assert_eq!(owned_err, RepairError::AlreadyOwned(UpgradeId::LaserCollimator));
    assert!(owned_err.to_string().contains("Already owned"));

    // Attempting to buy 250-credit UHC filter with 0 credits reports exact shortfall.
    let short_err = ws.buy_upgrade(UpgradeId::UhcFilter).unwrap_err();
    assert_eq!(short_err, RepairError::InsufficientCredits { needed: 250, cost: 250, have: 0 });
    assert_eq!(short_err.to_string(), "Need 250 more credits — complete another repair commission");

    // Fund wallet and buy one upgrade from each tree.
    ws.credits = 400;
    let rem1 = ws.buy_upgrade(UpgradeId::LensCleaningKit).expect("buy cleaning kit");
    assert_eq!(rem1, 250);
    assert!(ws.has_upgrade(UpgradeId::LensCleaningKit));

    let rem2 = ws.buy_upgrade(UpgradeId::UhcFilter).expect("buy UHC filter");
    assert_eq!(rem2, 0);
    assert!(ws.has_upgrade(UpgradeId::UhcFilter));

    // Re-purchasing fails cleanly with AlreadyOwned.
    assert_eq!(ws.buy_upgrade(UpgradeId::UhcFilter), Err(RepairError::AlreadyOwned(UpgradeId::UhcFilter)));
}

#[test]
fn full_end_to_end_overhaul_ticket_7_all_seven_faults() {
    let mut ws = WorkshopState::default();
    let job = ws.accept_job(7, 9999).expect("accept flagship overhaul ticket");
    assert_eq!(job.faults.count(), 7);
    assert_eq!(ws.bench_diagnostics().remaining_faults.count(), 7);

    // 1. Disassemble primary mirror cell: unscrew all 3 rear bolts and pull mirror.
    for i in 0..CELL_BOLT_COUNT {
        ws.turn_cell_bolt(i, -1.0).expect("unscrew bolt");
    }
    ws.remove_primary_mirror().expect("pull primary mirror cell");

    // 2. Clean dust haze and relieve pinched mirror clips.
    ws.clean_primary_mirror(1.0).expect("clean mirror");
    ws.relieve_mirror_clips(1.0).expect("relieve clips");

    // 3. Reinstall primary mirror cell and tighten all 3 rear bolts.
    ws.reinstall_primary_mirror().expect("reinstall primary");
    for i in 0..CELL_BOLT_COUNT {
        ws.turn_cell_bolt(i, 1.0).expect("tighten bolt");
    }

    // 4. Mechanical tuning: focuser tension, EQ worm backlash, and finder alignment.
    ws.tighten_focuser_tension(1.0).expect("tighten focuser");
    ws.tune_eq_backlash(25.0).expect("tune EQ backlash");
    let ferr = ws.finder_err_arcmin();
    ws.align_finder_bench(-ferr[0], -ferr[1]).expect("align finder");

    // 5. Physical 1.25" laser collimation via 3 secondary screws + 3 primary knobs.
    ws.insert_laser_collimator().expect("insert laser");
    ws.set_laser_on(true).expect("laser on");
    collimate_with_knobs(&mut ws);
    let hits = ws.current_laser_hits().expect("verify laser bullseye");
    assert!(hits.fully_collimated);
    ws.remove_laser_collimator();

    // 6. Patio night star-test & next-day payout.
    assert_eq!(ws.stage(), JobStage::ReadyForStarTest);
    ws.take_to_patio_for_star_test().expect("carry to patio");
    let star_report = ws.verify_star_test(true, 62.0, 166.7, 0.03, 1.05).expect("pass star-test");
    assert!(star_report.passed && star_report.precision_collimated);

    let receipt = ws.complete_return_and_pay().expect("return next day");
    assert_eq!(receipt.total_credits, 460 + 100 + 90);
    assert_eq!(ws.credits, 650);
    assert_eq!(ws.reputation, 35);
    assert_eq!(ws.completed_jobs, 1);

    // Spend earnings on workshop & observatory upgrades!
    ws.buy_upgrade(UpgradeId::Barlow2x).expect("buy 2x Barlow");
    ws.buy_upgrade(UpgradeId::GotoController).expect("buy GoTo controller");
    assert_eq!(ws.credits, 50);
}

#[test]
fn invalid_indices_and_non_finite_inputs_are_safely_rejected() {
    let mut ws = WorkshopState::default();
    ws.accept_job(0, 77).expect("accept ticket 0");
    let snapshot = ws;

    assert_eq!(ws.turn_cell_bolt(3, -0.5), Err(RepairError::InvalidBoltIndex(3)));
    assert_eq!(ws.turn_cell_bolt(0, f32::NAN), Err(RepairError::NonFiniteInput));
    assert_eq!(ws.turn_secondary_screw(3, 0.5), Err(RepairError::InvalidKnobIndex(3)));
    assert_eq!(ws.turn_secondary_screw(0, f32::INFINITY), Err(RepairError::NonFiniteInput));
    assert_eq!(ws.turn_primary_knob(4, 0.5), Err(RepairError::InvalidKnobIndex(4)));
    assert_eq!(ws.turn_primary_knob(1, f32::NEG_INFINITY), Err(RepairError::NonFiniteInput));
    assert_eq!(ws.tighten_focuser_tension(-0.1), Err(RepairError::NonFiniteInput));
    assert_eq!(ws.tune_eq_backlash(f32::NAN), Err(RepairError::NonFiniteInput));
    assert_eq!(ws.align_finder_bench(f32::NAN, 0.0), Err(RepairError::NonFiniteInput));
    assert_eq!(ws.verify_star_test(true, f32::NAN, 120.0, 0.0, 1.0), Err(RepairError::NonFiniteInput));

    // Failed calls must leave state untouched.
    assert_eq!(ws, snapshot);

    // Pure helper generate_job also validates ticket bounds.
    assert_eq!(generate_job(COMMISSION_COUNT as u8, 1), Err(RepairError::InvalidTicket(8)));
}
