//! Starts a new game as a copy of a sample, the smallest one unless somebody asks for another. The samples are played by
//! every check, so the copy works.

use std::{fs, path::Path};

/// What can be copied, and what one gets. Their names must not be part of any other word in them.
const FROM: [(&str, &str); 2] = [
    ("blank", "a field to walk on and orbs to gather, in as little code as possible"),
    ("valley", "a green world with woods, rivers, weather, animals and people in suits"),
];

/// Makes `games/<name>`. Without `like` it is a copy of the smallest one.
pub fn new_game(root: &Path, name: &str, like: &str) -> Result<(), String> {
    let like = like.strip_prefix("like=").unwrap_or(like);
    let like = if like.is_empty() { FROM[0].0 } else { like };
    if !FROM.iter().any(|(own, _)| *own == like) {
        let all = FROM.map(|(own, what)| format!("  like={own}  {what}")).join("\n");
        return Err(format!("a new game cannot be like \"{like}\". There is:\n{all}"));
    }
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
    let (from, to) = (root.join("games").join(like), root.join("games").join(name));
    if to.exists() {
        return Err(format!("there is a games/{name} already. Take another name"));
    }
    copy(&from, &to, &|text| text.replace(like, name).replace(&as_type(like), &as_type(name)))?;
    // Another name puts the lines that name it in another order.
    let packages = ["shared", "server", "client"].map(|part| format!("{name}_{part}"));
    let mut tidy = crate::builder();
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

fn copy(from: &Path, to: &Path, renamed: &dyn Fn(&str) -> String) -> Result<(), String> {
    let explain = |path: &Path, error: std::io::Error| format!("{}: {error}", path.display());
    fs::create_dir_all(to).map_err(|error| explain(to, error))?;
    for entry in fs::read_dir(from).map_err(|error| explain(from, error))? {
        let entry = entry.map_err(|error| explain(from, error))?;
        let (path, file) = (entry.path(), entry.file_name().to_string_lossy().into_owned());
        let goes = to.join(renamed(&file));
        if let Ok(target) = fs::read_link(&path) {
            // Models of another sample. The copy stands beside it, so the way there is the same.
            #[cfg(unix)]
            let linked = std::os::unix::fs::symlink(target, &goes);
            #[cfg(windows)]
            let linked = std::os::windows::fs::symlink_file(target, &goes);
            linked.map_err(|error| explain(&goes, error))?;
        } else if path.is_dir() {
            copy(&path, &goes, renamed)?;
        } else {
            let bytes = fs::read(&path).map_err(|error| explain(&path, error))?;
            // Recordings and models are no text.
            let bytes = String::from_utf8(bytes)
                .map_or_else(|other| other.into_bytes(), |text| renamed(&text).into_bytes());
            fs::write(&goes, bytes).map_err(|error| explain(&goes, error))?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_game_has_its_own_name_everywhere() {
        for (like, _) in FROM {
            let root = std::env::temp_dir().join(format!("das-new-{like}-{}", std::process::id()));
            fs::create_dir_all(root.join("games")).unwrap();
            let same = |text: &str| text.to_owned();
            copy(&crate::root().join("games").join(like), &root.join("games").join(like), &same).unwrap();
            new_game(&root, "sky_race", &format!("like={like}")).unwrap();
            let game = root.join("games/sky_race");
            let rules = fs::read_to_string(game.join("server/src/lib.rs")).unwrap();
            assert!(rules.contains("impl Rules for SkyRaceRules") && rules.contains("sky_race_shared::"));
            assert!(game.join("client/sounds/sky_race.sounds").is_file());
            for part in ["shared", "server", "client"] {
                let about = fs::read_to_string(game.join(part).join("Cargo.toml")).unwrap();
                assert!(
                    about.contains(&format!("name = \"sky_race_{part}\""))
                        && !about.to_lowercase().contains(like)
                );
            }
            // Models and recordings come along as they are.
            let files = |name: &str| {
                fs::read_dir(root.join("games").join(name).join("client/assets")).map_or(0, Iterator::count)
            };
            assert_eq!(files(like), files("sky_race"));
            // It never writes over a game.
            assert!(new_game(&root, "sky_race", like).unwrap_err().contains("already"));
            for bad in ["", "Sky", "sky race", "../up", "9lives", "a"] {
                assert!(new_game(&root, bad, "").unwrap_err().contains("cannot be the name"), "{bad}");
            }
            assert!(new_game(&root, "sky", "like=chess").unwrap_err().contains("like=valley"));
            fs::remove_dir_all(root).unwrap();
        }
    }
}
