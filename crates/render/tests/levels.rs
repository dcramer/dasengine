//! Things far away have fewer triangles, and nobody can see it.

use das_math::{DVec3, Quat, Vec3, cos, sin};
use das_render::{Air, Body, Eye, Gpu, Item, Look, Mesh, MeshPoint, Packed, Picture, Renderer, Scene, wait};

const WIDE: u32 = 320;
const TALL: u32 = 180;

/// A ball with dents all over it, white with a red belt.
fn dented() -> Packed {
    let (across, down) = (160_u32, 80_u32);
    let mut mesh = Mesh::default();
    for v in 0..=down {
        for u in 0..=across {
            let (a, b) = (
                (u % across) as f32 / across as f32 * std::f32::consts::TAU,
                v as f32 / down as f32 * std::f32::consts::PI,
            );
            let way = Vec3::new(sin(b) * cos(a), cos(b), sin(b) * sin(a));
            let dent = 1.0 + 0.08 * sin(a * 9.0) * sin(b * 11.0) * sin(b);
            let red = (0.42..0.58).contains(&(v as f32 / down as f32));
            let color = if red { Vec3::new(0.9, 0.04, 0.04) } else { Vec3::new(0.8, 0.8, 0.8) };
            mesh.points.push(MeshPoint {
                at: way * dent,
                facing: way,
                color,
                roughness: 0.8,
                ..MeshPoint::default()
            });
        }
    }
    let row = across + 1;
    for v in 0..down {
        for u in 0..across {
            let at = v * row + u;
            let ends = [v == 0, v == down - 1];
            if !ends[0] {
                mesh.order.extend([at, at + 1, at + row]);
            }
            if !ends[1] {
                mesh.order.extend([at + 1, at + row + 1, at + row]);
            }
        }
    }
    Packed::from(&mesh)
}

fn renderer() -> Renderer {
    let gpu = wait(Gpu::without_screen())
        .expect("a software renderer is enough. On Ubuntu: apt install mesa-vulkan-drivers");
    Renderer::new(gpu, wgpu::TextureFormat::Rgba8UnormSrgb, WIDE, TALL)
}

fn scene(bodies: Vec<Body>) -> Scene {
    let eye = Eye { turn: Quat::NONE, field_of_view: 1.0, at: DVec3::ZERO };
    let mut scene = Scene { air: Air { haze: 0.0, ..Air::default() }, bodies, ..Scene::empty(eye) };
    scene.look = Look { grain: 0.0, even: 0.0, darkest: 0.5, brightest: 0.5, ..Look::default() };
    let size = Vec3::new(400.0, 1.0, 400.0);
    scene.items = vec![Item { at: Vec3::new(0.0, -4.0, -100.0), size, ..Item::default() }];
    scene
}

/// The share of pixels in `b` whose colour is not found within a pixel of there in `a`, among those that the ball covers.
/// An outline may move by less than a pixel, which is what a level promises.
fn differs(a: &Picture, b: &Picture, covers: f32) -> f32 {
    let mut count = 0;
    for y in 1..TALL - 1 {
        for x in 1..WIDE - 1 {
            let near: Vec<[u8; 3]> = (0..9).map(|i| a.pixel(x + i % 3 - 1, y + i / 3 - 1)).collect();
            let fits = |i: usize| {
                let (low, high) =
                    near.iter().fold((255, 0), |(low, high), p| (p[i].min(low), p[i].max(high)));
                (low.saturating_sub(12)..=high.saturating_add(12)).contains(&b.pixel(x, y)[i])
            };
            count += u32::from(!(0..3).all(fits));
        }
    }
    count as f32 / covers
}

#[test]
fn far_things_have_fewer_triangles_and_look_the_same() {
    let whole = dented();
    let with = whole.clone().with_levels();
    println!("{:?}", with.levels);
    assert!(with.levels.len() >= 4, "a ball of 25,000 triangles should have many levels: {:?}", with.levels);
    let mut renderer = renderer();
    let (whole, with) = (renderer.add_packed(&whole), renderer.add_packed(&with));
    let mut last = u64::MAX;
    for far in [1.3_f32, 3.0, 12.0, 40.0] {
        let mut see = |mesh| {
            let body = Body { id: 1, mesh, at: Vec3::new(0.0, 0.0, -far), ..Body::default() };
            (renderer.draw_picture(&scene(vec![body]), 16).unwrap(), renderer.triangles())
        };
        let ((full, all), (seen, used)) = (see(whole), see(with));
        let across = TALL as f32 / far / 0.546;
        let share = differs(&full, &seen, (across * across * 0.785).min((WIDE * TALL) as f32));
        println!("{far} m: {used} of {all} triangles, {:.1} % of it differs", share * 100.0);
        assert!(share < 0.01, "at {far} m one can see that it has fewer triangles: {share}");
        assert!(used <= last, "further away it has more triangles: {used} after {last}");
        last = used;
    }
    assert!(last < 1500, "at 40 m it still has {last} triangles");
}
