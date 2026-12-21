use crate::Follow;
use das_entity::{Entity, World};
use das_math::Vec3;
use das_physics::{Space, What};
use das_place::Spot;

/// Somebody whom a [`Director`] may show.
#[derive(Clone, Copy, Debug)]
pub struct Seen {
    pub who: Entity,
    /// Those of another side are opponents. The same for all where nobody fights.
    pub side: u32,
    /// What they look from, and where to.
    pub eyes: Spot,
    /// How much goes on with them, from 0 to 1: shots, blows, building, or only how fast they move.
    pub busy: f32,
}

/// A camera for those who only watch: it finds where something happens, and stays there for long enough to be followed.
#[derive(Clone, Copy, Debug)]
pub struct Director {
    /// How it stands behind whom it shows.
    pub follow: Follow,
    /// It stays with somebody for at least so many seconds, unless they are gone.
    pub least: f32,
    /// After so many seconds, somebody else is shown if they are nearly as interesting.
    pub most: f32,
    /// An opponent further away than this many metres makes nobody interesting.
    pub near: f32,
    who: Option<Entity>,
    stayed: f32,
}

impl Default for Director {
    fn default() -> Self {
        let follow =
            Follow { offset: Vec3::new(0.55, 0.3, 2.3), late: 0.12, swaps: true, ..Follow::default() };
        Self { follow, least: 4.0, most: 14.0, near: 25.0, who: None, stayed: 0.0 }
    }
}

impl Director {
    /// Whom it shows.
    pub fn who(&self) -> Option<Entity> {
        self.who
    }

    /// Once for each picture, with everybody it may show. Says whether it has just cut to somebody else.
    pub fn step(&mut self, world: &World, all: &[Seen], seconds: f32) -> bool {
        let seconds = if seconds.is_finite() { seconds.max(0.0) } else { 0.0 };
        self.stayed += seconds;
        let now = self.who.and_then(|who| all.iter().find(|seen| seen.who == who));
        let mut cut = false;
        if now.is_none() || self.stayed >= self.least {
            // Whoever is shown has an advantage, which is gone after a while.
            let bonus = if self.stayed < self.most { 1.4 } else { 0.7 };
            let worth = |seen: &Seen| {
                let own = self.who == Some(seen.who);
                (self.interest(world, seen, all) + 0.05) * if own { bonus } else { 1.0 }
            };
            // The smaller id wins a draw, so that the order of the list does not matter.
            let best = all.iter().map(|seen| (worth(seen), seen.who));
            let best = best.max_by(|a, b| a.0.total_cmp(&b.0).then(b.1.cmp(&a.1))).map(|(_, who)| who);
            if best != self.who {
                self.who = best;
                self.follow.cut();
                cut = true;
            }
            if cut || self.stayed >= self.most {
                self.stayed = 0.0;
            }
        }
        if let Some(seen) = all.iter().find(|seen| Some(seen.who) == self.who) {
            self.follow.step(world, &seen.eyes, seen.who, seconds);
        }
        cut
    }

    /// Where to look from. `None` while there is nobody to show.
    pub fn spot(&self, world: &World, all: &[Seen]) -> Option<Spot> {
        let seen = all.iter().find(|seen| Some(seen.who) == self.who)?;
        Some(self.follow.spot(world, &seen.eyes, seen.who))
    }

    fn interest(&self, world: &World, seen: &Seen, all: &[Seen]) -> f32 {
        let space = world.derived_before::<Space>();
        let clear = |way: Vec3| {
            cfg!(fault = "a_director_sees_fights_through_walls")
                || space.as_ref().is_none_or(|space| {
                    space.is_clear(world, &seen.eyes, way, What::layers(self.follow.layers), &[])
                })
        };
        let others =
            all.iter().filter(|other| other.side != seen.side && other.eyes.place == seen.eyes.place);
        let ways = others.map(|other| (other.eyes.at - seen.eyes.at).narrow());
        let mut close: Vec<Vec3> = ways.filter(|way| way.length() < self.near).collect();
        close.sort_by(|a, b| a.length().total_cmp(&b.length()));
        // The nearest few are enough to know, and looking costs time.
        let nearest = close.into_iter().take(4).find(|way| clear(*way));
        let fight = nearest.map_or(0.0, |way| 1.0 - way.length() / self.near);
        fight + if seen.busy.is_finite() { seen.busy.clamp(0.0, 1.0) } else { 0.0 }
    }
}
