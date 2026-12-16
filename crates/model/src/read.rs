use crate::{Bone, Form, Model, Named, Paint, Part, material};
use das_math::{Quat, Vec3};
use std::collections::HashMap;

/// Models are for things of up to some tens of metres. More detail than this would take seconds to make.
const FINEST: f32 = 0.001;
const MOST_BONES: usize = 250;
const KEYS: [&str; 13] =
    ["at", "from", "to", "size", "thick", "round", "turn", "blend", "radius", "rough", "metal", "glow", "in"];

fn is_number(word: &&str) -> bool {
    word.parse::<f32>().is_ok()
}

struct Line<'a> {
    words: Vec<&'a str>,
    values: HashMap<&'a str, Vec<f32>>,
    inside: Option<&'a str>,
    made_of: Option<&'a str>,
}

/// Splits `ball head skin at 0 1 0 size 0.2` into the words at the start and the numbers after each key.
fn split(text: &str) -> Result<Line<'_>, String> {
    let mut line = Line { words: Vec::new(), values: HashMap::new(), inside: None, made_of: None };
    let mut words = text.split_whitespace().peekable();
    // The first word is always a name, even if it is also a key.
    line.words.extend(words.next());
    let mut key = None;
    while let Some(word) = words.next() {
        match word {
            "in" => line.inside = Some(words.next().ok_or("after \"in\" comes the name of a bone")?),
            "material" => line.made_of = Some(words.next().ok_or("after \"material\" comes its name")?),
            // So is the second, if no number comes after it.
            _ if KEYS.contains(&word) && (line.words.len() > 1 || words.peek().is_some_and(is_number)) => {
                if line.values.insert(word, Vec::new()).is_some() {
                    return Err(format!("\"{word}\" is there twice"));
                }
                key = Some(word);
            }
            _ => match (key, word.parse::<f32>()) {
                (Some(key), Ok(number)) if number.is_finite() && number.abs() < 1000.0 => {
                    line.values.entry(key).or_default().push(number);
                }
                (None, _) => line.words.push(word),
                _ => return Err(format!("\"{word}\" is neither a number nor one of: {}", KEYS.join(", "))),
            },
        }
    }
    Ok(line)
}

impl Line<'_> {
    fn point(&self, key: &str) -> Result<Option<Vec3>, String> {
        match self.values.get(key).map(Vec::as_slice) {
            None => Ok(None),
            Some([x, y, z]) => Ok(Some(Vec3::new(*x, *y, *z))),
            Some(_) => Err(format!("after \"{key}\" come three numbers, such as: {key} 0 1.5 0")),
        }
    }

    fn needed(&self, key: &str) -> Result<Vec3, String> {
        self.point(key)?.ok_or_else(|| format!("it needs \"{key}\" and three numbers"))
    }

    fn number(&self, key: &str) -> Result<Option<f32>, String> {
        match self.values.get(key).map(Vec::as_slice) {
            None => Ok(None),
            Some([one]) => Ok(Some(*one)),
            Some(_) => Err(format!("after \"{key}\" comes one number")),
        }
    }

    fn only(&self, keys: &[&str]) -> Result<(), String> {
        let mut odd: Vec<_> = self.values.keys().filter(|key| !keys.contains(key)).collect();
        odd.sort_unstable();
        match odd.first() {
            Some(key) => Err(format!("\"{key}\" does nothing here. Here you can use: {}", keys.join(", "))),
            None => Ok(()),
        }
    }
}

fn positive(what: &str, values: &[f32]) -> Result<(), String> {
    if values.iter().all(|value| *value > 0.0) {
        Ok(())
    } else {
        Err(format!("\"{what}\" must be more than 0"))
    }
}

fn mirrored(v: Vec3) -> Vec3 {
    Vec3::new(-v.x, v.y, v.z)
}

struct Reading {
    model: Model,
    names: HashMap<String, usize>,
}

impl Reading {
    /// The bone called `name`, or the one on this side.
    fn bone(&self, name: &str, side: &str) -> Result<usize, String> {
        let own = (!side.is_empty()).then(|| self.model.bone(&format!("{name}{side}"))).flatten();
        own.or_else(|| self.model.bone(name)).ok_or_else(|| {
            let names: Vec<_> = self.model.bones.iter().map(|bone| bone.name.as_str()).collect();
            format!("there is no bone \"{name}\" before this line. There is: {}", names.join(", "))
        })
    }

    fn paint(&mut self, line: &Line) -> Result<(), String> {
        line.only(&["rough", "metal", "glow"])?;
        let [name, colors @ ..] = &line.words[..] else {
            return Err("a paint is: paint NAME RED GREEN BLUE".to_owned());
        };
        let colors: Vec<f32> = colors.iter().filter_map(|word| word.parse().ok()).collect();
        let [r, g, b] = colors[..] else {
            return Err(format!(
                "the paint \"{name}\" needs three numbers from 0 to 1 for red, green and blue"
            ));
        };
        let material = match line.made_of {
            None => material::PLAIN,
            Some(name) => material::NAMES.iter().position(|known| known == &name).ok_or_else(|| {
                format!("there is no material \"{name}\". There is: {}", material::NAMES.join(", "))
            })? as u32,
        };
        let paint = Paint {
            color: Vec3::new(r, g, b),
            roughness: line.number("rough")?.unwrap_or(0.6),
            metal: line.number("metal")?.unwrap_or(0.0),
            glow: line.number("glow")?.unwrap_or(0.0),
            material,
        };
        if self.names.insert((*name).to_owned(), self.model.paints.len()).is_some() {
            return Err(format!("there are two paints called \"{name}\""));
        }
        self.model.paints.push(paint);
        Ok(())
    }

    fn joint(&mut self, line: &Line, side: &str, is_bone: bool) -> Result<(), String> {
        line.only(&["at"])?;
        let [name] = line.words[..] else {
            return Err("give it one name, such as: bone arm in chest at 0.2 1.4 0".to_owned());
        };
        let name = format!("{name}{side}");
        let at = line.needed("at")?;
        let at = if side == ".l" { mirrored(at) } else { at };
        let parent = line.inside.map(|parent| self.bone(parent, side)).transpose()?;
        if is_bone {
            if self.model.bone(&name).is_some() {
                return Err(format!("there are two bones called \"{name}\""));
            }
            if self.model.bones.len() == MOST_BONES {
                return Err(format!("a model can have {MOST_BONES} bones"));
            }
            self.model.bones.push(Bone { name, parent, at });
        } else {
            self.model.spots.push(Named { name, bone: parent.unwrap_or(0), at });
        }
        Ok(())
    }

    fn part(&mut self, kind: &str, line: &Line, side: &str, cut: bool) -> Result<(), String> {
        let (bone, paint) = match line.words[..] {
            ["root", paint] if self.model.bones.is_empty() => (0, paint),
            [bone, paint] => (self.bone(bone, side)?, paint),
            [paint] if self.model.bones.is_empty() => (0, paint),
            _ => return Err(format!("a part is: {kind} BONE PAINT, and then its place and size")),
        };
        let paint = *self.names.get(paint).ok_or_else(|| {
            let mut names: Vec<_> = self.names.keys().map(String::as_str).collect();
            names.sort_unstable();
            format!("there is no paint \"{paint}\" before this line. There is: {}", names.join(", "))
        })?;
        let blend = line.number("blend")?.unwrap_or(0.0).max(0.0);
        let left = side == ".l";
        let turn = line.point("turn")?.unwrap_or(Vec3::ZERO);
        let around = |axis, degrees: f32| Quat::around(axis, degrees.to_radians());
        // Mirrored left and right, turning up and down stays and the other two go the other way.
        let turn = if left { Vec3::new(turn.x, -turn.y, -turn.z) } else { turn };
        let turn = around(Vec3::Y, turn.y) * around(Vec3::X, turn.x) * around(Vec3::Z, turn.z);
        let place = |key| line.needed(key).map(|at| if left { mirrored(at) } else { at });
        let thick = line.values.get("thick").map(Vec::as_slice);
        let (form, at) = match kind {
            "ball" => {
                line.only(&["at", "size", "turn", "blend"])?;
                let size = match line.values.get("size").map(Vec::as_slice) {
                    Some([one]) => Vec3::new(*one, *one, *one),
                    _ => line.needed("size")?,
                };
                positive("size", &size.to_array())?;
                (Form::Ball { half: size * 0.5 }, place("at")?)
            }
            "limb" => {
                line.only(&["from", "to", "thick", "blend"])?;
                let (from, to) = (place("from")?, place("to")?);
                let thick = match thick {
                    Some([one]) => [*one, *one],
                    Some([a, b]) => [*a, *b],
                    _ => {
                        return Err(
                            "after \"thick\" come one or two numbers: its radius at each end".to_owned()
                        );
                    }
                };
                positive("thick", &thick)?;
                (Form::Limb { to: to - from, thick }, from)
            }
            "box" => {
                line.only(&["at", "size", "round", "turn", "blend"])?;
                let half = line.needed("size")? * 0.5;
                positive("size", &half.to_array())?;
                let round = line.number("round")?.unwrap_or(0.0);
                (Form::Box { half, round: round.clamp(0.0, half.x.min(half.y).min(half.z)) }, place("at")?)
            }
            "tube" => {
                line.only(&["from", "to", "thick", "round", "blend"])?;
                let (from, to) = (place("from")?, place("to")?);
                let Some([thick]) = thick else {
                    return Err("after \"thick\" comes one number: its radius".to_owned());
                };
                positive("thick", &[*thick])?;
                let most = thick.min(from.distance(to) * 0.5);
                (
                    Form::Tube {
                        to: to - from,
                        thick: *thick,
                        round: line.number("round")?.unwrap_or(0.0).clamp(0.0, most),
                    },
                    from,
                )
            }
            _ => {
                line.only(&["at", "radius", "thick", "turn", "blend"])?;
                let (Some(radius), Some([thick])) = (line.number("radius")?, thick) else {
                    return Err(
                        "a ring needs a \"radius\" and how \"thick\" it is, with one number each".to_owned()
                    );
                };
                positive("radius and thick", &[radius, *thick])?;
                (Form::Ring { radius, thick: *thick }, place("at")?)
            }
        };
        self.model.parts.push(Part { form, at, turn, bone, paint, blend, cut });
        Ok(())
    }

    fn line(&mut self, text: &str) -> Result<(), String> {
        let (mut both, mut cut) = (false, false);
        let mut rest = text;
        let kind = loop {
            let (word, after) = rest.split_once(char::is_whitespace).unwrap_or((rest, ""));
            rest = after.trim_start();
            match word {
                "both" => both = true,
                "cut" => cut = true,
                word => break word,
            }
        };
        let line = split(rest)?;
        let sides: &[&str] = if both { &[".r", ".l"] } else { &[""] };
        for side in sides {
            match kind {
                "fine" => {
                    let size = line.words.first().and_then(|word| word.parse::<f32>().ok());
                    let size = size.filter(|size| *size >= FINEST);
                    self.model.fine =
                        size.ok_or("after \"fine\" comes the size of the smallest detail, at least 0.001")?;
                }
                "paint" => self.paint(&line)?,
                "bone" => self.joint(&line, side, true)?,
                "spot" => self.joint(&line, side, false)?,
                "ball" | "limb" | "box" | "tube" | "ring" => self.part(kind, &line, side, cut)?,
                other => {
                    return Err(format!(
                        "\"{other}\" is nothing known. A line starts with fine, paint, bone, spot, ball, limb, \
                         box, tube or ring, or with both or cut before one of those"
                    ));
                }
            }
        }
        Ok(())
    }
}

pub fn read(text: &str) -> Result<Model, String> {
    let model =
        Model { fine: 0.02, paints: Vec::new(), bones: Vec::new(), parts: Vec::new(), spots: Vec::new() };
    let mut reading = Reading { model, names: HashMap::new() };
    for (number, line) in text.lines().enumerate() {
        let line = line.split('#').next().unwrap_or_default().trim();
        if !line.is_empty() {
            reading.line(line).map_err(|problem| format!("line {}: {problem}\n  {line}", number + 1))?;
        }
    }
    let mut model = reading.model;
    if model.bones.is_empty() {
        model.bones.push(Bone { name: "root".to_owned(), parent: None, at: Vec3::ZERO });
    }
    if model.parts.iter().all(|part| part.cut) {
        return Err("there is nothing to see. Add a ball, a limb, a box, a tube or a ring".to_owned());
    }
    Ok(model)
}
