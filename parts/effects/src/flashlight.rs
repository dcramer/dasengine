//! Flashlights: our own, which is as bright on what is near as on what is far, and those of others.

use das_dark::Beam;
use das_entity::World;
use das_math::Vec3;
use das_physics::{Space, What, layer};
use das_place::Spot;
use das_render::{Light, Scene};

/// Our own flashlight, seen from behind it.
pub struct Flashlight {
    pub beam: Beam,
    pub color: Vec3,
    /// For what is far away. Those of others are weaker, because we look into them.
    pub strength: f32,
    /// The most that the middle of the beam gives to what is right before it. Under a strong lamp there is about 10. More
    /// than 14 burns pale walls white from close by.
    pub lights: f32,
}

/// Metres that it keeps from what is before it. Models stick out a little from the boxes that stop people.
const KEEPS_OFF: f32 = 0.3;
/// How much it lights the air on its way, for the eye behind it and for others.
const OWN_AIR: f32 = 0.05;
const AIR: f32 = 0.8;

impl Default for Flashlight {
    fn default() -> Self {
        Self { beam: das_dark::BEAM, color: Vec3::new(0.95, 0.97, 1.0), strength: 3400.0, lights: 7.5 }
    }
}

impl Flashlight {
    fn light(&self, id: u64, at: Vec3, way: Vec3, strength: f32) -> Light {
        // The soft light around the beam shows walls, but nobody is found by it.
        let (color, cone) = (self.color, self.beam.cone * 1.35);
        Light {
            id,
            at,
            color,
            strength,
            reach: self.beam.reach * 1.6,
            way,
            cone,
            lens: 1.0,
            air: AIR,
            ..Light::default()
        }
    }

    /// Our own. `at` is from the eye: the end of the barrel, or a hand. Closer to the eye it would light our own arms and
    /// the air before them. `id` is any number that no other light has.
    ///
    /// It does not look at what it points at. Each point it falls on gets its light from its own distance, so a window, a
    /// doorway or a post in the middle of the beam changes nothing around it.
    ///
    /// Whoever stands close to a wall holds the end of a barrel into it. The lamp then stays on this side.
    pub fn show(
        &self,
        id: u64,
        (world, space): (&World, Option<&Space>),
        eye: &Spot,
        (at, way): (Vec3, Vec3),
        scene: &mut Scene,
    ) {
        let long = at.length().max(0.01);
        let goes = at * ((long + KEEPS_OFF) / long);
        let hit = space.and_then(|space| space.ray(world, eye, goes, What::layers(layer::SOLID)));
        #[cfg(fault = "a_lamp_goes_into_the_wall")]
        let hit = hit.filter(|_| false);
        let free = hit.map_or(long, |hit| hit.part * (long + KEEPS_OFF) - KEEPS_OFF).clamp(0.0, long);
        let at = at * (free / long);
        let even = (self.strength / self.lights.max(0.01)).sqrt();
        // In dusty air it would hang like a curtain before our own eyes.
        #[cfg(not(fault = "our_own_beam_is_fog"))]
        let air = OWN_AIR;
        #[cfg(fault = "our_own_beam_is_fog")]
        let air = AIR;
        scene.lights.push(Light { even, air, ..self.light(id, at, way, self.strength) });
    }

    /// Those of others, each with its number, where it is from our eye, and its way. The nearest `most` are drawn, and two
    /// of them throw shadows.
    pub fn show_others(&self, mut all: Vec<(u64, Vec3, Vec3)>, most: usize, scene: &mut Scene) {
        all.sort_by(|a, b| a.1.length().total_cmp(&b.1.length()));
        for (index, (id, at, way)) in all.into_iter().take(most).enumerate() {
            scene.lights.push(Light { shadows: index < 2, ..self.light(id, at, way, self.strength * 0.3) });
        }
    }
}
