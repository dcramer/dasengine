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

/// How high somebody gets who presses Space in these ticks.
fn height(game: &mut Game, presses: &[u32], hold: bool) -> f64 {
    let who = me(game, 0);
    put(game, who, 0.0, 0.0, 0.0);
    game.seats[0].hold(&[]);
    game.steps(60);
    let mut highest = 0.0_f64;
    for tick in 0..150 {
        let down = if hold { tick < 40 } else { presses.iter().any(|press| (*press..press + 4).contains(&tick)) };
        game.seats[0].hold(if down { &["Space"] } else { &[] });
        game.step();
        highest = highest.max(at(game, who).y);
    }
    game.steps(60);
    highest
}

#[test]
fn a_second_jump_in_the_air() {
    let mut game = start(1);
    no_orbs(&mut game);
    let wrong = game.seats[0].session.corrections.wrong;
    let once = height(&mut game, &[5], false);
    let twice = height(&mut game, &[5, 30], false);
    let thrice = height(&mut game, &[5, 30, 52], false);
    let held = height(&mut game, &[], true);
    let again = height(&mut game, &[5, 30], false);
    assert!((0.7..1.4).contains(&once), "once: {once}");
    assert!(twice > once + 0.6, "twice: {twice}, once: {once}");
    assert!((thrice - twice).abs() < 0.05, "a third one is too many: {thrice}");
    assert!((held - once).abs() < 0.05, "holding is not a second jump: {held}");
    assert!((again - twice).abs() < 0.05, "it works only once: {again}");
    let wrong = game.seats[0].session.corrections.wrong - wrong;
    assert!(wrong <= 8, "the browser was wrong {wrong} times");
}
