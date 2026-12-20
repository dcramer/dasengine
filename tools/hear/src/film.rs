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

/// How bright a picture is, as the screen shows it, from 0 to 255.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Lit {
    /// A tenth of it is darker than the first, half of it than the second, and a tenth brighter than the third.
    levels: [u8; 3],
    /// Shares in percent: so dark that nothing can be told apart, and burnt white.
    lost: f32,
    burnt: f32,
}

impl Lit {
    fn of(rows: &Rows) -> Self {
        let mut counts = [0_u32; 256];
        for [r, g, b] in rows.iter().flatten() {
            let sum = u32::from(*r) * 54 + u32::from(*g) * 183 + u32::from(*b) * 19;
            counts[(sum >> 8) as usize] += 1;
        }
        let all: u32 = counts.iter().sum();
        let at = |part: f32| {
            let mut sum = 0;
            let found = counts.iter().position(|n| {
                sum += n;
                sum as f32 >= all as f32 * part
            });
            found.unwrap_or(255) as u8
        };
        let share = |part: &[u32]| part.iter().sum::<u32>() as f32 / all.max(1) as f32 * 100.0;
        Self { levels: [at(0.1), at(0.5), at(0.9)], lost: share(&counts[..8]), burnt: share(&counts[240..]) }
    }

    /// What somebody who looks at it would say.
    fn verdict(&self) -> &'static str {
        let [low, middle, high] = self.levels;
        match () {
            () if self.burnt > 4.0 => "burnt: a strong lamp is too near, or `brightest` is too low",
            () if self.lost > 75.0 => "too dark to play in: give it a lamp that shows the way",
            () if high < 60 => "dim everywhere: nothing in it draws the eye",
            () if low > 60 && high < 190 => "flat: no real dark in it",
            () if middle > 135 => "bright everywhere",
            () => "good",
        }
    }
}

/// Says for each picture how bright it is.
pub fn light(files: &[String]) -> Result<(), String> {
    println!("how bright, from 0 to 255:   darkest tenth  middle  brightest tenth   lost in black  burnt");
    for file in files {
        let lit = Lit::of(&read(file)?);
        let ([low, middle, high], name) = (lit.levels, file.rsplit(['/', '\\']).next().unwrap_or(file));
        println!(
            "  {name:<26} {low:>13}  {middle:>6}  {high:>15}  {:>13.0}%  {:>4.1}%  {}",
            lit.lost,
            lit.burnt,
            lit.verdict()
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_picture_is_judged_by_its_light() {
        let of = |parts: &[(usize, u8)]| {
            let row: Vec<[u8; 3]> = parts.iter().flat_map(|(n, level)| vec![[*level; 3]; *n]).collect();
            Lit::of(&vec![row; 10])
        };
        let moody = of(&[(40, 10), (35, 60), (24, 190), (1, 250)]);
        assert_eq!((moody.levels, moody.verdict()), ([10, 60, 190], "good"));
        for (parts, start) in [
            (vec![(90, 120), (10, 250)], "burnt"),
            (vec![(80, 2), (20, 90)], "too dark"),
            (vec![(100, 30)], "dim"),
            (vec![(50, 90), (50, 130)], "flat"),
            (vec![(20, 20), (80, 160)], "bright everywhere"),
        ] {
            let lit = of(&parts);
            assert!(lit.verdict().starts_with(start), "{lit:?}: {}", lit.verdict());
        }
    }
}
