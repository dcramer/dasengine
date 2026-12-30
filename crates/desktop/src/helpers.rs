//! Threads that make meshes and sounds while the game is running: the fine version of every model when it starts, and whatever
//! the game orders later, such as new ground.

use crate::{AssetStore, clock, queue::Queue};
use das_client::{
    Models, Take, View,
    allowance::{Allowance, Urgent},
};
use das_render::{MeshId, Packed, RayShape, Renderer, Unshaped};
use das_sound::{Clips, Sound};
use std::{
    collections::VecDeque,
    panic::{AssertUnwindSafe, catch_unwind},
    path::PathBuf,
    sync::{
        Arc,
        mpsc::{Receiver, Sender, channel},
    },
};

/// More helpers than this only wait for each other.
const MOST: usize = 4;

/// The picture and the world need a processor each.
fn count() -> usize {
    std::thread::available_parallelism().map_or(1, usize::from).saturating_sub(2).clamp(1, MOST)
}

enum Work {
    Sound(Take, Arc<Clips>),
    Clips(PathBuf),
    Model(MeshId, String),
    Levels(MeshId, Packed),
    Order(MeshId, Vec<u8>),
    Shape(Unshaped),
}

enum Done {
    /// Which sound it is, and one take of it.
    Sound(usize, Vec<f32>),
    Clips(Clips),
    Mesh(MeshId, Packed, RayShape),
    /// What rays hit of a mesh, and of which version of it.
    Shape(MeshId, u32, RayShape),
}

/// With each answer: whether the work was a sound, which no picture waits for.
struct Answer {
    is_sound: bool,
    done: Result<Done, String>,
}

fn mesh(id: MeshId, packed: Packed) -> Done {
    let shape = RayShape::of(&packed);
    Done::Mesh(id, packed, shape)
}

fn make<V: View>(work: Work, materials: &str) -> Result<Done, String> {
    Ok(match work {
        Work::Sound(Take { number, take, name, text, .. }, clips) => {
            let sound = Sound::read(&text)?.into_iter().find(|sound| sound.name == name);
            let sound = sound.ok_or_else(|| format!("there is no sound {name} any more"))?;
            Done::Sound(number, sound.take_with(take, &clips))
        }
        Work::Clips(path) => {
            let explain = |problem: String| {
                format!("{}: {problem}. Make it again with: cargo das import", path.display())
            };
            let bytes = std::fs::read(&path).map_err(|error| explain(error.to_string()))?;
            Done::Clips(Clips::read(&bytes).map_err(explain)?)
        }
        Work::Model(id, text) => mesh(id, Models::fine(&text, materials)?),
        Work::Levels(id, packed) => mesh(id, packed.with_levels()),
        Work::Order(id, bytes) => mesh(id, V::help(&bytes)?),
        Work::Shape(Unshaped { id, version, mesh }) => Done::Shape(id, version, RayShape::of(&mesh)),
    })
}

/// What a panic said.
fn words(panic: &(dyn std::any::Any + Send)) -> &str {
    let text = panic.downcast_ref::<String>().map(String::as_str);
    text.or(panic.downcast_ref::<&str>().copied()).unwrap_or("it does not say why")
}

/// All that they are asked for when the game starts.
pub struct Start {
    pub models: Vec<(MeshId, String)>,
    pub meshes: Vec<(MeshId, Packed)>,
    pub sounds: Vec<Take>,
    pub clips: Option<String>,
    pub materials: String,
}

/// The side of the thread that draws.
pub struct Helpers {
    line: Arc<Queue<Work>>,
    from: Receiver<Answer>,
    /// Sounds that wait for the recordings in them.
    late: Vec<Take>,
    finished: VecDeque<(MeshId, Packed, RayShape)>,
    /// Models that are not back, and sounds.
    waited_for: usize,
    sounds: usize,
}

impl Helpers {
    pub fn start<V: View>(start: Start, store: &AssetStore, problems: &mut Vec<String>) -> Self {
        let (to, from): (Sender<Answer>, _) = channel();
        let Start { models, meshes, sounds, clips, materials } = start;
        let materials: Arc<str> = materials.into();
        let line = Queue::start("helper", count(), move |work: Work| {
            let is_sound = matches!(work, Work::Sound(..) | Work::Clips(_));
            // One broken model is no reason to end a game.
            let done = catch_unwind(AssertUnwindSafe(|| make::<V>(work, &materials)));
            let done = done.unwrap_or_else(|panic| Err(format!("a helper panicked: {}", words(&*panic))));
            let _ = to.send(Answer { is_sound, done });
        });
        let mut helpers =
            Self { line, from, late: Vec::new(), finished: VecDeque::new(), waited_for: 0, sounds: 0 };
        models.into_iter().for_each(|(id, text)| helpers.push(Urgent::Better, Work::Model(id, text)));
        meshes.into_iter().for_each(|(id, mesh)| helpers.push(Urgent::Better, Work::Levels(id, mesh)));
        let (late, sounds): (Vec<Take>, Vec<Take>) =
            sounds.into_iter().partition(|take| !take.clips.is_empty());
        for take in sounds {
            // The first takes are made before all else: a menu clicks at once.
            let urgent = if take.take == 0 { Urgent::Now } else { Urgent::Someday };
            helpers.push(urgent, Work::Sound(take, Arc::default()));
        }
        if let Some(name) = clips.filter(|_| !late.is_empty()) {
            match store.path(&format!("{name}.clips")) {
                Ok(path) => {
                    helpers.late = late;
                    helpers.push(Urgent::Better, Work::Clips(path));
                }
                Err(problem) => problems.push(problem),
            }
        }
        helpers
    }

    fn push(&mut self, urgent: Urgent, work: Work) {
        if matches!(work, Work::Sound(..) | Work::Clips(_)) {
            self.sounds += 1;
        } else {
            self.waited_for += 1;
        }
        self.line.push(urgent, work);
    }

    /// Takes what a [`Scene`](das_render::Scene) asks for.
    pub fn take_orders(&mut self, orders: &mut Vec<(MeshId, Vec<u8>)>) {
        orders.drain(..).for_each(|(id, bytes)| self.push(Urgent::Missing, Work::Order(id, bytes)));
    }

    /// Works out what rays hit of new models.
    pub fn take_unshaped(&mut self, renderer: &mut Renderer) {
        renderer.take_unshaped().into_iter().for_each(|one| self.push(Urgent::Better, Work::Shape(one)));
    }

    /// Whether every model that was asked for is there. Sounds may still come.
    pub fn are_idle(&self) -> bool {
        self.waited_for == 0 && self.finished.is_empty()
    }

    /// Whether every sound is there too.
    pub fn have_all_sounds(&self) -> bool {
        self.sounds == 0
    }

    /// Hands over what is finished: sounds and the shapes for rays at once, and as many meshes as are allowed after this
    /// picture.
    pub fn deliver<V: View>(
        &mut self,
        renderer: &mut Renderer,
        view: &mut V,
        allowance: &mut Allowance,
        mut sound: impl FnMut(usize, Vec<f32>),
        problems: &mut Vec<String>,
    ) {
        while let Ok(Answer { is_sound, done }) = self.from.try_recv() {
            if is_sound {
                self.sounds -= 1;
            } else {
                self.waited_for -= 1;
            }
            match done {
                Ok(Done::Sound(number, samples)) => sound(number, samples),
                Ok(Done::Clips(clips)) => {
                    let clips = Arc::new(clips);
                    for take in std::mem::take(&mut self.late) {
                        self.push(Urgent::Better, Work::Sound(take, clips.clone()));
                    }
                }
                Ok(Done::Mesh(id, packed, shape)) => self.finished.push_back((id, packed, shape)),
                Ok(Done::Shape(id, version, shape)) => renderer.shape(id, version, shape),
                Err(problem) => problems.push(problem),
            }
        }
        while let Some((_, packed, _)) = self.finished.front() {
            if !allowance.allows(clock() * 1000.0, packed.points.len() + packed.order.len() * 4) {
                return;
            }
            let Some((id, packed, shape)) = self.finished.pop_front() else { return };
            if packed.facts.is_empty() {
                renderer.replace_shaped(id, &packed, shape);
            }
            view.made(id, &packed);
        }
    }
}

impl Drop for Helpers {
    fn drop(&mut self) {
        self.line.close();
    }
}
