use std::f64::consts::{LN_2, SQRT_2};

/// `x` to the power `y`, as `2^(y * log2(x))` in double precision.
///
/// Only plain arithmetic is used, so every machine gives the same answer. The libm crate's version
/// is just as repeatable, but took six times as long as the standard one when measured.
pub fn powf(x: f32, y: f32) -> f32 {
    let ordinary = x.is_normal() && x > 0.0 && y.is_finite();
    if ordinary {
        let power = f64::from(y) * log2(f64::from(x));
        // Outside this range the result is tiny, huge or infinite, and needs careful rounding.
        if power.abs() < 125.0 {
            return exp2(power) as f32;
        }
    }
    libm::powf(x, y)
}

// Both sums below are grouped in pairs, so the processor can work on several terms at once.
// They stop where the next term is too small to change a 32-bit result.

/// For ordinary positive numbers that came from an `f32`.
fn log2(x: f64) -> f64 {
    let bits = x.to_bits();
    let mut exponent = ((bits >> 52) as i64 - 1023) as f64;
    let mut m = f64::from_bits((bits & 0x000F_FFFF_FFFF_FFFF) | 0x3FF0_0000_0000_0000);
    if m > SQRT_2 {
        m *= 0.5;
        exponent += 1.0;
    }
    // ln(m) = 2 * (s + s^3/3 + s^5/5 + ...), and s is at most 0.172 here.
    let s = (m - 1.0) / (m + 1.0);
    let q = s * s;
    let q2 = q * q;
    let low = (1.0 + q * (1.0 / 3.0)) + (1.0 / 5.0 + q * (1.0 / 7.0)) * q2;
    let high = (1.0 / 9.0 + q * (1.0 / 11.0)) + q2 * (1.0 / 13.0);
    exponent + s * (low + high * (q2 * q2)) * (2.0 / LN_2)
}

/// For powers between -125 and 125.
fn exp2(power: f64) -> f64 {
    // Adding this number pushes the fraction out, which rounds to a whole number. It is exact and
    // the same everywhere, and faster than `round` on older processors.
    const SHIFT: f64 = 6_755_399_441_055_744.0;
    let shifted = power + SHIFT;
    let z = (power - (shifted - SHIFT)) * LN_2;
    // e^z = 1 + z + z^2/2 + z^3/6 + ..., and z is at most 0.35 here.
    let z2 = z * z;
    let z4 = z2 * z2;
    let low = (1.0 + z) + (1.0 / 2.0 + z * (1.0 / 6.0)) * z2;
    let high = (1.0 / 24.0 + z * (1.0 / 120.0)) + (1.0 / 720.0 + z * (1.0 / 5040.0)) * z2;
    let sum = low + (high + z4 * (1.0 / 40320.0)) * z4;
    let whole = (shifted.to_bits() as i64) - (SHIFT.to_bits() as i64);
    sum * f64::from_bits(((whole + 1023) as u64) << 52)
}
