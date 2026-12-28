//! Architectural collision, hinged leaves and lighting for the shared yard.
use das_entity::{Entity, World};
use das_game::{Lamp, Surroundings};
use das_math::{Quat, Vec3};
use das_physics::Collider;
use das_place::{Place, Spot};
use telescope_shared::{
    house_state::DoorLeaf,
    sky::{BODIES, observation, to_world},
    yard::{
        FESTOONS, INITIAL_DOORS, PORCH, SHED_EYEPIECE, SHED_EYEPIECE_9, TASK, door_solid, house_prop_solids,
        layout,
    },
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
                7.0
            } else {
                1.65
            };
        }
    });
}

const FIRE: Vec3 = Vec3::new(-5.24, 0.34, -0.91);

struct Zone {
    bulbs: &'static [Vec3],
    color: Vec3,
    strength: f32,
    reach: f32,
    cone: f32,
}

// Order follows shared::yard::SWITCHES. Pair the two sources in each room
// so the lamp shades and their pools of light always switch together.
const ZONES: [Zone; 7] = [
    Zone { bulbs: &[PORCH], color: Vec3::new(1., 0.63, 0.36), strength: 5.9, reach: 8., cone: 113. },
    Zone { bulbs: &FESTOONS, color: Vec3::new(1., 0.55, 0.28), strength: 4.7, reach: 11., cone: 105. },
    Zone {
        bulbs: &[Vec3::new(-7.25, 1.98, -13.35), Vec3::new(0.15, 1.5, -13.66)],
        color: Vec3::new(1., 0.786, 0.553),
        strength: 5.6,
        reach: 6.,
        cone: 360.,
    },
    Zone {
        bulbs: &[Vec3::new(3.25, 2.24, -12.5), Vec3::new(4.15, 2.24, -12.5)],
        color: Vec3::new(1., 0.879, 0.729),
        strength: 5.4,
        reach: 5.,
        cone: 96.,
    },
    Zone {
        bulbs: &[Vec3::new(3.4, 2.84, -15.9), Vec3::new(2.889, 1.789, -17.33)],
        color: Vec3::new(1., 0.84, 0.653),
        strength: 3.4,
        reach: 5.,
        cone: 115.,
    },
    Zone {
        bulbs: &[Vec3::new(-7.55, 1.4, -14.9), Vec3::new(-7.55, 1.4, -17.1)],
        color: Vec3::new(1., 0.744, 0.516),
        strength: 3.8,
        reach: 5.,
        cone: 360.,
    },
    Zone {
        bulbs: &[Vec3::new(-1.95, 2.28, -15.85), Vec3::new(-1.95, 2.28, -15.35)],
        color: Vec3::new(1., 0.941, 0.866),
        strength: 2.5,
        reach: 3.8,
        cone: 360.,
    },
];

pub fn set_lights(world: &mut World, mask: u32) {
    world.each::<(&mut Lamp, &Spot)>(|_, (mut lamp, spot)| {
        for (i, zone) in ZONES.iter().enumerate() {
            if zone.bulbs.contains(&spot.at.narrow()) {
                lamp.strength = if mask & (1 << i) != 0 { zone.strength } else { 0. };
                break;
            }
        }
    });
}

pub fn build(world: &mut World) -> Entity {
    let place = architecture(world);
    doors(world, place, INITIAL_DOORS);
    place
}

fn doors(world: &mut World, place: Entity, open: [f32; 7]) -> [Entity; 7] {
    std::array::from_fn(|i| {
        let solid = door_solid(i, open[i]);
        let spot = Spot { turn: solid.turn, at: solid.middle.wide(), place };
        world.spawn((
            spot,
            Collider { size: solid.size, form: solid.form, ..Collider::default() },
            DoorLeaf { index: i as u32 },
        ))
    })
}

/// Update all 7 dynamic door collider entities from current door open fractions (`0.0..=1.0`).
pub fn update_doors(world: &mut World, open: [f32; 7]) {
    let mut leaves: Vec<(Entity, usize, Entity)> = world
        .view::<(&DoorLeaf, &Spot)>()
        .map(|(e, (leaf, spot))| (e, leaf.index as usize, spot.place))
        .collect();
    leaves.sort_unstable_by_key(|(_, index, _)| *index);
    for (entity, index, place) in leaves {
        if let Some(&fraction) = open.get(index) {
            let solid = door_solid(index, fraction);
            let spot = Spot { turn: solid.turn, at: solid.middle.wide(), place };
            let collider = Collider { size: solid.size, form: solid.form, ..Collider::default() };
            if world.get::<Spot>(entity).copied() != Some(spot) {
                world.insert(entity, spot);
            }
            if world.get::<Collider>(entity).copied() != Some(collider) {
                world.insert(entity, collider);
            }
        }
    }
}

fn architecture(world: &mut World) -> Entity {
    let night = observation();
    let moon = to_world(BODIES[0].0);
    let light = Surroundings {
        above: Vec3::new(0.067, 0.115, 0.215),
        horizon: Vec3::new(0.24, 0.28, 0.41),
        ground: Vec3::new(0.125, 0.155, 0.21),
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
    for solid in layout().into_iter().chain(house_prop_solids()) {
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
    let eyepieces = (SHED_EYEPIECE + SHED_EYEPIECE_9) * 0.5;
    // A slightly warmer core picks out the chrome rings against the dark
    // foam. Keep the broad strip and the rest of the shed deep red.
    lamp(TASK, eyepieces - TASK, 56., Vec3::new(1., 0.065, 0.032), 0., 4.);
    lamp(STRIPS[1], Vec3::new(0., -1.55, 1.8), 94., red, 0., 6.);

    for zone in &ZONES {
        for &bulb in zone.bulbs {
            lamp(bulb, -Vec3::Y, zone.cone, zone.color, 0., zone.reach);
        }
    }
    lamp(FIRE, -Vec3::Y, 160., Vec3::new(1., 0.19, 0.043), 0.33, 2.1);

    // Put the whole playable volume inside the constant part of beam().
    // The distance stays within network relevance, even at the far fence.
    // Scale power with distance squared. Diffuse fill comes from the sky.
    // Lift shadow detail on the unlit southern lawn without changing the sky.
    let distance = 100.;
    lamp(moon * distance, -moon, 55., light.sun_color, 16.5 * distance * distance * night.moonlight, 380.);
    set_lights(world, 0x7f);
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
        for solid in layout()
            .into_iter()
            .chain(house_prop_solids())
            .chain(INITIAL_DOORS.into_iter().enumerate().map(|(i, open)| door_solid(i, open)))
        {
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
        for solid in layout()
            .into_iter()
            .chain(house_prop_solids())
            .chain(INITIAL_DOORS.into_iter().enumerate().map(|(i, open)| door_solid(i, open)))
        {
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
    fn walk_through_every_interior_door() {
        use crate::TelescopeRules;
        use das_movement::{Wish, walk};
        use das_server::{Account, Rules};

        for x in [-3.2, -0.7, 2.] {
            let mut world = new_world::<Telescope>();
            let place = build(&mut world);
            let who = TelescopeRules::join(&mut world, Account::GUEST);
            world.insert(who, Spot { at: Vec3::new(x, 0.36, -12.).wide(), place, ..Spot::default() });
            for _ in 0..82 {
                walk(&mut world, who, &Wish { ahead: 1., ..Wish::default() }, 1. / 60.);
            }
            let feet = world.get_or_default::<Spot>(who).at.narrow();
            assert!(feet.z < -15.25 && (feet.y - 0.36).abs() < 0.01, "stopped at {feet:?}");
        }
    }

    #[test]
    fn every_switch_plate_is_reachable_from_its_room() {
        use telescope_shared::yard::SWITCHES;
        let mut world = new_world::<Telescope>();
        let place = build(&mut world);
        let space = world.refresh::<Space>();
        for switch in SWITCHES {
            let start = Spot { at: (switch.pos + switch.normal * 0.5).wide(), place, ..Spot::default() };
            let hit = space.ray(&world, &start, -switch.normal, What::layers(layer::SOLID)).unwrap();
            assert!((0.48..0.5).contains(&hit.part), "{} switch obstructed", switch.name);
        }
    }

    #[test]
    fn independent_light_zones() {
        let mut world = new_world::<Telescope>();
        build(&mut world);
        for bit in 0..7 {
            set_lights(&mut world, 1 << bit);
            for (i, zone) in ZONES.iter().enumerate() {
                for p in zone.bulbs {
                    let (_, (_, lamp)) =
                        world.view::<(&Spot, &Lamp)>().find(|(_, (spot, _))| spot.at == p.wide()).unwrap();
                    assert_eq!(lamp.strength, if bit == i { zone.strength } else { 0. });
                }
            }
        }
    }

    #[test]
    fn walk_from_living_room_across_deck_and_stones_into_shed() {
        use crate::TelescopeRules;
        use das_movement::{Wish, walk};
        use das_server::{Account, Rules};
        use telescope_shared::yard::SHED_BASE;

        let mut world = new_world::<Telescope>();
        let place = architecture(&mut world);
        let leaves = doors(&mut world, place, INITIAL_DOORS);
        let space = world.refresh::<Space>();
        let at = |p: Vec3| Spot { at: p.wide(), place, ..Spot::default() };
        let what = What::layers(layer::SOLID);
        let start = at(Vec3::new(-1.2, 1.4, -11.));
        assert!(space.ray(&world, &start, Vec3::Z * 2., what).is_some());
        assert!(
            space
                .touching(
                    &world,
                    Form::block(Vec3::new(0.75, 1., 0.75)),
                    &at(SHED_BASE + Vec3::Y * 0.51),
                    0.,
                    what
                )
                .is_empty()
        );
        for i in [2, 3] {
            let leaf = door_solid(i, 1.);
            world.insert(leaves[i], Spot { turn: leaf.turn, ..at(leaf.middle) });
        }
        let who = TelescopeRules::join(&mut world, Account::GUEST);
        world.refresh::<Space>();
        world.insert(who, at(Vec3::new(-1.8, 0.36, -12.)));
        for (x, z, y) in [
            (-1., -10.9, 0.36),
            (-1., -9., 0.36),
            (-1., -6.65, 0.36),
            (-0.64, -5.5, 0.02),
            (0., -2.74, 0.02),
            (0., -0.7, 0.035),
            (3.37, -0.7, 0.02),
            (5.59, -0.7, 0.02),
            (8., -0.7, 0.045),
        ] {
            for _ in 0..120 {
                let feet = world.get_or_default::<Spot>(who).at.narrow();
                let delta = Vec3::new(x - feet.x, 0., z - feet.z);
                if delta.length() < 0.07 {
                    break;
                }
                let dir = delta.direction().unwrap();
                walk(&mut world, who, &Wish { right: dir.x, ahead: -dir.z, ..Wish::default() }, 1. / 60.);
            }
            let feet = world.get_or_default::<Spot>(who).at.narrow();
            assert!(feet.distance(Vec3::new(x, y, z)) < 0.09, "stopped at {feet:?} heading for {x}, {z}");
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
    fn modular_bays_support_the_kit_and_leave_room_to_lift_it() {
        use telescope_shared::items::{
            PART_BAHTINOV, PART_BARLOW_2X, PART_CW5, PART_CW5_2, PART_CW15, PART_CW25, PART_DOB_BASE,
            PART_EQ_HEAD, PART_EYEPIECE_9, PART_HARMONIC_HEAD, PART_LARKSPUR_80, PART_TRIPOD, spec,
        };

        let mut world = new_world::<Telescope>();
        let place = build(&mut world);
        let space = world.refresh::<Space>();
        let at = |p: Vec3| Spot { at: p.wide(), place, ..Spot::default() };
        let what = What::layers(layer::SOLID);
        // Heights from the home origin to the actual contact surface.
        for (kind, drop) in [
            (PART_DOB_BASE, 0.),
            (PART_TRIPOD, 0.),
            (PART_EQ_HEAD, 0.0997139),
            (PART_CW5, 0.024),
            (PART_CW5_2, 0.024),
            (PART_CW25, 0.017),
            (PART_CW15, 0.014),
            (PART_HARMONIC_HEAD, 0.000038),
            (PART_LARKSPUR_80, 0.083),
            (PART_BAHTINOV, 0.013),
            (PART_BARLOW_2X, 0.026),
            (PART_EYEPIECE_9, 0.0265072),
        ] {
            let part = spec(kind);
            let home = part.home_at;
            // The shaft tip is 36 cm north of the EQ head's flange.
            let foot = if kind == PART_EQ_HEAD { home - Vec3::Z * 0.36 } else { home };
            let origin = at(foot + Vec3::Y * 0.32);
            let hit = space.ray(&world, &origin, -Vec3::Y, what).unwrap();
            assert!((hit.part - 0.32 - drop).abs() < 1e-5, "support under {}", part.name);
            // The mask and Barlow colliders extend below the visible
            // clips and barrel. Clear the support by at least 1 mm.
            let mut centre = home + part.home_turn.turn(part.middle);
            centre.y = centre.y.max(home.y - drop + part.size.y * 0.5 + 0.001);
            let mut start = at(centre);
            start.turn = part.home_turn;
            let shape = Form::of(&Collider { size: part.size, form: part.form, ..Collider::default() });
            assert!(space.sweep(&world, shape, &start, Vec3::Y * 0.32, what).is_none(), "lift {}", part.name);
        }
        let shaft = at(spec(PART_EQ_HEAD).home_at - Vec3::Z * 0.244);
        let clearance = Form::block(Vec3::new(0.04, 0.198, 0.26));
        assert!(space.sweep(&world, clearance, &shaft, Vec3::Y * 0.32, what).is_none());
    }

    #[test]
    fn shed_modes_and_uniform_lunar_beam_across_the_fence() {
        let mut world = new_world::<Telescope>();
        build(&mut world);
        assert_eq!(world.view::<&Lamp>().count(), 19);
        for mode in [2, 0, 1] {
            set_shed_mode(&mut world, mode);
            let mut moons = 0;
            let mut fixtures = Vec::new();
            for (_, (spot, lamp)) in world.view::<(&Spot, &Lamp)>() {
                let at = spot.at.narrow();
                fixtures.push(at);
                if at == TASK {
                    for target in [SHED_FINDER, SHED_EYEPIECE, SHED_EYEPIECE_9] {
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
                } else if at == FIRE {
                    assert_eq!(lamp.strength, 0.33);
                } else if let Some(room) = ZONES[2..].iter().find(|zone| zone.bulbs.contains(&at)) {
                    assert_eq!(lamp.color, room.color);
                    assert_eq!(lamp.strength, room.strength);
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
