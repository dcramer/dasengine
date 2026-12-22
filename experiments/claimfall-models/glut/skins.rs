//! Compare actual compressed blocks at every packed size, across the Glut.
use das_asset::{Arriving, Part, SIZES, Size};
use std::{fs::File, io::Read};
fn main() -> Result<(), String> {
    let mut all: Vec<Vec<Option<Size>>> = Vec::new();
    for name in std::env::args().skip(1) {
        let mut bytes = Vec::new();
        flate2::read::GzDecoder::new(
            File::open(format!("target/glut/{name}.pack")).map_err(|e| e.to_string())?,
        )
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
        let mut maps = Vec::new();
        let mut labels = Vec::new();
        for part in Arriving::default().more(&bytes)? {
            match part {
                Part::Contents(c) => {
                    labels = c.skins;
                    maps = vec![vec![None; SIZES]; labels.len()]
                }
                Part::Skin { skin, sizes } => {
                    for (i, sz) in sizes {
                        maps[skin][i] = Some(sz)
                    }
                }
                _ => {}
            }
        }
        let count = all.len();
        for (label, m) in labels.iter().zip(maps) {
            if !all.contains(&m) {
                all.push(m);
                if count >= 200 {
                    println!("  new {label}")
                }
            }
        }
        println!("{name} {} packed, {} new, {} total", labels.len(), all.len() - count, all.len());
    }
    Ok(())
}
