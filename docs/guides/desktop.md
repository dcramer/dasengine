# A window of its own

A game can also run without a browser: one program with the window, the graphics card and the server inside. It is for one player, and needs no network.

```
cargo das desktop telescope                    build it and play
cargo das desktop telescope -- --keep          go on with the same world the next time
cargo das desktop telescope -- --shot a.png --frames 120   no window: play 120 ticks, write a picture, and say how long each took
cargo das desktop telescope -- --help          all words
```

**So far there are no menus and no sound.** What the page says and plays goes to `das_desktop::UiLayer` and `das_desktop::AudioOut`, and so far nothing stands behind them. Telescope's title screen is not seen, but Enter starts the game.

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
    das_desktop::run::<telescope_client::TelescopeView, telescope_server::TelescopeRules>("telescope")
}
```

3. If the game has a title screen, it asks `Page::is_interactive` in `View::start`, and not whether it was built for a browser.

## Where things are
| What | Linux | Mac | Windows |
|---|---|---|---|
| Worlds, with `--keep` | `~/.local/share/GAME` | `~/Library/Application Support/GAME` | `%APPDATA%\GAME` |
| Who the player is, their keys and choices | `~/.config/GAME` | the same | the same |
| Finished shaders, which may be deleted | `~/.cache/GAME` | `~/Library/Caches/GAME` | `%LOCALAPPDATA%\GAME\cache` |

Models and recordings come from the first of these that is there: the folder after `--assets`, `Contents/Resources/assets` in a Mac's bundle, `assets` beside the program, and `games/GAME/client/assets` of the project.

## Keys that belong to the window
- **Escape** gives the mouse back, and a click takes it again. While a menu is open, the game gets both.
- **F11** fills the screen. **F3** writes pictures a second and more to the terminal, once a second.

## What it needs to build
On Linux gamepads need the headers of libudev, as in the package `libudev-dev`. Without them, build with `default-features = false` for `das_desktop`.

## What was tried
- **Windows 11, RTX 5090:** only pictures without a window. Telescope at 1920 by 1080 took 4.6 ms for most of 120 pictures, with the card's work. The first start took 49 s, because the card's driver had to make all shaders, and the second 9.6 s (2026-12-29, one reading each, and others were compiling during the first).
- **Linux, drawn by the processor:** the window too, on a virtual screen: starting, turning, walking, another size, and Ctrl+C.
- **Mac:** it was only compiled. It has never run there.
- **Never tried:** a window on Windows, a real gamepad, and a screen with a scale other than 100 %.
