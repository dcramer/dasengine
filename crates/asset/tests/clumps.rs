//! Shapes for far away have few triangles, whatever a model is made of, and look from there as it does.

use das_asset::{Clumped, Corner, Paint, Simplifier, clump, clump_to};
use das_math::Vec3;

/// Adds a box. Each side has its own four corners and its own strip of the texture, as models from Blender do.
fn add_box(out: &mut (Vec<Corner>, Vec<u32>), middle: Vec3, half: Vec3, cuts: u32, paint: Paint) {
    for side in 0..6_u32 {
        let way = |axis: u32| match axis % 3 {
            0 => Vec3::X,
            1 => Vec3::Y,
            _ => Vec3::Z,
        };
        let sign = if side < 3 { 1.0 } else { -1.0 };
        let (out_way, across, up) = (way(side) * sign, way(side + 1) * sign, way(side + 2));
        let first = out.0.len() as u32;
        for y in 0..=cuts {
            for x in 0..=cuts {
                let part = |i: u32| i as f32 / cuts as f32;
                let way = out_way + across * (part(x) * 2.0 - 1.0) + up * (part(y) * 2.0 - 1.0);
                let at = middle + Vec3::new(way.x * half.x, way.y * half.y, way.z * half.z);
                let uv = [side as f32 * 0.5 + part(x) * 0.1, part(y)];
                out.0.push(Corner { at, facing: out_way, uv, paint });
            }
        }
        for at in (0..cuts).flat_map(|y| (0..cuts).map(move |x| first + y * (cuts + 1) + x)) {
            let row = cuts + 1;
            out.1.extend([at, at + 1, at + row + 1, at, at + row + 1, at + row]);
        }
    }
}

fn held_by(bone: u8) -> Paint {
    Paint { bones: [bone, 0, 0, 0], weights: [255, 0, 0, 0], ..Paint::default() }
}

/// A plate with a thousand bolts that touch nothing.
fn bolted() -> (Vec<Corner>, Vec<u32>) {
    let mut out = Default::default();
    add_box(&mut out, Vec3::ZERO, Vec3::new(1.0, 0.1, 1.0), 12, held_by(0));
    for i in 0..1024 {
        let (x, z) = ((i % 32) as f32 / 16.0 - 0.97, (i / 32) as f32 / 16.0 - 0.97);
        add_box(&mut out, Vec3::new(x, 0.105, z), Vec3::new(0.008, 0.006, 0.008), 1, held_by(0));
    }
    out
}

fn away(p: Vec3, [a, b, c]: [Vec3; 3]) -> f32 {
    let normal = (b - a).cross(c - a);
    let inside = |from: Vec3, to: Vec3| (to - from).cross(p - from).dot(normal) >= 0.0;
    if normal.length() > 1e-9 && inside(a, b) && inside(b, c) && inside(c, a) {
        return (p - a).dot(normal.direction_or(Vec3::Y)).abs();
    }
    let line = |from: Vec3, to: Vec3| {
        let along = to - from;
        let part = ((p - from).dot(along) / along.length_squared().max(1e-12)).clamp(0.0, 1.0);
        (p - from - along * part).length()
    };
    line(a, b).min(line(b, c)).min(line(c, a))
}

fn triangles(shape: &Clumped) -> impl Iterator<Item = [&Corner; 3]> {
    shape.order.as_chunks::<3>().0.iter().map(|t| t.map(|i| &shape.corners[i as usize]))
}

#[test]
fn a_shape_of_many_loose_pieces_gets_simple_and_says_how_far_off_it_is() {
    let (corners, order) = bolted();
    let left = Simplifier::new(&corners, &order).reduce(400, 0.1).len() / 3;
    assert!(left > 4000, "bolts that may not go one by one are what this is for, and only {left} are left");
    for count in [2000, 400, 100] {
        let far = clump_to(&corners, &order, count, 0.2).expect("a plate is a simple shape");
        let made = far.order.len() / 3;
        assert!(made <= count && made > 10, "{count} triangles were wanted, and there are {made}");
        let worst = corners
            .iter()
            .step_by(5)
            .map(|corner| triangles(&far).map(|t| away(corner.at, t.map(|c| c.at))).fold(f32::MAX, f32::min))
            .fold(0.0, f32::max);
        println!("{made} triangles: {worst:.4} off, and it says {:.4}", far.error);
        assert!(worst < far.error * 2.0 + 0.002, "{worst} off, but it says {}", far.error);
        assert_eq!(clump_to(&corners, &order, count, 0.2).as_ref(), Some(&far), "it came out different");
    }
    assert_eq!(clump_to(&corners, &order, 2, 0.001), None, "two triangles are no plate");
}

/// At rest a tail can lie against a leg. When they move apart, nothing may stretch between them.
#[test]
fn limbs_that_touch_do_not_grow_together() {
    let mut both = Default::default();
    add_box(&mut both, Vec3::new(-0.1, 0.0, 0.0), Vec3::new(0.1, 0.5, 0.1), 8, held_by(1));
    add_box(&mut both, Vec3::new(0.1, 0.0, 0.0), Vec3::new(0.1, 0.5, 0.1), 8, held_by(2));
    // Its corners are in the same boxes, a little beside each other.
    both.0.iter_mut().filter(|corner| corner.paint.bones[0] == 2).for_each(|corner| corner.at.x += 0.004);
    let far = clump(&both.0, &both.1, 0.15);
    for bone in [1, 2] {
        let own = triangles(&far).filter(|t| t.iter().all(|corner| corner.paint.bones[0] == bone)).count();
        assert!(own >= 12, "limb {bone} has {own} triangles left");
    }
    let mixed = triangles(&far).filter(|t| t.iter().any(|c| c.paint.bones[0] != t[0].paint.bones[0]));
    assert_eq!(mixed.count(), 0, "triangles reach from one limb to the other");
    // One ends at 0 and the other begins at 0.004. A point of one that stands on the other tears off when they part.
    for corner in &far.corners {
        let own = if corner.paint.bones[0] == 1 { corner.at.x <= 0.0 } else { corner.at.x >= 0.004 };
        assert!(
            own,
            "a point of limb {} stands at {}, on the other limb",
            corner.paint.bones[0], corner.at.x
        );
    }
}

#[test]
fn no_triangle_reaches_across_the_texture() {
    let mut whole = Default::default();
    add_box(&mut whole, Vec3::ZERO, Vec3::new(0.5, 0.5, 0.5), 10, held_by(0));
    let far = clump(&whole.0, &whole.1, 0.3);
    assert!(!far.order.is_empty());
    for t in triangles(&far) {
        let sides = t.map(|corner| (corner.uv[0] * 2.0 + 0.01) as i32);
        assert!(sides.iter().all(|side| *side == sides[0]), "one triangle wears sides {sides:?}");
    }
}

/// The colour of a side has to be seen from afar, and not the dark lining of a plate.
#[test]
fn the_outermost_layer_is_the_one_that_is_seen() {
    let mut plate = Default::default();
    let color = |color| Paint { color, ..held_by(0) };
    let half = |more: f32| Vec3::new(0.5 + more, 0.5 + more, 0.5 + more);
    let (lining, blue) = (color([20, 20, 20, 255]), color([20, 60, 220, 255]));
    add_box(&mut plate, Vec3::ZERO, half(0.0), 10, lining);
    add_box(&mut plate, Vec3::ZERO, half(0.004), 10, blue);
    // A bolt lies even further out, and is no reason to paint all of the plate like one.
    add_box(&mut plate, Vec3::new(0.0, 0.507, 0.0), Vec3::new(0.01, 0.004, 0.01), 1, lining);
    let far = clump(&plate.0, &plate.1, 0.13);
    let seen = triangles(&far).filter(|t| t.iter().all(|corner| corner.paint == blue)).count();
    let all = far.order.len() / 3;
    assert!(seen * 10 >= all * 9, "{seen} of {all} triangles are blue");
}
