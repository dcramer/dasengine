//! Reads glTF, the format that nearly every modelling program can write.

use crate::bones::{Skeleton, Tree, finish};
use crate::join;
use das_asset::{Bone, Corner, FIRST_SKIN, Paint, Picture, Pictures, Take, UV_REACH, extra};
use das_math::{Vec3, powf};
use serde_json::Value;
use std::{collections::HashMap, fs, path::Path, rc::Rc};

pub struct Model {
    pub corners: Vec<Corner>,
    pub order: Vec<u32>,
    pub skins: Vec<Worn>,
    /// The materials that are seen from behind too, and have holes.
    pub thin: Vec<u8>,
    pub bones: Vec<Bone>,
    pub takes: Vec<Take>,
    pub notes: Vec<String>,
}

/// What a model wears.
pub struct Worn {
    pub name: String,
    /// Colour, slope, roughness with metal, openness, and glow.
    pictures: [Option<Rc<Picture>>; 5],
    holes: Option<f32>,
}

impl Worn {
    pub fn pictures(&self) -> Pictures<'_> {
        let [color, slope, rough, open, glow] = self.pictures.each_ref().map(|picture| picture.as_deref());
        Pictures { color, slope, rough, open, glow, holes: self.holes }
    }

    /// Whether it needs a second skin, for holes and glow.
    pub fn has_more(&self) -> bool {
        self.holes.is_some() || self.pictures[4].is_some()
    }
}

/// Rows of a matrix without its last one.
pub type Move = [[f64; 4]; 3];

/// First `b`, then `a`.
pub fn times(a: &Move, b: &Move) -> Move {
    std::array::from_fn(|row| {
        std::array::from_fn(|column| {
            let sum: f64 = (0..3).map(|i| a[row][i] * b[i][column]).sum();
            sum + if column == 3 { a[row][3] } else { 0.0 }
        })
    })
}

/// `along` is 1 for a point and 0 for a direction.
pub fn apply(m: &Move, v: [f64; 3], along: f64) -> Vec3 {
    let row = |m: &[f64; 4]| (m[0] * v[0] + m[1] * v[1] + m[2] * v[2] + m[3] * along) as f32;
    Vec3::new(row(&m[0]), row(&m[1]), row(&m[2]))
}

/// The bones of one point, and how much it hangs on each.
type Hung = ([u8; 4], [u8; 4]);

/// What the points of a mesh hang on.
enum Hold {
    Nothing,
    One(u8),
    /// The number of the bone for each joint of its skin.
    Skin(Vec<u8>),
}

struct File<'a> {
    json: Value,
    buffers: Vec<Vec<u8>>,
    folder: &'a Path,
    pictures: HashMap<usize, Rc<Picture>>,
    notes: Vec<String>,
    size: f64,
}

/// `size` is how much larger it becomes.
pub fn read(path: &Path, first_skin: usize, size: f64) -> Result<Model, String> {
    let say = |problem: String| format!("{}: {problem}", path.display());
    let bytes = fs::read(path).map_err(|error| say(error.to_string()))?;
    let (json, own) = open(&bytes).map_err(say)?;
    let folder = path.parent().unwrap_or(Path::new("."));
    let mut file =
        File { json, buffers: Vec::new(), folder, pictures: HashMap::new(), notes: Vec::new(), size };
    file.read(own, first_skin).map_err(say)
}

/// The description, and the numbers if they are in the same file.
fn open(bytes: &[u8]) -> Result<(Value, Option<Vec<u8>>), String> {
    let parse =
        |bytes: &[u8]| serde_json::from_slice(bytes).map_err(|error| format!("this is no glTF: {error}"));
    if !bytes.starts_with(b"glTF") {
        return Ok((parse(bytes)?, None));
    }
    let word = |at: usize| {
        let four = bytes.get(at..at + 4).ok_or("the file ends too early")?;
        Ok::<_, String>(u32::from_le_bytes([four[0], four[1], four[2], four[3]]) as usize)
    };
    if word(4)? != 2 {
        return Err("only version 2 of glTF is known. Export it again as glTF 2.0".to_owned());
    }
    let (mut at, mut json, mut own) = (12, None, None);
    while at + 8 <= bytes.len() {
        let (length, kind) = (word(at)?, word(at + 4)?);
        let part = bytes.get(at + 8..at + 8 + length).ok_or("the file ends too early")?;
        match kind {
            0x4E4F_534A => json = Some(parse(part)?),
            0x004E_4942 => own = Some(part.to_vec()),
            _ => {}
        }
        at += 8 + length;
    }
    Ok((json.ok_or("the file has no description in it")?, own))
}

pub fn number(value: &Value, name: &str) -> Option<usize> {
    value.get(name)?.as_u64().map(|v| v as usize)
}

pub fn list<'a>(value: &'a Value, name: &str) -> &'a [Value] {
    value.get(name).and_then(Value::as_array).map_or(&[], Vec::as_slice)
}

pub fn numbers<const N: usize>(value: &Value, name: &str, or: [f64; N]) -> [f64; N] {
    let found = list(value, name);
    if found.len() < N { or } else { std::array::from_fn(|i| found[i].as_f64().unwrap_or(or[i])) }
}

/// What `%20` stands for.
fn plain(name: &str) -> String {
    let bytes = name.as_bytes();
    let (mut out, mut at) = (Vec::new(), 0);
    while at < bytes.len() {
        let code = (bytes[at] == b'%').then(|| name.get(at + 1..at + 3)).flatten();
        match code.and_then(|code| u8::from_str_radix(code, 16).ok()) {
            Some(byte) => (out.push(byte), at += 3).1,
            None => (out.push(bytes[at]), at += 1).1,
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

impl File<'_> {
    fn part<'b>(&'b self, kind: &str, index: usize) -> Result<&'b Value, String> {
        list(&self.json, kind)
            .get(index)
            .ok_or_else(|| format!("it speaks of number {index} of its {kind}, but has fewer"))
    }

    /// A file next to it. Models come from anywhere, so they do not get to name files elsewhere.
    fn beside(&self, name: &str) -> Result<Vec<u8>, String> {
        if name.starts_with("data:") {
            return Err(
                "it has files written into its text. Export it as .glb, or with separate files".to_owned()
            );
        }
        let name = plain(name);
        let path = Path::new(&name);
        if path
            .components()
            .any(|part| !matches!(part, std::path::Component::Normal(_) | std::path::Component::CurDir))
        {
            return Err(format!("it wants the file {name}, which is outside its own folder"));
        }
        let path = self.folder.join(path);
        fs::read(&path).map_err(|error| format!("{}: {error}", path.display()))
    }

    fn read(&mut self, own: Option<Vec<u8>>, first_skin: usize) -> Result<Model, String> {
        if let Some(name) = list(&self.json, "extensionsRequired").iter().find_map(Value::as_str) {
            return Err(format!(
                "it needs {name}, which is not known here. Export it without compression or extensions"
            ));
        }
        let mut own = own;
        for index in 0..list(&self.json, "buffers").len() {
            let name = self.part("buffers", index)?.get("uri").and_then(Value::as_str).map(str::to_owned);
            let buffer = match name {
                Some(name) => self.beside(&name)?,
                None => own.take().ok_or("the numbers of the model are missing")?,
            };
            self.buffers.push(buffer);
        }
        let materials: Vec<Value> = list(&self.json, "materials").to_vec();
        let (mut skins, mut looks, mut thin) = (Vec::new(), Vec::new(), Vec::new());
        for (index, material) in materials.iter().enumerate() {
            looks.push(self.look(material, index, first_skin, &mut skins, &mut thin)?);
        }
        let mut corners = Vec::new();
        let scene = number(&self.json, "scene").unwrap_or(0);
        let roots: Vec<usize> = match list(&self.json, "scenes").get(scene) {
            Some(scene) => {
                list(scene, "nodes").iter().filter_map(Value::as_u64).map(|v| v as usize).collect()
            }
            None => (0..list(&self.json, "nodes").len()).collect(),
        };
        let tree = Tree::read(&self.json, self.size)?;
        let mut skeleton = Skeleton::default();
        let mut nodes = roots;
        while let Some(node) = nodes.pop() {
            self.node(node, &tree, &looks, &mut skeleton, &mut corners)?;
            let below = list(self.part("nodes", node)?, "children").iter().filter_map(Value::as_u64);
            nodes.extend(below.map(|v| v as usize));
        }
        if corners.is_empty() {
            return Err("there is no mesh in it".to_owned());
        }
        let mut notes = std::mem::take(&mut self.notes);
        let row = |index: usize, wide: usize| self.numbers(index, wide);
        let (bones, takes, new) = finish(skeleton, &tree, &self.json, row, &mut notes)?;
        for corner in corners.iter_mut().filter(|_| !bones.is_empty()) {
            corner.paint.bones = corner.paint.bones.map(|bone| new[usize::from(bone)]);
        }
        notes.dedup();
        let (corners, order) = join(corners.into_iter());
        Ok(Model { corners, order, skins, thin, bones, takes, notes })
    }

    /// How points with a material look.
    fn look(
        &mut self,
        material: &Value,
        index: usize,
        first_skin: usize,
        skins: &mut Vec<Worn>,
        thin: &mut Vec<u8>,
    ) -> Result<Paint, String> {
        let name =
            material.get("name").and_then(Value::as_str).map_or_else(|| index.to_string(), str::to_owned);
        let none = Value::Null;
        let plain = material.get("pbrMetallicRoughness").unwrap_or(&none);
        let small = |v: f64| (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
        // Points have their colour as on a screen.
        let color = numbers(plain, "baseColorFactor", [1.0; 4])
            .map(|v| small(f64::from(powf(v.max(0.0) as f32, 1.0 / 2.2))));
        let factor = |name: &str| plain.get(name).and_then(Value::as_f64).unwrap_or(1.0);
        let glow = numbers(material, "emissiveFactor", [0.0; 3]).into_iter().fold(0.0, f64::max);
        let mut material_number = 0;
        let mut pictures = [None, None, None, None, None];
        let ways = [
            plain.get("baseColorTexture"),
            material.get("normalTexture"),
            plain.get("metallicRoughnessTexture"),
            material.get("occlusionTexture"),
            material.get("emissiveTexture"),
        ];
        for (slot, texture) in ways.into_iter().enumerate() {
            let Some(texture) = texture else { continue };
            if number(texture, "texCoord").unwrap_or(0) != 0 {
                self.notes.push(format!(
                    "the material {name} has a picture with places of its own. It was left out"
                ));
                continue;
            }
            let texture = self.part("textures", number(texture, "index").unwrap_or(0))?;
            let source =
                number(texture, "source").ok_or("one of its pictures has no source that is known here")?;
            pictures[slot] = Some(self.picture(source)?);
        }
        let mode = material.get("alphaMode").and_then(Value::as_str).unwrap_or("OPAQUE");
        let least = material.get("alphaCutoff").and_then(Value::as_f64).unwrap_or(0.5) as f32;
        // Without a picture of its colour there is nothing that says where the holes are.
        let holes =
            (mode != "OPAQUE" && pictures[0].is_some()).then_some(if mode == "MASK" { least } else { 0.5 });
        let mut more = extra::NONE;
        if pictures.iter().any(Option::is_some) {
            // Two materials with the same pictures share a skin. They may still differ in how they take a tint.
            let same = |worn: &Worn| {
                worn.holes == holes
                    && worn.pictures.iter().zip(&pictures).all(|(a, b)| match (a, b) {
                        (Some(a), Some(b)) => Rc::ptr_eq(a, b),
                        (a, b) => a.is_none() && b.is_none(),
                    })
            };
            let known =
                skins.iter().position(same).filter(|_| !cfg!(fault = "each_material_has_a_skin_of_its_own"));
            let earlier = &skins[..known.unwrap_or(skins.len())];
            let before: usize = earlier.iter().map(|worn| 1 + usize::from(worn.has_more())).sum();
            let number = usize::from(FIRST_SKIN) + first_skin + before;
            material_number = u8::try_from(number)
                .ok()
                .filter(|v| *v < 223)
                .ok_or("one file can have 160 skins at most, and one with holes or glow counts twice")?;
            // `cargo das art` writes these. glTF itself has no words for them that Blender knows.
            let extras = material.get("extras").unwrap_or(&none);
            let keeps = extras.get("keeps").and_then(Value::as_f64).is_some_and(|v| v > 0.0);
            let close = match extras.get("close").and_then(Value::as_str) {
                Some(wanted) => {
                    let patterns = das_model::material::NAMES;
                    let found =
                        patterns.iter().position(|own| *own == wanted && !["plain", "leaf"].contains(own));
                    let found = found.ok_or_else(|| {
                        format!(
                            "the material {name} wants {wanted} from close by. There is only {}",
                            patterns.join(", ")
                        )
                    })?;
                    let wide = pictures[0].as_ref().map_or(0, |picture| picture.width);
                    // A smaller one is stretched, and nobody could tell that later.
                    let fine = wide >= das_asset::SKIN && !cfg!(fault = "small_pictures_count_as_fine");
                    Some(if fine { extra::CLOSE_ON_FINE } else { extra::CLOSE } + found as u8)
                }
                None => None,
            };
            more = match (holes, pictures[4].is_some()) {
                (Some(_), _) => extra::HOLES,
                (None, true) if keeps => extra::KEEPS_AND_GLOWS,
                (None, false) if keeps => extra::KEEPS,
                (None, false) if close.is_some() => close.unwrap_or_default(),
                (None, true) => extra::GLOWS,
                (None, false) => {
                    let soft = extras.get("soft").and_then(Value::as_f64);
                    let soft = (soft.unwrap_or(0.0).clamp(0.0, 1.0) * f64::from(extra::SOFTEST)) as u8;
                    if soft > 0 { soft } else { extra::NONE }
                }
            };
            if holes.is_some() && material.get("doubleSided").and_then(Value::as_bool) == Some(true) {
                thin.push(material_number);
            }
            if known.is_none() {
                skins.push(Worn { name: name.clone(), pictures, holes });
            }
        }
        if mode == "BLEND" {
            self.notes.push(format!(
                "the material {name} can be seen through a little. It gets holes instead, where it is less than half there. For glass, set Item::clear in the game"
            ));
        }
        let strong = material.get("extensions").and_then(|all| all.get("KHR_materials_emissive_strength"));
        let strong =
            strong.and_then(|all| all.get("emissiveStrength")).and_then(Value::as_f64).unwrap_or(1.0);
        let glow = glow * strong / 8.0;
        let stuff =
            [small(factor("roughnessFactor")), small(factor("metallicFactor")), small(glow), material_number];
        Ok(Paint { color: [color[0], color[1], color[2], more], stuff, ..Paint::default() })
    }

    fn picture(&mut self, index: usize) -> Result<Rc<Picture>, String> {
        if let Some(known) = self.pictures.get(&index) {
            return Ok(known.clone());
        }
        let image = self.part("images", index)?.clone();
        let bytes = match image.get("uri").and_then(Value::as_str) {
            Some(name) => self.beside(name)?,
            None => {
                let view = number(&image, "bufferView").ok_or("one of its pictures is nowhere")?;
                let (buffer, start, length, _) = self.view(view)?;
                self.buffers[buffer][start..start + length].to_vec()
            }
        };
        let picture = Rc::new(picture(&bytes)?);
        self.pictures.insert(index, picture.clone());
        Ok(picture)
    }

    /// Which buffer, where it starts, how long it is, and the bytes from one thing to the next.
    fn view(&self, index: usize) -> Result<(usize, usize, usize, Option<usize>), String> {
        let view = self.part("bufferViews", index)?;
        let buffer = number(view, "buffer").unwrap_or(0);
        let (start, length) =
            (number(view, "byteOffset").unwrap_or(0), number(view, "byteLength").unwrap_or(0));
        let there = self.buffers.get(buffer).map_or(0, Vec::len);
        if start.checked_add(length).is_none_or(|end| end > there) {
            return Err(
                "some of its numbers are missing. Copy the model again with all of its files".to_owned()
            );
        }
        Ok((buffer, start, length, number(view, "byteStride")))
    }

    /// A row of things with `wide` numbers each.
    fn numbers(&self, index: usize, wide: usize) -> Result<Vec<f32>, String> {
        let accessor = self.part("accessors", index)?;
        if accessor.get("sparse").is_some() {
            return Err("it has sparse numbers, which are not known here. Export it without them".to_owned());
        }
        let count = number(accessor, "count").unwrap_or(0);
        let kind = number(accessor, "componentType").unwrap_or(0);
        let bytes = match kind {
            5120 | 5121 => 1,
            5122 | 5123 => 2,
            5125 | 5126 => 4,
            _ => return Err(format!("it has numbers of kind {kind}, which glTF does not have")),
        };
        let own = match accessor.get("type").and_then(Value::as_str) {
            Some("SCALAR") => 1,
            Some("VEC2") => 2,
            Some("VEC3") => 3,
            Some("VEC4") => 4,
            _ => 16,
        };
        let (buffer, start, length, step) =
            self.view(number(accessor, "bufferView").ok_or("a row of numbers is empty")?)?;
        let step = step.unwrap_or(own * bytes);
        let first = number(accessor, "byteOffset").unwrap_or(0);
        let last = count
            .checked_sub(1)
            .map_or(Some(0), |n| n.checked_mul(step)?.checked_add(first)?.checked_add(own * bytes))
            .unwrap_or(usize::MAX);
        if last > length || own < wide {
            return Err("one of its rows of numbers is too short".to_owned());
        }
        let whole = accessor.get("normalized").and_then(Value::as_bool).unwrap_or(false);
        let data = &self.buffers[buffer][start..start + length];
        let mut out = Vec::with_capacity(count * wide);
        for i in 0..count {
            for c in 0..wide {
                let at = first + i * step + c * bytes;
                let (value, most) = match kind {
                    5120 => (f32::from(data[at] as i8), 127.0),
                    5121 => (f32::from(data[at]), 255.0),
                    5122 => (f32::from(i16::from_le_bytes([data[at], data[at + 1]])), 32767.0),
                    5123 => (f32::from(u16::from_le_bytes([data[at], data[at + 1]])), 65535.0),
                    5125 => {
                        (u32::from_le_bytes([data[at], data[at + 1], data[at + 2], data[at + 3]]) as f32, 1.0)
                    }
                    _ => (f32::from_le_bytes([data[at], data[at + 1], data[at + 2], data[at + 3]]), 1.0),
                };
                if !value.is_finite() {
                    return Err("one of its numbers is not a number".to_owned());
                }
                out.push(if whole { value / most } else { value });
            }
        }
        Ok(out)
    }

    /// The same for whole numbers, which can be too large for the other way.
    fn order(&self, index: usize) -> Result<Vec<u32>, String> {
        let accessor = self.part("accessors", index)?;
        if number(accessor, "componentType") != Some(5125) {
            return Ok(self.numbers(index, 1)?.into_iter().map(|v| v as u32).collect());
        }
        let (buffer, start, length, _) =
            self.view(number(accessor, "bufferView").ok_or("a row of numbers is empty")?)?;
        let (first, count) =
            (number(accessor, "byteOffset").unwrap_or(0), number(accessor, "count").unwrap_or(0));
        let end = count.checked_mul(4).and_then(|bytes| bytes.checked_add(first));
        if end.is_none_or(|end| end > length) {
            return Err("one of its rows of numbers is too short".to_owned());
        }
        let bytes = self.buffers[buffer][start + first..][..count * 4].as_chunks::<4>().0.iter();
        Ok(bytes.map(|v| u32::from_le_bytes(*v)).collect())
    }

    fn node(
        &mut self,
        index: usize,
        tree: &Tree,
        looks: &[Paint],
        skeleton: &mut Skeleton,
        out: &mut Vec<Corner>,
    ) -> Result<(), String> {
        let node = self.part("nodes", index)?.clone();
        let Some(mesh) = number(&node, "mesh") else { return Ok(()) };
        let mut place = tree.place(index);
        let hold = if let Some(skin) = number(&node, "skin") {
            let skin = self.part("skins", skin)?;
            let joints = list(skin, "joints").iter().filter_map(Value::as_u64).map(|v| v as usize);
            let joints: Vec<usize> = joints.collect();
            let binds = match number(skin, "inverseBindMatrices") {
                Some(row) => self.numbers(row, 16)?,
                None => [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0]
                    .repeat(joints.len()),
            };
            if binds.len() < joints.len() * 16 {
                return Err("some of its bones have no place".to_owned());
            }
            let binds: Vec<Move> = binds
                .as_chunks::<16>()
                .0
                .iter()
                .map(|m| std::array::from_fn(|row| std::array::from_fn(|c| f64::from(m[c * 4 + row]))))
                .collect();
            let (bones, rest) = skeleton.skin(tree, &joints, &binds)?;
            place = rest;
            Hold::Skin(bones)
        } else {
            let has_skins = !list(&self.json, "skins").is_empty();
            skeleton.stiff(tree, index, has_skins)?.map_or(Hold::Nothing, Hold::One)
        };
        let mesh = self.part("meshes", mesh)?.clone();
        for part in list(&mesh, "primitives") {
            self.triangles(part, &place, &hold, looks, out)?;
        }
        Ok(())
    }

    /// For each point the bones it hangs on, and how much on each. The weights always add up to 255.
    fn hung(&mut self, rows: &Value, hold: &Hold, count: usize) -> Result<Vec<Hung>, String> {
        let bones = match hold {
            Hold::Nothing => return Ok(Vec::new()),
            Hold::One(bone) => return Ok(vec![([*bone; 4], [255, 0, 0, 0]); count]),
            Hold::Skin(bones) => bones,
        };
        let (Some(joints), Some(weights)) = (number(rows, "JOINTS_0"), number(rows, "WEIGHTS_0")) else {
            return Ok(vec![([bones[0]; 4], [255, 0, 0, 0]); count]);
        };
        if rows.get("JOINTS_1").is_some() {
            self.notes.push(
                "some of its points hang on more than four bones. The first four were taken".to_owned(),
            );
        }
        let (joints, weights) = (self.numbers(joints, 4)?, self.numbers(weights, 4)?);
        if joints.len() < count * 4 || weights.len() < count * 4 {
            return Err("some of its points hang on nothing".to_owned());
        }
        let points = joints.as_chunks::<4>().0.iter().zip(weights.as_chunks::<4>().0).take(count);
        let points = points.map(|(joints, weights)| {
            let sum: f32 = weights.iter().map(|w| w.max(0.0)).sum();
            let mut small =
                weights.map(|w| if sum > 0.0 { (w.max(0.0) / sum * 255.0).round() as i32 } else { 0 });
            // What rounding took or gave goes to the strongest.
            let strongest = (0..4).max_by_key(|i| (small[*i], 3 - i)).unwrap_or(0);
            small[strongest] += 255 - small.iter().sum::<i32>();
            let mut out = [bones[0]; 4];
            for i in (0..4).filter(|i| small[*i] > 0) {
                out[i] = *bones
                    .get(joints[i] as usize)
                    .ok_or("some of its points hang on a bone that is not there")?;
            }
            Ok((out, small.map(|w| w.clamp(0, 255) as u8)))
        });
        points.collect()
    }

    fn triangles(
        &mut self,
        part: &Value,
        place: &Move,
        hold: &Hold,
        looks: &[Paint],
        out: &mut Vec<Corner>,
    ) -> Result<(), String> {
        if number(part, "mode").unwrap_or(4) != 4 {
            self.notes.push("a part of it is made of lines, points or strips. It was left out".to_owned());
            return Ok(());
        }
        let Some(rows) = part.get("attributes") else { return Ok(()) };
        let at = self.numbers(number(rows, "POSITION").ok_or("a mesh has no positions")?, 3)?;
        let facing = number(rows, "NORMAL").map(|row| self.numbers(row, 3)).transpose()?;
        let uv = number(rows, "TEXCOORD_0").map(|row| self.numbers(row, 2)).transpose()?;
        let count = at.len() / 3;
        let order = match number(part, "indices") {
            Some(row) => self.order(row)?,
            None => (0..count as u32).collect(),
        };
        if order.iter().any(|i| *i as usize >= count)
            || facing.as_ref().is_some_and(|row| row.len() < count * 3)
            || uv.as_ref().is_some_and(|row| row.len() < count * 2)
        {
            return Err("a triangle has a corner that is not there".to_owned());
        }
        let paints = self.hung(rows, hold, count)?;
        let grey = Paint { color: [200, 200, 200, 255], stuff: [200, 0, 0, 0], ..Paint::default() };
        let paint = number(part, "material").and_then(|index| looks.get(index)).copied().unwrap_or(grey);
        let get = |row: &[f32], i: u32| {
            Vec3::new(row[i as usize * 3], row[i as usize * 3 + 1], row[i as usize * 3 + 2])
        };
        let moved = |v: Vec3, along: f64| apply(place, v.to_array().map(f64::from), along);
        // Facings turn with the surface even if it is stretched, and a mirrored mesh is inside out.
        let axes: [Vec3; 3] =
            std::array::from_fn(|c| Vec3::new(place[0][c] as f32, place[1][c] as f32, place[2][c] as f32));
        let bends = [axes[1].cross(axes[2]), axes[2].cross(axes[0]), axes[0].cross(axes[1])];
        let mirrored = axes[0].dot(bends[0]) < 0.0;
        let sign = if mirrored { -1.0 } else { 1.0 };
        for t in order.as_chunks::<3>().0 {
            let t = if mirrored { [t[0], t[2], t[1]] } else { [t[0], t[1], t[2]] };
            let [a, b, c] = t.map(|i| moved(get(&at, i), 1.0));
            let flat = (b - a).cross(c - a).direction_or(Vec3::Y);
            let mut places =
                t.map(|i| uv.as_ref().map_or([0.0; 2], |row| [row[i as usize * 2], row[i as usize * 2 + 1]]));
            // The picture repeats, so whole steps change nothing, and near zero numbers are finer.
            for axis in 0..2 {
                let middle = ((places[0][axis] + places[1][axis] + places[2][axis]) / 3.0).floor();
                places.iter_mut().for_each(|place| place[axis] -= middle);
            }
            if places.iter().flatten().any(|v| v.abs() > UV_REACH) {
                return Err(format!(
                    "a picture repeats more than {UV_REACH} times across one triangle. Cut the triangle up"
                ));
            }
            for (k, at) in [a, b, c].into_iter().enumerate() {
                let facing = facing.as_ref().map_or(flat, |row| {
                    let n = get(row, t[k]);
                    ((bends[0] * n.x + bends[1] * n.y + bends[2] * n.z) * sign).direction_or(flat)
                });
                let (bones, weights) = paints.get(t[k] as usize).copied().unwrap_or_default();
                out.push(Corner { at, facing, uv: places[k], paint: Paint { bones, weights, ..paint } });
            }
        }
        Ok(())
    }
}

fn picture(bytes: &[u8]) -> Result<Picture, String> {
    /// Larger pictures are made smaller anyway.
    const LARGEST: usize = 16_384;
    let (width, height, parts, data) = if bytes.starts_with(&[0x89, b'P', b'N', b'G']) {
        let mut reader = png::Decoder::new(std::io::Cursor::new(bytes));
        reader.set_transformations(png::Transformations::normalize_to_color8());
        let mut reader = reader.read_info().map_err(|error| format!("a picture is damaged: {error}"))?;
        let mut data = vec![0; reader.output_buffer_size().ok_or("a picture is too large")?];
        let info = reader.next_frame(&mut data).map_err(|error| format!("a picture is damaged: {error}"))?;
        (info.width as usize, info.height as usize, info.color_type.samples(), data)
    } else if bytes.starts_with(&[0xFF, 0xD8]) {
        let mut reader = zune_jpeg::JpegDecoder::new(zune_jpeg::zune_core::bytestream::ZCursor::new(bytes));
        let data = reader.decode().map_err(|error| format!("a picture is damaged: {error}"))?;
        let info = reader.info().ok_or("a picture has no size")?;
        let (width, height) = (usize::from(info.width), usize::from(info.height));
        (width, height, data.len() / (width * height).max(1), data)
    } else {
        return Err("one of its pictures is neither PNG nor JPEG. Save it as one of these".to_owned());
    };
    if width == 0 || height == 0 || width > LARGEST || height > LARGEST || data.len() < width * height * parts
    {
        return Err(format!("one of its pictures is {width} by {height} pixels. {LARGEST} is the most"));
    }
    let pixel = |p: &[u8]| match parts {
        1 => [p[0], p[0], p[0], 255],
        2 => [p[0], p[0], p[0], p[1]],
        3 => [p[0], p[1], p[2], 255],
        _ => [p[0], p[1], p[2], p[3]],
    };
    let pixels = data.chunks_exact(parts.max(1)).take(width * height).map(pixel).collect();
    Ok(Picture { width, height, pixels })
}
