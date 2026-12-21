//! A test that cannot fail proves nothing. Each planted fault is a deliberate bug, written as
//! `#[cfg(fault = "name")]`. For each one, some test in the same crate must fail.

use crate::{Problems, links};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    io::{BufRead, BufReader},
    path::Path,
    process::{Command, ExitStatus, Stdio},
};

/// Seconds. A test that never ends with a fault planted is no use, because nobody learns what is wrong.
const LONGEST: &str = "300";

/// Which test noticed each fault the last time. It is tried first, which saves hours. If it is wrong or gone, all tests run.
const KNOWN: &str = "xtask/noticed.txt";

/// What this run has been through, so that one that was stopped can go on.
const DONE: &str = "target/faults-done.txt";

/// `rest` goes on with a run that was stopped, and leaves out what that one was through. That says nothing about changes made
/// since then. Any other word plants only the faults of the crate with this name, or the one fault that is called so.
pub fn check(root: &Path, word: Option<&str>) -> Problems {
    let rest = word == Some("rest");
    let only = word.filter(|_| !rest);
    let mut problems = Problems::new();
    let mut done =
        if word.is_some() { fs::read_to_string(root.join(DONE)).unwrap_or_default() } else { String::new() };
    if rest {
        println!("        going on after {} that were noticed before", done.lines().count());
    }
    let text = fs::read_to_string(root.join(KNOWN)).unwrap_or_default();
    let mut known: BTreeMap<String, String> =
        text.lines().filter_map(|line| line.split_once(": ")).map(|(a, b)| (a.into(), b.into())).collect();
    let mut planted = 0;
    let mut real = BTreeSet::new();
    for folder in ["crates", "parts"] {
        for entry in fs::read_dir(root.join(folder)).into_iter().flatten().flatten() {
            let name = format!("das_{}", entry.file_name().to_string_lossy());
            for fault in names(&entry.path()) {
                real.insert(format!("{name} {fault}"));
                if only.is_some_and(|only| only != name && only != fault) {
                    continue;
                }
                planted += 1;
                let key = format!("{name} {fault}");
                if rest && done.lines().any(|line| line == key) {
                    continue;
                }
                match plant(root, &name, &fault, known.get(&key).map(String::as_str)) {
                    Outcome::Noticed(test) => {
                        println!("        {name}: {fault} was noticed by {test}");
                        let first = test.split(", ").next().unwrap_or_default().to_owned();
                        done.push_str(&format!("{key}\n"));
                        if let Err(error) = fs::write(root.join(DONE), &done) {
                            problems.push(format!("cannot write {DONE}: {error}"));
                        }
                        known.insert(key, first);
                        // At once, so that a run that is stopped was not for nothing.
                        save(root, &known, &mut problems);
                    }
                    Outcome::Missed => problems.push(format!(
                        "{name}: all tests still pass with {fault} planted. Write a test that fails"
                    )),
                    Outcome::NeverEnds => problems.push(format!(
                        "{name}: a test never ends with {fault} planted. Give its loops a limit"
                    )),
                    Outcome::DoesNotBuild(why) => {
                        problems.push(format!("{name}: {fault} does not build, so it proves nothing\n{why}"));
                    }
                }
            }
        }
    }
    known.retain(|fault, _| real.contains(fault));
    save(root, &known, &mut problems);
    if planted == 0 {
        problems.push(match only {
            Some(only) => format!("{only} is no planted fault, and no crate that has some. `grep -r 'fault = ' crates parts` shows all of them"),
            None => "no planted faults were found. Every engine crate needs some".to_owned(),
        });
    }
    problems
}

/// Whether a test notices one of them.
pub fn is_noticed(root: &Path, package: &str, fault: &str, known: &str) -> bool {
    matches!(plant(root, package, fault, Some(known)), Outcome::Noticed(_))
}

fn save(root: &Path, known: &BTreeMap<String, String>, problems: &mut Problems) {
    let lines: String = known.iter().map(|(fault, test)| format!("{fault}: {test}\n")).collect();
    if let Err(error) = fs::write(root.join(KNOWN), lines) {
        problems.push(format!("cannot write {KNOWN}: {error}"));
    }
}

enum Outcome {
    Noticed(String),
    Missed,
    NeverEnds,
    DoesNotBuild(String),
}

fn names(folder: &Path) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    for file in links::files(&folder.join("src"), "rs") {
        let text = fs::read_to_string(file).unwrap_or_default();
        found.extend(
            text.split("fault = \"").skip(1).filter_map(|rest| rest.split('"').next()).map(str::to_owned),
        );
    }
    found
}

fn plant(root: &Path, package: &str, fault: &str, known: Option<&str>) -> Outcome {
    // Only our own crates are built with the fault. `RUSTFLAGS` would build every outside library again too.
    let folder = root.join("target/faults");
    let compiler = folder.join(format!("with-{fault}"));
    if let Err(error) = write_compiler(&compiler, fault) {
        return Outcome::DoesNotBuild(format!("{}: {error}", compiler.display()));
    }
    let outcome = try_out(root, package, &compiler, known);
    // Nothing else can use what was built with this fault.
    let _ = fs::remove_file(&compiler);
    for built in fs::read_dir(folder.join("debug/build")).into_iter().flatten().flatten() {
        if built.file_name().to_string_lossy().starts_with("das_") {
            let _ = fs::remove_dir_all(built.path());
        }
    }
    outcome
}

/// A small program that cargo starts in place of the compiler.
fn write_compiler(path: &Path, fault: &str) -> std::io::Result<()> {
    fs::create_dir_all(path.parent().unwrap_or(path))?;
    fs::write(path, format!("#!/bin/sh\nexec \"$@\" --cfg 'fault=\"{fault}\"'\n"))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(0o755))?;
    }
    Ok(())
}

fn try_out(root: &Path, package: &str, compiler: &Path, known: Option<&str>) -> Outcome {
    let test = |extra: &[&str]| {
        // `timeout` also ends the programs that cargo starts, when its time is over or when it is told to.
        let mut command = Command::new("timeout");
        command
            .args([LONGEST, "cargo", "test", "--package", package, "--target-dir", "target/faults"])
            .args(extra)
            .env("RUSTC_WORKSPACE_WRAPPER", compiler)
            .env("CARGO_INCREMENTAL", "0")
            .current_dir(root);
        command
    };
    let built = test(&["--no-run"]).output().expect("cargo runs");
    if !built.status.success() {
        return Outcome::DoesNotBuild(String::from_utf8_lossy(&built.stderr).into_owned());
    }
    if let Some(known) = known
        && let (Some(name), _) = first_failure(test(&["--no-fail-fast", "--", "--exact", known]))
    {
        return Outcome::Noticed(name);
    }
    match first_failure(test(&["--no-fail-fast"])) {
        (Some(name), _) => Outcome::Noticed(name),
        (None, status) if status.success() => Outcome::Missed,
        (None, status) if status.code() == Some(124) => Outcome::NeverEnds,
        (None, _) => Outcome::Noticed("a program that ended before its tests did".to_owned()),
    }
}

/// Runs tests until one of them fails. The others could only say the same.
fn first_failure(mut command: Command) -> (Option<String>, ExitStatus) {
    let mut run = command.stdout(Stdio::piped()).stderr(Stdio::null()).spawn().expect("cargo runs");
    let lines = BufReader::new(run.stdout.take().expect("it is piped")).lines();
    let mut names = lines.map_while(Result::ok).filter_map(|line| {
        // Something that a test prints may stand before it.
        let (_, rest) = line.split_once("test ")?;
        rest.strip_suffix(" ... FAILED").map(str::to_owned)
    });
    let failed = names.next();
    if failed.is_some() {
        let _ = Command::new("kill").arg(run.id().to_string()).status();
    }
    // Read to the end, or the program could wait forever to be heard.
    names.for_each(drop);
    (failed, run.wait().expect("it was started"))
}
