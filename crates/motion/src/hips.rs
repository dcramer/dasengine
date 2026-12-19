use crate::{Gait, Spring};
use das_math::{Quat, Vec3, atan2, sin};
use std::f32::consts::{FRAC_PI_2, PI};

/// Hips turn away from where the eyes look by no more than this, in radians. The back cannot do more.
const MOST: f32 = 1.15;
/// Somebody who goes sideways keeps going forward or backward until the way is this far past the side, in radians.
const KEEPS: f32 = 0.3;
/// Metres a second. Slower than this nobody turns their hips for it.
const SLOW: f32 = 0.35;

/// The hips of somebody on two legs who looks one way and goes another.
///
/// Nobody walks sideways with their toes ahead, because their legs would be in each other's way. The hips turn to where
/// the body goes, or away from it to go backward, and the back turns the shoulders to where the eyes look. Give
/// [`turn`](Self::turn) to the hips and to the feet, and its inverse to the spine and the chest, half to each.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Hips {
    angle: Spring,
    backward: bool,
    /// How far the way is still to the side of the hips, from 0 to 1.
    aside: f32,
}

impl Hips {
    /// One picture further. `velocity` is along the body's own axes: right, up and back.
    pub fn follow(&mut self, velocity: Vec3, seconds: f32) {
        let along = velocity.along_plane(Vec3::Y);
        let mut goal = 0.0;
        if along.length() > SLOW && along.length().is_finite() {
            // To the left is more than 0.
            let way = atan2(-along.x, -along.z);
            let over = way.abs() - FRAC_PI_2;
            if over.abs() > KEEPS {
                self.backward = over > 0.0;
            }
            let way = if self.backward { way - PI * way.signum() } else { way };
            goal = way.clamp(-MOST, MOST);
            self.aside = sin(way - goal).abs();
        } else {
            (self.backward, self.aside) = (false, 0.0);
        }
        #[cfg(fault = "hips_stay_with_the_eyes")]
        let goal = goal * 0.0;
        self.angle.follow(goal, 2.2, 1.0, seconds);
    }

    /// From the body's own axes to those of the hips.
    pub fn turn(&self) -> Quat {
        Quat::around(Vec3::Y, self.angle.value)
    }

    /// The share of [`turn`](Self::turn) that a part of the back takes back. All parts together should make 1.
    pub fn back(&self, share: f32) -> Quat {
        Quat::around(Vec3::Y, -self.angle.value * share)
    }

    /// 1 when it goes forward, and -1 when it goes backward. For a body that leans the way it goes. People do not: see
    /// [`leans`](Self::leans).
    pub fn ahead(&self) -> f32 {
        if self.backward { -1.0 } else { 1.0 }
    }

    /// How far a person leans forward, in radians. `ahead` is for who goes ahead. Who goes backward leans forward too, a
    /// little, so as not to fall.
    pub fn leans(&self, ahead: f32) -> f32 {
        #[cfg(fault = "leans_back_to_go_back")]
        return ahead * self.ahead();
        #[cfg(not(fault = "leans_back_to_go_back"))]
        if self.backward { ahead.min(0.16) } else { ahead }
    }

    /// The share of the usual roll that feet have. Who goes sideways hardly lifts their heels.
    pub fn rolls(&self) -> f32 {
        let turned = ((self.angle.value.abs() - PI * 0.25) / (MOST - PI * 0.25)).clamp(0.0, 1.0);
        1.0 - 0.6 * turned
    }

    /// The same way to walk, with the shorter steps that people take sideways and backward.
    pub fn gait(&self, gait: &Gait) -> Gait {
        let share = (1.0 - 0.9 * self.aside) * if self.backward { 0.75 } else { 1.0 };
        let lift = gait.lift.map(|lift| lift * (1.0 - 0.4 * self.aside));
        Gait { stride: gait.stride.map(|stride| stride * share), lift, ..*gait }
    }
}
