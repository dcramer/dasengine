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
    if hunger {
        let moving = pack.moving(&name).ok_or("Rebuild Old Hunger with its three movements.")?;
        let rig = Rig::of(&moving.bones);
        for action in ["stand", "walk", "sweep"] {
            let take = &moving.takes[moving.take(action).ok_or(format!("Missing {action} on {name}"))?];
            println!("{action} {} samples, {} s, {} m/s", take.moments, take.seconds(), take.pace);
            if std::env::var_os("MOTION").is_some() {
                // Same packed mesh, bone palette and sampled take as shot. Put
                // travel back into the walk against fixed marks a metre apart.
                let walk = action == "walk";
                let yaw = if walk {
                    4.38
                } else if action == "sweep" {
                    3.42
                } else {
                    3.75
                };
                let turn = Quat::around(Vec3::Y, yaw);
                let frames = (take.seconds() * 20.).round() as usize;
                renderer.resize(960, 644);
                let target = Vec3::new(if walk { 1.05 } else { 0. }, 3.35, 1.);
                let eye =
                    target + Vec3::new(0., if walk { 0.48 } else { 2.69 }, if walk { 14.8 } else { 14.5 });
                for frame in 0..frames {
                    let t = frame as f32 / 20.;
                    let pose = Pose::of_take(&rig, take, t);
                    let mut scene = Scene::empty(Eye {
                        turn: Quat::facing((target - eye).direction_or(-Vec3::Z), Vec3::Y),
                        field_of_view: 0.80,
                        at: eye.wide(),
                    });
                    scene.sky.sun = Vec3::new(-0.39, 0.52, 0.73).direction_or(Vec3::Y);
                    scene.items.push(Item {
                        id: 1,
                        at: -eye - Vec3::Y * 0.1,
                        size: Vec3::new(200., 0.2, 200.),
                        color: Vec3::new(0.36, 0.35, 0.30),
                        roughness: 0.95,
                        ..Item::default()
                    });
                    if walk {
                        for j in 0..23 {
                            scene.items.push(Item {
                                id: 20 + j,
                                at: turn.turn(Vec3::new(0., 0., j as f32 - 11.)) - eye,
                                turn,
                                size: Vec3::new(19., 0.006, 0.035),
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
                        at: turn.turn(Vec3::Z * ((take.seconds() * 0.5 - t) * take.pace)) - eye,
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
            for (leg, offset) in [("fore.r", 0.), ("hind.l", 0.25), ("fore.l", 0.5), ("hind.r", 0.75)] {
                let bone = moving.bone(&format!("foot.{leg}")).ok_or(format!("Missing foot.{leg}"))?;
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
                                let spot = Vec3::new(ankle.x + x, 0., ankle.z + z);
                                pose.point(&rig, bone, spot) - Vec3::Z * (t * take.pace)
                            });
                    high = high.max(points[0].y);
                    for p in &points {
                        low = low.min(p.y);
                    }
                    let phase = (t / take.seconds() + offset).fract();
                    if action == "walk" && phase > 2. / 3. + 1e-6 {
                        first = None;
                    } else {
                        count += 1;
                        let rest = first.get_or_insert(points);
                        for i in 0..points.len() {
                            worst = worst.max(points[i].distance(rest[i])).max(points[i].y.abs());
                        }
                    }
                }
                if !worst.is_finite() || count == 0 || worst > 0.003 {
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
    let neighbour = if needler || hunger { Some(load("nipper", &mut renderer)?) } else { None };
    let snake = if hunger { Some(load("needler", &mut renderer)?) } else { None };
    let mut kinds = vec![kind];
    if let Some(other) = &neighbour {
        kinds.push(other.kind("nipper").ok_or("The nipper pack needs rebuilding.")?);
    }
    if let Some(other) = &snake {
        kinds.push(other.kind("needler").ok_or("Rebuild needler.pack.")?);
    }
    let kinds = Arc::new(kinds);
    for i in 0..if needler || hunger { 3 } else { 2 } {
        let far = i == 0;
        let family = i == 2;
        let (name, to, offset, yaw) = if hunger && far {
            renderer.resize(1680, 1440);
            ("sides", Vec3::new(0., 3.4, 0.), Vec3::new(0., 0.8, 0.6) * 60., 2.28)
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
                        Vec3::X * ((i as f32 - 1.5) * if hunger { 13.7 } else { 2.75 }),
                        Quat::around(Vec3::Y, yaw),
                        1.0,
                        tint,
                    )
                })
                .collect()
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
            reach: if hunger { 33. } else { 7.0 },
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
