//! Which shapes lie where in the buffer that rays read. What is there stays where it is, so that a picture only sends
//! what is new.

use std::collections::{BTreeMap, BTreeSet};

/// For so many pictures one that found no room is not tried again.
const REFUSED: u32 = 120;

#[derive(Clone, Copy, Debug)]
struct Held {
    from: usize,
    rows: usize,
    /// The last picture that needed it.
    used: u64,
}

/// Room for shapes, counted in rows. Each has the version of its mesh as its name.
#[derive(Debug)]
pub struct Store {
    start: usize,
    end: usize,
    there: BTreeMap<u32, Held>,
    picture: u64,
    refused: BTreeSet<u32>,
    again: u32,
}

/// What a picture has to send.
#[derive(Debug, Default)]
pub struct Plan {
    /// Which of the wanted ones, and to which row.
    pub send: Vec<(usize, usize)>,
    /// Some have to wait for the next picture.
    pub more: bool,
}

impl Store {
    pub fn new(start: usize, end: usize) -> Self {
        Self { start, end, there: BTreeMap::new(), picture: 0, refused: BTreeSet::new(), again: 0 }
    }

    /// Where a shape begins.
    pub fn at(&self, version: u32) -> Option<usize> {
        self.there.get(&version).map(|held| held.from)
    }

    /// Finds room for all that are `wanted`, each with its version and its rows, the most important first. Those in
    /// `fixed` must not go in any case. At most `most` rows are sent at once, or one shape if it is larger.
    pub fn plan(&mut self, wanted: &[(u32, usize)], fixed: &BTreeSet<u32>, most: usize) -> Plan {
        self.picture += 1;
        self.again = self.again.saturating_sub(1);
        if self.again == 0 {
            self.refused.clear();
        }
        for version in wanted.iter().map(|(version, _)| version).chain(fixed) {
            if let Some(held) = self.there.get_mut(version) {
                held.used = self.picture;
            }
        }
        let (mut plan, mut sent) = (Plan::default(), 0);
        for (i, (version, rows)) in wanted.iter().enumerate() {
            if self.there.contains_key(version) || self.refused.contains(version) {
                continue;
            }
            if sent > 0 && sent + rows > most {
                plan.more = true;
                break;
            }
            if let Some(from) = self.make_room(*rows, &wanted[..=i], &wanted[i + 1..], fixed) {
                self.there.insert(*version, Held { from, rows: *rows, used: self.picture });
                plan.send.push((i, from));
                sent += rows;
            } else {
                self.refused.insert(*version);
                self.again = REFUSED;
            }
        }
        plan
    }

    /// Throws away what no picture needs, the oldest first, and then what matters less than this.
    fn make_room(
        &mut self,
        rows: usize,
        before: &[(u32, usize)],
        after: &[(u32, usize)],
        fixed: &BTreeSet<u32>,
    ) -> Option<usize> {
        loop {
            if let Some(from) = self.gap(rows) {
                return Some(from);
            }
            if cfg!(fault = "full_rays_begin_again") {
                self.there.clear();
                continue;
            }
            let old = self.there.iter().filter(|(_, held)| held.used < self.picture);
            let Some(oldest) = old.min_by_key(|(_, held)| held.used).map(|(version, _)| *version) else {
                break;
            };
            self.there.remove(&oldest);
        }
        let ahead: BTreeSet<u32> = before.iter().map(|(version, _)| *version).collect();
        let mut less: Vec<u32> = Vec::new();
        for (version, _) in after {
            if self.there.contains_key(version) && !ahead.contains(version) && !fixed.contains(version) {
                less.push(*version);
            }
        }
        let size = |version: &u32| self.there.get(version).map_or(0, |held| held.rows);
        let taken: usize = self.there.values().map(|held| held.rows).sum();
        let unique: BTreeSet<u32> = less.iter().copied().collect();
        if self.end - self.start - taken + unique.iter().map(size).sum::<usize>() < rows {
            return None;
        }
        while let Some(last) = less.pop() {
            self.there.remove(&last);
            if let Some(from) = self.gap(rows) {
                return Some(from);
            }
        }
        None
    }

    /// The first place where so many rows are free.
    fn gap(&self, rows: usize) -> Option<usize> {
        let mut held: Vec<(usize, usize)> = self.there.values().map(|held| (held.from, held.rows)).collect();
        held.sort_unstable();
        let mut from = self.start;
        for (begins, long) in held {
            if from + rows <= begins {
                return Some(from);
            }
            from = begins + long;
        }
        (from + rows <= self.end).then_some(from)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NONE: BTreeSet<u32> = BTreeSet::new();

    fn check(store: &Store) {
        let mut held: Vec<_> = store.there.values().map(|held| (held.from, held.rows)).collect();
        held.sort_unstable();
        assert!(
            held.windows(2).all(|two| two[0].0 + two[0].1 <= two[1].0),
            "two shapes share a place: {held:?}"
        );
        assert!(held.iter().all(|(from, rows)| *from >= store.start && from + rows <= store.end));
    }

    /// Larger than all the room there is, as in a hall full of scans: every two seconds all of it was sent again.
    #[test]
    fn a_scene_that_does_not_fit_is_not_sent_again_and_again() {
        let mut store = Store::new(10, 1010);
        let wanted: Vec<(u32, usize)> = (0..30).map(|i| (i, 40 + i as usize)).collect();
        for _ in 0..30 {
            store.plan(&wanted, &NONE, 200);
        }
        check(&store);
        let sent: usize = (0..1000).map(|_| store.plan(&wanted, &NONE, 200).send.len()).sum();
        assert_eq!(sent, 0, "nothing moved, and still shapes were sent");
        assert!((0..18).all(|i| store.at(i).is_some()), "the nearest should be there");
    }

    #[test]
    fn what_comes_near_takes_the_place_of_what_is_far() {
        let mut store = Store::new(0, 100);
        store.plan(&[(1, 50), (2, 50)], &NONE, 1000);
        store.plan(&[(3, 40), (1, 50), (2, 50)], &NONE, 1000);
        assert!(store.at(3).is_some() && store.at(1).is_some() && store.at(2).is_none());
        // Unless something else still points to it.
        store.plan(&[(4, 60), (3, 40), (1, 50)], &BTreeSet::from([1, 3]), 1000);
        assert!(store.at(4).is_none() && store.at(1).is_some());
        check(&store);
    }

    #[test]
    fn a_picture_sends_only_so_much_and_the_rest_follows() {
        let mut store = Store::new(0, 10_000);
        let wanted: Vec<(u32, usize)> = (0..20).map(|i| (i, 100)).collect();
        let first = store.plan(&wanted, &NONE, 350);
        assert!(first.more && first.send.len() == 3);
        let pictures = (1..50).take_while(|_| store.plan(&wanted, &NONE, 350).more).count();
        assert_eq!(pictures, 5);
        assert!((0..20).all(|i| store.at(i).is_some()));
        // One that is larger than that still comes.
        assert_eq!(store.plan(&[(99, 5000)], &NONE, 350).send.len(), 1);
        check(&store);
    }

    #[test]
    fn shapes_never_overlap_whatever_comes_and_goes() {
        let mut seed = 3;
        let mut dice = |most: u64| {
            seed = das_math::mixed(seed, 11);
            (seed >> 20) % most
        };
        let mut store = Store::new(7, 2000);
        for _ in 0..3000 {
            let wanted: Vec<(u32, usize)> = (0..dice(40))
                .map(|_| dice(90) as u32)
                .map(|version| (version, 20 + version as usize * 3))
                .collect();
            let fixed: BTreeSet<u32> = store.there.keys().copied().filter(|_| dice(9) == 0).collect();
            let places: Vec<_> = fixed.iter().map(|version| store.at(*version)).collect();
            store.plan(&wanted, &fixed, 500);
            check(&store);
            assert_eq!(places, fixed.iter().map(|version| store.at(*version)).collect::<Vec<_>>());
        }
    }
}
