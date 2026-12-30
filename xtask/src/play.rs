//! Builds a game for the browser, runs its server, and tests it in a real browser without a window.

use crate::slow::Slow;
use std::{
    collections::{BTreeMap, BTreeSet},
    ffi::{OsStr, OsString},
    fs,
    hash::{DefaultHasher, Hash, Hasher},
    net::{IpAddr, Ipv4Addr, UdpSocket},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::{Duration, Instant, SystemTime},
};

/// Seconds that a player may wait for the first picture, on the first visit.
const SLOW_START: f64 = 9.0;

/// How long the first picture took, from what the page reports.
fn first_picture(told: &str) -> Option<f64> {
    told.lines().find_map(|line| line.strip_prefix("first picture "))?.split(' ').next()?.parse().ok()
}

const PAGE: [&str; 3] = ["index.html", "worker.js", "helper.js"];
/// Chrome of the Windows around us, which has the graphics card there.
const WINDOWS_CHROME: &str = "/mnt/c/Program Files/Google/Chrome/Application/chrome.exe";
/// Where Chrome is on a Linux of its own.
const LINUX_CHROME: [&str; 2] = ["/opt/google/chrome/chrome", "/usr/bin/google-chrome"];
/// What lets Chrome on Linux draw with the graphics card, also without a window. WebGPU is still behind a flag there.
const LINUX_FLAGS: [&str; 4] = [
    "--enable-unsafe-webgpu",
    "--enable-features=Vulkan,WebGPU",
    "--use-angle=vulkan",
    "--ignore-gpu-blocklist",
];
const POWERSHELL: &str = "/mnt/c/Windows/System32/WindowsPowerShell/v1.0/powershell.exe";

/// Whether this Linux runs inside of Windows.
fn in_windows() -> bool {
    fs::read_to_string("/proc/version").is_ok_and(|text| text.contains("microsoft"))
}

pub fn run(command: &mut Command) -> Result<(), String> {
    let status =
        command.status().map_err(|error| format!("cannot run {:?}: {error}", command.get_program()))?;
    if status.success() { Ok(()) } else { Err(format!("{:?} failed", command.get_program())) }
}

/// The version of the tool must be exactly that of the library.
fn bindgen(root: &Path) -> Result<PathBuf, String> {
    let tool = root.join(".tools/bin/wasm-bindgen");
    let lock = fs::read_to_string(root.join("Cargo.lock")).map_err(|error| error.to_string())?;
    let version = lock
        .split("name = \"wasm-bindgen\"\nversion = \"")
        .nth(1)
        .and_then(|rest| rest.split('"').next())
        .ok_or("Cargo.lock does not mention wasm-bindgen")?;
    let found = Command::new(&tool)
        .arg("--version")
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).into_owned());
    if found.is_ok_and(|text| text.contains(version)) {
        return Ok(tool);
    }
    Err(format!(
        "wasm-bindgen {version} is missing. Get it with: cargo install wasm-bindgen-cli --version {version} --root .tools"
    ))
}

/// Says so if a game can only run in a browser.
pub fn has_window(root: &Path, game: &str) -> Result<(), String> {
    if !root.join("games").join(game).join("app/Cargo.toml").is_file() {
        let games = fs::read_dir(root.join("games")).into_iter().flatten().flatten();
        let games = games.filter(|entry| entry.path().join("app/Cargo.toml").is_file());
        let games: Vec<String> =
            games.map(|entry| entry.file_name().to_string_lossy().into_owned()).collect();
        return Err(format!(
            "no game called \"{game}\" has a window of its own. These do: {}. To give it one, copy games/telescope/app, see docs/guides/desktop.md",
            games.join(", ")
        ));
    }
    Ok(())
}

/// Builds a game that runs in a window of its own, and starts it with these words.
pub fn desktop(root: &Path, game: &str, words: &[String]) -> Result<(), String> {
    has_window(root, game)?;
    let name = format!("{game}_app");
    run(crate::builder().args(["build", "-q", "--release", "-p", &name]).current_dir(root))?;
    let mut program = Command::new(root.join("target/release").join(name + std::env::consts::EXE_SUFFIX));
    // Between cargo and the program they stand once more.
    program.args(words.iter().skip_while(|word| *word == "--"));
    // What somebody saves in the game's page comes into the window at once.
    let page = root.join("games").join(game).join("client/page/page.html");
    if page.is_file() && !words.iter().any(|word| ["--page", "--shot", "--frames"].contains(&word.as_str())) {
        program.arg("--page").arg(page);
    }
    // It takes our place, so that Ctrl+C reaches it and somebody waits until its world is kept.
    #[cfg(unix)]
    return Err(format!("cannot start it: {}", std::os::unix::process::CommandExt::exec(&mut program)));
    #[cfg(not(unix))]
    run(&mut program)
}

/// Builds both sides. Returns the server program and the folder with the page.
fn build(root: &Path, game: &str) -> Result<(PathBuf, PathBuf), String> {
    if !root.join("games").join(game).is_dir() {
        let games: Vec<String> = fs::read_dir(root.join("games"))
            .into_iter()
            .flatten()
            .flatten()
            .map(|entry| entry.file_name().to_string_lossy().into_owned())
            .collect();
        return Err(format!("there is no game called {game}. There is: {}", games.join(", ")));
    }
    let tool = bindgen(root)?;
    let cargo = |arguments: &[&str]| run(crate::builder().args(arguments).current_dir(root));
    cargo(&["build", "-q", "--release", "-p", &format!("{game}_server")])?;
    let client = format!("{game}_client");
    cargo(&["build", "-q", "--release", "-p", &client, "--target", "wasm32-unknown-unknown"])?;
    let web = root.join("target/web").join(game);
    fs::create_dir_all(&web).map_err(|error| error.to_string())?;
    let code = root.join(format!("target/wasm32-unknown-unknown/release/{client}.wasm"));
    run(Command::new(tool)
        .args(["--target", "web", "--no-typescript", "--out-name", "client", "--out-dir"])
        .arg(&web)
        .arg(code))?;
    let packs = bring_assets(root, game, &web)?;
    let mut version = DefaultHasher::new();
    // An open page with older models would ask for pieces that are gone.
    let made = ["client_bg.wasm", "client.js"].map(str::to_owned).into_iter().chain(packs);
    for file in made {
        fs::read(web.join(&file)).map_err(|error| format!("{file}: {error}"))?.hash(&mut version);
    }
    let own = fs::read_to_string(root.join("games").join(game).join("client/page/page.html"));
    let own = own.unwrap_or_default();
    own.hash(&mut version);
    let version = format!("{:016x}", version.finish());
    for name in PAGE {
        let from = root.join("crates/client/page").join(name);
        let text = fs::read_to_string(&from).map_err(|error| format!("{}: {error}", from.display()))?;
        // What the game adds to the page: its words, menus and looks.
        let text = text.replace("GAME", game).replace("BUILD", &version).replace("<!--PAGE-->", &own);
        fs::write(web.join(name), text).map_err(|error| error.to_string())?;
    }
    // Browsers ask for this by themselves, unless the game's page names an icon of its own.
    let icon = root.join("crates/client/page/favicon.ico");
    fs::copy(&icon, web.join("favicon.ico")).map_err(|error| format!("{}: {error}", icon.display()))?;
    Ok((root.join(format!("target/release/{game}_server")), web))
}

/// Imported models and recordings. Old ones go, so that a file that was renamed is missed at once. Models are taken apart,
/// so that a browser can fetch the fine parts alone. Returns the names of the files that every page loads whole.
pub fn bring_assets(root: &Path, game: &str, web: &Path) -> Result<Vec<String>, String> {
    let all = |folder: &Path, end: &str| {
        let all = fs::read_dir(folder).into_iter().flatten().flatten().map(|entry| entry.path());
        let mut all: Vec<_> = all.filter(|path| path.extension().is_some_and(|is| is == end)).collect();
        all.sort();
        all
    };
    let from = root.join("games").join(game).join("client/assets");
    for old in all(web, "clips") {
        fs::remove_file(old).map_err(|error| error.to_string())?;
    }
    for clips in all(&from, "clips") {
        let to = web.join(clips.file_name().unwrap_or_default());
        fs::copy(&clips, to).map_err(|error| format!("{}: {error}", clips.display()))?;
    }
    let packs = all(&from, "pack");
    if !packs.is_empty() || !all(web, "pack").is_empty() {
        run(crate::builder()
            .args(["run", "-q", "--release", "-p", "das_import", "--", "pieces"])
            .arg(web)
            .args(&packs)
            .current_dir(root))?;
    }
    let name = |path: &PathBuf| path.file_name().map(|name| name.to_string_lossy().into_owned());
    Ok(packs.iter().filter_map(name).collect())
}

/// Where a browser on this computer reaches us by UDP. Windows passes `localhost` on to Linux for TCP only, but it can reach
/// the address that Linux has inside of this computer.
fn quick_at() -> IpAddr {
    let home = IpAddr::from(Ipv4Addr::LOCALHOST);
    // This sends nothing. It only asks which of our addresses would be used to go out.
    let ours = || {
        let socket = UdpSocket::bind("0.0.0.0:0").ok()?;
        socket.connect("192.0.2.1:9").ok()?;
        Some(socket.local_addr().ok()?.ip())
    };
    if in_windows() { ours().unwrap_or(home) } else { home }
}

fn serve(server: &Path, web: &Path, port: u16, reports: &Path, more: &[&OsStr]) -> Result<Child, String> {
    Command::new(server)
        .args(["--address", &format!("127.0.0.1:{port}"), "--tools"])
        .args(["--quick", &format!("{}:{port}", quick_at()), "--files"])
        .arg(web)
        .arg("--reports")
        .arg(reports)
        .args(more)
        .spawn()
        .map_err(|error| format!("cannot start the server: {error}"))
}

/// Draws the running world without a browser.
pub fn shot(root: &Path, port: u16, words: &[String]) -> Result<(), String> {
    let from_file = |word: &String| {
        ["model=", "ground=", "plants=", "pack=", "materials=", "marks=", "specks="]
            .iter()
            .any(|kind| word.starts_with(kind))
    };
    if !words.iter().any(from_file) {
        command(port, "world")?;
    }
    let mut run = crate::builder();
    run.args(["run", "-q", "--release", "-p", "das_shot", "--"]).args(words).current_dir(root);
    if run.status().is_ok_and(|status| status.success()) { Ok(()) } else { Err("see above".to_owned()) }
}

/// Turns models from other programs into one file for a game.
pub fn import(root: &Path, words: &[String]) -> Result<(), String> {
    make_assets(root, "das_import", words)
}

fn make_assets(root: &Path, tool: &str, words: &[String]) -> Result<(), String> {
    run(crate::builder().args(["run", "-q", "--release", "-p", tool, "--"]).args(words).current_dir(root))?;
    if let Some(pack) = words.first().filter(|word| word.ends_with(".pack"))
        && let Err(why) = check_pack(root, pack, true)
    {
        eprintln!("warning: {why}. Check the imported model with cargo das art check {pack}");
    }
    Ok(())
}

/// Makes a page to listen to sounds, and pictures of them.
pub fn hear(root: &Path, words: &[String]) -> Result<(), String> {
    let mut run = crate::builder();
    run.args(["run", "-q", "--release", "-p", "das_hear", "--"]).args(words).current_dir(root);
    if run.status().is_ok_and(|status| status.success()) { Ok(()) } else { Err("see above".to_owned()) }
}

fn check_pack(root: &Path, pack: &str, brief: bool) -> Result<(), String> {
    let mut command = crate::builder();
    command.args(["run", "-q", "--release", "-p", "das_asset", "--example", "check_pack", "--", pack]);
    if brief {
        command.arg("--brief");
    }
    run(command.current_dir(root))
}

/// Makes models with Blender.
pub fn art(root: &Path, words: &[String]) -> Result<(), String> {
    if let [check, pack] = words
        && check == "check"
        && pack.ends_with(".pack")
    {
        return check_pack(root, pack, false);
    }
    make_assets(root, "das_art", words)
}

/// Asks a server on this computer, and returns what it says.
fn talk(port: u16, head: &str, words: &str) -> std::io::Result<String> {
    use std::io::{Read, Write};
    let mut stream = std::net::TcpStream::connect(("127.0.0.1", port))?;
    let long = words.len();
    let head = format!("{head}\r\nHost: localhost\r\nContent-Length: {long}\r\n\r\n");
    stream.write_all(head.as_bytes())?;
    stream.write_all(words.as_bytes())?;
    let mut answer = Vec::new();
    let mut byte = [0];
    while !answer.ends_with(b"\r\n\r\n") {
        stream.read_exact(&mut byte)?;
        answer.push(byte[0]);
    }
    let head = String::from_utf8_lossy(&answer).into_owned();
    let length = head.lines().find_map(|line| {
        let (name, long) = line.split_once(':')?;
        name.eq_ignore_ascii_case("content-length").then(|| long.trim().parse().ok())?
    });
    let mut body = vec![0; length.unwrap_or(0)];
    stream.read_exact(&mut body)?;
    Ok(String::from_utf8_lossy(&body).into_owned())
}

/// What a program on this computer answers under a path.
pub fn get(port: u16, path: &str) -> Result<String, String> {
    talk(port, &format!("GET {path} HTTP/1.1"), "").map_err(|error| format!("port {port}{path}: {error}"))
}

/// Sends a command to the running game, and returns the answer.
pub fn ask(port: u16, words: &str) -> Result<String, String> {
    talk(port, "POST /command HTTP/1.1\r\nX-Das-Tool: 1", words).map_err(|error| {
        if error.kind() == std::io::ErrorKind::ConnectionRefused {
            format!("no game is running on port {port}. Start one with: cargo das play rooms {port}")
        } else {
            format!("the game did not answer: {error}")
        }
    })
}

/// Sends a command to the running game and prints the answer.
pub fn command(port: u16, words: &str) -> Result<(), String> {
    let text = ask(port, words)?;
    // The reader may have seen enough, as `head` does. That is no reason to stop with an error.
    let _ = std::io::Write::write_fmt(&mut std::io::stdout(), format_args!("{text}\n"));
    if text.starts_with("FAILED") { Err("see above".to_owned()) } else { Ok(()) }
}

/// Builds and runs a game until stopped. A world that is kept goes on at the next time.
/// `how` is `keep`, or how many worlds as in `worlds=4`, or the names of several servers for one world as in
/// `near=sol,ember`. The first of those gets this port, and the others get the next ones.
pub fn play(root: &Path, game: &str, port: u16, how: &str) -> Result<(), String> {
    let worlds = how.strip_prefix("worlds=");
    let near: Vec<&str> = how.strip_prefix("near=").map_or(Vec::new(), |names| names.split(',').collect());
    if !(how.is_empty() || how == "keep" || worlds.is_some() || near.len() > 1) {
        return Err(format!("'{how}' is not known here. Use keep, or worlds=4, or near=sol,ember"));
    }
    let (server, web) = build(root, game)?;
    // Not in `target`: that may be deleted at any time.
    let file = root.join(format!("worlds/{game}.world"));
    let more = match worlds {
        Some(worlds) => vec![OsStr::new("--worlds"), OsStr::new(worlds)],
        None if how == "keep" => vec![OsStr::new("--keep"), file.as_os_str()],
        None => Vec::new(),
    };
    let reports = root.join("target/reports");
    let secret = root.join("target/secret-for-play");
    if !near.is_empty() {
        // Only this computer can reach them.
        fs::write(&secret, "only-for-trying-things-out").map_err(|error| error.to_string())?;
    }
    let ports: Vec<u16> = (port..).take(near.len().max(1)).collect();
    let start = || -> Result<Vec<Child>, String> {
        let one = |index: usize| {
            let mut own: Vec<OsString> = more.iter().map(|word| word.into()).collect();
            if !near.is_empty() {
                own.extend(["--here".into(), near[index].into(), "--secret".into(), secret.clone().into()]);
            }
            for (name, port) in near.iter().zip(&ports).filter(|(_, other)| **other != ports[index]) {
                own.extend([
                    "--neighbour".into(),
                    format!("{name}=127.0.0.1:{port},localhost:{port}").into(),
                ]);
            }
            let own: Vec<&OsStr> = own.iter().map(OsString::as_os_str).collect();
            serve(&server, &web, ports[index], &reports, &own)
        };
        (0..ports.len()).map(one).collect()
    };
    let mut children = start()?;
    for (name, port) in near.iter().zip(&ports) {
        println!("The server {name} is at http://localhost:{port}/");
    }
    println!(
        "Open http://localhost:{port}/\nWhat you save is built, and comes into the running game. To end it: cargo das stop"
    );
    let mut before = saved(root, game);
    loop {
        if children[0].try_wait().map_err(|error| error.to_string())?.is_some() {
            // The first one is what was asked to stop.
            end(&ports, &mut children)?;
            return Ok(());
        }
        thread::sleep(Duration::from_millis(300));
        let now = saved(root, game);
        if now == before {
            continue;
        }
        // Somebody may be saving several files.
        thread::sleep(Duration::from_millis(150));
        before = saved(root, game);
        let began = Instant::now();
        // The old one goes on until the new one is there, also when it has a mistake.
        if let Err(problem) = build(root, game) {
            println!("The game goes on as it was, because the new version does not build: {problem}");
            continue;
        }
        end(&ports, &mut children)?;
        children = start()?;
        println!("The new version runs, after {:.1} s", began.elapsed().as_secs_f64());
    }
}

/// Ends all servers in good order.
fn end(ports: &[u16], children: &mut [Child]) -> Result<(), String> {
    for (port, child) in ports.iter().zip(children) {
        if child.try_wait().is_ok_and(|ended| ended.is_some()) {
            continue;
        }
        if command(*port, "stop").is_err() {
            let _ = child.kill();
        }
        child.wait().map_err(|error| error.to_string())?;
    }
    Ok(())
}

/// When anything was last saved that a game is made of, and how many files there are.
fn saved(root: &Path, game: &str) -> (usize, Option<SystemTime>) {
    let mut waiting = vec![root.join("crates"), root.join("parts"), root.join("games").join(game)];
    let (mut files, mut last) = (0, None);
    while let Some(folder) = waiting.pop() {
        for entry in fs::read_dir(folder).into_iter().flatten().flatten() {
            let Ok(about) = entry.metadata() else { continue };
            let name = entry.file_name();
            if about.is_dir() {
                if !["target", "tests"].iter().any(|skip| name == *skip) {
                    waiting.push(entry.path());
                }
            } else if !name.to_string_lossy().starts_with('.') {
                (files, last) = (files + 1, last.max(about.modified().ok()));
            }
        }
    }
    (files, last)
}

/// Puts the server program and the page into one folder, which runs on any machine like this one.
pub fn release(root: &Path, game: &str) -> Result<(), String> {
    if game.is_empty() {
        return Err("name the game, such as: cargo das release rooms".to_owned());
    }
    let (server, web) = build(root, game)?;
    let to = root.join("releases").join(game);
    let explain = |path: &Path, error: std::io::Error| format!("{}: {error}", path.display());
    // Both are made beside the old ones and then change places, because a server may be running from here.
    let (pages, before) = (to.join("web.new"), to.join("web.old"));
    for left in [&pages, &before] {
        if left.exists() {
            fs::remove_dir_all(left).map_err(|error| explain(left, error))?;
        }
    }
    fs::create_dir_all(&pages).map_err(|error| explain(&pages, error))?;
    let mut bytes = 0;
    for entry in fs::read_dir(&web).map_err(|error| explain(&web, error))?.flatten() {
        let from = entry.path();
        // Those with a dot in front are only notes for the next build.
        if from.is_file() && !entry.file_name().to_string_lossy().starts_with('.') {
            bytes += fs::copy(&from, pages.join(entry.file_name())).map_err(|error| explain(&from, error))?;
        }
    }
    let (new, program) = (to.join("server.new"), to.join("server"));
    fs::copy(&server, &new).map_err(|error| explain(&server, error))?;
    fs::rename(&new, &program).map_err(|error| explain(&program, error))?;
    let web = to.join("web");
    if web.exists() {
        fs::rename(&web, &before).map_err(|error| explain(&web, error))?;
    }
    fs::rename(&pages, &web).map_err(|error| explain(&web, error))?;
    if before.exists() {
        fs::remove_dir_all(&before).map_err(|error| explain(&before, error))?;
    }
    let folder = to.strip_prefix(root).unwrap_or(&to).display();
    println!(
        "ok {folder}: the server, and a page of {:.1} MB\n\nRun it there:  ./server --address 127.0.0.1:7000 --files web\nThe guide:     docs/guides/run-a-server.md",
        bytes as f64 / 1e6
    );
    Ok(())
}

/// What the page wrote to the browser's console.
fn console(log: &Path) -> String {
    let text = String::from_utf8_lossy(&fs::read(log).unwrap_or_default()).into_owned();
    let lines = text.lines().filter(|line| line.contains("CONSOLE") && !line.contains("powerPreference"));
    lines.filter_map(|line| line.split_once("] ")).map(|(_, words)| format!("  {words}\n")).collect()
}

/// Says so if a thread of the page broke down. The others may go on, so that pictures look right while keys do nothing.
fn crash(console: &str) -> Option<String> {
    let broken = |line: &&str| line.contains("Uncaught") || line.contains("panicked at");
    let count = console.lines().filter(broken).count();
    let first: Vec<&str> = console.lines().skip_while(|line| !broken(line)).take(4).collect();
    (count > 0).then(|| {
        format!(
            "the page crashed: {count} errors in its console. The first one is where to look:\n{}",
            first.join("\n")
        )
    })
}

/// A server that starts again when it ended in good order, as after an update.
struct Server {
    child: Arc<Mutex<Child>>,
    over: Arc<AtomicBool>,
}

impl Server {
    fn start(start: impl Fn() -> Result<Child, String> + Send + 'static) -> Result<Self, String> {
        let server = Self { child: Arc::new(Mutex::new(start()?)), over: Arc::default() };
        let (child, over) = (server.child.clone(), server.over.clone());
        thread::spawn(move || {
            while !over.load(Ordering::Relaxed) {
                thread::sleep(Duration::from_millis(100));
                let Ok(mut child) = child.lock() else { return };
                if !over.load(Ordering::Relaxed)
                    && child.try_wait().ok().flatten().is_some_and(|status| status.success())
                    && let Ok(new) = start()
                {
                    *child = new;
                }
            }
        });
        Ok(server)
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        self.over.store(true, Ordering::Relaxed);
        if let Ok(mut child) = self.child.lock() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

/// Stops what it started, however the test ends.
struct Running {
    /// None when somebody else started the game.
    _server: Option<Server>,
    browser: Option<(Child, String)>,
    watcher: Option<Child>,
}

/// Stops a hidden browser. No other has a profile of this name, so that of the person at this computer is safe.
fn stop_browser(profile: &str) {
    if !in_windows() {
        return stop_linux_browser(&std::env::temp_dir().join(profile));
    }
    let script = format!(
        "Get-CimInstance Win32_Process | Where-Object {{ $_.Name -ne 'powershell.exe' -and $_.CommandLine -like '*{profile}*' }} | \
         ForEach-Object {{ Stop-Process -Id $_.ProcessId -Force -ErrorAction SilentlyContinue }}; Start-Sleep 1; \
         Remove-Item -Recurse -Force -ErrorAction SilentlyContinue (Join-Path ([IO.Path]::GetTempPath()) '{profile}')"
    );
    let _ = Command::new(POWERSHELL)
        .args(["-NoProfile", "-Command", &script])
        .current_dir("/mnt/c")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}

/// Whether what a process was started with is a browser with this profile.
fn browses(words: &[u8], profile: &Path) -> bool {
    let own = format!("--user-data-dir={}", profile.display());
    words.split(|byte| *byte == 0).any(|word| word == own.as_bytes())
}

fn stop_linux_browser(profile: &Path) {
    let ours = || {
        let all = fs::read_dir("/proc").into_iter().flatten().flatten();
        all.filter(|process| browses(&fs::read(process.path().join("cmdline")).unwrap_or_default(), profile))
            .map(|process| process.file_name())
            .collect::<Vec<_>>()
    };
    // First kindly, so that it takes its other processes along.
    for how in ["-TERM", "-KILL"] {
        let start = Instant::now();
        let left = ours();
        if !left.is_empty() {
            let _ = Command::new("kill").arg(how).args(left).stderr(Stdio::null()).status();
        }
        while !ours().is_empty() && start.elapsed() < Duration::from_secs(3) {
            thread::sleep(Duration::from_millis(50));
        }
    }
    // Its last helpers may still write there while they end.
    let start = Instant::now();
    while profile.exists() && start.elapsed() < Duration::from_secs(3) {
        let _ = fs::remove_dir_all(profile);
        thread::sleep(Duration::from_millis(100));
    }
}

/// Whether what a process was started with is a server of `port` on this computer, from the folder `built`.
fn serves(words: &[u8], built: &Path, port: &str) -> bool {
    let words: Vec<_> = words.split(|byte| *byte == 0).map(String::from_utf8_lossy).collect();
    Path::new(&*words[0]).starts_with(built) && words.iter().any(|word| *word == format!("127.0.0.1:{port}"))
}

/// Waits until the tool that started it is gone, and stops what that left behind. A tool that is stopped from outside, such
/// as by `timeout`, cannot do that itself. Hidden browsers then went on for days and took a third of the graphics card.
pub fn watch(root: &Path, [tool, profile, port]: [&str; 3]) -> Result<(), String> {
    if !profile.starts_with("das-look-") || tool.parse::<u32>().is_err() {
        return Err("this is only for cargo das browser, which starts it by itself".to_owned());
    }
    let running = Path::new("/proc").join(tool);
    let began = |path: &Path| fs::metadata(path).and_then(|data| data.modified()).ok();
    let first = began(&running);
    while first.is_some() && began(&running) == first {
        thread::sleep(Duration::from_millis(500));
    }
    // Without a port, the server is somebody else's.
    for process in fs::read_dir("/proc").into_iter().flatten().flatten().filter(|_| !port.is_empty()) {
        let words = fs::read(process.path().join("cmdline")).unwrap_or_default();
        if serves(&words, &root.join("target"), port) {
            let _ = Command::new("kill").arg(process.file_name()).status();
        }
    }
    stop_browser(profile);
    Ok(())
}

/// Says so when another program keeps the graphics card busy, because then no time that it takes means anything.
fn tell_if_busy() {
    // Cards of AMD on Linux say so in a file.
    let amd = fs::read_dir("/sys/class/drm").into_iter().flatten().flatten().find_map(|card| {
        fs::read_to_string(card.path().join("device/gpu_busy_percent")).ok()?.trim().parse::<u32>().ok()
    });
    let tool = ["nvidia-smi", "/usr/lib/wsl/lib/nvidia-smi"].into_iter().find_map(|tool| {
        Command::new(tool)
            .args(["--query-gpu=utilization.gpu", "--format=csv,noheader,nounits"])
            .stderr(Stdio::null())
            .output()
            .ok()
            .filter(|told| told.status.success())
    });
    let busy = tool
        .and_then(|told| String::from_utf8_lossy(&told.stdout).lines().next()?.trim().parse::<u32>().ok())
        .or(amd);
    if let Some(busy) = busy.filter(|busy| *busy > 15) {
        println!(
            "BUSY CARD: other programs use {busy}% of the graphics card already, so do not trust how long pictures take. \
             Close them, or measure later"
        );
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        if let Some((mut browser, profile)) = self.browser.take() {
            stop_browser(&profile);
            let _ = browser.kill();
            let _ = browser.wait();
        }
        // Last, because it stands ready for as long as anything runs.
        if let Some(mut watcher) = self.watcher.take() {
            let _ = watcher.kill();
            let _ = watcher.wait();
        }
    }
}

/// Plays with keys and the mouse, and brings back pictures of the whole page.
fn drive(folder: &str, at: &str, reports: &Path, name: &str, steps: &str) -> Result<(), String> {
    let here = if in_windows() {
        let here =
            Command::new("wslpath").args(["-u", folder]).output().map_err(|error| error.to_string())?;
        PathBuf::from(String::from_utf8_lossy(&here.stdout).trim())
    } else {
        PathBuf::from(folder)
    };
    let start = Instant::now();
    // The browser makes this folder when it starts.
    while !here.exists() && start.elapsed() < Duration::from_secs(20) {
        thread::sleep(Duration::from_millis(100));
    }
    let steps = if steps.is_empty() { "shot page" } else { steps };
    for script in steps.split(';').filter_map(|step| step.trim().strip_prefix("script ")).map(str::trim) {
        let name = Path::new(script).file_name().ok_or("script needs the path of a file")?;
        fs::copy(script, here.join(name)).map_err(|error| format!("script {script}: {error}"))?;
    }
    let (said, played) = if in_windows() {
        drive_windows(folder, &here, steps)?
    } else {
        crate::drive::play(&here, at, steps)
    };
    said.lines().filter_map(|line| line.strip_prefix("told ")).for_each(|told| println!("{told}"));
    for file in said.lines().filter_map(|line| line.strip_prefix("busy ")) {
        let text = fs::read_to_string(here.join(file.trim())).map_err(|error| error.to_string())?;
        if let Some(busy) = busy(&text)? {
            println!("{busy}");
        }
    }
    let mut shots = vec!["light".to_owned()];
    for shot in said.lines().filter_map(|line| line.strip_prefix("shot ")) {
        let to = reports.join(format!("{name}-{}.png", shot.trim()));
        fs::copy(here.join(format!("{}.png", shot.trim())), &to).map_err(|error| error.to_string())?;
        println!("{}", to.display());
        shots.push(to.display().to_string());
    }
    let took: Vec<&str> = said.lines().filter_map(|line| line.strip_prefix("took ")).collect();
    if took.iter().any(|line| line.contains(" on the graphics card")) {
        let file = reports.join(format!("{name}.numbers"));
        fs::write(&file, took.join("\n") + "\n").map_err(|error| error.to_string())?;
        println!("{}: how long each step took in each of these pictures", file.display());
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap_or(reports);
    if shots.len() > 1 {
        hear(root, &shots)?;
    }
    for trace in said.lines().filter_map(|line| line.strip_prefix("watched ")).map(str::trim) {
        let text =
            fs::read_to_string(here.join(format!("{trace}.trace"))).map_err(|error| error.to_string())?;
        println!("feel of {name}-{trace}: {}", crate::feel::Feel::read(&text)?);
    }
    for film in said.lines().filter_map(|line| line.strip_prefix("film ")) {
        let words: Vec<&str> = film.split_whitespace().collect();
        let [film, count, times] = words[..] else { continue };
        let mut join =
            vec!["film".to_owned(), reports.join(format!("{name}-{film}.png")).display().to_string()];
        let count: usize = count.parse().unwrap_or(0);
        join.extend((0..count).map(|i| here.join(format!("{film}.{i}.png")).display().to_string()));
        println!("film {film}, taken at {times} ms:");
        hear(root, &join)?;
    }
    for film in said.lines().filter_map(|line| line.strip_prefix("recorded ")).map(str::trim) {
        let to = reports.join(format!("{name}-{film}"));
        fs::copy(here.join(film), &to).map_err(|error| error.to_string())?;
        println!("{}", to.display());
    }
    let mut heard = Vec::new();
    for sound in said.lines().filter_map(|line| line.strip_prefix("heard ")) {
        let to = reports.join(format!("{name}-{}.wav", sound.trim()));
        fs::copy(here.join(format!("{}.wav", sound.trim())), &to).map_err(|error| error.to_string())?;
        heard.push(to.display().to_string());
    }
    if !heard.is_empty() {
        hear(root, &heard)?;
    }
    played.map_err(|problem| format!("the player got stuck: {problem}"))
}

/// Only a program of Windows reaches the browser there. Returns what it did, and why it stopped if it got stuck.
fn drive_windows(folder: &str, here: &Path, steps: &str) -> Result<(String, Result<(), String>), String> {
    fs::write(here.join("drive.ps1"), crate::drive::for_windows()).map_err(|error| error.to_string())?;
    let output = Command::new(POWERSHELL)
        .args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-File"])
        .arg(format!("{folder}\\drive.ps1"))
        .args([folder, steps])
        .current_dir("/mnt/c")
        .output()
        .map_err(|error| format!("cannot run PowerShell, which plays: {error}"))?;
    let said = String::from_utf8_lossy(&output.stdout).into_owned();
    let problem = String::from_utf8_lossy(&output.stderr).trim().to_owned();
    Ok((said, if output.status.success() { Ok(()) } else { Err(problem) }))
}

/// Without this right Chrome draws on the processor, and a game takes seconds for each picture.
fn may_draw() -> Result<(), String> {
    let cards = fs::read_dir("/dev/dri").into_iter().flatten().flatten().map(|card| card.path());
    let cards: Vec<PathBuf> = cards.filter(|card| card.to_string_lossy().contains("/renderD")).collect();
    if cards.is_empty() {
        println!(
            "NO CARD: this computer has no graphics card that Linux knows, so pictures will take very long"
        );
        return Ok(());
    }
    if cards.iter().any(|card| fs::File::options().read(true).write(true).open(card).is_ok()) {
        return Ok(());
    }
    Err("this user may not use the graphics card. Run: sudo usermod -aG render $USER, and log in again. Until then \
         this works in a shell from: sg render"
        .to_owned())
}

/// The browser to play in, a folder for its profile, and what it has to be told on this system.
fn chrome(profile: &str) -> Result<(String, String, &'static [&'static str]), String> {
    if in_windows() {
        let temp = Command::new(POWERSHELL)
            .args(["-NoProfile", "-Command", "[IO.Path]::GetTempPath()"])
            .current_dir("/mnt/c")
            .output()
            .map_err(|error| {
                format!("cannot run PowerShell, which finds a folder for the browser: {error}")
            })?;
        let folder = format!("{}{profile}", String::from_utf8_lossy(&temp.stdout).trim());
        return Ok((WINDOWS_CHROME.to_owned(), folder, &[]));
    }
    may_draw()?;
    let program = LINUX_CHROME.into_iter().find(|path| Path::new(path).exists()).unwrap_or(LINUX_CHROME[0]);
    let folder = std::env::temp_dir().join(profile);
    Ok((program.to_owned(), folder.display().to_string(), &LINUX_FLAGS))
}

/// What a browser's profile says that a thread of the page was busy with, the most first. `None` if it only waited.
fn busy(profile: &str) -> Result<Option<String>, String> {
    let all: serde_json::Value =
        serde_json::from_str(profile).map_err(|error| format!("the profile: {error}"))?;
    let nodes = all["result"]["profile"]["nodes"].as_array().ok_or("the browser sent no profile")?;
    let hits = |node: &serde_json::Value| node["hitCount"].as_u64().unwrap_or(0);
    // Hashes of crates say nothing to anybody.
    let name = |node: &serde_json::Value| {
        let mut name = node["callFrame"]["functionName"].as_str().unwrap_or("").to_owned();
        while let Some(start) = name.find('[')
            && let Some(long) = name[start..].find(']').filter(|long| *long > 12)
        {
            name.replace_range(start..=start + long, "");
        }
        if name.is_empty() { "?".to_owned() } else { name }
    };
    let ids: BTreeMap<u64, usize> =
        nodes.iter().enumerate().filter_map(|(i, node)| Some((node["id"].as_u64()?, i))).collect();
    let mut above = vec![None; nodes.len()];
    for (i, node) in nodes.iter().enumerate() {
        for child in node["children"].as_array().into_iter().flatten() {
            if let Some(child) = child.as_u64().and_then(|id| ids.get(&id)) {
                above[*child] = Some(i);
            }
        }
    }
    // What each did itself, and with everything that it called.
    let mut times: BTreeMap<String, [u64; 2]> = BTreeMap::new();
    for (i, node) in nodes.iter().enumerate().filter(|(_, node)| hits(node) > 0) {
        times.entry(name(node)).or_default()[0] += hits(node);
        let mut on_the_way = BTreeSet::new();
        let mut next = Some(i);
        while let Some(i) = next {
            on_the_way.insert(name(&nodes[i]));
            next = above[i];
        }
        for name in on_the_way {
            times.entry(name).or_default()[1] += hits(node);
        }
    }
    let sum = times.values().map(|time| time[0]).sum::<u64>().max(1) as f64;
    if times.get("(idle)").map_or(0.0, |idle| idle[0] as f64) / sum > 0.95 {
        return Ok(None);
    }
    let mut lines = vec!["a thread of the page was busy with".to_owned()];
    for (which, most) in [(0, 16), (1, 30)] {
        let mut sorted: Vec<_> = times.iter().collect();
        sorted.sort_by_key(|(name, time)| (std::cmp::Reverse(time[which]), *name));
        if which == 1 {
            lines.push("and with everything that they call".to_owned());
            // What starts everything is no news.
            sorted.retain(|(name, time)| {
                name.contains("das_") && time[1] > time[0] && (time[1] as f64) < sum * 0.9
            });
        }
        let line = |(name, time): &(&String, &[u64; 2])| {
            format!(
                "  {:5.1}%  {}",
                time[which] as f64 * 100.0 / sum,
                name.chars().take(150).collect::<String>()
            )
        };
        lines.extend(sorted.iter().take(most).map(line));
    }
    Ok(Some(lines.join("\n")))
}

/// The steps of a film: one in each line, and `//` begins a remark.
fn film_steps(text: &str) -> Result<String, String> {
    let lines = text.lines().map(|line| line.split("//").next().unwrap_or_default().trim());
    let lines: Vec<&str> = lines.filter(|line| !line.is_empty()).collect();
    if !lines.contains(&"roll") {
        return Err("a film needs a line \"roll\" where the recording starts, and \"cut\" where it leaves something out. \
                    See \"Film it\" in docs/guides/looks-and-sound.md"
            .to_owned());
    }
    if let Some(line) = lines.iter().find(|line| line.contains(';') || line.starts_with("record")) {
        return Err(format!("\"{line}\": write one step in each line, and roll and cut in place of record"));
    }
    Ok(lines.join("; "))
}

/// Makes a film from a text such as `games/lowlight/client/films/tour.film`.
pub fn film(root: &Path, file: &str) -> Result<(), String> {
    let path = root.join(file);
    let text = fs::read_to_string(&path).map_err(|error| {
        format!("cannot read \"{file}\": {error}. Films are in games/NAME/client/films/, and end with .film")
    })?;
    let words: Vec<&str> = file.split('/').collect();
    let game = words.iter().position(|word| *word == "games").and_then(|at| words.get(at + 1));
    let game = game.ok_or("a film belongs to a game, so put it into games/NAME/client/films/")?;
    let name = path.file_stem().and_then(OsStr::to_str).ok_or("the film has no name")?;
    // The page is then 1920 points wide.
    let steps = format!("size 1936 1175; {}; recorded film", film_steps(&text)?);
    browser(root, game, name, ["", "", &steps])
}

/// Plays a game for a few seconds in Chrome with no window, that of Windows if this Linux runs inside of it. Leaves a
/// picture and the numbers.
/// With `DAS_PORT` it visits a running game instead of starting one, so that two players can meet.
/// `query` goes after the address, such as `hold=KeyW`.
/// `first` is a command for the running game, such as one that makes a crowd.
/// `steps` are what a player does then, such as `click; down KeyW; wait 2; look 300 0; shot hall`. See drive.rs.
pub fn browser(root: &Path, game: &str, name: &str, [query, first, steps]: [&str; 3]) -> Result<(), String> {
    let (server, web) = build(root, game)?;
    let reports = root.join("target/reports");
    let (text, picture) = (reports.join(format!("{name}.txt")), reports.join(format!("{name}.png")));
    let log = reports.join(format!("{name}.log"));
    fs::create_dir_all(&reports).map_err(|error| error.to_string())?;
    let _ = (fs::remove_file(&text), fs::remove_file(&picture));
    // With DAS_PORT it visits a game that runs already, so that several players can meet.
    let running_at = std::env::var("DAS_PORT").ok().and_then(|port| port.parse().ok());
    let port = running_at.unwrap_or(20_000 + (std::process::id() % 20_000) as u16);
    // A new world for each test. It is kept for as long as the test runs, so that `tell stop` shows what a restart is like.
    let world = reports.join(format!("{name}.world"));
    for end in ["", "-wal", "-shm"] {
        let _ = fs::remove_file(reports.join(format!("{name}.world{end}")));
    }
    let folder = reports.clone();
    let start = move || serve(&server, &web, port, &folder, &[OsStr::new("--keep"), world.as_os_str()]);
    let server = if running_at.is_none() { Some(Server::start(start)?) } else { None };
    let mut running = Running { _server: server, browser: None, watcher: None };
    let profile = format!("das-look-{}", std::process::id());
    let own_port = if running_at.is_none() { port.to_string() } else { String::new() };
    let mut watcher = Command::new(std::env::current_exe().map_err(|error| error.to_string())?);
    watcher.args(["watch-browser", &std::process::id().to_string(), &profile, &own_port]);
    // In a group of its own, or what stops this tool stops it too.
    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(&mut watcher, 0);
    #[cfg(windows)]
    std::os::windows::process::CommandExt::creation_flags(&mut watcher, 0x200);
    running.watcher = watcher.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().ok();
    tell_if_busy();
    if !first.is_empty() {
        let start = Instant::now();
        while std::net::TcpStream::connect(("127.0.0.1", port)).is_err() && start.elapsed().as_secs() < 10 {
            thread::sleep(Duration::from_millis(50));
        }
        command(port, first)?;
    }
    let (program, folder, needs) = chrome(&profile)?;
    // Another browser that is built like Chrome, and what else to tell it: to see how a game does on a poor card.
    // Not Edge: it signs in to the Windows user's account by itself, also in an empty profile.
    let program = std::env::var("DAS_BROWSER").unwrap_or(program);
    let flags = std::env::var("DAS_BROWSER_FLAGS").unwrap_or_default();
    let to = match Slow::from_query(query)? {
        Some(slow) => slow.stand_before(port)?,
        None => port,
    };
    let at = format!("http://localhost:{to}");
    let browser = Command::new(&program)
        .args([
            "--headless=new",
            "--no-first-run",
            // Some browsers bring them along, and they open pages of their own.
            "--disable-extensions",
            "--enable-logging=stderr",
            "--window-size=1600,900",
            // Someone may be sitting at this computer.
            "--mute-audio",
            // For the steps. It may record this page without anybody there to allow it.
            "--remote-debugging-port=0",
            "--auto-accept-this-tab-capture",
            // Otherwise the card's times are rounded to a tenth of a millisecond.
            "--disable-dawn-features=timestamp_quantization",
            &format!("--user-data-dir={folder}"),
        ])
        .args(needs)
        .args(flags.split_whitespace())
        .arg(format!("{at}/?report={name}&{query}"))
        .current_dir(if in_windows() { "/mnt/c" } else { "/" })
        .stdout(Stdio::null())
        .stderr(fs::File::create(&log).map_err(|error| error.to_string())?)
        .spawn()
        .map_err(|error| format!("cannot start {program}: {error}"))?;
    running.browser = Some((browser, profile));
    let early = steps.trim_start().starts_with("early");
    if early {
        drive(&folder, &at, &reports, name, steps)?;
    }
    let start = Instant::now();
    while !(text.exists() && picture.exists()) {
        if start.elapsed() > Duration::from_secs(60) {
            return Err(format!("the page sent no report. Its console says:\n{}", console(&log)));
        }
        thread::sleep(Duration::from_millis(200));
    }
    thread::sleep(Duration::from_millis(300)); // Let the picture finish arriving.
    let told = fs::read_to_string(&text).map_err(|error| error.to_string())?;
    println!("{told}\n{}", picture.display());
    if let Some(seconds) = first_picture(&told).filter(|seconds| *seconds > SLOW_START) {
        println!(
            "SLOW START: the first picture took {seconds} s in a browser that never ran the game, and should take \
             {SLOW_START} s at most. If the computer was not busy, look at what the quick shaders do: Detail in das_render"
        );
    }
    let driven = if early { Ok(()) } else { drive(&folder, &at, &reports, name, steps) };
    let console = console(&log);
    if let Some(at) = console.find("gave up traced light") {
        let line: String = console[at..].chars().take_while(|c| !"\"\n".contains(*c)).collect();
        println!(
            "NO TRACED LIGHT: the page {line}. Nothing you see from then on is how the game should look"
        );
    }
    if let Some(at) = console.find("two things in different places have the id") {
        let line: String = console[at..].chars().take_while(|c| *c != '\n').take(260).collect();
        println!("SHARED ID: {line}");
    }
    if let Some(crash) = crash(&console) {
        return Err(crash);
    }
    driven?;
    if !console.is_empty() {
        println!("The browser's console says:\n{console}");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_its_own_server_is_stopped() {
        let own = Path::new("/a/target");
        let words = |program: &str, at: &str| format!("{program}\0--address\0{at}\0--tools").into_bytes();
        assert!(serves(&words("/a/target/release/x_server", "127.0.0.1:23000"), own, "23000"));
        assert!(!serves(&words("/a/target/release/x_server", "127.0.0.1:7000"), own, "23000"));
        assert!(!serves(&words("/b/target/release/x_server", "127.0.0.1:23000"), own, "23000"));
        assert!(!serves(b"", own, "23000"));
    }

    #[test]
    fn only_its_own_browser_is_stopped() {
        let words = b"/opt/google/chrome/chrome\0--headless=new\0--user-data-dir=/tmp/das-look-12\0http://localhost:1/";
        assert!(browses(words, Path::new("/tmp/das-look-12")));
        assert!(!browses(words, Path::new("/tmp/das-look-1")));
        assert!(!browses(b"xtask\0watch-browser\x0012\0das-look-12\0", Path::new("/tmp/das-look-12")));
        assert!(!browses(b"", Path::new("/tmp/das-look-12")));
    }

    #[test]
    fn a_page_that_broke_down_is_a_failure() {
        assert_eq!(crash("  \"no sound before the first click\", source: x (1)\n"), None);
        let said =
            crash("  \"hello\"\n  \"panicked at a.rs:3\n  \"Uncaught RuntimeError: unreachable\"\n").unwrap();
        assert!(said.contains("2 errors") && said.contains("a.rs:3") && !said.contains("hello"), "{said}");
    }
}

#[cfg(test)]
mod film_tests {
    use super::film_steps;

    #[test]
    fn a_film_is_read_line_by_line() {
        let text = "// Hello\nwait 2 // for the models\n\nroll\ntitle 3 Here, now\ncut\n";
        assert_eq!(film_steps(text).unwrap(), "wait 2; roll; title 3 Here, now; cut");
        assert!(film_steps("wait 2").unwrap_err().contains("roll"));
        assert!(film_steps("roll\nwait 1; shot a").unwrap_err().contains("one step in each line"));
    }
}
