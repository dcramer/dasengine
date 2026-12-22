//! The threads in the browser.
//!
//! The page thread only takes input, shows words and plays sound, so that typing and menus stay quick. The render thread
//! does the rest: the connection, the guess at our own movement, and drawing. Both run this same code.

mod ahead;
mod helpers;
mod hooks;
mod packs;
mod page_thread;
mod pipe;
mod sound;

pub use helpers::help;
pub use page_thread::page;

use crate::{
    Controls, Keys, Models, Page, Session, View,
    allowance::{Allowance, Curtain, Pace},
    scene,
};
use das_net::Key;
use das_render::{Detail, Eye, Gpu, KeepUp, MeshId, Pack, Renderer};
use helpers::Helpers;
use js_sys::{Array, Float32Array};
use pipe::{Goal, Pipe};
use std::{
    cell::{Cell, RefCell},
    fmt::Display,
    rc::Rc,
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering::Relaxed},
    },
};
use wasm_bindgen::{JsCast, JsValue, closure::Closure};
use wasm_bindgen_futures::JsFuture;
use web_sys::{DedicatedWorkerGlobalScope, MessageEvent, OffscreenCanvas, RequestInit, console};

/// Makes the two functions that start a game in the browser.
#[macro_export]
macro_rules! play {
    ($view:ty) => {
        #[wasm_bindgen::prelude::wasm_bindgen]
        pub fn page() {
            $crate::browser::page();
        }

        #[wasm_bindgen::prelude::wasm_bindgen]
        pub fn render_thread() {
            $crate::browser::render_thread::<$view>();
        }

        #[wasm_bindgen::prelude::wasm_bindgen]
        pub fn helper() {
            $crate::browser::help::<$view>();
        }
    };
}

type Fallible<T = ()> = Result<T, JsValue>;

fn failed(problem: impl Display) -> JsValue {
    JsValue::from_str(&problem.to_string())
}

/// Keeps a listener for as long as the page lives.
fn listen<E: JsCast + 'static>(
    target: &web_sys::EventTarget,
    name: &str,
    mut action: impl FnMut(E) + 'static,
) {
    let closure = Closure::<dyn FnMut(web_sys::Event)>::new(move |event: web_sys::Event| {
        action(event.unchecked_into());
    });
    if let Err(problem) = target.add_event_listener_with_callback(name, closure.as_ref().unchecked_ref()) {
        console::error_2(&failed(format!("cannot listen for {name}")), &problem);
    }
    closure.forget();
}

// What the page tells the render thread. The first number says which.
const CANVAS: u8 = 0;
const KEY_DOWN: u8 = 1;
const KEY_UP: u8 = 2;
const MOUSE: u8 = 3;
const SIZE: u8 = 4;
const LET_GO: u8 = 5;
const POINTER: u8 = 6;
const WHEEL: u8 = 7;
const ASKED: u8 = 8;
const LOCKED: u8 = 9;
const FORGET: u8 = 10;
const HIDDEN: u8 = 11;

// And what the render thread tells the page.
const VALUES: u8 = 20;
const SOUND: u8 = 21;
const PLAYS: u8 = 22;
const LOOPS: u8 = 23;
const FREE_MOUSE: u8 = 24;
const ROOM: u8 = 25;
const NUMBERS: u8 = 26;
const RELOAD: u8 = 27;
const FORGOTTEN: u8 = 28;
const NOTES: u8 = 29;
const WORDS: u8 = 30;
const TRACE: u8 = 31;

fn scope() -> DedicatedWorkerGlobalScope {
    js_sys::global().unchecked_into()
}

/// What is done for a picture, in this order.
const PARTS: [&str; 7] =
    ["hear the server", "rules", "scene", "wait for the screen", "prepare", "paint", "take new models"];

fn now() -> f64 {
    scope().performance().map_or(0.0, |clock| clock.now() / 1000.0)
}

/// Something went wrong. For the player, and for whoever reads the browser's console.
fn complain(words: &str) {
    console::error_1(&words.into());
    say(words);
}

fn say(words: &str) {
    let _ = scope().post_message(&words.into());
}

/// What the page shows while there is no picture yet. `part` goes from 0 to 1.
fn loading(words: &str, part: f32) {
    let part = format!("{:.3}", part.clamp(0.0, 1.0));
    tell_page(&Array::of5(
        &VALUES.into(),
        &"loading-words".into(),
        &words.into(),
        &"loading-part".into(),
        &part.into(),
    ));
}

fn tell_page(message: &Array) {
    let _ = scope().post_message(message);
}

struct Screen {
    renderer: Renderer,
    surface: wgpu::Surface<'static>,
    settings: wgpu::SurfaceConfiguration,
    canvas: OffscreenCanvas,
}

struct Player<V: View> {
    view: V,
    page: Page,
    helpers: Helpers,
    pace: Pace,
    packs: Vec<Pack>,
    /// What the page knows of these already.
    told: (bool, [f32; 4], bool),
    session: Session<V::Game>,
    controls: Controls,
    screen: Option<Screen>,
    pipe: Pipe,
    /// Whether UDP is worth a try.
    quick: Rc<Cell<bool>>,
    /// When it broke, until we are back, and when to try again.
    away: Option<f64>,
    again_at: f64,
    /// Set for tests: send a picture and the numbers to the server under this name.
    report: Option<String>,
    /// Set for tests: 14 numbers for each picture, about where the eye was and what the player did. See `watch` in
    /// `cargo das browser`.
    trace: Option<Vec<f64>>,
    keep_up: KeepUp,
    /// Whether it was said that this card draws without traced light.
    gave_up: bool,
    /// Milliseconds that there are for one picture.
    room: f64,
    /// See `?hidden=turns`.
    turns: bool,
    frames: Vec<f64>,
    busy: Vec<f64>,
    /// The slowest picture of this second, and how long each part of it took. See [`PARTS`].
    slowest: (f64, [f64; PARTS.len()]),
    shown_at: f64,
    /// Seconds from opening the page to its first picture, as the bits of an `f64`. 0 until then.
    first: Arc<AtomicU64>,
    /// The full shaders are ordered.
    in_full: bool,
    /// The shaders are the best that it will get.
    best: bool,
    curtain: Curtain,
    /// When the page was opened, on the clock of this thread.
    opened: f64,
    started: f64,
    received: usize,
    /// Another tab is in front of this one.
    hidden: bool,
}

/// How often a hidden page speaks with the server, in milliseconds. Someone who is silent for a second counts as lost.
const HEARTBEAT: i32 = 500;

pub fn render_thread<V: View>() {
    std::panic::set_hook(Box::new(|panic| {
        console::error_1(&failed(panic));
        say("The game stopped because of an error. Reload the page. The browser's console says more.");
    }));
    let player = Rc::new(RefCell::new(Player::<V> {
        view: V::default(),
        page: Page::default(),
        helpers: Helpers::default(),
        pace: Pace::default(),
        packs: Vec::new(),
        told: (false, [-1.0; 4], false),
        session: Session::new(),
        controls: Controls::default(),
        screen: None,
        pipe: Pipe::default(),
        quick: Rc::new(Cell::new(true)),
        away: None,
        again_at: 0.0,
        report: None,
        trace: None,
        keep_up: KeepUp::default(),
        gave_up: false,
        room: 1000.0 / 60.0,
        turns: false,
        frames: Vec::new(),
        busy: Vec::new(),
        slowest: Default::default(),
        shown_at: 0.0,
        first: Arc::default(),
        in_full: false,
        best: false,
        curtain: Curtain::default(),
        opened: 0.0,
        started: now(),
        received: 0,
        hidden: false,
    }));
    let listening = player.clone();
    listen(&scope(), "message", move |event: MessageEvent| {
        let message: Array = event.data().unchecked_into();
        let kind = message.get(0).as_f64().unwrap_or_default() as u8;
        if kind == CANVAS {
            let player = listening.clone();
            wasm_bindgen_futures::spawn_local(async move {
                if let Err(problem) = start_drawing(player, &message).await {
                    console::error_1(&problem);
                    say(&problem.as_string().unwrap_or("The game could not start".to_owned()));
                }
            });
            return;
        }
        listening.borrow_mut().hear_page(kind, &message);
    });
    let _ = scope().post_message(&JsValue::TRUE); // Ready for the canvas.
}

/// 32 letters and digits, as the page keeps them.
fn read_key(text: &str) -> Key {
    let mut key = Key::default();
    for (byte, digits) in key.iter_mut().zip(text.as_bytes().chunks(2)) {
        let digits = std::str::from_utf8(digits).unwrap_or_default();
        *byte = u8::from_str_radix(digits, 16).unwrap_or(0);
    }
    key
}

fn size_of(value: &JsValue) -> (u32, u32) {
    let size: &Array = value.unchecked_ref();
    let part = |i| size.get(i).as_f64().unwrap_or(1.0) as u32;
    (part(0).max(1), part(1).max(1))
}

/// What the game made before there was anything to draw with.
struct Ready {
    /// In the order of their numbers.
    meshes: Vec<das_render::Packed>,
    materials: das_model::layers::Materials,
}

/// Starts the game itself, and everything that needs no graphics card: the helpers, and what comes over the network.
fn begin<V: View>(player: &Rc<RefCell<Player<V>>>) -> Fallible<Ready> {
    let mut player = player.borrow_mut();
    let Player { view, page, controls, helpers, packs, .. } = &mut *player;
    let mut meshes = Vec::new();
    let mut load = |mesh: &das_render::Packed| {
        meshes.push(mesh.clone());
        MeshId(meshes.len() as u32 - 1)
    };
    let mut models = Models::coarse_only(&mut load);
    view.start(&mut models, page).map_err(failed)?;
    controls.keys = Keys::new(V::actions()).map_err(failed)?;
    let Models { unfinished, even, materials, packs: wanted, .. } = models;
    *packs = wanted.into_iter().map(|(name, pack)| packs::fetch(name, pack)).collect();
    let cores = scope().navigator().hardware_concurrency() as usize;
    let sounds = std::mem::take(&mut page.sounds);
    *helpers = Helpers::start(unfinished, even, sounds, page.clips.take(), materials.added(), cores)?;
    if !page.words.is_empty() {
        tell_page(&Array::of2(&WORDS.into(), &std::mem::take(&mut page.words).into()));
    }
    Ok(Ready { meshes, materials })
}

/// Lets the browser do other things for so many milliseconds.
async fn pause(milliseconds: i32) -> Fallible {
    let promise = js_sys::Promise::new(&mut |done, _| {
        let _ = scope().set_timeout_with_callback_and_timeout_and_arguments_0(&done, milliseconds);
    });
    JsFuture::from(promise).await?;
    Ok(())
}

async fn start_drawing<V: View>(player: Rc<RefCell<Player<V>>>, message: &Array) -> Fallible {
    let canvas: OffscreenCanvas = message.get(1).unchecked_into();
    let (width, height) = size_of(&message.get(2));
    let query = message.get(3).as_string().unwrap_or_default();
    canvas.set_width(width);
    canvas.set_height(height);
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
    let surface =
        instance.create_surface(wgpu::SurfaceTarget::OffscreenCanvas(canvas.clone())).map_err(failed)?;
    let (gpu, adapter) = Gpu::open(&instance, Some(&surface)).await.map_err(failed)?;
    let mut settings =
        surface.get_default_config(&adapter, width, height).ok_or("the canvas cannot be drawn to")?;
    // The colours we make are light, and the screen wants them the way eyes see. The card converts.
    let format = settings.format.add_srgb_suffix();
    settings.view_formats = vec![format];
    surface.configure(&gpu.device, &settings);
    // First the quick shaders, and the full ones while the game is there already.
    // The game begins meanwhile: this thread has nothing else to do for seconds.
    let ready: Rc<RefCell<Option<Ready>>> = Rc::default();
    let (own, to) = (player.clone(), ready.clone());
    let begins = wasm_bindgen_futures::future_to_promise(async move {
        // The browser hands our wishes to the graphics card only once we let go for a moment.
        pause(20).await?;
        let made = begin(&own)?;
        to.replace(Some(made));
        Ok(JsValue::UNDEFINED)
    });
    let made = ahead::all_at_once(
        || Renderer::ask_for_pipelines(&gpu, format, Detail::Quick),
        |part| loading("Preparing the graphics", 0.2 + part * 0.6),
    )
    .await?;
    let mut renderer = Renderer::with_detail(gpu, format, width, height, Detail::Quick);
    renderer.set_clock(now);
    renderer.shape_elsewhere();
    JsFuture::from(begins).await?;
    loading("Joining the world", 0.85);
    drop(made);
    {
        let Ready { meshes, materials } = ready.take().ok_or("the game did not begin")?;
        for (i, mesh) in meshes.iter().enumerate() {
            let id = renderer.add_packed(mesh);
            debug_assert_eq!(
                id,
                MeshId(i as u32),
                "the renderer counts its meshes in another way than we do"
            );
        }
        renderer.set_materials(&materials);
        let mut player = player.borrow_mut();
        player.controls.aspect = width as f32 / height as f32;
        player.controls.keys.read(&message.get(6).as_string().unwrap_or_default());
        let asked = |name: &str| {
            query
                .trim_start_matches('?')
                .split('&')
                .find_map(|part| part.strip_prefix(name))
                .map(str::to_owned)
        };
        player.report = asked("report=");
        player.trace = player.report.is_some().then(Vec::new);
        // To try a look on any game: ?look=night
        if let Some(name) = asked("look=") {
            renderer.wear(Some(das_render::Look::named(&name).map_err(failed)?));
        }
        // Also draws what is behind something else for 5 of every 10 seconds, to see what leaving it out saves: ?hidden=turns
        player.turns = asked("hidden=").is_some_and(|what| what == "turns");
        // Without WebTransport, as for somebody whose network lets no UDP through: ?socket=1
        if asked("socket=").is_some() {
            player.quick.set(false);
        }
        // Stays with the shaders that the poorest cards get: ?detail=quick
        player.in_full = asked("detail=").is_some_and(|detail| detail == "quick");
        player.best = player.in_full;
        // Less time for each picture than there is, to see on a fast card what a slow one gets.
        let room = asked("room=").and_then(|room| room.parse::<f64>().ok());
        player.screen = Some(Screen { renderer, surface, settings, canvas });
        player.room = room.map_or(player.room, |room| room.clamp(0.5, 100.0));
        let letters = asked("with=").unwrap_or_default();
        player.session.invitation = letters.chars().filter(char::is_ascii_alphanumeric).take(12).collect();
        player.session.key = read_key(&message.get(4).as_string().unwrap_or_default());
        player.started = now();
        let clock = scope().performance().map_or(0.0, |clock| clock.time_origin());
        player.opened = (message.get(5).as_f64().unwrap_or(clock) - clock) / 1000.0;
        player.connect();
    }
    // Browsers stop asking for pictures of a hidden page, or go on although nobody sees them. This works in both.
    let hidden = player.clone();
    let beat = Closure::<dyn FnMut()>::new(move || hidden.borrow_mut().stay());
    scope()
        .set_interval_with_callback_and_timeout_and_arguments_0(beat.as_ref().unchecked_ref(), HEARTBEAT)?;
    beat.forget();
    // Draw whenever the screen is ready for another picture.
    type Again = Rc<RefCell<Option<Closure<dyn FnMut()>>>>;
    let again: Again = Rc::default();
    let next = again.clone();
    *again.borrow_mut() = Some(Closure::new(move || {
        player.borrow_mut().frame();
        if player.borrow_mut().wants_full_detail() {
            wasm_bindgen_futures::spawn_local(draw_in_full(player.clone(), format));
        }
        if let Some(closure) = next.borrow().as_ref() {
            let _ = scope().request_animation_frame(closure.as_ref().unchecked_ref());
        }
    }));
    if let Some(closure) = again.borrow().as_ref() {
        scope().request_animation_frame(closure.as_ref().unchecked_ref())?;
    }
    Ok(())
}

/// Gets the full shaders ready while the game runs, and then draws with them.
async fn draw_in_full<V: View>(player: Rc<RefCell<Player<V>>>, format: wgpu::TextureFormat) {
    let ask = || {
        if let Some(screen) = &player.borrow().screen {
            Renderer::ask_for_pipelines(screen.renderer.gpu(), format, Detail::Full);
        }
    };
    let made = ahead::all_at_once(ask, |_| {}).await;
    let player = &mut *player.borrow_mut();
    if let Some(screen) = player.screen.as_mut().filter(|_| !player.keep_up.needs_quick()) {
        screen.renderer.use_full_detail();
    }
    player.best = true;
    drop(made);
}

impl<V: View> Player<V> {
    /// Once, when the first picture is there.
    fn wants_full_detail(&mut self) -> bool {
        self.first.load(Relaxed) != 0 && !std::mem::replace(&mut self.in_full, true)
    }

    fn hear_page(&mut self, kind: u8, message: &Array) {
        match kind {
            KEY_DOWN => {
                if let Some(key) = message.get(1).as_string() {
                    // A key is down or not. Only sticks and triggers say how far.
                    self.controls.push(&key, message.get(2).as_f64().unwrap_or(1.0) as f32);
                }
            }
            KEY_UP => {
                if let Some(key) = message.get(1).as_string() {
                    self.controls.push(&key, 0.0);
                }
            }
            MOUSE => {
                self.controls.mouse.0 += message.get(1).as_f64().unwrap_or(0.0) as f32;
                self.controls.mouse.1 += message.get(2).as_f64().unwrap_or(0.0) as f32;
            }
            SIZE => {
                let (width, height) = size_of(&message.get(1));
                self.controls.aspect = width as f32 / height as f32;
                if let Some(screen) = &mut self.screen {
                    screen.canvas.set_width(width);
                    screen.canvas.set_height(height);
                    (screen.settings.width, screen.settings.height) = (width, height);
                    screen.surface.configure(&screen.renderer.gpu().device, &screen.settings);
                    screen.renderer.resize(width, height);
                }
            }
            LET_GO => self.controls.let_go(),
            POINTER => {
                let part = |i| message.get(i).as_f64().unwrap_or(0.0) as f32;
                self.controls.pointer = (part(1), part(2));
            }
            WHEEL => self.controls.wheel += message.get(1).as_f64().unwrap_or(0.0) as f32,
            HIDDEN => {
                self.hidden = message.get(1).is_truthy();
                self.controls.let_go();
                // The time in between says nothing about how fast we are.
                self.frames.clear();
            }
            FORGET => self.send(&das_net::FromPlayer::Forget.to_bytes()),
            ASKED => {
                let asked = message.get(1).as_string();
                let film = asked.as_ref().and_then(|asked| asked.strip_prefix("camera"));
                if let Some(film) = film.filter(|rest| rest.is_empty() || rest.starts_with(' ')) {
                    match crate::Film::read(film, self.session.me) {
                        Ok(film) => self.session.film = film,
                        Err(problem) => complain(&problem),
                    }
                    return;
                }
                self.controls.asked.extend(asked.filter(|asked| !self.controls.keys.hear(asked)));
            }
            LOCKED => {
                self.controls.locked = message.get(1).is_truthy();
                if !self.controls.locked {
                    self.controls.let_go();
                }
            }
            _ => {}
        }
    }

    fn connect(&mut self) {
        let location = scope().location();
        // The page gave this worker its version, as `?page=`.
        let version = location.search();
        self.pipe.close();
        // What the last connection still says is not for this one.
        self.pipe = Pipe::open(
            Goal {
                host: self.session.server.clone().unwrap_or_else(|| location.host()),
                invitation: self.session.invitation.clone(),
                version: version.strip_prefix('?').unwrap_or_default().to_owned(),
                hello: self.session.hello(),
            },
            self.quick.clone(),
        );
    }

    fn send(&self, message: &[u8]) {
        self.pipe.send(message);
    }

    /// Our ship has gone to the world of another server, and so do we.
    fn follow(&mut self, start: f64) {
        self.session = self.session.again();
        (self.shown_at, self.started) = (0.0, start);
        self.connect();
    }

    /// The connection is gone, but the world is not. Whoever comes back finds what the game kept for them.
    fn try_again(&mut self, start: f64) {
        if self.away.is_some() && !self.session.me.is_none() && !self.pipe.arrived.lost.get() {
            self.away = None;
            say("");
        }
        if !self.pipe.arrived.lost.get() || self.session.refused.is_some() || start < self.again_at {
            return;
        }
        let since = *self.away.get_or_insert(start);
        let words = if self.session.back_soon || self.session.me.is_none() {
            "The server is starting again. You will be back in a moment."
        } else {
            "The connection was lost. Trying again."
        };
        say(words);
        // Not all at once, when hundreds were in one world.
        self.again_at = start + (start - since).clamp(1.0, 5.0) * (0.75 + 0.5 * js_sys::Math::random());
        self.session = self.session.again();
        // If it says no this time, that should be seen, and it has as long to answer as the first time.
        (self.shown_at, self.started) = (0.0, start);
        self.connect();
    }

    /// While nobody sees the page: it hears what the server says and stands still, so that the player is still there when
    /// they come back.
    fn stay(&mut self) {
        if !self.hidden {
            return;
        }
        let start = now();
        self.hear_server(start);
        if self.session.refused.is_none()
            && let Some(inputs) =
                self.session.act(start, |_, _| <V::Game as das_game::Game>::Input::default())
        {
            self.send(&inputs);
        }
    }

    fn hear_server(&mut self, start: f64) {
        let messages: Vec<_> = self.pipe.arrived.messages.borrow_mut().drain(..).collect();
        for message in messages {
            self.received += message.len();
            match self.session.receive(&message, start) {
                Ok(Some(answer)) => self.send(&answer),
                Ok(None) => {}
                Err(problem) => {
                    console::error_1(&failed(format!("a message from the server made no sense: {problem}")))
                }
            }
        }
        if self.session.moving {
            self.follow(start);
        }
        // Now, because the last message may have said why the connection ends.
        self.try_again(start);
    }

    fn frame(&mut self) {
        // The first picture is made in any case, so that it is there when they look.
        if self.hidden && self.first.load(Relaxed) != 0 {
            return;
        }
        let start = now();
        let period = self.pace.picture(start * 1000.0);
        self.hear_server(start);
        let heard = now();
        if self.session.outdated {
            // Once. The page itself knows whether that has helped before.
            self.session.outdated = false;
            tell_page(&Array::of1(&RELOAD.into()));
        }
        if std::mem::take(&mut self.session.forgotten) {
            tell_page(&Array::of1(&FORGOTTEN.into()));
            // They were playing, and still have to read this.
            self.shown_at = 0.0;
        }
        if let Some(why) = &self.session.refused {
            if self.shown_at == 0.0 {
                self.shown_at = start;
                complain(why);
            }
            return;
        }
        let (view, controls) = (&mut self.view, &mut self.controls);
        self.page.show_keys(&controls.keys, controls.pad);
        view.look(controls, &self.session.world, self.session.me);
        let did = [controls.mouse.0, controls.mouse.1, controls.held.len() as f32].map(f64::from);
        controls.mouse = (0.0, 0.0);
        controls.wheel = 0.0;
        controls.asked.clear();
        controls.struck.clear();
        let inputs = self.session.act(start, |world, me| {
            let input = view.control(controls, world, me);
            // A press counts for one tick, and holding for all of them.
            controls.pressed.clear();
            input
        });
        if let Some(inputs) = inputs {
            self.send(&inputs);
        }
        let ruled = now();
        if let Some(film) = &mut self.session.film {
            film.begin(start);
        }
        let scene = scene(&mut self.view, &self.session, start, &mut self.page);
        self.tell_changes();
        let shown = now();
        let Some(mut scene) = scene else {
            if start - self.started > 5.0 && self.shown_at == 0.0 {
                self.shown_at = start;
                complain(
                    "The server has not let us in yet. Is it running, and is its time not paused? See `cargo das time`",
                );
            }
            return;
        };
        if let Some(trace) = &mut self.trace {
            let Eye { turn, at, field_of_view } = scene.eye;
            trace.extend([start, at.x, at.y, at.z]);
            trace.extend([turn.x, turn.y, turn.z, turn.w, field_of_view].map(f64::from));
            trace.extend(did);
            trace.push(self.busy.last().copied().unwrap_or(0.0));
            let place =
                self.view.camera(&self.session, start).map_or(0, |camera| camera.spot.place.to_bits());
            trace.push(place as f64);
        }
        let Some(screen) = &mut self.screen else { return };
        let picture = screen.surface.get_current_texture();
        let waited = now();
        let mut drawn = [waited; 2];
        match picture {
            wgpu::CurrentSurfaceTexture::Success(picture)
            | wgpu::CurrentSurfaceTexture::Suboptimal(picture) => {
                let format = screen.settings.view_formats.first().copied();
                let target = picture
                    .texture
                    .create_view(&wgpu::TextureViewDescriptor { format, ..Default::default() });
                if self.turns {
                    screen.renderer.skip_hidden(now() % 10.0 < 5.0);
                }
                screen.renderer.draw(&scene, &target);
                drawn = [screen.renderer.prepared_at(), now()];
                // After this picture, so that the next one can use them.
                self.helpers.take_orders(&mut scene.orders);
                let hidden = !self.curtain.is_open();
                let mut allowance = Allowance::after_picture(start * 1000.0, now() * 1000.0, period, hidden);
                self.helpers.deliver(&mut screen.renderer, &mut self.view, &mut allowance);
                let sharper = packs::take_some(&self.packs, &mut screen.renderer, &mut allowance);
                self.helpers.take_unshaped(&mut screen.renderer);
                let queue = &screen.renderer.gpu().queue;
                queue.present(picture);
                if self.first.load(Relaxed) == 0 {
                    let (first, opened) = (self.first.clone(), self.opened);
                    queue.on_submitted_work_done(move || {
                        let _ = first.compare_exchange(0, (now() - opened).to_bits(), Relaxed, Relaxed);
                    });
                    loading("Bringing in the details", 0.92);
                }
                let there = |pack: &das_render::Pack| pack.is_whole() && !pack.has_waiting();
                let whole = self.best && self.helpers.is_idle() && self.packs.iter().all(there) && !sharper;
                if self.curtain.after_picture(now(), whole) {
                    tell_page(&Array::of3(&VALUES.into(), &"loading".into(), &"done".into()));
                }
            }
            _ => screen.surface.configure(&screen.renderer.gpu().device, &screen.settings),
        }
        self.frames.push(start);
        let end = now();
        if end - start > self.slowest.0 {
            let ends = [start, heard, ruled, shown, waited, drawn[0], drawn[1], end];
            self.slowest = (end - start, std::array::from_fn(|part| ends[part + 1] - ends[part]));
        }
        self.busy.push(end - start);
        self.tell_how_it_goes(start, scene.items.len());
    }

    /// Everything that the page does not know yet.
    fn tell_changes(&mut self) {
        let page = &mut self.page;
        page.set("me", self.session.me.to_string());
        page.set("invitation", self.session.invitation.as_str());
        if !page.changed.is_empty() {
            let list = Array::of1(&VALUES.into());
            for (name, value) in page.changed.drain(..) {
                list.push(&name.into());
                list.push(&value.into());
            }
            tell_page(&list);
        }
        if !page.plays.is_empty() {
            tell_page(&Array::of2(&PLAYS.into(), &Float32Array::from(&page.plays[..])));
            page.plays.clear();
        }
        if !page.notes.is_empty() {
            tell_page(&Array::of2(&NOTES.into(), &Float32Array::from(&page.notes[..])));
            page.notes.clear();
        }
        let loops = !page.loops.is_empty();
        if loops || self.told.2 {
            tell_page(&Array::of2(&LOOPS.into(), &Float32Array::from(&page.loops[..])));
            page.loops.clear();
        }
        if page.mouse_free != self.told.0 {
            tell_page(&Array::of2(&FREE_MOUSE.into(), &page.mouse_free.into()));
        }
        let mix = page.room.mix();
        if mix.iter().zip(self.told.1).any(|(now, told)| (now - told).abs() > 0.01) {
            tell_page(&Array::of2(&ROOM.into(), &Float32Array::from(&mix[..])));
            self.told.1 = mix;
        }
        (self.told.0, self.told.2) = (page.mouse_free, loops);
    }

    fn tell_how_it_goes(&mut self, start: f64, items: usize) {
        if start - self.shown_at < 1.0 || self.frames.len() < 2 {
            return;
        }
        let passed = start - self.shown_at;
        self.shown_at = start;
        if let Some(trace) = &mut self.trace {
            tell_page(&Array::of2(&TRACE.into(), &js_sys::Float64Array::from(&trace[..])));
            trace.clear();
        }
        let mut gaps: Vec<f64> = self.frames.windows(2).map(|pair| (pair[1] - pair[0]) * 1000.0).collect();
        gaps.sort_by(f64::total_cmp);
        self.busy.sort_by(f64::total_cmp);
        let at = |list: &[f64], part: f64| list[((list.len() - 1) as f64 * part) as usize];
        let wrong = self.session.corrections;
        let mut card = self.screen.as_ref().map(|screen| screen.renderer.times()).unwrap_or_default();
        card.values_mut().for_each(|times| times.sort_by(f64::total_cmp));
        let whole = card.get("everything").map(|times| at(times, 0.5));
        let scale = match whole {
            Some(whole) => self.keep_up.second(whole, self.room),
            None => {
                self.keep_up.second_without_clock(at(&gaps, 0.5), at(&self.busy, 0.5) * 1000.0, self.room)
            }
        };
        if let Some(screen) = &mut self.screen {
            screen.renderer.set_scale(scale);
            if let Some(id) = screen.renderer.shared_id() {
                let words = format!(
                    "two things in different places have the id {id:#x}, so neither is drawn well while it moves. Give each its own, such as das_render::named(\"my cables\", number)"
                );
                console::warn_1(&words.into());
            }
            if self.keep_up.needs_quick() {
                if !std::mem::replace(&mut self.gave_up, true) {
                    let mut most: Vec<_> = card.iter().filter(|(name, _)| **name != "everything").collect();
                    most.sort_by(|a, b| at(b.1, 0.5).total_cmp(&at(a.1, 0.5)));
                    let most =
                        most.iter().take(4).map(|(name, times)| format!("{name} {:.1}", at(times, 0.5)));
                    let words = format!(
                        "gave up traced light: even small pictures took {:.0} ms on the graphics card for seconds ({}). Mirrors and light are plain now",
                        whole.unwrap_or_default(),
                        most.collect::<Vec<_>>().join(", ")
                    );
                    console::warn_1(&words.into());
                }
                screen.renderer.use_quick_detail();
            } else if self.best {
                screen.renderer.use_full_detail();
            }
        }
        let card = match card.remove("everything") {
            None => "graphics card not measured".to_owned(),
            Some(all) => {
                let steps: Vec<_> =
                    card.iter().map(|(name, times)| format!("{name} {:.2}", at(times, 0.5))).collect();
                let whole =
                    format!("{:.2} ms on the graphics card, slowest {:.2} ms", at(&all, 0.5), at(&all, 1.0));
                format!("{whole}\n  {}", steps.join(", "))
            }
        };
        let slowest = PARTS.iter().zip(self.slowest.1);
        let slowest: Vec<_> = slowest.map(|(name, took)| format!("{name} {:.1}", took * 1000.0)).collect();
        let slowest = slowest.join(", ");
        let lamps = self.screen.as_mut().map(|screen| screen.renderer.count_lamps()).unwrap_or_default();
        let [asked, places, lost] = lamps;
        let skins = self.screen.as_ref().map(|screen| screen.renderer.count_skins()).unwrap_or_default();
        let skins = format!(
            "{asked} lamps ask for shadows, {} of them stay dark because they are too many, {lost} lost their place\n{} skins, {} of {} pictures in full, {} softer than they should be",
            asked.saturating_sub(places),
            skins.worn,
            skins.full,
            skins.room,
            skins.soft
        );
        self.slowest = Default::default();
        let words = format!(
            "{:.0} pictures a second, slowest {:.1} ms\n{:.2} ms of work each, slowest {:.2} ms: {slowest}\n{card}\n{:.2} million triangles\n{skins}\npictures worked out at {:.0}% of their full width{}\n{items} things, {:.0} kbit/s over {}\n{} of {} guesses wrong, {} by more than 5 cm, worst {:.3} m\nfirst picture {:.1} s after opening the page, {} MB of memory",
            1000.0 / at(&gaps, 0.5),
            at(&gaps, 1.0),
            at(&self.busy, 0.5) * 1000.0,
            at(&self.busy, 1.0) * 1000.0,
            self.screen.as_ref().map_or(0, |screen| screen.renderer.triangles()) as f64 / 1e6,
            scale * 100.0,
            if self.keep_up.needs_quick() {
                ", WITHOUT traced light, because the card was too slow"
            } else {
                ""
            },
            self.received as f64 * 8.0 / 1000.0 / passed,
            self.pipe.name(),
            wrong.wrong,
            wrong.checked,
            wrong.felt,
            wrong.worst,
            f64::from_bits(self.first.load(Relaxed)),
            core::arch::wasm32::memory_size(0) >> 4,
        );
        (self.frames, self.busy, self.received) = (vec![start], Vec::new(), 0);
        tell_page(&Array::of2(&NUMBERS.into(), &words.as_str().into()));
        if start - self.started > 5.0
            && let Some(screen) = &self.screen
            && let Some(name) = self.report.take()
        {
            report(name, words, &screen.canvas);
        }
    }
}

/// Sends a picture and the numbers to the server, for tests that run without anyone watching.
fn report(name: String, words: String, canvas: &OffscreenCanvas) {
    let picture = canvas.convert_to_blob();
    wasm_bindgen_futures::spawn_local(async move {
        let send = async || -> Fallible {
            let picture = wasm_bindgen_futures::JsFuture::from(picture?).await?;
            for (kind, body) in [("txt", JsValue::from_str(&words)), ("png", picture)] {
                let options = RequestInit::new();
                options.set_method("POST");
                options.set_body(&body);
                let path = format!("/report/{name}.{kind}");
                wasm_bindgen_futures::JsFuture::from(scope().fetch_with_str_and_init(&path, &options))
                    .await?;
            }
            Ok(())
        };
        if let Err(problem) = send().await {
            console::error_2(&failed("the report was not sent"), &problem);
        }
    });
}
