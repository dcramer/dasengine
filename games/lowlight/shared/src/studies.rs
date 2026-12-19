//! What a side can learn with its ore. Each study counts for everyone on the side, from the moment it is done.

use crate::{BROOD, Team, WARDENS, kinds};

/// What a study is good for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Gives {
    /// More armour for every body.
    Armour(f32),
    /// More health for every body.
    Health(f32),
    /// A larger part of damage for everything that the side fights with.
    Damage(f32),
    /// Buildings mend themselves by this much in a second.
    Mends(f32),
    /// Bodies heal by this much in a second.
    Heals(f32),
}

pub struct Study {
    pub name: &'static str,
    pub about: &'static str,
    pub side: u32,
    pub cost: f32,
    /// While at least one supply or womb works.
    pub seconds: f32,
    /// The study that has to come before it, or 0.
    pub after: u32,
    pub gives: Gives,
}

/// By number, from 1.
pub const STUDIES: [Study; 8] = [
    Study {
        name: "Plated suits",
        about: "20 more armour for every warden",
        side: WARDENS,
        cost: 25.0,
        seconds: 45.0,
        after: 0,
        gives: Gives::Armour(20.0),
    },
    Study {
        name: "Hard rounds",
        about: "Guns and turrets do 12% more harm",
        side: WARDENS,
        cost: 30.0,
        seconds: 50.0,
        after: 0,
        gives: Gives::Damage(0.12),
    },
    Study {
        name: "Heavy plates",
        about: "Another 25 armour for every warden",
        side: WARDENS,
        cost: 40.0,
        seconds: 75.0,
        after: 1,
        gives: Gives::Armour(25.0),
    },
    Study {
        name: "Mending machines",
        about: "Everything that was built mends itself slowly",
        side: WARDENS,
        cost: 35.0,
        seconds: 60.0,
        after: 0,
        gives: Gives::Mends(4.0),
    },
    Study {
        name: "Thick shells",
        about: "15 more health for all of the brood",
        side: BROOD,
        cost: 25.0,
        seconds: 45.0,
        after: 0,
        gives: Gives::Health(15.0),
    },
    Study {
        name: "Sharp claws",
        about: "Claws, spit and spikes do 12% more harm",
        side: BROOD,
        cost: 30.0,
        seconds: 50.0,
        after: 0,
        gives: Gives::Damage(0.12),
    },
    Study {
        name: "Thicker shells",
        about: "Another 20 health for all of the brood",
        side: BROOD,
        cost: 40.0,
        seconds: 75.0,
        after: 5,
        gives: Gives::Health(20.0),
    },
    Study {
        name: "Quick blood",
        about: "All of the brood heals by itself, 3 health a second",
        side: BROOD,
        cost: 35.0,
        seconds: 60.0,
        after: 0,
        gives: Gives::Heals(3.0),
    },
];

pub fn study(number: u32) -> Option<&'static Study> {
    STUDIES.get((number as usize).checked_sub(1)?)
}

/// The building where a side studies.
pub fn place_of(side: u32) -> u32 {
    if side == BROOD { kinds::WOMB } else { kinds::SUPPLY }
}

impl Team {
    pub fn knows(&self, number: u32) -> bool {
        number > 0 && self.knows >> number & 1 == 1
    }

    /// What it could begin now, if it had the ore and nothing else was under way.
    pub fn may_study(&self) -> impl Iterator<Item = u32> + use<> {
        let team = *self;
        (1..=STUDIES.len() as u32).filter(move |number| {
            study(*number).is_some_and(|study| {
                study.side == team.side
                    && !team.knows(*number)
                    && (study.after == 0 || team.knows(study.after))
            })
        })
    }

    /// The sum of what it has learned of one sort.
    pub fn sum(&self, of: impl Fn(Gives) -> Option<f32>) -> f32 {
        (1..=STUDIES.len() as u32)
            .filter(|number| self.knows(*number))
            .filter_map(|number| of(study(number)?.gives))
            .sum()
    }

    /// How far the study that is under way has come, from 0 to 1.
    pub fn part(&self) -> f32 {
        study(self.study).map_or(0.0, |study| (self.studied / study.seconds).min(1.0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everything_can_be_learned_in_some_order() {
        for side in [WARDENS, BROOD] {
            let mut team = Team { side, ..Team::default() };
            while let Some(next) = team.may_study().next() {
                team.knows |= 1 << next;
            }
            let all = STUDIES.iter().filter(|study| study.side == side).count();
            assert_eq!(team.knows.count_ones() as usize, all);
        }
    }
}
