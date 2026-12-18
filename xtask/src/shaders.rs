//! What Chrome refuses in a shader and our tests do not. The tests draw with naga, which forgives more, so a game would be
//! black in the browser while every test passes.

use crate::Problems;
use std::{fs, path::Path};

/// Whether `&&` and `||` meet without brackets between them. WGSL does not allow that.
fn mixes(code: &str) -> bool {
    // Which of the two were seen in each bracket that is still open.
    let mut open = vec![(false, false)];
    let mut before = ' ';
    for letter in code.chars() {
        match letter {
            '(' | '[' | '{' => open.push((false, false)),
            ')' | ']' | '}' if open.len() > 1 => drop(open.pop()),
            ',' | ';' => *open.last_mut().unwrap() = (false, false),
            '&' if before == '&' => open.last_mut().unwrap().0 = true,
            '|' if before == '|' => open.last_mut().unwrap().1 = true,
            _ => {}
        }
        if *open.last().unwrap() == (true, true) {
            return true;
        }
        before = letter;
    }
    false
}

pub fn check(root: &Path) -> Problems {
    let mut problems = Vec::new();
    let mut folders = vec![root.join("crates"), root.join("parts"), root.join("games"), root.join("tools")];
    while let Some(folder) = folders.pop() {
        let Ok(inside) = fs::read_dir(&folder) else { continue };
        for path in inside.flatten().map(|entry| entry.path()) {
            if path.is_dir() {
                folders.push(path);
            } else if path.extension().is_some_and(|end| end == "wgsl") {
                let text = fs::read_to_string(&path).unwrap_or_default();
                let code: Vec<&str> =
                    text.lines().map(|line| line.split("//").next().unwrap_or("")).collect();
                // A statement can go over several lines, so they are read together, up to where it ends.
                let mut start = 0;
                for (i, line) in code.iter().enumerate() {
                    if line.contains([';', '{', '}']) || i + 1 == code.len() {
                        if mixes(&code[start..=i].join(" ")) {
                            let path = path.strip_prefix(root).unwrap_or(&path).display();
                            problems.push(format!(
                                "{path}:{}: && and || need brackets between them, or Chrome refuses the shader",
                                i + 1
                            ));
                        }
                        start = i + 1;
                    }
                }
            }
        }
    }
    problems.sort();
    problems
}

#[cfg(test)]
mod tests {
    use super::mixes;

    #[test]
    fn and_with_or_needs_brackets() {
        assert!(mixes("let a = b && c || d;"));
        assert!(mixes("if (x > 1.0 || y && z) {"));
        assert!(!mixes("let a = (b && c) || d;"));
        assert!(!mixes("if (f(a && b, c || d)) {"));
        assert!(!mixes("let a = b & c | d;"));
    }
}
