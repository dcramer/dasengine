use das_dark::{BEAM, DARK, Lights};
use das_entity::World;
use das_game::Lamp;
use das_math::{DVec3, Quat, Vec3};
use das_place::Spot;

fn hall(lamp: Lamp) -> Lights {
    let mut world = World::new();
    world.register::<Spot>();
    world.register::<Lamp>();
    let down = Quat::around(Vec3::X, -std::f32::consts::FRAC_PI_2);
    world.spawn((Spot { at: DVec3::new(0.0, 6.0, 0.0), turn: down, ..Spot::default() }, lamp));
    Lights::of(&world)
}

#[test]
fn under_a_lamp_it_is_bright_and_beside_it_dark() {
    let lights = hall(Lamp { strength: 200.0, reach: 16.0, cone: 40.0, ..Lamp::default() });
    let at = |x: f64| lights.at(DVec3::new(x, 1.0, 0.0));
    assert!(at(0.0) > 5.0 && at(1.5) > 3.0, "{} and {}", at(0.0), at(1.5));
    assert!(at(6.0) < DARK && at(30.0) == 0.0, "{} and {}", at(6.0), at(30.0));
    // One without a shade shines to the side as well.
    let around = hall(Lamp { strength: 200.0, reach: 16.0, ..Lamp::default() });
    assert!(around.at(DVec3::new(6.0, 6.0, 0.0)) > DARK);
}

#[test]
fn a_beam_shows_what_is_in_it() {
    let shows = |x: f64, z: f64| BEAM.shows(DVec3::ZERO, -Vec3::Z, DVec3::new(x, 0.0, z));
    assert!(shows(0.0, -10.0) && shows(3.0, -10.0));
    assert!(!shows(8.0, -10.0) && !shows(0.0, 10.0) && !shows(0.0, -60.0));
}

#[test]
fn strange_lamps_are_no_problem() {
    for (strength, reach) in [(0.0, 10.0), (-5.0, 10.0), (10.0, 0.0), (f32::NAN, 10.0), (10.0, f32::NAN)] {
        let light = hall(Lamp { strength, reach, ..Lamp::default() }).at(DVec3::new(0.0, 6.0, 0.0));
        assert_eq!(light, 0.0, "{strength} and {reach}");
    }
}
