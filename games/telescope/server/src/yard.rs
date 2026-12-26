//! Static collision and lighting for the shared yard.
use das_entity::{Entity, World};
use das_game::{Lamp, Surroundings};
use das_math::{Quat, Vec3};
use das_physics::Collider;
use das_place::{Place, Spot};
use telescope_shared::{
    sky::{BODIES, observation, to_world},
    yard::{FESTOONS, PORCH, TASK, layout},
};

const TUBES: [Vec3; 2] = [Vec3::new(8.6, 2.49, -1.45), Vec3::new(8.6, 2.49, 0.05)];
const STRIPS: [Vec3; 2] = [TASK, Vec3::new(8.6, 2.38, -2.91)];

/// Update the actual lamps when the switch changes. The client mirrors the
/// same mode on the diffusers. Keep both sets fixed to their own fixtures.
pub fn set_shed_mode(world: &mut World, mode: u32) {
    world.each::<(&mut Lamp, &Spot)>(|_, (mut lamp, spot)| {
        let at = spot.at.narrow();
        if TUBES.contains(&at) {
            lamp.strength = if mode == 2 { 5.6 } else { 0. };
        } else if STRIPS.contains(&at) {
            lamp.strength = if mode != 1 {
                0.
            } else if at == TASK {
                5.8
            } else {
                1.65
            };
        }
    });
}

pub fn build(world: &mut World) -> Entity {
    let night = observation();
    let moon = to_world(BODIES[0].0);
    let light = Surroundings {
        above: Vec3::new(0.067, 0.115, 0.215),
        horizon: Vec3::new(0.24, 0.28, 0.41),
        ground: Vec3::new(0.09, 0.11, 0.16),
        sky_strength: 0.34 * night.total / 130.0,
        // A nonzero sun also paints a second, oversize disc over the lunar mesh.
        sun: moon,
        sun_strength: 0.0,
        sun_color: Vec3::new(0.66, 0.78, 1.0),
        stars: 0.0,
        haze: 0.0012,
        haze_low: 1.25,
        haze_color: Vec3::new(0.74, 0.82, 1.0),
        darkest: 0.032,
        adapts: 0.58,
        ..Surroundings::default()
    };
    let place = world.spawn((
        Spot::default(),
        Place { gravity: Vec3::new(0.0, -9.81, 0.0), ..Place::default() },
        light,
    ));
    let at = |p: Vec3| Spot { at: p.wide(), place, ..Spot::default() };
    for solid in layout() {
        let spot = Spot { turn: solid.turn, ..at(solid.middle) };
        world.spawn((spot, Collider { size: solid.size, form: solid.form, ..Collider::default() }));
    }
    let mut lamp = |p: Vec3, way: Vec3, cone, color, strength, reach| {
        let spot = Spot { turn: Quat::facing(way, Vec3::Y), ..at(p) };
        world.spawn((spot, Lamp { color, strength, reach, cone, ..Lamp::default() }));
    };
    for p in TUBES {
        lamp(p, -Vec3::Y, 112., Vec3::new(1., 0.84, 0.69), 0., 6.5);
    }
    // Aim down from the aisle side, clear of the raised lid. The other
    // strip washes the rest of the workshop without lighting the rafters.
    let red = Vec3::new(1., 0.043, 0.019);
    lamp(TASK, Vec3::new(10.32, 0.951, -1.94) - TASK, 74., red, 0., 4.);
    lamp(STRIPS[1], Vec3::new(0., -1.55, 1.8), 94., red, 0., 6.);

    // Treat the pair of lanterns as one broad source and group the
    // festoons by side. The eastern run lights the walk to the shed.
    lamp(PORCH, -Vec3::Y, 113., Vec3::new(1., 0.63, 0.36), 5.9, 8.);
    for p in FESTOONS {
        lamp(p, -Vec3::Y, 105., Vec3::new(1., 0.55, 0.28), 4.7, 11.);
    }

    // Put the whole playable volume inside the constant part of beam().
    // The distance stays within network relevance, even at the far fence.
    // Scale power with distance squared. Diffuse fill comes from the sky.
    let distance = 100.;
    lamp(moon * distance, -moon, 55., light.sun_color, 11.3 * distance * distance * night.moonlight, 380.);
    set_shed_mode(world, 2);
    place
}

#[cfg(test)]
mod tests {
    use super::*;
    use das_game::new_world;
    use das_math::cos;
    use das_physics::{Form, Space, What, layer};
    use telescope_shared::{
        TUBE, Telescope,
        yard::{RING_OFFSET, RING_RADIUS, SHED_EYEPIECE, SHED_FINDER, SHED_SWITCH, SUPPORT},
    };

    #[test]
    fn every_exported_volume_has_its_own_exact_collider() {
        let mut world = new_world::<Telescope>();
        let place = build(&mut world);
        let mut actual: Vec<_> = world.view::<(&Spot, &Collider)>().map(|(_, pair)| pair).collect();
        for solid in layout() {
            let found = actual
                .iter()
                .position(|(spot, collider)| {
                    spot.place == place
                        && spot.at == solid.middle.wide()
                        && spot.turn == solid.turn
                        && collider.middle == Vec3::ZERO
                        && collider.size == solid.size
                        && collider.form == solid.form
                        && collider.layers == layer::SOLID
                })
                .unwrap_or_else(|| panic!("missing or oversized yard volume at {:?}", solid.middle));
            actual.swap_remove(found);
        }
        assert!(actual.is_empty(), "unexpected solid in yard");
    }

    #[test]
    fn clear_pad_doorway_and_carry_route() {
        let mut world = new_world::<Telescope>();
        let place = build(&mut world);
        let space = world.refresh::<Space>();
        let at = |p: Vec3| Spot { at: p.wide(), place, ..Spot::default() };
        let what = What::layers(layer::SOLID);
        let pad = Form::block(Vec3::new(4.6, 10., 4.6));
        assert!(space.touching(&world, pad, &at(Vec3::Y * 5.04), 0., what).is_empty());
        for (x, z, y) in [
            (0., 0., 0.035),
            (8.6, -0.7, 0.045),
            (-0.75, -9., 0.36),
            (-1., -6.2, 0.18),
            (0.52, -6.22, 0.18),
            (-2.52, -6.22, 0.18),
        ] {
            let hit = space.ray(&world, &at(Vec3::new(x, 1., z)), -Vec3::Y, what).unwrap();
            assert!((1. - hit.part - y).abs() < 1e-5);
        }
        let through = |width| {
            let door = Form::block(Vec3::new(0.2, 2.02, width));
            space.sweep(&world, door, &at(Vec3::new(4.8, 1.065, -0.7)), Vec3::X * 3.0, what)
        };
        // At sub-millimetre distances conservative sweeps can report
        // grazing contact. Project every volume, including each tilted
        // leaf, onto the axes of the full 1.90 m clear opening.
        for solid in layout() {
            let half = (solid.turn.right().abs() * solid.size.x
                + solid.turn.up().abs() * solid.size.y
                + solid.turn.forward().abs() * solid.size.z)
                * 0.5;
            let lo = solid.middle - half;
            let hi = solid.middle + half;
            if hi.x > 4.7 && lo.x < 7.9 && hi.y > 0.04501 && lo.y < 2.07999 {
                assert!(hi.z <= -1.64999 || lo.z >= 0.24999, "blocked opening at {:?}", solid.middle);
            }
        }
        for s in [-1., 1.] {
            let hit = space.ray(&world, &at(Vec3::new(6., 1., -0.7)), Vec3::Z * s, what).unwrap();
            assert!((hit.part - 0.95).abs() < 1e-5);
        }
        assert!(through(1.89).is_none());
        assert!(through(1.901).is_some());
        let carry = Form::capsule(0.86, 1.8);
        let route = at(Vec3::new(2.1, 0.96, -0.7));
        assert!(space.sweep(&world, carry, &route, Vec3::X * 7., what).is_none());
    }

    #[test]
    fn walk_from_the_path_up_both_risers_without_jumping() {
        use crate::TelescopeRules;
        use das_movement::{Wish, walk};
        use das_server::{Account, Rules};

        for x in [-2., -0.65, 0.] {
            let mut world = new_world::<Telescope>();
            let place = build(&mut world);
            let who = TelescopeRules::join(&mut world, Account::GUEST);
            world.insert(who, Spot { at: Vec3::new(x, 0.03, -4.5).wide(), place, ..Spot::default() });
            for _ in 0..100 {
                walk(&mut world, who, &Wish { ahead: 1., ..Wish::default() }, 1. / 60.);
            }
            let feet = world.get_or_default::<Spot>(who).at.narrow();
            assert!(feet.z < -7.5 && (feet.y - 0.36).abs() < 0.01, "stopped at {feet:?}");
        }
    }

    #[test]
    fn supported_parts_have_a_clear_approach_and_lift() {
        let mut world = new_world::<Telescope>();
        let place = build(&mut world);
        let space = world.refresh::<Space>();
        let at = |p: Vec3| Spot { at: p.wide(), place, ..Spot::default() };
        let what = What::layers(layer::SOLID);
        let end = Vec3::Z * RING_OFFSET;
        for (target, radius) in [
            (TUBE - end, RING_RADIUS),
            (TUBE + end, RING_RADIUS),
            (SHED_FINDER, 0.044),
            (SHED_EYEPIECE, 0.026),
        ] {
            let from = target + Vec3::Y * 0.5;
            let hit = space.ray(&world, &at(from), -Vec3::Y, what).unwrap();
            assert!((hit.part - 0.5 - radius).abs() < 0.0001, "support at {target:?}");
            let eye = Vec3::new(9.61, 1.7, target.z);
            assert!(space.ray(&world, &at(eye), target - eye, what).is_none(), "reach {target:?}");
            let grip = at(target + Vec3::Y * 0.04);
            assert!(space.sweep(&world, Form::ball(0.05), &grip, Vec3::Y * 0.32, what).is_none());
        }
        let top = space.ray(&world, &at(TUBE), -Vec3::Y, what).unwrap();
        assert!((top.part - RING_RADIUS - SUPPORT).abs() < 1e-5);
        for side in [-1., 1.] {
            let below = at(TUBE + Vec3::new(-0.35, -0.18, side * 0.21));
            let hand = Form::block(Vec3::new(0.12, 0.11, 0.16));
            assert!(space.sweep(&world, hand, &below, Vec3::X * 0.4, what).is_none());
        }
        let lid = at(SHED_FINDER + Vec3::Y * 0.2);
        assert!(space.sweep(&world, Form::ball(0.04), &lid, Vec3::X * 0.7, what).is_some());
        let switch = space.ray(&world, &at(SHED_SWITCH + Vec3::X), -Vec3::X * 2., what).unwrap();
        assert!((1. - 2. * switch.part).abs() < 1e-5);
    }

    #[test]
    fn shed_modes_and_uniform_lunar_beam_across_the_fence() {
        let mut world = new_world::<Telescope>();
        build(&mut world);
        assert_eq!(world.view::<&Lamp>().count(), 8);
        for mode in [2, 0, 1] {
            set_shed_mode(&mut world, mode);
            let mut moons = 0;
            let mut fixtures = Vec::new();
            for (_, (spot, lamp)) in world.view::<(&Spot, &Lamp)>() {
                let at = spot.at.narrow();
                fixtures.push(at);
                if at == TASK {
                    for target in [SHED_FINDER, SHED_EYEPIECE] {
                        let ray = target - at;
                        assert!(ray.length() < lamp.reach);
                        assert!(ray.direction().unwrap().dot(spot.turn.forward()) > 0.91);
                    }
                }
                if TUBES.contains(&at) {
                    assert_eq!(lamp.strength > 0., mode == 2);
                } else if STRIPS.contains(&at) {
                    assert_eq!(lamp.strength > 0., mode == 1);
                } else if lamp.reach > 12. {
                    moons += 1;
                    for x in [-13., 13.] {
                        for z in [-11., 15.] {
                            let to = Vec3::new(x, 0., z) - at;
                            assert!(to.length() < lamp.reach);
                            assert!(
                                to.direction().unwrap().dot(spot.turn.forward())
                                    > cos(lamp.cone.to_radians()) + 0.12
                            );
                        }
                    }
                } else {
                    assert!(at == PORCH || FESTOONS.contains(&at), "unexpected local lamp at {at:?}");
                    assert!(lamp.strength > 0.);
                    assert!(at.x.abs().max(at.z.abs()) > 2.35);
                    assert!(spot.turn.forward().y < -0.99);
                }
            }
            assert_eq!(moons, 1);
            for p in TUBES.into_iter().chain(STRIPS).chain(FESTOONS).chain([PORCH]) {
                assert!(fixtures.contains(&p));
            }
        }
    }
}
