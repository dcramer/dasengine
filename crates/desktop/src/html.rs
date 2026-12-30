//! The page that lies over the picture: the same shell as in a browser, the game's own part, and the script that talks with us.

use std::{fs, path::PathBuf, sync::Mutex, time::SystemTime};

const BRIDGE: &str = include_str!("../page/bridge.js");

/// What a browser needs and a window does not, with what takes its place.
const CANVAS: &str = "<canvas></canvas>";
const START: &str = "<script type=\"module\">";
const OWN: &str = "<!--PAGE-->";

/// The picture is behind the page, so nothing of the page may hide it. The element takes the place of a browser's canvas: a
/// click on it is a click on the picture.
const PICTURE: &str = "<div class=\"das-picture\"></div>";
const LOOKS: &str = "<style>
  html, body { background: transparent !important; }
  .das-picture { position: fixed; inset: 0; }
  :root[data-through], :root[data-through] * { pointer-events: none !important; }
</style>";

/// Puts a page together. `own` is the game's part of it.
fn whole(name: &str, own: &str) -> String {
    let shell = das_client::SHELL;
    let shell = shell.split_once(START).map_or(shell, |(before, _)| before);
    let shell = shell.replace("GAME", name).replace("BUILD", env!("CARGO_PKG_VERSION"));
    let shell = shell.replace(CANVAS, PICTURE).replace(OWN, own);
    #[cfg(not(fault = "the_page_hides_the_picture"))]
    return format!("{shell}\n{LOOKS}\n<script>\n{BRIDGE}</script>\n");
    #[cfg(fault = "the_page_hides_the_picture")]
    format!("{LOOKS}\n{shell}\n<script>\n{BRIDGE}</script>\n")
}

/// Where the page of a game comes from.
pub struct Source {
    name: String,
    own: &'static str,
    /// Read instead of `own`, again and again, so that a change is seen at once.
    file: Option<PathBuf>,
    seen: Mutex<Option<SystemTime>>,
}

impl Source {
    /// # Errors
    /// If there is no such file.
    pub fn new(name: &str, own: &'static str, file: Option<PathBuf>) -> Result<Self, String> {
        if let Some(file) = file.as_ref().filter(|file| !file.is_file()) {
            return Err(format!(
                "there is no page at {}. After --page comes a file like games/{name}/client/page/page.html",
                file.display()
            ));
        }
        Ok(Self { name: name.to_owned(), own, file, seen: Mutex::new(None) })
    }

    fn changed(&self) -> Option<SystemTime> {
        self.file.as_ref()?.metadata().ok()?.modified().ok()
    }

    /// The page as it is now.
    pub fn read(&self) -> String {
        if let Ok(mut seen) = self.seen.lock() {
            *seen = self.changed();
        }
        // While an editor saves it, a file can be gone for a moment.
        let file = self.file.as_ref().and_then(|file| fs::read_to_string(file).ok());
        whole(&self.name, file.as_deref().unwrap_or(self.own))
    }

    /// Whether somebody saved the file since it was read.
    pub fn is_stale(&self) -> bool {
        let now = self.changed();
        now.is_some() && self.seen.lock().is_ok_and(|seen| seen.is_some() && *seen != now)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_page_is_the_shell_of_the_browser_without_its_canvas() {
        let page = whole("rooms", "<p data-text=\"money\"></p>");
        for (part, times) in [
            (PICTURE, 1),
            ("<p data-text=\"money\"></p>", 1),
            (">rooms</h1>", 1),
            ("window.ipc.postMessage", 1),
            ("data-show=\"loading=\"", 1),
            ("<canvas", 0),
            ("client.js", 0),
            ("type=\"module\"", 0),
            (OWN, 0),
        ] {
            assert_eq!(page.matches(part).count(), times, "{part}");
        }
        let (own, looks) =
            (page.find("data-text=\"money\""), page.find("background: transparent !important"));
        assert!(own < looks, "a game that paints its page dark would hide the picture");
        assert_eq!(BRIDGE.matches("</script").count(), 0, "that would end it early");
    }

    #[test]
    fn a_saved_page_is_seen_at_once() {
        let file = std::env::temp_dir().join(format!("das_desktop-page-{}.html", std::process::id()));
        let missing = Source::new("rooms", "", Some(file.clone()));
        assert!(missing.is_err_and(|said| said.contains("page.html")));
        fs::write(&file, "<b>one</b>").unwrap();
        let source = Source::new("rooms", "<b>built in</b>", Some(file.clone())).unwrap();
        assert!(!source.is_stale(), "nobody has read it yet");
        assert!(source.read().contains("<b>one</b>") && !source.is_stale());
        fs::write(&file, "<b>two</b>").unwrap();
        let later = SystemTime::now() + std::time::Duration::from_secs(5);
        fs::File::options().write(true).open(&file).unwrap().set_modified(later).unwrap();
        assert!(source.is_stale());
        assert!(source.read().contains("<b>two</b>") && !source.is_stale());
        fs::remove_file(&file).unwrap();
        assert!(!source.is_stale() && source.read().contains("built in"));
    }
}
