//! Inspect the same positions a game draws, including rounding from packing.
use das_asset::{Arriving, Of, Part};
use std::{collections::BTreeSet, env, process::Command};

fn main() -> Result<(), String> {
    let mut args = env::args().skip(1);
    let path = args.next().ok_or("Give a pack to check with cargo das art check a.pack")?;
    let brief = args.next().as_deref() == Some("--brief");
    let unpack = Command::new("gzip")
        .args(["-dc", "--", &path])
        .output()
        .map_err(|why| format!("Cannot unpack {path}: {why}. Install gzip to check packs"))?;
    if !unpack.status.success() {
        return Err(format!(
            "{}Check the path or import the model again",
            String::from_utf8_lossy(&unpack.stderr)
        ));
    }
    let mut file = Arriving::default();
    let parts = file.more_sealed(&unpack.stdout)?;
    drop(unpack);
    if !file.is_whole() || parts.iter().any(|part| part.of == Of::Later) {
        return Err(format!("{path} is incomplete. Check the original pack from cargo das import"));
    }
    let mut shapes = Vec::new();
    let mut total = 0;
    let mut pairs = 0;
    let mut more = false;
    for part in parts {
        if !matches!(part.of, Of::Contents | Of::Level { level: 0, .. }) {
            continue;
        }
        match part.open()? {
            Part::Contents(contents) => shapes = contents.shapes,
            Part::Level { shape, mesh, .. } => {
                let count = mesh.order.len() / 3;
                total += count;
                let found = mesh.coplanar_overlaps();
                if found.is_empty() {
                    continue;
                }
                pairs += found.len();
                let name = &shapes[shape].name;
                let affected: BTreeSet<_> = found.iter().flat_map(|patch| patch.triangles).collect();
                println!(
                    "warning {name}: possible Z-fighting on {} of {count} triangles, overlapping pairs: {}",
                    affected.len(),
                    found.len()
                );
                let show = if brief { 5 } else { found.len() };
                for patch in found.iter().take(show) {
                    let [a, b] = patch.triangles;
                    let [x, y, z] = patch.at.to_array();
                    // Import turns glTF's +Z forward to -Z. Undo that half-turn for the artist.
                    println!(
                        "        triangles {a} and {b} at glTF world ({}, {y}, {}) m, packed ({x}, {y}, {z}) m, {} m²",
                        -x, -z, patch.area
                    );
                }
                more |= found.len() > show;
            }
            _ => unreachable!(),
        }
    }
    if pairs > 0 {
        println!("        To fix, recess or offset coplanar faces by at least 2 mm to prevent Z-fighting.");
    }
    if more {
        println!("        See all pairs with cargo das art check {path}");
    }
    println!("{path}: {total} triangles checked, overlapping pairs: {pairs}");
    Ok(())
}
