//! Stones: a ball that was knocked about.

use crate::{
    Plant, Size,
    mesh::{Leafy, Shape, skin},
};
use das_math::{Random, Vec3};

pub fn stone(plant: &Plant, size: Size, form: u32, level: u8) -> Shape {
    let mut random = Random::for_each_of(0x57_0E, u64::from(form), 3);
    let steps = [14, 8, 4, 2][usize::from(level)];
    let radius = if size.trunk > 0.0 { size.trunk } else { size.tall * 0.6 };
    // It lies on the ground, and most of what breaks a stone is flat.
    let cuts: Vec<(Vec3, f32)> = (0..9)
        .map(|_| {
            let mut part = || random.between(-1.0, 1.0);
            (Vec3::new(part(), part() * 0.7, part()).direction_or(Vec3::Y), random.between(0.62, 0.92))
        })
        .collect();
    let waves: Vec<(Vec3, f32, f32)> = (0..10)
        .map(|i| {
            let fast = 1.5 + i as f32 * 1.1;
            let mut part = || random.between(-1.0, 1.0);
            let way = Vec3::new(part(), part(), part()).direction_or(Vec3::X) * fast;
            (way, random.between(0.0, std::f32::consts::TAU), 0.11 / fast)
        })
        .collect();
    let half = Vec3::new(
        radius * random.between(0.85, 1.05),
        size.tall.max(radius * 0.5) * 0.62,
        radius * random.between(0.8, 1.0),
    );
    let sink = -size.tall * 0.02;
    let surface = |way: Vec3| {
        // Soft edges between the flat sides: the nearest plane counts most.
        let mut far = 1.0_f32;
        for (cut, at) in &cuts {
            let toward = way.dot(*cut);
            if toward > 0.05 {
                let there = at / toward;
                let mix = (0.5 + 0.5 * (there - far) / 0.09).clamp(0.0, 1.0);
                far = there + (far - there) * mix - 0.09 * mix * (1.0 - mix);
            }
        }
        for (wave, when, high) in &waves {
            far += das_math::sin(way.dot(*wave) + when) * high;
        }
        Vec3::new(way.x * half.x, way.y * half.y + size.tall * 0.38 + sink, way.z * half.z) * 1.0
            + Vec3::new(way.x * half.x, way.y * half.y, way.z * half.z) * (far - 1.0)
    };
    let skin = skin(plant.bark, 0.86, plant.surface);
    let mut shape = Shape::default();
    for out in [Vec3::X, -Vec3::X, Vec3::Y, -Vec3::Y, Vec3::Z, -Vec3::Z] {
        let side = if out.y.abs() > 0.5 { Vec3::Z } else { Vec3::Y };
        let across = side.cross(out);
        let first = shape.points.len() as u32;
        let at = |i: f32, j: f32| {
            let part = |x: f32| das_math::tan((x / steps as f32 * 2.0 - 1.0) * std::f32::consts::FRAC_PI_4);
            surface((out + across * part(i) + side * part(j)).direction_or(out))
        };
        for j in 0..=steps {
            for i in 0..=steps {
                let (i, j) = (i as f32, j as f32);
                let here = at(i, j);
                let step = 0.35;
                let facing = (at(i + step, j) - at(i - step, j)).cross(at(i, j + step) - at(i, j - step));
                let facing = facing.direction_or(out);
                // Dirt has washed down to the ground.
                let low = (here.y / size.tall.max(0.01)).clamp(0.0, 1.0);
                let color = skin.color * (0.72 + 0.28 * low);
                shape.points.push(Leafy { at: here, facing, color, ..skin });
            }
        }
        for j in 0..steps {
            for i in 0..steps {
                let at = first + j * (steps + 1) + i;
                let (a, b, c, d) = (at, at + 1, at + steps + 2, at + steps + 1);
                shape.order.extend([a, b, c, a, c, d]);
            }
        }
    }
    shape
}
