use crate::{
    Parcel, Skill, Usage,
    change::Change,
    link::Link,
    record::Recording,
    sim::{Event, InputOf, Outcome, Visitor, advance, begin, kinds, leave, unnamed},
    travel::{self, Answer, Arrived, Came, Departed, Route},
};
use das_entity::{Changes, Entity, Kept, Notes, Whole, World, ask_all, change_all};
use das_game::{Game, read_input};
use das_net::{Account, Announcement, FromPlayer, Nearby, ToPlayer, Used, Viewer, name_from};
use das_place::{Spot, offset};
use std::{
    collections::{BTreeMap, BTreeSet, VecDeque},
    hash::{BuildHasher, Hasher, RandomState},
    marker::PhantomData,
};

/// The part of a game that only the server knows.
pub trait Rules: 'static {
    type Game: Game;
    /// More than this many are told that the world is full. The engine is tested with as many as stand here, so measure
    /// your game before you allow more.
    const MOST_PLAYERS: usize = 250;

    /// Whether this world pauses simulation ticks while no players are connected.
    /// Incoming connections and `cargo das` inspection commands still work immediately.
    const PAUSE_WHEN_EMPTY: bool = false;

    /// Fills the empty world.
    fn start(world: &mut World);

    /// Makes something for a new player to control. It must have a [`Spot`]. The account is the same at every visit, so
    /// whoever comes back can have what [`leave`](Self::leave) put aside for them. See [`Account::GUEST`].
    fn join(world: &mut World, who: Account) -> Entity;

    fn leave(world: &mut World, player: Entity) {
        world.despawn(player);
    }

    /// Something has come from a neighbour, with everything and everyone inside, or is back because it could not go there.
    /// Give what departed a new [`Spot`], because its old place is not here. Ticks inside are those of the other world,
    /// see [`Party::tick`](das_entity::Party::tick). See also [`Depart`](crate::Depart).
    fn arrive(_world: &mut World, _what: &Arrived) {}

    /// Whether a [`Movable`](crate::Movable) may go to a less busy server right now. Say no while people would mind the
    /// short break, such as in the middle of a match.
    fn may_move(_world: &World, _what: Entity) -> bool {
        true
    }

    /// Deletes what is kept about somebody, who has just left. A player may ask for this at any time, and the law of many
    /// countries wants it. What still holds their account after this is made nobody's, and named as a mistake.
    fn forget(_world: &mut World, _who: Account) {}

    /// Whether somebody who has not been here may still come, when the server runs several worlds. A match that is nearly
    /// over may not want them. Whoever was here before or has an invitation always may.
    fn takes_newcomers(_world: &World) -> bool {
        true
    }

    /// Whether this is a good moment to end this world, because a new version of the server is there. The players come
    /// back to a new world at once. A match says yes between two rounds. After [`Settings::finish`](crate::Settings) it
    /// ends anyway. A world that is kept is not asked, because it goes on.
    fn may_end_now(_world: &World) -> bool {
        true
    }

    /// Raise this when older worlds need [`upgrade`](Self::upgrade). New and removed fields do not: a field that
    /// a kept world does not have gets its starting value. A renamed one is new, so its old value is lost.
    const VERSION: u32 = 1;

    /// Brings a world up to date that was kept by an older version of the rules. A copy of it is safe on disk.
    fn upgrade(_world: &mut World, _from: u32) {}

    /// Answers `cargo das ask ...`: questions about this game that the engine cannot answer, such as whether its map is
    /// fair. The world stays as it is. If something has to be worked out, do it in a copy.
    ///
    /// # Errors
    /// For words that mean nothing. Say which do.
    fn answer(_world: &World, _words: &[String]) -> Result<String, String> {
        Err("this game has no answers of its own. They would be in Rules::answer".to_owned())
    }

    /// Everything that happens in one tick, after the players have acted.
    fn tick(world: &mut World, seconds: f32);

    /// How far players are told about things, in metres.
    const REACH: f32 = 150.0;

    /// Where a player sees the world from, for deciding what to send. Not always their body: someone who looks
    /// down on the map sees what is below them.
    fn eye(world: &World, player: Entity) -> Option<Spot> {
        world.get::<Spot>(player).copied()
    }

    /// Whether a player may know about something near them. What this refuses never leaves the server, so no
    /// cheat can show it.
    fn may_know(_world: &World, _player: Entity, _thing: Entity) -> bool {
        true
    }

    /// Players with the same number here may know the same, such as those of one side. Then [`may_know`](Self::may_know)
    /// is asked once for all of them, which matters with hundreds of players. `None` for someone who is not like the
    /// others. One of them is asked for all, also about themselves, so the answer must be right for the others too.
    fn knows_like(_world: &World, _player: Entity) -> Option<u32> {
        None
    }
}

/// A player is sent something every this many ticks.
const SEND_EVERY: u32 = 3;
/// When steps take too long, players get up to this many times fewer packets. That is 5 a second at 60 ticks.
const MOST_RELIEF: u32 = 4;
/// The part of a tick that a step may take before packets become rarer, and the part it may take with more packets for
/// them to come back.
const TOO_BUSY: f64 = 0.6;
const QUIET: f64 = 0.52;
/// Ticks between changes, to see what the last one did.
const PATIENCE: u32 = 30;
/// Someone who connects but says nothing for this many ticks is let go.
const MOST_SILENCE: u32 = 600;
/// What one packet may hold: 256 kbit/s, and twice that in a crowd.
const PACKET_BYTES: usize = 1600;
const CROWD_BYTES: usize = 3200;
const CROWD: usize = 60;
/// What happened is told for this many ticks, and to each player once.
const NEWS_LASTS: u32 = 16;
/// Bytes of announcements in one go. They are only for show, so what does not fit is left out.
const NEWS_BYTES: usize = 700;
/// A player whose inputs are late may catch up this many ticks, and no more. That limits what cheating
/// with the clock can win.
const MOST_CATCH_UP: u32 = 15;
/// Before a new player's first input arrives, their page may still be loading.
const LOADING: u32 = 180;
/// More than this many inputs waiting means the player is ahead for no reason.
const INPUTS_TO_KEEP: usize = 3;
/// Someone who said nothing for this many ticks has lost their connection. A page that plays speaks in every tick.
const LOST: u32 = 60;

/// Players who wait to hear that nothing is kept about them any more.
#[must_use]
pub struct Goodbyes(Vec<Link>);

impl Goodbyes {
    pub fn say(self) {
        for link in self.0 {
            link.send(ToPlayer::Forgotten.to_bytes());
        }
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

/// Somebody who has connected and is not in the world yet.
struct Waiting {
    link: Link,
    silent: u32,
    skill: Skill,
    /// Says that they came from a neighbour.
    ticket: String,
    /// Their greeting, if they have to wait for something else.
    hello: Option<Vec<u8>>,
}

/// Somebody whose ship is between two worlds.
struct Traveller<I> {
    to: u64,
    number: u32,
    ticket: String,
    seat: Seat<I>,
    gone: bool,
}

struct Expected {
    player: Entity,
    account: Account,
    ticket: String,
    until: u32,
}

/// Ticks that somebody who came from a neighbour has for connecting here.
const COMING: u32 = 1800;

struct Seat<I> {
    link: Link,
    player: Entity,
    viewer: Viewer,
    inputs: BTreeMap<u32, I>,
    last_input: u32,
    /// Ticks this player has not used yet.
    credit: u32,
    /// Ticks since the last input was used.
    silent: u32,
    number: u32,
    gone: bool,
    /// The world went back in time, and this player learns that from the packet with this number. What they
    /// did before they knew is void.
    unaware_until: u32,
    /// Heard everything that was announced up to this tick.
    heard: u32,
    account: Account,
    /// As it was known when they came.
    skill: Skill,
    /// Whose key it is, also if they play as a guest because they are here twice.
    owner: Account,
    /// They want everything about them deleted.
    forget: bool,
}

/// Seconds spent on each part of a step, for the performance tools.
#[derive(Clone, Copy, Debug, Default)]
pub struct StepTimes {
    pub listening: f64,
    pub rules: f64,
    pub sending: f64,
}

/// A running world.
pub struct Host<R: Rules> {
    pub world: World,
    /// Mistakes in the rules that were noticed while they ran, each once.
    pub problems: BTreeSet<String>,
    protocol: u64,
    /// How many components and lists the game names, and how many there are by now.
    named: (usize, usize),
    seen: (usize, usize),
    pub(crate) recording: Option<Recording<InputOf<R>>>,
    seats: Vec<Seat<InputOf<R>>>,
    /// Connected, but not yet let in, and for how many ticks.
    waiting: Vec<Waiting>,
    /// Went to a neighbour, but it does not have them yet.
    travellers: Vec<Traveller<InputOf<R>>>,
    /// Came from a neighbour, but their page has not.
    expected: Vec<Expected>,
    /// What neighbours said, for the next tick.
    outside: Vec<Event<InputOf<R>>>,
    /// The tickets of those who are in a parcel that came.
    tickets: BTreeMap<(u64, u32), Vec<(Entity, String)>>,
    /// What to tell neighbours, once everything up to a tick is on the disk.
    answers: Vec<(u32, u64, u32, Answer)>,
    /// Where the page finds each neighbour.
    addresses: BTreeMap<u64, String>,
    /// What matches have shown about people, and `None` for whoever wants to be forgotten.
    learned: Vec<(Account, Option<Skill>)>,
    /// Let in, but without anything to control.
    returning: Vec<Seat<InputOf<R>>>,
    /// Their players left, but the world went back to when they were there.
    left: Vec<Entity>,
    joined: u32,
    nearby: Nearby,
    /// What was announced lately, packed for sending, and when.
    news: VecDeque<(u32, Announcement, Vec<u8>)>,
    pub times: StepTimes,
    /// What the players have cost since this world started.
    pub usage: Usage,
    /// Seconds a step has taken lately.
    usual: f64,
    /// The part of it that goes into sending.
    usual_sending: f64,
    /// Players get this many times fewer packets, because steps take too long.
    relief: u32,
    relief_since: u32,
    clock: fn() -> f64,
    kept: Kept,
    /// Something happened since the last [`changes`](Self::changes) that must not be lost.
    pub keep_now: bool,
    /// Their accounts are deleted, but they do not know yet.
    forgotten: Vec<Link>,
    rules: PhantomData<R>,
}

impl<R: Rules> Default for Host<R> {
    fn default() -> Self {
        Self::new()
    }
}

impl<R: Rules> Host<R> {
    pub fn new() -> Self {
        Self::named(0)
    }

    /// The world of a server that has neighbours. See [`name_of`](crate::name_of).
    pub fn named(here: u64) -> Self {
        let (protocol, world) = begin::<R>(here);
        Self {
            protocol,
            named: kinds(&das_game::new_world::<R::Game>()),
            seen: (0, 0),
            recording: None,
            world,
            seats: Vec::new(),
            waiting: Vec::new(),
            travellers: Vec::new(),
            expected: Vec::new(),
            outside: Vec::new(),
            tickets: BTreeMap::new(),
            answers: Vec::new(),
            addresses: BTreeMap::new(),
            learned: Vec::new(),
            returning: Vec::new(),
            left: Vec::new(),
            joined: 0,
            problems: BTreeSet::new(),
            nearby: Nearby::default(),
            news: VecDeque::new(),
            times: StepTimes::default(),
            usage: Usage::default(),
            usual: 0.0,
            usual_sending: 0.0,
            relief: 1,
            relief_since: 0,
            clock: || 0.0,
            kept: Kept::default(),
            keep_now: false,
            forgotten: Vec::new(),
            rules: PhantomData,
        }
    }

    /// Goes on with a world that was kept. `version` is that of the rules that kept it. Whoever was in it has left.
    pub fn from_kept(whole: &Whole, version: u32) -> Result<Self, String> {
        // It starts as a new one, so that everything is registered that the rules know.
        let mut host = Self::new();
        host.kept = Kept::load(whole, &mut host.world)?;
        host.world.tick += 1;
        if version < R::VERSION {
            R::upgrade(&mut host.world, version);
        }
        let mut visitors: Vec<Entity> = host.world.view::<&Visitor>().map(|(who, _)| who).collect();
        visitors.sort_unstable();
        #[cfg(not(fault = "a_restart_leaves_ghosts"))]
        visitors.into_iter().for_each(|who| leave::<R>(&mut host.world, who));
        Ok(host)
    }

    /// What has to be written to keep this world, since the last time. See [`Kept`].
    pub fn changes(&mut self) -> Changes {
        self.keep_now = false;
        self.kept.changes(&self.world)
    }

    /// Everyone whose account was deleted since the last time. Tell them with [`Goodbyes::say`] when that is on the disk,
    /// and not before.
    pub fn goodbyes(&mut self) -> Goodbyes {
        Goodbyes(std::mem::take(&mut self.forgotten))
    }

    /// Tells everyone that the server is about to stop. Their pages come back when it does.
    pub fn say_goodbye(&mut self) {
        for seat in self.seats.drain(..) {
            seat.link.send(ToPlayer::BackSoon.to_bytes());
        }
    }

    /// Measures steps with this clock. The clock never affects the world.
    pub fn with_clock(mut self, clock: fn() -> f64) -> Self {
        self.clock = clock;
        self
    }

    /// Remembers the last two minutes, to go back to and to check, and why things happened.
    pub fn recorded(mut self) -> Self {
        self.world.keep_notes(Notes::default());
        self.recording = Some(Recording::new(&self.world));
        self
    }

    /// Changes the world between two ticks. Returns the entity, and what would undo it.
    pub fn change(&mut self, change: Change) -> Result<(Entity, Vec<Change>), String> {
        // It counts as part of the next tick. Otherwise players who have this tick would never hear of it.
        self.world.tick += 1;
        let result = change.make(&mut self.world);
        self.world.tick -= 1;
        if let (Ok(_), Some(recording)) = (&result, &mut self.recording) {
            recording.change(self.world.tick, change);
        }
        result
    }

    /// Goes back to an earlier tick. Everyone who was there then goes on from there.
    pub fn go_back(&mut self, tick: u32) -> Result<(), String> {
        let recording = self.recording.as_mut().ok_or("this world is not being recorded")?;
        let before = recording.world_at::<R>(tick, self.world.copy_notes())?;
        let routes = |world: &World| -> Vec<(u32, u32)> {
            world
                .view::<&Route>()
                .map(|(_, route)| (route.sent, route.came))
                .filter(|n| *n != (0, 0))
                .collect()
        };
        if routes(&before) != routes(&self.world) {
            return Err(
                "something has travelled between servers since then, and it cannot be in both".to_owned()
            );
        }
        self.world = before;
        self.expected.retain(|who| self.world.is_alive(who.player));
        self.left.extend(recording.left_after(tick));
        self.left.retain(|player| self.world.is_alive(*player));
        recording.cut(tick);
        self.nearby = Nearby::default();
        self.kept.look_at_everything();
        self.news.clear();
        for index in (0..self.seats.len()).rev() {
            let seat = &mut self.seats[index];
            seat.inputs.clear();
            seat.unaware_until = seat.viewer.next_number();
            seat.heard = tick;
            if self.world.is_alive(seat.player) {
                seat.viewer.restart(seat.player);
                seat.link.send(welcome::<R::Game>(&seat.viewer, tick));
            } else {
                // They had not joined yet.
                self.returning.push(self.seats.remove(index));
            }
        }
        Ok(())
    }

    pub fn connect(&mut self, link: Link) {
        self.connect_as(link, Skill::default());
    }

    /// Somebody who is known to be this good.
    pub fn connect_as(&mut self, link: Link, skill: Skill) {
        self.connect_with(link, skill, String::new());
    }

    /// Somebody who may have a ticket from a neighbour.
    pub fn connect_with(&mut self, link: Link, skill: Skill, ticket: String) {
        self.waiting.push(Waiting { link, silent: 0, skill, ticket, hello: None });
    }

    /// Whether a neighbour answers, and where a page finds it.
    pub fn neighbour(&mut self, name: u64, address: &str, open: bool) {
        self.addresses.insert(name, address.to_owned());
        self.outside.push(Event::Neighbour(name, open));
    }

    /// How busy this server or a neighbour is, in percent of the time that a tick has.
    pub fn hear_busy(&mut self, name: u64, percent: u8) {
        self.outside.push(Event::Busy(name, percent));
    }

    /// How busy this server has been lately, in percent of the time that a tick has.
    pub fn busy(&self) -> u8 {
        let tick = f64::from(das_game::seconds_per_tick::<R::Game>());
        (self.usual / tick * 100.0).clamp(0.0, 200.0) as u8
    }

    /// The oldest parcel for a neighbour that was ready by this tick.
    pub fn parcel(&self, to: u64, by: u32) -> Option<Parcel> {
        let (who, leaving) = travel::first_out(&self.world, to, by)?;
        let mine = self.travellers.iter().filter(|t| t.to == to && t.number == leaving.number && !t.gone);
        Some(Parcel {
            number: leaving.number,
            kind: leaving.kind,
            since: leaving.since,
            tickets: mine.map(|t| (t.seat.player, t.ticket.clone())).collect(),
            bytes: travel::contents(&self.world, who, leaving.size),
        })
    }

    /// A parcel from a neighbour has come. [`answers`](Self::answers) says what to tell it.
    pub fn take_in(&mut self, from: u64, parcel: Parcel) {
        if parcel.kind == travel::FORGET {
            let who =
                parcel.bytes.first_chunk().map_or(Account::GUEST, |who| Account(u64::from_le_bytes(*who)));
            for seat in self.seats.extract_if(.., |seat| !who.is_guest() && seat.owner == who) {
                self.left.push(seat.player);
                self.forgotten.push(seat.link);
            }
            self.learned.push((who, None));
        }
        self.tickets.insert((from, parcel.number), parcel.tickets);
        self.outside.push(Event::Arrive(from, parcel.number, parcel.kind, parcel.bytes));
    }

    /// A neighbour has answered about one of ours.
    pub fn settle(&mut self, to: u64, number: u32, answer: Answer) {
        let (kept, came) = match answer {
            Answer::Kept => (true, 0),
            Answer::Refused { came, why } => {
                self.problems.insert(format!("\"{}\" does not let something in: {why}", name_from(to)));
                (false, came)
            }
        };
        self.outside.push(Event::Settle(to, number, kept, came));
        let there = |t: &mut Traveller<_>| kept && t.to == to && t.number == number;
        for traveller in self.travellers.extract_if(.., there).collect::<Vec<_>>() {
            traveller.seat.link.send(self.elsewhere(to, traveller.ticket));
        }
    }

    fn elsewhere(&self, to: u64, ticket: String) -> Vec<u8> {
        let address = self.addresses.get(&to).cloned().unwrap_or_default();
        ToPlayer::Elsewhere { address, ticket }.to_bytes()
    }

    /// What to tell neighbours about their parcels, for all that happened by this tick.
    pub fn answers(&mut self, by: u32) -> Vec<(u64, u32, Answer)> {
        let ready = self.answers.extract_if(.., |(tick, ..)| *tick <= by);
        ready.map(|(_, from, number, answer)| (from, number, answer)).collect()
    }

    /// Those who came or left with something.
    fn travel(&mut self, departed: Vec<Departed>, came: Vec<Came>) {
        for Departed { to, number, who } in departed {
            for seat in self.seats.extract_if(.., |seat| who.contains(&seat.player)) {
                let ticket = format!("{:016x}", RandomState::new().build_hasher().finish());
                self.travellers.push(Traveller { to, number, ticket, seat, gone: false });
            }
        }
        for came in came {
            match came {
                Came::Answer { from, number, answer } => {
                    self.tickets.remove(&(from, number));
                    self.answers.push((self.world.tick, from, number, answer));
                }
                Came::Things(arrived, number) => self.receive(&arrived, number),
            }
        }
    }

    fn receive(&mut self, arrived: &Arrived, number: u32) {
        self.learned
            .extend(travel::skills(&self.world, arrived).into_iter().map(|(who, skill)| (who, Some(skill))));
        let tickets = self.tickets.get(&(arrived.from, number)).filter(|_| !arrived.is_back);
        let mut resume = Vec::new();
        for (old, new) in &arrived.party.all {
            let Some(visitor) = self.world.get::<Visitor>(*new) else { continue };
            let mine = |t: &Traveller<_>| {
                arrived.is_back && (t.to, t.number, t.seat.player) == (arrived.from, number, *old) && !t.gone
            };
            if let Some(index) = self.travellers.iter().position(mine) {
                resume.push((self.travellers.remove(index).seat, *new));
                continue;
            }
            let ticket = tickets.and_then(|all| all.iter().find(|(who, _)| who == old));
            self.expected.push(Expected {
                player: *new,
                account: Account(visitor.account),
                ticket: ticket.map(|(_, ticket)| ticket.clone()).unwrap_or_default(),
                until: self.world.tick + COMING,
            });
        }
        resume.into_iter().for_each(|(seat, player)| self.sit_down(seat, player));
        if arrived.is_back {
            self.travellers.retain(|t| (t.to, t.number) != (arrived.from, number));
        }
    }

    /// Somebody goes on as somebody who is in the world.
    fn sit_down(&mut self, mut seat: Seat<InputOf<R>>, player: Entity) {
        seat.player = player;
        seat.inputs.clear();
        seat.unaware_until = seat.viewer.next_number();
        seat.heard = self.world.tick;
        seat.viewer.restart(player);
        seat.link.send(welcome::<R::Game>(&seat.viewer, self.world.tick));
        self.seats.push(seat);
    }

    /// Whoever came from a neighbour and never connected leaves. Whoever is on the way there cannot do anything.
    fn mind_travellers(&mut self) {
        let tick = self.world.tick;
        self.left.extend(self.expected.extract_if(.., |who| who.until < tick).map(|who| who.player));
        for traveller in self.travellers.iter_mut().filter(|t| !t.gone) {
            traveller.gone = loop {
                match traveller.seat.link.next() {
                    Ok(Some(_)) => {}
                    Ok(None) => break false,
                    Err(()) => break true,
                }
            };
        }
    }

    /// What there is to remember about people since the last time, and `None` for whoever has to be forgotten.
    pub fn learned(&mut self) -> Vec<(Account, Option<Skill>)> {
        std::mem::take(&mut self.learned)
    }

    pub fn players(&self) -> impl Iterator<Item = Entity> + '_ {
        self.seats.iter().map(|seat| seat.player)
    }

    /// Whether anyone is connected, joining, leaving, or arriving from a neighbour.
    pub fn has_connections(&self) -> bool {
        !self.seats.is_empty()
            || !self.waiting.is_empty()
            || !self.returning.is_empty()
            || !self.travellers.is_empty()
            || !self.expected.is_empty()
            || !self.left.is_empty()
            || !self.outside.is_empty()
    }

    /// What each player was last sent.
    pub fn sent(&self) -> impl Iterator<Item = (Entity, das_net::Sent)> + '_ {
        self.seats.iter().map(|seat| (seat.player, seat.viewer.last))
    }

    /// Moves the world on by one tick.
    pub fn step(&mut self) {
        let start = (self.clock)();
        let mut events = Vec::new();
        // Whoever leaves goes first, because somebody who comes back wants what was put aside then.
        self.listen(&mut events);
        self.mind_travellers();
        self.let_in();
        events.extend(self.left.drain(..).map(Event::Leave));
        events.append(&mut self.outside);
        events.extend(self.returning.iter().map(|seat| Event::Join(seat.account, seat.skill)));
        self.seats.iter_mut().for_each(|seat| seat.use_inputs(&mut events));
        let heard = (self.clock)();
        let Outcome { joined, departed, came, said, keep_now, learned, problems } =
            advance::<R>(&mut self.world, &events, true);
        self.keep(said);
        self.keep_now |= keep_now;
        self.learned.extend(learned.into_iter().map(|(who, skill)| (who, Some(skill))));
        self.problems.extend(problems);
        // Components join the first time somebody uses them.
        let seen = kinds(&self.world);
        if std::mem::replace(&mut self.seen, seen) != seen {
            self.problems.extend(unnamed(&self.world, self.named));
        }
        for (mut seat, player) in self.returning.drain(..).zip(joined) {
            seat.player = player;
            seat.viewer.restart(player);
            seat.link.send(welcome::<R::Game>(&seat.viewer, self.world.tick));
            self.seats.push(seat);
        }
        self.travel(departed, came);
        if let Some(recording) = &mut self.recording {
            recording.tick(&self.world, events);
        }
        let ruled = (self.clock)();
        self.send();
        self.times =
            StepTimes { listening: heard - start, rules: ruled - heard, sending: (self.clock)() - ruled };
        let sent = self.seats.iter().map(|seat| seat.link.take_sent());
        let sent = sent.fold((0, 0), |all, one| (all.0 + one.0, all.1 + one.1));
        let StepTimes { listening, rules, sending } = self.times;
        let seconds = das_game::seconds_per_tick::<R::Game>().into();
        self.usage.tick(seconds, self.seats.len(), sent, listening + rules + sending);
        self.ease();
    }

    /// Past its limit the server sends less often, and nothing else changes. If even that is not enough, the
    /// world runs slower than real time. The clock never affects what happens in the world.
    fn ease(&mut self) {
        let StepTimes { listening, rules, sending } = self.times;
        self.usual += (listening + rules + sending - self.usual) * 0.1;
        self.usual_sending += (sending - self.usual_sending) * 0.1;
        self.relief_since += 1;
        if self.relief_since < PATIENCE {
            return;
        }
        let tick = f64::from(das_game::seconds_per_tick::<R::Game>());
        if self.usual > tick * TOO_BUSY {
            self.relief = (self.relief + 1).min(MOST_RELIEF);
        } else if self.relief > 1 {
            // What a step would take with more packets. Without this it would never dare to go back.
            let with_more = self.usual + self.usual_sending / f64::from(self.relief - 1);
            #[cfg(fault = "it_never_sends_more_again")]
            let with_more = with_more + tick;
            self.relief -= u32::from(with_more < tick * QUIET);
        }
        self.relief_since = 0;
    }

    /// Seconds that a step has taken lately.
    pub fn usual_step(&self) -> f64 {
        self.usual
    }

    /// Packets each player gets in a second.
    pub fn packets_per_second(&self) -> f32 {
        f32::from(<R::Game as Game>::TICKS_PER_SECOND) / (SEND_EVERY * self.relief) as f32
    }

    fn let_in(&mut self) {
        let mut index = 0;
        while index < self.waiting.len() {
            let waiting = &mut self.waiting[index];
            waiting.silent += 1;
            let said = waiting.hello.take().map_or_else(|| waiting.link.next(), |hello| Ok(Some(hello)));
            if let Ok(Some(message)) = &said
                && self.is_on_the_way(message)
            {
                // Their ship is between the worlds. Soon it is clear in which.
                self.waiting[index].hello = said.unwrap_or_default();
                index += 1;
                continue;
            }
            let greeting = match said {
                Ok(None) if self.waiting[index].silent < MOST_SILENCE => {
                    index += 1;
                    continue;
                }
                Ok(None) => Err("said nothing".to_owned()),
                Ok(Some(message)) => FromPlayer::from_bytes(&message),
                Err(()) => Err("gone".to_owned()),
            };
            // Not `swap_remove`: whoever came first gets in first.
            let Waiting { link, skill, ticket, .. } = self.waiting.remove(index);
            match greeting {
                Ok(FromPlayer::Hello { key, .. })
                    if self.seats.len() + self.returning.len() + self.expected.len() >= R::MOST_PLAYERS
                        && !self.expected.iter().any(|who| {
                            !ticket.is_empty() && who.ticket == ticket
                                || who.account == Account::of(&key) && !who.account.is_guest()
                        }) =>
                {
                    let why = "This world is full. Try again in a few minutes.".to_owned();
                    link.send(ToPlayer::Refused(why).to_bytes());
                }
                Ok(FromPlayer::Hello { protocol, key }) if protocol == self.protocol => {
                    let owner = Account::of(&key);
                    let mine = |who: &Expected| {
                        !ticket.is_empty() && who.ticket == ticket
                            || !owner.is_guest() && who.account == owner
                    };
                    let expected =
                        self.expected.iter().position(mine).map(|index| self.expected.remove(index));
                    if let Some((_, gone)) = travel::gone(&self.world, owner)
                        .filter(|(_, gone)| expected.is_none() && self.addresses.contains_key(&gone.to))
                    {
                        link.send(self.elsewhere(gone.to, String::new()));
                        continue;
                    }
                    let account =
                        expected.as_ref().map_or_else(|| self.account_for(owner), |who| who.account);
                    self.joined += 1;
                    let seat = Seat {
                        link,
                        player: Entity::NONE,
                        viewer: Viewer::new(Entity::NONE),
                        inputs: BTreeMap::new(),
                        last_input: 0,
                        credit: 0,
                        silent: 0,
                        number: self.joined,
                        gone: false,
                        unaware_until: 0,
                        heard: self.world.tick,
                        account,
                        skill: if account == owner { skill } else { Skill::default() },
                        owner,
                        forget: false,
                    };
                    match expected {
                        Some(who) => self.sit_down(seat, who.player),
                        None => self.returning.push(seat),
                    }
                }
                Ok(FromPlayer::Hello { .. }) => {
                    link.send(ToPlayer::Outdated.to_bytes());
                }
                _ => {}
            }
        }
    }

    /// Whether somebody who says hello here is in a parcel that has not arrived.
    fn is_on_the_way(&self, hello: &[u8]) -> bool {
        let Ok(FromPlayer::Hello { key, .. }) = FromPlayer::from_bytes(hello) else { return false };
        let Some((_, gone)) = travel::gone(&self.world, Account::of(&key)) else { return false };
        let mut parcels = self.world.view::<&travel::Leaving>();
        parcels.any(|(_, parcel)| (parcel.to, parcel.number) == (gone.to, gone.number))
    }

    /// The same person may open a second window, and then plays there as a guest. But if the first one has fallen
    /// silent, its connection was lost, and they want to go on.
    fn account_for(&mut self, account: Account) -> Account {
        if self.returning.iter().any(|seat| seat.account == account) {
            return Account::GUEST;
        }
        let Some(index) = self.seats.iter().position(|seat| seat.account == account) else { return account };
        #[cfg(not(fault = "a_lost_connection_keeps_its_seat"))]
        let lost = self.seats[index].silent >= LOST;
        #[cfg(fault = "a_lost_connection_keeps_its_seat")]
        let lost = false;
        if account.is_guest() || !lost {
            return Account::GUEST;
        }
        self.left.push(self.seats.remove(index).player);
        account
    }

    /// Reads what players sent. One bad message ends the connection: our own page never sends any.
    fn listen(&mut self, events: &mut Vec<Event<InputOf<R>>>) {
        change_all(&mut self.seats, |seat| seat.gone = !seat.listen());
        let forget: Vec<Account> =
            self.seats.iter().filter(|seat| seat.forget).map(|seat| seat.owner).collect();
        // Everyone who came with that key goes, in all their windows.
        for seat in &mut self.seats {
            seat.gone |= !seat.owner.is_guest() && forget.contains(&seat.owner);
        }
        for seat in self.seats.extract_if(.., |seat| seat.gone) {
            events.push(Event::Leave(seat.player));
            if seat.forget {
                self.forgotten.push(seat.link);
            }
        }
        self.keep_now |= !forget.is_empty();
        self.learned.extend(forget.iter().map(|who| (*who, None)));
        events.extend(forget.into_iter().map(|who| Event::Forget(who, 0)));
    }

    fn keep(&mut self, said: Vec<Announcement>) {
        let tick = self.world.tick;
        self.news.extend(said.into_iter().map(|news| {
            let mut bytes = Vec::new();
            news.put(&mut bytes, &self.world, tick);
            (tick, news, bytes)
        }));
        while self.news.front().is_some_and(|(when, ..)| *when + NEWS_LASTS < tick) {
            self.news.pop_front();
        }
    }

    pub(crate) fn send(&mut self) {
        let world = &self.world;
        // Spread over the ticks, so that no tick has to send to everyone.
        let every = SEND_EVERY * self.relief;
        let due = |seat: &&mut Seat<InputOf<R>>| (world.tick + seat.number).is_multiple_of(every);
        let mut due: Vec<_> = self.seats.iter_mut().filter(due).collect();
        if due.is_empty() {
            return;
        }
        self.nearby.refresh(world);
        let known = Known::to_all::<R>(world, &self.nearby, due.iter().map(|seat| seat.player));
        let (nearby, news) = (&self.nearby, &self.news);
        change_all(&mut due, |seat| seat.send::<R>(world, nearby, &known, news));
    }
}

fn kind_of<R: Rules>(world: &World, player: Entity) -> Option<u32> {
    let kind = R::knows_like(world, player);
    #[cfg(fault = "one_side_answers_for_the_other")]
    let kind = kind.map(|_| 0);
    kind
}

/// What players of the same kind may know, worked out once for all of them.
struct Known(BTreeMap<u32, Vec<(Entity, bool)>>);

impl Known {
    fn to_all<R: Rules>(world: &World, nearby: &Nearby, players: impl Iterator<Item = Entity>) -> Self {
        let mut kinds = BTreeMap::new();
        for player in players {
            if let Some(kind) = kind_of::<R>(world, player) {
                kinds.entry(kind).or_insert(player);
            }
        }
        let things: Vec<Entity> = if kinds.is_empty() { Vec::new() } else { nearby.by_slot().collect() };
        let known = kinds.into_iter().map(|(kind, player)| {
            (kind, ask_all(&things, |thing| (*thing, R::may_know(world, player, *thing))))
        });
        Self(known.collect())
    }

    fn may<R: Rules>(&self, world: &World, player: Entity) -> impl Fn(Entity) -> bool {
        let shared = kind_of::<R>(world, player).and_then(|kind| self.0.get(&kind));
        move |thing| {
            thing == player
                || match shared {
                    // The whole id counts, so that a newcomer does not get the answer for whoever was there before.
                    Some(known) => known.get(thing.slot()).is_some_and(|(who, may)| *who == thing && *may),
                    None => R::may_know(world, player, thing),
                }
        }
    }
}

impl<I: das_entity::Component> Seat<I> {
    fn send<R: Rules>(
        &mut self,
        world: &World,
        nearby: &Nearby,
        known: &Known,
        news: &VecDeque<(u32, Announcement, Vec<u8>)>,
    ) {
        let Some(eye) = R::eye(world, self.player) else { return };
        let mut relevant = nearby.to(world, self.player, &eye, R::REACH);
        let may_know = known.may::<R>(world, self.player);
        relevant.retain(|(thing, _)| may_know(*thing));
        // News is told after the update, but counts too, or a battle would go over the limit just when most is going on.
        let news = self.news_for(world, &eye, news);
        let limit = if relevant.len() > CROWD { CROWD_BYTES } else { PACKET_BYTES } - news.len();
        let used = Used { last_input: self.last_input, waiting: self.inputs.len().min(255) as u8 };
        let packet = self.viewer.update(world, nearby, &relevant, used, limit);
        self.link.send(ToPlayer::Update(packet).to_bytes());
        if !news.is_empty() {
            self.link.send(ToPlayer::Event(news).to_bytes());
        }
    }

    /// What they are to hear since the last time, packed.
    fn news_for(
        &mut self,
        world: &World,
        eye: &Spot,
        news: &VecDeque<(u32, Announcement, Vec<u8>)>,
    ) -> Vec<u8> {
        let near = |spot: &Spot, reach: f32| offset(world, eye, spot).length() <= reach;
        let mut all = Vec::with_capacity(if news.is_empty() { 0 } else { NEWS_BYTES });
        for (_, news, bytes) in news.iter().filter(|(when, ..)| *when > self.heard) {
            let for_them = news.only == self.player
                || news.only.is_none() && news.except != self.player && near(&news.spot, news.reach);
            if for_them && all.len() + bytes.len() <= NEWS_BYTES {
                all.extend(bytes);
            }
        }
        self.heard = world.tick;
        all
    }

    /// False when the player is gone, or sent nonsense.
    fn listen(&mut self) -> bool {
        // A limit, so that a flood from one player cannot hold up the rest.
        for _ in 0..32 {
            match self.link.next() {
                Ok(None) => return true,
                Ok(Some(message)) if self.hear(&message).is_ok() => {}
                _ => return false,
            }
        }
        true
    }

    fn hear(&mut self, message: &[u8]) -> Result<(), String> {
        match FromPlayer::from_bytes(message)? {
            FromPlayer::Got { newest, before } => {
                self.viewer.confirm(newest, before);
                if newest >= self.unaware_until {
                    self.unaware_until = 0;
                }
            }
            FromPlayer::Inputs { last, inputs } => {
                let after = last.checked_add(1).ok_or("inputs never get this far")?;
                let first = after.checked_sub(inputs.len() as u32).ok_or("inputs start at 1")?;
                if self.unaware_until > 0 {
                    self.last_input = self.last_input.max(last);
                    return Ok(());
                }
                for (number, input) in (first..).zip(inputs) {
                    // Far ahead is as impossible as the past.
                    if number > self.last_input && number - self.last_input < 120 {
                        self.inputs.insert(number, read_input(&input)?);
                    }
                }
            }
            FromPlayer::Hello { .. } => {}
            FromPlayer::Forget => {
                self.forget = true;
                return Err("they leave".to_owned());
            }
        }
        Ok(())
    }

    /// Uses the inputs that have arrived. When they are late the player waits rather than drifting on,
    /// so that the browser's guess stays right, and catches up when they come.
    fn use_inputs(&mut self, events: &mut Vec<Event<I>>) {
        self.credit = (self.credit + 1).min(MOST_CATCH_UP);
        self.silent += 1;
        let extra = self.inputs.len().saturating_sub(INPUTS_TO_KEEP);
        let turns = (1 + extra).min(self.credit as usize).min(4);
        #[cfg(fault = "hasty_players_move_faster")]
        let turns = 4;
        for _ in 0..turns {
            let Some((number, input)) = self.inputs.pop_first() else { break };
            self.last_input = number;
            self.silent = 0;
            self.credit = self.credit.saturating_sub(1);
            events.push(Event::Act(self.player, input));
        }
        // Silent for too long. The world must not wait: without this a player could hang in the air.
        if self.silent > if self.last_input == 0 { LOADING } else { MOST_CATCH_UP } {
            events.push(Event::Act(self.player, I::default()));
        }
    }
}

fn welcome<G: Game>(viewer: &Viewer, tick: u32) -> Vec<u8> {
    let (player, start) = (viewer.player, viewer.start());
    ToPlayer::Welcome { player, tick, ticks_per_second: G::TICKS_PER_SECOND, start }.to_bytes()
}
