//! Takes the files of a game apart for its page, so that a browser fetches only what it shows.

use das_asset::apart;
use flate2::{Compression, read::GzDecoder, write::GzEncoder};
use std::{
    collections::BTreeSet,
    fs,
    io::{Read, Write},
    path::Path,
    sync::Mutex,
};

/// Changes when the same file would be taken apart in another way, so that all of them are made again.
const WAY: u32 = 1;
/// More than this makes nothing smaller, and takes several times as long.
const HARD: u32 = 6;
/// At most so many at the same time.
const THREADS: usize = 4;

/// `words` are the folder of a page and files of models. Next to each `NAME.pack` there comes a `NAME.SUM.later`. What
/// belongs to no file any more goes, and what is there already stays.
pub fn pieces(words: &[String]) -> Result<(), String> {
    let (web, packs) =
        words.split_first().ok_or("say which folder the page is in, and which files go there")?;
    let web = Path::new(web);
    let left = Mutex::new(packs.iter());
    let kept = Mutex::new(BTreeSet::new());
    let threads = std::thread::available_parallelism().map_or(1, usize::from).min(THREADS);
    let work = || -> Result<(), String> {
        loop {
            let next = left.lock().map_err(|_| "another file failed")?.next();
            let Some(pack) = next else { return Ok(()) };
            let names = one(web, Path::new(pack)).map_err(|problem| format!("{pack}: {problem}"))?;
            kept.lock().map_err(|_| "another file failed")?.extend(names);
        }
    };
    std::thread::scope(|scope| {
        let all: Vec<_> = (0..threads).map(|_| scope.spawn(work)).collect();
        all.into_iter().try_for_each(|one| one.join().map_err(|_| "a thread stopped".to_owned())?)
    })?;
    let kept = kept.into_inner().map_err(|_| "a thread stopped")?;
    for entry in fs::read_dir(web).map_err(|error| format!("{}: {error}", web.display()))?.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let ours = [".pack", ".later", ".pack.from"].iter().any(|end| name.ends_with(end));
        if ours && !kept.contains(&name) {
            fs::remove_file(entry.path()).map_err(|error| format!("{name}: {error}"))?;
        }
    }
    Ok(())
}

/// Returns the names of the files that belong to it.
fn one(web: &Path, pack: &Path) -> Result<[String; 3], String> {
    let explain = |error: std::io::Error| error.to_string();
    let name = pack.file_stem().and_then(|name| name.to_str()).ok_or("it needs a plain name")?;
    let bytes = fs::read(pack).map_err(explain)?;
    // FNV-1a over whole numbers, which is quick enough for hundreds of megabytes.
    let mix = |sum: u64, part: &[u8]| {
        let number = part.iter().fold(0, |number, byte| number << 8 | u64::from(*byte));
        (sum ^ number).wrapping_mul(0x0100_0000_01b3).rotate_left(23)
    };
    let sum = bytes.chunks(8).fold(bytes.len() as u64, mix);
    let from = format!(".{name}.pack.from");
    let note = fs::read_to_string(web.join(&from)).unwrap_or_default();
    let note: Vec<&str> = note.lines().collect();
    let source = format!("{WAY} {sum:016x}");
    if let [known, later] = note[..]
        && known == source
        && web.join(later).is_file()
        && web.join(format!("{name}.pack")).is_file()
    {
        return Ok([format!("{name}.pack"), later.to_owned(), from]);
    }
    let mut plain = Vec::new();
    GzDecoder::new(&bytes[..]).read_to_end(&mut plain).map_err(explain)?;
    let squeeze = |bytes: &[u8]| {
        let mut out = GzEncoder::new(Vec::new(), Compression::new(HARD));
        // Writing into memory cannot fail.
        let _ = out.write_all(bytes);
        out.finish().unwrap_or_default()
    };
    let (first, second, sum) = apart(&plain, squeeze)?;
    let later = format!("{name}.{sum:016x}.later");
    // The note comes last, so that nobody believes in half a file.
    let _ = fs::remove_file(web.join(&from));
    fs::write(web.join(&later), second).map_err(explain)?;
    fs::write(web.join(format!("{name}.pack")), squeeze(&first)).map_err(explain)?;
    fs::write(web.join(&from), format!("{source}\n{later}\n")).map_err(explain)?;
    Ok([format!("{name}.pack"), later, from])
}
