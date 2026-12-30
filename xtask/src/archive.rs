//! Puts a folder into one file: `.tar.gz` for Linux and `.zip` for Windows. The same folder gives the same bytes on every
//! computer, and no other program is needed. Windows brings none that makes a zip on Linux, and Linux often has no `zip`.

use flate2::{Compression, Crc, write::DeflateEncoder, write::GzEncoder};
use std::{fs, io::Write, path::Path};

/// One file of a folder, with its name in the archive. Folders come out of those names by themselves.
struct Entry {
    name: String,
    bytes: Vec<u8>,
    is_program: bool,
}

/// All files below a folder in the order of their names, each beginning with the name of the folder itself.
fn entries(folder: &Path) -> Result<Vec<Entry>, String> {
    fn add(folder: &Path, name: &str, to: &mut Vec<Entry>) -> std::io::Result<()> {
        let mut all: Vec<_> = fs::read_dir(folder)?.collect::<Result<_, _>>()?;
        all.sort_by_key(fs::DirEntry::file_name);
        for entry in all {
            let (path, name) = (entry.path(), format!("{name}/{}", entry.file_name().to_string_lossy()));
            // What stands behind a link, since the link would lead nowhere on another computer.
            let about = fs::metadata(&path)?;
            if about.is_dir() {
                add(&path, &name, to)?;
            } else {
                to.push(Entry { name, bytes: fs::read(&path)?, is_program: is_program(&about) });
            }
        }
        Ok(())
    }
    let mut all = Vec::new();
    let name = folder.file_name().unwrap_or_default().to_string_lossy();
    add(folder, &name, &mut all).map_err(|error| format!("cannot read {}: {error}", folder.display()))?;
    Ok(all)
}

#[cfg(unix)]
fn is_program(about: &fs::Metadata) -> bool {
    std::os::unix::fs::PermissionsExt::mode(&about.permissions()) & 0o111 != 0
}

/// Windows knows programs by their names.
#[cfg(not(unix))]
fn is_program(_: &fs::Metadata) -> bool {
    false
}

/// Writes it beside its place first, so that nobody ever finds half of one.
fn save(file: &Path, bytes: &[u8]) -> Result<(), String> {
    let new = file.with_extension("new");
    fs::write(&new, bytes)
        .and_then(|()| fs::rename(&new, file))
        .map_err(|error| format!("cannot write {}: {error}. Is there room?", file.display()))
}

/// `time` is in seconds since 1970, and stands at every file.
pub fn tar(folder: &Path, file: &Path, time: u64) -> Result<(), String> {
    let mut out = GzEncoder::new(Vec::new(), Compression::best());
    for Entry { name, bytes, is_program } in entries(folder)? {
        let mode = if is_program { 0o755 } else { 0o644 };
        out.write_all(&tar_head(&name, mode, bytes.len(), time)?).map_err(|error| error.to_string())?;
        out.write_all(&bytes).map_err(|error| error.to_string())?;
        let rest = bytes.len().next_multiple_of(512) - bytes.len();
        out.write_all(&vec![0; rest]).map_err(|error| error.to_string())?;
    }
    // Two empty blocks are the end.
    out.write_all(&[0; 1024]).map_err(|error| error.to_string())?;
    save(file, &out.finish().map_err(|error| error.to_string())?)
}

/// What stands before each file, in the form that every tar has read since 1988.
fn tar_head(name: &str, mode: u32, size: usize, time: u64) -> Result<[u8; 512], String> {
    // Long names are in two parts, cut at a slash.
    let cuts = name.match_indices('/').map(|(at, _)| at);
    let (before, last) = if name.len() <= 100 {
        ("", name)
    } else {
        cuts.filter(|at| *at <= 155 && name.len() - at - 1 <= 100)
            .map(|at| (&name[..at], &name[at + 1..]))
            .next()
            .ok_or_else(|| format!("the name {name} is too long for an archive. Give it a shorter one"))?
    };
    if size >= 1 << 33 {
        return Err(format!("{name} has over 8 GB, which is too much for an archive. Split it"));
    }
    let mut head = [0; 512];
    let mut put = |at: usize, text: &str| head[at..at + text.len()].copy_from_slice(text.as_bytes());
    put(0, last);
    put(100, &format!("{mode:07o}"));
    put(108, "0000000");
    put(116, "0000000");
    put(124, &format!("{size:011o}"));
    put(136, &format!("{time:011o}"));
    // The sum counts itself as spaces.
    put(148, "        ");
    put(156, "0");
    put(257, "ustar\x0000");
    put(345, before);
    let sum: u32 = head.iter().map(|byte| u32::from(*byte)).sum();
    head[148..156].copy_from_slice(format!("{sum:06o}\0 ").as_bytes());
    Ok(head)
}

/// See [`tar`].
pub fn zip(folder: &Path, file: &Path, time: u64) -> Result<(), String> {
    let (mut out, mut list) = (Vec::new(), Vec::new());
    let all = entries(folder)?;
    let too_large =
        || "a zip has room for 4 GB and 65,000 files, and this is more. Leave something out".to_owned();
    let count = u16::try_from(all.len()).map_err(|_| too_large())?;
    let small = |size: usize| u32::try_from(size).map_err(|_| too_large());
    for Entry { name, bytes, is_program } in all {
        let mut sum = Crc::new();
        sum.update(&bytes);
        let mut squeezed = DeflateEncoder::new(Vec::new(), Compression::best());
        squeezed.write_all(&bytes).map_err(|error| error.to_string())?;
        let squeezed = squeezed.finish().map_err(|error| error.to_string())?;
        // Models and recordings are squeezed already.
        let (way, body) = if squeezed.len() < bytes.len() { (8_u16, &squeezed) } else { (0, &bytes) };
        let at = small(out.len())?;
        // The same in both places: version 2.0, names in UTF-8, how, when, and how much.
        let mut about = Vec::new();
        for part in [20, 1 << 11, way] {
            about.extend(part.to_le_bytes());
        }
        about.extend(dos_time(time).to_le_bytes());
        for part in [sum.sum(), small(body.len())?, small(bytes.len())?] {
            about.extend(part.to_le_bytes());
        }
        about.extend(
            u16::try_from(name.len()).map_err(|_| format!("the name {name} is too long"))?.to_le_bytes(),
        );
        about.extend([0; 2]);
        out.extend(b"PK\x03\x04");
        out.extend(&about);
        out.extend(name.as_bytes());
        out.extend(body);
        list.extend(b"PK\x01\x02");
        // Made on Unix, so that programs stay programs.
        list.extend([20, 3]);
        list.extend(&about);
        list.extend([0; 6]);
        let mode: u32 = if is_program { 0o100_755 } else { 0o100_644 };
        list.extend((mode << 16).to_le_bytes());
        list.extend(at.to_le_bytes());
        list.extend(name.as_bytes());
    }
    let (at, length) = (small(out.len())?, small(list.len())?);
    out.extend(list);
    out.extend(b"PK\x05\x06\0\0\0\0");
    out.extend(count.to_le_bytes());
    out.extend(count.to_le_bytes());
    out.extend(length.to_le_bytes());
    out.extend(at.to_le_bytes());
    out.extend([0; 2]);
    small(out.len())?;
    save(file, &out)
}

/// The date in the upper half and the time in the lower one, both from before anybody thought of 2108.
fn dos_time(seconds: u64) -> u32 {
    let (mut days, second) = ((seconds / 86_400) as u32, (seconds % 86_400) as u32);
    let mut year = 1970;
    let leap = |year: u32| year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400));
    while days >= 365 + u32::from(leap(year)) {
        days -= 365 + u32::from(leap(year));
        year += 1;
    }
    let mut month = 0;
    let long = [31, 28 + u32::from(leap(year)), 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    while days >= long[month] {
        days -= long[month];
        month += 1;
    }
    if !(1980..2108).contains(&year) {
        return (1 << 21) | (1 << 16);
    }
    ((year - 1980) << 25)
        | ((month as u32 + 1) << 21)
        | ((days + 1) << 16)
        | ((second / 3600) << 11)
        | ((second / 60 % 60) << 5)
        | (second % 60 / 2)
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use flate2::read::{DeflateDecoder, GzDecoder};
    use std::{collections::BTreeMap, io::Read};

    type Files = BTreeMap<String, (Vec<u8>, u32)>;

    fn number(bytes: &[u8]) -> usize {
        bytes.iter().rev().fold(0, |all, byte| all << 8 | usize::from(*byte))
    }

    /// Every file of a zip by its name, with its rights. Reads the list at the end, as Windows does.
    pub fn unzip(bytes: &[u8]) -> Files {
        let end = &bytes[bytes.len() - 22..];
        assert_eq!(&end[..4], b"PK\x05\x06");
        let mut list = &bytes[number(&end[16..20])..];
        let mut all = Files::new();
        for _ in 0..number(&end[10..12]) {
            assert_eq!(&list[..4], b"PK\x01\x02");
            let (name, at) = (number(&list[28..30]), number(&list[42..46]));
            let (length, size) = (number(&list[20..24]), number(&list[24..28]));
            let own = &bytes[at..];
            assert_eq!(&own[..4], b"PK\x03\x04");
            assert_eq!(own[4..30], list[6..32], "both say the same");
            let from = 30 + number(&own[26..28]);
            let body = &own[from..from + length];
            let mut plain = Vec::new();
            match number(&own[8..10]) {
                0 => plain.extend(body),
                _ => _ = DeflateDecoder::new(body).read_to_end(&mut plain).unwrap(),
            }
            let mut sum = Crc::new();
            sum.update(&plain);
            assert_eq!((plain.len(), sum.sum() as usize), (size, number(&list[16..20])));
            let rights = (number(&list[38..42]) >> 16) as u32 & 0o777;
            all.insert(String::from_utf8(list[46..46 + name].to_vec()).unwrap(), (plain, rights));
            list = &list[46 + name..];
        }
        all
    }

    /// The same for a `.tar.gz`.
    pub fn untar(bytes: &[u8]) -> Files {
        let mut plain = Vec::new();
        GzDecoder::new(bytes).read_to_end(&mut plain).unwrap();
        let (mut rest, mut all) = (&plain[..], Files::new());
        while rest[0] != 0 {
            let text = |from: usize, to: usize| {
                String::from_utf8(rest[from..to].iter().copied().take_while(|byte| *byte != 0).collect())
                    .unwrap()
            };
            let eights = |from: usize, to: usize| usize::from_str_radix(text(from, to).trim(), 8).unwrap();
            let sum: usize = rest[..512].iter().map(|byte| usize::from(*byte)).sum();
            let own: usize = rest[148..156].iter().map(|byte| usize::from(*byte)).sum();
            assert_eq!(eights(148, 156), sum - own + 8 * 32);
            let name = [text(345, 500), text(0, 100)].into_iter().filter(|part| !part.is_empty());
            let size = eights(124, 136);
            let file = (rest[512..512 + size].to_vec(), eights(100, 108) as u32);
            all.insert(name.collect::<Vec<_>>().join("/"), file);
            rest = &rest[512 + size.next_multiple_of(512)..];
        }
        assert_eq!(rest.len(), 1024);
        all
    }

    #[test]
    fn what_goes_into_an_archive_comes_out_again() {
        let root = std::env::temp_dir().join(format!("das-archive-{}", std::process::id()));
        let folder = root.join("game");
        let deep = "a-folder-with-a-name-that-is-rather-long/and-another-one-in-it-that-is-long-as-well";
        fs::create_dir_all(folder.join(deep)).unwrap();
        let long = format!("{deep}/and-a-file-that-brings-it-over-a-hundred.txt");
        let same = b"again and again ".repeat(100);
        let files = [("game.bin", &same[..]), ("empty", b""), ("grüße.txt", b"hi"), (&long, b"far down")];
        for (name, bytes) in files {
            fs::write(folder.join(name), bytes).unwrap();
        }
        #[cfg(unix)]
        {
            let rights = std::os::unix::fs::PermissionsExt::from_mode(0o755);
            fs::set_permissions(folder.join("game.bin"), rights).unwrap();
            std::os::unix::fs::symlink(folder.join("grüße.txt"), folder.join("link.txt")).unwrap();
        }
        let time = 1_798_416_000;
        for (name, make, open) in [
            ("a.tar.gz", tar as fn(&Path, &Path, u64) -> Result<(), String>, untar as fn(&[u8]) -> Files),
            ("a.zip", zip, unzip),
        ] {
            let file = root.join(name);
            make(&folder, &file, time).unwrap();
            let first = fs::read(&file).unwrap();
            let all = open(&first);
            for (name, bytes) in files {
                let (own, rights) = &all[&format!("game/{name}")];
                assert_eq!(own, bytes);
                let program = cfg!(unix) && name == "game.bin";
                assert_eq!(*rights, if program { 0o755 } else { 0o644 }, "{name}");
            }
            if cfg!(unix) {
                assert_eq!(all["game/link.txt"].0, b"hi", "not the link, but what is behind it");
            }
            make(&folder, &file, time).unwrap();
            assert_eq!(fs::read(&file).unwrap(), first, "the same again");
        }
        fs::remove_dir_all(root).unwrap();
        // 2026-12-28 00:00:00.
        assert_eq!(dos_time(time), (46 << 25) | (12 << 21) | (28 << 16));
        // 2024-02-29 12:34:56, in a year with one more day.
        assert_eq!(
            dos_time(1_709_210_096),
            (44 << 25) | (2 << 21) | (29 << 16) | (12 << 11) | (34 << 5) | 28
        );
        assert!(tar_head(&"x".repeat(200), 0, 0, 0).unwrap_err().contains("shorter"));
    }
}
