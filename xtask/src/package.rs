//! Puts a game that runs in a window of its own into one file, for people who have never heard of this project.

use crate::{archive, play};
use serde::Deserialize;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
    process::Command,
};

/// The oldest macOS that has all that the page over the picture needs.
const MAC: &str = "12.0";

const USE: &str =
    "cargo das package telescope [--target x86_64-pc-windows-msvc] [--format app|dmg|zip|tar] [--out folder]";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum System {
    Linux,
    Mac,
    Windows,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Format {
    App,
    Dmg,
    Zip,
    Tar,
}

impl System {
    fn of(target: &str) -> Result<Self, String> {
        match target {
            _ if target.contains("-windows-") => Ok(Self::Windows),
            _ if target.ends_with("-apple-darwin") => Ok(Self::Mac),
            _ if target.contains("-linux-") => Ok(Self::Linux),
            _ => Err(format!(
                "games have no window on {target}. They do on *-linux-gnu, *-apple-darwin and *-pc-windows-msvc"
            )),
        }
    }

    fn name(self) -> &'static str {
        match self {
            Self::Linux => "linux",
            Self::Mac => "macos",
            Self::Windows => "windows",
        }
    }

    fn formats(self) -> &'static [Format] {
        match self {
            Self::Linux => &[Format::Tar],
            // Only a Mac can make the second.
            Self::Mac => &[Format::App, Format::Dmg],
            Self::Windows => &[Format::Zip],
        }
    }
}

const EXAMPLE: &str = "\
[package.metadata.desktop]
title = \"My Game\"
id = \"io.github.somebody.my_game\"
about = \"One sentence that says what it is\"";

/// What somebody asked for.
#[derive(Debug, PartialEq, Eq)]
struct Wish {
    game: String,
    target: Option<String>,
    format: Option<Format>,
    out: Option<PathBuf>,
}

impl Wish {
    fn read(words: &[String]) -> Result<Self, String> {
        let mut wish = Self { game: String::new(), target: None, format: None, out: None };
        let mut words = words.iter();
        while let Some(word) = words.next() {
            let mut next =
                || words.next().cloned().ok_or_else(|| format!("{word} needs a word after it, as in: {USE}"));
            match word.as_str() {
                "--target" => wish.target = Some(next()?),
                "--out" => wish.out = Some(next()?.into()),
                "--format" => {
                    wish.format = Some(match next()?.as_str() {
                        "app" => Format::App,
                        "dmg" => Format::Dmg,
                        "zip" => Format::Zip,
                        "tar" => Format::Tar,
                        other => {
                            return Err(format!(
                                "there is no format {other}. There is app, dmg, zip and tar"
                            ));
                        }
                    });
                }
                name if !name.starts_with('-') && wish.game.is_empty() => name.clone_into(&mut wish.game),
                other => return Err(format!("nobody knows {other}. Write: {USE}")),
            }
        }
        if wish.game.is_empty() { Err(format!("name the game, as in: {USE}")) } else { Ok(wish) }
    }
}

/// What the game says of itself, in `[package.metadata.desktop]` of its `app/Cargo.toml`.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct About {
    /// As people read it.
    title: String,
    /// Tells it from all other programs in the world. It must stay the same, and begins with an address of its maker,
    /// backwards.
    id: String,
    /// One sentence for whoever wonders what it is.
    about: String,
}

impl About {
    fn check(&self) -> Result<(), String> {
        let good = |c: char| c.is_ascii_alphanumeric() || c == '-' || c == '.';
        if !self.id.chars().all(good)
            || self.id.split('.').count() < 3
            || self.id.split('.').any(str::is_empty)
        {
            return Err(format!(
                "the id {:?} is not like io.github.somebody.game: letters, digits, - and dots",
                self.id
            ));
        }
        // It becomes the name of a folder, and a line in other files.
        let bad = |c: char| c.is_control() || "/\\:*?\"<>|".contains(c);
        if self.title.trim().is_empty() || self.title.starts_with('.') || self.title.contains(bad) {
            return Err(format!(
                "the title {:?} cannot be the name of a file. Leave out / \\ : * ? \" < > |",
                self.title
            ));
        }
        if self.about.contains(char::is_control) {
            return Err("about is one line of text".to_owned());
        }
        Ok(())
    }
}

#[derive(Deserialize)]
struct Metadata {
    packages: Vec<Package>,
    resolve: Resolve,
}

#[derive(Deserialize)]
struct Package {
    id: String,
    name: String,
    version: String,
    license: Option<String>,
    repository: Option<String>,
    source: Option<String>,
    manifest_path: PathBuf,
    /// Other people's packages have anything in here.
    metadata: serde_json::Value,
}

#[derive(Deserialize)]
struct Resolve {
    nodes: Vec<Node>,
}

#[derive(Deserialize)]
struct Node {
    id: String,
    deps: Vec<Dep>,
}

#[derive(Deserialize)]
struct Dep {
    pkg: String,
    dep_kinds: Vec<DepKind>,
}

#[derive(Deserialize)]
struct DepKind {
    kind: Option<String>,
}

/// All that is needed to lay out a bundle, whoever makes the program.
struct Parts<'a> {
    game: &'a str,
    system: System,
    about: &'a About,
    version: &'a str,
    program: &'a Path,
    /// A folder with the models and recordings, ready to use.
    assets: &'a Path,
    /// The game's own folder `app`, which may have a `CONTROLS.txt`, an `icon.icns` and an `icon.png`.
    own: &'a Path,
    /// Names and texts of all licences.
    licences: &'a BTreeMap<String, String>,
}

/// The whole way, from the code to one file.
pub fn package(root: &Path, words: &[String]) -> Result<(), String> {
    let wish = Wish::read(words)?;
    let game = wish.game.as_str();
    play::has_window(root, game)?;
    let target = wish.target.clone().map_or_else(host, Ok)?;
    let system = System::of(&target)?;
    let format = wish.format.unwrap_or(system.formats()[0]);
    if !system.formats().contains(&format) {
        return Err(format!(
            "{} is packed as {:?} and not as {format:?}. Leave out --format, or name another --target",
            system.name(),
            system.formats()
        )
        .to_lowercase());
    }
    if format == Format::Dmg && !cfg!(target_os = "macos") {
        return Err("only a Mac can make a dmg, with its hdiutil. Here --format app works, if there is a linker for a Mac".to_owned());
    }
    let name = format!("{game}_app");
    let metadata = metadata(root, &target)?;
    let package = metadata.packages.iter().find(|package| package.name == name);
    let package = package.ok_or_else(|| format!("cargo knows no package {name}"))?;
    let own = root.join("games").join(game).join("app");
    let said = package.metadata.get("desktop").cloned().unwrap_or_default();
    let about: About = serde_json::from_value(said).map_err(|problem| {
        format!(
            "{} does not say what the game is called ({problem}). It needs:\n{EXAMPLE}",
            own.join("Cargo.toml").display()
        )
    })?;
    about.check().map_err(|problem| format!("{}: {problem}", own.join("Cargo.toml").display()))?;

    println!("        {} for {target}", about.title);
    let program = build(root, &name, &target, system)?;
    let assets = root.join("target/desktop").join(game);
    fs::create_dir_all(&assets).map_err(|error| cannot("make", &assets, &error))?;
    play::bring_assets(root, game, &assets)?;
    let licences = licences(root, game, &metadata, &package.id)?;

    let out = wish.out.unwrap_or_else(|| root.join("releases").join(format!("{game}-desktop")));
    fs::create_dir_all(&out).map_err(|error| cannot("make", &out, &error))?;
    let parts = Parts {
        game,
        system,
        about: &about,
        version: &package.version,
        program: &program,
        assets: &assets,
        own: &own,
        licences: &licences,
    };
    let arch = target.split('-').next().unwrap_or_default();
    let stem = format!("{game}-{}-{arch}", system.name());
    let folder = lay_out(&parts, &out, &stem)?;
    let time = last_change(root);
    let file = match format {
        Format::Tar => {
            let file = out.join(format!("{stem}.tar.gz"));
            archive::tar(&folder, &file, time)?;
            file
        }
        Format::Zip => {
            let file = out.join(format!("{stem}.zip"));
            archive::zip(&folder, &file, time)?;
            file
        }
        Format::App => {
            sign(&folder, &Keys::from_here()?)?;
            folder.clone()
        }
        Format::Dmg => {
            let keys = Keys::from_here()?;
            sign(&folder, &keys)?;
            dmg(&folder, &out.join(format!("{stem}.dmg")), &about.title, &keys)?
        }
    };
    let megabytes = |path: &Path| size(path) as f64 / 1e6;
    println!(
        "ok {}: {:.1} MB, and {:.1} MB once it is unpacked\nThe guide: docs/guides/desktop.md",
        file.strip_prefix(root).unwrap_or(&file).display(),
        megabytes(&file),
        megabytes(&folder)
    );
    Ok(())
}

fn cannot(what: &str, path: &Path, error: &dyn std::fmt::Display) -> String {
    format!("cannot {what} {}: {error}", path.display())
}

fn size(path: &Path) -> u64 {
    match fs::symlink_metadata(path) {
        Ok(about) if about.is_dir() => {
            fs::read_dir(path).into_iter().flatten().flatten().map(|entry| size(&entry.path())).sum()
        }
        Ok(about) => about.len(),
        Err(_) => 0,
    }
}

/// The target that rustc builds for if nobody names one.
fn host() -> Result<String, String> {
    let output =
        Command::new("rustc").arg("-vV").output().map_err(|error| format!("cannot run rustc: {error}"))?;
    let text = String::from_utf8_lossy(&output.stdout).into_owned();
    let host = text.lines().find_map(|line| line.strip_prefix("host: "));
    host.map(str::to_owned).ok_or_else(|| "rustc does not say what it builds for. Name a --target".to_owned())
}

/// When the project last changed, for the files in archives. The same state gives the same archive.
fn last_change(root: &Path) -> u64 {
    let output = Command::new("git").args(["log", "-1", "--format=%ct"]).current_dir(root).output();
    let time = output.ok().and_then(|output| String::from_utf8_lossy(&output.stdout).trim().parse().ok());
    // 1980, before which there is no time in a zip.
    time.unwrap_or(315_532_800)
}

fn build(root: &Path, name: &str, target: &str, system: System) -> Result<PathBuf, String> {
    let mut cargo = crate::builder();
    cargo.args(["build", "-q", "--release", "-p", name]).current_dir(root);
    // Where it goes without a word about the target. What was built there for this computer is used again.
    let mut folder = root.join("target");
    if host()? != target || target.ends_with("-msvc") {
        cargo.args(["--target", target]);
        folder.push(target);
    }
    match system {
        System::Mac => _ = cargo.env("MACOSX_DEPLOYMENT_TARGET", MAC),
        // Not everybody has Microsoft's libraries for C, so they go into the program.
        System::Windows if target.ends_with("-msvc") => {
            let flags = format!("CARGO_TARGET_{}_RUSTFLAGS", target.replace('-', "_").to_uppercase());
            let before = std::env::var(&flags).unwrap_or_default();
            cargo.env(flags, format!("{before} -C target-feature=+crt-static").trim());
        }
        _ => {}
    }
    play::run(&mut cargo).map_err(|problem| {
        format!("{problem}. If the lines above miss the target, get it with: rustup target add {target}")
    })?;
    let end = if system == System::Windows { ".exe" } else { "" };
    Ok(folder.join("release").join(format!("{name}{end}")))
}

fn metadata(root: &Path, target: &str) -> Result<Metadata, String> {
    let output = Command::new("cargo")
        .args(["metadata", "--format-version", "1", "--filter-platform", target])
        .current_dir(root)
        .output()
        .map_err(|error| format!("cannot run cargo metadata: {error}"))?;
    if !output.status.success() {
        return Err(format!("cargo metadata failed: {}", String::from_utf8_lossy(&output.stderr).trim()));
    }
    serde_json::from_slice(&output.stdout).map_err(|error| format!("cannot read cargo metadata: {error}"))
}

/// Whether a file by this name says who made something and what others may do with it.
fn is_licence(name: &str) -> bool {
    let name = name.to_uppercase();
    ["LICENSE", "LICENCE", "COPYING", "NOTICE", "CREDITS", "UNLICENSE", "COPYRIGHT"]
        .iter()
        .any(|word| name.contains(word))
}

/// All files directly in a folder that are licences.
fn licences_in(folder: &Path) -> Vec<(String, String)> {
    let all = fs::read_dir(folder).into_iter().flatten().flatten().filter(|entry| entry.path().is_file());
    let all = all.map(|entry| (entry.file_name().to_string_lossy().into_owned(), entry.path()));
    let read = |(name, path): (String, PathBuf)| {
        Some((name, String::from_utf8_lossy(&fs::read(path).ok()?).into_owned()))
    };
    let mut all: Vec<_> = all.filter(|(name, _)| is_licence(name)).filter_map(read).collect();
    all.sort();
    all
}

/// Those of the engine, of the game's art, and of every library in the program. Most want their text to go along.
fn licences(
    root: &Path,
    game: &str,
    metadata: &Metadata,
    app: &str,
) -> Result<BTreeMap<String, String>, String> {
    let own = |(name, text): (String, String)| {
        (format!("{}.txt", name.trim_end_matches(".md").trim_end_matches(".txt")), text)
    };
    let mut all: BTreeMap<String, String> = licences_in(root).into_iter().map(own).collect();
    all.extend(licences_in(&root.join("games").join(game)).into_iter().map(own));

    let nodes: BTreeMap<&str, &Node> =
        metadata.resolve.nodes.iter().map(|node| (node.id.as_str(), node)).collect();
    let (mut found, mut left) = (BTreeSet::new(), vec![app]);
    while let Some(id) = left.pop() {
        if found.insert(id) {
            let node = nodes.get(id).ok_or_else(|| format!("cargo metadata lacks {id}"))?;
            // What only builds or tests it is not in it.
            let inside = |dep: &&Dep| dep.dep_kinds.iter().any(|kind| kind.kind.is_none());
            left.extend(node.deps.iter().filter(inside).map(|dep| dep.pkg.as_str()));
        }
    }
    // Many have the very same text.
    let (mut list, mut texts) = (Vec::new(), BTreeMap::<String, Vec<String>>::new());
    let mut others: Vec<&Package> = metadata.packages.iter().collect();
    others.sort_by(|a, b| (&a.name, &a.version).cmp(&(&b.name, &b.version)));
    for package in
        others.into_iter().filter(|package| package.source.is_some() && found.contains(package.id.as_str()))
    {
        let name = format!("{} {}", package.name, package.version);
        let licence = package.license.as_deref().unwrap_or("see its text below");
        list.push(format!("{name}: {licence}. {}", package.repository.as_deref().unwrap_or_default()));
        for (_, text) in licences_in(package.manifest_path.parent().unwrap_or(root)) {
            texts.entry(text.trim().replace("\r\n", "\n")).or_default().push(name.clone());
        }
    }
    let mut text = format!("This program contains these libraries.\n\n{}\n", list.join("\n"));
    let mut texts: Vec<_> = texts.into_iter().map(|(text, names)| (names, text)).collect();
    texts.sort();
    for (names, licence) in texts {
        text += &format!("\n{}\n{}\n\n{licence}\n", "=".repeat(80), names.join(", "));
    }
    all.insert("LIBRARIES.txt".to_owned(), text);
    Ok(all)
}

/// Makes the folder that people get, in place of the one from the last time. Returns it.
fn lay_out(parts: &Parts, out: &Path, stem: &str) -> Result<PathBuf, String> {
    let Parts { game, system, about, own, .. } = *parts;
    let folder = match system {
        System::Mac => out.join(format!("{}.app", about.title)),
        _ => out.join(stem),
    };
    if folder.exists() {
        fs::remove_dir_all(&folder).map_err(|error| cannot("take away the old", &folder, &error))?;
    }
    let (programs, things) = match system {
        System::Mac => (folder.join("Contents/MacOS"), folder.join("Contents/Resources")),
        _ => (folder.clone(), folder.clone()),
    };
    let write =
        |path: PathBuf, text: &str| fs::write(&path, text).map_err(|error| cannot("write", &path, &error));
    let copy = |from: &Path, to: PathBuf| {
        fs::copy(from, &to).map(|_| ()).map_err(|error| cannot("copy", from, &error))
    };
    for made in [&programs, &things.join("assets"), &things.join("licences")] {
        fs::create_dir_all(made).map_err(|error| cannot("make", made, &error))?;
    }
    let end = if system == System::Windows { ".exe" } else { "" };
    copy(parts.program, programs.join(format!("{game}{end}")))?;
    let all = fs::read_dir(parts.assets).map_err(|error| cannot("read", parts.assets, &error))?;
    for entry in all.flatten() {
        let name = entry.file_name();
        // Those with a dot in front are only notes for the next time.
        if entry.path().is_file() && !name.to_string_lossy().starts_with('.') {
            // This also takes what is behind a link.
            copy(&entry.path(), things.join("assets").join(name))?;
        }
    }
    for (name, text) in parts.licences {
        write(things.join("licences").join(name), text)?;
    }
    let has = |name: &str| Some(own.join(name)).filter(|path| path.is_file());
    let controls = has("CONTROLS.txt")
        .map(|path| fs::read_to_string(&path).map_err(|error| cannot("read", &path, &error)));
    let controls = controls.transpose()?.unwrap_or_default();
    match system {
        System::Mac => {
            let icon = has("icon.icns");
            if let Some(icon) = &icon {
                copy(icon, things.join("icon.icns"))?;
            }
            write(folder.join("Contents/Info.plist"), &info(game, about, parts.version, icon.is_some()))?;
        }
        System::Linux => {
            let icon = has("icon.png");
            if let Some(icon) = &icon {
                copy(icon, folder.join(format!("{game}.png")))?;
            }
            write(folder.join(format!("{game}.desktop")), &desktop(game, about, icon.is_some()))?;
            write(folder.join("README.txt"), &readme(game, system, about, &controls))?;
        }
        // Older editors show a text with only half of its line ends as one long line.
        System::Windows => {
            write(folder.join("README.txt"), &readme(game, system, about, &controls).replace('\n', "\r\n"))?;
        }
    }
    Ok(folder)
}

/// What a Mac wants to know before it starts a program.
fn info(game: &str, about: &About, version: &str, has_icon: bool) -> String {
    let safe = |text: &str| text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
    let mut words = vec![
        ("CFBundleDevelopmentRegion", "en"),
        ("CFBundleDisplayName", &about.title),
        ("CFBundleExecutable", game),
        ("CFBundleIdentifier", &about.id),
        ("CFBundleInfoDictionaryVersion", "6.0"),
        ("CFBundleName", &about.title),
        ("CFBundlePackageType", "APPL"),
        ("CFBundleShortVersionString", version),
        ("CFBundleVersion", version),
        ("LSApplicationCategoryType", "public.app-category.games"),
        ("LSMinimumSystemVersion", MAC),
    ];
    if has_icon {
        words.push(("CFBundleIconFile", "icon"));
    }
    let words: String = words
        .iter()
        .map(|(key, word)| format!("\t<key>{key}</key>\n\t<string>{}</string>\n", safe(word)))
        .collect();
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
         <!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n\
         <plist version=\"1.0\">\n<dict>\n{words}\t<key>NSHighResolutionCapable</key>\n\t<true/>\n</dict>\n</plist>\n"
    )
}

/// Lets a Linux desktop show the game with its name. The program is found beside this file, wherever that is.
fn desktop(game: &str, about: &About, has_icon: bool) -> String {
    // Read twice: by the desktop, for which \\ is one of them, and by the shell. %k is where this file is.
    let start = format!(r#"sh -c "exec \\"\\$(dirname \\"\\$1\\")/{game}\\"" sh %k"#);
    let icon = if has_icon { format!("Icon={game}\n") } else { String::new() };
    format!(
        "[Desktop Entry]\nType=Application\nName={}\nComment={}\nExec={start}\n{icon}Terminal=false\nCategories=Game;\n",
        about.title, about.about
    )
}

fn readme(game: &str, system: System, about: &About, controls: &str) -> String {
    let About { title, about, .. } = about;
    let start = match system {
        System::Windows => format!(
            "Unpack everything, and click {game}.exe. The folder assets has to stay beside it.\n\
             If Windows says that it does not know the program, click \"More info\" and \"Run anyway\"."
        ),
        _ => format!(
            "Unpack everything, and start ./{game} in this folder. The folder assets has to stay beside it.\n\
             {game}.desktop starts it with a click where the desktop allows that. It must stay in this folder too."
        ),
    };
    let needs = match system {
        System::Windows => {
            "Windows 10 or 11 with 64 bits, and a graphics card with DirectX 12 or Vulkan.\n\
             The menus need Microsoft's WebView2 Runtime, which Windows 11 has. If they are missing, get it here:\n\
             https://developer.microsoft.com/microsoft-edge/webview2/"
        }
        _ => {
            "A desktop as new as Ubuntu 24.04 (glibc 2.39), and a graphics card with Vulkan.\n\
             Sound goes through ALSA (libasound2). With PipeWire or PulseAudio it needs their plugin for ALSA: the package\n\
             pipewire-alsa, or libasound2-plugins.\n\
             Menus and words over the picture are not shown on Linux yet. Enter starts the game."
        }
    };
    let (saved, terminal) = match system {
        System::Windows => (
            format!(r"%APPDATA%\{game}"),
            format!("In a terminal, `start /wait {game}.exe --help` lists what else it can do."),
        ),
        _ => (
            format!("~/.config/{game} and ~/.local/share/{game}"),
            format!("In a terminal, `./{game} --help` lists what else it can do."),
        ),
    };
    let controls =
        if controls.is_empty() { String::new() } else { format!("CONTROLS\n{}\n\n", controls.trim_end()) };
    format!(
        "{title}\n{about}\n\nSTART\n{start}\n\n{controls}KEYS OF THE WINDOW\n\
         Escape gives the mouse back, and a click takes it again. F11 fills the screen. F3 shows how fast it is.\n\n\
         NEEDS\n{needs}\n\n\
         GOOD TO KNOW\nEvery start is a new world. With --keep the game goes on with the last one.\n\
         What it keeps is in {saved}. Delete that to forget everything.\n{terminal}\n\
         Who made what is in the folder licences.\n"
    )
}

/// What Apple wants for programs that others download. None of it is ever printed.
#[derive(Debug, Default, PartialEq, Eq)]
struct Keys {
    /// The name of a certificate in the keychain, such as "Developer ID Application: Somebody (TEAM)".
    identity: Option<String>,
    /// The file of a key for App Store Connect, its number, and who gave it out.
    notary: Option<[String; 3]>,
}

impl Keys {
    fn from_here() -> Result<Self, String> {
        // A workflow without a secret sets them to nothing.
        Self::read(|name| std::env::var(name).ok().filter(|value| !value.is_empty()))
    }

    fn read(get: impl Fn(&str) -> Option<String>) -> Result<Self, String> {
        let names = ["APPLE_NOTARY_KEY", "APPLE_NOTARY_KEY_ID", "APPLE_NOTARY_ISSUER"];
        let identity = get("APPLE_SIGN_IDENTITY");
        let notary = match names.map(&get) {
            [Some(key), Some(id), Some(issuer)] => Some([key, id, issuer]),
            [None, None, None] => None,
            _ => return Err(format!("to have it notarized, set all of {}", names.join(", "))),
        };
        if notary.is_some() && identity.is_none() {
            return Err("Apple notarizes only what is signed. Set APPLE_SIGN_IDENTITY too".to_owned());
        }
        Ok(Self { identity, notary })
    }
}

/// Signs an app. Without an identity only so that this Mac takes the bundle for whole.
fn sign(app: &Path, keys: &Keys) -> Result<(), String> {
    if !cfg!(target_os = "macos") {
        println!(
            "        not signed: only a Mac can. A Mac with an Apple chip starts nothing that is not signed"
        );
        return Ok(());
    }
    let mut command = Command::new("codesign");
    command.args(["--force", "--sign"]);
    match &keys.identity {
        Some(identity) => _ = command.arg(identity).args(["--timestamp", "--options", "runtime"]),
        None => {
            println!(
                "        signed for nobody: other Macs warn of it. See APPLE_SIGN_IDENTITY in the guide"
            );
            command.arg("-");
        }
    }
    play::run(command.arg(app))?;
    play::run(Command::new("codesign").args(["--verify", "--strict"]).arg(app))
}

/// Puts an app into an image that opens with a click, beside a link to where it goes.
fn dmg(app: &Path, file: &Path, title: &str, keys: &Keys) -> Result<PathBuf, String> {
    let stage = file.with_extension("stage");
    if stage.exists() {
        fs::remove_dir_all(&stage).map_err(|error| cannot("take away the old", &stage, &error))?;
    }
    fs::create_dir_all(&stage).map_err(|error| cannot("make", &stage, &error))?;
    // `ditto` keeps all that a signature is about.
    play::run(Command::new("ditto").arg(app).arg(stage.join(app.file_name().unwrap_or_default())))?;
    #[cfg(unix)]
    std::os::unix::fs::symlink("/Applications", stage.join("Applications"))
        .map_err(|error| cannot("make a link in", &stage, &error))?;
    let make = || {
        play::run(
            Command::new("hdiutil")
                .args(["create", "-quiet", "-ov", "-format", "UDZO", "-volname", title, "-srcfolder"])
                .args([&stage, file]),
        )
    };
    // It fails at times because something else looks at the new files, such as a virus scanner.
    make().or_else(|_| {
        std::thread::sleep(std::time::Duration::from_secs(5));
        make()
    })?;
    fs::remove_dir_all(&stage).map_err(|error| cannot("take away", &stage, &error))?;
    if let Some(identity) = &keys.identity {
        play::run(Command::new("codesign").args(["--force", "--timestamp", "--sign", identity]).arg(file))?;
    }
    if let Some([key, id, issuer]) = &keys.notary {
        println!("        Apple looks at it, which takes some minutes");
        let words = ["notarytool", "submit", "--wait", "--key", key, "--key-id", id, "--issuer", issuer];
        play::run(Command::new("xcrun").args(words).arg(file))?;
        play::run(Command::new("xcrun").args(["stapler", "staple"]).arg(file))?;
    }
    Ok(file.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(text: &str) -> Vec<String> {
        text.split_whitespace().map(str::to_owned).collect()
    }

    fn about() -> About {
        About {
            title: "Cat & Mouse".to_owned(),
            id: "io.github.somebody.cat".to_owned(),
            about: "A cat looks for a mouse".to_owned(),
        }
    }

    #[test]
    fn wishes_are_understood_or_explained() {
        let wish =
            Wish::read(&words("telescope --target x86_64-pc-windows-gnu --format zip --out /tmp/a")).unwrap();
        assert_eq!((wish.game.as_str(), wish.format), ("telescope", Some(Format::Zip)));
        assert_eq!(
            (wish.target.as_deref(), wish.out),
            (Some("x86_64-pc-windows-gnu"), Some("/tmp/a".into()))
        );
        for (wrong, says) in [
            ("", "name the game"),
            ("telescope --format exe", "app, dmg, zip and tar"),
            ("telescope --out", "after it"),
            ("telescope rooms", "nobody knows rooms"),
        ] {
            let said = Wish::read(&words(wrong)).unwrap_err();
            assert!(said.contains(says), "{wrong}: {said}");
        }
        for (target, system) in [
            ("x86_64-pc-windows-msvc", System::Windows),
            ("x86_64-pc-windows-gnu", System::Windows),
            ("aarch64-apple-darwin", System::Mac),
            ("x86_64-unknown-linux-gnu", System::Linux),
        ] {
            assert_eq!(System::of(target), Ok(system));
        }
        assert!(System::of("wasm32-unknown-unknown").unwrap_err().contains("no window"));
    }

    #[test]
    fn a_name_that_would_break_a_bundle_is_refused() {
        assert_eq!(about().check(), Ok(()));
        for id in ["", "cat", "io.github", "io..cat", "io.github.a cat", "io.github.</string>"] {
            assert!(About { id: id.to_owned(), ..about() }.check().is_err(), "{id}");
        }
        for title in ["", "a/b", "..", "a\nExec=rm", "what?"] {
            assert!(About { title: title.to_owned(), ..about() }.check().is_err(), "{title}");
        }
        assert!(About { about: "a\nb".to_owned(), ..about() }.check().is_err());
    }

    #[test]
    fn a_mac_reads_what_the_game_is_called() {
        let text = info("cat", &about(), "1.2.3", true);
        let value = |key: &str| {
            let rest = text.split_once(&format!("<key>{key}</key>\n\t<string>"))?.1;
            Some(rest.split_once("</string>")?.0)
        };
        assert_eq!(value("CFBundleName"), Some("Cat &amp; Mouse"));
        assert_eq!(value("CFBundleExecutable"), Some("cat"));
        assert_eq!(value("CFBundleIdentifier"), Some("io.github.somebody.cat"));
        assert_eq!(value("CFBundleShortVersionString"), Some("1.2.3"));
        assert_eq!(value("LSMinimumSystemVersion"), Some(MAC));
        assert_eq!(value("CFBundleIconFile"), Some("icon"));
        assert!(text.contains("<key>NSHighResolutionCapable</key>\n\t<true/>"));
        assert_eq!(text.matches("<key>").count(), text.matches("</key>").count());
        assert!(!info("cat", &about(), "1.2.3", false).contains("CFBundleIconFile"));
    }

    #[test]
    fn every_system_gets_its_own_bundle_with_all_that_is_needed() {
        let root = std::env::temp_dir().join(format!("das-package-{}", std::process::id()));
        let (own, assets, out) = (root.join("app"), root.join("made"), root.join("out"));
        for folder in [&own, &assets, &out] {
            fs::create_dir_all(folder).unwrap();
        }
        for (path, text) in [
            (own.join("CONTROLS.txt"), "WASD walk\n"),
            (own.join("icon.icns"), "icon"),
            (root.join("cat_app"), "the program"),
            (assets.join("a.pack"), "models"),
            (assets.join("a.0123.later"), "finer models"),
            (assets.join("b.clips"), "sounds"),
            (assets.join(".a.pack.from"), "a note"),
        ] {
            fs::write(path, text).unwrap();
        }
        #[cfg(unix)]
        fs::set_permissions(root.join("cat_app"), std::os::unix::fs::PermissionsExt::from_mode(0o755))
            .unwrap();
        let licences = BTreeMap::from([("LICENSE.txt".to_owned(), "do what you want".to_owned())]);
        let about = about();
        let lay = |system| {
            let parts = Parts {
                game: "cat",
                system,
                about: &about,
                version: "1.0.0",
                program: &root.join("cat_app"),
                assets: &assets,
                own: &own,
                licences: &licences,
            };
            lay_out(&parts, &out, "cat-here").unwrap()
        };
        let common = ["assets/a.0123.later", "assets/a.pack", "assets/b.clips", "licences/LICENSE.txt"];
        let expect = |front: &str, more: &[&str]| {
            let mut all: Vec<String> = common.iter().map(|name| format!("{front}/{name}")).collect();
            all.extend(more.iter().map(|name| (*name).to_owned()));
            all.sort();
            all
        };

        let folder = lay(System::Linux);
        // From the last time. It must not be in the next one.
        fs::write(folder.join("old.txt"), "").unwrap();
        let folder = lay(System::Linux);
        archive::tar(&folder, &out.join("a.tar.gz"), 0).unwrap();
        let all = archive::tests::untar(&fs::read(out.join("a.tar.gz")).unwrap());
        let names: Vec<String> = all.keys().cloned().collect();
        assert_eq!(
            names,
            expect("cat-here", &["cat-here/README.txt", "cat-here/cat", "cat-here/cat.desktop"])
        );
        assert!(cfg!(not(unix)) || all["cat-here/cat"].1 == 0o755, "it can be started");
        let text = |name: &str| String::from_utf8(all[name].0.clone()).unwrap();
        for word in ["Cat & Mouse", "./cat", "WASD walk", "ALSA", "not shown on Linux yet"] {
            assert!(text("cat-here/README.txt").contains(word), "{word}");
        }
        assert!(text("cat-here/cat.desktop").contains("\nName=Cat & Mouse\n"));

        archive::zip(&lay(System::Windows), &out.join("a.zip"), 0).unwrap();
        let all = archive::tests::unzip(&fs::read(out.join("a.zip")).unwrap());
        let names: Vec<String> = all.keys().cloned().collect();
        assert_eq!(names, expect("cat-here", &["cat-here/README.txt", "cat-here/cat.exe"]));
        let text = String::from_utf8(all["cat-here/README.txt"].0.clone()).unwrap();
        assert!(text.contains("WebView2") && text.contains("click cat.exe"));
        assert_eq!(text.matches('\n').count(), text.matches("\r\n").count());

        let app = lay(System::Mac);
        assert!(app.ends_with("Cat & Mouse.app"));
        for name in common {
            assert!(app.join("Contents/Resources").join(name).is_file(), "{name}");
        }
        for name in ["Contents/MacOS/cat", "Contents/Info.plist", "Contents/Resources/icon.icns"] {
            assert!(app.join(name).is_file(), "{name}");
        }
        fs::remove_dir_all(root).unwrap();
    }

    /// The desktop reads the line first, and then a shell does. Neither may trip over a space.
    #[cfg(target_os = "linux")]
    #[test]
    fn a_linux_desktop_starts_the_program_beside_its_file() {
        let root = std::env::temp_dir().join(format!("das desktop $HOME {}", std::process::id()));
        fs::create_dir_all(&root).unwrap();
        fs::write(root.join("cat"), "#!/bin/sh\necho meow\n").unwrap();
        fs::set_permissions(root.join("cat"), std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
        let text = desktop("cat", &about(), false);
        let line = text.lines().find_map(|line| line.strip_prefix("Exec=")).unwrap();
        // As the rules of freedesktop.org say: \\ is one \ in every value, and within quotes \ keeps the next letter.
        let (line, mut words, mut word, mut quoted) =
            (line.replace(r"\\", r"\"), Vec::new(), String::new(), false);
        let mut letters = line.chars();
        while let Some(letter) = letters.next() {
            match letter {
                '"' => quoted = !quoted,
                '\\' if quoted => word.extend(letters.next()),
                ' ' if !quoted => words.push(std::mem::take(&mut word)),
                _ => word.push(letter),
            }
        }
        words.push(word);
        let file = root.join("cat.desktop").to_string_lossy().into_owned();
        words.iter_mut().filter(|word| *word == "%k").for_each(|word| word.clone_from(&file));
        let said = Command::new(&words[0]).args(&words[1..]).output().unwrap();
        assert_eq!(String::from_utf8_lossy(&said.stdout), "meow\n", "{words:?}: {said:?}");
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn keys_for_apple_are_all_there_or_none() {
        let read =
            |given: &[&str]| Keys::read(|name| given.contains(&name).then(|| format!("secret {name}")));
        let all = ["APPLE_SIGN_IDENTITY", "APPLE_NOTARY_KEY", "APPLE_NOTARY_KEY_ID", "APPLE_NOTARY_ISSUER"];
        assert_eq!(read(&[]), Ok(Keys::default()));
        assert!(read(&all[..1]).unwrap().notary.is_none());
        assert!(read(&all).unwrap().notary.is_some());
        for wrong in [&all[1..], &all[..2], &all[1..2]] {
            let said = read(wrong).unwrap_err();
            assert!(!said.contains("secret"), "{said}");
        }
    }

    #[test]
    fn licences_are_known_by_their_names() {
        for name in ["LICENSE-MIT", "COPYING", "ROCKETBOX-LICENSE.md", "AUDIO_CREDITS.md", "Notice.txt"] {
            assert!(is_licence(name), "{name}");
        }
        assert!(!is_licence("README.md") && !is_licence("Cargo.toml"));
    }
}
