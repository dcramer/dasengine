//! Check the kit at the finest detail the game receives, after pack quantization.
use das_asset::{FIRST_SKIN, POINT_BYTES, Paint, Size, put_point};
use das_math::{Quat, Vec3};
use das_render::{Card, MeshId, Pack, Packed, SkinNumber};
use std::{collections::BTreeMap, f32::consts::TAU, io::Read};
use telescope_shared::items;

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

    // Metres in each packed frame. The tripod stands on Y=0.
    let bounds = [
        ("tripod", [-0.396, 0., -0.239], [0.396, 0.920, 0.454]),
        ("eq_head", [-0.087, 0., -0.103], [0.087, 0.248, 0.098]),
        ("eq_ra", [-0.070, -0.330, -0.281], [0.048, 0.087, 0.082]),
        ("eq_saddle", [-0.042, 0.033, 0.018], [0.079, 0.126, 0.118]),
        ("cw5", [-0.0725, -0.024, -0.0725], [0.119, 0.024, 0.0725]),
        ("larkspur80", [-0.073, -0.083, -0.344], [0.093, 0.056, 0.437]),
    ];
    assert_eq!(pack.names(), bounds.map(|(name, _, _)| name));
    let finest = |name: &str| &kit.meshes[pack.mesh(name, 0.).unwrap().0 as usize];
    for (name, min, max) in bounds {
        let mesh = finest(name);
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
        }
    }

    // Also turn half a facet past alignment on both 48-sided bearings.
    for (ra, dec) in [(0., 0.), (60., 45.), (-63.75, -48.75)] {
        check_assembly(finest, ra, dec);
    }
}

// Half a quantization step on the longest dimension is 7 µm.
const EPS: f32 = 0.000_010;

fn rim(points: &[Vec3], centre: Vec3, axis: Vec3, spoke: Vec3, sides: usize) {
    for i in 0..sides {
        let at = centre + Quat::around(axis, TAU * i as f32 / sides as f32).turn(spoke);
        assert!(points.iter().any(|p| p.distance(at) < EPS), "missing rim vertex at {at:?}");
    }
}

// Test the actual contact patch. The bolt heads under the tube extend below the dovetail.
fn surface(mesh: &Packed, points: &[Vec3], at: Vec3, normal: Vec3) {
    let covers = mesh.order.as_chunks::<3>().0.iter().any(|triangle| {
        let [a, b, c] = triangle.map(|i| points[i as usize] - at);
        (b - a).cross(c - a).dot(normal) > 0.
            && [a, b, c].iter().all(|p| p.dot(normal).abs() < EPS)
            && [(a, b), (b, c), (c, a)].iter().all(|&(p, q)| p.cross(q).dot(normal) >= -EPS * p.distance(q))
    });
    assert!(covers, "missing contact face at {at:?} facing {normal:?}");
}

fn check_assembly<'a>(mesh: impl Fn(&str) -> &'a Packed, ra_deg: f32, dec_deg: f32) {
    // eq_head starts at the tripod flange. eq_ra and eq_saddle both start at CROSS
    // in the head's axes, 121 mm along RA from the latitude pivot at (0,153,0) mm.
    // RA = (0,sin 40°,-cos 40°), DEC = (0,cos 40°,sin 40°) before the RA turn.
    let flange = Vec3::Y * items::TRIPOD_TOP_HEIGHT;
    let cross = flange + items::eq_cross();
    assert!(cross.distance(Vec3::new(0., 1.150_777_3, -0.092_691_38)) < EPS);
    let polar = items::eq_ra_axis();
    let ra = Quat::around(polar, ra_deg.to_radians());
    let dec = Quat::around(items::eq_dec_axis(), dec_deg.to_radians());
    let axis = ra.turn(items::eq_dec_axis());
    let park = items::eq_park_turn();
    let orbit = |offset| cross + ra.turn(offset - items::eq_cross());

    let mut rig = Packed::default();
    let mut place = |name, origin: Vec3, turn: Quat| {
        let part = mesh(name);
        let base = (rig.points.len() / POINT_BYTES) as u32;
        rig.order.extend(part.order.iter().map(|i| base + i));
        let points: Vec<_> = part
            .points
            .as_chunks::<POINT_BYTES>()
            .0
            .iter()
            .map(|p| origin + turn.turn(position(p)))
            .collect();
        // The overlap check uses positions and winding only.
        for &p in &points {
            put_point(&mut rig.points, p, Vec3::ZERO, [0.; 2], &Paint::default());
        }
        points
    };
    place("tripod", Vec3::ZERO, Quat::NONE);
    let head = place("eq_head", flange, Quat::NONE);
    let casting = place("eq_ra", cross, ra);
    let saddle = place("eq_saddle", cross, ra * dec);
    let weight = place("cw5", orbit(items::eq_cw5_offset()), ra * park);
    let tube = place("larkspur80", orbit(items::eq_saddle_offset()), ra * dec * park);
    let overlaps = rig.coplanar_overlaps();
    assert!(overlaps.is_empty(), "RA {ra_deg}°, DEC {dec_deg}°: {:?}", overlaps.first());

    // Both sides meet at RA +102 mm and DEC +78 mm. Only the casting caps the DEC joint.
    let seat = cross - polar * 0.019;
    rim(&head, seat, polar, Vec3::X * 0.038, 48);
    surface(mesh("eq_head"), &head, seat, polar);
    surface(mesh("eq_ra"), &casting, seat, -polar);
    let collar = cross + axis * 0.078;
    rim(&casting, collar, axis, ra.right() * 0.042, 48);
    rim(&saddle, collar, axis, (ra * dec).right() * 0.0418, 48);
    for i in 0..48 {
        let angle = TAU * i as f32 / 48.;
        let bearing_edge = seat + Quat::around(polar, angle).right() * 0.038;
        let collar_edge = collar + Quat::around(axis, angle).turn((ra * dec).right()) * 0.0418;
        surface(mesh("eq_ra"), &casting, bearing_edge, -polar);
        surface(mesh("eq_ra"), &casting, collar_edge, axis);
    }

    // The 18 mm shaft and 20 mm bore share one line through CROSS (zero radial offset).
    for end in [-0.086, -0.406] {
        rim(&casting, cross + axis * end, axis, ra.right() * 0.009, 48);
    }
    for end in [-0.250 - 0.022, -0.250 + 0.022] {
        rim(&weight, cross + axis * end, axis, ra.right() * 0.010, 64);
    }

    // Opposite faces must contact across the bed, 184 - 80 = 104 mm above CROSS.
    for x in [-0.018, 0.018] {
        for z in [-0.050, 0.050] {
            let at = cross + (ra * dec * park).turn(Vec3::new(x, 0.104, z));
            surface(mesh("eq_saddle"), &saddle, at, axis);
            surface(mesh("larkspur80"), &tube, at, -axis);
        }
    }
}
