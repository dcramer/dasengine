//! Inspect the streamed meshes in game axes, including the simplified levels.
use das_asset::{Arriving, FIRST_SKIN, POINT_BYTES, Packed, Part, SKIN, UV_REACH, blocks};
use das_math::Vec3;
use flate2::read::GzDecoder;
use std::{io::Read, process::Command};

const FILE: &[u8] = include_bytes!("../assets/workshop.pack");
// Millimetres about the mounting seats. The side screw projects toward +X.
const BOUNDS: [(&str, [f32; 3], [f32; 3]); 3] = [
    ("star_diagonal", [-23.3, -22., -28.], [28.55, 48., 46.]),
    ("laser_collimator", [-18., -18., -30.], [18., 18., 78.]),
    ("collim_knob", [-13., -13., -18.], [13., 13., 22.]),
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
    let hit = |p, d| first_hit(mesh, points, p, d);
    let knob = name == "collim_knob";
    let shaft = if knob { 3. } else { 15.875 };
    let under = points.iter().filter(|p| p.z < -0.005);
    let radius = under.map(|p| p.along_plane(Vec3::Z).length()).fold(0., f32::max);
    assert!((radius - shaft).abs() < 0.003, "{name} shaft radius {radius} mm");
    let target = Vec3::Z * 38.5;
    let normal = (Vec3::Y - Vec3::Z).direction().unwrap();
    for i in 0..32 {
        let (s, c) = das_math::sin_cos(std::f32::consts::TAU * (i as f32 + 0.37) / 32.);
        let radial = Vec3::new(c, s, 0.);
        let stop = radial * (if knob { 6. } else { 16.75 });
        let distance = hit(stop - Vec3::Z * 32., Vec3::Z);
        assert!((distance - 32.).abs() < 0.003, "{name} shoulder at {stop:?}, hit {distance}");
        if name == "star_diagonal" {
            let seat = Vec3::new(0., 48., 24.);
            let spoke = Vec3::new(c, 0., s);
            // Flat seat and a clear 30 mm drop to the internal stop.
            for (r, depth) in [(16.45, 0.), (15.875, 30.)] {
                let distance = hit(seat + Vec3::Y + spoke * r, -Vec3::Y);
                assert!((distance - 1. - depth).abs() < 0.003, "eyepiece r={r}, hit {distance}");
            }
            // The two views of the same dielectric meet at z = 24 + y.
            let incoming = hit(radial * 11. - Vec3::Z * 30., Vec3::Z);
            let folded = hit(seat + spoke * 11., -Vec3::Y);
            assert!((incoming - 54. - 11. * s).abs() < 0.005 && (folded - 48. + 11. * s).abs() < 0.005);
        } else if name == "laser_collimator" {
            let along = Vec3::X * c + normal.cross(Vec3::X) * s;
            for r in [2., 10.8] {
                let depth = hit(target + along * r + normal * 50., -normal);
                assert!((depth - 50.).abs() < 0.005, "obscured 45 degree face at {along:?}, hit {depth}");
            }
            // Probe both sides of the 2 mm aperture through the insert.
            let axial = |r| hit(radial * r - Vec3::Z * 31., Vec3::Z);
            assert!((axial(0.98) - 76.).abs() < 0.005, "blocked pinhole at {radial:?}");
            assert!((axial(1.02) - 69.5 - 1.02 * s).abs() < 0.005, "off-centre target at {radial:?}");
        }
    }
}

// Read the actual BC7 rings through the packed UVs. Sample diagonals to
// avoid the crosshairs, measuring from the laser axis in the tilted plane.
fn check_print(mesh: &Packed, parts: &[Part]) {
    let raw = mesh.points.as_chunks::<POINT_BYTES>().0;
    let n = (Vec3::Y - Vec3::Z).direction().unwrap();
    let center = Vec3::Z * 38.5;
    let pixel = |at: Vec3| {
        for ids in mesh.order.as_chunks::<3>().0 {
            let corners = ids.map(|i| &raw[i as usize]);
            let [a, b, c] = corners.map(|p| mm(p) - at);
            if [a, b, c].iter().any(|v| v.dot(n).abs() > 0.003) {
                continue;
            }
            let weights = [b.cross(c), c.cross(a), a.cross(b)].map(|v| v.dot(n));
            if weights.iter().any(|&w| w < 0.) {
                continue;
            }
            let [x, y] = [20, 22].map(|k| {
                let uv = corners.map(|p| f32::from(i16::from_le_bytes([p[k], p[k + 1]])) * UV_REACH / 32767.);
                let mean = Vec3::from_array(uv).dot(Vec3::from_array(weights)) / weights.iter().sum::<f32>();
                (mean * SKIN as f32) as usize
            });
            let id = usize::from(corners[0][31] - FIRST_SKIN);
            let color = parts
                .iter()
                .find_map(|part| {
                    let Part::Skin { skin, sizes } = part else { return None };
                    if *skin != id {
                        return None;
                    }
                    sizes.iter().find(|(level, _)| *level == 0).map(|(_, size)| &size.color)
                })
                .expect("missing laser artwork");
            let offset = 16 * (y / 4 * (SKIN / 4) + x / 4);
            let block = blocks::unpack_color(color[offset..offset + 16].try_into().unwrap());
            return block[y % 4 * 4 + x % 4][1];
        }
        panic!("missing target face at {at:?}");
    };
    for x in [-1., 1.] {
        for y in [-1., 1.] {
            let step = (Vec3::X * x + n.cross(Vec3::X) * y).direction().unwrap() / 11.;
            for r in [24., 46., 68., 90., 112.] {
                assert!(pixel(center + step * r) < 80, "missing dark ring at {r}/11 mm");
                assert!(pixel(center + step * (r + 8.)) > 160, "missing white space after ring at {r}/11 mm");
            }
        }
    }
}

#[test]
fn workshop_pack() {
    let mut bytes = Vec::new();
    GzDecoder::new(FILE).read_to_end(&mut bytes).unwrap();
    let mut stream = Arriving::default();
    let parts = stream.more(&bytes).unwrap();
    assert!(stream.is_whole());
    let Part::Contents(kit) = &parts[0] else { panic!("missing workshop manifest") };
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
        let tolerance = 0.003 + outline.errors[*level] * 1000.;
        assert!(min.distance(Vec3::from_array(low)) < tolerance, "{name} LOD {level} minimum");
        assert!(max.distance(Vec3::from_array(high)) < tolerance, "{name} LOD {level} maximum");
        if *level == 0 {
            check_interface(name, mesh, &points);
            if name == "laser_collimator" {
                check_print(mesh, &parts);
            }
        }
    }
    for [fine, coarse] in counts {
        assert!(fine > coarse && coarse > 0, "restore both workshop LODs");
    }
    let total: usize = counts.into_iter().flatten().sum();
    println!("{total} triangles in {} bytes", FILE.len());
    assert!(total < 20_000);
    assert!(FILE.len() < 800_000);
}

#[test]
#[ignore = "requires Blender 5.2.6 and uv"]
fn blender_rebuild_matches_checked_in_bytes() {
    let status = Command::new("taskset")
        .args(["-c", "0-3", "uv", "run", "tools/workshop_models.py", "--check"])
        .status()
        .unwrap();
    assert!(status.success(), "regenerate workshop.pack with Blender 5.2.6 and the pinned Pillow version");
}
