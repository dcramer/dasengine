use das_entity::Entity;
use das_math::{DVec3, Vec3, exp};
use das_place::Spot;
use std::cell::Cell;

/// How fast the eye catches up, for each second.
const QUICK: f32 = 12.0;
/// Metres. More than this is no step.
const MOST: f32 = 0.6;

#[derive(Clone, Copy, Debug, Default)]
struct Before {
    /// Seconds.
    now: f64,
    /// Where it stood, if it did.
    stood: Option<(DVec3, Entity)>,
    off: f32,
}

/// Takes the jolt out of stairs. Bodies rise by a whole step at once, and eyes should glide up instead. Slopes, jumps and
/// lifts stay as they are. A view keeps one of these for its own eyes, and one for each figure that it draws.
#[derive(Clone, Debug, Default)]
pub struct EasedSteps {
    before: Cell<Before>,
}

impl EasedSteps {
    /// Add what it gives to where the eye or the figure is. `spot` is where the body is drawn, `surface` is
    /// [`Walker::surface`](crate::Walker::surface), and `now` is the time of the picture in seconds. Asked again in the
    /// same picture, it says the same.
    pub fn at(&self, spot: &Spot, surface: Vec3, now: f64) -> Vec3 {
        let up = spot.turn.up();
        let mut before = self.before.get();
        if now == before.now {
            return up * before.off;
        }
        let stands = surface.dot(up) > 0.5;
        if let Some((at, place)) = before.stood.filter(|_| stands) {
            let moved = (spot.at - at).narrow();
            let rise = moved.dot(up);
            // A slope lifts us too, but evenly.
            let slope = -surface.dot(moved - up * rise) / surface.dot(up);
            let step = rise - slope;
            if place != spot.place || step.abs() > MOST {
                before.off = 0.0;
            } else if !cfg!(fault = "stairs_jolt_the_eye") {
                before.off = (before.off - step).clamp(-MOST, MOST);
            }
        }
        before.off *= exp(-QUICK * (now - before.now).clamp(0.0, 0.1) as f32);
        before.stood = stands.then_some((spot.at, spot.place));
        before.now = now;
        self.before.set(before);
        up * before.off
    }
}
