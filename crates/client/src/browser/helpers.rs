//! Threads that make meshes while the game is running: the fine version of every model when it starts, and whatever
//! the game orders later, such as new ground.

use super::{Fallible, failed, listen, scope};
use crate::View;
use das_model::{Model, layers::Materials};
use das_render::{Level, MeshId, Packed, Renderer};
use js_sys::{Array, Uint8Array, Uint32Array};
use std::{cell::RefCell, collections::VecDeque, rc::Rc};
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{DedicatedWorkerGlobalScope, MessageEvent, Worker, WorkerOptions, WorkerType, console};

/// More helpers than this only wait for each other.
const MOST: usize = 4;
/// Meshes that go to the graphics card after one picture, so that none of them waits for long.
const AT_ONCE: usize = 3;

/// Runs in a helper: a model as text or an order as bytes in, a packed mesh out.
pub fn help<V: View>() {
    let scope: DedicatedWorkerGlobalScope = scope();
    listen(&scope.clone(), "message", move |event: MessageEvent| {
        let work: Array = event.data().unchecked_into();
        let what = work.get(1);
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
            Ok(packed) => {
                let (points, order) =
                    (Uint8Array::from(&packed.points[..]), Uint32Array::from(&packed.order[..]));
                // Each level as three numbers.
                let levels =
                    packed.levels.iter().flat_map(|level| [level.first, level.count, level.off.to_bits()]);
                let levels = Uint32Array::from(&levels.collect::<Vec<_>>()[..]);
                Array::of5(&work.get(0), &points, &order, &packed.reach.into(), &levels)
            }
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

enum Work {
    Model(String),
    Order(Vec<u8>),
}

#[derive(Default)]
struct Desk {
    waiting: VecDeque<(MeshId, Work)>,
    /// The game's own materials, as text.
    materials: String,
    idle: Vec<Worker>,
    finished: VecDeque<(MeshId, Packed)>,
}

impl Desk {
    /// Gives work to whoever has none.
    fn hand_out(&mut self) {
        while !self.waiting.is_empty() {
            let Some(worker) = self.idle.pop() else { return };
            let Some((id, work)) = self.waiting.pop_front() else { return };
            let what = match work {
                Work::Model(text) => JsValue::from(text),
                Work::Order(bytes) => Uint8Array::from(&bytes[..]).into(),
            };
            let _ = worker.post_message(&Array::of3(&id.0.into(), &what, &self.materials.as_str().into()));
        }
    }
}

/// The render thread's side of it.
#[derive(Default)]
pub struct Helpers {
    desk: Rc<RefCell<Desk>>,
}

impl Helpers {
    pub fn start(models: Vec<(MeshId, String)>, materials: &str, cores: usize) -> Fallible<Self> {
        let desk = Rc::new(RefCell::new(Desk::default()));
        desk.borrow_mut().waiting = models.into_iter().map(|(id, text)| (id, Work::Model(text))).collect();
        desk.borrow_mut().materials = materials.to_owned();
        for _ in 0..cores.saturating_sub(2).clamp(1, MOST) {
            let options = WorkerOptions::new();
            options.set_type(WorkerType::Module);
            let worker = Worker::new_with_options("/helper.js", &options)?;
            let (desk, this) = (desk.clone(), worker.clone());
            listen(&worker, "message", move |event: MessageEvent| {
                let answer: Array = event.data().unchecked_into();
                let mut desk = desk.borrow_mut();
                if answer.length() == 5 {
                    let levels = answer.get(4).unchecked_into::<Uint32Array>().to_vec();
                    let level = |[first, count, off]: &[u32; 3]| Level {
                        first: *first,
                        count: *count,
                        off: f32::from_bits(*off),
                    };
                    let packed = Packed {
                        points: answer.get(1).unchecked_into::<Uint8Array>().to_vec(),
                        order: answer.get(2).unchecked_into::<Uint32Array>().to_vec(),
                        reach: answer.get(3).as_f64().unwrap_or(1.0) as f32,
                        levels: levels.as_chunks::<3>().0.iter().map(level).collect(),
                    };
                    let id = MeshId(answer.get(0).as_f64().unwrap_or_default() as u32);
                    desk.finished.push_back((id, packed));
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
            desk.waiting.extend(orders.drain(..).map(|(id, bytes)| (id, Work::Order(bytes))));
            desk.hand_out();
        }
    }

    /// Hands over what is finished, but only a little after each picture.
    pub fn deliver<V: View>(&self, renderer: &mut Renderer, view: &mut V) {
        for _ in 0..AT_ONCE {
            let Some((id, packed)) = self.desk.borrow_mut().finished.pop_front() else { return };
            renderer.replace_mesh(id, &packed);
            view.made(id);
        }
    }
}
