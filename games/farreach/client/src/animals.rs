//! The animals of Moss.

use das_client::{Loaded, Models, Session};
use das_entity::Entity;
use das_figures::{Beasts, Frame};
use das_herds::{Animal, mood};
use das_math::{DVec3, Vec3};
use das_movement::Walker;
use das_place::Spot;
use das_render::{Body, Scene};
use farreach_shared::Farreach;

/// Further away than this it is a dot.
const FAR: f32 = 380.0;

pub struct Animals {
    loaded: Loaded,
    frame: Frame,
    all: Beasts,
    before: f64,
}

impl Animals {
    pub fn load(models: &mut Models) -> Result<Self, String> {
        let wrong = |problem| format!("models/grazer.model: {problem}");
        let mut loaded = models.add(include_str!("../models/grazer.model")).map_err(wrong)?;
        loaded.wear(&models.pack("animals"), "grazer");
        let frame = Frame::new(&loaded.model).map_err(wrong)?;
        Ok(Self { loaded, frame, all: Beasts::default(), before: 0.0 })
    }

    /// `ground` finds the surface of a place between two points.
    pub fn show(
        &mut self,
        session: &Session<Farreach>,
        eye: &Spot,
        now: f64,
        ground: &dyn Fn(Entity, DVec3, DVec3) -> Option<(DVec3, Vec3)>,
        scene: &mut Scene,
    ) {
        let seconds = ((now - self.before) as f32).clamp(0.0, 0.1);
        self.before = now;
        for (who, animal, at, turn) in session.seen::<Animal>(eye, now) {
            // The feet live in the place of the animal, which may turn under the eye.
            let Some(spot) = session.shown(who, now).filter(|_| at.length() < FAR) else { continue };
            let velocity = session.world.get_or_default::<Walker>(who).velocity;
            let does = (&spot, velocity, animal.mood == mood::GRAZE);
            let down = |from: DVec3, to: DVec3| ground(spot.place, from, to);
            let bones = self.all.show(&self.frame, who, does, seconds, down);
            self.loaded.show(scene, Body { id: who.to_bits(), at, turn, ..Body::default() }, bones);
        }
        self.all.forget(seconds);
    }
}
