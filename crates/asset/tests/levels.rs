//! Coarser levels of one mesh keep its colours where they are, and say how far off they are.

use das_asset::{POINT_BYTES, Packed, Paint, put_point};
use das_math::{Vec3, cos, sin};
use std::f32::consts::{PI, TAU};

/// The rows of a ball that are red.
const BELT: std::ops::RangeInclusive<u32> = 34..=46;

/// A ball with dents all over it, white with a red belt. Or with a belt that is a sharp edge, in the same colour.
fn belted(sharp: bool) -> Packed {
    let (across, down) = (160_u32, 80_u32);
    let mut mesh = Packed { reach: 1.1, ..Packed::default() };
    for v in 0..=down {
        for u in 0..=across {
            let (a, b) = ((u % across) as f32 / across as f32 * TAU, v as f32 / down as f32 * PI);
            let way = Vec3::new(sin(b) * cos(a), cos(b), sin(b) * sin(a));
            let dent = 1.0 + 0.08 * sin(a * 9.0) * sin(b * 11.0) * sin(b);
            let belt = BELT.contains(&v);
            let color = if belt && !sharp { [230, 10, 10, 255] } else { [204, 204, 204, 255] };
            let edge = if belt && sharp { 1.0 } else { 0.0 };
            let paint = Paint { color, weights: [255, 0, 0, 0], ..Paint::default() };
            put_point(&mut mesh.points, way * dent, way, [edge, 0.0], &paint);
        }
    }
    let row = across + 1;
    for at in (0..down).flat_map(|v| (0..across).map(move |u| v * row + u)) {
        if at >= row {
            mesh.order.extend([at, at + 1, at + row]);
        }
        if at < (down - 1) * row {
            mesh.order.extend([at + 1, at + row + 1, at + row]);
        }
    }
    mesh
}

fn stays(sharp: bool) {
    let mesh = belted(sharp).with_levels();
    assert!(mesh.levels.len() >= 5, "25,000 triangles should have many levels: {:?}", mesh.levels);
    let point = |i: u32| &mesh.points[i as usize * POINT_BYTES..][..POINT_BYTES];
    let high = |i: u32| f32::from_le_bytes(point(i)[4..8].try_into().unwrap()).abs();
    let is_red = |i: u32| {
        if sharp { i16::from_le_bytes([point(i)[20], point(i)[21]]) > 1000 } else { point(i)[25] < 60 }
    };
    let edge = cos(*BELT.start() as f32 / 80.0 * PI);
    for level in &mesh.levels {
        // The belt ends between the points of a triangle that has some in it.
        let order = &mesh.order[level.first as usize..(level.first + level.count) as usize];
        let both = order.chunks(3).filter(|t| t.iter().any(|i| is_red(*i)));
        let worst = both.flatten().map(|i| high(*i) - edge).fold(0.0, f32::max);
        println!("{} triangles, off by {:.3} m: the belt reaches {worst:.3} m", level.count / 3, level.off);
        assert!(worst < level.off + 0.08, "the belt reaches {worst} m too far, and it says {} m", level.off);
    }
}

#[test]
fn colours_stay_where_they_are_in_every_level() {
    stays(false);
}

/// Layers of a material follow them, so paint would wear off in the middle of a wall.
#[test]
fn sharp_edges_stay_where_they_are_in_every_level() {
    stays(true);
}

#[test]
fn a_mesh_that_is_simple_already_stays_as_it_is() {
    let mut mesh = belted(false);
    mesh.order.truncate(60);
    assert_eq!(mesh.clone().with_levels(), mesh);
    let whole = belted(false).with_levels();
    assert_eq!(whole.clone().with_levels(), whole, "a second time changes nothing");
}
