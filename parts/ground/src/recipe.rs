//! Ground as text, so that people and agents can write and compare it.

use crate::{
    Bend, Field, Growth, Land, Layer, Matter, layer,
    river::{self, Spring},
};
use das_entity::{Entity, World};
use das_math::Vec3;

/// Everything that shapes a land before anyone digs in it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Recipe {
    pub land: Land,
    pub layers: Vec<Layer>,
    pub matters: Vec<Matter>,
    /// What stands on it by itself.
    pub growths: Vec<Growth>,
    /// The ways of its rivers, one after the other.
    pub bends: Vec<Bend>,
}

/// More than this is not needed, and would be slow.
const MOST_LAYERS: usize = 24;
pub(crate) const MOST_MATTERS: usize = 16;
const MOST_GROWTHS: usize = 16;

/// Reads `name number` pairs.
fn pairs(
    words: &[&str],
    known: &str,
    mut set: impl FnMut(&str, &mut dyn FnMut() -> Result<f32, String>) -> Result<bool, String>,
) -> Result<(), String> {
    let mut words = words.iter();
    while let Some(word) = words.next() {
        if word.starts_with("//") {
            break;
        }
        let mut number = || {
            let next = words.next().and_then(|word| word.parse::<f32>().ok()).filter(|x| x.is_finite());
            next.ok_or_else(|| format!("{word} needs a number"))
        };
        if !set(word, &mut number)? {
            return Err(format!("{word} is not known here. Use {known}"));
        }
    }
    Ok(())
}

/// Lines about looks, which `das_ground_view` reads.
const LOOKS: [&str; 6] = ["look", "plant", "import", "air", "clouds", "water"];

impl Recipe {
    /// Reads a recipe. One line is one step, and what follows `//` is a remark.
    pub fn read(text: &str) -> Result<Self, String> {
        let mut recipe = Self::default();
        let (mut springs, mut lakes) = (Vec::new(), Vec::new());
        for (number, line) in text.lines().enumerate() {
            recipe
                .read_line(line, &mut springs, &mut lakes)
                .map_err(|what| format!("line {}: {what}", number + 1))?;
        }
        recipe.check()?;
        if !(springs.is_empty() && lakes.is_empty()) {
            recipe.bends = river::trace(&Field::new(recipe.clone()), &springs, &lakes)?;
            recipe.check()?;
        }
        Ok(recipe)
    }

    fn read_line(
        &mut self,
        line: &str,
        springs: &mut Vec<Spring>,
        lakes: &mut Vec<Spring>,
    ) -> Result<(), String> {
        let words: Vec<&str> = line.split_whitespace().collect();
        let Some((first, rest)) = words.split_first() else { return Ok(()) };
        // What it looks like is only for whoever draws it.
        if first.starts_with("//") || LOOKS.contains(first) {
            return Ok(());
        }
        let one = || {
            let number = rest.first().and_then(|word| word.parse::<f32>().ok()).filter(|x| x.is_finite());
            number.ok_or_else(|| format!("{first} needs a number, such as {first} 10"))
        };
        match *first {
            "seed" => self.land.seed = one()? as u32,
            "kind" => self.land.kind = one()? as u16,
            "radius" => self.land.radius = one()?,
            "wide" => self.land.wide = one()?,
            "cell" => self.land.cell = one()?,
            "diggable" => self.land.diggable = one()?,
            "sea" => self.land.sea = one()?,
            "grow" => {
                let mut growth = Growth { number: one()? as u16, ..Growth::default() };
                let known = "on, every, share, parts, height, slope, size, trunk, tall or long";
                pairs(&rest[1..], known, |word, number| {
                    match word {
                        "on" => growth.matter = number()? as u16,
                        "every" => growth.every = number()?,
                        "share" => growth.share = number()?,
                        "parts" => growth.parts = number()?,
                        "height" => (growth.low, growth.high) = (number()?, number()?),
                        "slope" => growth.steepest = number()?,
                        "size" => (growth.smallest, growth.largest) = (number()?, number()?),
                        "trunk" => growth.trunk = number()?,
                        "tall" => growth.tall = number()?,
                        "long" => growth.long = number()?,
                        _ => return Ok(false),
                    }
                    Ok(true)
                })?;
                self.growths.push(growth);
            }
            name @ ("river" | "lake") => {
                let lake = name == "lake";
                let mut spring = Spring { at: Vec3::ZERO, wide: 8.0, deep: 1.6, falls: 0.0 };
                if lake {
                    (spring.wide, spring.deep) = (80.0, 6.0);
                }
                let mut placed = false;
                let known = if lake { "at, wide or deep" } else { "at, wide, deep or falls" };
                pairs(rest, known, |word, number| {
                    match word {
                        "at" => {
                            spring.at = Vec3::new(number()?, number()?, number()?);
                            placed = true;
                        }
                        "wide" => spring.wide = number()?,
                        "deep" => spring.deep = number()?,
                        "falls" if !lake => spring.falls = number()?,
                        _ => return Ok(false),
                    }
                    Ok(true)
                })?;
                if !placed && lake {
                    return Err("lake needs the point where its middle is, such as at 0 700 0".to_owned());
                }
                if !placed {
                    return Err("river needs the point where it starts, such as at 0 700 0".to_owned());
                }
                if lake {
                    if !(10.0..=river::MOST_WIDE).contains(&spring.wide)
                        || !(0.5..=50.0).contains(&spring.deep)
                    {
                        return Err(
                            "a lake is from 10 to 1000 metres wide, and from 0.5 to 50 deep".to_owned()
                        );
                    }
                    lakes.push(spring);
                    return Ok(());
                }
                if !(2.0..=60.0).contains(&spring.wide) || !(0.3..=12.0).contains(&spring.deep) {
                    return Err("a river is from 2 to 60 metres wide, and from 0.3 to 12 deep".to_owned());
                }
                if spring.falls != 0.0 && !(2.0..=40.0).contains(&spring.falls) {
                    return Err("falls are from 2 to 40 metres high, or 0 for rapids".to_owned());
                }
                springs.push(spring);
            }
            "matter" => {
                let mut matter = Matter { number: one()? as u16, ..Matter::default() };
                pairs(&rest[1..], "height, slope, below, share, parts or shore", |word, number| {
                    match word {
                        "height" => (matter.low, matter.high) = (number()?, number()?),
                        "slope" => (matter.flattest, matter.steepest) = (number()?, number()?),
                        "below" => (matter.shallowest, matter.deepest) = (number()?, number()?),
                        "share" => matter.share = number()?,
                        "parts" => matter.parts = number()?,
                        "shore" => matter.shore = number()?,
                        _ => return Ok(false),
                    }
                    Ok(true)
                })?;
                self.matters.push(matter);
            }
            name => {
                let Some((_, kind)) = layer::NAMES.iter().find(|(known, _)| *known == name) else {
                    let layers = layer::NAMES.map(|(name, _)| name).join(", ");
                    return Err(format!(
                        "{name} is not known. A line starts with seed, kind, radius, wide, cell, diggable, sea, river, lake, matter, grow, look, plant, import, air, clouds, water, {layers}, or // and a remark"
                    ));
                };
                let mut step = Layer { kind: *kind, ..Layer::default() };
                let known = "scale, height, rough, share, parts, depth, reach, bare or at";
                pairs(rest, known, |word, number| {
                    match word {
                        "scale" => step.scale = number()?,
                        "height" => step.height = number()?,
                        "rough" => step.rough = number()?,
                        "share" => step.share = number()?,
                        "parts" => step.parts = number()?,
                        "depth" => step.depth = number()?,
                        "reach" => step.reach = number()?,
                        "bare" => step.bare = number()?,
                        "at" => step.at = Vec3::new(number()?, number()?, number()?),
                        _ => return Ok(false),
                    }
                    Ok(true)
                })?;
                self.layers.push(step);
            }
        }
        Ok(())
    }

    /// Says what is wrong with numbers that no land can have.
    pub fn check(&self) -> Result<(), String> {
        let land = &self.land;
        let within = |name: &str, value: f32, low: f32, high: f32| {
            if (low..=high).contains(&value) {
                Ok(())
            } else {
                Err(format!("{name} is {value}, and must be from {low} to {high}"))
            }
        };
        within("cell", land.cell, 0.1, 10.0)?;
        within("wide", land.wide, 20.0, 1e6)?;
        within("diggable", land.diggable, 0.0, 200.0)?;
        if land.radius != 0.0 {
            within("radius", land.radius, 50.0, 1e7)?;
            within("diggable", land.diggable, 0.0, land.radius * 0.5)?;
        }
        if self.layers.len() > MOST_LAYERS || self.matters.len() > MOST_MATTERS {
            return Err(format!("there can be up to {MOST_LAYERS} layers and {MOST_MATTERS} matters"));
        }
        if self.growths.len() > MOST_GROWTHS {
            return Err(format!("there can be up to {MOST_GROWTHS} lines that start with grow"));
        }
        for growth in &self.growths {
            let number = growth.number;
            let within =
                |what: &str, value, low, high| within(&format!("{what} of grow {number}"), value, low, high);
            within("every", growth.every, 1.5, 1000.0)?;
            within("share", growth.share, 0.0, 1.0)?;
            within("parts", growth.parts, 1.0, 1e7)?;
            within("slope", growth.steepest, 0.0, 90.0)?;
            within("the first size", growth.smallest, 0.05, 20.0)?;
            within("the second size", growth.largest, growth.smallest, 20.0)?;
            within("tall", growth.tall * growth.largest, 0.01, 100.0)?;
            within("trunk", growth.trunk * growth.largest, 0.0, 4.0)?;
            within("long", growth.long * growth.largest, 0.0, 16.0)?;
            let known =
                growth.matter == 0 || self.matters.iter().any(|matter| matter.number == growth.matter);
            if !known {
                return Err(format!(
                    "grow {number} is on matter {}, and there is no such matter",
                    growth.matter
                ));
            }
        }
        for step in &self.layers {
            let name = layer::NAMES.iter().find(|(_, kind)| *kind == step.kind);
            let name = name
                .map(|(name, _)| *name)
                .ok_or_else(|| format!("there is no layer of kind {}", step.kind))?;
            let within =
                |what: &str, value, low, high| within(&format!("{what} of {name}"), value, low, high);
            within("scale", step.scale, 1.0, 1e7)?;
            within("height", step.height, -20_000.0, 20_000.0)?;
            within("rough", step.rough, 0.0, 0.8)?;
            within("share", step.share, 0.0, 1.0)?;
            within("parts", step.parts, 1.0, 1e7)?;
            within("reach", step.reach, 0.0, 1e7)?;
            match step.kind {
                layer::TERRACES => within("height", step.height, 0.5, 1000.0)?,
                layer::CRAGS => {
                    within("height", step.height, 0.5, 50.0)?;
                    within("scale", step.scale, step.height * 2.0, 2000.0)?;
                }
                layer::CAVES => {
                    within("height", step.height, 0.5, 30.0)?;
                    within("scale", step.scale, step.height * 8.0, 2000.0)?;
                    within(
                        "depth",
                        step.depth,
                        1.0,
                        if land.radius > 0.0 { land.radius * 0.5 } else { 500.0 },
                    )?;
                }
                layer::FLAT if step.reach == 0.0 => {
                    return Err("flat needs a reach, such as reach 40".to_owned());
                }
                layer::FLAT => within("bare", step.bare, 0.0, step.reach)?,
                _ if step.bare != 0.0 => {
                    return Err("only flat can be bare, such as flat at 0 700 0 reach 90 bare 40".to_owned());
                }
                _ => {}
            }
            if land.radius > 0.0 {
                within("height", step.height, -land.radius * 0.5, land.radius)?;
            }
        }
        river::check(&self.bends)
    }

    /// Makes this the ground of a place.
    pub fn put(&self, world: &mut World, place: Entity) {
        let (layers, matters) = (self.layers.len() as u16, self.matters.len() as u16);
        world.insert(
            place,
            Land {
                layers,
                matters,
                growths: self.growths.len() as u16,
                bends: self.bends.len() as u32,
                ..self.land
            },
        );
        world.list_set(place, &self.bends);
        world.list_set(place, &self.growths);
        world.list_set(place, &self.layers);
        world.list_set(place, &self.matters);
    }

    /// What is in the world now. `None` if the place has no ground, or not all of it has arrived.
    pub fn of(world: &World, place: Entity) -> Option<Self> {
        let land = *world.get::<Land>(place)?;
        let (layers, matters) = (world.list::<Layer>(place), world.list::<Matter>(place));
        let (growths, bends) = (world.list::<Growth>(place), world.list::<Bend>(place));
        let whole = layers.len() == usize::from(land.layers)
            && matters.len() == usize::from(land.matters)
            && growths.len() == usize::from(land.growths)
            && bends.len() == land.bends as usize;
        // The counts say nothing about the shape of the land.
        let land = Land { layers: 0, matters: 0, growths: 0, bends: 0, ..land };
        whole.then(|| Self {
            land,
            layers: layers.to_vec(),
            matters: matters.to_vec(),
            growths: growths.to_vec(),
            bends: bends.to_vec(),
        })
    }
}
