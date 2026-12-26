//! Static collision and lighting for the shared yard.
use das_entity::{Entity, World};
use das_game::{Lamp, Surroundings};
use das_math::Vec3;
use das_physics::Collider;
use das_place::{Place, Spot};
use telescope_shared::sky::{BODIES, observation, to_world};

pub fn build(world: &mut World) -> Entity {
    let night = observation();
    let light = Surroundings {
        above: Vec3::new(0.055, 0.10, 0.21),
        horizon: Vec3::new(0.24, 0.28, 0.41),
        ground: Vec3::new(0.09, 0.11, 0.16),
        sky_strength: 0.23 * night.total / 130.0,
        // The built-in sun disc is much wider than the Moon. Use only the sky and local lamps.
        sun: to_world(BODIES[0].0),
        sun_strength: 0.0,
        sun_color: Vec3::new(0.66, 0.78, 1.0),
        stars: 0.0,
        haze: 0.0,
        adapts: 0.5,
        ..Surroundings::default()
    };
    let place = world.spawn((
        Spot::default(),
        Place { gravity: Vec3::new(0.0, -9.81, 0.0), ..Place::default() },
        light,
    ));
    let at = |p: Vec3| Spot { at: p.wide(), place, ..Spot::default() };
    for solid in telescope_shared::yard::layout() {
        let (center, size) = solid.bounds();
        world.spawn((at(center), Collider { size, ..Collider::default() }));
    }
    let mut lamp = |p: Vec3, color: Vec3, strength, reach| {
        world.spawn((at(p), Lamp { color, strength, reach, ..Lamp::default() }));
    };
    lamp(Vec3::new(9.0, 2.38, -0.7), Vec3::new(1.0, 0.72, 0.42), 12.0, 5.8);
    lamp(Vec3::new(5.66, 2.22, -0.7), Vec3::new(1.0, 0.48, 0.18), 3.5, 5.5);
    lamp(Vec3::new(0.77, 1.48, -2.19), Vec3::new(1.0, 0.17, 0.065), 1.3, 3.25);
    // Cool skylight on the pad, warm spill from the porch. Keep the lunar light
    // far enough away that it does not make a bright pool on the grass.
    lamp(Vec3::new(2.1, 3.6, -0.1), Vec3::new(0.60, 0.75, 1.0), 8.0, 8.0);
    lamp(Vec3::new(-0.75, 2.34, -9.08), Vec3::new(1.0, 0.56, 0.24), 4.2, 7.0);
    lamp(to_world(BODIES[0].0) * 32.0, Vec3::new(0.60, 0.74, 1.0), 14000.0 * night.moonlight, 80.0);
    place
}

#[cfg(test)]
mod tests {
    use super::*;
    use das_game::new_world;
    use das_physics::{Form, Space, What, form, layer};
    use telescope_shared::{EYEPIECE, FINDER, TUBE, Telescope, yard::layout};

    #[test]
    fn every_piece_including_trim_fits_a_solid() {
        let mut world = new_world::<Telescope>();
        let place = build(&mut world);
        for piece in layout().into_iter().flat_map(|solid| solid.pieces) {
            let covered = world.view::<(&Spot, &Collider)>().any(|(_, (spot, collider))| {
                if spot.place != place || collider.form != form::BOX || collider.layers & layer::SOLID == 0 {
                    return false;
                }
                (0..8).all(|corner| {
                    let sign = |bit| if corner & bit == 0 { -0.5 } else { 0.5 };
                    let offset = piece.size.each_times(Vec3::new(sign(1), sign(2), sign(4)));
                    let point = piece.at + piece.turn.turn(offset);
                    let local = spot.turn.inverse().turn(point - spot.at.narrow()) - collider.middle;
                    let excess = local.abs() - collider.size * 0.5;
                    excess.x < 1e-5 && excess.y < 1e-5 && excess.z < 1e-5
                })
            });
            assert!(covered, "uncovered yard piece at {:?}", piece.at);
        }
    }

    #[test]
    fn clear_doorway_separate_lid_and_supported_parts() {
        let mut world = new_world::<Telescope>();
        let place = build(&mut world);
        let space = world.refresh::<Space>();
        let at = |p: Vec3| Spot { at: p.wide(), place, ..Spot::default() };
        let what = What::layers(layer::SOLID);
        let through = |width| {
            let door = Form::block(Vec3::new(0.2, 2.02, width));
            space.sweep(&world, door, &at(Vec3::new(4.8, 1.065, -0.7)), Vec3::X * 3.0, what)
        };
        assert!(through(1.89).is_none());
        assert!(through(1.91).is_some());
        let carry = Form::capsule(0.86, 1.8);
        let route = at(Vec3::new(2.8, 0.96, -0.7));
        assert!(space.sweep(&world, carry, &route, Vec3::X * 6.3, what).is_none());

        use telescope_shared::yard::{RING_OFFSET, RING_RADIUS};
        let end = Vec3::Z * RING_OFFSET;
        for (target, radius) in
            [(TUBE - end, RING_RADIUS), (TUBE + end, RING_RADIUS), (FINDER, 0.044), (EYEPIECE, 0.026)]
        {
            let from = target + Vec3::Y * 0.5;
            let hit = space.ray(&world, &at(from), -Vec3::Y, what).unwrap();
            assert!((hit.part - 0.5 - radius).abs() < 0.0001, "support at {target:?}");
        }
        for side in [-1., 1.] {
            let below = at(TUBE + Vec3::new(-0.35, -0.18, side * 0.21));
            let hand = Form::block(Vec3::new(0.12, 0.11, 0.16));
            assert!(space.sweep(&world, hand, &below, Vec3::X * 0.4, what).is_none());
        }
        let lid = at(FINDER + Vec3::Y * 0.2);
        assert!(space.sweep(&world, Form::ball(0.04), &lid, -Vec3::Z * 0.25, what).is_some());
    }
}
