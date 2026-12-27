//! Exercise the same stream and draw path that will be used by the client.
#[path = "../src/house_props.rs"]
mod house_props;

use das_asset::{Arriving, FIRST_SKIN, POINT_BYTES, Part, Size};
use das_client::Models;
use das_math::{Quat, Vec3};
use das_render::{Card, Eye, MeshId, Packed, Scene, SkinNumber, named};
use house_props::{HouseProps, room_colliders};
use std::io::Read;
use telescope_shared::{STAND_EYES, gear::IMPORT, house_state::PLAYER_SPAWN};

const FILE: &[u8] = include_bytes!("../assets/house_props.pack");
const ROOMS: [(&str, [f32; 4]); 5] = [
    ("living", [-7.84, 1.14, -13.94, -10.16]),
    ("kitchen", [1.26, 6.24, -13.94, -10.16]),
    ("bedroom", [-7.84, -2.26, -17.84, -14.06]),
    ("bathroom", [-2.14, 0.74, -17.84, -14.06]),
    ("den", [0.86, 6.24, -17.84, -14.06]),
];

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

// Test whole triangle bounds and collision volumes against the full width
// of each opening, including the approach and the inward door swings.
fn passages(low: Vec3, high: Vec3) {
    let clear = |x0, x1, z0, z1| {
        assert!(
            high.x < x0 || low.x > x1 || high.z < z0 || low.z > z1,
            "{low:?}..{high:?} obstructs x={x0}..{x1} z={z0}..{z1}"
        );
    };
    let Vec3 { x, z, .. } = PLAYER_SPAWN;
    clear(x - 0.35, x + 0.35, z - 0.35, z + 0.35);
    clear(-1.85, -0.15, -12.35, -10.);
    clear(-3.65, -2.55, -15.4, -11.65);
    clear(-1.15, -0.05, -15.4, -11.65);
    clear(1.55, 2.65, -15.4, -11.65);
    // Continuous cross passage from the bedroom approach into the kitchen.
    clear(-3.65, 2.65, -12.5, -11.65);
}

fn inside(p: Vec3, [x0, x1, z0, z1]: [f32; 4]) -> bool {
    (x0..=x1).contains(&p.x) && (z0..=z1).contains(&p.z) && (0.355..=3.08).contains(&p.y)
}

#[test]
fn obstacles_leave_the_spawn_and_all_four_doorways_open() {
    let solids = room_colliders();
    for solid in &solids {
        assert_eq!(solid.turn, Quat::NONE);
        let low = solid.middle - solid.size * 0.5;
        let high = solid.middle + solid.size * 0.5;
        assert!(ROOMS.iter().any(|&(_, bounds)| inside(low, bounds) && inside(high, bounds)));
        passages(low, high);
    }
    for (x, z) in [
        (-5.6, -13.38),
        (-7., -11.05),
        (-5.6, -12.2),
        (2.9, -10.48),
        (5.93, -12.16),
        (3.7, -12.5),
        (5.88, -13.47),
        (-0.7, -17.44),
        (-1.88, -15.6),
        (0.28, -15.9),
        (5.4, -14.95),
        (1.04, -16.6),
    ] {
        assert!(
            solids.iter().any(|s| {
                (x - s.middle.x).abs() < s.size.x * 0.5 && (z - s.middle.z).abs() < s.size.z * 0.5
            }),
            "missing furniture collision at {x}, {z}"
        );
    }
}

#[test]
fn room_batches_include_the_scanned_materials() {
    // Read just the manifest. The importer can atlas several small
    // textures together, retaining their original names in the skin.
    let mut header = Vec::new();
    flate2::read::GzDecoder::new(FILE).take(65536).read_to_end(&mut header).unwrap();
    let parts = Arriving::default().more(&header).unwrap();
    let Part::Contents(contents) = &parts[0] else { panic!("missing house manifest") };
    for material in [
        "living sofa_02",
        "living throw_pillows_01",
        "living modern_arm_chair_01_pillow",
        "living modern_coffee_table_01",
        "living potted_plant_01_leaves",
        "living binoculars",
        "living moon_rock_03",
        "kitchen stone_counter",
        "kitchen potted_plant_04",
        "bedroom alarm_clock_01",
        "bedroom throw_pillows_01",
        "bedroom potted_plant_02_leaves",
        "bathroom stone_counter",
        "bathroom rubber_duck_toy",
        "den mid_century_lounge_chair",
        "den desk_lamp_arm_01",
        "den book_encyclopedia_set_01_cover",
        "den potted_plant_02_leaves",
        "frames walnut",
    ] {
        assert!(
            contents.skins.iter().flat_map(|name| name.split(" + ")).any(|skin| skin == material),
            "missing {material}"
        );
    }
}

#[test]
fn streamed_rooms_and_prints_fit_the_walkable_house() {
    assert!(FILE.len() < 10_000_000);
    let mut load = |_: &Packed| unreachable!();
    let mut models = Models::finished(&mut load);
    let mut props = HouseProps::default();
    props.load(&mut models);
    let eye = Eye { at: (PLAYER_SPAWN + Vec3::Y * STAND_EYES).wide(), turn: Quat::NONE, field_of_view: 1. };
    let mut scene = Scene::empty(eye);
    props.draw(&mut scene);
    assert!(scene.bodies.is_empty());

    let pack = models.pack("house_props");
    let mut bytes = Vec::new();
    flate2::read::GzDecoder::new(FILE).read_to_end(&mut bytes).unwrap();
    for chunk in bytes.chunks(65536) {
        pack.more(chunk).unwrap();
    }
    let mut card = Meshes::default();
    while pack.take_one(&mut card).unwrap() {}
    assert!(pack.is_whole());
    props.draw(&mut scene);
    let names = pack.names();
    assert_eq!(scene.bodies.len(), names.len());
    assert_eq!(names.len(), 12);
    let mesh = |name: &str| {
        let id = pack.mesh(name, 0.).unwrap_or_else(|| panic!("missing {name}"));
        &card.meshes[id.0 as usize]
    };
    let world = |p: &[u8; POINT_BYTES]| {
        IMPORT.turn(Vec3::from_array(std::array::from_fn(|i| {
            f32::from_le_bytes(p[i * 4..][..4].try_into().unwrap())
        })))
    };
    for (i, (name, body)) in names.iter().zip(&scene.bodies).enumerate() {
        assert_eq!(body.id, named("house_props", i as u64));
        assert_eq!(Some(body.mesh), pack.mesh(name, 0.));
        assert_eq!(body.at, -eye.at.narrow());
        assert_eq!(body.turn, IMPORT);
        assert_eq!(body.clear > 0., name == "lenses");
        let levels = pack.kind(name).unwrap().levels;
        assert_eq!(levels.len(), if name.starts_with("poster_") { 1 } else { 2 });
        for (id, _) in levels {
            let drawn = &card.meshes[id.0 as usize];
            assert!(!drawn.order.is_empty());
            assert!(drawn.coplanar_overlaps().is_empty(), "overlapping faces in {name}");
            let points = drawn.points.as_chunks::<POINT_BYTES>().0;
            for p in points.iter().map(world) {
                assert!(ROOMS.iter().any(|&(_, bounds)| inside(p, bounds)), "{name} outside house at {p:?}");
                if name == "frames" {
                    let inset = (p.x + 7.84).min(-10.16 - p.z).min(p.z + 17.84).min((p.z + 13.94).abs());
                    assert!(inset >= 0.004, "frame too close to plaster at {p:?}");
                }
            }
            if name == "kitchen" {
                let near = |at: Vec3| points.iter().map(world).any(|p| p.distance(at) < 0.006);
                for z in [-13.86, -13.08] {
                    for y in [0.968, 2.048] {
                        assert!(near(Vec3::new(5.61, y, z)), "missing fridge rim at {y}, {z}");
                    }
                    for y in [1.195, 1.476, 1.749] {
                        assert!(near(Vec3::new(5.67, y, z)), "missing shelf at {y}, {z}");
                    }
                }
                assert!(
                    points
                        .iter()
                        .any(|p| p[30] > 0 && world(p).distance(Vec3::new(5.84, 2.016, -13.47)) < 0.2)
                );
                assert!(
                    points.iter().map(world).any(|p| (p.x - 6.03).abs() < 0.0001 && p.z < -13.8 && p.y > 2.)
                );
            }
            for face in drawn.order.as_chunks::<3>().0 {
                let [a, b, c] = face.map(|i| world(&points[i as usize]));
                let (low, high) = (a.min(b).min(c), a.max(b).max(c));
                passages(low, high);
                // Leave the face and first 25 mm clear for the hinged leaf.
                if name == "kitchen" || name == "lenses" {
                    assert!(
                        high.x < 5.49
                            || low.x > 5.635
                            || high.y < 0.969
                            || low.y > 2.047
                            || high.z < -13.859
                            || low.z > -13.081,
                        "{name} obstructs the fridge opening at {low:?}..{high:?}"
                    );
                }
            }
        }
    }
    let mut yard = Scene::empty(Eye { at: Vec3::new(0., STAND_EYES, 0.).wide(), ..eye });
    props.draw(&mut yard);
    assert_eq!(yard.bodies.len(), names.len());
    for (body, name) in yard.bodies.iter().zip(&names) {
        assert_eq!(Some(body.mesh), pack.mesh(name, 10.));
    }
    for (name, bounds) in ROOMS {
        let room = mesh(name);
        let mut low = Vec3::from_array([f32::INFINITY; 3]);
        let mut high = -low;
        for p in room.points.as_chunks::<POINT_BYTES>().0.iter().map(world) {
            assert!(inside(p, bounds), "{name} crosses a wall at {p:?}");
            low = low.min(p);
            high = high.max(p);
        }
        if name == "kitchen" {
            // Check placement to the millimetre, including the stone
            // overhang, refrigerator back corner and hood chimney.
            assert!(low.distance(Vec3::new(1.75, 0.35836, -13.91)) < 0.001);
            assert!(high.distance(Vec3::new(6.238, 3.079, -10.162)) < 0.001);
        }
    }
    assert!(!mesh("lenses").order.is_empty());
    assert!(!mesh("frames").order.is_empty());
    for (name, room) in [("saturn", 0), ("mars", 4), ("europa", 0), ("luna", 2), ("titan", 1)] {
        let print = mesh(&format!("poster_{name}"));
        assert_eq!(print.order.len(), 6);
        for point in print.points.as_chunks::<POINT_BYTES>().0 {
            assert!(point[31] >= FIRST_SKIN && inside(world(point), ROOMS[room].1), "{name}");
        }
    }
}
