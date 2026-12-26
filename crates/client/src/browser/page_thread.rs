mod hands;

use super::{
    ASKED, CANVAS, FORGET, FORGOTTEN, FREE_MOUSE, Fallible, HIDDEN, KEY_DOWN, KEY_UP, LET_GO, LOCKED, LOOPS,
    MOUSE, NOTES, NUMBERS, PLAYS, POINTER, RELOAD, ROOM, SIZE, SOUND, TRACE, VALUES, WHEEL, WORDS, failed,
    hooks::Hooks, listen, sound::Speaker,
};
use crate::age::{Month, is_old_enough};
use crate::words::{Words, best};
use js_sys::{Array, Float32Array};
use std::{cell::Cell, cell::RefCell, rc::Rc};
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{
    Document, Element, Event, HtmlCanvasElement, HtmlElement, HtmlInputElement, KeyboardEvent, MessageEvent,
    MouseEvent, WheelEvent, Window, Worker, WorkerOptions, WorkerType, console,
};

const STOPPED: &str =
    "The game stopped because of an error. Reload the page. The browser's console says more.";
/// "yes" or "no", once they have said when they were born.
const OLD_ENOUGH: &str = "old-enough";
/// Under these names the browser keeps who we are, and when the page last loaded itself again.
const KEY: &str = "das-key";
const KEYS: &str = "das-keys";
const LANGUAGE: &str = "das-language";
const RELOADED: &str = "das-reloaded";
const TOO_OLD: &str = "This browser cannot draw from a second thread. Use a current Chrome.";

pub fn page() {
    // Without this a mistake here only says "unreachable".
    std::panic::set_hook(Box::new(|panic| console::error_1(&failed(panic))));
    if let Err(problem) = Front::start() {
        console::error_2(&failed("the page could not start"), &problem);
    }
}

/// What the page thread knows.
struct Front {
    window: Window,
    document: Document,
    canvas: HtmlCanvasElement,
    worker: Worker,
    hooks: Hooks,
    speaker: RefCell<Speaker>,
    /// A menu or a map is there, and the mouse belongs to it.
    free: Cell<bool>,
    started: Cell<bool>,
    /// The next key goes to an action, whoever has the mouse.
    waits: Cell<bool>,
    hands: hands::Hands,
    invitation: RefCell<String>,
    /// The languages of the game besides English.
    languages: RefCell<Vec<Words>>,
    /// Names this version of the page.
    build: String,
}

impl Front {
    fn start() -> Fallible {
        let window = web_sys::window().ok_or("there is no window")?;
        let document = window.document().ok_or("there is no page")?;
        let canvas = document.query_selector("canvas")?.ok_or("the page has no canvas")?.unchecked_into();
        let options = WorkerOptions::new();
        options.set_type(WorkerType::Module);
        let build =
            document.query_selector("meta[name=das-build]")?.and_then(|meta| meta.get_attribute("content"));
        let build = build.unwrap_or_default();
        // It tells the server, which knows whether that is still the newest one.
        let worker = Worker::new_with_options(&format!("/worker.js?page={build}"), &options)?;
        let front = Rc::new(Self {
            hooks: Hooks::find(&document)?,
            window,
            document,
            canvas,
            worker,
            speaker: RefCell::new(Speaker::new()),
            free: Cell::new(false),
            started: Cell::new(false),
            waits: Cell::new(false),
            hands: hands::Hands::default(),
            invitation: RefCell::default(),
            languages: RefCell::default(),
            build,
        });
        front.clone().hear_worker();
        front.clone().hear_keys();
        front.clone().hear_mouse();
        front.clone().hear_fingers();
        front.clone().hear_pads();
        front.use_hands("keys");
        front.hear_window();
        Ok(())
    }

    fn tell(&self, kind: u8, a: impl Into<JsValue>, b: impl Into<JsValue>) {
        let _ = self.worker.post_message(&Array::of3(&kind.into(), &a.into(), &b.into()));
    }

    /// The mouse turns the head from now on. Without what the system adds to quick moves, so that the same way of the hand
    /// is always the same turn. Where a browser cannot do that, as usual.
    fn lock(&self) {
        let ask = || -> Fallible<js_sys::Promise> {
            let options = js_sys::Object::new();
            js_sys::Reflect::set(&options, &"unadjustedMovement".into(), &true.into())?;
            let lock = js_sys::Reflect::get(&self.canvas, &"requestPointerLock".into())?;
            lock.dyn_into::<js_sys::Function>()?.call1(&self.canvas, &options)?.dyn_into()
        };
        // Older browsers give no promise, and have done it.
        let Ok(asked) = ask() else { return };
        let canvas = self.canvas.clone();
        wasm_bindgen_futures::spawn_local(async move {
            let Err(problem) = wasm_bindgen_futures::JsFuture::from(asked).await else { return };
            let name = js_sys::Reflect::get(&problem, &"name".into()).ok().and_then(|name| name.as_string());
            if name.as_deref() == Some("NotSupportedError") {
                canvas.request_pointer_lock();
            }
        });
    }

    fn say(&self, words: &str) {
        self.hooks.set("problem", words);
    }

    fn hear_worker(self: Rc<Self>) {
        let front = self.clone();
        listen(&self.worker, "message", move |event: MessageEvent| {
            let data = event.data();
            if let Some(words) = data.as_string() {
                front.say(&words);
            } else if let Some(list) = data.dyn_ref::<Array>() {
                if let Err(problem) = front.hear(list) {
                    console::error_1(&problem);
                }
            } else if !front.started.replace(true) {
                // It is listening now. Anything sent earlier would have been lost.
                front.begin();
            }
        });
        listen(&self.worker.clone(), "error", move |_: Event| self.say(STOPPED));
    }

    // The worker posts one batch before drawing. Chrome can present the OffscreenCanvas
    // independently of the next DOM paint, so either can miss a refresh. Apply the whole
    // batch in this message handler without waiting for another animation frame.
    fn values(&self, list: &Array) -> Fallible {
        for i in (1..list.length()).step_by(2) {
            let name = list.get(i).as_string().unwrap_or_default();
            let value = list.get(i + 1).as_string().unwrap_or_default();
            self.hooks.set(&name, &value);
            match name.as_str() {
                "invitation" => {
                    self.invitation.replace(value);
                }
                "keys-wait" => self.waits.set(!value.is_empty()),
                "keys-kept" => {
                    if let Ok(store) = self.store() {
                        let _ = store.set_item(KEYS, &value);
                    }
                }
                // So that a tool can find this player in the running game.
                "me" => {
                    if let Some(page) = self.document.document_element() {
                        page.set_attribute("data-me", &value)?;
                    }
                }
                _ => {}
            }
        }
        Ok(())
    }

    fn hear(&self, list: &Array) -> Fallible {
        let kind = list.get(0).as_f64().unwrap_or_default() as u8;
        if kind == VALUES {
            return self.values(list);
        }
        let numbers = || list.get(1).unchecked_into::<Float32Array>().to_vec();
        let mut speaker = self.speaker.borrow_mut();
        speaker.listen();
        match kind {
            // For whoever watches. Nobody does unless a tool made this list.
            TRACE => {
                let watched = js_sys::Reflect::get(&self.window, &"dasTrace".into())?;
                if let Some(watched) = watched.dyn_ref::<Array>() {
                    watched.push(&list.get(1));
                }
            }
            NUMBERS => {
                self.hooks.set("problem", "");
                let numbers = list.get(1).as_string().unwrap_or_default();
                self.hooks.set("numbers", &format!("{numbers}\n{}", speaker.report()));
            }
            SOUND => {
                let sound = list.get(1).as_f64().unwrap_or_default() as usize;
                speaker.add(sound, list.get(2).unchecked_into::<Float32Array>().to_vec())?;
            }
            PLAYS => speaker.play(&numbers())?,
            LOOPS => speaker.keep(&numbers())?,
            NOTES => speaker.play_notes(&numbers())?,
            WORDS => {
                self.languages.replace(Words::read(&list.get(1).as_string().unwrap_or_default())?);
                let kept = self.store().and_then(|store| store.get_item(LANGUAGE)).ok().flatten();
                self.speak(&kept.or(self.window.navigator().language()).unwrap_or_default());
            }
            RELOAD => self.reload()?,
            // Our key and what the player chose, with their keys. Nothing else is ever put there.
            FORGOTTEN => self.store()?.clear()?,
            ROOM => speaker.room(&numbers()),
            FREE_MOUSE => {
                let was = self.free.replace(list.get(1).is_truthy());
                if self.free.get() {
                    self.document.exit_pointer_lock();
                } else if was && !self.hands.play.get() {
                    // The menu is gone, so the mouse turns the head again.
                    self.lock();
                }
            }
            _ => {}
        }
        Ok(())
    }

    /// Lets the player in, if they do not have to say first how old they are.
    fn begin(&self) {
        if let Some((part, _)) = self.age_part() {
            let kept = self.store().and_then(|store| store.get_item(OLD_ENOUGH)).ok().flatten();
            if kept.as_deref() != Some("yes") {
                let _ = part.set_attribute("data-is", if kept.is_some() { "too-young" } else { "asked" });
                let _ = part.remove_attribute("hidden");
                return;
            }
            let _ = part.set_attribute("hidden", "");
        }
        if let Err(problem) = self.hand_over() {
            self.say(TOO_OLD);
            console::error_1(&problem);
        }
    }

    /// The part of the page that asks, and the least age. One that cannot be read lets nobody in.
    fn age_part(&self) -> Option<(Element, u32)> {
        let part = self.document.query_selector("[data-least-age]").ok()??;
        let least = part.get_attribute("data-least-age").and_then(|age| age.trim().parse().ok());
        if least.is_none() {
            console::error_1(&failed("data-least-age should be a number of years, like 13"));
        }
        Some((part, least.unwrap_or(u32::MAX)))
    }

    /// They said when they were born.
    fn hear_age(&self) {
        let Some((part, least)) = self.age_part() else { return };
        // Only the first answer counts, or a child would try until it fits.
        if part.get_attribute("data-is").as_deref() == Some("too-young") || part.has_attribute("hidden") {
            return;
        }
        let number = |name: &str| {
            let input = part.query_selector(&format!("input[name={name}]")).ok()??;
            input.unchecked_into::<HtmlInputElement>().value().trim().parse().ok()
        };
        let today = js_sys::Date::new_0();
        let now = Month { year: today.get_full_year(), month: today.get_month() + 1 };
        let born = number("year").zip(number("month")).map(|(year, month)| Month { year, month });
        let Some(enough) = born.and_then(|born| is_old_enough(born, now, least)) else {
            let _ = part.set_attribute("data-is", "unclear");
            return;
        };
        if let Ok(store) = self.store() {
            let _ = store.set_item(OLD_ENOUGH, if enough { "yes" } else { "no" });
        }
        let _ = part.set_attribute("data-is", if enough { "" } else { "too-young" });
        if enough {
            let _ = part.set_attribute("hidden", "");
            if let Err(problem) = self.hand_over() {
                self.say(TOO_OLD);
                console::error_1(&problem);
            }
        }
    }

    /// Gives the canvas away, and what the player chose at an earlier visit.
    fn hand_over(&self) -> Fallible {
        let offscreen = self.canvas.transfer_control_to_offscreen()?;
        let query = self.window.location().search()?;
        let key = self.key().unwrap_or_default();
        let message =
            Array::of5(&CANVAS.into(), &offscreen, &self.pixels(), &query.clone().into(), &key.into());
        // When the player opened the page.
        message.push(&self.window.performance().map_or(0.0, |clock| clock.time_origin()).into());
        let keys = self.store().and_then(|store| store.get_item(KEYS)).ok().flatten();
        message.push(&keys.unwrap_or_default().into());
        self.worker.post_message_with_transfer(&message, &Array::of1(&offscreen))?;
        let wanted = query.contains("report=");
        self.hooks.set("numbers-wanted", if wanted { "1" } else { "" });
        if wanted && let Some(page) = self.document.document_element() {
            // Or the first F3 would show what is there already.
            let _ = page.toggle_attribute_with_force("data-numbers", true);
        }
        // For tests: ?hold=KeyW,KeyD and ?ask=menu
        for part in query.trim_start_matches('?').split('&') {
            if let Some(keys) = part.strip_prefix("hold=") {
                self.tell(LOCKED, true, JsValue::NULL);
                keys.split(',').for_each(|key| self.tell(KEY_DOWN, key, JsValue::NULL));
            } else if let Some(asked) = part.strip_prefix("ask=") {
                asked.split(',').for_each(|one| self.tell(ASKED, one.replace('+', " "), JsValue::NULL));
            }
        }
        let inputs = self.document.query_selector_all("[data-keep]")?;
        for input in (0..inputs.length()).filter_map(|i| inputs.get(i)) {
            let input: HtmlInputElement = input.unchecked_into();
            let name = input.get_attribute("data-keep").unwrap_or_default();
            if let Ok(Some(kept)) = self.store().and_then(|store| store.get_item(&name)) {
                if input.type_() == "checkbox" {
                    input.set_checked(kept == "1");
                } else {
                    input.set_value(&kept);
                }
            }
            self.chosen(&input);
        }
        Ok(())
    }

    fn store(&self) -> Fallible<web_sys::Storage> {
        self.window.local_storage()?.ok_or("this browser keeps nothing between visits".into())
    }

    /// The secret that says who this is, at every visit. It is made at the first one.
    fn key(&self) -> Fallible<String> {
        let kept = self.store().and_then(|store| store.get_item(KEY));
        if let Ok(Some(key)) = kept {
            return Ok(key);
        }
        let mut bytes = [0; 16];
        self.window.crypto()?.get_random_values_with_u8_array(&mut bytes)?;
        let key: String = bytes.iter().map(|byte| format!("{byte:02x}")).collect();
        // Without a store, as in a private window, it is good for one visit.
        if let Ok(store) = self.store() {
            let _ = store.set_item(KEY, &key);
        }
        Ok(key)
    }

    /// The server has another version. Loading the page again helps, unless something between us keeps an old one.
    fn reload(&self) -> Fallible {
        let now = js_sys::Date::now();
        let store = self.window.session_storage()?.ok_or("this browser keeps nothing between visits")?;
        let last = store.get_item(RELOADED)?.unwrap_or_default();
        let (when, build) = last.split_once(' ').unwrap_or_default();
        // Another version than last time: so that did help.
        if build != self.build || now - when.parse().unwrap_or(0.0) > 20_000.0 {
            store.set_item(RELOADED, &format!("{now} {}", self.build))?;
            self.window.location().reload()?;
        }
        Ok(())
    }

    /// Says everything in another language from now on.
    fn speak(&self, asked: &str) {
        let languages = self.languages.borrow();
        let words = best(&languages, asked);
        let code = words.map_or("en", |words| words.code.as_str());
        let mut rows = vec![("en", "English")];
        rows.extend(languages.iter().map(|words| (words.code.as_str(), words.name.as_str())));
        let row = |(other, name): &(&str, &str)| {
            format!("{other}\t{name}\tlanguage {other}\t{}", if *other == code { "now" } else { "" })
        };
        if let Some(root) = self.document.document_element() {
            let _ = root.set_attribute("lang", code);
            // Written from right to left.
            let back = ["ar", "fa", "he", "ur"].contains(&code.split('-').next().unwrap_or_default());
            let _ = root.set_attribute("dir", if back { "rtl" } else { "ltr" });
        }
        self.hooks.speak(words.cloned());
        self.hooks.set("languages", &rows.iter().map(row).collect::<Vec<_>>().join("\n"));
    }

    /// Copies a link to this world, and shows it if that is not allowed.
    fn invite(&self, button: &Element) {
        let location = self.window.location();
        let here = location.origin().unwrap_or_default() + &location.pathname().unwrap_or_default();
        let link = format!("{here}?with={}", self.invitation.borrow());
        // Pages that are not on https have no clipboard, whatever the types say.
        let clipboard = self.window.navigator().clipboard();
        if clipboard.is_undefined() {
            button.set_text_content(Some(&link));
        } else {
            let _ = clipboard.write_text(&link);
            button.set_text_content(Some(&self.hooks.said("The link is copied")));
        }
    }

    /// The second click means it.
    fn forget(&self, button: &Element) {
        if button.get_attribute("data-is").as_deref() == Some("sure") {
            self.say("Deleting everything about you.");
            self.tell(FORGET, JsValue::NULL, JsValue::NULL);
            return;
        }
        let sure = button.get_attribute("data-sure");
        let sure = sure.as_deref().unwrap_or("Click again to delete. This cannot be undone");
        button.set_text_content(Some(&self.hooks.said(sure)));
        let _ = button.set_attribute("data-is", "sure");
    }

    fn chosen(&self, input: &HtmlInputElement) {
        let name = input.get_attribute("data-keep").unwrap_or_default();
        let value = match input.type_().as_str() {
            "checkbox" => u8::from(input.checked()).to_string(),
            _ => input.value(),
        };
        if let Ok(store) = self.store() {
            let _ = store.set_item(&name, &value);
        }
        match name.as_str() {
            "volume" => self.speaker.borrow_mut().volume(value.parse().unwrap_or(0.7)),
            "music" => self.speaker.borrow_mut().music(value.parse().unwrap_or(0.7)),
            _ => {}
        }
        // For CSS.
        if let Some(root) = self.document.document_element() {
            let _ = root.set_attribute(&format!("data-kept-{name}"), &value);
            let _ =
                root.unchecked_ref::<HtmlElement>().style().set_property(&format!("--kept-{name}"), &value);
        }
        self.tell(ASKED, format!("{name}={value}"), JsValue::NULL);
    }

    fn wake(&self) {
        if let Err(problem) = self.speaker.borrow_mut().wake() {
            console::error_2(&failed("there is no sound"), &problem);
        }
    }

    /// Where a free mouse is.
    fn point(&self, x: i32, y: i32) {
        let part = |at: i32, all: i32| f64::from(at) / f64::from(all.max(1)) * 2.0 - 1.0;
        let across = part(x, self.canvas.client_width());
        self.tell(POINTER, across, -part(y, self.canvas.client_height()));
    }

    fn locked(&self) -> bool {
        self.document.pointer_lock_element().is_some_and(|element| element == *self.canvas.unchecked_ref())
    }

    fn hear_keys(self: Rc<Self>) {
        for (name, kind) in [("keydown", KEY_DOWN), ("keyup", KEY_UP)] {
            let front = self.clone();
            listen(&self.window, name, move |event: KeyboardEvent| {
                let writes = |element: Element| {
                    element.tag_name() == "INPUT" && element.get_attribute("type").as_deref() != Some("range")
                };
                if front.document.active_element().is_some_and(writes) {
                    return;
                }
                let code = event.code();
                if kind == KEY_DOWN {
                    front.use_hands("keys");
                }
                if front.locked() || front.free.get() || front.waits.get() || code == "Tab" {
                    // Tab, space and the like belong to the game while playing. F5 and F12 stay the browser's.
                    if !code.starts_with('F') || code.len() == 1 {
                        event.prevent_default();
                    }
                }
                if code == "F3" && kind == KEY_DOWN {
                    event.prevent_default();
                    let shown = front.document.document_element();
                    let shown = shown.map(|page| page.toggle_attribute("data-numbers"));
                    let on = shown.and_then(Result::ok).unwrap_or(false);
                    front.hooks.set("numbers-wanted", if on { "1" } else { "" });
                }
                if !event.repeat() {
                    front.tell(kind, code, JsValue::NULL);
                }
            });
        }
    }

    fn hear_mouse(self: Rc<Self>) {
        for (name, kind) in [("mousedown", KEY_DOWN), ("mouseup", KEY_UP)] {
            let front = self.clone();
            listen(&self.window, name, move |event: MouseEvent| {
                let on_canvas = event.target().is_some_and(|on| on == *front.canvas.unchecked_ref());
                if kind == KEY_DOWN {
                    front.wake();
                }
                if kind == KEY_DOWN {
                    front.use_hands("keys");
                }
                // While a new key is chosen, a button of the page is still a button.
                let on: Option<Element> = event.target().and_then(|on| on.dyn_into().ok());
                let button = on.is_some_and(|on| matches!(on.closest("[data-do]"), Ok(Some(_))));
                let chooses = front.waits.get() && !button;
                if front.locked() || chooses || (front.free.get() && (on_canvas || kind == KEY_UP)) {
                    front.tell(kind, format!("Mouse{}", event.button()), JsValue::NULL);
                } else if kind == KEY_DOWN && on_canvas {
                    front.lock();
                }
            });
        }
        let front = self.clone();
        listen(&self.window, "mousemove", move |event: MouseEvent| {
            if front.locked() {
                front.tell(MOUSE, event.movement_x(), event.movement_y());
            } else if front.free.get() {
                front.point(event.client_x(), event.client_y());
            }
        });
        let front = self.clone();
        let gathered = Cell::new((0.0, 0.0));
        listen(&self.window, "wheel", move |event: WheelEvent| {
            let on: Option<Element> = event.target().and_then(|on| on.dyn_into().ok());
            // A list on the page scrolls, and the game does nothing.
            if on.is_some_and(|on| matches!(on.closest(".menu, .sheet, details"), Ok(Some(_)))) {
                return;
            }
            // A notch of a wheel is about 100. A trackpad sends many small moves, which together make one.
            let lines = if event.delta_mode() == 0 { 1.0 } else { 34.0 };
            let (before, at) = gathered.get();
            let before = if event.time_stamp() - at > 250.0 { 0.0 } else { before };
            let whole = before + event.delta_y() * lines;
            let notches = (whole / 60.0).trunc().clamp(-1.0, 1.0);
            gathered.set((if notches == 0.0 { whole } else { 0.0 }, event.time_stamp()));
            if notches != 0.0 {
                front.tell(WHEEL, -notches, JsValue::NULL);
            }
        });
        let front = self.clone();
        // Ctrl and W together close a page, and no page can prevent that. It can only ask first.
        listen(&self.window, "beforeunload", move |event: Event| {
            if front.locked() {
                event.prevent_default();
            }
        });
        listen(&self.window, "contextmenu", |event: Event| event.prevent_default());
        let front = self.clone();
        listen(&self.document, "click", move |event: MouseEvent| {
            let on: Option<Element> = event.target().and_then(|on| on.dyn_into().ok());
            let Some(Ok(Some(button))) = on.map(|on| on.closest("[data-do]")) else { return };
            let asked = button.get_attribute("data-do").unwrap_or_default();
            if let Some(code) = asked.strip_prefix("language ") {
                if let Ok(store) = front.store() {
                    let _ = store.set_item(LANGUAGE, code);
                }
                front.speak(code);
                return;
            }
            if asked == "play" {
                let page = front.document.document_element();
                if page.and_then(|page| page.get_attribute("data-hands")).as_deref() == Some("keys") {
                    front.lock();
                } else {
                    front.play_by_hand(true);
                }
            }
            if asked == "pause" {
                front.play_by_hand(false);
                return;
            }
            if asked == "my-age" {
                front.hear_age();
                return;
            }
            if asked == "invite" {
                front.invite(&button);
                return;
            }
            if asked == "forget-me" {
                front.forget(&button);
                return;
            }
            front.tell(ASKED, asked, JsValue::NULL);
        });
        listen(&self.document.clone(), "input", move |event: Event| {
            let input = event.target().and_then(|on| on.dyn_into::<HtmlInputElement>().ok());
            if let Some(input) = input.filter(|input| input.has_attribute("data-keep")) {
                self.chosen(&input);
            }
        });
    }

    fn hear_window(self: Rc<Self>) {
        let front = self.clone();
        listen(&self.document, "pointerlockchange", move |_: Event| {
            if !front.locked() && !front.free.get() {
                // Escape, which means the same whatever else is in their hands.
                front.hands.play.set(false);
            }
            front.tell(LOCKED, front.playing(), JsValue::NULL);
        });
        let front = self.clone();
        listen(&self.window, "resize", move |_: Event| front.tell(SIZE, front.pixels(), JsValue::NULL));
        let front = self.clone();
        listen(&self.document, "visibilitychange", move |_: Event| {
            let hidden = front.document.hidden();
            front.tell(HIDDEN, hidden, JsValue::NULL);
            if let Err(problem) = front.speaker.borrow().rest(hidden) {
                console::error_2(&failed("the sound could not be stopped or go on"), &problem);
            }
        });
        listen(&self.window.clone(), "blur", move |_: Event| self.tell(LET_GO, JsValue::NULL, JsValue::NULL));
    }

    /// The window's size in real pixels, not zoomed ones.
    fn pixels(&self) -> JsValue {
        let window = &self.window;
        let number = |value: Fallible<JsValue>| value.ok().and_then(|value| value.as_f64()).unwrap_or(1.0);
        let scale = window.device_pixel_ratio();
        let size = |value: f64| JsValue::from_f64((value * scale).round().clamp(1.0, 8192.0));
        Array::of2(&size(number(window.inner_width())), &size(number(window.inner_height()))).into()
    }
}
