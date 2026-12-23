//! Engine proof views and distance transitions for the first base.
use das_math::{Quat, Vec3};
use das_motion::{Pose, Rig};
use das_render::{Body, Eye, Gpu, Item, Look, Pack, Renderer, Scene, wait};
use std::{fs, io::Read as _};
const V: fn(f32, f32, f32) -> Vec3 = Vec3::new;

fn load(name: &str, r: &mut Renderer) -> Result<Pack, String> {
    let folder = if name == "roughneck" { "outfit" } else { "glut" };
    let path = if name == "nipper-study" {
        "target/glut/nipper-2/study.pack".to_string()
    } else {
        format!("target/{folder}/{name}.pack")
    };
    let mut bytes = Vec::new();
    flate2::read::GzDecoder::new(fs::File::open(&path).map_err(|e| format!("{path} {e}"))?)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    let p = Pack::default();
    p.ask_all();
    p.more(&bytes)?;
    while p.take_one(r)? {}
    Ok(p)
}

fn main() -> Result<(), String> {
    let args: Vec<_> = std::env::args().collect();
    let (name, mode, folder) = (args[1].as_str(), args[2].as_str(), &args[3]);
    let mut r = Renderer::new(wait(Gpu::without_screen())?, wgpu::TextureFormat::Rgba8UnormSrgb, 1260, 840);
    r.wear(Some(Look::named("faded")?));
    let pack = load(if matches!(mode, "clean" | "clean-history") { "nipper-2-clean" } else { name }, &mut r)?;
    let kind = pack.kind(name).ok_or("Reimport this shape.")?;
    let clips = pack.moving(name).ok_or("Add a rig to this model.")?;
    let rig = Rig::of(&clips.bones);
    let (centre, d) = match name {
        "nipper-2" | "nipper-study" => (V(0., 0.657, 0.015), 2.46),
        "pantomime" => (V(0., 3.29, -1.04), 12.9),
        "needler-2" => (V(0., 1.06, 0.04), 3.63),
        "nibbler" => (V(0., 0.48, -0.06), 1.99),
        "drifter" => (V(0., 4.7, 0.), 12.8),
        "matron" => (V(0., 1.38, 0.12), 5.99),
        "popper" => (V(0., 0.5, 0.), 2.21),
        _ => {
            let (y, d) = match name {
                "nipper" => (0.5, 2.1),
                "needler" => (1., 4.),
                "old-hunger" => (3.5, 16.),
                "nest" => (5., 39.),
                "skimmer" => (1.7, 5.),
                _ => return Err("Supply a Glut model name".into()),
            };
            (V(0., y, 0.), d)
        }
    };
    let colors = [V(0.09, 0.46, 1.), V(1., 0.12, 0.08), V(0.03, 0.94, 0.82), V(1., 0.87, 0.02)];
    let mut companions = vec![];
    let mut at = Vec3::ZERO;
    if mode == "outline" || mode == "group" {
        let row = if name == "needler-2" {
            at = V(-1.15, 0., 0.);
            vec![("needler", 1.15, 0., 0., 0.66)]
        } else if mode == "group" {
            at = V(0.16, 1.24, 5.68);
            vec![
                ("roughneck", -4.52, 0., -0.65, -0.36),
                ("nipper", -2.37, 0., -1., 0.6),
                ("nibbler", -0.15, 0., -1.58, -0.49),
                ("popper", 2.04, 0., -1.14, -0.48),
                ("matron", 5.63, 0., 1.21, 0.53),
            ]
        } else {
            let x = if name == "drifter" { 4.5 } else { d * 0.49 + 0.71 };
            vec![("roughneck", x, 0., 0., -0.2), ("nipper", -x, 0., 0., 0.52)]
        };
        for (n, x, y, z, a) in row {
            let p = load(n, &mut r)?;
            let mesh = p.mesh(n, 0.).ok_or("Missing companion")?;
            companions.push((mesh, V(x, y, z), a, p));
        }
    }
    let mut shot = |file: &str,
                    eye: Vec3,
                    target: Vec3,
                    fov: f32,
                    level: usize,
                    colour: usize,
                    take: &str,
                    time: f32,
                    family: bool|
     -> Result<(), String> {
        let movie = !take.is_empty();
        let mut scene = Scene::empty(Eye {
            at: eye.wide(),
            turn: Quat::facing((target - eye).direction_or(-Vec3::Z), Vec3::Y),
            field_of_view: fov,
        });
        scene.sky.sun = V(if eye.x > 0. { 0.6 } else { -0.6 }, 0.74, if eye.z > 0. { 0.49 } else { -0.49 })
            .direction_or(Vec3::Y);
        scene.items.push(Item {
            id: 1,
            at: -eye - Vec3::Y * 0.1,
            size: V(500., 0.2, 500.),
            color: V(0.21, 0.2, 0.17),
            roughness: 0.88,
            ..Item::default()
        });
        if movie {
            let clip = clips.takes.iter().find(|a| a.name == take).unwrap();
            let pose = Pose::of_take(&rig, clip, time);
            scene.bones.extend(pose.bones(&rig).map(|(r, d)| das_render::bone(r, d)));
            if clip.pace > 0.2 {
                for j in 0..52 {
                    scene.items.push(Item {
                        id: 25 + j,
                        at: V(0., 0., 10. - j as f32 + time * clip.pace) - eye,
                        size: V(50., 0.002, 0.029),
                        color: V(0.37, 0.38, 0.3),
                        ..Item::default()
                    });
                }
            }
        }
        scene.bodies.push(Body {
            id: 2,
            mesh: kind.levels[level].0,
            at: if family { at - eye } else { -eye },
            turn: Quat::around(
                Vec3::Y,
                if family && name == "needler-2" {
                    -0.74
                } else if mode == "group" {
                    -0.51
                } else {
                    0.
                },
            ),
            tint: colors[colour],
            bones: 0..scene.bones.len() as u32,
            ..Body::default()
        });
        if family {
            for (i, (mesh, p, a, _)) in companions.iter().enumerate() {
                scene.bodies.push(Body {
                    id: 3 + i as u64,
                    mesh: *mesh,
                    at: *p - eye,
                    turn: Quat::around(Vec3::Y, *a),
                    tint: if i == 0 && name != "needler-2" { colors[3] } else { colors[2] },
                    ..Body::default()
                });
            }
        }
        let size = if movie {
            (576, 384)
        } else if family {
            (1740, 1080)
        } else if file.starts_with("lod") {
            (768, 576)
        } else {
            (1260, 840)
        };
        r.resize(size.0, size.1);
        let pic = r.draw_picture(&scene, if movie { 3 } else { 22 })?;
        fs::write(format!("{folder}/{file}.png"), pic.to_png()).map_err(|e| e.to_string())
    };
    if matches!(mode, "history" | "clean-history") {
        return shot(
            if mode == "clean-history" { "nipper-2-clean" } else { name },
            V(-1.185, 1.225, -2.027),
            V(0., 0.634, -0.018),
            0.89,
            0,
            2,
            "",
            0.,
            false,
        );
    }
    if matches!(name, "pantomime" | "nipper-2") && matches!(mode, "frames" | "clean") {
        let rays = fs::read_to_string(format!("{folder}/cameras")).map_err(|e| e.to_string())?;
        for line in rays.lines() {
            let (label, rest) = line.split_once(' ').unwrap();
            if mode == "clean" && !matches!(label, "snout" | "wear" | "quarter" | "side" | "ten1" | "cross") {
                continue;
            }
            let p = rest.split_whitespace().map(|a| a.parse::<f32>().unwrap()).collect::<Vec<_>>();
            let range = p[6];
            let level = if range > 20. {
                kind.levels.iter().position(|(_, u)| *u >= range).unwrap_or(kind.levels.len() - 1)
            } else {
                0
            };
            shot(
                label,
                V(p[0], p[1], p[2]),
                V(p[3], p[4], p[5]),
                0.927,
                level,
                p[7] as usize,
                "",
                0.,
                false,
            )?;
        }
        if mode == "clean" {
            return Ok(());
        }
        if name == "nipper-2" {
            for (i, frame) in [26, 40, 47, 62].into_iter().enumerate() {
                shot(
                    &format!("scratch{i}"),
                    V(1.06, 0.365, -0.652),
                    V(0.237, 0.388, -0.208),
                    0.90,
                    0,
                    2,
                    "idle",
                    frame as f32 / 30.,
                    false,
                )?;
            }
        }
        for (clip, frames) in [
            ("idle", [0.32, 0.49, 0.64, 0.74]),
            ("walk", [0.02, 0.19, 0.46, 0.68]),
            ("run", [0., 0.125, 0.25, 0.375]),
            ("attack", [0., 0.28, 0.50, if name == "nipper-2" { 0.72 } else { 0.65 }]),
            ("fall", [0.18, 0.44, 0.7, 0.98]),
        ] {
            for (i, t) in frames.into_iter().enumerate() {
                let dir = match clip {
                    "attack" if name == "nipper-2" => V(0.89, 0.19, -0.42),
                    "attack" => V(0.26, 0.65, -0.9),
                    "idle" => V(0.85, 0.16, -0.64),
                    _ => V(1., 0.17, -0.18),
                };
                let time =
                    (clips.takes.iter().find(|c| c.name == clip).unwrap().moments - 1) as f32 * t / 30.;
                shot(&format!("pose-{clip}-{i}"), centre + dir * d, centre, 0.98, 0, 2, clip, time, false)?;
            }
        }
        return Ok(());
    }
    if mode == "preview" {
        let mut ix = 0;
        for (take, frames) in [
            ("idle", [0., 0.25, 0.5, 0.75]),
            ("crawl", [0., 0.067, 0.132, 0.197]),
            ("shoot", [0.17, 0.33, 0.42, 0.57]),
            ("shoot", [0.68, 0.73, 0.83, 0.92]),
            ("burp", [0.2, 0.4, 0.5, 0.6]),
            ("fall", [0.3, 0.5, 0.7, 0.95]),
        ] {
            let n = clips.takes.iter().find(|c| c.name == take).unwrap().moments - 1;
            for f in frames {
                let v = match take {
                    "burp" => V(0.423, 0.76, -0.85),
                    "fall" => V(-0.29, 0.29, -1.),
                    "idle" => V(0.3, 0.42, -1.),
                    _ => V(1., 0.134, -0.091),
                };
                shot(
                    &format!("action-{ix:02}"),
                    centre + v * d,
                    centre,
                    0.93,
                    0,
                    2,
                    take,
                    f * n as f32 / 30.,
                    false,
                )?;
                ix += 1;
            }
        }
        return Ok(());
    }
    if mode == "insert" && name == "nipper-2" {
        for clip in &clips.takes {
            let (target, direction, range) = match clip.name.as_str() {
                "idle" => (V(0.22, 0.39, -0.314), V(0.96, -0.134, -0.428), 1.03),
                "attack" => (V(0., 0.677, -0.36), V(0.15, 0.188, -1.), 2.29),
                "fall" => (V(0., 0.58, -0.17), V(-0.58, 0.33, -1.), 2.31),
                _ => (V(0., 0.338, -0.14), V(0.67, 0.03, -1.), 1.55),
            };
            for i in 0..clip.moments {
                shot(
                    &format!("{}-insert-{i:03}", clip.name),
                    target + direction.direction_or(Vec3::Z) * range,
                    target,
                    0.94,
                    0,
                    2,
                    &clip.name,
                    i as f32 / 30.,
                    false,
                )?;
            }
        }
        return Ok(());
    }
    if mode == "film" {
        for clip in &clips.takes {
            let n = clip.moments - 1;
            println!("{} {} {:0.4} m/s", clip.name, n, clip.pace);
            if (name == "matron" && (clip.name == "walk" || clip.name == "run"))
                || (name == "popper" && clip.name == "walk")
            {
                let stance = if name == "popper" {
                    14
                } else if clip.name == "walk" {
                    28
                } else {
                    8
                };
                for i in 0..if name == "popper" { 2 } else { 4 } {
                    for side in ["l", "r"] {
                        let label = format!("toe{i}.{side}");
                        let joint = clips.bone(&label).ok_or_else(|| format!("No {label} in pack"))?;
                        let ankle = if name == "popper" {
                            V(
                                if side == "r" { 0.579 } else { -0.579 },
                                0.147,
                                if i == 0 { -0.413 } else { 0.413 },
                            )
                        } else {
                            clips.bones[joint].at
                        };
                        let offset = if (i + usize::from(side == "r")) % 2 == 1 { n / 2 } else { 0 };
                        let mut first = None;
                        let mut slip = 0_f32;
                        let mut floor = 10_f32;
                        for j in 0..=n * 4 {
                            let t = j as f32 / 120.;
                            let p = Pose::of_take(&rig, clip, t);
                            let feet = [-0.12, 0.09].map(|dz| {
                                p.point(&rig, joint, V(ankle.x, 0., ankle.z + dz)) - Vec3::Z * (t * clip.pace)
                            });
                            floor = floor.min(feet[0].y);
                            if (j + offset * 4) % (n * 4) > stance * 4 {
                                first = None;
                                continue;
                            }
                            let start = first.get_or_insert(feet);
                            for k in 0..2 {
                                slip = slip.max(start[k].distance(feet[k])).max(feet[k].y.abs())
                            }
                        }
                        println!(
                            "{} {label} drift {:.4} mm, lowest {:.4} mm",
                            clip.name,
                            slip * 1000.,
                            floor * 1000.
                        );
                        if slip > 0.002 || floor < -0.002 {
                            return Err(format!(
                                "{label} left its mark. Solve the ankle in the travel frame."
                            ));
                        }
                    }
                }
            }
            for (view, dir) in [
                ("side", V(0.98, 0.19, -0.18)),
                ("above", V(0.02, 1., -0.09)),
                ("rear", V(-0.32, 0.23, 0.95)),
            ] {
                let range = if clip.name == "burst" { d * 2.6 } else { d * 1.15 };
                for i in 0..=n {
                    shot(
                        &format!("{}-{view}-{i:03}", clip.name),
                        centre + dir * range,
                        centre,
                        0.95,
                        0,
                        2,
                        &clip.name,
                        i as f32 / 30.,
                        false,
                    )?;
                }
            }
        }
        return Ok(());
    }
    if mode == "group" {
        if name == "needler-2" {
            return shot("old-new", V(0., 2.53, -4.58), V(0., 1.06, 0.08), 0.685, 0, 2, "", 0., true);
        }
        return shot("first-base", V(-0.88, 4.94, -14.35), V(0.54, 4.19, 0.6), 0.77, 0, 2, "", 0., true);
    }
    let dir = V(0.59, 0.34, -0.73).direction_or(Vec3::Y);
    if mode == "levels" {
        for (i, (_, distance)) in kind.levels.iter().enumerate().take(kind.levels.len() - 1) {
            println!("L{i} -> L{} {:0.3} m", i + 1, distance);
            for j in [0, 1] {
                let far = distance * (0.999 + 0.002 * j as f32);
                shot(&format!("lod{i}-{j}"), centre + dir * far, centre, 0.90, i + j, 2, "", 0., false)?;
                let (take, time) = match name {
                    "nipper" | "nipper-2" => ("run", 0.17),
                    "pantomime" => ("run", 0.21),
                    "needler-2" => ("crawl", 0.32),
                    "needler" => ("slither", 0.4),
                    "skimmer" => ("throw", 0.63),
                    "old-hunger" => ("charge", 0.72),
                    "nest" => ("gate", 3.07),
                    "popper" => ("roll", 0.13),
                    "matron" => ("run", 0.34),
                    "drifter" => ("flight", 0.5),
                    "nibbler" => ("float", 0.27),
                    _ => unreachable!(),
                };
                shot(&format!("pose{i}-{j}"), centre + dir * far, centre, 0.90, i + j, 2, take, time, false)?;
            }
        }
        return Ok(());
    }
    if mode == "outline" {
        let dist = if name == "drifter" { 14. } else { d * 1.12 + 1.94 };
        let c = V(0., centre.y.max(0.85), 0.);
        shot("scale", c + V(0.08, 0.25, -1.) * dist, c, 0.88, 0, 2, "", 0., true)?;
    }
    let matching = V(-0.55, 0.49, -0.79) * 1.13;
    if mode == "compare" {
        return shot("match", centre + matching * d, centre, 0.94, 0, 2, "", 0., false);
    }
    for (label, v) in [
        ("front", dir),
        ("side", V(1., 0.08, 0.)),
        ("back", V(-0.56, 0.36, 0.78)),
        ("match", matching),
        ("low", V(0., -0.17, -1.)),
    ] {
        shot(label, centre + v * d, centre, 0.94, 0, 2, "", 0., false)?;
    }
    if mode == "outline" {
        return Ok(());
    }
    let cameras = fs::read_to_string(format!("{folder}/cameras")).map_err(|e| e.to_string())?;
    for (i, line) in cameras.lines().enumerate() {
        let a: Vec<f32> = line.split_whitespace().map(|w| w.parse().unwrap()).collect();
        shot(&format!("detail{i}"), V(a[0], a[1], a[2]), V(a[3], a[4], a[5]), 1., 0, 2, "", 0., false)?;
    }
    if mode == "close" {
        return Ok(());
    }
    let level = kind.levels.iter().position(|(_, until)| *until >= 60.).unwrap_or(kind.levels.len() - 1);
    for i in 0..4 {
        shot(
            &format!("side{i}"),
            centre + V(-0.43, 0.8, -0.418) * 60.,
            centre,
            0.9,
            level,
            i,
            "",
            0.,
            false,
        )?;
    }
    let l = kind.levels.iter().position(|(_, until)| *until >= 40.).unwrap_or(kind.levels.len() - 1);
    shot("forty", centre + dir * 40., centre, 0.9, l, 2, "", 0., false)
}
