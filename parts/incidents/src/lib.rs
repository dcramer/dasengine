//! Things that go wrong now and then: a pipe bursts, a door jams, the power of a whole station fails. A text says what can
//! happen, how often, for how long, and how long people are warned. The game says where it can happen, and what it does.
//!
//! The pace belongs to all of them together: so many seconds between two, and never more than so many at once. So a game
//! can have many kinds without anybody being overwhelmed.
//!
//! ```
//! # use das_entity::World;
//! # use das_incidents::{Book, News, Spots, advance, register};
//! # use das_place::{Place, Spot};
//! let book = Book::read("
//! pace
//!   every 60 to 120
//!   most 2
//! incident burst-pipe
//!   warns 5
//!   lasts 40
//!   fix 6          // seconds of work
//! ").unwrap();
//! # let mut world = World::new();
//! # world.register::<Spot>();
//! # world.register::<Place>();
//! register(&mut world);
//! let pipe = Spot::default();
//! // In every tick. `area` is any number that the game gives to a room or a region.
//! let spots: &Spots = &|_, name| if name == "burst-pipe" { vec![(3, pipe)] } else { vec![] };
//! for news in advance(&mut world, &book, spots) {
//!     match news {
//!         News::Warns(_) | News::Starts(_) | News::Ends { .. } => {}
//!     }
//! }
//! ```

mod read;

use das_entity::{Entity, World, component};
use das_math::Random;
use das_place::Spot;

pub use read::{Book, Kind, Pace};

/// Ticks in a second.
const TICKS: f32 = 60.0;

component! {
    /// Something that goes wrong, from its warning to its end. Its [`Spot`] says where.
    pub struct Incident: nearby {
        /// The number of its kind in the [`Book`].
        kind: u32 = 0,
        /// Where it is, as the game counts. 0 is everywhere.
        area: u32 = 0,
        /// The ticks when it is no longer only a warning, and when it ends by itself.
        starts: u32 = 0,
        ends: u32 = 0,
        /// How far people are with mending it, from 0 to 1. See [`mend`].
        mended: f32 = 0.0,
        /// Whether it already went from a warning to the thing itself.
        started: bool = false,
        spare: u8 = 0,
        more: u16 = 0,
    }

    /// When the next one comes. One in each world, which [`advance`] makes by itself.
    pub struct Timetable {
        /// The tick from which on everything is counted, such as the start of a match. 0 is the first one.
        since: u32 = 0,
        next: u32 = 0,
        /// Counts up, so that each choice is another one.
        count: u32 = 0,
        spare: u32 = 0,
    }

    /// When a kind came the last time. One for each kind that ever came.
    pub struct Last {
        kind: u32 = 0,
        ended: u32 = 0,
    }
}

/// Where a kind can happen now, by its name: the number of the area, and the spot. None if it cannot happen.
pub type Spots<'a> = dyn Fn(&World, &str) -> Vec<(u32, Spot)> + 'a;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum News {
    /// It will go wrong soon. Kinds without a warning leave this out.
    Warns(Entity),
    Starts(Entity),
    /// It is over, and the entity is gone. `mended` if people did it, and not the time.
    Ends {
        incident: Incident,
        spot: Spot,
        mended: bool,
    },
}

pub fn register(world: &mut World) {
    world.register::<Incident>();
    world.register::<Timetable>();
    world.register::<Last>();
}

/// Forgets everything that goes wrong, and counts from this tick on. For a new match.
pub fn begin(world: &mut World, book: &Book) {
    let gone = world.view::<&Incident>().map(|(who, _)| who);
    let gone: Vec<_> = gone.chain(world.view::<&Last>().map(|(who, _)| who)).collect();
    for who in gone {
        world.despawn(who);
    }
    let table = table(world, book);
    let (since, count) = (world.tick, world.get_or_default::<Timetable>(table).count + 1);
    let next = since + wait(world, book, count);
    world.insert(table, Timetable { since, next, count, ..Timetable::default() });
}

fn table(world: &mut World, book: &Book) -> Entity {
    if let Some((there, _)) = world.view::<&Timetable>().next() {
        return there;
    }
    let (since, next) = (world.tick, world.tick + wait(world, book, 0));
    world.spawn((Timetable { since, next, ..Timetable::default() },))
}

/// Ticks until the next one, after so many.
fn wait(world: &World, book: &Book, count: u32) -> u32 {
    let mut random = Random::for_each_of(611, u64::from(world.tick), u64::from(count));
    (random.between(book.pace.every[0], book.pace.every[1]) * TICKS) as u32
}

/// Makes one happen now, whatever the timetable says, for a story or a test. `None` if the book has no such kind.
pub fn cause(world: &mut World, book: &Book, name: &str, area: u32, spot: Spot) -> Option<Entity> {
    let kind = book.number(name)?;
    let of = &book.kinds[kind as usize];
    let starts = world.tick + (of.warns * TICKS) as u32;
    let ends = starts.saturating_add((of.lasts * TICKS) as u32);
    Some(world.spawn((spot, Incident { kind, area, starts, ends, ..Incident::default() })))
}

/// Somebody works on it, or several do: `seconds` is how much they did together. False if it cannot be mended, is only a
/// warning, or is gone.
pub fn mend(world: &mut World, book: &Book, who: Entity, seconds: f32) -> bool {
    let Some(mut incident) = world.get_mut::<Incident>(who) else { return false };
    let fix = book.kinds.get(incident.kind as usize).map_or(0.0, |kind| kind.fix);
    if fix <= 0.0 || !incident.started || seconds.is_nan() {
        return false;
    }
    incident.mended = (incident.mended + seconds.max(0.0) / fix).min(1.0);
    true
}

/// What goes wrong in an area now, by the name of the kind. Not what is only a warning.
pub fn is_on(world: &World, book: &Book, name: &str, area: u32) -> bool {
    let kind = book.number(name);
    world
        .view::<&Incident>()
        .any(|(_, it)| Some(it.kind) == kind && it.started && (it.area == area || it.area == 0))
}

/// Goes on with everything that goes wrong, and starts the next thing when its time has come. Says what is new.
pub fn advance(world: &mut World, book: &Book, spots: &Spots) -> Vec<News> {
    let mut news = Vec::new();
    let tick = world.tick;
    let all: Vec<_> = world.view::<(&Incident, &Spot)>().map(|(who, (it, spot))| (who, *it, *spot)).collect();
    for (who, mut incident, spot) in all {
        if !incident.started && tick >= incident.starts {
            incident.started = true;
            if let Some(mut there) = world.get_mut::<Incident>(who) {
                there.started = true;
            }
            news.push(News::Starts(who));
        }
        let mended = incident.mended >= 1.0;
        if incident.started && (mended || tick >= incident.ends && !cfg!(fault = "incidents_never_end")) {
            world.despawn(who);
            remember(world, incident.kind);
            news.push(News::Ends { incident, spot, mended });
        }
    }
    news.extend(next(world, book, spots).map(News::Warns));
    news
}

fn remember(world: &mut World, kind: u32) {
    let ended = world.tick;
    let there = world.view::<&Last>().find(|(_, last)| last.kind == kind).map(|(who, _)| who);
    let last = Last { kind, ended };
    if let Some(who) = there {
        world.insert(who, last);
    } else {
        world.spawn((last,));
    }
}

/// Starts another one if it is time, and says which.
fn next(world: &mut World, book: &Book, spots: &Spots) -> Option<Entity> {
    let table = table(world, book);
    let at = *world.get::<Timetable>(table)?;
    let now: Vec<Incident> = world.view::<&Incident>().map(|(_, it)| *it).collect();
    let kind_of = |it: &Incident| book.kinds.get(it.kind as usize);
    let age = world.tick.saturating_sub(at.since) as f32 / TICKS;
    // Those with a time of their own come first, and wait for nobody.
    let ready = |number: usize, kind: &Kind| {
        let last = world.view::<&Last>().find(|(_, last)| last.kind as usize == number);
        let rested =
            last.is_none_or(|(_, last)| world.tick.saturating_sub(last.ended) as f32 >= kind.again * TICKS);
        age >= kind.after && rested && !now.iter().any(|it| it.kind as usize == number)
    };
    let punctual = book.kinds.iter().enumerate().find(|(number, kind)| kind.punctual && ready(*number, kind));
    let mut random = Random::for_each_of(612, u64::from(world.tick), u64::from(at.count));
    let picked = if let Some((number, _)) = punctual {
        Some(number)
    } else {
        if world.tick < at.next {
            return None;
        }
        // Nothing small while something large is going on, or about to.
        let busy =
            now.len() >= book.pace.most as usize || now.iter().filter_map(kind_of).any(|kind| kind.alone);
        let soon = book
            .kinds
            .iter()
            .any(|kind| kind.alone && kind.punctual && (kind.after - 20.0..kind.after).contains(&age));
        if (busy || soon) && !cfg!(fault = "everything_goes_wrong_at_once") {
            return None;
        }
        let can = book.kinds.iter().enumerate().filter(|(number, kind)| {
            kind.weight > 0.0 && !kind.punctual && (!kind.alone || now.is_empty()) && ready(*number, kind)
        });
        let can: Vec<_> = can.filter(|(_, kind)| !spots(world, &kind.name).is_empty()).collect();
        let mut left = random.between(0.0, can.iter().map(|(_, kind)| kind.weight).sum());
        can.iter()
            .find(|(_, kind)| {
                left -= kind.weight;
                left <= 0.0
            })
            .or(can.last())
            .map(|(number, _)| *number)
    };
    let count = at.count + 1;
    let wait = wait(world, book, count);
    // Also when nothing could happen, so that nobody asks again in every tick.
    let next = if punctual.is_some() { at.next.max(world.tick + wait) } else { world.tick + wait };
    let kind = picked.map(|number| &book.kinds[number]);
    // Not twice in the same area at a time.
    let mut places = kind.map_or_else(Vec::new, |kind| spots(world, &kind.name));
    places.retain(|(area, _)| *area == 0 || !now.iter().any(|it| it.area == *area));
    let name = kind.map(|kind| kind.name.clone());
    if let Some(mut table) = world.get_mut::<Timetable>(table) {
        (table.count, table.next) = (count, next);
    }
    if places.is_empty() {
        return None;
    }
    let (area, spot) = places[random.below(places.len() as u32) as usize];
    cause(world, book, &name?, area, spot)
}
