//! Skin and props use one sample time. Move the entire authored pose into the working frame.
use crate::grips::CLIPS;
use das_client::{Models, Session};
use das_math::{Quat, Vec3, asin};
use das_motion::{Pose, Rig as Skeleton};
use das_movement::{Legs, Walker, eyes};
use das_physics::{Form, Space, What, layer};
use das_place::Spot;
use das_render::{Body, Pack, Scene, bone, named};
use telescope_shared::{
    Rig, Telescope,
    gear::{IMPORT, Joint, NAMES},
    handling::*,
};

#[derive(Default)]
pub struct Gear {
    parts: Pack,
    arms: Pack,
    skeleton: Option<Skeleton>,
    walking: f32,
    carry_time: f32,
}

// hands.py stretches the 60 Hz source onto the importer's 30 Hz grid.
const RATE: f32 = 2.0;

pub struct Clip {
    pub name: &'static str,
    pub keys: &'static [[f32; 8]],
    pub contact: f32,
    pub right: [f32; 3],
    pub left: Option<[f32; 3]>,
}

impl Clip {
    fn end(&self) -> f32 {
        self.keys.last().unwrap()[0]
    }
}

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

/// Frame, position, quaternion XYZW in the artist's eye space.
fn sample(keys: &[[f32; 8]], frame: f32) -> Joint {
    let read = |[_, x, y, z, i, j, k, w]: [f32; 8]| Joint {
        at: Vec3::new(x, y, z),
        turn: Quat { x: i, y: j, z: k, w }.normalized(),
    };
    for [a, b] in keys.array_windows() {
        if frame <= b[0] {
            return read(*a).blend(read(*b), (frame - a[0]) / (b[0] - a[0]));
        }
    }
    read(keys[keys.len() - 1])
}

struct Gesture {
    clip: &'static str,
    seconds: f32,
    idle: f32,
    hands: Joint,
    part: Joint,
    lean: Vec3,
}

// Interpolate the authored motion between the server's 20 Hz updates.
fn frame(session: &Session<Telescope>, now: f64, rig: Rig) -> f32 {
    let elapsed = (session.time(now) * 60. - f64::from(session.world.tick)).clamp(0., 5.);
    (rig.frame as f32 + elapsed as f32).min(2. * rig.duration() as f32)
}

fn gesture(eye: Joint, rig: Rig, at: f32, carry_time: f32) -> Gesture {
    let i = rig.fitted as usize;
    let length = rig.duration() as f32;
    let at = if rig.phase == FIT { at * 0.5 } else { at };
    let (stage, ticks, contact) = match rig.phase {
        LIFT if at < length => (0, at, smooth(at / length)),
        LIFT => (1, at - length, 1. - smooth((at - length) / length)),
        FIT => (3, at, smooth(2. * at / length)),
        _ => (2, carry_time * 60., 0.),
    };
    let clip = &CLIPS[4 * i + stage];
    let t = ticks / length;
    let frame = match stage {
        0 => clip.contact * t,
        2 => ticks,
        3 if t <= 0.5 => clip.contact * 2. * t,
        3 => clip.contact + (clip.end() - clip.contact) * (2. * t - 1.),
        _ => t * clip.end(),
    };
    let key = sample(clip.keys, frame);
    // Tuck the tube in towards the chest and let the gaze lift independently.
    let pitch = asin(eye.turn.forward().y.clamp(-1., 1.));
    let low = if i == 0 { -0.65 } else { -0.46 };
    let carry = Joint { at: eye.at, turn: eye.turn * Quat::around(Vec3::X, pitch.clamp(low, 0.04) - pitch) };
    let tuck = if i == 0 { Vec3::new(0., -0.038, 0.14) } else { Vec3::ZERO };
    let held = carry.child(key.at + tuck, key.turn);
    let target = if stage == 3 { rig.assembled()[i] } else { rig.resting()[i] };
    let mut part = held.blend(target, contact);
    if stage == 0 {
        part = target;
    } else if stage == 1 && i == 0 {
        // Lift the rings clear of both stops before stepping back.
        let clear = Joint { at: target.at + Vec3::Y * 0.085, ..target };
        part = target.blend(clear, smooth(t / 0.3)).blend(held, smooth((t - 0.25) / 0.75));
    } else if stage == 1 {
        part.at.y += 0.15 * contact * (1. - contact);
    } else if stage == 3 {
        // Make the last part of the stroke straight down into the
        // bearings, shoe or port. Clear the rocker before lowering the tube.
        let travel = [0.34, 0.14, 0.09][i];
        let approach = if i == 0 { Vec3::Y } else { target.turn.up() };
        let above = Joint { at: target.at + approach * travel, ..target };
        let t = 2. * ticks / length;
        part = held.blend(above, smooth(t / 0.58)).blend(target, smooth((t - 0.58) / 0.42));
        if i == 0 {
            part.at.y += 0.24 * contact * (1. - contact);
        }
    }
    let engaged = if stage == 3 { 1. - smooth(2. * at / length - 1.) } else { 1. };
    let grip = if stage == 0 { contact } else { engaged };
    let relative = if clip.left.is_some() { part.turn * key.turn.inverse() } else { carry.turn };
    // For the two one-handed parts preserve the artist's wrist anchor while
    // the barrel changes inclination. Keep the sleeve facing the work.
    let wrist = Vec3::from_array(clip.right);
    let hand = Joint {
        at: part.at + part.turn.turn(wrist) - relative.turn(key.at + key.turn.turn(wrist)),
        turn: relative,
    };
    let lean = (part.at - eye.at - eye.turn.turn(key.at)).shortened_to(0.42) * (contact * engaged);
    let hands = Joint { at: eye.at + lean, turn: eye.turn }.blend(hand, grip);
    let idle = match stage {
        0 => 1. - smooth(t * 5.),
        3 => smooth((t - 0.8) * 5.),
        _ => 0.,
    };
    Gesture { clip: clip.name, seconds: frame / 60., hands, part, lean, idle }
}

pub fn lean(spot: &mut Spot, rig: Rig, session: &Session<Telescope>, now: f64) {
    if matches!(rig.phase, LIFT | FIT) {
        let eye = Joint { at: spot.at.narrow(), turn: spot.turn };
        let lean = gesture(eye, rig, frame(session, now, rig), 0.).lean;
        let world = &session.world;
        let Some(space) = world.derived_before::<Space>() else { return };
        let hit = space.sweep(world, Form::ball(0.08), spot, lean, What::layers(layer::SOLID));
        spot.at += (lean * hit.map_or(1., |hit| hit.part)).wide();
    }
}

impl Gear {
    pub fn load(&mut self, models: &mut Models) {
        self.parts = models.pack("gear");
        self.parts.ask_all();
        self.arms = models.pack("arms");
        self.arms.ask("arms");
    }

    pub fn draw(&mut self, session: &Session<Telescope>, now: f64, dt: f32, scene: &mut Scene, rig: Rig) {
        let eye = Joint { at: scene.eye.at.narrow(), turn: scene.eye.turn };
        let walker = session.world.get_or_default::<Walker>(session.me);
        self.walking += ((walker.velocity.length() / 2.).min(1.) - self.walking) * (dt * 12.).min(1.);
        self.carry_time = if matches!(rig.phase, CARRY | OFFER) {
            (self.carry_time + dt) % (CLIPS[4 * rig.fitted as usize + 2].end() / 60.)
        } else {
            0.
        };
        let mut parts = rig.resting();
        let mut action = None;
        if rig.phase >= LIFT {
            let viewer = rig.carrier == session.me;
            let view = if viewer && rig.phase == CARRY {
                eye
            } else {
                let body = session.shown(rig.carrier, now).unwrap_or_default();
                let w = session.world.get_or_default::<Walker>(rig.carrier);
                let spot = eyes(&body, &w, &Legs::default());
                Joint { at: spot.at.narrow(), turn: spot.turn }
            };
            let motion = gesture(view, rig, frame(session, now, rig), self.carry_time);
            parts[rig.fitted as usize] = motion.part;
            if viewer {
                action = Some(motion);
            }
        }
        for (i, part) in parts.into_iter().enumerate() {
            if let Some(mesh) = self.parts.mesh(NAMES[i], 0.) {
                scene.bodies.push(Body {
                    id: named("equipment", i as u64),
                    mesh,
                    at: part.at - eye.at,
                    turn: part.turn * IMPORT,
                    ..Body::default()
                });
            }
        }
        let Some(mesh) = self.arms.mesh("arms", 0.) else { return };
        let Some(data) = self.arms.moving("arms").filter(|data| !data.bones.is_empty()) else { return };
        let skeleton = self.skeleton.get_or_insert_with(|| Skeleton::of(&data.bones));
        let play = |name: &str, time: f32, looped: bool| {
            let take = &data.takes[data.take(name)?];
            let time = time * RATE;
            let sec = if looped { time % take.seconds() } else { time };
            Some(Pose::of_take(skeleton, take, sec))
        };
        let (pose, root) = if let Some(g) = action {
            let Some(mut pose) = play(g.clip, g.seconds, false) else { return };
            if g.idle > 0.
                && let Some(idle) = play("idle", now as f32, true)
            {
                pose.blend(&idle, g.idle);
            }
            (pose, g.hands)
        } else {
            let Some(mut pose) = play("idle", now as f32, true) else { return };
            if self.walking > 0.001
                && let Some(walk) = play("walk", now as f32, true)
            {
                pose.blend(&walk, self.walking);
            }
            (pose, eye)
        };
        let first = scene.bones.len() as u32;
        scene.bones.extend(pose.bones(skeleton).map(|(turn, shift)| bone(turn, shift)));
        scene.bodies.push(Body {
            id: named("sleeves", 0),
            mesh,
            at: root.at - eye.at,
            turn: root.turn * IMPORT,
            bones: first..scene.bones.len() as u32,
            ..Body::default()
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use das_asset::{Arriving, Part};

    #[test]
    fn the_imported_wrists_meet_the_authored_grips() {
        use std::io::Read;
        let mut file = Vec::new();
        flate2::read::GzDecoder::new(&include_bytes!("../assets/arms.pack")[..])
            .read_to_end(&mut file)
            .unwrap();
        let parts = Arriving::default().more(&file).unwrap();
        let bones = parts
            .iter()
            .find_map(|p| match p {
                Part::Bones { bones, .. } => Some(bones),
                _ => None,
            })
            .unwrap();
        assert_eq!(bones.len(), 42);
        let skeleton = Skeleton::of(bones);
        let mut worst = 0.0_f32;
        for clip in &CLIPS {
            let name = clip.name;
            let take = parts
                .iter()
                .find_map(|p| match p {
                    Part::Take { take, .. } if take.name == name => Some(take),
                    _ => None,
                })
                .unwrap();
            let frame = clip.contact;
            let pose = Pose::of_take(&skeleton, take, RATE * frame / 60.);
            let joint = sample(clip.keys, frame);
            let check = |hand: &str, wrist: Vec3| {
                let n = bones.iter().position(|b| b.name == hand).unwrap();
                let actual = IMPORT.turn(pose.at[n]);
                let expected = joint.at + joint.turn.turn(wrist);
                let gap = actual.distance(expected);
                println!("{name} {hand} off by {:.3} mm", gap * 1000.);
                gap
            };
            // Prop-local contact frames from the independent actions.json wrist data.
            if let Some(left) = clip.left {
                worst = worst.max(check("LHand", Vec3::from_array(left)));
            }
            worst = worst.max(check("RHand", Vec3::from_array(clip.right)));
        }
        assert!(worst < 0.0001, "wrist error {worst} m");
    }
}

#[cfg(test)]
mod clearance {
    use super::*;
    use das_physics::Shapes;
    use telescope_shared::sky::DEG;

    #[test]
    fn lift_the_rings_above_the_stops_before_pulling_back() {
        use telescope_shared::{TUBE, yard::RING_OFFSET};
        let rig = Rig { phase: LIFT, ..Rig::default() };
        let ticks = rig.duration();
        let eye = Joint {
            at: Vec3::new(9.61, 1.695, TUBE.z),
            turn: Quat::around(Vec3::Y, -90. * DEG) * Quat::around(Vec3::X, -0.41),
        };
        for tick in 0..=ticks {
            let part = gesture(eye, rig, (ticks + tick) as f32, 0.).part;
            for side in [-1., 1.] {
                let offset = Vec3::new(0., 0.118, side * RING_OFFSET);
                let ring = part.at + part.turn.turn(offset);
                assert!(ring.y >= TUBE.y - 1e-5);
                if (ring.x - TUBE.x).abs() > 1e-5 {
                    assert!(ring.y > TUBE.y + 0.04, "ring at {ring:?} at tick {tick}");
                }
            }
        }
    }

    #[test]
    fn the_turning_clearance_contains_the_carried_mesh_at_every_pitch() {
        let shapes = Shapes::read(include_str!("../../shared/gear.solids")).unwrap();
        for (i, (radius, low, high)) in CARRY_BOUNDS.into_iter().enumerate() {
            let (lo, hi) = shapes.bounds(NAMES[i]).unwrap();
            let rig = Rig { phase: CARRY, fitted: i as u32, ..Rig::default() };
            for pitch in -89..=89 {
                let eye = Joint { at: Vec3::Y * 1.65, turn: Quat::around(Vec3::X, pitch as f32 * DEG) };
                for key in CLIPS[4 * i + 2].keys {
                    let part = gesture(eye, rig, 0., key[0] / 60.).part;
                    for corner in 0..8 {
                        let pick = |bit, l, h| if corner & bit == 0 { l } else { h };
                        let p = Vec3::new(pick(1, lo.x, hi.x), pick(2, lo.y, hi.y), pick(4, lo.z, hi.z));
                        let pos = part.at + part.turn.turn(IMPORT.turn(p));
                        assert!(
                            pos.along_plane(Vec3::Y).length() < radius && (low..high).contains(&pos.y),
                            "{} at {pitch}° escapes at {pos:?}",
                            NAMES[i]
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn each_part_finishes_its_stroke_along_the_attachment_axis() {
        for i in 0..3 {
            let rig = Rig { phase: FIT, fitted: i as u32, ..Rig::default() };
            let contact = rig.duration() as f32;
            let socket = rig.assembled()[i];
            let up = if i == 0 { Vec3::Y } else { socket.turn.up() };
            let at = |frame| gesture(Joint::default(), rig, frame, 0.).part;
            let gap = at(contact * 0.75).at - socket.at;
            assert!(gap.dot(up) > 0. && gap.along_plane(up).length() < 1e-6);
            for frame in [contact, contact * 1.5, contact * 2.] {
                assert!(at(frame).at.distance(socket.at) < 1e-6);
                assert!(at(frame).turn.forward().distance(socket.turn.forward()) < 1e-6);
            }
        }
    }
}
