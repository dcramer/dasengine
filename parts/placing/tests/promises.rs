use das_math::{Quat, Random, Vec3};
use das_placing::{FitRules, Here, Placed, PlacingRules, Spot, Thing};
use std::collections::BTreeSet;

const TEXT: &str = "
put wall
  at door
  count 3 to 6
  in north 1 to 2      // always one there
  apart 12
  not home
put ore
  at room
  count 6 to 8
  even left right 1
  in home 2
put fire
  at room
  not home
  count 2
  from wall 9
  likes north 20
";

/// Eight by eight rooms with a door each.
fn spots() -> Vec<Spot> {
    let mut out = Vec::new();
    for i in 0..64 {
        let at = Vec3::new((i % 8) as f32 * 10.0, 0.0, (i / 8) as f32 * 10.0);
        let mut tags = vec![if i % 8 < 4 { "left" } else { "right" }];
        if i / 8 == 0 {
            tags.push("north");
        }
        if i == 24 || i == 31 {
            tags.push("home");
        }
        out.push(Spot::new(at, &[&tags[..], &["room"]].concat()));
        out.push(Spot::new(at + Vec3::X * 5.0, &[&tags[..], &["door"]].concat()));
    }
    out
}

fn has(placed: &Placed, name: &str, tag: &str) -> usize {
    placed.of(name).filter(|spot| spot.has(tag)).count()
}

#[test]
fn every_answer_keeps_every_rule() {
    let (rules, spots) = (PlacingRules::read(TEXT).unwrap(), spots());
    let mut north = 0;
    for number in 0..1000 {
        let level = rules.solve(number, &spots, &|_| true).unwrap();
        let walls: Vec<_> = level.of("wall").collect();
        assert!((3..=6).contains(&walls.len()) && (1..=2).contains(&has(&level, "wall", "north")));
        assert_eq!(has(&level, "wall", "home"), 0);
        for (i, wall) in walls.iter().enumerate() {
            assert!(walls[..i].iter().all(|other| other.at.distance(wall.at) >= 12.0), "{number}: too near");
            assert!(
                level.of("fire").all(|fire| fire.at.distance(wall.at) >= 9.0),
                "{number}: a fire at a wall"
            );
        }
        assert_eq!(has(&level, "ore", "home"), 2);
        assert!(has(&level, "ore", "left").abs_diff(has(&level, "ore", "right")) <= 1, "{number}: uneven");
        let mut taken: Vec<usize> = level.all.iter().map(|it| it.spot).collect();
        taken.sort_unstable();
        taken.dedup();
        assert_eq!(taken.len(), level.all.len(), "two things at one spot");
        north += has(&level, "fire", "north");
    }
    // An eighth of all rooms, liked twenty times as much.
    assert!(north > 1000, "{north} of 2000 fires are where they like to be");
}

#[test]
fn answers_differ() {
    let (rules, spots) = (PlacingRules::read(TEXT).unwrap(), spots());
    let all: BTreeSet<Vec<usize>> = (0..200)
        .map(|number| rules.solve(number, &spots, &|_| true).unwrap().all.iter().map(|it| it.spot).collect())
        .collect();
    assert!(all.len() > 195, "{} of 200", all.len());
}

#[test]
fn the_same_number_gives_the_same_answer() {
    let (rules, spots) = (PlacingRules::read(TEXT).unwrap(), spots());
    for number in 0..20 {
        let [a, b] = [0, 1].map(|_| rules.solve(number, &spots, &|_| true).unwrap().all);
        assert_eq!(a, b);
    }
}

/// The game can forbid what no rule can say, and rules that nothing can keep are told.
#[test]
fn what_cannot_be_done_is_told() {
    let (rules, spots) = (PlacingRules::read(TEXT).unwrap(), spots());
    let level = rules.solve(3, &spots, &|placed| placed.of("ore").all(|spot| spot.at.z < 45.0)).unwrap();
    assert!(level.of("ore").all(|spot| spot.at.z < 45.0));
    let rules = PlacingRules::read("put wall\n  at door\n  count 5\n  in north 5\n  apart 30").unwrap();
    let error = rules.solve(3, &spots, &|_| true).unwrap_err();
    assert!(error.contains("\"wall\" needs 5 in \"north\"") && error.contains("Add spots"), "{error}");
}

#[test]
fn mistakes_are_told_with_their_line() {
    for (text, expected) in [
        ("count 3", "line 1: begin with \"put\""),
        ("put a\n  count 4 to 2", "line 2: write the smaller number first"),
        ("put a\n  count many", "line 2: \"many\" is no whole number"),
        ("put a\n  from b 3", "line 2: nothing above this is called \"b\""),
        ("put a\n  color red", "line 2: \"color red\" is not known here. There is: at doorway"),
        ("put a\nput a", "line 2: there already is"),
        ("put a\n  count 1\n  in x 3", "Raise its count"),
        ("put a\n  apart NaN", "line 2: \"NaN\""),
    ] {
        let error = PlacingRules::read(text).unwrap_err();
        assert!(error.contains(expected), "{text:?} gives {error:?}");
    }
    // Any rubbish gives an answer or an error, and never a crash.
    let words =
        ["put", "a", "count", "1", "to", "99999999999", "in", "even", "-3", "\n", "//", "from", "likes", "é"];
    let mut random = Random::new(5);
    for _ in 0..2000 {
        let text: Vec<&str> =
            (0..random.below(20)).map(|_| words[random.below(words.len() as u32) as usize]).collect();
        if let Ok(rules) = PlacingRules::read(&text.join(" ")) {
            let _ = rules.solve(1, &[], &|_| true);
        }
    }
}

#[test]
fn both_sides_can_get_exactly_the_same() {
    let rules = PlacingRules::read("put box\n  at yard\n  even left right 0\n  count 4 to 5\n").unwrap();
    let spots: Vec<Spot> = (0..20)
        .map(|i| Spot::new(Vec3::new(i as f32, 0.0, 0.0), &["yard", if i < 10 { "left" } else { "right" }]))
        .collect();
    for number in 0..30 {
        let placed = rules.solve(number, &spots, &|_| true).unwrap();
        let left = placed.of("box").filter(|spot| spot.has("left")).count();
        assert_eq!((left, placed.of("box").count()), (2, 4), "{number}");
    }
}

const FITS: &str = "
fit beam
  touch -1.1 -0.2 0
  touch 1.1 -0.2 0
fit panel*
  clear -0.9 1 -0.3 to 0.9 2 -0.1
fit panel-loose
  anywhere
fit roof
  rim
";

/// A hall along Z that is 2 m wide and 3 m high, with a pillar.
fn hall(_: usize, at: Vec3) -> Here {
    let pillar = (at.z - 5.0).abs() < 0.2 && at.x > 0.6;
    match at.x.abs() < 1.0 && (0.0..3.0).contains(&at.y) {
        true if !pillar => Here::Air,
        _ => Here::Solid,
    }
}

#[test]
fn everything_that_does_not_fit_is_found() {
    let rules = FitRules::read(FITS).unwrap();
    let quarter = Quat::around(Vec3::Y, std::f32::consts::FRAC_PI_2);
    let check = |name: &str, at: Vec3, turn: Quat, size: Vec3| {
        rules
            .check(&[Thing { name, at, turn, size }], hall)
            .into_iter()
            .map(|one| one.what)
            .collect::<Vec<_>>()
    };
    let one = Vec3::new(2.0, 0.4, 2.0);
    let beam = |x: f32, turn: Quat| check("beam", Vec3::new(x, 3.0, 0.0), turn, one).len();
    assert_eq!([beam(0.0, Quat::NONE), beam(0.5, Quat::NONE), beam(0.0, quarter)], [0, 1, 2]);
    // On the wall at X = 1, with its front to the hall, and one of them behind the pillar.
    let panel = |name: &str, z: f32| check(name, Vec3::new(1.0, 0.0, z), quarter, one).len();
    assert_eq!([panel("panel-2", 0.0), panel("panel-2", 5.5), panel("panel-loose", 5.5)], [0, 1, 0]);
    let roof =
        |z: f32, wide: f32| check("roof", Vec3::new(0.0, 2.5, z), Quat::NONE, Vec3::new(wide, 0.4, 2.0));
    assert!(roof(0.0, 2.0)[0].contains("4.0 m"), "both ends of it are in the open: {:?}", roof(0.0, 2.0));
    assert!(check("roof", Vec3::new(0.0, 3.5, 0.0), Quat::NONE, one).is_empty(), "nobody sees it up there");
    assert!(check("chair", Vec3::ZERO, Quat::NONE, one)[0].contains("fit chair"), "what has no rule is told");
}

#[test]
fn mistakes_in_what_things_need_are_told_with_their_line() {
    for (text, says) in [
        ("touch 1 0 0", "line 1: begin with"),
        ("fit a\n  touch 1 x 0", "line 2: \"x\""),
        ("fit a\n  glue", "line 2: \"glue\""),
        ("fit a\nfit a", "line 2: there already is"),
    ] {
        let error = FitRules::read(text).unwrap_err();
        assert!(error.starts_with(says), "{error}");
    }
}
