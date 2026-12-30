//! The engine's one command-line program. Run `cargo das` for the list.

mod archive;
mod disk;
mod drive;
mod faults;
mod feel;
mod interface;
mod layers;
mod links;
mod package;
mod play;
mod quotes;
mod review;
mod shaders;
mod since;
mod slow;
mod start;
mod tasks;
mod trust;

use std::{
    path::{Path, PathBuf},
    process::{Command, ExitCode},
    sync::OnceLock,
    time::Instant,
};

/// Cargo, by way of Mr Boxington where it is installed: <https://mr-boxington.jdx.dev>. It keeps what was compiled once for
/// every other copy of the project. It leaves alone what is built with a planted fault.
pub fn builder() -> Command {
    static NAME: OnceLock<&str> = OnceLock::new();
    let there = || Command::new("mbx").arg("--version").output().is_ok_and(|output| output.status.success());
    let mut command = Command::new(NAME.get_or_init(|| if there() { "mbx" } else { "cargo" }));
    // No words about how much time it saved between ours.
    command.env("MBX_SAVINGS", "off");
    command
}

/// Every problem says what is wrong and how to fix it.
pub type Problems = Vec<String>;

const USE: &str = "\
cargo das new sky_race                  start a new game, with rules, a picture, sound and a test that plays it
cargo das new sky_race like=valley      the same, but it begins in a green world with woods, weather and animals
cargo das play rooms 7000               build a game and run it on that port. When a file is saved, it builds again
cargo das play farreach 7000 keep       the same, and keep its world in worlds/, to go on with it next time
cargo das play lowlight 7000 worlds=4    the same with several worlds, each with its own players
cargo das play farreach 7000 near=sol,ember   one world over several servers, at ports 7000, 7001 and so on
cargo das desktop telescope              the same in a window of its own, with its server inside and no browser
cargo das desktop telescope -- --shot a.png --frames 120   without the window, for a picture and times. -- --help lists the rest
cargo das package telescope             put a game with a window into one file for people: releases/telescope-desktop
                                        --target x86_64-pc-windows-gnu for another system, --format app|dmg|zip|tar, --out folder
cargo das release rooms                  put all that a server needs to run a game into releases/rooms
cargo das worlds                         list them. To reach the second: cargo das @2 look
cargo das look | ask | edit | time | help   look at the running game and change it. DAS_PORT picks another port
cargo das shot e12                      draw the running world from four sides of e12, without a browser
cargo das shot model=path/to/a.model    draw a model from four sides. No game needs to run
cargo das shot model=a.model walk=4.5   a whole stride of one with two legs. fall=3 is how a body falls over. pack= and shape= put its Blender model on
cargo das shot ground=path/to/a.ground  draw ground from a recipe: standing, from a hill, from high up and from space
cargo das shot plants=a.ground which=1   draw what grows there: close, others of its kind, its levels, near to far
cargo das import a.pack b/model.gltf     bring in models and pictures from other programs, as one file for a game
cargo das import a.clips 'source=who, CC0' step_1=a.wav   the same for recordings
cargo das art a.pack art/crate.py         make models with Blender from short scripts, and put them into a file
cargo das art look art/crate.py          only two pictures of it, in a fraction of the time
cargo das art check a.pack               find overlapping faces that can cause Z-fighting
cargo das art check art/crate.py         which parts hang in the air, which sides are plain, and what will be soft
cargo das hear a.sounds [name]          a page to listen to sounds, and a picture of each for agents
cargo das shot materials=all    draw every material in layers, or only some: materials=hull,mossy
cargo das shot marks=all        draw every kind of mark on a wall
cargo das shot specks=all       draw sparks, dust, embers and more. time=0.4 is how long after the start
cargo das shot pack=a.pack shape=model  draw one of them: from two sides, very close, and its levels of detail
cargo das film games/x/client/films/a.film makes an MP4 with sound from a text with one step in each line
cargo das browser rooms name hold=KeyW  play it in Chrome without a window, for a picture and numbers
cargo das browser rooms name '' '' 'click; down KeyW; wait 2; look 300 0; shot hall'
                                       play it with keys and the mouse, and take pictures of the whole page
                                       how it moves, feels and sounds: 'film a 8 0.08', 'watch; ...; watched a', 'listen; ...; heard a', and a film with sound: 'record; ...; recorded a'
                                        add a command in quotes to run it first: 'edit new 50 like e27 spread=9'
                                        with DAS_PORT=7000 it visits the game that runs there, for a second player
cargo das check                         everything a change needs: rules, lints, tests, budgets
cargo das check speed                   only the budgets: how fast everything is. The machine must be quiet
cargo das check quick                   the same, but only tests of what changed since the last check that passed, committed or not, and of what uses it, and no budgets
cargo das review faster_ships            a page where a person judges a change: pictures, proof, and room for an answer.
                                        before: take the pictures before you change anything. said: what they answered
cargo das tasks                         small fixed tasks for agents, with hidden tests. prove: is each one fair?
                                        try all 'claude -p': let an agent do them, which costs what an agent costs
cargo das faults                        plant each deliberate bug and make sure a test notices. It takes hours
cargo das faults rest                   go on with a run that was stopped
cargo das faults das_math               only those of one crate, or the one fault that has this name";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let word = |index: usize, otherwise: &'static str| args.get(index).map_or(otherwise, String::as_str);
    let passed = match args.first().map(String::as_str) {
        Some("check") => match word(1, "") {
            "" => check(false),
            "quick" => check(true),
            "speed" => match budgets() {
                Some(passed) => passed,
                None => {
                    println!("NOT DONE: run it again when the machine is quiet");
                    false
                }
            },
            other => {
                done(Err(format!("there is no check {other}. There is check, check quick and check speed")))
            }
        },
        Some("faults") => report("planted faults", faults::check(&root(), args.get(1).map(String::as_str))),
        Some("play") => {
            let port =
                word(2, "7000").parse().map_err(|_| "the second word is a port, such as 7000".to_owned());
            done(port.and_then(|port| play::play(&root(), word(1, "rooms"), port, word(3, ""))))
        }
        Some("desktop") => done(play::desktop(&root(), word(1, ""), args.get(2..).unwrap_or_default())),
        Some("package") => done(package::package(&root(), &args[1..])),
        Some("release") => done(play::release(&root(), word(1, ""))),
        Some("browser") => done(play::browser(
            &root(),
            word(1, "rooms"),
            word(2, "browser"),
            [word(3, ""), word(4, ""), word(5, "")],
        )),
        Some("film") => done(play::film(&root(), word(1, ""))),
        // Not for people: "browser" starts it, to clean up after itself.
        Some("watch-browser") => done(play::watch(&root(), [word(1, ""), word(2, ""), word(3, "")])),
        Some("new") => done(start::new_game(&root(), word(1, ""), word(2, ""))),
        Some("help") => {
            println!("{USE}\n\nWhat a running game answers to:");
            if play::command(port(), "help").is_err() {
                println!(
                    "Start a game to see this, or set DAS_PORT if it runs on another port than {}.",
                    port()
                );
            }
            true
        }
        Some("look" | "ask" | "edit" | "time" | "cost" | "stop" | "worlds") => {
            done(play::command(port(), &args.join(" ")))
        }
        Some(world) if world.starts_with('@') => done(play::command(port(), &args.join(" "))),
        Some("shot") => done(play::shot(&root(), port(), &args[1..])),
        Some("import") => done(play::import(&root(), &args[1..])),
        Some("hear") => done(play::hear(&root(), &args[1..])),
        Some("review") => done(review::review(&root(), word(1, ""), word(2, ""))),
        Some("tasks") => done(tasks::tasks(&root(), word(1, ""), word(2, ""), word(3, ""))),
        Some("art") => done(play::art(&root(), &args[1..])),
        _ => {
            println!("{USE}");
            return ExitCode::SUCCESS;
        }
    };
    if passed { ExitCode::SUCCESS } else { ExitCode::FAILURE }
}

/// Where the running game listens.
fn port() -> u16 {
    std::env::var("DAS_PORT").ok().and_then(|port| port.parse().ok()).unwrap_or(7000)
}

pub fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().expect("xtask sits in the project").to_path_buf()
}

fn done(result: Result<(), String>) -> bool {
    if let Err(problem) = &result {
        eprintln!("FAILED: {problem}");
    }
    result.is_ok()
}

/// How many cores a check may use. Somebody works on this computer too. `DAS_CORES` sets another number.
const CORES: usize = 4;

/// Keeps this program and all that it starts on a few cores, or lets it have every core again.
fn keep_to(cores: Option<usize>) {
    let last = cores.map_or(4095, |cores| cores.max(1) - 1);
    let me = std::process::id().to_string();
    let kept = Command::new("taskset").args(["-a", "-c", "-p", &format!("0-{last}"), &me]).output();
    if !kept.is_ok_and(|output| output.status.success()) {
        println!(
            "        `taskset` did not work, so this may use every core. It is in the package util-linux"
        );
    }
}

fn check(quick: bool) -> bool {
    let cores = std::env::var("DAS_CORES").ok().and_then(|cores| cores.parse().ok()).unwrap_or(CORES);
    keep_to(Some(cores));
    println!("        on {cores} cores. DAS_CORES=8 would use 8");
    let root = root();
    // Quick rules first. All of them run, so one pass shows every problem.
    let mut passed = report("layers", layers::check(&root));
    passed &= report("trust files", trust::check(&root));
    passed &= report("document links", links::check(&root));
    passed &= report("shaders", shaders::check(&root));
    passed &= report("code in guides", quotes::check(&root));
    passed &= report("interfaces", interface::check(&root));
    // Before the tests, so that what somebody saves meanwhile counts as changed the next time.
    let state = since::State::now(&root);
    passed &= cargo("format", &["fmt", "--all", "--check"], "run: cargo fmt --all");
    passed &= cargo(
        "lints",
        &["clippy", "--quiet", "--workspace", "--all-targets", "--", "-D", "warnings"],
        "fix the lints above",
    );
    // What only runs in a browser is not in the build above.
    passed &= cargo(
        "lints for the browser",
        &[
            "clippy",
            "--quiet",
            "-p",
            "das_client",
            "--target",
            "wasm32-unknown-unknown",
            "--",
            "-D",
            "warnings",
        ],
        "fix the lints above",
    );
    if quick {
        // Pictures in tests are drawn by the processor. This leaves the rest of it to others.
        let few = [
            ("LP_NUM_THREADS", "2"),
            ("RUST_TEST_THREADS", "2"),
            ("CARGO_BUILD_JOBS", "4"),
            // Fast builds let numbers run over in silence. The full check would find that, but much later.
            ("CARGO_PROFILE_RELEASE_OVERFLOW_CHECKS", "true"),
        ];
        let (files, since) = state.changed(&root);
        let changed: std::collections::BTreeSet<_> =
            files.iter().filter_map(|file| crate_of(&root, file)).collect();
        let changed: Vec<_> = changed.into_iter().collect();
        let mut args = vec!["test", "--quiet", "--release", "--no-fail-fast"];
        args.extend(changed.iter().flat_map(|name| ["-p", name.as_str()]));
        let names =
            if changed.is_empty() { "no crate, so no tests run".to_owned() } else { changed.join(", ") };
        println!("        changed {since}: {names}");
        // What uses them can break without a change of its own.
        let users = users_of(&root, &changed);
        args.extend(users.iter().flat_map(|name| ["-p", name.as_str()]));
        println!("        and what is built on them: {}", users.join(", "));
        passed &=
            changed.is_empty() || cargo_with(&few, "tests of these", &args, "see the failing test above");
        if passed {
            state.passed(&root);
        }
        println!(
            "{}",
            if passed {
                "ok: quick check. Games and crates further away were not tested, and no budget was measured"
            } else {
                "FAILED: see above"
            }
        );
        return passed;
    }
    passed &= cargo_with(
        // What makes the next build faster takes 3 GB.
        &[("CARGO_INCREMENTAL", "0")],
        "tests",
        &["test", "--quiet", "--workspace", "--no-fail-fast"],
        "see the failing test above",
    );
    if passed {
        state.passed(&root);
    }
    let measured = budgets();
    passed &= measured != Some(false);
    passed &= report("disk use", disk::check(&root));
    println!(
        "{}",
        match (passed, measured) {
            (false, _) => "FAILED: see above",
            (true, None) =>
                "NOT DONE: all that ran passed, but no budget was measured. Run it again when the machine is quiet",
            (true, _) => "ok: all checks passed",
        }
    );
    passed
}

/// Timing means nothing while something else is using the machine. So wait for a quiet moment, and if
/// there is none, say that nothing was measured. That is not the same as passing.
/// `None` if there was no quiet moment.
fn budgets() -> Option<bool> {
    // One that fails must not hide the others.
    let args = ["test", "--quiet", "--release", "--workspace", "--no-fail-fast", "--", "--ignored", "budget"];
    // Build first, so that our own compiling does not disturb the measurement.
    let build = ["test", "--quiet", "--release", "--workspace", "--no-run"];
    if !cargo("budgets build", &build, "fix the errors above") {
        return Some(false);
    }
    // Budgets are for the whole computer.
    keep_to(None);
    let mut last = 0.0;
    for _ in 0..12 {
        let before = busy();
        if before < 0.2 {
            let output = builder().args(args).current_dir(root()).output().expect("cargo runs");
            if output.status.success() {
                println!("ok      budgets");
                return Some(true);
            }
            // Only believe a failure if the machine was still quiet afterwards.
            if busy() < 0.2 {
                return Some(cargo("budgets", &args, "make it faster, or ask before changing a budget"));
            }
        }
        last = before;
        std::thread::sleep(std::time::Duration::from_secs(5));
    }
    println!(
        "SKIPPED budgets: other programs kept {:.0}% of this machine busy. Nothing was measured",
        last * 100.0
    );
    None
}

/// How much of the processor is in use, from 0 to 1, over a third of a second.
fn busy() -> f64 {
    let read = || {
        let text = std::fs::read_to_string("/proc/stat").unwrap_or_default();
        let line = text.lines().next().unwrap_or_default().to_owned();
        let numbers: Vec<f64> = line.split_whitespace().skip(1).filter_map(|n| n.parse().ok()).collect();
        (numbers.iter().sum::<f64>(), numbers.get(3).copied().unwrap_or(0.0))
    };
    let (all, idle) = read();
    std::thread::sleep(std::time::Duration::from_millis(333));
    let (all_after, idle_after) = read();
    let total = all_after - all;
    if total > 0.0 { 1.0 - (idle_after - idle) / total } else { 0.0 }
}

fn report(name: &str, problems: Problems) -> bool {
    if problems.is_empty() {
        println!("ok      {name}");
    }
    for problem in &problems {
        println!("FAILED  {name}: {problem}");
    }
    problems.is_empty()
}

/// The crates and parts, but not the games, that use one of these directly.
fn users_of(root: &Path, changed: &[String]) -> Vec<String> {
    let mut out = std::collections::BTreeSet::new();
    for folder in ["crates", "parts"] {
        let all = std::fs::read_dir(root.join(folder)).into_iter().flatten().flatten();
        for manifest in all.map(|entry| entry.path().join("Cargo.toml")) {
            let Ok(text) = std::fs::read_to_string(&manifest) else { continue };
            let uses = |name: &String| {
                text.lines().any(|line| {
                    line.strip_prefix(name.as_str()).is_some_and(|rest| rest.starts_with(['.', ' ', '=']))
                })
            };
            let name = text.lines().find_map(|line| line.strip_prefix("name = "));
            let name = name.map(|name| name.trim_matches('"').to_owned());
            out.extend(name.filter(|name| !changed.contains(name) && changed.iter().any(uses)));
        }
    }
    out.into_iter().collect()
}

/// The crate of the project's workspace that a file belongs to.
fn crate_of(root: &Path, file: &str) -> Option<String> {
    let path = root.join(file);
    let folder = path.ancestors().skip(1).take_while(|folder| *folder != root);
    let manifest = folder.map(|folder| folder.join("Cargo.toml")).find(|file| file.exists())?;
    let text = std::fs::read_to_string(manifest).ok()?;
    // An experiment with a workspace of its own is unknown to the rest, so nothing here can test it.
    if text.lines().any(|line| line == "[workspace]") {
        return None;
    }
    let name = text.lines().find_map(|line| line.strip_prefix("name = "))?;
    Some(name.trim_matches('"').to_owned())
}

fn cargo(name: &str, args: &[&str], fix: &str) -> bool {
    cargo_with(&[], name, args, fix)
}

fn cargo_with(settings: &[(&str, &str)], name: &str, args: &[&str], fix: &str) -> bool {
    let start = Instant::now();
    let output =
        builder().envs(settings.iter().copied()).args(args).current_dir(root()).output().expect("cargo runs");
    if output.status.success() {
        println!("ok      {name} ({:.1} s)", start.elapsed().as_secs_f32());
        return true;
    }
    print!("{}", String::from_utf8_lossy(&output.stdout));
    eprint!("{}", String::from_utf8_lossy(&output.stderr));
    println!("FAILED  {name}: {fix}");
    false
}
