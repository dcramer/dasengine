//! What a player chose, and who they are. A text file with one `name=value` in each line, under the same names as in a
//! browser's store.

use das_net::Key;
use std::{
    collections::BTreeMap,
    fs,
    hash::{BuildHasher, RandomState},
    path::PathBuf,
};

/// The secret that says who this is, as 32 letters and digits.
pub const KEY: &str = "das-key";
/// Which key does what. See `das_client::Keys::kept`.
pub const KEYS: &str = "das-keys";
pub const LANGUAGE: &str = "das-language";

#[derive(Debug, Default)]
pub struct Settings {
    /// `None` keeps nothing, for tests and pictures.
    file: Option<PathBuf>,
    all: BTreeMap<String, String>,
}

impl Settings {
    /// Reads them. Without a file there are none so far.
    pub fn open(file: PathBuf) -> Result<Self, String> {
        let text = match fs::read_to_string(&file) {
            Ok(text) => text,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => String::new(),
            Err(error) => {
                return Err(format!(
                    "cannot read the settings in {} ({error}). Take the file away to begin with new ones",
                    file.display()
                ));
            }
        };
        Ok(Self { file: Some(file), all: read(&text) })
    }

    pub fn get(&self, name: &str) -> Option<&str> {
        self.all.get(name).map(String::as_str)
    }

    pub fn all(&self) -> impl Iterator<Item = (&str, &str)> {
        self.all.iter().map(|(name, value)| (name.as_str(), value.as_str()))
    }

    /// Changes one, and writes all of them down if it is another than before.
    pub fn set(&mut self, name: &str, value: &str) -> Result<(), String> {
        if self.get(name) == Some(value) {
            return Ok(());
        }
        self.all.insert(name.to_owned(), value.to_owned());
        self.write()
    }

    /// Everything goes, also who this is.
    pub fn forget(&mut self) -> Result<(), String> {
        self.all.clear();
        self.write()
    }

    /// Who this is. It is made at the first visit.
    pub fn key(&mut self) -> Result<Key, String> {
        if let Some(key) = self.get(KEY).and_then(key_of) {
            return Ok(key);
        }
        // The system's own chance is in every `RandomState`.
        let half = || RandomState::new().hash_one(KEY).to_le_bytes();
        let mut key = Key::default();
        key[..8].copy_from_slice(&half());
        key[8..].copy_from_slice(&half());
        self.set(KEY, &key.iter().map(|byte| format!("{byte:02x}")).collect::<String>())?;
        Ok(key)
    }

    fn write(&self) -> Result<(), String> {
        let Some(file) = &self.file else { return Ok(()) };
        let work = || {
            file.parent().map_or(Ok(()), fs::create_dir_all)?;
            // First beside it, so that nobody ever finds half a file.
            let new = file.with_extension("new");
            fs::write(&new, written(&self.all))?;
            fs::rename(&new, file)
        };
        work().map_err(|error| {
            format!("cannot keep the settings in {} ({error}). Is the folder writable?", file.display())
        })
    }
}

fn key_of(text: &str) -> Option<Key> {
    let digits = text.as_bytes();
    if digits.len() != 32 || !digits.iter().all(u8::is_ascii_hexdigit) {
        return None;
    }
    let mut key = Key::default();
    for (i, byte) in key.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&text[i * 2..i * 2 + 2], 16).ok()?;
    }
    Some(key)
}

/// `%`, `=` and line ends would be taken for something else.
fn safe(text: &str) -> String {
    #[cfg(fault = "settings_lose_line_ends")]
    return text.to_owned();
    #[cfg(not(fault = "settings_lose_line_ends"))]
    text.replace('%', "%25").replace('=', "%3D").replace('\n', "%0A").replace('\r', "%0D")
}

fn plain(text: &str) -> String {
    text.replace("%0D", "\r").replace("%0A", "\n").replace("%3D", "=").replace("%25", "%")
}

fn written(all: &BTreeMap<String, String>) -> String {
    all.iter().map(|(name, value)| format!("{}={}\n", safe(name), safe(value))).collect()
}

/// Lines that say nothing are left out.
fn read(text: &str) -> BTreeMap<String, String> {
    let lines = text.lines().filter_map(|line| line.split_once('='));
    lines.map(|(name, value)| (plain(name.trim()), plain(value))).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_are_there_the_next_time() {
        let folder = std::env::temp_dir().join(format!("das_desktop-settings-{}", std::process::id()));
        let file = folder.join("deep/settings");
        let mut settings = Settings::open(file.clone()).unwrap();
        let key = settings.key().unwrap();
        settings.set(KEYS, "jump=KeyJ,PadA;run=").unwrap();
        settings.set("a = name", "two\nlines, 100% and %0A\r").unwrap();
        settings.set("volume", "0.7").unwrap();
        settings.set("volume", "").unwrap();
        let mut again = Settings::open(file.clone()).unwrap();
        assert_eq!(again.all().collect::<Vec<_>>(), settings.all().collect::<Vec<_>>());
        assert_eq!(again.get("a = name"), Some("two\nlines, 100% and %0A\r"));
        assert_eq!(again.key().unwrap(), key, "the same person");
        assert_ne!(Settings::default().key().unwrap(), key, "and nobody else");
        again.forget().unwrap();
        assert_eq!(Settings::open(file.clone()).unwrap().all().count(), 0);
        fs::write(&file, "nonsense\n\ndas-key=short\nvolume=0.5").unwrap();
        let mut damaged = Settings::open(file).unwrap();
        assert_eq!(damaged.get("volume"), Some("0.5"));
        assert_ne!(damaged.key().unwrap(), Key::default(), "a broken key is replaced");
        fs::remove_dir_all(folder).unwrap();
    }
}
