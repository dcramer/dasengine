//! Tests behind the promises in trust.toml.

use das_behaviours::{
    Around, Behaves, Book, Busy, Call, Craving, Kind, Live, Need, Order, Row, Shown, Step, Takes, When, Word,
    Words, explain, happen, live, number, number_of,
};
use das_combat::{Health, Hurt, apply};
use das_entity::{Entity, World};
use das_math::{DVec3, Random, Vec3};
use das_movement::{Legs, Walker, walk_all};
use das_physics::{Collider, form, layer};
use das_place::{Place, Spot};
use std::time::Instant;

const TICK: f32 = 1.0 / 60.0;

const WORDS: Words = Words {
    groups: &["person", "tree"],
    asks: &[Word { name: "raining", takes: &[], says: "it rains" }],
    does: &[
        Word { name: "sound", takes: &[Takes::Name, Takes::Number], says: "plays a sound, so loud" },
        Word { name: "open", takes: &[], says: "opens" },
    ],
    events: &["thrown"],
    shows: &[("graze", 1), ("afraid", 2)],
    bonuses: &[("speed", 7)],
};

const DEER: &str = "
kind deer
  set shy 8 to 14
  set quick 6 to 8
  need hunger fills 60 to 100
  row flee if near person shy do flee quick for 3 shows afraid
  row warned if hurt 6 do flee quick
  row eat if wants hunger 0.7 do rest meets hunger 10 shows graze // until it has had enough
  row walk do wander 15 1.5
";

fn read(text: &str) -> Book {
    Book::read(text, &WORDS).unwrap_or_else(|problem| panic!("{problem}"))
}

struct Field {
    world: World,
    place: Entity,
    person: Entity,
    raining: bool,
}

impl Field {
    fn new() -> Self {
        let mut world = World::new();
        world.register::<Spot>();
        world.register::<Place>();
        das_physics::register(&mut world);
        das_movement::register(&mut world);
        das_combat::register(&mut world);
        das_bonuses::register(&mut world);
        das_paths::register(&mut world);
        das_behaviours::register(&mut world);
        world.tick = 1;
        let gravity = Vec3::new(0.0, -9.81, 0.0);
        let place = world.spawn((Spot::default(), Place { gravity, ..Place::default() }));
        let floor = Collider { size: Vec3::new(600.0, 1.0, 600.0), ..Collider::default() };
        world.spawn((Spot { at: DVec3::new(0.0, -0.5, 0.0), place, ..Spot::default() }, floor));
        let person = world.spawn((Spot { at: DVec3::new(40.0, 0.0, 0.0), place, ..Spot::default() },));
        Self { world, place, person, raining: false }
    }

    /// With a body.
    fn creature(&mut self, kind: &str, seed: u64, x: f32, z: f32) -> Entity {
        let legs = Legs { walk: 2.0, run: 9.0, ..Legs::default() };
        let size = Vec3::new(legs.radius * 2.0, legs.height, legs.radius * 2.0);
        let middle = Vec3::new(0.0, legs.height / 2.0, 0.0);
        let body = Collider { size, middle, form: form::CAPSULE, layers: layer::BODY };
        let who = self.thing(kind, seed, x, z);
        self.world.insert(who, Walker::default());
        self.world.insert(who, legs);
        self.world.insert(who, body);
        who
    }

    fn thing(&mut self, kind: &str, seed: u64, x: f32, z: f32) -> Entity {
        let at = Vec3::new(x, 0.0, z).wide();
        self.world.spawn((Spot { at, place: self.place, ..Spot::default() }, Behaves::new(kind, seed)))
    }

    fn step(&mut self, book: &Book) -> Live {
        self.world.tick += 1;
        self.world.refresh_all();
        let raining = self.raining;
        let person = [self.person];
        let around = Around {
            groups: &[("person", &person)],
            watch: &person,
            answer: &|_, asked| (asked.word == "raining" && raining).then_some(Entity::NONE),
            ..Around::NOBODY
        };
        let done = live(&mut self.world, book, &around, TICK);
        apply(&mut self.world);
        walk_all(&mut self.world, &done.wishes, TICK);
        self.world.forget_mail();
        done
    }

    fn run(&mut self, book: &Book, seconds: f32) -> Vec<Order> {
        (0..(seconds * 60.0) as u32).flat_map(|_| self.step(book).orders).collect()
    }

    fn put_person(&mut self, x: f32, z: f32) {
        let at = Vec3::new(x, 0.0, z).wide();
        self.world.get_mut::<Spot>(self.person).unwrap().at = at;
    }

    fn at(&self, who: Entity) -> DVec3 {
        self.world.get::<Spot>(who).unwrap().at
    }

    fn does(&self, who: Entity, row: &str) -> bool {
        self.world.get_or_default::<Busy>(who).row == number_of(row)
    }
}

#[test]
fn a_text_is_the_same_as_the_values() {
    let written = read(DEER);
    let flee = Row::new("flee", Call::new("flee", ["quick".into()]))
        .when(Call::new("near", ["person".into(), "shy".into()]))
        .lasts(3.0)
        .shows("afraid");
    let warned =
        Row::new("warned", Call::new("flee", ["quick".into()])).when(Call::new("hurt", [6.0.into()]));
    let eat = Row::new("eat", Call::new("rest", []))
        .when(Call::new("wants", ["hunger".into(), 0.7.into()]))
        .meets("hunger", 10.0)
        .shows("graze");
    let walk = Row::new("walk", Call::new("wander", [15.0.into(), 1.5.into()]));
    let mut kind = Kind::new("deer").set("shy", 8.0, 14.0).set("quick", 6.0, 8.0);
    kind.needs.push(Need { name: "hunger".to_owned(), low: 60.0, high: 100.0 });
    kind.rows = vec![flee, warned, eat, walk];
    assert_eq!(written.kinds(), [kind.clone()]);
    let made = Book::new(vec![kind], &WORDS).unwrap();
    assert_eq!(read(&made.text()).kinds(), made.kinds());
    // Everything that a line can have.
    let all = "
kind \"old oak\" like tree-man
  without walk
  set far -2.5 to 1e3
  row stay if not raining if sometimes 0.5 20 do rest for far meets \"big thirst\" 3
  when near person 2 if not weak 0.5 do sound \"a creak\" 1 wait 0.5 do open again 4
kind like like tree-man
kind tree-man
  need \"big thirst\" fills 10
  row walk do wander 5 1
  when used do bonus speed times 0.5 10 do vanish
";
    let book = read(all);
    assert_eq!(read(&book.text()).kinds(), book.kinds(), "{}", book.text());
}

#[test]
fn mistakes_are_explained() {
    for (text, line, says) in [
        ("set shy 3", 1, "belongs to a kind"),
        ("kind a\n  jump 3", 2, "jump is not known"),
        ("kind a like b", 1, "there is no kind b"),
        ("kind a like b\nkind b like a", 2, "cannot be like"),
        ("kind a\nkind a", 2, "already"),
        ("kind person", 1, "another name"),
        ("kind a\n  set shy 5 to 3", 2, "lower number first"),
        ("kind a\n  set shy much", 2, "Write 3, or 3 to 5"),
        ("kind a\n  row b do jump", 2, "Use rest, look"),
        ("kind a\n  row b", 2, "does nothing"),
        ("kind a\n  row b do rest do look", 2, "one thing"),
        ("kind a\n  row b if near wolf 3 do rest", 2, "nobody is called wolf"),
        ("kind a\n  row b if near person do rest", 2, "write it such as near person 5"),
        ("kind a\n  row b if near person shy do rest", 2, "set shy 3 to 5"),
        ("kind a\n  row b if wants hunger 0.5 do rest", 2, "need hunger fills"),
        ("kind a\n  row b do flee 3", 2, "needs somebody"),
        ("kind a\n  row b if not near person 3 do flee 3", 2, "needs somebody"),
        ("kind a\n  row b do rest\n  row c do rest", 3, "never has its turn"),
        ("kind a\n  row b do rest shows teeth", 2, "graze, afraid"),
        ("kind a\n  without b", 1, "no row b"),
        ("kind a\n  when used", 2, "nothing happens"),
        ("kind a\n  when eaten do vanish", 2, "thrown"),
        ("kind a\n  when starts b do vanish", 2, "no row b"),
        ("kind a\n  when every 5 do hurt 3", 2, "nobody is part of this"),
        ("kind a\n  when used wait do vanish", 2, "number of seconds"),
        ("kind a\n  when used do bonus armour add 3 3", 2, "no bonus for armour"),
        ("kind a\n  when used do sound \"a", 2, "has no end"),
    ] {
        let problem = Book::read(text, &WORDS).expect_err(text);
        assert!(problem.starts_with(&format!("line {line}: ")), "{text}\n{problem}");
        assert!(problem.contains(says), "{text}\n{problem}");
    }
    // What code makes has no lines, so it says the kind and the row.
    let mut kind = Kind::new("eel");
    kind.rows.push(Row::new("swim", Call::new("wander", [f32::NAN.into(), 1.0.into()])));
    let problem = Book::new(vec![kind.clone()], &WORDS).unwrap_err();
    assert!(problem.starts_with("kind eel, row swim: wander is NaN"), "{problem}");
    // A name that would be read as something else.
    kind.rows = vec![Row::new("if", Call::new("rest", []))];
    assert!(Book::new(vec![kind], &WORDS).unwrap_err().contains("another name"));
}

#[test]
fn the_first_row_that_holds_is_what_it_does() {
    let book = read(DEER);
    let mut field = Field::new();
    let deer = field.creature("deer", 3, 0.0, 0.0);
    field.run(&book, 2.0);
    assert!(field.does(deer, "walk") || field.does(deer, "eat"));
    let shy = number(&field.world, &book, deer, "shy").unwrap();
    assert!((8.0..=14.0).contains(&shy));
    let at = field.at(deer).narrow();
    field.put_person(at.x + shy - 1.0, at.z);
    field.run(&book, 1.0);
    assert!(field.does(deer, "flee"));
    assert_eq!(field.world.get::<Shown>(deer).unwrap().what, 2);
    field.run(&book, 3.0);
    let far = field.at(deer).distance(field.at(field.person)) as f32;
    assert!(far > shy * 1.2, "{far} m, and it is shy at {shy}");
    field.run(&book, 4.0);
    assert!(!field.does(deer, "flee"));
}

#[test]
fn a_kind_like_another_changes_only_what_it_says() {
    let text = format!(
        "{DEER}
kind stag like deer
  set shy 4
  without warned
  row fight if near person shy do go-to 1 quick
kind calf like stag
  row flee do rest
"
    );
    let book = read(&text);
    let mut field = Field::new();
    let (stag, calf) = (field.creature("stag", 3, 0.0, 0.0), field.creature("calf", 3, 100.0, 100.0));
    assert_eq!(number(&field.world, &book, stag, "shy"), Some(4.0));
    assert_eq!(number(&field.world, &book, stag, "quick"), number(&field.world, &book, calf, "quick"));
    field.put_person(3.5, 0.0);
    field.run(&book, 2.0);
    // Its own row comes before the one it has from the deer.
    assert!(field.does(stag, "fight"));
    assert!(field.at(stag).distance(field.at(field.person)) < 1.6);
    // And one with the same name takes its place.
    field.put_person(100.0, 60.0);
    field.run(&book, 5.0);
    assert!(field.does(calf, "flee"));
}

#[test]
fn it_does_not_turn_back_and_forth_at_an_edge() {
    let book = read(
        "
kind cat
  row look if near person 8 do look for 0
  row rest do rest for 0
",
    );
    let mut field = Field::new();
    let cat = field.creature("cat", 1, 0.0, 0.0);
    let (mut changes, mut before) = (0, 0);
    for i in 0..1200 {
        // Somebody steps from one foot to the other right at the edge.
        field.put_person(if i / 20 % 2 == 0 { 7.8 } else { 8.4 }, 0.0);
        field.step(&book);
        let now = field.world.get::<Busy>(cat).unwrap().row;
        changes += u32::from(now != before);
        before = now;
    }
    assert!(changes <= 2, "it changed its mind {changes} times in 20 seconds");
    field.put_person(12.0, 0.0);
    field.run(&book, 1.0);
    assert!(field.does(cat, "rest"));
}

#[test]
fn what_it_began_goes_on_for_as_long_as_it_says() {
    let book = read("kind hare\n  row hide if near person 5 do rest for 4\n  row walk do wander 5 1");
    let mut field = Field::new();
    let hare = field.creature("hare", 1, 0.0, 0.0);
    field.put_person(2.0, 0.0);
    field.run(&book, 0.5);
    field.put_person(60.0, 0.0);
    field.run(&book, 3.0);
    assert!(field.does(hare, "hide"));
    field.run(&book, 1.5);
    assert!(field.does(hare, "walk"));
}

#[test]
fn hunger_grows_and_is_met() {
    let book = read(DEER);
    let mut field = Field::new();
    let deer = field.creature("deer", 9, 0.0, 0.0);
    let (mut most, mut least, mut meals, mut ate) = (0.0_f32, 1.0_f32, 0, false);
    for i in 0..60 * 240 {
        field.step(&book);
        let level = field.world.list::<Craving>(deer).first().map_or(0.0, |craving| craving.level);
        most = most.max(level);
        if i > 60 * 100 {
            least = least.min(level);
        }
        meals += u32::from(field.does(deer, "eat") && !ate);
        ate = field.does(deer, "eat");
    }
    // It eats until it has had enough, and not a bite at a time.
    assert!(most > 0.69 && most < 0.75, "{most}");
    assert!(least < 0.08, "{least}");
    assert!((2..=5).contains(&meals), "{meals} meals in four minutes");
}

#[test]
fn whoever_is_hurt_runs_and_warns_the_others() {
    let text = format!("{DEER}  when hit do alarm 20\n");
    let book = read(&text);
    let mut field = Field::new();
    let deer = field.creature("deer", 1, 0.0, 0.0);
    let near = field.creature("deer", 2, 0.0, 10.0);
    let far = field.creature("deer", 3, 0.0, -60.0);
    field.world.insert(deer, Health::default());
    field.run(&book, 1.0);
    field.world.tell(Hurt { who: deer, by: field.person, weapon: 0, amount: 5.0 });
    field.run(&book, 1.0);
    // It took harm, although it was heard of here first.
    assert_eq!(field.world.get::<Health>(deer).unwrap().now, 95.0);
    assert!(field.does(deer, "warned") && field.does(near, "warned") && !field.does(far, "warned"));
    field.run(&book, 2.0);
    let away = field.at(near).x;
    assert!(away < -3.0, "it ran to {away}, and danger is at 40");
    field.run(&book, 8.0);
    assert!(!field.does(near, "warned"));
}

#[test]
fn it_remembers_whom_it_saw() {
    let book = read(
        "
kind guard
  row chase if sees person 20 do go-to 2 3
  row search if saw person 10 do go-to 1 2
  row stand do rest
",
    );
    let mut field = Field::new();
    let guard = field.creature("guard", 1, 0.0, 0.0);
    // Behind a wall.
    let wall = Collider { size: Vec3::new(1.0, 4.0, 30.0), ..Collider::default() };
    let spot = Spot { at: DVec3::new(6.0, 2.0, 0.0), place: field.place, ..Spot::default() };
    field.world.spawn((spot, wall));
    field.put_person(12.0, 0.0);
    field.run(&book, 1.0);
    assert!(field.does(guard, "stand"), "it saw somebody through a wall");
    field.put_person(-15.0, 0.0);
    field.run(&book, 1.0);
    assert!(field.does(guard, "chase"));
    field.put_person(-15.0, 100.0);
    field.run(&book, 6.0);
    // It goes to where they were.
    assert!(field.does(guard, "search"));
    assert!((field.at(guard).x + 15.0).abs() < 2.0, "{:?}", field.at(guard));
    field.run(&book, 8.0);
    assert!(field.does(guard, "stand"));
}

#[test]
fn things_without_a_mind_answer_to_events() {
    let book = read(
        "
kind door
  when used do sound click 1 wait 0.5 do open again 2
kind mine
  when near person 3 wait 0.2 if near person 3 do hurt 30 do push 6 2 do vanish
kind lamp
  when every 2 if raining do sound hiss 0.5
  when made do sound hum 1
kind potion
  when used do hurt -20 do bonus speed times 2 5 do vanish
",
    );
    let mut field = Field::new();
    let person = field.person;
    field.world.insert(person, Health { now: 50.0, ..Health::default() });
    field.world.insert(person, Walker::default());
    let door = field.thing("door", 1, 0.0, 0.0);
    happen(&mut field.world, door, "used", person);
    let orders = field.run(&book, 0.3);
    assert_eq!(orders.len(), 1);
    assert_eq!((orders[0].word, orders[0].by, orders[0].names[0].as_str()), ("sound", person, "click"));
    // Not again so soon.
    happen(&mut field.world, door, "used", person);
    let orders = field.run(&book, 1.0);
    assert_eq!(orders.iter().map(|order| order.word).collect::<Vec<_>>(), ["open"]);
    field.run(&book, 1.0);
    happen(&mut field.world, door, "used", person);
    assert_eq!(field.run(&book, 1.0).len(), 2);

    let lamp = field.thing("lamp", 5, 0.0, 0.0);
    assert_eq!(field.run(&book, 5.0).len(), 1, "only the hum");
    field.raining = true;
    assert_eq!(field.run(&book, 10.0).len(), 5);
    assert!(field.world.despawn(lamp));

    let potion = field.thing("potion", 5, 0.0, 0.0);
    happen(&mut field.world, potion, "used", person);
    field.run(&book, 0.1);
    assert!(!field.world.is_alive(potion));
    assert_eq!(field.world.get::<Health>(person).unwrap().now, 70.0);
    assert_eq!(das_bonuses::value(&field.world, person, 7, 4.0), 8.0);

    let mine = field.thing("mine", 5, 38.0, 0.0);
    field.run(&book, 1.0);
    assert!(!field.world.is_alive(mine));
    assert_eq!(field.world.get::<Health>(person).unwrap().now, 40.0);
    let thrown = field.world.get::<Walker>(person).unwrap().velocity;
    assert!(thrown.y > 5.9 && thrown.x > 1.9, "{thrown:?}");
}

#[test]
fn somebody_who_stays_near_counts_again_only_after_a_while() {
    let book = read(
        "
kind bell
  when near person 3 do sound once 1
kind siren
  when near person 3 do sound often 1 again 2
",
    );
    let mut field = Field::new();
    field.thing("bell", 1, 0.0, 0.0);
    field.thing("siren", 1, 0.0, 0.0);
    let heard = |field: &mut Field, seconds: f32| {
        let orders = field.run(&book, seconds);
        let count = |name: &str| orders.iter().filter(|order| order.names[0] == name).count();
        (count("once"), count("often"))
    };
    assert_eq!(heard(&mut field, 1.0), (0, 0));
    field.put_person(1.0, 0.0);
    assert_eq!(heard(&mut field, 7.0), (1, 4));
    field.put_person(10.0, 0.0);
    assert_eq!(heard(&mut field, 3.0), (0, 0));
    field.put_person(1.0, 0.0);
    assert_eq!(heard(&mut field, 1.0), (1, 1));
}

#[test]
fn it_stays_where_it_can_live() {
    let book = read("kind crab\n  row flee if near person 30 do flee 4\n  row walk do wander 20 2");
    let mut field = Field::new();
    let crab = field.creature("crab", 1, 0.0, 0.0);
    field.put_person(-6.0, 0.0);
    // There is sea beyond 5 m.
    let suits = |_: &World, _: Entity, at: DVec3| (at.x < 5.0).then_some(at);
    let person = [field.person];
    let around = Around { groups: &[("person", &person)], watch: &person, suits: &suits, ..Around::NOBODY };
    for _ in 0..600 {
        field.world.tick += 1;
        field.world.refresh_all();
        let done = live(&mut field.world, &book, &around, TICK);
        walk_all(&mut field.world, &done.wishes, TICK);
        assert!(field.at(crab).x < 5.3, "it is in the sea at {:?}", field.at(crab));
    }
    assert!(field.at(crab).distance(DVec3::ZERO) > 5.0);
}

#[test]
fn another_book_takes_the_place_of_the_first() {
    let book = read(DEER);
    let mut field = Field::new();
    let deer = field.creature("deer", 3, 0.0, 0.0);
    let door = field.thing("door", 1, 0.0, 0.0);
    field.run(&book, 2.0);
    let before = *field.world.get::<Busy>(deer).unwrap();
    let hunger = field.world.list::<Craving>(deer)[0].level;
    // Rows moved, one is new, and the shyness is another. What stands in the world stays as it is.
    let new = read(
        "
kind bird
  row fly do rest
kind deer
  set shy 60
  need thirst fills 50
  need hunger fills 60 to 100
  row tame if near person shy do look
  row eat if wants hunger 0.7 do rest meets hunger 10
  row walk do wander 15 1.5
",
    );
    field.world.tick += 1;
    field.put_person(200.0, 0.0);
    field.run(&new, 1.0);
    let after = field.world.get::<Busy>(deer).unwrap();
    assert_eq!((after.row, after.since, after.home), (before.row, before.since, before.home));
    let now = field.world.list::<Craving>(deer).iter().find(|one| one.need == number_of("hunger")).unwrap();
    assert!(now.level >= hunger && now.level < hunger + 0.2);
    field.put_person(50.0, 0.0);
    field.run(&new, 5.0);
    assert!(field.does(deer, "tame"));
    // A kind that is in no book does nothing, and nothing breaks.
    assert!(field.world.is_alive(door));
}

#[test]
fn the_same_world_lives_the_same_life() {
    let text = format!("{DEER}  when starts flee do alarm 20\n");
    let play = || {
        let book = read(&text);
        let mut field = Field::new();
        for i in 0..12 {
            field.creature("deer", i, i as f32 * 3.0 - 18.0, 5.0);
        }
        for i in 0..40 {
            field.put_person(40.0 - i as f32 * 2.0, 0.0);
            field.run(&book, 0.5);
        }
        field.world.fingerprint()
    };
    assert_eq!(play(), play());
}

#[test]
fn it_says_why() {
    let book = read(DEER);
    let mut field = Field::new();
    field.world.keep_notes(das_entity::Notes::default());
    let deer = field.creature("deer", 3, 0.0, 0.0);
    field.put_person(6.0, 0.0);
    field.run(&book, 0.5);
    let notes = field.world.notes_about(deer);
    let note = notes.iter().find(|note| note.topic == "mind").unwrap();
    assert!(note.text.contains("flee as deer, because of row flee if near person shy"), "{}", note.text);
    assert!(note.text.contains(&format!("about {}", field.person)), "{}", note.text);
    let person = [field.person];
    let around = Around { groups: &[("person", &person)], watch: &person, ..Around::NOBODY };
    let why = explain(&mut field.world, &book, deer, &around, TICK);
    println!("{why}");
    assert!(
        why.contains("needs hunger")
            && why.contains("yes row flee")
            && why.contains("yes: if near person shy")
    );
    field.put_person(100.0, 0.0);
    field.run(&book, 9.0);
    let around = Around { groups: &[("person", &person)], watch: &person, ..Around::NOBODY };
    let why = explain(&mut field.world, &book, deer, &around, TICK);
    assert!(why.contains("no  row flee") && why.contains("no:  if near person shy"), "{why}");
}

/// A kind that nobody thought about, from words picked by chance.
fn invented(random: &mut Random, i: u32) -> Kind {
    let mut kind = Kind::new(&format!("thing{i}")).set("fast", 1.0, 8.0).set("near", 3.0, 30.0);
    kind.needs.push(Need { name: "rest".to_owned(), low: 5.0, high: 50.0 });
    if i > 0 && random.chance(0.3) {
        kind.like = Some(format!("thing{}", random.below(i)));
    }
    let asks = |random: &mut Random| match random.below(8) {
        0 => Call::new("saw", ["person".into(), 9.0.into()]),
        1 => Call::new("hurt", [5.0.into()]),
        2 => Call::new("wants", ["rest".into(), random.unit().into()]),
        3 => Call::new("weak", [0.4.into()]),
        4 => Call::new("away", ["near".into()]),
        5 => Call::new("sometimes", [random.unit().into(), 3.0.into()]),
        6 => Call::new("near", [format!("thing{}", random.below(20)).as_str().into(), "near".into()]),
        _ => Call::new("sees", ["person".into(), "near".into()]),
    };
    for n in 0..random.below(6) {
        let about = Call::new("near", ["person".into(), random.between(0.0, 40.0).into()]);
        let does = match random.below(6) {
            0 => Call::new("flee", ["fast".into()]),
            1 => Call::new("circle", ["near".into(), "fast".into()]),
            2 => Call::new("go-to", [1.0.into(), "fast".into()]),
            3 => Call::new("wander", ["near".into(), "fast".into()]),
            4 => Call::new("home", ["fast".into()]),
            _ => Call::new("look", []),
        };
        let mut row = Row::new(&format!("row{n}"), does).when(about).meets("rest", 4.0);
        for _ in 0..random.below(3) {
            row = if random.chance(0.3) { row.unless(asks(random)) } else { row.when(asks(random)) };
        }
        kind.rows.push(row.lasts(random.between(0.0, 5.0)));
    }
    kind.whens.push(When {
        event: Call::new("near", ["person".into(), "near".into()]),
        steps: vec![
            Step::Do(Call::new("push", [random.between(-9.0, 9.0).into(), 1.0.into()])),
            Step::Wait(random.unit().into()),
            Step::Do(Call::new(["forget", "vanish", "open"][random.below(3) as usize], [])),
        ],
        again: random.chance(0.5).then(|| random.between(0.0, 5.0).into()),
    });
    kind
}

#[test]
fn what_code_invents_can_be_written_down_and_lives() {
    for seed in 0..12 {
        let mut random = Random::new(seed);
        let kinds: Vec<Kind> = (0..20).map(|i| invented(&mut random, i)).collect();
        let book = Book::new(kinds, &WORDS).unwrap_or_else(|problem| panic!("seed {seed}: {problem}"));
        assert_eq!(read(&book.text()).kinds(), book.kinds(), "seed {seed}");
        let mut field = Field::new();
        field.world.insert(field.person, Walker::default());
        for i in 0..40 {
            let (x, z) = (random.between(-30.0, 30.0), random.between(-30.0, 30.0));
            field.creature(&format!("thing{}", i % 20), i, x, z);
        }
        field.put_person(0.0, 0.0);
        field.run(&book, 12.0);
        for (who, spot) in field.world.view::<&Spot>() {
            assert!(
                spot.at.is_finite() && spot.at.length() < 400.0,
                "seed {seed}: {who} is at {:?}",
                spot.at
            );
        }
    }
}

#[test]
#[ignore = "budget: run in release by cargo das check"]
fn budget_1000_minds() {
    let text = format!("{DEER}  when near person 4 do sound hoof 1\n  when starts flee do alarm 20\n");
    let book = read(&text);
    let mut field = Field::new();
    let mut random = Random::new(4);
    for i in 0..1000 {
        // All of them close enough to think as often as they can.
        let (x, z) = (random.between(-55.0, 55.0), random.between(-55.0, 55.0));
        field.creature("deer", i, x, z);
    }
    let people: Vec<Entity> = (0..50)
        .map(|_| {
            let at = Vec3::new(random.between(-55.0, 55.0), 0.0, random.between(-55.0, 55.0)).wide();
            field.world.spawn((Spot { at, place: field.place, ..Spot::default() },))
        })
        .collect();
    let around = Around { groups: &[("person", &people)], watch: &people, ..Around::NOBODY };
    let mut times = Vec::new();
    for _ in 0..300 {
        field.world.tick += 1;
        field.world.refresh_all();
        let start = Instant::now();
        let done = live(&mut field.world, &book, &around, TICK);
        times.push(start.elapsed().as_secs_f64() * 1000.0);
        walk_all(&mut field.world, &done.wishes, TICK);
    }
    times.sort_by(f64::total_cmp);
    println!("1,000 minds near 50 people: {:.2} ms, slowest {:.2}", times[150], times[299]);
    assert!(times[150] < 1.5, "over the budget of 1.5 ms: {:.2}", times[150]);
}
