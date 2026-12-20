//! Tests behind the promises in trust.toml.

use das_client::{Page, Room};
use das_ears::Ears;
use das_entity::World;
use das_math::{DVec3, Vec3};
use das_physics::{Collider, Space, What, layer};
use das_place::Spot;

const SOLID: What =
    What { layers: layer::SOLID, not: 0, except: das_entity::Entity::NONE, ground_within: f32::INFINITY };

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

/// A room with a doorway in its far wall, a corridor behind that, and a second room at the end of the corridor.
fn flat() -> World {
    let wall = |x: f32, z: f32, wide: f32, deep: f32| (Vec3::new(x, 0.0, z), Vec3::new(wide, 4.0, deep));
    world(&[
        // The first room is 8 by 8 metres around the ear, and its doorway is on the right in the wall ahead.
        wall(-4.2, 0.0, 0.4, 8.8),
        wall(4.2, 0.0, 0.4, 8.8),
        wall(0.0, 4.2, 8.8, 0.4),
        wall(-1.2, -4.2, 6.4, 0.4),
        wall(3.8, -4.2, 0.8, 0.4),
        // The corridor goes to the left behind it.
        wall(4.2, -5.4, 0.4, 2.8),
        wall(1.1, -6.6, 6.6, 0.4),
        wall(-10.0, -6.6, 13.0, 0.4),
        wall(-10.0, -4.2, 12.0, 0.4),
        // The second room is behind the corridor, through a gap at x = -3 to -2.2.
        wall(-8.0, -10.0, 0.4, 7.0),
        wall(3.0, -10.0, 0.4, 7.0),
        wall(-2.5, -13.4, 11.4, 0.4),
        (Vec3::new(0.0, 2.2, -5.0), Vec3::new(40.0, 0.4, 40.0)),
        (Vec3::new(0.0, -2.2, -5.0), Vec3::new(40.0, 0.4, 40.0)),
    ])
}

#[test]
fn a_sound_comes_from_the_doorway_it_comes_through() {
    let mut world = flat();
    let mut ears = Ears::default();
    let _ = listen(&mut ears, &mut world, 120);
    let space = world.derived::<Space>();
    let at = |x: f64, z: f64| {
        let at = DVec3::new(x, 0.0, z);
        (ears.heard(&world, Some(&space), &Spot::default(), at, 1.0, SOLID), at.length() as f32)
    };
    let door = Vec3::new(2.7, 0.0, -4.2).direction_or(Vec3::Z);
    // In the corridor, straight behind the wall: around one corner.
    let (corridor, metres) = at(-1.5, -5.4);
    let from = corridor.at.unwrap();
    println!("corridor: {corridor:?}, {metres} m away");
    assert!(from.direction_or(Vec3::Z).dot(door) > 0.93, "it comes from {from:?}");
    assert!(from.length() > metres + 1.0 && from.length() < 12.0, "the way is longer than {metres} m");
    assert!(corridor.dull < 0.4 && corridor.dull > 0.1, "{corridor:?}");
    // In the second room: around two.
    let (second, metres) = at(-2.6, -10.0);
    let from = second.at.unwrap();
    println!("second room: {second:?}, {metres} m away");
    assert!(from.direction_or(Vec3::Z).dot(door) > 0.93, "it comes from {from:?}");
    assert!(second.dull > corridor.dull && from.length() > metres, "{second:?}");
    // In a closed box nothing leads to it, and it is heard through the wall.
    let mut closed = room(Vec3::new(8.0, 4.0, 8.0));
    let mut ears = Ears::default();
    let _ = listen(&mut ears, &mut closed, 60);
    let space = closed.derived::<Space>();
    let heard = ears.heard(&closed, Some(&space), &Spot::default(), DVec3::new(0.0, 0.0, -9.0), 1.0, SOLID);
    assert!(heard.dull > 0.5 && heard.at.unwrap().distance(Vec3::new(0.0, 0.0, -9.0)) < 0.01, "{heard:?}");
}

#[test]
fn a_steady_sound_is_heard_as_any_other_and_follows() {
    let mut world = flat();
    let mut ears = Ears::default();
    let _ = listen(&mut ears, &mut world, 120);
    let space = world.derived::<Space>();
    let eye = Spot::default();
    let (corridor, second) = (DVec3::new(-1.5, 0.0, -5.4), DVec3::new(-2.6, 0.0, -10.0));
    for (id, at) in [(1, DVec3::new(2.0, 0.0, 1.0)), (2, corridor), (3, second)] {
        let once = ears.heard(&world, Some(&space), &eye, at, 0.8, SOLID);
        for _ in 0..2 {
            let steady = ears.steady(&world, Some(&space), &eye, (id, at), 0.8, SOLID);
            assert_eq!(format!("{steady:?}"), format!("{once:?}"));
        }
    }
    // A door closes: the same sound is behind a wall soon, though nothing else moved.
    let at = DVec3::new(2.0, 0.0, 1.0);
    let mut shut = self::world(&[(Vec3::new(1.0, 0.0, 0.5), Vec3::new(0.2, 20.0, 20.0))]);
    let space = shut.derived::<Space>();
    let mut heard = Vec::new();
    for i in 120..140 {
        let _ = ears.listen(&shut, &space, &eye, f64::from(i) / 60.0, SOLID);
        heard.push(ears.steady(&shut, Some(&space), &eye, (1, at), 0.8, SOLID).dull);
    }
    assert!(heard[0] < 0.01 && heard[19] > 0.3, "{heard:?}");
    // Whatever jumps is looked at again at once.
    let jumped = ears.steady(&shut, Some(&space), &eye, (1, DVec3::new(-3.0, 0.0, 1.0)), 0.8, SOLID);
    assert!(jumped.dull < 0.01 && jumped.at.unwrap().x < -2.9, "{jumped:?}");
}

/// 300 noises in one picture. The shot next to us is heard, and nobody pays for looking at all the others.
#[test]
fn of_many_noises_the_loudest_are_played() {
    let names: Vec<String> = (0..12).map(|i| format!("step{i}")).chain(["shot".to_owned()]).collect();
    let mut page = Page::default();
    let text: String = names.iter().map(|name| format!("sound {name}\nair for 0.1 loud 0.5\n")).collect();
    page.load_sounds(&text).unwrap();
    let mut ears = Ears::default();
    let mut world = room(Vec3::new(40.0, 18.0, 40.0));
    listen(&mut ears, &mut world, 1);
    let space = world.derived::<Space>();
    for i in 0..300 {
        ears.noise(&names[i % 12], DVec3::new((i % 17) as f64 - 8.0, 0.0, 6.0 + (i % 9) as f64), 0.6);
    }
    ears.noise("shot", DVec3::new(1.0, 0.0, 1.0), 1.0);
    ears.play_noises(&mut page, &world, Some(&space), &Spot::default(), SOLID);
    let heard = page.heard();
    assert!(heard.len() <= 8 && heard.contains_key("shot"), "{heard:?}");
    // They do not come a second time.
    ears.play_noises(&mut page, &world, Some(&space), &Spot::default(), SOLID);
    assert!(page.heard().is_empty());
}
