//! Looking over a whole map.

use das_entity::{Entity, World};
use das_math::{DVec3, Vec3};
use das_paths::{Floors, Traveller, Walkable};
use das_physics::Collider;
use das_place::{Place, Spot};

const WALKER: Traveller = Traveller { climbs: false };

fn block(world: &mut World, room: Entity, at: [f32; 3], size: [f32; 3]) {
    let spot = Spot { at: Vec3::from_array(at).wide(), place: room, ..Spot::default() };
    world.spawn((spot, Collider { size: Vec3::from_array(size), ..Collider::default() }));
}

/// 40 by 20 metres. A wall without a door shuts off the last quarter, and there is a pit two metres deep.
fn hall() -> (World, Entity) {
    let mut world = World::new();
    world.register::<Spot>();
    world.register::<Place>();
    das_physics::register(&mut world);
    das_paths::register(&mut world);
    world.tick = 1;
    let area = Walkable {
        low: Vec3::new(-20.0, -4.0, -10.0),
        high: Vec3::new(20.0, 3.0, 10.0),
        ..Walkable::default()
    };
    let room = world.spawn((Spot::default(), Place::default(), area));
    // The floor, with a hole of 4 by 4 metres at x = -8.
    block(&mut world, room, [7.0, -1.5, 0.0], [26.0, 3.0, 20.0]);
    block(&mut world, room, [-15.0, -1.5, 0.0], [10.0, 3.0, 20.0]);
    block(&mut world, room, [-8.0, -1.5, 6.0], [4.0, 3.0, 8.0]);
    block(&mut world, room, [-8.0, -1.5, -6.0], [4.0, 3.0, 8.0]);
    block(&mut world, room, [-8.0, -2.5, 0.0], [4.0, 1.0, 4.0]);
    block(&mut world, room, [10.0, 1.5, 0.0], [0.4, 3.0, 20.0]);
    // And walls all around.
    for (at, size) in [
        ([0.0, 0.0, 10.2], [41.0, 6.0, 0.4]),
        ([0.0, 0.0, -10.2], [41.0, 6.0, 0.4]),
        ([20.2, 0.0, 0.0], [0.4, 6.0, 21.0]),
        ([-20.2, 0.0, 0.0], [0.4, 6.0, 21.0]),
    ] {
        block(&mut world, room, at, size);
    }
    (world, room)
}

#[test]
fn a_survey_finds_shut_rooms_and_pits() {
    let (mut world, room) = hall();
    let floors = world.refresh::<Floors>();
    let start = [DVec3::new(-18.0, 0.0, 0.0), DVec3::new(8.0, 0.0, 0.0)];
    let survey = floors.survey(room, &start, WALKER).unwrap();
    println!("{}{}", survey.told(4.0), floors.drawn(&survey, room, 40));
    let shut = survey.cut_off[0];
    assert!((130.0..200.0).contains(&shut.square_metres) && shut.at.x > 10.0, "{shut:?}");
    let pit = survey.traps[0];
    assert!((5.0..17.0).contains(&pit.square_metres) && (pit.at.x + 8.0).abs() < 1.0, "{pit:?}");
    assert!(survey.traps.len() == 1 && pit.at.y < -1.5);
    // From the left to the right around the pit, and nowhere through the wall.
    let far = floors.walk(&survey, room, 0, start[1]).unwrap();
    assert!((26.0..29.0).contains(&far), "{far} m");
    assert_eq!(floors.walk(&survey, room, 0, DVec3::new(15.0, 0.0, 0.0)), None);
    let half = floors.drawn(&survey, room, 40).matches('=').count();
    assert!(half > 0, "somewhere both are as far away");
}

#[test]
fn the_longest_view_goes_along_the_hall() {
    let (mut world, room) = hall();
    let floors = world.refresh::<Floors>();
    let starts = [DVec3::new(-18.0, 0.0, 0.0), DVec3::new(15.0, 0.0, 0.0)];
    let survey = floors.survey(room, &starts, WALKER).unwrap();
    let sights = floors.sights(&survey, &world, room, 2.0);
    let far = sights[0];
    // From one corner to the other of the 30 by 20 metres before the wall.
    assert!((28.0..36.5).contains(&far.longest), "{far:?}");
    assert!(sights.iter().filter(|sight| sight.at.x > 11.0).all(|sight| sight.longest < 23.0));
    assert!(sights.is_sorted_by(|a, b| a.longest >= b.longest) && far.usual < far.longest);
}
