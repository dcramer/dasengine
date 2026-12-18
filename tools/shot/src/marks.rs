//! Every kind of mark on a wall with a step in it, in low sun.

use crate::{Wish, save};
use das_math::{DVec3, Quat, Vec3};
use das_render::{Air, Eye, Item, Mark, MarkKind, Scene, material};

const PAINT: Vec3 = Vec3::new(0.85, 0.62, 0.08);

/// In rows of five, from the top left.
const ALL: [(&str, MarkKind, Vec3); 11] = [
    ("hole", MarkKind::Hole, Vec3::new(0.32, 0.31, 0.29)),
    ("soot", MarkKind::Soot, Vec3::new(0.05, 0.05, 0.05)),
    ("wet", MarkKind::Wet, Vec3::new(0.35, 0.02, 0.02)),
    ("crack", MarkKind::Crack, Vec3::new(0.2, 0.2, 0.2)),
    ("leak", MarkKind::Leak, Vec3::new(0.30, 0.17, 0.08)),
    ("track", MarkKind::Track, Vec3::new(0.16, 0.12, 0.09)),
    ("stripes", MarkKind::Stripes, PAINT),
    ("arrow", MarkKind::Arrow, PAINT),
    ("ring", MarkKind::Ring, PAINT),
    ("cross", MarkKind::Cross, PAINT),
    ("burnt", MarkKind::Burnt, Vec3::new(0.02, 0.02, 0.02)),
];

pub fn draw(wish: &Wish) -> Result<String, String> {
    let mut renderer = wish.renderer(wish.size.0, wish.size.1)?;
    let mut scene = Scene::empty(Eye { turn: Quat::NONE, field_of_view: 0.75, at: DVec3::ZERO });
    scene.air = Air { haze: 0.0, ..Air::default() };
    scene.sky.sun = Vec3::new(-0.8, 0.45, 0.35).direction_or(Vec3::Y);
    let far = 2.4 * wish.far.unwrap_or(1.0);
    let wall = |id, at, size| Item {
        id,
        at,
        size,
        color: Vec3::new(0.62, 0.62, 0.62),
        material: material::CONCRETE,
        rounding: 0.01,
        ..Item::default()
    };
    // The lower row lies over a step.
    scene.items.push(wall(1, Vec3::new(0.0, 0.0, -far - 0.2), Vec3::new(12.0, 8.0, 0.4)));
    scene.items.push(wall(2, Vec3::new(0.0, -2.42, -far + 0.02), Vec3::new(12.0, 4.0, 0.12)));
    for (i, (name, kind, color)) in ALL.into_iter().enumerate() {
        let (column, row) = ((i % 5) as f32 - 2.0, (i / 5) as f32);
        println!("{}: {name}", i + 1);
        scene.marks.push(Mark {
            kind,
            at: Vec3::new(column * 0.62, 0.42 - row * 0.84, -far),
            way: Vec3::Z,
            size: [0.27, 0.34],
            deep: 0.2,
            color,
            alpha: 1.0,
            seed: i as f32 * 3.7 + 1.0,
            ..Mark::default()
        });
    }
    save(&renderer.draw_picture(&scene, 40)?, &wish.name)
}
