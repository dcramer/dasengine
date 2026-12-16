//! What a match says about people, and what the next one makes of it.

use das_server::Skill;
use das_try::Play;
use lowlight_client::LowlightView;
use lowlight_server::LowlightRules;
use lowlight_shared::{BROOD, Building, WARDENS, kinds, side_of};

/// Six people, of whom three are much better, play a match and then another.
#[test]
fn a_match_shows_who_is_good_and_the_next_one_has_even_sides() {
    let mut game = Play::<LowlightView, LowlightRules>::new(6);
    game.steps(120);
    let people: Vec<_> = game.seats.iter().map(|seat| seat.session.me).collect();
    let world = &mut game.host.world;
    let settings = world.only::<lowlight_server::Settings>().unwrap();
    world.get_mut::<lowlight_server::Settings>(settings).unwrap().pause = 0.5;
    for who in &people {
        // The three good ones are together. The match began that way.
        let guess = if side_of(world, *who) == WARDENS { 38.0 } else { 20.0 };
        world.insert(*who, Skill { guess, unsure: 3.0 });
    }
    let hearts: Vec<_> =
        world.view::<&Building>().filter(|(_, b)| b.kind == kinds::HEART).map(|(e, _)| e).collect();
    hearts.into_iter().for_each(|heart| assert!(world.despawn(heart)));
    let before: Vec<_> = people.iter().map(|who| *world.get::<Skill>(*who).unwrap()).collect();
    let _ = game.host.learned();
    game.steps(5);
    let learned = game.host.learned();
    assert_eq!(learned.len(), 6, "{learned:?}");
    for (who, before) in people.iter().zip(before) {
        let now = *game.host.world.get::<Skill>(*who).unwrap();
        let won = side_of(&game.host.world, *who) == WARDENS;
        assert!(
            if won { now.guess > before.guess } else { now.guess < before.guess },
            "{now:?}, before {before:?}"
        );
        assert!(now.unsure < before.unsure + 0.01);
    }
    game.steps(120);
    let world = &game.host.world;
    let side = |number| {
        let there = people.iter().filter(|who| side_of(world, **who) == number);
        there.map(|who| world.get::<Skill>(*who).unwrap().guess).collect::<Vec<_>>()
    };
    let (wardens, brood) = (side(WARDENS), side(BROOD));
    println!("the next match: {wardens:?} against {brood:?}");
    assert_eq!((wardens.len(), brood.len()), (3, 3));
    let apart = wardens.iter().sum::<f32>() - brood.iter().sum::<f32>();
    assert!(apart.abs() < 21.0, "{apart}");
    // Everyone's score board shows the new sides.
    for seat in &game.seats {
        for (_, score) in seat.world().view::<&lowlight_shared::Score>() {
            if people.contains(&score.player) {
                assert_eq!(score.side, side_of(world, score.player));
            }
        }
    }
}
