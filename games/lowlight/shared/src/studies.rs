//! What a side can learn with its ore. Each study counts for everyone on the side, from the moment it is done. What a
//! room gives to the side whose machine stands on its well is of the same kind, and is gone with that machine.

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
    /// A larger part of damage to buildings, from turrets and their like, in lit rooms and in dark ones.
    Siege(f32),
    Guards(f32),
    Lit(f32),
    Dark(f32),
    /// The part of the damage to bodies that comes back as health.
    Drinks(f32),
    /// Buildings take a smaller part of damage.
    Tough(f32),
    /// Magazines more than usual that one can carry.
    Rounds(f32),
    /// Larger parts of ore, of points, and of the pace of building and of learning.
    Ore(f32),
    Points(f32),
    Builds(f32),
    Learns(f32),
    /// Seconds that the dead return sooner.
    Back(f32),
    /// Everyone may buy the weapon with this number.
    Arm(u32),
    /// Everyone may grow into the body with this number.
    Body(u32),
    /// Torches cut through a blast door.
    Cuts,
    /// All buildings of this kind grow by a level.
    Grows(u32),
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
    /// Another one that it needs as well, or 0: what a key building has to grow into.
    pub also: u32,
    /// Wells that the side has to hold when it begins. Whoever is shut in at home does not get any further.
    pub wells: u32,
    /// A side takes one of the ways 1 to 3 in a match, and that shuts the others. 0 is for everybody.
    pub way: u32,
    pub gives: Gives,
}

/// By number, from 1.
pub const STUDIES: [Study; 31] = [
    Study {
        name: "Plated suits",
        about: "20 more armour for every warden",
        side: WARDENS,
        cost: 30.0,
        seconds: 100.0,
        after: 0,
        also: 0,
        wells: 1,
        way: 0,
        gives: Gives::Armour(20.0),
    },
    Study {
        name: "Hard rounds",
        about: "Guns and turrets do 12% more harm",
        side: WARDENS,
        cost: 40.0,
        seconds: 110.0,
        after: 0,
        also: 0,
        wells: 1,
        way: 0,
        gives: Gives::Damage(0.12),
    },
    Study {
        name: "Heavy plates",
        about: "Another 25 armour for every warden",
        side: WARDENS,
        cost: 50.0,
        seconds: 165.0,
        after: 1,
        also: 26,
        wells: 2,
        way: 0,
        gives: Gives::Armour(25.0),
    },
    Study {
        name: "Mending machines",
        about: "Everything that was built mends itself slowly",
        side: WARDENS,
        cost: 45.0,
        seconds: 130.0,
        after: 0,
        also: 0,
        wells: 1,
        way: 0,
        gives: Gives::Mends(4.0),
    },
    Study {
        name: "Thick shells",
        about: "15 more health for all of the brood",
        side: BROOD,
        cost: 30.0,
        seconds: 100.0,
        after: 0,
        also: 0,
        wells: 1,
        way: 0,
        gives: Gives::Health(15.0),
    },
    Study {
        name: "Sharp claws",
        about: "Claws, spit and spikes do 12% more harm",
        side: BROOD,
        cost: 40.0,
        seconds: 110.0,
        after: 0,
        also: 0,
        wells: 1,
        way: 0,
        gives: Gives::Damage(0.12),
    },
    Study {
        name: "Thicker shells",
        about: "Another 20 health for all of the brood",
        side: BROOD,
        cost: 50.0,
        seconds: 165.0,
        after: 5,
        also: 28,
        wells: 2,
        way: 0,
        gives: Gives::Health(20.0),
    },
    Study {
        name: "Quick blood",
        about: "All of the brood heals by itself, 3 health a second",
        side: BROOD,
        cost: 45.0,
        seconds: 130.0,
        after: 0,
        also: 0,
        wells: 1,
        way: 0,
        gives: Gives::Heals(3.0),
    },
    Study {
        name: "Shotguns",
        about: "Wardens can buy shotguns at a supply",
        side: WARDENS,
        cost: 20.0,
        seconds: 75.0,
        after: 0,
        also: 0,
        wells: 2,
        way: 0,
        gives: Gives::Arm(kinds::SHOTGUN),
    },
    Study {
        name: "Launchers",
        about: "Wardens can buy grenade launchers at a supply",
        side: WARDENS,
        cost: 40.0,
        seconds: 130.0,
        after: 9,
        also: 30,
        wells: 2,
        way: 0,
        gives: Gives::Arm(kinds::LAUNCHER),
    },
    Study {
        name: "Spitters",
        about: "The brood can grow into spitters",
        side: BROOD,
        cost: 20.0,
        seconds: 75.0,
        after: 0,
        also: 0,
        wells: 3,
        way: 0,
        gives: Gives::Body(kinds::SPITTER),
    },
    Study {
        name: "Brutes",
        about: "The brood can grow into brutes",
        side: BROOD,
        cost: 45.0,
        seconds: 155.0,
        after: 11,
        also: 31,
        wells: 2,
        way: 0,
        gives: Gives::Body(kinds::BRUTE),
    },
    Study {
        name: "Siege",
        about: "Guns do 30% more harm to what the brood has built",
        side: WARDENS,
        cost: 40.0,
        seconds: 110.0,
        after: 0,
        also: 26,
        wells: 2,
        way: 1,
        gives: Gives::Siege(0.3),
    },
    Study {
        name: "Full packs",
        about: "Every warden carries one more magazine and one more grenade",
        side: WARDENS,
        cost: 50.0,
        seconds: 130.0,
        after: 13,
        also: 27,
        wells: 3,
        way: 1,
        gives: Gives::Rounds(1.0),
    },
    Study {
        name: "Bright station",
        about: "Wardens do 15% more harm in rooms that are lit",
        side: WARDENS,
        cost: 40.0,
        seconds: 110.0,
        after: 0,
        also: 26,
        wells: 2,
        way: 2,
        gives: Gives::Lit(0.15),
    },
    Study {
        name: "Sharp turrets",
        about: "Turrets do 40% more harm",
        side: WARDENS,
        cost: 50.0,
        seconds: 130.0,
        after: 15,
        also: 27,
        wells: 3,
        way: 2,
        gives: Gives::Guards(0.4),
    },
    Study {
        name: "Deep drills",
        about: "Pumps bring up 20% more ore",
        side: WARDENS,
        cost: 40.0,
        seconds: 110.0,
        after: 0,
        also: 26,
        wells: 2,
        way: 3,
        gives: Gives::Ore(0.2),
    },
    Study {
        name: "Trained builders",
        about: "Torches build 50% faster",
        side: WARDENS,
        cost: 50.0,
        seconds: 130.0,
        after: 17,
        also: 27,
        wells: 3,
        way: 3,
        gives: Gives::Builds(0.5),
    },
    Study {
        name: "Swarm",
        about: "The brood returns 3 seconds sooner",
        side: BROOD,
        cost: 40.0,
        seconds: 110.0,
        after: 0,
        also: 28,
        wells: 2,
        way: 1,
        gives: Gives::Back(3.0),
    },
    Study {
        name: "Rich blood",
        about: "Every one of the brood earns 30% more points",
        side: BROOD,
        cost: 50.0,
        seconds: 130.0,
        after: 19,
        also: 29,
        wells: 3,
        way: 1,
        gives: Gives::Points(0.3),
    },
    Study {
        name: "Long night",
        about: "The brood does 15% more harm in rooms without power",
        side: BROOD,
        cost: 40.0,
        seconds: 110.0,
        after: 0,
        also: 28,
        wells: 2,
        way: 2,
        gives: Gives::Dark(0.15),
    },
    Study {
        name: "Thirst",
        about: "Harm that the brood does to wardens heals it by a fifth of that",
        side: BROOD,
        cost: 50.0,
        seconds: 130.0,
        after: 21,
        also: 29,
        wells: 3,
        way: 2,
        gives: Gives::Drinks(0.2),
    },
    Study {
        name: "Deep roots",
        about: "Roots drink 20% more ore",
        side: BROOD,
        cost: 40.0,
        seconds: 110.0,
        after: 0,
        also: 28,
        wells: 2,
        way: 3,
        gives: Gives::Ore(0.2),
    },
    Study {
        name: "Hard growth",
        about: "What the brood has grown takes 20% less harm",
        side: BROOD,
        cost: 50.0,
        seconds: 130.0,
        after: 23,
        also: 29,
        wells: 3,
        way: 3,
        gives: Gives::Tough(0.2),
    },
    Study {
        name: "Cutting torches",
        about: "Torches cut through the blast door before the heart",
        side: WARDENS,
        cost: 35.0,
        seconds: 110.0,
        after: 9,
        also: 26,
        wells: 2,
        way: 0,
        gives: Gives::Cuts,
    },
    Study {
        name: "Command deck",
        about: "The command post grows: 40% tougher, and it opens better gear",
        side: WARDENS,
        cost: 30.0,
        seconds: 80.0,
        after: 0,
        also: 0,
        wells: 2,
        way: 0,
        gives: Gives::Grows(kinds::CORE),
    },
    Study {
        name: "Command centre",
        about: "The command post grows again, and opens the last step of each way",
        side: WARDENS,
        cost: 55.0,
        seconds: 140.0,
        after: 26,
        also: 0,
        wells: 3,
        way: 0,
        gives: Gives::Grows(kinds::CORE),
    },
    Study {
        name: "Old heart",
        about: "The heart grows: 40% tougher, and it opens stronger bodies",
        side: BROOD,
        cost: 30.0,
        seconds: 80.0,
        after: 0,
        also: 0,
        wells: 2,
        way: 0,
        gives: Gives::Grows(kinds::HEART),
    },
    Study {
        name: "Ancient heart",
        about: "The heart grows again, and opens the last step of each way",
        side: BROOD,
        cost: 55.0,
        seconds: 140.0,
        after: 28,
        also: 0,
        wells: 3,
        way: 0,
        gives: Gives::Grows(kinds::HEART),
    },
    Study {
        name: "Armoury",
        about: "Supplies grow into armouries: 40% tougher, and fit for launchers",
        side: WARDENS,
        cost: 25.0,
        seconds: 70.0,
        after: 26,
        also: 0,
        wells: 2,
        way: 0,
        gives: Gives::Grows(kinds::SUPPLY),
    },
    Study {
        name: "Deep wombs",
        about: "Wombs grow deeper: 40% tougher, and large enough for brutes",
        side: BROOD,
        cost: 25.0,
        seconds: 70.0,
        after: 28,
        also: 0,
        wells: 2,
        way: 0,
        gives: Gives::Grows(kinds::WOMB),
    },
];

/// The part of its first health that a building gains with each level.
pub const STURDIER: f32 = 0.4;

pub fn study(number: u32) -> Option<&'static Study> {
    STUDIES.get((number as usize).checked_sub(1)?)
}

/// What each room gives to the side whose pump or root works there, by number from 1, and how that is told.
const GIFTS: [Option<(Gives, &str)>; 9] = [
    None,
    None,
    Some((Gives::Ore(0.2), "20% more ore")),
    Some((Gives::Tough(0.15), "Buildings take 15% less harm")),
    Some((Gives::Heals(2.0), "Everyone heals slowly")),
    Some((Gives::Builds(0.3), "Building goes 30% faster")),
    Some((Gives::Points(0.3), "30% more points for everyone")),
    Some((Gives::Back(2.0), "The dead return 2 seconds sooner")),
    Some((Gives::Learns(0.3), "Learning goes 30% faster")),
];

pub fn gift(room: u32) -> Option<(Gives, &'static str)> {
    *GIFTS.get((room as usize).checked_sub(1)?)?
}

/// The building where a side studies.
pub fn place_of(side: u32) -> u32 {
    if side == BROOD { kinds::WOMB } else { kinds::SUPPLY }
}

/// The study that somebody's side needs before it may have this weapon or body, or 0.
pub fn needed_for(gives: Gives) -> u32 {
    (1..).zip(&STUDIES).find(|(_, study)| study.gives == gives).map_or(0, |(number, _)| number)
}

impl Team {
    /// Whether it may have a weapon or a body already.
    pub fn may_have(&self, gives: Gives) -> bool {
        let needs = needed_for(gives);
        needs == 0 || self.knows(needs)
    }

    pub fn knows(&self, number: u32) -> bool {
        number > 0 && self.knows >> number & 1 == 1
    }

    /// The way that it has taken, or 0.
    pub fn way(&self) -> u32 {
        let taken = (1..).zip(&STUDIES).filter(|(number, _)| self.knows(*number) || self.study == *number);
        taken.map(|(_, study)| study.way).max().unwrap_or(0)
    }

    /// Whether another way that was taken has shut this study for the match.
    pub fn is_shut(&self, study: &Study) -> bool {
        study.way != 0 && self.way() != 0 && self.way() != study.way
    }

    /// Whether it knows all that has to come before.
    pub fn has_before(&self, study: &Study) -> bool {
        [study.after, study.also].iter().all(|before| *before == 0 || self.knows(*before))
    }

    /// The level of all its buildings of a kind, from 1.
    pub fn level(&self, kind: u32) -> u32 {
        let grown = (1..).zip(&STUDIES).filter(|(_, study)| study.gives == Gives::Grows(kind));
        1 + grown.filter(|(number, _)| self.knows(*number)).count() as u32
    }

    /// How much more its buildings of a kind stand than those of the first level.
    pub fn stands(&self, kind: u32) -> f32 {
        1.0 + STURDIER * (self.level(kind) - 1) as f32
    }

    /// Whether its machine works on the well of this room.
    pub fn holds(&self, room: u32) -> bool {
        self.holds >> room & 1 == 1
    }

    /// What it could begin now, if it had the ore and nothing else was under way.
    pub fn may_study(&self) -> impl Iterator<Item = u32> + use<> {
        let team = *self;
        (1..=STUDIES.len() as u32).filter(move |number| {
            study(*number).is_some_and(|study| {
                study.side == team.side
                    && !team.knows(*number)
                    && !team.is_shut(study)
                    && team.has_before(study)
                    && team.wells >= study.wells
            })
        })
    }

    /// The sum of what it has learned and of what its rooms give, of one sort.
    pub fn sum(&self, of: impl Fn(Gives) -> Option<f32>) -> f32 {
        let learned = (1..=STUDIES.len() as u32).filter(|number| self.knows(*number));
        let learned = learned.filter_map(|number| Some(study(number)?.gives));
        let rooms = (1..=GIFTS.len() as u32).filter(|room| self.holds(*room));
        let rooms = rooms.filter_map(|room| Some(gift(room)?.0));
        learned.chain(rooms).filter_map(of).sum()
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
    fn everything_but_the_other_ways_can_be_learned_in_some_order() {
        for side in [WARDENS, BROOD] {
            for way in 1..=3 {
                let mut team = Team { side, wells: 9, ..Team::default() };
                let fits =
                    |number: &u32| study(*number).is_some_and(|study| study.way == 0 || study.way == way);
                while let Some(next) = team.may_study().find(fits) {
                    team.knows |= 1 << next;
                }
                let all =
                    (1..).zip(&STUDIES).filter(|(number, study)| study.side == side && fits(number)).count();
                assert_eq!(team.knows.count_ones() as usize, all);
                assert_eq!(team.may_study().next(), None, "the other ways are shut");
            }
        }
    }

    #[test]
    fn a_side_that_is_shut_in_learns_little() {
        for side in [WARDENS, BROOD] {
            let open = |wells| Team { side, wells, ..Team::default() }.may_study().count();
            assert_eq!(open(0), 0);
            assert!(open(1) < open(2));
        }
    }

    #[test]
    fn better_gear_needs_better_buildings() {
        for (side, home, workshop, gear) in [
            (WARDENS, kinds::CORE, kinds::SUPPLY, Gives::Arm(kinds::LAUNCHER)),
            (BROOD, kinds::HEART, kinds::WOMB, Gives::Body(kinds::BRUTE)),
        ] {
            let mut team = Team { side, wells: 9, ..Team::default() };
            let wanted = needed_for(gear);
            team.knows |= 1 << study(wanted).expect("a study").after;
            assert!(!team.may_study().any(|number| number == wanted));
            for grows in [home, workshop] {
                let next =
                    team.may_study().find(|number| study(*number).unwrap().gives == Gives::Grows(grows));
                team.knows |= 1 << next.expect("it can grow");
                assert_eq!(team.level(grows), 2);
            }
            assert!(team.may_study().any(|number| number == wanted));
            assert_eq!(team.stands(home), 1.4);
        }
    }

    #[test]
    fn a_room_gives_only_while_it_is_held() {
        let mut team = Team { side: WARDENS, holds: 1 << 3, ..Team::default() };
        let ore =
            |team: &Team| team.sum(|gives| if let Gives::Ore(part) = gives { Some(part) } else { None });
        assert_eq!(ore(&team), 0.2);
        team.holds = 0;
        assert_eq!(ore(&team), 0.0);
    }
}
