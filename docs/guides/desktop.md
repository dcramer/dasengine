# A window of its own

A game can also run without a browser: one program with the window, the graphics card and the server inside. It is for one player, and needs no network.

```
cargo das desktop telescope                    build it and play
cargo das desktop telescope -- --keep          go on with the same world the next time
cargo das desktop telescope -- --shot a.png --frames 120   no window: play 120 ticks, write a picture, and say how long each took
cargo das desktop telescope -- --help          all words
cargo das package telescope                    one file to give to other people
```

**On Linux there is no page yet.** Telescope's title screen is not seen, but Enter starts the game.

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

2. A new crate `app` beside `client` and `server`. Copy its `Cargo.toml`, change what it [says to people](#give-it-to-other-people), and write this:

```rust games/telescope/app/src/main.rs
// Whoever clicks it on Windows gets no black window behind the game.
#![cfg_attr(all(not(debug_assertions), target_os = "windows"), windows_subsystem = "windows")]

fn main() -> std::process::ExitCode {
    das_desktop::run::<telescope_client::TelescopeView, telescope_server::TelescopeRules>(
        &das_desktop::Config {
            name: "telescope",
            page: include_str!("../../client/page/page.html"),
            icon: Some(include_bytes!("../icon.png")),
        },
    )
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

## Sound
A game does nothing for it: what the page plays goes to the loudspeaker that the computer uses. It is mixed as Chrome does it, with the same echoes, walls, directions and limits, so that a game sounds the same in both. Telescope's sounds were mixed in both in four ways: over the whole of each, the low and the high part were at most 1 dB apart in each ear.

- **Without a loudspeaker** the game says so once, goes on in silence, and looks again every 5 seconds. If the one it plays on is gone, it takes the next that the system names. So far nobody tried that with a real one.
- **`--silent`** plays none, for tools and at night. `--shot` and `--frames` never play any.
- **F3** also says how many sounds began, how loud it was, and how many had no room.
- **While the window is hidden or minimised** the sound stands still, and goes on from there.
- **For tests** there is `das_desktop::OfflineAudio`. It mixes the same without a loudspeaker, and gives you the samples.
- **What differs from a browser:** near sounds go round a head that is worked out and not recorded. It is 1.6 dB off in the middle and 7 dB at most, mainly at 8,000 Hz, where Chrome's own has a deep notch. Sounds that begin while the window is hidden are left out, and not all played when it is back.
- **To play it some other way,** write a `das_desktop::AudioOut`.

## Give it to other people
`cargo das package telescope` builds the game and packs it with all it needs into `releases/telescope-desktop`. Nobody who gets it needs Rust, this project or a network.

| For | Made on | What comes out | Telescope |
|---|---|---|---|
| Linux | Linux | `telescope-linux-x86_64.tar.gz` with the program, `assets`, `README.txt` and `telescope.desktop` | 58.5 MB, unpacked 74.2 MB |
| Windows | Windows, or elsewhere with `--target x86_64-pc-windows-gnu` | `telescope-windows-x86_64.zip` with `telescope.exe`, `assets` and `README.txt` | 60.4 MB, unpacked 81.4 MB |
| macOS | a Mac | `Telescope Simulator.app`. With `--format dmg` also `telescope-macos-aarch64.dmg` | not made yet |

- **`--target`** names another system, **`--format`** is `app`, `dmg`, `zip` or `tar`, and **`--out`** another folder.
- **What people read** is in the `Cargo.toml` of the crate `app`. The `id` tells the game from all others. Do not change it later.

```toml games/telescope/app/Cargo.toml
[package.metadata.desktop]
title = "Telescope Simulator"
id = "io.github.dcramer.telescope"
about = "Put a telescope together in the yard at night, and look at the Moon"
```

- **Beside that `Cargo.toml`** may lie `CONTROLS.txt`, which goes into `README.txt`, and the icons `icon.icns` for a Mac and `icon.png` for Linux. Use `icon: None` in the window configuration if there is no PNG. For Windows, Telescope's `build.rs` compiles `icon.rc` and `icon.ico` into the executable with the Windows SDK or MinGW.
- **Licences** go along in the folder `licences`: those of the project and of the game's art, and `LIBRARIES.txt` with every library in the program.
- **The same project gives the same archive:** files in it have the time of the last commit.

**Models are packed in pieces,** as for a browser: a small `.pack`, and many `.later` files with the fine parts. We compared them with whole files on Linux, drawn by the processor, three runs each. Both take 43 MB on the disk. In pieces, a start with 5 pictures took 7.7 seconds and 1.1 GB of memory. With whole files it was 9 seconds or more and 2.3 GB, because then all fine parts are read at the start.

### What people have to know
- **Windows** warns of programs that few people have, until somebody signs them with a certificate, which `cargo das package` cannot do yet. They click "More info" and "Run anyway".
- **Windows 10** may lack the WebView2 runtime. Then the game says so and goes on without menus. Microsoft [gives it away](https://developer.microsoft.com/microsoft-edge/webview2/).
- **In a terminal on Windows** the game does not hold up the next line, as it is no program for terminals. `start /wait telescope.exe --help` waits for it. If it was clicked and cannot go on, a small window says why.
- **Linux** needs glibc 2.39, as in Ubuntu 24.04, because the program was built there, and also `libudev`, `libasound` and a driver for Vulkan. With PipeWire or PulseAudio, sound needs `pipewire-alsa` or `libasound2-plugins`. There are no menus yet.
- **macOS** needs version 12. An app that was not notarized is blocked after a download. People can allow it in System Settings, under Privacy & Security, with "Open Anyway".

### Sign it for macOS
Without a word, the app is signed for nobody. That is enough for the Mac that made it. For all others you need an account as a developer at Apple. Set these before `cargo das package telescope --format dmg`:

| Name | What |
|---|---|
| `APPLE_SIGN_IDENTITY` | The certificate in your keychain, such as `Developer ID Application: Your Name (TEAMID)`. `security find-identity -v -p codesigning` lists them |
| `APPLE_NOTARY_KEY` | The `.p8` file of a key for App Store Connect |
| `APPLE_NOTARY_KEY_ID`, `APPLE_NOTARY_ISSUER` | The number of that key, and who gave it out. Both are on the page where you got it |

With the first alone it is signed. With all four, Apple also looks at the dmg, and its answer is put into it, so that it opens without a network. An `.app` alone is only signed.

### All three at once, on GitHub
The workflow `.github/workflows/package.yml` packs a game on a machine of each system. Start it by hand under Actions, or push a tag such as `v0.1.0`, which also puts all three into a release. Each package is unpacked again and started without the project. On Linux it also draws a picture, which you find beside the packages.

To sign there, add these secrets: `APPLE_CERTIFICATE`, which is the certificate with its key as a `.p12` file in base64, `APPLE_CERTIFICATE_PASSWORD`, and the four names above. There `APPLE_NOTARY_KEY` is the text of the `.p8` file. Without them the Mac's app is signed for nobody.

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
On Linux gamepads need the headers of libudev, as in the package `libudev-dev`, and sound needs those of ALSA, as in `libasound2-dev`. Without them, build with `default-features = false` for `das_desktop`, and name the features that you want: `audio`, `pad` and `ui`. A desktop with PipeWire or PulseAudio also needs its plugin for ALSA to play anything, which most have. The page needs nothing to build, on any system. To run, it needs the WebView2 runtime on Windows, which Windows 11 has, and macOS 12.

## What was tried
- **Windows 11, RTX 5090, a window of 1280 by 720:** Telescope with its page, on 2026-12-29. The title screen, the hints while walking, the Field Guide and the F9 panel lie over the moving picture, and it is seen wherever they are clear. A click on Start begins the game. Then Windows gives what is clicked anywhere in the window to the game, and with the Field Guide open to the page. The filter of the F9 panel takes letters, and none of them reach the game. A window of another size, a page that was saved again, and closing it work too. With the page there were 260 to 320 pictures a second in a window behind others.
- **Not on Windows yet:** the screen was locked, so all clicks and keys came from tools. The real mouse has never turned the head there. Nobody tried a real gamepad, a scale other than 100 %, or the whole screen.
- **Windows 11, RTX 5090, only pictures without a window:** Telescope at 1920 by 1080 took 4.6 ms for most of 120 pictures, with the card's work.
- **How long a start takes on Windows varies a lot:** from 6 to 14 seconds until the title screen, and at times more than a minute. In those times Windows' own `vulkaninfo` needed more than 15 seconds too, with no game running. Until the card answers, the window is empty, and the page cannot say that it loads.
- **Linux, drawn by the processor:** the window without a page, on a virtual screen: starting, turning, walking, another size, and Ctrl+C.
- **Sound on Linux:** Telescope for 10 seconds on a PulseAudio server without a real loudspeaker, at 48,000 samples a second. What the server got was recorded, and had no gaps, although the picture was drawn on the same three processors.
- **Sound on Windows:** the only computer that was tried had no loudspeaker switched on. The game said so and went on. Nobody has heard it there yet.
- **Packages, on 2026-12-30:** the one for Linux ran in an empty folder with the project out of its reach, and the one for Windows 11 from its unpacked zip. Both found all 18 files of models and drew a right picture. On Windows the window with its page also opened and closed from there, words arrived in a terminal and in a file, and a small window named the problem after a start without a terminal. That program was built on Linux.
- **Not tried with packages:** the workflow has never run, so nothing was built with Microsoft's tools yet. No `.app` or `.dmg` was made on a Mac, signed or notarized.
- **Mac:** it was only compiled, with the page and the sound. It has never run there.
