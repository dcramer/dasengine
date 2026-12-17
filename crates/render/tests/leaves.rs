//! Leaves are thin.

use das_math::{DVec3, Quat, Vec3};
use das_render::{Air, Eye, Gpu, Item, Light, Look, Renderer, Scene, material, wait};

/// A leaf 2 metres ahead at night, with one lamp. How bright its middle is: red, green, blue.
fn seen(material: u32, lamp: Vec3, wall: bool) -> [u32; 3] {
    let gpu = wait(Gpu::without_screen())
        .expect("a software renderer is enough. On Ubuntu: apt install mesa-vulkan-drivers");
    let mut renderer = Renderer::new(gpu, wgpu::TextureFormat::Rgba8UnormSrgb, 96, 96);
    let eye = Eye { turn: Quat::NONE, field_of_view: 0.8, at: DVec3::ZERO };
    let mut scene = Scene { air: Air { haze: 0.0, ..Air::default() }, ..Scene::empty(eye) };
    scene.look = Look { grain: 0.0, even: 0.0, darkest: 0.5, brightest: 0.5, ..Look::default() };
    let (color, size) = (Vec3::new(0.3, 0.5, 0.2), Vec3::new(1.0, 1.0, 0.01));
    scene.items =
        vec![Item { id: 1, at: Vec3::new(0.0, 0.0, -2.0), size, color, material, ..Item::default() }];
    if wall {
        let at = Vec3::new(0.0, 0.0, -2.5);
        scene.items.push(Item { id: 2, at, size: Vec3::new(4.0, 4.0, 0.1), ..Item::default() });
    }
    scene.lights =
        vec![Light { id: 3, at: lamp, strength: 6.0, cone: 7.0, shadows: true, ..Light::default() }];
    let picture = renderer.draw_picture(&scene, 12).unwrap();
    [0, 1, 2].map(|part| (40..56).map(|x| u32::from(picture.pixel(x, 48)[part])).sum::<u32>() / 16)
}

#[test]
fn a_lamp_shines_through_a_leaf_but_not_through_a_board() {
    let behind = Vec3::new(0.0, 0.3, -3.2);
    let (leaf, board) = (seen(material::LEAF, behind, false), seen(material::PLAIN, behind, false));
    let shaded = seen(material::LEAF, behind, true);
    println!("leaf {leaf:?}, board {board:?}, leaf behind a wall {shaded:?}");
    assert!(leaf[1] > board[1] + 30 && leaf[1] > leaf[2] * 2, "nothing comes through a leaf");
    assert!(shaded[1] < board[1] + 12, "light comes through a wall and then a leaf");
}
