//! Every material in layers on the same shape: a ball, sharp edges, a groove and a flat top.

use crate::{Wish, save};
use das_math::{Quat, Vec3};
use das_model::{
    Model,
    layers::{Materials, read},
};
use das_render::{Air, Body, Eye, Item, Picture, Scene};

/// The colour that shows a material best. The others are grey.
const COLORS: [(&str, [f32; 3]); 12] = [
    ("hull", [0.62, 0.66, 0.68]),
    ("rusty", [0.30, 0.42, 0.40]),
    ("carpaint", [0.55, 0.03, 0.03]),
    ("skin", [0.78, 0.57, 0.46]),
    ("fabric", [0.20, 0.28, 0.42]),
    ("velvet", [0.35, 0.04, 0.12]),
    ("leather", [0.30, 0.17, 0.09]),
    ("brickwork", [0.55, 0.27, 0.19]),
    ("mossy", [0.42, 0.40, 0.37]),
    ("snowy", [0.36, 0.35, 0.34]),
    ("planks", [0.55, 0.40, 0.26]),
    ("varnished", [0.50, 0.28, 0.13]),
];

/// The materials there are, and the names of those that are wished for: `all`, some names, or a game's own file.
pub fn named(which: &str) -> Result<(Materials, Vec<String>), String> {
    let mut materials = Materials::default();
    let names = if which.ends_with(".materials") {
        let text = std::fs::read_to_string(which).map_err(|error| format!("{which}: {error}"))?;
        materials.add(&text).map_err(|problem| format!("{which}, {problem}"))?;
        read(&text)?.into_iter().map(|(name, _)| name).collect()
    } else if which == "all" {
        materials.iter().map(|(name, _)| name.to_owned()).collect()
    } else {
        which.split(',').map(str::to_owned).collect()
    };
    Ok((materials, names))
}

fn shape(name: &str, materials: &Materials) -> Result<Model, String> {
    let [r, g, b] = COLORS.iter().find(|(own, _)| *own == name).map_or([0.5; 3], |(_, color)| *color);
    let rough = if matches!(name, "carpaint" | "skin") { 0.45 } else { 0.65 };
    let text = format!(
        "fine 0.014\npaint it {r} {g} {b} rough {rough} material {name}\nbone all at 0 0 0\n\
         box all it at 0 0.35 0 size 1.1 0.7 0.8 round 0.02\n\
         cut box all it at 0 0.42 -0.41 size 1.3 0.07 0.1 round 0.01\n\
         ball all it at 0 0.98 0 size 0.72 0.72 0.72 blend 0.06\n"
    );
    Model::read_with(&text, materials)
}

pub fn draw(which: &str, wish: &Wish) -> Result<String, String> {
    let (materials, names) = named(which)?;
    let wide = (names.len() as f32).sqrt().ceil().max(1.0) as usize;
    let high = names.len().div_ceil(wide);
    let mut renderer = wish.renderer(wish.size.0 / wide as u32, wish.size.1 / high as u32)?;
    renderer.set_materials(&materials);
    let mut pictures = Vec::new();
    for name in &names {
        let mesh = renderer.add_mesh(&shape(name, &materials)?.mesh(1.0));
        let eye = Vec3::new(-1.05, 1.35, -1.75) * wish.far.unwrap_or(1.0);
        let turn = Quat::facing(Vec3::new(0.0, 0.62, 0.0) - eye, Vec3::Y);
        let mut scene = Scene::empty(Eye { turn, field_of_view: 0.9, at: eye.wide() });
        scene.air = Air { haze: 0.0, ..Air::default() };
        scene.sky.sun = Vec3::new(-0.75, 0.75, -0.35).direction_or(Vec3::Y);
        let size = Vec3::new(30.0, 0.1, 30.0);
        let color = Vec3::new(0.42, 0.42, 0.43);
        scene.items.push(Item {
            id: 1,
            at: Vec3::new(0.0, -0.05, 0.0) - eye,
            size,
            color,
            ..Item::default()
        });
        scene.bodies.push(Body { id: 2, mesh, at: -eye, ..Body::default() });
        pictures.push(renderer.draw_picture(&scene, 40)?);
        println!("{}: {name}", pictures.len());
    }
    let (w, h) = (pictures[0].width as usize, pictures[0].height as usize);
    let mut pixels = vec![0_u8; w * wide * h * high * 4];
    for (i, picture) in pictures.iter().enumerate() {
        for (y, row) in picture.pixels.chunks(w * 4).enumerate() {
            let at = ((i / wide * h + y) * w * wide + i % wide * w) * 4;
            pixels[at..at + w * 4].copy_from_slice(row);
        }
    }
    let sheet = Picture { width: (w * wide) as u32, height: (h * high) as u32, pixels };
    save(&sheet, &wish.name)
}
