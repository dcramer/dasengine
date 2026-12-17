//! What games can use of the engine, written down. Nothing of it changes or goes without a line in `docs/changes.md`
//! that says what to do. It reads the source as rustfmt leaves it, which is enough for a list and is no compiler.

use crate::{Problems, links};
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::Write as _,
    fs,
    path::Path,
    process::Command,
};

const LIST: &str = "xtask/interface.txt";
const CHANGES: &str = "docs/changes.md";

/// `das_server::Rules::arrive` and how it is written.
type Interface = BTreeMap<String, String>;

pub fn check(root: &Path) -> Problems {
    let mut now = Interface::new();
    for folder in ["crates", "parts"] {
        for entry in fs::read_dir(root.join(folder)).into_iter().flatten().flatten() {
            let name = format!("das_{}", entry.file_name().to_string_lossy());
            now.extend(of_crate(&name, &entry.path().join("src")));
        }
    }
    let text = now.iter().fold(String::new(), |mut text, (name, how)| {
        let _ = writeln!(text, "{name} | {how}");
        text
    });
    let file = root.join(LIST);
    if fs::read_to_string(&file).unwrap_or_default() != text
        && let Err(error) = fs::write(&file, &text)
    {
        return vec![format!("cannot write {LIST}: {error}")];
    }
    let git = |args: &[&str]| {
        let output = Command::new("git").args(args).current_dir(root).output().ok();
        output
            .filter(|output| output.status.success())
            .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
    };
    // Compared with the last commit, so that one line is enough for one change.
    let Some(before) = git(&["show", &format!("HEAD:{LIST}")]) else { return Problems::new() };
    let old_notes = git(&["show", &format!("HEAD:{CHANGES}")]).unwrap_or_default();
    let old_notes: BTreeSet<&str> = old_notes.lines().collect();
    let notes = fs::read_to_string(root.join(CHANGES)).unwrap_or_default();
    let new_notes: String = notes.lines().filter(|line| !old_notes.contains(line)).collect();
    unsaid(&before, &now, &new_notes)
}

/// What was changed or taken away without a word.
fn unsaid(before: &str, now: &Interface, notes: &str) -> Problems {
    let old = before.lines().filter_map(|line| line.split_once(" | "));
    let mut gone: BTreeSet<&str> = BTreeSet::new();
    let mut problems = Problems::new();
    for (name, how) in old {
        let new = now.get(name);
        if new.is_some_and(|new| new == how) || notes.contains(&format!("`{name}`")) {
            continue;
        }
        // If something is gone, so is all that belongs to it. One line is enough for that.
        let owner = name.rsplit_once("::").map_or("", |(owner, _)| owner);
        if new.is_none() {
            gone.insert(name);
            if gone.contains(owner) || !now.contains_key(owner) && notes.contains(&format!("`{owner}`")) {
                continue;
            }
        }
        let what = new.map_or_else(
            || "it is gone".to_owned(),
            |new| format!("it was: {how}\n        it is now: {new}"),
        );
        problems.push(format!(
            "`{name}` is used by games, and has changed: {what}\n        Keep it as it was, or add a line to {CHANGES} with `{name}` and what a game has to do"
        ));
    }
    problems
}

/// Names that a `pub use` line lets out. The path before them does not matter.
fn let_out(text: &str) -> (BTreeSet<String>, BTreeSet<String>) {
    let (mut names, mut modules) = (BTreeSet::new(), BTreeSet::new());
    for part in text.split("\npub use ").skip(1) {
        let Some((what, _)) = part.split_once(';') else { continue };
        let inside = what.split_once('{').map_or_else(
            || what.rsplit("::").next().unwrap_or(what).to_owned(),
            |(_, inside)| inside.trim_end_matches('}').to_owned(),
        );
        let own = inside.split(',').map(|name| name.split(" as ").next().unwrap_or(name).trim());
        names.extend(own.filter(|name| !name.is_empty()).map(str::to_owned));
    }
    for part in text.split("\npub mod ").skip(1) {
        if let Some((name, _)) = part.split_once(';').filter(|(name, _)| !name.contains(['{', '\n'])) {
            modules.insert(name.to_owned());
        }
    }
    (names, modules)
}

fn of_crate(name: &str, folder: &Path) -> Interface {
    let root = fs::read_to_string(folder.join("lib.rs")).unwrap_or_default();
    let (names, modules) = let_out(&root);
    let mut out = Interface::new();
    for file in links::files(folder, "rs") {
        let text = fs::read_to_string(&file).unwrap_or_default();
        let own = file.strip_prefix(folder).unwrap_or(&file).with_extension("");
        let first = own.iter().next().unwrap_or_default().to_string_lossy().into_owned();
        let all = first == "lib" || modules.contains(&first);
        let inside = if modules.contains(&first) { format!("{first}::") } else { String::new() };
        for (item, how) in items(&text) {
            let outer = item.split("::").next().unwrap_or(&item);
            if all || names.contains(outer) || names.contains("*") {
                out.insert(format!("{name}::{inside}{item}"), how);
            }
        }
    }
    out
}

/// Everything public in a file, with the type it belongs to.
fn items(text: &str) -> Vec<(String, String)> {
    let mut found = Vec::new();
    let lines: Vec<&str> = text.lines().collect();
    // The type, trait or module that the lines now belong to, and how far that is indented.
    let mut owner: Option<(String, usize, bool)> = None;
    let mut index = 0;
    while index < lines.len() {
        let line = lines[index];
        index += 1;
        if line == "#[cfg(test)]" && lines.get(index).is_some_and(|next| next.starts_with("mod ")) {
            break;
        }
        let deep = line.len() - line.trim_start().len();
        let words = line.trim();
        if words == "}" && owner.as_ref().is_some_and(|(_, at, _)| *at == deep) {
            owner = None;
            continue;
        }
        if deep == 0 && (words.starts_with("impl ") || words.starts_with("impl<")) && words.ends_with('{') {
            // What a trait asks for is known from the trait.
            owner = (!words.contains(" for ")).then(|| (type_of(words), 0, false));
            continue;
        }
        let inside = owner.as_ref().filter(|(_, at, _)| deep == at + 4);
        let of_trait = inside.is_some_and(|(_, _, all)| *all);
        let item = words.strip_prefix("pub ").or((of_trait && is_item(words)).then_some(words));
        let Some(item) = item.filter(|item| is_item(item)) else { continue };
        let kind = item.split(' ').find(|word| !["const", "unsafe", "async"].contains(word)).unwrap_or("");
        let name = name_of(item);
        let before = inside.map_or(String::new(), |(name, ..)| format!("{name}::"));
        let whole = match kind {
            "struct" | "enum" | "union" if item.ends_with('{') => {
                let end =
                    (index..lines.len()).find(|at| lines[*at].len() == deep + 1 && lines[*at].trim() == "}");
                let end = end.unwrap_or(lines.len());
                // The fields of a component are public without saying so.
                let is_component = deep == 4 && kind == "struct" && inside.is_none();
                let parts = lines[index..end].iter().filter_map(|line| {
                    let at = line.len() - line.trim_start().len();
                    let part = line.trim();
                    let shown = part.starts_with("pub ") || is_component || kind == "enum";
                    let counts =
                        !part.is_empty() && !part.starts_with(['/', '#', '}']) && !part.starts_with("spare");
                    (shown && counts && (at == deep + 4 || kind == "enum"))
                        .then(|| part.split(" = ").next().unwrap_or(part).split(" //").next().unwrap_or(part))
                });
                let parts = parts.map(|part| part.trim_end_matches(',')).collect::<Vec<_>>().join(", ");
                index = end + 1;
                format!("{} {parts} }}", item)
            }
            "mod" if item.ends_with('{') => {
                owner = Some((name.clone(), deep, false));
                item.trim_end_matches(" {").to_owned()
            }
            _ => {
                let mut whole = item.to_owned();
                while !whole.contains('{') && !whole.ends_with(';') && index < lines.len() {
                    let _ = write!(whole, " {}", lines[index].trim());
                    index += 1;
                }
                if kind == "trait" {
                    owner = Some((name.clone(), deep, true));
                }
                whole.split('{').next().unwrap_or(&whole).trim().trim_end_matches(';').to_owned()
            }
        };
        if kind == "use" {
            continue;
        }
        // Only the type of a constant, because its value may be tuned.
        let whole = if item.starts_with("const ") && kind != "fn" {
            whole.split(" = ").next().unwrap_or(&whole).to_owned()
        } else {
            whole
        };
        found.push((format!("{before}{name}"), tidy(&whole)));
    }
    found
}

fn is_item(words: &str) -> bool {
    let kinds = [
        "fn ", "struct ", "enum ", "union ", "trait ", "type ", "const ", "static ", "mod ", "unsafe ",
        "async ",
    ];
    kinds.iter().any(|kind| words.starts_with(kind))
}

/// Of `const fn at<T>(..)` it is `at`.
fn name_of(item: &str) -> String {
    let kinds = [
        "fn", "struct", "enum", "union", "trait", "type", "const", "static", "mod", "unsafe", "async", "mut",
    ];
    let word = item.split(' ').find(|word| !kinds.contains(word)).unwrap_or("");
    word.chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect()
}

/// Of `impl<'a, T: Fn(u32) -> u32> Run<'a, T> {` it is `Run`.
fn type_of(words: &str) -> String {
    let mut rest = words.strip_prefix("impl").unwrap_or(words);
    if rest.starts_with('<') {
        let mut deep = 0;
        let mut last = ' ';
        let end = rest.char_indices().find(|(_, c)| {
            match c {
                '<' => deep += 1,
                '>' if last != '-' => deep -= 1,
                _ => {}
            }
            last = *c;
            deep == 0
        });
        rest = end.map_or("", |(at, _)| &rest[at + 1..]);
    }
    let path: String =
        rest.trim().chars().take_while(|c| c.is_alphanumeric() || *c == '_' || *c == ':').collect();
    path.rsplit("::").next().unwrap_or("").to_owned()
}

fn tidy(text: &str) -> String {
    let one = text.split_whitespace().collect::<Vec<_>>().join(" ");
    // As if it all stood on one line.
    one.replace("( ", "(").replace(", )", ")").replace(" )", ")").replace("< ", "<").replace(",>", ">")
}

#[cfg(test)]
mod tests {
    use super::*;

    const FILE: &str = r#"
pub const MOST: u32 = 5;
pub(crate) fn hidden() {}
/// Doc.
pub struct Way {
    pub at: Vec3,
    own: u32,
}
component! {
    /// Doc.
    pub struct Lamp: nearby {
        /// Doc.
        color: Vec3 = Vec3::ZERO,
        spare: u32 = 0,
    }
}
impl<'a, F: Fn(u32) -> u32> Way<'a, F> {
    pub fn go(
        &self,
        far: [f32; 2],
    ) -> f32 {
        pub_not(1)
    }
    fn own(&self) {}
}
impl Clone for Way {
    fn clone(&self) -> Self {}
}
pub trait Rules {
    const TICKS: u8 = 60;
    fn start(world: &mut World) {
        let a = 1;
    }
    fn tick(world: &mut World);
}
pub enum Kind {
    One,
    /// Doc.
    Two { why: String },
}
pub mod joint {
    pub const BALL: u32 = 0;
}
#[cfg(test)]
mod tests {
    pub fn no() {}
}
"#;

    #[test]
    fn everything_that_a_game_can_use_is_listed() {
        let found = items(FILE);
        let expected = [
            ("MOST", "const MOST: u32"),
            ("Way", "struct Way { pub at: Vec3 }"),
            ("Lamp", "struct Lamp: nearby { color: Vec3 }"),
            ("Way::go", "fn go(&self, far: [f32; 2]) -> f32"),
            ("Rules", "trait Rules"),
            ("Rules::TICKS", "const TICKS: u8"),
            ("Rules::start", "fn start(world: &mut World)"),
            ("Rules::tick", "fn tick(world: &mut World)"),
            ("Kind", "enum Kind { One, Two { why: String } }"),
            ("joint", "mod joint"),
            ("joint::BALL", "const BALL: u32"),
        ];
        let expected: Vec<_> = expected.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect();
        assert_eq!(found, expected);
    }

    #[test]
    fn nothing_changes_without_a_word() {
        let before = "das_a::Way | struct Way { }\ndas_a::Way::go | fn go(&self)\ndas_a::old | fn old()";
        let same = |list: &[(&str, &str)]| -> Interface {
            list.iter().map(|(name, how)| ((*name).to_owned(), (*how).to_owned())).collect()
        };
        let all = same(&[
            ("das_a::Way", "struct Way { }"),
            ("das_a::Way::go", "fn go(&self)"),
            ("das_a::old", "fn old()"),
            ("das_a::new", "fn new()"),
        ]);
        assert!(unsaid(before, &all, "").is_empty(), "something new hurts nobody");
        let other = same(&[("das_a::Way", "struct Way { }"), ("das_a::Way::go", "fn go(&self, far: f32)")]);
        let problems = unsaid(before, &other, "");
        assert_eq!(problems.len(), 2);
        assert!(
            problems[0].contains("it is now: fn go(&self, far: f32)") && problems[1].contains("it is gone")
        );
        assert!(
            unsaid(before, &other, "`das_a::Way::go` needs `far`. Instead of `das_a::old` use new")
                .is_empty()
        );
        // One line for a type is enough for all of it, if it is gone.
        let without = same(&[("das_a::old", "fn old()")]);
        assert_eq!(unsaid(before, &without, "").len(), 1);
        assert!(unsaid(before, &without, "`das_a::Way` is gone").is_empty());
    }

    #[test]
    fn names_that_are_let_out_are_found() {
        let (names, modules) = let_out(
            "//! x\nmod a;\npub mod b;\npub use a::{One, two as three};\npub use c::Four;\npub mod d {\n}\n",
        );
        assert_eq!(names.into_iter().collect::<Vec<_>>(), ["Four", "One", "two"]);
        assert_eq!(modules.into_iter().collect::<Vec<_>>(), ["b"]);
    }
}
