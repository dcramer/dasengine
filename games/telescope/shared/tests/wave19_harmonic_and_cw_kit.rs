//! Wave 19 deterministic unit & integration verification suite:
//! 1. Standard 4-disc counterweight kit (`5.0`, `5.0`, `2.5`, `1.5 kg`), shed collider clearance,
//!    up to 3 stacked discs sorted heaviest-first flush by real thickness, and exact multi-disc torque.
//! 2. Strain-wave harmonic equatorial mount (`PART_HARMONIC_HEAD`): shed collider & door clearance,
//!    tripod + pier-bolt fitting, mutual exclusion, all 3 Vixen OTAs with parameterizable
//!    `harmonic_rig_pose_with_dims`, hand pad fitting, 3-stage polar alignment, `±8°` bolt stops,
//!    and smooth `24°/s` joint-space meridian flips.
//! 3. Realistic mount payload ratings (`Alt-Az 6.5 kg`, `EQ 7.5 kg`, `Harmonic 13.5 kg`, `Dob 12.0 kg`).

use das_entity::{Entity, World};
use das_game::{Game, new_world};
use das_math::{Quat, Vec3, acos, atan2};
use das_movement::{Legs, Walker, eyes};
use das_physics::{Collider, Form, Space, What, form, layer};
use das_place::{Place, Spot};
use telescope_shared::{
    AIM_EQ_LOCKED, AIM_EQ_MOUNTED, AIM_MERIDIAN, Aim, EQ_MOTOR_SLEW_DEG_S, Input, STAND_EYES, STAND_HEIGHT,
    Telescope, VIEW_CAMERA,
    eq_sim::{
        self, BOLT_AZ_LIMIT_DEG, CW_MAX_POS_M, CW5_MASS_KG, CW5_THICKNESS_M, CW15_MASS_KG, CW15_THICKNESS_M,
        CW25_MASS_KG, CW25_THICKNESS_M, EqSetup, HARMONIC_MERIDIAN_FLIP_MAX_RATE_DEG_S,
        MERIDIAN_FLIP_MAX_RATE_DEG_S, RA_STOP_RAD,
    },
    fasteners::{FastenerId, RigFasteners},
    house_state::{DOOR_COUNT, PLAYER_SPAWN, PLAYER_SPAWN_YAW},
    items::{
        self, HARMONIC_DEFAULT_DIMS, HarmonicDimensions, ItemAction, PART_ALTAZ_HEAD, PART_BURROW_127,
        PART_CMOS_CAMERA, PART_COUNT, PART_CW5, PART_CW5_2, PART_CW15, PART_CW25, PART_DOB_BASE,
        PART_EQ_HEAD, PART_FINDER_850, PART_HAND_PAD, PART_HARMONIC_HEAD, PART_LARKSPUR_80, PART_MERIDIAN_8,
        PART_TRIPOD,
    },
    optics_sim::RigOptics,
    seasons::NightConfig,
    sky::{self, DEG},
    yard,
};

fn setup_world() -> (World, Entity, [Entity; PART_COUNT], Entity) {
    let mut world = new_world::<Telescope>();
    world.tick = 1;
    let place =
        world.spawn((Spot::default(), Place { gravity: Vec3::new(0.0, -9.81, 0.0), ..Place::default() }));
    for solid in yard::layout() {
        world.spawn((
            Spot { at: solid.middle.wide(), turn: solid.turn, place },
            Collider { size: solid.size, form: solid.form, ..Collider::default() },
        ));
    }
    world.spawn((
        Spot { at: Vec3::ZERO.wide(), place, ..Spot::default() },
        RigOptics::default(),
        RigFasteners::default(),
        NightConfig::default(),
    ));
    let gear = items::spawn_gear(&mut world, place);
    let player = world.spawn((
        Spot { at: PLAYER_SPAWN.wide(), turn: Quat::around(Vec3::Y, PLAYER_SPAWN_YAW), place },
        Walker::default(),
        Legs { height: STAND_HEIGHT, eyes: STAND_EYES, walk: 2.7, step: 0.15, ..Legs::default() },
        Collider {
            size: Vec3::new(0.7, STAND_HEIGHT, 0.7),
            middle: Vec3::Y * (STAND_HEIGHT * 0.5),
            form: form::CAPSULE,
            layers: layer::BODY,
        },
        Aim::default(),
    ));
    world.refresh::<Space>();
    (world, place, gear, player)
}

fn look_at(world: &mut World, place: Entity, player: Entity, feet: Vec3, target: Vec3) {
    let legs = world.get_or_default::<Legs>(player);
    let eye_pos = feet + Vec3::Y * legs.eyes;
    let delta = target - eye_pos;
    let flat = delta.along_plane(Vec3::Y);
    let yaw = atan2(-flat.x, -flat.z);
    let horiz = flat.length().max(1e-5);
    let pitch = atan2(delta.y, horiz).clamp(-1.45, 1.45);
    world.insert(player, Spot { at: feet.wide(), turn: Quat::around(Vec3::Y, yaw), place });
    if let Some(mut walker) = world.get_mut::<Walker>(player) {
        walker.pitch = pitch;
        walker.velocity = Vec3::ZERO;
    }
    let eye = eyes(
        world.get::<Spot>(player).unwrap(),
        world.get::<Walker>(player).unwrap(),
        world.get::<Legs>(player).unwrap(),
    );
    assert!(eye.turn.forward().dot(delta.direction_or(-Vec3::Z)) > 0.999);
}

#[test]
fn standard_four_disc_cw_kit_spawns_clear_stacks_up_to_three_flush_and_computes_exact_torque() {
    assert_eq!(PART_COUNT, 28);
    assert_eq!(PART_CW25, 25);
    assert_eq!(PART_CW15, 26);
    assert_eq!(PART_HARMONIC_HEAD, 27);

    for (kind, mass, thick, id) in [
        (PART_CW5, CW5_MASS_KG, CW5_THICKNESS_M, "cw5"),
        (PART_CW5_2, CW5_MASS_KG, CW5_THICKNESS_M, "cw5_2"),
        (PART_CW25, CW25_MASS_KG, CW25_THICKNESS_M, "cw25"),
        (PART_CW15, CW15_MASS_KG, CW15_THICKNESS_M, "cw15"),
    ] {
        assert!(items::is_counterweight(kind));
        assert!((items::cw_mass_kg(kind) - mass).abs() < 1e-6);
        assert!((items::cw_thickness_m(kind) - thick).abs() < 1e-6);
        assert_eq!(items::spec(kind).id, id);
    }
    assert!(!items::is_counterweight(PART_EQ_HEAD));
    assert_eq!(items::cw_mass_kg(PART_EQ_HEAD), 0.0);
    assert_eq!(items::cw_thickness_m(PART_EQ_HEAD), 0.0);

    let (mut world, place, gear, player) = setup_world();
    let space = world.derived_before::<Space>().unwrap();

    // 1. All 4 counterweight discs spawn cleanly in the z = 0.85 tray clear of every solid & each other!
    for (kind, expected_pos) in [
        (PART_CW5, Vec3::new(9.420, 0.069, 0.850)),
        (PART_CW5_2, Vec3::new(9.640, 0.069, 0.850)),
        (PART_CW25, Vec3::new(9.840, 0.062, 0.850)),
        (PART_CW15, Vec3::new(10.020, 0.059, 0.850)),
    ] {
        let e = gear[kind as usize];
        let spot = *world.get::<Spot>(e).unwrap();
        let col = *world.get::<Collider>(e).unwrap();
        assert!(spot.at.narrow().distance(expected_pos) < 1e-5, "part {kind} home mismatch");
        let check = Spot { at: spot.at + (col.middle + Vec3::Y * 0.015).wide(), ..spot };
        let shrunk = Form::of(&Collider {
            size: col.size - Vec3::new(0.012, 0.012, 0.012),
            middle: Vec3::ZERO,
            form: col.form,
            ..Collider::default()
        });
        let hits = space.touching(&world, shrunk, &check, 0.0, What::layers(layer::SOLID).but(e));
        assert!(hits.is_empty(), "counterweight {kind} overlaps collider(s): {hits:?}");
    }

    // All 4 discs are directly targetable & pickable from the shed aisle.
    for kind in [PART_CW5, PART_CW5_2, PART_CW25, PART_CW15] {
        let e = gear[kind as usize];
        let pos = world.get::<Spot>(e).unwrap().at.narrow();
        look_at(&mut world, place, player, Vec3::new(pos.x - 0.10, 0.045, 0.20), pos);
        assert_eq!(items::target_action(&world, player), Some(ItemAction::PickUp(e)));
    }

    // 2. Stack up to 3 discs in arbitrary order on PART_EQ_HEAD; verify heaviest-first sorting & flush thickness!
    let tripod = gear[PART_TRIPOD as usize];
    let eq_head = gear[PART_EQ_HEAD as usize];
    let cw5 = gear[PART_CW5 as usize];
    let cw5_2 = gear[PART_CW5_2 as usize];
    let cw25 = gear[PART_CW25 as usize];
    let cw15 = gear[PART_CW15 as usize];

    assert!(items::pick_up(&mut world, player, tripod));
    assert!(items::place_base(&mut world, player, tripod, Vec3::new(0.0, 0.035, 0.0), 0.0));
    assert!(items::pick_up(&mut world, player, eq_head));
    assert!(items::fit_item(&mut world, player, eq_head, tripod));

    // Attach lightest -> heaviest (`1.5`, `2.5`, `5.0`) to confirm sorting places heaviest closest to EQ head!
    assert!(items::pick_up(&mut world, player, cw15));
    assert!(items::fit_item(&mut world, player, cw15, eq_head));
    assert!(items::pick_up(&mut world, player, cw25));
    assert!(items::fit_item(&mut world, player, cw25, eq_head));
    assert!(items::pick_up(&mut world, player, cw5));
    assert!(items::fit_item(&mut world, player, cw5, eq_head));
    assert_eq!(items::fitted_cw_count(&world, eq_head), 3);
    assert_eq!(items::fitted_cws(&world, eq_head), vec![cw5, cw25, cw15]);
    assert_eq!(
        items::fitted_cw_discs(&world, eq_head),
        vec![
            (CW5_MASS_KG, CW5_THICKNESS_M),
            (CW25_MASS_KG, CW25_THICKNESS_M),
            (CW15_MASS_KG, CW15_THICKNESS_M),
        ]
    );

    // 4th disc must be rejected (max 3 stacked discs).
    assert!(items::pick_up(&mut world, player, cw5_2));
    assert!(!items::fit_item(&mut world, player, cw5_2, eq_head), "4th CW must be rejected");
    assert!(items::put_home(&mut world, player, cw5_2));

    // Verify 0.00 mm flush center-to-center spacing along the counterweight bar!
    let p0 = world.get::<Spot>(cw5).unwrap().at.narrow();
    let p1 = world.get::<Spot>(cw25).unwrap().at.narrow();
    let p2 = world.get::<Spot>(cw15).unwrap().at.narrow();
    let expected_01 = 0.5 * (CW5_THICKNESS_M + CW25_THICKNESS_M); // 0.041 m
    let expected_12 = 0.5 * (CW25_THICKNESS_M + CW15_THICKNESS_M); // 0.031 m
    assert!(
        (p0.distance(p1) - expected_01).abs() < 1e-5,
        "5.0+2.5 spacing {} != {expected_01}",
        p0.distance(p1)
    );
    assert!(
        (p1.distance(p2) - expected_12).abs() < 1e-5,
        "2.5+1.5 spacing {} != {expected_12}",
        p1.distance(p2)
    );

    // 3. Exact multi-disc balance realism for Larkspur 80, Burrow 127, and Meridian 8!
    let disc_5 = [(CW5_MASS_KG, CW5_THICKNESS_M)];
    let disc_25_15 = [(CW25_MASS_KG, CW25_THICKNESS_M), (CW15_MASS_KG, CW15_THICKNESS_M)];
    let disc_5_25 = [(CW5_MASS_KG, CW5_THICKNESS_M), (CW25_MASS_KG, CW25_THICKNESS_M)];
    let disc_5_5 = [(CW5_MASS_KG, CW5_THICKNESS_M), (CW5_MASS_KG, CW5_THICKNESS_M)];

    // Larkspur 80 (~3.5 kg): balances smoothly with 1 × 5 kg OR 2.5 + 1.5 kg (4.0 kg)!
    let mut eq = EqSetup::on_patio();
    for discs in [&disc_5[..], &disc_25_15[..]] {
        let pos = EqSetup::ideal_cw_pos_discs(3.5, discs);
        assert!(pos > eq_sim::CW_MIN_POS_M && pos < CW_MAX_POS_M, "Larkspur ideal pos {pos}");
        eq.set_cw_pos(pos);
        assert!(eq.ra_imbalance_nm_discs(3.5, discs).abs() < 1e-3);
        assert!(eq.is_balanced_discs(3.5, discs));
        assert!(!eq.is_severely_unbalanced_discs(3.5, discs));
        assert_eq!(eq.tick_balance_drift_discs(1.0, 3.5, discs), 0.0);
    }

    // Burrow 127 (~3.9 kg): balances smoothly with 1 × 5 kg OR 2.5 + 1.5 kg (4.0 kg)!
    for discs in [&disc_5[..], &disc_25_15[..]] {
        let pos = EqSetup::ideal_cw_pos_discs(3.9, discs);
        assert!(pos > eq_sim::CW_MIN_POS_M && pos <= CW_MAX_POS_M, "Burrow ideal pos {pos}");
        eq.set_cw_pos(pos);
        assert!(eq.ra_imbalance_nm_discs(3.9, discs).abs() < 1e-3);
        assert!(eq.is_balanced_discs(3.9, discs));
        assert!(!eq.is_severely_unbalanced_discs(3.9, discs));
    }

    // Meridian 8 (5.7–6.8 kg): CANNOT balance with 1 × 5 kg alone, balances cleanly with 5.0+2.5 OR 5.0+5.0!
    for mer_mass in [5.7_f32, 6.5, 6.8] {
        eq.set_cw_pos(CW_MAX_POS_M);
        assert!(
            !eq.is_balanced_discs(mer_mass, &disc_5),
            "Meridian {mer_mass} kg must NOT balance with 1×5 kg"
        );
        assert!(eq.is_severely_unbalanced_discs(mer_mass, &disc_5));

        for discs in [&disc_5_25[..], &disc_5_5[..]] {
            let pos = EqSetup::ideal_cw_pos_discs(mer_mass, discs);
            assert!(pos > eq_sim::CW_MIN_POS_M && pos < CW_MAX_POS_M, "Meridian {mer_mass} ideal {pos}");
            eq.set_cw_pos(pos);
            assert!(eq.ra_imbalance_nm_discs(mer_mass, discs).abs() < 1e-3);
            assert!(eq.is_balanced_discs(mer_mass, discs));
            assert!(!eq.is_severely_unbalanced_discs(mer_mass, discs));
        }
    }

    // Multi-disc inertia grows with added mass and unlocked drift responds to torque sign.
    assert!(eq.ra_inertia_kg_m2_discs(6.5, &disc_5_5) > eq.ra_inertia_kg_m2_discs(6.5, &disc_5_25));
    let mut drift_eq = EqSetup::on_patio();
    drift_eq.set_cw_pos(eq_sim::CW_MIN_POS_M);
    let d_ra = drift_eq.tick_balance_drift_discs(0.5, 6.5, &disc_5_25);
    assert!(d_ra > 0.2, "tube-heavy multi-disc mount should sag positively, got {d_ra}");

    // Recommended CW mass increases monotonically with OTA mass and matches standard kit combos.
    assert!((EqSetup::recommended_cw_kg(3.5) - 4.0).abs() < 1e-4);
    assert!((EqSetup::recommended_cw_kg(6.5) - 7.5).abs() < 1e-4);
    assert!(EqSetup::recommended_cw_kg(3.5) < EqSetup::recommended_cw_kg(6.5));

    // Legacy cw_count delegation stays bit-identical to 5.0 kg discs!
    let mut probe = EqSetup::on_patio();
    probe.set_cw_pos(0.16);
    assert!((probe.ra_imbalance_nm(6.0, 2) - probe.ra_imbalance_nm_discs(6.0, &disc_5_5)).abs() < 1e-6);
    assert!((probe.ra_inertia_kg_m2(6.0, 2) - probe.ra_inertia_kg_m2_discs(6.0, &disc_5_5)).abs() < 1e-6);
    assert!((EqSetup::ideal_cw_pos(6.0, 2) - EqSetup::ideal_cw_pos_discs(6.0, &disc_5_5)).abs() < 1e-6);
}

#[test]
fn harmonic_mount_spawns_clear_fits_tripod_bolts_vixen_tubes_and_payload_ratings() {
    // 1. Realistic mount payload ratings and helper predicates.
    assert!((items::mount_max_payload_kg(PART_ALTAZ_HEAD) - 6.5).abs() < 1e-5);
    assert!((items::mount_max_payload_kg(PART_EQ_HEAD) - 7.5).abs() < 1e-5);
    assert!((items::mount_max_payload_kg(PART_HARMONIC_HEAD) - 13.5).abs() < 1e-5);
    assert!((items::mount_max_payload_kg(PART_DOB_BASE) - 12.0).abs() < 1e-5);

    assert!(items::is_equatorial_mount(PART_EQ_HEAD));
    assert!(items::is_equatorial_mount(PART_HARMONIC_HEAD));
    assert!(!items::is_equatorial_mount(PART_ALTAZ_HEAD));
    assert!(items::is_harmonic_mount(PART_HARMONIC_HEAD));
    assert!(!items::is_harmonic_mount(PART_EQ_HEAD));

    assert!(items::is_mount_overloaded(PART_ALTAZ_HEAD, 6.6));
    assert!(!items::is_mount_overloaded(PART_EQ_HEAD, 7.2));
    assert!(items::is_mount_overloaded(PART_EQ_HEAD, 7.6));
    assert!(!items::is_mount_overloaded(PART_HARMONIC_HEAD, 13.0));
    assert!(items::is_mount_overloaded(PART_HARMONIC_HEAD, 13.6));

    // 2. PART_HARMONIC_HEAD spawns clear of all yard.rs colliders AND all open/closed doors!
    let (mut world, place, gear, player) = setup_world();
    let harmonic = gear[PART_HARMONIC_HEAD as usize];
    let h_spot = *world.get::<Spot>(harmonic).unwrap();
    let h_col = *world.get::<Collider>(harmonic).unwrap();
    let h_center = h_spot.at.narrow() + h_spot.turn.turn(h_col.middle);
    let space = world.derived_before::<Space>().unwrap();
    let check = Spot { at: (h_center + Vec3::Y * 0.015).wide(), ..h_spot };
    let shrunk = Form::of(&Collider {
        size: h_col.size - Vec3::new(0.015, 0.015, 0.015),
        middle: Vec3::ZERO,
        form: h_col.form,
        ..Collider::default()
    });
    let hits = space.touching(&world, shrunk, &check, 0.0, What::layers(layer::SOLID).but(harmonic));
    assert!(hits.is_empty(), "PART_HARMONIC_HEAD overlaps shed solid(s): {hits:?}");

    for door_idx in 0..DOOR_COUNT {
        for open in [0.0_f32, 1.0_f32] {
            let door = yard::door_solid(door_idx, open);
            let dist = (door.middle - h_center).length();
            assert!(dist > 0.8, "PART_HARMONIC_HEAD too close to door {door_idx} (open={open}): {dist:.3} m");
        }
    }

    // Pickable with E from the north shed aisle.
    look_at(&mut world, place, player, Vec3::new(6.85, 0.045, -1.75), h_center);
    assert_eq!(items::target_action(&world, player), Some(ItemAction::PickUp(harmonic)));

    // 3. Fits on PART_TRIPOD, mutually exclusive with EQ Head & Alt-Az Head, uses 4 pier bolts!
    let tripod = gear[PART_TRIPOD as usize];
    let eq_head = gear[PART_EQ_HEAD as usize];
    let altaz = gear[PART_ALTAZ_HEAD as usize];
    let cw5 = gear[PART_CW5 as usize];
    let hand_pad = gear[PART_HAND_PAD as usize];

    let patio = Vec3::new(0.0, 0.035, 0.0);
    assert!(items::pick_up(&mut world, player, tripod));
    assert!(items::place_base(&mut world, player, tripod, patio, 0.0));
    assert!(items::pick_up(&mut world, player, harmonic));
    assert!(items::fit_item(&mut world, player, harmonic, tripod));
    assert_eq!(items::fitted_harmonic_head(&world, tripod), Some(harmonic));
    assert_eq!(items::fitted_equatorial_head(&world, tripod), Some(harmonic));
    assert_eq!(items::fitted_eq_head(&world, tripod), None);

    // Mutually exclusive with PART_EQ_HEAD and PART_ALTAZ_HEAD.
    assert!(items::pick_up(&mut world, player, eq_head));
    assert!(!items::fit_item(&mut world, player, eq_head, tripod));
    assert!(items::put_home(&mut world, player, eq_head));
    assert!(items::pick_up(&mut world, player, altaz));
    assert!(!items::fit_item(&mut world, player, altaz, tripod));
    assert!(items::put_home(&mut world, player, altaz));

    // Rejects counterweights (harmonic mount requires zero counterweights & has no CW bar).
    assert!(items::pick_up(&mut world, player, cw5));
    assert!(!items::fit_item(&mut world, player, cw5, harmonic));
    assert!(items::put_home(&mut world, player, cw5));

    // Pier bolts & saddle knobs are exposed; manual RA/Dec clutches & CW lock are hidden!
    let poses = items::fastener_world_poses(&world);
    for id in FastenerId::PIER_BOLTS {
        assert!(poses[id.as_u8() as usize].visible, "pier bolt {id:?} must be visible on harmonic mount");
    }
    for id in FastenerId::SADDLE_KNOBS {
        assert!(poses[id.as_u8() as usize].visible, "saddle knob {id:?} must be visible on harmonic mount");
    }
    assert!(!poses[FastenerId::ClutchRa.as_u8() as usize].visible);
    assert!(!poses[FastenerId::ClutchDec.as_u8() as usize].visible);
    assert!(!poses[FastenerId::CwLock.as_u8() as usize].visible);

    // Tightening pier bolts locks the harmonic head onto the tripod (cannot remove while bolted).
    {
        let fast_e = items::rig_fasteners_entity(&world).unwrap();
        let mut fast = world.get_mut::<RigFasteners>(fast_e).unwrap();
        assert_eq!(fast.pier_bolts_tight(), 0);
        assert!(fast.ra_locked() && fast.dec_locked(), "harmonic clutches start self-locked");
        for id in FastenerId::PIER_BOLTS {
            fast.set_immediate(id, true);
        }
    }
    assert!(!items::remove_item(&mut world, player, harmonic), "bolted harmonic head cannot be lifted");

    // Accepts GoTo hand pad on the tripod via the harmonic mount!
    assert!(items::pick_up(&mut world, player, hand_pad));
    assert!(items::fit_item(&mut world, player, hand_pad, harmonic));
    assert_eq!(items::fitted_hand_pad(&world, tripod), Some(hand_pad));

    // 4. Accepts ALL 3 Vixen OTAs cleanly with 0.00 mm flush dovetail seat & zero counterweights!
    for tube_kind in [PART_LARKSPUR_80, PART_BURROW_127, PART_MERIDIAN_8] {
        let tube = gear[tube_kind as usize];
        assert!(items::pick_up(&mut world, player, tube));
        assert!(
            items::fit_item(&mut world, player, tube, harmonic),
            "tube {tube_kind} must fit cleanly onto PART_HARMONIC_HEAD"
        );
        assert_eq!(items::active_eq_tube(&world).map(|(e, _)| e), Some(tube));
        assert!(items::eq_is_balanced(&world, tube), "tube {tube_kind} needs 0 CWs on harmonic mount");

        let rig = items::live_harmonic_rig_pose(&world).unwrap();
        let expected_seat = rig.tube_at - rig.tube_turn.up() * items::VIXEN_RAIL_OFFSET_Y;
        let expected_tube_at = expected_seat + rig.tube_turn.up() * items::vixen_rail_offset_y(tube_kind);
        let actual_tube_at = world.get::<Spot>(tube).unwrap().at.narrow();
        assert!(
            actual_tube_at.distance(expected_tube_at) < 1e-5,
            "tube {tube_kind} must sit 0.00 mm flush on harmonic saddle"
        );

        assert!(items::remove_item(&mut world, player, tube));
        assert!(items::put_home(&mut world, player, tube));
    }

    // 5. Parameterizable `harmonic_rig_pose_with_dims` moves pivot/saddle by exact requested offsets!
    let eq = EqSetup::on_patio();
    let custom_dims = HarmonicDimensions {
        pivot: Vec3::new(0.0, 0.140, 0.0),
        ra_offset_m: 0.110,
        saddle_offset_m: 0.175,
        ..HARMONIC_DEFAULT_DIMS
    };
    let pose_def = items::harmonic_rig_pose(patio, Quat::NONE, eq, 0.0);
    let pose_custom = items::harmonic_rig_pose_with_dims(patio, Quat::NONE, eq, 0.0, custom_dims);
    let expected_pivot_delta = custom_dims.pivot.y - HARMONIC_DEFAULT_DIMS.pivot.y;
    let actual_pivot_delta = (pose_custom.cradle_at - pose_def.cradle_at).length();
    assert!((actual_pivot_delta - expected_pivot_delta).abs() < 1e-5);
    let custom_bed = pose_custom.tube_at - pose_custom.tube_turn.up() * items::VIXEN_RAIL_OFFSET_Y;
    assert!(((custom_bed - pose_custom.saddle_at).length() - custom_dims.saddle_offset_m).abs() < 1e-5);

    // 6. Mount Meridian 8 + CMOS + Finder + Diagonal (0 CWs) and verify motorized EQ lockout & ±8° stops!
    let meridian = gear[PART_MERIDIAN_8 as usize];
    let cmos = gear[PART_CMOS_CAMERA as usize];
    let finder = gear[PART_FINDER_850 as usize];
    assert!(items::pick_up(&mut world, player, meridian));
    assert!(items::fit_item(&mut world, player, meridian, harmonic));
    assert!(items::pick_up(&mut world, player, cmos));
    assert!(items::fit_item(&mut world, player, cmos, meridian));
    assert!(items::pick_up(&mut world, player, finder));
    assert!(items::fit_item(&mut world, player, finder, meridian));
    assert!(items::eq_is_balanced(&world, meridian));
    assert!(!items::is_mount_overloaded(PART_HARMONIC_HEAD, items::tube_total_mass_kg(&world, meridian)));

    // Motorized EQ optics lockout blocks mouse shove while allowing electronic WASD slew.
    let start_az = 140.0 * DEG;
    let start_alt = 45.0 * DEG;
    world.insert(
        player,
        Aim {
            az: start_az,
            alt: start_alt,
            view: VIEW_CAMERA,
            flags: AIM_EQ_MOUNTED | AIM_EQ_LOCKED | AIM_MERIDIAN,
            ..Aim::default()
        },
    );
    Telescope::act(&mut world, player, &Input { look_left: 0.4, look_up: 0.3, ..Input::default() }, 0.5);
    let after_mouse = *world.get::<Aim>(player).unwrap();
    assert!((after_mouse.az - start_az).abs() < 1e-6 && (after_mouse.alt - start_alt).abs() < 1e-6);

    Telescope::act(&mut world, player, &Input { ahead: 1.0, ..Input::default() }, 1.0);
    let after_wasd = *world.get::<Aim>(player).unwrap();
    assert!(((after_wasd.alt - start_alt).abs() / DEG - EQ_MOTOR_SLEW_DEG_S).abs() < 0.02);

    // ±8° polar bolt stops enforced cleanly.
    let mut eq_mut = items::eq_setup(&world).unwrap();
    assert!(eq_mut.adjust_polar_bolt_deg(-20.0, 0.0));
    assert!((eq_mut.bolt_az_deg + BOLT_AZ_LIMIT_DEG).abs() < 1e-5);
    assert!(eq_mut.adjust_polar_bolt_deg(30.0, 0.0));
    assert!((eq_mut.bolt_az_deg - BOLT_AZ_LIMIT_DEG).abs() < 1e-5);

    // 7. Harmonic 24°/s smooth joint-space meridian flip is strictly faster than 18°/s classic GEM
    //    with zero > 2°/tick jumps!
    let mut clean_eq = EqSetup::on_patio();
    clean_eq.level_x_deg = 0.0;
    clean_eq.level_z_deg = 0.0;
    clean_eq.polar_az_err_deg = 0.0;
    clean_eq.polar_alt_err_deg = 0.0;
    let cradle_turn = items::harmonic_rig_pose(Vec3::ZERO, Quat::NONE, clean_eq, 0.0).cradle_turn;
    let target_dir = sky::pointing(185.0 * DEG, 55.0 * DEG).forward();
    let (s_ra, s_dec) = items::solve_eq_angles_for_pier(cradle_turn, target_dir, false, -80.0 * DEG);
    let (t_ra, t_dec) = items::solve_eq_angles_for_pier(cradle_turn, target_dir, true, s_ra);
    let gem_dur =
        eq_sim::meridian_flip_duration_with_rate_s(s_ra, s_dec, t_ra, t_dec, MERIDIAN_FLIP_MAX_RATE_DEG_S);
    let harm_dur = eq_sim::meridian_flip_duration_with_rate_s(
        s_ra,
        s_dec,
        t_ra,
        t_dec,
        HARMONIC_MERIDIAN_FLIP_MAX_RATE_DEG_S,
    );
    assert!(
        harm_dur < gem_dur * 0.85,
        "harmonic 24°/s flip ({harm_dur:.2}s) must beat GEM 18°/s ({gem_dur:.2}s)"
    );

    let dt = 1.0_f32 / 60.0;
    let mut prev_ra = s_ra;
    let mut prev_dec = s_dec;
    let mut t = 0.0_f32;
    let mut arrived = false;
    for _ in 0..1200 {
        t += dt;
        let (ra, dec, done) = eq_sim::sample_meridian_flip_with_rate(
            s_ra,
            s_dec,
            t_ra,
            t_dec,
            t,
            harm_dur,
            HARMONIC_MERIDIAN_FLIP_MAX_RATE_DEG_S,
        );
        assert!(ra.abs() <= RA_STOP_RAD + 1e-5);
        let step_deg = ((ra - prev_ra).hypot(dec - prev_dec)) / DEG;
        assert!(step_deg < 2.0, "harmonic flip step {step_deg:.3}° >= 2°");
        assert!(step_deg / dt <= HARMONIC_MERIDIAN_FLIP_MAX_RATE_DEG_S + 0.2);
        prev_ra = ra;
        prev_dec = dec;
        if done {
            arrived = true;
            break;
        }
    }
    assert!(arrived);
    clean_eq.ra_angle_rad = prev_ra;
    clean_eq.dec_angle_rad = prev_dec;
    let final_dir = items::harmonic_rig_pose(Vec3::ZERO, Quat::NONE, clean_eq, 0.0).tube_turn.forward();
    assert!(acos(final_dir.dot(target_dir).clamp(-1.0, 1.0)) / DEG < 0.05);
}
