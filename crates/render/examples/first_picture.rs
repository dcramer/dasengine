//! Draws a test scene to a PNG file: `cargo run -p das_render --example first_picture -- out.png`

use das_math::{Quat, Vec3};
use das_render::{Eye, Gpu, Item, Light, Renderer, Scene, material, wait};

fn main() -> Result<(), String> {
    let path = std::env::args().nth(1).unwrap_or("target/first_picture.png".to_owned());
    let mut renderer =
        Renderer::new(wait(Gpu::without_screen())?, wgpu::TextureFormat::Rgba8UnormSrgb, 1280, 720);
    let eye = Vec3::new(0.0, 2.2, 7.0);
    let item = |x: f32, y: f32, z: f32, size: [f32; 3], rounding, color: [f32; 3], material| Item {
        id: (x * 100.0) as i64 as u64,
        at: Vec3::new(x, y, z) - eye,
        size: Vec3::from_array(size),
        rounding,
        color: Vec3::from_array(color),
        roughness: 0.5,
        material,
        ..Item::default()
    };
    // Every surface on a block, a ball and the wall behind them.
    let mut items = vec![item(0.0, -0.5, 0.0, [40.0, 1.0, 40.0], 0.0, [0.45, 0.46, 0.48], material::PLATES)];
    for kind in 1..=material::COUNT {
        let x = (kind as f32 - 6.5) * 1.15;
        let color = if kind == material::FLESH { [0.6, 0.25, 0.22] } else { [0.62, 0.6, 0.55] };
        items.push(item(x, 0.5, 0.0, [1.0, 1.0, 1.0], 0.04, color, kind));
        items.push(item(x + 0.01, 1.5, 0.0, [0.9, 0.9, 0.9], 0.45, color, kind));
        items.push(item(x + 0.02, 2.0, -2.0, [1.15, 4.0, 0.3], 0.0, color, kind));
    }
    items.push(item(0.03, 4.1, 0.0, [16.0, 0.2, 10.0], 0.0, [0.5, 0.5, 0.5], material::CONCRETE));
    let lights = (0..3)
        .map(|i| Light {
            id: 100 + i,
            at: Vec3::new(i as f32 * 5.0 - 5.0, 3.4, 2.0) - eye,
            color: [Vec3::new(1.0, 0.75, 0.5), Vec3::new(1.0, 1.0, 1.0), Vec3::new(0.5, 0.75, 1.0)]
                [i as usize],
            strength: 14.0,
            reach: 12.0,
            ..Light::default()
        })
        .collect();
    let eye = Eye { turn: Quat::around(Vec3::X, -0.12), field_of_view: 1.0, at: eye.wide() };
    let mut scene = Scene { items, lights, ..Scene::empty(eye) };
    (scene.sky.sun_strength, scene.sky.strength) = (0.0, 0.02);
    let start = std::time::Instant::now();
    let picture = renderer.draw_picture(&scene, 40)?;
    println!("41 pictures in {:.1} s", start.elapsed().as_secs_f32());
    renderer.times().iter().for_each(|(name, times)| println!("{name}: {:.1} ms", times[times.len() / 2]));
    std::fs::write(&path, picture.to_png()).map_err(|error| format!("cannot write {path}: {error}"))?;
    println!("{path}");
    Ok(())
}
