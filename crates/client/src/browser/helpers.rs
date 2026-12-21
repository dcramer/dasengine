//! Threads that make meshes while the game is running: the fine version of every model when it starts, and whatever
//! the game orders later, such as new ground.

use super::{Fallible, SOUND, failed, listen, now, scope, tell_page};
use crate::{
    View,
    allowance::{Allowance, Line, Urgent},
    page::Take,
};
use das_model::{Model, layers::Materials};
use das_render::{Level, MeshId, Packed, RayShape, Renderer, Unshaped};
use das_sound::{Clips, Sound};
use js_sys::{Array, Float32Array, Uint8Array, Uint32Array};
use std::{cell::RefCell, collections::VecDeque, rc::Rc};
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{DedicatedWorkerGlobalScope, MessageEvent, Worker, WorkerOptions, WorkerType, console};

/// More helpers than this only wait for each other.
const MOST: usize = 4;

/// Runs in a helper: a model as text or an order as bytes in, a packed mesh out.
pub fn help<V: View>() {
    let scope: DedicatedWorkerGlobalScope = scope();
    listen(&scope.clone(), "message", move |event: MessageEvent| {
        let work: Array = event.data().unchecked_into();
        let what = work.get(1);
        // A mesh that needs coarser levels: its points, its order, and how far it reaches.
        if let Ok(order) = work.get(2).dyn_into::<Uint32Array>()
            && let Some(reach) = work.get(3).as_f64()
        {
            let (points, order) = (what.unchecked_into::<Uint8Array>().to_vec(), order.to_vec());
            let packed = Packed { points, order, reach: reach as f32, ..Packed::default() }.with_levels();
            let _ = scope.post_message(&answer(&work.get(0), &packed));
            return;
        }
        // A take of a sound: which one it is, all sounds as text, the take, and perhaps recordings for it.
        if let Some(take) = work.get(3).as_f64() {
            let name = work.get(2).as_string().unwrap_or_default();
            let read = Sound::read(&what.as_string().unwrap_or_default());
            let sound = read.ok().and_then(|all| all.into_iter().find(|sound| sound.name == name));
            let clips = work.get(4).dyn_into::<Uint8Array>().map(|bytes| bytes.to_vec()).unwrap_or_default();
            let clips = Clips::read(&clips).unwrap_or_default();
            let samples = sound.map(|sound| sound.take_with(take as usize, &clips)).unwrap_or_default();
            let samples = Float32Array::from(&samples[..]);
            let _ = scope.post_message(&Array::of2(&work.get(0), &samples));
            return;
        }
        // A mesh of which rays need a shape: its points, its order, its levels, and which version of it this is.
        if let Ok(order) = work.get(2).dyn_into::<Uint32Array>() {
            let packed = Packed {
                points: what.unchecked_into::<Uint8Array>().to_vec(),
                order: order.to_vec(),
                levels: levels(&work.get(3)),
                ..Packed::default()
            };
            let words = Uint32Array::from(&RayShape::of(&packed).to_words()[..]);
            let _ = scope.post_message(&Array::of3(&work.get(0), &work.get(4), &words));
            return;
        }
        let made = match what.as_string() {
            Some(text) => {
                let mut materials = Materials::default();
                let added = materials.add(&work.get(2).as_string().unwrap_or_default());
                added
                    .and_then(|()| Model::read_with(&text, &materials))
                    .map(|model| crate::models::whole(&model, 1.0))
            }
            None => V::help(&what.unchecked_into::<Uint8Array>().to_vec()),
        };
        let answer = match made {
            Ok(packed) => answer(&work.get(0), &packed),
            Err(problem) => {
                console::error_1(&failed(problem));
                Array::of1(&work.get(0))
            }
        };
        let _ = scope.post_message(&answer);
    });
    // Says that it is ready.
    let _ = super::scope().post_message(&Array::new());
}

/// A mesh on its way back, with what rays hit of it.
fn answer(id: &JsValue, packed: &Packed) -> Array {
    let (points, order) = (Uint8Array::from(&packed.points[..]), Uint32Array::from(&packed.order[..]));
    let answer = Array::of5(id, &points, &order, &packed.reach.into(), &level_words(&packed.levels));
    answer.push(&Uint8Array::from(&packed.facts[..]));
    answer.push(&Uint32Array::from(&RayShape::of(packed).to_words()[..]));
    answer
}

/// Each level as three numbers.
fn level_words(levels: &[Level]) -> Uint32Array {
    let words = levels.iter().flat_map(|level| [level.first, level.count, level.off.to_bits()]);
    Uint32Array::from(&words.collect::<Vec<_>>()[..])
}

fn levels(words: &JsValue) -> Vec<Level> {
    let level =
        |[first, count, off]: &[u32; 3]| Level { first: *first, count: *count, off: f32::from_bits(*off) };
    words.unchecked_ref::<Uint32Array>().to_vec().as_chunks::<3>().0.iter().map(level).collect()
}

enum Work {
    Sound(Take),
    Model(String),
    Levels(Packed),
    Order(Vec<u8>),
    Shape(Unshaped),
}

#[derive(Default)]
struct Desk {
    waiting: Line<(u32, Work)>,
    /// The game's own materials, as text.
    materials: String,
    /// Sounds that wait for the recordings in them, and then those.
    late: Vec<Take>,
    clips: Clips,
    idle: Vec<Worker>,
    finished: VecDeque<(MeshId, Packed, RayShape)>,
    /// What rays hit of a mesh, and of which version of it.
    shapes: Vec<(MeshId, u32, RayShape)>,
    /// Models that somebody still works on.
    under_way: usize,
}

impl Desk {
    /// Gives work to whoever has none.
    fn hand_out(&mut self) {
        while !self.waiting.is_empty() {
            let Some(worker) = self.idle.pop() else { return };
            let Some((id, work)) = self.waiting.pop() else { return };
            if !matches!(work, Work::Sound(_)) {
                self.under_way += 1;
            }
            let what = match work {
                Work::Sound(Take { text, name, take, clips, .. }) => {
                    let order = Array::of4(&id.into(), &(&*text).into(), &name.into(), &(take as u32).into());
                    if !clips.is_empty() {
                        order.push(&Uint8Array::from(&self.clips.only(&clips).to_bytes()[..]));
                    }
                    let _ = worker.post_message(&order);
                    continue;
                }
                Work::Shape(Unshaped { version, mesh, .. }) => {
                    let (points, order) =
                        (Uint8Array::from(&mesh.points[..]), Uint32Array::from(&mesh.order[..]));
                    let levels = level_words(&mesh.levels);
                    let _ = worker.post_message(&Array::of5(
                        &id.into(),
                        &points,
                        &order,
                        &levels,
                        &version.into(),
                    ));
                    continue;
                }
                Work::Levels(mesh) => {
                    let (points, order) =
                        (Uint8Array::from(&mesh.points[..]), Uint32Array::from(&mesh.order[..]));
                    let _ = worker.post_message(&Array::of4(&id.into(), &points, &order, &mesh.reach.into()));
                    continue;
                }
                Work::Model(text) => JsValue::from(text),
                Work::Order(bytes) => Uint8Array::from(&bytes[..]).into(),
            };
            let _ = worker.post_message(&Array::of3(&id.into(), &what, &self.materials.as_str().into()));
        }
    }
}

/// The render thread's side of it.
#[derive(Default)]
pub struct Helpers {
    desk: Rc<RefCell<Desk>>,
}

impl Helpers {
    pub fn start(
        models: Vec<(MeshId, String)>,
        meshes: Vec<(MeshId, Packed)>,
        sounds: Vec<Take>,
        clips: Option<String>,
        materials: &str,
        cores: usize,
    ) -> Fallible<Self> {
        let desk = Rc::new(RefCell::new(Desk::default()));
        for (id, text) in models {
            desk.borrow_mut().waiting.push(Urgent::Better, (id.0, Work::Model(text)));
        }
        for (id, mesh) in meshes {
            desk.borrow_mut().waiting.push(Urgent::Better, (id.0, Work::Levels(mesh)));
        }
        let (late, sounds): (Vec<Take>, Vec<Take>) =
            sounds.into_iter().partition(|take| !take.clips.is_empty());
        for take in sounds {
            // The first takes are made before all else: a menu clicks at once.
            let urgent = if take.take == 0 { Urgent::Now } else { Urgent::Someday };
            desk.borrow_mut().waiting.push(urgent, (take.number as u32, Work::Sound(take)));
        }
        desk.borrow_mut().materials = materials.to_owned();
        if let Some(name) = clips.filter(|_| !late.is_empty()) {
            desk.borrow_mut().late = late;
            let desk = desk.clone();
            super::packs::fetch_clips(name, move |clips| {
                let mut desk = desk.borrow_mut();
                desk.clips = clips;
                let late = std::mem::take(&mut desk.late);
                for take in late {
                    desk.waiting.push(Urgent::Better, (take.number as u32, Work::Sound(take)));
                }
                desk.hand_out();
            });
        }
        for _ in 0..cores.saturating_sub(2).clamp(1, MOST) {
            let options = WorkerOptions::new();
            options.set_type(WorkerType::Module);
            let worker = Worker::new_with_options("/helper.js", &options)?;
            let (desk, this) = (desk.clone(), worker.clone());
            listen(&worker, "message", move |event: MessageEvent| {
                let answer: Array = event.data().unchecked_into();
                let mut desk = desk.borrow_mut();
                if answer.length() == 2 {
                    // The page plays it. It is of no use here.
                    tell_page(&Array::of3(&SOUND.into(), &answer.get(0), &answer.get(1)));
                } else if answer.length() == 3 {
                    desk.under_way = desk.under_way.saturating_sub(1);
                    let number = |i: u32| answer.get(i).as_f64().unwrap_or_default() as u32;
                    let words = answer.get(2).unchecked_into::<Uint32Array>().to_vec();
                    let shape = RayShape::from_words(&words).unwrap_or_default();
                    desk.shapes.push((MeshId(number(0)), number(1), shape));
                } else if answer.length() == 7 {
                    desk.under_way = desk.under_way.saturating_sub(1);
                    let packed = Packed {
                        points: answer.get(1).unchecked_into::<Uint8Array>().to_vec(),
                        order: answer.get(2).unchecked_into::<Uint32Array>().to_vec(),
                        reach: answer.get(3).as_f64().unwrap_or(1.0) as f32,
                        levels: levels(&answer.get(4)),
                        facts: answer.get(5).unchecked_into::<Uint8Array>().to_vec(),
                    };
                    let shape = RayShape::from_words(&answer.get(6).unchecked_into::<Uint32Array>().to_vec());
                    let id = MeshId(answer.get(0).as_f64().unwrap_or_default() as u32);
                    desk.finished.push_back((id, packed, shape.unwrap_or_default()));
                }
                desk.idle.push(this.clone());
                desk.hand_out();
            });
        }
        Ok(Self { desk })
    }

    pub fn take_orders(&self, orders: &mut Vec<(MeshId, Vec<u8>)>) {
        if !orders.is_empty() {
            let mut desk = self.desk.borrow_mut();
            for (id, bytes) in orders.drain(..) {
                desk.waiting.push(Urgent::Missing, (id.0, Work::Order(bytes)));
            }
            desk.hand_out();
        }
    }

    /// Whether every model that was asked for is there. Sounds may still come.
    pub fn is_idle(&self) -> bool {
        let desk = self.desk.borrow();
        desk.under_way == 0 && desk.finished.is_empty() && !desk.waiting.has_urgent()
    }

    /// Works out what rays hit of new models.
    pub fn take_unshaped(&self, renderer: &mut Renderer) {
        let unshaped = renderer.take_unshaped();
        if !unshaped.is_empty() {
            let mut desk = self.desk.borrow_mut();
            for one in unshaped {
                desk.waiting.push(Urgent::Better, (one.id.0, Work::Shape(one)));
            }
            desk.hand_out();
        }
    }

    /// Hands over what is finished, as much as is allowed after this picture.
    pub fn deliver<V: View>(&self, renderer: &mut Renderer, view: &mut V, allowance: &mut Allowance) {
        for (id, version, shape) in self.desk.borrow_mut().shapes.drain(..) {
            renderer.shape(id, version, shape);
        }
        loop {
            let size =
                |(_, packed, _): &(MeshId, Packed, RayShape)| packed.points.len() + packed.order.len() * 4;
            let Some(size) = self.desk.borrow().finished.front().map(size) else { return };
            if !allowance.allows(now() * 1000.0, size) {
                return;
            }
            let Some((id, packed, shape)) = self.desk.borrow_mut().finished.pop_front() else { return };
            if packed.facts.is_empty() {
                renderer.replace_shaped(id, &packed, shape);
            }
            view.made(id, &packed);
        }
    }
}
