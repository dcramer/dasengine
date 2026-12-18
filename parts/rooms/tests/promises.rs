//! Tests behind the promises in trust.toml.

use das_entity::{Entity, World};
use das_machines::{Air, DoorKind, Machine, Machines, Part, PartKind, build, found, open_door, remove};
use das_math::{DVec3, Vec3};
use das_place::{Place, Spot};
use das_rooms::{Hole, Leak, Room, VentKind, air_around, air_at, run, wind_at};

const TICK: f32 = 1.0 / 60.0;
const BLOCK: u16 = 1;
const DOOR: u16 = 2;
const VENT: u16 = 3;

fn world() -> World {
    let mut world = World::new();
    das_physics::register(&mut world);
    das_forces::register(&mut world);
    das_machines::register(&mut world);
    das_rooms::register(&mut world);
    world.tick = 1;
    let kind = |number: u16| PartKind { number: number.into(), ..PartKind::default() };
    world.spawn(kind(BLOCK));
    world.spawn((PartKind { high: 2, ..kind(DOOR) }, DoorKind {}));
    world.spawn((kind(VENT), VentKind { flow: 5.0 }));
    world
}

/// Blocks of a metre around `inside` cells, with walls across at each of `walls`.
fn hull(world: &mut World, inside: [i32; 3], walls: &[i32]) -> Entity {
    let ship = found(world, Spot::default(), Place::default(), 1.0, true);
    world.refresh_all();
    let mut next = 1;
    let mut parts = Vec::new();
    for x in -1..=inside[0] {
        for y in -1..=inside[1] {
            for z in -1..=inside[2] {
                let edge = [x, y, z].iter().zip(inside).any(|(at, size)| *at < 0 || *at == size);
                if edge || walls.contains(&x) {
                    let [x, y, z] = [x, y, z].map(|part| part as i16);
                    parts.push(Part { id: next, kind: BLOCK, x, y, z, anchor: next == 1, ..Part::default() });
                    next += 1;
                }
            }
        }
    }
    world.list_set(ship, &parts);
    world.get_mut::<Machine>(ship).unwrap().next = next;
    step(world);
    ship
}

fn step(world: &mut World) {
    // Whatever a test changed since the last step is what the rules did in this tick.
    run(world, TICK, 1.0);
    world.tick += 1;
    world.refresh_all();
}

fn air(world: &World, ship: Entity) -> Vec<f32> {
    world.list::<Room>(ship).iter().map(|room| room.air).collect()
}

fn set_air(world: &mut World, ship: Entity, air: &[f32]) {
    for (i, air) in air.iter().enumerate() {
        world.list_edit::<Room>(ship, i, |room| room.air = *air);
    }
}

fn take(world: &mut World, ship: Entity, cell: [i32; 3]) {
    world.refresh_all();
    let id = world.derived::<Machines>().of(ship).unwrap().part_at(cell).unwrap();
    remove(world, ship, &[id]);
}

#[test]
fn what_is_closed_off_is_a_room() {
    let mut world = world();
    let ship = hull(&mut world, [5, 3, 4], &[]);
    let [room] = world.list::<Room>(ship) else { panic!("{:?}", world.list::<Room>(ship)) };
    assert_eq!((room.cells, room.air), (60, 0.0), "built where there is no air");
    set_air(&mut world, ship, &[0.75]);
    step(&mut world);
    assert_eq!(air_at(&world, ship, Vec3::new(2.5, 1.5, 1.5)), 0.75);
    assert_eq!(air_at(&world, ship, Vec3::new(-0.2, 1.5, 1.5)), 0.75, "whoever leans into the wall");
    assert_eq!(air_at(&world, ship, Vec3::new(9.5, 1.5, 1.5)), 0.0);
    let who = world.spawn(Spot { at: DVec3::new(2.0, 0.0, 2.0), place: ship, ..Spot::default() });
    assert_eq!(air_around(&world, who, 1.6), 0.75);
    // A ship in the air of a planet has some around it, and what is built there closes it in.
    let land = world.spawn((Spot::default(), Place::default(), Air::default()));
    let there = hull(&mut world, [2, 2, 2], &[]);
    world.insert(there, Spot { place: land, ..Spot::default() });
    take(&mut world, there, [0, 2, 0]);
    for _ in 0..240 {
        step(&mut world);
    }
    assert_eq!(air_at(&world, there, Vec3::new(9.5, 1.5, 1.5)), 1.0);
    build(&mut world, there, Part { kind: BLOCK, y: 2, ..Part::default() }).unwrap();
    step(&mut world);
    assert_eq!(air(&world, there), [1.0]);
}

#[test]
fn a_hole_empties_a_room_as_fast_as_physics_says() {
    let mut world = world();
    let ship = hull(&mut world, [10, 4, 5], &[]);
    set_air(&mut world, ship, &[1.0]);
    step(&mut world);
    take(&mut world, ship, [10, 1, 2]);
    let mut half = 0;
    for tick in 1..=600 {
        step(&mut world);
        if half == 0 && air_at(&world, ship, Vec3::new(1.5, 1.5, 1.5)) < 0.5 {
            half = tick;
        }
    }
    // 200 cubic metres, and 199 of them go through a square metre in each second.
    let right = 200.0 / 199.0 * std::f32::consts::LN_2;
    let took = half as f32 * TICK;
    assert!((took - right).abs() < right * 0.05, "half of it was gone after {took} s, and not {right} s");
    assert!(world.list::<Room>(ship).is_empty(), "an empty room with a hole is outside");
    assert!(world.list::<Hole>(ship).is_empty() && world.list::<Leak>(ship).is_empty());
}

#[test]
fn it_does_not_matter_when_something_breaks() {
    let mut world = world();
    let ship = hull(&mut world, [10, 4, 5], &[]);
    set_air(&mut world, ship, &[1.0]);
    step(&mut world);
    take(&mut world, ship, [10, 1, 2]);
    // As if a tool had done it between two ticks.
    world.refresh_all();
    step(&mut world);
    let left = air(&world, ship);
    assert!(left.len() == 1 && left[0] > 0.9 && left[0] < 1.0, "{left:?}");
}

#[test]
fn two_rooms_share_their_air_through_a_door() {
    let mut world = world();
    let ship = hull(&mut world, [9, 3, 4], &[4]);
    take(&mut world, ship, [4, 0, 1]);
    take(&mut world, ship, [4, 1, 1]);
    world.refresh_all();
    let door = build(&mut world, ship, Part { kind: DOOR, x: 4, y: 0, z: 1, ..Part::default() }).unwrap();
    step(&mut world);
    assert_eq!(air(&world, ship).len(), 2);
    set_air(&mut world, ship, &[1.0, 0.2]);
    step(&mut world);
    assert_eq!(air(&world, ship), [1.0, 0.2], "nothing goes through a closed door");
    world.refresh_all();
    assert!(open_door(&mut world, ship, door, true));
    assert!(!open_door(&mut world, ship, door, true), "it is open already");
    step(&mut world);
    let now = air(&world, ship);
    assert!(now[0] < 1.0 && now[1] > 0.2 && now[0] > now[1], "{now:?}");
    let stream = wind_at(&world, ship, Vec3::new(2.5, 1.0, 1.5));
    assert!(stream.x > 1.0 && stream.x > stream.y.abs() + stream.z.abs(), "{stream:?}");
    for _ in 0..600 {
        step(&mut world);
        let sum: f32 = world.list::<Room>(ship).iter().map(|room| room.air * room.cells as f32).sum();
        assert!((sum - 57.6).abs() < 0.01, "{sum}");
    }
    assert_eq!(air(&world, ship).len(), 1, "both are one now");
    world.refresh_all();
    assert!(open_door(&mut world, ship, door, false));
    step(&mut world);
    let now = air(&world, ship);
    assert!(now.len() == 2 && now.iter().all(|air| (air - 57.6 / 98.0).abs() < 0.001), "{now:?}");
}

#[test]
fn a_wall_divides_a_room_and_takes_no_air() {
    let mut world = world();
    let ship = hull(&mut world, [7, 1, 1], &[]);
    set_air(&mut world, ship, &[0.8]);
    step(&mut world);
    // Also where the room had its first cell.
    for (x, rooms) in [(3, 2), (0, 2), (5, 3)] {
        world.refresh_all();
        build(&mut world, ship, Part { kind: BLOCK, x, ..Part::default() }).unwrap();
        step(&mut world);
        assert_eq!(air(&world, ship), vec![0.8; rooms], "after a wall at {x}");
    }
}

#[test]
fn vents_fill_what_they_touch() {
    let mut world = world();
    let ship = hull(&mut world, [9, 2, 5], &[4]);
    world.refresh_all();
    build(&mut world, ship, Part { kind: VENT, ..Part::default() }).unwrap();
    for _ in 0..240 {
        step(&mut world);
    }
    // 39 cubic metres, and 20 have come.
    let now = air(&world, ship);
    assert!((now[0] - 20.0 / 39.0).abs() < 0.01 && now[1] == 0.0, "{now:?}");
    for _ in 0..600 {
        step(&mut world);
    }
    assert_eq!(air(&world, ship), [1.0, 0.0]);
}

#[test]
fn streams_go_to_the_hole_and_out_of_it() {
    let mut world = world();
    let ship = hull(&mut world, [10, 5, 5], &[]);
    set_air(&mut world, ship, &[1.0]);
    step(&mut world);
    take(&mut world, ship, [10, 2, 2]);
    step(&mut world);
    let hole = Vec3::new(10.5, 2.5, 2.5);
    let wind = |at: Vec3| wind_at(&world, ship, at);
    let (near, far) = (wind(Vec3::new(8.5, 2.5, 2.5)), wind(Vec3::new(6.5, 2.5, 2.5)));
    assert!((near.length() / far.length() - 4.0).abs() < 0.01, "{near:?} and {far:?}");
    let aside = Vec3::new(9.5, 0.5, 4.5);
    assert!(wind(aside).direction_or(Vec3::Y).dot((hole - aside).direction_or(Vec3::Y)) > 0.999);
    assert!(wind(Vec3::new(12.5, 2.5, 2.5)).x > 5.0, "outside it goes away from the ship");
    assert_eq!(wind(Vec3::new(5.5, 8.5, 2.5)), Vec3::ZERO, "nothing is sucked in from the roof");
    let pulls = das_rooms::drag(&world, ship, Vec3::new(9.5, 2.5, 2.5), Vec3::ZERO, (80.0, 0.7), 1.0, TICK);
    assert!(pulls.x > 0.05 && pulls.x < 2.0, "{pulls:?}");
}

#[test]
fn a_copy_goes_on_in_the_same_way() {
    let mut world = world();
    let ship = hull(&mut world, [9, 3, 4], &[4]);
    set_air(&mut world, ship, &[1.0, 0.7]);
    step(&mut world);
    take(&mut world, ship, [4, 1, 1]);
    take(&mut world, ship, [9, 1, 1]);
    for _ in 0..5 {
        step(&mut world);
    }
    // It has nothing that is worked out, such as after loading.
    let mut copy = world.clone();
    for i in 0..90 {
        if i == 30 {
            take(&mut world, ship, [2, 3, 2]);
            take(&mut copy, ship, [2, 3, 2]);
        }
        step(&mut world);
        step(&mut copy);
        assert_eq!(world.fingerprint(), copy.fingerprint(), "after {i} ticks");
    }
}

#[test]
fn nonsense_in_the_lists_does_no_harm() {
    let mut world = world();
    let ship = hull(&mut world, [4, 3, 4], &[]);
    let hole = Hole { x: i16::MAX, y: i16::MIN, z: 0, ..Hole::default() };
    world.list_push(ship, hole);
    world.list_push(ship, Leak { at: Vec3::new(f32::NAN, 0.0, 0.0), flow: f32::INFINITY, ..Leak::default() });
    world.list_push(ship, Room { x: i16::MIN, ..Room::default() });
    let _ = wind_at(&world, ship, Vec3::new(1.0, 1.0, 1.0));
    step(&mut world);
    step(&mut world);
    assert_eq!(world.list::<Room>(ship).len(), 1);
    assert!(world.list::<Hole>(ship).is_empty() && world.list::<Leak>(ship).is_empty());
    assert_eq!(air_at(&world, ship, Vec3::new(f32::NAN, f32::INFINITY, 0.0)), 0.0);
}

#[test]
#[ignore = "measures time"]
fn budget_a_station_loses_a_wall() {
    let mut world = world();
    let ship = hull(&mut world, [60, 20, 60], &[10, 20, 30, 40, 50]);
    set_air(&mut world, ship, &[1.0; 6]);
    step(&mut world);
    take(&mut world, ship, [60, 5, 5]);
    world.refresh_all();
    let start = std::time::Instant::now();
    run(&mut world, TICK, 1.0);
    let took = start.elapsed().as_secs_f64() * 1000.0;
    println!("{} parts, {took:.2} ms in the tick of the hit", world.list::<Part>(ship).len());
    assert!(took < 8.0, "{took:.2} ms, over the budget of 8 ms");
}
