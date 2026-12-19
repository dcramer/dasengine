//! Four skins on one picture. A graphics card gives every skin a whole layer, and has room for few of them. Where the finest
//! size of a skin is finer than anyone asked for, and would be left out, it loses nothing on a quarter of a layer.

use das_asset::{Contents, FIRST_SKIN, POINT_BYTES, Packed, SIZES, SKIN, Size, UV_REACH, blocks, extra};

/// Where in a point of a packed mesh these are.
const UV: usize = 20;
const MORE: usize = 27;
const MATERIAL: usize = 31;

/// What is known of the skins of a file: their names, their sizes, and how many of the finest each goes without.
pub struct Skins<'a> {
    pub contents: &'a mut Contents,
    pub all: &'a mut Vec<Vec<Size>>,
    pub without: &'a mut Vec<usize>,
}

/// Where a skin has gone: its new number, and which quarter it has if it shares.
#[derive(Clone, Copy)]
struct Place {
    skin: usize,
    quarter: Option<usize>,
}

/// Puts skins together, and makes the meshes look at their quarters. Says how many layers that saves.
pub fn share(skins: &mut Skins, levels: &mut [Vec<Packed>]) -> usize {
    let count = skins.all.len();
    // A second one, for holes and glow, always goes with the one before it.
    let has_more: Vec<bool> =
        (0..count).map(|i| skins.contents.skins.get(i + 1).is_some_and(|name| is_more(name))).collect();
    let mut may: Vec<bool> = (0..count).map(|i| skins.without[i] >= 1).collect();
    for mesh in levels.iter().flatten() {
        for point in mesh.points.as_chunks::<POINT_BYTES>().0 {
            let Some(skin) = point[MATERIAL].checked_sub(FIRST_SKIN).map(usize::from) else { continue };
            // A skin that repeats needs its edges, and a pattern for up close is as large as its picture.
            let repeats = [uv(point, 0), uv(point, 1)].iter().any(|v| !(-0.001..=1.001).contains(v));
            let close = (extra::CLOSE..extra::KEEPS_AND_GLOWS).contains(&point[MORE]);
            if skin < count && (repeats || close) {
                may[skin] = false;
            }
        }
    }
    let first: Vec<usize> = (0..count).filter(|i| !is_more(&skins.contents.skins[*i])).collect();
    let mut places = vec![Place { skin: 0, quarter: None }; count];
    let (mut names, mut all, mut without) = (Vec::new(), Vec::new(), Vec::new());
    for more in [false, true] {
        let same = || first.iter().copied().filter(|i| has_more[*i] == more);
        let mut groups: Vec<Vec<usize>> = same().filter(|i| !may[*i]).map(|i| vec![i]).collect();
        groups.extend(same().filter(|i| may[*i]).collect::<Vec<_>>().chunks(4).map(<[usize]>::to_vec));
        for group in groups {
            for off in 0..1 + usize::from(more) {
                let own: Vec<usize> = group.iter().map(|skin| skin + off).collect();
                for (quarter, skin) in own.iter().enumerate() {
                    let quarter = (own.len() > 1).then_some(quarter);
                    places[*skin] = Place { skin: all.len(), quarter };
                }
                let title: Vec<&str> = own.iter().map(|skin| skins.contents.skins[*skin].as_str()).collect();
                names.push(title.join(" + "));
                if own.len() > 1 {
                    let four: Vec<&[Size]> = own.iter().map(|skin| &skins.all[*skin][..]).collect();
                    all.push(together(&four));
                    without.push(own.iter().map(|skin| skins.without[*skin]).min().unwrap_or(1) - 1);
                } else {
                    all.push(std::mem::take(&mut skins.all[own[0]]));
                    without.push(skins.without[own[0]]);
                }
            }
        }
    }
    let saved = count - all.len();
    (skins.contents.skins, *skins.all, *skins.without) = (names, all, without);
    for mesh in levels.iter_mut().flatten() {
        for point in mesh.points.as_chunks_mut::<POINT_BYTES>().0 {
            let Some(skin) = point[MATERIAL].checked_sub(FIRST_SKIN).map(usize::from) else { continue };
            let Some(place) = places.get(skin) else { continue };
            point[MATERIAL] = FIRST_SKIN + place.skin as u8;
            if let Some(quarter) = place.quarter {
                let corner = [quarter % 2, quarter / 2];
                for (axis, corner) in corner.into_iter().enumerate() {
                    let new = (uv(point, axis).clamp(0.0, 1.0) + corner as f32) * 0.5;
                    let small = (new / UV_REACH * 32767.0).round() as i16;
                    point[UV + axis * 2..UV + axis * 2 + 2].copy_from_slice(&small.to_le_bytes());
                }
            }
        }
    }
    saved
}

fn is_more(name: &str) -> bool {
    name.ends_with(", holes and glow")
}

fn uv(point: &[u8; POINT_BYTES], axis: usize) -> f32 {
    let at = UV + axis * 2;
    f32::from(i16::from_le_bytes([point[at], point[at + 1]])) / 32767.0 * UV_REACH
}

/// Each on a quarter. Their next smaller sizes are the packed blocks of this one, so nothing is packed twice.
fn together(four: &[&[Size]]) -> Vec<Size> {
    (0..SIZES)
        .map(|number| {
            let wide = (SKIN >> number) / 4;
            if wide == 1 {
                // Only one block is left for all. What is in alpha cannot be mixed, so each gives four of its pixels.
                let last = SIZES - 1;
                let from = |i: usize| {
                    let (x, y) = (i % 4, i / 4);
                    (four.get(y / 2 * 2 + x / 2).unwrap_or(&four[0]), y % 2 * 8 + x % 2 * 2)
                };
                let block = |bytes: &[u8]| *bytes.first_chunk::<16>().unwrap_or(&[0; 16]);
                let color = std::array::from_fn(|i| {
                    let (skin, pixel) = from(i);
                    blocks::unpack_color(&block(&skin[last].color))[pixel]
                });
                let slope = std::array::from_fn(|i| {
                    let (skin, pixel) = from(i);
                    blocks::unpack_pair(&block(&skin[last].slope))[pixel]
                });
                return Size {
                    color: blocks::pack_color(&color).to_vec(),
                    slope: blocks::pack_pair(&slope).to_vec(),
                };
            }
            let half = wide / 2;
            let place = |of: fn(&Size) -> &[u8]| {
                let mut out = Vec::with_capacity(wide * wide * 16);
                for row in 0..wide {
                    for side in 0..2 {
                        // What nobody has is a copy of the first, so that no edge gets another colour.
                        let skin = four.get(row / half * 2 + side).unwrap_or(&four[0]);
                        let start = row % half * half * 16;
                        out.extend(&of(&skin[number + 1])[start..start + half * 16]);
                    }
                }
                out
            };
            Size { color: place(|size| &size.color), slope: place(|size| &size.slope) }
        })
        .collect()
}
