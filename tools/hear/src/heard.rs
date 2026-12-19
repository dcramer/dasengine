//! What a player heard: numbers and a picture of a recording of the whole mix, as `listen` and `heard` of
//! `cargo das browser` make it.

use crate::{HIGH, PART, picture, pitches, png};
use das_math::{cos, sin};
use std::{f32::consts::TAU, fs, path::Path};

/// What can be said about a recording without ears.
#[derive(Clone, Debug, Default)]
pub struct Heard {
    pub rate: u32,
    pub seconds: f32,
    /// The highest sample, in decibels below the most there can be.
    pub most: f32,
    /// How loud it is for a person, in LUFS, as in the standard ITU-R BS.1770. Quiet moments do not count.
    pub loud: f32,
    /// From a quiet moment to a loud one: between the lowest and the highest tenth of all 0.4 second parts, in decibels.
    pub range: f32,
    /// The part of the time that is at the very top, where sound is bent or cut off.
    pub ceiling: f32,
    /// Moments of at least 2 ms with nothing at all, between sound. The computer did not keep up.
    pub gaps: usize,
    /// How much louder the right ear is, in decibels.
    pub right: f32,
    /// How the power is spread: below 200 hertz, up to 2,000, up to 6,000, and above.
    pub parts: [f32; 4],
    /// The pitch of a thin high tone that never stops, if there is one.
    pub whistle: Option<f32>,
    both: Vec<f32>,
}

fn decibels(power: f64) -> f32 {
    (10.0 * power.max(1e-12).log10()) as f32
}

/// One step of a filter: what came before it, and what it is made of.
struct Filter {
    b: [f64; 3],
    a: [f64; 2],
    z: [f64; 2],
}

impl Filter {
    fn next(&mut self, x: f64) -> f64 {
        let y = self.b[0] * x + self.z[0];
        self.z = [self.b[1] * x - self.a[0] * y + self.z[1], self.b[2] * x - self.a[1] * y];
        y
    }

    /// The two filters of the standard: heads make high pitches louder, and nobody hears the deepest ones well.
    fn as_ears(rate: u32) -> [Self; 2] {
        let slope = |pitch: f64| {
            let half = (pitch / f64::from(rate)) as f32 * TAU / 2.0;
            f64::from(sin(half)) / f64::from(cos(half))
        };
        let (k, q) = (slope(1_681.974_450_955_533), 0.707_175_236_955_419_6);
        let (high, middle) = (1.584_864_701_130_855, 1.258_720_930_232_562);
        let all = 1.0 + k / q + k * k;
        let head = Self {
            b: [
                (high + middle * k / q + k * k) / all,
                2.0 * (k * k - high) / all,
                (high - middle * k / q + k * k) / all,
            ],
            a: [2.0 * (k * k - 1.0) / all, (1.0 - k / q + k * k) / all],
            z: [0.0; 2],
        };
        let (k, q) = (slope(38.135_470_876_024_44), 0.500_327_037_323_877_3);
        let all = 1.0 + k / q + k * k;
        let deep = Self {
            b: [1.0, -2.0, 1.0],
            a: [2.0 * (k * k - 1.0) / all, (1.0 - k / q + k * k) / all],
            z: [0.0; 2],
        };
        [head, deep]
    }
}

impl Heard {
    /// Reads a WAV file with 16 bits for each sample.
    pub fn read(file: &[u8]) -> Result<Self, String> {
        let wrong = "this is no WAV file with 16 bits for each sample, for one or two ears";
        let four = |at: usize| file.get(at..at + 4).and_then(|b| b.try_into().ok()).map(u32::from_le_bytes);
        if file.get(..4) != Some(b"RIFF") || file.get(8..12) != Some(b"WAVE") {
            return Err(wrong.to_owned());
        }
        let (mut at, mut form) = (12, None);
        while let Some(size) = four(at + 4) {
            let start = at + 8;
            let end = start.saturating_add(size as usize).min(file.len());
            match &file[at..at + 4] {
                b"fmt " => {
                    let (Some(kind), Some(rate), Some(bits)) =
                        (four(start), four(start + 4), four(start + 12))
                    else {
                        return Err(wrong.to_owned());
                    };
                    let ears = kind >> 16;
                    if kind & 0xffff != 1
                        || !(1..=2).contains(&ears)
                        || bits >> 16 != 16
                        || !(8000..=192_000).contains(&rate)
                    {
                        return Err(wrong.to_owned());
                    }
                    form = Some((ears as usize, rate));
                }
                b"data" => {
                    let (ears, rate) = form.ok_or(wrong)?;
                    let all: Vec<f32> = file[start..end]
                        .as_chunks()
                        .0
                        .iter()
                        .map(|b| f32::from(i16::from_le_bytes(*b)) / 32_768.0)
                        .collect();
                    let side = |ear: usize| all.iter().copied().skip(ear).step_by(ears).collect::<Vec<f32>>();
                    return Ok(Self::of(&side(0), &side(ears - 1), rate));
                }
                _ => {}
            }
            at = start.saturating_add(size as usize + size as usize % 2);
        }
        Err(wrong.to_owned())
    }

    pub fn of(left: &[f32], right: &[f32], rate: u32) -> Self {
        let both: Vec<f32> = left.iter().zip(right).map(|(l, r)| (l + r) / 2.0).collect();
        let power = |ear: &[f32]| ear.iter().map(|s| f64::from(s * s)).sum::<f64>() / ear.len().max(1) as f64;
        // Tenths of a second, and then four of them at a time.
        let tenth = rate as usize / 10;
        let mut tenths = vec![0.0; both.len() / tenth];
        for ear in [left, right] {
            let mut filters = Filter::as_ears(rate);
            for (i, sample) in ear.iter().enumerate() {
                let heard = filters.iter_mut().fold(f64::from(*sample), |x, filter| filter.next(x));
                if let Some(sum) = tenths.get_mut(i / tenth) {
                    *sum += heard * heard / tenth as f64;
                }
            }
        }
        let mut parts: Vec<f64> = tenths.windows(4).map(|four| four.iter().sum::<f64>() / 4.0).collect();
        let lufs = |power: f64| decibels(power) - 0.691;
        let middle = |least: f32| {
            let loud: Vec<f64> = parts.iter().copied().filter(|part| lufs(*part) > least).collect();
            loud.iter().sum::<f64>() / loud.len().max(1) as f64
        };
        let loud = lufs(middle(lufs(middle(-70.0)) - 10.0));
        parts.sort_by(f64::total_cmp);
        let at = |part: f32| parts.get((parts.len().max(1) as f32 * part) as usize).copied().unwrap_or(0.0);
        let mut spread = [0.0_f32; 4];
        let mut stands_out = vec![0_usize; PART];
        let whole = both.len() / PART;
        for part in both.chunks(PART) {
            let strong = pitches(part);
            if part.len() == PART {
                thin_tones(&strong, rate).into_iter().for_each(|i| {
                    // It may lie between two pitches, and be now in this and now in that.
                    stands_out[i - 1..=i + 1].iter_mut().for_each(|times| *times += 1);
                });
            }
            for (i, strong) in strong.into_iter().enumerate() {
                let pitch = i as f32 * rate as f32 / PART as f32;
                spread[[200.0, 2000.0, 6000.0].iter().filter(|end| pitch >= **end).count()] +=
                    strong * strong;
            }
        }
        // A bird or a bell stops. What is there nearly all the time is a fault, or gets on people's nerves like one.
        let whistle = (whole >= 10)
            .then(|| stands_out.iter().position(|times| *times * 10 >= whole * 9))
            .flatten()
            .map(|i| (i + 1) as f32 * rate as f32 / PART as f32);
        let all: f32 = spread.iter().sum::<f32>().max(1e-12);
        let most = left.iter().chain(right).fold(0.0_f32, |most, s| most.max(s.abs()));
        let top = both.iter().filter(|s| s.abs() > 0.97).count();
        Self {
            rate,
            seconds: both.len() as f32 / rate as f32,
            most: decibels(f64::from(most * most)),
            loud,
            range: decibels(at(0.9)) - decibels(at(0.1)),
            ceiling: top as f32 / both.len().max(1) as f32,
            gaps: gaps(left, right, rate as usize / 500),
            right: decibels(power(right)) - decibels(power(left)),
            parts: spread.map(|part| part / all),
            whistle,
            both,
        }
    }

    /// What a player would complain about, and what to do.
    pub fn problems(&self) -> Vec<String> {
        let mut all = Vec::new();
        let mut say = |is: bool, words: String| {
            if is {
                all.push(words);
            }
        };
        say(self.loud < -60.0, "silence".to_owned());
        say(
            self.loud > -14.0,
            format!(
                "{:.0} LUFS is louder than other games, which stay near -24 to -18: make its loudest sounds softer",
                self.loud
            ),
        );
        say(
            (-60.0..-42.0).contains(&self.loud),
            format!(
                "{:.0} LUFS can hardly be heard. Quiet moments of other games are near -40 to -30, and fights near -24 to -18",
                self.loud
            ),
        );
        say(
            self.ceiling > 0.001,
            format!("{:.1}% of the time it is at the very top and sounds torn", self.ceiling * 100.0),
        );
        say(self.gaps > 0, format!("{} gaps with nothing at all: the computer did not keep up", self.gaps));
        say(self.right.abs() > 6.0 && self.loud > -60.0, "one ear hears far more than the other".to_owned());
        say(
            self.parts[0] > 0.9,
            "nearly all of it is below 200 Hz, and small loudspeakers play none of that".to_owned(),
        );
        if let Some(pitch) = self.whistle {
            say(
                true,
                format!(
                    "a thin tone near {pitch:.0} Hz never stops. Look for a loop with something small and hard in it"
                ),
            );
        }
        say(self.parts[3] > 0.4, "much of it is above 6,000 Hz, which hisses and tires".to_owned());
        all
    }
}

/// Where, above 2,000 hertz, one pitch is 5 times as strong as those around it.
fn thin_tones(strong: &[f32], rate: u32) -> Vec<usize> {
    let first = (2000.0 / rate as f32 * PART as f32) as usize;
    let most = strong.iter().copied().fold(0.0, f32::max);
    (first.max(12)..strong.len().saturating_sub(12))
        .filter(|i| {
            let own = strong[*i];
            // Nobody hears what is 60 decibels below the rest.
            if own < most * 0.001 || strong[i - 2..=i + 2].iter().any(|other| *other > own) {
                return false;
            }
            let mut near: Vec<f32> =
                strong[i - 12..i - 3].iter().chain(&strong[i + 4..i + 12]).copied().collect();
            near.sort_by(f32::total_cmp);
            own > near[near.len() / 2] * 5.0
        })
        .collect()
}

/// How often there is nothing at all for so many samples, with sound before and after it.
fn gaps(left: &[f32], right: &[f32], least: usize) -> usize {
    let sound = |i: usize| left[i] != 0.0 || right[i] != 0.0;
    let (mut count, mut quiet, mut before) = (0, 0, 0.0_f32);
    for i in 0..left.len() {
        if sound(i) {
            // Something that fades out ends near nothing. A gap cuts it off.
            count += usize::from(quiet >= least && before > 0.004);
            quiet = 0;
            before = (before * 0.98).max(left[i].abs().max(right[i].abs()));
        } else {
            quiet += 1;
        }
    }
    count
}

/// For the words after `cargo das hear` that are recordings.
pub fn hear(files: &[String]) -> Result<(), String> {
    println!(
        "recording              seconds  loud LUFS  range dB  highest dB  below 200 Hz / 2k / 6k / above"
    );
    for file in files {
        let bytes = fs::read(file).map_err(|error| format!("{file}: {error}"))?;
        let heard = Heard::read(&bytes).map_err(|problem| format!("{file}: {problem}"))?;
        let name = Path::new(file).file_stem().and_then(|name| name.to_str()).unwrap_or("recording");
        let [a, b, c, d] = heard.parts.map(|part| part * 100.0);
        println!(
            "{name:<22} {:>7.1}  {:>9.1}  {:>8.1}  {:>10.1}  {a:.0}% {b:.0}% {c:.0}% {d:.0}%",
            heard.seconds, heard.loud, heard.range, heard.most
        );
        heard.problems().iter().for_each(|problem| println!("  PROBLEM {problem}"));
        let wide = ((heard.seconds * 80.0) as usize).clamp(480, 1900);
        let mut rows = picture(&heard.both, heard.rate, wide);
        // A line at the bottom for each second.
        for second in 1..heard.seconds as usize {
            let x = (second as f32 / heard.seconds * wide as f32) as usize;
            rows.iter_mut().skip(HIGH + 30).for_each(|row| row[x.min(wide - 1)] = [200, 200, 200]);
        }
        let to = Path::new(file).with_extension("wav.png");
        fs::write(&to, png(&rows)?).map_err(|error| format!("{}: {error}", to.display()))?;
        println!("  {}", to.display());
    }
    Ok(())
}
