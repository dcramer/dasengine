//! Check the kit at the finest detail the game receives, after pack quantization.
use das_asset::{FIRST_SKIN, POINT_BYTES, Size};
use das_math::{Quat, Vec3};
use das_render::{Card, MeshId, Pack, Packed, SkinNumber};
use std::{collections::BTreeMap, io::Read};

const FILE: &[u8] = include_bytes!("../assets/eq_gear.pack");

#[derive(Default)]
struct Kit {
    meshes: Vec<Packed>,
    skins: BTreeMap<SkinNumber, bool>,
}

impl Card for Kit {
    fn add_skin(&mut self, _: bool) -> Result<SkinNumber, String> {
        let id = SkinNumber::new(self.skins.len());
        self.skins.insert(id, false);
        Ok(id)
    }

    fn fill_skin(&mut self, (id, _): (SkinNumber, bool), _: usize, size: &Size) {
        assert!(!size.color.is_empty() && !size.slope.is_empty());
        *self.skins.get_mut(&id).unwrap() = true;
    }

    fn add_packed(&mut self, mesh: &Packed) -> MeshId {
        let id = MeshId(self.meshes.len() as u32);
        self.meshes.push(mesh.clone());
        id
    }
}

fn position(point: &[u8; POINT_BYTES]) -> Vec3 {
    Vec3::from_array(std::array::from_fn(|k| f32::from_le_bytes(point[4 * k..4 * k + 4].try_into().unwrap())))
}

#[test]
fn equatorial_kit() {
    assert!(FILE.len() < 2_500_000, "eq_gear.pack is {} bytes", FILE.len());
    let mut bytes = Vec::new();
    flate2::read::GzDecoder::new(FILE).read_to_end(&mut bytes).unwrap();
    let pack = Pack::default();
    pack.ask_all();
    pack.more(&bytes).unwrap();
    let mut kit = Kit::default();
    while pack.take_one(&mut kit).unwrap() {}
    assert!(pack.is_whole());
    assert!(!kit.skins.is_empty() && kit.skins.values().all(|&filled| filled));

    // Metres in the packed frame. The tripod stands on Y=0. The head's
    // shaft hangs below its mounting plane, and the weight screw faces +X.
    let bounds = [
        ("tripod", [-0.396, 0., -0.239], [0.396, 0.920, 0.454]),
        ("eq_head", [-0.087, -0.100, -0.374], [0.087, 0.357, 0.098]),
        ("cw5", [-0.0725, -0.024, -0.0725], [0.119, 0.024, 0.0725]),
        ("larkspur80", [-0.073, -0.083, -0.344], [0.093, 0.056, 0.437]),
    ];
    assert_eq!(pack.names(), bounds.map(|(name, _, _)| name));
    for (name, min, max) in bounds {
        let id = pack.mesh(name, 0.).unwrap();
        let mesh = &kit.meshes[id.0 as usize];
        let points = mesh.points.as_chunks::<POINT_BYTES>().0;
        assert!(!mesh.order.is_empty() && mesh.order.len().is_multiple_of(3));
        assert!(mesh.order.iter().all(|&index| (index as usize) < points.len()));
        assert!(points.iter().all(|p| p[31] >= FIRST_SKIN), "{name} has untextured points");
        assert!(mesh.coplanar_overlaps().is_empty(), "separate overlapping faces in {name}");
        let positions = points.iter().map(position);
        let low = positions.clone().reduce(Vec3::min).unwrap();
        let high = positions.clone().reduce(Vec3::max).unwrap();
        println!("{name}  {low:?} to {high:?} m, {} triangles", mesh.order.len() / 3);
        assert!((low - Vec3::from_array(min)).length() < 0.002, "{name} minimum {low:?}");
        assert!((high - Vec3::from_array(max)).length() < 0.002, "{name} maximum {high:?}");

        if name == "cw5" {
            let bore = positions.map(|p| p.along_plane(Vec3::Y).length()).reduce(f32::min).unwrap();
            assert!((bore - 0.010).abs() < 0.0001, "expected a 20 mm bore, radius {bore} m");
        } else if name == "eq_head" {
            let park = Quat::around(Vec3::X, 40_f32.to_radians());
            let crossing = Vec3::Y * 0.153 + park.forward() * 0.121;
            let shaft = positions.map(|p| park.inverse().turn(p - crossing));
            for end in [-0.086, -0.406] {
                let rim = shaft.clone().filter(|p| {
                    (p.y - end).abs() < 0.0001 && (p.along_plane(Vec3::Y).length() - 0.009).abs() < 0.0001
                });
                assert!(rim.count() >= 16, "missing 18 mm shaft rim at {end} m");
            }
        }
    }
}
