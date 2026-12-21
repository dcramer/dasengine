use das_math::{Random, Vec3};
use das_placing::{Placed, PlacingRules, Spot};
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
