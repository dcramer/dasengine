//! Where every wave of the sea is in this picture.

use crate::Sea;
use das_math::{Random, Vec3};

/// The same as in sea.wgsl.
pub(crate) const WAVES: usize = 24;
pub(crate) const FLOATS: usize = 4 + WAVES * 8 + 12 + HOLES * 4;
const HOLES: usize = 64;
const TURN: f64 = std::f64::consts::TAU;

/// The largest waves first, as sea.wgsl wants them. The eye may be a million metres from the middle of the world, where a
/// graphics card would no longer know in which part of a small wave it is.
pub(crate) fn pack(sea: &Sea, holes: &[(Vec3, f32)], seconds: f64) -> Vec<f32> {
    let mut out = vec![sea.color.x, sea.color.y, sea.color.z, sea.foam];
    let mut sizes = Vec::with_capacity(WAVES * 4);
    let mut random = Random::new(77);
    let waves = sea.waves.max(0.0);
    let mut long = f64::from(waves.max(0.05)) * 34.0;
    for _ in 0..WAVES {
        let way = loop {
            let way = Vec3::new(random.unit() - 0.5, random.unit() - 0.5, random.unit() - 0.5);
            if (0.1..0.5).contains(&way.length()) {
                break way.direction_or(Vec3::X);
            }
        };
        let close = TURN / long;
        // Longer waves are faster.
        let speed = (9.81 * close).sqrt();
        #[cfg(fault = "waves_follow_the_eye")]
        let sea = &Sea { at: das_math::DVec3::ZERO, ..*sea };
        let there = sea.at.x * f64::from(way.x) + sea.at.y * f64::from(way.y) + sea.at.z * f64::from(way.z);
        let there = (there * close - speed * seconds + f64::from(random.unit()) * TURN).rem_euclid(TURN);
        let way = sea.turn.turn(way) * close as f32;
        out.extend([way.x, way.y, way.z, there as f32]);
        sizes.extend([half(waves, long), close as f32, 0.0, 0.0]);
        long *= 0.8;
    }
    out.extend(sizes);
    // As if the box went from -1 to 1 along each of its axes. A row of zeros is a box that the eye is not in.
    for axis in [Vec3::X, Vec3::Y, Vec3::Z] {
        let row = sea.dry.map_or([0.0, 0.0, 0.0, 2.0], |dry| {
            let way = dry.turn.turn(axis) * (1.0 / dry.half.dot(axis).max(0.01));
            [way.x, way.y, way.z, -dry.middle.dot(way)]
        });
        out.extend(row);
    }
    #[cfg(fault = "the_sea_stands_in_dry_holes")]
    let holes = &holes[..0];
    for (at, reach) in holes.iter().take(HOLES) {
        out.extend([at.x, at.y, at.z, *reach]);
    }
    out.resize(FLOATS, 0.0);
    out
}

/// Half the height of a wave of this length, so that all of them together are about as high as they should be.
fn half(waves: f32, long: f64) -> f32 {
    let part = long / (f64::from(waves.max(0.05)) * 34.0);
    waves * 0.17 * part as f32
}

/// What a metre of water takes of red, green and blue, so that deep water has its colour.
pub(crate) fn absorbs(sea: &Sea) -> Vec3 {
    let most = sea.color.x.max(sea.color.y).max(sea.color.z).max(1e-4);
    let part = |color: f32| (1.35 - color / most) / sea.clear.max(0.05);
    Vec3::new(part(sea.color.x), part(sea.color.y), part(sea.color.z))
}

#[cfg(test)]
mod tests {
    use super::*;
    use das_math::{DVec3, Quat};

    /// In which part of each wave a point of the land is, as sea.wgsl works it out.
    fn parts(sea: &Sea, at: DVec3) -> Vec<f32> {
        let from_eye = sea.turn.turn((at - sea.at).narrow());
        let waves = pack(sea, &[], 12.5);
        let waves = waves[4..4 + WAVES * 4].as_chunks::<4>().0;
        waves.iter().map(|k| Vec3::new(k[0], k[1], k[2]).dot(from_eye) + k[3]).collect()
    }

    #[test]
    fn waves_stay_where_they_are_when_the_eye_moves_and_turns() {
        // A million metres from the middle of the world, where a graphics card counts in steps of 6 cm.
        let at = DVec3::new(1e6, 40.0, -3e5);
        let turn = Quat::around(Vec3::new(0.2, 1.0, 0.4).direction_or(Vec3::Y), 2.1);
        let one = Sea { at: at + DVec3::new(3.0, 1.7, 1.0), ..Sea::default() };
        let other = Sea { at: at + DVec3::new(-2.5, 8.0, 4.0), turn, ..one };
        for (i, (a, b)) in parts(&one, at).into_iter().zip(parts(&other, at)).enumerate() {
            let off = (a - b).rem_euclid(TURN as f32);
            let off = off.min(TURN as f32 - off);
            assert!(off < 2e-3, "wave {i} is at {a} for one eye and at {b} for the other");
        }
        // And they move on.
        assert_ne!(pack(&one, &[], 1.0)[7], pack(&one, &[], 1.1)[7]);
    }
}
