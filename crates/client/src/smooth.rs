//! Shows others a little in the past, where we know what happened, so they move smoothly.

use das_place::Spot;
use std::collections::VecDeque;

const MOST: usize = 32;

/// Where one entity has been lately.
#[derive(Clone, Debug, Default)]
pub struct Track {
    seen: VecDeque<(f64, Spot)>,
    /// Ticks between news about it lately. Far things get news less often, so each has its own delay.
    interval: f64,
    /// The moment being shown, in the server's ticks.
    shown: Option<f64>,
}

/// Showing the past may run this much faster or slower to get back on time. More would be seen.
const MOST_HASTE: f64 = 0.08;
/// Further off than this many ticks, it jumps instead.
const LOST: f64 = 40.0;

impl Track {
    /// `expected` is the usual number of ticks between updates.
    pub fn add(&mut self, tick: u32, spot: Spot, expected: f64) {
        let tick = f64::from(tick);
        let Some((last_tick, last)) = self.seen.back().copied() else {
            self.interval = expected;
            self.seen.push_back((tick, spot));
            return;
        };
        if tick <= last_tick {
            // The same tick twice: the world stands still, and someone edits it.
            if tick == last_tick && spot != last {
                self.seen.clear();
                self.seen.push_back((tick, spot));
            }
            return;
        }
        let gap = tick - last_tick;
        if gap > self.interval.max(expected) * 2.5 {
            // It stood still, and nobody told us because nothing changed. It starts to move now.
            self.seen.push_back((tick - self.interval.max(expected), last));
        } else {
            // Slow down at once, speed up gently.
            let rate = if gap > self.interval { 0.5 } else { 0.05 };
            self.interval += (gap - self.interval) * rate;
        }
        self.seen.push_back((tick, spot));
        while self.seen.len() > MOST {
            self.seen.pop_front();
        }
    }

    /// Rewrites the past when an entity crosses into another place, so that it does not appear to jump.
    pub fn move_to(&mut self, change: impl Fn(&Spot) -> Spot) {
        self.seen.iter_mut().for_each(|(_, spot)| *spot = change(spot));
    }

    pub fn place(&self) -> Option<das_entity::Entity> {
        self.seen.back().map(|(_, spot)| spot.place)
    }

    /// Moves the shown moment on. `latest` is the newest tick that has surely reached us, and `passed` how
    /// many ticks have gone by since the last picture. Never jumps when delays change, only hurries.
    pub fn advance(&mut self, latest: f64, passed: f64) {
        let wanted = latest - self.interval;
        self.shown = Some(match self.shown {
            Some(shown) if (wanted - shown).abs() < LOST => {
                let behind = wanted - (shown + passed);
                shown + passed * (1.0 + (behind * 0.1).clamp(-MOST_HASTE, MOST_HASTE))
            }
            _ => wanted,
        });
    }

    pub fn shown(&self) -> Option<f64> {
        self.shown
    }

    /// Where to draw it. The last we know, if there is no later news.
    pub fn spot(&self) -> Option<Spot> {
        let time = self.shown?;
        match self.seen.iter().position(|(tick, _)| *tick >= time) {
            None => self.seen.back().map(|(_, spot)| *spot),
            Some(0) => self.seen.front().map(|(_, spot)| *spot),
            Some(i) => Some(self.curve(i, time)),
        }
    }

    /// A curve through what we know, with no sudden changes of speed. Straight lines would jerk at every
    /// packet. Only uses the past, so that later news never changes what is being shown.
    fn curve(&self, i: usize, time: f64) -> Spot {
        let ((t0, a), (t1, b)) = (&self.seen[i - 1], &self.seen[i]);
        let step = t1 - t0;
        let arriving = |i: usize| match i.checked_sub(1).map(|before| (&self.seen[before], &self.seen[i])) {
            Some(((t0, a), (t1, b))) => (b.at - a.at) * (1.0 / (t1 - t0)),
            None => das_math::DVec3::ZERO,
        };
        let (leave, arrive) = (arriving(i - 1) * step, arriving(i) * step);
        let s = (time - t0) / step;
        #[cfg(fault = "others_move_in_straight_lines")]
        return Spot { at: a.at.blend(b.at, s), turn: a.turn, place: b.place };
        #[allow(unreachable_code)]
        let (s2, s3) = (s * s, s * s * s);
        let at = a.at * (2.0 * s3 - 3.0 * s2 + 1.0)
            + leave * (s3 - 2.0 * s2 + s)
            + b.at * (3.0 * s2 - 2.0 * s3)
            + arrive * (s3 - s2);
        Spot { at, turn: a.turn.blend(b.turn, s as f32), place: b.place }
    }
}

/// Works out the server's tick from when its packets arrive.
#[derive(Clone, Debug, Default)]
pub struct Clock {
    /// Server tick minus our own time in ticks, for the fastest packets.
    offset: Option<f64>,
    /// How much later than the fastest the others come, in ticks.
    pub lateness: f64,
}

impl Clock {
    pub fn hear(&mut self, tick: u32, now: f64) {
        let sample = f64::from(tick) - now;
        let offset = *self.offset.get_or_insert(sample);
        // Trust early packets. Let go slowly, because clocks drift and connections change.
        let offset = if sample > offset {
            offset + (sample - offset) * 0.2
        } else {
            offset - (offset - sample).min(1.0) * 0.002
        };
        self.offset = Some(offset);
        let late = (offset - sample).max(0.0);
        self.lateness += (late - self.lateness) * if late > self.lateness { 0.2 } else { 0.005 };
    }

    /// The newest tick that could have reached us by now.
    pub fn tick(&self, now: f64) -> f64 {
        now + self.offset.unwrap_or(0.0)
    }
}
