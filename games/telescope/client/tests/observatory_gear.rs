//! Measure the actual streamed vertices in millimetres in the game frame.
use das_asset::{Arriving, FIRST_SKIN, POINT_BYTES, Packed, Part};
use das_math::Vec3;
use flate2::read::GzDecoder;
use std::{io::Read, process::Command};

const FILE: &[u8] = include_bytes!("../assets/observatory_gear.pack");
// Overall extents include the finder clamp and nylon screw heads.
const BOUNDS: [(&str, [f32; 3], [f32; 3]); 5] = [
    ("meridian8", [-119.0429, 0., -216.], [116., 262., 216.]),
    ("cmos_camera", [-39., -39., -24.], [39., 39., 74.]),
    ("solar_filter", [-65.1538, -60.8694, 0.], [65.1538, 72., 36.]),
    ("eyepiece_20", [-21.5, -26., -21.5], [21.5, 76., 21.5]),
    ("eyepiece_13", [-27., -26., -27.], [27., 88., 27.]),
];

fn mm(point: &[u8; POINT_BYTES]) -> Vec3 {
    Vec3::from_array(std::array::from_fn(|k| f32::from_le_bytes(point[4 * k..][..4].try_into().unwrap())))
        * 1000.
}

// Closest front face. Cast from the actual viewing or insertion direction
// so an end cap left across either optical path fails the measurement.
fn first_hit(mesh: &Packed, points: &[Vec3], start: Vec3, direction: Vec3) -> f32 {
    let mut first = f32::INFINITY;
    for ids in mesh.order.as_chunks::<3>().0 {
        let [a, b, c] = ids.map(|i| points[i as usize]);
        let n = (b - a).cross(c - a);
        let dot = direction.dot(n);
        if dot >= 0. {
            continue;
        }
        let t = (a - start).dot(n) / dot;
        if t < 0. || t >= first {
            continue;
        }
        let p = start + direction * t;
        if [(a, b), (b, c), (c, a)]
            .iter()
            .all(|&(u, v)| (v - u).cross(p - u).dot(n) >= -0.00001 * n.length_squared())
        {
            first = t;
        }
    }
    first
}

fn check_interface(name: &str, mesh: &Packed, points: &[Vec3]) {
    let probe = |start: Vec3, direction: Vec3, expected: f32| {
        let distance = first_hit(mesh, points, start, direction);
        assert!(
            (distance - expected).abs() < 0.012,
            "{name} from {start:?} along {direction:?} expected {expected} mm, hit {distance}"
        );
    };
    let (x, y, z) = (Vec3::X, Vec3::Y, Vec3::Z);
    if name == "meridian8" {
        // The rail sole and both tapered flanks must fit the existing saddles.
        for end in [-44., 44.] {
            let p = z * end;
            for side in [-x, x] {
                probe(p - y + side * 14., y, 1.);
                for h in [4., 14.] {
                    probe(p + y * h + side * 25., -side, 25. - (21.5 - h * 0.275));
                }
            }
        }
        let up = (y - x).direction().unwrap();
        let right = (x + y).direction().unwrap();
        for (height, strip) in [(122., 10.), (128., 12.)] {
            let seat = Vec3::new(0., 146., 140.) + up * height;
            for side in [-right, right] {
                for end in [-13., 13.] {
                    probe(seat + side * strip + z * end + up, -up, 1.);
                }
            }
        }
        probe(y * 146. - z * 220., z, 9.);
        for i in 0..3 {
            let (s, c) = das_math::sin_cos(std::f32::consts::TAU * i as f32 / 3.);
            let screw = y * 146. + (x * s + y * c) * 20.;
            probe(screw + x * 2.6 - z * 220., z, 10.1);
        }
    }
    let rim = |center: Vec3, radius: f32, sides: usize| {
        let phase = if name == "solar_filter" { 0.5 } else { 0. };
        for i in 0..sides {
            let (s, c) = das_math::sin_cos(std::f32::consts::TAU * (i as f32 + phase) / sides as f32);
            let at = center + (x * c + y * s) * radius;
            assert!(points.iter().any(|p| p.distance(at) < 0.012), "{name} missing rim at {at:?}");
        }
    };
    match name {
        "meridian8" => {
            rim(y * 146. - z * 193., 101.6, 48);
            rim(y * 146. - z * 214., 116., 48);
        }
        "cmos_camera" => {
            rim(z * 72., 39., 40);
            // Midway along each fin check its crest, then the open channel.
            for i in 0..32 {
                let (s, c) = das_math::sin_cos(std::f32::consts::TAU * i as f32 / 32.);
                let axis = x * c + y * s;
                probe(z * 45. + axis * 40., -axis, 1.02);
                let (s, c) = das_math::sin_cos(std::f32::consts::TAU * (i as f32 + 0.5) / 32.);
                let axis = x * c + y * s;
                let depth = first_hit(mesh, points, z * 45. + axis * 40., -axis);
                assert!((8.99..9.11).contains(&depth), "check cooling channel {i}, hit {depth} mm");
            }
            // USB floor, 12 V socket and centre pin are recessed from the rear lip.
            probe(Vec3::new(-9., -23., 75.), -z, 5.8);
            probe(Vec3::new(12., -22., 75.), -z, 7.);
            probe(Vec3::new(10., -22., 75.), -z, 2.6);
        }
        "solar_filter" => {
            rim(Vec3::ZERO, 45., 48);
            rim(z * 31., 61., 48);
            rim(z * 4., 57., 48);
            rim(z * 35.3, 57., 48);
            for i in 0..3 {
                let (s, c) = das_math::sin_cos(std::f32::consts::TAU * i as f32 / 3.);
                let axis = y * c - x * s;
                probe(z * 12. + axis * 74., -axis, 2.);
                probe(z * 12., axis, if i == 0 { 56. } else { 55.97 });
            }
        }
        _ => {}
    }
    for i in 0..32 {
        let (s, c) = das_math::sin_cos(std::f32::consts::TAU * (i as f32 + 0.37) / 32.);
        let radial = x * c + y * s;
        match name {
            "meridian8" => {
                let back = y * 146. + z * 216.;
                probe(back + z + radial * 17., -z, 1.);
                probe(back + z + radial * 15.875, -z, 35.);
                for r in [36., 70., 101.2] {
                    probe(y * 146. - z * 220. + radial * r, z, 27.);
                }
            }
            "solar_filter" => {
                probe(radial * 44.8 - z, z, 1.);
                // Sweep just inside the nylon tips, including directly behind them.
                probe(radial * 55.8 + z * 37., -z, 33.);
            }
            "cmos_camera" => probe(radial * 17. - z * 27., z, 27.),
            _ => probe((x * c + z * s) * 17. - y * 27., y, 27.),
        }
    }
    if name.starts_with("eyepiece_") {
        let (height, radius) = if name == "eyepiece_20" { (76., 12.) } else { (88., 16.) };
        probe(y * (height + 1.), -y, 10.);
        probe(y * (height + 1.) + x * (radius - 0.2), -y, 10.);
    }
    if name == "cmos_camera" || name.starts_with("eyepiece_") {
        let axis = if name == "cmos_camera" { z } else { y };
        let barrel = points.iter().filter(|p| p.dot(axis) < -0.01);
        let radius = barrel.map(|p| p.along_plane(axis).length()).fold(0., f32::max);
        assert!((radius - 15.875).abs() < 0.003, "{name} barrel radius {radius} mm");
    }
}

#[test]
fn observatory_gear_pack() {
    let mut bytes = Vec::new();
    GzDecoder::new(FILE).read_to_end(&mut bytes).unwrap();
    let mut stream = Arriving::default();
    let parts = stream.more(&bytes).unwrap();
    assert!(stream.is_whole());
    let Part::Contents(kit) = &parts[0] else { panic!("missing observatory_gear manifest") };
    assert_eq!(kit.shapes.len(), BOUNDS.len());
    let mut counts = [[0; 2]; BOUNDS.len()];
    for part in &parts {
        let Part::Level { shape, level, mesh } = part else { continue };
        let (name, low, high) = BOUNDS[*shape];
        let outline = &kit.shapes[*shape];
        assert_eq!(outline.name, name);
        assert_eq!(outline.errors.len(), 2);
        assert_eq!(counts[*shape][*level], 0, "duplicate {name} LOD {level}");
        assert!(!mesh.order.is_empty() && mesh.order.len().is_multiple_of(3));
        let (raw, rest) = mesh.points.as_chunks::<POINT_BYTES>();
        assert!(rest.is_empty() && !raw.is_empty());
        assert!(mesh.order.iter().all(|&i| (i as usize) < raw.len()));
        assert!(raw.iter().all(|p| p[31] >= FIRST_SKIN && usize::from(p[31] - FIRST_SKIN) < kit.skins.len()));
        let points: Vec<_> = raw.iter().map(mm).collect();
        assert!(points.iter().all(|p| p.is_finite()));
        let min = points.iter().copied().reduce(Vec3::min).unwrap();
        let max = points.iter().copied().reduce(Vec3::max).unwrap();
        let count = mesh.order.len() / 3;
        counts[*shape][*level] = count;
        println!("{name} LOD {level} {count} triangles {min:?} .. {max:?} mm");
        let overlaps = mesh.coplanar_overlaps();
        assert!(overlaps.is_empty(), "{name} LOD {level} overlaps at {:?}", overlaps.first());
        let tolerance = 0.012 + outline.errors[*level] * 1000.;
        assert!(min.distance(Vec3::from_array(low)) < tolerance, "{name} LOD {level} minimum");
        assert!(max.distance(Vec3::from_array(high)) < tolerance, "{name} LOD {level} maximum");
        if *level == 0 {
            check_interface(name, mesh, &points);
        }
    }
    for [fine, coarse] in counts {
        assert!(fine > coarse && coarse > 0, "restore both observatory_gear LODs");
    }
    let total: usize = counts.into_iter().flatten().sum();
    println!("{total} triangles in {} bytes", FILE.len());
    assert!(total < 36_000);
    assert!(FILE.len() < 1_400_000);
}

#[test]
#[ignore = "requires Blender 5.2.6 and uv"]
fn blender_rebuild_matches_checked_in_bytes() {
    let status = Command::new("taskset")
        .args(["-c", "0-3", "uv", "run", "tools/observatory_gear_models.py", "--check"])
        .status()
        .unwrap();
    assert!(
        status.success(),
        "regenerate observatory_gear.pack with Blender 5.2.6 and the pinned Pillow version"
    );
}
