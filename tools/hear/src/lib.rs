//! Agents cannot hear. So each sound becomes a picture of its pitches over time and a few numbers, and all of them become
//! a page with buttons, where a person listens and judges.

use das_math::{cos, powf, sin};
use das_sound::{Clips, RATE, Sound};
mod film;
mod heard;

pub use film::{film, light};
pub use heard::Heard;
use std::{f32::consts::TAU, fmt::Write as _, fs, path::Path};

/// Samples that are looked at together.
const PART: usize = 1024;
const HIGH: usize = 180;
const WIDE: usize = 480;

/// Does what the words after `cargo das hear` say.
pub fn hear(words: &[String]) -> Result<(), String> {
    let (file, names) = words.split_first().ok_or(
        "say which sounds: cargo das hear games/NAME/client/sounds/NAME.sounds, and perhaps their names",
    )?;
    if file == "film" {
        return film(names);
    }
    if file == "light" {
        return light(names);
    }
    if file.ends_with(".wav") {
        return heard::hear(words);
    }
    let text = fs::read_to_string(file).map_err(|error| format!("{file}: {error}"))?;
    let mut sounds = Sound::read(&text).map_err(|problem| format!("{file}, {problem}"))?;
    if let Some(name) = names.iter().find(|name| sounds.iter().all(|sound| sound.name != **name)) {
        let known: Vec<&str> = sounds.iter().map(|sound| sound.name.as_str()).collect();
        return Err(format!("there is no sound {name}, only {}", known.join(", ")));
    }
    // The recordings of a game are in one file, two folders on.
    let assets = Path::new(file).parent().and_then(Path::parent).map(|client| client.join("assets"));
    let found = assets.into_iter().flat_map(fs::read_dir).flatten().flatten().map(|entry| entry.path());
    let mut clips = Clips::default();
    for path in found.filter(|path| path.extension().is_some_and(|end| end == "clips")) {
        let bytes = fs::read(&path).map_err(|error| format!("{}: {error}", path.display()))?;
        clips
            .all
            .extend(Clips::read(&bytes).map_err(|problem| format!("{}: {problem}", path.display()))?.all);
    }
    if let Some(name) = sounds.iter().flat_map(|s| &s.clips).find(|name| clips.called(name).next().is_none())
    {
        return Err(format!(
            "a sound wants the recording {name}, and no .clips file in client/assets has it"
        ));
    }
    sounds.retain(|sound| names.is_empty() || names.contains(&sound.name));
    let stem = Path::new(file).file_stem().and_then(|stem| stem.to_str()).unwrap_or("sounds");
    let folder = Path::new("target/reports").join(format!("sounds-{stem}"));
    let wrong = |error: std::io::Error| format!("{}: {error}", folder.display());
    fs::create_dir_all(&folder).map_err(wrong)?;
    let mut rows = String::new();
    let mut sheet: Vec<Vec<[u8; 3]>> = Vec::new();
    println!("name              seconds  loudest  loudness  middle pitch");
    for sound in &sounds {
        let takes: Vec<Vec<f32>> = (0..sound.takes()).map(|take| sound.take_with(take, &clips)).collect();
        for (i, take) in takes.iter().enumerate() {
            fs::write(folder.join(format!("{}-{i}.wav", sound.name)), wav(take)).map_err(wrong)?;
        }
        let about = About::of(&takes[0]);
        println!(
            "{:<18}{:>6.2}  {:>7.2}  {:>5.0} dB  {:>9.0} Hz",
            sound.name, about.seconds, about.most, about.loud, about.middle
        );
        let picture = picture(&takes[0], RATE, WIDE);
        fs::write(folder.join(format!("{}.png", sound.name)), png(&picture)?).map_err(wrong)?;
        sheet.extend(picture);
        sheet.push(vec![[70, 74, 84]; WIDE]);
        let buttons: String = (0..takes.len())
            .map(|i| format!("<button data-wav=\"{0}-{i}.wav\">{1}</button>", sound.name, i + 1))
            .collect();
        let _ = write!(
            rows,
            "<section><h2>{0}</h2><p>{1}</p><div data-loop=\"{2}\">{buttons}</div><img src=\"{0}.png\" alt=\"\"></section>",
            sound.name, sound.says, sound.loops
        );
    }
    let page = include_str!("page.html").replace("NAME", stem).replace("ROWS", &rows);
    fs::write(folder.join("index.html"), page).map_err(wrong)?;
    fs::write(folder.join("all.png"), png(&columns(&sheet))?).map_err(wrong)?;
    println!("pictures: {}", folder.join("all.png").display());
    println!("to listen, open {} in a browser", folder.join("index.html").display());
    Ok(())
}

struct About {
    seconds: f32,
    most: f32,
    /// Its loudest tenth of a second, in decibels below the most there can be.
    loud: f32,
    /// Half of its power is below this pitch.
    middle: f32,
}

impl About {
    fn of(samples: &[f32]) -> Self {
        let power = |part: &[f32]| part.iter().map(|s| s * s).sum::<f32>() / part.len().max(1) as f32;
        let loud = samples.chunks(RATE as usize / 10).map(power).fold(1e-9, f32::max);
        let mut sum = vec![0.0; PART / 2];
        for part in samples.chunks(PART) {
            sum.iter_mut().zip(pitches(part)).for_each(|(sum, v)| *sum += v * v);
        }
        let all: f32 = sum.iter().sum();
        let mut below = 0.0;
        let middle = sum.iter().position(|v| {
            below += v;
            below > all * 0.5
        });
        Self {
            seconds: samples.len() as f32 / RATE as f32,
            most: samples.iter().fold(0.0, |most, s| s.abs().max(most)),
            loud: 10.0 * loud.log10(),
            middle: middle.unwrap_or(0) as f32 * RATE as f32 / PART as f32,
        }
    }
}

/// How strong each pitch is in a short part, from 0 to half the rate.
pub fn pitches(part: &[f32]) -> Vec<f32> {
    let mut all: Vec<[f32; 2]> = (0..PART)
        .map(|i| [part.get(i).copied().unwrap_or(0.0) * (0.5 - 0.5 * cos(TAU * i as f32 / PART as f32)), 0.0])
        .collect();
    // The transform of Cooley and Tukey, from small parts to large ones.
    let bits = PART.trailing_zeros();
    for i in 0..PART {
        let j = i.reverse_bits() >> (usize::BITS - bits);
        if i < j {
            all.swap(i, j);
        }
    }
    let mut size = 2;
    while size <= PART {
        for start in (0..PART).step_by(size) {
            for i in 0..size / 2 {
                let turn = -TAU * i as f32 / size as f32;
                let (c, s) = (cos(turn), sin(turn));
                let ([a, b], [x, y]) = (all[start + i], all[start + i + size / 2]);
                let (x, y) = (x * c - y * s, x * s + y * c);
                all[start + i] = [a + x, b + y];
                all[start + i + size / 2] = [a - x, b - y];
            }
        }
        size *= 2;
    }
    all[..PART / 2].iter().map(|[a, b]| (a * a + b * b).sqrt() / PART as f32 * 4.0).collect()
}

/// Time goes to the right and pitch goes up, from 40 to 20,000 hertz. The wave itself is at the bottom.
fn picture(samples: &[f32], rate: u32, wide: usize) -> Vec<Vec<[u8; 3]>> {
    let wave = 36;
    let mut rows = vec![vec![[12, 13, 18]; wide]; HIGH + wave];
    for x in 0..wide {
        let at = x * samples.len() / wide;
        let end = ((x + 1) * samples.len() / wide).max(at + 1).min(samples.len());
        let found = pitches(&samples[at..(at + PART).min(samples.len())]);
        for (y, row) in rows.iter_mut().enumerate().take(HIGH) {
            let pitch = 40.0 * powf(500.0, 1.0 - y as f32 / HIGH as f32);
            let place = (pitch * PART as f32 / rate as f32).min(PART as f32 / 2.0 - 2.0);
            let (low, part) = (place as usize, place.fract());
            let strong = found[low] * (1.0 - part) + found[low + 1] * part;
            // From 80 decibels below the most to 10 below it.
            let v = ((20.0 * strong.max(1e-9).log10() + 80.0) / 70.0).clamp(0.0, 1.0);
            let color = |from: f32, to: f32| (((v - from) / (to - from)).clamp(0.0, 1.0) * 235.0) as u8;
            row[x] = [12 + color(0.25, 0.7), 13 + color(0.5, 1.0), 18 + color(0.0, 0.45) / 2];
        }
        let most = samples[at.min(end - 1)..end].iter().fold(0.0_f32, |most, s| most.max(s.abs()));
        let high = (most * (wave / 2) as f32) as usize;
        for y in 0..=high {
            for row in [HIGH + wave / 2 - y, HIGH + wave / 2 + y] {
                rows[row.min(HIGH + wave - 1)][x] = [120, 190, 230];
            }
        }
    }
    rows
}

/// One long column as several beside each other.
fn columns(rows: &[Vec<[u8; 3]>]) -> Vec<Vec<[u8; 3]>> {
    let one = HIGH + 36 + 1;
    let count = rows.len() / one;
    let beside = (count as f32).sqrt().ceil().max(1.0) as usize;
    let down = count.div_ceil(beside);
    (0..down * one)
        .map(|y| {
            let row = |x: usize| {
                rows.get(((y / one) * beside + x) * one + y % one).filter(|_| (y / one) * beside + x < count)
            };
            (0..beside).flat_map(|x| row(x).cloned().unwrap_or_else(|| vec![[0, 0, 0]; WIDE])).collect()
        })
        .collect()
}

fn png(rows: &[Vec<[u8; 3]>]) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, rows[0].len() as u32, rows.len() as u32);
    encoder.set_color(png::ColorType::Rgb);
    encoder.set_depth(png::BitDepth::Eight);
    let bytes: Vec<u8> = rows.iter().flatten().flatten().copied().collect();
    let written = encoder.write_header().and_then(|mut writer| writer.write_image_data(&bytes));
    written.map_err(|error| error.to_string())?;
    Ok(out)
}

/// A file that every program can play.
pub fn wav(samples: &[f32]) -> Vec<u8> {
    let size = samples.len() as u32 * 2;
    let mut out = b"RIFF".to_vec();
    out.extend((36 + size).to_le_bytes());
    out.extend(b"WAVEfmt ");
    out.extend(16_u32.to_le_bytes());
    out.extend([1_u16, 1].map(u16::to_le_bytes).concat());
    out.extend([RATE, RATE * 2].map(u32::to_le_bytes).concat());
    out.extend([2_u16, 16].map(u16::to_le_bytes).concat());
    out.extend(b"data");
    out.extend(size.to_le_bytes());
    out.extend(samples.iter().flat_map(|s| ((s.clamp(-1.0, 1.0) * 32_767.0) as i16).to_le_bytes()));
    out
}
