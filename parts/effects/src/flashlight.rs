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
    /// At most, for what is far away. Those of others are weaker, because we look into them.
    pub strength: f32,
    /// How bright the middle of the beam is on what it points at, as long as it is strong enough. Under a strong lamp there
    /// is about 10. More than 2 burns pale walls white for an eye that is used to the dark.
    pub lights: f32,
    /// Metres that are free before it, and follow slowly.
    free: f32,
    /// How much stronger it is because it falls on a floor.
    more: f32,
    /// The tick in which it last shone, to notice that it was off.
    shone: Option<u32>,
}

/// Metres it looks ahead for something to dim for.
const NEAR: f32 = 26.0;
/// A floor gets this many times the light of a wall.
const FLOORS: f32 = 2.6;
/// It makes up for a floor that it only brushes over, but not for more than this.
const FLATTEST: f32 = 0.35;
/// Ticks without it, after which it was switched off and not only late.
const OFF: u32 = 6;
/// How much it lights the air on its way, for the eye behind it and for others.
const OWN_AIR: f32 = 0.05;
const AIR: f32 = 0.8;

impl Default for Flashlight {
    fn default() -> Self {
        Self {
            beam: das_dark::BEAM,
            color: Vec3::new(0.95, 0.97, 1.0),
            strength: 620.0,
            lights: 1.7,
            free: NEAR,
            more: 1.0,
            shone: None,
        }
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
        // Floors are darker than walls, and light falls flat on them, so they need more of it. A wall would dazzle.
        let up = das_place::up_at(world, eye.place, eye.at).map_or(Vec3::Y, |up| eye.turn.inverse().turn(up));
        let more = ahead.map_or(1.0, |hit| {
            let floor = ((hit.normal.dot(up) - 0.6) / 0.3).clamp(0.0, 1.0);
            1.0 + floor * (FLOORS / hit.normal.dot(way).abs().max(FLATTEST) - 1.0)
        });
        #[cfg(fault = "a_floor_stays_dark")]
        let more = 1.0;
        let was_on = self.shone.is_some_and(|tick| world.tick.saturating_sub(tick) <= OFF);
        self.shone = Some(world.tick);
        // What comes near dazzles, so that is quick. It has nothing to get used to when somebody switches it on.
        let pace = if free < self.free { 28.0 } else { 9.0 };
        let follows = if was_on || cfg!(fault = "it_dazzles_when_switched_on") {
            1.0 - exp(-seconds * pace)
        } else {
            1.0
        };
        self.free += (free - self.free) * follows;
        self.more += (more - self.more) * follows;
        let far = (self.free - at.dot(way)).max(0.4);
        let enough = self.lights * (far * far + 0.25) * self.more;
        #[cfg(fault = "a_near_wall_is_white")]
        let enough = f32::MAX;
        let own = self.light(id, at, way, enough.min(self.strength));
        // In dusty air it would hang like a curtain before our own eyes.
        #[cfg(not(fault = "our_own_beam_is_fog"))]
        let own = Light { air: OWN_AIR, ..own };
        scene.lights.push(own);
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
