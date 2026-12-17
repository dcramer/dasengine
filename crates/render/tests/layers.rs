//! Materials in layers: edges wear off, snow lies on top, and bricks go in.

use das_math::{DVec3, Quat, Vec3};
use das_model::Model;
use das_render::{Air, Body, Eye, Gpu, Look, Picture, Renderer, Scene, wait};

const WIDE: u32 = 240;
const TALL: u32 = 160;

fn renderer() -> Renderer {
    let gpu = wait(Gpu::without_screen())
        .expect("a software renderer is enough. On Ubuntu: apt install mesa-vulkan-drivers");
    Renderer::new(gpu, wgpu::TextureFormat::Rgba8UnormSrgb, WIDE, TALL)
}

/// A block of one metre, seen from `from` after it was turned.
fn see(renderer: &mut Renderer, material: &str, from: Vec3, turn: Quat) -> Picture {
    let text = format!(
        "fine 0.02\npaint it 0.4 0.4 0.4 rough 0.8 material {material}\nbone all at 0 0 0\n\
         box all it at 0 0 0 size 1 1 1 round 0.03\n"
    );
    let mesh = renderer.add_mesh(&Model::read(&text).unwrap().mesh(1.0));
    let eye = Eye { turn: Quat::facing(-from, Vec3::Y), field_of_view: 0.8, at: DVec3::ZERO };
    let mut scene = Scene { air: Air { haze: 0.0, ..Air::default() }, ..Scene::empty(eye) };
    scene.look = Look { grain: 0.0, even: 0.0, darkest: 0.5, brightest: 0.5, ..Look::default() };
    scene.sky.sun = Vec3::new(0.3, 0.7, 0.6).direction_or(Vec3::Y);
    scene.bodies = vec![Body { id: 1, mesh, at: -from, turn, ..Body::default() }];
    renderer.draw_picture(&scene, 16).unwrap()
}

/// The mean colour of a small square.
fn mean(picture: &Picture, x: u32, y: u32, half: u32) -> [f32; 3] {
    let mut sum = [0.0; 3];
    for (x, y) in (y - half..=y + half).flat_map(|y| (x - half..=x + half).map(move |x| (x, y))) {
        picture.pixel(x, y).iter().zip(&mut sum).for_each(|(part, sum)| *sum += f32::from(*part));
    }
    sum.map(|sum| sum / ((2 * half + 1) * (2 * half + 1)) as f32)
}

#[test]
fn paint_wears_off_at_edges_and_not_in_the_middle() {
    let picture = see(&mut renderer(), "rusty", Vec3::new(0.0, 0.0, 1.9), Quat::NONE);
    let redness = |x, y, half| {
        let [r, g, b] = mean(&picture, x, y, half);
        r / (g + b).max(1.0) * 2.0
    };
    let middle = redness(WIDE / 2, TALL / 2, 25);
    // From the middle to the right until the block ends, and the reddest there is.
    let edge = (WIDE / 2 + 40..WIDE - 4).map(|x| redness(x, TALL / 2, 1)).fold(0.0, f32::max);
    println!("redness: {middle:.2} in the middle, {edge:.2} at the edge");
    assert!(edge > 1.7, "no rust at the edge: {edge}");
    assert!(middle < 1.35, "rust in the middle of a side: {middle}");
}

#[test]
fn snow_lies_on_what_is_up_now() {
    let mut renderer = renderer();
    let from = Vec3::new(0.0, 1.5, 1.7);
    // Standing, and lying on its back.
    for turn in [Quat::NONE, Quat::around(Vec3::X, std::f32::consts::FRAC_PI_2)] {
        let picture = see(&mut renderer, "snowy", from, turn);
        let light = |y| mean(&picture, WIDE / 2, y, 6).iter().sum::<f32>() / 3.0;
        let (top, side) = (light(TALL * 38 / 100), light(TALL * 70 / 100));
        println!("top {top:.0}, side {side:.0}");
        assert!(top > side * 1.5, "snow is not on top: {top} against {side}");
    }
}

#[test]
fn bricks_go_in_when_seen_from_the_side() {
    let mut renderer = renderer();
    // Only the front of the block is in these rows.
    // The same pattern once deep and once flat. Straight on they are alike, and aslant near bricks hide the joints.
    let mut differ = |from: Vec3| {
        let [deep, flat] = ["brickwork", "brick"].map(|name| see(&mut renderer, name, from, Quat::NONE));
        let rows = |picture: &Picture| -> Vec<f32> {
            (TALL / 2..TALL / 2 + 40).map(|y| mean(picture, WIDE / 2, y, 0)[0]).collect()
        };
        let (deep, flat) = (rows(&deep), rows(&flat));
        let mean = |list: &[f32]| list.iter().sum::<f32>() / list.len() as f32;
        let (a, b) = (mean(&deep), mean(&flat));
        let spread = flat.iter().map(|v| (v - b).abs()).sum::<f32>();
        deep.iter().zip(&flat).map(|(x, y)| (x - a - (y - b)).abs()).sum::<f32>() / spread
    };
    let (straight, aslant) = (differ(Vec3::new(0.0, 0.0, 1.6)), differ(Vec3::new(0.0, 1.2, 1.5)));
    println!("straight on {straight:.2} of the pattern moves, aslant {aslant:.2}");
    assert!(aslant > straight * 1.5 && aslant > 0.16, "bricks are painted on: {straight} and {aslant}");
}

#[test]
fn a_games_own_material_is_drawn() {
    let mut own = das_model::layers::Materials::default();
    own.add("material grass-top on plain\n top plain 1 color 0.02 0.6 0.02").unwrap();
    let mut renderer = renderer();
    renderer.set_materials(&own);
    let text = "fine 0.02\npaint it 0.4 0.4 0.4 rough 0.8 material grass-top\nbone all at 0 0 0\n\
                box all it at 0 0 0 size 1 1 1 round 0.03\n";
    let mesh = renderer.add_mesh(&Model::read_with(text, &own).unwrap().mesh(1.0));
    let from = Vec3::new(0.0, 1.9, 0.6);
    let eye = Eye { turn: Quat::facing(-from, Vec3::Y), field_of_view: 0.8, at: DVec3::ZERO };
    let mut scene = Scene { air: Air { haze: 0.0, ..Air::default() }, ..Scene::empty(eye) };
    scene.sky.sun = Vec3::Y;
    scene.bodies = vec![Body { id: 1, mesh, at: -from, ..Body::default() }];
    let picture = renderer.draw_picture(&scene, 8).unwrap();
    let [r, g, b] = mean(&picture, WIDE / 2, TALL / 2, 10);
    assert!(g > r * 1.5 && g > b * 1.5, "the top should be green, and it is {r} {g} {b}");
}
