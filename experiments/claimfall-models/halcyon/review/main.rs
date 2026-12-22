//! Batch review with the same pack reader, animation sampler and renderer as das_shot.
//! Run from the worktree root. See NOTES.md for invocations.
use das_asset::{Arriving, POINT_BYTES, Packed, Part, Take};
use das_math::{Quat, Vec3};
use das_motion::{Pose, Rig};
use das_render::{Body, Eye, Gpu, Item, Light, Look, Pack, Renderer, Scene, wait};
use std::{
    env, fs,
    io::{self, Read},
};

fn raw(path: &str) -> Vec<u8> {
    let mut data = vec![];
    flate2::read::GzDecoder::new(fs::File::open(path).expect(path)).read_to_end(&mut data).unwrap();
    data
}
fn edges(mesh: &Packed, level: usize, rig: &Rig, takes: &[Take]) -> bool {
    let vertices = mesh.points.as_chunks::<POINT_BYTES>().0;
    let point = |v: &[u8; POINT_BYTES]| {
        Vec3::from_array([0, 4, 8].map(|i| f32::from_le_bytes(v[i..i + 4].try_into().unwrap())))
    };
    // Endpoints carried rigidly by the same joint are exactly isometric. Include
    // every other edge, including all the edges within the weighted cloth.
    let mut pairs = Vec::new();
    for tri in mesh.order.as_chunks::<3>().0 {
        for j in 0..3 {
            let a = tri[j] as usize;
            let b = tri[(j + 1) % 3] as usize;
            let (p, q) = (&vertices[a], &vertices[b]);
            if p[36] == 255 && q[36] == 255 && p[32] == q[32] {
                continue;
            }
            pairs.push((a, b, (point(p) - point(q)).length()));
        }
    }
    let mut valid = true;
    for take in takes {
        let mut worst = 1.0;
        let mut detail = String::new();
        let mut count = 0;
        for tick in 0..=2 * (take.moments - 1) {
            let pose = Pose::of_take(rig, take, tick as f32 / 60.);
            let skin = |i: usize| {
                let v = &vertices[i];
                let mut result = Vec3::ZERO;
                for k in 0..4 {
                    if v[36 + k] > 0 {
                        result += pose.point(rig, v[32 + k] as usize, point(v)) * (v[36 + k] as f32 / 255.);
                    }
                }
                result
            };
            for &(a, b, rest) in &pairs {
                let length = (skin(a) - skin(b)).length();
                if length > rest * 2.0 {
                    count += 1;
                }
                if length > worst * rest {
                    worst = length / rest;
                    detail = format!(
                        "frame {} edge {} {} at {:?} {} to {} mm joints {:?} {:?}",
                        tick as f32 / 2.,
                        a,
                        b,
                        point(&vertices[a]),
                        rest * 1000.,
                        length * 1000.,
                        &vertices[a][32..],
                        &vertices[b][32..]
                    );
                }
            }
        }
        println!(
            "L{level} {} {} tris {} mixed sides peak {worst:.6} >2 {count} {detail}",
            take.name,
            mesh.order.len() / 3,
            pairs.len()
        );
        valid &= count == 0;
    }
    valid
}
fn check(path: &str) -> Result<(), String> {
    let mut file = Arriving::default();
    let parts = file.more(&raw(path))?;
    if !file.is_whole() {
        return Err(format!("Incomplete pack {path}. Rebuild it with build.zsh."));
    }
    let mut rig = None;
    let mut takes = vec![];
    let mut levels = vec![];
    for part in parts {
        match part {
            Part::Contents(c) => {
                if c.shapes.len() != 1 {
                    return Err("Use a single-shape Halcyon pack for the edge test".into());
                }
                println!("{path} {} skins {:?}", c.skins.len(), c.shapes);
            }
            Part::Bones { bones, .. } => rig = Some(Rig::of(&bones)),
            Part::Take { take, .. } => takes.push(take),
            Part::Level { mesh, level, .. } => levels.push((mesh, level)),
            _ => {}
        }
    }
    let mut ok = true;
    for (mesh, level) in levels {
        ok &= edges(&mesh, level, rig.as_ref().unwrap(), &takes);
    }
    if ok { Ok(()) } else { Err("Inspect the edges above twice their resting length".into()) }
}
fn main() -> Result<(), String> {
    let a = env::args().collect::<Vec<_>>();
    if a.len() < 3 {
        return Err("Give edges and a pack, or pixel width, height and packs".into());
    }
    if a[1] == "edges" {
        return check(&a[2]);
    }
    render(&a)
}
// One camera per line. The optional second model is a scale reference.
fn render(args: &[String]) -> Result<(), String> {
    if args.len() < 4 {
        return Err("Give width, height and at least one pack".into());
    }
    let mut renderer = Renderer::new(
        wait(Gpu::without_screen())?,
        wgpu::TextureFormat::Rgba8UnormSrgb,
        args[1].parse().unwrap(),
        args[2].parse().unwrap(),
    );
    renderer.wear(Some(Look::named("faded")?));
    let mut packs = Vec::new();
    for file in &args[3..] {
        let p = Pack::default();
        p.ask_all();
        p.more(&raw(file))?;
        while p.take_one(&mut renderer)? {}
        assert!(p.is_whole());
        let shape = p.kind(&p.names()[0]).unwrap();
        println!("{file} thresholds {:?}", shape.levels.iter().map(|(_, d)| *d).collect::<Vec<_>>());
        packs.push(p);
    }
    for line in io::stdin().lines() {
        let line = line.unwrap();
        let mut words = line.split_whitespace();
        let path = words.next().unwrap();
        let take = words.next().unwrap();
        let (take, level) = take.split_once('@').unwrap_or((take, "0"));
        let level = level.parse::<usize>().map_err(|_| "Put a level number after @")?;
        let mut x = words.map(|s| s.parse::<f32>().unwrap());
        let mut num = || x.next().unwrap();
        let mut vector = || Vec3::new(num(), num(), num());
        let eye = vector();
        let to = vector();
        let tint = vector();
        let sun = vector();
        let time = num();
        let floor = num();
        let fov = num();
        let turn = Quat::facing((to - eye).direction_or(-Vec3::Z), Vec3::Y);
        let mut scene = Scene::empty(Eye { at: eye.wide(), turn, field_of_view: fov });
        scene.sky.sun = sun.direction_or(Vec3::Y);
        scene.items.push(Item {
            id: 1,
            at: Vec3::Y * (floor - 1.) - eye,
            size: Vec3::new(500., 2., 500.),
            color: Vec3::new(0.36, 0.35, 0.3),
            roughness: 0.95,
            ..Item::default()
        });
        for (index, p) in packs.iter().enumerate() {
            let name =
                p.names().into_iter().find(|key| key == "roughneck").unwrap_or_else(|| p.names()[0].clone());
            let pos = Vec3::new(num(), num(), num());
            let yaw = num();
            let scale = num();
            if scale == 0. {
                continue;
            }
            let moving = p.moving(&name).unwrap();
            let rig = Rig::of(&moving.bones);
            let pose = if index == 0 && take != "rest" {
                let i = moving.take(take).ok_or_else(|| format!("Missing {take} on {name}"))?;
                Pose::of_take(&rig, &moving.takes[i], time)
            } else {
                Pose::rest(&rig)
            };
            let first = scene.bones.len() as u32;
            scene.bones.extend(pose.bones(&rig).map(|(q, s)| das_render::bone(q, s)));
            scene.bodies.push(Body {
                id: index as u64 + 10,
                mesh: p.kind(&name).unwrap().levels[if index == 0 { level } else { 0 }].0,
                at: pos - eye,
                turn: Quat::around(Vec3::Y, yaw.to_radians()),
                scale: Vec3::new(scale, scale, scale),
                tint,
                bones: first..scene.bones.len() as u32,
                ..Body::default()
            });
        }
        // Place local lights only where the art has luminous fittings.
        while let Some(x0) = x.next() {
            let mut n = || x.next().unwrap();
            let at = Vec3::new(x0, n(), n());
            let color = Vec3::new(n(), n(), n());
            scene.lights.push(Light {
                at: at - eye,
                color,
                strength: n(),
                reach: n(),
                size: 0.6,
                shadows: false,
                ..Light::default()
            });
        }
        fs::write(
            path,
            renderer
                .draw_picture(&scene, if args[1] == "544" || args[1] == "800" { 5 } else { 24 })?
                .to_png(),
        )
        .map_err(|e| format!("{path} {e}"))?;
    }
    Ok(())
}
