//! Lets a landscape sound: birds, wind, leaves, rivers, waterfalls and the sea, and steps on whatever lies there.
//!
//! ```ignore
//! page.load_clips("mine");                                  // with the recordings that SOUNDS names in its first line
//! page.load_sounds(das_nature::SOUNDS)?;
//! // In every picture, for the land around the eye:
//! self.nature.listen(shell, session.eye_in(&eye, land, now), &Outdoors { looks: eye.turn, sun, rain, open: 1.0 }, now, page);
//! // For each foot that came down:
//! das_nature::step(page, self.ground.underfoot(land, shell, foot), under_water, heard);
//! ```

use das_client::{Heard, Page};
use das_ground::Shell;
use das_ground_view::{Side, Surroundings};
use das_math::{DVec3, Quat, Random, Vec3};

/// The sounds, for `page.load_sounds`. To change one, load a text of your own with the same names instead.
pub const SOUNDS: &str = include_str!("nature.sounds");

/// Sounds that go on are numbered from here.
const FIRST: u32 = 1 << 29;

/// What decides how much of a landscape is heard.
#[derive(Clone, Copy, Debug)]
pub struct Outdoors {
    /// How the eye is turned in the picture.
    pub looks: Quat,
    /// The way to the sun in the picture.
    pub sun: Vec3,
    /// How hard it rains, from 0 to 1, as in `das_weather::Weather`.
    pub rain: f32,
    /// 1 under the open sky with air around, 0 behind closed doors or where there is no air.
    pub open: f32,
}

/// What one pair of ears knows about the landscape around it.
pub struct Nature {
    around: Surroundings,
    random: Random,
    /// When the next wave rolls in.
    wave: f64,
}

impl Default for Nature {
    fn default() -> Self {
        Self { around: Surroundings::default(), random: Random::new(11), wave: 0.0 }
    }
}

impl Nature {
    /// Keeps everything sounding for one more picture. The second word is what `session.eye_in` says about the land.
    pub fn listen(
        &mut self,
        shell: &Shell,
        (eye, turn): (DVec3, Quat),
        outdoors: &Outdoors,
        now: f64,
        page: &mut Page,
    ) {
        #[cfg(not(fault = "a_moon_has_wind"))]
        let open = outdoors.open;
        #[cfg(fault = "a_moon_has_wind")]
        let open = 1.0;
        if open <= 0.01 {
            return;
        }
        let near = self.around.listen(shell, eye, turn, now);
        let up = turn.turn(shell.field().grid.up(eye));
        let back = outdoors.looks.inverse();
        let from = |side: Side, loud: f32| Heard {
            loud: side.loud * loud * open,
            ..Heard::from(back.turn(side.at))
        };
        let inside = |loud: f32| Heard { loud: loud * open, ..Heard::default() };
        // Birds sing by day, and most where they can sit.
        let day = ((outdoors.sun.dot(up) + 0.05) * 6.0).clamp(0.0, 1.0);
        let grows =
            shell.field().recipe().growths.iter().any(|growth| growth.trunk > 0.0 && growth.tall > 2.5);
        let birds = if grows { (0.12 + near.trees * 0.8).min(0.55) } else { 0.0 };
        // They hide from rain.
        let dry = (1.0 - outdoors.rain * 2.0).max(0.0);
        page.keep_playing(FIRST, "birds", inside(day * birds * dry));
        page.keep_playing(FIRST + 5, "rain", inside(outdoors.rain.clamp(0.0, 1.0).sqrt()));
        let high = (near.height / 260.0).clamp(0.0, 1.0);
        page.keep_playing(FIRST + 1, "wind", inside(0.25 + high * 0.9 - near.trees * 0.15));
        page.keep_playing(FIRST + 2, "leaves", inside(near.trees * 1.3));
        page.keep_playing(FIRST + 3, "brook", from(near.river, 1.4));
        page.keep_playing(FIRST + 4, "surf", from(near.sea, 1.6));
        if near.sea.loud > 0.05 && now > self.wave {
            self.wave = now + f64::from(self.random.between(2.2, 5.5));
            let aside = Vec3::new(self.random.between(-3.0, 3.0), 0.0, self.random.between(-3.0, 3.0));
            let at = back.turn(near.sea.at + aside);
            page.play("wave", Heard { loud: near.sea.loud * 1.6 * open, ..Heard::from(at) });
        }
    }
}

/// One step on a ground that is called as in `das_ground_view::surface`, on `metal`, or in water.
pub fn step(page: &mut Page, ground: &str, in_water: bool, heard: Heard) {
    let name = match ground {
        _ if in_water => "splash",
        "grass" => "step_grass",
        "soil" => "step_soil",
        "sand" => "step_sand",
        "snow" => "step_snow",
        "metal" => "step_metal",
        _ => "step_rock",
    };
    page.play(name, heard);
}

#[cfg(test)]
mod tests {
    use super::*;
    use das_ground::Recipe;
    use das_ground_view::surface;

    fn page() -> Page {
        let mut page = Page::default();
        page.load_sounds(SOUNDS).unwrap();
        page
    }

    #[test]
    fn every_ground_has_its_own_steps() {
        let mut names = Vec::new();
        for (ground, _) in surface::NAMES.into_iter().chain([("metal", 0)]) {
            let mut page = page();
            step(&mut page, ground, false, Heard::default());
            names.push(page.heard().into_keys().next().unwrap());
            assert_eq!(names.last(), Some(&format!("step_{ground}")));
            step(&mut page, ground, true, Heard::default());
            assert!(page.heard().contains_key("splash"));
        }
    }

    #[test]
    fn a_coast_sounds_like_the_sea_and_a_moon_like_nothing() {
        let shell = Shell::new(
            Recipe::read("wide 1000\nseed 4\nsea 5\nhills scale 500 height 6\nmatter 1\n").unwrap(),
        );
        let eye = (DVec3::Y * 7.0, Quat::NONE);
        let hear = |open: f32, rain: f32| {
            let (mut nature, mut page) = (Nature::default(), page());
            let outdoors = Outdoors { looks: Quat::NONE, sun: Vec3::Y, rain, open };
            for picture in 0..120 {
                nature.listen(&shell, eye, &outdoors, f64::from(picture) / 60.0, &mut page);
            }
            page.heard()
        };
        let sea = hear(1.0, 0.0);
        assert!(sea["surf"] > 0.3 && sea.contains_key("wave"), "{sea:?}");
        assert!(!sea.contains_key("birds"), "nothing grows here: {sea:?}");
        assert!(!sea.contains_key("rain") && hear(1.0, 0.6)["rain"] > 0.5);
        assert!(hear(0.0, 1.0).is_empty(), "without air there is nothing to hear");
    }
}
