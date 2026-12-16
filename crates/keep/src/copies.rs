//! Copies of a world from earlier: one for each of the last hours, and one for each of the last days.

use crate::{explain, folder_of};
use rusqlite::Connection;
use std::{
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

const HOUR: u64 = 3600;
const DAY: u64 = 24 * HOUR;

/// Every copy of a world, oldest first.
pub fn copies_of(path: &Path) -> Vec<PathBuf> {
    let mut all: Vec<(u64, PathBuf)> = std::fs::read_dir(folder_of(path))
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|entry| Some((made(&entry.path())?, entry.path())))
        .collect();
    all.sort();
    all.into_iter().map(|(_, path)| path).collect()
}

/// When a copy was made, in seconds since 1970. It is its name.
fn made(copy: &Path) -> Option<u64> {
    (copy.extension()? == "world").then(|| copy.file_stem()?.to_str()?.parse().ok())?
}

/// Makes a copy while the world goes on, and throws away what is no longer needed.
pub(crate) fn make(base: &Connection, path: &Path) -> Result<(), String> {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |since| since.as_secs());
    make_at(base, path, now)
}

fn make_at(base: &Connection, path: &Path, now: u64) -> Result<(), String> {
    let folder = folder_of(path);
    let problem = |what: String| format!("cannot make a copy of the world in {}: {what}", folder.display());
    std::fs::create_dir_all(&folder).map_err(|error| problem(error.to_string()))?;
    let copy = folder.join(format!("{now}.world"));
    // Half a copy must never look like one.
    let part = folder.join("unfinished");
    let _ = std::fs::remove_file(&part);
    base.execute("vacuum into ?1", [part.to_string_lossy()]).map_err(|error| problem(explain(&error)))?;
    std::fs::rename(&part, &copy).map_err(|error| problem(error.to_string()))?;
    let all: Vec<u64> = copies_of(path).iter().filter_map(|path| made(path)).collect();
    for old in no_longer_needed(&all, now) {
        let _ = std::fs::remove_file(folder.join(format!("{old}.world")));
    }
    Ok(())
}

/// Keeps the newest of each hour for a day, and the newest of each day for two weeks.
fn no_longer_needed(all: &[u64], now: u64) -> Vec<u64> {
    let mut gone = Vec::new();
    for (index, made) in all.iter().enumerate() {
        let old = now.saturating_sub(*made);
        let span = if old < DAY { HOUR } else { DAY };
        let newer = all.get(index + 1).is_some_and(|next| next / span == made / span);
        if newer || old > 14 * DAY {
            gone.push(*made);
        }
    }
    gone
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn copies_get_fewer_the_older_they_are() {
        let mut all: Vec<u64> = Vec::new();
        let start = 20_000 * DAY;
        for hour in 0..24 * 40 {
            let now = start + hour * HOUR + 60;
            all.push(now);
            let gone = no_longer_needed(&all, now);
            all.retain(|made| !gone.contains(made));
            assert!(all.contains(&now));
            // Whatever goes wrong, there is one from the last hour, and one from each day of the last two weeks.
            for day in 0..14_u64.min(hour / 24) {
                let of_day = all.iter().filter(|made| (now - **made) / DAY == day).count();
                assert!(of_day > 0, "nothing is left from {day} days before hour {hour}");
            }
            assert!(all.len() <= 24 + 15, "{} copies", all.len());
        }
    }
}
