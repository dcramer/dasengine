//! Residents of a whole planet.

use das_entity::World;
use das_ground::{Lands, Recipe};
use das_math::{DVec3, Quat, Vec3};
use das_movement::{Legs, Walker, walk_all};
use das_place::{Place, Spot, up_at};
use das_residents::{Book, Doing, Now, Post, Resident, live};

/// Nobody is near, so they do not walk step by step. They must still look right for whoever comes by.
#[test]
fn someone_unseen_stands_upright_all_around_a_planet() {
    let mut world = World::new();
    das_physics::register(&mut world);
    das_movement::register(&mut world);
    das_paths::register(&mut world);
    das_ground::register(&mut world);
    das_treks::register(&mut world);
    das_residents::register(&mut world);
    world.tick = 1;
    let planet = world.spawn((Spot::default(), Place { pull: 9.8, radius: 90.0, ..Place::default() }));
    Recipe::read("radius 90\nseed 2\nhills scale 40 height 3\nmatter 1").unwrap().put(&mut world, planet);
    das_ground::prepare(&mut world);
    world.refresh_all();
    let book = Book::read("post 1 pole\nroutine 1 pilgrim\n  0:00 at pole").unwrap();
    let on = |world: &World, at: DVec3| {
        world.derived_before::<Lands>().unwrap().of(planet).unwrap().first_surface(at)
    };
    let (from, to) = (on(&world, DVec3::new(10.0, 90.0, 0.0)), on(&world, DVec3::new(0.0, -90.0, 20.0)));
    let turn = Quat::around(Vec3::X, std::f32::consts::PI);
    world.spawn((Spot { at: to, place: planet, turn }, Post { kind: 1, ..Post::default() }));
    let legs = Legs { walk: 4.0, ..Legs::default() };
    let spot = Spot { at: from, place: planet, ..Spot::default() };
    let who = world.spawn((spot, Walker::default(), legs, Resident { routine: 1, ..Resident::default() }));
    for _ in 0..60 * 100 {
        world.tick += 1;
        das_ground::prepare(&mut world);
        world.refresh_all();
        das_treks::plan(&mut world);
        let wishes = live(&mut world, &book, Now { hours: 9.0, people: &[], near: 30.0 }, 1.0 / 60.0);
        walk_all(&mut world, &wishes, 1.0 / 60.0);
        world.forget_mail();
        let spot = *world.get::<Spot>(who).unwrap();
        let up = up_at(&world, planet, spot.at).unwrap();
        assert!(spot.turn.up().dot(up) > 0.99, "leans over at {:?}", spot.at);
        assert!(on(&world, spot.at).distance(spot.at) < 2.5, "not on the ground at {:?}", spot.at);
    }
    assert_eq!(world.get::<Doing>(who).unwrap().kind, 1, "{:?}", world.get::<Spot>(who));
}
