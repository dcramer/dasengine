use das_math::{Vec3, exp, sin_cos};

/// A value that follows another as if on a spring. The result does not depend on how long the pictures take.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Spring {
    pub value: f32,
    pub speed: f32,
}

/// What a spring does in `seconds`: how much of its distance and speed are left, and how they mix.
fn step(swings: f32, damping: f32, seconds: f32) -> [f32; 4] {
    let w = swings.max(0.01) * std::f32::consts::TAU;
    let damping = damping.clamp(0.0, 1.0);
    let fade = exp(-damping * w * seconds);
    if damping > 0.999 {
        return [
            fade * (1.0 + w * seconds),
            fade * seconds,
            -fade * w * w * seconds,
            fade * (1.0 - w * seconds),
        ];
    }
    let own = w * (1.0 - damping * damping).sqrt();
    let (s, c) = sin_cos(own * seconds);
    let lean = damping * w / own * s;
    [fade * (c + lean), fade * s / own, -fade * w * w / own * s, fade * (c - lean)]
}

impl Spring {
    pub fn at(value: f32) -> Self {
        Self { value, speed: 0.0 }
    }

    /// `swings` a second is how quick it is. With `damping` 1 it stops at the goal, with less it overshoots.
    pub fn follow(&mut self, goal: f32, swings: f32, damping: f32, seconds: f32) -> f32 {
        let [a, b, c, d] = step(swings, damping, seconds.clamp(0.0, 0.25));
        let off = self.value - goal;
        (self.value, self.speed) = (goal + off * a + self.speed * b, off * c + self.speed * d);
        self.value
    }
}

/// The same for a point or a direction.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Spring3 {
    pub value: Vec3,
    pub speed: Vec3,
}

impl Spring3 {
    pub fn at(value: Vec3) -> Self {
        Self { value, speed: Vec3::ZERO }
    }

    /// See [`Spring::follow`].
    pub fn follow(&mut self, goal: Vec3, swings: f32, damping: f32, seconds: f32) -> Vec3 {
        let [a, b, c, d] = step(swings, damping, seconds.clamp(0.0, 0.25));
        let off = self.value - goal;
        (self.value, self.speed) = (goal + off * a + self.speed * b, off * c + self.speed * d);
        self.value
    }
}
