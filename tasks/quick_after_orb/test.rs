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

/// Metres that somebody walks in half a second, when they are at their full speed.
fn pace(game: &mut Game, who: Entity) -> f64 {
    put(game, who, 0.0, 0.0, 0.0);
    game.steps(6);
    let from = at(game, who);
    game.steps(30);
    from.distance(at(game, who))
}

#[test]
fn an_orb_makes_quick_for_three_seconds() {
    let mut game = start(1);
    let who = me(&game, 0);
    no_orbs(&mut game);
    game.seats[0].hold(&["KeyW"]);
    game.steps(30);
    let usual = pace(&mut game, who);
    give_orb(&mut game, who);
    game.steps(40);
    let quick = pace(&mut game, who);
    assert!((1.8..2.2).contains(&(quick / usual)), "{quick} m instead of {usual}");
    let gap = game.seats[0].spot().at.distance(at(&game, who));
    assert!(gap < 1.6, "the browser is {gap} m off");
    // 76 ticks are over. Another orb starts it again.
    give_orb(&mut game, who);
    game.steps(120);
    let quick = pace(&mut game, who);
    assert!(quick / usual > 1.8, "the second orb did not start it again");
    game.steps(90);
    let after = pace(&mut game, who);
    assert!((0.9..1.1).contains(&(after / usual)), "it never ends: {after} m instead of {usual}");
}
