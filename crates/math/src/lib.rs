//! Maths that gives identical results on the server and in the browser.
//!
//! The standard versions of `sin`, `powf` and friends come from the platform, and differ between
//! platforms in the last digit. That is enough to make a predicted player drift from the server.
//! Use these instead. `sqrt`, `floor`, `abs` and plain arithmetic are exact everywhere already.

mod fingerprint;
mod power;
mod random;
mod rotation;
mod vector;

pub use fingerprint::Fingerprint;
pub use power::powf;
pub use random::Random;
pub use rotation::Quat;
pub use vector::{DVec3, Vec3};

#[cfg(not(fault = "platform_sin"))]
pub fn sin(x: f32) -> f32 {
    libm::sinf(x)
}

/// Planted fault: the platform's own `sin`.
#[cfg(fault = "platform_sin")]
#[allow(clippy::disallowed_methods)]
pub fn sin(x: f32) -> f32 {
    x.sin()
}

pub fn cos(x: f32) -> f32 {
    libm::cosf(x)
}

pub fn sin_cos(x: f32) -> (f32, f32) {
    (sin(x), cos(x))
}

pub fn tan(x: f32) -> f32 {
    libm::tanf(x)
}

pub fn asin(x: f32) -> f32 {
    libm::asinf(x)
}

pub fn acos(x: f32) -> f32 {
    libm::acosf(x)
}

pub fn atan2(y: f32, x: f32) -> f32 {
    libm::atan2f(y, x)
}

pub fn exp(x: f32) -> f32 {
    libm::expf(x)
}

pub fn ln(x: f32) -> f32 {
    libm::logf(x)
}

/// One number for two, such as for the name of a part of something. With the same `a`, two different `b` never give the
/// same number.
pub fn mixed(a: u64, b: u64) -> u64 {
    let stir = |mut x: u64| {
        x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        x ^ (x >> 31)
    };
    stir(stir(a.wrapping_add(0x9E37_79B9_7F4A_7C15)).wrapping_add(b))
}

/// Runs every function over `count` repeatable inputs and returns one fingerprint of all results.
/// The server and the browser must return the same number.
pub fn self_test(count: u32) -> u64 {
    let mut print = Fingerprint::new();
    let mut state = 0x9E37_79B9_7F4A_7C15_u64;
    let mut next = |low: f32, high: f32| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        low + (high - low) * ((state >> 40) as f32 / 16_777_216.0)
    };
    for _ in 0..count {
        let angle = next(-100.0, 100.0);
        print.add_f32(sin(angle));
        print.add_f32(cos(angle));
        print.add_f32(tan(angle));
        let unit = next(-1.0, 1.0);
        print.add_f32(asin(unit));
        print.add_f32(acos(unit));
        print.add_f32(atan2(unit, next(-1.0, 1.0)));
        print.add_f32(exp(next(-20.0, 20.0)));
        let positive = next(0.0001, 1000.0);
        print.add_f32(ln(positive));
        print.add_f32(powf(positive, next(-4.0, 4.0)));
        print.add_f32(positive.sqrt());
        let from = Vec3::new(unit, next(-1.0, 1.0), next(-1.0, 1.0)).direction_or(Vec3::X);
        let to = Vec3::new(next(-1.0, 1.0), unit, next(-1.0, 1.0)).direction_or(Vec3::Y);
        let turn = Quat::between(from, to).blend(Quat::facing(to, from), 0.3).spun(from, unit);
        print.add_vec3(turn.turn(to));
        print.add_dvec3(turn.turn_wide(to.wide() * 1e9));
    }
    print.finish()
}
