//! The commands for agents. Errors must name a fix that works.

use das_entity::{Entity, World};
use das_game::{Game, Lamp, Shape};
use das_math::{DVec3, Vec3};
use das_place::{Place, Spot};
use das_server::{Account, Host, Rules, Tools};

das_entity::component! { pub struct Nothing {} }
struct Still;
impl Game for Still {
    const NAME: &'static str = "Still";
    type Input = Nothing;
    fn register(_: &mut World) {}
    fn act(_: &mut World, _: Entity, _: &Nothing, _: f32) {}
}
impl Rules for Still {
    type Game = Self;
    fn start(world: &mut World) {
        let room =
            world.spawn((Spot::default(), Place { gravity: Vec3::new(0.0, -9.81, 0.0), ..Place::default() }));
        let mut put = |x: f64, y: f64, z: f64| {
            world.spawn((Spot { at: DVec3::new(x, y, z), place: room, ..Spot::default() }, Shape::default()))
        };
        put(0.0, 0.0, 0.0); // e2 looks along -Z
        put(0.0, 0.0, -3.0); // e3 is ahead
        put(2.0, 0.0, 0.0); // e4 is right
        put(0.0, 5.0, 0.0); // e5 is above
        put(-40.0, 0.0, 40.0); // e6 is far
    }
    fn join(world: &mut World, _: Account) -> Entity {
        world.spawn(Spot::default())
    }
    fn tick(world: &mut World, _: f32) {
        // One rule, to have something disagree with an edit.
        world.each::<&mut Lamp>(|_, mut lamp| lamp.strength = lamp.strength.min(50.0));
    }
}

struct Desk {
    host: Host<Still>,
    tools: Tools,
}

impl Desk {
    fn new() -> Self {
        let mut host = Host::<Still>::new().recorded();
        host.step();
        Self { host, tools: Tools::default() }
    }

    fn say(&mut self, command: &str) -> String {
        self.tools.command(&mut self.host, command)
    }
}

#[test]
fn look_says_where_things_are_in_words() {
    let mut desk = Desk::new();
    let near = desk.say("look near e2 10");
    let line = |id: &str| {
        near.lines().find(|line| line.contains(&format!("{id} "))).unwrap_or_else(|| panic!("{near}"))
    };
    assert!(line("e3").contains("ahead") && line("e3").contains("3.00 m"), "{near}");
    assert!(line("e4").contains("right"), "{near}");
    assert!(line("e5").contains("above"), "{near}");
    assert!(!near.contains("e6 "), "{near}");
    let order: Vec<usize> = ["e4 ", "e3 ", "e5 "].iter().map(|id| near.find(id).unwrap()).collect();
    assert!(order.is_sorted(), "nearest first: {near}");
    assert!(desk.say("look with Shape").contains("5 with Shape"));
    assert!(desk.say("look e3").contains("size"));
}

#[test]
fn edits_are_read_back_and_undone() {
    let mut desk = Desk::new();
    let before = desk.host.world.fingerprint();
    let answer = desk.say("edit e3 Spot.at=1,2,3 Shape.color=1,0.5,0");
    assert!(answer.starts_with("ok edit 1") && answer.contains("0,0,-3 -> 1,2,3"), "{answer}");
    assert!(desk.say("edit undo 1").starts_with("ok"));
    assert_eq!(desk.host.world.fingerprint(), before);
    assert!(desk.say("edit undo 1").contains("already"));

    // Every part works, or none does.
    let answer = desk.say("edit e3 Spot.at=9,9,9 Shape.size=big");
    assert!(answer.starts_with("FAILED"), "{answer}");
    assert_eq!(desk.host.world.fingerprint(), before);

    let made = desk.say("edit new like e3 Spot.at=0,1,0 +Lamp");
    assert!(made.contains("made e7 Lamp"), "{made}");
    assert!(desk.say("edit end e7").starts_with("ok"));
    assert!(desk.say("look e7").starts_with("FAILED e7 does not exist"));

    let before = desk.host.world.fingerprint();
    let many = desk.say("edit new 40 like e3 Spot.at=100,2,0 spread=8");
    assert!(many.contains("and 35 more") && many.lines().count() < 12, "{many}");
    let far = |spot: &Spot| spot.at.distance(DVec3::new(100.0, 2.0, 0.0));
    assert_eq!(desk.host.world.view::<&Spot>().filter(|(_, spot)| far(spot) <= 8.0).count(), 40);
    let undo = many.split("undo  ").nth(1).expect("it says how to undo").to_owned();
    assert!(desk.say(&undo).starts_with("ok"));
    assert_eq!(desk.host.world.fingerprint(), before);
    assert!(desk.say("edit new 9 spread=3").starts_with("FAILED"));
}

#[test]
fn an_edit_that_a_rule_changes_back_is_reported() {
    let mut desk = Desk::new();
    desk.say("edit e3 +Lamp");
    let answer = desk.say("edit e3 Lamp.strength=900");
    assert!(answer.contains("-> 900"));
    assert!(desk.tools.is_watching());
    desk.host.step();
    let note = desk.tools.second_look(&desk.host);
    assert!(note.contains("Lamp.strength 50"), "{note}");
}

#[test]
fn time_goes_back_and_comes_out_the_same() {
    let mut desk = Desk::new();
    (0..200).for_each(|_| desk.host.step());
    desk.say("edit e3 Spot.at=5,5,5");
    (0..100).for_each(|_| desk.host.step());
    assert!(desk.say("time check").starts_with("ok"));
    assert!(desk.say("time back 2").contains("paused"));
    assert_eq!(desk.host.world.get::<Spot>("e3".parse().unwrap()).unwrap().at.x, 0.0);
    assert!(desk.say("time back 100").contains("tick 1,"), "goes to the earliest there is");
    assert!(desk.say("time run").contains("running"));
}

#[test]
fn every_suggested_fix_works() {
    let mut desk = Desk::new();
    let fix = |desk: &mut Desk, wrong: &str, word: &str| {
        let answer = desk.say(wrong);
        assert!(answer.starts_with("FAILED"), "{answer}");
        let suggested = answer.split("Did you mean ").nth(1).and_then(|rest| rest.split('?').next());
        let right = wrong.replace(word, suggested.unwrap_or_else(|| panic!("no suggestion: {answer}")));
        let answer = desk.say(&right);
        assert!(!answer.starts_with("FAILED"), "{right} gave {answer}");
    };
    fix(&mut desk, "edit e3 Shap.rounding=0.1", "Shap");
    fix(&mut desk, "edit e3 Shape.colour=1,1,1", "colour");
    fix(&mut desk, "look with lamb", "lamb");
    let example = |desk: &mut Desk, wrong: &str, after: &str| {
        let answer = desk.say(wrong);
        let example = answer.split(after).nth(1).unwrap_or_else(|| panic!("no example: {answer}"));
        let right = format!("edit e3 {}", example.split(". ").next().unwrap());
        assert!(desk.say(&right).starts_with("ok"), "{right}");
    };
    example(&mut desk, "edit e3 Spot.at", "Write it like ");
    let numbers = desk.say("edit e3 Spot.at=1,2");
    let numbers = numbers.split("numbers like ").nth(1).unwrap().split(". ").next().unwrap().to_owned();
    assert!(desk.say(&format!("edit e3 Spot.at={numbers}")).starts_with("ok"));
    for nonsense in [
        "",
        "jump",
        "look e",
        "look near",
        "edit",
        "edit e3",
        "edit new",
        "time fly",
        "edit undo x",
        "edit e3 Spot.at=NaN,0,0",
    ] {
        let answer = desk.say(nonsense);
        assert!(nonsense.is_empty() || answer.starts_with("FAILED"), "{nonsense}: {answer}");
        assert!(answer.len() > 20, "{nonsense}: {answer}");
    }
}

#[test]
fn a_place_from_above_has_every_thing_with_its_size() {
    let mut desk = Desk::new();
    let map = desk.say("look above");
    let map = map.split_once(": ").unwrap().1;
    let lines: Vec<Vec<&str>> = map.lines().map(|line| line.split(' ').collect()).collect();
    assert_eq!(lines[0], ["place", "e1"], "{map}");
    let far = lines.iter().find(|line| line[0] == "e6").unwrap_or_else(|| panic!("{map}"));
    assert_eq!(far[1..4], ["-40", "0", "40"], "{map}");
    // Id, place, turn, size, middle, colour, kind.
    assert!(far.len() == 18 && far[8].parse::<f32>().unwrap() > 0.0, "{map}");
    // What the page sends when somebody drags it.
    desk.say("edit e6 Spot.at=3,0,4");
    assert!(desk.say("look above e1").contains("\ne6 3 0 4 "));
    assert!(desk.say("look above e99").contains("does not exist"));
}
