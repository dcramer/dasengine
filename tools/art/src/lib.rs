//! Makes models with Blender, from short scripts or from its own files.
//!
//! ```text
//! cargo das art look games/mine/client/art/crate.py                   two pictures, in seconds
//! cargo das art check games/mine/client/art/*.py                     what hangs in the air, and what is too plain
//! cargo das art games/mine/client/assets/props.pack games/mine/client/art/*.py
//! cargo das art games/mine/client/assets/arms.pack pixels.arms=1500 games/mine/client/art/arms.py    for a close look
//! ```
//!
//! What a script can say is in `tools/art/blender/das_art.py`. Everything else, such as `most=` and `solid=`, goes on to
//! `cargo das import`. A script that did not change is not made again.

use std::{
    collections::hash_map::DefaultHasher,
    env, fs,
    hash::{Hash as _, Hasher as _},
    path::{Path, PathBuf},
    process::Command,
};

/// The library that scripts use, and what starts them.
const LIBRARY: [(&str, &str); 5] = [
    ("das_art.py", include_str!("../blender/das_art.py")),
    ("das_people.py", include_str!("../blender/das_people.py")),
    ("das_growth.py", include_str!("../blender/das_growth.py")),
    ("das_gear.py", include_str!("../blender/das_gear.py")),
    ("run.py", include_str!("../blender/run.py")),
];

/// More of the library, which only the scripts that name it use. So nothing else is made again when one of these changes.
const MORE: [(&str, &str); 4] = [
    ("das_works.py", include_str!("../blender/das_works.py")),
    ("das_armour.py", include_str!("../blender/das_armour.py")),
    ("das_insects.py", include_str!("../blender/das_insects.py")),
    ("das_stores.py", include_str!("../blender/das_stores.py")),
];

/// Looks at the parts of a model instead of painting them.
const CHECK: &str = include_str!("../blender/check.py");

/// What Blender is to do.
#[derive(Clone, Copy, PartialEq)]
enum Task {
    Make,
    Look,
    Check,
}

/// Does what the words after `cargo das art` say.
pub fn make(words: &[String]) -> Result<(), String> {
    let use_it = "say what to make: cargo das art games/NAME/client/assets/props.pack games/NAME/client/art/crate.py, or cargo das art look games/NAME/client/art/crate.py";
    let (first, rest) = words.split_first().filter(|(_, rest)| !rest.is_empty()).ok_or(use_it)?;
    let is_art = |word: &str| [".py", ".blend"].iter().any(|end| word.ends_with(end));
    if !rest.iter().any(|word| is_art(word)) {
        return Err(use_it.to_owned());
    }
    let task = match first.as_str() {
        "look" => Task::Look,
        "check" => Task::Check,
        pack if pack.ends_with(".pack") => Task::Make,
        _ => {
            return Err(format!(
                "{first} should be a file that ends in .pack, or the word look, or the word check"
            ));
        }
    };
    let blender = find()?;
    // Enough for whatever nobody holds right before their eyes.
    let mut import = vec![first.clone(), "pixels=700".to_owned()];
    for word in rest {
        if !is_art(word) {
            import.push(word.clone());
            continue;
        }
        for made in run(&blender, Path::new(word), task)? {
            let name = made.file_stem().and_then(|name| name.to_str()).unwrap_or("model").to_owned();
            if task == Task::Look {
                println!("{}", made.display());
            } else if task == Task::Make {
                import.push(format!("{name}={}", made.display()));
            }
        }
    }
    if task == Task::Make { das_import::import(&import) } else { Ok(()) }
}

/// Where Blender is.
fn find() -> Result<PathBuf, String> {
    let named = env::var_os("DAS_BLENDER").map(PathBuf::from);
    let known = env::var_os("PATH").map(|all| env::split_paths(&all).collect::<Vec<_>>()).unwrap_or_default();
    let home = env::var_os("HOME").map(|home| Path::new(&home).join(".local/bin"));
    let all = named.into_iter().chain(known.into_iter().chain(home).map(|folder| folder.join("blender")));
    all.into_iter().find(|path| path.is_file()).ok_or_else(|| {
        "Blender is not here. Take version 5.2 from https://download.blender.org/release/Blender5.2/, check its .sha256, and put it in the PATH. Or say where it is with DAS_BLENDER=/path/to/blender".to_owned()
    })
}

/// The files beside a script that it may use: those whose names begin with `_`. Python puts a folder with such a name there, and
/// takes it away again, which must not make every model anew.
fn shared(script: &Path) -> Vec<PathBuf> {
    let beside = script.parent().and_then(|folder| fs::read_dir(folder).ok());
    let mut all: Vec<PathBuf> = beside.into_iter().flatten().flatten().map(|entry| entry.path()).collect();
    all.retain(|path| {
        path.is_file() && path.file_name().is_some_and(|name| name.to_string_lossy().starts_with('_'))
    });
    all.sort();
    all
}

/// Makes what one script or file describes, and gives the files that came out.
fn run(blender: &Path, script: &Path, task: Task) -> Result<Vec<PathBuf>, String> {
    let source = fs::read(script).map_err(|error| format!("{}: {error}", script.display()))?;
    let mut hash = DefaultHasher::new();
    (LIBRARY, &source, task == Task::Look).hash(&mut hash);
    let text = String::from_utf8_lossy(&source);
    let named = |(name, _): &&(&str, &str)| text.contains(name.trim_end_matches(".py"));
    MORE.iter().filter(named).for_each(|more| more.hash(&mut hash));
    if task == Task::Check {
        CHECK.hash(&mut hash);
    }
    for other in shared(script) {
        fs::read(other).unwrap_or_default().hash(&mut hash);
    }
    let folder = PathBuf::from("target/art").join(format!("{:016x}", hash.finish()));
    let end = match task {
        Task::Look => "png",
        Task::Make => "glb",
        Task::Check => "txt",
    };
    let found = || -> Vec<PathBuf> {
        let mut all: Vec<PathBuf> =
            fs::read_dir(&folder).into_iter().flatten().flatten().map(|entry| entry.path()).collect();
        all.retain(|path| path.extension().is_some_and(|own| own == end));
        all.sort();
        all
    };
    if folder.join("done").is_file() && !found().is_empty() {
        if task == Task::Check {
            found().iter().for_each(|said| print!("{}", fs::read_to_string(said).unwrap_or_default()));
        } else {
            println!("{}: as before", script.display());
        }
        return Ok(found());
    }
    let wrong = |error: std::io::Error| format!("{}: {error}", folder.display());
    let _ = fs::remove_dir_all(&folder);
    let library = folder.join("library");
    fs::create_dir_all(&library).map_err(wrong)?;
    for (name, text) in LIBRARY.into_iter().chain(MORE).chain([("check.py", CHECK)]) {
        fs::write(library.join(name), text).map_err(wrong)?;
    }
    let mut program = Command::new(blender);
    program.args(["--background", "--factory-startup", "--python-exit-code", "3"]);
    if task == Task::Check {
        program.arg("--python").arg(library.join("check.py"));
    }
    program.arg("--python").arg(library.join("run.py")).arg("--").arg(script);
    program
        .env("DAS_ART_OUT", fs::canonicalize(&folder).map_err(wrong)?)
        .env("DAS_ART_QUICK", if task == Task::Look { "1" } else { "0" });
    let output = program.output().map_err(|error| format!("{}: {error}", blender.display()))?;
    let text =
        String::from_utf8_lossy(&output.stdout).into_owned() + &String::from_utf8_lossy(&output.stderr);
    let _ = fs::write(folder.join("log.txt"), &text);
    text.lines().filter_map(|line| line.strip_prefix("ART ")).for_each(|line| println!("{line}"));
    if let Some(problem) = text.lines().find_map(|line| line.strip_prefix("FAILED ")) {
        return Err(problem.to_owned());
    }
    if !output.status.success() || found().is_empty() {
        return Err(format!(
            "Blender stopped before {} was done. What it said is in {}",
            script.display(),
            folder.join("log.txt").display()
        ));
    }
    fs::write(folder.join("done"), "").map_err(wrong)?;
    Ok(found())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_python_leaves_behind_makes_no_model_anew() {
        let folder = env::temp_dir().join(format!("das-art-shared-{}", std::process::id()));
        fs::create_dir_all(folder.join("__pycache__")).unwrap();
        for name in ["a.py", "b.py", "_paints.py"] {
            fs::write(folder.join(name), "").unwrap();
        }
        let found = shared(&folder.join("a.py"));
        fs::remove_dir_all(&folder).unwrap();
        assert_eq!(found, [folder.join("_paints.py")]);
    }
}
