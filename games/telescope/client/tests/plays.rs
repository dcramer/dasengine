//! Start in the yard and use controls only. No state edits or teleports.
use das_math::{Vec3, atan2};
use das_movement::Walker;
use das_physics::{Form, Space, What, layer};
use das_place::Spot;
use das_try::Play;
use telescope_client::TelescopeView;
use telescope_server::TelescopeRules;
use telescope_shared::{
    Aim, BEARING, EYEPIECE, FINDER, Rig, TUBE,
    sky::{BODIES, DEG, Optic, to_world},
};

type Game = Play<TelescopeView, TelescopeRules>;

fn walk(game: &mut Game, key: &str, ticks: u32) {
    hold(game, &[key], ticks);
}

fn hold(game: &mut Game, keys: &[&str], ticks: u32) {
    game.seats[0].hold(keys);
    game.steps(ticks);
    game.seats[0].hold(&[]);
    game.steps(12);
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

fn use_at(game: &mut Game, at: Vec3, what: &str) {
    face(game, at);
    let prompt = game.seats[0].page.value("prompt");
    assert!(prompt.contains(what), "expected {what}, saw {prompt} from {:?}", game.seats[0].spot());
    walk(game, "KeyE", 15);
    game.until("finish the approach and play the clip", 360, |g| {
        let world = &g.host.world;
        !world.get_or_default::<Rig>(world.only::<Rig>().unwrap()).busy()
    });
    game.steps(12);
}

fn lift() -> Game {
    let mut game = Game::new(1);
    game.steps(60);
    assert_eq!(game.seats[0].page.value("prompt"), "");
    walk(&mut game, "KeyW", 142);
    use_at(&mut game, TUBE, "lift");
    game
}

#[test]
fn slide_along_the_bench_while_pushing_into_it() {
    let mut game = lift();
    game.seats[0].hold(&["KeyW", "KeyD"]);
    game.steps(12);
    let mut previous = game.seats[0].spot().at;
    for _ in 0..40 {
        game.step();
        let at = game.seats[0].spot().at;
        // The bench lip is at x=10.014 and the carried tube sweeps a 0.91 m radius.
        assert!((9.09..9.104).contains(&at.x), "{at:?}");
        assert!(at.z - previous.z > 0.015, "snagged at {at:?} from {previous:?}");
        previous = at;
    }
}

#[test]
fn the_carried_tube_stops_at_the_shed_wall() {
    let mut game = lift();
    walk(&mut game, "KeyD", 85);
    let at = game.seats[0].spot().at;
    assert!(at.z > 0.7 && at.z < 1.8 - 0.85, "{at:?}");
    assert_eq!(game.seats[0].page.value("prompt"), "");
}

fn assembled() -> Game {
    let mut game = lift();
    face(&mut game, BEARING);
    walk(&mut game, "KeyW", 240);
    use_at(&mut game, BEARING, "fit the tube");
    use_at(&mut game, FINDER, "pick up the 8");
    use_at(&mut game, BEARING, "attach");
    use_at(&mut game, EYEPIECE, "pick up the 32");
    use_at(&mut game, BEARING, "insert");
    let observer = game.seats[0].spot().at;
    assert!(observer.x < -0.8, "approach the focuser from the far side {observer:?}");
    game
}

fn aim(game: &Game) -> Aim {
    let seat = &game.seats[0];
    seat.world().get_or_default::<Aim>(seat.session.me)
}

#[test]
fn from_the_shed_to_the_same_patch_of_sky() {
    let mut game = assembled();
    assert_eq!(game.seats[0].scene.as_ref().unwrap().look.contrast, 1.07);
    use_at(&mut game, BEARING, "look through");
    assert_eq!(aim(&game).optic(), Optic::Finder);
    // Lose the Moon well outside the field, recover and centre by the cross wires.
    walk(&mut game, "KeyD", 140);
    let moon = to_world(BODIES[0].0);
    assert!(aim(&game).tube().forward().distance(moon) > 0.15);
    walk(&mut game, "KeyA", 140);
    for _ in 0..3 {
        let local = aim(&game).tube().inverse().turn(moon);
        game.seats[0].turn(8.0 * local.x, -8.0 * local.y);
        game.steps(12);
    }
    let axis = aim(&game).tube().forward();
    assert!(axis.distance(moon) < 0.00001);
    let upright = aim(&game).tube().up();
    let at = (BEARING + axis * 0.59).wide();
    for (key, optic) in [
        (None, Optic::Finder),
        (Some("KeyE"), Optic::Plossl),
        (Some("KeyV"), Optic::Eye),
        (Some("KeyE"), Optic::Finder),
    ] {
        if let Some(key) = key {
            walk(&mut game, key, 10);
        }
        assert_eq!(aim(&game).optic(), optic);
        let seat = &game.seats[0];
        let scene = seat.scene.as_ref().unwrap();
        let eye = &scene.eye;
        assert_eq!(eye.field_of_view, optic.fov());
        assert_eq!(eye.at, at);
        assert!(axis.distance(eye.turn.forward()) < 1e-6);
        let up = if optic == Optic::Eye { upright } else { -upright };
        assert!(eye.turn.up().distance(up) < 1e-6);
        let page = &seat.page;
        let diameter = match optic {
            Optic::Finder => "81.4334vh",
            Optic::Plossl => "72.6212vh",
            Optic::Eye => "",
        };
        assert_eq!(page.value("diameter"), diameter);
        assert_eq!(page.value("dot"), if optic == Optic::Eye { "1" } else { "" });
        assert_eq!(page.value("finder"), if optic == Optic::Finder { "1" } else { "" });
        assert_eq!(page.value("stop"), if optic == Optic::Eye { "" } else { "1" });
        assert_eq!(page.value("prompt"), "");
        if optic != Optic::Eye {
            assert_eq!(scene.look.contrast, 1.0);
        }
    }
    let before = game.seats[0].spot().at;
    walk(&mut game, "KeyQ", 10);
    assert!(game.seats[0].spot().at.distance(before) < 0.001, "keep an unobstructed stance");
    let world = &game.host.world;
    let rig = world.get_or_default::<Rig>(world.only::<Rig>().unwrap());
    assert_eq!(rig.fitted, 3);
    assert!(rig.observer.is_none());
}

#[test]
fn inverted_and_upright_steering_with_fine_adjustments() {
    let mut game = assembled();
    use_at(&mut game, BEARING, "look through");
    for (key, optic, sign) in [("KeyE", Optic::Plossl, -1.), ("KeyV", Optic::Eye, 1.)] {
        walk(&mut game, key, 10);
        assert_eq!(aim(&game).optic(), optic);
        for (key, direction) in [("KeyD", 1.), ("KeyA", -1.), ("KeyW", 1.), ("KeyS", -1.)] {
            let value = |g: &Game| {
                let a = aim(g);
                if matches!(key, "KeyA" | "KeyD") { a.az } else { a.alt }
            };
            let start = value(&game);
            walk(&mut game, key, 12);
            let middle = value(&game);
            hold(&mut game, &[key, "ShiftLeft"], 12);
            let normal = (middle - start) * sign * direction;
            let fine = (value(&game) - middle) * sign * direction;
            assert!(normal > 0. && fine > 0.);
            assert!((normal / fine - 12.).abs() < 0.1);
        }
    }
}

fn body_clear(game: &Game, feet: Spot) -> bool {
    let world = &game.host.world;
    let space = world.derived_before::<Space>().unwrap();
    let middle = Spot { at: feet.at + (Vec3::Y * 0.9).wide(), ..feet };
    space.touching(world, Form::capsule(0.35, 1.8), &middle, 0., What::layers(layer::SOLID)).is_empty()
}

#[test]
fn step_away_from_a_tube_slewed_across_the_observer() {
    let mut game = assembled();
    face(&mut game, BEARING);
    walk(&mut game, "KeyW", 7);
    use_at(&mut game, BEARING, "look through");
    assert_eq!(aim(&game).optic(), Optic::Finder);
    let me = game.host.world.only::<Aim>().unwrap();
    let before = game.host.world.get_or_default::<Spot>(me);
    assert!(body_clear(&game, before));
    let az = aim(&game).az;
    walk(&mut game, "KeyV", 10);
    walk(&mut game, "KeyD", 153);
    let slew = (aim(&game).az - az) / DEG;
    assert!((90.0..120.0).contains(&slew));
    assert!(!body_clear(&game, before), "the slew must block the old stance");
    game.seats[0].press("KeyQ");
    game.until("leave the telescope", 12, |g| g.host.world.get_or_default::<Aim>(me).view == 0);
    let after = game.host.world.get_or_default::<Spot>(me);
    assert!(body_clear(&game, after));
    assert!((after.at.narrow() - BEARING).dot(aim(&game).tube().right()) > 0.);
    assert!(after.at.x.abs().max(after.at.z.abs()) <= 1.95);
    assert!((after.at.y - 0.039).abs() < 0.001);
    walk(&mut game, "KeyS", 18);
    let away = game.host.world.get_or_default::<Spot>(me);
    assert!(away.at.distance(after.at) > 0.7);
    assert!(body_clear(&game, away));
}

#[test]
fn approach_the_doorway_off_centre_and_keep_the_tube_clear() {
    let mut game = lift();
    walk(&mut game, "KeyD", 7);
    let side = game.seats[0].spot().at.z;
    assert!(side > -0.55, "off centre at {side}");
    face(&mut game, Vec3::new(0., 1., side as f32));
    walk(&mut game, "KeyW", 155);
    let outside = game.seats[0].spot().at;
    assert!(outside.x < 4.25 && (outside.z + 0.7).abs() < 0.045, "{outside:?}");
}

#[test]
fn standing_behind_the_shed_wall_does_not_offer_the_tube() {
    let mut game = Game::new(1);
    game.steps(60);
    walk(&mut game, "KeyD", 43);
    walk(&mut game, "KeyW", 220);
    face(&mut game, TUBE);
    let blocked = game.seats[0].spot().at;
    assert!(blocked.x < 6.0 && blocked.x > 4.9, "{blocked:?}");
    assert_eq!(game.seats[0].page.value("prompt"), "");
}
