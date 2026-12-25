//! Turns models from other programs into one file that a game can load.
//!
//! cargo das import games/mine/client/assets/rocks.pack a/boulder.gltf small=b/stone.glb
//!
//! `solid=games/NAME/shared/things.solids` also fills each model with at most `boxes=24` boxes for people to bump into.
//!
//! Each model becomes one shape with the name of its file, or with the name before the `=`. `most=20000` says how many
//! triangles the finest level of those after it may have. Small things need fewer. `size=0.01` makes those after it so
//! much larger, for models that were made in centimetres.
//!
//! `pixels=700` says how many pixels for each metre the skins of those after it need. Sizes that are far above that are
//! left out, which makes a file several times smaller. `pixels.arms=1500` is for one model, such as what is close to the eye.
//! Such skins also share one picture among four, because a graphics card has room for few pictures.
//!
//! A file that ends in `.clips` is for recordings, from WAV, FLAC and OGG files:
//!
//! cargo das import games/mine/client/assets/mine.clips source="Ann Example, example.org, CC0" step_1=a.wav wind=b.ogg@3-12
//!
//! `@3-12` takes only those seconds. `rate=24000` halves the size of those after it, which is enough for wind and water.
//!
//! Bones and movements come along. A model that looks along +Z, as glTF wants it, looks along -Z afterwards, as
//! everything does here.

mod bones;
mod clips;
mod gltf;
mod pieces;
mod share;
mod solid;

pub use pieces::pieces;

use das_asset::{
    Contents, Corner, FIRST_SKIN, Outline, POINT_BYTES, Packed, Part, SIZES, SKIN, Simplifier, clump_to,
    holes_and_glow, put_point, skin, tidy, write,
};
use das_math::Vec3;
use std::{
    collections::{BTreeMap, HashMap},
    io::Write as _,
    path::Path,
    time::Instant,
};

/// The most triangles that the finest level keeps, if nobody says `most=`.
const MOST: usize = 60_000;
/// Fewer are not worth another level.
const FEWEST: usize = 40;

/// Does what the words after `cargo das import` say.
pub fn import(words: &[String]) -> Result<(), String> {
    let (out, models) = words.split_first().filter(|(_, models)| !models.is_empty()).ok_or(
        "say where the file goes and which models go into it: cargo das import rocks.pack a/boulder.gltf small=b/stone.glb",
    )?;
    if out.ends_with(".clips") {
        return clips::import(out, models);
    }
    if !out.ends_with(".pack") {
        return Err(format!("{out} should end in .pack, because the server sends only those the right way"));
    }
    let start = Instant::now();
    let (mut contents, mut skins, mut levels) = (Contents::default(), Vec::new(), Vec::new());
    let (mut skeletons, mut takes) = (Vec::new(), Vec::new());
    let (mut most, mut times) = (MOST, 1.0);
    // Pixels for each metre, the models that need others, and how many of the finest sizes each skin goes without.
    let (mut pixels, mut special, mut without) = (f32::INFINITY, BTreeMap::new(), Vec::new());
    // Where the solid shapes go, and what is in there.
    let (mut solids, mut boxes) = (None::<(String, String)>, 24);
    for word in models {
        if let Some(number) = word.strip_prefix("size=") {
            let number = number.parse().ok().filter(|number| (1e-6..=1e6).contains(number));
            times = number.ok_or_else(|| {
                format!("{word} should say how much larger the models after it become, such as size=0.01")
            })?;
            continue;
        }
        if let Some(number) = word.strip_prefix("most=") {
            let number = number.parse().ok().filter(|number| (FEWEST..=1_000_000).contains(number));
            most = number
                .ok_or_else(|| format!("{word} should be a number of triangles, such as most=20000"))?;
            continue;
        }
        if let Some((name, number)) = word.strip_prefix("pixels").and_then(|rest| rest.split_once('=')) {
            let number = number
                .parse()
                .ok()
                .filter(|number| (10.0..=100_000.0).contains(number))
                .ok_or_else(|| {
                    format!("{word} should say how many pixels a metre of surface needs, such as pixels=700")
                })?;
            match name.strip_prefix('.') {
                Some(name) => drop(special.insert(name.to_owned(), number)),
                None => pixels = number,
            }
            continue;
        }
        if let Some(path) = word.strip_prefix("solid=") {
            if !path.ends_with(".solids") {
                return Err(format!(
                    "{word} should end in .solids, such as solid=games/NAME/shared/things.solids"
                ));
            }
            solids = Some((path.to_owned(), String::new()));
            continue;
        }
        if let Some(number) = word.strip_prefix("boxes=") {
            let number = number.parse().ok().filter(|number| (1..=200).contains(number));
            boxes =
                number.ok_or_else(|| format!("{word} should be a number from 1 to 200, such as boxes=24"))?;
            continue;
        }
        let (name, path) = match word.split_once('=') {
            Some((name, path)) => (name.to_owned(), path),
            None => {
                let stem = Path::new(word).file_stem().and_then(|stem| stem.to_str()).unwrap_or("model");
                (stem.to_owned(), word.as_str())
            }
        };
        if contents.shapes.iter().any(|shape| shape.name == name) {
            return Err(format!("two models are called {name}. Give one of them another name: other={path}"));
        }
        let model = gltf::read(Path::new(path), contents.skins.len(), times)?;
        for note in &model.notes {
            println!("note    {name}: {note}");
        }
        let enough = special.get(&name).copied().unwrap_or(pixels);
        for worn in &model.skins {
            let has = density(&model, usize::from(FIRST_SKIN) + contents.skins.len());
            // Each size has half as many.
            let fewer = (1..=3).take_while(|fewer| has / (1 << fewer) as f32 > enough * 0.8).count();
            println!(
                "  skin {}: {:.0} pixels a metre{}",
                worn.name,
                has,
                if fewer > 0 {
                    format!(", {:.0} are kept", has / (1 << fewer) as f32)
                } else {
                    String::new()
                }
            );
            without.extend(std::iter::repeat_n(fewer, 1 + usize::from(worn.has_more())));
            contents.skins.push(format!("{name} {}", worn.name));
            skins.push(skin(&worn.pictures()));
            if worn.has_more() {
                contents.skins.push(format!("{name} {}, holes and glow", worn.name));
                skins.push(holes_and_glow(&worn.pictures()));
            }
        }
        let made = make_levels(&model, most);
        let place =
            |v: fn(Vec3, Vec3) -> Vec3| model.corners.iter().map(|c| c.at).reduce(v).unwrap_or(Vec3::ZERO);
        let (low, high) = (place(Vec3::min), place(Vec3::max));
        let size = high - low;
        println!("{name}: {:.2} by {:.2} by {:.2} m", size.x, size.y, size.z);
        if size.x.max(size.y).max(size.z) > 100.0 && !model.takes.is_empty() {
            println!("note    {name} is very large. If it was made in centimetres, put size=0.01 before it");
        }
        for (error, mesh) in &made {
            println!("  {:>6} triangles, {:>6.2} mm off", mesh.order.len() / 3, error * 1000.0);
        }
        if let Some((_, text)) = &mut solids {
            let found = solid::boxes(&model.corners, &model.order, boxes)
                .ok_or_else(|| format!("{name} has no size, so nothing can bump into it"))?;
            println!(
                "  solid: {} boxes fill {:.0} %. The surface is within {:.0} mm of them, and {:.0} mm at the worst point",
                found.all.len(),
                found.part * 100.0,
                found.off[0] * 1000.0,
                found.off[1] * 1000.0
            );
            solid::write(text, &name, &found);
        }
        let shape = contents.shapes.len();
        if !model.bones.is_empty() {
            println!("  {} bones, {} movements", model.bones.len(), model.takes.len());
            skeletons.push(Part::Bones { shape, bones: model.bones });
        }
        for take in model.takes {
            let pace = if take.pace > 0.0 { format!(", walks {:.1} m/s", take.pace) } else { String::new() };
            println!("  {:<20} {:>6.2} s{pace}", take.name, take.seconds());
            takes.push(Part::Take { shape, take });
        }
        contents.shapes.push(Outline {
            name,
            low,
            high,
            errors: made.iter().map(|(error, _)| *error).collect(),
        });
        levels.push(made.into_iter().map(|(_, mesh)| mesh).collect::<Vec<_>>());
    }
    let known = &mut share::Skins { contents: &mut contents, all: &mut skins, without: &mut without };
    let saved = share::share(known, &mut levels);
    if saved > 0 {
        println!("{} skins, after {saved} found room beside others", contents.skins.len());
    }
    let mut parts = in_order(contents, &skins, &without, levels);
    // Bones before anything that hangs on them. Movements after the first look at everything.
    parts.splice(1..1, skeletons);
    let first = parts.iter().position(|part| matches!(part, Part::Skin { sizes, .. } if sizes.len() == 1));
    let first = first.unwrap_or(parts.len());
    parts.splice(first..first, takes);
    let file = write(&parts);
    let mut packer = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::best());
    let packed = packer.write_all(&file).and_then(|()| packer.finish()).map_err(|error| error.to_string())?;
    if let Some(folder) = Path::new(out).parent() {
        std::fs::create_dir_all(folder).map_err(|error| format!("{}: {error}", folder.display()))?;
    }
    std::fs::write(out, &packed).map_err(|error| format!("{out}: {error}"))?;
    if let Some((path, text)) = solids {
        std::fs::write(&path, text).map_err(|error| format!("{path}: {error}"))?;
        println!("ok {path}");
    }
    println!("ok {out}  {:.1} MB, in {:.1} s", packed.len() as f32 / 1e6, start.elapsed().as_secs_f32());
    Ok(())
}

/// From the finest to the coarsest, with how far each is off.
fn make_levels(model: &gltf::Model, most: usize) -> Vec<(f32, Packed)> {
    let (corners, order) = (&model.corners[..], &model.order[..]);
    let far = |a: Vec3, b: Vec3| (a - b).length();
    let middle = corners.first().map_or(Vec3::ZERO, |corner| corner.at);
    let size = corners.iter().map(|corner| far(corner.at, middle)).fold(0.0, f32::max);
    let mut simplifier = Simplifier::new(corners, order);
    let mut made: Vec<(f32, Packed)> = Vec::new();
    let mut count = most;
    let mut kept = Vec::new();
    loop {
        let left = simplifier.reduce(count, size * 0.05);
        let triangles = left.len() / 3;
        let before = made.last().map_or(usize::MAX, |(_, mesh)| mesh.order.len() / 3);
        // A level that is hardly smaller only takes time to load.
        if triangles == 0 || triangles as f32 > before as f32 * 0.8 {
            break;
        }
        made.push((simplifier.error, pack(corners, &left, &model.thin)));
        if triangles <= FEWEST {
            return made;
        }
        kept = left;
        count = triangles * 2 / 5;
    }
    // What is left are seams and loose pieces that may not go one by one. From far away they may.
    let off = made.last().map_or(0.0, |(error, _)| *error);
    while let Some((before, last)) = made.last().map(|(error, mesh)| (*error, mesh.order.len() / 3)) {
        let count = (last * 2 / 5).max(FEWEST);
        let most = size * 0.05;
        let Some(new) = clump_to(corners, &kept, count, most - off).filter(|_| last > FEWEST) else { break };
        // Something thin has a back of its own there, so ask for what is really drawn.
        let mesh = pack(&new.corners, &new.order, &model.thin);
        if mesh.order.len() / 3 * 5 > last * 4 {
            break;
        }
        made.push(((off + new.error).max(before), mesh));
    }
    made
}

/// `thin` are the materials that need a back as well, such as leaves.
fn pack(corners: &[Corner], order: &[u32], thin: &[u8]) -> Packed {
    let (order, kept) = tidy(order, corners.len());
    let mut mesh = Packed { order, ..Packed::default() };
    mesh.points.reserve(kept.len() * POINT_BYTES);
    for corner in kept.iter().map(|i| &corners[*i as usize]) {
        put_point(&mut mesh.points, corner.at, corner.facing, corner.uv, &corner.paint);
        mesh.reach = mesh.reach.max(corner.at.length());
    }
    let front = mesh.order.clone();
    let mut backs = std::collections::BTreeMap::new();
    for triangle in front.as_chunks::<3>().0 {
        let own = |i: u32| &corners[kept[i as usize] as usize];
        if !thin.contains(&own(triangle[0]).paint.stuff[3]) {
            continue;
        }
        for i in [triangle[0], triangle[2], triangle[1]] {
            let next = (kept.len() + backs.len()) as u32;
            let back = *backs.entry(i).or_insert_with(|| {
                let corner = own(i);
                put_point(&mut mesh.points, corner.at, -corner.facing, corner.uv, &corner.paint);
                next
            });
            mesh.order.push(back);
        }
    }
    mesh
}

/// How many pixels of a skin lie on a metre of the surface that wears it.
fn density(model: &gltf::Model, material: usize) -> f32 {
    let (mut surface, mut picture) = (0.0, 0.0);
    for triangle in model.order.as_chunks::<3>().0 {
        let [a, b, c] = triangle.map(|i| &model.corners[i as usize]);
        if usize::from(a.paint.stuff[3]) == material {
            surface += (b.at - a.at).cross(c.at - a.at).length();
            let side = |p: &Corner| [p.uv[0] - a.uv[0], p.uv[1] - a.uv[1]];
            let (b, c) = (side(b), side(c));
            picture += (b[0] * c[1] - b[1] * c[0]).abs();
        }
    }
    if surface > 0.0 { SKIN as f32 * (picture / surface).sqrt() } else { 0.0 }
}

/// First what makes everything visible at all, and then finer and finer.
fn in_order(
    contents: Contents,
    skins: &[Vec<das_asset::Size>],
    without: &[usize],
    mut levels: Vec<Vec<Packed>>,
) -> Vec<Part> {
    let sizes = |numbers: std::ops::Range<usize>| {
        let one = move |(skin, all): (usize, &Vec<das_asset::Size>)| Part::Skin {
            skin,
            sizes: numbers
                .clone()
                .rev()
                .filter(|number| *number >= without[skin])
                .map(|number| (number, all[number].clone()))
                .collect(),
        };
        let some = |part: &Part| !matches!(part, Part::Skin { sizes, .. } if sizes.is_empty());
        skins.iter().enumerate().map(one).filter(some).collect::<Vec<_>>()
    };
    let coarser = |levels: &mut Vec<Vec<Packed>>| {
        let take = |(shape, left): (usize, &mut Vec<Packed>)| {
            left.pop().map(|mesh| Part::Level { shape, level: left.len(), mesh })
        };
        levels.iter_mut().enumerate().filter_map(take).collect::<Vec<_>>()
    };
    let mut parts = vec![Part::Contents(contents)];
    parts.extend(sizes(4..SIZES));
    let mut next = 4;
    while levels.iter().any(|left| !left.is_empty()) || next > 0 {
        parts.extend(coarser(&mut levels));
        if next > 0 {
            next -= 1;
            parts.extend(sizes(next..next + 1));
        }
    }
    parts
}

/// Corners that are the same in everything become one. Many programs save how a point faces with a little noise, so
/// facings only have to be nearly the same.
pub fn join(all: impl Iterator<Item = Corner>) -> (Vec<Corner>, Vec<u32>) {
    /// The cosine of 8 degrees.
    const NEARLY: f32 = 0.99;
    let mut known: HashMap<([u32; 5], das_asset::Paint), Vec<u32>> = HashMap::new();
    let mut corners: Vec<Corner> = Vec::new();
    let order = all
        .map(|corner| {
            let [x, y, z] = corner.at.to_array();
            let key = ([x, y, z, corner.uv[0], corner.uv[1]].map(|v| (v + 0.0).to_bits()), corner.paint);
            let list = known.entry(key).or_default();
            let same = |i: &&u32| corners[**i as usize].facing.dot(corner.facing) > NEARLY;
            if let Some(i) = list.iter().find(same) {
                return *i;
            }
            corners.push(corner);
            list.push(corners.len() as u32 - 1);
            corners.len() as u32 - 1
        })
        .collect();
    (corners, order)
}
