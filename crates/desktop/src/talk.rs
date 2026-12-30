//! The program's half of the talk with a page. The other half is `page/bridge.js`. Nothing here knows what shows the page, so
//! all of it is tested without one.

use crate::ui::Touch;
use das_client::{Words, best};
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::Write,
};

/// Between the parts of what the page says at its start, and between the members of one part.
const PART: char = '\u{1f}';
const MEMBER: char = '\u{1e}';

/// Everything the page was told, what still has to go to it, and what came from it.
#[derive(Debug, Default)]
pub struct Talk {
    /// Values, to say them again after another language or a new page.
    last: BTreeMap<String, String>,
    languages: Vec<Words>,
    /// What the player chose, and what the system speaks.
    chosen: String,
    system: String,
    /// What the page has: values that are lists, and its own English texts. None until it is there.
    page: Option<(BTreeSet<String>, Vec<String>)>,
    through: bool,
    /// Orders for the page, in the text of its language.
    waits: String,
    /// What the player clicked, and what they pressed while the page had the keys.
    pub commands: Vec<String>,
    pub touches: Vec<Touch>,
    pub problems: Vec<String>,
}

/// A text as it is written in a script, with its quotes. Also right within a page, and in every line of a script.
fn quoted(text: &str, to: &mut String) {
    to.push('"');
    for letter in text.chars() {
        match letter {
            '"' => to.push_str("\\\""),
            '\\' => to.push_str("\\\\"),
            '\n' => to.push_str("\\n"),
            '\t' => to.push_str("\\t"),
            #[cfg(not(fault = "a_text_ends_the_script"))]
            '<' | '\u{2028}' | '\u{2029}' | '\0'..='\u{1f}' => _ = write!(to, "\\u{:04x}", letter as u32),
            _ => to.push(letter),
        }
    }
    to.push('"');
}

impl Talk {
    /// Adds one order. `rest` writes what comes after its name.
    fn order(&mut self, name: &str, rest: impl FnOnce(&mut String)) {
        // The page asks for everything when it is there, so whatever comes before that is not lost.
        if self.page.is_some() {
            self.waits.push_str(if self.waits.is_empty() { "[" } else { "," });
            _ = write!(self.waits, "[\"{name}\"");
            rest(&mut self.waits);
            self.waits.push(']');
        }
    }

    /// The script that tells the page everything it does not know yet, in one go. None if there is nothing.
    pub fn script(&mut self) -> Option<String> {
        let waits = std::mem::take(&mut self.waits);
        (!waits.is_empty()).then(|| format!("window.das?.hear({waits}])"))
    }

    /// New values. Of those with the same name only the last one goes to the page.
    pub fn tell(&mut self, changes: &[(String, String)]) {
        let mut speaks = false;
        let mut fresh = Vec::new();
        for (i, (name, value)) in changes.iter().enumerate() {
            match name.as_str() {
                "words" => match Words::read(value) {
                    Ok(languages) => (self.languages, speaks) = (languages, true),
                    Err(problem) => {
                        self.problems.push(format!("the other languages of this game: {problem}"))
                    }
                },
                "language" => (self.chosen, speaks) = (value.clone(), true),
                _ if changes[i + 1..].iter().any(|(later, _)| later == name) => {}
                _ => {
                    self.last.insert(name.clone(), value.clone());
                    fresh.push(name);
                }
            }
        }
        if speaks {
            // That says all values again.
            return self.speak();
        }
        fresh.into_iter().for_each(|name| self.give(name));
    }

    fn words(&self) -> Option<&Words> {
        best(&self.languages, if self.chosen.is_empty() { &self.system } else { &self.chosen })
    }

    /// Tells the page one of the values, and how it is said in the language of the player if that differs.
    fn give(&mut self, name: &str) {
        let Some(value) = self.last.get(name).cloned() else { return };
        let is_list = self.page.as_ref().is_some_and(|(lists, _)| lists.contains(name));
        let said = self.words().map(|words| {
            let say = |text: &str| words.say(text).unwrap_or_else(|| text.to_owned());
            if !is_list {
                return say(&value);
            }
            let row = |row: &str| row.split('\t').map(say).collect::<Vec<_>>().join("\t");
            value.split('\n').map(row).collect::<Vec<_>>().join("\n")
        });
        let said = said.filter(|said| *said != value);
        self.order("value", |to| {
            for text in [Some(name), Some(&value), said.as_deref()].into_iter().flatten() {
                to.push(',');
                quoted(text, to);
            }
        });
    }

    /// Says everything in the language that the player wants, and which others there are.
    fn speak(&mut self) {
        let Some((_, texts)) = &self.page else { return };
        let words = self.words();
        let code = words.map_or("en", |words| &words.code).to_owned();
        let mut said = String::new();
        for (text, own) in texts.iter().filter_map(|text| Some((text, words?.say(text)?))) {
            said.push_str(if said.is_empty() { "[" } else { ",[" });
            quoted(text, &mut said);
            said.push(',');
            quoted(&own, &mut said);
            said.push(']');
        }
        let mut rows = vec![("en", "English")];
        rows.extend(self.languages.iter().map(|words| (words.code.as_str(), words.name.as_str())));
        let row = |(other, name): &(&str, &str)| {
            format!("{other}\t{name}\tlanguage {other}\t{}", if *other == code { "now" } else { "" })
        };
        let rows = rows.iter().map(row).collect::<Vec<_>>().join("\n");
        self.last.insert("languages".to_owned(), rows);
        // Written from right to left.
        let back = ["ar", "fa", "he", "ur"].contains(&code.split('-').next().unwrap_or_default());
        self.order("speak", |to| {
            to.push(',');
            quoted(&code, to);
            _ = write!(to, ",{back},[{said}]");
        });
        #[cfg(fault = "a_page_that_comes_again_is_empty")]
        self.last.clear();
        let names: Vec<String> = self.last.keys().cloned().collect();
        names.iter().for_each(|name| self.give(name));
    }

    /// Whether all clicks go through the page. Returns whether that is new.
    pub fn go_through(&mut self, on: bool) -> bool {
        let is_new = std::mem::replace(&mut self.through, on) != on;
        if is_new {
            self.order("through", |to| _ = write!(to, ",{on}"));
        }
        is_new
    }

    /// The player does something that the page cannot hear.
    pub fn stir(&mut self) {
        self.order("stir", |_| {});
    }

    /// A button of a gamepad that is meant for the page.
    pub fn pad(&mut self, key: &str) {
        self.order("pad", |to| {
            to.push(',');
            quoted(key, to);
        });
    }

    /// Something came from the page. What makes no sense is a problem and not a crash, because pages can be wrong.
    pub fn hear(&mut self, message: &str) {
        let (kind, rest) = message.split_once(' ').unwrap_or((message, ""));
        if let Err(problem) = self.understand(kind, rest) {
            let start: String = message.chars().take(80).collect();
            self.problems.push(format!("the page said \"{start}\", {problem}"));
        }
    }

    fn understand(&mut self, kind: &str, rest: &str) -> Result<(), String> {
        let two = || rest.split_once(' ').ok_or("which needs two words after its kind");
        let number = |text: &str| {
            let number = text.parse::<f32>().ok().filter(|number| number.is_finite());
            number.ok_or_else(|| format!("where \"{text}\" should be a number"))
        };
        match kind {
            "ready" => {
                let mut parts = rest.split(PART);
                self.system = parts.next().unwrap_or_default().to_owned();
                let mut all =
                    || parts.next().unwrap_or_default().split(MEMBER).filter(|text| !text.is_empty());
                let lists = all().map(str::to_owned).collect();
                let texts = all().map(str::to_owned).collect();
                self.page = Some((lists, texts));
                // Another page may have been there before, and what waits was for that one.
                self.waits.clear();
                self.speak();
                let through = self.through;
                self.order("through", |to| _ = write!(to, ",{through}"));
                self.order("begin", |_| {});
            }
            "do" if !rest.is_empty() => self.commands.push(rest.to_owned()),
            "keep" => {
                let (name, value) = rest.split_once('=').ok_or("which should be like: keep volume=0.5")?;
                // The page knows it already, but the next one does not.
                self.last.insert(format!("kept-{name}"), value.to_owned());
                self.commands.push(message(kind, rest));
            }
            "key" => {
                let (down, key) = two()?;
                self.touches.push(Touch::Key(key.to_owned(), down == "1"));
            }
            "button" => {
                let (down, button) = two()?;
                let button: u8 =
                    button.parse().map_err(|_| "where the last word should be a small number")?;
                self.touches.push(Touch::Key(format!("Mouse{button}"), down == "1"));
            }
            "point" => {
                let (x, y) = two()?;
                self.touches.push(Touch::Point(number(x)?.clamp(-1.0, 1.0), number(y)?.clamp(-1.0, 1.0)));
            }
            "wheel" => self.touches.push(Touch::Wheel(number(rest)?)),
            "left" => self.touches.push(Touch::Left),
            "nothing" => self.touches.push(Touch::Nothing),
            "problem" => self.problems.push(rest.to_owned()),
            _ => return Err("and nobody knows what that is. bridge.js and talk.rs have to fit".to_owned()),
        }
        Ok(())
    }
}

fn message(kind: &str, rest: &str) -> String {
    format!("{kind} {rest}")
}

#[cfg(test)]
mod tests {
    use super::*;

    const GERMAN: &str = "language de Deutsch\nPlay\n  Spielen\n{1} wells\n  {1} Quellen\nIron\n  Eisen";

    fn news(all: &[(&str, &str)]) -> Vec<(String, String)> {
        all.iter().map(|(name, value)| ((*name).to_owned(), (*value).to_owned())).collect()
    }

    /// A page that is there, and has heard what there was at the start.
    fn ready(start: &[(&str, &str)]) -> (Talk, String) {
        let mut talk = Talk::default();
        talk.tell(&news(start));
        assert_eq!(talk.script(), None, "nobody listens yet");
        talk.hear("ready en-GB\u{1f}goods\u{1f}Play\u{1e}Leave");
        let first = talk.script().unwrap();
        (talk, first)
    }

    #[test]
    fn everything_new_goes_to_the_page_in_one_script() {
        let (mut talk, first) = ready(&[("money", "3"), ("kept-hints", "1")]);
        assert!(first.starts_with("window.das?.hear([[\"speak\",\"en\",false,[]],[\"value\",\""), "{first}");
        assert!(
            first.contains("[\"value\",\"money\",\"3\"]")
                && first.contains("[\"value\",\"kept-hints\",\"1\"]")
        );
        assert!(first.ends_with("[\"through\",false],[\"begin\"]])"), "{first}");
        assert_eq!(talk.script(), None, "it knows all that");
        talk.tell(&[]);
        assert_eq!(talk.script(), None);
        talk.tell(&news(&[("money", "4"), ("health", "0.5"), ("money", "5")]));
        talk.stir();
        let script = talk.script().unwrap();
        assert_eq!(
            script, r#"window.das?.hear([["value","health","0.5"],["value","money","5"],["stir"]])"#,
            "one script, and the money of the end"
        );
        assert_eq!(talk.script(), None);
    }

    #[test]
    fn any_text_arrives_as_it_was() {
        let (mut talk, _) = ready(&[]);
        let nasty = "a \"b\" \\ </script>\n\t\u{2028}\u{1}é🜨'`${x}";
        talk.tell(&news(&[("text", nasty)]));
        let script = talk.script().unwrap();
        assert_eq!(
            script,
            "window.das?.hear([[\"value\",\"text\",\"a \\\"b\\\" \\\\ \\u003c/script>\\n\\t\\u2028\\u0001é🜨'`${x}\"]])"
        );
    }

    #[test]
    fn a_page_speaks_the_language_of_the_player() {
        let (mut talk, first) = ready(&[("words", GERMAN), ("language", ""), ("goods", "Iron\t4\nPlay\t1")]);
        assert!(first.contains("\"speak\",\"en\""), "the system's, which the page knows");
        talk.tell(&news(&[("language", "de"), ("near", "7 wells")]));
        let script = talk.script().unwrap();
        assert!(script.contains(r#"["speak","de",false,[["Play","Spielen"]]]"#), "{script}");
        assert!(
            script.contains(r#"["value","goods","Iron\t4\nPlay\t1","Eisen\t4\nSpielen\t1"]"#),
            "{script}"
        );
        assert!(script.contains(r#"["value","near","7 wells","7 Quellen"]"#), "{script}");
        assert!(script.contains(r"en\tEnglish\tlanguage en\t\nde\tDeutsch\tlanguage de\tnow"), "{script}");
        talk.tell(&news(&[("words", "nonsense")]));
        assert!(talk.problems.pop().is_some_and(|said| said.contains("language de Deutsch")));
    }

    #[test]
    fn what_the_player_does_on_the_page_is_understood_or_explained() {
        let (mut talk, _) = ready(&[]);
        for said in ["do buy 4", "keep volume=0.5", "keep note=a=b", "do play"] {
            talk.hear(said);
        }
        assert_eq!(talk.commands, ["buy 4", "keep volume=0.5", "keep note=a=b", "play"]);
        for said in ["key 1 KeyW", "key 0 jump", "button 1 2", "point 0.5 -3", "wheel -1", "left", "nothing"]
        {
            talk.hear(said);
        }
        let key = |key: &str, down| Touch::Key(key.to_owned(), down);
        let touches = [key("KeyW", true), key("jump", false), key("Mouse2", true), Touch::Point(0.5, -1.0)];
        assert_eq!(talk.touches[..4], touches);
        assert_eq!(talk.touches[4..], [Touch::Wheel(-1.0), Touch::Left, Touch::Nothing]);
        assert!(talk.problems.is_empty());
        let wrong =
            ["do", "keep", "key", "key 1", "button 1 x", "point 1", "wheel NaN", "", "dance 1", "point a b"];
        for (i, said) in wrong.into_iter().enumerate() {
            talk.hear(said);
            assert_eq!(talk.problems.len(), i + 1, "{said}");
        }
        assert_eq!((talk.commands.len(), talk.touches.len()), (4, 7), "and nothing of it is done");
    }

    #[test]
    fn a_page_that_comes_again_knows_everything() {
        let (mut talk, _) = ready(&[("money", "3"), ("kept-volume", "0.7")]);
        assert!(talk.go_through(true) && !talk.go_through(true), "only the first time is new");
        assert_eq!(talk.script().unwrap(), r#"window.das?.hear([["through",true]])"#);
        talk.hear("keep volume=0.2");
        talk.tell(&news(&[("money", "9")]));
        // Somebody changed its file, so it was loaded again before it heard that.
        talk.hear("ready de\u{1f}\u{1f}");
        let script = talk.script().unwrap();
        for part in [r#""money","9""#, r#""kept-volume","0.2""#, r#"["through",true]"#] {
            assert_eq!(script.matches(part).count(), 1, "{part}: {script}");
        }
    }
}
