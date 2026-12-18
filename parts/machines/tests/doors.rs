//! Parts that open.

use das_entity::World;
use das_machines::{DoorKind, Machines, Part, PartKind, build, found, open_door, prepare};
use das_math::{DVec3, Vec3};
use das_physics::{Collider, Solid};
use das_place::{Place, Spot};

#[test]
fn doors_open_and_wait_for_whoever_stands_in_them() {
    let mut world = World::new();
    das_physics::register(&mut world);
    das_forces::register(&mut world);
    das_machines::register(&mut world);
    world.tick = 1;
    world.spawn(PartKind { number: 1, ..PartKind::default() });
    world.spawn((PartKind { number: 2, high: 2, ..PartKind::default() }, DoorKind {}));
    let ship = found(&mut world, Spot::default(), Place::default(), 1.0, true);
    world.refresh_all();
    let block = build(&mut world, ship, Part { kind: 1, y: -1, anchor: true, ..Part::default() }).unwrap();
    world.refresh_all();
    let door = build(&mut world, ship, Part { kind: 2, ..Part::default() }).unwrap();
    prepare(&mut world);
    let solids = |world: &World| world.list::<Solid>(ship).iter().map(|solid| solid.size.y).sum::<f32>();
    assert_eq!(solids(&world), 3.0);
    assert!(open_door(&mut world, ship, door, true));
    assert!(!open_door(&mut world, ship, door, true), "it is open already");
    prepare(&mut world);
    assert_eq!(solids(&world), 1.0, "people walk through");
    let size = Vec3::new(0.7, 1.8, 0.7);
    let body = Collider { size, middle: Vec3::new(0.0, 0.9, 0.0), ..Collider::default() };
    let who = world.spawn((Spot { at: DVec3::new(0.5, 0.0, 1.3), place: ship, ..Spot::default() }, body));
    assert!(!open_door(&mut world, ship, door, false), "somebody has a foot in it");
    world.get_mut::<Spot>(who).unwrap().at.z = 1.4;
    assert!(open_door(&mut world, ship, door, false));
    prepare(&mut world);
    assert_eq!(solids(&world), 3.0);
    let machines = world.derived::<Machines>();
    assert_eq!(machines.of(ship).unwrap().part(door).map(|part| part.open), Some(false));
    assert!(!open_door(&mut world, ship, block, true), "a block is no door");
}
