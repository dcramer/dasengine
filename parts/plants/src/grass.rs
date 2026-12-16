//! Blades of grass.

use crate::mesh::{Leafy, Shape, leaf_skin};
use das_math::{Random, Vec3, cos, sin};

/// Grass on one kind of ground.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Blades {
    /// As the eye sees them, from 0 to 1.
    pub color: Vec3,
    /// Metres.
    pub tall: f32,
    /// How many there are on a square metre, close by.
    pub thick: f32,
}

impl Blades {
    /// Adds one blade. `finer` is 0 for one that somebody stands in front of, and 1 for one further away, which is wider
    /// and simpler. It is gone `ends` metres from the eye.
    pub fn add(&self, shape: &mut Shape, foot: Vec3, up: Vec3, finer: u8, ends: f32, random: &mut Random) {
        let angle = random.between(0.0, std::f32::consts::TAU);
        let side = up.cross(Vec3::new(0.31, 0.27, 0.91)).direction_or(Vec3::X);
        let side = side * cos(angle) + up.cross(side) * sin(angle);
        let ahead = side.cross(up);
        let tall = self.tall * random.between(0.55, 1.25);
        let lean = random.between(0.1, 0.65);
        let wide = if finer == 0 { 0.009 } else { 0.024 } * (0.6 + self.tall);
        let when = random.unit();
        let dry = random.unit();
        let tone = random.between(0.8, 1.2);
        let color =
            Vec3::new(self.color.x * (0.9 + dry * 0.35), self.color.y, self.color.z * (1.0 - dry * 0.3))
                * tone;
        let skin = Leafy { when, ends, ..leaf_skin(color) };
        let curve =
            |part: f32| up * (tall * part * (1.0 - lean * 0.35 * part)) + ahead * (tall * lean * part * part);
        // Lit almost like the ground it stands on, or every blade would flicker.
        let shines = |edge: f32| (up * 0.8 + ahead * 0.25 + side * (edge * 0.35)).direction_or(up);
        let steps: &[f32] = if finer == 0 { &[0.0, 0.45, 0.8] } else { &[0.0] };
        for front in [true, false] {
            let first = shape.points.len() as u32;
            for part in steps {
                let half = side * (wide * (1.0 - part * 0.55));
                let color = color * (0.35 + 0.75 * part);
                let (bends, over) = (part * part * tall, tall * part);
                for (edge, half) in [(-1.0, -half), (1.0, half)] {
                    let at = foot + curve(*part) + half;
                    shape.points.push(Leafy { at, facing: shines(edge), color, bends, over, ..skin });
                }
            }
            let tip = Leafy {
                at: foot + curve(1.0),
                facing: shines(0.0),
                color: color * 1.15,
                bends: tall,
                over: tall,
                ..skin
            };
            shape.points.push(tip);
            let last = steps.len() as u32 - 1;
            let mut add = |triangle: [u32; 3]| {
                let [a, b, c] = triangle.map(|i| first + i);
                shape.order.extend(if front { [a, b, c] } else { [a, c, b] });
            };
            for k in 0..last {
                add([k * 2, k * 2 + 1, k * 2 + 3]);
                add([k * 2, k * 2 + 3, k * 2 + 2]);
            }
            add([last * 2, last * 2 + 1, last * 2 + 2]);
        }
    }
}
