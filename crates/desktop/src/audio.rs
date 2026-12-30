//! What a game sounds like, for whatever plays it.

#[cfg(feature = "audio")]
mod desk;
#[cfg(feature = "audio")]
mod device;
#[cfg(feature = "audio")]
mod ears;
#[cfg(feature = "audio")]
mod echo;
#[cfg(feature = "audio")]
mod fourier;
#[cfg(feature = "audio")]
mod limit;
#[cfg(feature = "audio")]
mod mixer;
#[cfg(feature = "audio")]
mod offline;
#[cfg(feature = "audio")]
mod rate;
#[cfg(feature = "audio")]
mod slide;
#[cfg(all(test, feature = "audio"))]
mod tests;

#[cfg(feature = "audio")]
pub use {device::CpalAudio, offline::OfflineAudio};

use das_math::Vec3;

/// A sound at a place, as it is in this picture.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Voice {
    /// Tells one sound at two places apart. 0 for one that plays once.
    pub id: u32,
    /// Which sound. See [`AudioOut::add`].
    pub sound: usize,
    /// Where from, in metres along the axes of the ear: to the right, up, and back. 0 is in the head.
    pub at: Vec3,
    /// How loud it is at the ear, with the way there in it. 1 is as it was made.
    pub loud: f32,
    /// 2 is an octave higher.
    pub pitch: f32,
    /// How much of its high part is gone, from 0 to 1, as behind a wall.
    pub dull: f32,
}

/// One note of the music. It has no place and no echo.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Note {
    pub sound: usize,
    pub loud: f32,
    pub pitch: f32,
    /// Seconds from now.
    pub after: f32,
}

/// Plays what [`das_client::Page`] asks for. It is called on the thread that draws, after every picture, so nothing here may take
/// long: it only hands things to the thread of the loudspeaker.
///
/// More may begin at once than one can tell apart. [`das_client::voices::Voices`] says which.
pub trait AudioOut {
    /// One more take of a sound: one ear, at [`das_sound::RATE`]. They come in any order while the game runs already, and a
    /// sound with several takes should not play the same one twice in a row. Until its first one is here, a sound is silent.
    fn add(&mut self, sound: usize, samples: Vec<f32>);

    /// These begin now and play once.
    fn play(&mut self, voices: &[Voice]);

    /// All that go on, as they are now. One with a new `id` begins, and one that is no longer here ends.
    fn keep(&mut self, voices: &[Voice]);

    /// Music, planned a little ahead.
    fn notes(&mut self, notes: &[Note]);

    /// How much of each [`das_sound::Echo`] is heard, in the order of `Echo::ALL`. Only when it changes.
    fn room(&mut self, mix: [f32; 4]);

    /// How loud the player wants all of it, and the music in it, from 0 to 1.
    fn volume(&mut self, all: f32, music: f32);

    /// Nobody wants to hear a game that they cannot see. True when the window is hidden, and false when it is back.
    fn rest(&mut self, rests: bool);

    /// How it goes since the last time, in words, for tools and for F3. Empty if there is nothing to say.
    fn report(&mut self) -> String {
        String::new()
    }
}

/// Plays nothing.
#[derive(Clone, Copy, Debug, Default)]
pub struct SilentAudio;

impl AudioOut for SilentAudio {
    fn add(&mut self, _sound: usize, _samples: Vec<f32>) {}
    fn play(&mut self, _voices: &[Voice]) {}
    fn keep(&mut self, _voices: &[Voice]) {}
    fn notes(&mut self, _notes: &[Note]) {}
    fn room(&mut self, _mix: [f32; 4]) {}
    fn volume(&mut self, _all: f32, _music: f32) {}
    fn rest(&mut self, _rests: bool) {}
}

/// Seven numbers for each, as in [`das_client::News::plays`].
pub(crate) fn voices(numbers: &[f32]) -> Vec<Voice> {
    let voice = |[sound, x, y, z, loud, pitch, dull]: &[f32; 7]| Voice {
        id: 0,
        sound: *sound as usize,
        at: Vec3::new(*x, *y, *z),
        loud: *loud,
        pitch: *pitch,
        dull: *dull,
    };
    numbers.as_chunks::<7>().0.iter().map(voice).collect()
}

/// Eight numbers for each, as in [`das_client::News::loops`].
pub(crate) fn loops(numbers: &[f32]) -> Vec<Voice> {
    let of = |[id, rest @ ..]: &[f32; 8]| {
        voices(rest).into_iter().map(move |voice| Voice { id: *id as u32, ..voice }).next()
    };
    numbers.as_chunks::<8>().0.iter().filter_map(of).collect()
}

/// Four numbers for each, as in [`das_client::News::notes`].
pub(crate) fn notes(numbers: &[f32]) -> Vec<Note> {
    let note = |[sound, loud, pitch, after]: &[f32; 4]| Note {
        sound: *sound as usize,
        loud: *loud,
        pitch: *pitch,
        after: *after,
    };
    numbers.as_chunks::<4>().0.iter().map(note).collect()
}

#[test]
fn sounds_arrive_as_the_page_said_them() {
    use das_client::{Heard, Page};
    let mut page = Page::default();
    page.load_sounds("sound door\ntone for 0.1\nsound wind loop\ntone for 1").unwrap();
    let heard = Heard { at: Some(Vec3::new(3.0, 0.0, -4.0)), dull: 0.5, ..Heard::default() };
    page.play("door", heard);
    page.keep_playing(7, "wind", heard);
    let news = page.news();
    let (once, on) = (voices(&news.plays), loops(&news.loops));
    assert_eq!((once.len(), on.len()), (1, 1));
    assert_eq!((once[0].id, once[0].sound, once[0].at, once[0].dull), (0, 0, Vec3::new(3.0, 0.0, -4.0), 0.5));
    assert_eq!((on[0].id, on[0].sound, on[0].at, on[0].pitch), (7, 1, Vec3::new(3.0, 0.0, -4.0), 1.0));
    // 5 m away, where it is half as loud.
    assert!((on[0].loud - 0.5).abs() < 0.01, "{:?}", on[0]);
    assert_eq!(notes(&[3.0, 0.5, 2.0, 0.25]), [Note { sound: 3, loud: 0.5, pitch: 2.0, after: 0.25 }]);
}
