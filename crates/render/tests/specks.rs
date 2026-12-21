//! Specks bounce off what they hit, stay in the world, and end.

use das_math::{DVec3, Quat, Vec3};
use das_render::{
    Air, Eye, Gpu, Item, Jet, Look, Picture, Renderer, STANDARD_SPECKS, Scene, SpeckKind, wait,
};

const WIDE: u32 = 240;
const TALL: u32 = 160;

fn renderer() -> Renderer {
    let gpu = wait(Gpu::without_screen())
        .expect("a software renderer is enough. On Ubuntu: apt install mesa-vulkan-drivers");
    Renderer::new(gpu, wgpu::TextureFormat::Rgba8UnormSrgb, WIDE, TALL)
}

/// A dark room with a slab in the middle of the picture, 4 metres ahead, and nothing under it.
fn slab() -> Scene {
    let eye = Eye { turn: Quat::NONE, field_of_view: 0.8, at: DVec3::ZERO };
    let mut scene = Scene { air: Air { haze: 0.0, ..Air::default() }, ..Scene::empty(eye) };
    scene.look = Look { grain: 0.0, even: 0.0, glow: 0.0, darkest: 0.5, brightest: 0.5, ..Look::default() };
    (scene.sky.strength, scene.sky.sun_strength) = (0.02, 0.0);
    scene.items = vec![Item {
        id: 1,
        at: Vec3::new(0.0, -0.3, -4.0),
        size: Vec3::new(8.0, 0.3, 3.0),
        color: Vec3::new(0.2, 0.2, 0.2),
        ..Item::default()
    }];
    scene
}

fn jet(text: &str, at: Vec3, way: Vec3) -> Jet {
    let kind = SpeckKind::read(text).unwrap().remove(0);
    Jet { id: 7, kind, at, way, moves: Vec3::ZERO, pull: Vec3::new(0.0, -9.81, 0.0), power: 1.0 }
}

/// The picture so many seconds after the jet has started, and one without it.
fn after(renderer: &mut Renderer, seconds: f64, jet: &Jet, moves: DVec3) -> [Picture; 2] {
    [true, false].map(|with| {
        let last = 8 + (seconds * 60.0).round() as u32;
        let film = renderer.draw_film(&slab(), last, |i, scene| {
            scene.seconds = 5.0 + f64::from(i) / 60.0;
            scene.eye.at = moves * (f64::from(i.saturating_sub(8)) / 60.0);
            // The slab stays where it is.
            scene.items[0].at = Vec3::new(0.0, -0.3, -4.0) - scene.eye.at.narrow();
            if with && i >= 8 {
                scene.jets = vec![Jet { at: jet.at - scene.eye.at.narrow(), ..jet.clone() }];
            }
        });
        film.unwrap()
    })
}

/// Pixels that the jet made brighter.
fn bright([with, without]: &[Picture; 2]) -> Vec<(u32, u32)> {
    let sum = |p: &Picture, x, y| p.pixel(x, y).iter().take(3).map(|v| u32::from(*v)).sum::<u32>();
    let all = (0..TALL).flat_map(|y| (0..WIDE).map(move |x| (x, y)));
    all.filter(|(x, y)| sum(with, *x, *y) > sum(without, *x, *y) + 60).collect()
}

const GLOWING: &str = "specks a\nburst 300\nlives 3\nspeed 0 to 1\nshape ball\nsize 0.02\nglow 20\n";

#[test]
fn sparks_bounce_off_a_floor_and_do_not_fall_through() {
    let mut renderer = renderer();
    let at = Vec3::new(0.0, 0.6, -4.0);
    let bounces = after(&mut renderer, 1.0, &jet(&format!("{GLOWING}bounces 0.5"), at, Vec3::Y), DVec3::ZERO);
    let falls = after(&mut renderer, 0.75, &jet(GLOWING, at, Vec3::Y), DVec3::ZERO);
    // The front edge of the slab ends 45 cm under the eye and 2.5 m ahead.
    let floor = TALL / 2 + (0.45 / 2.5 / 0.4228 * TALL as f32 / 2.0) as u32;
    let under = |all: &[(u32, u32)]| all.iter().filter(|(_, y)| *y > floor).count();
    let (bounces, falls) = (bright(&bounces), bright(&falls));
    println!(
        "{} of {} are under it, and {} of {} without",
        under(&bounces),
        bounces.len(),
        under(&falls),
        falls.len()
    );
    assert!(bounces.len() > 40 && under(&bounces) == 0, "they fell through the floor");
    assert!(under(&falls) > 20, "those that do not bounce should be under it");
}

#[test]
fn specks_stay_in_the_world_when_the_eye_moves_and_end_when_they_should() {
    let mut renderer = renderer();
    let text = "specks a\nburst 200\nlives 0.8\nspeed 0\nfalls 0\nfrom 0.1\nshape ball\nsize 0.02\nglow 20\n";
    let still = jet(text, Vec3::new(0.0, 0.5, -4.0), Vec3::Y);
    let middle =
        |all: &[(u32, u32)]| all.iter().map(|(x, _)| f64::from(*x)).sum::<f64>() / all.len().max(1) as f64;
    // The eye goes 60 cm to the right in half a second, so they go to the left in the picture.
    let seen = bright(&after(&mut renderer, 0.5, &still, DVec3::new(1.2, 0.0, 0.0)));
    let wanted = 120.0 - 0.6 / 4.0 / 0.4228 * 80.0;
    println!("{} pixels around {:.1}, and it should be {wanted:.1}", seen.len(), middle(&seen));
    assert!(seen.len() > 20 && (middle(&seen) - wanted).abs() < 2.5, "they flew along");
    // Long after they are gone the picture is as if there had been none.
    assert_eq!(bright(&after(&mut renderer, 1.6, &still, DVec3::ZERO)).len(), 0);
}

#[test]
fn every_ready_made_kind_can_be_seen() {
    let mut renderer = renderer();
    for kind in SpeckKind::read(STANDARD_SPECKS).unwrap() {
        let name = kind.name.clone();
        let jet = Jet { kind, ..jet(GLOWING, Vec3::new(0.0, 0.1, -2.5), Vec3::Y) };
        // Most only show the light that falls on them, so here it is day.
        let [with, without] = [true, false].map(|with| {
            let film = renderer.draw_film(&slab(), 24, |i, scene| {
                scene.seconds = 5.0 + f64::from(i) / 60.0;
                (scene.sky.strength, scene.sky.sun_strength) = (1.0, 3.0);
                if with && i >= 6 {
                    scene.jets = vec![jet.clone()];
                }
            });
            film.unwrap()
        });
        let differs = with.pixels.iter().zip(&without.pixels).filter(|(a, b)| a.abs_diff(**b) > 3).count();
        println!("{name}: {differs}");
        assert!(differs > 25, "nobody sees {name}");
    }
}

#[test]
fn a_drop_thins_out_and_gleams() {
    let mut renderer = renderer();
    let mut film = |shape: &str, with: bool| {
        let text = format!(
            "specks a\nburst 60\nlives 2\nspeed 0.4 to 1.6\nspread 70\nsize 0.02 to 0.03\ntrail 0.03\nshape {shape}\ncolor 0.45 0.02 0.02\n"
        );
        let jet = jet(&text, Vec3::new(0.0, -0.15, -1.0), Vec3::Y);
        let film = renderer.draw_film(&slab(), 18, |i, scene| {
            scene.seconds = 5.0 + f64::from(i) / 60.0;
            (scene.sky.strength, scene.sky.sun_strength) = (1.0, 3.0);
            if with && i >= 6 {
                scene.jets = vec![jet.clone()];
            }
        });
        film.unwrap()
    };
    let without = film("ball", false);
    let [ball, drop] = ["ball", "drop"].map(|shape| {
        let with = film(shape, true);
        let all = with.pixels.chunks(4).zip(without.pixels.chunks(4));
        let red = all.clone().filter(|(a, b)| a[1] + 8 < b[1]).count();
        // Light that is not red comes only from the light itself.
        let gleams = all.filter(|(a, b)| a[1] > b[1] + 8).count();
        (red, gleams)
    });
    println!("covered and gleaming: ball {ball:?}, drop {drop:?}");
    assert!(drop.0 > 20 && drop.0 < ball.0 * 9 / 10, "as thick as balls: {ball:?} {drop:?}");
    assert!(drop.1 > ball.1, "nothing gleams: {ball:?} {drop:?}");
}
