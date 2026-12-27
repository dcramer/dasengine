//! Measure the imported, quantized Rocketbox skin and the scene each player sees.
use das_asset::{Arriving, PER_SECOND, POINT_BYTES, Part, SKIN};
use das_client::{Models, Page, View, scene};
use das_math::Vec3;
use das_motion::{Pose, Rig};
use das_movement::{Legs, Walker};
use das_render::{NoCard, bone, named};
use das_try::Play;
use std::io::Read;
use telescope_client::TelescopeView;
use telescope_server::TelescopeRules;
use telescope_shared::{CROUCH_EYES, STAND_EYES};

const FILE: &[u8] = include_bytes!("../assets/body.pack");

fn unpack(file: &[u8]) -> Vec<u8> {
    let mut bytes = Vec::new();
    flate2::read::GzDecoder::new(file).read_to_end(&mut bytes).unwrap();
    bytes
}

fn point(vertex: &[u8; POINT_BYTES]) -> Vec3 {
    Vec3::from_array(std::array::from_fn(|i| {
        f32::from_le_bytes(vertex[4 * i..4 * i + 4].try_into().unwrap())
    }))
}

#[test]
fn mirror_fallback_keeps_the_face_cuffs_and_every_digit() {
    let parts = Arriving::default().more(&unpack(FILE)).unwrap();
    let bones = parts
        .iter()
        .find_map(|part| match part {
            Part::Bones { bones, .. } => Some(bones),
            _ => None,
        })
        .unwrap();
    let mut levels = Vec::new();
    for part in &parts {
        let Part::Level { mesh, level, .. } = part else { continue };
        let triangles = mesh.order.len() / 3;
        levels.push((*level, triangles));
        // Mirror rays use the dominant joint of the first vertex of each
        // triangle. Count actual surfaces rather than unused rig entries.
        let mut count = vec![0; bones.len()];
        let points = mesh.points.as_chunks::<POINT_BYTES>().0;
        for triangle in mesh.order.as_chunks::<3>().0 {
            let v = points[triangle[0] as usize];
            let i = (0..4).max_by_key(|&i| (v[36 + i], 4 - i)).unwrap();
            count[usize::from(v[32 + i])] += 1;
        }
        for (bone, n) in bones.iter().zip(count) {
            let name = &bone.name;
            let minimum = if name.ends_with("Head") {
                1000
            } else if name.ends_with("Hand") || name.ends_with("ForeTwist1") {
                80
            } else if name.contains("Finger") {
                4
            } else {
                continue;
            };
            assert!(n >= minimum, "level {level} {name} has only {n} triangles");
        }
    }
    println!("body levels {levels:?}");
    assert!(matches!(levels.as_slice(), [(1, 10_000..=12_000), (0, 25_000..)]));
}

#[test]
fn rocketbox_skin_and_recordings() {
    assert!(FILE.len() <= 4_000_000);
    let parts = Arriving::default().more(&unpack(FILE)).unwrap();
    let mut skins = [false; 4]; // body, face, hair, hair opacity
    let mut bones = None;
    let mut mesh = None;
    let mut takes = Vec::new();
    for part in parts {
        match part {
            Part::Skin { skin, sizes } => {
                for (level, size) in sizes {
                    let length = (SKIN >> level).pow(2);
                    assert_eq!(size.color.len(), length);
                    assert_eq!(size.slope.len(), length);
                    skins[skin] |= level <= 2 && size.color.windows(2).any(|p| p[0] != p[1]);
                }
            }
            Part::Bones { bones: list, .. } => bones = Some(list),
            Part::Level { level: 0, mesh: fine, .. } => mesh = Some(fine),
            Part::Take { take, .. } => takes.push(take),
            _ => {}
        }
    }
    assert_eq!(skins, [true; 4]);
    let bones = bones.unwrap();
    assert_eq!(bones.len(), 56);
    for (i, bone) in bones.iter().enumerate() {
        assert!(bone.at.is_finite());
        if let Some(parent) = bone.parent {
            assert!(parent < i);
            assert!(bone.at.distance(bones[parent].at) > 0.001, "{}", bone.name);
        } else {
            assert_eq!(bone.name, "Bip01_Pelvis");
        }
    }
    let head = bones.iter().position(|b| b.name == "Bip01_Head").unwrap();
    let rig = Rig::of(&bones);
    let mesh = mesh.unwrap();
    let (vertices, rest) = mesh.points.as_chunks::<POINT_BYTES>();
    assert!(rest.is_empty() && !mesh.order.is_empty());
    assert!(mesh.order.iter().all(|&i| (i as usize) < vertices.len()));
    let mut soles = Vec::new();
    let mut top = 0_f32;
    let mut bottom = f32::INFINITY;
    for v in vertices {
        let p = point(v);
        assert!(p.is_finite());
        top = top.max(p.y);
        bottom = bottom.min(p.y);
        if p.y < 0.10 {
            soles.push((v, p));
        }
        assert_eq!(v[36..40].iter().map(|&w| u32::from(w)).sum::<u32>(), 255);
        assert!(v[32..36].iter().all(|&n| usize::from(n) < rig.len()));
    }
    let height = top - bottom;
    assert!((height - 1.617_171).abs() < 0.01, "bind height {height}");
    assert_eq!(takes.len(), 4);
    // The pupils on the face mesh, in imported bind space (`SIZE = 0.885`).
    let eyes = rig.rest[head] + Vec3::new(0., 0.0989, -0.1039) * 0.885;
    let pupil = eyes - Vec3::X * (0.0339 * 0.885);
    assert!(vertices.iter().any(|v| point(v).distance(pupil) < 0.001));
    for (name, frames) in [("idle", 240), ("walk", 32), ("run", 23), ("crouch", 150)] {
        let take = takes.iter().find(|take| take.name == name).unwrap();
        assert_eq!(take.moments, frames + 1);
        assert_eq!(take.turns.len(), rig.len());
        assert!(take.turns.iter().flatten().all(|q| *q != [0; 4]));
        let moving = name == "walk" || name == "run";
        assert_eq!(take.pace > 0., moving);
        let start = Pose::of_take(&rig, take, 0.);
        let mut changes = false;
        let mut contact = false;
        let mut mean = Vec3::ZERO;
        for frame in 0..=frames {
            let pose = Pose::of_take(&rig, take, frame as f32 / PER_SECOND);
            for (i, (&p, &q)) in pose.at.iter().zip(&pose.turn).enumerate() {
                assert!(p.is_finite() && (q.dot(q) - 1.).abs() < 1e-4);
                if let Some(parent) = rig.parents[i] {
                    assert!(p.distance(pose.at[parent]) > 0.001);
                }
                changes |= p.distance(start.at[i]) > 0.001;
                if frame == frames {
                    assert!(p.distance(start.at[i]) < 0.0001 && q.dot(start.turn[i]).abs() > 0.99999);
                }
            }
            assert!(pose.turn[head].forward().dot(-Vec3::Z) > 0.999);
            let eye = pose.point(&rig, head, eyes);
            mean += eye / (frames + 1) as f32;
            let floor = soles
                .iter()
                .map(|(v, p)| {
                    (0..4)
                        .map(|k| {
                            let y = pose.point(&rig, usize::from(v[32 + k]), *p).y;
                            y * f32::from(v[36 + k]) / 255.
                        })
                        .sum::<f32>()
                })
                .fold(f32::INFINITY, f32::min);
            assert!(floor > -0.002 && (name == "run" || floor < 0.002), "{name} {frame}: {floor}");
            contact |= floor.abs() < 0.002;
        }
        println!("{name} pace {}, eyes {mean:?}, bind height {height}", take.pace);
        if name == "idle" {
            let crown = start.point(&rig, head, Vec3::Y * top);
            println!("idle hair top {:.4} m", crown.y);
            assert!(crown.y < 1.70, "idle hair top must stay under 1.70 m, got {}", crown.y);
        }
        let height = if name == "crouch" { CROUCH_EYES } else { STAND_EYES };
        assert!(mean.distance(Vec3::Y * height) < 0.005);
        assert!(changes && contact);
    }
}

#[test]
fn each_eye_sees_the_other_player_and_only_its_own_sleeves() {
    let mut game = Play::<TelescopeView, TelescopeRules>::new(2);
    game.steps(120);
    let now = 2.1;
    let ids = [game.seats[0].session.me, game.seats[1].session.me];
    for (seat, clips) in game.seats.iter_mut().zip([["idle", "walk"], ["run", "crouch"]]) {
        let mut view = TelescopeView::default();
        let mut page = Page::default();
        let mut card = NoCard::default();
        let mut next_mesh = 0u32;
        let mut load = |_: &das_render::Packed| {
            next_mesh += 1;
            das_render::MeshId::made(next_mesh)
        };
        let mut models = Models::finished(&mut load);
        view.start(&mut models, &mut page).unwrap();
        for (name, file) in [("body", FILE), ("arms", &include_bytes!("../assets/arms.pack")[..])] {
            let pack = models.pack(name);
            pack.more(&unpack(file)).unwrap();
            while pack.take_one(&mut card).unwrap() {}
            assert!(pack.is_whole() && pack.mesh(name, 0.).is_some());
        }
        let data = models.pack("body").moving("body").unwrap();
        let rig = Rig::of(&data.bones);
        for (id, clip) in ids.into_iter().zip(clips) {
            let take = &data.takes[data.take(clip).unwrap()];
            let forward = seat.session.shown(id, now).unwrap().turn.forward();
            seat.session.world.get_mut::<Walker>(id).unwrap().velocity = forward * take.pace;
            if clip == "crouch" {
                seat.session.world.get_mut::<Legs>(id).unwrap().eyes = CROUCH_EYES;
            }
        }
        let picture = scene(&mut view, &seat.session, now, &mut page).unwrap();
        let sleeves = picture.bodies.iter().find(|b| b.id == named("sleeves", 0)).unwrap();
        assert!(!sleeves.hidden && !sleeves.casts);
        assert_eq!(picture.bodies.iter().filter(|body| body.id == named("sleeves", 0)).count(), 1);
        for (id, clip) in ids.into_iter().zip(clips) {
            let body = picture.bodies.iter().find(|b| b.id == id.to_bits()).unwrap();
            let spot = seat.session.shown(id, now).unwrap();
            assert_eq!(body.hidden, id == seat.session.me);
            assert!(body.casts);
            assert_eq!(body.at, (spot.at - picture.eye.at).narrow());
            assert_eq!(body.turn.forward(), spot.turn.forward());
            assert_eq!(body.bones.len(), 56);
            let take = &data.takes[data.take(clip).unwrap()];
            let pose = Pose::of_take(&rig, take, if clip == "crouch" { now as f32 } else { 0. });
            for (index, (turn, shift)) in body.bones.clone().zip(pose.bones(&rig)) {
                let actual = picture.bones[index as usize];
                let expected = bone(turn, shift);
                for (a, b) in actual.iter().flatten().zip(expected.iter().flatten()) {
                    assert!((a - b).abs() < 1e-4, "wrong {clip} pose for {id}");
                }
            }
        }
    }
}

#[test]
fn reflected_wrists_follow_the_grip_through_pitch_and_stride() {
    use telescope_shared::items::{self, GearItem, STATE_CARRIED, STATE_HOME};

    let mut game = Play::<TelescopeView, TelescopeRules>::new(1);
    game.steps(120);
    let session = &mut game.seats[0].session;
    let me = session.me;
    let mut view = TelescopeView::default();
    let mut page = Page::default();
    let mut card = NoCard::default();
    let mut next_mesh = 0u32;
    let mut load = |_: &das_render::Packed| {
        next_mesh += 1;
        das_render::MeshId::made(next_mesh)
    };
    let mut models = Models::finished(&mut load);
    view.start(&mut models, &mut page).unwrap();
    for (name, file) in [("body", FILE), ("arms", &include_bytes!("../assets/arms.pack")[..])] {
        let pack = models.pack(name);
        pack.more(&unpack(file)).unwrap();
        while pack.take_one(&mut card).unwrap() {}
    }
    let body = models.pack("body").moving("body").unwrap();
    let arms = models.pack("arms").moving("arms").unwrap();
    for side in ["L", "R"] {
        let first = arms.bone(&format!("{side}UpperArm")).unwrap();
        let other = body.bone(&format!("Bip01_{side}UpperArm")).unwrap();
        for i in 0..20 {
            assert_eq!(body.bones[other + i].name, format!("Bip01_{}", arms.bones[first + i].name));
        }
    }
    let mut now = 2.1;
    for spec in items::PARTS {
        session.world.each::<&mut GearItem>(|_, mut g| {
            if g.kind == spec.kind {
                g.state = STATE_CARRIED;
                g.holder = me;
            } else {
                g.state = STATE_HOME;
                g.holder = das_entity::Entity::NONE;
            }
        });
        for pitch in [0., -0.85] {
            {
                let mut walker = session.world.get_mut::<Walker>(me).unwrap();
                walker.pitch = pitch;
                walker.velocity = Vec3::Z * 1.5;
            }
            let mut draw = || {
                now += 0.08;
                scene(&mut view, session, now, &mut page).unwrap()
            };
            for _ in 0..3 {
                draw();
            }
            let picture = draw();
            let joint = |id, bone: &das_render::Moving, name: &str| {
                let part = picture.bodies.iter().find(|b| b.id == id).unwrap();
                let i = bone.bone(name).unwrap();
                let rest = bone.bones[i].at;
                let matrix = picture.bones[part.bones.start as usize + i];
                let p = Vec3::from_array(matrix.map(|[x, y, z, w]| Vec3::new(x, y, z).dot(rest) + w));
                part.at + part.turn.turn(p)
            };
            for side in ["R", "L"] {
                if side == "L" && !spec.two_handed {
                    continue;
                }
                let reflected = joint(me.to_bits(), &body, &format!("Bip01_{side}Hand"));
                let held = joint(named("sleeves", 0), &arms, &format!("{side}Hand"));
                assert!(
                    reflected.distance(held) < 0.001,
                    "{} {side} at {pitch}: {reflected:?} vs {held:?}",
                    spec.id
                );
            }
        }
    }
}
