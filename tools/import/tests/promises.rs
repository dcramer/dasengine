//! What comes out of the importer, for models that are written here so that everything about them is known.

use das_asset::{Arriving, Bone, FIRST_SKIN, POINT_BYTES, Packed, Part, SIZES, Take, blocks};
use das_import::{import, pieces};
use das_math::{Quat, Random, Vec3};
use std::{fs, io::Read as _, path::PathBuf};

fn folder(name: &str) -> PathBuf {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    fs::create_dir_all(&folder).unwrap();
    folder
}

/// A png of one colour.
fn png(color: [u8; 3]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, 4, 4);
    encoder.set_color(png::ColorType::Rgb);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.write_header().unwrap().write_image_data(&color.repeat(16)).unwrap();
    out
}

/// A flat square of 2 by 1 metres that faces +Z, as .glb. `node` is how it is placed, as glTF says it.
fn square(node: &str, extra: &str) -> Vec<u8> {
    square_in(node, extra, [200, 40, 30])
}

fn square_in(node: &str, extra: &str, color: [u8; 3]) -> Vec<u8> {
    let mut numbers: Vec<u8> = Vec::new();
    let mut put = |list: &[f32]| list.iter().for_each(|v| numbers.extend(v.to_le_bytes()));
    put(&[-1.0, -0.5, 0.0, 1.0, -0.5, 0.0, 1.0, 0.5, 0.0, -1.0, 0.5, 0.0]);
    put(&[0.0, 0.0, 1.0].repeat(4));
    put(&[0.0, 1.0, 1.0, 1.0, 1.0, 0.0, 0.0, 0.0]);
    [0_u16, 1, 2, 0, 2, 3].iter().for_each(|i| numbers.extend(i.to_le_bytes()));
    let picture = png(color);
    let start = numbers.len();
    numbers.extend(&picture);
    let whole = numbers.len();
    let length = picture.len();
    let mut text = format!(
        r#"{{"asset":{{"version":"2.0"}},"scene":0,"scenes":[{{"nodes":[0]}}],"nodes":[{{"mesh":0,{node}}}],
        "meshes":[{{"primitives":[{{"attributes":{{"POSITION":0,"NORMAL":1,"TEXCOORD_0":2}},"indices":3,"material":0}}]}}],
        "materials":[{{"name":"paint","pbrMetallicRoughness":{{"baseColorTexture":{{"index":0}},"metallicFactor":0}}}}],
        "textures":[{{"source":0}}],"images":[{{"bufferView":4,"mimeType":"image/png"}}],
        "accessors":[{{"bufferView":0,"componentType":5126,"count":4,"type":"VEC3"}},
        {{"bufferView":1,"componentType":5126,"count":4,"type":"VEC3"}},
        {{"bufferView":2,"componentType":5126,"count":4,"type":"VEC2"}},
        {{"bufferView":3,"componentType":5123,"count":6,"type":"SCALAR"}}],
        "bufferViews":[{{"buffer":0,"byteLength":48}},{{"buffer":0,"byteOffset":48,"byteLength":48}},
        {{"buffer":0,"byteOffset":96,"byteLength":32}},{{"buffer":0,"byteOffset":128,"byteLength":12}},
        {{"buffer":0,"byteOffset":{start},"byteLength":{length}}}],
        "buffers":[{{"byteLength":{whole}}}]{extra}}}"#
    );
    while !text.len().is_multiple_of(4) {
        text.push(' ');
    }
    while !numbers.len().is_multiple_of(4) {
        numbers.push(0);
    }
    let mut file = b"glTF".to_vec();
    let word = |file: &mut Vec<u8>, value: usize| file.extend((value as u32).to_le_bytes());
    word(&mut file, 2);
    word(&mut file, 28 + text.len() + numbers.len());
    word(&mut file, text.len());
    word(&mut file, 0x4E4F_534A);
    file.extend(text.as_bytes());
    word(&mut file, numbers.len());
    word(&mut file, 0x004E_4942);
    file.extend(&numbers);
    file
}

fn read_pack(path: &str) -> Vec<Part> {
    let (bytes, mut file) = (fs::read(path).unwrap(), Vec::new());
    flate2::read::GzDecoder::new(&bytes[..]).read_to_end(&mut file).unwrap();
    let mut arriving = Arriving::default();
    let parts = arriving.more(&file).unwrap();
    assert!(arriving.is_whole());
    parts
}

fn import_one(name: &str, node: &str) -> Vec<Part> {
    let folder = folder(name);
    let (model, pack) = (folder.join("square.glb"), folder.join("out.pack").to_str().unwrap().to_owned());
    fs::write(&model, square(node, "")).unwrap();
    import(&[pack.clone(), format!("wall={}", model.display())]).unwrap();
    read_pack(&pack)
}

fn finest(parts: &[Part]) -> &Packed {
    let found = parts.iter().find_map(|part| match part {
        Part::Level { level: 0, mesh, .. } => Some(mesh),
        _ => None,
    });
    found.expect("there is a finest level")
}

fn corner(mesh: &Packed, i: usize) -> Vec3 {
    let point = &mesh.points[mesh.order[i] as usize * POINT_BYTES..];
    let part = |at: usize| f32::from_le_bytes([point[at], point[at + 1], point[at + 2], point[at + 3]]);
    Vec3::new(part(0), part(4), part(8))
}

fn facing(mesh: &Packed) -> Vec3 {
    let part = |at: usize| f32::from(i16::from_le_bytes([mesh.points[at], mesh.points[at + 1]])) / 32_767.0;
    Vec3::new(part(12), part(14), part(16))
}

#[test]
fn a_model_arrives_where_and_how_it_was_made() {
    // Turned a quarter around +Y, twice as large and one metre up. What faced +Z faces +X then, and -X after the half
    // turn from the front of glTF to ours.
    let parts = import_one(
        "placed",
        r#""rotation":[0,0.70710678,0,0.70710678],"scale":[2,2,2],"translation":[0,1,0]"#,
    );
    let Part::Contents(contents) = &parts[0] else { panic!("the contents come first") };
    assert_eq!(contents.skins, ["wall paint"]);
    let shape = &contents.shapes[0];
    assert_eq!(shape.name, "wall");
    assert!(shape.low.distance(Vec3::new(0.0, 0.0, -2.0)) < 1e-4, "{:?}", shape.low);
    assert!(shape.high.distance(Vec3::new(0.0, 2.0, 2.0)) < 1e-4, "{:?}", shape.high);
    let mesh = finest(&parts);
    assert_eq!(mesh.order.len(), 6);
    assert!(facing(mesh).distance(-Vec3::X) < 1e-3, "it faces {:?}", facing(mesh));
    let [a, b, c] = [0, 1, 2].map(|i| corner(mesh, i));
    assert!((b - a).cross(c - a).x < 0.0, "its triangles are inside out");
    assert_eq!(mesh.points[31], FIRST_SKIN, "it wears its own picture");
    // The picture came along in all sizes, with its colour.
    let mut sizes = Vec::new();
    for part in &parts {
        if let Part::Skin { sizes: some, .. } = part {
            sizes.extend(some.iter().map(|(number, size)| (*number, size.clone())));
        }
    }
    assert_eq!(sizes.len(), SIZES);
    for (number, size) in sizes {
        let [r, g, b, _] = blocks::unpack_color(size.color[..16].try_into().unwrap())[0];
        let off = r.abs_diff(200).max(g.abs_diff(40)).max(b.abs_diff(30));
        assert!(off <= 3, "size {number} is {:?}", [r, g, b]);
    }
}

#[test]
fn a_mirrored_part_is_not_inside_out() {
    let parts = import_one("mirrored", r#""scale":[-1,1,1]"#);
    let mesh = finest(&parts);
    let [a, b, c] = [0, 1, 2].map(|i| corner(mesh, i));
    let normal = (b - a).cross(c - a).direction_or(Vec3::Y);
    assert!(normal.dot(facing(mesh)) > 0.99 && normal.z < -0.99, "{normal:?} and {:?}", facing(mesh));
}

#[test]
fn the_same_models_make_the_same_file() {
    let folder = folder("same");
    let model = folder.join("a.glb");
    fs::write(&model, square(r#""scale":[1,1,1]"#, "")).unwrap();
    let make = |name: &str| {
        let pack = folder.join(name).to_str().unwrap().to_owned();
        import(&[pack.clone(), model.to_str().unwrap().to_owned()]).unwrap();
        fs::read(pack).unwrap()
    };
    assert!(make("one.pack") == make("two.pack"));
}

#[test]
fn what_cannot_be_imported_is_explained() {
    let folder = folder("bad");
    let write = |name: &str, bytes: &[u8]| {
        let path = folder.join(name);
        fs::write(&path, bytes).unwrap();
        path.to_str().unwrap().to_owned()
    };
    let pack = folder.join("out.pack").to_str().unwrap().to_owned();
    let good = write("good.glb", &square(r#""scale":[1,1,1]"#, ""));
    let elsewhere =
        br#"{"asset":{"version":"2.0"},"buffers":[{"uri":"../../../../etc/passwd","byteLength":4}]}"#;
    for (words, says) in [
        (vec![pack.clone()], "say where the file goes"),
        (vec!["out.zip".to_owned(), good.clone()], "should end in .pack"),
        (vec![pack.clone(), good.clone(), good.clone()], "Give one of them another name"),
        (vec![pack.clone(), "most=many".to_owned(), good], "such as most=20000"),
        (vec![pack.clone(), write("a.gltf", b"solid stone")], "this is no glTF"),
        (vec![pack.clone(), write("b.gltf", elsewhere)], "outside its own folder"),
        (
            vec![
                pack.clone(),
                write(
                    "c.glb",
                    &square(r#""scale":[1,1,1]"#, r#","extensionsRequired":["KHR_draco_mesh_compression"]"#),
                ),
            ],
            "Export it without compression",
        ),
        (vec![pack, folder.join("missing.glb").to_str().unwrap().to_owned()], "missing.glb"),
    ] {
        let problem = import(&words).unwrap_err();
        assert!(problem.contains(says), "{words:?}: \"{problem}\"");
    }
}

#[test]
fn damaged_models_end_in_an_error_or_a_model() {
    let folder = folder("damaged");
    let (model, pack) = (folder.join("a.glb"), folder.join("a.pack").to_str().unwrap().to_owned());
    // Without its picture, which takes long and is read by a library.
    let good = square(r#""scale":[1,1,1]"#, "");
    let text = String::from_utf8_lossy(&good).replace(r#""baseColorTexture":{"index":0},"#, &" ".repeat(31));
    assert_eq!(text.matches("baseColorTexture").count(), 0);
    let end = 20 + u32::from_le_bytes([good[12], good[13], good[14], good[15]]) as usize;
    let mut random = Random::new(77);
    let (mut refused, mut fine) = (0, 0);
    for round in 0..1500 {
        let mut bad = good.clone();
        let from = good.windows(18).position(|w| w == br#""baseColorTexture""#).unwrap();
        bad[from..from + 31].fill(b' ');
        for _ in 0..1 + round % 3 {
            let at = if round % 4 == 0 {
                end as u32 + random.below(150)
            } else {
                20 + random.below(end as u32 - 20)
            } as usize;
            // A digit for a digit keeps the text whole, so that it is the numbers that are wrong.
            bad[at] = if bad[at].is_ascii_digit() {
                b'0' + random.below(10) as u8
            } else if round % 4 == 1 {
                random.below(256) as u8
            } else {
                bad[at]
            };
        }
        fs::write(&model, &bad).unwrap();
        match import(&[pack.clone(), model.to_str().unwrap().to_owned()]) {
            Ok(()) => fine += 1,
            Err(problem) => {
                assert!(problem.len() > 20, "\"{problem}\" explains nothing");
                refused += 1;
            }
        }
    }
    println!("{refused} refused, {fine} imported");
    assert!(refused > 100 && fine > 100);
}

/// A pole of 2 metres in a skeleton that was made in centimetres and lies on its back, as many programs save them. Its
/// upper half bends to the left by 90 degrees in a second while all of it goes ahead by 3 metres.
fn pole(way: &str) -> Vec<u8> {
    let mut numbers: Vec<u8> = Vec::new();
    let mut views = Vec::new();
    let mut put = |list: &[f32]| {
        views.push(format!(
            r#"{{"buffer":0,"byteOffset":{},"byteLength":{}}}"#,
            numbers.len(),
            list.len() * 4
        ));
        list.iter().for_each(|v| numbers.extend(v.to_le_bytes()));
    };
    // In centimetres with Z up: a triangle on each bone.
    put(&[-5.0, 0.0, 0.0, 5.0, 0.0, 0.0, 0.0, 0.0, 100.0]);
    put(&[-5.0, 0.0, 100.0, 5.0, 0.0, 100.0, 0.0, 0.0, 200.0]);
    put(&[0.0; 12]);
    put(&[1.0, 0.0, 0.0, 0.0].repeat(3));
    // To the zero of each bone. The second one is 100 above the first.
    let bind = |z: f32| [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, z, 1.0];
    put(&[bind(0.0), bind(-100.0)].concat());
    put(&[0.0, 1.0]);
    let half = std::f32::consts::FRAC_1_SQRT_2;
    let turns = [[0.0, 0.0, 0.0, 1.0], [0.0, half, 0.0, half]];
    // A curve has a slope before and after each value.
    let none = [0.0; 4];
    match way {
        "CUBICSPLINE" => put(&[none, turns[0], none, none, turns[1], none].concat()),
        _ => put(&turns.concat()),
    }
    // Ahead is -Y before the skeleton stands up.
    put(&[0.0, 0.0, 0.0, 0.0, -300.0, 0.0]);
    let accessor = |view: usize, count: usize, kind: &str| {
        format!(r#"{{"bufferView":{view},"componentType":5126,"count":{count},"type":"{kind}"}}"#)
    };
    let turned = if way == "CUBICSPLINE" { 6 } else { 2 };
    let accessors = [
        accessor(0, 3, "VEC3"),
        accessor(1, 3, "VEC3"),
        accessor(2, 3, "VEC4"),
        accessor(3, 3, "VEC4"),
        accessor(4, 2, "MAT4"),
        accessor(5, 2, "SCALAR"),
        accessor(6, turned, "VEC4"),
        accessor(7, 2, "VEC3"),
    ];
    let file = folder("pole").join(format!("{way}.bin"));
    fs::write(&file, &numbers).unwrap();
    format!(
        r#"{{"asset":{{"version":"2.0"}},"scene":0,"scenes":[{{"nodes":[0]}}],"nodes":[
        {{"name":"stand","rotation":[-{half},0,0,{half}],"scale":[0.01,0.01,0.01],"children":[1,3]}},
        {{"name":"hips","children":[2]}},{{"name":"back","translation":[0,0,100]}},{{"mesh":0,"skin":0}}],
        "skins":[{{"joints":[1,2],"inverseBindMatrices":4}}],
        "meshes":[{{"primitives":[{{"attributes":{{"POSITION":0,"JOINTS_0":2,"WEIGHTS_0":3}}}},
        {{"attributes":{{"POSITION":1,"JOINTS_0":3,"WEIGHTS_0":3}}}}]}}],
        "animations":[{{"name":"Pole|bend","channels":[
        {{"sampler":0,"target":{{"node":2,"path":"rotation"}}}},{{"sampler":1,"target":{{"node":1,"path":"translation"}}}}],
        "samplers":[{{"input":5,"output":6,"interpolation":"{way}"}},{{"input":5,"output":7}}]}}],
        "accessors":[{}],"bufferViews":[{}],"buffers":[{{"uri":"{way}.bin","byteLength":{}}}]}}"#,
        accessors.join(","),
        views.join(","),
        numbers.len()
    )
    .into_bytes()
}

fn import_pole(way: &str) -> (Vec<Part>, Vec<Bone>, Take) {
    let folder = folder("pole");
    let (model, pack) = (folder.join(format!("{way}.gltf")), folder.join(format!("{way}.pack")));
    let bytes = pole(way);
    fs::write(&model, bytes).unwrap();
    let pack = pack.to_str().unwrap().to_owned();
    import(&[pack.clone(), model.to_str().unwrap().to_owned()]).unwrap();
    let parts = read_pack(&pack);
    let bones =
        parts.iter().find_map(|part| if let Part::Bones { bones, .. } = part { Some(bones) } else { None });
    let take =
        parts.iter().find_map(|part| if let Part::Take { take, .. } = part { Some(take) } else { None });
    let (bones, take) = (bones.expect("it has bones").clone(), take.expect("it moves").clone());
    (parts, bones, take)
}

#[test]
fn bones_and_movements_come_along() {
    for (way, at_a_quarter) in [("LINEAR", 22.5_f32), ("STEP", 0.0), ("CUBICSPLINE", 14.0)] {
        let (parts, bones, take) = import_pole(way);
        let Part::Contents(contents) = &parts[0] else { panic!("the contents come first") };
        let shape = &contents.shapes[0];
        assert!(shape.low.distance(Vec3::new(-0.05, 0.0, 0.0)) < 1e-4, "it stands up: {:?}", shape.low);
        assert!(shape.high.distance(Vec3::new(0.05, 2.0, 0.0)) < 1e-4, "and is 2 m high: {:?}", shape.high);
        let found: Vec<_> = bones.iter().map(|bone| (bone.name.as_str(), bone.parent)).collect();
        assert_eq!(found, [("hips", None), ("back", Some(0))]);
        assert!(bones[0].at.length() < 1e-4 && bones[1].at.distance(Vec3::Y) < 1e-4, "{bones:?}");
        assert_eq!((take.name.as_str(), take.moments), ("bend", 31));
        // It stays on the spot, and says how fast it went.
        assert!((take.pace - 3.0).abs() < 1e-3, "it goes {} m/s", take.pace);
        assert!(take.shift(0, 0.7).length() < 1e-3 && take.shift(1, 0.7).length() < 1e-3);
        assert!(take.turn(0, 0.7).angle_to(Quat::NONE) < 1e-3);
        for (seconds, angle) in [(0.0, 0.0), (0.25, at_a_quarter), (1.0, 90.0_f32)] {
            // Looking along -Z, to the left is around +Z.
            let expected = Quat::around(Vec3::Z, angle.to_radians());
            let off = take.turn(1, seconds).angle_to(expected).to_degrees();
            assert!(off < 1.0, "{way} is {off} degrees off after {seconds} s");
        }
        // The upper triangle hangs on the upper bone.
        for point in finest(&parts).points.as_chunks::<POINT_BYTES>().0 {
            let y = f32::from_le_bytes([point[4], point[5], point[6], point[7]]);
            assert_eq!(point[36..40], [255, 0, 0, 0]);
            assert!(y > 1.01 && point[32] == 1 || y < 0.99 && point[32] == 0 || (y - 1.0).abs() < 0.01);
        }
    }
}

#[test]
fn leaves_get_holes_and_a_back_and_signs_glow() {
    let folder = folder("holes");
    let make = |name: &str, more: &str| {
        let model = square(r#""name":"a""#, "");
        let from = br#""name":"paint","#;
        let at = model.windows(from.len()).position(|part| part == from).unwrap();
        let mut text = model[20..].to_vec();
        let length = u32::from_le_bytes(model[12..16].try_into().unwrap()) as usize;
        let rest = text.split_off(length);
        let mut text = String::from_utf8(text).unwrap();
        text.insert_str(at - 20, more);
        while !text.len().is_multiple_of(4) {
            text.push(' ');
        }
        let mut file = model[..8].to_vec();
        file.extend(((20 + text.len() + rest.len()) as u32).to_le_bytes());
        file.extend((text.len() as u32).to_le_bytes());
        file.extend(&model[16..20]);
        file.extend(text.as_bytes());
        file.extend(rest);
        let path = folder.join(format!("{name}.glb"));
        fs::write(&path, file).unwrap();
        let out = folder.join(format!("{name}.pack")).to_str().unwrap().to_owned();
        import(&[out.clone(), path.to_str().unwrap().to_owned()]).unwrap();
        read_pack(&out)
    };
    let skins = |parts: &[Part]| match &parts[0] {
        Part::Contents(contents) => contents.skins.len(),
        _ => 0,
    };
    let look = |parts: &[Part]| {
        let mesh = finest(parts);
        (mesh.order.len() / 3, mesh.points[27], mesh.points[30], mesh.has_holes())
    };
    let solid = make("solid", "");
    assert_eq!((skins(&solid), look(&solid)), (1, (2, 255, 0, false)));
    let leaf = make("leaf", r#""alphaMode":"MASK","doubleSided":true,"#);
    assert_eq!((skins(&leaf), look(&leaf)), (2, (4, 253, 0, true)));
    let mesh = finest(&leaf);
    let back = mesh.order.as_chunks::<3>().0[2].map(|i| corner(mesh, i as usize));
    assert!((back[1] - back[0]).cross(back[2] - back[0]).z < 0.0, "the back looks the other way");
    let sign = make("sign", r#""emissiveTexture":{"index":0},"emissiveFactor":[1,1,1],"#);
    assert_eq!((skins(&sign), look(&sign)), (2, (2, 254, 32, false)));
    let hand = make("hand", r#""extras":{"soft":0.8},"#);
    assert_eq!((skins(&hand), look(&hand)), (1, (2, 80, 0, false)), "soft skin says how soft it is");
    let strap = make(
        "strap",
        r#""name":"own","extras":{"keeps":1},"pbrMetallicRoughness":{"baseColorTexture":{"index":0},"metallicFactor":0}},{"#,
    );
    let stone = make("stone", r#""extras":{"close":"rock"},"#);
    let rock = 120 + das_model::material::ROCK as u8;
    assert_eq!((skins(&stone), look(&stone)), (1, (2, rock, 0, false)), "rock lies on it from close by");
    assert_eq!((skins(&strap), look(&strap)), (1, (2, 252, 0, false)), "both materials share one skin");
}

/// Four small squares, each in its own colour, wear one skin, and each still has its own colour from near and far.
#[test]
fn small_skins_share_one_picture() {
    let folder = folder("share");
    let colors = [[200, 40, 30], [30, 180, 60], [40, 60, 220], [230, 210, 40], [90, 20, 130]];
    let out = folder.join("out.pack").to_str().unwrap().to_owned();
    let mut words = vec![out.clone(), "pixels=100".to_owned()];
    for (i, color) in colors.iter().enumerate() {
        let path = folder.join(format!("s{i}.glb"));
        fs::write(&path, square_in(r#""name":"a""#, "", *color)).unwrap();
        words.push(path.to_str().unwrap().to_owned());
    }
    import(&words).unwrap();
    let parts = read_pack(&out);
    let Part::Contents(contents) = &parts[0] else { panic!("no contents") };
    assert_eq!(contents.skins.len(), 2, "{:?}", contents.skins);
    for part in &parts {
        let Part::Level { shape, mesh, .. } = part else { continue };
        let points = mesh.points.as_chunks::<POINT_BYTES>().0;
        let skin = usize::from(points[0][31] - FIRST_SKIN);
        let uv = |point: &[u8; POINT_BYTES], at: usize| {
            f32::from(i16::from_le_bytes([point[at], point[at + 1]])) / 32767.0 * das_asset::UV_REACH
        };
        let middle = |at: usize| points.iter().map(|point| uv(point, at)).sum::<f32>() / points.len() as f32;
        let (u, v) = (middle(20), middle(22));
        for part in &parts {
            let Part::Skin { skin: number, sizes } = part else { continue };
            // The last size is one packed block for all four, and that cannot hold four colours exactly.
            for (size, all) in sizes.iter().filter(|(size, _)| *number == skin && *size + 1 < SIZES) {
                let wide = das_asset::SKIN >> size;
                let (x, y) = ((u * wide as f32) as usize, (v * wide as f32) as usize);
                let block = &all.color.as_chunks::<16>().0[y / 4 * (wide / 4) + x / 4];
                let found = blocks::unpack_color(block)[y % 4 * 4 + x % 4];
                let off = (0..3).map(|i| found[i].abs_diff(colors[*shape][i])).max().unwrap();
                assert!(off < 12, "shape {shape}, size {size}: {found:?} is not {:?}", colors[*shape]);
            }
        }
    }
}

#[test]
fn one_lands_on_an_imported_model_where_one_sees_it() {
    let folder = folder("solid");
    let path = |name: &str| folder.join(name).to_str().unwrap().to_owned();
    let (model, pack, solids) = (path("square.glb"), path("out.pack"), path("out.solids"));
    fs::write(&model, square(r#""name":"a""#, "")).unwrap();
    import(&[pack.clone(), format!("solid={solids}"), format!("wall={model}")]).unwrap();
    let shapes = das_physics::Shapes::read(&fs::read_to_string(&solids).unwrap()).unwrap();
    let found = shapes.placed("wall", Vec3::ZERO, Quat::NONE, 1.0).unwrap();
    let parts = read_pack(&pack);
    let Part::Contents(contents) = &parts[0] else { panic!("the contents come first") };
    let seen = &contents.shapes[0];
    let low = found.iter().map(|s| s.middle - s.size * 0.5).reduce(Vec3::min).unwrap();
    let high = found.iter().map(|s| s.middle + s.size * 0.5).reduce(Vec3::max).unwrap();
    assert!((low - seen.low).length() < 0.01, "{low:?} is not {:?}", seen.low);
    assert!((high - seen.high).length() < 0.01, "{high:?} is not {:?}", seen.high);
    let error = import(&[pack, "solid=out.txt".to_owned(), format!("wall={model}")]).unwrap_err();
    assert!(error.contains(".solids"), "{error}");
}

/// What a browser gets first is small, and the rest is made once and again only when the models change.
#[test]
fn a_page_gets_its_models_in_pieces() {
    let folder = folder("pieces");
    let web = folder.join("web");
    let _ = fs::remove_dir_all(&web);
    fs::create_dir_all(&web).unwrap();
    let pack = folder.join("things.pack");
    let make = |color| {
        let model = folder.join("board.glb");
        fs::write(&model, square_in("\"translation\":[0,0,0]", "", color)).unwrap();
        import(&[pack.display().to_string(), model.display().to_string()]).unwrap();
    };
    let words = [web.display().to_string(), pack.display().to_string()];
    let names = || {
        let all = fs::read_dir(&web).unwrap().flatten();
        let mut all: Vec<_> = all.map(|entry| entry.file_name().into_string().unwrap()).collect();
        all.sort();
        all
    };
    make([200, 40, 30]);
    pieces(&words).unwrap();
    let first = names();
    assert_eq!(first.len(), 3, "{first:?}");
    let mut plain = Vec::new();
    flate2::read::GzDecoder::new(&fs::read(web.join("things.pack")).unwrap()[..])
        .read_to_end(&mut plain)
        .unwrap();
    let parts = Arriving::default().more(&plain).unwrap();
    let Part::Later(later) = &parts[1] else { panic!("the list should follow the contents") };
    let file = web.join(format!("things.{:016x}.later", later.name));
    assert_eq!(
        fs::metadata(&file).unwrap().len(),
        later.pieces.iter().map(|piece| piece.length as u64).sum::<u64>()
    );
    // It stays as it is, until the models change.
    let age = |path: &std::path::Path| fs::metadata(path).unwrap().modified().unwrap();
    let before = age(&file);
    pieces(&words).unwrap();
    assert_eq!((names(), age(&file)), (first.clone(), before));
    make([20, 40, 230]);
    pieces(&words).unwrap();
    let second = names();
    assert!(second.len() == 3 && second != first, "{first:?} and then {second:?}");
    // And goes with them.
    pieces(&words[..1]).unwrap();
    assert!(names().is_empty(), "{:?}", names());
}
