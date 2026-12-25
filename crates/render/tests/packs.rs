//! Files of imported models, without a graphics card.

use das_asset::{Contents, FIRST_SKIN, Outline, POINT_BYTES, Packed, Paint, Part, extra, put_point, write};
use das_math::Vec3;
use das_render::{Card, Finer, MeshId, NoCard, Pack, SkinNumber};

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

/// Has room for two skins, and remembers which material each mesh wears.
#[derive(Default)]
struct Small {
    skins: usize,
    /// So many skins were there before.
    before: usize,
    worn: Vec<[u8; 2]>,
    filled: Vec<(SkinNumber, bool)>,
}

impl Card for Small {
    fn add_skin(&mut self, _: bool) -> Result<SkinNumber, String> {
        if self.skins > 1 {
            return Err("two fit".to_owned());
        }
        self.skins += 1;
        Ok(SkinNumber::new(self.before + self.skins - 1))
    }

    fn fill_skin(&mut self, material: (SkinNumber, bool), _: usize, _: &das_asset::Size) {
        self.filled.push(material);
    }

    fn add_packed(&mut self, mesh: &Packed) -> MeshId {
        self.worn.push([mesh.points[29], mesh.points[31]]);
        MeshId(self.worn.len() as u32 - 1)
    }
}

/// Four shapes. The second has holes, so its skin has two pictures, and the others wear one each.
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
    assert_eq!(
        (card.skins, &card.worn[..], &card.filled[..]),
        (1, &[[0, FIRST_SKIN]][..], &[(SkinNumber::new(0), false)][..])
    );
    assert!(pack.mesh("d", 1.0).is_some() && pack.mesh("b", 1.0).is_none());
    let before = pack.version();
    while pack.take_one(&mut card).unwrap() {}
    assert!(pack.version() > before && pack.mesh("b", 1.0).is_some());
    assert_eq!((card.skins, card.worn[1]), (2, [0, FIRST_SKIN + 1]));
    assert_eq!(card.filled[1..], [(SkinNumber::new(1), false), (SkinNumber::new(1), true)]);

    // The next finds no room. It says so once, and everything else goes on.
    assert!(pack.mesh("a", 1.0).is_none());
    let problem = pack.take_one(&mut card).unwrap_err();
    assert!(problem.contains("no room for a") && problem.contains("two fit"), "{problem}");
    while pack.take_one(&mut card).unwrap() {}
    assert!(pack.mesh("a", 1.0).is_none() && pack.mesh("b", 1.0).is_some());
    assert!(!pack.take_one(&mut card).unwrap(), "it does not try again and again");
}

/// One byte of a point says its skin, and a large game has more skins than that.
#[test]
fn a_game_can_have_more_skins_than_a_byte_can_count() {
    let (pack, mut card) = (Pack::default(), Small { before: 187 + 14 * 188, ..Small::default() });
    pack.more(&four_shapes()).unwrap();
    for name in ["a", "c"] {
        pack.ask(name);
        while pack.take_one(&mut card).unwrap() {}
    }
    // The first is the last of its bank, and the next begins the last one.
    assert_eq!(card.worn, [[14, FIRST_SKIN + 187], [15, FIRST_SKIN]]);
    assert_eq!(
        card.filled,
        [187, 188].map(|before| before + 14 * 188).map(|before| (SkinNumber::new(before), false))
    );
}

/// What is near changes, so the file keeps the finest sizes and gives them whenever the card asks.
#[test]
fn a_file_gives_finer_sizes_only_when_they_are_wanted() {
    #[derive(Default)]
    struct Full(Vec<usize>, bool, bool);
    impl Card for Full {
        fn add_skin(&mut self, _: bool) -> Result<SkinNumber, String> {
            Ok(SkinNumber::new(0))
        }
        fn fill_skin(&mut self, _: (SkinNumber, bool), number: usize, _: &das_asset::Size) {
            self.0.push(number);
        }
        fn takes_full_skin(&self, _: (SkinNumber, bool)) -> bool {
            self.1
        }
        fn has_all_of_skin(&mut self, _: (SkinNumber, bool)) {
            self.2 = true;
        }
        fn add_packed(&mut self, _: &Packed) -> MeshId {
            MeshId(0)
        }
    }
    let one = Vec3::new(1.0, 1.0, 1.0);
    let outline = Outline { name: "box".to_owned(), low: -one, high: one, errors: vec![0.0] };
    let paint = Paint { stuff: [255, 0, 0, FIRST_SKIN], color: [255; 4], ..Paint::default() };
    let mut mesh = Packed { order: vec![0, 1, 2], ..Packed::default() };
    for at in [Vec3::ZERO, Vec3::X, Vec3::Y] {
        put_point(&mut mesh.points, at, Vec3::Z, [0.0, 0.0], &paint);
    }
    let size = |number: usize| {
        let bytes = (1024 >> number) * (1024 >> number);
        (number, das_asset::Size { color: vec![0; bytes], slope: vec![0; bytes] })
    };
    let bytes = write(&[
        Part::Contents(Contents { skins: vec!["box".to_owned()], shapes: vec![outline] }),
        Part::Skin { skin: 0, sizes: (4..9).map(size).collect() },
        Part::Level { shape: 0, level: 0, mesh },
        Part::Skin { skin: 0, sizes: vec![size(3)] },
        Part::Skin { skin: 0, sizes: vec![size(2)] },
        Part::Skin { skin: 0, sizes: vec![size(1)] },
    ]);
    let (pack, mut card) = (Pack::default(), Full::default());
    pack.ask_all();
    pack.more(&bytes).unwrap();
    while pack.take_one(&mut card).unwrap() {}
    card.0.sort_unstable();
    assert_eq!(card.0, [3, 4, 5, 6, 7, 8], "the small ones always come");
    let skin = (SkinNumber::new(0), false);
    assert!(!pack.sharpen(&mut card, skin, 3).unwrap(), "there is no room");
    card.1 = true;
    // As often as the card asks, also after it had to throw them out.
    for _ in 0..2 {
        card.0.clear();
        assert!(pack.sharpen(&mut card, skin, 3).unwrap() && pack.sharpen(&mut card, skin, 2).unwrap());
        assert_eq!(card.0, [2, 1]);
    }
    assert!(
        !card.2 && !pack.sharpen(&mut card, skin, 1).unwrap() && card.2,
        "it says that nothing finer comes"
    );
    assert!(!pack.sharpen(&mut card, (SkinNumber::new(7), false), 3).unwrap(), "that is from another file");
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

/// Whoever stands just where one level ends must not change back and forth with each breath.
#[test]
fn a_level_is_kept_around_the_place_where_it_ends() {
    let level = |triangles: usize| Packed {
        points: vec![0; POINT_BYTES * 3],
        order: [0, 1, 2].repeat(triangles),
        ..Packed::default()
    };
    let one = Vec3::new(1.0, 1.0, 1.0);
    let outline = Outline { name: "statue".to_owned(), low: -one, high: one, errors: vec![0.0, 0.004, 0.02] };
    let bytes = write(&[
        Part::Contents(Contents { skins: Vec::new(), shapes: vec![outline] }),
        Part::Level { shape: 0, level: 2, mesh: level(80) },
        Part::Level { shape: 0, level: 1, mesh: level(250) },
        Part::Level { shape: 0, level: 0, mesh: level(5_000) },
    ]);
    let pack = Pack::default();
    pack.ask_all();
    pack.more(&bytes).unwrap();
    while pack.take_one(&mut NoCard::default()).unwrap() {}
    // The first level is good for 6 metres.
    let (mut before, mut changes) = (None, 0);
    for step in 0..200 {
        let now = pack.mesh_after("statue", 6.0 + if step % 2 == 0 { 0.2 } else { -0.2 }, before);
        changes += u32::from(before.is_some() && now != before);
        before = now;
    }
    assert_eq!(changes, 0, "it changed {changes} times");
    for far in [1.0, 12.0, 60.0, 12.0, 1.0] {
        before = pack.mesh_after("statue", far, before);
        assert_eq!(before, pack.mesh("statue", far), "at {far} m");
    }
}

/// A file whose finer parts lie in another one: a statue with three levels and a skin of 1024 points. Its pieces come back
/// opened.
fn taken_apart() -> (Pack, Vec<Vec<u8>>) {
    let one = Vec3::new(1.0, 1.0, 1.0);
    let outline = Outline { name: "statue".to_owned(), low: -one, high: one, errors: vec![0.0, 0.004, 0.02] };
    let paint = Paint { stuff: [255, 0, 0, FIRST_SKIN], color: [255; 4], ..Paint::default() };
    let mut points = Vec::new();
    for at in [Vec3::ZERO, Vec3::X, Vec3::Y] {
        put_point(&mut points, at, Vec3::Z, [0.0, 0.0], &paint);
    }
    let level = |level: usize| {
        let order = [0, 1, 2].repeat(40_000 >> (level * 3));
        Part::Level { shape: 0, level, mesh: Packed { points: points.clone(), order, ..Packed::default() } }
    };
    let skin = |number: usize| {
        let bytes = (1024 >> number) * (1024 >> number);
        let size = das_asset::Size { color: vec![number as u8; bytes], slope: vec![0; bytes] };
        Part::Skin { skin: 0, sizes: vec![(number, size)] }
    };
    let mut parts =
        vec![Part::Contents(Contents { skins: vec!["marble".to_owned()], shapes: vec![outline] })];
    parts.extend((3..9).rev().map(skin));
    parts.extend([level(2), level(1), level(0)]);
    parts.extend((0..3).rev().map(skin));
    let (first, second, _) = das_asset::apart(&write(&parts), <[u8]>::to_vec).unwrap();
    let pack = Pack::default();
    pack.more(&first).unwrap();
    pack.take_one(&mut NoCard::default()).unwrap();
    pack.take_one(&mut NoCard::default()).unwrap();
    let mut pieces = Vec::new();
    while let Some((_, piece)) = pack.piece(pieces.len()) {
        pieces.push(second[piece.at..][..piece.length].to_vec());
    }
    (pack, pieces)
}

/// Has room or not, and remembers which sizes it was given.
#[derive(Default)]
struct Sizes(Vec<usize>, bool, u32);

impl Card for Sizes {
    fn add_skin(&mut self, _: bool) -> Result<SkinNumber, String> {
        Ok(SkinNumber::new(0))
    }
    fn fill_skin(&mut self, _: (SkinNumber, bool), number: usize, _: &das_asset::Size) {
        self.0.push(number);
    }
    fn takes_full_skin(&self, _: (SkinNumber, bool)) -> bool {
        !self.1
    }
    fn add_packed(&mut self, _: &Packed) -> MeshId {
        self.2 += 1;
        MeshId(self.2 - 1)
    }
}

fn take_all(pack: &Pack, card: &mut Sizes) {
    while pack.take_one(card).unwrap() {}
}

/// Whoever is far away needs no fine shape, and until one has come there is a coarse one.
#[test]
fn a_fine_level_is_fetched_when_somebody_comes_near() {
    let (pack, pieces) = taken_apart();
    let mut card = Sizes::default();
    assert!(pack.wished().is_empty(), "nobody asked for anything");
    // The first level is good for 6 metres and the second for 30.
    assert!(pack.mesh("statue", 50.0).is_none());
    take_all(&pack, &mut card);
    let coarse = pack.mesh("statue", 50.0).unwrap();
    assert!(pack.is_whole() && pack.wished().is_empty(), "{:?}", pack.wished());
    // Both are fetched, one after the other. What does not arrive is wished for again.
    assert_eq!(pack.mesh("statue", 1.0), Some(coarse));
    let [finest] = pack.wished()[..] else { panic!("{:?}", pack.wished()) };
    pack.fetches(finest);
    assert_eq!((pack.mesh("statue", 1.0), pack.wished()), (Some(coarse), vec![]));
    pack.missed(finest);
    assert_eq!(pack.wished(), [finest]);
    pack.fetches(finest);
    let version = pack.version();
    pack.brought(finest, &pieces[finest]).unwrap();
    take_all(&pack, &mut card);
    let fine = pack.mesh("statue", 1.0).unwrap();
    assert!(fine != coarse && pack.version() > version && pack.wished().is_empty());
    // Too fine is better than too coarse, while the right one is on its way.
    assert_eq!(pack.mesh_after("statue", 15.0, Some(fine)), Some(fine));
    let [middle] = pack.wished()[..] else { panic!("{:?}", pack.wished()) };
    pack.brought(middle, &pieces[middle]).unwrap();
    take_all(&pack, &mut card);
    let right = pack.mesh_after("statue", 15.0, Some(fine)).unwrap();
    assert!(right != fine && right != coarse);
    assert_eq!(pack.mesh_after("statue", 50.0, Some(right)), Some(coarse));
    assert!(pack.brought(middle, &pieces[finest]).unwrap_err().contains("something else"));
}

/// Copies stand near and far at the same time, and tools look at everything.
#[test]
fn copies_and_tools_get_every_level() {
    let (pack, _) = taken_apart();
    pack.kind("statue");
    assert_eq!(pack.wished().len(), 2);
    let (pack, _) = taken_apart();
    pack.ask_all();
    assert_eq!(pack.wished().len(), 2);
}

/// One size after the other, and only while there is room. Without the one before it, a size would lie over nothing.
#[test]
fn finer_sizes_are_fetched_one_after_the_other() {
    let (pack, pieces) = taken_apart();
    let mut card = Sizes::default();
    pack.ask("statue");
    take_all(&pack, &mut card);
    assert_eq!(card.0, [8, 7, 6, 5, 4, 3], "the small ones are there at once");
    let skin = (SkinNumber::new(0), false);
    card.0.clear();
    card.1 = true;
    assert_eq!(pack.finer(&mut card, skin, 3), Finer::No, "there is no room");
    card.1 = false;
    // Also after the card had to throw them out: then they are fetched again, from the disk of the browser.
    for _ in 0..2 {
        for there in [3, 2, 1] {
            let Finer::Lies(piece) = pack.finer(&mut card, skin, there) else { panic!("finer than {there}") };
            pack.fetches(piece);
            assert_eq!(pack.finer(&mut card, skin, there), Finer::Comes);
            assert!(!pack.sharpen(&mut card, skin, there).unwrap());
            pack.brought(piece, &pieces[piece]).unwrap();
            assert_eq!(pack.finer(&mut card, skin, there), Finer::Here);
            assert!(pack.sharpen(&mut card, skin, there).unwrap());
        }
        assert_eq!(std::mem::take(&mut card.0), [2, 1, 0]);
        assert_eq!(pack.finer(&mut card, skin, 0), Finer::No);
    }
    // A piece of something else is refused, and says what to do.
    let Finer::Lies(piece) = pack.finer(&mut card, skin, 3) else { panic!("finer than 3") };
    let other = pieces.iter().find(|other| pack.piece(piece).unwrap().1.length != other.len()).unwrap();
    let problem = pack.brought(piece, &other[..other.len() - 1]).unwrap_err();
    assert!(problem.contains("Import it again"), "{problem}");
}
