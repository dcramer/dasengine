//! What lies over the picture, for whatever shows it.

/// What the player did while the page had the keys and the mouse, for whoever gives it to the game.
#[derive(Clone, Debug, PartialEq)]
pub enum Touch {
    /// A key such as `KeyW`, a button such as `Mouse0` that was not on a button of the page, or the action of a `data-hold`.
    /// Whether it is pressed or let go.
    Key(String, bool),
    /// Where a free mouse is: from -1 at the left and at the bottom to 1.
    Point(f32, f32),
    /// Notches. More than 0 is away from the hand.
    Wheel(f32),
    /// The page no longer hears when a key is let go.
    Left,
    /// A gamepad pressed a button, and the page has none to press.
    Nothing,
}

/// Shows what [`das_client::Page`] says, over the picture, and hears what the player clicks. It is called on the main thread,
/// so nothing here may wait.
pub trait UiLayer {
    /// Names with their new values, in the order in which they changed: what the game gave to `Page::set`, and these from us:
    ///
    /// | Name | Value |
    /// |---|---|
    /// | `words` | The other languages of the game, for `das_client::Words::read`. Once, at the start |
    /// | `language` | The one that the player chose, such as `de`. Empty for that of the system |
    /// | `kept-NAME` | What the player chose for an input with `data-keep="NAME"`. At the start |
    /// | `loading` | `done` when the picture is worth looking at |
    /// | `problem` | Something went wrong, in words for the player. Empty when it is over |
    /// | `hands` | `keys` or `pad`: what the player holds |
    /// | `numbers-wanted`, `numbers` | Whether F3 is on, and how it goes, in words |
    ///
    /// Called at most once for each picture, and only if something changed.
    fn apply(&mut self, changes: &[(String, String)]);

    /// Whether the mouse belongs to the page: in a menu, and while nobody plays. If not, all clicks and keys go through this to
    /// the game. Saying the same again gives the keys back to whoever should have them, as after another window was in front.
    fn set_interactive(&mut self, on: bool);

    /// Adds what the player asked for since the last time: the text of each `data-do` that they clicked, and
    /// `keep NAME=VALUE` for each input with `data-keep` that they changed.
    fn drain_commands(&mut self, commands: &mut Vec<String>);

    /// Adds what the player pressed and pointed at since the last time, while the page had the keys and the mouse.
    fn drain_touches(&mut self, _touches: &mut Vec<Touch>) {}

    /// Called for every picture, and also while there are none yet.
    fn keep_up(&mut self) {}

    /// Adds what went wrong in here since the last time.
    fn drain_problems(&mut self, _problems: &mut Vec<String>) {}

    /// The player moves or presses something that this cannot hear, because the game has the mouse.
    fn stir(&mut self) {}

    /// A button of a gamepad was pressed in a menu. Returns whether the page does something with it. If not, `PadA` plays.
    fn press(&mut self, _key: &str) -> bool {
        false
    }

    /// Whether the window is still in front although it has lost the keys, because they went to the page.
    fn has_keys(&self) -> bool {
        false
    }

    /// The inside of the window, in real pixels, and how many of them are one point of the page.
    fn resize(&mut self, width: u32, height: u32, scale: f64);
}

/// Shows nothing and hears nothing.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoopUi;

impl UiLayer for NoopUi {
    fn apply(&mut self, _changes: &[(String, String)]) {}
    fn set_interactive(&mut self, _on: bool) {}
    fn drain_commands(&mut self, _commands: &mut Vec<String>) {}
    fn resize(&mut self, _width: u32, _height: u32, _scale: f64) {}
}
