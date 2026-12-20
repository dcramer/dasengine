use das_entity::Entity;
use das_math::{DVec3, Quat, Vec3, exp};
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

/// Seconds from one view to the next.
const LONG: f64 = 0.4;
/// Metres. What is further away is somewhere else, and flying there would only confuse.
const FAR: f64 = 8.0;
/// Seconds without a picture of these views, after which there is nothing to glide from.
const AWAY: f64 = 0.25;
/// Metres in one picture. A body often arrives a little after the view has changed, and then it jumps by more than this.
const LATE: f64 = 0.15;

#[derive(Clone, Copy, Debug)]
struct Seen {
    now: f64,
    view: u32,
    /// What was asked for, and what was shown.
    to: Spot,
    eye: Spot,
    changed: f64,
    /// When the eye set out, and how far it had to go.
    since: f64,
    off: DVec3,
    turn: Quat,
}

/// Lets the eye glide from one view to another, such as from someone's own eyes to a seat, or out of a body that changes.
/// A cut there makes players lose their way. The mouse works all the while.
#[derive(Clone, Debug, Default)]
pub struct EasedView {
    seen: Cell<Option<Seen>>,
}

impl EasedView {
    /// Where the eye is on its way to `eye`. `view` is any number for the kind of view: when it changes, the eye glides.
    /// `now` is the time of the picture in seconds. Asked again in the same picture, it says the same. Into another place,
    /// over more than 8 metres, or after a view that this was not asked about, it cuts.
    pub fn at(&self, view: u32, eye: Spot, now: f64) -> Spot {
        let last = self.seen.get();
        if let Some(seen) = last.filter(|seen| seen.now == now) {
            return seen.eye;
        }
        let mut seen = Seen {
            now,
            view,
            to: eye,
            eye,
            changed: f64::NEG_INFINITY,
            since: f64::NEG_INFINITY,
            off: DVec3::ZERO,
            turn: Quat::NONE,
        };
        let near = |seen: &Seen| {
            seen.eye.place == eye.place && seen.eye.at.distance(eye.at) < FAR && now - seen.now < AWAY
        };
        if let Some(last) = last.filter(near) {
            let changes = last.view != view && !cfg!(fault = "views_cut");
            seen.changed = if changes { last.now } else { last.changed };
            let late = now - seen.changed < LONG && last.to.at.distance(eye.at) > LATE;
            if !changes && (!late || cfg!(fault = "late_bodies_jolt")) {
                (seen.since, seen.off, seen.turn) = (last.since, last.off, last.turn);
            } else {
                seen.since = last.now;
                seen.off = last.eye.at - eye.at;
                seen.turn = eye.turn.inverse() * last.eye.turn;
            }
        }
        let part = ((now - seen.since) / LONG).min(1.0);
        if part < 1.0 {
            let left = 1.0 - part * part * (3.0 - 2.0 * part);
            seen.eye.at += seen.off * left;
            seen.eye.turn = (eye.turn * Quat::NONE.blend(seen.turn, left as f32)).normalized();
        }
        self.seen.set(Some(seen));
        seen.eye
    }
}
