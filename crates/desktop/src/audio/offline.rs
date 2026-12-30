//! The same sound without a loudspeaker.

use super::{
    AudioOut, Note, Voice,
    desk::Desk,
    echo::Walls,
    mixer::{Mixer, mixer},
};
use std::sync::Arc;

/// Mixes all that a loudspeaker would play, as quickly as it can and whenever it is asked. For tests and tools: the same calls
/// give the same samples on every run.
pub struct OfflineAudio {
    desk: Desk,
    mixer: Mixer,
}

impl OfflineAudio {
    /// Takes a moment, because it works out all echoes.
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        Self::with(Arc::new(Walls::new()))
    }

    pub(super) fn with(walls: Arc<Walls>) -> Self {
        let (to, told, mixer) = mixer(walls);
        let mut desk = Desk::new();
        desk.plug_in(to, told);
        Self { desk, mixer }
    }

    /// The next samples for the left and the right ear, at [`das_sound::RATE`]. Asks for no memory.
    pub fn fill(&mut self, out: &mut [[f32; 2]]) {
        out.iter_mut().for_each(|sample| *sample = self.mixer.next());
    }

    /// The next so many seconds.
    pub fn listen(&mut self, seconds: f32) -> Vec<[f32; 2]> {
        let mut out = vec![[0.0; 2]; (seconds * das_sound::RATE as f32).round() as usize];
        self.fill(&mut out);
        out
    }
}

impl AudioOut for OfflineAudio {
    fn add(&mut self, sound: usize, samples: Vec<f32>) {
        self.desk.add(sound, samples);
    }
    fn play(&mut self, voices: &[Voice]) {
        self.desk.play(voices);
    }
    fn keep(&mut self, voices: &[Voice]) {
        self.desk.keep(voices);
    }
    fn notes(&mut self, notes: &[Note]) {
        self.desk.notes(notes);
    }
    fn room(&mut self, mix: [f32; 4]) {
        self.desk.room(mix);
    }
    fn volume(&mut self, all: f32, music: f32) {
        self.desk.volume(all, music);
    }
    fn rest(&mut self, rests: bool) {
        self.desk.rest(rests);
    }
    fn report(&mut self) -> String {
        self.desk.report()
    }
}
