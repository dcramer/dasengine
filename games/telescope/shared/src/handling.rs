//! Approach using ordinary walker sweeps. The server starts a clip only once the feet and gaze agree.
use crate::{BEARING, Rig, TUBE};
use das_entity::{Entity, World};
use das_math::{Quat, Vec3, atan2, sin_cos};
use das_movement::{Legs, Walker, Wish};
use das_physics::{Collider, Form, Space, What, form, layer};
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
        if self.phase >= OFFER {
            // Walk around the open side of the pad. The focuser points out on
            // the far side of the tube. Never pass a hand through it to get there.
            let radial = (feet - BEARING).along_plane(Vec3::Y);
            let mut angle = atan2(radial.z, radial.x);
            if angle < -std::f32::consts::FRAC_PI_2 {
                angle += std::f32::consts::TAU;
            }
            let work = match self.fitted {
                0 => -self.assembled()[0].turn.right(),
                1 => Vec3::new(0.69, 0.0, 0.49),
                _ => Vec3::new(-0.91, 0.0, -0.24),
            };
            let mut target = atan2(work.z, work.x);
            if target < 0.0 {
                target += std::f32::consts::TAU;
            }
            let gap = target - angle;
            let next = if gap.abs() > 0.52 {
                let (z, x) = sin_cos(angle + gap.signum() * 0.48);
                Vec3::new(x, 0., z) * 1.10
            } else {
                work * if self.fitted == 0 { 0.86 } else { 1.0 }
            };
            let goal = BEARING + next;
            let socket = self.assembled()[self.fitted as usize].at;
            let facing = (socket - feet).along_plane(Vec3::Y).direction_or(-Vec3::X);
            (goal, facing, if self.fitted == 0 { -0.53 } else { -0.67 })
        } else if self.fitted == 0 {
            let stepping_back =
                self.phase == LIFT && self.frame >= self.timing().reach + self.timing().take / 4;
            let x = if stepping_back { 9.07 } else { 9.61 };
            (Vec3::new(x, 0.0, TUBE.z), Vec3::X, -0.41)
        } else {
            let goal = Vec3::new(if self.fitted == 1 { 0.82 } else { 1.0 }, 0.0, -1.10);
            (goal, (self.next() - goal).along_plane(Vec3::Y).direction_or(-Vec3::Z), -0.51)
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
        let what = What::layers(layer::SOLID);
        let near = space.near(world, &start, 1.4, what);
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
        let mut slid = near.slide(envelope, Quat::NONE, start.at, velocity, seconds);
        if !slid.bumps.is_empty() || velocity.z != intended.z {
            after.at.x = slid.at.x;
            after.at.z = slid.at.z;
            let middle = Spot { at: after.at + offset, ..after };
            let torso = Spot { at: after.at + (Vec3::Y * 0.9).wide(), ..after };
            let body = What::layers(layer::SOLID | layer::BODY).but(player);
            if !space.touching(world, envelope, &middle, 0., what).is_empty()
                || !space.touching(world, Form::capsule(0.35, 1.8), &torso, -0.001, body).is_empty()
            {
                after.at = before.at;
                slid.velocity = Vec3::ZERO;
            }
            world.insert(player, after);
            if let Some(mut walker) = world.get_mut::<Walker>(player) {
                walker.velocity.x = slid.velocity.x;
                walker.velocity.z = slid.velocity.z;
            }
        }
    }
}
