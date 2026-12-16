//! Starts a new game as a copy of the smallest one. That one is played by every check, so the copy works.

use std::{fs, path::Path, process::Command};

/// What is copied.
const FROM: &str = "blank";

/// Makes `games/<name>`.
pub fn new_game(root: &Path, name: &str) -> Result<(), String> {
    let fits = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_';
    if name.len() < 2
        || name.len() > 30
        || !name.starts_with(|c: char| c.is_ascii_lowercase())
        || !name.chars().all(fits)
    {
        return Err(format!(
            "\"{name}\" cannot be the name of a game. Use small letters, digits and _, such as: cargo das new sky_race"
        ));
    }
    let (from, to) = (root.join("games").join(FROM), root.join("games").join(name));
    if to.exists() {
        return Err(format!("there is a games/{name} already. Take another name"));
    }
    copy(&from, &to, name)?;
    // Another name puts the lines that name it in another order.
    let packages = ["shared", "server", "client"].map(|part| format!("{name}_{part}"));
    let mut tidy = Command::new("cargo");
    tidy.arg("fmt").args(packages.iter().flat_map(|package| ["-p", package])).current_dir(root);
    if !tidy.status().is_ok_and(|status| status.success()) {
        println!("Run cargo fmt --all, because its files could not be tidied up here");
    }
    println!(
        "ok games/{name}\n\n  shared   what a player can do, and what everyone may know\n  server   the rules\n  client   how it looks, sounds and is controlled\n\nPlay it:  cargo das play {name}\nTest it:  cargo test --release -p {name}_client"
    );
    Ok(())
}

/// `sky_race` is `SkyRace` as a type.
fn as_type(name: &str) -> String {
    let word = |word: &str| {
        let mut letters = word.chars();
        letters
            .next()
            .map(|first| first.to_ascii_uppercase().to_string() + letters.as_str())
            .unwrap_or_default()
    };
    name.split('_').map(word).collect()
}

fn renamed(text: &str, name: &str) -> String {
    text.replace(FROM, name).replace(&as_type(FROM), &as_type(name))
}

fn copy(from: &Path, to: &Path, name: &str) -> Result<(), String> {
    let explain = |path: &Path, error: std::io::Error| format!("{}: {error}", path.display());
    fs::create_dir_all(to).map_err(|error| explain(to, error))?;
    for entry in fs::read_dir(from).map_err(|error| explain(from, error))? {
        let entry = entry.map_err(|error| explain(from, error))?;
        let (path, file) = (entry.path(), entry.file_name().to_string_lossy().into_owned());
        let goes = to.join(renamed(&file, name));
        if path.is_dir() {
            copy(&path, &goes, name)?;
        } else {
            let text = fs::read_to_string(&path).map_err(|error| explain(&path, error))?;
            fs::write(&goes, renamed(&text, name)).map_err(|error| explain(&goes, error))?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_game_has_its_own_name_everywhere() {
        let root = std::env::temp_dir().join(format!("das-new-{}", std::process::id()));
        fs::create_dir_all(root.join("games")).unwrap();
        copy(&crate::root().join("games").join(FROM), &root.join("games").join(FROM), FROM).unwrap();
        new_game(&root, "sky_race").unwrap();
        let game = root.join("games/sky_race");
        let rules = fs::read_to_string(game.join("server/src/lib.rs")).unwrap();
        assert!(rules.contains("impl Rules for SkyRaceRules") && rules.contains("use sky_race_shared::"));
        assert!(game.join("client/sounds/sky_race.sounds").is_file());
        for part in ["shared", "server", "client"] {
            let about = fs::read_to_string(game.join(part).join("Cargo.toml")).unwrap();
            assert!(
                about.contains(&format!("name = \"sky_race_{part}\""))
                    && !about.to_lowercase().contains(FROM)
            );
        }
        // It never writes over a game.
        assert!(new_game(&root, "sky_race").unwrap_err().contains("already"));
        for bad in ["", "Sky", "sky race", "../up", "9lives", "a"] {
            assert!(new_game(&root, bad).unwrap_err().contains("cannot be the name"), "{bad}");
        }
        fs::remove_dir_all(root).unwrap();
    }
}
