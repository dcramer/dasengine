//! Pictures of ground from nothing but its recipe.

use crate::{Wish, save};
use das_entity::{Entity, World};
use das_ground::{Lands, Recipe, Shell};
use das_ground_view::{GroundView, help};
use das_math::{DVec3, Quat, Vec3, cos, sin};
use das_place::{Place, Spot};
use das_render::{Eye, Packed, Picture, Scene};
use std::{sync::Arc, time::Instant};

/// How long water has to run into holes, in seconds.
const WATER_RUNS: u32 = 120;

/// Something to look at, and from where.
struct Sight {
    eye: DVec3,
    way: Vec3,
    up: Vec3,
}

fn sights(shell: &Shell, wish: &Wish) -> Vec<Sight> {
    let grid = shell.field().grid;
    let on = |at: DVec3| shell.first_surface(at);
    if let Some(at) = wish.at {
        let ground = on(at);
        let up = grid.up(ground);
        let eye = ground + (up * wish.far.unwrap_or(1.8)).wide();
        let way = (wish.to - eye).narrow().direction_or(-Vec3::Z);
        return vec![Sight { eye, way, up }];
    }
    let start = if grid.radius > 0.0 { DVec3::new(0.35, 0.8, 0.48) * grid.radius } else { DVec3::ZERO };
    let ground = on(start);
    let up = grid.up(ground);
    let ahead = up.cross(Vec3::new(0.3, 0.1, 1.0)).cross(up).direction_or(Vec3::X);
    let size =
        if grid.radius > 0.0 { grid.radius as f32 } else { (f64::from(grid.cells) * grid.cell) as f32 * 0.4 };
    let from = |high: f32, down: f32| Sight {
        eye: ground + (up * high).wide(),
        way: (ahead - up * down).direction_or(ahead),
        up,
    };
    let mut sights = vec![from(1.8, 0.08), from(25.0, 0.35), from(size * 0.25, 0.7)];
    sights[1] = shore(shell, ground, ahead, size).unwrap_or(from(25.0, 0.35));
    let bends = &shell.field().recipe().bends;
    // Down a river, from its bank. A lake is one bend, and nothing flows there.
    if let (Some(here), Some(next)) = (bends.get(bends.len() / 2), bends.get(bends.len() / 2 + 3)) {
        let up = grid.up(here.at);
        let on = |bend: &das_ground::Bend| bend.at + (up * bend.level).wide();
        let way = (on(next) - on(here)).narrow().direction_or(ahead);
        let side = way.cross(up).direction_or(ahead) * (here.wide * 0.35);
        let eye = on(here) + (up * 2.4 + side).wide();
        sights[0] = Sight { eye, way: (way - up * 0.22).direction_or(way), up };
    }
    sights.push(if grid.radius > 0.0 {
        let eye = start * 3.2;
        Sight { eye, way: -eye.narrow().direction_or(Vec3::Y), up: ahead }
    } else {
        from(size, 1.6)
    });
    sights
}

/// Goes ahead from a point until the sea begins, and looks over it from there.
fn shore(shell: &Shell, start: DVec3, ahead: Vec3, size: f32) -> Option<Sight> {
    let (grid, sea) = (shell.field().grid, f64::from(shell.field().recipe().land.sea));
    let high = |at: DVec3| if grid.radius > 0.0 { at.length() - grid.radius } else { at.y };
    let (mut at, mut way) = (start, ahead);
    for _ in 0..(size * 3.0) as usize {
        let next = shell.first_surface(at + way.wide());
        let up = grid.up(next);
        way = (way - up * way.dot(up)).direction_or(way);
        if high(at) > sea + 0.6 && high(next) <= sea + 0.6 {
            return Some(Sight {
                eye: next + (up * 1.8).wide(),
                way: (way - up * 0.12).direction_or(way),
                up,
            });
        }
        at = next;
    }
    None
}

pub fn draw(path: &str, wish: &Wish) -> Result<String, String> {
    let text = std::fs::read_to_string(path).map_err(|error| format!("{path}: {error}"))?;
    let recipe = Recipe::read(&text).map_err(|problem| format!("{path}, {problem}"))?;
    let mut world = World::new();
    world.register::<Spot>();
    world.register::<Place>();
    das_ground::register(&mut world);
    let land = world.spawn((Spot::default(), Place::default()));
    recipe.put(&mut world, land);
    das_ground::prepare(&mut world);
    for (at, reach) in &wish.dig {
        das_ground::dig(&mut world, land, *at, *reach)?;
    }
    if !wish.dig.is_empty() {
        for _ in 0..WATER_RUNS * 60 {
            world.tick += 1;
            das_ground::prepare(&mut world);
            das_ground::run_water(&mut world);
        }
        das_ground::prepare(&mut world);
    }
    let lands = world.derived::<Lands>();
    let shell: Arc<Shell> = lands.of(land).ok_or("the recipe makes no ground")?.clone();

    let sights = sights(&shell, wish);
    let (width, height) = if sights.len() == 4 { (wish.size.0 / 2, wish.size.1 / 2) } else { wish.size };
    let mut renderer = wish.renderer(width, height)?;
    let mut view = GroundView::new(0);
    view.read_looks(&text).map_err(|problem| format!("{path}, {problem}"))?;
    if let Some(path) = &wish.pack {
        view.use_pack(crate::pack::load(path, &mut renderer)?);
    }
    let mut pictures = Vec::new();
    for sight in &sights {
        let start = Instant::now();
        let turn = Quat::facing(sight.way, sight.up);
        let mut made = 0;
        let mut scene;
        loop {
            scene = Scene::empty(Eye { turn, field_of_view: 0.95, at: sight.eye });
            view.show(&lands, |_: Entity| (sight.eye, Quat::NONE), &mut scene);
            let orders = std::mem::take(&mut scene.orders);
            // Those that are given up now are used again by the next orders.
            scene.meshes.clear();
            if orders.is_empty() && view.is_complete() {
                break;
            }
            let work: Vec<_> = orders
                .iter()
                .map(|(_, order)| order.clone())
                .map(|order| std::thread::spawn(move || help(&order)))
                .collect();
            for ((id, _), work) in orders.iter().zip(work) {
                let mesh: Packed = work.join().map_err(|_| "making a piece went wrong")??;
                made += mesh.order.len() / 3;
                renderer.replace_mesh(*id, &mesh);
                view.made(*id, &mesh);
            }
        }
        let took = start.elapsed().as_secs_f32() * 1000.0;
        let at = sight.eye;
        println!("from at={:.0},{:.0},{:.0}", at.x, at.y, at.z);
        println!(
            "{} pieces with {} new triangles in {took:.0} ms, and {} things that grow",
            view.drawn,
            made,
            view.grown()
        );
        let high = wish.sun.to_radians();
        let side = sight.way.cross(sight.up).direction_or(Vec3::X);
        let flat = (side * 0.8 + sight.up.cross(side) * 0.6).direction_or(side);
        scene.sky.sun = (flat * cos(high) + sight.up * sin(high)).direction_or(sight.up);
        scene.sky.up = sight.up;
        if scene.atmosphere.is_some() {
            scene.sky.strength = 0.006;
        }
        scene.air.haze = 0.0002;
        // An eye out here does not get used to every shadow.
        scene.look.darkest = 0.2;
        scene.wind = side * 4.0;
        pictures.push(renderer.draw_picture(&scene, 40)?);
    }
    let picture = match <[Picture; 4]>::try_from(pictures) {
        Ok(four) => Picture::sheet(&four),
        Err(mut rest) => rest.remove(0),
    };
    save(&picture, &wish.name)
}
