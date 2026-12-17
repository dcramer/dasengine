//! Tests behind the promises in trust.toml.

use das_client::Room;
use das_ears::Ears;
use das_entity::World;
use das_math::{DVec3, Vec3};
use das_physics::{Collider, Space, What, layer};
use das_place::Spot;

const SOLID: What = What { layers: layer::SOLID, except: das_entity::Entity::NONE };

fn world(blocks: &[(Vec3, Vec3)]) -> World {
    let mut world = World::new();
    das_physics::register(&mut world);
    for (at, size) in blocks {
        world.spawn((
            Spot { at: at.wide(), ..Spot::default() },
            Collider { size: *size, ..Collider::default() },
        ));
    }
    world
}

/// Floor, roof and four walls around a room of that size.
fn room(size: Vec3) -> World {
    let half = size * 0.5;
    let mut blocks = Vec::new();
    for side in [-1.0, 1.0] {
        blocks.push((Vec3::new(side * (half.x + 0.5), 0.0, 0.0), Vec3::new(1.0, size.y + 2.0, size.z + 2.0)));
        blocks.push((Vec3::new(0.0, side * (half.y + 0.5), 0.0), Vec3::new(size.x + 2.0, 1.0, size.z + 2.0)));
        blocks.push((Vec3::new(0.0, 0.0, side * (half.z + 0.5)), Vec3::new(size.x + 2.0, size.y + 2.0, 1.0)));
    }
    world(&blocks)
}

fn listen(ears: &mut Ears, world: &mut World, pictures: usize) -> Room {
    let space = world.derived::<Space>();
    (0..pictures)
        .map(|i| ears.listen(world, &space, &Spot::default(), i as f64 / 60.0, SOLID))
        .last()
        .unwrap()
}

#[test]
fn rooms_are_as_large_as_they_are() {
    let mut ears = Ears::default();
    let cabin = listen(&mut ears, &mut room(Vec3::new(3.0, 2.4, 3.0)), 1);
    assert!(cabin.open < 0.01 && (1.0..2.5).contains(&cabin.size), "{cabin:?}");
    // The same ears, after a second in a hall and then on a plain.
    let hall = listen(&mut ears, &mut room(Vec3::new(40.0, 18.0, 40.0)), 60);
    assert!(hall.open < 0.05 && (9.0..25.0).contains(&hall.size), "{hall:?}");
    let mut plain = world(&[(Vec3::new(0.0, -2.0, 0.0), Vec3::new(500.0, 1.0, 500.0))]);
    let plain = listen(&mut ears, &mut plain, 60);
    assert!(plain.open > 0.8, "{plain:?}");
    let [close, _, wide, outside] = cabin.mix();
    assert!(close > 0.1 && wide < 0.01 && outside < 0.02, "{:?}", cabin.mix());
    assert!(hall.mix()[2] > 0.2 && hall.mix()[0] < 0.01, "{:?}", hall.mix());
    assert!(plain.mix().iter().sum::<f32>() < 0.15, "{:?}", plain.mix());
}

#[test]
fn walls_take_away_and_edges_take_half() {
    // A wall three metres ahead, from far on the left to the middle.
    let mut world = world(&[(Vec3::new(-10.0, 0.0, -3.0), Vec3::new(20.4, 20.0, 0.4))]);
    let space = world.derived::<Space>();
    let ears = Ears::default();
    let at =
        |x: f64| ears.heard(&world, Some(&space), &Spot::default(), DVec3::new(x, 0.0, -6.0), 1.0, SOLID);
    let (free, edge, behind) = (at(6.0), at(0.0), at(-6.0));
    assert_eq!((free.dull, free.loud), (0.0, 1.0));
    assert!(edge.dull > 0.1 && edge.dull < behind.dull, "{edge:?} {behind:?}");
    assert!(edge.loud < 1.0 && edge.loud > behind.loud);
    assert!(behind.dull > 0.5);
    // Without a world to ask, it is heard as if nothing were in the way.
    assert_eq!(ears.heard(&world, None, &Spot::default(), DVec3::new(-6.0, 0.0, -6.0), 1.0, SOLID).dull, 0.0);
}

#[test]
fn strange_places_are_quiet_places() {
    let world = World::new();
    let mut ears = Ears::default();
    let space = Space::default();
    let nowhere = Spot { at: DVec3::new(f64::NAN, 0.0, 1e300), ..Spot::default() };
    for eye in [Spot::default(), nowhere] {
        let room = ears.listen(&world, &space, &eye, f64::NAN, SOLID);
        assert!(room.mix().iter().all(|share| share.is_finite()));
        let _ = ears.heard(&world, Some(&space), &eye, DVec3::ZERO, 1.0, SOLID);
    }
}
