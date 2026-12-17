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

fn health(game: &Game) -> f32 {
    game.seats[0].page.value("health").parse().expect("health is a whole number")
}

#[test]
fn burning_ground_hurts() {
    let mut game = start(1);
    let who = me(&game, 0);
    no_orbs(&mut game);
    put(&mut game, who, 0.0, 0.0, 0.0);
    game.steps(60);
    assert_eq!(health(&game), 100.0);
    put(&mut game, who, 12.6, 0.0, 10.0);
    game.steps(60);
    assert_eq!(health(&game), 100.0, "beside it nobody is hurt");
    put(&mut game, who, 11.5, 0.0, 8.5);
    game.steps(130);
    let left = health(&game);
    assert!((52.0..68.0).contains(&left), "{left} after 2 seconds");
    put(&mut game, who, 0.0, 0.0, 0.0);
    game.steps(60);
    let (rests, before) = (health(&game), left);
    assert!((before - rests).abs() < 6.0, "it goes on elsewhere: {rests}");
    put(&mut game, who, 10.0, 0.0, 10.0);
    game.steps(240);
    let spot = at(&game, who);
    assert!(spot.x.hypot(spot.z) < 5.0, "still at {spot:?}");
    assert_eq!(health(&game), 100.0);
    // High above it.
    for _ in 0..60 {
        put(&mut game, who, 10.0, 1.5, 10.0);
        game.step();
    }
    assert!(health(&game) > 99.0, "it hurts in the air");
}
