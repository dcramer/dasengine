//! Bumps into a rock that came from another program, and stands on it.

use das_math::DVec3;
use das_movement::Walker;
use das_place::Spot;
use das_server::Host;
use das_try::Play;
use rooms_client::RoomsView;
use rooms_server::RoomsRules;
use rooms_shared::Rock;

#[test]
fn a_scanned_rock_is_where_everyone_sees_it() {
    let mut host = Host::<RoomsRules>::new();
    let bots: Vec<_> = host.world.view::<&Walker>().map(|(who, _)| who).collect();
    bots.into_iter().for_each(|bot| assert!(host.world.despawn(bot)));
    let mut game = Play::<RoomsView, RoomsRules>::on(host, 1);
    game.steps(60);
    let (rock, foot) =
        game.host.world.view::<(&Spot, &Rock)>().map(|(who, (spot, _))| (who, *spot)).next().unwrap();
    let me = game.seats[0].session.me;
    // Straight ahead is -Z, and the rock is in the way.
    let put = |game: &mut Play<RoomsView, RoomsRules>, at: DVec3| {
        let spot = Spot { at: foot.at + at, place: foot.place, ..Spot::default() };
        game.host.world.insert(me, spot);
        game.host.world.insert(me, Walker::default());
        game.steps(30);
    };
    put(&mut game, DVec3::new(0.0, 0.1, 5.0));
    let before = game.seats[0].session.corrections.wrong;
    game.seats[0].hold(&["KeyW"]);
    // Its boxes make steps, so one climbs over it.
    let mut highest = 0.0_f64;
    for _ in 0..180 {
        game.step();
        let at = game.host.world.get::<Spot>(me).unwrap().at - foot.at;
        highest = highest.max(at.y);
        assert!(at.y > 1.0 || at.x.hypot(at.z) > 0.5, "inside of the rock at {at:?}");
    }
    game.seats[0].hold(&[]);
    assert!(highest > 1.2 && highest < 2.4, "the way over the rock went up to {highest} m");
    let wrong = game.seats[0].session.corrections.wrong - before;
    assert_eq!(wrong, 0, "the browser knows another rock");
    // From above one lands on it, and not on the ground.
    put(&mut game, DVec3::new(0.0, 3.5, 0.0));
    game.steps(120);
    let stands = game.host.world.get::<Spot>(me).unwrap().at - foot.at;
    assert!(stands.y > 1.0 && stands.y < 2.4, "{stands:?}");
    let seen = game.seats[0].spot().at - foot.at;
    assert!(seen.distance(stands) < 0.02, "the player is at {stands:?} and sees {seen:?}");
    assert!(game.seats[0].world().get::<Rock>(rock).is_some());
}
