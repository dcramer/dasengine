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

use das_place::seen_from;

#[test]
fn the_lift_carries() {
    let mut game = start(1);
    let who = me(&game, 0);
    no_orbs(&mut game);
    let field = game.host.world.get::<Spot>(who).unwrap().place;
    // Dropped onto it from above, wherever it is just now.
    put(&mut game, who, 0.5, 5.0, -12.0);
    let height = |game: &Game| {
        let spot = *game.host.world.get::<Spot>(who).unwrap();
        seen_from(&game.host.world, &spot, field).0
    };
    game.steps(180);
    let (mut low, mut high) = (f64::MAX, f64::MIN);
    let mut quickest = 0.0_f64;
    for _ in 0..1200 {
        let before = height(&game);
        game.step();
        let now = height(&game);
        quickest = quickest.max((now.y - before.y).abs() * 60.0);
        (low, high) = (low.min(now.y), high.max(now.y));
        assert!((now.x - 0.5).abs() < 0.6 && (now.z + 12.0).abs() < 0.6, "they slid off: {now:?}");
        let seen = game.seats[0].spot();
        let own = seen_from(game.seats[0].world(), &seen, field).0;
        assert!((own.y - now.y).abs() < 0.35, "the browser is {} m off", own.y - now.y);
    }
    assert!(low < 0.6 && high > 3.6 && high < 4.7, "it goes from {low} to {high} m");
    assert!(quickest < 1.6, "it jerks at {quickest} m/s");
}
