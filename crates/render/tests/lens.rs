//! How a picture is developed: what is in focus, what moves, what is bright, and the smallest shadows.

use das_math::{DVec3, Quat, Vec3};
use das_render::{Air, Eye, Gpu, Item, Look, Picture, Renderer, Scene, wait};

const WIDE: u32 = 320;
const TALL: u32 = 180;

fn renderer() -> Renderer {
    let gpu = wait(Gpu::without_screen())
        .expect("a software renderer is enough. On Ubuntu: apt install mesa-vulkan-drivers");
    Renderer::new(gpu, wgpu::TextureFormat::Rgba8UnormSrgb, WIDE, TALL)
}

/// Only the light of the sky, a plain look, and always the same brightness.
fn scene(items: Vec<Item>) -> Scene {
    let eye = Eye { turn: Quat::NONE, field_of_view: 1.0, at: DVec3::ZERO };
    let mut scene = Scene { air: Air { haze: 0.0, ..Air::default() }, items, ..Scene::empty(eye) };
    let plain = Look { even: 0.0, trace: 0.0, grain: 0.0, corners: 0.0, glow: 0.0, ..Look::default() };
    scene.look = Look { darkest: 0.5, brightest: 0.5, ..plain };
    scene
}

fn block(at: Vec3, size: Vec3, bright: f32) -> Item {
    Item { at, size, color: Vec3::new(bright, bright, bright), roughness: 1.0, ..Item::default() }
}

fn green(picture: &Picture, x: u32, y: u32) -> i32 {
    i32::from(picture.pixel(x, y)[1])
}

/// Over how many pixels an edge along a row goes from dark to bright.
fn edge_width(picture: &Picture, xs: std::ops::Range<u32>, y: u32) -> usize {
    let row: Vec<i32> = xs.map(|x| green(picture, x, y)).collect();
    let (low, high) = (*row.iter().min().unwrap(), *row.iter().max().unwrap());
    assert!(high > low + 30, "there is no edge: from {low} to {high}");
    let part = |share: i32| low + (high - low) * share / 10;
    row.iter().filter(|light| (part(1)..part(9)).contains(light)).count()
}

#[test]
fn what_is_in_focus_is_sharp_and_the_rest_is_soft() {
    // A post at 2 m on the left, and one at 20 m on the right, both before something bright.
    let near = block(Vec3::new(-1.0, 0.0, -2.0), Vec3::new(0.8, 4.0, 0.1), 0.02);
    let far = block(Vec3::new(10.0, 0.0, -20.0), Vec3::new(8.0, 40.0, 0.1), 0.02);
    // It shines by itself, so that nothing near it gives it an edge of its own.
    let wall = Item { glow: 1.0, ..block(Vec3::new(0.0, 0.0, -21.0), Vec3::new(80.0, 40.0, 0.1), 0.5) };
    let mut renderer = renderer();
    let mut widths = |focus, soft| {
        let mut scene = scene(vec![near, far, wall]);
        (scene.look.focus, scene.look.soft) = (focus, soft);
        scene.sky.sun_strength = 0.0;
        let picture = renderer.draw_picture(&scene, 16).unwrap();
        // The inner edge of each.
        [edge_width(&picture, 60..130, 90), edge_width(&picture, 180..250, 90)]
    };
    let (sharp, on_near, on_far) = (widths(2.0, 0.0), widths(2.0, 16.0), widths(20.0, 16.0));
    println!(
        "pixels from dark to bright, near and far: no lens {sharp:?}, on 2 m {on_near:?}, on 20 m {on_far:?}"
    );
    assert!(on_near[0] <= sharp[0] + 1 && on_far[1] <= sharp[1] + 1, "what is in focus got soft");
    assert!(on_near[1] >= sharp[1] + 4, "far away it should be soft: {on_near:?} against {sharp:?}");
    assert!(on_far[0] >= sharp[0] + 4, "close by it should be soft: {on_far:?} against {sharp:?}");
}

#[test]
fn what_moves_leaves_a_trace_and_what_stands_does_not() {
    // One goes to the right, 8 pixels a picture. The other stands.
    let goes = Item { id: 1, ..block(Vec3::new(-3.0, 1.0, -6.0), Vec3::new(1.0, 1.2, 0.2), 0.02) };
    let stands = Item { id: 2, ..block(Vec3::new(0.0, -1.0, -6.0), Vec3::new(1.0, 1.2, 0.2), 0.02) };
    let wall = Item { id: 3, ..block(Vec3::new(0.0, 0.0, -8.0), Vec3::new(40.0, 30.0, 0.1), 0.9) };
    let mut renderer = renderer();
    let mut widths = |trace| {
        let mut scene = scene(vec![goes, stands, wall]);
        scene.look.trace = trace;
        let step = 8.0 * 6.0 * 2.0 * 0.5463 / TALL as f32;
        let film = |i: u32, scene: &mut Scene| scene.items[0].at.x = -3.0 + step * i as f32;
        let picture = renderer.draw_film(&scene, 16, film).unwrap();
        let at = |x: f32| (WIDE as f32 / 2.0 + x / 6.0 / 0.5463 * TALL as f32 / 2.0) as u32;
        let front = at(-3.0 + step * 16.0 + 0.5);
        [
            edge_width(&picture, front - 14..front + 14, 63),
            edge_width(&picture, at(0.5) - 14..at(0.5) + 14, 117),
        ]
    };
    let (closed, open) = (widths(0.0), widths(0.8));
    println!("pixels from dark to bright, of what goes and what stands: {closed:?} without, {open:?} with");
    assert!(open[0] >= closed[0] + 2, "what moves is as sharp as before: {open:?} against {closed:?}");
    assert!(open[1] <= closed[1] + 1, "what stands got soft: {open:?} against {closed:?}");
}

#[test]
fn a_bright_window_and_a_dark_room_can_both_be_seen() {
    let mut renderer = renderer();
    // On the left something that shines, on the right a dark wall with a darker post.
    let bright =
        |x: f32, glow| Item { glow, ..block(Vec3::new(x, 0.0, -5.0), Vec3::new(1.6, 6.0, 0.1), 0.8) };
    let wall = block(Vec3::new(3.0, 0.0, -5.0), Vec3::new(5.4, 6.0, 0.1), 0.10);
    let post = block(Vec3::new(3.0, 0.0, -4.9), Vec3::new(1.0, 6.0, 0.1), 0.05);
    let mut seen = |even| {
        let mut scene = scene(vec![bright(-3.4, 8.0), bright(-1.8, 20.0), wall, post]);
        scene.sky.sun_strength = 0.0;
        scene.look.even = even;
        let picture = renderer.draw_picture(&scene, 16).unwrap();
        let at = |x: f32| (WIDE as f32 / 2.0 + x / 5.0 / 0.5463 * TALL as f32 / 2.0) as u32;
        [-3.4, -1.8, 1.4, 3.0].map(|x| green(&picture, at(x), 90))
    };
    let (plain, evened) = (seen(0.0), seen(0.7));
    println!("bright, brighter, dark, darker: {plain:?}, and evened out {evened:?}");
    let steps = |s: [i32; 4]| (s[1] - s[0], s[2] - s[3]);
    assert!(steps(evened).0 > steps(plain).0 + 5, "bright parts still burn out: {plain:?}, then {evened:?}");
    assert!(steps(evened).1 > steps(plain).1, "dark parts are still lost: {plain:?}, then {evened:?}");
    assert!(evened[1] > evened[2] + 40, "what is brighter has to stay brighter: {evened:?}");
}

#[test]
fn small_things_stand_on_the_ground() {
    let floor = block(Vec3::new(0.0, -1.05, -2.0), Vec3::new(20.0, 0.1, 20.0), 0.5);
    // Two centimetres high. The sun comes from the left, so its shadow is right of it.
    let slat = block(Vec3::new(0.0, -0.99, -2.0), Vec3::new(0.05, 0.02, 1.0), 0.5);
    let mut renderer = renderer();
    let mut beside = |items| {
        let mut scene = scene(items);
        scene.eye.turn = Quat::around(Vec3::X, -0.46);
        scene.sky.sun = Vec3::new(-1.0, 0.6, 0.0).direction_or(Vec3::Y);
        let picture = renderer.draw_picture(&scene, 24).unwrap();
        // The darkest right of the slat, and as a comparison further away.
        let darkest = (161..176).map(|x| green(&picture, x, 90)).min().unwrap();
        (darkest, green(&picture, 230, 90))
    };
    let (with, without) = (beside(vec![floor, slat]), beside(vec![floor]));
    println!("beside the slat and further away: {with:?}. Without it: {without:?}");
    assert!(without.0 + 6 > without.1, "an empty floor has shadows on it: {without:?}");
    assert!(with.0 + 35 < without.0, "a small thing has no shadow: {with:?} against {without:?}");
}

#[test]
fn a_mirror_shows_the_same_picture_the_other_way_round() {
    // Something else on every side, one thing that shines, and a look that differs from the middle to the corners.
    let ball = |at, color| Item { at, color, rounding: 0.5, ..Item::default() };
    let items = vec![
        ball(Vec3::new(-1.6, 0.4, -4.0), Vec3::new(0.9, 0.05, 0.05)),
        ball(Vec3::new(1.1, -0.5, -3.0), Vec3::new(0.05, 0.05, 0.9)),
        Item { glow: 4.0, ..block(Vec3::new(2.4, 1.0, -5.0), Vec3::new(0.4, 0.4, 0.4), 0.9) },
        block(Vec3::new(0.0, -1.5, -5.0), Vec3::new(20.0, 0.1, 20.0), 0.4),
    ];
    let mut usual = scene(items);
    usual.look = Look { corners: 0.5, glow: 0.1, even: 0.4, sharpness: 0.2, ..usual.look };
    let flipped = Scene { flip_x: true, ..usual.clone() };
    let mut renderer = renderer();
    let before = renderer.draw_picture(&usual, 12).unwrap();
    let after = renderer.draw_picture(&flipped, 12).unwrap();
    // It changes at once, without a trace of how it was.
    let turned = renderer.draw_film(&usual, 12, |i, scene| scene.flip_x = i == 12).unwrap();
    assert!(before.pixels != after.pixels, "nothing was flipped");
    for (name, picture) in [("from the start", &after), ("in the last picture", &turned)] {
        let off = (0..TALL).flat_map(|y| (0..WIDE).map(move |x| (x, y))).map(|(x, y)| {
            let (own, other) = (before.pixel(x, y), picture.pixel(WIDE - 1 - x, y));
            own.iter().zip(other).map(|(a, b)| a.abs_diff(b)).max().unwrap_or(0)
        });
        let worst = off.max().unwrap();
        assert!(worst <= 1, "flipped {name}, a pixel differs by {worst} of 255");
    }
}
