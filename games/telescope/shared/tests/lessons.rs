//! Standalone deterministic verification suite for the live guided lesson checklists
//! (`games/telescope/shared/src/lessons.rs`).

use telescope_shared::{Aim, guide, house_life, house_state, items, sky, tools};

#[path = "../src/lessons.rs"]
mod lessons;

use das_entity::{Entity, World};
use das_math::Vec3;
use das_movement::{Legs, Walker};
use das_place::{Place, Spot};
use lessons::{
    EQ_POLAR_TOLERANCE_DEG, LessonKind, LessonProgress, MOON_AIM_TOLERANCE_DEG, OUTDOOR_MAX_X,
    STRAY_LAMP_LIMIT, TARGET_JUPITER, TARGET_MOON, evaluate, is_outdoors,
};
use telescope_shared::{
    AIM_LARKSPUR, VIEW_GRAB,
    eq_sim::EqSetup,
    fasteners::{self, FastenerId, RigFasteners},
    house_state::{DOOR_SHED_L, DOOR_SHED_R, HouseDoors, HouseLights, SHED_RED, SHED_WHITE},
    items::{
        GearItem, PART_BARLOW_2X, PART_BIG_TUB_8, PART_CW5, PART_DOB_BASE, PART_EQ_HEAD, PART_EYEPIECE_9,
        PART_EYEPIECE_32, PART_FINDER_850, PART_LARKSPUR_80, PART_TRIPOD,
    },
    sky::{DEG, SkyState, angles},
    tools::FieldTools,
};

fn make_world() -> (World, Entity) {
    let mut world = World::new();
    das_physics::register(&mut world);
    das_movement::register(&mut world);
    items::register(&mut world);
    fasteners::register(&mut world);
    house_state::register(&mut world);
    tools::register(&mut world);
    world.register::<Place>();
    world.register::<Aim>();

    let place = world.spawn((
        Place::default(),
        HouseLights::default(),
        HouseDoors::default(),
        FieldTools::default(),
        RigFasteners::default(),
    ));
    let _gear = items::spawn_gear(&mut world, place);
    let player =
        world.spawn((Spot { place, ..Spot::default() }, Walker::default(), Legs::default(), Aim::default()));
    (world, player)
}

fn pick_and_fit(world: &mut World, player: Entity, child_kind: u32, parent_kind: u32) {
    let child = items::find_kind(world, child_kind).expect("child gear exists");
    let parent = items::find_kind(world, parent_kind).expect("parent gear exists");
    assert!(items::pick_up(world, player, child), "pick up {child_kind}");
    assert!(items::fit_item(world, player, child, parent), "fit {child_kind} onto {parent_kind}");
}

fn done_flags(view: &lessons::LessonView) -> Vec<bool> {
    view.steps.iter().map(|s| s.done).collect()
}

#[test]
fn free_play_metadata_and_outdoor_zone_checks() {
    assert_eq!(
        LessonKind::ALL,
        [LessonKind::FreePlay, LessonKind::FirstNightDob, LessonKind::EquatorialLarkspur]
    );
    for (idx, kind) in LessonKind::ALL.into_iter().enumerate() {
        assert_eq!(kind.as_u32(), idx as u32);
        assert_eq!(LessonKind::from_u32(idx as u32), kind);
        assert!(!kind.title().is_empty());
        assert!(!kind.blurb().is_empty());
    }
    assert_eq!(LessonKind::from_u32(99), LessonKind::FreePlay);

    let (world, _player) = make_world();
    let sky = SkyState::epoch();
    let view = evaluate(LessonKind::FreePlay, &world, None, &sky);
    assert_eq!(view.kind, LessonKind::FreePlay);
    assert_eq!(view.title, "Free Play (Sandbox)");
    assert!(view.blurb.contains("ISS pass") && view.blurb.contains("Orionid meteors"));
    assert!(view.steps.is_empty());
    assert_eq!(view.active_index, None);
    assert_eq!(view.completed_count(), 0);
    assert_eq!(view.total_count(), 0);
    assert!(!view.is_complete());
    assert!(view.active_step().is_none());

    // Outdoor boundary: patio, lawn, and deck pass; shed, threshold, and house interior do not.
    assert!(is_outdoors(Vec3::new(0.0, 0.035, 0.0)));
    assert!(is_outdoors(Vec3::new(4.2, 0.0, 3.1)));
    assert!(is_outdoors(Vec3::new(0.0, 0.36, -8.0)));
    assert!(!is_outdoors(Vec3::new(OUTDOOR_MAX_X, 0.045, -0.7)));
    assert!(!is_outdoors(Vec3::new(7.40, 0.045, -1.65)));
    assert!(!is_outdoors(Vec3::new(-1.8, 0.36, -12.0)));

    // Verify all show_target references point to real TARGETS entries.
    for kind in LessonKind::ALL {
        let v = evaluate(kind, &world, None, &sky);
        for step in &v.steps {
            assert!(!step.text.is_empty() && !step.how.is_empty() && !step.why.is_empty());
            if let Some(target_idx) = step.show_target {
                assert!(target_idx < guide::TARGETS.len(), "invalid target index {target_idx}");
            }
        }
    }
}

#[test]
fn lesson_1_first_night_dob_steps_complete_one_by_one() {
    let (mut world, player) = make_world();
    let sky = SkyState::epoch();

    // Fresh world: 0/8 steps done (default shed Dob tube does NOT trigger step 6).
    let view0 = evaluate(LessonKind::FirstNightDob, &world, None, &sky);
    assert_eq!(view0.title, "First Night: Borealis Big Tub 8″");
    assert_eq!(view0.total_count(), 8);
    assert_eq!(view0.completed_count(), 0);
    assert_eq!(view0.active_index, Some(0));
    assert!(!view0.is_complete());
    assert_eq!(done_flags(&view0), vec![false; 8]);
    assert_eq!(view0.steps[5].show_target, Some(TARGET_MOON));

    // Step 1: Turn off house lights; open white shed bulb (0.25 > 0.12) still fails until switched to red.
    let root = world.only::<HouseLights>().unwrap();
    {
        let mut lights = world.get_mut::<HouseLights>(root).unwrap();
        lights.mask = 0;
        lights.shed_mode = SHED_WHITE;
    }
    let progress_shed_white = LessonProgress::from_world(&world, None, &sky);
    assert!(progress_shed_white.stray_lamps > STRAY_LAMP_LIMIT);
    assert!(!progress_shed_white.evaluate(LessonKind::FirstNightDob).steps[0].done);

    world.get_mut::<HouseLights>(root).unwrap().shed_mode = SHED_RED;
    let view1 = evaluate(LessonKind::FirstNightDob, &world, None, &sky);
    assert_eq!(view1.completed_count(), 1);
    assert_eq!(view1.active_index, Some(1));
    assert_eq!(done_flags(&view1), vec![true, false, false, false, false, false, false, false]);

    // Step 2: Placing base inside the shed fails; placing it outdoors on the patio passes.
    let dob_base = items::find_kind(&world, PART_DOB_BASE).unwrap();
    assert!(items::pick_up(&mut world, player, dob_base));
    assert!(items::place_base(&mut world, player, dob_base, Vec3::new(7.0, 0.045, -1.0), 0.0));
    assert!(!evaluate(LessonKind::FirstNightDob, &world, None, &sky).steps[1].done);

    assert!(items::pick_up(&mut world, player, dob_base));
    assert!(items::place_base(&mut world, player, dob_base, Vec3::new(0.0, 0.035, 0.0), 0.0));
    let view2 = evaluate(LessonKind::FirstNightDob, &world, None, &sky);
    assert_eq!(view2.completed_count(), 2);
    assert_eq!(view2.active_index, Some(2));
    assert!(view2.steps[1].done && !view2.steps[2].done);

    // Step 3: Lift Big Tub 8 onto the rocker base (faces north az=0, >100° away from Moon).
    pick_and_fit(&mut world, player, PART_BIG_TUB_8, PART_DOB_BASE);
    let view3 = evaluate(LessonKind::FirstNightDob, &world, None, &sky);
    assert_eq!(view3.completed_count(), 3);
    assert_eq!(view3.active_index, Some(3));
    assert!(view3.steps[2].done && !view3.steps[3].done && !view3.steps[5].done);

    // Step 4: Take off the front dust cap.
    let dob = items::find_kind(&world, PART_BIG_TUB_8).unwrap();
    assert!(items::toggle_cap(&mut world, dob));
    let view4 = evaluate(LessonKind::FirstNightDob, &world, None, &sky);
    assert_eq!(view4.completed_count(), 4);
    assert_eq!(view4.active_index, Some(4));
    assert!(view4.steps[3].done && !view4.steps[4].done);

    // Step 5: Fit both 8×50 finder and 32 mm Plössl eyepiece (finder alone is insufficient).
    pick_and_fit(&mut world, player, PART_FINDER_850, PART_BIG_TUB_8);
    assert!(!evaluate(LessonKind::FirstNightDob, &world, None, &sky).steps[4].done);
    pick_and_fit(&mut world, player, PART_EYEPIECE_32, PART_BIG_TUB_8);
    let view5 = evaluate(LessonKind::FirstNightDob, &world, None, &sky);
    assert_eq!(view5.completed_count(), 5);
    assert_eq!(view5.active_index, Some(5));
    assert_eq!(view5.active_step().and_then(|s| s.show_target), Some(TARGET_MOON));

    // Step 6: Grab & rough-aim Big Tub 8 within 12° of the Moon (20° away fails, 5° passes).
    let (moon_az, moon_alt) = angles(sky.moon);
    let far_aim = Aim {
        az: moon_az + (MOON_AIM_TOLERANCE_DEG + 8.0) * DEG,
        alt: moon_alt,
        view: VIEW_GRAB,
        ..Aim::default()
    };
    assert!(!evaluate(LessonKind::FirstNightDob, &world, Some(far_aim), &sky).steps[5].done);

    let near_aim = Aim { az: moon_az + 5.0 * DEG, alt: moon_alt, view: VIEW_GRAB, ..Aim::default() };
    let view6 = evaluate(LessonKind::FirstNightDob, &world, Some(near_aim), &sky);
    assert_eq!(view6.completed_count(), 6);
    assert_eq!(view6.active_index, Some(6));
    assert!(view6.steps[5].done && !view6.steps[6].done);

    // Step 7: Focus sharp and log the Moon; slewing away afterward keeps Step 6 complete.
    {
        let mut ft = world.get_mut::<FieldTools>(root).unwrap();
        assert_eq!(ft.check_and_log(sky.moon, 2.0, &sky), Some(TARGET_MOON));
    }
    world.get_mut::<GearItem>(dob).unwrap().alt = 80.0 * DEG;
    let view7 = evaluate(LessonKind::FirstNightDob, &world, None, &sky);
    assert_eq!(view7.completed_count(), 7);
    assert_eq!(view7.active_index, Some(7));
    assert!(view7.steps[5].done && view7.steps[6].done && !view7.steps[7].done);

    // Step 8a: Swap in 9 mm eyepiece -> completes Lesson 1 while keeping Step 5 done.
    let ep32 = items::find_kind(&world, PART_EYEPIECE_32).unwrap();
    assert!(items::remove_item(&mut world, player, ep32));
    assert!(items::put_home(&mut world, player, ep32));
    pick_and_fit(&mut world, player, PART_EYEPIECE_9, PART_BIG_TUB_8);
    let view8_ep9 = evaluate(LessonKind::FirstNightDob, &world, None, &sky);
    assert!(view8_ep9.is_complete());
    assert_eq!(view8_ep9.completed_count(), 8);
    assert_eq!(view8_ep9.active_index, None);
    assert_eq!(done_flags(&view8_ep9), vec![true; 8]);

    // Step 8b: Swap back to 32 mm, then add 2× Barlow -> also completes Step 8.
    let ep9 = items::find_kind(&world, PART_EYEPIECE_9).unwrap();
    assert!(items::remove_item(&mut world, player, ep9));
    assert!(items::put_home(&mut world, player, ep9));
    pick_and_fit(&mut world, player, PART_EYEPIECE_32, PART_BIG_TUB_8);
    assert!(!evaluate(LessonKind::FirstNightDob, &world, None, &sky).steps[7].done);

    pick_and_fit(&mut world, player, PART_BARLOW_2X, PART_BIG_TUB_8);
    assert!(evaluate(LessonKind::FirstNightDob, &world, None, &sky).is_complete());

    // Step 8c: Remove Barlow and log Jupiter -> planet log also completes Step 8.
    let barlow = items::find_kind(&world, PART_BARLOW_2X).unwrap();
    assert!(items::remove_item(&mut world, player, barlow));
    assert!(items::put_home(&mut world, player, barlow));
    assert!(!evaluate(LessonKind::FirstNightDob, &world, None, &sky).steps[7].done);
    assert!(world.get_mut::<FieldTools>(root).unwrap().set_logged(TARGET_JUPITER));
    assert!(evaluate(LessonKind::FirstNightDob, &world, None, &sky).is_complete());
}

#[test]
fn lesson_2_equatorial_larkspur_steps_complete_one_by_one() {
    let (mut world, player) = make_world();
    let sky = SkyState::epoch();

    // Fresh world: 0/8 done (shed tripod never pre-completes Step 1).
    let view0 = evaluate(LessonKind::EquatorialLarkspur, &world, None, &sky);
    assert_eq!(view0.title, "Equatorial Setup: Wilson Optics Larkspur 80");
    assert_eq!(view0.total_count(), 8);
    assert_eq!(view0.completed_count(), 0);
    assert_eq!(view0.active_index, Some(0));
    assert_eq!(done_flags(&view0), vec![false; 8]);

    // Step 1: Place steel tripod on uneven backyard grass (tilted 3.0° -> still incomplete until leveled!).
    let tripod = items::find_kind(&world, PART_TRIPOD).unwrap();
    assert!(items::pick_up(&mut world, player, tripod));
    assert!(items::place_base(&mut world, player, tripod, Vec3::new(4.0, 0.0, 2.5), 0.0));
    assert!(!evaluate(LessonKind::EquatorialLarkspur, &world, None, &sky).steps[0].done);

    let eq_entity = items::eq_setup_entity(&world).unwrap();
    world.get_mut::<EqSetup>(eq_entity).unwrap().trim_level(-2.4, 1.8, false);
    let view1 = evaluate(LessonKind::EquatorialLarkspur, &world, None, &sky);
    assert_eq!(view1.completed_count(), 1);
    assert_eq!(view1.active_index, Some(1));
    assert!(view1.steps[0].done && !view1.steps[1].done);

    // Step 2: Mount EQ head & tighten all 4 pier bolts (unbolted EQ head stays incomplete).
    pick_and_fit(&mut world, player, PART_EQ_HEAD, PART_TRIPOD);
    assert!(!evaluate(LessonKind::EquatorialLarkspur, &world, None, &sky).steps[1].done);
    let fast_entity = items::rig_fasteners_entity(&world).unwrap();
    {
        let mut fast = world.get_mut::<RigFasteners>(fast_entity).unwrap();
        for id in FastenerId::PIER_BOLTS {
            fast.set_immediate(id, true);
        }
    }
    let view2 = evaluate(LessonKind::EquatorialLarkspur, &world, None, &sky);
    assert_eq!(view2.completed_count(), 2);
    assert_eq!(view2.active_index, Some(2));
    assert!(view2.steps[1].done && !view2.steps[2].done);

    // Step 3: Stage 1 Rough North (starts 42° off North -> swing to within ±5°).
    world.get_mut::<EqSetup>(eq_entity).unwrap().adjust_rough_az_deg(-40.5);
    let view3 = evaluate(LessonKind::EquatorialLarkspur, &world, None, &sky);
    assert_eq!(view3.completed_count(), 3);
    assert_eq!(view3.active_index, Some(3));
    assert!(view3.steps[2].done && !view3.steps[3].done);

    // Step 4: Stage 2 Side Latitude Dial (starts at 31.0° -> crank to Boulder 40.0° within ±1.5°).
    world.get_mut::<EqSetup>(eq_entity).unwrap().set_latitude_deg(40.5);
    let view4 = evaluate(LessonKind::EquatorialLarkspur, &world, None, &sky);
    assert_eq!(view4.completed_count(), 4);
    assert_eq!(view4.active_index, Some(4));
    assert!(view4.steps[3].done && !view4.steps[4].done);

    // Step 5: Stage 3 Fine Polar Scope (< 0.20° error).
    {
        let mut eq = world.get_mut::<EqSetup>(eq_entity).unwrap();
        eq.polar_az_err_deg = 0.28;
        eq.polar_alt_err_deg = 0.12;
        assert!(eq.polar_error_deg() >= EQ_POLAR_TOLERANCE_DEG);
    }
    assert!(!evaluate(LessonKind::EquatorialLarkspur, &world, None, &sky).steps[4].done);
    {
        let mut eq = world.get_mut::<EqSetup>(eq_entity).unwrap();
        eq.polar_az_err_deg = 0.08;
        eq.polar_alt_err_deg = -0.05;
        assert!(eq.polar_error_deg() < EQ_POLAR_TOLERANCE_DEG);
    }
    let view5 = evaluate(LessonKind::EquatorialLarkspur, &world, None, &sky);
    assert_eq!(view5.completed_count(), 5);
    assert_eq!(view5.active_index, Some(5));
    assert!(view5.steps[4].done && !view5.steps[5].done);

    // Step 6: Fit 5 kg counterweight, Larkspur 80 refractor & 32 mm eyepiece.
    pick_and_fit(&mut world, player, PART_CW5, PART_EQ_HEAD);
    pick_and_fit(&mut world, player, PART_LARKSPUR_80, PART_EQ_HEAD);
    assert!(!evaluate(LessonKind::EquatorialLarkspur, &world, None, &sky).steps[5].done);
    pick_and_fit(&mut world, player, PART_EYEPIECE_32, PART_LARKSPUR_80);
    // Unlock clutches to perform realistic RA counterweight balance test.
    world.get_mut::<EqSetup>(eq_entity).unwrap().unlock_clutches();
    let view6 = evaluate(LessonKind::EquatorialLarkspur, &world, None, &sky);
    assert_eq!(view6.completed_count(), 6);
    assert_eq!(view6.active_index, Some(6));
    assert!(view6.steps[5].done && !view6.steps[6].done);

    // Step 7: Slide the 5 kg counterweight to balance RA torque & lock clutches (R).
    let lark = items::find_kind(&world, PART_LARKSPUR_80).unwrap();
    let tube_mass_kg = items::tube_total_mass_kg(&world, lark);
    let ideal_cw = EqSetup::ideal_cw_pos(tube_mass_kg, 1);
    world.get_mut::<EqSetup>(eq_entity).unwrap().set_cw_pos(ideal_cw);
    assert!(!evaluate(LessonKind::EquatorialLarkspur, &world, None, &sky).steps[6].done);
    world.get_mut::<EqSetup>(eq_entity).unwrap().lock_clutches();
    let view7 = evaluate(LessonKind::EquatorialLarkspur, &world, None, &sky);
    assert_eq!(view7.completed_count(), 7);
    assert_eq!(view7.active_index, Some(7));
    assert!(view7.steps[6].done && !view7.steps[7].done);

    // Step 8: Moon alone does NOT count; logging Jupiter (or Saturn / deep-sky target) finishes Lesson 2!
    let root = world.only::<FieldTools>().unwrap();
    assert!(world.get_mut::<FieldTools>(root).unwrap().set_logged(TARGET_MOON));
    assert!(!evaluate(LessonKind::EquatorialLarkspur, &world, None, &sky).steps[7].done);

    let jupiter_dir = guide::target_direction(&guide::TARGETS[TARGET_JUPITER], &sky);
    assert_eq!(
        world.get_mut::<FieldTools>(root).unwrap().check_and_log(jupiter_dir, 2.0, &sky),
        Some(TARGET_JUPITER)
    );
    let view8 = evaluate(LessonKind::EquatorialLarkspur, &world, None, &sky);
    assert!(view8.is_complete());
    assert_eq!(view8.completed_count(), 8);
    assert_eq!(view8.active_index, None);
    assert_eq!(done_flags(&view8), vec![true; 8]);
}

#[test]
fn player_helper_is_bitwise_deterministic_and_consistent_with_from_world() {
    let (mut world, player) = make_world();
    let root = world.only::<HouseLights>().unwrap();
    {
        let mut lights = world.get_mut::<HouseLights>(root).unwrap();
        lights.mask = 0;
        lights.shed_mode = SHED_RED;
    }
    let dob_base = items::find_kind(&world, PART_DOB_BASE).unwrap();
    assert!(items::pick_up(&mut world, player, dob_base));
    assert!(items::place_base(&mut world, player, dob_base, Vec3::new(0.0, 0.035, 0.0), 0.0));
    pick_and_fit(&mut world, player, PART_BIG_TUB_8, PART_DOB_BASE);

    let sky = SkyState::at(0.0, 0.0, 0.15);
    let (moon_az, moon_alt) = angles(sky.moon);
    let aim = Aim { az: moon_az, alt: moon_alt, view: VIEW_GRAB, ..Aim::default() };
    world.insert(player, aim);

    let a = LessonProgress::from_world_for_player(&world, player);
    let b = LessonProgress::from_world_for_player(&world, player);
    let direct = LessonProgress::from_world(&world, Some(aim), &sky);
    assert_eq!(a, b);
    assert_eq!(a, direct);
    assert!(a.dob_aimed_at_moon);
    assert_eq!(a.evaluate(LessonKind::FirstNightDob), direct.evaluate(LessonKind::FirstNightDob));
}

#[test]
fn edge_cases_closed_shed_patio_level_larkspur_aim_and_dso_log() {
    let (mut world, player) = make_world();
    let sky = SkyState::epoch();
    let root = world.only::<HouseLights>().unwrap();

    // Closing both shed doors drops white shed stray light from 0.25 to 0.04 (<= 0.12 -> Step 1 passes).
    {
        let mut lights = world.get_mut::<HouseLights>(root).unwrap();
        lights.mask = 0;
        lights.shed_mode = SHED_WHITE;
    }
    assert!(!evaluate(LessonKind::FirstNightDob, &world, None, &sky).steps[0].done);
    {
        let mut doors = world.get_mut::<HouseDoors>(root).unwrap();
        doors.set_door(DOOR_SHED_L, false);
        doors.set_door(DOOR_SHED_R, false);
        doors.tick(2.0);
        assert!(doors.shed_closed());
    }
    assert!(evaluate(LessonKind::FirstNightDob, &world, None, &sky).steps[0].done);

    // Placing the steel tripod on the flat stone patio satisfies Step 1 (outdoors + level) immediately.
    let tripod = items::find_kind(&world, PART_TRIPOD).unwrap();
    assert!(items::pick_up(&mut world, player, tripod));
    assert!(items::place_base(&mut world, player, tripod, Vec3::new(0.0, 0.035, 0.0), 0.0));
    let eq_patio = evaluate(LessonKind::EquatorialLarkspur, &world, None, &sky);
    assert!(eq_patio.steps[0].done && !eq_patio.steps[1].done);
    assert_eq!(eq_patio.active_index, Some(1));

    // Aiming Larkspur 80 at the Moon must NOT falsely mark Big Tub 8 as aimed at the Moon.
    let dob_base = items::find_kind(&world, PART_DOB_BASE).unwrap();
    assert!(items::pick_up(&mut world, player, dob_base));
    assert!(items::place_base(&mut world, player, dob_base, Vec3::new(1.5, 0.035, 0.0), 0.0));
    pick_and_fit(&mut world, player, PART_BIG_TUB_8, PART_DOB_BASE);
    let (moon_az, moon_alt) = angles(sky.moon);
    let larkspur_aim =
        Aim { az: moon_az, alt: moon_alt, view: VIEW_GRAB, flags: AIM_LARKSPUR, ..Aim::default() };
    assert!(!evaluate(LessonKind::FirstNightDob, &world, Some(larkspur_aim), &sky).steps[5].done);

    // Logging a Deep-Sky cluster (M45 Pleiades) completes Lesson 2 Step 8 (non-Moon target).
    let (m45_idx, _) = guide::find_target("M45").expect("M45 in catalog");
    assert!(world.get_mut::<FieldTools>(root).unwrap().set_logged(m45_idx));
    assert!(evaluate(LessonKind::EquatorialLarkspur, &world, None, &sky).steps[7].done);
}
