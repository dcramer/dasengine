//! The files of a game on disk.

use das_client::batches::Batch;
use std::{
    fs::File,
    io::{BufReader, Read, Seek, SeekFrom},
    path::{Path, PathBuf},
};

/// Bytes that go to the player at once.
const PART: usize = 1 << 18;

/// Knows where the models and recordings of a game are.
#[derive(Clone, Debug)]
pub struct AssetStore {
    root: Option<PathBuf>,
    /// Where it looked, for whoever misses something.
    looked: Vec<PathBuf>,
}

/// Why finer parts of a model did not come.
#[derive(Debug, PartialEq, Eq)]
pub enum Lost {
    /// The file is not there, and never will be.
    Gone,
    Broken(String),
}

impl AssetStore {
    /// Takes the first of these that is there: the folder that somebody asked for, that in a Mac's bundle, `assets` next to the
    /// program, and `games/NAME/client/assets` of the project that the program or the terminal is in.
    ///
    /// # Errors
    /// If somebody asked for a folder that is not there. Without any folder it goes on, because a small game needs none.
    pub fn find(game: &str, asked: Option<&Path>) -> Result<Self, String> {
        let program = std::env::current_exe().unwrap_or_default();
        // The program itself, and not a link to it on the desktop.
        let program = program.canonicalize().unwrap_or(program);
        Self::find_from(game, asked, &program, &std::env::current_dir().unwrap_or_default())
    }

    fn find_from(game: &str, asked: Option<&Path>, program: &Path, terminal: &Path) -> Result<Self, String> {
        if let Some(asked) = asked {
            if !asked.is_dir() {
                return Err(format!(
                    "there is no folder {}. Give --assets one with .pack files",
                    asked.display()
                ));
            }
            return Ok(Self { root: Some(asked.to_owned()), looked: vec![asked.to_owned()] });
        }
        let beside = program.parent().unwrap_or(Path::new("."));
        let mut looked = Vec::new();
        if beside.ends_with("Contents/MacOS") {
            looked.push(beside.with_file_name("Resources").join("assets"));
        }
        looked.push(beside.join("assets"));
        let own = Path::new("games").join(game);
        let order = [beside, terminal];
        #[cfg(fault = "the_terminal_decides_which_models_there_are")]
        let order = [terminal, beside];
        for from in order {
            // The project, also if this game has no folder for them.
            let project = from.ancestors().find(|folder| folder.join(&own).is_dir());
            looked.extend(project.map(|project| project.join(&own).join("client/assets")));
        }
        looked.dedup();
        Ok(Self { root: looked.iter().find(|path| path.is_dir()).cloned(), looked })
    }

    /// Where a file is, if it is there.
    ///
    /// # Errors
    /// If it is not. It says where it looked, and what to do.
    pub fn path(&self, file: &str) -> Result<PathBuf, String> {
        let path = self.root.as_ref().map(|root| root.join(file));
        path.filter(|path| path.is_file()).ok_or_else(|| {
            let looked: Vec<String> = self.looked.iter().map(|path| path.display().to_string()).collect();
            let looked = self.root.as_ref().map_or(looked.join(" and "), |root| root.display().to_string());
            format!(
                "there is no {file} in {looked}. Put it there, make it with cargo das import, or say where it is with --assets"
            )
        })
    }

    /// The file with the finer parts of `name.pack`. It may not be there: then the game was built again.
    pub(crate) fn later(&self, name: &str, sum: u64) -> PathBuf {
        self.root.clone().unwrap_or_default().join(format!("{name}.{sum:016x}.later"))
    }
}

/// Reads a squeezed file from beginning to end. `take` gets its parts, and says whether to go on.
pub fn unpack(path: &Path, mut take: impl FnMut(Vec<u8>) -> bool) -> Result<(), String> {
    let explain =
        |error: std::io::Error| format!("{}: {error}. Make it again with: cargo das import", path.display());
    let mut file =
        flate2::bufread::GzDecoder::new(BufReader::with_capacity(PART, File::open(path).map_err(explain)?));
    loop {
        let mut part = Vec::with_capacity(PART);
        file.by_ref().take(PART as u64).read_to_end(&mut part).map_err(explain)?;
        if part.is_empty() || !take(part) {
            return Ok(());
        }
    }
}

/// Reads pieces that lie side by side, each no longer squeezed.
pub fn cut(path: &Path, batch: &Batch) -> Result<Vec<Vec<u8>>, Lost> {
    let explain = |error: std::io::Error| match error.kind() {
        std::io::ErrorKind::NotFound => Lost::Gone,
        _ => Lost::Broken(format!("{}: {error}", path.display())),
    };
    let (from, to) = batch.ends();
    let mut file = File::open(path).map_err(explain)?;
    file.seek(SeekFrom::Start(from as u64)).map_err(explain)?;
    let mut bytes = vec![0; to - from];
    file.read_exact(&mut bytes).map_err(explain)?;
    let open = |wish: &das_client::batches::Wish| {
        let start = wish.at - from;
        let mut plain = Vec::new();
        flate2::read::GzDecoder::new(&bytes[start..start + wish.length])
            .read_to_end(&mut plain)
            .map_err(explain)?;
        Ok(plain)
    };
    batch.0.iter().map(open).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn files_are_found_where_the_game_was_put() {
        let root = std::env::temp_dir().join(format!("das_desktop-assets-{}", std::process::id()));
        let make = |path: &str| fs::create_dir_all(root.join(path)).unwrap();
        make("asked");
        make("project/games/rooms/client");
        make("project/target/debug");
        let find = |asked: Option<&str>, program: &str, terminal: &str| {
            let asked = asked.map(|path| root.join(path));
            AssetStore::find_from("rooms", asked.as_deref(), &root.join(program), &root.join(terminal))
        };
        let is = |store: &AssetStore, path: &str| assert_eq!(store.root, Some(root.join(path)));

        // A small game has none, and nobody minds until something is missing.
        let none = find(None, "project/target/debug/rooms_app", "").unwrap();
        assert_eq!(none.root, None);
        let said = none.path("a.pack").unwrap_err();
        assert!(
            said.contains("a.pack") && said.contains("rooms/client/assets") && said.contains("--assets"),
            "{said}"
        );

        // From the least to the most wanted.
        make("project/games/rooms/client/assets");
        is(&find(None, "elsewhere/rooms_app", "project").unwrap(), "project/games/rooms/client/assets");
        is(&find(None, "project/target/debug/rooms_app", "").unwrap(), "project/games/rooms/client/assets");
        // Another copy of the project, in which somebody only happens to be.
        make("other/games/rooms/client/assets");
        is(
            &find(None, "project/target/debug/rooms_app", "other").unwrap(),
            "project/games/rooms/client/assets",
        );
        make("project/target/debug/assets");
        is(&find(None, "project/target/debug/rooms_app", "project").unwrap(), "project/target/debug/assets");
        make("Rooms.app/Contents/MacOS/assets");
        make("Rooms.app/Contents/Resources/assets");
        is(
            &find(None, "Rooms.app/Contents/MacOS/rooms_app", "").unwrap(),
            "Rooms.app/Contents/Resources/assets",
        );
        is(&find(Some("asked"), "project/target/debug/rooms_app", "project").unwrap(), "asked");
        assert!(find(Some("nowhere"), "a", "").unwrap_err().contains("no folder"));

        fs::write(root.join("asked/a.pack"), "x").unwrap();
        let store = find(Some("asked"), "a", "").unwrap();
        assert_eq!(store.path("a.pack"), Ok(root.join("asked/a.pack")));
        assert!(store.path("b.pack").is_err());
        fs::remove_dir_all(root).unwrap();
    }
}
