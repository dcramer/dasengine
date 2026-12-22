//! Draws the world saved in `target/reports/world.save`. `cargo das shot` saves it there first.
//!
//! ```text
//! cargo das shot e12                       from four sides of e12
//! cargo das shot e12 far=20                from further away
//! cargo das shot from=e12                  what e12 sees
//! cargo das shot at=0,3,8 in=e1 to=0,1,0   from one point towards another, in place e1
//! cargo das shot model=path/to/a.model      a model from four sides. No game needs to run
//! cargo das shot model=a.model materials=a.materials   the same, with a game's own materials
//! cargo das shot ground=path/to/a.ground    ground from where one stands, from a hill, from high up and from space
//! cargo das shot ground=a.ground at=0,900,0 only from 2 metres over this point, towards to=0,900,-50
//! cargo das shot plants=a.ground which=1    what grows there: close, others of its kind, its levels, near to far
//! cargo das shot pack=a.pack shape=boulder  an imported model: from two sides, very close, and its levels
//! cargo das shot pack=a.pack shape=lady at=0.3,1.7,-0.6 to=0,1.7,0 level=0   one picture of it from there
//! cargo das shot pack=a.pack shape=lady bend="arm.r:0,0,55;arm.l:0,0,-55"   the same with bones turned around X, Y, Z
//! cargo das shot pack=a.pack shape=lady tint=0.2,0.5,1   team tint in sRGB, channels from 0 to 1
//! cargo das shot pack=a.pack shape=fox take=Run time=0.5 at=2,1,2 to=0,1,0 floor=0  one moment
//! cargo das shot pack=a.pack shape=fox take=Run  eight moments of one of its movements
//! cargo das shot model=a.model walk=4.5     how one with two legs walks: a whole stride. walk=3,90 goes to the right
//! cargo das shot model=a.model walk=3 pack=a.pack shape=name arms=low    the same in its Blender model, with a gun held low, or arms=aim
//! cargo das shot model=a.model fall=3       how it falls over when it dies at this speed: people, or anything with four legs
//! cargo das shot materials=all                every material in layers, or materials=hull,mossy
//! cargo das shot marks=all                    every kind of mark on a wall
//! cargo das shot specks=sparks time=0.4       sparks, dust, embers and more. `all` draws every ready-made kind
//! cargo das shot ground=a.ground at=0,900,0 dig=0,900,0,3   with a hole of 3 metres, and what water runs into it
//! cargo das shot ground=a.ground pack=a.pack  a ground with the scans that its recipe names
//! ```
//! Also `name=...` for the file, `size=1280x720`, and `look=film` for one of the engine's looks.

mod ground;
mod marks;
mod materials;
mod pack;
mod plants;
mod specks;
mod steps;

use das_client::{Camera, still};
use das_entity::{Component, Entity, World};
use das_game::{Lamp, Shape, Surroundings};
use das_math::{DVec3, Quat, Vec3};
use das_model::Model;
use das_place::{Place, Spot, up_at};
use das_render::{Body, Eye, Gpu, Item, Light, Look, Packed, Picture, Renderer, Scene, wait};

fn main() {
    match draw() {
        Ok(path) => println!("{path}"),
        Err(problem) => {
            eprintln!("FAILED {problem}");
            std::process::exit(1);
        }
    }
}

struct Wish {
    around: Option<Entity>,
    from: Option<Entity>,
    at: Option<DVec3>,
    to: DVec3,
    place: Entity,
    far: Option<f32>,
    name: String,
    size: (u32, u32),
    model: Option<String>,
    /// Metres a second, and which way in degrees.
    /// Something long is in its hands: "aim" or "low".
    arms: Option<String>,
    walk: Option<[f32; 2]>,
    fall: Option<f32>,
    ground: Option<String>,
    /// Holes in it, and how far each reaches.
    dig: Vec<(DVec3, f32)>,
    plants: Option<String>,
    pack: Option<String>,
    materials: Option<String>,
    marks: bool,
    specks: Option<String>,
    /// Height of the floor under an imported model.
    floor: Option<f32>,
    /// Seconds into a movement or a burst of specks.
    time: Option<f32>,
    /// The name of one in a pack.
    shape: Option<String>,
    /// The name of a movement of that one.
    take: Option<String>,
    /// The number of a plant.
    which: u16,
    /// Of an imported model. 0 is the finest.
    level: u16,
    /// Which bones turn how far.
    bend: Option<String>,
    /// The tint a game gives a body or a copy in an imported pack.
    tint: Vec3,
    /// The time of day: how far the sun is over the horizon, in degrees.
    sun: f32,
    /// One of the engine's looks.
    look: Option<Look>,
}

impl Wish {
    fn renderer(&self, width: u32, height: u32) -> Result<Renderer, String> {
        let format = wgpu::TextureFormat::Rgba8UnormSrgb;
        let mut renderer = Renderer::new(wait(Gpu::without_screen())?, format, width, height);
        renderer.wear(self.look);
        Ok(renderer)
    }
}

fn point(text: &str) -> Result<DVec3, String> {
    let parts: Option<Vec<f64>> = text.split(',').map(|part| part.trim().parse().ok()).collect();
    match parts.as_deref() {
        Some([x, y, z]) => Ok(DVec3::new(*x, *y, *z)),
        _ => Err(format!("\"{text}\" is not a point like 0,1.5,8")),
    }
}

fn pack_tint(text: &str) -> Result<Vec3, String> {
    point(text)
        .ok()
        .filter(|v| [v.x, v.y, v.z].into_iter().all(|x| (0.0..=1.0).contains(&x)))
        .map(|v| v.narrow())
        .ok_or_else(|| format!("tint={text} needs three values from 0 to 1, like tint=0.2,0.5,1"))
}

fn read_wish() -> Result<Wish, String> {
    let mut wish = Wish {
        around: None,
        from: None,
        at: None,
        to: DVec3::ZERO,
        place: Entity::NONE,
        far: None,
        name: "shot".to_owned(),
        size: (1280, 720),
        model: None,
        arms: None,
        walk: None,
        fall: None,
        ground: None,
        dig: Vec::new(),
        plants: None,
        pack: None,
        materials: None,
        marks: false,
        specks: None,
        time: None,
        floor: None,
        shape: None,
        take: None,
        which: 1,
        level: 0,
        bend: None,
        tint: Vec3::new(1.0, 1.0, 1.0),
        sun: 35.0,
        look: None,
    };
    for word in std::env::args().skip(1) {
        match word.split_once('=') {
            None => wish.around = Some(word.parse()?),
            Some(("from", value)) => wish.from = Some(value.parse()?),
            Some(("at", value)) => wish.at = Some(point(value)?),
            Some(("to", value)) => wish.to = point(value)?,
            Some(("in", value)) => wish.place = value.parse()?,
            Some(("far", value)) => {
                wish.far = Some(value.parse().map_err(|_| format!("\"{value}\" is not a distance"))?)
            }
            Some(("fall", value)) => {
                wish.fall = Some(
                    value.parse().map_err(|_| format!("fall={value} is not a speed in metres a second"))?,
                );
            }
            Some(("walk", value)) => {
                let (speed, way) = value.split_once(',').unwrap_or((value, "0"));
                let both = speed.parse().ok().zip(way.parse().ok());
                let (speed, way) =
                    both.ok_or_else(|| format!("\"{value}\" is not a pace like 4.5 or 3,90"))?;
                wish.walk = Some([speed, way]);
            }
            Some(("arms", value)) if ["aim", "low"].contains(&value) => wish.arms = Some(value.to_owned()),
            Some(("model", value)) => wish.model = Some(value.to_owned()),
            Some(("ground", value)) => wish.ground = Some(value.to_owned()),
            Some(("dig", value)) => {
                let hole = value.rsplit_once(',').and_then(|(at, reach)| {
                    let reach = reach.trim().parse().ok().filter(|reach| *reach > 0.0)?;
                    Some((point(at).ok()?, reach))
                });
                wish.dig.push(hole.ok_or_else(|| {
                    format!("\"{value}\" is not a hole like 0,900,0,3: its middle, and how far it reaches")
                })?);
            }
            Some(("plants", value)) => wish.plants = Some(value.to_owned()),
            Some(("marks", _)) => wish.marks = true,
            Some(("specks", value)) => wish.specks = Some(value.to_owned()),
            Some(("floor", value)) => {
                wish.floor = Some(
                    value
                        .parse::<f32>()
                        .ok()
                        .filter(|x| x.is_finite())
                        .ok_or_else(|| format!("floor={value} needs a height in metres, like floor=0"))?,
                );
            }
            Some(("time", value)) => {
                let time = value.parse().ok().filter(|time| (0.0..=60.0).contains(time));
                wish.time =
                    Some(time.ok_or_else(|| format!("\"{value}\" is not a time from 0 to 60 seconds"))?);
            }
            Some(("materials", value)) => wish.materials = Some(value.to_owned()),
            Some(("pack", value)) => wish.pack = Some(value.to_owned()),
            Some(("shape", value)) => wish.shape = Some(value.to_owned()),
            Some(("take", value)) => wish.take = Some(value.to_owned()),
            Some(("tint", value)) => wish.tint = pack_tint(value)?,
            Some(("bend", value)) => wish.bend = Some(value.to_owned()),
            Some(("level", value)) => {
                wish.level =
                    value.parse().map_err(|_| format!("\"{value}\" is not a level. 0 is the finest"))?
            }
            Some(("which", value)) => {
                wish.which = value.parse().map_err(|_| format!("\"{value}\" is not the number of a plant"))?
            }
            Some(("sun", value)) => {
                wish.sun = value.parse().map_err(|_| format!("\"{value}\" is not an angle in degrees"))?
            }
            Some(("look", value)) => wish.look = Some(Look::named(value)?),
            Some(("name", value)) => wish.name = value.replace(['/', '\\'], "-"),
            Some(("size", value)) => {
                let size = value.split_once('x').and_then(|(w, h)| Some((w.parse().ok()?, h.parse().ok()?)));
                let fits = |(w, h): &(u32, u32)| (16..=4096).contains(w) && (16..=4096).contains(h);
                wish.size =
                    size.filter(fits).ok_or_else(|| format!("\"{value}\" is not a size like 1280x720"))?;
            }
            Some((other, _)) => {
                return Err(format!(
                    "there is no {other}=. There is from, at, to, in, far, model, walk, fall, ground, dig, plants, which, level, pack, materials, marks, specks, time, shape, take, bend, tint, floor, sun, look, name and size"
                ));
            }
        }
    }
    Ok(wish)
}

/// From `at`, looking towards `to`, level with the ground of the place.
fn camera(world: &World, place: Entity, at: DVec3, to: DVec3) -> Camera {
    let up = up_at(world, place, at).unwrap_or(Vec3::Y);
    let turn = Quat::facing((to - at).narrow().direction_or(-Vec3::Z), up);
    Camera { spot: Spot { at, turn, place }, field_of_view: 0.9 }
}

fn register<T: Component>(world: &mut World) {
    world.register::<T>();
}

fn draw() -> Result<String, String> {
    let wish = read_wish()?;
    if let Some(path) = &wish.model {
        if let Some(speed) = wish.fall {
            return steps::draw_fall(path, speed, &wish);
        }
        return match wish.walk {
            Some(walk) => steps::draw(path, walk, &wish),
            None => draw_model(path, &wish),
        };
    }
    if let Some(path) = &wish.ground {
        return ground::draw(path, &wish);
    }
    if let Some(path) = &wish.plants {
        return plants::draw(path, &wish);
    }
    if wish.marks {
        return marks::draw(&wish);
    }
    if let Some(name) = &wish.specks {
        return specks::draw(&wish, name);
    }
    if let Some(which) = &wish.materials {
        return materials::draw(which, &wish);
    }
    if let Some(path) = &wish.pack {
        return pack::draw(path, &wish);
    }
    let path = "target/reports/world.save";
    let bytes = std::fs::read(path).map_err(|error| format!("{path}: {error}"))?;
    let mut world = World::new();
    for add in
        [register::<Spot>, register::<Place>, register::<Shape>, register::<Lamp>, register::<Surroundings>]
    {
        add(&mut world);
    }
    world.load(&bytes)?;

    let spot_of =
        |who: Entity| world.get::<Spot>(who).copied().ok_or_else(|| format!("{who} is not anywhere"));
    let mut cameras = Vec::new();
    if let Some(who) = wish.from {
        let spot = spot_of(who)?;
        let shape = world.get_or_default::<Shape>(who);
        // From just in front of its upper part, so that we do not see its inside.
        let eye = shape.middle + Vec3::new(0.0, shape.size.y * 0.42, -shape.size.z * 0.55);
        let at = spot.at + spot.turn.turn(eye).wide();
        cameras.push(Camera { spot: Spot { at, ..spot }, field_of_view: 1.2 });
    } else if let Some(at) = wish.at {
        cameras.push(camera(&world, wish.place, at, wish.to));
    } else {
        let who = wish.around.ok_or("say what to draw, such as: cargo das shot e12")?;
        let (spot, shape) = (spot_of(who)?, world.get_or_default::<Shape>(who));
        let middle = spot.at + spot.turn.turn(shape.middle).wide();
        let far = wish.far.unwrap_or_else(|| (shape.size.length() * 1.6).clamp(2.0, 60.0));
        for (side, height) in [(0.6_f32, 0.35), (2.2, 0.35), (3.8, 0.35), (5.3, 1.6)] {
            let way = Quat::around(Vec3::Y, side).turn(Vec3::new(0.0, height, 1.0)).direction_or(Vec3::Z);
            cameras.push(camera(&world, spot.place, middle + (way * far).wide(), middle));
        }
    }

    let (width, height) = if cameras.len() == 4 { (wish.size.0 / 2, wish.size.1 / 2) } else { wish.size };
    let mut renderer = wish.renderer(width, height)?;
    let pictures = cameras.iter().map(|camera| renderer.draw_picture(&still(&world, camera), 40));
    let mut pictures = pictures.collect::<Result<Vec<Picture>, _>>()?;
    let picture = match <[Picture; 4]>::try_from(std::mem::take(&mut pictures)) {
        Ok(four) => Picture::sheet(&four),
        Err(mut rest) => rest.remove(0),
    };
    save(&picture, &wish.name)
}

fn save(picture: &Picture, name: &str) -> Result<String, String> {
    let path = format!("target/reports/{name}.png");
    std::fs::create_dir_all("target/reports").map_err(|error| error.to_string())?;
    std::fs::write(&path, picture.to_png()).map_err(|error| format!("{path}: {error}"))?;
    Ok(path)
}

/// On a grey floor with a line every half metre, between three lamps.
fn draw_model(path: &str, wish: &Wish) -> Result<String, String> {
    let text = std::fs::read_to_string(path).map_err(|error| format!("{path}: {error}"))?;
    let materials = materials::named(wish.materials.as_deref().unwrap_or_default())?.0;
    let model = Model::read_with(&text, &materials).map_err(|problem| format!("{path}, {problem}"))?;
    let start = std::time::Instant::now();
    let mesh = model.mesh(1.0);
    let packed = Packed::from(&mesh).with_levels();
    println!(
        "{} triangles in {:.0} ms, {} bones, {} spots",
        mesh.order.len() / 3,
        start.elapsed().as_secs_f32() * 1000.0,
        model.bones.len(),
        model.spots.len()
    );
    for level in &packed.levels {
        println!("  {:6} triangles, off by {:.1} mm", level.count / 3, level.off * 1000.0);
    }
    let far = Vec3::new(f32::MAX, f32::MAX, f32::MAX);
    let bounds = mesh.points.iter().fold((far, -far), |(low, high), p| (low.min(p.at), high.max(p.at)));
    let (middle, size) = ((bounds.0 + bounds.1) * 0.5, bounds.1 - bounds.0);
    println!("from {:.2?} to {:.2?}", bounds.0.to_array(), bounds.1.to_array());
    let (width, height) = (wish.size.0 / 2, wish.size.1 / 2);
    let mut renderer = wish.renderer(width, height)?;
    renderer.set_materials(&materials);
    let mesh = renderer.add_mesh(&mesh);
    let far = wish.far.unwrap_or(size.length() * 0.92).max(0.1);
    let mut pictures = Vec::new();
    for (side, up) in [(0.5_f32, 0.15_f32), (2.6, 0.15), (3.9, 0.35), (std::f32::consts::FRAC_PI_2, 0.02)] {
        // A model faces -Z, so side 0 would see its back.
        let way = Quat::around(Vec3::Y, side + std::f32::consts::PI).turn(Vec3::new(0.0, up, 1.0));
        let eye = middle + way.direction_or(Vec3::Z) * far;
        let turn = Quat::facing(middle - eye, Vec3::Y);
        let mut scene = Scene::empty(Eye { turn, field_of_view: 0.9, at: eye.wide() });
        let floor = Vec3::new(middle.x, bounds.0.y - 0.02, middle.z) - eye;
        scene.items.push(Item {
            id: 1,
            at: floor,
            size: Vec3::new(20.0 * far, 0.04, 20.0 * far),
            rounding: 0.0,
            color: Vec3::new(0.5, 0.5, 0.52),
            lines: if far > 1.0 { 0.5 } else { 0.1 },
            ..Item::default()
        });
        scene.bodies.push(Body { id: 2, mesh, at: -eye, ..Body::default() });
        let lamps = [(0.9, 1.0, 1.0), (-1.2, 0.5, 0.45), (3.3, 0.9, 0.8)];
        for (i, (around, high, strength)) in lamps.into_iter().enumerate() {
            let way = Quat::around(Vec3::Y, side + std::f32::consts::PI + around).turn(Vec3::Z);
            let lamp = middle + (way + Vec3::Y * high) * (far * 1.1);
            let light = far * far * 5.0;
            scene.lights.push(Light {
                id: 10 + i as u64,
                at: lamp - eye,
                color: [Vec3::new(1.0, 0.95, 0.88), Vec3::new(0.7, 0.82, 1.0), Vec3::new(1.0, 1.0, 1.0)][i],
                strength: light * strength,
                reach: far * 6.0,
                ..Light::default()
            });
        }
        (scene.sky.sun_strength, scene.sky.strength) = (0.0, 0.25);
        pictures.push(renderer.draw_picture(&scene, 24)?);
    }
    let four = <[Picture; 4]>::try_from(pictures).map_err(|_| "there should be four pictures")?;
    save(&Picture::sheet(&four), &wish.name)
}

#[test]
fn a_pack_tint_has_three_channels_in_range() {
    assert_eq!(pack_tint("0, 0.6,1").unwrap(), Vec3::new(0.0, 0.6, 1.0));
    for text in ["1,1", "1,0,0,1", "1,1,-0.1", "1.1,0,0", "0,NaN,0"] {
        assert!(pack_tint(text).is_err());
    }
}
