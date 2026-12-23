//! Inspect the actual mesh, byte weights and pose interpolation shipped to the GPU.
use das_asset::{Arriving, FIRST_SKIN, POINT_BYTES, Packed, Part};
use das_math::Vec3;
use das_motion::{Pose, Rig};
use std::{fs::File, io::Read};
#[derive(Debug)]
struct Point {
    at: Vec3,
    joints: Vec<(usize, u8)>,
    skin: u8,
}

fn check(name: &str) -> Result<bool, String> {
    let (pack, selected) = if name == "nest-hull" { ("nest", 1) } else { (name, 0) };
    let mut bytes = Vec::new();
    flate2::read::GzDecoder::new(File::open(format!("target/glut/{pack}.pack")).map_err(|e| e.to_string())?)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    let mut rig_bones = Vec::new();
    let mut clips = Vec::new();
    let mut meshes = Vec::new();
    let mut skins = Vec::new();
    for part in Arriving::default().more(&bytes)? {
        match part {
            Part::Level { shape, level, mesh } if shape == selected => meshes.push((level, mesh)),
            Part::Bones { shape, bones } if shape == selected => rig_bones = bones,
            Part::Take { shape, take } if shape == selected => clips.push(take),
            Part::Contents(c) => skins = c.skins,
            _ => {}
        }
    }
    assert!(!clips.is_empty() && meshes.iter().any(|(n, _)| *n == 0));
    let rig = Rig::of(&rig_bones);
    let mut ok = true;
    for (level, Packed { points, order, .. }) in meshes {
        let pts: Vec<_> = points
            .chunks_exact(POINT_BYTES)
            .map(|p| {
                let f = |i: usize| f32::from_le_bytes(p[i..i + 4].try_into().unwrap());
                let joints: Vec<_> =
                    (0..4).filter(|&i| p[36 + i] != 0).map(|i| (p[32 + i] as usize, p[36 + i])).collect();
                assert_eq!(joints.iter().map(|a| a.1 as u32).sum::<u32>(), 255);
                Point { at: Vec3::new(f(0), f(4), f(8)), joints, skin: p[31] }
            })
            .collect();
        let mut active = Vec::new();
        let mut all = Vec::new();
        for f in order.chunks_exact(3) {
            for k in 0..3 {
                let (a, b) = (f[k] as usize, f[(k + 1) % 3] as usize);
                all.push((a.min(b), a.max(b)));
            }
        }
        all.sort_unstable();
        all.dedup();
        let mut movable = vec![false; pts.len()];
        for &(a, b) in &all {
            // A convex combination of the same rotations cannot lengthen an edge.
            if pts[a].joints == pts[b].joints {
                continue;
            }
            let len = pts[a].at.distance(pts[b].at);
            assert!(len > 0., "Coincident ends have different weights");
            active.push((a, b, len));
            movable[a] = true;
            movable[b] = true;
        }
        let used: Vec<_> = (0..pts.len()).filter(|&i| movable[i]).collect();
        let mut moved = vec![Vec3::ZERO; pts.len()];
        let describe = |i: usize| {
            let p = &pts[i];
            let material = skins.get(p.skin.wrapping_sub(FIRST_SKIN) as usize);
            format!(
                "{} ({:.5},{:.5},{:.5}) {:?} {:?}",
                i,
                p.at.x,
                p.at.y,
                p.at.z,
                material,
                p.joints.iter().map(|&(j, w)| (&rig_bones[j].name, w)).collect::<Vec<_>>()
            )
        };
        println!(
            "{name} L{level} {} triangles, {} edges, {} with unequal weights",
            order.len() / 3,
            all.len(),
            active.len()
        );
        for clip in &clips {
            if name == "nipper-2" && level == 0 {
                let mut low = (f32::MAX, 0, 0);
                let mut lowest_pick = (f32::MAX, 0);
                let mut lowest_blade = (f32::MAX, 0);
                let pick = rig_bones.iter().position(|b| b.name == "hook.r").unwrap();
                let blade = rig_bones.iter().position(|b| b.name == "knife.l").unwrap();
                for frame in 0..clip.moments {
                    let pose = Pose::of_take(&rig, clip, frame as f32 / 30.);
                    for (i, p) in pts.iter().enumerate() {
                        let y = p
                            .joints
                            .iter()
                            .map(|&(j, w)| pose.point(&rig, j, p.at).y * (w as f32 / 255.))
                            .sum::<f32>();
                        if y < low.0 {
                            low = (y, frame, i);
                        }
                        if p.joints[0].0 == pick && y < lowest_pick.0 {
                            lowest_pick = (y, frame);
                        }
                        if p.joints[0].0 == blade && y < lowest_blade.0 {
                            lowest_blade = (y, frame);
                        }
                    }
                }
                println!(
                    "  {} lowest {:.2} mm at {}, {}. Blade {:.3} m on {}, pick {:.3} m on {}",
                    clip.name,
                    low.0 * 1000.,
                    low.1,
                    describe(low.2),
                    lowest_blade.0,
                    lowest_blade.1,
                    lowest_pick.0,
                    lowest_pick.1
                );
            }
            if name == "nipper-2" && matches!(clip.name.as_str(), "run" | "walk" | "idle" | "attack") {
                let planted = matches!(clip.name.as_str(), "idle" | "attack");
                assert_eq!(planted, clip.pace == 0.);
                let run = clip.name == "run";
                let last = clip.moments - 1;
                let hold = if run { 1 } else { 16 };
                let mut feet = 0;
                for (j, bone) in rig_bones
                    .iter()
                    .enumerate()
                    .filter(|(_, b)| b.name.starts_with("palm.") || b.name.starts_with("pad."))
                {
                    let front = bone.name.starts_with("palm.");
                    let left = bone.name.ends_with(".l");
                    let offset = if run {
                        if front { 0 } else { 5 }
                    } else if front {
                        0
                    } else {
                        8
                    };
                    let shift = if left { if run { 1 } else { 15 } } else { 0 };
                    let foot =
                        pts.iter().filter(|v| v.joints == [(j, 255)]).map(|p| p.at).collect::<Vec<_>>();
                    if foot.is_empty() {
                        println!("  L{level} {} no separate toes", bone.name);
                        continue;
                    }
                    let low = foot.iter().copied().min_by(|p, q| p.y.total_cmp(&q.y)).unwrap();
                    let furthest = foot.iter().copied().min_by(|p, q| p.z.total_cmp(&q.z)).unwrap();
                    let mut mark = None;
                    let mut worst = 0_f32;
                    let mut samples = 0;
                    let mut y = f32::MAX;
                    for tick in 0..=4 * last {
                        let time = tick as f32 / 120.;
                        let pose = Pose::of_take(&rig, clip, time);
                        let sites =
                            [low, furthest].map(|v| pose.point(&rig, j, v) - Vec3::Z * (time * clip.pace));
                        y = y.min(sites[0].y);
                        let phase = tick as f32 / (4 * last) as f32;
                        let scratching =
                            clip.name == "idle" && bone.name == "pad.r" && (0.14..0.854).contains(&phase);
                        if (planted && !scratching)
                            || (!planted && (tick + 4 * (offset + shift)) % (last * 4) <= hold * 4)
                        {
                            let start = mark.get_or_insert(sites);
                            for k in 0..2 {
                                worst = worst.max(sites[k].distance(start[k])).max(sites[0].y.abs());
                            }
                            samples += 1;
                        } else {
                            mark = None;
                        }
                    }
                    println!(
                        "  L{level} {} {} slip {:.5} mm, floor {:.4} mm, {samples} contacts",
                        clip.name,
                        bone.name,
                        worst * 1000.,
                        y * 1000.
                    );
                    if worst > 0.002 || y.abs() > 0.002 || samples < 4 {
                        return Err("Drifting paw. Check root translation and stance".into());
                    }
                    feet += 1;
                }
                assert_eq!(feet, 4);
            }
            if name == "pantomime" {
                let mut shoes = 0;
                let run = clip.name == "run";
                let frames = clip.moments - 1;
                let stance = if run { 9 } else { 23 };
                for (j, bone) in rig_bones.iter().enumerate().filter(|(_, b)| b.name.starts_with("shoe")) {
                    let sole =
                        pts.iter().filter(|p| p.joints == [(j, 255)]).map(|p| p.at).collect::<Vec<_>>();
                    let low = sole.iter().map(|a| a.y).reduce(f32::min).ok_or("Trainer missing")?;
                    let contact = sole.iter().copied().filter(|p| p.y < low + 0.015).collect::<Vec<_>>();
                    let toe = contact.iter().min_by(|p, q| p.z.total_cmp(&q.z)).unwrap();
                    let heel = contact.iter().max_by(|p, q| p.z.total_cmp(&q.z)).unwrap();
                    let delay = if bone.name.starts_with("shoe0") {
                        0
                    } else if run {
                        8
                    } else {
                        14
                    };
                    let phase = delay + if bone.name.contains('-') { frames / 2 } else { 0 };
                    let mut reference = None;
                    let mut worst = 0_f32;
                    let mut floor = f32::MAX;
                    for tick in 0..=4 * frames {
                        let t = tick as f32 / 120.;
                        let pose = Pose::of_take(&rig, clip, t);
                        let sites = [*toe, *heel].map(|v| pose.point(&rig, j, v) - Vec3::Z * t * clip.pace);
                        floor = floor.min(sites[0].y).min(sites[1].y);
                        if clip.pace > 0. && (tick + 4 * (2 * frames - phase)) % (frames * 4) > stance * 4 {
                            reference = None;
                        } else {
                            let start = reference.get_or_insert(sites);
                            for i in 0..2 {
                                worst = worst.max(start[i].distance(sites[i]));
                            }
                        }
                    }
                    println!(
                        "  L{level} {} {} slip {:.5} mm, low {:.4} mm, rest {:.4} mm",
                        clip.name,
                        bone.name,
                        worst * 1000.,
                        floor * 1000.,
                        low * 1000.
                    );
                    if worst > 0.002 || floor < -0.002 || (level == 0 && low.abs() > 0.002) {
                        return Err("Trainer missed its mark. Check the sole plane, pace and phase.".into());
                    }
                    shoes += 1;
                }
                assert_eq!(shoes, 4);
            }
            if name == "popper"
                && level == 0
                && matches!(clip.name.as_str(), "roll" | "curl" | "uncurl" | "fall" | "walk" | "idle")
            {
                let mut low = f32::MAX;
                let mut high = f32::MIN;
                let mut last = 0.;
                let mut mark = 0;
                // Check the packed support point at 120 Hz, including interpolated rotations.
                for tick in 0..=(clip.moments - 1) * 4 {
                    let pose = Pose::of_take(&rig, clip, tick as f32 / 120.);
                    let (at, y) = pts
                        .iter()
                        .enumerate()
                        .map(|(i, p)| {
                            assert_eq!(p.joints.len(), 1);
                            (i, pose.point(&rig, p.joints[0].0, p.at).y)
                        })
                        .min_by(|a, b| a.1.total_cmp(&b.1))
                        .unwrap();
                    if y < low {
                        low = y;
                        mark = at;
                    }
                    high = high.max(y);
                    last = y;
                }
                println!(
                    "  {} floor min {:.3} max {:.3} end {:.3} mm lowest {}",
                    clip.name,
                    1000. * low,
                    1000. * high,
                    1000. * last,
                    describe(mark)
                );
            }
            if name == "needler-2" && level == 0 && clip.name == "shoot" {
                let mut hooks = 0;
                for (j, b) in rig_bones.iter().enumerate().filter(|(_, b)| b.name.starts_with("grip")) {
                    let tip = pts
                        .iter()
                        .filter(|p| p.joints == [(j, 255)])
                        .map(|p| p.at)
                        .min_by(|a, b| a.y.total_cmp(&b.y))
                        .ok_or("Missing anchor hook")?;
                    let mut mark = None;
                    let mut error = 0_f32;
                    // First launch through the last spine clearing the lip.
                    for frame in 15 * 4..=42 * 4 {
                        let v = Pose::of_take(&rig, clip, frame as f32 / 120.).point(&rig, j, tip);
                        error = error.max(v.distance(*mark.get_or_insert(v))).max(v.y.abs());
                    }
                    println!("  {} anchor error {:.5} mm", b.name, error * 1000.);
                    if error > 0.002 {
                        return Err("Hook moved during the volley. Check the brace interval.".into());
                    }
                    hooks += 1;
                }
                assert_eq!(hooks, 4);
            }
            if name == "needler-2" && clip.pace > 0.0 {
                let sole: Vec<_> = pts.iter().filter(|p| p.at.y.abs() < 0.000001).collect();
                let mut planted = vec![None; sole.len()];
                let mut slip = 0.0_f32;
                let mut count = usize::MAX;
                let mut held = 0;
                for tick in 0..=(clip.moments - 1) * 4 {
                    let t = tick as f32 / 120.;
                    let pose = Pose::of_take(&rig, clip, t);
                    let mut touching = 0;
                    for (i, p) in sole.iter().enumerate() {
                        let v =
                            p.joints.iter().fold(Vec3::ZERO, |v, &(j, w)| {
                                v + pose.point(&rig, j, p.at) * (w as f32 / 255.)
                            }) - Vec3::Z * (t * clip.pace);
                        if v.y.abs() < 0.000001 {
                            touching += 1;
                            if planted[i].is_some() {
                                held += 1;
                            }
                            slip = slip.max(v.distance(*planted[i].get_or_insert(v)));
                        } else {
                            planted[i] = None;
                        }
                    }
                    count = count.min(touching);
                }
                println!(
                    "  L{level} {} min {count}/{} contacts, {held} held, {:.5} mm drift",
                    clip.name,
                    sole.len(),
                    slip * 1000.
                );
                if count == 0 || held == 0 || slip > 0.002 {
                    return Err("Pedal wave lost purchase. Check ground contacts and travel.".into());
                }
            }
            let mut worst = (1_f32, 0, 0, 0, 0.);
            let mut bad = vec![false; active.len()];
            for tick in 0..=(clip.moments - 1) * 2 {
                let pose = Pose::of_take(&rig, clip, tick as f32 / 60.);
                for &i in &used {
                    let p = &pts[i];
                    moved[i] = p
                        .joints
                        .iter()
                        .fold(Vec3::ZERO, |v, &(j, w)| v + pose.point(&rig, j, p.at) * (w as f32 / 255.));
                }
                for (ix, &(a, b, len)) in active.iter().enumerate() {
                    let ratio = moved[a].distance(moved[b]) / len;
                    assert!(ratio.is_finite());
                    if ratio > 2. {
                        bad[ix] = true;
                        ok = false;
                    }
                    if ratio > worst.0 {
                        worst = (ratio, tick, a, b, len);
                    }
                }
            }
            let (scale, tick, a, b, len) = worst;
            println!(
                "{} L{level} {} {:.5}x {:.3} to {:.3} mm @ {tick}/60, {} over",
                name,
                clip.name,
                scale,
                len * 1000.,
                scale * len * 1000.,
                bad.iter().filter(|v| **v).count()
            );
            if scale > 1. {
                println!("  {} -> {}", describe(a), describe(b));
            }
        }
    }
    Ok(ok)
}
fn main() -> Result<(), String> {
    let mut ok = true;
    for m in std::env::args().skip(1) {
        ok &= check(&m)?;
        if m == "nest" {
            ok &= check("nest-hull")?;
        }
    }
    if !ok {
        return Err("Stretch above 2x. Check bind weights at the printed coordinates.".into());
    }
    Ok(())
}
