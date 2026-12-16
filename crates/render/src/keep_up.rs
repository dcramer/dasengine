//! How large pictures are worked out, so that slower graphics cards keep up.

/// The parts of the full width and height to choose from. Each has about three quarters of the points of the one before.
const STEPS: [f32; 6] = [1.0, 0.87, 0.75, 0.65, 0.56, 0.48];
/// A picture that takes more than this part of its time is too slow, because some always take longer than others.
const FULL: f64 = 0.88;
/// After a change it should take this part at most, or the next heavy moment is too much again.
const GOOD: f64 = 0.72;
/// Seconds of quiet before it tries a larger picture.
const PATIENCE: u32 = 6;
/// If a larger picture was too much within this many seconds, it waits longer the next time.
const TRIAL: u32 = 20;
const MOST_PATIENCE: u32 = 600;

/// Watches how long pictures take. Every change can be seen for a moment, so it makes few of them.
#[derive(Clone, Debug)]
pub struct KeepUp {
    step: usize,
    /// Seconds in a row in which there was time for a larger picture.
    quiet: u32,
    patience: u32,
    /// Seconds since it last tried a larger one.
    tried: u32,
    /// The last second was too slow. One alone does not count, as while something loads.
    slow: bool,
}

impl Default for KeepUp {
    fn default() -> Self {
        Self { step: 0, quiet: 0, patience: PATIENCE, tried: u32::MAX, slow: false }
    }
}

impl KeepUp {
    /// The part of the full width and height, for [`Renderer::set_scale`](crate::Renderer::set_scale).
    pub fn scale(&self) -> f32 {
        STEPS[self.step]
    }

    /// Call it once a second. `card` is how long the graphics card needed for a typical picture of the last second, and
    /// `room` is the time that there is for one. Both in milliseconds.
    pub fn second(&mut self, card: f64, room: f64) -> f32 {
        self.tried = self.tried.saturating_add(1);
        let area = |step: usize| f64::from(STEPS[step] * STEPS[step]);
        // As if everything depended on the size. Some of it does not, so the truth is a little worse when it shrinks.
        let then = |step: usize| card * area(step) / area(self.step);
        let slow = card > room * FULL;
        let twice = std::mem::replace(&mut self.slow, slow) && slow;
        if slow || self.step == 0 || then(self.step - 1) >= room * GOOD {
            self.quiet = 0;
        } else {
            self.quiet += 1;
        }
        if twice {
            if self.tried < TRIAL {
                #[cfg(not(fault = "it_never_learns_what_is_too_much"))]
                {
                    self.patience = (self.patience * 4).min(MOST_PATIENCE);
                }
                self.tried = TRIAL;
            }
            let smaller = self.step + 1..STEPS.len();
            self.step = smaller.clone().find(|step| then(*step) < room * GOOD).unwrap_or(STEPS.len() - 1);
            self.slow = false;
        } else if self.quiet >= self.patience {
            (self.step, self.quiet, self.tried) = (self.step - 1, 0, 0);
        }
        self.scale()
    }

    /// The same for a graphics card that cannot tell how long it takes. `gap` is the time from one picture to the next, and
    /// `work` what this program itself needed for one.
    pub fn second_without_clock(&mut self, gap: f64, work: f64, room: f64) -> f32 {
        // Pictures that come late although we were quick wait for the card. If they are in time, nobody knows how much
        // time is left, so it has to try.
        let late = gap > room * 1.2 && work < room * 0.7;
        // A picture that is only just late waits for the next turn of the screen, as if it took twice as long. So it goes
        // down by one size, and only what is far too slow goes down by more at once.
        let card = match gap / room {
            _ if !late => room * 0.5,
            times if times > 2.5 => gap * 0.6,
            _ => room * (FULL + 0.01),
        };
        self.second(card, room)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use das_math::Random;

    /// A card that needs `fixed` for every picture and `full` more for one of the full size. Returns the parts that
    /// were chosen, second by second.
    fn play(
        keep: &mut KeepUp,
        seconds: u32,
        clock: bool,
        mut cost: impl FnMut(u32) -> (f64, f64),
    ) -> Vec<f32> {
        let mut random = Random::new(8);
        let mut all = Vec::new();
        for second in 0..seconds {
            let (fixed, full) = cost(second);
            let scale = f64::from(keep.scale());
            let card = (fixed + full * scale * scale) * f64::from(random.between(0.95, 1.05));
            // The screen shows every picture, every second one, and so on.
            let gap = (card / 16.7).ceil().max(1.0) * 16.7;
            all.push(if clock { keep.second(card, 16.7) } else { keep.second_without_clock(gap, 3.0, 16.7) });
        }
        all
    }

    fn changes(all: &[f32]) -> usize {
        all.windows(2).filter(|pair| pair[0] != pair[1]).count()
    }

    #[test]
    fn a_slow_card_gets_smaller_pictures_and_keeps_up() {
        // From a fast card to one that is four times too slow.
        for full in [4.0, 9.0, 16.0, 25.0, 40.0, 60.0] {
            for clock in [true, false] {
                let mut keep = KeepUp::default();
                let all = play(&mut keep, 600, clock, |_| (1.5, full));
                let scale = f64::from(all[599]);
                let card = 1.5 + full * scale * scale;
                assert!(card < 16.7, "{full} ms: {card} ms at {scale}");
                // And no smaller than it has to be.
                let larger = STEPS.iter().rev().map(|step| f64::from(*step)).find(|step| *step > scale);
                let could = larger.map_or(f64::MAX, |scale| 1.5 + full * scale * scale);
                assert!(could > 16.7 * 0.6, "{full} ms: {scale} is smaller than it has to be");
                // Every change can be seen.
                assert!(changes(&all) <= 10, "{full} ms: {} changes in ten minutes", changes(&all));
                assert!(
                    all[..4].iter().any(|chosen| *chosen < 1.0) == (1.5 + full > 16.7),
                    "{full} ms: too late"
                );
            }
        }
    }

    #[test]
    fn a_heavy_moment_passes_and_the_full_picture_comes_back() {
        let mut keep = KeepUp::default();
        let heavy = |second: u32| if (60..80).contains(&second) { (2.0, 24.0) } else { (2.0, 7.0) };
        let all = play(&mut keep, 200, true, heavy);
        assert!(all[..60].iter().all(|scale| *scale == 1.0));
        assert!(all[62..80].iter().all(|scale| *scale < 0.8), "{:?}", &all[60..80]);
        assert_eq!(all[140], 1.0, "{:?}", &all[80..140]);
    }

    #[test]
    fn one_slow_second_is_not_enough() {
        let mut keep = KeepUp::default();
        let loading = |second: u32| if second.is_multiple_of(3) { (2.0, 40.0) } else { (2.0, 7.0) };
        assert!(play(&mut keep, 60, true, loading).iter().all(|scale| *scale == 1.0));
    }

    #[test]
    fn strange_times_choose_something_sound() {
        let mut keep = KeepUp::default();
        for card in [0.0, -1.0, f64::NAN, f64::INFINITY, 1e300] {
            for room in [0.0, 16.7, f64::NAN] {
                assert!(STEPS.contains(&keep.second(card, room)));
            }
        }
    }
}
