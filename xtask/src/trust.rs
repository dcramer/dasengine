//! Reads each crate's trust.toml. The meaning is in docs/fundamentals.md.

use crate::Problems;
use serde::Deserialize;
use std::{collections::BTreeMap, fs, path::Path};

const PROMISES: [&str; 8] = [
    "repeatable",
    "correct",
    "survives_bad_input",
    "explains_itself",
    "restorable",
    "budget",
    "bends",
    "private_inside",
];

#[derive(Deserialize, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
#[serde(rename_all = "lowercase")]
enum Level {
    Draft,
    Solid,
    Trusted,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Trust {
    level: Level,
    bar: Bar,
    #[serde(default)]
    promises: BTreeMap<String, Vec<String>>,
    #[serde(default)]
    does_not_apply: BTreeMap<String, String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Bar {
    rival: String,
    measure: String,
    target: String,
    latest: String,
}

pub fn check(root: &Path) -> Problems {
    let mut problems = Problems::new();
    let mut levels = BTreeMap::new();
    for folder in ["crates", "parts"] {
        let Ok(entries) = fs::read_dir(root.join(folder)) else { continue };
        for path in entries.flatten().map(|entry| entry.path()).filter(|p| p.join("Cargo.toml").exists()) {
            let name = path.file_name().unwrap_or_default().to_string_lossy().into_owned();
            match fs::read_to_string(path.join("trust.toml")) {
                Err(_) => problems.push(format!("{name} has no trust.toml. Copy crates/math/trust.toml")),
                Ok(text) => match toml::from_str::<Trust>(&text) {
                    Err(error) => problems.push(format!("{name}/trust.toml: {error}")),
                    Ok(trust) => {
                        problems.extend(gaps(&name, &trust, &sources(&path)));
                        levels.insert(name, (trust.level, uses(&path)));
                    }
                },
            }
        }
    }
    for (name, (level, uses)) in &levels {
        for used in uses {
            if let Some((below, _)) = levels.get(used)
                && below < level
            {
                problems.push(format!("{name} is {level:?} but uses {used}, which is only {below:?}"));
            }
        }
    }
    problems
}

fn gaps(name: &str, trust: &Trust, code: &str) -> Problems {
    let mut problems = Problems::new();
    let known = |promise: &String| PROMISES.contains(&promise.as_str());
    for promise in trust.promises.keys().chain(trust.does_not_apply.keys()).filter(|p| !known(p)) {
        problems.push(format!("{name}: there is no promise called {promise}. Known: {PROMISES:?}"));
    }
    for (promise, tests) in &trust.promises {
        for test in tests.iter().filter(|test| *test != "compiler") {
            if !code.contains(&format!("fn {test}(")) {
                problems.push(format!("{name}: {promise} lists the test {test}, which does not exist"));
            }
        }
    }
    // A draft may have gaps. That is what draft means.
    if trust.level > Level::Draft {
        for promise in PROMISES {
            let tested = trust.promises.get(promise).is_some_and(|tests| !tests.is_empty());
            let excused = trust.does_not_apply.get(promise).is_some_and(|reason| reason.len() > 10);
            if !tested && !excused {
                problems.push(format!("{name}: {promise} needs a test, or a reason under does_not_apply"));
            }
        }
        let bar = &trust.bar;
        let empty = [&bar.rival, &bar.measure, &bar.target, &bar.latest].iter().any(|s| s.is_empty());
        if empty || bar.latest == "not measured" {
            problems.push(format!("{name}: its bar is not measured, so it must stay draft"));
        }
    }
    problems
}

fn sources(path: &Path) -> String {
    let mut text = String::new();
    for folder in ["src", "tests"] {
        for file in crate::links::files(&path.join(folder), "rs") {
            text.push_str(&fs::read_to_string(file).unwrap_or_default());
        }
    }
    text
}

/// Folder names of the engine crates this one depends on.
fn uses(path: &Path) -> Vec<String> {
    let text = fs::read_to_string(path.join("Cargo.toml")).unwrap_or_default();
    let manifest: toml::Table = toml::from_str(&text).unwrap_or_default();
    let dependencies = manifest.get("dependencies").and_then(|d| d.as_table());
    dependencies
        .into_iter()
        .flat_map(|table| table.keys())
        .filter_map(|name| name.strip_prefix("das_").map(str::to_owned))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn problems(level: &str, latest: &str, promises: &str) -> Problems {
        let text = format!(
            "level = \"{level}\"\n[bar]\nrival = \"r\"\nmeasure = \"m\"\ntarget = \"t\"\nlatest = \"{latest}\"\n[promises]\n{promises}"
        );
        gaps("x", &toml::from_str(&text).unwrap(), "fn real_test() {}")
    }

    #[test]
    fn a_draft_may_have_gaps_but_not_false_claims() {
        assert!(problems("draft", "not measured", "").is_empty());
        assert_eq!(problems("draft", "not measured", "correct = [\"imaginary\"]").len(), 1);
        assert_eq!(problems("draft", "not measured", "shiny = [\"real_test\"]").len(), 1);
    }

    #[test]
    fn solid_needs_every_promise_and_a_measured_bar() {
        let all: String = PROMISES.iter().map(|p| format!("{p} = [\"real_test\"]\n")).collect();
        assert!(problems("solid", "5 ns", &all).is_empty());
        assert_eq!(problems("solid", "not measured", &all).len(), 1);
        assert_eq!(problems("solid", "5 ns", "correct = [\"real_test\"]").len(), 7);
    }
}
