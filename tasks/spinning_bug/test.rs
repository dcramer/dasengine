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
fn a_move_of_the_mouse_turns_once() {
    let mut game = start(1);
    let who = me(&game, 0);
    let before = game.host.world.get::<Spot>(who).unwrap().turn.forward();
    game.seats[0].mouse(200.0, 0.0);
    game.steps(30);
    let after = game.host.world.get::<Spot>(who).unwrap().turn;
    let turned = before.dot(after.forward()).clamp(-1.0, 1.0).acos();
    assert!((turned - 0.44).abs() < 0.03, "it turned by {turned}");
    assert!(before.dot(after.right()) < 0.0, "and to the right");
    game.steps(60);
    let later = game.host.world.get::<Spot>(who).unwrap().turn.forward();
    assert!(after.forward().dot(later) > 0.9999, "it goes on turning");
    let eye = game.seats[0].scene.as_ref().unwrap().eye.turn.forward();
    assert!(eye.dot(later) > 0.999, "the picture looks elsewhere");
}
