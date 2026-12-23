//! Repair large gradients in the byte weights left by the distant-level clumper.
//! Repair only the requested levels. The stray also needs contact-plane and fall pace corrections.
use das_asset::{Arriving, POINT_BYTES, Packed, Part, Take};
use das_math::Vec3;
use das_motion::{Pose, Rig};
use std::{
    collections::BTreeMap,
    fs,
    io::{Read, Write},
};

type Weights = [u8; 8];

fn towards(a: Weights, b: Weights, stray: bool) -> Weights {
    let mut scores = BTreeMap::new();
    for (bones, scale) in [(a, 3), (b, 1)] {
        for i in 0..4 {
            if bones[i + 4] > 0 {
                *scores.entry(bones[i]).or_insert(0_u32) += scale * bones[i + 4] as u32;
            }
        }
    }
    let mut top = scores.into_iter().collect::<Vec<_>>();
    // Use the same four bones at both ends of the updated edge. Otherwise
    // tiny fourth influences may alternate between two different joints.
    if stray && top.len() > 4 {
        top.sort_by_key(|(id, _)| {
            let total = [a, b]
                .iter()
                .map(|w| (0..4).filter(|&j| w[j] == *id).map(|j| w[j + 4] as u32).sum::<u32>())
                .sum::<u32>();
            std::cmp::Reverse(total)
        });
        top.truncate(4);
    }
    top.sort_by_key(|&(_, w)| std::cmp::Reverse(w));
    top.truncate(4);
    let total = top.iter().map(|(_, w)| *w).sum::<u32>();
    let mut out = [0; 8];
    let mut left = 255;
    for (i, &(id, w)) in top.iter().enumerate() {
        out[i] = id;
        out[i + 4] = ((w * 255 + total / 2) / total) as u8;
        left -= out[i + 4] as i32;
    }
    out[4] = (out[4] as i32 + left) as u8;
    out
}

fn repair(mesh: &mut Packed, rig: &Rig, takes: &[Take], stray: bool) -> Result<usize, String> {
    // All copies across a UV seam get exactly the same correction.
    let mut groups = BTreeMap::new();
    let mut weights = vec![];
    let mut at = vec![];
    let mut ids = vec![];
    for v in mesh.points.chunks_exact(POINT_BYTES) {
        let read = |i| u32::from_le_bytes(v[i..i + 4].try_into().unwrap());
        let key = [read(0), read(4), read(8)];
        let w: Weights = v[32..40].try_into().unwrap();
        ids.push(*groups.entry((key, w)).or_insert_with(|| {
            at.push(Vec3::new(f32::from_bits(key[0]), f32::from_bits(key[1]), f32::from_bits(key[2])));
            weights.push(w);
            at.len() - 1
        }));
    }
    let mut edges = vec![];
    for tri in mesh.order.chunks_exact(3) {
        for k in 0..3 {
            let (a, b) = (ids[tri[k] as usize], ids[tri[(k + 1) % 3] as usize]);
            if a != b {
                edges.push((a.min(b), a.max(b)))
            }
        }
    }
    edges.sort_unstable();
    edges.dedup();
    let mut moved = at.clone();
    let mut change = vec![true; at.len()];
    for pass in 0..(if stray { 520 } else { 64 }) {
        let mut used = vec![false; at.len()];
        let test: Vec<_> = edges
            .iter()
            .filter_map(|&(a, b)| {
                if (!change[a] && !change[b]) || weights[a] == weights[b] {
                    return None;
                }
                used[a] = true;
                used[b] = true;
                Some((
                    a,
                    b,
                    at[a].distance(at[b])
                        * (if !stray {
                            1.985
                        } else if pass < 99 {
                            1.93
                        } else if pass < 280 {
                            1.961
                        } else {
                            1.992
                        }),
                ))
            })
            .collect();
        let active = (0..at.len()).filter(|&i| used[i]).collect::<Vec<_>>();
        let mut bad = vec![false; test.len()];
        for take in takes {
            for tick in 0..=(take.moments - 1) * 2 {
                let pose = Pose::of_take(rig, take, tick as f32 / 60.);
                for &i in &active {
                    let w = weights[i];
                    moved[i] = (0..4).filter(|&j| w[j + 4] != 0).fold(Vec3::ZERO, |v, j| {
                        v + pose.point(rig, w[j] as usize, at[i]) * (w[j + 4] as f32 / 255.)
                    })
                }
                for (i, &(a, b, limit)) in test.iter().enumerate() {
                    bad[i] |= moved[a].distance(moved[b]) > limit;
                }
            }
        }
        change.fill(false);
        for (flag, (a, b, _)) in bad.into_iter().zip(test) {
            if !flag {
                continue;
            }
            let (u, v) = (weights[a], weights[b]);
            weights[a] = towards(u, v, stray);
            weights[b] = towards(v, u, stray);
            if stray && weights[a] == u && weights[b] == v {
                // Resolve a one-byte tie with identical influences at the seam.
                weights[b] = u;
            }
            change[a] = true;
            change[b] = true;
        }
        if stray && pass > 26 && pass % 14 == 0 && change.contains(&true) {
            // Byte rounding can trap a pair in an oscillation. Redistribute
            // that gradient over its neighbouring ring, staying on the mesh.
            for _ in 0..2 {
                let affected = change.clone();
                for &(a, b) in &edges {
                    if !affected[a] && !affected[b] {
                        continue;
                    }
                    let (u, v) = (weights[a], weights[b]);
                    if u != v {
                        weights[a] = towards(u, v, stray);
                        weights[b] = towards(v, u, stray);
                        change[a] = true;
                        change[b] = true;
                    }
                }
            }
        }
        if !change.contains(&true) {
            let mut count = 0;
            for (v, i) in mesh.points.chunks_exact_mut(POINT_BYTES).zip(ids) {
                if v[32..40] != weights[i] {
                    v[32..40].copy_from_slice(&weights[i]);
                    count += 1;
                }
            }
            println!("{pass} passes, {count} vertices adjusted");
            return Ok(count);
        }
    }
    Err("Weights did not settle. Check the source skin around the failing edge.".into())
}

fn main() -> Result<(), String> {
    for arg in std::env::args().skip(1) {
        let (name, numbers) = arg.split_once(':').ok_or("Supply model:level,level")?;
        let levels = numbers
            .split(',')
            .map(|n| n.parse::<usize>())
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())?;
        if levels.contains(&0) && name != "nipper-2" {
            return Err("Rework the sculpt for level zero.".into());
        }
        let path = format!("target/glut/{name}.pack");
        let mut raw = vec![];
        flate2::read::GzDecoder::new(fs::File::open(&path).map_err(|e| e.to_string())?)
            .read_to_end(&mut raw)
            .map_err(|e| e.to_string())?;
        let mut parts = Arriving::default().more(&raw)?;
        drop(raw);
        let mut bones = vec![];
        let mut takes = vec![];
        for part in &parts {
            match part {
                Part::Bones { shape: 0, bones: b } => bones = b.clone(),
                Part::Take { shape: 0, take } => takes.push(take.clone()),
                _ => {}
            }
        }
        assert!(!bones.is_empty() && !takes.is_empty());
        let rig = Rig::of(&bones);
        let mut total = 0;
        if name == "nipper-2" {
            // Feet slide apart in a collapse. The inferred travel is spurious.
            for p in &mut parts {
                if let Part::Take { take, .. } = p {
                    if take.name == "fall" && take.pace != 0. {
                        take.pace = 0.;
                        total += 1;
                    }
                }
            }
        }
        for &wanted in &levels {
            let mesh = parts
                .iter_mut()
                .find_map(|p| match p {
                    Part::Level { level, shape: 0, mesh } if *level == wanted => Some(mesh),
                    _ => None,
                })
                .ok_or("Missing level. Check stretch.log.")?;
            if name == "nipper-2" {
                // Re-establish the toe plane lost when small claws collapse.
                // Leave the ankles alone and apply the same taper across seams.
                for (id, _) in bones
                    .iter()
                    .enumerate()
                    .filter(|(_, b)| b.name.starts_with("pad.") || b.name.starts_with("palm."))
                {
                    let floor = mesh
                        .points
                        .chunks_exact(POINT_BYTES)
                        .filter(|p| p[32] as usize == id && p[36] == 255)
                        .map(|p| f32::from_le_bytes(p[4..8].try_into().unwrap()))
                        .reduce(f32::min)
                        .ok_or("Missing claws")?;
                    if floor.abs() > 1e-6 {
                        for p in mesh
                            .points
                            .chunks_exact_mut(POINT_BYTES)
                            .filter(|p| p[32] as usize == id && p[36] == 255)
                        {
                            let y = f32::from_le_bytes(p[4..8].try_into().unwrap());
                            let shifted = y - floor * (1. - (y - floor) / 0.091).clamp(0., 1.);
                            p[4..8].copy_from_slice(&shifted.to_le_bytes());
                        }
                        total += 1;
                    }
                }
                let pelvis = bones.iter().position(|b| b.name == "pelvis").unwrap();
                let thigh =
                    ["femur.l", "femur.r"].map(|key| bones.iter().position(|b| b.name == key).unwrap());
                for v in mesh.points.chunks_exact_mut(POINT_BYTES) {
                    let f = |i| f32::from_le_bytes(v[i..i + 4].try_into().unwrap());
                    let (x, y, z) = (f(0), f(4), f(8));
                    // Only the continuous anatomy has mixed leg weights.
                    if y < 0.21 || z < 0. || v[36] == 255 {
                        continue;
                    }
                    let mut ww = [0_u16; 256];
                    let mut altered = false;
                    for i in 0..4 {
                        let b = v[32 + i] as usize;
                        let w = v[36 + i] as u16;
                        let key = &bones[b].name;
                        if key.starts_with("tibia.") || key.starts_with("femur.") || key.starts_with("heel.")
                        {
                            // Unload the fused rump above the diagonal of
                            // the knee. The proximal leg rides the femur.
                            let knee = if key.starts_with("femur.") {
                                0.
                            } else {
                                1. - ((y - 0.21) / 0.108).clamp(0., 1.)
                            };
                            let center = ((0.172 - x.abs()) / 0.117).max((z - 0.318) / 0.172).clamp(0., 1.)
                                * ((y - 0.21) / 0.091).clamp(0., 1.);
                            let fixed = (w as f32 * center).round() as u16;
                            let lower = ((w - fixed) as f32 * knee).round() as u16;
                            ww[pelvis] += fixed;
                            ww[thigh[usize::from(x > 0.)]] += w - fixed - lower;
                            ww[b] += lower;
                            altered |= w != lower;
                        } else {
                            ww[b] += w;
                        }
                    }
                    if !altered {
                        continue;
                    }
                    let mut list = (0..bones.len()).filter(|&i| ww[i] > 0).collect::<Vec<_>>();
                    list.sort_by_key(|&i| std::cmp::Reverse(ww[i]));
                    let mut key = [0u8; 8];
                    let mut left = 255;
                    for (i, j) in list.into_iter().take(4).enumerate() {
                        key[i] = j as u8;
                        key[4 + i] = ww[j] as u8;
                        left -= key[4 + i];
                    }
                    key[4] += left;
                    if key != v[32..40] {
                        v[32..40].copy_from_slice(&key);
                        total += 1;
                    }
                }
            }
            if name == "needler-2" {
                // Clumping moves the position independently of its two pedal
                // influences. Recover the same travelling wave as the sculpt.
                let first = bones.iter().position(|b| b.name == "pad0").ok_or("Missing pedal bones")?;
                let last = bones.iter().position(|b| b.name == "pad24").ok_or("Missing pad24")?;
                let dz = bones[first + 1].at.z - bones[first].at.z;
                let mut rebound = 0;
                for p in mesh.points.chunks_exact_mut(POINT_BYTES) {
                    if !(first..=last).contains(&(p[32] as usize)) {
                        continue;
                    }
                    let z = f32::from_le_bytes(p[8..12].try_into().unwrap());
                    let u = ((z - bones[first].at.z) / dz).clamp(0., (last - first) as f32);
                    let k = (u as usize).min(last - first - 1);
                    let w = ((u - k as f32) * 255.).round() as u8;
                    let key = [(first + k) as u8, (first + k + 1) as u8, 0, 0, 255 - w, w, 0, 0];
                    if p[32..40] != key {
                        p[32..40].copy_from_slice(&key);
                        rebound += 1;
                    }
                }
                println!("{name} L{wanted} {rebound} pedal weights rebound");
                total += rebound;
            }
            print!("{name} L{wanted} ");
            total += repair(mesh, &rig, &takes, name == "nipper-2")?;
        }
        if total > 0 {
            let tmp = format!("{path}.pending");
            let mut file = flate2::write::GzEncoder::new(
                fs::File::create(&tmp).map_err(|e| e.to_string())?,
                flate2::Compression::best(),
            );
            file.write_all(&das_asset::write(&parts)).map_err(|e| e.to_string())?;
            file.finish().map_err(|e| e.to_string())?;
            fs::rename(&tmp, &path).map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}
