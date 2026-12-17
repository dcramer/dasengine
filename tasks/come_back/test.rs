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
fn points_are_kept_for_who_left() {
    let mut game = start(2);
    let who = me(&game, 1);
    no_orbs(&mut game);
    for _ in 0..2 {
        give_orb(&mut game, who);
        game.steps(20);
    }
    assert_eq!(game.seats[1].page.value("points"), "2");
    game.seats.pop();
    game.steps(120);
    assert_eq!(game.host.world.view::<&Points>().filter(|(_, points)| points.points > 0).count(), 0, "the body stays");
    // The second seat is the same person as before, and the third is new.
    game.join();
    game.join();
    game.steps(60);
    assert_eq!(game.seats[1].page.value("points"), "2");
    assert_eq!(game.seats[2].page.value("points"), "0");
    assert_eq!(game.seats[0].page.value("points"), "0");
    game.seats.truncate(1);
    game.steps(120);
    game.join();
    game.steps(60);
    assert_eq!(game.seats[1].page.value("points"), "2", "also the second time, and not more than they had");
}
