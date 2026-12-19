//! Pictures that were taken one after the other, side by side, to see how something moves.

use crate::png;
use std::{fs, io::Cursor};

type Rows = Vec<Vec<[u8; 3]>>;

fn read(file: &str) -> Result<Rows, String> {
    let wrong = |error: &dyn std::fmt::Display| format!("{file}: {error}");
    let bytes = fs::read(file).map_err(|error| wrong(&error))?;
    let mut decoder = png::Decoder::new(Cursor::new(bytes));
    decoder.set_transformations(png::Transformations::normalize_to_color8());
    let mut reader = decoder.read_info().map_err(|error| wrong(&error))?;
    let mut all = vec![0; reader.output_buffer_size().ok_or_else(|| wrong(&"it is too large"))?];
    let about = reader.next_frame(&mut all).map_err(|error| wrong(&error))?;
    let each = about.color_type.samples();
    if each < 3 {
        return Err(wrong(&"it has no colours"));
    }
    let row = |row: &[u8]| row.chunks_exact(each).map(|c| [c[0], c[1], c[2]]).collect();
    Ok(all[..about.buffer_size()].chunks_exact(about.line_size).map(row).collect())
}

/// Joins pictures of one size, from left to right and then down: the file to write, and the pictures.
pub fn film(words: &[String]) -> Result<(), String> {
    let (to, files) = words
        .split_first()
        .filter(|(_, files)| !files.is_empty())
        .ok_or("say what to write and which pictures to join: film all.png a.png b.png")?;
    let all = files.iter().map(|file| read(file)).collect::<Result<Vec<Rows>, String>>()?;
    let (wide, high) = (all[0][0].len(), all[0].len());
    if let Some(i) = all.iter().position(|one| one.len() != high || one[0].len() != wide) {
        return Err(format!("{} is not as large as {}", files[i], files[0]));
    }
    // Four in a row can still be seen well.
    let beside = files.len().min(4);
    let mut rows: Rows = Vec::new();
    for line in all.chunks(beside) {
        for y in 0..high {
            let mut row = Vec::with_capacity(beside * (wide + 2));
            for x in 0..beside {
                row.extend(line.get(x).map_or_else(|| vec![[0; 3]; wide], |one| one[y].clone()));
                row.extend([[255; 3]; 2]);
            }
            rows.push(row);
        }
        rows.extend(vec![vec![[255; 3]; beside * (wide + 2)]; 2]);
    }
    fs::write(to, png(&rows)?).map_err(|error| format!("{to}: {error}"))?;
    println!("{to}");
    Ok(())
}
