//! The guests and the springboard do what `yard.behaviours` says, and a player sees it.

use das_behaviours::{Behaves, Busy, number_of};
use das_entity::Entity;
use das_math::DVec3;
use das_movement::Walker;
use das_place::Spot;
use das_server::Host;
use das_try::Play;
use rooms_client::RoomsView;
use rooms_server::{BOOK, RoomsRules};
use std::collections::BTreeSet;

#[test]
fn a_player_is_greeted_followed_and_thrown() {
    let mut game = Play::<RoomsView, RoomsRules>::on(Host::<RoomsRules>::new(), 1);
    game.steps(60);
    let me = game.seats[0].session.me;
    let guests: Vec<Entity> = game.host.world.view::<(&Behaves, &Walker)>().map(|(who, _)| who).collect();
    assert_eq!(guests.len(), 12);
    let rows: Vec<&str> = BOOK.kinds()[0].rows.iter().map(|row| row.name.as_str()).collect();
    let (mut seen, mut nearest) = (BTreeSet::<&str>::new(), f64::MAX);
    for _ in 0..60 * 90 {
        game.step();
        let world = &game.host.world;
        let own = *world.get::<Spot>(me).unwrap();
        for who in &guests {
            let now = world.get::<Busy>(*who).map_or(0, |mind| mind.row);
            seen.extend(rows.iter().filter(|row| number_of(row) == now));
            let spot = world.get::<Spot>(*who).unwrap();
            if now == number_of("greet") && spot.place == own.place {
                nearest = nearest.min(spot.at.distance(own.at));
            }
        }
    }
    assert!(seen.len() >= 3, "in 90 seconds they only did {seen:?}");
    assert!(nearest < 3.6, "the nearest that greeted was {nearest} m away");

    let board = game.host.world.view::<&Behaves>().find(|(_, one)| one.kind == number_of("springboard"));
    let spot = *game.host.world.get::<Spot>(board.unwrap().0).unwrap();
    game.host.world.insert(me, Spot { at: spot.at + DVec3::new(0.0, 0.1, 0.0), ..spot });
    let (mut highest, mut shown) = (0.0_f64, 0.0_f64);
    for _ in 0..180 {
        game.step();
        highest = highest.max(game.host.world.get::<Spot>(me).unwrap().at.y);
        shown = shown.max(game.seats[0].spot().at.y);
    }
    assert!(highest > 3.0 && highest < 5.5, "it threw the player {highest} m high");
    assert!((shown - highest).abs() < 0.3, "the player saw {shown} m of {highest}");
}
