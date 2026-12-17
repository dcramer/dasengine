//! Tests behind the promises in trust.toml.

use das_entity::{Entity, World};
use das_herds::{
    Animal, Caught, Herd, Hunt, Killed, Mind, Species, found, live, mood, settle, startle, tame,
};
use das_math::{DVec3, Random, Vec3};
use das_movement::{Legs, Walker};
use das_physics::Collider;
use das_place::{Place, Spot};
use std::time::Instant;

const TICK: f32 = 1.0 / 60.0;

/// A wide meadow with a sea where x is over 120.
fn suits(_: &World, _: Entity, at: DVec3) -> Option<DVec3> {
    (at.x < 120.0 && at.is_finite()).then_some(DVec3::new(at.x, 0.0, at.z))
}

fn meadow() -> (World, Entity) {
    let mut world = World::new();
    world.register::<Spot>();
    world.register::<Place>();
    das_physics::register(&mut world);
    das_movement::register(&mut world);
    das_herds::register(&mut world);
    world.tick = 1;
    let down = Place { gravity: Vec3::new(0.0, -9.8, 0.0), ..Place::default() };
    let place = world.spawn((Spot::default(), down));
    let ground = Collider { size: Vec3::new(2000.0, 1.0, 2000.0), ..Collider::default() };
    world.spawn((Spot { at: DVec3::new(0.0, -0.5, 0.0), place, ..Spot::default() }, ground));
    (world, place)
}

fn herd_at(world: &mut World, place: Entity, at: DVec3) -> Entity {
    found(world, place, at, (0, &Species::START), &mut Random::new(3), &suits)
}

fn someone(world: &mut World, place: Entity, at: DVec3) -> Entity {
    world.spawn((Spot { at, place, ..Spot::default() }, Walker::default(), Legs::default()))
}

fn run(world: &mut World, people: &[Entity], ticks: u32) {
    for _ in 0..ticks {
        world.tick += 1;
        live(world, &[Species::START], people, &suits, TICK);
    }
}

fn animals(world: &World) -> Vec<(DVec3, u32)> {
    world.view::<(&Spot, &Animal)>().map(|(_, (spot, animal))| (spot.at, animal.mood)).collect()
}

fn middle(world: &World) -> DVec3 {
    let all = animals(world);
    all.iter().fold(DVec3::ZERO, |sum, one| sum + one.0) * (1.0 / all.len() as f64)
}

fn widest(world: &World) -> f64 {
    let middle = middle(world);
    animals(world).iter().map(|one| one.0.distance(middle)).fold(0.0, f64::max)
}

#[test]
fn a_herd_stays_together_and_wanders() {
    let (mut world, place) = meadow();
    herd_at(&mut world, place, DVec3::ZERO);
    let count = animals(&world).len();
    assert!((5..=11).contains(&count), "{count} animals");
    let (mut furthest, mut moods) = (0.0_f64, [0; 4]);
    for _ in 0..240 {
        run(&mut world, &[], 60);
        // While it wanders on, the first ones are ahead.
        assert!(widest(&world) < 70.0, "the herd is {} m wide", widest(&world) * 2.0);
        furthest = furthest.max(middle(&world).length());
        animals(&world).iter().for_each(|one| moods[one.1 as usize] += 1);
    }
    assert!(furthest > 15.0, "in four minutes it got only {furthest} m away");
    assert!(moods[mood::GRAZE as usize] > moods[mood::WALK as usize], "it should mostly graze: {moods:?}");
    assert!(moods[mood::WALK as usize] > 20 && moods[mood::RUN as usize] == 0, "{moods:?}");
    for (index, (a, _)) in animals(&world).iter().enumerate() {
        for (b, _) in &animals(&world)[..index] {
            assert!(a.distance(*b) > 0.7, "two of them stand in each other");
        }
    }
}

#[test]
fn danger_makes_all_of_them_run_and_then_calm_down() {
    let (mut world, place) = meadow();
    herd_at(&mut world, place, DVec3::ZERO);
    let who = someone(&mut world, place, DVec3::new(-50.0, 0.0, 0.0));
    run(&mut world, &[who], 60);
    assert!(animals(&world).iter().any(|one| one.1 == mood::LOOK), "they should have seen somebody");
    world.get_mut::<Spot>(who).unwrap().at = DVec3::new(-24.0, 0.0, 0.0);
    run(&mut world, &[who], 20);
    assert!(animals(&world).iter().all(|one| one.1 == mood::RUN), "all of them should run");
    run(&mut world, &[who], 300);
    let away = middle(&world);
    assert!(away.x > 25.0, "they ran to {away:?}");
    run(&mut world, &[who], 1200);
    assert!(animals(&world).iter().all(|one| one.1 != mood::RUN), "they should be calm again");
    assert!(widest(&world) < 40.0, "they should have come together again");
    // A bang is as good as a person.
    let at = middle(&world);
    startle(&mut world, place, at, 50.0, &[Species::START]);
    run(&mut world, &[], 20);
    assert!(animals(&world).iter().all(|one| one.1 == mood::RUN));
}

#[test]
fn they_do_not_walk_where_they_cannot_live() {
    let (mut world, place) = meadow();
    herd_at(&mut world, place, DVec3::new(95.0, 0.0, 0.0));
    let who = someone(&mut world, place, DVec3::new(70.0, 0.0, 0.0));
    for _ in 0..40 {
        run(&mut world, &[who], 30);
        // Whoever hunts them stays behind them.
        let at = middle(&world) - DVec3::new(20.0, 0.0, 0.0);
        world.get_mut::<Spot>(who).unwrap().at = at;
        for (at, _) in animals(&world) {
            assert!(at.x < 121.5, "one is in the sea at {at:?}");
        }
    }
}

#[test]
fn herds_are_only_where_people_are() {
    let (mut world, place) = meadow();
    let who = someone(&mut world, place, DVec3::ZERO);
    let settle = |world: &mut World| {
        for _ in 0..1200 {
            world.tick += 1;
            settle(world, place, (0, &Species::START), 2, &[who], &suits);
        }
    };
    settle(&mut world);
    assert_eq!(world.view::<&Herd>().count(), 2);
    for (at, _) in animals(&world) {
        assert!(at.length() > 90.0, "one appeared in front of somebody at {at:?}");
    }
    world.get_mut::<Spot>(who).unwrap().at = DVec3::new(-900.0, 0.0, 0.0);
    settle(&mut world);
    assert_eq!(world.view::<&Herd>().count(), 2, "the old ones should be gone and new ones there");
    assert!(animals(&world).iter().all(|one| one.0.x < -500.0), "some were left behind");
    world.despawn(who);
    settle(&mut world);
    assert!(animals(&world).is_empty() && world.view::<&Mind>().count() == 0, "nobody is here to see them");
}

#[test]
fn an_animal_says_why_it_runs() {
    let (mut world, place) = meadow();
    world.keep_notes(das_entity::Notes::default());
    herd_at(&mut world, place, DVec3::ZERO);
    let who = someone(&mut world, place, DVec3::new(-20.0, 0.0, 0.0));
    run(&mut world, &[who], 20);
    let one = world.view::<&Animal>().next().unwrap().0;
    let notes = world.notes_about(one);
    assert!(notes.iter().any(|note| note.text.contains(&format!("runs from {who}"))), "{notes:?}");
}

#[test]
fn the_same_herd_does_the_same() {
    let play = || {
        let (mut world, place) = meadow();
        herd_at(&mut world, place, DVec3::ZERO);
        let who = someone(&mut world, place, DVec3::new(-30.0, 0.0, 5.0));
        run(&mut world, &[who], 900);
        world.fingerprint()
    };
    assert_eq!(play(), play());
}

#[test]
fn strange_herds_do_no_harm() {
    let (mut world, place) = meadow();
    let herd = herd_at(&mut world, place, DVec3::ZERO);
    // Someone exactly inside one of them, someone nowhere, and someone who is gone.
    let at = animals(&world)[0].0;
    let inside = someone(&mut world, place, at);
    let nowhere = someone(&mut world, Entity::NONE, DVec3::ZERO);
    let gone = someone(&mut world, place, DVec3::ZERO);
    world.despawn(gone);
    run(&mut world, &[inside, nowhere, gone], 120);
    assert!(animals(&world).iter().all(|one| one.0.is_finite()));
    world.get_mut::<Herd>(herd).unwrap().kind = 99;
    run(&mut world, &[inside], 60);
    world.despawn(herd);
    run(&mut world, &[inside], 60);
    assert!(animals(&world).is_empty(), "without its herd an animal is nobody's");
}

#[test]
#[ignore = "for release builds: cargo das check runs it"]
fn budget_400_running_animals() {
    let (mut world, place) = meadow();
    let mut random = Random::new(5);
    while world.view::<&Animal>().count() < 400 {
        let at = DVec3::new(
            f64::from(random.between(-600.0, 100.0)),
            0.0,
            f64::from(random.between(-600.0, 600.0)),
        );
        herd_at(&mut world, place, at);
    }
    let mut times = Vec::new();
    for round in 0..300 {
        if round % 60 == 0 {
            startle(&mut world, place, DVec3::ZERO, 5000.0, &[Species::START]);
        }
        let start = Instant::now();
        run(&mut world, &[], 1);
        times.push(start.elapsed().as_secs_f64() * 1000.0);
    }
    times.sort_by(f64::total_cmp);
    println!("{} running animals: {:.2} ms, slowest {:.2}", animals(&world).len(), times[150], times[299]);
    assert!(times[150] < 2.0, "{:.2} ms", times[150]);
}

#[test]
fn a_tame_one_follows_its_person_and_goes_when_they_are_gone() {
    let (mut world, place) = meadow();
    herd_at(&mut world, place, DVec3::ZERO);
    let who = someone(&mut world, place, DVec3::new(-60.0, 0.0, 0.0));
    let one = world.view::<&Animal>().map(|(one, _)| one).next().unwrap();
    tame(&mut world, one, who);
    // Its person comes no nearer than the herd likes, and it runs over to them.
    run(&mut world, &[who], 900);
    let far = |world: &World| world.get::<Spot>(one).unwrap().at.distance(world.get::<Spot>(who).unwrap().at);
    assert!(far(&world) < 5.0, "it is {} m away", far(&world));
    assert_eq!(world.get::<Animal>(one).unwrap().mood, mood::GRAZE);
    run(&mut world, &[who], 300);
    assert!(far(&world) > 0.7 && far(&world) < 5.0);
    let others = world.view::<&Mind>().count();
    world.despawn(who);
    run(&mut world, &[], 30);
    assert!(!world.is_alive(one), "nobody's animal stays for ever");
    assert_eq!(world.view::<&Mind>().count(), others);
}

/// A pack that hunts the grazers. As quick as that, and with so much breath.
fn pack(run: f32, breath: f32) -> [Species; 2] {
    let legs = Legs { height: 0.9, run, walk: 1.6, ..Species::START.legs };
    let hunts = Some(Hunt { breath, ..Hunt::START });
    [Species::START, Species { legs, herd: [3, 4], apart: 1.6, spread: 6.0, hunts, ..Species::START }]
}

/// Lets a hungry pack 90 m from a herd do as it likes for some seconds. Gives how often it caught one, and all moods.
fn hunt(species: &[Species], seconds: u32) -> (World, Vec<Caught>, [u32; 5]) {
    let (mut world, place) = meadow();
    herd_at(&mut world, place, DVec3::ZERO);
    let at = DVec3::new(-90.0, 0.0, 0.0);
    found(&mut world, place, at, (1, &species[1]), &mut Random::new(4), &suits);
    let new = world.view::<&Herd>().find(|(_, herd)| herd.kind == 1).map(|(one, _)| one).unwrap();
    assert!(world.get::<Herd>(new).unwrap().hungry > world.tick, "a pack that just came is not hungry");
    world.get_mut::<Herd>(new).unwrap().hungry = 0;
    let (mut caught, mut moods) = (Vec::new(), [0; 5]);
    for _ in 0..seconds * 60 {
        world.tick += 1;
        world.forget_mail();
        live(&mut world, species, &[], &suits, TICK);
        caught.extend(world.hear::<Caught>());
        for (_, animal) in world.view::<&Animal>().filter(|(_, animal)| animal.kind == 1) {
            moods[animal.mood as usize] += 1;
        }
    }
    (world, caught, moods)
}

#[test]
fn a_pack_creeps_up_runs_and_eats_what_it_catches() {
    let species = pack(15.0, 14.0);
    let (world, caught, moods) = hunt(&species, 50);
    println!("moods of the pack: {moods:?}, caught {caught:?}");
    assert_eq!(caught.len(), 1, "one is enough for now");
    assert!(
        moods[mood::STALK as usize] > moods[mood::RUN as usize],
        "it should creep for longer than it runs"
    );
    assert!(world.has::<Killed>(caught[0].prey), "it lies there while they eat");
    let at = world.get::<Spot>(caught[0].prey).unwrap().at;
    let far = world.view::<(&Spot, &Animal)>().filter(|(_, (_, animal))| animal.kind == 1);
    let far = far.map(|(_, (spot, _))| spot.at.distance(at)).fold(0.0, f64::max);
    assert!(far < 9.0, "one of the pack is {far} m from its meal");
    // Later nothing is left.
    let (world, caught, _) = hunt(&species, 130);
    assert!(!world.is_alive(caught[0].prey), "it still lies there");
}

#[test]
fn a_herd_gets_away_from_a_slow_pack_and_the_pack_gives_up() {
    let (world, caught, moods) = hunt(&pack(9.0, 8.0), 90);
    assert!(caught.is_empty(), "{caught:?}");
    let ran = moods[mood::RUN as usize] as f32 / 60.0 / 4.0;
    assert!(ran > 3.0 && ran < 12.0, "each of the pack ran for {ran} s");
    assert!(world.view::<&Animal>().all(|(_, animal)| animal.mood != mood::RUN), "all should be calm again");
}
