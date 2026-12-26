//! End-to-end integration tests using real player controls only. No state edits or teleports.
use das_forces::Moving;
use das_game::Lamp;
use das_math::{Vec3, atan2};
use das_movement::Walker;
use das_physics::{Form, Space, What, layer};
use das_place::Spot;
use das_render::{Card, MeshId, Packed, PuffKind, SkinNumber, named};
use das_try::Play;
use std::{collections::BTreeMap, io::Read, sync::Arc};
use telescope_client::TelescopeView;
use telescope_server::TelescopeRules;
use telescope_shared::{
    Aim,
    house_state::{
        DOOR_BACK_L, DOOR_BACK_R, DOOR_SHED_L, DOOR_SHED_R, HouseDoors, HouseLights, HouseToys, LIGHT_ALL,
        LIGHT_LIVING, LIGHT_PORCH, LIGHT_STRINGS, PLAYER_SPAWN, SHED_RED, SHED_WHITE,
    },
    items::{
        self, BEARING_HEIGHT, GearItem, PART_BIG_TUB_8, PART_DOB_BASE, PART_EYEPIECE_9, PART_EYEPIECE_32,
        PART_FINDER_850, STATE_CARRIED, STATE_FITTED, STATE_HOME, STATE_LOOSE,
    },
    sky::{DEG, Optic},
    yard::{
        DOORS as YARD_DOORS, SHED_BASE, SHED_SWITCH, SWITCHES as YARD_SWITCHES, TOYS as YARD_TOYS, door_solid,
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
    let delta = at - body.at.narrow() - Vec3::Y * 1.65;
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
    let middle = Spot { at: feet.at + (Vec3::Y * 0.9).wide(), ..feet };
    space.touching(world, Form::capsule(0.35, 1.8), &middle, 0., What::layers(layer::SOLID)).is_empty()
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
    press_e_at(&mut game, items::spec(PART_EYEPIECE_32).home_at, "pick up 32 mm eyepiece");
    assert_eq!(gear_state(&game, PART_EYEPIECE_32).0.state, STATE_CARRIED);
    assert_eq!(gear_state(&game, PART_DOB_BASE).0.state, STATE_HOME);
    assert_eq!(gear_state(&game, PART_BIG_TUB_8).0.state, STATE_HOME);

    // Walk onto patio; prompt shows Q drop; press Q to drop via das_forces rigid-body physics.
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, Vec3::new(0.0, 0.035, 0.6));
    face(&mut game, Vec3::new(0.0, 1.2, -1.2));
    assert!(game.seats[0].page.value("prompt").contains("Q drop 32 mm eyepiece"));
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
    press_e_at(&mut game, loose_at, "pick up 32 mm eyepiece");
    assert_eq!(gear_state(&game, PART_EYEPIECE_32).0.state, STATE_CARRIED);

    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(9.2, 0.045, -1.73));
    press_e_at(&mut game, items::spec(PART_EYEPIECE_32).home_at, "put 32 mm eyepiece back");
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
    press_e_at(&mut game, SHED_BASE + Vec3::Y * 0.35, "pick up Dobsonian rocker base");
    assert_eq!(gear_state(&game, PART_DOB_BASE).0.state, STATE_CARRIED);

    // 2. Carry out onto a custom spot on the stone patio and set upright.
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, Vec3::new(-0.8, 0.035, 1.4));
    let place_target = Vec3::new(-0.8, 0.035, 0.1);
    press_e_at(&mut game, place_target, "set down Dobsonian rocker base");
    let (base_item, base_spot) = gear_state(&game, PART_DOB_BASE);
    assert_eq!(base_item.state, STATE_FITTED);
    let base_at = base_spot.at.narrow();
    assert!(base_at.distance(place_target) < 0.25, "placed at {base_at:?}");

    // 3. Pick up Big Tub 8 from workbench cradles and fit onto our placed DobBase.
    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(9.2, 0.045, -0.7));
    press_e_at(&mut game, items::spec(PART_BIG_TUB_8).home_at, "pick up Big Tub 8");
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, base_at + Vec3::new(1.1, 0.0, 0.0));
    press_e_at(&mut game, base_at + Vec3::Y * 0.35, "fit Big Tub 8");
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

    // 5. Pick up 32 mm eyepiece and insert into Big Tub 8.
    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(9.2, 0.045, -1.73));
    press_e_at(&mut game, items::spec(PART_EYEPIECE_32).home_at, "pick up 32 mm eyepiece");
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, base_at + Vec3::new(1.1, 0.0, 0.0));
    press_e_at(&mut game, bearing, "insert 32 mm eyepiece");
    assert_eq!(gear_state(&game, PART_EYEPIECE_32).0.state, STATE_FITTED);

    // 6. Observe through assembled telescope at our custom placed base position!
    press_e_at(&mut game, bearing, "look through telescope");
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
    press_x_at(&mut game, e32_at, "X take out 32 mm eyepiece");
    assert_eq!(gear_state(&game, PART_EYEPIECE_32).0.state, STATE_CARRIED);

    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(9.2, 0.045, -1.73));
    press_e_at(&mut game, items::spec(PART_EYEPIECE_32).home_at, "put 32 mm eyepiece back");
    assert_eq!(gear_state(&game, PART_EYEPIECE_32).0.state, STATE_HOME);

    press_e_at(&mut game, items::spec(PART_EYEPIECE_9).home_at, "pick up 9 mm eyepiece");
    assert_eq!(gear_state(&game, PART_EYEPIECE_9).0.state, STATE_CARRIED);
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, base_at + Vec3::new(1.1, 0.0, 0.0));
    press_e_at(&mut game, bearing, "insert 9 mm eyepiece");
    assert_eq!(gear_state(&game, PART_EYEPIECE_9).0.state, STATE_FITTED);

    // Observe at 133× through 9 mm planetary eyepiece and focus to 19.0 mm!
    press_e_at(&mut game, bearing, "look through telescope");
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
    press_x_at(&mut game, e9_at, "X take out 9 mm eyepiece");
    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(9.2, 0.045, -1.95));
    press_e_at(&mut game, items::spec(PART_EYEPIECE_9).home_at, "put 9 mm eyepiece back");

    walk_shed_to_patio(&mut game);
    let finder_at = gear_state(&game, PART_FINDER_850).1.at.narrow();
    walk_to(&mut game, Vec3::new(finder_at.x + 0.7, 0.035, finder_at.z + 0.5));
    press_x_at(&mut game, finder_at, "X take off 8×50 finder");
    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(9.2, 0.045, -1.9));
    press_e_at(&mut game, items::spec(PART_FINDER_850).home_at, "put 8×50 finder back");

    walk_shed_to_patio(&mut game);
    walk_to(&mut game, base_at + Vec3::new(1.1, 0.0, 0.0));
    press_x_at(&mut game, bearing, "X lift Big Tub 8 off base");
    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(9.2, 0.045, -0.7));
    press_e_at(&mut game, items::spec(PART_BIG_TUB_8).home_at, "put Big Tub 8 back");

    walk_shed_to_patio(&mut game);
    walk_to(&mut game, base_at + Vec3::new(1.1, 0.0, 0.0));
    press_x_at(&mut game, base_at + Vec3::Y * 0.35, "pick up Dobsonian rocker base");
    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(7.4, 0.045, -0.55));
    press_e_at(&mut game, SHED_BASE, "put Dobsonian rocker base back");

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

    // Looking up at empty ceiling clears all highlights and prompt.
    face(&mut game, Vec3::new(4.14, 2.9, -11.4));
    assert_eq!(game.seats[0].page.value("prompt"), "");
    assert!(game.seats[0].scene.as_ref().unwrap().bodies.iter().all(|b| b.highlight == Vec3::ZERO));
    assert!(game.seats[0].scene.as_ref().unwrap().items.is_empty());

    // Walk outside, verify night clock advances at 12×, and KeyN toggles constellation lines.
    exit_house_to_patio(&mut game);
    let start_t = lights(&game).elapsed;
    game.steps(60);
    assert!(lights(&game).elapsed > start_t + 10.0);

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
    press_e_at(&mut game, SHED_BASE + Vec3::Y * 0.35, "pick up Dobsonian rocker base");
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, Vec3::new(0.0, 0.035, 1.3));
    press_e_at(&mut game, Vec3::new(0.0, 0.035, 0.0), "set down Dobsonian rocker base");
    let base_at = gear_state(&game, PART_DOB_BASE).1.at.narrow();

    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(9.2, 0.045, -0.7));
    press_e_at(&mut game, items::spec(PART_BIG_TUB_8).home_at, "pick up Big Tub 8");
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, base_at + Vec3::new(1.1, 0.0, 0.0));
    press_e_at(&mut game, base_at + Vec3::Y * 0.35, "fit Big Tub 8");
    let bearing = gear_state(&game, PART_BIG_TUB_8).1.at.narrow();

    walk_patio_to_shed(&mut game);
    walk_to(&mut game, Vec3::new(9.2, 0.045, -1.9));
    press_e_at(&mut game, items::spec(PART_FINDER_850).home_at, "pick up 8×50 finder");
    walk_shed_to_patio(&mut game);
    walk_to(&mut game, base_at + Vec3::new(1.1, 0.0, 0.0));
    press_e_at(&mut game, bearing, "attach 8×50 finder");

    // Stand close beside the base, observe, slew tube 100°, then press Q to step away safely.
    walk_to(&mut game, base_at + Vec3::new(0.72, 0.0, 0.0));
    press_e_at(&mut game, bearing, "look through telescope");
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
