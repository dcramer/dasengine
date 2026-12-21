//! Everything that a side can learn, as a tree that everybody on it can look at.

use lowlight_shared::{Team, studies};

/// The first column of the ways of which a side takes one.
const WAYS: u32 = 3;

/// Where each study of a side stands: its number, its column from the left, and its row. What comes after something
/// stands to the right of it.
pub fn places(side: u32) -> Vec<(u32, u32, u32)> {
    fn put(side: u32, ways: bool, after: u32, column: u32, row: &mut u32, out: &mut Vec<(u32, u32, u32)>) {
        let next = (1..)
            .zip(&studies::STUDIES)
            .filter(|(_, study)| study.side == side && study.after == after && (study.way > 0) == ways);
        for (number, _) in next {
            let (here, before) = (*row, out.len());
            out.push((number, column, here));
            put(side, ways, number, column + 1, row, out);
            if out.len() == before + 1 {
                *row += 1;
            }
        }
    }
    let mut out = Vec::new();
    put(side, false, 0, 1, &mut 1, &mut out);
    // The ways that shut each other stand on the right.
    put(side, true, 0, WAYS, &mut 1, &mut out);
    out
}

/// How far a side is with a study: `known`, `now`, `can`, `open`, `later`, or `shut` for the rest of the match.
pub fn state(team: &Team, number: u32) -> &'static str {
    let Some(study) = studies::study(number) else { return "shut" };
    if team.knows(number) {
        "known"
    } else if team.study == number {
        "now"
    } else if team.is_shut(study) {
        "shut"
    } else if !team.has_before(study) || team.wells < study.wells {
        "later"
    } else if team.study == 0 && study.cost <= team.ore {
        "can"
    } else {
        "open"
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lowlight_shared::{BROOD, WARDENS};
    use std::collections::BTreeSet;

    #[test]
    fn everything_has_a_place_of_its_own_to_the_right_of_what_it_needs() {
        for side in [WARDENS, BROOD] {
            let places = places(side);
            let all = studies::STUDIES.iter().filter(|study| study.side == side).count();
            assert_eq!(places.len(), all);
            let taken: BTreeSet<_> = places.iter().map(|(_, column, row)| (column, row)).collect();
            assert_eq!(taken.len(), all, "two studies in one place");
            for (number, column, _) in &places {
                let study = studies::study(*number).expect("a study");
                let before = places.iter().find(|(number, ..)| *number == study.after);
                let before =
                    before.map_or(if study.way > 0 { WAYS - 1 } else { 0 }, |(_, column, _)| *column);
                assert_eq!(*column, before + 1);
            }
        }
    }
}
