//! Times rule edits: from saving a file to the new rule running on the server and in a browser.
//! Usage: rule_edit_host <work folder> <filler files> <port> <page.html> <result.json>
use std::{
    ffi::{CString, c_char, c_int, c_void},
    fmt::Write as _,
    fs,
    io::{Read, Write},
    net::{TcpListener, TcpStream},
    path::{Path, PathBuf},
    process::Command,
    sync::{Arc, Condvar, Mutex, mpsc},
    thread,
    time::{Duration, Instant},
};

const BOTS: usize = 200;
const AGREE_AFTER: u32 = 120;

unsafe extern "C" {
    fn dlopen(path: *const c_char, flags: c_int) -> *mut c_void;
    fn dlsym(library: *mut c_void, name: *const c_char) -> *mut c_void;
}

/// A loaded rules module. It is never unloaded; old ones cost a little memory while developing.
#[derive(Clone, Copy)]
struct Rules {
    marker: extern "C" fn() -> u32,
    describe: extern "C" fn() -> *const u8,
    describe_length: extern "C" fn() -> usize,
    tick: unsafe extern "C" fn(*const *mut u8, usize, u32),
    print: unsafe extern "C" fn(*const *mut u8, usize) -> u64,
}

fn load(built: &Path, copy: &Path) -> Rules {
    // A new name each time, or the system hands back the module it already has.
    fs::copy(built, copy).expect("copy the module");
    let path = CString::new(copy.to_str().unwrap()).unwrap();
    // Safety: we built this module from `rules/`, and the types above match its exports.
    unsafe {
        let library = dlopen(path.as_ptr(), 2);
        assert!(!library.is_null(), "cannot load {}", copy.display());
        let find = |name: &str| {
            let found = dlsym(library, CString::new(name).unwrap().as_ptr());
            assert!(!found.is_null(), "the module has no {name}");
            found
        };
        Rules {
            marker: std::mem::transmute::<*mut c_void, extern "C" fn() -> u32>(find("marker")),
            describe: std::mem::transmute::<*mut c_void, extern "C" fn() -> *const u8>(find("describe")),
            describe_length: std::mem::transmute::<*mut c_void, extern "C" fn() -> usize>(find("describe_length")),
            tick: std::mem::transmute::<*mut c_void, unsafe extern "C" fn(*const *mut u8, usize, u32)>(find("tick")),
            print: std::mem::transmute::<*mut c_void, unsafe extern "C" fn(*const *mut u8, usize) -> u64>(find("print")),
        }
    }
}

/// One field for every bot. Always 8-byte aligned.
struct Column {
    name: String,
    wide: bool,
    data: Vec<u64>,
}

impl Column {
    fn new(name: &str, wide: bool, value: f64) -> Self {
        let mut column = Self { name: name.into(), wide, data: vec![0; BOTS] };
        (0..BOTS).for_each(|i| column.set(i, value));
        column
    }
    fn get(&self, i: usize) -> f64 {
        if self.wide {
            f64::from_bits(self.data[i])
        } else {
            f64::from(f32::from_bits((self.data[i / 2] >> (32 * (i % 2))) as u32))
        }
    }
    fn set(&mut self, i: usize, value: f64) {
        if self.wide {
            self.data[i] = value.to_bits();
        } else {
            let shift = 32 * (i % 2);
            self.data[i / 2] = self.data[i / 2] & !(0xFFFF_FFFF << shift) | u64::from((value as f32).to_bits()) << shift;
        }
    }
    fn bytes(&self) -> Vec<u8> {
        let all: Vec<u8> = self.data.iter().flat_map(|v| v.to_le_bytes()).collect();
        all[..BOTS * if self.wide { 8 } else { 4 }].to_vec()
    }
}

struct World {
    columns: Vec<Column>,
    tick: u32,
}

impl World {
    fn lists(&mut self) -> Vec<*mut u8> {
        self.columns.iter_mut().map(|c| c.data.as_mut_ptr().cast()).collect()
    }
    /// Keep every field that still exists, by name. Convert it if its type changed. Fill new ones.
    fn reshape(&mut self, rules: Rules) {
        // Safety: the module returns its own constant text.
        let text = unsafe { std::slice::from_raw_parts((rules.describe)(), (rules.describe_length)()) };
        let mut columns = Vec::new();
        for line in std::str::from_utf8(text).unwrap().lines() {
            let (name, rest) = line.split_once(':').unwrap();
            let (kind, default) = rest.split_once('=').unwrap();
            let mut column = Column::new(name, kind == "f64", default.trim().parse().unwrap());
            if let Some(old) = self.columns.iter().find(|old| old.name == name) {
                (0..BOTS).for_each(|i| column.set(i, old.get(i)));
            }
            columns.push(column);
        }
        self.columns = columns;
    }
    fn snapshot(&self) -> Vec<u8> {
        let mut head = format!("{} {BOTS}\n", self.tick);
        for c in &self.columns {
            writeln!(head, "{} {}", c.name, if c.wide { 8 } else { 4 }).unwrap();
        }
        let mut out = (head.len() as u32).to_le_bytes().to_vec();
        out.extend(head.bytes());
        self.columns.iter().for_each(|c| out.extend(c.bytes()));
        out
    }
}

#[derive(Default)]
struct Shared {
    version: u32,
    wasm: Arc<Vec<u8>>,
    snapshot: Arc<Vec<u8>>,
    browser_live: Option<(u32, Instant)>,
    browser_print: Option<(u32, u64)>,
    pages: u32,
}
type Board = Arc<(Mutex<Shared>, Condvar)>;

struct Swapped {
    at: Instant,
    marker: u32,
    snapshot: Vec<u8>,
    kept: bool,
}
enum Event {
    Swapped(Swapped),
    Print(u64),
}

fn simulate(first: Rules, swaps: mpsc::Receiver<Rules>, events: mpsc::Sender<Event>) {
    let mut rules = first;
    let mut world = World { columns: Vec::new(), tick: 0 };
    world.reshape(rules);
    let mut print_at = None;
    let mut next = Instant::now();
    loop {
        if let Ok(new) = swaps.try_recv() {
            let before: Vec<f64> = world.columns.iter().find(|c| c.name == "Body.x").map(|c| (0..BOTS).map(|i| c.get(i)).collect()).unwrap();
            rules = new;
            world.reshape(rules);
            let x = world.columns.iter().find(|c| c.name == "Body.x").expect("x survives");
            let kept = (0..BOTS).all(|i| x.get(i) == before[i]) && before.iter().any(|v| *v != 0.0);
            let snapshot = world.snapshot();
            print_at = Some(world.tick + AGREE_AFTER);
            // Safety: the lists match the module's own description.
            unsafe { (rules.tick)(world.lists().as_ptr(), BOTS, world.tick) };
            world.tick += 1;
            events.send(Event::Swapped(Swapped { at: Instant::now(), marker: (rules.marker)(), snapshot, kept })).unwrap();
        } else {
            unsafe { (rules.tick)(world.lists().as_ptr(), BOTS, world.tick) };
            world.tick += 1;
        }
        if print_at == Some(world.tick) {
            events.send(Event::Print(unsafe { (rules.print)(world.lists().as_ptr(), BOTS) })).unwrap();
        }
        next += Duration::from_micros(16_667);
        thread::sleep(next.saturating_duration_since(Instant::now()));
    }
}

fn serve(mut stream: TcpStream, board: &Board, page: &Path) -> Option<()> {
    let mut request = [0_u8; 2048];
    let length = stream.read(&mut request).ok()?;
    let text = String::from_utf8_lossy(&request[..length]).into_owned();
    let target = text.split(' ').nth(1)?.to_owned();
    let (path, query) = target.split_once('?').unwrap_or((&target, ""));
    let value = |key: &str| query.split('&').find_map(|p| p.strip_prefix(key)?.strip_prefix('='));
    let version = value("v").and_then(|v| v.parse::<u32>().ok()).unwrap_or(0);
    let (lock, wake) = &**board;
    let (kind, body) = match path {
        "/" => {
            lock.lock().unwrap().pages += 1;
            wake.notify_all();
            ("text/html", fs::read(page).ok()?)
        }
        "/wait" => {
            let ready = wake.wait_timeout_while(lock.lock().unwrap(), Duration::from_secs(20), |s| s.version <= version);
            ("text/plain", ready.unwrap().0.version.to_string().into_bytes())
        }
        "/wasm" => ("application/wasm", lock.lock().unwrap().wasm.to_vec()),
        "/state" => ("application/octet-stream", lock.lock().unwrap().snapshot.to_vec()),
        "/live" => {
            let marker = value("marker")?.parse().ok()?;
            lock.lock().unwrap().browser_live = Some((marker, Instant::now()));
            wake.notify_all();
            ("text/plain", Vec::new())
        }
        "/print" => {
            lock.lock().unwrap().browser_print = Some((version, value("print")?.parse().ok()?));
            wake.notify_all();
            ("text/plain", Vec::new())
        }
        "/problem" => {
            println!("   the page had a problem and will retry: {query}");
            ("text/plain", Vec::new())
        }
        _ => ("text/plain", Vec::new()),
    };
    let head = format!("HTTP/1.1 200 OK\r\nContent-Type: {kind}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n", body.len());
    stream.write_all(head.as_bytes()).ok()?;
    stream.write_all(&body).ok()
}

fn build(work: &Path, browser: bool) -> Result<PathBuf, String> {
    let mut command = Command::new("cargo");
    command.args(["build", "--quiet", "--offline", "--target-dir"]).current_dir(work.join("rules"));
    // Two target folders, so the two builds can run at the same time.
    let built = if browser {
        command.arg(work.join("target-browser")).args(["--target", "wasm32-unknown-unknown"]);
        work.join("target-browser/wasm32-unknown-unknown/debug/rules.wasm")
    } else {
        command.arg(work.join("target-server"));
        work.join("target-server/debug/librules.so")
    };
    let output = command.output().map_err(|e| e.to_string())?;
    if output.status.success() { Ok(built) } else { Err(String::from_utf8_lossy(&output.stderr).into_owned()) }
}

/// Rules of about 100 lines a file, so the crate has a realistic size.
fn write_filler(folder: &Path, files: usize) {
    let (mut mods, mut calls) = (String::new(), String::new());
    for f in 0..files {
        // One file in ten uses the component whose shape the edits change.
        let vitals = f % 10 == 0;
        let mut code = String::from(if vitals { "use crate::{Body, Vitals};\n\n" } else { "use crate::Body;\n\n" });
        for r in 0..5 {
            let (a, b) = (0.001 + f as f32 * 0.000_013, 0.5 + r as f32 * 0.11);
            write!(code, "#[derive(Clone, Copy, Debug, Default, PartialEq)]\nstruct State{r} {{\n    push: f32,\n    limit: f32,\n    hits: u32,\n}}\n\nfn step_{r}(state: State{r}, near: f32) -> State{r} {{\n    let push = (state.push + near * {a:?}).clamp(-{b:?}, {b:?});\n    let hits = if push.abs() > state.limit {{ state.hits + 1 }} else {{ state.hits }};\n    State{r} {{ push, hits, ..state }}\n}}\n\nfn rule_{r}(c: &mut Body, tick: u32) {{\n    let start = State{r} {{ limit: {b:?} * 0.5, ..State{r}::default() }};\n    let total = c.heading.iter().zip(c.x.iter()).map(|(h, x)| h * {a:?} + (*x as f32) * 0.0001).fold(start, step_{r});\n    if total.hits > tick % 7 {{\n        for h in c.heading.iter_mut() {{\n            *h += total.push * 0.000_01;\n        }}\n    }}\n}}\n\n").unwrap();
        }
        code.push_str(if vitals { "pub fn run(c: &mut Body, v: &mut Vitals, tick: u32) {\n    v.health[0] += 0.0;\n" } else { "pub fn run(c: &mut Body, tick: u32) {\n" });
        (0..5).for_each(|r| writeln!(code, "    rule_{r}(c, tick);").unwrap());
        code.push_str("}\n");
        fs::write(folder.join(format!("f{f}.rs")), code).unwrap();
        writeln!(mods, "mod f{f};").unwrap();
        writeln!(calls, "    if tick % 20 == {} {{ f{f}::run(b, {}tick); }}", f % 20, if vitals { "v, " } else { "" }).unwrap();
    }
    fs::write(folder.join("mod.rs"), format!("{mods}\npub fn run(b: &mut crate::Body, v: &mut crate::Vitals, tick: u32) {{\n    let _ = (&b, &v, tick);\n{calls}}}\n")).unwrap();
}

/// (kind, text to find, text to put there). They pile up, as real edits do.
const EDITS: [(&str, &str, &str); 20] = [
    ("number", "const SPEED: f32 = 4.0;", "const SPEED: f32 = 5.5;"),
    ("logic", "        // extra steps\n", "        if v.health[i] < 50.0 { b.x[i] -= 0.001; }\n        // extra steps\n"),
    ("shape: new field", "        // more fields\n", "        stamina: f32 = 1.0,\n        // more fields\n"),
    ("logic", "let speed = SPEED;", "let speed = SPEED * (0.5 + 0.5 * v.stamina[i]);"),
    ("new rule", "// more rules\n", "fn tire(v: &mut Vitals) {\n    for s in v.stamina.iter_mut() { *s = (*s - 0.002).max(0.0); }\n}\n\n// more rules\n"),
    ("logic", "    // call more rules\n", "    tire(v);\n    // call more rules\n"),
    ("number", "const TURN: f32 = 0.6;", "const TURN: f32 = 0.9;"),
    ("shape: new type", "health: f32 = 100.0,", "health: f64 = 100.0,"),
    ("logic", "        // extra steps\n", "        v.health[i] = (v.health[i] + 0.01).min(100.0);\n        // extra steps\n"),
    ("new rule", "// more rules\n", "#[derive(Clone, Copy)]\nenum Mood { Calm, Scared }\n\nfn mood(health: f64) -> Mood {\n    if health < 30.0 { Mood::Scared } else { Mood::Calm }\n}\n\n// more rules\n"),
    ("logic", "        // extra steps\n", "        if matches!(mood(v.health[i]), Mood::Scared) { b.heading[i] += 0.01; }\n        // extra steps\n"),
    ("shape: new order", "        x: f64 = 0.0,\n        z: f64 = 0.0,\n", "        z: f64 = 0.0,\n        x: f64 = 0.0,\n"),
    ("number", "(*s - 0.002)", "(*s - 0.004)"),
    ("logic", "    tire(v);\n", "    if tick % 2 == 0 { tire(v); }\n"),
    ("shape: two fields", "        // more fields\n", "        push_x: f64 = 0.0,\n        push_z: f64 = 0.0,\n        // more fields\n"),
    ("new rule", "// more rules\n", "fn push(b: &mut Body, v: &mut Vitals) {\n    for (x, push) in b.x.iter_mut().zip(v.push_x.iter_mut()) {\n        *x += *push;\n        *push *= 0.9;\n    }\n}\n\n// more rules\n"),
    ("logic", "    // call more rules\n", "    push(b, v);\n    // call more rules\n"),
    ("shape: field removed", "        push_z: f64 = 0.0,\n", ""),
    ("logic", "        // extra steps\n", "        if tick % 600 == 0 { v.push_x[i] = 0.2; }\n        // extra steps\n"),
    ("number", "const SPEED: f32 = 5.5;", "const SPEED: f32 = 3.0;"),
];

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let (work, page, result) = (PathBuf::from(&args[1]), PathBuf::from(&args[4]), &args[5]);
    let files: usize = args[2].parse().unwrap();
    let port: u16 = args[3].parse().unwrap();
    let source = work.join("rules/src/lib.rs");
    fs::create_dir_all(work.join("rules/src/filler")).unwrap();
    fs::create_dir_all(work.join("loaded")).unwrap();
    write_filler(&work.join("rules/src/filler"), files);
    let lines: usize = files * fs::read_to_string(work.join("rules/src/filler/f0.rs")).map_or(0, |t| t.lines().count());

    let start = Instant::now();
    let first = load(&build(&work, false).unwrap(), &work.join("loaded/0.so"));
    let wasm = fs::read(build(&work, true).unwrap()).unwrap();
    println!("{lines} lines of filler; first build of both {:.1} s; browser file {} KB", start.elapsed().as_secs_f32(), wasm.len() / 1024);

    let board: Board = Arc::default();
    let (swap, swaps) = mpsc::channel();
    let (sender, events) = mpsc::channel();
    thread::spawn(move || simulate(first, swaps, sender));
    let listener = TcpListener::bind(("0.0.0.0", port)).unwrap();
    let (shared, shown) = (board.clone(), page);
    thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let (shared, shown) = (shared.clone(), shown.clone());
            thread::spawn(move || serve(stream, &shared, &shown));
        }
    });
    let (lock, wake) = &*board;
    println!("waiting for a page on port {port}");
    let waited = wake.wait_timeout_while(lock.lock().unwrap(), Duration::from_secs(60), |s| s.pages == 0).unwrap();
    assert!(!waited.1.timed_out(), "no browser opened the page");
    drop(waited);
    thread::sleep(Duration::from_secs(2));

    let mut rows = Vec::new();
    for (index, (kind, find, replace)) in EDITS.iter().enumerate() {
        let number = index as u32 + 1;
        let text = fs::read_to_string(&source).unwrap();
        assert_eq!(text.matches(find).count(), 1, "edit {number} does not fit");
        let text = text.replace(find, replace).replace(&format!("EDIT: u32 = {index};"), &format!("EDIT: u32 = {number};"));
        let saved = Instant::now();
        fs::write(&source, text).unwrap();
        let (server, browser) = thread::scope(|scope| {
            let browser = scope.spawn(|| build(&work, true).map(|p| (fs::read(p).unwrap(), saved.elapsed())));
            let server = build(&work, false).map(|p| (p, saved.elapsed()));
            (server, browser.join().unwrap())
        });
        // The server does not wait for the browser's build in real use. Its time is counted separately.
        let ((path, server_built), (wasm, browser_built)) = (server.expect("server build"), browser.expect("browser build"));
        let handed = Instant::now();
        swap.send(load(&path, &work.join(format!("loaded/{number}.so")))).unwrap();
        let Event::Swapped(swapped) = events.recv().unwrap() else { panic!("out of order") };
        assert_eq!(swapped.marker, number, "the server runs an old rule");
        let server_live = server_built + swapped.at.duration_since(handed);
        {
            let mut shared = lock.lock().unwrap();
            shared.wasm = Arc::new(wasm);
            shared.snapshot = Arc::new(swapped.snapshot);
            shared.version = number;
            wake.notify_all();
        }
        let shared = wake.wait_timeout_while(lock.lock().unwrap(), Duration::from_secs(20), |s| s.browser_live.is_none_or(|l| l.0 != number)).unwrap();
        assert!(!shared.1.timed_out(), "the browser never ran edit {number}");
        let browser_live = shared.0.browser_live.unwrap().1.duration_since(saved);
        drop(shared);
        let Event::Print(server_print) = events.recv().unwrap() else { panic!("out of order") };
        let shared = wake.wait_timeout_while(lock.lock().unwrap(), Duration::from_secs(20), |s| s.browser_print.is_none_or(|p| p.0 != number)).unwrap();
        let agree = shared.0.browser_print == Some((number, server_print));
        drop(shared);
        println!("{number:2} {kind:22} server {:.2} s  browser {:.2} s  (built {:.2} / {:.2})  world kept {}  same result {agree}",
            server_live.as_secs_f32(), browser_live.as_secs_f32(), server_built.as_secs_f32(), browser_built.as_secs_f32(), swapped.kept);
        rows.push((kind, server_live.as_secs_f32(), browser_live.as_secs_f32(), swapped.kept, agree));
    }
    let mut both: Vec<f32> = rows.iter().map(|r| r.1.max(r.2)).collect();
    both.sort_by(f32::total_cmp);
    let (kept, agree) = (rows.iter().all(|r| r.3), rows.iter().all(|r| r.4));
    println!("live on both: middle {:.2} s, 19th of 20 {:.2} s, worst {:.2} s; world kept {kept}; same results {agree}", both[10], both[18], both[19]);
    let list: Vec<String> = rows.iter().map(|r| format!("{{\"edit\":\"{}\",\"server_s\":{:.3},\"browser_s\":{:.3},\"world_kept\":{},\"same_result\":{}}}", r.0, r.1, r.2, r.3, r.4)).collect();
    fs::write(result, format!("{{\"filler_lines\":{lines},\"middle_s\":{:.3},\"nineteenth_s\":{:.3},\"worst_s\":{:.3},\"world_kept\":{kept},\"same_results\":{agree},\"edits\":[\n{}\n]}}\n", both[10], both[18], both[19], list.join(",\n"))).unwrap();
}
