use das_model::{Model, layers::Materials};
use das_render::{Mesh, MeshId, Pack, Packed};

/// How much coarser a model is while a better one is made.
const COARSE: f32 = 3.5;

/// A model with all of its levels of detail.
pub(crate) fn whole(model: &Model, coarse: f32) -> Packed {
    Packed::from(&model.mesh(coarse)).with_levels()
}

/// A model that was handed to the graphics card.
#[derive(Clone, Debug)]
pub struct Loaded {
    pub model: Model,
    /// It has all of its levels of detail, and the renderer takes the one that is fine enough.
    pub mesh: MeshId,
}

/// Takes a game's models when it starts. In the browser a coarse version is there at once, and other threads
/// make the fine one, so nobody waits for it.
pub struct Models<'a> {
    load: &'a mut dyn FnMut(&Packed) -> MeshId,
    now: bool,
    /// Models that still need their fine version.
    pub(crate) unfinished: Vec<(MeshId, String)>,
    /// The engine's materials in layers and the game's own.
    pub materials: Materials,
    /// Files of imported models that were asked for.
    pub packs: Vec<(String, Pack)>,
}

impl<'a> Models<'a> {
    /// Makes each model in full right away. For tools and tests.
    pub fn finished(load: &'a mut dyn FnMut(&Packed) -> MeshId) -> Self {
        Self { load, now: true, unfinished: Vec::new(), materials: Materials::default(), packs: Vec::new() }
    }

    /// Makes only the coarse version of each. For the browser, where helpers make the fine ones, and for tests
    /// that must be quick.
    pub fn coarse_only(load: &'a mut dyn FnMut(&Packed) -> MeshId) -> Self {
        Self { load, now: false, unfinished: Vec::new(), materials: Materials::default(), packs: Vec::new() }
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
        Ok(Loaded { model, mesh })
    }

    /// A file of imported models, which `cargo das import` made: `client/assets/NAME.pack` of the game. It arrives bit
    /// by bit while the game is already running, so ask it again for its shapes when its version changes.
    pub fn pack(&mut self, name: &str) -> Pack {
        let pack = Pack::default();
        self.packs.push((name.to_owned(), pack.clone()));
        pack
    }

    /// Any other shape.
    pub fn add_mesh(&mut self, mesh: &Mesh) -> MeshId {
        (self.load)(&Packed::from(mesh).with_levels())
    }
}
