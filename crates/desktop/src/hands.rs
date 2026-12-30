//! Keys, buttons and gamepads, under the names that games know them by: those of a browser.

use std::collections::{BTreeMap, BTreeSet};
use winit::{
    event::MouseButton,
    keyboard::{KeyCode, PhysicalKey},
};

/// The name of a key by where it is on a US keyboard, such as `KeyW`. None for a key that nobody has a name for.
pub fn key(key: PhysicalKey) -> Option<String> {
    let PhysicalKey::Code(code) = key else { return None };
    Some(match code {
        // The only ones that are called differently.
        KeyCode::SuperLeft => "MetaLeft".to_owned(),
        KeyCode::SuperRight => "MetaRight".to_owned(),
        code => format!("{code:?}"),
    })
}

/// A browser counts them from the left, except for those at the side.
pub fn button(button: MouseButton) -> String {
    let number = match button {
        MouseButton::Left => 0,
        MouseButton::Middle => 1,
        MouseButton::Right => 2,
        MouseButton::Back => 3,
        MouseButton::Forward => 4,
        MouseButton::Other(number) => number,
    };
    format!("Mouse{number}")
}

/// A stick or a trigger this far over does something in a menu.
pub const NEXT: f32 = 0.6;

/// What a gamepad does.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Push {
    /// A key of the game is pressed this far now.
    Key(&'static str, f32),
    /// Pressed while nobody plays, or while a menu is there. The game does not hear of it.
    Menu(&'static str),
}

/// Remembers what is pressed, and for whom.
#[derive(Debug, Default)]
pub struct Presses {
    before: BTreeMap<&'static str, f32>,
    /// Pressed in a menu, so the game does not hear of them until they are pressed again.
    of_menu: BTreeSet<&'static str>,
}

impl Presses {
    /// `now` says how far each key is pressed. `plays` is whether this is for the game.
    pub fn sort(&mut self, now: impl IntoIterator<Item = (&'static str, f32)>, plays: bool) -> Vec<Push> {
        let mut all = Vec::new();
        for (key, far) in now {
            let before = self.before.insert(key, far).unwrap_or(0.0);
            if far >= NEXT && before < NEXT && (!plays || key == "PadMenu") {
                self.of_menu.insert(key);
                all.push(Push::Menu(key));
            } else if self.of_menu.contains(key) && !cfg!(fault = "a_menu_press_reaches_the_game") {
                if far < NEXT {
                    self.of_menu.remove(key);
                }
            } else if far != before && (plays || far == 0.0) {
                all.push(Push::Key(key, far));
            }
        }
        all
    }
}

/// What a gamepad says now: every key with how far it is pressed, and the right stick.
pub type Held = (Vec<(&'static str, f32)>, (f32, f32));

#[cfg(feature = "pad")]
pub use pads::Pads;

#[cfg(feature = "pad")]
mod pads {
    use super::Held;
    use das_client::pad::{BUTTONS, STICK, stick};
    use gilrs::{Axis, Button, Error, Gilrs};

    /// In the order of [`BUTTONS`].
    const ORDER: [Button; 16] = [
        Button::South,
        Button::East,
        Button::West,
        Button::North,
        Button::LeftTrigger,
        Button::RightTrigger,
        Button::LeftTrigger2,
        Button::RightTrigger2,
        Button::Select,
        Button::Start,
        Button::LeftThumb,
        Button::RightThumb,
        Button::DPadUp,
        Button::DPadDown,
        Button::DPadLeft,
        Button::DPadRight,
    ];

    /// The gamepads of this computer, if it can have any.
    pub struct Pads(Option<Gilrs>);

    impl Pads {
        pub fn find() -> Self {
            Self(match Gilrs::new() {
                Ok(pads) => Some(pads),
                Err(Error::NotImplemented(_)) => None,
                Err(error) => {
                    eprintln!("gamepads do not work here ({error}). The keyboard and the mouse do");
                    None
                }
            })
        }

        /// The first one whose buttons are known. With none, nothing is pressed.
        pub fn look(&mut self) -> Held {
            let Some(pads) = &mut self.0 else { return Held::default() };
            while pads.next_event().is_some() {}
            let Some((_, pad)) = pads.gamepads().find(|(_, pad)| pad.is_connected()) else {
                return (STICK.into_iter().chain(BUTTONS).map(|key| (key, 0.0)).collect(), (0.0, 0.0));
            };
            let far = |button| {
                let data = pad.button_data(button);
                data.map_or(0.0, |data| data.value().max(f32::from(u8::from(data.is_pressed()))))
            };
            // Here up is more, and in a browser less.
            let sides = stick(pad.value(Axis::LeftStickX), -pad.value(Axis::LeftStickY));
            let buttons = BUTTONS.into_iter().zip(ORDER.map(far));
            let turns = (pad.value(Axis::RightStickX), -pad.value(Axis::RightStickY));
            (STICK.into_iter().zip(sides).chain(buttons).collect(), turns)
        }
    }
}

#[cfg(not(feature = "pad"))]
pub struct Pads;

#[cfg(not(feature = "pad"))]
impl Pads {
    pub fn find() -> Self {
        Self
    }

    pub fn look(&mut self) -> Held {
        Held::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// From the list of the browsers: <https://www.w3.org/TR/uievents-code/>.
    #[test]
    fn keys_have_the_names_that_browsers_give_them() {
        use KeyCode as K;
        for (code, name) in [
            (K::KeyW, "KeyW"),
            (K::Digit1, "Digit1"),
            (K::Space, "Space"),
            (K::Enter, "Enter"),
            (K::Escape, "Escape"),
            (K::Tab, "Tab"),
            (K::Backspace, "Backspace"),
            (K::ShiftLeft, "ShiftLeft"),
            (K::ShiftRight, "ShiftRight"),
            (K::ControlLeft, "ControlLeft"),
            (K::AltLeft, "AltLeft"),
            (K::AltRight, "AltRight"),
            (K::SuperLeft, "MetaLeft"),
            (K::SuperRight, "MetaRight"),
            (K::ArrowUp, "ArrowUp"),
            (K::ArrowLeft, "ArrowLeft"),
            (K::Backquote, "Backquote"),
            (K::BracketLeft, "BracketLeft"),
            (K::Semicolon, "Semicolon"),
            (K::Comma, "Comma"),
            (K::Period, "Period"),
            (K::Slash, "Slash"),
            (K::Minus, "Minus"),
            (K::Equal, "Equal"),
            (K::Backslash, "Backslash"),
            (K::IntlBackslash, "IntlBackslash"),
            (K::Quote, "Quote"),
            (K::CapsLock, "CapsLock"),
            (K::PageUp, "PageUp"),
            (K::Home, "Home"),
            (K::Delete, "Delete"),
            (K::Numpad0, "Numpad0"),
            (K::NumpadAdd, "NumpadAdd"),
            (K::NumpadEnter, "NumpadEnter"),
            (K::ContextMenu, "ContextMenu"),
            (K::F1, "F1"),
            (K::F12, "F12"),
        ] {
            assert_eq!(key(PhysicalKey::Code(code)).as_deref(), Some(name));
        }
        assert_eq!(key(PhysicalKey::Unidentified(winit::keyboard::NativeKeyCode::Unidentified)), None);
        let all = [MouseButton::Left, MouseButton::Middle, MouseButton::Right, MouseButton::Back];
        assert_eq!(all.map(button), ["Mouse0", "Mouse1", "Mouse2", "Mouse3"]);
    }

    #[test]
    fn a_button_that_was_pressed_in_a_menu_does_nothing_in_the_game() {
        let mut presses = Presses::default();
        assert_eq!(presses.sort([("PadA", 1.0), ("StickUp", 0.3)], false), [Push::Menu("PadA")]);
        // The game begins while it is still held.
        assert_eq!(presses.sort([("PadA", 1.0)], true), []);
        assert_eq!(presses.sort([("PadA", 0.0)], true), []);
        assert_eq!(presses.sort([("PadA", 1.0)], true), [Push::Key("PadA", 1.0)]);
        assert_eq!(presses.sort([("PadA", 1.0)], true), [], "nothing changed");
        // A menu opens, and what is held is let go of.
        assert_eq!(presses.sort([("PadA", 0.0)], false), [Push::Key("PadA", 0.0)]);
        assert_eq!(
            presses.sort([("StickUp", 0.0), ("StickUp", 0.5)], true).last(),
            Some(&Push::Key("StickUp", 0.5))
        );
        assert_eq!(presses.sort([("PadMenu", 1.0)], true), [Push::Menu("PadMenu")], "it always pauses");
    }
}
