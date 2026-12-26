//! How a picture is developed, like a photograph. A look is a few numbers, and can be written as text.

use das_math::Vec3;

/// How the picture is developed, like a photograph. Start from one with a name: [`Look::wear`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    /// The picture itself, or only one part of its light, to find out where it comes from.
    pub shows: Shows,
    /// The darkest and the brightest scene that the eye gets used to.
    pub darkest: f32,
    pub brightest: f32,
    /// How much it gets used to them, from 0 to 1. Less keeps a dark room dark.
    pub adapts: f32,
    /// How much bright and dark parts of one picture are brought together, from 0 to 1, so that a room and the sky in its
    /// window can both be seen.
    pub even: f32,
    /// Above 1, dark parts get darker and bright ones brighter.
    pub contrast: f32,
    /// From -1 for the blue of ice to 1 for the light of a candle.
    pub warm: f32,
    pub tint: Vec3,
    /// Tints of the dark and of the bright parts.
    pub dark: Vec3,
    pub bright: Vec3,
    pub saturation: f32,
    /// A colour that comes in from the edges, and how much.
    pub edge: Vec3,
    pub edge_amount: f32,
    /// How far bright things shine over what is around them.
    pub glow: f32,
    pub corners: f32,
    pub grain: f32,
    pub sharpness: f32,
    /// What part of the time between two pictures the shutter is open. What moves gets soft along its way. 0 for never.
    pub trace: f32,
    /// Metres to what is sharp. Only matters with [`Look::soft`].
    pub focus: f32,
    /// How large a point far behind that gets, in thousandths of the picture's height. 0 keeps everything sharp. A
    /// portrait has about 12.
    pub soft: f32,
    /// Radius of the disc a point of light makes at every distance, as a fraction of picture height.
    /// From 0 to 0.05. Values up to 0.0001 skip the pass.
    pub blur: f32,
}

/// What a [`Look`] shows of the light. In a file of looks: `shows heat`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Shows {
    #[default]
    Picture,
    /// How bright everything ends up on the screen, as colours: violet is black, then blue, green for what is seen best,
    /// yellow, and red for burnt white.
    Heat,
    /// Only what comes straight from lamps and the sun, on grey surfaces.
    Lamps,
    /// Only light that other surfaces and the sky throw back.
    Bounced,
    /// Only what surfaces mirror.
    Mirrored,
    /// Only the light in the air.
    Air,
}

const SHOWS: [(&str, Shows); 6] = [
    ("picture", Shows::Picture),
    ("heat", Shows::Heat),
    ("lamps", Shows::Lamps),
    ("bounced", Shows::Bounced),
    ("mirrored", Shows::Mirrored),
    ("air", Shows::Air),
];

impl Default for Look {
    fn default() -> Self {
        let one = Vec3::new(1.0, 1.0, 1.0);
        Self {
            shows: Shows::Picture,
            darkest: 0.05,
            brightest: 4.0,
            adapts: 0.6,
            even: 0.12,
            contrast: 1.17,
            warm: 0.0,
            tint: one,
            dark: one,
            bright: one,
            saturation: 1.05,
            edge: Vec3::ZERO,
            edge_amount: 0.0,
            glow: 0.05,
            corners: 0.35,
            grain: 0.012,
            sharpness: 0.12,
            trace: 0.3,
            focus: 5.0,
            soft: 0.0,
            blur: 0.0,
        }
    }
}

const KEYS: &str = "even, contrast, warm, tint, dark, bright, colour, glow, corners, grain, sharp, trace, focus, soft, blur and shows";

impl Look {
    /// Takes the look with this name from the engine's own, and keeps what belongs to the scene: how bright it is, what
    /// is in focus, and the colour at the edges.
    ///
    /// # Panics
    /// If there is none with this name. It says which there are.
    pub fn wear(&mut self, name: &str) {
        match Self::named(name) {
            Ok(look) => self.put_on(&look),
            Err(problem) => panic!("{problem}"),
        }
    }

    /// The engine's own look with this name.
    ///
    /// # Errors
    /// If there is none. It says which there are.
    pub fn named(name: &str) -> Result<Self, String> {
        let found = standard().iter().find(|(other, _)| other == name).map(|(_, look)| *look);
        found.ok_or_else(|| {
            let names: Vec<_> = standard().iter().map(|(name, _)| name.as_str()).collect();
            format!("there is no look \"{name}\". There is {}", names.join(", "))
        })
    }

    /// The same for a look of the game's own, from [`Look::read`] or [`Look::between`].
    pub fn put_on(&mut self, look: &Self) {
        *self = Self {
            darkest: self.darkest,
            brightest: self.brightest,
            adapts: self.adapts,
            edge: self.edge,
            edge_amount: self.edge_amount,
            focus: self.focus,
            soft: self.soft.max(look.soft),
            blur: self.blur.max(look.blur),
            ..*look
        };
    }

    /// Part of the way from one to another, for changing slowly.
    pub fn between(&self, other: &Self, part: f32) -> Self {
        let mix = |a: f32, b: f32| a + (b - a) * part;
        let color = |a: Vec3, b: Vec3| a + (b - a) * part;
        Self {
            shows: other.shows,
            darkest: mix(self.darkest, other.darkest),
            brightest: mix(self.brightest, other.brightest),
            adapts: mix(self.adapts, other.adapts),
            even: mix(self.even, other.even),
            contrast: mix(self.contrast, other.contrast),
            warm: mix(self.warm, other.warm),
            tint: color(self.tint, other.tint),
            dark: color(self.dark, other.dark),
            bright: color(self.bright, other.bright),
            saturation: mix(self.saturation, other.saturation),
            edge: color(self.edge, other.edge),
            edge_amount: mix(self.edge_amount, other.edge_amount),
            glow: mix(self.glow, other.glow),
            corners: mix(self.corners, other.corners),
            grain: mix(self.grain, other.grain),
            sharpness: mix(self.sharpness, other.sharpness),
            trace: mix(self.trace, other.trace),
            focus: mix(self.focus, other.focus),
            soft: mix(self.soft, other.soft),
            blur: mix(self.blur, other.blur),
        }
    }

    /// Reads a file of looks. `looks/standard.looks` is one.
    ///
    /// # Errors
    /// If a line means nothing. It says which, and what it could be.
    pub fn read(text: &str) -> Result<Vec<(String, Self)>, String> {
        let mut looks: Vec<(String, Self)> = Vec::new();
        for (number, line) in text.lines().enumerate() {
            let line = line.split('#').next().unwrap_or_default().trim();
            let words: Vec<&str> = line.split_whitespace().collect();
            let wrong = |what: String| format!("line {}: {what}\n  {line}", number + 1);
            match words[..] {
                [] => {}
                ["look", name] | ["look", name, "like", _] => {
                    if looks.iter().any(|(other, _)| other == name) {
                        return Err(wrong(format!("there are two looks called \"{name}\"")));
                    }
                    let start = match words.get(3) {
                        None => Self::default(),
                        Some(like) => {
                            let found = looks.iter().find(|(other, _)| other == like);
                            let missing = || wrong(format!("there is no look \"{like}\" above this line"));
                            found.ok_or_else(missing)?.1
                        }
                    };
                    looks.push((name.to_owned(), start));
                }
                ["look", ..] => {
                    return Err(wrong(
                        "after \"look\" comes a name, and perhaps like and another name".to_owned(),
                    ));
                }
                [key, ref rest @ ..] => {
                    let Some((_, look)) = looks.last_mut() else {
                        return Err(wrong("first comes a line with look and a name".to_owned()));
                    };
                    look.set(key, rest).map_err(wrong)?;
                }
            }
        }
        Ok(looks)
    }

    fn set(&mut self, key: &str, words: &[&str]) -> Result<(), String> {
        let numbers: Option<Vec<f32>> = words.iter().map(|word| word.parse().ok()).collect();
        let numbers = numbers.filter(|all| all.iter().all(|n| n.is_finite())).unwrap_or_default();
        let one = |low: f32, high: f32| match numbers[..] {
            [n] if (low..=high).contains(&n) => Ok(n),
            _ => Err(format!("after \"{key}\" comes one number from {low} to {high}")),
        };
        let color = || match numbers[..] {
            [r, g, b] if numbers.iter().all(|n| (0.0..=4.0).contains(n)) => Ok(Vec3::new(r, g, b)),
            _ => Err(format!(
                "after \"{key}\" come three numbers from 0 to 4: red, green and blue. 1 1 1 changes nothing"
            )),
        };
        match key {
            "even" => self.even = one(0.0, 1.0)?,
            "contrast" => self.contrast = one(0.2, 3.0)?,
            "warm" => self.warm = one(-1.0, 1.0)?,
            "tint" => self.tint = color()?,
            "dark" => self.dark = color()?,
            "bright" => self.bright = color()?,
            "colour" => self.saturation = one(0.0, 3.0)?,
            "glow" => self.glow = one(0.0, 1.0)?,
            "corners" => self.corners = one(0.0, 1.0)?,
            "grain" => self.grain = one(0.0, 0.5)?,
            "sharp" => self.sharpness = one(0.0, 1.0)?,
            "trace" => self.trace = one(0.0, 1.0)?,
            "focus" => self.focus = one(0.05, 100_000.0)?,
            "soft" => self.soft = one(0.0, 20.0)?,
            "blur" => self.blur = one(0.0, 0.05)?,
            "shows" => {
                let found = SHOWS.iter().find(|(name, _)| words == [*name]);
                let names = || SHOWS.map(|(name, _)| name).join(", ");
                self.shows = found.ok_or_else(|| format!("after \"shows\" comes one of {}", names()))?.1;
            }
            _ => return Err(format!("\"{key}\" is nothing known. There is {KEYS}")),
        }
        Ok(())
    }
}

/// The looks that come with the engine.
pub fn standard() -> &'static [(String, Look)] {
    static ALL: std::sync::OnceLock<Vec<(String, Look)>> = std::sync::OnceLock::new();
    ALL.get_or_init(|| {
        Look::read(include_str!("../looks/standard.looks")).expect("a test reads the engine's own looks")
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn looks_are_read_and_mistakes_are_explained() {
        assert!(standard().len() >= 8);
        assert!(Look::named("flim").unwrap_err().contains("plain, film"));
        let looks =
            Look::read("look a # first\n warm 0.5\n blur 0.02\n\nlook b like a\n colour 0\n dark 1 0.5 0.25")
                .unwrap();
        assert_eq!((looks[1].1.warm, looks[1].1.saturation), (0.5, 0.0));
        assert_eq!(looks[1].1.blur, 0.02);
        assert_eq!(looks[1].1.dark, Vec3::new(1.0, 0.5, 0.25));
        for (text, says) in [
            ("warm 1", "line 1: first comes a line with look"),
            ("look a\nwram 1", "line 2: \"wram\" is nothing known. There is even"),
            ("look a\nblur 0.06", "from 0 to 0.05"),
            ("look a\nwarm 7", "from -1 to 1"),
            ("look a\ntint 1 1", "red, green and blue"),
            ("look a\nlook a", "two looks called \"a\""),
            ("look a like b", "no look \"b\" above"),
        ] {
            let problem = Look::read(text).unwrap_err();
            assert!(problem.contains(says), "{text}: {problem}");
        }
    }

    #[test]
    fn a_look_keeps_what_belongs_to_the_scene() {
        let mut look = Look { darkest: 0.7, focus: 3.0, blur: 0.02, edge_amount: 0.4, ..Look::default() };
        look.wear("grey");
        assert_eq!((look.darkest, look.focus, look.edge_amount, look.saturation), (0.7, 3.0, 0.4, 0.0));
        let half = Look::default().between(&look, 0.5);
        assert_eq!(half.blur, 0.01);
        assert!((half.saturation - Look::default().saturation / 2.0).abs() < 1e-6);
    }
}
