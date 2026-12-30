//! Which key does what: the game names its actions, and the player may give them other keys.

use crate::Key;
use std::{borrow::Cow, collections::BTreeMap};

/// Something the player can do, and the keys that do it until they choose others.
///
/// Keys are named by where they are on a US keyboard, like `KeyW`, `Space` and `Digit1`. The mouse has `Mouse0` (left),
/// `Mouse1` and `Mouse2`. A gamepad has `PadA`, `PadB`, `PadX`, `PadY`, `PadUp`, `PadDown`, `PadLeft`, `PadRight`,
/// `LeftBumper`, `RightBumper`, `LeftTrigger`, `RightTrigger`, `LeftStick` and `RightStick` pressed in, `PadView`, and
/// `StickUp`, `StickDown`, `StickLeft` and `StickRight` for the left stick. A finger on the left half of a touch screen is
/// that stick too. The right stick and the right half turn the head, as the mouse does.
#[derive(Clone, Copy, Debug)]
pub struct Action {
    /// For the code, like `jump`. Ask [`Controls`](crate::Controls) for it.
    pub name: &'static str,
    /// For the player, like "Jump".
    pub says: &'static str,
    pub keys: &'static [&'static str],
}

/// The actions of a game with the keys that this player chose.
#[derive(Clone, Debug, Default)]
pub struct Keys {
    actions: &'static [Action],
    /// Only for actions that the player changed.
    chosen: BTreeMap<&'static str, Vec<Key>>,
    /// The next key is for this action.
    pub(crate) waits: Option<&'static str>,
}

/// Keys that have a name of their own for the player.
const SAID: [(&str, &str); 37] = [
    ("Mouse0", "Left click"),
    ("Mouse1", "Middle click"),
    ("Mouse2", "Right click"),
    ("ShiftLeft", "Shift"),
    ("ShiftRight", "Right Shift"),
    ("ControlLeft", "Ctrl"),
    ("ControlRight", "Right Ctrl"),
    ("AltLeft", "Alt"),
    ("AltRight", "Right Alt"),
    ("ArrowUp", "Up"),
    ("ArrowDown", "Down"),
    ("ArrowLeft", "Left"),
    ("ArrowRight", "Right"),
    ("PadA", "A"),
    ("PadB", "B"),
    ("PadX", "X"),
    ("PadY", "Y"),
    ("PadUp", "D-pad up"),
    ("PadDown", "D-pad down"),
    ("PadLeft", "D-pad left"),
    ("PadRight", "D-pad right"),
    ("PadView", "View"),
    ("LeftBumper", "LB"),
    ("RightBumper", "RB"),
    ("LeftTrigger", "LT"),
    ("RightTrigger", "RT"),
    ("LeftStick", "Left stick pressed"),
    ("RightStick", "Right stick pressed"),
    ("StickUp", "Left stick up"),
    ("StickDown", "Left stick down"),
    ("StickLeft", "Left stick left"),
    ("StickRight", "Left stick right"),
    ("Minus", "-"),
    ("Equal", "="),
    ("BracketLeft", "["),
    ("BracketRight", "]"),
    ("Backquote", "`"),
];

/// How a key is called on the screen.
pub fn said(key: &str) -> Cow<'_, str> {
    if let Some((_, said)) = SAID.iter().find(|(name, _)| *name == key) {
        return (*said).into();
    }
    let letter = key.strip_prefix("Key").or_else(|| key.strip_prefix("Digit"));
    letter.unwrap_or(key).into()
}

/// Whether a gamepad or a touch screen has it, and not a keyboard or a mouse.
pub fn of_a_pad(key: &str) -> bool {
    ["Pad", "Stick", "Left", "Right"].iter().any(|start| key.starts_with(start))
}

impl Keys {
    /// Two actions with one name, or an action without a key, are mistakes in the game.
    pub fn new(actions: &'static [Action]) -> Result<Self, String> {
        for (i, action) in actions.iter().enumerate() {
            let name = action.name;
            if actions[..i].iter().any(|other| other.name == name) {
                return Err(format!("two actions are called \"{name}\". Give one of them another name"));
            }
            if action.keys.is_empty() {
                return Err(format!("the action \"{name}\" has no keys. Give it one, like \"KeyF\""));
            }
            if name.is_empty() || name.contains(|c: char| c.is_whitespace() || "=,;".contains(c)) {
                return Err(format!("\"{name}\" cannot name an action. Use letters, such as \"jump\""));
            }
        }
        Ok(Self { actions, ..Self::default() })
    }

    pub fn actions(&self) -> &'static [Action] {
        self.actions
    }

    /// The keys that do this now.
    pub fn of<'a>(&'a self, action: &'a Action) -> impl Iterator<Item = &'a str> {
        let chosen = self.chosen.get(action.name);
        let own = if chosen.is_some() { &[] } else { action.keys };
        chosen.into_iter().flatten().map(String::as_str).chain(own.iter().copied())
    }

    /// What a key does. It can be more than one thing, such as in a ship and on foot.
    pub fn does<'a>(&'a self, key: &'a str) -> impl Iterator<Item = &'a str> {
        self.actions
            .iter()
            .filter(move |action| self.of(action).any(|own| own == key))
            .map(|action| action.name)
    }

    /// Gives an action a key, in place of those it had of the same sort: a key of a gamepad leaves the keyboard's alone.
    /// Whatever else that key did loses it, unless the game itself gave both the same key.
    pub fn give(&mut self, name: &str, key: &str) {
        let Some(action) = self.actions.iter().find(|action| action.name == name) else { return };
        let together = |other: &Action| {
            action.keys.iter().any(|own| other.keys.contains(own)) && !cfg!(fault = "keys_do_two_things")
        };
        for other in self.actions.iter().filter(|other| other.name != name) {
            let shares = together(other) || cfg!(fault = "keys_do_two_things");
            if !shares && self.of(other).any(|own| own == key) {
                let left = self.of(other).filter(|own| *own != key).map(str::to_owned).collect();
                self.chosen.insert(other.name, left);
            }
        }
        let mut keys = vec![key.to_owned()];
        keys.extend(self.of(action).filter(|own| of_a_pad(own) != of_a_pad(key)).map(str::to_owned));
        self.chosen.insert(action.name, keys);
    }

    /// Whether the next press chooses a key for an action, and does nothing else.
    pub fn choose(&self) -> bool {
        self.waits.is_some()
    }

    pub fn reset(&mut self) {
        self.chosen.clear();
        self.waits = None;
    }

    /// What the browser keeps until the next visit, like `jump=KeyJ,PadA;run=`.
    pub fn kept(&self) -> String {
        let each = self.chosen.iter().map(|(name, keys)| format!("{name}={}", keys.join(",")));
        each.collect::<Vec<_>>().join(";")
    }

    /// Takes that back. Actions that the game no longer has are left out.
    pub fn read(&mut self, kept: &str) {
        self.chosen.clear();
        for (name, keys) in kept.split(';').filter_map(|part| part.split_once('=')) {
            if let Some(action) = self.actions.iter().find(|action| action.name == name) {
                let keys = keys.split(',').filter(|key| !key.is_empty() && key.len() < 32);
                self.chosen.insert(action.name, keys.take(8).map(str::to_owned).collect());
            }
        }
    }

    /// The first key of an action for the hands that play now, as the player knows it. Empty if there is none.
    pub fn hint(&self, action: &Action, pad: bool) -> String {
        self.of(action).find(|key| of_a_pad(key) == pad).map_or(String::new(), |key| said(key).into_owned())
    }

    /// For a menu: what each action is called, its keys, what a button must ask for to change them, and whether it
    /// waits for a key now.
    pub fn rows(&self) -> impl Iterator<Item = [String; 4]> {
        self.actions.iter().map(|action| {
            let waits = self.waits == Some(action.name);
            let keys = self.of(action).map(said).collect::<Vec<_>>().join(", ");
            let keys = match (waits, keys.is_empty()) {
                (true, _) => "Press a key".to_owned(),
                (false, true) => "None".to_owned(),
                (false, false) => keys,
            };
            let mark = if waits { "waits" } else { "" };
            [action.says.to_owned(), keys, format!("key {}", action.name), mark.to_owned()]
        })
    }

    /// The engine's own buttons: `key jump` waits for a key, and `keys-reset` brings the game's keys back.
    ///
    /// Any other button ends the wait. Otherwise the first key they press in the game would become the new one.
    pub fn hear(&mut self, asked: &str) -> bool {
        // A setting that moved, such as `volume=0.5`, is no button.
        if !asked.contains('=') && !cfg!(fault = "a_closed_menu_still_waits_for_a_key") {
            self.waits = None;
        }
        if asked == "keys-reset" {
            self.reset();
            return true;
        }
        let Some(name) = asked.strip_prefix("key ") else { return false };
        self.waits = self.actions.iter().map(|action| action.name).find(|own| *own == name);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Controls;

    const ACTIONS: &[Action] = &[
        Action { name: "ahead", says: "Walk ahead", keys: &["KeyW", "StickUp"] },
        Action { name: "back", says: "Walk back", keys: &["KeyS", "StickDown"] },
        Action { name: "jump", says: "Jump", keys: &["Space", "PadA"] },
        Action { name: "rise", says: "Fly up", keys: &["Space", "PadA"] },
        Action { name: "shout", says: "Shout", keys: &["KeyV"] },
    ];

    fn controls() -> Controls {
        Controls { keys: Keys::new(ACTIONS).unwrap(), ..Controls::default() }
    }

    fn of(keys: &Keys, name: &str) -> Vec<String> {
        let action = ACTIONS.iter().find(|action| action.name == name).unwrap();
        keys.of(action).map(str::to_owned).collect()
    }

    #[test]
    fn an_action_lasts_as_long_as_any_of_its_keys() {
        let mut controls = controls();
        controls.push("KeyW", 1.0);
        controls.push("StickUp", 0.7);
        controls.push("KeyW", 0.0);
        assert!(controls.is_down("ahead") && !controls.held.contains("KeyW"));
        controls.pressed.clear();
        assert!((controls.axis("ahead", "back") - 0.7).abs() < 1e-6, "a stick can be half way");
        controls.push("StickUp", 0.2);
        assert!(!controls.is_down("ahead"), "that is not pressed any more");
        assert!((controls.axis("ahead", "back") - 0.2).abs() < 1e-6, "but it still walks");
        controls.push("Space", 1.0);
        assert!(controls.struck.contains("jump") && controls.struck.contains("rise"));
        controls.let_go();
        controls.pressed.clear();
        assert!(!controls.is_down("jump"));
    }

    #[test]
    fn a_key_the_player_chose_does_only_that() {
        let mut controls = controls();
        assert!(controls.keys.hear("key jump"));
        controls.push("KeyV", 1.0);
        assert!(!controls.is_down("shout") && !controls.is_down("jump"), "that press only chose");
        controls.push("KeyV", 0.0);
        controls.push("KeyV", 1.0);
        assert!(controls.is_down("jump") && !controls.is_down("shout"), "one key does two things");
        assert_eq!(of(&controls.keys, "jump"), ["KeyV", "PadA"], "the pad keeps its own");
        assert_eq!(of(&controls.keys, "rise"), ["Space", "PadA"]);
        // Two that the game gave the same key can share the next one too.
        controls.keys.give("rise", "KeyV");
        assert_eq!(of(&controls.keys, "jump"), ["KeyV", "PadA"]);
        // Escape leaves everything as it was.
        controls.keys.hear("key back");
        controls.push("Escape", 1.0);
        assert!(controls.keys.waits.is_none() && of(&controls.keys, "back") == ["KeyS", "StickDown"]);
    }

    #[test]
    fn another_button_ends_the_wait_for_a_key() {
        let mut controls = controls();
        controls.keys.hear("key back");
        assert!(!controls.keys.hear("volume=0.5") && controls.keys.waits.is_some(), "only a setting moved");
        assert!(!controls.keys.hear("play"), "the game wants to hear that too");
        controls.push("KeyV", 1.0);
        assert_eq!(
            of(&controls.keys, "back"),
            ["KeyS", "StickDown"],
            "a key of the game was taken for a choice"
        );
    }

    #[test]
    fn the_next_visit_has_the_same_keys() {
        let mut keys = Keys::new(ACTIONS).unwrap();
        keys.give("jump", "KeyV");
        let mut next = Keys::new(ACTIONS).unwrap();
        next.read(&keys.kept());
        assert_eq!(next.kept(), keys.kept());
        assert!(of(&next, "shout").is_empty());
        let rows: Vec<_> = next.rows().collect();
        assert_eq!(rows[2], ["Jump", "V, A", "key jump", ""]);
        assert_eq!(rows[4][1], "None");
        assert_eq!(
            (next.hint(&ACTIONS[0], false), next.hint(&ACTIONS[0], true)),
            ("W".into(), "Left stick up".into())
        );
        // From an older version of the game, or damaged.
        next.read("gone=KeyA;jump=;;=;ahead");
        assert!(of(&next, "jump").is_empty() && of(&next, "ahead") == ["KeyW", "StickUp"]);
        assert!(next.hear("keys-reset") && of(&next, "jump") == ["Space", "PadA"]);
        assert!(!next.hear("buy 4"));
    }

    #[test]
    fn mistakes_in_a_list_of_actions_are_explained() {
        const TWICE: &[Action] = &[ACTIONS[0], ACTIONS[0]];
        const NONE: &[Action] = &[Action { name: "wave", says: "Wave", keys: &[] }];
        assert!(Keys::new(TWICE).unwrap_err().contains("two actions are called \"ahead\""));
        assert!(Keys::new(NONE).unwrap_err().contains("\"wave\" has no keys"));
    }
}
