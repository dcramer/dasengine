//! Puts a [`Host`] on the web: the page's files, and a WebSocket for each player.

use crate::Skill;
use crate::{
    files::{Cut, Files, Found},
    hall::{Hall, Way},
    host::{Goodbyes, Host, Rules},
    link::{Link, OtherEnd, link},
    neighbours::{self, MOST_BYTES, Neighbour, Parcel, Silence, bring, is_there, same},
    quick::{Asked, Door, Listener, Quick},
    stop,
    tools::{Pace, Tools},
    travel::{Answer, Here},
    update,
};
use das_entity::World;
use das_game::{Game, seconds_per_tick};
use das_keep::{Keeper, People, Progress};
use das_net::{Account, FromPlayer, ToPlayer, name_from, name_of, websocket};
use std::{
    collections::{VecDeque, hash_map::RandomState},
    hash::{BuildHasher, Hasher},
    io::{self, BufRead, BufReader, Read, Write},
    net::{TcpListener, TcpStream},
    path::{Path, PathBuf},
    process::Child,
    sync::{
        Arc, Mutex, MutexGuard, PoisonError,
        atomic::{AtomicU8, Ordering},
        mpsc::{Receiver, RecvTimeoutError, Sender, SyncSender, channel},
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

/// How to serve a game.
#[derive(Clone, Debug)]
pub struct Settings {
    /// Where to listen, such as `127.0.0.1:7000`.
    pub address: String,
    /// The folder with the page.
    pub files: PathBuf,
    /// Where players also come in by WebTransport, which does not wait for lost packets.
    pub quick: Option<Quick>,
    /// Test pages may leave their pictures and numbers here.
    pub reports: Option<PathBuf>,
    /// Lets programs on this computer look at the world and change it, and remembers the last minutes. For
    /// making a game, never for a public server.
    pub tools: bool,
    /// Names the page may be opened under, besides this computer's own.
    pub names: Vec<String>,
    /// The file that keeps the world, also while no server runs. Without one it begins anew every time.
    pub keep: Option<PathBuf>,
    /// How many worlds may run at a time. A new one starts when the others are full, and ends when nobody is left.
    pub worlds: usize,
    /// The file that remembers how good people are. Without one that is forgotten when the server ends.
    pub people: Option<PathBuf>,
    /// The name of this server for its neighbours, up to 8 letters. See [`Depart`](crate::Depart).
    pub here: u64,
    /// Other servers that run a part of the same world.
    pub neighbours: Vec<Neighbour>,
    /// What neighbours show each other. At least 16 characters.
    pub secret: String,
    /// After an update, worlds of the old version may go on for this many seconds until [`Rules::may_end_now`].
    pub finish: f64,
}

fn seconds() -> f64 {
    use std::sync::OnceLock;
    static START: OnceLock<Instant> = OnceLock::new();
    START.get_or_init(Instant::now).elapsed().as_secs_f64()
}

/// Seconds between two times that the world is kept. More often after a [`KeepNow`](crate::KeepNow).
const KEEP_EVERY: f64 = 5.0;

/// A world, and the file that keeps it.
fn open<R: Rules>(keep: Option<&Path>, here: u64) -> Result<(Host<R>, Option<Keeper>), String> {
    let Some(path) = keep else { return Ok((Host::named(here), None)) };
    let (keeper, found) = Keeper::open(path, R::Game::NAME, R::VERSION)?;
    let host = match found {
        Some(found) => {
            println!("Going on with the world in {}, at tick {}", path.display(), found.world.tick);
            Host::from_kept(&found.world, found.version)?
        }
        None => Host::named(here),
    };
    let kept = host.world.only::<Here>().map_or(0, |who| host.world.get_or_default::<Here>(who).name);
    if kept != here {
        let (kept, here) = (name_from(kept), name_from(here));
        return Err(format!(
            "the world in {} belongs to a server with --here \"{kept}\", not \"{here}\"",
            path.display()
        ));
    }
    Ok((host, Some(keeper)))
}

fn check_neighbours(settings: &Settings) -> Result<(), String> {
    if settings.neighbours.is_empty() {
        return Ok(());
    }
    if settings.here == 0 || settings.neighbours.iter().any(|other| other.name == settings.here) {
        return Err("a server with a --neighbour needs a name of its own: --here sol".to_owned());
    }
    if settings.worlds != 1 {
        return Err("servers with a --neighbour share one world, so leave out --worlds".to_owned());
    }
    let plain = settings.secret.bytes().all(|c| c.is_ascii_graphic());
    if settings.secret.len() < 16 || !plain {
        return Err("neighbours need the same secret of 16 or more letters and digits. Put it into a file, and give that with --secret file".to_owned());
    }
    Ok(())
}

/// Runs until somebody stops the program. The world is kept before it ends. The signal `HUP` starts the program again, as
/// after an update, without turning anybody away.
pub fn serve<R: Rules>(settings: Settings) -> io::Result<()> {
    let bind = || {
        TcpListener::bind(&settings.address).map_err(|error| {
            io::Error::new(error.kind(), format!("cannot listen on {}: {error}", settings.address))
        })
    };
    let listener = Arc::new(update::inherited().map_or_else(bind, Ok)?);
    // Before anybody can connect, so that whoever waits for a new version is not let into nothing.
    if settings.keep.is_some() && settings.worlds != 1 {
        let why =
            "--keep is for one world that lives on, and --worlds for many that end. Leave one of them out";
        return Err(io::Error::other(why));
    }
    check_neighbours(&settings).map_err(io::Error::other)?;
    let mut world = open::<R>(settings.keep.as_deref(), settings.here).map_err(io::Error::other)?;
    stop::listen();
    let people = People::open(settings.people.as_deref()).map_err(io::Error::other)?;
    let worlds = Worlds::new::<R>(&settings, listener.clone(), people);
    let (arrive, arrivals) = channel();
    worlds.hall().start(seconds(), |_| arrive);
    let files = Arc::new(Files::new(&settings.files));
    let side_door = SideDoor { worlds: worlds.clone(), files: files.clone(), tools: settings.tools };
    if let Some(quick) = settings.quick.clone() {
        worlds.quick.clone().listen(quick, Arc::new(side_door)).map_err(io::Error::other)?;
    }
    let (entry, keep) = (worlds.clone(), settings.keep.clone());
    thread::Builder::new().name("web".to_owned()).spawn(move || {
        loop {
            // The new version answers from now on, if it manages to start.
            while entry.leaving() {
                thread::sleep(Duration::from_millis(20));
            }
            let Ok((stream, _)) = listener.accept() else { continue };
            let (settings, files, arrive) = (settings.clone(), files.clone(), entry.clone());
            // One thread for each connection. A failed one must not take the server with it.
            let _ =
                thread::Builder::new().name("visitor".to_owned()).stack_size(512 * 1024).spawn(move || {
                    let _ = visit(stream, &settings, &files, &arrive);
                });
        }
    })?;
    update::say_ready();
    let result = loop {
        let result = run::<R>(world, 1, &arrivals, &worlds);
        // A world that is kept can only be open once, so the new version starts when it is closed.
        if !(result.is_ok() && worlds.kept && worlds.leaving() && !stop::is_wanted()) {
            break result;
        }
        match worlds.hand_over() {
            Ok(child) => {
                lock(&worlds.child).replace(child);
                break Ok(());
            }
            Err(problem) => {
                eprintln!("PROBLEM: {problem}");
                world = open::<R>(keep.as_deref(), worlds.here).map_err(io::Error::other)?;
                worlds.leave_at(None);
            }
        }
    };
    if !worlds.leaving() || result.is_err() {
        // If this one ended with an error, the others still end in good order.
        stop::now();
    }
    let threads = std::mem::take(&mut *lock(&worlds.threads));
    threads.into_iter().for_each(|thread| drop(thread.join()));
    let child = lock(&worlds.child).take();
    result.and_then(|()| child.map_or(Ok(()), update::follow)).map_err(io::Error::other)
}

fn lock<T>(what: &Mutex<T>) -> MutexGuard<'_, T> {
    // A thread that failed while it held this left it whole: every change there is a single step.
    what.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Every world of this server, and how to begin another.
struct Worlds {
    people: People,
    quick: Arc<Listener>,
    hall: Mutex<Hall<Sender<Arrival>>>,
    threads: Mutex<Vec<JoinHandle<()>>>,
    begin: fn(&Arc<Self>, u32) -> Sender<Arrival>,
    port: Arc<TcpListener>,
    /// The new version, once it is ready.
    child: Mutex<Option<Child>>,
    /// When the last world here has to end, because a new version takes over.
    leave_at: Mutex<Option<f64>>,
    finish: f64,
    here: u64,
    neighbours: Vec<Neighbour>,
    secret: String,
    kept: bool,
    several: bool,
    tools: bool,
    reports: Option<PathBuf>,
    /// How busy the world is, for neighbours who ask.
    busy: AtomicU8,
}

impl Worlds {
    fn new<R: Rules>(settings: &Settings, port: Arc<TcpListener>, people: People) -> Arc<Self> {
        // Invitations should not be easy to guess. This is the only randomness that the standard library offers.
        let seed = RandomState::new().build_hasher().finish();
        Arc::new(Self {
            busy: AtomicU8::new(0),
            quick: Arc::new(Listener::new(RandomState::new().build_hasher().finish())),
            people,
            hall: Mutex::new(Hall::new(settings.worlds.max(1), R::MOST_PLAYERS, seed)),
            threads: Mutex::default(),
            begin: begin::<R>,
            port,
            child: Mutex::default(),
            leave_at: Mutex::default(),
            finish: settings.finish,
            here: settings.here,
            neighbours: settings.neighbours.clone(),
            secret: settings.secret.clone(),
            kept: settings.keep.is_some(),
            several: settings.worlds > 1,
            tools: settings.tools,
            reports: settings.reports.clone(),
        })
    }

    fn hall(&self) -> MutexGuard<'_, Hall<Sender<Arrival>>> {
        lock(&self.hall)
    }

    fn leave_at(&self, when: Option<f64>) {
        *lock(&self.leave_at) = when;
    }

    /// Whether a new version takes over.
    fn leaving(&self) -> bool {
        lock(&self.leave_at).is_some()
    }

    fn hand_over(&self) -> Result<Child, String> {
        // Nobody may guess the word.
        update::hand_over(&self.port, RandomState::new().build_hasher().finish())
    }

    /// Lets a new version take over while the worlds here go on.
    fn update(self: &Arc<Self>) {
        if self.leaving() {
            return;
        }
        self.leave_at(Some(f64::INFINITY));
        if self.kept {
            return;
        }
        let worlds = self.clone();
        let started =
            thread::Builder::new().name("update".to_owned()).spawn(move || match worlds.hand_over() {
                Ok(child) => {
                    lock(&worlds.child).replace(child);
                    worlds.leave_at(Some(seconds() + worlds.finish));
                    println!(
                        "The new version is ready. Worlds here end when they may, or after {} seconds",
                        worlds.finish
                    );
                }
                Err(problem) => {
                    eprintln!("PROBLEM: {problem}");
                    worlds.leave_at(None);
                }
            });
        if started.is_err() {
            self.leave_at(None);
        }
    }

    /// Whether a world has to make way.
    fn is_over<R: Rules>(&self, world: &World) -> bool {
        let at = *lock(&self.leave_at);
        #[cfg(fault = "an_update_ends_every_match")]
        let at = at.map(|at| at.min(seconds()));
        at.is_some_and(|at| self.kept || at.is_finite() && (seconds() >= at || R::may_end_now(world)))
    }

    /// A command is for the first world, or for another as in `@2 look`. The error is the answer.
    fn door_for(&self, command: &str) -> Result<(Sender<Arrival>, String), String> {
        let (number, rest) = match command.strip_prefix('@') {
            Some(words) => words.split_once(' ').unwrap_or((words, "world")),
            None => ("1", command),
        };
        let hall = self.hall();
        if rest.trim() == "worlds" {
            return Err(hall.describe());
        }
        let door = number.parse().ok().and_then(|number| hall.door(number));
        let door = door.ok_or_else(|| format!("FAILED there is no world {number}\n{}", hall.describe()))?;
        Ok((door, rest.to_owned()))
    }

    /// Waits for the world's answer.
    fn command(&self, command: &str) -> String {
        let (door, command) = match self.door_for(command) {
            Ok(found) => found,
            Err(answer) => return answer,
        };
        let (send, receive) = channel();
        let _ = door.send(Arrival::Command(command, send));
        let answer = receive.recv_timeout(Duration::from_secs(60));
        answer.unwrap_or("FAILED the world did not answer".to_owned())
    }
}

/// `look why` for people, as a page. After `/why` comes a world, as in `/@2`, then something in it, then a topic.
fn why_page(worlds: &Worlds, path: &str) -> String {
    let mut words: Vec<&str> = path.split('/').filter(|word| !word.is_empty()).collect();
    let known = |c: char| c.is_ascii_alphanumeric() || "-_.@".contains(c);
    if words.iter().any(|word| !word.chars().all(known)) {
        words.clear();
    }
    let world = words.first().filter(|word| word.starts_with('@')).map_or("@1", |word| *word).to_owned();
    words.retain(|word| !word.starts_with('@'));
    let mut parts = vec![worlds.command(&format!("{world} look why {}", words.join(" ")))];
    if let Some(who) = words.first() {
        parts.push(worlds.command(&format!("{world} look {who}")));
    }
    crate::why::page(&world, &words, &parts)
}

/// Runs one more world on a thread of its own.
fn begin<R: Rules>(worlds: &Arc<Worlds>, number: u32) -> Sender<Arrival> {
    let (arrive, arrivals) = channel();
    let worlds = worlds.clone();
    let all = worlds.clone();
    let thread = thread::Builder::new().name(format!("world {number}")).spawn(move || {
        // Also when the rules fail, so that nobody is sent into nothing. Only this world is lost then.
        let _over = Over { worlds: &worlds, number };
        if let Err(problem) = run::<R>((Host::new(), None), number, &arrivals, &worlds) {
            eprintln!("PROBLEM: world {number}: {problem}");
        }
    });
    if let Ok(thread) = thread {
        let mut threads = lock(&all.threads);
        threads.retain(|thread| !thread.is_finished());
        threads.push(thread);
    }
    arrive
}

/// Before anyone hears that their account is gone, it is.
fn remember(people: &People, learned: Vec<(Account, Option<Skill>)>) {
    if learned.is_empty() {
        return;
    }
    let known =
        |(who, skill): &(Account, Option<Skill>)| skill.map(|skill| (who.0, [skill.guess, skill.unsure]));
    let mut done = people.learn(&learned.iter().filter_map(known).collect::<Vec<_>>());
    for (who, _) in learned.iter().filter(|(_, skill)| skill.is_none()) {
        done = done.and(people.forget(who.0));
    }
    if let Err(problem) = done {
        eprintln!("PROBLEM: {problem}");
    }
}

struct Over<'a> {
    worlds: &'a Worlds,
    number: u32,
}

impl Drop for Over<'_> {
    fn drop(&mut self) {
        self.worlds.hall().end(self.number);
    }
}

/// Somebody is in a world for as long as this lives.
struct Stay<'a> {
    worlds: &'a Worlds,
    number: u32,
    who: Account,
}

impl Drop for Stay<'_> {
    fn drop(&mut self) {
        self.worlds.hall().leave(self.number, self.who, seconds());
    }
}

/// What arrives from the web.
enum Arrival {
    Player(Link, Skill, String),
    /// From a neighbour, and where the answer goes.
    Parcel(u64, Parcel, Sender<Answer>),
    /// A neighbour answers now, or no longer.
    Neighbour(u64, bool),
    /// How busy a neighbour is.
    Busy(u64, u8),
    /// What became of a parcel of ours.
    Settled(u64, u32, Answer),
    /// A command from a tool, and where the answer goes.
    Command(String, Sender<String>),
}

/// Whether this world should advance a simulation tick right now.
fn should_step<R: Rules>(host: &Host<R>, pace: &Pace) -> bool {
    if pace.steps > 0 {
        return true;
    }
    if pace.paused {
        return false;
    }
    #[cfg(fault = "empty_world_keeps_ticking")]
    {
        let _ = host;
        true
    }
    #[cfg(not(fault = "empty_world_keeps_ticking"))]
    {
        !R::PAUSE_WHEN_EMPTY || host.has_connections()
    }
}

/// Advances one simulation tick when the world is due to run.
fn step_if_due<R: Rules>(host: &mut Host<R>, tools: &mut Tools) -> bool {
    if !should_step(host, &tools.pace) {
        return false;
    }
    tools.pace.steps = tools.pace.steps.saturating_sub(1);
    host.step();
    true
}

fn run<R: Rules>(
    (host, keeper): (Host<R>, Option<Keeper>),
    number: u32,
    arrivals: &Receiver<Arrival>,
    worlds: &Arc<Worlds>,
) -> Result<(), String> {
    let mut host = host.with_clock(seconds);
    let mut kept_at = seconds();
    let mut trouble = None;
    let folder = worlds.reports.as_deref();
    let mut asked_at = kept_at;
    if worlds.tools {
        host = host.recorded();
    }
    let mut tools = Tools::default();
    let mut told = 0;
    let mut waiting: Vec<(String, Sender<String>)> = Vec::new();
    let mut next = seconds();
    // Whose accounts are deleted, and how many writes it takes until the disk has forgotten them too.
    let mut goodbyes: Vec<(u64, Goodbyes)> = Vec::new();
    // Neighbours who wait for word about a parcel, and those who bring ours.
    let mut answers: Vec<(u64, u32, Sender<Answer>)> = Vec::new();
    let mut couriers: Vec<(&Neighbour, Courier)> = Vec::new();
    if number == 1 {
        couriers
            .extend(worlds.neighbours.iter().map(|to| (to, courier(worlds, to.clone(), host.world.tick))));
    }
    // Ticks that are being written, and how many writes that takes. Until then nobody hears what happened in them.
    let mut writing: VecDeque<(u64, u32)> = VecDeque::new();
    let mut safe = if keeper.is_some() { 0 } else { u32::MAX };
    let mut pending: Option<Arrival> = None;
    while !stop::is_wanted() {
        if seconds() - asked_at > 0.25 {
            asked_at = seconds();
            if number == 1 && stop::update_is_wanted() {
                worlds.update();
            }
            if worlds.is_over::<R>(&host.world) {
                break;
            }
            let mut hall = worlds.hall();
            hall.tell(number, R::takes_newcomers(&host.world));
            if hall.may_end(number, asked_at) {
                break;
            }
        }
        for arrival in pending.take().into_iter().chain(arrivals.try_iter()) {
            match arrival {
                Arrival::Player(link, skill, ticket) => host.connect_with(link, skill, ticket),
                Arrival::Parcel(from, parcel, answer) => {
                    answers.push((from, parcel.number, answer));
                    host.take_in(from, parcel);
                }
                Arrival::Neighbour(who, open) => {
                    if let Some((other, _)) = couriers.iter().find(|(other, _)| other.name == who) {
                        host.neighbour(who, &other.public, open);
                    }
                }
                Arrival::Busy(who, percent) => host.hear_busy(who, percent),
                Arrival::Settled(to, number, answer) => host.settle(to, number, answer),
                Arrival::Command(text, answer) => {
                    let mut words = tools.command(&mut host, &text);
                    // Whoever works on the game should not have to go looking for these.
                    host.problems.iter().for_each(|problem| words += &format!("\nPROBLEM: {problem}"));
                    if let Some((name, bytes)) = tools.to_save.take() {
                        words += &save(folder, &name, &bytes);
                    }
                    if tools.is_watching() && should_step(&host, &tools.pace) {
                        waiting.push((words, answer));
                    } else {
                        let _ = answer.send(words);
                        // Whoever watches a paused world sees the change too.
                        host.send();
                    }
                }
            }
        }
        let stepped = step_if_due(&mut host, &mut tools);
        if stepped {
            let busy = host.busy();
            if !worlds.neighbours.is_empty() && busy.abs_diff(worlds.busy.load(Ordering::Relaxed)) >= 5 {
                worlds.busy.store(busy, Ordering::Relaxed);
                host.hear_busy(worlds.here, busy);
            }
            if host.problems.len() > told {
                told = host.problems.len();
                host.problems.iter().for_each(|problem| eprintln!("PROBLEM: {problem}"));
            }
            if !waiting.is_empty() {
                let note = tools.second_look(&host);
                waiting.drain(..).for_each(|(words, answer)| drop(answer.send(words + &note)));
            }
        }
        remember(&worlds.people, host.learned());
        if let Some(keeper) = &keeper {
            // A slow disk gets fewer and larger pieces, and never a long queue.
            let due = host.keep_now || seconds() - kept_at > KEEP_EVERY;
            if due && keeper.progress().waiting < 2 {
                kept_at = seconds();
                let leaving = host.goodbyes();
                keeper.write(host.changes());
                let Progress { waiting, written, .. } = keeper.progress();
                writing.push_back((written + waiting, host.world.tick));
                if !leaving.is_empty() {
                    goodbyes.push((written + waiting, leaving));
                }
            }
            let written = keeper.progress().written;
            while let Some((_, tick)) = writing.pop_front_if(|(needed, _)| *needed <= written) {
                safe = tick;
            }
            goodbyes.extract_if(.., |(needed, _)| *needed <= written).for_each(|(_, leaving)| leaving.say());
            let problem = keeper.problem();
            if problem != trouble {
                eprintln!("{}", problem.as_deref().unwrap_or("The world is being kept again."));
                trouble = problem;
            }
        } else {
            host.goodbyes().say();
        }
        for (from, number, answer) in host.answers(safe) {
            for (.., to) in answers.extract_if(.., |(who, n, _)| (*who, *n) == (from, number)) {
                let _ = to.send(answer.clone());
            }
        }
        for (to, courier) in &mut couriers {
            courier.look(&host, to.name, safe);
        }
        if stop::is_wanted() {
            break;
        }
        if stepped || !R::PAUSE_WHEN_EMPTY || host.has_connections() || tools.pace.paused {
            next += f64::from(seconds_per_tick::<R::Game>()) / tools.pace.speed;
            let now = seconds();
            if next > now {
                thread::sleep(Duration::from_secs_f64(next - now));
            } else if now - next > 0.25 {
                // Too far behind to catch up. Slower is better than ever later.
                next = now;
            }
        } else {
            let wait = if writing.is_empty() && goodbyes.is_empty() {
                Duration::from_millis(100)
            } else {
                Duration::from_millis(16)
            };
            match arrivals.recv_timeout(wait) {
                Ok(first) => pending = Some(first),
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => thread::sleep(wait),
            }
            next = seconds();
        }
    }
    host.say_goodbye();
    let result = keeper.map_or(Ok(()), |keeper| {
        let leaving = host.goodbyes();
        keeper.write(host.changes());
        keeper.finish()?;
        goodbyes.into_iter().map(|(_, leaving)| leaving).chain([leaving]).for_each(Goodbyes::say);
        Ok(())
    });
    // Other threads are still sending the goodbye.
    thread::sleep(Duration::from_millis(100));
    result
}

/// Brings our parcels to one neighbour, on a thread of its own.
struct Courier {
    give: Sender<Parcel>,
    /// The number of the last one that it got.
    given: u32,
}

impl Courier {
    fn look<R: Rules>(&mut self, host: &Host<R>, to: u64, safe: u32) {
        if let Some(parcel) = host.parcel(to, safe).filter(|parcel| parcel.number != self.given) {
            self.given = parcel.number;
            let _ = self.give.send(parcel);
        }
    }
}

/// Seconds between two questions whether a neighbour is there.
const ASK_EVERY: Duration = Duration::from_secs(2);
/// A ship waits this many seconds for a neighbour who is not there, and then comes back.
const WAIT: f64 = 6.0;

fn courier(worlds: &Arc<Worlds>, to: Neighbour, since: u32) -> Courier {
    let (give, parcels) = channel::<Parcel>();
    let worlds = worlds.clone();
    let door = worlds.hall().door(1);
    let work = move || {
        let Some(door) = door else { return };
        let (mut open, mut busy) = (false, 0);
        let mut trouble = None;
        loop {
            let parcel = match parcels.recv_timeout(ASK_EVERY) {
                Ok(parcel) => Some(parcel),
                Err(RecvTimeoutError::Timeout) => None,
                // The world has ended.
                Err(RecvTimeoutError::Disconnected) => return,
            };
            if let Some(parcel) = parcel {
                let answer = deliver(&worlds, &to, &parcel, since);
                let Some(answer) = answer else { return };
                if door.send(Arrival::Settled(to.name, parcel.number, answer)).is_err() {
                    return;
                }
                continue;
            }
            let there = is_there(&to, worlds.here, &worlds.secret);
            if there.is_ok() != open {
                open = there.is_ok();
                println!(
                    "The neighbour {} {}",
                    name_from(to.name),
                    if open { "is there" } else { "does not answer" }
                );
                if door.send(Arrival::Neighbour(to.name, open)).is_err() {
                    return;
                }
            }
            // In steps, so that a world is not told something new every other second.
            if let Ok(now) = there
                && now.abs_diff(busy) >= 5
            {
                busy = now;
                if door.send(Arrival::Busy(to.name, now)).is_err() {
                    return;
                }
            }
            let why = there.err().flatten();
            if let Some(why) = why.as_ref().filter(|_| why != trouble) {
                eprintln!("PROBLEM: the neighbour {} does not let us in: {why}", name_from(to.name));
            }
            trouble = why;
        }
    };
    let _ = thread::Builder::new().name("courier".to_owned()).spawn(work);
    Courier { give, given: 0 }
}

/// How long something waits for a neighbour who does not answer.
struct Patience {
    since: f64,
    /// It may have arrived. Then only the neighbour can say.
    unclear: bool,
}

impl Patience {
    /// Whether it should come back.
    fn is_over(&mut self, silence: &Silence, now: f64) -> bool {
        #[cfg(not(fault = "a_ship_comes_back_that_may_have_arrived"))]
        if matches!(silence, Silence::Unclear(_)) {
            self.unclear = true;
        }
        #[cfg(fault = "a_ship_comes_back_that_may_have_arrived")]
        let _ = silence;
        !self.unclear && now - self.since > WAIT
    }
}

#[test]
fn a_ship_only_comes_back_if_it_cannot_have_arrived() {
    let mut patience = Patience { since: 10.0, unclear: false };
    assert!(!patience.is_over(&Silence::NobodyThere, 11.0));
    assert!(patience.is_over(&Silence::NobodyThere, 10.1 + WAIT));
    // It was sent, and then the neighbour died. Perhaps it has it.
    assert!(!patience.is_over(&Silence::Unclear(String::new()), 10.2 + WAIT));
    assert!(!patience.is_over(&Silence::NobodyThere, 1e6));
}

/// Tries until it is clear what became of a parcel. `None` if the server stops first.
fn deliver(worlds: &Worlds, to: &Neighbour, parcel: &Parcel, since: u32) -> Option<Answer> {
    // One from before this program started may have been brought by the last one.
    let mut patience = Patience { since: seconds(), unclear: parcel.since <= since };
    loop {
        match bring(to, worlds.here, &worlds.secret, parcel) {
            Ok(answer) => return Some(answer),
            Err(silence) => {
                if patience.is_over(&silence, seconds()) {
                    return Some(Answer::Refused { came: 0, why: "nobody was there".to_owned() });
                }
            }
        }
        if stop::is_wanted() || worlds.leaving() {
            return None;
        }
        thread::sleep(Duration::from_millis(300));
    }
}

fn save(folder: Option<&Path>, name: &str, bytes: &[u8]) -> String {
    let plain =
        name.chars().all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c)) && !name.starts_with('.');
    let Some(folder) = folder.filter(|_| plain) else {
        return "\nFAILED not saved. Use letters and digits, and start the server with --reports".to_owned();
    };
    let path = folder.join(name);
    match std::fs::create_dir_all(folder).and_then(|()| std::fs::write(&path, bytes)) {
        Ok(()) => format!("\nsaved {}", path.display()),
        Err(error) => format!("\nFAILED {}: {error}", path.display()),
    }
}

struct Request {
    posts: bool,
    length: usize,
    path: String,
    /// From `?with=`. See [`Hall`].
    invitation: String,
    /// Which version of the page asks.
    page: String,
    host: String,
    origin: Option<String>,
    websocket_key: Option<String>,
    from_tool: bool,
    /// The secret of a neighbour.
    neighbour: Option<String>,
    /// The browser's own copy of the file. See [`Files::find`].
    known: Option<String>,
    unpacks: bool,
    /// Which bytes of the file the browser wants. See [`Files::cut`].
    cut: Option<String>,
}

fn read_request(stream: &mut BufReader<TcpStream>) -> io::Result<Request> {
    let mut lines = Vec::new();
    // The limit keeps a visitor from sending an endless first line.
    let mut head = stream.by_ref().take(16 * 1024);
    loop {
        let mut line = String::new();
        if head.read_line(&mut line)? == 0 {
            return Err(io::ErrorKind::UnexpectedEof.into());
        }
        if line.trim().is_empty() {
            break;
        }
        lines.push(line.trim().to_owned());
    }
    let find = |name: &str| {
        lines
            .iter()
            .skip(1)
            .filter_map(|line| line.split_once(':'))
            .find_map(|(key, value)| key.eq_ignore_ascii_case(name).then(|| value.trim().to_owned()))
    };
    let mut first = lines.first().map(String::as_str).unwrap_or_default().split(' ');
    let posts = match first.next() {
        Some("GET") => false,
        Some("POST") => true,
        _ => return Err(io::ErrorKind::InvalidData.into()),
    };
    let (path, query) = first.next().map_or(("/", ""), |path| path.split_once('?').unwrap_or((path, "")));
    let asked =
        |name| query.split('&').find_map(|part| part.strip_prefix(name)).unwrap_or_default().to_owned();
    Ok(Request {
        posts,
        length: find("Content-Length").and_then(|length| length.parse().ok()).unwrap_or(0),
        path: path.to_owned(),
        invitation: asked("with="),
        page: asked("page="),
        host: find("Host").unwrap_or_default(),
        origin: find("Origin"),
        websocket_key: find("Sec-WebSocket-Key"),
        from_tool: find("X-Das-Tool").is_some(),
        neighbour: find("X-Das-Neighbour"),
        known: find("If-None-Match"),
        unpacks: find("Accept-Encoding").is_some_and(|ways| ways.contains("gzip")),
        cut: find("Range"),
    })
}

fn visit(stream: TcpStream, settings: &Settings, files: &Files, worlds: &Arc<Worlds>) -> io::Result<()> {
    stream.set_nodelay(true)?;
    stream.set_read_timeout(Some(Duration::from_secs(20)))?;
    stream.set_write_timeout(Some(Duration::from_secs(10)))?;
    let mut reader = BufReader::new(stream);
    loop {
        let request = read_request(&mut reader)?;
        if request.posts && request.path == "/neighbour" {
            let secret = request.neighbour.as_deref().unwrap_or_default();
            let knows = !worlds.neighbours.is_empty() && same(secret, &worlds.secret);
            if !knows || request.origin.is_some() || request.length > MOST_BYTES {
                return answer(
                    reader.get_mut(),
                    "403 Forbidden",
                    "text/plain",
                    b"it has another --secret, or no --neighbour",
                );
            }
            let mut body = vec![0; request.length];
            reader.read_exact(&mut body)?;
            return match from_neighbour(worlds, &body) {
                Ok(words) => answer(reader.get_mut(), "200 OK", "text/plain", words.as_bytes()),
                Err(why) => answer(reader.get_mut(), "503 Service Unavailable", "text/plain", why.as_bytes()),
            };
        }
        let name = request.host.rsplit_once(':').map_or(request.host.as_str(), |(name, _)| name);
        // Otherwise any website could reach a server on this computer by pointing its own name here.
        if !["localhost", "127.0.0.1", "[::1]"].contains(&name) && !settings.names.iter().any(|n| n == name) {
            return answer(reader.get_mut(), "403 Forbidden", "text/plain", b"Unknown host name");
        }
        // Whoever came from a neighbour still has the page of that one.
        let origin = request.origin.as_deref();
        let same_site = is_same_site(origin, &request.host)
            || ["/play", "/quick"].contains(&request.path.as_str())
                && worlds.neighbours.iter().any(|other| is_same_site(origin, &other.public));
        // No web page can send this header here without asking first, and we never answer yes.
        if settings.tools && request.posts && request.from_tool && request.path == "/command" {
            if request.origin.is_some() || request.length > 64 * 1024 {
                return answer(reader.get_mut(), "403 Forbidden", "text/plain", b"Not allowed");
            }
            let mut body = vec![0; request.length];
            reader.read_exact(&mut body)?;
            let words = worlds.command(&String::from_utf8_lossy(&body));
            answer(reader.get_mut(), "200 OK", "text/plain; charset=utf-8", words.as_bytes())?;
            continue;
        }
        if settings.tools && request.posts && request.path == "/map/command" {
            // A browser always says which page asks. Another site's page gets nothing.
            if !is_same_site(origin, &request.host) || request.length > 64 * 1024 {
                return answer(reader.get_mut(), "403 Forbidden", "text/plain", b"Not allowed");
            }
            let mut body = vec![0; request.length];
            reader.read_exact(&mut body)?;
            let command = String::from_utf8_lossy(&body);
            if !crate::map::may(&command) {
                return answer(
                    reader.get_mut(),
                    "403 Forbidden",
                    "text/plain",
                    b"The map only looks and edits",
                );
            }
            let words = worlds.command(&command);
            answer(reader.get_mut(), "200 OK", "text/plain; charset=utf-8", words.as_bytes())?;
            continue;
        }
        if request.posts {
            if !same_site || request.length > 32 << 20 {
                return answer(reader.get_mut(), "403 Forbidden", "text/plain", b"Not allowed");
            }
            let mut body = vec![0; request.length];
            reader.read_exact(&mut body)?;
            let saved = settings.reports.as_ref().zip(request.path.strip_prefix("/report/")).is_some_and(
                |(folder, name)| {
                    let plain = |c: char| c.is_ascii_alphanumeric() || "-_.".contains(c);
                    let safe = !name.starts_with('.') && name.chars().all(plain);
                    safe && std::fs::create_dir_all(folder).is_ok()
                        && std::fs::write(folder.join(name), body).is_ok()
                },
            );
            let status = if saved { "200 OK" } else { "404 Not Found" };
            answer(reader.get_mut(), status, "text/plain", b"")?;
            continue;
        }
        if settings.tools
            && let Some(path) =
                request.path.strip_prefix("/why").filter(|rest| rest.is_empty() || rest.starts_with('/'))
        {
            let page = why_page(worlds, path);
            // Names of people are in it. It has no scripts, so nothing in it may run either.
            let more = "Cache-Control: no-store\r\nContent-Security-Policy: default-src 'none'; style-src 'unsafe-inline'\r\n";
            send(reader.get_mut(), "200 OK", "text/html; charset=utf-8", more, page.as_bytes())?;
            continue;
        }
        if settings.tools && ["/map", "/map/map.js"].contains(&request.path.as_str()) {
            let (kind, body) = match request.path.as_str() {
                "/map" => ("text/html; charset=utf-8", crate::map::PAGE),
                _ => ("text/javascript; charset=utf-8", crate::map::SCRIPT),
            };
            // Only its own script runs. No other page can show it in a frame and catch clicks.
            let more = "Cache-Control: no-store\r\nContent-Security-Policy: default-src 'none'; script-src 'self'; connect-src 'self'; style-src 'unsafe-inline'; frame-ancestors 'none'\r\n";
            send(reader.get_mut(), "200 OK", kind, more, body.as_bytes())?;
            continue;
        }
        if request.path == "/quick" {
            // Whoever can read this is our own page. A page asks for its own site without saying where it is from.
            let origin = request.origin.filter(|_| same_site);
            let more = origin
                .map_or_else(String::new, |origin| format!("Access-Control-Allow-Origin: {origin}\r\n"));
            let more = format!("Cache-Control: no-store\r\n{more}");
            let way = worlds.quick.describe().unwrap_or_default();
            send(reader.get_mut(), "200 OK", "text/plain", &more, way.as_bytes())?;
            continue;
        }
        if request.path == "/play" {
            let Some(key) = request.websocket_key else {
                return answer(reader.get_mut(), "400 Bad Request", "text/plain", b"This is for WebSockets");
            };
            if !same_site {
                return answer(reader.get_mut(), "403 Forbidden", "text/plain", b"Another site's page");
            }
            // While somebody works on the game, a page with older code is no use, even if both still understand each other.
            let old = settings.tools && !request.page.is_empty() && !files.is_of(&request.page);
            return play(reader, &key, &request.invitation, worlds, old);
        }
        if Files::comes_in_cuts(&request.path) {
            answer_cut(
                reader.get_mut(),
                files.cut(&request.path, request.cut.as_deref().unwrap_or_default()),
            )?;
            continue;
        }
        match files.find(&request.path, request.known.as_deref(), request.unpacks) {
            Some(found) => answer_file(reader.get_mut(), &found)?,
            None => answer(reader.get_mut(), "404 Not Found", "text/plain", b"There is no such file")?,
        }
    }
}

/// The error means that it is not clear yet, and the neighbour should ask again.
fn from_neighbour(worlds: &Worlds, body: &[u8]) -> Result<String, String> {
    let (from, parcel) = neighbours::from_bytes(body)?;
    if !worlds.neighbours.iter().any(|other| other.name == from) {
        return Err(format!("it has no --neighbour called \"{}\"", name_from(from)));
    }
    let Some(parcel) = parcel else { return Ok(format!("here {}", worlds.busy.load(Ordering::Relaxed))) };
    let door = worlds.hall().door(1).ok_or("its world has ended")?;
    let (give, take) = channel();
    door.send(Arrival::Parcel(from, parcel, give)).map_err(|_| "its world has ended")?;
    let answer = take.recv_timeout(Duration::from_secs(30)).map_err(|_| "its world is busy")?;
    Ok(neighbours::answer_text(&answer))
}

fn answer(stream: &mut TcpStream, status: &str, kind: &str, body: &[u8]) -> io::Result<()> {
    send(stream, status, kind, "Cache-Control: no-store\r\n", body)
}

/// A file of the page, or word that the browser has it already.
fn answer_file(stream: &mut TcpStream, found: &Found) -> io::Result<()> {
    // The browser asks every time whether its copy is still good. That costs one short answer.
    let mut more = format!("Cache-Control: no-cache\r\nETag: {}\r\nVary: Accept-Encoding\r\n", found.tag);
    if found.packed {
        more += "Content-Encoding: gzip\r\n";
    }
    match &found.body {
        Some(body) => send(stream, "200 OK", found.kind, &more, body),
        None => send(stream, "304 Not Modified", found.kind, &more, b""),
    }
}

/// Some bytes of a file with finer parts of models.
fn answer_cut(stream: &mut TcpStream, cut: Option<Result<Cut, u64>>) -> io::Result<()> {
    const KIND: &str = "application/octet-stream";
    match cut {
        Some(Ok(cut)) => {
            let last = cut.at + (cut.bytes.len() as u64).saturating_sub(1);
            // Another content has another name, so the browser never has to ask again.
            let more = format!(
                "Cache-Control: public, max-age=31536000, immutable\r\nContent-Range: bytes {}-{last}/{}\r\n",
                cut.at, cut.whole
            );
            send(stream, "206 Partial Content", KIND, &more, &cut.bytes)
        }
        Some(Err(whole)) => {
            let more = format!("Cache-Control: no-store\r\nContent-Range: bytes */{whole}\r\n");
            send(
                stream,
                "416 Range Not Satisfiable",
                "text/plain",
                &more,
                b"Ask for bytes=FROM-TO inside of it",
            )
        }
        None => answer(
            stream,
            "404 Not Found",
            "text/plain",
            b"There is no such file. If the game was just built again, load the page again",
        ),
    }
}

fn send(stream: &mut TcpStream, status: &str, kind: &str, more: &str, body: &[u8]) -> io::Result<()> {
    // Without a body there is no length to tell, or it would be taken for that of the kept file.
    let length =
        if status.starts_with("304") { String::new() } else { format!("Content-Length: {}\r\n", body.len()) };
    let head = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {kind}\r\n{more}{length}\
         Cross-Origin-Opener-Policy: same-origin\r\nCross-Origin-Embedder-Policy: require-corp\r\n\
         X-Content-Type-Options: nosniff\r\n\r\n"
    );
    stream.write_all(head.as_bytes())?;
    stream.write_all(body)
}

fn play(
    mut reader: BufReader<TcpStream>,
    key: &str,
    invitation: &str,
    worlds: &Arc<Worlds>,
    old: bool,
) -> io::Result<()> {
    let head = format!(
        "HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: {}\r\n\r\n",
        websocket::accept_key(key)
    );
    reader.get_mut().write_all(head.as_bytes())?;
    // Two threads write: this one answers pings. The lock keeps their messages whole.
    let shared = Arc::new(Mutex::new(reader.get_ref().try_clone()?));
    let writer = shared.clone();
    let mut both = Both { reader, writer: shared };
    // This one came just before the new version took over. The page tries again at once, and gets there.
    if worlds.leaving() {
        return Ok(());
    }
    let Some(hello) = websocket::read(&mut both)? else { return Ok(()) };
    let say = |message: Vec<u8>| lock(&writer).write_message(&message);
    // Only now: closing a connection with something unread would lose the answer.
    let Some((_stay, OtherEnd { from, to })) = admit(worlds, hello, invitation, old, &say) else {
        return Ok(());
    };
    let writer = writer.clone();
    thread::Builder::new().name("writer".to_owned()).stack_size(64 * 1024).spawn(move || {
        for message in from {
            if !lock(&writer).write_message(&message) {
                break;
            }
        }
        let _ = lock(&writer).shutdown(std::net::Shutdown::Both);
    })?;
    while let Some(message) = websocket::read(&mut both)? {
        if to.send(message).is_err() {
            break;
        }
    }
    Ok(())
}

trait WriteMessage {
    /// False when it is gone.
    fn write_message(&mut self, message: &[u8]) -> bool;
}

impl WriteMessage for TcpStream {
    fn write_message(&mut self, message: &[u8]) -> bool {
        websocket::write(self, message).is_ok()
    }
}

/// Lets somebody into a world, however they are connected. `None` if they cannot come in, and then they were told why.
fn admit<'a>(
    worlds: &'a Arc<Worlds>,
    hello: Vec<u8>,
    invitation: &str,
    old: bool,
    say: &dyn Fn(Vec<u8>) -> bool,
) -> Option<(Stay<'a>, OtherEnd)> {
    // Who it is decides the world.
    let Ok(FromPlayer::Hello { key, .. }) = FromPlayer::from_bytes(&hello) else { return None };
    if old {
        say(ToPlayer::Outdated.to_bytes());
        return None;
    }
    let who = Account::of(&key);
    let known = worlds.people.of(who.0).filter(|_| !who.is_guest());
    let skill = known.map_or_else(Skill::default, |[guess, unsure]| Skill { guess, unsure });
    let way =
        worlds.hall().enter((who, skill), invitation, seconds(), |number| (worlds.begin)(worlds, number));
    let ticket = invitation.to_owned();
    let Way { world: number, door, invitation } = match way {
        Ok(way) => way,
        Err(why) => {
            say(ToPlayer::Refused(why).to_bytes());
            return None;
        }
    };
    let stay = Stay { worlds, number, who };
    if worlds.several && !say(ToPlayer::Invitation(invitation).to_bytes()) {
        return None;
    }
    let (server, other) = link();
    other.to.send(hello).ok()?;
    door.send(Arrival::Player(server, skill, ticket)).ok()?;
    Some((stay, other))
}

/// Where people come in who are not connected by a WebSocket.
struct SideDoor {
    worlds: Arc<Worlds>,
    files: Arc<Files>,
    tools: bool,
}

impl Door for SideDoor {
    fn come(
        &self,
        asked: Asked,
        hello: Vec<u8>,
        say: &dyn Fn(Vec<u8>) -> bool,
        meet: &dyn Fn(SyncSender<Vec<u8>>),
    ) {
        if self.worlds.leaving() {
            return;
        }
        let old = self.tools && !asked.page.is_empty() && !self.files.is_of(&asked.page);
        let Some((_stay, OtherEnd { from, to })) = admit(&self.worlds, hello, &asked.invitation, old, say)
        else {
            return;
        };
        meet(to);
        for message in from {
            if !say(message) {
                break;
            }
        }
    }
}

/// Reads through the buffer and writes past it.
struct Both {
    reader: BufReader<TcpStream>,
    writer: Arc<Mutex<TcpStream>>,
}

impl Read for Both {
    fn read(&mut self, into: &mut [u8]) -> io::Result<usize> {
        self.reader.read(into)
    }
}

impl Write for Both {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.writer.lock().map_err(|_| io::ErrorKind::BrokenPipe)?.write(bytes)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// The whole program of a game's server. Reads its settings from the command line.
pub fn main<R: Rules>() {
    let mut settings = Settings {
        address: "127.0.0.1:7000".to_owned(),
        files: PathBuf::from("web"),
        quick: None,
        reports: None,
        tools: false,
        names: Vec::new(),
        keep: None,
        worlds: 1,
        people: None,
        here: 0,
        neighbours: Vec::new(),
        secret: String::new(),
        finish: 1800.0,
    };
    let (mut certificate, mut key) = (None, None);
    let mut words = std::env::args().skip(1);
    while let Some(word) = words.next() {
        if word == "--tools" {
            settings.tools = true;
            continue;
        }
        if word == "--replay" {
            return replay::<R>(&words.next().unwrap_or_default());
        }
        let Some(value) = words.next() else { return complain(&format!("{word} needs a value")) };
        match word.as_str() {
            "--address" => settings.address = value,
            "--quick" => settings.quick = Some(Quick { address: value, certificate: None }),
            "--certificate" => certificate = Some(PathBuf::from(value)),
            "--key" => key = Some(PathBuf::from(value)),
            "--files" => settings.files = value.into(),
            "--reports" => settings.reports = Some(value.into()),
            "--name" => settings.names.push(value),
            "--here" => match name_of(&value) {
                Ok(name) => settings.here = name,
                Err(why) => return complain(&why),
            },
            "--neighbour" => match Neighbour::parse(&value) {
                Ok(other) => settings.neighbours.push(other),
                Err(why) => return complain(&why),
            },
            "--secret" => match std::fs::read_to_string(&value) {
                Ok(secret) => settings.secret = secret.trim().to_owned(),
                Err(why) => return complain(&format!("cannot read the secret in {value}: {why}")),
            },
            "--people" => settings.people = Some(value.into()),
            "--keep" => settings.keep = Some(value.into()),
            "--finish" => match value.parse() {
                Ok(seconds) if seconds >= 0.0 => settings.finish = seconds,
                _ => return complain("--finish needs a number of seconds"),
            },
            "--worlds" => match value.parse() {
                Ok(worlds) if worlds > 0 => settings.worlds = worlds,
                _ => return complain("--worlds needs a number from 1"),
            },
            _ => return complain(&format!("there is no setting {word}")),
        }
    }
    match (&mut settings.quick, certificate, key) {
        (_, None, None) => {}
        (Some(quick), Some(certificate), Some(key)) => quick.certificate = Some((certificate, key)),
        _ => return complain("--certificate, --key and --quick 0.0.0.0:443 belong together"),
    }
    if let Err(error) = serve::<R>(settings) {
        complain(&error.to_string());
    }
}

fn complain(problem: &str) {
    eprintln!(
        "{problem}\nSettings: --address 127.0.0.1:7000 --files web --quick 0.0.0.0:443 --certificate chain.pem --key key.pem --reports folder --name example.com --keep file.world --people file.people --worlds 4 --finish 1800 --tools\nFor one world over several servers: --here sol --neighbour vega=10.0.0.2:7000,vega.example.com --secret file\nTo update: put the new program in place of this one, and send this one the signal HUP. The players stay.\n--replay file plays a recording again, and says where it first differs"
    );
    std::process::exit(1);
}

fn replay<R: Rules>(path: &str) {
    let bytes = std::fs::read(path).map_err(|error| format!("{path}: {error}"));
    let result = bytes
        .and_then(|bytes| crate::Recording::from_bytes(&bytes))
        .and_then(|recording| recording.check::<R>());
    match result {
        Ok(ticks) => println!("ok all {ticks} ticks came out exactly the same"),
        Err(problem) => {
            println!("FAILED {problem}");
            std::process::exit(1);
        }
    }
}

/// True for our own page. A longer name that begins like ours, or another port, is someone else's.
fn is_same_site(origin: Option<&str>, host: &str) -> bool {
    origin.and_then(|origin| origin.split_once("://")).is_some_and(|(_, site)| site == host)
}

#[test]
fn only_our_own_page_is_let_in() {
    let known = |origin| is_same_site(origin, "localhost:7000");
    assert!(known(Some("http://localhost:7000")));
    for other in
        ["http://localhost", "http://localhost:70001", "http://localhost:7000.evil.example", "null", ""]
    {
        assert!(!known(Some(other)), "{other}");
    }
    assert!(!known(None), "a program that is not a browser");
}

#[cfg(test)]
mod pause_when_empty {
    use super::*;
    use das_entity::{Entity, World, component};
    use das_game::{Game, new_world};
    use das_net::protocol;
    use das_place::Spot;

    component! {
        pub struct IdleInput { spare: u32 = 0 }
        pub struct Counter { ticks: u32 = 0, left: u32 = 0 }
    }

    struct IdleGame;
    impl Game for IdleGame {
        const NAME: &'static str = "IdleGame";
        type Input = IdleInput;
        fn register(_: &mut World) {}
        fn act(_: &mut World, _: Entity, _: &IdleInput, _: f32) {}
    }

    struct AlwaysOnRules;
    impl Rules for AlwaysOnRules {
        type Game = IdleGame;
        fn start(_: &mut World) {}
        fn join(world: &mut World, _: Account) -> Entity {
            world.spawn(Spot::default())
        }
        fn tick(_: &mut World, _: f32) {}
    }

    struct QuietRules;
    impl Rules for QuietRules {
        type Game = IdleGame;
        const PAUSE_WHEN_EMPTY: bool = true;

        fn start(world: &mut World) {
            world.spawn(Counter::default());
        }

        fn join(world: &mut World, _: Account) -> Entity {
            world.spawn(Spot::default())
        }

        fn leave(world: &mut World, player: Entity) {
            world.each::<&mut Counter>(|_, mut counter| counter.left += 1);
            world.despawn(player);
        }

        fn tick(world: &mut World, _: f32) {
            world.each::<&mut Counter>(|_, mut counter| counter.ticks += 1);
        }
    }

    fn counts(host: &Host<QuietRules>) -> Counter {
        let entity = host.world.only::<Counter>().expect("counter entity");
        *host.world.get::<Counter>(entity).unwrap()
    }

    #[test]
    fn an_empty_world_pauses_until_somebody_joins() {
        // Default Rules::PAUSE_WHEN_EMPTY stays false for backward compatibility.
        const { assert!(!AlwaysOnRules::PAUSE_WHEN_EMPTY) };
        let mut always_on = Host::<AlwaysOnRules>::new();
        let always_start = always_on.world.tick;
        let mut always_tools = Tools::default();
        for _ in 0..10 {
            assert!(step_if_due(&mut always_on, &mut always_tools));
        }
        assert_eq!(always_on.world.tick, always_start + 10);

        // With PAUSE_WHEN_EMPTY = true, zero connections means zero ticks and zero drift.
        let mut host = Host::<QuietRules>::new();
        let start = host.world.tick;
        let mut tools = Tools::default();
        assert!(!host.has_connections());
        for _ in 0..20 {
            assert!(!step_if_due(&mut host, &mut tools));
        }
        assert_eq!(host.world.tick, start);
        assert_eq!(counts(&host).ticks, 0);

        // Tools commands (`look`, `time step`, `edit`) still work while empty.
        assert!(tools.command(&mut host, "look").starts_with(&format!("tick {start}:")));
        assert!(tools.command(&mut host, "time step 2").contains("running 2 more ticks"));
        let ran = (0..5).filter(|_| step_if_due(&mut host, &mut tools)).count();
        assert_eq!(ran, 2);
        assert_eq!(host.world.tick, start + 2);
        assert_eq!(counts(&host).ticks, 2);
        assert!(tools.command(&mut host, "time run").contains("running"));
        for _ in 0..10 {
            assert!(!step_if_due(&mut host, &mut tools));
        }
        assert_eq!(host.world.tick, start + 2);
        assert!(tools.command(&mut host, "edit e1 Counter.left=0").starts_with("ok"));
        assert!(!should_step(&host, &tools.pace));

        // A newly connected player wakes the world immediately on the very next iteration.
        let proto = protocol(&new_world::<IdleGame>());
        let (server, end) = link();
        host.connect(server);
        assert!(host.has_connections());
        assert!(should_step(&host, &tools.pace));
        end.to.send(FromPlayer::Hello { protocol: proto, key: [1; 16] }.to_bytes()).unwrap();
        for _ in 0..10 {
            assert!(step_if_due(&mut host, &mut tools));
        }
        assert_eq!(host.world.tick, start + 12);
        assert_eq!(counts(&host).ticks, 12);
        assert_eq!(host.players().count(), 1);
        let first_reply = end.from.try_recv().expect("player receives welcome");
        assert!(matches!(ToPlayer::from_bytes(&first_reply), Ok(ToPlayer::Welcome { .. })));

        // Disconnecting runs leave() cleanly on one tick, then freezes with zero drift.
        drop(end);
        assert!(host.has_connections());
        assert!(step_if_due(&mut host, &mut tools));
        assert_eq!(host.world.tick, start + 13);
        assert_eq!(host.players().count(), 0);
        assert_eq!(counts(&host).left, 1);
        assert!(!host.has_connections());
        for _ in 0..30 {
            assert!(!step_if_due(&mut host, &mut tools));
        }
        assert_eq!(host.world.tick, start + 13);
        assert_eq!(counts(&host).ticks, 13);

        // A connection that drops before saying hello is cleaned up and pauses again.
        let (server, end) = link();
        host.connect(server);
        assert!(host.has_connections());
        drop(end);
        assert!(step_if_due(&mut host, &mut tools));
        assert_eq!(host.world.tick, start + 14);
        assert!(!host.has_connections());
        assert!(!step_if_due(&mut host, &mut tools));
        assert_eq!(host.world.tick, start + 14);
    }
}
