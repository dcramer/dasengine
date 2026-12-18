//! The same work for many things, on several cores.

use crate::helpers;
use std::sync::{
    Mutex, PoisonError,
    atomic::{AtomicUsize, Ordering},
};

/// Fewer than this for each core are not worth waking it.
const LEAST: usize = 8;
/// Groups for each core. More than one, so that a core with easy ones helps with the rest.
const GROUPS: usize = 4;

/// Asks `work` about each item, and gives the answers in the same order. It cannot change the world, and no answer can
/// depend on another, so the result is the same on one core and on many.
pub fn ask_all<T: Sync, A: Send>(all: &[T], work: impl Fn(&T) -> A + Sync) -> Vec<A> {
    ask_on(helpers::cores(), LEAST, all, work)
}

/// As [`ask_all`], for a few questions that each take long, more than about 0.05 ms. Even two of them go to two cores.
pub fn ask_few<T: Sync, A: Send>(all: &[T], work: impl Fn(&T) -> A + Sync) -> Vec<A> {
    ask_on(helpers::cores(), 1, all, work)
}

/// Changes each item by itself. None can see another, so the result is the same on one core and on many.
pub fn change_all<T: Send>(all: &mut [T], work: impl Fn(&mut T) + Sync) {
    change_on(helpers::cores(), all, work);
}

pub(crate) fn ask_on<T: Sync, A: Send>(
    cores: usize,
    least: usize,
    all: &[T],
    work: impl Fn(&T) -> A + Sync,
) -> Vec<A> {
    let cores = cores.min(all.len().div_ceil(least));
    if cores <= 1 {
        return all.iter().map(work).collect();
    }
    let groups: Vec<(&[T], Mutex<Vec<A>>)> =
        all.chunks(size_of_group(all.len(), cores)).map(|group| (group, Mutex::default())).collect();
    each_once(cores, groups.len(), &|index| {
        let (group, answers) = &groups[index];
        let found = group.iter().map(&work).collect();
        *answers.lock().unwrap_or_else(PoisonError::into_inner) = found;
    });
    let answers = groups.into_iter();
    answers.flat_map(|(_, answers)| answers.into_inner().unwrap_or_else(PoisonError::into_inner)).collect()
}

fn change_on<T: Send>(cores: usize, all: &mut [T], work: impl Fn(&mut T) + Sync) {
    let cores = cores.min(all.len().div_ceil(LEAST));
    if cores <= 1 {
        return all.iter_mut().for_each(work);
    }
    let size = size_of_group(all.len(), cores);
    let groups: Vec<Mutex<&mut [T]>> = all.chunks_mut(size).map(Mutex::new).collect();
    each_once(cores, groups.len(), &|index| {
        // Only one core ever takes this group.
        groups[index].lock().unwrap_or_else(PoisonError::into_inner).iter_mut().for_each(&work);
    });
}

fn size_of_group(count: usize, cores: usize) -> usize {
    count.div_ceil(cores * GROUPS).max(1)
}

/// Calls `work` once with every number below `count`.
fn each_once(cores: usize, count: usize, work: &(dyn Fn(usize) + Sync)) {
    let next = AtomicUsize::new(0);
    helpers::together(cores, &|| {
        loop {
            let index = next.fetch_add(1, Ordering::Relaxed);
            if index >= count {
                return;
            }
            work(index);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::panic::{AssertUnwindSafe, catch_unwind};

    #[test]
    fn answers_keep_their_order_on_any_number_of_cores() {
        let all: Vec<u64> = (0..1003).collect();
        let square = |n: &u64| n * n;
        let right: Vec<u64> = all.iter().map(square).collect();
        for cores in [0, 1, 2, 3, 7, 8, 64, 5000] {
            assert_eq!(ask_on(cores, LEAST, &all, square), right, "{cores} cores");
            assert_eq!(ask_on(cores, 1, &all, square), right, "{cores} cores, few questions");
            let mut changed = all.clone();
            change_on(cores, &mut changed, |n| *n *= *n);
            assert_eq!(changed, right, "{cores} cores");
        }
        assert!(ask_on(8, LEAST, &[], square).is_empty());
        assert_eq!(ask_all(&all, square), right);
        assert_eq!(ask_few(&all[..3], square), right[..3]);
    }

    #[test]
    fn a_problem_on_another_core_is_not_lost_and_the_next_work_goes_well() {
        let all: Vec<u64> = (0..1003).collect();
        for bad in [0, 1, 500, 700, 1002] {
            let asked = catch_unwind(AssertUnwindSafe(|| {
                ask_on(4, LEAST, &all, |n| assert!(*n != bad, "number {n}"));
            }));
            let text = *asked.unwrap_err().downcast::<String>().unwrap();
            assert_eq!(text, format!("number {bad}"));
            assert_eq!(ask_on(4, LEAST, &all, |n| n + 1).len(), all.len());
        }
    }

    #[test]
    fn work_inside_of_work_and_from_many_places_at_once_ends() {
        let all: Vec<u64> = (0..200).collect();
        let sum = |all: &[u64]| ask_on(8, LEAST, all, |n| n * 2).iter().sum::<u64>();
        std::thread::scope(|scope| {
            for _ in 0..6 {
                scope.spawn(|| {
                    for _ in 0..200 {
                        let sums = ask_on(8, LEAST, &all[..40], |_| sum(&all));
                        assert_eq!(sums, [39_800; 40]);
                    }
                });
            }
        });
    }
}
