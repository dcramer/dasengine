//! A new version takes over while people play.
#![cfg(feature = "serve")]
#![cfg(unix)]

mod online;

use das_server::{Settings, serve};
use online::{Online, PairRules, ask};
use std::{
    fs,
    net::TcpStream,
    path::PathBuf,
    process::{Child, Command},
    time::{Duration, Instant},
};

/// Not a test by itself. It is the server program, which starts itself again.
#[test]
#[ignore = "only runs inside another test"]
fn server_program() {
    let Ok(folder) = std::env::var("DAS_TEST_FOLDER") else { return };
    let folder = PathBuf::from(folder);
    let keeps = folder.join("keeps").exists();
    serve::<PairRules>(Settings {
        address: fs::read_to_string(folder.join("address")).unwrap(),
        files: folder.clone(),
        reports: None,
        quick: None,
        tools: true,
        names: Vec::new(),
        keep: keeps.then(|| folder.join("test.world")),
        worlds: if keeps { 1 } else { 3 },
        people: Some(folder.join("test.people")),
        here: 0,
        neighbours: Vec::new(),
        secret: String::new(),
        finish: 60.0,
    })
    .unwrap();
}

fn program(folder: &PathBuf) -> Child {
    let mut program = Command::new(std::env::current_exe().unwrap());
    program.args(["--ignored", "--exact", "server_program", "--nocapture"]).env("DAS_TEST_FOLDER", folder);
    program.spawn().unwrap()
}

struct Server {
    child: Child,
    folder: PathBuf,
    address: String,
}

impl Server {
    fn start(name: &str, port: u16, keeps: bool) -> Self {
        let folder = std::env::temp_dir().join(format!("das_server-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).unwrap();
        let address = format!("127.0.0.1:{port}");
        fs::write(folder.join("address"), &address).unwrap();
        fs::write(folder.join("version"), "1").unwrap();
        if keeps {
            fs::write(folder.join("keeps"), "").unwrap();
        }
        let child = program(&folder);
        let server = Self { child, folder, address };
        wait("the server listens", || TcpStream::connect(&server.address).is_ok());
        server
    }

    fn again(&self) -> Child {
        program(&self.folder)
    }

    fn signal(&self, name: &str) {
        let id = self.child.id().to_string();
        assert!(Command::new("kill").args([&format!("-{name}"), &id]).status().unwrap().success());
    }

    /// Puts this version in place and lets it take over.
    fn update(&self, version: &str) {
        fs::write(self.folder.join("version"), version).unwrap();
        self.signal("HUP");
    }

    /// The version that answers new visitors. Empty if none does, as in the moment when one takes over.
    fn version(&self) -> String {
        let list = ask(&self.address, "look with Version");
        let body = list.split("\r\n\r\n").nth(1).unwrap_or_default();
        let is_entity =
            |word: &&str| word.len() > 1 && word[1..].parse::<u32>().is_ok() && word.starts_with('e');
        let Some(who) = body.split(|c: char| !c.is_alphanumeric()).find(is_entity) else {
            return String::new();
        };
        let answer = ask(&self.address, &format!("look {who}"));
        let Some((_, after)) = answer.split_once("number") else { return String::new() };
        let digits = after.trim_start_matches(|c: char| !c.is_ascii_digit());
        digits.chars().take_while(char::is_ascii_digit).collect()
    }

    /// Stops it like a system that shuts down, and checks that all of it has ended well.
    fn stop(mut self) {
        self.signal("TERM");
        let mut ended = None;
        wait("the server ends", || {
            ended = self.child.try_wait().unwrap();
            ended.is_some()
        });
        assert!(ended.unwrap().success());
        assert!(TcpStream::connect(&self.address).is_err(), "something still listens");
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        // Not `kill`: the versions it has started would stay.
        if self.child.try_wait().is_ok_and(|status| status.is_none()) {
            self.signal("TERM");
        }
        let _ = self.child.wait();
        let _ = fs::remove_dir_all(&self.folder);
    }
}

fn wait(what: &str, mut done: impl FnMut() -> bool) {
    let start = Instant::now();
    while !done() {
        assert!(start.elapsed() < Duration::from_secs(60), "waited too long until {what}");
        std::thread::sleep(Duration::from_millis(30));
    }
}

#[test]
fn an_update_turns_nobody_away_and_lets_matches_end() {
    let server = Server::start("update", 17821, false);
    let mut ann = Online::come(&server.address, 1, "");
    assert_eq!(server.version(), "1");
    server.update("2");
    // Somebody comes at every moment of the change. Not one of them is refused.
    let start = Instant::now();
    let mut came = 0;
    while start.elapsed() < Duration::from_secs(3) {
        drop(TcpStream::connect(&server.address).expect("nobody is refused"));
        came += 1;
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(came > 50, "{came}");
    wait("the new version answers", || server.version() == "2");
    // The match of the old version goes on beside it, and new people come to the new one.
    // For a while, because what was sent earlier still waits to be read.
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(2) {
        ann.hear();
        assert!(!ann.session.back_soon, "the match has ended");
    }
    let bob = Online::come(&server.address, 2, "");
    assert_ne!(bob.session.invitation, ann.session.invitation);

    fs::write(server.folder.join("round-over"), "").unwrap();
    while !ann.session.back_soon {
        ann.hear();
    }
    let ann = Online::come(&server.address, 1, "");
    assert_eq!(ann.session.invitation, bob.session.invitation, "they are together again");
    server.stop();
}

#[test]
fn a_new_version_that_does_not_start_changes_nothing() {
    for (keeps, port) in [(false, 17822), (true, 17823)] {
        let server = Server::start(if keeps { "broken-kept" } else { "broken" }, port, keeps);
        let mut ann = Online::come(&server.address, 1, "");
        server.update("none");
        std::thread::sleep(Duration::from_secs(1));
        wait("the old version answers", || server.version() == "1");
        if keeps {
            // Its world had to close for a moment.
            while !ann.session.back_soon {
                ann.hear();
            }
            ann = Online::come(&server.address, 1, "");
        }
        (0..20).for_each(|_| ann.hear());
        assert!(!ann.session.back_soon && ann.session.refused.is_none());
        // Once it is repaired it can take over.
        server.update("3");
        if keeps {
            // The world itself stays, with what the first version put there.
            std::thread::sleep(Duration::from_secs(1));
            wait("the new version answers", || server.version() == "1");
        } else {
            wait("the new version answers", || server.version() == "3");
        }
        server.stop();
    }
}

#[test]
fn how_good_somebody_is_outlives_the_server_but_not_their_account() {
    let known = |server: &Server, key: u8| {
        let people = das_keep::People::open(Some(&server.folder.join("test.people"))).unwrap();
        people.of(das_server::Account::of(&[key; 16]).0)
    };
    let mut server = Server::start("people", 20_742, false);
    let (mut first, second) = (Online::come(&server.address, 1, ""), Online::come(&server.address, 2, ""));
    assert_eq!(known(&server, 1), None);
    fs::write(server.folder.join("match-over"), "").unwrap();
    wait("the match is remembered", || known(&server, 2).is_some());
    let (won, lost) = (known(&server, 1).unwrap(), known(&server, 2).unwrap());
    assert!(won[0] > 27.0 && lost[0] < 23.0, "{won:?} and {lost:?}");
    // The server ends, and another one starts with the same file.
    server.signal("INT");
    wait("the server ends", || server.child.try_wait().unwrap().is_some());
    drop((
        second,
        std::mem::replace(&mut first, {
            server.child = server.again();
            wait("the server listens", || TcpStream::connect(&server.address).is_ok());
            Online::come(&server.address, 1, "")
        }),
    ));
    let told = ask(&server.address, &format!("look {}", first.session.me));
    let guess =
        told.split("guess").nth(1).and_then(|rest| rest.split_whitespace().next()).unwrap_or_default();
    assert!((guess.parse::<f32>().unwrap_or(0.0) - won[0]).abs() < 0.01, "{told}");
    first.say(&das_net::FromPlayer::Forget.to_bytes());
    wait("they are forgotten", || known(&server, 1).is_none());
    assert!(known(&server, 2).is_some());
}

/// While somebody works on a game. Players would lose their match over a new colour.
#[test]
fn a_page_with_older_code_is_told_to_load_again() {
    let server = Server::start("pages", 20_741, false);
    let page =
        |version: &str| fs::write(server.folder.join("index.html"), format!("<meta content=\"{version}\">"));
    page("1a").unwrap();
    let outdated = |with: &str| Online::come(&server.address, 9, with).session.outdated;
    assert!(!outdated("&page=1a") && !outdated(""));
    page("2b").unwrap();
    assert!(outdated("&page=1a") && !outdated("&page=2b"));
}
