//! Soft random hills: the raw material of all ground.
//!
//! Points come in groups, because a processor works on several numbers at once if they lie next to each other.

use das_math::{DVec3, Vec3};

/// Points that are worked out together.
pub(crate) const LANES: usize = 16;
type Lane = [f32; LANES];

/// A value for each point, and how steeply each rises along `x`, `y` and `z`.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Values {
    pub value: Lane,
    pub rise: [Lane; 3],
}

/// Points near `origin`.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Points {
    pub origin: DVec3,
    pub off: [Lane; 3],
}

impl Points {
    pub fn new(origin: DVec3, points: &[Vec3]) -> Self {
        let last = points.last().copied().unwrap_or(Vec3::ZERO);
        let mut off = [[0.0; LANES]; 3];
        for lane in 0..LANES {
            let point = points.get(lane).copied().unwrap_or(last);
            (off[0][lane], off[1][lane], off[2][lane]) = (point.x, point.y, point.z);
        }
        Self { origin, off }
    }
}

/// Numbers without a pattern, one for each corner of the grid.
const SPREAD: [u32; 3] = [0x9E37_79B1, 0x85EB_CA77, 0xC2B2_AE3D];

/// Noise with hills one unit wide, from about -1 to 1. `per_metre` is how many units fit in a metre. Working out the
/// slopes takes as long again, so they are only there when asked for.
pub(crate) fn noise<const SLOPES: bool>(points: &Points, per_metre: f64, seed: u32) -> Values {
    // The origin can be a planet away, so only the way from it is worked out in 32 bits.
    let origin = [points.origin.x * per_metre, points.origin.y * per_metre, points.origin.z * per_metre];
    let mut cell = [[0_u32; LANES]; 3];
    let mut near = [[0.0_f32; LANES]; 3];
    for axis in 0..3 {
        let whole = origin[axis].floor();
        let part = (origin[axis] - whole) as f32;
        let first = whole as i64 as u32;
        for lane in 0..LANES {
            let at = part + points.off[axis][lane] * per_metre as f32;
            // Rounds down, also below zero.
            let down = at as i32 - i32::from(at < 0.0);
            near[axis][lane] = at - down as f32;
            cell[axis][lane] = first.wrapping_add(down as u32).wrapping_mul(SPREAD[axis]);
        }
    }
    // How much the far side counts.
    let mut blend = [[0.0_f32; LANES]; 3];
    for axis in 0..3 {
        for lane in 0..LANES {
            let t = near[axis][lane];
            blend[axis][lane] = t * t * t * (t * (t * 6.0 - 15.0) + 10.0);
        }
    }
    // Every corner has a slope of its own. How high would each of them be here?
    let mut height = [[0.0_f32; LANES]; 8];
    let mut slope = [[[0.0_f32; LANES]; 8]; 3];
    for corner in 0..8_usize {
        let far = [corner & 1, corner >> 1 & 1, corner >> 2];
        let step = [0, 1, 2].map(|axis: usize| if far[axis] == 1 { SPREAD[axis] } else { 0 });
        let back = far.map(|far| far as f32);
        let mut hash = [0_u32; LANES];
        for lane in 0..LANES {
            hash[lane] = seed
                ^ cell[0][lane].wrapping_add(step[0])
                ^ cell[1][lane].wrapping_add(step[1])
                ^ cell[2][lane].wrapping_add(step[2]);
        }
        for hash in &mut hash {
            *hash = (*hash ^ *hash >> 15).wrapping_mul(0x2C1B_3C6D);
        }
        for hash in &mut hash {
            *hash ^= *hash >> 14;
        }
        for axis in 0..3 {
            let shift = [1, 11, 21][axis];
            for lane in 0..LANES {
                let tilt = ((hash[lane] >> shift & 1023) as i32) as f32 * (3.2 / 1023.0) - 1.6;
                height[corner][lane] += tilt * (near[axis][lane] - back[axis]);
                slope[axis][corner][lane] = tilt;
            }
        }
    }
    let mut out = Values { value: [0.0; LANES], rise: [[0.0; LANES]; 3] };
    let mixed = |from: &Lane, to: &Lane, by: &Lane| {
        let mut out = [0.0; LANES];
        for lane in 0..LANES {
            out[lane] = from[lane] + (to[lane] - from[lane]) * by[lane];
        }
        out
    };
    // Along `x` first, then `y`, then `z`.
    let all = |corners: &[Lane; 8]| {
        let along_x = [0, 2, 4, 6].map(|i| mixed(&corners[i], &corners[i + 1], &blend[0]));
        let along_y = [0, 2].map(|i| mixed(&along_x[i], &along_x[i + 1], &blend[1]));
        (along_x, along_y)
    };
    let (along_x, along_y) = all(&height);
    out.value = mixed(&along_y[0], &along_y[1], &blend[2]);
    if SLOPES {
        for axis in 0..3 {
            let (_, two) = all(&slope[axis]);
            out.rise[axis] = mixed(&two[0], &two[1], &blend[2]);
        }
        // The blend changes along the way as well.
        for lane in 0..LANES {
            let turn =
                near.map(|near| 30.0 * near[lane] * near[lane] * (near[lane] * (near[lane] - 2.0) + 1.0));
            let step = |i: usize| height[i + 1][lane] - height[i][lane];
            let low = step(0) + (step(2) - step(0)) * blend[1][lane];
            let high = step(4) + (step(6) - step(4)) * blend[1][lane];
            out.rise[0][lane] += turn[0] * (low + (high - low) * blend[2][lane]);
            let (low, high) = (along_x[1][lane] - along_x[0][lane], along_x[3][lane] - along_x[2][lane]);
            out.rise[1][lane] += turn[1] * (low + (high - low) * blend[2][lane]);
            out.rise[2][lane] += turn[2] * (along_y[1][lane] - along_y[0][lane]);
        }
    }
    out
}

/// A number for a corner of a grid, for what is strewn about.
pub(crate) fn dice(cell: [i64; 3], seed: u32) -> [f32; 4] {
    let mut hash = seed;
    for axis in 0..3 {
        hash ^= (cell[axis] as u32).wrapping_mul(SPREAD[axis]);
    }
    [0, 1, 2, 3].map(|_| {
        hash = hash.wrapping_add(0x9E37_79B9);
        let mut one = (hash ^ hash >> 16).wrapping_mul(0x21F0_AAAD);
        one = (one ^ one >> 15).wrapping_mul(0x735A_2D97);
        one ^= one >> 15;
        (one >> 8) as f32 / 16_777_216.0
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use das_math::Random;

    #[test]
    fn it_is_soft_and_its_slope_is_right() {
        let mut random = Random::new(3);
        let (mut low, mut high, mut steepest, mut sum) = (0.0_f32, 0.0_f32, 0.0_f32, 0.0);
        for case in 0..4000 {
            let far = if case % 2 == 0 { 0.0 } else { 6.4e6 };
            let mut part = || f64::from(random.between(-500.0, 500.0));
            let origin = DVec3::new(far + part(), part(), part());
            let step = 1.0 / 128.0;
            let ways = [Vec3::ZERO, Vec3::X * step, Vec3::Y * step, Vec3::Z * step];
            let backs = [Vec3::ZERO, Vec3::X * -step, Vec3::Y * -step, Vec3::Z * -step];
            let (up, down) = (
                noise::<true>(&Points::new(origin, &ways), 1.0, 9),
                noise::<true>(&Points::new(origin, &backs), 1.0, 9),
            );
            for axis in 0..3 {
                let slope = (up.value[axis + 1] - down.value[axis + 1]) / (2.0 * step);
                assert!(
                    (slope - up.rise[axis][0]).abs() < 0.02,
                    "case {case}: {slope} and {}",
                    up.rise[axis][0]
                );
            }
            let rise = Vec3::new(up.rise[0][0], up.rise[1][0], up.rise[2][0]);
            (low, high) = (low.min(up.value[0]), high.max(up.value[0]));
            steepest = steepest.max(rise.length());
            sum += up.value[0];
        }
        assert!(low < -0.6 && low > -1.3 && high > 0.6 && high < 1.3, "{low} to {high}");
        assert!((sum / 4000.0).abs() < 0.03, "{sum}");
        assert!(steepest < 4.0, "{steepest}");
        println!("{low} to {high}, at most {steepest} steep");
    }

    fn time<const SLOPES: bool>() -> f64 {
        let points: Vec<Vec3> = (0..LANES).map(|i| Vec3::new(i as f32 * 0.5, 0.3, 7.0)).collect();
        let mut least = f64::MAX;
        for _ in 0..50 {
            let start = std::time::Instant::now();
            for i in 0..1000 {
                let points = Points::new(DVec3::new(f64::from(i) * 4.0, 5e5, 3.0), &points);
                std::hint::black_box(noise::<SLOPES>(&points, 0.37, 5));
            }
            least = least.min(start.elapsed().as_secs_f64() * 1e6 / LANES as f64);
        }
        least
    }

    #[test]
    #[ignore = "budget"]
    fn budget_noise() {
        let (plain, sloped) = (time::<false>(), time::<true>());
        println!("noise: {plain:.1} ns a point, and {sloped:.1} with its slope");
        assert!(plain < 20.0 && sloped < 45.0, "over 20 and 45 ns: {plain:.1} and {sloped:.1}");
    }
}
