//! Keeps a world on disk. One world is one SQLite database, and beside it lies a folder with copies of older days.
//!
//! The world itself never waits for the disk: [`Keeper::write`] hands over what changed and returns. Another thread
//! writes it, all of one moment or nothing, so whatever happens to the machine, the file holds a world as it once was.
//!
//! Why SQLite, although we write nearly everything ourselves: losing a world is the worst mistake a server can make, and
//! SQLite is the most tested file format there is. It is in the public domain, and it is built in, so there is nothing to
//! install.

mod copies;
mod people;

use das_entity::{Changes, Piece, Whole};
use rusqlite::{Connection, ErrorCode, OpenFlags, params};
use std::{
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex,
        atomic::{AtomicU64, Ordering},
        mpsc::{Receiver, Sender, channel},
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

pub use copies::copies_of;
pub use people::{Known, People};

/// "dasw", so that nobody mistakes another database for a world.
const MARK: i32 = 0x6461_7377;
/// How the tables look. Not to be confused with the version of a game.
const FORMAT: i32 = 1;
/// A copy is made this often.
const COPY_EVERY: Duration = Duration::from_secs(3600);

const TABLES: &str = "
create table about (name text primary key, value) without rowid;
create table versions (number integer primary key, bytes blob not null);
create table lives (number integer primary key, bytes blob not null);
create table pieces (entity integer, kind integer, block integer, bytes blob not null,
    primary key (entity, kind, block)) without rowid;
";

/// A world as it was found on disk.
#[derive(Clone, Debug, PartialEq)]
pub struct Found {
    pub world: Whole,
    /// The version of the game that wrote it.
    pub version: u32,
}

enum Order {
    Write(Changes),
    /// Says when everything before it is on the disk.
    Done(Sender<()>),
}

/// How it is going, for whoever watches the server.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Progress {
    /// Changes that were handed over and are not on the disk yet.
    pub waiting: u64,
    pub written: u64,
    /// Seconds that the last one took.
    pub seconds: f64,
}

#[derive(Default)]
struct Shared {
    handed_over: AtomicU64,
    written: AtomicU64,
    nanos: AtomicU64,
    problem: Mutex<Option<String>>,
}

/// An open world on disk.
pub struct Keeper {
    orders: Option<Sender<Order>>,
    thread: Option<JoinHandle<()>>,
    shared: Arc<Shared>,
}

impl Keeper {
    /// Opens the world in this file, or makes a new one. Nobody else can open it until the keeper is gone. `version` is
    /// that of the game. If the file is from an older one, a copy is made before anything changes.
    pub fn open(path: &Path, game: &str, version: u32) -> Result<(Self, Option<Found>), String> {
        let problem = |what: String| format!("cannot keep the world in {}: {what}", path.display());
        if let Some(folder) = path.parent() {
            std::fs::create_dir_all(folder).map_err(|error| problem(error.to_string()))?;
        }
        let base = Connection::open(path).map_err(|error| problem(explain(&error)))?;
        let found = prepare(&base, game, version).map_err(|what| {
            let mut words = problem(what);
            if let Some(copy) = copies_of(path).last() {
                words += &format!("\nThe newest copy is {}. To go back to it, stop the server and put it in place of the world.", copy.display());
            }
            words
        })?;
        if found.as_ref().is_some_and(|found| found.version != version) {
            copies::make(&base, path).map_err(problem)?;
        }
        base.execute("insert or replace into about values ('version', ?1)", [version])
            .map_err(|error| problem(explain(&error)))?;
        let (send, orders) = channel();
        let shared = Arc::new(Shared::default());
        let (own, path) = (shared.clone(), path.to_owned());
        let thread = thread::Builder::new()
            .name("keeper".to_owned())
            .spawn(move || work(base, &path, &orders, &own))
            .map_err(|error| error.to_string())?;
        Ok((Self { orders: Some(send), thread: Some(thread), shared }, found))
    }

    /// Hands over what changed, and returns at once.
    pub fn write(&self, changes: Changes) {
        self.shared.handed_over.fetch_add(1, Ordering::Relaxed);
        self.order(Order::Write(changes));
    }

    fn order(&self, order: Order) {
        // If the thread has ended, there is a problem, and `problem` says which.
        let _ = self.orders.as_ref().map(|orders| orders.send(order));
    }

    /// Waits until everything is on the disk.
    pub fn finish(&self) -> Result<(), String> {
        let (tell, done) = channel();
        self.order(Order::Done(tell));
        let _ = done.recv();
        self.problem().map_or(Ok(()), Err)
    }

    pub fn progress(&self) -> Progress {
        let written = self.shared.written.load(Ordering::Relaxed);
        let waiting = self.shared.handed_over.load(Ordering::Relaxed) - written;
        let seconds = self.shared.nanos.load(Ordering::Relaxed) as f64 / 1e9;
        Progress { waiting, written, seconds }
    }

    /// Why nothing is written any more, such as a full disk. The world goes on, but it is not kept.
    pub fn problem(&self) -> Option<String> {
        self.shared.problem.lock().expect("nobody panics with it").clone()
    }
}

impl Drop for Keeper {
    /// Everything that was handed over is still written.
    fn drop(&mut self) {
        self.orders = None;
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// Reads a world without changing it, and without a server.
pub fn read(path: &Path) -> Result<Found, String> {
    let problem = |what: String| format!("cannot read the world in {}: {what}", path.display());
    let base = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)
        .map_err(|error| problem(explain(&error)))?;
    check(&base).and_then(|()| load(&base)).map_err(problem)
}

fn explain(error: &rusqlite::Error) -> String {
    match error.sqlite_error_code() {
        Some(ErrorCode::DatabaseBusy | ErrorCode::DatabaseLocked) => {
            "another server has it open. Stop that one first, or use another file".to_owned()
        }
        Some(ErrorCode::NotADatabase) => "this file is not a world".to_owned(),
        Some(ErrorCode::DatabaseCorrupt) => "the file is damaged".to_owned(),
        Some(ErrorCode::DiskFull) => "the disk is full".to_owned(),
        Some(ErrorCode::ReadOnly | ErrorCode::PermissionDenied | ErrorCode::CannotOpen) => {
            format!("it cannot be opened for writing ({error})")
        }
        _ => error.to_string(),
    }
}

fn number(base: &Connection, name: &str) -> Result<i32, String> {
    base.query_row(&format!("pragma {name}"), [], |row| row.get(0)).map_err(|error| explain(&error))
}

fn check(base: &Connection) -> Result<(), String> {
    if number(base, "application_id")? != MARK {
        return Err("this file is not a world".to_owned());
    }
    let format = number(base, "user_version")?;
    if format != FORMAT {
        return Err(format!("it is of format {format}, and this engine reads {FORMAT}. Use a newer engine"));
    }
    let answer: String =
        base.query_row("pragma quick_check(1)", [], |row| row.get(0)).map_err(|error| explain(&error))?;
    if answer == "ok" { Ok(()) } else { Err(format!("the file is damaged: {answer}")) }
}

/// Makes the tables of a new world, or reads an old one.
fn prepare(base: &Connection, game: &str, version: u32) -> Result<Option<Found>, String> {
    let run = |text: &str| base.execute_batch(text).map_err(|error| explain(&error));
    // `secure_delete` writes zeros over what is deleted. A deleted account must not still be readable in the file.
    #[cfg(not(fault = "deleted_things_stay_in_the_file"))]
    run("pragma secure_delete = on;")?;
    run("pragma locking_mode = exclusive; pragma journal_mode = wal; pragma synchronous = full;")?;
    let tables: u32 = base
        .query_row("select count(*) from sqlite_schema", [], |row| row.get(0))
        .map_err(|error| explain(&error))?;
    if tables == 0 {
        run(&format!(
            "begin; pragma application_id = {MARK}; pragma user_version = {FORMAT}; {TABLES} commit;"
        ))?;
        base.execute("insert into about values ('game', ?1)", [game]).map_err(|error| explain(&error))?;
        return Ok(None);
    }
    check(base)?;
    let of: String = base
        .query_row("select value from about where name = 'game'", [], |row| row.get(0))
        .map_err(|error| explain(&error))?;
    if of != game {
        return Err(format!("it is a world of {of}, and this is {game}"));
    }
    let found = load(base)?;
    if found.version > version {
        return Err(format!(
            "it was last used by version {} of {game}, and this is version {version}. Use a newer game",
            found.version
        ));
    }
    // Nothing was written before the first server stopped.
    Ok((found.world.tick > 0).then_some(found))
}

fn load(base: &Connection) -> Result<Found, String> {
    let all = || -> rusqlite::Result<Found> {
        let about = |name: &str| -> rusqlite::Result<u32> {
            let found = base.query_row("select value from about where name = ?1", [name], |row| row.get(0));
            if matches!(found, Err(rusqlite::Error::QueryReturnedNoRows)) { Ok(0) } else { found }
        };
        let mut world = Whole { tick: about("tick")?, ..Whole::default() };
        for (table, into) in [("versions", &mut world.versions), ("lives", &mut world.lives)] {
            let mut rows = base.prepare(&format!("select number, bytes from {table} order by number"))?;
            for row in rows.query_map([], |row| Ok((row.get(0)?, row.get(1)?)))? {
                let (number, bytes) = row?;
                into.insert(number, bytes);
            }
        }
        let mut rows = base.prepare("select entity, kind, block, bytes from pieces")?;
        let pieces = rows.query_map([], |row| {
            let entity = row.get::<_, i64>(0)?.cast_unsigned();
            Ok((Piece { entity, kind: row.get(1)?, block: row.get(2)? }, row.get(3)?))
        })?;
        for piece in pieces {
            let (piece, bytes) = piece?;
            world.pieces.insert(piece, bytes);
        }
        Ok(Found { world, version: about("version")? })
    };
    all().map_err(|error| explain(&error))
}

/// The thread that writes.
fn work(mut base: Connection, path: &Path, orders: &Receiver<Order>, shared: &Shared) {
    let fail = |problem: String| {
        *shared.problem.lock().expect("nobody panics with it") = Some(problem);
    };
    let mut copied = Instant::now();
    for order in orders {
        match order {
            Order::Write(changes) => {
                let start = Instant::now();
                // Without this one the next ones make no sense either, so all of it is tried again until it works.
                while let Err(error) = store(&mut base, &changes) {
                    fail(format!("the world is not being kept in {}: {}", path.display(), explain(&error)));
                    if start.elapsed() > Duration::from_secs(60) {
                        return;
                    }
                    thread::sleep(Duration::from_millis(500));
                }
                *shared.problem.lock().expect("nobody panics with it") = None;
                shared.nanos.store(start.elapsed().as_nanos() as u64, Ordering::Relaxed);
                shared.written.fetch_add(1, Ordering::Relaxed);
                if copied.elapsed() > COPY_EVERY {
                    copied = Instant::now();
                    if let Err(problem) = copies::make(&base, path) {
                        fail(problem);
                    }
                }
            }
            Order::Done(tell) => drop(tell.send(())),
        }
    }
}

/// All of it or nothing.
fn store(base: &mut Connection, changes: &Changes) -> rusqlite::Result<()> {
    let all = base.transaction()?;
    {
        let mut gone = all.prepare("delete from pieces where entity = ?1 and kind = ?2 and block = ?3")?;
        for piece in &changes.gone {
            gone.execute(params![piece.entity.cast_signed(), piece.kind, piece.block])?;
        }
        let mut put = all.prepare("insert or replace into pieces values (?1, ?2, ?3, ?4)")?;
        for (piece, bytes) in &changes.put {
            #[cfg(fault = "half_a_moment_is_kept")]
            if piece.entity % 16 == 5 && changes.put.len() > 1 {
                continue;
            }
            put.execute(params![piece.entity.cast_signed(), piece.kind, piece.block, bytes])?;
        }
        for (table, rows) in [("versions", &changes.versions), ("lives", &changes.lives)] {
            let mut put = all.prepare(&format!("insert or replace into {table} values (?1, ?2)"))?;
            for (number, bytes) in rows {
                put.execute(params![number, bytes])?;
            }
        }
        all.prepare("insert or replace into about values ('tick', ?1)")?.execute([changes.tick])?;
    }
    all.commit()
}

/// Where the copies of a world lie.
fn folder_of(path: &Path) -> PathBuf {
    let mut name = path.file_name().unwrap_or_default().to_owned();
    name.push(".copies");
    path.with_file_name(name)
}
