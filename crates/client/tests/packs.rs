//! Exercise the browser's streaming loop without a GPU or a clock.

#[path = "../src/packs.rs"]
mod streaming;

use das_asset::{Contents, FIRST_SKIN, Outline, Packed, Paint, Part, Size, apart, put_point, write};
use das_math::Vec3;
use das_render::{Card, Finer, MeshId, Pack, SkinNumber};
use std::collections::VecDeque;

#[derive(Default)]
struct Recorder {
    skins: usize,
    meshes: u32,
    uploads: Vec<SkinNumber>,
}

impl Card for Recorder {
    fn add_skin(&mut self, _: bool) -> Result<SkinNumber, String> {
        self.skins += 1;
        Ok(SkinNumber::new(self.skins - 1))
    }

    fn add_packed(&mut self, _: &Packed) -> MeshId {
        self.meshes += 1;
        MeshId(self.meshes)
    }

    fn fill_skin(&mut self, (skin, _): (SkinNumber, bool), number: usize, _: &Size) {
        assert_eq!(number, 2);
        self.uploads.push(skin);
    }
}

#[test]
fn finer_levels_and_skins_drain_in_order_one_per_picture() {
    let shape =
        Outline { name: "a".into(), low: Vec3::ZERO, high: Vec3::new(1.0, 1.0, 1.0), errors: vec![0.0, 0.1] };
    let paint = Paint { stuff: [255, 0, 0, FIRST_SKIN], ..Paint::default() };
    let mut points = Vec::new();
    for at in [Vec3::ZERO, Vec3::X, Vec3::Y] {
        put_point(&mut points, at, Vec3::Z, [0.0, 0.0], &paint);
    }
    let mesh = |count| Packed { points: points.clone(), order: [0, 1, 2].repeat(count), ..Packed::default() };
    let size = Size { color: vec![0; 256 * 256], slope: vec![0; 256 * 256] };
    let bytes = write(&[
        Part::Contents(Contents { skins: vec!["stone".into()], shapes: vec![shape] }),
        Part::Level { shape: 0, level: 1, mesh: mesh(1) },
        Part::Level { shape: 0, level: 0, mesh: mesh(8000) },
        Part::Skin { skin: 0, sizes: vec![(2, size)] },
    ]);
    let (base, later, _) = apart(&bytes, <[u8]>::to_vec).unwrap();
    let mut card = Recorder::default();
    let mut all = Vec::new();
    let mut levels = VecDeque::new();
    // A backlog across files, including two models arriving in reverse file order.
    for file in 0..19 {
        let pack = Pack::default();
        pack.ask("a");
        pack.more(&base).unwrap();
        while pack.take_one(&mut card).unwrap() {}
        let skin = (SkinNumber::new(file), false);
        let Finer::Lies(piece) = pack.finer(&mut card, skin, 3) else { panic!("missing skin") };
        let (_, part) = pack.piece(piece).unwrap();
        pack.fetches(piece);
        pack.brought(piece, &later[part.at..][..part.length]).unwrap();
        if file < 2 {
            pack.mesh("a", 0.01);
            let [piece] = pack.wished()[..] else { panic!("missing level") };
            pack.fetches(piece);
            levels.push_front((file, piece));
        }
        all.push((file.to_string(), pack));
    }

    let priority: Vec<_> = (0..19).rev().map(SkinNumber::new).collect();
    let mut delivered = Vec::new();
    for frame in 0..22 {
        let (pending, wishes) = streaming::take_some(
            &all,
            &mut card,
            &mut levels,
            |(file, piece)| {
                let pack = &all[file].1;
                let (_, part) = pack.piece(piece).unwrap();
                pack.brought(piece, &later[part.at..][..part.length]).unwrap();
                delivered.push(file);
                Some(file)
            },
            |card| priority[card.uploads.len()..].iter().map(|&skin| ((skin, false), 3)).collect(),
            || true, // Even an unlimited time and byte allowance must not drain the burst.
        )
        .unwrap();
        assert!(wishes.is_empty());
        assert_eq!(pending, frame < 21);
        assert_eq!(card.meshes, 19 + (frame + 1).min(2));
        assert_eq!(card.uploads, priority[..frame.saturating_sub(1).min(19) as usize]);
    }
    assert_eq!(delivered, [1, 0]);
    assert!(levels.is_empty());
}
