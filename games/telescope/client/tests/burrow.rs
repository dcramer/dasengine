//! Measure the actual streamed vertices in millimetres in the game frame.
use das_asset::{Arriving, FIRST_SKIN, POINT_BYTES, Packed, Paint, Part, put_point};
use das_math::{Quat, Vec3};
use flate2::read::GzDecoder;
use std::{io::Read, process::Command};

const FILE: &[u8] = include_bytes!("../assets/burrow.pack");
const BOUNDS: [(&str, [f32; 3], [f32; 3]); 5] = [
    ("burrow127", [-87.9302, 0., -182.5], [73., 178.9557, 182.5]),
    ("altaz_head", [-117.3, 0., -65.], [168., 340., 245.]),
    ("eyepiece_40", [-21.5, -26., -21.5], [21.5, 82., 21.5]),
    ("eyepiece_6", [-21.5, -26., -21.5], [21.5, 68., 21.5]),
    ("altaz_saddle", [-66., -138., -54.], [111., 36., 54.]),
];

fn position(point: &[u8; POINT_BYTES]) -> Vec3 {
    Vec3::from_array(std::array::from_fn(|k| f32::from_le_bytes(point[4 * k..][..4].try_into().unwrap())))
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
    if name == "burrow127" || name == "altaz_saddle" {
        let tube = name == "burrow127";
        let seat = y * if tube { 0. } else { -100. };
        let normal = if tube { -y } else { y };
        // All three rests meet the sole, with sliding clearance along the taper.
        probe(seat + normal, -normal, 1.);
        for end in [-44., 44.] {
            let p = seat + z * end;
            probe(p + normal, -normal, 1.);
            for side in [-x, x] {
                probe(p + normal + side * 14., -normal, 1.);
                for h in [4., 14.] {
                    if tube {
                        probe(p + y * h + side * 25., -side, 25. - (21.5 - h * 0.275));
                    } else {
                        probe(p + y * h, side, 22. - (h + 1.) * 0.25);
                    }
                }
            }
        }
    }
    if name == "burrow127" {
        let up = (y - x).direction().unwrap();
        let right = (x + y).direction().unwrap();
        for (height, strip) in [(78., 10.), (84., 12.)] {
            let seat = Vec3::new(0., 100., 120.) + up * height;
            for side in [-right, right] {
                for end in [-13., 13.] {
                    probe(seat + side * strip + z * end + up, -up, 1.);
                }
            }
        }
        // Silver spot and coated meniscus share a concave R190 surface.
        // At the shared outer edge a ray can graze the retaining ring
        // after quantization. Measure that circle directly and probe inside it.
        let surface = |r: f32| (190. * 190. - r * r).sqrt() - 344.;
        let edge = surface(63.5);
        for i in 0..48 {
            let (s, c) = das_math::sin_cos(std::f32::consts::TAU * i as f32 / 48.);
            let rim = Vec3::new(63.5 * c, 100. + 63.5 * s, edge);
            assert!(points.iter().any(|p| p.distance(rim) < 0.012), "missing 127 mm rim at {rim:?}");
        }
        for radius in [0., 10., 19., 33., 53., 63.45] {
            probe(Vec3::new(radius, 100., -200.), z, surface(radius) + 200.);
        }
    }
    for i in 0..32 {
        let (s, c) = das_math::sin_cos(std::f32::consts::TAU * (i as f32 + 0.37) / 32.);
        let spoke = x * c + z * s;
        match name {
            "burrow127" => {
                let radial = x * c + y * s;
                let back = Vec3::new(0., 100., 182.5);
                // Diagonal shoulder, clear 31.75 mm insertion and internal stop.
                probe(back + z + radial * 17., -z, 1.);
                probe(back + z + radial * 15.875, -z, 33.5);
            }
            "altaz_head" => {
                probe(spoke * 60. - y, y, 1.);
                // Fixed bearing face and recessed bore around the +X axis.
                let pivot = y * 300.;
                let radial = y * c + z * s;
                probe(pivot + radial * 30., x, 108.);
                probe(pivot + radial * 18., x, 112.);
            }
            "altaz_saddle" => {
                // Moving boss and shaft, measured from the bearing side.
                let radial = y * c + z * s;
                probe(x * 120. + radial * 30., -x, 13.);
                probe(x * 120. + radial * 18., -x, 9.);
            }
            _ => probe(spoke * 16.75 - y * 30., y, 30.),
        }
    }
    if name.starts_with("eyepiece_") {
        let height = if name == "eyepiece_40" { 82. } else { 68. };
        probe(y * (height + 1.), -y, 8.);
        let barrel = points.iter().filter(|p| p.y < -0.01);
        let radius = barrel.map(|p| p.along_plane(y).length()).fold(0., f32::max);
        assert!((radius - 15.875).abs() < 0.003, "{name} barrel radius {radius} mm");
    }
}

fn check_assembly(parts: &[Part], level: usize) {
    let Part::Contents(kit) = &parts[0] else { unreachable!() };
    for degrees in [0_f32, 27., 45., 65., 85.] {
        let pitch = Quat::around(Vec3::X, degrees.to_radians());
        let pivot = Vec3::Y * 0.300;
        let mut assembly = Packed::default();
        let mut owners = Vec::new();
        for part in parts {
            let Part::Level { shape, level: lod, mesh } = part else { continue };
            if *lod != level {
                continue;
            }
            let (origin, rotation) = match kit.shapes[*shape].name.as_str() {
                "altaz_head" => (Vec3::ZERO, Quat::NONE),
                "altaz_saddle" => (pivot, pitch),
                "burrow127" => (pivot + pitch.turn(-Vec3::Y * 0.100), pitch),
                _ => continue,
            };
            let base = (assembly.points.len() / POINT_BYTES) as u32;
            assembly.order.extend(mesh.order.iter().map(|i| i + base));
            owners.extend(std::iter::repeat_n(*shape, mesh.order.len() / 3));
            for point in mesh.points.as_chunks::<POINT_BYTES>().0 {
                let at = origin + rotation.turn(position(point));
                put_point(&mut assembly.points, at, Vec3::Y, [0.; 2], &Paint::default());
            }
        }
        // Internal faces are checked in local space before rotation rounds shared edges.
        for patch in assembly.coplanar_overlaps() {
            let [a, b] = patch.triangles;
            assert_eq!(owners[a], owners[b], "{degrees}° LOD {level} overlap between meshes at {patch:?}");
        }
    }
}

#[test]
fn burrow_pack() {
    let mut bytes = Vec::new();
    GzDecoder::new(FILE).read_to_end(&mut bytes).unwrap();
    let mut stream = Arriving::default();
    let parts = stream.more(&bytes).unwrap();
    assert!(stream.is_whole());
    let Part::Contents(kit) = &parts[0] else { panic!("missing burrow manifest") };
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
        let points: Vec<_> = raw.iter().map(|p| position(p) * 1000.).collect();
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
        assert!(fine > coarse && coarse > 0, "restore both burrow LODs");
    }
    for level in 0..2 {
        check_assembly(&parts, level);
    }
    let total: usize = counts.into_iter().flatten().sum();
    println!("{total} triangles in {} bytes", FILE.len());
    assert!(total < 35_000);
    assert!(FILE.len() < 1_200_000);
}

#[test]
#[ignore = "requires Blender 5.2.6 and uv"]
fn blender_rebuild_matches_checked_in_bytes() {
    let status = Command::new("taskset")
        .args(["-c", "0-3", "uv", "run", "tools/burrow_models.py", "--check"])
        .status()
        .unwrap();
    assert!(status.success(), "regenerate burrow.pack with Blender 5.2.6 and the pinned Pillow version");
}
