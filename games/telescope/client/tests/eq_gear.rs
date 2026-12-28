//! Check the kit at the finest detail the game receives, after pack quantization.
use das_asset::{FIRST_SKIN, POINT_BYTES, Paint, SKIN, Size, UV_REACH, blocks, put_point};
use das_math::{Quat, Vec3};
use das_render::{Card, MeshId, Pack, Packed, SkinNumber};
use std::{collections::BTreeMap, f32::consts::TAU, io::Read};
use telescope_shared::{gear::IMPORT, items};

const FILE: &[u8] = include_bytes!("../assets/eq_gear.pack");

const PIVOT: Vec3 = Vec3::new(0., 0.153, 0.);
const CROSS_FROM_PIVOT: Vec3 = Vec3::new(0., 0.077_777_3, -0.092_691_38);
const CLUTCH_RA: Vec3 = Vec3::new(0.054, 0.037_281_68, -0.044_430_578);

#[derive(Default)]
struct Kit {
    meshes: Vec<Packed>,
    skins: BTreeMap<SkinNumber, bool>,
    colors: BTreeMap<SkinNumber, Vec<u8>>,
}

impl Card for Kit {
    fn add_skin(&mut self, _: bool) -> Result<SkinNumber, String> {
        let id = SkinNumber::new(self.skins.len());
        self.skins.insert(id, false);
        Ok(id)
    }

    fn fill_skin(&mut self, (id, _): (SkinNumber, bool), level: usize, size: &Size) {
        assert!(!size.color.is_empty() && !size.slope.is_empty());
        if level == 0 {
            self.colors.insert(id, size.color.clone());
        }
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

fn load(file: &[u8]) -> (Pack, Kit) {
    let mut bytes = Vec::new();
    flate2::read::GzDecoder::new(file).read_to_end(&mut bytes).unwrap();
    let pack = Pack::default();
    pack.ask_all();
    pack.more(&bytes).unwrap();
    let mut kit = Kit::default();
    while pack.take_one(&mut kit).unwrap() {}
    assert!(pack.is_whole());
    (pack, kit)
}

#[test]
fn equatorial_kit() {
    assert!(FILE.len() < 2_500_000, "eq_gear.pack is {} bytes", FILE.len());
    let (pack, kit) = load(FILE);
    assert!(!kit.skins.is_empty() && kit.skins.values().all(|&filled| filled));

    // Metres in each packed frame. The tripod stands on Y=0.
    let bounds = [
        ("tripod", [-0.396, 0., -0.239], [0.396, 0.920, 0.454]),
        ("eq_head", [-0.0926, 0., -0.096], [0.0926, 0.189, 0.096]),
        ("eq_cradle", [-0.069, -0.0825, -0.1026], [0.069, 0.0947, 0.0922]),
        ("eq_ra", [-0.054, -0.330, -0.281], [0.048, 0.087, 0.082]),
        ("eq_saddle", [-0.042, 0.033, 0.018], [0.054, 0.126, 0.118]),
        ("cw5", [-0.0725, -0.024, -0.0725], [0.119, 0.024, 0.0725]),
        ("larkspur80", [-0.073, -0.083, -0.344], [0.093, 0.056, 0.390]),
        ("cw25", [-0.062, -0.017, -0.062], [0.0946, 0.017, 0.062]),
        ("cw15", [-0.052, -0.014, -0.052], [0.0846, 0.014, 0.052]),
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

        if matches!(name, "cw5" | "cw25" | "cw15") {
            let bore = positions.map(|p| p.along_plane(Vec3::Y).length()).reduce(f32::min).unwrap();
            assert!((bore - 0.010).abs() < 0.0001, "expected a 20 mm bore, radius {bore} m");
        }
    }

    assert!(items::eq_cross().distance(PIVOT + CROSS_FROM_PIVOT) < 1e-7);
    assert!(CROSS_FROM_PIVOT.distance(items::eq_ra_axis() * 0.121) < 1e-7);
    assert!(CLUTCH_RA.distance(Vec3::X * 0.054 + items::eq_ra_axis() * 0.058) < 1e-7);
    check_scale(&kit, finest("eq_head"));
    for (level, (id, _)) in pack.kind("larkspur80").unwrap().levels.iter().enumerate().skip(1) {
        let mesh = &kit.meshes[id.0 as usize];
        let overlaps = mesh.coplanar_overlaps();
        assert!(overlaps.is_empty(), "Larkspur LOD {level} overlaps at {:?}", overlaps.first());
    }
    let tube = finest("larkspur80");
    check_finders(tube);
    check_optics(tube);
    for latitude in [20., 31., 40., 55.] {
        for ra in [-60., 60.] {
            for dec in [-45., 45.] {
                check_assembly(finest, latitude, ra, dec);
            }
        }
    }
    // Both latitude stops, park and half a facet past alignment on both bearings.
    for latitude in [15., 40., 68.] {
        check_assembly(finest, latitude, 0., 0.);
    }
    check_assembly(finest, 40., -63.75, -48.75);
}

// Move out 1 µm from each nominal face for independent vertex rounding.
const LARKSPUR_VISUAL_BACK: Vec3 = Vec3::new(0., 0., 0.390_001);
const SOLAR_FILTER: Vec3 = Vec3::new(0., 0., -0.348_001);

fn check_optics(tube: &Packed) {
    let points: Vec<_> = tube.points.as_chunks::<POINT_BYTES>().0.iter().map(position).collect();
    let z = Vec3::Z;
    let seat = points.iter().map(|p| p.z).reduce(f32::max).unwrap();
    let lip = points.iter().map(|p| p.z).reduce(f32::min).unwrap();
    for (depth, radius) in [(0., 0.0166), (0.0062, 0.0165), (0.0113, 0.01615), (0.036, 0.01615)] {
        rim(&points, LARKSPUR_VISUAL_BACK - z * depth, z, Vec3::X * radius, 40);
    }
    for i in [4.5, 15.5] {
        let axis = Quat::around(z, TAU * i / 40.).right();
        rim(&points, z * 0.381 + axis * 0.034, axis, z * 0.005, 24);
    }
    // A straight barrel needs the full insertion depth clear, even at the groove.
    for p in &points {
        if p.z > 0.35401 {
            assert!(p.along_plane(z).length() > 0.016, "blocked Larkspur bore at {p:?}");
        }
    }
    let pitch = Quat::around(Vec3::X, TAU / 4.);
    let (workshop, parts) = load(include_bytes!("../assets/workshop.pack"));
    let (obs, gear) = load(include_bytes!("../assets/observatory_gear.pack"));
    let (legacy, kit) = load(include_bytes!("../assets/gear.pack"));
    for (pack, models, name, turn) in [
        (&workshop, &parts, "star_diagonal", Quat::NONE),
        (&obs, &gear, "cmos_camera", Quat::NONE),
        (&obs, &gear, "eyepiece_20", pitch),
        (&obs, &gear, "eyepiece_13", pitch),
        (&legacy, &kit, "e32", pitch * IMPORT),
        (&legacy, &kit, "e9", pitch * IMPORT),
    ] {
        let part = &models.meshes[pack.mesh(name, 0.).unwrap().0 as usize];
        let fitted: Vec<_> = part
            .points
            .as_chunks::<POINT_BYTES>()
            .0
            .iter()
            .map(|p| LARKSPUR_VISUAL_BACK + turn.turn(position(p)))
            .collect();
        let shoulder = fitted
            .iter()
            .filter(|p| p.along_plane(z).length() > 0.016)
            .map(|p| p.z)
            .reduce(f32::min)
            .unwrap();
        let gap = shoulder - seat;
        assert!((0.0..0.000005).contains(&gap), "{name} shoulder gap {} µm", gap * 1e6);
        assert!(fitted.iter().all(|p| p.z > 0.35401), "{name} bottoms out");
        for side in [-Vec3::X, Vec3::X] {
            let at = LARKSPUR_VISUAL_BACK + side * 0.017;
            surface(tube, &points, at, z);
            surface(part, &fitted, at, -z);
        }
    }

    let cell = &gear.meshes[obs.mesh("solar_filter", 0.).unwrap().0 as usize];
    let filter: Vec<_> =
        cell.points.as_chunks::<POINT_BYTES>().0.iter().map(|p| SOLAR_FILTER + position(p)).collect();
    let stop =
        filter.iter().filter(|p| p.along_plane(z).length() < 0.055).map(|p| p.z).reduce(f32::max).unwrap();
    assert!((0.0..0.000005).contains(&(lip - stop)), "solar cell must seat flush on the lip");
    // Compare each flat nylon tip with the furthest point of the actual
    // shield under it. The lower two screws straddle a facet off-centre.
    for i in 0..3 {
        let axis = Quat::around(z, TAU * i as f32 / 3.).up();
        let band = |p: &&Vec3| {
            (p.z + 0.336).abs() < 0.0021 && p.dot(axis.cross(z)).abs() < 0.0022 && p.dot(axis) > 0.054
        };
        let shield = points.iter().filter(band).map(|p| p.dot(axis)).reduce(f32::max).unwrap();
        let tip = filter.iter().filter(band).map(|p| p.dot(axis)).reduce(f32::min).unwrap();
        let gap = tip - shield;
        assert!((0.0..0.000005).contains(&gap), "solar screw {i} clearance {} µm", gap * 1e6);
    }
}

fn check_finders(tube: &Packed) {
    let roll = Quat::around(Vec3::Z, TAU / 8.);
    // The origins lie on the highest packed points of the 42 and 48 mm beds,
    // rounded outward to avoid burying a foot after vertex quantization.
    let gear: &[u8] = include_bytes!("../assets/gear.pack");
    let accessories: &[u8] = include_bytes!("../assets/accessories.pack");
    for (file, name, import, a, half_width) in [
        (gear, "finder850", IMPORT, 0.029_699_11, 0.012),
        (accessories, "red_dot", Quat::NONE, 0.033_941_72, 0.014),
    ] {
        let (pack, kit) = load(file);
        let finder = &kit.meshes[pack.mesh(name, 0.).unwrap().0 as usize];
        let seat = Vec3::new(-a, a, 0.3315);
        // Keep the finder in its packed frame. Rotating it can change which
        // of its own nearly coplanar triangles are flagged due to rounding.
        let foot: Vec<_> = finder.points.as_chunks::<POINT_BYTES>().0.iter().map(position).collect();
        let mut rig = finder.clone();
        rig.order.extend(tube.order.iter().map(|i| foot.len() as u32 + i));
        let mut housing = Vec::new();
        let to_finder = (roll * import).inverse();
        for point in tube.points.as_chunks::<POINT_BYTES>().0 {
            let p = to_finder.turn(position(point) - seat);
            housing.push(p);
            put_point(&mut rig.points, p, Vec3::ZERO, [0.; 2], &Paint::default());
        }

        let sole = foot.iter().map(|p| p.y).reduce(f32::min).unwrap();
        let bed = housing
            .iter()
            .filter(|p| p.z.abs() < 0.015 && p.x.abs() < half_width + 0.000_030 && p.y.abs() < EPS)
            .map(|p| p.y)
            .reduce(f32::max)
            .expect("missing dovetail bed");
        let gap = sole - bed;
        println!("{name} sole above highest bed vertex: {} µm", gap * 1e6);
        assert!((0.0..EPS).contains(&gap), "{name} must sit flush without penetrating the bed");

        // Probe both ends of each bearing strip and the opposing sloping
        // flanks, including the 20 µm sliding clearance on each side.
        for side in [-Vec3::X, Vec3::X] {
            for z in [-0.013, 0.013] {
                let corner = side * half_width + Vec3::Z * z;
                let contact = corner - side * 0.002;
                surface(tube, &housing, contact, Vec3::Y);
                surface(finder, &foot, contact, -Vec3::Y);
                let flank = corner - side * 0.0015 + Vec3::Y * 0.003;
                let normal = side + Vec3::Y * 0.5;
                surface(finder, &foot, flank, normal);
                surface(tube, &housing, flank + side * 0.000_020, -normal);
            }
        }
        // finder850 has internal overlaps. Fitting must introduce none.
        assert_eq!(rig.coplanar_overlaps(), finder.coplanar_overlaps(), "{name} on Larkspur 80");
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

// Sample the actual BC7 texture along the radial edges of the 72-sided
// scales. At 26 mm only the ten-degree marks should be silver.
fn check_scale(kit: &Kit, head: &Packed) {
    let points = head.points.as_chunks::<POINT_BYTES>().0;
    for side in [-Vec3::X, Vec3::X] {
        let centre = PIVOT + side * 0.060;
        for degree in (0..=70).step_by(5) {
            let ray = Quat::around(Vec3::X, (degree as f32 - 40.).to_radians()).turn(-Vec3::Y);
            let (inner, outer) = head
                .order
                .as_chunks::<3>()
                .0
                .iter()
                .find_map(|tri| {
                    let vertices = tri.map(|i| &points[i as usize]);
                    let at = |radius| {
                        vertices.into_iter().find(|p| position(p).distance(centre + ray * radius) < EPS)
                    };
                    Some((at(0.018)?, at(0.035)?))
                })
                .expect("missing latitude scale edge");
            let [x, y] = [20, 22].map(|i| {
                let uv = |p: &[u8; POINT_BYTES]| {
                    f32::from(i16::from_le_bytes([p[i], p[i + 1]])) * UV_REACH / 32767.
                };
                ((uv(inner) + (uv(outer) - uv(inner)) * (8. / 17.)) * SKIN as f32) as usize
            });
            let color = &kit.colors[&SkinNumber::new(usize::from(inner[31] - FIRST_SKIN))];
            let offset = (y / 4 * (SKIN / 4) + x / 4) * 16;
            let pixels = blocks::unpack_color(color[offset..offset + 16].try_into().unwrap());
            let green = pixels[y % 4 * 4 + x % 4][1];
            assert!(
                if degree % 10 == 0 { green > 180 } else { green < 60 },
                "scale pixel ({x},{y}) at {degree}° on {side:?} has green channel {green}"
            );
        }
    }
}

fn check_assembly<'a>(mesh: impl Fn(&str) -> &'a Packed, latitude: f32, ra_deg: f32, dec_deg: f32) {
    let flange = Vec3::Y * items::TRIPOD_TOP_HEIGHT;
    let pivot = flange + PIVOT;
    let tilt = Quat::around(Vec3::X, (latitude - 40.).to_radians());
    let cross = pivot + tilt.turn(CROSS_FROM_PIVOT);
    if latitude == 40. {
        assert!(cross.distance(Vec3::new(0., 1.150_777_3, -0.092_691_38)) < EPS);
    }
    let polar = tilt.turn(items::eq_ra_axis());
    let (sin, cos) = das_math::sin_cos(latitude.to_radians());
    assert!(polar.distance(Vec3::new(0., sin, -cos)) < 1e-6);
    let ra = tilt * Quat::around(items::eq_ra_axis(), ra_deg.to_radians());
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
    let cradle = place("eq_cradle", pivot, tilt);
    let casting = place("eq_ra", cross, ra);
    let saddle = place("eq_saddle", cross, ra * dec);
    let weight = place("cw5", orbit(items::eq_cw5_offset()), ra * park);
    let tube = place("larkspur80", orbit(items::eq_saddle_offset()), ra * dec * park);
    let overlaps = rig.coplanar_overlaps();
    assert!(
        overlaps.is_empty(),
        "latitude {latitude}°, RA {ra_deg}°, DEC {dec_deg}°: {:?}",
        overlaps.first()
    );

    // Both needle tips ride 0.8 mm clear of the stationary discs.
    for side in [-Vec3::X, Vec3::X] {
        let mark = pivot + side * 0.060 + tilt.turn(-Vec3::Y * 0.022);
        surface(mesh("eq_head"), &head, mark, side);
        let underside = pivot + side * 0.0608 + tilt.turn(-Vec3::Y * 0.015);
        surface(mesh("eq_cradle"), &cradle, underside, -side);
        // The sharp tip lies on the edge of the 0.18 mm bevel.
        let tip = mark + side * 0.00098;
        assert!(cradle.iter().any(|p| p.distance(tip) < EPS), "missing needle tip at {tip:?}");
    }
    let clutch = pivot + tilt.turn(CLUTCH_RA);
    rim(&cradle, clutch, Vec3::X, tilt.up() * 0.00615, 32);

    // Both sides meet at RA +102 mm and DEC +78 mm. Only the casting caps the DEC joint.
    let seat = cross - polar * 0.019;
    rim(&cradle, seat, polar, Vec3::X * 0.038, 48);
    surface(mesh("eq_cradle"), &cradle, seat, polar);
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
