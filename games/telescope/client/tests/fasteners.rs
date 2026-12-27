//! Fastener geometry in the same quantized attachment frames the client draws.
use das_asset::{Arriving, FIRST_SKIN, POINT_BYTES, Packed, Paint, Part, put_point};
use das_math::{Quat, Vec3};
use flate2::read::GzDecoder;
use std::{collections::BTreeMap, io::Read};
use telescope_shared::items;

const FASTENERS: &[u8] = include_bytes!("../assets/fasteners.pack");
const EQ: &[u8] = include_bytes!("../assets/eq_gear.pack");

fn position(point: &[u8; POINT_BYTES]) -> Vec3 {
    Vec3::from_array(std::array::from_fn(|k| f32::from_le_bytes(point[4 * k..4 * k + 4].try_into().unwrap())))
}

fn decode(bytes: &[u8]) -> BTreeMap<String, Packed> {
    let mut raw = Vec::new();
    GzDecoder::new(bytes).read_to_end(&mut raw).unwrap();
    let mut pack = Arriving::default();
    let mut meshes = BTreeMap::new();
    let mut names = Vec::new();
    for part in pack.more(&raw).unwrap() {
        match part {
            Part::Contents(kit) => names = kit.shapes.into_iter().map(|s| s.name).collect(),
            Part::Level { shape, level: 0, mesh } => {
                assert!(meshes.insert(names[shape].clone(), mesh).is_none());
            }
            _ => {}
        }
    }
    assert!(pack.is_whole());
    assert_eq!(meshes.len(), names.len());
    meshes
}

const BOUNDS: [(&str, [f32; 3], [f32; 3]); 5] = [
    ("pier_bolt", [-12.5, -12.5, -12.], [12.5, 12.5, 18.]),
    ("saddle_knob", [-13., -13., -18.], [13., 13., 24.]),
    ("clutch_knob", [-11., -10., -10.], [34., 10., 17.3]),
    ("cw_knob", [-13.5, -13.5, -12.], [13.5, 13.5, 22.]),
    ("focuser_screw", [-7.5, -7.5, -8.], [7.5, 7.5, 13.]),
];

#[test]
fn machined_parts() {
    let parts = decode(FASTENERS);
    assert_eq!(parts.len(), BOUNDS.len());
    for (name, low, high) in BOUNDS {
        let mesh = &parts[name];
        let (points, extra) = mesh.points.as_chunks::<POINT_BYTES>();
        assert!(extra.is_empty() && !mesh.order.is_empty() && mesh.order.len().is_multiple_of(3));
        assert!(mesh.order.iter().all(|&i| (i as usize) < points.len()));
        assert!(points.iter().all(|p| p[31] >= FIRST_SKIN && position(p).is_finite()));
        let vertices = points.iter().map(position);
        let min = vertices.clone().reduce(Vec3::min).unwrap();
        let max = vertices.reduce(Vec3::max).unwrap();
        println!("{name} {min:?} to {max:?} m, {} triangles", mesh.order.len() / 3);
        assert!(min.distance(Vec3::from_array(low) * 0.001) < 1e-6, "{name} minimum {min:?}");
        assert!(max.distance(Vec3::from_array(high) * 0.001) < 1e-6, "{name} maximum {max:?}");
        assert!(mesh.coplanar_overlaps().is_empty(), "overlapping faces on {name}");
        // A complete underside washer at Z=0, facing into the parent.
        let radius = if name == "focuser_screw" { 0.004 } else { 0.007 };
        for j in 0..16 {
            let at = Quat::around(Vec3::Z, j as f32 * std::f32::consts::TAU / 16.).right() * radius;
            assert!(covers(mesh, at, -Vec3::Z), "{name} missing contact at {at:?}");
        }
    }
}

// Ten micrometres allows for quantization of the much larger parent.
const EPS: f32 = 0.000_010;

fn covers(mesh: &Packed, at: Vec3, normal: Vec3) -> bool {
    let points = mesh.points.as_chunks::<POINT_BYTES>().0;
    mesh.order.as_chunks::<3>().0.iter().any(|tri| {
        let [a, b, c] = tri.map(|i| position(&points[i as usize]) - at);
        (b - a).cross(c - a).dot(normal) > 0.
            && [a, b, c].iter().all(|p| p.dot(normal).abs() < EPS)
            && [(a, b), (b, c), (c, a)].iter().all(|&(p, q)| p.cross(q).dot(normal) >= -EPS * p.distance(q))
    })
}

fn place(rig: &mut Packed, mesh: &Packed, at: Vec3, turn: Quat) {
    let base = (rig.points.len() / POINT_BYTES) as u32;
    rig.order.extend(mesh.order.iter().map(|i| base + i));
    for point in mesh.points.as_chunks::<POINT_BYTES>().0 {
        put_point(&mut rig.points, at + turn.turn(position(point)), Vec3::ZERO, [0.; 2], &Paint::default());
    }
}

// Require a separating plane between each parent triangle and the entire
// sweep, including the interior of the tapped hole. This catches crossing
// faces even when the two meshes don't have parallel normals.
fn clearance(mesh: &Packed, at: Vec3, axis: Vec3, radius: f32, bottom: f32, top: f32) {
    let inverse = Quat::between(axis, Vec3::Z);
    let local: Vec<_> = mesh
        .points
        .as_chunks::<POINT_BYTES>()
        .0
        .iter()
        .map(|p| inverse.turn(position(p) - at) * 1000.)
        .collect();
    let sides: [_; 128] =
        std::array::from_fn(|i| Quat::around(Vec3::Z, i as f32 * std::f32::consts::TAU / 128.).right());
    for tri in mesh.order.as_chunks::<3>().0 {
        let v = tri.map(|i| local[i as usize]);
        if v.iter().all(|p| p.z < bottom) || v.iter().all(|p| p.z > top) {
            continue;
        }
        // Clip long sloping faces to the axial range before testing radius.
        let mut patch = Vec::with_capacity(5);
        for i in 0..3 {
            let (a, b) = (v[i], v[(i + 1) % 3]);
            if (bottom..=top).contains(&a.z) {
                patch.push(a);
            }
            for z in [bottom, top] {
                if (a.z - z) * (b.z - z) < 0. {
                    patch.push(a.blend(b, (z - a.z) / (b.z - a.z)));
                }
            }
        }
        assert!(
            sides.iter().any(|&n| patch.iter().all(|p| p.dot(n) > radius)),
            "blocked sweep at {at:?}, r={radius}, z={bottom}..{top} mm, triangle {v:?}"
        );
    }
}

#[test]
fn mounted() {
    let kit = decode(EQ);
    let parts = decode(FASTENERS);
    let ra = items::eq_ra_axis();
    let dec = items::eq_dec_axis();
    let cross = items::eq_cross();
    let park = items::eq_park_turn();
    let weight = items::eq_cw5_offset();
    let tube = items::eq_saddle_offset();
    let mut base = Packed::default();
    for (name, at, turn) in [
        ("tripod", -Vec3::Y * items::TRIPOD_TOP_HEIGHT, Quat::NONE),
        ("eq_head", Vec3::ZERO, Quat::NONE),
        ("eq_cradle", Vec3::Y * 0.153, Quat::NONE),
        ("eq_ra", cross, Quat::NONE),
        ("eq_saddle", cross, Quat::NONE),
        ("cw5", weight, park),
        ("larkspur80", tube, park),
    ] {
        place(&mut base, &kit[name], at, turn);
    }

    let mut seats = Vec::new();
    let d = 0.058 * std::f32::consts::FRAC_1_SQRT_2;
    for x in [-d, d] {
        for z in [-d, d] {
            seats.push(("pier_bolt", Vec3::new(x, 0.022, z), Vec3::Y));
        }
    }
    for shift in [-0.031, 0.031] {
        seats.push(("saddle_knob", cross + dec * 0.113 + ra * shift + Vec3::X * 0.054, Vec3::X));
    }
    seats.push(("clutch_knob", Vec3::new(0.054, 0.153, 0.) + ra * 0.058, Vec3::X));
    seats.push(("clutch_knob", cross - dec * 0.021 - Vec3::X * 0.054, -Vec3::X));
    for &(name, at, axis) in &seats {
        let (shaft, depth, radius, height) = match name {
            "pier_bolt" => (4., 12., 12.5, 28.),
            "saddle_knob" => (4., 18., 13., 34.),
            "clutch_knob" => (5., 10., 9.5, 5.5),
            _ => unreachable!(),
        };
        clearance(&base, at, axis, shaft, -depth, 0.);
        clearance(&base, at, axis, radius, 0.01, height);
        if name == "clutch_knob" {
            // A 29 mm radius circle about (9,9) encloses the whole +X to +Y
            // quarter turn, including both corners of the 34 mm tip.
            let center = at + Quat::between(Vec3::Z, axis).turn(Vec3::new(0.009, 0.009, 0.));
            clearance(&base, center, axis, 29., 5.5, 17.3);
        }
        for j in 0..16 {
            let spoke = Quat::around(axis, j as f32 * std::f32::consts::TAU / 16.).turn(Vec3::Z);
            assert!(covers(&base, at + spoke * 0.007, axis), "{name} missing seat at {at:?}");
        }
    }

    // These two original castings retain their integral clamps. Place the
    // independent locks on free tangents, with the shank embedded.
    // The -Z meridian of the weight leaves the -X stencil readable.
    let cw_axis = park.turn(-Vec3::Z);
    let cw = weight + cw_axis * 0.0725;
    let focus = tube + park.turn(Vec3::new(-0.022, 0.0, 0.381));
    clearance(&base, cw, cw_axis, 13.5, 0.01, 32.);
    clearance(&base, focus, -Vec3::X, 7.5, 0.01, 23.);
    tangent(&base, cw, park.up(), 0.007);
    tangent(&base, focus, park.turn(Vec3::Z), 0.004);
    seats.push(("cw_knob", cw, cw_axis));
    seats.push(("focuser_screw", focus, -Vec3::X));
    for (t, focus_travel) in [(0., 0.010), (0., 0.006), (1., 0.)] {
        let mut rig = base.clone();
        for &(name, at, axis) in &seats {
            let (travel, roll) = match name {
                "clutch_knob" => (0., std::f32::consts::FRAC_PI_2),
                "focuser_screw" => (focus_travel, 2. * std::f32::consts::TAU),
                _ => (0.010, 2. * std::f32::consts::TAU),
            };
            let turn = Quat::between(Vec3::Z, axis) * Quat::around(Vec3::Z, roll * (1. - t));
            place(&mut rig, &parts[name], at + axis * (travel * (1. - t)), turn);
        }
        let overlaps = rig.coplanar_overlaps();
        assert!(overlaps.is_empty(), "t={t}, {} pairs, {:?}", overlaps.len(), overlaps.first());
    }
}

// A plane touches a faceted cylinder along a generator. Check contact
// on both sides of the hole, where the flat underside bears on the rim.
fn tangent(mesh: &Packed, at: Vec3, along: Vec3, radius: f32) {
    let points = mesh.points.as_chunks::<POINT_BYTES>().0;
    for point in [at + along * radius, at - along * radius] {
        let touches = mesh.order.as_chunks::<3>().0.iter().any(|tri| {
            let v = tri.map(|i| position(&points[i as usize]));
            (0..3).any(|i| {
                let a = v[i];
                let d = v[(i + 1) % 3] - a;
                let t = ((point - a).dot(d) / d.length_squared()).clamp(0., 1.);
                point.distance(a + d * t) < EPS
            })
        });
        assert!(touches, "no tangent contact at {point:?}");
    }
}

#[test]
fn big_tub_focuser() {
    let gear = decode(include_bytes!("../assets/gear.pack"));
    let parts = decode(FASTENERS);
    // Work in the fixed eyepiece socket frame. Only the old Dobsonian
    // glTF needs IMPORT. Its origin sits 118 mm below the tube bearing.
    let eye_at = Vec3::new(0.17417, -0.0063415, -0.43);
    let eye_turn = Quat { x: 0.0, y: 0.0, z: -0.8891106, w: 0.4576925 }.normalized();
    let mut tube = Packed::default();
    place(
        &mut tube,
        &gear["dob"],
        eye_turn.inverse().turn(-eye_at),
        eye_turn.inverse() * telescope_shared::gear::IMPORT,
    );
    let at = Vec3::new(0., -0.007, 0.030);
    tangent(&tube, at, Vec3::Y, 0.004);
    clearance(&tube, at, Vec3::Z, 7.5, 0.01, 23.);
    let start = tube.order.len() / 3;
    for travel in [0., 0.006, 0.010] {
        let mut rig = tube.clone();
        place(&mut rig, &parts["focuser_screw"], at + Vec3::Z * travel, Quat::NONE);
        // gear.pack has pre-existing internal overlaps. Reject every
        // pair involving the added screw, including screw vs tube.
        for overlap in rig.coplanar_overlaps() {
            assert!(overlap.triangles.iter().all(|&i| i < start), "{overlap:?}");
        }
    }
}
