//! Trim on the solid buildings and a treeline beyond the fence.
use das_math::{Quat, Random, Vec3};
use das_plants::{Kind, Plant, Size};
use das_render::{Body, Item, MeshId, Scene, material, named};
use std::sync::Arc;

#[derive(Default)]
pub struct Yard {
    items: Vec<Item>,
    trees: Vec<Body>,
}

impl Yard {
    fn build(&mut self, scene: &mut Scene) {
        let mut random = Random::new(9);
        for (i, kind) in [Kind::Tree, Kind::Pine, Kind::Tree].into_iter().enumerate() {
            let plant = Plant { kind, leaf: 0.24, leaves: Vec3::new(0.16, 0.25, 0.17), ..Plant::default() };
            let shape = plant.grow(Size { tall: 8.0, trunk: 0.22 }, i as u32, 1);
            scene.meshes.push((MeshId::made(i as u32), Some(Arc::new(shape.pack()))));
        }
        for i in 0..68 {
            let side = random.between(-23.0, 23.0);
            let far = random.between(18.0, 30.0);
            let at = match i % 4 {
                0 => Vec3::new(side, 0.0, far),
                1 => Vec3::new(side, 0.0, -far),
                2 => Vec3::new(far, 0.0, side),
                _ => Vec3::new(-far, 0.0, side),
            };
            // Leave a gap in the south-west above the observing pad.
            let height =
                if at.z > 0.0 && at.x < 0.0 { random.between(0.35, 0.62) } else { random.between(0.6, 1.5) };
            self.trees.push(Body {
                id: named("treeline", i),
                mesh: MeshId::made((i % 3) as u32),
                at,
                turn: Quat::around(Vec3::Y, random.between(0.0, std::f32::consts::TAU)),
                scale: Vec3::new(height, height, height),
                ..Body::default()
            });
        }
        let mut trim = |[x, y, z]: [f32; 3], [w, h, d]: [f32; 3], color, material, glow| {
            self.items.push(Item {
                id: named("yard trim", self.items.len() as u64),
                at: Vec3::new(x, y, z),
                size: Vec3::new(w, h, d),
                color,
                material,
                glow,
                ..Item::default()
            });
        };
        let oak = Vec3::new(0.49, 0.32, 0.2);
        let cream = Vec3::new(0.84, 0.76, 0.6);
        let slate = Vec3::new(0.13, 0.17, 0.2);
        let amber = Vec3::new(1.0, 0.61, 0.28);
        let wood = material::WOOD;
        for s in [-1.0, 1.0] {
            for i in -5..=5 {
                let p = i as f32 * 2.46;
                trim([s * 12.51, 0.92, p + 1.55], [0.14, 1.84, 0.14], oak, wood, 0.0);
                trim([p, 0.92, 1.55 + s * 12.47], [0.14, 1.84, 0.14], oak, wood, 0.0);
            }
            for y in [0.25, 1.54] {
                trim([s * 12.52, y, 1.55], [0.07, 0.1, 25.1], oak, wood, 0.0);
                trim([0.0, y, 1.55 + s * 12.47], [25.2, 0.1, 0.07], oak, wood, 0.0);
            }
            for d in [1.02, 2.45] {
                trim([5.925, 1.33, -0.7 + s * d], [0.11, 2.66, 0.13], cream, wood, 0.0);
            }
            for i in 0..12 {
                let y = 0.12 + 0.21 * i as f32;
                trim([5.928, y, -0.7 + s * 1.72], [0.032, 0.028, 1.32], slate, wood, 0.0);
                trim([8.6, y, -0.7 + s * 2.435], [5.05, 0.025, 0.04], oak, wood, 0.0);
            }
            // Frame and hinges of the shed's sliding doors.
            for y in [0.15, 1.9] {
                trim([5.89, y, -0.7 + s * 1.72], [0.07, 0.1, 1.34], cream, wood, 0.0);
                trim([5.84, y, -0.7 + s * 1.19], [0.04, 0.07, 0.34], slate, material::BRUSHED, 0.0);
            }
            for z in [-2.7, 1.3] {
                trim([8.55 + 2.35 * s, 1.35, z], [0.11, 2.6, 0.11], cream, wood, 0.0);
            }
        }
        trim([5.72, 2.72, -0.7], [0.12, 0.18, 5.62], cream, wood, 0.0);
        trim([5.82, 2.26, -0.7], [0.21, 0.1, 0.52], slate, 0, 0.0);
        trim([5.79, 2.18, -0.7], [0.14, 0.08, 0.42], amber, 0, 4.0);
        trim([9.0, 2.61, -0.7], [0.15, 0.03, 2.2], cream, 0, 2.0);
        trim([10.58, 0.83, -0.7], [1.0, 0.055, 3.7], cream, wood, 0.0);
        for z in [-2.0, 0.6] {
            for y in [0.2, 0.47, 0.72] {
                trim([10.1, y, z], [0.055, 0.19, 0.74], slate, wood, 0.0);
                trim([10.055, y, z], [0.06, 0.025, 0.22], cream, material::BRUSHED, 0.0);
            }
        }
        for z in [-1.06, -0.34] {
            trim([10.43, 0.88, z], [0.32, 0.06, 0.07], slate, 0, 0.0);
        }
        // The foam case and its red reading light.
        trim([0.78, 0.93, -2.06], [1.03, 0.025, 0.465], oak, wood, 0.0);
        trim([0.78, 1.17, -2.27], [1.02, 0.5, 0.04], slate, 0, 0.0);
        trim([0.78, 1.42, -2.24], [0.84, 0.025, 0.04], Vec3::new(1.0, 0.13, 0.05), 0, 1.8);
        for x in [-5.8, -3.05, 1.55, 4.25] {
            trim([x, 1.72, -9.97], [1.96, 1.56, 0.1], cream, wood, 0.0);
            for dx in [-0.45, 0.45] {
                for dy in [-0.35, 0.35] {
                    trim([x + dx, 1.72 + dy, -9.9], [0.83, 0.63, 0.05], Vec3::new(0.17, 0.29, 0.38), 0, 0.23);
                }
            }
        }
        trim([-0.75, 1.27, -9.95], [1.48, 2.34, 0.13], oak, wood, 0.0);
        trim([-0.75, 1.77, -9.87], [1.12, 0.9, 0.04], amber, 0, 0.18);
    }

    pub fn draw(&mut self, scene: &mut Scene) {
        if self.items.is_empty() {
            self.build(scene);
        }
        let eye = scene.eye.at.narrow();
        scene.items.extend(self.items.iter().map(|item| Item { at: item.at - eye, ..*item }));
        scene.bodies.extend(self.trees.iter().map(|body| Body { at: body.at - eye, ..body.clone() }));
    }
}
