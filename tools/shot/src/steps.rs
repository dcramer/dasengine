//! Eight moments of one whole stride of a model with two legs, to judge how it walks.

use crate::{Wish, materials, save};
use das_figures::{Act, Build, Figures, Now};
use das_math::{DVec3, Quat, Vec3, cos, sin};
use das_model::Model;
use das_movement::Walker;
use das_place::Spot;
use das_render::{Body, Eye, Item, Picture, Scene};

const TICK: f32 = 1.0 / 120.0;

/// Above from the side, below from the front. `walk` is metres a second and the angle of the way: 0 ahead, 90 to the
/// right, 180 back.
pub fn draw(path: &str, [speed, angle]: [f32; 2], wish: &Wish) -> Result<String, String> {
    let text = std::fs::read_to_string(path).map_err(|error| format!("{path}: {error}"))?;
    let materials = materials::named(wish.materials.as_deref().unwrap_or_default())?.0;
    let model = Model::read_with(&text, &materials).map_err(|problem| format!("{path}, {problem}"))?;
    let build = Build::new(&model)?;
    let mut renderer = wish.renderer(wish.size.0 / 2, wish.size.1 / 2)?;
    renderer.set_materials(&materials);
    let mesh = renderer.add_mesh(&model.mesh(1.0));
    let angle = angle.to_radians();
    let velocity = Vec3::new(sin(angle), 0.0, -cos(angle)) * speed;
    let who = "e5".parse().map_err(|_| "no such entity")?;
    let mut now = Now {
        spot: Spot::default(),
        walker: Walker { velocity, surface: Vec3::Y, ..Walker::default() },
        act: Act::Free,
    };
    let mut figures = Figures::default();
    let mut poses = Vec::new();
    let mut landings = 0;
    let mut stride = Vec::new();
    for _ in 0..(120 * 10) {
        now.spot.at += (velocity * TICK).wide();
        let ground = |from: DVec3, to: DVec3| {
            (from.y >= 0.0 && to.y <= 0.0).then_some((DVec3::new(from.x, 0.0, from.z), Vec3::Y))
        };
        let bones = figures.show(&build, who, &now, TICK, ground);
        landings += figures.steps(who).len();
        figures.forget(TICK);
        // After it has settled, from one step to the one after the next.
        match landings {
            6..=7 => stride.push(bones),
            8 => break,
            _ => poses = vec![bones],
        }
    }
    if stride.len() >= 8 {
        println!(
            "a stride of {:.2} s and {:.2} m",
            stride.len() as f32 * TICK,
            stride.len() as f32 * TICK * speed
        );
        poses = (0..8).map(|i| stride[i * stride.len() / 8].clone()).collect();
    }
    let mut pictures = Vec::new();
    for (side, start) in [(90.0_f32, 0), (90.0, 4), (180.0, 0), (180.0, 4)] {
        let turn = Quat::around(Vec3::Y, -side.to_radians());
        let (step, eye) = (1.75, Vec3::new(0.0, 0.95, 8.0));
        let mut scene = Scene::empty(Eye { turn: Quat::NONE, field_of_view: 0.29, at: eye.wide() });
        scene.items.push(Item {
            id: 1,
            at: Vec3::new(0.0, -0.05, 0.0) - eye,
            size: Vec3::new(60.0, 0.1, 60.0),
            color: Vec3::new(0.42, 0.42, 0.44),
            roughness: 0.95,
            ..Item::default()
        });
        for column in 0..4 {
            let Some(pose) = poses.get(start + column) else { continue };
            let first = scene.bones.len() as u32;
            scene.bones.extend(pose.iter().map(|(turn, shift)| das_render::bone(*turn, *shift)));
            scene.bodies.push(Body {
                id: 10 + column as u64,
                mesh,
                at: Vec3::new((column as f32 - 1.5) * step * 0.62, 0.0, 0.0) - eye,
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
