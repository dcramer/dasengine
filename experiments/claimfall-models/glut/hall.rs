//! Eye-height path, the pack's three takes and the five-body scale check.
use das_math::{Quat, Vec3};
use das_motion::{Pose, Rig};
use das_render::{Body, Eye, Gpu, Item, Light, Look, Pack, Renderer, Scene, wait};
use std::{fs, io::Read as _};
const V: fn(f32, f32, f32) -> Vec3 = Vec3::new;

fn load(name: &str, r: &mut Renderer) -> Result<Pack, String> {
    let folder = if name == "roughneck" { "outfit" } else { "glut" };
    let path = format!("target/{folder}/{name}.pack");
    let mut bytes = Vec::new();
    flate2::read::GzDecoder::new(fs::File::open(&path).map_err(|e| format!("{path} {e}"))?)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    let p = Pack::default();
    p.ask_all();
    p.more(&bytes)?;
    while p.take_one(r)? {}
    Ok(p)
}

fn path(t: f32) -> (Vec3, Vec3) {
    let keys = [
        [0., 0., -17., 0., 2.7, -10.],
        [3., 0., -10., 0., 1.66, -2.],
        [5., 1., -5., -1., 1.28, -1.],
        [6., 2.55, -3.2, 4., 1.58, -1.],
        [7., 4.15, -1.15, 5.7, 1.85, 1.],
        [8., 5.55, 1., 6.6, 1.7, 3.3],
        [9., 6.45, 3.39, 5.69, 2.1, 6.6],
        [10., 5.6, 5.44, 1., 2.41, 6.79],
        [11., 3.38, 5.53, 0., 2.6, 6.56],
        [12., 2.16, 4.73, 0., 2.68, 5.72],
    ];
    let i = (1..keys.len()).find(|&i| t <= keys[i][0]).unwrap_or(keys.len() - 1);
    let [a, b, c, d] = [keys[i.saturating_sub(2)], keys[i - 1], keys[i], keys[(i + 1).min(keys.len() - 1)]];
    let u = (t - b[0]) / (c[0] - b[0]);
    let f = |j: usize| {
        b[j] + 0.5
            * u
            * (c[j] - a[j]
                + u * (2. * a[j] - 5. * b[j] + 4. * c[j] - d[j] + u * (3. * (b[j] - c[j]) + d[j] - a[j])))
    };
    (V(f(1), 1.7, f(2)), V(f(3), f(4), f(5)))
}

fn main() -> Result<(), String> {
    let folder = std::env::args().nth(1).unwrap();
    let mode = std::env::var("HALL").unwrap_or_default();
    let mut r = Renderer::new(wait(Gpu::without_screen())?, wgpu::TextureFormat::Rgba8UnormSrgb, 1440, 960);
    r.wear(Some(Look::named("faded")?));
    let nest = load("nest", &mut r)?;
    let motion = nest.moving("nest").ok_or("Rebuild nest with a rig.")?;
    let rig = Rig::of(&motion.bones);
    let mesh = nest.mesh("nest", 0.).ok_or("Missing nest mesh")?;
    let tints = [V(0.09, 0.46, 1.), V(1., 0.12, 0.08), V(0.03, 0.94, 0.82), V(1., 0.87, 0.02)];
    let mut family = vec![];
    if mode == "family" {
        for (name, x, y, z, angle) in [
            ("roughneck", 2.25, 0.055, -13.8, -0.34),
            ("old-hunger", -10., 0., -16.8, 0.83),
            ("nipper", 0.28, 0., -16.7, 0.69),
            ("needler", 5., 0., -16.5, 0.22),
            ("skimmer", 11.5, 4.3, -16., 0.49),
        ] {
            let p = load(name, &mut r)?;
            let mesh = p.mesh(name, 0.).ok_or_else(|| format!("Missing mesh {name}"))?;
            family.push((mesh, V(x, y, z), angle, p));
        }
    }
    let pickup = mode == "pickup";
    let movie = mode == "film" || pickup;
    let mut shot = |label: &str,
                    eye: Vec3,
                    target: Vec3,
                    fov: f32,
                    tint: Vec3,
                    action: &str,
                    time: f32|
     -> Result<(), String> {
        let turn = Quat::facing((target - eye).direction_or(-Vec3::Z), Vec3::Y);
        let mut scene = Scene::empty(Eye { turn, field_of_view: fov, at: eye.wide() });
        scene.sky.sun = V(-0.47, 0.63, if eye.z > 20. { 0.62 } else { -0.62 }).direction_or(Vec3::Y);
        scene.items.push(Item {
            id: 1,
            at: -eye - Vec3::Y * 0.1,
            size: V(270., 0.2, 270.),
            color: V(0.23, 0.21, 0.18),
            roughness: 0.95,
            ..Item::default()
        });
        for (pos, strength) in [(V(0., 3., 4.3), 8.), (V(-1., 2.3, -1.6), 8.)] {
            scene.lights.push(Light {
                at: pos - eye,
                strength,
                reach: 6.,
                color: V(1., 0.37, 0.12),
                size: 1.1,
                shadows: false,
                air: 0.,
                ..Light::default()
            });
        }
        let take = motion.takes.iter().find(|a| a.name == action).ok_or("Missing take")?;
        let pose = Pose::of_take(&rig, take, time);
        scene.bones.extend(pose.bones(&rig).map(|(r, d)| das_render::bone(r, d)));
        scene.bodies.push(Body {
            id: 2,
            mesh,
            at: -eye,
            bones: 0..scene.bones.len() as u32,
            tint,
            ..Body::default()
        });
        for (i, (mesh, at, angle, _)) in family.iter().enumerate() {
            scene.bodies.push(Body {
                id: 10 + i as u64,
                mesh: *mesh,
                at: *at - eye,
                turn: Quat::around(Vec3::Y, *angle),
                tint: if i == 0 { tints[3] } else { tint },
                ..Body::default()
            });
        }
        if movie {
            r.resize(864, 540)
        } else if mode == "family" {
            r.resize(2184, 1248)
        }
        let pic = r.draw_picture(&scene, if movie { 4 } else { 40 })?;
        fs::write(format!("{folder}/{label}.png"), pic.to_png()).map_err(|e| e.to_string())
    };
    let teal = tints[2];
    if movie {
        for take in &motion.takes {
            for (view, eye, to) in [
                ("rear", V(13., 14., 32.), V(0., 4., 0.)),
                ("above", V(0., 41., -3.), V(0., 3., 0.)),
                ("front", V(-6., 7.5, -28.), V(0., 4.8, -6.)),
                ("crown", V(1.1, 16.2, -4.4), V(0., 10.54, 0.)),
                ("pulse", V(4.46, 2.82, 4.34), V(0., 2.81, 6.68)),
                ("jaw", V(0., 2.4, -18.8), V(0., 2.76, -11.)),
            ] {
                if (view == "pulse" && take.name != "breathe")
                    || (view == "crown" && take.name != "chew")
                    || (view == "jaw" && take.name == "breathe")
                    || (pickup && (view == "above" || view == "front"))
                {
                    continue;
                }
                for i in 0..(take.seconds() * 15.).round() as i32 {
                    shot(
                        &format!("{}-{view}-{i:03}", take.name),
                        eye,
                        to,
                        0.97,
                        teal,
                        &take.name,
                        i as f32 / 15.,
                    )?;
                }
            }
        }
        if pickup {
            return Ok(());
        }
        for i in 0..=288 {
            let t = i as f32 / 24.;
            let (eye, to) = path(t);
            shot(&format!("walk-{i:03}"), eye, to, 1.12, teal, "breathe", t % 6.)?;
        }
        return Ok(());
    }
    if mode == "family" {
        shot("family", V(-4., 9., -46.), V(0., 4.5, -6.), 0.71, teal, "breathe", 0.)?;
        return shot("scale", V(8., 3., -29.), V(-1., 2.9, -13.), 0.75, teal, "breathe", 0.);
    }
    for (key, eye, to, fov) in [
        ("match", V(-60., 34., 16.), V(0., 4., 0.), 0.397),
        ("front", V(-8., 9., -23.686), V(0., 4.5, 0.), 1.18),
        ("side", V(25., 8., -16.), V(0., 4.5, 0.), 0.93),
        ("door", V(0., 1.7, -17.), V(0., 2.6, -10.), 1.24),
        ("eggs", V(0., 1.7, -5.6), V(-1.15, 1.47, -1.), 1.04),
        ("entry", V(5.6, 1.7, 5.44), V(0., 2.66, 6.79), 1.12),
        ("works", V(2.41, 2.3, 4.02), V(0., 2.87, 6.41), 1.48),
        ("remains", V(3.01, 0.627, -14.16), V(3.28, 0.227, -13.46), 1.02),
        ("wall", V(4.27, 2.19, -12.619), V(4.27, 2.19, -12.04), 1.1),
        ("outside", V(4.11, 2.11, -12.512), V(4.11, 2.11, -12.011), 0.99),
        ("inside", V(-1.46, 1.619, -1.791), V(-1.46, 1.519, -1.345), 1.03),
        ("low", V(-1.36, 0.615, -6.14), V(-1.36, 0.15, -6.14 + 0.01), 1.),
        ("heart", V(0.22, 2.74, 4.816), V(0.22, 2.74, 5.271), 1.),
        ("roof", V(-7., 17., -6.), V(0., 9., 0.), 1.14),
        ("back", V(15., 7., 26.), V(0., 4.8, 0.), 0.94),
    ] {
        shot(key, eye, to, fov, teal, "breathe", 0.)?
    }
    shot("closed", V(2., 3.2, -20.), V(0., 2.83, -10.), 1.17, teal, "gate", 4.)?;
    for (i, tint) in tints.into_iter().enumerate() {
        shot(&format!("leader-{i}"), V(0., 53., -36.), V(0., 5., 0.), 0.73, tint, "breathe", 0.)?;
    }
    Ok(())
}
