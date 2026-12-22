//! One picture of several finished models at their finest:
//! `lineup FOLDER OUT.png WIDTHxHEIGHT EYE_X,Y,Z AIM_X,Y,Z DEGREES pack/shape,x,y,z,turn[,side[,take@seconds]] …`
use das_math::{Quat, Vec3};
use das_motion::{Pose, Rig};
use das_render::{Body, Eye, Gpu, Item, Look, Pack, Renderer, Scene, wait};
use std::{collections::BTreeMap, fs, io::Read};

fn numbers(text: &str) -> Result<Vec<f32>, String> {
    text.split([',', 'x']).map(|n| n.parse().map_err(|_| format!("{text}: {n} is no number"))).collect()
}

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [folder, out, size, eye, aim, angle, bodies @ ..] = &args[..] else {
        return Err(
            "Say: FOLDER OUT.png WIDTHxHEIGHT EYE AIM DEGREES pack/shape,x,y,z,turn[,side[,take@seconds]] …"
                .into(),
        );
    };
    let (size, eye, aim) = (numbers(size)?, numbers(eye)?, numbers(aim)?);
    let (eye, aim) = (Vec3::new(eye[0], eye[1], eye[2]), Vec3::new(aim[0], aim[1], aim[2]));
    let gpu = wait(Gpu::without_screen())?;
    let format = wgpu::TextureFormat::Rgba8UnormSrgb;
    let mut renderer = Renderer::new(gpu, format, size[0] as u32, size[1] as u32);
    renderer.wear(Some(Look::named("faded")?));
    let ahead = (aim - eye).direction_or(Vec3::X);
    let turn = Quat::around(Vec3::Y, (-ahead.x).atan2(-ahead.z)) * Quat::around(Vec3::X, ahead.y.asin());
    let field_of_view = angle.parse::<f32>().map_err(|e| e.to_string())?.to_radians();
    let mut scene = Scene::empty(Eye { at: eye.wide(), turn, field_of_view });
    scene.sky.sun = Vec3::new(-0.45, 0.7, 0.6).direction_or(Vec3::Y);
    scene.items.push(Item {
        id: 1,
        at: Vec3::Y * -1.0 - eye,
        size: Vec3::new(1600.0, 2.0, 1600.0),
        color: Vec3::new(0.36, 0.35, 0.3),
        roughness: 0.95,
        ..Item::default()
    });
    let mut packs: BTreeMap<String, Pack> = BTreeMap::new();
    for (number, body) in bodies.iter().enumerate() {
        let parts: Vec<&str> = body.split(',').collect();
        let (file, shape) = parts[0].split_once('/').unwrap_or((parts[0], parts[0]));
        if !packs.contains_key(file) {
            let pack = Pack::default();
            pack.ask_all();
            let mut bytes = Vec::new();
            let packed =
                fs::File::open(format!("{folder}/{file}.pack")).map_err(|e| format!("{file}: {e}"))?;
            flate2::read::GzDecoder::new(packed)
                .read_to_end(&mut bytes)
                .map_err(|e| format!("{file}: {e}"))?;
            pack.more(&bytes)?;
            while pack.take_one(&mut renderer)? {}
            packs.insert(file.to_owned(), pack);
        }
        let pack = &packs[file];
        let place = numbers(&parts[1..5.min(parts.len())].join(","))?;
        let missing = || format!("{file} has no {shape}, only {:?}", pack.names());
        let moving = pack.moving(shape).ok_or_else(missing)?;
        let rig = Rig::of(&moving.bones);
        let pose = match parts.get(6).and_then(|take| take.split_once('@')) {
            Some((name, seconds)) => {
                let take = moving.take(name).ok_or_else(|| format!("{shape} has no take {name}"))?;
                Pose::of_take(
                    &rig,
                    &moving.takes[take],
                    seconds.parse().map_err(|_| format!("{seconds} is no time"))?,
                )
            }
            None => Pose::rest(&rig),
        };
        let first = scene.bones.len() as u32;
        scene.bones.extend(pose.bones(&rig).map(|(q, s)| das_render::bone(q, s)));
        scene.bodies.push(Body {
            id: number as u64 + 10,
            mesh: pack.mesh(shape, 0.0).ok_or_else(missing)?,
            at: Vec3::new(place[0], place[1], place[2]) - eye,
            turn: Quat::around(Vec3::Y, place[3].to_radians()),
            tint: match parts.get(5) {
                Some(&"red") => Vec3::new(0.6, 0.03, 0.02),
                Some(&"teal") => Vec3::new(0.0, 0.42, 0.36),
                Some(&"yellow") => Vec3::new(0.75, 0.42, 0.02),
                _ => Vec3::new(0.02, 0.13, 0.7),
            },
            bones: first..scene.bones.len() as u32,
            ..Body::default()
        });
    }
    // What is near asks for its finest pictures, a few at a time.
    for _ in 0..80 {
        renderer.draw_picture(&scene, 1)?;
        for (material, there) in renderer.wanted_skins().into_iter().take(16) {
            for pack in packs.values() {
                if pack.sharpen(&mut renderer, material, there)? {
                    break;
                }
            }
        }
    }
    let picture = renderer.draw_picture(&scene, 48)?;
    let skins = renderer.count_skins();
    println!(
        "{:.1} million triangles, {} skins, {} too soft",
        renderer.triangles() as f64 / 1e6,
        skins.worn,
        skins.soft
    );
    fs::write(out, picture.to_png()).map_err(|e| e.to_string())
}
