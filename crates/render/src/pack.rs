//! Imported models on their way in: from the first bytes of a file until all of it is there.

use crate::{CopyKind, MeshId, Renderer, RoughPart, SkinNumber, rays::ENOUGH, skins::SMALL};
use das_asset::{
    Arriving, Bone, Contents, FIRST_SKIN, Later, Of, Outline, POINT_BYTES, Packed, Part, Piece, SIZES,
    Sealed, Size, Take, blocks, extra,
};
use das_math::Vec3;
use std::{
    cell::RefCell,
    collections::{BTreeMap, BTreeSet, VecDeque},
    rc::Rc,
};

/// A file of imported models. It can be asked for its shapes at any time, and knows more of them the more of it has
/// arrived. Copies of this are all the same file.
///
/// A shape takes no room on the graphics card before somebody asks for it. So a game can bring many more than fit.
#[derive(Clone, Default)]
pub struct Pack(Rc<RefCell<Inside>>);

#[derive(Default)]
struct Inside {
    arriving: Arriving,
    waiting: VecDeque<Sealed>,
    contents: Contents,
    /// Which material each of its skins is on the graphics card, once a shape that wears it was asked for.
    materials: Vec<Option<(SkinNumber, bool)>>,
    asked: BTreeSet<String>,
    all_asked: bool,
    /// What nobody has asked for yet, for every shape and every skin.
    shapes_held: Vec<Vec<Sealed>>,
    skins_held: Vec<Vec<Sealed>>,
    /// The finest sizes of every skin that is worn. They stay here, because the card has them only while they are needed.
    fine: Vec<Vec<(usize, Sealed)>>,
    /// Which of its skins has a material.
    worn_as: BTreeMap<(SkinNumber, bool), usize>,
    /// Shapes that found no room.
    left_out: BTreeSet<usize>,
    /// For every shape, its levels from fine to coarse that are there.
    levels: Vec<Vec<Option<MeshId>>>,
    /// Which of them have so few triangles that rays can follow them.
    few: Vec<Vec<bool>>,
    moving: Vec<Rc<Moving>>,
    /// The mean colour of every skin that has arrived.
    means: Vec<Option<Vec3>>,
    /// For every shape the skins that it wears, or none, with the sum of the colours of their points and how many they are.
    worn: Vec<BTreeMap<Option<usize>, (Vec3, f32)>>,
    parts: usize,
    /// What lies in a second file, and how far each piece of it is on its way to us.
    later: Later,
    lies: Vec<Lies>,
    /// Which piece each level of a shape is.
    level_pieces: BTreeMap<(usize, usize), usize>,
    /// Which pieces each skin has.
    skin_pieces: Vec<Vec<usize>>,
    /// Pieces of skins that have arrived and that the card has not taken, the oldest first.
    spare: VecDeque<usize>,
}

/// How far a piece is on its way.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Lies {
    There,
    Wished,
    Coming,
    Here,
}

/// What is known about the next finer size of a skin. See [`Pack::finer`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Finer {
    /// [`Pack::sharpen`] can hand it to the card.
    Here,
    /// Somebody has to fetch this piece.
    Lies(usize),
    /// It is on its way.
    Comes,
    /// There is none, or no room for it, or the skin is from another file.
    No,
}

/// So many finer sizes of skins may wait for the card. Whoever turns around at once no longer needs what was asked for.
const SPARE: usize = 48;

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
    /// Makes room for a skin, with a second picture for its `holes` and glow or without, and says which material it is.
    fn add_skin(&mut self, holes: bool) -> Result<SkinNumber, String>;
    /// One size of a skin, or of its holes and glow if the second is true.
    fn fill_skin(&mut self, material: (SkinNumber, bool), number: usize, size: &Size);
    /// Whether there is room for the finest sizes of a skin. Those that find none now can come later: see [`Pack::sharpen`].
    fn takes_full_skin(&self, _material: (SkinNumber, bool)) -> bool {
        true
    }
    /// There is nothing finer of this skin than what the card has.
    fn has_all_of_skin(&mut self, _material: (SkinNumber, bool)) {}
    fn add_packed(&mut self, mesh: &Packed) -> MeshId;
    /// Mirrors show the second in place of the first, which has more triangles than a ray should look at.
    fn mirror_as(&mut self, _fine: MeshId, _coarse: MeshId) {}
}

impl Card for Renderer {
    fn add_skin(&mut self, holes: bool) -> Result<SkinNumber, String> {
        Self::add_skin(self, holes)
    }

    fn fill_skin(&mut self, material: (SkinNumber, bool), number: usize, size: &Size) {
        Self::fill_skin(self, material, number, size);
    }

    fn takes_full_skin(&self, material: (SkinNumber, bool)) -> bool {
        Self::takes_full_skin(self, material)
    }

    fn has_all_of_skin(&mut self, material: (SkinNumber, bool)) {
        Self::has_all_of_skin(self, material);
    }

    fn add_packed(&mut self, mesh: &Packed) -> MeshId {
        Self::add_packed(self, mesh)
    }

    fn mirror_as(&mut self, fine: MeshId, coarse: MeshId) {
        Self::mirror_as(self, fine, coarse);
    }
}

/// Only counts what it is given. For tests that need no picture.
#[derive(Debug, Default)]
pub struct NoCard {
    pub skins: usize,
    pub meshes: u32,
    /// Which mesh mirrors show in place of which.
    pub mirrored: Vec<(MeshId, MeshId)>,
}

impl Card for NoCard {
    fn add_skin(&mut self, _: bool) -> Result<SkinNumber, String> {
        self.skins += 1;
        Ok(SkinNumber::new(self.skins - 1))
    }

    fn fill_skin(&mut self, _: (SkinNumber, bool), _: usize, _: &Size) {}

    fn add_packed(&mut self, _: &Packed) -> MeshId {
        self.meshes += 1;
        MeshId(self.meshes - 1)
    }

    fn mirror_as(&mut self, fine: MeshId, coarse: MeshId) {
        self.mirrored.push((fine, coarse));
    }
}

/// A level is used from where it is off by this part of the distance. At 1440 lines that is less than a pixel.
const OFF: f32 = 1.0 / 1500.0;
/// A level is kept until this part of the distance where it begins, and of that where it ends.
const KEEPS: (f32, f32) = (0.85, 1.15);
/// Nothing is drawn where all of it would be this part of the distance.
const GONE: f32 = 1.0 / 700.0;

/// What it looks like from far away, as the eye sees it. The smallest size of a skin is one block.
fn mean(size: &Size) -> Option<Vec3> {
    let block = blocks::unpack_color(size.color.first_chunk()?);
    let sum = block.iter().fold(Vec3::ZERO, |sum, [r, g, b, _]| sum + bright([*r, *g, *b]));
    Some(sum / block.len() as f32)
}

fn bright([r, g, b]: [u8; 3]) -> Vec3 {
    Vec3::new(f32::from(r), f32::from(g), f32::from(b)) / 255.0
}

/// Which skins a mesh wears. See [`Inside::worn`].
fn wears(mesh: &Packed) -> BTreeMap<Option<usize>, (Vec3, f32)> {
    let mut worn = BTreeMap::new();
    for point in mesh.points.as_chunks::<POINT_BYTES>().0 {
        let skin = point[MATERIAL].checked_sub(FIRST_SKIN).map(usize::from);
        let own = worn.entry(skin).or_insert((Vec3::ZERO, 0.0));
        *own = (own.0 + bright([point[COLOR], point[COLOR + 1], point[COLOR + 2]]), own.1 + 1.0);
    }
    worn
}

impl Inside {
    /// The mean colour of a shape. As bright as most stone and bark while its skins are missing.
    fn color(&self, shape: usize) -> Vec3 {
        let unknown = Vec3::new(0.45, 0.45, 0.45);
        let parts = self.worn[shape].iter().map(|(skin, (sum, count))| {
            let skin = skin.map_or(Vec3::new(1.0, 1.0, 1.0), |skin| {
                self.means.get(skin).copied().flatten().unwrap_or(unknown)
            });
            (Vec3::new(sum.x * skin.x, sum.y * skin.y, sum.z * skin.z), *count)
        });
        let (sum, count) = parts.fold((Vec3::ZERO, 0.0), |(a, b), (c, d)| (a + c, b + d));
        if count > 0.0 && !cfg!(fault = "imported_models_send_grey_light") { sum / count } else { unknown }
    }

    /// Takes note of what is in the second file.
    fn list(&mut self, later: Later) {
        self.lies = vec![Lies::There; later.pieces.len()];
        for (number, piece) in later.pieces.iter().enumerate() {
            match piece.of {
                Of::Level { shape, level } => drop(self.level_pieces.insert((shape, level), number)),
                Of::Skin(skin) => self.skin_pieces[skin].push(number),
                _ => {}
            }
        }
        self.later = later;
        if self.all_asked {
            (0..self.contents.shapes.len()).for_each(|shape| self.wish_all(shape));
        }
    }

    /// This level should be fetched, unless it is here or comes already.
    fn wish(&mut self, shape: usize, level: usize) {
        if let Some(number) = self.level_pieces.get(&(shape, level))
            && self.lies[*number] == Lies::There
            && !self.left_out.contains(&shape)
        {
            self.lies[*number] = Lies::Wished;
        }
    }

    fn wish_all(&mut self, shape: usize) {
        (0..self.contents.shapes[shape].errors.len()).for_each(|level| self.wish(shape, level));
    }

    /// The finest size of a skin below `there` that comes next, and which piece it is if it has to be fetched.
    fn next_finer(&self, skin: usize, there: usize) -> Option<(usize, Option<usize>)> {
        let here = self.fine[skin].iter().map(|(finest, _)| (*finest, None));
        let far = self.skin_pieces[skin].iter().filter(|number| self.lies[**number] != Lies::Here);
        let far = far.map(|number| (self.later.pieces[*number].finest, Some(*number)));
        here.chain(far).filter(|(finest, _)| *finest < there).max_by_key(|(finest, _)| *finest)
    }

    fn is_asked(&self, shape: usize) -> bool {
        self.all_asked
            || cfg!(fault = "every_shape_takes_room")
            || self.asked.contains(&self.contents.shapes[shape].name)
    }

    fn ask(&mut self, name: &str) {
        if self.asked.contains(name) {
            return;
        }
        self.asked.insert(name.to_owned());
        if let Some(shape) = self.contents.shapes.iter().position(|shape| shape.name == name) {
            let held = std::mem::take(&mut self.shapes_held[shape]);
            held.into_iter().rev().for_each(|part| self.waiting.push_front(part));
        }
    }

    /// Puts `part` aside if nobody needs it yet.
    fn hold(&mut self, part: Sealed) -> Option<Sealed> {
        match part.of {
            Of::Level { shape, .. } if self.left_out.contains(&shape) => None,
            Of::Level { shape, .. } if !self.is_asked(shape) => {
                self.shapes_held[shape].push(part);
                None
            }
            Of::Skin(skin) if self.materials[skin].is_none() => {
                self.skins_held[skin].push(part);
                None
            }
            _ => Some(part),
        }
    }

    /// Makes room for the skins of a mesh, and makes it wear them.
    fn dress(&mut self, card: &mut impl Card, shape: usize, mesh: &mut Packed) -> Result<(), String> {
        // In the file, skins are counted from the first one in it. One with holes or glow is followed by those.
        let mut worn = BTreeSet::new();
        for point in mesh.points.as_chunks::<POINT_BYTES>().0 {
            if point[MATERIAL] >= FIRST_SKIN {
                let skin = usize::from(point[MATERIAL] - FIRST_SKIN);
                worn.insert((skin, if extra::follows(point[MORE]) { 2 } else { 1 }));
            }
        }
        for (skin, count) in worn {
            if self.materials.get(skin..skin + count).is_none() {
                return Err(format!(
                    "{} wears a skin that is not in its file",
                    self.contents.shapes[shape].name
                ));
            }
            if self.materials[skin].is_some() {
                continue;
            }
            let material = card.add_skin(count > 1).map_err(|problem| {
                self.left_out.insert(shape);
                format!("There is no room for {}: {problem}", self.contents.shapes[shape].name)
            })?;
            for number in skin..skin + count {
                self.materials[number] = Some((material, number > skin));
                self.worn_as.insert((material, number > skin), number);
                self.waiting.extend(std::mem::take(&mut self.skins_held[number]));
            }
        }
        for point in mesh.points.as_chunks_mut::<POINT_BYTES>().0 {
            if point[MATERIAL] >= FIRST_SKIN && !cfg!(fault = "every_file_wears_the_first_skins") {
                let skin = usize::from(point[MATERIAL] - FIRST_SKIN);
                let number = self.materials[skin].map_or(SkinNumber::new(0), |(number, _)| number);
                let [_, metal, _, material] = &mut point[STUFF..=MATERIAL] else { unreachable!() };
                number.write(metal, material);
            }
        }
        Ok(())
    }
}

/// Where in a point of a packed mesh its material is, and whether its skin has more to it.
const STUFF: usize = 28;
const MATERIAL: usize = 31;
const COLOR: usize = 24;
const MORE: usize = 27;

/// A level that is here, and from where to where it is the right one.
#[derive(Clone, Copy)]
struct Near {
    mesh: MeshId,
    from: f32,
    until: f32,
}

/// The level for a distance, from fine to coarse. If the right one is not here yet, a finer one is better than a coarser.
fn best(levels: &[Near], far: f32) -> Option<MeshId> {
    let next = levels.iter().position(|level| far <= level.until).unwrap_or(levels.len().checked_sub(1)?);
    let finer = next.checked_sub(1).filter(|_| far < levels[next].from);
    Some(levels[finer.unwrap_or(next)].mesh)
}

impl Pack {
    /// Asks for a shape before it is needed, so that it is there when it is. [`mesh`](Self::mesh) and
    /// [`kind`](Self::kind) do that too.
    pub fn ask(&self, name: &str) {
        self.0.borrow_mut().ask(name);
    }

    /// Asks for everything in the file. For tools and tests.
    pub fn ask_all(&self) {
        let inside = &mut *self.0.borrow_mut();
        inside.all_asked = true;
        let held = inside.shapes_held.iter_mut().flat_map(std::mem::take);
        inside.waiting.extend(held);
        (0..inside.contents.shapes.len()).for_each(|shape| inside.wish_all(shape));
    }

    /// More of its file has arrived.
    pub fn more(&self, bytes: &[u8]) -> Result<(), String> {
        let mut inside = self.0.borrow_mut();
        let parts = inside.arriving.more_sealed(bytes)?;
        inside.waiting.extend(parts);
        Ok(())
    }

    /// Whether something has arrived that is not on the graphics card yet.
    pub fn has_waiting(&self) -> bool {
        !self.0.borrow().waiting.is_empty()
    }

    /// Hands one part of what has arrived and was asked for to the graphics card, so that a large one never holds up a picture for
    /// long. Returns whether there was any.
    pub fn take_one(&self, card: &mut impl Card) -> Result<bool, String> {
        let mut guard = self.0.borrow_mut();
        let inside = &mut *guard;
        let part = loop {
            let Some(part) = inside.waiting.pop_front() else { return Ok(false) };
            if let Some(part) = inside.hold(part) {
                break part;
            }
        };
        inside.parts += 1;
        match part.open()? {
            Part::Contents(contents) => {
                inside.materials = vec![None; contents.skins.len()];
                inside.skins_held = contents.skins.iter().map(|_| Vec::new()).collect();
                inside.fine = contents.skins.iter().map(|_| Vec::new()).collect();
                inside.shapes_held = contents.shapes.iter().map(|_| Vec::new()).collect();
                inside.levels = contents.shapes.iter().map(|shape| vec![None; shape.errors.len()]).collect();
                inside.few = contents.shapes.iter().map(|shape| vec![false; shape.errors.len()]).collect();
                inside.moving = vec![Rc::default(); contents.shapes.len()];
                inside.means = vec![None; contents.skins.len()];
                inside.worn = vec![BTreeMap::new(); contents.shapes.len()];
                inside.skin_pieces = vec![Vec::new(); contents.skins.len()];
                inside.contents = contents;
            }
            Part::Later(later) => inside.list(later),
            Part::Bones { shape, bones } => Rc::make_mut(&mut inside.moving[shape]).bones = bones,
            Part::Take { shape, take } => Rc::make_mut(&mut inside.moving[shape]).takes.push(take),
            Part::Skin { skin, sizes } => {
                let Some(material) = inside.materials[skin] else { return Ok(true) };
                let finest = sizes.iter().map(|(number, _)| *number).min().unwrap_or(SIZES);
                let takes = finest >= SMALL || card.takes_full_skin(material);
                for (number, size) in sizes {
                    if number + 1 == SIZES {
                        inside.means[skin] = mean(&size);
                    }
                    if number >= SMALL || takes {
                        card.fill_skin(material, number, &size);
                    }
                }
                if finest < SMALL {
                    inside.fine[skin].push((finest, part));
                }
            }
            Part::Level { shape, level, mut mesh } => {
                if inside.worn[shape].is_empty() {
                    inside.worn[shape] = wears(&mesh);
                }
                inside.dress(card, shape, &mut mesh)?;
                let levels = &mut inside.levels[shape];
                levels[level] = Some(card.add_packed(&mesh));
                inside.few[shape][level] = mesh.order.len() / 3 <= ENOUGH as usize;
                // They come from coarse to fine, but a finer one of these may have come since.
                let few =
                    levels.iter().zip(&inside.few[shape]).position(|(mesh, few)| *few && mesh.is_some());
                // The coarsest, if all of them have many.
                let few = few.or(levels.iter().rposition(Option::is_some));
                #[cfg(fault = "mirrors_miss_fine_models")]
                let few = few.filter(|_| false);
                if let Some(few) = few
                    && let Some(coarse) = levels[few]
                {
                    levels[..few].iter().flatten().for_each(|fine| card.mirror_as(*fine, coarse));
                }
            }
        }
        Ok(true)
    }

    /// Brings the next finer size of a skin that is one of [`Renderer::wanted_skins`]. `there` is the finest that the card has.
    /// Returns whether it did. Nothing happens if the skin is from another file, or has not arrived so far.
    pub fn sharpen(
        &self,
        card: &mut impl Card,
        material: (SkinNumber, bool),
        there: usize,
    ) -> Result<bool, String> {
        if self.finer(card, material, there) != Finer::Here {
            return Ok(false);
        }
        let inside = &mut *self.0.borrow_mut();
        let Some(skin) = inside.worn_as.get(&material).copied() else { return Ok(false) };
        let here = inside.fine[skin].iter().enumerate().filter(|(_, (finest, _))| *finest < there);
        let Some((at, _)) = here.max_by_key(|(_, (finest, _))| *finest) else { return Ok(false) };
        let (finest, part) = &inside.fine[skin][at];
        let (finest, part) = (*finest, part.open()?);
        let own = inside.skin_pieces[skin].iter().find(|own| inside.later.pieces[**own].finest == finest);
        if let Some(number) = own.copied() {
            // The browser keeps what it fetched on the disk, so nothing needs to be in memory twice.
            inside.lies[number] = Lies::There;
            inside.fine[skin].remove(at);
            inside.spare.retain(|spare| *spare != number);
        }
        let Part::Skin { mut sizes, .. } = part else { return Ok(false) };
        sizes.sort_by_key(|(number, _)| std::cmp::Reverse(*number));
        for (number, size) in sizes.iter().filter(|(number, _)| *number < there) {
            card.fill_skin(material, *number, size);
        }
        Ok(true)
    }

    /// Where the next finer size of a skin is, if the card has room for it. `there` is the finest that the card has. Tells the
    /// card if there is none.
    pub fn finer(&self, card: &mut impl Card, material: (SkinNumber, bool), there: usize) -> Finer {
        let inside = &*self.0.borrow();
        let Some(skin) = inside.worn_as.get(&material) else { return Finer::No };
        let next = inside.next_finer(*skin, there);
        if next.is_none() && inside.arriving.is_whole() && inside.waiting.is_empty() {
            card.has_all_of_skin(material);
        }
        match next {
            _ if !card.takes_full_skin(material) => Finer::No,
            None => Finer::No,
            Some((_, None)) => Finer::Here,
            Some((_, Some(number))) if inside.lies[number] == Lies::Coming => Finer::Comes,
            Some((_, Some(number))) => Finer::Lies(number),
        }
    }

    /// The levels of shapes that somebody has to fetch: pieces of the second file.
    pub fn wished(&self) -> Vec<usize> {
        let lies = &self.0.borrow().lies;
        (0..lies.len()).filter(|number| lies[*number] == Lies::Wished).collect()
    }

    /// The name of the second file, and where in it a piece is.
    pub fn piece(&self, number: usize) -> Option<(u64, Piece)> {
        let later = &self.0.borrow().later;
        Some((later.name, *later.pieces.get(number)?))
    }

    /// How many bytes the second file has.
    pub fn lies_later(&self) -> usize {
        self.0.borrow().later.pieces.iter().map(|piece| piece.length).sum()
    }

    /// Somebody fetches this piece now. Either [`brought`](Self::brought) or [`missed`](Self::missed) has to follow.
    pub fn fetches(&self, number: usize) {
        if let Some(lies) = self.0.borrow_mut().lies.get_mut(number) {
            *lies = Lies::Coming;
        }
    }

    /// A piece is here, no longer squeezed.
    pub fn brought(&self, number: usize, bytes: &[u8]) -> Result<(), String> {
        let inside = &mut *self.0.borrow_mut();
        let part = inside.arriving.piece(bytes)?;
        let Some(piece) = inside.later.pieces.get(number).copied().filter(|piece| piece.of == part.of) else {
            return Err(format!("piece {number} of a file of models is something else. Load the page again"));
        };
        inside.lies[number] = Lies::Here;
        let Of::Skin(skin) = piece.of else {
            inside.waiting.push_front(part);
            return Ok(());
        };
        inside.fine[skin].push((piece.finest, part));
        inside.spare.push_back(number);
        if inside.spare.len() > SPARE
            && let Some(old) = inside.spare.pop_front()
            && let Piece { of: Of::Skin(skin), finest, .. } = inside.later.pieces[old]
        {
            inside.fine[skin].retain(|(other, _)| *other != finest);
            inside.lies[old] = Lies::There;
        }
        Ok(())
    }

    /// A piece did not arrive. If somebody still needs it, it is wished for again.
    pub fn missed(&self, number: usize) {
        let inside = &mut *self.0.borrow_mut();
        if let Some(piece) = inside.later.pieces.get(number) {
            let is_level = matches!(piece.of, Of::Level { .. });
            inside.lies[number] = if is_level { Lies::Wished } else { Lies::There };
        }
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

    /// Copies of a shape, for [`Copies`](crate::Copies). Asking for it makes all of its levels come, because some copy may be near.
    /// `None` until its coarsest level is there. Ask again when [`version`](Self::version) changes.
    pub fn kind(&self, name: &str) -> Option<CopyKind> {
        self.ask(name);
        let number = self.number(name)?;
        self.0.borrow_mut().wish_all(number);
        let inside = self.0.borrow();

        let (shape, levels) = (&inside.contents.shapes[number], &inside.levels[number]);
        let far = |v: Vec3| v.abs();
        let reach = far(shape.low).max(far(shape.high)).length();
        let mut out = Vec::new();
        for (level, mesh) in levels.iter().enumerate() {
            // This one is good until the next one is good enough.
            let until = shape.errors.get(level + 1).map_or(reach / GONE, |off| off / OFF);
            if let Some(mesh) = mesh {
                out.push((*mesh, until));
            }
        }
        let rough = vec![RoughPart {
            middle: (shape.low + shape.high) * 0.5,
            size: (shape.high - shape.low) * 0.8,
            color: inside.color(number),
            stops: 0.6,
            leaves: false,
        }];
        (!out.is_empty()).then_some(CopyKind { levels: out, reach, casts: true, sways: 0.0, rough })
    }

    fn number(&self, name: &str) -> Option<usize> {
        self.0.borrow().contents.shapes.iter().position(|shape| shape.name == name)
    }

    /// The same for something that was `before` in the picture before. It keeps that level until it is a good deal nearer or
    /// further away, or whoever stands just where one level ends would change back and forth all the time.
    pub fn mesh_after(&self, name: &str, far: f32, before: Option<MeshId>) -> Option<MeshId> {
        let levels = self.near(name, far)?;
        let kept = before.and_then(|before| levels.iter().find(|level| level.mesh == before));
        if let Some(kept) = kept.filter(|_| !cfg!(fault = "levels_change_back_and_forth")) {
            let is_last = levels.last().is_some_and(|last| last.mesh == kept.mesh);
            if far >= kept.from * KEEPS.0 && (far <= kept.until * KEEPS.1 || is_last) {
                return before;
            }
        }
        best(&levels, far)
    }

    /// The level for something at a distance, for [`Body`](crate::Body). If that is not here yet, it makes it come, and this is
    /// another one.
    pub fn mesh(&self, name: &str, far: f32) -> Option<MeshId> {
        best(&self.near(name, far)?, far)
    }

    /// The levels that are here, after it was made sure that the one for this distance comes.
    fn near(&self, name: &str, far: f32) -> Option<Vec<Near>> {
        self.ask(name);
        let number = self.number(name)?;
        let inside = &mut *self.0.borrow_mut();
        // Each is good until the error of the next can no longer be seen.
        let errors = &inside.contents.shapes[number].errors;
        let until = |level: usize| errors.get(level + 1).map_or(f32::INFINITY, |off| off / OFF);
        let from = |level: usize| if level == 0 { 0.0 } else { errors[level] / OFF };
        let here = inside.levels[number].iter().enumerate();
        let here = here.filter_map(|(level, mesh)| {
            Some(Near { mesh: (*mesh)?, from: from(level), until: until(level) })
        });
        let here: Vec<_> = here.collect();
        let level = (0..errors.len()).find(|level| far <= until(*level));
        #[cfg(not(fault = "nobody_fetches_fine_levels"))]
        if let Some(level) = level {
            inside.wish(number, level);
        }
        (!here.is_empty()).then_some(here)
    }
}
