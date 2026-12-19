//! Holding on to walls and ceilings. The eyes stay upright, whatever the body holds on to: only the mouse turns the view.

use crate::{Legs, Walker};
use das_math::{Quat, Vec3, sin};
use das_place::Spot;

/// Where somebody goes on a surface that faces `surface`, no further than 1. `turn` and `pitch` are where they look.
///
/// Along a wall it is where they look. Straight at a wall it is up, away from it is down, and looking far down turns
/// that around. On a floor or a ceiling it is ahead.
pub fn way_on(turn: Quat, pitch: f32, surface: Vec3, right: f32, ahead: f32) -> Vec3 {
    let up = turn.up();
    let level = turn.turn(Vec3::new(right, 0.0, -ahead)).shortened_to(1.0);
    // As long as the surface is steep.
    let uphill = up.along_plane(surface);
    let way = level.along_plane(surface) + uphill * (sin(pitch) * 1.4 * ahead - level.dot(surface));
    // Where both cancel out it stands still, and does not tremble.
    way.direction_or(Vec3::ZERO) * (way.length() * 3.0).min(level.length())
}

/// The body of something that clings, for pictures: its feet on the surface that faces `surface`, and its head to
/// where it goes. `before` is what this gave last time, for moments when it goes nowhere.
pub fn clinging(spot: &Spot, walker: &Walker, legs: &Legs, surface: Vec3, before: Quat) -> Spot {
    let up = surface.direction_or(spot.turn.up());
    let half = legs.height_at(walker.crouch) / 2.0;
    let middle = spot.at + (spot.turn.up() * half).wide();
    let was = before.forward().along_plane(up).direction_or(spot.turn.forward().along_plane(up));
    let way = way_on(spot.turn, walker.pitch, up, 0.0, 1.0);
    let way = if way.length() > 0.5 { way } else { was };
    let turn = Quat::facing(way.direction_or(was), up);
    Spot { at: middle - (up * half).wide(), turn, ..*spot }
}
