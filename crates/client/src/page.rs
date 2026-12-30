use crate::mix::Mix;
use das_math::Vec3;
pub use das_sound::Room;
use das_sound::{Music, Piece, Sound};
use std::{collections::BTreeMap, mem::take, sync::Arc};

/// Quieter than this is not worth playing.
const FAINT: f32 = 0.004;
/// Captions only tell of what one would really notice.
const READABLE: f32 = 0.06;
const MOST_CAPTIONS: usize = 5;
/// Seconds.
const CAPTIONS_LAST: f64 = 1.8;

/// How a sound reaches the ear.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Heard {
    /// Where it comes from, seen from the eye and along the eye's own axes. `None` is in your own head.
    pub at: Option<Vec3>,
    /// 1 is as loud as its text says.
    pub loud: f32,
    /// 2 is an octave higher.
    pub pitch: f32,
    /// How much is lost behind walls, from 0 to 1.
    pub dull: f32,
}

impl Default for Heard {
    fn default() -> Self {
        Self { at: None, loud: 1.0, pitch: 1.0, dull: 0.0 }
    }
}

impl Heard {
    /// Metres at which a sound is half as loud as right at the ear.
    pub const NEAR: f32 = 5.0;

    pub fn from(at: Vec3) -> Self {
        Self { at: Some(at), ..Self::default() }
    }

    fn numbers(&self, sound: usize) -> [f32; 7] {
        let at = self.at.unwrap_or(Vec3::ZERO);
        let loud = self.loud * Self::NEAR / (Self::NEAR + at.length());
        [sound as f32, at.x, at.y, at.z, loud, self.pitch, self.dull]
    }
}

/// One take of a sound, which another thread has to make. See [`Page::take_sounds`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Take {
    /// That of the sound, as in [`News`].
    pub number: usize,
    pub take: usize,
    pub name: String,
    /// All sounds of that text.
    pub text: Arc<str>,
    /// Recordings that it needs, by name.
    pub clips: Vec<String>,
}

/// What changed for whoever shows the words and plays the sounds, since they last asked. See [`Page::news`].
#[derive(Clone, Debug, Default, PartialEq)]
pub struct News {
    /// Names with their new values, in the order in which they changed.
    pub values: Vec<(String, String)>,
    /// Seven numbers for each sound that begins: which one, where from along the eye's axes (3), how loud at the ear, how
    /// high, and how dull.
    pub plays: Vec<f32>,
    /// Four numbers for each note: sound, loudness, pitch, and seconds from now.
    pub notes: Vec<f32>,
    /// Eight numbers for each sound that goes on: which place it is, and then the same seven. What is not here any more ends.
    pub loops: Vec<f32>,
    /// The mouse belongs to a menu, and does not turn the head.
    pub mouse_free: bool,
    /// How much of each [`Echo`](das_sound::Echo) is heard.
    pub room: [f32; 4],
}

/// The page around the picture: words and bars, menus, and sound.
///
/// What it looks like is HTML and CSS in the game's `client/page/page.html`. The game only gives values names:
///
/// - `data-text="ammo"` shows the value as text
/// - `data-show="dead"` is there while the value is anything but empty or 0, and `data-show="menu=shop"` while it
///   is `shop`
/// - `data-mark="mood"` puts the value into `data-is`, for CSS such as `[data-is="hurt"]`
/// - `data-style="--health:health"` puts it into a CSS property
/// - `data-list="board"` repeats its `<template>` for each row, where `data-field="1"`, `data-field-mark="1"` and
///   `data-field-style="--x:1"` take the second value of the row
/// - `data-do="buy 4"` on a button tells the game `buy 4`
/// - `data-do="invite"` on a button copies a link that brings friends to the same world. Put `data-show="invitation"`
///   around it: there is one when the server runs several worlds
/// - `data-do="forget-me"` on a button deletes everything that is kept about the player, here and on the server, once
///   they have clicked it twice. The engine does that, and the game hears nothing. After the first click the button
///   says what `data-sure` says, and has `data-is="sure"`
/// - `data-least-age="13"` on a part of the page with two inputs, named `month` and `year`, and a button with
///   `data-do="my-age"`: asks when they were born before anything is sent, and lets nobody in who may be younger. The part
///   gets `data-is="too-young"` for them. Only yes or no is kept, and only in the browser. Do not say what the limit is,
///   or people type what they need to
/// - `data-list="keys"` lists what the game's [`Action`](crate::Action)s are called (0), their keys (1), and what a button
///   must say to change them (2, for `data-field-do`). Field 3 is `waits` while the next key will be taken.
///   `data-do="keys-reset"` brings the game's own keys back. The browser keeps what was chosen
/// - `data-text="key jump"` is the key that does `jump` for the hands that play now
/// - `data-hold="jump"` on a part of the page does `jump` for as long as a finger or the mouse is on it. The page has
///   `data-hands="keys"`, `"pad"` or `"touch"`, so that CSS can show such buttons only on a touch screen
/// - `data-keep="volume"` on an input tells the game `volume=0.5`, now and at the next visit. A checkbox says 1 or 0.
///   `volume` and `music` are how loud everything and the music are, without the game doing anything. CSS knows all of
///   them, as `--kept-NAME` and as `[data-kept-NAME="1"]` on the page's root: that is all that a choice of text size or
///   colours needs
/// - `data-list="languages"` lists the languages of the game, if it has more than English: the code (0), the name (1), and
///   what a button must say to choose it (2, for `data-field-do`). Field 3 is `now` for the one that is spoken. All texts
///   of the page and all values it shows are said in that language. Put `translate="no"` on what holds names
/// - `data-list="captions"` lists what sounds can be heard now (0), and whether they come from the `left` or the `right`
///   (1), for those sounds whose text has a line with `says`
#[derive(Default)]
pub struct Page {
    values: BTreeMap<String, String>,
    changed: Vec<(String, String)>,
    names: BTreeMap<String, (usize, f32)>,
    /// How loud each sound is at its ear, by its text.
    strong: Vec<f32>,
    mix: Mix,
    sounds: Vec<Take>,
    clips: Option<String>,
    plays: Vec<f32>,
    /// Four numbers for each note: sound, loudness, pitch, and seconds from now.
    notes: Vec<f32>,
    music: Option<Music>,
    /// What sounds say, by their number.
    says: Vec<String>,
    /// What was heard lately: the sound, where from, and when.
    captions: Vec<(usize, &'static str, f64)>,
    now: f64,
    loops: Vec<f32>,
    mouse_free: bool,
    /// Other languages, as their text. The page thread reads it again.
    words: String,
    room: Room,
    turn: u32,
    interactive: bool,
}

impl Page {
    /// One that a person sits at. [`Page::default`] is for tests and tools, where nobody could click a title screen away.
    pub fn interactive() -> Self {
        Self { interactive: true, ..Self::default() }
    }

    /// Whether a person sits at it, in a browser or at a window. Ask it in [`View::start`](crate::View::start).
    pub fn is_interactive(&self) -> bool {
        self.interactive
    }

    /// What changed since the last time. For whoever shows the page, after every picture.
    pub fn news(&mut self) -> News {
        News {
            values: take(&mut self.changed),
            plays: take(&mut self.plays),
            notes: take(&mut self.notes),
            loops: take(&mut self.loops),
            mouse_free: self.mouse_free,
            room: self.room.mix(),
        }
    }

    /// The sounds that have to be made, the most urgent first. Once, after the game has started.
    pub fn take_sounds(&mut self) -> Vec<Take> {
        take(&mut self.sounds)
    }

    /// The name of the file of recordings that they need, if there is one.
    pub fn take_clips(&mut self) -> Option<String> {
        self.clips.take()
    }

    /// The other languages of the game, for [`Words::read`](crate::Words::read).
    pub fn take_words(&mut self) -> String {
        take(&mut self.words)
    }

    /// Tells the page about the keys, if anything about them changed.
    pub fn show_keys(&mut self, keys: &crate::Keys, pad: bool) {
        self.list("keys", keys.rows());
        for action in keys.actions() {
            self.set(&format!("key {}", action.name), keys.hint(action, pad));
        }
        self.set("keys-wait", keys.waits.unwrap_or_default());
        self.set("keys-kept", keys.kept());
    }

    /// Gives a value to a name in the page. Costs nothing if it already has it.
    pub fn set(&mut self, name: &str, value: impl Into<String>) {
        let value = value.into();
        if self.values.get(name) != Some(&value) {
            self.values.insert(name.to_owned(), value.clone());
            self.changed.push((name.to_owned(), value));
        }
    }

    /// Whether something is there.
    pub fn show(&mut self, name: &str, there: bool) {
        self.set(name, if there { "1" } else { "" });
    }

    /// A list for `data-list`. Each row is a few values.
    pub fn list<const N: usize>(&mut self, name: &str, rows: impl IntoIterator<Item = [String; N]>) {
        let clean = |value: String| value.replace(['\t', '\n'], " ");
        let rows: Vec<_> = rows.into_iter().map(|row| row.map(clean).join("\t")).collect();
        self.set(name, rows.join("\n"));
    }

    /// Frees the mouse for menus and maps. Otherwise it turns the head.
    pub fn free_mouse(&mut self, free: bool) {
        self.mouse_free = free;
    }

    /// What is around the ear, which decides how it echoes. `das_ears` measures it.
    pub fn room(&mut self, room: Room) {
        self.room = room;
    }

    /// Makes the sounds that a text describes. Call it once, when the game starts.
    pub fn load_sounds(&mut self, text: &str) -> Result<(), String> {
        let all: Arc<str> = text.into();
        for sound in Sound::read(text)? {
            let number = self.names.len();
            self.names.insert(sound.name.clone(), (number, sound.vary));
            self.says.push(sound.says.clone());
            self.strong.push(sound.layers.iter().map(|layer| layer.loud).fold(0.0, f32::max));
            self.sounds.extend((0..sound.takes()).map(|take| Take {
                number,
                take,
                name: sound.name.clone(),
                text: all.clone(),
                clips: sound.clips.clone(),
            }));
        }
        // One take of everything first, so that there is something to hear soon.
        self.sounds.sort_by_key(|take| (take.take, take.number));
        Ok(())
    }

    /// A file of recordings, which `cargo das import` made: `client/assets/NAME.clips` of the game. Sounds with a `recorded`
    /// layer can be heard once it has arrived.
    pub fn load_clips(&mut self, name: &str) {
        self.clips = Some(name.to_owned());
    }

    /// The file of recordings that the game asked for, and the names that its sounds want from there.
    pub fn wanted_clips(&self) -> (Option<&str>, Vec<&str>) {
        let names = self.sounds.iter().flat_map(|take| &take.clips).map(String::as_str);
        (self.clips.as_deref(), names.collect())
    }

    /// Reads the music of a game. Load its sounds first.
    ///
    /// # Errors
    /// If a line means nothing, or if a part plays a sound that is not there.
    pub fn load_music(&mut self, text: &str) -> Result<(), String> {
        let pieces = Piece::read(text)?;
        for piece in &pieces {
            if let Some(missing) = piece.sounds().find(|sound| !self.names.contains_key(*sound)) {
                return Err(format!(
                    "the music \"{}\" plays {missing}, and there is no such sound",
                    piece.name
                ));
            }
        }
        self.music = Some(Music::new(pieces));
        Ok(())
    }

    /// Reads other languages. The page then speaks the browser's, or the one that the player chose.
    ///
    /// # Errors
    /// If a line means nothing. It says which.
    pub fn load_words(&mut self, text: &str) -> Result<(), String> {
        let before = crate::Words::read(&self.words)?;
        if let Some(twice) =
            crate::Words::read(text)?.iter().find(|new| before.iter().any(|old| old.code == new.code))
        {
            return Err(format!("the language {} is there twice", twice.code));
        }
        self.words += text;
        self.words += "\n";
        Ok(())
    }

    /// What sounds say, and what is in captions. For a test that nothing lacks a translation.
    pub fn sayings(&self) -> impl Iterator<Item = &str> {
        self.says.iter().map(String::as_str)
    }

    /// Goes on with this music from its next bar, or ends it with `None`. Call it in every picture. `tense` is from 0
    /// to 1, and brings in the parts that play from there. The player's `data-keep="music"` says how loud it is.
    pub fn play_music(&mut self, name: Option<&str>, tense: f32, now: f64) {
        let Some(music) = &mut self.music else { return };
        music.play(name);
        for note in music.notes(now, tense) {
            if let Some((sound, _)) = self.names.get(&note.sound) {
                let loud = note.loud * self.mix.leaves(note.loud * self.strong[*sound]);
                self.notes.extend([*sound as f32, loud, note.pitch, note.after as f32]);
            }
        }
    }

    /// Remembers a sound for those who read it.
    fn hear(&mut self, sound: usize, heard: &Heard, loud: f32) {
        if loud < READABLE || self.says[sound].is_empty() {
            return;
        }
        let at = heard.at.unwrap_or(Vec3::ZERO);
        let side = at.x / at.length().max(1e-3);
        // Something right here has no side.
        let side = if at.length() < 1.0 || side.abs() < 0.4 {
            ""
        } else if side < 0.0 {
            "left"
        } else {
            "right"
        };
        self.captions.retain(|(known, ..)| *known != sound);
        self.captions.push((sound, side, self.now));
        if self.captions.len() > MOST_CAPTIONS {
            self.captions.remove(0);
        }
    }

    /// After every picture.
    pub(crate) fn finish(&mut self, now: f64) {
        self.mix.wait(now - self.now);
        self.now = now;
        self.captions.retain(|(.., when)| (0.0..CAPTIONS_LAST).contains(&(now - when)));
        let rows: Vec<_> = self
            .captions
            .iter()
            .map(|(sound, side, _)| [self.says[*sound].clone(), (*side).to_owned()])
            .collect();
        self.list("captions", rows);
    }

    /// Plays a sound once. A name that does not exist is a mistake in the game, and is said in the console.
    pub fn play(&mut self, name: &str, mut heard: Heard) {
        let Some((sound, vary)) = self.names.get(name).copied() else {
            debug_assert!(false, "there is no sound called \"{name}\"");
            return;
        };
        self.turn = self.turn.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        heard.pitch *= 1.0 + vary * ((self.turn >> 8) as f32 / 8_388_608.0 - 1.0);
        let mut numbers = heard.numbers(sound);
        self.hear(sound, &heard, numbers[4]);
        let strong = numbers[4] * self.strong[sound];
        self.mix.hear(strong);
        numbers[4] *= self.mix.leaves(strong);
        if numbers[4] > FAINT {
            self.plays.extend(numbers);
        }
    }

    /// Keeps a looping sound going in this picture. It stops when a picture does not ask for it. `id` tells the
    /// same sound at two places apart.
    pub fn keep_playing(&mut self, id: u32, name: &str, heard: Heard) {
        let Some((sound, _)) = self.names.get(name).copied() else {
            debug_assert!(false, "there is no sound called \"{name}\"");
            return;
        };
        let mut numbers = heard.numbers(sound);
        self.hear(sound, &heard, numbers[4]);
        numbers[4] *= self.mix.leaves(numbers[4] * self.strong[sound]);
        if numbers[4] > FAINT {
            self.loops.push(id as f32);
            self.loops.extend(numbers);
        }
    }

    /// All sounds that were played since the last time, and how loud each was at most. For tests.
    pub fn heard(&mut self) -> BTreeMap<String, f32> {
        let loops = self.loops.as_chunks::<8>().0.iter().map(|one| (one[1], one[5]));
        let plays = self.plays.as_chunks::<7>().0.iter().map(|one| (one[0], one[4]));
        let mut all = BTreeMap::new();
        for (sound, loud) in loops.chain(plays) {
            let name = self.names.iter().find(|(_, (number, _))| *number == sound as usize);
            let most = all.entry(name.map_or_else(String::new, |(name, _)| name.clone())).or_insert(0.0_f32);
            *most = most.max(loud);
        }
        self.loops.clear();
        self.plays.clear();
        all
    }

    /// The value that a name has now. For tests.
    pub fn value(&self, name: &str) -> &str {
        self.values.get(name).map_or("", String::as_str)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whoever_shows_the_page_hears_everything_once() {
        let mut page = Page::interactive();
        assert!(page.is_interactive() && !Page::default().is_interactive());
        page.load_sounds(SOUNDS).unwrap();
        page.load_words("language de Deutsch\nPlay\n  Spielen").unwrap();
        let sounds = page.take_sounds();
        assert!(sounds.iter().any(|take| take.name == "door") && page.take_sounds().is_empty());
        assert!(page.take_words().contains("Spielen") && page.take_words().is_empty());
        page.set("ammo", "5");
        page.set("ammo", "4");
        page.free_mouse(true);
        page.play("door", Heard::default());
        page.keep_playing(1, "wind", Heard::default());
        let news = page.news();
        assert_eq!(news.values, [("ammo", "5"), ("ammo", "4")].map(|(a, b)| (a.to_owned(), b.to_owned())));
        assert_eq!((news.plays.len(), news.loops.len(), news.mouse_free), (7, 8, true));
        // The mouse stays free until the game says otherwise, and all else was told.
        assert_eq!(page.news(), News { mouse_free: true, room: news.room, ..News::default() });
    }

    const SOUNDS: &str =
        "sound door\nsays A door opens\ntone for 0.1\nsound wind loop\ntone for 1\nsound pluck\ntone for 0.2";

    #[test]
    fn captions_say_what_is_heard_and_from_which_side() {
        let mut page = Page::default();
        page.load_sounds(SOUNDS).unwrap();
        page.finish(10.0);
        page.play("door", Heard::from(Vec3::new(-6.0, 0.0, -1.0)));
        page.keep_playing(1, "wind", Heard::default());
        page.finish(10.1);
        assert_eq!(page.value("captions"), "A door opens\tleft");
        // The same again is one line, now with the newer side.
        page.play("door", Heard::from(Vec3::new(4.0, 0.0, -1.0)));
        page.finish(10.2);
        assert_eq!(page.value("captions"), "A door opens\tright");
        page.finish(13.0);
        assert_eq!(page.value("captions"), "");
        // Too far away to notice.
        page.play("door", Heard::from(Vec3::new(900.0, 0.0, 0.0)));
        page.finish(13.1);
        assert_eq!(page.value("captions"), "");
    }

    #[test]
    fn music_needs_its_sounds_and_hands_out_notes() {
        let mut page = Page::default();
        page.load_sounds(SOUNDS).unwrap();
        let problem = page.load_music("music a\nchords C\npart b plays harp\nsteps 1").unwrap_err();
        assert!(problem.contains("plays harp, and there is no such sound"), "{problem}");
        page.load_music("music a\nchords C\npart b plays pluck\nsteps 1").unwrap();
        page.play_music(Some("a"), 0.0, 5.0);
        assert_eq!((page.notes.len(), page.notes[0]), (4, 2.0));
    }
}
