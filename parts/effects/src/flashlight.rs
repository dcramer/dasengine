//! Flashlights: our own, which dims before a wall, and those of others.

use das_dark::Beam;
use das_entity::World;
use das_math::{Vec3, exp};
use das_physics::{Space, What, layer};
use das_place::Spot;
use das_render::{Light, Scene};

/// Our own flashlight, seen from behind it.
pub struct Flashlight {
    pub beam: Beam,
    pub color: Vec3,
    /// Of our own. Those of others are weaker, because we look into them.
    pub strength: f32,
    /// Metres that are free before it, and follow slowly.
    free: f32,
}

/// So near to a wall it begins to dim.
const NEAR: f32 = 9.0;

impl Default for Flashlight {
    fn default() -> Self {
        Self { beam: das_dark::BEAM, color: Vec3::new(0.95, 0.97, 1.0), strength: 420.0, free: NEAR }
    }
}

impl Flashlight {
    fn light(&self, id: u64, at: Vec3, way: Vec3, strength: f32) -> Light {
        let (color, cone) = (self.color, self.beam.cone);
        Light { id, at, color, strength, reach: self.beam.reach * 1.6, way, cone, shadows: true }
    }

    /// Our own. `at` is from the eye: the end of the barrel, or a hand. Closer to the eye it would light our own arms and
    /// the air before them. `id` is any number that no other light has.
    pub fn show(
        &mut self,
        id: u64,
        (world, space): (&World, Option<&Space>),
        eye: &Spot,
        (at, way): (Vec3, Vec3),
        seconds: f32,
        scene: &mut Scene,
    ) {
        // It dims itself when something is right in front of it, or that would be all you see.
        let ahead = space.and_then(|space| space.ray(world, eye, way * NEAR, What::layers(layer::SOLID)));
        let free = NEAR * ahead.map_or(1.0, |hit| hit.part);
        self.free += (free - self.free) * (1.0 - exp(-seconds * 9.0));
        let part = (self.free / NEAR).clamp(0.12, 1.0);
        #[cfg(fault = "a_near_wall_is_white")]
        let part = part.max(1.0);
        scene.lights.push(self.light(id, at, way, self.strength * part * part));
    }

    /// Those of others, each with its number, where it is from our eye, and its way. The nearest `most` are drawn, and two
    /// of them throw shadows.
    pub fn show_others(&self, mut all: Vec<(u64, Vec3, Vec3)>, most: usize, scene: &mut Scene) {
        all.sort_by(|a, b| a.1.length().total_cmp(&b.1.length()));
        for (index, (id, at, way)) in all.into_iter().take(most).enumerate() {
            scene.lights.push(Light { shadows: index < 2, ..self.light(id, at, way, self.strength * 0.45) });
        }
    }
}
