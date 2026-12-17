//! What an imported model wears: a picture of its colours and one of its slopes, each with all of its smaller sizes. If it
//! has holes or parts that glow, a second one says where.

use crate::blocks::{Alike, Block};
use das_math::{Vec3, powf};

/// How many pixels every skin is wide and high. They share one large texture, so they have to be the same.
pub const SKIN: usize = 1024;
/// How many sizes there are, down to one block of 4 pixels.
pub const SIZES: usize = 9;

/// A picture with red, green, blue and alpha.
#[derive(Clone, Debug)]
pub struct Picture {
    pub width: usize,
    pub height: usize,
    pub pixels: Vec<[u8; 4]>,
}

/// One size of a skin.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Size {
    /// BC7: colour as on a screen. Alpha says how rough it is, from 0 to a half, and the same for metal from there on.
    pub color: Vec<u8>,
    /// BC5: how far the surface leans along the picture's width and height.
    pub slope: Vec<u8>,
}

#[derive(Clone, Copy, Default)]
pub struct Pictures<'a> {
    pub color: Option<&'a Picture>,
    /// Slopes with green pointing up, as in glTF.
    pub slope: Option<&'a Picture>,
    /// Green is roughness and blue is metal, as in glTF.
    pub rough: Option<&'a Picture>,
    /// Red is how open it is, as in glTF.
    pub open: Option<&'a Picture>,
    /// What shines by itself.
    pub glow: Option<&'a Picture>,
    /// One can see through wherever the alpha of the colour is less than this.
    pub holes: Option<f32>,
}

#[derive(Clone, Copy)]
struct Texel {
    color: Vec3,
    slope: Vec3,
    rough: f32,
    metal: f32,
    /// Less than a half is a hole.
    cover: f32,
}

fn linear(v: f32) -> f32 {
    if v <= 0.04045 { v / 12.92 } else { powf((v + 0.055) / 1.055, 2.4) }
}

fn on_screen(v: f32) -> f32 {
    if v <= 0.003_130_8 { v * 12.92 } else { 1.055 * powf(v, 1.0 / 2.4) - 0.055 }
}

/// The mean of the part of a picture that one pixel of the skin covers, or a blend of its neighbours if it is smaller.
fn sample(picture: &Picture, x: usize, y: usize, map: impl Fn([u8; 4]) -> [f32; 4]) -> [f32; 4] {
    let (w, h) = (picture.width, picture.height);
    let get = |x: usize, y: usize| map(picture.pixels[(y % h) * w + x % w]);
    if w >= SKIN && h >= SKIN && w % SKIN == 0 && h % SKIN == 0 {
        let (sx, sy) = (w / SKIN, h / SKIN);
        let mut sum = [0.0; 4];
        for j in 0..sy {
            for i in 0..sx {
                let found = get(x * sx + i, y * sy + j);
                (0..4).for_each(|c| sum[c] += found[c]);
            }
        }
        return sum.map(|v| v / (sx * sy) as f32);
    }
    let place = |at: usize, size: usize| {
        let at = (at as f32 + 0.5) * size as f32 / SKIN as f32 - 0.5 + size as f32;
        (at.floor() as usize, at - at.floor())
    };
    let ((x, tx), (y, ty)) = (place(x, w), place(y, h));
    let corners = [get(x, y), get(x + 1, y), get(x, y + 1), get(x + 1, y + 1)];
    let shares = [(1.0 - tx) * (1.0 - ty), tx * (1.0 - ty), (1.0 - tx) * ty, tx * ty];
    std::array::from_fn(|c| corners.iter().zip(shares).map(|(corner, share)| corner[c] * share).sum())
}

/// All sizes of a skin, the largest first.
pub fn skin(pictures: &Pictures) -> Vec<Size> {
    let mut all = smaller(texels(pictures));
    if pictures.holes.is_some() {
        fill_holes(&mut all);
    }
    let pixel = |Texel { color, rough, metal, .. }: &Texel| {
        let kind = if *metal >= 0.5 { 128 } else { 0 };
        let [r, g, b] = color.to_array().map(|v| small(on_screen(v)));
        [r, g, b, kind + (rough.clamp(0.0, 1.0) * 127.0 + 0.5) as u8]
    };
    all.iter().map(|(wide, texels)| pack(texels, *wide, &pixel)).collect()
}

/// All sizes of what goes with a skin that has holes or glows. Its colour is the glow, and its alpha is less than a half in
/// a hole. Its slopes say nothing.
pub fn holes_and_glow(pictures: &Pictures) -> Vec<Size> {
    let glow = Pictures { color: pictures.glow, ..Pictures::default() };
    let mut own = texels(&glow);
    if pictures.holes.is_some() {
        own.iter_mut().zip(texels(pictures)).for_each(|(own, skin)| own.cover = skin.cover);
    }
    let all = smaller(own);
    let part = |texels: &[Texel], times: f32| {
        texels.iter().filter(|texel| texel.cover * times >= 0.5).count() as f32 / texels.len() as f32
    };
    let right = part(&all[0].1, 1.0);
    let pack = |(wide, texels): &(usize, Vec<Texel>)| {
        // Thin leaves would vanish from afar, because their mean is less than a half. So each size covers as much as the
        // largest, after Castano, "Computing alpha mipmaps", 2010.
        let (mut low, mut high) = (0.0, 8.0);
        for _ in 0..16 {
            let middle = (low + high) * 0.5;
            if part(texels, middle) < right { low = middle } else { high = middle }
        }
        let times =
            if right >= 1.0 || right <= 0.0 || cfg!(fault = "trees_go_bald_from_afar") { 1.0 } else { high };
        pack(texels, *wide, &|texel| {
            let [r, g, b] = texel.color.to_array().map(|v| small(on_screen(v)));
            [r, g, b, small(texel.cover * times)]
        })
    };
    all.iter().map(pack).collect()
}

/// Behind a hole there is often black. It would show around every leaf, so the colour of the leaf goes on there.
fn fill_holes(all: &mut [(usize, Vec<Texel>)]) {
    for i in (1..all.len()).rev() {
        let (larger, smaller) = all.split_at_mut(i);
        let ((wide, large), (half, small)) = (&mut larger[i - 1], &smaller[0]);
        for (at, texel) in large.iter_mut().enumerate().filter(|(_, texel)| texel.cover < 0.02) {
            texel.color = small[at / *wide / 2 * *half + at % *wide / 2].color;
        }
    }
}

fn small(v: f32) -> u8 {
    (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8
}

fn texels(pictures: &Pictures) -> Vec<Texel> {
    let bytes = |p: [u8; 4]| p.map(|v| f32::from(v) / 255.0);
    let mut table = [0.0; 256];
    (0..256).for_each(|i| table[i] = linear(i as f32 / 255.0));
    let mut texels = Vec::with_capacity(SKIN * SKIN);
    for y in 0..SKIN {
        for x in 0..SKIN {
            let of = |picture: Option<&Picture>, or: [f32; 4]| picture.map_or(or, |p| sample(p, x, y, bytes));
            let color = pictures.color.map_or([1.0; 4], |p| {
                sample(p, x, y, |v| {
                    [
                        table[v[0] as usize],
                        table[v[1] as usize],
                        table[v[2] as usize],
                        f32::from(v[3]) / 255.0,
                    ]
                })
            });
            let slope = of(pictures.slope, [0.5, 0.5, 1.0, 1.0]);
            let rough = of(pictures.rough, [1.0; 4]);
            // The renderer finds larger hollows itself. Small ones are only known here.
            let open = 0.5 + 0.5 * of(pictures.open, [1.0; 4])[0];
            texels.push(Texel {
                color: Vec3::new(color[0], color[1], color[2]) * open,
                slope: Vec3::new(
                    slope[0] * 2.0 - 1.0,
                    slope[1] * 2.0 - 1.0,
                    (slope[2] * 2.0 - 1.0).max(0.05),
                )
                .direction_or(Vec3::Z),
                rough: rough[1],
                metal: rough[2],
                cover: pictures.holes.map_or(1.0, |least| (color[3] * 0.5 / least.max(0.002)).min(1.0)),
            });
        }
    }
    texels
}

/// Every size and how wide it is, the largest first.
fn smaller(texels: Vec<Texel>) -> Vec<(usize, Vec<Texel>)> {
    let mut all = vec![(SKIN, texels)];
    while all[all.len() - 1].0 > 4 {
        let (wide, last) = &all[all.len() - 1];
        let next = (wide / 2, half(last, *wide));
        all.push(next);
    }
    all
}

fn half(texels: &[Texel], wide: usize) -> Vec<Texel> {
    let small = wide / 2;
    let mut out = Vec::with_capacity(small * small);
    for y in 0..small {
        for x in 0..small {
            let four = [(0, 0), (1, 0), (0, 1), (1, 1)].map(|(i, j)| texels[(y * 2 + j) * wide + x * 2 + i]);
            let mean = |of: fn(&Texel) -> f32| four.iter().map(of).sum::<f32>() * 0.25;
            let sum = |of: fn(&Texel) -> Vec3| four.iter().map(of).fold(Vec3::ZERO, |sum, v| sum + v) * 0.25;
            let slope = sum(|t| t.slope);
            // Bumps that are too small to see from there make the surface rougher instead.
            let lost =
                if cfg!(fault = "small_bumps_vanish") { 0.0 } else { (1.0 - slope.length()).clamp(0.0, 0.5) };
            let rough = mean(|t| t.rough);
            #[cfg(not(fault = "colours_are_mixed_as_on_a_screen"))]
            let color = {
                let cover = mean(|t| t.cover);
                if cover > 0.001 { sum(|t| t.color * t.cover) / cover } else { sum(|t| t.color) }
            };
            #[cfg(fault = "colours_are_mixed_as_on_a_screen")]
            let color = Vec3::from_array(
                sum(|t| Vec3::from_array(t.color.to_array().map(on_screen))).to_array().map(linear),
            );
            out.push(Texel {
                color,
                slope: slope.direction_or(Vec3::Z),
                rough: (rough * rough + lost).sqrt().min(1.0),
                metal: mean(|t| t.metal),
                cover: mean(|t| t.cover),
            });
        }
    }
    out
}

/// The four numbers of a pixel.
type Pixel<'a> = &'a (dyn Fn(&Texel) -> [u8; 4] + Sync);

fn pack(texels: &[Texel], wide: usize, pixel: Pixel) -> Size {
    let blocks = wide / 4;
    let threads = if blocks >= 64 { 8 } else { 1 };
    let rows = blocks.div_ceil(threads);
    let parts: Vec<Size> = std::thread::scope(|scope| {
        let work: Vec<_> = (0..threads)
            .map(|part| {
                scope.spawn(move || {
                    pack_rows(texels, wide, pixel, part * rows..((part + 1) * rows).min(blocks))
                })
            })
            .collect();
        work.into_iter().map(|work| work.join().unwrap_or_default()).collect()
    });
    parts.into_iter().fold(Size::default(), |mut all, part| {
        all.color.extend(part.color);
        all.slope.extend(part.slope);
        all
    })
}

fn pack_rows(texels: &[Texel], wide: usize, pixel: Pixel, rows: std::ops::Range<usize>) -> Size {
    let (mut out, mut alike) = (Size::default(), Alike::default());
    for by in rows {
        for bx in 0..wide / 4 {
            let texel = |i: usize| &texels[(by * 4 + i / 4) * wide + bx * 4 + i % 4];
            let block: Block = std::array::from_fn(|i| pixel(texel(i)));
            out.color.extend(alike.color(&block));
            let lean = std::array::from_fn(|i| {
                let slope = texel(i).slope;
                [small(slope.x * 0.5 + 0.5), small(slope.y * 0.5 + 0.5)]
            });
            out.slope.extend(alike.pair(&lean));
        }
    }
    out
}
