//! Check what the client receives, including the rounding of packed vertices.
use das_asset::{Arriving, FIRST_SKIN, POINT_BYTES, Packed, Part};
use das_math::Vec3;
use flate2::read::GzDecoder;
use std::io::Read;

fn position(point: &[u8; POINT_BYTES]) -> Vec3 {
    Vec3::from_array(std::array::from_fn(|k| f32::from_le_bytes(point[4 * k..4 * k + 4].try_into().unwrap())))
}

fn positions(mesh: &Packed) -> impl Iterator<Item = Vec3> {
    mesh.points.as_chunks::<POINT_BYTES>().0.iter().map(position)
}

#[test]
fn accessories_decode_with_bounds_materials_and_no_overlaps() {
    let mut bytes = Vec::new();
    GzDecoder::new(&include_bytes!("../assets/gear.pack")[..]).read_to_end(&mut bytes).unwrap();
    let mut file = Arriving::default();
    let parts = file.more(&bytes).unwrap();
    assert!(file.is_whole());
    let Part::Contents(gear) = &parts[0] else { panic!("missing gear manifest") };
    let names: Vec<_> = gear.shapes.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(&names[..6], ["dobBase", "dobBase_ra", "dob", "finder850", "e32", "e9"]);
    let levels = |name: &str| {
        let index = names.iter().position(|&n| n == name).unwrap();
        let mut meshes = vec![None; gear.shapes[index].errors.len()];
        for part in &parts {
            if let Part::Level { shape, level, mesh } = part
                && *shape == index
            {
                assert!(meshes[*level].replace(mesh).is_none(), "duplicate {name} level {level}");
            }
        }
        (&gear.shapes[index], meshes.into_iter().map(Option::unwrap).collect::<Vec<_>>())
    };

    // In the shared tube frame, the open end is at +Z, above the bearing origin.
    let radius = |p: Vec3| Vec3::new(p.x, p.y - 0.118, 0.).length();
    let (dob, tube) = levels("dob");
    let mouth = positions(tube[0]).filter(|p| p.z > dob.high.z - 0.025).map(radius).fold(0., f32::max);
    assert!((mouth - 0.1215).abs() < 0.00001);

    for name in ["dob_cap", "barlow2x", "bahtinov"] {
        let (shape, meshes) = levels(name);
        for mesh in &meshes {
            assert!(!mesh.order.is_empty() && mesh.order.len().is_multiple_of(3), "{name}");
            let (points, remainder) = mesh.points.as_chunks::<POINT_BYTES>();
            assert!(remainder.is_empty() && !points.is_empty(), "{name}");
            assert!(mesh.order.iter().all(|&i| (i as usize) < points.len()), "{name}");
            // The finishes use vertex paint only. No level may reference a texture skin.
            assert!(points.iter().all(|p| p[31] < FIRST_SKIN && position(p).is_finite()), "{name}");
        }
        let mesh = meshes[0];
        let low = positions(mesh).reduce(Vec3::min).unwrap();
        let high = positions(mesh).reduce(Vec3::max).unwrap();
        assert!(low.distance(shape.low) < 1e-5 && high.distance(shape.high) < 1e-5, "{name}");
        let size = high - low;
        if name == "barlow2x" {
            assert!(size.distance(Vec3::new(0.042, 0.095, 0.042)) < 0.001);
            let nose = positions(mesh).filter(|p| p.y < -0.001).map(|p| p.along_plane(Vec3::Y).length());
            assert!((nose.fold(0., f32::max) - 0.015875).abs() < 0.00001);
        } else {
            assert!((0.247..0.254).contains(&size.x) && (0.247..0.254).contains(&size.y), "{name}");
            assert!(low.z < dob.high.z - 0.01 && high.z > dob.high.z, "{name}");
            // Only the skirt or the three clips extend this far behind the front face.
            let inside = positions(mesh)
                .filter(|p| p.z < dob.high.z - 0.005)
                .map(radius)
                .fold(f32::INFINITY, f32::min);
            assert!((0.0001..0.0008).contains(&(inside - mouth)), "{name} does not fit the tube");
        }
        let overlaps = mesh.coplanar_overlaps();
        assert!(overlaps.is_empty(), "{name} has {} overlapping pairs", overlaps.len());
    }
}
