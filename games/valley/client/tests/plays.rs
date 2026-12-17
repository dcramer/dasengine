//! Visits every view as a browser would, only without a page and a graphics card.

use das_birds::{Birds, Downed, Flushed, Wild};
use das_herds::Animal;
use das_math::Vec3;
use das_movement::Walker;
use das_place::Spot;
use das_try::Play;
use valley_client::ValleyView;
use valley_server::ValleyRules;
use valley_shared::{Stone, VIEWS, roosts};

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

#[test]
fn a_stone_brings_down_a_bird_for_everybody() {
    let mut game = Play::<ValleyView, ValleyRules>::new(2);
    game.steps(120);
    let me = game.seats[0].session.me;
    // Somebody very exact: right under a bird, and looking up at it.
    let world = &mut game.host.world;
    let place = world.get::<Spot>(me).unwrap().place;
    let lands = world.derived::<das_ground::Lands>();
    let land = lands.of(place).unwrap();
    let ground = |at| roosts(land, at);
    let mut thrown = 0;
    while game.host.world.view::<&Downed>().count() == 0 {
        thrown += 1;
        assert!(thrown < 60, "nobody hits a bird with 60 stones thrown at one from 3 m away");
        let world = &mut game.host.world;
        let now = f64::from(world.tick) / 60.0;
        let wild = Wild { place, kind: &Birds::START, now: now + 0.1, sleep: 0.0, ground: &ground };
        let from = world.get::<Spot>(me).unwrap().at;
        let birds = wild.near(world, from, 380.0);
        let bird = birds.iter().find(|bird| bird.folded == 0.0).expect("birds fly here");
        // Thrown from 3 m below, where it will be in a tenth of a second.
        let up = bird.at.narrow().direction_or(Vec3::Y);
        let spot = Spot { at: bird.at - (up * 3.0).wide(), place, ..Spot::default() };
        world.spawn((spot, Stone { velocity: up * 30.0, since: world.tick, by: me }));
        game.steps(12);
    }
    println!("{thrown} stones");
    game.steps(300);
    let world = &game.host.world;
    let (body, (spot, fallen)) = world.view::<(&Spot, &Downed)>().next().unwrap();
    assert!(fallen.lies || fallen.taken, "it lies on the ground: {fallen:?}");
    assert!(world.view::<&Flushed>().count() > 0, "the others fled");
    for seat in &game.seats {
        let theirs = seat.world().get::<Downed>(body).expect("both know of it");
        assert_eq!(theirs.bird, fallen.bird);
        assert!(seat.world().get::<Spot>(body).unwrap().at.distance(spot.at) < 0.1);
        let shown = seat.scene.as_ref().unwrap().bodies.iter().filter(|body| body.id == fallen.bird).count();
        assert!(shown <= 4, "it is there once, in its parts: {shown}");
    }
    // The key throws too.
    let before = game.host.world.view::<&Stone>().count();
    game.seats[0].press("KeyF");
    game.steps(15);
    assert_eq!(game.host.world.view::<&Stone>().count(), before + 1);
}
