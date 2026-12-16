//! Who is old enough to play.

/// A month, counted from 1, and a year.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Month {
    pub year: u32,
    pub month: u32,
}

/// Longer than anybody has lived.
const OLDEST: u32 = 125;

/// Whether somebody born then is surely `least` years old. In the month of the birthday it could still be too early, so
/// the answer is no. `None` if nobody alive can be born then.
pub(crate) fn is_old_enough(born: Month, now: Month, least: u32) -> Option<bool> {
    let real = (1..=12).contains(&born.month) && born <= now && now.year - born.year <= OLDEST;
    let turns = Month { year: born.year.saturating_add(least), ..born };
    #[cfg(not(fault = "a_child_may_play_too_early"))]
    let enough = turns < now;
    #[cfg(fault = "a_child_may_play_too_early")]
    let enough = turns.year <= now.year;
    real.then_some(enough)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nobody_plays_before_they_are_surely_old_enough() {
        let now = Month { year: 2026, month: 12 };
        let ask = |month, year| is_old_enough(Month { year, month }, now, 13);
        assert_eq!(ask(11, 2013), Some(true));
        assert_eq!(ask(12, 2013), Some(false), "the birthday may be tomorrow");
        assert_eq!(ask(1, 2014), Some(false));
        assert_eq!(ask(12, 2026), Some(false));
        assert_eq!(ask(6, 1950), Some(true));
        let new_year = Month { year: 2027, month: 1 };
        assert_eq!(is_old_enough(Month { year: 2014, month: 2 }, new_year, 13), Some(false));
        assert_eq!(is_old_enough(Month { year: 2013, month: 12 }, new_year, 13), Some(true));
        for (month, year) in [(0, 2000), (13, 2000), (1, 2027), (1, 1900), (1, 0), (u32::MAX, u32::MAX)] {
            assert_eq!(ask(month, year), None, "{month}/{year}");
        }
        assert_eq!(is_old_enough(Month { year: 2000, month: 1 }, now, u32::MAX), Some(false));
    }
}
