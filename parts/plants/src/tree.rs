//! Everything with leaves.
//!
//! A plant grows the same way at every level: first all its branches, then a list of all leaves. Coarser levels leave
//! out branches and most leaves, and make the rest larger, so that as much of the sky is covered as before.

use crate::{
    Plant, Size,
    mesh::{CROWN, Leafy, NEEDLES, PINE, Shape, leaf_skin, skin},
};
use das_math::{Quat, Random, Vec3, cos, sin};

/// The angle that turns one branch away from the one before, as real plants do it.
const GOLDEN: f32 = 2.399_963;

/// One leaf, before anyone decides whether it is drawn.
#[derive(Clone, Copy)]
struct Leaf {
    at: Vec3,
    along: Vec3,
    facing: Vec3,
    size: f32,
    bends: f32,
}

struct Growing<'a> {
    plant: &'a Plant,
    level: u8,
    random: Random,
    shape: Shape,
    leaves: Vec<Leaf>,
    bark: Leafy,
}

/// How many twigs become one at each level, and how much larger that one is on each side. They cover almost as much,
/// because leaves behind others do not count.
const FEWER: [(usize, f32); 3] = [(1, 1.0), (4, 1.85), (18, 3.5)];

impl<'a> Growing<'a> {
    fn new(plant: &'a Plant, form: u32, level: u8) -> Self {
        let bark = skin(plant.bark, 0.92, plant.surface);
        #[cfg(fault = "every_tree_is_the_same")]
        let form = form.min(1);
        let random = Random::for_each_of(0x9_1A47, u64::from(form), plant.kind as u64);
        Self { plant, level, random, shape: Shape::default(), leaves: Vec::new(), bark }
    }

    fn around(&mut self, amount: f32) -> Vec3 {
        let mut part = || self.random.between(-amount, amount);
        Vec3::new(part(), part(), part())
    }

    /// A line that starts in one direction and is drawn towards another.
    fn branch(
        &mut self,
        from: Vec3,
        way: Vec3,
        towards: Vec3,
        length: f32,
        steps: usize,
        wild: f32,
    ) -> Vec<Vec3> {
        let mut line = vec![from];
        let (mut at, mut way) = (from, way);
        for _ in 0..steps {
            way = (way + towards + self.around(wild)).direction_or(way);
            at += way * (length / steps as f32);
            line.push(at);
        }
        line
    }

    fn wood(&mut self, line: &[Vec3], from: f32, to: f32, sides: u32, bends: (f32, f32)) {
        let last = (line.len() - 1).max(1) as f32;
        let thick = |i: usize| from + (to - from) * i as f32 / last;
        let line: Vec<(Vec3, f32)> = line.iter().enumerate().map(|(i, at)| (*at, thick(i))).collect();
        let bark = self.bark;
        self.shape.tube(&line, sides, &bark, |part| bends.0 + (bends.1 - bends.0) * part);
    }

    /// A bunch of leaves around a point.
    fn bunch(&mut self, at: Vec3, way: Vec3, count: usize, wide: f32, bends: f32) {
        for _ in 0..count {
            let off = self.around(wide);
            let along = (way * 0.7 + self.around(0.9)).direction_or(way);
            let facing = (Vec3::Y * 0.7 + self.around(0.7)).direction_or(Vec3::Y);
            let size = self.plant.leaf * self.random.between(0.75, 1.2);
            self.leaves.push(Leaf { at: at + off, along, facing, size, bends });
        }
    }

    /// Draws the leaves, or a few large ones in their place. `middle` is where the crown is, and `half` how large.
    fn finish(mut self, middle: Vec3, wide: f32, many: u8) -> Shape {
        let skin = leaf_skin(self.plant.leaves);
        let (every, larger) = FEWER[usize::from(self.level.min(2))];
        #[cfg(fault = "coarse_plants_are_larger")]
        let larger = larger * (1.0 + 0.5 * f32::from(self.level));
        // Larger twigs have more leaves, so that they do not look like large leaves.
        let leaves = (many * [2, 3, 4][usize::from(self.level.min(2))] / 2).min(NEEDLES - 1);
        let pine = self.plant.kind == crate::Kind::Pine;
        let (leaves, wide_part) = if pine { (NEEDLES + leaves, 0.62) } else { (leaves, 0.78) };
        for (i, leaf) in self.leaves.iter().enumerate() {
            // The same ones at every level, so nothing jumps.
            let mut own = Random::for_each_of(7, i as u64, self.leaves.len() as u64);
            if i % every != 0 {
                continue;
            }
            let out = (leaf.at - middle) * (1.0 / wide.max(0.01));
            // A pine is narrow, so it is light close to its trunk as well.
            let out = if pine { Vec3::new(out.x * 1.6, out.y * 0.3 + 0.2, out.z * 1.6) } else { out };
            let soft = (out + Vec3::Y * 0.35).direction_or(Vec3::Y);
            // Deep inside it is dark, and new leaves at the end of a twig are lighter.
            let deep = out.length().clamp(0.0, 1.0);
            let light = 0.55 + 0.55 * deep * deep;
            let warm = Vec3::new(1.0 + own.between(-0.10, 0.16), 1.0 + own.between(-0.08, 0.08), 1.0);
            let color = skin.color * light;
            let color = Vec3::new(color.x * warm.x, color.y * warm.y, color.z);
            let skin = Leafy { color, bends: leaf.bends, when: own.unit(), leaves, ..skin };
            let size = leaf.size * larger;
            self.shape.twig(leaf.at, leaf.along, leaf.facing, (size, size * wide_part), &skin, soft);
        }
        self.shape
    }
}

/// How thick a trunk is at a height, with roots that spread at the ground.
fn trunk_line(line: &[Vec3], trunk: f32, top: f32) -> Vec<(Vec3, f32)> {
    let last = (line.len() - 1).max(1) as f32;
    let thick = |i: usize| {
        let part = i as f32 / last;
        let roots = if i == 0 {
            1.55
        } else if i == 1 {
            1.08
        } else {
            1.0
        };
        trunk * roots * (1.0 - part * (1.0 - top))
    };
    line.iter().enumerate().map(|(i, at)| (*at, thick(i))).collect()
}

pub fn tree(plant: &Plant, size: Size, form: u32, level: u8) -> Shape {
    let mut tree = Growing::new(plant, form, level);
    let (tall, crown) = (size.tall, size.tall * plant.crown);
    let trunk = if size.trunk > 0.0 { size.trunk } else { tall * 0.03 };
    let start = tall * plant.start;
    let top = tall * 0.86;
    // The foot is under the ground, because the ground is not level there.
    let mut line = vec![-Vec3::Y * (trunk * 2.0 + 0.2), Vec3::Y * (trunk * 1.6)];
    let lean = tree.around(0.05);
    let rest = tree.branch(line[1], Vec3::Y, Vec3::Y * 0.6 + lean, top - line[1].y, 7, 0.13);
    line.extend(&rest[1..]);
    let middle = Vec3::new(rest[5].x, start + (tall - start) * 0.5, rest[5].z);
    let sides = [9, 6, 4, 3][usize::from(level)];
    if level == 3 {
        tree.shape.tube(&trunk_line(&[line[0], line[4], line[7]], trunk, 0.4), 3, &tree.bark, |_| 0.0);
        let half = Vec3::new(crown * 1.02, (tall - start) * 0.56, crown * 1.02);
        let when = tree.random.unit();
        let skin = Leafy { bends: 0.2, when, ..leaf_skin(plant.leaves * 0.80) };
        tree.shape.crown(middle, half, when * 6.0, CROWN + 11, &skin);
        return tree.shape;
    }
    let trunk_sides = trunk_line(&line, trunk, 0.22);
    tree.shape.tube(&trunk_sides, sides, &tree.bark, |part| part * part * 0.10);
    let count = 13;
    let bunches = ((6.0 * plant.full).round() as usize).max(1);
    for i in 0..count {
        let part = (i as f32 + tree.random.between(0.1, 0.9)) / count as f32;
        let height = start + (top - start) * part;
        let slot = ((height - line[1].y) / (top - line[1].y) * 7.0).clamp(0.0, 6.99);
        let from = rest[slot as usize].blend(rest[slot as usize + 1], slot.fract());
        let angle = i as f32 * GOLDEN + tree.random.between(-0.4, 0.4);
        // The lower ones reach out, and the upper ones up.
        let rise = 0.25 + part * 1.1;
        let way = Vec3::new(cos(angle), rise, sin(angle)).direction_or(Vec3::Y);
        let round = (1.0 - (part * 1.7 - 0.55) * (part * 1.7 - 0.55)).max(0.35);
        let length = crown * round * tree.random.between(0.85, 1.15);
        let limb = tree.branch(from, way, Vec3::Y * 0.10, length, 5, 0.22);
        let thick = trunk * (0.42 - part * 0.22);
        if level < 2 {
            tree.wood(&limb, thick, thick * 0.25, sides - 3, (part * 0.1, 0.22));
        }
        for j in 0..6 {
            let along = 0.3 + 0.7 * (j as f32 + 0.6) / 6.0;
            let slot = (along * 5.0).min(4.99);
            let from = limb[slot as usize].blend(limb[slot as usize + 1], slot.fract());
            let ahead = (limb[slot as usize + 1] - limb[slot as usize]).direction_or(way);
            let turn = Quat::around(ahead, j as f32 * GOLDEN + angle);
            let aside = ahead.cross(Vec3::Y).direction_or(Vec3::X);
            let way = (ahead * 0.7 + turn.turn(aside) + Vec3::Y * 0.25).direction_or(ahead);
            let reach = length * 0.42 * (1.15 - along * 0.5);
            let twig = tree.branch(from, way, Vec3::Y * 0.05, reach, 3, 0.3);
            if level == 0 {
                tree.wood(&twig, thick * 0.22, thick * 0.05, 3, (0.2, 0.3));
            }
            for (k, at) in twig.iter().enumerate().skip(1) {
                let bends = 0.24 + 0.08 * k as f32;
                tree.bunch(*at, way, bunches, reach * 0.36 + plant.leaf * 0.3, bends);
            }
        }
    }
    tree.finish(middle, crown.max((tall - start) * 0.5), 5)
}

pub fn pine(plant: &Plant, size: Size, form: u32, level: u8) -> Shape {
    let mut tree = Growing::new(plant, form, level);
    let (tall, crown) = (size.tall, size.tall * plant.crown);
    let trunk = if size.trunk > 0.0 { size.trunk } else { tall * 0.025 };
    let start = tall * plant.start;
    let lean = tree.around(0.02);
    let mut line = vec![-Vec3::Y * (trunk * 2.0 + 0.2), Vec3::Y * (trunk * 1.6)];
    let rest = tree.branch(line[1], Vec3::Y, Vec3::Y + lean, tall * 0.98 - line[1].y, 5, 0.04);
    line.extend(&rest[1..]);
    let middle = Vec3::Y * (start + (tall - start) * 0.4);
    let sides = [8, 5, 4, 3][usize::from(level)];
    let trunk_sides = trunk_line(&line, trunk, 0.06);
    tree.shape.tube(&trunk_sides, sides, &tree.bark, |part| part * part * 0.12);
    if level == 3 {
        let when = tree.random.unit();
        let skin = Leafy { bends: 0.15, when, ..leaf_skin(plant.leaves * 0.80) };
        let half = Vec3::new(crown * 1.05, (tall - start) * 0.52, crown * 1.05);
        tree.shape.crown(Vec3::Y * (start + half.y - tall * 0.02), half, when * 6.0, PINE + 17, &skin);
        return tree.shape;
    }
    let rings = ((tall - start) / (plant.leaf * 0.9).max(tall * 0.04)).clamp(5.0, 22.0) as usize;
    for ring in 0..rings {
        let part = (ring as f32 + 0.35) / rings as f32;
        let height = start + (tall - start) * part;
        let length = crown * (1.05 - part).max(0.08);
        let count = 7;
        for i in 0..count {
            let angle = (i as f32 + ring as f32 * 0.38) / count as f32 * std::f32::consts::TAU
                + tree.random.between(-0.2, 0.2);
            let drop = -0.18 + part * 0.6 + tree.random.between(-0.08, 0.08);
            let way = Vec3::new(cos(angle), drop, sin(angle)).direction_or(Vec3::X);
            let slot = ((height - line[1].y) / (tall * 0.98 - line[1].y) * 5.0).clamp(0.0, 4.99);
            let from = rest[slot as usize].blend(rest[slot as usize + 1], slot.fract());
            let long = length * tree.random.between(0.85, 1.12);
            let limb = tree.branch(from, way, Vec3::Y * 0.07, long, 3, 0.05);
            if level == 0 {
                tree.wood(&limb, trunk * 0.18 * (1.2 - part), trunk * 0.03, 3, (part * 0.1, 0.15));
            }
            // Needles hang down on both sides, like a feather.
            let steps = ((long / (plant.leaf * 0.42)) * plant.full).clamp(2.0, 26.0) as usize;
            for step in 0..steps {
                let along = (step as f32 + 0.5) / steps as f32;
                let slot = (along * 3.0).min(2.99);
                let at = limb[slot as usize].blend(limb[slot as usize + 1], slot.fract());
                let ahead = (limb[slot as usize + 1] - limb[slot as usize]).direction_or(way);
                let aside = ahead.cross(Vec3::Y).direction_or(Vec3::X);
                for side in [-1.0, 1.0] {
                    let needle = (ahead * 0.75 + aside * side * 0.8 - Vec3::Y * 0.28 + tree.around(0.18))
                        .direction_or(ahead);
                    let facing = (Vec3::Y + tree.around(0.35)).direction_or(Vec3::Y);
                    let size = plant.leaf * tree.random.between(0.8, 1.15) * (1.15 - along * 0.45);
                    tree.leaves.push(Leaf { at, along: needle, facing, size, bends: 0.10 + along * 0.12 });
                }
            }
        }
    }
    tree.finish(middle, crown, 15)
}

pub fn bush(plant: &Plant, size: Size, form: u32, level: u8) -> Shape {
    let mut bush = Growing::new(plant, form, level);
    let (tall, wide) = (size.tall, size.tall * plant.crown);
    let middle = Vec3::Y * (tall * 0.45);
    if level == 3 {
        let when = bush.random.unit();
        let skin = Leafy { bends: 0.1, when, ..leaf_skin(plant.leaves * 0.80) };
        bush.shape.crown(
            Vec3::Y * (tall * 0.62),
            Vec3::new(wide * 1.05, tall * 0.72, wide * 1.05),
            when * 6.0,
            CROWN + 8,
            &skin,
        );
        return bush.shape;
    }
    let count = 11;
    for i in 0..count {
        let angle = i as f32 * GOLDEN + bush.random.between(-0.3, 0.3);
        let out = ((i as f32 + 0.5) / count as f32).sqrt() * wide / tall.max(0.01);
        let way = Vec3::new(cos(angle) * out, 1.0, sin(angle) * out).direction_or(Vec3::Y);
        let long = tall * bush.random.between(0.75, 1.0) * (1.0 + out * 0.3);
        let stem = bush.branch(-Vec3::Y * 0.1, way, -Vec3::Y * 0.02, long + 0.1, 4, 0.12);
        if level == 0 {
            bush.wood(&stem, tall * 0.014, tall * 0.004, 3, (0.0, 0.18));
        }
        let leaves = ((9.0 * plant.full).round() as usize).max(1);
        for (k, at) in stem.iter().enumerate().skip(1) {
            bush.bunch(*at, way, leaves, tall * 0.16, 0.04 * k as f32 + 0.03);
        }
    }
    bush.finish(middle, wide.max(tall * 0.55), 5)
}

pub fn fern(plant: &Plant, size: Size, form: u32, level: u8) -> Shape {
    let mut fern = Growing::new(plant, form, level);
    let count = [11, 9, 6, 5][usize::from(level)];
    let steps: usize = [6, 3, 2, 2][usize::from(level)];
    let wide = plant.leaf * [1.0, 1.1, 1.6, 2.0][usize::from(level)];
    let skin = leaf_skin(plant.leaves);
    for i in 0..count {
        let angle = i as f32 * GOLDEN;
        let out = plant.crown * fern.random.between(0.8, 1.2);
        let way = Vec3::new(cos(angle) * out * 0.5, 1.0, sin(angle) * out * 0.5).direction_or(Vec3::Y);
        let towards = Vec3::new(cos(angle) * out, -0.7, sin(angle) * out) * (0.9 / 6.0);
        let long = size.tall * (1.0 + plant.crown * 0.5) * fern.random.between(0.8, 1.1);
        // The same bend at every level, only with fewer points on it.
        let whole = fern.branch(-Vec3::Y * 0.05, way, towards, long, 6, 0.03);
        let line: Vec<Vec3> = whole.into_iter().step_by(6 / steps).collect();
        let aside = way.cross(Vec3::Y).direction_or(Vec3::X);
        let when = fern.random.unit();
        // A strip that is widest near the middle, once for each side of the leaf.
        for side in [1.0, -1.0] {
            let first = fern.shape.points.len() as u32;
            for (k, at) in line.iter().enumerate() {
                let part = k as f32 / steps as f32;
                let half =
                    aside * (wide * 0.5 * (part * (1.0 - part) * 4.0).max(0.04).sqrt() * (1.0 - part * 0.5));
                let ahead = (line[(k + 1).min(steps)] - line[k.saturating_sub(1)]).direction_or(way);
                let up = aside.cross(ahead);
                let up = if up.y < 0.0 { -up } else { up };
                let color = skin.color * (0.5 + part * 0.6);
                for (edge, half) in [(-1.0, -half), (1.0, half)] {
                    let facing = (up * side + aside * edge * 0.35 + Vec3::Y * 0.5).direction_or(Vec3::Y);
                    let (at, bends) = (*at + half, part * part * size.tall.min(1.0) * 0.5);
                    fern.shape.points.push(Leafy { at, facing, color, bends, when, ..skin });
                }
            }
            for k in 0..steps as u32 {
                let i = first + k * 2;
                let quad = if side > 0.0 { [0, 1, 3, 0, 3, 2] } else { [0, 3, 1, 0, 2, 3] };
                fern.shape.order.extend(quad.map(|j| i + j));
            }
        }
    }
    fern.shape
}
