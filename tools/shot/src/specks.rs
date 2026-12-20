//! Specks in the air: every ready-made kind, or one.

use crate::{Wish, save};
use das_math::{DVec3, Quat, Vec3};
use das_render::{Air, Eye, Item, Jet, Light, STANDARD_SPECKS, Scene, SpeckKind, material};

/// Draws them half a second after they started, or `time` seconds.
pub fn draw(wish: &Wish, name: &str) -> Result<String, String> {
    let kinds = SpeckKind::read(STANDARD_SPECKS)?;
    let names: Vec<&str> = kinds.iter().map(|kind| kind.name.as_str()).collect();
    let shown: Vec<_> = kinds.iter().filter(|kind| name == "all" || kind.name == name).cloned().collect();
    if shown.is_empty() {
        return Err(format!("there are no specks \"{name}\". There is all, {}", names.join(", ")));
    }
    let mut renderer = wish.renderer(wish.size.0, wish.size.1)?;
    let mut scene = Scene::empty(Eye { turn: Quat::NONE, field_of_view: 0.8, at: DVec3::ZERO });
    scene.air = Air { haze: 0.0, ..Air::default() };
    scene.sky.sun = Vec3::new(-0.5, 0.6, 0.4).direction_or(Vec3::Y);
    scene.wind = Vec3::new(0.8, 0.0, 0.0);
    let stone = |id, at, size| Item {
        id,
        at,
        size,
        color: Vec3::new(0.30, 0.31, 0.33),
        material: material::CONCRETE,
        rounding: 0.02,
        ..Item::default()
    };
    let far = 7.0 * wish.far.unwrap_or(1.0);
    scene.items.push(stone(1, Vec3::new(0.0, -1.7, -far), Vec3::new(40.0, 0.4, 24.0)));
    scene.items.push(stone(2, Vec3::new(0.0, 2.0, -far - 3.0), Vec3::new(40.0, 9.0, 0.4)));
    let across = shown.len() as f32;
    for (i, kind) in shown.into_iter().enumerate() {
        let x = (i as f32 + 0.5 - across / 2.0) * 1.35;
        println!("{}: {}", i + 1, kind.name);
        scene.items.push(stone(10 + i as u64, Vec3::new(x, -1.3, -far), Vec3::new(0.5, 0.4, 0.5)));
        scene.jets.push(Jet {
            id: i as u64 + 1,
            kind,
            at: Vec3::new(x, -0.95, -far),
            way: Vec3::Y,
            moves: Vec3::ZERO,
            pull: Vec3::new(0.0, -9.81, 0.0),
            power: 1.0,
        });
    }
    scene.lights.push(Light {
        id: 1,
        at: Vec3::new(3.0, 1.5, -far + 2.0),
        color: Vec3::new(1.0, 0.8, 0.6),
        strength: 12.0,
        reach: 12.0,
        way: Vec3::Y,
        cone: 7.0,
        shadows: true,
        ..Light::default()
    });
    let time = f64::from(wish.time.unwrap_or(0.5));
    // The light settles first.
    let (quiet, jets) = (24, std::mem::take(&mut scene.jets));
    let pictures = quiet + (time * 60.0).round() as u32;
    let picture = renderer.draw_film(&scene, pictures, |i, scene| {
        scene.seconds = 10.0 + f64::from(i) / 60.0;
        if i == quiet {
            scene.jets.clone_from(&jets);
        }
    })?;
    save(&picture, &wish.name)
}
