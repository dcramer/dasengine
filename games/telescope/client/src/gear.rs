//! Skin and props use one sample time. Move the entire authored pose into the working frame.
use crate::grips::CLIPS;
use das_client::{Models, Session};
use das_entity::Entity;
use das_math::{Quat, Vec3, asin, atan2, cos, exp, sin};
use das_motion::{Pose, Rig as Skeleton};
use das_movement::Walker;
#[cfg(test)]
use das_physics::{Form, Space, What, layer};
use das_place::Spot;
use das_render::{Body, Pack, Scene, bone, named};
use std::collections::BTreeMap;
use std::f32::consts::{FRAC_1_SQRT_2, FRAC_PI_2, PI, TAU};
#[cfg(test)]
use telescope_shared::{Rig, gear::NAMES, handling::*};
use telescope_shared::{
    TargetInfo, Telescope, WorldTarget, eq_sim,
    gear::{IMPORT, Joint},
    items::{
        self, BARLOW_STACK_OFFSET, GearItem, ItemAction, LARKSPUR_SOCKET, PART_BAHTINOV, PART_BARLOW_2X,
        PART_BIG_TUB_8, PART_CW5, PART_DOB_BASE, PART_EQ_HEAD, PART_EYEPIECE_9, PART_EYEPIECE_32,
        PART_FINDER_850, PART_LARKSPUR_80, PART_TRIPOD, STATE_CARRIED, STATE_FITTED, STATE_HOME, STATE_LOOSE,
    },
};

#[derive(Default)]
pub struct Gear {
    parts: Pack,
    eq_parts: Pack,
    arms: Pack,
    skeleton: Option<Skeleton>,
    walking: f32,
    carry_time: f32,
    carry: CarryMotion,
    last_state: BTreeMap<Entity, (u32, Joint)>,
    tweens: BTreeMap<Entity, (Joint, f32, f32)>,
}

#[derive(Default)]
struct CarryMotion {
    stride: f32,
    previous: Option<Quat>,
    shift: Vec3,
    yaw: f32,
    pitch: f32,
}

impl CarryMotion {
    // Move the working frame of both hands and the load together. The usual
    // pitch limits in gesture still apply, and yaw preserves the turning radius.
    fn update(&mut self, eye: Joint, walker: Walker, heavy: bool, dt: f32) -> Joint {
        let velocity = walker.velocity.along_plane(Vec3::Y);
        let speed = velocity.length();
        let weight = if heavy { 1. } else { 0.4 };
        let follow = 1. - exp(-dt * if heavy { 10. } else { 16. });
        let mut shift = Vec3::ZERO;
        if walker.air_time < 0.1 && speed > 0.4 {
            // Same step length and cadence as the footfalls. Transfer weight
            // once per stride, dipping on each foot strike.
            self.stride = (self.stride + PI * (speed * 1.35).min(2.6) * dt) % TAU;
            let sway = eye.turn.right() * (0.009 * sin(self.stride));
            let dip = Vec3::Y * (0.009 * cos(2. * self.stride));
            shift = (sway - dip) * (speed / 2.).min(1.) - velocity.shortened_to(2.) * 0.003;
        }
        self.shift = self.shift.blend(shift * weight, follow);
        let last = self.previous.replace(eye.turn).unwrap_or(eye.turn);
        let rate = 1. / dt.max(0.001);
        let yaw = last.right().cross(eye.turn.right()).y * rate;
        let pitch = (eye.turn.forward().y - last.forward().y) * rate;
        self.yaw += (weight * (-0.014 * yaw).clamp(-0.032, 0.032) - self.yaw) * follow;
        self.pitch += (weight * (-0.012 * pitch).clamp(-0.014, 0.014) - self.pitch) * follow;
        Joint {
            at: eye.at + self.shift,
            turn: Quat::around(Vec3::Y, self.yaw) * eye.turn * Quat::around(Vec3::X, self.pitch),
        }
    }
}

// hands.py stretches the 60 Hz source onto the importer's 30 Hz grid.
const RATE: f32 = 2.0;

pub struct Clip {
    pub name: &'static str,
    pub keys: &'static [[f32; 8]],
    #[cfg(test)]
    pub contact: f32,
    #[cfg_attr(not(test), allow(dead_code))]
    pub palm: [f32; 3],
    pub right: [f32; 3],
    pub left: Option<[f32; 3]>,
}

impl Clip {
    fn end(&self) -> f32 {
        self.keys.last().unwrap()[0]
    }

    // The compressed skeleton and prop keys round independently. Translate
    // the skin root by the mean wrist residual at contact. Fade out beyond
    // import precision so an authored reach or release stays free.
    fn registration(&self, key: Joint, pose: &Pose, bone: impl Fn(&str) -> Option<usize>) -> Vec3 {
        let error = |name, wrist| {
            let expected = key.at + key.turn.turn(Vec3::from_array(wrist));
            bone(name).map_or(Vec3::ZERO, |i| expected - IMPORT.turn(pose.at[i]))
        };
        let right = error("RHand", self.right);
        let shift = self.left.map_or(right, |left| (right + error("LHand", left)) * 0.5);
        shift * (1. - smooth((shift.length() - 0.000025) / 0.000075))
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

#[cfg(test)]
struct Gesture {
    clip: &'static Clip,
    key: Joint,
    seconds: f32,
    idle: f32,
    hands: Joint,
    part: Joint,
    lean: Vec3,
}

#[cfg(test)]
impl Gesture {
    fn root(&self, pose: &Pose, bone: impl Fn(&str) -> Option<usize>) -> Joint {
        self.hands.child(self.clip.registration(self.key, pose, bone), Quat::NONE)
    }
}

// Interpolate the authored motion between the server's 20 Hz updates.
#[cfg(test)]
fn frame(session: &Session<Telescope>, now: f64, rig: Rig) -> f32 {
    let elapsed = (session.time(now) * 60. - f64::from(session.world.tick)).clamp(0., 5.);
    (rig.frame as f32 + elapsed as f32).min(rig.duration() as f32)
}

#[cfg(test)]
fn gesture(eye: Joint, rig: Rig, at: f32, carry_time: f32) -> Gesture {
    let i = rig.fitted as usize;
    let time = rig.timing();
    let reach = time.reach as f32;
    let seat = time.seat as f32;
    let (stage, frame, t) = match rig.phase {
        LIFT if at < reach => (0, at, at / reach),
        LIFT => (1, at - reach, (at - reach) / time.take as f32),
        FIT => (3, at, at / seat),
        _ => (2, carry_time * 60., 0.),
    };
    let contact = if stage == 1 { 1. - smooth(t) } else { smooth(t) };
    let clip = &CLIPS[4 * i + stage];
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
        part = held.blend(above, smooth(t / 0.58)).blend(target, smooth((t - 0.58) / 0.42));
        if i == 0 {
            part.at.y += 0.24 * contact * (1. - contact);
        }
    }
    let release = (at - seat) / (time.put - time.seat) as f32;
    let engaged = if stage == 3 { 1. - smooth(release) } else { 1. };
    // Match the working frame before the palms slide under the barrel,
    // and keep it until both thumbs have come clear on the way out.
    let grip = match stage {
        0 if i == 0 => smooth(t / 0.52),
        3 if i == 0 => 1. - smooth((release - 0.48) / 0.52),
        0 => contact,
        _ => engaged,
    };
    let relative = if clip.left.is_some() { part.turn * key.turn.inverse() } else { carry.turn };
    // The shoe and the lower eyepiece barrel must enter their sockets.
    // Shift the entire pose to support the exposed end before insertion.
    let wrist = Vec3::from_array(clip.right);
    let (source, dest) = if stage == 3 && i != 0 {
        let palm = Vec3::from_array(clip.palm);
        // Palm positions in each part's frame. Round the edge of the
        // bracket or collar as the part rotates from carry to working angle.
        let (end, around) = if i == 1 {
            (Vec3::new(-0.063, 0.054, -0.084), Vec3::new(-0.010, -0.033, -0.014))
        } else {
            // Let the thumb pass the lip as the eyepiece is released.
            let clear = smooth((at - seat - 5.) / 6.) * smooth((seat + 18. - at) / 7.);
            let end = Vec3::new(0.0454, 0.058, 0.0049) + Vec3::new(0.0111, 0.0066, 0.0076) * clear;
            (end, Vec3::new(0.0166, -0.0277, -0.0076))
        };
        let u = smooth(t / 0.58);
        (palm, palm.blend(end, u) + around * (4. * u * (1. - u)))
    } else {
        (wrist, wrist)
    };
    let hand = Joint {
        at: part.at + part.turn.turn(dest) - relative.turn(key.at + key.turn.turn(source)),
        turn: relative,
    };
    let lean = (part.at - eye.at - eye.turn.turn(key.at)).shortened_to(0.42) * (contact * engaged);
    let hands = Joint { at: eye.at + lean, turn: eye.turn }.blend(hand, grip);
    let idle = match stage {
        0 => 1. - smooth(t * 5.),
        3 => smooth((release - 0.8) * 5.),
        _ => 0.,
    };
    Gesture { clip, key, seconds: frame / 60., hands, part, lean, idle }
}

#[cfg(test)]
#[allow(dead_code)]
pub fn lean(spot: &mut Spot, rig: Rig, session: &Session<Telescope>, now: f64) {
    if matches!(rig.phase, LIFT | FIT) {
        let eye = Joint { at: spot.at.narrow(), turn: spot.turn };
        let at = frame(session, now, rig);
        let lean = gesture(eye, rig, at, 0.).lean;
        let world = &session.world;
        let Some(space) = world.derived_before::<Space>() else { return };
        let hit = space.sweep(world, Form::ball(0.08), spot, lean, What::layers(layer::SOLID));
        spot.at += (lean * hit.map_or(1., |hit| hit.part)).wide();
        if rig.fitted == 0 {
            // Follow the work with the eyes alone. The player's body and the
            // original two-handed animation keep the same working frame.
            let time = rig.timing();
            let (target, into, away) = if rig.phase == LIFT {
                (telescope_shared::TUBE, time.reach, time.take)
            } else {
                (telescope_shared::BEARING, time.seat, time.put - time.seat)
            };
            let amount = smooth(at / (into as f32 * 0.76))
                * smooth((rig.duration() as f32 - at) / (away as f32 * 0.8));
            let aim = (target - spot.at.narrow()).direction_or(spot.turn.forward());
            let pitch = asin(aim.y.clamp(-1., 1.)) - asin(spot.turn.forward().y.clamp(-1., 1.));
            spot.turn = spot.turn * Quat::around(Vec3::X, pitch * amount);
        }
    }
}

impl Gear {
    pub fn load(&mut self, models: &mut Models) {
        self.parts = models.pack("gear");
        self.parts.ask_all();
        self.eq_parts = models.pack("eq_gear");
        self.eq_parts.ask_all();
        self.arms = models.pack("arms");
        self.arms.ask("arms");
    }

    pub fn pack(&self) -> Pack {
        self.parts.clone()
    }

    pub fn eq_pack(&self) -> Pack {
        self.eq_parts.clone()
    }

    pub fn draw_items(
        &mut self,
        session: &Session<Telescope>,
        now: f64,
        dt: f32,
        scene: &mut Scene,
        target: TargetInfo,
        grab_tube: Option<(Entity, f32, Quat)>,
    ) {
        let eye = Joint { at: scene.eye.at.narrow(), turn: scene.eye.turn };
        let walker = session.world.get_or_default::<Walker>(session.me);
        self.walking += ((walker.velocity.length() / 2.).min(1.) - self.walking) * (dt * 12.).min(1.);

        let mut gear: Vec<(Entity, Spot, GearItem)> =
            session.world.view::<(&Spot, &GearItem)>().map(|(e, (s, g))| (e, *s, *g)).collect();
        gear.sort_unstable_by_key(|(e, _, g)| (g.kind, *e));

        let carried =
            gear.iter().copied().find(|(_, _, g)| g.state == STATE_CARRIED && g.holder == session.me);

        struct CarryPose {
            entity: Entity,
            kind: u32,
            clip: &'static Clip,
            key: Joint,
            seconds: f32,
            hands: Joint,
            part: Joint,
        }

        let carry_pose = if let Some((entity, _, item)) = carried {
            let heavy = items::spec(item.kind).two_handed;
            let view = self.carry.update(eye, walker, heavy, dt);
            let clip_idx = match item.kind {
                PART_DOB_BASE | PART_BIG_TUB_8 | PART_TRIPOD | PART_EQ_HEAD | PART_LARKSPUR_80 => 0,
                PART_FINDER_850 => 1,
                _ => 2,
            };
            let clip = &CLIPS[4 * clip_idx + 2];
            self.carry_time = (self.carry_time + dt) % (clip.end() / 60.);
            let key = sample(clip.keys, self.carry_time * 60.);
            let pitch = asin(view.turn.forward().y.clamp(-1., 1.));

            if matches!(item.kind, PART_DOB_BASE | PART_TRIPOD | PART_EQ_HEAD) {
                let flat = view.turn.forward().along_plane(Vec3::Y).direction_or(-Vec3::Z);
                let base_turn = Quat::around(Vec3::Y, atan2(-flat.x, -flat.z));
                let tilted = base_turn * Quat::around(Vec3::X, pitch.clamp(-0.40, 0.08));
                let offset = match item.kind {
                    PART_TRIPOD => Vec3::new(0., -0.82, -0.82),
                    PART_EQ_HEAD => Vec3::new(0., -0.35, -0.78),
                    _ => Vec3::new(0., -0.74, -0.78),
                };
                let part = Joint { at: view.at + tilted.turn(offset), turn: base_turn };
                let hand_part = Joint {
                    at: part.at,
                    turn: base_turn * Quat { x: 0.0, y: FRAC_1_SQRT_2, z: 0.0, w: FRAC_1_SQRT_2 },
                };
                let relative = hand_part.turn * key.turn.inverse();
                let wrist = Vec3::from_array(clip.right);
                let hands = Joint {
                    at: hand_part.at + hand_part.turn.turn(wrist)
                        - relative.turn(key.at + key.turn.turn(wrist)),
                    turn: relative,
                };
                Some(CarryPose { entity, kind: item.kind, clip, key, seconds: self.carry_time, hands, part })
            } else {
                let low = if clip_idx == 0 { -0.65 } else { -0.46 };
                let carry = Joint {
                    at: view.at,
                    turn: view.turn * Quat::around(Vec3::X, pitch.clamp(low, 0.04) - pitch),
                };
                let tuck = if clip_idx == 0 { Vec3::new(0., -0.038, 0.14) } else { Vec3::ZERO };
                let part = carry.child(key.at + tuck, key.turn);
                let relative = if clip.left.is_some() { part.turn * key.turn.inverse() } else { carry.turn };
                let wrist = Vec3::from_array(clip.right);
                let hands = Joint {
                    at: part.at + part.turn.turn(wrist) - relative.turn(key.at + key.turn.turn(wrist)),
                    turn: relative,
                };
                Some(CarryPose { entity, kind: item.kind, clip, key, seconds: self.carry_time, hands, part })
            }
        } else {
            self.carry_time = 0.;
            self.carry = CarryMotion::default();
            None
        };

        let carried_tube_bearing = carry_pose.as_ref().and_then(|cp| match cp.kind {
            PART_BIG_TUB_8 => Some((
                cp.entity,
                cp.kind,
                Joint { at: cp.part.at + cp.part.turn.turn(Vec3::Y * 0.118), turn: cp.part.turn },
            )),
            PART_LARKSPUR_80 => Some((cp.entity, cp.kind, cp.part)),
            _ => None,
        });

        let eq_state = items::eq_setup(&session.world);
        let eq_tilt = eq_state.map_or(Quat::NONE, |eq| {
            (Quat::around(Vec3::X, eq.level_x_deg * eq_sim::DEG)
                * Quat::around(Vec3::Z, eq.level_z_deg * eq_sim::DEG))
            .normalized()
        });
        let eq_ra_rot = eq_state.map_or(Quat::NONE, |eq| Quat::around(items::eq_ra_axis(), eq.ra_angle_rad));
        let eq_cw_pos = eq_state.map_or(eq_sim::CW_DEFAULT_POS_M, |eq| eq.cw_pos);
        let eq_polar_az =
            eq_state.map_or(Quat::NONE, |eq| Quat::around(Vec3::Y, -eq.polar_az_err_deg * eq_sim::DEG));

        let fitted_eq_head_vis = gear
            .iter()
            .find(|(_, _, g)| g.kind == PART_EQ_HEAD && g.state == STATE_FITTED && !g.parent.is_none())
            .map(|(head_e, head_spot, head_item)| {
                let tripod_at = session
                    .world
                    .get::<Spot>(head_item.parent)
                    .map_or(head_spot.at.narrow() - Vec3::Y * items::TRIPOD_TOP_HEIGHT, |s| s.at.narrow());
                let at = tripod_at + eq_tilt.turn(Vec3::Y * items::TRIPOD_TOP_HEIGHT);
                let turn = (eq_tilt * eq_polar_az).normalized();
                (*head_e, Joint { at, turn })
            });

        let fitted_larkspur_vis = fitted_eq_head_vis.and_then(|(head_e, head_j)| {
            gear.iter()
                .find(|(e, _, g)| {
                    g.kind == PART_LARKSPUR_80
                        && g.state == STATE_FITTED
                        && g.parent == head_e
                        && carry_pose.as_ref().is_none_or(|cp| cp.entity != *e)
                })
                .map(|(tube_e, spot, _)| {
                    let saddle_local =
                        items::eq_cross() + eq_ra_rot.turn(items::eq_saddle_offset() - items::eq_cross());
                    let at = head_j.at + head_j.turn.turn(saddle_local);
                    let turn =
                        grab_tube.filter(|(ge, _, _)| *ge == *tube_e).map_or(spot.turn, |(_, _, gt)| gt);
                    (*tube_e, PART_LARKSPUR_80, Joint { at, turn })
                })
        });

        let grabbed_info = grab_tube.and_then(|(tube_e, grab_az, grab_turn)| {
            gear.iter().find(|(e, _, _)| *e == tube_e).map(|(_, spot, item)| {
                let at = fitted_larkspur_vis
                    .filter(|(le, _, _)| *le == tube_e)
                    .map_or(spot.at.narrow(), |(_, _, lj)| lj.at);
                (tube_e, item.kind, item.parent, grab_az, Joint { at, turn: grab_turn })
            })
        });
        let attached_tube_bearing = carried_tube_bearing
            .or_else(|| grabbed_info.map(|(tube_e, tube_kind, _, _, tube_j)| (tube_e, tube_kind, tube_j)))
            .or(fitted_larkspur_vis);

        const AMBER: Vec3 = Vec3::new(1.0, 0.86, 0.52);
        const BLUE: Vec3 = Vec3::new(0.62, 0.82, 1.0);
        // Strictly 1-to-1 with actual interaction: only highlight an entity if `E` or `X` acts on it.
        let highlight_for = |entity: Entity| -> Vec3 {
            match (target.primary, target.secondary) {
                (Some(WorldTarget::Item(ItemAction::PickUp(e))), _) if e == entity => AMBER,
                (Some(WorldTarget::Item(ItemAction::Fit { parent, .. })), _) if parent == entity => AMBER,
                (Some(WorldTarget::Item(ItemAction::LevelTripod(e))), _) if e == entity => BLUE,
                (Some(WorldTarget::Item(ItemAction::BalanceEq(e))), _) if e == entity => BLUE,
                (Some(WorldTarget::Item(ItemAction::PolarAlign(e))), _) if e == entity => BLUE,
                (Some(WorldTarget::Item(ItemAction::GrabTube(tube))), Some(ItemAction::Remove(sub))) => {
                    if sub == entity { if sub == tube { BLUE } else { AMBER } } else { Vec3::ZERO }
                }
                (Some(WorldTarget::Item(ItemAction::GrabTube(tube))), None) if tube == entity => BLUE,
                (Some(WorldTarget::Item(ItemAction::Observe(tube))), Some(ItemAction::Remove(sub))) => {
                    if sub == entity { if sub == tube { BLUE } else { AMBER } } else { Vec3::ZERO }
                }
                (Some(WorldTarget::Item(ItemAction::Observe(tube))), None) if tube == entity => BLUE,
                (None, Some(ItemAction::Remove(e))) if e == entity => AMBER,
                _ => Vec3::ZERO,
            }
        };

        let finder_at = Vec3::new(-0.0179326, 0.1256525, -0.33);
        let finder_turn = Quat { x: 0.0, y: 0.0, z: 0.0749297, w: 0.9971888 }.normalized();
        let eye_at = Vec3::new(0.17417, -0.1243415, -0.43);
        let eye_turn = Quat { x: 0.0, y: 0.0, z: -0.8891106, w: 0.4576925 }.normalized();

        let mut dob_pose: Option<(Entity, Vec3, Quat)> = None;

        for &(entity, spot, item) in &gear {
            let highlight = highlight_for(entity);
            let is_mine = carry_pose.as_ref().is_some_and(|cp| cp.entity == entity);
            let target_joint = if is_mine {
                carry_pose.as_ref().unwrap().part
            } else if let Some((tube_e, _, _, _, tube_j)) = grabbed_info
                && entity == tube_e
            {
                tube_j
            } else if let Some((_, PART_BIG_TUB_8, tube_parent, grab_az, _)) = grabbed_info
                && entity == tube_parent
                && item.kind == PART_DOB_BASE
            {
                Joint { at: spot.at.narrow(), turn: Quat::around(Vec3::Y, -grab_az) }
            } else if item.state == STATE_LOOSE {
                let shown = session.shown(entity, now).unwrap_or(spot);
                Joint { at: shown.at.narrow(), turn: shown.turn }
            } else {
                Joint { at: spot.at.narrow(), turn: spot.turn }
            };
            if let Some(&(prev_state, prev_joint)) = self.last_state.get(&entity)
                && prev_state != item.state
            {
                let duration = if item.state == STATE_LOOSE { 0.09 } else { 0.22 };
                self.tweens.insert(entity, (prev_joint, 0.0, duration));
            }
            let base_joint = if let Some((start, elapsed, duration)) = self.tweens.get_mut(&entity) {
                *elapsed += dt;
                let t = (*elapsed / *duration).clamp(0.0, 1.0);
                let blended = start.blend(target_joint, smooth(t));
                if t >= 1.0 {
                    self.tweens.remove(&entity);
                }
                blended
            } else {
                target_joint
            };
            self.last_state.insert(entity, (item.state, base_joint));

            match item.kind {
                PART_DOB_BASE => {
                    let foot_turn = if item.state == STATE_FITTED { Quat::NONE } else { base_joint.turn };
                    if let Some(mesh) = self.parts.mesh("dobBase", 0.) {
                        scene.bodies.push(Body {
                            id: named("equipment", 3),
                            mesh,
                            at: base_joint.at - eye.at,
                            turn: foot_turn * IMPORT,
                            highlight,
                            ..Body::default()
                        });
                    }
                    if let Some(mesh) = self.parts.mesh("dobBase_ra", 0.) {
                        scene.bodies.push(Body {
                            id: named("equipment", 4),
                            mesh,
                            at: base_joint.at - eye.at,
                            turn: base_joint.turn * IMPORT,
                            highlight,
                            ..Body::default()
                        });
                    }
                }
                PART_BIG_TUB_8 => {
                    let at = if is_mine {
                        base_joint.at
                    } else {
                        base_joint.at + base_joint.turn.turn(-Vec3::Y * 0.118)
                    };
                    dob_pose = Some((entity, at, base_joint.turn));
                    if let Some(mesh) = self.parts.mesh("dob", 0.) {
                        scene.bodies.push(Body {
                            id: named("equipment", 0),
                            mesh,
                            at: at - eye.at,
                            turn: base_joint.turn * IMPORT,
                            highlight,
                            ..Body::default()
                        });
                    }
                    if items::cap_on(&item)
                        && let Some(mesh) = self.parts.mesh("dob_cap", 0.)
                    {
                        let cap_hl = match target.primary {
                            Some(WorldTarget::Item(ItemAction::ToggleCap(e))) if e == entity => AMBER,
                            _ => highlight,
                        };
                        scene.bodies.push(Body {
                            id: named("equipment", 6),
                            mesh,
                            at: at - eye.at,
                            turn: base_joint.turn * IMPORT,
                            highlight: cap_hl,
                            ..Body::default()
                        });
                    }
                }
                PART_FINDER_850 => {
                    let pose = if is_mine {
                        base_joint
                    } else if item.state == STATE_FITTED
                        && let Some((tube_e, PART_BIG_TUB_8, tube_j)) = attached_tube_bearing
                        && item.parent == tube_e
                    {
                        tube_j.child(finder_at, finder_turn)
                    } else if item.state == STATE_FITTED {
                        base_joint
                    } else {
                        Joint {
                            at: base_joint.at + base_joint.turn.turn(-Vec3::Y * 0.044),
                            turn: base_joint.turn,
                        }
                    };
                    if let Some(mesh) = self.parts.mesh("finder850", 0.) {
                        scene.bodies.push(Body {
                            id: named("equipment", 1),
                            mesh,
                            at: pose.at - eye.at,
                            turn: pose.turn * IMPORT,
                            highlight,
                            ..Body::default()
                        });
                    }
                }
                PART_EYEPIECE_32 | PART_EYEPIECE_9 => {
                    let is_9 = item.kind == PART_EYEPIECE_9;
                    let pose = if is_mine {
                        if is_9 {
                            Joint {
                                at: base_joint.at,
                                turn: (base_joint.turn * Quat::around(Vec3::Y, -1.1)).normalized(),
                            }
                        } else {
                            base_joint
                        }
                    } else if item.state == STATE_FITTED
                        && let Some((tube_e, tube_kind, tube_j)) = attached_tube_bearing
                        && item.parent == tube_e
                    {
                        let has_barlow = items::fitted_barlow(&session.world, tube_e).is_some();
                        let stack = if has_barlow { BARLOW_STACK_OFFSET } else { 0.0 };
                        let travel = (item.focus_mm - 25.0) * 0.001 + stack;
                        if tube_kind == PART_LARKSPUR_80 {
                            tube_j.child(LARKSPUR_SOCKET + Vec3::Y * travel, Quat::NONE)
                        } else {
                            tube_j.child(eye_at + eye_turn.up() * travel, eye_turn)
                        }
                    } else {
                        base_joint
                    };
                    if let Some(mesh) = self.parts.mesh(if is_9 { "e9" } else { "e32" }, 0.) {
                        scene.bodies.push(Body {
                            id: named("equipment", if is_9 { 5 } else { 2 }),
                            mesh,
                            at: pose.at - eye.at,
                            turn: pose.turn * IMPORT,
                            highlight,
                            ..Body::default()
                        });
                    }
                }
                PART_BARLOW_2X => {
                    let pose = if is_mine {
                        base_joint
                    } else if item.state == STATE_FITTED
                        && let Some((tube_e, tube_kind, tube_j)) = attached_tube_bearing
                        && item.parent == tube_e
                    {
                        let ep_focus = items::fitted_eyepiece(&session.world, tube_e)
                            .and_then(|e| session.world.get::<GearItem>(e))
                            .map_or(25.0, |g| g.focus_mm);
                        let travel = (ep_focus - 25.0) * 0.001;
                        if tube_kind == PART_LARKSPUR_80 {
                            tube_j.child(LARKSPUR_SOCKET + Vec3::Y * travel, Quat::NONE)
                        } else {
                            tube_j.child(eye_at + eye_turn.up() * travel, eye_turn)
                        }
                    } else if item.state == STATE_HOME {
                        Joint { at: base_joint.at + Vec3::Y * 0.009, turn: base_joint.turn }
                    } else {
                        base_joint
                    };
                    if let Some(mesh) = self.parts.mesh("barlow2x", 0.) {
                        scene.bodies.push(Body {
                            id: named("equipment", 7),
                            mesh,
                            at: pose.at - eye.at,
                            turn: pose.turn * IMPORT,
                            highlight,
                            ..Body::default()
                        });
                    }
                }
                PART_BAHTINOV => {
                    if let Some(mesh) = self.parts.mesh("bahtinov", 0.) {
                        let (at, turn) = if item.state == STATE_FITTED
                            && let Some((dob_e, dob_at, dob_turn)) = dob_pose
                            && item.parent == dob_e
                        {
                            (dob_at, dob_turn)
                        } else {
                            let flat = Quat::around(Vec3::X, FRAC_PI_2);
                            let mesh_turn = (base_joint.turn * flat).normalized();
                            let mesh_at = base_joint.at - mesh_turn.turn(Vec3::new(0.0, 0.118, -0.575));
                            (mesh_at, mesh_turn)
                        };
                        scene.bodies.push(Body {
                            id: named("equipment", 8),
                            mesh,
                            at: at - eye.at,
                            turn: turn * IMPORT,
                            highlight,
                            ..Body::default()
                        });
                    }
                }
                PART_TRIPOD | PART_EQ_HEAD | PART_CW5 | PART_LARKSPUR_80 => {
                    let (mesh_name, body_id) = match item.kind {
                        PART_TRIPOD => ("tripod", 9),
                        PART_EQ_HEAD => ("eq_head", 10),
                        PART_CW5 => ("cw5", 11),
                        _ => ("larkspur80", 12),
                    };
                    let pose = if is_mine || item.state != STATE_FITTED {
                        base_joint
                    } else {
                        match item.kind {
                            PART_TRIPOD => {
                                Joint { at: base_joint.at, turn: (eq_tilt * base_joint.turn).normalized() }
                            }
                            PART_EQ_HEAD => fitted_eq_head_vis
                                .filter(|(he, _)| *he == entity)
                                .map_or(base_joint, |(_, j)| j),
                            PART_CW5 => fitted_eq_head_vis.filter(|(he, _)| *he == item.parent).map_or(
                                base_joint,
                                |(_, head_j)| {
                                    let cw_local = items::eq_cross()
                                        + eq_ra_rot
                                            .turn(items::eq_cw5_offset_at(eq_cw_pos) - items::eq_cross());
                                    Joint {
                                        at: head_j.at + head_j.turn.turn(cw_local),
                                        turn: (head_j.turn * eq_ra_rot * items::eq_park_turn()).normalized(),
                                    }
                                },
                            ),
                            PART_LARKSPUR_80 => fitted_larkspur_vis
                                .filter(|(le, _, _)| *le == entity)
                                .map_or(base_joint, |(_, _, j)| j),
                            _ => base_joint,
                        }
                    };
                    // `eq_models.py` pre-inverts X and Z before glTF export, so meshes
                    // in `eq_gear.pack` are already in engine world orientation (no IMPORT).
                    if let Some(mesh) = self.eq_parts.mesh(mesh_name, 0.) {
                        scene.bodies.push(Body {
                            id: named("equipment", body_id),
                            mesh,
                            at: pose.at - eye.at,
                            turn: pose.turn,
                            highlight,
                            ..Body::default()
                        });
                    }
                }
                _ => {}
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
        let (pose, root) = if let Some(cp) = carry_pose {
            let Some(pose) = play(cp.clip.name, cp.seconds, true) else { return };
            let root =
                cp.hands.child(cp.clip.registration(cp.key, &pose, |name| data.bone(name)), Quat::NONE);
            (pose, root)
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

    #[cfg(test)]
    #[allow(dead_code)]
    pub fn draw(
        &mut self,
        session: &Session<Telescope>,
        now: f64,
        dt: f32,
        scene: &mut Scene,
        rig: Rig,
        target: Option<telescope_shared::Action>,
    ) {
        use das_movement::{Legs, eyes};
        use telescope_shared::Action;
        let eye = Joint { at: scene.eye.at.narrow(), turn: scene.eye.turn };
        let walker = session.world.get_or_default::<Walker>(session.me);
        self.walking += ((walker.velocity.length() / 2.).min(1.) - self.walking) * (dt * 12.).min(1.);
        self.carry_time = if matches!(rig.phase, CARRY | OFFER) {
            (self.carry_time + dt) % (CLIPS[4 * rig.fitted as usize + 2].end() / 60.)
        } else {
            0.
        };
        if rig.phase != CARRY || rig.carrier != session.me {
            self.carry = CarryMotion::default();
        }
        let mut parts = rig.resting();
        let mut action = None;
        if rig.phase >= LIFT {
            let viewer = rig.carrier == session.me;
            let view = if viewer && rig.phase == CARRY {
                self.carry.update(eye, walker, rig.fitted == 0, dt)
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
                let highlight = match target {
                    Some(Action::Lift) if i == rig.fitted as usize => Vec3::new(1.0, 0.86, 0.52),
                    Some(Action::Fit)
                        if (rig.fitted == 0 && (i == 3 || i == 4)) || (rig.fitted > 0 && i == 0) =>
                    {
                        Vec3::new(1.0, 0.86, 0.52)
                    }
                    Some(Action::Observe) if i <= 2 => Vec3::new(0.62, 0.82, 1.0),
                    _ => Vec3::ZERO,
                };
                scene.bodies.push(Body {
                    id: named("equipment", i as u64),
                    mesh,
                    at: part.at - eye.at,
                    turn: part.turn * IMPORT,
                    highlight,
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
            let Some(mut pose) = play(g.clip.name, g.seconds, false) else { return };
            if g.idle > 0.
                && let Some(idle) = play("idle", now as f32, true)
            {
                pose.blend(&idle, g.idle);
            }
            let root = g.root(&pose, |name| data.bone(name));
            (pose, root)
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
    use das_asset::{Arriving, POINT_BYTES, Part};

    // Evaluate the actual weights used by shape.wgsl, including the twist
    // joints. Matching wrist anchors alone also passes a palms-down pose.
    fn skinned<'a>(
        points: &'a [u8],
        skeleton: &'a Skeleton,
        pose: &'a Pose,
    ) -> impl Iterator<Item = Vec3> + 'a {
        points.as_chunks::<POINT_BYTES>().0.iter().map(|vertex| {
            let read = |i| f32::from_le_bytes(vertex[i..i + 4].try_into().unwrap());
            let rest = Vec3::new(read(0), read(4), read(8));
            let mut skin = Vec3::ZERO;
            for i in 0..4 {
                let weight = vertex[36 + i];
                if weight > 0 {
                    let bone = usize::from(vertex[32 + i]);
                    skin += pose.point(skeleton, bone, rest) * (f32::from(weight) / 255.);
                }
            }
            IMPORT.turn(skin)
        })
    }

    fn support(points: &[u8], skeleton: &Skeleton, pose: &Pose, tube: Joint) -> [f32; 2] {
        let mut nearest = [f32::INFINITY; 2];
        for point in skinned(points, skeleton, pose) {
            let p = tube.turn.inverse().turn(point - tube.at);
            // Only count support under the lower arc, on opposite sides of
            // the bearings. The blue tube is 236 mm in diameter.
            if (0.085..0.38).contains(&p.z.abs()) && p.y < 0.04 {
                let side = usize::from(p.z > 0.);
                let r = Vec3::new(p.x, p.y - 0.118, 0.).length();
                nearest[side] = nearest[side].min(r - 0.118);
            }
        }
        nearest
    }

    fn arms() -> Vec<Part> {
        use std::io::Read;
        let mut file = Vec::new();
        flate2::read::GzDecoder::new(&include_bytes!("../assets/arms.pack")[..])
            .read_to_end(&mut file)
            .unwrap();
        Arriving::default().more(&file).unwrap()
    }

    #[test]
    fn the_arms_clear_the_main_tube_when_fitting_the_optics() {
        use telescope_shared::BEARING;
        let parts = arms();
        let bones = parts
            .iter()
            .find_map(|p| match p {
                Part::Bones { bones, .. } => Some(bones),
                _ => None,
            })
            .unwrap();
        let points = parts
            .iter()
            .find_map(|p| match p {
                Part::Level { level: 0, mesh, .. } => Some(&mesh.points),
                _ => None,
            })
            .unwrap();
        let skeleton = Skeleton::of(bones);
        let mut worst = 1.0_f32;
        for fitted in [1, 2] {
            let rig = Rig { fitted, phase: FIT, ..Rig::default() };
            let side = if fitted == 1 { Vec3::X } else { -Vec3::X };
            let (approach, _, _) = rig.stance(BEARING + side);
            let (feet, _, _) = rig.stance(approach);
            let (_, facing, pitch) = rig.stance(feet);
            assert!(feet.distance(rig.stance(feet).0) < 0.001);
            let eye = Joint {
                at: feet.along_plane(Vec3::Y) + Vec3::Y * 1.685,
                turn: Quat::facing(facing, Vec3::Y) * Quat::around(Vec3::X, pitch),
            };
            let tube = rig.assembled()[0];
            let mut gap = 1.0_f32;
            let mut closest = 1.0_f32;
            for at in 0..=rig.duration() {
                let g = gesture(eye, rig, at as f32, 0.);
                let take = parts
                    .iter()
                    .find_map(|p| match p {
                        Part::Take { take, .. } if take.name == g.clip.name => Some(take),
                        _ => None,
                    })
                    .unwrap();
                let pose = Pose::of_take(&skeleton, take, RATE * g.seconds);
                let root = g.root(&pose, |name| bones.iter().position(|b| b.name == name));
                let mut nearest = 1.0_f32;
                let mut shell = 1.0_f32;
                for p in skinned(points, &skeleton, &pose) {
                    let vertex = root.at + root.turn.turn(p);
                    let pos = g.part.turn.inverse().turn(vertex - g.part.at);
                    // Finite cylinders around the optical barrels. This leaves
                    // the shoe, thumbscrews and focuser out of the test.
                    let edge = if fitted == 1 {
                        (Vec3::new(pos.x, pos.y - 0.073, 0.).length() - 0.027).max(pos.z.abs() - 0.112)
                    } else {
                        (Vec3::new(pos.x, 0., pos.z).length() - 0.0197)
                            .max(pos.y - 0.058)
                            .max(-0.0265 - pos.y)
                    };
                    shell = shell.min(edge);
                    let local = tube.turn.inverse().turn(vertex - BEARING);
                    if local.z.abs() < 0.58 {
                        nearest = nearest.min(local.along_plane(Vec3::Z).length() - 0.118);
                    }
                }
                if at == rig.timing().seat {
                    assert!(shell.abs() < 0.004, "{} hand off the optic by {shell} m", g.clip.name);
                }
                closest = closest.min(shell);
                gap = gap.min(nearest);
            }
            println!("part {fitted}, tube clearance {gap:.5} m, barrel clearance {closest:.5} m");
            assert!(closest >= -0.003, "check the palm path around the optic, gap {closest} m");
            worst = worst.min(gap);
        }
        assert!(worst >= 0., "hands enter the tube by {} m", -worst);
    }

    #[test]
    fn load_lags_turns_and_settles_without_slipping_in_the_hands() {
        let parts = arms();
        let bones = parts
            .iter()
            .find_map(|part| match part {
                Part::Bones { bones, .. } => Some(bones),
                _ => None,
            })
            .unwrap();
        let skeleton = Skeleton::of(bones);
        for fitted in 0..3 {
            let rig = Rig { fitted, phase: CARRY, ..Rig::default() };
            let clip = &CLIPS[4 * fitted as usize + 2];
            let take = parts
                .iter()
                .find_map(|part| match part {
                    Part::Take { take, .. } if take.name == clip.name => Some(take),
                    _ => None,
                })
                .unwrap();
            let bone = |name: &str| bones.iter().position(|b| b.name == name);
            let mut motion = CarryMotion::default();
            let mut eye = Joint { at: Vec3::new(9., 1.65, -1.), ..Joint::default() };
            let mut peak = 0_f32;
            let mut worst = 0_f32;
            let mut lag = 0_f32;
            for frame in 0..180 {
                let t = frame as f32 / 60.;
                eye.turn = Quat::around(Vec3::Y, t.min(2.)) * Quat::around(Vec3::X, -0.3);
                let velocity = if frame < 120 { -Vec3::Z * 2. } else { Vec3::ZERO };
                let view =
                    motion.update(eye, Walker { velocity, ..Walker::default() }, fitted == 0, 1. / 60.);
                let seconds = t % (clip.end() / 60.);
                let g = gesture(view, rig, 0., seconds);
                let pose = Pose::of_take(&skeleton, take, RATE * g.seconds);
                let root = g.root(&pose, bone);
                for (name, wrist) in [("RHand", Some(clip.right)), ("LHand", clip.left)] {
                    let Some(wrist) = wrist else { continue };
                    let hand = root.at + root.turn.turn(IMPORT.turn(pose.at[bone(name).unwrap()]));
                    let load = g.part.at + g.part.turn.turn(Vec3::from_array(wrist));
                    worst = worst.max(hand.distance(load));
                }
                peak = peak.max(view.at.distance(eye.at));
                lag = lag.max(-motion.yaw);
            }
            println!(
                "part {fitted} peak shift {:.3} mm, lag {:.3} degrees, grip drift {:.6} mm",
                peak * 1000.,
                lag.to_degrees(),
                worst * 1000.
            );
            assert!(worst < 0.000021);
            assert!(motion.shift.length() < 1e-6 && motion.yaw.abs() < 1e-6);
            if fitted == 0 {
                assert!(peak > 0.007 && lag > 0.013);
            } else {
                assert!(peak > 0.002 && peak < 0.007 && lag > 0.004 && lag < 0.006);
            }
        }
    }

    #[test]
    fn no_joint_flips_between_consecutive_frames() {
        let parts = arms();
        let bones = parts
            .iter()
            .find_map(|p| match p {
                Part::Bones { bones, .. } => Some(bones),
                _ => None,
            })
            .unwrap();
        let skeleton = Skeleton::of(bones);
        let mut count = 0;
        let mut worst = (0., "", "", 0);
        for part in &parts {
            let Part::Take { take, .. } = part else { continue };
            count += 1;
            let mut previous = Pose::of_take(&skeleton, take, 0.);
            for frame in 1..=(take.seconds() * 60. / RATE).round() as u32 {
                let pose = Pose::of_take(&skeleton, take, RATE * frame as f32 / 60.);
                for (i, bone) in bones.iter().enumerate() {
                    let degrees = previous.turn[i].angle_to(pose.turn[i]).to_degrees();
                    if degrees > worst.0 {
                        worst = (degrees, take.name.as_str(), bone.name.as_str(), frame);
                    }
                }
                previous = pose;
            }
        }
        assert_eq!(count, 14);
        println!("largest joint step in degrees {worst:?}");
        // Even the fastest part of a reach is far below a quarter turn
        // in one frame. A discontinuity on a twist bone can leave the
        // wrist anchor in exactly the right place.
        assert!(worst.0 < 20., "check the source twist curves at {worst:?}");
    }

    #[test]
    fn the_imported_wrists_meet_the_authored_grips() {
        let parts = arms();
        let bones = parts
            .iter()
            .find_map(|p| match p {
                Part::Bones { bones, .. } => Some(bones),
                _ => None,
            })
            .unwrap();
        assert_eq!(bones.len(), 42);
        let skeleton = Skeleton::of(bones);
        let skin = parts
            .iter()
            .find_map(|p| match p {
                Part::Level { level: 0, mesh, .. } => Some(&mesh.points),
                _ => None,
            })
            .unwrap();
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
            let shift = clip.registration(joint, &pose, |name| bones.iter().position(|b| b.name == name));
            let check = |hand: &str, wrist: Vec3| {
                let n = bones.iter().position(|b| b.name == hand).unwrap();
                let actual = IMPORT.turn(pose.at[n]);
                let expected = joint.at + joint.turn.turn(wrist);
                let gap = actual.distance(expected);
                let registered = (actual + shift).distance(expected);
                println!(
                    "{name} {hand} off by {:.6} mm, registered {:.6} mm",
                    gap * 1000.,
                    registered * 1000.
                );
                assert!(registered < 0.000021, "{name} {hand} misses its grip by {registered} m");
                gap
            };
            // Prop-local contact frames from the independent actions.json wrist data.
            if let Some(left) = clip.left {
                worst = worst.max(check("LHand", Vec3::from_array(left)));
            }
            worst = worst.max(check("RHand", Vec3::from_array(clip.right)));
            if name.ends_with(".dob") {
                assert!(clip.left.is_some());
                for key in clip.keys {
                    let holding = match name {
                        "reach.dob" => key[0] >= frame,
                        "put.dob" => key[0] <= frame,
                        _ => true,
                    };
                    if holding {
                        let pose = Pose::of_take(&skeleton, take, RATE * key[0] / 60.);
                        let joint = sample(clip.keys, key[0]);
                        let shift =
                            clip.registration(joint, &pose, |name| bones.iter().position(|b| b.name == name));
                        let gaps = support(skin, &skeleton, &pose, Joint { at: joint.at - shift, ..joint });
                        println!("{name} frame {} clearance {gaps:?}", key[0]);
                        assert!(
                            gaps.iter().all(|gap| (-0.005..0.005).contains(gap)),
                            "{name} at {} needs two hands under the tube, gaps {gaps:?} m",
                            key[0]
                        );
                    }
                }
            }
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
        let time = rig.timing();
        let eye = Joint {
            at: Vec3::new(9.61, 1.695, TUBE.z),
            turn: Quat::around(Vec3::Y, -90. * DEG) * Quat::around(Vec3::X, -0.41),
        };
        for tick in 0..=time.take {
            let part = gesture(eye, rig, (time.reach + tick) as f32, 0.).part;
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
            let mut clearance = f32::INFINITY;
            for pitch in -89..=89 {
                let eye = Joint { at: Vec3::Y * 1.65, turn: Quat::around(Vec3::X, pitch as f32 * DEG) };
                for key in CLIPS[4 * i + 2].keys {
                    let part = gesture(eye, rig, 0., key[0] / 60.).part;
                    for corner in 0..8 {
                        let pick = |bit, l, h| if corner & bit == 0 { l } else { h };
                        let p = Vec3::new(pick(1, lo.x, hi.x), pick(2, lo.y, hi.y), pick(4, lo.z, hi.z));
                        let pos = part.at + part.turn.turn(IMPORT.turn(p));
                        clearance = clearance
                            .min(radius - pos.along_plane(Vec3::Y).length())
                            .min(pos.y - low)
                            .min(high - pos.y);
                        assert!(
                            pos.along_plane(Vec3::Y).length() < radius && (low..high).contains(&pos.y),
                            "{} at {pitch}° escapes at {pos:?}",
                            NAMES[i]
                        );
                    }
                }
            }
            // Any yaw and clamped pitch, plus the full 9 mm sway and 6 mm
            // velocity offset in the same direction (vertical dip is smaller).
            println!("{} minimum spare clearance {:.3} mm", NAMES[i], clearance * 1000.);
            assert!(clearance > 0.015);
        }
    }

    #[test]
    fn each_part_finishes_its_stroke_along_the_attachment_axis() {
        for i in 0..3 {
            let rig = Rig { phase: FIT, fitted: i as u32, ..Rig::default() };
            let contact = rig.timing().seat as f32;
            let socket = rig.assembled()[i];
            let up = if i == 0 { Vec3::Y } else { socket.turn.up() };
            let at = |frame| gesture(Joint::default(), rig, frame, 0.).part;
            let gap = at(contact * 0.75).at - socket.at;
            assert!(gap.dot(up) > 0. && gap.along_plane(up).length() < 1e-6);
            for frame in [contact, contact * 1.5, rig.duration() as f32] {
                assert!(at(frame).at.distance(socket.at) < 1e-6);
                assert!(at(frame).turn.forward().distance(socket.turn.forward()) < 1e-6);
            }
        }
    }
}
