//! Floor anchors in the yard frame. The pack already includes the turns
//! toward the observing pad and the separation between the two planters.
use das_math::Vec3;

const fn obstacle(base: Vec3, size: Vec3) -> (Vec3, Vec3) {
    (Vec3::new(base.x, base.y + size.y * 0.5, base.z), size)
}

/// Height of the flat cedar wooden tabletop slats above the patio stone (`patio_props.py::chart_table`).
#[allow(dead_code)]
pub const TABLETOP_HEIGHT: f32 = 0.680;

/// World centre and full size, ready for Solid { middle, size, .. }.
/// The chart table's collider top matches the exact rendered cedar wooden tabletop height (`0.680 m`
/// above `TABLE.y`, i.e. `Y = 0.715 m`) rather than the clip-on lamp / thermos peak (`0.925 m`), so
/// eyepieces and accessories placed on the wooden table with `E` rest flush on the wood.
pub const COLLIDERS: &[(Vec3, Vec3)] = &[
    obstacle(Vec3::new(-2.11, 0.035, 2.045), Vec3::new(0.338, 1.09, 0.492)),
    obstacle(Vec3::new(-1.95, 0.035, -2.04), Vec3::new(0.62, TABLETOP_HEIGHT, 0.47)),
    obstacle(Vec3::new(3.36, 0., -1.89), Vec3::new(0.21, 1.054, 0.212)),
];

const fn foot((middle, size): (Vec3, Vec3)) -> Vec3 {
    Vec3::new(middle.x, middle.y - size.y * 0.5, middle.z)
}

pub const CHAIR: Vec3 = foot(COLLIDERS[0]);
pub const TABLE: Vec3 = foot(COLLIDERS[1]);
/// Exact world Y height of the rendered wooden patio tabletop (`0.035 + 0.680 = 0.715 m`).
#[allow(dead_code)]
pub const TABLETOP_Y: f32 = TABLE.y + TABLETOP_HEIGHT;
pub const POST: Vec3 = foot(COLLIDERS[2]);
/// Centred on the deck opening. The boxes are 1.97 m either side.
pub const PLANTERS: Vec3 = Vec3::new(-1., 0.36, -6.825);
