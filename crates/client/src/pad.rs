//! What the sticks and buttons of a gamepad mean. The browser's "standard" order of them.

use das_math::powf;

/// In the browser's order. The button in the middle belongs to the system, and the one that pauses is `PadMenu`.
pub const BUTTONS: [&str; 16] = [
    "PadA",
    "PadB",
    "PadX",
    "PadY",
    "LeftBumper",
    "RightBumper",
    "LeftTrigger",
    "RightTrigger",
    "PadView",
    "PadMenu",
    "LeftStick",
    "RightStick",
    "PadUp",
    "PadDown",
    "PadLeft",
    "PadRight",
];
pub const STICK: [&str; 4] = ["StickLeft", "StickRight", "StickUp", "StickDown"];

/// Sticks never come to rest at exactly the middle.
const LOOSE: f32 = 0.14;
/// Points of mouse movement in a second with the stick fully over: about half a turn.
const TURN: f32 = 2570.0;

/// How far a stick is over, from 0 to 1, without the loose part in the middle and with the same reach on all sides.
fn over(x: f32, y: f32) -> (f32, f32) {
    let far = (x * x + y * y).sqrt();
    if !far.is_finite() || far <= LOOSE {
        return (0.0, 0.0);
    }
    let much = ((far - LOOSE) / (0.96 - LOOSE)).min(1.0) / far;
    (x * much, y * much)
}

/// How far each side of the left stick is pushed, in the order of [`STICK`].
pub fn stick(x: f32, y: f32) -> [f32; 4] {
    #[cfg(not(fault = "sticks_creep"))]
    let (x, y) = over(x, y);
    [(-x).max(0.0), x.max(0.0), (-y).max(0.0), y.max(0.0)]
}

/// The right stick as mouse movement. Slow near the middle, to aim.
pub fn turn(x: f32, y: f32, seconds: f32) -> (f32, f32) {
    let (x, y) = over(x, y);
    let far = (x * x + y * y).sqrt();
    let speed = powf(far, 1.2) * TURN * seconds.clamp(0.0, 0.1);
    (x * speed, y * speed * 0.88)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_loose_stick_does_nothing_and_a_full_one_everything() {
        assert_eq!(stick(0.09, -0.08), [0.0; 4], "it is only loose");
        assert_eq!(turn(0.1, 0.05, 0.016), (0.0, 0.0));
        let [left, right, up, down] = stick(0.0, -1.0);
        assert_eq!([left, right, down], [0.0; 3]);
        assert!(up > 0.999);
        // As fast across a corner as straight ahead.
        let [_, right, up, _] = stick(0.7072, -0.7072);
        assert!(((right * right + up * up).sqrt() - 1.0).abs() < 0.01);
        assert_eq!(stick(f32::NAN, 1.0), [0.0; 4], "a broken pad says nothing");
        // Twice the time turns twice as far, and half way over is much slower than half as fast.
        let (full, half) = (turn(1.0, 0.0, 0.02).0, turn(0.5, 0.0, 0.02).0);
        assert!((full - 2.0 * turn(1.0, 0.0, 0.01).0).abs() < 1e-3 && half < full * 0.4);
        assert!(STICK.iter().chain(&BUTTONS).all(|key| crate::keys::of_a_pad(key)));
    }
}
