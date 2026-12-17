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
fn orbs_are_spread() {
    let mut game = start(1);
    let spots = |game: &Game| game.host.world.view::<(&Spot, &Orb)>().map(|(_, (spot, _))| spot.at).collect::<Vec<_>>();
    let all = spots(&game);
    assert_eq!(all.len(), 12);
    for (index, one) in all.iter().enumerate() {
        for other in &all[index + 1..] {
            assert!(one.distance(*other) > 0.01, "two orbs in one place");
        }
    }
    // Two that are gathered in one tick do not come back in one place either.
    let who = me(&game, 0);
    let spot = *game.host.world.get::<Spot>(who).unwrap();
    let orbs: Vec<Entity> = game.host.world.view::<&Orb>().map(|(orb, _)| orb).take(2).collect();
    for orb in orbs {
        game.host.world.get_mut::<Spot>(orb).unwrap().at = spot.at;
    }
    game.steps(20);
    let all = spots(&game);
    assert_eq!(all.len(), 12);
    for (index, one) in all.iter().enumerate() {
        assert!(all[index + 1..].iter().all(|other| one.distance(*other) > 0.01), "two new orbs in one place");
    }
    // The same match twice is still the same.
    let (a, b) = (Game::new(0), Game::new(0));
    assert_eq!(spots(&a), spots(&b), "it is by chance now, and no replay works");
}
