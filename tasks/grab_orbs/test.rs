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

/// An orb so far ahead of their eyes, and so far to the right.
fn orb_ahead(game: &mut Game, who: Entity, ahead: f32, right: f32) {
    no_orbs(game);
    let body = *game.host.world.get::<Spot>(who).unwrap();
    let orb = game.host.world.view::<&Orb>().next().unwrap().0;
    let mut goes = body;
    let height = das_movement::Legs::default().eyes_at(0.0);
    goes.at = body.at + (body.turn.forward() * ahead + body.turn.right() * right + body.turn.up() * height).wide();
    game.host.world.insert(orb, goes);
}

#[test]
fn e_takes_the_orb_in_front() {
    let mut game = start(1);
    let who = me(&game, 0);
    put(&mut game, who, 0.0, 0.0, 0.0);
    let mut take = |ahead, right, press: bool| {
        orb_ahead(&mut game, who, ahead, right);
        game.steps(20);
        if press {
            game.seats[0].press("KeyE");
        }
        game.steps(30);
        game.seats[0].page.value("points").to_owned()
    };
    assert_eq!(take(3.5, 0.0, false), "0", "not by itself");
    assert_eq!(take(6.0, 0.0, true), "0", "too far");
    assert_eq!(take(-3.0, 0.0, true), "0", "behind");
    assert_eq!(take(2.5, 2.5, true), "0", "beside");
    assert_eq!(take(3.5, 0.0, true), "1");
    assert_eq!(take(4.5, 0.0, true), "2", "it works again");
}
