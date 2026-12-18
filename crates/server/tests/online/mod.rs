//! A small game on a real server, and people who reach it over the network.
#![allow(dead_code)] // Not every test uses all of it.

use das_client::Session;
use das_entity::{Entity, World, component};
use das_game::Game;
use das_place::Spot;
use das_server::{Account, MatchOver, Rules, Visitor};
use std::{
    io::{self, Read, Write},
    net::TcpStream,
    path::Path,
    sync::OnceLock,
    time::Duration,
};

component! { pub struct Version { number: u32 = 0 } }
component! { pub struct Still { spare: u32 = 0 } }

pub struct Pair;
impl Game for Pair {
    const NAME: &'static str = "Pair";
    type Input = Still;
    fn register(_: &mut World) {}
    fn act(_: &mut World, _: Entity, _: &Still, _: f32) {}
}

pub struct PairRules;
impl Rules for PairRules {
    type Game = Pair;
    const MOST_PLAYERS: usize = 2;
    /// The version of the program is what a file says. One of them is broken.
    fn start(world: &mut World) {
        let Ok(folder) = std::env::var("DAS_TEST_FOLDER") else { return };
        // A program stays the version it was when it started.
        static VERSION: OnceLock<u32> = OnceLock::new();
        let number = *VERSION.get_or_init(|| {
            let text = std::fs::read_to_string(Path::new(&folder).join("version")).unwrap();
            text.trim().parse().expect("a broken version")
        });
        world.spawn(Version { number });
    }
    fn join(world: &mut World, _: Account) -> Entity {
        world.spawn(Spot::default())
    }

    /// A match is decided when a file says so. Whoever came first has won.
    fn tick(world: &mut World, _: f32) {
        let Ok(folder) = std::env::var("DAS_TEST_FOLDER") else { return };
        if world.tick.is_multiple_of(10)
            && std::fs::remove_file(Path::new(&folder).join("match-over")).is_ok()
        {
            let mut players: Vec<_> = world.view::<&Visitor>().map(|(who, _)| who).collect();
            players.sort_unstable();
            world.tell(MatchOver { sides: players.into_iter().map(|who| vec![who]).collect(), draw: false });
        }
    }

    /// A round lasts until a file says so.
    fn may_end_now(_: &World) -> bool {
        std::env::var("DAS_TEST_FOLDER").is_ok_and(|folder| Path::new(&folder).join("round-over").exists())
    }
}

/// Somebody with a real connection.
pub struct Online {
    pub stream: TcpStream,
    pub session: Session<Pair>,
}

impl Online {
    /// Like a page, it tries again when the connection ends before the server has answered.
    pub fn come(address: &str, key: u8, with: &str) -> Self {
        let mut tries = 0;
        loop {
            match Self::try_to_come(address, key, with) {
                Ok(online) => return online,
                Err(problem) => assert!(tries < 5, "{problem}"),
            }
            tries += 1;
            std::thread::sleep(Duration::from_millis(200));
        }
    }

    /// `with` is an invitation, and may be followed by `&page=` and the version of the page.
    fn try_to_come(address: &str, key: u8, with: &str) -> io::Result<Self> {
        let mut stream = TcpStream::connect(address)?;
        stream.set_read_timeout(Some(Duration::from_secs(20)))?;
        write!(
            stream,
            "GET /play?with={with} HTTP/1.1\r\nHost: {address}\r\nOrigin: http://{address}\r\nSec-WebSocket-Key: a\r\n\r\n"
        )?;
        let mut head = Vec::new();
        while !head.ends_with(b"\r\n\r\n") {
            let mut byte = [0];
            stream.read_exact(&mut byte)?;
            head.push(byte[0]);
        }
        let mut session = Session::new();
        session.key = [key; 16];
        // A browser hides what it sends, here behind zeros.
        let hello = session.hello();
        stream.write_all(&[0x82, 0x80 | hello.len() as u8, 0, 0, 0, 0])?;
        stream.write_all(&hello)?;
        let mut online = Self { stream, session };
        while online.session.me.is_none() && online.session.refused.is_none() && !online.session.outdated {
            online.try_to_hear()?;
        }
        Ok(online)
    }

    pub fn say(&mut self, message: &[u8]) {
        self.stream.write_all(&[0x82, 0x80 | message.len() as u8, 0, 0, 0, 0]).unwrap();
        self.stream.write_all(message).unwrap();
    }

    pub fn hear(&mut self) {
        self.try_to_hear().unwrap();
    }

    fn try_to_hear(&mut self) -> io::Result<()> {
        let mut head = [0; 2];
        self.stream.read_exact(&mut head)?;
        let length = match head[1] {
            126 => {
                let mut long = [0; 2];
                self.stream.read_exact(&mut long)?;
                usize::from(u16::from_be_bytes(long))
            }
            short => usize::from(short),
        };
        let mut message = vec![0; length];
        self.stream.read_exact(&mut message)?;
        self.session.receive(&message, 0.0).unwrap();
        Ok(())
    }
}

pub fn ask(address: &str, command: &str) -> String {
    let length = command.len();
    request(
        address,
        &format!(
            "POST /command HTTP/1.1\r\nHost: {address}\r\nX-Das-Tool: 1\r\nContent-Length: {length}\r\n\r\n{command}"
        ),
    )
}

/// What a browser gets for a path.
pub fn open(address: &str, path: &str) -> String {
    request(address, &format!("GET {path} HTTP/1.1\r\nHost: {address}\r\n\r\n"))
}

/// What a page of `site` gets when it asks the map for something.
#[allow(dead_code, reason = "not every test has a map")]
pub fn ask_map(address: &str, site: &str, command: &str) -> String {
    let length = command.len();
    request(
        address,
        &format!(
            "POST /map/command HTTP/1.1\r\nHost: {address}\r\nOrigin: {site}\r\nContent-Length: {length}\r\n\r\n{command}"
        ),
    )
}

fn request(address: &str, text: &str) -> String {
    let mut stream = TcpStream::connect(address).unwrap();
    stream.write_all(text.as_bytes()).unwrap();
    stream.set_read_timeout(Some(Duration::from_millis(1500))).unwrap();
    let mut answer = Vec::new();
    // The connection stays open, so this ends when nothing more comes.
    let _ = stream.read_to_end(&mut answer);
    String::from_utf8_lossy(&answer).into_owned()
}
