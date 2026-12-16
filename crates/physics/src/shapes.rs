use crate::{Solid, layer};
use das_math::{Quat, Vec3};
use std::collections::BTreeMap;

/// The solid shapes of imported models, by name. `cargo das import` writes them with `solid=name.solids`, and server and
/// browser both have to read the same text.
///
/// ```text
/// rock
///   from -0.62 0 -0.5 to 0.6 0.81 0.52
///   box at 0 0.4 0 size 1.2 0.8 1
/// ```
///
/// The line with `from` says how large the model itself is, which can be a little more than its boxes.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Shapes {
    solids: BTreeMap<String, Vec<Solid>>,
    bounds: BTreeMap<String, (Vec3, Vec3)>,
}

impl Shapes {
    /// The error says which line is wrong.
    pub fn read(text: &str) -> Result<Self, String> {
        let mut all = BTreeMap::<String, Vec<Solid>>::new();
        let mut bounds = BTreeMap::new();
        let mut name = None;
        for (number, line) in text.lines().enumerate() {
            let number = number + 1;
            let line = line.split('#').next().unwrap_or_default().trim_end();
            if line.is_empty() {
                continue;
            }
            if !line.starts_with(' ') {
                if all.insert(line.to_owned(), Vec::new()).is_some() {
                    return Err(format!("line {number}: there are two shapes called {line}"));
                }
                name = Some(line.to_owned());
                continue;
            }
            let how = || {
                format!("line {number}: \"{}\" should be like: box at 0 0.4 0 size 1.2 0.8 1", line.trim())
            };
            let words: Vec<&str> = line.split_whitespace().collect();
            let three = |words: [&str; 3]| {
                let [x, y, z] = words.map(|word| word.parse::<f32>().ok().filter(|v| v.abs() < 1e4));
                Some(Vec3::new(x?, y?, z?))
            };
            let name = name
                .as_ref()
                .ok_or_else(|| format!("line {number}: say first which shape this belongs to"))?;
            if let ["from", x, y, z, "to", far_x, far_y, far_z] = words[..] {
                let found = three([x, y, z]).zip(three([far_x, far_y, far_z])).ok_or_else(how)?;
                bounds.insert(name.clone(), found);
                continue;
            }
            let ["box", "at", x, y, z, "size", wide, high, deep] = words[..] else { return Err(how()) };
            let (middle, size) = three([x, y, z]).zip(three([wide, high, deep])).ok_or_else(how)?;
            if size.x <= 0.0 || size.y <= 0.0 || size.z <= 0.0 {
                return Err(how());
            }
            let solid = Solid { middle, size, layers: layer::SOLID, ..Solid::default() };
            all.entry(name.clone()).or_default().push(solid);
        }
        Ok(Self { solids: all, bounds })
    }

    /// The lowest and highest corner of the model itself.
    pub fn bounds(&self, name: &str) -> Option<(Vec3, Vec3)> {
        self.bounds.get(name).copied()
    }

    /// The boxes of a shape that stands at `at` in its place, turned, and `size` times as large as it was made. Give them
    /// to the place with `world.list_push`.
    pub fn placed(&self, name: &str, at: Vec3, turn: Quat, size: f32) -> Result<Vec<Solid>, String> {
        let solids = self.solids.get(name).ok_or_else(|| {
            let known: Vec<&str> = self.solids.keys().map(String::as_str).collect();
            format!("there is no solid shape called {name}. There is: {}", known.join(", "))
        })?;
        let place = |solid: &Solid| Solid {
            middle: at
                + if cfg!(fault = "solids_forget_their_turn") {
                    solid.middle
                } else {
                    turn.turn(solid.middle)
                } * size,
            size: solid.size * size,
            turn,
            ..*solid
        };
        Ok(solids.iter().map(place).collect())
    }
}
