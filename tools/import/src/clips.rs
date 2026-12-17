//! Recordings: from WAV, FLAC and OGG files into one file that a game sends to its players.

use das_math::{cos, sin};
use das_sound::{Clip, Clips, LONGEST_CLIP, RATE};
use std::{f32::consts::PI, path::Path, time::Instant};

/// Whatever is quieter than this part of the loudest is silence, at the beginning and at the end.
const SILENT: f32 = 0.004;

const USE: &str = "say where the file goes, who made the recordings and what allows their use, and which they are: \
    cargo das import games/mine/client/assets/mine.clips source=\"Ann Example, example.org/steps, CC0\" step_1=a.wav step_2=long.ogg@1.2-1.7";

/// Mono samples, and how many there are in a second.
type Wave = (Vec<f32>, u32);

/// Does what the words after `cargo das import` say when the first one ends in `.clips`.
pub fn import(out: &str, words: &[String]) -> Result<(), String> {
    let start = Instant::now();
    let (mut source, mut rate, mut whole) = (None, RATE, false);
    // The name of each, where it is from, its samples from the file and how many it may have in a second.
    let mut found: Vec<(String, String, Vec<f32>, u32)> = Vec::new();
    for word in words {
        let (name, file) = word.split_once('=').ok_or(format!("{word} has no name. {USE}"))?;
        match name {
            "source" => {
                source = Some(file.to_owned());
                continue;
            }
            "rate" => {
                let number = file.parse().ok().filter(|rate| (8_000..=RATE).contains(rate));
                rate = number.ok_or(format!(
                    "{word} should say how many samples a second those after it have, from 8000 to {RATE}. Wind and water need only 24000"
                ))?;
                continue;
            }
            "silence" => {
                whole = file == "keep";
                continue;
            }
            _ => {}
        }
        let source = source.clone().filter(|source| !source.trim().is_empty()).ok_or(format!(
            "nobody will know later whether {name} may be used. Put source=\"who, where, licence\" before it"
        ))?;
        if found.iter().any(|(known, ..)| known == name) {
            return Err(format!("two recordings are called {name}"));
        }
        let (path, part) =
            match file.rsplit_once('@') {
                Some((path, part)) => (
                    path,
                    Some(seconds(part).ok_or(format!(
                        "after @ comes from when to when in seconds, such as {path}@1.2-1.7"
                    ))?),
                ),
                None => (file, None),
            };
        let bytes = std::fs::read(path).map_err(|error| format!("{path}: {error}"))?;
        let (mut samples, own) = decode(path, &bytes).map_err(|problem| format!("{path}: {problem}"))?;
        if let Some([from, to]) = part {
            let at = |time: f32| ((time * own as f32) as usize).min(samples.len());
            samples = samples[at(from)..at(to)].to_vec();
        }
        if !whole {
            samples = trimmed(&samples).to_vec();
        }
        if samples.is_empty() {
            return Err(format!("{path}: there is nothing to hear in it"));
        }
        let seconds = samples.len() as f32 / own as f32;
        if seconds > LONGEST_CLIP {
            return Err(format!(
                "{path} lasts {seconds:.0} seconds, and {LONGEST_CLIP} are the most. Take a part, such as {path}@0-20"
            ));
        }
        found.push((name.to_owned(), source, resampled(&samples, own, rate), rate));
    }
    if found.is_empty() {
        return Err(USE.to_owned());
    }
    let mut clips = Clips::default();
    println!("name                seconds       kB");
    for (name, source, samples, rate) in &found {
        // Versions of the same keep how loud they are to each other.
        let family = |name: &str| name.trim_end_matches(|c: char| c.is_ascii_digit()).to_owned();
        let same = found.iter().filter(|(other, ..)| family(other) == family(name));
        let most = same.flat_map(|(_, _, samples, _)| samples).fold(1e-6_f32, |most, s| most.max(s.abs()));
        let samples: Vec<f32> = samples.iter().map(|s| s * 0.9 / most).collect();
        let clip = Clip::new(name, source, *rate, &samples);
        let bytes = Clips { all: vec![clip.clone()] }.to_bytes().len();
        println!("{name:<20}{:>7.2}  {:>7.1}", clip.seconds(), bytes as f32 / 1000.0);
        clips.all.push(clip);
    }
    let bytes = clips.to_bytes();
    if let Some(folder) = Path::new(out).parent() {
        std::fs::create_dir_all(folder).map_err(|error| format!("{}: {error}", folder.display()))?;
    }
    std::fs::write(out, &bytes).map_err(|error| format!("{out}: {error}"))?;
    println!("ok {out}  {:.2} MB, in {:.1} s", bytes.len() as f32 / 1e6, start.elapsed().as_secs_f32());
    Ok(())
}

fn seconds(part: &str) -> Option<[f32; 2]> {
    let (from, to) = part.split_once('-')?;
    let (from, to) = (from.parse().ok()?, to.parse().ok()?);
    (from >= 0.0 && to > from).then_some([from, to])
}

fn trimmed(samples: &[f32]) -> &[f32] {
    let most = samples.iter().fold(0.0_f32, |most, s| most.max(s.abs()));
    let heard = |s: &f32| s.abs() > most * SILENT;
    let (Some(first), Some(last)) = (samples.iter().position(heard), samples.iter().rposition(heard)) else {
        return &[];
    };
    &samples[first..=last]
}

/// The same sound with another number of samples in a second.
fn resampled(samples: &[f32], from: u32, to: u32) -> Vec<f32> {
    if from == to {
        return samples.to_vec();
    }
    const SIDE: isize = 24;
    let step = f64::from(from) / f64::from(to);
    // Pitches that the new one has no room for must go, or they would come back as others.
    let keep = (1.0 / step).min(1.0) * 0.97;
    let reach = (SIDE as f64 / keep).ceil() as isize;
    let count = (samples.len() as f64 / step) as usize;
    let value = |i: usize| {
        let at = i as f64 * step;
        let (middle, mut sum, mut all) = (at.floor() as isize, 0.0_f32, 0.0_f32);
        for j in middle - reach..=middle + reach {
            let off = ((j as f64 - at) * keep) as f32;
            let wave = if off.abs() < 1e-6 { 1.0 } else { sin(PI * off) / (PI * off) };
            let window = cos(PI * off / (SIDE as f32 * 2.0 + 1.0)).max(0.0);
            let window = window * window;
            all += wave * window;
            let sample = usize::try_from(j).ok().and_then(|j| samples.get(j)).copied().unwrap_or(0.0);
            sum += sample * wave * window;
        }
        sum / all
    };
    (0..count).map(value).collect()
}

fn decode(path: &str, bytes: &[u8]) -> Result<Wave, String> {
    if bytes.starts_with(b"RIFF") {
        wav(bytes)
    } else if bytes.starts_with(b"OggS") {
        ogg(bytes)
    } else if bytes.starts_with(b"fLaC") {
        flac(bytes)
    } else {
        let end = Path::new(path).extension().and_then(|end| end.to_str()).unwrap_or("such");
        Err(format!("{end} files cannot be read, only WAV, FLAC and OGG. Turn it into one of those first"))
    }
}

fn ogg(bytes: &[u8]) -> Result<Wave, String> {
    let wrong = |error| format!("it is damaged, or its sound is not Vorbis: {error}");
    let mut reader = lewton::inside_ogg::OggStreamReader::new(std::io::Cursor::new(bytes)).map_err(wrong)?;
    let (channels, rate) =
        (usize::from(reader.ident_hdr.audio_channels.max(1)), reader.ident_hdr.audio_sample_rate);
    let mut out = Vec::new();
    while let Some(part) = reader.read_dec_packet_itl().map_err(wrong)? {
        let mean = |all: &[i16]| all.iter().map(|s| f32::from(*s)).sum::<f32>() / channels as f32 / 32_768.0;
        out.extend(part.chunks(channels).map(mean));
    }
    checked(out, rate)
}

fn flac(bytes: &[u8]) -> Result<Wave, String> {
    let wrong = |error| format!("it is damaged: {error}");
    let mut reader = claxon::FlacReader::new(bytes).map_err(wrong)?;
    let about = reader.streaminfo();
    let whole = (1_u64 << (about.bits_per_sample.max(1) - 1)) as f32 * about.channels.max(1) as f32;
    let samples = reader.samples().collect::<Result<Vec<i32>, _>>().map_err(wrong)?;
    let mean = |all: &[i32]| all.iter().map(|s| *s as f32).sum::<f32>() / whole;
    checked(samples.chunks(about.channels.max(1) as usize).map(mean).collect(), about.sample_rate)
}

fn wav(bytes: &[u8]) -> Result<Wave, String> {
    let number = |at: usize, count: usize| -> Result<u32, String> {
        let part = bytes.get(at..at + count).ok_or("it ends too early")?;
        Ok(part.iter().rev().fold(0, |sum, byte| sum << 8 | u32::from(*byte)))
    };
    let (mut at, mut form) = (12, None);
    loop {
        let (name, long) =
            (bytes.get(at..at + 4).ok_or("there are no samples in it")?, number(at + 4, 4)? as usize);
        let body = at + 8;
        if name == b"fmt " {
            let mut kind = number(body, 2)?;
            // The long form says further on what it really is.
            if kind == 0xFFFE {
                kind = number(body + 24, 2)?;
            }
            form = Some((kind, number(body + 2, 2)?, number(body + 4, 4)?, number(body + 14, 2)?));
        }
        if name == b"data" {
            let (kind, channels, rate, bits) = form.ok_or("it does not say what kind of samples it has")?;
            // Some programs never fill in how long it is.
            let data = &bytes[body..(body + long).min(bytes.len())];
            let wide = bits as usize / 8;
            let one = |s: &[u8]| -> f32 {
                let raw = s.iter().rev().fold(0_u32, |sum, byte| sum << 8 | u32::from(*byte));
                match (kind, bits) {
                    (3, _) => f32::from_bits(raw),
                    // Only the smallest ones have no sign.
                    (_, 8) => raw as f32 / 128.0 - 1.0,
                    _ => ((raw << (32 - bits)) as i32) as f32 / 2_147_483_648.0,
                }
            };
            if !matches!((kind, bits), (1, 8 | 16 | 24 | 32) | (3, 32)) || channels == 0 {
                return Err(format!("its samples are of kind {kind} with {bits} bits. Save it with 16 bits"));
            }
            let mean = |all: &[u8]| all.chunks(wide).map(one).sum::<f32>() / channels as f32;
            return checked(data.chunks_exact(wide * channels as usize).map(mean).collect(), rate);
        }
        at = body + long + long % 2;
    }
}

fn checked(samples: Vec<f32>, rate: u32) -> Result<Wave, String> {
    if !(4_000..=400_000).contains(&rate) || samples.iter().any(|s| !s.is_finite()) {
        return Err("it is damaged".to_owned());
    }
    Ok((samples, rate))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A WAV file with two channels, the second one silent.
    fn file(rate: u32, bits: u16, pitch: f32, seconds: f32) -> Vec<u8> {
        let mut data: Vec<u8> = Vec::new();
        for i in 0..(seconds * rate as f32) as usize {
            let wave = sin(2.0 * PI * (pitch * i as f32 / rate as f32).fract()) * 0.5;
            for value in [wave, 0.0] {
                let whole = (f64::from(value) * 2_147_483_647.0) as i32;
                data.extend(&whole.to_le_bytes()[4 - usize::from(bits / 8)..]);
            }
        }
        let mut out = b"RIFF\0\0\0\0WAVEfmt \x10\0\0\0\x01\0\x02\0".to_vec();
        out.extend(rate.to_le_bytes());
        out.extend((rate * u32::from(bits) / 4).to_le_bytes());
        out.extend((bits / 4).to_le_bytes());
        out.extend(bits.to_le_bytes());
        out.extend(b"LIST\x03\0\0\0abc\0data");
        out.extend((data.len() as u32).to_le_bytes());
        out.extend(data);
        out
    }

    #[test]
    fn a_wave_keeps_its_pitch_and_length_whatever_file_it_was_in() {
        for (rate, bits) in [(44_100, 16), (96_000, 24), (22_050, 32), (48_000, 16)] {
            let (samples, own) = decode("a.wav", &file(rate, bits, 500.0, 0.5)).unwrap();
            assert_eq!((own, samples.len()), (rate, (rate / 2) as usize));
            let new = resampled(&samples, own, RATE);
            assert!((new.len() as i32 - RATE as i32 / 2).abs() < 4, "{} samples", new.len());
            let right = |i: usize| sin(2.0 * PI * (500.0 * i as f32 / RATE as f32).fract()) * 0.25;
            let off = (1000..20_000).map(|i| (new[i] - right(i)).abs()).fold(0.0, f32::max);
            assert!(off < 0.003, "{rate} and {bits} bits: off by {off}");
        }
        // Too high for the new one, so nothing of it may be left.
        let (samples, own) = decode("a.wav", &file(48_000, 16, 15_000.0, 0.5)).unwrap();
        let low = resampled(&samples, own, 16_000);
        assert!(low[500..7000].iter().all(|s| s.abs() < 0.01));
    }

    #[test]
    fn files_that_cannot_be_used_say_why() {
        let good = file(48_000, 16, 500.0, 0.1);
        for cut in 0..60 {
            let _ = decode("a.wav", &good[..cut]);
        }
        assert!(decode("a.mp3", b"ID3").unwrap_err().contains("only WAV, FLAC and OGG"));
        let folder = std::env::temp_dir().join(format!("das-clips-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let path = folder.join("a.wav").display().to_string();
        std::fs::write(&path, good).unwrap();
        let out = folder.join("a.clips").display().to_string();
        let run = |words: &[String]| import(&out, words);
        assert!(run(&[format!("step={path}")]).unwrap_err().contains("source="));
        let source = "source=me, CC0".to_owned();
        assert!(run(&[source.clone(), format!("step={path}@5")]).unwrap_err().contains("from when to when"));
        run(&[source, format!("step={path}@0.02-0.08"), "rate=24000".to_owned(), format!("low={path}")])
            .unwrap();
        let made = Clips::read(&std::fs::read(&out).unwrap()).unwrap();
        assert!((made.all[0].seconds() - 0.06).abs() < 0.002 && made.all[0].source == "me, CC0");
        assert!(made.all[1].rate == 24_000);
        let most = made.all[0].samples().into_iter().fold(0.0, f32::max);
        assert!((most - 0.9).abs() < 0.02, "as loud as there is room for, not {most}");
        std::fs::remove_dir_all(folder).unwrap();
    }
}
