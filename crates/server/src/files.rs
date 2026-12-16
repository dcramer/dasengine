//! The files of the page, sent once and then only when they changed.

use flate2::{Compression, write::GzEncoder};
use std::{
    collections::BTreeMap,
    io::Write,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::UNIX_EPOCH,
};

/// Imported models. They are packed already, and the browser unpacks them while they arrive.
const PACK: &str = "application/x-das-pack";

/// What a browser gets for a path.
#[derive(Debug, PartialEq)]
pub struct Found {
    pub kind: &'static str,
    /// Changes whenever the file does.
    pub tag: String,
    /// `None` if the browser has this very file already.
    pub body: Option<Arc<Vec<u8>>>,
    /// The body is packed with gzip.
    pub packed: bool,
}

type Kept = (String, Arc<Vec<u8>>);

pub struct Files {
    folder: PathBuf,
    /// The packed form of what was asked for, and the tag it belongs to.
    packed: Mutex<BTreeMap<String, Kept>>,
}

impl Files {
    pub fn new(folder: &Path) -> Self {
        Self { folder: folder.to_owned(), packed: Mutex::default() }
    }

    /// Whether the page is of this version.
    pub fn is_of(&self, version: &str) -> bool {
        let page = std::fs::read_to_string(self.folder.join("index.html"));
        page.is_ok_and(|page| page.contains(&format!("content=\"{version}\"")))
    }

    /// `known` is the tag of the file that the browser kept from its last visit. `unpacks` says that it knows gzip.
    pub fn find(&self, path: &str, known: Option<&str>, unpacks: bool) -> Option<Found> {
        let name = if path == "/" { "index.html" } else { path.strip_prefix('/')? };
        // Plain names only, so that no path can climb out of the folder.
        let plain = |c: char| c.is_ascii_alphanumeric() || "._-/".contains(c);
        if !name.chars().all(plain) || name.split('/').any(|part| part.is_empty() || part.starts_with('.')) {
            return None;
        }
        // Models and programs shrink to a third or less. Pictures do not.
        let (kind, shrinks) = match name.rsplit('.').next()? {
            "html" => ("text/html; charset=utf-8", true),
            "js" => ("text/javascript", true),
            "css" => ("text/css", true),
            "wasm" => ("application/wasm", true),
            "png" => ("image/png", false),
            "pack" => (PACK, false),
            _ => ("application/octet-stream", false),
        };
        let path = self.folder.join(name);
        let about = std::fs::metadata(&path).ok().filter(std::fs::Metadata::is_file)?;
        let age = about.modified().ok()?.duration_since(UNIX_EPOCH).ok()?.as_nanos();
        let tag = format!("\"{age:x}-{:x}\"", about.len());
        #[cfg(not(fault = "a_changed_file_stays_old"))]
        let same = known.is_some_and(|known| known.split(',').any(|known| known.trim() == tag));
        #[cfg(fault = "a_changed_file_stays_old")]
        let same = known.is_some();
        if same {
            return Some(Found { kind, tag, body: None, packed: false });
        }
        let packed = kind == PACK || shrinks && unpacks;
        let body = if shrinks && unpacks {
            self.pack(name, &path, &tag)?
        } else {
            std::fs::read(&path).ok()?.into()
        };
        Some(Found { kind, tag, body: Some(body), packed })
    }

    /// Packs a file the first time it is asked for.
    fn pack(&self, name: &str, path: &Path, tag: &str) -> Option<Arc<Vec<u8>>> {
        let mut all = self.packed.lock().ok()?;
        if let Some((_, body)) = all.get(name).filter(|(known, _)| known == tag) {
            return Some(body.clone());
        }
        let mut packer = GzEncoder::new(Vec::new(), Compression::new(8));
        packer.write_all(&std::fs::read(path).ok()?).ok()?;
        let body = Arc::new(packer.finish().ok()?);
        all.insert(name.to_owned(), (tag.to_owned(), body.clone()));
        Some(body)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use flate2::read::GzDecoder;
    use std::io::Read;

    fn folder(name: &str) -> PathBuf {
        let folder = std::env::temp_dir().join(format!("das-files-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        folder
    }

    #[test]
    fn a_file_is_sent_once_and_again_when_it_changed() {
        let folder = folder("once");
        let program = b"the same words again and again ".repeat(200);
        std::fs::write(folder.join("client.wasm"), &program).unwrap();
        let files = Files::new(&folder);
        let first = files.find("/client.wasm", None, true).unwrap();
        let body = first.body.unwrap();
        assert!(first.packed && body.len() * 10 < program.len(), "{} bytes", body.len());
        let mut plain = Vec::new();
        GzDecoder::new(&body[..]).read_to_end(&mut plain).unwrap();
        assert!(plain == program);
        // The next visit.
        let again = files.find("/client.wasm", Some(&first.tag), true).unwrap();
        assert_eq!((again.body, &again.tag), (None, &first.tag));
        // A new version, as after an update of the game.
        std::fs::write(folder.join("client.wasm"), b"new").unwrap();
        let new = files.find("/client.wasm", Some(&first.tag), false).unwrap();
        assert_eq!((new.body.as_deref(), new.packed), (Some(&b"new".to_vec()), false));
        assert_ne!(new.tag, first.tag);
        let new = files.find("/client.wasm", Some(&first.tag), true).unwrap();
        assert!(new.packed && new.body.unwrap() != body, "the packed form is of the old file");
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn nothing_outside_the_folder_can_be_read() {
        let folder = folder("outside");
        std::fs::create_dir_all(folder.join("web")).unwrap();
        std::fs::write(folder.join("secret.html"), b"no").unwrap();
        std::fs::write(folder.join("web/.hidden"), b"no").unwrap();
        std::fs::write(folder.join("web/index.html"), b"yes").unwrap();
        let files = Files::new(&folder.join("web"));
        assert!(files.find("/", None, false).is_some());
        for path in
            ["/../secret.html", "/./index.html", "//index.html", "/.hidden", "/%2e%2e/secret.html", "/", ""]
                .into_iter()
                .filter(|path| *path != "/")
        {
            assert_eq!(files.find(path, None, false), None, "{path}");
        }
        assert_eq!(files.find("/web", None, false), None);
        std::fs::remove_dir_all(folder).unwrap();
    }
}
