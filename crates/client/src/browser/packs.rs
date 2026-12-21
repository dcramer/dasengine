//! Files of imported models, which arrive while the game is already running.

use super::{Fallible, complain, failed, now, scope};
use crate::allowance::Allowance;
use das_render::{Pack, Renderer};
use das_sound::Clips;
use js_sys::{Reflect, Uint8Array};
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::{JsFuture, spawn_local};
use web_sys::{ReadableStreamDefaultReader, Response, console};

/// How often a broken download starts again.
const TRIES: u32 = 4;

/// Starts to load a file from the server.
pub fn fetch(name: String, pack: Pack) -> Pack {
    let to = pack.clone();
    spawn_local(async move {
        let mut done = 0;
        for again in 0..TRIES {
            match load(&name, &to, &mut done).await {
                Ok(()) => return,
                Err(problem) if again + 1 < TRIES => console::warn_2(&failed("loading again"), &problem),
                Err(problem) => {
                    console::error_1(&problem);
                    complain(&format!(
                        "The models in {name} could not be loaded, so simpler ones are shown."
                    ));
                }
            }
        }
    });
    pack
}

/// `done` is how much of the file has arrived already. After a break that part is read past.
async fn load(name: &str, pack: &Pack, done: &mut usize) -> Fallible {
    let answer = JsFuture::from(scope().fetch_with_str(&format!("/{name}.pack"))).await?;
    let answer: Response = answer.dyn_into()?;
    if !answer.ok() {
        return Err(failed(format!(
            "the server has no {name}.pack ({}). Put it in client/assets of the game, or make it with: cargo das import",
            answer.status()
        )));
    }
    let body = answer.body().ok_or_else(|| failed(format!("{name}.pack is empty")))?;
    let reader: ReadableStreamDefaultReader = body.get_reader().dyn_into()?;
    let mut at = 0;
    loop {
        let next = JsFuture::from(reader.read()).await?;
        if Reflect::get(&next, &JsValue::from_str("done"))?.is_truthy() {
            break;
        }
        let bytes: Uint8Array = Reflect::get(&next, &JsValue::from_str("value"))?.dyn_into()?;
        let bytes = bytes.to_vec();
        let known = done.saturating_sub(at).min(bytes.len());
        at += bytes.len();
        *done = (*done).max(at);
        pack.more(&bytes[known..]).map_err(|problem| failed(format!("{name}.pack: {problem}")))?;
    }
    if pack.is_whole() { Ok(()) } else { Err(failed(format!("{name}.pack ended too early"))) }
}

/// Loads a file of recordings. `then` gets it once it is whole.
pub fn fetch_clips(name: String, then: impl FnOnce(Clips) + 'static) {
    spawn_local(async move {
        for again in 0..TRIES {
            match load_clips(&name).await {
                Ok(clips) => return then(clips),
                Err(problem) if again + 1 < TRIES => console::warn_2(&failed("loading again"), &problem),
                Err(problem) => {
                    console::error_1(&problem);
                    complain(&format!(
                        "The recordings in {name} could not be loaded, so some sounds are missing."
                    ));
                }
            }
        }
    });
}

async fn load_clips(name: &str) -> Result<Clips, JsValue> {
    let answer = JsFuture::from(scope().fetch_with_str(&format!("/{name}.clips"))).await?;
    let answer: Response = answer.dyn_into()?;
    if !answer.ok() {
        return Err(failed(format!(
            "the server has no {name}.clips ({}). Put it in client/assets of the game, or make it with: cargo das import",
            answer.status()
        )));
    }
    let bytes = Uint8Array::new(&JsFuture::from(answer.array_buffer()?).await?).to_vec();
    Clips::read(&bytes).map_err(|problem| failed(format!("{name}.clips: {problem}")))
}

/// About as much as one part of a file has.
const PART: usize = 1 << 20;

/// Hands parts to the graphics card after a picture, as many as are allowed, so that a large file never holds one up.
/// Returns whether skins of what is near got sharper, so that more of that may follow.
pub fn take_some(packs: &[Pack], renderer: &mut Renderer, allowance: &mut Allowance) -> bool {
    allowance.next_kind();
    for pack in packs.iter().filter(|pack| pack.has_waiting()) {
        while allowance.allows(now() * 1000.0, PART) {
            match pack.take_one(renderer) {
                Ok(false) => break,
                Ok(true) => {}
                Err(problem) => {
                    complain(&problem);
                    return false;
                }
            }
        }
    }
    // Then the finest sizes of what is near, and most of all of what looks worst.
    let mut sharper = false;
    for (material, there) in renderer.wanted_skins() {
        for pack in packs {
            if !allowance.allows(now() * 1000.0, PART) {
                return true;
            }
            match pack.sharpen(renderer, material, there) {
                Ok(false) => {}
                Ok(true) => {
                    sharper = true;
                    break;
                }
                Err(problem) => {
                    complain(&problem);
                    return false;
                }
            }
        }
    }
    sharper
}
