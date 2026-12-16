//! Tests behind the promises in trust.toml.

use das_entity::{Changed, Component, Entity, Has, Schedule, Value, With, Without, World, component};
use das_math::{DVec3, Quat, Random, Vec3};
use std::{
    collections::{BTreeMap, BTreeSet},
    hint::black_box,
    time::Instant,
};

component! {
    pub struct Spot: nearby predicted {
        at: DVec3 = DVec3::ZERO,
        turn: Quat = Quat::NONE,
    }
    pub struct Speed: nearby {
        per_second: Vec3 = Vec3::ZERO,
        grip: f32 = 1.0,
    }
    pub struct Health: owner {
        now: f32 = 100.0,
        most: f32 = 100.0,
    }
    pub struct Follows {
        whom: Entity = Entity::NONE,
        since: u32 = 0,
        eager: bool = true,
        spare_a: u8 = 0,
        spare_b: u16 = 0,
    }
    pub struct Frozen {}
    pub struct Plate: nearby {
        id: u32 = 0,
        kind: u16 = 0,
        damage: u16 = 0,
    }
}

fn world() -> World {
    let mut world = World::new();
    world.register::<Spot>();
    world.register::<Speed>();
    world.register::<Health>();
    world.register::<Follows>();
    world.register::<Frozen>();
    world.register_list::<Plate>();
    world
}

/// A slow, obvious version of the same thing.
#[derive(Default, Clone, PartialEq, Debug)]
struct Model {
    health: Option<f32>,
    follows: Option<Entity>,
    frozen: bool,
    plates: Vec<u32>,
}

/// One random change, made to both.
fn change(
    world: &mut World,
    model: &mut BTreeMap<Entity, Model>,
    ever: &mut BTreeSet<Entity>,
    random: &mut Random,
) {
    let any = |model: &BTreeMap<Entity, Model>, random: &mut Random| {
        model.keys().nth(random.below(model.len() as u32) as usize).copied().unwrap_or(Entity::NONE)
    };
    let entity = any(model, random);
    let number = random.below(1000) as f32;
    match random.below(12) {
        0 | 1 => {
            let made = world.spawn((Health { now: number, most: 100.0 }, Frozen {}));
            assert!(ever.insert(made), "{made} was given out twice");
            model.insert(made, Model { health: Some(number), frozen: true, ..Model::default() });
        }
        2 => {
            let made = world.spawn(Spot::default());
            assert!(ever.insert(made), "{made} was given out twice");
            model.insert(made, Model::default());
        }
        3 => {
            assert_eq!(world.despawn(entity), model.remove(&entity).is_some());
        }
        4 | 5 => {
            assert_eq!(world.insert(entity, Health { now: number, most: 5.0 }), model.contains_key(&entity));
            model.entry(entity).and_modify(|m| m.health = Some(number));
        }
        6 => {
            let had = model.get_mut(&entity).and_then(|m| m.health.take());
            assert_eq!(world.remove::<Health>(entity).map(|h| h.now), had);
        }
        7 => {
            let whom = any(model, random);
            if world.insert(entity, Follows { whom, ..Follows::default() }) {
                model.get_mut(&entity).unwrap().follows = Some(whom);
            }
        }
        8 => {
            world.remove::<Frozen>(entity);
            model.entry(entity).and_modify(|m| m.frozen = false);
        }
        9 | 10 => {
            let pushed = world.list_push(entity, Plate { id: number as u32, ..Plate::default() });
            if let Some(m) = model.get_mut(&entity) {
                assert_eq!(pushed, Some(m.plates.len()));
                m.plates.push(number as u32);
            }
        }
        _ => {
            if let Some(m) = model.get_mut(&entity).filter(|m| !m.plates.is_empty()) {
                let index = random.below(m.plates.len() as u32) as usize;
                let removed = world.list_remove::<Plate>(entity, index).unwrap();
                assert_eq!(removed.id, m.plates.swap_remove(index));
            }
        }
    }
}

fn compare(world: &World, model: &BTreeMap<Entity, Model>) {
    let mut found = BTreeMap::new();
    for (entity, (health, follows, frozen)) in
        world.view::<(Option<&Health>, Option<&Follows>, Has<Frozen>)>()
    {
        let plates = world.list::<Plate>(entity).iter().map(|p| p.id).collect();
        let health = health.map(|h| h.now);
        found.insert(entity, Model { health, follows: follows.map(|f| f.whom), frozen, plates });
    }
    assert_eq!(&found, model);
    assert_eq!(world.count(), model.len());
}

#[test]
fn agrees_with_a_simple_model() {
    for seed in 0..20 {
        let (mut world, mut model, mut random) = (world(), BTreeMap::new(), Random::new(seed));
        let mut ever = BTreeSet::new();
        for step in 0..2_000 {
            world.tick = step / 10;
            change(&mut world, &mut model, &mut ever, &mut random);
            if step % 50 == 0 {
                compare(&world, &model);
            }
        }
        compare(&world, &model);
        let healthy = world.view::<(With<Health>, Without<Frozen>)>().count();
        assert_eq!(healthy, model.values().filter(|m| m.health.is_some() && !m.frozen).count());
    }
}

fn rules() -> Schedule {
    let mut schedule = Schedule::new();
    schedule
        .add("speed up", |world, ()| {
            let tick = u64::from(world.tick);
            world.each::<&mut Speed>(|entity, mut speed| {
                let mut random = Random::for_each_of(1, entity.to_bits(), tick);
                speed.per_second.x += random.between(-1.0, 1.0);
            });
        })
        .add("move", |world, ()| {
            world.each::<(&mut Spot, &Speed)>(|_, (mut spot, speed)| {
                spot.at += (speed.per_second * 0.016).wide()
            });
        })
        .add("come and go", |world, ()| {
            let tick = world.tick;
            let gone: Vec<_> =
                world.entities().filter(|e| e.to_bits() % 97 == u64::from(tick % 97)).collect();
            gone.into_iter().for_each(|entity| {
                world.despawn(entity);
            });
            world.spawn((Spot::default(), Speed::default()));
            let made = world.spawn((Spot::default(), Speed::default(), Health::default()));
            (0..40).for_each(|id| {
                world.list_push(made, Plate { id, ..Plate::default() });
            });
        });
    schedule
}

#[test]
fn same_history_same_fingerprint() {
    let run = || {
        let (mut world, mut rules) = (world(), rules());
        (0..500).for_each(|_| rules.run(&mut world, &(), None));
        world.fingerprint()
    };
    let first = run();
    assert_eq!(first, run());
    let mut other = world();
    let mut rules = rules();
    (0..501).for_each(|_| rules.run(&mut other, &(), None));
    assert_ne!(first, other.fingerprint());
}

#[test]
fn a_loaded_world_continues_identically() {
    let (mut original, mut rules_a, mut rules_b) = (world(), rules(), rules());
    (0..300).for_each(|_| rules_a.run(&mut original, &(), None));
    let mut loaded = world();
    loaded.load(&original.save()).unwrap();
    assert_eq!(loaded.fingerprint(), original.fingerprint());
    for _ in 0..300 {
        rules_a.run(&mut original, &(), None);
        rules_b.run(&mut loaded, &(), None);
        assert_eq!(loaded.fingerprint(), original.fingerprint());
    }
    assert_eq!(loaded.save(), original.save());
}

mod next_version {
    use super::*;
    component! {
        /// `now` became 64-bit, `most` is gone, `armour` is new.
        pub struct Health {
            now: f64 = 1.0,
            armour: f32 = 7.0,
            spare: u32 = 0,
        }
        pub struct Plate {
            damage: u16 = 9,
            spare: u16 = 0,
            id: u32 = 0,
        }
    }
}

#[test]
fn old_saves_load_after_a_change() {
    let mut old = world();
    let entity = old.spawn((Health { now: 42.5, most: 60.0 }, Frozen {}));
    old.list_push(entity, Plate { id: 5, kind: 1, damage: 3 });
    let mut new = World::new();
    new.register::<next_version::Health>();
    new.register_list::<next_version::Plate>();
    new.load(&old.save()).unwrap();
    let health = new.get::<next_version::Health>(entity).unwrap();
    assert_eq!((health.now, health.armour), (42.5, 7.0));
    let plate = new.list::<next_version::Plate>(entity)[0];
    assert_eq!((plate.id, plate.damage), (5, 3));
}

#[test]
fn damaged_saves_are_refused() {
    let (mut original, mut rules) = (world(), rules());
    (0..40).for_each(|_| rules.run(&mut original, &(), None));
    let follower = original.spawn(Follows::default());
    let save = original.save();
    let mut random = Random::new(9);
    let mut target = world();
    target.spawn(Frozen {});
    let before = target.fingerprint();
    for _ in 0..6_000 {
        let mut bad = save.clone();
        match random.below(3) {
            0 => bad.truncate(random.below(bad.len() as u32) as usize),
            1 => (0..4).for_each(|_| {
                let at = random.below(bad.len() as u32) as usize;
                bad[at] = random.next_u64() as u8;
            }),
            _ => {
                let at = random.below(bad.len() as u32) as usize;
                bad.splice(at..at, [255; 9]);
            }
        }
        // Damage inside a number cannot be seen. What matters is that the result is a sound world.
        let mut copy = target.clone();
        match copy.load(&bad) {
            Err(problem) => {
                assert!(problem.starts_with("this save cannot be loaded: "), "{problem}");
                assert_eq!(copy.fingerprint(), before, "a refused save changed the world");
            }
            Ok(()) => {
                copy.spawn(Frozen {});
                black_box(copy.save());
                copy.view::<&Follows>().for_each(|(_, follows)| {
                    black_box(if follows.eager { 1 } else { 2 });
                });
            }
        }
    }
    assert!(original.is_alive(follower));
}

#[test]
fn bad_network_bytes_are_refused() {
    let mut world = world();
    let entity = world.spawn(Follows::default());
    let id = world.registry().find("Follows").unwrap();
    let mut bytes = world.bytes(entity, id).unwrap().0.to_vec();
    assert!(world.write_bytes(entity, id, &bytes[1..]).unwrap_err().contains("bytes"));
    bytes[12] = 2;
    assert_eq!(world.write_bytes(entity, id, &bytes).unwrap_err(), "Follows.eager is neither true nor false");
    bytes[12] = 0;
    world.write_bytes(entity, id, &bytes).unwrap();
    assert!(!world.get::<Follows>(entity).unwrap().eager);
    assert!(world.write_bytes(Entity::NONE, id, &bytes).is_err());
}

#[test]
fn changes_are_noticed() {
    let mut world = world();
    world.tick = 1;
    let (a, b) = (world.spawn(Health::default()), world.spawn(Health::default()));
    let changed =
        |world: &World| world.view::<(&Health, Changed<Health>)>().map(|(e, _)| e).collect::<Vec<_>>();
    world.tick = 10;
    assert!(changed(&world).is_empty());
    world.each::<&mut Health>(|entity, mut health| {
        if entity == b {
            health.now = 1.0;
        }
        black_box(health.most); // Looking is not a change.
    });
    assert_eq!(changed(&world), [b]);
    world.tick = 20;
    world.write(a, "Health.now", Value::Number(3.0)).unwrap();
    assert_eq!(changed(&world), [a]);
    world.despawn(b);
    assert_eq!(world.ended_since(19).collect::<Vec<_>>(), [b]);
    assert_eq!(world.ended_since(20).count(), 0);
}

#[test]
fn one_changed_part_marks_one_block() {
    let mut world = world();
    world.tick = 1;
    let ship = world.spawn(Spot::default());
    (0..5_000).for_each(|id| {
        world.list_push(ship, Plate { id, ..Plate::default() });
    });
    world.tick = 2;
    assert!(world.list_edit::<Plate>(ship, 3_210, |plate| plate.damage = 9));
    let changes: Vec<_> = world.list_changes::<Plate>(ship, 1).collect();
    assert_eq!(changes.len(), 1);
    assert_eq!((changes[0].0, changes[0].1.len()), (3_200, 32));
    assert!(!world.list_edit::<Plate>(ship, 5_000, |_| ()));
}

#[test]
fn every_field_reads_and_writes_by_name() {
    let mut world = world();
    let entity = world.spawn((Spot::default(), Speed::default(), Follows::default(), Health::default()));
    for (_, info) in world.components_of(entity) {
        for field in info.fields {
            let path = format!("{}.{}", info.name, field.name);
            let text = world.read(entity, &path).unwrap().to_string();
            let value = Value::parse(field.kind, &text).unwrap();
            assert_eq!(world.write(entity, &path, value).unwrap().to_string(), text, "{path}");
        }
    }
    world.write(entity, "Spot.at", Value::parse(das_entity::Kind::DVec3, "[1, 2.5, -3]").unwrap()).unwrap();
    assert_eq!(world.get::<Spot>(entity).unwrap().at, DVec3::new(1.0, 2.5, -3.0));
    assert_eq!(entity.to_string().parse::<Entity>().unwrap(), entity);
}

#[test]
fn errors_say_how_to_fix_them() {
    let mut world = world();
    let entity = world.spawn(Health::default());
    let read = |path: &str| world.read(entity, path).unwrap_err();
    assert_eq!(
        read("Helth.now"),
        "there is no component called Helth. Did you mean one of: Spot, Speed, Health, Follows, Frozen"
    );
    assert_eq!(read("health.now"), "there is no component called health. Did you mean one of: Health");
    assert_eq!(read("Health.left"), "Health has no field left. It has: now, most");
    assert_eq!(read("Speed.grip"), format!("{entity} has no Speed. It has: Health"));
    assert_eq!(world.read(Entity::NONE, "Health.now").unwrap_err(), "none does not exist");
    let wrong = world.write(entity, "Health.now", Value::Bool(true)).unwrap_err();
    assert_eq!(wrong, "true is not a f32");
    assert!(Value::parse(das_entity::Kind::F32, "NaN").is_err());
    assert!(
        Value::Number(300.0).write(das_entity::Kind::U8, &mut [0]).unwrap_err().contains("from 0 to 255")
    );
}

#[test]
#[should_panic(expected = "asks for Health twice")]
fn a_rule_cannot_change_one_thing_through_two_names() {
    world().each::<(&mut Health, &Health)>(|_, _| ());
}

#[test]
fn marks_say_who_is_told() {
    use das_entity::Audience;
    assert_eq!((Spot::INFO.audience, Spot::INFO.predicted), (Audience::Nearby, true));
    assert_eq!((Health::INFO.audience, Health::INFO.predicted), (Audience::Owner, false));
    // Saying nothing keeps it on the server.
    assert_eq!(Follows::INFO.audience, Audience::Nobody);
}

#[test]
#[ignore = "budget: run in release by cargo xtask check"]
fn budget_visit_100_000() {
    let mut world = world();
    for i in 0..100_000 {
        let speed = Speed { per_second: Vec3::new(1.0, 0.0, 0.5), grip: i as f32 };
        world.spawn((Spot::default(), speed));
    }
    let mut best = f64::MAX;
    for _ in 0..60 {
        let start = Instant::now();
        world.each::<(&mut Spot, &Speed)>(|_, (mut spot, speed)| spot.at += speed.per_second.wide());
        best = best.min(start.elapsed().as_secs_f64() * 1e3);
    }
    println!("visited 100,000 entities in {best:.3} ms");
    assert!(best < 0.25, "over budget: {best:.3} ms");
}

/// Each lacks 1 to 7 bytes, and is filled exactly as the error message says. If the advice were wrong, this
/// file would not build.
mod filled {
    das_entity::component! {
        pub struct One { a: u16 = 0, b: u8 = 0, spare: u8 = 0 }
        pub struct Two { a: u32 = 0, b: u16 = 0, spare: u16 = 0 }
        pub struct Three { a: u32 = 0, b: u8 = 0, spare_a: u8 = 0, spare_b: u16 = 0 }
        pub struct Four { a: u64 = 0, b: u32 = 0, spare: u32 = 0 }
        pub struct Five { a: u64 = 0, b: u16 = 0, c: bool = false, spare_a: u8 = 0, spare_b: u32 = 0 }
        pub struct Six { a: u64 = 0, b: u16 = 0, spare_a: u16 = 0, spare_b: u32 = 0 }
        pub struct Seven { a: u64 = 0, b: u8 = 0, spare_a: u8 = 0, spare_b: u16 = 0, spare_c: u32 = 0 }
    }
}

#[test]
fn gaps_between_fields_are_counted() {
    use das_entity::missing_bytes;
    let (byte, two, four, eight) = ((1, 1), (2, 2), (4, 4), (8, 8));
    for (fields, total, missing) in [
        (&[two, byte][..], 4, 1),
        (&[four, two], 8, 2),
        (&[four, byte], 8, 3),
        (&[eight, four], 16, 4),
        (&[eight, two, byte], 16, 5),
        (&[eight, two], 16, 6),
        (&[eight, byte], 16, 7),
        (&[eight, four, two, byte, byte], 16, 0),
        (&[], 0, 0),
        (&[byte, two], 4, usize::MAX),
        (&[(12, 4), eight], 24, usize::MAX),
    ] {
        assert_eq!(missing_bytes(fields, total), missing, "{fields:?}");
    }
    assert_eq!(size_of::<filled::Seven>(), 16);
}

/// How many are hurt. Counts how often it was worked out.
#[derive(Default)]
struct Hurt {
    count: usize,
    times: u32,
}

impl das_entity::Derived for Hurt {
    fn refresh(&mut self, world: &World) {
        self.count = world.view::<&Health>().filter(|(_, health)| health.now < health.most).count();
        self.times += 1;
    }
}

#[test]
fn derived_data_follows_the_world_and_leaves_no_trace() {
    let mut world = world();
    let someone = world.spawn(Health { now: 5.0, most: 100.0 });
    let before = (world.fingerprint(), world.save());
    world.register_derived::<Hurt>();
    let held = world.derived::<Hurt>();
    assert_eq!((held.count, held.times), (1, 1));
    world.get_mut::<Health>(someone).unwrap().now = 100.0;
    assert_eq!(world.derived::<Hurt>().count, 1, "as it was at the start of the tick");
    world.refresh_all();
    assert_eq!(world.derived::<Hurt>().count, 0);
    assert_eq!(held.count, 1, "whoever holds the old one keeps it");
    drop(held);
    world.get_mut::<Health>(someone).unwrap().now = 5.0;
    let now = world.refresh::<Hurt>();
    assert_eq!((now.count, now.times), (1, 2), "kept from last time, since nobody else held it");
    assert_eq!((world.fingerprint(), world.save()), before);
    assert_eq!(world.clone().derived::<Hurt>().times, 1, "a copy works it out for itself");
    world.load(&before.1).unwrap();
    assert_eq!(world.derived::<Hurt>().times, 1, "and so does a loaded world");
}

#[test]
fn mail_reaches_whoever_runs_later_and_is_never_lost_in_silence() {
    #[derive(Debug, PartialEq)]
    struct Knock(u32);
    let mut world = world();
    world.tell(Knock(1));
    world.tell(Knock(2));
    assert_eq!(world.hear::<Knock>(), [Knock(1), Knock(2)], "in order");
    assert_eq!(world.hear::<Knock>(), [], "and once");
    assert_eq!(world.forget_mail(), Vec::<String>::new());
    // Nobody listens in this tick. That is fine, and nothing is left for the next.
    world.tell(Knock(3));
    assert_eq!(world.forget_mail(), Vec::<String>::new());
    assert_eq!(world.hear::<Knock>(), []);
    // Too late for whoever listened.
    world.tell(Knock(4));
    let problems = world.forget_mail();
    assert_eq!(problems.len(), 1);
    assert!(problems[0].starts_with("a Knock was told after"), "{problems:?}");
    assert!(problems[0].contains("Run the rule that hears it later"), "{problems:?}");
    // Mail is not part of the world: a copy and a saved world have none.
    world.tell(Knock(5));
    assert_eq!(world.clone().hear::<Knock>(), []);
    assert_eq!(world.fingerprint(), world.clone().fingerprint());
}

#[test]
fn rules_say_why_and_it_changes_nothing() {
    let mut world = world();
    let (bot, other) = (world.spawn(()), world.spawn(()));
    world.note(bot, "goal", || unreachable!("nobody keeps notes, so nobody makes the text"));
    let before = world.fingerprint();
    world.keep_notes(das_entity::Notes::default());
    for tick in 1..=200_u32 {
        world.tick = tick;
        // One reason for a long time, one that changes, and one that comes once.
        world.note(bot, "goal", || if tick < 90 { "is hungry" } else { "is tired" }.to_owned());
        world.note(bot, "aim", || format!("shoots at {tick}"));
        if tick == 50 {
            world.note(other, "harm", || "fell".to_owned());
        }
    }
    let notes = world.notes_about(bot);
    let goals: Vec<_> = notes
        .iter()
        .filter(|n| n.topic == "goal")
        .map(|n| (n.text.as_str(), n.from, n.to, n.times))
        .collect();
    assert_eq!(goals, [("is hungry", 1, 89, 89), ("is tired", 90, 200, 111)][1..], "the last word stays");
    assert_eq!(notes.len(), 40, "a topic that changes all the time must not fill the memory");
    assert_eq!(notes.last().unwrap().text, "shoots at 200");
    assert_eq!(world.notes_about(other).len(), 1);
    assert_eq!(world.noted(), [(bot, 200), (other, 50)]);
    // They are no part of the world.
    world.tick = 0;
    assert_eq!(world.fingerprint(), before);
    assert!(world.clone().noted().is_empty());
    // Back to tick 60: nothing from after it is known.
    let mut notes = world.copy_notes();
    notes.cut(60);
    world.keep_notes(notes);
    assert_eq!(world.noted(), [(other, 50)]);
    // Many cores may note at once, and many things.
    let all: Vec<Entity> = (0..5000).map(|_| world.spawn(())).collect();
    das_entity::ask_all(&all, |who| world.note(*who, "goal", || format!("I am {who}")));
    let kept: Vec<Entity> = world.noted().into_iter().map(|(who, _)| who).collect();
    assert_eq!(kept.len(), 4000);
    assert!(kept.iter().all(|who| world.notes_about(*who)[0].text == format!("I am {who}") || *who == other));
}
