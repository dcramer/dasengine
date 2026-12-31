//! Real replication, physical targeting and rendered mesh coordinates in a sparse yard.
use das_math::Vec3;
use das_render::{PuffKind, named};
use std::io::Read;
use telescope_shared::{
    GuideCommand as Cmd, IssuedCommand,
    items::{self, GearItem},
    story::*,
};
#[allow(dead_code, unused_imports)]
mod support;
use support::*;

fn issue(game: &mut Game, command: Cmd) {
    let player = game.seats[0].session.me;
    game.host.world.tell(IssuedCommand { player, command: Cmd::from_packed(command.pack()) });
    game.steps(10);
}

fn laser_x(game: &Game) -> f32 {
    let scene = game.seats[0].scene.as_ref().unwrap();
    let laser = scene.bodies.iter().find(|b| b.id == named("workshop_laser", 0)).unwrap();
    let dot = scene
        .puffs
        .iter()
        .find(|p| p.kind == PuffKind::Point && p.color == Vec3::new(1., 0.06, 0.04))
        .unwrap();
    let normal = laser.turn.turn(Vec3::Y - Vec3::Z);
    assert!(normal.dot(-dot.at) > 0., "return face must be visible from the knobs");
    let local = laser.turn.inverse().turn(dot.at - laser.at) - items::LASER_COLLIMATOR_TARGET_CENTER;
    let tube = game.host.world.only::<Customer>().unwrap();
    let [x, y] = game.host.world.get::<TubeCondition>(tube).unwrap().laser_hits().bullseye_face_mm;
    assert!((local.x * 1000. - x).abs() < 0.01);
    assert!(((local.y + local.z) * std::f32::consts::FRAC_1_SQRT_2 * 1000. + y).abs() < 0.01);
    local.x
}

#[test]
fn sparse_yard_and_independent_bench_knobs_move_the_actual_laser_dot() {
    let mut game = Game::new(1);
    game.steps(20);
    let seat = &mut game.seats[0];
    let mut card = TestCard { skins: 0, next: 0, made: &mut seat.made };
    for (pack, bytes) in [
        (seat.view.gear_pack(), &include_bytes!("../assets/gear.pack")[..]),
        (seat.view.workshop_pack(), &include_bytes!("../assets/workshop.pack")[..]),
    ] {
        let mut data = Vec::new();
        flate2::read::GzDecoder::new(bytes).read_to_end(&mut data).unwrap();
        pack.more(&data).unwrap();
        while pack.take_one(&mut card).unwrap() {}
    }
    issue(&mut game, Cmd::StartStory);
    let w = game.seats[0].world();
    let (_, c) = campaign(w).unwrap();
    assert_eq!(c.mailbox_state, UNREAD);
    assert_eq!(w.view::<&GearItem>().count(), 5);
    let personal = items::find_kind(w, items::PART_BIG_TUB_8).unwrap();
    for cmd in [
        Cmd::CheckMailbox,
        Cmd::AcceptMission,
        Cmd::AcceptMission,
        Cmd::WaitMinutes(0),
        Cmd::WaitMinutes(60),
        Cmd::SetFilter(1),
        Cmd::OpenPad,
        Cmd::OpenWorkbench,
        Cmd::ToggleGoto,
        Cmd::SetNightPreset(2),
        Cmd::RunPatioStarTest,
        Cmd::CollectRepairPayout,
    ] {
        issue(&mut game, cmd);
    }
    let w = game.seats[0].world();
    assert_eq!(w.view::<&GearItem>().count(), 6);
    let tube = w.only::<Customer>().unwrap();
    assert_ne!(personal, tube);
    assert_eq!(w.get::<Customer>(tube).unwrap().state, 0);
    assert!(!rig_optics(&game).goto_plugged);
    assert_eq!(aim(&game).view, 0);
    assert_eq!(lights(&game).elapsed, 0.);
    assert_eq!(campaign(w).unwrap().1.cash, 0);
    let scene = game.seats[0].scene.as_ref().unwrap();
    for id in [named("customer_dob", tube.to_bits()), named("equipment", 0)] {
        assert_eq!(scene.bodies.iter().filter(|b| b.id == id).count(), 1);
    }
    assert!(!scene.bodies.iter().any(|b| b.id == named("workshop_tube", 0)));
    exit_house_to_patio(&mut game);
    for (x, z) in [(4.5, -0.7), (7.4, -0.7), (9.1, 0.87), (9.55, 0.87)] {
        walk_to(&mut game, Vec3::new(x, 0.045, z));
    }
    for k in 0..3 {
        let knob = items::tube_knob_poses(&game.host.world, tube)[k];
        face(&mut game, knob.head_at + knob.axis * 0.011);
        let start = laser_x(&game);
        let mut last = start;
        for key in ["KeyX", "KeyX", "KeyE", "KeyE"] {
            game.seats[0].press(key);
            game.steps(14);
            let next = laser_x(&game);
            assert!(
                (next - last) * if (key == "KeyE") == (k == 0) { 1. } else { -1. } > 0.0002,
                "knob {k} {key}, {last} to {next}, prompt {:?}",
                game.seats[0].page.value("prompt")
            );
            last = next;
        }
        assert!((last - start).abs() < 1e-6);
    }
    assert_eq!(game.host.world.get::<TubeCondition>(personal).unwrap().error_arcmin(), 0.);
    issue(&mut game, Cmd::SignTag);
    issue(&mut game, Cmd::Sleep);
    let c = campaign(game.seats[0].world()).unwrap().1;
    assert_eq!((c.job_stage, c.evening, c.cash), (ACTIVE, 2, 0));
    // Correct the comeback with the actual rear knobs. Without a trip outside
    // even a centred return earns only base pay.
    for (k, key, turns) in [(0, "KeyX", 6), (1, "KeyE", 4)] {
        let knob = items::tube_knob_poses(&game.host.world, tube)[k];
        face(&mut game, knob.head_at + knob.axis * 0.011);
        for _ in 0..turns {
            game.seats[0].press(key);
            game.steps(14);
        }
    }
    assert!(laser_x(&game).abs() < 0.00001);
    issue(&mut game, Cmd::SignTag);
    issue(&mut game, Cmd::Sleep);
    let w = game.seats[0].world();
    assert!(w.only::<Customer>().is_none());
    assert_eq!(campaign(w).unwrap().1.cash, 180);
    issue(&mut game, Cmd::OrderItem(items::PART_EYEPIECE_13 as u8));
    issue(&mut game, Cmd::Sleep);
    issue(&mut game, Cmd::OpenParcel);
    let w = game.seats[0].world();
    assert_eq!(campaign(w).unwrap().1.cash, 105);
    assert!(items::find_kind(w, items::PART_EYEPIECE_13).is_some());
    issue(&mut game, Cmd::BeginAgain);
    assert_eq!(game.seats[0].world().view::<&GearItem>().count(), 5);
}
