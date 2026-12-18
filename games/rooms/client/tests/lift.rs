//! Rides the lift, and stands under it.

use das_math::DVec3;
use das_movement::Walker;
use das_place::{Place, Spot, seen_from};
use das_server::Host;
use das_try::Play;
use rooms_client::RoomsView;
use rooms_server::{Lift, RoomsRules};

type Match = Play<RoomsView, RoomsRules>;

/// A yard without bots, which would walk under the lift.
fn start(players: usize) -> Match {
    let mut host = Host::<RoomsRules>::new();
    let bots: Vec<_> = host.world.view::<&Walker>().map(|(who, _)| who).collect();
    bots.into_iter().for_each(|bot| assert!(host.world.despawn(bot)));
    let mut game = Match::on(host, players);
    game.steps(60);
    game
}

fn put(game: &mut Match, seat: usize, at: DVec3) {
    let (me, lift) = (game.seats[seat].session.me, game.host.world.only::<Lift>().unwrap());
    let yard = game.host.world.get::<Spot>(lift).unwrap().place;
    let foot = game.host.world.get::<Spot>(lift).unwrap().at;
    game.host
        .world
        .insert(me, Spot { at: DVec3::new(foot.x, 0.0, foot.z) + at, place: yard, ..Spot::default() });
}

fn height(game: &Match) -> f64 {
    game.host.world.view::<(&Spot, &Lift)>().next().unwrap().1.0.at.y
}

#[test]
fn a_lift_takes_people_up_and_everyone_sees_them_stand_still_on_it() {
    let mut game = start(2);
    let lift = game.host.world.only::<Lift>().unwrap();
    let me = game.seats[0].session.me;
    game.until("the lift is up", 900, |game| height(game) > 3.5);
    put(&mut game, 0, DVec3::new(0.0, 0.0, 3.0));
    game.until("the lift is down", 600, |game| height(game) < 0.05);
    game.seats[0].hold(&["KeyW"]);
    game.until("the player is on it", 120, |game| {
        let spot = game.seats[0].spot();
        spot.place == lift && spot.at.z < 0.3
    });
    game.seats[0].hold(&[]);
    game.steps(30);
    let (before, wrong) = (game.seats[0].spot().at, game.seats[0].session.corrections.wrong);
    let mut highest = 0.0_f64;
    for _ in 0..600 {
        game.step();
        for seat in &game.seats {
            let world = seat.world();
            let body = *world.get::<Spot>(me).unwrap();
            assert!(
                body.place == lift && body.at.distance(before) < 0.05,
                "{body:?}, and at first {before:?}"
            );
            let yard = world.get::<Spot>(lift).unwrap().place;
            highest = highest.max(seen_from(world, &body, yard).0.y);
        }
    }
    let wrong = game.seats[0].session.corrections.wrong - wrong;
    println!("{highest:.2} m up, with {wrong} wrong guesses");
    assert!(highest > 3.8 && wrong == 0, "{highest} m up, {wrong} wrong guesses");
}

#[test]
fn a_lift_does_not_come_down_on_anybody() {
    let mut game = start(1);
    let lift = game.host.world.only::<Lift>().unwrap();
    game.until("the lift is up", 900, |game| height(game) > 3.5);
    put(&mut game, 0, DVec3::new(0.3, 0.0, 0.2));
    let mut turned = false;
    for _ in 0..900 {
        game.step();
        let spot = game.seats[0].spot();
        assert!(spot.place != lift && spot.at.y.abs() < 0.05, "{spot:?}");
        assert!(height(&game) > 1.7, "{} m over somebody", height(&game));
        turned |= height(&game) < 3.0 && game.host.world.get::<Place>(lift).unwrap().velocity.y > 0.0;
    }
    assert!(turned, "it never came near");
}

#[test]
fn steps_sound_like_what_is_underfoot() {
    let mut game = start(1);
    // Everything that was heard while they walk for a second and a half, from a place in the yard.
    let mut walk = |from: DVec3| {
        let me = game.seats[0].session.me;
        let mut spot = *game.host.world.get::<Spot>(me).unwrap();
        let room =
            game.host.world.view::<(&Place, &Spot)>().find(|(_, (place, _))| place.spin.length() > 0.0);
        let (room, yard) = room.map(|(who, (_, spot))| (who, spot.place)).unwrap();
        // In the room positions count from its middle.
        (spot.place, spot.at) = if from.y > 0.1 { (room, from) } else { (yard, from) };
        game.host.world.insert(me, spot);
        game.steps(30);
        game.seats[0].page.heard();
        game.seats[0].hold(&["KeyW"]);
        game.steps(90);
        game.seats[0].hold(&[]);
        game.seats[0].page.heard()
    };
    let yard = walk(DVec3::new(-8.0, 0.0, 6.0));
    let room = walk(DVec3::new(2.5, 0.2, 3.0));
    println!("in the yard {yard:?}\nin the room {room:?}");
    assert!(yard.contains_key("step_stone") && !yard.contains_key("step_wood"));
    assert!(room.contains_key("step_wood") && !room.contains_key("step_stone"));
    let loud =
        |heard: &std::collections::BTreeMap<String, f32>, name| heard.get(name).copied().unwrap_or(0.0);
    assert!(loud(&room, "turns") > loud(&yard, "turns"), "its motor is under the floor");
    assert!(loud(&yard, "wind") > loud(&room, "wind"), "walls keep the wind out");
}
