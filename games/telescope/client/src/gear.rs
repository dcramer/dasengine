//! Temporary primitives for the four parts, pending the authored meshes.
use das_client::Session;
use das_math::{Quat, Vec3};
use das_render::{Item, Scene, material, named};
use telescope_shared::{
    BEARING, EYEPIECE, FINDER, Rig, TUBE, Telescope,
    sky::{DEG, pointing},
};

pub fn draw(session: &Session<Telescope>, now: f64, scene: &mut Scene, rig: Rig) {
    let eye = scene.eye.at.narrow();
    let mut number = 0;
    let mut piece = |at: Vec3, turn: Quat, [w, h, d]: [f32; 3], rounding, color, metal| {
        number += 1;
        scene.items.push(Item {
            id: named("stand-ins", number),
            at: at - eye,
            turn,
            size: Vec3::new(w, h, d),
            rounding,
            color,
            metal,
            roughness: 0.34,
            material: material::BRUSHED,
            ..Item::default()
        });
    };
    let black = Vec3::new(0.105, 0.125, 0.15);
    let white = Vec3::new(0.88, 0.88, 0.82);
    let brass = Vec3::new(0.95, 0.58, 0.2);
    let base = Quat::around(Vec3::Y, -rig.az);
    let tube = pointing(rig.az, rig.alt);
    let upright = Quat::NONE;
    let across = Quat::around(Vec3::Y, 90.0 * DEG);
    let held = |i| rig.fitted == i && !rig.carrier.is_none();
    let hand = |distance: f32| {
        let body = session.shown(rig.carrier, now).unwrap_or_default();
        let pitch = session.world.get_or_default::<das_movement::Walker>(rig.carrier).pitch;
        let height = 1.32 + 0.56 * pitch.clamp(-0.9, 0.0);
        let center = body.at.narrow() + body.turn.turn(Vec3::new(0.0, height, -distance));
        (center, body.turn * across)
    };
    piece(BEARING - Vec3::Y * 0.66, base, [0.63, 0.17, 0.63], 0.07, black, 0.3);
    piece(BEARING - Vec3::Y * 0.55, base, [0.54, 0.07, 0.54], 0.03, white, 0.1);
    for s in [-1.0, 1.0] {
        let at = BEARING + base.right() * (0.183 * s);
        piece(at - Vec3::Y * 0.24, base, [0.058, 0.64, 0.36], 0.025, white, 0.1);
        piece(at, base * across, [0.175, 0.175, 0.095], 0.045, black, 0.5);
        piece(at + base.right() * (0.05 * s), base * across, [0.073, 0.073, 0.044], 0.02, brass, 0.55);
    }
    let (at, q) = if held(0) {
        hand(0.46)
    } else if rig.fitted == 0 {
        (TUBE, upright)
    } else {
        (BEARING, tube)
    };
    piece(at, q, [0.236, 0.236, 1.16], 0.116, white, 0.18);
    for s in [-1.0, 1.0] {
        piece(at + q.forward() * (0.515 * s), q, [0.247, 0.247, 0.128], 0.063, black, 0.3);
        piece(at + q.forward() * (0.43 * s), q, [0.24, 0.24, 0.035], 0.015, brass, 0.48);
    }
    let (at, q) = if held(1) {
        hand(0.39)
    } else if rig.fitted <= 1 {
        (FINDER, across)
    } else {
        (BEARING + tube.up() * 0.16 + tube.forward() * 0.33, tube)
    };
    piece(at, q, [0.08, 0.08, 0.23], 0.038, white, 0.18);
    piece(at + q.forward() * 0.098, q, [0.088, 0.088, 0.066], 0.032, black, 0.4);
    let (at, q) = if held(2) {
        hand(0.39)
    } else if rig.fitted <= 2 {
        (EYEPIECE, across)
    } else {
        (BEARING + tube.right() * 0.146 + tube.forward() * 0.39, tube * across)
    };
    piece(at, q, [0.05, 0.05, 0.10], 0.024, black, 0.5);
    piece(at + q.forward() * 0.023, q, [0.052, 0.052, 0.034], 0.016, brass, 0.6);
}
