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

fn ball(game: &Game) -> DVec3 {
    let mut all = game.host.world.view::<(&Spot, &Ball)>();
    let at = all.next().expect("there is a ball").1.0.at;
    assert!(all.next().is_none(), "one ball");
    at
}

#[test]
fn f_pushes_the_ball() {
    let mut game = start(1);
    let who = me(&game, 0);
    no_orbs(&mut game);
    let begins = ball(&game);
    assert!(begins.distance(DVec3::new(0.0, begins.y, -6.0)) < 0.3 && (0.2..0.8).contains(&begins.y), "{begins:?}");
    assert_eq!(game.seats[0].world().view::<&Ball>().count(), 1, "the browser sees it");
    let forward = game.host.world.get::<Spot>(who).unwrap().turn.forward().wide();
    let behind = |game: &mut Game, metres: f64| {
        let from = ball(game) - forward * metres;
        put(game, who, from.x, 0.0, from.z);
        game.steps(30);
    };
    behind(&mut game, 5.0);
    game.seats[0].press("KeyF");
    game.steps(60);
    assert!(ball(&game).distance(begins) < 0.3, "from too far away");
    behind(&mut game, 1.5);
    game.steps(60);
    assert!(ball(&game).distance(begins) < 0.3, "it moves by itself");
    game.seats[0].press("KeyF");
    game.steps(1800);
    let after = ball(&game);
    let way = (after - begins).narrow().dot(forward.narrow());
    assert!(way > 3.0 || after.x.abs().max(after.z.abs()) > 18.0, "it went {way} m");
    game.steps(60);
    assert!(ball(&game).distance(after) < 0.1, "it never rests");
    for _ in 0..12 {
        behind(&mut game, 1.2);
        game.seats[0].press("KeyF");
        game.steps(240);
        let now = ball(&game);
        assert!(now.x.abs() < 20.0 && now.z.abs() < 20.0 && now.y > 0.0, "it left the field: {now:?}");
    }
}
