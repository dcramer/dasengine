use das_asset::{Arriving, POINT_BYTES, Part};
use das_math::{Quat, Vec3};
use das_motion::{Pose, Rig};
use das_render::{Body, Eye, Gpu, Item, Pack, Renderer, Scene, wait};
use std::io::Read;

fn read(path: &str) -> Result<Vec<u8>, String> {
    let data = std::fs::read(path).map_err(|e| format!("{path}: {e}"))?;
    let mut file = Vec::new();
    flate2::read::GzDecoder::new(&data[..]).read_to_end(&mut file).map_err(|e| e.to_string())?;
    Ok(file)
}

// Inspect every triangle of every packed level, after welding and simplification.
// Edges joining two vertices rigidly fixed to the same bone have invariant length.
fn edges(path: &str) -> Result<(), String> {
    let parts = Arriving::default().more(&read(path)?)?;
    for part in &parts {
        let Part::Contents(c) = part else { continue };
        for (id, shape) in c.shapes.iter().enumerate() {
            let find = parts.iter().find_map(|p| match p {
                Part::Bones { shape, bones } if *shape == id => Some(bones),
                _ => None,
            });
            let Some(bones) = find else {
                println!("{} static", shape.name);
                continue;
            };
            let rig = Rig::of(bones);
            for p in &parts {
                let Part::Level { shape: n, level, mesh } = p else { continue };
                if *n != id {
                    continue;
                }
                let points = mesh.points.as_chunks::<POINT_BYTES>().0;
                let mut mixed = Vec::new();
                let pos = |v: &[u8]| {
                    let f = |i: usize| f32::from_le_bytes(v[i..i + 4].try_into().unwrap());
                    Vec3::new(f(0), f(4), f(8))
                };
                for &[a, b, c] in mesh.order.as_chunks::<3>().0 {
                    for (i, j) in [(a, b), (b, c), (c, a)] {
                        let (x, y) = (&points[i as usize], &points[j as usize]);
                        if x[36] == 255 && y[36] == 255 && x[32] == y[32] {
                            continue;
                        }
                        mixed.push((i, j, (pos(x) - pos(y)).length()));
                    }
                }
                println!(
                    "{} L{} {} edge visits, {} non-rigid",
                    shape.name,
                    level,
                    mesh.order.len(),
                    mixed.len()
                );
                for p in &parts {
                    let Part::Take { shape: n, take } = p else { continue };
                    if *n != id {
                        continue;
                    }
                    let mut peak = 1f32;
                    let mut peak_solid = 1f32;
                    let mut record = String::new();
                    for frame in 0..=4 * (take.moments - 1) {
                        if mixed.is_empty() {
                            break;
                        }
                        let t = frame as f32 / 120.;
                        let transforms: Vec<_> = Pose::of_take(&rig, take, t).bones(&rig).collect();
                        let moved = |v: &[u8]| {
                            let mut q = Vec3::ZERO;
                            for k in 0..4 {
                                if v[k + 36] != 0 {
                                    let (r, s) = transforms[v[k + 32] as usize];
                                    q += (r.turn(pos(v)) + s) * (v[k + 36] as f32 / 255.);
                                }
                            }
                            q
                        };
                        for &(i, j, base) in &mixed {
                            let (x, y) = (&points[i as usize], &points[j as usize]);
                            let d = (moved(x) - moved(y)).length();
                            let ratio = if base == 0. && d == 0. { 1. } else { d / base };
                            let pair = [&bones[x[32] as usize].name, &bones[y[32] as usize].name];
                            let ray = shape.name == "medlift"
                                && take.name == "heal"
                                && pair.iter().any(|b| *b == "projector");
                            if !ray {
                                peak_solid = peak_solid.max(ratio)
                            }
                            if ratio > peak {
                                peak = ratio;
                                record =
                                    format!("{t:.4}s {pair:?} {base:.7}->{d:.7}m {:?}", pos(x).to_array());
                            }
                        }
                    }
                    println!(
                        "  {} {:.3}s max {:.6} solid {:.6} {}",
                        take.name,
                        take.seconds(),
                        peak,
                        peak_solid,
                        record
                    );
                }
            }
        }
    }
    Ok(())
}

// Keep the card and packs alive for a complete camera path. One line per frame.
// file camera target floor fov sun tint followed by shape, take, seconds, offset and yaw.
fn vec(s: &str) -> Vec3 {
    let mut it = s.split(',').map(|x| x.parse::<f32>().expect("expected x,y,z"));
    Vec3::new(it.next().unwrap(), it.next().unwrap(), it.next().unwrap())
}
fn main() -> Result<(), String> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args[0] == "skins" {
        // Include every mip of colour, alloy, roughness and slopes, ignoring names.
        let mut known = Vec::new();
        for path in &args[1..] {
            let mut names = Vec::new();
            let mut pictures = std::collections::BTreeMap::new();
            for part in Arriving::default().more(&read(path)?)? {
                match part {
                    Part::Contents(c) => names = c.skins,
                    Part::Skin { skin, sizes } => {
                        pictures.entry(skin).or_insert_with(std::collections::BTreeMap::new).extend(sizes);
                    }
                    _ => {}
                }
            }
            let start = known.len();
            let mut unique = std::collections::BTreeSet::new();
            for (id, skin) in pictures {
                if let Some(index) = known.iter().position(|p| p == &skin) {
                    unique.insert(index);
                } else {
                    unique.insert(known.len());
                    println!("new {} {}", id, names[id]);
                    known.push(skin);
                }
            }
            println!("{path} {} slots, {} unique, {} new", names.len(), unique.len(), known.len() - start);
        }
        return Ok(());
    }
    if args[0] == "poses" {
        let parts = Arriving::default().more(&read(&args[1])?)?;
        for part in &parts {
            let Part::Bones { shape, bones } = part else { continue };
            if let Some(dir) = args.get(2) {
                for part in &parts {
                    let Part::Level { shape: n, level, mesh } = part else { continue };
                    if n != shape {
                        continue;
                    }
                    // Packed vertices, followed by triangle indices.
                    use std::io::Write;
                    let name = format!("{dir}/mesh-{shape}-{level}");
                    let mut file =
                        std::io::BufWriter::new(std::fs::File::create(name).map_err(|e| e.to_string())?);
                    writeln!(
                        file,
                        "{} {}",
                        mesh.points.len(),
                        bones.iter().map(|b| b.name.as_str()).collect::<Vec<_>>().join(" ")
                    )
                    .map_err(|e| e.to_string())?;
                    file.write_all(&mesh.points).map_err(|e| e.to_string())?;
                    for i in &mesh.order {
                        file.write_all(&i.to_le_bytes()).map_err(|e| e.to_string())?;
                    }
                    file.flush().map_err(|e| e.to_string())?;
                }
            }
            let rig = Rig::of(bones);
            for part in &parts {
                let Part::Take { shape: n, take } = part else { continue };
                if shape != n {
                    continue;
                }
                for i in 0..=4 * (take.moments - 1) {
                    let pose = Pose::of_take(&rig, take, i as f32 / 120.);
                    for (b, (q, s)) in bones.iter().zip(pose.bones(&rig)) {
                        print!("{} {} {} {}", take.name, i, take.pace, b.name);
                        for row in das_render::bone(q, s) {
                            for v in row {
                                print!(" {v}")
                            }
                        }
                        println!();
                    }
                }
            }
        }
        return Ok(());
    }
    if args[0] == "edges" {
        for path in &args[1..] {
            edges(path)?
        }
        return Ok(());
    }
    let mut r = Renderer::new(
        wait(Gpu::without_screen())?,
        wgpu::TextureFormat::Rgba8UnormSrgb,
        args[0].parse().unwrap(),
        args[1].parse().unwrap(),
    );
    let normal = das_render::Look::named("faded")?;
    let outline =
        das_render::Look { grain: 0., edge_amount: 0., corners: 0., glow: 0., sharpness: 0., ..normal };
    let settle = std::env::var("SETTLE").ok().and_then(|s| s.parse().ok()).unwrap_or(40);
    let mut masks = std::collections::BTreeMap::new();
    let mut packs = std::collections::BTreeMap::new();
    for path in &args[2..] {
        let p = Pack::default();
        p.ask_all();
        let file = read(path)?;
        p.more(&file)?;
        if std::env::var_os("MASKS").is_some() {
            let mut names = Vec::new();
            for part in Arriving::default().more(&file)? {
                match part {
                    Part::Contents(c) => names = c.shapes.into_iter().map(|s| s.name).collect(),
                    Part::Level { shape, level, mut mesh } => {
                        for v in mesh.points.chunks_exact_mut(POINT_BYTES) {
                            v[24..32].copy_from_slice(&[0, 0, 0, 255, 255, 255, 0, 0]);
                        }
                        masks.insert((names[shape].clone(), level), r.add_packed(&mesh));
                    }
                    _ => (),
                }
            }
        }
        while p.take_one(&mut r)? {}
        for name in p.names() {
            for (i, (_, d)) in p.kind(&name).unwrap().levels.iter().enumerate() {
                println!("range {name} {i} {d}");
            }
            packs.insert(name, p.clone());
        }
    }
    for line in std::io::stdin().lines() {
        let line = line.map_err(|e| e.to_string())?;
        let a: Vec<_> = line.split_whitespace().collect();
        let f = |i: usize| a[i].parse::<f32>().unwrap();
        let at = vec(a[1]);
        let mut scene = Scene::empty(Eye {
            at: at.wide(),
            turn: Quat::facing((vec(a[2]) - at).direction_or(-Vec3::Z), Vec3::Y),
            field_of_view: f(4),
        });
        scene.sky.sun = vec(a[5]).direction_or(Vec3::Y);
        let black = a[6] == "black";
        r.wear(Some(if black { outline } else { normal }));
        if !black {
            scene.items.push(Item {
                id: 1,
                at: Vec3::Y * (f(3) - 0.1) - at,
                size: Vec3::new(400., 0.2, 400.),
                color: Vec3::new(0.36, 0.35, 0.30),
                roughness: 0.95,
                ..Default::default()
            });
        }
        for (index, x) in a[7..].chunks_exact(5).enumerate() {
            let id = 10 + index as u64;
            if x[0] == "lamp" {
                scene.lights.push(das_render::Light {
                    id,
                    at: vec(x[1]) - at,
                    color: vec(x[2]),
                    strength: x[3].parse().unwrap(),
                    reach: x[4].parse().unwrap(),
                    shadows: true,
                    ..Default::default()
                });
                continue;
            }
            if x[0] == "mark" {
                scene.items.push(Item {
                    id,
                    at: vec(x[1]) - at,
                    size: vec(x[2]),
                    color: vec(x[3]),
                    ..Default::default()
                });
                continue;
            }
            let (name, level) = x[0].split_once('@').unwrap_or((x[0], "0"));
            let level = level.parse::<usize>().unwrap();
            let p = &packs[name];
            let first = scene.bones.len() as u32;
            if x[1] != "-" {
                let m = p.moving(name).ok_or("missing rig")?;
                let take = &m.takes[m.take(x[1]).ok_or_else(|| format!("missing take {}", x[1]))?];
                let rig = Rig::of(&m.bones);
                let pose = Pose::of_take(&rig, take, x[2].parse().unwrap());
                scene.bones.extend(pose.bones(&rig).map(|(q, s)| das_render::bone(q, s)));
            }
            scene.bodies.push(Body {
                id,
                mesh: if black {
                    masks[&(name.to_owned(), level)]
                } else {
                    p.kind(name).unwrap().levels[level].0
                },
                at: vec(x[3]) - at,
                turn: Quat::around(Vec3::Y, x[4].parse::<f32>().unwrap().to_radians()),
                tint: if black { Vec3::ZERO } else { vec(a[6]) },
                bones: first..scene.bones.len() as u32,
                ..Default::default()
            });
        }
        let picture = r.draw_picture(&scene, settle)?;
        std::fs::write(a[0], picture.to_png()).map_err(|e| format!("{} {e}", a[0]))?;
    }
    Ok(())
}
