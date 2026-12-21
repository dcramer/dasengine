//! How much may be done after a picture without making the next one late.
//!
//! New ground, finer models and pictures for surfaces arrive while people play. Each takes time on the render thread and
//! room on the way to the graphics card, one ten times as much as the other. So they get what this picture left over.

use std::collections::VecDeque;

/// Milliseconds after one picture, whatever it left over: at least, so that things go on on a slow computer too, and at
/// most, because the graphics card also needs time for what it is given.
const LEAST: f64 = 0.4;
const MOST: f64 = 4.0;
/// The part of the time between two pictures that is planned at all. The rest is for surprises.
const PLANNED: f64 = 0.7;
/// Bytes after one picture.
const BYTES: usize = 6 << 20;
/// The same while people look at a loading screen, where nothing can be late.
const LOADING: (f64, usize) = (40.0, 96 << 20);

/// What may still be done after this picture.
#[derive(Clone, Copy, Debug)]
pub struct Allowance {
    until: f64,
    bytes: usize,
    none_yet: bool,
}

impl Allowance {
    /// `start` is when this picture began and `now` when it was handed over, in milliseconds. `period` is the time from one
    /// picture to the next.
    pub fn after_picture(start: f64, now: f64, period: f64, loading: bool) -> Self {
        let (most, bytes) = if loading { LOADING } else { (MOST, BYTES) };
        let left = start + period * PLANNED - now;
        let left =
            if loading || cfg!(fault = "work_makes_pictures_late") { most } else { left.clamp(LEAST, most) };
        Self { until: now + left, bytes, none_yet: true }
    }

    /// Another kind of work begins. One of it may be done in any case, so that none keeps the others from it.
    pub fn next_kind(&mut self) {
        self.none_yet = true;
    }

    /// Whether something with so many bytes may still be done. The first may in any case, or something large would wait
    /// forever.
    pub fn allows(&mut self, now: f64, bytes: usize) -> bool {
        let good = self.none_yet || now < self.until && bytes <= self.bytes;
        if good {
            self.none_yet = false;
            self.bytes = self.bytes.saturating_sub(bytes);
        }
        good
    }
}

/// When people get to see the game. The first pictures lack models, finer shaders and light that has settled, so the
/// loading screen stays until all of that is there, but never for much longer than people like to wait.
#[derive(Clone, Copy, Debug, Default)]
pub struct Curtain {
    first: Option<f64>,
    calm: u32,
    open: bool,
}

/// Pictures with everything in them, in which light and eyes settle, and the most seconds after the first picture.
const SETTLES: u32 = 45;
const PATIENCE: f64 = 12.0;

impl Curtain {
    /// After each picture, with the time in seconds. `whole` says whether nothing is missing in it. Returns true once: now.
    pub fn after_picture(&mut self, now: f64, whole: bool) -> bool {
        let first = *self.first.get_or_insert(now);
        self.calm = if whole { self.calm + 1 } else { 0 };
        let ready = self.calm >= SETTLES || cfg!(fault = "the_curtain_opens_too_early");
        let opens = !self.open && (ready || now - first > PATIENCE);
        self.open |= opens;
        opens
    }

    pub fn is_open(&self) -> bool {
        self.open
    }
}

/// How long one picture takes, from when they began. A few late ones do not change it much.
#[derive(Clone, Copy, Debug)]
pub struct Pace {
    last: f64,
    period: f64,
}

impl Default for Pace {
    fn default() -> Self {
        Self { last: f64::MIN, period: 1000.0 / 60.0 }
    }
}

impl Pace {
    /// Call it when a picture begins, with the time in milliseconds. Returns the usual time between two.
    pub fn picture(&mut self, start: f64) -> f64 {
        let gap = start - self.last;
        self.last = start;
        // More is a break, as when the page was hidden.
        if (1.0..100.0).contains(&gap) {
            // Two in one go means that one was late, not that they are rarer.
            self.period += (gap.min(self.period * 1.5) - self.period) * 0.04;
        }
        self.period
    }
}

/// What is waited for: least number first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Urgent {
    /// A menu that clicks.
    Now,
    /// What should be in view and is not there yet, such as new ground.
    Missing,
    /// What is there and gets better: finer models, what mirrors show of them.
    Better,
    /// Sounds that nobody has asked for yet.
    Someday,
}

/// Work that waits. The most urgent goes first, and in between always some of the rest.
#[derive(Debug)]
pub struct Line<T> {
    waiting: [VecDeque<T>; 4],
    turn: u32,
}

impl<T> Default for Line<T> {
    fn default() -> Self {
        Self { waiting: Default::default(), turn: 0 }
    }
}

impl<T> Line<T> {
    pub fn push(&mut self, urgent: Urgent, work: T) {
        self.waiting[urgent as usize].push_back(work);
    }

    pub fn pop(&mut self) -> Option<T> {
        self.turn = self.turn.wrapping_add(1);
        let full = |line: &&mut VecDeque<T>| !line.is_empty();
        let patient = self.turn.is_multiple_of(4) && !cfg!(fault = "some_wait_forever");
        let line = if patient {
            self.waiting.iter_mut().rev().find(full)
        } else {
            self.waiting.iter_mut().find(full)
        };
        line?.pop_front()
    }

    /// Whether anything waits that a picture would show.
    pub fn has_urgent(&self) -> bool {
        let someday = Urgent::Someday as usize;
        self.waiting.iter().enumerate().any(|(urgent, line)| urgent != someday && !line.is_empty())
    }

    pub fn is_empty(&self) -> bool {
        self.waiting.iter().all(VecDeque::is_empty)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Plays pictures of `busy` milliseconds with work that takes `each`. Returns the time of the longest, and how much
    /// was done in a hundred.
    fn play(busy: f64, each: f64, bytes: usize, loading: bool) -> (f64, u32) {
        let period = 1000.0 / 60.0;
        let (mut worst, mut done): (f64, u32) = (0.0, 0);
        for picture in 0..100 {
            let start = f64::from(picture) * period;
            let mut now = start + busy;
            let mut allowance = Allowance::after_picture(start, now, period, loading);
            while allowance.allows(now, bytes) {
                (now, done) = (now + each, done + 1);
            }
            worst = worst.max(now - start);
        }
        (worst, done)
    }

    #[test]
    fn work_fits_into_what_a_picture_leaves_over() {
        // Small things: many at once, and none makes a picture late.
        let (worst, done) = play(6.0, 0.1, 10_000, false);
        assert!(worst < 12.0 && done > 2000, "{worst} ms, {done}");
        // Nearly no time is left. It goes on, but slowly.
        let (worst, done) = play(14.0, 0.1, 10_000, false);
        assert!(worst < 14.7 && (100..700).contains(&done), "{worst} ms, {done}");
        // Large ones take turns.
        let (worst, done) = play(6.0, 5.0, 10_000, false);
        assert!(worst < 16.0 && done == 100, "{worst} ms, {done}");
        // Too much for the way to the graphics card, though quick here.
        let (_, done) = play(2.0, 0.01, 4 << 20, false);
        assert_eq!(done, 100);
        // One of each kind, even if the first took all the time.
        let mut allowance = Allowance::after_picture(0.0, 6.0, 16.7, false);
        assert!(allowance.allows(6.0, 100) && !allowance.allows(12.0, 100));
        allowance.next_kind();
        assert!(allowance.allows(12.0, 100) && !allowance.allows(12.1, 100));
        // Nothing can be late behind a loading screen.
        assert!(play(6.0, 1.0, 1 << 20, true).1 > 3000);
    }

    #[test]
    fn the_pace_is_that_of_the_screen() {
        for (hertz, late) in [(60.0, 0), (144.0, 0), (60.0, 9), (30.0, 0)] {
            let (mut pace, mut now, mut period) = (Pace::default(), 5000.0, 0.0);
            for picture in 1..400 {
                period = pace.picture(now);
                let twice = late > 0 && picture % late == 0;
                now += 1000.0 / hertz * if twice { 2.0 } else { 1.0 };
            }
            let real = 1000.0 / hertz;
            assert!((period / real - 1.0).abs() < 0.12, "{period} instead of {real}");
        }
        let mut pace = Pace::default();
        pace.picture(0.0);
        assert!(pace.picture(60_000.0) < 17.0, "a page that was hidden is not slow");
    }

    #[test]
    fn what_is_missing_goes_first_and_nobody_waits_forever() {
        let mut line = Line::default();
        for i in 0..100 {
            line.push(Urgent::Someday, ("sound", i));
            line.push(Urgent::Better, ("model", i));
        }
        for i in 0..20 {
            line.push(Urgent::Missing, ("ground", i));
        }
        line.push(Urgent::Now, ("click", 0));
        assert_eq!(line.pop(), Some(("click", 0)));
        let first: Vec<_> = (0..28).filter_map(|_| line.pop()).collect();
        let ground: Vec<i32> = first.iter().filter(|work| work.0 == "ground").map(|work| work.1).collect();
        assert_eq!(ground, (0..20).collect::<Vec<_>>(), "{first:?}");
        assert!(first.iter().any(|work| work.0 == "sound"), "{first:?}");
        assert_eq!(std::iter::from_fn(|| line.pop()).count(), 220 - 28);
        assert!(line.is_empty());
    }

    #[test]
    fn nobody_sees_a_picture_with_holes_and_nobody_waits_forever() {
        let opens = |whole_from: u32| {
            let mut curtain = Curtain::default();
            (0..6000)
                .find(|picture| curtain.after_picture(f64::from(*picture) / 60.0, *picture >= whole_from))
        };
        assert_eq!(opens(100), Some(100 + SETTLES - 1));
        let late = opens(u32::MAX).expect("it opens in any case");
        assert!((late as f64 / 60.0 - PATIENCE).abs() < 0.1);
        let mut curtain = Curtain::default();
        let times = (0..6000).filter(|_| curtain.after_picture(0.0, true)).count();
        assert_eq!((times, curtain.is_open()), (1, true));
    }

    #[test]
    fn a_picture_does_not_wait_for_sounds() {
        let mut line = Line::default();
        line.push(Urgent::Someday, 1);
        assert!(!line.has_urgent() && !line.is_empty());
        line.push(Urgent::Better, 2);
        assert!(line.has_urgent());
    }
}
