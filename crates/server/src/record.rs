//! Remembers how a world got to where it is, so that we can go back, and check that it would happen again.

use crate::{
    Skill,
    change::Change,
    host::Rules,
    sim::{Event, InputOf, advance, begin},
};
use das_entity::{Component, Entity, Notes, Reader, World};
use das_net::Account;
use std::collections::BTreeMap;

/// Ticks between two complete saves.
const SAVE_EVERY: u32 = 300;
/// Ticks between two fingerprints.
const PRINT_EVERY: u32 = 30;
/// How many saves are kept in memory: 2 minutes at 60 ticks a second.
const MOST_SAVES: usize = 25;
const MARK: &[u8; 8] = b"DASREC03";

type Prints = Vec<(String, u64)>;

/// The last few minutes of a world.
#[derive(Clone, Debug, PartialEq)]
pub struct Recording<I> {
    saves: BTreeMap<u32, Vec<u8>>,
    events: BTreeMap<u32, Vec<Event<I>>>,
    /// One for each component, so that a difference says where to look.
    prints: BTreeMap<u32, Prints>,
    pub last: u32,
}

/// Where a replay stopped matching.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Difference {
    /// It still matched here.
    pub after: u32,
    /// Here it no longer did.
    pub by: u32,
    pub components: Vec<String>,
}

impl std::fmt::Display for Difference {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(
            f,
            "the same events gave a different world. It still matched at tick {}, and by tick {} these differed: {}. \
             Either the rules changed, or a rule uses something that is not the same every time, such as a clock, \
             a hash map's order or a random number without a seed",
            self.after,
            self.by,
            self.components.join(", ")
        )
    }
}

impl<I: Component> Recording<I> {
    pub fn new(world: &World) -> Self {
        let mut recording = Self {
            saves: BTreeMap::new(),
            events: BTreeMap::new(),
            prints: BTreeMap::new(),
            last: world.tick,
        };
        recording.saves.insert(world.tick, world.save());
        recording
    }

    /// Something that will be part of the tick after `tick`.
    pub(crate) fn change(&mut self, tick: u32, change: Change) {
        self.events.entry(tick + 1).or_default().push(Event::Change(change));
    }

    /// Call after each tick.
    pub(crate) fn tick(&mut self, world: &World, events: Vec<Event<I>>) {
        self.last = world.tick;
        if !events.is_empty() {
            self.events.entry(world.tick).or_default().extend(events);
        }
        if world.tick.is_multiple_of(PRINT_EVERY) {
            self.prints.insert(world.tick, world.fingerprints());
        }
        if world.tick.is_multiple_of(SAVE_EVERY) {
            self.saves.insert(world.tick, world.save());
            if self.saves.len() > MOST_SAVES {
                self.saves.pop_first();
                let first = self.first();
                self.events = self.events.split_off(&(first + 1));
                self.prints = self.prints.split_off(&first);
            }
        }
    }

    /// The earliest tick we can go back to.
    pub fn first(&self) -> u32 {
        self.saves.first_key_value().map_or(self.last, |(tick, _)| *tick)
    }

    /// The world as it was at `tick`, made again from the save before it. `notes` are those from before that save, and
    /// those since then are made again too.
    pub fn world_at<R: Rules>(&self, tick: u32, mut notes: Notes) -> Result<World, String>
    where
        R::Game: das_game::Game<Input = I>,
    {
        let (_, save) =
            self.saves.range(..=tick).next_back().filter(|_| tick <= self.last).ok_or_else(|| {
                format!("tick {tick} is not recorded. There is {} to {}", self.first(), self.last)
            })?;
        // Any component a rule adds later was in the save by name, so its type must be known first.
        let mut world = begin::<R>(0).1;
        world.load(save)?;
        // From here on every reason is found again.
        notes.cut(world.tick);
        world.keep_notes(notes);
        self.run::<R>(&mut world, tick).map_err(|difference| difference.to_string())?;
        Ok(world)
    }

    fn run<R: Rules>(&self, world: &mut World, until: u32) -> Result<(), Difference>
    where
        R::Game: das_game::Game<Input = I>,
    {
        let none = Vec::new();
        let mut after = world.tick;
        while world.tick < until {
            advance::<R>(world, self.events.get(&(world.tick + 1)).unwrap_or(&none), false);
            #[cfg(not(fault = "differences_are_ignored"))]
            if let Some(expected) = self.prints.get(&world.tick) {
                let now = world.fingerprints();
                if now != *expected {
                    let differs = |(name, print): &&(String, u64)| {
                        !expected.iter().any(|(n, p)| n == name && p == print)
                    };
                    let gone = expected.iter().filter(|(name, _)| !now.iter().any(|(n, _)| n == name));
                    let components =
                        now.iter().filter(differs).chain(gone).map(|(name, _)| name.clone()).collect();
                    return Err(Difference { after, by: world.tick, components });
                }
                after = world.tick;
            }
        }
        Ok(())
    }

    /// Plays all of it again, and compares. Returns how many ticks matched.
    pub fn check<R: Rules>(&self) -> Result<u32, String>
    where
        R::Game: das_game::Game<Input = I>,
    {
        let mut world = begin::<R>(0).1;
        let (first, save) = self.saves.first_key_value().ok_or("the recording is empty")?;
        world.load(save)?;
        self.run::<R>(&mut world, self.last).map_err(|difference| difference.to_string())?;
        Ok(self.last - first)
    }

    /// Players who left after `tick`. Only for a tick that is recorded.
    pub(crate) fn left_after(&self, tick: u32) -> impl Iterator<Item = Entity> + '_ {
        self.events.range(tick + 1..).flat_map(|(_, events)| events).filter_map(|event| match event {
            Event::Leave(player) => Some(*player),
            _ => None,
        })
    }

    /// Forgets everything after `tick`.
    pub(crate) fn cut(&mut self, tick: u32) {
        self.saves.retain(|at, _| *at <= tick);
        self.events.retain(|at, _| *at <= tick);
        self.prints.retain(|at, _| *at <= tick);
        self.last = tick;
    }

    /// A file with the first save and everything since.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = MARK.to_vec();
        let number = |out: &mut Vec<u8>, number: usize| out.extend((number as u32).to_le_bytes());
        number(&mut out, self.last as usize);
        let save = self.saves.first_key_value().map(|(_, save)| save.as_slice()).unwrap_or_default();
        number(&mut out, self.first() as usize);
        number(&mut out, save.len());
        out.extend(save);
        number(&mut out, self.events.len());
        for (tick, events) in &self.events {
            number(&mut out, *tick as usize);
            number(&mut out, events.len());
            events.iter().for_each(|event| put_event(&mut out, event));
        }
        number(&mut out, self.prints.len());
        for (tick, prints) in &self.prints {
            number(&mut out, *tick as usize);
            number(&mut out, prints.len());
            for (name, print) in prints {
                out.extend((name.len() as u16).to_le_bytes());
                out.extend(name.bytes());
                out.extend(print.to_le_bytes());
            }
        }
        out
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self, String> {
        let mut reader = Reader::new(bytes);
        if reader.take(8)? != MARK {
            return Err("this is not a recording, or it is from another version of the engine".to_owned());
        }
        let mut out = Self {
            saves: BTreeMap::new(),
            events: BTreeMap::new(),
            prints: BTreeMap::new(),
            last: reader.u32()?,
        };
        let first = reader.u32()?;
        if out.last < first || out.last - first > SAVE_EVERY * MOST_SAVES as u32 {
            return Err(format!("a recording cannot go from tick {first} to {}", out.last));
        }
        let size = reader.count(1)?;
        out.saves.insert(first, reader.take(size)?.to_vec());
        for _ in 0..reader.count(8)? {
            let tick = reader.u32()?;
            let events = (0..reader.count(1)?).map(|_| read_event(&mut reader)).collect::<Result<_, _>>()?;
            out.events.insert(tick, events);
        }
        for _ in 0..reader.count(8)? {
            let tick = reader.u32()?;
            let mut prints = Vec::new();
            for _ in 0..reader.count(10)? {
                prints.push((reader.text()?.to_owned(), reader.u64()?));
            }
            out.prints.insert(tick, prints);
        }
        Ok(out)
    }
}

fn put_event<I: Component>(out: &mut Vec<u8>, event: &Event<I>) {
    match event {
        Event::Change(change) => {
            out.push(0);
            change.put(out);
        }
        Event::Join(who, skill) => {
            out.push(1);
            out.extend(who.0.to_le_bytes());
            out.extend([skill.guess, skill.unsure].map(f32::to_le_bytes).concat());
        }
        Event::Leave(player) => {
            out.push(2);
            out.extend(player.to_bits().to_le_bytes());
        }
        Event::Forget(who, from) => {
            out.push(4);
            out.extend(who.0.to_le_bytes());
            out.extend(from.to_le_bytes());
        }
        Event::Neighbour(who, open) => {
            out.push(5);
            out.extend(who.to_le_bytes());
            out.push(u8::from(*open));
        }
        Event::Busy(who, percent) => {
            out.push(8);
            out.extend(who.to_le_bytes());
            out.push(*percent);
        }
        Event::Arrive(from, number, kind, bytes) => {
            out.push(6);
            out.extend(from.to_le_bytes());
            [*number, *kind, bytes.len() as u32].iter().for_each(|n| out.extend(n.to_le_bytes()));
            out.extend(bytes);
        }
        Event::Settle(to, number, kept, last) => {
            out.push(7);
            out.extend(to.to_le_bytes());
            [*number, u32::from(*kept), *last].iter().for_each(|n| out.extend(n.to_le_bytes()));
        }
        Event::Act(player, input) => {
            out.push(3);
            out.extend(player.to_bits().to_le_bytes());
            let mut bytes = vec![0; I::INFO.size];
            das_entity::write_component(&mut bytes, *input);
            out.extend(bytes);
        }
    }
}

fn read_event<I: Component>(reader: &mut Reader) -> Result<Event<I>, String> {
    Ok(match reader.u8()? {
        0 => Event::Change(Change::read(reader)?),
        1 => {
            let who = Account(reader.u64()?);
            let mut number = || Ok::<_, String>(f32::from_bits(reader.u32()?));
            let skill = Skill { guess: number()?, unsure: number()? };
            if !(skill.guess.is_finite() && skill.unsure.is_finite()) {
                return Err("somebody's skill is no number".to_owned());
            }
            Event::Join(who, skill)
        }
        2 => Event::Leave(Entity::from_bits(reader.u64()?)),
        3 => {
            let player = Entity::from_bits(reader.u64()?);
            let input =
                das_entity::read_component(reader.take(I::INFO.size)?).ok_or("an input is damaged")?;
            Event::Act(player, input)
        }
        4 => Event::Forget(Account(reader.u64()?), reader.u64()?),
        5 => Event::Neighbour(reader.u64()?, reader.u8()? != 0),
        6 => {
            let (from, number, kind) = (reader.u64()?, reader.u32()?, reader.u32()?);
            let size = reader.count(1)?;
            Event::Arrive(from, number, kind, reader.take(size)?.to_vec())
        }
        7 => Event::Settle(reader.u64()?, reader.u32()?, reader.u32()? != 0, reader.u32()?),
        8 => Event::Busy(reader.u64()?, reader.u8()?),
        other => return Err(format!("there is no event of kind {other}")),
    })
}

impl<R: Rules> crate::Host<R> {
    /// For a test: plays the recording of this world again, and compares.
    pub fn check_replay(&self) -> Result<u32, String> {
        self.recording().ok_or("this world is not being recorded")?.check::<R>()
    }

    pub fn recording(&self) -> Option<&Recording<InputOf<R>>> {
        self.recording.as_ref()
    }
}
