//! A mirror shows what is behind the eye, where the picture itself has nothing.

use das_math::{DVec3, Quat, Vec3};
use das_render::{
    Air, Body, Copied, Copies, CopyKind, Eye, Gpu, Item, Light, Look, Mesh, MeshPoint, Packed, Picture,
    RayShape, Renderer, Scene, bone, material, wait,
};
use std::sync::Arc;

const SIZE: u32 = 120;

fn renderer() -> Renderer {
    let gpu = wait(Gpu::without_screen())
        .expect("a software renderer is enough. On Ubuntu: apt install mesa-vulkan-drivers");
    Renderer::new(gpu, wgpu::TextureFormat::Rgba8UnormSrgb, SIZE, SIZE)
}

/// A smooth metal wall 2 metres ahead, and nothing else that the eye can see.
fn mirror() -> Scene {
    let eye = Eye { turn: Quat::NONE, field_of_view: 0.8, at: DVec3::ZERO };
    let mut scene = Scene { air: Air { haze: 0.0, ..Air::default() }, ..Scene::empty(eye) };
    scene.look = Look { grain: 0.0, even: 0.0, darkest: 0.5, brightest: 0.5, ..Look::default() };
    // Over the top of the mirror.
    scene.sky.sun = Vec3::new(0.2, 0.9, -0.5).direction_or(Vec3::Y);
    scene.sky.sun_strength = 3.0;
    scene.items = vec![Item {
        id: 1,
        at: Vec3::new(0.0, 0.0, -2.1),
        size: Vec3::new(8.0, 8.0, 0.2),
        color: Vec3::new(0.9, 0.9, 0.9),
        roughness: 0.05,
        metal: 1.0,
        ..Item::default()
    }];
    scene
}

/// The columns and rows that are clearly red.
fn red(picture: &Picture) -> Option<[u32; 4]> {
    let all = (0..SIZE * SIZE).map(|i| (i % SIZE, i / SIZE)).filter(|(x, y)| {
        let [r, g, b] = picture.pixel(*x, *y).map(u32::from);
        r > 60 && r > g * 2 && r > b * 2
    });
    all.fold(None, |found: Option<[u32; 4]>, (x, y)| {
        let [a, b, c, d] = found.unwrap_or([x, x, y, y]);
        Some([a.min(x), b.max(x), c.min(y), d.max(y)])
    })
}

/// Where something so far to the side and up ends up, if its image stands 6 metres away.
fn pixel(metres: f32) -> f32 {
    60.0 + metres / 6.0 / 0.4228 * 60.0
}

fn close(found: Option<[u32; 4]>, wanted: [f32; 4]) {
    let found = found.expect("nothing red is in the mirror");
    println!("found {found:?}, wanted {wanted:?}");
    assert!(
        found.iter().zip(wanted).all(|(a, b)| (*a as f32 - b).abs() < 3.0),
        "{found:?} and not {wanted:?}"
    );
}

#[test]
fn a_mirror_shows_a_box_behind_the_eye() {
    let mut renderer = renderer();
    let mut scene = mirror();
    assert_eq!(red(&renderer.draw_picture(&scene, 16).unwrap()), None);
    // Its front is 2 metres behind the eye, so its image is 6 metres away.
    scene.items.push(Item {
        id: 2,
        at: Vec3::new(0.8, 0.5, 2.5),
        size: Vec3::new(1.0, 0.6, 1.0),
        color: Vec3::new(0.9, 0.05, 0.05),
        rounding: 0.0,
        ..Item::default()
    });
    let found = red(&renderer.draw_picture(&scene, 16).unwrap());
    close(found, [pixel(0.3), pixel(1.3), pixel(-0.8), pixel(-0.2)]);
}

#[test]
fn a_mirror_shows_a_body_as_its_bones_hold_it() {
    let mut renderer = renderer();
    let mut scene = mirror();
    // A square in the hand of its second bone.
    let point = |(x, y)| MeshPoint {
        at: Vec3::new(x, y, 0.0),
        facing: -Vec3::Z,
        color: Vec3::new(0.9, 0.05, 0.05),
        roughness: 0.8,
        bones: [1, 0, 0, 0],
        weights: [1.0, 0.0, 0.0, 0.0],
        ..MeshPoint::default()
    };
    let points = [(-0.5, -0.5), (-0.5, 0.5), (0.5, 0.5), (0.5, -0.5)].map(point).to_vec();
    let mesh = Mesh { points, order: vec![0, 1, 2, 0, 2, 3] };
    let id = renderer.add_mesh(&mesh);
    scene.bones = vec![bone(Quat::NONE, Vec3::ZERO), bone(Quat::NONE, Vec3::new(-0.9, 0.4, 0.0))];
    scene.bodies =
        vec![Body { id: 3, mesh: id, at: Vec3::new(0.0, 0.0, 2.0), bones: 0..2, ..Body::default() }];
    let found = red(&renderer.draw_picture(&scene, 16).unwrap());
    close(found, [pixel(-1.4), pixel(-0.4), pixel(-0.9), pixel(0.1)]);
}

/// Two red squares, each on a bone of its own. A clear mirror shows them as they are. In a rough one nobody could tell, so
/// something round of the same colour stands for each.
#[test]
fn a_clear_mirror_shows_the_form_of_a_body_and_a_rough_one_its_colour() {
    let mut renderer = renderer();
    let mut scene = mirror();
    let square = |bone: u8| {
        [(-0.5, -0.5), (-0.5, 0.5), (0.5, 0.5), (0.5, -0.5)].map(|(x, y)| MeshPoint {
            at: Vec3::new(x, y, 0.0),
            facing: -Vec3::Z,
            color: Vec3::new(0.9, 0.05, 0.05),
            roughness: 0.8,
            bones: [bone, 0, 0, 0],
            weights: [1.0, 0.0, 0.0, 0.0],
            ..MeshPoint::default()
        })
    };
    let points = [square(0), square(1)].concat();
    let mesh = Mesh { points, order: vec![0, 1, 2, 0, 2, 3, 4, 5, 6, 4, 6, 7] };
    let id = renderer.add_mesh(&mesh);
    scene.bones =
        vec![bone(Quat::NONE, Vec3::new(-0.8, 0.0, 0.0)), bone(Quat::NONE, Vec3::new(0.8, 0.0, 0.0))];
    scene.bodies =
        vec![Body { id: 3, mesh: id, at: Vec3::new(0.0, 0.0, 2.0), bones: 0..2, ..Body::default() }];
    let clear = renderer.draw_picture(&scene, 16).unwrap();
    close(red(&clear), [pixel(-1.3), pixel(1.3), pixel(-0.5), pixel(0.5)]);
    let redness = |picture: &Picture, x: f32, y: f32| {
        let [r, g, b] = picture.pixel(pixel(x) as u32, pixel(y) as u32).map(f32::from);
        r / (g + b).max(1.0)
    };
    // All corners of the left one, just inside.
    for (x, y) in [(-1.2, -0.4), (-1.2, 0.4), (-0.4, -0.4), (-0.4, 0.4)] {
        let red = redness(&clear, x, y);
        assert!(red > 1.0, "the corner at {x}, {y} is missing: {red}");
    }
    scene.items[0].roughness = 0.42;
    renderer.forget();
    let rough = renderer.draw_picture(&scene, 40).unwrap();
    for x in [-0.8, 0.8] {
        let (there, beside) = (redness(&rough, x, 0.0), redness(&rough, x, 2.2));
        println!("{x}: {there:.2} red in the rough mirror, and {beside:.2} beside it");
        assert!(there > beside + 0.2, "{there} and beside it {beside}");
    }
}

/// One ray for each point is too few for a rough mirror. Neighbours and earlier pictures have to help, also where the
/// surface has bumps. What changes from one picture of a still scene to the next is grain.
#[test]
fn a_rough_mirror_shows_no_grain() {
    let mut renderer = renderer();
    let mut scene = mirror();
    for material in [material::PLAIN, material::PLATES, material::GRATE] {
        let name = material::NAMES[material as usize];
        scene.items.truncate(1);
        scene.items[0].material = material;
        scene.items[0].roughness = 0.4;
        // Bright and dark behind the eye, so that every ray finds something else.
        scene.items.extend((0..40).map(|i| Item {
            id: 10 + i,
            at: Vec3::new((i % 8) as f32 - 3.5, (i / 8) as f32 - 2.0, 2.0),
            size: Vec3::new(0.4, 0.4, 0.1),
            color: Vec3::new(1.0, 1.0, 1.0),
            glow: if i % 3 == 0 { 6.0 } else { 0.0 },
            ..Item::default()
        }));
        let pictures = [40, 41].map(|settle| renderer.draw_picture(&scene, settle).unwrap());
        let mut changed = 0.0;
        for (x, y) in (10..SIZE - 10).flat_map(|y| (10..SIZE - 10).map(move |x| (x, y))) {
            let [a, b] = [0, 1].map(|i: usize| pictures[i].pixel(x, y).map(f32::from));
            changed += (0..3).map(|i| (a[i] - b[i]).abs()).sum::<f32>() / 3.0;
        }
        changed /= ((SIZE - 20) * (SIZE - 20)) as f32;
        println!("{name}: a point changes by {changed:.2} of 255 from picture to picture");
        assert!(changed < 1.0, "{name}: {changed}");
    }
}

/// Another thread works out what rays hit, so that no picture waits for it.
#[test]
fn a_mirror_shows_a_model_once_another_thread_has_shaped_it() {
    let mut renderer = renderer();
    renderer.shape_elsewhere();
    let mut scene = mirror();
    let square = |half: f32| {
        let point = |(x, y): (f32, f32)| MeshPoint {
            at: Vec3::new(x, y, 0.0) * half,
            facing: -Vec3::Z,
            color: Vec3::new(0.9, 0.05, 0.05),
            roughness: 0.8,
            ..MeshPoint::default()
        };
        let points = [(-1.0, -1.0), (-1.0, 1.0), (1.0, 1.0), (1.0, -1.0)].map(point).to_vec();
        Packed::from(&Mesh { points, order: vec![0, 1, 2, 0, 2, 3] })
    };
    let mesh = renderer.add_packed(&square(0.2));
    scene.bodies = vec![Body { id: 3, mesh, at: Vec3::new(0.0, 0.0, 2.0), ..Body::default() }];
    let late = renderer.take_unshaped();
    assert_eq!(late.len(), 1, "it has to say which model needs a shape");
    assert_eq!(red(&renderer.draw_picture(&scene, 16).unwrap()), None, "nobody has shaped it yet");
    let [one] = &late[..] else { panic!() };
    let words = RayShape::of(&one.mesh).to_words();
    renderer.shape(one.id, one.version, RayShape::from_words(&words).unwrap());
    let small = [pixel(-0.2), pixel(0.2), pixel(-0.2), pixel(0.2)];
    close(red(&renderer.draw_picture(&scene, 16).unwrap()), small);
    // A better model takes its place, and only then the shape of the first one arrives.
    let large = square(0.5);
    renderer.replace_shaped(mesh, &large, RayShape::of(&large));
    renderer.shape(one.id, one.version, RayShape::from_words(&words).unwrap());
    close(
        red(&renderer.draw_picture(&scene, 16).unwrap()),
        [pixel(-0.5), pixel(0.5), pixel(-0.5), pixel(0.5)],
    );
}

#[test]
fn a_mirror_shows_a_ball_as_round_and_a_hidden_body() {
    let mut renderer = renderer();
    let mut scene = mirror();
    scene.items.push(Item {
        id: 2,
        at: Vec3::new(-0.6, 0.2, 2.5),
        size: Vec3::new(1.6, 1.6, 1.6),
        color: Vec3::new(0.9, 0.05, 0.05),
        rounding: 0.8,
        glow: 1.0,
        ..Item::default()
    });
    let picture = renderer.draw_picture(&scene, 16).unwrap();
    let [left, right, top, bottom] = red(&picture).expect("nothing red is in the mirror");
    let is_red = |x: u32, y: u32| picture.pixel(x, y)[0] > 60 && picture.pixel(x, y)[1] < 60;
    let count = (left..=right)
        .flat_map(|x| (top..=bottom).map(move |y| (x, y)))
        .filter(|(x, y)| is_red(*x, *y))
        .count();
    let part = count as f32 / ((right - left + 1) * (bottom - top + 1)) as f32;
    println!("{part:.2} of its square is red, and of a circle's it is 0.79");
    assert!((part - 0.785).abs() < 0.05, "it is not round");

    // In front of the eye, but only for mirrors.
    let mut scene = mirror();
    let point = |(x, y)| MeshPoint {
        at: Vec3::new(x, y, 0.0),
        facing: -Vec3::Z,
        color: Vec3::new(0.9, 0.05, 0.05),
        roughness: 0.8,
        glow: 1.0,
        ..MeshPoint::default()
    };
    let points = [(-0.3, -0.3), (-0.3, 0.3), (0.3, 0.3), (0.3, -0.3)].map(point).to_vec();
    let mesh = renderer.add_mesh(&Mesh { points, order: vec![0, 1, 2, 0, 2, 3, 2, 1, 0, 3, 2, 0] });
    scene.bodies = vec![Body { id: 3, mesh, at: Vec3::new(0.0, 0.0, -1.0), hidden: true, ..Body::default() }];
    // Its image is 3 metres away, half as far as those of the other tests.
    let found = red(&renderer.draw_picture(&scene, 16).unwrap());
    close(found, [pixel(-0.6), pixel(0.6), pixel(-0.6), pixel(0.6)]);
}

/// Trees and stones are copies: they stand in a list that is turned itself, and each has its own tint and size.
#[test]
fn a_mirror_shows_copies_where_they_stand_and_in_their_tint() {
    let mut renderer = renderer();
    let mut scene = mirror();
    let point = |(x, y)| MeshPoint {
        at: Vec3::new(x, y, 0.0),
        facing: -Vec3::Z,
        color: Vec3::new(0.95, 0.95, 0.95),
        roughness: 0.8,
        ..MeshPoint::default()
    };
    let points = [(-0.5, -0.5), (-0.5, 0.5), (0.5, 0.5), (0.5, -0.5)].map(point).to_vec();
    let mesh = renderer.add_mesh(&Mesh { points, order: vec![0, 1, 2, 0, 2, 3, 2, 1, 0, 3, 2, 0] });
    let half = Quat::around(Vec3::Y, std::f32::consts::PI);
    let kind = CopyKind { levels: vec![(mesh, 100.0)], reach: 0.8, ..CopyKind::default() };
    let copy = |x: f32, tint: Vec3| Copied::new(0, Vec3::new(x, 0.3, 0.0), Quat::NONE, 0.8, tint);
    scene.copies = vec![Copies {
        id: 7,
        at: Vec3::new(0.0, 0.0, 2.0),
        turn: half,
        reach: 2.0,
        kinds: Arc::new(vec![kind]),
        list: Arc::new(vec![copy(-0.9, Vec3::new(1.0, 0.05, 0.05)), copy(0.9, Vec3::new(0.05, 0.05, 1.0))]),
    }];
    // The list is turned around, so what is at -0.9 in it stands at 0.9.
    let found = red(&renderer.draw_picture(&scene, 16).unwrap());
    close(found, [pixel(0.5), pixel(1.3), pixel(-0.7), pixel(0.1)]);
    // Then the eye goes a metre to the right. What is kept from before has to follow.
    let walk = |picture: u32, scene: &mut Scene| {
        if picture == 8 {
            scene.eye.at.x += 1.0;
            scene.items[0].at.x -= 1.0;
            scene.copies[0].at.x -= 1.0;
        }
    };
    let found = red(&renderer.draw_film(&scene, 24, walk).unwrap());
    close(found, [pixel(-0.5), pixel(0.3), pixel(-0.7), pixel(0.1)]);
}

/// A ray only asks the lamps that are listed for the block of the world that it ends in. If a list lacks one, a wall in a mirror
/// has a hard edge in its light.
#[test]
fn a_mirror_shows_the_light_of_a_lamp_to_its_end() {
    let mut scene = mirror();
    (scene.sky.strength, scene.sky.sun_strength) = (0.0, 0.0);
    // Behind the eye, and as wide as all that the mirror shows.
    scene.items.push(Item {
        id: 2,
        at: Vec3::new(0.0, 0.0, 6.1),
        size: Vec3::new(20.0, 20.0, 0.2),
        color: Vec3::new(0.8, 0.8, 0.8),
        ..Item::default()
    });
    let color = Vec3::new(1.0, 1.0, 1.0);
    let at = Vec3::new(-3.0, 0.0, 3.0);
    scene.lights.push(Light { id: 1, at, reach: 12.0, strength: 30.0, color, ..Light::default() });
    let picture = renderer().draw_picture(&scene, 16).unwrap();
    let row: Vec<f32> =
        (10..110).map(|x| (50..70).map(|y| f32::from(picture.pixel(x, y)[1])).sum::<f32>() / 20.0).collect();
    let step = row.windows(2).map(|two| (two[0] - two[1]).abs()).fold(0.0, f32::max);
    let least = row.iter().copied().fold(255.0, f32::min);
    println!(
        "the wall in the mirror: at least {least}, and at most {step} from one column to the next, of 255"
    );
    assert!(least > 8.0 && step < 8.0, "a lamp ends too early in the mirror: {row:?}");
}
