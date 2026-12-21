//! How a match ends: everybody sees the last core or heart break apart, and only then the word and the scores.

use crate::kit::Kit;
use crate::screen::TICKS;
use das_effects::Effects;
use das_entity::Entity;
use das_math::{DVec3, Quat, Vec3, cos, sin};
use das_motion::Pose;
use das_place::Spot;
use das_render::{Body, Light, Scene, named};
use lowlight_shared::*;

/// When it is gone, in seconds after the last blow.
const BREAKS: f32 = 2.6;
/// When the scores come, and everybody sees through their own eyes again.
const LONG: f32 = 7.5;
/// Small bursts before the large one: when, where on it, and how large.
const BURSTS: [(f32, [f32; 3], f32); 6] = [
    (0.10, [0.7, 1.5, 0.5], 1.6),
    (0.75, [-0.8, 0.8, 0.6], 1.4),
    (1.25, [0.3, 2.3, -0.6], 1.9),
    (1.65, [0.9, 0.7, -0.4], 1.5),
    (2.00, [-0.5, 1.9, 0.7], 2.2),
    (2.30, [0.1, 1.1, 0.9], 2.4),
];

#[derive(Default)]
pub struct Ending {
    number: u32,
    /// Whose home it was: a [`kinds::CORE`] or a [`kinds::HEART`].
    home: u32,
    at: DVec3,
    seconds: f32,
    runs: bool,
}

impl Ending {
    pub fn follow(&mut self, now: &Match, tick: u32, seconds: f32) {
        let over = now.stage == stage::OVER && now.at != DVec3::ZERO;
        if over && self.number != now.number {
            // Whoever joins later begins where it is.
            self.seconds = tick.saturating_sub(now.since) as f32 / TICKS as f32;
            self.home = if now.winner == WARDENS { kinds::HEART } else { kinds::CORE };
            (self.number, self.at) = (now.number, now.at);
        } else {
            self.seconds += seconds;
        }
        self.runs = over && self.seconds < LONG;
    }

    /// Whether it is on the screen, in place of what the player sees.
    pub fn runs(&self) -> bool {
        self.runs
    }

    /// The word comes with the last blow.
    pub fn is_told(&self) -> bool {
        !self.runs || self.seconds > BREAKS + 0.2
    }

    /// `shakes` is how much of the shaking the player wants, from 0 to 1.
    pub fn eye(&self, place: Entity, shakes: f32) -> Option<Spot> {
        if !self.runs {
            return None;
        }
        // From the middle of its room, slowly around it and away.
        let inward = das_math::atan2(-self.at.x.signum() as f32, -self.at.z.signum() as f32);
        let part = self.seconds / LONG;
        let turn = inward + 0.42 - 0.55 * part;
        let far = 6.6 + 2.6 * part;
        let from = Vec3::new(sin(turn) * far, 1.5 + 1.5 * part, cos(turn) * far);
        let to = Vec3::new(0.0, 1.45, 0.0);
        // The large burst is felt.
        let after = self.seconds - BREAKS;
        let shake = if after > 0.0 { das_math::exp(-after * 3.5) * 0.035 * shakes } else { 0.0 };
        let shake = Quat::around(Vec3::X, sin(after * 61.0) * shake)
            * Quat::around(Vec3::Z, sin(after * 47.0) * shake);
        Some(Spot { at: self.at + from.wide(), turn: Quat::facing(to - from, Vec3::Y) * shake, place })
    }

    /// Draws what is left of it. `last` is how long the picture before took.
    pub fn show(
        &self,
        kit: &Kit,
        last: f32,
        eye: &Spot,
        effects: &mut Effects,
        scene: &mut Scene,
        hear: &mut dyn FnMut(&str, DVec3, f32),
    ) {
        if !self.runs {
            return;
        }
        let brood = self.home == kinds::HEART;
        let comes = |when: f32| self.seconds >= when && self.seconds - last < when;
        let burst = if brood { Vec3::new(1.0, 0.30, 0.10) } else { Vec3::new(0.45, 0.85, 1.0) };
        for (when, [x, y, z], size) in BURSTS {
            if comes(when) {
                let at = self.at + DVec3::new(f64::from(x), f64::from(y), f64::from(z));
                let way = Vec3::new(x, 0.4, z).direction_or(Vec3::Y);
                if brood {
                    effects.bleed(at, way, 5.0, burst);
                    effects.splash(at, way);
                    hear("splash", at, 1.4);
                } else {
                    effects.explode(at, size);
                    hear("explode", at, 0.9);
                }
                effects.flash(at, burst, 60.0, 9.0, 0.25);
            }
        }
        let middle = self.at + DVec3::Y * 1.3;
        if comes(BREAKS) {
            effects.explode(middle, 7.5);
            effects.flash(middle, burst, 260.0, 26.0, 0.7);
            for turn in 0..8 {
                let way = Vec3::new(sin(turn as f32 * 0.785), 0.5, cos(turn as f32 * 0.785));
                let at = middle + (way * 0.7).wide();
                if brood { effects.bleed(at, way, 7.0, burst) } else { effects.chip(at, way, 3.0) }
            }
            effects.dust(self.at, 4.0);
            hear("explode", middle, 3.0);
            hear("wreck", middle, 2.0);
            hear(if brood { "alarm_brood" } else { "power_down" }, middle, 1.6);
        }
        let Some(part) = kit.building(self.home) else { return };
        let away = (self.at - eye.at).narrow();
        if self.seconds >= BREAKS {
            effects.steam(self.at + DVec3::Y * 0.4, last, 5.0);
            // A burnt stump is left.
            let stump = Body {
                id: named("ending", 3),
                at: away,
                scale: Vec3::new(1.0, 0.20, 1.0),
                tint: Vec3::new(0.10, 0.09, 0.085),
                glow: 0.0,
                ..Body::default()
            };
            part.loaded.show(scene, stump, Pose::rest(&part.rig).bones(&part.rig));
            return;
        }
        // It swells and trembles more and more.
        let part_done = self.seconds / BREAKS;
        let trembles = part_done * part_done * 0.012;
        let shift = Vec3::new(sin(self.seconds * 71.0), 0.0, sin(self.seconds * 83.0)) * trembles;
        let swells = if brood { 1.0 + 0.10 * part_done + 0.04 * sin(self.seconds * 19.0) } else { 1.0 };
        let glow =
            if Effects::flicker(f64::from(self.seconds * 1.7)) > 0.5 { 0.6 + 1.5 * part_done } else { 0.1 };
        part.loaded.show(
            scene,
            Body {
                id: named("ending", 1),
                at: away + shift,
                scale: Vec3::new(swells, swells, swells),
                tint: Vec3::new(1.0, 1.0, 1.0) * (1.0 - 0.45 * part_done),
                glow,
                ..Body::default()
            },
            Pose::rest(&part.rig).bones(&part.rig),
        );
        scene.lights.push(Light {
            id: named("ending", 2),
            at: away + Vec3::Y * 2.4,
            color: burst,
            strength: 10.0 * glow,
            reach: 14.0,
            way: Vec3::Y,
            cone: 10.0,
            shadows: false,
            ..Light::default()
        });
    }
}
