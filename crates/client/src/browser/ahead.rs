//! Gets everything that the graphics card has to compile ready at the same time.
//!
//! Our library for graphics makes pipelines one after another, and a browser takes seconds for all of ours. The browser
//! itself can make them side by side, and gives back the one that it has when somebody asks for the same again. So they
//! are asked for twice: first all of them at once, with an empty stand-in as the answer, and then for real.
//!
//! Some differ only in what they draw and share the part that paints it, which takes the longest by far. A browser would
//! compile that part once for each of them. So the first one goes alone, and the others find it done.

use super::Fallible;
use js_sys::{Array, Function, Object, Promise, Proxy, Reflect};
use std::{
    cell::{Cell, RefCell},
    collections::HashSet,
    rc::Rc,
};
use wasm_bindgen::{JsCast, JsValue, closure::Closure};
use wasm_bindgen_futures::JsFuture;

type Apply = dyn FnMut(Function, JsValue, Array) -> JsValue;

/// A pipeline that waits for one with the same paint: what makes it, on which device, and from what.
type Later = (Function, JsValue, Array);

/// Names what paints for a pipeline. `None` if it only computes.
fn paint_of(wish: &Array) -> Option<String> {
    let part = |of: &JsValue, name: &str| Reflect::get(of, &name.into()).ok().filter(JsValue::is_object);
    let fragment = part(&wish.get(0), "fragment")?;
    let text =
        |of: &JsValue, name: &str| Reflect::get(of, &name.into()).ok().and_then(|text| text.as_string());
    let code = text(&part(&fragment, "module")?, "label")?;
    Some(format!("{code} {}", text(&fragment, "entryPoint")?))
}

/// `make` asks for pipelines and must not use them. Keep the answer until the same ones were made for real. `tell` hears
/// which share of them is ready, from 0 to 1.
pub async fn all_at_once(make: impl FnOnce(), tell: impl Fn(f32) + 'static) -> Fallible<JsValue> {
    let class = Reflect::get(&js_sys::global(), &"GPUDevice".into())?;
    let class = Reflect::get(&class, &"prototype".into())?;
    let waiting: Rc<RefCell<Array>> = Rc::default();
    let later: Rc<RefCell<Vec<Later>>> = Rc::default();
    let known: Rc<RefCell<HashSet<String>>> = Rc::default();
    let mut before = Vec::new();
    for name in ["createRenderPipeline", "createComputePipeline"] {
        let real = Reflect::get(&class, &name.into())?;
        let soon: Function = Reflect::get(&class, &format!("{name}Async").into())?.dyn_into()?;
        let (list, later, known) = (waiting.clone(), later.clone(), known.clone());
        let apply = Closure::<Apply>::new(move |_, device: JsValue, wish: Array| {
            if paint_of(&wish).is_some_and(|paint| !known.borrow_mut().insert(paint)) {
                later.borrow_mut().push((soon.clone(), device, wish));
            } else if let Ok(promise) = soon.apply(&device, &wish) {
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
    let all = waiting.borrow().length() as usize + later.borrow().len();
    let done = Rc::new(Cell::new(0));
    let tick = Closure::<dyn FnMut(JsValue)>::new(move |_| {
        done.set(done.get() + 1);
        tell(done.get() as f32 / all as f32);
    });
    let finished = Array::new();
    for of_two in 0..2 {
        if of_two == 1 {
            let next = Array::new();
            for (soon, device, wish) in later.borrow_mut().drain(..) {
                if let Ok(promise) = soon.apply(&device, &wish) {
                    next.push(&promise);
                }
            }
            waiting.replace(next);
        }
        for promise in waiting.borrow().iter() {
            let _ = promise.unchecked_into::<Promise>().then2(&tick, &tick);
        }
        // One that fails says why when it is made for real.
        let all: Promise = Promise::all_settled(&waiting.borrow());
        finished.push(&JsFuture::from(all).await?);
    }
    Ok(finished.into())
}
