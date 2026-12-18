//! What somebody sees who uses it wrongly, and one real model. Blender itself is not part of the project.

use std::{fs, path::PathBuf, process::Command};

fn run(words: &[&str], blender: Option<&str>) -> (bool, String) {
    let mut program = Command::new(env!("CARGO_BIN_EXE_das_art"));
    program.args(words).current_dir(env!("CARGO_TARGET_TMPDIR"));
    if let Some(path) = blender {
        program.env("DAS_BLENDER", path).env("PATH", "").env("HOME", "/nowhere");
    }
    let output = program.output().unwrap();
    let text = [output.stdout, output.stderr].concat();
    (output.status.success(), String::from_utf8(text).unwrap())
}

fn script(name: &str, text: &str) -> String {
    let path = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    fs::write(&path, text).unwrap();
    path.to_str().unwrap().to_owned()
}

#[test]
fn mistakes_are_explained() {
    for words in [&[][..], &["a.pack"], &["a.pack", "most=400"], &["look"]] {
        let (fine, text) = run(words, None);
        assert!(!fine && text.contains("say what to make: cargo das art"), "{words:?}: {text}");
    }
    let (_, text) = run(&["a.glb", "a.py"], None);
    assert!(text.contains("a.glb should be a file that ends in .pack"), "{text}");
    let (_, text) = run(&["a.pack", "a.py"], Some("/nowhere/blender"));
    assert!(
        text.contains("Blender is not here. Take version 5.2 from https://download.blender.org"),
        "{text}"
    );
}

#[test]
#[ignore = "needs Blender and half a minute"]
fn a_script_becomes_a_model_that_a_game_can_load() {
    let box_ = "from das_art import *\nwith asset(\"box\", triangles=400):\n    b = box((2, 1, 0.5), at=(0, 0.5, 0), stuff=paint((0.8, 0.1, 0.1)))\n    bolts([(0, 0.5, -0.25)], (0, 0, -1), on=b)\n";
    let (fine, text) = run(&["box.pack", &script("box.py", box_)], None);
    assert!(fine && text.contains("box: 2.00 by 1.00 by 0.50 m"), "{text}");
    // Panels, slats and guards stay within a cabinet, but for the little that a guard stands out.
    let cabinet = "from das_art import *\nwith asset(\"cabinet\", triangles=3000):\n    b = box((1, 2, 0.5), at=(0, 1, 0), stuff=paint((0.5, 0.5, 0.5)))\n    for way, at in (((0, 0, 1), (0, 1, 0.25)), ((1, 0, 0), (0.5, 1, 0))):\n        recess(b, way, at, 0.4, 1.2, stuff=paint((0.2, 0.2, 0.2)))\n        louvres(at, way, 0.3, 5, stuff=paint((0.2, 0.2, 0.2)))\n    for x in (-0.5, 0.5):\n        corner((x, 2, 0.25), 0.1, stuff=paint((0.2, 0.2, 0.2)))\n";
    let (fine, text) = run(&["cabinet.pack", &script("cabinet.py", cabinet)], None);
    assert!(fine && text.contains("cabinet: 1.0"), "{text}");
    // A second time nothing has to be made.
    let (fine, text) = run(&["box.pack", &script("box.py", box_)], None);
    assert!(fine && text.contains("as before"), "{text}");
    // Mistakes name the line of the script.
    let wrong = "from das_art import *\nwith asset(\"box\"):\n    box((1, 1))\n";
    let (fine, text) = run(&["box.pack", &script("wrong.py", wrong)], None);
    assert!(!fine && text.contains("wrong.py:3: "), "{text}");
    let (fine, text) = run(&["box.pack", &script("empty.py", "from das_art import *\n")], None);
    assert!(!fine && text.contains("it made nothing. Put the parts inside of"), "{text}");
}
