use das_math::Vec3;
use das_sound::Sound;
use std::collections::BTreeMap;

/// Metres at which a sound is half as loud as right at the ear.
const NEAR: f32 = 5.0;
/// Quieter than this is not worth playing.
const FAINT: f32 = 0.004;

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
    pub fn from(at: Vec3) -> Self {
        Self { at: Some(at), ..Self::default() }
    }

    fn numbers(&self, sound: usize) -> [f32; 7] {
        let at = self.at.unwrap_or(Vec3::ZERO);
        let loud = self.loud * NEAR / (NEAR + at.length());
        [sound as f32, at.x, at.y, at.z, loud, self.pitch, self.dull]
    }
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
/// - `data-keep="volume"` on an input tells the game `volume=0.5`, now and at the next visit
#[derive(Default)]
pub struct Page {
    values: BTreeMap<String, String>,
    pub(crate) changed: Vec<(String, String)>,
    names: BTreeMap<String, (usize, f32)>,
    pub(crate) sounds: Vec<(Vec<f32>, bool)>,
    pub(crate) plays: Vec<f32>,
    pub(crate) loops: Vec<f32>,
    pub(crate) mouse_free: bool,
    pub(crate) echo: f32,
    turn: u32,
}

impl Page {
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

    /// How much the walls throw back, from 0 to 1.
    pub fn echo(&mut self, amount: f32) {
        self.echo = amount.clamp(0.0, 1.0);
    }

    /// Makes the sounds that a text describes. Call it once, when the game starts.
    pub fn load_sounds(&mut self, text: &str) -> Result<(), String> {
        for sound in Sound::read(text)? {
            self.names.insert(sound.name.clone(), (self.names.len(), sound.vary));
            self.sounds.push((sound.samples(), sound.loops));
        }
        Ok(())
    }

    /// Plays a sound once. A name that does not exist is a mistake in the game, and is said in the console.
    pub fn play(&mut self, name: &str, mut heard: Heard) {
        let Some((sound, vary)) = self.names.get(name).copied() else {
            debug_assert!(false, "there is no sound called \"{name}\"");
            return;
        };
        self.turn = self.turn.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        heard.pitch *= 1.0 + vary * ((self.turn >> 8) as f32 / 8_388_608.0 - 1.0);
        let numbers = heard.numbers(sound);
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
        let numbers = heard.numbers(sound);
        if numbers[4] > FAINT {
            self.loops.push(id as f32);
            self.loops.extend(numbers);
        }
    }

    /// The value that a name has now. For tests.
    pub fn value(&self, name: &str) -> &str {
        self.values.get(name).map_or("", String::as_str)
    }
}
