//! Music as text, which follows how tense a game is.
//!
//! ```text
//! music station
//!   tempo 84
//!   chords Dm Dm Bb C                          one for each bar, again and again
//!   part low plays drone loud 0.4              the sound "drone", all the time
//!     steps 1
//!   part bass plays pluck loud 0.5 from 0.3    joins when the game is tense by 0.3
//!     steps 1 . 1 5 . 1 8? .                   a bar in eight steps
//!   part drum plays thud from 0.6
//!     steps x . . x . . x .
//! ```
//!
//! In `steps`, `.` is a rest and `x` plays the sound as it is. `1`, `3`, `5`, `7` and `8` are notes of the chord, and `c`
//! is the whole chord. A `?` after it means only sometimes. Further `steps` lines are for the bars after. `to` says from
//! when a part is silent again. Sounds that play notes should be made at 220 hertz, and `octave` moves them.

use das_math::{Random, mixed};
use std::collections::BTreeMap;

/// Seconds that notes are handed out ahead, so that a slow picture does not make them stumble.
const AHEAD: f64 = 0.3;
/// Over this much tension a part comes in.
const RAMP: f32 = 0.12;
/// The most that tension changes in a second.
const FOLLOWS: f32 = 0.3;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Step {
    notes: Notes,
    maybe: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Notes {
    Rest,
    Plain,
    /// 1, 3, 5, 7 or 8.
    One(u8),
    Chord,
}

#[derive(Clone, Debug, PartialEq)]
struct Part {
    sound: String,
    loud: f32,
    octave: i32,
    from: f32,
    to: f32,
    bars: Vec<Vec<Step>>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Chord {
    /// Half tones over A.
    root: i32,
    third: i32,
    seventh: i32,
}

/// One piece.
#[derive(Clone, Debug, PartialEq)]
pub struct Piece {
    pub name: String,
    /// Beats in a minute. A bar has four.
    tempo: f32,
    chords: Vec<Chord>,
    parts: Vec<Part>,
}

/// A note to play.
#[derive(Clone, Debug, PartialEq)]
pub struct Note {
    /// The name of a sound.
    pub sound: String,
    /// How many times as fast to play it.
    pub pitch: f32,
    pub loud: f32,
    /// Seconds from now.
    pub after: f64,
}

fn chord(word: &str) -> Result<Chord, String> {
    let wrong = || format!("{word} is no chord. Write one like D, Dm, F#m, Bb, G7 or Em7");
    let mut letters = word.chars();
    let mut root = match letters.next() {
        Some('A') => 0,
        Some('B') => 2,
        Some('C') => 3,
        Some('D') => 5,
        Some('E') => 7,
        Some('F') => 8,
        Some('G') => 10,
        _ => return Err(wrong()),
    };
    let mut rest = letters.as_str();
    if let Some(after) = rest.strip_prefix('#') {
        (root, rest) = (root + 1, after);
    } else if let Some(after) = rest.strip_prefix('b') {
        (root, rest) = (root - 1, after);
    }
    let (third, seventh) = match rest {
        "" => (4, 11),
        "m" | "m7" => (3, 10),
        "7" => (4, 10),
        _ => return Err(wrong()),
    };
    // From the E below, so that no chord is far from the next.
    Ok(Chord { root: if root > 6 { root - 12 } else { root }, third, seventh })
}

fn step(word: &str) -> Result<Step, String> {
    let (plain, maybe) = word.strip_suffix('?').map_or((word, false), |plain| (plain, true));
    let notes = match plain {
        "." => Notes::Rest,
        "x" => Notes::Plain,
        "c" => Notes::Chord,
        "1" | "3" | "5" | "7" | "8" => Notes::One(plain.as_bytes()[0] - b'0'),
        _ => return Err(format!("{word} is no step. There is . x c 1 3 5 7 8, and ? after one")),
    };
    Ok(Step { notes, maybe })
}

fn part(words: &[&str]) -> Result<Part, String> {
    let [_, "plays", sound, rest @ ..] = words else {
        return Err(
            "write: part NAME plays SOUND, and then loud, octave, from or to with a number".to_owned()
        );
    };
    let mut part =
        Part { sound: (*sound).to_owned(), loud: 0.5, octave: 0, from: 0.0, to: 2.0, bars: Vec::new() };
    let (pairs, left) = rest.as_chunks::<2>();
    if !left.is_empty() {
        return Err(format!("{} needs a number after it", left[0]));
    }
    for [key, word] in pairs {
        let number = |low: f32, high: f32| {
            let number = word.parse::<f32>().ok().filter(|number| (low..=high).contains(number));
            number.ok_or_else(|| format!("{key} is {word}, and should be a number from {low} to {high}"))
        };
        match *key {
            "loud" => part.loud = number(0.0, 2.0)?,
            "octave" => part.octave = number(-3.0, 3.0)? as i32,
            "from" => part.from = number(0.0, 1.0)?,
            "to" => part.to = number(0.0, 1.0)?,
            _ => return Err(format!("{key} is nothing known. There is loud, octave, from and to")),
        }
    }
    Ok(part)
}

impl Piece {
    /// Reads any number of pieces.
    ///
    /// # Errors
    /// If a line means nothing. It says which, and how to put it right.
    pub fn read(text: &str) -> Result<Vec<Self>, String> {
        let mut pieces: Vec<Self> = Vec::new();
        for (number, line) in text.lines().enumerate() {
            let line = line.split("//").next().unwrap_or_default().trim();
            let words: Vec<&str> = line.split_whitespace().collect();
            let wrong = |what: String| format!("line {}: {what}\n  {line}", number + 1);
            if let ["music", name] = words[..] {
                if pieces.iter().any(|piece| piece.name == name) {
                    return Err(wrong(format!("there are two pieces called \"{name}\"")));
                }
                pieces.push(Self {
                    name: name.to_owned(),
                    tempo: 90.0,
                    chords: Vec::new(),
                    parts: Vec::new(),
                });
                continue;
            }
            let Some((first, rest)) = words.split_first() else { continue };
            let Some(piece) = pieces.last_mut() else {
                return Err(wrong("first comes a line with music and a name".to_owned()));
            };
            match *first {
                "tempo" => {
                    let tempo = rest.first().and_then(|word| word.parse::<f32>().ok());
                    let tempo = tempo.filter(|tempo| (20.0..=300.0).contains(tempo));
                    piece.tempo = tempo.ok_or_else(|| {
                        wrong("after tempo come beats in a minute, from 20 to 300".to_owned())
                    })?;
                }
                "chords" => {
                    let chords: Result<Vec<_>, _> = rest.iter().map(|word| chord(word)).collect();
                    piece.chords.extend(chords.map_err(wrong)?);
                }
                "part" => piece.parts.push(part(rest).map_err(wrong)?),
                "steps" => {
                    let steps: Result<Vec<_>, _> = rest.iter().map(|word| step(word)).collect();
                    let steps = steps.map_err(wrong)?;
                    let part = piece.parts.last_mut();
                    let part = part.filter(|_| (1..=64).contains(&steps.len()));
                    let part =
                        part.ok_or_else(|| wrong("steps come after a part, 1 to 64 of them".to_owned()))?;
                    part.bars.push(steps);
                }
                _ => {
                    return Err(wrong(format!(
                        "{first} is nothing known. There is music, tempo, chords, part and steps"
                    )));
                }
            }
        }
        for piece in &pieces {
            let name = &piece.name;
            if piece.chords.is_empty() {
                return Err(format!(
                    "the music \"{name}\" has no chords. Add a line such as: chords Dm Bb F C"
                ));
            }
            if let Some(part) = piece.parts.iter().find(|part| part.bars.is_empty()) {
                return Err(format!("a part of \"{name}\" that plays {} has no steps", part.sound));
            }
        }
        Ok(pieces)
    }

    /// The names of all sounds that it needs.
    pub fn sounds(&self) -> impl Iterator<Item = &str> {
        self.parts.iter().map(|part| part.sound.as_str())
    }

    fn bar(&self) -> f64 {
        240.0 / f64::from(self.tempo)
    }
}

/// Plays pieces, one after the other.
#[derive(Clone, Debug, Default)]
pub struct Music {
    pieces: BTreeMap<String, Piece>,
    /// What plays, and when its first bar began.
    now: Option<(String, f64)>,
    /// What the game wants to hear.
    wants: Option<String>,
    /// Everything before this has been handed out.
    until: f64,
    tense: f32,
    last: f64,
}

impl Music {
    pub fn new(pieces: Vec<Piece>) -> Self {
        let pieces = pieces.into_iter().map(|piece| (piece.name.clone(), piece)).collect();
        Self { pieces, ..Self::default() }
    }

    /// Goes on with this piece from the next bar, or ends there with `None`. Call it as often as you like.
    pub fn play(&mut self, name: Option<&str>) {
        debug_assert!(
            name.is_none_or(|name| self.pieces.contains_key(name)),
            "there is no music \"{name:?}\""
        );
        if self.wants.as_deref() != name {
            self.wants = name.map(str::to_owned);
        }
    }

    /// The notes that start soon. Call it in every picture. `tense` is from 0 to 1, and the music follows it slowly.
    pub fn notes(&mut self, now: f64, tense: f32) -> Vec<Note> {
        let passed = (now - self.last).clamp(0.0, 1.0) as f32;
        self.last = now;
        let tense = if tense.is_finite() { tense.clamp(0.0, 1.0) } else { 0.0 };
        self.tense += (tense - self.tense).clamp(-FOLLOWS * passed, FOLLOWS * passed);
        // A page that slept does not play everything that it missed.
        #[cfg(not(fault = "music_catches_up"))]
        if self.until < now || self.until > now + AHEAD * 2.0 {
            self.until = now;
        }
        let (mut notes, end) = (Vec::new(), now + AHEAD);
        while self.until < end {
            let mut until = end;
            if let Some((name, began)) = self.now.clone() {
                let piece = self.pieces.get(&name);
                let bar = piece.map_or(1.0, Piece::bar);
                if self.wants.as_ref() != Some(&name) {
                    // Only up to the next bar, with a little less so that its first note is not played.
                    let next = began + ((self.until - began) / bar - 1e-6).ceil() * bar;
                    if next <= self.until + 1e-6 {
                        self.now = None;
                        continue;
                    }
                    until = until.min(next);
                }
                if let Some(piece) = piece {
                    self.add(piece, began, now, until, &mut notes);
                }
            } else if let Some(name) = self.wants.clone().filter(|name| self.pieces.contains_key(name)) {
                self.now = Some((name, self.until));
                continue;
            }
            self.until = until;
        }
        notes
    }

    /// All notes of a piece from where we are up to a time.
    fn add(&self, piece: &Piece, began: f64, now: f64, until: f64, notes: &mut Vec<Note>) {
        let bar = piece.bar();
        for (index, part) in piece.parts.iter().enumerate() {
            let comes =
                ((self.tense - part.from) / RAMP + if part.from <= 0.0 { 1.0 } else { 0.0 }).clamp(0.0, 1.0);
            let goes = ((part.to - self.tense) / RAMP).clamp(0.0, 1.0);
            let loud = part.loud * comes * goes;
            if loud < 1e-3 {
                continue;
            }
            // Bars can have different numbers of steps, so each is looked at by itself.
            let first = ((self.until - began) / bar).floor().max(0.0) as u64;
            let last = ((until - began) / bar).ceil().max(0.0) as u64;
            for number in first..last {
                let steps = &part.bars[(number % part.bars.len() as u64) as usize];
                let chord = piece.chords[(number % piece.chords.len() as u64) as usize];
                for (i, step) in steps.iter().enumerate() {
                    let at = began + (number as f64 + i as f64 / steps.len() as f64) * bar;
                    // A hair of room, or rounding would play a note twice or not at all.
                    if at < self.until - 1e-6 || at >= until - 1e-6 {
                        continue;
                    }
                    let mut random = Random::new(mixed(number * 64 + i as u64, index as u64));
                    if step.maybe && !random.chance(0.6) {
                        continue;
                    }
                    let mut add = |half_tones: Option<i32>, loud: f32| {
                        let pitch = half_tones
                            .map_or(1.0, |up| das_math::exp(up as f32 * std::f32::consts::LN_2 / 12.0));
                        // Nobody hits every note equally hard.
                        let loud = loud * random.between(0.85, 1.0);
                        notes.push(Note {
                            sound: part.sound.clone(),
                            pitch,
                            loud,
                            after: (at - now).max(0.0),
                        });
                    };
                    let root = chord.root + part.octave * 12;
                    match step.notes {
                        Notes::Rest => {}
                        Notes::Plain => add(None, loud),
                        Notes::One(which) => {
                            let up = [0, 0, 0, chord.third, 0, 7, 0, chord.seventh, 12][usize::from(which)];
                            add(Some(root + up), loud);
                        }
                        Notes::Chord => {
                            for up in [0, chord.third, 7] {
                                add(Some(root + up), loud * 0.6);
                            }
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What instruments are made at.
    const BASE: f32 = 220.0;

    const TWO: &str = "music calm\ntempo 120\nchords Am F\npart pad plays pad\nsteps c\npart bass plays pluck from 0.5\n\
                       steps 1 . 5 8\nmusic loud // quick\ntempo 240\nchords Dm\npart drum plays thud\nsteps x x";

    /// Everything that is played, with the time of each note, at an uneven number of pictures a second.
    fn listen(music: &mut Music, from: f64, seconds: f64, tense: f32) -> Vec<(f64, Note)> {
        let (mut now, mut all, mut i) = (from, Vec::new(), 0_u32);
        while now < from + seconds {
            all.extend(music.notes(now, tense).into_iter().map(|note| (now + note.after, note)));
            i += 1;
            now += if i.is_multiple_of(7) { 0.11 } else { 0.0165 };
        }
        all
    }

    #[test]
    fn notes_come_in_time_and_once_however_slow_the_pictures_are() {
        let mut music = Music::new(Piece::read(TWO).unwrap());
        music.play(Some("calm"));
        let all = listen(&mut music, 100.0, 7.9, 0.0);
        // Two seconds for a bar: a chord of three notes in each of four bars, and nothing else while it is calm.
        let times: Vec<f64> = all.iter().map(|(at, _)| at - 100.0).collect();
        assert!(
            times
                .iter()
                .zip([0, 0, 0, 2, 2, 2, 4, 4, 4, 6, 6, 6, 8, 8, 8])
                .all(|(a, b)| (a - f64::from(b)).abs() < 1e-6)
        );
        assert!((12..=15).contains(&all.len()), "{times:?}");
        let pitches: Vec<f32> = all[..6].iter().map(|(_, note)| note.pitch * BASE).collect();
        for (is, wanted) in pitches.iter().zip([220.0, 261.63, 329.63, 174.61, 220.0, 261.63]) {
            assert!((is - wanted).abs() < 0.2, "{pitches:?}");
        }
        // Tense, the bass joins, but not at once.
        let bass = listen(&mut music, 108.0, 8.0, 1.0);
        let bass: Vec<f64> =
            bass.iter().filter(|(_, note)| note.sound == "pluck").map(|(at, _)| *at).collect();
        assert!(bass[0] > 109.0 && bass.len() >= 9 && bass.is_sorted(), "{bass:?}");
        assert!(bass.windows(2).all(|two| two[1] - two[0] > 0.4), "{bass:?}");
        // A page that slept for an hour goes on from there.
        assert!(music.notes(4000.0, 1.0).len() < 9);
    }

    #[test]
    fn another_piece_starts_with_the_next_bar() {
        let mut music = Music::new(Piece::read(TWO).unwrap());
        music.play(Some("calm"));
        listen(&mut music, 0.0, 2.5, 0.0);
        music.play(Some("loud"));
        let all = listen(&mut music, 2.5, 3.0, 0.0);
        let first = all.iter().find(|(_, note)| note.sound == "thud").unwrap();
        assert!((first.0 - 4.0).abs() < 1e-6 && all.iter().all(|(_, note)| note.sound == "thud"), "{all:?}");
        music.play(None);
        listen(&mut music, 5.5, 2.0, 0.0);
        assert!(listen(&mut music, 7.5, 3.0, 0.0).is_empty());
    }

    #[test]
    fn text_with_mistakes_says_what_to_write() {
        let head = "music a\nchords C\n";
        for (text, says) in [
            ("tempo 90".to_owned(), "first comes a line with music"),
            ("music a\nchords H".to_owned(), "line 2: H is no chord"),
            ("music a\ntempo 9000".to_owned(), "from 20 to 300"),
            ("music a\ntempo 90".to_owned(), "has no chords"),
            (format!("{head}part b plays c loud"), "loud needs a number"),
            (format!("{head}part b plays c"), "has no steps"),
            (format!("{head}part b plays c\nsteps 1 2"), "2 is no step"),
            (format!("{head}part b"), "write: part NAME plays SOUND"),
            (format!("{head}steps 1"), "steps come after a part"),
            (format!("{head}music a"), "two pieces"),
        ] {
            let problem = Piece::read(&text).unwrap_err();
            assert!(problem.contains(says), "{text:?} says: {problem}");
        }
    }
}
