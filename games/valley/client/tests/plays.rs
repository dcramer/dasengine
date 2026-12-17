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
    let mut heard = Vec::new();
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
        game.seats[0].page.heard();
        game.seats[0].hold(&["KeyW"]);
        game.steps(90);
        game.seats[0].hold(&[]);
        let sounds = game.seats[0].page.heard();
        println!("  {sounds:.2?}");
        heard.push(sounds);
    }
    // Meadow, Waterfall, Coast, Wood, Heights.
    let loud = |view: usize, name: &str| heard[view].get(name).copied().unwrap_or(0.0);
    assert!(
        loud(1, "falls") > 0.3
            && loud(1, "falls") > loud(1, "birds") * 2.0
            && loud(1, "brook") > loud(0, "brook")
    );
    assert!(loud(2, "surf") > 0.1 && loud(4, "surf") < 0.02);
    assert!(loud(3, "leaves") > 0.1 && loud(3, "birds") > loud(4, "birds"));
    assert!(loud(4, "wind") > loud(3, "wind"));
    assert!(loud(0, "step_grass") > 0.1 && loud(4, "step_grass") == 0.0, "every ground has its own steps");
    game.steps(120);
    assert!(game.host.world.view::<&Animal>().count() > 4, "herds graze");
}
