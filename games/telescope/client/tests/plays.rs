//! Start in the yard and use controls only. No state edits or teleports.
use das_math::{Vec3, atan2};
use das_movement::Walker;
use das_try::Play;
use telescope_client::TelescopeView;
use telescope_server::TelescopeRules;
use telescope_shared::{
    Aim, BEARING, EYEPIECE, FINDER, Rig, TUBE,
    sky::{BODIES, Optic, to_world},
};

type Game = Play<TelescopeView, TelescopeRules>;

fn walk(game: &mut Game, key: &str, ticks: u32) {
    game.seats[0].hold(&[key]);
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
fn the_carried_tube_stops_at_the_shed_wall() {
    let mut game = lift();
    walk(&mut game, "KeyD", 85);
    let at = game.seats[0].spot().at;
    assert!(at.z > 0.7 && at.z < 1.8 - 0.85, "{at:?}");
    assert_eq!(game.seats[0].page.value("prompt"), "");
}

#[test]
fn from_the_shed_to_the_same_patch_of_sky() {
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
    use_at(&mut game, BEARING, "look through");
    let me = game.seats[0].session.me;
    let aim = |g: &Game| g.seats[0].world().get_or_default::<Aim>(me);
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
    for (key, optic) in [("KeyE", Optic::Plossl), ("KeyV", Optic::Eye), ("KeyE", Optic::Finder)] {
        walk(&mut game, key, 10);
        assert_eq!(aim(&game).optic(), optic);
        assert!(axis.distance(game.seats[0].scene.as_ref().unwrap().eye.turn.forward()) < 1e-6);
    }
    walk(&mut game, "KeyQ", 10);
    let world = &game.host.world;
    let rig = world.get_or_default::<Rig>(world.only::<Rig>().unwrap());
    assert_eq!(rig.fitted, 3);
    assert!(rig.observer.is_none());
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
