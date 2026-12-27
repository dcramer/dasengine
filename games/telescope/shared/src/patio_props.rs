//! Floor anchors in the yard frame. The pack already includes the turns
//! toward the observing pad and the separation between the two planters.
use das_math::Vec3;

const fn obstacle(base: Vec3, size: Vec3) -> (Vec3, Vec3) {
    (Vec3::new(base.x, base.y + size.y * 0.5, base.z), size)
}

/// World centre and full size, ready for Solid { middle, size, .. }.
/// The table's footprint includes the lamp clip and the case underneath.
pub const COLLIDERS: &[(Vec3, Vec3)] = &[
    obstacle(Vec3::new(-2.11, 0.035, 2.045), Vec3::new(0.338, 1.09, 0.492)),
    obstacle(Vec3::new(-1.95, 0.035, -2.04), Vec3::new(0.62, 0.925, 0.47)),
    obstacle(Vec3::new(3.36, 0., -1.89), Vec3::new(0.21, 1.054, 0.212)),
];

const fn foot((middle, size): (Vec3, Vec3)) -> Vec3 {
    Vec3::new(middle.x, middle.y - size.y * 0.5, middle.z)
}

pub const CHAIR: Vec3 = foot(COLLIDERS[0]);
pub const TABLE: Vec3 = foot(COLLIDERS[1]);
pub const POST: Vec3 = foot(COLLIDERS[2]);
/// Centred on the deck opening. The boxes are 1.97 m either side.
pub const PLANTERS: Vec3 = Vec3::new(-1., 0.36, -6.825);
