//! Code in the guides must be the code of a real game, so that it works and stays right.
//!
//! A block names its file: ```` ```rust games/blank/server/src/lib.rs ````. Its lines must be in that file in the same order
//! and next to each other, however far they are indented. A line with `…` leaves some out.

use crate::{Problems, links::files};
use std::{fs, path::Path};

/// Languages whose blocks must say where they are from.
const CHECKED: [&str; 3] = ["rust", "html", "toml"];

pub fn check(root: &Path) -> Problems {
    let mut problems = Problems::new();
    for guide in files(&root.join("docs/guides"), "md") {
        let Ok(text) = fs::read_to_string(&guide) else { continue };
        let name = guide.strip_prefix(root).unwrap_or(&guide).display();
        let source = |path: &str| fs::read_to_string(root.join(path)).ok();
        problems.extend(wrong(&text, source).into_iter().map(|problem| format!("{name} {problem}")));
    }
    problems
}

fn wrong(guide: &str, source: impl Fn(&str) -> Option<String>) -> Vec<String> {
    let mut problems = Vec::new();
    let mut lines = guide.lines().enumerate();
    while let Some((number, line)) = lines.next() {
        let Some(about) = line.trim().strip_prefix("```") else { continue };
        let number = number + 1;
        let block: Vec<&str> =
            lines.by_ref().map(|(_, line)| line.trim()).take_while(|line| *line != "```").collect();
        let (language, path) = about.split_once(' ').unwrap_or((about, ""));
        if !CHECKED.contains(&language) {
            continue;
        }
        if path.is_empty() {
            problems.push(format!(
                "line {number}: say which file this code is from, such as ```{language} games/blank/server/src/lib.rs"
            ));
            continue;
        }
        let Some(text) = source(path) else {
            problems.push(format!("line {number}: quotes {path}, which does not exist"));
            continue;
        };
        let text: Vec<&str> = text.lines().map(str::trim).collect();
        let mut from = 0;
        for part in block.split(|line| *line == "…").filter(|part| !part.is_empty()) {
            let found = text[from..].windows(part.len()).position(|lines| lines == part);
            let Some(found) = found else {
                problems.push(format!(
                    "line {number}: {path} does not have these lines any more, starting with: {}\n        Copy them again from the file",
                    part[0]
                ));
                break;
            };
            from += found + part.len();
        }
    }
    problems
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn code_that_is_not_in_its_file_is_found() {
        let source =
            |path: &str| (path == "a.rs").then(|| "fn a() {\n    one();\n    two();\n}\n".to_owned());
        let quote = |head: &str, code: &str| wrong(&format!("words\n\n```{head}\n{code}\n```\nmore"), source);
        assert!(quote("rust a.rs", "one();\ntwo();").is_empty());
        assert!(quote("rust a.rs", "fn a() {\n…\n    two();").is_empty());
        assert!(quote("sh", "anything").is_empty());
        for (head, code, says) in [
            ("rust a.rs", "one();\n}", "starting with: one();"),
            ("rust a.rs", "two();\n…\none();", "starting with: one();"),
            ("rust b.rs", "one();", "does not exist"),
            ("rust", "one();", "which file"),
        ] {
            let problems = quote(head, code);
            assert!(problems.len() == 1 && problems[0].contains(says), "{problems:?}");
            assert!(problems[0].starts_with("line 3"), "{problems:?}");
        }
    }
}
