//! Where each system wants a program to put what it keeps.

use std::{
    path::{Path, PathBuf},
    time::UNIX_EPOCH,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum System {
    Mac,
    Windows,
    Other,
}

const HERE: System = if cfg!(target_os = "macos") {
    System::Mac
} else if cfg!(target_os = "windows") {
    System::Windows
} else {
    System::Other
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Worlds. Nobody wants to lose them.
    Data,
    Settings,
    /// Can go at any time, and is made again.
    Cache,
}

/// The folder of a game for these things. It may not exist yet.
pub fn folder(kind: Kind, game: &str) -> Result<PathBuf, String> {
    let there = |name: &str| std::env::var_os(name).map(PathBuf::from);
    place(HERE, kind, game, &there).ok_or_else(|| {
        let name = if HERE == System::Windows { "APPDATA" } else { "HOME" };
        format!("this system does not say where a program may keep things. Set {name} to a folder")
    })
}

/// The file of a world: the one that somebody asked for, or the usual one of this game.
pub fn world(game: &str, asked: Option<&Path>) -> Result<PathBuf, String> {
    asked.map_or_else(|| Ok(folder(Kind::Data, game)?.join("game.world")), |file| Ok(file.to_owned()))
}

/// Where the graphics card's pipelines for this build of the program are. Those of older builds are taken away, because they
/// are of no use to anybody.
pub fn pipelines(game: &str) -> Result<PathBuf, String> {
    let all = folder(Kind::Cache, game)?.join("pipelines");
    let program = std::env::current_exe().and_then(|path| path.metadata()).ok();
    let changed =
        program.as_ref().and_then(|program| program.modified().ok()?.duration_since(UNIX_EPOCH).ok());
    let own = format!(
        "{:x}-{:x}",
        changed.unwrap_or_default().as_millis(),
        program.map_or(0, |program| program.len())
    );
    for old in std::fs::read_dir(&all).into_iter().flatten().flatten() {
        if old.file_name() != *own {
            // Another one may still use it, or it is gone already. Then the next start tries again.
            let _ = std::fs::remove_dir_all(old.path());
        }
    }
    Ok(all.join(own))
}

fn place(system: System, kind: Kind, game: &str, there: &dyn Fn(&str) -> Option<PathBuf>) -> Option<PathBuf> {
    // The rules of desktop systems on Linux: a path that is not absolute is to be ignored.
    let named = |name| there(name).filter(|path| path.has_root());
    Some(match (system, kind) {
        (System::Mac, Kind::Cache) => named("HOME")?.join("Library/Caches").join(game),
        (System::Mac, _) => named("HOME")?.join("Library/Application Support").join(game),
        (System::Windows, Kind::Cache) => there("LOCALAPPDATA")?.join(game).join("cache"),
        (System::Windows, _) => there("APPDATA")?.join(game),
        (System::Other, kind) => {
            let (name, usual) = match kind {
                Kind::Data => ("XDG_DATA_HOME", ".local/share"),
                Kind::Settings => ("XDG_CONFIG_HOME", ".config"),
                Kind::Cache => ("XDG_CACHE_HOME", ".cache"),
            };
            named(name).or_else(|| Some(named("HOME")?.join(usual)))?.join(game)
        }
    })
}

#[test]
fn every_system_gets_its_own_folders() {
    let at = |system, kind, all: &[(&str, &str)]| {
        let there = |name: &str| all.iter().find(|(own, _)| *own == name).map(|(_, path)| path.into());
        place(system, kind, "rooms", &there).map(|path| path.to_string_lossy().replace('\\', "/"))
    };
    let home = [("HOME", "/home/a")];
    let is = |path: &str| Some(path.to_owned());
    assert_eq!(at(System::Other, Kind::Data, &home), is("/home/a/.local/share/rooms"));
    assert_eq!(at(System::Other, Kind::Settings, &home), is("/home/a/.config/rooms"));
    assert_eq!(at(System::Other, Kind::Cache, &home), is("/home/a/.cache/rooms"));
    let own = [("HOME", "/home/a"), ("XDG_DATA_HOME", "/data"), ("XDG_CACHE_HOME", "not/absolute")];
    assert_eq!(at(System::Other, Kind::Data, &own), is("/data/rooms"));
    assert_eq!(at(System::Other, Kind::Cache, &own), is("/home/a/.cache/rooms"));
    assert_eq!(at(System::Mac, Kind::Data, &home), is("/home/a/Library/Application Support/rooms"));
    assert_eq!(at(System::Mac, Kind::Cache, &home), is("/home/a/Library/Caches/rooms"));
    let windows = [("APPDATA", "C:/a/Roaming"), ("LOCALAPPDATA", "C:/a/Local")];
    assert_eq!(at(System::Windows, Kind::Settings, &windows), is("C:/a/Roaming/rooms"));
    assert_eq!(at(System::Windows, Kind::Cache, &windows), is("C:/a/Local/rooms/cache"));
    assert_eq!(at(System::Other, Kind::Data, &[]), None);
}
