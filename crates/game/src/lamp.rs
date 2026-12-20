//! How a lamp swings, turns and flickers. It follows from the time alone, so nothing is sent for it, and the rules can ask
//! the same as the picture.

use crate::Lamp;
use das_math::{Quat, Vec3, sin};
use std::f32::consts::TAU;

/// A number from 0 to 1 that looks random.
fn chance(seed: u64, step: i64) -> f32 {
    let x = (seed ^ (step as u64).rotate_left(32)).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    let x = (x ^ (x >> 29)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    ((x ^ (x >> 32)) >> 40) as f32 / (1_u64 << 24) as f32
}

/// Where in a wave a time is, from 0 to 1. Whole waves are taken off before the number gets short, or an old world jerks.
fn part(now: f64, each_second: f64) -> f32 {
    (now * each_second).rem_euclid(1.0) as f32
}

impl Lamp {
    pub fn is_still(&self) -> bool {
        self.flicker == 0.0 && self.swing == 0.0 && self.turns == 0.0
    }

    /// How much of its strength it has at a time, from 0 to 1. `seed` keeps lamps apart, such as `entity.to_bits()`.
    pub fn glow(&self, seed: u64, now: f64) -> f32 {
        let flicker = self.flicker.clamp(0.0, 1.0);
        #[cfg(fault = "lamps_never_flicker")]
        let flicker = flicker * 0.0;
        if flicker == 0.0 {
            return 1.0;
        }
        // For a while it is fine, then it fails for a moment.
        let spell = chance(seed, (now * 1.4).floor() as i64);
        let spark = chance(!seed, (now * 17.0).floor() as i64);
        if spell < flicker * 0.7 {
            if spark < 0.25 + flicker * 0.4 { 0.06 } else { 0.95 }
        } else {
            1.0 - spark * 0.12 * flicker
        }
    }

    /// How far it is turned from how it hangs, at a time. Goes after the turn of its [`Spot`](das_place::Spot).
    pub fn sway(&self, seed: u64, now: f64) -> Quat {
        if self.swing == 0.0 && self.turns == 0.0 {
            return Quat::NONE;
        }
        let shift = chance(seed, 1);
        let wave = |each_second: f64, shift: f32| sin((part(now, each_second) + shift) * TAU);
        let most = self.swing.to_radians();
        let across = Quat::around(Vec3::X, most * wave(0.31, shift));
        let along = Quat::around(Vec3::Y, most * 0.4 * wave(0.37, shift * 3.0));
        let round = part(now, f64::from(self.turns) / 360.0) + shift * f32::from(self.turns != 0.0);
        Quat::around(Vec3::Y, round * TAU) * along * across
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_lamp_flickers_swings_and_turns_the_same_for_everybody() {
        let lamp = Lamp { flicker: 0.6, ..Lamp::default() };
        let seen: Vec<f32> = (0..2000).map(|i| lamp.glow(7, f64::from(i) / 60.0)).collect();
        let (dark, bright) =
            (seen.iter().filter(|g| **g < 0.1).count(), seen.iter().filter(|g| **g > 0.85).count());
        assert!(dark > 100 && bright > 1000 && dark + bright == 2000, "{dark} dark and {bright} bright");
        assert_eq!(lamp.glow(7, 12.3), lamp.glow(7, 12.3));
        assert!(
            (0..60).any(|i| lamp.glow(8, f64::from(i)) != lamp.glow(7, f64::from(i))),
            "all fail together"
        );
        assert_eq!(Lamp::default().glow(7, 5.0), 1.0);

        let hangs = Lamp { swing: 12.0, ..Lamp::default() };
        // Also in a world that has run for ten years.
        for start in [0.0, 3.2e8] {
            let (mut most, mut before) = (0.0_f32, None);
            for i in 0..1200 {
                let way = hangs.sway(3, start + f64::from(i) / 60.0).turn(-Vec3::Z);
                most = most.max(das_math::acos(way.dot(-Vec3::Z).min(1.0)).to_degrees());
                let step = before.map_or(0.0, |before: Vec3| before.distance(way));
                assert!(step < 0.02, "it jerks by {step}");
                before = Some(way);
            }
            assert!((10.0..14.0).contains(&most), "it swings by {most} degrees");
        }
        let turns = Lamp { turns: 90.0, ..Lamp::default() };
        let (now, then) = (turns.sway(3, 4.0).turn(-Vec3::Z), turns.sway(3, 5.0).turn(-Vec3::Z));
        assert!(now.dot(then).abs() < 1e-3, "a quarter in a second");
        assert!(Lamp::default().is_still() && !turns.is_still());
    }
}
