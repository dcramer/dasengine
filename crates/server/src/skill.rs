//! How good somebody is at a game, as far as the matches so far can tell.
//!
//! A guess and how unsure it is, which both change after every match. That is the method of Weng and Lin, "A Bayesian
//! Approximation Method for Online Ranking" (2011), with every side compared with every other. It learns about as fast as
//! TrueSkill, which is patented, and needs no table.

use das_entity::Entity;

/// How much luck there is in one match: with this much more skill somebody wins about three times out of four.
const LUCK: f32 = 25.0 / 6.0;
/// People change, so nobody is ever quite certain.
const CHANGES: f32 = 25.0 / 300.0;
/// However surprising a match was, it never makes a guess more certain than this at once.
const LEAST: f32 = 1e-4;

das_entity::component! {
    /// How good a player is. Only the server knows. The engine puts it on whoever joins, and learns from
    /// [`MatchOver`].
    pub struct Skill {
        /// Everyone starts at 25.
        guess: f32 = 25.0,
        /// The truth is most likely within this much of the guess, and nearly always within three times as much.
        unsure: f32 = 25.0 / 3.0,
    }
}

/// Tell this with `World::tell` when a match has been decided. The engine then learns how good everyone is, and remembers
/// it for their next visit. Leave out whoever came too late to matter.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MatchOver {
    /// The players of each side, the best side first. When everyone is for themselves, each is a side.
    pub sides: Vec<Vec<Entity>>,
    /// Nobody won. Then the order means nothing.
    pub draw: bool,
}

/// What a match says about everyone who was in it. `sides` are in the order in which they ended.
/// One that has nobody says nothing.
pub fn learn(sides: &mut [Vec<Skill>], draw: bool) {
    let total = |side: &Vec<Skill>| {
        let unsure = |skill: &Skill| skill.unsure * skill.unsure + CHANGES * CHANGES;
        (side.iter().map(|skill| skill.guess).sum::<f32>(), side.iter().map(unsure).sum::<f32>())
    };
    let before: Vec<(f32, f32)> = sides.iter().map(total).collect();
    for (own, side) in sides.iter_mut().enumerate() {
        let (guess, unsure) = before[own];
        let (mut better, mut surer) = (0.0, 0.0);
        for (other, (their_guess, their_unsure)) in before.iter().enumerate() {
            if other == own || *their_unsure == 0.0 {
                continue;
            }
            let spread = (unsure + their_unsure + 2.0 * LUCK * LUCK).sqrt();
            let expected = 1.0 / (1.0 + das_math::exp((their_guess - guess) / spread));
            let came = if draw {
                0.5
            } else if own < other {
                1.0
            } else {
                0.0
            };
            better += unsure / spread * (came - expected);
            surer += unsure.sqrt() / spread * (unsure / (spread * spread)) * expected * (1.0 - expected);
        }
        for skill in side {
            let own = skill.unsure * skill.unsure + CHANGES * CHANGES;
            #[cfg(not(fault = "losing_makes_you_better"))]
            let better = own / unsure * better;
            #[cfg(fault = "losing_makes_you_better")]
            let better = own / unsure * better.abs();
            skill.guess += better;
            skill.unsure = (own * (1.0 - own / unsure * surer).max(LEAST)).sqrt();
        }
    }
}

/// How likely the first side beats the second, from 0 to 1.
pub fn chance(first: &[Skill], second: &[Skill]) -> f32 {
    let sum = |side: &[Skill]| side.iter().map(|skill| skill.guess).sum::<f32>();
    let unsure = first.iter().chain(second).map(|skill| skill.unsure * skill.unsure).sum::<f32>();
    let spread = (unsure + 2.0 * LUCK * LUCK).sqrt();
    1.0 / (1.0 + das_math::exp((sum(second) - sum(first)) / spread))
}

/// Shares people out so that the sides are as even as they can be made quickly, and differ by one person at most. Returns
/// the side of each, from 0.
pub fn fair_sides(people: &[Skill], sides: usize) -> Vec<usize> {
    let sides = sides.max(1);
    let mut order: Vec<usize> = (0..people.len()).collect();
    order.sort_by(|a, b| people[*b].guess.total_cmp(&people[*a].guess).then(a.cmp(b)));
    let mut of = vec![0; people.len()];
    let mut sums = vec![0.0_f32; sides];
    // The best of each group of as many as there are sides goes to the side that is worst so far.
    for group in order.chunks(sides) {
        let mut free: Vec<usize> = (0..sides).collect();
        for who in group {
            let worst = (0..free.len()).min_by(|a, b| sums[free[*a]].total_cmp(&sums[free[*b]]));
            let side = free.remove(worst.unwrap_or(0));
            (of[*who], sums[side]) = (side, sums[side] + people[*who].guess);
        }
    }
    // Then two change places for as long as that helps.
    for _ in 0..people.len() {
        let mut best = (1e-3, None);
        for (a, first) in people.iter().enumerate() {
            for (b, second) in people.iter().enumerate().skip(a + 1) {
                let (one, two) = (of[a], of[b]);
                let apart = sums[one] - sums[two];
                let after = apart - 2.0 * (first.guess - second.guess);
                if one != two && apart.abs() - after.abs() > best.0 {
                    best = (apart.abs() - after.abs(), Some((a, b)));
                }
            }
        }
        let (_, Some((a, b))) = best else { break };
        let more = people[b].guess - people[a].guess;
        sums[of[a]] += more;
        sums[of[b]] -= more;
        of.swap(a, b);
    }
    of
}
