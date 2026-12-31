//! Real input, replication and scene checks. Start in the living room, walk to
//! the shed and operate the equipment through the same controls as a player.
mod support;
use das_math::{Vec3, atan2, cos, tan};
use das_render::{PuffKind, Scene, named};
use std::io::Read;
use support::*;
use support::{goto_pad, observatory_progress, rig_optics};
use telescope_shared::{
    Aim, VIEW_CAMERA, VIEW_GRAB, WorldTarget,
    goto_pad::{self, AlignmentMode, PadNotice},
    guide, inspect_target,
    items::{self, *},
    optics_sim,
    sky::{self, DEG},
};

const TUBES: [u32; 4] = [PART_BIG_TUB_8, PART_LARKSPUR_80, PART_BURROW_127, PART_MERIDIAN_8];
const EYES: [(u32, f32, f32); 6] = [
    (PART_EYEPIECE_32, 32., 50.),
    (PART_EYEPIECE_9, 9., 60.),
    (PART_EYEPIECE_40, 40., 46.),
    (PART_EYEPIECE_20, 20., 52.),
    (PART_EYEPIECE_13, 13., 82.),
    (PART_EYEPIECE_6, 6., 58.),
];
const STAND: Vec3 = Vec3::new(4.7, 0.02, -0.7);
const AISLE: Vec3 = Vec3::new(8.2, 0.045, -0.5);

fn key(g: &mut Game, button: &str) {
    g.seats[0].press(button);
    g.steps(12);
}

fn scene(g: &Game) -> &Scene {
    g.seats[0].scene.as_ref().unwrap()
}

fn at(g: &Game, kind: u32) -> Vec3 {
    let (_, spot) = gear_state(g, kind);
    spot.at.narrow() + spot.turn.turn(spec(kind).middle)
}

fn shelf(g: &mut Game, kind: u32) {
    let (x, z) = match kind {
        PART_DOB_BASE => (7.4, -0.55),
        PART_TRIPOD => (8.55, -0.1),
        PART_EQ_HEAD => (8.35, -0.75),
        PART_CW5 => (8.85, 0.15),
        PART_BIG_TUB_8 => (9.35, -0.7),
        PART_BURROW_127 => (7.8, 0.45),
        PART_HARMONIC_HEAD | PART_ALTAZ_HEAD => (6.9, -1.75),
        PART_HAND_PAD => (7.05, 0.42),
        PART_FILTER_UHC | PART_FILTER_MOON => (9.60, -1.82),
        PART_EYEPIECE_6 => (9.65, -1.90),
        PART_BARLOW_2X => (9.65, -1.95),
        PART_LARKSPUR_80 => (9.35, 0.93),
        PART_MERIDIAN_8 => (9.45, 0.45),
        PART_CMOS_CAMERA | PART_STAR_DIAGONAL => (9.5, 0.35),
        _ => (9.62, spec(kind).home_at.z),
    };
    walk_to(g, Vec3::new(7., 0.045, -0.7));
    if x > 7.6 {
        walk_to(g, AISLE);
    }
    walk_to(g, Vec3::new(x, 0.045, z));
    let part = spec(kind);
    face(g, part.home_at + part.home_turn.turn(part.middle));
    let prompt = g.seats[0].page.value("prompt").to_owned();
    let state = gear_state(g, kind).0.state;
    key(g, "KeyE");
    assert_eq!(
        gear_state(g, kind).0.state,
        if state == STATE_HOME { STATE_CARRIED } else { STATE_HOME },
        "{} {prompt}",
        part.id
    );
    if x > 7.6 {
        walk_to(g, AISLE);
    }
    walk_to(g, Vec3::new(7., 0.045, -0.7));
    walk_to(g, STAND);
}

fn fit(g: &mut Game, kind: u32, parent: u32) {
    shelf(g, kind);
    if is_filter(kind) && at(g, parent).x < 3.8 {
        walk_to(g, Vec3::new(4.6, 0.03, 0.28));
        walk_to(g, Vec3::new(3.65, 0.03, 0.28));
    }
    face(g, at(g, parent));
    let prompt = g.seats[0].page.value("prompt").to_owned();
    key(g, "KeyE");
    let gear = gear_state(g, kind).0;
    assert_eq!(gear.state, STATE_FITTED, "{} {prompt}", spec(kind).id);
    assert_eq!(gear.parent, gear_entity(g, parent));
}

fn rig(tube: u32, head: u32) -> Game {
    let mut g = Game::new(1);
    g.seats[0].controls.aspect = 16. / 9.;
    g.steps(16);
    exit_house_to_patio(&mut g);
    walk_to(&mut g, STAND);
    let base = if tube == PART_BIG_TUB_8 { PART_DOB_BASE } else { PART_TRIPOD };
    shelf(&mut g, base);
    press_e_at(&mut g, Vec3::new(3.82, 0.02, -0.7), "set down");
    assert_eq!(gear_state(&g, base).0.state, STATE_FITTED);
    if base == PART_TRIPOD {
        fit(&mut g, head, base);
        if head == PART_EQ_HEAD {
            fit(&mut g, PART_CW5, head);
        }
        fit(&mut g, tube, head);
    } else {
        fit(&mut g, tube, base);
        let tube_at = at(&g, tube);
        face(&mut g, tube_at);
        key(&mut g, "KeyE");
        assert_eq!(aim(&g).view, VIEW_GRAB);
        steer(&mut g, 60. * DEG, 45. * DEG);
        key(&mut g, "KeyQ");
    }
    g
}

fn steer(g: &mut Game, az: f32, alt: f32) {
    for _ in 0..24 {
        let a = aim(g);
        let dx = optics_sim::shortest_angle_diff(a.az, az) * cos(a.alt);
        let dy = alt - a.alt;
        if dx.abs().max(dy.abs()) < 1e-5 {
            break;
        }
        g.seats[0].turn(-dx.clamp(-0.22, 0.22), dy.clamp(-0.22, 0.22));
        g.steps(3);
    }
    g.steps(10);
}

fn face_accessory(g: &mut Game, kind: u32) {
    face(g, at(g, kind));
    if matches!(
        inspect_target(g.seats[0].world(), g.seats[0].session.me).primary,
        Some(WorldTarget::Fastener(_))
    ) {
        walk_to(g, STAND + Vec3::Z * 0.48);
        face(g, at(g, kind));
    }
}

fn remove(g: &mut Game, kind: u32) {
    face_accessory(g, kind);
    let prompt = g.seats[0].page.value("prompt").to_owned();
    key(g, "KeyX");
    assert_eq!(gear_state(g, kind).0.state, STATE_CARRIED, "remove {} {prompt}", spec(kind).id);
    if g.seats[0].spot().at.x < 4.3 {
        walk_to(g, Vec3::new(4.6, 0.03, 0.28));
    }
    shelf(g, kind);
}

fn enter(g: &mut Game, ep: u32) {
    face_accessory(g, ep);
    let prompt = g.seats[0].page.value("prompt").to_owned();
    key(g, "KeyE");
    if matches!(aim(g).view, 1 | VIEW_GRAB) {
        key(g, "KeyE");
    }
    assert_eq!(aim(g).view, if ep == PART_CMOS_CAMERA { VIEW_CAMERA } else { 2 }, "{} {prompt}", spec(ep).id);
}

fn focus(g: &mut Game, mm: f32) {
    g.seats[0].controls.wheel = (mm - aim(g).focus_mm) * 2.;
    g.steps(16);
    assert!((aim(g).focus_mm - mm).abs() < 0.001, "{} vs {mm}", aim(g).focus_mm);
}

fn check_train(g: &Game, tube: u32, barlow: bool, diag: bool) {
    let a = aim(g);
    assert!(!a.cap_blocked());
    assert_eq!((a.tube_kind(), a.has_barlow(), a.has_diagonal()), (tube, barlow, diag));
    let host = g.host.world.get::<Aim>(g.seats[0].session.me).unwrap();
    assert_eq!(host.optic(), a.optic());
    let fl = match tube {
        PART_BIG_TUB_8 => 1200.,
        PART_LARKSPUR_80 => 600.,
        PART_BURROW_127 => 1500.,
        PART_MERIDIAN_8 => 2032.,
        _ => unreachable!(),
    } * if barlow { 2. } else { 1. };
    let (power, field) = if a.is_camera() {
        (tan(31. * DEG) * fl / 7., 2. * atan2(7., fl))
    } else {
        let (_, mm, afov) = EYES.iter().find(|row| row.0 == a.eyepiece).unwrap();
        (fl / mm, afov * DEG * mm / fl)
    };
    assert!((a.optic().power() / power - 1.).abs() < 0.0001);
    assert!((a.optic().field() / field - 1.).abs() < 0.0001);
    let projection = (2. * atan2(tan(31. * DEG), power)).max(field);
    assert!((scene(g).eye.field_of_view - projection).abs() < 1e-7);
    assert!(scene(g).eye.field_of_view >= field - 1e-7);
}

fn visual(tube: u32) {
    let mut g = rig(tube, PART_ALTAZ_HEAD);
    if tube == PART_BIG_TUB_8 {
        uncap(&mut g);
    }
    let mut rows = 0;
    // Change one accessory at a time. The Newtonian has no diagonal socket.
    for (barlow, diag) in [(false, false), (true, false), (true, true), (false, true)] {
        if diag && tube == PART_BIG_TUB_8 {
            continue;
        }
        if barlow && !diag {
            fit(&mut g, PART_BARLOW_2X, tube);
        }
        if barlow && diag {
            fit(&mut g, PART_STAR_DIAGONAL, tube);
        }
        if !barlow && diag {
            remove(&mut g, PART_BARLOW_2X);
        }
        for (ep, _, _) in EYES {
            fit(&mut g, ep, tube);
            for filter in [None, Some(PART_FILTER_MOON), Some(PART_FILTER_UHC)] {
                if let Some(f) = filter {
                    fit(&mut g, f, ep);
                }
                enter(&mut g, ep);
                check_train(&g, tube, barlow, diag);
                assert_eq!(aim(&g).eyepiece, ep);
                let code = filter.map_or(0, filter_code);
                for world in [&g.host.world, g.seats[0].world()] {
                    let optics = items::rig_optics(world).unwrap();
                    assert_eq!(optics.filter_for(ep), code);
                    assert_eq!(optics_sim::filter_focus_shift_mm(code), if code == 0 { 0. } else { 0.15 });
                }
                focus(&mut g, best_focus_mm(ep) + if code == 0 { 0. } else { 0.15 });
                assert_eq!(g.seats[0].page.value("focus_vernier_ok"), "ok");
                rows += 1;
                key(&mut g, "KeyQ");
                if let Some(f) = filter {
                    remove(&mut g, f);
                    assert_eq!(rig_optics(&g).filter_for(ep), 0);
                    assert_eq!(items::rig_optics(g.seats[0].world()).unwrap().filter_for(ep), 0);
                    assert!(items::fitted_filter(&g.host.world, gear_entity(&g, ep)).is_none());
                }
            }
            remove(&mut g, ep);
        }
    }
    assert_eq!(rows, if tube == PART_BIG_TUB_8 { 36 } else { 72 });
}

#[test]
fn dobsonian_visual_trains() {
    visual(PART_BIG_TUB_8);
}

#[test]
fn larkspur_visual_trains() {
    visual(PART_LARKSPUR_80);
}

#[test]
fn burrow_visual_trains() {
    visual(PART_BURROW_127);
}

#[test]
fn meridian_visual_trains() {
    visual(PART_MERIDIAN_8);
}

fn load_deep(g: &mut Game) {
    let seat = &mut g.seats[0];
    let mut bytes = Vec::new();
    flate2::read::GzDecoder::new(&include_bytes!("../assets/deep.pack")[..]).read_to_end(&mut bytes).unwrap();
    let pack = seat.view.deep_pack();
    pack.more(&bytes).unwrap();
    let mut card = TestCard { skins: 0, next: 0, made: &mut seat.made };
    while pack.take_one(&mut card).unwrap() {}
    assert!(pack.is_whole());
}

fn point(g: &mut Game, id: &str) {
    ask_ui(g, &format!("dbg_slew {}", guide::find_any_target(id).unwrap().0));
}

fn uncap(g: &mut Game) {
    let pos = front_aperture(&gear_state(g, PART_BIG_TUB_8).1);
    press_e_at(g, pos, "take off dust cap");
}

fn sight_round_trip(g: &mut Game) {
    let a = aim(g);
    assert_ne!(a.has_finder, 0);
    key(g, "KeyV");
    assert_eq!(aim(g).view, 3);
    key(g, "KeyV");
    assert_eq!(aim(g).view, a.view);
    assert_eq!(aim(g).tube(), a.tube());
}

fn camera(tube: u32, barlow: bool) -> Game {
    let mut g = rig(tube, PART_ALTAZ_HEAD);
    if tube == PART_BIG_TUB_8 {
        uncap(&mut g);
    }
    if barlow {
        fit(&mut g, PART_BARLOW_2X, tube);
    }
    fit(&mut g, PART_FINDER_850, tube);
    fit(&mut g, PART_CMOS_CAMERA, tube);
    enter(&mut g, PART_CMOS_CAMERA);
    sight_round_trip(&mut g);
    g
}

#[test]
fn camera_modes_and_preview() {
    for tube in TUBES {
        for barlow in [false, true] {
            let mut g = camera(tube, barlow);
            load_deep(&mut g);
            ask_ui(&mut g, "night_autumn");
            let best = best_focus_mm(PART_CMOS_CAMERA);
            assert!(g.seats[0].page.value("focus_vernier_mm").contains("+3.50 · Focus in"));
            assert_eq!(g.seats[0].page.value("focus_vernier_alpha"), "1.000");
            focus(&mut g, best - 0.5);
            assert!(g.seats[0].page.value("focus_vernier_mm").contains("-0.50 · Focus out"));
            focus(&mut g, best);
            assert_eq!(g.seats[0].page.value("focus_vernier_ok"), "ok");
            for mode in 0..4 {
                ask_ui(&mut g, &format!("cam_mode {mode}"));
                assert_eq!(observatory_progress(&g).sensor_mode, mode);
                assert_eq!(items::observatory_progress(g.seats[0].world()).unwrap().sensor_mode, mode);
                check_train(&g, tube, barlow, false);
                if mode == 0 {
                    point(&mut g, "M31");
                    let plate = scene(&g).bodies.iter().find(|b| b.id == named("M31", 0)).unwrap();
                    eprintln!("M31 {tube} {barlow} {}", plate.glow);
                    assert!(plate.glow > 0.015);
                }
            }
        }
    }
}

fn rejected(g: &mut Game, msg: &str) {
    let before = observatory_progress(g);
    ask_ui(g, "cam_sub");
    let after = observatory_progress(g);
    assert_eq!((after.sub_count, after.total_exposure_s), (before.sub_count, before.total_exposure_s));
    let toast = g.seats[0].page.value("toast_text");
    assert!(toast.contains(msg), "{msg} expected, got {toast}");
}

#[test]
fn accounting() {
    let mut g = camera(PART_BIG_TUB_8, false);
    ask_ui(&mut g, "night_autumn");
    let best = best_focus_mm(PART_CMOS_CAMERA);
    point(&mut g, "M13");
    rejected(&mut g, "Focus");
    focus(&mut g, best);
    for _ in 0..12 {
        ask_ui(&mut g, "cam_sub");
    }
    ask_ui(&mut g, "cam_exp 3");
    assert_eq!(observatory_progress(&g).sub_count, 12, "{}", g.seats[0].page.value("toast_text"));
    assert_eq!(g.seats[0].page.value("cam_subs"), "12 subs (60s total)");
    ask_ui(&mut g, "cam_sub");
    assert_eq!(g.seats[0].page.value("cam_subs"), "13 subs (90s total)");
    let stacked = scene(&g).look.grain;
    ask_ui(&mut g, "cam_stack");
    assert!(observatory_progress(&g).sub_elapsed_s > 0.);
    focus(&mut g, best + 1.);
    assert_eq!(observatory_progress(&g).sub_elapsed_s, 0.);
    ask_ui(&mut g, "cam_stack");
    focus(&mut g, best);
    point(&mut g, "M31");
    assert_eq!(observatory_progress(&g).sub_count, 13);
    assert!(scene(&g).look.grain > stacked * 3.);
    // The shed blocks the low eastern view at this stand.
    rejected(&mut g, "obstructed");
    point(&mut g, "M57");
    assert_eq!(
        scene(&g).look.grain,
        telescope_client::cmos_camera_grain(observatory_progress(&g).sensor_temp_c, 0)
    );
    assert!(telescope_shared::clear_view(
        &g.host.world,
        g.seats[0].session.me,
        gear_entity(&g, PART_BIG_TUB_8),
        aim(&g),
        &rig_optics(&g)
    ));
    point(&mut g, "M13");
    assert_eq!(scene(&g).look.grain, stacked);
    key(&mut g, "KeyV");
    steer(&mut g, 260. * DEG, 70. * DEG);
    key(&mut g, "KeyV");
    rejected(&mut g, "Center");
    key(&mut g, "KeyV");
    steer(&mut g, 260. * DEG, -4. * DEG);
    key(&mut g, "KeyV");
    assert!((aim(&g).alt / DEG + 4.).abs() < 0.01);
    rejected(&mut g, "horizon");
}

#[test]
fn true_star_alignment() {
    for head in [PART_EQ_HEAD, PART_HARMONIC_HEAD] {
        let mut g = rig(PART_LARKSPUR_80, head);
        fit(&mut g, PART_EYEPIECE_9, PART_LARKSPUR_80);
        fit(&mut g, PART_HAND_PAD, PART_TRIPOD);
        key(&mut g, "KeyG");
        for cmd in ["pad_menu", "pad_enter", "pad_down", "pad_enter"] {
            pad_click(&mut g, cmd);
        }
        for name in ["Vega", "Alpheratz"] {
            let (index, _) = goto_pad::find_align_star(name).unwrap();
            let visible = goto_pad::visible_align_stars_excluding(
                &alignment_sky(&g),
                (name == "Alpheratz").then_some(0),
            );
            for _ in 0..visible.as_slice().iter().position(|&i| i as usize == index).unwrap() {
                pad_click(&mut g, "pad_down");
            }
            pad_click(&mut g, "pad_enter");
            assert_eq!(goto_pad(&g).target_index as usize, index);
            finish_pad_slew(&mut g);
            g.steps(10);
            let done = goto_pad(&g).align_stars_done;
            pad_click(&mut g, "pad_enter");
            assert_eq!(goto_pad(&g).notice(), PadNotice::CenterStar);
            assert_eq!(goto_pad(&g).align_stars_done, done);
            assert_eq!(g.seats[0].page.value("toast_text"), PadNotice::CenterStar.message());
            center_alignment_star(&mut g);
            pad_click(&mut g, "pad_enter");
        }
        assert_eq!(goto_pad(&g).alignment_mode(), AlignmentMode::TwoStar);
        for name in ["M31", "M13"] {
            pad_click(&mut g, "pad_close");
            key(&mut g, "Tab");
            ask_ui(&mut g, &format!("target {}", guide::find_target(name).unwrap().0));
            key(&mut g, "Escape");
            key(&mut g, "KeyG");
            finish_pad_slew(&mut g);
            let axis = gear_state(&g, PART_LARKSPUR_80).1.turn.forward();
            let target = guide::target_direction(guide::find_target(name).unwrap().1, &alignment_sky(&g));
            let err = atan2(axis.cross(target).length(), axis.dot(target)) * 60. / DEG;
            eprintln!("head {head} {name} error {err} arcmin");
            assert!(err < 1.);
        }
    }
}

#[test]
fn camera_conflicts() {
    for tube in TUBES {
        for barlow in [false, true] {
            for first in [PART_STAR_DIAGONAL, PART_CMOS_CAMERA] {
                let mut g = rig(tube, PART_ALTAZ_HEAD);
                if barlow {
                    fit(&mut g, PART_BARLOW_2X, tube);
                }
                let (other, prompt) = if first == PART_STAR_DIAGONAL {
                    (PART_CMOS_CAMERA, "Remove the diagonal first")
                } else {
                    (PART_STAR_DIAGONAL, "Remove the camera first")
                };
                if tube == PART_BIG_TUB_8 && first == PART_STAR_DIAGONAL {
                    shelf(&mut g, first);
                    let pos = at(&g, tube);
                    face(&mut g, pos);
                    assert!(!matches!(
                        inspect_target(g.seats[0].world(), g.seats[0].session.me).primary,
                        Some(WorldTarget::Item(ItemAction::Fit { .. }))
                    ));
                    continue;
                }
                fit(&mut g, first, tube);
                shelf(&mut g, other);
                let pos = at(&g, tube);
                face(&mut g, pos);
                if tube == PART_BIG_TUB_8 {
                    assert!(!matches!(
                        inspect_target(g.seats[0].world(), g.seats[0].session.me).primary,
                        Some(WorldTarget::Item(ItemAction::Fit { .. }))
                    ));
                } else {
                    let hint = g.seats[0].page.value("prompt");
                    assert!(hint.contains(prompt), "{hint}");
                    key(&mut g, "KeyE");
                    assert_eq!(gear_state(&g, other).0.state, STATE_CARRIED);
                    assert_eq!(gear_state(&g, first).0.parent, gear_entity(&g, tube));
                }
                assert_ne!(gear_state(&g, other).0.state, STATE_FITTED);
            }
        }
    }
}

fn sky_now(g: &Game) -> sky::SkyState {
    sky::SkyState::at_site(
        g.seats[0].view.smooth_elapsed().unwrap(),
        0.,
        1.,
        support::night_config(g),
        observatory_progress(g).site(),
    )
}

#[test]
fn horizontal_sensor_edges() {
    let mut g = camera(PART_BIG_TUB_8, false);
    ask_ui(&mut g, "night_autumn");
    focus(&mut g, best_focus_mm(PART_CMOS_CAMERA));
    for name in ["Mars", "Vega"] {
        let object = |g: &Game| {
            if name == "Mars" {
                sky_now(g).body(3).0
            } else {
                goto_pad::find_align_star(name).unwrap().1.world_dir(&sky_now(g))
            }
        };
        for offset in [0.60, 0.85, -0.60, -0.85] {
            let a = aim(&g);
            let (az, alt) = sky::angles(object(&g));
            key(&mut g, "KeyV");
            steer(&mut g, az + offset * a.optic().fov() / cos(alt), alt);
            key(&mut g, "KeyV");
            let dir = object(&g);
            let frame = scene(&g);
            let x = dir.dot(frame.eye.turn.right()) / a.optic().fov();
            let dist = if name == "Mars" { 122. } else { 115. };
            let nearest = frame
                .puffs
                .iter()
                .map(|p| p.at.distance(dir * dist) / dist / DEG * 3600.)
                .fold(f32::INFINITY, f32::min);
            eprintln!("{name} {offset} x {x} sep {nearest}");
            assert!(x.abs() > 0.51 && x.abs() < 0.89);
            assert!(nearest < 1.);
            // Narrow the viewport without moving the mount. The same object
            // must leave the field, ruling out an oversized circular cutoff.
            g.seats[0].controls.aspect = 1.;
            g.steps(2);
            let dir = object(&g);
            assert!(scene(&g).puffs.iter().all(|p| p.at.distance(dir * dist) / dist / DEG * 3600. > 1.));
            g.seats[0].controls.aspect = 16. / 9.;
        }
    }
}

// Sample only the diffuse profiles, excluding bright foreground stars. The
// renderer clips linear luminance below 0.0033 at unit exposure.
fn core(g: &Game, id: &str) -> f32 {
    let sky = sky_now(g);
    let axis = guide::target_direction(guide::find_target(id).unwrap().1, &sky);
    let north = sky.axes[2].along_plane(axis).direction().unwrap();
    let east = north.cross(axis);
    let radius = match id {
        "M57" => 23.,
        "M27" => 111.,
        _ => 0.,
    };
    (0..32)
        .map(|i| {
            let (s, c) = das_math::sin_cos(i as f32 * std::f32::consts::TAU / 32.);
            let at = (axis + (north * c + east * s) * (radius * DEG / 3600.)) * 128.;
            scene(g)
                .puffs
                .iter()
                .filter(|p| p.kind == PuffKind::Point && (p.at.length() - 128.).abs() < 0.01)
                .map(|p| {
                    let r = p.at.distance(at) / p.size;
                    let [r1, g1, b1] = p.color.to_array().map(|v| das_math::powf(v, 2.2));
                    p.glow
                        * (0.2126 * r1 + 0.7152 * g1 + 0.0722 * b1)
                        * (das_math::powf(2., -10. * r * r) - 1. / 1024.).max(0.)
                })
                .sum::<f32>()
        })
        .fold(0., f32::max)
}

#[test]
fn default_yard() {
    for ep in [PART_EYEPIECE_32, PART_EYEPIECE_9] {
        for barlow in [false, true] {
            let mut g = rig(PART_BIG_TUB_8, PART_ALTAZ_HEAD);
            uncap(&mut g);
            if barlow {
                fit(&mut g, PART_BARLOW_2X, PART_BIG_TUB_8);
            }
            fit(&mut g, ep, PART_BIG_TUB_8);
            enter(&mut g, ep);
            focus(&mut g, best_focus_mm(ep));
            load_deep(&mut g);
            ask_ui(&mut g, "night_autumn");
            for id in ["M13", "M31", "M27", "M57"] {
                point(&mut g, id);
                let y = core(&g, id);
                eprintln!("{ep} {barlow} {id} {y}");
                assert!(y > 0.0033);
            }
        }
    }
}

fn logged(g: &Game, id: &str) -> bool {
    g.host
        .world
        .view::<&telescope_shared::tools::FieldTools>()
        .next()
        .unwrap()
        .1
        .is_logged(guide::find_target(id).unwrap().0)
}

#[test]
fn boresight() {
    let tube = PART_BIG_TUB_8;
    let mut g = rig(tube, PART_ALTAZ_HEAD);
    uncap(&mut g);
    for part in [PART_FINDER_850, PART_BARLOW_2X, PART_EYEPIECE_6] {
        fit(&mut g, part, tube);
    }
    enter(&mut g, PART_EYEPIECE_6);
    sight_round_trip(&mut g);
    ask_ui(&mut g, "night_autumn");
    let field = aim(&g).optic().field();
    assert!((field * 30. / DEG - 4.35).abs() < 1e-4);
    let m13 = |g: &Game| guide::target_direction(guide::find_target("M13").unwrap().1, &alignment_sky(g));
    key(&mut g, "KeyV");
    let (az, alt) = sky::angles(m13(&g));
    steer(&mut g, az, alt);
    // Lead by the time taken to settle, return to the eyepiece, focus and open F9.
    let future =
        sky::SkyState::at(f64::from(lights(&g).elapsed) + 53. * f64::from(sky::TIME_SCALE) / 60., 0., 1.);
    let (az, alt) = sky::angles(guide::target_direction(guide::find_target("M13").unwrap().1, &future));
    steer(&mut g, az, alt + 15. * DEG / 60.);
    key(&mut g, "KeyV");
    focus(&mut g, best_focus_mm(PART_EYEPIECE_6));
    key(&mut g, "F9");
    let off = aim(&g).tube().forward().distance(m13(&g)) * 60. / DEG;
    let label = g.seats[0].page.value("dbg_crosshair");
    eprintln!("off {off} {label}");
    assert!((off - 15.).abs() < 0.1);
    assert!(!logged(&g, "M13"));
    assert!(label.contains("Outside field") && label.contains("4.35") && label.contains("M13"));
    point(&mut g, "M13");
    assert!(logged(&g, "M13"));
    assert!(!g.seats[0].page.value("dbg_crosshair").contains("Outside"));
    key(&mut g, "KeyE");
    assert_eq!(aim(&g).view, 1);
    let sep = scene(&g).eye.turn.forward().distance(m13(&g)) * 60. / DEG;
    let label = g.seats[0].page.value("dbg_crosshair");
    eprintln!("finder {sep} {label}");
    assert!(sep > 10.);
    let reported =
        label.split("′ off").next().unwrap().split_whitespace().last().unwrap().parse::<f32>().unwrap();
    assert!((reported - sep).abs() < 1.);
}

fn zoom(g: &mut Game, on: bool, fov: f32) {
    g.seats[0].hold(if on { &["Mouse2"] } else { &[] });
    g.steps(60);
    assert!(
        (scene(g).eye.field_of_view - fov).abs() < 1e-4,
        "{} expected {fov}, got {}",
        aim(g).view,
        scene(g).eye.field_of_view
    );
}

#[test]
fn zoom_and_rates() {
    let mut g = rig(PART_BIG_TUB_8, PART_ALTAZ_HEAD);
    uncap(&mut g);
    zoom(&mut g, true, 0.384);
    zoom(&mut g, false, 1.152);
    for button in ["Tab", "F9"] {
        zoom(&mut g, true, 0.384);
        key(&mut g, button);
        zoom(&mut g, true, 1.152);
        zoom(&mut g, false, 1.152);
        key(&mut g, if button == "Tab" { "Escape" } else { "F9" });
        zoom(&mut g, false, 1.152);
    }
    shelf(&mut g, PART_FINDER_850);
    zoom(&mut g, true, 0.384);
    zoom(&mut g, false, 1.152);
    let at = at(&g, PART_BIG_TUB_8);
    press_e_at(&mut g, at, "attach");
    fit(&mut g, PART_EYEPIECE_32, PART_BIG_TUB_8);
    face(&mut g, at);
    key(&mut g, "KeyE");
    assert_eq!(aim(&g).view, VIEW_GRAB);
    let moved = [false, true].map(|on| {
        zoom(&mut g, on, if on { 0.384 } else { 1.152 });
        let from = aim(&g).alt;
        g.seats[0].turn(0., 0.03);
        g.steps(12);
        (aim(&g).alt - from).abs()
    });
    assert!((moved[1] / moved[0] - 1. / 3.).abs() < 0.001);
    for view in [1, 2] {
        key(&mut g, "KeyE");
        assert_eq!(aim(&g).view, view);
        let fov = aim(&g).optic().fov();
        zoom(&mut g, true, fov);
        zoom(&mut g, false, fov);
    }
    for rate in [7.5, 0.1, 0.5, 2.] {
        key(&mut g, "Equal");
        let start = aim(&g).alt;
        g.seats[0].hold(&["ArrowUp"]);
        g.steps(60);
        g.seats[0].hold(&[]);
        g.steps(12);
        let speed = (aim(&g).alt - start).abs() / DEG;
        eprintln!("rate {rate} actual {speed}");
        assert!((speed / rate - 1.).abs() < 0.002);
    }
    key(&mut g, "KeyQ");
    zoom(&mut g, false, 1.152);
    let mut g = camera(PART_BIG_TUB_8, false);
    let fov = aim(&g).optic().fov();
    zoom(&mut g, true, fov);
    key(&mut g, "Escape");
    zoom(&mut g, false, 1.152);
}

#[test]
fn capped() {
    let mut g = rig(PART_BIG_TUB_8, PART_ALTAZ_HEAD);
    fit(&mut g, PART_CMOS_CAMERA, PART_BIG_TUB_8);
    enter(&mut g, PART_CMOS_CAMERA);
    point(&mut g, "M13");
    focus(&mut g, best_focus_mm(PART_CMOS_CAMERA));
    rejected(&mut g, "cap");
}
