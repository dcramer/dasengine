//! The files of the page, sent once and then only when they changed.

use flate2::{Compression, write::GzEncoder};
use std::{
    collections::BTreeMap,
    io::{Read, Seek, SeekFrom, Write},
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

/// Some of the bytes of a file.
#[derive(Debug, PartialEq, Eq)]
pub struct Cut {
    pub at: u64,
    pub bytes: Vec<u8>,
    /// How long the whole file is.
    pub whole: u64,
}

/// The ending of files with the finer parts of models. Their name changes whenever what is in them does.
const LATER: &str = ".later";
/// At most so much at once, so that nobody fills our memory with one short question. A page asks for a megabyte or two.
const MOST_AT_ONCE: u64 = 64 << 20;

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

    /// The name of a file in the folder, if a path may lead to one. Plain names only, so that none can climb out of it.
    fn name(path: &str) -> Option<&str> {
        let name = if path == "/" { "index.html" } else { path.strip_prefix('/')? };
        let plain = |c: char| c.is_ascii_alphanumeric() || "._-/".contains(c);
        let hides = |part: &str| part.is_empty() || part.starts_with('.');
        (name.chars().all(plain) && !name.split('/').any(hides)).then_some(name)
    }

    /// Whether a path is that of a file with the finer parts of models. A browser fetches [`cut`](Self::cut)s of it.
    pub fn comes_in_cuts(path: &str) -> bool {
        path.ends_with(LATER)
    }

    /// Some bytes of a file with the finer parts of models. `asked` is what the browser wants, such as `bytes=100-299`, where
    /// both ends count. The error is how long the file is, if that lies outside of it.
    pub fn cut(&self, path: &str, asked: &str) -> Option<Result<Cut, u64>> {
        let name = Self::name(path).filter(|name| name.ends_with(LATER))?;
        let mut file = std::fs::File::open(self.folder.join(name)).ok()?;
        let about = file.metadata().ok().filter(std::fs::Metadata::is_file)?;
        let whole = about.len();
        let number = |text: &str| text.trim().parse::<u64>().ok();
        let ends = asked.trim().strip_prefix("bytes=").and_then(|ends| ends.split_once('-'));
        let ends = ends.and_then(|(from, to)| Some((number(from)?, number(to)?)));
        let good = |(from, to): &(u64, u64)| from <= to && *from < whole && to - from < MOST_AT_ONCE;
        #[cfg(fault = "a_cut_may_be_anything")]
        let good = |_: &(u64, u64)| good(&(0, 0));
        let Some((at, to)) = ends.filter(good) else { return Some(Err(whole)) };
        let to = to.min(whole - 1);
        let mut bytes = Vec::new();
        file.seek(SeekFrom::Start(at)).ok()?;
        file.take((to + 1).saturating_sub(at)).read_to_end(&mut bytes).ok()?;
        Some(Ok(Cut { at, bytes, whole }))
    }

    /// `known` is the tag of the file that the browser kept from its last visit. `unpacks` says that it knows gzip.
    pub fn find(&self, path: &str, known: Option<&str>, unpacks: bool) -> Option<Found> {
        let name = Self::name(path)?;
        // Models and programs shrink to a third or less. Pictures do not.
        let (kind, shrinks) = match name.rsplit('.').next()? {
            "html" => ("text/html; charset=utf-8", true),
            "js" => ("text/javascript", true),
            "css" => ("text/css", true),
            "wasm" => ("application/wasm", true),
            "png" => ("image/png", false),
            "ico" => ("image/x-icon", false),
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
    fn a_browser_gets_the_bytes_it_asks_for_and_no_others() {
        let folder = folder("cuts");
        let bytes: Vec<u8> = (0..1000_u32).map(|i| (i * 7 % 251) as u8).collect();
        std::fs::write(folder.join("rocks.12.later"), &bytes).unwrap();
        std::fs::write(folder.join("index.html"), &bytes).unwrap();
        let files = Files::new(&folder);
        let cut = |asked: &str| files.cut("/rocks.12.later", asked).unwrap();
        for (from, to) in [(0, 0), (0, 999), (100, 299), (999, 999)] {
            let found = cut(&format!("bytes={from}-{to}")).unwrap();
            assert_eq!((found.at, found.whole), (from as u64, 1000));
            assert!(found.bytes == bytes[from..=to], "{from} to {to}");
        }
        // It ends where the file does.
        assert!(cut("bytes=900-5000").unwrap().bytes == bytes[900..]);
        let most = u64::MAX;
        for bad in [
            "",
            "bytes=",
            "bytes=5",
            "bytes=-5",
            "bytes=9-3",
            "bytes=1000-1001",
            "bytes=0-1,4-5",
            "lines=0-1",
        ]
        .map(str::to_owned)
        .into_iter()
        .chain([format!("bytes=0-{most}"), format!("bytes={most}-{most}")])
        {
            assert_eq!(cut(&bad), Err(1000), "\"{bad}\"");
        }
        assert_eq!(files.cut("/rocks.13.later", "bytes=0-1"), None, "that one is gone");
        assert_eq!(files.cut("/index.html", "bytes=0-1"), None);
        assert_eq!(files.cut("/../rocks.12.later", "bytes=0-1"), None);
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
