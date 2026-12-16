//! The 24 ways that a box can sit in a grid.

use das_math::{Quat, Vec3};
use std::sync::LazyLock;

/// How many ways there are to turn a part.
pub const TURNS: u8 = 24;

/// A way to be turned: which of six ways its top faces, and then four ways around that.
pub fn turn(number: u8) -> Quat {
    let number = number % TURNS;
    let half = std::f32::consts::FRAC_PI_2;
    let top = match number / 4 {
        0 => Quat::NONE,
        1 => Quat::around(Vec3::X, 2.0 * half),
        2 => Quat::around(Vec3::X, half),
        3 => Quat::around(Vec3::X, -half),
        4 => Quat::around(Vec3::Z, half),
        _ => Quat::around(Vec3::Z, -half),
    };
    (top * Quat::around(Vec3::Y, f32::from(number % 4) * half)).normalized()
}

static AXES: LazyLock<[[[i32; 3]; 3]; TURNS as usize]> = LazyLock::new(|| {
    std::array::from_fn(|number| {
        let turn = turn(number as u8);
        [Vec3::X, Vec3::Y, Vec3::Z].map(|axis| turn.turn(axis).to_array().map(|part| part.round() as i32))
    })
});

/// Where each of its own axes points, in whole steps.
pub fn axes(number: u8) -> [[i32; 3]; 3] {
    AXES[usize::from(number % TURNS)]
}

/// How many cells it takes along the axes of the machine.
pub fn turned_size(size: [i32; 3], number: u8) -> [i32; 3] {
    let axes = axes(number);
    [0, 1, 2].map(|along| (0..3).map(|own| (axes[own][along] * size[own]).abs()).sum())
}
