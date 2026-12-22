//! Show four tints through the game's instance shader at the natural level of detail.
use das_math::{Quat, Vec3};
use das_render::{Copied, Copies, Eye, Gpu, Item, Look, Pack, Renderer, Scene, wait};
use std::{fs, io::Read as _, sync::Arc};

fn main() -> Result<(), String> {
    let folder = std::env::args().nth(1).ok_or("Pass the picture directory after sides")?;
    let path = "target/glut/nipper.pack";
    let mut file = Vec::new();
    flate2::read::GzDecoder::new(fs::File::open(path).map_err(|e| format!("{path}: {e}"))?)
        .read_to_end(&mut file)
        .map_err(|e| format!("{path}: {e}. Rebuild the pack."))?;
    let pack = Pack::default();
    pack.ask_all();
    pack.more(&file)?;
    let mut renderer =
        Renderer::new(wait(Gpu::without_screen())?, wgpu::TextureFormat::Rgba8UnormSrgb, 384, 1440);
    renderer.wear(Some(Look::named("faded")?));
    while pack.take_one(&mut renderer)? {}
    let kind = pack.kind("nipper").ok_or("No nipper. Rebuild the pack with build.zsh.")?;
    let tints = [
        Vec3::new(0.09, 0.46, 1.0),
        Vec3::new(1.0, 0.12, 0.08),
        Vec3::new(0.03, 0.94, 0.82),
        Vec3::new(1.0, 0.87, 0.02),
    ];
    let kinds = Arc::new(vec![kind]);
    for far in [true, false] {
        let (name, to, offset, yaw) = if far {
            ("sides", Vec3::new(0.0, 0.5, 0.0), Vec3::new(0.0, 0.8, 0.6) * 60.0, 2.28)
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
