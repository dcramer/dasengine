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

use blank_client as _;
use das_client::View;
use das_movement::Walker;

#[test]
fn holding_c_crouches() {
    let mut game = start(1);
    let who = me(&game, 0);
    let down = |game: &Game| game.host.world.get_or_default::<Walker>(who).crouch;
    let usual = game.seats[0].scene.as_ref().unwrap().eye.at.y;
    game.seats[0].hold(&["KeyC"]);
    game.steps(60);
    assert!(down(&game) > 0.9);
    let low = game.seats[0].scene.as_ref().unwrap().eye.at.y;
    assert!(low < usual - 0.3, "the camera stays up: {low} of {usual} m");
    game.seats[0].hold(&[]);
    game.steps(60);
    assert!(down(&game) < 0.1, "they get up again");
    let there = BlankView::actions().iter().any(|action| action.keys.contains(&"KeyC") && !action.says.is_empty());
    assert!(there, "it is an action, so that players can choose another key");
}
