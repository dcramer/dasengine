//! Files of imported models, without a graphics card.

use das_asset::{Contents, FIRST_SKIN, Outline, POINT_BYTES, Packed, Paint, Part, extra, put_point, write};
use das_math::Vec3;
use das_render::{Card, MeshId, NoCard, Pack};

/// A ray does not look at a hundred thousand triangles, so in a mirror a fine model is one of its coarser levels.
#[test]
fn mirrors_show_a_fine_model_by_a_coarse_level() {
    let level = |triangles: usize| Packed {
        points: vec![0; POINT_BYTES * 3],
        order: [0, 1, 2].repeat(triangles),
        ..Packed::default()
    };
    let one = Vec3::new(1.0, 1.0, 1.0);
    let outline = Outline { name: "statue".to_owned(), low: -one, high: one, errors: vec![0.0, 0.002, 0.01] };
    let bytes = write(&[
        Part::Contents(Contents { skins: Vec::new(), shapes: vec![outline] }),
        Part::Level { shape: 0, level: 2, mesh: level(800) },
        Part::Level { shape: 0, level: 1, mesh: level(2_500) },
        Part::Level { shape: 0, level: 0, mesh: level(50_000) },
    ]);
    let pack = Pack::default();
    pack.ask_all();
    pack.more(&bytes).unwrap();
    let mut card = NoCard::default();
    while pack.take_one(&mut card).unwrap() {}
    let (fine, middle) = (pack.mesh("statue", 0.1).unwrap(), pack.mesh("statue", 4.0).unwrap());
    assert_eq!(card.mirrored.last(), Some(&(fine, middle)), "{:?}", card.mirrored);
}

/// Has room for three skins, and remembers which material each mesh wears.
#[derive(Default)]
struct Small {
    skins: usize,
    worn: Vec<u8>,
    filled: Vec<u8>,
}

impl Card for Small {
    fn add_skins(&mut self, count: usize) -> Result<u8, String> {
        if self.skins + count > 3 {
            return Err("three fit".to_owned());
        }
        self.skins += count;
        Ok(FIRST_SKIN + (self.skins - count) as u8)
    }

    fn fill_skin(&mut self, material: u8, _: usize, _: &das_asset::Size) {
        self.filled.push(material);
    }

    fn add_packed(&mut self, mesh: &Packed) -> MeshId {
        self.worn.push(mesh.points[31]);
        MeshId(self.worn.len() as u32 - 1)
    }
}

/// Four shapes. The second has holes, so it wears two skins, and the others wear one each.
fn four_shapes() -> Vec<u8> {
    let names = ["a", "b", "c", "d"];
    let one = Vec3::new(1.0, 1.0, 1.0);
    let shapes = names.map(|name| Outline { name: name.to_owned(), low: -one, high: one, errors: vec![0.0] });
    let skins = ["a", "b", "b, holes", "c", "d"].map(str::to_owned).to_vec();
    let mut parts = vec![Part::Contents(Contents { skins, shapes: shapes.to_vec() })];
    for (shape, skin) in [0, 1, 3, 4].into_iter().enumerate() {
        let more = if shape == 1 { extra::HOLES } else { extra::NONE };
        let paint = Paint {
            color: [255, 255, 255, more],
            stuff: [255, 0, 0, FIRST_SKIN + skin],
            weights: [255, 0, 0, 0],
            ..Paint::default()
        };
        let mut mesh = Packed { order: vec![0, 1, 2], ..Packed::default() };
        for at in [Vec3::ZERO, Vec3::X, Vec3::Y] {
            put_point(&mut mesh.points, at, Vec3::Z, [0.0, 0.0], &paint);
        }
        parts.push(Part::Level { shape, level: 0, mesh });
    }
    for skin in 0..5 {
        let size = das_asset::Size { color: vec![0; 16], slope: vec![0; 16] };
        parts.push(Part::Skin { skin, sizes: vec![(8, size)] });
    }
    write(&parts)
}

/// A game may bring more models than a graphics card has room for, as long as it does not show all of them.
#[test]
fn only_what_is_asked_for_takes_room() {
    let (pack, mut card) = (Pack::default(), Small::default());
    // One was asked for before anything of the file was there, and the others after all of it was.
    assert!(pack.mesh("d", 1.0).is_none());
    pack.more(&four_shapes()).unwrap();
    while pack.take_one(&mut card).unwrap() {}
    assert_eq!((card.skins, &card.worn[..], &card.filled[..]), (1, &[FIRST_SKIN][..], &[FIRST_SKIN][..]));
    assert!(pack.mesh("d", 1.0).is_some() && pack.mesh("b", 1.0).is_none());
    let before = pack.version();
    while pack.take_one(&mut card).unwrap() {}
    assert!(pack.version() > before && pack.mesh("b", 1.0).is_some());
    assert_eq!((card.skins, card.worn[1]), (3, FIRST_SKIN + 1));
    assert_eq!(card.filled[1..], [FIRST_SKIN + 1, FIRST_SKIN + 2]);

    // The next finds no room. It says so once, and everything else goes on.
    assert!(pack.mesh("a", 1.0).is_none());
    let problem = pack.take_one(&mut card).unwrap_err();
    assert!(problem.contains("no room for a") && problem.contains("three fit"), "{problem}");
    while pack.take_one(&mut card).unwrap() {}
    assert!(pack.mesh("a", 1.0).is_none() && pack.mesh("b", 1.0).is_some());
    assert!(!pack.take_one(&mut card).unwrap(), "it does not try again and again");
}

/// Light that bounces off a red barrel is red, although nobody told the engine so.
#[test]
fn light_bounces_off_a_model_in_the_colour_of_its_skin() {
    let one = Vec3::new(1.0, 1.0, 1.0);
    let outline = Outline { name: "barrel".to_owned(), low: -one, high: one, errors: vec![0.0] };
    let paint = Paint {
        color: [255, 255, 255, extra::NONE],
        stuff: [255, 0, 0, FIRST_SKIN],
        weights: [255, 0, 0, 0],
        ..Paint::default()
    };
    let mut mesh = Packed { order: vec![0, 1, 2], ..Packed::default() };
    for at in [Vec3::ZERO, Vec3::X, Vec3::Y] {
        put_point(&mut mesh.points, at, Vec3::Z, [0.0, 0.0], &paint);
    }
    let red = das_asset::Size {
        color: das_asset::blocks::pack_color(&[[200, 40, 20, 90]; 16]).to_vec(),
        slope: vec![0; 16],
    };
    let pack = Pack::default();
    pack.ask_all();
    let contents = Contents { skins: vec!["paint".to_owned()], shapes: vec![outline] };
    let parts = [
        Part::Contents(contents),
        Part::Level { shape: 0, level: 0, mesh },
        Part::Skin { skin: 0, sizes: vec![(das_asset::SIZES - 1, red)] },
    ];
    pack.more(&write(&parts)).unwrap();
    while pack.take_one(&mut NoCard::default()).unwrap() {}
    let color = pack.kind("barrel").unwrap().rough[0].color * 255.0;
    assert!(color.distance(Vec3::new(200.0, 40.0, 20.0)) < 8.0, "{color:?}");
}
