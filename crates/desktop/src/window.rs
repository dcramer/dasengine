//! The window, and everything that comes in through it. All of it is on the main thread, because a Mac wants it so.

use crate::{
    AssetStore, AudioOut, Config, SilentAudio, Touch, clock, folders,
    folders::Kind,
    grip::{Grip, Wheel},
    hands::{self, Pads, Presses, Push},
    html::Source,
    inside::Running,
    player::{Drawn, Mouse, Player},
    settings::Settings,
    stop, web,
    wish::Wish,
};
use das_client::{Page, View, allowance::Pace, pad};
use das_game::Game;
use das_render::{Detail, Gpu, Renderer, Screen, wait};
use das_server::Rules;
use std::{
    marker::PhantomData,
    sync::{
        Arc,
        mpsc::{Receiver, TryRecvError, channel},
    },
    time::{Duration, Instant},
};
use winit::{
    application::ApplicationHandler,
    dpi::{LogicalSize, PhysicalSize},
    event::{DeviceEvent, DeviceId, ElementState, KeyEvent, MouseScrollDelta, WindowEvent},
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    window::{CursorGrabMode, Fullscreen, Icon, Window, WindowId, WindowLevel},
};

/// Seconds between two times that a window which nobody sees speaks with the world. Who is silent for a second counts as lost.
const HEARTBEAT: f64 = 0.5;
/// Seconds until a window is asked again that had no room for a picture.
const REST: f64 = 0.01;

pub fn play<V: View, R: Rules<Game = V::Game>>(
    config: &Config,
    wish: &Wish,
    store: &AssetStore,
) -> Result<(), String> {
    let name = config.name;
    let page = Source::new(name, config.page, wish.page.clone())?;
    let settings = Settings::open(folders::folder(Kind::Settings, name)?.join("settings.txt"))?;
    let keep = wish.keep.as_ref().map(|file| folders::world(name, file.as_deref())).transpose()?;
    let events = EventLoop::new().map_err(|error| {
        format!(
            "no window can be opened ({error}). Is there a screen? Without one, --shot a.png draws a picture"
        )
    })?;
    stop::listen();
    let mut app = App::<V, R> {
        name: name.to_owned(),
        icon: config.icon.map(window_icon).transpose()?,
        silent: wish.silent,
        behind: wish.behind,
        page: Some(web::Paper {
            source: page,
            query: wish.query.clone(),
            folder: folders::folder(Kind::Cache, name)?,
        }),
        store: store.clone(),
        settings: Some(settings),
        world: Some(Running::start::<R>(keep)?),
        shown: None,
        done: Ok(()),
        rules: PhantomData,
    };
    let ran = events.run_app(&mut app);
    // On a Mac it never comes back from there, so everything important happens in `exiting`.
    app.end();
    app.done.and(ran.map_err(|error| format!("the window stopped working ({error}). Start the game again")))
}

struct App<V: View, R> {
    name: String,
    icon: Option<Icon>,
    silent: bool,
    /// Opens it behind all others, and leaves the mouse alone.
    behind: bool,
    /// Until there is a window to lay it over.
    page: Option<web::Paper>,
    store: AssetStore,
    /// Until there is a player who has them.
    settings: Option<Settings>,
    world: Option<Running>,
    shown: Option<Shown<V>>,
    done: Result<(), String>,
    rules: PhantomData<R>,
}

/// Everything there is as long as there is a window.
struct Shown<V: View> {
    /// First, because it lies over the window and has to go before it.
    player: Player<V>,
    window: Arc<Window>,
    behind: bool,
    screen: Screen,
    /// Comes from another thread, because making its shaders takes seconds.
    maker: Receiver<Renderer>,
    renderer: Option<Renderer>,
    grip: Grip,
    /// What the player holds, as the page knows it: `keys` or `pad`.
    hands: &'static str,
    wheel: Wheel,
    pads: Pads,
    presses: Presses,
    pace: Pace,
    /// Whether other windows cover all of it, and whether it cannot be seen for this or another reason.
    covered: bool,
    hidden: bool,
    numbers: bool,
    /// Asks for no picture before this time.
    rests_until: f64,
    /// When the player last spoke with the world, and when the pad was last looked at.
    spoke: f64,
    looked: f64,
}

/// Where the sound goes.
fn speak(silent: bool) -> Box<dyn AudioOut> {
    #[cfg(feature = "audio")]
    if !silent {
        return Box::new(crate::CpalAudio::start());
    }
    let _ = silent;
    Box::new(SilentAudio)
}

fn window_icon(bytes: &[u8]) -> Result<Icon, String> {
    let wrong = |error| format!("cannot read the window icon ({error}). Supply an 8-bit RGBA PNG");
    let mut reader = png::Decoder::new(std::io::Cursor::new(bytes)).read_info().map_err(wrong)?;
    if reader.output_color_type() != (png::ColorType::Rgba, png::BitDepth::Eight) {
        return Err("the window icon needs an 8-bit RGBA PNG. Export it with transparency".into());
    }
    let mut pixels = vec![0; reader.output_buffer_size().ok_or("window icon too large. Use a smaller PNG")?];
    let frame = reader.next_frame(&mut pixels).map_err(wrong)?;
    Icon::from_rgba(pixels, frame.width, frame.height)
        .map_err(|error| format!("cannot set the window icon ({error}). Try a smaller PNG"))
}

impl<V: View, R: Rules<Game = V::Game>> App<V, R> {
    fn open(&mut self, events: &ActiveEventLoop) -> Result<Shown<V>, String> {
        let looks = Window::default_attributes()
            .with_window_icon(self.icon.clone())
            .with_title(<R::Game as Game>::NAME)
            .with_inner_size(LogicalSize::new(1280.0, 720.0))
            .with_active(!self.behind)
            .with_window_level(if self.behind { WindowLevel::AlwaysOnBottom } else { WindowLevel::Normal });
        #[cfg(windows)]
        let looks = {
            use winit::platform::windows::WindowAttributesExtWindows;
            looks.with_taskbar_icon(self.icon.clone())
        };
        let looks = web::looks(looks);
        let window = events.create_window(looks).map_err(|error| {
            format!("no window can be opened ({error}). Is there a screen? Without one, --shot a.png draws a picture")
        })?;
        let window = Arc::new(window);
        let PhysicalSize { width, height } = window.inner_size();
        let (mut gpu, screen) = wait(Screen::open(window.clone(), width, height))?;
        gpu.keep_pipelines(&folders::pipelines(&self.name)?);
        let maker = make(gpu, &screen)?;
        let ui = web::lay_over(&window, self.page.take().ok_or("the window was opened twice")?);
        let door = self.world.as_ref().ok_or("there is no world any more")?.door();
        let settings = self.settings.take().ok_or("the window was opened twice")?;
        let audio = speak(self.silent);
        let mut player = Player::begin(&self.store, settings, Page::interactive(), ui, audio, door)?;
        player.say("loading-words", "Preparing the graphics");
        player.say("loading-part", "0.5");
        player.resize(width, height, window.scale_factor());
        Ok(Shown {
            player,
            window,
            behind: self.behind,
            screen,
            maker,
            renderer: None,
            grip: Grip::default(),
            hands: "keys",
            wheel: Wheel::default(),
            pads: Pads::find(),
            presses: Presses::default(),
            pace: Pace::default(),
            covered: false,
            hidden: false,
            numbers: false,
            rests_until: 0.0,
            spoke: 0.0,
            looked: 0.0,
        })
    }

    fn fail(&mut self, events: &ActiveEventLoop, problem: String) {
        // What came first is the cause of the rest.
        if self.done.is_ok() {
            self.done = Err(problem);
        }
        events.exit();
    }

    /// Everything that has to be on the disk goes there. The second time it does nothing.
    fn end(&mut self) {
        if let Some(shown) = self.shown.take() {
            if shown.grip.is_taken() {
                shown.hold_mouse(false);
            }
            // The player goes with it, and lets go of the world.
            let saved = shown.renderer.as_ref().map_or(Ok(()), |renderer| renderer.gpu().save_pipelines());
            saved.unwrap_or_else(|problem| eprintln!("PROBLEM: {problem}"));
        }
        if let Some(world) = self.world.take() {
            let kept = world.finish();
            if let Err(problem) = &kept {
                eprintln!("PROBLEM: {problem}");
            }
            if self.done.is_ok() {
                self.done = kept;
            }
        }
    }
}

/// Makes a renderer on another thread, with all of its shaders, so that the window answers meanwhile.
fn make(gpu: Gpu, screen: &Screen) -> Result<Receiver<Renderer>, String> {
    let (to, from) = channel();
    let (format, (width, height)) = (screen.format(), screen.size());
    let work = move || {
        // Both kinds, so that a card which is too slow for the full ones can change at any time.
        let mut renderer = Renderer::with_detail(gpu, format, width.max(1), height.max(1), Detail::Quick);
        renderer.use_full_detail();
        let _ = to.send(renderer);
    };
    let thread = std::thread::Builder::new().name("makes shaders".to_owned()).spawn(work);
    thread.map_err(|error| format!("the renderer got no thread ({error}). Close other programs"))?;
    Ok(from)
}

impl<V: View> Shown<V> {
    /// Hides the mouse and keeps it in the window, or gives it back.
    fn hold_mouse(&self, on: bool) {
        if self.behind {
            return;
        }
        self.window.set_cursor_visible(!on);
        let grab = |how| self.window.set_cursor_grab(how);
        // Not every system can hold it in one place. Within the window does as well, because only its movement counts.
        let done = if on {
            grab(CursorGrabMode::Locked).or_else(|_| grab(CursorGrabMode::Confined))
        } else {
            grab(CursorGrabMode::None)
        };
        if let Err(error) = done {
            eprintln!(
                "PROBLEM: the mouse cannot be held in the window ({error}), so it may leave it while you play"
            );
        }
    }

    /// Does what the [`Grip`] decided, and tells the player.
    fn grip(&mut self, change: Option<bool>) {
        if let Some(mut on) = change {
            if on && !self.behind && !self.is_in_front() {
                // Somebody works in another window, and that one has the mouse. A click brings it back.
                on = self.grip.leave().is_none();
            }
            self.hold_mouse(on);
        }
        self.player.plays(self.grip.plays(), self.grip.is_taken());
    }

    /// Whether keys go to this window, or to the page in it.
    fn is_in_front(&mut self) -> bool {
        self.window.has_focus() || self.player.ui().has_keys()
    }

    fn use_hands(&mut self, which: &'static str) {
        if std::mem::replace(&mut self.hands, which) != which {
            self.player.say("hands", which);
        }
    }

    fn resize(&mut self) {
        let PhysicalSize { width, height } = self.window.inner_size();
        self.screen.resize(width, height);
        // One that is minimised has no size, and there is nothing to be drawn.
        let (width, height) = self.screen.size();
        if width > 0 && height > 0 {
            if let Some(renderer) = &mut self.renderer {
                renderer.resize(width, height);
            }
            self.player.resize(width, height, self.window.scale_factor());
        }
        self.hide();
    }

    /// Nobody hears a game that they cannot see. Windows says that a window is minimised only with its size.
    fn hide(&mut self) {
        let PhysicalSize { width, height } = self.window.inner_size();
        let hidden = self.covered || width == 0 || height == 0;
        if hidden != std::mem::replace(&mut self.hidden, hidden) {
            self.player.rest(hidden);
        }
    }

    fn hear_key(&mut self, event: &KeyEvent) {
        if let Some(key) = hands::key(event.physical_key).filter(|_| !event.repeat) {
            self.push_key(&key, event.state == ElementState::Pressed);
        }
    }

    /// A key, or an action that a button of the page holds.
    fn push_key(&mut self, key: &str, down: bool) {
        self.player.ui().stir();
        if down {
            self.use_hands("keys");
        }
        match key {
            "Escape" if down && self.grip.is_taken() => {
                let change = self.grip.escape();
                return self.grip(change);
            }
            "F3" if down => {
                self.numbers = !self.numbers;
                self.player.say("numbers-wanted", if self.numbers { "1" } else { "" });
            }
            "F11" if down => {
                let full = self.window.fullscreen().is_none().then_some(Fullscreen::Borderless(None));
                self.window.set_fullscreen(full);
            }
            _ => {}
        }
        self.player.controls.push(key, if down { 1.0 } else { 0.0 });
    }

    /// A button of the mouse that was pressed on the picture and not on the page.
    fn hear_button(&mut self, name: &str, down: bool) {
        self.player.ui().stir();
        self.use_hands("keys");
        let chooses = self.player.controls.keys.choose();
        if self.grip.is_taken() || self.grip.is_free() || chooses {
            self.player.controls.push(name, if down { 1.0 } else { 0.0 });
        } else if down {
            let change = self.grip.play();
            self.grip(change);
        }
    }

    /// What the player did while the page had the keys and the mouse.
    fn hear_touches(&mut self) {
        for touch in self.player.touches() {
            match touch {
                Touch::Key(name, down) if name.starts_with("Mouse") => self.hear_button(&name, down),
                Touch::Key(name, down) => self.push_key(&name, down),
                Touch::Point(x, y) if self.grip.is_free() => self.player.controls.pointer = (x, y),
                Touch::Point(..) => {}
                Touch::Wheel(notches) => self.player.controls.wheel += notches,
                // While it is played, the page has not lost the keys but given them away.
                Touch::Left if !self.grip.is_taken() => self.player.controls.let_go(),
                Touch::Left => {}
                Touch::Nothing => {
                    let change = self.grip.play_by_hand(true);
                    self.grip(change);
                }
            }
        }
    }

    fn hear_pad(&mut self, now: f64) {
        let seconds = (now - std::mem::replace(&mut self.looked, now)) as f32;
        let (held, stick) = self.pads.look();
        let chooses = self.player.controls.keys.choose();
        for push in self.presses.sort(held, chooses || (self.grip.plays() && !self.grip.is_free())) {
            let plays = self.grip.plays();
            if !matches!(push, Push::Key(_, far) if far < hands::NEXT) {
                self.use_hands("pad");
                self.player.ui().stir();
            }
            let change = match push {
                Push::Key(key, far) => {
                    self.player.controls.push(key, far);
                    continue;
                }
                Push::Menu("PadB") if self.grip.is_free() => {
                    self.player.controls.push("Escape", 1.0);
                    self.player.controls.push("Escape", 0.0);
                    continue;
                }
                Push::Menu("PadMenu") => self.grip.play_by_hand(!plays),
                Push::Menu(key) if self.player.ui().press(key) => continue,
                Push::Menu("PadA") if !plays => self.grip.play_by_hand(true),
                Push::Menu(_) => continue,
            };
            self.grip(change);
        }
        if self.grip.plays() {
            let (right, down) = pad::turn(stick.0, stick.1, seconds);
            self.player.controls.mouse.0 += right;
            self.player.controls.mouse.1 += down;
        }
    }

    /// One picture, from what the world says to the screen.
    fn picture(&mut self) {
        let Some(renderer) = &mut self.renderer else { return };
        // This waits until the screen is ready, so what comes after it is as new as can be.
        let Some(frame) = self.screen.next_frame(renderer.gpu()) else {
            self.rests_until = clock() + REST;
            return;
        };
        let start = clock();
        let period = self.pace.picture(start * 1000.0);
        self.hear_pad(start);
        self.spoke = start;
        self.player.hear(start);
        self.hear_touches();
        match self.player.hear_page() {
            // Who holds a gamepad needs no mouse.
            Some(Mouse::Play) if self.hands == "pad" => {
                let change = self.grip.play_by_hand(true);
                self.grip(change);
            }
            Some(Mouse::Play) => {
                let change = self.grip.play();
                self.grip(change);
            }
            Some(Mouse::Pause) => {
                let change = self.grip.leave();
                self.grip(change);
            }
            None => {}
        }
        let scene = self.player.think(start);
        if self.player.mouse_free != self.grip.is_free() {
            let change = self.grip.free(self.player.mouse_free);
            self.grip(change);
        }
        let (Some(renderer), Some(mut scene)) = (&mut self.renderer, scene) else {
            // Without a picture nothing waits for the screen.
            self.rests_until = clock() + REST;
            return;
        };
        renderer.draw(&scene, &frame.view);
        self.window.pre_present_notify();
        frame.show(renderer.gpu());
        let work = (clock() - start) * 1000.0;
        self.player.after_picture(renderer, &mut scene, Drawn { start, period, work });
        if let Some(words) = self.player.keep_up(renderer, start)
            && self.numbers
        {
            println!("{words}");
            self.player.say("numbers", &words);
        }
    }
}

impl<V: View, R: Rules<Game = V::Game>> ApplicationHandler for App<V, R> {
    fn resumed(&mut self, events: &ActiveEventLoop) {
        if self.shown.is_some() || self.done.is_err() {
            return;
        }
        match self.open(events) {
            Ok(shown) => self.shown = Some(shown),
            Err(problem) => self.fail(events, problem),
        }
    }

    fn window_event(&mut self, events: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        let Some(shown) = &mut self.shown else { return };
        match event {
            WindowEvent::CloseRequested | WindowEvent::Destroyed => events.exit(),
            WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. } => shown.resize(),
            // The page took the keys, and the player is still here.
            WindowEvent::Focused(false) if shown.player.ui().has_keys() => {}
            WindowEvent::Focused(true) => {
                let with_mouse = shown.grip.is_taken();
                shown.player.ui().set_interactive(!with_mouse);
            }
            WindowEvent::Focused(false) => {
                let change = shown.grip.leave();
                shown.grip(change);
                shown.player.controls.let_go();
            }
            WindowEvent::Occluded(hidden) => {
                shown.covered = hidden;
                shown.hide();
            }
            // Keys that were held before the window was in front are not meant for it.
            WindowEvent::KeyboardInput { event, is_synthetic: false, .. } => shown.hear_key(&event),
            WindowEvent::MouseInput { state, button, .. } => {
                shown.hear_button(&hands::button(button), state == ElementState::Pressed);
            }
            WindowEvent::CursorMoved { position, .. } if shown.grip.is_free() => {
                let PhysicalSize { width, height } = shown.window.inner_size().cast::<f64>();
                let part = |at: f64, all: f64| (at / all.max(1.0) * 2.0 - 1.0) as f32;
                shown.player.controls.pointer = (part(position.x, width), -part(position.y, height));
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let notches = match delta {
                    MouseScrollDelta::LineDelta(_, lines) => shown.wheel.lines(lines, clock()),
                    MouseScrollDelta::PixelDelta(by) => {
                        shown.wheel.points((by.y / shown.window.scale_factor()) as f32, clock())
                    }
                };
                shown.player.ui().stir();
                shown.player.controls.wheel += notches;
            }
            WindowEvent::RedrawRequested => shown.picture(),
            _ => {}
        }
    }

    fn device_event(&mut self, _: &ActiveEventLoop, _: DeviceId, event: DeviceEvent) {
        if let (DeviceEvent::MouseMotion { delta: (x, y) }, Some(shown)) = (event, &mut self.shown)
            && shown.grip.is_taken()
        {
            shown.player.ui().stir();
            shown.player.controls.mouse.0 += x as f32;
            shown.player.controls.mouse.1 += y as f32;
        }
    }

    fn about_to_wait(&mut self, events: &ActiveEventLoop) {
        if stop::is_wanted() {
            return events.exit();
        }
        if self.world.as_ref().is_some_and(Running::is_over) {
            let why = self.world.take().map_or(Ok(()), Running::finish);
            return self.fail(events, why.err().unwrap_or("the world ended by itself".to_owned()));
        }
        let Some(shown) = &mut self.shown else { return };
        if shown.renderer.is_none() {
            match shown.maker.try_recv() {
                Ok(mut renderer) => {
                    shown.player.furnish(&mut renderer);
                    renderer.gpu().save_pipelines().unwrap_or_else(|problem| eprintln!("PROBLEM: {problem}"));
                    shown.renderer = Some(renderer);
                    shown.resize();
                    shown.player.connect();
                    shown.player.say("loading-words", "Bringing in the details");
                    shown.player.say("loading-part", "0.92");
                }
                Err(TryRecvError::Empty) => {
                    // The page shows that something happens, although there is no picture.
                    shown.player.tell();
                    shown.rests_until = clock() + REST;
                }
                Err(TryRecvError::Disconnected) => {
                    let problem = "the shaders could not be made. The lines above say why";
                    return self.fail(events, problem.to_owned());
                }
            }
        }
        let now = clock();
        if shown.renderer.is_some() && now - shown.spoke > HEARTBEAT {
            // Nobody asks for pictures of a window that is hidden or minimised.
            shown.spoke = now;
            shown.player.stay(now);
        }
        let next = if shown.hidden { now + HEARTBEAT } else { shown.rests_until };
        if next <= now {
            shown.window.request_redraw();
        }
        // Not longer, because Ctrl+C and the heartbeat ring no bell.
        let rest = (next - now).clamp(REST, HEARTBEAT * 0.5);
        events.set_control_flow(ControlFlow::WaitUntil(Instant::now() + Duration::from_secs_f64(rest)));
    }

    fn exiting(&mut self, _: &ActiveEventLoop) {
        self.end();
    }
}
