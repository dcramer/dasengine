//! Plays Rounds as two browsers would, only without a page and a graphics card.

use das_entity::World;
use das_place::Spot;
use das_try::Play;
use rounds_client::RoundsView;
use rounds_server::{ORBS, RoundsRules};
use rounds_shared::{Orb, Points, Round};

fn orbs(world: &World) -> usize {
    world.view::<&Orb>().count()
}

#[test]
fn whoever_walks_into_an_orb_gets_its_point_and_everyone_sees_it() {
    let mut game = Play::<RoundsView, RoundsRules>::new(2);
    game.steps(60);
    assert_eq!(orbs(game.seats[0].world()), ORBS, "the browser sees all orbs");
    // Move an orb a few steps ahead of the first player, and walk.
    let me = game.seats[0].session.me;
    let world = &mut game.host.world;
    let body = *world.get::<Spot>(me).unwrap();
    let orb = world.view::<&Orb>().next().unwrap().0;
    let ahead = body.at + (body.turn.forward() * 3.0).wide();
    world.get_mut::<Spot>(orb).unwrap().at = ahead;
    game.seats[0].hold(&["KeyW"]);
    game.until("the orb is gathered", 180, |game| game.seats[0].page.value("points") != "0");
    game.steps(20);
    for seat in &game.seats {
        assert_eq!(seat.world().get_or_default::<Points>(me).points, 1);
        assert_eq!(orbs(seat.world()), ORBS, "a new one appeared");
    }
}

#[test]
fn whoever_has_most_points_wins_the_round_and_all_start_again() {
    let mut game = Play::<RoundsView, RoundsRules>::new(2);
    game.steps(60);
    let me = game.seats[0].session.me;
    let world = &mut game.host.world;
    world.get_mut::<Points>(me).unwrap().points = 3;
    let round = world.only::<Round>().unwrap();
    world.get_mut::<Round>(round).unwrap().seconds_left = 0.5;
    game.until("the round is over", 120, |game| !game.seats[1].page.value("news").is_empty());
    // Not every browser hears of it in the same tick.
    game.steps(20);
    assert_eq!(game.seats[0].page.value("news"), "You won the last round");
    assert_eq!(game.seats[1].page.value("news"), "Somebody else won the last round");
    assert_eq!(game.seats[0].page.value("points"), "0");
}
