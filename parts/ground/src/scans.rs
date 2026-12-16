//! The real shape of imported models that grow, so that people climb the stone that they see.

use crate::Growth;
use das_entity::{Derived, World};
use das_math::{Quat, Vec3, powf};
use das_physics::Shapes;
use std::{collections::BTreeMap, sync::Arc};

/// What grows comes in so many looks. [`Grown::form`](crate::Grown::form) chooses one of them.
pub const FORMS: u32 = 4;

/// Makes an imported model as large as its growth, and puts its foot on the ground. For its picture and for what people
/// bump into, so that both are the same.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fit {
    pub size: f32,
    /// Its foot, in its own metres.
    pub foot: Vec3,
    pub turn: Quat,
}

impl Fit {
    /// `low` and `high` are the corners of the model.
    pub fn new(growth: &Growth, low: Vec3, high: Vec3) -> Self {
        let size = (high - low).max(Vec3::new(0.001, 0.001, 0.001));
        let middle = (high + low) * 0.5;
        let (scale, sunk, turn) = if growth.long > 0.0 {
            // What lies down points along x.
            let turn =
                if size.z > size.x { Quat::around(Vec3::Y, std::f32::consts::FRAC_PI_2) } else { Quat::NONE };
            (growth.long / size.x.max(size.z), 0.15, turn)
        } else if growth.is_solid() {
            // Takes up as much room as a post with that trunk.
            let room = growth.trunk * growth.trunk * 4.0 * growth.tall;
            (powf(room / (size.x * size.y * size.z), 1.0 / 3.0), 0.2, Quat::NONE)
        } else {
            (growth.tall / size.y, 0.03, Quat::NONE)
        };
        Self { size: scale, foot: Vec3::new(middle.x, low.y + size.y * sunk, middle.z), turn }
    }
}

/// Which of the things that grow are imported models, and how those are shaped. Give it to the world where the game
/// registers its components, on both sides. Without it people bump into round posts.
#[derive(Debug, Default)]
pub struct Scans {
    shapes: Shapes,
    /// By the kind of the land, and the number of what grows.
    names: BTreeMap<(u16, u16), Vec<String>>,
}

impl Derived for Scans {
    fn refresh(&mut self, _: &World) {}
}

impl Scans {
    /// `recipes` are the texts of all lands, with lines such as `import 5 boulder stone`. `solids` is what
    /// `cargo das import` wrote with `solid=`.
    pub fn read(recipes: &[&str], solids: &str) -> Result<Self, String> {
        let shapes = Shapes::read(solids)?;
        let mut names = BTreeMap::new();
        for recipe in recipes {
            let lines = || recipe.lines().map(|line| line.split("//").next().unwrap_or_default());
            let kind = lines().find_map(|line| line.trim().strip_prefix("kind ")?.trim().parse().ok());
            for line in lines() {
                let mut words = line.split_whitespace();
                if words.next() != Some("import") {
                    continue;
                }
                let number = words.next().and_then(|word| word.parse().ok());
                let number = number.ok_or_else(|| format!("\"{line}\" needs the number of what grows"))?;
                let is_name = |word: &&str| *word != "color" && word.parse::<f32>().is_err();
                let known: Vec<String> = words.filter(is_name).map(str::to_owned).collect();
                names.insert((kind.unwrap_or(0), number), known);
            }
        }
        Ok(Self { shapes, names })
    }

    /// For each look of a growth its shape, if there is one.
    pub(crate) fn of(&self, kind: u16, growth: &Growth) -> [Option<Arc<Scan>>; FORMS as usize] {
        let names = self.names.get(&(kind, growth.number)).filter(|names| !names.is_empty());
        std::array::from_fn(|form| {
            let names = names.filter(|_| growth.is_solid())?;
            Scan::new(growth, &self.shapes, &names[form % names.len()]).map(Arc::new)
        })
    }
}

/// One model, as large as its growth is at size 1.
#[derive(Debug)]
pub(crate) struct Scan {
    /// The middle of each box and half its size, seen from the foot.
    boxes: Vec<[Vec3; 2]>,
    turn: Quat,
    /// A ball around all of them.
    heart: Vec3,
    radius: f32,
    /// How far it reaches from its foot, to the side and upwards.
    pub wide: f32,
    pub tall: f32,
}

impl Scan {
    fn new(growth: &Growth, shapes: &Shapes, name: &str) -> Option<Self> {
        let (low, high) = shapes.bounds(name)?;
        let fit = Fit::new(growth, low, high);
        let solids = shapes.placed(name, -fit.foot * fit.size, Quat::NONE, fit.size).ok()?;
        let boxes: Vec<[Vec3; 2]> = solids.iter().map(|solid| [solid.middle, solid.size * 0.5]).collect();
        let low = boxes.iter().map(|[middle, half]| *middle - *half).reduce(Vec3::min)?;
        let high = boxes.iter().map(|[middle, half]| *middle + *half).reduce(Vec3::max)?;
        let side = low.abs().max(high.abs());
        let (heart, radius) = ((low + high) * 0.5, (high - low).length() * 0.5);
        let wide = (side.x * side.x + side.z * side.z).sqrt();
        Some(Self { boxes, turn: fit.turn, heart, radius, wide, tall: high.y.max(0.0) })
    }

    pub fn turn(&self) -> Quat {
        self.turn
    }

    /// Metres from it, and the way out. Exact within `exact` metres, and further away never too much.
    pub fn distance(&self, at: Vec3, exact: f32) -> (f32, Vec3) {
        let off = at - self.heart;
        let around = off.length() - self.radius;
        if around > exact {
            return (around, off.direction_or(Vec3::Y));
        }
        let mut best = (f32::MAX, Vec3::Y);
        for [middle, half] in &self.boxes {
            let v = at - *middle;
            let over = v.abs() - *half;
            let out = over.max(Vec3::ZERO);
            let far = out.length();
            let deep = over.x.max(over.y).max(over.z);
            let signed = if far > 0.0 { far } else { deep };
            if signed >= best.0 {
                continue;
            }
            let way = if far > 0.0 {
                out * (1.0 / far)
            } else if deep == over.y {
                Vec3::Y
            } else if deep == over.x {
                Vec3::X
            } else {
                Vec3::Z
            };
            let sided = |way: f32, v: f32| if v < 0.0 { -way } else { way };
            best = (signed, Vec3::new(sided(way.x, v.x), sided(way.y, v.y), sided(way.z, v.z)));
        }
        best
    }
}
