//! How many of Claimfall's finished models can the engine draw at once? See README.md.
use das_math::{Quat, Vec3};
use das_motion::{Pose, Rig};
use das_render::{Body, Eye, Gpu, Item, Look, MeshId, Moving, Pack, Renderer, Scene, wait};
use std::{collections::BTreeMap, fs, io::Read, rc::Rc, time::Instant};

/// How many levels each had before there were shapes for far away, in the order of [`KINDS`].
const BEFORE: [usize; 12] = [4, 3, 3, 3, 3, 3, 3, 4, 3, 3, 3, 3];
/// File, shape, how large it is, whether it flies, and how many of a hundred bodies are one.
const KINDS: [(&str, &str, f32, bool, usize); 12] = [
    ("review", "carry", 1.2, false, 22),
    ("breaker", "breaker", 1.6, false, 8),
    ("nipper", "nipper", 1.2, false, 26),
    ("needler", "needler", 1.6, false, 14),
    ("duelist", "duelist", 1.4, false, 16),
    ("strider", "strider", 2.4, false, 5),
    ("anvil", "anvil", 4.5, false, 2),
    ("old-hunger", "old-hunger", 6.5, false, 1),
    ("bulwark", "bulwark", 3.0, false, 2),
    ("medlift", "medlift", 8.0, true, 1),
    ("skimmer", "skimmer", 3.0, true, 2),
    ("kite", "kite", 5.0, true, 1),
];
const MOVES: [&str; 6] = ["run", "sprint", "charge", "slither", "flight", "cruise"];

struct Model {
    pack: Pack,
    name: &'static str,
    moving: Rc<Moving>,
    rig: Rig,
    take: Option<usize>,
}

struct One {
    kind: usize,
    at: Vec3,
    turn: f32,
    phase: f32,
    mesh: Option<MeshId>,
}

/// The same numbers each time.
struct Dice(u64);
impl Dice {
    fn next(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((self.0 >> 40) as f32) / 16_777_216.0
    }
}

/// `count` bodies in a ring from `near` to `far`, three of four before the eye, none inside of another.
fn crowd(count: usize, near: f32, far: f32, only: Option<usize>) -> Vec<One> {
    let mut dice = Dice(7);
    let mut out: Vec<One> = Vec::new();
    let mut tries = 0;
    while out.len() < count {
        tries += 1;
        assert!(tries < 2_000_000, "no room for {count} bodies within {far} m. Give them more");
        // Shuffled, so that a small crowd is mixed too.
        let mut pick = (out.len() * 37 + 11) % 100;
        let kind = only.unwrap_or_else(|| {
            KINDS
                .iter()
                .position(|k| {
                    if pick < k.4 {
                        true
                    } else {
                        pick -= k.4;
                        false
                    }
                })
                .unwrap()
        });
        let (_, _, wide, flies, _) = KINDS[kind];
        let away = (near * near + dice.next() * (far * far - near * near)).sqrt().max(near + wide);
        let ahead = dice.next() < 0.75;
        let side = (dice.next() - 0.5) * if ahead { 1.7 } else { 6.28 };
        let high = if flies { 9.0 + dice.next() * 16.0 } else { 0.0 };
        let at = Vec3::new(side.sin() * away, high, -side.cos() * away);
        let free = |o: &One| (o.at - at).length() > (KINDS[o.kind].2 + wide) * 0.75;
        if out.iter().all(free) {
            out.push(One { kind, at, turn: dice.next() * 6.28, phase: dice.next(), mesh: None });
        }
    }
    out
}

fn middle(times: &mut [f64], part: f64) -> f64 {
    times.sort_by(f64::total_cmp);
    times
        .get(((times.len() as f64 * part) as usize).min(times.len().saturating_sub(1)))
        .copied()
        .unwrap_or(0.0)
}

fn main() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    let folder = args.next().ok_or("Say where the packs are, and where pictures go")?;
    let out = args.next().ok_or("Say where pictures go")?;
    let every = args.next().is_some_and(|word| word == "finest");
    let (width, height) = (2560, 1440);
    let format = wgpu::TextureFormat::Rgba8UnormSrgb;
    let mut renderer = Renderer::new(wait(Gpu::without_screen())?, format, width, height);
    renderer.wear(Some(Look::named("faded")?));
    let mut models = Vec::new();
    for (file, name, ..) in KINDS {
        let pack = Pack::default();
        pack.ask_all();
        let mut bytes = Vec::new();
        let packed = fs::File::open(format!("{folder}/{file}.pack")).map_err(|e| format!("{file}: {e}"))?;
        flate2::read::GzDecoder::new(packed).read_to_end(&mut bytes).map_err(|e| format!("{file}: {e}"))?;
        pack.more(&bytes)?;
        while pack.take_one(&mut renderer)? {}
        let moving =
            pack.moving(name).ok_or_else(|| format!("{file} has no {name}, only {:?}", pack.names()))?;
        let take = MOVES.iter().find_map(|t| moving.take(t));
        let levels = pack.kind(name).unwrap().levels.iter().map(|l| l.1).collect::<Vec<_>>();
        println!("{name}: moves {:?}, levels end at {levels:.0?} m", take.map(|t| &moving.takes[t].name));
        models.push(Model { rig: Rig::of(&moving.bones), pack, name, moving, take });
    }
    let target = renderer.gpu().device.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size: wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        texture_binding_view_dimension: None,
        view_formats: &[],
    });
    let view = target.create_view(&Default::default());
    println!(
        "\nscene | detail | scale | bodies | million triangles | card ms, middle and 95 of 100 | processor ms | skins worn, full, room, soft"
    );
    let scenes = [
        ("empty", 0, 0.0, 1.0, None),
        ("eye-to-eye", 6, 2.0, 9.0, None),
        ("swarm", 40, 2.0, 16.0, Some(2)),
        ("skirmish", 30, 3.0, 45.0, None),
        ("24v24", 68, 4.0, 90.0, None),
        ("battle", 270, 4.0, 150.0, None),
    ];
    for (name, count, near, far, only) in scenes {
        let base = crowd(count, near, far, only);
        for (detail, scale) in [("before", 1.0), ("now", 1.0), ("now", 0.67), ("finest", 1.0)] {
            let finest = detail == "finest";
            if count == 0 && detail != "now" || finest && !every {
                continue;
            }
            renderer.set_scale(scale);
            renderer.forget();
            let mut ones: Vec<One> = base.iter().map(|o| One { mesh: None, ..*o }).collect();
            let mut cpu = Vec::new();
            let mut card: BTreeMap<&str, Vec<f64>> = BTreeMap::new();
            let mut last = Scene::empty(Eye { at: Default::default(), turn: Quat::NONE, field_of_view: 1.0 });
            let (warm, total) = (50, 130);
            for frame in 0..total {
                let began = Instant::now();
                let time = frame as f32 / 60.0;
                let eye = Vec3::new((time * 0.7).sin() * 0.6, 1.75, 0.0);
                let turn = Quat::around(Vec3::Y, (time * 0.5).sin() * 0.08);
                let mut scene = Scene::empty(Eye { at: eye.wide(), turn, field_of_view: 1.0 });
                scene.seconds = f64::from(time);
                scene.sky.sun = Vec3::new(-0.5, 0.75, 0.45).direction_or(Vec3::Y);
                scene.items.push(Item {
                    id: 1,
                    at: Vec3::Y * -1.0 - eye,
                    size: Vec3::new(800.0, 2.0, 800.0),
                    color: Vec3::new(0.36, 0.35, 0.3),
                    roughness: 0.95,
                    ..Item::default()
                });
                for (number, one) in ones.iter_mut().enumerate() {
                    let model = &models[one.kind];
                    let away = (one.at - eye).length();
                    one.mesh = if finest {
                        model.pack.mesh(model.name, 0.0)
                    } else if detail == "before" {
                        let levels = model.pack.kind(model.name).ok_or("a model is missing")?.levels;
                        let last = BEFORE[one.kind] - 1;
                        levels[..last]
                            .iter()
                            .find(|(_, until)| away <= *until)
                            .or(levels.get(last))
                            .map(|(mesh, _)| *mesh)
                    } else {
                        model.pack.mesh_after(model.name, away, one.mesh)
                    };
                    let pose = match model.take {
                        Some(take) => {
                            let take = &model.moving.takes[take];
                            let long = (take.moments.max(2) - 1) as f32 / das_asset::PER_SECOND;
                            Pose::of_take(&model.rig, take, (time + one.phase * long) % long)
                        }
                        None => Pose::rest(&model.rig),
                    };
                    let first = scene.bones.len() as u32;
                    scene.bones.extend(pose.bones(&model.rig).map(|(q, s)| das_render::bone(q, s)));
                    scene.bodies.push(Body {
                        id: number as u64 + 10,
                        mesh: one.mesh.ok_or("a mesh is missing")?,
                        at: one.at - eye,
                        turn: Quat::around(Vec3::Y, one.turn),
                        tint: if number % 2 == 0 {
                            Vec3::new(0.02, 0.13, 0.7)
                        } else {
                            Vec3::new(0.6, 0.03, 0.02)
                        },
                        bones: first..scene.bones.len() as u32,
                        ..Body::default()
                    });
                }
                // As the client does it: what is near asks for its finest pictures.
                for (material, there) in renderer.wanted_skins().into_iter().take(8) {
                    for model in &models {
                        if model.pack.sharpen(&mut renderer, material, there)? {
                            break;
                        }
                    }
                }
                renderer.draw(&scene, &view);
                let took = began.elapsed().as_secs_f64() * 1000.0;
                renderer.gpu().device.poll(wgpu::PollType::wait_indefinitely()).map_err(|e| e.to_string())?;
                let times = renderer.times();
                if frame >= warm {
                    cpu.push(took);
                    times.into_iter().for_each(|(step, ms)| card.entry(step).or_default().extend(ms));
                }
                last = scene;
            }
            let skins = renderer.count_skins();
            let mut all = card.remove("everything").unwrap_or_default();
            println!(
                "{name} | {detail} | {scale} | {count} | {:.1} | {:.1} {:.1} | {:.1} | {} {} {} {}",
                renderer.triangles() as f64 / 1e6,
                middle(&mut all, 0.5),
                middle(&mut all, 0.95),
                middle(&mut cpu, 0.5),
                skins.worn,
                skins.full,
                skins.room,
                skins.soft
            );
            let mut steps: Vec<_> =
                card.into_iter().map(|(step, mut ms)| (middle(&mut ms, 0.5), step)).collect();
            steps.sort_by(|a, b| b.0.total_cmp(&a.0));
            println!(
                "    {}",
                steps.iter().take(8).map(|(ms, s)| format!("{s} {ms:.2}")).collect::<Vec<_>>().join(", ")
            );
            if scale == 1.0 && count > 0 {
                let picture = renderer.draw_picture(&last, 16)?;
                fs::write(format!("{out}/battle-{name}-{detail}.png"), picture.to_png())
                    .map_err(|e| e.to_string())?;
            }
        }
    }
    Ok(())
}
