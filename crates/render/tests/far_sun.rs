//! Shadows far away.

use das_math::{DVec3, Quat, Vec3};
use das_render::{Air, Eye, Gpu, Item, Look, Picture, Renderer, Scene, wait};

/// A plain, and a tower of 60 metres on it, 500 metres ahead. The sun comes from the left.
fn plain(eye: DVec3, tower: bool) -> Scene {
    let turn = Quat::around(Vec3::X, -0.22);
    let mut scene = Scene {
        air: Air { haze: 0.0, ..Air::default() },
        ..Scene::empty(Eye { turn, field_of_view: 0.5, at: eye })
    };
    scene.look = Look { grain: 0.0, even: 0.0, darkest: 0.5, brightest: 0.5, ..Look::default() };
    scene.sky.sun = Vec3::new(-0.8, 0.6, 0.0).direction_or(Vec3::Y);
    let item = |id, at: DVec3, size| Item { id, at: (at - eye).narrow(), size, ..Item::default() };
    scene.items = vec![item(1, DVec3::new(0.0, -1.0, 0.0), Vec3::new(3000.0, 2.0, 3000.0))];
    if tower {
        scene.items.push(item(2, DVec3::new(0.0, 30.0, -500.0), Vec3::new(20.0, 60.0, 20.0)));
    }
    scene
}

const WIDE: u32 = 240;

/// The columns where the ground at 500 metres is in shadow, to the right of the tower.
fn dark(with: &Picture, without: &Picture) -> Vec<u32> {
    let row = 80;
    let sum = |picture: &Picture, x| picture.pixel(x, row).iter().map(|v| u32::from(*v)).sum::<u32>();
    (0..WIDE).filter(|x| sum(with, *x) * 10 < sum(without, *x) * 8).collect()
}

#[test]
fn a_tower_far_away_has_a_shadow_that_stays_where_it_is() {
    let gpu = wait(Gpu::without_screen())
        .expect("a software renderer is enough. On Ubuntu: apt install mesa-vulkan-drivers");
    let mut renderer = Renderer::new(gpu, wgpu::TextureFormat::Rgba8UnormSrgb, WIDE, 160);
    // The map is drawn in the first picture and kept for some more. The eye moves along the ground meanwhile.
    let start = DVec3::new(0.0, 112.0, 0.0);
    let mut seen = |tower| {
        let from = |i: u32| plain(start + DVec3::X * f64::from(i) * 2.9, tower);
        renderer.draw_film(&from(0), 7, |i, scene| *scene = from(i)).unwrap()
    };
    let (with, without) = (seen(true), seen(false));
    let dark = dark(&with, &without);
    // The tower stands 20 metres to the left now. Its shadow is 80 metres long and starts at its foot.
    let column = |metres: f32| 120.0 + metres / 512.0 / 0.2553 * 80.0;
    let (first, end) = (dark.first().copied().unwrap_or(0) as f32, dark.last().copied().unwrap_or(0) as f32);
    println!("dark from {first} to {end}, and it should be {} to {}", column(-30.0), column(70.0));
    assert!((end - column(70.0)).abs() < 5.0, "the shadow ends at {end}");
    assert!(dark.len() as f32 > (column(70.0) - column(0.0)) * 0.9, "the shadow has holes: {dark:?}");
}
