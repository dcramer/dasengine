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
    if all.len() > 2 {
        println!("  {}", Flicker::of(&all).says());
    }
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

/// Places in a film that get brighter and darker again, although nothing should change there. It says how much of the picture
/// does, and where most. Take the film with a still eye: whatever moves by itself is found as well.
pub(crate) struct Flicker {
    /// Parts of 100.
    share: f32,
    /// Where, as parts of the picture's width and height, and how bright it was in each picture, from 0 to 255.
    worst: Vec<([f32; 2], Vec<u8>)>,
}

/// Points of a picture on each side of a square that is judged as one, and how much one has to go up and down.
const SQUARE: usize = 8;
const SEEN: f32 = 14.0;

impl Flicker {
    pub(crate) fn of(pictures: &[Rows]) -> Self {
        let (high, wide) = (pictures[0].len(), pictures[0][0].len());
        let mut found = Vec::new();
        let mut all = 0;
        for y in (0..high.saturating_sub(SQUARE)).step_by(SQUARE) {
            for x in (0..wide.saturating_sub(SQUARE)).step_by(SQUARE) {
                let bright: Vec<f32> = pictures
                    .iter()
                    .map(|rows| {
                        let points = rows[y..y + SQUARE].iter().flat_map(|row| &row[x..x + SQUARE]);
                        let sum: f32 = points
                            .map(|p| 0.21 * f32::from(p[0]) + 0.72 * f32::from(p[1]) + 0.07 * f32::from(p[2]))
                            .sum();
                        sum / (SQUARE * SQUARE) as f32
                    })
                    .collect();
                all += 1;
                // What only gets brighter, such as a lamp that comes on, is no flicker.
                let way: f32 = bright.windows(2).map(|two| (two[1] - two[0]).abs()).sum();
                let back = way - (bright[bright.len() - 1] - bright[0]).abs();
                if back > SEEN {
                    let at = [x as f32 / wide as f32, y as f32 / high as f32];
                    found.push((back, at, bright.iter().map(|v| *v as u8).collect::<Vec<_>>()));
                }
            }
        }
        found.sort_by(|a, b| b.0.total_cmp(&a.0));
        let share = 100.0 * found.len() as f32 / all.max(1) as f32;
        // One place often covers several squares.
        let mut worst: Vec<([f32; 2], Vec<u8>)> = Vec::new();
        for (_, at, bright) in found {
            let apart = |other: &[f32; 2]| (other[0] - at[0]).abs().max((other[1] - at[1]).abs()) > 0.08;
            if worst.len() < 4 && worst.iter().all(|(other, _)| apart(other)) {
                worst.push((at, bright));
            }
        }
        Self { share, worst }
    }

    pub(crate) fn says(&self) -> String {
        let places = self.worst.iter().map(|(at, bright)| {
            format!(
                "\n    at {:.0}% from the left and {:.0}% from the top: {bright:?}",
                at[0] * 100.0,
                at[1] * 100.0
            )
        });
        format!("{:.1}% of the picture flickers{}", self.share, places.collect::<String>())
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
    fn what_goes_up_and_down_again_flickers() {
        let film = |levels: [u8; 5]| {
            let picture = |level: u8| -> Rows {
                (0..80)
                    .map(|y| {
                        (0..160)
                            .map(|x| if x / 16 == 5 && y / 16 == 2 { [level; 3] } else { [90; 3] })
                            .collect()
                    })
                    .collect()
            };
            Flicker::of(&levels.map(picture))
        };
        let swaps = film([90, 140, 90, 140, 90]);
        assert!(swaps.share > 0.5 && swaps.worst[0].0 == [0.5, 0.4], "{}", swaps.says());
        // A lamp that comes on, and noise that nobody sees.
        assert!(
            film([90, 110, 130, 150, 150]).worst.is_empty() && film([90, 92, 90, 91, 90]).worst.is_empty()
        );
    }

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
