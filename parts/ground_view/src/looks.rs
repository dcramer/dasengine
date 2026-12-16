//! What a land looks like: its matters, its plants, the air above it and its sea. All of it is read from the same text
//! as the recipe of the land.

use crate::MatterLook;
use das_ground::Field;
use das_math::{DVec3, Quat, Vec3, cos, sin};
use das_plants::Plant;
use das_render::{Atmosphere, Clouds, Sea};
use das_weather::Weather;
use std::collections::BTreeMap;

/// The looks of one kind of land. See `Land::kind`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Looks {
    pub matters: BTreeMap<u16, MatterLook>,
    pub plants: BTreeMap<u16, Plant>,
    pub imports: BTreeMap<u16, ImportLook>,
    /// `None` for a world without air.
    pub air: Option<AirLook>,
    /// Only seen where there is air.
    pub clouds: Option<CloudLook>,
    pub water: WaterLook,
}

/// Imported models for what grows, in place of what its plant looks like. A recipe says it like this:
///
/// ```text
/// import 5 color 0.9 0.9 0.85 boulder flat_boulder
/// ```
///
/// The names are those of shapes in the packs that the view was given with `GroundView::use_pack`. Each is made as large
/// as the growth is. Until they have arrived, the plant with the same number is shown, if there is one.
#[derive(Clone, Debug, PartialEq)]
pub struct ImportLook {
    pub shapes: Vec<String>,
    pub color: Vec3,
}

impl ImportLook {
    pub(crate) fn read(words: &[&str]) -> Result<(u16, Self), String> {
        let example = "such as import 5 boulder or import 5 color 0.9 0.8 0.7 boulder stone";
        let number = words.first().and_then(|word| word.parse().ok());
        let number = number.ok_or_else(|| format!("import needs the number of what grows, {example}"))?;
        let mut names = words[1..].iter().copied().take_while(|word| !word.starts_with("//")).peekable();
        let mut color = Vec3::new(1.0, 1.0, 1.0);
        if names.peek() == Some(&"color") {
            names.next();
            let mut part = || {
                let part = names.next().and_then(|word| word.parse::<f32>().ok());
                part.filter(|part| (0.0..=1.0).contains(part))
                    .ok_or_else(|| format!("color needs three numbers from 0 to 1, {example}"))
            };
            color = Vec3::new(part()?, part()?, part()?);
        }
        let shapes: Vec<String> = names.map(str::to_owned).collect();
        if shapes.is_empty() {
            return Err(format!("import {number} needs the name of at least one shape, {example}"));
        }
        Ok((number, Self { shapes, color }))
    }
}

/// The air above a land. A recipe says it like this:
///
/// ```text
/// air high 320 thick 0.05 0.11 0.27 dust 0.03 color 0.95 0.93 0.9
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AirLook {
    /// Metres from the sea, or from the lowest land, to where it ends.
    pub high: f32,
    /// See [`Atmosphere::thick`].
    pub thick: Vec3,
    pub dust: f32,
    pub dust_color: Vec3,
}

/// The clouds over a land. How many there are, and where the wind has taken them, is up to its [`Weather`] if it has any. A recipe says it like this:
///
/// ```text
/// clouds low 130 high 260 cover 0.4 thick 0.12 wide 420
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CloudLook {
    /// Metres from the sea, or from the lowest land. See [`Clouds`], also for the others.
    pub low: f32,
    pub high: f32,
    pub cover: f32,
    pub thick: f32,
    pub wide: f32,
}

impl CloudLook {
    fn read(words: &[&str]) -> Result<Self, String> {
        let Clouds { low, high, cover, thick, wide, .. } = Clouds::default();
        let mut clouds = Self { low, high, cover, thick, wide };
        each(words, "low, high, cover, thick or wide", |word, number| {
            match word {
                "low" => clouds.low = number()?,
                "high" => clouds.high = number()?,
                "cover" => clouds.cover = number()?.clamp(0.0, 1.0),
                "thick" => clouds.thick = number()?.clamp(0.0, 10.0),
                "wide" => clouds.wide = number()?.max(10.0),
                _ => return Ok(false),
            }
            Ok(true)
        })?;
        if clouds.low < 1.0 || clouds.high < clouds.low + 10.0 {
            return Err("clouds need low of at least 1 m, and high at least 10 m over it, such as clouds low 130 high 260".to_owned());
        }
        Ok(clouds)
    }

    /// How they are around an eye in the land's own axes. `gone` is how far the wind has taken them: radians around a
    /// round world's axis, or metres along x on a flat one.
    pub fn around(&self, field: &Field, eye: DVec3, turn: Quat, weather: Option<&Weather>) -> Clouds {
        let gone = weather.map_or(0.0, |weather| weather.gone);
        let round = field.grid.radius > 0.0;
        let own = if round { Quat::around(Vec3::Y, -gone as f32) } else { Quat::NONE };
        let at = if round {
            let (s, c) = (f64::from(sin(-gone as f32)), f64::from(cos(-gone as f32)));
            DVec3::new(eye.x * c + eye.z * s, eye.y, eye.z * c - eye.x * s)
        } else {
            eye - DVec3::X * gone
        };
        Clouds {
            low: self.low,
            high: self.high,
            cover: weather.map_or(self.cover, |weather| weather.cover),
            thick: self.thick,
            wide: self.wide,
            rain: weather.map_or(0.0, |weather| weather.rain),
            at,
            turn: (own * turn.inverse()).normalized(),
        }
    }
}

/// The sea of a land, whose level is in its recipe. How it looks is said like this:
///
/// ```text
/// water color 0.012 0.065 0.075 clear 7 waves 0.35 foam 1
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WaterLook {
    /// See [`Sea`], also for the others.
    pub color: Vec3,
    pub clear: f32,
    pub waves: f32,
    pub foam: f32,
}

impl Default for WaterLook {
    fn default() -> Self {
        let Sea { color, clear, waves, foam, .. } = Sea::default();
        Self { color, clear, waves, foam }
    }
}

impl WaterLook {
    fn read(words: &[&str]) -> Result<Self, String> {
        let mut water = Self::default();
        each(words, "color, clear, waves or foam", |word, number| {
            match word {
                "color" => water.color = Vec3::new(number()?, number()?, number()?),
                "clear" => water.clear = number()?.max(0.05),
                "waves" => water.waves = number()?.clamp(0.0, 6.0),
                "foam" => water.foam = number()?.clamp(0.0, 1.0),
                _ => return Ok(false),
            }
            Ok(true)
        })?;
        Ok(water)
    }

    /// How it is around an eye in the land's own axes, if that land has a sea.
    pub fn around(&self, field: &Field, eye: DVec3, turn: Quat) -> Option<Sea> {
        let level = field.recipe().land.sea;
        let radius = field.grid.radius;
        (level > -1e5).then(|| {
            let level = f64::from(level);
            let (height, radius) = if radius > 0.0 {
                (eye.length() - radius - level, radius + level)
            } else {
                (eye.y - level, EARTH)
            };
            let up = turn.turn(field.grid.up(eye));
            Sea {
                at: eye,
                turn,
                up,
                height: height as f32,
                radius: radius as f32,
                color: self.color,
                clear: self.clear,
                waves: self.waves,
                foam: self.foam,
                dry: None,
            }
        })
    }
}

/// Flat land looks as if it were on a ball as large as the Earth.
const EARTH: f64 = 6_360_000.0;

/// Reads words such as `high 320 thick 0.05 0.11 0.27`, up to a remark.
pub(crate) fn each(
    words: &[&str],
    known: &str,
    mut take: impl FnMut(&str, &mut dyn FnMut() -> Result<f32, String>) -> Result<bool, String>,
) -> Result<(), String> {
    let mut words = words.iter().take_while(|word| !word.starts_with("//"));
    while let Some(word) = words.next() {
        let mut number = || {
            let next = words.next().and_then(|word| word.parse::<f32>().ok()).filter(|x| x.is_finite());
            next.ok_or_else(|| format!("{word} needs a number"))
        };
        if !take(word, &mut number)? {
            return Err(format!("{word} is not known here. Use {known}"));
        }
    }
    Ok(())
}

impl Looks {
    /// Reads everything about looks in a recipe, and the kind of land that they belong to.
    pub fn read(text: &str) -> Result<(u16, Self), String> {
        let mut looks =
            Self { matters: MatterLook::read(text)?, plants: Plant::read(text)?, ..Self::default() };
        let mut kind = 0;
        for (number, line) in text.lines().enumerate() {
            let words: Vec<&str> = line.split_whitespace().collect();
            let Some((first, rest)) = words.split_first() else { continue };
            let wrong = |what: String| format!("line {}: {what}", number + 1);
            match *first {
                "kind" => {
                    let read = rest.first().and_then(|word| word.parse().ok());
                    kind =
                        read.ok_or_else(|| wrong("kind needs a whole number, such as kind 2".to_owned()))?;
                }
                "import" => {
                    let (number, look) = ImportLook::read(rest).map_err(wrong)?;
                    looks.imports.insert(number, look);
                }
                "air" => looks.air = Some(AirLook::read(rest).map_err(wrong)?),
                "clouds" => looks.clouds = Some(CloudLook::read(rest).map_err(wrong)?),
                "water" => looks.water = WaterLook::read(rest).map_err(wrong)?,
                _ => {}
            }
        }
        Ok((kind, looks))
    }
}

impl AirLook {
    fn read(words: &[&str]) -> Result<Self, String> {
        let earth = Atmosphere::earth(1.0, 1.0);
        let mut air = Self { high: 0.0, thick: earth.thick, dust: earth.dust, dust_color: earth.dust_color };
        each(words, "high, thick, dust or color", |word, number| {
            match word {
                "high" => air.high = number()?,
                "thick" => air.thick = Vec3::new(number()?, number()?, number()?),
                "dust" => air.dust = number()?,
                "color" => air.dust_color = Vec3::new(number()?, number()?, number()?),
                _ => return Ok(false),
            }
            Ok(true)
        })?;
        let thick = air.thick.to_array();
        if air.high < 1.0 || thick.iter().chain([&air.dust]).any(|part| !(0.0..=20.0).contains(part)) {
            return Err("air needs high of at least 1 m, and thick and dust from 0 to 20, such as air high 320 thick 0.05 0.11 0.27".to_owned());
        }
        Ok(air)
    }

    /// How it is around an eye in the land's own axes. `turn` is from those to the axes of the eye's place.
    pub fn around(&self, field: &Field, eye: DVec3, turn: Quat) -> Atmosphere {
        let land = &field.recipe().land;
        let floor = f64::from(if land.sea > -1e5 { land.sea } else { field.low });
        let radius = field.grid.radius;
        let (middle, radius, height) = if radius > 0.0 {
            (-eye.narrow(), radius + floor, eye.length() - radius - floor)
        } else {
            let height = eye.y - floor;
            (-Vec3::Y * (EARTH + height) as f32, EARTH, height)
        };
        Atmosphere {
            middle: turn.turn(middle),
            radius: radius as f32,
            height: height as f32,
            high: self.high,
            thick: self.thick,
            dust: self.dust,
            dust_color: self.dust_color,
            clouds: None,
        }
    }
}
