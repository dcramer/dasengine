//! Who has the mouse: the game, which turns the head with it, or the player, who points at things.

/// All that decides it. Every change returns whether the window has to do something: `Some(true)` takes the mouse, and
/// `Some(false)` gives it back.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Grip {
    taken: bool,
    /// A menu or a map is there, and the mouse belongs to it.
    free: bool,
    /// Playing with a gamepad, which needs no mouse.
    by_hand: bool,
}

impl Grip {
    pub fn is_taken(&self) -> bool {
        self.taken
    }

    pub fn is_free(&self) -> bool {
        self.free
    }

    /// Whether what the player does is meant for the game and not for a menu.
    pub fn plays(&self) -> bool {
        self.taken || self.by_hand
    }

    fn take(&mut self, taken: bool) -> Option<bool> {
        (std::mem::replace(&mut self.taken, taken) != taken).then_some(taken)
    }

    /// The game wants the mouse free, or no longer. After a menu it turns the head again.
    pub fn free(&mut self, free: bool) -> Option<bool> {
        let was = std::mem::replace(&mut self.free, free);
        match (was, free) {
            #[cfg(not(fault = "a_menu_never_gets_the_mouse"))]
            (false, true) => self.take(false),
            (true, false) if !self.by_hand => self.take(true),
            _ => None,
        }
    }

    /// A click into the picture, or on a button that says `play`. The click does nothing else then.
    pub fn play(&mut self) -> Option<bool> {
        if self.free { None } else { self.take(true) }
    }

    /// Begins or ends playing without the mouse.
    pub fn play_by_hand(&mut self, on: bool) -> Option<bool> {
        self.by_hand = on;
        if on { None } else { self.take(false) }
    }

    /// Escape. Returns none if it is a key for the game.
    pub fn escape(&mut self) -> Option<bool> {
        if !self.taken {
            return None;
        }
        self.leave()
    }

    /// Another window is in front of this one, or the system took the mouse.
    pub fn leave(&mut self) -> Option<bool> {
        self.by_hand = false;
        self.take(false)
    }
}

/// Turns what a wheel or a trackpad says into notches. More than 0 is away from the hand.
#[derive(Clone, Copy, Debug, Default)]
pub struct Wheel {
    gathered: f32,
    at: f64,
}

/// Points of a trackpad that are one notch, and seconds after which it begins anew.
const NOTCH: f32 = 60.0;
const FORGETS: f64 = 0.25;

impl Wheel {
    /// A wheel turned by so many of its steps, or by parts of them.
    pub fn lines(&mut self, lines: f32, now: f64) -> f32 {
        self.points(lines * NOTCH, now)
    }

    /// A trackpad moved by so many points.
    pub fn points(&mut self, points: f32, now: f64) -> f32 {
        let before = if now - self.at > FORGETS { 0.0 } else { self.gathered };
        let whole = before + points;
        let notches = (whole / NOTCH).trunc().clamp(-1.0, 1.0);
        (self.gathered, self.at) = (if notches == 0.0 { whole } else { 0.0 }, now);
        notches
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_mouse_belongs_to_whoever_needs_it() {
        let mut grip = Grip::default();
        assert_eq!((grip.plays(), grip.play()), (false, Some(true)));
        assert_eq!((grip.plays(), grip.play()), (true, None), "the next click is for the game");
        assert_eq!(grip.free(true), Some(false), "a menu opens");
        assert_eq!((grip.free(true), grip.play()), (None, None), "a click in it is for the menu");
        assert_eq!(grip.escape(), None, "and so is Escape");
        assert_eq!(grip.free(false), Some(true), "it closes, and the head turns again");
        assert_eq!(grip.escape(), Some(false));
        assert!(!grip.plays() && grip.escape().is_none());
        // With a pad nobody needs the mouse, also not after a menu.
        assert_eq!((grip.play_by_hand(true), grip.plays()), (None, true));
        assert_eq!((grip.free(true), grip.free(false), grip.is_taken()), (None, None, false));
        assert!(grip.plays());
        grip.play();
        assert_eq!((grip.leave(), grip.plays()), (Some(false), false), "another window came");
    }

    #[test]
    fn many_small_moves_make_a_notch() {
        let mut wheel = Wheel::default();
        let sum: f32 = (0..30).map(|i| wheel.points(10.0, f64::from(i) * 0.016)).sum();
        assert_eq!(sum, 5.0);
        assert_eq!(wheel.points(-100.0, 0.5), -1.0);
        assert_eq!(wheel.lines(1.0, 0.6) + wheel.lines(0.5, 0.7) + wheel.lines(0.5, 0.8), 2.0);
        assert_eq!(wheel.points(50.0, 1.0) + wheel.points(50.0, 2.0), 0.0, "too long ago");
    }
}
