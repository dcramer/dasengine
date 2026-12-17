//! Imported models on their way in: from the first bytes of a file until all of it is there.

use crate::{CopyKind, MeshId, Renderer, RoughPart};
use das_asset::{Arriving, Bone, Contents, FIRST_SKIN, Outline, POINT_BYTES, Packed, Part, Size, Take};
use std::{cell::RefCell, collections::VecDeque, rc::Rc};

/// A file of imported models. It can be asked for its shapes at any time, and knows more of them the more of it has
/// arrived. Copies of this are all the same file.
#[derive(Clone, Default)]
pub struct Pack(Rc<RefCell<Inside>>);

#[derive(Default)]
struct Inside {
    arriving: Arriving,
    waiting: VecDeque<Part>,
    contents: Contents,
    first_skin: u8,
    /// For every shape, its levels from fine to coarse that are there.
    levels: Vec<Vec<Option<MeshId>>>,
    moving: Vec<Rc<Moving>>,
    parts: usize,
}

/// The bones of a shape and its movements, for `das_motion`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Moving {
    pub bones: Vec<Bone>,
    pub takes: Vec<Take>,
}

impl Moving {
    pub fn bone(&self, name: &str) -> Option<usize> {
        self.bones.iter().position(|bone| bone.name == name)
    }

    pub fn take(&self, name: &str) -> Option<usize> {
        self.takes.iter().position(|take| take.name == name)
    }
}

/// Whatever takes the parts of a file.
pub trait Card {
    /// Makes room for so many skins, and says which material the first of them is.
    fn add_skins(&mut self, count: usize) -> Result<u8, String>;
    fn fill_skin(&mut self, material: u8, number: usize, size: &Size);
    fn add_packed(&mut self, mesh: &Packed) -> MeshId;
}

impl Card for Renderer {
    fn add_skins(&mut self, count: usize) -> Result<u8, String> {
        Self::add_skins(self, count)
    }

    fn fill_skin(&mut self, material: u8, number: usize, size: &Size) {
        Self::fill_skin(self, material, number, size);
    }

    fn add_packed(&mut self, mesh: &Packed) -> MeshId {
        Self::add_packed(self, mesh)
    }
}

/// Only counts what it is given. For tests that need no picture.
#[derive(Debug, Default)]
pub struct NoCard {
    pub skins: usize,
    pub meshes: u32,
}

impl Card for NoCard {
    fn add_skins(&mut self, count: usize) -> Result<u8, String> {
        self.skins += count;
        Ok(FIRST_SKIN + (self.skins - count) as u8)
    }

    fn fill_skin(&mut self, _: u8, _: usize, _: &Size) {}

    fn add_packed(&mut self, _: &Packed) -> MeshId {
        self.meshes += 1;
        MeshId(self.meshes - 1)
    }
}

/// A level is used from where it is off by this part of the distance. At 1440 lines that is less than a pixel.
const OFF: f32 = 1.0 / 1500.0;
/// Nothing is drawn where all of it would be this part of the distance.
const GONE: f32 = 1.0 / 700.0;

impl Pack {
    /// More of its file has arrived.
    pub fn more(&self, bytes: &[u8]) -> Result<(), String> {
        let mut inside = self.0.borrow_mut();
        let parts = inside.arriving.more(bytes)?;
        inside.waiting.extend(parts);
        Ok(())
    }

    /// Hands one part of what has arrived to the graphics card, so that a large one never holds up a picture for
    /// long. Returns whether there was any.
    pub fn take_one(&self, card: &mut impl Card) -> Result<bool, String> {
        let mut guard = self.0.borrow_mut();
        let inside = &mut *guard;
        let Some(part) = inside.waiting.pop_front() else { return Ok(false) };
        inside.parts += 1;
        match part {
            Part::Contents(contents) => {
                if !contents.skins.is_empty() {
                    inside.first_skin = card.add_skins(contents.skins.len())?;
                }
                inside.levels = contents.shapes.iter().map(|shape| vec![None; shape.errors.len()]).collect();
                inside.moving = vec![Rc::default(); contents.shapes.len()];
                inside.contents = contents;
            }
            Part::Bones { shape, bones } => Rc::make_mut(&mut inside.moving[shape]).bones = bones,
            Part::Take { shape, take } => Rc::make_mut(&mut inside.moving[shape]).takes.push(take),
            Part::Skin { skin, sizes } => {
                for (number, size) in sizes {
                    card.fill_skin(inside.first_skin + skin as u8, number, &size);
                }
            }
            Part::Level { shape, level, mut mesh } => {
                // In the file, skins are counted from the first one in it.
                for material in mesh.points.iter_mut().skip(31).step_by(POINT_BYTES) {
                    if *material >= FIRST_SKIN && !cfg!(fault = "every_file_wears_the_first_skins") {
                        *material = *material - FIRST_SKIN + inside.first_skin;
                    }
                }
                inside.levels[shape][level] = Some(card.add_packed(&mesh));
            }
        }
        Ok(true)
    }

    /// Whether nothing of its file is missing.
    pub fn is_whole(&self) -> bool {
        self.0.borrow().arriving.is_whole()
    }

    /// The names of all shapes in it. Empty until its first part is there.
    pub fn names(&self) -> Vec<String> {
        self.0.borrow().contents.shapes.iter().map(|shape| shape.name.clone()).collect()
    }

    pub fn outline(&self, name: &str) -> Option<Outline> {
        self.0.borrow().contents.shapes.iter().find(|shape| shape.name == name).cloned()
    }

    /// The bones of a shape and those of its movements that have arrived. Its bones are there before it is.
    pub fn moving(&self, name: &str) -> Option<Rc<Moving>> {
        let inside = self.0.borrow();
        let number = inside.contents.shapes.iter().position(|shape| shape.name == name)?;
        Some(inside.moving[number].clone())
    }

    /// How many parts have been taken. It changes when there is something new to ask for.
    pub fn version(&self) -> usize {
        self.0.borrow().parts
    }

    /// Copies of a shape, for [`Copies`](crate::Copies). `None` until its coarsest level is there. Ask again when
    /// [`version`](Self::version) changes.
    pub fn kind(&self, name: &str) -> Option<CopyKind> {
        let inside = self.0.borrow();
        let number = inside.contents.shapes.iter().position(|shape| shape.name == name)?;
        let (shape, levels) = (&inside.contents.shapes[number], &inside.levels[number]);
        let far = |v: das_math::Vec3| v.abs();
        let reach = far(shape.low).max(far(shape.high)).length();
        let mut out = Vec::new();
        for (level, mesh) in levels.iter().enumerate() {
            // This one is good until the next one is good enough.
            let until = shape.errors.get(level + 1).map_or(reach / GONE, |off| off / OFF);
            if let Some(mesh) = mesh {
                out.push((*mesh, until));
            }
        }
        // Nobody has looked at its skins, so it is as bright as most stone and bark. A tint goes over that.
        let rough = vec![RoughPart {
            middle: (shape.low + shape.high) * 0.5,
            size: (shape.high - shape.low) * 0.8,
            color: das_math::Vec3::new(0.45, 0.45, 0.45),
            stops: 0.6,
        }];
        (!out.is_empty()).then_some(CopyKind { levels: out, reach, casts: true, sways: 0.0, rough })
    }

    /// The level for something at a distance, for [`Body`](crate::Body).
    pub fn mesh(&self, name: &str, far: f32) -> Option<MeshId> {
        let levels = self.kind(name)?.levels;
        levels.iter().find(|(_, until)| far <= *until).or(levels.last()).map(|(mesh, _)| *mesh)
    }
}
