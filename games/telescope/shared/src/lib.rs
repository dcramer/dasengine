//! The backyard has one shared instrument. Only movement and a player's own pointing are predicted.

#[allow(clippy::excessive_precision)]
mod epoch;
pub mod gear;
pub mod handling;
pub mod sky;
mod timing;
pub mod yard;

use das_entity::{Entity, World, component};
use das_game::Game;
use das_math::{Quat, Vec3, cos};
use das_movement::{Legs, Walker, Wish, eyes, walk};
use das_physics::{Form, Space, What, layer};
use das_place::Spot;
use sky::{DEG, Optic, pointing};
use std::f32::consts::TAU;

pub const BEARING: Vec3 = Vec3::new(0.0, 0.740, -0.7);
/// Centre of the barrel resting on its two end rings.
pub const TUBE: Vec3 = Vec3::new(10.43, 1.098, -0.7);
pub const FINDER: Vec3 = yard::SHED_FINDER;
pub const EYEPIECE: Vec3 = yard::SHED_EYEPIECE;

component! {
    pub struct Input {
        right: f32 = 0.0,
        ahead: f32 = 0.0,
        look_left: f32 = 0.0,
        look_up: f32 = 0.0,
        buttons: u32 = 0,
    }

    /// The current observer, or the player walking with the next part.
    pub struct Rig: nearby {
        carrier: Entity = Entity::NONE,
        observer: Entity = Entity::NONE,
        fitted: u32 = 0,
        az: f32 = 213.0 * DEG,
        alt: f32 = 17.0 * DEG,
        phase: u32 = 0,
        frame: u32 = 0,
        spare: u32 = 0,
    }

    /// Replicated night clock, shed lighting state, and dark adaptation.
    pub struct SkyClock: nearby {
        elapsed: f32 = 0.0,
        shed_mode: u32 = 2,
        adapt: f32 = 0.45,
    }

    pub struct Aim: nearby predicted {
        az: f32 = 0.0,
        alt: f32 = 0.0,
        view: u32 = 0,
        pressed: u32 = 0,
        held: u32 = 0,
    }
}

pub const USE: u32 = 1;
pub const LEAVE: u32 = 2;
pub const WIDE: u32 = 4;
pub const FINE: u32 = 8;

impl Aim {
    pub fn optic(self) -> Optic {
        match self.view {
            1 => Optic::Finder,
            2 => Optic::Plossl,
            _ => Optic::Eye,
        }
    }

    pub fn tube(self) -> Quat {
        pointing(self.az, self.alt)
    }

    /// Move the centre towards the indicated part of the image. Both magnifying optics invert.
    pub fn nudge(&mut self, right: f32, up: f32) {
        let optic = self.optic();
        let sign = if optic == Optic::Eye { 1.0 } else { -1.0 };
        let gain = sign / optic.power();
        self.az = (self.az + right * gain / cos(self.alt).max(0.1)).rem_euclid(TAU);
        self.alt = (self.alt + up * gain).clamp(-4.0 * DEG, 90.0 * DEG);
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Lift,
    Fit,
    Observe,
    SwitchShed,
}

impl Rig {
    pub fn next(self) -> Vec3 {
        match self.fitted {
            0 => TUBE,
            1 => FINDER,
            2 => EYEPIECE,
            _ => BEARING,
        }
    }

    /// Identical on the page and on the server. Only offer the next legal part.
    pub fn action(self, world: &World, player: Entity) -> Option<Action> {
        if self.busy() || self.observer != Entity::NONE {
            return None;
        }
        let eye = eyes(world.get::<Spot>(player)?, world.get::<Walker>(player)?, world.get::<Legs>(player)?);
        let ray = eye.turn.forward();
        let space = world.derived_before::<Space>()?;
        let switch_delta = yard::SHED_SWITCH - eye.at.narrow();
        let switch_along = switch_delta.dot(ray);
        if eye.at.x as f32 > yard::SHED_SWITCH.x
            && switch_along > 0.0
            && switch_delta.length() <= 2.0
            && (switch_delta - ray * switch_along).length() <= 0.16 + 0.055 * switch_along
            && space
                .ray(
                    world,
                    &eye,
                    yard::SHED_SWITCH + Vec3::X * 0.01 - eye.at.narrow(),
                    What::layers(layer::SOLID),
                )
                .is_none()
        {
            return Some(Action::SwitchShed);
        }
        if self.carrier != Entity::NONE && self.carrier != player {
            return None;
        }
        let (action, at, radius) = if self.fitted == 3 {
            (Action::Observe, BEARING, 0.52)
        } else if self.carrier == player {
            (Action::Fit, BEARING, 0.52)
        } else {
            (Action::Lift, self.next(), if self.fitted == 0 { 0.37 } else { 0.19 })
        };
        let delta = at - eye.at.narrow();
        let along = delta.dot(ray);
        if along <= 0.0 || delta.length() > 2.15 || (delta - ray * along).length() > radius + 0.055 * along {
            return None;
        }
        let ignore = if action == Action::Lift { gear::PART << self.fitted } else { gear::MOUNT };
        let what = What::layers(layer::SOLID).without(ignore);
        if space.ray(world, &eye, delta, what).is_some() {
            return None;
        }
        // Seeing over the case from behind does not mean we can walk
        // through its lid to reach a clip's starting mark.
        if action == Action::Lift {
            let body = *world.get::<Spot>(player)?;
            let feet = body.at.narrow();
            let travel = (self.stance(feet).0 - feet).along_plane(Vec3::Y);
            let middle = Spot { at: body.at + (Vec3::Y * 0.96).wide(), ..body };
            if space
                .sweep(world, Form::capsule(0.35, 1.68), &middle, travel, What::layers(layer::SOLID))
                .is_some()
            {
                return None;
            }
        }
        Some(action)
    }
}

pub struct Telescope;
impl Game for Telescope {
    const NAME: &'static str = "Telescope Simulator";
    type Input = Input;

    fn register(world: &mut World) {
        das_physics::register(world);
        das_movement::register(world);
        world.register::<Rig>();
        world.register::<SkyClock>();
        world.register::<Aim>();
    }

    fn prepare(world: &mut World) {
        gear::prepare(world);
    }

    fn act(world: &mut World, player: Entity, input: &Input, seconds: f32) {
        let mut aim = world.get_or_default::<Aim>(player);
        aim.pressed = input.buttons & !aim.held;
        aim.held = input.buttons;
        if aim.view == 0 {
            let wish = Wish {
                right: input.right,
                ahead: input.ahead,
                look_left: input.look_left,
                look_up: input.look_up,
                ..Wish::default()
            };
            let handling = world
                .only::<Rig>()
                .and_then(|base| world.get::<Rig>(base).copied())
                .filter(|rig| rig.carrier == player);
            if let Some(rig) = handling {
                let before = world.get_or_default::<Spot>(player);
                let wish = if rig.busy() { rig.approach(world).0 } else { wish };
                walk(world, player, &wish, seconds);
                if matches!(rig.phase, handling::CARRY | handling::OFFER) {
                    rig.protect(world, player, before, seconds);
                }
            } else {
                walk(world, player, &wish, seconds);
            }
        } else {
            let step = seconds * if aim.held & FINE != 0 { 3.0 * DEG } else { 36.0 * DEG };
            aim.nudge(input.right * step - input.look_left, input.ahead * step + input.look_up);
            if aim.pressed & WIDE != 0 {
                aim.view = if aim.view == 3 { 1 } else { 3 };
            }
            if aim.pressed & USE != 0 {
                aim.view = if aim.view == 1 { 2 } else { 1 };
            }
            if aim.pressed & LEAVE != 0 {
                aim.view = 0;
            }
        }
        world.insert(player, aim);
    }
}
