//! Contact planes of the streamed Helios kit in the engine frame, in metres.
use das_asset::{Arriving, FIRST_SKIN, POINT_BYTES, Packed, Part};
use das_math::{Quat, Vec3};
use flate2::read::GzDecoder;
use std::{collections::BTreeMap, io::Read};
use telescope_shared::items;

const FILE: &[u8] = include_bytes!("../assets/harmonic.pack");
const EQ: &[u8] = include_bytes!("../assets/eq_gear.pack");
const HARMONIC_PIVOT: Vec3 = Vec3::new(0., 0.135, 0.);
const HARMONIC_RA_OFFSET: Vec3 = Vec3::new(0., 0.074_563_36, -0.088_861_15);
const HARMONIC_DEC_OFFSET: Vec3 = Vec3::new(0., 0.049_026_843, 0.041_138_407);
const HARMONIC_SADDLE_BED_Y: f32 = 0.092;
const EPS: f32 = 0.000_005;

fn load(file: &[u8]) -> Vec<Part> {
    let mut bytes = Vec::new();
    GzDecoder::new(file).read_to_end(&mut bytes).unwrap();
    let mut stream = Arriving::default();
    let parts = stream.more(&bytes).unwrap();
    assert!(stream.is_whole());
    parts
}

fn finest<'a>(parts: &'a [Part], name: &str) -> &'a Packed {
    let Part::Contents(kit) = &parts[0] else { panic!("missing manifest") };
    parts
        .iter()
        .find_map(|p| match p {
            Part::Level { shape, level: 0, mesh } if kit.shapes[*shape].name == name => Some(mesh),
            _ => None,
        })
        .unwrap_or_else(|| panic!("missing {name}"))
}

fn positions(mesh: &Packed) -> Vec<Vec3> {
    mesh.points
        .as_chunks::<POINT_BYTES>()
        .0
        .iter()
        .map(|p| {
            Vec3::from_array(std::array::from_fn(|i| {
                f32::from_le_bytes(p[4 * i..4 * i + 4].try_into().unwrap())
            }))
        })
        .collect()
}

// Weld seams by packed position, including the splits at material and UV borders.
// Every edge of a closed shell must have an oppositely wound neighbour.
fn closed(mesh: &Packed, points: &[Vec3], name: &str) {
    let mut balance = BTreeMap::new();
    for face in mesh.order.as_chunks::<3>().0 {
        let [a, b, c] = face.map(|i| points[i as usize].to_array().map(f32::to_bits));
        for (from, to) in [(a, b), (b, c), (c, a)] {
            assert_ne!(from, to, "collapsed edge in {name}");
            *balance.entry((from.min(to), from.max(to))).or_insert(0i32) += if from < to { 1 } else { -1 };
        }
    }
    for ((a, b), n) in balance {
        assert_eq!(
            n,
            0,
            "open edge in {name} from {:?} to {:?}",
            a.map(f32::from_bits),
            b.map(f32::from_bits)
        );
    }
}

#[test]
fn harmonic_pack() {
    assert!(FILE.len() < 1_500_000);
    let parts = load(FILE);
    let Part::Contents(kit) = &parts[0] else { panic!("missing harmonic manifest") };
    let bounds = [
        ("harmonic_head", [-67.8, 0., -79.], [67.8, 167., 92.7]),
        ("harmonic_cradle", [-81.2, -63.1774, -71.9207], [81.2, 68.9625, 65.2728]),
        ("harmonic_ra", [-48., -64.0667, -57.6124], [48., 74.0956, 71.0141]),
        ("harmonic_saddle", [-40., 24.0867, 8.3264], [63.2, 115.7025, 108.6152]),
    ];
    assert_eq!(kit.shapes.len(), bounds.len());
    let mut seen = [[false; 2]; 4];
    for part in &parts {
        let Part::Level { shape, level, mesh } = part else { continue };
        let (name, lo, hi) = bounds[*shape];
        let shape_info = &kit.shapes[*shape];
        assert_eq!(name, shape_info.name);
        assert_eq!(shape_info.errors.len(), 2);
        assert!(!std::mem::replace(&mut seen[*shape][*level], true));
        let (raw, rest) = mesh.points.as_chunks::<POINT_BYTES>();
        assert!(!raw.is_empty() && rest.is_empty());
        assert!(raw.iter().all(|p| p[31] >= FIRST_SKIN && usize::from(p[31] - FIRST_SKIN) < kit.skins.len()));
        assert!(!mesh.order.is_empty() && mesh.order.len().is_multiple_of(3));
        assert!(mesh.order.iter().all(|&i| (i as usize) < raw.len()));
        let points = positions(mesh);
        assert!(points.iter().all(|p| p.is_finite()));
        let min = points.iter().copied().reduce(Vec3::min).unwrap();
        let max = points.iter().copied().reduce(Vec3::max).unwrap();
        let tol = EPS + shape_info.errors[*level];
        assert!(min.distance(Vec3::from_array(lo) * 0.001) < tol, "{name} minimum {min:?}");
        assert!(max.distance(Vec3::from_array(hi) * 0.001) < tol, "{name} maximum {max:?}");
        let overlaps = mesh.coplanar_overlaps();
        assert!(overlaps.is_empty(), "{name} LOD {level} {:?}", overlaps.first());
        closed(mesh, &points, name);
    }
    assert!(seen.into_iter().flatten().all(|v| v));
}

// Probe the triangle, not just its vertices. Bound the offset from the
// contact plane and require the patch to face in the specified direction.
fn surface(mesh: &Packed, points: &[Vec3], at: Vec3, normal: Vec3) {
    let found = mesh.order.as_chunks::<3>().0.iter().any(|ids| {
        let [a, b, c] = ids.map(|i| points[i as usize] - at);
        (b - a).cross(c - a).dot(normal) > 0.
            && [a, b, c].iter().all(|p| p.dot(normal).abs() < EPS)
            && [(a, b), (b, c), (c, a)].iter().all(|&(p, q)| p.cross(q).dot(normal) >= -EPS * p.distance(q))
    });
    assert!(found, "missing face at {at:?} facing {normal:?}");
}

#[test]
fn bearings_and_beds() {
    let mount = load(FILE);
    let eq = load(EQ);
    let burrow = load(include_bytes!("../assets/burrow.pack"));
    let obs = load(include_bytes!("../assets/observatory_gear.pack"));
    let (x, y, z) = (Vec3::X, Vec3::Y, Vec3::Z);
    let head = finest(&mount, "harmonic_head");
    let base = positions(head);
    let tripod = finest(&eq, "tripod");
    let legs = positions(tripod);
    let flange = y * items::TRIPOD_TOP_HEIGHT;
    for side in [-x, x] {
        surface(head, &base, side * 0.060, -y);
        surface(tripod, &legs, flange + side * 0.060, y);
        for end in [-z, z] {
            let bolt = (side + end) * 0.041_012_194;
            for h in [0., 0.022] {
                let centre = bolt + y * h;
                let rim = base
                    .iter()
                    .filter(|p| (p.y - h).abs() < EPS)
                    .map(|p| p.distance(centre))
                    .reduce(f32::min)
                    .unwrap();
                assert!((rim - 0.0044).abs() < EPS);
            }
        }
    }
    let polar = items::eq_ra_axis();
    let dec = items::eq_dec_axis();
    let park = items::eq_park_turn();
    assert!(HARMONIC_RA_OFFSET.distance(polar * 0.116) < 1e-7);
    assert!(HARMONIC_DEC_OFFSET.distance(dec * 0.064) < 1e-7);
    let cradle = finest(&mount, "harmonic_cradle");
    let drive = finest(&mount, "harmonic_ra");
    let saddle = finest(&mount, "harmonic_saddle");
    for (lat, ra, d) in
        [(0_f32, 0_f32, 0_f32), (15., -61., 48.), (40., 0., 0.), (68., 55., -27.), (90., 0., 90.)]
    {
        let tilt = Quat::around(x, (lat - 40.).to_radians());
        let r = tilt * Quat::around(polar, ra.to_radians());
        let s = r * Quat::around(dec, d.to_radians());
        let cross = HARMONIC_PIVOT + tilt.turn(HARMONIC_RA_OFFSET);
        let place = |mesh: &Packed, origin: Vec3, q: Quat| {
            positions(mesh).into_iter().map(|v| origin + q.turn(v)).collect::<Vec<_>>()
        };
        let housing = place(cradle, HARMONIC_PIVOT, tilt);
        let motor = place(drive, cross, r);
        let bed = place(saddle, cross, s);
        let up = r.turn(dec);
        for side in [-x, x] {
            let cap = HARMONIC_PIVOT + side * 0.057 + y * 0.020;
            surface(head, &base, cap, side);
            surface(cradle, &housing, cap, -side);
            // The moving scale passes beneath the stationary red pointer.
            surface(cradle, &housing, HARMONIC_PIVOT + side * 0.061 - y * 0.031, side);
            let joint = cross - tilt.turn(polar) * 0.054 + r.turn(side * 0.037);
            surface(cradle, &housing, joint, tilt.turn(polar));
            surface(drive, &motor, joint, -tilt.turn(polar));
            let bearing = cross + r.turn(HARMONIC_DEC_OFFSET) + s.turn(side * 0.038);
            surface(drive, &motor, bearing, up);
            surface(saddle, &bed, bearing, -up);
        }
        let seat = cross + up * HARMONIC_SADDLE_BED_Y;
        for (kit, name, offset) in
            [(&eq, "larkspur80", 0.080), (&burrow, "burrow127", 0.), (&obs, "meridian8", 0.)]
        {
            let tube = finest(kit, name);
            let rail = place(tube, seat + up * offset, s * park);
            for side in [-x, x] {
                for end in [-z, z] {
                    let at = seat + (s * park).turn(side * 0.014 + end * 0.044);
                    surface(saddle, &bed, at, up);
                    surface(tube, &rail, at, -up);
                    // Both Vixen flanks taper 0.275 mm per mm of rise.
                    let out = (s * park).turn(side);
                    let normal = out + up * 0.275;
                    for h in [0.004, 0.014] {
                        let flank = seat + (s * park).turn(end * 0.044) + up * h + out * (0.0215 - 0.275 * h);
                        surface(tube, &rail, flank, normal);
                        surface(saddle, &bed, flank + out * 0.00015, -normal);
                    }
                }
            }
        }
    }
}

#[test]
fn trim_weight_bores_and_faces() {
    let eq = load(EQ);
    for (name, r, h) in [("cw25", 0.062, 0.017), ("cw15", 0.052, 0.014)] {
        let mesh = finest(&eq, name);
        assert!(mesh.coplanar_overlaps().is_empty());
        let points = positions(mesh);
        let bore = points.iter().map(|p| p.along_plane(Vec3::Y).length()).reduce(f32::min).unwrap();
        assert!((bore - 0.010).abs() < EPS);
        for axis in [Vec3::Y, -Vec3::Y, Vec3::Z, -Vec3::Z, -Vec3::X] {
            let extent = points.iter().map(|p| p.dot(axis)).reduce(f32::max).unwrap();
            assert!((extent - if axis.y == 0. { r } else { h }).abs() < EPS);
        }
    }
}
