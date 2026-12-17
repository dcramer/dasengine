//! Textures in the forms that graphics cards read without unpacking them: BC7 for colours and BC5 for slopes. Both turn
//! 4 by 4 pixels into 16 bytes. This follows the format's public description, and uses two of BC7's eight modes.

use std::collections::VecDeque;

/// Red, green, blue and alpha of 4 by 4 pixels, row by row.
pub type Block = [[u8; 4]; 16];

const FOUR: [u32; 4] = [0, 21, 43, 64];
const SIXTEEN: [u32; 16] = [0, 4, 9, 13, 17, 21, 26, 30, 34, 38, 43, 47, 51, 55, 60, 64];

struct Bits {
    bytes: [u8; 16],
    at: usize,
}

impl Bits {
    fn put(&mut self, value: u32, count: usize) {
        for bit in 0..count {
            self.bytes[self.at / 8] |= ((value >> bit & 1) as u8) << (self.at % 8);
            self.at += 1;
        }
    }

    fn take(&mut self, count: usize) -> u32 {
        let mut value = 0;
        for bit in 0..count {
            value |= u32::from(self.bytes[self.at / 8] >> (self.at % 8) & 1) << bit;
            self.at += 1;
        }
        value
    }
}

fn between(a: u32, b: u32, share: u32) -> u32 {
    ((64 - share) * a + share * b + 32) >> 6
}

/// The two ends of a line through the colours of a block, along the way in which they differ most.
fn line<const N: usize>(pixels: &[[f32; N]; 16]) -> ([f32; N], [f32; N]) {
    let mean: [f32; N] = std::array::from_fn(|c| pixels.iter().map(|p| p[c]).sum::<f32>() / 16.0);
    let mut spread = [[0.0_f32; N]; N];
    for p in pixels {
        for a in 0..N {
            for b in 0..N {
                spread[a][b] += (p[a] - mean[a]) * (p[b] - mean[b]);
            }
        }
    }
    // A few rounds of multiplying find the strongest way.
    let mut way: [f32; N] = std::array::from_fn(|c| spread[c][c] + 1e-3 * (c + 1) as f32);
    for _ in 0..8 {
        let next: [f32; N] = std::array::from_fn(|a| (0..N).map(|b| spread[a][b] * way[b]).sum());
        let long = next.iter().map(|v| v * v).sum::<f32>().sqrt();
        if long < 1e-6 {
            return (mean, mean);
        }
        way = next.map(|v| v / long);
    }
    let along = |p: &[f32; N]| (0..N).map(|c| (p[c] - mean[c]) * way[c]).sum::<f32>();
    let (low, high) =
        pixels.iter().map(along).fold((f32::MAX, f32::MIN), |(low, high), t| (low.min(t), high.max(t)));
    let end = |t: f32| std::array::from_fn(|c| (mean[c] + way[c] * t).clamp(0.0, 255.0));
    (end(low), end(high))
}

/// The best ends for shares that are already chosen: the smallest sum of squares.
fn refit<const N: usize>(pixels: &[[f32; N]; 16], shares: &[f32; 16]) -> Option<([f32; N], [f32; N])> {
    let (mut aa, mut ab, mut bb) = (0.0, 0.0, 0.0);
    let (mut pa, mut pb) = ([0.0_f32; N], [0.0_f32; N]);
    for (p, t) in pixels.iter().zip(shares) {
        let s = 1.0 - t;
        (aa, ab, bb) = (aa + s * s, ab + s * t, bb + t * t);
        for c in 0..N {
            pa[c] += p[c] * s;
            pb[c] += p[c] * t;
        }
    }
    let whole = aa * bb - ab * ab;
    (whole.abs() > 1e-4).then(|| {
        let end = |v: f32| (v / whole).clamp(0.0, 255.0);
        (
            std::array::from_fn(|c| end(pa[c] * bb - pb[c] * ab)),
            std::array::from_fn(|c| end(pb[c] * aa - pa[c] * ab)),
        )
    })
}

/// The nearest of the colours on a line for each pixel, and how wrong all of them are together.
fn nearest<const N: usize>(
    pixels: &[[u8; 4]; 16],
    first: usize,
    a: [u32; N],
    b: [u32; N],
    shares: &[u32],
) -> ([u32; 16], u32) {
    let mut off = 0;
    let chosen = std::array::from_fn(|i| {
        let wrong = |share: u32| {
            (0..N)
                .map(|c| between(a[c], b[c], share).abs_diff(u32::from(pixels[i][first + c])).pow(2))
                .sum::<u32>()
        };
        let best = (0..shares.len()).min_by_key(|k| wrong(shares[*k])).unwrap_or(0);
        off += wrong(shares[best]);
        best as u32
    });
    (chosen, off)
}

/// One line through all four numbers, with 16 steps. Best where alpha follows the colour.
fn together(block: &Block) -> ([u8; 16], u32) {
    let pixels = block.map(|p| p.map(f32::from));
    let mut ends = line(&pixels);
    let mut best: Option<([u8; 16], u32)> = None;
    for _ in 0..3 {
        let mut here: Option<([u32; 16], u32)> = None;
        for (low, high) in [(0, 0), (0, 1), (1, 0), (1, 1)] {
            let small = |end: [f32; 4], p: u32| end.map(|v| (((v - p as f32) / 2.0 + 0.5) as u32).min(127));
            let (a, b) = (small(ends.0, low), small(ends.1, high));
            let whole = |end: [u32; 4], p: u32| end.map(|v| v << 1 | p);
            let (mut chosen, off) = nearest(block, 0, whole(a, low), whole(b, high), &SIXTEEN);
            if here.is_none_or(|(_, least)| off < least) {
                here = Some((chosen, off));
            }
            if best.is_none_or(|(_, least)| off < least) {
                let (mut a, mut b, mut low, mut high) = (a, b, low, high);
                if chosen[0] > 7 {
                    (a, b, low, high) = (b, a, high, low);
                    chosen = chosen.map(|i| 15 - i);
                }
                let mut bits = Bits { bytes: [0; 16], at: 0 };
                bits.put(1 << 6, 7);
                (0..4).for_each(|c| [a[c], b[c]].into_iter().for_each(|v| bits.put(v, 7)));
                bits.put(low, 1);
                bits.put(high, 1);
                chosen.iter().enumerate().for_each(|(i, v)| bits.put(*v, if i == 0 { 3 } else { 4 }));
                best = Some((bits.bytes, off));
            }
        }
        let shares = here.map(|(chosen, _)| chosen.map(|i| SIXTEEN[i as usize] as f32 / 64.0));
        let Some(better) = shares.and_then(|shares| refit(&pixels, &shares)) else { break };
        ends = better;
    }
    best.unwrap_or(([0; 16], u32::MAX))
}

/// One line for the colour and another for alpha, with 4 steps each. Best where they have nothing to do with each other.
fn apart(block: &Block) -> ([u8; 16], u32) {
    let colors = block.map(|p| [f32::from(p[0]), f32::from(p[1]), f32::from(p[2])]);
    let alphas = block.map(|p| [f32::from(p[3])]);
    let mut ends = line(&colors);
    /// Two ends, what each point takes, and how far off that is.
    type Try = ([u32; 3], [u32; 3], [u32; 16], u32);
    let mut best: Option<Try> = None;
    for _ in 0..3 {
        let small = |end: [f32; 3]| end.map(|v| ((v * 127.0 / 255.0 + 0.5) as u32).min(127));
        let (a, b) = (small(ends.0), small(ends.1));
        let whole = |end: [u32; 3]| end.map(|v| v << 1 | v >> 6);
        let (chosen, off) = nearest(block, 0, whole(a), whole(b), &FOUR);
        if best.is_none_or(|(.., least)| off < least) {
            best = Some((a, b, chosen, off));
        }
        let Some(better) = refit(&colors, &chosen.map(|i| FOUR[i as usize] as f32 / 64.0)) else { break };
        ends = better;
    }
    let mut ends = line(&alphas);
    let mut alpha: Option<(u32, u32, [u32; 16], u32)> = None;
    for _ in 0..3 {
        let (a, b) = ((ends.0[0] + 0.5) as u32, (ends.1[0] + 0.5) as u32);
        let (chosen, off) = nearest(block, 3, [a], [b], &FOUR);
        if alpha.is_none_or(|(.., least)| off < least) {
            alpha = Some((a, b, chosen, off));
        }
        let Some(better) = refit(&alphas, &chosen.map(|i| FOUR[i as usize] as f32 / 64.0)) else { break };
        ends = better;
    }
    let (Some((mut a, mut b, mut chosen, off)), Some((mut c, mut d, mut alpha, wrong))) = (best, alpha)
    else {
        return ([0; 16], u32::MAX);
    };
    if chosen[0] > 1 {
        (a, b, chosen) = (b, a, chosen.map(|i| 3 - i));
    }
    if alpha[0] > 1 {
        (c, d, alpha) = (d, c, alpha.map(|i| 3 - i));
    }
    let mut bits = Bits { bytes: [0; 16], at: 0 };
    bits.put(1 << 5, 6);
    bits.put(0, 2);
    (0..3).for_each(|i| [a[i], b[i]].into_iter().for_each(|v| bits.put(v, 7)));
    bits.put(c, 8);
    bits.put(d, 8);
    for list in [chosen, alpha] {
        list.iter().enumerate().for_each(|(i, v)| bits.put(*v, if i == 0 { 1 } else { 2 }));
    }
    (bits.bytes, off + wrong)
}

/// A block in BC7.
pub fn pack_color(block: &Block) -> [u8; 16] {
    let (one, two) = (together(block), apart(block));
    if one.1 <= two.1 { one.0 } else { two.0 }
}

/// What [`pack_color`] made. Other blocks come out grey, because others can use modes that this does not know.
pub fn unpack_color(bytes: &[u8; 16]) -> Block {
    let mut bits = Bits { bytes: *bytes, at: 0 };
    match bytes[0].trailing_zeros() {
        6 => {
            bits.take(7);
            let ends: [[u32; 2]; 4] = std::array::from_fn(|_| [bits.take(7), bits.take(7)]);
            let last = [bits.take(1), bits.take(1)];
            std::array::from_fn(|i| {
                let share = SIXTEEN[bits.take(if i == 0 { 3 } else { 4 }) as usize];
                ends.map(|[a, b]| between(a << 1 | last[0], b << 1 | last[1], share) as u8)
            })
        }
        5 => {
            bits.take(8);
            let ends: [[u32; 2]; 3] = std::array::from_fn(|_| [bits.take(7), bits.take(7)]);
            let alpha = [bits.take(8), bits.take(8)];
            let mut list = || -> [u32; 16] {
                std::array::from_fn(|i| FOUR[bits.take(if i == 0 { 1 } else { 2 }) as usize])
            };
            let (colors, alphas) = (list(), list());
            std::array::from_fn(|i| {
                let color = ends.map(|[a, b]| between(a << 1 | a >> 6, b << 1 | b >> 6, colors[i]) as u8);
                [color[0], color[1], color[2], between(alpha[0], alpha[1], alphas[i]) as u8]
            })
        }
        _ => [[128; 4]; 16],
    }
}

/// The eight values of half a BC5 block.
fn steps(a: u8, b: u8) -> [u8; 8] {
    let (x, y) = (u32::from(a), u32::from(b));
    if a > b {
        std::array::from_fn(|i| match i {
            0 => a,
            1 => b,
            _ => (((8 - i as u32) * x + (i as u32 - 1) * y + 3) / 7) as u8,
        })
    } else {
        std::array::from_fn(|i| match i {
            0 => a,
            1 => b,
            6 => 0,
            7 => 255,
            _ => (((6 - i as u32) * x + (i as u32 - 1) * y + 2) / 5) as u8,
        })
    }
}

fn pack_one(values: [u8; 16]) -> [u8; 8] {
    let (low, high) = values.iter().fold((255, 0), |(low, high), v| (low.min(*v), high.max(*v)));
    let mut best = ([0; 8], u32::MAX);
    // A little tighter than the furthest values is often better for the rest.
    let room = (high - low) / 4;
    for (cut_low, cut_high) in [(0, 0), (room / 2, room / 2), (room, 0), (0, room), (room, room)] {
        let (a, b) = (high - cut_high, low + cut_low);
        let list = steps(a, b);
        let (mut bits, mut off) = (0_u64, 0);
        for (i, value) in values.iter().enumerate() {
            let wrong = |k: &usize| u32::from(list[*k].abs_diff(*value)).pow(2);
            let k = (0..8).min_by_key(wrong).unwrap_or(0);
            off += wrong(&k);
            bits |= (k as u64) << (i * 3);
        }
        if off < best.1 {
            let mut bytes = [a, b, 0, 0, 0, 0, 0, 0];
            bytes[2..].copy_from_slice(&bits.to_le_bytes()[..6]);
            best = (bytes, off);
        }
    }
    best.0
}

/// A block of two numbers for each pixel in BC5.
pub fn pack_pair(block: &[[u8; 2]; 16]) -> [u8; 16] {
    let mut out = [0; 16];
    out[..8].copy_from_slice(&pack_one(block.map(|p| p[0])));
    out[8..].copy_from_slice(&pack_one(block.map(|p| p[1])));
    out
}

pub fn unpack_pair(bytes: &[u8; 16]) -> [[u8; 2]; 16] {
    let half = |from: usize| unpack_one(&std::array::from_fn(|i| bytes[from + i]));
    let (x, y) = (half(0), half(8));
    std::array::from_fn(|i| [x[i], y[i]])
}

fn unpack_one(bytes: &[u8; 8]) -> [u8; 16] {
    let list = steps(bytes[0], bytes[1]);
    let bits = u64::from_le_bytes(*bytes) >> 16;
    std::array::from_fn(|i| list[(bits >> (i * 3) & 7) as usize])
}

/// How many blocks before this one are looked through.
const BACK: usize = 96;

/// Packs one block after another, and takes again what an earlier block has wherever nobody would see it. The general
/// packing of a file finds such repeats, which makes a skin much smaller. The idea is known as rate-distortion
/// optimization.
#[derive(Default)]
pub struct Alike {
    colors: VecDeque<([u8; 16], Block)>,
    halves: [VecDeque<([u8; 8], [u8; 16])>; 2],
}

/// How far off a block may be, as a sum of squares. Busy blocks hide more than smooth ones.
fn may_be_off(values: impl Iterator<Item = u8> + Clone, each: f32, busy: f32) -> f32 {
    let count = values.clone().count() as f32;
    let mean = values.clone().map(f32::from).sum::<f32>() / count;
    let spread = values.map(|v| (f32::from(v) - mean) * (f32::from(v) - mean)).sum::<f32>();
    count * each + spread * busy
}

fn remember<T>(list: &mut VecDeque<T>, new: T) {
    if list.len() == BACK {
        list.pop_front();
    }
    list.push_back(new);
}

impl Alike {
    pub fn color(&mut self, block: &Block) -> [u8; 16] {
        let own = pack_color(block);
        let looks = unpack_color(&own);
        // From a half on, alpha means something else: metal, or no hole. No pixel may change its side.
        let turns = |other: &Block| {
            block.iter().zip(&looks).zip(other).any(|((wanted, own), other)| {
                let side = wanted[3] >= 128;
                (own[3] >= 128) == side && (other[3] >= 128) != side
            })
        };
        let off = |other: &Block| {
            let pairs = block.iter().flatten().zip(other.iter().flatten());
            let off = pairs.map(|(a, b)| u32::from(a.abs_diff(*b)).pow(2)).sum::<u32>() as f32;
            if turns(other) && !cfg!(fault = "borrowed_blocks_open_holes") { f32::INFINITY } else { off }
        };
        let room = (0..4).map(|c| may_be_off(block.iter().map(move |p| p[c]), 5.0, 0.2)).sum::<f32>();
        let most = off(&looks) + room;
        // A whole block costs almost nothing. The newest comes first, because near repeats are the shortest to write.
        if let Some((bytes, looks)) = self.colors.iter().rev().find(|(_, looks)| off(looks) <= most * 0.8) {
            let found = (*bytes, *looks);
            remember(&mut self.colors, found);
            return found.0;
        }
        // Otherwise only where each pixel lies between the two ends, with ends of its own.
        let mut best = (own, looks, most);
        let pixels = block.map(|p| p.map(f32::from));
        for (bytes, _) in self.colors.iter().rev().filter(|(bytes, _)| bytes[0].trailing_zeros() == 6) {
            let list = u64::from_le_bytes(std::array::from_fn(|i| bytes[8 + i])) >> 1;
            // The first pixel has three bits, and the others have four.
            let step = |i: usize| if i == 0 { list & 7 } else { list >> (i * 4 - 1) & 15 } as usize;
            let shares = std::array::from_fn(|i| SIXTEEN[step(i)] as f32 / 64.0);
            let Some((a, b)) = refit(&pixels, &shares) else { continue };
            let small = |end: [f32; 4]| end.map(|v| ((v / 2.0) as u32).min(127));
            let (a, b) = (small(a), small(b));
            let mut bits = Bits { bytes: [0; 16], at: 0 };
            bits.put(1 << 6, 7);
            (0..4).for_each(|c| [a[c], b[c]].into_iter().for_each(|v| bits.put(v, 7)));
            // The last bit of the second end shares a byte with the first pixel, so it stays as it was.
            bits.put(0, 1);
            bits.bytes[8..].copy_from_slice(&bytes[8..]);
            let looks = unpack_color(&bits.bytes);
            if off(&looks) < best.2 {
                best = (bits.bytes, looks, off(&looks));
            }
        }
        remember(&mut self.colors, (best.0, best.1));
        best.0
    }

    pub fn pair(&mut self, block: &[[u8; 2]; 16]) -> [u8; 16] {
        let mut out = [0; 16];
        for (half, list) in self.halves.iter_mut().enumerate() {
            let values = block.map(|p| p[half]);
            let off = |other: &[u8; 16]| {
                values.iter().zip(other).map(|(a, b)| u32::from(a.abs_diff(*b)).pow(2)).sum::<u32>() as f32
            };
            let own = pack_one(values);
            let looks = unpack_one(&own);
            let most = off(&looks) + may_be_off(values.into_iter(), 5.0, 0.2);
            let same = list.iter().rev().find(|(_, looks)| off(looks) <= most * 0.8).copied();
            let mut best = same.unwrap_or((own, looks));
            if same.is_none() {
                let mut least = most;
                for (bytes, _) in list.iter() {
                    let mut bytes = *bytes;
                    bytes[..2].copy_from_slice(&own[..2]);
                    let looks = unpack_one(&bytes);
                    if off(&looks) < least {
                        (best, least) = ((bytes, looks), off(&looks));
                    }
                }
            }
            remember(list, best);
            out[half * 8..half * 8 + 8].copy_from_slice(&best.0);
        }
        out
    }
}
