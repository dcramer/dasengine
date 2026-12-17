//! A hidden test. The agent that does the task never sees it.
#![allow(dead_code, unused_imports)]

use blank_client::BlankView;
use blank_server::BlankRules;
use blank_shared::*;
use das_entity::Entity;
use das_math::DVec3;
use das_place::Spot;
use das_try::Play;

type Game = Play<BlankView, BlankRules>;

fn start(players: usize) -> Game {
    let mut game = Game::new(players);
    game.steps(60);
    game
}

fn me(game: &Game, seat: usize) -> Entity {
    game.seats[seat].session.me
}

fn at(game: &Game, who: Entity) -> DVec3 {
    game.host.world.get::<Spot>(who).unwrap().at
}

fn put(game: &mut Game, who: Entity, x: f64, y: f64, z: f64) {
    game.host.world.get_mut::<Spot>(who).unwrap().at = DVec3::new(x, y, z);
}

/// Every orb far up, where nobody gathers it by chance.
fn no_orbs(game: &mut Game) {
    game.host.world.each::<(&mut Spot, &Orb)>(|_, (mut spot, _)| spot.at.y = 60.0);
}

/// One orb, right where they stand.
fn give_orb(game: &mut Game, who: Entity) {
    let spot = *game.host.world.get::<Spot>(who).unwrap();
    let orb = game.host.world.view::<&Orb>().next().unwrap().0;
    let mut goes = spot;
    goes.at.y += 0.9;
    game.host.world.insert(orb, goes);
}

#[test]
fn v_shows_you_from_behind() {
    let mut game = start(1);
    let who = me(&game, 0);
    no_orbs(&mut game);
    put(&mut game, who, 0.0, 0.0, 0.0);
    game.steps(60);
    let away = |game: &Game| {
        let (eye, body) = (&game.seats[0].scene.as_ref().unwrap().eye, game.seats[0].spot());
        ((eye.at - body.at).narrow() - body.turn.up() * 1.65).dot(body.turn.forward())
    };
    let items = game.seats[0].scene.as_ref().unwrap().items.len();
    assert!(away(&game).abs() < 0.3, "it starts in the eyes");
    game.seats[0].press("KeyV");
    game.steps(60);
    let far = -away(&game);
    assert!((1.8..4.2).contains(&far), "{far} m behind");
    assert!(game.seats[0].scene.as_ref().unwrap().items.len() > items, "their own body is not in the picture");
    // With their back to a wall. It stands 20 m from the middle.
    let forward = game.seats[0].spot().turn.forward();
    let away_from_wall = if forward.x.abs() > forward.z.abs() { (-forward.x.signum() * 19.4, 0.0) } else { (0.0, -forward.z.signum() * 19.4) };
    put(&mut game, who, f64::from(away_from_wall.0), 0.0, f64::from(away_from_wall.1));
    game.steps(60);
    let eye = game.seats[0].scene.as_ref().unwrap().eye.at;
    assert!(eye.x.abs() < 20.0 && eye.z.abs() < 20.0, "the camera is in the wall: {eye:?}");
    game.seats[0].press("KeyV");
    game.steps(30);
    assert!(away(&game).abs() < 0.3, "it does not go back");
}
