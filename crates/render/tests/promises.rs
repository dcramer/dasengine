//! Real pictures, drawn without a screen. In WSL that is a software renderer, which is slow but exact.

use das_asset as skins;
use das_math::{DVec3, Quat, Vec3, cos, sin};
use das_render::{
    Air, Atmosphere, Body, Clouds, Copied, Copies, CopyKind, Eye, GROUND, Globe, Gpu, Item, Jet, Light, Look,
    Mesh, MeshId, MeshPoint, Pack, Packed, Picture, Puff, Rain, Renderer, Rough, RoughPart, Scene, Sea,
    SpeckKind, named, wait,
};
use std::sync::Arc;

fn draw(scenes: &[Scene]) -> Vec<Picture> {
    let gpu = wait(Gpu::without_screen())
        .expect("a software renderer is enough. On Ubuntu: apt install mesa-vulkan-drivers");
    let mut renderer = Renderer::new(gpu, wgpu::TextureFormat::Rgba8UnormSrgb, 160, 90);
    scenes.iter().map(|scene| renderer.draw_picture(scene, 12).unwrap()).collect()
}

fn ball(at: Vec3, color: Vec3) -> Item {
    let size = Vec3::new(1.0, 1.0, 1.0);
    Item { at, size, rounding: 0.5, color, ..Item::default() }
}

fn scene(items: Vec<Item>) -> Scene {
    let eye = Eye { turn: Quat::NONE, field_of_view: 1.0, at: DVec3::ZERO };
    // Without the taste of the default look, which may change.
    let look = Look { contrast: 1.0, even: 0.0, ..Look::default() };
    Scene { air: Air { haze: 0.0, ..Air::default() }, items, look, ..Scene::empty(eye) }
}

const RED: Vec3 = Vec3::new(0.9, 0.05, 0.05);
const GREEN: Vec3 = Vec3::new(0.05, 0.8, 0.05);
const DARK: Vec3 = Vec3::new(0.1, 0.1, 0.1);

fn is_red([r, g, b]: [u8; 3]) -> bool {
    r > 60 && u16::from(r) > u16::from(g) * 2 && u16::from(r) > u16::from(b) * 2
}

#[test]
fn a_highlighted_thing_glows_at_its_edges_and_stays_behind_walls() {
    // A round item between two copies of one mesh. The right one is moved by a bone.
    let mut plain = scene(vec![ball(-Vec3::Z * 2.0, DARK)]);
    plain.sky.strength = 0.0;
    plain.sky.sun_strength = 0.0;
    plain.look.adapts = 0.0;
    plain.look.grain = 0.0;
    plain.look.glow = 0.0;
    let mesh = MeshId::made(1);
    plain.meshes.push((mesh, Some(Arc::new(square(DARK)))));
    plain.bones.push([[1.0, 0.0, 0.0, 0.75], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0]]);
    // See both squares at a grazing angle so that each shows its own rim colour.
    let turn = Quat::around(Vec3::X, 1.1);
    plain.bodies = vec![
        Body { mesh, turn, at: Vec3::new(-1.0, 0.0, -2.0), ..Body::default() },
        Body { mesh, turn, at: Vec3::new(0.25, 0.0, -2.0), bones: 0..1, ..Body::default() },
    ];
    let mut lit = plain.clone();
    lit.items[0].highlight = Vec3::new(0.85, 0.72, 0.45);
    // Keep primary colours below the shoulder of the tone curve, where they turn white.
    lit.bodies[0].highlight = RED * 0.17;
    lit.bodies[1].highlight = GREEN * 0.17;
    let mut off = lit.clone();
    off.items[0].highlight = Vec3::ZERO;
    for body in &mut off.bodies {
        body.highlight = Vec3::ZERO;
    }
    let behind_wall = |mut scene: Scene| {
        scene.items.push(Item { at: -Vec3::Z, size: Vec3::new(2.0, 1.0, 0.1), ..Item::default() });
        scene
    };
    let pictures = draw(&[plain.clone(), lit.clone(), off, behind_wall(plain), behind_wall(lit)]);
    assert_eq!(pictures[0], pictures[2], "turning the highlight off should restore the whole picture");
    assert_eq!(pictures[3], pictures[4], "the wall should hide every highlighted pixel");
    let gain = |x, y, channel: usize| {
        i16::from(pictures[1].pixel(x, y)[channel]) - i16::from(pictures[0].pixel(x, y)[channel])
    };
    // With this field of view the ball extends about 21 pixels either side of centre.
    let (face, inside, rim) = (gain(80, 45, 0), gain(95, 45, 0), gain(99, 45, 0));
    println!("red gained {face} at the centre, {inside} three quarters out and {rim} at the rim");
    assert_eq!(face, 0, "the face should keep its colour");
    assert_eq!(inside, 0, "keep the glow close to the edge");
    assert!(rim > face + 50, "the rim should stand out against the face");
    for (x, channel) in [(39, 0), (121, 1)] {
        assert_eq!(pictures[0].pixel(x, 45), pictures[1].pixel(x, 45));
        let y = (30..60).max_by_key(|&y| gain(x, y, channel)).unwrap();
        let (own, other) = (gain(x, y, channel), gain(x, y, 1 - channel));
        println!("rim at {x}, {y} gained {own} in its own channel and {other} in the other");
        assert!(own > 30 && other < 10, "each mesh should keep its own rim colour");
    }
}

#[test]
fn a_slanting_panel_keeps_its_colour_up_to_the_outline() {
    let mesh = MeshId::made(1);
    let mut plain = scene(Vec::new());
    plain.meshes.push((mesh, Some(Arc::new(square(Vec3::new(0.45, 0.28, 0.16))))));
    plain.bodies.push(Body {
        mesh,
        at: -Vec3::Z * 2.0,
        turn: Quat::around(Vec3::Y, 1.25),
        scale: Vec3::new(2.0, 1.5, 1.0),
        ..Body::default()
    });
    plain.sky.sun_strength = 0.0;
    plain.look.grain = 0.0;
    let mut lit = plain.clone();
    lit.bodies[0].highlight = Vec3::new(0.85, 0.72, 0.45);
    let covered = |mut scene: Scene| {
        scene.items.push(Item { at: -Vec3::Z * 0.7, size: Vec3::new(2.0, 1.0, 0.1), ..Item::default() });
        scene
    };
    let glass = |mut scene: Scene| {
        scene.bodies[0].clear = 0.7;
        scene
    };
    let pictures = draw(&[
        plain.clone(),
        lit.clone(),
        covered(plain.clone()),
        covered(lit.clone()),
        glass(plain),
        glass(lit),
    ]);
    assert_eq!(pictures[2], pictures[3], "a wall should hide the entire outline");
    let luma = |[r, g, b]: [u8; 3]| 0.2126 * f32::from(r) + 0.7152 * f32::from(g) + 0.0722 * f32::from(b);
    for (before, after) in [(&pictures[0], &pictures[1]), (&pictures[4], &pictures[5])] {
        let gain = |x, y| luma(after.pixel(x, y)) - luma(before.pixel(x, y));
        let interior = (60..85).flat_map(|x| (30..60).map(move |y| gain(x, y).abs())).fold(0.0, f32::max);
        let edge = (40..60).map(|x| gain(x, 45)).fold(0.0, f32::max);
        let width = (40..60).filter(|&x| gain(x, 45) > 2.0).count();
        println!(
            "oblique panel: largest interior luma change {interior:.2}, edge gain {edge:.2} over {width} pixels"
        );
        assert!(interior <= 1.0, "the flat face must retain its shading");
        assert!(edge > 70.0 && width == 2, "only two pixels inside the silhouette should light up");
    }
}

#[test]
fn blur_softens_a_sharp_edge_at_every_distance() {
    let mesh = MeshId::made(1);
    let mut plain = scene(Vec::new());
    plain.sky.strength = 0.0;
    plain.sky.sun_strength = 0.0;
    plain.look =
        Look { adapts: 0.0, grain: 0.0, corners: 0.0, sharpness: 0.0, glow: 0.0, trace: 0.0, ..plain.look };
    plain.items.push(Item {
        at: -Vec3::Z * 24.0,
        size: Vec3::new(60.0, 32.0, 0.1),
        color: Vec3::new(0.8, 0.8, 0.8),
        glow: 1.0,
        ..Item::default()
    });
    plain.meshes.push((mesh, Some(Arc::new(square(Vec3::ZERO)))));
    for (side, distance) in [(-1.0, 2.0), (1.0, 20.0)] {
        plain.bodies.push(Body {
            mesh,
            at: Vec3::new(side * 0.5, 0.0, -1.0) * distance,
            scale: Vec3::new(0.5, 0.5, 1.0) * distance,
            ..Body::default()
        });
    }
    let gpu = wait(Gpu::without_screen()).unwrap();
    let mut renderer = Renderer::new(gpu, wgpu::TextureFormat::Rgba8UnormSrgb, 320, 180);
    let mut draw = |blur| {
        plain.look.blur = blur;
        renderer.draw_picture(&plain, 3).unwrap()
    };
    let sharp = draw(0.0);
    let soft = draw(0.05);
    assert_eq!(sharp, draw(0.0001), "a negligible blur should leave no trace");
    let white = sharp.pixel(160, 90)[1];
    assert!(white.abs_diff(soft.pixel(160, 90)[1]) <= 1, "a uniformly lit area must stay as bright");
    for x in [78, 242] {
        assert!(white > 150 && sharp.pixel(x, 90)[1] < 10);
        let width = |picture: &Picture, horizontal| {
            (20..65)
                .filter(|&i| {
                    let [_, green, _] =
                        if horizontal { picture.pixel(x + i, 90) } else { picture.pixel(x, 90 + i) };
                    (white / 10..white - white / 10).contains(&green)
                })
                .count()
        };
        let widths = |p| [width(p, true), width(p, false)];
        let (before, after) = (widths(&sharp), widths(&soft));
        println!("10–90% edge widths at x={x}, across and down: {before:?} sharp, {after:?} blurred");
        assert!(before.into_iter().all(|w| w <= 2));
        assert!(after.into_iter().all(|w| (8..=15).contains(&w)));
        assert!(after[0].abs_diff(after[1]) <= 1, "a point should spread into a circle");
    }
}

#[test]
fn a_point_of_light_is_round_and_a_wall_hides_it() {
    let light = Puff {
        kind: das_render::PuffKind::Point,
        at: -Vec3::Z * 5.0,
        size: 1.5,
        color: RED,
        glow: 1.5,
        ..Puff::default()
    };
    let mut open = scene(Vec::new());
    open.sky.strength = 0.;
    open.sky.sun_strength = 0.;
    open.look.adapts = 0.;
    open.look.grain = 0.;
    open.puffs.push(light);
    let mut blocked = open.clone();
    blocked.items.push(ball(-Vec3::Z * 2., DARK));
    let pictures = draw(&[open, blocked]);
    let red = |x, y| pictures[0].pixel(x, y)[0];
    assert!(is_red(pictures[0].pixel(80, 45)));
    assert!(red(80, 45) > red(92, 45) && red(92, 45) > red(103, 45));
    let ring = [red(92, 45), red(67, 45), red(80, 57), red(80, 32)];
    assert!(ring.iter().max().unwrap() - ring.iter().min().unwrap() < 10, "{ring:?}");
    assert!(!is_red(pictures[1].pixel(80, 45)));
}

#[test]
fn a_sharp_zoom_or_turn_starts_with_a_fresh_picture() {
    let gpu = wait(Gpu::without_screen()).unwrap();
    let mut renderer = Renderer::new(gpu, wgpu::TextureFormat::Rgba8UnormSrgb, 160, 90);
    // A point against the sky has sharp detail without any settling indirect light.
    let mut view = scene(Vec::new());
    view.puffs.push(Puff {
        kind: das_render::PuffKind::Point,
        at: Vec3::new(0.15, 0.1, -8.0),
        size: 0.5,
        glow: 1.5,
        color: RED,
        ..Puff::default()
    });
    view.sky.sun_strength = 0.0;
    view.sky.stars = 0.0;
    view.look.grain = 0.0;
    view.sky.strength = 0.1;
    view.eye.field_of_view = 0.6;
    // draw_picture calls forget. Take this reference before the eye has seen any light.
    let fresh = renderer.draw_picture(&view, 0).unwrap();
    let flip = Quat::around(Vec3::Z, std::f32::consts::PI);
    for (field, turn) in [(1.2, Quat::NONE), (0.1, Quat::NONE), (0.6, flip)] {
        // A bright sky before the cut would leave the new picture underexposed.
        let switched = renderer
            .draw_film(&view, 3, |i, scene| {
                scene.seconds = 0.25 - f64::from(3 - i) / 60.0;
                if i < 3 {
                    scene.eye.field_of_view = field;
                    scene.eye.turn = turn;
                    scene.sky.strength = 4.0;
                } else {
                    scene.eye = view.eye;
                    scene.sky = view.sky;
                }
            })
            .unwrap();
        assert!(switched == fresh, "history survived the cut from field {field} and turn {turn:?}");
    }
}

#[test]
fn specks_survive_a_zoom_or_turn_but_not_a_teleport() {
    let gpu = wait(Gpu::without_screen()).unwrap();
    let mut renderer = Renderer::new(gpu, wgpu::TextureFormat::Rgba8UnormSrgb, 160, 90);
    let mut view = scene(Vec::new());
    view.sky.strength = 0.0;
    view.sky.sun_strength = 0.0;
    view.sky.stars = 0.0;
    view.look.adapts = 0.0;
    view.jets.push(Jet {
        id: 1,
        kind: Arc::new(SpeckKind {
            burst: 1.0,
            speed: [0.0; 2],
            size: [0.3; 2],
            color: [RED; 2],
            glow: [1.0; 2],
            ..SpeckKind::default()
        }),
        at: -Vec3::Z * 4.0,
        way: Vec3::Y,
        moves: Vec3::ZERO,
        pull: Vec3::ZERO,
        power: 1.0,
    });
    // Only the original speck can light up the centre after the source is gone.
    let mut visible = |eye| {
        let picture = renderer
            .draw_film(&view, 1, |i, scene| {
                if i == 1 {
                    scene.jets.clear();
                    scene.eye = eye;
                }
            })
            .unwrap();
        is_red(picture.pixel(80, 45))
    };
    assert!(visible(Eye { field_of_view: 0.25, ..view.eye }));
    assert!(visible(Eye { turn: Quat::around(Vec3::Z, std::f32::consts::PI), ..view.eye }));
    // Jump straight back so any surviving speck would still be centred.
    assert!(!visible(Eye { at: DVec3::Z * 16.0, ..view.eye }));
}

#[test]
fn things_are_where_they_should_be() {
    let turned = |turn| Scene {
        eye: Eye { turn, ..scene(Vec::new()).eye },
        ..scene(vec![ball(Vec3::new(-5.0, 0.0, 0.0), RED)])
    };
    let pictures = draw(&[
        scene(vec![ball(Vec3::new(1.5, 0.7, -5.0), RED)]),
        scene(vec![ball(Vec3::new(0.0, 0.0, 5.0), RED)]),
        // Listed first or last, the nearer one hides the other.
        scene(vec![ball(Vec3::new(0.0, 0.0, -4.0), RED), ball(Vec3::new(0.0, 0.0, -6.0), GREEN)]),
        scene(vec![ball(Vec3::new(0.0, 0.0, -6.0), GREEN), ball(Vec3::new(0.0, 0.0, -4.0), RED)]),
        turned(Quat::around(Vec3::Y, std::f32::consts::FRAC_PI_2)),
    ]);
    // 45 pixels up is half of 1 radian at one metre: tan(0.5) = 0.546.
    let at = |x: f32, y: f32| (80 + (x / 0.546 * 45.0) as i32, 45 - (y / 0.546 * 45.0) as i32);
    let (x, y) = at(1.5 / 5.0, 0.7 / 5.0);
    println!("right and up: {:?}", pictures[0].pixel(x as u32, y as u32));
    assert!(is_red(pictures[0].pixel(x as u32, y as u32)), "right and up is where it should be");
    assert!(
        !is_red(pictures[0].pixel(160 - x as u32, y as u32))
            && !is_red(pictures[0].pixel(x as u32, 90 - y as u32))
    );
    assert!(
        !pictures[1].pixels.chunks(4).any(|p| is_red([p[0], p[1], p[2]])),
        "behind the eye cannot be seen"
    );
    assert!(is_red(pictures[2].pixel(80, 45)) && is_red(pictures[3].pixel(80, 45)));
    assert!(is_red(pictures[4].pixel(80, 45)), "turned left, we see what is on the left");
}

#[test]
fn shadows_fall_away_from_the_sun() {
    let floor = Item {
        at: Vec3::new(0.0, -2.0, -6.0),
        size: Vec3::new(30.0, 0.2, 30.0),
        rounding: 0.01,
        ..ball(Vec3::ZERO, Vec3::new(0.7, 0.7, 0.7))
    };
    let mut lit = scene(vec![floor, ball(Vec3::new(0.0, 0.0, -6.0), GREEN)]);
    lit.sky.sun = Vec3::new(1.0, 1.0, 0.0).direction_or(Vec3::Y);
    lit.eye.turn = Quat::around(Vec3::X, -0.3);
    let empty = Scene { items: vec![floor], ..lit.clone() };
    let pictures = draw(&[lit, empty]);
    let brightness = |picture: &Picture, at: Vec3| {
        let v = Quat::around(Vec3::X, 0.3).turn(at);
        let (x, y) = (80.0 + v.x / -v.z / 0.546 * 45.0, 45.0 - v.y / -v.z / 0.546 * 45.0);
        i32::from(picture.pixel(x as u32, y as u32)[1])
    };
    let (shaded, lit) = (Vec3::new(-1.9, -1.9, -6.0), Vec3::new(1.9, -1.9, -6.0));
    assert!(
        brightness(&pictures[0], shaded) + 40 < brightness(&pictures[1], shaded),
        "no shadow away from the sun"
    );
    assert!(
        (brightness(&pictures[0], lit) - brightness(&pictures[1], lit)).abs() < 12,
        "a shadow towards the sun"
    );
}

#[test]
fn smoke_is_bright_in_the_sun_and_dark_in_a_shadow() {
    let smoke = |sun: Vec3, roof: bool| {
        // High above the smoke and out of sight, a little towards the sun.
        let roof = roof.then(|| Item {
            at: Vec3::new(0.0, 6.0, -6.0),
            size: Vec3::new(14.0, 0.4, 14.0),
            rounding: 0.01,
            ..ball(Vec3::ZERO, DARK)
        });
        let mut scene = scene(roof.into_iter().collect());
        scene.sky.sun = sun.direction_or(Vec3::Y);
        let puff = Puff {
            at: Vec3::new(0.0, 0.0, -6.0),
            size: 2.0,
            alpha: 1.0,
            color: DARK * 5.0,
            ..Puff::default()
        };
        scene.puffs = vec![puff; 4];
        scene
    };
    let above = Vec3::new(0.1, 1.0, 0.0);
    let pictures = draw(&[
        smoke(above, false),
        smoke(above, true),
        smoke(Vec3::new(0.0, 0.5, -1.0), false),
        smoke(Vec3::new(0.0, 0.5, 1.0), false),
    ]);
    let [open, shaded, before, behind] = [0, 1, 2, 3].map(|i| i32::from(pictures[i].pixel(80, 45)[1]));
    println!(
        "in the sun {open}, in a shadow {shaded}, before the sun {before}, with the sun behind us {behind}"
    );
    assert!(open > shaded + 15, "in the sun it is {open}, and in a shadow {shaded}");
    assert!(before > behind + 15, "before the sun it is {before}, and on the other side {behind}");
}

#[test]
fn an_eye_inside_of_smoke_still_sees_and_smoke_before_it_hides() {
    let wall = Item {
        at: Vec3::new(0.0, 0.0, -9.0),
        size: Vec3::new(30.0, 30.0, 0.2),
        rounding: 0.01,
        ..ball(Vec3::ZERO, Vec3::new(0.7, 0.7, 0.7))
    };
    let look = |far: Option<f32>| {
        let mut scene = scene(vec![wall]);
        scene.sky.sun = Vec3::new(0.2, 0.6, 1.0).direction_or(Vec3::Y);
        let puff = |far: f32| Puff {
            at: Vec3::new(0.0, 0.0, -far),
            size: 1.5,
            alpha: 0.85,
            color: DARK,
            ..Puff::default()
        };
        scene.puffs = far.map_or(Vec::new(), |far| vec![puff(far); 3]);
        scene
    };
    let pictures = draw(&[look(None), look(Some(0.6)), look(Some(3.0))]);
    let [clear, inside, before] = [0, 1, 2].map(|i| i32::from(pictures[i].pixel(80, 45)[1]));
    println!("clear {clear}, inside of smoke {inside}, smoke before the wall {before}");
    assert!(inside * 2 > clear, "inside of smoke the wall is {inside}, and without any {clear}");
    assert!(before * 3 < clear, "smoke hides nothing: {before}, and without any {clear}");
}

#[test]
fn smoke_throws_a_shadow_as_deep_as_it_is_thick() {
    let under = |alpha: f32| {
        let floor = Item {
            at: Vec3::new(0.0, -2.0, -6.0),
            size: Vec3::new(30.0, 0.2, 30.0),
            rounding: 0.01,
            ..ball(Vec3::ZERO, DARK * 8.0)
        };
        let mut scene = scene(vec![floor]);
        scene.eye.turn = Quat::around(Vec3::X, -0.4);
        scene.sky.sun = Vec3::new(0.0, 1.0, 0.05).direction_or(Vec3::Y);
        // High above, where the eye does not see it. All of them together let very little through.
        let puff = Puff { at: Vec3::new(0.0, 8.0, -6.0), size: 3.0, alpha, ..Puff::default() };
        scene.puffs = (0..4).map(|i| Puff { seed: i as f32 * 0.37, ..puff }).collect();
        scene.look.even = 0.0;
        (scene.look.darkest, scene.look.brightest) = (0.5, 0.5);
        scene
    };
    let pictures = draw(&[under(0.0), under(0.15), under(1.0)]);
    let bright = |picture: &Picture, x: std::ops::Range<u32>| {
        let all: Vec<_> = x.flat_map(|x| (40..50).map(move |y| i32::from(picture.pixel(x, y)[1]))).collect();
        all.iter().sum::<i32>() / all.len() as i32
    };
    let [open, thin, thick] = [0, 1, 2].map(|i| bright(&pictures[i], 75..85));
    let beside = [0, 2].map(|i| bright(&pictures[i], 2..8));
    println!("no smoke {open}, thin smoke {thin}, thick smoke {thick}, beside it {beside:?}");
    assert!(open > thin + 6 && thin > thick + 6, "{open}, {thin} and {thick}");
    assert!((beside[0] - beside[1]).abs() < 6, "beside the smoke nothing should change: {beside:?}");
}

#[test]
fn a_ball_of_fire_does_not_burn_a_near_wall_white() {
    let wall = |far: f32, size: f32| {
        let at = Vec3::new(0.0, 0.0, -6.0);
        let wall =
            Item { at, size: Vec3::new(20.0, 20.0, 0.2), rounding: 0.01, ..ball(Vec3::ZERO, DARK * 4.0) };
        let mut scene = scene(vec![wall]);
        (scene.sky.sun_strength, scene.sky.strength) = (0.0, 0.0);
        (scene.look.darkest, scene.look.brightest) = (0.5, 0.5);
        // As strong that its size makes no difference from far away.
        let (at, strength) = (Vec3::new(0.0, 0.0, -5.9 + far), 3.0 * far * far);
        scene.lights =
            vec![Light { at, strength, size, reach: 60.0, air: 0.0, shadows: false, ..Light::default() }];
        scene
    };
    let pictures = draw(&[wall(0.4, 0.0), wall(0.4, 1.2), wall(5.0, 0.0), wall(5.0, 1.2)]);
    let [point, fire, far_point, far_fire] = [0, 1, 2, 3].map(|i| i32::from(pictures[i].pixel(80, 45)[1]));
    println!("close by a point {point} and a fire {fire}, from afar {far_point} and {far_fire}");
    assert!(point > fire + 40, "close by a point gives {point}, and a ball of fire {fire}");
    assert!((far_point - far_fire).abs() < 12, "from afar a point gives {far_point}, a ball {far_fire}");
}

/// A flashlight once took its strength from what its middle fell on. Aimed at a window it was out, and at a floor too weak.
#[test]
fn a_beam_shows_what_is_near_and_far_and_the_floor() {
    let night = |items: Vec<Item>, down: f32| {
        let mut scene = scene(items);
        (scene.sky.sun_strength, scene.sky.strength, scene.look.even) = (0.0, 0.0, 0.0);
        (scene.look.darkest, scene.look.brightest) = (0.5, 0.5);
        scene.eye.turn = Quat::around(Vec3::X, -down);
        let way = scene.eye.turn.forward();
        scene.lights = vec![Light {
            way,
            cone: 0.6,
            strength: 620.0,
            even: 19.0,
            reach: 60.0,
            air: 0.0,
            shadows: false,
            ..Light::default()
        }];
        scene
    };
    let slab = |at, size| Item { at, size, rounding: 0.01, ..ball(Vec3::ZERO, DARK * 4.0) };
    let wall = |far: f32| slab(Vec3::new(0.0, 0.0, -far), Vec3::new(60.0, 60.0, 0.2));
    // A narrow post right before the eye, in the middle of the beam.
    let post = slab(Vec3::new(0.0, 0.0, -0.7), Vec3::new(0.12, 3.0, 0.05));
    let floor = slab(Vec3::new(0.0, -1.7, 0.0), Vec3::new(60.0, 0.2, 60.0));
    let pictures = draw(&[
        night(vec![wall(1.5)], 0.0),
        night(vec![wall(12.0)], 0.0),
        night(vec![wall(12.0), post], 0.0),
        night(vec![floor], 0.5),
    ]);
    let at = |i: usize, x: u32| i32::from(pictures[i].pixel(x, 45)[1]);
    // Beside the middle, where the lamp itself is mirrored.
    let (near, far, down) = (at(0, 104), at(1, 104), at(3, 104));
    let (beside, open) = (at(2, 104), at(1, 104));
    println!("near {near}, far {far}, floor {down}, beside a post {beside}, without it {open}");
    assert!((near - far).abs() < 45, "{near} near and {far} far away");
    assert!(down > far - 10, "a floor gets {down} and a wall {far}");
    assert!((beside - open).abs() < 8, "beside a post it is {beside}, and without it {open}");
}

#[test]
fn smoke_and_walls_stop_the_light_of_a_lamp() {
    let block = |at, size| Item { at, size, rounding: 0.01, ..ball(Vec3::ZERO, DARK * 8.0) };
    let night = |items, at| {
        let mut scene = scene(items);
        (scene.sky.sun_strength, scene.sky.strength, scene.look.even) = (0.0, 0.0, 0.0);
        (scene.look.darkest, scene.look.brightest) = (0.5, 0.5);
        scene.lights = vec![Light {
            id: 1,
            at,
            color: DARK * 10.0,
            strength: 60.0,
            reach: 14.0,
            shadows: true,
            ..Light::default()
        }];
        scene
    };
    // A lamp and smoke below it, both too high for the eye to see.
    let under = |alpha: f32| {
        let floor = block(Vec3::new(0.0, -2.0, -6.0), Vec3::new(30.0, 0.2, 30.0));
        let mut scene = night(vec![floor], Vec3::new(0.0, 7.0, -6.0));
        scene.eye.turn = Quat::around(Vec3::X, -0.4);
        let puff = Puff { at: Vec3::new(0.0, 4.5, -6.0), size: 0.8, alpha, ..Puff::default() };
        scene.puffs = (0..4).map(|i| Puff { seed: i as f32 * 0.37, ..puff }).collect();
        scene
    };
    // Smoke ahead and a lamp to its side, with or without a wall between them.
    let beside = |wall: bool| {
        let wall = wall.then(|| block(Vec3::new(3.0, 0.0, -6.0), Vec3::new(0.3, 12.0, 12.0)));
        let mut scene = night(wall.into_iter().collect(), Vec3::new(5.0, 0.0, -6.0));
        let puff = Puff { at: Vec3::new(0.0, 0.0, -6.0), size: 1.5, alpha: 1.0, ..Puff::default() };
        scene.puffs = vec![Puff { color: DARK * 8.0, ..puff }; 3];
        scene
    };
    let pictures = draw(&[under(0.0), under(0.15), under(1.0), beside(false), beside(true)]);
    let bright = |i: usize, x: std::ops::Range<u32>| {
        let all: Vec<_> = x.flat_map(|x| (40..50).map(move |y| (x, y))).collect();
        let sum: i32 = all.iter().map(|(x, y)| i32::from(pictures[i].pixel(*x, *y)[1])).sum();
        sum / all.len() as i32
    };
    let [open, thin, thick] = [0, 1, 2].map(|i| bright(i, 76..84));
    let sides = [0, 2].map(|i| bright(i, 2..10));
    let [lit, dark] = [3, 4].map(|i| bright(i, 76..84));
    println!(
        "no smoke {open}, thin {thin}, thick {thick}, beside it {sides:?}; smoke in light {lit}, behind a wall {dark}"
    );
    assert!(open > thin + 6 && thin > thick + 6, "{open}, {thin} and {thick}");
    assert!((sides[0] - sides[1]).abs() < 6, "beside the smoke nothing should change: {sides:?}");
    assert!(lit > dark + 15, "smoke in the light of a lamp is {lit}, and behind a wall {dark}");
}

#[test]
fn the_same_scene_makes_the_same_picture() {
    let busy = scene(
        (0..200).map(|i| ball(Vec3::new(i as f32 * 0.1 - 10.0, (i % 7) as f32 - 3.0, -9.0), RED)).collect(),
    );
    let pictures = draw(&[busy.clone(), scene(Vec::new()), busy]);
    assert_eq!(pictures[0], pictures[2]);
    assert_ne!(pictures[0], pictures[1]);
}

#[test]
fn odd_scenes_still_draw() {
    let light =
        |reach| Light { at: Vec3::new(0.0, 1.0, -4.0), color: RED, strength: 5.0, reach, ..Light::default() };
    let flat = Item { size: Vec3::ZERO, ..ball(Vec3::new(0.0, 0.0, -3.0), RED) };
    let mut many = scene((0..3000).map(|i| ball(Vec3::new(0.0, 0.0, -5.0 - i as f32), GREEN)).collect());
    many.lights = (0..100).map(|i| light(i as f32)).collect();
    let pictures = draw(&[scene(vec![flat]), many, scene(Vec::new())]);
    assert_eq!(pictures.len(), 3);
    assert!(pictures[1].pixel(80, 45)[1] > 60);
}

/// A flat square of one metre that looks at the eye.
fn square(color: Vec3) -> Packed {
    let point = |x: f32, y: f32| MeshPoint {
        at: Vec3::new(x, y, 0.0),
        facing: Vec3::Z,
        color,
        roughness: 0.8,
        ..MeshPoint::default()
    };
    let points = vec![point(-0.5, -0.5), point(0.5, -0.5), point(0.5, 0.5), point(-0.5, 0.5)];
    Packed::from(&Mesh { points, order: vec![0, 1, 2, 0, 2, 3] })
}

/// Without that, bare ground shone as pale patches between the blades.
#[test]
fn ground_lies_in_the_shade_of_the_grass_on_it() {
    let ground = |surface: u32| {
        let paint = skins::Paint {
            color: [100, 130, 80, 255],
            stuff: [230, 0, 0, GROUND],
            bones: [surface as u8, 0, 0, 0],
            weights: [255, 0, 0, 0],
        };
        let mut mesh = Packed { order: vec![0, 1, 2, 0, 2, 3], reach: 4.0, ..Packed::default() };
        for (x, y) in [(-3.0, -2.0), (3.0, -2.0), (3.0, 2.0), (-3.0, 2.0)] {
            skins::put_point(&mut mesh.points, Vec3::new(x, y, 0.0), Vec3::Z, [0.0; 2], &paint);
        }
        mesh
    };
    let id = MeshId::made(3);
    let shown = |surface: u32, grass: f32| {
        let mut scene = scene(Vec::new());
        scene.bodies = vec![Body { id: 1, mesh: id, at: Vec3::new(0.0, 0.0, -2.0), ..Body::default() }];
        scene.meshes = vec![(id, Some(Arc::new(ground(surface))))];
        scene.sky.sun = Vec3::new(0.2, 0.3, 1.0).direction_or(Vec3::Z);
        scene.look.adapts = 0.0;
        scene.grass = grass;
        scene
    };
    let (grass, soil) = (das_model::material::GRASS, das_model::material::SOIL);
    let pictures = draw(&[shown(grass, 0.0), shown(grass, 40.0), shown(soil, 0.0), shown(soil, 40.0)]);
    let [open, under, soil, still] = [0, 1, 2, 3].map(|i| mean_green(&pictures[i]));
    assert!(under < open * 0.75, "{open} without blades, and {under} under them");
    assert!((soil - still).abs() < 1.0, "nothing grows on soil: {soil} and {still}");
}

/// Models were seen to swap from one level of detail to the next. Now each takes the place of the other bit by bit.
#[test]
fn one_level_takes_the_place_of_another_without_a_jump() {
    let (red, green) = (MeshId::made(3), MeshId::made(4));
    let meshes = || vec![(red, Some(Arc::new(square(RED)))), (green, Some(Arc::new(square(GREEN))))];
    let bodies = |part: f32| {
        let one = |mesh, fades| Body { id: 1, mesh, fades, at: Vec3::new(0.0, 0.0, -2.0), ..Body::default() };
        let bodies = match part {
            0.0 => vec![one(red, 0.0)],
            1.0 => vec![one(green, 0.0)],
            _ => vec![one(red, -part), one(green, part)],
        };
        Scene { bodies, meshes: meshes(), ..scene(Vec::new()) }
    };
    // Copies do it by their distance. The first level ends at 2 metres.
    let copies = |far: f32| {
        let levels = vec![(red, 2.0), (green, 50.0)];
        let kinds = Arc::new(vec![CopyKind { levels, reach: 1.0, ..CopyKind::default() }]);
        let white = Vec3::new(1.0, 1.0, 1.0);
        let list = Arc::new(vec![Copied::new(0, Vec3::ZERO, Quat::NONE, 1.0, white)]);
        let at = Vec3::new(0.0, 0.0, -far);
        let copies = vec![Copies { id: 9, at, turn: Quat::NONE, reach: 1.0, kinds, list }];
        Scene { copies, meshes: meshes(), ..scene(Vec::new()) }
    };
    let parts = [0.0, 0.25, 0.5, 0.75, 1.0];
    let scenes = parts.map(bodies).into_iter().chain([1.8, 1.89, 1.93, 1.96, 2.01].map(copies));
    let pictures = draw(&scenes.collect::<Vec<_>>());
    // How much of it is green, and the darkest blue-free pixel: a hole would show the sky.
    let look = |picture: &Picture| {
        let (mut sum, mut holes) = ([0.0_f32; 2], 0);
        for (x, y) in (65..95).flat_map(|x| (30..60).map(move |y| (x, y))) {
            let [r, g, b] = picture.pixel(x, y).map(f32::from);
            sum = [sum[0] + r, sum[1] + g];
            holes += u32::from(b > r.max(g) * 0.7);
        }
        (sum[1] / (sum[0] + sum[1]), holes)
    };
    for (kind, pictures) in ["bodies", "copies"].into_iter().zip(pictures.chunks(5)) {
        let looks: Vec<_> = pictures.iter().map(look).collect();
        println!("{kind}: {looks:?}");
        assert!(looks[4].0 - looks[0].0 > 0.5, "{kind} do not change: {looks:?}");
        for pair in looks.windows(2) {
            let step = (pair[1].0 - pair[0].0) / (looks[4].0 - looks[0].0);
            assert!((0.05..0.55).contains(&step), "{kind} jump by {step} of the way: {looks:?}");
        }
        assert!(looks.iter().all(|(_, holes)| *holes == 0), "{kind} have holes: {looks:?}");
    }
}

#[test]
fn meshes_come_change_and_go_while_playing() {
    let id = MeshId::made(3);
    let with = |meshes: Vec<(MeshId, Option<Arc<Packed>>)>| Scene {
        bodies: vec![Body { id: 1, mesh: id, at: Vec3::new(0.0, 0.0, -2.0), ..Body::default() }],
        meshes,
        ..scene(Vec::new())
    };
    let pictures = draw(&[
        with(Vec::new()),
        with(vec![(id, Some(Arc::new(square(RED))))]),
        // It stays until it is told to go.
        with(Vec::new()),
        with(vec![(id, Some(Arc::new(square(GREEN))))]),
        with(vec![(id, None)]),
    ]);
    let middle = |i: usize| pictures[i].pixel(80, 45);
    assert!(is_red(middle(1)) && is_red(middle(2)));
    assert!(!is_red(middle(3)) && middle(3)[1] > middle(3)[0] * 2, "{:?}", middle(3));
    assert_eq!(pictures[4], pictures[0], "nothing is left of it");
}

#[test]
fn glass_shows_what_is_behind_it_and_what_is_in_front_hides_it() {
    let pane =
        Item { size: Vec3::new(3.0, 3.0, 0.05), clear: 0.9, roughness: 0.05, ..ball(Vec3::ZERO, DARK) };
    let at = |z: f32| Item { at: Vec3::new(0.0, 0.0, z), rounding: 0.0, ..pane };
    let red = ball(Vec3::new(0.0, 0.0, -5.0), RED);
    let wall =
        Item { size: Vec3::new(3.0, 3.0, 0.05), rounding: 0.0, ..ball(Vec3::new(0.0, 0.0, -2.0), GREEN) };
    let pictures = draw(&[
        scene(vec![red]),
        scene(vec![at(-3.0), red]),
        scene(vec![at(-2.0), at(-3.0), at(-4.0), red]),
        scene(vec![at(-3.0), wall, red]),
        scene(vec![wall, red]),
        scene(vec![Item { clear: 0.0, ..at(-3.0) }, red]),
    ]);
    let middle = |i: usize| pictures[i].pixel(80, 45);
    assert!(is_red(middle(0)) && is_red(middle(1)) && is_red(middle(2)), "seen through one and three panes");
    assert_ne!(pictures[0], pictures[1], "but the glass is there");
    assert_eq!(pictures[3].pixel(80, 45), pictures[4].pixel(80, 45), "what is behind a wall is hidden");
    assert!(!is_red(middle(5)));
    // The sun shines through it.
    let floor = Item { at: Vec3::new(0.0, -1.0, -3.0), size: Vec3::new(9.0, 0.1, 9.0), ..wall };
    let roof = Item { at: Vec3::new(0.0, 3.0, -3.0), size: Vec3::new(9.0, 0.1, 9.0), ..wall };
    let below = |roof: Item| {
        let mut scene = scene(vec![floor, roof]);
        scene.sky.sun = Vec3::Y;
        scene.eye.turn = Quat::around(Vec3::X, -0.35);
        scene
    };
    let lit = draw(&[below(roof), below(Item { clear: 0.9, ..roof })]);
    let green = |i: usize| u32::from(lit[i].pixel(80, 60)[1]);
    assert!(green(1) > green(0) * 2, "{} {}", green(1), green(0));
}

#[test]
fn smooth_glass_in_the_sun_is_clear_and_rough_glass_is_milky() {
    let pane = |roughness: f32| {
        let white = Vec3::new(0.9, 0.9, 0.9);
        let at = Vec3::new(0.0, 0.0, -3.0);
        let pane = Item { size: Vec3::new(3.0, 3.0, 0.05), clear: 0.9, roughness, ..ball(at, white) };
        let mut scene = scene(vec![Item { rounding: 0.0, ..pane }, ball(Vec3::new(0.0, 0.0, -5.0), DARK)]);
        // From behind the eye and from the side, so that it is no mirror image of the sun.
        scene.sky.sun = Vec3::new(0.7, 0.3, 0.64).direction_or(Vec3::Y);
        scene
    };
    let pictures = draw(&[pane(0.04), pane(0.6)]);
    let [smooth, rough] = [0, 1].map(|i| u32::from(pictures[i].pixel(80, 45)[1]));
    println!("smooth {smooth}, rough {rough}");
    assert!(rough > smooth + 15, "smooth {smooth}, rough {rough}");
}

/// A room without a front and without its left side, and a lamp that shines only towards there.
fn room(aside: f32) -> Scene {
    let wall = |at: Vec3, size: Vec3| {
        let at = at + Vec3::X * aside;
        Item { at, size, rounding: 0.0, ..ball(at, Vec3::new(0.7, 0.7, 0.7)) }
    };
    let mut room = scene(vec![
        wall(Vec3::new(0.0, -2.0, -4.0), Vec3::new(4.4, 0.3, 8.0)),
        wall(Vec3::new(0.0, 2.0, -4.0), Vec3::new(4.4, 0.3, 8.0)),
        wall(Vec3::new(2.0, 0.0, -4.0), Vec3::new(0.3, 4.0, 8.0)),
        wall(Vec3::new(0.0, 0.0, -8.0), Vec3::new(4.4, 4.0, 0.3)),
    ]);
    (room.sky.strength, room.sky.sun_strength, room.sky.stars) = (0.0, 0.0, 0.0);
    (room.look.darkest, room.look.brightest) = (0.2, 0.2);
    let (at, way, color) = (Vec3::new(1.0 + aside, 0.0, -4.0), -Vec3::X, Vec3::new(1.0, 1.0, 1.0));
    room.lights =
        vec![Light { id: 9, at, way, color, cone: 0.9, strength: 60.0, reach: 12.0, ..Light::default() }];
    room
}

/// What the right wall looks like, with something on the left that nobody sees but that light bounces off.
fn right_walls(rooms: &[(f32, Option<Vec3>)]) -> Vec<[u8; 3]> {
    let gpu = wait(Gpu::without_screen()).unwrap();
    let mut renderer = Renderer::new(gpu, wgpu::TextureFormat::Rgba8UnormSrgb, 160, 90);
    let mut look = |&(aside, color): &(f32, Option<Vec3>)| {
        let (at, size) = (Vec3::new(aside - 2.0, 0.0, -4.0), Vec3::new(0.3, 4.0, 8.0));
        let rough = color.map(|color| Rough { id: 5, at, turn: Quat::NONE, size, color });
        let scene = Scene { rough: rough.into_iter().collect(), ..room(aside) };
        renderer.draw_picture(&scene, 90).unwrap().pixel(150, 45)
    };
    rooms.iter().map(&mut look).collect()
}

/// Light bounces off things that are drawn as many small models, too.
#[test]
fn light_bounces_off_what_a_body_is_roughly_made_of() {
    let looks = right_walls(&[(0.0, Some(RED)), (0.0, None), (0.0, Some(GREEN))]);
    assert!(is_red(looks[0]) && !is_red(looks[1]) && !is_red(looks[2]), "{looks:?}");
}

/// A lamp that swings or a flashlight that turns away changes a room by a part. Light that bounces has to follow at
/// once, and still be calm where nothing changes.
#[test]
fn bounced_light_follows_a_lamp_and_is_calm_without_one() {
    let gpu = wait(Gpu::without_screen()).unwrap();
    let mut renderer = Renderer::new(gpu, wgpu::TextureFormat::Rgba8UnormSrgb, 160, 90);
    let mut scene = room(0.0);
    scene.look.shows = das_render::Shows::Bounced;
    let mut film = |change_at: u32, settle: u32| {
        let dim = |i: u32, scene: &mut Scene| {
            if i == change_at {
                scene.lights.iter_mut().for_each(|light| light.strength *= 0.6);
            }
        };
        renderer.draw_film(&scene, settle, dim).unwrap()
    };
    let (before, after) = (mean_green(&film(999, 200)), mean_green(&film(0, 200)));
    let soon = mean_green(&film(120, 150));
    let part = (before - soon) / (before - after);
    let (one, other) = (film(999, 240), film(999, 248));
    let restless = one.pixels.iter().zip(&other.pixels).map(|(a, b)| f32::from(a.abs_diff(*b))).sum::<f32>();
    let restless = restless / one.pixels.len() as f32;
    println!(
        "{before} to {after}, and {soon} after half a second: {part} of the way. Restless by {restless}"
    );
    assert!(before - after > 5.0, "the lamp makes no difference");
    assert!(part > 0.8, "bounced light is late: {part} of the way after half a second");
    assert!(restless < 0.8, "bounced light flickers by {restless}");
}

/// And off copies, such as trees, whose tint counts. A crown with gaps sends less of it.
#[test]
fn light_bounces_off_copies() {
    let gpu = wait(Gpu::without_screen()).unwrap();
    let mut renderer = Renderer::new(gpu, wgpu::TextureFormat::Rgba8UnormSrgb, 160, 90);
    let mut look = |tint: Vec3, stops: f32| {
        let white = Vec3::new(1.0, 1.0, 1.0);
        let part = RoughPart {
            middle: Vec3::Y,
            size: Vec3::new(0.15, 2.0, 4.0),
            color: white,
            stops,
            leaves: false,
        };
        let kind = CopyKind { reach: 2.5, rough: vec![part], ..CopyKind::default() };
        let list = vec![Copied::new(0, Vec3::ZERO, Quat::NONE, 2.0, tint)];
        let copies = Copies {
            id: 5,
            at: Vec3::new(-2.0, -2.0, -4.0),
            turn: Quat::NONE,
            reach: 0.0,
            kinds: Arc::new(vec![kind]),
            list: Arc::new(list),
        };
        let scene = Scene { copies: vec![copies], ..room(0.0) };
        renderer.draw_picture(&scene, 90).unwrap().pixel(150, 45)
    };
    let (red, green, gaps) = (look(RED, 1.0), look(GREEN, 1.0), look(GREEN, 0.3));
    println!("red {red:?}, green {green:?}, green with gaps {gaps:?}");
    assert!(is_red(red) && !is_red(green));
    assert!(gaps[1] < green[1] && gaps[1] > 5);
}

/// Under a roof of leaves it is green and not dark. Under a roof of stone it is dark.
#[test]
fn light_comes_through_a_roof_of_leaves() {
    let gpu = wait(Gpu::without_screen()).unwrap();
    let mut renderer = Renderer::new(gpu, wgpu::TextureFormat::Rgba8UnormSrgb, 160, 90);
    let mut look = |leaves: bool| {
        let part = RoughPart {
            middle: Vec3::ZERO,
            size: Vec3::new(40.0, 0.6, 40.0),
            color: Vec3::new(0.35, 0.55, 0.2),
            stops: 1.0,
            leaves,
        };
        let kind = CopyKind { reach: 30.0, rough: vec![part], ..CopyKind::default() };
        let copies = Copies {
            id: 5,
            at: Vec3::new(0.0, 3.0, -4.0),
            turn: Quat::NONE,
            reach: 0.0,
            kinds: Arc::new(vec![kind]),
            list: Arc::new(vec![Copied::new(0, Vec3::ZERO, Quat::NONE, 1.0, Vec3::new(1.0, 1.0, 1.0))]),
        };
        // A wall, because these leaves are only there for the light, and the sun itself comes through.
        let at = Vec3::new(0.0, 0.0, -8.0);
        let size = Vec3::new(40.0, 5.6, 0.4);
        let mut scene = scene(vec![Item { at, size, rounding: 0.0, ..ball(at, Vec3::new(0.7, 0.7, 0.7)) }]);
        (scene.sky.sun, scene.sky.sun_strength) = (Vec3::Y, 4.0);
        (scene.look.darkest, scene.look.brightest) = (0.25, 0.25);
        scene.copies = vec![copies];
        scene.sky.strength = 0.4;
        renderer.draw_picture(&scene, 90).unwrap().pixel(80, 45)
    };
    let (leaves, stone) = (look(true), look(false));
    println!("under leaves {leaves:?}, under stone {stone:?}");
    assert!(leaves[1] > stone[1] + 10 && leaves[1] > leaves[2]);
}

/// The points that know the light stand in a grid. Nobody may see where.
#[test]
fn a_wall_is_as_bright_wherever_it_stands() {
    let looks =
        right_walls(&[-0.45, -0.3, -0.15, 0.0, 0.1, 0.2, 0.3, 0.45].map(|aside| (aside, Some(GREEN))));
    let greens = looks.iter().map(|look| look[1]);
    let (least, most) = (greens.clone().min().unwrap(), greens.max().unwrap());
    assert!(least > 50 && u32::from(most) < u32::from(least) * 2, "{looks:?}");
}

/// A lamp that touches a wall is brighter than a picture can hold. That may not turn black.
#[test]
fn very_bright_light_is_white_and_not_black() {
    let mut close =
        scene(vec![Item { roughness: 0.05, ..ball(Vec3::new(0.0, 0.0, -2.0), Vec3::new(0.9, 0.9, 0.9)) }]);
    let at = Vec3::new(0.0, 0.0, -1.45);
    close.lights = vec![Light { id: 4, at, strength: 9000.0, shadows: false, ..Light::default() }];
    let picture = &draw(&[close])[0];
    for x in 70..90 {
        assert!(picture.pixel(x, 45).into_iter().all(|part| part > 150), "{x}: {:?}", picture.pixel(x, 45));
    }
}

/// A wedge that looks different from every side.
/// A world of this radius with air, seen from 2 m over its floor, with the sun `high` radians over the horizon behind
/// the eye. The world itself is not there, only what is above it.
fn under_air(radius: f32, high: f32) -> Scene {
    let mut scene = scene(Vec::new());
    let air = radius * 0.6;
    scene.atmosphere = Some(Atmosphere { height: 2.0, ..Atmosphere::earth(radius, air) });
    scene.atmosphere.as_mut().unwrap().middle = Vec3::new(0.0, -radius - 2.0, 0.0);
    scene.sky.sun = Vec3::new(0.0, sin(high), cos(high));
    scene.sky.strength = 0.0;
    scene.sky.stars = 0.0;
    scene.eye.turn = Quat::around(Vec3::X, 0.35);
    // The same light for every hour, or the eye would get used to the dark.
    (scene.look.darkest, scene.look.brightest) = (0.5, 0.5);
    // These compare one picture with another, and each would be evened out by itself.
    scene.look.even = 0.0;
    scene
}

#[test]
fn the_sky_is_blue_by_day_red_at_dusk_and_dark_at_night() {
    let mut dusk = under_air(700.0, 0.02);
    // Towards the sun.
    dusk.sky.sun.z = -dusk.sky.sun.z;
    dusk.eye.turn = Quat::around(Vec3::X, 0.15);
    let pictures = draw(&[under_air(700.0, 0.9), dusk, under_air(700.0, -0.7), under_air(60_000.0, 0.9)]);
    let at = |i: usize| pictures[i].pixel(80, 45).map(i32::from);
    let [day, dusk, night, large] = [0, 1, 2, 3].map(at);
    println!("day {day:?}, dusk {dusk:?}, night {night:?}, on a large world {large:?}");
    assert!(day[2] > day[0] + 40 && day[2] > day[1] + 15, "by day it is {day:?}");
    let low = pictures[1].pixel(80, 65).map(i32::from);
    assert!(low[0] > low[2] + 20, "at dusk it is {low:?} near the horizon");
    assert!(night.iter().sum::<i32>() < day.iter().sum::<i32>() / 6, "at night it is {night:?}");
    // The air says how it looks from the ground, whatever the size of the world.
    for (small, large) in day.iter().zip(large) {
        assert!((small - large).abs() < 30, "{day:?} on a small world, {large:?} on a large one");
    }
}

/// Looking down at a pale bed `deep` metres under water, from 3 m over the bed or the water.
/// A small world with clouds that cover so much of the sky, seen from its floor. `aside` is another part of the sky.
fn under_clouds(cover: f32, aside: f64) -> Scene {
    let mut scene = under_air(700.0, 0.9);
    let at = DVec3::new(aside, 700.0, aside * 0.7);
    let clouds = Clouds { low: 130.0, high: 270.0, cover, thick: 0.1, wide: 430.0, at, ..Clouds::default() };
    scene.atmosphere.as_mut().unwrap().clouds = Some(clouds);
    scene.eye.turn = Quat::around(Vec3::X, 1.0);
    scene
}

/// How much of a picture is white or grey and not blue.
fn cloudy(picture: &Picture) -> f32 {
    let white = |p: &&[u8]| u32::from(p[0]) * 100 > u32::from(p[2]) * 78;
    picture.pixels.chunks(4).filter(white).count() as f32 / (picture.pixels.len() / 4) as f32
}

#[test]
fn clouds_cover_as_much_of_the_sky_as_they_should() {
    let sky = |cover: f32| {
        let parts: Vec<Scene> = (0..6).map(|i| under_clouds(cover, f64::from(i) * 390.0)).collect();
        draw(&parts).iter().map(cloudy).sum::<f32>() / 6.0
    };
    let found = [0.0, 0.3, 0.6, 1.0].map(sky);
    println!("covers 0, 0.3, 0.6 and 1: {found:?}");
    assert!(found[0] < 0.01 && found[3] > 0.97, "{found:?}");
    assert!((0.1..0.5).contains(&found[1]) && (0.4..0.85).contains(&found[2]), "{found:?}");
    assert!(found[1] + 0.12 < found[2], "{found:?}");
}

/// A floor 60 m below the eye, which looks down.
fn floor_under_clouds(cover: Option<f32>) -> Scene {
    let mut scene = under_clouds(cover.unwrap_or(0.0), 0.0);
    let air = scene.atmosphere.as_mut().unwrap();
    air.clouds = air.clouds.filter(|_| cover.is_some());
    (air.height, air.middle.y) = (62.0, -762.0);
    let size = Vec3::new(400.0, 1.0, 400.0);
    scene.items = vec![Item { at: Vec3::new(0.0, -62.5, 0.0), size, color: DARK * 4.0, ..Item::default() }];
    scene.eye.turn = Quat::around(Vec3::X, -1.5);
    scene
}

#[test]
fn clouds_throw_shadows() {
    let pictures = draw(&[None, Some(0.0), Some(1.0), Some(0.5)].map(floor_under_clouds));
    let green = |i: usize| pictures[i].pixels.chunks(4).map(|p| i32::from(p[1])).collect::<Vec<_>>();
    let mean = |i: usize| green(i).iter().sum::<i32>() / (160 * 90);
    let [none, empty, full] = [0, 1, 2].map(mean);
    let (darkest, brightest) = (*green(3).iter().min().unwrap(), *green(3).iter().max().unwrap());
    println!("none {none}, empty {empty}, full {full}, some {darkest} to {brightest}");
    assert!((none - empty).abs() <= 2, "a sky without a cloud changed the light from {none} to {empty}");
    assert!(full * 10 < none * 8, "under thick clouds it should be darker: {none}, then {full}");
    assert!(
        brightest - darkest > (none - full) / 2,
        "shadows and sun side by side: {darkest} to {brightest}"
    );
}

/// Another planet can be behind the clouds of this one, seen from the sun.
#[test]
fn clouds_do_nothing_to_what_is_above_them() {
    let far_away = |cover: f32, wet: f32| {
        let mut scene = under_clouds(cover, 0.0);
        let sun = scene.sky.sun;
        let beside = sun.cross(Vec3::X).direction_or(Vec3::Y);
        let air = scene.atmosphere.as_mut().unwrap();
        // Beside the shadow of the ground, but in that of the clouds.
        (air.middle, air.height) = (sun * 3000.0 - beside * 900.0, 2400.0);
        let turn = Quat::between(Vec3::Y, sun);
        let size = Vec3::new(90.0, 1.0, 90.0);
        scene.items = vec![Item { at: sun * -6.0, turn, size, color: DARK * 4.0, ..Item::default() }];
        scene.eye.turn = Quat::facing(-sun, beside);
        scene.sky.up = sun;
        Scene { rain: Rain { hard: 0.0, wet }, ..scene }
    };
    let pictures = draw(&[far_away(0.0, 0.0), far_away(1.0, 0.0), far_away(0.0, 1.0)]);
    let light = pictures.iter().map(mean_green).collect::<Vec<_>>();
    println!("clear {}, cloudy {}, wet {}", light[0], light[1], light[2]);
    assert!(light[0] > 40.0, "the floor should be in the sun: {light:?}");
    assert!((light[0] - light[1]).abs() < 1.5 && (light[0] - light[2]).abs() < 1.5, "{light:?}");
}

fn mean_green(picture: &Picture) -> f32 {
    let green = picture.pixels.chunks(4).map(|p| u32::from(p[1])).sum::<u32>();
    green as f32 / (picture.pixels.len() / 4) as f32
}

/// Each picture of clouds uses the last one. An eye that hardly moves is the hard case for that: what has no distance
/// then has a direction that means nothing.
#[test]
fn clouds_have_clean_edges_when_the_eye_hardly_moves() {
    let gpu = wait(Gpu::without_screen()).unwrap();
    let mut renderer = Renderer::new(gpu, wgpu::TextureFormat::Rgba8UnormSrgb, 160, 90);
    let scene = under_clouds(0.42, 300.0);
    let still = renderer.draw_picture(&scene, 60).unwrap();
    let moves = |i: u32, scene: &mut Scene| scene.eye.at = DVec3::new(0.1, 0.9, -0.4) * (f64::from(i) * 1e-5);
    let moved = renderer.draw_film(&scene, 60, moves).unwrap();
    assert!((0.1..0.95).contains(&cloudy(&still)), "there should be edges to look at: {}", cloudy(&still));
    let worst = still.pixels.iter().zip(&moved.pixels).map(|(a, b)| a.abs_diff(*b)).max().unwrap();
    println!("the most that a pixel changed: {worst}");
    assert!(worst < 24, "a pixel at the edge of a cloud changed by {worst}");
}

/// A floor, and over its left half a roof. The eye stands at the edge of it.
fn half_a_roof(rain: Rain) -> Scene {
    let floor = Item {
        at: Vec3::new(0.0, -2.0, 0.0),
        size: Vec3::new(60.0, 1.0, 60.0),
        color: DARK * 5.0,
        ..Item::default()
    };
    let roof = Item { at: Vec3::new(-20.0, 3.0, 0.0), size: Vec3::new(40.0, 0.4, 60.0), ..floor };
    let mut scene = scene(vec![floor, roof]);
    scene.eye.turn = Quat::around(Vec3::X, -0.4);
    scene.sky.strength = 8.0;
    scene.sky.sun_strength = 0.0;
    (scene.look.darkest, scene.look.brightest) = (0.5, 0.5);
    // These compare one picture with another, and each would be evened out by itself.
    scene.look.even = 0.0;
    Scene { rain, ..scene }
}

#[test]
fn a_roof_keeps_things_dry() {
    // Pale, so that wet ground gets darker by more than the sky in it adds.
    let wet = |wet| {
        let mut scene = half_a_roof(Rain { hard: 0.0, wet });
        scene.items.iter_mut().for_each(|item| item.color = DARK * 10.0);
        scene.sky.strength = 4.0;
        scene
    };
    let pictures = draw(&[wet(0.0), wet(1.0)]);
    let part = |picture: usize, xs: std::ops::Range<u32>| {
        let all = xs.flat_map(|x| (60..88).map(move |y| (x, y)));
        let all: Vec<i32> = all.map(|(x, y)| i32::from(pictures[picture].pixel(x, y)[1])).collect();
        all.iter().sum::<i32>() / all.len() as i32
    };
    let (roofed, open) = ((part(0, 5..50), part(1, 5..50)), (part(0, 110..155), part(1, 110..155)));
    println!("under the roof {roofed:?}, in the open {open:?}");
    assert!((roofed.0 - roofed.1).abs() <= 2, "under a roof it got wet: {roofed:?}");
    assert!(open.0 - open.1 > 8, "in the open it stayed dry: {open:?}");
}

#[test]
fn drops_do_not_fall_through_a_roof() {
    let rain = |hard| half_a_roof(Rain { hard, wet: 0.0 });
    let pictures = draw(&[rain(0.0), rain(1.0)]);
    let changed = |xs: std::ops::Range<u32>| {
        let all = xs.flat_map(|x| (0..90).map(move |y| (x, y)));
        let differs =
            |(x, y): &(u32, u32)| pictures[0].pixel(*x, *y)[1].abs_diff(pictures[1].pixel(*x, *y)[1]) > 1;
        all.filter(differs).count()
    };
    let (roofed, open) = (changed(0..60), changed(100..160));
    println!("pixels with drops: {roofed} under the roof, {open} in the open");
    assert!(open > 100, "nothing falls: {open}");
    assert!(roofed * 20 < open, "{roofed} pixels with drops under the roof, and {open} in the open");
}

fn over_water(deep: f32) -> Scene {
    let mut scene = under_air(6000.0, 0.9);
    let height = 3.0;
    let bed = -height - deep.max(0.0);
    scene.items = vec![Item {
        at: Vec3::new(0.0, bed - 0.5, 0.0),
        size: Vec3::new(400.0, 1.0, 400.0),
        color: Vec3::new(0.9, 0.85, 0.7),
        ..Item::default()
    }];
    let sea =
        Sea { up: Vec3::Y, height: if deep > 0.0 { height } else { 9.0 }, radius: 6000.0, ..Sea::default() };
    scene.sea = Some(Sea { waves: 0.0, foam: 0.0, ..sea });
    if deep <= 0.0 {
        // The sea is 9 m below: under the bed.
        scene.items[0].at.y = -height - 0.5;
    }
    scene.eye.turn = Quat::around(Vec3::X, -1.2);
    scene
}

#[test]
fn deep_water_hides_the_bottom_and_shallow_water_shows_it() {
    let mut dry = over_water(12.0);
    dry.sea.as_mut().unwrap().dry =
        Some(das_render::Dry { middle: Vec3::ZERO, turn: Quat::NONE, half: Vec3::new(50.0, 40.0, 50.0) });
    // A dug hole that only its own water could get into.
    let mut hole = over_water(12.0);
    hole.dry_holes = vec![(Vec3::new(500.0, 0.0, 0.0), 4.0), (Vec3::new(0.0, -3.0, 0.0), 8.0)];
    let mut elsewhere = over_water(12.0);
    elsewhere.dry_holes = vec![(Vec3::new(500.0, 0.0, 0.0), 4.0)];
    let pictures = draw(&[over_water(0.0), over_water(0.4), over_water(12.0), dry, hole, elsewhere]);
    let at = |i: usize| pictures[i].pixel(80, 60).map(i32::from);
    let [none, shallow, deep, dry, hole, elsewhere] = [0, 1, 2, 3, 4, 5].map(at);
    println!("no water {none:?}, 0.4 m {shallow:?}, 12 m {deep:?}, dry {dry:?}");
    let light = |c: [i32; 3]| c.iter().sum::<i32>();
    assert!(light(shallow) > light(none) / 2, "{shallow:?} against {none:?}");
    assert!(light(deep) * 2 < light(shallow), "{deep:?} against {shallow:?}");
    // Water takes red first.
    assert!(deep[0] < deep[2] && deep[0] * 2 < shallow[0], "{deep:?}");
    // The sea has no surface in a dry hole, and has one beside it.
    assert!(light(hole) * 2 > light(none), "{hole:?} against {none:?}");
    assert!(light(elsewhere).abs_diff(light(deep)) < 12, "{elsewhere:?} against {deep:?}");
    // In a dry room there is no water in front of the bottom. The sun still comes through 12 m of it.
    assert!(dry[0] > deep[0] + 40 && light(dry) * 2 < light(none) * 3, "{dry:?} against {deep:?}");
}

/// Still water shows what hangs over the eye, where the picture itself has nothing.
#[test]
fn water_shows_what_the_picture_does_not() {
    let mut empty = over_water(12.0);
    (empty.eye.turn, empty.look.darkest, empty.look.brightest) = (Quat::around(Vec3::X, -0.5), 0.5, 0.5);
    let mut roofed = empty.clone();
    let at = Vec3::new(0.0, 12.0, -30.0);
    roofed.items.push(Item { at, size: Vec3::new(12.0, 0.4, 12.0), glow: 3.0, ..ball(at, RED) });
    let pictures = draw(&[empty, roofed]);
    let most = |picture: &Picture| {
        let red = |x: u32, y: u32| picture.pixel(x, y).map(i32::from);
        (5..85).map(|y| red(80, y)).map(|[r, _, b]| r - b).max().unwrap()
    };
    let (without, with) = (most(&pictures[0]), most(&pictures[1]));
    println!("redder than blue by {without} without it, and by {with} with it");
    assert!(with > without + 25);
}

/// Haze over the sea does not reach into it.
#[test]
fn under_water_nothing_is_seen_through_air() {
    let look = |height: f32, haze: f32| {
        let mut scene = over_water(3.0);
        scene.sea.as_mut().unwrap().height = height;
        scene.items[0].at.y = -2.0;
        scene.eye.turn = Quat::around(Vec3::X, -0.1);
        scene.air.haze = haze;
        scene
    };
    let pictures = draw(&[look(-4.0, 0.0), look(-4.0, 0.08), look(1.2, 0.0), look(1.2, 0.08)]);
    let off = |a: &Picture, b: &Picture| {
        let all = a.pixels.iter().zip(&b.pixels).map(|(a, b)| u32::from(a.abs_diff(*b)));
        all.sum::<u32>() as f32 / a.pixels.len() as f32
    };
    let (under, over) = (off(&pictures[0], &pictures[1]), off(&pictures[2], &pictures[3]));
    println!("haze changes a number by {under:.2} under water, and by {over:.2} over it");
    assert!(under < 0.5 && over > 5.0);
}

/// The surface over somebody who dives is as far away as it is, and does not hide what is nearer.
#[test]
fn under_water_the_surface_is_as_far_up_as_it_is() {
    let mut scene = over_water(12.0);
    scene.sea.as_mut().unwrap().height = -4.0;
    scene.eye.turn = Quat::NONE;
    // Up to 3 m over the eye, 5 m ahead.
    let wall = Vec3::new(0.0, 0.0, -5.5);
    scene.items.push(Item {
        size: Vec3::new(30.0, 6.0, 1.0),
        rounding: 0.01,
        glow: 3.0,
        ..ball(wall, GREEN)
    });
    let picture = &draw(&[scene])[0];
    let green = |y: u32| {
        let [r, g, b] = picture.pixel(80, y).map(i32::from);
        g - r.max(b)
    };
    // 45 pixels up are 2.7 m at the wall.
    println!("below the eye {}, 1.2 m over it {}, 2.1 m over it {}", green(60), green(25), green(10));
    assert!(green(60) > 30, "the wall is seen");
    assert!(green(25) > 30 && green(10) > 30, "the surface hides what is in front of it");
}

/// A river lies between its banks, behind what is in front of it, and nothing joins the end of one with the start of the
/// next.
#[test]
fn a_river_is_seen_between_its_banks_and_ends_where_it_should() {
    let mut bare = over_water(0.0);
    bare.sea.as_mut().unwrap().foam = 1.0;
    // Ahead and down is the bottom, 3 m below. The water is 2 m above that, and goes from left to right.
    let point = |x: f32, starts: bool| das_render::Stream {
        at: Vec3::new(x, -2.0, -0.8),
        side: Vec3::Z * -0.12,
        // White water, which shows over any bottom.
        flow: Vec3::X,
        fall: 1.0,
        hides: 1.0,
        starts,
    };
    let whole =
        Scene { streams: [(-9.0, true), (9.0, false)].map(|(x, s)| point(x, s)).to_vec(), ..bare.clone() };
    let ends = [(-9.0, true), (-1.0, false), (1.0, true), (9.0, false)];
    let two = Scene { streams: ends.map(|(x, s)| point(x, s)).to_vec(), ..bare.clone() };
    let mut covered = whole.clone();
    covered.items.push(Item {
        at: Vec3::new(0.0, -0.9, -0.35),
        size: Vec3::new(9.0, 0.1, 9.0),
        ..Item::default()
    });
    let mut roof = bare.clone();
    roof.items = covered.items.clone();
    let pictures = draw(&[bare, whole, two, roof, covered]);
    let differs = |a: usize, b: usize, x: u32| {
        let far = |y| {
            let (a, b) = (pictures[a].pixel(x, y), pictures[b].pixel(x, y));
            a.iter().zip(b).map(|(a, b)| a.abs_diff(b)).max().unwrap() > 12
        };
        (0..90).filter(|y| far(*y)).count()
    };
    let (middle, side) = (differs(0, 1, 80), differs(0, 1, 12));
    let (gap, beside) = (differs(0, 2, 80), differs(0, 2, 4));
    let hidden = differs(3, 4, 80);
    println!(
        "rows with water: {middle} and {side} of a whole one, {gap} between two and {beside} in one, {hidden} behind a roof"
    );
    assert!((20..80).contains(&middle) && side > 20, "{middle}, {side}");
    assert!(gap * 10 < middle && beside > 15, "{gap}, {beside}");
    assert_eq!(hidden, 0);
}

fn wedge(color: Vec3) -> Mesh {
    let corners = [
        Vec3::new(-0.5, 0.0, 0.5),
        Vec3::new(0.7, 0.0, 0.5),
        Vec3::new(0.0, 0.0, -0.6),
        Vec3::new(-0.3, 1.2, 0.1),
    ];
    let mut mesh = Mesh::default();
    for [a, b, c] in [[0, 2, 1], [0, 1, 3], [1, 2, 3], [2, 0, 3]] {
        let (a, b, c): (Vec3, Vec3, Vec3) = (corners[a], corners[b], corners[c]);
        let facing = (b - a).cross(c - a).direction_or(Vec3::Y);
        for at in [a, b, c] {
            mesh.order.push(mesh.points.len() as u32);
            mesh.points.push(MeshPoint { at, facing, color, roughness: 0.8, ..MeshPoint::default() });
        }
    }
    mesh
}

#[test]
fn a_copy_looks_like_a_body_in_the_same_spot() {
    let (gpu, format) = (wait(Gpu::without_screen()).unwrap(), wgpu::TextureFormat::Rgba8UnormSrgb);
    let mut renderer = Renderer::new(gpu, format, 160, 90);
    let grey = Vec3::new(0.7, 0.7, 0.7);
    let (fine, coarse) = (renderer.add_mesh(&wedge(grey)), renderer.add_mesh(&wedge(GREEN)));
    let floor = Item {
        at: Vec3::new(0.0, -1.0, -8.0),
        size: Vec3::new(40.0, 0.2, 40.0),
        color: grey,
        ..Item::default()
    };
    let base = scene(vec![floor]);
    // A list that is turned and moved, with copies that are turned in it.
    let (list_at, list_turn) =
        (Vec3::new(1.0, -0.5, -7.0), Quat::around(Vec3::new(0.3, 1.0, 0.1).direction_or(Vec3::Y), 0.7));
    let spots: Vec<(Vec3, Quat, f32, Vec3)> = (0..7)
        .map(|i| {
            let i = i as f32;
            let at = Vec3::new(i * 0.9 - 3.0, (i * 1.7) % 1.0, (i * 2.3) % 3.0 - 1.5);
            (at, Quat::around(Vec3::Y, i * 1.3), 1.0 + i * 0.12, Vec3::new(1.0 - i * 0.1, 0.5, 0.2 + i * 0.1))
        })
        .collect();
    let bodies = spots.iter().map(|(at, turn, size, tint)| Body {
        mesh: fine,
        at: list_at + list_turn.turn(*at),
        turn: list_turn * *turn,
        scale: Vec3::new(*size, *size, *size),
        tint: *tint,
        ..Body::default()
    });
    let bodies = Scene { bodies: bodies.collect(), ..base.clone() };
    let with = |levels: Vec<(MeshId, f32)>, far: f32| {
        let list =
            spots.iter().map(|(at, turn, size, tint)| Copied::new(0, *at, *turn, *size, *tint)).collect();
        let copies = Copies {
            id: 9,
            at: list_at + Vec3::new(0.0, 0.0, -far),
            turn: list_turn,
            reach: 6.0,
            kinds: Arc::new(vec![CopyKind { levels, reach: 1.4, casts: true, ..CopyKind::default() }]),
            list: Arc::new(list),
        };
        Scene { copies: vec![copies], ..base.clone() }
    };
    let mut draw = |scene: &Scene| renderer.draw_picture(scene, 12).unwrap();
    let (as_bodies, as_copies) = (draw(&bodies), draw(&with(vec![(fine, 100.0)], 0.0)));
    let off = |a: &Picture, b: &Picture| {
        a.pixels.iter().zip(&b.pixels).filter(|(a, b)| a.abs_diff(**b) > 6).count()
    };
    let empty = draw(&base);
    assert!(off(&as_bodies, &empty) > 3000, "nothing to see");
    let wrong = off(&as_bodies, &as_copies);
    assert!(wrong < 60, "{wrong} of 57,600 numbers differ");

    // At night, with a lamp beside them. They stop its light as bodies do.
    let night = |mut scene: Scene| {
        (scene.sky.sun_strength, scene.sky.strength) = (0.0, 0.05);
        let at = Vec3::new(-3.5, 1.4, -5.5);
        scene.lights = vec![Light { id: 4, at, strength: 30.0, reach: 25.0, ..Light::default() }];
        scene
    };
    let (as_bodies, as_copies) = (draw(&night(bodies)), draw(&night(with(vec![(fine, 100.0)], 0.0))));
    let mut no_shadows = night(with(vec![(fine, 100.0)], 0.0));
    no_shadows.lights[0].shadows = false;
    let (wrong, shadows) = (off(&as_bodies, &as_copies), off(&draw(&no_shadows), &as_copies));
    println!("{wrong} numbers differ at night, and {shadows} without shadows");
    assert!(wrong < 200 && shadows > 2000, "{wrong} and {shadows} of 57,600 numbers differ");

    let green = |picture: &Picture| {
        picture.pixels.chunks(4).filter(|p| u16::from(p[1]) > u16::from(p[0]) * 2 && p[1] > 40).count()
    };
    // Close copies are fine, far ones coarse, and beyond the end there are none.
    let levels = vec![(fine, 15.0), (coarse, 90.0)];
    assert_eq!(green(&draw(&with(levels.clone(), 0.0))), 0);
    assert!(green(&draw(&with(levels.clone(), 25.0))) > 10);
    let gone = draw(&with(levels, 200.0));
    assert!(off(&gone, &empty) < 60, "copies beyond their last level are still there");
    // What is not there yet is drawn as well as it can be.
    let missing = MeshId::made(77);
    assert!(green(&draw(&with(vec![(missing, 30.0), (coarse, 90.0)], 0.0))) > 100);
    assert!(green(&draw(&with(vec![(coarse, 1.0), (missing, 90.0)], 0.0))) > 100);
    assert!(off(&draw(&with(vec![(missing, 90.0)], 0.0)), &empty) < 60);
}

type Uv = [f32; 2];

/// A file with one flat square that looks at the eye. `uv` is where its corners are in its picture: bottom left, bottom
/// right, top right and top left.
fn wall_file(color: &skins::Picture, slope: Option<&skins::Picture>, uv: [Uv; 4]) -> Vec<u8> {
    let rough = skins::Picture { width: 1, height: 1, pixels: vec![[255, 230, 0, 255]] };
    worn_wall(&skins::Pictures { color: Some(color), slope, rough: Some(&rough), ..Default::default() }, uv)
}

fn worn_wall(pictures: &skins::Pictures, uv: [Uv; 4]) -> Vec<u8> {
    let more = match (pictures.holes, pictures.glow) {
        (Some(_), _) => skins::extra::HOLES,
        (None, Some(_)) => skins::extra::GLOWS,
        (None, None) => skins::extra::NONE,
    };
    wall_with(pictures, uv, more)
}

fn wall_with(pictures: &skins::Pictures, uv: [Uv; 4], more: u8) -> Vec<u8> {
    let mut all = vec![skins::skin(pictures)];
    if skins::extra::follows(more) {
        all.push(skins::holes_and_glow(pictures));
    }
    let paint = skins::Paint {
        color: [255, 255, 255, more],
        stuff: [255, 255, if pictures.glow.is_some() { 60 } else { 0 }, skins::FIRST_SKIN],
        weights: [255, 0, 0, 0],
        ..skins::Paint::default()
    };
    let mut mesh = Packed { order: vec![0, 1, 2, 0, 2, 3], reach: 1.5, ..Packed::default() };
    let (low, high) = (Vec3::new(-1.0, -1.0, 0.0), Vec3::new(1.0, 1.0, 0.0));
    let corners = [low, Vec3::new(1.0, -1.0, 0.0), high, Vec3::new(-1.0, 1.0, 0.0)];
    for (at, uv) in corners.into_iter().zip(uv) {
        skins::put_point(&mut mesh.points, at, Vec3::Z, uv, &paint);
    }
    let shapes = vec![skins::Outline { name: "wall".to_owned(), low, high, errors: vec![0.0] }];
    let names = (0..all.len()).map(|i| format!("wall {i}")).collect();
    let mut parts = vec![
        skins::Part::Contents(skins::Contents { skins: names, shapes }),
        skins::Part::Level { shape: 0, level: 0, mesh },
    ];
    for sizes in [3..skins::SIZES, 0..3] {
        for (skin, all) in all.iter().enumerate() {
            let sizes = sizes.clone().map(|number| (number, all[number].clone())).collect();
            parts.push(skins::Part::Skin { skin, sizes });
        }
    }
    skins::write(&parts)
}

const UPRIGHT: [Uv; 4] = [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]];

fn load(renderer: &mut Renderer, file: &[u8]) -> Pack {
    let pack = Pack::default();
    pack.ask_all();
    pack.more(file).unwrap();
    while pack.take_one(renderer).unwrap() {}
    pack
}

fn wall_at(pack: &Pack, x: f32) -> Body {
    let mesh = pack.mesh("wall", 1.0).unwrap();
    let white = Vec3::new(1.0, 1.0, 1.0);
    Body { id: 1 + x.to_bits() as u64, mesh, at: Vec3::new(x, 0.0, -4.5), tint: white, ..Body::default() }
}

/// Red, green, blue and white, from the top left.
fn four_colours() -> skins::Picture {
    let pixels = (0..64 * 64).map(|i| match (i % 64 < 32, i < 32 * 64) {
        (true, true) => [230, 20, 20, 255],
        (false, true) => [20, 210, 20, 255],
        (true, false) => [20, 20, 230, 255],
        (false, false) => [220, 220, 220, 255],
    });
    skins::Picture { width: 64, height: 64, pixels: pixels.collect() }
}

fn front_light(bodies: Vec<Body>, sun: Vec3) -> Scene {
    let mut scene = Scene { bodies, ..scene(Vec::new()) };
    scene.sky.sun = sun.direction_or(Vec3::Z);
    scene
}

/// The card has room for two of five skins in full. Those that are near get it, and the others stay what they are.
#[test]
fn the_skins_of_what_is_near_are_sharp_and_all_others_are_there() {
    let gpu = wait(Gpu::without_screen()).unwrap();
    let mut renderer = Renderer::new(gpu, wgpu::TextureFormat::Rgba8UnormSrgb, 320, 180);
    renderer.keep_full_skins(2);
    let colors = [[220, 20, 20], [20, 200, 20], [20, 20, 220], [200, 200, 20], [200, 20, 200]];
    let packs = colors.map(|[r, g, b]| {
        // Every second line is dark. From close by that is only seen in the largest size.
        let pixels = (0..1024 * 1024).map(|i| if i / 2 % 2 == 0 { [r, g, b, 255] } else { [0, 0, 0, 255] });
        let color = skins::Picture { width: 1024, height: 1024, pixels: pixels.collect() };
        let rough = skins::Picture { width: 1, height: 1, pixels: vec![[255, 230, 0, 255]] };
        let pictures = skins::Pictures { color: Some(&color), rough: Some(&rough), ..Default::default() };
        load(&mut renderer, &worn_wall(&pictures, UPRIGHT))
    });
    // Whatever stands before the eye has to be sharp a moment later.
    for near in [3, 0] {
        let mut scene = front_light(Vec::new(), Vec3::new(0.2, 0.3, 1.0));
        for (i, pack) in packs.iter().enumerate() {
            let at = if i == near {
                Vec3::new(0.0, 0.0, -0.25)
            } else {
                Vec3::new(i as f32 * 2.4 - 4.8, 3.0, -14.0)
            };
            // Only what is near is as large as a wall. It covers the middle of the picture.
            scene.bodies.push(Body { id: 10 + i as u64, at, ..wall_at(pack, 0.0) });
        }
        for _ in 0..32 {
            renderer.draw_picture(&scene, 1).unwrap();
            for (skin, there) in renderer.wanted_skins() {
                for pack in &packs {
                    pack.sharpen(&mut renderer, skin, there).unwrap();
                }
            }
        }
        let count = renderer.count_skins();
        assert_eq!((count.worn, count.room), (5, 2));
        assert!(count.full <= 2, "{count:?}");
        let picture = renderer.draw_picture(&scene, 12).unwrap();
        let line: Vec<u32> =
            (100..220).map(|x| picture.pixel(x, 90)[..3].iter().map(|v| u32::from(*v)).sum()).collect();
        let (low, high) = (*line.iter().min().unwrap(), *line.iter().max().unwrap());
        assert!(high > low * 2, "the lines of {near} are not seen, from {low} to {high}. {count:?}");

        // Now all of them are far away, and each has its own colour.
        for (i, body) in scene.bodies.iter_mut().enumerate() {
            body.at = Vec3::new(i as f32 * 2.4 - 4.8, 0.0, -14.0);
        }
        let picture = renderer.draw_picture(&scene, 12).unwrap();
        for (i, color) in colors.iter().enumerate() {
            let x =
                160.0 + (i as f32 * 2.4 - 4.8) / 14.0 * 90.0 / das_math::tan(scene.eye.field_of_view / 2.0);
            let found = picture.pixel(x as u32, 90);
            for (is, wanted) in found.iter().zip(color) {
                assert_eq!(
                    *is > 70,
                    *wanted > 100,
                    "{i} should be like {color:?} and is {found:?}, after {near}"
                );
            }
        }
    }
}

/// A lamp shines along the skin of a hand. Where less of its light arrives, that is redder.
#[test]
fn light_goes_into_skin_and_comes_out_red() {
    let grey = skins::Picture { width: 1, height: 1, pixels: vec![[150, 150, 150, 255]] };
    let rough = skins::Picture { width: 1, height: 1, pixels: vec![[255, 230, 0, 255]] };
    let pictures = skins::Pictures { color: Some(&grey), rough: Some(&rough), ..Default::default() };
    let gpu = wait(Gpu::without_screen()).unwrap();
    let mut renderer = Renderer::new(gpu, wgpu::TextureFormat::Rgba8UnormSrgb, 160, 90);
    let mut seen = [skins::extra::NONE, 1, skins::extra::SOFTEST].map(|soft| {
        let pack = load(&mut renderer, &wall_with(&pictures, UPRIGHT, soft));
        let mut scene = front_light(vec![wall_at(&pack, 0.0)], Vec3::new(0.0, -1.0, 0.0));
        scene.lights.push(Light {
            at: Vec3::new(-3.0, 0.0, -4.0),
            color: Vec3::new(30.0, 30.0, 30.0),
            reach: 12.0,
            ..Light::default()
        });
        renderer.draw_picture(&scene, 12).unwrap().pixel(80, 45)
    });
    println!("hard, hardly soft and soft: {seen:?}");
    let redder = seen.each_mut().map(|[r, g, _]| i32::from(*r) - i32::from(*g));
    assert!(redder[0].abs() < 12 && redder[1].abs() < 12, "grey stays grey: {seen:?}");
    assert!(redder[2] > redder[0] + 15, "soft skin is redder: {seen:?}");
}

/// A suit in the colour of a team has straps and rubber on it.
#[test]
fn some_of_a_model_keeps_its_own_colour() {
    let grey = skins::Picture { width: 1, height: 1, pixels: vec![[150, 150, 150, 255]] };
    let rough = skins::Picture { width: 1, height: 1, pixels: vec![[255, 230, 0, 255]] };
    let glow = skins::Picture { width: 1, height: 1, pixels: vec![[0, 0, 0, 255]] };
    let plain = skins::Pictures { color: Some(&grey), rough: Some(&rough), ..Default::default() };
    let bright = skins::Pictures { glow: Some(&glow), ..plain };
    let gpu = wait(Gpu::without_screen()).unwrap();
    let mut renderer = Renderer::new(gpu, wgpu::TextureFormat::Rgba8UnormSrgb, 160, 90);
    let kinds = [
        (&plain, skins::extra::NONE),
        (&plain, skins::extra::KEEPS),
        (&bright, skins::extra::GLOWS),
        (&bright, skins::extra::KEEPS_AND_GLOWS),
        // The skin of people, which light goes into. Only a little here, so that it stays grey.
        (&plain, 1),
    ];
    let seen = kinds.map(|(pictures, more)| {
        let pack = load(&mut renderer, &wall_with(pictures, UPRIGHT, more));
        let wall = Body { tint: Vec3::new(1.0, 0.3, 0.3), ..wall_at(&pack, 0.0) };
        renderer.draw_picture(&front_light(vec![wall], Vec3::new(0.2, 0.3, 1.0)), 12).unwrap().pixel(80, 45)
    });
    println!("with a red tint: {seen:?}");
    let redder = seen.map(|[r, g, _]| i32::from(r) - i32::from(g));
    assert!(redder[0] > 40 && redder[2] > 40, "these take it: {seen:?}");
    assert!(
        redder[1].abs() < 12 && redder[3].abs() < 12 && redder[4].abs() < 12,
        "these stay grey: {seen:?}"
    );
}

/// An asteroid is as wide as a house, and its picture has 2048 points across.
#[test]
fn a_skin_is_sharp_from_close_by() {
    let grey = skins::Picture { width: 1, height: 1, pixels: vec![[130, 130, 130, 255]] };
    let rough = skins::Picture { width: 1, height: 1, pixels: vec![[255, 230, 0, 255]] };
    let pictures = skins::Pictures { color: Some(&grey), rough: Some(&rough), ..Default::default() };
    let gpu = wait(Gpu::without_screen()).unwrap();
    let mut renderer = Renderer::new(gpu, wgpu::TextureFormat::Rgba8UnormSrgb, 160, 90);
    // How bright the middle is, and how much that changes from one pixel to the next.
    let mut seen = |more: u8| {
        let pack = load(&mut renderer, &wall_with(&pictures, UPRIGHT, more));
        let wall = Body { at: Vec3::new(0.0, 0.0, -1.2), ..wall_at(&pack, 0.0) };
        let picture = renderer.draw_picture(&front_light(vec![wall], Vec3::new(0.5, 0.6, 0.7)), 12).unwrap();
        let line: Vec<f32> = (50..110).map(|x| f32::from(picture.pixel(x, 45)[1])).collect();
        let changes: f32 = line.windows(2).map(|two| (two[0] - two[1]).abs()).sum::<f32>() / 59.0;
        (line.iter().sum::<f32>() / 60.0, changes)
    };
    let plain = seen(skins::extra::NONE);
    let rock = seen(skins::extra::CLOSE + das_model::material::ROCK as u8);
    println!("plain {plain:?}, with rock {rock:?}");
    assert!(rock.1 > plain.1 * 1.6, "plain {plain:?}, with rock {rock:?}");
    assert!((plain.0 - rock.0).abs() < plain.0 * 0.2, "it is about as bright: {plain:?} and {rock:?}");
    // One whose picture has a point for every one of the screen needs no help, and does not pay for it.
    let fine = seen(skins::extra::CLOSE_ON_FINE + das_model::material::ROCK as u8);
    assert!((fine.1 - plain.1).abs() < 0.2, "plain {plain:?}, with rock on a fine picture {fine:?}");
}

/// Two games' files that both count from 1 give one id to two things. Nothing may smear, and somebody has to hear of it.
#[test]
fn two_things_with_one_id_do_not_smear() {
    let mesh = MeshId::made(3);
    let seen = [5, 6].map(|other| {
        let one = |id, x| Body { id, mesh, at: Vec3::new(x, 0.0, -3.0), ..Body::default() };
        let scene = Scene {
            bodies: vec![one(5, -0.8), one(other, 0.9)],
            meshes: vec![(mesh, Some(Arc::new(square(RED))))],
            ..scene(Vec::new())
        };
        let gpu = wait(Gpu::without_screen()).unwrap();
        let mut renderer = Renderer::new(gpu, wgpu::TextureFormat::Rgba8UnormSrgb, 160, 90);
        let picture = renderer.draw_picture(&scene, 12).unwrap();
        let ids = [renderer.shared_id(), renderer.shared_id()];
        let line: Vec<_> = (0..160).map(|x| picture.pixel(x, 45)[0]).collect();
        (line, ids)
    });
    let most = seen[0].0.iter().zip(&seen[1].0).map(|(a, b)| a.abs_diff(*b)).max().unwrap();
    println!("differs by {most}");
    assert!(most < 12, "one id: {:?}\nown ids: {:?}", seen[0].0, seen[1].0);
    assert_eq!((seen[0].1, seen[1].1), ([Some(5), None], [None, None]), "it says so once");
    let ids = [named("cables", 1), named("cables", 2), named("nest", 1), named("nest", 2), 1, 2];
    assert!(ids.iter().enumerate().all(|(i, id)| !ids[..i].contains(id)));
}

/// A machine of five metres has one picture for all of it. Each of its pixels is then as large as a finger, and what is as large as
/// a hand has to come from the engine.
#[test]
fn a_large_model_has_stains_where_its_own_picture_is_soft() {
    let grey = skins::Picture { width: 1, height: 1, pixels: vec![[130, 130, 130, 255]] };
    let rough = skins::Picture { width: 1, height: 1, pixels: vec![[255, 230, 0, 255]] };
    let pictures = skins::Pictures { color: Some(&grey), rough: Some(&rough), ..Default::default() };
    let gpu = wait(Gpu::without_screen()).unwrap();
    let mut renderer = Renderer::new(gpu, wgpu::TextureFormat::Rgba8UnormSrgb, 160, 90);
    let mut seen = |large: f32| {
        let uv = UPRIGHT.map(|uv| uv.map(|v| v / large));
        let pack = load(&mut renderer, &wall_with(&pictures, uv, skins::extra::NONE));
        let wall = Body { at: Vec3::new(0.0, 0.0, -1.2), ..wall_at(&pack, 0.0) };
        let picture = renderer.draw_picture(&front_light(vec![wall], Vec3::new(0.5, 0.6, 0.7)), 12).unwrap();
        let line: Vec<f32> = (50..110).map(|x| f32::from(picture.pixel(x, 45)[1])).collect();
        let middle = line.iter().sum::<f32>() / 60.0;
        (middle, (line.iter().map(|v| (v - middle) * (v - middle)).sum::<f32>() / 60.0).sqrt())
    };
    let (small, large) = (seen(1.0), seen(10.0));
    println!("small {small:?}, large {large:?}");
    assert!(large.1 > small.1 + 2.0, "small {small:?}, large {large:?}");
    assert!((small.0 - large.0).abs() < small.0 * 0.12, "it is as bright as before: {small:?} and {large:?}");
}

#[test]
fn an_imported_model_wears_its_own_picture_the_right_way_up() {
    let file = wall_file(&four_colours(), None, UPRIGHT);
    let grey = skins::Picture { width: 1, height: 1, pixels: vec![[128, 128, 128, 255]] };
    let other = wall_file(&grey, None, UPRIGHT);
    let format = wgpu::TextureFormat::Rgba8UnormSrgb;
    let mut pictures = Vec::new();
    for packed in [true, false] {
        let mut gpu = wait(Gpu::without_screen()).unwrap();
        if !packed {
            // A card that cannot read packed pictures, as in many phones. It keeps its clock, because this software
            // renderer (Mesa 23.2) otherwise reads how bright a picture is before that picture is finished.
            let wish = wgpu::DeviceDescriptor {
                required_features: wgpu::Features::TIMESTAMP_QUERY,
                ..Default::default()
            };
            let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
            let adapter = wait(instance.request_adapter(&Default::default())).unwrap();
            (gpu.device, gpu.queue) = wait(adapter.request_device(&wish)).unwrap();
        }
        let mut renderer = Renderer::new(gpu, format, 160, 90);
        // Skins of a second file must not get mixed up with those of the first.
        let (second, first) = (load(&mut renderer, &other), load(&mut renderer, &file));
        let scene = front_light(vec![wall_at(&first, -1.1), wall_at(&second, 1.1)], Vec3::new(0.0, 0.3, 1.0));
        pictures.push(renderer.draw_picture(&scene, 12).unwrap());
    }
    for picture in &pictures {
        // One metre at 4.5 metres is 18 pixels.
        let at = |x: f32, y: f32| picture.pixel((80.0 + (x - 1.1) * 18.0) as u32, (45.0 - y * 18.0) as u32);
        let [r, g, b] = at(-0.5, 0.5);
        let is =
            |most: u8, a: u8, b: u8| most > 90 && most > a.saturating_add(60) && most > b.saturating_add(60);
        assert!(is(r, g, b), "the top left is red, not {:?}", [r, g, b]);
        let [r, g, b] = at(0.5, 0.5);
        assert!(is(g, r, b), "the top right is green, not {:?}", [r, g, b]);
        let [r, g, b] = at(-0.5, -0.5);
        assert!(is(b, r, g), "the bottom left is blue, not {:?}", [r, g, b]);
        let [r, g, b] = at(0.5, -0.5);
        assert!(
            r > 90 && r.abs_diff(g) < 30 && r.abs_diff(b) < 40,
            "the bottom right is white, not {:?}",
            [r, g, b]
        );
        let [r, g, b] = at(2.6, 0.5);
        assert!(
            r > 50 && r.abs_diff(g) < 25 && r.abs_diff(b) < 40,
            "the other wall is grey, not {:?}",
            [r, g, b]
        );
    }
    let differ =
        pictures[0].pixels.iter().zip(&pictures[1].pixels).filter(|(a, b)| a.abs_diff(**b) > 12).count();
    assert!(differ < 300, "without packed pictures {differ} of 57,600 numbers differ");
}

#[test]
fn a_tint_colours_paint_and_leaves_metal_alone() {
    let grey = skins::Picture { width: 1, height: 1, pixels: vec![[170, 170, 170, 255]] };
    let made_of = |metal: u8| {
        let rough = skins::Picture { width: 1, height: 1, pixels: vec![[255, 200, metal, 255]] };
        worn_wall(&skins::Pictures { color: Some(&grey), rough: Some(&rough), ..Default::default() }, UPRIGHT)
    };
    let gpu = wait(Gpu::without_screen()).unwrap();
    let mut renderer = Renderer::new(gpu, wgpu::TextureFormat::Rgba8UnormSrgb, 160, 90);
    let (paint, metal) = (load(&mut renderer, &made_of(0)), load(&mut renderer, &made_of(255)));
    let red = |pack: &Pack, x: f32| Body { tint: Vec3::new(1.0, 0.25, 0.25), ..wall_at(pack, x) };
    let scene = front_light(vec![red(&paint, -1.1), red(&metal, 1.1)], Vec3::new(0.0, 0.3, 1.0));
    let picture = renderer.draw_picture(&scene, 12).unwrap();
    let (paint, metal) = (picture.pixel(60, 45), picture.pixel(100, 45));
    println!("paint {paint:?}, metal {metal:?}");
    assert!(paint[0] > paint[1].saturating_mul(2), "paint takes the tint, not {paint:?}");
    assert!(metal[0] > 15 && metal[0].abs_diff(metal[1]) < 20, "metal keeps its colour, not {metal:?}");
}

#[test]
fn bumps_in_a_picture_catch_the_light_from_their_side() {
    let grey = skins::Picture { width: 1, height: 1, pixels: vec![[150, 150, 150, 255]] };
    // Everything on it leans to the right, or up. Green points up, as in glTF.
    let lean = |x: f32, y: f32| {
        let part = |v: f32| (v * 127.5 + 127.5) as u8;
        skins::Picture { width: 1, height: 1, pixels: vec![[part(x), part(y), part(0.8), 255]] }
    };
    let (right, up) = (lean(0.6, 0.0), lean(0.0, 0.6));
    let format = wgpu::TextureFormat::Rgba8UnormSrgb;
    let mut renderer = Renderer::new(wait(Gpu::without_screen()).unwrap(), format, 160, 90);
    let mirrored = [[1.0, 1.0], [0.0, 1.0], [0.0, 0.0], [1.0, 0.0]];
    // The picture lies on its side: what was its right points up.
    let turned = [[0.0, 0.0], [0.0, 1.0], [1.0, 1.0], [1.0, 0.0]];
    let (x, y) = (Vec3::X, Vec3::Y);
    let cases = [
        ("leaning right", &right, UPRIGHT, x),
        ("leaning up", &up, UPRIGHT, y),
        ("leaning right in a mirror", &right, mirrored, -x),
        ("leaning up in a mirror", &up, mirrored, y),
        ("leaning right on its side", &right, turned, y),
        ("leaning up on its side", &up, turned, -x),
    ];
    for (name, slope, uv, towards) in cases {
        let wall = load(&mut renderer, &wall_file(&grey, Some(slope), uv));
        let mut bright = |sun: Vec3| {
            let scene = front_light(vec![wall_at(&wall, 0.0)], sun + Vec3::Z);
            i32::from(renderer.draw_picture(&scene, 12).unwrap().pixel(80, 45)[1])
        };
        let (lit, unlit) = (bright(towards), bright(-towards));
        // The sky is brighter than the ground, so up and down are not quite the same.
        assert!(
            lit > unlit + 40,
            "{name}: {lit} when the light comes from there, and {unlit} when it does not"
        );
        let aside = Vec3::new(towards.y, towards.x, 0.0);
        let (one, other) = (bright(aside), bright(-aside));
        assert!(one.abs_diff(other) < 28, "{name}: {one} and {other} with light from the two other sides");
    }
}

#[test]
fn one_sees_and_the_sun_shines_through_holes_and_what_glows_shines_in_the_dark() {
    // The left half is not there.
    let half = |on: [u8; 4], off: [u8; 4]| {
        let pixels = (0..64 * 64).map(|i| if i % 64 < 32 { off } else { on }).collect();
        skins::Picture { width: 64, height: 64, pixels }
    };
    let color = half([20, 200, 20, 255], [0, 0, 0, 0]);
    let format = wgpu::TextureFormat::Rgba8UnormSrgb;
    let mut renderer = Renderer::new(wait(Gpu::without_screen()).unwrap(), format, 160, 90);
    let leaf = skins::Pictures { color: Some(&color), holes: Some(0.5), ..Default::default() };
    let leaf = load(&mut renderer, &worn_wall(&leaf, UPRIGHT));
    let white = skins::Picture { width: 1, height: 1, pixels: vec![[230, 230, 230, 255]] };
    let back = load(&mut renderer, &wall_file(&white, None, UPRIGHT));
    // A white wall stands one metre behind it, and the sun is straight behind the eye.
    let behind =
        Body { id: 7, at: Vec3::new(0.0, 0.0, -5.5), scale: Vec3::new(3.0, 3.0, 1.0), ..wall_at(&back, 0.0) };
    for kind in ["a body", "copies"] {
        let mut scene = front_light(vec![behind.clone()], Vec3::new(0.35, 0.0, 1.0));
        if kind == "a body" {
            scene.bodies.push(wall_at(&leaf, 0.0));
        } else {
            let levels = vec![(leaf.mesh("wall", 1.0).unwrap(), 100.0)];
            let white = Vec3::new(1.0, 1.0, 1.0);
            scene.copies.push(Copies {
                id: 9,
                at: Vec3::new(0.0, 0.0, -4.5),
                turn: Quat::NONE,
                reach: 2.0,
                kinds: Arc::new(vec![CopyKind { levels, reach: 1.5, casts: true, ..CopyKind::default() }]),
                list: Arc::new(vec![Copied::new(0, Vec3::ZERO, Quat::NONE, 1.0, white)]),
            });
        }
        let picture = renderer.draw_picture(&scene, 12).unwrap();
        let at = |x: f32, y: f32| picture.pixel((80.0 + x * 18.0) as u32, (45.0 - y * 18.0) as u32);
        let [r, g, _] = at(0.5, 0.0);
        assert!(g > 50 && g > r.saturating_mul(3), "{kind}: the leaf is green, not {:?}", at(0.5, 0.0));
        let [r, g, _] = at(-0.7, 0.0);
        assert!(
            r > 120 && r.abs_diff(g) < 40,
            "{kind}: the wall is seen through it, not {:?}",
            at(-0.7, 0.0)
        );
        // The leaf's shadow is a third of a metre to its left, so just beside the leaf it is dark.
        let (dark, light) = (at(-0.12, 0.0)[0], at(-0.8, 0.0)[0]);
        assert!(
            light > dark.saturating_add(30),
            "{kind}: through the hole it is {light}, in the shadow {dark}"
        );
    }
    let glow = half([255, 40, 20, 255], [0, 0, 0, 255]);
    let sign = skins::Pictures { color: Some(&white), glow: Some(&glow), ..Default::default() };
    let sign = load(&mut renderer, &worn_wall(&sign, UPRIGHT));
    let mut night = scene(vec![]);
    night.bodies = vec![wall_at(&sign, 0.0)];
    (night.sky.strength, night.sky.sun_strength) = (0.02, 0.0);
    let picture = renderer.draw_picture(&night, 12).unwrap();
    let (on, off) = (picture.pixel(89, 45), picture.pixel(71, 45));
    assert!(on[0] > 120 && on[0] > on[2].saturating_add(40), "the sign is red, not {on:?}");
    assert!(off[0] < on[0] / 2, "only half of it shines, but the other half is {off:?}");
}

#[test]
fn an_imported_model_is_there_before_its_pictures_are() {
    let file = wall_file(&four_colours(), None, UPRIGHT);
    let format = wgpu::TextureFormat::Rgba8UnormSrgb;
    let mut renderer = Renderer::new(wait(Gpu::without_screen()).unwrap(), format, 160, 90);
    let pack = Pack::default();
    assert!(pack.kind("wall").is_none() && !pack.is_whole());
    pack.more(&file).unwrap();
    let mut seen = Vec::new();
    while pack.take_one(&mut renderer).unwrap() {
        let Some(mesh) = pack.mesh("wall", 1.0) else { continue };
        let scene = front_light(vec![Body { mesh, ..wall_at(&pack, 0.0) }], Vec3::new(0.0, 0.3, 1.0));
        let picture = renderer.draw_picture(&scene, 12).unwrap();
        seen.push(picture.pixel(71, 36));
    }
    // First the shape, then the coarse picture, then the fine one.
    assert_eq!(seen.len(), 3);
    let [r, g, b] = seen[0];
    assert!(
        r > 20 && r.abs_diff(g) < 25 && r.abs_diff(b) < 40,
        "without a picture it is grey, not {:?}",
        seen[0]
    );
    assert!(is_red(seen[1]) && is_red(seen[2]), "{seen:?}");
    assert!(seen[1].iter().zip(seen[2]).all(|(a, b)| a.abs_diff(b) < 12), "{seen:?}");
}

/// A room with a window in a wall, seen from inside. A lamp outside would light the dust there, if there were any.
#[test]
fn there_is_no_dust_in_space() {
    let look = |outside: f32, haze: f32, turn: f32| {
        let wall = |at: Vec3, size: Vec3| Item { at, size, ..Item::default() };
        let mut items = vec![
            wall(Vec3::new(0.0, -2.0, 0.0), Vec3::new(8.0, 0.5, 8.0)),
            wall(Vec3::new(0.0, 2.0, 0.0), Vec3::new(8.0, 0.5, 8.0)),
            wall(Vec3::new(-4.0, 0.0, 0.0), Vec3::new(0.5, 4.0, 8.0)),
            wall(Vec3::new(4.0, 0.0, 0.0), Vec3::new(0.5, 4.0, 8.0)),
            wall(Vec3::new(0.0, 0.0, 4.0), Vec3::new(8.0, 4.0, 0.5)),
        ];
        items.push(Item { clear: 1.0, ..wall(Vec3::new(0.0, 0.0, -4.0), Vec3::new(8.0, 4.0, 0.05)) });
        let mut scene = scene(items);
        scene.air = Air { haze, outside, ..Air::default() };
        (scene.sky.strength, scene.sky.stars, scene.sky.sun_strength) = (0.0, 0.0, 3.0);
        scene.sky.sun = Vec3::new(1.0, 0.3, 0.2);
        // Before the wall behind the eye, and hidden from the window.
        scene.lights.push(Light {
            at: Vec3::new(0.0, 1.5, 2.0),
            color: Vec3::new(1.0, 1.0, 1.0),
            reach: 5.0,
            ..Light::default()
        });
        scene.eye.turn = Quat::around(Vec3::Y, turn);
        (scene.look.darkest, scene.look.brightest) = (0.25, 0.25);
        scene
    };
    let pictures = draw(&[
        look(1.0, 0.02, 0.0),
        look(0.0, 0.02, 0.0),
        look(1.0, 0.15, std::f32::consts::PI),
        look(0.0, 0.15, std::f32::consts::PI),
        look(0.0, 0.0, std::f32::consts::PI),
    ]);
    let [everywhere, indoors, own, own_too, clear] =
        [0, 1, 2, 3, 4].map(|i| pictures[i].pixel(80, 30).map(i32::from)[0]);
    println!("through the window the dark is {everywhere} with dust outside, and {indoors} without");
    println!("inside the lamp lights the dust as {own} and {own_too}, and without dust it is {clear}");
    assert!(everywhere > 20 && indoors < everywhere / 3);
    assert!((own - own_too).abs() < 6 && (own_too - clear).abs() > 8, "the dust in the room stays");
}

/// On a station that spins, worlds and stars go by outside of the windows. Each picture uses the last one, and has to know
/// where they were in it.
#[test]
fn what_is_in_a_turning_sky_stays_sharp() {
    let gpu = wait(Gpu::without_screen()).unwrap();
    let mut renderer = Renderer::new(gpu, wgpu::TextureFormat::Rgba8UnormSrgb, 320, 180);
    let at = |angle: f32, scene: &mut Scene| {
        let turn = Quat::around(Vec3::Y, angle);
        scene.sky.turn = turn;
        scene.sky.sun = turn.turn(Vec3::new(0.5, 0.6, 1.0).direction_or(Vec3::Y));
        scene.sky.globe = Some(Globe {
            way: turn.turn(Vec3::new(0.0, 0.0, -1.0)),
            size: 0.7,
            color: Vec3::new(0.6, 0.6, 0.6),
            air: Vec3::new(0.2, 0.3, 0.5),
        });
    };
    let mut still = scene(Vec::new());
    (still.sky.strength, still.sky.stars, still.sky.sun_strength) = (0.0, 1.0, 3.0);
    (still.look.darkest, still.look.brightest) = (0.5, 0.5);
    at(0.0, &mut still);
    let sharp = |picture: &Picture| {
        let value = |x: u32, y: u32| i32::from(picture.pixel(x, y)[1]);
        let all = (90..230).flat_map(|x| (30..150).map(move |y| (x, y)));
        all.map(|(x, y)| (value(x, y) - value(x + 1, y)).abs()).sum::<i32>()
    };
    let calm = sharp(&renderer.draw_picture(&still, 40).unwrap());
    let turning = renderer.draw_film(&still, 40, |i, scene| at((i as f32 - 39.0) * 0.004, scene)).unwrap();
    let turning = sharp(&turning);
    println!("differences between neighbours: {calm} when it is still, and {turning} when it turns");
    assert!(turning * 100 > calm * 80, "a world that goes by is smeared: {turning} of {calm}");
}

/// A world in the sky hides the stars behind it, has a day and a night, and takes the sun away when it is before it.
#[test]
fn a_globe_hangs_in_the_sky_and_hides_the_sun() {
    let look = |sun: Vec3, way: Vec3| {
        let mut scene = scene(vec![Item {
            at: Vec3::new(0.0, -3.0, -6.0),
            size: Vec3::new(8.0, 0.2, 8.0),
            ..Item::default()
        }]);
        (scene.sky.strength, scene.sky.stars, scene.sky.sun_strength, scene.sky.sun) = (0.0, 0.0, 3.0, sun);
        scene.sky.globe =
            Some(Globe { way, size: 0.3, color: Vec3::new(0.6, 0.5, 0.4), air: Vec3::new(0.4, 0.6, 1.0) });
        (scene.look.darkest, scene.look.brightest) = (0.5, 0.5);
        scene
    };
    let ahead = Vec3::new(0.0, 0.15, -1.0);
    let sun = Vec3::new(1.0, 0.6, 0.2);
    let pictures = draw(&[look(sun, ahead), look(sun, sun)]);
    let light = |i: usize, x: u32, y: u32| pictures[i].pixel(x, y).map(i32::from).iter().take(3).sum::<i32>();
    // It has land, seas and clouds, so one point alone says little.
    let around = |x: u32, y: u32| {
        let all = (x - 4..=x + 4).flat_map(|x| (y - 4..=y + 4).map(move |y| (x, y)));
        all.map(|(x, y)| light(0, x, y)).sum::<i32>() / 81
    };
    let (day, night) = (around(94, 28), around(66, 28));
    let (lit, hidden) = (light(0, 80, 80), light(1, 80, 80));
    println!(
        "its day {day}, its night {night}; the floor in the sun {lit}, and when the globe is before the sun {hidden}"
    );
    assert!(day > night + 60, "the sun is on the right, so its left side is dark");
    assert!(lit > 100 && hidden < lit / 4, "a globe before the sun takes its light away");
}

#[test]
fn a_wall_stops_a_lamp_however_many_there_are() {
    let white = Vec3::new(1.0, 1.0, 1.0);
    let floor = |others: u64| {
        let slab = |at, size| Item { at, size, color: white * 0.6, ..Item::default() };
        let mut scene = scene(vec![
            slab(Vec3::new(0.0, -1.5, -5.0), Vec3::new(30.0, 0.2, 30.0)),
            slab(Vec3::new(4.0, 1.0, -5.0), Vec3::new(0.3, 5.0, 30.0)),
        ]);
        (scene.sky.strength, scene.sky.stars, scene.sky.sun_strength) = (0.0, 0.0, 0.0);
        (scene.look.darkest, scene.look.brightest, scene.look.grain) = (1.0, 1.0, 0.0);
        let lamp =
            |id, at, reach, strength| Light { id, at, reach, strength, color: white, ..Light::default() };
        scene.lights.push(lamp(1, Vec3::new(7.0, 1.5, -6.0), 14.0, 200.0));
        let near = |i: u64| lamp(10 + i, Vec3::new(-1.0, 0.0, -0.01 * i as f32), 16.0, 1e-4);
        scene.lights.extend((0..others).map(near));
        let picture = draw(&[scene]).remove(0);
        let all = (50..90).flat_map(|y| (20..110).map(move |x| (x, y)));
        all.map(|(x, y)| picture.pixel(x, y).iter().take(3).map(|part| f32::from(*part)).sum::<f32>())
            .sum::<f32>()
            / 10800.0
    };
    let lit = [0, 60, 230].map(floor);
    println!("the floor before the wall, with 0, 60 and 230 other lamps: {lit:.1?} of 255");
    assert!(lit.iter().all(|light| *light < 1.5), "a lamp shines through a wall: {lit:?}");
}

/// When the card is too slow, pictures get smaller by themselves, and larger again later. Everything that is smoothed over many
/// pictures once started anew then, and people saw the light flicker.
#[test]
fn light_does_not_flicker_when_the_picture_gets_another_size() {
    let mut scene = room(0.0);
    scene.look.grain = 0.0;
    let gpu = wait(Gpu::without_screen()).unwrap();
    let mut renderer = Renderer::new(gpu, wgpu::TextureFormat::Rgba8UnormSrgb, 320, 180);
    // The size changes at picture 60, from the first scale to the second.
    let mut film = |scales: [f32; 2], last: u32| {
        let resize = |i: u32, _: &mut Scene, renderer: &mut Renderer| {
            renderer.set_scale(scales[usize::from(i >= 60)]);
        };
        renderer.draw_changing(&scene, last, resize).unwrap()
    };
    // Blocks of 16 by 16, so that only light counts and not how sharp an edge is.
    let blocks = |picture: &Picture| -> Vec<f32> {
        let block = |x: u32, y: u32| {
            let all = (0..256).map(|i| picture.pixel(x * 16 + i % 16, y * 16 + i / 16));
            all.map(|p| p.iter().take(3).map(|part| f32::from(*part)).sum::<f32>()).sum::<f32>() / 768.0
        };
        let (across, down) = (picture.width / 16, picture.height / 16);
        (0..down).flat_map(|y| (0..across).map(move |x| (x, y))).map(|(x, y)| block(x, y)).collect()
    };
    let most = |a: &[f32], b: &[f32]| a.iter().zip(b).map(|(a, b)| (a - b).abs()).fold(0.0, f32::max);
    let mut jumps = Vec::new();
    for last in [60, 61, 63] {
        let calm = blocks(&film([0.87, 0.87], last));
        jumps.push(most(&blocks(&film([0.87, 0.75], last)), &calm));
    }
    let settled = most(&blocks(&film([0.75, 0.75], 63)), &blocks(&film([0.87, 0.87], 63)));
    println!(
        "the most that any part changes, 1, 2 and 4 pictures after a new size: {jumps:.2?} of 255. Always small: {settled:.2}"
    );
    assert!(jumps.iter().all(|jump| *jump < 4.0), "light flickers: {jumps:?}");
}
