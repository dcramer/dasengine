//! How much light falls somewhere, for rules that depend on it: who needs a flashlight, and what a bot can see.

use das_entity::World;
use das_game::Lamp;
use das_math::{DVec3, Vec3, cos};
use das_place::Spot;

/// Below this somebody without a flashlight sees next to nothing. Under a working lamp there is about 10.
pub const DARK: f32 = 0.9;
/// How far from straight ahead the light of a flashlight goes, in radians.
pub const BEAM: f32 = 0.42;
/// Metres. How far a flashlight shows somebody.
pub const BEAM_REACH: f32 = 26.0;

/// All lamps that shine, gathered once for many questions.
pub struct Lights(Vec<(DVec3, Vec3, f32, f32, f32)>);

impl Lights {
    pub fn of(world: &World) -> Self {
        let lamps = world.view::<(&Lamp, &Spot)>().filter(|(_, (lamp, _))| lamp.strength > 0.0);
        let one = |(lamp, spot): (&Lamp, &Spot)| {
            (spot.at, spot.turn.forward(), lamp.strength, lamp.reach, cos(lamp.cone.to_radians()))
        };
        Self(lamps.map(|(_, found)| one(found)).collect())
    }

    /// The light at a point from the lamps of the station. It asks for no walls: every lamp shines down into its own room.
    pub fn at(&self, at: DVec3) -> f32 {
        let one = |(from, way, strength, reach, edge): &(DVec3, Vec3, f32, f32, f32)| {
            let apart = (at - *from).narrow();
            let far = apart.length();
            if far >= *reach {
                return 0.0;
            }
            let inside = ((apart.direction_or(*way).dot(*way) - edge) / 0.12).clamp(0.0, 1.0);
            let fade = 1.0 - (far / reach) * (far / reach);
            strength * inside * fade * fade / (far * far).max(0.25)
        };
        self.0.iter().map(one).sum()
    }
}
