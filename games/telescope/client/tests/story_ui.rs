//! A complete owner session. Use the page actions and physical keys, including for the repair.
#[allow(dead_code, unused_imports)]
mod support;
use das_math::{Vec3, cos};
use das_place::Spot;
use das_render::named;
use std::io::Read;
use support::*;
use telescope_shared::{VIEW_GRAB, goto_pad::ALIGN_STARS, items::*, optics_sim, sky, story::*};

fn key(g: &mut Game, code: &str) {
    g.seats[0].press(code);
    g.steps(14);
}

fn walk(g: &mut Game, route: &[(f32, f32)]) {
    for &(x, z) in route {
        walk_to(g, Vec3::new(x, 0., z));
    }
}

fn check_mail(g: &mut Game) {
    press_e_at(g, MAILBOX + Vec3::new(-0.3, 1.22, 0.), "Check mailbox");
    g.steps(64);
    assert_eq!(g.seats[0].page.value("paper"), "mail");
    assert_eq!(campaign(g.seats[0].world()).unwrap().1.mailbox_state, 0);
}

fn sleep(g: &mut Game) {
    walk(
        g,
        &[
            (7., -0.7),
            (4.8, -0.7),
            (4.6, 0.5),
            (2.8, 0.5),
            (0., -0.7),
            (-0.64, -5.5),
            (-1., -6.65),
            (-1., -8.5),
            (-1., -11.2),
            (-1.8, -12.),
            (-3.21, -13.45),
            (-3.21, -14.75),
            (-4.65, -16.),
        ],
    );
    press_e_at(g, Vec3::new(-6., 1., -16.), "Sleep");
    ask_ui(g, "story_sleep");
    assert_eq!(g.seats[0].page.value("paper"), "dusk");
    g.steps(94);
    assert_eq!(g.seats[0].page.value("paper"), "");
    walk(
        g,
        &[
            (-3.21, -14.75),
            (-3.21, -13.45),
            (-1.8, -12.),
            (-1., -11.2),
            (-1., -8.5),
            (-1., -6.65),
            (-0.64, -5.5),
        ],
    );
}

fn bench(g: &mut Game) {
    walk(g, &[(0., -0.7), (2.8, 0.5), (4.6, 0.5), (4.8, -0.7), (7., -0.7), (9.55, -0.8)]);
}

fn use_at(g: &mut Game, point: Vec3) {
    face(g, point);
    key(g, "KeyE");
}

fn fetch(g: &mut Game, kind: u32, x: f32, z: f32) {
    walk(g, &[(7., -0.7), (x, z)]);
    let part = spec(kind);
    use_at(g, part.home_at + part.home_turn.turn(part.middle));
    assert_eq!(gear_state(g, kind).0.state, STATE_CARRIED);
    walk(g, &[(7., -0.7), (4.7, -0.7)]);
}

fn vega(g: &mut Game) {
    for _ in 0..40 {
        let (az, alt) = sky::angles(ALIGN_STARS[0].world_dir(&alignment_sky(g)));
        let a = aim(g);
        let dx = optics_sim::shortest_angle_diff(a.az, az) * cos(a.alt);
        let dy = alt - a.alt;
        if dx.abs().max(dy.abs()) < 0.0001 {
            break;
        }
        g.seats[0].turn(-dx.clamp(-0.22, 0.22), dy.clamp(-0.22, 0.22));
        g.steps(3);
    }
    g.steps(8);
}

#[test]
fn margits_shed_from_letter_to_first_light_with_the_new_eyepiece() {
    let mut game = Game::new(1);
    let g = &mut game;
    g.steps(20);
    let pack = g.seats[0].view.story_pack();
    let mut bytes = Vec::new();
    flate2::read::GzDecoder::new(&include_bytes!("../assets/story_props.pack")[..])
        .read_to_end(&mut bytes)
        .unwrap();
    pack.more(&bytes).unwrap();
    let mut card = TestCard { skins: 0, next: 0, made: &mut g.seats[0].made };
    while pack.take_one(&mut card).unwrap() {}
    let visible = |g: &Game, mesh: &str| {
        g.seats[0].scene.as_ref().unwrap().bodies.iter().any(|b| b.id == named(mesh, 0))
    };
    assert!(!visible(g, "mailbox_post"));
    g.seats[0].view.set_title_open(true);
    ask_ui(g, "start_story");
    assert_eq!(campaign(g.seats[0].world()).unwrap().1.mailbox_state, UNREAD);
    for mesh in ["mailbox_post", "mailbox_flag", "mailbox_door", "mail_envelope", "workbench_clipboard"] {
        assert!(visible(g, mesh), "{mesh}");
    }
    exit_house_to_patio(g);
    walk(g, &[(-0.5, -4.95)]);
    check_mail(g);
    assert!(!visible(g, "mail_envelope"));
    assert_eq!(g.seats[0].page.value("mail_body"), LETTER);
    let before = g.seats[0].spot();
    g.seats[0].hold(&["KeyW", "Tab", "KeyE"]);
    g.seats[0].turn(0.5, 0.5);
    g.steps(15);
    g.seats[0].hold(&[]);
    assert_eq!(before.at, g.seats[0].spot().at);
    assert_eq!(before.turn, g.seats[0].spot().turn);
    assert_eq!(g.seats[0].page.value("guide"), "");
    ask_ui(g, "story_archive");
    assert_eq!(g.seats[0].page.value("paper"), "archive");
    ask_ui(g, "story_mail");
    ask_ui(g, "story_accept");
    let tube = g.host.world.only::<Customer>().unwrap();
    let tube_at = |g: &Game| *g.host.world.get::<Spot>(tube).unwrap();
    walk(g, &[(0., -0.7), (4.5, -0.7), (7.4, -0.7), (9.1, 0.87), (9.55, 0.87)]);
    walk(g, &[(9.55, -0.96)]);
    press_e_at(g, Vec3::new(10.19, 0.87, -1.04), "Read clipboard");
    assert_eq!(g.seats[0].page.value("checks").matches('✓').count(), 0);
    assert_eq!(g.seats[0].page.value("loan_laser"), "Remove laser");
    ask_ui(g, "story_insert");
    assert_eq!(g.seats[0].page.value("loan_laser"), "Insert laser");
    ask_ui(g, "story_insert");
    ask_ui(g, "story_power");
    assert_eq!(g.seats[0].page.value("loan_power"), "Switch off");
    key(g, "Escape");
    walk(g, &[(9.55, 0.87)]);
    for (k, code, turns) in [(0, "KeyX", 6), (1, "KeyE", 4)] {
        let knob = tube_knob_poses(&g.host.world, tube)[k];
        face(g, knob.head_at + knob.axis * 0.011);
        for _ in 0..turns {
            key(g, code)
        }
    }
    assert!(g.host.world.get::<TubeCondition>(tube).unwrap().error_arcmin() < 0.01);
    fetch(g, PART_DOB_BASE, 7.4, -0.55);
    press_e_at(g, Vec3::new(3.82, 0.02, -0.7), "set down");
    walk(g, &[(7., -0.7), (9.5, 0.4)]);
    use_at(g, tube_at(g).at.narrow());
    assert_eq!(carried_item(&g.host.world, g.seats[0].session.me), Some(tube));
    walk(g, &[(7., -0.7), (4.7, -0.7)]);
    use_at(g, gear_state(g, PART_DOB_BASE).1.at.narrow() + Vec3::Y * 0.3);
    assert_eq!(mounted_dob(&g.host.world), Some(tube));
    use_at(g, tube_at(g).at.narrow());
    assert_eq!(aim(g).view, VIEW_GRAB);
    vega(g);
    key(g, "KeyQ");
    press_e_at(g, front_aperture(&tube_at(g)), "take off dust cap");
    fetch(g, PART_EYEPIECE_9, 9.62, -2.28);
    use_at(g, tube_at(g).at.narrow());
    assert!(fitted_eyepiece(&g.host.world, tube).is_some());
    use_at(g, gear_state(g, PART_EYEPIECE_9).1.at.narrow());
    if aim(g).view == VIEW_GRAB {
        key(g, "KeyE")
    }
    assert_eq!(aim(g).view, 2);
    vega(g);
    for (offset, expected) in [(1., 1), (0., REFOCUSED | 1)] {
        g.seats[0].controls.wheel = (best_focus_mm(PART_EYEPIECE_9) + offset - aim(g).focus_mm) * 2.;
        g.steps(16);
        assert_eq!(g.seats[0].world().get_or_default::<Customer>(tube).state, expected);
    }
    key(g, "KeyQ");
    walk(g, &[(7., -0.7), (9.55, -0.96)]);
    press_e_at(g, Vec3::new(10.19, 0.87, -1.04), "Read clipboard");
    assert_eq!(g.seats[0].page.value("checks").matches('✓').count(), 5);
    assert_eq!(g.seats[0].page.value("ask_hint"), "");
    ask_ui(g, "paper_close");
    ask_ui(g, "guided_assist=1");
    press_e_at(g, Vec3::new(10.19, 0.87, -1.04), "Read clipboard");
    ask_ui(g, "story_hint");
    assert_eq!(g.seats[0].page.value("show_hint"), "1");
    ask_ui(g, "story_sign");
    assert_eq!(campaign(g.seats[0].world()).unwrap().1.job_stage, SIGNED);
    sleep(g);
    check_mail(g);
    assert_eq!(g.seats[0].page.value("cash"), "$240");
    assert!(g.seats[0].world().only::<Customer>().is_none());
    key(g, "Escape");
    bench(g);
    press_e_at(g, Vec3::new(10.16, 0.86, -0.77), "Order slip");
    ask_ui(g, &format!("story_buy {PART_EYEPIECE_13}"));
    assert_eq!(g.seats[0].page.value("cash"), "$165");
    assert!(!visible(g, "delivery_parcel"));
    key(g, "Escape");
    sleep(g);
    bench(g);
    assert!(visible(g, "delivery_parcel"));
    press_e_at(g, Vec3::new(10.156, 0.967, -0.45), "Open parcel");
    let c = campaign(g.seats[0].world()).unwrap().1;
    assert!(!visible(g, "delivery_parcel"));
    assert!(c.owns(PART_EYEPIECE_13));
    assert_eq!(c.parcel, 0);
    // Reuse the rocker after Maya's collection and take the purchase outside.
    fetch(g, PART_BIG_TUB_8, 9.35, -0.7);
    use_at(g, gear_state(g, PART_DOB_BASE).1.at.narrow() + Vec3::Y * 0.3);
    let personal = |g: &Game| gear_state(g, PART_BIG_TUB_8).1;
    assert_eq!(mounted_dob(&g.host.world), Some(gear_entity(g, PART_BIG_TUB_8)));
    use_at(g, personal(g).at.narrow());
    assert_eq!(aim(g).view, VIEW_GRAB);
    vega(g);
    key(g, "KeyQ");
    press_e_at(g, front_aperture(&personal(g)), "take off dust cap");
    walk(g, &[(7., -0.7), (9.55, spec(PART_EYEPIECE_13).home_at.z)]);
    use_at(g, spec(PART_EYEPIECE_13).home_at + spec(PART_EYEPIECE_13).middle);
    assert_eq!(gear_state(g, PART_EYEPIECE_13).0.state, STATE_CARRIED);
    walk(g, &[(7., -0.7), (4.7, -0.7)]);
    use_at(g, personal(g).at.narrow());
    use_at(g, gear_state(g, PART_EYEPIECE_13).1.at.narrow());
    if aim(g).view == VIEW_GRAB {
        key(g, "KeyE")
    }
    assert_eq!(aim(g).view, 2);
    assert_eq!(aim(g).eyepiece, PART_EYEPIECE_13);
    assert!(!aim(g).cap_blocked());
    assert!((aim(g).optic().power() - 1200. / 13.).abs() < 0.01);
}

#[test]
fn reset_needs_confirmation_and_keeps_guided_preference() {
    let mut g = Game::new(1);
    g.steps(20);
    ask_ui(&mut g, "guided_assist=1");
    g.seats[0].view.set_title_open(true);
    ask_ui(&mut g, "start_story");
    let id = campaign(g.seats[0].world()).unwrap().0;
    for confirm in [false, true] {
        key(&mut g, "Escape");
        assert_eq!(g.seats[0].page.value("offer_story"), "");
        ask_ui(&mut g, "begin_again");
        assert_eq!(g.seats[0].page.value("paper"), "reset");
        assert_eq!(campaign(g.seats[0].world()).unwrap().0, id);
        ask_ui(&mut g, if confirm { "story_reset" } else { "paper_close" });
        assert_eq!(campaign(g.seats[0].world()).unwrap().0 != id, confirm);
        assert!(g.seats[0].view.guided_assist());
    }
}
