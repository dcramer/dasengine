//! Decides which world a player goes to, when one server runs several. Nobody has to choose from a list: whoever opens the
//! page gets a world that is full of people about as good as they are, as far as there is one.
//!
//! It knows nothing of threads or clocks, so a test can play through a whole evening.

use crate::Skill;
use das_math::Random;
use das_net::Account;
use std::collections::BTreeMap;

/// Someone whose connection was lost finds the same world again for this many seconds.
const REMEMBERS: f64 = 180.0;
/// A world where nobody is ends after this many seconds. The first one never does.
const EMPTY: f64 = 60.0;
/// Letters for an invitation. Without those that look like others when read aloud or written down.
const LETTERS: &[u8] = b"ABCDEFGHJKMNPQRSTUVWXYZ23456789";

/// So much more skill in a world counts as much against it as if nobody were there.
const GAP: f32 = 6.0;

/// Every world of this server. `D` is the way into one.
pub struct Hall<D> {
    worlds: BTreeMap<u32, Room<D>>,
    /// Worlds at a time, and players in each.
    most: usize,
    players: usize,
    started: u32,
    random: Random,
}

struct Room<D> {
    door: D,
    invitation: String,
    here: Vec<(Account, Skill)>,
    left: Vec<(Account, f64)>,
    takes_newcomers: bool,
    empty_since: f64,
}

/// How much better or worse somebody surely is than the people of a world. Whoever is new could be anything, so for them
/// every world is right.
fn gap<D>(room: &Room<D>, skill: &Skill) -> f32 {
    if room.here.is_empty() || cfg!(fault = "skill_does_not_matter") {
        return 0.0;
    }
    let sum: f32 = room.here.iter().map(|(_, other)| other.guess).sum();
    ((sum / room.here.len() as f32 - skill.guess).abs() - skill.unsure).max(0.0)
}

/// Where somebody goes.
#[derive(Clone, Debug, PartialEq)]
pub struct Way<D> {
    pub world: u32,
    pub door: D,
    /// Whoever has this comes to the same world.
    pub invitation: String,
}

impl<D: Clone> Hall<D> {
    /// The seed only decides the invitations.
    pub fn new(most: usize, players: usize, seed: u64) -> Self {
        Self { worlds: BTreeMap::new(), most, players, started: 0, random: Random::new(seed) }
    }

    /// Begins another world, whether somebody waits for it or not.
    pub fn start(&mut self, now: f64, begin: impl FnOnce(u32) -> D) -> u32 {
        self.started += 1;
        let mut letter = || char::from(LETTERS[self.random.below(LETTERS.len() as u32) as usize]);
        let invitation = (0..7).map(|_| letter()).collect();
        let room = Room {
            door: begin(self.started),
            invitation,
            here: Vec::new(),
            left: Vec::new(),
            takes_newcomers: true,
            empty_since: now,
        };
        self.worlds.insert(self.started, room);
        self.started
    }

    /// Finds a world for somebody, and counts them as being there until they [`leave`](Self::leave). The error is for them
    /// to read.
    pub fn enter(
        &mut self,
        (who, skill): (Account, Skill),
        invitation: &str,
        now: f64,
        begin: impl FnOnce(u32) -> D,
    ) -> Result<Way<D>, String> {
        let world = self.choose((who, skill), invitation, now)?.unwrap_or_else(|| self.start(now, begin));
        let room = self.worlds.get_mut(&world).expect("it was just chosen");
        room.left.retain(|(other, _)| *other != who);
        room.here.push((who, skill));
        Ok(Way { world, door: room.door.clone(), invitation: room.invitation.clone() })
    }

    /// `None` when it takes another world.
    fn choose(
        &self,
        (who, skill): (Account, Skill),
        invitation: &str,
        now: f64,
    ) -> Result<Option<u32>, String> {
        let has_room = |room: &Room<D>| room.here.len() < self.players;
        let invited = self.worlds.iter().find(|(_, room)| room.invitation.eq_ignore_ascii_case(invitation));
        if let Some((world, room)) = invited {
            if !has_room(room) {
                return Err("The world you were invited to is full. Try again in a few minutes, or open the page without the invitation to play in another one.".to_owned());
            }
            return Ok(Some(*world));
        }
        // They were here a moment ago, or still are in another window.
        #[cfg(not(fault = "a_lost_connection_loses_its_world"))]
        let back = self.worlds.iter().find(|(_, room)| {
            let lately = |(other, at): &(Account, f64)| *other == who && now - at < REMEMBERS;
            !who.is_guest()
                && has_room(room)
                && (room.here.iter().any(|(other, _)| *other == who) || room.left.iter().any(lately))
        });
        #[cfg(fault = "a_lost_connection_loses_its_world")]
        let back = None::<(&u32, &Room<D>)>.filter(|_| now < 0.0 && who.is_guest());
        if let Some((world, _)) = back {
            return Ok(Some(*world));
        }
        // The fullest with people like them, and of those the oldest.
        let open = self.worlds.iter().filter(|(_, room)| room.takes_newcomers && has_room(room));
        let good = |room: &Room<D>| room.here.len() as f32 / self.players as f32 - gap(room, &skill) / GAP;
        let best = open.max_by(|a, b| good(a.1).total_cmp(&good(b.1)).then(b.0.cmp(a.0)));
        match best {
            Some((world, _)) => Ok(Some(*world)),
            None if self.worlds.len() < self.most => Ok(None),
            None => Err("Every world is full. Try again in a few minutes.".to_owned()),
        }
    }

    pub fn leave(&mut self, world: u32, who: Account, now: f64) {
        let Some(room) = self.worlds.get_mut(&world) else { return };
        let Some(index) = room.here.iter().position(|(other, _)| *other == who) else { return };
        room.here.remove(index);
        room.left.retain(|(_, at)| now - at < REMEMBERS);
        if !who.is_guest() {
            room.left.push((who, now));
        }
        if room.here.is_empty() {
            room.empty_since = now;
        }
    }

    /// A world says whether it wants more people.
    pub fn tell(&mut self, world: u32, takes_newcomers: bool) {
        if let Some(room) = self.worlds.get_mut(&world) {
            room.takes_newcomers = takes_newcomers;
        }
    }

    /// Whether this world has been empty for long enough. If so nobody is sent there any more.
    pub fn may_end(&mut self, world: u32, now: f64) -> bool {
        let over = |room: &Room<D>| room.here.is_empty() && now - room.empty_since >= EMPTY;
        let over = world != 1 && self.worlds.get(&world).is_some_and(over);
        if over {
            self.worlds.remove(&world);
        }
        over
    }

    /// This world is gone, whoever was there.
    pub fn end(&mut self, world: u32) {
        self.worlds.remove(&world);
    }

    pub fn door(&self, world: u32) -> Option<D> {
        Some(self.worlds.get(&world)?.door.clone())
    }

    /// One line for each world.
    pub fn describe(&self) -> String {
        let lines = self.worlds.iter().map(|(world, room)| {
            let full = if room.takes_newcomers { "" } else { ", takes no newcomers" };
            let (here, players, invitation) = (room.here.len(), self.players, &room.invitation);
            format!("world {world}: {here} of {players} players, invitation {invitation}{full}\n")
        });
        let empty = self.most - self.worlds.len().min(self.most);
        lines.collect::<String>() + &format!("{empty} more can start")
    }
}
