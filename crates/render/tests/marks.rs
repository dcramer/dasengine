//! Marks lie on the surface, and have relief.

use das_math::{DVec3, Quat, Vec3};
use das_render::{Air, Eye, Gpu, Item, Look, Mark, MarkKind, Picture, Renderer, Scene, wait};

const WIDE: u32 = 240;
const TALL: u32 = 160;

fn renderer() -> Renderer {
    let gpu = wait(Gpu::without_screen())
        .expect("a software renderer is enough. On Ubuntu: apt install mesa-vulkan-drivers");
    Renderer::new(gpu, wgpu::TextureFormat::Rgba8UnormSrgb, WIDE, TALL)
}

/// A pale wall 2 metres ahead, and on its right half a slab that stands out by 30 cm.
fn wall(marks: Vec<Mark>) -> Scene {
    let eye = Eye { turn: Quat::NONE, field_of_view: 0.8, at: DVec3::ZERO };
    let mut scene = Scene { air: Air { haze: 0.0, ..Air::default() }, marks, ..Scene::empty(eye) };
    scene.look = Look { grain: 0.0, even: 0.0, darkest: 0.5, brightest: 0.5, ..Look::default() };
    scene.sky.sun = Vec3::new(-0.8, 0.3, 0.5).direction_or(Vec3::Y);
    let pale = Vec3::new(0.7, 0.7, 0.7);
    let slab = |id, at, size| Item { id, at, size, color: pale, rounding: 0.0, ..Item::default() };
    scene.items = vec![
        slab(1, Vec3::new(0.0, 0.0, -2.1), Vec3::new(6.0, 6.0, 0.2)),
        slab(2, Vec3::new(1.5, 0.0, -1.85), Vec3::new(3.0, 6.0, 0.3)),
    ];
    scene
}

/// Where along the middle row it is dark.
fn dark(marked: &Picture, clean: &Picture) -> Vec<u32> {
    let sum = |p: &Picture, x| p.pixel(x, TALL / 2).iter().map(|v| u32::from(*v)).sum::<u32>();
    (0..WIDE).filter(|x| sum(marked, *x) * 10 < sum(clean, *x) * 6).collect()
}

#[test]
fn a_mark_lies_on_whatever_is_in_its_box() {
    let mut renderer = renderer();
    // Over the step: half of it on the wall and half on the slab.
    let mark = Mark {
        kind: MarkKind::Cross,
        at: Vec3::new(0.0, 0.0, -1.85),
        way: Vec3::Z,
        size: [0.4, 0.4],
        deep: 0.5,
        seed: 1.0,
        alpha: 1.0,
        ..Mark::default()
    };
    let clean = renderer.draw_picture(&wall(Vec::new()), 16).unwrap();
    let marked = renderer.draw_picture(&wall(vec![mark]), 16).unwrap();
    let dark = dark(&marked, &clean);
    let (first, last) = (*dark.first().unwrap(), *dark.last().unwrap());
    // 40 cm to each side of the middle: at 2 m on the wall to the left, and at 1.7 m on the slab to the right.
    let pixels = |metres: f32, far: f32| metres / far / 0.4228 * TALL as f32 / 2.0;
    // The arms of the cross reach to 85 % of the box.
    let (left, right) = (120.0 - pixels(0.34, 2.0), 120.0 + pixels(0.34, 1.7));
    println!("dark from {first} to {last}, and the cross ends at {left:.0} and {right:.0}");
    assert!((first as f32 - left).abs() < 3.0 && (last as f32 - right).abs() < 3.0, "it hangs in the air");
    let beside = Mark { at: Vec3::new(0.0, 0.0, -0.9), deep: 0.2, ..mark };
    let air = renderer.draw_picture(&wall(vec![beside]), 16).unwrap();
    assert!(self::dark(&air, &clean).is_empty(), "a box with no surface in it marks nothing");
}

#[test]
fn a_hole_has_a_lit_and_a_dark_side() {
    let mut renderer = renderer();
    // The same colour as the wall, so that only its relief can be seen. The sun comes from the left.
    let hole = Mark {
        at: Vec3::new(-0.5, 0.0, -2.0),
        way: Vec3::Z,
        size: [0.3, 0.3],
        color: Vec3::new(0.4, 0.4, 0.4),
        alpha: 1.0,
        ..Mark::default()
    };
    let middle = 120.0 - 0.5 / 2.0 / 0.4228 * TALL as f32 / 2.0;
    let radius = 0.3 / 2.0 / 0.4228 * TALL as f32 / 2.0;
    // How much brighter the right side of the pit is than the left, with the sun on one side and then on the other. Its
    // form is the same in both, so only relief can change that.
    let mut share = |sun: f32| {
        let mut scene = wall(vec![hole]);
        // The slab would throw its shadow on the hole.
        scene.items.truncate(1);
        scene.sky.sun = Vec3::new(sun, 0.3, 0.5).direction_or(Vec3::Y);
        let picture = renderer.draw_picture(&scene, 16).unwrap();
        let sum = |from: f32, to: f32| {
            let xs = (middle + from * radius) as u32..(middle + to * radius) as u32;
            let all = xs.flat_map(|x| (TALL / 2 - 4..TALL / 2 + 4).map(move |y| (x, y)));
            all.map(|(x, y)| f32::from(picture.pixel(x, y)[1])).sum::<f32>()
        };
        sum(0.1, 0.5) / sum(-0.5, -0.1)
    };
    let (from_left, from_right) = (share(-0.8), share(0.8));
    println!("right to left: {from_left:.2} with the sun on the left, {from_right:.2} with it on the right");
    assert!(from_left > from_right * 1.3, "the hole is flat: {from_left} and {from_right}");
}

#[test]
fn a_mark_can_point_where_it_wants() {
    let mut renderer = renderer();
    let clean = renderer.draw_picture(&wall(Vec::new()), 8).unwrap();
    let mut wide = |top: Vec3| {
        let arrow = Mark {
            kind: MarkKind::Arrow,
            at: Vec3::new(-0.4, -0.12, -2.0),
            way: Vec3::Z,
            top,
            size: [0.3, 0.3],
            alpha: 1.0,
            seed: 1.0,
            ..Mark::default()
        };
        dark(&renderer.draw_picture(&wall(vec![arrow]), 8).unwrap(), &clean).len()
    };
    let (usual, up, aside) = (wide(Vec3::ZERO), wide(Vec3::Y), wide(Vec3::X));
    println!("across the arrow {usual} pixels, {up} upwards and {aside} to the right");
    assert_eq!(usual, up, "without a wish it points up on a wall");
    assert!(aside.abs_diff(up) > 6);
}

#[test]
fn a_mirror_shows_the_marks_behind_the_eye() {
    let mut renderer = renderer();
    let behind = Item {
        id: 2,
        at: Vec3::new(0.0, 0.0, 2.1),
        size: Vec3::new(8.0, 8.0, 0.2),
        color: Vec3::new(0.7, 0.7, 0.7),
        rounding: 0.0,
        ..Item::default()
    };
    let glass = Item { id: 1, at: Vec3::new(0.0, 0.0, -2.1), roughness: 0.05, metal: 1.0, ..behind };
    let mark = |x: f32| Mark {
        kind: MarkKind::Ring,
        at: Vec3::new(x, 0.0, 2.0),
        way: -Vec3::Z,
        size: [0.5, 0.5],
        deep: 0.2,
        color: Vec3::new(0.02, 0.02, 0.02),
        seed: 1.0,
        alpha: 1.0,
        ..Mark::default()
    };
    let scene = |marks| Scene { items: vec![glass, behind], ..wall(marks) };
    let clean = renderer.draw_picture(&scene(Vec::new()), 16).unwrap();
    let marked = renderer.draw_picture(&scene(vec![mark(0.8)]), 16).unwrap();
    let dark = dark(&marked, &clean);
    let (first, last) = (*dark.first().expect("there is no ring"), *dark.last().unwrap());
    // Its image is 6 m away, and the ring reaches to 86 % of its box.
    let pixel = |metres: f32| 120.0 + metres / 6.0 / 0.4228 * TALL as f32 / 2.0;
    let (left, right) = (pixel(0.8 - 0.43), pixel(0.8 + 0.43));
    println!("dark from {first} to {last}, and the ring from {left:.0} to {right:.0}");
    assert!((first as f32 - left).abs() < 3.0 && (last as f32 - right).abs() < 3.0, "{first} to {last}");
}
