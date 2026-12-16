//! The engine's one command-line program. Run `cargo das` for the list.

mod disk;
mod faults;
mod layers;
mod links;
mod play;
mod quotes;
mod start;
mod trust;

use std::{
    path::{Path, PathBuf},
    process::{Command, ExitCode},
    time::Instant,
};

/// Every problem says what is wrong and how to fix it.
pub type Problems = Vec<String>;

const USE: &str = "\
cargo das new sky_race                  start a new game, with rules, a picture, sound and a test that plays it
cargo das play rooms 7000               build a game and run it on that port. When a file is saved, it builds again
cargo das play farreach 7000 keep       the same, and keep its world in worlds/, to go on with it next time
cargo das play lowlight 7000 worlds=4    the same with several worlds, each with its own players
cargo das play farreach 7000 near=sol,ember   one world over several servers, at ports 7000, 7001 and so on
cargo das release rooms                  put all that a server needs to run a game into releases/rooms
cargo das worlds                         list them. To reach the second: cargo das @2 look
cargo das look | edit | time | help     look at the running game and change it. DAS_PORT picks another port
cargo das shot e12                      draw the running world from four sides of e12, without a browser
cargo das shot model=path/to/a.model    draw a model from four sides. No game needs to run
cargo das shot ground=path/to/a.ground  draw ground from a recipe: standing, from a hill, from high up and from space
cargo das shot plants=a.ground which=1   draw what grows there: close, others of its kind, its levels, near to far
cargo das import a.pack b/model.gltf     bring in models and pictures from other programs, as one file for a game
cargo das shot pack=a.pack shape=model  draw one of them: from two sides, very close, and its levels of detail
cargo das browser rooms name hold=KeyW  play it in Chrome without a window, for a picture and numbers
cargo das browser rooms name '' '' 'click; down KeyW; wait 2; look 300 0; shot hall'
                                       play it with keys and the mouse, and take pictures of the whole page
                                        add a command in quotes to run it first: 'edit new 50 like e27 spread=9'
                                        with DAS_PORT=7000 it visits the game that runs there, for a second player
cargo das check                         everything a change needs: rules, lints, tests, budgets
cargo das faults                        plant each deliberate bug and make sure a test notices";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let word = |index: usize, otherwise: &'static str| args.get(index).map_or(otherwise, String::as_str);
    let passed = match args.first().map(String::as_str) {
        Some("check") => check(),
        Some("faults") => report("planted faults", faults::check(&root())),
        Some("play") => {
            let port =
                word(2, "7000").parse().map_err(|_| "the second word is a port, such as 7000".to_owned());
            done(port.and_then(|port| play::play(&root(), word(1, "rooms"), port, word(3, ""))))
        }
        Some("release") => done(play::release(&root(), word(1, ""))),
        Some("browser") => done(play::browser(
            &root(),
            word(1, "rooms"),
            word(2, "browser"),
            [word(3, ""), word(4, ""), word(5, "")],
        )),
        Some("new") => done(start::new_game(&root(), word(1, ""))),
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
        Some("look" | "edit" | "time" | "cost" | "stop" | "worlds") => {
            done(play::command(port(), &args.join(" ")))
        }
        Some(world) if world.starts_with('@') => done(play::command(port(), &args.join(" "))),
        Some("shot") => done(play::shot(&root(), port(), &args[1..])),
        Some("import") => done(play::import(&root(), &args[1..])),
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

fn check() -> bool {
    let root = root();
    // Quick rules first. All of them run, so one pass shows every problem.
    let mut passed = report("layers", layers::check(&root));
    passed &= report("trust files", trust::check(&root));
    passed &= report("document links", links::check(&root));
    passed &= report("code in guides", quotes::check(&root));
    passed &= cargo("format", &["fmt", "--all", "--check"], "run: cargo fmt --all");
    passed &= cargo(
        "lints",
        &["clippy", "--quiet", "--workspace", "--all-targets", "--", "-D", "warnings"],
        "fix the lints above",
    );
    passed &=
        cargo("tests", &["test", "--quiet", "--workspace", "--no-fail-fast"], "see the failing test above");
    passed &= budgets();
    passed &= report("disk use", disk::check(&root));
    println!("{}", if passed { "ok: all checks passed" } else { "FAILED: see above" });
    passed
}

/// Timing means nothing while something else is using the machine. So wait for a quiet moment, and if
/// there is none, say that nothing was measured. That is not the same as passing.
fn budgets() -> bool {
    let args = ["test", "--quiet", "--release", "--workspace", "--", "--ignored", "budget"];
    // Build first, so that our own compiling does not disturb the measurement.
    let build = ["test", "--quiet", "--release", "--workspace", "--no-run"];
    if !cargo("budgets build", &build, "fix the errors above") {
        return false;
    }
    let mut last = 0.0;
    for _ in 0..12 {
        let before = busy();
        if before < 0.2 {
            let output = Command::new("cargo").args(args).current_dir(root()).output().expect("cargo runs");
            if output.status.success() {
                println!("ok      budgets");
                return true;
            }
            // Only believe a failure if the machine was still quiet afterwards.
            if busy() < 0.2 {
                return cargo("budgets", &args, "make it faster, or ask before changing a budget");
            }
        }
        last = before;
        std::thread::sleep(std::time::Duration::from_secs(5));
    }
    println!(
        "SKIPPED budgets: other programs kept {:.0}% of this machine busy. Nothing was measured",
        last * 100.0
    );
    true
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

fn cargo(name: &str, args: &[&str], fix: &str) -> bool {
    let start = Instant::now();
    let output = Command::new("cargo").args(args).current_dir(root()).output().expect("cargo runs");
    if output.status.success() {
        println!("ok      {name} ({:.1} s)", start.elapsed().as_secs_f32());
        return true;
    }
    print!("{}", String::from_utf8_lossy(&output.stdout));
    eprint!("{}", String::from_utf8_lossy(&output.stderr));
    println!("FAILED  {name}: {fix}");
    false
}
