//! What is behind a wall is not drawn, and nobody can tell.

use das_math::{DVec3, Quat, Vec3, cos, sin};
use das_render::{
    Air, Body, Copied, Copies, CopyKind, Detail, Eye, Gpu, Item, Light, Look, Mesh, MeshId, MeshPoint,
    Renderer, Scene, wait,
};
use std::sync::Arc;

const WIDE: u32 = 333;
const TALL: u32 = 187;

/// A ball of about 2,000 triangles and one metre across.
fn ball() -> Mesh {
    let (across, down) = (44_u32, 24_u32);
    let mut mesh = Mesh::default();
    for v in 0..=down {
        for u in 0..=across {
            let a = (u % across) as f32 / across as f32 * std::f32::consts::TAU;
            let b = v as f32 / down as f32 * std::f32::consts::PI;
            let way = Vec3::new(sin(b) * cos(a), cos(b), sin(b) * sin(a));
            let color = Vec3::new(0.8, 0.5, 0.2);
            // Matte so screen-space normal derivatives (`bend`) do not vary with draw order across
            // silhouette quads on Apple Silicon TBDR (Metal), where `hidden` compacts in GPU order.
            mesh.points.push(MeshPoint {
                at: way * 0.5,
                facing: way,
                color,
                roughness: 1.0,
                ..MeshPoint::default()
            });
        }
    }
    let row = across + 1;
    for v in 0..down {
        for u in 0..across {
            let at = v * row + u;
            mesh.order.extend([at, at + 1, at + row, at + 1, at + row + 1, at + row]);
        }
    }
    mesh
}

/// 100 balls and 300 copies behind a wall with a window and a slit in it, and some beside it, over it and before it.
fn scene(mesh: MeshId, eye: Eye) -> Scene {
    let mut scene = Scene { air: Air { haze: 0.0, ..Air::default() }, ..Scene::empty(eye) };
    scene.look = Look { grain: 0.0, even: 0.0, darkest: 0.5, brightest: 0.5, ..Look::default() };
    let from_eye = |at: Vec3| (at.wide() - eye.at).narrow();
    let wall = |x: f32, y: f32, wide: f32, tall: f32| Item {
        at: from_eye(Vec3::new(x, y, -8.0)),
        size: Vec3::new(wide, tall, 0.4),
        ..Item::default()
    };
    let floor = Item {
        at: from_eye(Vec3::new(0.0, -2.0, -30.0)),
        size: Vec3::new(90.0, 0.2, 90.0),
        ..Item::default()
    };
    scene.items = vec![
        floor,
        wall(-5.0, 0.0, 8.0, 5.0),
        // A window of a metre, and a slit of 6 cm.
        wall(0.0, -1.5, 2.0, 2.0),
        wall(0.0, 1.5, 2.0, 2.0),
        wall(3.0, 0.0, 3.88, 5.0),
        wall(7.0, 0.0, 4.0, 5.0),
    ];
    let at = |i: u32, deep: f32| {
        let (x, y) = ((i % 20) as f32 * 1.3 - 12.4, (i / 20 % 5) as f32 * 0.9 - 1.4);
        from_eye(Vec3::new(x, y, deep - (i % 7) as f32))
    };
    scene.bodies = (0..100)
        .map(|i| Body { id: u64::from(i) + 1, mesh, at: at(i, -11.0), ..Body::default() })
        .chain([Body { id: 900, mesh, at: from_eye(Vec3::new(-1.0, -0.8, -5.0)), ..Body::default() }])
        .collect();
    let kind = CopyKind { levels: vec![(mesh, 200.0)], reach: 0.5, casts: true, ..CopyKind::default() };
    let middle = from_eye(Vec3::new(0.0, 0.0, -25.0));
    let list = (0..300)
        .map(|i| {
            let from = at(i % 100, -20.0 - (i / 100) as f32 * 4.0) - middle;
            Copied::new(0, from, Quat::NONE, 0.8, Vec3::new(0.3, 0.9, 0.3))
        })
        .collect();
    scene.copies = vec![Copies {
        id: 5,
        at: middle,
        turn: Quat::NONE,
        reach: 30.0,
        kinds: Arc::new(vec![kind]),
        list: Arc::new(list),
    }];
    scene.lights = vec![Light {
        id: 7,
        at: from_eye(Vec3::new(2.0, 3.0, -4.0)),
        strength: 30.0,
        reach: 40.0,
        cone: 7.0,
        ..Light::default()
    }];
    scene
}

fn renderer() -> Renderer {
    let gpu = wait(Gpu::without_screen())
        .expect("a software renderer is enough. On Ubuntu: apt install mesa-vulkan-drivers");
    Renderer::with_detail(gpu, wgpu::TextureFormat::Rgba8UnormSrgb, WIDE, TALL, Detail::Quick)
}

#[test]
fn what_is_behind_a_wall_is_not_drawn_and_nobody_can_tell() {
    // Straight ahead, close to the slit, turned to the side, through the window, and over the wall.
    let views = [
        (DVec3::ZERO, 0.0, 0.0),
        (DVec3::new(1.0, 0.1, -6.5), 0.1, 0.0),
        (DVec3::new(-6.0, 1.0, -3.0), -0.7, 0.2),
        (DVec3::new(0.1, 0.0, -7.0), 0.0, 0.0),
        (DVec3::new(3.0, 5.0, -1.0), 0.3, -0.4),
    ];
    // Both draw the same all the time, so they also remember the same.
    let mut both = [true, false].map(|skips| {
        let mut renderer = renderer();
        renderer.skip_hidden(skips);
        let mesh = renderer.add_mesh(&ball());
        (renderer, mesh)
    });
    for (i, (at, aside, up)) in views.into_iter().enumerate() {
        let turn = Quat::around(Vec3::Y, aside) * Quat::around(Vec3::X, up);
        let eye = Eye { at, turn, field_of_view: 1.1 };
        let [with, without] = both.each_mut().map(|(renderer, mesh)| {
            let picture = renderer.draw_picture(&scene(*mesh, eye), 9).unwrap();
            (picture, renderer.count_hidden())
        });
        let [[bodies, seen], [copies, seen_copies]] = with.1;
        println!("view {i}: {seen} of {bodies} bodies and {seen_copies} of {copies} copies");
        let pixels = || (0..TALL).flat_map(|y| (0..WIDE).map(move |x| (x, y)));
        let other = pixels().filter(|(x, y)| with.0.pixel(*x, *y) != without.0.pixel(*x, *y)).count();
        assert_eq!(other, 0, "view {i}: so many pixels are not the same");
        // Through the window and over the wall one sees most of what is asked for.
        if i == 0 || i == 2 {
            assert!(bodies > 20 && seen * 5 < bodies * 2, "view {i}: {seen} of {bodies} are drawn");
            assert!(
                copies > 50 && seen_copies * 5 < copies * 2,
                "view {i}: {seen_copies} of {copies} are drawn"
            );
        }
        assert!(seen > 0, "view {i}: something can always be seen");
    }
}
