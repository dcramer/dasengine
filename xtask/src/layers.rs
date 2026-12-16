//! Core knows no ready-made part, and nothing in the engine knows a game.

use crate::Problems;
use serde::Deserialize;
use std::{path::Path, process::Command};

#[derive(Deserialize)]
struct Metadata {
    packages: Vec<Package>,
}

#[derive(Deserialize)]
struct Package {
    name: String,
    manifest_path: String,
    source: Option<String>,
    dependencies: Vec<Dependency>,
}

#[derive(Deserialize)]
struct Dependency {
    name: String,
    path: Option<String>,
}

/// Higher layers may use lower ones, never the reverse.
fn layer(root: &Path, path: &str) -> Option<(u8, &'static str)> {
    let inside = Path::new(path).strip_prefix(root).ok()?;
    match inside.components().next()?.as_os_str().to_str()? {
        "crates" => Some((0, "core")),
        "parts" => Some((1, "ready-made part")),
        "games" => Some((2, "game")),
        "tools" => Some((3, "tool")),
        _ => None,
    }
}

pub fn check(root: &Path) -> Problems {
    let output = Command::new("cargo")
        .args(["metadata", "--format-version", "1", "--no-deps"])
        .current_dir(root)
        .output()
        .expect("cargo runs");
    match serde_json::from_slice::<Metadata>(&output.stdout) {
        Ok(metadata) => broken(root, &metadata),
        Err(error) => vec![format!("cannot read the crate list: {error}")],
    }
}

fn broken(root: &Path, metadata: &Metadata) -> Problems {
    let mut problems = Problems::new();
    for package in metadata.packages.iter().filter(|package| package.source.is_none()) {
        let Some((from, from_name)) = layer(root, &package.manifest_path) else { continue };
        for dependency in &package.dependencies {
            let Some((to, to_name)) = dependency.path.as_deref().and_then(|p| layer(root, p)) else {
                continue;
            };
            if to > from {
                problems.push(format!(
                    "{} is a {from_name} and uses {}, a {to_name}. Move the shared code down a layer",
                    package.name, dependency.name
                ));
            }
        }
    }
    problems
}

#[cfg(test)]
mod tests {
    use super::*;

    fn world(from: &str, to: &str) -> Problems {
        let json = format!(
            r#"{{"packages":[{{"name":"a","manifest_path":"/p/{from}/a/Cargo.toml","source":null,
            "dependencies":[{{"name":"b","path":"/p/{to}/b"}}]}}]}}"#
        );
        broken(Path::new("/p"), &serde_json::from_str(&json).unwrap())
    }

    #[test]
    fn only_higher_layers_use_lower_ones() {
        assert!(world("games", "crates").is_empty());
        assert!(world("parts", "crates").is_empty());
        assert_eq!(world("crates", "parts").len(), 1);
        assert_eq!(world("parts", "games").len(), 1);
    }
}
