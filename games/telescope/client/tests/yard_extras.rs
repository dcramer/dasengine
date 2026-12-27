//! Check the streamed meshes in the placement frame used by Telescope.
use das_asset::{Arriving, POINT_BYTES, Packed, Part};
use das_math::Vec3;
use flate2::read::GzDecoder;
use std::{io::Read, process::Command};
use telescope_shared::gear::IMPORT;

const FILE: &[u8] = include_bytes!("../assets/yard_extras.pack");
const MODELS: [(&str, Vec3); 4] = [
    ("binoculars", Vec3::new(0.193, 0.068, 0.175)),
    ("rubber_duck", Vec3::new(0.082, 0.088, 0.097)),
    ("garden_gnome", Vec3::new(0.150, 0.340, 0.138)),
    ("curtain_panel", Vec3::new(1., 1.50, 0.045)),
];

fn vertices(mesh: &Packed) -> Vec<Vec3> {
    let (points, rest) = mesh.points.as_chunks::<POINT_BYTES>();
    assert!(rest.is_empty() && !points.is_empty());
    points
        .iter()
        .map(|p| {
            IMPORT.turn(Vec3::from_array(std::array::from_fn(|k| {
                f32::from_le_bytes(p[4 * k..][..4].try_into().unwrap())
            })))
        })
        .collect()
}

fn check_anchor(name: &str, points: &[Vec3], low: Vec3, high: Vec3) {
    if name == "curtain_panel" {
        assert!(high.y.abs() < 0.0001 && (low.y + 1.5).abs() < 0.0001);
        for side in [-1., 1.] {
            for y in [0., -1.5] {
                assert!(
                    points.iter().any(|p| (p.x - side * 0.5).abs() < 0.0001 && (p.y - y).abs() < 0.0001),
                    "restore curtain corner at ({}, {y})",
                    side * 0.5
                );
            }
        }
    } else {
        assert!(low.y.abs() < 0.0001, "{name} misses Y=0 by {} m", low.y);
        for side in [-1., 1.] {
            assert!(
                points.iter().any(|p| p.y.abs() < 0.0001 && p.x * side > 0.005),
                "{name} needs support on both sides"
            );
        }
    }
    match name {
        "binoculars" => {
            for side in [-1., 1.] {
                assert!(
                    points.iter().any(|p| p.x * side > 0.085 && p.z < -0.085),
                    "wide objectives must face -Z"
                );
            }
        }
        "rubber_duck" => assert!(points.iter().any(|p| p.z < -0.046 && p.y > 0.053), "bill must face -Z"),
        "garden_gnome" => {
            assert!(points.iter().any(|p| p.z > 0.066 && p.y > 0.12 && p.x > 0.04), "spyglass must face +Z")
        }
        _ => {}
    }
}

#[test]
fn every_level_is_clean_and_fits_its_placement() {
    let mut bytes = Vec::new();
    GzDecoder::new(FILE).read_to_end(&mut bytes).unwrap();
    let mut stream = Arriving::default();
    let parts = stream.more(&bytes).unwrap();
    assert!(stream.is_whole());
    let Part::Contents(art) = &parts[0] else { panic!("missing yard extras manifest") };
    assert_eq!(art.shapes.len(), MODELS.len());
    for skin in ["binoculars studio_armor", "garden_gnome studio_brass", "curtain_panel studio_oatmeal"] {
        assert!(art.skins.iter().any(|s| s == skin), "missing {skin}");
    }
    let mut counts = [[0; 2]; MODELS.len()];
    for part in &parts {
        let Part::Level { shape, level, mesh } = part else { continue };
        let (name, size) = MODELS[*shape];
        let outline = &art.shapes[*shape];
        assert_eq!(outline.name, name);
        assert_eq!(outline.errors.len(), 2);
        assert_eq!(counts[*shape][*level], 0, "duplicate {name} level {level}");
        assert!(!mesh.order.is_empty() && mesh.order.len().is_multiple_of(3));
        let points = vertices(mesh);
        assert!(points.iter().all(|p| p.is_finite()));
        assert!(mesh.order.iter().all(|&i| (i as usize) < points.len()));
        let low = points.iter().copied().reduce(Vec3::min).unwrap();
        let high = points.iter().copied().reduce(Vec3::max).unwrap();
        let triangles = mesh.order.len() / 3;
        counts[*shape][*level] = triangles;
        println!("{name} level {level}, {triangles} triangles, {low:?} .. {high:?}");
        let overlaps = mesh.coplanar_overlaps();
        assert!(overlaps.is_empty(), "{name} level {level} overlaps at {:?}", overlaps.first());
        assert!((high - low).distance(size) < 0.001 + outline.errors[*level] * 2., "{name} changed size");
        check_anchor(name, &points, low, high);
    }
    for [fine, coarse] in counts {
        assert!(fine > coarse && coarse > 0, "restore both levels of detail");
    }
    let total: usize = counts.into_iter().flatten().sum();
    println!("{total} triangles in {} bytes", FILE.len());
    assert!(total < 30_000);
    assert!(FILE.len() < 1_200_000);
}

#[test]
#[ignore = "requires Blender 5.2.6 and uv"]
fn blender_rebuild_matches_checked_in_bytes() {
    let status = Command::new("taskset")
        .args(["-c", "0-3", "uv", "run", "tools/yard_extras_models.py", "--check"])
        .status()
        .unwrap();
    assert!(status.success(), "regenerate yard_extras.pack with the pinned Blender and Pillow versions");
}
