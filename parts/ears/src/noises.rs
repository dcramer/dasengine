//! What makes a noise in one picture. In a battle hundreds of steps and shots begin at once, and for each we would have to
//! look for its way to the ear. Nobody can tell so many apart, so only the loudest are looked at.

use crate::Ears;
use das_client::Page;
use das_entity::World;
use das_math::DVec3;
use das_physics::{Space, What};
use das_place::Spot;

/// So many noises in one picture.
const MOST: usize = 8;
/// The same sound at most so often within [`TOGETHER`].
const ALIKE: usize = 3;
/// Seconds.
const TOGETHER: f64 = 0.05;
/// Metres. Up to here a noise is hardly quieter.
const NEAR: f64 = 3.0;

#[derive(Clone, Debug)]
struct Noise {
    name: String,
    at: DVec3,
    loud: f32,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct Noises {
    waiting: Vec<Noise>,
    /// What was played a moment ago, and when.
    lately: Vec<(String, f64)>,
}

impl Ears {
    /// Something makes a noise at `at`, in the place of the eye. `loud` is 1 for as loud as its text says. It is played by
    /// [`Self::play_noises`], unless many others are louder.
    pub fn noise(&mut self, name: &str, at: DVec3, loud: f32) {
        self.noises.waiting.push(Noise { name: name.to_owned(), at, loud });
    }

    /// Plays the loudest of what made a noise since the last time. Call it once in every picture, after all of
    /// [`Self::noise`]. Needs [`Self::listen`] in every picture.
    pub fn play_noises(
        &mut self,
        page: &mut Page,
        world: &World,
        space: Option<&Space>,
        eye: &Spot,
        what: What,
    ) {
        let now = self.last.unwrap_or(0.0);
        let mut waiting = std::mem::take(&mut self.noises.waiting);
        let strong = |noise: &Noise| f64::from(noise.loud) / (NEAR + noise.at.distance(eye.at));
        waiting.sort_by(|a, b| strong(b).total_cmp(&strong(a)));
        self.noises.lately.retain(|(_, when)| (0.0..TOGETHER).contains(&(now - when)));
        let mut count = 0;
        for noise in waiting {
            let lately = &mut self.noises.lately;
            if count == MOST && !cfg!(fault = "every_noise_is_looked_at") {
                break;
            }
            if lately.iter().filter(|(name, _)| *name == noise.name).count() < ALIKE {
                count += 1;
                lately.push((noise.name.clone(), now));
                page.play(&noise.name, self.heard(world, space, eye, noise.at, noise.loud, what));
            }
        }
    }
}
