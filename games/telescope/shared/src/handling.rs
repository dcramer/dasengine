//! Approach using ordinary walker sweeps. The server starts a clip only once the feet and gaze agree.
use crate::{BEARING, Rig, TUBE};
use das_entity::{Entity, World};
use das_math::{Quat, Vec3, atan2};
use das_movement::{Legs, Walker, Wish};
use das_physics::{Collider, Form, Space, What, form, layer};
use das_place::Spot;

pub const FREE: u32 = 0;
pub const APPROACH: u32 = 1;
pub const LIFT: u32 = 2;
pub const CARRY: u32 = 3;
pub const OFFER: u32 = 4;
pub const FIT: u32 = 5;

impl Rig {
    pub fn busy(self) -> bool {
        !matches!(self.phase, FREE | CARRY)
    }
    pub fn in_hand(self) -> bool {
        self.phase >= CARRY || (self.phase == LIFT && self.frame >= self.duration())
    }
    pub fn duration(self) -> u32 {
        if self.fitted == 0 { 30 } else { 18 }
    }
    /// Where to stand for contact. Step back from the bench as the tube comes up.
    pub fn stance(self, feet: Vec3) -> (Vec3, Vec3, f32) {
        if self.phase >= OFFER {
            let radial = (feet - BEARING).along_plane(Vec3::Y).direction_or(Vec3::X);
            let distance = if self.fitted == 0 { 1.23 } else { 1.0 };
            (BEARING + radial * distance, -radial, -0.59)
        } else if self.fitted == 0 {
            let x = if self.in_hand() { 9.07 } else { 9.61 };
            (Vec3::new(x, 0.0, TUBE.z), Vec3::X, -0.41)
        } else {
            let goal = Vec3::new(0.91, 0.0, -1.08);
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
        let diameter = if self.fitted == 0 { 1.82 } else { 1.30 };
        let envelope = Form::of(&Collider {
            form: form::CYLINDER,
            size: Vec3::new(diameter, 1.18, diameter),
            ..Collider::default()
        });
        let start = Spot { at: before.at + (Vec3::Y * 1.25).wide(), ..before };
        let space = world.derived::<Space>();
        let near = space.near(world, &start, 1.3, What::layers(layer::SOLID));
        let velocity = (after.at - before.at).narrow().along_plane(Vec3::Y) / seconds;
        let slid = near.slide(envelope, Quat::NONE, start.at, velocity, seconds);
        if !slid.bumps.is_empty() {
            after.at.x = slid.at.x;
            after.at.z = slid.at.z;
            world.insert(player, after);
            if let Some(mut walker) = world.get_mut::<Walker>(player) {
                walker.velocity.x = slid.velocity.x;
                walker.velocity.z = slid.velocity.z;
            }
        }
    }
}
