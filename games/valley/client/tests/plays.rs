//! Visits every view as a browser would, only without a page and a graphics card.

use das_herds::Animal;
use das_movement::Walker;
use das_place::Spot;
use das_try::Play;
use valley_client::ValleyView;
use valley_server::ValleyRules;
use valley_shared::VIEWS;

#[test]
fn every_view_is_somewhere_else_and_one_can_walk_there() {
    let mut game = Play::<ValleyView, ValleyRules>::new(2);
    game.steps(60);
    let me = game.seats[0].session.me;
    let mut been = Vec::new();
    for (number, name) in VIEWS.iter().enumerate() {
        game.seats[0].press(&format!("Digit{}", number + 1));
        game.steps(90);
        let at = game.host.world.get::<Spot>(me).unwrap().at;
        let on_ground = game.host.world.get::<Walker>(me).unwrap().surface.length() > 0.5;
        println!("{name}: {at:?}, {:.1} m up, stands {on_ground}", at.length() - 3200.0);
        assert!(been.iter().all(|other| at.distance(*other) > 30.0), "{name} is a view of its own");
        let seen = game.seats[0].world().get::<Spot>(me).unwrap().at;
        assert!(seen.distance(at) < 0.5, "the browser is there too: {seen:?}");
        been.push(at);
    }
    game.steps(120);
    assert!(game.host.world.view::<&Animal>().count() > 4, "herds graze");
}
