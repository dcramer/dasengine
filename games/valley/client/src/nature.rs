//! What one hears outdoors: birds, wind, leaves, a brook and the sea.

use das_client::{Heard, Page};
use das_ground::Shell;
use das_ground_view::{Side, Surroundings};
use das_math::{DVec3, Quat, Random, Vec3};

/// Sounds that go on are numbered from here.
const FIRST: u32 = 1 << 29;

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
    /// `from` is where the eye is in the land, how the land is turned as the picture is, and how the eye itself is turned.
    pub fn listen(
        &mut self,
        shell: &Shell,
        (eye, turn, looks): (DVec3, Quat, Quat),
        sun: Vec3,
        now: f64,
        page: &mut Page,
    ) {
        let near = self.around.listen(shell, eye, turn, now);
        let up = turn.turn(shell.field().grid.up(eye));
        let from = |side: Side, loud: f32| Heard {
            loud: side.loud * loud,
            ..Heard::from(looks.inverse().turn(side.at))
        };
        let inside = |loud: f32| Heard { loud, ..Heard::default() };
        // Birds sing by day, most of all in the morning, and only where they can sit.
        let day = ((sun.dot(up) + 0.05) * 6.0).clamp(0.0, 1.0);
        page.keep_playing(FIRST, "birds", inside(day * (0.12 + near.trees * 0.8).min(0.55)));
        let high = (near.height / 260.0).clamp(0.0, 1.0);
        page.keep_playing(FIRST + 1, "wind", inside(0.25 + high * 0.9 - near.trees * 0.15));
        page.keep_playing(FIRST + 2, "leaves", inside(near.trees * 1.3));
        page.keep_playing(FIRST + 3, "brook", from(near.river, 1.4));
        page.keep_playing(FIRST + 4, "surf", from(near.sea, 1.6));
        if near.sea.loud > 0.05 && now > self.wave {
            self.wave = now + f64::from(self.random.between(2.2, 5.5));
            let aside = Vec3::new(self.random.between(-3.0, 3.0), 0.0, self.random.between(-3.0, 3.0));
            let at = looks.inverse().turn(near.sea.at + aside);
            page.play("wave", Heard { loud: near.sea.loud * 1.6, ..Heard::from(at) });
        }
    }
}
