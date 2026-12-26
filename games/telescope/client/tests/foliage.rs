//! Decode through the same incremental Pack API as the browser, then check
//! the complete geometry of the copies that the game actually submits.
#[path = "../src/foliage.rs"]
mod foliage;

use das_asset::{POINT_BYTES, Size};
use das_client::Models;
use das_math::{Quat, Vec3, atan2, sin};
use das_render::{Card, Copies, Eye, MeshId, Packed, Scene, SkinNumber};
use foliage::Foliage;
use std::{io::Read, sync::Arc};
use telescope_shared::BEARING;

const FILE: &[u8] = include_bytes!("../assets/foliage.pack");
const NAMES: [&str; 8] =
    ["oak_tall", "maple_wide", "pine_spruce", "pine_slim", "bush_a", "bush_b", "grass_short", "grass_lush"];

#[derive(Default)]
struct Meshes {
    skins: usize,
    meshes: Vec<Packed>,
}

impl Card for Meshes {
    fn add_skin(&mut self, _: bool) -> Result<SkinNumber, String> {
        let number = SkinNumber::new(self.skins);
        self.skins += 1;
        Ok(number)
    }

    fn fill_skin(&mut self, _: (SkinNumber, bool), _: usize, size: &Size) {
        assert!(!size.color.is_empty() && !size.slope.is_empty());
    }

    fn add_packed(&mut self, mesh: &Packed) -> MeshId {
        let id = MeshId(self.meshes.len() as u32);
        self.meshes.push(mesh.clone());
        id
    }
}

fn garden() -> (Meshes, Copies) {
    let mut garden = Foliage::default();
    let mut load = |_: &Packed| unreachable!();
    let mut models = Models::finished(&mut load);
    garden.load(&mut models);
    let eye = Eye { at: BEARING.wide(), turn: Quat::NONE, field_of_view: 1. };
    let mut scene = Scene::empty(eye);
    garden.draw(&mut scene);
    assert!(scene.copies.is_empty());

    let pack = models.pack("foliage");
    let mut bytes = Vec::new();
    flate2::read::GzDecoder::new(FILE).read_to_end(&mut bytes).unwrap();
    pack.more(&bytes).unwrap();
    let mut card = Meshes::default();
    assert!(pack.take_one(&mut card).unwrap());
    garden.draw(&mut scene);
    while pack.take_one(&mut card).unwrap() {}
    assert!(pack.is_whole());
    assert_eq!(pack.names(), NAMES);
    scene.copies.clear();
    garden.draw(&mut scene);
    let copies = scene.copies.pop().unwrap();
    assert_eq!(copies.at, -BEARING);
    assert_eq!(copies.turn, Quat::NONE);
    assert_eq!(copies.kinds.len(), NAMES.len());
    for (name, kind) in NAMES.iter().zip(copies.kinds.iter()) {
        assert_eq!(kind.sways, 0.15);
        assert_eq!(Some(kind.levels[0].0), pack.mesh(name, 0.));
    }
    garden.draw(&mut scene);
    assert!(Arc::ptr_eq(&scene.copies[0].list, &copies.list));
    assert!(Arc::ptr_eq(&scene.copies[0].kinds, &copies.kinds));
    (card, copies)
}

fn position(point: &[u8; POINT_BYTES]) -> Vec3 {
    Vec3::from_array(std::array::from_fn(|k| f32::from_le_bytes(point[4 * k..4 * k + 4].try_into().unwrap())))
}

#[test]
fn eight_textured_wind_weighted_meshes() {
    assert!(FILE.len() < 4_000_000);
    let (card, copies) = garden();
    assert!(card.skins > 0);
    for (i, kind) in copies.kinds.iter().enumerate() {
        let (id, _) = kind.levels[0];
        let mesh = &card.meshes[id.0 as usize];
        let triangles = mesh.order.len() / 3;
        assert!(mesh.coplanar_overlaps().is_empty(), "separate overlapping faces in {}", NAMES[i]);
        println!("{} {triangles} triangles", NAMES[i]);
        let points = mesh.points.as_chunks::<POINT_BYTES>().0;
        assert!(points.iter().all(|p| p[31] >= das_asset::FIRST_SKIN));
        assert!(points.iter().any(|p| p[36] == 0));
        assert!(points.iter().any(|p| p[36] > 0));
        assert!(mesh.order.iter().all(|&idx| (idx as usize) < points.len()));
        if matches!(i, 0 | 1 | 4 | 5) {
            // Both leaf layers may occupy one atlas. Count the masked
            // triangles on every fork, including both sides of each card.
            let masked = mesh
                .order
                .as_chunks::<3>()
                .0
                .iter()
                .filter(|face| {
                    face.iter().all(|&index| points[index as usize][27] == das_asset::extra::HOLES)
                })
                .count();
            let (heads, flat) = if i < 2 { (18, 3) } else { (8, 5) };
            assert_eq!(masked, heads * 3 * (flat * 4 + 2 * 8));
        }
        if i == 6 {
            let turf = points.iter().map(position);
            assert!(mesh.has_holes());
            assert!(turf.clone().all(|p| p.y <= 0.06));
            assert!(turf.filter(|p| p.y < 0. && p.length() > 0.12).count() >= 8);
        }
        match i {
            0..=3 => assert!((1500..=3000).contains(&triangles)),
            4..=5 => assert!((500..=2200).contains(&triangles)),
            _ => {
                assert_eq!(triangles, if i == 6 { 80 } else { 88 });
                assert!(!kind.casts && kind.levels.last().unwrap().1 <= 13.);
            }
        }
    }
}

// A vertical cylinder contains even triangles crossing the edge of an
// exclusion zone, which checking just their vertices could miss.
fn clear_ground(at: Vec3, radius: f32) {
    let avoids = |x: f32, z: f32, w: f32, d: f32| {
        assert!(
            (at.x - x).abs() > w + radius || (at.z - z).abs() > d + radius,
            "plant at {at:?} reaches ({x}, {z})"
        );
    };
    avoids(0., 0., 2.35, 2.35);
    avoids(8.6, -0.7, 2.95, 2.88);
    avoids(-0.8, -12.3, 7.55, 6.1);
    avoids(-1.0, -6.225, 1.65, 0.22);
    avoids(-5.24, -0.91, 0.72, 0.72);
    avoids(-10.54, -6.18, 0.68, 1.68);
    avoids(-2.94, -5.87, 0.16, 0.14);
    for (x, z, radius) in [(-3.48, -6.02, 0.209), (0.98, -5.96, 0.251), (3.71, -6.04, 0.18)] {
        avoids(x, z, radius, radius);
    }
    for (x, z) in [(3.37, -0.733572), (4.11, -0.715624), (4.85, -0.735311), (5.59, -0.68202)] {
        avoids(x, z, 0.357, 0.499);
    }
    for i in 0..5 {
        avoids(-0.16 * i as f32, -2.74 - 0.735 * i as f32, 0.488, 0.335);
    }
}

// Project the pitched, 18 cm thick boards in yard_models.py onto the
// ground. Excluding the footprint at every height covers the walls too.
fn clear_neighbour_roofs(at: Vec3, radius: f32) {
    let eave = 1.88 + 2.085 * das_math::cos(0.37) + 0.09 * sin(0.37);
    for (x, z, w, d) in [(-17., 6., eave, 4.5), (22., -1., eave, 4.5), (7., 19., 4.5, eave)] {
        assert!(
            (at.x - x).abs() > w + radius || (at.z - z).abs() > d + radius,
            "tree at {at:?} with radius {radius} reaches neighbour roof at ({x}, {z})"
        );
    }
}

fn clear_sky(at: Vec3, radius: f32, high: f32) {
    let horizontal = (at - BEARING).along_plane(Vec3::Y);
    let distance = horizontal.length();
    let azimuth = atan2(horizontal.x, -horizontal.z).to_degrees().rem_euclid(360.);
    let gap = (azimuth - 215.).abs() - 10.;
    let highest = atan2(high - BEARING.y, distance - radius).to_degrees();
    assert!(
        highest < 10. || (gap > 0. && distance * sin(gap.min(90.).to_radians()) > radius),
        "plant at {at:?} blocks lunar window"
    );
    let mast = Vec3::new(-250., 62., 560.) - BEARING;
    let ray = mast.along_plane(Vec3::Y);
    let direction = ray.direction().unwrap();
    let along = horizontal.dot(direction);
    let across = horizontal.cross(direction).length();
    assert!(
        along + radius < 0. || across > radius || high < BEARING.y + (along - radius) * mast.y / ray.length(),
        "plant at {at:?} blocks mast"
    );
}

#[test]
fn both_rings_and_lawn_leave_the_paving_and_sky_clear() {
    let (card, copies) = garden();
    let mut counts = [0; 8];
    let mut rings = [0; 2];
    let mut paths = [0; 2];
    let mut southern_edge = 0;
    for copy in copies.list.iter() {
        let i = usize::from(copy.kind());
        counts[i] += 1;
        assert!(copy.at.length() <= copies.reach);
        if i < 4 {
            match copy.at.length() {
                14.0..=26.0 => rings[0] += 1,
                28.0..=42.0 => rings[1] += 1,
                _ => panic!("tree outside both rings at {:?}", copy.at),
            }
        } else if i >= 6 {
            assert!((0.60..=1.35).contains(&copy.size));
            assert!(copy.at.x.abs() <= 12.3 && (-10.75..=13.8).contains(&copy.at.z));
            if copy.at.z > 13.2 && i == 7 {
                southern_edge += 1;
            }
            if (3.1..5.78).contains(&copy.at.x) && (copy.at.z + 0.7).abs() < 0.9 {
                paths[0] += 1;
            }
            if (-6.18..-2.4).contains(&copy.at.z) && (copy.at.x + 0.2).abs() < 1. {
                paths[1] += 1;
            }
        }
        let turn = copy.turn();
        let mut radius = 0_f32;
        let mut high = 0_f32;
        for &(mesh, _) in &copies.kinds[i].levels {
            for point in card.meshes[mesh.0 as usize].points.as_chunks::<POINT_BYTES>().0 {
                let local = turn.turn(position(point) * copy.size);
                radius = radius.max(local.along_plane(Vec3::Y).length());
                high = high.max(copy.at.y + local.y);
            }
        }
        // Trees get the shader's maximum possible displacement, even
        // in a storm. The default breeze bends grass tips by at most 42%.
        let sway = copy.size
            * match i {
                0..=3 => 0.16,
                4..=5 => 0.014,
                _ => 0.006,
            };
        if i < 4 {
            clear_neighbour_roofs(copy.at, radius + sway);
        } else if i >= 6 {
            assert!(copy.at.z + radius + sway < 13.95);
            assert!(copy.at.z - radius - sway > -10.85);
            assert!(copy.at.x.abs() + radius + sway < 12.45);
        }
        clear_ground(copy.at, radius + sway);
        clear_sky(copy.at, radius + sway, high + sway);
    }
    let blades = counts[6] * 20 + counts[7] * 22;
    println!("{counts:?} instances, {rings:?} trees by ring, {blades} blades");
    assert!(southern_edge > 20, "only {southern_edge} lush patches at the south fence");
    assert!(counts.iter().all(|&n| n > 0));
    assert!(paths.iter().all(|&n| n >= 40), "tufts beside the two paths {paths:?}");
    assert_eq!(copies.list, garden().1.list);
    assert!(rings.iter().all(|&n| n >= 18));
    assert!((45..=55).contains(&(rings[0] + rings[1])));
    assert!((4500..=6000).contains(&copies.list.len()));
    assert!((2500..=4500).contains(&(counts[6] + counts[7])));
    assert!((60000..=100000).contains(&blades));
}

// Sample equal areas of open turf, away from the deliberately dense borders.
// Compare quartiles so one stray gap or tuft can't disguise uniform spacing.
#[test]
fn southern_lawn_has_sweeps_of_dense_and_sparse_grass() {
    let (_, copies) = garden();
    let mut patches = [0; 24];
    for plant in copies.list.iter().filter(|plant| plant.kind() >= 6) {
        let at = plant.at;
        if (-8.0..8.0).contains(&at.x) && (4.0..10.0).contains(&at.z) {
            let col = ((at.x + 8.) / 2.) as usize;
            let row = ((at.z - 4.) / 2.) as usize;
            patches[row * 8 + col] += 1;
        }
    }
    patches.sort_unstable();
    println!("tufts per four square metres {patches:?}");
    assert!(patches[18] * 2 > patches[6] * 3, "too even across the lawn: {patches:?}");
}
