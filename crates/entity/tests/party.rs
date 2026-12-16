//! Things go from one world to another.

use das_entity::{Entity, World};
use das_math::{Random, Vec3};

das_entity::component! {
    pub struct Ship { speed: Vec3 = Vec3::ZERO, fuel: f32 = 5.0, }
    pub struct Seat { ship: Entity = Entity::NONE, pilot: Entity = Entity::NONE, since: u32 = 0, spare: u32 = 0, }
    pub struct Plate { near: Entity = Entity::NONE, kind: u32 = 0, spare: u32 = 0, }
    pub struct Friend { who: Entity = Entity::NONE, }
    pub struct Marked {}
    pub struct Unknown { value: u32 = 3, }
}

mod newer {
    das_entity::component! {
        pub struct Ship { fuel: f64 = 0.0, name: u32 = 9, spare: u32 = 0, }
    }
}

fn world() -> World {
    let mut world = World::new();
    world.register::<Ship>();
    world.register::<Seat>();
    world.register::<Friend>();
    world.register::<Marked>();
    world.register_list::<Plate>();
    world
}

/// A ship with a seat, somebody in it, and more plates than fit into one block. Its pilot knows somebody who stays.
fn full() -> (World, [Entity; 4]) {
    let mut world = world();
    world.tick = 5000;
    let stays = world.spawn(());
    let ship = world.spawn((Ship { speed: Vec3::new(1.0, 2.0, 3.0), fuel: 0.5 }, Marked {}));
    let pilot = world.spawn(Friend { who: stays });
    let seat = world.spawn(Seat { ship, pilot, since: 4990, spare: 0 });
    for kind in 0..70 {
        world.list_push(ship, Plate { near: if kind % 2 == 0 { seat } else { stays }, kind, spare: 0 });
    }
    (world, [ship, seat, pilot, stays])
}

#[test]
fn a_group_goes_to_another_world_and_its_links_stay_right() {
    let (old, [ship, seat, pilot, _]) = full();
    let mut new = world();
    new.tick = 100;
    // Its first ids are those of strangers.
    let strangers: Vec<Entity> = (0..9).map(|_| new.spawn(Marked {})).collect();
    let party = new.unpack(&old.pack(&[ship, seat, pilot])).unwrap();
    assert_eq!(party.all.iter().map(|(old, _)| *old).collect::<Vec<_>>(), [ship, seat, pilot]);
    let [ship, seat, pilot] = [ship, seat, pilot].map(|old| party.now(old));
    assert!([ship, seat, pilot].iter().all(|who| new.is_alive(*who) && !strangers.contains(who)));
    assert_eq!(new.get::<Ship>(ship).unwrap().speed, Vec3::new(1.0, 2.0, 3.0));
    assert!(new.has::<Marked>(ship));
    let seated = new.get::<Seat>(seat).unwrap();
    assert_eq!((seated.ship, seated.pilot), (ship, pilot));
    assert_eq!(party.tick(seated.since), 90, "ten ticks ago, as before");
    assert_eq!(new.get::<Friend>(pilot).unwrap().who, Entity::NONE, "nobody, and not some stranger");
    let plates = new.list::<Plate>(ship);
    assert_eq!(plates.len(), 70);
    for (kind, plate) in plates.iter().enumerate() {
        assert_eq!((plate.kind, plate.near), (kind as u32, if kind % 2 == 0 { seat } else { Entity::NONE }));
    }
    // And back home, where it all began.
    let mut home = world();
    let back = home.unpack(&new.pack(&[ship, seat, pilot])).unwrap();
    assert_eq!(home.get::<Seat>(back.now(seat)).unwrap().pilot, back.now(pilot));
    assert_eq!(new.unpack(&new.pack(&[])).unwrap().all, []);
}

#[test]
fn another_version_takes_what_it_knows() {
    let (mut old, [ship, seat, ..]) = full();
    old.register::<Unknown>();
    old.insert(ship, Unknown { value: 8 });
    let mut new = World::new();
    new.register::<newer::Ship>();
    let party = new.unpack(&old.pack(&[ship, seat])).unwrap();
    let ship = new.get::<newer::Ship>(party.now(ship)).unwrap();
    assert_eq!((ship.fuel, ship.name), (0.5, 9));
    assert_eq!(new.components_of(party.now(seat)).len(), 0);
}

#[test]
fn a_damaged_group_is_refused_and_changes_nothing() {
    let (old, [ship, seat, pilot, _]) = full();
    let bytes = old.pack(&[ship, seat, pilot]);
    let mut random = Random::new(3);
    let mut refused = 0;
    for round in 0..4000 {
        let mut damaged = bytes.clone();
        if round % 4 == 0 {
            damaged.truncate(random.below(bytes.len() as u32) as usize);
        }
        for _ in 0..random.below(3) + 1 {
            let at = random.below(damaged.len().max(1) as u32) as usize;
            if let Some(byte) = damaged.get_mut(at) {
                *byte = random.below(256) as u8;
            }
        }
        let mut new = world();
        let before = new.fingerprint();
        match new.unpack(&damaged) {
            // Numbers may be wrong, but what there is must be sound.
            Ok(_) => World::load(&mut world(), &new.save()).unwrap(),
            Err(why) => {
                assert!(why.starts_with("what came cannot be read: "), "{why}");
                assert_eq!((new.fingerprint(), new.count()), (before, 0));
                refused += 1;
            }
        }
    }
    assert!(refused > 1500, "{refused}");
}
