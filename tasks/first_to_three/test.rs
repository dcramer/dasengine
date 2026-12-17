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
fn the_first_with_three_wins() {
    let mut game = start(2);
    let (a, b) = (me(&game, 0), me(&game, 1));
    no_orbs(&mut game);
    put(&mut game, a, 0.0, 0.0, 0.0);
    put(&mut game, b, 5.0, 0.0, 5.0);
    give_orb(&mut game, b);
    game.steps(20);
    for _ in 0..2 {
        give_orb(&mut game, a);
        game.steps(20);
    }
    assert_eq!(game.seats[0].page.value("points"), "2");
    assert_eq!(game.seats[1].page.value("points"), "1");
    assert_eq!(game.seats[0].page.value("winner"), "");
    give_orb(&mut game, a);
    game.steps(40);
    assert_eq!(game.seats[0].page.value("winner"), "You won");
    assert_eq!(game.seats[1].page.value("winner"), "Somebody else won");
    assert_eq!(game.seats[0].page.value("points"), "0");
    assert_eq!(game.seats[1].page.value("points"), "0", "everyone starts again");
    for _ in 0..3 {
        give_orb(&mut game, b);
        game.steps(20);
    }
    game.steps(20);
    assert_eq!(game.seats[1].page.value("winner"), "You won", "it goes on");
}
