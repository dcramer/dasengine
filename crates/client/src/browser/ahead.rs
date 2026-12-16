//! Gets everything that the graphics card has to compile ready at the same time.
//!
//! Our library for graphics makes pipelines one after another, and a browser takes seconds for all of ours. The browser
//! itself can make them side by side, and gives back the one that it has when somebody asks for the same again. So they
//! are asked for twice: first all of them at once, with an empty stand-in as the answer, and then for real.

use super::Fallible;
use js_sys::{Array, Function, Object, Promise, Proxy, Reflect};
use std::{cell::RefCell, rc::Rc};
use wasm_bindgen::{JsCast, JsValue, closure::Closure};
use wasm_bindgen_futures::JsFuture;

type Apply = dyn FnMut(Function, JsValue, Array) -> JsValue;

/// `make` asks for pipelines and must not use them. Keep the answer until the same ones were made for real.
pub async fn all_at_once(make: impl FnOnce()) -> Fallible<JsValue> {
    let class = Reflect::get(&js_sys::global(), &"GPUDevice".into())?;
    let class = Reflect::get(&class, &"prototype".into())?;
    let waiting: Rc<RefCell<Array>> = Rc::default();
    let mut before = Vec::new();
    for name in ["createRenderPipeline", "createComputePipeline"] {
        let real = Reflect::get(&class, &name.into())?;
        let soon: Function = Reflect::get(&class, &format!("{name}Async").into())?.dyn_into()?;
        let list = waiting.clone();
        let apply = Closure::<Apply>::new(move |_, device: JsValue, wish: Array| {
            if let Ok(promise) = soon.apply(&device, &wish) {
                list.borrow().push(&promise);
            }
            Object::new().into()
        });
        let handler = Object::new();
        Reflect::set(&handler, &"apply".into(), apply.as_ref())?;
        Reflect::set(&class, &name.into(), &Proxy::new(&real, &handler))?;
        before.push((name, real, apply));
    }
    make();
    for (name, real, _apply) in before {
        Reflect::set(&class, &name.into(), &real)?;
    }
    // One that fails says why when it is made for real.
    let all: Promise = Promise::all_settled(&waiting.borrow());
    JsFuture::from(all).await
}
