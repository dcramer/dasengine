//! Pictures of imported models.

use crate::{Wish, save};
use das_math::{Quat, Vec3, cos, sin};
use das_motion::{Pose, Rig};
use das_render::{Body, Copied, Copies, CopyKind, Eye, Item, Pack, Picture, Renderer, Scene};
use std::{io::Read as _, sync::Arc};

/// All of a file at once.
pub fn load(path: &str, renderer: &mut Renderer) -> Result<Pack, String> {
    let bytes = std::fs::read(path).map_err(|error| format!("{path}: {error}"))?;
    let mut file = Vec::new();
    flate2::read::GzDecoder::new(&bytes[..])
        .read_to_end(&mut file)
        .map_err(|error| format!("{path}: {error}. Make it again with: cargo das import"))?;
    let pack = Pack::default();
    pack.ask_all();
    pack.more(&file)?;
    while pack.take_one(renderer)? {}
    if pack.is_whole() {
        Ok(pack)
    } else {
        Err(format!("{path} ends too early. Make it again with: cargo das import"))
    }
}

/// A shape from the front, from behind, from as close as a nose, and all of its levels in a row.
pub fn draw(path: &str, wish: &Wish) -> Result<String, String> {
    let parts = if wish.at.is_some() { 1 } else { 2 };
    let mut renderer = wish.renderer(wish.size.0 / parts, wish.size.1 / parts)?;
    let pack = load(path, &mut renderer)?;
    let names = pack.names();
    let name = wish.shape.clone().or(names.first().cloned()).ok_or("there is no shape in it")?;
    let (shape, whole) = pack
        .outline(&name)
        .zip(pack.kind(&name))
        .ok_or_else(|| format!("{path} has no {name}. Say shape= one of {}", names.join(", ")))?;
    println!("{name}, one of {}: {} levels", names.join(", "), shape.errors.len());
    for (level, error) in shape.errors.iter().enumerate() {
        let until = whole.levels.get(level).map_or(0.0, |(_, until)| *until);
        println!("level {level}: {:.1} mm off, up to {until:.0} m away", error * 1000.0);
    }

    let (size, middle) = (shape.high - shape.low, (shape.high + shape.low) * 0.5);
    let far = size.length();
    let alone = |mesh| CopyKind { levels: vec![(mesh, 1e6)], ..whole.clone() };
    if let Some(take) = &wish.take {
        return moments(&mut renderer, &pack, &name, take, wish);
    }
    let kinds: Arc<Vec<CopyKind>> = Arc::new(whole.levels.iter().map(|(mesh, _)| alone(*mesh)).collect());
    let white = Vec3::new(1.0, 1.0, 1.0);
    let one = |level: u8, at: Vec3| Copied::new(level, at, Quat::NONE, 1.0, white);
    let step = size.x.max(size.z) * 1.15;
    let count = kinds.len() as u8;
    let row = (0..count)
        .map(|i| one(i, Vec3::new((f32::from(i) - f32::from(count - 1) * 0.5) * step, 0.0, 0.0)))
        .collect();
    let wide = f32::from(count) * step;
    let nose = middle + Vec3::new(size.x * 0.2, size.y * 0.5 + 0.25, size.z * 0.5 + 0.25);
    let mut views = vec![
        (vec![one(0, Vec3::ZERO)], middle + Vec3::new(0.45, 0.35, 0.8) * (far * 1.15), middle),
        (vec![one(0, Vec3::ZERO)], middle + Vec3::new(-0.7, 0.3, -0.65) * (far * 1.15), middle),
        (vec![one(0, Vec3::ZERO)], nose, middle + Vec3::new(size.x * 0.1, size.y * 0.3, size.z * 0.2)),
        (row, middle + Vec3::new(0.0, wide * 0.25, wide * 0.72), middle),
    ];
    if let Some(at) = wish.at {
        // Close enough to see every seam.
        let level = u8::try_from(wish.level).unwrap_or(u8::MAX).min(count.saturating_sub(1));
        views = vec![(vec![one(level, Vec3::ZERO)], at.narrow(), wish.to.narrow())];
    }
    let mut pictures = Vec::new();
    for (list, eye, to) in views {
        let turn = Quat::facing((to - eye).direction_or(-Vec3::Z), Vec3::Y);
        let mut scene = Scene::empty(Eye { turn, field_of_view: 0.9, at: eye.wide() });
        scene.items.push(Item {
            id: 1,
            at: Vec3::Y * (shape.low.y + size.y * 0.04 - 0.1 * far) - eye,
            size: Vec3::new(400.0, 0.2, 400.0) * far,
            color: Vec3::new(0.36, 0.35, 0.30),
            roughness: 0.95,
            ..Item::default()
        });
        let kinds = kinds.clone();
        scene.copies.push(Copies {
            id: 2,
            at: -eye,
            turn: Quat::NONE,
            reach: wide,
            kinds,
            list: Arc::new(list),
        });
        let high = wish.sun.to_radians();
        scene.sky.sun = Vec3::new(0.7 * cos(high), sin(high), 0.45 * cos(high)).direction_or(Vec3::Y);
        pictures.push(renderer.draw_picture(&scene, 40)?);
    }
    if let ([only], true) = (&pictures[..], wish.at.is_some()) {
        return save(only, &wish.name);
    }
    let four = <[Picture; 4]>::try_from(pictures).map_err(|_| "there should be four pictures")?;
    save(&Picture::sheet(&four), &wish.name)
}

/// Eight moments of a movement next to each other, from the side and from the front.
fn moments(
    renderer: &mut Renderer,
    pack: &Pack,
    name: &str,
    take: &str,
    wish: &Wish,
) -> Result<String, String> {
    let moving = pack.moving(name).unwrap_or_default();
    let names: Vec<&str> = moving.takes.iter().map(|take| take.name.as_str()).collect();
    let number = moving.take(take).ok_or_else(|| match names[..] {
        [] => format!("{name} has no movements"),
        _ => format!("{name} has no {take}. Say take= one of {}", names.join(", ")),
    })?;
    let take = &moving.takes[number];
    println!("{} of {}: {:.2} s, walks {:.2} m/s", take.name, names.join(", "), take.seconds(), take.pace);
    let shape = pack.outline(name).ok_or("the shape is gone")?;
    let mesh = pack.mesh(name, 0.0).ok_or("the shape has no surface")?;
    let rig = Rig::of(&moving.bones);
    let size = shape.high - shape.low;
    let step = size.x.max(size.z) * 1.1;
    let mut pictures = Vec::new();
    // Above from the side, below from the front.
    for (angle, start) in [(90.0_f32, 0), (90.0, 4), (150.0, 0), (150.0, 4)] {
        let turn = Quat::around(Vec3::Y, angle.to_radians());
        let eye = Vec3::new(0.0, size.y * 0.7 + step * 0.4, step * 3.6);
        let to = Vec3::new(0.0, size.y * 0.45, 0.0);
        let look = Quat::facing((to - eye).direction_or(-Vec3::Z), Vec3::Y);
        let mut scene = Scene::empty(Eye { turn: look, field_of_view: 0.65, at: eye.wide() });
        scene.items.push(Item {
            id: 1,
            at: Vec3::new(0.0, -0.1, 0.0) - eye,
            size: Vec3::new(200.0 * step, 0.2, 200.0 * step),
            color: Vec3::new(0.36, 0.35, 0.30),
            roughness: 0.95,
            ..Item::default()
        });
        for column in 0..4 {
            let pose = Pose::of_take(&rig, take, take.seconds() * (start + column) as f32 / 8.0);
            let first = scene.bones.len() as u32;
            scene.bones.extend(pose.bones(&rig).map(|(turn, shift)| das_render::bone(turn, shift)));
            scene.bodies.push(Body {
                id: 10 + column as u64,
                mesh,
                at: Vec3::new((column as f32 - 1.5) * step, 0.0, 0.0) - eye,
                turn,
                bones: first..scene.bones.len() as u32,
                ..Body::default()
            });
        }
        let high = wish.sun.to_radians();
        scene.sky.sun = Vec3::new(0.5 * cos(high), sin(high), 0.8 * cos(high)).direction_or(Vec3::Y);
        pictures.push(renderer.draw_picture(&scene, 40)?);
    }
    let four = <[Picture; 4]>::try_from(pictures).map_err(|_| "there should be four pictures")?;
    save(&Picture::sheet(&four), &wish.name)
}
