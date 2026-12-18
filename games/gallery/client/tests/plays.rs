//! Walks through the gallery as two browsers would, only without a page and a graphics card.

use das_place::Spot;
use das_try::Play;
use gallery_client::GalleryView;
use gallery_server::{GalleryRules, LONG, WIDE};
use gallery_shared::{Exhibit, exhibit};

#[test]
fn a_visitor_walks_down_the_hall_and_stays_inside() {
    let mut game = Play::<GalleryView, GalleryRules>::new(2);
    game.steps(60);
    let world = game.seats[0].world();
    assert_eq!(world.view::<&Exhibit>().count(), exhibit::NAMES.len(), "everything is on show");
    let me = game.seats[0].session.me;
    let at = |game: &Play<GalleryView, GalleryRules>| game.host.world.get::<Spot>(me).unwrap().at;
    let before = at(&game);
    game.seats[0].hold(&["KeyW", "ShiftLeft"]);
    game.steps(1500);
    let after = at(&game);
    assert!((after.z - before.z).abs() > 20.0, "the way is free: {before:?} to {after:?}");
    assert!(after.x.abs() < f64::from(WIDE) && after.z.abs() < f64::from(LONG) && after.y > -0.1);
    let heard = game.seats[0].page.heard();
    for name in ["step_hall", "turntable", "hall_air"] {
        assert!(heard.contains_key(name), "nobody heard {name}, only {heard:?}");
    }
}
