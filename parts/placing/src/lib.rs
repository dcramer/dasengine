//! What goes where in a match, a level or a world, so that no two are the same and all of them are good. A text sets the
//! rules: how many of something there are, where there must be one, and how far they are from each other. Everything that the
//! rules leave open is up to chance.
//!
//! The game lists the spots where something could be, each with tags. It gets back which of them are taken.
//!
//! ```
//! # use das_math::Vec3;
//! # use das_placing::{PlacingRules, Spot};
//! let rules = PlacingRules::read("
//! put locked-door
//!   at doorway
//!   count 2 to 4
//!   in prison 1 to 2     // a prison always has one, and never more than two
//!   apart 10             // metres from one to the next
//! put key
//!   at floor
//!   count 1
//!   from locked-door 15
//! ").unwrap();
//! let mut spots = Vec::new();
//! for i in 0..12 {
//!     let at = Vec3::new(i as f32 * 12.0, 0.0, 0.0);
//!     spots.push(Spot::new(at, &["doorway", if i < 3 { "prison" } else { "hall" }]));
//!     spots.push(Spot::new(at + Vec3::Z * 5.0, &["floor"]));
//! }
//! // The same number always gives the same answer. The last argument may forbid what no rule can say.
//! let level = rules.solve(7, &spots, &|_| true).unwrap();
//! assert!(level.of("locked-door").count() >= 2);
//! ```

mod fits;
mod read;

use das_math::{Random, Vec3};

pub use fits::{FitRules, Here, Misfit, Thing, told};
pub use read::{PlacingRules, Put};

/// How often it begins again before it says that the rules cannot be kept.
const TRIES: u32 = 200;

/// Somewhere that something could be.
#[derive(Clone, Debug, PartialEq)]
pub struct Spot {
    pub at: Vec3,
    /// What the rules call it: the kind of spot, the name of the room, whose side it is on.
    pub tags: Vec<String>,
    /// Any number of the game's own, such as that of the room or the door.
    pub number: u32,
}

impl Spot {
    pub fn new(at: Vec3, tags: &[&str]) -> Self {
        Self { at, tags: tags.iter().map(|&tag| tag.to_owned()).collect(), number: 0 }
    }

    pub fn has(&self, tag: &str) -> bool {
        self.tags.iter().any(|own| own == tag)
    }
}

/// One thing at one spot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Chosen {
    /// The number of its kind in [`PlacingRules::puts`], and that of its spot in the list.
    pub kind: usize,
    pub spot: usize,
}

/// What is where.
#[derive(Clone, Debug)]
pub struct Placed<'a> {
    rules: &'a PlacingRules,
    spots: &'a [Spot],
    /// In the order in which they were chosen. The last one is the one that is being tried.
    pub all: Vec<Chosen>,
}

impl<'a> Placed<'a> {
    /// The spots of one kind.
    pub fn of(&self, name: &str) -> impl Iterator<Item = &'a Spot> + '_ {
        let kind = self.rules.puts.iter().position(|put| put.name == name);
        let spots = self.spots;
        self.all.iter().filter(move |it| Some(it.kind) == kind).map(move |it| &spots[it.spot])
    }

    fn count(&self, kind: usize, tag: Option<&str>) -> u32 {
        let is = |it: &&Chosen| it.kind == kind && tag.is_none_or(|tag| self.spots[it.spot].has(tag));
        self.all.iter().filter(is).count() as u32
    }

    /// Whether one more may go there, by every rule that can already be broken.
    fn may(&self, kind: usize, spot: usize) -> bool {
        let (put, here) = (&self.rules.puts[kind], &self.spots[spot]);
        let near = |of: usize, far: f32| {
            far > 0.0
                && self.all.iter().any(|it| it.kind == of && self.spots[it.spot].at.distance(here.at) < far)
        };
        let full =
            put.within.iter().any(|(tag, _, most)| here.has(tag) && self.count(kind, Some(tag)) >= *most);
        let uneven = put.even.iter().any(|(a, b, by)| {
            let [a, b] = [a, b].map(|tag| self.count(kind, Some(tag)) + u32::from(here.has(tag)));
            // One side has to begin, also where both end up with the same.
            a.abs_diff(b) > (*by).max(1) && !cfg!(fault = "one_side_gets_more")
        });
        let away = put.from.iter().any(|(other, far)| {
            self.rules.puts.iter().position(|put| put.name == *other).is_some_and(|other| near(other, *far))
        });
        put.at.iter().all(|tag| here.has(tag))
            && !put.not.iter().any(|tag| here.has(tag))
            && !self.all.iter().any(|it| it.spot == spot)
            && !full
            && !uneven
            && !away
            && (!near(kind, put.apart) || cfg!(fault = "things_are_put_too_near"))
    }

    fn try_one(&mut self, kind: usize, tag: Option<&str>, random: &mut Random, allows: &Allows) -> bool {
        let mut may: Vec<usize> = (0..self.spots.len())
            .filter(|spot| tag.is_none_or(|tag| self.spots[*spot].has(tag)) && self.may(kind, *spot))
            .collect();
        while !may.is_empty() {
            let weight = |spot: &usize| {
                let likes = self.rules.puts[kind].likes.iter();
                likes.filter(|(tag, _)| self.spots[*spot].has(tag)).map(|(_, times)| times).product::<f32>()
            };
            let mut left = random.between(0.0, may.iter().map(weight).sum());
            let picked = may.iter().position(|spot| {
                left -= weight(spot);
                left <= 0.0
            });
            let spot = may.swap_remove(picked.unwrap_or(0));
            self.all.push(Chosen { kind, spot });
            if allows(self) {
                return true;
            }
            self.all.pop();
        }
        false
    }
}

/// What only the game can judge, such as whether one can still get everywhere. It is asked after each thing that is put.
pub type Allows<'a> = dyn Fn(&Placed) -> bool + 'a;

impl PlacingRules {
    /// Puts everything somewhere. The error says which rule could not be kept, and how far it got.
    pub fn solve<'a>(
        &'a self,
        number: u64,
        spots: &'a [Spot],
        allows: &Allows,
    ) -> Result<Placed<'a>, String> {
        let mut told = String::new();
        for attempt in 0..TRIES {
            let mut random = Random::for_each_of(931, number, u64::from(attempt));
            let mut placed = Placed { rules: self, spots, all: Vec::new() };
            match self.attempt(&mut placed, &mut random, allows) {
                Ok(()) => return Ok(placed),
                Err(error) => told = error,
            }
        }
        Err(format!("no answer in {TRIES} tries. {told}"))
    }

    fn attempt(&self, placed: &mut Placed, random: &mut Random, allows: &Allows) -> Result<(), String> {
        for (kind, put) in self.puts.iter().enumerate() {
            let [least, most] = put.count;
            let goal = least + random.below(most - least + 1);
            // First what there must be, then the rest.
            for (tag, least, _) in &put.within {
                while placed.count(kind, Some(tag)) < *least && !cfg!(fault = "a_must_is_only_a_wish") {
                    if !placed.try_one(kind, Some(tag), random, allows) {
                        let has = placed.count(kind, Some(tag));
                        return Err(format!(
                            "\"{}\" needs {least} in \"{tag}\", and only {has} fit. Add spots there, or lower `apart`, `from` or the least number",
                            put.name
                        ));
                    }
                }
            }
            while placed.count(kind, None) < goal && placed.try_one(kind, None, random, allows) {}
            let of = |tag: &String| placed.count(kind, Some(tag));
            if let Some((a, b, by)) = put.even.iter().find(|(a, b, by)| of(a).abs_diff(of(b)) > *by)
                && !cfg!(fault = "one_side_gets_more")
            {
                return Err(format!(
                    "\"{}\" needs as many in \"{a}\" as in \"{b}\", give or take {by}, and it came to {} and {}. Let `count` allow such a number, or add spots",
                    put.name,
                    of(a),
                    of(b)
                ));
            }
            let has = placed.count(kind, None);
            if has < least || has > most {
                return Err(format!(
                    "\"{}\" needs {least} to {most}, and it came to {has}. Give it more spots with the tags {:?}, or change its `count`",
                    put.name, put.at
                ));
            }
        }
        Ok(())
    }
}
