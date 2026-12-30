# A window of its own

A game can also run without a browser: one program with the window, the graphics card and the server inside. It is for one player, and needs no network.

```
cargo das desktop telescope                    build it and play
cargo das desktop telescope -- --keep          go on with the same world the next time
cargo das desktop telescope -- --shot a.png --frames 120   no window: play 120 ticks, write a picture, and say how long each took
cargo das desktop telescope -- --help          all words
```

**So far there is no sound, and on Linux no page.** What the page plays goes to `das_desktop::AudioOut`, and nothing stands behind it yet. On Linux Telescope's title screen is not seen, but Enter starts the game.

## Give a game a window
Three things, all as in `games/telescope`:

1. The server crate has a feature for everything that needs a network, so that the window can do without it:

```toml games/telescope/server/Cargo.toml
[features]
default = ["serve"]
# Worlds on disk, for the game in a window of its own.
keep = ["das_server/keep"]
# The server on a network, and the program for it.
serve = ["keep", "das_server/serve"]
```

2. A new crate `app` beside `client` and `server`. Copy its `Cargo.toml`, and write this:

```rust games/telescope/app/src/main.rs
fn main() -> std::process::ExitCode {
    das_desktop::run::<telescope_client::TelescopeView, telescope_server::TelescopeRules>(&das_desktop::Config {
        name: "telescope",
        page: include_str!("../../client/page/page.html"),
    })
}
```

3. If the game has a title screen, it asks `Page::is_interactive` in `View::start`, and not whether it was built for a browser.

## The page over the picture
The same `page.html` as in a browser, with every `data-` attribute. The system's own web view shows it: WebView2 on Windows, WKWebView on a Mac. The page is clear wherever nothing is painted, and there the picture is seen.

- **While somebody plays,** all clicks and keys go through the page to the game. In a menu, on the title screen, and after Escape the page gets them, and tells the game which keys were pressed.
- **What you save in `page.html` comes into the window at once** with `cargo das desktop`. Another program does it with `--page FILE.html`.
- **`--query debug=1`** is what a browser has after the `?` of its address.
- **What differs from a browser:** `backdrop-filter` blurs only other parts of the page, and not the picture, because the page does not know the picture. There is nobody to invite, so buttons with `data-do="invite"` are hidden. Nobody is asked for their age. `localStorage` may be emptied with the cache, and what `data-keep` keeps is not in it. There is no `<canvas>`: a script or a style that looks for one finds nothing, and `.das-picture` stands in its place.
- **Without a page:** `--shot` and `--frames` never have one. Without the feature `ui` of `das_desktop` no window has one, and `wry` is not built. If the web view cannot be started, the game says why and goes on without it.
- **To look into the page on Windows,** set `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS=--remote-debugging-port=9333`, start the game, and open `chrome://inspect` in Chrome on the same computer. With `--behind` the window stays behind all others and leaves the mouse alone.

**Why not on Linux:** there a window within a window is never clear, and Wayland has none at all. It needs a page that is drawn into a picture of its own, which the renderer then lays over the scene.

## Where things are
| What | Linux | Mac | Windows |
|---|---|---|---|
| Worlds, with `--keep` | `~/.local/share/GAME` | `~/Library/Application Support/GAME` | `%APPDATA%\GAME` |
| Who the player is, their keys and choices | `~/.config/GAME` | the same | the same |
| Finished shaders, and what the web view keeps, which may be deleted | `~/.cache/GAME` | `~/Library/Caches/GAME` | `%LOCALAPPDATA%\GAME\cache` |

Models and recordings come from the first of these that is there: the folder after `--assets`, `Contents/Resources/assets` in a Mac's bundle, `assets` beside the program, and `games/GAME/client/assets` of the project.

## Keys that belong to the window
- **Escape** gives the mouse back, and a click takes it again. While a menu is open, the game gets both.
- **F11** fills the screen. **F3** shows pictures a second and more on the page, and writes them to the terminal, once a second.

## What it needs to build
On Linux gamepads need the headers of libudev, as in the package `libudev-dev`. Without them, build with `default-features = false` for `das_desktop`. The page needs nothing to build, on any system. To run, it needs the WebView2 runtime on Windows, which Windows 11 has, and macOS 12.

## What was tried
- **Windows 11, RTX 5090:** only pictures without a window. Telescope at 1920 by 1080 took 4.6 ms for most of 120 pictures, with the card's work. The first start took 49 s, because the card's driver had to make all shaders, and the second 9.6 s (2026-12-29, one reading each, and others were compiling during the first).
- **Linux, drawn by the processor:** the window too, on a virtual screen: starting, turning, walking, another size, and Ctrl+C.
- **Mac:** it was only compiled. It has never run there.
- **Never tried:** a window on Windows, a real gamepad, and a screen with a scale other than 100 %.
