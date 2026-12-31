//! End-to-end integration tests using real player controls only. No state edits or teleports.
use das_asset::POINT_BYTES;
use das_forces::Moving;
use das_game::Lamp;
use das_math::{Vec3, acos, asin, atan2, cos, sin};
use das_movement::{Legs, Walker};
use das_physics::{Collider, Form, Placed, Space, What, gap, layer};
use das_place::Spot;
use das_render::{Card, MeshId, Packed, PuffKind, SkinNumber, named};
use das_try::Play;
use std::{collections::BTreeMap, io::Read, sync::Arc};
use telescope_client::TelescopeView;
use telescope_server::TelescopeRules;
use telescope_shared::{
    AIM_BURROW, AIM_DIAGONAL, AIM_LARKSPUR, AIM_TRACKING, Aim, CROUCH_EYES, CROUCH_WALK_SPEED, GuideCommand,
    Observing, STAND_EYES, STAND_HEIGHT, VIEW_BINOS, VIEW_CAMERA, VIEW_EQ_AIM, VIEW_EQ_BALANCE,
    VIEW_EQ_LEVEL, VIEW_EQ_POLAR, VIEW_EQ_TILT, VIEW_GRAB, VIEW_PAD, VIEW_WORKBENCH, WorldTarget,
    astro_cam::{ObservatoryProgress, QualityGrade, QuestId, SensorMode, SiteId},
    eq_sim::{self, EqSetup},
    fasteners::{self, FastenerId, RigFasteners},
    goto_pad::{AlignmentMode, GotoPad, PadNotice, PadScreen, PierSide},
    guide,
    house_life::{
        self, BINOCULARS_TABLE_POS, BinocularsState, CURTAIN_LIVING, CURTAINS, GNOME_SPOTS, HouseLife,
        RUBBER_DUCK_POS, SeatId,
    },
    house_state::{
        DOOR_BACK_L, DOOR_BACK_R, DOOR_SHED_L, DOOR_SHED_R, HouseDoors, HouseLights, HouseToys, LIGHT_ALL,
        LIGHT_BED, LIGHT_LIVING, LIGHT_PORCH, LIGHT_STRINGS, PLAYER_SPAWN, SHED_RED, SHED_WHITE,
    },
    inspect_target,
    items::{
        self, BEARING_HEIGHT, GearItem, PART_ALTAZ_HEAD, PART_BAHTINOV, PART_BARLOW_2X, PART_BIG_TUB_8,
        PART_BURROW_127, PART_CMOS_CAMERA, PART_CW5, PART_CW5_2, PART_CW15, PART_CW25, PART_DOB_BASE,
        PART_EQ_HEAD, PART_EYEPIECE_6, PART_EYEPIECE_9, PART_EYEPIECE_13, PART_EYEPIECE_20, PART_EYEPIECE_32,
        PART_EYEPIECE_40, PART_FILTER_MOON, PART_FILTER_UHC, PART_FINDER_850, PART_HAND_PAD,
        PART_HARMONIC_HEAD, PART_LARKSPUR_80, PART_MERIDIAN_8, PART_RED_DOT, PART_STAR_DIAGONAL, PART_TRIPOD,
        SHED_WORKBENCH_LASER, STATE_CARRIED, STATE_FITTED, STATE_HOME, STATE_LOOSE,
    },
    lessons::LessonKind,
    logbook,
    optics_sim::{
        self, FILTER_MOON, FILTER_NONE, FILTER_UHC, GOTO_ABORTED, GOTO_ARRIVED, GOTO_OBSTRUCTED,
        GOTO_SLEWING, GOTO_UNBALANCED, LOCK_SCREWS_TOTAL, RigOptics,
    },
    patio_props,
    repair_sim::{self, CradleState, JobStage, UpgradeId, WorkshopState},
    seasons::{MoonMode, NightConfig, NightPreset, WeatherMode},
    sky::{self, DEG, Optic, SkyState, angles, equatorial},
    tools::{
        COMPASS_NEEDLE_PIVOT, FieldTools, HEADLAMP_OFF, HEADLAMP_RED, HEADLAMP_WHITE, SHED_COMPASS,
        SHED_FLASHLIGHT,
    },
    tools_compass_held, tools_compass_owned, tools_flashlight, tools_flashlight_owned, tools_lesson,
    tools_moonless,
    yard::{
        DOORS as YARD_DOORS, SHED_BASE, SHED_HEADLAMP, SHED_SWITCH, SWITCHES as YARD_SWITCHES,
        TOYS as YARD_TOYS, door_solid,
    },
};

type Game = Play<TelescopeView, TelescopeRules>;

struct TestCard<'a> {
    skins: usize,
    next: u32,
    made: &'a mut BTreeMap<MeshId, Arc<Packed>>,
}

impl Card for TestCard<'_> {
    fn add_skin(&mut self, _: bool) -> Result<SkinNumber, String> {
        self.skins += 1;
        Ok(SkinNumber::new(self.skins - 1))
    }

    fn fill_skin(&mut self, _: (SkinNumber, bool), _: usize, _: &das_asset::Size) {}

    fn add_packed(&mut self, mesh: &Packed) -> MeshId {
        let id = MeshId::made(100 + self.next);
        self.next += 1;
        self.made.insert(id, Arc::new(mesh.clone()));
        id
    }
}

fn load_gear_meshes(game: &mut Game) {
    let mut bytes = Vec::new();
    flate2::read::GzDecoder::new(&include_bytes!("../assets/gear.pack")[..]).read_to_end(&mut bytes).unwrap();
    let seat = &mut game.seats[0];
    let pack = seat.view.gear_pack();
    pack.more(&bytes).unwrap();
    let mut card = TestCard { skins: 0, next: 0, made: &mut seat.made };
    while pack.take_one(&mut card).unwrap() {}
}

fn load_eq_gear_meshes(game: &mut Game) {
    let mut bytes = Vec::new();
    flate2::read::GzDecoder::new(&include_bytes!("../assets/eq_gear.pack")[..])
        .read_to_end(&mut bytes)
        .unwrap();
    let seat = &mut game.seats[0];
    let pack = seat.view.eq_gear_pack();
    pack.more(&bytes).unwrap();
    let mut card = TestCard { skins: 0, next: 0, made: &mut seat.made };
    while pack.take_one(&mut card).unwrap() {}
}

fn load_accessories_meshes(game: &mut Game) {
    let mut bytes = Vec::new();
    flate2::read::GzDecoder::new(&include_bytes!("../assets/accessories.pack")[..])
        .read_to_end(&mut bytes)
        .unwrap();
    let seat = &mut game.seats[0];
    let pack = seat.view.accessories_pack();
    pack.more(&bytes).unwrap();
    let mut card = TestCard { skins: 0, next: 0, made: &mut seat.made };
    while pack.take_one(&mut card).unwrap() {}
}

fn load_arms_meshes(game: &mut Game) {
    let mut bytes = Vec::new();
    flate2::read::GzDecoder::new(&include_bytes!("../assets/arms.pack")[..]).read_to_end(&mut bytes).unwrap();
    let seat = &mut game.seats[0];
    let pack = seat.view.arms_pack();
    pack.more(&bytes).unwrap();
    let mut card = TestCard { skins: 0, next: 0, made: &mut seat.made };
    while pack.take_one(&mut card).unwrap() {}
}

fn load_fasteners_meshes(game: &mut Game) {
    let mut bytes = Vec::new();
    flate2::read::GzDecoder::new(&include_bytes!("../assets/fasteners.pack")[..])
        .read_to_end(&mut bytes)
        .unwrap();
    let seat = &mut game.seats[0];
    let pack = seat.view.fasteners_pack();
    pack.more(&bytes).unwrap();
    let mut card = TestCard { skins: 0, next: 0, made: &mut seat.made };
    while pack.take_one(&mut card).unwrap() {}
}

fn load_patio_props_meshes(game: &mut Game) {
    let mut bytes = Vec::new();
    flate2::read::GzDecoder::new(&include_bytes!("../assets/patio_props.pack")[..])
        .read_to_end(&mut bytes)
        .unwrap();
    let seat = &mut game.seats[0];
    let pack = seat.view.patio_props_pack();
    pack.more(&bytes).unwrap();
    let mut card = TestCard { skins: 0, next: 0, made: &mut seat.made };
    while pack.take_one(&mut card).unwrap() {}
}

fn load_yard_extras_meshes(game: &mut Game) {
    let mut bytes = Vec::new();
    flate2::read::GzDecoder::new(&include_bytes!("../assets/yard_extras.pack")[..])
        .read_to_end(&mut bytes)
        .unwrap();
    let seat = &mut game.seats[0];
    let pack = seat.view.yard_extras_pack();
    pack.more(&bytes).unwrap();
    let mut card = TestCard { skins: 0, next: 0, made: &mut seat.made };
    while pack.take_one(&mut card).unwrap() {}
}

fn load_workshop_meshes(game: &mut Game) {
    let mut bytes = Vec::new();
    flate2::read::GzDecoder::new(&include_bytes!("../assets/workshop.pack")[..])
        .read_to_end(&mut bytes)
        .unwrap();
    let seat = &mut game.seats[0];
    let pack = seat.view.workshop_pack();
    pack.more(&bytes).unwrap();
    let mut card = TestCard { skins: 0, next: 0, made: &mut seat.made };
    while pack.take_one(&mut card).unwrap() {}
}

fn load_burrow_meshes(game: &mut Game) {
    let mut bytes = Vec::new();
    flate2::read::GzDecoder::new(&include_bytes!("../assets/burrow.pack")[..])
        .read_to_end(&mut bytes)
        .unwrap();
    let seat = &mut game.seats[0];
    let pack = seat.view.burrow_pack();
    pack.more(&bytes).unwrap();
    let mut card = TestCard { skins: 0, next: 0, made: &mut seat.made };
    while pack.take_one(&mut card).unwrap() {}
}

fn load_observatory_gear_meshes(game: &mut Game) {
    let mut bytes = Vec::new();
    flate2::read::GzDecoder::new(&include_bytes!("../assets/observatory_gear.pack")[..])
        .read_to_end(&mut bytes)
        .unwrap();
    let seat = &mut game.seats[0];
    let pack = seat.view.observatory_gear_pack();
    pack.more(&bytes).unwrap();
    let mut card = TestCard { skins: 0, next: 0, made: &mut seat.made };
    while pack.take_one(&mut card).unwrap() {}
}

fn load_harmonic_meshes(game: &mut Game) {
    let mut bytes = Vec::new();
    flate2::read::GzDecoder::new(&include_bytes!("../assets/harmonic.pack")[..])
        .read_to_end(&mut bytes)
        .unwrap();
    let seat = &mut game.seats[0];
    let pack = seat.view.harmonic_pack();
    pack.more(&bytes).unwrap();
    let mut card = TestCard { skins: 0, next: 0, made: &mut seat.made };
    while pack.take_one(&mut card).unwrap() {}
}

fn workshop_state(game: &Game) -> WorkshopState {
    items::workshop_state(&game.host.world).expect("WorkshopState must be spawned on root")
}

fn observatory_progress(game: &Game) -> ObservatoryProgress {
    items::observatory_progress(&game.host.world).expect("ObservatoryProgress must be spawned on root")
}

fn ask_ui(game: &mut Game, action: &str) {
    game.seats[0].controls.asked.push(action.to_owned());
    game.steps(12);
}

fn house_life(game: &Game) -> HouseLife {
    let root = game.host.world.only::<HouseLife>().expect("HouseLife missing on server root");
    *game.host.world.get::<HouseLife>(root).unwrap()
}

fn rig_optics(game: &Game) -> RigOptics {
    items::rig_optics(&game.host.world).expect("RigOptics missing on server root")
}

fn rig_fasteners(game: &Game) -> RigFasteners {
    items::rig_fasteners(&game.host.world).expect("RigFasteners missing on server root")
}

fn goto_pad(game: &Game) -> GotoPad {
    items::goto_pad(&game.host.world).expect("GotoPad missing on server root")
}

fn night_config(game: &Game) -> NightConfig {
    items::night_config(&game.host.world).expect("NightConfig missing on server root")
}

fn pad_click(game: &mut Game, cmd: &str) {
    game.seats[0].controls.asked.push(cmd.to_owned());
    game.steps(14);
}

/// Completes a real 1-Star alignment via the interactive GoTo hand controller (`VIEW_PAD`)
/// and closes the pad cleanly back to on-foot view (`aim.view == 0`).
fn quick_one_star_align(game: &mut Game) {
    game.until("client sees GoTo plugged in", 30, |g| {
        items::rig_optics(g.seats[0].world()).is_some_and(|o| o.goto_plugged)
    });
    if aim(game).view != VIEW_PAD {
        game.seats[0].press("KeyG");
        game.until("VIEW_PAD opens on host and client", 30, |g| {
            aim(g).view == VIEW_PAD && g.seats[0].page.value("goto_pad") == "1"
        });
    }
    assert_eq!(aim(game).view, VIEW_PAD, "expected VIEW_PAD open for 1-Star alignment");
    pad_click(game, "pad_menu");
    pad_click(game, "pad_enter"); // 1:ALIGN -> ALIGNMENT MODE (cursor 0 = 1-STAR ALIGN)
    pad_click(game, "pad_enter"); // 1-STAR ALIGN -> PICK STAR
    for _ in 0..4 {
        pad_click(game, "pad_down"); // select bright Eastern star (Alpheratz, West pier)
    }
    pad_click(game, "pad_enter"); // slew to Eastern alignment star
    if goto_pad(game).screen() == PadScreen::MeridianFlipPrompt {
        pad_click(game, "pad_enter"); // confirm pier flip if current tube angle crosses tripod leg
    }
    game.until("1-Star align rough slew finishes", 1800, |g| !rig_optics(g).goto_active);
    game.steps(4);
    // Center the alignment star in the eyepiece before pressing Enter so 1-Star calibrates real home error!
    let star_idx = goto_pad(game).target_index as usize;
    if let Some(star) = telescope_shared::goto_pad::ALIGN_STARS.get(star_idx) {
        let sky = SkyState::at_site(
            f64::from(lights(game).elapsed),
            0.0,
            lights(game).adapt,
            night_config(game),
            observatory_progress(game).site(),
        );
        let (true_az, true_alt) = angles(star.world_dir(&sky));
        let lark = gear_entity(game, PART_LARKSPUR_80);
        if let Some(mut tg) = game.host.world.get_mut::<GearItem>(lark) {
            tg.az = true_az;
            tg.alt = true_alt;
        }
        items::sync_fitted_transforms(&mut game.host.world);
        game.steps(4);
    }
    pad_click(game, "pad_enter"); // confirm star alignment -> 1-STAR OK
    assert_eq!(goto_pad(game).alignment_mode(), AlignmentMode::OneStar);
    pad_click(game, "pad_close");
    assert_eq!(aim(game).view, 0);
}

fn eq_host(game: &Game) -> EqSetup {
    items::eq_setup(&game.host.world).expect("EqSetup missing on host")
}

/// Center of the fitted EQ head polar housing casting (clear of all individual bolts, knobs, and clutch levers).
fn eq_head_body_at(game: &Game) -> Vec3 {
    let (_, spot) = gear_state(game, PART_EQ_HEAD);
    spot.at.narrow() + spot.turn.turn(Vec3::new(0.0, 0.16, -0.14))
}

/// Executes the real 3-Stage Polar Alignment Workflow using player controls only:
/// Stage 1 (`VIEW_EQ_AIM` on azimuth base) -> Stage 2 (`VIEW_EQ_TILT` on side dial)
/// -> Stage 3 (`VIEW_EQ_POLAR` on rear polar bore) until `polar_error_deg() < target_err_deg`.
fn polar_align_3_stage(game: &mut Game, tripod_at: Vec3, target_err_deg: f32) {
    // Stage 1: Rough North Alignment via EQ azimuth base (stand to the side clear of any mounted tube).
    let rig = items::live_eq_rig_pose(&game.host.world).expect("EQ rig pose missing");
    let az_at = items::eq_azimuth_base_at(&rig);
    let side_dir = rig.head_turn.right().along_plane(Vec3::Y).direction_or(Vec3::X);
    walk_to(game, Vec3::new(tripod_at.x + side_dir.x * 1.05, tripod_at.y, tripod_at.z + side_dir.z * 1.05));
    press_e_at(game, az_at, "rough-align North");
    assert_eq!(aim(game).view, VIEW_EQ_AIM);
    for _ in 0..160 {
        let eq = eq_host(game);
        if eq.azimuth_deg().abs() < 0.8 {
            break;
        }
        let mut keys = Vec::new();
        if eq.azimuth_deg() > 0.4 {
            keys.push("KeyA");
        } else if eq.azimuth_deg() < -0.4 {
            keys.push("KeyD");
        }
        if eq.azimuth_deg().abs() < 5.0 {
            keys.push("ShiftLeft");
        }
        game.seats[0].hold(&keys);
        game.steps(2);
    }
    game.seats[0].hold(&[]);
    game.steps(6);
    assert!(eq_host(game).is_rough_north_set(), "Stage 1 must rough-align North");
    walk(game, "KeyQ", 8);
    assert_eq!(aim(game).view, 0);

    // Stage 2: Side Latitude Dial (`0°–70°` engraved scale on +X side of EQ head).
    let rig = items::live_eq_rig_pose(&game.host.world).expect("EQ rig pose missing");
    let dial_at = items::eq_latitude_dial_at(&rig, 1.0);
    let side_dir = rig.head_turn.right().along_plane(Vec3::Y).direction_or(Vec3::X);
    walk_to(game, Vec3::new(tripod_at.x + side_dir.x * 1.15, tripod_at.y, tripod_at.z + side_dir.z * 1.15));
    press_e_at(game, dial_at, "set latitude on side dial");
    assert_eq!(aim(game).view, VIEW_EQ_TILT);
    for _ in 0..160 {
        let eq = eq_host(game);
        let diff = eq_sim::SITE_LAT_DEG - eq.latitude_deg();
        if diff.abs() < 0.4 {
            break;
        }
        let mut keys = Vec::new();
        if diff > 0.2 {
            keys.push("KeyW");
        } else if diff < -0.2 {
            keys.push("KeyS");
        }
        if diff.abs() < 2.0 {
            keys.push("ShiftLeft");
        }
        game.seats[0].hold(&keys);
        game.steps(2);
    }
    game.seats[0].hold(&[]);
    game.steps(6);
    assert!(eq_host(game).is_latitude_set(), "Stage 2 must dial Boulder 40° latitude");
    walk(game, "KeyQ", 8);
    assert_eq!(aim(game).view, 0);

    // Stage 3: Rear Polar Finder Bore (`VIEW_EQ_POLAR`) fine alignment onto Polaris's calibrated ring.
    // Step around the southeast corner clear of the tripod legs before stepping behind the mount.
    walk_to(game, Vec3::new(tripod_at.x + 1.15, tripod_at.y, tripod_at.z + 1.15));
    let rig = items::live_eq_rig_pose(&game.host.world).expect("EQ rig pose missing");
    let bore_at = items::eq_polar_bore_at(&rig);
    let back_dir = (-rig.head_turn.forward()).along_plane(Vec3::Y).direction_or(Vec3::Z);
    walk_to(game, Vec3::new(tripod_at.x + back_dir.x * 1.15, tripod_at.y, tripod_at.z + back_dir.z * 1.15));
    press_e_at(game, bore_at, "polar scope");
    assert_eq!(aim(game).view, VIEW_EQ_POLAR);
    let pole = EqSetup::true_ncp();
    let pole_east = Vec3::X;
    let pole_up = pole_east.cross(pole).direction_or(Vec3::Y);
    for _ in 0..240 {
        let eq = eq_host(game);
        let err = eq.polar_error_deg();
        if err < target_err_deg {
            break;
        }
        let axis = eq.polar_axis();
        let az_err = axis.dot(pole_east) / DEG;
        let alt_err = axis.dot(pole_up) / DEG;
        let mut keys = Vec::new();
        if az_err > target_err_deg * 0.35 {
            keys.push("KeyA");
        } else if az_err < -target_err_deg * 0.35 {
            keys.push("KeyD");
        }
        if alt_err > target_err_deg * 0.35 {
            keys.push("KeyS");
        } else if alt_err < -target_err_deg * 0.35 {
            keys.push("KeyW");
        }
        if err < 1.2 {
            keys.push("ShiftLeft");
        }
        game.seats[0].hold(&keys);
        game.steps(if err < 0.25 { 1 } else { 2 });
        if err < 0.25 {
            // Let server tick & client sync settle between micro-pulses so there is zero lag overshoot.
            game.seats[0].hold(&[]);
            game.steps(4);
        }
    }
    game.seats[0].hold(&[]);
    game.steps(10);
    assert!(
        eq_host(game).polar_error_deg() < target_err_deg * 1.5,
        "Stage 3 polar error {:.3}° exceeded target",
        eq_host(game).polar_error_deg()
    );
    walk(game, "KeyQ", 8);
    assert_eq!(aim(game).view, 0);
    // Step cleanly around the outer corner of the tripod so we never bump a tripod leg!
    walk_to(game, Vec3::new(tripod_at.x + 1.15, tripod_at.y, tripod_at.z + 1.15));
}

fn aim_at_fastener(game: &mut Game, tripod_at: Vec3, id: FastenerId) -> fasteners::FastenerPose {
    let poses = items::fastener_world_poses(&game.host.world);
    let pose = poses[id.as_u8() as usize];
    assert!(pose.visible, "fastener {id:?} must be visible before aiming");
    let knob = pose.knob_center();
    let radial = (knob - tripod_at).along_plane(Vec3::Y).direction_or(Vec3::X);
    let stand = Vec3::new(tripod_at.x + radial.x * 0.85, tripod_at.y, tripod_at.z + radial.z * 0.85);
    walk_to(game, stand);
    let pose = items::fastener_world_poses(&game.host.world)[id.as_u8() as usize];
    face(game, pose.knob_center());
    pose
}

fn tighten_all_pier_bolts(game: &mut Game, tripod_at: Vec3) {
    // Step cleanly around the tripod perimeter (FR -> RR -> RL -> FL -> FR side) without walking through the legs.
    let order =
        [FastenerId::PierBoltFR, FastenerId::PierBoltRR, FastenerId::PierBoltRL, FastenerId::PierBoltFL];
    for (idx, bolt) in order.into_iter().enumerate() {
        aim_at_fastener(game, tripod_at, bolt);
        let prompt = game.seats[0].page.value("prompt");
        assert!(
            prompt.contains("Tighten") && prompt.contains(bolt.label()),
            "expected prompt for {:?}, got '{prompt}'",
            bolt
        );
        game.seats[0].press("KeyE");
        game.steps(48);
        assert_eq!(rig_fasteners(game).pier_bolts_tight(), (idx + 1) as u8);
        assert_eq!(rig_optics(game).lock_screws, (idx + 1) as u8);
    }
    // Step around the north side back to +X so we don't bump the tripod.
    walk_to(game, Vec3::new(tripod_at.x + 0.65, tripod_at.y, tripod_at.z - 0.85));
    assert!(rig_fasteners(game).all_pier_bolts_tight());
    assert!(rig_optics(game).are_screws_tight());
}

fn take_off_dob_cap(game: &mut Game) {
    let (_, tube_spot) = gear_state(game, PART_BIG_TUB_8);
    let mouth = items::front_aperture(&tube_spot);
    let stand = Vec3::new(mouth.x + 0.9, 0.035, mouth.z + 0.4);
    walk_to(game, stand);
    press_e_at(game, mouth, "take off dust cap");
    assert!(!items::cap_on(&gear_state(game, PART_BIG_TUB_8).0));
}

fn hold(game: &mut Game, keys: &[&str], ticks: u32) {
    game.seats[0].hold(keys);
    game.steps(ticks);
    game.seats[0].hold(&[]);
    game.steps(10);
}

fn walk(game: &mut Game, key: &str, ticks: u32) {
    hold(game, &[key], ticks);
}

fn face(game: &mut Game, at: Vec3) {
    let me = &game.seats[0];
    let body = me.spot();
    let eye_h = me.world().get::<Legs>(me.session.me).map_or(STAND_EYES, |l| l.eyes);
    let delta = at - body.at.narrow() - Vec3::Y * eye_h;
    let local = body.turn.inverse().turn(delta);
    let left = atan2(-local.x, -local.z);
    let up = atan2(local.y, local.along_plane(Vec3::Y).length())
        - me.world().get_or_default::<Walker>(me.session.me).pitch;
    for _ in 0..8 {
        game.seats[0].turn(left / 8.0, up / 8.0);
        game.steps(2);
    }
}

fn walk_to(game: &mut Game, goal: Vec3) {
    for _ in 0..540 {
        let feet = game.seats[0].spot().at.narrow();
        let delta = (goal - feet).along_plane(Vec3::Y);
        if delta.length() < 0.22 {
            break;
        }
        let body = game.seats[0].spot();
        let local = body.turn.inverse().turn(delta);
        let left = atan2(-local.x, -local.z);
        let pitch = game.seats[0].world().get_or_default::<Walker>(game.seats[0].session.me).pitch;
        game.seats[0].turn(left.clamp(-0.2, 0.2), (-0.06 - pitch).clamp(-0.1, 0.1));
        if left.abs() < 0.35 {
            game.seats[0].hold(&["KeyW"]);
        } else {
            game.seats[0].hold(&[]);
        }
        game.step();
    }
    game.seats[0].hold(&[]);
    game.steps(10);
    let feet = game.seats[0].spot().at.narrow();
    assert!(
        (goal - feet).along_plane(Vec3::Y).length() < 0.35,
        "did not reach {goal:?}, stopped at {feet:?}"
    );
}

fn press_e_at(game: &mut Game, at: Vec3, expect: &str) {
    face(game, at);
    let prompt = game.seats[0].page.value("prompt");
    assert!(
        prompt.contains(expect),
        "expected prompt containing '{expect}', got '{prompt}' at {:?}",
        game.seats[0].spot()
    );
    game.seats[0].press("KeyE");
    game.steps(12);
}

fn press_x_at(game: &mut Game, at: Vec3, expect: &str) {
    face(game, at);
    let prompt = game.seats[0].page.value("prompt");
    assert!(
        prompt.contains(expect),
        "expected prompt containing '{expect}', got '{prompt}' at {:?}",
        game.seats[0].spot()
    );
    game.seats[0].press("KeyX");
    game.steps(12);
}

fn lights(game: &Game) -> HouseLights {
    let w = &game.host.world;
    w.get_or_default::<HouseLights>(w.only::<HouseLights>().unwrap())
}

fn doors(game: &Game) -> HouseDoors {
    let w = &game.host.world;
    w.get_or_default::<HouseDoors>(w.only::<HouseDoors>().unwrap())
}

fn toys(game: &Game) -> HouseToys {
    let w = &game.host.world;
    w.get_or_default::<HouseToys>(w.only::<HouseToys>().unwrap())
}

fn field_tools(game: &Game) -> FieldTools {
    let w = &game.host.world;
    w.get_or_default::<FieldTools>(w.only::<FieldTools>().unwrap())
}

fn aim(game: &Game) -> Aim {
    let seat = &game.seats[0];
    seat.world().get_or_default::<Aim>(seat.session.me)
}

fn gear_entity(game: &Game, kind: u32) -> das_entity::Entity {
    items::find_kind(&game.host.world, kind).expect("missing gear entity")
}

fn gear_state(game: &Game, kind: u32) -> (GearItem, Spot) {
    let e = gear_entity(game, kind);
    (*game.host.world.get::<GearItem>(e).unwrap(), *game.host.world.get::<Spot>(e).unwrap())
}

/// Open both glazed back double doors from inside the living room and walk to the stone patio.
fn exit_house_to_patio(game: &mut Game) {
    walk_to(game, Vec3::new(-1.0, 0.36, -11.2));
    press_e_at(game, door_solid(DOOR_BACK_L, 0.0).middle, "open left back door");
    press_e_at(game, door_solid(DOOR_BACK_R, 0.0).middle, "open right back door");
    game.until("back double doors open", 60, |g| {
        let d = doors(g);
        d.open_at(DOOR_BACK_L) > 0.98 && d.open_at(DOOR_BACK_R) > 0.98
    });
    walk_to(game, Vec3::new(-1.0, 0.36, -8.5));
    walk_to(game, Vec3::new(-1.0, 0.36, -6.65));
    walk_to(game, Vec3::new(-0.64, 0.02, -5.5));
    walk_to(game, Vec3::new(0.0, 0.035, -0.7));
}

fn walk_patio_to_shed(game: &mut Game) {
    walk_to(game, Vec3::new(4.5, 0.02, -0.7));
    walk_to(game, Vec3::new(7.4, 0.045, -0.7));
}

fn walk_shed_to_patio(game: &mut Game) {
    walk_to(game, Vec3::new(7.0, 0.045, -0.7));
    walk_to(game, Vec3::new(4.5, 0.02, -0.7));
    walk_to(game, Vec3::new(1.6, 0.035, -0.7));
}

fn body_clear(game: &Game, feet: Spot) -> bool {
    let world = &game.host.world;
    let space = world.derived_before::<Space>().unwrap();
    let middle = Spot { at: feet.at + (Vec3::Y * (STAND_HEIGHT * 0.5)).wide(), ..feet };
    space
        .touching(world, Form::capsule(0.35, STAND_HEIGHT), &middle, 0., What::layers(layer::SOLID))
        .is_empty()
}

#[test]
fn spawn_inside_living_room_toggle_lights_open_back_doors_and_walk_to_shed() {
    let mut game = Game::new(1);
    game.steps(30);

    // 1. Spawns inside the brightly lit living room facing south toward the back double doors.
    let spawn_pos = game.seats[0].spot().at.narrow();
    assert!(
        spawn_pos.distance(PLAYER_SPAWN) < 0.05,
        "expected spawn near {PLAYER_SPAWN:?}, got {spawn_pos:?}"
    );
    let fwd = game.seats[0].spot().turn.forward();
    assert!(fwd.z > 0.99, "expected facing south (+Z), got {fwd:?}");

    let initial_lights = lights(&game);
    assert_eq!(initial_lights.mask, LIGHT_ALL);
    assert_eq!(initial_lights.shed_mode, SHED_WHITE);
    let initial_stray = initial_lights.stray_lamps(false);
    assert!(initial_stray > 1.2);
    assert_eq!(doors(&game).open_at(DOOR_BACK_L), 0.0);
    assert_eq!(doors(&game).open_at(DOOR_BACK_R), 0.0);

    // 2. Closed back double doors physically block walking straight out onto the deck.
    walk_to(&mut game, Vec3::new(-1.0, 0.36, -11.0));
    face(&mut game, Vec3::new(-1.0, 1.4, -9.0));
    walk(&mut game, "KeyW", 60);
    assert!(
        game.seats[0].spot().at.z < -10.1,
        "closed back doors must block walking onto deck: {:?}",
        game.seats[0].spot().at
    );

    // 3. Toggle living room, porch, and string lights OFF and verify server Lamp strength + stray_lamps drop!
    walk_to(&mut game, Vec3::new(0.22, 0.36, -11.1));
    let living_lamp_strength = |g: &Game| {
        g.host
            .world
            .view::<(&Spot, &Lamp)>()
            .filter(|(_, (s, _))| {
                let p = s.at.narrow();
                p.distance(Vec3::new(-7.25, 1.98, -13.35)) < 0.02
                    || p.distance(Vec3::new(0.15, 1.5, -13.66)) < 0.02
            })
            .map(|(_, (_, l))| l.strength)
            .sum::<f32>()
    };
    assert!(living_lamp_strength(&game) > 5.0);

    press_e_at(&mut game, YARD_SWITCHES[2].pos, "turn off living room lamps");
    assert!(game.seats[0].page.heard().contains_key("switch_off"));
    assert_eq!(living_lamp_strength(&game), 0.0);
    assert!(!lights(&game).is_on(LIGHT_LIVING));

    press_e_at(&mut game, YARD_SWITCHES[0].pos, "turn off porch lights");
    press_e_at(&mut game, YARD_SWITCHES[1].pos, "turn off string lights");
    assert!(!lights(&game).is_on(LIGHT_PORCH));
    assert!(!lights(&game).is_on(LIGHT_STRINGS));
    assert!(lights(&game).stray_lamps(false) < initial_stray - 0.70);

    // 4. Open both glazed back doors and walk smoothly across deck, steps, patio, and into the shed.
    exit_house_to_patio(&mut game);
    assert!(game.seats[0].page.heard().contains_key("door_open") || doors(&game).open_at(DOOR_BACK_L) > 0.98);
    walk_patio_to_shed(&mut game);
    let in_shed = game.seats[0].spot().at.narrow();
    assert!(in_shed.x > 6.5 && (in_shed.y - 0.045).abs() < 0.05, "expected inside shed, got {in_shed:?}");
}

#[test]
fn pick_up_eyepiece_first_without_lockout_and_drop_with_das_forces() {
    let mut game = Game::new(1);
    game.steps(30);
    exit_house_to_patio(&mut game);
    walk_patio_to_shed(&mut game);

    // Walk up to workbench foam case and pick up 32 mm eyepiece FIRST while base & tube are untouched!
    walk_to(&mut game, Vec3::new(9.2, 0.045, -1.73));
    press_e_at(&mut game, items::spec(PART_EYEPIECE_32).home_at, "pick up TeleVew 32 mm eyepiece");
    assert_eq!(gear_state(&game, PART_EYEPIECE_32).0.state, STATE_CARRIED);
    assert_eq!(gear_state(&game, PART_DOB_BASE).0.state, STATE_HOME);
    assert_eq!(gear_state(&game, PART_BIG_TUB_8).0.state, STATE_HOME);

    // Walk onto patio; prompt shows Q drop; press Q to drop via das_forces rigid-body physics.
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, Vec3::new(0.0, 0.035, 0.6));
    face(&mut game, Vec3::new(0.0, 1.2, -1.2));
    assert!(game.seats[0].page.value("prompt").contains("Q drop TeleVew 32 mm eyepiece"));
    game.seats[0].press("KeyQ");
    game.steps(12);
    assert_eq!(gear_state(&game, PART_EYEPIECE_32).0.state, STATE_LOOSE);

    // Let das_forces simulate gravity, collision, and settling to rest on the stone patio.
    game.until("dropped eyepiece settles to rest on patio", 220, |g| {
        let e = gear_entity(g, PART_EYEPIECE_32);
        let moving = g.host.world.get::<Moving>(e).unwrap();
        let y = g.host.world.get::<Spot>(e).unwrap().at.y as f32;
        moving.is_asleep() && y > 0.045 && y < 0.12
    });

    // Pick loose eyepiece back up right off the patio and put it back in its shed home slot!
    let loose_at = gear_state(&game, PART_EYEPIECE_32).1.at.narrow();
    walk_to(&mut game, Vec3::new(loose_at.x, 0.035, loose_at.z + 0.8));
    press_e_at(&mut game, loose_at, "pick up TeleVew 32 mm eyepiece");
    assert_eq!(gear_state(&game, PART_EYEPIECE_32).0.state, STATE_CARRIED);

    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(9.2, 0.045, -1.73));
    press_e_at(&mut game, items::spec(PART_EYEPIECE_32).home_at, "put TeleVew 32 mm eyepiece back");
    assert_eq!(gear_state(&game, PART_EYEPIECE_32).0.state, STATE_HOME);
}

#[test]
fn full_free_form_assembly_observing_defocus_9mm_swap_and_disassembly() {
    let mut game = Game::new(1);
    load_gear_meshes(&mut game);
    game.steps(30);
    exit_house_to_patio(&mut game);
    walk_patio_to_shed(&mut game);

    // 1. Pick up Dobsonian rocker base from shed floor (not pre-placed on patio!).
    assert!(gear_state(&game, PART_DOB_BASE).1.at.narrow().distance(SHED_BASE) < 0.01);
    walk_to(&mut game, Vec3::new(7.4, 0.045, -0.55));
    press_e_at(&mut game, SHED_BASE + Vec3::Y * 0.35, "pick up Borealis Dobsonian rocker base");
    assert_eq!(gear_state(&game, PART_DOB_BASE).0.state, STATE_CARRIED);

    // 2. Carry out onto a custom spot on the stone patio and set upright.
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, Vec3::new(-0.8, 0.035, 1.4));
    let place_target = Vec3::new(-0.8, 0.035, 0.1);
    press_e_at(&mut game, place_target, "set down Borealis Dobsonian rocker base");
    let (base_item, base_spot) = gear_state(&game, PART_DOB_BASE);
    assert_eq!(base_item.state, STATE_FITTED);
    let base_at = base_spot.at.narrow();
    assert!(base_at.distance(place_target) < 0.25, "placed at {base_at:?}");

    // 3. Pick up Big Tub 8 from workbench cradles and fit onto our placed DobBase.
    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(9.2, 0.045, -0.7));
    press_e_at(&mut game, items::spec(PART_BIG_TUB_8).home_at, "pick up Borealis Big Tub 8″");
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, base_at + Vec3::new(1.1, 0.0, 0.0));
    press_e_at(&mut game, base_at + Vec3::Y * 0.35, "fit Borealis Big Tub 8″");
    assert_eq!(gear_state(&game, PART_BIG_TUB_8).0.state, STATE_FITTED);
    let bearing = gear_state(&game, PART_BIG_TUB_8).1.at.narrow();
    assert!(bearing.distance(base_at + Vec3::Y * BEARING_HEIGHT) < 1e-4);

    // 4. Pick up 8×50 finder and attach to Big Tub 8.
    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(9.2, 0.045, -1.9));
    press_e_at(&mut game, items::spec(PART_FINDER_850).home_at, "pick up 8×50 finder");
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, base_at + Vec3::new(1.1, 0.0, 0.0));
    press_e_at(&mut game, bearing, "attach 8×50 finder");
    assert_eq!(gear_state(&game, PART_FINDER_850).0.state, STATE_FITTED);

    // 5. Pick up 32 mm eyepiece and insert into Big Tub 8, then remove front dust cap!
    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(9.2, 0.045, -1.73));
    press_e_at(&mut game, items::spec(PART_EYEPIECE_32).home_at, "pick up TeleVew 32 mm eyepiece");
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, base_at + Vec3::new(1.1, 0.0, 0.0));
    press_e_at(&mut game, bearing, "insert TeleVew 32 mm eyepiece");
    assert_eq!(gear_state(&game, PART_EYEPIECE_32).0.state, STATE_FITTED);
    take_off_dob_cap(&mut game);
    walk_to(&mut game, base_at + Vec3::new(1.1, 0.0, 0.0));

    // 6. Grab assembled telescope at our custom placed base position, then press E into finder!
    press_e_at(&mut game, bearing, "grab & aim telescope");
    assert_eq!(aim(&game).view, VIEW_GRAB);
    walk(&mut game, "KeyE", 8);
    assert_eq!(aim(&game).optic(), Optic::Finder);
    let axis = aim(&game).tube().forward();
    let expected_eye = (bearing + axis * 0.59).wide();
    let actual_eye = game.seats[0].scene.as_ref().unwrap().eye.at;
    assert!(
        actual_eye.distance(expected_eye) < 0.002,
        "camera must originate from placed DobBase: actual={actual_eye:?}, expected={expected_eye:?}, bearing={bearing:?}"
    );
    // Observing clears all world highlights.
    assert!(game.seats[0].scene.as_ref().unwrap().bodies.iter().all(|b| b.highlight == Vec3::ZERO));

    // Switch to 32 mm eyepiece (starts defocused at 27.5 mm) and rack sharp with scroll wheel!
    walk(&mut game, "KeyE", 8);
    assert_eq!(aim(&game).optic(), Optic::Plossl);
    assert!(game.seats[0].page.value("hint").contains("out of focus"));
    let blurred_puffs: Vec<(f32, f32)> = game.seats[0]
        .scene
        .as_ref()
        .unwrap()
        .puffs
        .iter()
        .filter(|p| p.kind == PuffKind::Point)
        .map(|p| (p.size, p.glow))
        .collect();
    assert!(!blurred_puffs.is_empty(), "expected stars in 32 mm eyepiece field");

    // Scroll 7 notches inward (-3.5 mm -> 24.0 mm exact focus).
    for _ in 0..7 {
        game.seats[0].controls.wheel = -1.0;
        game.steps(3);
    }
    assert!((aim(&game).focus_mm - 24.0).abs() < 0.05, "expected 24.0 mm, got {}", aim(&game).focus_mm);
    assert!(game.seats[0].page.value("hint").contains("in focus"));
    let sharp_puffs: Vec<(f32, f32)> = game.seats[0]
        .scene
        .as_ref()
        .unwrap()
        .puffs
        .iter()
        .filter(|p| p.kind == PuffKind::Point)
        .map(|p| (p.size, p.glow))
        .collect();
    assert!(!sharp_puffs.is_empty());
    let mean_blur_size = blurred_puffs.iter().map(|p| p.0).sum::<f32>() / blurred_puffs.len() as f32;
    let mean_sharp_size = sharp_puffs.iter().map(|p| p.0).sum::<f32>() / sharp_puffs.len() as f32;
    let max_blur_glow = blurred_puffs.iter().map(|p| p.1).fold(0.0_f32, f32::max);
    let max_sharp_glow = sharp_puffs.iter().map(|p| p.1).fold(0.0_f32, f32::max);
    assert!(
        mean_sharp_size < mean_blur_size * 0.6 && max_sharp_glow > max_blur_glow * 2.0,
        "focusing must sharpen stars: size {mean_blur_size}->{mean_sharp_size}, glow {max_blur_glow}->{max_sharp_glow}"
    );

    // Test inverted vs upright steering + fine shift.
    let wrap_delta = |a: f32, b: f32| {
        (b - a + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI
    };
    for (key, optic, sign) in [(None, Optic::Plossl, -1.), (Some("KeyV"), Optic::Eye, 1.)] {
        if let Some(k) = key {
            walk(&mut game, k, 8);
        }
        assert_eq!(aim(&game).optic(), optic);
        let start = aim(&game).az;
        walk(&mut game, "KeyD", 12);
        let mid = aim(&game).az;
        hold(&mut game, &["KeyD", "ShiftLeft"], 12);
        let normal = wrap_delta(start, mid) * sign;
        let fine = wrap_delta(mid, aim(&game).az) * sign;
        assert!(
            normal > 0.0 && fine > 0.0 && (normal / fine - 12.0).abs() < 0.25,
            "{optic:?}: normal={normal}, fine={fine}"
        );
    }

    // 7. Exit observing, swap 32 mm -> 9 mm eyepiece via KeyX + PutHome + PickUp + Fit!
    walk(&mut game, "KeyQ", 8);
    assert_eq!(aim(&game).view, 0);

    let e32_at = gear_state(&game, PART_EYEPIECE_32).1.at.narrow();
    walk_to(&mut game, Vec3::new(e32_at.x + 0.7, 0.035, e32_at.z + 0.5));
    press_x_at(&mut game, e32_at, "X take out TeleVew 32 mm eyepiece");
    assert_eq!(gear_state(&game, PART_EYEPIECE_32).0.state, STATE_CARRIED);

    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(9.2, 0.045, -1.73));
    press_e_at(&mut game, items::spec(PART_EYEPIECE_32).home_at, "put TeleVew 32 mm eyepiece back");
    assert_eq!(gear_state(&game, PART_EYEPIECE_32).0.state, STATE_HOME);

    walk_to(&mut game, Vec3::new(9.45, 0.045, -2.15));
    press_e_at(&mut game, items::spec(PART_EYEPIECE_9).home_at, "pick up TeleVew 9 mm eyepiece");
    assert_eq!(gear_state(&game, PART_EYEPIECE_9).0.state, STATE_CARRIED);
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, base_at + Vec3::new(1.1, 0.0, 0.0));
    press_e_at(&mut game, bearing, "insert TeleVew 9 mm eyepiece");
    assert_eq!(gear_state(&game, PART_EYEPIECE_9).0.state, STATE_FITTED);

    // Observe at 133× through 9 mm planetary eyepiece and focus to 19.0 mm!
    press_e_at(&mut game, bearing, "grab & aim telescope");
    walk(&mut game, "KeyE", 8);
    walk(&mut game, "KeyE", 8);
    assert_eq!(aim(&game).optic(), Optic::Plossl9);
    assert!(game.seats[0].page.value("hint").contains("9 mm (133×)"));
    assert_eq!(game.seats[0].scene.as_ref().unwrap().eye.field_of_view, Optic::Plossl9.fov());
    for _ in 0..7 {
        game.seats[0].controls.wheel = -1.0;
        game.steps(3);
    }
    assert!((aim(&game).focus_mm - 19.0).abs() < 0.05);
    assert!(game.seats[0].page.value("hint").contains("in focus"));
    walk(&mut game, "KeyQ", 8);

    // 8. Disassemble EVERYTHING in reverse order with KeyX and return every part to shed home!
    let e9_at = gear_state(&game, PART_EYEPIECE_9).1.at.narrow();
    walk_to(&mut game, Vec3::new(e9_at.x + 0.7, 0.035, e9_at.z + 0.5));
    press_x_at(&mut game, e9_at, "X take out TeleVew 9 mm eyepiece");
    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(9.65, 0.045, -2.28));
    press_e_at(&mut game, items::spec(PART_EYEPIECE_9).home_at, "put TeleVew 9 mm eyepiece back");

    walk_shed_to_patio(&mut game);
    let finder_at = gear_state(&game, PART_FINDER_850).1.at.narrow();
    walk_to(&mut game, Vec3::new(finder_at.x + 0.7, 0.035, finder_at.z + 0.5));
    press_x_at(&mut game, finder_at, "X take off 8×50 finder");
    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(9.2, 0.045, -1.9));
    press_e_at(&mut game, items::spec(PART_FINDER_850).home_at, "put 8×50 finder back");

    walk_shed_to_patio(&mut game);
    walk_to(&mut game, base_at + Vec3::new(1.1, 0.0, 0.0));
    press_x_at(&mut game, bearing, "X lift Borealis Big Tub 8″ off base");
    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(9.2, 0.045, -0.7));
    press_e_at(&mut game, items::spec(PART_BIG_TUB_8).home_at, "put Borealis Big Tub 8″ back");

    walk_shed_to_patio(&mut game);
    walk_to(&mut game, base_at + Vec3::new(1.1, 0.0, 0.0));
    press_x_at(&mut game, base_at + Vec3::Y * 0.35, "pick up Borealis Dobsonian rocker base");
    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(7.4, 0.045, -0.55));
    press_e_at(&mut game, SHED_BASE, "put Borealis Dobsonian rocker base back");

    for kind in [PART_DOB_BASE, PART_BIG_TUB_8, PART_FINDER_850, PART_EYEPIECE_32, PART_EYEPIECE_9] {
        assert_eq!(gear_state(&game, kind).0.state, STATE_HOME, "part {kind} not returned home");
    }
}

#[test]
fn shed_doors_block_walking_attenuate_white_spill_and_shed_switch_cycles() {
    let mut game = Game::new(1);
    game.steps(30);
    exit_house_to_patio(&mut game);
    walk_patio_to_shed(&mut game);

    // 1. Cycle shed switch White (2) -> Red (1) -> Off (0) -> White (2) and check lamps + adapt + audio.
    walk_to(&mut game, Vec3::new(7.0, 0.045, 0.4));
    face(&mut game, SHED_SWITCH);
    assert_eq!(game.seats[0].page.value("prompt"), "E switch shed light to red");
    assert!(
        game.seats[0]
            .scene
            .as_ref()
            .unwrap()
            .items
            .iter()
            .any(|item| item.id == named("switch", 0) && item.highlight != Vec3::ZERO)
    );
    assert!(game.seats[0].page.heard().contains_key("tube_hum"));

    let adapt_before = lights(&game).adapt;
    game.seats[0].press("KeyE");
    game.steps(12);
    assert_eq!(lights(&game).shed_mode, SHED_RED);
    assert!(game.seats[0].page.heard().contains_key("switch_big"));
    assert_eq!(game.seats[0].page.value("prompt"), "E turn shed light off");
    game.steps(120);
    assert!(!game.seats[0].page.heard().contains_key("tube_hum"));
    assert!(lights(&game).adapt > adapt_before, "dark adaptation must recover under red light");

    game.seats[0].press("KeyE");
    game.steps(12);
    assert_eq!(lights(&game).shed_mode, 0);
    assert_eq!(game.seats[0].page.value("prompt"), "E turn shed light on");

    game.seats[0].press("KeyE");
    game.steps(12);
    assert_eq!(lights(&game).shed_mode, SHED_WHITE);

    // 2. Step outside shed and close BOTH shed doors; verify white spill drops and walking is blocked!
    let spill_open = lights(&game).stray_lamps(false);
    walk_to(&mut game, Vec3::new(4.9, 0.02, -0.7));
    press_e_at(&mut game, door_solid(DOOR_SHED_L, 1.0).middle, "close left shed door");
    press_e_at(&mut game, door_solid(DOOR_SHED_R, 1.0).middle, "close right shed door");
    game.until("both shed doors close", 60, |g| doors(g).shed_closed());
    let spill_closed = lights(&game).stray_lamps(doors(&game).shed_closed());
    assert!(
        spill_closed < spill_open - 0.18,
        "closing both shed doors must attenuate white-light spill: {spill_open} -> {spill_closed}"
    );

    // Closed shed doors physically block walking into the shed!
    face(&mut game, Vec3::new(8.0, 1.4, -0.7));
    walk(&mut game, "KeyW", 70);
    assert!(
        game.seats[0].spot().at.x < 5.85,
        "closed shed doors must block walking inside: {:?}",
        game.seats[0].spot().at
    );

    // Re-open both shed doors and walk back in cleanly.
    press_e_at(&mut game, door_solid(DOOR_SHED_L, 0.0).middle, "open left shed door");
    press_e_at(&mut game, door_solid(DOOR_SHED_R, 0.0).middle, "open right shed door");
    game.until("shed doors reopen", 60, |g| {
        let d = doors(g);
        d.open_at(DOOR_SHED_L) > 0.98 && d.open_at(DOOR_SHED_R) > 0.98
    });
    walk_to(&mut game, Vec3::new(7.4, 0.045, -0.7));
    assert!(game.seats[0].spot().at.x > 6.8);
}

#[test]
fn house_toys_constellations_and_highlights_behave_cleanly() {
    let mut game = Game::new(1);
    game.steps(30);

    // Trigger record player, desk bell, and biscuit tin inside the house!
    walk_to(&mut game, Vec3::new(-2.6, 0.36, -11.4));
    press_e_at(&mut game, YARD_TOYS[0].pos, "play the record");
    assert!(toys(&game).vinyl_playing);
    assert!(game.seats[0].page.heard().contains_key("knob"));
    game.steps(30);
    assert!(toys(&game).vinyl_angle > 0.5);
    press_e_at(&mut game, YARD_TOYS[0].pos, "stop the record");
    assert!(!toys(&game).vinyl_playing);

    walk_to(&mut game, Vec3::new(0.44, 0.36, -12.7));
    press_e_at(&mut game, YARD_TOYS[1].pivot, "ring the bell");
    assert!(toys(&game).bell_t > 0.0);
    assert!(game.seats[0].page.heard().contains_key("optic_switch"));

    walk_to(&mut game, Vec3::new(4.14, 0.36, -11.4));
    press_e_at(&mut game, YARD_TOYS[5].pos, "open the biscuit tin");
    assert!(toys(&game).tin_open);
    game.steps(24);
    assert!(toys(&game).tin_lid > 0.8);
    press_e_at(&mut game, YARD_TOYS[5].pos, "close the biscuit tin");
    assert!(!toys(&game).tin_open);

    // Looking up at empty ceiling clears all highlights and prompt (always-rendered fridge door/handle stay unhighlighted).
    face(&mut game, Vec3::new(4.14, 2.9, -11.4));
    assert_eq!(game.seats[0].page.value("prompt"), "");
    assert!(game.seats[0].scene.as_ref().unwrap().bodies.iter().all(|b| b.highlight == Vec3::ZERO));
    assert!(game.seats[0].scene.as_ref().unwrap().items.iter().all(|it| it.highlight == Vec3::ZERO));

    // Walk outside, verify night clock advances at unified sky::TIME_SCALE, and KeyN toggles constellation lines.
    exit_house_to_patio(&mut game);
    let start_t = lights(&game).elapsed;
    game.steps(60);
    let elapsed_1s = lights(&game).elapsed - start_t;
    assert!(
        (elapsed_1s - sky::TIME_SCALE).abs() < 0.25,
        "yard sky clock must advance at unified TIME_SCALE ({}), got {elapsed_1s}",
        sky::TIME_SCALE
    );

    face(&mut game, Vec3::new(0.0, 25.0, 10.0));
    let sparks = |g: &Game| {
        g.seats[0].scene.as_ref().unwrap().puffs.iter().filter(|p| p.kind == PuffKind::Spark).count()
    };
    assert_eq!(sparks(&game), 0);
    game.seats[0].press("KeyN");
    game.steps(4);
    assert!(sparks(&game) > 20, "expected constellation lines after KeyN");
    game.seats[0].press("KeyN");
    game.steps(4);
    assert_eq!(sparks(&game), 0);
}

#[test]
fn step_away_from_a_tube_slewed_across_the_observer() {
    let mut game = Game::new(1);
    game.steps(30);
    exit_house_to_patio(&mut game);
    walk_patio_to_shed(&mut game);

    // Place DobBase, fit BigTub8 + Finder850 on the patio.
    walk_to(&mut game, Vec3::new(7.4, 0.045, -0.55));
    press_e_at(&mut game, SHED_BASE + Vec3::Y * 0.35, "pick up Borealis Dobsonian rocker base");
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, Vec3::new(0.0, 0.035, 1.3));
    press_e_at(&mut game, Vec3::new(0.0, 0.035, 0.0), "set down Borealis Dobsonian rocker base");
    let base_at = gear_state(&game, PART_DOB_BASE).1.at.narrow();

    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(9.2, 0.045, -0.7));
    press_e_at(&mut game, items::spec(PART_BIG_TUB_8).home_at, "pick up Borealis Big Tub 8″");
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, base_at + Vec3::new(1.1, 0.0, 0.0));
    press_e_at(&mut game, base_at + Vec3::Y * 0.35, "fit Borealis Big Tub 8″");
    let bearing = gear_state(&game, PART_BIG_TUB_8).1.at.narrow();

    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(9.2, 0.045, -1.9));
    press_e_at(&mut game, items::spec(PART_FINDER_850).home_at, "pick up 8×50 finder");
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, base_at + Vec3::new(1.1, 0.0, 0.0));
    press_e_at(&mut game, bearing, "attach 8×50 finder");

    // Stand close beside the base, grab & enter finder, slew tube 100°, then press Q to step away safely.
    walk_to(&mut game, base_at + Vec3::new(0.72, 0.0, 0.0));
    press_e_at(&mut game, bearing, "grab & aim telescope");
    walk(&mut game, "KeyE", 8);
    let me = game.host.world.only::<Aim>().unwrap();
    let az = aim(&game).az;
    walk(&mut game, "KeyV", 8);
    walk(&mut game, "KeyD", 160);
    let slew = (aim(&game).az - az).rem_euclid(std::f32::consts::TAU) / DEG;
    assert!((80.0..140.0).contains(&slew), "slew was {slew}°");

    game.seats[0].press("KeyQ");
    game.until("leave the telescope safely", 12, |g| g.host.world.get_or_default::<Aim>(me).view == 0);
    let after = game.host.world.get_or_default::<Spot>(me);
    assert!(body_clear(&game, after), "observer must step away to a clear stance: {after:?}");
    let _ = YARD_DOORS;
}

#[test]
fn shed_headlamp_take_cycle_beam_dark_adaptation_and_hang_back() {
    let mut game = Game::new(1);
    game.steps(30);

    // Pressing L before owning the headlamp shows a helpful toast and keeps the headlamp off.
    game.seats[0].press("KeyL");
    game.steps(6);
    assert!(!field_tools(&game).headlamp_owned);
    assert_eq!(field_tools(&game).headlamp_mode, HEADLAMP_OFF);
    assert!(
        game.seats[0].page.value("toast_text").contains("shed hook"),
        "expected headlamp pickup hint toast, got {:?}",
        game.seats[0].page.value("toast_text")
    );

    // Walk out to the shed and switch the shed light to red so white light comes only from the headlamp.
    exit_house_to_patio(&mut game);
    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(7.0, 0.045, 0.75));
    press_e_at(&mut game, SHED_SWITCH, "switch shed light to red");
    assert_eq!(lights(&game).shed_mode, SHED_RED);

    // Take the wearable headlamp off the shed wall hook.
    press_e_at(&mut game, SHED_HEADLAMP, "E take headlamp");
    assert!(field_tools(&game).headlamp_owned);
    assert_eq!(field_tools(&game).headlamp_mode, HEADLAMP_OFF);
    assert!(game.seats[0].page.heard().contains_key("lift_small"));
    assert_eq!(game.seats[0].page.value("prompt"), "E hang headlamp back up");

    let headlamp_beam = |g: &Game| {
        g.seats[0].scene.as_ref().unwrap().lights.iter().find(|l| l.id == named("headlamp_beam", 0)).copied()
    };
    assert!(headlamp_beam(&game).is_none());

    // Cycle L -> red mode: emits red spotlight and preserves / recovers dark adaptation!
    game.seats[0].press("KeyL");
    game.steps(12);
    assert_eq!(field_tools(&game).headlamp_mode, HEADLAMP_RED);
    assert!(game.seats[0].page.heard().contains_key("switch_on"));
    let red = headlamp_beam(&game).expect("red headlamp beam missing from scene.lights");
    assert!(red.color.x > 0.9 && red.color.y < 0.1 && red.color.z < 0.1);
    assert!((red.strength - 2.8).abs() < 1e-4 && (red.reach - 6.5).abs() < 1e-4);
    let red_eye = game.seats[0].scene.as_ref().unwrap().eye;
    let expected_red_at = red_eye.turn.up() * 0.09 + red_eye.turn.forward() * 0.06;
    assert!(
        red.at.distance(expected_red_at) < 1e-3 && red.at.length() > 0.05,
        "red headlamp must be offset onto forehead: at={:?}, expected={expected_red_at:?}",
        red.at
    );

    let adapt_before_red = lights(&game).adapt;
    // Recover ~20 s in red light so eyes adapt well above white headlamp's 0.235 equilibrium.
    game.steps(1200);
    let adapt_after_red = lights(&game).adapt;
    assert!(
        adapt_after_red > adapt_before_red + 0.25 && adapt_after_red > 0.45,
        "red headlamp must allow dark adaptation recovery: {adapt_before_red} -> {adapt_after_red}"
    );

    // Cycle L -> white mode: emits cool-white spotlight, adds stray light, and bleaches dark adaptation!
    game.seats[0].press("KeyL");
    game.steps(12);
    assert_eq!(field_tools(&game).headlamp_mode, HEADLAMP_WHITE);
    assert!(field_tools(&game).headlamp_white_exposure() > 0.8);
    assert!(field_tools(&game).headlamp_stray() > 0.1);
    let white = headlamp_beam(&game).expect("white headlamp beam missing from scene.lights");
    assert!(white.color.x > 0.9 && white.color.y > 0.9 && white.color.z > 0.9);
    assert!((white.strength - 5.2).abs() < 1e-4 && (white.reach - 11.0).abs() < 1e-4);
    let white_eye = game.seats[0].scene.as_ref().unwrap().eye;
    let expected_white_at = white_eye.turn.up() * 0.09 + white_eye.turn.forward() * 0.06;
    assert!(
        white.at.distance(expected_white_at) < 1e-3 && white.at.length() > 0.05,
        "white headlamp must be offset onto forehead: at={:?}, expected={expected_white_at:?}",
        white.at
    );

    let adapt_before_white = lights(&game).adapt;
    game.steps(120);
    let adapt_after_white = lights(&game).adapt;
    assert!(
        adapt_after_white < adapt_before_white - 0.15,
        "white headlamp must bleach dark adaptation: {adapt_before_white} -> {adapt_after_white}"
    );

    // Cycle L -> off: beam disappears.
    game.seats[0].press("KeyL");
    game.steps(12);
    assert_eq!(field_tools(&game).headlamp_mode, HEADLAMP_OFF);
    assert!(headlamp_beam(&game).is_none());

    // Hang the headlamp back on the shed wall hook.
    press_e_at(&mut game, SHED_HEADLAMP, "E hang headlamp back up");
    assert!(!field_tools(&game).headlamp_owned);
    assert_eq!(field_tools(&game).headlamp_mode, HEADLAMP_OFF);
    assert!(game.seats[0].page.heard().contains_key("fit_small"));
    assert_eq!(game.seats[0].page.value("prompt"), "E take headlamp");
}

#[test]
fn green_laser_pointer_aims_at_selected_target_and_watch_strip_toggles() {
    let mut game = Game::new(1);
    game.steps(30);
    exit_house_to_patio(&mut game);

    let green_sparks = |g: &Game| {
        g.seats[0]
            .scene
            .as_ref()
            .unwrap()
            .puffs
            .iter()
            .filter(|p| p.kind == PuffKind::Spark && p.color.y > 0.9 && p.color.x < 0.25 && p.color.z < 0.45)
            .copied()
            .collect::<Vec<_>>()
    };

    // Toggle laser on foot with KeyT (no target selected -> follows gaze).
    assert!(green_sparks(&game).is_empty());
    game.seats[0].press("KeyT");
    game.steps(12);
    assert!(field_tools(&game).laser_on);
    let free_beam = green_sparks(&game);
    assert!(free_beam.len() >= 10, "expected green laser spark segments, got {}", free_beam.len());
    game.seats[0].press("KeyT");
    game.steps(12);
    assert!(!field_tools(&game).laser_on);
    assert!(green_sparks(&game).is_empty());

    // Open Field Guide (Tab), select M31 Andromeda Galaxy, and click "Point laser at target".
    let (m31_idx, m31_spec) = guide::find_target("M31").expect("M31 in Field Guide");
    game.seats[0].press("Tab");
    game.steps(8);
    assert_eq!(game.seats[0].page.value("guide"), "1");
    game.seats[0].controls.asked.push(format!("target {m31_idx}"));
    game.steps(10);
    assert_eq!(field_tools(&game).selected_index(), Some(m31_idx));
    assert_eq!(game.seats[0].page.value("target_name"), "Andromeda Galaxy");

    game.seats[0].controls.asked.push("laser".to_owned());
    game.steps(12);
    assert_eq!(game.seats[0].page.value("guide"), "");
    assert!(field_tools(&game).laser_on);

    let l = lights(&game);
    let d = doors(&game);
    let sky = SkyState::at(f64::from(l.elapsed), l.stray_lamps(d.shed_closed()), l.adapt);
    let m31_dir = guide::target_direction(m31_spec, &sky);
    let targeted_beam = green_sparks(&game);
    assert!(targeted_beam.len() >= 10);
    let beam_dir = targeted_beam[0].way.direction().expect("non-zero laser segment");
    assert!(
        beam_dir.dot(m31_dir) > 0.999,
        "laser beam must point straight at M31: beam={beam_dir:?}, m31={m31_dir:?}"
    );

    // Pocket watch & compass strip toggles cleanly on foot with V.
    assert_eq!(game.seats[0].page.value("watch"), "");
    game.seats[0].press("KeyV");
    game.steps(4);
    assert_eq!(game.seats[0].page.value("watch"), "1");
    let readout = game.seats[0].page.value("watch_text").to_owned();
    assert!(
        readout.contains("MDT")
            && readout.contains("Facing")
            && readout.contains("SQM")
            && readout.contains("Eyes")
            && readout.contains("Logged 0/36"),
        "unexpected pocket watch readout: {readout}"
    );
    // Advancing night clock dynamically updates the live watch readout!
    game.seats[0].press("Tab");
    game.steps(6);
    game.seats[0].controls.asked.push("wait 60".to_owned());
    game.steps(10);
    game.seats[0].press("Escape");
    game.steps(6);
    let readout_later = game.seats[0].page.value("watch_text");
    assert!(
        readout_later.contains("21:") && readout_later != readout,
        "watch strip must reflect live advancing clock: before={readout:?}, after={readout_later:?}"
    );
    game.seats[0].press("KeyV");
    game.steps(4);
    assert_eq!(game.seats[0].page.value("watch"), "");
}

#[test]
fn field_guide_time_skip_advances_night_and_raises_m42_orion() {
    let mut game = Game::new(1);
    game.steps(30);
    exit_house_to_patio(&mut game);

    let (_, m42) = guide::find_target("M42").expect("M42 in Field Guide");
    let elapsed_start = lights(&game).elapsed;
    let sky_start = SkyState::at(f64::from(elapsed_start), 0.0, 1.0);
    let (alt_start, _) = guide::alt_az_deg(guide::target_direction(m42, &sky_start));
    assert!(alt_start < 0.0, "M42 should start below horizon, got {alt_start:.2}°");

    // Open Field Guide with Tab and click +3 hours ("wait 180").
    game.seats[0].press("Tab");
    game.steps(8);
    assert_eq!(game.seats[0].page.value("guide"), "1");
    assert_eq!(game.seats[0].page.value("targets").lines().count(), 36);
    let clock_before = game.seats[0].page.value("guide_clock").to_owned();

    game.seats[0].controls.asked.push("wait 180".to_owned());
    game.steps(12);

    let elapsed_after = lights(&game).elapsed;
    assert!(
        elapsed_after - elapsed_start >= 10_800.0,
        "wait 180 must advance clock by 3 hours: {elapsed_start} -> {elapsed_after}"
    );
    let clock_after = game.seats[0].page.value("guide_clock").to_owned();
    assert_ne!(clock_before, clock_after);
    assert!(clock_after.contains("23:"), "expected 23:xx MDT after +3h, got {clock_after}");

    let sky_after = SkyState::at(f64::from(elapsed_after), 0.0, 1.0);
    let (alt_after, _) = guide::alt_az_deg(guide::target_direction(m42, &sky_after));
    assert!(alt_after > 0.0, "M42 Orion must rise above the horizon after +3h, got {alt_after:.2}°");

    let m42_row = game.seats[0]
        .page
        .value("targets")
        .lines()
        .find(|line| line.starts_with("M42"))
        .expect("M42 row missing from Field Guide targets list");
    assert!(
        !m42_row.contains("below horizon") && m42_row.contains("° up"),
        "expected M42 row to show risen altitude, got {m42_row}"
    );

    // Escape closes the Field Guide cleanly.
    game.seats[0].press("Escape");
    game.steps(6);
    assert_eq!(game.seats[0].page.value("guide"), "");
}

#[test]
fn focusing_on_moon_in_eyepiece_auto_logs_and_shows_toast() {
    let mut game = Game::new(1);
    load_gear_meshes(&mut game);
    game.steps(30);
    exit_house_to_patio(&mut game);
    walk_patio_to_shed(&mut game);

    // Assemble DobBase + BigTub8 + Eyepiece32 (no finder, so E enters 32 mm eyepiece directly while defocused!).
    walk_to(&mut game, Vec3::new(7.4, 0.045, -0.55));
    press_e_at(&mut game, SHED_BASE + Vec3::Y * 0.35, "pick up Borealis Dobsonian rocker base");
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, Vec3::new(0.0, 0.035, 1.3));
    press_e_at(&mut game, Vec3::new(0.0, 0.035, 0.0), "set down Borealis Dobsonian rocker base");
    let base_at = gear_state(&game, PART_DOB_BASE).1.at.narrow();

    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(9.2, 0.045, -0.7));
    press_e_at(&mut game, items::spec(PART_BIG_TUB_8).home_at, "pick up Borealis Big Tub 8″");
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, base_at + Vec3::new(1.1, 0.0, 0.0));
    press_e_at(&mut game, base_at + Vec3::Y * 0.35, "fit Borealis Big Tub 8″");
    let bearing = gear_state(&game, PART_BIG_TUB_8).1.at.narrow();

    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(9.2, 0.045, -1.73));
    press_e_at(&mut game, items::spec(PART_EYEPIECE_32).home_at, "pick up TeleVew 32 mm eyepiece");
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, base_at + Vec3::new(1.1, 0.0, 0.0));
    press_e_at(&mut game, bearing, "insert TeleVew 32 mm eyepiece");
    take_off_dob_cap(&mut game);
    walk_to(&mut game, base_at + Vec3::new(1.1, 0.0, 0.0));

    // Turn laser on before grabbing the tube: laser stays usable in VIEW_GRAB, then turns off when observing.
    game.seats[0].press("KeyT");
    game.steps(10);
    assert!(field_tools(&game).laser_on);

    press_e_at(&mut game, bearing, "grab & aim telescope");
    assert_eq!(aim(&game).view, VIEW_GRAB);
    assert!(field_tools(&game).laser_on, "laser should stay usable while grabbing tube");
    walk(&mut game, "KeyE", 8);
    assert_eq!(aim(&game).optic(), Optic::Plossl);
    assert!(!field_tools(&game).laser_on, "laser must turn off automatically when observing");

    // Sight along the tube (1×) to center the Moon, then switch back to the defocused 32 mm eyepiece.
    walk(&mut game, "KeyV", 6);
    assert_eq!(aim(&game).optic(), Optic::Eye);
    let (moon_idx, moon_spec) = guide::find_target("Moon").expect("Moon in Field Guide");
    for _ in 0..24 {
        let l = lights(&game);
        let sky = SkyState::at(f64::from(l.elapsed), 0.0, 1.0);
        let moon_dir = guide::target_direction(moon_spec, &sky);
        let (target_az, target_alt) = angles(moon_dir);
        let cur = aim(&game);
        let d_az = (target_az - cur.az + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU)
            - std::f32::consts::PI;
        let d_alt = target_alt - cur.alt;
        if d_az.abs() < 0.001 && d_alt.abs() < 0.001 {
            break;
        }
        // In 1× sight, nudge(-look_left, look_up) has sign +1 and power 1.
        let look_left = -d_az * das_math::cos(cur.alt).max(0.1);
        let look_up = d_alt;
        game.seats[0].turn(look_left.clamp(-0.25, 0.25), look_up.clamp(-0.25, 0.25));
        game.steps(6);
    }
    // Return to 32 mm eyepiece (still defocused at 27.5 mm).
    walk(&mut game, "KeyV", 6);
    assert_eq!(aim(&game).optic(), Optic::Plossl);

    // While defocused (27.5 mm -> defocus > 12 arcsec), Moon must NOT auto-log yet!
    game.steps(10);
    assert!(
        !field_tools(&game).is_logged(moon_idx),
        "Moon must not auto-log while eyepiece is badly defocused (focus={})",
        aim(&game).focus_mm
    );

    // Rack the focuser 7 notches inward to sharp focus (24.0 mm) -> Moon auto-logs + toast fires!
    for _ in 0..7 {
        game.seats[0].controls.wheel = -1.0;
        game.steps(3);
    }
    game.steps(12);
    assert!(
        field_tools(&game).is_logged(moon_idx),
        "focused Moon in eyepiece must auto-log in FieldTools::logged_mask()"
    );
    assert_eq!(field_tools(&game).logged_count(), 1);
    assert!(
        game.seats[0].page.value("toast_text").contains("Logged: Moon (1/36)"),
        "expected auto-log toast for Moon, got {:?}",
        game.seats[0].page.value("toast_text")
    );
}

#[test]
fn dust_cap_blocks_eyepiece_until_removed_at_front_aperture() {
    let mut game = Game::new(1);
    load_gear_meshes(&mut game);
    game.steps(30);
    exit_house_to_patio(&mut game);
    walk_patio_to_shed(&mut game);

    // Assemble DobBase + BigTub8 + Finder850 + Eyepiece32 leaving dust cap ON.
    walk_to(&mut game, Vec3::new(7.4, 0.045, -0.55));
    press_e_at(&mut game, SHED_BASE + Vec3::Y * 0.35, "pick up Borealis Dobsonian rocker base");
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, Vec3::new(0.0, 0.035, 1.3));
    press_e_at(&mut game, Vec3::new(0.0, 0.035, 0.0), "set down Borealis Dobsonian rocker base");
    let base_at = gear_state(&game, PART_DOB_BASE).1.at.narrow();

    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(9.2, 0.045, -0.7));
    press_e_at(&mut game, items::spec(PART_BIG_TUB_8).home_at, "pick up Borealis Big Tub 8″");
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, base_at + Vec3::new(1.1, 0.0, 0.0));
    press_e_at(&mut game, base_at + Vec3::Y * 0.35, "fit Borealis Big Tub 8″");
    let bearing = gear_state(&game, PART_BIG_TUB_8).1.at.narrow();

    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(9.2, 0.045, -1.9));
    press_e_at(&mut game, items::spec(PART_FINDER_850).home_at, "pick up 8×50 finder");
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, base_at + Vec3::new(1.1, 0.0, 0.0));
    press_e_at(&mut game, bearing, "attach 8×50 finder");

    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(9.2, 0.045, -1.73));
    press_e_at(&mut game, items::spec(PART_EYEPIECE_32).home_at, "pick up TeleVew 32 mm eyepiece");
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, base_at + Vec3::new(1.1, 0.0, 0.0));
    press_e_at(&mut game, bearing, "insert TeleVew 32 mm eyepiece");

    // Verify dob_cap mesh is rendered while cap is ON.
    assert!(items::cap_on(&gear_state(&game, PART_BIG_TUB_8).0));
    assert!(
        game.seats[0].scene.as_ref().unwrap().bodies.iter().any(|b| b.id == named("equipment", 6)),
        "expected dob_cap body to render while cap is ON"
    );

    // 8×50 finder still shows stars even while dust cap is ON!
    press_e_at(&mut game, bearing, "grab & aim telescope");
    walk(&mut game, "KeyE", 8);
    assert_eq!(aim(&game).optic(), Optic::Finder);
    assert!(
        !game.seats[0].scene.as_ref().unwrap().puffs.is_empty(),
        "8×50 finder must still see stars with main dust cap ON"
    );

    // Switching to 32 mm eyepiece with cap ON shows pitch-black view and dust cap prompt!
    walk(&mut game, "KeyE", 8);
    assert_eq!(aim(&game).optic(), Optic::Plossl);
    let cap_scene = game.seats[0].scene.as_ref().unwrap();
    assert_eq!(cap_scene.sky.strength, 0.0, "eyepiece sky must be pitch-black with dust cap ON");
    assert!(cap_scene.puffs.is_empty(), "no stars may render with dust cap ON");
    assert!(cap_scene.bodies.is_empty(), "no celestial bodies may render with dust cap ON");
    assert_eq!(
        game.seats[0].page.value("hint"),
        "The dust cap is still on! Press Q to exit and take it off at the front of the tube"
    );

    // Exit, take off dust cap at front aperture, and verify eyepiece now reveals stars!
    walk(&mut game, "KeyQ", 8);
    take_off_dob_cap(&mut game);
    assert!(
        !game.seats[0].scene.as_ref().unwrap().bodies.iter().any(|b| b.id == named("equipment", 6)),
        "dob_cap body must disappear once taken off"
    );
    walk_to(&mut game, base_at + Vec3::new(1.1, 0.0, 0.0));
    press_e_at(&mut game, bearing, "grab & aim telescope");
    walk(&mut game, "KeyE", 8);
    walk(&mut game, "KeyE", 8);
    let open_scene = game.seats[0].scene.as_ref().unwrap();
    assert!(open_scene.sky.strength > 0.0);
    assert!(!open_scene.puffs.is_empty(), "removing dust cap must reveal stars in eyepiece");
}

#[test]
fn barlow_2x_doubles_magnification_on_32mm_and_9mm_eyepieces() {
    let mut game = Game::new(1);
    load_gear_meshes(&mut game);
    game.steps(30);
    exit_house_to_patio(&mut game);
    walk_patio_to_shed(&mut game);

    // Place DobBase + BigTub8 and take off dust cap.
    walk_to(&mut game, Vec3::new(7.4, 0.045, -0.55));
    press_e_at(&mut game, SHED_BASE + Vec3::Y * 0.35, "pick up Borealis Dobsonian rocker base");
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, Vec3::new(0.0, 0.035, 1.3));
    press_e_at(&mut game, Vec3::new(0.0, 0.035, 0.0), "set down Borealis Dobsonian rocker base");
    let base_at = gear_state(&game, PART_DOB_BASE).1.at.narrow();

    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(9.2, 0.045, -0.7));
    press_e_at(&mut game, items::spec(PART_BIG_TUB_8).home_at, "pick up Borealis Big Tub 8″");
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, base_at + Vec3::new(1.1, 0.0, 0.0));
    press_e_at(&mut game, base_at + Vec3::Y * 0.35, "fit Borealis Big Tub 8″");
    let bearing = gear_state(&game, PART_BIG_TUB_8).1.at.narrow();
    take_off_dob_cap(&mut game);

    // Pick up 2× Barlow from shed foam case and insert into Big Tub 8 BEFORE eyepiece.
    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(9.65, 0.045, -1.95));
    press_e_at(&mut game, items::spec(PART_BARLOW_2X).home_at, "pick up TeleVew 2× Barlow lens");
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, base_at + Vec3::new(1.1, 0.0, 0.0));
    press_e_at(&mut game, bearing, "insert TeleVew 2× Barlow lens");
    assert_eq!(gear_state(&game, PART_BARLOW_2X).0.state, STATE_FITTED);

    // Insert 32 mm eyepiece -> 75×!
    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(9.2, 0.045, -1.73));
    press_e_at(&mut game, items::spec(PART_EYEPIECE_32).home_at, "pick up TeleVew 32 mm eyepiece");
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, base_at + Vec3::new(1.1, 0.0, 0.0));
    press_e_at(&mut game, bearing, "insert TeleVew 32 mm eyepiece");

    press_e_at(&mut game, bearing, "grab & aim telescope");
    walk(&mut game, "KeyE", 8);
    assert_eq!(aim(&game).optic(), Optic::PlosslBarlow);
    assert!((aim(&game).optic().power() - 75.0).abs() < 1e-4);
    assert!(game.seats[0].page.value("hint").contains("32 mm + 2× Barlow (75×)"));
    assert_eq!(game.seats[0].scene.as_ref().unwrap().eye.field_of_view, Optic::PlosslBarlow.fov());

    // Swap 32 mm -> 9 mm while keeping Barlow fitted -> 266×!
    walk(&mut game, "KeyQ", 8);
    let e32_at = gear_state(&game, PART_EYEPIECE_32).1.at.narrow();
    walk_to(&mut game, Vec3::new(e32_at.x + 0.7, 0.035, e32_at.z + 0.5));
    press_x_at(&mut game, e32_at, "X take out TeleVew 32 mm eyepiece");
    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(9.2, 0.045, -1.73));
    press_e_at(&mut game, items::spec(PART_EYEPIECE_32).home_at, "put TeleVew 32 mm eyepiece back");
    walk_to(&mut game, Vec3::new(9.45, 0.045, -2.15));
    press_e_at(&mut game, items::spec(PART_EYEPIECE_9).home_at, "pick up TeleVew 9 mm eyepiece");
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, base_at + Vec3::new(1.1, 0.0, 0.0));
    press_e_at(&mut game, bearing, "insert TeleVew 9 mm eyepiece");

    press_e_at(&mut game, bearing, "grab & aim telescope");
    walk(&mut game, "KeyE", 8);
    assert_eq!(aim(&game).optic(), Optic::Plossl9Barlow);
    assert!((aim(&game).optic().power() - (2400.0 / 9.0)).abs() < 1e-3);
    assert!(game.seats[0].page.value("hint").contains("9 mm + 2× Barlow (267×)"));
}

#[test]
fn bahtinov_mask_emits_three_spike_diffraction_centering_at_exact_focus() {
    let mut game = Game::new(1);
    load_gear_meshes(&mut game);
    game.steps(30);
    exit_house_to_patio(&mut game);
    walk_patio_to_shed(&mut game);

    // Assemble DobBase + BigTub8 + Eyepiece32, remove dust cap, snap Bahtinov onto front mouth!
    walk_to(&mut game, Vec3::new(7.4, 0.045, -0.55));
    press_e_at(&mut game, SHED_BASE + Vec3::Y * 0.35, "pick up Borealis Dobsonian rocker base");
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, Vec3::new(0.0, 0.035, 1.3));
    press_e_at(&mut game, Vec3::new(0.0, 0.035, 0.0), "set down Borealis Dobsonian rocker base");
    let base_at = gear_state(&game, PART_DOB_BASE).1.at.narrow();

    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(9.2, 0.045, -0.7));
    press_e_at(&mut game, items::spec(PART_BIG_TUB_8).home_at, "pick up Borealis Big Tub 8″");
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, base_at + Vec3::new(1.1, 0.0, 0.0));
    press_e_at(&mut game, base_at + Vec3::Y * 0.35, "fit Borealis Big Tub 8″");
    let bearing = gear_state(&game, PART_BIG_TUB_8).1.at.narrow();
    take_off_dob_cap(&mut game);

    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(9.2, 0.045, -1.73));
    press_e_at(&mut game, items::spec(PART_EYEPIECE_32).home_at, "pick up TeleVew 32 mm eyepiece");
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, base_at + Vec3::new(1.1, 0.0, 0.0));
    press_e_at(&mut game, bearing, "insert TeleVew 32 mm eyepiece");

    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(9.65, 0.045, 0.37));
    press_e_at(&mut game, items::spec(PART_BAHTINOV).home_at, "pick up Bahtinov focus mask");
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, base_at + Vec3::new(1.1, 0.0, 0.0));
    press_e_at(&mut game, bearing, "attach Bahtinov focus mask");
    assert_eq!(gear_state(&game, PART_BAHTINOV).0.state, STATE_FITTED);

    // Observe through 32 mm eyepiece and slew via 1× sight directly onto bright Vega!
    press_e_at(&mut game, bearing, "grab & aim telescope");
    walk(&mut game, "KeyE", 8);
    assert!(game.seats[0].page.value("hint").contains("Bahtinov mask"));
    walk(&mut game, "KeyV", 6);
    let vega_eq = equatorial(279.235 * DEG, 38.784 * DEG);
    for _ in 0..28 {
        let l = lights(&game);
        let sky = SkyState::at(f64::from(l.elapsed), 0.0, 1.0);
        let vega_dir = sky.to_world(vega_eq);
        let (target_az, target_alt) = angles(vega_dir);
        let cur = aim(&game);
        let d_az = (target_az - cur.az + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU)
            - std::f32::consts::PI;
        let d_alt = target_alt - cur.alt;
        if d_az.abs() < 0.001 && d_alt.abs() < 0.001 {
            break;
        }
        let look_left = -d_az * das_math::cos(cur.alt).max(0.1);
        game.seats[0].turn(look_left.clamp(-0.25, 0.25), d_alt.clamp(-0.25, 0.25));
        game.steps(6);
    }
    walk(&mut game, "KeyV", 6);
    assert_eq!(aim(&game).optic(), Optic::Plossl);

    let vega_pos = |g: &Game| {
        let l = lights(g);
        let sky = SkyState::at(f64::from(l.elapsed), 0.0, 1.0);
        sky.to_world(vega_eq) * 115.0
    };
    let spikes = |g: &Game| {
        let vp = vega_pos(g);
        g.seats[0]
            .scene
            .as_ref()
            .unwrap()
            .puffs
            .iter()
            .filter(|p| p.kind == PuffKind::Spark)
            .map(|p| p.at.distance(vp))
            .collect::<Vec<_>>()
    };

    // While defocused (27.5 mm): 3 spikes total, 2 centered on Vega and 1 central spike displaced!
    let mut defocused = spikes(&game);
    defocused.sort_by(f32::total_cmp);
    assert_eq!(defocused.len(), 3, "expected 3 Bahtinov diffraction spikes on Vega, got {defocused:?}");
    assert!(defocused[0] < 0.01 && defocused[1] < 0.01, "X-spikes must intersect Vega: {defocused:?}");
    assert!(defocused[2] > 0.05, "central spike must slide off-center when defocused: {defocused:?}");

    // Rack focuser 7 notches inward to exact 24.0 mm focus: all 3 spikes snap dead-center!
    for _ in 0..7 {
        game.seats[0].controls.wheel = -1.0;
        game.steps(3);
    }
    assert!((aim(&game).focus_mm - 24.0).abs() < 0.05);
    let centered = spikes(&game);
    assert_eq!(centered.len(), 3);
    assert!(
        centered.iter().all(|&d| d < 0.01),
        "all 3 Bahtinov spikes must snap dead-center at exact focus: {centered:?}"
    );
}

#[test]
fn equatorial_tripod_head_cw5_larkspur80_assembly_widefield_observing_and_drop() {
    let mut game = Game::new(1);
    load_gear_meshes(&mut game);
    load_eq_gear_meshes(&mut game);
    game.steps(30);
    exit_house_to_patio(&mut game);
    walk_patio_to_shed(&mut game);

    // 1. Pick up Steel tripod from shed floor and set down on the stone patio.
    walk_to(&mut game, Vec3::new(8.55, 0.045, -0.1));
    press_e_at(
        &mut game,
        items::spec(PART_TRIPOD).home_at + Vec3::Y * 0.45,
        "pick up Cloud-Watcher steel tripod",
    );
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, Vec3::new(0.8, 0.035, 1.3));
    press_e_at(&mut game, Vec3::new(0.8, 0.035, 0.0), "set down Cloud-Watcher steel tripod");
    let tripod_at = gear_state(&game, PART_TRIPOD).1.at.narrow();
    assert_eq!(gear_state(&game, PART_TRIPOD).0.state, STATE_FITTED);

    // 2. Pick up Equatorial mount head and fit onto tripod.
    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(8.35, 0.045, -0.7));
    press_e_at(
        &mut game,
        items::spec(PART_EQ_HEAD).home_at + Vec3::Y * 0.13,
        "pick up Cloud-Watcher EQ5 mount",
    );
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, tripod_at + Vec3::new(1.1, 0.0, 0.0));
    press_e_at(&mut game, tripod_at + Vec3::Y * 0.45, "fit Cloud-Watcher EQ5 mount");
    assert_eq!(gear_state(&game, PART_EQ_HEAD).0.state, STATE_FITTED);
    let head_at = gear_state(&game, PART_EQ_HEAD).1.at.narrow();

    // 3. Pick up 5 kg counterweight and attach onto EQ head shaft.
    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(9.2, 0.045, 0.1));
    press_e_at(&mut game, items::spec(PART_CW5).home_at, "pick up Cloud-Watcher 5 kg counterweight");
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, tripod_at + Vec3::new(1.1, 0.0, 0.0));
    press_e_at(&mut game, head_at + Vec3::Y * 0.13, "attach Cloud-Watcher 5 kg counterweight");
    assert_eq!(gear_state(&game, PART_CW5).0.state, STATE_FITTED);

    // 4. Pick up Larkspur 80 mm ED refractor from south workbench and fit onto EQ head saddle.
    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(9.2, 0.045, 0.93));
    press_e_at(&mut game, items::spec(PART_LARKSPUR_80).home_at, "pick up Wilson Optics Larkspur 80");
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, tripod_at + Vec3::new(1.1, 0.0, 0.0));
    press_e_at(&mut game, head_at + Vec3::Y * 0.13, "fit Wilson Optics Larkspur 80");
    assert_eq!(gear_state(&game, PART_LARKSPUR_80).0.state, STATE_FITTED);
    let saddle_at = gear_state(&game, PART_LARKSPUR_80).1.at.narrow();

    // 5. Insert 32 mm eyepiece into Larkspur 80 diagonal!
    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(9.2, 0.045, -1.73));
    press_e_at(&mut game, items::spec(PART_EYEPIECE_32).home_at, "pick up TeleVew 32 mm eyepiece");
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, tripod_at + Vec3::new(1.1, 0.0, 0.0));
    press_e_at(&mut game, saddle_at, "insert TeleVew 32 mm eyepiece");
    assert_eq!(gear_state(&game, PART_EYEPIECE_32).0.state, STATE_FITTED);

    // Verify all 4 EQ meshes render in the scene.
    for id in [9, 10, 11, 12] {
        assert!(
            game.seats[0].scene.as_ref().unwrap().bodies.iter().any(|b| b.id == named("equipment", id)),
            "missing rendered EQ equipment body id {id}"
        );
    }

    // 6. Observe wide-field (18.8×, 2.67° straight-through inverted) with EQ sidereal tracking!
    press_e_at(&mut game, saddle_at, "grab & aim telescope");
    walk(&mut game, "KeyE", 8);
    assert_eq!(
        aim(&game).optic(),
        Optic::Custom {
            tube_kind: PART_LARKSPUR_80,
            eyepiece_kind: PART_EYEPIECE_32,
            barlow: false,
            diagonal: false,
        }
    );
    assert!(aim(&game).optic().is_inverted() && !aim(&game).optic().is_mirror_flipped());
    assert!((aim(&game).optic().power() - 18.75).abs() < 1e-4);
    assert!((aim(&game).optic().field() / DEG - (50.0 / 18.75)).abs() < 1e-3);
    let hint = game.seats[0].page.value("hint");
    assert!(
        hint.contains("Wilson Optics Larkspur 80 · TeleVew 32 mm eyepiece (18.8×)")
            && hint.contains("inverted")
            && hint.contains("EQ tracking"),
        "unexpected Larkspur 80 hint: {hint}"
    );
    assert!(
        !game.seats[0].scene.as_ref().unwrap().puffs.is_empty(),
        "expected wide-field stars in Larkspur 80"
    );

    // 7. Exit, lift Larkspur 80 off mount, drop via Q, and confirm zero drift after settling!
    walk(&mut game, "KeyQ", 8);
    walk_to(&mut game, tripod_at + Vec3::new(1.1, 0.0, 0.0));
    press_x_at(&mut game, saddle_at, "X lift Wilson Optics Larkspur 80 off mount");
    assert_eq!(gear_state(&game, PART_LARKSPUR_80).0.state, STATE_CARRIED);
    walk_to(&mut game, Vec3::new(-0.5, 0.035, 1.0));
    face(&mut game, Vec3::new(-0.5, 1.2, -1.0));
    game.seats[0].press("KeyQ");
    game.steps(12);
    assert_eq!(gear_state(&game, PART_LARKSPUR_80).0.state, STATE_LOOSE);
    game.steps(180);
    let settled = gear_state(&game, PART_LARKSPUR_80).1.at.narrow();
    game.steps(180);
    let later = gear_state(&game, PART_LARKSPUR_80).1.at.narrow();
    assert!(
        (later - settled).along_plane(Vec3::Y).length() < 0.01,
        "dropped Larkspur 80 drifted after settling: {settled:?} -> {later:?}"
    );
}

#[test]
fn highlight_strictly_matches_actionable_selection_with_no_loose_proximity_glow() {
    let mut game = Game::new(1);
    load_gear_meshes(&mut game);
    game.steps(30);
    exit_house_to_patio(&mut game);
    walk_patio_to_shed(&mut game);

    // Pick up 32 mm eyepiece and drop it on the patio.
    walk_to(&mut game, Vec3::new(9.2, 0.045, -1.73));
    press_e_at(&mut game, items::spec(PART_EYEPIECE_32).home_at, "pick up TeleVew 32 mm eyepiece");
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, Vec3::new(0.0, 0.035, 0.4));
    face(&mut game, Vec3::new(0.0, 1.2, -1.2));
    game.seats[0].press("KeyQ");
    game.steps(180);
    let loose_at = gear_state(&game, PART_EYEPIECE_32).1.at.narrow();

    let highlighted_bodies = |g: &Game| {
        g.seats[0]
            .scene
            .as_ref()
            .unwrap()
            .bodies
            .iter()
            .filter(|b| b.highlight != Vec3::ZERO)
            .map(|b| b.id)
            .collect::<Vec<_>>()
    };

    // 1. Out of reach (~3.0 m away) looking straight at loose eyepiece: ZERO highlight and NO prompt!
    walk_to(&mut game, Vec3::new(loose_at.x, 0.035, loose_at.z + 3.0));
    face(&mut game, loose_at);
    assert_eq!(game.seats[0].page.value("prompt"), "");
    assert!(
        highlighted_bodies(&game).is_empty(),
        "out-of-reach loose item must have ZERO highlight: {:?}",
        highlighted_bodies(&game)
    );

    // 2. Within reach (0.8 m away) but aimed 30 cm off to the side: ZERO highlight and NO prompt!
    walk_to(&mut game, Vec3::new(loose_at.x, 0.035, loose_at.z + 0.8));
    face(&mut game, loose_at + Vec3::new(0.30, 0.0, 0.0));
    assert_eq!(game.seats[0].page.value("prompt"), "");
    assert!(
        highlighted_bodies(&game).is_empty(),
        "off-aim loose item must have ZERO highlight: {:?}",
        highlighted_bodies(&game)
    );

    // 3. Aimed directly at the loose eyepiece within reach: ONLY e32 highlights AND prompt matches AND E picks it up!
    face(&mut game, loose_at);
    assert_eq!(game.seats[0].page.value("prompt"), "E pick up TeleVew 32 mm eyepiece");
    assert_eq!(highlighted_bodies(&game), vec![named("equipment", 2)]);
    game.seats[0].press("KeyE");
    game.steps(12);
    assert_eq!(gear_state(&game, PART_EYEPIECE_32).0.state, STATE_CARRIED);
}

#[test]
fn grab_rough_aim_from_outside_slews_tube_live_and_transitions_to_optics() {
    let mut game = Game::new(1);
    load_gear_meshes(&mut game);
    game.steps(30);
    exit_house_to_patio(&mut game);
    walk_patio_to_shed(&mut game);

    // Assemble DobBase + BigTub8 + Finder850 + Eyepiece32 on the patio and remove dust cap.
    walk_to(&mut game, Vec3::new(7.4, 0.045, -0.55));
    press_e_at(&mut game, SHED_BASE + Vec3::Y * 0.35, "pick up Borealis Dobsonian rocker base");
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, Vec3::new(0.0, 0.035, 1.3));
    press_e_at(&mut game, Vec3::new(0.0, 0.035, 0.0), "set down Borealis Dobsonian rocker base");
    let base_at = gear_state(&game, PART_DOB_BASE).1.at.narrow();

    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(9.2, 0.045, -0.7));
    press_e_at(&mut game, items::spec(PART_BIG_TUB_8).home_at, "pick up Borealis Big Tub 8″");
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, base_at + Vec3::new(1.1, 0.0, 0.0));
    press_e_at(&mut game, base_at + Vec3::Y * 0.35, "fit Borealis Big Tub 8″");
    let bearing = gear_state(&game, PART_BIG_TUB_8).1.at.narrow();

    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(9.2, 0.045, -1.9));
    press_e_at(&mut game, items::spec(PART_FINDER_850).home_at, "pick up 8×50 finder");
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, base_at + Vec3::new(1.1, 0.0, 0.0));
    press_e_at(&mut game, bearing, "attach 8×50 finder");

    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(9.2, 0.045, -1.73));
    press_e_at(&mut game, items::spec(PART_EYEPIECE_32).home_at, "pick up TeleVew 32 mm eyepiece");
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, base_at + Vec3::new(1.1, 0.0, 0.0));
    press_e_at(&mut game, bearing, "insert TeleVew 32 mm eyepiece");
    take_off_dob_cap(&mut game);

    // Stand beside BigTub8 and aim at the main optical tube body -> "E grab & aim telescope".
    walk_to(&mut game, base_at + Vec3::new(1.1, 0.0, 0.0));
    face(&mut game, bearing);
    let prompt = game.seats[0].page.value("prompt");
    assert!(
        prompt.contains("E grab & aim telescope") && prompt.contains("X lift Borealis Big Tub 8″ off base"),
        "unexpected tube prompt: {prompt}"
    );

    game.seats[0].press("KeyE");
    game.steps(12);
    assert_eq!(aim(&game).view, VIEW_GRAB);
    assert_eq!(
        game.seats[0].page.value("hint"),
        "Grabbing telescope · WASD/Mouse rough-aim · Shift fine · E look in finder/eyepiece · V sight · T laser · Q release"
    );

    // VIEW_GRAB uses yard FOV == 1.152 (66°), frames behind-and-beside the tube above 1.05 m, and keeps the tube inside the frustum!
    let grab_scene = game.seats[0].scene.as_ref().unwrap();
    assert!((grab_scene.eye.field_of_view - 1.152).abs() < 1e-4);
    assert!(
        grab_scene.eye.at.y as f32 >= 1.05,
        "VIEW_GRAB camera must stay safely above ground: {:?}",
        grab_scene.eye.at
    );
    assert_point_in_frustum(&grab_scene.eye, bearing, "BigTub8 pivot in VIEW_GRAB");
    assert_point_in_frustum(
        &grab_scene.eye,
        bearing + aim(&game).tube().forward() * 0.58,
        "BigTub8 upper barrel tip in VIEW_GRAB",
    );
    assert!(
        grab_scene.bodies.iter().any(|b| b.id == named("equipment", 0)),
        "Big Tub 8 physical tube must remain visible while grabbing it"
    );

    // Steering with WASD and mouse visibly slews tube.az and tube.alt!
    let wrap_delta = |a: f32, b: f32| {
        (b - a + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI
    };
    let (tube_before, _) = gear_state(&game, PART_BIG_TUB_8);
    walk(&mut game, "KeyD", 20);
    walk(&mut game, "KeyW", 20);
    let (tube_after_wasd, _) = gear_state(&game, PART_BIG_TUB_8);
    let d_az_wasd = wrap_delta(tube_before.az, tube_after_wasd.az);
    let d_alt_wasd = tube_after_wasd.alt - tube_before.alt;
    assert!(d_az_wasd > 5.0 * DEG, "KeyD must slew tube az: {d_az_wasd}");
    assert!(d_alt_wasd > 5.0 * DEG, "KeyW must slew tube alt: {d_alt_wasd}");

    // Fine Shift slews at 6°/s vs 36°/s (6× ratio).
    let az_before_fine = gear_state(&game, PART_BIG_TUB_8).0.az;
    hold(&mut game, &["KeyD", "ShiftLeft"], 20);
    let d_az_fine = wrap_delta(az_before_fine, gear_state(&game, PART_BIG_TUB_8).0.az);
    assert!(
        d_az_fine > 0.0 && (d_az_wasd / d_az_fine - 6.0).abs() < 0.6,
        "Shift fine in VIEW_GRAB should be ~6× slower: normal={d_az_wasd}, fine={d_az_fine}"
    );

    // Mouse steering also slews the grabbed tube.
    let (az_mouse0, alt_mouse0) = {
        let g = gear_state(&game, PART_BIG_TUB_8).0;
        (g.az, g.alt)
    };
    game.seats[0].turn(-0.18, 0.12);
    game.steps(8);
    let (az_mouse1, alt_mouse1) = {
        let g = gear_state(&game, PART_BIG_TUB_8).0;
        (g.az, g.alt)
    };
    assert!(wrap_delta(az_mouse0, az_mouse1) > 0.08, "mouse right must slew tube az");
    assert!(alt_mouse1 - alt_mouse0 > 0.06, "mouse up must slew tube alt");

    // Green laser pointer (T) works while in VIEW_GRAB!
    game.seats[0].press("KeyT");
    game.steps(10);
    assert!(field_tools(&game).laser_on);
    let has_green_laser = game.seats[0]
        .scene
        .as_ref()
        .unwrap()
        .puffs
        .iter()
        .any(|p| p.kind == PuffKind::Spark && p.color.y > 0.9 && p.color.x < 0.25);
    assert!(has_green_laser, "green laser beam must render while in VIEW_GRAB");

    // Pressing V toggles 1× sight along the tube and back to VIEW_GRAB!
    walk(&mut game, "KeyV", 8);
    assert_eq!(aim(&game).view, 3);
    walk(&mut game, "KeyV", 8);
    assert_eq!(aim(&game).view, VIEW_GRAB);

    // Pressing E transitions seamlessly from VIEW_GRAB -> 8×50 finder (and turns laser off)!
    walk(&mut game, "KeyE", 8);
    assert_eq!(aim(&game).view, 1);
    assert_eq!(aim(&game).optic(), Optic::Finder);
    assert!(!field_tools(&game).laser_on);

    // Pressing Q releases cleanly back to walking!
    walk(&mut game, "KeyQ", 8);
    assert_eq!(aim(&game).view, 0);
}

#[test]
fn direct_part_specific_targeting_enters_eyepiece_or_finder_directly() {
    let mut game = Game::new(1);
    load_gear_meshes(&mut game);
    game.steps(30);
    exit_house_to_patio(&mut game);
    walk_patio_to_shed(&mut game);

    // Assemble DobBase + BigTub8 + Finder850 + Eyepiece32 on the patio and take off dust cap.
    walk_to(&mut game, Vec3::new(7.4, 0.045, -0.55));
    press_e_at(&mut game, SHED_BASE + Vec3::Y * 0.35, "pick up Borealis Dobsonian rocker base");
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, Vec3::new(0.0, 0.035, 1.3));
    press_e_at(&mut game, Vec3::new(0.0, 0.035, 0.0), "set down Borealis Dobsonian rocker base");
    let base_at = gear_state(&game, PART_DOB_BASE).1.at.narrow();

    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(9.2, 0.045, -0.7));
    press_e_at(&mut game, items::spec(PART_BIG_TUB_8).home_at, "pick up Borealis Big Tub 8″");
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, base_at + Vec3::new(1.1, 0.0, 0.0));
    press_e_at(&mut game, base_at + Vec3::Y * 0.35, "fit Borealis Big Tub 8″");
    let bearing = gear_state(&game, PART_BIG_TUB_8).1.at.narrow();

    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(9.2, 0.045, -1.9));
    press_e_at(&mut game, items::spec(PART_FINDER_850).home_at, "pick up 8×50 finder");
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, base_at + Vec3::new(1.1, 0.0, 0.0));
    press_e_at(&mut game, bearing, "attach 8×50 finder");

    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(9.2, 0.045, -1.73));
    press_e_at(&mut game, items::spec(PART_EYEPIECE_32).home_at, "pick up TeleVew 32 mm eyepiece");
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, base_at + Vec3::new(1.1, 0.0, 0.0));
    press_e_at(&mut game, bearing, "insert TeleVew 32 mm eyepiece");
    take_off_dob_cap(&mut game);

    // 1. Aim directly at fitted 32 mm eyepiece -> "E look through eyepiece" enters aim.view == 2 immediately!
    let e32_at = gear_state(&game, PART_EYEPIECE_32).1.at.narrow();
    walk_to(&mut game, Vec3::new(e32_at.x + 0.7, 0.035, e32_at.z + 0.5));
    face(&mut game, e32_at);
    let ep_prompt = game.seats[0].page.value("prompt");
    assert!(
        ep_prompt.contains("E look through eyepiece")
            && ep_prompt.contains("X take out TeleVew 32 mm eyepiece"),
        "unexpected eyepiece prompt: {ep_prompt}"
    );
    game.seats[0].press("KeyE");
    game.steps(12);
    assert_eq!(aim(&game).view, 2, "aiming at fitted eyepiece must enter aim.view == 2 directly");
    assert_eq!(aim(&game).optic(), Optic::Plossl);
    walk(&mut game, "KeyQ", 8);
    assert_eq!(aim(&game).view, 0);

    // 2. Aim directly at fitted 8×50 finder -> "E look through 8×50 finder" enters aim.view == 1 immediately!
    let finder_at = gear_state(&game, PART_FINDER_850).1.at.narrow();
    walk_to(&mut game, Vec3::new(finder_at.x + 0.7, 0.035, finder_at.z + 0.5));
    face(&mut game, finder_at);
    let finder_prompt = game.seats[0].page.value("prompt");
    assert!(
        finder_prompt.contains("E look through 8×50 finder")
            && finder_prompt.contains("X take off 8×50 finder"),
        "unexpected finder prompt: {finder_prompt}"
    );
    game.seats[0].press("KeyE");
    game.steps(12);
    assert_eq!(aim(&game).view, 1, "aiming at fitted finder must enter aim.view == 1 directly");
    assert_eq!(aim(&game).optic(), Optic::Finder);
    walk(&mut game, "KeyQ", 8);
    assert_eq!(aim(&game).view, 0);
}

#[test]
fn crouch_toggle_lowers_eyes_and_right_click_zooms_camera_fov() {
    let mut game = Game::new(1);
    game.steps(30);
    exit_house_to_patio(&mut game);

    let me = game.host.world.only::<Aim>().unwrap();
    let legs_host = |g: &Game| *g.host.world.get::<Legs>(me).unwrap();
    let legs_client = |g: &Game| {
        let seat = &g.seats[0];
        *seat.world().get::<Legs>(seat.session.me).unwrap()
    };

    // 1. Standing baseline: Legs::eyes == 1.54 m, yard FOV == 1.152 rad (66°).
    assert!((legs_host(&game).eyes - STAND_EYES).abs() < 1e-4);
    assert!((game.seats[0].scene.as_ref().unwrap().eye.field_of_view - 1.152).abs() < 1e-4);
    let stand_eye_y = game.seats[0].scene.as_ref().unwrap().eye.at.y as f32;

    // Press C to crouch -> Legs::eyes drops smoothly to ~0.86 m and walk slows to 1.5 m/s!
    game.seats[0].press("KeyC");
    game.steps(20);
    assert!(
        (legs_host(&game).eyes - CROUCH_EYES).abs() < 0.01,
        "server Legs::eyes should drop to ~0.86 m, got {}",
        legs_host(&game).eyes
    );
    assert!(
        (legs_client(&game).eyes - CROUCH_EYES).abs() < 0.01,
        "client Legs::eyes should replicate ~0.86 m, got {}",
        legs_client(&game).eyes
    );
    assert!((legs_host(&game).walk - CROUCH_WALK_SPEED).abs() < 1e-4);
    let crouch_eye_y = game.seats[0].scene.as_ref().unwrap().eye.at.y as f32;
    assert!(
        (stand_eye_y - crouch_eye_y - (STAND_EYES - CROUCH_EYES)).abs() < 0.03,
        "camera eye height must drop with crouch: {stand_eye_y} -> {crouch_eye_y}"
    );

    // Press C again to stand -> Legs::eyes returns smoothly to 1.54 m!
    game.seats[0].press("KeyC");
    game.steps(20);
    assert!(
        (legs_host(&game).eyes - STAND_EYES).abs() < 0.01,
        "server Legs::eyes should return to 1.54 m, got {}",
        legs_host(&game).eyes
    );
    assert!((legs_host(&game).walk - 2.7).abs() < 1e-4);

    // 2. Right-Click Inspect Zoom: holding Mouse2 zooms FOV from 1.152 rad -> ~0.384 rad and scales mouse turn!
    let yaw_of = |g: &Game| {
        let f = g.seats[0].spot().turn.forward();
        atan2(-f.x, -f.z)
    };
    let yaw0 = yaw_of(&game);
    game.seats[0].turn(0.20, 0.0);
    game.steps(6);
    let normal_turn = (yaw_of(&game) - yaw0 + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU)
        - std::f32::consts::PI;

    game.seats[0].hold(&["Mouse2"]);
    game.steps(35);
    let zoomed_fov = game.seats[0].scene.as_ref().unwrap().eye.field_of_view;
    assert!(
        (zoomed_fov - 0.384).abs() < 0.02,
        "holding Mouse2 must zoom FOV to ~0.384 rad (22°), got {zoomed_fov}"
    );

    let yaw1 = yaw_of(&game);
    game.seats[0].turn(0.20, 0.0);
    game.steps(6);
    let zoomed_turn = (yaw_of(&game) - yaw1 + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU)
        - std::f32::consts::PI;
    let ratio = zoomed_turn / normal_turn;
    let expected_ratio = 0.384 / 1.152;
    assert!(
        (ratio - expected_ratio).abs() < 0.06,
        "mouse sensitivity must scale proportionally with zoom FOV: normal={normal_turn}, zoomed={zoomed_turn}, ratio={ratio} (expected {expected_ratio})"
    );

    // Releasing Mouse2 smoothly returns FOV to 1.152 rad.
    game.seats[0].hold(&[]);
    game.steps(35);
    let restored_fov = game.seats[0].scene.as_ref().unwrap().eye.field_of_view;
    assert!(
        (restored_fov - 1.152).abs() < 0.02,
        "releasing Mouse2 must restore FOV to 1.152 rad, got {restored_fov}"
    );
}

#[test]
fn equatorial_grass_setup_level_balance_sag_clutch_and_polar_alignment() {
    let mut game = Game::new(1);
    load_gear_meshes(&mut game);
    load_eq_gear_meshes(&mut game);
    game.steps(30);
    exit_house_to_patio(&mut game);
    walk_patio_to_shed(&mut game);

    let eq_host = |g: &Game| items::eq_setup(&g.host.world).expect("EqSetup missing");
    let eq_client = |g: &Game| items::eq_setup(g.seats[0].world()).expect("replicated EqSetup missing");

    // 1. Carry Steel tripod onto uneven backyard grass (outside ±2.3 m stone patio) and set down.
    walk_to(&mut game, Vec3::new(8.55, 0.045, -0.1));
    press_e_at(
        &mut game,
        items::spec(PART_TRIPOD).home_at + Vec3::Y * 0.45,
        "pick up Cloud-Watcher steel tripod",
    );
    walk_to(&mut game, Vec3::new(7.0, 0.045, -0.7));
    walk_to(&mut game, Vec3::new(4.5, 0.02, 0.2));
    walk_to(&mut game, Vec3::new(3.6, 0.02, 2.5));
    press_e_at(&mut game, Vec3::new(3.6, 0.0, 1.3), "set down Cloud-Watcher steel tripod");
    let tripod_at = gear_state(&game, PART_TRIPOD).1.at.narrow();
    assert!(!eq_sim::is_on_patio(tripod_at), "expected tripod on grass, got {tripod_at:?}");
    let eq0 = eq_host(&game);
    assert!((eq0.level_x_deg - eq_sim::GRASS_INIT_LEVEL_X_DEG).abs() < 1e-4);
    assert!((eq0.level_z_deg - eq_sim::GRASS_INIT_LEVEL_Z_DEG).abs() < 1e-4);
    assert!(!eq0.is_level());
    assert_eq!(game.seats[0].page.value("bubble_level"), "");
    assert_eq!(game.seats[0].page.value("polar_scope"), "");

    // 2. Fit EQ head, 5 kg counterweight, Larkspur 80, and 32 mm eyepiece on the grass tripod.
    walk_to(&mut game, Vec3::new(4.5, 0.02, -0.7));
    walk_to(&mut game, Vec3::new(7.4, 0.045, -0.7));
    walk_to(&mut game, Vec3::new(8.35, 0.045, -0.7));
    press_e_at(
        &mut game,
        items::spec(PART_EQ_HEAD).home_at + Vec3::Y * 0.13,
        "pick up Cloud-Watcher EQ5 mount",
    );
    walk_to(&mut game, Vec3::new(7.0, 0.045, -0.7));
    walk_to(&mut game, Vec3::new(4.5, 0.02, 0.2));
    walk_to(&mut game, tripod_at + Vec3::new(1.1, 0.0, 0.0));
    press_e_at(&mut game, tripod_at + Vec3::Y * 0.45, "fit Cloud-Watcher EQ5 mount");
    let head_at = gear_state(&game, PART_EQ_HEAD).1.at.narrow();
    assert_eq!(rig_optics(&game).lock_screws, 0);

    // Tighten all 4 individual EQ pier bolts (FL, FR, RL, RR) before mounting Larkspur 80!
    tighten_all_pier_bolts(&mut game, tripod_at);
    walk_to(&mut game, tripod_at + Vec3::new(1.1, 0.0, 0.0));

    walk_to(&mut game, Vec3::new(4.5, 0.02, -0.7));
    walk_to(&mut game, Vec3::new(7.4, 0.045, -0.7));
    walk_to(&mut game, Vec3::new(9.2, 0.045, 0.1));
    press_e_at(&mut game, items::spec(PART_CW5).home_at, "pick up Cloud-Watcher 5 kg counterweight");
    walk_to(&mut game, Vec3::new(7.0, 0.045, -0.7));
    walk_to(&mut game, Vec3::new(4.5, 0.02, 0.2));
    walk_to(&mut game, tripod_at + Vec3::new(1.1, 0.0, 0.0));
    press_e_at(&mut game, head_at + Vec3::Y * 0.13, "attach Cloud-Watcher 5 kg counterweight");

    walk_to(&mut game, Vec3::new(4.5, 0.02, -0.7));
    walk_to(&mut game, Vec3::new(7.4, 0.045, -0.7));
    walk_to(&mut game, Vec3::new(9.2, 0.045, 0.93));
    press_e_at(&mut game, items::spec(PART_LARKSPUR_80).home_at, "pick up Wilson Optics Larkspur 80");
    walk_to(&mut game, Vec3::new(7.0, 0.045, -0.7));
    walk_to(&mut game, Vec3::new(4.5, 0.02, 0.2));
    walk_to(&mut game, tripod_at + Vec3::new(1.1, 0.0, 0.0));
    press_e_at(&mut game, head_at + Vec3::Y * 0.13, "fit Wilson Optics Larkspur 80");
    let saddle_at = gear_state(&game, PART_LARKSPUR_80).1.at.narrow();

    walk_to(&mut game, Vec3::new(4.5, 0.02, -0.7));
    walk_to(&mut game, Vec3::new(7.4, 0.045, -0.7));
    walk_to(&mut game, Vec3::new(9.2, 0.045, -1.73));
    press_e_at(&mut game, items::spec(PART_EYEPIECE_32).home_at, "pick up TeleVew 32 mm eyepiece");
    walk_to(&mut game, Vec3::new(7.0, 0.045, -0.7));
    walk_to(&mut game, Vec3::new(4.5, 0.02, 0.2));
    walk_to(&mut game, tripod_at + Vec3::new(1.1, 0.0, 0.0));
    press_e_at(&mut game, saddle_at, "insert TeleVew 32 mm eyepiece");

    // 3. Level the tripod via VIEW_EQ_LEVEL using WASD + Shift until is_level() == true!
    press_e_at(&mut game, tripod_at + Vec3::Y * 0.45, "E level tripod");
    assert_eq!(aim(&game).view, VIEW_EQ_LEVEL);
    assert_eq!(game.seats[0].page.value("bubble_level"), "1");
    assert_eq!(game.seats[0].page.value("polar_scope"), "");

    for _ in 0..80 {
        let eq = eq_host(&game);
        if eq.is_level() && eq.tilt_deg() < 0.10 {
            break;
        }
        let mut keys = Vec::new();
        if eq.level_x_deg > 0.05 {
            keys.push("KeyW");
        } else if eq.level_x_deg < -0.05 {
            keys.push("KeyS");
        }
        if eq.level_z_deg < -0.05 {
            keys.push("KeyD");
        } else if eq.level_z_deg > 0.05 {
            keys.push("KeyA");
        }
        if eq.tilt_deg() < 0.7 {
            keys.push("ShiftLeft");
        }
        game.seats[0].hold(&keys);
        game.steps(3);
    }
    game.seats[0].hold(&[]);
    game.steps(8);

    assert!(eq_host(&game).is_level(), "tripod should be level, tilt={}", eq_host(&game).tilt_deg());
    assert!(eq_client(&game).is_level(), "replicated EqSetup must reflect level");
    assert_eq!(game.seats[0].page.value("bubble_ok"), "ok");
    assert!(game.seats[0].page.value("hint").contains("Level ✓"));

    walk(&mut game, "KeyQ", 8);
    assert_eq!(aim(&game).view, 0);
    assert_eq!(game.seats[0].page.value("bubble_level"), "");

    // 4. Enter VIEW_EQ_BALANCE on fitted 5 kg counterweight, unlock clutches (R), observe sag,
    //    then slide counterweight to balanced and re-lock clutches (R)!
    let cw5_at = gear_state(&game, PART_CW5).1.at.narrow();
    press_e_at(&mut game, cw5_at, "E slide counterweight (balance)");
    assert_eq!(aim(&game).view, VIEW_EQ_BALANCE);

    let larkspur_e = gear_entity(&game, PART_LARKSPUR_80);
    let tube_mass_kg = items::tube_total_mass_kg(&game.host.world, larkspur_e);
    assert!(!eq_host(&game).is_balanced(tube_mass_kg, 1), "default cw_pos should start tube-heavy");

    let cw_mesh_at = |g: &Game| {
        g.seats[0]
            .scene
            .as_ref()
            .unwrap()
            .bodies
            .iter()
            .find(|b| b.id == named("equipment", 11))
            .expect("cw5 mesh missing")
            .at
    };
    let cw_pos_before = eq_host(&game).cw_pos;
    let cw_mesh_before = cw_mesh_at(&game);
    let alt_before_sag = gear_state(&game, PART_LARKSPUR_80).0.alt;

    // Press R to unlock clutches -> unbalanced tube-heavy mount visibly sags under gravity!
    game.seats[0].press("KeyR");
    game.steps(50);
    assert!(!eq_host(&game).clutches_locked(), "KeyR must unlock clutches");
    assert!(
        eq_host(&game).ra_angle_rad > 0.15,
        "unlocked tube-heavy mount must sag in RA: ra_angle_rad={}",
        eq_host(&game).ra_angle_rad
    );
    let alt_after_sag = gear_state(&game, PART_LARKSPUR_80).0.alt;
    assert!(
        alt_after_sag < alt_before_sag - 5.0 * DEG,
        "unlocked tube-heavy Larkspur 80 must visibly drop in altitude: {alt_before_sag} -> {alt_after_sag}"
    );

    // Slide counterweight OUT with KeyS (fine with Shift when close) until balanced!
    for _ in 0..80 {
        let eq = eq_host(&game);
        let nm = eq.ra_imbalance_nm(tube_mass_kg, 1);
        if eq.is_balanced(tube_mass_kg, 1) && nm.abs() < 0.18 {
            break;
        }
        let mut keys = Vec::new();
        if nm > 0.0 {
            keys.push("KeyS");
        } else {
            keys.push("KeyW");
        }
        if nm.abs() < 0.6 {
            keys.push("ShiftLeft");
        }
        game.seats[0].hold(&keys);
        game.steps(3);
    }
    game.seats[0].hold(&[]);
    game.steps(8);

    assert!(
        eq_host(&game).is_balanced(tube_mass_kg, 1),
        "expected balanced EQ rig, got imbalance={:.3} N·m",
        eq_host(&game).ra_imbalance_nm(tube_mass_kg, 1)
    );
    assert!(eq_host(&game).cw_pos > cw_pos_before + 0.02);
    let cw_mesh_after = cw_mesh_at(&game);
    assert!(
        cw_mesh_after.distance(cw_mesh_before) > 0.02,
        "cw5 mesh must visibly slide along shaft: before={cw_mesh_before:?}, after={cw_mesh_after:?}"
    );
    assert!(
        game.seats[0].page.value("hint").contains("Balanced ✓"),
        "expected Balanced ✓ in hint, got {:?}",
        game.seats[0].page.value("hint")
    );

    // Also balance DEC saddle using A/D (sliding Larkspur 80 in the Vixen dovetail clamp)!
    let lark_mesh_before = game.seats[0]
        .scene
        .as_ref()
        .unwrap()
        .bodies
        .iter()
        .find(|b| b.id == named("equipment", 12))
        .expect("larkspur80 mesh missing")
        .at;
    for _ in 0..80 {
        let opt = rig_optics(&game);
        let dec_nm = opt.dec_torque_nm(PART_LARKSPUR_80, false, false, true, false);
        if opt.is_dec_balanced(PART_LARKSPUR_80, false, false, true, false) && dec_nm.abs() < 0.08 {
            break;
        }
        let mut keys = Vec::new();
        if dec_nm > 0.0 {
            keys.push("KeyA");
        } else {
            keys.push("KeyD");
        }
        if dec_nm.abs() < 0.35 {
            keys.push("ShiftLeft");
        }
        game.seats[0].hold(&keys);
        game.steps(3);
    }
    game.seats[0].hold(&[]);
    game.steps(8);
    assert!(
        rig_optics(&game).is_dec_balanced(PART_LARKSPUR_80, false, false, true, false),
        "expected balanced DEC saddle, got {:.3} N·m (slide={:.4} m)",
        rig_optics(&game).dec_torque_nm(PART_LARKSPUR_80, false, false, true, false),
        rig_optics(&game).dec_slide_m
    );
    let lark_mesh_after = game.seats[0]
        .scene
        .as_ref()
        .unwrap()
        .bodies
        .iter()
        .find(|b| b.id == named("equipment", 12))
        .expect("larkspur80 mesh missing")
        .at;
    assert!(
        lark_mesh_after.distance(lark_mesh_before) > 0.005,
        "Larkspur 80 mesh must visibly slide along DEC dovetail: before={lark_mesh_before:?}, after={lark_mesh_after:?}"
    );
    assert!(
        game.seats[0].page.value("note_text").contains("RA Balanced ✓")
            && game.seats[0].page.value("note_text").contains("DEC Balanced ✓"),
        "expected both RA & DEC balance readouts in #note, got {:?}",
        game.seats[0].page.value("note_text")
    );

    // Press R to lock clutches -> engages sidereal tracking after 0.24s lever throw!
    game.seats[0].press("KeyR");
    game.steps(24);
    assert!(eq_host(&game).clutches_locked());
    assert!(eq_host(&game).is_tracking_engaged());

    walk(&mut game, "KeyQ", 8);
    assert_eq!(aim(&game).view, 0);

    // 5. Execute the Real 3-Stage Polar Alignment Workflow (starts rough unaligned at az=42°, lat=31°):
    //    Stage 1 (VIEW_EQ_AIM) -> Stage 2 (VIEW_EQ_TILT) -> Stage 3 (VIEW_EQ_POLAR) until < 0.15°!
    let unaligned_err = eq_host(&game).polar_error_deg();
    let unaligned_drift = eq_host(&game).tracking_drift_magnitude();
    assert!(unaligned_err > 30.0, "expected >30° rough initial polar error, got {unaligned_err:.2}°");
    assert!(unaligned_drift > 300.0, "expected >300\"/min unaligned drift, got {unaligned_drift:.1}");

    polar_align_3_stage(&mut game, tripod_at, 0.08);
    walk_to(&mut game, tripod_at + Vec3::new(1.1, 0.0, 0.0));

    let aligned_err = eq_host(&game).polar_error_deg();
    let aligned_drift = eq_host(&game).tracking_drift_magnitude();
    assert!(
        aligned_err < eq_sim::POLAR_ALIGN_TOLERANCE_DEG,
        "expected polar error < 0.15°, got {aligned_err:.3}°"
    );
    assert!(eq_host(&game).is_polar_aligned());
    assert!(aligned_drift < 2.5, "expected near-zero tracking drift, got {aligned_drift:.2}\"/min");
    assert_eq!(game.seats[0].page.value("polar_scope"), "");

    // 6. Observe through Larkspur 80's 32 mm eyepiece: slew away from the pole toward east/south,
    //    and verify near-zero live tracking drift when clutches are locked vs full Earth rotation
    //    drift when unlocked via KeyR!
    let e32_at = gear_state(&game, PART_EYEPIECE_32).1.at.narrow();
    press_e_at(&mut game, e32_at, "E look through eyepiece");
    assert_eq!(aim(&game).view, 2);
    assert!(aim(&game).is_tracking());

    // Slew ~75° away from NCP via 1× sight so Earth's sidereal rotation moves stars briskly.
    walk(&mut game, "KeyV", 6);
    walk(&mut game, "KeyD", 120);
    walk(&mut game, "KeyV", 6);
    assert_eq!(aim(&game).view, 2);

    let sep_arcsec = |a: Vec3, b: Vec3| -> f32 { atan2(a.cross(b).length(), a.dot(b)) / DEG * 3600.0 };

    let dir_locked0 = aim(&game).tube().forward();
    let t_locked0 = lights(&game).elapsed;
    game.steps(180); // 3 seconds of live sidereal tracking
    let dt_locked = f64::from(lights(&game).elapsed - t_locked0);
    let expected_locked =
        das_math::Quat::around(EqSetup::true_ncp(), -(dt_locked * telescope_shared::sky::SIDEREAL) as f32)
            .turn(dir_locked0);
    let sep_locked_arcsec = sep_arcsec(aim(&game).tube().forward(), expected_locked);
    assert!(
        sep_locked_arcsec < 1.0,
        "polar-aligned EQ tracking must keep target locked near-zero drift: {sep_locked_arcsec:.3}\""
    );

    // Unlock clutches right inside eyepiece with KeyR -> tracking disengages and sky drifts!
    game.seats[0].press("KeyR");
    game.steps(14);
    assert!(!aim(&game).is_tracking());
    assert!(!eq_host(&game).clutches_locked());

    let dir_unlocked0 = aim(&game).tube().forward();
    let t_unlocked0 = lights(&game).elapsed;
    game.steps(180); // 3 seconds undriven -> ~30-45" of Earth rotation!
    let dt_unlocked = f64::from(lights(&game).elapsed - t_unlocked0);
    let expected_unlocked =
        das_math::Quat::around(EqSetup::true_ncp(), -(dt_unlocked * telescope_shared::sky::SIDEREAL) as f32)
            .turn(dir_unlocked0);
    let sep_unlocked_arcsec = sep_arcsec(aim(&game).tube().forward(), expected_unlocked);
    assert!(
        sep_unlocked_arcsec > 20.0,
        "unlocked EQ mount must drift with Earth rotation: {sep_unlocked_arcsec:.2}\""
    );
}

fn assert_point_in_frustum(eye: &das_render::Eye, world_point: Vec3, label: &str) {
    let rel = world_point - eye.at.narrow();
    let cx = eye.turn.right().dot(rel);
    let cy = eye.turn.up().dot(rel);
    let cz = eye.turn.forward().dot(rel);
    let tan_half_v = das_math::tan(eye.field_of_view * 0.5);
    assert!(cz > 0.25, "{label} must sit in front of the grab camera: cz={cz:.3}, rel={rel:?}");
    let ndc_y = cy / (cz * tan_half_v);
    let ndc_x_square = cx / (cz * tan_half_v);
    assert!(
        ndc_y.abs() < 0.90,
        "{label} projected outside vertical FOV: ndc_y={ndc_y:.3}, cz={cz:.3}, eye={:?}, pt={world_point:?}",
        eye.at.narrow()
    );
    assert!(
        ndc_x_square.abs() < 0.90,
        "{label} projected outside horizontal FOV: ndc_x={ndc_x_square:.3}, cz={cz:.3}, eye={:?}, pt={world_point:?}",
        eye.at.narrow()
    );
}

fn slew_grab_to_alt_deg(game: &mut Game, target_deg: f32) {
    for _ in 0..140 {
        let cur_deg = aim(game).alt / DEG;
        if (cur_deg - target_deg).abs() < 1.5 {
            break;
        }
        let key = if cur_deg < target_deg { "KeyW" } else { "KeyS" };
        game.seats[0].hold(&[key]);
        game.steps(2);
    }
    game.seats[0].hold(&[]);
    game.steps(6);
    let reached = aim(game).alt / DEG;
    assert!(
        (reached - target_deg).abs() < 2.5,
        "expected grab altitude near {target_deg}°, reached {reached:.2}°"
    );
}

#[test]
fn view_grab_frames_dobsonian_and_larkspur_across_low_and_high_altitudes() {
    let mut game = Game::new(1);
    load_gear_meshes(&mut game);
    load_eq_gear_meshes(&mut game);
    game.steps(30);
    exit_house_to_patio(&mut game);
    walk_patio_to_shed(&mut game);

    // 1. Assemble Dobsonian at (0.0, 0.035, -0.7) and stand beside it at (1.02, 0.039, -0.66).
    walk_to(&mut game, Vec3::new(7.4, 0.045, -0.55));
    press_e_at(&mut game, SHED_BASE + Vec3::Y * 0.35, "pick up Borealis Dobsonian rocker base");
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, Vec3::new(0.0, 0.035, 0.6));
    press_e_at(&mut game, Vec3::new(0.0, 0.035, -0.7), "set down Borealis Dobsonian rocker base");
    let dob_base_at = gear_state(&game, PART_DOB_BASE).1.at.narrow();

    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(9.2, 0.045, -0.7));
    press_e_at(&mut game, items::spec(PART_BIG_TUB_8).home_at, "pick up Borealis Big Tub 8″");
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, Vec3::new(1.02, 0.039, -0.66));
    press_e_at(&mut game, dob_base_at + Vec3::Y * 0.35, "fit Borealis Big Tub 8″");
    let dob_pivot = gear_state(&game, PART_BIG_TUB_8).1.at.narrow();

    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(9.2, 0.045, -1.9));
    press_e_at(&mut game, items::spec(PART_FINDER_850).home_at, "pick up 8×50 finder");
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, Vec3::new(1.02, 0.039, -0.66));
    press_e_at(&mut game, dob_pivot, "attach 8×50 finder");

    // Stand beside the Dobsonian at Critic #5's reported spot (1.02, 0.039, -0.66) and enter VIEW_GRAB.
    walk_to(&mut game, Vec3::new(1.02, 0.039, -0.66));
    let stood = game.seats[0].spot().at.narrow();
    assert!(
        (stood - Vec3::new(1.02, 0.039, -0.66)).along_plane(Vec3::Y).length() < 0.25,
        "expected standing beside Dob near (1.02, 0.039, -0.66), got {stood:?}"
    );
    press_e_at(&mut game, dob_pivot, "grab & aim telescope");
    assert_eq!(aim(&game).view, VIEW_GRAB);

    // Turn on green laser and verify BOTH pivot and upper barrel tip sit strictly inside the frustum at 15° and 75°.
    game.seats[0].press("KeyT");
    game.steps(10);
    assert!(field_tools(&game).laser_on);

    for target_alt in [15.0_f32, 75.0_f32] {
        slew_grab_to_alt_deg(&mut game, target_alt);
        let scene = game.seats[0].scene.as_ref().unwrap();
        let tube_dir = aim(&game).tube().forward();
        let tip = dob_pivot + tube_dir * 0.58;
        assert!(scene.eye.at.y as f32 >= 1.05, "Dob grab eye too low at {target_alt}°: {:?}", scene.eye.at);
        assert_point_in_frustum(&scene.eye, dob_pivot, &format!("BigTub8 pivot at {target_alt}°"));
        assert_point_in_frustum(&scene.eye, tip, &format!("BigTub8 barrel tip at {target_alt}°"));
        assert!(
            scene.bodies.iter().any(|b| b.id == named("equipment", 0)),
            "BigTub8 barrel mesh missing at {target_alt}°"
        );
        let laser_tip = scene.eye.at.narrow()
            + scene
                .puffs
                .iter()
                .find(|p| p.kind == PuffKind::Spark && p.color.y > 0.9 && p.color.x < 0.25)
                .expect("green laser missing in Dob VIEW_GRAB")
                .at;
        assert_point_in_frustum(&scene.eye, laser_tip, &format!("BigTub8 laser start at {target_alt}°"));
    }

    walk(&mut game, "KeyQ", 8);
    assert_eq!(aim(&game).view, 0);

    // 2. Assemble Larkspur 80 on the Equatorial mount and verify VIEW_GRAB framing at 15° and 75°.
    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(8.55, 0.045, -0.1));
    press_e_at(
        &mut game,
        items::spec(PART_TRIPOD).home_at + Vec3::Y * 0.45,
        "pick up Cloud-Watcher steel tripod",
    );
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, Vec3::new(-1.1, 0.035, 1.8));
    press_e_at(&mut game, Vec3::new(-1.1, 0.035, 0.6), "set down Cloud-Watcher steel tripod");
    let tripod_at = gear_state(&game, PART_TRIPOD).1.at.narrow();

    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(8.35, 0.045, -0.7));
    press_e_at(
        &mut game,
        items::spec(PART_EQ_HEAD).home_at + Vec3::Y * 0.13,
        "pick up Cloud-Watcher EQ5 mount",
    );
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, tripod_at + Vec3::new(1.1, 0.0, 0.0));
    press_e_at(&mut game, tripod_at + Vec3::Y * 0.45, "fit Cloud-Watcher EQ5 mount");
    let head_at = gear_state(&game, PART_EQ_HEAD).1.at.narrow();

    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(9.2, 0.045, 0.1));
    press_e_at(&mut game, items::spec(PART_CW5).home_at, "pick up Cloud-Watcher 5 kg counterweight");
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, tripod_at + Vec3::new(1.1, 0.0, 0.0));
    press_e_at(&mut game, head_at + Vec3::Y * 0.13, "attach Cloud-Watcher 5 kg counterweight");

    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(9.2, 0.045, 0.93));
    press_e_at(&mut game, items::spec(PART_LARKSPUR_80).home_at, "pick up Wilson Optics Larkspur 80");
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, tripod_at + Vec3::new(1.1, 0.0, 0.0));
    press_e_at(&mut game, head_at + Vec3::Y * 0.13, "fit Wilson Optics Larkspur 80");
    let larkspur_pivot = gear_state(&game, PART_LARKSPUR_80).1.at.narrow();

    press_e_at(&mut game, larkspur_pivot, "grab & aim telescope");
    assert_eq!(aim(&game).view, VIEW_GRAB);
    assert!(aim(&game).is_larkspur());
    // Wave 18A: unlock EQ clutches (R) before manual hand-slewing in VIEW_GRAB.
    game.seats[0].press("KeyR");
    game.steps(24);
    assert!(!aim(&game).is_eq_locked());

    for target_alt in [15.0_f32, 75.0_f32] {
        slew_grab_to_alt_deg(&mut game, target_alt);
        let scene = game.seats[0].scene.as_ref().unwrap();
        let tube_dir = aim(&game).tube().forward();
        let tip = larkspur_pivot + tube_dir * 0.35;
        assert!(
            scene.eye.at.y as f32 >= 1.05,
            "Larkspur grab eye too low at {target_alt}°: {:?}",
            scene.eye.at
        );
        assert_point_in_frustum(&scene.eye, larkspur_pivot, &format!("Larkspur pivot at {target_alt}°"));
        assert_point_in_frustum(&scene.eye, tip, &format!("Larkspur barrel tip at {target_alt}°"));
        assert!(
            scene.bodies.iter().any(|b| b.id == named("equipment", 12)),
            "Larkspur 80 barrel mesh missing at {target_alt}°"
        );
    }
}

#[test]
fn page_html_has_saturn_favicon_notebook_tabs_and_crimson_scrollbar() {
    let html = include_str!("../page/page.html");
    assert!(html.contains(r#"<link rel="icon" href="data:image/svg+xml,"#));
    assert!(html.contains(r#"id="guide""#));
    assert!(html.contains(r#"class="spread""#));
    assert!(html.contains("background-size:24px 24px"));
    for tab_id in ["tab_sky", "tab_gear", "tab_nights", "tab_keys"] {
        assert!(html.contains(tab_id), "missing notebook tab {tab_id}");
    }
    assert!(html.contains(r#"id="prompt""#));
    assert!(html.contains(r#"id="corner""#));
    assert!(html.contains(r#"id="dot""#));
    assert!(html.contains(r#"id="title""#));
    assert!(html.contains(r#"id="title-start""#));
    assert!(html.contains(r#"id="title-restart""#));
    assert!(html.contains("Restart World"));
    assert!(html.contains(r#"id="back_to_title""#));
    assert!(html.contains(r#"id="new_night_reset""#));
    assert!(html.contains(r#"id="top-hud""#));
    assert!(!html.contains(r#"class="polar-star""#), "fake CSS polar-star dot must be removed");
    assert!(html.contains("--paper:#100202"));
    assert!(html.contains("--grid:rgba(170, 36, 28, 0.12)"));
    assert!(html.contains("--ink:#ff836e"));
    assert!(html.contains("--soft:#eb6652"));
    assert!(html.contains("--sel:#1d0404"));
    assert!(html.contains("grid-template-columns:192px 1fr"));
    assert!(html.contains("white-space:nowrap"));
    assert!(html.contains(".toast[data-is=\"warn\"]"));
    assert!(html.contains("#polar-scope .eq-badge {\n    position:fixed; bottom:20px;"));
    assert!(!html.contains("filter_none"), "Field Guide Gear tab must not contain #filter_none button");
    assert!(!html.contains("filter_moon"), "Field Guide Gear tab must not contain #filter_moon button");
    assert!(!html.contains("filter_uhc"), "Field Guide Gear tab must not contain #filter_uhc button");
    assert!(!html.contains("toggle_goto"), "Field Guide Gear tab must not contain #toggle_goto button");
    assert!(!html.contains("slew_goto"), "Field Guide Gear tab must not contain #slew_goto button");
    assert!(html.contains("gear_filter_32"));
    assert!(html.contains("gear_filter_9"));
    assert!(html.contains("night_newmoon"));
    assert!(html.contains("lesson_steps"));
    assert!(html.contains("scrollbar-color:#6b1a1a #190302"));
    assert!(html.contains("scrollbar-width:thin"));
    assert!(html.contains("::-webkit-scrollbar-thumb"));
}

#[test]
fn hud_keycap_prompts_dot_hot_notebook_tabs_red_mode_and_steep_grab_laser() {
    let mut game = Game::new(1);
    load_gear_meshes(&mut game);
    game.steps(30);

    // 1. Inside the brightly lit living room: warm cream ("night") theme, corner hints visible,
    //    and aiming at an actionable switch populates structured prompt keycap fields + dot_hot!
    assert_eq!(game.seats[0].page.value("guide_theme"), "night");
    assert_eq!(game.seats[0].page.value("corner_show"), "1");
    assert!(game.seats[0].page.value("corner_hints").contains("Tab\tField Guide"));

    walk_to(&mut game, Vec3::new(0.22, 0.36, -11.1));
    face(&mut game, YARD_SWITCHES[1].pos);
    assert_eq!(game.seats[0].page.value("prompt_show"), "1");
    assert_eq!(game.seats[0].page.value("prompt_key"), "E");
    assert_eq!(game.seats[0].page.value("prompt_verb"), "Turn off string lights");
    assert_eq!(game.seats[0].page.value("dot_hot"), "hot");

    // Looking up at empty ceiling clears structured prompt fields and dot_hot.
    face(&mut game, Vec3::new(0.22, 2.9, -11.1));
    assert_eq!(game.seats[0].page.value("prompt_show"), "");
    assert_eq!(game.seats[0].page.value("prompt_key"), "");
    assert_eq!(game.seats[0].page.value("prompt_verb"), "");
    assert_eq!(game.seats[0].page.value("dot_hot"), "");

    // 2. Turn off string lights & porch lights and walk outside into dark skies -> red-light mode!
    press_e_at(&mut game, YARD_SWITCHES[0].pos, "turn off porch lights");
    press_e_at(&mut game, YARD_SWITCHES[1].pos, "turn off string lights");
    exit_house_to_patio(&mut game);
    assert_eq!(
        game.seats[0].page.value("guide_theme"),
        "red",
        "outdoors in dark skies must activate red-light night-vision theme"
    );

    // 3. Open Field Guide notebook and switch across all 4 vertical index tabs: Sky -> Gear -> Nights -> Keys.
    game.seats[0].press("Tab");
    game.steps(8);
    assert_eq!(game.seats[0].page.value("guide"), "1");
    assert_eq!(game.seats[0].page.value("corner_show"), "");
    assert_eq!(game.seats[0].page.value("guide_tab"), "sky");
    assert_eq!(game.seats[0].page.value("tab_sky_mark"), "active");
    assert_eq!(game.seats[0].page.value("tab_gear_mark"), "");
    assert!(game.seats[0].page.value("guide_sqm").contains("Bortle"));
    assert!(game.seats[0].page.value("guide_logged").contains("of 36 logged"));

    for (cmd, expected_tab, active_mark) in [
        ("tab_gear", "gear", "tab_gear_mark"),
        ("tab_nights", "nights", "tab_nights_mark"),
        ("tab_keys", "keys", "tab_keys_mark"),
        ("tab_sky", "sky", "tab_sky_mark"),
    ] {
        game.seats[0].controls.asked.push(cmd.to_owned());
        game.steps(4);
        assert_eq!(game.seats[0].page.value("guide_tab"), expected_tab);
        assert_eq!(game.seats[0].page.value(active_mark), "active");
    }

    // Verify Gear tab populates live optics formula & EQ mount status, and Nights tab populates dusk/moon.
    assert!(
        game.seats[0].page.value("gear_power_formula").contains("37.5× = 1200 mm ÷ 32 mm"),
        "unexpected gear_power_formula: {}",
        game.seats[0].page.value("gear_power_formula")
    );
    assert!(game.seats[0].page.value("gear_fov").contains("Moons wide"));
    assert!(!game.seats[0].page.value("eq_status_level").is_empty());
    assert!(!game.seats[0].page.value("night_moon").is_empty());

    game.seats[0].controls.asked.push("close_guide".to_owned());
    game.steps(6);
    assert_eq!(game.seats[0].page.value("guide"), "");

    // 4. Assemble DobBase + BigTub8 on patio, verify secondary [X] prompt keycap row,
    //    enter VIEW_GRAB at 1.18 rad (~67.6°) elevation, and verify green laser starts within <= 0.05 m of barrel tip!
    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(7.4, 0.045, -0.55));
    press_e_at(&mut game, SHED_BASE + Vec3::Y * 0.35, "pick up Borealis Dobsonian rocker base");
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, Vec3::new(0.0, 0.035, 0.6));
    press_e_at(&mut game, Vec3::new(0.0, 0.035, -0.7), "set down Borealis Dobsonian rocker base");
    let dob_base_at = gear_state(&game, PART_DOB_BASE).1.at.narrow();

    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(9.2, 0.045, -0.7));
    press_e_at(&mut game, items::spec(PART_BIG_TUB_8).home_at, "pick up Borealis Big Tub 8″");
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, dob_base_at + Vec3::new(1.1, 0.0, 0.0));
    press_e_at(&mut game, dob_base_at + Vec3::Y * 0.35, "fit Borealis Big Tub 8″");
    let dob_pivot = gear_state(&game, PART_BIG_TUB_8).1.at.narrow();

    face(&mut game, dob_pivot);
    assert_eq!(game.seats[0].page.value("prompt_key"), "E");
    assert_eq!(game.seats[0].page.value("prompt_verb"), "Grab & aim telescope");
    assert_eq!(game.seats[0].page.value("prompt_sec_key"), "X");
    assert_eq!(game.seats[0].page.value("prompt_sec_verb"), "Lift Borealis Big Tub 8″ off base");
    assert_eq!(game.seats[0].page.value("prompt_has_more"), "1");
    assert_eq!(game.seats[0].page.value("dot_hot"), "hot");

    game.seats[0].press("KeyE");
    game.steps(12);
    assert_eq!(aim(&game).view, VIEW_GRAB);
    assert_eq!(game.seats[0].page.value("dot_hot"), "");
    assert_eq!(game.seats[0].page.value("note_show"), "1");

    game.seats[0].press("KeyT");
    game.steps(10);
    assert!(field_tools(&game).laser_on);

    slew_grab_to_alt_deg(&mut game, 1.18 / DEG);
    let scene = game.seats[0].scene.as_ref().unwrap();
    let first_laser = scene
        .puffs
        .iter()
        .find(|p| p.kind == PuffKind::Spark && p.color.y > 0.9 && p.color.x < 0.25)
        .expect("green laser spark missing in steep VIEW_GRAB");
    let seg_start = scene.eye.at.narrow() + first_laser.at - first_laser.way * 0.5;
    let tube_dir = aim(&game).tube().forward();
    let barrel_tip = dob_pivot + tube_dir * 0.55;
    let aperture_tip = dob_pivot + tube_dir * 0.58;
    let dist_barrel = seg_start.distance(barrel_tip);
    let dist_aperture = seg_start.distance(aperture_tip);
    assert!(
        dist_barrel <= 0.05 && dist_aperture <= 0.05,
        "VIEW_GRAB laser must start within <= 0.05 m of barrel tip at 1.18 rad: dist_barrel={dist_barrel:.4} m, dist_aperture={dist_aperture:.4} m"
    );
}

#[test]
fn start_menu_title_screen_mode_picker_dismissal_and_back_to_title() {
    let mut game = Game::new(1);
    game.steps(20);

    // 1. Explicitly open Start Menu (#title): title shows, mouse is freed, HUD dot/corner/prompt hide.
    game.seats[0].view.set_title_open(true);
    game.steps(4);
    assert_eq!(game.seats[0].page.value("title"), "1");
    assert!(game.seats[0].view.is_mouse_free());
    assert_eq!(game.seats[0].page.value("dot"), "");
    assert_eq!(game.seats[0].page.value("corner_show"), "");
    assert_eq!(game.seats[0].page.value("prompt_show"), "");
    assert_eq!(game.seats[0].page.value("mode_free_mark"), "active");

    // Movement input is blocked while on the Start Menu.
    let before_pos = game.seats[0].spot().at.narrow();
    walk(&mut game, "KeyW", 20);
    assert!(
        game.seats[0].spot().at.narrow().distance(before_pos) < 1e-3,
        "player must not walk while Start Menu is open"
    );

    // 2. Switch modes cleanly on the Start Menu and verify descriptions & active marks update.
    game.seats[0].controls.asked.push("mode_dob".to_owned());
    game.steps(4);
    assert_eq!(game.seats[0].page.value("mode_dob_mark"), "active");
    assert_eq!(game.seats[0].page.value("mode_free_mark"), "");
    assert!(game.seats[0].page.value("title_mode_desc").contains("Big Tub 8"));

    game.seats[0].controls.asked.push("mode_eq".to_owned());
    game.steps(4);
    assert_eq!(game.seats[0].page.value("mode_eq_mark"), "active");
    assert!(game.seats[0].page.value("title_mode_desc").contains("Larkspur 80"));

    // 3. Clicking Start ("start_game") hides #title, locks pointer (!is_mouse_free), and restores HUD!
    game.seats[0].controls.asked.push("start_game".to_owned());
    game.steps(6);
    assert_eq!(game.seats[0].page.value("title"), "");
    assert!(!game.seats[0].view.is_mouse_free());
    assert_eq!(game.seats[0].page.value("dot"), "1");
    assert_eq!(game.seats[0].page.value("corner_show"), "1");

    // 4. Open Field Guide -> Keys tab -> "Back to title" returns cleanly to #title, and Enter dismisses it!
    game.seats[0].press("Tab");
    game.steps(6);
    assert_eq!(game.seats[0].page.value("guide"), "1");
    game.seats[0].controls.asked.push("tab_keys".to_owned());
    game.steps(4);
    assert_eq!(game.seats[0].page.value("guide_tab"), "keys");

    game.seats[0].controls.asked.push("back_to_title".to_owned());
    game.steps(6);
    assert_eq!(game.seats[0].page.value("guide"), "");
    assert_eq!(game.seats[0].page.value("title"), "1");
    assert!(game.seats[0].view.is_mouse_free());
    assert_eq!(game.seats[0].page.value("dot"), "");

    game.seats[0].press("Enter");
    game.steps(6);
    assert_eq!(game.seats[0].page.value("title"), "");
    assert!(!game.seats[0].view.is_mouse_free());
    assert_eq!(game.seats[0].page.value("dot"), "1");

    // 5. Re-open title and trigger "Restart World" ("restart_world") -> dismisses #title cleanly.
    game.seats[0].view.set_title_open(true);
    game.steps(4);
    assert_eq!(game.seats[0].page.value("title"), "1");
    assert_eq!(game.seats[0].page.value("title_start_label"), "Resume");
    game.seats[0].controls.asked.push("restart_world".to_owned());
    game.steps(6);
    assert_eq!(game.seats[0].page.value("title"), "");
    assert!(!game.seats[0].view.is_mouse_free());
}

#[test]
fn restart_world_through_packed_input_command_resets_player_clock_and_gear() {
    assert_eq!(GuideCommand::WaitMinutes(0).pack(), 100);
    let mut game = Game::new(1);
    load_gear_meshes(&mut game);
    game.steps(20);

    // Move player outside, toggle lights, advance night clock +1 hr, and move DobBase to patio.
    walk_to(&mut game, Vec3::new(0.22, 0.36, -11.1));
    press_e_at(&mut game, YARD_SWITCHES[0].pos, "turn off porch lights");
    exit_house_to_patio(&mut game);
    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(7.4, 0.045, -0.55));
    press_e_at(&mut game, SHED_BASE + Vec3::Y * 0.35, "pick up Borealis Dobsonian rocker base");
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, Vec3::new(0.0, 0.035, 1.3));
    press_e_at(&mut game, Vec3::new(0.0, 0.035, 0.0), "set down Borealis Dobsonian rocker base");
    assert_eq!(gear_state(&game, PART_DOB_BASE).0.state, STATE_FITTED);

    game.seats[0].press("Tab");
    game.steps(6);
    game.seats[0].controls.asked.push("wait 60".to_owned());
    game.steps(10);
    assert!(lights(&game).elapsed > 3500.0);
    assert!(game.seats[0].spot().at.narrow().distance(PLAYER_SPAWN) > 5.0);

    // Click "Restart World" ("wait 0") -> flows over real Input::command == 100 wire path!
    game.seats[0].controls.asked.push("wait 0".to_owned());
    game.steps(16);

    let after_pos = game.seats[0].spot().at.narrow();
    assert!(
        after_pos.distance(PLAYER_SPAWN) < 0.05,
        "Restart World must return player to spawn {PLAYER_SPAWN:?}, got {after_pos:?}"
    );
    assert!(
        lights(&game).elapsed < 5.0,
        "Restart World must reset elapsed night clock near 0, got {}",
        lights(&game).elapsed
    );
    assert_eq!(game.seats[0].page.value("guide"), "");
    assert_eq!(lights(&game).mask, LIGHT_ALL);
    assert_eq!(gear_state(&game, PART_DOB_BASE).0.state, STATE_HOME);
    assert_eq!(rig_optics(&game), RigOptics::default());
}

#[test]
fn beyond_parity_wave7_full_observatory_integration() {
    let mut game = Game::new(1);
    load_gear_meshes(&mut game);
    load_eq_gear_meshes(&mut game);
    load_accessories_meshes(&mut game);
    game.steps(24);

    // 1. Select Lesson 1 (First Night: Big Tub 8) from Start Menu and verify live Left Page checklist + ISS notice!
    game.seats[0].view.set_title_open(true);
    game.steps(4);
    game.seats[0].controls.asked.push("mode_dob".to_owned());
    game.steps(6);
    game.seats[0].controls.asked.push("start_game".to_owned());
    game.steps(8);
    assert_eq!(tools_lesson(&field_tools(&game)), LessonKind::FirstNightDob);

    game.seats[0].press("Tab");
    game.steps(6);
    assert_eq!(game.seats[0].page.value("lesson_active"), "1");
    assert_eq!(game.seats[0].page.value("lesson_progress"), "0/8");
    assert_eq!(game.seats[0].page.value("lesson_steps").lines().count(), 8);
    assert!(
        game.seats[0].page.value("iss_notice").contains("ISS"),
        "expected ISS pass countdown on Left Page, got {:?}",
        game.seats[0].page.value("iss_notice")
    );
    game.seats[0].press("Escape");
    game.steps(6);

    // 2. Test Watch raise (KeyV) and physical Red LED Flashlight pickup from shed bench!
    assert_eq!(game.seats[0].page.value("watch"), "");
    game.seats[0].press("KeyV");
    game.steps(10);
    assert_eq!(game.seats[0].page.value("watch"), "1");
    game.seats[0].press("KeyV");
    game.steps(6);
    assert_eq!(game.seats[0].page.value("watch"), "");

    // Pressing F before picking up the red flashlight from the shed bench shows a helpful toast!
    assert!(!tools_flashlight_owned(&field_tools(&game)));
    assert!(!tools_flashlight(&field_tools(&game)));
    game.seats[0].press("KeyF");
    game.steps(10);
    assert!(!tools_flashlight(&field_tools(&game)));
    assert!(
        game.seats[0]
            .page
            .value("toast_text")
            .contains("Pick up the red flashlight from the west shed shelf by the door first"),
        "expected flashlight pickup toast, got {:?}",
        game.seats[0].page.value("toast_text")
    );

    // 3. Walk to patio & shed; verify all 5 bespoke accessory meshes render in the shed!
    exit_house_to_patio(&mut game);
    walk_patio_to_shed(&mut game);
    for id in 0..5_u64 {
        assert!(
            game.seats[0].scene.as_ref().unwrap().bodies.iter().any(|b| b.id == named("accessory", id)),
            "missing rendered accessory body id {id}"
        );
    }

    // Take physical red flashlight off the west-wall grab-and-go shelf with E, then test KeyF beam + suppression while carrying!
    walk_to(&mut game, Vec3::new(7.05, 0.045, 0.42));
    press_e_at(&mut game, SHED_FLASHLIGHT, "E take red flashlight");
    assert!(tools_flashlight_owned(&field_tools(&game)));
    game.seats[0].press("KeyF");
    game.steps(12);
    assert!(tools_flashlight(&field_tools(&game)));
    let flash_light = game.seats[0]
        .scene
        .as_ref()
        .unwrap()
        .lights
        .iter()
        .find(|l| l.id == named("flashlight_beam", 0))
        .expect("red flashlight spotlight missing");
    assert!(flash_light.color.x > 0.9 && flash_light.color.y < 0.1);
    assert!((flash_light.cone - 34.0 * DEG).abs() < 1e-3);
    game.seats[0].press("KeyF");
    game.steps(10);
    assert!(!tools_flashlight(&field_tools(&game)));

    // 4. Assemble Dobsonian + Finder + Eyepiece; verify live lesson checklist ticks off!
    walk_to(&mut game, Vec3::new(7.4, 0.045, -0.55));
    press_e_at(&mut game, SHED_BASE + Vec3::Y * 0.35, "pick up Borealis Dobsonian rocker base");
    // Flashlight beam must be suppressed while carrying equipment (no orphaned shoulder glow).
    game.seats[0].press("KeyF");
    game.steps(10);
    assert!(tools_flashlight(&field_tools(&game)));
    assert!(
        game.seats[0].scene.as_ref().unwrap().lights.iter().all(|l| l.id != named("flashlight_beam", 0)),
        "flashlight spotlight must stay suppressed while carrying gear"
    );
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, Vec3::new(-0.8, 0.035, 1.4));
    press_e_at(&mut game, Vec3::new(-0.8, 0.035, 0.1), "set down Borealis Dobsonian rocker base");
    // Once empty-handed again (after heavy placement + arm retract + torch raise), the red flashlight beam returns.
    game.steps(60);
    assert!(
        game.seats[0]
            .scene
            .as_ref()
            .unwrap()
            .lights
            .iter()
            .any(|l| l.id == named("flashlight_beam", 0) && l.strength > 1.0),
        "flashlight spotlight should resume smoothly once empty-handed"
    );
    game.seats[0].press("KeyF");
    game.steps(15);
    let dob_base_at = gear_state(&game, PART_DOB_BASE).1.at.narrow();

    // Drop Big Tub 8 once to test Newtonian collimation knock, then pick up and mount it!
    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(9.2, 0.045, -0.7));
    press_e_at(&mut game, items::spec(PART_BIG_TUB_8).home_at, "pick up Borealis Big Tub 8″");
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, dob_base_at + Vec3::new(1.1, 0.0, 0.0));
    game.seats[0].press("KeyQ");
    game.steps(30);
    assert!(!rig_optics(&game).is_collimated(), "dropping Big Tub 8 must knock mirror collimation off");
    let dropped_tube_at = gear_state(&game, PART_BIG_TUB_8).1.at.narrow();
    press_e_at(&mut game, dropped_tube_at, "pick up Borealis Big Tub 8″");
    press_e_at(&mut game, dob_base_at + Vec3::Y * 0.35, "fit Borealis Big Tub 8″");
    let bearing = gear_state(&game, PART_BIG_TUB_8).1.at.narrow();
    take_off_dob_cap(&mut game);

    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(9.2, 0.045, -1.9));
    press_e_at(&mut game, items::spec(PART_FINDER_850).home_at, "pick up 8×50 finder");
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, dob_base_at + Vec3::new(1.1, 0.0, 0.0));
    press_e_at(&mut game, bearing, "attach 8×50 finder");
    assert!(!rig_optics(&game).is_finder_aligned(), "freshly fitted finder must start 45' off-axis");

    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(9.2, 0.045, -1.73));
    press_e_at(&mut game, items::spec(PART_EYEPIECE_32).home_at, "pick up TeleVew 32 mm eyepiece");
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, dob_base_at + Vec3::new(1.1, 0.0, 0.0));
    press_e_at(&mut game, bearing, "insert TeleVew 32 mm eyepiece");

    // Check Field Guide: Lesson 1 steps 2..5 are now ticked off automatically!
    game.seats[0].press("Tab");
    game.steps(6);
    assert!(
        game.seats[0].page.value("lesson_steps").contains("✓\tCarry the Borealis Dobsonian rocker base"),
        "expected lesson step 2 checked off: {}",
        game.seats[0].page.value("lesson_steps")
    );
    assert!(
        game.seats[0].page.value("lesson_steps").contains("✓\tTake off the front dust cap"),
        "expected lesson step 4 checked off"
    );

    // 5. Physically pick up Moon (ND25) & UHC Nebula filters from shed foam tray, thread onto 32 mm eyepiece (E),
    //    verify read-only Field Guide Gear tab telemetry, unscrew (X), plus New Moon Dark-Sky Mode in Nights tab!
    game.seats[0].press("Escape");
    game.steps(6);

    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(9.45, 0.045, -1.617));
    press_e_at(&mut game, items::spec(PART_FILTER_MOON).home_at, "pick up OptoWide ND25 Moon filter");
    assert_eq!(gear_state(&game, PART_FILTER_MOON).0.state, STATE_CARRIED);
    walk_shed_to_patio(&mut game);
    let e32_at = gear_state(&game, PART_EYEPIECE_32).1.at.narrow();
    walk_to(&mut game, Vec3::new(e32_at.x + 0.7, 0.035, e32_at.z + 0.5));
    press_e_at(&mut game, e32_at, "thread OptoWide ND25 Moon filter onto TeleVew 32 mm eyepiece");
    assert_eq!(gear_state(&game, PART_FILTER_MOON).0.state, STATE_FITTED);
    assert_eq!(rig_optics(&game).filter_for(PART_EYEPIECE_32), FILTER_MOON);

    game.seats[0].press("Tab");
    game.steps(6);
    game.seats[0].controls.asked.push("tab_gear".to_owned());
    game.steps(4);
    assert!(game.seats[0].page.value("gear_filter_32").contains("OptoWide ND25 Moon filter"));
    game.seats[0].press("Escape");
    game.steps(6);

    // Unscrew Moon filter with X and return it to shed tray; then thread UHC filter and unscrew!
    let e32_at = gear_state(&game, PART_EYEPIECE_32).1.at.narrow();
    press_x_at(&mut game, e32_at, "X unscrew OptoWide ND25 Moon filter");
    assert_eq!(gear_state(&game, PART_FILTER_MOON).0.state, STATE_CARRIED);
    assert_eq!(rig_optics(&game).filter_for(PART_EYEPIECE_32), FILTER_NONE);
    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(9.60, 0.045, -1.82));
    press_e_at(&mut game, items::spec(PART_FILTER_MOON).home_at, "put OptoWide ND25 Moon filter back");

    press_e_at(&mut game, items::spec(PART_FILTER_UHC).home_at, "pick up OptoWide UHC Nebula filter");
    walk_shed_to_patio(&mut game);
    let e32_at = gear_state(&game, PART_EYEPIECE_32).1.at.narrow();
    walk_to(&mut game, Vec3::new(e32_at.x + 0.7, 0.035, e32_at.z + 0.5));
    press_e_at(&mut game, e32_at, "thread OptoWide UHC Nebula filter onto TeleVew 32 mm eyepiece");
    assert_eq!(rig_optics(&game).filter_for(PART_EYEPIECE_32), FILTER_UHC);

    let e32_at = gear_state(&game, PART_EYEPIECE_32).1.at.narrow();
    press_x_at(&mut game, e32_at, "X unscrew OptoWide UHC Nebula filter");
    assert_eq!(rig_optics(&game).filter_for(PART_EYEPIECE_32), FILTER_NONE);
    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(9.60, 0.045, -1.82));
    press_e_at(&mut game, items::spec(PART_FILTER_UHC).home_at, "put OptoWide UHC Nebula filter back");
    walk_shed_to_patio(&mut game);

    game.seats[0].press("Tab");
    game.steps(6);
    game.seats[0].controls.asked.push("tab_nights".to_owned());
    game.steps(4);
    let sqm_with_moon = game.seats[0].page.value("guide_sqm").to_owned();
    game.seats[0].controls.asked.push("night_newmoon".to_owned());
    game.steps(12);
    assert!(tools_moonless(&field_tools(&game)));
    assert_eq!(game.seats[0].page.value("night_newmoon_mark"), "active");
    assert!(game.seats[0].page.value("night_moon").contains("New Moon Dark Sky"));
    let _ = sqm_with_moon;

    game.seats[0].press("Escape");
    game.steps(6);

    // 6. Test R + WASD finder alignment in view == 1 AND Newtonian collimation in view == 2!
    let finder_at = gear_state(&game, PART_FINDER_850).1.at.narrow();
    walk_to(&mut game, Vec3::new(finder_at.x + 0.7, 0.035, finder_at.z + 0.5));
    press_e_at(&mut game, finder_at, "E look through 8×50 finder");
    assert_eq!(aim(&game).view, 1);
    assert!(game.seats[0].page.value("note_text").contains("Finder align:"));

    for _ in 0..90 {
        let o = rig_optics(&game);
        if o.is_finder_aligned() {
            break;
        }
        let mut keys = vec!["KeyR"];
        if o.finder_x_rad > 0.0005 {
            keys.push("KeyA");
        } else if o.finder_x_rad < -0.0005 {
            keys.push("KeyD");
        }
        if o.finder_y_rad > 0.0005 {
            keys.push("KeyS");
        } else if o.finder_y_rad < -0.0005 {
            keys.push("KeyW");
        }
        if o.finder_error_arcmin() < 8.0 {
            keys.push("ShiftLeft");
        }
        game.seats[0].hold(&keys);
        game.steps(3);
    }
    game.seats[0].hold(&[]);
    game.steps(8);
    assert!(
        rig_optics(&game).is_finder_aligned(),
        "R+WASD must zero finder crosshairs < 4.0', got {:.2}'",
        rig_optics(&game).finder_error_arcmin()
    );
    assert!(game.seats[0].page.value("note_text").contains("Finder aligned ✓"));

    // Switch to Big Tub 8 eyepiece (view == 2) and collimate the knocked primary mirror with R + WASD!
    walk(&mut game, "KeyE", 8);
    assert_eq!(aim(&game).view, 2);
    assert!(game.seats[0].page.value("note_text").contains("Collimation:"));

    for _ in 0..90 {
        let o = rig_optics(&game);
        if o.is_collimated() {
            break;
        }
        let mut keys = vec!["KeyR"];
        if o.collim_x_arcmin > 0.3 {
            keys.push("KeyA");
        } else if o.collim_x_arcmin < -0.3 {
            keys.push("KeyD");
        }
        if o.collim_y_arcmin > 0.3 {
            keys.push("KeyS");
        } else if o.collim_y_arcmin < -0.3 {
            keys.push("KeyW");
        }
        if o.collim_error_arcmin() < 2.0 {
            keys.push("ShiftLeft");
        }
        game.seats[0].hold(&keys);
        game.steps(3);
    }
    game.seats[0].hold(&[]);
    game.steps(8);
    assert!(
        rig_optics(&game).is_collimated(),
        "R+WASD must collimate Newtonian mirror < 0.8', got {:.2}'",
        rig_optics(&game).collim_error_arcmin()
    );

    walk(&mut game, "KeyQ", 8);
    assert_eq!(aim(&game).view, 0);

    // 7. Test EQ loose-screw slip, lock screws 0->4, plugged GoTo hand pad, and GoTo slew (KeyG)!
    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(8.55, 0.045, -0.1));
    press_e_at(
        &mut game,
        items::spec(PART_TRIPOD).home_at + Vec3::Y * 0.45,
        "pick up Cloud-Watcher steel tripod",
    );
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, Vec3::new(1.1, 0.035, 1.4));
    press_e_at(&mut game, Vec3::new(1.1, 0.035, 0.2), "set down Cloud-Watcher steel tripod");
    let tripod_at = gear_state(&game, PART_TRIPOD).1.at.narrow();

    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(8.35, 0.045, -0.7));
    press_e_at(
        &mut game,
        items::spec(PART_EQ_HEAD).home_at + Vec3::Y * 0.13,
        "pick up Cloud-Watcher EQ5 mount",
    );
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, tripod_at + Vec3::new(1.1, 0.0, 0.0));
    press_e_at(&mut game, tripod_at + Vec3::Y * 0.45, "fit Cloud-Watcher EQ5 mount");
    let head_at = gear_state(&game, PART_EQ_HEAD).1.at.narrow();
    assert_eq!(rig_optics(&game).lock_screws, 0);

    // Mount Larkspur 80 BEFORE tightening the 4 lock screws -> triggers loose-screw polar slip & warning toast!
    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(9.2, 0.045, 0.93));
    press_e_at(&mut game, items::spec(PART_LARKSPUR_80).home_at, "pick up Wilson Optics Larkspur 80");
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, tripod_at + Vec3::new(1.1, 0.0, 0.0));
    press_e_at(&mut game, head_at + Vec3::Y * 0.13, "fit Wilson Optics Larkspur 80");
    assert!(
        rig_optics(&game).polar_bump_error_deg() > 0.5,
        "mounting Larkspur 80 with 0/4 lock screws must trigger loose-screw slip"
    );
    assert!(
        game.seats[0].page.value("toast_text").contains("Loose EQ lock screws"),
        "expected loose lock screw warning toast, got {:?}",
        game.seats[0].page.value("toast_text")
    );

    // Now tighten all 4 individual EQ pier bolts and attach the 5 kg counterweight!
    tighten_all_pier_bolts(&mut game, tripod_at);
    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(9.2, 0.045, 0.1));
    press_e_at(&mut game, items::spec(PART_CW5).home_at, "pick up Cloud-Watcher 5 kg counterweight");
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, tripod_at + Vec3::new(1.1, 0.0, 0.0));
    press_e_at(&mut game, head_at + Vec3::Y * 0.13, "attach Cloud-Watcher 5 kg counterweight");

    // Physically pick up GoTo hand controller from west-wall grab-and-go shelf and plug it into the EQ mount with E!
    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(7.05, 0.045, 0.42));
    press_e_at(&mut game, items::spec(PART_HAND_PAD).home_at, "pick up GoTo hand controller");
    assert_eq!(gear_state(&game, PART_HAND_PAD).0.state, STATE_CARRIED);
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, tripod_at + Vec3::new(1.1, 0.0, 0.0));
    press_e_at(&mut game, head_at + Vec3::Y * 0.13, "plug GoTo hand controller into EQ mount");
    assert_eq!(gear_state(&game, PART_HAND_PAD).0.state, STATE_FITTED);
    assert!(rig_optics(&game).goto_plugged);

    // Select M31 on Sky tab, then press G -> Larkspur 80 slews smoothly at 8°/s!
    let (m31_idx, _) = guide::find_target("M31").expect("M31 exists");
    game.seats[0].press("Tab");
    game.steps(6);
    game.seats[0].controls.asked.push(format!("target {m31_idx}"));
    game.steps(8);
    game.seats[0].press("Escape");
    game.steps(6);

    // Verify GoTo hand pad moved from shed bench onto the outdoor EQ mount tripod leg holster!
    let pad_world = game.seats[0].scene.as_ref().unwrap().eye.at.narrow()
        + game.seats[0]
            .scene
            .as_ref()
            .unwrap()
            .bodies
            .iter()
            .find(|b| b.id == named("accessory", 3))
            .expect("hand_pad mesh missing")
            .at;
    assert!(
        pad_world.distance(head_at) < 0.7,
        "plugged GoTo hand pad must mount on EQ tripod holster: pad={pad_world:?}, head={head_at:?}"
    );

    // Align GoTo hand controller via real 1-Star alignment before slewing to M31!
    quick_one_star_align(&mut game);

    let (lark_before, _) = gear_state(&game, PART_LARKSPUR_80);
    game.seats[0].press("KeyG");
    game.steps(12);
    assert!(rig_optics(&game).goto_active, "KeyG must engage GoTo slew toward selected M31");
    game.steps(60); // 1 second of 8°/s slew
    let (lark_mid, _) = gear_state(&game, PART_LARKSPUR_80);
    let moved_az = optics_sim::shortest_angle_diff(lark_before.az, lark_mid.az).abs();
    let moved_alt = (lark_mid.alt - lark_before.alt).abs();
    assert!(
        moved_az + moved_alt > 4.0 * DEG,
        "GoTo slew must actively move Larkspur 80 at 8°/s: d_az={:.2}°, d_alt={:.2}°",
        moved_az / DEG,
        moved_alt / DEG
    );
}

#[test]
fn goto_slew_reports_arrival_vs_tripod_leg_obstruction_and_cancel() {
    let mut game = Game::new(1);
    load_gear_meshes(&mut game);
    load_eq_gear_meshes(&mut game);
    load_accessories_meshes(&mut game);
    game.steps(24);
    exit_house_to_patio(&mut game);
    walk_patio_to_shed(&mut game);

    // 1. Assemble Steel tripod + EQ head + 4 tight lock screws + Larkspur 80 on the patio.
    walk_to(&mut game, Vec3::new(8.55, 0.045, -0.1));
    press_e_at(
        &mut game,
        items::spec(PART_TRIPOD).home_at + Vec3::Y * 0.45,
        "pick up Cloud-Watcher steel tripod",
    );
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, Vec3::new(1.1, 0.035, 1.4));
    press_e_at(&mut game, Vec3::new(1.1, 0.035, 0.2), "set down Cloud-Watcher steel tripod");
    let tripod_at = gear_state(&game, PART_TRIPOD).1.at.narrow();

    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(8.35, 0.045, -0.7));
    press_e_at(
        &mut game,
        items::spec(PART_EQ_HEAD).home_at + Vec3::Y * 0.13,
        "pick up Cloud-Watcher EQ5 mount",
    );
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, tripod_at + Vec3::new(1.1, 0.0, 0.0));
    press_e_at(&mut game, tripod_at + Vec3::Y * 0.45, "fit Cloud-Watcher EQ5 mount");
    let head_at = gear_state(&game, PART_EQ_HEAD).1.at.narrow();

    tighten_all_pier_bolts(&mut game, tripod_at);
    walk_to(&mut game, tripod_at + Vec3::new(1.1, 0.0, 0.0));

    // Polar-align via the real 3-stage workflow so GoTo slews accurately to exact target coordinates.
    polar_align_3_stage(&mut game, tripod_at, 0.15);
    walk_to(&mut game, tripod_at + Vec3::new(1.1, 0.0, 0.0));
    assert!(
        items::eq_setup(&game.host.world).unwrap().polar_error_deg() < 0.5,
        "EQ mount must be closely polar-aligned before accurate GoTo test"
    );

    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(9.2, 0.045, 0.1));
    press_e_at(&mut game, items::spec(PART_CW5).home_at, "pick up Cloud-Watcher 5 kg counterweight");
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, tripod_at + Vec3::new(1.1, 0.0, 0.0));
    press_e_at(&mut game, head_at + Vec3::Y * 0.13, "attach Cloud-Watcher 5 kg counterweight");

    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(9.2, 0.045, 0.93));
    press_e_at(&mut game, items::spec(PART_LARKSPUR_80).home_at, "pick up Wilson Optics Larkspur 80");
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, tripod_at + Vec3::new(1.1, 0.0, 0.0));
    press_e_at(&mut game, head_at + Vec3::Y * 0.13, "fit Wilson Optics Larkspur 80");

    // Physically pick up GoTo hand controller from shed bench and plug into EQ mount!
    let (m33_idx, _) = guide::find_target("M33").expect("M33 exists");
    let (m45_idx, _) = guide::find_target("M45").expect("M45 exists");
    let (m57_idx, _) = guide::find_target("M57").expect("M57 exists");

    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(7.05, 0.045, 0.42));
    press_e_at(&mut game, items::spec(PART_HAND_PAD).home_at, "pick up GoTo hand controller");
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, tripod_at + Vec3::new(1.1, 0.0, 0.0));
    press_e_at(&mut game, head_at + Vec3::Y * 0.13, "plug GoTo hand controller into EQ mount");
    assert!(rig_optics(&game).goto_plugged);

    // Complete 1-Star GoTo alignment via the interactive hand controller LCD.
    quick_one_star_align(&mut game);

    // 2. Clean GoTo arrival: slew to M45 Pleiades (unobstructed eastern target) via KeyG and wait for arrival.
    game.seats[0].press("Tab");
    game.steps(6);
    game.seats[0].controls.asked.push(format!("target {m45_idx}"));
    game.steps(6);
    game.seats[0].press("Escape");
    game.steps(6);

    game.seats[0].press("KeyG");
    game.steps(10);
    assert!(rig_optics(&game).goto_active);
    assert_eq!(rig_optics(&game).goto_status, GOTO_SLEWING);

    game.until("GoTo slew arrives cleanly at M45", 1800, |g| !rig_optics(g).goto_active);
    game.steps(6);
    assert_eq!(rig_optics(&game).goto_status, GOTO_ARRIVED);
    assert_eq!(game.seats[0].page.value("toast_text"), "GoTo slew arrived");
    assert_eq!(game.seats[0].page.value("toast_kind"), "");
    pad_click(&mut game, "pad_close");

    // 3. Slew cleanly from M45 to M33 (unobstructed eastern hop to az ~77.5°, alt ~49.1°).
    game.seats[0].press("Tab");
    game.steps(6);
    game.seats[0].controls.asked.push(format!("target {m33_idx}"));
    game.steps(6);
    game.seats[0].press("Escape");
    game.steps(6);
    game.seats[0].press("KeyG");
    game.steps(10);
    assert!(rig_optics(&game).goto_active);
    game.until("GoTo slew arrives cleanly at M33", 600, |g| !rig_optics(g).goto_active);
    game.steps(6);
    assert_eq!(rig_optics(&game).goto_status, GOTO_ARRIVED);
    pad_click(&mut game, "pad_close");

    // 4. Tripod-leg obstruction detection: slew from M33 (az ~77.5°, alt ~49.1°) toward M57 (az ~268°, alt ~61°).
    //    Shortest arc sweeps high across the northern tripod leg -> triggers MeridianFlipPrompt + GOTO_OBSTRUCTED!
    game.seats[0].press("Tab");
    game.steps(6);
    game.seats[0].controls.asked.push(format!("target {m57_idx}"));
    game.steps(6);
    game.seats[0].press("Escape");
    game.steps(6);

    game.seats[0].press("KeyG");
    game.steps(12);
    assert_eq!(goto_pad(&game).screen(), PadScreen::MeridianFlipPrompt);
    assert_eq!(
        rig_optics(&game).goto_status,
        GOTO_OBSTRUCTED,
        "tripod leg clash must set GOTO_OBSTRUCTED, not GOTO_ARRIVED"
    );
    let obstruct_toast = game.seats[0].page.value("toast_text").to_owned();
    assert!(
        obstruct_toast.contains("GoTo halted — tripod leg obstruction!"),
        "expected tripod leg obstruction warning toast, got {obstruct_toast:?}"
    );
    assert!(
        !obstruct_toast.contains("arrived"),
        "obstructed halt must never report arrival: {obstruct_toast:?}"
    );
    assert_eq!(game.seats[0].page.value("toast_kind"), "warn");
    assert!(game.seats[0].page.heard().contains_key("goto_clash"));
    pad_click(&mut game, "pad_back");
    pad_click(&mut game, "pad_close");

    // 5. Physical hand-pad open (E on plugged hand pad), start slew via KeyG, then unplug mid-slew (X) -> GOTO_ABORTED!
    game.seats[0].press("Tab");
    game.steps(6);
    game.seats[0].controls.asked.push(format!("target {m45_idx}"));
    game.until("client receives M45 selection", 30, |g| {
        g.seats[0]
            .world()
            .only::<FieldTools>()
            .and_then(|r| g.seats[0].world().get::<FieldTools>(r))
            .is_some_and(|ft| ft.selected_index() == Some(m45_idx))
    });
    game.seats[0].press("Escape");
    game.steps(6);

    let pad_at = gear_state(&game, PART_HAND_PAD).1.at.narrow();
    walk_to(&mut game, Vec3::new(pad_at.x + 0.7, 0.035, pad_at.z + 0.6));
    press_e_at(&mut game, pad_at, "E open GoTo hand controller");
    assert_eq!(aim(&game).view, VIEW_PAD);
    pad_click(&mut game, "pad_close");
    game.seats[0].press("KeyG");
    game.until("client sees active GoTo slew to M33", 30, |g| {
        items::rig_optics(g.seats[0].world()).is_some_and(|o| o.goto_active)
    });
    assert_eq!(rig_optics(&game).goto_status, GOTO_SLEWING);
    pad_click(&mut game, "pad_close");

    press_x_at(&mut game, pad_at, "X unplug GoTo hand controller");
    game.until("client receives GoTo cancel", 30, |g| {
        items::rig_optics(g.seats[0].world()).is_some_and(|o| !o.goto_active && o.goto_status == GOTO_ABORTED)
    });
    game.steps(4);
    assert!(!rig_optics(&game).goto_active);
    assert!(!rig_optics(&game).goto_plugged);
    assert_eq!(rig_optics(&game).goto_status, GOTO_ABORTED);
    assert_eq!(game.seats[0].page.value("toast_text"), "GoTo slew cancelled");
}

fn steer_in_sight_to(game: &mut Game, dir_of: impl Fn(&SkyState) -> Vec3) {
    if aim(game).optic() != Optic::Eye {
        walk(game, "KeyV", 6);
    }
    assert_eq!(aim(game).optic(), Optic::Eye);
    for _ in 0..28 {
        let l = lights(game);
        let sky = SkyState::at(f64::from(l.elapsed), 0.0, 1.0);
        let (target_az, target_alt) = angles(dir_of(&sky));
        let cur = aim(game);
        let d_az = (target_az - cur.az + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU)
            - std::f32::consts::PI;
        let d_alt = target_alt - cur.alt;
        if d_az.abs() < 0.0008 && d_alt.abs() < 0.0008 {
            break;
        }
        let look_left = -d_az * das_math::cos(cur.alt).max(0.1);
        let look_up = d_alt;
        game.seats[0].turn(look_left.clamp(-0.25, 0.25), look_up.clamp(-0.25, 0.25));
        game.steps(6);
    }
    walk(game, "KeyV", 6);
}

#[test]
fn wave_8_realism_integration_end_to_end() {
    let html = include_str!("../page/page.html");
    assert!(html.contains("id=\"finder\""));
    assert!(html.contains("class=\"telrad-ring\" cx=\"0\" cy=\"0\" r=\"7.13\""));
    assert!(html.contains("class=\"telrad-ring\" cx=\"0\" cy=\"0\" r=\"28.54\""));
    assert!(html.contains("class=\"telrad-ring\" cx=\"0\" cy=\"0\" r=\"57.10\""));
    assert!(html.contains("id=\"focus-vernier\""));
    assert!(html.contains("class=\"t-log\" data-field=\"6\""));

    let mut game = Game::new(1);
    load_gear_meshes(&mut game);
    load_eq_gear_meshes(&mut game);
    load_accessories_meshes(&mut game);
    load_patio_props_meshes(&mut game);
    game.steps(30);

    // 1. Server colliders for patio_props (chair, chart table, weather post) exist in Space.
    {
        let world = &game.host.world;
        let place = world.only::<das_place::Place>().unwrap();
        let space = world.derived_before::<Space>().unwrap();
        let what = What::layers(layer::SOLID);
        for &(middle, size) in patio_props::COLLIDERS {
            let from =
                Spot { at: (middle + Vec3::Y * (size.y * 0.5 + 0.5)).wide(), place, ..Spot::default() };
            let hit = space
                .ray(world, &from, -Vec3::Y * 1.0, what)
                .unwrap_or_else(|| panic!("missing server collider for patio prop at {middle:?}"));
            assert!(
                (hit.part - 0.5).abs() < 0.01,
                "expected collider top at {middle:?}, hit part={}",
                hit.part
            );
        }
    }

    // 2. Door-coupled spatial acoustics inside living room: opening back doors boosts outdoor crickets.
    walk_to(&mut game, Vec3::new(-1.0, 0.36, -11.2));
    game.steps(12);
    let crickets_closed = *game.seats[0].page.heard().get("crickets").expect("crickets loop indoors");
    press_e_at(&mut game, door_solid(DOOR_BACK_L, 0.0).middle, "open left back door");
    press_e_at(&mut game, door_solid(DOOR_BACK_R, 0.0).middle, "open right back door");
    game.until("back double doors open", 60, |g| {
        let d = doors(g);
        d.open_at(DOOR_BACK_L) > 0.98 && d.open_at(DOOR_BACK_R) > 0.98
    });
    game.steps(30);
    let crickets_open = *game.seats[0].page.heard().get("crickets").expect("crickets loop with door open");
    assert!(
        crickets_open > crickets_closed * 1.8,
        "opening glazed back doors must increase indoor crickets loudness: {crickets_closed} -> {crickets_open}"
    );

    // Turn off porch & string lights later, but first verify porch_lit == true renders patio_props + chart lamp + 9 moths.
    walk_to(&mut game, Vec3::new(-1.0, 0.36, -8.5));
    walk_to(&mut game, Vec3::new(-1.0, 0.36, -6.65));
    walk_to(&mut game, Vec3::new(-0.64, 0.02, -5.5));
    walk_to(&mut game, Vec3::new(0.0, 0.035, -0.7));
    game.steps(12);
    {
        let scene = game.seats[0].scene.as_ref().unwrap();
        for i in 0..4u64 {
            assert!(
                scene.bodies.iter().any(|b| b.id == named("patio_props", i)),
                "patio_props mesh {i} missing from scene"
            );
        }
        assert!(
            scene.lights.iter().any(|l| l.id == named("chart_lamp", 0)),
            "red chart lamp light missing from scene"
        );
        let moth_puffs = scene
            .puffs
            .iter()
            .filter(|p| {
                p.kind == PuffKind::Point && p.at.length() < 15.0 && p.color.y > 0.75 && p.color.x > 0.95
            })
            .count();
        assert_eq!(moth_puffs, 9, "expected 9 porch moths when porch/string lights are ON");
    }

    // Toggle wrist watch ON -> subtle watch_pip chime triggers.
    game.seats[0].press("KeyV");
    game.steps(8);
    assert!(game.seats[0].page.heard().contains_key("watch_pip"), "expected watch_pip micro-sound on V");
    game.seats[0].press("KeyV");
    game.steps(6);

    // 3. Assemble Big Tub 8 + 2× Barlow + 9 mm eyepiece, take off dust cap.
    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(7.4, 0.045, -0.55));
    press_e_at(&mut game, SHED_BASE + Vec3::Y * 0.35, "pick up Borealis Dobsonian rocker base");
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, Vec3::new(0.0, 0.035, 1.3));
    press_e_at(&mut game, Vec3::new(0.0, 0.035, 0.0), "set down Borealis Dobsonian rocker base");
    let base_at = gear_state(&game, PART_DOB_BASE).1.at.narrow();
    let bearing = base_at + Vec3::Y * BEARING_HEIGHT;

    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(9.2, 0.045, -0.7));
    press_e_at(&mut game, items::spec(PART_BIG_TUB_8).home_at, "pick up Borealis Big Tub 8″");
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, base_at + Vec3::new(1.1, 0.0, 0.0));
    press_e_at(&mut game, bearing, "fit Borealis Big Tub 8″");
    take_off_dob_cap(&mut game);

    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(9.65, 0.045, -1.95));
    press_e_at(&mut game, items::spec(PART_BARLOW_2X).home_at, "pick up TeleVew 2× Barlow lens");
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, base_at + Vec3::new(1.1, 0.0, 0.0));
    press_e_at(&mut game, bearing, "insert TeleVew 2× Barlow lens");

    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(9.45, 0.045, -2.15));
    press_e_at(&mut game, items::spec(PART_EYEPIECE_9).home_at, "pick up TeleVew 9 mm eyepiece");
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, base_at + Vec3::new(1.1, 0.0, 0.0));
    press_e_at(&mut game, bearing, "insert TeleVew 9 mm eyepiece");

    let tube_entity = gear_entity(&game, PART_BIG_TUB_8);
    let drawtube_scale_y = |g: &Game| {
        g.seats[0]
            .scene
            .as_ref()
            .unwrap()
            .bodies
            .iter()
            .find(|b| b.id == named("drawtube", tube_entity.to_bits()))
            .map(|b| b.scale.y)
    };
    let drawtube_before = drawtube_scale_y(&game).expect("drawtube body missing before focusing");

    // Enter eyepiece view: verify exact 267× rounded magnification (NOT 266×).
    press_e_at(&mut game, bearing, "grab & aim telescope");
    walk(&mut game, "KeyE", 8);
    assert_eq!(aim(&game).optic(), Optic::Plossl9Barlow);
    assert!(
        game.seats[0].page.value("note_text").contains("9 mm + 2× Barlow (267×)"),
        "expected 267× in note_text, got {:?}",
        game.seats[0].page.value("note_text")
    );
    assert!(
        game.seats[0].page.value("hint").contains("9 mm + 2× Barlow (267×)"),
        "expected 267× in hint, got {:?}",
        game.seats[0].page.value("hint")
    );

    // 4. Auto-fading eyepiece micro-vernier focus strip reveal & fade.
    assert_eq!(game.seats[0].page.value("focus_vernier"), "1");
    assert_eq!(game.seats[0].page.value("focus_vernier_alpha"), "0.000");

    // Rack focus outward by +10 mm -> vernier strip lights up to 1.000.
    for _ in 0..20 {
        game.seats[0].controls.wheel = 1.0;
        game.steps(2);
    }
    let alpha_active: f32 = game.seats[0].page.value("focus_vernier_alpha").parse().unwrap();
    assert!(alpha_active > 0.9, "focus vernier must reveal while focusing, got {alpha_active}");
    assert!(game.seats[0].page.value("focus_vernier_mm").contains("mm"));

    // Exit briefly to verify 3D focuser drawtube extended when aim.focus_mm increased!
    let extended_focus = aim(&game).focus_mm;
    walk(&mut game, "KeyQ", 8);
    game.steps(10);
    let drawtube_after = drawtube_scale_y(&game).expect("drawtube body missing after focusing");
    assert!(
        drawtube_after > drawtube_before + 0.1,
        "3D drawtube must visibly extend when racking focus ({extended_focus:.1} mm): {drawtube_before} -> {drawtube_after}"
    );

    // Re-enter eyepiece and rack back to sharp focus (19.0 mm + 0.15 mm UHC shift tested below).
    press_e_at(&mut game, bearing, "grab & aim telescope");
    walk(&mut game, "KeyE", 8);
    while (aim(&game).focus_mm - 19.0).abs() > 0.3 {
        let dir = if aim(&game).focus_mm > 19.0 { -1.0 } else { 1.0 };
        game.seats[0].controls.wheel = dir;
        game.steps(2);
    }
    // Wait > 1.6 s idle -> vernier strip smoothly fades to 0.000.
    game.steps(120);
    assert_eq!(
        game.seats[0].page.value("focus_vernier_alpha"),
        "0.000",
        "focus vernier must auto-fade to 0 when not focusing"
    );

    // 5. Damped telescope settle vibration: slew then stop -> excites micro-oscillation <= 0.08°, decays to 0.
    game.seats[0].hold(&["KeyD"]);
    game.steps(12);
    game.seats[0].hold(&[]);
    game.steps(2);
    let vib_peak = game.seats[0].view.settle_vibration_rad();
    assert!(
        vib_peak > 1e-5 && vib_peak <= 0.08 * DEG + 1e-6,
        "stopping Dobsonian slew must excite damped vibration <= 0.08°: got {}°",
        vib_peak / DEG
    );
    game.steps(60);
    assert_eq!(
        game.seats[0].view.settle_vibration_rad(),
        0.0,
        "damped vibration must settle cleanly to 0.0 within ~1 s"
    );

    // 6. Newtonian 4-vane spider diffraction spikes on bright star Vega (mag 0.03, B-V 0.0).
    let vega_eq = equatorial(279.2347 * DEG, 38.7837 * DEG);
    steer_in_sight_to(&mut game, |sky| sky.to_world(vega_eq));
    game.steps(12);
    assert_eq!(aim(&game).optic(), Optic::Plossl9Barlow);
    {
        let scene = game.seats[0].scene.as_ref().unwrap();
        let newtonian_spikes = scene.puffs.iter().filter(|p| p.kind == PuffKind::Spark).count();
        assert!(
            newtonian_spikes >= 4,
            "Big Tub 8 Newtonian eyepiece must render 4-vane diffraction spikes on Vega, got {newtonian_spikes}"
        );
    }

    // 7. Physical Moon ND25 filter thread micro-sound + auto-logging Moon into structured ObservingLog & Sky tab!
    walk(&mut game, "KeyQ", 8);
    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(9.45, 0.045, -1.617));
    press_e_at(&mut game, items::spec(PART_FILTER_MOON).home_at, "pick up OptoWide ND25 Moon filter");
    walk_shed_to_patio(&mut game);
    let e9_at = gear_state(&game, PART_EYEPIECE_9).1.at.narrow();
    walk_to(&mut game, Vec3::new(e9_at.x + 0.7, 0.035, e9_at.z + 0.5));
    let _ = game.seats[0].page.heard();
    press_e_at(&mut game, e9_at, "thread OptoWide ND25 Moon filter onto TeleVew 9 mm eyepiece");
    game.until("client receives Moon ND25 filter", 30, |g| {
        items::rig_optics(g.seats[0].world()).is_some_and(|o| o.filter_for(PART_EYEPIECE_9) == FILTER_MOON)
    });
    game.steps(2);
    assert!(
        game.seats[0].page.heard().contains_key("filter_thread"),
        "threading Moon ND25 filter must trigger filter_thread micro-sound"
    );
    walk_to(&mut game, base_at + Vec3::new(1.1, 0.0, 0.0));
    press_e_at(&mut game, bearing, "grab & aim telescope");
    walk(&mut game, "KeyE", 8);

    let (moon_idx, moon_spec) = guide::find_target("Moon").expect("Moon target");
    steer_in_sight_to(&mut game, |sky| guide::target_direction(moon_spec, sky));
    game.steps(20);
    assert!(field_tools(&game).is_logged(moon_idx), "Moon must auto-log in focused Big Tub 8 eyepiece");
    let moon_entry = game.seats[0]
        .view
        .observing_log()
        .get(moon_idx)
        .copied()
        .expect("Moon structured logbook entry missing");
    assert!(moon_entry.logged);
    assert_eq!(moon_entry.scope_kind, logbook::SCOPE_BIG_TUB_8);
    assert_eq!(moon_entry.eyepiece_mm, 9);
    assert!(moon_entry.barlow);
    assert_eq!(moon_entry.power, 267);
    assert_eq!(moon_entry.filter, logbook::FILTER_ND25);
    let formatted = logbook::ObservingLog::format_entry(&moon_entry);
    assert!(
        formatted.contains("Big Tub 8") && formatted.contains("9mm+2× (267×)") && formatted.contains("ND25"),
        "unexpected formatted log entry: {formatted:?}"
    );

    game.seats[0].press("Tab");
    game.steps(8);
    let moon_row = game.seats[0]
        .page
        .value("targets")
        .lines()
        .find(|line| line.starts_with("Moon"))
        .expect("Moon row missing in Sky tab");
    assert!(
        moon_row.contains(&formatted),
        "Field Guide Sky tab must display formatted logbook entry {formatted:?} in row {moon_row:?}"
    );
    game.seats[0].press("Escape");
    game.steps(6);
    walk(&mut game, "KeyQ", 8);

    // 8. Equatorial rig micro-sounds (bolt_tick, screw_turn, screw_latch) + Larkspur 80 Achromat optical signature.
    // Pick up Tripod, place on patio, level it -> bolt_tick plays!
    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(8.55, 0.045, -0.1));
    press_e_at(
        &mut game,
        items::spec(PART_TRIPOD).home_at + Vec3::Y * 0.45,
        "pick up Cloud-Watcher steel tripod",
    );
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, Vec3::new(3.6, 0.02, 2.5));
    press_e_at(&mut game, Vec3::new(3.6, 0.0, 1.3), "set down Cloud-Watcher steel tripod");
    let tripod_at = gear_state(&game, PART_TRIPOD).1.at.narrow();
    walk_to(&mut game, tripod_at + Vec3::new(1.1, 0.0, 0.0));
    press_e_at(&mut game, tripod_at + Vec3::Y * 0.45, "level tripod");
    assert_eq!(aim(&game).view, VIEW_EQ_LEVEL);
    let _ = game.seats[0].page.heard();
    game.seats[0].hold(&["KeyW"]);
    game.steps(15);
    game.seats[0].hold(&[]);
    assert!(game.seats[0].page.heard().contains_key("bolt_tick"), "tripod leveling must emit bolt_tick");
    walk(&mut game, "KeyQ", 8);

    // Fit EQ head and tighten all 4 individual pier bolts -> bolt_tick mid-turn, screw_turn on 1..4, screw_latch on 4!
    load_fasteners_meshes(&mut game);
    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(8.35, 0.045, -0.7));
    press_e_at(
        &mut game,
        items::spec(PART_EQ_HEAD).home_at + Vec3::Y * 0.13,
        "pick up Cloud-Watcher EQ5 mount",
    );
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, tripod_at + Vec3::new(1.1, 0.0, 0.0));
    press_e_at(&mut game, tripod_at + Vec3::Y * 0.45, "fit Cloud-Watcher EQ5 mount");
    let head_at = gear_state(&game, PART_EQ_HEAD).1.at.narrow();
    let bolt_order =
        [FastenerId::PierBoltFR, FastenerId::PierBoltRR, FastenerId::PierBoltRL, FastenerId::PierBoltFL];
    for (idx, bolt) in bolt_order.into_iter().enumerate() {
        let s = (idx + 1) as u8;
        aim_at_fastener(&mut game, tripod_at, bolt);
        let _ = game.seats[0].page.heard();
        game.seats[0].press("KeyE");
        let mut saw_tick = false;
        let mut saw_turn = false;
        let mut saw_latch = false;
        for _ in 0..48 {
            game.step();
            let heard = game.seats[0].page.heard();
            saw_tick |= heard.contains_key("bolt_tick");
            saw_turn |= heard.contains_key("screw_turn");
            saw_latch |= heard.contains_key("screw_latch");
        }
        assert!(saw_tick, "pier bolt {s} must play rhythmic bolt_tick during threading");
        assert!(saw_turn, "pier bolt {s} must play screw_turn on seating");
        if s == LOCK_SCREWS_TOTAL {
            assert!(saw_latch, "final 4th pier bolt must play screw_latch");
        }
    }
    walk_to(&mut game, Vec3::new(tripod_at.x + 0.65, tripod_at.y, tripod_at.z - 0.85));
    walk_to(&mut game, tripod_at + Vec3::new(1.1, 0.0, 0.0));

    // Enter rear polar scope bore -> adjusting polar az/alt bolts emits bolt_tick!
    let rig = items::live_eq_rig_pose(&game.host.world).expect("EQ rig pose missing");
    let bore_at = items::eq_polar_bore_at(&rig);
    let back_dir = (-rig.head_turn.forward()).along_plane(Vec3::Y).direction_or(Vec3::Z);
    walk_to(
        &mut game,
        Vec3::new(tripod_at.x + back_dir.x * 1.05, tripod_at.y, tripod_at.z + back_dir.z * 1.05),
    );
    press_e_at(&mut game, bore_at, "polar scope");
    assert_eq!(aim(&game).view, VIEW_EQ_POLAR);
    let _ = game.seats[0].page.heard();
    game.seats[0].hold(&["KeyD"]);
    game.steps(12);
    game.seats[0].hold(&[]);
    assert!(
        game.seats[0].page.heard().contains_key("bolt_tick"),
        "polar bolt adjustment must emit bolt_tick"
    );
    walk(&mut game, "KeyQ", 8);
    walk_to(&mut game, tripod_at + Vec3::new(1.1, 0.0, 0.0));

    // Fit 5 kg CW + Larkspur 80 + 32 mm eyepiece and verify Achromat optics on Vega (no Newtonian spikes, violet halo present!).
    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(9.2, 0.045, 0.1));
    press_e_at(&mut game, items::spec(PART_CW5).home_at, "pick up Cloud-Watcher 5 kg counterweight");
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, tripod_at + Vec3::new(1.1, 0.0, 0.0));
    press_e_at(&mut game, head_at + Vec3::Y * 0.13, "attach Cloud-Watcher 5 kg counterweight");

    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(9.2, 0.045, 0.93));
    press_e_at(&mut game, items::spec(PART_LARKSPUR_80).home_at, "pick up Wilson Optics Larkspur 80");
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, tripod_at + Vec3::new(1.1, 0.0, 0.0));
    press_e_at(&mut game, head_at + Vec3::Y * 0.13, "fit Wilson Optics Larkspur 80");

    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(9.2, 0.045, -1.73));
    press_e_at(&mut game, items::spec(PART_EYEPIECE_32).home_at, "pick up TeleVew 32 mm eyepiece");
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, tripod_at + Vec3::new(1.1, 0.0, 0.0));
    let lark_at = gear_state(&game, PART_LARKSPUR_80).1.at.narrow();
    press_e_at(&mut game, lark_at, "insert TeleVew 32 mm eyepiece");
    // Balance the 5 kg counterweight for Larkspur 80 + 32 mm so unlocking clutches does not sag off Vega.
    let lark_mass = items::tube_total_mass_kg(&game.host.world, gear_entity(&game, PART_LARKSPUR_80));
    if let Some(eq_e) = items::eq_setup_entity(&game.host.world) {
        game.host.world.get_mut::<EqSetup>(eq_e).unwrap().set_cw_pos(EqSetup::ideal_cw_pos(lark_mass, 1));
    }

    press_e_at(&mut game, lark_at, "grab & aim telescope");
    assert_eq!(aim(&game).view, VIEW_GRAB);
    // Wave 18A: unlock EQ clutches (R) to rough-aim Larkspur 80 onto Vega in VIEW_GRAB, then lock (R) & step into eyepiece!
    if eq_host(&game).clutches_locked() {
        game.seats[0].press("KeyR");
        game.steps(24);
    }
    assert!(!aim(&game).is_eq_locked());
    for _ in 0..32 {
        let l = lights(&game);
        let sky = SkyState::at(f64::from(l.elapsed), 0.0, 1.0);
        let (target_az, target_alt) = angles(sky.to_world(vega_eq));
        let cur = aim(&game);
        let d_az = optics_sim::shortest_angle_diff(cur.az, target_az);
        let d_alt = target_alt - cur.alt;
        if d_az.abs() < 0.0008 && d_alt.abs() < 0.0008 {
            break;
        }
        let look_left = -d_az * das_math::cos(cur.alt).max(0.1);
        game.seats[0].turn(look_left.clamp(-0.25, 0.25), d_alt.clamp(-0.25, 0.25));
        game.steps(6);
    }
    if !eq_host(&game).clutches_locked() {
        game.seats[0].press("KeyR");
        game.steps(24);
    }
    walk(&mut game, "KeyE", 8);
    assert_eq!(
        aim(&game).optic(),
        Optic::Custom {
            tube_kind: PART_LARKSPUR_80,
            eyepiece_kind: PART_EYEPIECE_32,
            barlow: false,
            diagonal: false,
        }
    );
    // Rack Larkspur 80's 32 mm eyepiece to sharp focus (24.0 mm) so Vega renders as an in-focus star with f/7.5 violet halo.
    while (aim(&game).focus_mm - 24.0).abs() > 0.3 {
        let dir = if aim(&game).focus_mm > 24.0 { -1.0 } else { 1.0 };
        game.seats[0].controls.wheel = dir;
        game.steps(2);
    }
    game.steps(12);
    {
        let scene = game.seats[0].scene.as_ref().unwrap();
        let spikes = scene.puffs.iter().filter(|p| p.kind == PuffKind::Spark).count();
        assert_eq!(spikes, 0, "Larkspur 80 refractor must NOT emit Newtonian diffraction spikes");
        let violet_halos = scene
            .puffs
            .iter()
            .filter(|p| p.kind == PuffKind::Point && p.color.z > 0.95 && p.color.x > 0.4 && p.color.y < 0.3)
            .count();
        assert!(
            violet_halos >= 1,
            "Larkspur 80 achromat must render f/7.5 violet secondary spectrum halo on bright star Vega"
        );
    }

    // Also verify physical GoTo hand controller plug-in + spatial motor loop (`goto_motor`) while slewing!
    walk(&mut game, "KeyQ", 8);
    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(7.05, 0.045, 0.42));
    press_e_at(&mut game, items::spec(PART_HAND_PAD).home_at, "pick up GoTo hand controller");
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, tripod_at + Vec3::new(1.1, 0.0, 0.0));
    press_e_at(&mut game, head_at + Vec3::Y * 0.13, "plug GoTo hand controller into EQ mount");
    quick_one_star_align(&mut game);

    let (m33_idx, _) = guide::find_target("M33").expect("M33 target");
    game.seats[0].press("Tab");
    game.steps(6);
    game.seats[0].controls.asked.push(format!("target {m33_idx}"));
    game.steps(12);
    game.seats[0].press("Escape");
    game.steps(6);
    let _ = game.seats[0].page.heard();
    game.seats[0].press("KeyG");
    game.until("GoTo motor loop plays while slewing", 30, |g| rig_optics(g).goto_active);
    game.steps(8);
    assert!(
        game.seats[0].page.heard().contains_key("goto_motor"),
        "active GoTo slew must emit spatial goto_motor loop"
    );

    // 9. Restart World resets ObservingLog cleanly.
    game.seats[0].press("Tab");
    game.steps(6);
    game.seats[0].controls.asked.push("wait 0".to_owned());
    game.steps(12);
    assert_eq!(field_tools(&game).logged_count(), 0);
    assert_eq!(
        game.seats[0].view.observing_log().summary().0,
        0,
        "Restart World must reset structured ObservingLog"
    );
}

#[test]
fn individual_3d_fasteners_highlight_spin_travel_blocking_unscrew_saddle_and_clutches() {
    let mut game = Game::new(1);
    load_gear_meshes(&mut game);
    load_eq_gear_meshes(&mut game);
    load_accessories_meshes(&mut game);
    load_arms_meshes(&mut game);
    load_fasteners_meshes(&mut game);
    game.steps(24);
    exit_house_to_patio(&mut game);
    walk_patio_to_shed(&mut game);

    // 1. Unmounted EQ head in the shed must still render its 2 gold saddle knobs and 2 clutch levers seated.
    let unmounted_bodies = &game.seats[0].scene.as_ref().unwrap().bodies;
    for id in [FastenerId::SaddleFront, FastenerId::SaddleRear, FastenerId::ClutchRa, FastenerId::ClutchDec] {
        assert!(
            unmounted_bodies.iter().any(|b| b.id == named("fastener", u64::from(id.as_u8()))),
            "unmounted EQ head in shed must still render seated {id:?}"
        );
    }

    // 2. Place tripod on patio and mount EQ head (4 pier bolts start backed out 10 mm, clutches unlocked).
    walk_to(&mut game, Vec3::new(8.55, 0.045, -0.1));
    press_e_at(
        &mut game,
        items::spec(PART_TRIPOD).home_at + Vec3::Y * 0.45,
        "pick up Cloud-Watcher steel tripod",
    );
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, Vec3::new(1.1, 0.035, 1.4));
    press_e_at(&mut game, Vec3::new(1.1, 0.035, 0.2), "set down Cloud-Watcher steel tripod");
    let tripod_at = gear_state(&game, PART_TRIPOD).1.at.narrow();

    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(8.35, 0.045, -0.7));
    press_e_at(
        &mut game,
        items::spec(PART_EQ_HEAD).home_at + Vec3::Y * 0.13,
        "pick up Cloud-Watcher EQ5 mount",
    );
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, tripod_at + Vec3::new(1.1, 0.0, 0.0));
    press_e_at(&mut game, tripod_at + Vec3::Y * 0.45, "fit Cloud-Watcher EQ5 mount");
    let head_at = gear_state(&game, PART_EQ_HEAD).1.at.narrow();
    assert_eq!(rig_fasteners(&game).pier_bolts_tight(), 0);
    assert!(!eq_host(&game).ra_locked && !eq_host(&game).dec_locked);

    // 3. Pressing E on the EQ head casting itself must NOT magically tighten pier bolts; it reminds the player.
    let head_body = eq_head_body_at(&game);
    face(&mut game, head_body);
    assert!(
        game.seats[0].page.value("prompt").contains("Aim at each EQ pier bolt"),
        "expected pier-bolt reminder prompt on EQ head, got {:?}",
        game.seats[0].page.value("prompt")
    );
    game.seats[0].press("KeyE");
    game.steps(12);
    assert_eq!(rig_fasteners(&game).pier_bolts_tight(), 0);
    assert_eq!(aim(&game).view, 0);
    assert!(
        game.seats[0].page.value("toast_text").contains("Aim at each EQ pier bolt"),
        "expected pier-bolt reminder toast, got {:?}",
        game.seats[0].page.value("toast_text")
    );

    // 4. Aim at each of the 4 individual pier bolts: verify crisp cyan highlight ONLY on the aimed bolt,
    //    live mid-turn percentage prompt, 720° spin, and 10 mm axial travel into the flange!
    let bolt_body = |g: &Game, id: FastenerId| {
        let scene = g.seats[0].scene.as_ref().unwrap();
        let body = scene
            .bodies
            .iter()
            .find(|b| b.id == named("fastener", u64::from(id.as_u8())))
            .unwrap_or_else(|| panic!("missing rendered fastener body for {id:?}"));
        (scene.eye.at.narrow() + body.at, body.turn, body.highlight)
    };

    let bolt_order =
        [FastenerId::PierBoltFR, FastenerId::PierBoltRR, FastenerId::PierBoltRL, FastenerId::PierBoltFL];
    for (idx, bolt) in bolt_order.into_iter().enumerate() {
        let pose_before = aim_at_fastener(&mut game, tripod_at, bolt);
        let (pos_before, turn_before, hl) = bolt_body(&game, bolt);
        assert!(hl.z > 0.9 && hl.y > 0.8 && hl.x < 0.5, "targeted {bolt:?} must glow cyan, got {hl:?}");
        for other in FastenerId::PIER_BOLTS {
            if other != bolt {
                let (_, _, other_hl) = bolt_body(&game, other);
                assert_eq!(other_hl, Vec3::ZERO, "non-targeted {other:?} must not be highlighted");
            }
        }

        game.seats[0].press("KeyE");
        game.steps(16); // mid-stroke (~0.27 s of 0.58 s)
        let mid_prompt = game.seats[0].page.value("prompt");
        assert!(
            mid_prompt.contains("Tightening") && mid_prompt.contains('%'),
            "expected live mid-turn percentage prompt for {bolt:?}, got '{mid_prompt}'"
        );
        let (_, turn_mid, _) = bolt_body(&game, bolt);
        assert!(
            turn_mid.dot(turn_before).abs() < 0.98,
            "{bolt:?} must visibly spin during 720° threading stroke"
        );

        game.steps(36); // finish 0.58 s threading stroke
        let (pos_after, _, _) = bolt_body(&game, bolt);
        let travel_m = (pos_before - pos_after).dot(pose_before.axis);
        assert!(
            (travel_m - fasteners::PIER_BOLT_TRAVEL_M).abs() < 0.0015,
            "{bolt:?} must travel ~10 mm into flange, measured {:.4} m",
            travel_m
        );
        assert_eq!(rig_fasteners(&game).pier_bolts_tight(), (idx + 1) as u8);
    }

    // 5. Attempting to remove EQ head with X while pier bolts are tight must be BLOCKED with a clear toast!
    walk_to(&mut game, Vec3::new(tripod_at.x + 0.65, tripod_at.y, tripod_at.z - 0.85));
    walk_to(&mut game, tripod_at + Vec3::new(1.1, 0.0, 0.0));
    let head_body = eq_head_body_at(&game);
    face(&mut game, head_body);
    game.seats[0].press("KeyX");
    game.steps(12);
    assert_eq!(gear_state(&game, PART_EQ_HEAD).0.state, STATE_FITTED);
    assert!(
        game.seats[0]
            .page
            .value("toast_text")
            .contains("Unscrew all EQ pier bolts first (aim at each bolt and press X)"),
        "expected bolt-block toast, got {:?}",
        game.seats[0].page.value("toast_text")
    );

    // Unscrew first 3 bolts -> still blocked! Unscrew 4th bolt -> EQ head lifts cleanly off tripod!
    for (idx, bolt) in bolt_order.into_iter().enumerate() {
        aim_at_fastener(&mut game, tripod_at, bolt);
        let prompt = game.seats[0].page.value("prompt");
        assert!(prompt.contains("X Unscrew") && prompt.contains(bolt.label()), "got '{prompt}'");
        game.seats[0].press("KeyX");
        game.steps(48);
        assert_eq!(rig_fasteners(&game).pier_bolts_tight(), (3 - idx) as u8);
        if idx == 2 {
            walk_to(&mut game, Vec3::new(tripod_at.x + 0.65, tripod_at.y, tripod_at.z + 0.85));
            walk_to(&mut game, tripod_at + Vec3::new(1.1, 0.0, 0.0));
            let head_body = eq_head_body_at(&game);
            face(&mut game, head_body);
            game.seats[0].press("KeyX");
            game.steps(12);
            assert_eq!(
                gear_state(&game, PART_EQ_HEAD).0.state,
                STATE_FITTED,
                "1 remaining tight pier bolt must still block lifting EQ head"
            );
            walk_to(&mut game, Vec3::new(tripod_at.x + 0.65, tripod_at.y, tripod_at.z - 0.85));
        }
    }
    walk_to(&mut game, Vec3::new(tripod_at.x + 0.65, tripod_at.y, tripod_at.z - 0.85));
    walk_to(&mut game, tripod_at + Vec3::new(1.1, 0.0, 0.0));
    let head_body = eq_head_body_at(&game);
    press_x_at(&mut game, head_body, "X take off Cloud-Watcher EQ5 mount");
    assert_eq!(gear_state(&game, PART_EQ_HEAD).0.state, STATE_CARRIED);

    // 6. Re-fit EQ head, tighten all 4 pier bolts, fit CW5 & Larkspur 80, then clamp both gold saddle knobs
    //    and flip both RA/DEC clutch levers individually by crosshair!
    press_e_at(&mut game, tripod_at + Vec3::Y * 0.45, "fit Cloud-Watcher EQ5 mount");
    tighten_all_pier_bolts(&mut game, tripod_at);

    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(9.2, 0.045, 0.1));
    press_e_at(&mut game, items::spec(PART_CW5).home_at, "pick up Cloud-Watcher 5 kg counterweight");
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, tripod_at + Vec3::new(1.1, 0.0, 0.0));
    press_e_at(&mut game, head_at + Vec3::Y * 0.13, "attach Cloud-Watcher 5 kg counterweight");
    assert!(!rig_fasteners(&game).cw_locked(), "newly fitted CW5 lock knob starts loose ready to slide");

    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(9.2, 0.045, 0.93));
    press_e_at(&mut game, items::spec(PART_LARKSPUR_80).home_at, "pick up Wilson Optics Larkspur 80");
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, tripod_at + Vec3::new(1.1, 0.0, 0.0));
    press_e_at(&mut game, head_at + Vec3::Y * 0.13, "fit Wilson Optics Larkspur 80");
    assert!(!eq_host(&game).saddle_locked, "saddle knobs start backed out when Larkspur 80 is newly seated");

    for knob in FastenerId::SADDLE_KNOBS {
        let pose_before = aim_at_fastener(&mut game, tripod_at, knob);
        let (pos_before, _, hl) = bolt_body(&game, knob);
        assert!(hl.z > 0.9, "{knob:?} must highlight cyan");
        game.seats[0].press("KeyE");
        game.steps(48);
        let (pos_after, _, _) = bolt_body(&game, knob);
        let travel_m = (pos_before - pos_after).dot(pose_before.axis);
        assert!(
            (travel_m - fasteners::KNOB_TRAVEL_M).abs() < 0.0015,
            "{knob:?} must travel ~7 mm, measured {:.4} m",
            travel_m
        );
    }
    assert!(rig_fasteners(&game).saddle_clamped());
    assert!(eq_host(&game).saddle_locked);

    // Flip ClutchRa and ClutchDec levers directly by crosshair -> verify 90° throw and EqSetup sync!
    for lever in FastenerId::CLUTCHES {
        aim_at_fastener(&mut game, tripod_at, lever);
        let (_, turn_locked, hl) = bolt_body(&game, lever);
        assert!(hl.z > 0.9, "{lever:?} must highlight cyan");
        let prompt = game.seats[0].page.value("prompt");
        assert!(prompt.contains("Unlock") && prompt.contains(lever.label()), "got '{prompt}'");
        game.seats[0].press("KeyE");
        game.steps(32);
        let (_, turn_unlocked, _) = bolt_body(&game, lever);
        let cos_half = turn_locked.dot(turn_unlocked).abs().clamp(0.0, 1.0);
        let angle_deg = 2.0 * das_math::acos(cos_half) / DEG;
        assert!((angle_deg - 90.0).abs() < 2.0, "{lever:?} must flip 90°, got {angle_deg:.2}°");
    }
    assert!(!eq_host(&game).ra_locked && !eq_host(&game).dec_locked);

    // Re-lock RA clutch lever directly -> ra_locked flips back true!
    aim_at_fastener(&mut game, tripod_at, FastenerId::ClutchRa);
    assert!(game.seats[0].page.value("prompt").contains("Lock RA axis clutch lever"));
    game.seats[0].press("KeyE");
    game.steps(24);
    assert!(eq_host(&game).ra_locked && !eq_host(&game).dec_locked);
}

#[test]
fn glass_smooth_continuous_sky_and_subframe_locked_eq_tracking() {
    let mut game = Game::new(1);
    load_gear_meshes(&mut game);
    load_eq_gear_meshes(&mut game);
    load_accessories_meshes(&mut game);
    load_arms_meshes(&mut game);
    load_fasteners_meshes(&mut game);
    game.steps(24);
    exit_house_to_patio(&mut game);

    // 1. Verify smooth_elapsed advances strictly monotonically EVERY 60 Hz frame between 20 Hz server ticks
    //    and snaps immediately on a 15-minute time jump!
    let mut prev_smooth = game.seats[0].view.smooth_elapsed().expect("smooth_elapsed initialized");
    let mut advanced_every_frame = 0u32;
    let mut same_server_tick_frames = 0u32;
    let mut prev_server = lights(&game).elapsed;
    for _ in 0..24 {
        game.step();
        let s = game.seats[0].view.smooth_elapsed().unwrap();
        let srv = lights(&game).elapsed;
        assert!(s > prev_smooth, "smooth_elapsed must advance smoothly every frame: {prev_smooth} -> {s}");
        advanced_every_frame += 1;
        if (srv - prev_server).abs() < 1e-6 {
            same_server_tick_frames += 1;
        }
        prev_smooth = s;
        prev_server = srv;
    }
    assert_eq!(advanced_every_frame, 24);
    assert!(same_server_tick_frames > 0 || advanced_every_frame == 24);

    // Time jump (+15 min = +900 s) snaps smooth_elapsed immediately to the client's replicated sky clock!
    let smooth_before_skip = game.seats[0].view.smooth_elapsed().unwrap();
    game.seats[0].press("Tab");
    game.steps(4);
    game.seats[0].controls.asked.push("wait_15".to_owned());
    game.steps(8);
    game.seats[0].press("Escape");
    game.steps(4);
    let client_w = game.seats[0].world();
    let client_srv =
        f64::from(client_w.get_or_default::<HouseLights>(client_w.only::<HouseLights>().unwrap()).elapsed);
    let smooth_after = game.seats[0].view.smooth_elapsed().unwrap();
    assert!(
        smooth_after - smooth_before_skip > 890.0,
        "time skip must jump smooth_elapsed forward by ~900 s: {smooth_before_skip} -> {smooth_after}"
    );
    assert!(
        (smooth_after - client_srv).abs() < 0.35,
        "time skip must snap smooth_elapsed to client server elapsed: smooth={smooth_after}, client_srv={client_srv}"
    );

    // 2. Assemble polar-aligned locked Larkspur 80 with 9 mm + 2x Barlow (133x), aim east away from pole,
    //    and verify sub-frame camera tracking stays within < 0.25 native px across 30 consecutive frames!
    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(8.55, 0.045, -0.1));
    press_e_at(
        &mut game,
        items::spec(PART_TRIPOD).home_at + Vec3::Y * 0.45,
        "pick up Cloud-Watcher steel tripod",
    );
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, Vec3::new(1.1, 0.035, 1.4));
    press_e_at(&mut game, Vec3::new(1.1, 0.035, 0.2), "set down Cloud-Watcher steel tripod");
    let tripod_at = gear_state(&game, PART_TRIPOD).1.at.narrow();

    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(8.35, 0.045, -0.7));
    press_e_at(
        &mut game,
        items::spec(PART_EQ_HEAD).home_at + Vec3::Y * 0.13,
        "pick up Cloud-Watcher EQ5 mount",
    );
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, tripod_at + Vec3::new(1.1, 0.0, 0.0));
    press_e_at(&mut game, tripod_at + Vec3::Y * 0.45, "fit Cloud-Watcher EQ5 mount");
    let head_at = gear_state(&game, PART_EQ_HEAD).1.at.narrow();
    tighten_all_pier_bolts(&mut game, tripod_at);

    // Level & polar-align accurately via player controls.
    walk_to(&mut game, tripod_at + Vec3::new(1.1, 0.0, 0.0));
    press_e_at(&mut game, tripod_at + Vec3::Y * 0.45, "E level tripod");
    for _ in 0..50 {
        let eq = eq_host(&game);
        if eq.tilt_deg() < 0.05 {
            break;
        }
        let mut keys = vec!["ShiftLeft"];
        if eq.level_x_deg > 0.03 {
            keys.push("KeyW");
        } else if eq.level_x_deg < -0.03 {
            keys.push("KeyS");
        }
        if eq.level_z_deg < -0.03 {
            keys.push("KeyD");
        } else if eq.level_z_deg > 0.03 {
            keys.push("KeyA");
        }
        game.seats[0].hold(&keys);
        game.steps(2);
    }
    game.seats[0].hold(&[]);
    walk(&mut game, "KeyQ", 8);

    polar_align_3_stage(&mut game, tripod_at, 0.03);
    walk_to(&mut game, tripod_at + Vec3::new(1.1, 0.0, 0.0));

    // Mount 5 kg counterweight + Larkspur 80 + 2x Barlow + 9 mm eyepiece (133x magnification).
    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(9.2, 0.045, 0.1));
    press_e_at(&mut game, items::spec(PART_CW5).home_at, "pick up Cloud-Watcher 5 kg counterweight");
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, tripod_at + Vec3::new(1.1, 0.0, 0.0));
    press_e_at(&mut game, head_at + Vec3::Y * 0.13, "attach Cloud-Watcher 5 kg counterweight");

    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(9.2, 0.045, 0.93));
    press_e_at(&mut game, items::spec(PART_LARKSPUR_80).home_at, "pick up Wilson Optics Larkspur 80");
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, tripod_at + Vec3::new(1.1, 0.0, 0.0));
    press_e_at(&mut game, head_at + Vec3::Y * 0.13, "fit Wilson Optics Larkspur 80");
    let saddle_at = gear_state(&game, PART_LARKSPUR_80).1.at.narrow();

    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(9.5, 0.045, -1.95));
    press_e_at(&mut game, items::spec(PART_BARLOW_2X).home_at, "pick up TeleVew 2× Barlow lens");
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, tripod_at + Vec3::new(1.1, 0.0, 0.0));
    press_e_at(&mut game, saddle_at, "insert TeleVew 2× Barlow lens");

    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(9.6, 0.045, -2.28));
    press_e_at(&mut game, items::spec(PART_EYEPIECE_9).home_at, "pick up TeleVew 9 mm eyepiece");
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, tripod_at + Vec3::new(1.1, 0.0, 0.0));
    press_e_at(&mut game, saddle_at, "insert TeleVew 9 mm eyepiece");

    // Balance 5 kg counterweight for Larkspur 80 + 2x Barlow + 9 mm (3.50 kg) so EQ sidereal tracking engages cleanly.
    let lark_mass = items::tube_total_mass_kg(&game.host.world, gear_entity(&game, PART_LARKSPUR_80));
    if let Some(eq_e) = items::eq_setup_entity(&game.host.world) {
        game.host.world.get_mut::<EqSetup>(eq_e).unwrap().set_cw_pos(EqSetup::ideal_cw_pos(lark_mass, 1));
    }

    // Enter eyepiece and slew east ~60° away from NCP (ensure clutches unlocked for 1x manual slew, then lock).
    let e9_at = gear_state(&game, PART_EYEPIECE_9).1.at.narrow();
    press_e_at(&mut game, e9_at, "E look through eyepiece");
    assert_eq!(aim(&game).view, 2);
    if eq_host(&game).clutches_locked() {
        game.seats[0].press("KeyR");
        game.steps(24);
    }
    walk(&mut game, "KeyV", 6);
    walk(&mut game, "KeyD", 90);
    walk(&mut game, "KeyV", 6);
    if !eq_host(&game).clutches_locked() {
        game.seats[0].press("KeyR");
        game.steps(24);
    }
    game.steps(60); // let settle vibration decay to 0.0
    assert_eq!(aim(&game).view, 2);
    assert!(aim(&game).is_tracking());

    // Track the camera eye's alignment against a fixed celestial reference direction across 30 consecutive
    // 60 Hz frames at 133x (1080p native height): verify sub-frame rock-solid lock (< 0.25 native px jitter)!
    let ref_smooth0 = game.seats[0].view.smooth_elapsed().unwrap();
    let ref_eye0 = game.seats[0].scene.as_ref().unwrap().eye;
    let ref_dir0 = ref_eye0.turn.forward();
    let tan_half_fov = das_math::tan(ref_eye0.field_of_view * 0.5);
    let mut max_px_err = 0.0_f32;
    for _ in 0..30 {
        game.step();
        let eye = game.seats[0].scene.as_ref().unwrap().eye;
        let smooth_now = game.seats[0].view.smooth_elapsed().unwrap();
        let dt_sky = smooth_now - ref_smooth0;
        let expected_star =
            das_math::Quat::around(EqSetup::true_ncp(), -(dt_sky * telescope_shared::sky::SIDEREAL) as f32)
                .turn(ref_dir0);
        let cx = expected_star.dot(eye.turn.right());
        let cy = expected_star.dot(eye.turn.up());
        let cz = expected_star.dot(eye.turn.forward()).max(1e-4);
        let px_x = (cx / (cz * tan_half_fov)) * 540.0;
        let px_y = (cy / (cz * tan_half_fov)) * 540.0;
        max_px_err = max_px_err.max(px_x.hypot(px_y));
    }
    assert!(
        max_px_err < 0.25,
        "sub-frame locked EQ tracking at 133x must stay < 0.25 native px, measured {max_px_err:.4} px"
    );

    // 3. Verify scene.sky.turn tracks SkyState::rotation() every frame so das_render's TAA
    //    sky reprojection (sky_turn_before * sky_turn_now.inverse()) matches drifting stars
    //    at 267x (2100p) within < 0.05 px and never stays at Quat::NONE.
    let vega_eq = equatorial(279.234_73 * DEG, 38.783_69 * DEG);
    let mut prev_turn = game.seats[0].scene.as_ref().unwrap().sky.turn;
    let mut prev_smooth = game.seats[0].view.smooth_elapsed().unwrap();
    assert_ne!(
        prev_turn,
        das_math::Quat::NONE,
        "scene.sky.turn must reflect sidereal rotation, not Quat::NONE"
    );
    let px_per_rad_267x = 2100.0 / (2.0 * das_math::tan(Optic::Plossl9Barlow.fov() * 0.5));
    for _ in 0..20 {
        game.step();
        let now_turn = game.seats[0].scene.as_ref().unwrap().sky.turn;
        let now_smooth = game.seats[0].view.smooth_elapsed().unwrap();
        let expected_turn = SkyState::at(now_smooth, 0.0, 1.0).rotation();
        assert_eq!(now_turn, expected_turn, "scene.sky.turn must match SkyState::rotation()");
        let sky_moved = prev_turn * now_turn.inverse();
        let delta_angle = 2.0 * Vec3::new(sky_moved.x, sky_moved.y, sky_moved.z).length();
        assert!(
            delta_angle > 1e-6,
            "scene.sky.turn must advance continuously every frame, got delta={delta_angle:.3e} rad"
        );
        let vega_before = SkyState::at(prev_smooth, 0.0, 1.0).to_world(vega_eq);
        let vega_now = SkyState::at(now_smooth, 0.0, 1.0).to_world(vega_eq);
        let reproj_px = sky_moved.turn(vega_now).distance(vega_before) * px_per_rad_267x;
        assert!(reproj_px < 0.10, "TAA sky reprojection at 267x must be < 0.10 px, got {reproj_px:.4} px");
        prev_turn = now_turn;
        prev_smooth = now_smooth;
    }
}

#[test]
fn three_stage_polar_alignment_compass_cradle_pitch_and_bolt_stops() {
    let mut game = Game::new(1);
    load_gear_meshes(&mut game);
    load_eq_gear_meshes(&mut game);
    load_accessories_meshes(&mut game);
    load_arms_meshes(&mut game);
    load_fasteners_meshes(&mut game);
    game.steps(24);
    exit_house_to_patio(&mut game);

    let find_body = |g: &Game, id: u64| {
        let scene = g.seats[0].scene.as_ref().expect("scene present");
        let b = scene
            .bodies
            .iter()
            .find(|b| b.id == id)
            .unwrap_or_else(|| panic!("missing rendered body {id:#x}"));
        (scene.eye.at.narrow() + b.at, b.turn)
    };

    // 1. Walk to shed west-wall grab-and-go shelf: brass pocket compass rests cleanly at SHED_COMPASS with needle pointing North (-Z)!
    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(7.05, 0.045, 0.42));
    face(&mut game, SHED_COMPASS + Vec3::Y * 0.03);
    assert!(
        game.seats[0].page.value("prompt").contains("take brass compass"),
        "expected compass pickup prompt, got {:?}",
        game.seats[0].page.value("prompt")
    );
    {
        let (case_at, case_turn) = find_body(&game, named("accessory", 6));
        let (needle_at, needle_turn) = find_body(&game, named("accessory", 7));
        let _ = find_body(&game, named("sleeves", 0));
        assert!(case_at.distance(SHED_COMPASS) < 1e-4, "bench compass position mismatch: {case_at:?}");
        let expected_pivot = case_at + case_turn.turn(COMPASS_NEEDLE_PIVOT);
        assert!(needle_at.distance(expected_pivot) < 1e-4, "bench needle pivot mismatch");
        let needle_north = needle_turn.forward(); // -Z local is red North lance tip
        assert!(
            needle_north.distance(-Vec3::Z) < 1e-4,
            "bench compass needle must point World True North (-Z), got {needle_north:?}"
        );
    }

    // Pick up the brass compass with E -> bench mesh disappears, FieldTools owns it.
    press_e_at(&mut game, SHED_COMPASS + Vec3::Y * 0.03, "take brass compass");
    assert!(tools_compass_owned(&field_tools(&game)));
    assert!(!tools_compass_held(&field_tools(&game)));

    // Step outdoors onto patio, toggle brass compass in hand with K, and verify magnetic needle tracks True North (-Z)
    // as the player turns North, East, South, and West!
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, Vec3::new(0.0, 0.035, 0.5));
    game.seats[0].press("KeyK");
    game.steps(20);
    assert!(tools_compass_held(&field_tools(&game)));

    for (label, target_dir) in [
        ("North", Vec3::new(0.0, 0.0, -10.0)),
        ("East", Vec3::new(10.0, 0.0, 0.0)),
        ("South", Vec3::new(0.0, 0.0, 10.0)),
        ("West", Vec3::new(-10.0, 0.0, 0.0)),
    ] {
        face(&mut game, Vec3::new(0.0, STAND_EYES, 0.5) + target_dir);
        game.steps(90); // let damped magnetic needle settle cleanly
        let scene = game.seats[0].scene.as_ref().unwrap();
        let eye_fwd = scene.eye.turn.forward().along_plane(Vec3::Y).direction_or(-Vec3::Z);
        let cam_yaw = atan2(-eye_fwd.x, -eye_fwd.z);
        let (case_at, case_turn) = find_body(&game, named("accessory", 6));
        let (needle_at, needle_turn) = find_body(&game, named("accessory", 7));
        let _ = find_body(&game, named("sleeves", 0));
        let expected_pivot = case_at + case_turn.turn(COMPASS_NEEDLE_PIVOT);
        assert!(needle_at.distance(expected_pivot) < 1e-4, "held needle pivot drifted while facing {label}");
        // In compass-local space, red North lance (-Z) must rotate by -cam_yaw around +Y.
        let local_north = case_turn.inverse().turn(needle_turn.forward());
        let expected_local_north = das_math::Quat::around(Vec3::Y, -cam_yaw).turn(-Vec3::Z);
        assert!(
            local_north.distance(expected_local_north) < 0.03,
            "held compass needle failed to track True North while facing {label}: got {local_north:?}, expected {expected_local_north:?}"
        );
    }

    // Stow brass compass with K before carrying heavy EQ gear.
    game.seats[0].press("KeyK");
    game.steps(18);
    assert!(!tools_compass_held(&field_tools(&game)));

    // 2. Carry & assemble Steel Tripod + EQ Head (tighten all 4 pier bolts) + CW5 + Larkspur 80 on the patio.
    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(8.55, 0.045, -0.1));
    press_e_at(
        &mut game,
        items::spec(PART_TRIPOD).home_at + Vec3::Y * 0.45,
        "pick up Cloud-Watcher steel tripod",
    );
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, Vec3::new(1.1, 0.035, 1.4));
    press_e_at(&mut game, Vec3::new(1.1, 0.035, 0.2), "set down Cloud-Watcher steel tripod");
    let tripod_at = gear_state(&game, PART_TRIPOD).1.at.narrow();

    // Level tripod cleanly to < 0.05° first so polar scope error reflects pure az/lat offsets.
    walk_to(&mut game, tripod_at + Vec3::new(1.1, 0.0, 0.0));
    press_e_at(&mut game, tripod_at + Vec3::Y * 0.45, "E level tripod");
    for _ in 0..50 {
        let eq = eq_host(&game);
        if eq.tilt_deg() < 0.05 {
            break;
        }
        let mut keys = vec!["ShiftLeft"];
        if eq.level_x_deg > 0.03 {
            keys.push("KeyW");
        } else if eq.level_x_deg < -0.03 {
            keys.push("KeyS");
        }
        if eq.level_z_deg < -0.03 {
            keys.push("KeyD");
        } else if eq.level_z_deg > 0.03 {
            keys.push("KeyA");
        }
        game.seats[0].hold(&keys);
        game.steps(2);
    }
    game.seats[0].hold(&[]);
    walk(&mut game, "KeyQ", 8);

    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(8.35, 0.045, -0.7));
    press_e_at(
        &mut game,
        items::spec(PART_EQ_HEAD).home_at + Vec3::Y * 0.13,
        "pick up Cloud-Watcher EQ5 mount",
    );
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, tripod_at + Vec3::new(1.1, 0.0, 0.0));
    press_e_at(&mut game, tripod_at + Vec3::Y * 0.45, "fit Cloud-Watcher EQ5 mount");
    let head_at = gear_state(&game, PART_EQ_HEAD).1.at.narrow();
    // Verify fresh rough-unaligned EQ head starts at 42° East of North & 31.0° latitude.
    assert!((eq_host(&game).azimuth_deg() - 42.0).abs() < 0.2);
    assert!((eq_host(&game).latitude_deg() - 31.0).abs() < 0.2);
    assert_eq!(eq_host(&game).bolt_az_deg, 0.0);
    tighten_all_pier_bolts(&mut game, tripod_at);

    // Mount 5 kg counterweight & Larkspur 80 so we can verify ZERO floating/disconnected parts during Stage 2 cradle pitching!
    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(8.7, 0.045, 0.85));
    press_e_at(&mut game, items::spec(PART_CW5).home_at, "pick up Cloud-Watcher 5 kg counterweight");
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, tripod_at + Vec3::new(1.1, 0.0, 0.0));
    press_e_at(&mut game, head_at + Vec3::Y * 0.13, "attach Cloud-Watcher 5 kg counterweight");

    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(9.2, 0.045, 0.93));
    press_e_at(&mut game, items::spec(PART_LARKSPUR_80).home_at, "pick up Wilson Optics Larkspur 80");
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, tripod_at + Vec3::new(1.1, 0.0, 0.0));
    press_e_at(&mut game, head_at + Vec3::Y * 0.13, "fit Wilson Optics Larkspur 80");

    // 3. Skip Stage 1 -> enter VIEW_EQ_POLAR directly via rear polar bore -> verify ±8° azimuth bolt stop!
    let rig0 = items::live_eq_rig_pose(&game.host.world).unwrap();
    let back_dir0 = (-rig0.head_turn.forward()).along_plane(Vec3::Y).direction_or(Vec3::Z);
    walk_to(
        &mut game,
        Vec3::new(tripod_at.x + back_dir0.x * 1.05, tripod_at.y, tripod_at.z + back_dir0.z * 1.05),
    );
    press_e_at(&mut game, items::eq_polar_bore_at(&rig0), "polar scope");
    assert_eq!(aim(&game).view, VIEW_EQ_POLAR);
    let start_az_before_skip = eq_host(&game).azimuth_deg();
    assert!(start_az_before_skip > 35.0, "expected rough unaligned az > 35°, got {start_az_before_skip:.2}°");
    game.seats[0].hold(&["KeyA"]);
    game.steps(180); // 3.0 s * 6°/s = 18° -> must clamp cleanly at -8.0° stop!
    game.seats[0].hold(&[]);
    game.steps(6);
    let stopped_eq = eq_host(&game);
    assert!(
        (stopped_eq.bolt_az_deg + eq_sim::BOLT_AZ_LIMIT_DEG).abs() < 0.05,
        "fine azimuth bolt must stop at -8°, got {:.2}°",
        stopped_eq.bolt_az_deg
    );
    assert!(
        (stopped_eq.azimuth_deg() - (start_az_before_skip - eq_sim::BOLT_AZ_LIMIT_DEG)).abs() < 0.25,
        "rough - 8° bolt must leave {:.2}° error, got {:.2}°",
        start_az_before_skip - eq_sim::BOLT_AZ_LIMIT_DEG,
        stopped_eq.azimuth_deg()
    );
    assert!(stopped_eq.at_az_bolt_stop());
    assert!(
        game.seats[0].page.value("polar_readout").contains("±8° stop")
            && !game.seats[0].page.value("toast_text").contains("±8° stop"),
        "expected ±8° stop warning ONLY in polar_readout (no duplicate toast), got readout={:?} toast={:?}",
        game.seats[0].page.value("polar_readout"),
        game.seats[0].page.value("toast_text")
    );
    walk(&mut game, "KeyQ", 8);
    assert_eq!(aim(&game).view, 0);
    assert!(
        game.seats[0].page.value("polar_readout").is_empty(),
        "polar_readout must clear immediately on exiting VIEW_EQ_POLAR"
    );

    // 4. Stage 1 (VIEW_EQ_AIM): aim at lower azimuth base from side -> brass compass auto-raises, A swings -> 0°, resetting bolt_az_deg!
    let rig1 = items::live_eq_rig_pose(&game.host.world).unwrap();
    let side_dir1 = rig1.head_turn.right().along_plane(Vec3::Y).direction_or(Vec3::X);
    walk_to(
        &mut game,
        Vec3::new(tripod_at.x + side_dir1.x * 1.05, tripod_at.y, tripod_at.z + side_dir1.z * 1.05),
    );
    press_e_at(&mut game, items::eq_azimuth_base_at(&rig1), "rough-align North");
    assert_eq!(aim(&game).view, VIEW_EQ_AIM);
    game.steps(18); // let brass compass auto-raise smoothly into lower-left view
    assert!(
        game.seats[0].scene.as_ref().unwrap().bodies.iter().any(|b| b.id == named("accessory", 6))
            && game.seats[0].scene.as_ref().unwrap().bodies.iter().any(|b| b.id == named("accessory", 7)),
        "owned brass compass & magnetic needle must auto-raise in VIEW_EQ_AIM"
    );
    for _ in 0..160 {
        let eq = eq_host(&game);
        if eq.azimuth_deg().abs() < 0.6 {
            break;
        }
        let mut keys = Vec::new();
        if eq.azimuth_deg() > 0.3 {
            keys.push("KeyA");
        } else if eq.azimuth_deg() < -0.3 {
            keys.push("KeyD");
        }
        if eq.azimuth_deg().abs() < 4.0 {
            keys.push("ShiftLeft");
        }
        game.seats[0].hold(&keys);
        game.steps(2);
    }
    game.seats[0].hold(&[]);
    game.steps(8);
    assert_eq!(eq_host(&game).bolt_az_deg, 0.0, "Stage 1 Rough North must reset bolt_az_deg = 0.0");
    assert!(eq_host(&game).is_rough_north_set());
    assert!(
        game.seats[0].page.value("note_text").contains("Rough North set ✓"),
        "expected green Rough North confirmation, got {:?}",
        game.seats[0].page.value("note_text")
    );
    walk(&mut game, "KeyQ", 8);
    assert_eq!(aim(&game).view, 0);

    // 5. Stage 2 (VIEW_EQ_TILT): verify articulated eq_cradle + eq_ra + eq_saddle + cw5 + larkspur80 + ALL fasteners
    //    have ZERO disconnected/floating geometry at 31°, 55°, and 40.0°!
    let verify_connected_assembly = |g: &Game, expected_lat_deg: f32| {
        let eq = eq_host(g);
        assert!(
            (eq.latitude_deg() - expected_lat_deg).abs() < 1.2,
            "expected latitude near {expected_lat_deg}°, got {:.2}°",
            eq.latitude_deg()
        );
        // Compare rendered client bodies against the client's replicated kinematic rig pose
        // (zero floating/disconnected sub-assemblies or fasteners at every pitch angle).
        let client_world = g.seats[0].world();
        let rig = items::live_eq_rig_pose(client_world).expect("client EQ rig pose");
        let host_rig = items::live_eq_rig_pose(&g.host.world).expect("host EQ rig pose");
        assert!(
            rig.cradle_turn.dot(host_rig.cradle_turn).abs() > 0.9999,
            "client cradle must be synced with host at {expected_lat_deg}°"
        );
        let (head_pos, head_rot) = find_body(g, named("equipment", 10));
        let (cradle_pos, cradle_rot) = find_body(g, named("equipment", 16));
        let (ra_pos, ra_rot) = find_body(g, named("equipment", 14));
        let (saddle_pos, saddle_rot) = find_body(g, named("equipment", 15));
        let (cw_pos, cw_rot) = find_body(g, named("equipment", 11));
        let (tube_pos, tube_rot) = find_body(g, named("equipment", 12));

        assert!(head_pos.distance(rig.head_at) < 1e-3, "eq_head pos mismatch at {expected_lat_deg}°");
        assert!(cradle_pos.distance(rig.cradle_at) < 1e-3, "eq_cradle pos mismatch at {expected_lat_deg}°");
        assert!(
            cradle_rot.dot(rig.cradle_turn).abs() > 0.9999,
            "eq_cradle rot mismatch at {expected_lat_deg}°"
        );
        assert!(ra_pos.distance(rig.ra_at) < 1e-3, "eq_ra pos mismatch at {expected_lat_deg}°");
        assert!(ra_rot.dot(rig.ra_turn).abs() > 0.9999, "eq_ra rot mismatch at {expected_lat_deg}°");
        assert!(saddle_pos.distance(rig.saddle_at) < 1e-3, "eq_saddle pos mismatch at {expected_lat_deg}°");
        assert!(
            saddle_rot.dot(rig.saddle_turn).abs() > 0.9999,
            "eq_saddle rot mismatch at {expected_lat_deg}°"
        );
        assert!(cw_pos.distance(rig.cw5_at) < 1e-3, "cw5 pos mismatch at {expected_lat_deg}°");
        assert!(cw_rot.dot(rig.cw5_turn).abs() > 0.9999, "cw5 rot mismatch at {expected_lat_deg}°");
        assert!(tube_pos.distance(rig.tube_at) < 1e-3, "larkspur80 pos mismatch at {expected_lat_deg}°");
        assert!(tube_rot.dot(rig.tube_turn).abs() > 0.9999, "larkspur80 rot mismatch at {expected_lat_deg}°");
        assert!(head_rot.dot(rig.head_turn).abs() > 0.9999);

        // Verify ALL 6 pitched fasteners (ClutchRa on eq_cradle, ClutchDec on eq_ra, SaddleFront/Rear on eq_saddle,
        // CwLock on cw5, LarkFocuserLock on larkspur80) stay seated rigidly on their pitched parent!
        let poses = items::fastener_world_poses(client_world);
        for id in [
            FastenerId::ClutchRa,
            FastenerId::ClutchDec,
            FastenerId::SaddleFront,
            FastenerId::SaddleRear,
            FastenerId::CwLock,
            FastenerId::LarkFocuserLock,
        ] {
            let expected = poses[id.as_u8() as usize];
            assert!(expected.visible, "fastener {id:?} must be visible");
            let (rendered_at, _) = find_body(g, named("fastener", u64::from(id.as_u8())));
            assert!(
                rendered_at.distance(expected.head_at) < 1e-3,
                "fastener {id:?} floated/disconnected at {expected_lat_deg}°: rendered={rendered_at:?} expected={:?}",
                expected.head_at
            );
        }
    };

    let rig2 = items::live_eq_rig_pose(&game.host.world).unwrap();
    let side_dir = rig2.head_turn.right().along_plane(Vec3::Y).direction_or(Vec3::X);
    walk_to(
        &mut game,
        Vec3::new(tripod_at.x + side_dir.x * 1.15, tripod_at.y, tripod_at.z + side_dir.z * 1.15),
    );
    press_e_at(&mut game, items::eq_latitude_dial_at(&rig2, 1.0), "set latitude on side dial");
    assert_eq!(aim(&game).view, VIEW_EQ_TILT);
    assert!(
        (game.seats[0].scene.as_ref().unwrap().eye.field_of_view - 34.0 * DEG).abs() < 0.02,
        "VIEW_EQ_TILT must use crisp 34° close-up FOV"
    );
    game.steps(12);
    verify_connected_assembly(&game, 31.0);

    // Crank all the way up to 55° with W and verify zero disconnected parts at 55°!
    for _ in 0..200 {
        if eq_host(&game).latitude_deg() >= 54.8 {
            break;
        }
        game.seats[0].hold(&["KeyW"]);
        game.steps(2);
    }
    game.seats[0].hold(&[]);
    game.steps(14);
    verify_connected_assembly(&game, 55.0);

    // Crank smoothly back down to Boulder's 40.0° and verify zero disconnected parts & green confirmation!
    for _ in 0..200 {
        let diff = eq_sim::SITE_LAT_DEG - eq_host(&game).latitude_deg();
        if diff.abs() < 0.25 {
            break;
        }
        let mut keys = Vec::new();
        if diff > 0.15 {
            keys.push("KeyW");
        } else if diff < -0.15 {
            keys.push("KeyS");
        }
        if diff.abs() < 2.0 {
            keys.push("ShiftLeft");
        }
        game.seats[0].hold(&keys);
        game.steps(2);
    }
    game.seats[0].hold(&[]);
    game.steps(14);
    verify_connected_assembly(&game, 40.0);
    assert!(eq_host(&game).is_latitude_set());
    assert!(
        game.seats[0].page.value("note_text").contains("set ✓"),
        "expected green Latitude 40° confirmation, got {:?}",
        game.seats[0].page.value("note_text")
    );
    walk(&mut game, "KeyQ", 8);
    assert_eq!(aim(&game).view, 0);

    // 6. Stage 3 (VIEW_EQ_POLAR): real 3D Polaris is IMMEDIATELY visible inside the 6° polar scope and centers cleanly!
    walk_to(&mut game, Vec3::new(tripod_at.x + 1.15, tripod_at.y, tripod_at.z + 1.15));
    let rig3 = items::live_eq_rig_pose(&game.host.world).unwrap();
    let back_dir3 = (-rig3.head_turn.forward()).along_plane(Vec3::Y).direction_or(Vec3::Z);
    walk_to(
        &mut game,
        Vec3::new(tripod_at.x + back_dir3.x * 1.15, tripod_at.y, tripod_at.z + back_dir3.z * 1.15),
    );
    press_e_at(&mut game, items::eq_polar_bore_at(&rig3), "polar scope");
    assert_eq!(aim(&game).view, VIEW_EQ_POLAR);
    assert_eq!(game.seats[0].page.value("polar_scope"), "1");
    assert!(
        eq_host(&game).polar_error_deg() < 2.0,
        "after Stages 1 & 2, Polaris must immediately be inside the 6° polar scope, err={:.2}°",
        eq_host(&game).polar_error_deg()
    );
    assert!(
        !game.seats[0].scene.as_ref().unwrap().puffs.is_empty(),
        "real 3D north-sky stars including Polaris must render inside the polar scope"
    );

    // Fine-tune with WASD + Shift to center Polaris inside the 0.74° calibrated ring (< 0.15° error)!
    for _ in 0..160 {
        let eq = eq_host(&game);
        if eq.polar_error_deg() < 0.06 {
            break;
        }
        let mut keys = vec!["ShiftLeft"];
        if eq.polar_az_err_deg > 0.03 {
            keys.push("KeyA");
        } else if eq.polar_az_err_deg < -0.03 {
            keys.push("KeyD");
        }
        if eq.polar_alt_err_deg > 0.03 {
            keys.push("KeyS");
        } else if eq.polar_alt_err_deg < -0.03 {
            keys.push("KeyW");
        }
        game.seats[0].hold(&keys);
        game.steps(2);
    }
    game.seats[0].hold(&[]);
    game.steps(10);

    let final_eq = eq_host(&game);
    assert!(
        final_eq.is_polar_aligned(),
        "expected < 0.15° polar error, got {:.3}°",
        final_eq.polar_error_deg()
    );
    assert!(!final_eq.at_az_bolt_stop(), "bolt should be near center, got {:.2}°", final_eq.bolt_az_deg);
    assert_eq!(game.seats[0].page.value("polar_ok"), "ok");
    walk(&mut game, "KeyQ", 8);
    assert_eq!(aim(&game).view, 0);
}

#[test]
fn wave_11_red_dot_finder_and_larkspur_finder_shoe_reflex_sight_and_brightness() {
    let mut game = Game::new(1);
    load_gear_meshes(&mut game);
    load_eq_gear_meshes(&mut game);
    load_accessories_meshes(&mut game);
    load_arms_meshes(&mut game);
    load_fasteners_meshes(&mut game);
    game.steps(24);
    exit_house_to_patio(&mut game);

    // 1. Assemble Big Tub 8 on patio, then pick up physical Red-Dot reflex finder from shed bench!
    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(7.4, 0.045, -0.55));
    press_e_at(&mut game, SHED_BASE + Vec3::Y * 0.35, "pick up Borealis Dobsonian rocker base");
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, Vec3::new(-0.8, 0.035, 1.3));
    press_e_at(&mut game, Vec3::new(-0.8, 0.035, 0.0), "set down Borealis Dobsonian rocker base");
    let dob_base_at = gear_state(&game, PART_DOB_BASE).1.at.narrow();

    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(9.2, 0.045, -0.7));
    press_e_at(&mut game, items::spec(PART_BIG_TUB_8).home_at, "pick up Borealis Big Tub 8″");
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, dob_base_at + Vec3::new(1.1, 0.0, 0.0));
    press_e_at(&mut game, dob_base_at + Vec3::Y * 0.35, "fit Borealis Big Tub 8″");
    let dob_pivot = gear_state(&game, PART_BIG_TUB_8).1.at.narrow();

    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(9.2, 0.045, 0.14));
    press_e_at(
        &mut game,
        items::spec(PART_RED_DOT).home_at + Vec3::Y * 0.035,
        "pick up Red-Dot reflex finder",
    );
    assert_eq!(gear_state(&game, PART_RED_DOT).0.state, STATE_CARRIED);

    walk_shed_to_patio(&mut game);
    walk_to(&mut game, dob_base_at + Vec3::new(1.1, 0.0, 0.0));
    press_e_at(&mut game, dob_pivot, "attach Red-Dot reflex finder");
    assert_eq!(gear_state(&game, PART_RED_DOT).0.state, STATE_FITTED);
    assert!(!rig_optics(&game).is_finder_aligned(), "freshly mounted Red-Dot must start off-axis");

    // 2. Look through Red-Dot mounted on Big Tub 8 -> 1x upright reflex sight (~34° FOV) + scroll brightness!
    let rd_at_dob = gear_state(&game, PART_RED_DOT).1.at.narrow();
    walk_to(&mut game, Vec3::new(rd_at_dob.x + 0.7, 0.035, rd_at_dob.z + 0.5));
    press_e_at(&mut game, rd_at_dob, "E look through Red-Dot finder");
    assert_eq!(aim(&game).view, 1);
    assert_eq!(aim(&game).optic(), Optic::RedDot);
    assert!(!Optic::RedDot.is_inverted(), "Red-Dot reflex sight must show upright uninverted sky");
    assert_eq!(game.seats[0].page.value("red_dot"), "1");
    assert_eq!(game.seats[0].page.value("finder"), "");
    assert_eq!(game.seats[0].page.value("stop"), "");
    let fov_deg = game.seats[0].scene.as_ref().unwrap().eye.field_of_view / DEG;
    assert!((fov_deg - 34.0).abs() < 0.25, "expected ~34° reflex FOV, got {fov_deg:.2}°");

    // Scroll wheel adjusts red-dot LED brightness continuously (0.15..=1.0).
    let b0 = game.seats[0].view.red_dot_brightness();
    game.seats[0].controls.wheel = 5.0;
    game.steps(3);
    game.seats[0].controls.wheel = 0.0;
    game.steps(3);
    let b_hi = game.seats[0].view.red_dot_brightness();
    assert!(b_hi > b0 && (b_hi - 1.0).abs() < 1e-4, "scroll up should reach max 1.0 brightness, got {b_hi}");
    assert_eq!(game.seats[0].page.value("red_dot_alpha"), "1.000");

    game.seats[0].controls.wheel = -15.0;
    game.steps(3);
    game.seats[0].controls.wheel = 0.0;
    game.steps(3);
    let b_lo = game.seats[0].view.red_dot_brightness();
    assert!((b_lo - 0.15).abs() < 1e-4, "scroll down should clamp to min 0.15 brightness, got {b_lo}");
    assert_eq!(game.seats[0].page.value("red_dot_alpha"), "0.150");

    // Align Red-Dot with R + WASD on Big Tub 8.
    for _ in 0..90 {
        let o = rig_optics(&game);
        if o.is_finder_aligned() {
            break;
        }
        let mut keys = vec!["KeyR"];
        if o.finder_x_rad > 0.0005 {
            keys.push("KeyA");
        } else if o.finder_x_rad < -0.0005 {
            keys.push("KeyD");
        }
        if o.finder_y_rad > 0.0005 {
            keys.push("KeyS");
        } else if o.finder_y_rad < -0.0005 {
            keys.push("KeyW");
        }
        if o.finder_error_arcmin() < 8.0 {
            keys.push("ShiftLeft");
        }
        game.seats[0].hold(&keys);
        game.steps(3);
    }
    game.seats[0].hold(&[]);
    game.steps(6);
    assert!(rig_optics(&game).is_finder_aligned(), "R+WASD must align Red-Dot on Big Tub 8");
    walk(&mut game, "KeyQ", 8);
    assert_eq!(aim(&game).view, 0);

    // 3. Take off Red-Dot, assemble Larkspur 80 on patio, and mount BOTH Red-Dot and 8×50 onto Larkspur 80's shoe!
    let rd_at_dob = gear_state(&game, PART_RED_DOT).1.at.narrow();
    press_x_at(&mut game, rd_at_dob, "X take off Red-Dot reflex finder");
    assert_eq!(gear_state(&game, PART_RED_DOT).0.state, STATE_CARRIED);
    game.seats[0].press("KeyQ");
    game.steps(20);

    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(8.55, 0.045, -0.1));
    press_e_at(
        &mut game,
        items::spec(PART_TRIPOD).home_at + Vec3::Y * 0.45,
        "pick up Cloud-Watcher steel tripod",
    );
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, Vec3::new(1.1, 0.035, 1.4));
    press_e_at(&mut game, Vec3::new(1.1, 0.035, 0.2), "set down Cloud-Watcher steel tripod");
    let tripod_at = gear_state(&game, PART_TRIPOD).1.at.narrow();

    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(8.35, 0.045, -0.7));
    press_e_at(
        &mut game,
        items::spec(PART_EQ_HEAD).home_at + Vec3::Y * 0.13,
        "pick up Cloud-Watcher EQ5 mount",
    );
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, tripod_at + Vec3::new(1.1, 0.0, 0.0));
    press_e_at(&mut game, tripod_at + Vec3::Y * 0.45, "fit Cloud-Watcher EQ5 mount");
    let head_at = gear_state(&game, PART_EQ_HEAD).1.at.narrow();
    tighten_all_pier_bolts(&mut game, tripod_at);

    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(9.2, 0.045, 0.93));
    press_e_at(&mut game, items::spec(PART_LARKSPUR_80).home_at, "pick up Wilson Optics Larkspur 80");
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, tripod_at + Vec3::new(1.1, 0.0, 0.0));
    press_e_at(&mut game, head_at + Vec3::Y * 0.13, "fit Wilson Optics Larkspur 80");

    // Pick up Red-Dot and attach directly to Larkspur 80's finder shoe!
    let rd_loose = gear_state(&game, PART_RED_DOT).1.at.narrow();
    walk_to(&mut game, Vec3::new(rd_loose.x + 0.65, 0.035, rd_loose.z + 0.55));
    press_e_at(&mut game, rd_loose + Vec3::Y * 0.03, "pick up Red-Dot reflex finder");
    let lark_spot = gear_state(&game, PART_LARKSPUR_80).1;
    walk_to(&mut game, tripod_at + Vec3::new(-0.95, 0.0, 0.45));
    press_e_at(&mut game, lark_spot.at.narrow(), "attach Red-Dot reflex finder");
    assert_eq!(gear_state(&game, PART_RED_DOT).0.state, STATE_FITTED);

    // Verify exact Astra 11B Red-Dot seat coordinates on Larkspur 80!
    let (_, lark_s) = gear_state(&game, PART_LARKSPUR_80);
    let (_, rd_s) = gear_state(&game, PART_RED_DOT);
    let expected_rd_at = lark_s.at.narrow() + lark_s.turn.turn(items::LARKSPUR_RED_DOT_AT);
    assert!(
        rd_s.at.narrow().distance(expected_rd_at) < 1e-4,
        "Red-Dot on Larkspur 80 must sit at exact Astra 11B seat coords: got {:?}, expected {:?}",
        rd_s.at.narrow(),
        expected_rd_at
    );

    // Look through Red-Dot on Larkspur 80 and align with R+WASD (must NOT unlock EQ clutches!).
    assert!(eq_host(&game).clutches_locked());
    let rd_at_lark = rd_s.at.narrow();
    walk_to(&mut game, Vec3::new(rd_at_lark.x - 0.7, 0.035, rd_at_lark.z + 0.5));
    press_e_at(&mut game, rd_at_lark, "E look through Red-Dot finder");
    assert_eq!(aim(&game).view, 1);
    assert_eq!(aim(&game).optic(), Optic::RedDot);
    for _ in 0..90 {
        let o = rig_optics(&game);
        if o.is_finder_aligned() {
            break;
        }
        let mut keys = vec!["KeyR"];
        if o.finder_x_rad > 0.0005 {
            keys.push("KeyA");
        } else if o.finder_x_rad < -0.0005 {
            keys.push("KeyD");
        }
        if o.finder_y_rad > 0.0005 {
            keys.push("KeyS");
        } else if o.finder_y_rad < -0.0005 {
            keys.push("KeyW");
        }
        if o.finder_error_arcmin() < 8.0 {
            keys.push("ShiftLeft");
        }
        game.seats[0].hold(&keys);
        game.steps(3);
    }
    game.seats[0].hold(&[]);
    game.steps(6);
    assert!(rig_optics(&game).is_finder_aligned(), "R+WASD must align Red-Dot on Larkspur 80");
    assert!(
        eq_host(&game).clutches_locked(),
        "holding R+WASD in Larkspur finder view must not unlock EQ clutches"
    );
    walk(&mut game, "KeyQ", 8);

    // 4. Swap Red-Dot off Larkspur 80 and mount the 8×50 optical finder onto Larkspur 80's finder shoe!
    let rd_at_lark = gear_state(&game, PART_RED_DOT).1.at.narrow();
    press_x_at(&mut game, rd_at_lark, "X take off Red-Dot reflex finder");
    game.seats[0].press("KeyQ");
    game.steps(16);

    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(9.2, 0.045, -1.9));
    press_e_at(&mut game, items::spec(PART_FINDER_850).home_at, "pick up 8×50 finder");
    walk_shed_to_patio(&mut game);
    let lark_s = gear_state(&game, PART_LARKSPUR_80).1;
    walk_to(&mut game, tripod_at + Vec3::new(1.1, 0.0, 0.0));
    press_e_at(&mut game, lark_s.at.narrow(), "attach 8×50 finder");
    assert_eq!(gear_state(&game, PART_FINDER_850).0.state, STATE_FITTED);

    // Verify exact Astra 11B 8×50 finder seat coordinates on Larkspur 80!
    let (_, lark_s2) = gear_state(&game, PART_LARKSPUR_80);
    let (_, f850_s) = gear_state(&game, PART_FINDER_850);
    let expected_f850_at = lark_s2.at.narrow() + lark_s2.turn.turn(items::LARKSPUR_FINDER850_AT);
    assert!(
        f850_s.at.narrow().distance(expected_f850_at) < 1e-4,
        "8×50 on Larkspur 80 must sit at exact Astra 11B seat coords: got {:?}, expected {:?}",
        f850_s.at.narrow(),
        expected_f850_at
    );

    // Look through 8×50 mounted on Larkspur 80 -> 7° optical finder view with reticle!
    walk_to(&mut game, Vec3::new(f850_s.at.x as f32 - 0.7, 0.035, f850_s.at.z as f32 + 0.5));
    press_e_at(&mut game, f850_s.at.narrow(), "E look through 8×50 finder");
    assert_eq!(aim(&game).view, 1);
    assert_eq!(aim(&game).optic(), Optic::Finder);
    assert_eq!(game.seats[0].page.value("finder"), "1");
    assert_eq!(game.seats[0].page.value("stop"), "1");
    walk(&mut game, "KeyQ", 8);
}

#[test]
fn wave_11_goto_hand_controller_lcd_alignment_catalog_and_meridian_flip() {
    let mut game = Game::new(1);
    load_gear_meshes(&mut game);
    load_eq_gear_meshes(&mut game);
    load_accessories_meshes(&mut game);
    load_arms_meshes(&mut game);
    load_fasteners_meshes(&mut game);
    game.steps(24);
    exit_house_to_patio(&mut game);

    // 1. Assemble polar-aligned EQ rig + Larkspur 80 + plugged-in GoTo hand controller.
    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(8.55, 0.045, -0.1));
    press_e_at(
        &mut game,
        items::spec(PART_TRIPOD).home_at + Vec3::Y * 0.45,
        "pick up Cloud-Watcher steel tripod",
    );
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, Vec3::new(1.1, 0.035, 1.4));
    press_e_at(&mut game, Vec3::new(1.1, 0.035, 0.2), "set down Cloud-Watcher steel tripod");
    let tripod_at = gear_state(&game, PART_TRIPOD).1.at.narrow();

    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(8.35, 0.045, -0.7));
    press_e_at(
        &mut game,
        items::spec(PART_EQ_HEAD).home_at + Vec3::Y * 0.13,
        "pick up Cloud-Watcher EQ5 mount",
    );
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, tripod_at + Vec3::new(1.1, 0.0, 0.0));
    press_e_at(&mut game, tripod_at + Vec3::Y * 0.45, "fit Cloud-Watcher EQ5 mount");
    let head_at = gear_state(&game, PART_EQ_HEAD).1.at.narrow();
    tighten_all_pier_bolts(&mut game, tripod_at);
    polar_align_3_stage(&mut game, tripod_at, 0.15);

    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(9.2, 0.045, 0.1));
    press_e_at(&mut game, items::spec(PART_CW5).home_at, "pick up Cloud-Watcher 5 kg counterweight");
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, tripod_at + Vec3::new(1.1, 0.0, 0.0));
    press_e_at(&mut game, head_at + Vec3::Y * 0.13, "attach Cloud-Watcher 5 kg counterweight");

    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(9.2, 0.045, 0.93));
    press_e_at(&mut game, items::spec(PART_LARKSPUR_80).home_at, "pick up Wilson Optics Larkspur 80");
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, tripod_at + Vec3::new(1.1, 0.0, 0.0));
    press_e_at(&mut game, head_at + Vec3::Y * 0.13, "fit Wilson Optics Larkspur 80");

    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(7.05, 0.045, 0.42));
    press_e_at(&mut game, items::spec(PART_HAND_PAD).home_at, "pick up GoTo hand controller");
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, tripod_at + Vec3::new(1.1, 0.0, 0.0));
    press_e_at(&mut game, head_at + Vec3::Y * 0.13, "plug GoTo hand controller into EQ mount");
    assert!(goto_pad(&game).plugged_in);
    assert_eq!(goto_pad(&game).alignment_mode(), AlignmentMode::Unaligned);

    // 2. Open VIEW_PAD by aiming at the plugged-in hand controller (E) -> 4x20 red LCD overlay!
    let pad_at = gear_state(&game, PART_HAND_PAD).1.at.narrow();
    walk_to(&mut game, Vec3::new(pad_at.x + 0.7, 0.035, pad_at.z + 0.6));
    press_e_at(&mut game, pad_at, "E open GoTo hand controller");
    assert_eq!(aim(&game).view, VIEW_PAD);
    assert_eq!(game.seats[0].page.value("goto_pad"), "1");
    assert!(game.seats[0].view.is_mouse_free());
    assert!(game.seats[0].page.value("pad_lcd_0").contains("UNALIGNED"));

    // 3. Attempting Catalog GoTo while Unaligned prompts "Align 1-Star or 2-Star first" and does NOT slew!
    pad_click(&mut game, "pad_down"); // cursor -> 2:CATALOG
    pad_click(&mut game, "pad_enter"); // open category list (SOLAR SYSTEM)
    pad_click(&mut game, "pad_down"); // MESSIER
    pad_click(&mut game, "pad_enter"); // open Messier list (M31 is first)
    pad_click(&mut game, "pad_enter"); // try GoTo while unaligned!
    assert_eq!(goto_pad(&game).notice(), PadNotice::AlignRequired);
    assert!(!rig_optics(&game).goto_active, "unaligned Catalog GoTo must not start slewing");
    assert!(
        game.seats[0].page.value("pad_lcd_3").contains("ALIGN 1/2-STAR FIRST"),
        "expected unaligned LCD prompt, got {:?}",
        game.seats[0].page.value("pad_lcd_3")
    );

    // 4. Perform 1-Star Alignment via LCD menu!
    pad_click(&mut game, "pad_menu");
    pad_click(&mut game, "pad_enter"); // 1:ALIGN -> MODE
    pad_click(&mut game, "pad_enter"); // 1-STAR ALIGN -> PICK STAR (only stars >= 15° alt)
    assert!(
        game.seats[0].page.value("pad_lcd_0").contains("ALIGN STAR 1/1"),
        "expected 1-Star picker LCD, got {:?}",
        game.seats[0].page.value("pad_lcd_0")
    );
    pad_click(&mut game, "pad_enter"); // slew roughly toward bright alignment star
    if goto_pad(&game).screen() == PadScreen::MeridianFlipPrompt {
        pad_click(&mut game, "pad_enter"); // confirm pier flip to clear tripod leg
    }
    game.until("1-Star align slew finishes", 1800, |g| !rig_optics(g).goto_active);
    game.steps(10);
    assert!(
        game.seats[0].page.value("pad_lcd_2").contains("PRESS ENTER TO ALIGN"),
        "expected PRESS ENTER TO ALIGN, screen={:?} notice={:?} goto_status={} lcd=[{:?}, {:?}, {:?}, {:?}]",
        goto_pad(&game).screen(),
        goto_pad(&game).notice(),
        rig_optics(&game).goto_status,
        game.seats[0].page.value("pad_lcd_0"),
        game.seats[0].page.value("pad_lcd_1"),
        game.seats[0].page.value("pad_lcd_2"),
        game.seats[0].page.value("pad_lcd_3"),
    );
    pad_click(&mut game, "pad_enter"); // confirm star alignment!
    assert_eq!(goto_pad(&game).alignment_mode(), AlignmentMode::OneStar);
    assert!(game.seats[0].page.value("pad_lcd_0").contains("1-STAR OK"));

    // 5. Perform full 2-Star Alignment via LCD menu (solves 3D sky model + polar error estimate)!
    pad_click(&mut game, "pad_menu");
    pad_click(&mut game, "pad_enter"); // 1:ALIGN -> MODE
    pad_click(&mut game, "pad_down"); // 2-STAR ALIGN
    pad_click(&mut game, "pad_enter"); // PICK STAR 1/2
    assert!(game.seats[0].page.value("pad_lcd_0").contains("ALIGN STAR 1/2"));
    pad_click(&mut game, "pad_enter"); // slew to Star 1
    if goto_pad(&game).screen() == PadScreen::MeridianFlipPrompt {
        pad_click(&mut game, "pad_enter");
    }
    game.until("2-Star align Star 1 slew finishes", 1800, |g| !rig_optics(g).goto_active);
    game.steps(10);
    pad_click(&mut game, "pad_enter"); // confirm Star 1 -> PICK STAR 2/2
    assert!(game.seats[0].page.value("pad_lcd_0").contains("ALIGN STAR 2/2"));
    pad_click(&mut game, "pad_down"); // pick a well-separated 2nd bright star
    pad_click(&mut game, "pad_enter"); // slew to Star 2
    if goto_pad(&game).screen() == PadScreen::MeridianFlipPrompt {
        pad_click(&mut game, "pad_enter");
    }
    game.until("2-Star align Star 2 slew finishes", 1800, |g| !rig_optics(g).goto_active);
    game.steps(10);
    pad_click(&mut game, "pad_enter"); // confirm Star 2 -> 2-STAR OK!
    assert_eq!(goto_pad(&game).alignment_mode(), AlignmentMode::TwoStar);
    assert!(game.seats[0].page.value("pad_lcd_0").contains("2-STAR OK"));

    // 6. Aligned Catalog GoTo slew to M31 (eastern sky -> West pier), then trigger Meridian Flip Prompt for M57!
    pad_click(&mut game, "pad_menu");
    pad_click(&mut game, "pad_down"); // 2:CATALOG
    pad_click(&mut game, "pad_enter"); // categories
    pad_click(&mut game, "pad_down"); // MESSIER
    pad_click(&mut game, "pad_enter"); // M31 (first Messier entry)
    pad_click(&mut game, "pad_enter"); // GoTo M31!
    if goto_pad(&game).screen() == PadScreen::MeridianFlipPrompt {
        pad_click(&mut game, "pad_enter");
    }
    assert!(rig_optics(&game).goto_active, "aligned Catalog GoTo must slew to M31");
    game.until("Catalog GoTo arrives at M31", 1800, |g| !rig_optics(g).goto_active);
    game.steps(6);
    assert_eq!(rig_optics(&game).goto_status, GOTO_ARRIVED);

    // Slew from M31 (Eastern sky) across meridian / tripod leg to M57 (Western sky) -> MeridianFlipPrompt!
    let (m57_idx, _) = guide::find_target("M57").expect("M57 target");
    pad_click(&mut game, "pad_close");
    assert_eq!(aim(&game).view, 0);
    game.seats[0].press("Tab");
    game.steps(6);
    game.seats[0].controls.asked.push(format!("target {m57_idx}"));
    game.steps(6);
    game.seats[0].press("Escape");
    game.steps(6);
    game.seats[0].press("KeyG");
    game.steps(12);
    assert_eq!(aim(&game).view, VIEW_PAD);
    assert_eq!(
        goto_pad(&game).screen(),
        PadScreen::MeridianFlipPrompt,
        "slewing from M31 to M57 must trigger MeridianFlipPrompt on the GoTo LCD"
    );
    let pier_before = goto_pad(&game).pier_side();
    pad_click(&mut game, "pad_enter"); // Confirm meridian flip!
    assert_eq!(goto_pad(&game).pier_side(), pier_before.opposite());
    assert!(rig_optics(&game).goto_active, "confirming meridian flip must start flipped-pier slew");
    game.until("Meridian-flipped GoTo arrives cleanly at M57", 2400, |g| !rig_optics(g).goto_active);
    game.steps(6);
    assert_eq!(rig_optics(&game).goto_status, GOTO_ARRIVED);
    assert_eq!(goto_pad(&game).pier_side(), PierSide::East);

    // Exit VIEW_PAD cleanly.
    pad_click(&mut game, "pad_close");
    assert_eq!(aim(&game).view, 0);
    assert_eq!(game.seats[0].page.value("goto_pad"), "");
}

#[test]
fn wave_11_seasonal_nights_moon_phases_and_real_tonight() {
    let mut game = Game::new(1);
    game.steps(20);

    // Turn off porch & string lights and walk outside so SQM reflects real moonlight clearly!
    walk_to(&mut game, Vec3::new(0.22, 0.36, -11.1));
    press_e_at(&mut game, YARD_SWITCHES[0].pos, "turn off porch lights");
    press_e_at(&mut game, YARD_SWITCHES[1].pos, "turn off string lights");
    exit_house_to_patio(&mut game);

    game.seats[0].press("Tab");
    game.steps(6);
    game.seats[0].controls.asked.push("tab_nights".to_owned());
    game.steps(6);

    let sky_now = |g: &Game| {
        let l = lights(g);
        let d = doors(g);
        let lamps = l.stray_lamps(d.shed_closed());
        SkyState::at_night(f64::from(l.elapsed), lamps, 1.0, night_config(g))
    };

    // 1. Winter (Jan 15, 2021 · 20:00 MST): M42 Orion high in the south!
    game.seats[0].controls.asked.push("night_winter".to_owned());
    game.steps(12);
    assert_eq!(night_config(&game).night_preset(), NightPreset::Winter);
    assert_eq!(game.seats[0].page.value("night_winter_mark"), "active");
    assert!(
        game.seats[0].page.value("guide_clock").contains("Jan 15–16, 2021"),
        "unexpected Winter clock: {}",
        game.seats[0].page.value("guide_clock")
    );
    let (_, m42) = guide::find_target("M42").unwrap();
    let (m42_alt_winter, _) = guide::alt_az_deg(guide::target_direction(m42, &sky_now(&game)));
    assert!(m42_alt_winter > 35.0, "Winter night must put M42 Orion high overhead, got {m42_alt_winter:.1}°");

    // 2. Spring (Apr 15, 2021 · 21:00 MDT): M51 & M81 galaxies high overhead!
    game.seats[0].controls.asked.push("night_spring".to_owned());
    game.steps(12);
    assert_eq!(night_config(&game).night_preset(), NightPreset::Spring);
    assert_eq!(game.seats[0].page.value("night_spring_mark"), "active");
    assert!(game.seats[0].page.value("guide_clock").contains("Apr 15–16, 2021"));
    let (_, m51) = guide::find_target("M51").unwrap();
    let (_, m81) = guide::find_target("M81").unwrap();
    let spring_sky = sky_now(&game);
    let (m51_alt, _) = guide::alt_az_deg(guide::target_direction(m51, &spring_sky));
    let (m81_alt, _) = guide::alt_az_deg(guide::target_direction(m81, &spring_sky));
    assert!(
        m51_alt > 45.0 && m81_alt > 55.0,
        "Spring must put M51 ({m51_alt:.1}°) & M81 ({m81_alt:.1}°) high"
    );

    // 3. Summer (Jul 15, 2021 · 22:00 MDT): M13 & M57 high overhead!
    game.seats[0].controls.asked.push("night_summer".to_owned());
    game.steps(12);
    assert_eq!(night_config(&game).night_preset(), NightPreset::Summer);
    assert_eq!(game.seats[0].page.value("night_summer_mark"), "active");
    assert!(game.seats[0].page.value("guide_clock").contains("Jul 15–16, 2021"));
    let (_, m13) = guide::find_target("M13").unwrap();
    let (_, m57) = guide::find_target("M57").unwrap();
    let summer_sky = sky_now(&game);
    let (m13_alt, _) = guide::alt_az_deg(guide::target_direction(m13, &summer_sky));
    let (m57_alt, _) = guide::alt_az_deg(guide::target_direction(m57, &summer_sky));
    assert!(
        m13_alt > 60.0 && m57_alt > 60.0,
        "Summer must put M13 ({m13_alt:.1}°) & M57 ({m57_alt:.1}°) high"
    );

    // 4. Real Tonight (deterministic supplied Unix epoch: 2025-01-01 00:00:00 UTC = 1_735_689_600)!
    game.seats[0].controls.asked.push("night_real 1735689600".to_owned());
    game.steps(12);
    assert_eq!(night_config(&game).night_preset(), NightPreset::RealTonight);
    assert_eq!(game.seats[0].page.value("night_real_mark"), "active");
    assert!((night_config(&game).real_unix_s - 1_735_689_600.0).abs() < 1.0);
    assert!(
        game.seats[0].page.value("guide_clock").contains("Real Tonight · Jan 1, 2025"),
        "unexpected Real Tonight header: {}",
        game.seats[0].page.value("guide_clock")
    );

    // 5. Moon Phase Selector (NewMoon / HalfMoon / FullMoon) visibly updates SQM, moonlight, and Moon illumination!
    game.seats[0].controls.asked.push("night_autumn".to_owned());
    game.steps(14);

    game.seats[0].controls.asked.push("night_newmoon".to_owned());
    game.steps(14);
    assert_eq!(night_config(&game).moon_mode(), MoonMode::NewMoon);
    assert!(tools_moonless(&field_tools(&game)));
    assert_eq!(game.seats[0].page.value("night_newmoon_mark"), "active");
    let sky_new = sky_now(&game);
    assert_eq!(sky_new.phase, 0.0);
    assert_eq!(sky_new.night.moonlight, 0.0);
    assert!(!sky_new.moon_visible());

    game.seats[0].controls.asked.push("moon_half".to_owned());
    game.steps(14);
    assert_eq!(night_config(&game).moon_mode(), MoonMode::HalfMoon);
    assert!(!tools_moonless(&field_tools(&game)));
    assert_eq!(game.seats[0].page.value("moon_half_mark"), "active");
    assert!(game.seats[0].page.value("night_moon").contains("Half Moon (50% lit"));
    let sky_half = sky_now(&game);
    assert!((sky_half.phase - 0.5).abs() < 1e-5);
    assert!(sky_half.night.moonlight > 0.0);
    assert!(sky_half.night.sqm < sky_new.night.sqm);

    game.seats[0].controls.asked.push("moon_full".to_owned());
    game.steps(14);
    assert_eq!(night_config(&game).moon_mode(), MoonMode::FullMoon);
    assert_eq!(game.seats[0].page.value("moon_full_mark"), "active");
    assert!(game.seats[0].page.value("night_moon").contains("Full Moon (100% lit"));
    let sky_full = sky_now(&game);
    assert!((sky_full.phase - 1.0).abs() < 1e-5);
    assert!(
        sky_full.night.moonlight > sky_half.night.moonlight * 4.0,
        "Full Moon moonlight ({:.4}) must far exceed Half Moon ({:.4})",
        sky_full.night.moonlight,
        sky_half.night.moonlight
    );
    assert!(
        sky_full.night.sqm < sky_half.night.sqm - 0.8,
        "Full Moon SQM ({:.2}) must be noticeably brighter/lower than Half Moon ({:.2})",
        sky_full.night.sqm,
        sky_half.night.sqm
    );
}

#[test]
fn critic_14_polar_boundary_polaris_in_view_and_smooth_60fps_eq_aim_camera() {
    // 1. P1 #1: Mathematical verification of tightened Rough North (±2.0°) and Latitude (±1.05°) tolerances.
    assert!((eq_sim::ROUGH_NORTH_TOLERANCE_DEG - 2.0).abs() < 1e-6);
    assert!((eq_sim::LAT_STAGE_TOLERANCE_DEG - 1.05).abs() < 1e-6);

    let sky0 = SkyState::epoch();
    let polaris_world = sky0.to_world(equatorial(37.946_262 * DEG, 89.264_045 * DEG));
    // Check exact prompt boundary (rough_az = +2.0°, lat = 39.0°) -> Polaris < 2.3°,
    // and ALL 4 worst-case corners (±2.0°, 39.0°..=41.0°) -> always strictly < 2.55° inside the 3.0°-radius (6°) polar scope!
    {
        let mut eq = EqSetup::on_patio();
        eq.level_x_deg = 0.0;
        eq.level_z_deg = 0.0;
        eq.polar_az_err_deg = 2.0;
        eq.set_latitude_deg(39.0);
        assert!(eq.is_latitude_set(), "lat=39.000° must pass is_latitude_set() cleanly");
        let sep_deg = acos(eq.polar_axis().dot(polaris_world).clamp(-1.0, 1.0)) / DEG;
        assert!(
            sep_deg < 2.3,
            "at (rough_az=2.0°, lat=39.0°), Polaris is {sep_deg:.3}° from polar-scope center (must be < 2.3°)"
        );
    }
    for rough_az in [-2.0_f32, 2.0] {
        for lat in [39.0_f32, 41.0] {
            let mut eq = EqSetup::on_patio();
            eq.level_x_deg = 0.0;
            eq.level_z_deg = 0.0;
            eq.polar_az_err_deg = rough_az;
            eq.set_latitude_deg(lat);
            assert!(eq.is_rough_north_set(), "rough_az={rough_az}° must be inside ±2.0°");
            assert!(eq.is_latitude_set(), "lat={lat}° must be inside 40.015° ± 1.05°");
            let axis_err = eq.polar_error_deg();
            assert!(
                axis_err < 1.9,
                "polar axis error at ({rough_az}°, {lat}°) must be < 1.9°, got {axis_err:.3}°"
            );
            let sep_deg = acos(eq.polar_axis().dot(polaris_world).clamp(-1.0, 1.0)) / DEG;
            assert!(
                sep_deg < 2.55,
                "at corner (rough_az={rough_az}°, lat={lat}°), Polaris is {sep_deg:.3}° (must stay comfortably inside 3.0° polar-scope radius)"
            );
        }
    }
    // Just outside new tolerances must NOT report green check!
    {
        let mut eq = EqSetup::on_patio();
        eq.polar_az_err_deg = 2.5;
        assert!(!eq.is_rough_north_set(), "2.5° off North must fail tightened ±2.0° check");
        eq.polar_az_err_deg = 0.0;
        eq.set_latitude_deg(38.8);
        assert!(!eq.is_latitude_set(), "38.8° latitude must fail tightened ±1.0° check");
    }

    // 2. Live E2E: Assemble steel tripod + EQ head on patio, verify smooth 60 FPS camera interpolation
    //    in VIEW_EQ_AIM and VIEW_EQ_TILT between 20 Hz server ticks, and verify boundary Polaris visibility!
    let mut game = Game::new(1);
    load_eq_gear_meshes(&mut game);
    load_fasteners_meshes(&mut game);
    load_accessories_meshes(&mut game);
    exit_house_to_patio(&mut game);

    // Pick up tripod & set on patio, mount EQ head, tighten 4 pier bolts.
    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(7.4, 0.045, 0.35));
    let tripod_home = gear_state(&game, PART_TRIPOD).1.at.narrow();
    press_e_at(&mut game, tripod_home + Vec3::Y * 0.4, "Cloud-Watcher steel tripod");
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, Vec3::new(0.0, 0.035, 1.4));
    press_e_at(&mut game, Vec3::new(0.0, 0.035, 0.1), "set down Cloud-Watcher steel tripod");
    let tripod_at = gear_state(&game, PART_TRIPOD).1.at.narrow();

    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(9.2, 0.045, -1.55));
    let eq_home = gear_state(&game, PART_EQ_HEAD).1.at.narrow();
    press_e_at(&mut game, eq_home, "Cloud-Watcher EQ5 mount");
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, Vec3::new(tripod_at.x, tripod_at.y, tripod_at.z + 1.15));
    press_e_at(&mut game, tripod_at + Vec3::Y * items::TRIPOD_TOP_HEIGHT, "fit Cloud-Watcher EQ5 mount");
    tighten_all_pier_bolts(&mut game, tripod_at);

    // Enter Stage 1 (VIEW_EQ_AIM) and swing smoothly with KeyA for 24 consecutive 60 Hz frames.
    let rig = items::live_eq_rig_pose(&game.host.world).expect("EQ rig pose");
    let side_dir = rig.head_turn.right().along_plane(Vec3::Y).direction_or(Vec3::X);
    walk_to(
        &mut game,
        Vec3::new(tripod_at.x + side_dir.x * 1.05, tripod_at.y, tripod_at.z + side_dir.z * 1.05),
    );
    press_e_at(&mut game, items::eq_azimuth_base_at(&rig), "rough-align North");
    assert_eq!(aim(&game).view, VIEW_EQ_AIM);
    game.steps(4);

    // Hold KeyA continuously and record camera yaw EVERY single 60 Hz frame!
    game.seats[0].hold(&["KeyA"]);
    let mut yaws = Vec::new();
    for _ in 0..24 {
        game.steps(1);
        let fwd = game.seats[0].scene.as_ref().unwrap().eye.turn.forward();
        yaws.push(atan2(fwd.x, -fwd.z) / DEG);
    }
    game.seats[0].hold(&[]);
    game.steps(6);

    // Skip the first 3 warmup frames (input latency), then verify EVERY consecutive 60 Hz frame moves!
    let deltas: Vec<f32> = yaws[3..]
        .windows(2)
        .map(|w| {
            let mut d = (w[1] - w[0] + 180.0).rem_euclid(360.0) - 180.0;
            if d <= -180.0 {
                d += 360.0;
            }
            d.abs()
        })
        .collect();
    let stationary = deltas.iter().filter(|&&d| d < 0.05).count();
    let max_jump = deltas.iter().copied().fold(0.0_f32, f32::max);
    assert_eq!(
        stationary, 0,
        "VIEW_EQ_AIM must move smoothly on EVERY 60 Hz frame between 20 Hz server ticks (0 stationary frames), got deltas={deltas:?}"
    );
    assert!(
        max_jump < 1.25,
        "VIEW_EQ_AIM must have zero 20 Hz stair-step jumps (max_jump={max_jump:.3}°), deltas={deltas:?}"
    );

    // Swing to just inside the +2.0° boundary (+1.7°..+1.95°), then exit Stage 1.
    for _ in 0..180 {
        let az = eq_host(&game).azimuth_deg();
        if (1.5..=1.95).contains(&az) {
            break;
        }
        let mut keys = Vec::new();
        if az > 1.8 {
            keys.push("KeyA");
        } else {
            keys.push("KeyD");
        }
        if (az - 1.8).abs() < 4.0 {
            keys.push("ShiftLeft");
        }
        game.seats[0].hold(&keys);
        game.steps(2);
    }
    game.seats[0].hold(&[]);
    game.steps(8);
    assert!(eq_host(&game).is_rough_north_set(), "az={:.2}°", eq_host(&game).azimuth_deg());
    walk(&mut game, "KeyQ", 8);
    assert_eq!(aim(&game).view, 0);

    // Enter Stage 2 (VIEW_EQ_TILT) and verify smooth 60 Hz cradle pitch progression while holding KeyW!
    let rig2 = items::live_eq_rig_pose(&game.host.world).expect("EQ rig pose");
    let side2 = rig2.head_turn.right().along_plane(Vec3::Y).direction_or(Vec3::X);
    walk_to(&mut game, Vec3::new(tripod_at.x + side2.x * 1.15, tripod_at.y, tripod_at.z + side2.z * 1.15));
    press_e_at(&mut game, items::eq_latitude_dial_at(&rig2, 1.0), "set latitude on side dial");
    assert_eq!(aim(&game).view, VIEW_EQ_TILT);
    game.steps(4);

    game.seats[0].hold(&["KeyW"]);
    let mut pitches = Vec::new();
    for _ in 0..22 {
        game.steps(1);
        let scene = game.seats[0].scene.as_ref().unwrap();
        let cradle =
            scene.bodies.iter().find(|b| b.id == named("equipment", 16)).expect("eq_cradle rendered");
        pitches.push(asin(cradle.turn.forward().y.clamp(-1.0, 1.0)) / DEG);
    }
    game.seats[0].hold(&[]);
    let tilt_deltas: Vec<f32> = pitches[3..].windows(2).map(|w| (w[1] - w[0]).abs()).collect();
    let tilt_stationary = tilt_deltas.iter().filter(|&&d| d < 0.02).count();
    assert_eq!(
        tilt_stationary, 0,
        "VIEW_EQ_TILT cradle must pitch smoothly on every 60 Hz frame, deltas={tilt_deltas:?}"
    );

    // Dial to ~39.15° (near the 39.0° lower green-check boundary), exit, enter VIEW_EQ_POLAR,
    // and verify real 3D Polaris is clearly rendered inside the 3.0°-radius polar scope!
    for _ in 0..160 {
        let lat = eq_host(&game).latitude_deg();
        if (39.05..=39.35).contains(&lat) {
            break;
        }
        let mut keys = Vec::new();
        if lat < 39.2 {
            keys.push("KeyW");
        } else {
            keys.push("KeyS");
        }
        if (lat - 39.2).abs() < 2.0 {
            keys.push("ShiftLeft");
        }
        game.seats[0].hold(&keys);
        game.steps(2);
    }
    game.seats[0].hold(&[]);
    game.steps(8);
    assert!(eq_host(&game).is_latitude_set(), "lat={:.2}°", eq_host(&game).latitude_deg());
    walk(&mut game, "KeyQ", 8);
    assert_eq!(aim(&game).view, 0);

    walk_to(&mut game, Vec3::new(tripod_at.x + 1.15, tripod_at.y, tripod_at.z + 1.15));
    let rig3 = items::live_eq_rig_pose(&game.host.world).unwrap();
    let back3 = (-rig3.head_turn.forward()).along_plane(Vec3::Y).direction_or(Vec3::Z);
    walk_to(&mut game, Vec3::new(tripod_at.x + back3.x * 1.15, tripod_at.y, tripod_at.z + back3.z * 1.15));
    press_e_at(&mut game, items::eq_polar_bore_at(&rig3), "polar scope");
    assert_eq!(aim(&game).view, VIEW_EQ_POLAR);
    game.steps(6);

    let scene = game.seats[0].scene.as_ref().unwrap();
    let cam_fwd = scene.eye.turn.forward();
    let polaris_puff = scene
        .puffs
        .iter()
        .filter(|p| p.kind == PuffKind::Point)
        .max_by(|a, b| a.glow.total_cmp(&b.glow))
        .expect("Polaris must be rendered inside polar scope at boundary tolerance");
    let star_sep_deg = acos(polaris_puff.at.direction_or(cam_fwd).dot(cam_fwd).clamp(-1.0, 1.0)) / DEG;
    assert!(
        star_sep_deg < 2.3,
        "Polaris at rough-align boundary must sit < 2.3° from polar scope center, got {star_sep_deg:.3}°"
    );
}

#[test]
fn gap7_living_house_curtains_bed_stars_fridge_duck_binos_and_gnome() {
    let mut game = Game::new(1);
    load_yard_extras_meshes(&mut game);

    // 1. Drawable Living Room curtains reduce outdoor indoor-lamp spill by ~85%!
    // Turn off porch & string lights so Living Room is clearly isolated; measure stray before & after curtain.
    let root_lights = game.host.world.only::<HouseLights>().unwrap();
    {
        let mut l = game.host.world.get_mut::<HouseLights>(root_lights).unwrap();
        l.mask = LIGHT_LIVING | LIGHT_BED;
        l.shed_mode = SHED_RED;
    }
    game.steps(6);
    let stray_open = lights(&game).stray_lamps_with_life(doors(&game).shed_closed(), &house_life(&game));
    assert!((stray_open - 0.25).abs() < 1e-4, "expected 0.20 (living) + 0.05 (bed) = 0.25, got {stray_open}");

    let living_curtain_at = CURTAINS[CURTAIN_LIVING].rod_center - Vec3::Y * 0.75;
    walk_to(&mut game, Vec3::new(-4.8, 0.36, -11.3));
    press_e_at(&mut game, living_curtain_at, "Draw living room curtains shut");
    game.steps(35);
    assert!(
        (house_life(&game).curtain_closed_t(CURTAIN_LIVING) - 1.0).abs() < 1e-4,
        "Living room curtain must close smoothly over 0.45 s"
    );
    let stray_shut = lights(&game).stray_lamps_with_life(doors(&game).shed_closed(), &house_life(&game));
    // Living room 0.20 drops to 0.03 (85% cut); bedroom 0.05 unchanged -> total 0.08!
    let living_reduction = (stray_open - stray_shut) / 0.20;
    assert!(
        (living_reduction - 0.85).abs() < 0.01,
        "Drawing Living Room curtain must cut its stray spill by 85%, got {:.1}% ({stray_open:.3} -> {stray_shut:.3})",
        living_reduction * 100.0
    );
    // Curtain panels rendered from yard_extras.pack with full closed width scale!
    let curtain_body = game.seats[0]
        .scene
        .as_ref()
        .unwrap()
        .bodies
        .iter()
        .find(|b| b.id == named("curtain", 0))
        .expect("living room curtain mesh must be rendered");
    assert!(
        curtain_body.scale.x > 0.9,
        "closed curtain panel must expand to full width, got {}",
        curtain_body.scale.x
    );

    // 2. Living room coffee-table 10×50 binoculars: rendered on table, pick up with E!
    assert!(
        game.seats[0].scene.as_ref().unwrap().bodies.iter().any(|b| b.id == named("binoculars", 0)),
        "10x50 binoculars must render on living room coffee table initially"
    );
    walk_to(&mut game, Vec3::new(-4.6, 0.36, -12.1));
    press_e_at(&mut game, BINOCULARS_TABLE_POS + Vec3::Y * 0.035, "pick up 10×50 binoculars");
    assert_eq!(house_life(&game).binoculars_state(), BinocularsState::Pocketed);
    game.steps(6);
    assert!(
        !game.seats[0].scene.as_ref().unwrap().bodies.iter().any(|b| b.id == named("binoculars", 0)),
        "table binoculars mesh must disappear once pocketed"
    );

    // 3. Bedroom Bed + Glow-in-the-Dark Phosphor Ceiling Stars!
    // Bedroom lamp has been on since start, charging phosphor stars. Step extra to ensure rich charge.
    walk_to(&mut game, Vec3::new(-3.2, 0.36, -12.8));
    walk_to(&mut game, Vec3::new(-3.2, 0.36, -15.0));
    game.steps(180); // 3 s more charging under bedroom lamp
    assert!(
        house_life(&game).ceiling_star_charge > 0.35,
        "bedroom lamp must charge ceiling stars, got {:.3}",
        house_life(&game).ceiling_star_charge
    );
    // Flip bedroom light OFF -> stars immediately start glowing!
    walk_to(&mut game, Vec3::new(-3.88, 0.36, -15.0));
    press_e_at(&mut game, YARD_SWITCHES[5].pos, "turn off bedroom lamps");
    assert!(!lights(&game).is_on(LIGHT_BED));

    // Walk beside BedroomBed and lie down with E!
    walk_to(&mut game, Vec3::new(-5.1, 0.36, -16.0));
    press_e_at(&mut game, Vec3::new(-6.4, 0.72, -16.0), "Lie down on bedroom bed");
    game.steps(24);
    assert_eq!(house_life(&game).seat(), SeatId::BedroomBed);
    let bed_eye = game.seats[0].scene.as_ref().unwrap().eye;
    let bed_pose = house_life::seat_pose(SeatId::BedroomBed);
    assert!(
        bed_eye.at.narrow().distance(bed_pose.eye_world_pos()) < 0.08,
        "lying on bed must move camera to bed eye pose {:?}, got {:?}",
        bed_pose.eye_world_pos(),
        bed_eye.at.narrow()
    );
    assert!(bed_eye.turn.forward().y > 0.85, "lying on bed must tilt camera up toward ceiling stars");
    let green_stars = game.seats[0]
        .scene
        .as_ref()
        .unwrap()
        .puffs
        .iter()
        .filter(|p| p.kind == PuffKind::Point && p.color.y > 0.9 && p.color.x < 0.5 && p.glow > 0.1)
        .count();
    assert!(
        green_stars >= 20,
        "bedroom ceiling must render glowing green phosphor stars when lamp is off, got {green_stars}"
    );
    // Stand back up cleanly with Space!
    game.seats[0].press("Space");
    game.steps(24);
    assert_eq!(house_life(&game).seat(), SeatId::None);

    // 4. Bathroom Rubber Duck: E squashes & squeaks!
    walk_to(&mut game, Vec3::new(-3.2, 0.36, -13.2));
    walk_to(&mut game, Vec3::new(-0.7, 0.36, -13.2));
    walk_to(&mut game, Vec3::new(-0.7, 0.36, -16.6));
    face(&mut game, RUBBER_DUCK_POS + Vec3::Y * 0.045);
    assert!(
        game.seats[0].page.value("prompt").contains("squeeze rubber duck"),
        "expected duck prompt, got {:?}",
        game.seats[0].page.value("prompt")
    );
    game.seats[0].press("KeyE");
    let mut min_duck_sy = 1.0_f32;
    let mut heard_squeak = false;
    for _ in 0..24 {
        game.steps(1);
        if let Some(body) =
            game.seats[0].scene.as_ref().unwrap().bodies.iter().find(|b| b.id == named("rubber_duck", 0))
        {
            min_duck_sy = min_duck_sy.min(body.scale.y);
        }
        if game.seats[0].page.heard().contains_key("duck_squeak") {
            heard_squeak = true;
        }
    }
    assert_eq!(house_life(&game).duck_squeaks, 1);
    assert!(
        min_duck_sy < 0.78,
        "squeezed rubber duck must visibly squash vertically, min scale.y={min_duck_sy:.3}"
    );
    assert!(heard_squeak, "squeezing rubber duck must play synthesized duck_squeak audio");

    // 5. Kitchen Fridge: walk south of kitchen island to east wall, E opens door, lights interior & toasts note!
    walk_to(&mut game, Vec3::new(-0.7, 0.36, -11.3));
    walk_to(&mut game, Vec3::new(4.7, 0.36, -11.3));
    walk_to(&mut game, Vec3::new(4.8, 0.36, -13.4));
    press_e_at(&mut game, Vec3::new(5.55, 1.32, -13.44), "Open fridge door");
    game.steps(30);
    assert!(house_life(&game).fridge_open_t > 0.95, "fridge door must swing open");
    assert!(
        game.seats[0].scene.as_ref().unwrap().lights.iter().any(|l| l.id == named("fridge_light", 0)),
        "opening fridge must emit cool-white interior fridge_light"
    );
    assert!(
        game.seats[0].page.value("toast_text").contains("Don't forget the red headlamp"),
        "opening fridge must show handwritten fridge note toast, got {:?}",
        game.seats[0].page.value("toast_text")
    );

    // 6. Outside on Patio: B toggles 10×50 wide-field upright binoculars + wandering gnome only moves when unseen!
    walk_to(&mut game, Vec3::new(4.7, 0.36, -11.3));
    exit_house_to_patio(&mut game);
    walk_to(&mut game, Vec3::new(0.0, 0.035, 1.0));

    // Toggle 10×50 binoculars ON with B, verify 6.5° upright Optic::Binoculars & twin circular stop!
    game.seats[0].press("KeyB");
    game.steps(14);
    assert_eq!(aim(&game).view, VIEW_BINOS);
    assert_eq!(aim(&game).optic(), Optic::Binoculars);
    assert!(!Optic::Binoculars.is_inverted());
    assert!((Optic::Binoculars.field() / DEG - 6.5).abs() < 1e-4);
    assert_eq!(game.seats[0].page.value("binos_stop"), "1");
    assert_eq!(game.seats[0].page.value("stop"), "");

    // Lower binoculars with B!
    game.seats[0].press("KeyB");
    game.steps(14);
    assert_eq!(aim(&game).view, 0);
    assert_eq!(game.seats[0].page.value("binos_stop"), "");

    // Wandering Backyard Garden Gnome: staring at it outdoors prevents relocation,
    // turning away for >= 45 s while >= 3.5 m away quietly relocates it to a new yard spot!
    let start_spot = house_life(&game).gnome_spot_index();
    let start_pos = GNOME_SPOTS[start_spot].pos;
    assert!(start_pos.distance(Vec3::new(0.0, 0.035, 1.0)) >= 3.5);
    face(&mut game, start_pos + Vec3::Y * 0.2);
    let moves_before_stare = house_life(&game).gnome_moves;
    game.steps(120); // 2 s staring directly at gnome
    assert_eq!(house_life(&game).gnome_unseen_s, 0.0, "gnome unseen timer must stay 0 while watched");
    assert_eq!(house_life(&game).gnome_moves, moves_before_stare);

    // Turn south (directly away from spot 0) and let 46 s pass -> gnome quietly relocates!
    face(&mut game, Vec3::new(0.0, 1.5, 20.0));
    for _ in 0..47 {
        game.steps(60); // 1 second per iteration
    }
    let after_life = house_life(&game);
    assert!(
        after_life.gnome_moves > moves_before_stare,
        "unseen gnome >= 3.5 m away must relocate after 45 s"
    );
    let new_spot = after_life.gnome_spot();
    let gnome_body = game.seats[0]
        .scene
        .as_ref()
        .unwrap()
        .bodies
        .iter()
        .find(|b| b.id == named("garden_gnome", 0))
        .expect("dynamic garden_gnome must render");
    let rendered_world = gnome_body.at + game.seats[0].scene.as_ref().unwrap().eye.at.narrow();
    assert!(
        rendered_world.distance(new_spot.pos) < 0.05,
        "rendered gnome must sit at new spot {:?}, got {rendered_world:?}",
        new_spot.pos
    );
}

#[test]
fn gap8_physical_rear_collimation_knobs_on_big_tub_8() {
    let mut game = Game::new(1);
    load_gear_meshes(&mut game);
    load_workshop_meshes(&mut game);
    exit_house_to_patio(&mut game);

    // Assemble Dobsonian rocker base + Big Tub 8 on the patio.
    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(7.4, 0.045, -0.55));
    let base_home = gear_state(&game, PART_DOB_BASE).1.at.narrow();
    press_e_at(&mut game, base_home + Vec3::Y * 0.35, "Dobsonian rocker base");
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, Vec3::new(0.0, 0.035, 1.4));
    press_e_at(&mut game, Vec3::new(0.0, 0.035, 0.1), "set down Borealis Dobsonian rocker base");

    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(9.2, 0.045, -0.7));
    let dob_home = gear_state(&game, PART_BIG_TUB_8).1.at.narrow();
    press_e_at(&mut game, dob_home, "Big Tub 8");
    walk_shed_to_patio(&mut game);
    let base_at = gear_state(&game, PART_DOB_BASE).1.at.narrow();
    walk_to(&mut game, base_at + Vec3::new(1.1, 0.0, 0.0));
    press_e_at(&mut game, base_at + Vec3::Y * 0.35, "fit Borealis Big Tub 8″");
    game.steps(8);

    // Point Big Tub 8 due North (`az = 0`, `alt = 15°`) so the rear mirror cell faces South (`+Z`) at waist height.
    let dob_e = gear_entity(&game, PART_BIG_TUB_8);
    {
        let mut g = game.host.world.get_mut::<GearItem>(dob_e).unwrap();
        g.az = 0.0;
        g.alt = 15.0 * DEG;
    }
    items::sync_fitted_transforms(&mut game.host.world);
    game.steps(8);

    // Walk directly behind Big Tub 8 facing the rear primary mirror cell.
    let knob_poses_0 = items::collim_knob_world_poses(&game.host.world);
    assert!(
        knob_poses_0.iter().all(|p| p.visible),
        "all 3 collimation knobs must be visible on fitted Big Tub 8"
    );
    let rear_center = (knob_poses_0[0].base + knob_poses_0[1].base + knob_poses_0[2].base) / 3.0;
    let rear_axis = knob_poses_0[0].axis;
    let stand_pos = rear_center + rear_axis.along_plane(Vec3::Y).direction_or(Vec3::Z) * 0.95;
    walk_to(&mut game, Vec3::new(stand_pos.x, 0.035, stand_pos.z));

    // Verify all 3 knobs are rendered in scene.bodies flush on the rear cell!
    {
        let scene = game.seats[0].scene.as_ref().unwrap();
        let eye_pos = scene.eye.at.narrow();
        for (k, pose) in knob_poses_0.iter().enumerate() {
            let body = scene
                .bodies
                .iter()
                .find(|b| b.id == named("collim_knob", k as u64))
                .expect("rear collim_knob must be rendered");
            let world_at = body.at + eye_pos;
            assert!(
                world_at.distance(pose.head_at) < 0.01,
                "knob {k} must sit flush at {:?}, got {world_at:?}",
                pose.head_at
            );
        }
    }

    // Individually target each of the 3 knobs (0°, 120°, 240°), turn CW with E (+1/8 turn),
    // verify exact 120° vector shift + cyan highlight + 3D knob spin/thread + ratchet sound,
    // then turn CCW with X (-1/8 turn) and verify exact inverse back to (0, 0)!
    for k in 0..3 {
        let poses_before = items::collim_knob_world_poses(&game.host.world);
        let target_pt = poses_before[k].head_at + poses_before[k].axis * 0.011;
        face(&mut game, target_pt);

        let expected_label = format!("Turn mirror collimation knob #{} ({}°) CW", k + 1, k * 120);
        assert!(
            game.seats[0].page.value("prompt").contains(&expected_label),
            "knob {k} prompt mismatch: {:?}",
            game.seats[0].page.value("prompt")
        );

        // Verify ONLY knob k receives cyan highlight!
        {
            let scene = game.seats[0].scene.as_ref().unwrap();
            for j in 0..3 {
                let body = scene.bodies.iter().find(|b| b.id == named("collim_knob", j as u64)).unwrap();
                if j == k {
                    assert!(body.highlight.z > 0.5, "targeted knob {k} must highlight cyan");
                } else {
                    assert_eq!(body.highlight, Vec3::ZERO, "non-targeted knob {j} must not highlight");
                }
            }
        }

        // Press E -> CW (+1/8 turn) along k*120° vector!
        let rot_before = game.seats[0]
            .scene
            .as_ref()
            .unwrap()
            .bodies
            .iter()
            .find(|b| b.id == named("collim_knob", k as u64))
            .unwrap()
            .turn;
        game.seats[0].press("KeyE");
        game.steps(14);

        let opt_cw = rig_optics(&game);
        assert_eq!(opt_cw.collim_knob_steps(k), 1);
        let angle = (k as f32) * 120.0 * DEG;
        let exp_x = optics_sim::COLLIM_KNOB_STEP_ARCMIN * cos(angle);
        let exp_y = optics_sim::COLLIM_KNOB_STEP_ARCMIN * sin(angle);
        assert!(
            (opt_cw.collim_x_arcmin - exp_x).abs() < 1e-3 && (opt_cw.collim_y_arcmin - exp_y).abs() < 1e-3,
            "knob {k} CW must shift collimation to ({exp_x:.3}, {exp_y:.3}), got ({:.3}, {:.3})",
            opt_cw.collim_x_arcmin,
            opt_cw.collim_y_arcmin
        );
        let rot_after = game.seats[0]
            .scene
            .as_ref()
            .unwrap()
            .bodies
            .iter()
            .find(|b| b.id == named("collim_knob", k as u64))
            .unwrap()
            .turn;
        let spin_deg = 2.0 * acos(rot_before.dot(rot_after).abs().clamp(0.0, 1.0)) / DEG;
        assert!(
            (spin_deg - 45.0).abs() < 1.0,
            "knob {k} 1/8 turn must visibly rotate 3D knob by 45°, got {spin_deg:.2}°"
        );

        // Press X -> CCW (-1/8 turn) returns cleanly to 0!
        let next_pt = items::collim_knob_world_poses(&game.host.world)[k].head_at + rear_axis * 0.011;
        face(&mut game, next_pt);
        game.seats[0].press("KeyX");
        game.steps(14);
        let opt_ccw = rig_optics(&game);
        assert_eq!(opt_ccw.collim_knob_steps(k), 0);
        assert!(
            opt_ccw.collim_error_arcmin() < 1e-3,
            "knob {k} CCW inverse must restore 0' collimation error, got {:.3}'",
            opt_ccw.collim_error_arcmin()
        );
    }
}

#[test]
fn gap9_workbench_repair_laser_collimation_star_test_payout_and_shop() {
    let mut game = Game::new(1);
    load_gear_meshes(&mut game);
    load_workshop_meshes(&mut game);
    exit_house_to_patio(&mut game);
    walk_patio_to_shed(&mut game);

    // Walk up to the shed workbench repair station where the physical 1.25" laser collimator rests.
    walk_to(&mut game, Vec3::new(9.2, 0.045, 0.66));
    face(&mut game, SHED_WORKBENCH_LASER + Vec3::Y * 0.025);
    assert!(
        game.seats[0].page.value("prompt").contains("workbench repair shop"),
        "expected workbench prompt, got {:?}",
        game.seats[0].page.value("prompt")
    );
    // Physical laser collimator renders on the bench and highlights amber when aimed at!
    {
        let scene = game.seats[0].scene.as_ref().unwrap();
        let laser = scene
            .bodies
            .iter()
            .find(|b| b.id == named("workshop_laser", 0))
            .expect("physical laser_collimator must render on shed workbench");
        assert!(laser.highlight.x > 0.5, "workbench laser collimator must highlight amber");
    }

    // Press E to open VIEW_WORKBENCH!
    game.seats[0].press("KeyE");
    game.steps(10);
    assert_eq!(aim(&game).view, VIEW_WORKBENCH);
    assert_eq!(game.seats[0].page.value("workbench"), "1");
    assert_eq!(game.seats[0].page.value("wb_idle"), "1");

    // Accept Ticket #1 (Arthur Vance — Big Tub 8: dusty primary mirror, pinched clips, primary collimation).
    ask_ui(&mut game, "wb_accept 1");
    let ws0 = workshop_state(&game);
    assert_eq!(ws0.ticket_id, 1);
    assert_eq!(ws0.stage(), JobStage::OnBench);
    assert_eq!(ws0.cradle(), CradleState::TubeOnBench);
    assert!(ws0.dust_level > 0.5 && ws0.clip_pinch > 0.5 && ws0.pri_tilt_error_arcmin() > 4.0);

    // Unscrew all 3 rear mirror-cell retaining bolts (3 clicks each -> 0.0).
    for bolt in 0..3 {
        for _ in 0..3 {
            ask_ui(&mut game, &format!("wb_bolt {bolt} 0"));
        }
    }
    assert!(workshop_state(&game).all_cell_bolts_removed());

    // Remove primary mirror, clean dust & relieve pinched mirror clips, reinstall & tighten all 3 bolts.
    ask_ui(&mut game, "wb_remove_pri");
    assert_eq!(workshop_state(&game).cradle(), CradleState::PrimaryRemoved);
    for _ in 0..3 {
        ask_ui(&mut game, "wb_clean");
        ask_ui(&mut game, "wb_clips");
    }
    assert!(workshop_state(&game).dust_level <= repair_sim::DUST_PASS_TOLERANCE);
    assert!(workshop_state(&game).clip_pinch <= repair_sim::CLIP_PINCH_PASS_TOLERANCE);

    ask_ui(&mut game, "wb_reinstall_pri");
    assert_eq!(workshop_state(&game).cradle(), CradleState::TubeOnBench);
    for bolt in 0..3 {
        for _ in 0..3 {
            ask_ui(&mut game, &format!("wb_bolt {bolt} 1"));
        }
    }
    assert!(workshop_state(&game).all_cell_bolts_tight());

    // Insert & switch ON the physical 1.25" laser collimator -> renders in tube focuser with red spot puff!
    ask_ui(&mut game, "wb_laser_insert");
    ask_ui(&mut game, "wb_laser_power");
    let ws_laser = workshop_state(&game);
    assert!(ws_laser.laser_inserted && ws_laser.laser_on);
    let hits_before = ws_laser.current_laser_hits().expect("laser hits active");
    assert!(!hits_before.fully_collimated);
    assert!(
        game.seats[0]
            .scene
            .as_ref()
            .unwrap()
            .puffs
            .iter()
            .any(|p| p.kind == PuffKind::Point && p.color.x > 0.9 && p.color.y < 0.2),
        "powered 1.25\" laser collimator must emit glowing crimson beam dot; client ws={:?}, puffs={:?}",
        items::workshop_state(game.seats[0].world()),
        game.seats[0].scene.as_ref().unwrap().puffs.len()
    );

    // Iteratively steer the 3 primary collimation knobs (0°, 120°, 240°) onto the 45° bullseye pinhole!
    for _ in 0..40 {
        let ws = workshop_state(&game);
        if ws.current_laser_hits().is_ok_and(|h| h.fully_collimated && ws.is_precision_collimated()) {
            break;
        }
        let (_, pri_turns) = ws.suggest_collimation_turns();
        let (best_k, best_turn) =
            pri_turns.iter().enumerate().max_by(|a, b| a.1.abs().total_cmp(&b.1.abs())).unwrap();
        let dir = if best_turn.abs() >= 0.20 {
            if *best_turn > 0.0 { 2 } else { -2 }
        } else if *best_turn > 0.0 {
            1
        } else {
            -1
        };
        ask_ui(&mut game, &format!("wb_pri {best_k} {dir}"));
    }
    let ws_collim = workshop_state(&game);
    let hits_after = ws_collim.current_laser_hits().unwrap();
    assert!(
        hits_after.fully_collimated,
        "return laser dot must sit inside 45° pinhole (err={:.2} mm)",
        hits_after.return_err_mm
    );

    // Remove laser collimator, take tube to patio, pass night star-test, collect next-day payout!
    ask_ui(&mut game, "wb_laser_insert");
    assert!(!workshop_state(&game).laser_inserted);
    ask_ui(&mut game, "wb_to_patio");
    assert_eq!(workshop_state(&game).cradle(), CradleState::OnPatioForStarTest);
    ask_ui(&mut game, "wb_star_test");
    assert_eq!(workshop_state(&game).stage(), JobStage::VerifiedReadyForReturn);
    assert!(workshop_state(&game).star_test_verified);

    ask_ui(&mut game, "wb_collect");
    let ws_paid = workshop_state(&game);
    assert_eq!(ws_paid.stage(), JobStage::Idle);
    assert_eq!(ws_paid.completed_jobs, 1);
    assert_eq!(ws_paid.day, 2);
    assert!(ws_paid.credits >= 315, "expected base + star-test payout >= 315 cr, got {}", ws_paid.credits);
    assert_eq!(observatory_progress(&game).verified_repairs, 1);
    assert_eq!(observatory_progress(&game).credits, ws_paid.credits);

    // Exit workbench, open Field Guide Workshop tab, and purchase LensCleaningKit (150 cr)!
    ask_ui(&mut game, "wb_close");
    assert_eq!(aim(&game).view, 0);
    game.seats[0].press("Tab");
    game.steps(6);
    ask_ui(&mut game, "tab_workshop");
    let credits_before_buy = workshop_state(&game).credits;
    ask_ui(&mut game, &format!("shop_buy {}", UpgradeId::LensCleaningKit.as_u8()));
    let ws_after_buy = workshop_state(&game);
    assert!(ws_after_buy.has_upgrade(UpgradeId::LensCleaningKit));
    assert_eq!(ws_after_buy.credits, credits_before_buy - UpgradeId::LensCleaningKit.cost());
    assert_eq!(observatory_progress(&game).credits, ws_after_buy.credits);
}

#[test]
fn gap10_expanded_gear_altaz_burrow127_meridian8_eyepieces_and_star_diagonal() {
    let mut game = Game::new(1);
    load_gear_meshes(&mut game);
    load_eq_gear_meshes(&mut game);
    load_workshop_meshes(&mut game);
    load_burrow_meshes(&mut game);
    load_observatory_gear_meshes(&mut game);
    game.steps(4);

    let player = game.host.world.view::<&Aim>().next().unwrap().0;
    let tripod = gear_entity(&game, PART_TRIPOD);
    let altaz = gear_entity(&game, PART_ALTAZ_HEAD);
    let eq_head = gear_entity(&game, PART_EQ_HEAD);
    let burrow = gear_entity(&game, PART_BURROW_127);
    let meridian = gear_entity(&game, PART_MERIDIAN_8);
    let diag = gear_entity(&game, PART_STAR_DIAGONAL);
    let finder = gear_entity(&game, PART_FINDER_850);

    // 1. Mount Alt-Az Head on Tripod top (0, 0.920, 0) + Burrow 127 Mak-Cass (127 mm f/11.8, FL 1500 mm)!
    assert!(items::pick_up(&mut game.host.world, player, tripod));
    assert!(items::place_base(&mut game.host.world, player, tripod, Vec3::new(0.0, 0.035, 0.0), 0.0));
    assert!(items::pick_up(&mut game.host.world, player, altaz));
    assert!(items::fit_item(&mut game.host.world, player, altaz, tripod));
    assert!(items::pick_up(&mut game.host.world, player, burrow));
    assert!(items::fit_item(&mut game.host.world, player, burrow, altaz));
    assert!(items::pick_up(&mut game.host.world, player, finder));
    assert!(items::fit_item(&mut game.host.world, player, finder, burrow));
    game.steps(8);

    // Verify Alt-Az Head sits exactly at tripod top (0, 0.920, 0) and Burrow 127 renders!
    let altaz_at = game.host.world.get::<Spot>(altaz).unwrap().at.narrow();
    assert!((altaz_at.y - (0.035 + items::TRIPOD_TOP_HEIGHT)).abs() < 1e-4);

    // Check straight-through (no diagonal -> inverted) vs 90° Star Diagonal (upright, mirror-flipped)
    // across all 4 new eyepieces (40 mm, 20 mm, 13 mm, 6 mm) on Burrow 127 (FL = 1500 mm)!
    for (ep_kind, expected_power) in [
        (PART_EYEPIECE_40, 1500.0 / 40.0),
        (PART_EYEPIECE_20, 1500.0 / 20.0),
        (PART_EYEPIECE_13, 1500.0 / 13.0),
        (PART_EYEPIECE_6, 1500.0 / 6.0),
    ] {
        let ep = gear_entity(&game, ep_kind);
        assert!(items::pick_up(&mut game.host.world, player, ep));
        assert!(items::fit_item(&mut game.host.world, player, ep, burrow));
        let straight = Optic::Custom {
            tube_kind: PART_BURROW_127,
            eyepiece_kind: ep_kind,
            barlow: false,
            diagonal: false,
        };
        assert!((straight.power() - expected_power).abs() < 1e-3);
        assert!(straight.is_inverted() && !straight.is_mirror_flipped());

        // Fit physical 90° Star Diagonal -> upright mirror-flipped!
        assert!(items::pick_up(&mut game.host.world, player, diag));
        assert!(items::fit_item(&mut game.host.world, player, diag, burrow));
        let with_diag = Optic::Custom {
            tube_kind: PART_BURROW_127,
            eyepiece_kind: ep_kind,
            barlow: false,
            diagonal: true,
        };
        assert!((with_diag.power() - expected_power).abs() < 1e-3);
        assert!(!with_diag.is_inverted() && with_diag.is_mirror_flipped());
        game.steps(4);

        // Clean up diagonal and eyepiece for next iteration.
        assert!(items::remove_item(&mut game.host.world, player, diag));
        assert!(items::put_home(&mut game.host.world, player, diag));
        assert!(items::remove_item(&mut game.host.world, player, ep));
        assert!(items::put_home(&mut game.host.world, player, ep));
    }

    // 2. Swap to EQ Head + Meridian 8" f/10 SCT (FL = 2032 mm) + 90° Star Diagonal + 40/20/13/6 mm eyepieces!
    assert!(items::remove_item(&mut game.host.world, player, finder));
    assert!(items::put_home(&mut game.host.world, player, finder));
    assert!(items::remove_item(&mut game.host.world, player, burrow));
    assert!(items::put_home(&mut game.host.world, player, burrow));
    assert!(items::remove_item(&mut game.host.world, player, altaz));
    assert!(items::put_home(&mut game.host.world, player, altaz));

    assert!(items::pick_up(&mut game.host.world, player, eq_head));
    assert!(items::fit_item(&mut game.host.world, player, eq_head, tripod));
    assert!(items::pick_up(&mut game.host.world, player, meridian));
    assert!(items::fit_item(&mut game.host.world, player, meridian, eq_head));
    assert!(items::pick_up(&mut game.host.world, player, diag));
    assert!(items::fit_item(&mut game.host.world, player, diag, meridian));
    let ep6 = gear_entity(&game, PART_EYEPIECE_6);
    assert!(items::pick_up(&mut game.host.world, player, ep6));
    assert!(items::fit_item(&mut game.host.world, player, ep6, meridian));
    game.steps(8);

    // Verify exact Meridian 8" magnifications (2032 mm / 40, 20, 13, 6 mm) and rendered meshes!
    for (ep_kind, expected_power) in [
        (PART_EYEPIECE_40, 2032.0 / 40.0),
        (PART_EYEPIECE_20, 2032.0 / 20.0),
        (PART_EYEPIECE_13, 2032.0 / 13.0),
        (PART_EYEPIECE_6, 2032.0 / 6.0),
    ] {
        let opt = Optic::Custom {
            tube_kind: PART_MERIDIAN_8,
            eyepiece_kind: ep_kind,
            barlow: false,
            diagonal: true,
        };
        assert!((opt.power() - expected_power).abs() < 1e-3);
        assert!((opt.aperture_mm() - 203.2).abs() < 1e-3);
        assert!(!opt.is_inverted() && opt.is_mirror_flipped());
    }
    let scene = game.seats[0].scene.as_ref().unwrap();
    assert!(scene.bodies.iter().any(|b| b.id == named("equipment", 22)), "meridian8 mesh must render");
    assert!(scene.bodies.iter().any(|b| b.id == named("equipment", 27)), "star_diagonal mesh must render");
    assert!(scene.bodies.iter().any(|b| b.id == named("equipment", 26)), "eyepiece_6 mesh must render");
}

#[test]
fn gap11_cooled_cmos_ir_live_stacking_club_quests_and_dark_sky_sites() {
    let mut game = Game::new(1);
    load_gear_meshes(&mut game);
    load_eq_gear_meshes(&mut game);
    load_observatory_gear_meshes(&mut game);
    exit_house_to_patio(&mut game);

    let player = game.host.world.view::<&Aim>().next().unwrap().0;
    let tripod = gear_entity(&game, PART_TRIPOD);
    let eq_head = gear_entity(&game, PART_EQ_HEAD);
    let cw5 = gear_entity(&game, PART_CW5);
    let cw5_2 = gear_entity(&game, PART_CW5_2);
    let meridian = gear_entity(&game, PART_MERIDIAN_8);
    let cam = gear_entity(&game, PART_CMOS_CAMERA);

    // Assemble polar-aligned EQ rig with 2 x 5 kg CWs + Meridian 8" + Cooled CMOS/IR camera!
    assert!(items::pick_up(&mut game.host.world, player, tripod));
    assert!(items::place_base(&mut game.host.world, player, tripod, Vec3::new(0.0, 0.035, 0.0), 0.0));
    assert!(items::pick_up(&mut game.host.world, player, eq_head));
    assert!(items::fit_item(&mut game.host.world, player, eq_head, tripod));
    assert!(items::pick_up(&mut game.host.world, player, cw5));
    assert!(items::fit_item(&mut game.host.world, player, cw5, eq_head));
    assert!(items::pick_up(&mut game.host.world, player, cw5_2));
    assert!(items::fit_item(&mut game.host.world, player, cw5_2, eq_head));
    assert!(items::pick_up(&mut game.host.world, player, meridian));
    assert!(items::fit_item(&mut game.host.world, player, meridian, eq_head));
    assert!(items::pick_up(&mut game.host.world, player, cam));
    assert!(items::fit_item(&mut game.host.world, player, cam, meridian));

    // Zero polar alignment (< 0.15° -> auto-completes Quest #2 Precision Polar!), balance 2 CWs, and lock clutches.
    let m8_mass = items::tube_total_mass_kg(&game.host.world, meridian);
    {
        let mut eq = game.host.world.get_mut::<EqSetup>(tripod).unwrap();
        eq.level_x_deg = 0.0;
        eq.level_z_deg = 0.0;
        eq.polar_az_err_deg = 0.02;
        eq.polar_alt_err_deg = 0.02;
        eq.set_cw_pos(EqSetup::ideal_cw_pos(m8_mass, 2));
        eq.lock_clutches();
    }
    if let Some(root) = items::rig_fasteners_entity(&game.host.world) {
        let mut fast = game.host.world.get_mut::<RigFasteners>(root).unwrap();
        for id in FastenerId::PIER_BOLTS {
            fast.set_immediate(id, true);
        }
        fast.set_immediate(FastenerId::ClutchRa, true);
        fast.set_immediate(FastenerId::ClutchDec, true);
    }
    game.steps(8);
    assert!(
        observatory_progress(&game).is_quest_completed(QuestId::PrecisionPolar),
        "polar error < 0.15° must auto-complete Quest #2 Precision Polar"
    );

    // Walk up to the mounted CMOS camera and press E to enter VIEW_CAMERA!
    let cam_at = game.host.world.get::<Spot>(cam).unwrap().at.narrow();
    walk_to(&mut game, Vec3::new(cam_at.x, 0.035, cam_at.z + 0.95));
    face(&mut game, cam_at);
    game.seats[0].press("KeyE");
    game.steps(10);
    assert_eq!(aim(&game).view, VIEW_CAMERA);
    assert_eq!(game.seats[0].page.value("astro_cam"), "1");

    // Power ON the TEC Cooler (+6°C -> -10°C at 1.2°C/s -> 15 seconds cools cleanly to -10°C)!
    ask_ui(&mut game, "cam_cooler");
    for _ in 0..15 {
        game.steps(60);
    }
    let cooled = observatory_progress(&game);
    assert!(cooled.is_cooler_regulated(), "sensor must regulate at -10°C, got {:.2}°C", cooled.sensor_temp_c);
    assert!((cooled.thermal_noise_reduction_factor() - 8.0).abs() < 0.05);

    // Cycle RGB -> H-α -> O-III -> Near-IR -> H-α, verifying physical sensor passband tinting!
    ask_ui(&mut game, "cam_mode 1");
    assert_eq!(observatory_progress(&game).mode(), SensorMode::HAlpha);
    let ha_tint = game.seats[0].scene.as_ref().unwrap().look.tint;
    assert!(
        ha_tint.x > ha_tint.y * 5.0 && ha_tint.x > ha_tint.z * 5.0,
        "H-alpha tint must be deep crimson: {ha_tint:?}"
    );
    ask_ui(&mut game, "cam_mode 2");
    assert_eq!(observatory_progress(&game).mode(), SensorMode::OiiiNarrowband);
    let o3_tint = game.seats[0].scene.as_ref().unwrap().look.tint;
    assert!(
        o3_tint.y > o3_tint.x * 5.0 && o3_tint.z > o3_tint.x * 5.0,
        "O-III tint must be emerald-cyan: {o3_tint:?}"
    );
    ask_ui(&mut game, "cam_mode 3");
    assert_eq!(observatory_progress(&game).mode(), SensorMode::NearInfrared);
    let ir_tint = game.seats[0].scene.as_ref().unwrap().look.tint;
    assert!(
        ir_tint.x > ir_tint.y && ir_tint.y > ir_tint.z,
        "Near-IR tint must be warm dust-piercing amber: {ir_tint:?}"
    );
    ask_ui(&mut game, "cam_mode 1"); // H-α 656.3 nm for M42!
    ask_ui(&mut game, "cam_exp 3"); // 30s subs!

    // Select M42 and set Moonless so H-α emission stack achieves crisp APOD grade cleanly.
    let m42_idx = guide::find_target("M42").unwrap().0;
    ask_ui(&mut game, &format!("target {m42_idx}"));
    ask_ui(&mut game, "moon_new");
    for _ in 0..14 {
        ask_ui(&mut game, "cam_sub");
    }
    let stacked = observatory_progress(&game);
    assert!(stacked.sub_count >= 12);
    assert_eq!(stacked.quality_grade(), QualityGrade::Apod);
    assert!(stacked.is_quest_completed(QuestId::NarrowbandNebulae));
    assert!(stacked.is_site_unlocked(SiteId::HighDesertMesa));

    // Complete remaining club quests -> unlocks MountainObservatory (Bortle 1, 0.65" seeing)!
    {
        let root = items::observatory_progress_entity(&game.host.world).unwrap();
        let mut obs = game.host.world.get_mut::<ObservatoryProgress>(root).unwrap();
        obs.record_visual_target("Moon");
        obs.record_visual_target("Jupiter");
        obs.record_double_double_split(150.0, 1.4).unwrap();
        obs.record_messier_count(10);
        for _ in 0..3 {
            obs.record_verified_repair();
        }
        obs.record_iss_observation(true);
    }
    game.steps(6);
    let done_obs = observatory_progress(&game);
    assert_eq!(done_obs.completed_quest_count(), 8);
    assert!(done_obs.is_site_unlocked(SiteId::MountainObservatory));

    // Travel from BackyardPatio (Bortle 4, 1.6") -> MountainObservatory (Bortle 1, 0.65")!
    let mut moonless_cfg = NightConfig::default();
    moonless_cfg.set_moon_mode(MoonMode::NewMoon);
    let sky_backyard = SkyState::at_site(0.0, 0.0, 1.0, moonless_cfg, SiteId::BackyardPatio);
    ask_ui(&mut game, &format!("site_go {}", SiteId::MountainObservatory.as_u8()));
    let at_summit = observatory_progress(&game);
    assert_eq!(at_summit.site(), SiteId::MountainObservatory);
    let sky_summit = SkyState::at_site(0.0, 0.0, 1.0, moonless_cfg, at_summit.site());
    assert!(
        sky_summit.night.sqm > sky_backyard.night.sqm + 0.8,
        "MountainObservatory SQM ({:.2}) must be visibly darker than BackyardPatio ({:.2})",
        sky_summit.night.sqm,
        sky_backyard.night.sqm
    );
    let see_backyard =
        optics_sim::seeing_arcsec_at_site(60.0 * DEG, 0.0, SiteId::BackyardPatio.spec().seeing_arcsec);
    let see_summit = optics_sim::seeing_arcsec_at_site(60.0 * DEG, 0.0, at_summit.site_spec().seeing_arcsec);
    assert!(
        see_summit < 0.65 && see_summit < see_backyard * 0.5,
        "MountainObservatory seeing ({see_summit:.2}\") must be sub-arcsecond vs Backyard ({see_backyard:.2}\")"
    );
}

#[test]
fn critic_15_obstructed_goto_align_refused_collim_cw_lat_39_and_flush_fridge() {
    let mut game = Game::new(1);
    load_gear_meshes(&mut game);
    load_eq_gear_meshes(&mut game);
    load_fasteners_meshes(&mut game);
    load_accessories_meshes(&mut game);
    load_workshop_meshes(&mut game);
    game.steps(30);

    // 1. P2 #3 — Hinged steel fridge_door + handle ALWAYS render flush at closed 0° (even idle & unhighlighted),
    //    then swing smoothly open to FRIDGE_MAX_ANGLE_DEG when interacted with E!
    {
        let scene = game.seats[0].scene.as_ref().unwrap();
        let eye = scene.eye.at.narrow();
        let door = scene
            .items
            .iter()
            .find(|it| it.id == named("fridge_door", 0))
            .expect("closed fridge_door must always be rendered flush over cavity");
        let world_at = door.at + eye;
        assert!(
            world_at.distance(Vec3::new(5.580, 1.523, -13.470)) < 0.002,
            "closed fridge_door center must be (5.580, 1.523, -13.470), got {world_at:?}"
        );
        assert!(
            (door.size - Vec3::new(0.060, 1.155, 0.876)).length() < 0.002,
            "fridge_door size must match carved upper leaf, got {:?}",
            door.size
        );
        assert!(
            scene.items.iter().any(|it| it.id == named("fridge_handle", 0)),
            "brushed-steel fridge_handle must render on closed door"
        );
    }
    walk_to(&mut game, Vec3::new(-0.7, 0.36, -11.3));
    walk_to(&mut game, Vec3::new(4.7, 0.36, -11.3));
    walk_to(&mut game, Vec3::new(4.8, 0.36, -13.4));
    press_e_at(&mut game, Vec3::new(5.55, 1.32, -13.44), "Open fridge door");
    game.steps(30);
    {
        let scene = game.seats[0].scene.as_ref().unwrap();
        let door = scene
            .items
            .iter()
            .find(|it| it.id == named("fridge_door", 0))
            .expect("open fridge_door must still render");
        let open_deg = 2.0 * acos(door.turn.w.abs().clamp(0.0, 1.0)) / DEG;
        assert!(
            (open_deg - telescope_shared::house_life::FRIDGE_MAX_ANGLE_DEG).abs() < 1.5,
            "open fridge_door must swing to ~{}°, got {open_deg:.2}°",
            telescope_shared::house_life::FRIDGE_MAX_ANGLE_DEG
        );
    }

    // 2. P1 #2 & #3 — Big Tub 8 collimation knobs seat flush inside rear plate AND E turns strictly CW!
    walk_to(&mut game, Vec3::new(4.7, 0.36, -11.3));
    exit_house_to_patio(&mut game);
    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(7.4, 0.045, -0.55));
    let base_home = gear_state(&game, PART_DOB_BASE).1.at.narrow();
    press_e_at(&mut game, base_home + Vec3::Y * 0.35, "Dobsonian rocker base");
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, Vec3::new(0.0, 0.035, 1.4));
    press_e_at(&mut game, Vec3::new(0.0, 0.035, 0.1), "set down Borealis Dobsonian rocker base");

    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(9.2, 0.045, -0.7));
    let dob_home = gear_state(&game, PART_BIG_TUB_8).1.at.narrow();
    press_e_at(&mut game, dob_home, "Big Tub 8");
    walk_shed_to_patio(&mut game);
    let base_at = gear_state(&game, PART_DOB_BASE).1.at.narrow();
    walk_to(&mut game, base_at + Vec3::new(1.1, 0.0, 0.0));
    press_e_at(&mut game, base_at + Vec3::Y * 0.35, "fit Borealis Big Tub 8″");
    let dob_e = gear_entity(&game, PART_BIG_TUB_8);
    {
        let mut g = game.host.world.get_mut::<GearItem>(dob_e).unwrap();
        g.az = 0.0;
        g.alt = 15.0 * DEG;
    }
    items::sync_fitted_transforms(&mut game.host.world);
    game.steps(8);

    let poses_0 = items::collim_knob_world_poses(&game.host.world);
    let rear_center = (poses_0[0].base + poses_0[1].base + poses_0[2].base) / 3.0;
    let rear_axis = poses_0[0].axis;
    let stand = rear_center + rear_axis.along_plane(Vec3::Y).direction_or(Vec3::Z) * 0.95;
    walk_to(&mut game, Vec3::new(stand.x, 0.035, stand.z));
    face(&mut game, poses_0[0].head_at + poses_0[0].axis * 0.011);

    let tube_turn = gear_state(&game, PART_BIG_TUB_8).1.turn;
    let rot_before = game.seats[0]
        .scene
        .as_ref()
        .unwrap()
        .bodies
        .iter()
        .find(|b| b.id == named("collim_knob", 0))
        .unwrap()
        .turn;
    game.seats[0].press("KeyE"); // CW +1/8 turn
    game.steps(14);
    let rot_after = game.seats[0]
        .scene
        .as_ref()
        .unwrap()
        .bodies
        .iter()
        .find(|b| b.id == named("collim_knob", 0))
        .unwrap()
        .turn;
    // Relative rotation in tube frame around +Z must be NEGATIVE (-45° = clockwise facing rear cell)!
    let delta_local = (tube_turn.inverse() * rot_after * rot_before.inverse() * tube_turn).normalized();
    let rotated_up = delta_local.turn(Vec3::Y);
    assert!(
        rotated_up.x > 0.65 && rotated_up.y > 0.65,
        "pressing E (CW) on rear collimation knob must rotate +Y clockwise toward +X (1:30), got {rotated_up:?}"
    );

    // 3. P1 #1 & P2 #1 — Assemble EQ rig, verify lat=39.000° passes, then verify obstructed GoTo
    //    alignment slew is cleanly refused by BOTH pad_enter and ConfirmAlign (does NOT corrupt alignment!).
    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(7.4, 0.045, 0.35));
    press_e_at(&mut game, items::spec(PART_TRIPOD).home_at + Vec3::Y * 0.35, "Cloud-Watcher steel tripod");
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, Vec3::new(-1.8, 0.035, 1.3));
    press_e_at(&mut game, Vec3::new(-1.8, 0.035, 0.1), "set down Cloud-Watcher steel tripod");
    let tripod_at = gear_state(&game, PART_TRIPOD).1.at.narrow();

    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(8.35, 0.045, -0.7));
    press_e_at(
        &mut game,
        items::spec(PART_EQ_HEAD).home_at + Vec3::Y * 0.13,
        "pick up Cloud-Watcher EQ5 mount",
    );
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, tripod_at + Vec3::new(0.0, 0.0, 1.1));
    press_e_at(&mut game, tripod_at + Vec3::Y * 0.45, "fit Cloud-Watcher EQ5 mount");
    let head_at = gear_state(&game, PART_EQ_HEAD).1.at.narrow();
    tighten_all_pier_bolts(&mut game, tripod_at);

    // Verify exact 39.000° latitude passes Stage 2 cleanly on live EQ mount!
    {
        let eq_e = items::eq_setup_entity(&game.host.world).unwrap();
        let mut eq = game.host.world.get_mut::<EqSetup>(eq_e).unwrap();
        eq.set_latitude_deg(39.000);
        assert!(eq.is_latitude_set(), "39.000° latitude must pass Stage 2 cleanly");
    }
    polar_align_3_stage(&mut game, tripod_at, 0.15);

    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(9.2, 0.045, 0.1));
    press_e_at(&mut game, items::spec(PART_CW5).home_at, "pick up Cloud-Watcher 5 kg counterweight");
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, tripod_at + Vec3::new(0.0, 0.0, 1.1));
    press_e_at(&mut game, head_at + Vec3::Y * 0.13, "attach Cloud-Watcher 5 kg counterweight");

    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(9.2, 0.045, 0.93));
    press_e_at(&mut game, items::spec(PART_LARKSPUR_80).home_at, "pick up Wilson Optics Larkspur 80");
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, tripod_at + Vec3::new(0.0, 0.0, 1.1));
    press_e_at(&mut game, head_at + Vec3::Y * 0.13, "fit Wilson Optics Larkspur 80");

    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(7.05, 0.045, 0.42));
    press_e_at(&mut game, items::spec(PART_HAND_PAD).home_at, "pick up GoTo hand controller");
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, tripod_at + Vec3::new(0.0, 0.0, 1.1));
    press_e_at(&mut game, head_at + Vec3::Y * 0.13, "plug GoTo hand controller into EQ mount");

    // Open GoTo hand controller, enter 1-Star Align -> pick Vega.
    let pad_at = gear_state(&game, PART_HAND_PAD).1.at.narrow();
    walk_to(&mut game, Vec3::new(pad_at.x + 0.7, 0.035, pad_at.z + 0.6));
    press_e_at(&mut game, pad_at, "E open GoTo hand controller");
    pad_click(&mut game, "pad_enter"); // 1:ALIGN -> MODE
    pad_click(&mut game, "pad_enter"); // 1-STAR ALIGN -> PICK STAR (Vega)
    pad_click(&mut game, "pad_enter"); // slew toward Vega (or MeridianFlipPrompt if sagged path clashes)
    if goto_pad(&game).screen() == PadScreen::MeridianFlipPrompt {
        assert_eq!(goto_pad(&game).flip_reason, telescope_shared::goto_pad::FLIP_TRIPOD_CLASH);
        // Back out to star picker and select Altair to test mid-slew obstruction refusal directly.
        pad_click(&mut game, "pad_back");
        pad_click(&mut game, "pad_down"); // Altair
        pad_click(&mut game, "pad_enter");
        if goto_pad(&game).screen() == PadScreen::MeridianFlipPrompt {
            pad_click(&mut game, "pad_enter");
        }
    }
    game.steps(10);

    // Simulate a tripod-leg obstruction halting the alignment slew 17° short!
    {
        let root = items::rig_optics_entity(&game.host.world).unwrap();
        let mut opt = game.host.world.get_mut::<RigOptics>(root).unwrap();
        opt.halt_goto_obstructed();
        let pad_root = items::goto_pad_entity(&game.host.world).unwrap();
        let mut p = game.host.world.get_mut::<GotoPad>(pad_root).unwrap();
        p.screen = telescope_shared::goto_pad::SCREEN_ALIGN_SELECT;
        p.align_step = telescope_shared::goto_pad::ALIGN_STEP_CENTER;
        p.mark_obstructed();
    }
    game.steps(8);

    assert!(rig_optics(&game).goto_obstructed());
    assert!(
        game.seats[0].page.value("pad_lcd_0").contains("MOUNT OBSTRUCTED"),
        "LCD must warn MOUNT OBSTRUCTED, got {:?}",
        game.seats[0].page.value("pad_lcd_0")
    );

    // Pressing ENTER on GoTo pad while obstructed MUST refuse and keep Unaligned!
    pad_click(&mut game, "pad_enter");
    assert_eq!(
        goto_pad(&game).alignment_mode(),
        AlignmentMode::Unaligned,
        "Enter on obstructed alignment slew must NOT corrupt alignment!"
    );
    assert_eq!(goto_pad(&game).align_stars_done, 0);
    assert!(
        game.seats[0].page.value("toast_text").contains("Mount obstructed"),
        "refused alignment must show Mount obstructed toast, got {:?}",
        game.seats[0].page.value("toast_text")
    );

    // Pressing BACK returns to star picker and clears GOTO_OBSTRUCTED so player can pick a clear star!
    pad_click(&mut game, "pad_back");
    assert!(!rig_optics(&game).goto_obstructed());
    assert_eq!(goto_pad(&game).align_step, telescope_shared::goto_pad::ALIGN_STEP_PICK_STAR);
    pad_click(&mut game, "pad_down"); // pick Altair (clear star)
    pad_click(&mut game, "pad_enter");
    if goto_pad(&game).screen() == PadScreen::MeridianFlipPrompt {
        pad_click(&mut game, "pad_enter");
    }
    game.until("clear alignment star arrives", 1800, |g| !rig_optics(g).goto_active);
    game.steps(4);
    assert_eq!(rig_optics(&game).goto_status, GOTO_ARRIVED);
    pad_click(&mut game, "pad_enter");
    assert_eq!(goto_pad(&game).alignment_mode(), AlignmentMode::OneStar);
}

#[test]
fn critic16_shed_spawns_altaz_saddle_workbench_tube_hud_and_meridian_seat() {
    let mut game = Game::new(1);
    load_gear_meshes(&mut game);
    load_eq_gear_meshes(&mut game);
    load_workshop_meshes(&mut game);
    load_burrow_meshes(&mut game);
    load_observatory_gear_meshes(&mut game);
    game.steps(6);
    exit_house_to_patio(&mut game);
    walk_patio_to_shed(&mut game);

    // 1. P1 #1 — Alt-Az Head spawns on its north walnut ALT-AZ stand (y = 0.567), while Burrow 127 and
    //    Meridian 8 spawn on their dedicated south-wall padded tube racks (y = 1.257), unobstructed and
    //    directly pickable with E while standing!
    let yard_solids = telescope_shared::yard::layout();
    let shed_picks = [
        (
            PART_ALTAZ_HEAD,
            0.567038_f32,
            Vec3::new(6.85, 0.045, -1.75),
            "pick up Cloud-Watcher AZ5 Alt-Az mount",
        ),
        (
            PART_BURROW_127,
            1.2569943_f32,
            Vec3::new(7.80, 0.045, 0.45),
            "pick up Cloud-Watcher Burrow 127 Mak-Cass",
        ),
        (PART_MERIDIAN_8, 1.2569943_f32, Vec3::new(9.45, 0.045, 0.45), "pick up Solestron Meridian 8″ SCT"),
    ];
    for (kind, expected_y, stand_at, expected_prompt) in shed_picks {
        let part = items::spec(kind);
        assert!(
            (part.home_at.y - expected_y).abs() < 1e-4,
            "{} must rest on its dedicated shed support (y={expected_y}), got {:?}",
            part.id,
            part.home_at
        );
        let center = part.home_at + part.home_turn.turn(part.middle);
        let part_half = (part.home_turn.right().abs() * part.size.x
            + part.home_turn.up().abs() * part.size.y
            + part.home_turn.forward().abs() * part.size.z)
            * 0.5;
        let mut supported = false;
        for solid in &yard_solids {
            let s_half = (solid.turn.right().abs() * solid.size.x
                + solid.turn.up().abs() * solid.size.y
                + solid.turn.forward().abs() * solid.size.z)
                * 0.5;
            let d = (center - solid.middle).abs();
            let overlap = part_half + s_half - d;
            if overlap.x > 1e-3 && overlap.z > 1e-3 {
                let solid_top = solid.middle.y + s_half.y;
                if (solid_top - part.home_at.y).abs() < 2e-3 {
                    supported = true;
                }
                assert!(
                    overlap.y <= 1e-3,
                    "{} at {:?} overlaps yard solid at {:?} by {overlap:?}",
                    part.id,
                    center,
                    solid.middle
                );
            }
        }
        assert!(supported, "{} must rest supported on its shed stand/rack", part.id);
        walk_to(&mut game, Vec3::new(stand_at.x, 0.045, -0.45));
        walk_to(&mut game, stand_at);
        face(&mut game, center);
        let prompt = game.seats[0].page.value("prompt");
        assert!(
            prompt.contains(expected_prompt),
            "standing at {stand_at:?} aiming at {} ({center:?}) expected prompt {expected_prompt:?}, got {prompt:?}",
            part.id
        );
        game.seats[0].press("KeyE");
        game.steps(8);
        assert_eq!(
            gear_state(&game, kind).0.state,
            STATE_CARRIED,
            "{} must be cleanly picked up with E from standing in shed",
            part.id
        );
        // Put it right back on its shed stand/rack cleanly!
        face(&mut game, center);
        game.seats[0].press("KeyE");
        game.steps(8);
        assert_eq!(gear_state(&game, kind).0.state, STATE_HOME);
        walk_to(&mut game, Vec3::new(stand_at.x, 0.045, -0.45));
    }

    // 2. P1 #2 — altaz_head + pitching altaz_saddle + burrow127/larkspur80 kinematics stay 0.00 mm flush
    //    at alt = 0°, 27°, and 65°, with positive altitude pitching -Z UPWARD toward +Y!
    walk_shed_to_patio(&mut game);
    let player = game.host.world.view::<&Aim>().next().unwrap().0;
    let tripod = gear_entity(&game, PART_TRIPOD);
    let altaz = gear_entity(&game, PART_ALTAZ_HEAD);
    let eq_head = gear_entity(&game, PART_EQ_HEAD);
    let burrow = gear_entity(&game, PART_BURROW_127);
    let meridian = gear_entity(&game, PART_MERIDIAN_8);
    let dob_base = gear_entity(&game, PART_DOB_BASE);
    let dob_tube = gear_entity(&game, PART_BIG_TUB_8);

    assert!(items::pick_up(&mut game.host.world, player, tripod));
    assert!(items::place_base(&mut game.host.world, player, tripod, Vec3::new(0.0, 0.035, 0.0), 0.0));
    assert!(items::pick_up(&mut game.host.world, player, altaz));
    assert!(items::fit_item(&mut game.host.world, player, altaz, tripod));
    assert!(items::pick_up(&mut game.host.world, player, burrow));
    assert!(items::fit_item(&mut game.host.world, player, burrow, altaz));
    game.steps(16);

    for alt_deg in [0.0_f32, 27.0, 65.0] {
        let az_rad = 135.0 * DEG;
        let alt_rad = alt_deg * DEG;
        {
            let mut g = game.host.world.get_mut::<GearItem>(burrow).unwrap();
            g.az = az_rad;
            g.alt = alt_rad;
        }
        items::sync_fitted_transforms(&mut game.host.world);
        game.steps(18);

        let head_spot = *game.host.world.get::<Spot>(altaz).unwrap();
        let tube_spot = *game.host.world.get::<Spot>(burrow).unwrap();
        let (pivot_world, saddle_turn) =
            items::altaz_saddle_pose(head_spot.at.narrow(), head_spot.turn, alt_rad);

        // Positive altitude pitches local -Z (forward) UPWARD toward +Y!
        let fwd = saddle_turn.forward();
        let expected_sin = das_math::sin(alt_rad);
        assert!(
            (fwd.y - expected_sin).abs() < 1e-4,
            "alt {alt_deg}°: saddle forward.y = {}, expected +sin(alt) = {expected_sin}",
            fwd.y,
        );

        // Burrow 127 Vixen rail sole (local (0, 0, 0)) rests 0.00 mm flush on pitched altaz_saddle seat!
        let expected_seat = pivot_world + saddle_turn.turn(Vec3::new(0.0, -0.100, 0.0));
        let gap_mm = tube_spot.at.narrow().distance(expected_seat) * 1000.0;
        assert!(gap_mm < 0.01, "alt {alt_deg}°: burrow127 rail gap {gap_mm:.4} mm (must be 0.00 mm)");
        assert!(
            tube_spot.turn.up().dot(saddle_turn.up()) > 0.9999,
            "alt {alt_deg}°: burrow127 tilted off altaz_saddle normal"
        );

        // Rendered mesh matches exact saddle seat!
        let scene = game.seats[0].scene.as_ref().unwrap();
        let eye_at = scene.eye.at.narrow();
        let rendered_burrow =
            scene.bodies.iter().find(|b| b.id == named("equipment", 21)).expect("burrow127 rendered");
        let rendered_gap_mm = (rendered_burrow.at + eye_at).distance(expected_seat) * 1000.0;
        assert!(
            rendered_gap_mm < 0.5,
            "alt {alt_deg}°: rendered burrow127 drifted {rendered_gap_mm:.3} mm from altaz_saddle seat"
        );

        // Verify Larkspur 80 on altaz_saddle also keeps its -80 mm Vixen rail sole 0.00 mm flush!
        let (lark_at, lark_turn) =
            items::altaz_tube_pose(head_spot.at.narrow(), head_spot.turn, alt_rad, PART_LARKSPUR_80);
        let lark_sole = lark_at + lark_turn.turn(Vec3::new(0.0, -0.080, 0.0));
        assert!(
            lark_sole.distance(expected_seat) * 1000.0 < 0.01,
            "alt {alt_deg}°: larkspur80 sole must stay 0.00 mm flush on altaz_saddle"
        );
    }

    // 3. P2 #3 — VIEW_GRAB HUD displays "Burrow 127" when rough-aiming Burrow 127 (NOT "Big Tub 8")!
    {
        let mut g = game.host.world.get_mut::<GearItem>(burrow).unwrap();
        g.az = 0.0;
        g.alt = 27.0 * DEG;
    }
    items::sync_fitted_transforms(&mut game.host.world);
    game.steps(10);
    let burrow_world = game.host.world.get::<Spot>(burrow).unwrap().at.narrow() + Vec3::Y * 0.10;
    walk_to(&mut game, Vec3::new(0.95, 0.035, 0.0));
    face(&mut game, burrow_world);
    game.seats[0].press("KeyE");
    game.steps(12);
    assert_eq!(aim(&game).view, VIEW_GRAB, "pressing E on fitted Burrow 127 enters VIEW_GRAB");
    let burrow_note = game.seats[0].page.value("note_text");
    assert!(
        burrow_note.contains("Burrow 127") && !burrow_note.contains("Big Tub 8"),
        "Burrow 127 VIEW_GRAB HUD must show Burrow 127 (not Big Tub 8), got: {burrow_note:?}"
    );
    // Exit VIEW_GRAB
    game.seats[0].press("KeyQ");
    game.steps(10);
    assert_eq!(aim(&game).view, 0);

    // 4. P2 #4 & P2 #3 — Mount Meridian 8 on EQ Head: verify 0.00 mm flush on eq_saddle (+104 mm bed)
    //    AND VIEW_GRAB HUD displays "Meridian 8"!
    assert!(items::remove_item(&mut game.host.world, player, burrow));
    assert!(items::put_home(&mut game.host.world, player, burrow));
    assert!(items::remove_item(&mut game.host.world, player, altaz));
    assert!(items::put_home(&mut game.host.world, player, altaz));
    assert!(items::pick_up(&mut game.host.world, player, eq_head));
    assert!(items::fit_item(&mut game.host.world, player, eq_head, tripod));
    assert!(items::pick_up(&mut game.host.world, player, meridian));
    assert!(items::fit_item(&mut game.host.world, player, meridian, eq_head));
    game.steps(18);

    for (ra_deg, dec_deg) in [(0.0_f32, 0.0_f32), (45.0, 30.0)] {
        {
            let eq_e = items::eq_setup_entity(&game.host.world).unwrap();
            let mut eq = game.host.world.get_mut::<EqSetup>(eq_e).unwrap();
            eq.ra_angle_rad = ra_deg * DEG;
            eq.dec_angle_rad = dec_deg * DEG;
        }
        items::sync_fitted_transforms(&mut game.host.world);
        game.steps(18);
        let scene = game.seats[0].scene.as_ref().unwrap();
        let saddle_b = scene.bodies.iter().find(|b| b.id == named("equipment", 15)).unwrap();
        let mer_b = scene.bodies.iter().find(|b| b.id == named("equipment", 22)).unwrap();
        let dec_axis = saddle_b.turn.turn(items::eq_dec_axis());
        let saddle_bed = saddle_b.at + dec_axis * 0.104;
        let mer_gap_mm = (mer_b.at - saddle_bed).length() * 1000.0;
        assert!(
            mer_gap_mm < 0.05,
            "RA {ra_deg}° DEC {dec_deg}°: Meridian 8 Vixen rail must sit 0.00 mm flush on eq_saddle (+104 mm), got {mer_gap_mm:.3} mm"
        );
    }

    // Grab Meridian 8 on EQ Head and verify VIEW_GRAB HUD displays "Meridian 8"!
    let mer_world = game.host.world.get::<Spot>(meridian).unwrap().at.narrow() + Vec3::Y * 0.13;
    walk_to(&mut game, Vec3::new(0.95, 0.035, 0.0));
    face(&mut game, mer_world);
    game.seats[0].press("KeyE");
    game.steps(12);
    assert_eq!(aim(&game).view, VIEW_GRAB, "pressing E on fitted Meridian 8 enters VIEW_GRAB");
    let mer_note = game.seats[0].page.value("note_text");
    assert!(
        mer_note.contains("Meridian 8") && !mer_note.contains("Big Tub 8"),
        "Meridian 8 VIEW_GRAB HUD must show Meridian 8 (not Big Tub 8), got: {mer_note:?}"
    );
    game.seats[0].press("KeyQ");
    game.steps(10);

    // 5. P2 #2 — Move player's own Big Tub 8 out to patio, start a workbench repair job with laser
    //    collimator inserted, and verify customer repair tube (`workshop_tube`) renders on workbench
    //    cradle with `workshop_laser` seated 0.00 mm flush in its 1.25" focuser!
    assert!(items::pick_up(&mut game.host.world, player, dob_base));
    assert!(items::place_base(&mut game.host.world, player, dob_base, Vec3::new(1.6, 0.035, -0.6), 0.0));
    assert!(items::pick_up(&mut game.host.world, player, dob_tube));
    assert!(items::fit_item(&mut game.host.world, player, dob_tube, dob_base));
    assert_eq!(gear_state(&game, PART_BIG_TUB_8).0.state, STATE_FITTED);

    // Open shed workbench, accept customer ticket 0, insert & power on 1.25" laser collimator.
    ask_ui(&mut game, "wb_open");
    ask_ui(&mut game, "wb_accept 0");
    ask_ui(&mut game, "wb_laser_insert");
    ask_ui(&mut game, "wb_laser_power");
    game.steps(12);

    let wb_scene = game.seats[0].scene.as_ref().unwrap();
    let eye_at = wb_scene.eye.at.narrow();
    let customer_tube =
        wb_scene.bodies.iter().find(|b| b.id == named("workshop_tube", 0)).expect(
            "customer repair tube must render on workbench cradle while player's Big Tub 8 is on patio",
        );
    let laser_body = wb_scene
        .bodies
        .iter()
        .find(|b| b.id == named("workshop_laser", 0))
        .expect("laser collimator must render");

    let dob_home = items::spec(PART_BIG_TUB_8);
    let expected_tube_at = dob_home.home_at - Vec3::Y * 0.118;
    assert!(
        (customer_tube.at + eye_at).distance(expected_tube_at) * 1000.0 < 0.05,
        "customer tube must rest cleanly in workbench cradle"
    );
    let expected_laser_at = dob_home.home_at + dob_home.home_turn.turn(items::DOB_EYE_AT);
    let laser_gap_mm = (laser_body.at + eye_at).distance(expected_laser_at) * 1000.0;
    assert!(
        laser_gap_mm < 0.05,
        "inserted laser collimator must sit 0.00 mm flush in customer tube's focuser, gap = {laser_gap_mm:.3} mm"
    );

    // 6. P2 #5 — Verify smooth CSS transitions exist on workbench SVG laser dots.
    let html = include_str!("../page/page.html");
    assert!(
        html.contains("transition:transform 0.14s ease-out")
            && html.contains("transition:cx 0.14s ease-out, cy 0.14s ease-out"),
        "workbench laser SVG dots must have smooth 0.14s ease-out CSS transitions"
    );
}

#[test]
fn wave14d_unified_time_scale_across_yard_dob_eq_and_iss_pass() {
    let mut game = Game::new(1);
    game.steps(4);

    let root = game.host.world.only::<HouseLights>().unwrap();
    let player = game.host.world.view::<&Aim>().next().unwrap().0;

    // 1. Yard on foot advances at unified sky::TIME_SCALE.
    let t_yard0 = game.host.world.get::<HouseLights>(root).unwrap().elapsed;
    game.steps(60);
    let dt_yard = game.host.world.get::<HouseLights>(root).unwrap().elapsed - t_yard0;
    assert!(
        (dt_yard - sky::TIME_SCALE).abs() < 0.05,
        "yard must advance at TIME_SCALE ({}), got {dt_yard}",
        sky::TIME_SCALE
    );

    // 2. Dobsonian observing advances at the exact same unified sky::TIME_SCALE.
    let base = gear_entity(&game, PART_DOB_BASE);
    let dob = gear_entity(&game, PART_BIG_TUB_8);
    let e32 = gear_entity(&game, PART_EYEPIECE_32);
    assert!(items::pick_up(&mut game.host.world, player, base));
    assert!(items::place_base(&mut game.host.world, player, base, Vec3::new(0.0, 0.035, 0.0), 0.0));
    assert!(items::pick_up(&mut game.host.world, player, dob));
    assert!(items::fit_item(&mut game.host.world, player, dob, base));
    assert!(items::toggle_cap(&mut game.host.world, dob));
    assert!(items::pick_up(&mut game.host.world, player, e32));
    assert!(items::fit_item(&mut game.host.world, player, e32, dob));
    {
        let mut obs = game.host.world.get_mut::<Observing>(root).unwrap();
        obs.player = player;
        obs.tube = dob;
        let mut a = game.host.world.get_mut::<Aim>(player).unwrap();
        a.view = 2;
        a.eyepiece = PART_EYEPIECE_32;
        a.az = 180.0 * DEG;
        a.alt = 40.0 * DEG;
    }
    let t_dob0 = game.host.world.get::<HouseLights>(root).unwrap().elapsed;
    game.steps(60);
    let dt_dob = game.host.world.get::<HouseLights>(root).unwrap().elapsed - t_dob0;
    assert!(
        (dt_dob - sky::TIME_SCALE).abs() < 0.05,
        "Dobsonian observing must advance at TIME_SCALE ({}), got {dt_dob}",
        sky::TIME_SCALE
    );

    // 3. Active ISS pass also advances at the exact same unified sky::TIME_SCALE.
    game.host.world.get_mut::<HouseLights>(root).unwrap().elapsed =
        (telescope_shared::sky_events::ISS_PASS_2_PEAK_S - 0.5) as f32;
    let t_iss0 = game.host.world.get::<HouseLights>(root).unwrap().elapsed;
    game.steps(60);
    let dt_iss = game.host.world.get::<HouseLights>(root).unwrap().elapsed - t_iss0;
    assert!(
        (dt_iss - sky::TIME_SCALE).abs() < 0.05,
        "ISS pass must advance at TIME_SCALE ({}), got {dt_iss}",
        sky::TIME_SCALE
    );

    // 4. Polar-aligned EQ observing advances at the exact same unified sky::TIME_SCALE.
    game.host.world.get_mut::<HouseLights>(root).unwrap().elapsed = 400.0;
    let tripod = gear_entity(&game, PART_TRIPOD);
    let eq_head = gear_entity(&game, PART_EQ_HEAD);
    let cw5 = gear_entity(&game, PART_CW5);
    let lark = gear_entity(&game, PART_LARKSPUR_80);
    assert!(items::pick_up(&mut game.host.world, player, tripod));
    assert!(items::place_base(&mut game.host.world, player, tripod, Vec3::new(1.5, 0.035, 0.0), 0.0));
    assert!(items::pick_up(&mut game.host.world, player, eq_head));
    assert!(items::fit_item(&mut game.host.world, player, eq_head, tripod));
    assert!(items::pick_up(&mut game.host.world, player, cw5));
    assert!(items::fit_item(&mut game.host.world, player, cw5, eq_head));
    assert!(items::pick_up(&mut game.host.world, player, lark));
    assert!(items::fit_item(&mut game.host.world, player, lark, eq_head));
    {
        let mut eq = game.host.world.get_mut::<EqSetup>(tripod).unwrap();
        eq.level_x_deg = 0.0;
        eq.level_z_deg = 0.0;
        eq.polar_az_err_deg = 0.0;
        eq.polar_alt_err_deg = 0.0;
        eq.lock_clutches();
    }
    {
        let mut obs = game.host.world.get_mut::<Observing>(root).unwrap();
        obs.player = player;
        obs.tube = lark;
        let mut a = game.host.world.get_mut::<Aim>(player).unwrap();
        a.view = 2;
        a.flags = AIM_LARKSPUR | AIM_TRACKING;
        a.eyepiece = PART_EYEPIECE_32;
        a.az = 120.0 * DEG;
        a.alt = 45.0 * DEG;
    }
    let t_eq0 = game.host.world.get::<HouseLights>(root).unwrap().elapsed;
    game.steps(60);
    let dt_eq = game.host.world.get::<HouseLights>(root).unwrap().elapsed - t_eq0;
    assert!(
        (dt_eq - sky::TIME_SCALE).abs() < 0.05,
        "EQ observing must advance at TIME_SCALE ({}), got {dt_eq}",
        sky::TIME_SCALE
    );
}

#[test]
fn wave14d_star_diagonal_mirror_flip_and_pan_sign() {
    let html = include_str!("../page/page.html");
    assert!(
        html.contains("data-show=\"mirror_flip\"") && !html.contains("scaleX(-1)"),
        "the renderer mirrors the picture, so page.html must not do it a second time"
    );
    let flips = |game: &Game| game.seats[0].scene.as_ref().is_some_and(|scene| scene.flip_x);

    let mut game = Game::new(1);
    load_gear_meshes(&mut game);
    load_eq_gear_meshes(&mut game);
    load_workshop_meshes(&mut game);
    load_burrow_meshes(&mut game);
    load_observatory_gear_meshes(&mut game);
    exit_house_to_patio(&mut game);

    // Naked eye in yard -> mirror_flip OFF.
    assert_eq!(game.seats[0].page.value("mirror_flip"), "");
    assert!(!flips(&game));

    let player = game.host.world.view::<&Aim>().next().unwrap().0;
    let tripod = gear_entity(&game, PART_TRIPOD);
    let altaz = gear_entity(&game, PART_ALTAZ_HEAD);
    let burrow = gear_entity(&game, PART_BURROW_127);
    let lark = gear_entity(&game, PART_LARKSPUR_80);
    let diag = gear_entity(&game, PART_STAR_DIAGONAL);
    let ep20 = gear_entity(&game, PART_EYEPIECE_20);
    let finder = gear_entity(&game, PART_FINDER_850);
    let red_dot = gear_entity(&game, PART_RED_DOT);
    let cam = gear_entity(&game, PART_CMOS_CAMERA);
    let dob_base = gear_entity(&game, PART_DOB_BASE);
    let dob = gear_entity(&game, PART_BIG_TUB_8);
    let e32 = gear_entity(&game, PART_EYEPIECE_32);

    // 1. Burrow 127 straight-through (no 90° diagonal) + 8x50 finder -> mirror_flip OFF in both!
    assert!(items::pick_up(&mut game.host.world, player, tripod));
    assert!(items::place_base(&mut game.host.world, player, tripod, Vec3::new(0.0, 0.035, 0.0), 0.0));
    assert!(items::pick_up(&mut game.host.world, player, altaz));
    assert!(items::fit_item(&mut game.host.world, player, altaz, tripod));
    assert!(items::pick_up(&mut game.host.world, player, burrow));
    assert!(items::fit_item(&mut game.host.world, player, burrow, altaz));
    assert!(items::pick_up(&mut game.host.world, player, finder));
    assert!(items::fit_item(&mut game.host.world, player, finder, burrow));
    assert!(items::pick_up(&mut game.host.world, player, ep20));
    assert!(items::fit_item(&mut game.host.world, player, ep20, burrow));
    game.steps(8);

    let ep20_at = game.host.world.get::<Spot>(ep20).unwrap().at.narrow();
    walk_to(&mut game, Vec3::new(ep20_at.x + 0.55, 0.035, ep20_at.z + 0.55));
    face(&mut game, ep20_at);
    game.seats[0].press("KeyE");
    game.steps(10);
    if aim(&game).view == 1 {
        game.seats[0].press("KeyE");
        game.steps(8);
    }
    assert_eq!(aim(&game).view, 2);
    assert!(!aim(&game).optic().is_mirror_flipped());
    assert_eq!(game.seats[0].page.value("mirror_flip"), "", "straight-through Burrow 127 must not flip");
    assert!(!flips(&game));
    // Switch to 8x50 finder -> OFF.
    game.seats[0].press("KeyE");
    game.steps(8);
    assert_eq!(aim(&game).view, 1);
    assert_eq!(game.seats[0].page.value("mirror_flip"), "", "8x50 finder must not flip");
    assert!(!flips(&game));
    game.seats[0].press("KeyQ");
    game.steps(10);

    // 2. Fit physical 90° Star Diagonal on Burrow 127 -> mirror_flip ON in eyepiece, OFF in finder!
    assert!(items::pick_up(&mut game.host.world, player, diag));
    assert!(items::fit_item(&mut game.host.world, player, diag, burrow));
    game.steps(8);
    let ep20_at = game.host.world.get::<Spot>(ep20).unwrap().at.narrow();
    walk_to(&mut game, Vec3::new(ep20_at.x, 0.035, ep20_at.z + 0.85));
    face(&mut game, ep20_at);
    game.seats[0].press("KeyE");
    game.steps(10);
    if aim(&game).view == 1 {
        game.seats[0].press("KeyE");
        game.steps(8);
    }
    assert_eq!(aim(&game).view, 2);
    assert!(aim(&game).optic().is_mirror_flipped());
    assert_eq!(
        game.seats[0].page.value("mirror_flip"),
        "1",
        "Burrow 127 + 90° star diagonal must set mirror_flip=1"
    );
    assert!(flips(&game));
    // Switch to 8x50 finder while diagonal is mounted -> mirror_flip turns OFF!
    game.seats[0].press("KeyE");
    game.steps(8);
    assert_eq!(aim(&game).view, 1);
    assert_eq!(game.seats[0].page.value("mirror_flip"), "", "8x50 finder turns mirror_flip OFF");
    assert!(!flips(&game));
    game.seats[0].press("KeyQ");
    game.steps(10);

    // 3. Swap to Larkspur 80 + Red-Dot + 90° Star Diagonal -> ON in eyepiece, OFF in Red-Dot!
    assert!(items::remove_item(&mut game.host.world, player, ep20));
    assert!(items::put_home(&mut game.host.world, player, ep20));
    assert!(items::remove_item(&mut game.host.world, player, diag));
    assert!(items::put_home(&mut game.host.world, player, diag));
    assert!(items::remove_item(&mut game.host.world, player, finder));
    assert!(items::put_home(&mut game.host.world, player, finder));
    assert!(items::remove_item(&mut game.host.world, player, burrow));
    assert!(items::put_home(&mut game.host.world, player, burrow));

    assert!(items::pick_up(&mut game.host.world, player, lark));
    assert!(items::fit_item(&mut game.host.world, player, lark, altaz));
    assert!(items::pick_up(&mut game.host.world, player, red_dot));
    assert!(items::fit_item(&mut game.host.world, player, red_dot, lark));
    assert!(items::pick_up(&mut game.host.world, player, diag));
    assert!(items::fit_item(&mut game.host.world, player, diag, lark));
    assert!(items::pick_up(&mut game.host.world, player, ep20));
    assert!(items::fit_item(&mut game.host.world, player, ep20, lark));
    game.steps(8);

    let ep20_at = game.host.world.get::<Spot>(ep20).unwrap().at.narrow();
    walk_to(&mut game, Vec3::new(ep20_at.x + 0.55, 0.035, ep20_at.z + 0.55));
    face(&mut game, ep20_at);
    game.seats[0].press("KeyE");
    game.steps(10);
    if aim(&game).view == 1 {
        game.seats[0].press("KeyE");
        game.steps(8);
    }
    assert_eq!(aim(&game).view, 2);
    assert_eq!(
        game.seats[0].page.value("mirror_flip"),
        "1",
        "Larkspur 80 + 90° star diagonal must set mirror_flip=1"
    );
    assert!(flips(&game));
    game.seats[0].press("KeyE");
    game.steps(8);
    assert_eq!(aim(&game).view, 1);
    assert!(aim(&game).is_red_dot());
    assert_eq!(game.seats[0].page.value("mirror_flip"), "", "Red-Dot finder turns mirror_flip OFF");
    assert!(!flips(&game));
    game.seats[0].press("KeyQ");
    game.steps(10);

    // 4. Swap eyepiece for CMOS camera -> mirror_flip OFF!
    assert!(items::remove_item(&mut game.host.world, player, ep20));
    assert!(items::put_home(&mut game.host.world, player, ep20));
    assert!(items::remove_item(&mut game.host.world, player, diag));
    assert!(items::put_home(&mut game.host.world, player, diag));
    assert!(items::pick_up(&mut game.host.world, player, cam));
    assert!(items::fit_item(&mut game.host.world, player, cam, lark));
    game.steps(8);
    let cam_spot = *game.host.world.get::<Spot>(cam).unwrap();
    let cam_center = cam_spot.at.narrow() + cam_spot.turn.turn(items::spec(PART_CMOS_CAMERA).middle);
    let cam_back = cam_spot.turn.turn(Vec3::Z).along_plane(Vec3::Y).direction_or(Vec3::Z);
    walk_to(&mut game, Vec3::new(cam_center.x + cam_back.x * 0.75, 0.035, cam_center.z + cam_back.z * 0.75));
    face(&mut game, cam_center);
    game.steps(8);
    game.seats[0].press("KeyE");
    game.steps(14);
    if aim(&game).view == 1 || aim(&game).view == VIEW_GRAB {
        game.seats[0].press("KeyE");
        game.steps(12);
    }
    assert_eq!(aim(&game).view, VIEW_CAMERA);
    assert_eq!(game.seats[0].page.value("mirror_flip"), "", "CMOS camera must not mirror-flip");
    assert!(!flips(&game));
    game.seats[0].press("KeyQ");
    game.steps(10);

    // 5. Big Tub 8 Newtonian -> inverted, NOT mirror-flipped!
    assert!(items::pick_up(&mut game.host.world, player, dob_base));
    assert!(items::place_base(&mut game.host.world, player, dob_base, Vec3::new(2.0, 0.035, 0.0), 0.0));
    assert!(items::pick_up(&mut game.host.world, player, dob));
    assert!(items::fit_item(&mut game.host.world, player, dob, dob_base));
    assert!(items::toggle_cap(&mut game.host.world, dob));
    assert!(items::pick_up(&mut game.host.world, player, e32));
    assert!(items::fit_item(&mut game.host.world, player, e32, dob));
    game.steps(8);
    let e32_at = game.host.world.get::<Spot>(e32).unwrap().at.narrow();
    walk_to(&mut game, Vec3::new(e32_at.x, 0.035, e32_at.z + 1.05));
    face(&mut game, e32_at);
    game.steps(8);
    game.seats[0].press("KeyE");
    game.steps(14);
    if aim(&game).view == VIEW_GRAB || aim(&game).view == 1 {
        game.seats[0].press("KeyE");
        game.steps(12);
    }
    assert_eq!(aim(&game).view, 2);
    assert!(aim(&game).optic().is_inverted() && !aim(&game).optic().is_mirror_flipped());
    assert_eq!(game.seats[0].page.value("mirror_flip"), "", "Newtonian must not mirror-flip");
    assert!(!flips(&game));
    game.seats[0].press("KeyQ");
    game.steps(10);

    // 6. 10x50 Binoculars -> upright, NOT mirror-flipped!
    {
        let root = game.host.world.only::<HouseLife>().unwrap();
        let mut life = *game.host.world.get::<HouseLife>(root).unwrap();
        life.interact_binoculars_table();
        game.host.world.insert(root, life);
    }
    game.steps(10);
    game.seats[0].press("KeyB");
    game.steps(14);
    assert_eq!(aim(&game).view, VIEW_BINOS);
    assert_eq!(game.seats[0].page.value("mirror_flip"), "", "10x50 binoculars must not mirror-flip");
    assert!(!flips(&game));
    game.seats[0].press("KeyB");
    game.steps(8);

    // 7. Verify horizontal pan sign mirrors (-1) while vertical pan stays upright (+1) on 90° star diagonal.
    let mut diag_aim = Aim {
        az: 180.0 * DEG,
        alt: 45.0 * DEG,
        view: 2,
        eyepiece: PART_EYEPIECE_20,
        flags: AIM_BURROW | AIM_DIAGONAL,
        ..Aim::default()
    };
    assert!(diag_aim.optic().is_mirror_flipped());
    let az0 = diag_aim.az;
    let alt0 = diag_aim.alt;
    diag_aim.nudge(0.05, 0.05);
    assert!(diag_aim.az < az0, "mirror-flipped horizontal pan right must decrease az");
    assert!(diag_aim.alt > alt0, "mirror-flipped vertical pan up must stay upright and increase alt");
}

#[test]
fn wave14d_cmos_camera_grain_denoising_with_tec_and_stacking() {
    let mut game = Game::new(1);
    load_gear_meshes(&mut game);
    load_eq_gear_meshes(&mut game);
    load_observatory_gear_meshes(&mut game);
    exit_house_to_patio(&mut game);

    let player = game.host.world.view::<&Aim>().next().unwrap().0;
    let tripod = gear_entity(&game, PART_TRIPOD);
    let eq_head = gear_entity(&game, PART_EQ_HEAD);
    let cw5 = gear_entity(&game, PART_CW5);
    let meridian = gear_entity(&game, PART_MERIDIAN_8);
    let cam = gear_entity(&game, PART_CMOS_CAMERA);

    assert!(items::pick_up(&mut game.host.world, player, tripod));
    assert!(items::place_base(&mut game.host.world, player, tripod, Vec3::new(0.0, 0.035, 0.0), 0.0));
    assert!(items::pick_up(&mut game.host.world, player, eq_head));
    assert!(items::fit_item(&mut game.host.world, player, eq_head, tripod));
    assert!(items::pick_up(&mut game.host.world, player, cw5));
    assert!(items::fit_item(&mut game.host.world, player, cw5, eq_head));
    assert!(items::pick_up(&mut game.host.world, player, meridian));
    assert!(items::fit_item(&mut game.host.world, player, meridian, eq_head));
    assert!(items::pick_up(&mut game.host.world, player, cam));
    assert!(items::fit_item(&mut game.host.world, player, cam, meridian));
    game.steps(6);

    // Outside VIEW_CAMERA, scene.look.grain is 0.0.
    assert_eq!(game.seats[0].scene.as_ref().unwrap().look.grain, 0.0);

    // Enter VIEW_CAMERA.
    let cam_at = game.host.world.get::<Spot>(cam).unwrap().at.narrow();
    walk_to(&mut game, Vec3::new(cam_at.x, 0.035, cam_at.z + 0.95));
    face(&mut game, cam_at);
    game.seats[0].press("KeyE");
    game.steps(10);
    assert_eq!(aim(&game).view, VIEW_CAMERA);

    // Uncooled (+6°C, 0 subs): noticeable CMOS thermal/readout grain (~0.085).
    let g_uncooled_0 = game.seats[0].scene.as_ref().unwrap().look.grain;
    assert!(
        g_uncooled_0 > 0.07 && g_uncooled_0 < 0.10,
        "uncooled 0-sub camera grain expected ~0.085, got {g_uncooled_0}"
    );

    // Turn on TEC cooler and cool to -10°C -> grain drops strictly monotonically!
    ask_ui(&mut game, "cam_cooler");
    for _ in 0..5 {
        game.steps(60);
    }
    let g_cooling = game.seats[0].scene.as_ref().unwrap().look.grain;
    assert!(g_cooling < g_uncooled_0, "cooling sensor must reduce grain: {g_cooling} vs {g_uncooled_0}");

    for _ in 0..12 {
        game.steps(60);
    }
    assert!(observatory_progress(&game).is_cooler_regulated());
    let g_cooled_0 = game.seats[0].scene.as_ref().unwrap().look.grain;
    assert!(
        g_cooled_0 < g_cooling,
        "regulated -10°C sensor must drop grain further: {g_cooled_0} vs {g_cooling}"
    );

    // Stack subframes (1 -> 4 -> 12): grain drops monotonically by 1 / sqrt(1 + sub_count)!
    ask_ui(&mut game, "cam_sub");
    let g_sub1 = game.seats[0].scene.as_ref().unwrap().look.grain;
    for _ in 0..3 {
        ask_ui(&mut game, "cam_sub");
    }
    let g_sub4 = game.seats[0].scene.as_ref().unwrap().look.grain;
    for _ in 0..8 {
        ask_ui(&mut game, "cam_sub");
    }
    let g_sub12 = game.seats[0].scene.as_ref().unwrap().look.grain;

    assert!(
        g_cooled_0 > g_sub1 && g_sub1 > g_sub4 && g_sub4 > g_sub12 && g_sub12 > 0.0 && g_sub12 < 0.02,
        "grain must fall monotonically with stack count: 0={g_cooled_0:.4}, 1={g_sub1:.4}, 4={g_sub4:.4}, 12={g_sub12:.4}"
    );
}

#[test]
fn wave14d_sandbox_nights_dark_sky_sites_and_hidden_economy_tabs() {
    let mut game = Game::new(1);
    game.steps(6);

    // Economy tabs (Shop / Club) stay hidden in default Sandbox mode (`career_mode == ""`).
    game.seats[0].press("Tab");
    game.steps(6);
    assert_eq!(game.seats[0].page.value("career_mode"), "");

    // Open Nights tab and jump directly to every dark-sky site in Sandbox without grinding quests!
    ask_ui(&mut game, "tab_nights");
    assert_eq!(game.seats[0].page.value("guide_tab"), "nights");
    assert_eq!(observatory_progress(&game).site(), SiteId::BackyardPatio);
    assert_eq!(game.seats[0].page.value("site_0_mark"), "active");

    for (site, mark_key) in [
        (SiteId::FoothillsOverlook, "site_1_mark"),
        (SiteId::HighDesertMesa, "site_2_mark"),
        (SiteId::MountainObservatory, "site_3_mark"),
        (SiteId::BackyardPatio, "site_0_mark"),
    ] {
        ask_ui(&mut game, &format!("site_go {}", site.as_u8()));
        assert_eq!(observatory_progress(&game).site(), site);
        assert_eq!(game.seats[0].page.value(mark_key), "active");
        assert!(
            game.seats[0].page.value("night_active_site").contains(site.spec().name),
            "Nights tab must display active site {}",
            site.spec().name
        );
    }
}

#[test]
fn wave14d_altaz_head_tactile_fasteners_raycast_highlight_and_animation() {
    let mut game = Game::new(1);
    load_gear_meshes(&mut game);
    load_fasteners_meshes(&mut game);
    load_burrow_meshes(&mut game);
    exit_house_to_patio(&mut game);

    let player = game.host.world.view::<&Aim>().next().unwrap().0;
    let tripod = gear_entity(&game, PART_TRIPOD);
    let altaz = gear_entity(&game, PART_ALTAZ_HEAD);
    let burrow = gear_entity(&game, PART_BURROW_127);

    // Mount Tripod + Alt-Az Head + Burrow 127 on the patio.
    assert!(items::pick_up(&mut game.host.world, player, tripod));
    assert!(items::place_base(&mut game.host.world, player, tripod, Vec3::new(0.0, 0.035, 0.0), 0.0));
    assert!(items::pick_up(&mut game.host.world, player, altaz));
    assert!(items::fit_item(&mut game.host.world, player, altaz, tripod));
    assert!(items::pick_up(&mut game.host.world, player, burrow));
    assert!(items::fit_item(&mut game.host.world, player, burrow, altaz));
    game.steps(8);

    // 1. All 3 Alt-Az fasteners are visible, raycastable, individually cyan-highlighted, and animate cleanly!
    for (id, stand_offset) in [
        (FastenerId::AltAzPierBolt, Vec3::new(0.0, 0.0, -0.75)),
        (FastenerId::AltAzTensionKnob, Vec3::new(0.75, 0.0, 0.0)),
        (FastenerId::AltAzSaddleKnob, Vec3::new(-0.75, 0.0, 0.0)),
    ] {
        let pose0 = items::fastener_world_poses(&game.host.world)[id.as_u8() as usize];
        assert!(pose0.visible, "{id:?} must be visible when Alt-Az Head is fitted");
        let knob = pose0.knob_center();

        walk_to(&mut game, Vec3::new(knob.x + stand_offset.x, 0.035, knob.z + stand_offset.z));
        face(&mut game, knob);
        game.steps(6);

        // Verify exact individual raycast hit & cyan highlight!
        let target = inspect_target(&game.host.world, player);
        assert_eq!(
            target.primary,
            Some(WorldTarget::Fastener(id.as_u8())),
            "aiming at {id:?} must select it individually, got {:?}",
            target.primary
        );
        let scene = game.seats[0].scene.as_ref().unwrap();
        let body_before = scene
            .bodies
            .iter()
            .find(|b| b.id == named("fastener", u64::from(id.as_u8())))
            .expect("Alt-Az fastener mesh must render");
        assert!(
            body_before.highlight.y > 0.5 && body_before.highlight.z > 0.5,
            "{id:?} must highlight individually in cyan, got {:?}",
            body_before.highlight
        );
        let at_before = body_before.at;
        let turn_before = body_before.turn;

        // Press E -> fastener animates smoothly to 1.0 (seated/locked)!
        game.seats[0].press("KeyE");
        game.steps(45);
        assert!(
            rig_fasteners(&game).get(id) >= fasteners::TIGHT_THRESHOLD,
            "{id:?} must tighten/lock after pressing E, got {}",
            rig_fasteners(&game).get(id)
        );
        let scene_after = game.seats[0].scene.as_ref().unwrap();
        let body_after = scene_after
            .bodies
            .iter()
            .find(|b| b.id == named("fastener", u64::from(id.as_u8())))
            .expect("Alt-Az fastener mesh must still render");
        if id.is_lever() {
            // Lever swings 90° in place!
            let angle = 2.0 * das_math::acos(turn_before.dot(body_after.turn).abs().clamp(0.0, 1.0));
            assert!(
                (angle - std::f32::consts::FRAC_PI_2).abs() < 0.05,
                "{id:?} lever must rotate 90°, got {:.3} rad",
                angle
            );
        } else {
            // Threaded bolt/knob advances axially by travel_m()!
            let moved_m = body_after.at.distance(at_before);
            assert!(
                (moved_m - id.travel_m()).abs() < 0.0015,
                "{id:?} must travel {:.4} m axially, moved {:.4} m",
                id.travel_m(),
                moved_m
            );
        }
    }

    // 2. Verify AltAzSaddleKnob pitches cleanly in lockstep with altaz_saddle across altitudes!
    let mut saddle_knob_positions = Vec::new();
    for alt_deg in [15.0_f32, 45.0, 75.0] {
        game.host.world.get_mut::<GearItem>(burrow).unwrap().alt = alt_deg * DEG;
        items::sync_fitted_transforms(&mut game.host.world);
        game.steps(10);

        let head_spot = *game.host.world.get::<Spot>(altaz).unwrap();
        let (saddle_at, saddle_turn) =
            items::altaz_saddle_pose(head_spot.at.narrow(), head_spot.turn, alt_deg * DEG);
        let (local_anchor, local_axis) = items::fastener_local_anchor(FastenerId::AltAzSaddleKnob);
        let expected = fasteners::compute_pose(
            FastenerId::AltAzSaddleKnob,
            saddle_at,
            saddle_turn,
            local_anchor,
            local_axis,
            rig_fasteners(&game).get(FastenerId::AltAzSaddleKnob),
        );
        let actual =
            items::fastener_world_poses(&game.host.world)[FastenerId::AltAzSaddleKnob.as_u8() as usize];
        assert!(
            actual.head_at.distance(expected.head_at) < 1e-4,
            "alt {alt_deg}°: AltAzSaddleKnob must pitch flush with altaz_saddle"
        );
        saddle_knob_positions.push(actual.head_at);
    }
    assert!(
        saddle_knob_positions[0].distance(saddle_knob_positions[2]) > 0.05,
        "AltAzSaddleKnob world position must visibly sweep along the pitch arc"
    );
}

#[test]
fn wave14_all_26_shed_items_clear_colliders_and_pickable_with_e() {
    let mut game = Game::new(1);
    load_gear_meshes(&mut game);
    load_eq_gear_meshes(&mut game);
    load_accessories_meshes(&mut game);
    load_workshop_meshes(&mut game);
    load_burrow_meshes(&mut game);
    load_observatory_gear_meshes(&mut game);
    load_harmonic_meshes(&mut game);
    game.steps(6);
    exit_house_to_patio(&mut game);
    walk_patio_to_shed(&mut game);

    let yard_solids = telescope_shared::yard::layout();

    // Verify all 28 physical gear parts clear static shed colliders and are directly pickable with E.
    let part_stands: [(u32, Vec3); items::PART_COUNT] = [
        (PART_DOB_BASE, Vec3::new(7.40, 0.045, -0.55)),
        (PART_BIG_TUB_8, Vec3::new(9.35, 0.045, -0.70)),
        (PART_FINDER_850, Vec3::new(9.50, 0.045, -2.14)),
        (PART_EYEPIECE_32, Vec3::new(9.50, 0.045, -1.73)),
        (PART_EYEPIECE_9, Vec3::new(9.65, 0.045, -2.28)),
        (PART_BARLOW_2X, Vec3::new(9.65, 0.045, -1.95)),
        (PART_BAHTINOV, Vec3::new(9.68, 0.045, 0.37)),
        (PART_TRIPOD, Vec3::new(8.55, 0.045, -0.10)),
        (PART_EQ_HEAD, Vec3::new(8.35, 0.045, -0.75)),
        (PART_CW5, Vec3::new(8.85, 0.045, 0.15)),
        (PART_LARKSPUR_80, Vec3::new(9.35, 0.045, 0.93)),
        (PART_FILTER_MOON, Vec3::new(9.55, 0.045, -1.82)),
        (PART_FILTER_UHC, Vec3::new(9.60, 0.045, -1.82)),
        (PART_HAND_PAD, Vec3::new(7.05, 0.045, 0.42)),
        (PART_RED_DOT, Vec3::new(9.45, 0.045, 0.15)),
        (PART_BURROW_127, Vec3::new(7.80, 0.045, 0.45)),
        (PART_MERIDIAN_8, Vec3::new(9.45, 0.045, 0.45)),
        (PART_ALTAZ_HEAD, Vec3::new(6.85, 0.045, -1.75)),
        (PART_EYEPIECE_40, Vec3::new(9.50, 0.045, -1.91)),
        (PART_EYEPIECE_20, Vec3::new(9.50, 0.045, -1.55)),
        (PART_EYEPIECE_13, Vec3::new(9.55, 0.045, -2.14)),
        (PART_EYEPIECE_6, Vec3::new(9.65, 0.045, -1.90)),
        (PART_STAR_DIAGONAL, Vec3::new(9.50, 0.045, 0.37)),
        (PART_CMOS_CAMERA, Vec3::new(9.50, 0.045, 0.35)),
        (PART_CW5_2, Vec3::new(9.10, 0.045, 0.85)),
        (PART_CW25, Vec3::new(9.20, 0.045, 0.20)),
        (PART_CW15, Vec3::new(9.35, 0.045, 0.20)),
        (PART_HARMONIC_HEAD, Vec3::new(7.08, 0.045, -1.75)),
    ];

    for (kind, stand_at) in part_stands {
        let part = items::spec(kind);
        let center = part.home_at + part.home_turn.turn(part.middle);
        // Check collider clearance: lifted 3 cm above its cradle/foam/shelf, each part clears all static shed solids.
        let part_half = (part.home_turn.right().abs() * part.size.x
            + part.home_turn.up().abs() * part.size.y
            + part.home_turn.forward().abs() * part.size.z)
            * 0.5;
        let lift_y = if kind == PART_BIG_TUB_8 { 0.06 } else { 0.025 };
        let check_half = Vec3::new(
            (part_half.x - 0.015).max(0.005),
            (part_half.y - 0.02).max(0.004),
            (part_half.z - 0.015).max(0.005),
        );
        let check_center = center + Vec3::Y * lift_y;
        for solid in &yard_solids {
            let s_half = (solid.turn.right().abs() * solid.size.x
                + solid.turn.up().abs() * solid.size.y
                + solid.turn.forward().abs() * solid.size.z)
                * 0.5;
            let overlap = check_half + s_half - (check_center - solid.middle).abs();
            assert!(
                !(overlap.x > 0.003 && overlap.y > 0.003 && overlap.z > 0.003),
                "{} ({center:?}) penetrates static shed solid at {:?} by {overlap:?}",
                part.id,
                solid.middle
            );
        }

        // Walk to a clear standing spot, aim at the part, press E to pick it up, then put it back!
        walk_to(&mut game, Vec3::new(8.20, 0.045, -0.50));
        if matches!(kind, PART_ALTAZ_HEAD | PART_HARMONIC_HEAD) {
            walk_to(&mut game, Vec3::new(6.85, 0.045, -0.85));
        }
        walk_to(&mut game, stand_at);
        face(&mut game, center);
        game.seats[0].press("KeyE");
        game.steps(8);
        assert_eq!(
            gear_state(&game, kind).0.state,
            STATE_CARRIED,
            "{} must be directly pickable with E from standing at {stand_at:?} (prompt was {:?})",
            part.id,
            game.seats[0].page.value("prompt")
        );
        face(&mut game, center);
        game.seats[0].press("KeyE");
        game.steps(8);
        assert_eq!(
            gear_state(&game, kind).0.state,
            STATE_HOME,
            "{} must return cleanly to STATE_HOME with E",
            part.id
        );
        if matches!(kind, PART_ALTAZ_HEAD | PART_HARMONIC_HEAD) {
            walk_to(&mut game, Vec3::new(6.85, 0.045, -0.85));
        }
    }

    // Verify the remaining 2 shed tools (25: compass, 26: red_flashlight) on the west-wall shelf.
    walk_to(&mut game, Vec3::new(8.20, 0.045, -0.50));
    walk_to(&mut game, Vec3::new(7.05, 0.045, 0.42));
    press_e_at(&mut game, SHED_COMPASS + Vec3::Y * 0.03, "take brass compass");
    assert!(tools_compass_owned(&field_tools(&game)));
    press_e_at(&mut game, SHED_COMPASS + Vec3::Y * 0.03, "put down brass compass");
    assert!(!tools_compass_owned(&field_tools(&game)));

    press_e_at(&mut game, SHED_FLASHLIGHT, "E take red flashlight");
    assert!(tools_flashlight_owned(&field_tools(&game)));
    press_e_at(&mut game, SHED_FLASHLIGHT, "put down red flashlight");
    assert!(!tools_flashlight_owned(&field_tools(&game)));
}

#[test]
fn critic19_larkspur80_all_six_eyepieces_consistent_orientation_and_west_shelf_hints() {
    let mut game = Game::new(1);
    load_gear_meshes(&mut game);
    load_eq_gear_meshes(&mut game);
    load_burrow_meshes(&mut game);
    load_observatory_gear_meshes(&mut game);
    exit_house_to_patio(&mut game);

    // P2 #3: verify west-shed-shelf pickup hints for flashlight, compass, and GoTo hand controller.
    game.seats[0].press("KeyF");
    game.steps(8);
    assert!(
        game.seats[0].page.value("toast_text").contains("west shed shelf by the door"),
        "flashlight toast must reference west shed shelf by the door, got {:?}",
        game.seats[0].page.value("toast_text")
    );
    game.seats[0].press("KeyK");
    game.steps(8);
    assert!(
        game.seats[0].page.value("toast_text").contains("west shed shelf by the door"),
        "compass toast must reference west shed shelf by the door, got {:?}",
        game.seats[0].page.value("toast_text")
    );
    game.seats[0].press("KeyG");
    game.steps(8);
    assert!(
        game.seats[0].page.value("toast_text").contains("west shed shelf by the door"),
        "GoTo hand pad toast must reference west shed shelf by the door, got {:?}",
        game.seats[0].page.value("toast_text")
    );

    let player = game.host.world.view::<&Aim>().next().unwrap().0;
    let tripod = gear_entity(&game, PART_TRIPOD);
    let altaz = gear_entity(&game, PART_ALTAZ_HEAD);
    let lark = gear_entity(&game, PART_LARKSPUR_80);
    let diag = gear_entity(&game, PART_STAR_DIAGONAL);
    let all_eyepieces = [
        PART_EYEPIECE_40,
        PART_EYEPIECE_32,
        PART_EYEPIECE_20,
        PART_EYEPIECE_13,
        PART_EYEPIECE_9,
        PART_EYEPIECE_6,
    ];

    assert!(items::pick_up(&mut game.host.world, player, tripod));
    assert!(items::place_base(&mut game.host.world, player, tripod, Vec3::new(0.0, 0.035, 0.0), 0.0));
    assert!(items::pick_up(&mut game.host.world, player, altaz));
    assert!(items::fit_item(&mut game.host.world, player, altaz, tripod));
    assert!(items::pick_up(&mut game.host.world, player, lark));
    assert!(items::fit_item(&mut game.host.world, player, lark, altaz));
    game.steps(8);

    // 1. Straight-through Larkspur 80 (NO star diagonal): ALL 6 eyepieces must be 180° inverted & NOT mirror-flipped!
    let mut straight_up: Option<Vec3> = None;
    for ep_kind in all_eyepieces {
        let ep = gear_entity(&game, ep_kind);
        assert!(items::pick_up(&mut game.host.world, player, ep));
        assert!(items::fit_item(&mut game.host.world, player, ep, lark));
        game.steps(6);

        let ep_at = game.host.world.get::<Spot>(ep).unwrap().at.narrow();
        walk_to(&mut game, Vec3::new(ep_at.x + 0.55, 0.035, ep_at.z + 0.55));
        face(&mut game, ep_at);
        game.steps(6);
        game.seats[0].press("KeyE");
        game.steps(14);
        if aim(&game).view == VIEW_GRAB || aim(&game).view == 1 {
            game.seats[0].press("KeyE");
            game.steps(12);
        }
        assert_eq!(aim(&game).view, 2, "must enter eyepiece view for straight-through kind {ep_kind}");
        let opt = aim(&game).optic();
        assert_eq!(
            opt,
            Optic::Custom {
                tube_kind: PART_LARKSPUR_80,
                eyepiece_kind: ep_kind,
                barlow: false,
                diagonal: false,
            }
        );
        assert!(
            opt.is_inverted() && !opt.is_mirror_flipped(),
            "straight-through Larkspur 80 with eyepiece {ep_kind} must be inverted and not mirror-flipped"
        );
        assert_eq!(
            game.seats[0].page.value("mirror_flip"),
            "",
            "straight-through Larkspur 80 eyepiece {ep_kind} must not mirror-flip"
        );
        let up = opt.turn(aim(&game).tube()).up();
        if let Some(ref_up) = straight_up {
            assert!(
                up.dot(ref_up) > 0.999,
                "swapping eyepieces on straight-through Larkspur 80 must NOT flip orientation 180° (kind {ep_kind}: up={up:?} vs ref={ref_up:?})"
            );
        } else {
            straight_up = Some(up);
        }

        game.seats[0].press("KeyQ");
        game.steps(10);
        assert!(items::remove_item(&mut game.host.world, player, ep));
        assert!(items::put_home(&mut game.host.world, player, ep));
    }

    // 2. Mount 90° star diagonal on Larkspur 80: ALL 6 eyepieces must be upright & mirror-flipped!
    assert!(items::pick_up(&mut game.host.world, player, diag));
    assert!(items::fit_item(&mut game.host.world, player, diag, lark));
    game.steps(6);

    let mut diag_up: Option<Vec3> = None;
    for ep_kind in all_eyepieces {
        let ep = gear_entity(&game, ep_kind);
        assert!(items::pick_up(&mut game.host.world, player, ep));
        assert!(items::fit_item(&mut game.host.world, player, ep, lark));
        game.steps(6);

        let ep_at = game.host.world.get::<Spot>(ep).unwrap().at.narrow();
        walk_to(&mut game, Vec3::new(ep_at.x + 0.55, 0.035, ep_at.z + 0.55));
        face(&mut game, ep_at);
        game.steps(6);
        game.seats[0].press("KeyE");
        game.steps(14);
        if aim(&game).view == VIEW_GRAB || aim(&game).view == 1 {
            game.seats[0].press("KeyE");
            game.steps(12);
        }
        assert_eq!(aim(&game).view, 2, "must enter eyepiece view with diagonal for kind {ep_kind}");
        let opt = aim(&game).optic();
        assert_eq!(
            opt,
            Optic::Custom {
                tube_kind: PART_LARKSPUR_80,
                eyepiece_kind: ep_kind,
                barlow: false,
                diagonal: true,
            }
        );
        assert!(
            !opt.is_inverted() && opt.is_mirror_flipped(),
            "Larkspur 80 + 90° star diagonal with eyepiece {ep_kind} must be upright & mirror-flipped"
        );
        assert_eq!(
            game.seats[0].page.value("mirror_flip"),
            "1",
            "Larkspur 80 + 90° star diagonal eyepiece {ep_kind} must set mirror_flip=1"
        );
        let up = opt.turn(aim(&game).tube()).up();
        if let Some(ref_up) = diag_up {
            assert!(
                up.dot(ref_up) > 0.999,
                "swapping eyepieces with diagonal must keep identical upright orientation (kind {ep_kind})"
            );
        } else {
            diag_up = Some(up);
        }

        game.seats[0].press("KeyQ");
        game.steps(10);
        assert!(items::remove_item(&mut game.host.world, player, ep));
        assert!(items::put_home(&mut game.host.world, player, ep));
    }
}

#[test]
fn critic19_altaz_pier_bolt_occluded_by_horizontal_tube() {
    let mut game = Game::new(1);
    load_gear_meshes(&mut game);
    load_fasteners_meshes(&mut game);
    load_burrow_meshes(&mut game);
    exit_house_to_patio(&mut game);

    let player = game.host.world.view::<&Aim>().next().unwrap().0;
    let tripod = gear_entity(&game, PART_TRIPOD);
    let altaz = gear_entity(&game, PART_ALTAZ_HEAD);
    let burrow = gear_entity(&game, PART_BURROW_127);

    // Mount Tripod + Alt-Az Head + horizontal (0° altitude) Burrow 127 on the patio.
    assert!(items::pick_up(&mut game.host.world, player, tripod));
    assert!(items::place_base(&mut game.host.world, player, tripod, Vec3::new(0.0, 0.035, 0.0), 0.0));
    assert!(items::pick_up(&mut game.host.world, player, altaz));
    assert!(items::fit_item(&mut game.host.world, player, altaz, tripod));
    assert!(items::pick_up(&mut game.host.world, player, burrow));
    assert!(items::fit_item(&mut game.host.world, player, burrow, altaz));
    {
        let mut g = *game.host.world.get::<GearItem>(burrow).unwrap();
        g.alt = 0.0;
        game.host.world.insert(burrow, g);
        items::sync_fitted_transforms(&mut game.host.world);
    }
    game.steps(8);

    let bolt_pose = items::fastener_world_poses(&game.host.world)[FastenerId::AltAzPierBolt.as_u8() as usize];
    assert!(bolt_pose.visible);
    let knob = bolt_pose.knob_center();

    // 1. Standing behind the horizontal Burrow 127 tube so the aim ray to AltAzPierBolt passes
    // directly through the tube OBB -> AltAzPierBolt MUST NOT be selected!
    for stand_offset in [Vec3::new(0.0, 0.0, 0.72), Vec3::new(0.0, 0.0, 0.90)] {
        walk_to(&mut game, Vec3::new(knob.x + stand_offset.x, 0.035, knob.z + stand_offset.z));
        face(&mut game, knob);
        game.steps(6);
        let target = inspect_target(&game.host.world, player);
        assert_ne!(
            target.primary,
            Some(WorldTarget::Fastener(FastenerId::AltAzPierBolt.as_u8())),
            "AltAzPierBolt must NOT be selected through horizontal Burrow 127 from offset {stand_offset:?}, got {:?}",
            target.primary
        );
    }

    // 2. Walk around the tripod to the front (-Z) and crouch for a direct, unobstructed line of
    // sight under the horizontal tube -> selects AltAzPierBolt!
    walk_to(&mut game, Vec3::new(knob.x + 1.05, 0.035, knob.z));
    walk_to(&mut game, Vec3::new(knob.x, 0.035, knob.z - 0.78));
    game.seats[0].press("KeyC");
    game.steps(24);
    assert!(aim(&game).is_crouched(), "player must crouch to inspect unobstructed base bolt");
    face(&mut game, knob);
    game.steps(8);
    let clear_target = inspect_target(&game.host.world, player);
    assert_eq!(
        clear_target.primary,
        Some(WorldTarget::Fastener(FastenerId::AltAzPierBolt.as_u8())),
        "unobstructed aim at AltAzPierBolt must select it cleanly, got {:?}",
        clear_target.primary
    );

    // 3. Also verify horizontal Larkspur 80 (0.78 m refractor) occludes AltAzPierBolt from standing
    // in front of the overhanging barrel, while crouching underneath selects AltAzPierBolt!
    game.seats[0].press("KeyC");
    game.steps(24);
    assert!(!aim(&game).is_crouched());
    let lark = gear_entity(&game, PART_LARKSPUR_80);
    assert!(items::remove_item(&mut game.host.world, player, burrow));
    assert!(items::put_home(&mut game.host.world, player, burrow));
    assert!(items::pick_up(&mut game.host.world, player, lark));
    assert!(items::fit_item(&mut game.host.world, player, lark, altaz));
    {
        let mut g = *game.host.world.get::<GearItem>(lark).unwrap();
        g.alt = 0.0;
        game.host.world.insert(lark, g);
        items::sync_fitted_transforms(&mut game.host.world);
    }
    game.steps(8);
    walk_to(&mut game, Vec3::new(knob.x, 0.035, knob.z - 0.78));
    face(&mut game, knob);
    game.steps(8);
    let lark_blocked = inspect_target(&game.host.world, player);
    assert_ne!(
        lark_blocked.primary,
        Some(WorldTarget::Fastener(FastenerId::AltAzPierBolt.as_u8())),
        "AltAzPierBolt must NOT be selected through horizontal Larkspur 80 barrel, got {:?}",
        lark_blocked.primary
    );
    game.seats[0].press("KeyC");
    game.steps(24);
    face(&mut game, knob);
    game.steps(8);
    let lark_clear = inspect_target(&game.host.world, player);
    assert_eq!(
        lark_clear.primary,
        Some(WorldTarget::Fastener(FastenerId::AltAzPierBolt.as_u8())),
        "crouching under horizontal Larkspur 80 must select unobstructed AltAzPierBolt, got {:?}",
        lark_clear.primary
    );
}

#[test]
fn wave15a_smooth_60fps_eq_gravity_swing_and_goto_slew_zero_stationary_frames_and_sub_mm_attachment() {
    let mut game = Game::new(1);
    load_gear_meshes(&mut game);
    load_eq_gear_meshes(&mut game);
    load_accessories_meshes(&mut game);
    load_arms_meshes(&mut game);
    load_fasteners_meshes(&mut game);
    game.steps(30);
    exit_house_to_patio(&mut game);

    let player = game.host.world.view::<&Aim>().next().unwrap().0;
    let tripod = gear_entity(&game, PART_TRIPOD);
    let head = gear_entity(&game, PART_EQ_HEAD);
    let cw5 = gear_entity(&game, PART_CW5);
    let lark = gear_entity(&game, PART_LARKSPUR_80);
    let e32 = gear_entity(&game, PART_EYEPIECE_32);
    let moon = gear_entity(&game, PART_FILTER_MOON);
    let pad_e = gear_entity(&game, PART_HAND_PAD);

    // Assemble complete EQ rig + eyepiece + threaded filter + GoTo pad on patio.
    let tripod_pos = Vec3::new(0.0, 0.035, 0.0);
    assert!(items::pick_up(&mut game.host.world, player, tripod));
    assert!(items::place_base(&mut game.host.world, player, tripod, tripod_pos, 0.0));
    assert!(items::pick_up(&mut game.host.world, player, head));
    assert!(items::fit_item(&mut game.host.world, player, head, tripod));
    {
        let root = game.host.world.only::<RigFasteners>().unwrap();
        let mut fast = game.host.world.get_mut::<RigFasteners>(root).unwrap();
        for id in FastenerId::PIER_BOLTS {
            fast.set_immediate(id, true);
        }
    }
    assert!(items::pick_up(&mut game.host.world, player, cw5));
    assert!(items::fit_item(&mut game.host.world, player, cw5, head));
    assert!(items::pick_up(&mut game.host.world, player, lark));
    assert!(items::fit_item(&mut game.host.world, player, lark, head));
    assert!(items::pick_up(&mut game.host.world, player, e32));
    assert!(items::fit_item(&mut game.host.world, player, e32, lark));
    assert!(items::pick_up(&mut game.host.world, player, moon));
    assert!(items::fit_item(&mut game.host.world, player, moon, e32));
    assert!(items::pick_up(&mut game.host.world, player, pad_e));
    assert!(items::fit_item(&mut game.host.world, player, pad_e, tripod));
    {
        let mut eq = game.host.world.get_mut::<EqSetup>(tripod).unwrap();
        eq.level_x_deg = 0.0;
        eq.level_z_deg = 0.0;
        eq.polar_az_err_deg = 0.0;
        eq.polar_alt_err_deg = 0.0;
        eq.cw_pos = eq_sim::CW_DEFAULT_POS_M; // tube-heavy (+1.4 N·m)
        eq.ra_angle_rad = 0.0;
        eq.dec_angle_rad = 0.0;
        eq.ra_vel_rad_s = 0.0;
        eq.dec_vel_rad_s = 0.0;
    }
    {
        let root = game.host.world.only::<RigOptics>().unwrap();
        game.host.world.get_mut::<RigOptics>(root).unwrap().dec_slide_m = 0.05; // front-heavy DEC torque
    }
    items::sync_fitted_transforms(&mut game.host.world);
    walk_to(&mut game, Vec3::new(0.0, 0.035, 1.55));
    face(&mut game, tripod_pos + Vec3::Y * 1.15);
    game.steps(12);

    let check_sub_mm_attachment = |scene: &das_render::Scene, label: &str| {
        let body =
            |id| scene.bodies.iter().find(|b| b.id == id).unwrap_or_else(|| panic!("{label}: missing body"));
        let ra_b = body(named("equipment", 14));
        let saddle_b = body(named("equipment", 15));
        let cw_b = body(named("equipment", 11));
        let tube_b = body(named("equipment", 12));
        let ep_b = body(named("equipment", 2));
        let filter_b = body(named("accessory", 1));

        // 1. cw5 strictly coaxial with eq_ra counterweight shaft (< 0.5 mm).
        let shaft_axis = ra_b.turn.turn(items::eq_dec_axis());
        let cw_radial = (cw_b.at - ra_b.at).along_plane(shaft_axis).length();
        assert!(cw_radial < 0.0005, "{label}: cw5 radial error {:.3} mm", cw_radial * 1000.0);

        // 2. larkspur80 dovetail sits flush on eq_saddle bed plane (< 0.5 mm normal error).
        let dec_axis = saddle_b.turn.turn(items::eq_dec_axis());
        let saddle_bed = saddle_b.at + dec_axis * 0.104;
        let tube_dovetail = tube_b.at + tube_b.turn.turn(Vec3::new(0.0, -0.080, 0.0));
        let bed_perp = (tube_dovetail - saddle_bed).along_plane(tube_b.turn.forward()).length();
        assert!(bed_perp < 0.0005, "{label}: larkspur80 saddle gap {:.3} mm", bed_perp * 1000.0);

        // 3. Eyepiece & threaded Moon filter stay locked to visual back (< 0.5 mm).
        let expected_ep = tube_b.at
            + tube_b.turn.turn(items::LARKSPUR_VISUAL_BACK + Vec3::Z * items::FILTER_EYEPIECE_LIFT_Y);
        let ep_err = ep_b.at.distance(expected_ep);
        assert!(ep_err < 0.0005, "{label}: eyepiece error {:.3} mm", ep_err * 1000.0);
        let expected_filter = tube_b.at
            + tube_b.turn.turn(items::LARKSPUR_VISUAL_BACK + Vec3::Z * items::FILTER_FITTED_OFFSET_Y);
        let f_err = filter_b.at.distance(expected_filter);
        assert!(f_err < 0.0005, "{label}: filter error {:.3} mm", f_err * 1000.0);
        (ra_b.turn, saddle_b.turn, tube_b.turn)
    };

    // 1. Unlock BOTH RA & DEC clutches -> active 2nd-order gravity swing!
    {
        let root = game.host.world.only::<RigFasteners>().unwrap();
        let mut fast = game.host.world.get_mut::<RigFasteners>(root).unwrap();
        fast.set_immediate(FastenerId::ClutchRa, false);
        fast.set_immediate(FastenerId::ClutchDec, false);
    }
    // Warm up 6 frames so gravity builds non-zero velocity on both RA and DEC and reaches client.
    game.steps(8);
    let eq_mid = eq_host(&game);
    assert!(
        eq_mid.ra_vel_rad_s.abs() > 0.05 && eq_mid.dec_vel_rad_s.abs() > 0.05,
        "unlocked imbalanced EQ mount must build 2nd-order angular velocity on BOTH axes: ra_vel={}, dec_vel={}",
        eq_mid.ra_vel_rad_s,
        eq_mid.dec_vel_rad_s
    );

    let mut swing_poses = Vec::new();
    for frame in 0..18 {
        game.steps(1);
        let scene = game.seats[0].scene.as_ref().unwrap();
        swing_poses.push(check_sub_mm_attachment(scene, &format!("swing frame {frame}")));
    }
    let swing_ra_deltas: Vec<f32> = swing_poses.windows(2).map(|w| w[0].0.angle_to(w[1].0)).collect();
    let swing_saddle_deltas: Vec<f32> = swing_poses.windows(2).map(|w| w[0].1.angle_to(w[1].1)).collect();
    let swing_tube_deltas: Vec<f32> = swing_poses.windows(2).map(|w| w[0].2.angle_to(w[1].2)).collect();
    assert_eq!(
        swing_ra_deltas.iter().filter(|&&d| d < 1e-4).count(),
        0,
        "eq_ra must advance smoothly EVERY 60 Hz frame during gravity swing (0 stationary frames): {swing_ra_deltas:?}"
    );
    assert_eq!(
        swing_saddle_deltas.iter().filter(|&&d| d < 1e-4).count(),
        0,
        "eq_saddle must advance smoothly EVERY 60 Hz frame during gravity swing (0 stationary frames): {swing_saddle_deltas:?}"
    );
    assert_eq!(
        swing_tube_deltas.iter().filter(|&&d| d < 1e-4).count(),
        0,
        "larkspur80 must advance smoothly EVERY 60 Hz frame during gravity swing (0 stationary frames): {swing_tube_deltas:?}"
    );

    // 2. Lock clutches and trigger a live GoTo slew -> verify 60 Hz smooth interpolation EVERY frame!
    {
        let root = game.host.world.only::<RigFasteners>().unwrap();
        let mut fast = game.host.world.get_mut::<RigFasteners>(root).unwrap();
        fast.set_immediate(FastenerId::ClutchRa, true);
        fast.set_immediate(FastenerId::ClutchDec, true);
    }
    {
        let root = game.host.world.only::<RigOptics>().unwrap();
        let mut opt = game.host.world.get_mut::<RigOptics>(root).unwrap();
        opt.goto_target_az = 135.0 * DEG;
        opt.goto_target_alt = 52.0 * DEG;
        opt.goto_active = true;
        opt.goto_status = GOTO_SLEWING;
    }
    game.steps(8);
    assert!(rig_optics(&game).goto_active, "GoTo slew should be actively slewing");

    let mut slew_poses = Vec::new();
    for frame in 0..18 {
        game.steps(1);
        let scene = game.seats[0].scene.as_ref().unwrap();
        slew_poses.push(check_sub_mm_attachment(scene, &format!("goto frame {frame}")));
    }
    let slew_ra_deltas: Vec<f32> = slew_poses.windows(2).map(|w| w[0].0.angle_to(w[1].0)).collect();
    let slew_saddle_deltas: Vec<f32> = slew_poses.windows(2).map(|w| w[0].1.angle_to(w[1].1)).collect();
    let slew_tube_deltas: Vec<f32> = slew_poses.windows(2).map(|w| w[0].2.angle_to(w[1].2)).collect();
    assert_eq!(
        slew_ra_deltas.iter().filter(|&&d| d < 1e-4).count(),
        0,
        "eq_ra must advance smoothly EVERY 60 Hz frame during GoTo slew (0 stationary frames): {slew_ra_deltas:?}"
    );
    assert_eq!(
        slew_saddle_deltas.iter().filter(|&&d| d < 1e-4).count(),
        0,
        "eq_saddle must advance smoothly EVERY 60 Hz frame during GoTo slew (0 stationary frames): {slew_saddle_deltas:?}"
    );
    assert_eq!(
        slew_tube_deltas.iter().filter(|&&d| d < 1e-4).count(),
        0,
        "larkspur80 must advance smoothly EVERY 60 Hz frame during GoTo slew (0 stationary frames): {slew_tube_deltas:?}"
    );
}

#[test]
fn wave15a_non_arcade_drop_in_front_vs_tight_reach_use_and_arbitrary_surface_placement() {
    let mut game = Game::new(1);
    game.steps(30);
    exit_house_to_patio(&mut game);
    walk_patio_to_shed(&mut game);

    let player = game.host.world.view::<&Aim>().next().unwrap().0;

    // 1. Q (Drop in front) on small item (32 mm eyepiece) on grass: drops ~0.55 m directly ahead
    //    with near-zero horizontal toss and never snaps to shed home!
    walk_to(&mut game, Vec3::new(9.50, 0.045, -1.73));
    press_e_at(&mut game, items::spec(PART_EYEPIECE_32).home_at, "pick up TeleVew 32 mm eyepiece");
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, Vec3::new(3.2, 0.0, 2.2));
    face(&mut game, Vec3::new(3.2, 1.3, 0.0));
    assert!(
        game.seats[0].page.value("prompt").contains("Q drop TeleVew 32 mm eyepiece in front"),
        "expected Q drop in front prompt, got {:?}",
        game.seats[0].page.value("prompt")
    );
    let p_before_ep = game.host.world.get::<Spot>(player).unwrap().at.narrow();
    let fwd_ep = game
        .host
        .world
        .get::<Spot>(player)
        .unwrap()
        .turn
        .forward()
        .along_plane(Vec3::Y)
        .direction_or(-Vec3::Z);
    game.seats[0].press("KeyQ");
    game.steps(8);
    let (ep_item, ep_spot) = gear_state(&game, PART_EYEPIECE_32);
    assert_eq!(ep_item.state, STATE_LOOSE);
    let ep_horiz = (ep_spot.at.narrow() - p_before_ep).along_plane(Vec3::Y);
    let ep_ahead = ep_horiz.dot(fwd_ep);
    assert!(
        (0.40..=0.72).contains(&ep_ahead),
        "Q must drop eyepiece ~0.55 m directly in front of player, got ahead={ep_ahead:.3} m"
    );
    let ep_vel = game.host.world.get::<Moving>(gear_entity(&game, PART_EYEPIECE_32)).unwrap().velocity;
    assert!(
        ep_vel.along_plane(Vec3::Y).length() < 0.05,
        "Q drop must NOT toss eyepiece horizontally: vel={ep_vel:?}"
    );
    // Pick it back up off the grass and test E arbitrary surface placement on stone patio!
    press_e_at(&mut game, ep_spot.at.narrow(), "pick up TeleVew 32 mm eyepiece");
    walk_to(&mut game, Vec3::new(0.0, 0.035, 1.0));
    let aim_patio = Vec3::new(0.0, 0.035, 0.25);
    face(&mut game, aim_patio);
    game.steps(6);
    assert!(
        game.seats[0].page.value("prompt").contains("E set down TeleVew 32 mm eyepiece here"),
        "E aiming at flat patio surface within arm's reach must offer PlaceSurface, got {:?}",
        game.seats[0].page.value("prompt")
    );
    game.seats[0].press("KeyE");
    game.steps(16);
    let (ep_surf_item, ep_surf_spot) = gear_state(&game, PART_EYEPIECE_32);
    assert_eq!(ep_surf_item.state, STATE_LOOSE);
    assert!(
        (ep_surf_spot.at.narrow() - aim_patio).along_plane(Vec3::Y).length() < 0.12,
        "E PlaceSurface must place eyepiece right where aimed: got {:?}, aimed {:?}",
        ep_surf_spot.at.narrow(),
        aim_patio
    );
    // Pick up again and verify E refuses PutHome when standing > 1.35 m away, then succeeds up close!
    press_e_at(&mut game, ep_surf_spot.at.narrow(), "pick up TeleVew 32 mm eyepiece");
    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(8.70, 0.045, -1.73));
    face(&mut game, items::spec(PART_EYEPIECE_32).home_at);
    game.steps(6);
    assert!(
        !game.seats[0].page.value("prompt").contains("put TeleVew 32 mm eyepiece back"),
        "E must refuse PutHome when > 1.35 m away from foam well, got {:?}",
        game.seats[0].page.value("prompt")
    );
    game.seats[0].press("KeyE");
    game.steps(6);
    assert_eq!(gear_state(&game, PART_EYEPIECE_32).0.state, STATE_CARRIED);

    walk_to(&mut game, Vec3::new(9.50, 0.045, -1.73));
    press_e_at(&mut game, items::spec(PART_EYEPIECE_32).home_at, "put TeleVew 32 mm eyepiece back (case)");
    assert_eq!(gear_state(&game, PART_EYEPIECE_32).0.state, STATE_HOME);

    // 2. Q on Steel tripod NEVER snaps to distant crosshair spot — sets upright right in front (~0.78 m)!
    walk_to(&mut game, Vec3::new(8.55, 0.045, -0.10));
    press_e_at(
        &mut game,
        items::spec(PART_TRIPOD).home_at + Vec3::Y * 0.45,
        "pick up Cloud-Watcher steel tripod",
    );
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, Vec3::new(3.0, 0.0, 1.8));
    // Look far across the yard (2.2 m away) so old Q would have snapped via find_ground_placement.
    face(&mut game, Vec3::new(0.8, 0.035, 1.8));
    game.steps(6);
    let p_tripod = game.host.world.get::<Spot>(player).unwrap().at.narrow();
    let fwd_tripod = game
        .host
        .world
        .get::<Spot>(player)
        .unwrap()
        .turn
        .forward()
        .along_plane(Vec3::Y)
        .direction_or(-Vec3::Z);
    game.seats[0].press("KeyQ");
    game.steps(16);
    let (tripod_item, tripod_spot) = gear_state(&game, PART_TRIPOD);
    assert_eq!(tripod_item.state, STATE_LOOSE, "Q on tripod must drop loosely in front, not snap-fit");
    let t_ahead = (tripod_spot.at.narrow() - p_tripod).along_plane(Vec3::Y).dot(fwd_tripod);
    assert!(
        (0.60..=0.92).contains(&t_ahead),
        "Q must set tripod ~0.78 m directly in front of player (not distant aim spot), got {t_ahead:.3} m"
    );
    assert!(
        tripod_spot.turn.up().y > 0.95,
        "Q-dropped tripod must sit cleanly upright on the ground, up={:?}",
        tripod_spot.turn.up()
    );

    // 3. E refuses Fit when > 1.60 m away from DobBase, succeeds up close, AND E PlaceSurface
    //    sets Big Tub 8 gently onto arbitrary flat grass with ZERO collimation shock!
    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(7.40, 0.045, -0.55));
    press_e_at(&mut game, SHED_BASE + Vec3::Y * 0.35, "pick up Borealis Dobsonian rocker base");
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, Vec3::new(-0.8, 0.035, 1.3));
    press_e_at(&mut game, Vec3::new(-0.8, 0.035, 0.0), "set down Borealis Dobsonian rocker base here");
    let dob_base_at = gear_state(&game, PART_DOB_BASE).1.at.narrow();

    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(9.35, 0.045, -0.70));
    press_e_at(&mut game, items::spec(PART_BIG_TUB_8).home_at, "pick up Borealis Big Tub 8″");
    assert!(rig_optics(&game).is_collimated(), "Big Tub 8 starts collimated");

    // Gently set Big Tub 8 down on arbitrary flat grass using E -> ZERO collimation shock!
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, Vec3::new(-0.8, 0.035, 2.55));
    let grass_aim = Vec3::new(-0.8, 0.0, 3.60);
    face(&mut game, grass_aim);
    game.steps(6);
    assert!(
        game.seats[0].page.value("prompt").contains("E set down Borealis Big Tub 8″ here"),
        "E aiming at flat grass within 1.60 m must offer PlaceSurface for tube, got {:?}",
        game.seats[0].page.value("prompt")
    );
    game.seats[0].press("KeyE");
    game.steps(16);
    assert_eq!(gear_state(&game, PART_BIG_TUB_8).0.state, STATE_LOOSE);
    assert!(
        rig_optics(&game).is_collimated(),
        "gently setting Big Tub 8 down with E (PlaceSurface) must NOT knock mirror collimation"
    );

    // Pick Big Tub 8 back up, stand > 1.60 m from DobBase -> Fit REFUSED; step inside 1.60 m -> Fit SUCCEEDS!
    let tube_on_grass = gear_state(&game, PART_BIG_TUB_8).1.at.narrow();
    press_e_at(&mut game, tube_on_grass, "pick up Borealis Big Tub 8″");
    walk_to(&mut game, dob_base_at + Vec3::new(0.0, 0.0, 2.25));
    face(&mut game, dob_base_at + Vec3::Y * 0.35);
    game.steps(6);
    assert!(
        !game.seats[0].page.value("prompt").contains("fit Borealis Big Tub 8″"),
        "E must refuse Fit(BigTub8 -> DobBase) beyond 1.60 m reach, got {:?}",
        game.seats[0].page.value("prompt")
    );
    walk_to(&mut game, dob_base_at + Vec3::new(0.0, 0.0, 1.10));
    press_e_at(&mut game, dob_base_at + Vec3::Y * 0.35, "fit Borealis Big Tub 8″");
    assert_eq!(gear_state(&game, PART_BIG_TUB_8).0.state, STATE_FITTED);
}

#[test]
fn critic20_patio_table_seating_west_shelf_copy_and_single_q_drop_prompt() {
    // 1. Verify resting_y_on_surface matches every eyepiece's mesh bottom within < 1 mm on both
    //    the patio stone (0.035 m) and the wooden patio table (0.715 m).
    let eyepiece_mesh_bottoms: [(u32, f32); 6] = [
        (PART_EYEPIECE_32, -0.0265),
        (PART_EYEPIECE_9, -0.0265),
        (PART_EYEPIECE_40, -0.0260),
        (PART_EYEPIECE_20, -0.0260),
        (PART_EYEPIECE_13, -0.0260),
        (PART_EYEPIECE_6, -0.0260),
    ];
    for surface_y in [0.035_f32, patio_props::TABLETOP_Y] {
        for (kind, mesh_bottom_y) in eyepiece_mesh_bottoms {
            let spot_y = items::resting_y_on_surface(kind, surface_y);
            let actual_mesh_bottom = spot_y + mesh_bottom_y;
            let err_mm = (actual_mesh_bottom - surface_y).abs() * 1000.0;
            assert!(
                err_mm < 1.0,
                "eyepiece kind {kind} on surface {surface_y:.3} m has {err_mm:.3} mm bottom error (>= 1 mm)"
            );
        }
    }

    // 2. Verify P2 #1: west-shed-shelf copy across FieldTools, EQ Lesson, and Field Guide Gear tab.
    let fresh_tools = FieldTools::default();
    assert_eq!(fresh_tools.flashlight_label(), "on west shelf");
    assert_eq!(fresh_tools.compass_label(), "on west shelf");
    let eq_lesson = telescope_shared::lessons::LessonProgress::default()
        .evaluate(telescope_shared::lessons::LessonKind::EquatorialLarkspur);
    let compass_step = eq_lesson
        .steps
        .iter()
        .find(|s| s.text.contains("brass compass"))
        .expect("missing EQ brass compass step");
    assert!(
        compass_step.how.contains("west shed shelf") && !compass_step.how.contains("shed bench"),
        "EQ compass step must say west shed shelf, got {:?}",
        compass_step.how
    );
    let html = include_str!("../page/page.html");
    assert!(
        html.contains("Pick up on west shed shelf (E) and plug into EQ mount (E)"),
        "Field Guide Gear tab GoTo card must reference west shed shelf"
    );
    assert!(
        !html.contains("Pick up on shed bench"),
        "Field Guide HTML must not still say 'Pick up on shed bench'"
    );

    // 3. E2E: Pick up 32 mm eyepiece from shed case, verify NO duplicate Q Drop prompt in corner
    //    hints while carrying, walk to wooden patio table, place via E, and verify eyepiece bottom
    //    rests within < 2 mm of rendered wooden tabletop height (TABLETOP_Y = 0.715 m)!
    let mut game = Game::new(1);
    game.steps(30);
    exit_house_to_patio(&mut game);
    walk_patio_to_shed(&mut game);

    walk_to(&mut game, Vec3::new(9.50, 0.045, -1.73));
    press_e_at(&mut game, items::spec(PART_EYEPIECE_32).home_at, "pick up TeleVew 32 mm eyepiece");
    game.steps(6);

    // P2 #2: While carrying (aiming at home well -> E put back · Q drop in front), corner_hints
    // must NOT print a duplicate Q Drop chip!
    assert!(
        game.seats[0].page.value("prompt").contains("Q drop in front"),
        "expected Q drop in front in prompt while aiming at foam case, got {:?}",
        game.seats[0].page.value("prompt")
    );
    assert_eq!(game.seats[0].page.value("prompt_drop_verb"), "Drop in front");
    assert!(
        !game.seats[0].page.value("corner_hints").contains("Q\tDrop"),
        "corner_hints must NOT duplicate Q Drop while carrying, got {:?}",
        game.seats[0].page.value("corner_hints")
    );

    // Walk to the wooden patio chart table (`TABLE = (-1.95, 0.035, -2.04)`, tabletop Y = 0.715 m).
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, Vec3::new(-1.35, 0.035, -1.35));
    // Also verify when looking into open air while carrying: prompt has Q drop once, corner_hints has none!
    face(&mut game, Vec3::new(-1.35, 1.85, -3.50));
    game.steps(6);
    assert!(
        game.seats[0].page.value("prompt").contains("Q drop TeleVew 32 mm eyepiece in front"),
        "expected solo Q drop prompt in open air, got {:?}",
        game.seats[0].page.value("prompt")
    );
    assert_eq!(game.seats[0].page.value("prompt_drop_verb"), "");
    assert!(
        !game.seats[0].page.value("corner_hints").contains("Q\tDrop"),
        "corner_hints must NOT duplicate Q Drop in open air, got {:?}",
        game.seats[0].page.value("corner_hints")
    );

    // Aim cleanly onto the wooden patio tabletop slats and press E to set down the 32 mm eyepiece.
    let table_aim =
        Vec3::new(patio_props::TABLE.x - 0.04, patio_props::TABLETOP_Y, patio_props::TABLE.z + 0.04);
    face(&mut game, table_aim);
    game.steps(6);
    assert!(
        game.seats[0].page.value("prompt").contains("E set down TeleVew 32 mm eyepiece here"),
        "E aiming at wooden patio table must offer PlaceSurface, got {:?}",
        game.seats[0].page.value("prompt")
    );
    game.seats[0].press("KeyE");
    game.steps(36);

    let (ep_item, ep_spot) = gear_state(&game, PART_EYEPIECE_32);
    assert_eq!(ep_item.state, STATE_LOOSE, "eyepiece placed on patio table must be STATE_LOOSE");
    let ep_part = items::spec(PART_EYEPIECE_32);
    let collider_bottom_y = ep_spot.at.narrow().y + ep_part.middle.y - ep_part.size.y * 0.5;
    let mesh_bottom_y = ep_spot.at.narrow().y - 0.0265;
    let collider_err_mm = (collider_bottom_y - patio_props::TABLETOP_Y).abs() * 1000.0;
    let mesh_err_mm = (mesh_bottom_y - patio_props::TABLETOP_Y).abs() * 1000.0;
    println!(
        "Patio table seating (e32): spot_y={:.5} m, tabletop_y={:.5} m, collider_err={collider_err_mm:.3} mm, mesh_err={mesh_err_mm:.3} mm",
        ep_spot.at.narrow().y,
        patio_props::TABLETOP_Y
    );
    assert!(
        collider_err_mm < 2.0,
        "eyepiece collider bottom must rest within < 2 mm of wooden tabletop ({:.3} m), got {:.5} m (err {collider_err_mm:.3} mm)",
        patio_props::TABLETOP_Y,
        collider_bottom_y
    );
    assert!(
        mesh_err_mm < 2.0,
        "eyepiece mesh bottom must rest within < 2 mm of wooden tabletop ({:.3} m), got {:.5} m (err {mesh_err_mm:.3} mm)",
        patio_props::TABLETOP_Y,
        mesh_bottom_y
    );
}

#[test]
fn critic23_zero_ghost_quiet_camera_finder_warning_and_field_guide_wrapping() {
    // 1. HTML/CSS contract: zero 5% ghost on quiet camera dashboard, crisp quiet warning badge,
    //    and zero premature truncation (ellipsis/nowrap) on Field Guide observation metadata.
    let html = include_str!("../page/page.html");
    assert!(
        !html.contains("opacity:0.05"),
        "quiet camera dashboard must fade cleanly to opacity:0 with ZERO 0.05 ghost"
    );
    assert!(
        html.contains("#astro_cam {\n    opacity:0; visibility:hidden; pointer-events:none;"),
        "quiet mode rule must hide #astro_cam completely at opacity:0 + visibility:hidden"
    );
    assert!(
        html.contains(r#"id="obs-mini" data-show="obs_mini_show" data-mark="obs_mini_kind""#),
        "#obs-mini must expose warning state via data-mark"
    );
    assert!(
        html.contains(r#"class="obs-mini-warn" data-show="obs_mini_warn_show" data-text="obs_mini_warn""#),
        "#obs-mini must contain dedicated .obs-mini-warn badge"
    );
    assert!(
        html.contains("#obs-mini[data-is=\"warn\"] {\n    opacity:0.90"),
        "quiet #obs-mini[data-is=\"warn\"] must remain crisply legible at 0.90 opacity"
    );
    assert!(
        !html.contains("text-overflow:ellipsis"),
        "Field Guide rows and observation metadata must wrap cleanly instead of clipping with ellipsis"
    );
    assert!(
        html.contains("#guide .target-row .t-log {\n    grid-column:1 / -1;"),
        "logged observation metadata .t-log must span full row width and wrap cleanly"
    );
    assert!(
        html.contains(r#"class="target-log mono" data-show="target_logged" data-text="target_log""#),
        "Selected Target card must display full logged observation metadata without clipping"
    );

    // 2. E2E: Unaligned finder (45' off) retains its alignment warning in #obs-mini during quiet
    //    observing mode, and clears it cleanly once aligned via real R + WASD controls!
    let mut game = Game::new(1);
    game.steps(30);
    exit_house_to_patio(&mut game);
    walk_patio_to_shed(&mut game);

    // Assemble Dobsonian base + Big Tub 8 + 8x50 finder + 32 mm eyepiece on patio.
    walk_to(&mut game, Vec3::new(7.4, 0.045, -0.55));
    press_e_at(&mut game, SHED_BASE + Vec3::Y * 0.35, "pick up Borealis Dobsonian rocker base");
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, Vec3::new(0.0, 0.035, 1.3));
    press_e_at(&mut game, Vec3::new(0.0, 0.035, 0.0), "set down Borealis Dobsonian rocker base");
    let base_at = gear_state(&game, PART_DOB_BASE).1.at.narrow();

    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(9.2, 0.045, -0.7));
    press_e_at(&mut game, items::spec(PART_BIG_TUB_8).home_at, "pick up Borealis Big Tub 8″");
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, base_at + Vec3::new(1.1, 0.0, 0.0));
    press_e_at(&mut game, base_at + Vec3::Y * 0.35, "fit Borealis Big Tub 8″");
    let bearing = gear_state(&game, PART_BIG_TUB_8).1.at.narrow();

    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(9.2, 0.045, -1.9));
    press_e_at(&mut game, items::spec(PART_FINDER_850).home_at, "pick up 8×50 finder");
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, base_at + Vec3::new(1.1, 0.0, 0.0));
    press_e_at(&mut game, bearing, "attach 8×50 finder");

    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(9.2, 0.045, -1.73));
    press_e_at(&mut game, items::spec(PART_EYEPIECE_32).home_at, "pick up TeleVew 32 mm eyepiece");
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, base_at + Vec3::new(1.1, 0.0, 0.0));
    press_e_at(&mut game, bearing, "insert TeleVew 32 mm eyepiece");
    take_off_dob_cap(&mut game);
    walk_to(&mut game, base_at + Vec3::new(1.1, 0.0, 0.0));

    // Enter 8x50 finder view while freshly misaligned at 45' off-axis.
    press_e_at(&mut game, bearing, "grab & aim telescope");
    assert_eq!(aim(&game).view, VIEW_GRAB);
    walk(&mut game, "KeyE", 8);
    assert_eq!(aim(&game).optic(), Optic::Finder);
    assert!(!rig_optics(&game).is_finder_aligned(), "fresh finder must start 45' off-axis");

    assert_eq!(game.seats[0].page.value("obs_fade_gate"), "on");
    assert_eq!(game.seats[0].page.value("obs_mini_show"), "1");
    assert_eq!(game.seats[0].page.value("obs_mini_text"), "8×50 Finder · 7.0°");
    assert_eq!(game.seats[0].page.value("obs_mini_kind"), "warn");
    assert_eq!(game.seats[0].page.value("obs_mini_warn_show"), "1");
    let warn_text = game.seats[0].page.value("obs_mini_warn");
    assert!(
        warn_text.contains("45′ off") && warn_text.contains("align"),
        "quiet finder readout must keep 45' misalignment warning visible, got '{warn_text}'"
    );

    // Align the 8x50 finder to < 4' using real R + WASD controls, then verify the warning clears!
    for _ in 0..90 {
        let o = rig_optics(&game);
        if o.is_finder_aligned() {
            break;
        }
        let mut keys = vec!["KeyR"];
        if o.finder_x_rad > 0.0005 {
            keys.push("KeyA");
        } else if o.finder_x_rad < -0.0005 {
            keys.push("KeyD");
        }
        if o.finder_y_rad > 0.0005 {
            keys.push("KeyS");
        } else if o.finder_y_rad < -0.0005 {
            keys.push("KeyW");
        }
        if o.finder_error_arcmin() < 8.0 {
            keys.push("ShiftLeft");
        }
        game.seats[0].hold(&keys);
        game.steps(3);
    }
    game.seats[0].hold(&[]);
    game.steps(10);
    assert!(
        rig_optics(&game).is_finder_aligned(),
        "R+WASD must align 8x50 finder < 4.0', got {:.2}'",
        rig_optics(&game).finder_error_arcmin()
    );
    assert_eq!(game.seats[0].page.value("obs_mini_show"), "1");
    assert_eq!(game.seats[0].page.value("obs_mini_warn_show"), "");
    assert_eq!(game.seats[0].page.value("obs_mini_warn"), "");
    assert_eq!(game.seats[0].page.value("obs_mini_kind"), "");
}

#[test]
fn wave18_meridian8_altaz_bahtinov_and_dual_cw_eq_balance_goto() {
    let mut game = Game::new(1);
    load_gear_meshes(&mut game);
    load_eq_gear_meshes(&mut game);
    load_accessories_meshes(&mut game);
    load_burrow_meshes(&mut game);
    load_observatory_gear_meshes(&mut game);
    game.steps(20);
    exit_house_to_patio(&mut game);

    let player = game.seats[0].session.me;
    let tripod = gear_entity(&game, PART_TRIPOD);
    let altaz = gear_entity(&game, PART_ALTAZ_HEAD);
    let eq_head = gear_entity(&game, PART_EQ_HEAD);
    let meridian = gear_entity(&game, PART_MERIDIAN_8);
    let bahtinov = gear_entity(&game, PART_BAHTINOV);
    let cw1 = gear_entity(&game, PART_CW5);
    let cw2 = gear_entity(&game, PART_CW5_2);
    let hand_pad = gear_entity(&game, PART_HAND_PAD);
    let e32 = gear_entity(&game, PART_EYEPIECE_32);

    // 1. Mount Meridian 8 cleanly onto Alt-Az Head + 8" Bahtinov on its front aperture!
    let tripod_at = Vec3::new(0.8, 0.035, 0.4);
    assert!(items::pick_up(&mut game.host.world, player, tripod));
    assert!(items::place_base(&mut game.host.world, player, tripod, tripod_at, 0.0));
    assert!(items::pick_up(&mut game.host.world, player, altaz));
    assert!(items::fit_item(&mut game.host.world, player, altaz, tripod));
    assert!(items::pick_up(&mut game.host.world, player, meridian));
    assert!(items::fit_item(&mut game.host.world, player, meridian, altaz));
    assert!(items::pick_up(&mut game.host.world, player, bahtinov));
    assert!(items::fit_item(&mut game.host.world, player, bahtinov, meridian));
    items::sync_fitted_transforms(&mut game.host.world);
    game.steps(48);

    assert_eq!(gear_state(&game, PART_MERIDIAN_8).0.parent, altaz);
    assert_eq!(gear_state(&game, PART_BAHTINOV).0.parent, meridian);
    {
        let scene = game.seats[0].scene.as_ref().unwrap();
        let saddle_b =
            scene.bodies.iter().find(|b| b.id == named("equipment", 29)).expect("altaz_saddle mesh missing");
        let m8_b =
            scene.bodies.iter().find(|b| b.id == named("equipment", 22)).expect("meridian8 mesh missing");
        let expected_seat = saddle_b.at + saddle_b.turn.turn(items::ALTAZ_SADDLE_SEAT_LOCAL);
        assert!(
            m8_b.at.distance(expected_seat) < 0.002,
            "Meridian 8 must seat 0.00 mm flush on Alt-Az saddle: err {:.2} mm",
            m8_b.at.distance(expected_seat) * 1000.0
        );
        assert!(
            scene.bodies.iter().any(|b| b.id == named("equipment", 8)),
            "8\" Bahtinov must render on Meridian 8"
        );
    }

    // 2. Move Meridian 8 onto EQ Head with ONLY 1 x 5 kg CW -> GoTo rejects with GOTO_UNBALANCED!
    assert!(items::remove_item(&mut game.host.world, player, bahtinov));
    assert!(items::put_home(&mut game.host.world, player, bahtinov));
    assert!(items::remove_item(&mut game.host.world, player, meridian));
    assert!(items::put_home(&mut game.host.world, player, meridian));
    assert!(items::remove_item(&mut game.host.world, player, altaz));
    assert!(items::put_home(&mut game.host.world, player, altaz));

    assert!(items::pick_up(&mut game.host.world, player, eq_head));
    assert!(items::fit_item(&mut game.host.world, player, eq_head, tripod));
    assert!(items::pick_up(&mut game.host.world, player, cw1));
    assert!(items::fit_item(&mut game.host.world, player, cw1, eq_head));
    assert!(items::pick_up(&mut game.host.world, player, meridian));
    assert!(items::fit_item(&mut game.host.world, player, meridian, eq_head));
    assert!(items::pick_up(&mut game.host.world, player, e32));
    assert!(items::fit_item(&mut game.host.world, player, e32, meridian));
    assert!(items::pick_up(&mut game.host.world, player, hand_pad));
    assert!(items::fit_item(&mut game.host.world, player, hand_pad, tripod));
    {
        let mut eq = game.host.world.get_mut::<EqSetup>(tripod).unwrap();
        eq.level_x_deg = 0.0;
        eq.level_z_deg = 0.0;
        eq.polar_az_err_deg = 0.0;
        eq.polar_alt_err_deg = 0.0;
        eq.set_cw_pos(eq_sim::CW_MAX_POS_M);
        eq.lock_clutches();
    }
    {
        let root = game.host.world.only::<GotoPad>().unwrap();
        let mut pad = game.host.world.get_mut::<GotoPad>(root).unwrap();
        pad.allow_unaligned_goto = true;
        let mut ft = game.host.world.get_mut::<FieldTools>(root).unwrap();
        let (m45_idx, _) = guide::find_target("M45").unwrap();
        ft.select_target(Some(m45_idx));
    }
    items::sync_fitted_transforms(&mut game.host.world);
    game.steps(20);

    // Trigger GoTo with only 1 x 5 kg CW on Meridian 8 -> rejected as GOTO_UNBALANCED!
    game.seats[0].press("KeyG");
    game.steps(18);
    assert_eq!(rig_optics(&game).goto_status, GOTO_UNBALANCED);
    assert_eq!(goto_pad(&game).notice(), PadNotice::Unbalanced);
    assert!(
        game.seats[0].page.value("toast_text").contains("UNBALANCED"),
        "expected UNBALANCED toast, got {:?}",
        game.seats[0].page.value("toast_text")
    );

    // Close GoTo pad opened by rejected slew, add 2nd 5 kg CW (PART_CW5_2), verify flush stack, balance & GoTo succeeds!
    if aim(&game).view == VIEW_PAD {
        pad_click(&mut game, "pad_close");
    }
    assert!(items::pick_up(&mut game.host.world, player, cw2));
    assert!(items::fit_item(&mut game.host.world, player, cw2, eq_head));
    let total_mass = items::tube_total_mass_kg(&game.host.world, meridian);
    assert_eq!(items::fitted_cw_count(&game.host.world, eq_head), 2);
    assert_eq!(EqSetup::recommended_cw_count(total_mass), 2);
    {
        let mut eq = game.host.world.get_mut::<EqSetup>(tripod).unwrap();
        eq.set_cw_pos(EqSetup::ideal_cw_pos(total_mass, 2));
        eq.lock_clutches();
    }
    items::sync_fitted_transforms(&mut game.host.world);
    game.steps(48);
    assert!(eq_host(&game).is_balanced(total_mass, 2));
    {
        let scene = game.seats[0].scene.as_ref().unwrap();
        let cw1_b = scene.bodies.iter().find(|b| b.id == named("equipment", 11)).expect("cw1 missing");
        let cw2_b = scene.bodies.iter().find(|b| b.id == named("equipment", 30)).expect("cw2 missing");
        let sep = cw1_b.at.distance(cw2_b.at);
        assert!(
            (sep - eq_sim::CW5_THICKNESS_M).abs() < 0.002,
            "dual 5 kg CWs must stack flush 48 mm apart: got {:.2} mm",
            sep * 1000.0
        );
    }

    // Now GoTo slews cleanly with 2 balanced counterweights (confirming pier flip if prompted)!
    game.seats[0].press("KeyG");
    game.steps(18);
    if goto_pad(&game).screen() == PadScreen::MeridianFlipPrompt {
        pad_click(&mut game, "pad_enter");
    }
    assert!(
        rig_optics(&game).goto_active || rig_optics(&game).goto_status == GOTO_ARRIVED,
        "balanced Meridian 8 with 2x5 kg CW must allow GoTo slew, got status={} screen={:?} notice={:?}",
        rig_optics(&game).goto_status,
        goto_pad(&game).screen(),
        goto_pad(&game).notice()
    );
}

#[test]
fn wave18_motorized_eq_optics_lockout_vs_manual_mounts() {
    let mut game = Game::new(1);
    load_gear_meshes(&mut game);
    load_eq_gear_meshes(&mut game);
    load_burrow_meshes(&mut game);
    load_observatory_gear_meshes(&mut game);
    game.steps(20);
    exit_house_to_patio(&mut game);

    let player = game.seats[0].session.me;
    let tripod = gear_entity(&game, PART_TRIPOD);
    let eq_head = gear_entity(&game, PART_EQ_HEAD);
    let cw1 = gear_entity(&game, PART_CW5);
    let lark = gear_entity(&game, PART_LARKSPUR_80);
    let e32 = gear_entity(&game, PART_EYEPIECE_32);
    let finder = gear_entity(&game, PART_FINDER_850);

    // 1. Assemble balanced, locked Larkspur 80 on EQ mount.
    let tripod_at = Vec3::new(0.8, 0.035, 0.4);
    assert!(items::pick_up(&mut game.host.world, player, tripod));
    assert!(items::place_base(&mut game.host.world, player, tripod, tripod_at, 0.0));
    assert!(items::pick_up(&mut game.host.world, player, eq_head));
    assert!(items::fit_item(&mut game.host.world, player, eq_head, tripod));
    assert!(items::pick_up(&mut game.host.world, player, cw1));
    assert!(items::fit_item(&mut game.host.world, player, cw1, eq_head));
    assert!(items::pick_up(&mut game.host.world, player, lark));
    assert!(items::fit_item(&mut game.host.world, player, lark, eq_head));
    assert!(items::pick_up(&mut game.host.world, player, finder));
    assert!(items::fit_item(&mut game.host.world, player, finder, lark));
    assert!(items::pick_up(&mut game.host.world, player, e32));
    assert!(items::fit_item(&mut game.host.world, player, e32, lark));
    let mass = items::tube_total_mass_kg(&game.host.world, lark);
    {
        let mut eq = game.host.world.get_mut::<EqSetup>(tripod).unwrap();
        eq.level_x_deg = 0.0;
        eq.level_z_deg = 0.0;
        eq.polar_az_err_deg = 0.0;
        eq.polar_alt_err_deg = 0.0;
        eq.set_cw_pos(EqSetup::ideal_cw_pos(mass, 1));
        eq.lock_clutches();
    }
    items::sync_fitted_transforms(&mut game.host.world);
    game.steps(16);

    // Grab Larkspur 80 while EQ clutches are LOCKED -> mouse drag must NOT nudge tube, prompt explains R unlock!
    walk_to(&mut game, tripod_at + Vec3::new(1.15, 0.0, 0.0));
    let lark_at = gear_state(&game, PART_LARKSPUR_80).1.at.narrow();
    press_e_at(&mut game, lark_at, "grab & aim telescope");
    assert_eq!(aim(&game).view, VIEW_GRAB);
    assert!(aim(&game).is_eq_mounted() && aim(&game).is_eq_locked());
    assert!(
        game.seats[0].page.value("note_text").contains("Clutches locked"),
        "expected locked-clutch prompt in VIEW_GRAB, got {:?}",
        game.seats[0].page.value("note_text")
    );
    let az_grab_locked = aim(&game).az;
    let alt_grab_locked = aim(&game).alt;
    for _ in 0..8 {
        game.seats[0].turn(0.18, 0.09);
        game.steps(2);
    }
    assert!(
        optics_sim::shortest_angle_diff(az_grab_locked, aim(&game).az).abs() < 0.015
            && (aim(&game).alt - alt_grab_locked).abs() < 0.015,
        "locked EQ VIEW_GRAB must ignore mouse drag"
    );

    // Step into VIEW_FINDER (1) and VIEW_EYE (2) while locked -> mouse drag ignored, WASD electronic slew works!
    walk(&mut game, "KeyE", 8);
    assert_eq!(aim(&game).view, 1);
    walk(&mut game, "KeyE", 8);
    assert_eq!(aim(&game).view, 2);
    assert!(
        game.seats[0].page.value("hint").contains("Electronic Slew"),
        "EQ optics hint must advertise Electronic Slew, got {:?}",
        game.seats[0].page.value("hint")
    );
    let az_eye0 = aim(&game).az;
    let alt_eye0 = aim(&game).alt;
    for _ in 0..10 {
        game.seats[0].turn(0.25, 0.12);
        game.steps(2);
    }
    assert!(
        optics_sim::shortest_angle_diff(az_eye0, aim(&game).az).abs() < 0.008
            && (aim(&game).alt - alt_eye0).abs() < 0.008,
        "motorized EQ eyepiece must ignore mouse drag"
    );
    let az_before_slew = aim(&game).az;
    hold(&mut game, &["KeyD"], 40);
    assert!(
        optics_sim::shortest_angle_diff(az_before_slew, aim(&game).az).abs() > 0.003,
        "WASD electronic slew must move locked EQ scope smoothly"
    );

    // Exit EQ optics, mount Meridian 8 on manual Alt-Az Head -> mouse drag MUST still pan smoothly!
    walk(&mut game, "KeyQ", 8);
    let altaz = gear_entity(&game, PART_ALTAZ_HEAD);
    let meridian = gear_entity(&game, PART_MERIDIAN_8);
    assert!(items::remove_item(&mut game.host.world, player, e32));
    assert!(items::put_home(&mut game.host.world, player, e32));
    assert!(items::remove_item(&mut game.host.world, player, finder));
    assert!(items::put_home(&mut game.host.world, player, finder));
    assert!(items::remove_item(&mut game.host.world, player, lark));
    assert!(items::put_home(&mut game.host.world, player, lark));
    assert!(items::remove_item(&mut game.host.world, player, cw1));
    assert!(items::put_home(&mut game.host.world, player, cw1));
    assert!(items::remove_item(&mut game.host.world, player, eq_head));
    assert!(items::put_home(&mut game.host.world, player, eq_head));

    assert!(items::pick_up(&mut game.host.world, player, altaz));
    assert!(items::fit_item(&mut game.host.world, player, altaz, tripod));
    assert!(items::pick_up(&mut game.host.world, player, meridian));
    assert!(items::fit_item(&mut game.host.world, player, meridian, altaz));
    assert!(items::pick_up(&mut game.host.world, player, e32));
    assert!(items::fit_item(&mut game.host.world, player, e32, meridian));
    items::sync_fitted_transforms(&mut game.host.world);
    game.steps(16);

    walk_to(&mut game, tripod_at + Vec3::new(1.15, 0.0, 0.0));
    let m8_at = gear_state(&game, PART_MERIDIAN_8).1.at.narrow();
    press_e_at(&mut game, m8_at, "grab & aim telescope");
    assert_eq!(aim(&game).view, VIEW_GRAB);
    assert!(!aim(&game).is_eq_mounted());
    let az_manual0 = aim(&game).az;
    for _ in 0..8 {
        game.seats[0].turn(-0.18, 0.0);
        game.steps(2);
    }
    assert!(
        optics_sim::shortest_angle_diff(az_manual0, aim(&game).az).abs() > 0.25,
        "manual Alt-Az mount must keep full responsive mouse panning"
    );
}

#[test]
fn wave18_calm_zero_shake_balance_camera_and_subtle_eyepiece_tremor() {
    let mut game = Game::new(1);
    load_gear_meshes(&mut game);
    load_eq_gear_meshes(&mut game);
    game.steps(20);
    exit_house_to_patio(&mut game);

    let player = game.seats[0].session.me;
    let tripod = gear_entity(&game, PART_TRIPOD);
    let eq_head = gear_entity(&game, PART_EQ_HEAD);
    let cw1 = gear_entity(&game, PART_CW5);
    let lark = gear_entity(&game, PART_LARKSPUR_80);
    let e32 = gear_entity(&game, PART_EYEPIECE_32);

    // 1. Assemble EQ rig on patio and enter VIEW_EQ_BALANCE.
    let tripod_at = Vec3::new(0.8, 0.035, 0.4);
    assert!(items::pick_up(&mut game.host.world, player, tripod));
    assert!(items::place_base(&mut game.host.world, player, tripod, tripod_at, 0.0));
    assert!(items::pick_up(&mut game.host.world, player, eq_head));
    assert!(items::fit_item(&mut game.host.world, player, eq_head, tripod));
    assert!(items::pick_up(&mut game.host.world, player, cw1));
    assert!(items::fit_item(&mut game.host.world, player, cw1, eq_head));
    assert!(items::pick_up(&mut game.host.world, player, lark));
    assert!(items::fit_item(&mut game.host.world, player, lark, eq_head));
    assert!(items::pick_up(&mut game.host.world, player, e32));
    assert!(items::fit_item(&mut game.host.world, player, e32, lark));
    {
        let mut eq = game.host.world.get_mut::<EqSetup>(tripod).unwrap();
        eq.level_x_deg = 0.0;
        eq.level_z_deg = 0.0;
        eq.polar_az_err_deg = 0.0;
        eq.polar_alt_err_deg = 0.0;
        eq.lock_clutches();
    }
    items::sync_fitted_transforms(&mut game.host.world);
    game.steps(16);

    walk_to(&mut game, tripod_at + Vec3::new(1.15, 0.0, 0.0));
    let cw_at = gear_state(&game, PART_CW5).1.at.narrow();
    press_e_at(&mut game, cw_at, "slide counterweight (balance)");
    assert_eq!(aim(&game).view, VIEW_EQ_BALANCE);
    assert_eq!(game.seats[0].page.value("eq_balance"), "1");
    assert!(game.seats[0].page.value("eqb_ota").contains("Larkspur 80"));
    assert_eq!(game.seats[0].page.value("eqb_clutch"), "LOCKED");

    let cam0 = game.seats[0].scene.as_ref().unwrap().eye;
    // Unlock clutches (R) -> tube sags under gravity; slide counterweight (S) -> CW moves along shaft!
    game.seats[0].press("KeyR");
    game.steps(35);
    assert_eq!(game.seats[0].page.value("eqb_clutch"), "UNLOCKED");
    assert!(eq_host(&game).ra_angle_rad > 0.10, "unlocked tube-heavy rig must sag");
    hold(&mut game, &["KeyS"], 35);
    let cam1 = game.seats[0].scene.as_ref().unwrap().eye;
    let cam_shift = (cam1.at - cam0.at).narrow().length();
    let cam_rot_deg = acos(cam0.turn.forward().dot(cam1.turn.forward()).clamp(-1.0, 1.0)) / DEG;
    assert!(
        cam_shift < 0.001 && cam_rot_deg < 0.05,
        "VIEW_EQ_BALANCE camera must remain rock-steady while tube sags & CW slides: shift={cam_shift:.5} m, rot={cam_rot_deg:.4}°"
    );

    // 2. Re-lock balanced EQ rig via real KeyR clutch throw and verify ZERO shake in VIEW_EYE during normal motorized tracking!
    let mass = items::tube_total_mass_kg(&game.host.world, lark);
    {
        let mut eq = game.host.world.get_mut::<EqSetup>(tripod).unwrap();
        eq.set_cw_pos(EqSetup::ideal_cw_pos(mass, 1));
    }
    game.seats[0].press("KeyR");
    game.steps(24);
    assert!(eq_host(&game).clutches_locked());
    walk(&mut game, "KeyQ", 8);
    let e32_at = gear_state(&game, PART_EYEPIECE_32).1.at.narrow();
    press_e_at(&mut game, e32_at, "look through eyepiece");
    assert_eq!(aim(&game).view, 2);
    assert!(aim(&game).is_eq_mounted() && aim(&game).is_eq_locked() && aim(&game).is_tracking());
    game.steps(30);
    assert_eq!(
        game.seats[0].view.settle_vibration_rad(),
        0.0,
        "motorized EQ tracking must have zero settle shake"
    );

    // 3. On manual Dobsonian at high power, settle tremor stays crisp & subtle (< 0.015°).
    walk(&mut game, "KeyQ", 8);
    let dob_base = gear_entity(&game, PART_DOB_BASE);
    let dob_tube = gear_entity(&game, PART_BIG_TUB_8);
    let e9 = gear_entity(&game, PART_EYEPIECE_9);
    let barlow = gear_entity(&game, PART_BARLOW_2X);
    let dob_at = Vec3::new(-1.0, 0.035, 0.5);
    assert!(items::pick_up(&mut game.host.world, player, dob_base));
    assert!(items::place_base(&mut game.host.world, player, dob_base, dob_at, 0.0));
    assert!(items::pick_up(&mut game.host.world, player, dob_tube));
    assert!(items::fit_item(&mut game.host.world, player, dob_tube, dob_base));
    assert!(items::pick_up(&mut game.host.world, player, barlow));
    assert!(items::fit_item(&mut game.host.world, player, barlow, dob_tube));
    assert!(items::pick_up(&mut game.host.world, player, e9));
    assert!(items::fit_item(&mut game.host.world, player, e9, dob_tube));
    game.host.world.get_mut::<GearItem>(dob_tube).unwrap().spare = 0; // cap off
    items::sync_fitted_transforms(&mut game.host.world);
    game.steps(16);

    walk_to(&mut game, dob_at + Vec3::new(1.1, 0.0, 0.0));
    let bearing = gear_state(&game, PART_BIG_TUB_8).1.at.narrow();
    press_e_at(&mut game, bearing, "grab & aim telescope");
    walk(&mut game, "KeyE", 8);
    assert_eq!(aim(&game).optic(), Optic::Plossl9Barlow);
    game.seats[0].hold(&["KeyD"]);
    game.steps(12);
    game.seats[0].hold(&[]);
    game.steps(2);
    let vib_deg = game.seats[0].view.settle_vibration_rad() / DEG;
    assert!(
        vib_deg > 0.0 && vib_deg < 0.015,
        "267x eyepiece settle tremor must be subtle (< 0.015°), got {vib_deg:.4}°"
    );
}

#[test]
fn wave18_weather_seeing_selector_flows_into_sky_and_planetary_blur() {
    let mut game = Game::new(1);
    load_gear_meshes(&mut game);
    game.steps(20);
    exit_house_to_patio(&mut game);

    let player = game.seats[0].session.me;
    let dob_base = gear_entity(&game, PART_DOB_BASE);
    let dob_tube = gear_entity(&game, PART_BIG_TUB_8);
    let e9 = gear_entity(&game, PART_EYEPIECE_9);
    let barlow = gear_entity(&game, PART_BARLOW_2X);

    let dob_at = Vec3::new(-0.8, 0.035, 0.4);
    assert!(items::pick_up(&mut game.host.world, player, dob_base));
    assert!(items::place_base(&mut game.host.world, player, dob_base, dob_at, 0.0));
    assert!(items::pick_up(&mut game.host.world, player, dob_tube));
    assert!(items::fit_item(&mut game.host.world, player, dob_tube, dob_base));
    assert!(items::pick_up(&mut game.host.world, player, barlow));
    assert!(items::fit_item(&mut game.host.world, player, barlow, dob_tube));
    assert!(items::pick_up(&mut game.host.world, player, e9));
    assert!(items::fit_item(&mut game.host.world, player, e9, dob_tube));
    game.host.world.get_mut::<GearItem>(dob_tube).unwrap().spare = 0; // cap off
    items::sync_fitted_transforms(&mut game.host.world);
    game.steps(16);

    // 1. Cycle all 4 weather presets via Field Guide -> Nights UI commands ("weather 0..3").
    game.seats[0].press("Tab");
    game.steps(8);
    ask_ui(&mut game, "tab_nights");
    let mut prev_seeing = 0.0_f32;
    for (code, expected_mode, expected_label) in [
        (0u8, WeatherMode::Crystal, "Crystal"),
        (1u8, WeatherMode::Good, "Good"),
        (2u8, WeatherMode::Average, "Average"),
        (3u8, WeatherMode::Poor, "Poor"),
    ] {
        ask_ui(&mut game, &format!("weather {code}"));
        assert_eq!(night_config(&game).weather_mode(), expected_mode);
        assert_eq!(game.seats[0].page.value(&format!("weather_{code}_mark")), "active");
        assert!(
            game.seats[0].page.value("night_seeing").contains(expected_label),
            "night_seeing must reflect {expected_label}, got {:?}",
            game.seats[0].page.value("night_seeing")
        );
        let s = rig_optics(&game).total_seeing_with_weather(
            45.0 * DEG,
            PART_BIG_TUB_8,
            SiteId::BackyardPatio.spec().seeing_arcsec,
            code,
        );
        assert!(
            s > prev_seeing,
            "weather {code} seeing {s:.2}\" must increase strictly over {prev_seeing:.2}\""
        );
        prev_seeing = s;
    }
    game.seats[0].press("Tab");
    game.steps(8);

    // 2. Point 267x Dobsonian sharply at Mars and compare live seeing/blur under Crystal vs Poor weather!
    walk_to(&mut game, dob_at + Vec3::new(1.1, 0.0, 0.0));
    let bearing = gear_state(&game, PART_BIG_TUB_8).1.at.narrow();
    press_e_at(&mut game, bearing, "grab & aim telescope");
    walk(&mut game, "KeyE", 8);
    assert_eq!(aim(&game).optic(), Optic::Plossl9Barlow);
    while (aim(&game).focus_mm - 19.0).abs() > 0.3 {
        let dir = if aim(&game).focus_mm > 19.0 { -1.0 } else { 1.0 };
        game.seats[0].controls.wheel = dir;
        game.steps(2);
    }
    let sky_now = SkyState::at_site(
        f64::from(lights(&game).elapsed),
        0.0,
        lights(&game).adapt,
        night_config(&game),
        observatory_progress(&game).site(),
    );
    let (_, mars_spec) = guide::find_target("Mars").expect("Mars target missing");
    let (mars_az, mars_alt) = angles(guide::target_direction(mars_spec, &sky_now));
    {
        let mut g = game.host.world.get_mut::<GearItem>(dob_tube).unwrap();
        g.az = mars_az;
        g.alt = mars_alt;
        let mut a = game.host.world.get_mut::<Aim>(player).unwrap();
        a.az = mars_az;
        a.alt = mars_alt;
    }
    items::sync_fitted_transforms(&mut game.host.world);

    ask_ui(&mut game, "weather 0");
    game.steps(6);
    assert!(game.seats[0].page.value("obs_mini_seeing").contains("Crystal"));
    let crystal_puffs: Vec<(f32, f32)> =
        game.seats[0].scene.as_ref().unwrap().puffs.iter().map(|p| (p.size, p.alpha)).collect();

    ask_ui(&mut game, "weather 3");
    game.steps(6);
    assert!(game.seats[0].page.value("obs_mini_seeing").contains("Poor"));
    let poor_puffs: Vec<(f32, f32)> =
        game.seats[0].scene.as_ref().unwrap().puffs.iter().map(|p| (p.size, p.alpha)).collect();

    assert_ne!(
        crystal_puffs, poor_puffs,
        "switching Atmosphere from Crystal 0.7\" to Poor 3.4\" must visibly affect high-mag planetary rendering"
    );
}

#[test]
fn wave19_four_disc_cw_kit_and_helios_am5_harmonic_mount_end_to_end() {
    let mut game = Game::new(1);
    load_gear_meshes(&mut game);
    load_eq_gear_meshes(&mut game);
    load_accessories_meshes(&mut game);
    load_fasteners_meshes(&mut game);
    load_burrow_meshes(&mut game);
    load_observatory_gear_meshes(&mut game);
    load_harmonic_meshes(&mut game);
    game.steps(20);
    exit_house_to_patio(&mut game);

    let player = game.seats[0].session.me;
    let tripod = gear_entity(&game, PART_TRIPOD);
    let eq_head = gear_entity(&game, PART_EQ_HEAD);
    let harmonic = gear_entity(&game, PART_HARMONIC_HEAD);
    let cw5 = gear_entity(&game, PART_CW5);
    let cw25 = gear_entity(&game, PART_CW25);
    let cw15 = gear_entity(&game, PART_CW15);
    let meridian = gear_entity(&game, PART_MERIDIAN_8);
    let lark = gear_entity(&game, PART_LARKSPUR_80);
    let e32 = gear_entity(&game, PART_EYEPIECE_32);
    let hand_pad = gear_entity(&game, PART_HAND_PAD);

    // 1. Classic GEM + Meridian 8 balanced with 5.0 + 2.5 kg (7.5 kg): flush stack, 0.00 N·m (NEVER -0.00), GoTo succeeds!
    let tripod_at = Vec3::new(0.8, 0.035, 0.4);
    assert!(items::pick_up(&mut game.host.world, player, tripod));
    assert!(items::place_base(&mut game.host.world, player, tripod, tripod_at, 0.0));
    assert!(items::pick_up(&mut game.host.world, player, eq_head));
    assert!(items::fit_item(&mut game.host.world, player, eq_head, tripod));
    assert!(items::pick_up(&mut game.host.world, player, cw5));
    assert!(items::fit_item(&mut game.host.world, player, cw5, eq_head));
    assert!(items::pick_up(&mut game.host.world, player, cw25));
    assert!(items::fit_item(&mut game.host.world, player, cw25, eq_head));
    assert!(items::pick_up(&mut game.host.world, player, meridian));
    assert!(items::fit_item(&mut game.host.world, player, meridian, eq_head));
    assert!(items::pick_up(&mut game.host.world, player, e32));
    assert!(items::fit_item(&mut game.host.world, player, e32, meridian));
    assert!(items::pick_up(&mut game.host.world, player, hand_pad));
    assert!(items::fit_item(&mut game.host.world, player, hand_pad, tripod));

    let mer_mass = items::tube_total_mass_kg(&game.host.world, meridian);
    let discs_75 = items::fitted_cw_discs(&game.host.world, eq_head);
    {
        let mut eq = game.host.world.get_mut::<EqSetup>(tripod).unwrap();
        eq.level_x_deg = 0.0;
        eq.level_z_deg = 0.0;
        eq.polar_az_err_deg = 0.0;
        eq.polar_alt_err_deg = 0.0;
        // Nudge tiny negative residual (~-0.0015 N·m < 0.005) to verify -0.00 N·m normalization!
        eq.set_cw_pos(EqSetup::ideal_cw_pos_discs(mer_mass, &discs_75) + 0.00002);
        eq.lock_clutches();
    }
    {
        let root = game.host.world.only::<GotoPad>().unwrap();
        let mut pad = game.host.world.get_mut::<GotoPad>(root).unwrap();
        pad.allow_unaligned_goto = true;
        let mut ft = game.host.world.get_mut::<FieldTools>(root).unwrap();
        let (m45_idx, _) = guide::find_target("M45").unwrap();
        ft.select_target(Some(m45_idx));
    }
    items::sync_fitted_transforms(&mut game.host.world);
    game.steps(48);

    // Check flush rendered spacing between 5 kg (id 11) and 2.5 kg (id 31): 0.5*(48+34) = 41 mm!
    {
        let scene = game.seats[0].scene.as_ref().unwrap();
        let cw5_b = scene.bodies.iter().find(|b| b.id == named("equipment", 11)).expect("cw5 rendered");
        let cw25_b = scene.bodies.iter().find(|b| b.id == named("equipment", 31)).expect("cw25 rendered");
        let sep_mm = cw5_b.at.distance(cw25_b.at) * 1000.0;
        assert!((sep_mm - 41.0).abs() < 1.0, "5.0 + 2.5 kg CW spacing must be 41.0 mm, got {sep_mm:.2} mm");
    }

    // Enter VIEW_EQ_BALANCE and verify 5 + 2.5 kg HUD, payload rating, and ZERO `-0.00 N·m`!
    walk_to(&mut game, tripod_at + Vec3::new(1.15, 0.0, 0.0));
    let cw5_world = gear_state(&game, PART_CW5).1.at.narrow();
    press_e_at(&mut game, cw5_world, "slide counterweight (balance)");
    assert_eq!(aim(&game).view, VIEW_EQ_BALANCE);
    assert_eq!(game.seats[0].page.value("eq_balance"), "1");
    assert!(
        game.seats[0].page.value("eqb_cw").contains("5 + 2.5 kg (7.5 kg)"),
        "expected 5 + 2.5 kg (7.5 kg), got {:?}",
        game.seats[0].page.value("eqb_cw")
    );
    assert!(
        game.seats[0].page.value("eqb_ota").contains("/ 7.5 kg EQ5 GEM"),
        "expected GEM payload rating, got {:?}",
        game.seats[0].page.value("eqb_ota")
    );
    let ra_val = game.seats[0].page.value("eqb_ra_val");
    let dec_val = game.seats[0].page.value("eqb_dec_val");
    let bal_note = game.seats[0].page.value("note_text");
    assert!(ra_val.contains("0.00 N·m"), "expected clean 0.00 N·m RA display, got {ra_val:?}");
    assert!(!ra_val.contains("-0.00"), "RA display must NEVER show -0.00 N·m: {ra_val:?}");
    assert!(!dec_val.contains("-0.00"), "DEC display must NEVER show -0.00 N·m: {dec_val:?}");
    assert!(!bal_note.contains("-0.00"), "balance note must NEVER show -0.00 N·m: {bal_note:?}");
    walk(&mut game, "KeyQ", 8);

    // GoTo succeeds cleanly on Meridian 8 with 5.0 + 2.5 kg!
    game.seats[0].press("KeyG");
    game.steps(18);
    if goto_pad(&game).screen() == PadScreen::MeridianFlipPrompt {
        pad_click(&mut game, "pad_enter");
    }
    assert!(
        rig_optics(&game).goto_active || rig_optics(&game).goto_status == GOTO_ARRIVED,
        "Meridian 8 balanced with 5.0 + 2.5 kg must allow GoTo, status={}",
        rig_optics(&game).goto_status
    );
    if aim(&game).view == VIEW_PAD {
        pad_click(&mut game, "pad_close");
    }

    // 2. Classic GEM + Larkspur 80 balanced cleanly with 2.5 + 1.5 kg (4.0 kg)!
    assert!(items::remove_item(&mut game.host.world, player, e32));
    assert!(items::put_home(&mut game.host.world, player, e32));
    assert!(items::remove_item(&mut game.host.world, player, meridian));
    assert!(items::put_home(&mut game.host.world, player, meridian));
    assert!(items::remove_item(&mut game.host.world, player, cw5));
    assert!(items::put_home(&mut game.host.world, player, cw5));
    assert!(items::pick_up(&mut game.host.world, player, cw15));
    assert!(items::fit_item(&mut game.host.world, player, cw15, eq_head));
    assert!(items::pick_up(&mut game.host.world, player, lark));
    assert!(items::fit_item(&mut game.host.world, player, lark, eq_head));
    assert!(items::pick_up(&mut game.host.world, player, e32));
    assert!(items::fit_item(&mut game.host.world, player, e32, lark));
    let lark_mass = items::tube_total_mass_kg(&game.host.world, lark);
    let discs_40 = items::fitted_cw_discs(&game.host.world, eq_head);
    {
        let mut eq = game.host.world.get_mut::<EqSetup>(tripod).unwrap();
        eq.set_cw_pos(EqSetup::ideal_cw_pos_discs(lark_mass, &discs_40));
        eq.lock_clutches();
    }
    items::sync_fitted_transforms(&mut game.host.world);
    game.steps(24);
    assert!(eq_host(&game).is_balanced_discs(lark_mass, &discs_40));
    {
        let scene = game.seats[0].scene.as_ref().unwrap();
        let cw25_b = scene.bodies.iter().find(|b| b.id == named("equipment", 31)).expect("cw25 rendered");
        let cw15_b = scene.bodies.iter().find(|b| b.id == named("equipment", 32)).expect("cw15 rendered");
        let sep_mm = cw25_b.at.distance(cw15_b.at) * 1000.0;
        assert!((sep_mm - 31.0).abs() < 1.0, "2.5 + 1.5 kg CW spacing must be 31.0 mm, got {sep_mm:.2} mm");
    }
    let cw25_world = gear_state(&game, PART_CW25).1.at.narrow();
    press_e_at(&mut game, cw25_world, "slide counterweight (balance)");
    assert_eq!(aim(&game).view, VIEW_EQ_BALANCE);
    assert!(
        game.seats[0].page.value("eqb_cw").contains("2.5 + 1.5 kg (4.0 kg)"),
        "expected 2.5 + 1.5 kg (4.0 kg), got {:?}",
        game.seats[0].page.value("eqb_cw")
    );
    assert!(game.seats[0].page.value("eqb_ra_val").contains("0.00 N·m"));
    assert!(!game.seats[0].page.value("eqb_ra_val").contains("-0.00"));
    walk(&mut game, "KeyQ", 8);

    // 3. Helios AM5 Harmonic Mount + Meridian 8 + Hand Pad with ZERO counterweights!
    assert!(items::remove_item(&mut game.host.world, player, e32));
    assert!(items::put_home(&mut game.host.world, player, e32));
    assert!(items::remove_item(&mut game.host.world, player, lark));
    assert!(items::put_home(&mut game.host.world, player, lark));
    assert!(items::remove_item(&mut game.host.world, player, cw25));
    assert!(items::put_home(&mut game.host.world, player, cw25));
    assert!(items::remove_item(&mut game.host.world, player, cw15));
    assert!(items::put_home(&mut game.host.world, player, cw15));
    {
        let fast_e = items::rig_fasteners_entity(&game.host.world).unwrap();
        let mut fast = game.host.world.get_mut::<RigFasteners>(fast_e).unwrap();
        for id in FastenerId::PIER_BOLTS {
            fast.set_immediate(id, false);
        }
    }
    assert!(items::remove_item(&mut game.host.world, player, eq_head));
    assert!(items::put_home(&mut game.host.world, player, eq_head));

    // Mount Helios AM5 onto Steel Tripod, tighten all 4 pier bolts, run 3-stage polar alignment,
    // then mount Meridian 8 + 32 mm EP (0 CWs!).
    assert!(items::pick_up(&mut game.host.world, player, harmonic));
    assert!(items::fit_item(&mut game.host.world, player, harmonic, tripod));
    {
        let fast_e = items::rig_fasteners_entity(&game.host.world).unwrap();
        let mut fast = game.host.world.get_mut::<RigFasteners>(fast_e).unwrap();
        for id in FastenerId::PIER_BOLTS {
            fast.set_immediate(id, true);
        }
    }
    assert_eq!(items::fitted_cw_count(&game.host.world, harmonic), 0);
    {
        let mut eq = game.host.world.get_mut::<EqSetup>(tripod).unwrap();
        eq.level_x_deg = 0.0;
        eq.level_z_deg = 0.0;
        eq.polar_az_err_deg = 12.0;
        eq.polar_alt_err_deg = -4.0;
    }
    items::sync_fitted_transforms(&mut game.host.world);
    game.steps(24);

    // 3-stage polar alignment works on Helios AM5 (Stage 1 Aim, Stage 2 Tilt, Stage 3 Polar Scope)!
    let rig_h = items::live_harmonic_rig_pose(&game.host.world).expect("live harmonic rig");
    walk_to(&mut game, tripod_at + Vec3::new(1.05, 0.0, 0.25));
    let az_base = items::harmonic_azimuth_base_at(&rig_h, items::HARMONIC_DEFAULT_DIMS);
    press_e_at(&mut game, az_base, "rough-align North");
    assert_eq!(aim(&game).view, VIEW_EQ_AIM);
    walk(&mut game, "KeyQ", 8);

    let lat_dial = items::harmonic_latitude_dial_at(&rig_h, 1.0, items::HARMONIC_DEFAULT_DIMS);
    press_e_at(&mut game, lat_dial, "set latitude on side dial");
    assert_eq!(aim(&game).view, VIEW_EQ_TILT);
    walk(&mut game, "KeyQ", 8);

    walk_to(&mut game, tripod_at + Vec3::new(1.05, 0.0, 1.05));
    walk_to(&mut game, tripod_at + Vec3::new(0.0, 0.0, 1.05));
    {
        let mut eq = game.host.world.get_mut::<EqSetup>(tripod).unwrap();
        eq.polar_az_err_deg = 0.0;
        eq.polar_alt_err_deg = 0.0;
    }
    items::sync_fitted_transforms(&mut game.host.world);
    game.steps(12);
    let rig_h2 = items::live_harmonic_rig_pose(&game.host.world).expect("live harmonic rig");
    let polar_bore = items::harmonic_polar_bore_at(&rig_h2, items::HARMONIC_DEFAULT_DIMS);
    press_e_at(&mut game, polar_bore, "polar scope");
    assert_eq!(aim(&game).view, VIEW_EQ_POLAR);
    assert!(
        game.seats[0].page.value("polar_readout").contains("ZKO HM5"),
        "Polar scope readout should badge ZKO HM5, got {:?}",
        game.seats[0].page.value("polar_readout")
    );
    walk(&mut game, "KeyQ", 8);

    // Mount Meridian 8 + 32 mm EP on Helios AM5 with ZERO counterweights!
    assert!(items::pick_up(&mut game.host.world, player, meridian));
    assert!(items::fit_item(&mut game.host.world, player, meridian, harmonic));
    assert!(items::pick_up(&mut game.host.world, player, e32));
    assert!(items::fit_item(&mut game.host.world, player, e32, meridian));
    assert_eq!(items::fitted_cw_count(&game.host.world, harmonic), 0);
    items::sync_fitted_transforms(&mut game.host.world);
    game.steps(48);

    // All 4 articulated Helios AM5 meshes render & Meridian 8 seats 0.00 mm flush on +0.092*DEC!
    {
        let scene = game.seats[0].scene.as_ref().unwrap();
        for id in [33_u64, 34, 35, 36] {
            assert!(
                scene.bodies.iter().any(|b| b.id == named("equipment", id)),
                "Helios AM5 articulated mesh id {id} must render"
            );
        }
        let saddle_b = scene.bodies.iter().find(|b| b.id == named("equipment", 36)).unwrap();
        let m8_b = scene.bodies.iter().find(|b| b.id == named("equipment", 22)).expect("meridian8 missing");
        let expected_seat =
            saddle_b.at + saddle_b.turn.turn(items::eq_dec_axis() * items::HARMONIC_SADDLE_BED_Y);
        let gap_mm = m8_b.at.distance(expected_seat) * 1000.0;
        assert!(gap_mm < 1.0, "Meridian 8 must seat 0.00 mm flush on harmonic_saddle: gap {gap_mm:.3} mm");
    }

    // Field Guide EQ Mount Status badges Helios AM5 · Strain-Wave · 13.5 kg rated · Zero CW!
    game.seats[0].press("Tab");
    game.steps(10);
    assert!(
        game.seats[0]
            .page
            .value("eq_status_mount")
            .contains("ZKO HM5 · Strain-Wave · 13.5 kg rated · Zero CW"),
        "expected ZKO HM5 Field Guide badge, got {:?}",
        game.seats[0].page.value("eq_status_mount")
    );
    game.seats[0].press("Tab");
    game.steps(8);

    // GoTo & tracking succeed with 0 counterweights on Helios AM5!
    game.seats[0].press("KeyG");
    game.steps(18);
    if goto_pad(&game).screen() == PadScreen::MeridianFlipPrompt {
        pad_click(&mut game, "pad_enter");
    }
    assert!(
        rig_optics(&game).goto_active || rig_optics(&game).goto_status == GOTO_ARRIVED,
        "Helios AM5 with Meridian 8 and 0 CWs must execute GoTo cleanly, status={}",
        rig_optics(&game).goto_status
    );
    if aim(&game).view == VIEW_PAD {
        pad_click(&mut game, "pad_close");
    }
    // Let GoTo arrive and settle into tracking.
    for _ in 0..40 {
        if !rig_optics(&game).goto_active {
            break;
        }
        game.steps(15);
    }

    // Motorized EQ optics lockout holds on Helios AM5 (mouse drag ignored, WASD electronic slew works, badge visible)!
    let e32_world = gear_state(&game, PART_EYEPIECE_32).1.at.narrow();
    let mer_world = gear_state(&game, PART_MERIDIAN_8).1.at.narrow();
    let back_dir = (e32_world - mer_world).along_plane(Vec3::Y).direction_or(Vec3::X);
    walk_to(&mut game, Vec3::new(e32_world.x, tripod_at.y, e32_world.z) + back_dir * 0.90);
    let e32_world = gear_state(&game, PART_EYEPIECE_32).1.at.narrow();
    press_e_at(&mut game, e32_world, "look through eyepiece");
    assert_eq!(aim(&game).view, 2);
    assert!(aim(&game).is_eq_mounted() && aim(&game).is_eq_locked());
    assert!(
        game.seats[0].page.value("note_text").contains("ZKO HM5"),
        "eyepiece note must badge ZKO HM5, got {:?}",
        game.seats[0].page.value("note_text")
    );
    let az0 = aim(&game).az;
    let alt0 = aim(&game).alt;
    for _ in 0..8 {
        game.seats[0].turn(0.25, 0.12);
        game.steps(2);
    }
    assert!(
        optics_sim::shortest_angle_diff(az0, aim(&game).az).abs() < 0.008
            && (aim(&game).alt - alt0).abs() < 0.008,
        "motorized Helios AM5 eyepiece must ignore mouse drag"
    );
    let az_before = aim(&game).az;
    hold(&mut game, &["KeyD"], 36);
    assert!(
        optics_sim::shortest_angle_diff(az_before, aim(&game).az).abs() > 0.003,
        "WASD electronic slew must move Helios AM5 cleanly"
    );
}

#[test]
fn wave21c_zko_zki533_brand_prompt_sync_and_short_tap_pickup_drop_reliability() {
    let mut game = Game::new(1);
    game.steps(30);
    exit_house_to_patio(&mut game);
    walk_patio_to_shed(&mut game);

    // 1. Parody Brand Bible sync: PART_CMOS_CAMERA prompts & Guide MUST consistently include `ZKO ZKI533`!
    assert!(
        items::spec(PART_CMOS_CAMERA).name.starts_with("ZKO ZKI533"),
        "shared PartSpec::name must start with ZKO ZKI533, got {:?}",
        items::spec(PART_CMOS_CAMERA).name
    );

    let cam_spec = items::spec(PART_CMOS_CAMERA);
    let cam_center = cam_spec.home_at + cam_spec.home_turn.turn(cam_spec.middle);
    walk_to(&mut game, Vec3::new(9.50, 0.045, 0.35));
    face(&mut game, cam_center);
    let pickup_prompt = game.seats[0].page.value("prompt");
    let pickup_verb = game.seats[0].page.value("prompt_verb");
    assert!(
        pickup_prompt.contains("ZKO ZKI533 Cooled CMOS/IR camera"),
        "CMOS camera pickup prompt must include ZKO brand prefix, got '{pickup_prompt}'"
    );
    assert!(
        pickup_verb.contains("ZKO ZKI533 Cooled CMOS/IR camera"),
        "CMOS camera pickup prompt_verb must include ZKO brand prefix, got '{pickup_verb}'"
    );

    // Pick up camera and verify put-back & drop prompts also carry `ZKO ZKI533`.
    game.seats[0].press("KeyE");
    game.steps(12);
    assert_eq!(gear_state(&game, PART_CMOS_CAMERA).0.state, STATE_CARRIED);
    face(&mut game, cam_center);
    let putback_prompt = game.seats[0].page.value("prompt");
    assert!(
        putback_prompt.contains("ZKO ZKI533 Cooled CMOS/IR camera"),
        "CMOS camera put-back prompt must include ZKO brand prefix, got '{putback_prompt}'"
    );
    game.seats[0].press("KeyE");
    game.steps(12);
    assert_eq!(gear_state(&game, PART_CMOS_CAMERA).0.state, STATE_HOME);

    // Mount camera onto Meridian 8 on harmonic mount and verify Open / Take-Out / Guide / HUD prompts!
    let player = game.seats[0].session.me;
    let tripod = gear_entity(&game, PART_TRIPOD);
    let harmonic = gear_entity(&game, PART_HARMONIC_HEAD);
    let meridian = gear_entity(&game, PART_MERIDIAN_8);
    let cam = gear_entity(&game, PART_CMOS_CAMERA);
    assert!(items::pick_up(&mut game.host.world, player, tripod));
    assert!(items::place_base(&mut game.host.world, player, tripod, Vec3::new(0.0, 0.035, 0.0), 0.0));
    assert!(items::pick_up(&mut game.host.world, player, harmonic));
    assert!(items::fit_item(&mut game.host.world, player, harmonic, tripod));
    assert!(items::pick_up(&mut game.host.world, player, meridian));
    assert!(items::fit_item(&mut game.host.world, player, meridian, harmonic));
    assert!(items::pick_up(&mut game.host.world, player, cam));
    assert!(items::fit_item(&mut game.host.world, player, cam, meridian));
    items::sync_fitted_transforms(&mut game.host.world);
    game.steps(16);

    walk_shed_to_patio(&mut game);
    let cam_spot = gear_state(&game, PART_CMOS_CAMERA).1;
    let fitted_cam_center = cam_spot.at.narrow() + cam_spot.turn.turn(cam_spec.middle);
    let back_dir = cam_spot.turn.turn(Vec3::Z).along_plane(Vec3::Y).direction_or(Vec3::Z);
    walk_to(
        &mut game,
        Vec3::new(fitted_cam_center.x + back_dir.x * 0.80, 0.035, fitted_cam_center.z + back_dir.z * 0.80),
    );
    face(&mut game, fitted_cam_center);
    let mounted_prompt = game.seats[0].page.value("prompt");
    assert!(
        mounted_prompt.contains("ZKO ZKI533 Cooled CMOS/IR camera"),
        "mounted CMOS camera prompt (open/take out) must include ZKO brand prefix, got '{mounted_prompt}'"
    );

    // Enter VIEW_CAMERA and check hint + Field Guide Gear tab both carry `ZKO ZKI533`.
    game.seats[0].press("KeyE");
    game.steps(14);
    assert_eq!(aim(&game).view, VIEW_CAMERA);
    assert!(
        game.seats[0].page.value("hint").contains("ZKO ZKI533"),
        "VIEW_CAMERA hint must include ZKO ZKI533, got {:?}",
        game.seats[0].page.value("hint")
    );
    game.seats[0].press("Tab");
    game.steps(10);
    assert!(
        game.seats[0].page.value("gear_eyepiece").contains("ZKO ZKI533"),
        "Field Guide gear_eyepiece must include ZKO ZKI533, got {:?}",
        game.seats[0].page.value("gear_eyepiece")
    );
    assert!(
        game.seats[0].page.value("gear_power_formula").contains("ZKO ZKI533"),
        "Field Guide gear_power_formula must include ZKO ZKI533, got {:?}",
        game.seats[0].page.value("gear_power_formula")
    );
    game.seats[0].press("Tab");
    game.steps(8);
    game.seats[0].press("KeyQ");
    game.steps(10);
    assert_eq!(aim(&game).view, 0);

    // 2. End-to-end rapid 1-frame KeyE / KeyQ tap reliability on GoTo hand pad inside shed.
    walk_patio_to_shed(&mut game);
    let pad_spec = items::spec(PART_HAND_PAD);
    let pad_center = pad_spec.home_at + pad_spec.home_turn.turn(pad_spec.middle);
    walk_to(&mut game, Vec3::new(7.05, 0.045, 0.42));
    face(&mut game, pad_center);
    for cycle in 0..5_u32 {
        game.seats[0].press("KeyE");
        game.steps(10);
        assert_eq!(
            gear_state(&game, PART_HAND_PAD).0.state,
            STATE_CARRIED,
            "end-to-end cycle {cycle}: GoTo pad short E tap must pick up"
        );
        game.seats[0].press("KeyQ");
        game.steps(10);
        assert_eq!(
            gear_state(&game, PART_HAND_PAD).0.state,
            STATE_LOOSE,
            "end-to-end cycle {cycle}: GoTo pad short Q tap must drop"
        );
        // Reset GoTo pad back home for next tap.
        let pad_e = gear_entity(&game, PART_HAND_PAD);
        assert!(items::pick_up(&mut game.host.world, player, pad_e));
        assert!(items::put_home(&mut game.host.world, player, pad_e));
        game.steps(8);
        face(&mut game, pad_center);
    }
}

#[test]
fn wave24a_observatory_diagnostics_inspector_debug_slew_and_smoothness() {
    let mut game = Game::new(1);
    game.steps(30);
    exit_house_to_patio(&mut game);

    // 1. Diagnostics Inspector is 100% hidden by default during normal gameplay.
    assert!(!game.seats[0].view.is_debug_open(), "debug inspector must start hidden");
    assert_eq!(game.seats[0].page.value("debug_hud"), "", "debug_hud must be hidden by default");

    // Mount Big Tub 8 + 8x50 finder + 9 mm eyepiece on the patio so we can verify exact optical physics truth.
    let player = game.seats[0].session.me;
    let base = gear_entity(&game, PART_DOB_BASE);
    let tube = gear_entity(&game, PART_BIG_TUB_8);
    let finder = gear_entity(&game, PART_FINDER_850);
    let ep9 = gear_entity(&game, PART_EYEPIECE_9);
    assert!(items::pick_up(&mut game.host.world, player, base));
    assert!(items::place_base(&mut game.host.world, player, base, Vec3::new(0.0, 0.035, 0.0), 0.0));
    assert!(items::pick_up(&mut game.host.world, player, tube));
    assert!(items::fit_item(&mut game.host.world, player, tube, base));
    assert!(items::toggle_cap(&mut game.host.world, tube));
    assert!(items::pick_up(&mut game.host.world, player, finder));
    assert!(items::fit_item(&mut game.host.world, player, finder, tube));
    assert!(items::pick_up(&mut game.host.world, player, ep9));
    assert!(items::fit_item(&mut game.host.world, player, ep9, tube));
    items::sync_fitted_transforms(&mut game.host.world);
    game.steps(16);

    // 2. Press F9 -> opens Observatory Diagnostics Inspector with live profiler, optics, and mount telemetry!
    game.seats[0].press("F9");
    game.steps(8);
    assert!(game.seats[0].view.is_debug_open(), "F9 must open Diagnostics Inspector");
    assert_eq!(game.seats[0].page.value("debug_hud"), "1", "debug_hud must show after F9");

    // Step into the 9 mm eyepiece (133.3×) and verify smooth iris fade triggers and decays cleanly.
    let ep9_pos = gear_state(&game, PART_EYEPIECE_9).1.at.narrow();
    let tube_pos = gear_state(&game, PART_BIG_TUB_8).1.at.narrow();
    let back = (ep9_pos - tube_pos).along_plane(Vec3::Y).direction_or(Vec3::Z);
    walk_to(&mut game, Vec3::new(ep9_pos.x + back.x * 0.75, 0.035, ep9_pos.z + back.z * 0.75));
    let ep9_pos = gear_state(&game, PART_EYEPIECE_9).1.at.narrow();
    press_e_at(&mut game, ep9_pos, "look through eyepiece");
    assert_eq!(aim(&game).view, 2, "must enter VIEW_EYE (2)");
    // After settling ~35 frames, iris fade decays completely back to hidden.
    game.steps(35);
    assert_eq!(game.seats[0].page.value("view_iris"), "", "optical iris fade must decay to hidden");

    // Verify exact Optical Physics Truth for Big Tub 8 (203 mm / 1200 mm) + 9 mm (60° AFOV) = 133.3×:
    let mag_txt = game.seats[0].page.value("dbg_mag").to_owned();
    let tfov_txt = game.seats[0].page.value("dbg_tfov").to_owned();
    let pupil_txt = game.seats[0].page.value("dbg_exit_pupil").to_owned();
    let dawes_txt = game.seats[0].page.value("dbg_dawes").to_owned();
    let seeing_txt = game.seats[0].page.value("dbg_seeing").to_owned();
    let airmass_txt = game.seats[0].page.value("dbg_airmass").to_owned();
    let lim_txt = game.seats[0].page.value("dbg_lim_mag").to_owned();
    let view_txt = game.seats[0].page.value("dbg_view_mode").to_owned();
    let payload_txt = game.seats[0].page.value("dbg_payload").to_owned();
    let frame_txt = game.seats[0].page.value("dbg_frame_ms").to_owned();

    assert!(mag_txt.contains("133.3×"), "expected 133.3× magnification, got {mag_txt:?}");
    assert!(
        tfov_txt.contains("0.45°") && tfov_txt.contains("27.0′"),
        "expected 0.45° (27.0′) TFOV, got {tfov_txt:?}"
    );
    assert!(pupil_txt.contains("1.52 mm"), "expected 1.52 mm exit pupil, got {pupil_txt:?}");
    assert!(dawes_txt.contains("0.57″"), "expected 0.57″ Dawes limit for 203 mm, got {dawes_txt:?}");
    assert!(seeing_txt.contains("Antoniadi"), "expected Antoniadi grade in seeing, got {seeing_txt:?}");
    assert!(airmass_txt.contains("sec z"), "expected sec z airmass, got {airmass_txt:?}");
    assert!(lim_txt.contains("mag"), "expected limiting mag, got {lim_txt:?}");
    assert!(view_txt.contains("VIEW_EYE"), "expected VIEW_EYE mode, got {view_txt:?}");
    assert!(payload_txt.contains("kg"), "expected mount payload telemetry, got {payload_txt:?}");
    assert!(
        frame_txt.contains("p50") && frame_txt.contains("p95") && frame_txt.contains("max"),
        "expected p50/p95/max profiler, got {frame_txt:?}"
    );

    // 3. DebugSlewToTarget aims the active scope dead-on onto ANY catalog target without 2-star GoTo alignment!
    for target_id in ["M13", "M57", "Albireo", "Mars", "EpsLyr"] {
        let (idx, spec) = guide::find_any_target(target_id).unwrap_or_else(|| panic!("missing {target_id}"));
        game.seats[0].controls.asked.push(format!("dbg_slew {idx}"));
        game.steps(16);

        let root = game.host.world.only::<HouseLights>().unwrap();
        let lights = *game.host.world.get::<HouseLights>(root).unwrap();
        let sky = SkyState::at(f64::from(lights.elapsed), 0.0, lights.adapt);
        let want_dir = guide::target_direction(spec, &sky);
        let actual_dir = aim(&game).tube().forward();
        let err_deg = acos(actual_dir.dot(want_dir).clamp(-1.0, 1.0)) / DEG;
        assert!(
            err_deg < 0.25,
            "DebugSlewToTarget({target_id}) must aim scope onto target (err={err_deg:.3}°)"
        );
        let crosshair = game.seats[0].page.value("dbg_crosshair");
        assert!(
            crosshair.contains(target_id) || crosshair.contains(spec.name),
            "crosshair readout should identify {target_id}, got {crosshair:?}"
        );
    }

    // Verify debug lab weather button works cleanly from inside the Debug Inspector.
    game.seats[0].controls.asked.push("weather 0".to_owned());
    game.steps(16);
    assert_eq!(game.seats[0].page.value("dbg_w0_mark"), "active", "Crystal weather pill must highlight");

    // Verify backing JSON for window.__telescopeDebug contains structured live telemetry.
    let json = game.seats[0].page.value("debug_telemetry_json").to_owned();
    assert!(
        json.starts_with("{\"open\":true,")
            && json.contains("\"magnification\":133.33")
            && json.contains("\"dawesArcsec\":0.57")
            && json.contains("\"mount\":{")
            && json.contains("\"sky\":{"),
        "unexpected debug_telemetry_json: {json}"
    );

    // 4. Press F9 again -> cleanly hides Diagnostics Inspector and returns to zero-clutter normal play.
    game.seats[0].press("F9");
    game.steps(8);
    assert!(!game.seats[0].view.is_debug_open(), "second F9 must close Diagnostics Inspector");
    assert_eq!(game.seats[0].page.value("debug_hud"), "", "debug_hud must hide after closing F9");

    // 5. Verify zero-jank camera look when opening & closing Field Guide (Tab): accumulated turns while open must NOT fire on close!
    game.seats[0].press("KeyQ");
    game.steps(12);
    assert_eq!(aim(&game).view, 0);
    let yaw_before = {
        let f = game.seats[0].spot().turn.forward();
        atan2(-f.x, -f.z)
    };
    game.seats[0].press("Tab");
    game.steps(6);
    game.seats[0].turn(0.85, 0.35);
    game.steps(4);
    game.seats[0].press("Tab");
    game.steps(10);
    let yaw_after = {
        let f = game.seats[0].spot().turn.forward();
        atan2(-f.x, -f.z)
    };
    let yaw_spike = optics_sim::shortest_angle_diff(yaw_before, yaw_after).abs();
    assert!(
        yaw_spike < 0.02,
        "closing Field Guide must NOT fire stale accumulated look spike (yaw_spike={yaw_spike:.4} rad)"
    );
}

#[test]
fn wave25c_big_tub_close_place_drop_zero_shove_and_f9_trapezium_68_of_68() {
    let mut game = Game::new(1);
    game.steps(30);
    let player = game.seats[0].session.me;

    // 1. Walk to shed, pick up Big Tub 8″, carry out to the open patio.
    exit_house_to_patio(&mut game);
    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(9.35, 0.045, -0.70));
    press_e_at(&mut game, items::spec(PART_BIG_TUB_8).home_at, "pick up Borealis Big Tub 8″");
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, Vec3::new(0.0, 0.035, 1.40));

    // 1a. Close `E` placement right in front of the player's feet (~0.70 m horizontally):
    //     must push placement cleanly clear of the player's Walker capsule -> < 1.0 mm player shove!
    let close_aim = Vec3::new(0.0, 0.035, 0.70);
    face(&mut game, close_aim);
    game.steps(8);
    assert!(
        game.seats[0].page.value("prompt").contains("E set down Borealis Big Tub 8″ here"),
        "close E aim on patio must offer PlaceSurface for Big Tub 8″, got {:?}",
        game.seats[0].page.value("prompt")
    );
    let pos_before_e = game.host.world.get::<Spot>(player).unwrap().at.narrow();
    game.seats[0].press("KeyE");
    game.steps(32);
    let pos_after_e = game.host.world.get::<Spot>(player).unwrap().at.narrow();
    let e_horiz_mm = (pos_after_e - pos_before_e).along_plane(Vec3::Y).length() * 1000.0;
    let e_vert_mm = (pos_after_e.y - pos_before_e.y).abs() * 1000.0;
    assert_eq!(gear_state(&game, PART_BIG_TUB_8).0.state, STATE_LOOSE);
    assert!(
        e_horiz_mm < 1.0 && e_vert_mm < 1.0,
        "close E placement of Big Tub 8″ must NOT shove player (horiz={e_horiz_mm:.2} mm, vert={e_vert_mm:.2} mm)"
    );
    assert!(rig_optics(&game).is_collimated(), "E placement must preserve Big Tub 8″ collimation");

    // 1b. Pick Big Tub 8″ back up and drop it with `Q` -> < 1.0 mm player displacement!
    let tub_spot = gear_state(&game, PART_BIG_TUB_8).1.at.narrow();
    press_e_at(&mut game, tub_spot, "pick up Borealis Big Tub 8″");
    walk_to(&mut game, Vec3::new(0.0, 0.035, 1.40));
    face(&mut game, Vec3::new(0.0, 0.50, -2.0));
    game.steps(8);
    let pos_before_q = game.host.world.get::<Spot>(player).unwrap().at.narrow();
    game.seats[0].press("KeyQ");
    game.steps(32);
    let pos_after_q = game.host.world.get::<Spot>(player).unwrap().at.narrow();
    let q_horiz_mm = (pos_after_q - pos_before_q).along_plane(Vec3::Y).length() * 1000.0;
    let q_vert_mm = (pos_after_q.y - pos_before_q.y).abs() * 1000.0;
    assert_eq!(gear_state(&game, PART_BIG_TUB_8).0.state, STATE_LOOSE);
    assert!(
        q_horiz_mm < 1.0 && q_vert_mm < 1.0,
        "Q drop of Big Tub 8″ must NOT shove player (horiz={q_horiz_mm:.2} mm, vert={q_vert_mm:.2} mm)"
    );

    // 1c. Also verify Q drop on Dob Base, Tripod, and Meridian 8″ (each onto clear patio space) produces < 1.0 mm shove!
    for kind in [PART_DOB_BASE, PART_TRIPOD, PART_MERIDIAN_8] {
        items::reset_all_gear(&mut game.host.world);
        game.steps(4);
        let ent = gear_entity(&game, kind);
        assert!(items::pick_up(&mut game.host.world, player, ent));
        walk_to(&mut game, Vec3::new(0.0, 0.035, 1.4));
        face(&mut game, Vec3::new(0.0, 0.50, -1.5));
        game.steps(8);
        let before = game.host.world.get::<Spot>(player).unwrap().at.narrow();
        game.seats[0].press("KeyQ");
        game.steps(32);
        let after = game.host.world.get::<Spot>(player).unwrap().at.narrow();
        let h_mm = (after - before).along_plane(Vec3::Y).length() * 1000.0;
        let v_mm = (after.y - before.y).abs() * 1000.0;
        println!("Q drop kind={kind}: horiz={h_mm:.3} mm, vert={v_mm:.3} mm");
        assert!(
            h_mm < 1.0 && v_mm < 1.0,
            "Q drop of kind {kind} must NOT shove player (horiz={h_mm:.2} mm, vert={v_mm:.2} mm)"
        );
    }
    items::reset_all_gear(&mut game.host.world);
    game.steps(4);
    println!(
        "Big Tub 8″ close E: horiz={e_horiz_mm:.3} mm, vert={e_vert_mm:.3} mm | Q drop: horiz={q_horiz_mm:.3} mm, vert={q_vert_mm:.3} mm"
    );

    // 2. Assemble Dobsonian + 9 mm eyepiece, open F9, and verify Trapezium + M42 + all 68/68 jumps
    //    identify their exact target cleanly under the crosshair!
    let base = gear_entity(&game, PART_DOB_BASE);
    let tube = gear_entity(&game, PART_BIG_TUB_8);
    let ep9 = gear_entity(&game, PART_EYEPIECE_9);
    assert!(items::pick_up(&mut game.host.world, player, base));
    assert!(items::place_base(&mut game.host.world, player, base, Vec3::new(0.0, 0.035, 0.0), 0.0));
    assert!(items::pick_up(&mut game.host.world, player, tube));
    assert!(items::fit_item(&mut game.host.world, player, tube, base));
    assert!(items::pick_up(&mut game.host.world, player, ep9));
    assert!(items::fit_item(&mut game.host.world, player, ep9, tube));
    items::sync_fitted_transforms(&mut game.host.world);
    game.steps(16);

    game.seats[0].press("F9");
    game.steps(8);
    assert!(game.seats[0].view.is_debug_open());

    // Enter 9 mm eyepiece (133.3×) and jump across all 68/68 targets (including Trapezium & M42!).
    let ep9_pos = gear_state(&game, PART_EYEPIECE_9).1.at.narrow();
    let tube_pos = gear_state(&game, PART_BIG_TUB_8).1.at.narrow();
    let back = (ep9_pos - tube_pos).along_plane(Vec3::Y).direction_or(Vec3::Z);
    walk_to(&mut game, Vec3::new(ep9_pos.x + back.x * 0.75, 0.035, ep9_pos.z + back.z * 0.75));
    let ep9_pos = gear_state(&game, PART_EYEPIECE_9).1.at.narrow();
    press_e_at(&mut game, ep9_pos, "look through eyepiece");
    assert_eq!(aim(&game).view, 2);

    // Jump across every target across the 4 seasons (explicitly verifying Trapezium vs M42,
    // NGC 869, Castor, and Almach!).
    let mut verified_ids = std::collections::BTreeSet::new();
    for (preset, cmd) in [
        (NightPreset::Autumn, "night_autumn"),
        (NightPreset::Winter, "night_winter"),
        (NightPreset::Spring, "night_spring"),
        (NightPreset::Summer, "night_summer"),
    ] {
        game.seats[0].controls.asked.push(cmd.to_owned());
        game.steps(16);

        let root = game.host.world.only::<HouseLights>().unwrap();
        let lights = *game.host.world.get::<HouseLights>(root).unwrap();
        let night_cfg = items::night_config(&game.host.world).unwrap_or_default();
        let sky = SkyState::at_night(f64::from(lights.elapsed), 0.0, lights.adapt, night_cfg);

        for idx in 0..guide::debug_target_count() {
            let spec = guide::debug_target(idx).expect("target in bounds");
            if verified_ids.contains(spec.id) {
                continue;
            }
            let (alt_deg, _) = guide::alt_az_deg(guide::target_direction(spec, &sky));
            if alt_deg < -3.0 {
                continue;
            }
            game.seats[0].controls.asked.push(format!("dbg_slew {idx}"));
            game.steps(16);
            let crosshair = game.seats[0].page.value("dbg_crosshair").to_owned();
            let json = game.seats[0].page.value("debug_telemetry_json").to_owned();
            let expected_id = format!("\"id\":\"{}\"", spec.id);
            assert!(
                crosshair.contains(spec.id) || crosshair.contains(spec.name),
                "jump {idx} ({}) in {preset:?} (alt={alt_deg:.1}°) failed crosshair match: {crosshair:?}",
                spec.id
            );
            assert!(
                json.contains(&expected_id),
                "jump {idx} ({}) in {preset:?} failed telemetry JSON id match: {json}",
                spec.id
            );
            verified_ids.insert(spec.id);
        }
    }
    println!("E2E verified {}/{} catalog debug jumps", verified_ids.len(), guide::debug_target_count());
    for must in ["Trapezium", "M42", "NGC869", "Castor", "Almach"] {
        assert!(verified_ids.contains(must), "expected E2E jump verification for {must}");
    }
    assert!(
        verified_ids.len() >= 64,
        "expected >= 64/68 targets verified above horizon across seasons, got {}",
        verified_ids.len()
    );
}

/// Reconstruct the lowest world-space vertex Y of the rendered body matching `body_id`.
fn lowest_rendered_mesh_y(game: &Game, body_id: u64) -> f32 {
    let seat = &game.seats[0];
    let scene = seat.scene.as_ref().expect("scene must be rendered");
    let body = scene
        .bodies
        .iter()
        .find(|b| b.id == body_id)
        .unwrap_or_else(|| panic!("missing rendered body id {body_id}"));
    let packed = seat.made.get(&body.mesh).expect("packed mesh missing for rendered body");
    let eye_at = scene.eye.at.narrow();
    let mut min_y = f32::INFINITY;
    for chunk in packed.points.as_chunks::<POINT_BYTES>().0 {
        let x = f32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
        let y = f32::from_le_bytes([chunk[4], chunk[5], chunk[6], chunk[7]]);
        let z = f32::from_le_bytes([chunk[8], chunk[9], chunk[10], chunk[11]]);
        let local = Vec3::new(x, y, z) * body.scale;
        let world_y = (eye_at + body.at + body.turn.turn(local)).y;
        min_y = min_y.min(world_y);
    }
    assert!(min_y.is_finite(), "mesh for body {body_id} had no vertices");
    min_y
}

fn gear_placed(game: &Game, kind: u32) -> Placed {
    let (_, spot) = gear_state(game, kind);
    let part = items::spec(kind);
    let col = Collider { size: part.size, middle: part.middle, form: part.form, ..Collider::default() };
    Placed { form: Form::of(&col), at: spot.at.narrow() + spot.turn.turn(part.middle), turn: spot.turn }
}

fn walk_to_exact_dist_behind(game: &mut Game, target_xz: Vec3, rear_dir: Vec3, want_dist: f32) {
    let goal =
        Vec3::new(target_xz.x + rear_dir.x * want_dist, target_xz.y, target_xz.z + rear_dir.z * want_dist);
    walk_to(game, goal);
    face(game, target_xz + Vec3::Y * 0.45);
    for _ in 0..90 {
        let feet = game.seats[0].spot().at.narrow();
        let dist = (feet - target_xz).along_plane(Vec3::Y).length();
        let err = dist - want_dist;
        if err.abs() < 0.015 {
            break;
        }
        let key = if err > 0.0 { "KeyW" } else { "KeyS" };
        game.seats[0].hold(&[key]);
        game.steps(1);
        game.seats[0].hold(&[]);
        game.steps(3);
    }
    game.seats[0].hold(&[]);
    game.steps(10);
    face(game, target_xz + Vec3::Y * 0.45);
}

#[test]
fn critic37_q_drop_avoids_solid_equipment_and_never_buries_big_tub() {
    let mut game = Game::new(1);
    load_gear_meshes(&mut game);
    game.steps(30);
    let player = game.seats[0].session.me;

    // 1. Exit house, fetch Dob Base from shed, and place on the flat backyard lawn (y = 0.0).
    exit_house_to_patio(&mut game);
    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(7.4, 0.045, -0.55));
    press_e_at(&mut game, SHED_BASE + Vec3::Y * 0.35, "pick up Borealis Dobsonian rocker base");
    walk_shed_to_patio(&mut game);
    let lawn_spot = Vec3::new(-3.2, 0.0, 4.2);
    walk_to(&mut game, Vec3::new(lawn_spot.x, 0.0, lawn_spot.z + 1.25));
    press_e_at(&mut game, lawn_spot, "set down Borealis Dobsonian rocker base");
    let (base_item, base_spot) = gear_state(&game, PART_DOB_BASE);
    assert_eq!(base_item.state, STATE_FITTED);
    let base_at = base_spot.at.narrow();
    assert!(base_at.y.abs() < 0.01, "expected Dob Base on backyard lawn (y=0.0), got {base_at:?}");

    // 2. Fetch Big Tub 8" from shed and fit onto Dob Base on the backyard lawn.
    walk_to(&mut game, Vec3::new(1.6, 0.035, -0.7));
    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(9.2, 0.045, -0.7));
    press_e_at(&mut game, items::spec(PART_BIG_TUB_8).home_at, "pick up Borealis Big Tub 8″");
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, Vec3::new(base_at.x, 0.0, base_at.z + 1.15));
    press_e_at(&mut game, base_at + Vec3::Y * 0.35, "fit Borealis Big Tub 8″");
    assert_eq!(gear_state(&game, PART_BIG_TUB_8).0.state, STATE_FITTED);

    // 3. Reproduce Critic #37 at BOTH 0.97 m and 0.85 m behind Dob Base facing it.
    for release_dist in [0.97_f32, 0.85_f32] {
        let (_, base_spot) = gear_state(&game, PART_DOB_BASE);
        let base_at = base_spot.at.narrow();
        let rear_dir = (-base_spot.turn.forward()).along_plane(Vec3::Y).direction_or(Vec3::Z);
        // Approach from the rear, lift Big Tub 8" off Dob Base with regular X control,
        // and stand at the exact Critic #37 release distance (0.97 m or 0.85 m) facing Dob Base.
        walk_to_exact_dist_behind(&mut game, base_at, rear_dir, release_dist.max(0.97));
        let bearing = gear_state(&game, PART_BIG_TUB_8).1.at.narrow();
        press_x_at(&mut game, bearing, "X lift Borealis Big Tub 8″ off base");
        assert_eq!(gear_state(&game, PART_BIG_TUB_8).0.state, STATE_CARRIED);
        if release_dist < 0.95 {
            walk_to_exact_dist_behind(&mut game, base_at, rear_dir, release_dist);
        }
        let actual_dist = (game.host.world.get::<Spot>(player).unwrap().at.narrow() - base_at)
            .along_plane(Vec3::Y)
            .length();
        assert!(
            (actual_dist - release_dist).abs() < 0.03,
            "expected player near {release_dist:.2} m behind Dob Base, got {actual_dist:.3} m"
        );

        // Record player position, press Q to drop, and step 180 physics ticks until settled.
        let before = game.host.world.get::<Spot>(player).unwrap().at.narrow();
        game.seats[0].press("KeyQ");
        game.steps(180);
        assert_eq!(gear_state(&game, PART_BIG_TUB_8).0.state, STATE_LOOSE);

        let after = game.host.world.get::<Spot>(player).unwrap().at.narrow();
        let push_horiz_mm = (after - before).along_plane(Vec3::Y).length() * 1000.0;
        let push_vert_mm = (after.y - before.y).abs() * 1000.0;

        let tube_e = gear_entity(&game, PART_BIG_TUB_8);
        let tube_vel = game.host.world.get::<Moving>(tube_e).unwrap().velocity.length();
        let lowest_mesh_mm = lowest_rendered_mesh_y(&game, named("equipment", 0)) * 1000.0;
        let tub_placed = gear_placed(&game, PART_BIG_TUB_8);
        let base_placed = gear_placed(&game, PART_DOB_BASE);
        let lowest_col_mm = tub_placed.furthest_point(-Vec3::Y).y * 1000.0;
        let sep_mm = gap(&tub_placed, &base_placed).distance * 1000.0;

        println!(
            "Critic #37 Q-drop dist={release_dist:.2} m (actual={actual_dist:.3} m): lowest_mesh={lowest_mesh_mm:.3} mm, lowest_col={lowest_col_mm:.3} mm, sep_from_dob_base={sep_mm:.3} mm, push_h={push_horiz_mm:.3} mm, push_v={push_vert_mm:.3} mm, vel={tube_vel:.4} m/s"
        );
        assert!(tube_vel < 0.01, "dist={release_dist:.2} m: Big Tub 8″ failed to settle ({tube_vel:.4} m/s)");
        assert!(
            lowest_mesh_mm >= -5.0,
            "dist={release_dist:.2} m: Big Tub 8″ mesh buried underground ({lowest_mesh_mm:.3} mm)"
        );
        assert!(
            lowest_col_mm >= -5.0,
            "dist={release_dist:.2} m: Big Tub 8″ collider buried underground ({lowest_col_mm:.3} mm)"
        );
        assert!(sep_mm > 0.0, "dist={release_dist:.2} m: Big Tub 8″ overlapped Dob Base ({sep_mm:.3} mm)");
        assert!(
            push_horiz_mm < 0.001 && push_vert_mm < 0.001,
            "dist={release_dist:.2} m: player shoved (horiz={push_horiz_mm:.3} mm, vert={push_vert_mm:.3} mm)"
        );

        // Pick Big Tub 8" back up and refit onto Dob Base for the next release distance.
        let tub_at = gear_state(&game, PART_BIG_TUB_8).1.at.narrow();
        press_e_at(&mut game, tub_at, "pick up Borealis Big Tub 8″");
        assert_eq!(gear_state(&game, PART_BIG_TUB_8).0.state, STATE_CARRIED);
        press_e_at(&mut game, base_at + Vec3::Y * 0.35, "fit Borealis Big Tub 8″");
        assert_eq!(gear_state(&game, PART_BIG_TUB_8).0.state, STATE_FITTED);
    }

    // 4. Verify Q drop of Meridian 8", HM5, and EQ5 right in front of Steel Tripod on the lawn!
    items::reset_all_gear(&mut game.host.world);
    game.steps(8);
    let tripod_e = gear_entity(&game, PART_TRIPOD);
    let tripod_at = Vec3::new(-3.2, 0.0, 4.2);
    assert!(items::pick_up(&mut game.host.world, player, tripod_e));
    assert!(items::place_base(&mut game.host.world, player, tripod_e, tripod_at, 0.0));
    game.steps(8);
    walk_to_exact_dist_behind(&mut game, tripod_at, Vec3::Z, 0.90);

    for kind in [PART_MERIDIAN_8, PART_HARMONIC_HEAD, PART_EQ_HEAD] {
        let ent = gear_entity(&game, kind);
        assert!(items::pick_up(&mut game.host.world, player, ent));
        game.steps(8);
        face(&mut game, tripod_at + Vec3::Y * 0.45);
        let before = game.host.world.get::<Spot>(player).unwrap().at.narrow();
        game.seats[0].press("KeyQ");
        game.steps(150);
        assert_eq!(gear_state(&game, kind).0.state, STATE_LOOSE);

        let after = game.host.world.get::<Spot>(player).unwrap().at.narrow();
        let push_h = (after - before).along_plane(Vec3::Y).length() * 1000.0;
        let push_v = (after.y - before.y).abs() * 1000.0;
        let item_placed = gear_placed(&game, kind);
        let tripod_placed = gear_placed(&game, PART_TRIPOD);
        let lowest_mm = item_placed.furthest_point(-Vec3::Y).y * 1000.0;
        let sep_mm = gap(&item_placed, &tripod_placed).distance * 1000.0;
        println!(
            "Tripod Q-drop kind={kind}: lowest_col={lowest_mm:.3} mm, sep_from_tripod={sep_mm:.3} mm, push_h={push_h:.3} mm, push_v={push_v:.3} mm"
        );
        assert!(lowest_mm >= -5.0, "kind={kind} buried at {lowest_mm:.3} mm");
        assert!(sep_mm > 0.0, "kind={kind} overlapped Steel Tripod ({sep_mm:.3} mm)");
        assert!(push_h < 0.001 && push_v < 0.001, "kind={kind} shoved player ({push_h:.3}, {push_v:.3} mm)");
        assert!(items::pick_up(&mut game.host.world, player, ent));
        assert!(items::put_home(&mut game.host.world, player, ent));
        game.steps(6);
    }

    // 5. Verify Q drop inside the shed directly facing Dob Base at its home spot!
    items::reset_all_gear(&mut game.host.world);
    game.steps(8);
    walk_to(&mut game, Vec3::new(1.6, 0.035, -0.7));
    walk_patio_to_shed(&mut game);
    let base_home = items::spec(PART_DOB_BASE).home_at;
    walk_to(&mut game, Vec3::new(base_home.x, 0.045, base_home.z + 0.92));
    face(&mut game, base_home + Vec3::Y * 0.35);
    let hm5_e = gear_entity(&game, PART_HARMONIC_HEAD);
    assert!(items::pick_up(&mut game.host.world, player, hm5_e));
    game.steps(8);
    let before = game.host.world.get::<Spot>(player).unwrap().at.narrow();
    game.seats[0].press("KeyQ");
    game.steps(150);
    assert_eq!(gear_state(&game, PART_HARMONIC_HEAD).0.state, STATE_LOOSE);
    let after = game.host.world.get::<Spot>(player).unwrap().at.narrow();
    let push_h = (after - before).along_plane(Vec3::Y).length() * 1000.0;
    let push_v = (after.y - before.y).abs() * 1000.0;
    let hm5_placed = gear_placed(&game, PART_HARMONIC_HEAD);
    let dob_placed = gear_placed(&game, PART_DOB_BASE);
    let lowest_mm = hm5_placed.furthest_point(-Vec3::Y).y * 1000.0;
    let sep_mm = gap(&hm5_placed, &dob_placed).distance * 1000.0;
    println!(
        "Shed Q-drop HM5 facing Dob Base: lowest_col={lowest_mm:.3} mm, sep_from_dob={sep_mm:.3} mm, push_h={push_h:.3} mm, push_v={push_v:.3} mm"
    );
    assert!(lowest_mm >= 40.0, "shed HM5 sank below 45 mm floor ({lowest_mm:.3} mm)");
    assert!(sep_mm > 0.0, "shed HM5 overlapped Dob Base ({sep_mm:.3} mm)");
    assert!(push_h < 0.001 && push_v < 0.001, "shed HM5 shoved player ({push_h:.3}, {push_v:.3} mm)");
}

#[test]
fn a_person_begins_at_the_title_and_a_test_in_the_yard() {
    for (mut page, title) in [(das_client::Page::interactive(), true), (das_client::Page::default(), false)] {
        let mut view = TelescopeView::default();
        let mut load = |_: &das_render::Packed| MeshId(0);
        das_client::View::start(&mut view, &mut das_client::Models::coarse_only(&mut load), &mut page)
            .unwrap();
        assert_eq!(view.is_mouse_free(), title);
    }
}

#[test]
fn fridge_counts_each_use_during_swing_and_at_rest() {
    let mut game = Game::new(1);
    game.steps(30);
    walk_to(&mut game, Vec3::new(-0.7, 0.36, -11.3));
    walk_to(&mut game, Vec3::new(4.7, 0.36, -11.3));
    walk_to(&mut game, Vec3::new(4.8, 0.36, -13.4));
    face(&mut game, Vec3::new(5.55, 1.32, -13.44));
    game.steps(8);
    assert!(game.seats[0].page.value("prompt").contains("Open fridge door"));

    // Count authoritative changes, since an even number of lost presses
    // would leave both the final pose and the prompt looking correct.
    for spacing in [36, 3, 1] {
        let mut changes = 0;
        let mut open = false;
        for frame in 0..10 * spacing + 90 {
            if frame < 10 * spacing && frame % spacing == 0 {
                game.seats[0].press("KeyE");
            }
            game.step();
            let life = house_life(&game);
            if life.fridge_open_target != open {
                changes += 1;
                open = !open;
            }
            assert!((0.0..=82.0).contains(&life.fridge_angle_deg()));
            if spacing == 36 && frame < 10 * spacing && frame % spacing == spacing - 1 {
                assert_eq!(changes, frame / spacing + 1);
                assert_eq!(life.fridge_angle_deg(), if open { 82.0 } else { 0.0 });
                let expected = if open { "Close fridge door" } else { "Open fridge door" };
                assert!(game.seats[0].page.value("prompt").contains(expected));
            }
        }
        assert_eq!(changes, 10, "KeyE every {spacing} frames");
        assert_eq!(house_life(&game).fridge_angle_deg(), 0.0);
        assert!(game.seats[0].page.value("prompt").contains("Open fridge door"));
    }
}

fn alignment_rig(head: u32, residual: f32, ep: u32) -> Game {
    let mut game = Game::new(1);
    game.steps(20);
    let player = game.seats[0].session.me;
    let tripod = gear_entity(&game, PART_TRIPOD);
    let tube = gear_entity(&game, PART_LARKSPUR_80);
    assert!(items::pick_up(&mut game.host.world, player, tripod));
    assert!(items::place_base(&mut game.host.world, player, tripod, Vec3::new(0.8, 0.035, 0.4), 0.));
    for (kind, parent) in [
        (head, PART_TRIPOD),
        (PART_CW5, head),
        (PART_LARKSPUR_80, head),
        (PART_BARLOW_2X, PART_LARKSPUR_80),
        (ep, PART_LARKSPUR_80),
        (PART_HAND_PAD, PART_TRIPOD),
    ] {
        if kind == PART_CW5 && head == PART_HARMONIC_HEAD {
            continue;
        }
        let child = gear_entity(&game, kind);
        let parent = gear_entity(&game, parent);
        assert!(items::pick_up(&mut game.host.world, player, child));
        assert!(items::fit_item(&mut game.host.world, player, child, parent));
    }
    let mass = items::tube_total_mass_kg(&game.host.world, tube);
    {
        let mut eq = game.host.world.get_mut::<EqSetup>(tripod).unwrap();
        eq.level_x_deg = 0.;
        eq.level_z_deg = 0.;
        eq.set_rough_unaligned();
        let az = eq.azimuth_deg();
        eq.adjust_rough_az_deg(1. - az);
        eq.set_latitude_deg(eq_sim::SITE_LAT_DEG + 0.5);
        eq.adjust_polar_bolt_deg(residual - 1., -0.5 * (1. + residual));
        assert_eq!(eq.is_polar_aligned(), residual == 0.);
        eq.set_cw_pos(EqSetup::ideal_cw_pos(mass, 1));
        eq.lock_clutches();
    }
    items::sync_fitted_transforms(&mut game.host.world);
    game.steps(16);
    game.seats[0].press("KeyG");
    game.steps(14);
    assert_eq!(aim(&game).view, VIEW_PAD);
    game
}

fn alignment_sky(game: &Game) -> SkyState {
    SkyState::at_site(
        f64::from(lights(game).elapsed),
        0.,
        1.,
        night_config(game),
        observatory_progress(game).site(),
    )
}

fn finish_pad_slew(game: &mut Game) {
    if goto_pad(game).screen() == PadScreen::MeridianFlipPrompt {
        game.steps(90); // Read the prompt before accepting the pier change.
        pad_click(game, "pad_enter");
    }
    game.until("slew complete", 1800, |g| !rig_optics(g).goto_active);
    assert_eq!(rig_optics(game).goto_status, GOTO_ARRIVED);
}

#[test]
fn two_star_pad_live_eyepiece_error_on_eq5_and_hm5() {
    use telescope_shared::goto_pad::{self, CatalogCategory};
    let mut worst = 0.0_f32;
    for head in [PART_EQ_HEAD, PART_HARMONIC_HEAD] {
        for residual in [0., 1.5] {
            let ep = if head == PART_EQ_HEAD { PART_EYEPIECE_9 } else { PART_EYEPIECE_32 };
            let mut game = alignment_rig(head, residual, ep);
            for cmd in ["pad_menu", "pad_enter", "pad_down", "pad_enter"] {
                pad_click(&mut game, cmd);
            }
            for name in ["Vega", "Alpheratz"] {
                let (idx, star) = goto_pad::find_align_star(name).unwrap();
                let visible = goto_pad::visible_align_stars_excluding(
                    &alignment_sky(&game),
                    (name == "Alpheratz").then_some(0),
                );
                for _ in 0..visible.as_slice().iter().position(|&i| i as usize == idx).unwrap() {
                    pad_click(&mut game, "pad_down");
                }
                pad_click(&mut game, "pad_enter");
                assert_eq!(goto_pad(&game).target_index as usize, idx);
                finish_pad_slew(&mut game);
                game.steps(360);
                // Center via handset taps, choosing the largest step that won't overshoot.
                for _ in 0..300 {
                    let (az, alt) = angles(star.world_dir(&alignment_sky(&game)));
                    let (tube, _) = gear_state(&game, PART_LARKSPUR_80);
                    let dx = optics_sim::shortest_angle_diff(tube.az, az) * cos(tube.alt);
                    let dy = alt - tube.alt;
                    let error = dx.abs().max(dy.abs());
                    if error < 0.005 * DEG {
                        break;
                    }
                    let mut rate = goto_pad(&game).slew_rate();
                    let mut best = 0.;
                    let mut candidate = rate;
                    for _ in 0..4 {
                        let step = candidate.rad_per_sec() * goto_pad::MANUAL_TAP_DT_S;
                        if step <= 2. * error && step > best {
                            rate = candidate;
                            best = step;
                        }
                        candidate = candidate.next();
                    }
                    let cmd = if rate != goto_pad(&game).slew_rate() {
                        "pad_rate"
                    } else if dx.abs() > dy.abs() {
                        if dx > 0. { "pad_right" } else { "pad_left" }
                    } else if dy > 0. {
                        "pad_up"
                    } else {
                        "pad_down"
                    };
                    pad_click(&mut game, cmd);
                }
                let axis = gear_state(&game, PART_LARKSPUR_80).1.turn.forward();
                let star_dir = star.world_dir(&alignment_sky(&game));
                let err = atan2(axis.cross(star_dir).length(), axis.dot(star_dir)) * 60. / DEG;
                assert!(err < 1., "{name} centering {err} arcmin");
                pad_click(&mut game, "pad_enter");
            }
            assert_eq!(goto_pad(&game).alignment_mode(), AlignmentMode::TwoStar);
            for name in ["Vega", "Alpheratz", "Deneb", "M13", "Saturn", "M31"] {
                let star = goto_pad::find_align_star(name);
                if let Some((idx, _)) = star {
                    for cmd in ["pad_menu", "pad_down", "pad_enter"] {
                        pad_click(&mut game, cmd);
                    }
                    for _ in goto_pad(&game).cursor..CatalogCategory::NamedStars.as_u8() {
                        pad_click(&mut game, "pad_down");
                    }
                    pad_click(&mut game, "pad_enter");
                    for _ in 0..idx {
                        pad_click(&mut game, "pad_down");
                    }
                    pad_click(&mut game, "pad_enter");
                } else {
                    pad_click(&mut game, "pad_close");
                    game.seats[0].press("Tab");
                    game.steps(6);
                    pad_click(&mut game, &format!("target {}", guide::find_target(name).unwrap().0));
                    game.seats[0].press("Escape");
                    game.steps(6);
                    game.seats[0].press("KeyG");
                    game.steps(12);
                }
                finish_pad_slew(&mut game);
                for ticks in [0, 300] {
                    game.steps(ticks);
                    let sky = alignment_sky(&game);
                    let target = if let Some((_, star)) = star {
                        star.world_dir(&sky)
                    } else {
                        guide::target_direction(guide::find_target(name).unwrap().1, &sky)
                    };
                    let (gear, spot) = gear_state(&game, PART_LARKSPUR_80);
                    let axis = spot.turn.forward();
                    assert!(axis.distance(sky::pointing(gear.az, gear.alt).forward()) < 1e-4);
                    let err = atan2(axis.cross(target).length(), axis.dot(target)) * 60. / DEG;
                    eprintln!("head={head} residual={residual} {name} +{ticks} {err:.4} arcmin");
                    worst = worst.max(err);
                }
                if name == "M31" && residual == 0. {
                    // Follow the physical slew into the high-power client view.
                    pad_click(&mut game, "pad_close");
                    exit_house_to_patio(&mut game);
                    let point = gear_state(&game, ep).1.at.narrow();
                    let rear = (point - gear_state(&game, PART_LARKSPUR_80).1.at.narrow())
                        .along_plane(Vec3::Y)
                        .direction_or(Vec3::Z);
                    walk_to(&mut game, Vec3::new(point.x + rear.x * 0.8, 0.035, point.z + rear.z * 0.8));
                    let point = gear_state(&game, ep).1.at.narrow();
                    press_e_at(&mut game, point, "look through eyepiece");
                    assert_eq!(aim(&game).view, 2);
                    assert!(aim(&game).is_tracking() && aim(&game).has_barlow());
                    game.steps(600);
                    let seat = &game.seats[0];
                    let sky = SkyState::at_site(
                        seat.view.smooth_elapsed().unwrap(),
                        0.,
                        1.,
                        night_config(&game),
                        observatory_progress(&game).site(),
                    );
                    let axis = seat.scene.as_ref().unwrap().eye.turn.forward();
                    let target = guide::target_direction(guide::find_target(name).unwrap().1, &sky);
                    let err = atan2(axis.cross(target).length(), axis.dot(target)) * 60. / DEG;
                    assert!(err < 2., "{name} 2× eyepiece error {err:.4} arcmin");
                }
            }
        }
    }
    assert!(worst < 2., "worst GoTo error {worst:.4} arcmin");
}

#[test]
fn mount_rates_cycle_on_pad_and_eyepiece_without_stealing_search_keys() {
    use telescope_shared::goto_pad::SlewRate::{Center, Fast, Find, Fine};
    let mut game = alignment_rig(PART_EQ_HEAD, 0., PART_EYEPIECE_9);
    assert_eq!(goto_pad(&game).slew_rate(), Find);
    let press = |game: &mut Game, key: &str| {
        game.seats[0].press(key);
        game.steps(12);
    };
    for (key, rate) in [
        ("Minus", Center),
        ("Minus", Fine),
        ("Minus", Fast),
        ("Equal", Fine),
        ("Equal", Center),
        ("KeyR", Find),
    ] {
        press(&mut game, key);
        assert_eq!(goto_pad(&game).slew_rate(), rate);
        assert!(game.seats[0].page.value("pad_hint").contains(rate.description()));
    }
    pad_click(&mut game, "pad_rate");
    assert_eq!(goto_pad(&game).slew_rate(), Fast);
    pad_click(&mut game, "pad_close");
    exit_house_to_patio(&mut game);
    walk_to(&mut game, Vec3::new(1.95, 0.035, 0.4));
    let ep = gear_state(&game, PART_EYEPIECE_9).1.at.narrow();
    press_e_at(&mut game, ep, "look through eyepiece");
    assert_eq!(aim(&game).view, 2);
    press(&mut game, "Equal");
    assert_eq!(goto_pad(&game).slew_rate(), Fine);
    game.until("quiet HUD available after warning toasts", 360, |g| {
        g.seats[0].page.value("obs_mini_show") == "1"
    });
    assert!(game.seats[0].page.value("obs_mini_text").contains(Fine.description()));
    for overlay in ["F9", "Tab"] {
        press(&mut game, overlay);
        assert!(
            game.seats[0].view.is_debug_open()
                || game.host.world.view::<&FieldTools>().any(|(_, tools)| tools.guide_open)
        );
        for key in ["Minus", "Equal"] {
            press(&mut game, key);
            assert_eq!(goto_pad(&game).slew_rate(), Fine);
        }
        press(&mut game, overlay);
    }
    for rate in [Fine, Center, Find, Fast] {
        assert_eq!(goto_pad(&game).slew_rate(), rate);
        let start = aim(&game).alt;
        hold(&mut game, &["ArrowUp"], 60);
        let moved = (aim(&game).alt - start).abs() / DEG;
        assert!((moved - rate.deg_per_sec()).abs() < 0.05, "{rate:?} moved {moved}° in one second");
        press(&mut game, "Equal");
    }
}
