//! Recordings, small enough for a game to send. Each block of 28 samples takes 15 bytes, about a quarter of what is in a
//! WAV file, and is the same to the last bit everywhere.
//!
//! The way of packing is that of the first PlayStation: the next sample is guessed from the last two with one of a few
//! rules, and only the difference is kept, in 4 bits with a shared exponent.

/// Samples in a block, and the bytes that they take.
const BLOCK: usize = 28;
const BYTES: usize = 1 + BLOCK / 2;
/// How much of the last sample and of the one before goes into the guess, in parts of 64.
const RULES: [[i32; 2]; 5] = [[0, 0], [60, 0], [115, -52], [98, -55], [122, -60]];
const MARK: &[u8; 8] = b"dasclip1";
/// Nobody needs longer ones: what goes on is a loop.
pub const LONGEST: f32 = 30.0;

/// One recording.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Clip {
    pub name: String,
    /// Who made it, where it is from, and what allows its use.
    pub source: String,
    /// Samples in a second.
    pub rate: u32,
    count: u32,
    blocks: Vec<u8>,
}

impl Clip {
    /// Packs samples from -1 to 1.
    pub fn new(name: &str, source: &str, rate: u32, samples: &[f32]) -> Self {
        let mut blocks = Vec::with_capacity(samples.len().div_ceil(BLOCK) * BYTES);
        let mut before = [0, 0];
        for part in samples.chunks(BLOCK) {
            let whole = |i: usize| part.get(i).map_or(0, |s| (s.clamp(-1.0, 1.0) * 32_767.0).round() as i32);
            let wanted: [i32; BLOCK] = std::array::from_fn(whole);
            let tries = (0..RULES.len()).flat_map(|rule| (0..=12).map(move |shift| (rule, shift)));
            let best = tries.map(|(rule, shift)| packed(&wanted, before, rule, shift)).min_by_key(|t| t.0);
            if let Some((_, bytes, last)) = best {
                blocks.extend(bytes);
                before = last;
            }
        }
        Self { name: name.to_owned(), source: source.to_owned(), rate, count: samples.len() as u32, blocks }
    }

    pub fn seconds(&self) -> f32 {
        self.count as f32 / self.rate as f32
    }

    pub fn samples(&self) -> Vec<f32> {
        let mut out = Vec::with_capacity(self.blocks.len() / BYTES * BLOCK);
        let mut before = [0, 0];
        for block in self.blocks.as_chunks::<BYTES>().0 {
            let (rule, shift) = (usize::from(block[0] >> 4).min(RULES.len() - 1), i32::from(block[0] & 15));
            #[cfg(fault = "recordings_forget_what_was_before")]
            let _ = std::mem::take(&mut before);
            for i in 0..BLOCK {
                let four = block[1 + i / 2] >> (i % 2 * 4) & 15;
                let next = guess(before, rule) + (i32::from((four << 4) as i8 >> 4) << 12 >> shift);
                before = [next.clamp(-32_768, 32_767), before[0]];
                out.push(before[0] as f32 / 32_767.0);
            }
        }
        out.truncate(self.count as usize);
        out
    }
}

fn guess([last, older]: [i32; 2], rule: usize) -> i32 {
    (last * RULES[rule][0] + older * RULES[rule][1] + 32) >> 6
}

/// How far off a block is when it is packed in one way, its bytes, and its last two samples.
fn packed(
    wanted: &[i32; BLOCK],
    mut before: [i32; 2],
    rule: usize,
    shift: i32,
) -> (i64, [u8; BYTES], [i32; 2]) {
    let mut bytes = [0; BYTES];
    bytes[0] = (rule as u8) << 4 | shift as u8;
    let (step, mut off) = (4096 >> shift, 0_i64);
    for (i, wish) in wanted.iter().enumerate() {
        let guessed = guess(before, rule);
        let four = (wish - guessed + step / 2).div_euclid(step).clamp(-8, 7);
        let next = (guessed + four * step).clamp(-32_768, 32_767);
        off += i64::from(next - wish).pow(2);
        bytes[1 + i / 2] |= (four as u8 & 15) << (i % 2 * 4);
        before = [next, before[0]];
    }
    (off, bytes, before)
}

/// All recordings of a game.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Clips {
    pub all: Vec<Clip>,
}

impl Clips {
    /// Those that a sound means by a name: the one that is called so, or all that are called so with a number after it, such
    /// as `step_1` and `step_2`.
    pub fn called<'a>(&'a self, name: &'a str) -> impl Iterator<Item = &'a Clip> {
        self.all.iter().filter(move |clip| {
            let rest = clip.name.strip_prefix(name);
            rest.is_some_and(|rest| {
                let number = rest.strip_prefix('_').unwrap_or("x");
                rest.is_empty() || number.bytes().all(|byte| byte.is_ascii_digit())
            })
        })
    }

    /// Only those that are meant by one of these names.
    pub fn only(&self, names: &[String]) -> Self {
        let mut all: Vec<Clip> = names.iter().flat_map(|name| self.called(name)).cloned().collect();
        all.sort_by(|a, b| a.name.cmp(&b.name));
        all.dedup_by(|a, b| a.name == b.name);
        Self { all }
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = MARK.to_vec();
        out.extend((self.all.len() as u32).to_le_bytes());
        for Clip { name, source, rate, count, blocks } in &self.all {
            for text in [name, source] {
                out.extend((text.len() as u32).to_le_bytes());
                out.extend(text.bytes());
            }
            out.extend([rate.to_le_bytes(), count.to_le_bytes()].as_flattened());
            out.extend(blocks);
        }
        out
    }

    /// # Errors
    /// If this is no such file, or only a part of one.
    pub fn read(bytes: &[u8]) -> Result<Self, String> {
        let short = || "the file with recordings ends too early. Load it again, or make it again".to_owned();
        let mut rest = bytes.strip_prefix(MARK).ok_or(
            "this is no file with recordings. Make one with: cargo das import a.clips source=\"…\" name=file.wav",
        )?;
        let mut take = |count: usize| -> Result<&[u8], String> {
            let (part, more) = rest.split_at_checked(count).ok_or_else(short)?;
            rest = more;
            Ok(part)
        };
        fn number(part: &[u8]) -> u32 {
            part.iter().rev().fold(0, |sum, byte| sum << 8 | u32::from(*byte))
        }
        let mut all = Vec::new();
        for _ in 0..number(take(4)?) {
            let mut text = || -> Result<String, String> {
                let long = number(take(4)?) as usize;
                Ok(String::from_utf8_lossy(take(long)?).into_owned())
            };
            let (name, source) = (text()?, text()?);
            let (rate, count) = (number(take(4)?), number(take(4)?));
            if !(8_000..=48_000).contains(&rate) || count as f32 / rate as f32 > LONGEST + 1.0 {
                return Err(format!("the recording {name} is damaged"));
            }
            let blocks = take((count as usize).div_ceil(BLOCK) * BYTES)?.to_vec();
            all.push(Clip { name, source, rate, count, blocks });
        }
        Ok(Self { all })
    }
}
