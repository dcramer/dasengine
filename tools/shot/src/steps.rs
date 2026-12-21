//! Eight moments of one whole stride of a model with two legs, to judge how it walks, or of a body that falls over.

use crate::{Wish, materials, save};
use das_figures::{Act, Aims, Beasts, Build, Does, Fallen, Figures, Frame, Now};
use das_math::{DVec3, Quat, Vec3, cos, sin};
use das_model::Model;
use das_motion::{Pose, Rig};
use das_movement::Walker;
use das_place::Spot;
use das_render::{Body, Eye, Item, MeshId, Picture, Renderer, Scene};

const TICK: f32 = 1.0 / 120.0;
/// Seconds after a death.
const MOMENTS: [f32; 8] = [0.0, 0.15, 0.3, 0.45, 0.65, 0.9, 1.4, 3.0];

type Bones = Vec<(Quat, Vec3)>;

fn floor(from: DVec3, to: DVec3) -> Option<(DVec3, Vec3)> {
    (from.y >= 0.0 && to.y <= 0.0).then_some((DVec3::new(from.x, 0.0, from.z), Vec3::Y))
}

/// What is drawn, and which bones of the model it hangs on, in its own order.
struct Worn(MeshId, Vec<usize>);

fn open(path: &str, wish: &Wish) -> Result<(Model, Renderer, Worn), String> {
    let text = std::fs::read_to_string(path).map_err(|error| format!("{path}: {error}"))?;
    let materials = materials::named(wish.materials.as_deref().unwrap_or_default())?.0;
    let model = Model::read_with(&text, &materials).map_err(|problem| format!("{path}, {problem}"))?;
    let mut renderer = wish.renderer(wish.size.0 / 2, wish.size.1 / 2)?;
    renderer.set_materials(&materials);
    let Some(file) = &wish.pack else {
        let mesh = renderer.add_mesh(&model.mesh(1.0));
        let bones = (0..Rig::new(&model).rest.len()).collect();
        return Ok((model, renderer, Worn(mesh, bones)));
    };
    let pack = crate::pack::load(file, &mut renderer)?;
    let names = pack.names();
    let name = wish.shape.clone().or(names.first().cloned()).ok_or("there is no shape in it")?;
    let known = || format!("{file} has no {name} with bones. Say shape= one of {}", names.join(", "));
    let (kind, moving) = pack.kind(&name).zip(pack.moving(&name)).ok_or_else(known)?;
    let of = |bone: &das_asset::Bone| {
        let missing = || format!("{path} has no bone {}, and {name} in {file} hangs on it", bone.name);
        model.bone(&bone.name).ok_or_else(missing)
    };
    let bones = moving.bones.iter().map(of).collect::<Result<Vec<_>, _>>()?;
    let level = usize::from(wish.level).min(kind.levels.len().saturating_sub(1));
    Ok((model, renderer, Worn(kind.levels[level].0, bones)))
}

/// How a body falls that ran with this many metres a second: eight moments, from the side and from the front.
pub fn draw_fall(path: &str, speed: f32, wish: &Wish) -> Result<String, String> {
    let (model, mut renderer, mesh) = open(path, wish)?;
    let rig = Rig::new(&model);
    let who = "e5".parse().map_err(|_| "no such entity")?;
    let (velocity, pull) = (Vec3::new(0.0, 0.0, -speed), Vec3::Y * -9.8);
    let mut spot = Spot::default();
    let step = |spot: &mut Spot| spot.at += (velocity * TICK).wide();
    let mut all: Vec<Bones> = Vec::new();
    if let Ok(frame) = Frame::new(&model) {
        let mut beasts = Beasts::default();
        for _ in 0..200 {
            step(&mut spot);
            beasts.show(&frame, who, (&spot, Does { velocity, ..Does::default() }), TICK, floor);
        }
        all.extend((0..=400).map(|_| beasts.fall(&frame, who, (&spot, pull), TICK, floor)));
    } else {
        let mut pose = Pose::rest(&rig);
        if let Ok(build) = Build::new(&model) {
            let walker = Walker { velocity, surface: Vec3::Y, ..Walker::default() };
            let mut figures = Figures::default();
            for _ in 0..200 {
                step(&mut spot);
                figures.show(&build, who, &Now { spot, walker, act: Act::Free }, TICK, floor);
            }
            pose = figures.pose(who).cloned().unwrap_or(pose);
        }
        let mut fallen = Fallen::new(&rig, &pose, spot, velocity, Vec3::new(2.5, 0.9, 1.0));
        if let Some(chest) = model.bone("chest").or_else(|| model.bone("body")) {
            fallen = fallen.thick(chest, 0.15);
        }
        for _ in 0..=400 {
            all.push(fallen.bones(&rig));
            fallen.advance(pull, TICK, floor);
        }
    }
    let poses: Vec<Bones> = MOMENTS.iter().map(|at| all[(at / TICK) as usize].clone()).collect();
    let high = rig.rest.iter().map(|at| at.y).fold(0.5, f32::max);
    sheet(&mut renderer, &mesh, &poses, (high / 1.62, true), wish)
}

/// Above from the side, below from the front. `walk` is metres a second and the angle of the way: 0 ahead, 90 to the
/// right, 180 back.
pub fn draw(path: &str, [speed, angle]: [f32; 2], wish: &Wish) -> Result<String, String> {
    let (model, mut renderer, mesh) = open(path, wish)?;
    let build = Build::new(&model)?;
    let angle = angle.to_radians();
    let velocity = Vec3::new(sin(angle), 0.0, -cos(angle)) * speed;
    let who = "e5".parse().map_err(|_| "no such entity")?;
    let mut now = Now {
        spot: Spot::default(),
        walker: Walker { velocity, surface: Vec3::Y, ..Walker::default() },
        act: match wish.arms.as_deref() {
            None => Act::Free,
            Some(how) => Act::Aims(Aims {
                hold: Vec3::new(-0.03, -0.09, -0.25),
                left: Vec3::new(0.0, 0.02, -0.33),
                turn: Quat::NONE,
                low: how == "low",
            }),
        },
    };
    let mut figures = Figures::default();
    let mut poses = Vec::new();
    let mut landings = 0;
    let mut stride = Vec::new();
    for _ in 0..(120 * 10) {
        now.spot.at += (velocity * TICK).wide();
        let bones = figures.show(&build, who, &now, TICK, floor);
        landings += figures.steps(who).len();
        figures.forget(TICK);
        // After it has settled, from one step to the one after the next.
        match landings {
            6..=7 => stride.push(bones),
            8 => break,
            _ => poses = vec![bones],
        }
    }
    if stride.len() >= 8 {
        println!(
            "a stride of {:.2} s and {:.2} m",
            stride.len() as f32 * TICK,
            stride.len() as f32 * TICK * speed
        );
        poses = (0..8).map(|i| stride[i * stride.len() / 8].clone()).collect();
    }
    sheet(&mut renderer, &mesh, &poses, (1.0, false), wish)
}

/// `size` is how large a body is next to a person, and `follow` keeps those that slide away in the middle.
fn sheet(
    renderer: &mut Renderer,
    Worn(mesh, bones): &Worn,
    poses: &[Bones],
    (size, follow): (f32, bool),
    wish: &Wish,
) -> Result<String, String> {
    let mut pictures = Vec::new();
    for (side, start) in [(90.0_f32, 0), (90.0, 4), (180.0, 0), (180.0, 4)] {
        let turn = Quat::around(Vec3::Y, -side.to_radians());
        let wide = if follow { 1.9 } else { 1.0 };
        let (step, eye) = (1.75 * size * wide, Vec3::new(0.0, 0.95 * size, 8.0 * size * wide));
        let mut scene = Scene::empty(Eye { turn: Quat::NONE, field_of_view: 0.29, at: eye.wide() });
        scene.items.push(Item {
            id: 1,
            at: Vec3::new(0.0, -0.05, 0.0) - eye,
            size: Vec3::new(60.0, 0.1, 60.0),
            color: Vec3::new(0.42, 0.42, 0.44),
            roughness: 0.95,
            ..Item::default()
        });
        for column in 0..4 {
            let Some(pose) = poses.get(start + column) else { continue };
            // The first bone is the hips or the body.
            let slid = if follow { pose[0].1.along_plane(Vec3::Y) } else { Vec3::ZERO };
            let first = scene.bones.len() as u32;
            scene.bones.extend(bones.iter().map(|bone| das_render::bone(pose[*bone].0, pose[*bone].1)));
            scene.bodies.push(Body {
                id: 10 + column as u64,
                mesh: *mesh,
                at: Vec3::new((column as f32 - 1.5) * step * 0.62, 0.0, 0.0) - turn.turn(slid) - eye,
                turn,
                bones: first..scene.bones.len() as u32,
                ..Body::default()
            });
        }
        let high = wish.sun.to_radians();
        scene.sky.sun = Vec3::new(0.5 * cos(high), sin(high), 0.8 * cos(high)).direction_or(Vec3::Y);
        pictures.push(renderer.draw_picture(&scene, 40)?);
    }
    let four = <[Picture; 4]>::try_from(pictures).map_err(|_| "there should be four pictures")?;
    save(&Picture::sheet(&four), &wish.name)
}
