use das_calls::*;
use das_entity::{Entity, World};
use das_math::DVec3;
use das_net::Announcement;
use das_place::Spot;

const TEXT: &str = r#"
// What one can say.
call 1 enemy "Enemy here" lasts 6 marks
call 2 thanks "Thank you" lasts 3
"#;
const ENEMY: u32 = 1;
const THANKS: u32 = 2;

/// A place, and three people who can call.
fn start() -> (World, Phrases, Entity, [Entity; 3]) {
    let mut world = World::new();
    world.register::<Spot>();
    das_calls::register(&mut world);
    world.tick = 1;
    let place = world.spawn(Spot::default());
    let people = [(); 3].map(|()| world.spawn((Spot { place, ..Spot::default() }, Caller::default())));
    (world, Phrases::read(TEXT).unwrap(), place, people)
}

/// Who was told what since the last time.
fn told(world: &mut World) -> Vec<(Entity, Said)> {
    let all = world.hear::<Announcement>();
    all.iter().map(|one| (one.only, one.is::<Said>(world).unwrap())).collect()
}

fn thank(world: &mut World, phrases: &Phrases, by: Entity, hearers: &[Entity]) -> Result<(), Why> {
    call(world, phrases, by, THANKS, None, hearers.iter().copied(), 60.0)
}

#[test]
fn only_those_who_may_hear_it_do() {
    let (mut world, phrases, place, [a, b, c]) = start();
    let about = Spot { at: DVec3::new(3.0, 1.0, -8.0), place, ..Spot::default() };
    let seen = About { spot: about, thing: 7 };
    call(&mut world, &phrases, a, ENEMY, Some(seen), [b, a, b], 60.0).unwrap();
    let said = Said { by: a, what: ENEMY, place, at: about.at, thing: 7 };
    assert_eq!(told(&mut world), [(a, said), (b, said)], "once each, and not {c}");
}

#[test]
fn somebody_muted_is_not_heard_until_they_are_let_in_again() {
    let (mut world, phrases, _, [a, b, c]) = start();
    mute(&mut world, b, a, true);
    mute(&mut world, b, a, true);
    thank(&mut world, &phrases, a, &[b, c]).unwrap();
    assert_eq!(told(&mut world).iter().map(|one| one.0).collect::<Vec<_>>(), [a, c]);
    assert!(is_muted(&world, b, a) && !is_muted(&world, a, b));
    mute(&mut world, b, a, false);
    thank(&mut world, &phrases, a, &[b]).unwrap();
    assert_eq!(told(&mut world).len(), 2);
    // Nobody can mute themselves, and whoever is gone is forgotten.
    mute(&mut world, b, b, true);
    assert!(!is_muted(&world, b, b));
    mute(&mut world, b, a, true);
    world.despawn(a);
    mute(&mut world, b, c, true);
    assert_eq!(world.list::<Muted>(b), [Muted { who: c }]);
}

#[test]
fn nobody_floods_the_others() {
    let (mut world, phrases, _, [a, b, _]) = start();
    let mut given = 0;
    for _ in 0..60 * 60 {
        world.tick += 1;
        given += usize::from(thank(&mut world, &phrases, a, &[b]).is_ok());
    }
    // Four at once, and one every two seconds of this minute.
    assert!((33..=34).contains(&given), "{given}");
    assert_eq!(told(&mut world).len(), given * 2);
    assert_eq!(thank(&mut world, &phrases, a, &[b]), Err(Why::TooOften));
    assert_eq!(thank(&mut world, &phrases, b, &[a]), Ok(()), "others still can");
}

#[test]
fn strange_calls_are_not_passed_on() {
    let (mut world, phrases, place, [a, b, _]) = start();
    let at = |x: f64, place| Some(Spot { at: DVec3::new(x, 0.0, 0.0), place, ..Spot::default() }.into());
    for (what, about, why) in [
        (99, None, Why::Unknown),
        (0, None, Why::Unknown),
        (ENEMY, None, Why::NoPoint),
        (ENEMY, at(f64::NAN, place), Why::NoPoint),
        (ENEMY, at(f64::INFINITY, place), Why::NoPoint),
        (ENEMY, at(0.0, Entity::NONE), Why::NoPoint),
    ] {
        assert_eq!(call(&mut world, &phrases, a, what, about, [b], 60.0), Err(why), "{what}");
    }
    assert_eq!(thank(&mut world, &phrases, place, &[b]), Err(Why::Unknown), "a place cannot talk");
    world.insert(a, Caller { left: f32::NAN, tick: u32::MAX });
    let _ = thank(&mut world, &phrases, a, &[b]);
    let kept = world.get::<Caller>(a).unwrap().left;
    assert!(kept.is_nan() || kept <= 4.0);
    // A point where there should be none is left out.
    world.insert(b, Caller::default());
    told(&mut world);
    call(&mut world, &phrases, b, THANKS, at(4.0, place), [a], 60.0).unwrap();
    assert!(told(&mut world).iter().all(|(_, said)| said.place.is_none() && said.at == DVec3::ZERO));
}

#[test]
fn the_same_calls_are_heard_by_the_same_people() {
    let (mut world, phrases, _, [a, b, c]) = start();
    thank(&mut world, &phrases, a, &[c, b, a]).unwrap();
    let first = told(&mut world);
    thank(&mut world, &phrases, a, &[b, a, c, b]).unwrap();
    assert_eq!(told(&mut world), first);
}

#[test]
fn a_new_call_takes_the_place_of_the_last_one() {
    let phrases = Phrases::read(TEXT).unwrap();
    let mut world = World::new();
    let people: Vec<Entity> = (0..20).map(|_| world.spawn(())).collect();
    let mut board = Board::default();
    let say = |by, what| Said { by, what, ..Said::default() };
    board.hear(say(people[0], ENEMY), 10.0);
    board.hear(say(people[0], THANKS), 11.0);
    board.hear(say(people[1], ENEMY), 11.0);
    // A page that is older than the server may not know a call.
    board.hear(say(people[2], 77), 11.0);
    let seen = |board: &Board, now| board.shown(&phrases, now).map(|one| one.said.what).collect::<Vec<_>>();
    assert_eq!(seen(&board, 12.0), [THANKS, ENEMY]);
    assert_eq!(seen(&board, 15.0), [ENEMY], "each for as long as it lasts");
    board.forget(people[1]);
    assert_eq!(seen(&board, 12.0), [THANKS]);
    people.iter().for_each(|who| board.hear(say(*who, ENEMY), 12.0));
    assert_eq!(seen(&board, 12.0).len(), Board::MOST);
}

#[test]
fn calls_are_read_and_mistakes_explained() {
    let phrases = Phrases::read(TEXT).unwrap();
    assert_eq!(phrases.number("thanks"), Ok(THANKS));
    assert!(phrases.get(ENEMY).unwrap().marks && phrases.get(ENEMY).unwrap().says == "Enemy here");
    assert!(phrases.number("bye").unwrap_err().contains("There is enemy, thanks"));
    for (text, says) in [
        ("say 1 a \"A\"", "Lines start with call"),
        ("call", "from 1 to"),
        ("call 0 a \"A\"", "from 1 to"),
        ("call 1", "a name after its number"),
        ("call 1 a", "what it says"),
        ("call 1 a \"A\" lasts 900", "from 0.5 to 60"),
        ("call 1 a \"A\" loud", "Use lasts or marks"),
        ("call 1 a \"A\"\ncall 1 b \"B\"", "line 2"),
    ] {
        let problem = Phrases::read(text).unwrap_err();
        assert!(problem.contains(says), "{text}: {problem}");
    }
}
