//! What games may rely on when they bring in models from other programs.

use das_asset::{
    Arriving, Bone, Contents, Corner, FIRST_SKIN, Later, Of, Outline, POINT_BYTES, Packed, Paint, Part,
    Picture, Pictures, Piece, SIZES, SKIN, Sealed, Simplifier, Size, Take, apart, blocks, holes_and_glow,
    put_point, skin, small_turn, tidy, write,
};
use das_math::{Quat, Random, Vec3, cos, sin};
use std::{collections::HashMap, f32::consts::TAU};

fn random_block(random: &mut Random, spread: f32) -> blocks::Block {
    let base: [f32; 4] = std::array::from_fn(|_| random.between(40.0, 215.0));
    let way: [f32; 4] = std::array::from_fn(|_| random.between(-1.0, 1.0));
    std::array::from_fn(|_| {
        let along = random.between(-spread, spread);
        std::array::from_fn(|c| {
            (base[c] + way[c] * along + random.between(-2.0, 2.0)).clamp(0.0, 255.0) as u8
        })
    })
}

/// Decibels, as pictures are compared. Above 40 nobody sees a difference.
fn likeness(errors: impl Iterator<Item = f32>) -> f32 {
    let (sum, count) = errors.fold((0.0, 0.0), |(sum, count), e| (sum + e * e, count + 1.0));
    let mean: f32 = sum / count;
    // log10 of 255² / mean, without a function that differs between machines.
    let (mut left, mut db) = (255.0 * 255.0 / mean.max(1e-6), 0.0);
    while left >= 1.258_925_4 {
        left /= 1.258_925_4;
        db += 1.0;
    }
    db
}

#[test]
fn packed_pictures_look_the_same() {
    let mut random = Random::new(4);
    let blocks: Vec<_> = (0..600).map(|i| random_block(&mut random, (i % 60) as f32)).collect();
    let colors = blocks.iter().flat_map(|block| {
        let found = blocks::unpack_color(&blocks::pack_color(block));
        block
            .iter()
            .flatten()
            .zip(found.into_iter().flatten())
            .map(|(a, b)| f32::from(*a) - f32::from(b))
            .collect::<Vec<_>>()
    });
    let like = likeness(colors);
    let pairs = blocks.iter().flat_map(|block| {
        let block = block.map(|[x, y, ..]| [x, y]);
        let found = blocks::unpack_pair(&blocks::pack_pair(&block));
        block
            .into_iter()
            .flatten()
            .zip(found.into_iter().flatten())
            .map(|(a, b)| f32::from(a) - f32::from(b))
            .collect::<Vec<_>>()
    });
    let like_pairs = likeness(pairs);
    println!("colours {like} dB, slopes {like_pairs} dB");
    assert!(like >= 41.0 && like_pairs >= 45.0, "colours {like} dB, slopes {like_pairs} dB");
}

/// Blocks that borrow from earlier ones are a little further off, but not by much, and they repeat often.
#[test]
fn borrowed_blocks_still_look_like_the_picture() {
    let mut random = Random::new(9);
    let mut alike = blocks::Alike::default();
    let (mut off, mut off_pairs, mut seen) = (Vec::new(), Vec::new(), std::collections::BTreeSet::new());
    for i in 0..2000 {
        let block = random_block(&mut random, (i % 40) as f32);
        let bytes = alike.color(&block);
        seen.insert(bytes[8..].to_vec());
        let pairs = block.iter().flatten().zip(blocks::unpack_color(&bytes).into_iter().flatten());
        off.extend(pairs.map(|(a, b)| f32::from(*a) - f32::from(b)));
        let block = block.map(|[x, y, ..]| [x, y]);
        let pairs =
            block.into_iter().flatten().zip(blocks::unpack_pair(&alike.pair(&block)).into_iter().flatten());
        off_pairs.extend(pairs.map(|(a, b)| f32::from(a) - f32::from(b)));
    }
    let (like, like_pairs) = (likeness(off.into_iter()), likeness(off_pairs.into_iter()));
    println!("colours {like} dB, slopes {like_pairs} dB, {} of 2000 lists", seen.len());
    assert!(like >= 38.0 && like_pairs >= 38.0, "colours {like} dB, slopes {like_pairs} dB");
    assert!(seen.len() < 1900, "{} of 2000 are new", seen.len());
}

/// A bumpy ball of `wide` by `high` squares, with a seam where its picture begins and ends.
fn ball(wide: usize, high: usize) -> (Vec<Corner>, Vec<u32>) {
    let mut corners = Vec::new();
    for y in 0..=high {
        for x in 0..=wide {
            let (u, v) = (x as f32 / wide as f32, y as f32 / high as f32);
            // The first and the last column are the same points.
            let (around, down) = ((x % wide) as f32 / wide as f32 * TAU, v * TAU * 0.5);
            let flat = if y == 0 || y == high { 0.0 } else { sin(down) };
            let way = Vec3::new(cos(around) * flat, cos(down), sin(around) * flat);
            let bump = 1.0 + 0.06 * sin(way.x * 9.0) * sin(way.y * 7.0 + 1.0) * sin(way.z * 8.0);
            let paint = Paint {
                color: [200, 180, 160, 255],
                stuff: [200, 0, 0, FIRST_SKIN],
                bones: [0; 4],
                weights: [255, 0, 0, 0],
            };
            corners.push(Corner { at: way * bump, facing: way, uv: [u, v], paint });
        }
    }
    let mut order = Vec::new();
    for y in 0..high {
        for x in 0..wide {
            let at = |i: usize, j: usize| ((y + j) * (wide + 1) + x + i) as u32;
            // At the ends one of the two would be a line.
            if y > 0 {
                order.extend([at(0, 0), at(1, 0), at(1, 1)]);
            }
            if y + 1 < high {
                order.extend([at(0, 0), at(1, 1), at(0, 1)]);
            }
        }
    }
    (corners, order)
}

/// How far a point is from a triangle.
fn off(p: Vec3, [a, b, c]: [Vec3; 3]) -> f32 {
    let normal = (b - a).cross(c - a);
    let inside = |from: Vec3, to: Vec3| (to - from).cross(p - from).dot(normal) >= 0.0;
    if inside(a, b) && inside(b, c) && inside(c, a) && normal.length() > 1e-9 {
        return (p - a).dot(normal.direction_or(Vec3::Y)).abs();
    }
    let line = |from: Vec3, to: Vec3| {
        let along = to - from;
        let part = ((p - from).dot(along) / along.length_squared().max(1e-12)).clamp(0.0, 1.0);
        (p - from - along * part).length()
    };
    line(a, b).min(line(b, c)).min(line(c, a))
}

#[test]
fn a_simpler_shape_stays_whole_and_says_how_far_off_it_is() {
    let (corners, order) = ball(64, 40);
    let mut simplifier = Simplifier::new(&corners, &order);
    let mut before = order.len();
    for count in [2400, 900, 300, 100] {
        let simple = simplifier.reduce(count, 1.0);
        assert!(
            simple.len() / 3 <= count,
            "{count} triangles were wanted, and there are {}",
            simple.len() / 3
        );
        assert!(simple.len() < before);
        before = simple.len();
        // Every side of every triangle belongs to exactly one other triangle, or there would be a hole. Points on the
        // seam count as one.
        let place = |i: u32| corners[i as usize].at.to_array().map(|part| (part * 1e5) as i32);
        let mut sides: HashMap<([i32; 3], [i32; 3]), i32> = HashMap::new();
        for three in simple.chunks(3) {
            for i in 0..3 {
                let (a, b) = (place(three[i]), place(three[(i + 1) % 3]));
                assert_ne!(a, b, "a triangle that is only a line is left");
                *sides.entry((a, b)).or_default() += 1;
                *sides.entry((b, a)).or_default() -= 1;
            }
        }
        let holes = sides.values().filter(|count| **count != 0).count();
        assert_eq!(holes, 0, "{count} triangles have holes between them");
        // It says how far off it is. That is an estimate, so up to twice as much is fine.
        let far = corners.iter().step_by(7).map(|corner| {
            let near = simple.chunks(3).map(|t| off(corner.at, [0, 1, 2].map(|i| corners[t[i] as usize].at)));
            near.fold(f32::MAX, f32::min)
        });
        let worst = far.fold(0.0, f32::max);
        println!("{count} triangles: {worst:.4} off, and it says {:.4}", simplifier.error);
        assert!(worst < simplifier.error * 2.0 + 0.002, "{worst} off, but it says {}", simplifier.error);
        // Nothing was turned inside out.
        let wrong = simple.chunks(3).filter(|t| {
            let [a, b, c] = [0, 1, 2].map(|i| corners[t[i] as usize].at);
            (b - a).cross(c - a).dot(a + b + c) < 0.0
        });
        assert!(wrong.count() * 50 <= simple.len() / 3, "triangles were turned inside out");
    }
}

/// A flat ring with a gap, as the letter C, that lies askew. Everything on it could go without a mistake, so only the
/// rules say what may.
fn sheet() -> (Vec<Corner>, Vec<u32>) {
    let (long, across) = (72, 6);
    let turn = Quat::around(Vec3::new(0.3, 0.5, 0.8).direction_or(Vec3::Y), 1.1);
    let mut corners = Vec::new();
    for x in 0..=long {
        for y in 0..=across {
            let around = 0.2 + x as f32 / long as f32 * 5.8;
            let far = 0.5 + y as f32 / across as f32 * 0.7;
            let at = turn.turn(Vec3::new(cos(around) * far, 0.0, sin(around) * far));
            corners.push(Corner {
                at,
                facing: turn.turn(-Vec3::Y),
                uv: [around * 0.1, far],
                paint: Paint::default(),
            });
        }
    }
    let at = |x: usize, y: usize| (x * (across + 1) + y) as u32;
    let squares = (0..long).flat_map(|x| (0..across).map(move |y| (x, y)));
    let order = squares.flat_map(|(x, y)| {
        [at(x, y), at(x + 1, y), at(x + 1, y + 1), at(x, y), at(x + 1, y + 1), at(x, y + 1)]
    });
    (corners, order.collect())
}

#[test]
fn a_flat_shape_keeps_its_outline_and_no_triangle_turns_over() {
    let (corners, order) = sheet();
    let sum = |order: &[u32]| {
        order.chunks(3).fold(Vec3::ZERO, |sum, t| {
            let [a, b, c] = [0, 1, 2].map(|i| corners[t[i] as usize].at);
            sum + (b - a).cross(c - a) * 0.5
        })
    };
    let whole = sum(&order);
    let mut simplifier = Simplifier::new(&corners, &order);
    for count in [500, 250, 120, 60] {
        let simple = simplifier.reduce(count, 0.05);
        let turned = simple.chunks(3).filter(|t| sum(t).dot(whole) <= 0.0).count();
        assert_eq!(turned, 0, "{turned} of {} triangles have turned over", simple.len() / 3);
        let area = sum(&simple).length() / whole.length();
        println!("{} triangles have {area:.4} of the area", simple.len() / 3);
        assert!((0.93..=1.07).contains(&area), "{area} of the area is left");
    }
}

#[test]
fn the_same_model_is_simplified_the_same_way() {
    let (corners, order) = sheet();
    let make = || {
        let mut simplifier = Simplifier::new(&corners, &order);
        let levels = [900, 300, 60].map(|count| simplifier.reduce(count, 1.0));
        (levels, simplifier.error.to_bits())
    };
    let first = make();
    assert!((0..12).all(|_| make() == first), "the same model came out different");
}

#[test]
fn tidying_only_changes_the_order() {
    let (corners, order) = ball(24, 16);
    let (tidied, used) = tidy(&order, corners.len());
    let turned =
        |[a, b, c]: [u32; 3]| [[a, b, c], [b, c, a], [c, a, b]].into_iter().min().unwrap_or([a, b, c]);
    let mut before: Vec<_> = order.chunks(3).map(|t| turned([t[0], t[1], t[2]])).collect();
    let mut after: Vec<_> =
        tidied.chunks(3).map(|t| turned([t[0], t[1], t[2]].map(|i| used[i as usize]))).collect();
    before.sort_unstable();
    after.sort_unstable();
    assert_eq!(before, after);
}

fn flat_picture(color: [u8; 4]) -> Picture {
    Picture { width: 8, height: 8, pixels: vec![color; 64] }
}

/// Four pixels of the smallest size.
fn smallest(sizes: &[Size]) -> ([u8; 4], [u8; 2]) {
    let last = sizes.last().expect("there are sizes");
    let color = blocks::unpack_color(last.color[..16].try_into().unwrap());
    let slope = blocks::unpack_pair(last.slope[..16].try_into().unwrap());
    (color[5], slope[5])
}

#[test]
fn leaves_are_as_thick_from_afar_and_have_no_dark_edges() {
    // Thin green stripes of many widths that cross, with black behind the holes.
    let leaf = |i: usize| {
        let (x, y) = (i % 1024, i / 1024);
        (x * 7 + y * 3) % 211 < 40 || (x * 2 + y * 5) % 173 < 12
    };
    let pixels = (0..1024 * 1024).map(|i| if leaf(i) { [30, 180, 40, 255] } else { [0, 0, 0, 0] }).collect();
    let picture = Picture { width: 1024, height: 1024, pixels };
    let pictures = Pictures { color: Some(&picture), holes: Some(0.5), ..Default::default() };
    let covers = |size: &Size| {
        let pixels = size.color.as_chunks::<16>().0.iter().flat_map(blocks::unpack_color);
        let all: Vec<u8> = pixels.map(|pixel| pixel[3]).collect();
        all.iter().filter(|alpha| **alpha >= 128).count() as f32 / all.len() as f32
    };
    let sizes = holes_and_glow(&pictures);
    let right = covers(&sizes[0]);
    assert!((0.2..0.3).contains(&right), "{right}");
    for (number, size) in sizes.iter().enumerate().take(6) {
        let found = covers(size);
        assert!((found - right).abs() < 0.05, "size {number} covers {found:.3}, and the largest {right:.3}");
    }
    for (number, size) in skin(&pictures).iter().enumerate() {
        for pixel in size.color.as_chunks::<16>().0.iter().step_by(37).flat_map(blocks::unpack_color) {
            assert!(pixel[1] > 150, "size {number} has a dark spot {pixel:?}");
        }
    }
}

#[test]
fn skins_keep_their_colours_from_afar_and_bumps_become_roughness() {
    // Half white and half black in fine stripes is half as much light, and that is far lighter than 127 on a screen.
    let stripes = Picture {
        width: 1024,
        height: 1024,
        pixels: (0..1024 * 1024)
            .map(|i| if i % 2 == 0 { [255, 255, 255, 255] } else { [0, 0, 0, 255] })
            .collect(),
    };
    let smooth = flat_picture([255, 51, 0, 255]);
    let all = |color, slope, rough| {
        skin(&Pictures { color: Some(color), slope, rough, open: None, ..Default::default() })
    };
    let sizes = all(&stripes, None, Some(&smooth));
    assert_eq!(sizes.len(), SIZES);
    let ([light, ..], slope) = smallest(&sizes);
    assert!((180..=195).contains(&light), "half the light is about 188 on a screen, not {light}");
    assert!(slope.iter().all(|part| (125..=130).contains(part)), "nothing leans, but it says {slope:?}");
    let ([.., flat], _) = smallest(&sizes);
    // The same with bumps in all directions.
    let bumpy = Picture {
        width: 1024,
        height: 1024,
        pixels: (0..1024 * 1024)
            .map(|i| if i % 2 == 0 { [217, 127, 217, 255] } else { [38, 127, 217, 255] })
            .collect(),
    };
    let ([.., bumps], slope) = smallest(&all(&stripes, Some(&bumpy), Some(&smooth)));
    assert!(
        slope.iter().all(|part| (124..=131).contains(part)),
        "both sides even out, but it says {slope:?}"
    );
    assert!(bumps > flat + 20, "bumps that are too small to see must make it rougher: {bumps} and {flat}");
    assert!(bumps < 128, "it is no metal");
    let metal = flat_picture([255, 51, 255, 255]);
    let ([.., alpha], _) = smallest(&all(&stripes, None, Some(&metal)));
    assert!(alpha >= 128, "it is metal");
}

fn two_bones() -> Vec<Bone> {
    let bone = |name: &str, parent, y| Bone { name: name.to_owned(), parent, at: Vec3::new(0.0, y, 0.0) };
    vec![bone("low", None, -1.0), bone("high", Some(0), 0.5)]
}

/// The second bone turns back and forth, and the first goes up.
fn wave() -> Take {
    let turn = |m: usize| small_turn(Quat::around(Vec3::Z, 2.5 * sin(m as f32 * 0.3)));
    Take {
        name: "wave".to_owned(),
        moments: 40,
        pace: 1.25,
        turns: vec![vec![small_turn(Quat::NONE)], (0..40).map(turn).collect()],
        shifts: vec![(0, (0..40).map(|m| Vec3::Y * (m as f32 * 0.01)).collect())],
    }
}

fn a_file(random: &mut Random) -> (Vec<Part>, Vec<u8>) {
    let (corners, order) = ball(12, 8);
    let (order, used) = tidy(&order, corners.len());
    let mut points = Vec::new();
    for corner in used.iter().map(|i| &corners[*i as usize]) {
        put_point(&mut points, corner.at, corner.facing, corner.uv, &corner.paint);
    }
    let reach = corners.iter().map(|corner| corner.at.length()).fold(0.0, f32::max);
    let mesh = Packed { points, order, reach, ..Packed::default() };
    let size = |number: usize, random: &mut Random| {
        let bytes = (256_usize >> number).pow(2) * 16;
        let mut some = || (0..bytes).map(|i| if i % 7 == 0 { random.below(256) as u8 } else { 9 }).collect();
        Size { color: some(), slope: some() }
    };
    let outline = Outline {
        name: "stone".to_owned(),
        low: Vec3::new(-1.0, -1.0, -1.0),
        high: Vec3::new(1.0, 1.0, 1.0),
        errors: vec![0.0],
    };
    let parts = vec![
        Part::Contents(Contents { skins: vec!["stone grey".to_owned()], shapes: vec![outline] }),
        Part::Skin { skin: 0, sizes: (4..SIZES).map(|number| (number, size(number, random))).collect() },
        Part::Bones { shape: 0, bones: two_bones() },
        Part::Level { shape: 0, level: 0, mesh },
        Part::Take { shape: 0, take: wave() },
        Part::Skin { skin: 0, sizes: vec![(3, size(3, random))] },
    ];
    let file = write(&parts);
    (parts, file)
}

/// Points are kept to a 65535th of the size of their shape.
fn same(found: &Part, part: &Part) -> bool {
    let (Part::Level { mesh: found, .. }, Part::Level { mesh, .. }) = (found, part) else {
        return found == part;
    };
    let place = |point: &[u8]| [0, 4, 8].map(|at| f32::from_le_bytes(point[at..at + 4].try_into().unwrap()));
    let near = |a: &[u8], b: &[u8]| place(a).iter().zip(place(b)).all(|(a, b)| (a - b).abs() < 2.2 / 65535.0);
    let mut both = found.points.chunks(POINT_BYTES).zip(mesh.points.chunks(POINT_BYTES));
    found.points.len() == mesh.points.len()
        && found.order == mesh.order
        && both.all(|(a, b)| near(a, b) && a[12..] == b[12..])
}

/// Most of a large file is never needed, so what waits must not take several times its room.
#[test]
fn a_part_is_as_small_as_in_the_file_until_it_is_opened() {
    let (_, file) = a_file(&mut Random::new(5));
    let sealed = Arriving::default().more_sealed(&file).unwrap();
    let waits = sealed.iter().map(Sealed::bytes).sum::<usize>();
    assert!(waits <= file.len(), "{waits} bytes wait of a file with {}", file.len());
    let opened: Vec<Part> = sealed.iter().map(|part| part.open().unwrap()).collect();
    assert_eq!(write(&opened), write(&Arriving::default().more(&file).unwrap()));
}

#[test]
fn a_download_that_broke_off_is_noticed() {
    let (parts, file) = a_file(&mut Random::new(8));
    // Exactly between two parts, where nothing is left over.
    let shorter = write(&parts[..5]);
    let end = shorter.len() - 5;
    assert_eq!(shorter[..end], file[..end]);
    let mut arriving = Arriving::default();
    assert_eq!(arriving.more(&file[..end]).unwrap().len(), 5);
    assert!(!arriving.is_whole());
    arriving.more(&file[end..]).unwrap();
    assert!(arriving.is_whole());
}

#[test]
fn a_file_is_the_same_however_it_arrives() {
    let mut random = Random::new(8);
    let (parts, file) = a_file(&mut random);
    for _ in 0..40 {
        let (mut arriving, mut found, mut at) = (Arriving::default(), Vec::new(), 0);
        while at < file.len() {
            assert!(!arriving.is_whole(), "it says that it is whole after {at} of {} bytes", file.len());
            let end = (at + 1 + random.below(20_000) as usize).min(file.len());
            found.extend(arriving.more(&file[at..end]).unwrap());
            at = end;
        }
        assert!(arriving.is_whole());
        for (found, part) in found.iter().zip(&parts) {
            assert!(same(found, part), "part {:?} changed on the way", std::mem::discriminant(part));
        }
        assert_eq!(found.len(), parts.len());
    }
}

#[test]
fn coarse_parts_can_be_used_before_the_rest_is_there() {
    let (_, file) = a_file(&mut Random::new(8));
    let mut arriving = Arriving::default();
    // The last part is most of the file.
    let found = arriving.more(&file[..file.len() / 2]).unwrap();
    assert!(found.iter().any(|part| matches!(part, Part::Level { .. })), "the shape should be there already");
    assert!(!arriving.is_whole());
}

/// A file with two levels and skins up to 1024 points wide, as models really have.
fn a_large_file() -> Vec<Part> {
    let (mut parts, _) = a_file(&mut Random::new(5));
    let Part::Contents(contents) = &mut parts[0] else { panic!("the contents come first") };
    contents.shapes[0].errors = vec![0.0, 0.01];
    let Part::Level { mesh, .. } = &mut parts[3] else { panic!("the shape should be here") };
    let coarse = Packed { order: mesh.order[..30].to_vec(), ..mesh.clone() };
    // Small parts are not worth a question of their own.
    mesh.order = mesh.order.repeat(30);
    parts.insert(3, Part::Level { shape: 0, level: 1, mesh: coarse });
    for number in (0..3).rev() {
        let bytes = (SKIN >> number).pow(2);
        let size = Size { color: vec![number as u8; bytes], slope: vec![7; bytes] };
        parts.push(Part::Skin { skin: 0, sizes: vec![(number, size)] });
    }
    parts
}

#[test]
fn a_file_taken_apart_is_coarse_at_once_and_nothing_is_lost() {
    let parts = a_large_file();
    // Turned around in place of squeezed, so that a piece that was not opened again cannot be read.
    let turned = |bytes: &[u8]| bytes.iter().rev().copied().collect::<Vec<u8>>();
    let (first, second, sum) = apart(&write(&parts), turned).unwrap();
    assert!(first.len() * 10 < second.len(), "{} bytes at once and {} later", first.len(), second.len());
    let mut arriving = Arriving::default();
    let mut found = arriving.more(&first).unwrap();
    assert!(arriving.is_whole());
    let Part::Later(later) = found.remove(1) else { panic!("the list should follow the contents") };
    let has = |part: &Part| match part {
        Part::Skin { sizes, .. } => sizes.iter().all(|(number, _)| *number >= 3),
        Part::Level { level, .. } => *level == 1,
        _ => true,
    };
    assert!(found.iter().all(has) && found.len() == parts.iter().filter(|part| has(part)).count());
    // Each piece alone, and the last one first.
    for piece in later.pieces.iter().rev() {
        let sealed = arriving.piece(&turned(&second[piece.at..][..piece.length])).unwrap();
        assert_eq!(sealed.of, piece.of);
        let part = sealed.open().unwrap();
        if let Part::Skin { sizes, .. } = &part {
            assert_eq!(sizes[0].0, piece.finest);
        }
        found.push(part);
    }
    assert_eq!(found.len(), parts.len());
    assert!(parts.iter().all(|part| found.iter().any(|found| same(found, part))));
    // Its name says what is in it.
    let mut other = parts.clone();
    let Some(Part::Skin { sizes, .. }) = other.last_mut() else { panic!("the finest size comes last") };
    sizes[0].1.color[5] ^= 1;
    assert_eq!(sum, later.name);
    assert_ne!(apart(&write(&other), turned).unwrap().2, sum);
}

#[test]
fn a_piece_that_belongs_to_nothing_is_refused() {
    let parts = a_large_file();
    let (first, second, _) = apart(&write(&parts), <[u8]>::to_vec).unwrap();
    let mut arriving = Arriving::default();
    let Part::Later(later) = arriving.more(&first).unwrap().swap_remove(1) else { panic!("no list") };
    let piece = later.pieces[0];
    let bytes = &second[piece.at..][..piece.length];
    assert!(arriving.piece(bytes).is_ok());
    for bad in [&bytes[..bytes.len() - 1], &second[..piece.length + 1], &second[1..], &[]] {
        let problem = arriving.piece(bad).unwrap_err();
        assert!(problem.contains("Import it again"), "\"{problem}\" does not say what to do");
    }
    // A list of pieces for a skin and a level that the file does not have.
    for of in [Of::Skin(9), Of::Level { shape: 0, level: 9 }, Of::Level { shape: 3, level: 0 }] {
        let list = Part::Later(Later { name: 1, pieces: vec![Piece { of, ..piece }] });
        let problem = Arriving::default().more(&write(&[parts[0].clone(), list])).unwrap_err();
        assert!(problem.contains("Import it again"), "\"{problem}\" does not say what to do");
    }
    assert!(apart(&first, <[u8]>::to_vec).unwrap_err().contains("already"));
    assert!(apart(&second, <[u8]>::to_vec).is_err());
}

#[test]
fn a_shape_cannot_hang_on_what_is_not_there() {
    let (mut parts, _) = a_file(&mut Random::new(8));
    let read = |parts: &[Part]| Arriving::default().more(&write(parts));
    assert!(read(&parts).is_ok());
    let Part::Level { mesh, .. } = &mut parts[3] else { panic!("the shape should be here") };
    // The first bone of the first point, and all of its weight.
    (mesh.points[32], mesh.points[36]) = (2, 255);
    let problem = read(&parts).unwrap_err();
    assert!(problem.contains("hangs on a bone that is not there"), "\"{problem}\"");
    let (mut parts, _) = a_file(&mut Random::new(8));
    let Part::Take { take, .. } = &mut parts[4] else { panic!("the movement should be here") };
    take.turns.pop();
    let problem = read(&parts).unwrap_err();
    assert!(problem.contains("for 1 bones, but the shape has 2"), "\"{problem}\"");
}

#[test]
fn damaged_files_are_explained() {
    let mut random = Random::new(21);
    let (parts, file) = a_file(&mut random);
    // Where the mesh begins, which says how large it is.
    let mesh = write(&parts[..3]).len() as u32 - 5;
    let bones = write(&parts[..2]).len() as u32 - 5;
    let (mut refused, mut harmless) = (0, 0);
    for round in 0..3000 {
        let mut bad = file.clone();
        for _ in 0..1 + round % 4 {
            // Mostly where numbers say what follows.
            let at = match round % 4 {
                0 => random.below(90),
                1 => mesh + random.below(45),
                2 => bones + random.below(60),
                _ => random.below(bad.len() as u32),
            } as usize;
            bad[at] = random.below(256) as u8;
        }
        match Arriving::default().more(&bad) {
            Err(problem) => {
                assert!(problem.len() > 10, "\"{problem}\" explains nothing");
                refused += 1;
            }
            Ok(parts) => {
                // Whatever is let through can go to the graphics card.
                for part in parts {
                    if let Part::Take { take, .. } = &part {
                        let still = |count: usize| count == 1 || count == take.moments;
                        assert!(take.turns.iter().all(|turns| still(turns.len())));
                    }
                    if let Part::Level { mesh, .. } = part {
                        let count = mesh.points.len() / POINT_BYTES;
                        assert!(mesh.order.iter().all(|i| (*i as usize) < count));
                        assert!(mesh.reach < 1e6, "a shape of {} m would hide everything", mesh.reach);
                    }
                }
                harmless += 1;
            }
        }
    }
    println!("{refused} refused, {harmless} harmless");
    assert!(refused > 500 && harmless > 100);
    let problem = Arriving::default().more(b"\x89PNG\r\n\x1a\n and more").unwrap_err();
    assert!(problem.contains("cargo das import"), "\"{problem}\" does not say what to do");
}

#[test]
fn budget_reading_a_file() {
    let (_, file) = a_file(&mut Random::new(8));
    let start = std::time::Instant::now();
    for _ in 0..20 {
        Arriving::default().more(&file).unwrap();
    }
    let took = start.elapsed().as_secs_f64() / 20.0;
    let speed = file.len() as f64 / took / 1e6;
    println!("{speed:.0} MB a second");
    assert!(
        cfg!(debug_assertions) || speed > 100.0,
        "{speed:.0} MB a second is slower than a good connection"
    );
}
