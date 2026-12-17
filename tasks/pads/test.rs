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
fn pads_bring_you_over() {
    let mut game = start(1);
    let who = me(&game, 0);
    no_orbs(&mut game);
    put(&mut game, who, -12.5, 0.0, 0.0);
    game.steps(30);
    assert!((at(&game, who).x + 12.5).abs() < 0.1, "beside it nothing happens");
    put(&mut game, who, -15.3, 0.0, 0.2);
    game.steps(10);
    assert!(at(&game, who).distance(DVec3::new(15.0, 0.0, 0.0)) < 1.5, "they are at {:?}", at(&game, who));
    game.steps(180);
    assert!(at(&game, who).x > 13.0, "they are brought back while they stand still");
    put(&mut game, who, 12.0, 0.0, 0.0);
    game.steps(30);
    put(&mut game, who, 15.0, 0.0, 0.0);
    game.steps(10);
    assert!(at(&game, who).distance(DVec3::new(-15.0, 0.0, 0.0)) < 1.5, "it works the other way too");
    game.steps(30);
    assert!(game.seats[0].spot().at.x < -13.0, "the browser knows");
}
