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
fn a_replay_is_the_same() {
    let empty = Game::new(0);
    let mut game = Game::on(empty.host.recorded(), 1);
    game.steps(60);
    let who = me(&game, 0);
    // Walks to an orb by its own means, because changes from outside are not part of a recording.
    for _ in 0..3000 {
        if game.seats[0].page.value("points") != "0" {
            break;
        }
        let body = *game.host.world.get::<Spot>(who).unwrap();
        let nearest = game.host.world.view::<(&Spot, &Orb)>().map(|(_, (spot, _))| spot.at - body.at);
        let way = nearest.min_by(|a, b| a.length().total_cmp(&b.length())).unwrap().narrow();
        let right = body.turn.right().dot(way);
        let ahead = body.turn.forward().dot(way);
        let mut keys = Vec::new();
        keys.extend((ahead.abs() > 0.3).then_some(if ahead > 0.0 { "KeyW" } else { "KeyS" }));
        keys.extend((right.abs() > 0.3).then_some(if right > 0.0 { "KeyD" } else { "KeyA" }));
        game.seats[0].hold(&keys);
        game.step();
    }
    assert_ne!(game.seats[0].page.value("points"), "0", "no orb was reached");
    game.steps(20);
    game.host.check_replay().unwrap_or_else(|problem| panic!("{problem}"));
    let spots = |game: &Game| game.host.world.view::<(&Spot, &Orb)>().map(|(_, (spot, _))| spot.at).collect::<Vec<_>>();
    assert_eq!(spots(&Game::new(0)), spots(&Game::new(0)), "each start is different");
    assert_eq!(spots(&game).len(), 12);
}
