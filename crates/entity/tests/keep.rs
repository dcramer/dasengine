//! A world that is kept piece by piece is the same as one that is saved whole.

use das_entity::{Changes, Component, Entity, Kept, Whole, World, component};
use das_math::Random;
use std::time::Instant;

component! {
    pub struct Spot { x: f64 = 0.0, y: f64 = 0.0 }
    pub struct Health { now: f32 = 100.0, most: f32 = 100.0 }
    pub struct Frozen {}
    pub struct Plate { id: u32 = 0, damage: u32 = 0 }
    pub struct Note { word: u32 = 0 }
}

fn world() -> World {
    let mut world = World::new();
    world.register::<Spot>();
    world.register::<Health>();
    world.register::<Frozen>();
    world.register_list::<Plate>();
    world.register_list::<Note>();
    world.tick = 1;
    world
}

/// Everything in a world, whatever order it is stored in.
fn all(world: &World) -> Vec<String> {
    let mut all: Vec<Entity> = world.entities().collect();
    all.sort_unstable();
    all.into_iter()
        .map(|who| {
            let parts: Vec<_> =
                world.parts(who).map(|(_, info, bytes, tick)| (info.name, bytes, tick)).collect();
            let lists: Vec<_> = world.lists_as_bytes(who).filter(|(_, items)| !items.is_empty()).collect();
            format!("{who} {parts:?} {lists:?}")
        })
        .collect()
}

fn change(world: &mut World, living: &mut Vec<Entity>, random: &mut Random) {
    let pick = random.below(living.len().max(1) as u32) as usize;
    let number = random.below(1000);
    let Some(who) = living.get(pick).copied() else {
        living.push(world.spawn(Spot::default()));
        return;
    };
    match random.below(14) {
        0 => living.push(world.spawn((Spot { x: f64::from(number), y: 0.0 }, Health::default()))),
        1 => living.push(world.spawn(())),
        2 => {
            world.despawn(who);
            living.swap_remove(pick);
        }
        3 => {
            let _ = world.insert(who, Frozen {});
        }
        4 => drop(world.remove::<Frozen>(who)),
        5 => {
            let _ = world.insert(who, Health { now: number as f32, most: 1.0 });
        }
        6 => drop(world.remove::<Spot>(who)),
        7 => {
            for id in 0..number % 70 {
                world.list_push(who, Plate { id, damage: number });
            }
        }
        8 | 9 => {
            for _ in 0..number % 50 {
                let many = world.list::<Plate>(who).len() as u32;
                world.list_remove::<Plate>(who, random.below(many.max(1)) as usize);
            }
        }
        10 => world.list_set(who, &[Note { word: number }][..(number % 2) as usize]),
        _ => {
            if let Some(mut spot) = world.get_mut::<Spot>(who) {
                spot.y = f64::from(number);
            }
        }
    }
}

#[test]
fn what_was_kept_piece_by_piece_is_the_whole_world() {
    for seed in 0..12 {
        let (mut world, mut random, mut living) = (world(), Random::new(seed), Vec::new());
        let (mut kept, mut whole) = (Kept::default(), Whole::default());
        for round in 0..60 {
            for _ in 0..random.below(12) {
                world.tick += 1;
                (0..random.below(6)).for_each(|_| change(&mut world, &mut living, &mut random));
            }
            // Something may still change in a tick that was already written.
            whole.take(kept.changes(&world));
            change(&mut world, &mut living, &mut random);
            whole.take(kept.changes(&world));
            let mut other = self::world();
            let again = Kept::load(&whole, &mut other).unwrap();
            assert_eq!(all(&other), all(&world), "seed {seed}, round {round}");
            assert_eq!(other.tick, world.tick);
            if round % 7 == 3 {
                // The server starts again, and goes on from what was kept.
                (world, kept) = (other, again);
            }
        }
        // Ids are never used twice, not even by the loaded world.
        let ended: Vec<Entity> = living.drain(..10.min(living.len())).collect();
        for who in &ended {
            world.despawn(*who);
        }
        whole.take(kept.changes(&world));
        let mut other = self::world();
        Kept::load(&whole, &mut other).unwrap();
        for _ in 0..ended.len() + 5 {
            let new = other.spawn(());
            assert!(!ended.contains(&new) && !world.is_alive(new), "{new} was given out twice");
        }
    }
}

#[test]
fn only_what_changed_is_written() {
    let mut world = world();
    let all: Vec<Entity> = (0..1000).map(|_| world.spawn((Spot::default(), Health::default()))).collect();
    for id in 0..320 {
        world.list_push(all[5], Plate { id, damage: 0 });
    }
    let mut kept = Kept::default();
    let first = kept.changes(&world);
    assert_eq!((first.put.len(), first.gone.len(), first.versions.len()), (2010, 0, 5));
    world.tick += 1;
    assert!(
        kept.changes(&world).put.len() == 2010,
        "what changed in the tick of the last save is written again"
    );
    world.tick += 1;
    let nothing = Changes { tick: world.tick, ..Changes::default() };
    assert_eq!(kept.changes(&world), nothing);
    world.get_mut::<Health>(all[7]).unwrap().now = 5.0;
    world.list_edit::<Plate>(all[5], 100, |plate| plate.damage = 9);
    world.despawn(all[9]);
    let changes = kept.changes(&world);
    let blocks: Vec<u32> = changes.put.iter().map(|(piece, _)| piece.block).collect();
    assert_eq!((blocks, changes.gone.len()), (vec![0, 3], 2));
}

mod later {
    das_entity::component! {
        /// `most` is gone, `now` became 64-bit, and `armour` is new.
        pub struct Health { now: f64 = 1.0, armour: f64 = 7.0 }
        pub struct Plate { damage: u32 = 0, glows: u32 = 3, id: u32 = 0 }
    }
}

#[test]
fn a_world_goes_on_after_its_components_changed_and_changed_back() {
    let mut old = world();
    let all: Vec<Entity> =
        (0..4).map(|i| old.spawn((Spot::default(), Health { now: i as f32, most: 9.0 }))).collect();
    for id in 0..40 {
        old.list_push(all[1], Plate { id, damage: id });
    }
    old.tick += 1;
    let mut whole = Whole::default();
    whole.take(Kept::default().changes(&old));

    let later = || {
        let mut world = World::new();
        world.register::<later::Health>();
        world.register_list::<later::Plate>();
        world
    };
    let mut new = later();
    let mut kept = Kept::load(&whole, &mut new).unwrap();
    assert_eq!(*new.get::<later::Health>(all[3]).unwrap(), later::Health { now: 3.0, armour: 7.0 });
    new.tick += 5;
    // Only one of them changes, and only one part of the list.
    new.get_mut::<later::Health>(all[2]).unwrap().armour = 1.0;
    new.list_edit::<later::Plate>(all[1], 35, |plate| plate.glows = 8);
    new.despawn(all[0]);
    whole.take(kept.changes(&new));

    let mut again = later();
    Kept::load(&whole, &mut again).unwrap();
    assert_eq!(self::all(&again), self::all(&new));
    let plates = again.list::<later::Plate>(all[1]);
    assert_eq!((plates[35].glows, plates[35].id, plates[2].glows, plates[2].id), (8, 35, 3, 2));

    // An older game reads the same world, and what the newer one knew nothing about is still there.
    let mut back = world();
    Kept::load(&whole, &mut back).unwrap();
    assert!(back.has::<Spot>(all[2]) && !back.is_alive(all[0]));
    assert_eq!(*back.get::<Health>(all[2]).unwrap(), Health { now: 2.0, most: 100.0 });
    assert_eq!(*back.get::<Health>(all[3]).unwrap(), Health { now: 3.0, most: 9.0 });
}

#[test]
fn damaged_pieces_are_refused_or_make_a_sound_world() {
    let (mut world, mut random, mut living) = (world(), Random::new(4), Vec::new());
    (0..300).for_each(|_| change(&mut world, &mut living, &mut random));
    let mut whole = Whole::default();
    whole.take(Kept::default().changes(&world));
    let mut target = self::world();
    target.spawn(Frozen {});
    let before = target.fingerprint();
    let mut refused = 0;
    for _ in 0..3000 {
        let mut bad = whole.clone();
        let keys: Vec<_> = bad.pieces.keys().copied().collect();
        let key = keys[random.below(keys.len() as u32) as usize];
        match random.below(6) {
            0 => drop(bad.pieces.remove(&key)),
            1 => bad.pieces.get_mut(&key).unwrap().truncate(random.below(9) as usize),
            2 => {
                let bytes = bad.pieces.remove(&key).unwrap();
                let entity = key.entity ^ 1 << random.below(64);
                bad.pieces.insert(das_entity::Piece { entity, ..key }, bytes);
            }
            3 => {
                let at = random.below(bad.versions.len() as u32);
                let bytes = bad.versions.get_mut(&at).unwrap();
                let at = random.below(bytes.len() as u32) as usize;
                bytes[at] ^= 1 << random.below(8);
            }
            4 => drop(bad.lives.remove(&0)),
            _ => {
                let bytes = bad.pieces.get_mut(&key).unwrap();
                if !bytes.is_empty() {
                    let at = random.below(bytes.len() as u32) as usize;
                    bytes[at] ^= 1 << random.below(8);
                }
            }
        }
        let mut copy = target.clone();
        match Kept::load(&bad, &mut copy) {
            Err(problem) => {
                refused += 1;
                assert!(problem.starts_with("this world cannot be loaded: "), "{problem}");
                assert_eq!(copy.fingerprint(), before, "a refused world changed this one");
            }
            Ok(mut kept) => {
                let new = copy.spawn(Frozen {});
                assert!(copy.has::<Frozen>(new));
                let _ = kept.changes(&copy);
            }
        }
    }
    assert!(refused > 500, "{refused} of 3000 were refused");
}

#[test]
#[ignore = "budget"]
fn budget_keeping_100_000_things() {
    let mut world = world();
    let all: Vec<Entity> =
        (0..100_000).map(|i| world.spawn((Spot { x: f64::from(i), y: 0.0 }, Health::default()))).collect();
    let mut kept = Kept::default();
    kept.changes(&world);
    world.tick += 1;
    kept.changes(&world);
    let mut least = f64::MAX;
    for round in 0..20 {
        world.tick += 1;
        for i in 0..1000 {
            world.get_mut::<Spot>(all[(i * 97 + round) % all.len()]).unwrap().y += 1.0;
        }
        world.tick += 1;
        let start = Instant::now();
        let changes = kept.changes(&world);
        least = least.min(start.elapsed().as_secs_f64() * 1e3);
        assert_eq!(changes.put.len(), 1000);
    }
    println!("keeping: {least:.2} ms to find 1,000 changes among 100,000 things with {} bytes each", {
        Spot::INFO.size + Health::INFO.size
    });
    assert!(least < 3.0, "{least} ms");
}
