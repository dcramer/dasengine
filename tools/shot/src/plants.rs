//! Pictures of what grows on a ground.

use crate::{Wish, save};
use das_ground::Recipe;
use das_math::{Quat, Vec3, cos, sin};
use das_plants::{LEVELS, Plant, Size};
use das_render::{Copied, Copies, CopyKind, Eye, Gpu, Item, Picture, Renderer, Scene, wait};
use std::sync::Arc;

/// One plant close up, four different ones, its levels next to each other, and a row from near to far.
pub fn draw(path: &str, wish: &Wish) -> Result<String, String> {
    let text = std::fs::read_to_string(path).map_err(|error| format!("{path}: {error}"))?;
    let recipe = Recipe::read(&text).map_err(|problem| format!("{path}, {problem}"))?;
    let plants = Plant::read(&text).map_err(|problem| format!("{path}, {problem}"))?;
    let plant = plants.get(&wish.which).ok_or_else(|| {
        let known: Vec<String> = plants.keys().map(ToString::to_string).collect();
        format!("{path} has no plant {}. Say which= one of {}", wish.which, known.join(", "))
    })?;
    let growth = recipe.growths.iter().find(|growth| growth.number == wish.which);
    let growth =
        growth.ok_or_else(|| format!("{path} has no line grow {}, so its size is unknown", wish.which))?;
    let size = Size { tall: growth.tall, trunk: growth.trunk };

    let (width, height) = (wish.size.0 / 2, wish.size.1 / 2);
    let format = wgpu::TextureFormat::Rgba8UnormSrgb;
    let mut renderer = Renderer::new(wait(Gpu::without_screen())?, format, width, height);
    let mut kinds = Vec::new();
    let (mut wide, mut high) = (0.0_f32, 0.0_f32);
    for form in 0..4 {
        for level in 0..LEVELS {
            let start = std::time::Instant::now();
            let shape = plant.grow(size, form, level);
            let took = start.elapsed().as_secs_f32() * 1000.0;
            let mesh = shape.pack();
            if form == 0 {
                println!("level {level}: {} triangles, {took:.1} ms", mesh.order.len() / 3);
                let across =
                    shape.points.iter().map(|p| (p.at - Vec3::Y * p.at.y).length()).fold(0.0, f32::max);
                let top = shape.points.iter().map(|p| p.at.y).fold(0.0, f32::max);
                (wide, high) = (wide.max(across), high.max(top));
            }
            let id = das_render::MeshId::made(form * 8 + u32::from(level));
            renderer.replace_mesh(id, &mesh);
            kinds.push(CopyKind { levels: vec![(id, 1e6)], reach: mesh.reach, casts: true, sways: 1.0 });
        }
    }
    println!("{:.1} m tall and {:.1} m across", high, wide * 2.0);
    let kinds = Arc::new(kinds);
    let white = Vec3::new(1.0, 1.0, 1.0);
    let copy = |form: u8, level: u8, at: Vec3| {
        Copied::new(form * LEVELS + level, at, Quat::around(Vec3::Y, f32::from(form)), 1.0, white)
    };
    let step = wide * 2.2;
    let row = |of: &dyn Fn(u8) -> (u8, u8)| -> Vec<Copied> {
        (0..4_u8)
            .map(|i| {
                let (form, level) = of(i);
                copy(form, level, Vec3::X * ((f32::from(i) - 1.5) * step))
            })
            .collect()
    };
    let far_row: Vec<Copied> = (0..40_u8)
        .map(|i| {
            let away = 1.4 + f32::from(i / 2) * 1.1;
            let side = if i % 2 == 0 { -1.0 } else { 1.0 } * (0.7 + f32::from(i % 5) * 0.13);
            let far = away * step;
            let level = Plant::distances(size.tall).iter().position(|end| far < *end).unwrap_or(3) as u8;
            copy(i % 4, level, Vec3::new(side * step, 0.0, -far))
        })
        .collect();
    let tall = high.max(wide);
    let views = [
        (vec![copy(0, 0, Vec3::ZERO)], Vec3::new(0.0, tall * 0.42, tall * 1.45), Vec3::Y * (tall * 0.5)),
        (row(&|i| (i, 0)), Vec3::new(0.0, tall * 0.5, step * 2.9), Vec3::Y * (tall * 0.42)),
        (row(&|i| (0, i)), Vec3::new(0.0, tall * 0.5, step * 2.9), Vec3::Y * (tall * 0.42)),
        (far_row, Vec3::new(0.0, (tall * 0.3).max(0.8), 0.0), Vec3::new(0.0, tall * 0.3, -step * 4.0)),
    ];
    let mut pictures = Vec::new();
    for (list, eye, to) in views {
        let turn = Quat::facing(to - eye, Vec3::Y);
        let mut scene = Scene::empty(Eye { turn, field_of_view: 0.9, at: eye.wide() });
        let floor = Vec3::new(400.0, 0.2, 400.0) * tall;
        let color = Vec3::new(0.36, 0.35, 0.26);
        scene.items.push(Item {
            id: 1,
            at: -eye - Vec3::Y * 0.1,
            size: floor,
            color,
            roughness: 0.95,
            ..Item::default()
        });
        let reach = step * 30.0;
        let kinds = kinds.clone();
        scene.copies.push(Copies { id: 2, at: -eye, turn: Quat::NONE, reach, kinds, list: Arc::new(list) });
        let high = wish.sun.to_radians();
        scene.sky.sun = Vec3::new(0.7 * cos(high), sin(high), 0.45 * cos(high)).direction_or(Vec3::Y);
        pictures.push(renderer.draw_picture(&scene, 40)?);
    }
    let four = <[Picture; 4]>::try_from(pictures).map_err(|_| "there should be four pictures")?;
    save(&Picture::sheet(&four), &wish.name)
}
