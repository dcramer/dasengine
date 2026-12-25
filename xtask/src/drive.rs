//! Plays in a Chrome that runs on this Linux: presses keys, moves the mouse and takes pictures of the whole page. For Chrome
//! on Windows drive.ps1 does the same, step by step, because only a program of Windows reaches it.

use base64::{Engine, prelude::BASE64_STANDARD};
use serde_json::{Value, json};
use std::{
    fs,
    io::{BufReader, Read, Write},
    net::TcpStream,
    path::Path,
    thread,
    time::{Duration, Instant},
};

const EARS: &str = include_str!("ears.js");
const CAMERA: &str = include_str!("camera.js");

/// drive.ps1 with the scripts that both drivers put into the page.
pub fn for_windows() -> String {
    include_str!("drive.ps1")
        .replace("/*EARS*/", EARS.trim_end_matches('\n'))
        .replace("/*CAMERA*/", CAMERA.trim_end_matches('\n'))
}

/// Games ask for the mouse as it is, and then the browser listens to the real one of whoever sits at this computer. Here only
/// the steps move it.
const PLAIN: &str = "if (!window.dasPlain) { window.dasPlain = Element.prototype.requestPointerLock; \
    Element.prototype.requestPointerLock = function () { return window.dasPlain.call(this); } }";

/// Every step, as both drivers know them.
const STEPS: &str = "early, wait, click, press, down, up, look, point, wheel, do, fill, pad, touch, drag, lift, go, reload, \
    tell, away, busy, film, watch, watched, listen, heard, size, bare, script, record, roll, cut, title, recorded, shot";

/// Longer than any answer of a page takes, also one that saves a film.
const PATIENCE: Duration = Duration::from_secs(60);

type Done<T = ()> = Result<T, String>;

/// A line to the browser's own tools: a WebSocket, of which this needs only a little.
struct Line<S> {
    stream: S,
}

impl Line<BufReader<TcpStream>> {
    fn open(port: u16, path: &str) -> Done<Self> {
        let lost = |error: std::io::Error| format!("the browser does not answer: {error}");
        let mut stream = TcpStream::connect(("127.0.0.1", port)).map_err(lost)?;
        stream.set_read_timeout(Some(PATIENCE)).map_err(lost)?;
        // The key only has to be there. Nobody but this computer is on the line.
        let ask = format!(
            "GET {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nUpgrade: websocket\r\nConnection: Upgrade\r\n\
             Sec-WebSocket-Version: 13\r\nSec-WebSocket-Key: ZGFzZW5naW5lLWRyaXZlcg==\r\n\r\n"
        );
        stream.write_all(ask.as_bytes()).map_err(lost)?;
        let mut stream = BufReader::new(stream);
        let mut head = Vec::new();
        let mut byte = [0];
        while !head.ends_with(b"\r\n\r\n") {
            stream.read_exact(&mut byte).map_err(lost)?;
            head.push(byte[0]);
        }
        let head = String::from_utf8_lossy(&head);
        if !head.starts_with("HTTP/1.1 101") {
            return Err(format!("the browser lets nobody play: {}", head.lines().next().unwrap_or_default()));
        }
        Ok(Self { stream })
    }

    fn send(&mut self, kind: u8, words: &[u8]) -> Done {
        let bytes = frame(kind, words);
        self.stream.get_mut().write_all(&bytes).map_err(|error| format!("the browser went away: {error}"))
    }

    /// The next message, whole.
    fn next(&mut self) -> Done<String> {
        loop {
            let (kind, words) = self.read().map_err(|error| format!("the browser went silent: {error}"))?;
            match kind {
                8 => return Err("the browser closed the page".to_owned()),
                9 => self.send(10, &words)?,
                10 => {}
                _ => return String::from_utf8(words).map_err(|error| error.to_string()),
            }
        }
    }
}

impl<S: Read> Line<S> {
    /// What kind of message it is, and all of it, also if it came in pieces.
    fn read(&mut self) -> std::io::Result<(u8, Vec<u8>)> {
        let (mut kind, mut words) = (0, Vec::new());
        loop {
            let mut head = [0; 2];
            self.stream.read_exact(&mut head)?;
            let long = match head[1] & 127 {
                126 => {
                    let mut long = [0; 2];
                    self.stream.read_exact(&mut long)?;
                    u64::from(u16::from_be_bytes(long))
                }
                127 => {
                    let mut long = [0; 8];
                    self.stream.read_exact(&mut long)?;
                    u64::from_be_bytes(long)
                }
                short => u64::from(short),
            };
            self.stream.by_ref().take(long).read_to_end(&mut words)?;
            // A piece that goes on with something has no kind of its own.
            kind = if head[0] & 15 == 0 { kind } else { head[0] & 15 };
            if head[0] & 128 != 0 {
                return Ok((kind, words));
            }
        }
    }
}

/// A message as a browser wants it from outside: marked as the last piece, and masked, here with nothing but zeros.
fn frame(kind: u8, words: &[u8]) -> Vec<u8> {
    let mut bytes = vec![128 | kind];
    match words.len() {
        short @ 0..126 => bytes.push(128 | short as u8),
        long @ 126..65536 => {
            bytes.push(128 | 126);
            bytes.extend((long as u16).to_be_bytes());
        }
        long => {
            bytes.push(128 | 127);
            bytes.extend((long as u64).to_be_bytes());
        }
    }
    bytes.extend([0; 4]);
    bytes.extend(words);
    bytes
}

/// The key and the number by which a browser knows a key, from its place on the keyboard.
fn key(code: &str) -> Option<String> {
    let one = |rest: &str, fits: fn(&char) -> bool| rest.len() == 1 && rest.chars().all(|c| fits(&c));
    let fits = code.strip_prefix("Key").is_some_and(|rest| one(rest, char::is_ascii_uppercase))
        || code.strip_prefix("Digit").is_some_and(|rest| one(rest, char::is_ascii_digit))
        || code
            .strip_prefix('F')
            .is_some_and(|rest| !rest.is_empty() && rest.chars().all(|c| c.is_ascii_digit()))
        || ["Shift", "Control", "Alt", "Bracket"]
            .iter()
            .any(|what| code.strip_prefix(what).is_some_and(|side| ["Left", "Right"].contains(&side)))
        || ["ArrowUp", "ArrowDown", "ArrowLeft", "ArrowRight", "Minus", "Equal"].contains(&code)
        || ["Space", "Enter", "Escape", "Tab", "Backspace"].contains(&code);
    fits.then(|| code.trim_start_matches("Key").trim_start_matches("Digit").to_lowercase())
}

/// A button of the mouse: its name, and its bit among those that are held.
fn button(code: &str) -> Option<(&'static str, u32)> {
    match code {
        "Mouse0" => Some(("left", 1)),
        "Mouse1" => Some(("middle", 4)),
        "Mouse2" => Some(("right", 2)),
        _ => None,
    }
}

struct Player<'a> {
    line: Line<BufReader<TcpStream>>,
    folder: &'a Path,
    /// Where the game's server listens, such as `http://localhost:7000`.
    server: String,
    number: u64,
    at: [f64; 2],
    held: u32,
    /// The threads of the page, once somebody asked for them.
    threads: Vec<String>,
    profiles: usize,
    /// What it did, line by line, as drive.ps1 tells it.
    said: String,
}

impl Player<'_> {
    fn ask_as(&mut self, method: &str, what: Value, thread: Option<&str>) -> Done<Value> {
        self.number += 1;
        let mut ask = json!({ "id": self.number, "method": method, "params": what });
        if let Some(thread) = thread {
            ask["sessionId"] = thread.into();
        }
        self.line.send(1, ask.to_string().as_bytes())?;
        loop {
            let text = self.line.next()?;
            let mut answer: Value =
                serde_json::from_str(&text).map_err(|error| format!("{method}: {error}"))?;
            if answer["id"] == self.number {
                return match answer.get("error") {
                    Some(error) => Err(format!("{method}: {error}")),
                    None => Ok(answer["result"].take()),
                };
            }
            if answer["method"] == "Target.attachedToTarget"
                && let Some(thread) = answer["params"]["sessionId"].as_str()
            {
                self.threads.push(thread.to_owned());
            }
        }
    }

    fn ask(&mut self, method: &str, what: Value) -> Done<Value> {
        self.ask_as(method, what, None)
    }

    /// Runs JavaScript in the page as if somebody had clicked, and waits for what comes of it.
    fn run(&mut self, code: &str) -> Done<Value> {
        let what =
            json!({ "expression": code, "awaitPromise": true, "userGesture": true, "returnByValue": true });
        let mut answer = self.ask("Runtime.evaluate", what)?;
        if let Some(problem) = answer.get("exceptionDetails") {
            let words = problem["exception"]["description"].as_str().or(problem["text"].as_str());
            return Err(words.unwrap_or("the page refused, and did not say why").to_owned());
        }
        Ok(answer["result"]["value"].take())
    }

    fn say(&mut self, words: &str) {
        self.said.push_str(words);
        self.said.push('\n');
    }

    fn save(&self, file: &str, base64: &Value) -> Done {
        let bytes = BASE64_STANDARD.decode(base64.as_str().unwrap_or_default()).map_err(|e| e.to_string())?;
        fs::write(self.folder.join(file), bytes).map_err(|error| format!("{file}: {error}"))
    }

    fn mouse(&mut self, kind: &str, button: &str) -> Done {
        let [x, y] = self.at;
        let what =
            json!({ "type": kind, "x": x, "y": y, "button": button, "buttons": self.held, "clickCount": 1 });
        self.ask("Input.dispatchMouseEvent", what).map(drop)
    }

    /// A key or a mouse button that goes down or up.
    fn press(&mut self, is_down: bool, code: &str) -> Done {
        if let Some((button, bit)) = button(code) {
            self.held = if is_down { self.held | bit } else { self.held & !bit };
            return self.mouse(if is_down { "mousePressed" } else { "mouseReleased" }, button);
        }
        let key = key(code).ok_or_else(|| {
            format!("'{code}' is no key. Keys are called KeyW, Digit1, Space, ShiftLeft, Mouse0 and so on")
        })?;
        let what = json!({ "type": if is_down { "keyDown" } else { "keyUp" }, "code": code, "key": key });
        self.ask("Input.dispatchKeyEvent", what).map(drop)
    }

    fn touch(&mut self, kind: &str, at: Option<[f64; 2]>) -> Done {
        let points: Vec<Value> = at.iter().map(|[x, y]| json!({ "x": x, "y": y })).collect();
        self.ask("Input.dispatchTouchEvent", json!({ "type": kind, "touchPoints": points })).map(drop)
    }

    fn may_download(&mut self) -> Done {
        let what = json!({ "behavior": "allow", "downloadPath": self.folder });
        self.ask("Page.setDownloadBehavior", what).map(drop)
    }

    fn film(&mut self, name: &str, count: usize, gap: f64) -> Done {
        if gap > 10.0 {
            return Err(format!(
                "film: {gap} seconds between two pictures is long. The last number is in seconds, as in: film run 8 0.08"
            ));
        }
        let numbers = |how: &str| {
            format!("document.querySelector('.das-numbers')?.style.setProperty('visibility', '{how}')")
        };
        self.run(&numbers("hidden"))?;
        let size = self.run("[innerWidth, innerHeight]")?;
        // Smaller, and not as well kept: it has to be quick.
        let clip = json!({ "x": 0, "y": 0, "width": size[0], "height": size[1], "scale": 0.4 });
        let (clock, mut kept) = (Instant::now(), Vec::new());
        for i in 0..count {
            thread::sleep(Duration::from_secs_f64(i as f64 * gap).saturating_sub(clock.elapsed()));
            let at = clock.elapsed().as_millis().to_string();
            let what = json!({ "format": "png", "clip": clip, "optimizeForSpeed": true });
            kept.push((at, self.ask("Page.captureScreenshot", what)?));
        }
        self.run(&numbers("visible"))?;
        for (i, (_, picture)) in kept.iter().enumerate() {
            self.save(&format!("{name}.{i}.png"), &picture["data"])?;
        }
        let times: Vec<String> = kept.into_iter().map(|(at, _)| at).collect();
        self.say(&format!("film {name} {count} {}", times.join(",")));
        Ok(())
    }

    fn step(&mut self, step: &str) -> Done {
        let words: Vec<&str> = step.split_whitespace().collect();
        let Some((what, rest)) = words.split_first() else { return Ok(()) };
        let word = |i: usize| rest.get(i).copied().unwrap_or_default();
        let number = |i: usize| -> Done<f64> {
            word(i).parse().map_err(|_| format!("{what}: '{}' is no number, in: {step}", word(i)))
        };
        let name = || if word(0).is_empty() { Err(format!("{what} needs a name")) } else { Ok(word(0)) };
        match *what {
            // Begins before the first picture, for what a page asks before it lets anybody in.
            "early" => {}
            "wait" => nap(number(0)?),
            "click" => {
                self.press(true, "Mouse0")?;
                self.press(false, "Mouse0")?;
            }
            "press" => {
                for code in rest {
                    self.press(true, code)?;
                    nap(0.04);
                    self.press(false, code)?;
                }
            }
            "down" => rest.iter().try_for_each(|code| self.press(true, code))?,
            "up" => rest.iter().try_for_each(|code| self.press(false, code))?,
            "look" => {
                // In small steps, as a hand would.
                let by = [number(0)? / 12.0, number(1)? / 12.0];
                for _ in 0..12 {
                    self.at = [self.at[0] + by[0], self.at[1] + by[1]];
                    self.mouse("mouseMoved", "none")?;
                    nap(0.008);
                }
            }
            "point" => {
                self.at = [number(0)?, number(1)?];
                self.mouse("mouseMoved", "none")?;
            }
            // Notches of the wheel, where the mouse is. Less than 0 is away from the hand.
            "wheel" => {
                let notches = number(0)?;
                for _ in 0..notches.abs() as u32 {
                    let ([x, y], far) = (self.at, 100.0 * notches.signum());
                    let what = json!({ "type": "mouseWheel", "x": x, "y": y, "deltaX": 0, "deltaY": far });
                    self.ask("Input.dispatchMouseEvent", what)?;
                    nap(0.06);
                }
            }
            // A page may have no such button, as for what only pictures need. Then one is made for this moment.
            "do" => {
                let what = json!(rest.join(" "));
                self.run(&format!(
                    "(() => {{ const at = [...document.querySelectorAll('[data-do]')].find((it) => it.dataset.do === {what}); \
                     if (at) return at.click(); const own = document.createElement('button'); own.dataset.do = {what}; \
                     own.style.display = 'none'; document.body.append(own); own.click(); own.remove() }})()"
                ))?;
            }
            "fill" => {
                let (name, value) =
                    word(0).split_once('=').ok_or("fill needs a name and a value: fill year=1990")?;
                let (name, value) = (json!(name), json!(value));
                self.run(&format!(
                    "(() => {{ const it = [...document.querySelectorAll('input')].find((it) => it.name === {name} || it.dataset.keep === {name}); \
                     if (!it) throw new Error('the page has no input called ' + {name}); \
                     it.type === 'checkbox' ? it.checked = {value} === '1' : it.value = {value}; \
                     it.dispatchEvent(new Event('input', {{ bubbles: true }})) }})()"
                ))?;
            }
            // A pretend gamepad: everything that is pressed now, such as: pad StickUp LookRight=0.5 PadA
            "pad" => {
                let code = include_str!("pad.js").replace("WHAT", &json!(rest.join(" ")).to_string());
                self.run(&code)?;
            }
            // One finger. Two numbers: where it is.
            "touch" => self.touch("touchStart", Some([number(0)?, number(1)?]))?,
            "drag" => self.touch("touchMove", Some([number(0)?, number(1)?]))?,
            "lift" => self.touch("touchEnd", None)?,
            // Another page of the same server, such as: go /map
            "go" => {
                let to = format!("{}{}", self.server, word(0));
                self.ask("Page.navigate", json!({ "url": to }))?;
                nap(1.0);
            }
            "reload" => {
                self.ask("Page.reload", json!({}))?;
                nap(1.0);
            }
            // A command for the running game, as in: cargo das edit ... The word me stands for this player.
            "tell" => {
                let me = self.run("document.documentElement.dataset.me ?? ''")?;
                let me = me.as_str().unwrap_or_default();
                let words: Vec<&str> =
                    rest.iter().map(|word| if *word == "me" { me } else { word }).collect();
                let port = self.server.rsplit(':').next().and_then(|port| port.parse().ok());
                let told = crate::play::ask(port.ok_or("tell: the page has no port")?, &words.join(" "))?;
                self.say(&format!("told {}", told.replace('\n', "\ntold ")));
            }
            // Another tab is in front for so many seconds.
            "away" => {
                let long = number(0)?;
                let other =
                    self.ask("Target.createTarget", json!({ "url": "about:blank" }))?["targetId"].take();
                nap(long);
                if self.run("document.hidden")? != true {
                    return Err("away: the page was still in front. This browser cannot hide it".to_owned());
                }
                self.ask("Target.closeTarget", json!({ "targetId": other }))?;
                self.ask("Page.bringToFront", json!({}))?;
            }
            // Watches for so many seconds what the page is busy with.
            "busy" => {
                let long = number(0)?;
                if self.threads.is_empty() {
                    let what =
                        json!({ "autoAttach": true, "waitForDebuggerOnStart": false, "flatten": true });
                    self.ask("Target.setAutoAttach", what)?;
                }
                let threads = self.threads.clone();
                for thread in &threads {
                    self.ask_as("Profiler.enable", json!({}), Some(thread))?;
                    self.ask_as("Profiler.start", json!({}), Some(thread))?;
                }
                nap(long);
                for thread in &threads {
                    let profile = json!({ "result": self.ask_as("Profiler.stop", json!({}), Some(thread))? });
                    let file = format!("busy{}.json", self.profiles);
                    fs::write(self.folder.join(&file), profile.to_string())
                        .map_err(|error| error.to_string())?;
                    self.say(&format!("busy {file}"));
                    self.profiles += 1;
                }
            }
            // So many pictures in a row, each so many seconds after the one before: film NAME 8 0.08
            "film" => self.film(name()?, number(1)? as usize, number(2)?)?,
            // Follows the eye of the player from picture to picture, until: watched NAME
            "watch" => self.run("window.dasTrace = []; 0").map(drop)?,
            "watched" => {
                // The page hears of the last ones once a second.
                nap(1.1);
                let trace = self.run(
                    "(() => { const all = window.dasTrace ?? []; window.dasTrace = null; \
                     return all.flatMap((part) => [...part]).join(' ') })()",
                )?;
                let file = self.folder.join(format!("{}.trace", name()?));
                fs::write(file, trace.as_str().unwrap_or_default()).map_err(|error| error.to_string())?;
                self.say(&format!("watched {}", name()?));
            }
            // From now on, until: heard NAME
            "listen" => self.run("window.dasEar.parts = []; window.dasEar.on = true").map(drop)?,
            "heard" => {
                let answer = self.run(
                    "window.dasEar.on = false; window.dasEar.parts.length ? window.dasEar.file() : 'none ' + (window.dasEar.why ?? '')",
                )?;
                let answer = answer.as_str().unwrap_or_default();
                let wav = answer.strip_prefix("wav:").ok_or_else(|| {
                    format!(
                        "heard: nothing was written down. Write listen before it, and click before that: a page has no \
                         sound until then. {answer}"
                    )
                })?;
                self.save(&format!("{}.wav", name()?), &wav.into())?;
                self.say(&format!("heard {}", name()?));
            }
            // Only the picture, without anything that the page lays over it: bare, and shown again: bare off
            "bare" => {
                self.run(&format!(
                    "(() => {{ document.getElementById('das-bare')?.remove(); if ({} === 'off') return; \
                     const it = document.createElement('style'); it.id = 'das-bare'; \
                     it.textContent = '* {{ visibility: hidden !important }} canvas {{ visibility: visible !important }}'; \
                     document.head.append(it); }})()",
                    json!(word(0))
                ))?;
            }
            // Runs a file of JavaScript in the page, which may play by itself: script path/to/player.js
            "script" => {
                let file = Path::new(word(0)).file_name().ok_or("script needs the path of a file")?;
                let code = fs::read_to_string(self.folder.join(file)).map_err(|error| error.to_string())?;
                let what = json!({ "expression": code, "userGesture": true });
                let answer = self.ask("Runtime.evaluate", what)?;
                if let Some(problem) = answer.get("exceptionDetails") {
                    return Err(format!("script: {} failed. {problem}", word(0)));
                }
            }
            // The window gets another size, as when a player pulls at its edge: size 1200 800
            "size" => {
                let window = self.ask("Browser.getWindowForTarget", json!({}))?["windowId"].take();
                let bounds = json!({ "width": number(0)? as u32, "height": number(1)? as u32 });
                self.ask("Browser.setWindowBounds", json!({ "windowId": window, "bounds": bounds }))?;
            }
            // From now on, until: recorded NAME. Picture and sound in one file. With cuts: roll starts or goes on, and cut
            // leaves out what happens until the next roll.
            "record" | "roll" => {
                self.may_download()?;
                let start = if *what == "record" { "start" } else { "roll" };
                let answer = self.run(&format!("window.dasCamera.{start}()"))?;
                if !answer.as_str().is_some_and(|answer| answer.starts_with("recording")) {
                    return Err(format!("{what}: the browser gives no recording. {answer}"));
                }
            }
            "cut" => {
                if self.run("window.dasCamera.cut()")? != "paused" {
                    return Err("cut: nothing is being recorded. Write roll before it".to_owned());
                }
            }
            // Words over the picture for some seconds: title 3 A station in the rings of Saturn
            "title" => {
                let said = json!(rest.get(1..).unwrap_or_default().join(" "));
                let long = number(0)
                    .map_err(|_| "title: write the seconds and then the words, such as: title 3 Hello")?;
                self.run(&format!(
                    "(() => {{ const it = document.createElement('div'); it.className = 'das-title'; it.textContent = {said}; \
                     it.style.cssText = 'position:fixed;left:0;right:0;bottom:13%;z-index:9999;text-align:center;color:#fff;\
                     font:300 2.6vw system-ui,sans-serif;letter-spacing:.06em;text-shadow:0 0 .6em #000;\
                     visibility:visible!important;pointer-events:none'; document.body.append(it); \
                     it.animate([{{opacity:0}},{{opacity:1,offset:.15}},{{opacity:1,offset:.85}},{{opacity:0}}], {long} * 1000)\
                     .onfinish = () => it.remove(); }})()"
                ))?;
            }
            "recorded" => {
                let answer = self.run(&format!("window.dasCamera.stop({})", json!(name()?)));
                let answer = answer.map_err(|error| {
                    format!("recorded: nothing was recorded. Write record before it. {error}")
                })?;
                let file =
                    answer.as_str().and_then(|answer| answer.strip_prefix("saved:")).unwrap_or_default();
                let (to, start) = (self.folder.join(file), Instant::now());
                while file.is_empty() || !to.exists() {
                    if file.is_empty() || start.elapsed() > Duration::from_secs(30) {
                        return Err(format!("recorded: {} did not arrive", to.display()));
                    }
                    nap(0.1);
                }
                self.say(&format!("recorded {file}"));
            }
            "shot" => {
                let picture = self.ask("Page.captureScreenshot", json!({ "format": "png" }))?;
                self.save(&format!("{}.png", name()?), &picture["data"])?;
                self.say(&format!("shot {}", name()?));
                // What the page says about its speed at that moment, if F3 shows it.
                let took = self.run(
                    "(document.querySelector('.das-numbers')?.textContent ?? '').replaceAll('\\n', ' | ')",
                )?;
                self.say(&format!("took {} {}", name()?, took.as_str().unwrap_or_default()));
            }
            _ => return Err(format!("'{what}' is no step. There is: {STEPS}")),
        }
        Ok(())
    }
}

fn nap(seconds: f64) {
    thread::sleep(Duration::from_secs_f64(seconds.max(0.0)));
}

/// Where the browser with this profile listens, once it says so.
fn port(folder: &Path) -> Done<u16> {
    let file = folder.join("DevToolsActivePort");
    let start = Instant::now();
    loop {
        let port = fs::read_to_string(&file).ok().and_then(|text| text.lines().next()?.parse().ok());
        match port {
            Some(port) => return Ok(port),
            None if start.elapsed() > Duration::from_secs(20) => {
                return Err("Chrome did not start within 20 seconds".to_owned());
            }
            None => nap(0.1),
        }
    }
}

/// The page of the game: the path to its tools.
fn page(port: u16, server: &str) -> Done<String> {
    let start = Instant::now();
    loop {
        let all: Value = serde_json::from_str(&crate::play::get(port, "/json/list")?).unwrap_or_default();
        let ours = |page: &&Value| {
            page["type"] == "page" && page["url"].as_str().is_some_and(|url| url.starts_with(server))
        };
        if let Some(page) = all.as_array().into_iter().flatten().find(ours) {
            let address = page["webSocketDebuggerUrl"].as_str().unwrap_or_default();
            let path = address.trim_start_matches("ws://").find('/').map(|at| &address[at + 5..]);
            return path.map(str::to_owned).ok_or("the browser lets nobody else at its page".to_owned());
        }
        if start.elapsed() > Duration::from_secs(20) {
            return Err(format!("Chrome never opened {server}"));
        }
        nap(0.1);
    }
}

/// Does all steps. Returns what it did, also if it got stuck on the way, and then why.
pub fn play(folder: &Path, server: &str, steps: &str) -> (String, Done) {
    let open = || -> Done<Player> {
        let port = port(folder)?;
        Ok(Player {
            line: Line::open(port, &page(port, server)?)?,
            folder,
            server: server.to_owned(),
            number: 0,
            at: [800.0, 450.0],
            held: 0,
            threads: Vec::new(),
            profiles: 0,
            said: String::new(),
        })
    };
    let mut player = match open() {
        Ok(player) => player,
        Err(problem) => return (String::new(), Err(problem)),
    };
    let prepared = [PLAIN, EARS, CAMERA]
        .iter()
        .try_for_each(|code| player.ask("Runtime.evaluate", json!({ "expression": code })).map(drop));
    let done = prepared.and_then(|()| steps.split(';').try_for_each(|step| player.step(step.trim())));
    (player.said, done)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_drivers_know_the_same_steps() {
        let windows = for_windows();
        assert!(!windows.contains("/*EARS*/") && !windows.contains("/*CAMERA*/"));
        for step in STEPS.split(", ") {
            assert!(windows.contains(&format!("\n        '{step}' {{")), "drive.ps1 has no step {step}");
        }
        let theirs = windows.lines().filter_map(|line| line.strip_prefix("        '")?.split_once("' {"));
        for (step, _) in theirs.filter(|(step, _)| !step.is_empty()) {
            assert!(STEPS.split(", ").any(|ours| ours == step), "drive.rs has no step {step}");
        }
    }

    #[test]
    fn messages_of_every_length_arrive_whole() {
        for long in [0, 1, 125, 126, 65535, 65536, 200_000] {
            let words = vec![b'x'; long];
            // What a browser sends is the same without the mask.
            let mut bytes = frame(1, &words);
            let mask = bytes.len() - long - 4;
            bytes.drain(mask..mask + 4);
            bytes[1] &= 127;
            assert_eq!(Line { stream: &bytes[..] }.read().unwrap(), (1, words), "{long} bytes");
        }
        // In two pieces.
        let bytes = [1, 2, b'a', b'b', 128, 1, b'c'];
        assert_eq!(Line { stream: &bytes[..] }.read().unwrap(), (1, b"abc".to_vec()));
    }

    #[test]
    fn keys_have_their_places() {
        assert_eq!(key("KeyW").as_deref(), Some("w"));
        assert_eq!(key("Digit3").as_deref(), Some("3"));
        assert_eq!(key("ShiftLeft").as_deref(), Some("shiftleft"));
        assert_eq!(key("F3").as_deref(), Some("f3"));
        for wrong in ["w", "Keyw", "KeyWW", "Digit", "F", "Fx", "Shift", "Mouse0"] {
            assert_eq!(key(wrong), None, "{wrong}");
        }
    }
}
