//! Links between documents must point at files that exist.

use crate::Problems;
use std::{
    fs,
    path::{Path, PathBuf},
};

/// Every file under `folder` with this extension, in a fixed order.
pub fn files(folder: &Path, extension: &str) -> Vec<PathBuf> {
    let mut found = Vec::new();
    let mut waiting = vec![folder.to_path_buf()];
    while let Some(next) = waiting.pop() {
        for path in fs::read_dir(&next).into_iter().flatten().flatten().map(|entry| entry.path()) {
            if path.is_dir() {
                waiting.push(path);
            } else if path.extension().is_some_and(|e| e == extension) {
                found.push(path);
            }
        }
    }
    found.sort();
    found
}

pub fn check(root: &Path) -> Problems {
    let mut problems = Problems::new();
    let mut documents = files(&root.join("docs"), "md");
    documents.push(root.join("AGENTS.md"));
    for document in documents {
        let Ok(text) = fs::read_to_string(&document) else {
            problems.push(format!("{} is missing", document.display()));
            continue;
        };
        let folder = document.parent().expect("a file has a folder");
        for link in text.split("](").skip(1).filter_map(|rest| rest.split(')').next()) {
            let file = link.split('#').next().unwrap_or_default();
            let outside = file.is_empty() || file.contains(':') || file.contains(' ');
            if !outside && !folder.join(file).exists() {
                let name = document.strip_prefix(root).unwrap_or(&document);
                problems.push(format!("{} links to {file}, which does not exist", name.display()));
            }
        }
    }
    problems
}
