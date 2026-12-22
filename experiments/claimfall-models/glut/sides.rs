//! Show four tints through the game's instance shader at the natural level of detail.
use das_math::{Quat, Vec3};
use das_motion::{Pose, Rig};
use das_render::{Body, Copied, Copies, Eye, Gpu, Item, Look, Pack, Renderer, Scene, wait};
use std::{fs, io::Read as _, sync::Arc};

fn main() -> Result<(), String> {
    let folder = std::env::args().nth(1).ok_or("Pass the picture directory after sides")?;
    let name = std::env::var("GLUT_MODEL").unwrap_or_else(|_| "nipper".into());
    let needler = name == "needler";
    let hunger = name == "old-hunger";
    let mut renderer =
        Renderer::new(wait(Gpu::without_screen())?, wgpu::TextureFormat::Rgba8UnormSrgb, 384, 1440);
    renderer.wear(Some(Look::named("faded")?));
    let load = |name: &str, renderer: &mut Renderer| -> Result<Pack, String> {
        let path = format!("target/glut/{name}.pack");
        let mut file = Vec::new();
        flate2::read::GzDecoder::new(fs::File::open(&path).map_err(|e| format!("{path}: {e}"))?)
            .read_to_end(&mut file)
            .map_err(|e| format!("{path}: {e}. Rebuild the pack."))?;
        let pack = Pack::default();
        pack.ask_all();
        pack.more(&file)?;
        while pack.take_one(renderer)? {}
        Ok(pack)
    };
    let pack = load(&name, &mut renderer)?;
    let kind = pack.kind(&name).ok_or_else(|| format!("Missing {name}. Rebuild its pack."))?;
    let tints = [
        Vec3::new(0.09, 0.46, 1.0),
        Vec3::new(1.0, 0.12, 0.08),
        Vec3::new(0.03, 0.94, 0.82),
        Vec3::new(1.0, 0.87, 0.02),
    ];
    let flyer = name == "skimmer";
    let nipper = name == "nipper";
    if hunger || std::env::var_os("MOTION").is_some() {
        let moving = pack.moving(&name).ok_or("Rebuild this creature with its movements.")?;
        let rig = Rig::of(&moving.bones);
        for take in &moving.takes {
            let action = take.name.as_str();
            let pace = match action {
                "charge" => 8.5,
                "run" => 9.,
                "slither" => 6.5,
                "flight" => 35.,
                "hover" | "throw" => 0.,
                _ => take.pace,
            };
            if (take.pace - pace).abs() > 0.001 {
                return Err(format!("Wrong pace for {action}. Check root displacement."));
            }
            println!("{action} {} samples, {} s, {} m/s", take.moments, take.seconds(), take.pace);
            if action == "throw" {
                let tip = moving.bone("dart").ok_or("Give the dart a separate joint.")?;
                let socket = moving.bone("tail11").ok_or("The tail tip is missing.")?;
                let seat = moving.bones[tip].at;
                let gap = |frame: f32| {
                    let pose = Pose::of_take(&rig, take, frame / 30.);
                    pose.point(&rig, tip, seat).distance(pose.point(&rig, socket, seat))
                };
                let seated = (0..=24).map(|i| gap(i as f32)).fold(0., f32::max);
                let thrown = gap(30.);
                println!("  seated error {:.3} mm, separation at frame 30 {thrown:.3} m", seated * 1000.);
                if seated > 0.001 || thrown < 3. {
                    return Err("Keep the dart seated until frame 24, then release it.".into());
                }
            }
            if std::env::var_os("MOTION").is_some() {
                let walking = take.pace > 0.;
                let (yaw, target, distance, up) = match name.as_str() {
                    "nipper" => (4.31, Vec3::new(-0.065, 0.46, 0.), 2.46, 0.29),
                    "needler" => (4.16, Vec3::new(-0.76, 1.02, 0.), 3.94, 1.57),
                    "skimmer" if action == "flight" => (4.02, Vec3::new(0., 1.67, 0.), 6.75, 1.72),
                    "skimmer" if action == "throw" => (4.23, Vec3::new(0.65, 1.85, 0.), 7.62, 0.17),
                    "skimmer" => (3.52, Vec3::new(0., 1.96, 0.), 7.27, 0.23),
                    _ if walking => (4.38, Vec3::new(1.26, 3.19, 1.), 14.8, 0.48),
                    _ => (if action == "sweep" { 3.42 } else { 3.75 }, Vec3::new(0., 3.19, 1.), 15.3, 2.69),
                };
                let deck = std::env::var("DECK").unwrap_or_default();
                let (yaw, target, distance, up) = if deck.is_empty() {
                    (yaw, target, distance, up)
                } else {
                    let (focus, far) = match name.as_str() {
                        "needler" => (Vec3::new(0., 0.76, 1.15), 6.2),
                        "nipper" => (Vec3::new(0., 0.46, 0.16), 2.94),
                        "skimmer" => (Vec3::new(0., 1.77, 0.), 7.35),
                        _ => (Vec3::new(0., 3.1, -1.37), 18.7),
                    };
                    let (a, d, h) = if deck == "rear" { (0.41, 0.92, 0.37) } else { (0.17, 0.12, 0.995) };
                    (a, Quat::around(Vec3::Y, a).turn(focus), far * d, far * h)
                };
                let turn = Quat::around(Vec3::Y, yaw);
                let frames = (take.seconds() * 30.).round() as usize;
                renderer.resize(960, 644);
                let ground = if flyer { -4. } else { 0. };
                let repeats = match action {
                    "run" => 6,
                    "charge" | "slither" | "flight" | "hover" => 3,
                    _ => 1,
                };
                let repeats = if deck.is_empty() {
                    repeats
                } else {
                    renderer.resize(720, 504);
                    1
                };
                for frame in 0..frames * repeats {
                    let t = (frame % frames) as f32 / 30.;
                    let travel = turn.turn(-Vec3::Z * (frame as f32 / 30. * take.pace));
                    let target = target + travel;
                    let eye = target + Vec3::new(0., up, distance);
                    let pose = Pose::of_take(&rig, take, t);
                    let mut scene = Scene::empty(Eye {
                        turn: Quat::facing((target - eye).direction_or(-Vec3::Z), Vec3::Y),
                        field_of_view: 0.80,
                        at: eye.wide(),
                    });
                    scene.sky.sun = Vec3::new(-0.39, 0.52, 0.73).direction_or(Vec3::Y);
                    scene.items.push(Item {
                        id: 1,
                        at: -eye + Vec3::Y * (ground - 0.1),
                        size: Vec3::new(200., 0.2, 200.),
                        color: Vec3::new(0.36, 0.35, 0.30),
                        roughness: 0.95,
                        ..Item::default()
                    });
                    if walking {
                        for j in 0..110 {
                            scene.items.push(Item {
                                id: 20 + j,
                                at: turn.turn(Vec3::new(0., ground, 12. - j as f32)) - eye,
                                turn,
                                size: Vec3::new(39., 0.002, 0.035),
                                color: Vec3::new(0.47, 0.44, 0.34),
                                roughness: 0.95,
                                ..Item::default()
                            });
                        }
                    }
                    scene.bones.extend(pose.bones(&rig).map(|(r, d)| das_render::bone(r, d)));
                    scene.bodies.push(Body {
                        id: 2,
                        mesh: kind.levels[0].0,
                        at: travel - eye,
                        turn,
                        bones: 0..scene.bones.len() as u32,
                        tint: tints[2],
                        ..Body::default()
                    });
                    let picture = renderer.draw_picture(&scene, 40)?;
                    fs::write(format!("{folder}/{action}-{frame:03}.png"), picture.to_png())
                        .map_err(|e| format!("{folder}: {e}. Create the picture directory."))?;
                }
            }
            if flyer || needler {
                continue;
            }
            let (feet, offsets, stance) = match (nipper, action) {
                (true, "run") => (["palm.r", "pad.l", "palm.l", "pad.r"], [0, 6, 1, 5], 1),
                (true, _) => (["palm.r", "pad.l", "palm.l", "pad.r"], [0, 23, 15, 8], 16),
                (_, "charge") => {
                    (["foot.fore.r", "foot.hind.l", "foot.fore.l", "foot.hind.r"], [0, 1, 12, 13], 7)
                }
                _ => (["foot.fore.r", "foot.hind.l", "foot.fore.l", "foot.hind.r"], [0, 18, 36, 54], 48),
            };
            for (leg, offset) in feet.into_iter().zip(offsets) {
                let bone = moving.bone(leg).ok_or(format!("Missing {leg}"))?;
                let ankle = moving.bones[bone].at;
                let mut first = None;
                let mut worst = 0_f32;
                let mut high = 0_f32;
                let mut low = 10_f32;
                let mut count = 0;
                // Check heel and toe four times per sample, in world space.
                for j in 0..=(take.moments - 1) * 4 {
                    let t = j as f32 / 120.;
                    let pose = Pose::of_take(&rig, take, t);
                    let points =
                        [(0., -0.91), (0., 0.35), (-0.88, -1.48), (0.88, -1.48), (-0.88, 1.02), (0.88, 1.02)]
                            .map(|(x, z)| {
                                let scale = if nipper { 0.11 } else { 1. };
                                let spot = Vec3::new(ankle.x + x * scale, 0., ankle.z + z * scale);
                                pose.point(&rig, bone, spot) - Vec3::Z * (t * take.pace)
                            });
                    high = high.max(points[0].y);
                    for p in &points {
                        low = low.min(p.y);
                    }
                    let phase = (j + offset * 4) % ((take.moments - 1) * 4);
                    if take.pace > 0. && phase > stance * 4 {
                        first = None;
                    } else {
                        count += 1;
                        let rest = first.get_or_insert(points);
                        for i in 0..points.len() {
                            worst = worst.max(points[i].distance(rest[i])).max(points[i].y.abs());
                        }
                    }
                }
                if !worst.is_finite() || count == 0 || worst > if nipper { 0.009 } else { 0.003 } {
                    return Err(format!(
                        "{leg} slides by {worst} m during {action}. Check phase, pace and key spacing."
                    ));
                }
                println!(
                    "  {leg} {count} planted, drift {:.3} mm, low {:.3} mm, lift {:.1} mm",
                    worst * 1000.,
                    low * 1000.,
                    high * 1000.
                );
            }
        }
        if std::env::var_os("CONTACT_ONLY").is_some() {
            return Ok(());
        }
    }
    if flyer {
        let motion = pack.moving(&name).ok_or("Rebuild skimmer with flight.")?;
        let rig = Rig::of(&motion.bones);
        let flight = &motion.takes[motion.take("flight").ok_or("Include the flight clip.")?];
        renderer.resize(1640, 1008);
        let eye = Vec3::new(0., 10., 23.6);
        let turn = Quat::facing((Vec3::new(0., 1.75, 0.) - eye).direction_or(-Vec3::Z), Vec3::Y);
        let mut scene = Scene::empty(Eye { turn, field_of_view: 0.79, at: eye.wide() });
        scene.sky.sun = Vec3::new(-0.48, 0.58, 0.72).direction_or(Vec3::Y);
        scene.items.push(Item {
            id: 1,
            at: -eye - Vec3::Y * 6.1,
            size: Vec3::new(200., 0.2, 200.),
            color: Vec3::new(0.36, 0.35, 0.30),
            roughness: 0.95,
            ..Item::default()
        });
        for (j, (x, y, z)) in [
            (0., 0., 5.),
            (-5.9, 0.75, 1.6),
            (6.1, -0.15, 1.),
            (-10.9, 0.24, -4.),
            (0.6, 1.27, -4.5),
            (11.8, 1.14, -4.7),
        ]
        .into_iter()
        .enumerate()
        {
            let pose = Pose::of_take(&rig, flight, flight.seconds() * (j as f32 * 0.317).fract());
            let start = scene.bones.len() as u32;
            scene.bones.extend(pose.bones(&rig).map(|(r, d)| das_render::bone(r, d)));
            scene.bodies.push(Body {
                id: 10 + j as u64,
                mesh: kind.levels[0].0,
                at: Vec3::new(x, y, z) - eye,
                turn: Quat::around(Vec3::Y, 3.31 + 0.012 * x),
                bones: start..scene.bones.len() as u32,
                tint: tints[2],
                ..Body::default()
            });
        }
        fs::write(format!("{folder}/flock.png"), renderer.draw_picture(&scene, 40)?.to_png())
            .map_err(|e| e.to_string())?;
    }
    let neighbour = if needler || hunger || flyer { Some(load("nipper", &mut renderer)?) } else { None };
    let snake = if hunger || flyer { Some(load("needler", &mut renderer)?) } else { None };
    let mut kinds = vec![kind];
    if let Some(other) = &neighbour {
        kinds.push(other.kind("nipper").ok_or("The nipper pack needs rebuilding.")?);
    }
    if let Some(other) = &snake {
        kinds.push(other.kind("needler").ok_or("Rebuild needler.pack.")?);
    }
    let giant = if flyer { Some(load("old-hunger", &mut renderer)?) } else { None };
    if let Some(big) = &giant {
        kinds.push(big.kind("old-hunger").ok_or("Rebuild Old Hunger.")?);
    }
    let kinds = Arc::new(kinds);
    for i in 0..if needler || hunger || flyer { 3 } else { 2 } {
        let far = i == 0;
        let family = i == 2;
        let (name, to, offset, yaw) = if (hunger || flyer) && far {
            renderer.resize(1680, 1440);
            ("sides", Vec3::new(0., if flyer { 1.8 } else { 3.4 }, 0.), Vec3::new(0., 0.8, 0.6) * 60., 2.28)
        } else if flyer {
            renderer.resize(if family { 1984 } else { 1540 }, 1104);
            if family {
                ("family", Vec3::new(0., 3.4, 1.), Vec3::new(0., 2.8, 16.8), 3.6)
            } else {
                ("teal", Vec3::new(0., 1.82, 0.), Vec3::new(0., 0.82, 5.44), 3.43)
            }
        } else if hunger {
            renderer.resize(if family { 1840 } else { 1512 }, 1184);
            (
                if family { "family" } else { "teal" },
                Vec3::new(0., 3.27, 0.7),
                Vec3::new(0., 2.14, 15.8),
                2.62,
            )
        } else if far {
            (
                "sides",
                Vec3::new(0.0, if needler { 1.0 } else { 0.5 }, 0.0),
                Vec3::new(0.0, 0.8, 0.6) * 60.0,
                2.28,
            )
        } else if needler {
            renderer.resize(if family { 1696 } else { 1136 }, 1056);
            (
                if family { "family" } else { "teal" },
                Vec3::new(0., 1.071, 0.),
                Vec3::new(0., if family { 0.75 } else { 0.61 }, 3.19),
                if family { 3.22 } else { 3.56 },
            )
        } else {
            renderer.resize(1232, 960);
            ("teal", Vec3::new(-0.052, 0.498, -0.08), Vec3::new(0.0, 0.64, 2.022), 2.36)
        };
        let eye = to + offset;
        let turn = Quat::facing((to - eye).direction_or(-Vec3::Z), Vec3::Y);
        let mut scene = Scene::empty(Eye { turn, field_of_view: 0.9, at: eye.wide() });
        scene.items.push(Item {
            id: 1,
            at: -eye - Vec3::Y * 0.1,
            size: Vec3::new(200.0, 0.2, 200.0),
            color: Vec3::new(0.36, 0.35, 0.30),
            roughness: 0.95,
            ..Item::default()
        });

        let list = if far {
            tints
                .into_iter()
                .enumerate()
                .map(|(i, tint)| {
                    Copied::new(
                        0,
                        Vec3::X
                            * ((i as f32 - 1.5)
                                * if hunger {
                                    13.7
                                } else if flyer {
                                    8.6
                                } else {
                                    2.75
                                }),
                        Quat::around(Vec3::Y, yaw),
                        1.0,
                        tint,
                    )
                })
                .collect()
        } else if family && flyer {
            vec![
                Copied::new(0, Vec3::new(-4.73, 2.61, 2.), Quat::around(Vec3::Y, 3.46), 1., tints[2]),
                Copied::new(1, Vec3::new(-3.54, 0., 4.93), Quat::around(Vec3::Y, 3.45), 1., tints[2]),
                Copied::new(2, Vec3::new(-5.51, 0., 4.77), Quat::around(Vec3::Y, 3.43), 1., tints[2]),
                Copied::new(3, Vec3::new(3.21, 0., 0.), Quat::around(Vec3::Y, 3.58), 1., tints[2]),
            ]
        } else if family && hunger {
            vec![
                Copied::new(0, Vec3::X * 2.4, Quat::around(Vec3::Y, 3.56), 1., tints[2]),
                Copied::new(1, Vec3::new(-4.1, 0., 3.4), Quat::around(Vec3::Y, 3.49), 1., tints[2]),
                Copied::new(2, Vec3::new(-6.1, 0., 3.4), Quat::around(Vec3::Y, 3.51), 1., tints[2]),
            ]
        } else if family {
            vec![
                Copied::new(1, -Vec3::X * 1.056, Quat::around(Vec3::Y, 2.56), 1., tints[2]),
                Copied::new(0, Vec3::X * 1.118, Quat::around(Vec3::Y, yaw), 1., tints[2]),
            ]
        } else {
            vec![Copied::new(0, Vec3::ZERO, Quat::around(Vec3::Y, yaw), 1.0, tints[2])]
        };
        scene.copies.push(Copies {
            id: 2,
            at: -eye,
            turn: Quat::NONE,
            reach: if hunger || flyer { 33. } else { 7.0 },
            kinds: kinds.clone(),
            list: Arc::new(list),
        });
        scene.sky.sun = Vec3::new(-0.41, 0.52, 0.74).direction_or(Vec3::Y);
        let picture = renderer.draw_picture(&scene, 40)?;
        fs::write(format!("{folder}/{name}.png"), picture.to_png())
            .map_err(|e| format!("{folder}: {e}. Create it first."))?;
    }
    Ok(())
}
