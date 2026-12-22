//! Show four tints through the game's instance shader at the natural level of detail.
use das_math::{Quat, Vec3};
use das_render::{Copied, Copies, Eye, Gpu, Item, Look, Pack, Renderer, Scene, wait};
use std::{fs, io::Read as _, sync::Arc};

fn main() -> Result<(), String> {
    let folder = std::env::args().nth(1).ok_or("Pass the picture directory after sides")?;
    let name = std::env::var("GLUT_MODEL").unwrap_or_else(|_| "nipper".into());
    let needler = name == "needler";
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
    let neighbour = if needler { Some(load("nipper", &mut renderer)?) } else { None };
    let mut kinds = vec![kind];
    if let Some(other) = &neighbour {
        kinds.push(other.kind("nipper").ok_or("The nipper pack needs rebuilding.")?);
    }
    let kinds = Arc::new(kinds);
    for i in 0..if needler { 3 } else { 2 } {
        let far = i == 0;
        let family = i == 2;
        let (name, to, offset, yaw) = if far {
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
                    Copied::new(0, Vec3::X * ((i as f32 - 1.5) * 2.75), Quat::around(Vec3::Y, yaw), 1.0, tint)
                })
                .collect()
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
            reach: 7.0,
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
