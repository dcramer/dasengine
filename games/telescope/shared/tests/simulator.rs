//! Deterministic integration tests for free-form physical gear (`das_forces`),
//! shed-start rocker base, reverse disassembly & put-back, real focuser travel,
//! multi-switch light pollution & dark adaptation, 7 interactive doors, and 7 toys.

use das_entity::{Entity, World};
use das_forces::{Mass, Moving, step as step_forces};
use das_math::{Quat, Vec3, atan2};
use das_movement::{Legs, Walker, eyes};
use das_physics::{Collider, Form, Space, What, form, layer};
use das_place::{Place, Spot};
use std::f32::consts::PI;
use telescope_shared::{
    STAND_EYES, STAND_HEIGHT, eq_sim, house_state, house_state::*, items, items::*, sky::Optic,
};

const DT: f32 = 1.0 / 60.0;

fn setup_yard_world() -> (World, Entity, [Entity; PART_COUNT], Entity) {
    let mut world = World::new();
    world.tick = 1;
    world.register::<Spot>();
    world.register::<Place>();
    das_physics::register(&mut world);
    das_movement::register(&mut world);
    items::register(&mut world);
    house_state::register(&mut world);

    let place =
        world.spawn((Spot::default(), Place { gravity: Vec3::new(0.0, -9.81, 0.0), ..Place::default() }));
    for solid in telescope_shared::yard::layout() {
        world.spawn((
            Spot { at: solid.middle.wide(), turn: solid.turn, place },
            Collider { size: solid.size, form: solid.form, ..Collider::default() },
        ));
    }

    let gear = spawn_gear(&mut world, place);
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
    ));
    world.refresh::<Space>();
    (world, place, gear, player)
}

/// Stand `player` at `feet` looking directly at `target` (updating Spot yaw and Walker pitch).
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
    assert!(eye.turn.forward().dot(dir) > 0.999, "aim mismatch");
}

#[test]
fn all_eleven_gear_parts_spawn_in_the_shed_clear_of_colliders() {
    let (world, _, gear, _) = setup_yard_world();
    let expected = [
        (PART_DOB_BASE, 11.0, Vec3::new(7.400, 0.045, -1.650)),
        (PART_BIG_TUB_8, 9.5, Vec3::new(10.430, 1.0980064, -0.700)),
        (PART_FINDER_850, 0.48, Vec3::new(10.320, 0.9950072, -2.140)),
        (PART_EYEPIECE_32, 0.14, Vec3::new(10.320, 0.9775072, -1.730)),
        (PART_EYEPIECE_9, 0.12, Vec3::new(10.685, 0.9775072, -2.2833333)),
        (PART_BARLOW_2X, 0.16, Vec3::new(10.685, 0.9770072, -1.950)),
        (PART_BAHTINOV, 0.22, Vec3::new(10.790, 0.8719965, 0.370)),
        (PART_TRIPOD, 6.8, Vec3::new(8.550, 0.045, 0.950)),
        (PART_EQ_HEAD, 7.5, Vec3::new(8.350, 0.1447139, -1.850)),
        (PART_CW5, 5.0, Vec3::new(9.550, 0.0689959, 0.850)),
        (PART_LARKSPUR_80, 3.2, Vec3::new(10.500, 0.9419965, 0.930)),
        (PART_FILTER_MOON, 0.03, Vec3::new(10.500, 0.9825012, -1.820)),
        (PART_FILTER_UHC, 0.03, Vec3::new(10.500, 0.9825012, -1.580)),
        (PART_HAND_PAD, 0.38, Vec3::new(6.158, 1.1459656, 1.000)),
    ];
    for (idx, (kind, mass_kg, home)) in expected.into_iter().enumerate() {
        let entity = gear[idx];
        let item = *world.get::<GearItem>(entity).expect("GearItem missing");
        let spot = *world.get::<Spot>(entity).expect("Spot missing");
        assert!(world.has::<Collider>(entity));
        assert!(!world.has::<Mass>(entity) && !world.has::<Moving>(entity));
        assert_eq!(find_kind(&world, kind), Some(entity));
        assert!(!spec(kind).id.is_empty() && !spec(kind).name.is_empty());
        assert_eq!(item.kind, kind);
        assert_eq!(item.state, STATE_HOME);
        assert_eq!(item.holder, Entity::NONE);
        assert_eq!(item.parent, Entity::NONE);
        assert_eq!(cap_on(&item), kind == PART_BIG_TUB_8, "only BigTub8 starts with dust cap on");
        assert!(spot.at.narrow().distance(home) < 1e-5, "part {kind} at {:?}", spot.at);
        assert!((spec(kind).mass_kg - mass_kg).abs() < 1e-5);
        assert!((spec(kind).friction - 0.65).abs() < 1e-5);
        assert!((spec(kind).bounce - 0.05).abs() < 1e-5);
    }
    // Verify DobBase and Tripod are NOT pre-placed on the patio!
    let base_at = world.get::<Spot>(gear[PART_DOB_BASE as usize]).unwrap().at.narrow();
    assert!(base_at.x > 6.0 && base_at.distance(Vec3::new(0.0, 0.035, -0.7)) > 5.0);

    // Verify all newly added floor/bench items clear static shed colliders and other gear!
    let space = world.derived_before::<Space>().unwrap();
    for kind in [PART_BAHTINOV, PART_TRIPOD, PART_EQ_HEAD, PART_CW5, PART_LARKSPUR_80] {
        let entity = gear[kind as usize];
        let spot = *world.get::<Spot>(entity).unwrap();
        let col = *world.get::<Collider>(entity).unwrap();
        let check = Spot { at: spot.at + (col.middle + Vec3::Y * 0.02).wide(), ..spot };
        let shrunk = Form::of(&Collider {
            size: col.size - Vec3::new(0.02, 0.02, 0.02),
            middle: Vec3::ZERO,
            form: col.form,
            ..Collider::default()
        });
        let hits = space.touching(&world, shrunk, &check, 0.0, What::layers(layer::SOLID).but(entity));
        assert!(hits.is_empty(), "spawned part {kind} overlaps static/gear colliders: {hits:?}");
    }
}

#[test]
fn pick_up_eyepiece_first_and_drop_with_das_forces_physics() {
    let (mut world, place, gear, player) = setup_yard_world();
    let e32 = gear[PART_EYEPIECE_32 as usize];
    let base = gear[PART_DOB_BASE as usize];
    let tube = gear[PART_BIG_TUB_8 as usize];

    // Stand in front of the hard case inside the shed and aim at the 32 mm eyepiece FIRST,
    // while DobBase and BigTub8 are still untouched at their shed homes.
    look_at(&mut world, place, player, Vec3::new(9.45, 0.045, -1.73), spec(PART_EYEPIECE_32).home_at);
    assert_eq!(target_action(&world, player), Some(ItemAction::PickUp(e32)));
    assert!(apply_action(&mut world, player, ItemAction::PickUp(e32)));
    assert_eq!(world.get::<GearItem>(e32).unwrap().state, STATE_CARRIED);
    assert_eq!(world.get::<GearItem>(base).unwrap().state, STATE_HOME);
    assert_eq!(world.get::<GearItem>(tube).unwrap().state, STATE_HOME);

    // Walk out to the stone patio and press Q (Drop).
    look_at(&mut world, place, player, Vec3::new(0.0, 0.035, 0.5), Vec3::new(0.0, 1.35, -1.5));
    assert_eq!(drop_action(&world, player), Some(ItemAction::Drop(e32)));
    assert!(apply_action(&mut world, player, ItemAction::Drop(e32)));
    assert_eq!(world.get::<GearItem>(e32).unwrap().state, STATE_LOOSE);

    let start_spot = world.get::<Spot>(e32).unwrap().at.narrow();
    let start_moving = *world.get::<Moving>(e32).unwrap();
    assert!(
        (start_spot.y - 0.076).abs() < 0.04,
        "non-arcade Q drop should set eyepiece directly above the patio surface in front of player, got y={}",
        start_spot.y
    );
    assert!(
        start_moving.velocity.along_plane(Vec3::Y).length() < 1e-4 && start_moving.spin.length() < 1e-4,
        "Q drop must gently set down with zero horizontal toss or spin: vel={:?}, spin={:?}",
        start_moving.velocity,
        start_moving.spin
    );

    // Step das_forces::step() directly for 180 ticks (3 seconds).
    for _ in 0..180 {
        world.tick += 1;
        world.refresh::<Space>();
        step_forces(&mut world, DT);
    }

    let end_spot = *world.get::<Spot>(e32).unwrap();
    let end_moving = *world.get::<Moving>(e32).unwrap();
    let end_y = end_spot.at.y as f32;
    // Patio top surface is y = 0.035; eyepiece half-height is 0.026 (or radius 0.020 if tipped).
    assert!(
        end_y > 0.045 && end_y < 0.10,
        "eyepiece should collide with patio and rest on it, got y={end_y}"
    );
    assert!(
        end_moving.is_asleep() && end_moving.velocity.length() < 1e-4,
        "eyepiece should settle cleanly to rest: vel={:?}, still_for={}",
        end_moving.velocity,
        end_moving.still_for
    );

    // Untouched shed items must remain exactly in place.
    assert!(world.get::<Spot>(base).unwrap().at.narrow().distance(spec(PART_DOB_BASE).home_at) < 1e-5);
    assert!(world.get::<Spot>(tube).unwrap().at.narrow().distance(spec(PART_BIG_TUB_8).home_at) < 1e-5);

    // Player can walk over and pick up the loose eyepiece right off the ground!
    let loose_pos = end_spot.at.narrow();
    look_at(&mut world, place, player, Vec3::new(loose_pos.x, 0.035, loose_pos.z + 0.9), loose_pos);
    assert_eq!(target_action(&world, player), Some(ItemAction::PickUp(e32)));
    assert!(apply_action(&mut world, player, ItemAction::PickUp(e32)));
    assert_eq!(world.get::<GearItem>(e32).unwrap().state, STATE_CARRIED);
}

#[test]
fn full_free_form_assembly_eyepiece_swap_disassembly_and_put_back() {
    let (mut world, place, gear, player) = setup_yard_world();
    let base = gear[PART_DOB_BASE as usize];
    let tube = gear[PART_BIG_TUB_8 as usize];
    let finder = gear[PART_FINDER_850 as usize];
    let e32 = gear[PART_EYEPIECE_32 as usize];
    let e9 = gear[PART_EYEPIECE_9 as usize];

    // 1. Pick up DobBase from inside the shed.
    let base_center = spec(PART_DOB_BASE).home_at + spec(PART_DOB_BASE).middle;
    look_at(&mut world, place, player, Vec3::new(7.40, 0.045, -0.45), base_center);
    assert_eq!(target_action(&world, player), Some(ItemAction::PickUp(base)));
    assert!(apply_action(&mut world, player, ItemAction::PickUp(base)));

    // 2. Carry to a custom spot on the stone patio and place upright.
    let custom_spot = Vec3::new(-1.2, 0.035, 0.8);
    look_at(&mut world, place, player, Vec3::new(-1.2, 0.035, 2.0), custom_spot);
    world.refresh::<Space>();
    let place_act = target_action(&world, player).expect("should offer PlaceBase on flat patio");
    match place_act {
        ItemAction::PlaceBase { item, at, .. } => {
            assert_eq!(item, base);
            assert!(at.distance(custom_spot) < 0.05, "placed at {at:?}, expected near {custom_spot:?}");
        }
        other => panic!("expected PlaceBase, got {other:?}"),
    }
    assert!(apply_action(&mut world, player, place_act));
    let placed_base_at = world.get::<Spot>(base).unwrap().at.narrow();
    assert_eq!(world.get::<GearItem>(base).unwrap().state, STATE_FITTED);

    // 3. Pick up BigTub8 from shed cradles and fit onto our custom-placed DobBase.
    look_at(&mut world, place, player, Vec3::new(9.2, 0.045, -0.7), spec(PART_BIG_TUB_8).home_at);
    assert_eq!(target_action(&world, player), Some(ItemAction::PickUp(tube)));
    assert!(apply_action(&mut world, player, ItemAction::PickUp(tube)));

    look_at(
        &mut world,
        place,
        player,
        placed_base_at + Vec3::new(0.0, 0.0, 1.2),
        placed_base_at + Vec3::Y * 0.35,
    );
    world.refresh::<Space>();
    assert_eq!(target_action(&world, player), Some(ItemAction::Fit { item: tube, parent: base }));
    assert!(apply_action(&mut world, player, ItemAction::Fit { item: tube, parent: base }));
    assert_eq!(world.get::<GearItem>(tube).unwrap().parent, base);
    // Tube bearing sits exactly 0.705 m above our custom base position!
    let tube_at = world.get::<Spot>(tube).unwrap().at.narrow();
    assert!((tube_at - (placed_base_at + Vec3::Y * BEARING_HEIGHT)).length() < 1e-5);

    // Cannot pick up DobBase while BigTub8 is mounted on it (aim directly at side of rocker base).
    look_at(
        &mut world,
        place,
        player,
        placed_base_at + Vec3::new(1.1, 0.0, 0.0),
        placed_base_at + Vec3::Y * 0.2,
    );
    assert_eq!(secondary_action(&world, player), None);
    assert!(!pick_up(&mut world, player, base));

    // 4. Pick up Finder850 and fit onto BigTub8.
    look_at(&mut world, place, player, Vec3::new(9.45, 0.045, -2.14), spec(PART_FINDER_850).home_at);
    assert!(apply_action(&mut world, player, ItemAction::PickUp(finder)));
    look_at(&mut world, place, player, placed_base_at + Vec3::new(0.0, 0.0, 1.2), tube_at);
    world.refresh::<Space>();
    assert_eq!(target_action(&world, player), Some(ItemAction::Fit { item: finder, parent: tube }));
    assert!(apply_action(&mut world, player, ItemAction::Fit { item: finder, parent: tube }));
    assert!(can_observe(&world, tube));

    // 5. Pick up Eyepiece32 and fit onto BigTub8 (starts slightly defocused!).
    look_at(&mut world, place, player, Vec3::new(9.45, 0.045, -1.73), spec(PART_EYEPIECE_32).home_at);
    assert!(apply_action(&mut world, player, ItemAction::PickUp(e32)));
    look_at(&mut world, place, player, placed_base_at + Vec3::new(0.0, 0.0, 1.2), tube_at);
    world.refresh::<Space>();
    assert_eq!(target_action(&world, player), Some(ItemAction::Fit { item: e32, parent: tube }));
    assert!(apply_action(&mut world, player, ItemAction::Fit { item: e32, parent: tube }));
    assert!(defocus_arcsec(PART_EYEPIECE_32, world.get::<GearItem>(e32).unwrap().focus_mm) > 10.0);

    // Primary E on assembled telescope offers Observe(tube); secondary X on eyepiece offers Remove(e32).
    let e32_at = world.get::<Spot>(e32).unwrap().at.narrow();
    look_at(&mut world, place, player, e32_at + Vec3::new(0.6, -0.5, 0.6), e32_at);
    world.refresh::<Space>();
    let actions = inspect_actions(&world, player);
    assert_eq!(actions.primary, Some(ItemAction::Observe(tube)));
    assert_eq!(actions.secondary, Some(ItemAction::Remove(e32)));

    // 6. Swap 32 mm -> 9 mm via X disassemble + PutHome + PickUp(e9) + Fit(e9).
    assert!(apply_action(&mut world, player, ItemAction::Remove(e32)));
    assert_eq!(world.get::<GearItem>(e32).unwrap().state, STATE_CARRIED);
    look_at(&mut world, place, player, Vec3::new(9.45, 0.045, -1.73), spec(PART_EYEPIECE_32).home_at);
    world.refresh::<Space>();
    assert_eq!(target_action(&world, player), Some(ItemAction::PutHome(e32)));
    assert!(apply_action(&mut world, player, ItemAction::PutHome(e32)));
    assert_eq!(world.get::<GearItem>(e32).unwrap().state, STATE_HOME);

    look_at(&mut world, place, player, Vec3::new(9.45, 0.045, -1.95), spec(PART_EYEPIECE_9).home_at);
    assert_eq!(target_action(&world, player), Some(ItemAction::PickUp(e9)));
    assert!(apply_action(&mut world, player, ItemAction::PickUp(e9)));
    look_at(&mut world, place, player, placed_base_at + Vec3::new(0.0, 0.0, 1.2), tube_at);
    world.refresh::<Space>();
    assert_eq!(target_action(&world, player), Some(ItemAction::Fit { item: e9, parent: tube }));
    assert!(apply_action(&mut world, player, ItemAction::Fit { item: e9, parent: tube }));
    assert_eq!(fitted_eyepiece(&world, tube), Some(e9));
    assert_eq!(eyepiece_focal_mm(PART_EYEPIECE_32), Some(32.0));
    assert_eq!(eyepiece_focal_mm(PART_EYEPIECE_9), Some(9.0));
    assert_eq!(eyepiece_focal_mm(PART_FINDER_850), None);
    assert!((magnification(PART_EYEPIECE_32) - 37.5).abs() < 1e-4);
    assert!((magnification(PART_EYEPIECE_9) - 133.33333).abs() < 1e-3);

    // 7. Full reverse disassembly & put-back of EVERY part into its shed home!
    let e9_at = world.get::<Spot>(e9).unwrap().at.narrow();
    look_at(&mut world, place, player, e9_at + Vec3::new(0.6, -0.5, 0.6), e9_at);
    assert_eq!(secondary_action(&world, player), Some(ItemAction::Remove(e9)));
    assert!(apply_action(&mut world, player, ItemAction::Remove(e9)));
    look_at(&mut world, place, player, Vec3::new(9.45, 0.045, -1.95), spec(PART_EYEPIECE_9).home_at);
    assert_eq!(target_action(&world, player), Some(ItemAction::PutHome(e9)));
    assert!(apply_action(&mut world, player, ItemAction::PutHome(e9)));

    let finder_at = world.get::<Spot>(finder).unwrap().at.narrow();
    look_at(&mut world, place, player, finder_at + Vec3::new(-0.6, -0.4, 0.6), finder_at);
    assert_eq!(secondary_action(&world, player), Some(ItemAction::Remove(finder)));
    assert!(apply_action(&mut world, player, ItemAction::Remove(finder)));
    look_at(&mut world, place, player, Vec3::new(9.45, 0.045, -2.14), spec(PART_FINDER_850).home_at);
    assert_eq!(target_action(&world, player), Some(ItemAction::PutHome(finder)));
    assert!(apply_action(&mut world, player, ItemAction::PutHome(finder)));

    look_at(&mut world, place, player, placed_base_at + Vec3::new(0.0, 0.0, 1.2), tube_at);
    assert_eq!(secondary_action(&world, player), Some(ItemAction::Remove(tube)));
    assert!(apply_action(&mut world, player, ItemAction::Remove(tube)));
    look_at(&mut world, place, player, Vec3::new(9.2, 0.045, -0.7), spec(PART_BIG_TUB_8).home_at);
    assert_eq!(target_action(&world, player), Some(ItemAction::PutHome(tube)));
    assert!(apply_action(&mut world, player, ItemAction::PutHome(tube)));

    // Now the rocker base is bare: both E and X lift it so we can put it back in the shed.
    look_at(
        &mut world,
        place,
        player,
        placed_base_at + Vec3::new(0.0, 0.0, 1.1),
        placed_base_at + Vec3::Y * 0.35,
    );
    let base_actions = inspect_actions(&world, player);
    assert_eq!(base_actions.primary, Some(ItemAction::PickUp(base)));
    assert_eq!(base_actions.secondary, Some(ItemAction::Remove(base)));
    assert!(apply_action(&mut world, player, ItemAction::Remove(base)));
    look_at(&mut world, place, player, Vec3::new(7.40, 0.045, -0.45), spec(PART_DOB_BASE).home_at);
    assert_eq!(target_action(&world, player), Some(ItemAction::PutHome(base)));
    assert!(apply_action(&mut world, player, ItemAction::PutHome(base)));

    for entity in gear {
        let item = *world.get::<GearItem>(entity).unwrap();
        let at = world.get::<Spot>(entity).unwrap().at.narrow();
        assert_eq!(item.state, STATE_HOME);
        assert_eq!(item.parent, Entity::NONE);
        assert_eq!(item.holder, Entity::NONE);
        assert!(at.distance(spec(item.kind).home_at) < 1e-5);
    }
}

#[test]
fn step_gear_rides_accessories_with_lifted_tube_and_rescues_fallen_items() {
    let (mut world, place, gear, player) = setup_yard_world();
    let base = gear[PART_DOB_BASE as usize];
    let tube = gear[PART_BIG_TUB_8 as usize];
    let e32 = gear[PART_EYEPIECE_32 as usize];

    // Assemble base + tube + eyepiece, then lift tube with eyepiece still attached.
    assert!(pick_up(&mut world, player, base));
    assert!(place_base(&mut world, player, base, Vec3::new(0.0, 0.035, 0.0), 0.0));
    assert!(pick_up(&mut world, player, tube));
    assert!(fit_item(&mut world, player, tube, base));
    assert!(pick_up(&mut world, player, e32));
    assert!(fit_item(&mut world, player, e32, tube));

    assert!(remove_item(&mut world, player, tube));
    look_at(&mut world, place, player, Vec3::new(2.0, 0.035, 2.0), Vec3::new(2.0, 1.5, 0.0));
    for _ in 0..10 {
        world.tick += 1;
        step_gear(&mut world, DT);
    }
    let tube_at = world.get::<Spot>(tube).unwrap().at.narrow();
    let e32_at = world.get::<Spot>(e32).unwrap().at.narrow();
    assert!(e32_at.distance(tube_at) < 0.6, "eyepiece should ride along with lifted tube");

    // Rescue check: if a loose item falls below y = -1.0, step_gear returns it to shed home.
    let e9 = gear[PART_EYEPIECE_9 as usize];
    world.get_mut::<GearItem>(e9).unwrap().state = STATE_LOOSE;
    world.insert(e9, Spot { at: Vec3::new(0.0, -2.5, 0.0).wide(), turn: Quat::NONE, place });
    step_gear(&mut world, DT);
    assert_eq!(world.get::<GearItem>(e9).unwrap().state, STATE_HOME);
    assert!(world.get::<Spot>(e9).unwrap().at.narrow().distance(spec(PART_EYEPIECE_9).home_at) < 1e-5);
}

#[test]
fn real_focuser_travel_and_symmetric_defocus_arcsec() {
    for (kind, best) in [(PART_EYEPIECE_32, 24.0), (PART_EYEPIECE_9, 19.0)] {
        assert!((best_focus_mm(kind) - best).abs() < 1e-6);
        assert!(defocus_arcsec(kind, best) < 1e-6);
        for offset in [0.5, 2.0, 6.0] {
            let plus = defocus_arcsec(kind, best + offset);
            let minus = defocus_arcsec(kind, best - offset);
            assert!(plus > 0.0);
            assert!((plus - minus).abs() < 1e-4, "defocus must be symmetric: {plus} vs {minus}");
        }
        assert!(defocus_arcsec(kind, best + 4.0) > defocus_arcsec(kind, best + 1.0));
    }

    let mut item = GearItem { kind: PART_EYEPIECE_9, focus_mm: 22.5, ..GearItem::default() };
    adjust_focus(&mut item, -3.5, false);
    assert!((item.focus_mm - 19.0).abs() < 1e-5);
    assert!(defocus_arcsec(item.kind, item.focus_mm) < 1e-5);

    // Fine microfocuser moves at 1/5 coarse speed and respects 0..=50 mm travel stops.
    adjust_focus(&mut item, 1.0, true);
    assert!((item.focus_mm - 19.2).abs() < 1e-5);
    adjust_focus(&mut item, 100.0, false);
    assert_eq!(item.focus_mm, FOCUS_MAX_MM);
    adjust_focus(&mut item, -200.0, false);
    assert_eq!(item.focus_mm, FOCUS_MIN_MM);
}

#[test]
fn multi_switch_light_pollution_shed_door_spill_and_dark_adaptation() {
    let mut lights = HouseLights::default();
    assert_eq!(lights.mask, LIGHT_ALL);
    assert_eq!(lights.shed_mode, SHED_WHITE);
    assert!((lights.adapt - 0.15).abs() < 1e-6);
    assert_eq!(PLAYER_SPAWN, Vec3::new(-1.8, 0.36, -12.0));

    // All lights on + open shed doors -> stray > 1.0 (1.05 + 0.25 = 1.30).
    assert_eq!(SWITCHES.len(), 7);
    assert_eq!(SWITCHES.iter().fold(0u32, |acc, s| acc | s.bit), LIGHT_ALL);
    assert!(SWITCHES.iter().all(|s| !s.label.is_empty() && s.normal.length() > 0.9 && s.at.y > 1.0));
    for (i, (hs, ys)) in SWITCHES.iter().zip(telescope_shared::yard::SWITCHES.iter()).enumerate() {
        assert_eq!(hs.bit, 1 << i);
        assert!(hs.at.distance(ys.pos) < 1e-5);
        assert!(hs.normal.distance(ys.normal) < 1e-5);
    }
    let open_stray = lights.stray_lamps(false);
    assert!(open_stray > 1.0, "expected >1.0 with all lights on, got {open_stray}");
    assert!((open_stray - 1.30).abs() < 1e-5);

    // Turn off all 7 house/yard switches, leaving only shed white light on.
    for bit in [LIGHT_PORCH, LIGHT_STRINGS, LIGHT_LIVING, LIGHT_KITCHEN, LIGHT_DEN, LIGHT_BED, LIGHT_BATH] {
        lights.toggle_light(bit);
    }
    assert_eq!(lights.mask, 0);
    let shed_open_spill = lights.stray_lamps(false);
    let shed_closed_spill = lights.stray_lamps(true);
    assert!((shed_open_spill - 0.25).abs() < 1e-5);
    assert!((shed_closed_spill - 0.04).abs() < 1e-5);
    assert!(
        shed_closed_spill < shed_open_spill * 0.20,
        "closing both shed doors must cut white spill by >80%: {shed_closed_spill} vs {shed_open_spill}"
    );

    // Switch shed to red -> 0.0 stray light!
    lights.cycle_shed_mode();
    assert_eq!(lights.shed_mode, SHED_RED);
    assert_eq!(lights.stray_lamps(false), 0.0);

    // Verify exposure in each zone.
    let all_on = HouseLights::default();
    assert_eq!(all_on.white_exposure_at(PLAYER_SPAWN, false), 1.0); // lit living room
    assert_eq!(all_on.white_exposure_at(Vec3::new(-1.0, 0.36, -8.0), false), 0.85); // deck w/ porch
    assert_eq!(all_on.white_exposure_at(Vec3::new(0.0, 0.035, 0.0), false), 0.45); // yard w/ festoons
    assert_eq!(all_on.white_exposure_at(Vec3::new(8.5, 0.045, -0.7), false), 1.0); // shed white
    assert_eq!(lights.white_exposure_at(Vec3::new(8.5, 0.045, -0.7), false), 0.0); // shed red
    assert_eq!(lights.white_exposure_at(Vec3::new(0.0, 0.035, 0.0), false), 0.0); // dark yard

    // Dark adaptation recovers smoothly over ~60 s in dark yard / red shed to 1.0.
    lights.adapt = 0.15;
    for _ in 0..3600 {
        lights.tick_adaptation(Vec3::new(8.5, 0.045, -0.7), false, DT);
    }
    assert!((lights.adapt - 1.0).abs() < 1e-5, "expected full dark adaptation, got {}", lights.adapt);

    // Walking back into a brightly lit living room rapidly bleaches night vision.
    lights.set_light(LIGHT_LIVING, true);
    for _ in 0..180 {
        lights.tick_adaptation(PLAYER_SPAWN, false, DT);
    }
    assert!(lights.adapt < 0.20, "white room light must degrade adaptation rapidly, got {}", lights.adapt);
}

#[test]
fn all_seven_doors_animate_smoothly_and_shed_closed_requires_both() {
    let mut doors = HouseDoors::default();
    assert_eq!(DOORS.len(), DOOR_COUNT);
    assert!(DOORS.iter().enumerate().all(|(i, d)| d.index == i
        && !d.name.is_empty()
        && d.width > 0.5
        && d.swing_rad.abs() > 1.0
        && d.hinge.y >= 0.0));
    assert_eq!(doors.open_array(), [1.0, 1.0, 0.0, 0.0, 1.0, 1.0, 1.0]);
    assert!(!doors.shed_closed());

    // Closing only ONE shed door is not enough to seal shed white spill.
    doors.set_door(DOOR_SHED_L, false);
    for _ in 0..60 {
        doors.tick(DT);
    }
    assert_eq!(doors.open_at(DOOR_SHED_L), 0.0);
    assert_eq!(doors.open_at(DOOR_SHED_R), 1.0);
    assert!(!doors.shed_closed());

    // Closing the second shed door seals it.
    doors.toggle_door(DOOR_SHED_R);
    for _ in 0..60 {
        doors.tick(DT);
    }
    assert!(doors.shed_closed());

    // Toggle all 7 doors and verify smooth monotonic motion to their opposite endpoints.
    let initial = doors.open_array();
    for i in 0..DOOR_COUNT {
        doors.toggle_door(i);
    }
    // Mid-animation check (~0.15 s at 2.6 / s -> ~0.39 progress).
    for _ in 0..9 {
        doors.tick(DT);
    }
    for (i, start) in initial.into_iter().enumerate() {
        let mid = doors.open_at(i);
        assert!(mid > 0.1 && mid < 0.9, "door {i} should be mid-swing, got {mid} (from {start})");
    }
    for _ in 0..40 {
        doors.tick(DT);
    }
    for (i, start) in initial.into_iter().enumerate() {
        let end = doors.open_at(i);
        let expected = if start > 0.5 { 0.0 } else { 1.0 };
        assert!((end - expected).abs() < 1e-5, "door {i} expected {expected}, got {end}");
    }
}

#[test]
fn all_seven_easter_egg_toys_animate_deterministically() {
    let mut a = HouseToys::default();
    let mut b = HouseToys::default();
    assert_eq!(TOYS.len(), TOY_COUNT);
    assert!(TOYS.iter().enumerate().all(|(i, t)| t.index == i && !t.name.is_empty() && t.at.z < -10.0));

    for i in 0..TOY_COUNT {
        a.trigger_toy(i);
        b.trigger_toy(i);
    }
    assert!(a.vinyl_playing);
    assert!(a.tin_open);
    assert_eq!(a.bell_t, BELL_DURATION);
    assert_eq!(a.keys_t, KEYS_DURATION);
    assert_eq!(a.mill_t, MILL_DURATION);
    assert_eq!(a.timer_t, TIMER_DURATION);
    assert_eq!(a.cuckoo_t, CUCKOO_DURATION);

    // Step 0.5 s: vinyl spins, tonearm reaches 1.0, biscuit tin opens, bell finished, others active.
    for _ in 0..30 {
        a.tick(DT);
        b.tick(DT);
    }
    assert_eq!(a, b, "toy simulation must be bit-for-bit deterministic");
    assert!((a.tonearm - 1.0).abs() < 1e-5);
    assert!(a.vinyl_angle > 1.0 && a.vinyl_angle < PI);
    assert!(a.tin_lid > 0.95);
    assert_eq!(a.bell_t, 0.0);
    assert!(a.keys_t > 1.4 && a.mill_t > 0.6 && a.timer_t > 4.7 && a.cuckoo_t > 1.0);

    // Stop vinyl and close biscuit tin; run 6 seconds until all impulse timers finish.
    a.trigger_toy(TOY_VINYL);
    a.trigger_toy(TOY_TIN);
    for _ in 0..360 {
        a.tick(DT);
    }
    assert!(!a.vinyl_playing);
    assert_eq!(a.tonearm, 0.0);
    assert!(!a.tin_open);
    assert!(a.tin_lid < 1e-3);
    assert_eq!(a.keys_t, 0.0);
    assert_eq!(a.mill_t, 0.0);
    assert_eq!(a.timer_t, 0.0);
    assert_eq!(a.cuckoo_t, 0.0);
}

#[test]
fn dropped_assembled_tube_with_finder_and_eyepiece_settles_and_sleeps() {
    let (mut world, place, gear, player) = setup_yard_world();
    let base = gear[PART_DOB_BASE as usize];
    let tube = gear[PART_BIG_TUB_8 as usize];
    let finder = gear[PART_FINDER_850 as usize];
    let ep32 = gear[PART_EYEPIECE_32 as usize];

    assert!(pick_up(&mut world, player, base));
    assert!(place_base(&mut world, player, base, Vec3::new(0.0, 0.0, 0.0), 0.0));
    assert!(pick_up(&mut world, player, tube));
    assert!(fit_item(&mut world, player, tube, base));
    assert!(pick_up(&mut world, player, finder));
    assert!(fit_item(&mut world, player, finder, tube));
    assert!(pick_up(&mut world, player, ep32));
    assert!(fit_item(&mut world, player, ep32, tube));

    // Lift tube with both accessories attached, then drop it onto the flat ground.
    assert!(remove_item(&mut world, player, tube));
    look_at(&mut world, place, player, Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 1.2, -3.0));
    assert!(drop_item(&mut world, player, tube));
    assert_eq!(world.get::<GearItem>(tube).unwrap().state, STATE_LOOSE);
    assert_eq!(world.get::<GearItem>(finder).unwrap().state, STATE_FITTED);
    assert_eq!(world.get::<GearItem>(ep32).unwrap().state, STATE_FITTED);

    for _ in 0..240 {
        step_gear(&mut world, DT);
    }
    let settled_at = world.get::<Spot>(tube).unwrap().at.narrow();
    let settled_vel = world.get::<Moving>(tube).unwrap().velocity;
    let ep_at = world.get::<Spot>(ep32).unwrap().at.narrow();
    assert!(settled_vel.length() < 0.02, "tube failed to settle: vel={settled_vel:?}");
    assert!(ep_at.y >= 0.0, "attached eyepiece clipped below ground: {ep_at:?}");

    // Verify zero persistent drift over another 5 seconds with no input.
    for _ in 0..300 {
        step_gear(&mut world, DT);
    }
    let later_at = world.get::<Spot>(tube).unwrap().at.narrow();
    let drift = (later_at - settled_at).along_plane(Vec3::Y).length();
    assert!(drift < 0.01, "dropped assembled tube drifted {drift:.4} m after settling");
}

#[test]
fn dust_cap_barlow_bahtinov_and_equatorial_kit_assembly_and_physics() {
    let (mut world, place, gear, player) = setup_yard_world();
    let base = gear[PART_DOB_BASE as usize];
    let tube = gear[PART_BIG_TUB_8 as usize];
    let e32 = gear[PART_EYEPIECE_32 as usize];
    let barlow = gear[PART_BARLOW_2X as usize];
    let bahtinov = gear[PART_BAHTINOV as usize];
    let tripod = gear[PART_TRIPOD as usize];
    let eq_head = gear[PART_EQ_HEAD as usize];
    let cw5 = gear[PART_CW5 as usize];
    let larkspur = gear[PART_LARKSPUR_80 as usize];

    // 1. Dust cap starts ON; Bahtinov cannot mount while cap is ON; toggle cap at front aperture!
    assert!(tube_cap_on(&world, tube));
    assert!(pick_up(&mut world, player, base));
    assert!(place_base(&mut world, player, base, Vec3::new(0.0, 0.035, 0.0), 0.0));
    assert!(pick_up(&mut world, player, tube));
    assert!(fit_item(&mut world, player, tube, base));

    assert!(pick_up(&mut world, player, bahtinov));
    assert!(!fit_item(&mut world, player, bahtinov, tube), "Bahtinov cannot fit over closed dust cap");
    assert!(put_home(&mut world, player, bahtinov));

    let mouth = front_aperture(world.get::<Spot>(tube).unwrap());
    look_at(&mut world, place, player, mouth + Vec3::new(0.8, -0.4, 0.0), mouth);
    world.refresh::<Space>();
    assert_eq!(target_action(&world, player), Some(ItemAction::ToggleCap(tube)));
    assert!(apply_action(&mut world, player, ItemAction::ToggleCap(tube)));
    assert!(!tube_cap_on(&world, tube));

    // Once dust cap is off, Bahtinov mounts cleanly and blocks putting cap back on.
    assert!(pick_up(&mut world, player, bahtinov));
    assert!(fit_item(&mut world, player, bahtinov, tube));
    assert!(!toggle_cap(&mut world, tube), "cannot put dust cap on while Bahtinov is mounted");

    // 2. Fit Barlow2x BEFORE eyepiece, then eyepiece; verify optical magnification & FOV!
    assert!(pick_up(&mut world, player, barlow));
    assert!(fit_item(&mut world, player, barlow, tube));
    assert!(pick_up(&mut world, player, e32));
    assert!(fit_item(&mut world, player, e32, tube));
    assert_eq!(fitted_barlow(&world, tube), Some(barlow));
    assert_eq!(fitted_eyepiece(&world, tube), Some(e32));
    assert!((tube_magnification(PART_BIG_TUB_8, PART_EYEPIECE_32, true) - 75.0).abs() < 1e-4);
    assert!((tube_magnification(PART_BIG_TUB_8, PART_EYEPIECE_9, true) - (2400.0 / 9.0)).abs() < 1e-3);
    assert!((Optic::PlosslBarlow.field() - Optic::Plossl.field() * 0.5).abs() < 1e-6);
    assert!((Optic::Plossl9Barlow.field() - Optic::Plossl9.field() * 0.5).abs() < 1e-6);

    // 3. Assemble complete Equatorial kit: Tripod -> EQHead -> CW5 -> Larkspur80 -> Eyepiece32!
    assert!(remove_item(&mut world, player, e32));
    assert!(put_home(&mut world, player, e32));

    assert!(pick_up(&mut world, player, tripod));
    let eq_patio = Vec3::new(1.2, 0.035, 0.8);
    assert!(place_base(&mut world, player, tripod, eq_patio, 0.0));
    assert_eq!(world.get::<GearItem>(tripod).unwrap().state, STATE_FITTED);

    assert!(pick_up(&mut world, player, eq_head));
    assert!(fit_item(&mut world, player, eq_head, tripod));
    let head_at = world.get::<Spot>(eq_head).unwrap().at.narrow();
    let expected_head = eq_rig_pose(eq_patio, Quat::NONE, eq_setup(&world).unwrap(), 0.0).head_at;
    assert!(head_at.distance(expected_head) < 1e-4);
    assert!(!pick_up(&mut world, player, tripod), "cannot lift tripod while EQ head is mounted");

    assert!(pick_up(&mut world, player, cw5));
    assert!(fit_item(&mut world, player, cw5, eq_head));
    assert!(pick_up(&mut world, player, larkspur));
    assert!(fit_item(&mut world, player, larkspur, eq_head));
    assert!(eq_is_balanced(&world, larkspur));
    assert!(!can_observe(&world, larkspur), "Larkspur 80 needs an eyepiece to observe");

    assert!(pick_up(&mut world, player, e32));
    assert!(fit_item(&mut world, player, e32, larkspur));
    assert!(can_observe(&world, larkspur));
    assert!((Optic::Larkspur32.power() - 18.75).abs() < 1e-4);
    assert!((Optic::Larkspur9.power() - (600.0 / 9.0)).abs() < 1e-3);
    assert!(!Optic::Larkspur32.is_inverted());

    // Drop Larkspur 80 onto patio and verify zero persistent physics drift!
    assert!(remove_item(&mut world, player, larkspur));
    look_at(&mut world, place, player, Vec3::new(0.0, 0.035, 1.5), Vec3::new(0.0, 1.2, -1.0));
    assert!(drop_item(&mut world, player, larkspur));
    for _ in 0..240 {
        step_gear(&mut world, DT);
    }
    let settled = world.get::<Spot>(larkspur).unwrap().at.narrow();
    for _ in 0..240 {
        step_gear(&mut world, DT);
    }
    let later = world.get::<Spot>(larkspur).unwrap().at.narrow();
    assert!(
        (later - settled).along_plane(Vec3::Y).length() < 0.01,
        "dropped Larkspur 80 drifted after settling"
    );
}

#[test]
fn tight_obb_selection_rejects_off_aim_and_out_of_reach_targets() {
    let (mut world, place, gear, player) = setup_yard_world();
    let e32 = gear[PART_EYEPIECE_32 as usize];
    let home = spec(PART_EYEPIECE_32).home_at;

    // Directly aimed within reach -> PickUp(e32).
    look_at(&mut world, place, player, Vec3::new(9.45, 0.045, -1.73), home);
    assert_eq!(target_action(&world, player), Some(ItemAction::PickUp(e32)));

    // Aimed 18 cm off to the side -> rejected!
    look_at(&mut world, place, player, Vec3::new(9.45, 0.045, -1.73), home + Vec3::new(0.0, 0.18, 0.0));
    assert_eq!(target_action(&world, player), None);

    // Out of reach (> 2.5 m) -> rejected!
    look_at(&mut world, place, player, Vec3::new(7.40, 0.045, -1.73), home);
    assert_eq!(target_action(&world, player), None);
}

#[test]
fn direct_part_targeting_offers_grab_on_tube_and_observe_on_optics() {
    let (mut world, place, gear, player) = setup_yard_world();
    let base = gear[PART_DOB_BASE as usize];
    let tube = gear[PART_BIG_TUB_8 as usize];
    let finder = gear[PART_FINDER_850 as usize];
    let e32 = gear[PART_EYEPIECE_32 as usize];

    assert!(pick_up(&mut world, player, base));
    assert!(place_base(&mut world, player, base, Vec3::new(0.0, 0.035, 0.0), 0.0));
    assert!(pick_up(&mut world, player, tube));
    assert!(fit_item(&mut world, player, tube, base));
    world.refresh::<Space>();

    // Even before fitting finder/eyepiece, aiming at fitted BigTub8 offers GrabTube(tube)!
    let tube_at = world.get::<Spot>(tube).unwrap().at.narrow();
    assert!(can_grab(&world, tube));
    look_at(&mut world, place, player, Vec3::new(1.0, 0.035, 0.0), tube_at);
    let bare_actions = inspect_actions(&world, player);
    assert_eq!(bare_actions.primary, Some(ItemAction::GrabTube(tube)));
    assert_eq!(bare_actions.secondary, Some(ItemAction::Remove(tube)));

    // Fit finder + eyepiece, then verify aiming at tube -> GrabTube, finder -> Observe, eyepiece -> Observe!
    assert!(pick_up(&mut world, player, finder));
    assert!(fit_item(&mut world, player, finder, tube));
    assert!(pick_up(&mut world, player, e32));
    assert!(fit_item(&mut world, player, e32, tube));
    world.refresh::<Space>();

    look_at(&mut world, place, player, Vec3::new(1.0, 0.035, 0.0), tube_at);
    let tube_actions = inspect_actions(&world, player);
    assert_eq!(tube_actions.primary, Some(ItemAction::GrabTube(tube)));
    assert_eq!(tube_actions.secondary, Some(ItemAction::Remove(tube)));

    let finder_at = world.get::<Spot>(finder).unwrap().at.narrow();
    look_at(&mut world, place, player, finder_at + Vec3::new(0.6, -0.3, 0.5), finder_at);
    let finder_actions = inspect_actions(&world, player);
    assert_eq!(finder_actions.primary, Some(ItemAction::Observe(tube)));
    assert_eq!(finder_actions.secondary, Some(ItemAction::Remove(finder)));

    let e32_at = world.get::<Spot>(e32).unwrap().at.narrow();
    look_at(&mut world, place, player, e32_at + Vec3::new(0.6, -0.5, 0.6), e32_at);
    let ep_actions = inspect_actions(&world, player);
    assert_eq!(ep_actions.primary, Some(ItemAction::Observe(tube)));
    assert_eq!(ep_actions.secondary, Some(ItemAction::Remove(e32)));
}

#[test]
fn eq_part_targeting_and_surface_placement_reset_eq_setup() {
    let (mut world, place, gear, player) = setup_yard_world();
    let tripod = gear[PART_TRIPOD as usize];
    let eq_head = gear[PART_EQ_HEAD as usize];
    let cw5 = gear[PART_CW5 as usize];

    // Tripod placed on backyard grass initializes tilted grass EqSetup.
    let grass_at = Vec3::new(3.6, 0.0, 1.4);
    assert!(pick_up(&mut world, player, tripod));
    assert!(place_base(&mut world, player, tripod, grass_at, 0.0));
    let eq_grass = eq_setup(&world).expect("EqSetup attached on tripod");
    assert!(!eq_grass.is_level());
    assert!((eq_grass.level_x_deg - eq_sim::GRASS_INIT_LEVEL_X_DEG).abs() < 1e-5);
    assert!((eq_grass.level_z_deg - eq_sim::GRASS_INIT_LEVEL_Z_DEG).abs() < 1e-5);

    // Aiming at bare placed tripod offers LevelTripod (E) and Remove (X).
    world.refresh::<Space>();
    look_at(&mut world, place, player, grass_at + Vec3::new(1.1, 0.0, 0.0), grass_at + Vec3::Y * 0.45);
    let tripod_bare = inspect_actions(&world, player);
    assert_eq!(tripod_bare.primary, Some(ItemAction::LevelTripod(tripod)));
    assert_eq!(tripod_bare.secondary, Some(ItemAction::Remove(tripod)));

    // Fit EQ head + CW5: aiming at head -> PolarAlign, aiming at cw5 -> BalanceEq + Remove.
    assert!(pick_up(&mut world, player, eq_head));
    assert!(fit_item(&mut world, player, eq_head, tripod));
    assert!(pick_up(&mut world, player, cw5));
    assert!(fit_item(&mut world, player, cw5, eq_head));
    world.refresh::<Space>();

    let head_at = world.get::<Spot>(eq_head).unwrap().at.narrow();
    look_at(&mut world, place, player, grass_at + Vec3::new(1.1, 0.0, 0.0), head_at + Vec3::Y * 0.13);
    let head_actions = inspect_actions(&world, player);
    assert_eq!(head_actions.primary, Some(ItemAction::PolarAlign(eq_head)));
    assert_eq!(head_actions.secondary, None);

    let cw5_at = world.get::<Spot>(cw5).unwrap().at.narrow();
    look_at(&mut world, place, player, grass_at + Vec3::new(1.1, 0.0, 0.0), cw5_at);
    let cw_actions = inspect_actions(&world, player);
    assert_eq!(cw_actions.primary, Some(ItemAction::BalanceEq(cw5)));
    assert_eq!(cw_actions.secondary, Some(ItemAction::Remove(cw5)));

    // Disassemble and re-place tripod on stone patio -> resets to patio level!
    assert!(remove_item(&mut world, player, cw5));
    assert!(put_home(&mut world, player, cw5));
    assert!(remove_item(&mut world, player, eq_head));
    assert!(put_home(&mut world, player, eq_head));
    assert!(remove_item(&mut world, player, tripod));
    assert!(place_base(&mut world, player, tripod, Vec3::new(1.0, 0.035, 0.5), 0.0));
    let eq_patio = eq_setup(&world).expect("EqSetup attached on tripod");
    assert!(eq_patio.is_level());
    assert!((eq_patio.level_x_deg - eq_sim::PATIO_INIT_LEVEL_X_DEG).abs() < 1e-5);
}

#[test]
fn assembled_equatorial_and_dobsonian_rigs_stay_centered_and_stationary() {
    let (mut world, _place, gear, player) = setup_yard_world();
    let tripod = gear[PART_TRIPOD as usize];
    let eq_head = gear[PART_EQ_HEAD as usize];
    let cw5 = gear[PART_CW5 as usize];
    let larkspur = gear[PART_LARKSPUR_80 as usize];
    let base = gear[PART_DOB_BASE as usize];
    let dob = gear[PART_BIG_TUB_8 as usize];

    let tripod_pos = Vec3::new(0.8, 0.0, 0.6);
    assert!(pick_up(&mut world, player, tripod));
    assert!(place_base(&mut world, player, tripod, tripod_pos, 0.4));
    assert!(pick_up(&mut world, player, eq_head));
    assert!(fit_item(&mut world, player, eq_head, tripod));
    assert!(pick_up(&mut world, player, cw5));
    assert!(fit_item(&mut world, player, cw5, eq_head));
    assert!(pick_up(&mut world, player, larkspur));
    assert!(fit_item(&mut world, player, larkspur, eq_head));

    let base_pos = Vec3::new(-1.0, 0.0, 0.6);
    assert!(pick_up(&mut world, player, base));
    assert!(place_base(&mut world, player, base, base_pos, 0.0));
    assert!(pick_up(&mut world, player, dob));
    assert!(fit_item(&mut world, player, dob, base));

    // Step 5 full seconds (300 ticks) of physics: fitted mounts must stay dead-still and centered.
    for _ in 0..300 {
        step_gear(&mut world, DT);
    }
    let tripod_spot = world.get::<Spot>(tripod).unwrap();
    let head_spot = world.get::<Spot>(eq_head).unwrap();
    let base_spot = world.get::<Spot>(base).unwrap();
    assert!(
        (tripod_spot.at.narrow() - tripod_pos).length() < 1e-5,
        "tripod drifted from {tripod_pos:?} to {:?}",
        tripod_spot.at.narrow()
    );
    assert!(
        tripod_spot.turn.up().y > 0.9999,
        "tripod tilted off-vertical under fitted EQ head: up={:?}",
        tripod_spot.turn.up()
    );
    let expected_head = eq_rig_pose(tripod_pos, Quat::NONE, eq_setup(&world).unwrap(), 0.0).head_at;
    assert!(
        (head_spot.at.narrow() - expected_head).length() < 1e-5,
        "EQ head disconnected from tripod top: expected {expected_head:?}, got {:?}",
        head_spot.at.narrow()
    );
    assert!(
        (base_spot.at.narrow() - base_pos).length() < 1e-5,
        "Dobsonian base drifted from {base_pos:?} to {:?}",
        base_spot.at.narrow()
    );
}

#[test]
fn reset_all_gear_restores_all_eleven_parts_caps_focus_and_eq_setup() {
    let (mut world, _place, gear, player) = setup_yard_world();
    let base = gear[PART_DOB_BASE as usize];
    let tube = gear[PART_BIG_TUB_8 as usize];
    let finder = gear[PART_FINDER_850 as usize];
    let e32 = gear[PART_EYEPIECE_32 as usize];
    let e9 = gear[PART_EYEPIECE_9 as usize];
    let barlow = gear[PART_BARLOW_2X as usize];
    let bahtinov = gear[PART_BAHTINOV as usize];
    let tripod = gear[PART_TRIPOD as usize];
    let eq_head = gear[PART_EQ_HEAD as usize];
    let cw5 = gear[PART_CW5 as usize];
    let larkspur = gear[PART_LARKSPUR_80 as usize];

    // Assemble Dobsonian stack, remove dust cap, fit Bahtinov + Barlow + Eyepiece, slew & defocus.
    assert!(pick_up(&mut world, player, base));
    assert!(place_base(&mut world, player, base, Vec3::new(-1.0, 0.035, 0.5), 0.6));
    assert!(pick_up(&mut world, player, tube));
    assert!(fit_item(&mut world, player, tube, base));
    assert!(toggle_cap(&mut world, tube));
    assert!(pick_up(&mut world, player, finder));
    assert!(fit_item(&mut world, player, finder, tube));
    assert!(pick_up(&mut world, player, bahtinov));
    assert!(fit_item(&mut world, player, bahtinov, tube));
    assert!(pick_up(&mut world, player, barlow));
    assert!(fit_item(&mut world, player, barlow, tube));
    assert!(pick_up(&mut world, player, e32));
    assert!(fit_item(&mut world, player, e32, tube));
    {
        let mut tg = world.get_mut::<GearItem>(tube).unwrap();
        tg.az = 2.1;
        tg.alt = 0.8;
    }
    world.get_mut::<GearItem>(e32).unwrap().focus_mm = 38.0;

    // Place Tripod on uneven grass with altered EqSetup, fit EQHead + CW5, drop Larkspur loose, carry e9.
    assert!(pick_up(&mut world, player, tripod));
    assert!(place_base(&mut world, player, tripod, Vec3::new(3.8, 0.0, 1.4), 0.25));
    {
        let mut eq = world.get_mut::<eq_sim::EqSetup>(tripod).unwrap();
        eq.slide_cw(0.10);
        eq.adjust_polar(-3.0, 2.0, false);
        eq.lock_clutches();
    }
    assert!(pick_up(&mut world, player, eq_head));
    assert!(fit_item(&mut world, player, eq_head, tripod));
    assert!(pick_up(&mut world, player, cw5));
    assert!(fit_item(&mut world, player, cw5, eq_head));
    assert!(pick_up(&mut world, player, larkspur));
    assert!(drop_item(&mut world, player, larkspur));
    assert!(pick_up(&mut world, player, e9));

    // Reset all gear back to pristine shed home state.
    reset_all_gear(&mut world);

    for (idx, entity) in gear.into_iter().enumerate() {
        let kind = idx as u32;
        let part = spec(kind);
        let item = *world.get::<GearItem>(entity).unwrap();
        let spot = *world.get::<Spot>(entity).unwrap();
        let col = *world.get::<Collider>(entity).unwrap();
        assert_eq!(item.kind, kind);
        assert_eq!(item.state, STATE_HOME);
        assert_eq!(item.holder, Entity::NONE);
        assert_eq!(item.parent, Entity::NONE);
        assert_eq!(item.az, 0.0);
        assert_eq!(item.alt, 0.0);
        assert_eq!(item.focus_mm, part.best_focus_mm);
        assert_eq!(cap_on(&item), kind == PART_BIG_TUB_8);
        assert_eq!(item.spare, if kind == PART_BIG_TUB_8 { CAP_ON } else { 0 });
        assert!(spot.at.narrow().distance(part.home_at) < 1e-5, "part {kind} home_at");
        assert!(spot.turn.dot(part.home_turn).abs() > 0.9999, "part {kind} home_turn");
        assert!(!world.has::<Mass>(entity) && !world.has::<Moving>(entity), "part {kind} kinematic");
        assert_eq!(col.layers, layer::SOLID | LAYER_GEAR, "part {kind} collider layers");
    }
    assert_eq!(eq_setup(&world), Some(eq_sim::EqSetup::on_patio()));
}

#[test]
fn guide_command_wave7_variants_pack_to_unique_nonzero_tags_and_field_tools_flags_roundtrip() {
    use std::collections::BTreeSet;
    use telescope_shared::{
        GuideCommand, lessons::LessonKind, optics_sim, set_tools_flashlight, set_tools_lesson,
        set_tools_moonless, tools::FieldTools, tools_flashlight, tools_lesson, tools_moonless,
    };

    assert_eq!(GuideCommand::None.pack(), 0);
    assert_eq!(GuideCommand::WaitMinutes(0).pack(), 100);
    assert_eq!(GuideCommand::from_packed(100), GuideCommand::WaitMinutes(0));

    let variants = [
        GuideCommand::SelectTarget(0),
        GuideCommand::SelectTarget(35),
        GuideCommand::ClearTarget,
        GuideCommand::EnableLaser,
        GuideCommand::SetGuideOpen(false),
        GuideCommand::SetGuideOpen(true),
        GuideCommand::SetFilter(optics_sim::FILTER_NONE),
        GuideCommand::SetFilter(optics_sim::FILTER_MOON),
        GuideCommand::SetFilter(optics_sim::FILTER_UHC),
        GuideCommand::ToggleGoto,
        GuideCommand::SlewGoto,
        GuideCommand::ToggleFlashlight,
        GuideCommand::SetMoonless(false),
        GuideCommand::SetMoonless(true),
        GuideCommand::SetLesson(0),
        GuideCommand::SetLesson(1),
        GuideCommand::SetLesson(2),
        GuideCommand::WaitMinutes(0),
        GuideCommand::WaitMinutes(15),
        GuideCommand::WaitMinutes(60),
    ];
    let mut tags = BTreeSet::new();
    for cmd in variants {
        let raw = cmd.pack();
        assert_ne!(raw, 0, "{cmd:?} must pack to a non-zero wire tag");
        assert!(tags.insert(raw), "duplicate wire tag {raw} for {cmd:?}");
        assert_eq!(GuideCommand::from_packed(raw), cmd, "round-trip mismatch for {cmd:?}");
    }

    let mut ft = FieldTools::default();
    assert!(!tools_flashlight(&ft));
    assert!(!tools_moonless(&ft));
    assert_eq!(tools_lesson(&ft), LessonKind::FreePlay);

    set_tools_flashlight(&mut ft, true);
    set_tools_moonless(&mut ft, true);
    set_tools_lesson(&mut ft, LessonKind::EquatorialLarkspur);
    assert!(tools_flashlight(&ft));
    assert!(tools_moonless(&ft));
    assert_eq!(tools_lesson(&ft), LessonKind::EquatorialLarkspur);

    set_tools_flashlight(&mut ft, false);
    set_tools_lesson(&mut ft, LessonKind::FirstNightDob);
    assert!(!tools_flashlight(&ft));
    assert!(tools_moonless(&ft));
    assert_eq!(tools_lesson(&ft), LessonKind::FirstNightDob);
}

#[test]
fn physical_filters_and_goto_hand_pad_thread_plug_slew_and_unscrew() {
    use telescope_shared::optics_sim::{self, RigOptics};

    let (mut world, place, _gear, player) = setup_yard_world();
    world.register::<RigOptics>();
    let root = world.spawn((Spot { at: Vec3::ZERO.wide(), place, ..Spot::default() }, RigOptics::default()));
    world.refresh::<Space>();

    let e32 = find_kind(&world, PART_EYEPIECE_32).unwrap();
    let e9 = find_kind(&world, PART_EYEPIECE_9).unwrap();
    let moon_f = find_kind(&world, PART_FILTER_MOON).unwrap();
    let uhc_f = find_kind(&world, PART_FILTER_UHC).unwrap();
    let hand_pad = find_kind(&world, PART_HAND_PAD).unwrap();
    let tripod = find_kind(&world, PART_TRIPOD).unwrap();
    let eq_head = find_kind(&world, PART_EQ_HEAD).unwrap();

    // Thread Moon filter onto 32 mm eyepiece while eyepiece is still resting in the foam tray!
    assert!(pick_up(&mut world, player, moon_f));
    assert!(fit_item(&mut world, player, moon_f, e32));
    assert_eq!(fitted_filter(&world, e32), Some(moon_f));
    assert_eq!(world.get::<RigOptics>(root).unwrap().filter_32, optics_sim::FILTER_MOON);

    // Picking up the 32 mm eyepiece keeps the Moon filter threaded onto it!
    assert!(pick_up(&mut world, player, e32));
    assert_eq!(world.get::<GearItem>(moon_f).unwrap().state, STATE_FITTED);
    assert_eq!(world.get::<GearItem>(moon_f).unwrap().parent, e32);
    assert_eq!(world.get::<RigOptics>(root).unwrap().filter_32, optics_sim::FILTER_MOON);
    assert!(put_home(&mut world, player, e32));

    // Unscrewing the Moon filter clears filter_32 and puts the filter in hand.
    assert!(pick_up(&mut world, player, moon_f));
    assert_eq!(fitted_filter(&world, e32), None);
    assert_eq!(world.get::<RigOptics>(root).unwrap().filter_32, optics_sim::FILTER_NONE);
    assert!(put_home(&mut world, player, moon_f));

    // Thread UHC filter onto 9 mm eyepiece -> syncs filter_9!
    assert!(pick_up(&mut world, player, uhc_f));
    assert!(fit_item(&mut world, player, uhc_f, e9));
    assert_eq!(world.get::<RigOptics>(root).unwrap().filter_9, optics_sim::FILTER_UHC);

    // GoTo hand controller cannot plug into a bare tripod without the EQ head fitted.
    assert!(pick_up(&mut world, player, tripod));
    assert!(place_base(&mut world, player, tripod, Vec3::new(1.5, 0.035, 0.0), 0.0));
    assert!(pick_up(&mut world, player, hand_pad));
    assert!(!fit_item(&mut world, player, hand_pad, tripod));
    assert!(put_home(&mut world, player, hand_pad));

    // Fit EQ head onto tripod, then plug GoTo hand controller into EQ mount (parented to tripod holster)!
    assert!(pick_up(&mut world, player, eq_head));
    assert!(fit_item(&mut world, player, eq_head, tripod));
    assert!(pick_up(&mut world, player, hand_pad));
    assert!(fit_item(&mut world, player, hand_pad, eq_head));
    assert_eq!(world.get::<GearItem>(hand_pad).unwrap().state, STATE_FITTED);
    assert_eq!(world.get::<GearItem>(hand_pad).unwrap().parent, tripod);
    assert!(world.get::<RigOptics>(root).unwrap().goto_plugged);

    // Aiming at plugged-in hand pad offers primary SlewGoto and secondary Remove (unplug).
    let pad_at = world.get::<Spot>(hand_pad).unwrap().at.narrow();
    look_at(&mut world, place, player, pad_at + Vec3::new(0.45, 0.15, 0.45), pad_at);
    world.refresh::<Space>();
    let actions = inspect_actions(&world, player);
    assert_eq!(actions.primary, Some(ItemAction::SlewGoto(hand_pad)));
    assert_eq!(actions.secondary, Some(ItemAction::Remove(hand_pad)));

    // Unplugging clears optics.goto_plugged.
    assert!(pick_up(&mut world, player, hand_pad));
    assert!(!world.get::<RigOptics>(root).unwrap().goto_plugged);
}
