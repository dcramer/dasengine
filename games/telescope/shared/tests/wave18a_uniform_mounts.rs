//! Wave 18A deterministic unit & integration verification suite:
//! 1. Uniform Vixen mounts (Meridian 8 on Alt-Az Head + EQ Head; Bahtinov on both 8" OTAs).
//! 2. Real stackable dual 5 kg counterweights & heavy SCT weighting.
//! 3. Motorized EQ optics-mode lockout, VIEW_GRAB clutch lockout, manual Alt-Az/Dob panning,
//!    and ±8° polar bolt + 20°..=60° latitude hard stops.
//! 4. Silky-smooth continuous joint-space meridian flip (zero > 2°/tick jumps).
//! 5. Atmospheric weather & seeing conditions (Crystal -> Poor, airmass sec(z)^0.6, dew scaling).

use das_entity::{Entity, World};
use das_game::{Game, new_world};
use das_math::{Quat, Vec3, acos, atan2};
use das_movement::{Legs, Walker, eyes};
use das_physics::{Collider, Form, Space, What, form, layer};
use das_place::{Place, Spot};
use telescope_shared::{
    AIM_EQ_LOCKED, AIM_EQ_MOUNTED, AIM_MERIDIAN, Aim, EQ_MOTOR_FINE_DEG_S, EQ_MOTOR_SLEW_DEG_S, FINE,
    GuideCommand, Input, STAND_EYES, STAND_HEIGHT, Telescope, VIEW_CAMERA, VIEW_EQ_AIM, VIEW_EQ_POLAR,
    VIEW_EQ_TILT, VIEW_GRAB,
    eq_sim::{
        self, BOLT_AZ_LIMIT_DEG, CW_MAX_POS_M, CW5_THICKNESS_M, EqSetup, LAT_MAX_DEG, LAT_MIN_DEG,
        MERIDIAN_FLIP_MAX_RATE_DEG_S, RA_STOP_RAD,
    },
    fasteners::FastenerId,
    house_state::{PLAYER_SPAWN, PLAYER_SPAWN_YAW},
    items::{self, GearItem, ItemAction, PART_COUNT},
    optics_sim::{
        self, RigOptics, TUBE_BIG_TUB_8, TUBE_BURROW_127, TUBE_LARKSPUR_80, TUBE_MERIDIAN_8,
        weather_humidity_scale, weather_seeing_arcsec, weather_transparency,
    },
    seasons::{NightConfig, WEATHER_AVERAGE, WEATHER_CRYSTAL, WEATHER_GOOD, WEATHER_POOR, WeatherMode},
    sky::{self, DEG},
};

fn setup_world() -> (World, Entity, [Entity; PART_COUNT], Entity) {
    let mut world = new_world::<Telescope>();
    world.tick = 1;
    let place =
        world.spawn((Spot::default(), Place { gravity: Vec3::new(0.0, -9.81, 0.0), ..Place::default() }));
    for solid in telescope_shared::yard::layout() {
        world.spawn((
            Spot { at: solid.middle.wide(), turn: solid.turn, place },
            Collider { size: solid.size, form: solid.form, ..Collider::default() },
        ));
    }
    let root = world.spawn((
        Spot { at: Vec3::ZERO.wide(), place, ..Spot::default() },
        RigOptics::default(),
        NightConfig::default(),
    ));
    let _ = root;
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
    let dir = delta.direction_or(-Vec3::Z);
    assert!(eye.turn.forward().dot(dir) > 0.999);
}

#[test]
fn meridian_8_fits_cleanly_onto_altaz_and_eq_and_bahtinov_fits_both_8_inch_tubes() {
    // 1. Uniform Vixen interface classification.
    assert!(items::is_altaz_tube(items::PART_LARKSPUR_80));
    assert!(items::is_altaz_tube(items::PART_BURROW_127));
    assert!(items::is_altaz_tube(items::PART_MERIDIAN_8));
    assert!(!items::is_altaz_tube(items::PART_BIG_TUB_8));

    assert!(items::accepts_bahtinov(items::PART_BIG_TUB_8));
    assert!(items::accepts_bahtinov(items::PART_MERIDIAN_8));
    assert!(!items::accepts_bahtinov(items::PART_LARKSPUR_80));
    assert!(!items::accepts_bahtinov(items::PART_BURROW_127));

    let (mut world, _, gear, player) = setup_world();
    let tripod = gear[items::PART_TRIPOD as usize];
    let altaz = gear[items::PART_ALTAZ_HEAD as usize];
    let meridian = gear[items::PART_MERIDIAN_8 as usize];
    let bahtinov = gear[items::PART_BAHTINOV as usize];
    let dob_base = gear[items::PART_DOB_BASE as usize];
    let dob = gear[items::PART_BIG_TUB_8 as usize];
    let larkspur = gear[items::PART_LARKSPUR_80 as usize];

    // Place Tripod + Alt-Az Head on patio and mount Meridian 8 cleanly onto Alt-Az Head!
    let patio = Vec3::new(0.0, 0.035, 0.0);
    assert!(items::pick_up(&mut world, player, tripod));
    assert!(items::place_base(&mut world, player, tripod, patio, 0.0));
    assert!(items::pick_up(&mut world, player, altaz));
    assert!(items::fit_item(&mut world, player, altaz, tripod));
    assert!(items::pick_up(&mut world, player, meridian));
    assert!(
        items::fit_item(&mut world, player, meridian, altaz),
        "Meridian 8 must fit cleanly onto Alt-Az Head"
    );

    // Verify 0.00 mm flush dovetail seat on pitching altaz_saddle across altitudes (zero penetration).
    let head_at = patio + Vec3::Y * items::TRIPOD_TOP_HEIGHT;
    for alt_deg in [0.0_f32, 30.0, 60.0, 85.0] {
        {
            let mut g = world.get_mut::<GearItem>(meridian).unwrap();
            g.az = 45.0 * DEG;
            g.alt = alt_deg * DEG;
        }
        items::sync_fitted_transforms(&mut world);
        let head_turn = Quat::around(Vec3::Y, -45.0 * DEG);
        let (pivot, saddle_turn) = items::altaz_saddle_pose(head_at, head_turn, alt_deg * DEG);
        let expected_seat = pivot + saddle_turn.turn(items::ALTAZ_SADDLE_SEAT_LOCAL);
        let actual_spot = *world.get::<Spot>(meridian).unwrap();
        let err_mm = actual_spot.at.narrow().distance(expected_seat) * 1000.0;
        assert!(
            err_mm < 0.01,
            "Meridian 8 on altaz_saddle at {alt_deg}° must sit 0.00 mm flush, got {err_mm:.4} mm"
        );
    }

    // Bahtinov 8" mask fits cleanly on Meridian 8 (front corrector rim)!
    assert!(items::pick_up(&mut world, player, bahtinov));
    assert!(
        items::fit_item(&mut world, player, bahtinov, meridian),
        "8\" Bahtinov mask must fit cleanly onto Meridian 8"
    );
    let mask_spot = *world.get::<Spot>(bahtinov).unwrap();
    let mer_spot = *world.get::<Spot>(meridian).unwrap();
    let expected_mask_pos = mer_spot.at.narrow() + mer_spot.turn.turn(Vec3::new(0.0, 0.146, -0.220));
    assert!(mask_spot.at.narrow().distance(expected_mask_pos) < 1e-4);

    // Remove Bahtinov from Meridian 8 and verify it also fits Big Tub 8 (when cap is off, rejected when cap is on).
    assert!(items::remove_item(&mut world, player, bahtinov));
    assert!(items::put_home(&mut world, player, bahtinov));
    assert!(items::pick_up(&mut world, player, dob_base));
    assert!(items::place_base(&mut world, player, dob_base, Vec3::new(-1.5, 0.035, 0.0), 0.0));
    assert!(items::pick_up(&mut world, player, dob));
    assert!(items::fit_item(&mut world, player, dob, dob_base));
    assert!(items::pick_up(&mut world, player, bahtinov));
    assert!(!items::fit_item(&mut world, player, bahtinov, dob), "Bahtinov rejected while Big Tub 8 cap on");
    assert!(items::toggle_cap(&mut world, dob));
    assert!(items::fit_item(&mut world, player, bahtinov, dob), "Bahtinov fits Big Tub 8 when cap off");

    // Verify Larkspur 80 on Alt-Az Head places LarkFocuserLock on Larkspur's actual Alt-Az spot.
    assert!(items::remove_item(&mut world, player, meridian));
    assert!(items::put_home(&mut world, player, meridian));
    assert!(items::pick_up(&mut world, player, larkspur));
    assert!(items::fit_item(&mut world, player, larkspur, altaz));
    let lark_spot = *world.get::<Spot>(larkspur).unwrap();
    let poses = items::fastener_world_poses(&world);
    let lock_pose = poses[FastenerId::LarkFocuserLock.as_u8() as usize];
    assert!(lock_pose.visible);
    assert!(
        lock_pose.base.distance(lark_spot.at.narrow()) < 0.45,
        "LarkFocuserLock must track Larkspur 80 on Alt-Az head"
    );
}

#[test]
fn dual_counterweights_stack_flush_and_heavy_meridian_8_requires_two_discs() {
    let (mut world, place, gear, player) = setup_world();
    let tripod = gear[items::PART_TRIPOD as usize];
    let eq_head = gear[items::PART_EQ_HEAD as usize];
    let cw1 = gear[items::PART_CW5 as usize];
    let cw2 = gear[items::PART_CW5_2 as usize];
    let larkspur = gear[items::PART_LARKSPUR_80 as usize];
    let burrow = gear[items::PART_BURROW_127 as usize];
    let meridian = gear[items::PART_MERIDIAN_8 as usize];
    let diagonal = gear[items::PART_STAR_DIAGONAL as usize];
    let finder = gear[items::PART_FINDER_850 as usize];
    let e32 = gear[items::PART_EYEPIECE_32 as usize];
    let filter_moon = gear[items::PART_FILTER_MOON as usize];

    // 1. PART_CW5_2 spawns clear of all shed colliders and is pickable with E!
    assert!(items::is_counterweight(items::PART_CW5));
    assert!(items::is_counterweight(items::PART_CW5_2));
    assert_eq!(items::mesh_id(items::PART_CW5_2), "cw5");
    let cw2_spot = *world.get::<Spot>(cw2).unwrap();
    let cw2_col = *world.get::<Collider>(cw2).unwrap();
    let space = world.derived_before::<Space>().unwrap();
    let check = Spot { at: cw2_spot.at + (cw2_col.middle + Vec3::Y * 0.02).wide(), ..cw2_spot };
    let shrunk = Form::of(&Collider {
        size: cw2_col.size - Vec3::new(0.02, 0.02, 0.02),
        middle: Vec3::ZERO,
        form: cw2_col.form,
        ..Collider::default()
    });
    let hits = space.touching(&world, shrunk, &check, 0.0, What::layers(layer::SOLID).but(cw2));
    assert!(hits.is_empty(), "PART_CW5_2 must spawn clear of all colliders, hit {hits:?}");

    look_at(&mut world, place, player, Vec3::new(9.5, 0.045, 0.15), cw2_spot.at.narrow());
    assert_eq!(items::target_action(&world, player), Some(ItemAction::PickUp(cw2)));

    // 2. Assemble EQ rig on patio.
    assert!(items::pick_up(&mut world, player, tripod));
    assert!(items::place_base(&mut world, player, tripod, Vec3::new(0.0, 0.035, 0.0), 0.0));
    assert!(items::pick_up(&mut world, player, eq_head));
    assert!(items::fit_item(&mut world, player, eq_head, tripod));
    assert_eq!(items::fitted_cw_count(&world, eq_head), 0);

    // 3. Larkspur 80 (3.2–3.8 kg) & Burrow 127 (3.6–4.2 kg) balance cleanly mid-shaft with 1 × 5 kg CW!
    assert!(items::pick_up(&mut world, player, cw1));
    assert!(items::fit_item(&mut world, player, cw1, eq_head));
    assert_eq!(items::fitted_cw_count(&world, eq_head), 1);

    assert!(items::pick_up(&mut world, player, larkspur));
    assert!(items::fit_item(&mut world, player, larkspur, eq_head));
    let lark_mass = items::tube_total_mass_kg(&world, larkspur);
    assert_eq!(EqSetup::recommended_cw_count(lark_mass), 1);
    let mut eq = items::eq_setup(&world).unwrap();
    let lark_ideal = EqSetup::ideal_cw_pos(lark_mass, 1);
    assert!(lark_ideal > eq_sim::CW_MIN_POS_M + 0.05 && lark_ideal < CW_MAX_POS_M - 0.05);
    eq.set_cw_pos(lark_ideal);
    assert!(eq.is_balanced(lark_mass, 1));
    assert!(!eq.is_severely_unbalanced(lark_mass, 1));

    // Burrow 127 loaded (~4.2 kg) also balances with 1 CW!
    assert!(items::remove_item(&mut world, player, larkspur));
    assert!(items::put_home(&mut world, player, larkspur));
    assert!(items::pick_up(&mut world, player, burrow));
    assert!(items::fit_item(&mut world, player, burrow, eq_head));
    assert_eq!(EqSetup::recommended_cw_count(4.2), 1);
    let burrow_ideal = EqSetup::ideal_cw_pos(4.2, 1);
    eq.set_cw_pos(burrow_ideal);
    assert!(eq.is_balanced(4.2, 1));

    // 4. Meridian 8 + diagonal + finder + eyepiece + threaded filter (~6.54 kg):
    //    CANNOT balance with 0 or 1 CW alone (> 1.5 N·m tube-heavy even at CW_MAX_POS_M!).
    assert!(items::remove_item(&mut world, player, burrow));
    assert!(items::put_home(&mut world, player, burrow));
    assert!(items::pick_up(&mut world, player, meridian));
    assert!(items::fit_item(&mut world, player, meridian, eq_head));
    assert!(items::pick_up(&mut world, player, diagonal));
    assert!(items::fit_item(&mut world, player, diagonal, meridian));
    assert!(items::pick_up(&mut world, player, finder));
    assert!(items::fit_item(&mut world, player, finder, meridian));
    assert!(items::pick_up(&mut world, player, e32));
    assert!(items::fit_item(&mut world, player, e32, meridian));
    assert!(items::pick_up(&mut world, player, filter_moon));
    assert!(items::fit_item(&mut world, player, filter_moon, e32));

    let mer_mass = items::tube_total_mass_kg(&world, meridian);
    let expected_mass = 5.7 + 0.19 + 0.48 + 0.14 + 0.03;
    assert!((mer_mass - expected_mass).abs() < 1e-4, "expected {expected_mass} kg, got {mer_mass}");
    assert_eq!(EqSetup::recommended_cw_count(mer_mass), 2);
    assert!(!items::eq_is_balanced(&world, meridian), "Meridian 8 needs 2 CWs");

    eq.set_cw_pos(CW_MAX_POS_M);
    let one_cw_nm = eq.ra_imbalance_nm(mer_mass, 1);
    assert!(
        one_cw_nm > 1.5,
        "Meridian 8 with 1 CW at max travel must still be > 1.5 N·m, got {one_cw_nm:.2}"
    );
    assert!(!eq.is_balanced(mer_mass, 1));
    assert!(eq.is_severely_unbalanced(mer_mass, 1));
    assert!(eq.setup_status(mer_mass, 1).contains("Add 2nd 5 kg counterweight"));

    // 5. Mount 2nd 5 kg counterweight -> stacks flush at CW5_THICKNESS_M with zero overlap & balances!
    assert!(items::pick_up(&mut world, player, cw2));
    assert!(items::fit_item(&mut world, player, cw2, eq_head));
    assert_eq!(items::fitted_cw_count(&world, eq_head), 2);
    assert_eq!(items::fitted_cws(&world, eq_head), vec![cw1, cw2]);
    assert!(items::eq_is_balanced(&world, meridian));

    let mer_ideal = EqSetup::ideal_cw_pos(mer_mass, 2);
    eq.set_cw_pos(mer_ideal);
    world.insert(tripod, eq);
    items::sync_fitted_transforms(&mut world);
    assert!(eq.ra_imbalance_nm(mer_mass, 2).abs() < 1e-3);
    assert!(eq.is_balanced(mer_mass, 2));
    assert!(!eq.is_severely_unbalanced(mer_mass, 2));

    let p1 = world.get::<Spot>(cw1).unwrap().at.narrow();
    let p2 = world.get::<Spot>(cw2).unwrap().at.narrow();
    let spacing = p1.distance(p2);
    assert!(
        (spacing - CW5_THICKNESS_M).abs() < 1e-5,
        "stacked counterweights must sit flush at CW5_THICKNESS_M ({CW5_THICKNESS_M} m), got {spacing}"
    );

    // 6. dec_torque_nm_full handles all 3 Vixen OTAs + diagonal + CMOS camera accurately.
    let opt = RigOptics::default();
    for tube in [TUBE_LARKSPUR_80, TUBE_BURROW_127, TUBE_MERIDIAN_8] {
        let bare = opt.dec_torque_nm_full(tube, false, false, false, false, false, false);
        let with_diag_cam = opt.dec_torque_nm_full(tube, true, false, false, false, true, true);
        assert!(
            with_diag_cam < bare - 0.5,
            "rear finder + diagonal + CMOS camera must shift DEC torque rear-heavy for tube {tube}: bare={bare}, loaded={with_diag_cam}"
        );
    }
    let dob_bare = opt.dec_torque_nm_full(TUBE_BIG_TUB_8, false, false, false, false, false, false);
    let dob_cam = opt.dec_torque_nm_full(TUBE_BIG_TUB_8, false, false, false, false, false, true);
    assert!(dob_cam > dob_bare + 1.5, "Newtonian front focuser camera shifts torque front-heavy");
}

#[test]
fn motorized_eq_lockout_manual_panning_and_polar_bolt_hard_stops() {
    let (mut world, _, _, player) = setup_world();

    // 1. EQ optics views (1, 2, VIEW_CAMERA): raw mouse drag NEVER shoves the telescope!
    for view in [1_u32, 2, VIEW_CAMERA] {
        for locked in [true, false] {
            let flags = AIM_EQ_MOUNTED | AIM_MERIDIAN | if locked { AIM_EQ_LOCKED } else { 0 };
            let start_az = 120.0 * DEG;
            let start_alt = 40.0 * DEG;
            world.insert(
                player,
                Aim {
                    az: start_az,
                    alt: start_alt,
                    view,
                    eyepiece: items::PART_EYEPIECE_32,
                    has_finder: 1,
                    flags,
                    ..Aim::default()
                },
            );
            let mouse_only = Input { look_left: 0.35, look_up: 0.25, ..Input::default() };
            Telescope::act(&mut world, player, &mouse_only, 0.5);
            let after = *world.get::<Aim>(player).unwrap();
            assert!(
                (after.az - start_az).abs() < 1e-6 && (after.alt - start_alt).abs() < 1e-6,
                "EQ optics view={view} locked={locked} must ignore mouse drag!"
            );

            // WASD electronic slew works ONLY when clutches are locked (0.6°/s normal, 0.08°/s fine).
            let wasd_normal = Input { ahead: 1.0, ..Input::default() };
            Telescope::act(&mut world, player, &wasd_normal, 1.0);
            let after_wasd = *world.get::<Aim>(player).unwrap();
            let d_alt_deg = (after_wasd.alt - start_alt).abs() / DEG;
            if locked {
                assert!(
                    (d_alt_deg - EQ_MOTOR_SLEW_DEG_S).abs() < 0.02,
                    "locked EQ optics view={view} WASD must slew at {EQ_MOTOR_SLEW_DEG_S}°/s, got {d_alt_deg:.4}°/s"
                );
                let fine_in = Input { ahead: 1.0, buttons: FINE, ..Input::default() };
                let before_fine = after_wasd.alt;
                Telescope::act(&mut world, player, &fine_in, 1.0);
                let d_fine_deg = (world.get::<Aim>(player).unwrap().alt - before_fine).abs() / DEG;
                assert!(
                    (d_fine_deg - EQ_MOTOR_FINE_DEG_S).abs() < 0.01,
                    "locked EQ optics fine WASD must slew at {EQ_MOTOR_FINE_DEG_S}°/s, got {d_fine_deg:.4}°/s"
                );
            } else {
                assert!(d_alt_deg < 1e-5, "unlocked EQ optics view={view} must not motor-slew");
            }
        }
    }

    // 2. VIEW_GRAB on EQ mount: locked blocks manual shoving; unlocked allows smooth manual slewing!
    world.insert(
        player,
        Aim {
            az: 100.0 * DEG,
            alt: 35.0 * DEG,
            view: VIEW_GRAB,
            flags: AIM_EQ_MOUNTED | AIM_EQ_LOCKED | AIM_MERIDIAN,
            ..Aim::default()
        },
    );
    Telescope::act(
        &mut world,
        player,
        &Input { right: 1.0, ahead: 1.0, look_left: 0.2, look_up: 0.2, ..Input::default() },
        0.5,
    );
    let locked_grab = *world.get::<Aim>(player).unwrap();
    assert!((locked_grab.az - 100.0 * DEG).abs() < 1e-6 && (locked_grab.alt - 35.0 * DEG).abs() < 1e-6);

    world.insert(
        player,
        Aim {
            az: 100.0 * DEG,
            alt: 35.0 * DEG,
            view: VIEW_GRAB,
            flags: AIM_EQ_MOUNTED | AIM_MERIDIAN, // clutches UNLOCKED
            ..Aim::default()
        },
    );
    Telescope::act(&mut world, player, &Input { look_left: -0.15, look_up: 0.12, ..Input::default() }, 0.25);
    let unlocked_grab = *world.get::<Aim>(player).unwrap();
    assert!(
        (unlocked_grab.az - 100.0 * DEG).abs() > 0.05 && (unlocked_grab.alt - 35.0 * DEG).abs() > 0.05,
        "unlocked EQ VIEW_GRAB must allow manual hand-slewing"
    );

    // 3. Manual mounts (Dobsonian & Alt-Az, !is_eq_mounted()): mouse + WASD pan smoothly in every view!
    for view in [VIEW_GRAB, 1, 2, VIEW_CAMERA] {
        world.insert(
            player,
            Aim {
                az: 180.0 * DEG,
                alt: 45.0 * DEG,
                view,
                eyepiece: items::PART_EYEPIECE_32,
                has_finder: 1,
                flags: AIM_MERIDIAN, // on Alt-Az -> AIM_EQ_MOUNTED is NOT set!
                ..Aim::default()
            },
        );
        Telescope::act(&mut world, player, &Input { look_left: 0.2, look_up: 0.15, ..Input::default() }, 0.2);
        let panned = *world.get::<Aim>(player).unwrap();
        assert!(
            (panned.az - 180.0 * DEG).abs() > 1e-4 && (panned.alt - 45.0 * DEG).abs() > 1e-4,
            "manual Alt-Az/Dob view={view} must preserve smooth mouse panning"
        );
    }

    // 4. Polar setup views (VIEW_EQ_POLAR, VIEW_EQ_AIM, VIEW_EQ_TILT): mouse movement NEVER spins off-axis!
    for setup_view in [VIEW_EQ_POLAR, VIEW_EQ_AIM, VIEW_EQ_TILT] {
        world.insert(player, Aim { az: 0.5, alt: 0.7, view: setup_view, ..Aim::default() });
        let pitch_before = world.get::<Walker>(player).unwrap().pitch;
        Telescope::act(&mut world, player, &Input { look_left: 0.8, look_up: -0.6, ..Input::default() }, 0.2);
        let after = *world.get::<Aim>(player).unwrap();
        assert_eq!(after.az, 0.5);
        assert_eq!(after.alt, 0.7);
        assert_eq!(world.get::<Walker>(player).unwrap().pitch, pitch_before);
    }

    // 5. Strict ±8.0° polar bolt hard stops (zero wrap-around) & 20°..=60° latitude stops!
    assert!((BOLT_AZ_LIMIT_DEG - 8.0).abs() < 1e-6);
    assert!((LAT_MIN_DEG - 20.0).abs() < 1e-6);
    assert!((LAT_MAX_DEG - 60.0).abs() < 1e-6);
    let mut eq = EqSetup::on_patio();
    eq.set_rough_unaligned(); // 42° E of North, 31° lat
    assert!(eq.adjust_polar_bolt_deg(-25.0, 0.0));
    assert!((eq.bolt_az_deg + 8.0).abs() < 1e-5);
    assert!((eq.azimuth_deg() - 34.0).abs() < 1e-5);
    // Repeated pushing stays solidly pinned at -8.0° with zero wrap-around.
    assert!(eq.adjust_polar_bolt_deg(-15.0, 0.0));
    assert!((eq.bolt_az_deg + 8.0).abs() < 1e-5);
    assert!((eq.azimuth_deg() - 34.0).abs() < 1e-5);
    assert!(eq.adjust_polar_bolt_deg(40.0, 0.0));
    assert!((eq.bolt_az_deg - 8.0).abs() < 1e-5);
    assert!((eq.azimuth_deg() - 50.0).abs() < 1e-5);

    eq.adjust_latitude_deg(-50.0);
    assert!((eq.latitude_deg() - 20.0).abs() < 1e-5);
    eq.adjust_latitude_deg(80.0);
    assert!((eq.latitude_deg() - 60.0).abs() < 1e-5);
}

#[test]
fn continuous_joint_space_meridian_flip_has_zero_discontinuous_jumps() {
    let mut eq = EqSetup::on_patio();
    eq.level_x_deg = 0.0;
    eq.level_z_deg = 0.0;
    eq.polar_az_err_deg = 0.0;
    eq.polar_alt_err_deg = 0.0;
    eq.lock_clutches();

    let cradle_turn = items::eq_rig_pose(Vec3::ZERO, Quat::NONE, eq, 0.0).cradle_turn;
    // Target near southern meridian (az = 185°, alt = 55°): flip from West pier -> East pier!
    let target_dir = sky::pointing(185.0 * DEG, 55.0 * DEG).forward();
    let (start_ra, start_dec) = items::solve_eq_angles_for_pier(cradle_turn, target_dir, false, -80.0 * DEG);
    let (target_ra, target_dec) = items::solve_eq_angles_for_pier(cradle_turn, target_dir, true, start_ra);

    // Opposite pier sides must differ significantly in RA (~180°) and flip DEC sign!
    assert!(start_ra < 0.0 && target_ra > 0.0, "expected West->East pier flip: {start_ra} -> {target_ra}");
    assert!(start_dec < 0.0 && target_dec > 0.0);
    assert!(start_ra.abs() <= RA_STOP_RAD && target_ra.abs() <= RA_STOP_RAD);

    let duration = eq_sim::meridian_flip_duration_s(start_ra, start_dec, target_ra, target_dec);
    assert!(duration > 5.0 && duration < 25.0, "unexpected flip duration {duration:.2}s");

    // Step across the entire flip at both 60 Hz and 20 Hz, verifying zero > 2°/tick jumps!
    for dt in [1.0_f32 / 60.0, 1.0_f32 / 20.0] {
        let mut prev_ra = start_ra;
        let mut prev_dec = start_dec;
        eq.ra_angle_rad = start_ra;
        eq.dec_angle_rad = start_dec;
        let mut prev_dir = items::eq_rig_pose(Vec3::ZERO, Quat::NONE, eq, 0.0).tube_turn.forward();
        let mut t = 0.0_f32;
        let mut max_joint_step_deg = 0.0_f32;
        let mut max_sky_step_deg = 0.0_f32;
        let mut arrived = false;

        for _ in 0..2000 {
            t += dt;
            let (ra, dec, done) =
                eq_sim::sample_meridian_flip(start_ra, start_dec, target_ra, target_dec, t, duration);
            assert!(ra.abs() <= RA_STOP_RAD + 1e-5, "RA exceeded mechanical stop during flip");

            let step_joint_deg = ((ra - prev_ra).hypot(dec - prev_dec)) / DEG;
            let rate_deg_s = step_joint_deg / dt;
            assert!(
                rate_deg_s <= MERIDIAN_FLIP_MAX_RATE_DEG_S + 0.15,
                "joint rate {rate_deg_s:.2}°/s exceeded {MERIDIAN_FLIP_MAX_RATE_DEG_S}°/s"
            );
            assert!(step_joint_deg < 2.0, "joint jump {step_joint_deg:.3}°/tick >= 2°");
            max_joint_step_deg = max_joint_step_deg.max(step_joint_deg);

            eq.ra_angle_rad = ra;
            eq.dec_angle_rad = dec;
            let cur_dir = items::eq_rig_pose(Vec3::ZERO, Quat::NONE, eq, 0.0).tube_turn.forward();
            let sky_step_deg = acos(prev_dir.dot(cur_dir).clamp(-1.0, 1.0)) / DEG;
            assert!(sky_step_deg < 2.0, "sky pointing jump {sky_step_deg:.3}°/tick >= 2°");
            max_sky_step_deg = max_sky_step_deg.max(sky_step_deg);

            prev_ra = ra;
            prev_dec = dec;
            prev_dir = cur_dir;
            if done {
                arrived = true;
                break;
            }
        }
        assert!(arrived, "meridian flip must complete cleanly");
        assert!(max_joint_step_deg > 0.05 && max_joint_step_deg < 2.0);
        assert!(max_sky_step_deg < 2.0);
        // Final sky pointing lands dead-on target_dir on the opposite pier side!
        let final_err_deg = acos(prev_dir.dot(target_dir).clamp(-1.0, 1.0)) / DEG;
        assert!(final_err_deg < 0.05, "meridian flip final pointing error {final_err_deg:.4}°");
    }
}

#[test]
fn atmospheric_weather_modes_modulate_seeing_airmass_transparency_and_dew() {
    // 1. NightConfig remains strictly 16 bytes with WeatherMode::Good (1) default.
    assert_eq!(std::mem::size_of::<NightConfig>(), 16);
    let mut cfg = NightConfig::default();
    assert_eq!(cfg.weather_mode(), WeatherMode::Good);
    assert_eq!(cfg.weather, WEATHER_GOOD);

    // 2. GuideCommand::SetWeather(0..=3) round-trips deterministically.
    for code in 0..=3_u8 {
        let cmd = GuideCommand::SetWeather(code);
        assert_eq!(GuideCommand::from_packed(cmd.pack()), cmd);
        cfg.set_weather_mode(WeatherMode::from_u8(code));
        assert_eq!(cfg.weather, code);
    }

    // 3. Monotonic seeing (Crystal < Good < Average < Poor) and transparency (Crystal > Good > Average > Poor).
    let modes = [WEATHER_CRYSTAL, WEATHER_GOOD, WEATHER_AVERAGE, WEATHER_POOR];
    let opt = RigOptics::equilibrated();
    let zenith_see: Vec<f32> =
        modes.iter().map(|&w| opt.total_seeing_with_weather(90.0 * DEG, TUBE_MERIDIAN_8, 1.6, w)).collect();
    assert!((zenith_see[0] - 0.7).abs() < 1e-4);
    assert!((zenith_see[1] - 1.2).abs() < 1e-4);
    assert!((zenith_see[2] - 2.1).abs() < 1e-4);
    assert!((zenith_see[3] - 3.4).abs() < 1e-4);

    for i in 0..3 {
        assert!(zenith_see[i] < zenith_see[i + 1]);
        assert!(weather_seeing_arcsec(modes[i]) < weather_seeing_arcsec(modes[i + 1]));
        assert!(weather_transparency(modes[i]) > weather_transparency(modes[i + 1]));
        assert!(weather_humidity_scale(modes[i]) < weather_humidity_scale(modes[i + 1]));
    }
    assert!((weather_transparency(WEATHER_CRYSTAL) - 0.96).abs() < 1e-5);
    assert!((weather_transparency(WEATHER_GOOD) - 0.88).abs() < 1e-5);
    assert!((weather_transparency(WEATHER_AVERAGE) - 0.78).abs() < 1e-5);
    assert!((weather_transparency(WEATHER_POOR) - 0.62).abs() < 1e-5);

    // 4. Airmass sec(z)^0.6 makes low-altitude planets boil far more than zenith targets,
    //    and mountain-summit site baseline + warm tube thermal delta combine cleanly.
    let low_15_good = opt.total_seeing_with_weather(15.0 * DEG, TUBE_MERIDIAN_8, 1.6, WEATHER_GOOD);
    let expected_15_good = 1.2 * das_math::powf(optics_sim::airmass(15.0 * DEG), 0.6);
    assert!((low_15_good - expected_15_good).abs() < 1e-4);
    assert!(low_15_good > zenith_see[1] * 2.0, "low-altitude planet must boil >2× zenith seeing");

    let summit_good = opt.total_seeing_with_weather(90.0 * DEG, TUBE_MERIDIAN_8, 0.65, WEATHER_GOOD);
    assert!(summit_good < zenith_see[1] * 0.5, "mountain summit baseline must sharpen seeing");

    let mut warm_opt = RigOptics::equilibrated();
    warm_opt.mirror_delta_c = 5.0;
    let warm_see = warm_opt.total_seeing_with_weather(90.0 * DEG, TUBE_MERIDIAN_8, 1.6, WEATHER_CRYSTAL);
    assert!(warm_see > zenith_see[0] + 0.5, "warm tube thermal delta must degrade seeing");

    // 5. Higher humidity on Average/Poor nights drives strictly faster dew buildup outdoors!
    let mut dews = [0.0_f32; 4];
    for (idx, &w) in modes.iter().enumerate() {
        let mut env = RigOptics::equilibrated();
        env.tick_environment_with_weather(1800.0, true, false, w);
        dews[idx] = env.dew_fraction;
    }
    assert!(
        dews[0] < dews[1] && dews[1] < dews[2] && dews[2] < dews[3],
        "outdoor dew buildup must increase monotonically Crystal -> Poor: {dews:?}"
    );
    assert!(dews[3] > dews[0] * 3.0, "Poor humid night must dew >3× faster than dry Crystal night");
}
