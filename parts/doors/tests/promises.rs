use das_doors::{Door, advance, leaves, spawn};
use das_entity::{Entity, World};
use das_math::{DVec3, Vec3};
use das_physics::{Space, What, layer};
use das_place::{Place, Spot};

struct Hall {
    world: World,
    door: Entity,
    person: Entity,
}

fn hall() -> Hall {
    let mut world = World::new();
    das_physics::register(&mut world);
    das_doors::register(&mut world);
    let place = world.spawn((Spot::default(), Place::default()));
    let door = spawn(&mut world, Spot { place, ..Spot::default() }, Vec3::new(4.0, 3.0, 0.2));
    let person = world.spawn((Spot { at: DVec3::new(0.0, 0.0, 20.0), place, ..Spot::default() },));
    Hall { world, door, person }
}

impl Hall {
    fn stands(&mut self, z: f64, seconds: f32) -> f32 {
        self.world.get_mut::<Spot>(self.person).unwrap().at = DVec3::new(0.0, 0.0, z);
        for _ in 0..(seconds * 60.0) as u32 {
            advance(&mut self.world, &[self.person], 1.0 / 60.0);
        }
        self.world.get::<Door>(self.door).unwrap().open
    }

    /// Whether something flies through at the height of a chest, with doors in its way or without.
    fn is_free(&mut self, what: What) -> bool {
        self.world.refresh::<Space>();
        let space = self.world.derived_before::<Space>().unwrap();
        let eye = Spot { at: DVec3::new(0.3, 1.2, 3.0), ..*self.world.get::<Spot>(self.door).unwrap() };
        space.ray(&self.world, &eye, Vec3::new(0.0, 0.0, -6.0), what).is_none()
    }

    fn edit(&mut self, change: impl FnOnce(&mut Door)) {
        change(&mut self.world.get_mut::<Door>(self.door).unwrap());
    }
}

#[test]
fn a_door_opens_for_who_comes_and_shuts_behind_them() {
    let mut hall = hall();
    let solid = What::layers(layer::SOLID);
    assert_eq!(leaves(&hall.world, hall.door).len(), 2);
    assert_eq!(hall.stands(20.0, 1.0), 0.0);
    assert!(!hall.is_free(solid), "one sees through a shut door");
    assert!(hall.is_free(solid.without(layer::DOOR)), "paths do not lead through");
    assert_eq!(hall.stands(2.5, 1.0), 1.0);
    assert!(hall.is_free(solid));
    assert_eq!(hall.stands(0.0, 10.0), 1.0, "it shuts on somebody");
    assert_eq!(hall.stands(-20.0, 3.0), 0.0);
    assert!(!hall.is_free(solid));
}

#[test]
fn without_power_one_has_to_push() {
    let mut hall = hall();
    hall.edit(|door| door.powered = false);
    assert_eq!(hall.stands(2.5, 5.0), 0.0, "it opens by itself");
    let part = hall.stands(1.0, 1.0);
    assert!((0.1..0.6).contains(&part), "{part} after a second");
    assert_eq!(hall.stands(20.0, 10.0), part, "it does not stay as it was left");
    assert_eq!(hall.stands(1.0, 5.0), 1.0);
}

#[test]
fn a_door_opens_for_somebody_outside_of_its_place() {
    let mut hall = hall();
    let Hall { world, door, person } = &mut hall;
    let ship = world.get::<Spot>(*door).unwrap().place;
    let space = world.spawn((Spot::default(), Place::default()));
    *world.get_mut::<Spot>(ship).unwrap() =
        Spot { at: DVec3::new(500.0, 0.0, 0.0), place: space, ..Spot::default() };
    for (x, open) in [(0.0, 0.0), (500.0, 1.0)] {
        *world.get_mut::<Spot>(*person).unwrap() =
            Spot { at: DVec3::new(x, 0.0, 2.0), place: space, ..Spot::default() };
        (0..60).for_each(|_| advance(world, &[*person], 1.0 / 60.0));
        assert_eq!(world.get::<Door>(*door).unwrap().open, open);
    }
}

#[test]
fn a_locked_door_stays_shut() {
    let mut hall = hall();
    hall.edit(|door| door.locked = true);
    let ways = What::layers(layer::SOLID).without(layer::DOOR);
    assert!(hall.is_free(ways));
    assert_eq!(hall.stands(1.0, 5.0), 0.0);
    assert!(!hall.is_free(ways), "paths lead through a locked door");
    hall.edit(|door| door.locked = false);
    assert_eq!(hall.stands(1.0, 5.0), 1.0);
    assert!(hall.is_free(ways));
}

#[test]
fn strange_doors_are_no_problem() {
    let mut hall = hall();
    let place = hall.world.get::<Spot>(hall.door).unwrap().place;
    let flat = spawn(&mut hall.world, Spot { place, ..Spot::default() }, Vec3::ZERO);
    for wrong in [0.0, -3.0, f32::NAN] {
        for door in [flat, hall.door] {
            let mut door = hall.world.get_mut::<Door>(door).unwrap();
            (door.seconds, door.heavy, door.near) = (wrong, wrong, wrong);
        }
        assert!((0.0..=1.0).contains(&hall.stands(0.5, 1.0)));
    }
    // Nobody is there any more.
    let gone = hall.person;
    hall.world.despawn(gone);
    advance(&mut hall.world, &[gone, Entity::NONE], 1.0 / 60.0);
}
