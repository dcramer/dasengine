//! Tests behind the promises in trust.toml.

use das_entity::{Entity, World};
use das_math::{DVec3, Quat, Vec3};
use das_movement::Walker;
use das_place::Spot;
use das_scenes::{Acting, Scenes, Sounds, Stage, acting, begin, run, shot, skip, watched_by};

const TICK: f32 = 1.0 / 60.0;
const TEXT: &str = r#"
scene 1 welcome
  lasts 8
  camera 0 at 6 2 5 to 0 1 0 view 50
  camera 2 at 3 2 5 to 0 1 0 view 40
  camera 4 at 0 2 7 to keeper view 30
  camera 6 at 0 2 8 to keeper view 30
  cut 6 at -2 1 1 to keeper
  actor keeper
    starts -4 0 0 faces 90
    walks 1 to 4 at 2 0 0
    turns 4.2 180
    does 5 works at bench
    says 5 for 2 "There you are." feels joy 0.4
  sound 2 door loud 0.5 at -5 1 0
  sound 2.5 wind
  dark 0 1
  dark 1 0
  tells 3 open gate
  tells 7 close gate
scene 2 crash
  lasts 3
  whole
  camera 0 at 0 1 0 to 0 1 -5
"#;

fn world() -> (World, Scenes, [Entity; 2], Entity) {
    let mut world = World::new();
    world.register::<Spot>();
    world.register::<Walker>();
    das_scenes::register(&mut world);
    world.tick = 100;
    let watchers = [world.spawn(()), world.spawn(())];
    let keeper = world.spawn((Spot::default(), Walker::default()));
    (world, Scenes::read(TEXT).unwrap(), watchers, keeper)
}

/// The scene stands ten metres to the right, a quarter turn to the left.
fn set() -> Spot {
    let turn = Quat::around(Vec3::Y, std::f32::consts::FRAC_PI_2);
    Spot { at: DVec3::new(10.0, 0.0, 0.0), turn, ..Spot::default() }
}

/// Runs for some seconds, and says when it told which words.
fn play(world: &mut World, scenes: &Scenes, seconds: f32) -> Vec<(u32, String)> {
    let mut told = Vec::new();
    for _ in 0..(seconds / TICK).round() as u32 {
        world.tick += 1;
        told.extend(run(world, scenes, TICK).into_iter().map(|cue| (world.tick - 100, cue.words)));
    }
    told
}

#[test]
fn actors_walk_and_the_rules_hear_their_words_once() {
    let (mut world, scenes, watchers, keeper) = world();
    let stage = begin(&mut world, &scenes, "welcome", set(), &watchers, &[("keeper", keeper)]).unwrap();
    assert_eq!(watched_by(&world, watchers[0]), Some(stage));
    let mut told = play(&mut world, &scenes, 2.5);
    let walker = *world.get::<Walker>(keeper).unwrap();
    // Halfway from -4 to 2, and to the right is now away from us.
    let at = world.get::<Spot>(keeper).unwrap().at;
    assert!((at - DVec3::new(10.0, 0.0, 1.0)).length() < 0.02, "{at:?}");
    assert!(walker.velocity.z < -2.0 && walker.velocity.length() < 2.6, "{:?}", walker.velocity);
    let ahead = world.get::<Spot>(keeper).unwrap().turn.forward();
    assert!(ahead.dot(walker.velocity.direction_or(Vec3::Y)) > 0.999, "they look where they walk: {ahead:?}");
    told.extend(play(&mut world, &scenes, 6.0));
    assert_eq!(told, [(180, "open gate".to_owned()), (420, "close gate".to_owned())]);
    assert_eq!(watched_by(&world, watchers[0]), None);
    assert!(!world.is_alive(stage) && !world.has::<Acting>(keeper));
    assert_eq!(world.get::<Walker>(keeper).unwrap().velocity, Vec3::ZERO);
}

#[test]
fn whoever_skips_misses_nothing_that_matters() {
    let (mut world, scenes, watchers, keeper) = world();
    begin(&mut world, &scenes, "welcome", set(), &watchers, &[("keeper", keeper)]).unwrap();
    assert!(play(&mut world, &scenes, 0.5).is_empty());
    assert!(skip(&mut world, &scenes, watchers[0]));
    assert!(!skip(&mut world, &scenes, watchers[0]), "they have left already");
    assert!(play(&mut world, &scenes, 0.5).is_empty(), "the other one still watches");
    assert!(skip(&mut world, &scenes, watchers[1]));
    let told: Vec<String> = play(&mut world, &scenes, 0.1).into_iter().map(|(_, words)| words).collect();
    assert_eq!(told, ["open gate", "close gate"]);
    let at = world.get::<Spot>(keeper).unwrap().at;
    assert!(
        (at - DVec3::new(10.0, 0.0, -2.0)).length() < 1e-3,
        "they stand where they would have been: {at:?}"
    );
    begin(&mut world, &scenes, "crash", set(), &watchers, &[]).unwrap();
    assert!(!skip(&mut world, &scenes, watchers[0]), "it says whole");
}

#[test]
fn a_gliding_camera_never_jerks() {
    let scenes = Scenes::read(TEXT).unwrap();
    let scene = scenes.called("welcome").unwrap();
    let speed = |time: f32| (scene.look(time + 0.01).0 - scene.look(time).0) / 0.01;
    // It goes on through the point in the middle.
    assert!(speed(1.99).length() > 1.0, "{:?}", speed(1.99));
    for i in 0..590 {
        let (a, b) = (speed(i as f32 * 0.01), speed(i as f32 * 0.01 + 0.01));
        assert!((a - b).length() < 0.15, "from {a:?} to {b:?} at {} s", i as f32 * 0.01);
    }
    assert!((scene.look(2.0).0 - Vec3::new(3.0, 2.0, 5.0)).length() < 1e-4);
    assert_eq!(scene.look(6.0).0, Vec3::new(-2.0, 1.0, 1.0));
    assert_eq!(scene.look(7.0).2, 30.0, "without view it stays as it was");
}

#[test]
fn a_camera_looks_at_the_eyes_of_an_actor() {
    let (mut world, scenes, watchers, keeper) = world();
    begin(&mut world, &scenes, "welcome", set(), &watchers[..1], &[("keeper", keeper)]).unwrap();
    play(&mut world, &scenes, 6.5);
    let time = f64::from(world.tick) * f64::from(TICK);
    let seen = shot(&world, &scenes, watchers[0], time, TICK).unwrap();
    let eyes = world.get::<Spot>(keeper).unwrap().at + DVec3::new(0.0, 1.6, 0.0);
    let way = (eyes - seen.spot.at).narrow().direction_or(Vec3::Y);
    assert!(seen.spot.turn.forward().dot(way) > 0.9999, "{:?} and {way:?}", seen.spot.turn.forward());
    let (who, line) = seen.says.unwrap();
    assert_eq!((who, line.says.as_str(), line.feels.as_str()), ("keeper", "There you are.", "joy 0.4"));
    assert_eq!((seen.dark, seen.can_skip), (0.0, true));
    assert_eq!(acting(&world, &scenes, keeper, time, TICK).unwrap().does, "works at bench");
    assert!(shot(&world, &scenes, watchers[1], time, TICK).is_none());
    let start = shot(&world, &scenes, watchers[0], 100.0 * f64::from(TICK) + 0.25, TICK).unwrap();
    assert!((start.dark - 0.75).abs() < 0.01, "{}", start.dark);
}

#[test]
fn sounds_begin_once() {
    let (mut world, scenes, watchers, keeper) = world();
    begin(&mut world, &scenes, "welcome", set(), &watchers, &[("keeper", keeper)]).unwrap();
    let (mut sounds, mut heard) = (Sounds::default(), Vec::new());
    for i in 0..400 {
        let time = 100.0 * f64::from(TICK) + f64::from(i) * 0.013;
        heard.extend(sounds.step(&world, &scenes, watchers[0], time, TICK));
    }
    let [(door, loud, Some(at)), ("wind", 1.0, None)] = heard[..] else { panic!("{heard:?}") };
    assert_eq!((door, loud), ("door", 0.5));
    assert!((at.at - DVec3::new(10.0, 1.0, 5.0)).length() < 1e-3, "{at:?}");
}

#[test]
fn a_scene_whose_text_is_gone_lets_everybody_go() {
    let (mut world, scenes, watchers, keeper) = world();
    let stage = begin(&mut world, &scenes, "welcome", set(), &watchers, &[("keeper", keeper)]).unwrap();
    world.get_mut::<Stage>(stage).unwrap().scene = 77;
    assert!(shot(&world, &scenes, watchers[0], 5.0, TICK).is_none());
    assert!(acting(&world, &scenes, keeper, f64::NAN, TICK).is_none());
    assert!(play(&mut world, &scenes, 0.1).is_empty());
    assert!(watched_by(&world, watchers[0]).is_none() && !world.has::<Acting>(keeper));
}

#[test]
fn a_missing_actor_is_named() {
    let (mut world, scenes, watchers, keeper) = world();
    let wrong = begin(&mut world, &scenes, "welcome", set(), &watchers, &[]).unwrap_err();
    assert!(wrong.contains("nobody plays keeper"), "{wrong}");
    let wrong = begin(&mut world, &scenes, "welcom", set(), &watchers, &[]).unwrap_err();
    assert!(wrong.contains("There is welcome, crash"), "{wrong}");
    begin(&mut world, &scenes, "welcome", set(), &watchers, &[("keeper", keeper)]).unwrap();
    let wrong = begin(&mut world, &scenes, "welcome", set(), &watchers, &[("keeper", keeper)]).unwrap_err();
    assert!(wrong.contains("in another scene"), "{wrong}");
}

#[test]
fn mistakes_in_the_text_are_explained() {
    let start = "scene 1 a\nlasts 5\ncamera 0 at 0 1 0 to 0 1 -1\n";
    for (text, says) in [
        ("lasts 5", "before this comes: scene"),
        ("scene 1 a\ncamera 0 at 0 1 0 to 0 1 -1", "how long it is"),
        ("scene 1 a\nlasts 5", "needs a camera at 0"),
        (&format!("{start}scene 1 b"), "has this number"),
        (&format!("{start}cut 2 at 0 1 0 to nobody"), "no actor nobody"),
        (&format!("{start}cut 6 at 0 1 0 to 0 0 0"), "lasts only 5 s"),
        (&format!("{start}walks 0 to 1 at 0 0 0"), "before this comes: actor"),
        (&format!("{start}actor b\nwalks 0 to 1 at 90 0 0"), "nobody is faster"),
        (&format!("{start}actor b\nwalks 0 to 2 at 1 0 0\nturns 1 90"), "still busy"),
        (&format!("{start}actor b\nsays 1 for 2 \"A\"\nsays 2 for 1 \"B\""), "not finished"),
        (&format!("{start}dance 1"), "dance is not known"),
        (&format!("{start}dark 1 0.5 0.7"), "nothing comes after"),
    ] {
        let wrong = Scenes::read(text).expect_err(text);
        assert!(wrong.starts_with("line ") && wrong.contains(says), "{text}: {wrong}");
    }
}
