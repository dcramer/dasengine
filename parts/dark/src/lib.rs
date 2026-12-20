//! How much light falls somewhere, for rules that depend on it: who needs a flashlight, whom a guard or a bot can see, and
//! where somebody can hide.
//!
//! ```text
//! // Once for all questions of a tick:
//! let lights = das_dark::Lights::of(world);
//! let hidden = lights.at(spot.at) < das_dark::DARK && !flashlights.iter().any(|one| BEAM.shows(one.at, one.way, spot.at));
//! ```
//!
//! It knows [`Lamp`]s, not walls: ask `das_physics::Space` as well where a lamp may shine through one. The sun, fires and
//! light that bounces are not in it. `das_effects::Flashlight` draws the same [`Beam`] that the rules use.

use das_entity::World;
use das_game::Lamp;
use das_math::{DVec3, Vec3, cos};
use das_place::Spot;

/// Below this somebody without a flashlight sees next to nothing, if the eye does not get used to much. See `adapts` in
/// `das_game::Surroundings`. Under a strong lamp there is about 10.
pub const DARK: f32 = 0.9;

struct One {
    at: DVec3,
    way: Vec3,
    strength: f32,
    reach: f32,
    edge: f32,
}

/// All lamps that shine, gathered once for many questions.
pub struct Lights(Vec<One>);

impl Lights {
    pub fn of(world: &World) -> Self {
        let lamps =
            world.view::<(&Lamp, &Spot)>().filter(|(_, (lamp, _))| lamp.strength > 0.0 && lamp.reach > 0.0);
        let one = |(lamp, spot): (&Lamp, &Spot)| One {
            at: spot.at + (spot.turn.forward() * lamp.cable).wide(),
            way: spot.turn.forward(),
            strength: lamp.strength,
            reach: lamp.reach,
            // Past a half turn it shines all around.
            edge: if lamp.cone > 180.0 { -2.0 } else { cos(lamp.cone.to_radians()) },
        };
        Self(lamps.map(|(_, found)| one(found)).collect())
    }

    /// The light at a point, as the picture has it: for each lamp its strength over the distance squared.
    pub fn at(&self, at: DVec3) -> f32 {
        let one = |lamp: &One| {
            let apart = (at - lamp.at).narrow();
            let far = apart.length();
            if far >= lamp.reach {
                return 0.0;
            }
            let along = apart.direction_or(lamp.way).dot(lamp.way);
            #[cfg(fault = "lamps_shine_all_around")]
            let along = 1.0 + along * 0.0;
            let inside = ((along - lamp.edge) / 0.12).clamp(0.0, 1.0);
            let fade = 1.0 - (far / lamp.reach) * (far / lamp.reach);
            lamp.strength * inside * fade * fade / (far * far).max(0.25)
        };
        self.0.iter().map(one).sum()
    }
}

/// The light of a flashlight.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Beam {
    /// Metres. How far it shows somebody. What is drawn goes on for longer, but nobody recognises anything there.
    pub reach: f32,
    /// How far from straight ahead it goes, in radians.
    pub cone: f32,
}

/// A strong one, as on a rifle.
pub const BEAM: Beam = Beam { reach: 26.0, cone: 0.42 };

impl Beam {
    /// Whether a flashlight at `from` that points along `way` shines on a point, if nothing is between.
    pub fn shows(&self, from: DVec3, way: Vec3, at: DVec3) -> bool {
        let away = (at - from).narrow();
        #[cfg(fault = "a_beam_goes_on_for_ever")]
        let away = away * 0.01;
        away.length() < self.reach && away.direction_or(way).dot(way) > cos(self.cone)
    }
}
