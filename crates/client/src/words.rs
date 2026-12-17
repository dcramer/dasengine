//! Other languages, as text. A game is written in English, and its English texts are the names of all others:
//!
//! ```text
//! language de Deutsch
//! Play
//!   Spielen
//! {1} of {2} wells
//!   {2} Quellen, davon {1} unsere
//! 1 points
//!   1 Punkt
//! ```
//!
//! `{1}` to `{9}` stand for whatever is there, such as a number or a name. A line without them comes first, which is how
//! one point gets its own word. Lines that start with `//` are for people.

use std::collections::{BTreeMap, BTreeSet};

/// One language.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Words {
    /// As browsers call it: `de`, or `pt-BR`.
    pub code: String,
    /// What those who speak it call it.
    pub name: String,
    whole: BTreeMap<String, String>,
    /// Texts with something in them, and what they are in this language.
    open: Vec<(Vec<Part>, Vec<Part>)>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Part {
    Text(String),
    Hole(usize),
}

/// Any number of spaces and line ends are one space, as in a page.
fn tidy(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn parts(text: &str) -> Vec<Part> {
    let (mut parts, mut rest) = (Vec::new(), text);
    while let Some(at) = rest.find('{') {
        let digit = rest[at + 1..].bytes().next().filter(|byte| (b'1'..=b'9').contains(byte));
        let Some(digit) = digit.filter(|_| rest[at + 2..].starts_with('}')) else { break };
        if at > 0 {
            parts.push(Part::Text(rest[..at].to_owned()));
        }
        parts.push(Part::Hole(usize::from(digit - b'0')));
        rest = &rest[at + 3..];
    }
    if !rest.is_empty() {
        parts.push(Part::Text(rest.to_owned()));
    }
    parts
}

fn holes(parts: &[Part]) -> BTreeSet<usize> {
    parts.iter().filter_map(|part| if let Part::Hole(which) = part { Some(*which) } else { None }).collect()
}

/// What is in the holes of a text, if it is this one.
fn matches<'a>(parts: &[Part], text: &'a str) -> Option<BTreeMap<usize, &'a str>> {
    let (mut found, mut rest) = (BTreeMap::new(), text);
    for (i, part) in parts.iter().enumerate() {
        match part {
            Part::Text(text) => rest = rest.strip_prefix(text.as_str())?,
            Part::Hole(which) => {
                let end = match parts.get(i + 1) {
                    Some(Part::Text(next)) if i + 2 == parts.len() => rest.strip_suffix(next.as_str())?.len(),
                    Some(Part::Text(next)) => rest.find(next.as_str())?,
                    _ => rest.len(),
                };
                if end == 0 {
                    return None;
                }
                found.insert(*which, &rest[..end]);
                rest = &rest[end..];
            }
        }
    }
    rest.is_empty().then_some(found)
}

impl Words {
    /// Reads any number of languages.
    ///
    /// # Errors
    /// If a line means nothing. It says which, and how to put it right.
    pub fn read(text: &str) -> Result<Vec<Self>, String> {
        let mut all: Vec<Self> = Vec::new();
        let mut waits: Option<(usize, String)> = None;
        let lonely = |(number, text): (usize, String)| {
            format!(
                "line {number}: \"{text}\" has no translation. Write it in the next line, after two spaces"
            )
        };
        for (number, line) in text.lines().enumerate().map(|(i, line)| (i + 1, line)) {
            let wrong = |what: &str| format!("line {number}: {what}\n  {line}");
            let clean = tidy(line);
            if clean.is_empty() || clean.starts_with("//") {
                continue;
            }
            if line.starts_with([' ', '\t']) {
                let (_, english) =
                    waits.take().ok_or_else(|| wrong("a translation comes after its English text"))?;
                let words =
                    all.last_mut().ok_or_else(|| wrong("first comes a line like: language de Deutsch"))?;
                let (from, to) = (parts(&english), parts(&clean));
                if let Some(which) = holes(&to).difference(&holes(&from)).next() {
                    return Err(wrong(&format!("{{{which}}} is not in the English text")));
                }
                let known = if holes(&from).is_empty() {
                    words.whole.insert(english.clone(), clean).is_some()
                } else if from.windows(2).any(|two| matches!(two, [Part::Hole(_), Part::Hole(_)])) {
                    return Err(wrong(
                        "between two holes there must be some text, or nobody knows where one ends",
                    ));
                } else {
                    let known = words.open.iter().any(|(known, _)| *known == from);
                    words.open.push((from, to));
                    known
                };
                if known {
                    return Err(wrong(&format!("\"{english}\" is there twice")));
                }
                continue;
            }
            if let Some(waits) = waits.take() {
                return Err(lonely(waits));
            }
            if let Some((code, name)) = clean.strip_prefix("language ").and_then(|rest| rest.split_once(' '))
            {
                all.push(Self { code: code.to_owned(), name: name.to_owned(), ..Self::default() });
            } else if all.is_empty() {
                return Err(wrong("first comes a line like: language de Deutsch"));
            } else {
                waits = Some((number, clean));
            }
        }
        match waits {
            Some(waits) => Err(lonely(waits)),
            None => Ok(all),
        }
    }

    /// A text in this language. `None` if it has none for it. What is in a hole is translated too, if it can be.
    pub fn say(&self, text: &str) -> Option<String> {
        let text = tidy(text);
        if let Some(whole) = self.whole.get(&text) {
            return Some(whole.clone());
        }
        self.open.iter().find_map(|(from, to)| {
            let found = matches(from, &text)?;
            let part = |part: &Part| match part {
                Part::Text(text) => text.clone(),
                Part::Hole(which) => {
                    #[cfg(fault = "numbers_change_places")]
                    let which = &(3 - *which);
                    let inside = found.get(which).copied().unwrap_or_default();
                    self.whole.get(inside).cloned().unwrap_or_else(|| inside.to_owned())
                }
            };
            Some(to.iter().map(part).collect())
        })
    }

    /// Those of some texts that this language does not have. For a test of your game.
    pub fn missing<'a>(&self, texts: impl IntoIterator<Item = &'a str>) -> Vec<&'a str> {
        texts
            .into_iter()
            .filter(|text| text.chars().any(char::is_alphabetic) && self.say(text).is_none())
            .collect()
    }
}

/// The texts that a page shows, without those that come from the game and those in parts with `translate="no"`.
pub fn texts_of(html: &str) -> Vec<&str> {
    let (mut texts, mut rest) = (Vec::new(), html);
    // Within one of these nothing is text.
    let mut inside: Option<&str> = None;
    while !rest.is_empty() {
        let (text, after) = rest.split_once('<').unwrap_or((rest, ""));
        if inside.is_none() && !text.trim().is_empty() {
            texts.push(text.trim());
        }
        let (tag, next) = after.split_once('>').unwrap_or((after, ""));
        let name = tag.split(|letter: char| letter.is_whitespace()).next().unwrap_or_default();
        match inside {
            Some(outer) if name.strip_prefix('/') == Some(outer) => inside = None,
            None if matches!(name, "style" | "script") || tag.contains("translate=\"no\"") => {
                inside = Some(name)
            }
            _ => {}
        }
        rest = next;
    }
    texts
}

/// The best of some languages for a browser that asks for `asked`, such as `de-AT`. `None` is English.
pub fn best<'a>(all: &'a [Words], asked: &str) -> Option<&'a Words> {
    let short = |code: &str| code.split('-').next().unwrap_or_default().to_ascii_lowercase();
    let same = all.iter().find(|words| words.code.eq_ignore_ascii_case(asked));
    same.or_else(|| all.iter().find(|words| short(&words.code) == short(asked)))
}

#[cfg(test)]
mod tests {
    use super::*;

    const GERMAN: &str = "// for tests\nlanguage de Deutsch\nPlay\n  Spielen\nIron\n  Eisen\n{1} of {2} wells\n  \
                          {2} Quellen, davon {1} unsere\n{1} points\n  {1} Punkte\n1 points\n  1 Punkt\nTake {1}\n  \
                          {1} nehmen\nlanguage pt-BR Português\nPlay\n  Jogar";

    #[test]
    fn texts_are_said_in_another_language() {
        let all = Words::read(GERMAN).unwrap();
        let say = |text: &str| all[0].say(text);
        assert_eq!(say("Play").as_deref(), Some("Spielen"));
        assert_eq!(say("  Play\n ").as_deref(), Some("Spielen"));
        assert_eq!(say("3 of 12 wells").as_deref(), Some("12 Quellen, davon 3 unsere"));
        assert_eq!(say("1 points").as_deref(), Some("1 Punkt"));
        assert_eq!(say("21 points").as_deref(), Some("21 Punkte"));
        assert_eq!(say("Take Iron").as_deref(), Some("Eisen nehmen"));
        assert_eq!(say(" points"), None);
        assert_eq!(all[0].missing(["Play", "Leave", "12 / 3", "{", "Take {x}"]), ["Leave"]);
    }

    #[test]
    fn a_browser_gets_the_nearest_language() {
        let all = Words::read(GERMAN).unwrap();
        let best = |asked| best(&all, asked).map(|words| words.code.as_str());
        assert_eq!(
            [best("de-AT"), best("pt-br"), best("pt"), best("en-US"), best("")],
            [Some("de"), Some("pt-BR"), Some("pt-BR"), None, None]
        );
    }

    #[test]
    fn a_page_gives_its_texts() {
        let html = "<style>.a > b { }</style><p>Hello <b data-text=\"x\"></b> you</p><i translate=\"no\">W</i>\n<p>End</p>";
        assert_eq!(texts_of(html), ["Hello", "you", "End"]);
        assert_eq!(texts_of("no tags <"), ["no tags"]);
    }

    #[test]
    fn mistakes_in_translations_are_explained() {
        for (text, says) in [
            ("Play\n  Spielen", "line 1: first comes a line like: language de"),
            ("language de Deutsch\nPlay\nStop\n  Halt", "line 2: \"Play\" has no translation"),
            ("language de Deutsch\nPlay", "has no translation"),
            ("language de Deutsch\n  Halt", "after its English text"),
            ("language de Deutsch\n{1} m\n  {2} m", "{2} is not in the English"),
            ("language de Deutsch\n{1}{2} m\n  {2} m", "between two holes"),
            ("language de Deutsch\nA\n  B\nA\n  C", "\"A\" is there twice"),
        ] {
            let problem = Words::read(text).unwrap_err();
            assert!(problem.contains(says), "{text:?} says: {problem}");
        }
    }
}
