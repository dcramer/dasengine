//! What lies over the picture, for whatever shows it.

/// Shows what [`das_client::Page`] says, over the picture, and hears what the player clicks. It is called on the main thread,
/// after every picture, so nothing here may wait.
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
    fn apply(&mut self, changes: &[(String, String)]);

    /// Whether the mouse belongs to the page: in a menu, and while nobody plays. If not, all clicks and keys go through this to
    /// the game.
    fn set_interactive(&mut self, on: bool);

    /// Adds what the player asked for since the last time: the text of each `data-do` that they clicked, and
    /// `keep NAME=VALUE` for each input with `data-keep` that they changed.
    fn drain_commands(&mut self, commands: &mut Vec<String>);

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
