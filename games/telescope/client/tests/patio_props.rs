//! Load the standalone client module even before the yard registers it.
#[path = "../src/patio_props.rs"]
mod patio_props;

use das_asset::{Arriving, POINT_BYTES, Packed, Part};
use das_client::Models;
use das_math::{Quat, Vec3};
use das_render::{Eye, NoCard, PuffKind, Scene};
use flate2::read::GzDecoder;
use patio_props::{PatioProps, placement::*};
use std::{io::Read, process::Command};
use telescope_shared::{gear::IMPORT, items, sky::DEG, yard};

const FILE: &[u8] = include_bytes!("../assets/patio_props.pack");
const MODELS: [(&str, Vec3); 4] =
    [("observing_chair", CHAIR), ("chart_table", TABLE), ("deck_planters", PLANTERS), ("weather_post", POST)];

fn unpack() -> Vec<u8> {
    let mut bytes = Vec::new();
    GzDecoder::new(FILE).read_to_end(&mut bytes).unwrap();
    bytes
}

fn points(mesh: &Packed) -> Vec<Vec3> {
    mesh.points
        .as_chunks::<POINT_BYTES>()
        .0
        .iter()
        .map(|p| {
            IMPORT.turn(Vec3::from_array(std::array::from_fn(|i| {
                f32::from_le_bytes(p[i * 4..][..4].try_into().unwrap())
            })))
        })
        .collect()
}

// A downward face belonging to the underside of each object must meet an
// upward face on a slat. Check the packed triangles at a point inside both.
fn tabletop(mesh: &Packed, vertices: &[Vec3]) {
    for (x, z) in [(-0.12, 0.035), (0.194, -0.068), (0.184, 0.067), (0.024, -0.2)] {
        let sample = Vec3::new(x, 0.68, z);
        let mut faces = [false; 2];
        for tri in mesh.order.as_chunks::<3>().0 {
            let [a, b, c] = tri.map(|i| vertices[i as usize]);
            if [a, b, c].iter().any(|p| (p.y - sample.y).abs() > 0.0001) {
                continue;
            }
            let normal = (b - a).cross(c - a);
            if normal.y.abs() > 1e-9
                && [(a, b), (b, c), (c, a)]
                    .iter()
                    .all(|&(u, v)| (v - u).cross(sample - u).y * normal.y.signum() >= -1e-8)
            {
                faces[usize::from(normal.y > 0.)] = true;
            }
        }
        assert_eq!(faces, [true; 2], "restore contact at {sample:?}");
    }
}

fn check_feet(name: &str, vertices: &[Vec3]) {
    let feet: &[(f32, f32)] = match name {
        "observing_chair" => &[(0.138, -0.189), (0.0895, 0.204)],
        "chart_table" => &[(0.264, -0.185), (0.236, 0.185), (0.14, -0.072), (0.14, 0.072)],
        "deck_planters" => &[(1.799, 0.), (2.141, 0.)],
        "weather_post" => &[(0., 0.)],
        _ => unreachable!(),
    };
    for &(x, z) in feet {
        for side in [-1., 1.] {
            let pad = if name == "deck_planters" { 0.16 } else { 0.06 };
            assert!(
                vertices
                    .iter()
                    .any(|p| p.y.abs() < 0.0005 && (p.x - side * x).abs() < 0.06 && (p.z - z).abs() < pad),
                "missing foot on {name} at ({}, {z})",
                side * x
            );
        }
    }
}

#[test]
fn all_levels_have_clean_faces_and_rest_on_their_supports() {
    let mut stream = Arriving::default();
    let parts = stream.more(&unpack()).unwrap();
    assert!(stream.is_whole());
    let Part::Contents(art) = &parts[0] else { panic!("missing patio manifest") };
    assert_eq!(art.shapes.len(), MODELS.len());
    for print in ["studio_chart", "studio_dial"] {
        assert!(art.skins.iter().any(|s| s.contains(print)), "missing {print}");
    }
    let mut seen = [[false; 2]; 4];
    for part in &parts {
        let Part::Level { shape, level, mesh } = part else { continue };
        let (name, anchor) = MODELS[*shape];
        assert_eq!(art.shapes[*shape].name, name);
        assert!(!std::mem::replace(&mut seen[*shape][*level], true));
        assert!(!mesh.order.is_empty());
        let overlaps = mesh.coplanar_overlaps();
        assert!(overlaps.is_empty(), "{name} level {level} overlaps at {:?}", overlaps.first());
        let vertices = points(mesh);
        let low = vertices.iter().copied().reduce(Vec3::min).unwrap();
        let high = vertices.iter().copied().reduce(Vec3::max).unwrap();
        println!("{name} level {level}, {} triangles, {low:?} .. {high:?}", mesh.order.len() / 3);
        assert!(low.y.abs() < 0.0005, "{name} misses the ground by {} m", low.y);
        check_feet(name, &vertices);
        if name == "deck_planters" {
            for side in [-1., 1.] {
                let mut bottom = f32::INFINITY;
                for p in vertices.iter().filter(|p| p.x * side > 0.) {
                    bottom = bottom.min(p.y);
                    assert!((p.x * side - 1.97).abs() <= 0.259 && p.z.abs() <= 0.205 && p.y <= 0.77);
                    assert!((p.x * side) > 1.6, "stair opening blocked at {p:?}");
                    assert!(p.z + anchor.z < -6.529, "touches the railing at {p:?}");
                }
                assert!(bottom.abs() < 0.0005);
            }
        } else {
            let (middle, size) = COLLIDERS[if *shape == 3 { 2 } else { *shape }];
            assert!(middle.distance(anchor + Vec3::Y * size.y * 0.5) < 1e-5);
            let extra = high.max(-low) - Vec3::new(size.x * 0.5, size.y, size.z * 0.5);
            if name == "chart_table" {
                // Chart table collider top matches the flat wooden tabletop (`0.680 m`) so
                // placed eyepieces rest flush on the wood while lamp/thermos rise to `0.925 m`.
                assert!(
                    extra.x.max(extra.z) < 0.0005,
                    "{name} escapes X/Z footprint by ({}, {})",
                    extra.x,
                    extra.z
                );
                assert!(
                    (size.y - TABLETOP_HEIGHT).abs() < 1e-5,
                    "{name} collider height must match wood tabletop"
                );
                assert!(
                    (0.913..=0.926).contains(&high.y),
                    "{name} lamp/thermos height unexpected: {}",
                    high.y
                );
                if *level == 0 {
                    tabletop(mesh, &vertices);
                }
            } else {
                assert!(extra.x.max(extra.y).max(extra.z) < 0.0005, "{name} escapes box by {extra:?}");
                assert!(high.y > size.y - 0.012, "{name} too short");
            }
        }
    }
    assert_eq!(seen, [[true; 2]; 4]);
}

#[test]
fn clear_mount_footprints_walks_stones_and_architecture() {
    let solids = yard::layout();
    let mut boxes = COLLIDERS.to_vec();
    for side in [-1., 1.] {
        boxes.push((PLANTERS + Vec3::new(side * 1.97, 0.385, 0.), Vec3::new(0.518, 0.77, 0.41)));
    }
    for (center, size) in boxes {
        let low = center - size * 0.5;
        let high = center + size * 0.5;
        let gap = |x0: f32, x1: f32, z0: f32, z1: f32| {
            Vec3::new((low.x - x1).max(x0 - high.x).max(0.), 0., (low.z - z1).max(z0 - high.z).max(0.))
                .length()
        };
        let zone = gap(-1.6, 1.6, -1.4, 1.6);
        let radius = gap(0., 0., 0., 0.);
        // Rectangles enclosing the walks in plays.rs, including the
        // westernmost tripod approach and the grass set-down to the east.
        let walk = gap(-1., 0., -10., -0.7).min(gap(-1.1, 4.5, -0.7, 1.8)).min(gap(3.6, 7.4, -0.7, 2.5));
        println!("{center:?} zone {zone:.5}, radius {radius:.5}, walk >= {walk:.5}");
        for mount in [items::PART_DOB_BASE, items::PART_TRIPOD] {
            let extent = items::spec(mount).size.x * 0.5;
            assert!(zone > extent && radius > 1.6 + extent);
        }
        assert!(walk > 0.35);
        let mut supported = false;
        let mut nearest_stone = f32::INFINITY;
        for other in &solids {
            let half = (other.turn.right().abs() * other.size.x
                + other.turn.up().abs() * other.size.y
                + other.turn.forward().abs() * other.size.z)
                * 0.5;
            let min = other.middle - half;
            let max = other.middle + half;
            if (min.y + 0.012).abs() < 1e-5 && (max.y - 0.02).abs() < 1e-5 {
                nearest_stone = nearest_stone.min(gap(min.x, max.x, min.z, max.z));
            }
            if gap(min.x, max.x, min.z, max.z) < 1e-5 {
                assert!(max.y <= low.y + 1e-5 || min.y >= high.y - 1e-5, "touches {:?}", other.middle);
                supported |= (max.y - low.y).abs() < 1e-5
                    && low.x >= min.x
                    && high.x <= max.x
                    && low.z >= min.z
                    && high.z <= max.z;
            }
        }
        println!("stone gap {nearest_stone:.5}");
        assert!(nearest_stone.is_finite() && nearest_stone > 0.35, "check paving at {center:?}");
        assert!(supported, "no support for {center:?}");
    }
}

fn scene() -> Scene {
    Scene::empty(Eye { at: Vec3::new(0.8, 1.65, -0.6).wide(), turn: Quat::NONE, field_of_view: 1. })
}

#[test]
fn streamed_furniture_and_lamp_follow_the_eye() {
    let mut load = |_: &Packed| unreachable!();
    let mut models = Models::finished(&mut load);
    let mut props = PatioProps::default();
    props.load(&mut models);
    let mut view = scene();
    props.draw(&mut view, 0., true, true);
    assert!(view.bodies.is_empty() && view.lights.is_empty());
    let pack = models.pack("patio_props");
    for chunk in unpack().chunks(65536) {
        pack.more(chunk).unwrap();
    }
    let mut card = NoCard::default();
    while pack.take_one(&mut card).unwrap() {}
    assert!(pack.is_whole());
    for on in [true, false] {
        let mut view = scene();
        props.draw(&mut view, 1., true, on);
        assert_eq!(view.bodies.len(), 4);
        for (body, (name, anchor)) in view.bodies.iter().zip(MODELS) {
            assert_eq!(body.turn, IMPORT);
            assert_eq!(body.at, anchor - view.eye.at.narrow());
            assert_eq!(Some(body.mesh), pack.mesh(name, body.at.length()));
        }
        assert_eq!(view.lights.len(), usize::from(on));
        if on {
            let lamp = view.lights[0];
            assert!(!lamp.shadows);
            assert_eq!((lamp.strength, lamp.reach, lamp.cone), (0.9, 1.4, 55. * DEG));
            assert_eq!(lamp.color, Vec3::new(1., 0.04, 0.015));
            assert_eq!(lamp.way, -Vec3::Y);
            assert!(lamp.at.distance(view.bodies[1].at + Vec3::new(0.012, 0.827, 0.)) < 1e-6);
        }
    }
}

#[test]
fn dusk_insects_are_repeatable_and_fade_on_the_simulation_clock() {
    let mut props = PatioProps::default();
    let mut draw = |seconds, lit| {
        let mut view = scene();
        props.draw(&mut view, seconds, lit, false);
        view.puffs
    };
    let lit = draw(10., true);
    assert_eq!(lit.len(), 9);
    let transition = draw(10.4, false);
    assert_eq!(transition.len(), 14);
    let dark = draw(11., false);
    assert_eq!(dark.len(), 5);
    for p in &dark {
        assert_eq!(p.kind, PuffKind::Point);
        assert!((0.5..1.1).contains(&(p.at.y + 1.65)));
    }
    let again = draw(10., true);
    for (a, b) in lit.iter().zip(again) {
        assert_eq!((a.at, a.glow, a.size), (b.at, b.glow, b.size));
    }
    for (a, b) in transition.iter().zip(draw(10.4, true)) {
        assert_eq!(a.at, b.at);
        assert!((a.glow - b.glow * 0.5).abs() < 1e-5);
    }
}

#[test]
#[ignore = "requires Blender 5.2.6 and uv, run explicitly to rebuild all four meshes"]
fn blender_rebuild_matches_checked_in_bytes() {
    let status = Command::new("taskset")
        .args(["-c", "0-3", "uv", "run", "tools/patio_props.py", "--check"])
        .status()
        .unwrap();
    assert!(status.success(), "rebuild patio_props.pack with the pinned Blender and Pillow versions");
}
