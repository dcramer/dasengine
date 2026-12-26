//! Skin and props use one sample time. Move the entire authored pose into the working frame.
use crate::grips::CLIPS;
use das_client::{Models, Session};
use das_math::{Quat, Vec3, asin};
use das_motion::{Pose, Rig as Skeleton};
use das_movement::{Legs, Walker, eyes};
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
    hands: Joint,
    part: Joint,
    lean: Vec3,
}

fn gesture(eye: Joint, rig: Rig, carry_time: f32) -> Gesture {
    let i = rig.fitted as usize;
    let length = rig.duration() as f32;
    let at = rig.frame as f32;
    let (stage, frame, contact) = match rig.phase {
        LIFT if at < length => (0, at, smooth(at / length)),
        LIFT => (1, at - length, 1. - smooth((at - length) / length)),
        FIT => (3, at, smooth(2. * at / length)),
        _ => (2, carry_time * 60., 0.),
    };
    let (clip, keys) = CLIPS[4 * i + stage];
    let key = sample(keys, frame);
    // Tuck the tube in towards the chest and let the gaze lift independently.
    let pitch = asin(eye.turn.forward().y.clamp(-1., 1.));
    let carry =
        Joint { at: eye.at, turn: eye.turn * Quat::around(Vec3::X, pitch.clamp(-0.65, 0.04) - pitch) };
    let tuck = if i == 0 { Vec3::new(0., -0.038, 0.14) } else { Vec3::ZERO };
    let held = carry.child(key.at + tuck, key.turn);
    let target = if stage == 3 { rig.assembled()[i] } else { rig.resting()[i] };
    let mut part = held.blend(target, contact);
    if stage == 0 {
        part = target;
    } else if stage == 1 {
        // Raise the long end clear of the bench before drawing it back.
        part.at.y += 0.15 * contact * (1. - contact);
    } else if stage == 3 {
        // The barrel enters along the port's local -Y.
        let approach = if i == 0 { Vec3::Y } else { target.turn.up() };
        part.at += approach * (0.32 * contact * (1. - contact));
    }
    let engaged = if stage == 3 { 1. - smooth(2. * at / length - 1.) } else { 1. };
    let grip = if stage == 0 { contact } else { engaged };
    let relative = if i == 0 { part.turn * key.turn.inverse() } else { carry.turn };
    let hand = Joint { at: part.at - relative.turn(key.at), turn: relative };
    let lean = (part.at - eye.at - eye.turn.turn(key.at)).shortened_to(0.42) * (contact * engaged);
    let hands = Joint { at: eye.at + lean, turn: eye.turn }.blend(hand, grip);
    Gesture { clip, seconds: frame / 60., hands, part, lean }
}

pub fn lean(spot: &mut Spot, rig: Rig) {
    if matches!(rig.phase, LIFT | FIT) {
        let eye = Joint { at: spot.at.narrow(), turn: spot.turn };
        spot.at += gesture(eye, rig, 0.).lean.wide();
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
        self.carry_time =
            if matches!(rig.phase, CARRY | OFFER) { (self.carry_time + dt) % (136. / 60.) } else { 0. };
        let mut parts = rig.resting();
        let mut action = None;
        if rig.phase >= LIFT {
            let viewer = rig.carrier == session.me;
            let frame = if viewer && rig.phase == CARRY {
                eye
            } else {
                let body = session.shown(rig.carrier, now).unwrap_or_default();
                let w = session.world.get_or_default::<Walker>(rig.carrier);
                let spot = eyes(&body, &w, &Legs::default());
                Joint { at: spot.at.narrow(), turn: spot.turn }
            };
            let motion = gesture(frame, rig, self.carry_time);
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
            let Some(pose) = play(g.clip, g.seconds, false) else { return };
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
            casts: false,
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
        for (i, (name, keys)) in CLIPS.iter().enumerate() {
            let take = parts
                .iter()
                .find_map(|p| match p {
                    Part::Take { take, .. } if take.name == *name => Some(take),
                    _ => None,
                })
                .unwrap();
            let length = keys.last().unwrap()[0];
            let frame = match i % 4 {
                0 => length,
                3 => length / 2.,
                _ => 0.,
            };
            let pose = Pose::of_take(&skeleton, take, RATE * frame / 60.);
            let joint = sample(keys, frame);
            let check = |hand: &str, wrist: Vec3| {
                let n = bones.iter().position(|b| b.name == hand).unwrap();
                let actual = IMPORT.turn(pose.at[n]);
                let expected = joint.at + joint.turn.turn(wrist);
                let gap = actual.distance(expected);
                println!("{name} {hand} off by {:.3} mm", gap * 1000.);
                gap
            };
            // Prop-local contact frames from the independent actions.json wrist data.
            let wrist = match i / 4 {
                0 => {
                    worst = worst.max(check("LHand", Vec3::new(-0.153865, 0.190716, -0.146217)));
                    Vec3::new(-0.154426, 0.190335, 0.136361)
                }
                1 => Vec3::new(0.089871, 0.101328, 0.051762),
                _ => Vec3::new(0.082307, 0.048926, 0.054219),
            };
            worst = worst.max(check("RHand", wrist));
        }
        assert!(worst < 0.0001, "wrist error {worst} m");
    }
}
