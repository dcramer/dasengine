//! Where an eye may be, so that it never looks through the ground.

use das_ground::Lands;
use das_physics::Ground;
use das_place::Spot;

/// Metres. The ground is drawn a little coarser than it is, and an eye that is closer could look out through it.
const ROOM: f32 = 0.3;

/// Moves an eye a little away from ground that is too close, as when somebody swims up to the roof of a cave. Call it
/// in `Client::camera`. Between a floor and a roof with less room than that, it ends up in the middle.
pub fn keep_clear(lands: &Lands, eye: &mut Spot) {
    let Some(shell) = lands.of(eye.place) else { return };
    for _ in 0..4 {
        let (far, way) = shell.distance(eye.at);
        #[cfg(fault = "eyes_look_through_roofs")]
        let far = far + ROOM;
        if far >= ROOM {
            return;
        }
        eye.at += (way * (ROOM - far)).wide();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use das_entity::World;
    use das_ground::{Recipe, dig, prepare, register};
    use das_math::{DVec3, Vec3};
    use das_place::Place;

    #[test]
    fn an_eye_stays_away_from_the_roof_of_a_cave() {
        let mut world = World::default();
        register(&mut world);
        let place = world.spawn((Place::default(), Spot::default()));
        Recipe::read("wide 300\nseed 4\nhills scale 400 height 1\nmatter 1\n")
            .unwrap()
            .put(&mut world, place);
        prepare(&mut world);
        dig(&mut world, place, DVec3::new(0.0, -9.0, 0.0), 3.0).unwrap();
        prepare(&mut world);
        let lands = world.derived_before::<Lands>().unwrap();
        let shell = lands.of(place).unwrap();
        let moved = |at: DVec3| {
            let mut eye = Spot { at, place, ..Spot::default() };
            keep_clear(&lands, &mut eye);
            eye.at
        };
        let close = DVec3::new(0.0, -6.15, 0.0);
        assert!(shell.distance(close).0 < 0.25, "it is just under the roof");
        assert!(shell.distance(moved(close)).0 > ROOM - 0.03, "{:?}", moved(close));
        assert!(moved(close).distance(close) < 0.35);
        // Nobody else is moved.
        for at in [DVec3::new(0.0, -9.0, 0.0), shell.first_surface(DVec3::ZERO) + (Vec3::Y * 1.6).wide()] {
            assert_eq!(moved(at), at);
        }
    }
}
