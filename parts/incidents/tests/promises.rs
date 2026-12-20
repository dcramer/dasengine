use das_entity::World;
use das_incidents::{Book, Incident, News, advance, begin, cause, is_on, mend, register};
use das_place::Spot;

const TEXT: &str = "
pace
  every 20 to 40
  most 2
incident pipe      // drips first
  weight 3
  warns 5
  lasts 30
  again 60
  fix 6
incident door
  lasts 25
incident storm
  after 200
  again 200
  warns 10
  lasts 50
  alone
  punctual
";

fn world(book: &Book) -> World {
    let mut world = World::new();
    world.register::<Spot>();
    register(&mut world);
    world.tick = 100;
    begin(&mut world, book);
    world
}

fn spots(_: &World, name: &str) -> Vec<(u32, Spot)> {
    if name == "storm" {
        vec![(0, Spot::default())]
    } else {
        (1..5).map(|area| (area, Spot::default())).collect()
    }
}

/// What happened, with the second and the name of the kind.
fn play(
    world: &mut World,
    book: &Book,
    seconds: u32,
    mut each: impl FnMut(&World),
) -> Vec<(u32, &'static str, String)> {
    let mut out = Vec::new();
    for _ in 0..seconds * 60 {
        world.tick += 1;
        for news in advance(world, book, &spots) {
            let (what, it) = match news {
                News::Warns(who) => ("warns", *world.get::<Incident>(who).unwrap()),
                News::Starts(who) => ("starts", *world.get::<Incident>(who).unwrap()),
                News::Ends { incident, .. } => ("ends", incident),
            };
            out.push((world.tick / 60, what, book.kind(&it).unwrap().name.clone()));
        }
        each(world);
    }
    out
}

#[test]
fn it_never_gets_too_much() {
    let book = Book::read(TEXT).unwrap();
    let mut world = world(&book);
    let news = play(&mut world, &book, 3600, |world| {
        let now: Vec<_> = world.view::<&Incident>().map(|(_, it)| *it).collect();
        let storm = now.iter().any(|it| book.kind(it).unwrap().alone);
        assert!(now.len() <= 2 || storm && now.len() <= 3, "{now:?}");
        // Not two in one area.
        let areas = |area: u32| now.iter().filter(|it| it.area == area).count();
        assert!((1..5).all(|area| areas(area) < 2), "{now:?}");
    });
    let begins: Vec<_> = news.iter().filter(|(_, what, _)| *what == "warns").collect();
    assert!((60..180).contains(&begins.len()), "{} in an hour", begins.len());
    for pair in begins.windows(2).filter(|pair| pair[1].2 != "storm") {
        assert!(pair[1].0 - pair[0].0 >= 19, "{pair:?}");
    }
    for name in ["pipe", "door", "storm"] {
        assert!(begins.iter().filter(|(_, _, it)| it == name).count() > 5, "{name} hardly ever came");
    }
    // Nothing begins while the storm is on.
    let storms: Vec<_> = news.iter().filter(|(_, _, name)| name == "storm").collect();
    for storm in storms.as_chunks::<3>().0 {
        let during =
            begins.iter().filter(|(at, _, name)| name != "storm" && (storm[0].0..storm[2].0).contains(at));
        assert_eq!(during.count(), 0, "{storm:?}");
        assert_eq!((storm[1].0 - storm[0].0, storm[2].0 - storm[1].0), (10, 50));
    }
}

#[test]
fn it_can_be_mended() {
    let book = Book::read(TEXT).unwrap();
    let mut world = world(&book);
    let pipe = cause(&mut world, &book, "pipe", 3, Spot::default()).unwrap();
    assert!(!mend(&mut world, &book, pipe, 100.0), "it is only a warning yet");
    play(&mut world, &book, 6, |_| {});
    assert!(is_on(&world, &book, "pipe", 3) && !is_on(&world, &book, "pipe", 2));
    assert!(mend(&mut world, &book, pipe, 3.0));
    assert!(!mend(&mut world, &book, pipe, f32::NAN) && mend(&mut world, &book, pipe, -5.0));
    play(&mut world, &book, 1, |_| {});
    assert_eq!(world.get::<Incident>(pipe).unwrap().mended, 0.5);
    mend(&mut world, &book, pipe, 3.0);
    world.tick += 1;
    let news = advance(&mut world, &book, &spots);
    assert!(news.iter().any(|news| matches!(news, News::Ends { mended: true, .. })), "{news:?}");
    assert!(!is_on(&world, &book, "pipe", 3) && !mend(&mut world, &book, pipe, 1.0));
    let door = cause(&mut world, &book, "door", 1, Spot::default()).unwrap();
    play(&mut world, &book, 1, |_| {});
    assert!(!mend(&mut world, &book, door, 9.0), "nobody can mend a door");
    assert!(cause(&mut world, &book, "volcano", 1, Spot::default()).is_none());
}

#[test]
fn the_same_world_has_the_same_bad_luck() {
    let book = Book::read(TEXT).unwrap();
    let hour = || play(&mut world(&book), &book, 1800, |_| {});
    assert_eq!(hour(), hour());
}

#[test]
fn a_new_match_starts_afresh() {
    let book = Book::read(TEXT).unwrap();
    let mut world = world(&book);
    play(&mut world, &book, 230, |_| {});
    begin(&mut world, &book);
    assert_eq!(world.view::<&Incident>().count(), 0);
    let news = play(&mut world, &book, 190, |_| {});
    assert!(news.iter().all(|(_, _, name)| name != "storm"), "{news:?}");
}

#[test]
fn mistakes_are_told_with_their_line() {
    for (text, says) in [
        ("lasts 4", "line 1: begin with"),
        ("incident a\n  lasts long", "line 2: \"long\" is no number"),
        ("incident a\n  sings", "line 2: \"sings\" is not known here. An incident has: weight"),
        ("incident a\nincident a", "line 2: there already is"),
        ("pace\n  every 9 to 3", "line 2: write the shorter"),
        ("pace\n  most 0", "line 2: \"0\" is no whole"),
        ("pace\n  lasts 3", "line 2: \"lasts 3\" is not known here. A pace"),
    ] {
        let told = Book::read(text).unwrap_err();
        assert!(told.starts_with(says), "{told}");
    }
    // Nothing that can happen is no problem.
    let book = Book::read("").unwrap();
    let mut world = world(&book);
    assert!(play(&mut world, &book, 600, |_| {}).is_empty());
}
