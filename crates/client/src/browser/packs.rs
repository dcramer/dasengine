//! Files of imported models, which arrive while the game is already running.

#[path = "../packs.rs"]
mod streaming;

use super::{Fallible, complain, failed, now, scope};
use crate::{
    allowance::Allowance,
    batches::{Batch, Wish, batches},
};
use das_asset::{Of, Piece};
use das_render::{Pack, Renderer};
use das_sound::Clips;
use js_sys::{Array, Function, Object, Reflect, Uint8Array};
use std::{
    cell::{Cell, RefCell},
    collections::{BTreeSet, VecDeque},
    rc::Rc,
};
use wasm_bindgen::{JsCast, JsValue, prelude::wasm_bindgen};
use wasm_bindgen_futures::{JsFuture, spawn_local};
use web_sys::{ReadableStreamDefaultReader, RequestInit, Response, console};

/// How often a broken download starts again.
const TRIES: u32 = 4;

/// Starts to load a file from the server.
fn fetch(name: String, pack: Pack) -> Pack {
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
/// So many questions for finer parts are on their way at the same time. More would hold up what the game itself sends.
const AT_ONCE: usize = 4;
/// The seconds before a question is asked again, which double with each failure up to the second.
const RESTS: (i32, i32) = (1, 16);

/// Each download waits with at most one inflated piece in the browser until a picture takes it.
/// Keep the response in JS until then, so even the copy into Wasm is paced.
struct Ready {
    wish: Wish,
    bytes: Uint8Array,
    accept: Function,
    reject: Function,
}

type Arrivals = Rc<RefCell<VecDeque<Ready>>>;

/// All files of imported models of a game.
#[derive(Default)]
pub struct Packs {
    all: Vec<(String, Pack)>,
    arrivals: Arrivals,
    /// Files whose finer parts are gone from the server.
    gone: Rc<RefCell<BTreeSet<usize>>>,
    /// How many questions for finer parts are on their way.
    asking: Rc<Cell<usize>>,
    /// The bytes of finer parts that were asked for so far, squeezed.
    asked: Cell<usize>,
}

impl Packs {
    /// Starts to load them from the server.
    pub fn fetch(wanted: Vec<(String, Pack)>) -> Self {
        let all = wanted.into_iter().map(|(name, pack)| (name.clone(), fetch(name, pack))).collect();
        Self { all, ..Self::default() }
    }

    /// The megabytes of finer parts that were asked for so far, and how many there are, squeezed.
    pub fn finer_parts(&self) -> [f64; 2] {
        let all = self.all.iter().map(|(_, pack)| pack.lies_later()).sum::<usize>();
        [self.asked.get(), all].map(|bytes| bytes as f64 / 1e6)
    }

    /// Whether all that is needed now has arrived and is on the graphics card.
    pub fn are_there(&self) -> bool {
        self.asking.get() == 0 && self.all.iter().all(|(_, pack)| pack.is_whole() && !pack.has_waiting())
    }

    /// Hands parts to the graphics card after a picture, as many as are allowed, so that a large file never holds one up.
    /// Fetches what is missing for the next ones. Returns whether skins of what is near got sharper, so that more of that
    /// may follow.
    pub fn take_some(&self, renderer: &mut Renderer, allowance: &mut Allowance) -> bool {
        match self.try_take_some(renderer, allowance) {
            Ok(sharper) => sharper,
            Err(problem) => {
                complain(&problem);
                false
            }
        }
    }

    fn try_take_some(&self, renderer: &mut Renderer, allowance: &mut Allowance) -> Result<bool, String> {
        allowance.next_kind();
        let (sharper, wishes) = streaming::take_some(
            &self.all,
            renderer,
            &mut self.arrivals.borrow_mut(),
            |ready| self.deliver(ready),
            Renderer::wanted_skins,
            || allowance.allows(now() * 1000.0, PART),
        )?;
        self.ask_for(wishes);
        Ok(sharper)
    }

    /// Resume the download only after the pack has accepted the piece. On failure it retries from this piece.
    fn deliver(&self, ready: Ready) -> Option<usize> {
        let Wish { file, piece, .. } = ready.wish;
        let (name, pack) = &self.all[file];
        if let Err(problem) = pack.brought(piece, &ready.bytes.to_vec()) {
            let message = failed(format!("{name}.later, piece {piece}: {problem}"));
            let _ = ready.reject.call1(&JsValue::UNDEFINED, &message);
            return None;
        }
        let _ = ready.accept.call0(&JsValue::UNDEFINED);
        matches!(pack.piece(piece)?.1.of, Of::Level { .. }).then_some(file)
    }

    /// Fetches some of these pieces, each with the number of its file. The first are the most urgent.
    fn ask_for(&self, wishes: Vec<(usize, usize)>) {
        let free = AT_ONCE.saturating_sub(self.asking.get());
        if free == 0 || wishes.is_empty() {
            return;
        }
        let wishes = wishes.into_iter().filter(|(file, _)| !self.gone.borrow().contains(file));
        let wishes = wishes.filter_map(|(file, piece)| {
            let (_, Piece { at, length, .. }) = self.all[file].1.piece(piece)?;
            Some(Wish { file, piece, at, length })
        });
        for batch in batches(wishes.collect(), free) {
            let file = batch.0[0].file;
            let (name, pack) = self.all[file].clone();
            batch.0.iter().for_each(|wish| pack.fetches(wish.piece));
            self.asking.set(self.asking.get() + 1);
            let (from, to) = batch.ends();
            self.asked.set(self.asked.get() + to - from);
            let arrivals = self.arrivals.clone();
            let (asking, gone) = (self.asking.clone(), self.gone.clone());
            spawn_local(async move {
                // Others for the same file may be under way, and once is enough to say it.
                if !bring(&name, &pack, &batch, &arrivals).await && gone.borrow_mut().insert(file) {
                    complain(&format!(
                        "The finer models in {name} are gone from the server, because the game was built again. Load the page again to see them."
                    ));
                }
                asking.set(asking.get() - 1);
            });
        }
    }
}

/// Fetches pieces that lie side by side, and tries again until they are here. Returns false if they are gone for good.
async fn bring(name: &str, pack: &Pack, batch: &Batch, arrivals: &Arrivals) -> bool {
    let mut rest = RESTS.0;
    let mut left = &batch.0[..];
    loop {
        match cut(name, pack, &mut left, arrivals).await {
            Ok(true) => return true,
            Ok(false) => return false,
            Err(problem) => {
                console::warn_2(&failed(format!("asking again in {rest} s")), &problem);
                if super::pause(rest * 1000).await.is_err() {
                    return false;
                }
                rest = (rest * 2).min(RESTS.1);
            }
        }
    }
}

/// `left` are the pieces that have not arrived. False means that the server no longer has the file.
async fn cut(name: &str, pack: &Pack, left: &mut &[Wish], arrivals: &Arrivals) -> Result<bool, JsValue> {
    let (from, to) = Batch(left.to_vec()).ends();
    let Some((sum, _)) = left.first().and_then(|wish| pack.piece(wish.piece)) else { return Ok(true) };
    let path = format!("/{name}.{sum:016x}.later");
    let (options, heads) = (RequestInit::new(), Object::new());
    Reflect::set(&heads, &"Range".into(), &format!("bytes={from}-{}", to - 1).into())?;
    options.set_headers(&heads);
    let answer: Response =
        JsFuture::from(scope().fetch_with_str_and_init(&path, &options)).await?.dyn_into()?;
    if answer.status() == 404 {
        return Ok(false);
    }
    if answer.status() != 206 {
        return Err(failed(format!(
            "{path}: the server answered {} and not 206. Whatever stands before it has to let the Range header through",
            answer.status()
        )));
    }
    let bytes = Uint8Array::new(&JsFuture::from(answer.array_buffer()?).await?);
    if bytes.length() as usize != to - from {
        return Err(failed(format!("{path}: {} bytes came and not {}", bytes.length(), to - from)));
    }
    while let [first, rest @ ..] = *left {
        let start = first.at - from;
        let plain = unpacked(&bytes.subarray(start as u32, (start + first.length) as u32)).await?;
        let delivered = js_sys::Promise::new(&mut |accept, reject| {
            arrivals.borrow_mut().push_back(Ready { wish: *first, bytes: plain.clone(), accept, reject });
        });
        JsFuture::from(delivered).await?;
        *left = rest;
    }
    Ok(true)
}

/// The browser does this on another thread, so that no picture waits for it.
async fn unpacked(bytes: &Uint8Array) -> Result<Uint8Array, JsValue> {
    let packed = web_sys::Blob::new_with_u8_array_sequence(&Array::of1(bytes))?.stream();
    let through: Function = Reflect::get(&packed, &"pipeThrough".into())?.dyn_into()?;
    let plain = through.call1(&packed, &DecompressionStream::new("gzip")?.into())?;
    let answer = Response::new_with_opt_readable_stream(Some(&plain.dyn_into()?))?;
    Ok(Uint8Array::new(&JsFuture::from(answer.array_buffer()?).await?))
}

#[wasm_bindgen]
extern "C" {
    /// The one in `web_sys` is only there with a flag for the compiler, although Chrome has it since 2020.
    type DecompressionStream;
    #[wasm_bindgen(constructor, catch)]
    fn new(format: &str) -> Result<DecompressionStream, JsValue>;
}
