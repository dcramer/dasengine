//! Materials in layers: a pattern, and what age and weather do to it. They are text, so that anyone can add one.

use crate::material;
use das_math::Vec3;

/// The number of the first of these. Smaller ones are patterns alone.
pub const FIRST: u32 = 22;
/// No more than this many fit before the skins of imported models begin.
pub const MOST: usize = 42;

/// One layer over the pattern: how much of it there is, and how it looks.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Layer {
    pub amount: f32,
    pub color: Vec3,
    pub roughness: f32,
    pub metal: f32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Layered {
    /// See [`material`].
    pub pattern: u32,
    /// Edges rub off, and this shows.
    pub worn: Layer,
    /// Gathers in hollows.
    pub dirt: Layer,
    /// Lies on what faces up, and has a pattern of its own.
    pub top: Layer,
    pub top_pattern: u32,
    /// Metres that the pattern really goes in.
    pub deep: f32,
    /// Clear lacquer over all of it.
    pub coat: f32,
    /// Fine hairs that catch light at the rim.
    pub sheen: f32,
    /// How much light goes in and comes out red.
    pub soft: f32,
}

/// The engine's materials in layers, and those that a game adds to them.
#[derive(Clone, Debug, PartialEq)]
pub struct Materials {
    all: Vec<(String, Layered)>,
    /// What was added, as text, so that another thread can have the same.
    added: String,
}

impl Default for Materials {
    fn default() -> Self {
        Self { all: standard().to_vec(), added: String::new() }
    }
}

impl Materials {
    /// Adds a game's own, written like `materials/standard.materials`. One with the name of an engine's material
    /// takes its place.
    ///
    /// # Errors
    /// If a line means nothing, or if there are too many. It says which line, and what it could be.
    pub fn add(&mut self, text: &str) -> Result<(), String> {
        let mut all = self.all.clone();
        for (name, one) in read(text)? {
            match all.iter_mut().find(|(other, _)| *other == name) {
                Some((_, old)) => *old = one,
                None => all.push((name, one)),
            }
        }
        if all.len() > MOST {
            let own = MOST - standard().len();
            return Err(format!("only {MOST} materials fit, and {own} of them can be a game's own"));
        }
        self.all = all;
        self.added.push_str(text);
        self.added.push('\n');
        Ok(())
    }

    /// Everything that was added, for [`add`](Self::add) somewhere else.
    pub fn added(&self) -> &str {
        &self.added
    }

    /// In the order of their numbers. The first has the number [`FIRST`].
    pub fn iter(&self) -> impl Iterator<Item = (&str, &Layered)> {
        self.all.iter().map(|(name, one)| (name.as_str(), one))
    }

    /// The number of a material: a pattern, or one in layers.
    ///
    /// # Errors
    /// If there is none with this name. It says which there are.
    pub fn number(&self, name: &str) -> Result<u32, String> {
        let patterns = (0..).zip(material::NAMES.iter().copied());
        let all = patterns.chain((FIRST..).zip(self.iter().map(|(name, _)| name)));
        let all: Vec<(u32, &str)> = all.collect();
        if let Some((number, _)) = all.iter().find(|(_, other)| *other == name) {
            return Ok(*number);
        }
        let names: Vec<_> = all.into_iter().map(|(_, name)| name).collect();
        Err(format!("there is no material \"{name}\". There is: {}", names.join(", ")))
    }
}

fn pattern(name: &str) -> Result<u32, String> {
    let found = material::NAMES.iter().position(|known| *known == name && name != "leaf");
    let number = found
        .ok_or_else(|| format!("there is no pattern \"{name}\". There is: {}", material::NAMES.join(", ")));
    number.map(|number| number as u32)
}

/// Reads a file of materials. `materials/standard.materials` is one, and explains itself.
///
/// # Errors
/// If a line means nothing. It says which, and what it could be.
pub fn read(text: &str) -> Result<Vec<(String, Layered)>, String> {
    let mut all: Vec<(String, Layered)> = Vec::new();
    for (i, line) in text.lines().enumerate() {
        let line = line.split('#').next().unwrap_or_default().trim();
        let words: Vec<&str> = line.split_whitespace().collect();
        let wrong = |what: String| format!("line {}: {what}\n  {line}", i + 1);
        match words[..] {
            [] => {}
            ["material", name, "on", on] => {
                if all.iter().any(|(other, _)| other == name) || material::NAMES.contains(&name) {
                    return Err(wrong(format!("there is a \"{name}\" already")));
                }
                if all.len() == MOST {
                    return Err(wrong(format!("only {MOST} materials fit")));
                }
                all.push((
                    name.to_owned(),
                    Layered { pattern: pattern(on).map_err(wrong)?, ..Layered::default() },
                ));
            }
            ["material", ..] => return Err(wrong("write: material NAME on PATTERN".to_owned())),
            _ => {
                let Some((_, last)) = all.last_mut() else {
                    return Err(wrong("first comes a line such as: material hull on worn".to_owned()));
                };
                last.set(&words).map_err(wrong)?;
            }
        }
    }
    Ok(all)
}

impl Layered {
    fn set(&mut self, words: &[&str]) -> Result<(), String> {
        match *words {
            ["worn", amount, ref rest @ ..] => self.worn = layer("worn", amount, rest)?,
            ["dirt", amount, ref rest @ ..] => self.dirt = layer("dirt", amount, rest)?,
            ["top", name, amount, ref rest @ ..] => {
                (self.top_pattern, self.top) = (pattern(name)?, layer("top", amount, rest)?);
            }
            ["deep", metres] => self.deep = one("deep", metres, 0.1)?,
            ["coat", amount] => self.coat = one("coat", amount, 1.0)?,
            ["sheen", amount] => self.sheen = one("sheen", amount, 1.0)?,
            ["soft", amount] => self.soft = one("soft", amount, 1.0)?,
            _ => {
                return Err(
                    "a line starts with worn, dirt, top, deep, coat, sheen or soft, and a number".to_owned()
                );
            }
        }
        Ok(())
    }
}

fn one(key: &str, word: &str, most: f32) -> Result<f32, String> {
    let number = word.parse().ok().filter(|number| (0.0..=most).contains(number));
    number.ok_or_else(|| format!("after \"{key}\" comes a number from 0 to {most}, and not \"{word}\""))
}

fn layer(key: &str, amount: &str, words: &[&str]) -> Result<Layer, String> {
    let mut layer = Layer { amount: one(key, amount, 1.0)?, roughness: 0.8, ..Layer::default() };
    let mut colored = false;
    let mut rest = words;
    while !rest.is_empty() {
        rest = match *rest {
            ["color", r, g, b, ref rest @ ..] => {
                let part = |word| one("color", word, 1.0);
                (layer.color, colored) = (Vec3::new(part(r)?, part(g)?, part(b)?), true);
                rest
            }
            ["rough", n, ref rest @ ..] => {
                layer.roughness = one("rough", n, 1.0)?;
                rest
            }
            ["metal", n, ref rest @ ..] if key == "worn" => {
                layer.metal = one("metal", n, 1.0)?;
                rest
            }
            _ => {
                return Err(format!(
                    "\"{}\" does nothing here. After the amount comes: color r g b, rough n",
                    rest[0]
                ));
            }
        };
    }
    if colored { Ok(layer) } else { Err(format!("\"{key}\" needs a color and three numbers from 0 to 1")) }
}

/// The materials that come with the engine. The first has the number [`FIRST`].
pub fn standard() -> &'static [(String, Layered)] {
    static ALL: std::sync::OnceLock<Vec<(String, Layered)>> = std::sync::OnceLock::new();
    ALL.get_or_init(|| {
        read(include_str!("../materials/standard.materials"))
            .expect("a test reads the engine's own materials")
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn materials_are_read_and_mistakes_are_explained() {
        assert!(standard().len() >= 12);
        let own = Materials::default();
        assert_eq!(own.number("plain"), Ok(0));
        assert_eq!(own.number(&standard()[1].0), Ok(FIRST + 1));
        assert!(own.number("hul").unwrap_err().contains("hull"));
        let all = read("material a on rock # one\n top snow 0.5 color 1 1 1\n deep 0.02").unwrap();
        assert_eq!((all[0].1.pattern, all[0].1.top_pattern), (material::ROCK, material::SNOW));
        assert_eq!((all[0].1.top.amount, all[0].1.deep), (0.5, 0.02));
        for (text, says) in [
            ("worn 1", "line 1: first comes"),
            ("material a", "material NAME on PATTERN"),
            ("material a on rok", "no pattern \"rok\""),
            ("material rock on rock", "a \"rock\" already"),
            ("material a on rock\nworn 0.5", "line 2: \"worn\" needs a color"),
            ("material a on rock\nworn 2 color 1 1 1", "from 0 to 1"),
            ("material a on rock\ndirt 1 color 1 1 1 metal 1", "\"metal\" does nothing here"),
            ("material a on rock\nshiny 1", "worn, dirt, top"),
        ] {
            let problem = read(text).unwrap_err();
            assert!(problem.contains(says), "{text}: {problem}");
        }
    }

    #[test]
    fn a_game_adds_its_own_materials() {
        let mut own = Materials::default();
        let before = own.iter().count() as u32;
        own.add("material bone on rock\n soft 0.4\nmaterial hull on brick\n coat 1").unwrap();
        assert_eq!(own.number("bone"), Ok(FIRST + before));
        let hull = own.number("hull").unwrap();
        assert_eq!(Ok(hull), Materials::default().number("hull"), "what was there keeps its number");
        assert_eq!(own.iter().nth((hull - FIRST) as usize).unwrap().1.pattern, material::BRICK);
        // Another thread that is told the same has the same.
        let mut other = Materials::default();
        other.add(own.added()).unwrap();
        assert_eq!(own.iter().collect::<Vec<_>>(), other.iter().collect::<Vec<_>>());
        // A mistake changes nothing.
        let kept = own.clone();
        assert!(own.add("material a on rock\nmaterial b on rok").unwrap_err().contains("line 2"));
        let many: String = (0..MOST).map(|i| format!("material m{i} on rock\n")).collect();
        assert!(own.add(&many).unwrap_err().contains("can be a game's own"));
        assert_eq!(own, kept);
    }
}
