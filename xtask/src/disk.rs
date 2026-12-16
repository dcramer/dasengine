//! Build output has a limit. This machine has run out of disk before.

use crate::Problems;
use std::{fs, path::Path};

const LIMIT_GB: f64 = 10.0;

fn size(path: &Path) -> u64 {
    let Ok(info) = path.symlink_metadata() else { return 0 };
    if info.is_dir() {
        fs::read_dir(path).into_iter().flatten().flatten().map(|entry| size(&entry.path())).sum()
    } else {
        info.len()
    }
}

pub fn check(root: &Path) -> Problems {
    let target = root.join("target");
    let used = size(&target) as f64 / 1e9;
    println!("        build output: {used:.1} GB of {LIMIT_GB} GB");
    if used > LIMIT_GB {
        return vec![format!("build output is over {LIMIT_GB} GB. Run: cargo clean")];
    }
    Problems::new()
}
