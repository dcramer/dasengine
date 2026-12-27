//! The five lunar phases must be interchangeable on the same disc.
use das_asset::{Arriving, FIRST_SKIN, POINT_BYTES, Part, SKIN, blocks};
use flate2::read::GzDecoder;
use std::io::Read;

const FILE: &[u8] = include_bytes!("../assets/moon.pack");
const PHASES: [&str; 5] = ["moon_crescent", "moon", "moon_half", "moon_gibbous", "moon_full"];

/// Mean Rec. 709 luma (0–255) inside the limb, excluding the padded corners.
fn disc_luma(color: &[u8]) -> f64 {
    assert_eq!(color.len(), SKIN * SKIN);
    let mut sum = 0_u64;
    let mut count = 0_u64;
    for (block, bytes) in color.as_chunks::<16>().0.iter().enumerate() {
        let left = block % (SKIN / 4) * 4;
        let top = block / (SKIN / 4) * 4;
        for (i, [r, g, b, _]) in blocks::unpack_color(bytes).into_iter().enumerate() {
            let x = (2 * (left + i % 4) + 1).abs_diff(SKIN);
            let y = (2 * (top + i / 4) + 1).abs_diff(SKIN);
            if x * x + y * y <= SKIN * SKIN {
                sum += 2126 * u64::from(r) + 7152 * u64::from(g) + 722 * u64::from(b);
                count += 1;
            }
        }
    }
    sum as f64 / (10_000 * count) as f64
}

#[test]
fn lunar_discs_match_and_brighten_as_the_moon_waxes() {
    assert!(FILE.len() < 2_700_000, "moon.pack is {} bytes", FILE.len());
    assert_eq!(SKIN, 1024);
    let mut bytes = Vec::new();
    GzDecoder::new(FILE).read_to_end(&mut bytes).unwrap();
    let mut file = Arriving::default();
    let parts = file.more(&bytes).unwrap();
    assert!(file.is_whole());
    let Part::Contents(kit) = &parts[0] else { panic!("missing moon manifest") };
    assert_eq!(kit.shapes.len(), PHASES.len());
    assert_eq!(kit.skins.len(), PHASES.len());
    let levels = kit.shapes.iter().find(|s| s.name == "moon").unwrap().errors.len();
    let mesh_at = |name: &str, lod: usize| {
        parts
            .iter()
            .find_map(|part| match part {
                Part::Level { shape, level, mesh } if kit.shapes[*shape].name == name && *level == lod => {
                    Some(mesh)
                }
                _ => None,
            })
            .unwrap_or_else(|| panic!("missing {name} LOD {lod}"))
    };

    let brightness = PHASES.map(|name| {
        let disc = mesh_at(name, 0);
        assert_eq!(disc.order.len(), 192 * 3, "{name} triangles");
        let material = disc.points[31];
        assert!(material >= FIRST_SKIN, "{name} has no skin");
        let shape = kit.shapes.iter().find(|s| s.name == name).unwrap();
        assert_eq!(shape.errors.len(), levels, "{name} LOD count");
        for lod in 0..levels {
            let mesh = mesh_at(name, lod);
            let overlaps = mesh.coplanar_overlaps();
            assert!(overlaps.is_empty(), "{name} LOD {lod} overlaps at {:?}", overlaps.first());
            // Only the skin index may change when switching phases.
            let original = mesh_at("moon", lod);
            assert_eq!(mesh.order, original.order, "{name} LOD {lod}");
            assert_eq!(mesh.points.len(), original.points.len());
            let points = mesh.points.as_chunks::<POINT_BYTES>().0;
            let reference = original.points.as_chunks::<POINT_BYTES>().0;
            for (p, q) in points.iter().zip(reference) {
                assert_eq!(&p[..31], &q[..31], "{name} LOD {lod} vertex");
                assert_eq!(p[31], material, "{name} LOD {lod} skin");
            }
        }
        let index = usize::from(material - FIRST_SKIN);
        let color = parts
            .iter()
            .find_map(|part| match part {
                Part::Skin { skin, sizes } if *skin == index => {
                    sizes.iter().find(|(size, _)| *size == 0).map(|(_, data)| &data.color)
                }
                _ => None,
            })
            .unwrap_or_else(|| panic!("missing {name} full-resolution texture"));
        let luma = disc_luma(color);
        println!("{name}: {} triangles, mean disc luma {luma:.3}", disc.order.len() / 3);
        luma
    });
    assert!(brightness.windows(2).all(|pair| pair[0] < pair[1]), "{PHASES:?} luma {brightness:?}");
}
