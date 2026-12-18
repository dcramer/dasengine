//! Plays Blank as two browsers would, only without a page and a graphics card.

use blank_client::BlankView;
use blank_server::{BlankRules, ORBS};
use blank_shared::{Orb, Points};
use das_entity::World;
use das_place::Spot;
use das_try::Play;

fn orbs(world: &World) -> usize {
    world.view::<&Orb>().count()
}

#[test]
fn whoever_walks_into_an_orb_gets_its_point_and_everyone_sees_it() {
    let mut game = Play::<BlankView, BlankRules>::new(2);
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
    assert!(game.seats[0].page.heard().contains_key("step"), "one hears oneself walk");
    for seat in &game.seats {
        assert_eq!(seat.world().get_or_default::<Points>(me).points, 1);
        assert_eq!(orbs(seat.world()), ORBS, "a new one appeared");
    }
}
