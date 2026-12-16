//! Gamepads and fingers. They send the same messages as the keyboard and the mouse.

use super::*;
use crate::pad;
use std::collections::HashMap;
use wasm_bindgen::closure::Closure;
use web_sys::{Gamepad, GamepadButton, HtmlElement, PointerEvent};

/// Points from where the finger came down to the stick fully over.
const REACH: f32 = 56.0;
/// A finger moves less than a mouse for the same turn.
const FINGER: f64 = 2.2;
/// A stick this far over moves on to the next button of a menu.
const NEXT: f32 = 0.6;

enum Finger {
    /// On a button of the page, which does this.
    Holds(String),
    /// The left stick, from where the finger came down.
    Stick(f32, f32),
    /// Turns the head, and was last here.
    Turns(f64, f64),
    /// The mouse of a menu or a map.
    Points,
}

#[derive(Default)]
pub struct Hands {
    /// Playing without the mouse, so nothing says so but this.
    pub play: Cell<bool>,
    fingers: RefCell<HashMap<i32, Finger>>,
    /// How far each key of the pad was pressed when last looked at.
    before: RefCell<HashMap<&'static str, f32>>,
    /// Pressed in a menu, so the game does not hear of them until they are pressed again.
    of_menu: RefCell<Vec<&'static str>>,
    looks: Cell<bool>,
    last: Cell<f64>,
}

impl Front {
    /// Says on the page what the player holds, for CSS.
    pub(super) fn use_hands(&self, which: &str) {
        if let Some(page) = self.document.document_element()
            && page.get_attribute("data-hands").as_deref() != Some(which)
        {
            let _ = page.set_attribute("data-hands", which);
        }
    }

    pub(super) fn playing(&self) -> bool {
        self.locked() || self.hands.play.get()
    }

    /// Starts or pauses playing without the mouse.
    pub(super) fn play_by_hand(&self, on: bool) {
        self.hands.play.set(on);
        if !on {
            self.document.exit_pointer_lock();
            self.tell(LET_GO, JsValue::NULL, JsValue::NULL);
        }
        self.tell(LOCKED, self.playing(), JsValue::NULL);
    }

    pub(super) fn hear_fingers(self: Rc<Self>) {
        // Or the browser scrolls and zooms.
        let canvas: &HtmlElement = self.canvas.unchecked_ref();
        let _ = canvas.style().set_property("touch-action", "none");
        let front = self.clone();
        listen(&self.window, "pointerdown", move |event: PointerEvent| front.finger_down(&event));
        let front = self.clone();
        listen(&self.window, "pointermove", move |event: PointerEvent| {
            let (x, y) = (f64::from(event.client_x()), f64::from(event.client_y()));
            match front.hands.fingers.borrow_mut().get_mut(&event.pointer_id()) {
                Some(Finger::Stick(from_x, from_y)) => {
                    front.move_stick((x as f32 - *from_x) / REACH, (y as f32 - *from_y) / REACH);
                }
                Some(Finger::Turns(was_x, was_y)) => {
                    front.tell(MOUSE, (x - *was_x) * FINGER, (y - *was_y) * FINGER);
                    (*was_x, *was_y) = (x, y);
                }
                Some(Finger::Points) => front.point(event.client_x(), event.client_y()),
                Some(Finger::Holds(_)) | None => {}
            }
        });
        for name in ["pointerup", "pointercancel"] {
            let front = self.clone();
            listen(&self.window, name, move |event: PointerEvent| {
                match front.hands.fingers.borrow_mut().remove(&event.pointer_id()) {
                    Some(Finger::Holds(action)) => front.tell(KEY_UP, action, JsValue::NULL),
                    Some(Finger::Stick(..)) => front.move_stick(0.0, 0.0),
                    Some(Finger::Points) => front.tell(KEY_UP, "Mouse0", JsValue::NULL),
                    Some(Finger::Turns(..)) | None => {}
                }
            });
        }
    }

    fn finger_down(&self, event: &PointerEvent) {
        let on: Option<Element> = event.target().and_then(|on| on.dyn_into().ok());
        let touch = event.pointer_type() == "touch";
        if touch {
            self.use_hands("touch");
            self.wake();
        }
        let holds = on.as_ref().and_then(|on| on.closest("[data-hold]").ok().flatten());
        let finger = if let Some(action) = holds.and_then(|part| part.get_attribute("data-hold")) {
            self.tell(KEY_DOWN, action.clone(), JsValue::NULL);
            Finger::Holds(action)
        } else if touch && on.is_some_and(|on| on == *self.canvas.unchecked_ref()) {
            let (x, y) = (event.client_x(), event.client_y());
            if self.free.get() {
                self.point(x, y);
                self.tell(KEY_DOWN, "Mouse0", JsValue::NULL);
                Finger::Points
            } else {
                if !self.playing() {
                    self.play_by_hand(true);
                }
                let left = x < self.canvas.client_width() / 2;
                let taken = |finger: &Finger| matches!(finger, Finger::Stick(..));
                if left && !self.hands.fingers.borrow().values().any(taken) {
                    Finger::Stick(x as f32, y as f32)
                } else {
                    Finger::Turns(f64::from(x), f64::from(y))
                }
            }
        } else {
            return;
        };
        // Otherwise the browser also sends a click, as if there were a mouse.
        event.prevent_default();
        self.hands.fingers.borrow_mut().insert(event.pointer_id(), finger);
    }

    fn move_stick(&self, x: f32, y: f32) {
        for (key, far) in pad::STICK.into_iter().zip(pad::stick(x, y)) {
            self.push(key, far);
        }
    }

    /// Tells the game if this key is pressed another way than before.
    fn push(&self, key: &'static str, far: f32) {
        if self.hands.before.borrow_mut().insert(key, far).unwrap_or(0.0) != far {
            self.tell(KEY_DOWN, key, far);
        }
    }

    pub(super) fn hear_pads(self: Rc<Self>) {
        let front = self.clone();
        listen(&self.window, "gamepadconnected", move |_: Event| {
            if !front.hands.looks.replace(true) {
                front.hands.last.set(js_sys::Date::now());
                front.clone().look_at_pad();
            }
        });
    }

    /// Browsers say nothing when a button is pressed. So this looks, once for each picture, while there is a pad.
    fn look_at_pad(self: Rc<Self>) {
        let pads = self.window.navigator().get_gamepads().unwrap_or_default();
        let known =
            |pad: &Gamepad| pad.connected() && pad.buttons().length() >= 16 && pad.axes().length() >= 4;
        let pad =
            pads.iter().filter(|pad| pad.is_object()).map(|pad| pad.unchecked_into::<Gamepad>()).find(known);
        let now = js_sys::Date::now();
        let seconds = (now - self.hands.last.replace(now)) as f32 / 1000.0;
        let Some(pad) = pad else {
            if !pads.iter().any(|pad| pad.is_object()) {
                self.hands.looks.set(false);
                pad::STICK.into_iter().chain(pad::BUTTONS).for_each(|key| self.push(key, 0.0));
                return;
            }
            return self.look_again();
        };
        let axis = |i| pad.axes().get(i).as_f64().unwrap_or(0.0) as f32;
        let sides = pad::stick(axis(0), axis(1));
        // While a finger is on the screen, the stick is its.
        let fingers = !self.hands.fingers.borrow().is_empty();
        let sticks = pad::STICK.into_iter().zip(sides).filter(|_| !fingers);
        let buttons = pad::BUTTONS.into_iter().zip(pad.buttons()).map(|(key, button)| {
            let button: GamepadButton = button.unchecked_into();
            (key, (button.value() as f32).max(f32::from(u8::from(button.pressed()))))
        });
        let mut of_menu = self.hands.of_menu.borrow_mut();
        for (key, far) in sticks.chain(buttons) {
            let before = self.hands.before.borrow().get(key).copied().unwrap_or(0.0);
            let struck = far >= NEXT && before < NEXT;
            if struck {
                self.use_hands("pad");
                self.wake();
                let menu = !self.playing() || self.free.get() || key == "PadMenu";
                if menu && !self.waits.get() {
                    of_menu.push(key);
                    self.hands.before.borrow_mut().insert(key, far);
                    self.in_menu(key);
                    continue;
                }
            }
            if of_menu.contains(&key) {
                self.hands.before.borrow_mut().insert(key, far);
                if far < NEXT {
                    of_menu.retain(|own| *own != key);
                }
                continue;
            }
            if self.playing() || self.waits.get() || far == 0.0 {
                self.push(key, far);
            }
        }
        drop(of_menu);
        let (right, down) = pad::turn(axis(2), axis(3), seconds);
        if self.playing() && (right, down) != (0.0, 0.0) {
            self.tell(MOUSE, right, down);
        }
        self.look_again();
    }

    fn look_again(self: Rc<Self>) {
        let front = self.clone();
        let next = Closure::once_into_js(move || front.look_at_pad());
        let _ = self.window.request_animation_frame(next.unchecked_ref());
    }

    /// A pad moves from button to button, and presses them.
    fn in_menu(&self, key: &str) {
        let there = |element: &HtmlElement| element.offset_width() > 0 && element.offset_height() > 0;
        let buttons: Vec<HtmlElement> = self
            .document
            .query_selector_all("[data-do], [data-keep]")
            .map(|list| {
                (0..list.length()).filter_map(|i| list.get(i)?.dyn_into().ok()).filter(there).collect()
            })
            .unwrap_or_default();
        let chosen = self.document.active_element();
        let at = buttons.iter().position(|button| chosen.as_ref() == Some(button.unchecked_ref()));
        let step = match key {
            "PadDown" | "PadRight" | "StickDown" | "StickRight" => 1,
            "PadUp" | "PadLeft" | "StickUp" | "StickLeft" => buttons.len().max(1) - 1,
            "PadA" => {
                match at {
                    Some(at) => buttons[at].click(),
                    None if buttons.is_empty() => self.play_by_hand(true),
                    None => _ = buttons[0].focus(),
                }
                return;
            }
            "PadB" if self.free.get() => {
                self.tell(KEY_DOWN, "Escape", JsValue::NULL);
                self.tell(KEY_UP, "Escape", JsValue::NULL);
                return;
            }
            "PadMenu" => return self.play_by_hand(!self.playing()),
            _ => return,
        };
        let next = at.map_or(0, |at| (at + step) % buttons.len());
        if let Some(button) = buttons.get(next) {
            let _ = button.focus();
        }
    }
}
