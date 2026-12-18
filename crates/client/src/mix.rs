//! What is heard when much happens at once. A shot at the ear pushes the hum of a room back for a moment, as an ear does by
//! itself: that makes loud things sound loud without being louder, and keeps many quiet ones from becoming mud.

use das_math::exp;

/// What is softer than this part of the loudest sound is pushed back.
const BELOW: f32 = 0.12;
/// But never to less than this part of itself. Steps behind you must still be heard.
const LEAST: f32 = 0.35;
/// How quickly the ear recovers: after half a second a sound is a third as strong.
const RECOVERS: f32 = 2.2;

#[derive(Debug, Default)]
pub struct Mix {
    /// The loudest of what was heard lately, at the ear.
    loudest: f32,
}

impl Mix {
    /// Something begins that is this loud at the ear.
    pub fn hear(&mut self, loud: f32) {
        self.loudest = self.loudest.max(loud);
    }

    pub fn wait(&mut self, seconds: f64) {
        self.loudest *= exp(-(seconds.clamp(0.0, 60.0) as f32) * RECOVERS);
    }

    /// The part of it that is left of a sound this loud.
    pub fn leaves(&self, loud: f32) -> f32 {
        let enough = self.loudest * BELOW;
        if cfg!(fault = "a_shot_pushes_nothing_back") || loud >= enough {
            return 1.0;
        }
        (loud / enough).sqrt().max(LEAST)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_loud_sound_pushes_quiet_ones_back_for_a_moment() {
        let mut mix = Mix::default();
        assert_eq!(mix.leaves(0.01), 1.0, "nothing is loud yet");
        mix.hear(1.0);
        assert_eq!(mix.leaves(0.5), 1.0, "what is nearly as loud stays");
        let (soft, softer) = (mix.leaves(0.06), mix.leaves(0.002));
        assert!(soft < 0.8 && softer < soft && softer >= LEAST, "{soft} and {softer}");
        // What is louder before is louder after.
        let after: Vec<f32> = (1..100).map(|i| i as f32 * 0.01).map(|loud| loud * mix.leaves(loud)).collect();
        assert!(after.is_sorted(), "a louder sound came out softer than another");
        mix.wait(3.0);
        assert!(mix.leaves(0.01) > 0.99, "three seconds later all is as before");
    }
}
