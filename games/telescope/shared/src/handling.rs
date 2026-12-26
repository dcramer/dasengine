//! Approach using ordinary walker sweeps. The server starts a clip only once the feet and gaze agree.
use crate::{BEARING, Rig, TUBE, sky::DEG};
use das_entity::{Entity, World};
use das_math::{Quat, Vec3, atan2, sin_cos};
use das_movement::{Legs, Walker, Wish};
use das_physics::{Collider, Form, Placed, SKIN, Space, What, form, gap, layer};
use das_place::Spot;

pub const FREE: u32 = 0;
pub const APPROACH: u32 = 1;
pub const LIFT: u32 = 2;
pub const CARRY: u32 = 3;
pub const OFFER: u32 = 4;
pub const FIT: u32 = 5;

// Bounds of the complete turn at carry height. Feet still use the normal capsule.
pub const CARRY_BOUNDS: [(f32, f32, f32); 3] = [(0.91, 0.79, 1.76), (0.65, 1.05, 1.78), (0.53, 1.05, 1.78)];

#[derive(Clone, Copy)]
pub struct Timing {
    pub reach: u32,
    pub take: u32,
    pub seat: u32,
    pub put: u32,
}

impl Rig {
    pub fn timing(self) -> Timing {
        crate::timing::TIMING[self.fitted as usize]
    }

    pub fn busy(self) -> bool {
        !matches!(self.phase, FREE | CARRY)
    }
    pub fn in_hand(self) -> bool {
        self.phase >= CARRY || (self.phase == LIFT && self.frame >= self.timing().reach)
    }
    pub fn duration(self) -> u32 {
        let timing = self.timing();
        if self.phase == FIT { timing.put } else { timing.reach + timing.take }
    }
    /// Where to stand for contact. Step back from the bench as the tube comes up.
    pub fn stance(self, feet: Vec3) -> (Vec3, Vec3, f32) {
        self.route(feet, None)
    }

    fn route(self, feet: Vec3, obstruction: Option<Vec3>) -> (Vec3, Vec3, f32) {
        if self.phase >= OFFER {
            let parts = self.assembled();
            // Rotate the authored 213° marks by the change in tube yaw only.
            // This keeps the clip coordinates exact at the original bearing,
            // and the feet level even when the tube points straight up.
            let yaw = Quat::around(Vec3::Y, 213. * DEG - self.az);
            let work = match self.fitted {
                0 => parts[0].turn.right() * -0.86,
                1 => yaw.turn(Vec3::new(0.69, 0., 0.49)),
                _ => yaw.turn(Vec3::new(-0.91, 0., -0.24)),
            };
            let radial = (feet - BEARING).along_plane(Vec3::Y);
            // Signed shortest arc in XZ, including across the atan2 cut.
            let arc = |to: Vec3| atan2(to.cross(radial).y, radial.dot(to));
            let gap = arc(work);
            let next = if gap.abs() > 0.52 {
                // Take the longer arc only if the short one crosses the case.
                let blocked = obstruction.is_some_and(|at| {
                    let to_case = arc(at - BEARING);
                    to_case.signum() == gap.signum() && to_case.abs() < gap.abs()
                });
                let angle = atan2(radial.z, radial.x);
                let step = if blocked { -0.48 } else { 0.48 };
                let (z, x) = sin_cos(angle + gap.signum() * step);
                Vec3::new(x, 0., z) * 1.10
            } else {
                work
            };
            let goal = BEARING + next;
            let socket = parts[self.fitted as usize].at;
            let facing = (socket - feet).along_plane(Vec3::Y).direction_or(-Vec3::X);
            (goal, facing, if self.fitted == 0 { -0.53 } else { -0.67 })
        } else if self.fitted == 0 {
            let stepping_back =
                self.phase == LIFT && self.frame >= self.timing().reach + self.timing().take / 4;
            let x = if stepping_back { 9.07 } else { 9.61 };
            (Vec3::new(x, 0.0, TUBE.z), Vec3::X, -0.41)
        } else {
            // Stand in front of the open hard case on the shed workbench while
            // staying clear of the north-wall crate (max z = -2.2415).
            let goal = Vec3::new(9.56, 0.0, self.next().z.max(-1.85));
            (goal, (self.next() - goal).along_plane(Vec3::Y).direction_or(Vec3::X), -0.48)
        }
    }

    pub fn approach(self, world: &World) -> (Wish, bool) {
        let body = world.get_or_default::<Spot>(self.carrier);
        let feet = body.at.narrow();
        let (goal, facing, pitch) = self.stance(feet);
        let walk = world.get_or_default::<Legs>(self.carrier).walk;
        let gap = (goal - feet).along_plane(Vec3::Y);
        let local = body.turn.inverse().turn(facing);
        let left = atan2(-local.x, -local.z);
        let up = pitch - world.get_or_default::<Walker>(self.carrier).pitch;
        let delta = body.turn.inverse().turn((gap * 12.0).shortened_to(1.65)) / walk;
        let aligned = gap.length() < 0.015 && left.abs() < 0.015 && up.abs() < 0.015;
        (
            Wish {
                right: delta.x,
                ahead: -delta.z,
                look_left: left.clamp(-0.065, 0.065),
                look_up: up.clamp(-0.04, 0.04),
                ..Wish::default()
            },
            aligned,
        )
    }

    /// The whole volume swept by a turn, including the focuser and end rings.
    /// Sweep only at carrying height so that the feet can step over the sill.
    pub fn protect(self, world: &mut World, player: Entity, before: Spot, seconds: f32) {
        let mut after = world.get_or_default::<Spot>(player);
        let (radius, low, high) = CARRY_BOUNDS[self.fitted as usize];
        let envelope = Form::of(&Collider {
            form: form::CYLINDER,
            size: Vec3::new(2. * radius, high - low, 2. * radius),
            ..Collider::default()
        });
        // Include the change in floor height across the sill. Reject any
        // correction that would take the player through a different obstacle.
        let offset = (Vec3::Y * ((low + high) * 0.5)).wide();
        let start = Spot { at: before.at + offset, ..before };
        let space = world.derived::<Space>();
        // Other walkers only see the carrier's capsule. Use the same distance
        // here so entering the tube's turning radius cannot shove the carrier.
        let solids = What::layers(layer::SOLID);
        let body = What::layers(layer::SOLID | layer::BODY).but(player);
        let mut velocity = (after.at - before.at).narrow() / seconds;
        let intended = velocity;
        // Guide the ends through the jambs when walking straight through.
        // A sideways input always wins.
        let dz = TUBE.z - before.at.z as f32;
        let dx = 6.0 - before.at.x as f32;
        if self.fitted == 0
            && dx.abs() < 2.25
            && dz.abs() < 0.40
            && velocity.x.abs() > 0.6
            && velocity.z.abs() < 0.45
            && (dx * velocity.x > 0. || dx.abs() < 1.1)
        {
            velocity.z = (dz * 8.).clamp(-1., 1.);
        }
        let near = space.near(world, &start, envelope.reach() + velocity.length() * seconds + SKIN, solids);
        let slid = near.slide(envelope, Quat::NONE, start.at, velocity, seconds);
        velocity = slid.velocity;
        after.at.x = slid.at.x;
        after.at.z = slid.at.z;

        // Only the walker can change height. If slide escaped over a lip or under
        // a shelf, measure sideways clearance from the cylinder axis at the real
        // height. Push out along that normal, keeping the tangential velocity.
        if (slid.at.y - after.at.y - offset.y).abs() > 1e-6 {
            let axis = Form::capsule(0.0001, high - low);
            for (_, thing) in near.things() {
                let at = (after.at + offset - near.origin()).narrow();
                let carried = Placed { at, form: envelope, turn: Quat::NONE };
                if gap(&carried, thing).distance > 0. {
                    continue;
                }
                let side = gap(&Placed { form: axis, ..carried }, thing);
                if let Some(normal) = side.normal.along_plane(Vec3::Y).direction() {
                    after.at += (normal * (radius + SKIN - side.distance)).wide();
                    velocity -= normal * velocity.dot(normal).min(0.);
                }
            }
        }
        let middle = Spot { at: after.at + offset, ..after };
        let torso = Spot { at: after.at + (Vec3::Y * 0.9).wide(), ..after };
        if !space.touching(world, envelope, &middle, 0., solids).is_empty()
            || !space.touching(world, Form::capsule(0.35, 1.8), &torso, 0., body).is_empty()
        {
            after.at = before.at;
            velocity = Vec3::ZERO;
        }
        world.insert(player, after);
        if velocity != intended
            && let Some(mut walker) = world.get_mut::<Walker>(player)
        {
            walker.velocity.x = velocity.x;
            walker.velocity.z = velocity.z;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{EYEPIECE, FINDER, Telescope};
    use das_game::new_world;
    use das_place::Place;

    #[test]
    fn working_marks_turn_with_the_tube_from_every_approach() {
        for az in [0., 90., 213., 315.] {
            let original = Rig::default().assembled()[0].turn.right();
            for (fitted, mark) in [
                (0, -Rig::default().assembled()[0].turn.right() * 0.86),
                (1, Vec3::new(0.69, 0., 0.49)),
                (2, Vec3::new(-0.91, 0., -0.24)),
            ] {
                let rig = Rig { az: az * DEG, fitted, phase: OFFER, ..Rig::default() };
                let right = rig.assembled()[0].turn.right();
                let work =
                    right * mark.dot(original) + Vec3::Y.cross(right) * mark.dot(Vec3::Y.cross(original));
                if az == 213. {
                    assert_eq!(rig.stance(BEARING + mark).0, BEARING + mark);
                }
                for degree in 0..360 {
                    let (z, x) = sin_cos(degree as f32 * DEG);
                    let mut radial = Vec3::new(x, 0., z) * 1.4;
                    let error = |r: Vec3| atan2(work.cross(r).y.abs(), work.dot(r));
                    // Even from directly opposite, six 0.48 rad steps and a final reach suffice.
                    for _ in 0..7 {
                        let next = rig.stance(BEARING + radial).0 - BEARING;
                        if next.distance(work) < 1e-6 {
                            assert!(error(radial) <= 0.521);
                            break;
                        }
                        assert!((next.length() - 1.10).abs() < 1e-6);
                        assert!(
                            (error(radial) - error(next) - 0.48).abs() < 1e-5,
                            "az {az}, fitted {fitted}, approach {degree}"
                        );
                        radial = next;
                    }
                    assert!(rig.stance(BEARING + radial).0.distance(BEARING + work) < 1e-6);

                    // With the case in the way the route can be longer, but
                    // it must reach the same mark within one revolution.
                    let case = (FINDER + EYEPIECE) * 0.5;
                    let mut at = BEARING + Vec3::new(x, 0., z) * 1.4;
                    for _ in 0..14 {
                        at = rig.route(at, Some(case)).0;
                    }
                    assert!(at.distance(BEARING + work) < 1e-6);
                }
            }
        }
    }

    #[test]
    fn keep_the_legs_clear_below_the_carry_band() {
        for layers in [layer::SOLID, layer::BODY] {
            let mut world = new_world::<Telescope>();
            let place = world.spawn((Spot::default(), Place::default()));
            let before = Spot { place, ..Spot::default() };
            let after = Spot { at: (Vec3::X * 0.03).wide(), ..before };
            let player = world.spawn((after, Walker::default()));
            // The capsule would overlap by half a millimetre. The carry cylinder misses.
            let obstacle = Spot { at: Vec3::new(0.4795, 0.35, 0.).wide(), ..before };
            world.spawn((
                obstacle,
                Collider { layers, size: Vec3::new(0.2, 0.2, 0.2), ..Collider::default() },
            ));
            let rig = Rig { phase: CARRY, carrier: player, ..Rig::default() };
            rig.protect(&mut world, player, before, 1. / 60.);
            let feet = world.get_or_default::<Spot>(player);
            let torso = Spot { at: feet.at + (Vec3::Y * 0.9).wide(), ..feet };
            let space = world.derived::<Space>();
            assert!(
                space.touching(&world, Form::capsule(0.35, 1.8), &torso, 0., What::layers(layers)).is_empty()
            );
        }
    }

    #[test]
    fn a_nearby_player_neither_shoves_the_carrier_nor_stops_a_step_away() {
        let mut world = new_world::<Telescope>();
        let place = world.spawn((Spot::default(), Place::default()));
        let feet = Spot { place, ..Spot::default() };
        let body = Collider {
            size: Vec3::new(0.7, 1.8, 0.7),
            middle: Vec3::Y * 0.9,
            form: form::CAPSULE,
            layers: layer::BODY,
        };
        let player = world.spawn((feet, Walker::default(), body));
        world.spawn((Spot { at: (Vec3::X * 0.85).wide(), ..feet }, body));
        let rig = Rig { phase: CARRY, carrier: player, ..Rig::default() };
        rig.protect(&mut world, player, feet, 1. / 60.);
        assert_eq!(world.get_or_default::<Spot>(player).at, feet.at);

        // A wall leaves 9 cm behind the tube, enough for a normal step away.
        world.spawn((Spot { at: Vec3::new(-1.5, 1., 0.).wide(), ..feet }, Collider::default()));
        world.refresh::<Space>();
        let step = Vec3::X * -0.03;
        let velocity = step * 60.;
        world.get_mut::<Walker>(player).unwrap().velocity = velocity;
        world.insert(player, Spot { at: feet.at + step.wide(), ..feet });
        rig.protect(&mut world, player, feet, 1. / 60.);
        assert!(world.get_or_default::<Spot>(player).at.distance(feet.at + step.wide()) < 1e-6);
        assert_eq!(world.get_or_default::<Walker>(player).velocity, velocity);
    }

    #[test]
    fn skim_the_edges_of_the_carry_band_without_losing_sideways_motion() {
        for height in [0.291, 2.259] {
            let mut world = new_world::<Telescope>();
            let place = world.spawn((Spot::default(), Place::default()));
            let feet = Spot { place, ..Spot::default() };
            let player = world.spawn((feet, Walker::default()));
            // The top or bottom catches just one millimetre of the tube's turn.
            let obstacle = Spot { at: Vec3::new(1.5, height, 0.).wide(), ..feet };
            world.spawn((obstacle, Collider { size: Vec3::new(1., 1., 4.), ..Collider::default() }));
            let rig = Rig { phase: CARRY, carrier: player, ..Rig::default() };
            for tick in 0..40 {
                // Start one tick already 5 mm inside the rim. A vertical
                // push-out alone would leave the hands stuck there.
                if tick == 20 {
                    world.get_mut::<Spot>(player).unwrap().at.x = 0.095;
                }
                let before = world.get_or_default::<Spot>(player);
                let step = Vec3::new(0.02, 0., 0.02);
                world.insert(player, Spot { at: before.at + step.wide(), ..before });
                rig.protect(&mut world, player, before, 1. / 60.);
                let at = world.get_or_default::<Spot>(player).at;
                assert!(at.x < 0.09 && at.y == 0. && at.z - before.at.z > 0.019, "{at:?}");
            }
            assert!(world.get_or_default::<Spot>(player).at.x > 0.08);
        }
    }
}
