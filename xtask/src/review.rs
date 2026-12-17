//! A page on which a person judges a change in a minute, without reading code.

use crate::{faults, links, play};
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::Write as _,
    fs,
    io::{Read as _, Write as _},
    net::{TcpListener, TcpStream},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

const PORT: u16 = 7100;
const PLAYS_AT: u16 = 7000;
/// Nobody writes more than this about one picture.
const LONGEST: usize = 20_000;

/// What the agent says about its change, from `reviews/<name>.review`.
#[derive(Debug, Default, PartialEq)]
struct Plan {
    title: String,
    level: String,
    since: String,
    asks: Vec<String>,
    notes: Vec<String>,
    takes: Vec<String>,
    /// File and caption.
    pictures: Vec<(String, String)>,
    game: Option<String>,
    first: Vec<String>,
}

impl Plan {
    fn read(text: &str) -> Result<Self, String> {
        let mut plan = Self { level: "glance".to_owned(), since: "HEAD".to_owned(), ..Self::default() };
        for (number, line) in text.lines().enumerate().filter(|(_, line)| !line.trim().is_empty()) {
            let (word, rest) = line.trim().split_once(' ').unwrap_or((line.trim(), ""));
            let rest = rest.trim().to_owned();
            let wrong = |what: &str| Err(format!("line {}: {what}", number + 1));
            if word.starts_with('#') {
                continue;
            }
            if rest.is_empty() {
                return wrong(&format!("'{word}' needs something behind it"));
            }
            match word {
                "title" => plan.title = rest,
                "level" if ["glance", "play", "decide"].contains(&rest.as_str()) => plan.level = rest,
                "level" => return wrong("level is glance, play or decide"),
                "since" if rest.starts_with('-') => return wrong("since needs a commit"),
                "since" => plan.since = rest,
                "ask" => plan.asks.push(rest),
                "note" => plan.notes.push(rest),
                "take" => plan.takes.push(rest),
                "picture" => {
                    let (file, caption) = rest.split_once(' ').unwrap_or((&rest, ""));
                    if !is_file_name(file) {
                        return wrong(
                            "a picture is the name of a file in target/reports, such as hall-a.png",
                        );
                    }
                    plan.pictures.push((file.to_owned(), caption.trim().to_owned()));
                }
                "play" => plan.game = Some(rest),
                "first" => plan.first.push(rest),
                _ => {
                    return wrong(&format!(
                        "'{word}' is not known. Use title, level, since, ask, note, take, picture, play or first"
                    ));
                }
            }
        }
        if plan.title.is_empty() || plan.asks.is_empty() {
            return Err("it needs a line with 'title', and one with 'ask' that says what to judge".to_owned());
        }
        Ok(plan)
    }
}

fn is_file_name(name: &str) -> bool {
    let fine = |c: char| c.is_ascii_alphanumeric() || "-_.".contains(c);
    !name.is_empty() && !name.starts_with('.') && name.chars().all(fine)
}

/// One line of proof.
struct Proof {
    says: String,
    new: bool,
    /// `None` if it did not run.
    holds: Option<bool>,
}

pub fn review(root: &Path, name: &str, what: &str) -> Result<(), String> {
    if !is_file_name(name) {
        return Err("give the review a name: cargo das review faster_ships".to_owned());
    }
    let file = root.join(format!("reviews/{name}.review"));
    let said = root.join(format!("reviews/{name}.said"));
    if what == "said" {
        println!(
            "{}",
            fs::read_to_string(&said).unwrap_or_else(|_| "nobody has said anything yet".to_owned())
        );
        return Ok(());
    }
    let text = fs::read_to_string(&file)
        .map_err(|_| format!("there is no {}. Write one: see docs/guides/reviews.md", file.display()))?;
    let plan = Plan::read(&text).map_err(|why| format!("{}: {why}", file.display()))?;
    let folder = root.join("target/reviews").join(name);
    match what {
        "before" => return pictures(root, &plan, &folder.join("before")),
        "" => {
            let page = page(root, name, &plan, &folder)?;
            fs::write(folder.join("page.html"), page).map_err(|error| error.to_string())?;
        }
        "show" => {}
        _ => return Err(format!("'{what}' is not known here. Use before, show or said, or nothing")),
    }
    serve(root, &plan, &folder, &said)
}

/// Takes the pictures and keeps them in a folder.
fn pictures(root: &Path, plan: &Plan, folder: &Path) -> Result<(), String> {
    fs::create_dir_all(folder).map_err(|error| error.to_string())?;
    let began = SystemTime::now();
    for take in &plan.takes {
        println!("        cargo das {take}");
        let mut run = Command::new("sh");
        run.args(["-c", &format!("cargo das {take}")]).current_dir(root).stdout(Stdio::null());
        if !run.status().is_ok_and(|status| status.success()) {
            return Err(format!("this took no pictures: cargo das {take}"));
        }
    }
    for (file, _) in &plan.pictures {
        let from = root.join("target/reports").join(file);
        // An old picture of the same name proves nothing.
        let fresh = fs::metadata(&from).and_then(|data| data.modified()).is_ok_and(|at| at >= began);
        if !fresh {
            return Err(format!("no 'take' made {}. See which files it writes", from.display()));
        }
        fs::copy(&from, folder.join(file)).map_err(|error| error.to_string())?;
    }
    println!("ok      {} pictures in {}", plan.pictures.len(), folder.display());
    Ok(())
}

fn git(root: &Path, args: &[&str]) -> Result<String, String> {
    let output =
        Command::new("git").args(args).current_dir(root).output().map_err(|error| error.to_string())?;
    if output.status.success() {
        return Ok(String::from_utf8_lossy(&output.stdout).into_owned());
    }
    Err(format!("git {}: {}", args.join(" "), String::from_utf8_lossy(&output.stderr).trim()))
}

/// What a change took away that kept others honest. A person should see it first.
fn weaker(diff: &str) -> Vec<String> {
    let mut file = "";
    let (mut gone, mut came) = (Vec::new(), BTreeSet::new());
    for line in diff.lines() {
        if let Some(path) = line.strip_prefix("--- a/") {
            file = path;
            continue;
        }
        let (Some(sign), text) = (line.chars().next(), line.get(1..).unwrap_or("").trim()) else { continue };
        let checks = text.starts_with("assert") || text.starts_with("#[test]") && file.contains("test");
        let checks = checks || file.ends_with("trust.toml") && text.starts_with("target");
        let checks = checks || file.contains("tests/") && text.starts_with("fn ") && text.ends_with("() {");
        if !checks || text == "#[test]" {
            continue;
        }
        match sign {
            '-' => gone.push((file, text)),
            '+' => _ = came.insert(text),
            _ => {}
        }
    }
    let lost = gone.into_iter().filter(|(_, text)| !came.contains(text));
    lost.map(|(file, text)| format!("{file}: {text}")).collect()
}

/// `a_ship_holds` in words.
fn in_words(test: &str) -> String {
    let own = test.rsplit("::").next().unwrap_or(test).replace('_', " ");
    let mut letters = own.chars();
    letters.next().map_or_else(String::new, |first| first.to_uppercase().chain(letters).collect())
}

/// Runs the tests of these crates. For each test, whether it passed.
fn tests(root: &Path, crates: &BTreeSet<String>) -> Result<(BTreeMap<String, bool>, bool), String> {
    let mut results = BTreeMap::new();
    if crates.is_empty() {
        return Ok((results, true));
    }
    let output = Command::new("cargo")
        .args(["test", "--release", "--no-fail-fast"])
        .args(crates.iter().flat_map(|name| ["-p", name.as_str()]))
        .envs([("LP_NUM_THREADS", "2"), ("RUST_TEST_THREADS", "2"), ("CARGO_BUILD_JOBS", "4")])
        .current_dir(root)
        .output()
        .map_err(|error| error.to_string())?;
    for line in String::from_utf8_lossy(&output.stdout).lines() {
        let Some((_, rest)) = line.split_once("test ") else { continue };
        for (end, passed) in [(" ... ok", true), (" ... FAILED", false)] {
            if let Some(test) = rest.strip_suffix(end) {
                let own = test.rsplit("::").next().unwrap_or(test).to_owned();
                *results.entry(own).or_insert(true) &= passed;
            }
        }
    }
    Ok((results, output.status.success()))
}

/// The tests that a crate names for its promises.
fn promised(trust: &str) -> BTreeSet<String> {
    let parsed: toml::Table = trust.parse().unwrap_or_default();
    let promises = parsed.get("promises").and_then(toml::Value::as_table);
    let lists = promises.into_iter().flat_map(|all| all.values()).filter_map(toml::Value::as_array);
    lists.flatten().filter_map(toml::Value::as_str).map(str::to_owned).collect()
}

fn page(root: &Path, name: &str, plan: &Plan, folder: &Path) -> Result<String, String> {
    fs::create_dir_all(folder).map_err(|error| error.to_string())?;
    let since = git(root, &["rev-parse", "--short", "--verify", &format!("{}^{{commit}}", plan.since)])?;
    let since = since.trim();
    pictures(root, plan, &folder.join("after"))?;
    let mut files: BTreeSet<String> =
        git(root, &["diff", "--name-only", since])?.lines().map(str::to_owned).collect();
    let new = git(root, &["ls-files", "--others", "--exclude-standard"])?;
    files.extend(new.lines().map(str::to_owned));
    let crates: BTreeSet<String> = files.iter().filter_map(|file| crate::crate_of(root, file)).collect();
    println!("        tests of {}", crates.iter().cloned().collect::<Vec<_>>().join(", "));
    let (results, all_passed) = tests(root, &crates)?;
    let mut proofs = Vec::new();
    for file in files_of_trust(root, &crates) {
        let own = file.strip_prefix(root).unwrap_or(&file).display().to_string();
        let old = promised(&git(root, &["show", &format!("{since}:{own}")]).unwrap_or_default());
        for test in promised(&fs::read_to_string(&file).unwrap_or_default()) {
            let short = test.rsplit("::").next().unwrap_or(&test);
            let holds = results.get(short).copied();
            proofs.push(Proof { says: in_words(&test), new: !old.contains(&test), holds });
        }
    }
    let known = "xtask/noticed.txt";
    let old = git(root, &["show", &format!("{since}:{known}")]).unwrap_or_default();
    let old: BTreeSet<&str> = old.lines().collect();
    let now = fs::read_to_string(root.join(known)).unwrap_or_default();
    let mut bugs = Vec::new();
    for line in now.lines().filter(|line| !old.contains(line)) {
        let Some(((package, fault), test)) =
            line.split_once(": ").and_then(|(a, b)| Some((a.split_once(' ')?, b)))
        else {
            continue;
        };
        println!("        planting {fault}");
        let caught = faults::is_noticed(root, package, fault, test);
        bugs.push(Proof { says: in_words(fault), new: true, holds: Some(caught) });
    }
    let diff = git(root, &["diff", "--unified=0", "--no-color", since])?;
    let size = git(root, &["diff", "--shortstat", since])?;
    let facts =
        Facts { since, all_passed, proofs, bugs, weaker: weaker(&diff), size: size.trim().to_owned() };
    println!("{}  tests", if all_passed { "ok    " } else { "FAILED" });
    Ok(written(name, plan, &facts, |when, file| folder.join(when).join(file).exists()))
}

fn files_of_trust(root: &Path, crates: &BTreeSet<String>) -> Vec<PathBuf> {
    let all = ["crates", "parts"].iter().flat_map(|folder| links::files(&root.join(folder), "toml"));
    let ours = |file: &PathBuf| {
        let own = file.strip_prefix(root).unwrap_or(file).display().to_string();
        file.ends_with("trust.toml") && crate::crate_of(root, &own).is_some_and(|name| crates.contains(&name))
    };
    all.filter(ours).collect()
}

struct Facts<'a> {
    since: &'a str,
    all_passed: bool,
    proofs: Vec<Proof>,
    bugs: Vec<Proof>,
    weaker: Vec<String>,
    size: String,
}

fn safe(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

fn list(out: &mut String, proofs: &[&Proof], good: &str) {
    out.push_str("<ul class=proof>");
    for proof in proofs {
        let (class, word) = match proof.holds {
            Some(true) => ("yes", good),
            Some(false) => ("no", "FAILED"),
            None => ("not", "not run"),
        };
        let _ = write!(out, "<li class={class}><b>{word}</b> {}", safe(&proof.says));
    }
    out.push_str("</ul>");
}

fn written(name: &str, plan: &Plan, facts: &Facts, has: impl Fn(&str, &str) -> bool) -> String {
    let mut out = String::from(HEAD);
    let level = match plan.level.as_str() {
        "play" => "Please play it",
        "decide" => "Please decide",
        _ => "Under a minute",
    };
    let title = safe(&plan.title);
    let _ = write!(out, "<title>{title}</title><header><p>{level}</p><h1>{title}</h1></header><main>");
    let missed = facts.bugs.iter().filter(|bug| bug.holds != Some(true)).count();
    let mut first: Vec<String> = plan.notes.clone();
    if !facts.all_passed {
        first.insert(0, "Some tests failed. This change is not ready.".to_owned());
    }
    if missed > 0 {
        first.insert(0, format!("{missed} planted bugs were not noticed by any test."));
    }
    if !facts.weaker.is_empty() || !first.is_empty() {
        out.push_str("<section class=first><h2>Know this first</h2><ul>");
        first.iter().for_each(|note| _ = write!(out, "<li>{}", safe(note)));
        if !facts.weaker.is_empty() {
            out.push_str("<li>Checks that were changed or taken away:<ul>");
            facts.weaker.iter().for_each(|line| _ = write!(out, "<li><code>{}</code>", safe(line)));
            out.push_str("</ul>");
        }
        out.push_str("</ul></section>");
    }
    out.push_str("<section><h2>What to judge</h2><ol>");
    plan.asks.iter().for_each(|ask| _ = write!(out, "<li>{}", safe(ask)));
    out.push_str("</ol>");
    if let Some(game) = &plan.game {
        let _ = write!(
            out,
            "<p><button id=play>Play from here</button> <span id=playing>starts {} and opens it</span></p>",
            safe(game)
        );
    }
    out.push_str("</section>");
    for (file, caption) in &plan.pictures {
        let _ = write!(
            out,
            "<section><h2>{}</h2><figure>",
            safe(if caption.is_empty() { file } else { caption })
        );
        let _ = write!(out, "<img src=\"after/{file}\" alt=\"after\">");
        if has("before", file) {
            let _ = write!(
                out,
                "<img class=before src=\"before/{file}\" alt=\"before\"><i>before</i><i>after</i></figure>\
                 <input type=range min=0 max=100 value=50 aria-label=\"how much of before\">"
            );
        } else {
            out.push_str("</figure><p class=quiet>There is no picture from before.</p>");
        }
        let _ = write!(
            out,
            "<textarea data-about=\"{file}\" placeholder=\"About this picture\"></textarea></section>"
        );
    }
    let new: Vec<&Proof> =
        facts.proofs.iter().filter(|proof| proof.new || proof.holds == Some(false)).collect();
    let old: Vec<&Proof> =
        facts.proofs.iter().filter(|proof| !proof.new && proof.holds != Some(false)).collect();
    out.push_str("<section><h2>What is promised, and tested</h2>");
    list(&mut out, &new, "holds");
    if !facts.bugs.is_empty() {
        out.push_str("<h3>These bugs were built in on purpose, and a test noticed</h3>");
        list(&mut out, &facts.bugs.iter().collect::<Vec<_>>(), "caught");
    }
    if !old.is_empty() {
        let _ = write!(out, "<details><summary>{} older promises of the same parts</summary>", old.len());
        list(&mut out, &old, "holds");
        out.push_str("</details>");
    }
    let _ = write!(
        out,
        "<p class=quiet>Since {}: {}. No speed was measured for this page.</p></section>\
         <section class=say><h2>Your answer</h2><textarea data-about=all placeholder=\"What should change?\"></textarea>\
         <p><button data-says=good>Good</button> <button data-says=change>Change this</button> <span id=sent></span></p>\
         <p class=quiet>An agent reads it with <code>cargo das review {} said</code>.</p></section></main>",
        safe(facts.since),
        safe(if facts.size.is_empty() { "nothing but new files" } else { &facts.size }),
        safe(name)
    );
    out.push_str(SCRIPT);
    out
}

const HEAD: &str = "<!doctype html><html lang=en><meta charset=utf-8><meta name=viewport content=\"width=device-width\">
<style>
:root{color-scheme:light dark;--back:light-dark(#f4f3ef,#16181a);--card:light-dark(#fff,#212427);--ink:light-dark(#1c1e20,#e8e6e1);
--quiet:light-dark(#5c6166,#a0a5aa);--line:light-dark(#d9d7d0,#363a3f);--mark:light-dark(#a33b12,#ff9d73);--good:light-dark(#1c6b3c,#7fd6a0)}
body{margin:0;background:var(--back);color:var(--ink);font:17px/1.5 system-ui,sans-serif}
header,main{max-width:1000px;margin:auto;padding:0 20px}header{padding-top:40px}header p{margin:0;color:var(--quiet)}
h1{font-size:34px;line-height:1.15;margin:4px 0 24px;text-wrap:balance}h2{font-size:20px;margin:0 0 10px}h3{font-size:16px;margin:20px 0 6px}
section{background:var(--card);border:1px solid var(--line);border-radius:8px;padding:20px;margin:0 0 18px}
.first{border-color:var(--mark)}.first h2{color:var(--mark)}ul,ol{margin:0;padding-left:22px}
figure{position:relative;margin:0;--at:50%}figure img{display:block;width:100%;border-radius:4px}
figure .before{position:absolute;inset:0;height:100%;clip-path:inset(0 calc(100% - var(--at)) 0 0)}
figure i{position:absolute;top:10px;background:#000a;color:#fff;padding:1px 9px;border-radius:4px;font-style:normal;font-size:14px}
figure i:first-of-type{left:10px}figure i:last-of-type{right:10px}
input[type=range]{width:100%;margin:10px 0 0}textarea{box-sizing:border-box;width:100%;min-height:64px;margin-top:10px;padding:9px;font:inherit;
color:inherit;background:var(--back);border:1px solid var(--line);border-radius:6px}
button{font:inherit;padding:9px 18px;border:1px solid var(--ink);border-radius:6px;background:var(--ink);color:var(--card);cursor:pointer}
button[data-says=change]{background:none;color:inherit}button:disabled{opacity:.5}
:focus-visible{outline:3px solid var(--mark);outline-offset:2px}
.proof{list-style:none;padding:0}.proof li{padding:5px 0;border-top:1px solid var(--line)}.proof b{display:inline-block;width:76px;color:var(--good)}
.proof .no b,.proof .not b{color:var(--mark)}.quiet,#playing,#sent{color:var(--quiet);font-size:15px}code{overflow-wrap:anywhere}
</style>
";

const SCRIPT: &str = "<script>
const post=(path,body)=>fetch(path,{method:'POST',headers:{'X-Das-Review':'1'},body}).then(async r=>{if(!r.ok)throw Error(await r.text());return r.text()});
document.querySelectorAll('input[type=range]').forEach(r=>r.oninput=()=>r.parentElement.querySelector('figure').style.setProperty('--at',r.value+'%'));
document.querySelectorAll('[data-says]').forEach(b=>b.onclick=async()=>{const sent=document.getElementById('sent');
const all=[...document.querySelectorAll('textarea')].filter(t=>t.value.trim()).map(t=>[t.dataset.about,t.value.trim()]);
if(b.dataset.says=='change'&&!all.length){sent.textContent='Say what should change first.';return}
try{await post('say',JSON.stringify({says:b.dataset.says,about:all}));sent.textContent='Kept. You can close this page.'}
catch(e){sent.textContent='It was not kept: '+e.message}});
const play=document.getElementById('play');if(play)play.onclick=async()=>{const at=document.getElementById('playing');play.disabled=true;
const page=window.open('about:blank');at.textContent='Building it. This can take a few minutes.';
try{const url=await post('play','');if(page)page.location=url;at.innerHTML='It runs at <a href=\"'+url+'\">'+url+'</a>'}
catch(e){page?.close();at.textContent=e.message}play.disabled=false};
</script></html>
";

fn serve(root: &Path, plan: &Plan, folder: &Path, said: &Path) -> Result<(), String> {
    if !folder.join("page.html").exists() {
        return Err("there is no page yet. Leave out the word 'show' to make it".to_owned());
    }
    // Only this computer can reach it.
    let door = TcpListener::bind(("127.0.0.1", PORT))
        .map_err(|error| format!("cannot open port {PORT}: {error}. Is another review shown?"))?;
    println!("Open http://localhost:{PORT}/\nTo end it: Ctrl+C. What people say: {}", said.display());
    for stream in door.incoming().flatten() {
        let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
        thread::scope(|scope| {
            let _ = scope.spawn(|| answer(stream, root, plan, folder, said)).join();
        });
    }
    Ok(())
}

fn answer(mut stream: TcpStream, root: &Path, plan: &Plan, folder: &Path, said: &Path) {
    let Some((head, body)) = asked(&mut stream) else { return };
    let mut words = head.split(' ');
    let (method, path) = (words.next().unwrap_or(""), words.next().unwrap_or(""));
    let header = |name: &str| {
        head.lines()
            .skip(1)
            .filter_map(|line| line.split_once(':'))
            .find(|(own, _)| own.eq_ignore_ascii_case(name))
            .map(|(_, value)| value.trim())
    };
    let ours = [format!("localhost:{PORT}"), format!("127.0.0.1:{PORT}")];
    let at_home = header("host").is_some_and(|host| ours.iter().any(|own| own == host));
    let (status, kind, bytes) = match (method, path) {
        // Other pages in the same browser must not be able to start programs here.
        _ if !at_home => ("403 Forbidden", "text/plain", b"open it as localhost".to_vec()),
        ("POST", _) if header("x-das-review") != Some("1") => ("403 Forbidden", "text/plain", b"no".to_vec()),
        ("POST", "/say") => match keep(said, &body) {
            Ok(()) => ("200 OK", "text/plain", b"kept".to_vec()),
            Err(why) => ("400 Bad Request", "text/plain", why.into_bytes()),
        },
        ("POST", "/play") => match start(root, plan) {
            Ok(url) => ("200 OK", "text/plain", url.into_bytes()),
            Err(why) => ("500 Internal Server Error", "text/plain", why.into_bytes()),
        },
        ("GET", "/") => {
            ("200 OK", "text/html; charset=utf-8", fs::read(folder.join("page.html")).unwrap_or_default())
        }
        ("GET", path) => {
            let picture = path
                .trim_start_matches('/')
                .split_once('/')
                .filter(|(when, file)| ["before", "after"].contains(when) && is_file_name(file));
            match picture.and_then(|(when, file)| fs::read(folder.join(when).join(file)).ok()) {
                Some(bytes) => ("200 OK", "image/png", bytes),
                None => ("404 Not Found", "text/plain", b"it is not here".to_vec()),
            }
        }
        _ => ("405 Method Not Allowed", "text/plain", Vec::new()),
    };
    let head = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {kind}\r\nContent-Length: {}\r\nCache-Control: no-store\r\n\
         Connection: close\r\n\r\n",
        bytes.len()
    );
    let _ = stream.write_all(head.as_bytes()).and_then(|()| stream.write_all(&bytes));
}

/// Head and body of a request, if it is one and not too long.
fn asked(stream: &mut TcpStream) -> Option<(String, Vec<u8>)> {
    let mut all = Vec::new();
    let mut part = [0; 4096];
    loop {
        let end = all.windows(4).position(|four| four == b"\r\n\r\n");
        if let Some(end) = end {
            let head = String::from_utf8_lossy(&all[..end]).into_owned();
            let length = head.lines().find_map(|line| {
                let (name, value) = line.split_once(':')?;
                name.eq_ignore_ascii_case("content-length").then(|| value.trim().parse::<usize>().ok())?
            });
            let length = length.unwrap_or(0);
            if length > LONGEST {
                return None;
            }
            if all.len() >= end + 4 + length {
                return Some((head, all[end + 4..end + 4 + length].to_vec()));
            }
        }
        let count = stream.read(&mut part).ok().filter(|count| *count > 0)?;
        all.extend(&part[..count]);
        if all.len() > LONGEST * 2 {
            return None;
        }
    }
}

/// Writes down what somebody said, as text that people and agents can read.
fn keep(said: &Path, body: &[u8]) -> Result<(), String> {
    #[derive(serde::Deserialize)]
    struct Said {
        says: String,
        about: Vec<(String, String)>,
    }
    let Said { says, about } = serde_json::from_slice(body).map_err(|error| error.to_string())?;
    let says = if says == "good" { "good" } else { "change this" };
    let at = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |since| since.as_secs());
    let mut text = format!("== {says} (at {at} s since 1970)\n");
    for (what, words) in about {
        let _ = writeln!(text, "{}: {}", what.replace('\n', " "), words.replace('\n', "\n  "));
    }
    let file = fs::OpenOptions::new().create(true).append(true).open(said);
    file.and_then(|mut file| file.write_all(text.as_bytes())).map_err(|error| error.to_string())?;
    print!("{text}");
    Ok(())
}

/// Starts the game of a review, and brings whoever comes to where there is something to see.
fn start(root: &Path, plan: &Plan) -> Result<String, String> {
    let game = plan.game.as_deref().ok_or("this review has no game to play")?;
    let url = format!("http://localhost:{PLAYS_AT}/");
    let open = || TcpStream::connect(("127.0.0.1", PLAYS_AT)).is_ok();
    if open() {
        return Err(format!("something runs on port {PLAYS_AT} already. End it with: cargo das stop"));
    }
    let mut child = Command::new("cargo")
        .args(["das", "play", game, &PLAYS_AT.to_string()])
        .current_dir(root)
        .stdin(Stdio::null())
        .spawn()
        .map_err(|error| error.to_string())?;
    let began = Instant::now();
    while !open() {
        if child.try_wait().is_ok_and(|ended| ended.is_some()) {
            return Err(format!("{game} did not start. What it said is where the review was started"));
        }
        if began.elapsed() > Duration::from_mins(15) {
            let _ = child.kill();
            return Err(format!("{game} did not start within 15 minutes"));
        }
        thread::sleep(Duration::from_millis(300));
    }
    let first = plan.first.clone();
    thread::spawn(move || {
        for words in first {
            // Nobody is there before the page has loaded.
            for _ in 0..120 {
                thread::sleep(Duration::from_secs(1));
                if play::command(PLAYS_AT, &words).is_ok() {
                    break;
                }
            }
        }
        let _ = child.wait();
    });
    Ok(url)
}

#[cfg(test)]
mod tests {
    use super::*;

    const PLAN: &str = "# a comment\ntitle Ships <fly>\nask Does it feel right?\ntake shot model=a.model name=a\n\
                        picture a.png The ship\nplay farreach\nfirst edit me Spot.at=1,2,3\nnote Nobody measured it";

    #[test]
    fn a_plan_is_read_and_mistakes_are_explained() {
        let plan = Plan::read(PLAN).unwrap();
        assert_eq!((plan.level.as_str(), plan.since.as_str()), ("glance", "HEAD"));
        assert_eq!(plan.pictures, [("a.png".to_owned(), "The ship".to_owned())]);
        assert_eq!(plan.first, ["edit me Spot.at=1,2,3"]);
        for (text, why) in [
            ("title a", "'ask'"),
            ("title a\nask b\npicture ../x.png", "line 3: a picture is"),
            ("titel a", "line 1: 'titel' is not known"),
            ("level high", "glance, play or decide"),
            ("since --output=x", "needs a commit"),
        ] {
            let problem = Plan::read(text).unwrap_err();
            assert!(problem.contains(why), "{problem}");
        }
    }

    #[test]
    fn a_page_says_first_what_is_wrong() {
        let proof = |says: &str, new, holds| Proof { says: says.to_owned(), new, holds };
        let facts = Facts {
            since: "abc",
            all_passed: false,
            proofs: vec![proof("Old one", false, Some(true)), proof("New one", true, None)],
            bugs: vec![proof("Ships sink", true, Some(false))],
            weaker: vec!["a.rs: assert!(x < 1);".to_owned()],
            size: String::new(),
        };
        let page = written("fly", &Plan::read(PLAN).unwrap(), &facts, |when, _| when == "after");
        let at = |text: &str| page.find(text).unwrap_or_else(|| panic!("no '{text}'"));
        assert!(at("1 planted bugs") < at("Some tests failed"));
        assert!(at("Nobody measured it") < at("What to judge"));
        assert!(at("assert!(x &lt; 1);") < at("What to judge"));
        assert!(at("not run</b> New one") < at("1 older promises"));
        assert!(page.contains("Ships &lt;fly&gt;") && page.contains("There is no picture from before"));
    }

    #[test]
    fn checks_that_went_away_are_named() {
        let diff = "--- a/crates/x/tests/a.rs\n+++ b/crates/x/tests/a.rs\n-    assert!(off < 0.1);\n+    assert!(off < 0.9);\n\
                    -fn it_holds() {\n-    assert!(same);\n+        assert!(same);\n--- a/crates/x/src/lib.rs\n-    let a = 1;\n";
        assert_eq!(
            weaker(diff),
            ["crates/x/tests/a.rs: assert!(off < 0.1);", "crates/x/tests/a.rs: fn it_holds() {"]
        );
    }

    #[test]
    fn what_people_say_is_kept() {
        let file = std::env::temp_dir().join(format!("das-said-{}", std::process::id()));
        keep(&file, br#"{"says":"change","about":[["a.png","too dark\nand small"]]}"#).unwrap();
        let text = fs::read_to_string(&file).unwrap();
        fs::remove_file(&file).unwrap();
        assert!(
            text.starts_with("== change this") && text.ends_with("a.png: too dark\n  and small\n"),
            "{text}"
        );
        assert!(keep(&file, b"nonsense").is_err() && !file.exists());
        assert_eq!(in_words("tests::a_ship_holds"), "A ship holds");
    }
}
