//! Moves a world on by one tick. Everything from outside comes in as an [`Event`], so the same start and
//! the same events always give the same world. Recording and going back rest on that.

use crate::{
    MatchOver, Skill, balance,
    change::Change,
    host::Rules,
    travel::{self, Came, Departed, Here},
};
use das_entity::{Audience, Entity, Info, World};
use das_game::{Game, new_world, seconds_per_tick};
use das_net::{Account, Announcement, protocol};

pub(crate) type InputOf<R> = <<R as Rules>::Game as Game>::Input;

das_entity::component! {
    /// Somebody plays this. Only the server has it. It is how a world that was kept knows who was in it.
    pub struct Visitor {
        account: u64 = 0,
    }
}

/// Tell this with [`World::tell`] after something that must not be lost, such as a trade. The world is then kept at the
/// end of the tick, all of it as of that moment, and not only every few seconds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KeepNow;

/// A world at its start, and what tells a browser whether it knows the same components.
pub(crate) fn begin<R: Rules>(here: u64) -> (u64, World) {
    let mut world = new_world::<R::Game>();
    // Before the server's own components join: browsers know nothing about those.
    let protocol = protocol(&world);
    world.register::<Visitor>();
    world.register::<Skill>();
    travel::register(&mut world);
    if here != 0 {
        world.spawn(Here { name: here, ..Here::default() });
    }
    R::start(&mut world);
    (protocol, world)
}

/// Components that browsers should get but have never heard of, because the game does not name them. The first
/// `(components, lists)` are those that it does name.
pub(crate) fn unnamed(world: &World, (components, lists): (usize, usize)) -> Vec<String> {
    let sent = |info: &Info| info.audience != Audience::Nobody;
    let missing = |info: &Info, how: &str| {
        let name = info.name;
        format!(
            "{name} is sent to browsers, but they do not know it. Add world.{how}::<{name}>() to Game::register, or call the register function of the crate that it comes from there"
        )
    };
    let alone = world.registry().all().skip(components).map(|(_, info)| (info, "register"));
    let listed = world.list_kinds().skip(lists).map(|(_, info)| (info, "register_list"));
    alone.chain(listed).filter(|(info, _)| sent(info)).map(|(info, how)| missing(info, how)).collect()
}

/// How many components and lists there are.
pub(crate) fn kinds(world: &World) -> (usize, usize) {
    (world.registry().all().count(), world.list_kinds().count())
}

pub(crate) fn leave<R: Rules>(world: &mut World, player: Entity) {
    R::leave(world, player);
    world.remove::<Visitor>(player);
    world.remove::<Skill>(player);
}

/// Deletes an account. Whatever the rules overlook loses its owner here, so that the promise to the player holds in every
/// game. Returns what they overlooked.
fn forget<R: Rules>(world: &mut World, who: Account, from: u64) -> Vec<String> {
    if who.is_guest() {
        return Vec::new();
    }
    R::forget(world, who);
    travel::spread_forget(world, who, from);
    #[cfg(fault = "what_the_rules_overlook_stays")]
    return Vec::new();
    #[cfg(not(fault = "what_the_rules_overlook_stays"))]
    let found = world.replace_number(who.0, Account::GUEST.0);
    #[cfg(not(fault = "what_the_rules_overlook_stays"))]
    found.into_iter().map(|field| format!("{field} still named somebody whose account was deleted. It names nobody now, but the rest of it is still there. Remove it in Rules::forget, or clear the field there if the rest may stay")).collect()
}

/// Learns from a match. What it found out about guests is good for as long as they stay.
fn judge(world: &mut World, over: &MatchOver) -> Vec<(Account, Skill)> {
    let known = |who: &Entity| world.get::<Skill>(*who).map(|skill| (*who, *skill));
    let sides: Vec<Vec<(Entity, Skill)>> =
        over.sides.iter().map(|side| side.iter().filter_map(known).collect()).collect();
    let mut skills: Vec<Vec<Skill>> =
        sides.iter().map(|side| side.iter().map(|(_, skill)| *skill).collect()).collect();
    crate::skill::learn(&mut skills, over.draw);
    let mut learned = Vec::new();
    for ((who, _), skill) in sides.into_iter().flatten().zip(skills.into_iter().flatten()) {
        world.insert(who, skill);
        let account = Account(world.get_or_default::<Visitor>(who).account);
        if !account.is_guest() {
            learned.push((account, skill));
        }
    }
    learned
}

/// Something from outside the world, in the order it happened.
#[derive(Clone, Debug, PartialEq)]
pub enum Event<I> {
    Change(Change),
    Join(Account, Skill),
    Leave(Entity),
    /// They have left, and nothing may be kept about them. The number is that of the neighbour who said so, or 0.
    Forget(Account, u64),
    /// Whether a neighbour answers.
    Neighbour(u64, bool),
    /// How busy this server or a neighbour is, in percent of the time for a tick.
    Busy(u64, u8),
    /// A parcel from a neighbour: who that is, its number, its kind, and what is in it.
    Arrive(u64, u32, u32, Vec<u8>),
    /// What a neighbour said about ours: who, which number, whether it has it now, and the last number that it knows.
    Settle(u64, u32, bool, u32),
    Act(Entity, I),
}

/// What a tick has for the players.
pub(crate) struct Outcome {
    /// Who joined, in order.
    pub joined: Vec<Entity>,
    pub departed: Vec<Departed>,
    pub came: Vec<Came>,
    pub said: Vec<Announcement>,
    /// Something happened that must not be lost.
    pub keep_now: bool,
    /// What a match has shown about people.
    pub learned: Vec<(Account, Skill)>,
    /// Mistakes in the rules.
    pub problems: Vec<String>,
}

/// Ticks have 32 bits, which is 828 days at 60 a second. From here on it is two months.
const LAST_TICKS: u32 = u32::MAX - 60 * 24 * 3600 * 60;

/// Runs one tick. `done` changes were already made between the ticks.
pub(crate) fn advance<R: Rules>(world: &mut World, events: &[Event<InputOf<R>>], done: bool) -> Outcome {
    let seconds = seconds_per_tick::<R::Game>();
    let mut joined = Vec::new();
    world.tick += 1;
    let mut ready = false;
    let mut left_over = Vec::new();
    let mut came = Vec::new();
    let mut rounds: Vec<Vec<(Entity, InputOf<R>)>> = Vec::new();
    let mut events = events.iter().peekable();
    while let Some(event) = events.next() {
        // Everyone who acts sees the world as it was before anyone acted.
        if matches!(event, Event::Act(..)) && !ready {
            R::Game::prepare(world);
            world.refresh_all();
            ready = true;
        }
        match event {
            Event::Change(change) if !done => {
                // It worked when it was recorded. If it does not now, the fingerprints will tell.
                let _ = change.make(world);
            }
            Event::Change(_) => {}
            Event::Join(who, skill) => {
                let player = R::join(world, *who);
                assert!(
                    world.has::<das_place::Spot>(player),
                    "Rules::join must return an entity with a Spot"
                );
                world.insert(player, Visitor { account: who.0 });
                world.insert(player, *skill);
                joined.push(player);
            }
            Event::Leave(player) => leave::<R>(world, *player),
            Event::Forget(who, from) => {
                left_over.extend(forget::<R>(world, *who, *from));
            }
            Event::Neighbour(who, open) => travel::neighbour(world, *who, *open),
            Event::Busy(who, percent) => balance::hear(world, *who, *percent),
            Event::Arrive(from, number, kind, bytes) => {
                if *kind == travel::FORGET {
                    let who =
                        bytes.first_chunk().map_or(Account::GUEST, |who| Account(u64::from_le_bytes(*who)));
                    // Only the first time does this find anything.
                    left_over.extend(forget::<R>(world, who, *from));
                }
                came.extend(travel::arrive::<R>(world, (*from, *number, *kind), bytes));
            }
            Event::Settle(to, number, kept, last) => {
                came.extend(travel::settle::<R>(world, (*to, *number), *kept, *last));
            }
            // Who was late acts more than once, right after each other. Everyone's first act comes first.
            Event::Act(player, input) => {
                let round =
                    rounds.iter().rposition(|round| round.last().is_some_and(|(last, _)| last == player));
                let round = round.map_or(0, |round| round + 1);
                if round == rounds.len() {
                    rounds.push(Vec::new());
                }
                rounds[round].push((*player, *input));
                if !matches!(events.peek(), Some(Event::Act(..))) {
                    for round in rounds.drain(..) {
                        R::Game::act_all(world, &round, seconds);
                    }
                }
            }
        }
    }
    if !ready {
        R::Game::prepare(world);
        world.refresh_all();
    }
    R::tick(world, seconds);
    if world.tick.is_multiple_of(R::Game::TICKS_PER_SECOND.into()) {
        balance::balance::<R>(world);
    }
    // Nobody asks about things that ended this long ago.
    world.forget_ended_before(world.tick.saturating_sub(600));
    let said = world.hear::<Announcement>();
    let mut wrong = Vec::new();
    let departed = travel::depart(world, &mut wrong);
    let keep_now = !world.hear::<KeepNow>().is_empty() || !departed.is_empty() || !came.is_empty();
    let learned = world.hear::<MatchOver>().iter().flat_map(|over| judge(world, over)).collect();
    let mut problems = world.forget_mail();
    problems.extend(left_over);
    problems.extend(wrong);
    if world.tick > LAST_TICKS {
        problems.push("this world is about two years old, and its clock ends in less than two months. After that the server stops. Move what has to stay into a new world".to_owned());
    }
    Outcome { joined, departed, came, said, keep_now, learned, problems }
}
