//! Standalone deterministic verification suite for Gap #7 (`house_life.rs`).

use das_entity::{Audience, Component, World, read_component, write_component};
use das_math::{Vec3, exp};
use telescope_shared::house_life::{
    self, BINOCULARS_10X50, BINOCULARS_SHOWCASE_TARGETS, BINOCULARS_TABLE_POS, BINOCULARS_TABLE_YAW,
    BinocularsState, CEILING_STAR_DECAY_TAU_S, CURTAIN_BEDROOM, CURTAIN_CLOSED_WIDTH_SCALE, CURTAIN_COUNT,
    CURTAIN_DEN, CURTAIN_LIGHT_BLOCK_FRACTION, CURTAIN_LIVING, CURTAIN_OPEN_WIDTH_SCALE,
    CURTAIN_SLIDE_DURATION_S, CURTAINS, DUCK_ANIM_DURATION_S, DUCK_MIN_SQUASH, DUCK_PRESS_DURATION_S,
    FLOODLIGHT_DURATION_S, FLOODLIGHT_MAX_INTERVAL_S, FLOODLIGHT_MIN_INTERVAL_S, FLOODLIGHT_STRAY_PEAK,
    FLOODLIGHT_TOAST, FRIDGE_DOOR_HINGE, FRIDGE_LIGHT_POS, FRIDGE_MAX_ANGLE_DEG, FRIDGE_NOTES,
    FRIDGE_SWING_DURATION_S, GNOME_MIN_PLAYER_DIST_M, GNOME_SPOT_COUNT, GNOME_SPOTS, GNOME_UNSEEN_RELOCATE_S,
    GNOME_VIEW_DOT_THRESHOLD, HouseLife, HouseLifeTickInput, NEIGHBOR_FLOODLIGHT_POS, RUBBER_DUCK_POS,
    SeatId, binoculars_optics, curtain_light_spill_factor, curtain_panel_width_scale, is_spot_in_view,
    register, seat_pose,
};

#[test]
fn house_life_component_layout_registration_and_byte_roundtrip() {
    assert_eq!(HouseLife::INFO.audience, Audience::Nearby);
    assert!(!HouseLife::INFO.predicted);
    assert_eq!(size_of::<HouseLife>(), 80);
    assert_eq!(align_of::<HouseLife>(), 8);
    assert_eq!(HouseLife::INFO.size, 80);

    let mut world = World::new();
    register(&mut world);

    let mut state = HouseLife::with_seed(0xCAFE_BABE_1234_5678);
    state.sit(SeatId::BedroomBed);
    state.set_curtain_closed(CURTAIN_LIVING, true);
    state.set_fridge_open(true);
    state.cycle_fridge_note();
    state.squeeze_duck();
    state.pickup_binoculars();
    state.raise_binoculars();
    state.tick(
        HouseLifeTickInput {
            player_pos: Vec3::new(-7.0, 0.36, -16.0),
            player_forward: Vec3::new(1.0, 0.0, 0.0),
            player_indoors: true,
            bedroom_light_on: true,
        },
        0.2,
    );

    let entity = world.spawn((state,));
    let stored = *world.get::<HouseLife>(entity).expect("HouseLife attached");
    assert_eq!(stored, state);

    // Exact byte round-trip proves zero uninitialized padding.
    let mut bytes = [0u8; 80];
    write_component(&mut bytes, stored);
    let decoded = read_component::<HouseLife>(&bytes).expect("valid HouseLife bytes");
    assert_eq!(decoded, stored);

    // Invalid boolean byte (> 1) must be rejected safely by `das_entity`.
    let fridge_field = HouseLife::INFO.field("fridge_open_target").expect("fridge_open_target field");
    bytes[fridge_field.offset] = 2;
    assert!(read_component::<HouseLife>(&bytes).is_none());
}

#[test]
fn deterministic_replay_matches_bit_for_bit() {
    let run_script = || {
        let mut life = HouseLife::with_seed(42_042_042);
        let mut toast_ticks = Vec::new();
        for step in 0..4_000 {
            let dt = 0.1;
            match step {
                10 => life.sit(SeatId::LivingSofa),
                25 => life.toggle_curtain(CURTAIN_LIVING),
                40 => life.toggle_fridge(),
                60 => {
                    life.squeeze_duck();
                }
                80 => {
                    life.pickup_binoculars();
                    life.raise_binoculars();
                }
                150 => life.sit(SeatId::BedroomBed),
                400 => life.stand_up(),
                900 => life.toggle_curtain(CURTAIN_BEDROOM),
                1200 => {
                    life.cycle_fridge_note();
                }
                _ => {}
            }
            let input = HouseLifeTickInput {
                player_pos: if step < 400 {
                    Vec3::new(-5.0, 0.36, -13.0)
                } else {
                    Vec3::new(0.0, 0.035, 0.0)
                },
                player_forward: Vec3::new(0.0, 0.0, 1.0),
                player_indoors: step < 400,
                bedroom_light_on: step < 200,
            };
            let ev = life.tick(input, dt);
            if ev.floodlight_tripped {
                toast_ticks.push(step);
            }
        }
        let mut bytes = [0u8; 80];
        write_component(&mut bytes, life);
        (life, bytes, toast_ticks)
    };

    let (a, bytes_a, toasts_a) = run_script();
    let (b, bytes_b, toasts_b) = run_script();
    assert_eq!(a, b);
    assert_eq!(bytes_a, bytes_b);
    assert_eq!(toasts_a, toasts_b);
    assert!(a.gnome_moves > 0, "expected deterministic gnome relocations over 400 s");
    assert!(!toasts_a.is_empty(), "expected at least one neighbor floodlight event over 400 s");
}

#[test]
fn all_seven_seats_have_valid_poses_and_orientations() {
    assert_eq!(SeatId::ALL.len(), 7);
    let mut seated_anchors = Vec::new();

    for (idx, seat) in SeatId::ALL.into_iter().enumerate() {
        assert_eq!(seat.as_u8() as usize, idx);
        assert_eq!(SeatId::from_u8(seat.as_u8()), seat);
        let pose = seat_pose(seat);
        assert_eq!(seat.pose(), pose);
        assert_eq!(pose.seat, seat);
        assert!(pose.anchor.is_finite());
        assert!(pose.eye_height > 0.5 && pose.eye_height < 1.8);
        assert!((pose.facing.length() - 1.0).abs() < 1e-4, "facing must be unit length for {seat:?}");
        let yaw = pose.facing_yaw_rad();
        assert!((0.0..std::f32::consts::TAU).contains(&yaw));
        assert!(pose.min_pitch_rad < pose.max_pitch_rad);
        assert!(pose.default_pitch_rad >= pose.min_pitch_rad && pose.default_pitch_rad <= pose.max_pitch_rad);
        assert!((pose.eye_world_pos().y - (pose.anchor.y + pose.eye_height)).abs() < 1e-6);
        assert_eq!(pose.clamp_pitch(-10.0), pose.min_pitch_rad);
        assert_eq!(pose.clamp_pitch(10.0), pose.max_pitch_rad);
        assert_eq!(pose.clamp_pitch(f32::NAN), pose.default_pitch_rad);
        assert!(!seat.label().is_empty());

        if seat.is_seated() {
            seated_anchors.push((seat, pose.anchor));
        }
    }

    // All 6 physical furniture seats occupy distinct world positions.
    assert_eq!(seated_anchors.len(), 6);
    for i in 0..seated_anchors.len() {
        for j in (i + 1)..seated_anchors.len() {
            let d = seated_anchors[i].1.distance(seated_anchors[j].1);
            assert!(
                d > 0.5,
                "seats {:?} and {:?} overlap (dist = {d:.3} m)",
                seated_anchors[i].0,
                seated_anchors[j].0
            );
        }
    }

    // Patio observing chair faces toward the telescope pad (0, 0, -0.7).
    let chair = seat_pose(SeatId::PatioObservingChair);
    let to_pad =
        (Vec3::new(0.0, 0.0, -0.7) - Vec3::new(chair.anchor.x, 0.0, chair.anchor.z)).direction().unwrap();
    assert!(chair.facing.dot(to_pad) > 0.99);

    // Bedroom bed reclines and tilts naturally up toward the glow-in-the-dark ceiling stars.
    let bed = seat_pose(SeatId::BedroomBed);
    assert!(bed.reclined);
    assert!(bed.default_pitch_rad > 1.0, "bed should pitch sharply upward toward ceiling");
    assert!(bed.min_pitch_rad > 0.0);
    assert!(bed.max_pitch_rad > 1.45);
    assert!(bed.eye_world_pos().y < 1.25);

    // Out-of-range seat IDs fall back safely to SeatId::None.
    assert_eq!(SeatId::from_u8(99), SeatId::None);
}

#[test]
fn sitting_and_standing_transitions_blend_smoothly() {
    let mut life = HouseLife::default();
    assert_eq!(life.seat(), SeatId::None);
    assert!(!life.is_seated());
    assert_eq!(life.seat_blend, 0.0);

    life.sit(SeatId::KitchenStoolWest);
    assert_eq!(life.seat(), SeatId::KitchenStoolWest);
    assert!(life.is_seated());
    life.tick_seat(0.125);
    assert!(life.seat_blend > 0.4 && life.seat_blend < 0.6);
    life.tick_seat(0.5);
    assert_eq!(life.seat_blend, 1.0);

    // Switching directly to another seat stays seated.
    life.sit(SeatId::LivingArmchair);
    assert_eq!(life.current_seat_pose().seat, SeatId::LivingArmchair);
    assert_eq!(life.seat_blend, 1.0);

    // Standing up smoothly blends back down to 0.
    life.stand_up();
    assert!(!life.is_seated());
    life.tick_seat(0.125);
    assert!(life.seat_blend > 0.4 && life.seat_blend < 0.6);
    life.tick_seat(0.5);
    assert_eq!(life.seat_blend, 0.0);
}

#[test]
fn bedroom_ceiling_stars_charge_with_lamp_and_decay_over_120s() {
    let mut life = HouseLife::default();
    assert_eq!(life.ceiling_star_charge, 0.0);

    // Charging while bedroom light is ON: phosphor builds rapidly, but lamp washes out visible glow.
    let mut prev_charge = 0.0;
    for _ in 0..40 {
        let visible = life.ceiling_stars_glow(true, 1.0);
        assert_eq!(visible, 0.0, "room lamp washes out glow-in-the-dark stickers while lit");
        assert!(life.ceiling_star_charge > prev_charge);
        prev_charge = life.ceiling_star_charge;
    }
    assert!(life.ceiling_star_charge > 0.99, "expected >99% charge after 40 s under bedroom light");

    // Flip bedroom light OFF: ceiling stars immediately glow brightly!
    let initial_glow = life.ceiling_stars_glow(false, 0.0);
    assert!((initial_glow - life.ceiling_star_charge).abs() < 1e-6);
    assert!(initial_glow > 0.99);

    // Decay over 120 s (1/e lifetime) in 1 s steps matches exact exponential law.
    let mut glow_60 = 0.0;
    let mut glow_120 = 0.0;
    for sec in 1..=240 {
        let g = life.ceiling_stars_glow(false, 1.0);
        if sec == 60 {
            glow_60 = g;
        } else if sec == 120 {
            glow_120 = g;
        }
    }
    let glow_240 = life.ceiling_star_charge;
    assert!((glow_60 - initial_glow * exp(-60.0 / CEILING_STAR_DECAY_TAU_S)).abs() < 1e-4);
    assert!((glow_120 - initial_glow * exp(-1.0)).abs() < 1e-4);
    assert!((glow_240 - initial_glow * exp(-2.0)).abs() < 1e-4);
    assert!(glow_120 > 0.30 && glow_120 < 0.42, "still softly glowing around 120 s: {glow_120}");
    assert!(glow_240 < glow_120);
}

#[test]
fn curtains_slide_smoothly_over_450ms_and_scale_width() {
    assert_eq!(CURTAIN_COUNT, 3);
    assert_eq!(CURTAINS.len(), 3);
    assert!((CURTAIN_SLIDE_DURATION_S - 0.45).abs() < 1e-6);

    let mut life = HouseLife::default();
    for i in 0..CURTAIN_COUNT {
        assert!(!life.is_curtain_target_closed(i));
        assert_eq!(life.curtain_closed_t(i), 0.0);
        assert!((life.curtain_width_scale(i) - CURTAIN_OPEN_WIDTH_SCALE).abs() < 1e-6);
    }

    // Close Living Room and Den curtains; leave Bedroom open.
    life.toggle_curtain(CURTAIN_LIVING);
    life.set_curtain_closed(CURTAIN_DEN, true);
    assert!(life.is_curtain_target_closed(CURTAIN_LIVING));
    assert!(!life.is_curtain_target_closed(CURTAIN_BEDROOM));
    assert!(life.is_curtain_target_closed(CURTAIN_DEN));

    // Halfway through the 0.45 s slide.
    life.tick_curtains(0.225);
    assert!((life.curtain_closed_t(CURTAIN_LIVING) - 0.5).abs() < 1e-5);
    assert_eq!(life.curtain_closed_t(CURTAIN_BEDROOM), 0.0);
    assert!((life.curtain_closed_t(CURTAIN_DEN) - 0.5).abs() < 1e-5);
    assert!((life.curtain_width_scale(CURTAIN_LIVING) - 0.61).abs() < 1e-5);

    // Finish closing at 0.45 s total.
    life.tick_curtains(0.225);
    assert!((life.curtain_closed_t(CURTAIN_LIVING) - 1.0).abs() < 1e-5);
    assert!((life.curtain_width_scale(CURTAIN_LIVING) - CURTAIN_CLOSED_WIDTH_SCALE).abs() < 1e-5);

    // Reverse Living Room back open.
    life.toggle_curtain(CURTAIN_LIVING);
    life.tick_curtains(0.45);
    assert_eq!(life.curtain_closed_t(CURTAIN_LIVING), 0.0);
    assert!((curtain_panel_width_scale(-0.5) - 0.22).abs() < 1e-6);
    assert!((curtain_panel_width_scale(1.5) - 1.00).abs() < 1e-6);

    // Out-of-bounds indices are safely ignored.
    life.toggle_curtain(99);
    life.set_curtain_closed(99, true);
    assert_eq!(life.curtain_closed_t(99), 0.0);
}

#[test]
fn curtain_light_spill_blocks_85_percent_preserving_bortle4_dark_adaptation() {
    assert!((CURTAIN_LIGHT_BLOCK_FRACTION - 0.85).abs() < 1e-6);
    assert!((curtain_light_spill_factor(0.0) - 1.0).abs() < 1e-6);
    assert!((curtain_light_spill_factor(0.5) - 0.575).abs() < 1e-6);
    assert!((curtain_light_spill_factor(1.0) - 0.15).abs() < 1e-6);
    assert!((curtain_light_spill_factor(-2.0) - 1.0).abs() < 1e-6);
    assert!((curtain_light_spill_factor(2.0) - 0.15).abs() < 1e-6);

    let mut life = HouseLife::default();
    let open_stray = life.attenuated_indoor_stray_lamps(true, true, true);
    assert!((open_stray - 0.30).abs() < 1e-6);

    // Draw all 3 curtains shut: indoor stray light escaping to patio drops by 85% (0.30 -> 0.045).
    for i in 0..CURTAIN_COUNT {
        life.set_curtain_closed(i, true);
    }
    life.tick_curtains(CURTAIN_SLIDE_DURATION_S);
    let shut_stray = life.attenuated_indoor_stray_lamps(true, true, true);
    assert!((shut_stray - open_stray * 0.15).abs() < 1e-5);
    assert!((shut_stray - 0.045).abs() < 1e-5);

    // Turning off room lamps gives zero stray light regardless of curtains.
    assert_eq!(life.attenuated_indoor_stray_lamps(false, false, false), 0.0);
}

#[test]
fn fridge_hinge_angle_interior_light_and_stray_glare() {
    let hinge = FRIDGE_DOOR_HINGE;
    let bulb = FRIDGE_LIGHT_POS;
    assert!(hinge.is_finite() && bulb.is_finite());
    assert!(bulb.x > hinge.x, "interior bulb sits inside east-wall fridge body");

    let mut life = HouseLife::default();
    assert_eq!(life.fridge_angle_deg(), 0.0);
    assert_eq!(life.fridge_light_intensity(), 0.0);
    assert_eq!(life.fridge_stray_lamps(), 0.0);
    assert_eq!(life.fridge_kitchen_exposure(), 0.0);

    // Open fridge door smoothly from 0° to FRIDGE_MAX_ANGLE_DEG.
    life.toggle_fridge();
    assert!(life.fridge_open_target);
    life.tick_fridge(FRIDGE_SWING_DURATION_S * 0.5);
    assert!((life.fridge_angle_deg() - FRIDGE_MAX_ANGLE_DEG * 0.5).abs() < 1e-4);
    assert!(life.fridge_light_intensity() > 0.9, "interior bulb clicks on once door cracks open");
    assert!(life.fridge_stray_lamps() > 0.0);

    life.tick_fridge(FRIDGE_SWING_DURATION_S * 0.5);
    assert!((life.fridge_angle_deg() - FRIDGE_MAX_ANGLE_DEG).abs() < 1e-4);
    assert!((life.fridge_angle_rad() - FRIDGE_MAX_ANGLE_DEG * house_life::DEG).abs() < 1e-5);
    assert_eq!(life.fridge_light_intensity(), 1.0);
    assert!(life.fridge_stray_lamps() > 0.04 && life.fridge_stray_lamps() <= 0.07);
    assert!(life.fridge_kitchen_exposure() > 0.2);

    // Close door back to 0° -> interior lamp switches cleanly off.
    life.set_fridge_open(false);
    life.tick_fridge(FRIDGE_SWING_DURATION_S);
    assert_eq!(life.fridge_angle_deg(), 0.0);
    assert_eq!(life.fridge_light_intensity(), 0.0);
    assert_eq!(life.fridge_stray_lamps(), 0.0);
}

#[test]
fn fridge_notes_cycle_through_all_four_handwritten_magnets() {
    assert_eq!(FRIDGE_NOTES.len(), 4);
    let expected = [
        "Don't forget the red headlamp! — M",
        "Mars opposition tonight! Look SE",
        "Leftover chili — microwave 2 min",
        "Clear Sky Chart: 5/5 Transparency",
    ];
    assert_eq!(FRIDGE_NOTES, expected);

    let mut life = HouseLife::default();
    assert_eq!(life.current_fridge_note(), expected[0]);
    assert_eq!(life.cycle_fridge_note(), expected[1]);
    assert_eq!(life.cycle_fridge_note(), expected[2]);
    assert_eq!(life.cycle_fridge_note(), expected[3]);
    assert_eq!(life.cycle_fridge_note(), expected[0]);
    assert_eq!(life.current_fridge_note(), expected[0]);
}

#[test]
fn rubber_duck_squash_bounce_kinematics_and_squeak_counter() {
    assert!(RUBBER_DUCK_POS.is_finite());
    assert!((RUBBER_DUCK_POS.y - 0.94).abs() < 1e-5, "duck perches on bathroom tub rim");

    let mut life = HouseLife::default();
    assert_eq!(life.duck_squeaks, 0);
    assert_eq!(life.duck_squash_scale(), 1.0);
    assert_eq!(life.duck_squash_vec3(), Vec3::new(1.0, 1.0, 1.0));

    // Press E -> squeak count increments, starts at 1.0 and compresses to 0.62 at peak press.
    assert_eq!(life.squeeze_duck(), 1);
    assert_eq!(life.duck_squeaks, 1);
    assert!((life.duck_squash_scale() - 1.0).abs() < 1e-5);

    life.tick_duck(DUCK_PRESS_DURATION_S);
    let min_scale = life.duck_squash_scale();
    assert!(
        (min_scale - DUCK_MIN_SQUASH).abs() < 1e-4,
        "expected peak squash near {DUCK_MIN_SQUASH}, got {min_scale}"
    );
    let v = life.duck_squash_vec3();
    assert!((v.x * v.y * v.z - 1.0).abs() < 1e-4, "squash/stretch must conserve volume: {v:?}");
    assert!(v.x > 1.2 && v.z > 1.2, "horizontal bulge during vertical compression");

    // Sample harmonic rebound across remaining duration: must overshoot > 1.0 and settle at 1.0.
    let mut saw_overshoot = false;
    let mut saw_second_dip = false;
    let mut passed_overshoot = false;
    for _ in 0..120 {
        life.tick_duck(0.005);
        let s = life.duck_squash_scale();
        if s > 1.08 {
            saw_overshoot = true;
            passed_overshoot = true;
        }
        if passed_overshoot && s < 0.96 {
            saw_second_dip = true;
        }
    }
    assert!(saw_overshoot, "rubber duck should bounce above 1.0 after compression");
    assert!(saw_second_dip, "rubber duck should exhibit damped harmonic oscillation");

    // After full duration, rests cleanly at 1.0.
    life.tick_duck(DUCK_ANIM_DURATION_S);
    assert_eq!(life.duck_anim_t, 0.0);
    assert_eq!(life.duck_squash_scale(), 1.0);

    // Re-squeezing increments counter again.
    assert_eq!(life.squeeze_duck(), 2);
    assert_eq!(life.duck_squeaks, 2);
}

#[test]
fn gnome_never_teleports_while_player_is_looking() {
    let mut life = HouseLife::with_seed(12345);
    let gnome_pos = life.gnome_spot().pos;
    let player_pos = Vec3::new(0.0, 0.035, 0.0); // > 6 m away from spot 0 (-2.94, 0, -5.87)
    let toward_gnome = (gnome_pos - player_pos).direction().unwrap();
    assert!(is_spot_in_view(gnome_pos, player_pos, toward_gnome, false));

    // Staring at the gnome for 120 s outdoors never lets it move.
    for _ in 0..120 {
        let moved = life.tick_gnome(player_pos, toward_gnome, false, 1.0);
        assert!(!moved);
    }
    assert_eq!(life.gnome_moves, 0);
    assert_eq!(life.gnome_spot_index(), 0);
    assert_eq!(life.gnome_unseen_s, 0.0);

    // Looking away for 40 s builds unseen timer, then glancing back resets it immediately.
    let away = -toward_gnome;
    assert!(!life.tick_gnome(player_pos, away, false, 40.0));
    assert!((life.gnome_unseen_s - 40.0).abs() < 1e-5);
    assert!(!life.tick_gnome(player_pos, toward_gnome, false, 0.5));
    assert_eq!(life.gnome_unseen_s, 0.0);
    assert_eq!(life.gnome_moves, 0);
}

#[test]
fn gnome_never_teleports_when_player_is_within_3_5_metres() {
    let mut life = HouseLife::with_seed(98765);
    let gnome_pos = life.gnome_spot().pos;
    let close_pos = gnome_pos + Vec3::new(0.0, 0.0, 2.0); // 2.0 m < 3.5 m
    let facing_away = Vec3::new(0.0, 0.0, 1.0); // dot = -1.0 < 0.15

    assert!(gnome_pos.distance(close_pos) < GNOME_MIN_PLAYER_DIST_M);
    assert!(!is_spot_in_view(gnome_pos, close_pos, facing_away, false));

    // Even after 90 s unobserved, gnome refuses to teleport while player is closer than 3.5 m.
    for _ in 0..90 {
        assert!(!life.tick_gnome(close_pos, facing_away, false, 1.0));
    }
    assert_eq!(life.gnome_moves, 0);
    assert_eq!(life.gnome_spot_index(), 0);
    assert!(life.gnome_unseen_s >= GNOME_UNSEEN_RELOCATE_S);

    // Step beyond 3.5 m while still facing away -> gnome immediately relocates out of view!
    let far_pos = gnome_pos + Vec3::new(0.0, 0.0, 5.0);
    assert!(life.tick_gnome(far_pos, facing_away, false, 0.1));
    assert_eq!(life.gnome_moves, 1);
    assert_ne!(life.gnome_spot_index(), 0);
    assert!(
        !is_spot_in_view(life.gnome_spot().pos, far_pos, facing_away, false),
        "gnome must never teleport into player's field of view"
    );
}

#[test]
fn gnome_relocates_when_unseen_or_indoors_and_never_into_frustum() {
    assert_eq!(GNOME_SPOTS.len(), GNOME_SPOT_COUNT);
    assert!((GNOME_VIEW_DOT_THRESHOLD - 0.15).abs() < 1e-6);

    let mut life = HouseLife::with_seed(0xBEEF_1234);
    let player_pos = Vec3::new(0.0, 0.035, 0.0);

    // Cycle 8 relocations outdoors while always looking opposite the current gnome.
    let mut visited = [false; GNOME_SPOT_COUNT];
    visited[life.gnome_spot_index()] = true;
    for move_num in 1..=8 {
        let cur_pos = life.gnome_spot().pos;
        let away = (player_pos - cur_pos).direction().unwrap();
        assert!(cur_pos.distance(player_pos) >= GNOME_MIN_PLAYER_DIST_M);

        // Just under 45 s: still hasn't moved.
        assert!(!life.tick_gnome(player_pos, away, false, 44.5));
        assert_eq!(life.gnome_moves, move_num - 1);

        // Crossing 45 s triggers relocation to a different, out-of-view spot.
        let prev_idx = life.gnome_spot_index();
        assert!(life.tick_gnome(player_pos, away, false, 1.0));
        assert_eq!(life.gnome_moves, move_num);
        assert_ne!(life.gnome_spot_index(), prev_idx);
        assert_eq!(life.gnome_unseen_s, 0.0);
        assert!(
            !is_spot_in_view(life.gnome_spot().pos, player_pos, away, false),
            "new gnome spot {:?} appeared inside camera frustum",
            life.gnome_spot()
        );
        visited[life.gnome_spot_index()] = true;
    }
    assert!(visited.iter().filter(|&&v| v).count() >= 3, "gnome should wander across multiple yard spots");

    // Indoors: even looking directly toward the gnome's world position counts as unseen!
    let indoor_pos = Vec3::new(-2.0, 0.36, -12.0);
    let toward_gnome = (life.gnome_spot().pos - indoor_pos).direction().unwrap();
    let before = life.gnome_moves;
    assert!(!is_spot_in_view(life.gnome_spot().pos, indoor_pos, toward_gnome, true));
    assert!(life.tick_gnome(indoor_pos, toward_gnome, true, 46.0));
    assert_eq!(life.gnome_moves, before + 1);
}

#[test]
fn neighbor_floodlight_cycles_240_to_360s_with_7s_halogen_pulse() {
    let mut life = HouseLife::with_seed(0x0011_2233_4455_6677);
    assert!(!life.is_floodlight_on());
    assert_eq!(life.floodlight_intensity, 0.0);
    assert_eq!(life.neighbor_stray_lamps(), 0.0);
    assert!(
        (FLOODLIGHT_MIN_INTERVAL_S..=FLOODLIGHT_MAX_INTERVAL_S).contains(&life.floodlight_cooldown_s),
        "initial cooldown {:.1} s outside 240..=360 s",
        life.floodlight_cooldown_s
    );

    let dt = 0.05;
    let mut t = 0.0_f32;
    let mut trip_times = Vec::new();
    let mut pulse_durations = Vec::new();
    let mut pulse_peaks = Vec::new();
    let mut pulse_start = None;
    let mut current_peak = 0.0_f32;

    // Simulate 1100 s (~3-4 full neighbor floodlight cycles).
    for _ in 0..22_000 {
        let ev = life.tick(
            HouseLifeTickInput {
                player_pos: Vec3::new(0.0, 0.035, 0.0),
                player_forward: Vec3::new(0.0, 0.0, -1.0),
                player_indoors: false,
                bedroom_light_on: false,
            },
            dt,
        );
        t += dt;

        if ev.floodlight_tripped {
            assert_eq!(ev.floodlight_toast, Some(FLOODLIGHT_TOAST));
            trip_times.push(t);
            pulse_start = Some(t);
            current_peak = 0.0;
        } else {
            assert_eq!(ev.floodlight_toast, None);
        }

        if life.is_floodlight_on() {
            current_peak = current_peak.max(life.floodlight_intensity);
            // Stray glare and outdoor exposure track intensity; indoors stays shielded.
            assert!(
                (life.neighbor_stray_lamps() - FLOODLIGHT_STRAY_PEAK * life.floodlight_intensity).abs()
                    < 1e-6
            );
            assert_eq!(life.neighbor_white_exposure(true), 0.0);
            if life.floodlight_intensity > 0.0 {
                assert!(life.neighbor_white_exposure(false) > 0.0);
            }
        } else if let Some(start) = pulse_start.take() {
            pulse_durations.push(t - start);
            pulse_peaks.push(current_peak);
            assert_eq!(life.floodlight_intensity, 0.0);
            assert_eq!(life.neighbor_stray_lamps(), 0.0);
        }
    }

    assert!(trip_times.len() >= 3, "expected >=3 floodlight trips in 1100 s, got {}", trip_times.len());
    assert_eq!(life.floodlight_trips as usize, trip_times.len());

    // Every pulse lasts 7.0 s and reaches full peak halogen intensity 1.0.
    for (dur, peak) in pulse_durations.iter().zip(pulse_peaks.iter()) {
        assert!((*dur - FLOODLIGHT_DURATION_S).abs() <= dt * 1.5, "pulse duration {dur:.3} s != 7.0 s");
        assert!((*peak - 1.0).abs() < 1e-4, "expected peak halogen intensity 1.0, got {peak}");
    }

    // Every quiet gap between pulses falls inside 240..=360 s.
    for w in trip_times.windows(2) {
        let gap = (w[1] - w[0]) - FLOODLIGHT_DURATION_S;
        assert!(
            (FLOODLIGHT_MIN_INTERVAL_S - 0.1..=FLOODLIGHT_MAX_INTERVAL_S + 0.1).contains(&gap),
            "floodlight quiet interval {gap:.2} s outside [240, 360]"
        );
    }
}

#[test]
fn floodlight_halogen_ramp_up_hold_and_decay_shape() {
    assert!(NEIGHBOR_FLOODLIGHT_POS.is_finite() && NEIGHBOR_FLOODLIGHT_POS.x > 12.5);
    let mut life = HouseLife { floodlight_cooldown_s: 0.0, ..Default::default() };

    // Trip on and advance 0.15 s -> mid halogen warm-up (strictly between 0 and 1).
    assert!(life.tick_floodlight(0.15));
    assert!(life.is_floodlight_on());
    assert!(life.floodlight_intensity > 0.2 && life.floodlight_intensity < 0.95);

    // Mid-burst (3.0 s total) -> full 1.0 intensity.
    assert!(!life.tick_floodlight(2.85));
    assert_eq!(life.floodlight_intensity, 1.0);
    assert!((life.neighbor_stray_lamps() - FLOODLIGHT_STRAY_PEAK).abs() < 1e-6);

    // Tail afterglow (6.75 s total, 0.25 s before off) -> decaying smoothly between 0 and 1.
    assert!(!life.tick_floodlight(3.75));
    assert!(life.floodlight_intensity > 0.05 && life.floodlight_intensity < 0.5);

    // Past 7.0 s -> clicks cleanly back off and schedules next 240..=360 s cooldown.
    assert!(!life.tick_floodlight(0.30));
    assert!(!life.is_floodlight_on());
    assert_eq!(life.floodlight_intensity, 0.0);
    assert_eq!(life.neighbor_stray_lamps(), 0.0);
    assert!(life.floodlight_cooldown_s >= FLOODLIGHT_MIN_INTERVAL_S - 0.1);
    assert!(life.floodlight_cooldown_s <= FLOODLIGHT_MAX_INTERVAL_S);
}

#[test]
fn binoculars_state_machine_pickup_raise_lower_and_put_down() {
    let mut life = HouseLife::default();
    assert_eq!(life.binoculars_state(), BinocularsState::OnCoffeeTable);
    assert!(!life.binoculars_state().is_carried());
    assert!(!life.binoculars_state().is_raised());

    // Cannot raise or toggle while still resting on the coffee table.
    assert!(!life.raise_binoculars());
    assert!(!life.toggle_binoculars_raised());
    assert!(!life.put_down_binoculars());

    // Pick up from coffee table -> Pocketed.
    assert!(life.pickup_binoculars());
    assert_eq!(life.binoculars_state(), BinocularsState::Pocketed);
    assert!(life.binoculars_state().is_carried());
    assert!(!life.binoculars_state().is_raised());
    assert!(!life.pickup_binoculars(), "cannot pick up twice");

    // Raise to eyes and lower back to pocket.
    assert!(life.raise_binoculars());
    assert_eq!(life.binoculars_state(), BinocularsState::RaisedToEyes);
    assert!(life.binoculars_state().is_raised());
    assert!(life.lower_binoculars());
    assert_eq!(life.binoculars_state(), BinocularsState::Pocketed);

    // Toggle raised <-> pocketed.
    assert!(life.toggle_binoculars_raised());
    assert_eq!(life.binoculars_state(), BinocularsState::RaisedToEyes);
    assert!(life.toggle_binoculars_raised());
    assert_eq!(life.binoculars_state(), BinocularsState::Pocketed);

    // Put back down from RaisedToEyes works cleanly.
    assert!(life.raise_binoculars());
    assert!(life.put_down_binoculars());
    assert_eq!(life.binoculars_state(), BinocularsState::OnCoffeeTable);

    // Table interaction helper toggles pickup <-> put-down.
    assert_eq!(life.interact_binoculars_table(), BinocularsState::Pocketed);
    assert_eq!(life.interact_binoculars_table(), BinocularsState::OnCoffeeTable);
}

#[test]
fn binoculars_10x50_optical_specs_and_coffee_table_anchor() {
    let opt = binoculars_optics();
    assert_eq!(opt, BINOCULARS_10X50);
    assert_eq!(opt.magnification, 10.0);
    assert_eq!(opt.aperture_mm, 50.0);
    assert!((opt.true_fov_deg - 6.5).abs() < 1e-6);
    assert!((opt.true_fov_rad - 6.5 * house_life::DEG).abs() < 1e-6);
    assert!((opt.exit_pupil_mm - (opt.aperture_mm / opt.magnification)).abs() < 1e-6);
    assert!((opt.exit_pupil_mm - 5.0).abs() < 1e-6);
    assert!((opt.apparent_fov_deg - 65.0).abs() < 1e-5);
    assert!(!opt.inverted, "Porro-prism 10x50 binoculars give an upright view");
    assert!(!opt.mirror_flipped, "Porro-prism 10x50 binoculars are unflipped");

    // Showcase targets include Milky Way, M31, M45 Pleiades, Double Cluster.
    assert!(BINOCULARS_SHOWCASE_TARGETS.contains(&"Milky Way"));
    assert!(BINOCULARS_SHOWCASE_TARGETS.contains(&"M31"));
    assert!(BINOCULARS_SHOWCASE_TARGETS.contains(&"M45 Pleiades"));
    assert!(BINOCULARS_SHOWCASE_TARGETS.contains(&"Double Cluster"));

    // Resting position matches living room coffee table top (y = 0.768 m).
    let table_pos = BINOCULARS_TABLE_POS;
    let table_yaw = BINOCULARS_TABLE_YAW;
    assert!((table_pos.y - 0.768).abs() < 1e-5);
    assert!(table_pos.x < -5.0 && table_pos.z < -12.0);
    assert!(table_yaw.is_finite() && table_yaw > 0.0);
}

#[test]
fn unified_tick_combines_stray_lamps_and_events() {
    let mut life = HouseLife { floodlight_cooldown_s: 0.5, ..Default::default() };
    life.set_fridge_open(true);
    life.set_curtain_closed(CURTAIN_LIVING, true);
    life.sit(SeatId::PatioObservingChair);

    // Tick 0.5 s: fridge opens, living curtain closes, seat blends, and floodlight trips!
    let ev = life.tick(
        HouseLifeTickInput {
            player_pos: Vec3::new(-2.11, 0.035, 2.045),
            player_forward: Vec3::new(0.0, 0.0, 1.0),
            player_indoors: false,
            bedroom_light_on: false,
        },
        0.6,
    );
    assert_eq!(life.sim_ticks, 1);
    assert!(ev.floodlight_tripped);
    assert_eq!(ev.floodlight_toast, Some(FLOODLIGHT_TOAST));
    assert_eq!(life.curtain_closed_t(CURTAIN_LIVING), 1.0);
    assert_eq!(life.fridge_angle_deg(), FRIDGE_MAX_ANGLE_DEG);
    assert!(life.total_extra_stray_lamps() > life.fridge_stray_lamps());
    assert!(
        (life.total_extra_stray_lamps() - (life.fridge_stray_lamps() + life.neighbor_stray_lamps())).abs()
            < 1e-6
    );
}

#[test]
fn non_finite_and_negative_inputs_never_produce_nans() {
    let mut life = HouseLife::default();
    life.squeeze_duck();
    life.toggle_curtain(CURTAIN_LIVING);
    life.toggle_fridge();

    for bad_dt in [-5.0, 0.0, f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        let ev = life.tick(
            HouseLifeTickInput {
                player_pos: Vec3::new(f32::NAN, 0.0, 0.0),
                player_forward: Vec3::ZERO,
                player_indoors: false,
                bedroom_light_on: false,
            },
            bad_dt,
        );
        assert!(ev.ceiling_stars_glow.is_finite());
        assert!(life.ceiling_star_charge.is_finite());
        assert!(life.seat_blend.is_finite());
        assert!(life.curtain_living.is_finite());
        assert!(life.fridge_open_t.is_finite());
        assert!(life.duck_anim_t.is_finite());
        assert!(life.gnome_unseen_s.is_finite());
        assert!(life.floodlight_cooldown_s.is_finite());
        assert!(life.floodlight_elapsed_s.is_finite());
        assert!(life.floodlight_intensity.is_finite());
        assert!(life.duck_squash_scale().is_finite());
        assert!(life.total_extra_stray_lamps().is_finite());
    }
}
