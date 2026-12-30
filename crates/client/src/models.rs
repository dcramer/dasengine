use das_math::{Quat, Vec3};
use das_model::{Model, layers::Materials};
use das_render::{Body, Mesh, MeshId, Pack, Packed, Scene, bone};
use std::{cell::RefCell, collections::BTreeMap};

/// How much coarser a model is while a better one is made.
const COARSE: f32 = 3.5;

/// A model with all of its levels of detail.
fn whole(model: &Model, coarse: f32) -> Packed {
    Packed::from(&model.mesh(coarse)).with_levels()
}

/// A model that was handed to the graphics card.
#[derive(Clone)]
pub struct Loaded {
    pub model: Model,
    /// It has all of its levels of detail, and the renderer takes the one that is fine enough.
    pub mesh: MeshId,
    worn: Option<(Pack, String)>,
    /// The level that each body with this model had in the picture before.
    before: RefCell<BTreeMap<u64, Kept>>,
}

/// The seconds in which one level takes the place of another.
const FADES: f64 = 0.3;
/// Whoever was not seen for this many seconds does not fade.
const AWAY: f64 = 0.2;

#[derive(Clone, Copy)]
struct Kept {
    mesh: MeshId,
    seen: f64,
    /// What it was before that, and since when it is not.
    was: Option<(MeshId, f64)>,
}

impl Loaded {
    /// It looks like this shape of a file from now on, as soon as that has arrived. Its bones and spots stay those of the
    /// model text, so everything that moves it goes on as before. `cargo das art` makes such shapes, with bones of the
    /// same names.
    pub fn wear(&mut self, pack: &Pack, shape: &str) {
        self.worn = Some((pack.clone(), shape.to_owned()));
    }

    /// Makes what it wears come now, and not when it is first shown. For what must be there however full the graphics card
    /// gets, such as whoever one fights.
    pub fn ask(&self) {
        if let Some((pack, shape)) = &self.worn {
            pack.ask(shape);
        }
    }

    /// The level for a body, and the one that it takes the place of, with how much of that has happened.
    fn level(
        &self,
        pack: &Pack,
        shape: &str,
        body: &Body,
        now: f64,
    ) -> Option<(MeshId, Option<(MeshId, f32)>)> {
        let mut before = self.before.borrow_mut();
        // Those who left are not worth a list of who is still there.
        if before.len() > 2000 {
            before.clear();
        }
        let kept = before.get(&body.id).copied();
        let mesh = pack.mesh_after(shape, body.at.length(), kept.map(|kept| kept.mesh))?;
        let seen = kept.filter(|kept| (0.0..AWAY).contains(&(now - kept.seen)) && body.clear <= 0.0);
        let was = match seen {
            Some(kept) if kept.mesh != mesh => Some((kept.mesh, now)),
            Some(kept) => kept.was.filter(|(_, since)| now - since < FADES),
            None => None,
        };
        before.insert(body.id, Kept { mesh, seen: now, was });
        // It begins with a little, because none at all would mean all of it.
        Some((mesh, was.map(|(was, since)| (was, ((now - since) / FADES).clamp(0.02, 0.98) as f32))))
    }

    /// Adds it to the picture. `bones` are those of the model text, from `Pose::bones`. Without any it is stiff.
    pub fn show(&self, scene: &mut Scene, body: Body, bones: impl IntoIterator<Item = (Quat, Vec3)>) {
        let first = scene.bones.len() as u32;
        scene.bones.extend(bones.into_iter().map(|(turn, shift)| bone(turn, shift)));
        let worn = self.worn.as_ref().and_then(|(pack, shape)| {
            Some((self.level(pack, shape, &body, scene.seconds)?, pack.moving(shape)?))
        });
        let mut leaves = None;
        let mesh = match worn {
            Some(((mesh, was), moving)) => {
                leaves = was;
                // The file has its own order of bones.
                let own = scene.bones.split_off(first as usize);
                let of = |name: &str| self.model.bone(name).and_then(|number| own.get(number)).copied();
                #[cfg(fault = "worn_bones_keep_their_old_order")]
                let of = |name: &str| {
                    own.get(moving.bones.iter().position(|bone| bone.name == name).unwrap_or(0)).copied()
                };
                if !own.is_empty() {
                    scene.bones.extend(
                        moving.bones.iter().map(|one| of(&one.name).unwrap_or(bone(Quat::NONE, Vec3::ZERO))),
                    );
                }
                mesh
            }
            None => self.mesh,
        };
        let bones = first..scene.bones.len() as u32;
        let fades = leaves.map_or(body.fades, |(_, part)| part);
        if let Some((mesh, part)) = leaves {
            // One shadow is enough.
            scene.bodies.push(Body {
                mesh,
                fades: -part,
                casts: false,
                bones: bones.clone(),
                ..body.clone()
            });
        }
        scene.bodies.push(Body { mesh, fades, bones, ..body });
    }
}

/// Takes a game's models when it starts. In the browser a coarse version is there at once, and other threads
/// make the fine one, so nobody waits for it.
pub struct Models<'a> {
    load: &'a mut dyn FnMut(&Packed) -> MeshId,
    now: bool,
    /// Models that still need their fine version.
    pub unfinished: Vec<(MeshId, String)>,
    /// Meshes that still need their coarser levels.
    pub even: Vec<(MeshId, Packed)>,
    /// The engine's materials in layers and the game's own.
    pub materials: Materials,
    /// Files of imported models that were asked for.
    pub packs: Vec<(String, Pack)>,
}

impl<'a> Models<'a> {
    /// Makes each model in full right away. For tools and tests.
    pub fn finished(load: &'a mut dyn FnMut(&Packed) -> MeshId) -> Self {
        Self {
            load,
            now: true,
            unfinished: Vec::new(),
            even: Vec::new(),
            materials: Materials::default(),
            packs: Vec::new(),
        }
    }

    /// Makes only the coarse version of each. For the browser, where helpers make the fine ones, and for tests
    /// that must be quick.
    pub fn coarse_only(load: &'a mut dyn FnMut(&Packed) -> MeshId) -> Self {
        Self {
            load,
            now: false,
            unfinished: Vec::new(),
            even: Vec::new(),
            materials: Materials::default(),
            packs: Vec::new(),
        }
    }

    /// The fine version of a model that is [`unfinished`](Self::unfinished), with all of its levels. This takes long, so
    /// another thread does it. `materials` is what [`Materials::added`] gives.
    ///
    /// # Errors
    /// If a line of either text means nothing. It says which.
    pub fn fine(text: &str, materials: &str) -> Result<Packed, String> {
        let mut known = Materials::default();
        known.add(materials)?;
        Ok(whole(&Model::read_with(text, &known)?, 1.0))
    }

    /// Adds the game's own materials in layers. Before the models that use them.
    pub fn add_materials(&mut self, text: &str) -> Result<(), String> {
        self.materials.add(text)
    }

    /// A model from its text. The ones added first get their fine version first.
    pub fn add(&mut self, text: &str) -> Result<Loaded, String> {
        let model = Model::read_with(text, &self.materials)?;
        let mesh = (self.load)(&whole(&model, if self.now { 1.0 } else { COARSE }));
        if !self.now {
            self.unfinished.push((mesh, text.to_owned()));
        }
        Ok(Loaded { model, mesh, worn: None, before: RefCell::default() })
    }

    /// A file of imported models, which `cargo das import` made: `client/assets/NAME.pack` of the game. It arrives bit
    /// by bit while the game is already running, so ask it again for its shapes when its version changes.
    /// Whoever asks for the same file again gets the same one, which is loaded once.
    pub fn pack(&mut self, name: &str) -> Pack {
        let known =
            self.packs.iter().find(|(known, _)| known == name && !cfg!(fault = "every_wish_loads_again"));
        if let Some((_, pack)) = known {
            return pack.clone();
        }
        let pack = Pack::default();
        self.packs.push((name.to_owned(), pack.clone()));
        pack
    }

    /// Any other shape. It is there at once, and in the browser its coarser levels follow, because they take up to 0.2
    /// seconds.
    pub fn add_mesh(&mut self, mesh: &Mesh) -> MeshId {
        let packed = Packed::from(mesh);
        if self.now {
            return (self.load)(&packed.with_levels());
        }
        let id = (self.load)(&packed);
        self.even.push((id, packed));
        id
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A hall of 17 exhibits asked for each of its files up to three times, and loaded them as often.
    #[test]
    fn a_file_is_loaded_once_however_often_it_is_asked_for() {
        let mut load = |_: &Packed| MeshId(0);
        let mut models = Models::finished(&mut load);
        for name in ["people", "brood", "people", "brood", "people"] {
            models.pack(name);
        }
        let names: Vec<&str> = models.packs.iter().map(|(name, _)| name.as_str()).collect();
        assert_eq!(names, ["people", "brood"]);
    }
}
