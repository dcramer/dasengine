//! Rooms with air, as the game uses them.

use das_entity::{Entity, World};
use das_forces::Driven;
use das_machines::{Machine, Machines, Part, remove};
use das_math::Vec3;
use das_rooms::{Leak, Room, air_at};
use das_server::Host;
use farreach_server::{FarreachRules, use_door};
use farreach_shared::kinds;

/// The skiff at the station.
fn ship_of(world: &World) -> Entity {
    let ships = world.view::<(&Machine, &Driven)>().map(|(ship, _)| ship);
    ships.min().expect("there is a ship")
}

fn part_of(world: &World, ship: Entity, kind: u16) -> u32 {
    world.list::<Part>(ship).iter().find(|part| part.kind == kind).expect("the skiff has one").id
}

#[test]
fn a_ship_with_closed_doors_fills_with_air_and_a_hole_empties_it() {
    let mut host = Host::<FarreachRules>::new();
    host.step();
    let ship = ship_of(&host.world);
    let door = part_of(&host.world, ship, kinds::DOOR);
    let inside = Vec3::new(0.0, 1.5, 0.0);
    assert_eq!(air_at(&host.world, ship, inside), 0.0, "its doors are open to space");
    use_door(&mut host.world, ship, door);
    let doors = host.world.list::<Part>(ship).iter().filter(|part| part.kind == kinds::DOOR);
    assert_eq!(doors.map(|part| part.open).collect::<Vec<_>>(), [false, false], "both leaves move together");
    (0..600).for_each(|_| host.step());
    let rooms = host.world.list::<Room>(ship).to_vec();
    let main = rooms.iter().max_by_key(|room| room.cells).expect("a closed ship is a room");
    assert!(main.cells > 500 && main.air > 0.1, "{rooms:?}");
    (0..3600).for_each(|_| host.step());
    assert_eq!(air_at(&host.world, ship, inside), 1.0);
    let window = part_of(&host.world, ship, kinds::WINDOW);
    host.world.derived::<Machines>();
    remove(&mut host.world, ship, &[window]);
    (0..60).for_each(|_| host.step());
    let left = air_at(&host.world, ship, inside);
    assert!(left > 0.3 && left < 0.95, "after a second there is {left} of it");
    assert_eq!(host.world.list::<Leak>(ship).len(), 1);
    (0..1800).for_each(|_| host.step());
    assert!(air_at(&host.world, ship, inside) < 0.15, "the vent alone cannot keep up");
}
