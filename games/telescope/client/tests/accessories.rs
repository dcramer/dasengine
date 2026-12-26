//! The field pieces in their packed, Y-up attachment frames.
use das_asset::{Arriving, FIRST_SKIN, POINT_BYTES, Part, SKIN, UV_REACH, blocks};
use das_math::Vec3;
use flate2::read::GzDecoder;
use std::io::Read;

const FILE: &[u8] = include_bytes!("../assets/accessories.pack");

// In millimetres. The finder rests on its shoe. The torch has a longer
// nose (-Z) than tail, with the middle of its knurled grip at the origin.
const BOUNDS: [(&str, [f32; 3], [f32; 3]); 9] = [
    ("red_dot", [-22., 0., -57.5], [22., 70., 57.5]),
    ("moon_filter", [-15.85, -5.5, -15.85], [15.85, 5.5, 15.85]),
    ("uhc_filter", [-15.85, -5.5, -15.85], [15.85, 5.5, 15.85]),
    ("hand_pad", [-39., -87.5, -13.], [39., 87.5, 13.]),
    ("flashlight", [-17., -17., -84.], [17., 17., 54.]),
    ("watch_dial", [-13.8, -6.3, -0.6], [13.8, 6.3, 0.]),
    ("watch_seg", [-2.1, -0.58, 0.], [2.1, 0.58, 0.]),
    ("watch_dot", [-0.71, -0.71, 0.], [0.71, 0.71, 0.]),
    ("pad_cradle", [-45.9, -72.5, -28.], [45.9, 34.5, 85.]),
];

fn position(point: &[u8; POINT_BYTES]) -> Vec3 {
    Vec3::from_array(std::array::from_fn(|i| f32::from_le_bytes(point[4 * i..4 * i + 4].try_into().unwrap())))
}

#[test]
fn field_accessories() {
    assert!(FILE.len() <= 900_000, "accessories.pack is {} bytes", FILE.len());
    let mut bytes = Vec::new();
    GzDecoder::new(FILE).read_to_end(&mut bytes).unwrap();
    let mut file = Arriving::default();
    let parts = file.more(&bytes).unwrap();
    assert!(file.is_whole());
    let Part::Contents(kit) = &parts[0] else { panic!("missing accessories manifest") };
    let names: Vec<_> = kit.shapes.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(names, BOUNDS.map(|(name, _, _)| name));

    let mut textured = vec![false; kit.skins.len()];
    for part in &parts {
        if let Part::Skin { skin, sizes } = part {
            for (number, size) in sizes {
                let bytes = (SKIN >> number).pow(2);
                assert_eq!(size.color.len(), bytes);
                assert_eq!(size.slope.len(), bytes);
                let colors = size.color.as_chunks::<16>().0;
                let slopes = size.slope.as_chunks::<16>().0;
                textured[*skin] |=
                    colors.iter().any(|b| blocks::unpack_color(b) != blocks::unpack_color(&colors[0]))
                        && slopes.iter().any(|b| blocks::unpack_pair(b) != blocks::unpack_pair(&slopes[0]));
            }
        }
    }
    assert!(
        !textured.is_empty() && textured.iter().all(|&ok| ok),
        "missing colour or normal map {textured:?}"
    );

    let mut levels: Vec<_> = kit.shapes.iter().map(|shape| vec![false; shape.errors.len()]).collect();
    for part in &parts {
        let Part::Level { shape, level, mesh } = part else { continue };
        let (name, low, high) = BOUNDS[*shape];
        assert!(!std::mem::replace(&mut levels[*shape][*level], true), "duplicate {name} level {level}");
        let (points, extra) = mesh.points.as_chunks::<POINT_BYTES>();
        assert!(!points.is_empty() && extra.is_empty(), "{name}");
        assert!(!mesh.order.is_empty() && mesh.order.len().is_multiple_of(3), "{name}");
        assert!(mesh.order.iter().all(|&i| (i as usize) < points.len()), "{name}");
        for p in points {
            assert!(position(p).is_finite(), "{name}");
            if matches!(name, "watch_seg" | "watch_dot") {
                assert_eq!(&p[24..27], &[255, 56, 32], "{name} colour");
                assert_eq!(p[30], 32, "{name} emission");
            }
            let norm = |i: usize| f32::from(i16::from_le_bytes([p[i], p[i + 1]])) / 32767.;
            let normal = Vec3::new(norm(12), norm(14), norm(16));
            assert!((normal.length() - 1.).abs() < 0.0001, "{name} normal {normal:?}");
            assert!(p[31] >= FIRST_SKIN && usize::from(p[31] - FIRST_SKIN) < textured.len(), "{name} skin");
            assert!([20, 22].iter().all(|&i| (0.0..=1.0).contains(&(norm(i) * UV_REACH))), "{name} UV");
        }
        if *level == 0 {
            let positions = points.iter().map(position);
            let min = positions.clone().reduce(Vec3::min).unwrap();
            let max = positions.reduce(Vec3::max).unwrap();
            println!("{name}  {min:?} to {max:?} m, {} triangles", mesh.order.len() / 3);
            assert!(min.distance(Vec3::from_array(low) * 0.001) < 1e-6, "{name} minimum {min:?}");
            assert!(max.distance(Vec3::from_array(high) * 0.001) < 1e-6, "{name} maximum {max:?}");
            if name == "pad_cradle" {
                // Both lips must meet every facet of the 44 mm steel tube.
                for y in [-0.014, 0.014] {
                    for j in 0..28 {
                        let (sin, cos) = das_math::sin_cos(std::f32::consts::TAU * j as f32 / 28.);
                        let lip = Vec3::new(0.022 * cos, y, -0.022 * sin);
                        assert!(points.iter().any(|p| position(p).distance(lip) < 0.000003), "{lip:?}");
                    }
                }
            }
            let overlaps = mesh.coplanar_overlaps();
            assert!(overlaps.is_empty(), "{name} has {} overlapping pairs", overlaps.len());
        }
    }
    assert!(levels.iter().all(|list| !list.is_empty() && list.iter().all(|&got| got)));
}

#[test]
#[ignore = "rebuilds the art with uv and cargo das import"]
fn accessories_rebuild_byte_for_byte() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let status = std::process::Command::new("uv")
        .current_dir(root)
        .args(["run", "games/telescope/client/tools/accessories_models.py", "--check"])
        .status()
        .expect("install uv to rebuild the field accessories");
    assert!(status.success(), "check the accessory generator output for differences");
}
