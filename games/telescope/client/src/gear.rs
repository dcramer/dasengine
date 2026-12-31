//! Skin and props use one sample time. Move the entire authored pose into the working frame.
use crate::grips::CLIPS;
use das_client::{Models, Session};
use das_entity::Entity;
use das_math::{Quat, Vec3, asin, atan2, cos, exp, sin};
use das_motion::{Player, Pose, Rig as Skeleton};
use das_movement::{Legs, Walker};
use das_physics::{What, layer};
use das_place::Spot;
use das_render::{
    Body, Item, Light, Mesh, MeshId, MeshPoint, Moving, Pack, Packed, Puff, PuffKind, Scene, bone, named,
};
use std::collections::BTreeMap;
use std::f32::consts::{FRAC_PI_2, PI, TAU};
use telescope_shared::{
    CROUCH_EYES, STAND_EYES, TargetInfo, Telescope, WorldTarget, eq_sim,
    fasteners::{self, FastenerId},
    gear::{IMPORT, Joint},
    house_state::{HouseLights, LIGHT_BED},
    items::{
        self, ALTAZ_SADDLE_SEAT_LOCAL, BARLOW_STACK_OFFSET, BURROW_FINDER850_AT, BURROW_RED_DOT_AT,
        BURROW_VISUAL_BACK, DOB_EYE_AT, DOB_EYE_TURN, DOB_FINDER_AT, DOB_FINDER_TURN, GearItem, ItemAction,
        LARKSPUR_FINDER_TURN, LARKSPUR_FINDER850_AT, LARKSPUR_RED_DOT_AT, LARKSPUR_VISUAL_BACK,
        LASER_COLLIMATOR_TARGET_CENTER, MERIDIAN_FINDER850_AT, MERIDIAN_RED_DOT_AT, MERIDIAN_VISUAL_BACK,
        PART_ALTAZ_HEAD, PART_BAHTINOV, PART_BARLOW_2X, PART_BIG_TUB_8, PART_BURROW_127, PART_CMOS_CAMERA,
        PART_CW5, PART_CW5_2, PART_CW15, PART_CW25, PART_DOB_BASE, PART_EQ_HEAD, PART_EYEPIECE_6,
        PART_EYEPIECE_9, PART_EYEPIECE_13, PART_EYEPIECE_20, PART_EYEPIECE_32, PART_EYEPIECE_40,
        PART_FILTER_MOON, PART_FILTER_UHC, PART_FINDER_850, PART_HAND_PAD, PART_HARMONIC_HEAD,
        PART_LARKSPUR_80, PART_MERIDIAN_8, PART_RED_DOT, PART_STAR_DIAGONAL, PART_TRIPOD,
        SHED_WORKBENCH_LASER, STAR_DIAGONAL_EYEPIECE_SEAT, STATE_CARRIED, STATE_FITTED, STATE_HOME,
        STATE_LOOSE, VIXEN_RAIL_OFFSET_Y,
    },
    repair_sim::CradleState,
    sky::DEG,
    tools::{self, FieldTools, HEADLAMP_RED, HEADLAMP_WHITE},
    tools_compass_held, tools_compass_owned, tools_flashlight, tools_flashlight_owned,
};
#[cfg(test)]
use telescope_shared::{Rig, gear::NAMES, handling::*};

pub struct Gear {
    parts: Pack,
    eq_parts: Pack,
    accessories: Pack,
    fasteners: Pack,
    workshop: Pack,
    burrow: Pack,
    observatory_gear: Pack,
    harmonic: Pack,
    body: Pack,
    body_rig: Option<Skeleton>,
    players: BTreeMap<Entity, Player>,
    arms: Pack,
    skeleton: Option<Skeleton>,
    walking: f32,
    carry_time: f32,
    carry: CarryMotion,
    wrist_arc: Option<(u32, [Quat; 2])>,
    transfers: BTreeMap<Entity, Transfer>,
    cap: CapMotion,
    customer_cap: CapMotion,
    watch: Watch,
    torch_lift: f32,
    compass_lift: f32,
    compass_auto_raise: bool,
    compass_needle_yaw: f32,
    compass_needle_vel: f32,
    compass_needle_init: bool,
    dresser_glass: Option<MeshId>,
    lens: Option<MeshId>,
    sleeve: Option<MeshId>,
    shoulders: [Option<Quat>; 2],
    focus_mm: f32,
    focus_set: bool,
    rack_mm: [Option<f32>; 2],
    smooth_eq: Option<(f32, f32)>,
    mounts: MountSmoother,
}

const NEUTRAL_MM: f32 = 24.;
const CRIMSON: Vec3 = Vec3::new(1., 0.05, 0.02);

fn wrap_rad(d: f32) -> f32 {
    (d + PI).rem_euclid(TAU) - PI
}

fn wrap_deg(d: f32) -> f32 {
    (d + 180.0).rem_euclid(360.0) - 180.0
}

/// Centered snapshot-velocity extrapolator for a single replicated mount axis between 20 Hz
/// server snapshots. Separates the slowly-filtered server snapshot cadence (`avg_snap_dt`,
/// ~50 ms) from the per-snapshot displacement (`snap_delta`), advances continuously at `vel * dt`
/// plus a bounded smooth phase correction toward the lagged server trajectory, and settles
/// cleanly onto `target` with strictly zero overshoot when stopped.
#[derive(Default, Clone, Copy)]
struct SmoothAxis {
    initialized: bool,
    shown: f32,
    last_server_target: f32,
    server_vel: f32,
    stall_s: f32,
    avg_snap_dt: f32,
    motion_sign: f32,
}

impl SmoothAxis {
    /// Default 20 Hz (3-tick) server snapshot period in seconds.
    const DEFAULT_SNAP_DT: f32 = 0.050;
    /// Causal phase lag (`55 ms` = one `50 ms` server snapshot + `5 ms` jitter margin) so
    /// steady-state motion tracks continuously without ever clamping ahead of `target`, while
    /// stopping settles directly onto `target` with strictly zero overshoot.
    const PHASE_LAG_S: f32 = 0.055;

    fn reset(&mut self) {
        *self = Self::default();
    }

    fn snap(&mut self, value: f32) -> f32 {
        self.initialized = true;
        self.shown = value;
        self.last_server_target = value;
        self.server_vel = 0.0;
        self.stall_s = 0.0;
        self.avg_snap_dt = Self::DEFAULT_SNAP_DT;
        self.motion_sign = 0.0;
        value
    }

    fn update_linear(&mut self, target: f32, dt: f32, max_snap: f32) -> f32 {
        self.update_inner(target, dt, max_snap, |a, b| a - b, |v| v)
    }

    fn update_rad(&mut self, target: f32, dt: f32, max_snap: f32) -> f32 {
        self.update_inner(target, dt, max_snap, |a, b| wrap_rad(a - b), |v| v.rem_euclid(TAU))
    }

    fn update_signed_rad(&mut self, target: f32, dt: f32, max_snap: f32) -> f32 {
        self.update_inner(target, dt, max_snap, |a, b| wrap_rad(a - b), wrap_rad)
    }

    fn update_deg(&mut self, target: f32, dt: f32, max_snap: f32) -> f32 {
        self.update_inner(target, dt, max_snap, |a, b| wrap_deg(a - b), wrap_deg)
    }

    fn update_inner(
        &mut self,
        target: f32,
        dt: f32,
        max_snap: f32,
        diff_fn: impl Fn(f32, f32) -> f32,
        norm_fn: impl Fn(f32) -> f32,
    ) -> f32 {
        if !self.initialized || dt <= 0.0 || dt >= 0.15 || diff_fn(target, self.shown).abs() > max_snap {
            return self.snap(target);
        }
        let elapsed_since_change = (self.stall_s + dt).min(1.0);
        let snap_delta = diff_fn(target, self.last_server_target);
        if snap_delta.abs() > 1e-7 {
            let reversed = self.server_vel != 0.0 && snap_delta * self.server_vel < 0.0;
            let waking = elapsed_since_change > 0.12 || self.server_vel == 0.0;
            if waking {
                self.avg_snap_dt = Self::DEFAULT_SNAP_DT;
            } else {
                let measured = elapsed_since_change.clamp(0.015, 0.12);
                self.avg_snap_dt =
                    (self.avg_snap_dt + (measured - self.avg_snap_dt) * 0.10).clamp(0.030, 0.100);
            }
            let raw_vel = snap_delta / self.avg_snap_dt.max(0.015);
            if waking || reversed {
                self.server_vel = raw_vel;
            } else {
                self.server_vel += (raw_vel - self.server_vel) * 0.45;
            }
            self.motion_sign = snap_delta.signum();
            self.last_server_target = target;
            self.stall_s = 0.0;
        } else {
            self.stall_s = elapsed_since_change;
            if self.stall_s > 0.075 {
                self.server_vel *= exp(-dt * 28.0);
                if self.server_vel.abs() < 1e-6 {
                    self.server_vel = 0.0;
                }
            }
        }

        let rem = diff_fn(target, self.shown);
        if self.stall_s > 0.075 {
            if rem.abs() < 1e-6 {
                self.shown = target;
                return self.shown;
            }
            let ease = 1.0 - exp(-dt * 24.0);
            let mut move_step = rem * ease;
            if self.server_vel != 0.0 && self.server_vel * rem > 0.0 {
                let coast = self.server_vel * dt;
                if coast.abs() > move_step.abs() {
                    move_step = coast;
                }
            }
            if move_step.abs() > rem.abs() {
                move_step = rem;
            }
            self.shown = norm_fn(self.shown + move_step);
            return self.shown;
        }

        let step = self.server_vel * dt;
        let phase_err = rem + self.server_vel * (self.stall_s - Self::PHASE_LAG_S) - step;
        let alpha = 1.0 - exp(-dt * 2.5);
        let max_corr = step.abs() * 0.10 + 1e-4;
        let corr = (phase_err * alpha).clamp(-max_corr, max_corr);
        let mut move_step = step + corr;

        if self.motion_sign != 0.0 {
            let signed_rem = rem * self.motion_sign;
            let signed_move = move_step * self.motion_sign;
            if signed_rem <= 0.0 {
                move_step = rem * (1.0 - exp(-dt * 24.0));
            } else if signed_move > signed_rem {
                move_step = rem;
            } else if signed_move < 0.0 {
                move_step = 0.0;
            }
        }

        self.shown = norm_fn(self.shown + move_step);
        self.shown
    }
}

#[derive(Default)]
struct MountSmoother {
    eq_ra: SmoothAxis,
    eq_dec: SmoothAxis,
    eq_cw_pos: SmoothAxis,
    eq_level_x: SmoothAxis,
    eq_level_z: SmoothAxis,
    eq_dec_slide: SmoothAxis,
    eq_az_deg: SmoothAxis,
    eq_lat_deg: SmoothAxis,
    dob_az: SmoothAxis,
    dob_alt: SmoothAxis,
    altaz_az: SmoothAxis,
    altaz_alt: SmoothAxis,
}

impl MountSmoother {
    fn reset_eq_all(&mut self) {
        self.eq_ra.reset();
        self.eq_dec.reset();
        self.eq_cw_pos.reset();
        self.eq_level_x.reset();
        self.eq_level_z.reset();
        self.eq_dec_slide.reset();
        self.eq_az_deg.reset();
        self.eq_lat_deg.reset();
    }

    fn reset_eq_head(&mut self) {
        self.eq_ra.reset();
        self.eq_dec.reset();
        self.eq_cw_pos.reset();
        self.eq_dec_slide.reset();
        self.eq_az_deg.reset();
        self.eq_lat_deg.reset();
    }

    fn reset_dob(&mut self) {
        self.dob_az.reset();
        self.dob_alt.reset();
    }

    fn reset_altaz(&mut self) {
        self.altaz_az.reset();
        self.altaz_alt.reset();
    }
}

impl Default for Gear {
    fn default() -> Self {
        Self {
            parts: Pack::default(),
            eq_parts: Pack::default(),
            accessories: Pack::default(),
            fasteners: Pack::default(),
            workshop: Pack::default(),
            burrow: Pack::default(),
            observatory_gear: Pack::default(),
            harmonic: Pack::default(),
            body: Pack::default(),
            body_rig: None,
            players: BTreeMap::new(),
            arms: Pack::default(),
            skeleton: None,
            walking: 0.,
            carry_time: 0.,
            carry: CarryMotion::default(),
            wrist_arc: None,
            transfers: BTreeMap::new(),
            cap: CapMotion::default(),
            customer_cap: CapMotion::default(),
            watch: Watch::default(),
            torch_lift: 0.,
            compass_lift: 0.,
            compass_auto_raise: false,
            compass_needle_yaw: 0.,
            compass_needle_vel: 0.,
            compass_needle_init: false,
            dresser_glass: None,
            lens: None,
            sleeve: None,
            shoulders: [None; 2],
            focus_mm: NEUTRAL_MM,
            focus_set: false,
            rack_mm: [None; 2],
            smooth_eq: None,
            mounts: MountSmoother::default(),
        }
    }
}

#[cfg(test)]
const AFTER_TRANSFER: f32 = 0.60;
// The remaining time lets fingertips clear the load on either end.
const TRAVEL: f32 = 0.78;
// Extra travel beyond the recorded hold. The shoulder takes part of it,
// leaving the rest to the rigid arm solver.
const SHORT_REACH: f32 = 0.060;
const PROTRACTION: f32 = 0.076;
const RELEASE_TIME: f32 = 0.26;
const LIFT_CLEARANCE: f32 = 0.065;
const LIFT_TIME: f32 = 0.061;
// Give the seated fingers at least one full 60 Hz frame on the support.
const PRELOAD: f32 = 0.020;
const MOUNT_REACH: f32 = 0.425;
const HEAVY_GRIP: f32 = 0.64;
const EXTRA_WRIST_TIME: f32 = 0.035;
const TOOL_TIME: f32 = 0.22;
const CAP_REACH: f32 = 0.12;
const CAP_SEAT: f32 = CAP_REACH + 0.26;
const MOUTH: Vec3 = Vec3::new(0., 0.118, -0.580);
const AMBER: Vec3 = Vec3::new(1.0, 0.86, 0.52);
const BLUE: Vec3 = Vec3::new(0.62, 0.82, 1.0);
const CYAN: Vec3 = Vec3::new(0.28, 0.94, 1.0);

fn fastener_mesh_name(id: FastenerId) -> &'static str {
    match id {
        FastenerId::PierBoltFL
        | FastenerId::PierBoltFR
        | FastenerId::PierBoltRL
        | FastenerId::PierBoltRR
        | FastenerId::AltAzPierBolt => "pier_bolt",
        FastenerId::SaddleFront | FastenerId::SaddleRear | FastenerId::AltAzSaddleKnob => "saddle_knob",
        FastenerId::ClutchRa | FastenerId::ClutchDec | FastenerId::AltAzTensionKnob => "clutch_knob",
        FastenerId::CwLock => "cw_knob",
        FastenerId::DobFocuserLock | FastenerId::LarkFocuserLock => "focuser_screw",
    }
}

// A transfer belongs to the equipment entity. The grip and all child
// pivots are evaluated *after* its one world-space trajectory.
#[derive(Default)]
struct Transfer {
    state: Option<(u32, Entity, Entity)>,
    world: Joint,
    start: Joint,
    joints: [Quat; 3],
    from_joints: [Quat; 3],
    progress: f32,
    duration: f32,
    releasing: bool,
    initial_lift: f32,
    support: Joint,
    pickup: Option<Pickup>,
    from_rocker: bool,
    reach_view: Option<Joint>,
    lock_view: Option<Joint>,
    leave: f32,
    lowering: Option<Lowering>,
    grasp: Grasp,
}

// Both hands travel with the housing until it bears on the surface.
// Budget the turn at the outside wrist as well as the vertical stroke.
#[derive(Clone, Copy)]
struct Lowering {
    plant: f32,
    release: Option<Joint>,
    seconds: f32,
}

impl Lowering {
    fn new(kind: u32, start: Joint, end: Joint) -> Self {
        let pivot = transfer_pivot(kind);
        let distance = start.child(pivot, Quat::NONE).at.distance(end.child(pivot, Quat::NONE).at);
        let turn = start.turn.angle_to(end.turn);
        let radius = [false, true]
            .into_iter()
            .filter(|&left| !left || two_hands(kind))
            .map(|left| pivot.distance(crate::grips::contact(kind, left).frame().0))
            .fold(0_f32, f32::max);
        let plant =
            (0.50 * distance + 0.44 * radius * turn).max(0.40) + if kind == PART_TRIPOD { 0.12 } else { 0. };
        // A landing on the opposite flank would wind both arms
        // backwards. Guide it over the footprint, part the gloves,
        // then finish squaring the long axis in the last few cm.
        let release = if matches!(kind, PART_BIG_TUB_8 | PART_TRIPOD) && turn > 2.35 {
            let mut pose = end;
            pose.at.y += (start.at.y - end.at.y).clamp(0., 0.06);
            pose.turn =
                start.turn.blend(end.turn, if kind == PART_TRIPOD { 1.82 / turn } else { 1.18 / turn });
            Some(pose)
        } else {
            None
        };
        Self { plant, release, seconds: plant * 2.2 + 0.21 }
    }

    fn sample(self, start: Joint, end: Joint, kind: u32, progress: f32) -> Joint {
        if progress >= 1. {
            return end;
        }
        let elapsed = progress * self.seconds;
        let t = elapsed / self.plant;
        let end = if let Some(release) = self.release {
            if t >= 1. {
                let opened = elapsed - self.plant;
                let remaining = self.seconds - self.plant;
                let clear = (remaining * 0.45).min(0.61);
                let mut pose = release.blend(end, smooth((opened - clear) / (remaining - clear).min(0.46)));
                pose.at.y = release.at.y + (end.at.y - release.at.y) * smooth(opened / remaining.min(0.65));
                return pose;
            }
            release
        } else {
            end
        };
        if t >= 1. {
            return end;
        }
        if t <= 0. {
            return start;
        }
        let pivot = transfer_pivot(kind);
        let mut pose =
            start.child(pivot, Quat::NONE).blend(end.child(pivot, Quat::NONE), ramped_travel(t, 0.18));
        // Square up before touchdown so the low edge never digs in.
        let rotate = ramped_travel(t / 0.92, 0.14);
        pose.turn = start.turn.blend(end.turn, rotate);
        pose.child(-pivot, Quat::NONE)
    }
}

// A loaded wrist and the load cannot cover different distances. Budget
// both halves in metres, including the longer arc of the outside hand.
#[derive(Clone, Copy)]
struct Pickup {
    grasp: Grasp,
    carry: Joint,
    reach: f32,
    clearance: f32,
    rise: f32,
    seconds: f32,
    elapsed: f32,
    retrace: Option<f32>,
    from_rocker: bool,
}

// Pick the grip once at the support. Keep it through the hold and
// release, even when the player turns or interrupts the lift.
const HALF_TURN: Quat = Quat { x: 0., y: 1., z: 0., w: 0. };

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum Grasp {
    #[default]
    Front,
    Cradle {
        rear: bool,
        lower_left: bool,
        steep: bool,
        at_mouth: bool,
    },
    Rear,
}

impl Grasp {
    fn reversed(self) -> bool {
        matches!(self, Self::Rear | Self::Cradle { rear: true, .. })
    }

    fn supports(self, left: bool) -> bool {
        matches!(self, Self::Cradle { lower_left, .. } if lower_left == left)
    }

    fn steep(self) -> bool {
        matches!(self, Self::Cradle { steep: true, .. })
    }

    fn steep_rear(self) -> bool {
        matches!(self, Self::Cradle { rear: true, steep: true, .. })
    }

    fn at_mouth(self) -> bool {
        matches!(self, Self::Cradle { at_mouth: true, .. })
    }

    fn pinch(self) -> f32 {
        // The wider flank grips need another three ticks to close.
        if self == Self::Front { 0.085 } else { 0.135 }
    }

    // A half turn around local Y leaves all four transfer pivots fixed.
    // The same transform takes the load back to the hand rig's frame.
    fn frame(self, mut pose: Joint) -> Joint {
        if self.reversed() {
            pose.turn = pose.turn * HALF_TURN;
        }
        pose
    }

    // Wrist seats in the grip frame, measured on the opposite faces of
    // the rocker cheeks, castings and barrel with the full-resolution skin.
    fn anchor(self, kind: u32, left: bool) -> Vec3 {
        let (wrist, _) = self.contact(kind, left, crate::grips::contact(kind, left));
        if self.reversed() { HALF_TURN.turn(wrist) } else { wrist }
    }

    fn contact(self, kind: u32, left: bool, grip: crate::grips::Contact) -> (Vec3, Quat) {
        let (wrist, turn) = grip.frame();
        if self == Self::Front {
            return (wrist, turn);
        }

        let side = if left { -1. } else { 1. };
        let (x, z, yaw) = match kind {
            PART_DOB_BASE => (if left { -251.88 } else { 250.89 }, 65., 60.),
            PART_HARMONIC_HEAD => (if left { -214.43 } else { 212.59 }, 0., 40.),
            PART_EQ_HEAD => (if left { -202.72 } else { 214.24 }, -20., 60.),
            PART_BIG_TUB_8 => {
                if self.supports(left) {
                    // Roll the scanned curl about the optical axis. Seat the
                    // fingers below the barrel, outside the bearing plates.
                    let degrees = if left {
                        50.
                    } else if self.at_mouth() {
                        88.
                    } else {
                        -20.
                    };
                    let roll = Quat::around(Vec3::Z, degrees * DEG);
                    let axis = transfer_pivot(kind);
                    let mut seat = axis + roll.turn(wrist - axis);
                    // Clear the edges of the faceted barrel at each seat.
                    if self.at_mouth() {
                        seat.y -= 0.00018;
                    } else {
                        seat.x -= 0.00018;
                    }
                    // Leave the rear cuff room to turn below the focuser.
                    seat.z = side * if self.steep_rear() { 0.270 } else { 0.245 };
                    return (seat, roll * turn);
                }
                return if left {
                    (Vec3::new(0.03244, 0.29315, -0.245), Quat::around(Vec3::Z, -65. * DEG) * turn)
                } else {
                    (Vec3::new(0.02148, 0.29468, 0.245), Quat::around(Vec3::Z, -130. * DEG) * turn)
                };
            }
            _ => unreachable!(),
        };
        // Seat high on the uprights so the far glove clears the lip in view.
        let y = if kind == PART_DOB_BASE { 0.635 } else { wrist.y };
        (Vec3::new(x * 0.001, y, z * 0.001), Quat::around(Vec3::Y, side * yaw * DEG) * turn)
    }
}

impl Pickup {
    fn new(kind: u32, start: Joint, carry: Joint, from_rocker: bool) -> Option<Self> {
        if !matches!(kind, PART_HARMONIC_HEAD | PART_EQ_HEAD | PART_BIG_TUB_8 | PART_DOB_BASE) {
            return None;
        }
        // Project the planted span onto the carry span. At a side-on
        // tie use the flank seats.
        let span = if kind == PART_BIG_TUB_8 { Vec3::Z } else { Vec3::X };
        let facing = start.turn.turn(span).dot(carry.turn.turn(span));
        let rear = facing < 0.001;
        let grasp = if kind == PART_BIG_TUB_8 && (facing < 0.65 || from_rocker) {
            // The lower hand must enter from the exposed flank. Choose
            // the wrist on that side of the view before turning the load.
            let flank = if rear { Vec3::X } else { -Vec3::X };
            // Once the tail drops between the cheeks, cradle the rising
            // half (-Z in the tube frame) from below. Reversing the grip
            // swaps which wrist reaches that half.
            let steep = from_rocker && start.turn.forward().y > 0.31;
            let lower_left =
                if steep { !rear } else { start.turn.turn(flank).dot(carry.turn.turn(span)) < 0. };
            // Looking straight into the raised mouth, the usual lower
            // seat puts the right wrist across the left sleeve. Choose
            // a seat under the right flank before either hand moves.
            let at_mouth = steep
                && rear
                && start.turn.forward().y > 0.5
                && start.turn.right().dot(carry.turn.turn(span)) < -0.97;
            Grasp::Cradle { rear, lower_left, steep, at_mouth }
        } else if rear {
            Grasp::Rear
        } else {
            Grasp::Front
        };
        // Range is measured at the pivot. A long wrist arc on a nearby
        // load costs time, but must never disqualify a planted pickup.
        let carry = grasp.frame(carry);
        let angle = start.turn.angle_to(carry.turn);
        let pivot = transfer_pivot(kind);
        let travel = start.child(pivot, Quat::NONE).at.distance(carry.child(pivot, Quat::NONE).at);
        let distance = [false, true]
            .map(|left| {
                let grip = grasp.anchor(kind, left);
                travel + (grip - pivot).length() * angle
            })
            .into_iter()
            .fold(0_f32, f32::max);
        if distance < SHORT_REACH || travel > items::PICKUP_REACH_LARGE + 0.45 {
            return None;
        }
        // Arc above the cheeks before coming straight in along the grip
        // normal. The far hand has to pass over the full tube diameter.
        let (clearance, approach_time, swing_time) = match kind {
            PART_BIG_TUB_8 => {
                let over = smooth(angle - 0.4);
                (0.13 + 0.34 * over, 0.25 * over, 0.25)
            }
            _ => {
                let over = smooth((angle - 1.3) / 1.7);
                let base = kind == PART_DOB_BASE;
                (0.13 + 0.165 * over, if base { 0. } else { 0.05 * over }, if base { 0.12 } else { 0.25 })
            }
        };
        let clearance = if grasp == Grasp::Rear && kind == PART_DOB_BASE {
            clearance + 0.16 * smooth((start.at.y - 0.1) / 0.4)
        } else {
            clearance
        };
        // Even at short range the open hands still span the load as
        // they swing around it. Budget that turn before the final pinch.
        let swing = (1.25 - travel).max(0.) * smooth(angle) * swing_time;
        let reach = 0.380 + grasp.pinch() + distance * 0.56 + swing + approach_time;
        // The cheek tops are level with the bearing. Project the rear
        // half of the tube and its rim onto vertical, allowing another
        // 25 mm for the mirror cell and the start of the turn.
        let rise = if grasp.steep() {
            let half = items::spec(kind).size * 0.5;
            let axis = start.turn.forward();
            half.z * axis.y + half.x * axis.along_plane(Vec3::Y).length() + 0.025
        } else {
            LIFT_CLEARANCE
        };
        // The long vertical lift replaces part of the shallow draw arc.
        let draw = if grasp.steep() {
            0.10
        } else if from_rocker {
            0.19
        } else {
            0.
        };
        let seconds = reach + 0.10 + distance * 0.46 + draw + Self::extra_lift_time(rise);
        Some(Self { grasp, carry, reach, clearance, rise, seconds, elapsed: 0., retrace: None, from_rocker })
    }

    fn extra_lift_time(rise: f32) -> f32 {
        // On a long lift accelerate through the usual 65 mm in 61 ms,
        // cruise at 2.13 m/s, then brake over the last 65 mm.
        if rise > LIFT_CLEARANCE { LIFT_TIME * rise / (2. * LIFT_CLEARANCE) } else { 0. }
    }

    fn interrupt(&mut self, state: u32, start: Joint, end: Joint, fraction: f32) -> f32 {
        self.elapsed = self.seconds * fraction;
        if self.elapsed < self.reach && start.at == end.at && start.turn == end.turn {
            // Cancel a reach back to its own pad without ever lifting.
            self.carry = start;
            self.seconds = self.elapsed;
            self.retrace = Some(self.elapsed);
        } else if state == STATE_LOOSE && start.at.y > end.at.y + 0.12 {
            // Finish closing on the support, then pull only as far as the
            // free column over the landing. Retrace the reach while
            // lowering the housing, skipping the carry hold.
            // Keep the selected flank facing the hands until they release.
            self.carry = self.grasp.frame(end);
            self.carry.at.y = start.at.y + LIFT_CLEARANCE;
            self.elapsed = self.elapsed.min(self.reach);
            self.seconds = self.reach
                + 0.10
                + start.at.distance(self.carry.at) * 0.47
                + Self::extra_lift_time(self.rise);
            self.retrace = Some(self.reach);
        }
        (self.seconds - self.elapsed + self.retrace.unwrap_or(RELEASE_TIME)).max(0.001)
    }

    fn lift(self, start: Joint, kind: u32, elapsed: f32) -> Joint {
        if elapsed <= self.reach {
            return start;
        }
        if elapsed >= self.seconds {
            return self.carry;
        }
        // Break contact vertically, then draw the weight in. The barrel
        // rotates about its optical centre after it clears the stops.
        let duration = LIFT_TIME + Self::extra_lift_time(self.rise);
        let clear = self.reach + duration;
        if elapsed <= clear {
            let mut pose = start;
            let t = (elapsed - self.reach) / duration;
            pose.at.y += self.rise
                * if self.grasp.steep() { ramped_travel(t, LIFT_TIME / duration) } else { smooth(t) };
            return pose;
        }
        let pivot = transfer_pivot(kind);
        let mut above = start.child(pivot, Quat::NONE);
        above.at.y += self.rise;
        let end = self.carry.child(pivot, Quat::NONE);
        let u = ease_travel((elapsed - clear) / (self.seconds - clear));
        // Turn tall loads early while the elbows are still clear of
        // the view. Keep the level draw on a small arc above the lip.
        let arc = if kind == PART_BIG_TUB_8 { 0. } else { smooth(start.turn.angle_to(end.turn) - 0.6) };
        let mut pose = Joint {
            at: above.at.blend(end.at, u),
            turn: above.turn.blend(end.turn, u + 0.5 * arc * u * (1. - u)),
        };
        pose.at.y += 0.45 * u * (1. - u) * arc * smooth((above.at.y - end.at.y + 0.45) / 0.35);
        if self.grasp.steep() {
            // Let the tail swing up before lowering the centre into carry.
            pose.at.y = above.at.y + (end.at.y - above.at.y) * u * u;
        } else if self.from_rocker {
            // On shallow lifts lead with height to clear the lower fingers.
            pose.at.y += 1.05 * u * (1. - u) * (1. - u);
        }
        pose.at -= pose.turn.turn(pivot);
        pose
    }
}

// Constant speed between short acceleration and braking ramps.
fn ease_travel(t: f32) -> f32 {
    ramped_travel(t, 0.10)
}

fn ramped_travel(t: f32, ramp: f32) -> f32 {
    let t = t.clamp(0., 1.);
    let d = t.min(1. - t);
    let x = if d < ramp { d * d / (2. * ramp) } else { d - ramp * 0.5 } / (1. - ramp);
    if t < 0.5 { x } else { 1. - x }
}

// Fractions of the pickup at which the hands arrive and the housing
// must be between them. Allow time for the fingers to clear long loads.
fn heavy_timing(kind: u32) -> (f32, f32) {
    match kind {
        PART_HARMONIC_HEAD | PART_EQ_HEAD => (MOUNT_REACH, 0.555),
        PART_DOB_BASE | PART_BIG_TUB_8 => (MOUNT_REACH, 0.575),
        _ => (0.35, 0.48),
    }
}

fn transfer_pivot(kind: u32) -> Vec3 {
    match kind {
        PART_BAHTINOV => MOUTH,
        PART_BIG_TUB_8 => Vec3::Y * 0.118,
        PART_TRIPOD => Vec3::Y * 0.714,
        PART_DOB_BASE => Vec3::Y * 0.49,
        _ => Vec3::ZERO,
    }
}

fn two_hands(kind: u32) -> bool {
    items::spec(kind).two_handed || matches!(kind, PART_CW5 | PART_CW5_2)
}

fn is_heavy_item(kind: u32) -> bool {
    let spec = items::spec(kind);
    spec.two_handed || spec.mass_kg >= 2.5
}

fn handling_seconds(kind: u32) -> f32 {
    if two_hands(kind) {
        0.28
    } else if is_heavy_item(kind) {
        0.26
    } else if items::is_eyepiece(kind) || items::is_filter(kind) {
        0.21
    } else {
        0.24
    }
}

// Vector from the seat to the open end, in the seat's own frame.
fn approach(kind: u32) -> Vec3 {
    match kind {
        PART_FILTER_MOON | PART_FILTER_UHC | PART_CW5 | PART_CW5_2 | PART_CW25 | PART_CW15 => -Vec3::Y,
        PART_STAR_DIAGONAL | PART_CMOS_CAMERA | PART_RED_DOT | PART_FINDER_850 => Vec3::Z,
        PART_BAHTINOV => -Vec3::Z,
        _ => Vec3::Y,
    }
}

// The physics proxy uses round numbers. Seat the lowest rendered
// protrusion on its support, including the Dob focuser and EQ toe stop.
fn loose_pose(kind: u32, mut pose: Joint) -> Joint {
    let lift = match kind {
        PART_BIG_TUB_8 => 0.02749,
        PART_EQ_HEAD => 0.00272,
        PART_EYEPIECE_32 | PART_EYEPIECE_9 | PART_BURROW_127 => 0.0005,
        _ => 0.,
    };
    pose.at += Vec3::Y * lift;
    pose
}

impl Transfer {
    fn advance(&mut self, item: GearItem, me: Entity, dt: f32) {
        let state = (item.state, item.holder, item.parent);
        match self.state {
            None => self.progress = 1.,
            Some(old) if old != state => {
                // Reversals continue from the last displayed pose, even
                // when a second command arrives before the first finishes.
                self.reach_view = None;
                self.lock_view = None;
                self.leave = 0.;
                self.lowering = None;
                self.initial_lift = self.lift(old.0);
                self.start = self.world;
                if item.state == STATE_CARRIED {
                    self.support = self.start;
                    self.from_rocker = old.0 == STATE_FITTED && item.kind == PART_BIG_TUB_8;
                }
                self.from_joints = self.joints;
                self.releasing = old.0 == STATE_CARRIED && old.1 == me;
                if !self.releasing || self.progress >= 1. {
                    self.pickup = None;
                }
                self.progress = 0.;
                let seconds = handling_seconds(item.kind);
                self.duration = if item.state == STATE_CARRIED { seconds } else { seconds.clamp(0.22, 0.26) };
            }
            _ if self.progress < 1. => self.progress = (self.progress + dt / self.duration).min(1.),
            _ => {}
        }
        self.state = Some(state);
    }

    // The server has handed us the load. Finish planting the palms
    // before the next step takes us out of reach. Until then leave the
    // support fixed. Once seated, transport the lift in the walker's
    // frame, including turns, so the draw never trails behind the body.
    fn follow_walker(&mut self, eye: Joint) {
        let origin = *self.reach_view.get_or_insert(eye);
        let Some(pickup) = self.pickup else { return };
        if self.progress >= 1. {
            return;
        }
        let seat = pickup.reach - PRELOAD;
        if self.pickup_time(pickup) < seat {
            let stride = eye.at.distance(origin.at) / 0.22;
            let turn = eye.turn.angle_to(origin.turn) / (22. * DEG);
            let close = stride.max(turn).min(1.);
            self.progress = self.progress.max(close * seat / self.duration);
        }
        if self.pickup_time(pickup) >= pickup.reach {
            let lock = *self.lock_view.get_or_insert(eye);
            let turn = eye.turn * lock.turn.inverse();
            self.support =
                Joint { at: eye.at + turn.turn(self.start.at - lock.at), turn: turn * self.start.turn };
        }
    }

    fn lift(&self, state: u32) -> f32 {
        let end = if state == STATE_CARRIED { 1. } else { 0. };
        self.initial_lift + (end - self.initial_lift) * self.progress
    }

    fn hand_lift(&self, kind: u32, state: u32, pitch_gap: f32) -> f32 {
        if !is_heavy_item(kind) {
            return self.lift(state);
        }
        // At steep view angles allow up to another 10 ms for the wrist arc.
        let grip = HEAVY_GRIP + EXTRA_WRIST_TIME * smooth((pitch_gap - 0.2) * 3.);
        if state == STATE_CARRIED {
            self.initial_lift + (1. - self.initial_lift) * (self.progress / grip).min(1.)
        } else {
            // An interrupted pickup may already have seated both palms.
            (self.initial_lift / grip).min(1.) * (1. - self.progress)
        }
    }

    // Reach toward the physical centre, not the file origin. Limit the
    // common extension so both wrists can return in the final six ticks.
    fn pickup_offset(&self, kind: u32, state: u32, carry: Joint) -> (Vec3, f32) {
        let (support, progress, weight) = if state == STATE_CARRIED {
            (self.start, self.progress, 1. - self.initial_lift)
        } else {
            (self.support, self.initial_lift, smooth((1. - self.progress) / TRAVEL))
        };
        let pivot = transfer_pivot(kind);
        let delta = support.child(pivot, Quat::NONE).at - carry.child(pivot, Quat::NONE).at;
        // At short range keep the original grips planted until the wrists
        // have completed their turn. Farther out, bring the load to the
        // limit of the reach as the fingers wrap around it.
        let distant = smooth((delta.length() - SHORT_REACH) / 0.18);
        let mut offset = delta.shortened_to(SHORT_REACH);
        if items::is_equatorial_mount(kind) {
            // Leave the fingertips above the toe of the casting.
            offset.y += (-0.012 - offset.y).max(0.) * distant;
        }
        let meet = heavy_timing(kind).1;
        let lift = HEAVY_GRIP + distant * (meet - HEAVY_GRIP);
        (offset * (weight * smooth((1. - progress) / (1. - lift))), distant)
    }

    fn articulation(&mut self, slot: usize, target: Quat) -> Quat {
        // The rocker foot and mount axes stay planted with their root.
        let progress = if matches!(self.state, Some((STATE_CARRIED, _, _))) {
            let reach = self.pickup.map_or(MOUNT_REACH, |p| p.reach / p.seconds);
            ((self.progress - reach) / (1. - reach)).max(0.)
        } else {
            self.progress
        };
        self.joints[slot] = if progress == 0. {
            self.from_joints[slot]
        } else if progress >= 1. {
            target
        } else {
            self.from_joints[slot].blend(target, smooth(progress))
        };
        self.joints[slot]
    }

    fn pickup_time(&self, pickup: Pickup) -> f32 {
        pickup.elapsed + self.progress * self.duration
    }

    fn sample(&mut self, item: GearItem, target: Joint) -> Joint {
        if self.progress == 0. && item.state == STATE_LOOSE && self.initial_lift == 1. {
            let lowering = Lowering::new(item.kind, self.start, target);
            self.duration = lowering.seconds;
            self.lowering = Some(lowering);
        }
        if let Some(lowering) = self.lowering {
            return lowering.sample(self.start, target, item.kind, self.progress);
        }
        if item.state == STATE_CARRIED && self.progress == 0. && self.initial_lift == 0. {
            self.grasp = Grasp::Front;
            self.pickup = Pickup::new(item.kind, self.start, target, self.from_rocker);
            if let Some(pickup) = self.pickup {
                self.grasp = pickup.grasp;
                self.duration = pickup.seconds;
                self.support = self.start;
            }
        }
        let target = if item.state == STATE_CARRIED { self.grasp.frame(target) } else { target };
        if let Some(mut pickup) = self.pickup {
            if self.releasing && self.progress == 0. && pickup.retrace.is_none() {
                self.duration = pickup.interrupt(item.state, self.start, target, self.initial_lift);
                if pickup.retrace.is_some() {
                    self.support = self.start;
                }
            } else if !self.releasing {
                pickup.carry = target;
            }
            self.pickup = Some(pickup);
            if self.progress == 0. {
                return self.start;
            }
            if self.progress == 1. {
                return target;
            }
            let elapsed = self.pickup_time(pickup);
            if elapsed <= pickup.seconds {
                return pickup.lift(self.support, item.kind, elapsed);
            }
            if pickup.carry.at == target.at && pickup.carry.turn == target.turn {
                return target;
            }
            if let Some(retrace) = pickup.retrace
                && item.state == STATE_LOOSE
                && pickup.carry.at.y > target.at.y + 0.12
            {
                // The hands have already cleared the lip. Allow the fingers
                // to open, then lower in the clear column, braking at the floor.
                let lower = (0.30 + (pickup.carry.at.y - target.at.y) * 0.34).min(retrace - 0.05);
                let t = ((elapsed - pickup.seconds - 0.05) / lower).clamp(0., 1.);
                return pickup.carry.blend(target, smooth(t));
            }
            let release = Transfer {
                start: pickup.carry,
                progress: ((elapsed - pickup.seconds) / RELEASE_TIME).min(1.),
                ..Transfer::default()
            };
            return release.travel(item, target);
        }
        self.travel(item, target)
    }

    fn travel(&self, item: GearItem, mut target: Joint) -> Joint {
        let heavy_pickup = item.state == STATE_CARRIED && is_heavy_item(item.kind);
        let t = if heavy_pickup {
            let (offset, distant) = self.pickup_offset(item.kind, item.state, target);
            target.at += offset;
            if distant == 0. && self.start.turn.angle_to(target.turn) < 0.001 {
                return if self.progress <= HEAVY_GRIP { self.start } else { target };
            }
            let (reach, meet) = heavy_timing(item.kind);
            ((self.progress - reach) / (meet - reach)).max(0.)
        } else if item.state == STATE_CARRIED {
            (self.progress / TRAVEL).min(1.)
        } else {
            ((self.progress - (1. - TRAVEL)) / TRAVEL).max(0.)
        };
        if t == 0. {
            return self.start;
        }
        if t >= 1. {
            return target;
        }
        // Animate at the physical centre. The mask's file origin, for
        // example, is over half a metre away from the ring.
        let pivot = transfer_pivot(item.kind);
        let start = self.start.child(pivot, Quat::NONE);
        let end = target.child(pivot, Quat::NONE);
        let fitting = item.state == STATE_FITTED && !items::is_ground_mount(item.kind);
        let ease = smooth(t);
        let mut pose = if fitting {
            // Finish along the socket axis with the part already aligned.
            let above = end.child(approach(item.kind) * 0.034, Quat::NONE);
            start.blend(above, smooth(t / 0.80)).blend(end, smooth((t - 0.80) / 0.20))
        } else {
            let mut pose = start.blend(end, ease);
            if heavy_pickup {
                pose.turn = start.turn.blend(end.turn, smooth(t / 0.72));
            } else if item.state == STATE_LOOSE && !items::is_tube(item.kind) {
                pose.turn = start.turn.blend(end.turn, smooth(t / 0.80));
            }
            pose
        };
        if item.state == STATE_LOOSE
            && item.kind == PART_HARMONIC_HEAD
            && self.start.at.y > target.at.y + 0.12
        {
            // Pull the whole footprint over the landing site before
            // descending past the lip. Finish the turn while still high.
            let clear = 0.50;
            let across = smooth(t / clear);
            pose.at = start.at.blend(end.at, across);
            pose.at.y = start.at.y + (end.at.y - start.at.y) * smooth((t - clear) / (1. - clear));
            pose.turn = start.turn.blend(end.turn, across);
        }
        if item.state == STATE_LOOSE {
            return pose.child(-pivot, Quat::NONE);
        }
        let u = if fitting { smooth(t / 0.80) } else { ease };
        pose.at.y += 0.14 * u * (1. - u);
        if fitting && items::is_tube(item.kind) {
            // Leave space for the near end to yaw after the hands clear.
            pose.turn = start.turn.blend(end.turn, smooth((t - 0.38) / 0.42));
            pose.at.y += 0.64 * u * (1. - u);
        }
        pose.at -= pose.turn.turn(pivot);
        pose
    }
}

fn highlight_for(target: TargetInfo, entity: Entity, capped: bool) -> Vec3 {
    use ItemAction::*;
    match (target.primary, target.secondary) {
        (Some(WorldTarget::Item(PickUp(e) | Fit { parent: e, .. })), _) if e == entity => AMBER,
        // With the cap off there is no cap mesh to take the silhouette.
        (Some(WorldTarget::Item(ToggleCap(e))), _) if e == entity && !capped => AMBER,
        (
            Some(WorldTarget::Item(
                LevelTripod(e) | BalanceEq(e) | RoughNorth(e) | SetLatitude(e) | PolarAlign(e) | SlewGoto(e),
            )),
            _,
        ) if e == entity => BLUE,
        (Some(WorldTarget::Item(GrabTube(tube) | Observe(tube))), Some(Remove(sub))) if sub == entity => {
            if sub == tube {
                BLUE
            } else {
                AMBER
            }
        }
        (Some(WorldTarget::Item(GrabTube(e) | Observe(e))), None) if e == entity => BLUE,
        (None, Some(Remove(e))) if e == entity => AMBER,
        _ => Vec3::ZERO,
    }
}

// ToggleCap changes a bit on the tube, so there is no independent carried
// entity. Play the local transfer forward to fit it and backward to stow it.
#[derive(Default)]
struct CapMotion {
    previous: Option<(Entity, bool, bool)>,
    time: Option<f32>,
}

impl CapMotion {
    fn update(&mut self, tube: Entity, on: bool, aimed: bool, dt: f32) -> Option<f32> {
        const END: f32 = CAP_SEAT + TOOL_TIME;
        let old = self.previous.replace((tube, on, aimed));
        if let Some((e, was_on, was_aimed)) = old
            && e == tube
            && was_on != on
            && (aimed || was_aimed)
        {
            self.time.get_or_insert(if on { 0. } else { END });
        } else if let Some(t) = &mut self.time {
            *t += if on { dt } else { -dt };
            if *t <= 0. || *t >= END {
                self.time = None;
            }
        }
        self.time
    }
}

#[cfg(test)]
const TUBE_TUCK: Vec3 = Vec3::new(0., -0.026, 0.128);

fn arm_reach(rig: &Skeleton, upper: usize) -> f32 {
    let elbow = rig.rest[upper + 1];
    0.92 * (elbow.distance(rig.rest[upper]) + elbow.distance(rig.rest[upper + 4]))
}

// Protract the socket once, then rotate two links of fixed bind length.
// Reconstruct the twist frames from those links, including the strap seat.
fn solve_arm(pose: &mut Pose, rig: &Skeleton, upper: usize, target: Vec3, pole: Vec3) -> Vec3 {
    let elbow = upper + 1;
    let hand = upper + 4;
    let limit = arm_reach(rig, upper);
    let delta = target - pose.at[upper];
    let lean = (delta.length() - limit + 0.018).clamp(0., PROTRACTION);
    let socket = pose.at[upper] + delta.direction_or(Vec3::Z) * lean;
    let goal = socket + (target - socket).shortened_to(limit);
    let axis = (goal - socket).direction_or(Vec3::Z);
    let a = rig.rest[elbow] - rig.rest[upper];
    let b = rig.rest[hand] - rig.rest[elbow];
    let distance = socket.distance(goal).max(0.001);
    let along = ((a.length_squared() - b.length_squared() + distance * distance) / (2. * distance))
        .clamp(-a.length(), a.length());
    let radius = (a.length_squared() - along * along).max(0.).sqrt();
    let bend = pole.along_plane(axis).direction_or(Vec3::Y);
    let joint = socket + axis * along + bend * radius;
    let swing = |i: usize, from: Vec3, to: Vec3| {
        let old = pose.turn[i];
        Quat::between(old.turn(from).direction_or(axis), to.direction_or(axis)) * old
    };
    let lift = swing(upper, a, joint - socket);
    let reach = swing(elbow, b, goal - joint);
    pose.at[upper] = socket;
    pose.turn[upper] = lift;
    pose.at[upper + 20] = socket;
    pose.turn[upper + 20] = lift;
    for i in elbow..hand {
        pose.at[i] = joint + reach.turn(rig.rest[i] - rig.rest[elbow]);
        pose.turn[i] = reach;
    }
    pose.at[hand - 1]
}

// Interpolate each wrist once. Blend finger rotations relative to the
// palm so adjacent knuckles cannot take opposite quaternion arcs.
fn blend_arms(
    pose: &mut Pose,
    idle: &Pose,
    rig: &Skeleton,
    mix: f32,
    angle: f32,
    to_idle: Quat,
    arc: [Quat; 2],
) {
    for (upper, half) in [0, 21].into_iter().zip(arc) {
        let hand = upper + 4;
        let relative = if angle < 0.5 {
            (to_idle.inverse() * pose.turn[hand]).blend(half, 2. * angle)
        } else {
            half.blend(idle.turn[hand], 2. * angle - 1.)
        };
        let wrist = Quat::NONE.blend(to_idle, 1. - mix) * relative;
        let local = |p: &Pose, i| p.turn[hand].inverse() * p.turn[i];
        for i in hand - 1..hand + 16 {
            if i != hand {
                pose.turn[i] = wrist * local(pose, i).blend(local(idle, i), angle);
            }
        }
        pose.turn[hand] = wrist;
        let cuff = pose.turn[hand - 1];
        for i in upper..hand - 1 {
            pose.at[i] = pose.at[i].blend(idle.at[i], mix);
            pose.turn[i] = pose.turn[i].blend(idle.turn[i], mix);
        }
        let twist = pose.turn[upper + 2];
        let target = pose.at[hand].blend(idle.at[hand], mix);
        let pole = pose.at[upper + 1] - pose.at[upper];
        let goal = solve_arm(pose, rig, upper, target, pole);
        pose.turn[upper + 2] = twist;
        pose.turn[hand - 1] = cuff;
        pose.at[hand] = goal;
        for i in hand + 1..hand + 16 {
            let parent = rig.parents[i].unwrap();
            pose.at[i] = pose.point(rig, parent, rig.rest[i]);
        }
    }
}

struct Jacket<'a> {
    mesh: MeshId,
    shoulders: &'a mut [Option<Quat>; 2],
    dt: f32,
}

fn extend_arms(
    pose: &mut Pose,
    rig: &Skeleton,
    root: Joint,
    eye: Joint,
    cp: &CarryPose,
    scene: &mut Scene,
    jacket: Jacket<'_>,
) {
    let turn = root.turn * IMPORT;
    // Keep the forearms on the open side of the grip. Pointing both
    // straight at the camera would pull the far elbow through the
    // rocker on a side approach. On high shelves and reverse grips,
    // lead the elbows up over the rim until the load comes around.
    let angle = root.turn.angle_to(eye.turn);
    let rise = 0.05 + smooth((angle - 0.15) / 0.85) * 0.54;
    let distance = cp.shift.length();
    let weight = smooth(distance / 0.32);
    let pivot = cp.support.child(transfer_pivot(cp.kind), Quat::NONE);
    let height = eye.turn.inverse().turn(pivot.at - eye.at).y;
    let normal = if cp.kind == PART_BIG_TUB_8 { -Vec3::X } else { Vec3::Z };
    // Looking steeply down at the rocker must not hide a rear approach.
    let mut forward = eye.turn.forward();
    if cp.kind == PART_DOB_BASE {
        forward = forward.along_plane(Vec3::Y).direction_or(forward);
    }
    let facing = forward.dot(pivot.turn.turn(normal));
    // Leave room for the sleeves to pass on either side of the mouth
    // when looking almost straight down the tilted barrel.
    let steep = cp.grasp.steep() && cp.reach.is_some();
    // Looking along a nearly upright barrel, the rotated grip can
    // point an elbow away from the player. Bring each socket back to
    // its own side as the hand comes around the end of the tube.
    let side_view = eye.turn.right().dot(pivot.turn.right());
    let end_on = if steep && cp.grasp.reversed() {
        smooth((side_view.abs() - 0.87) / 0.12) * smooth((pivot.turn.forward().y.abs() - 0.86) / 0.12)
    } else {
        0.
    };
    let axial = cp.end_on_reach(side_view.abs());
    let (under, incline) = cp.far_arm_path(side_view);
    // Relax the shoulders as the fingers close, then hand back to the
    // carry pose over the last part of the draw. Follow the load on reversal.
    let settle = axial * smooth((cp.contact - 0.71) / 0.29) * smooth((distance - 0.09) / 0.38);
    let swing = if end_on > 0. || axial > 0. { cp.part.turn.angle_to(pivot.turn) } else { 0. };
    let unwind = smooth(swing - 0.45);
    let width = if !steep {
        0.46
    } else if cp.grasp.reversed() {
        0.76
    } else {
        0.63
    };
    let guide = smooth((height - 0.11) / 0.11).max(smooth((facing - 0.38) / 0.22));
    for upper in [0, 21] {
        let hand = upper + 4;
        let side = if upper == 0 { -1. } else { 1. };
        let supporting = cp.grasp.supports(upper == 0);
        let underhand = supporting && cp.grasp.at_mouth();
        let across = if supporting && !underhand && side_view > 0. { axial } else { 0. };
        let low = if supporting { 0. } else { under * (1. - unwind) };
        let target = pose.at[hand];
        let seam = eye.turn.turn(Vec3::new(side * width, -0.61, -0.12));
        let shoulder = turn.inverse().turn(eye.at - root.at + seam);
        let mut back = (shoulder - target).direction_or(-Vec3::Z);
        if cp.kind == PART_DOB_BASE {
            back.z = back.z.min(-0.42);
            back.x = side * (side * back.x).min(0.38);
        } else {
            back.z = back.z.min(-0.75);
            back.x = side * (side * back.x).min(-0.15);
            if cp.kind == PART_BIG_TUB_8 {
                back.y = back.y.max(0.05);
            }
        }
        let axis = if underhand {
            // Lead out to the right, then drop the elbow below the wrist
            // as the palm seats. Keep the bend through the vertical lift.
            let reach = cp.reach.unwrap_or_default();
            let out = Vec3::new(1.25 + 0.23 * settle, -2.2, 0.45 - reach);
            turn.inverse().turn(eye.turn.turn(out)).direction_or(back)
        } else if cp.grasp != Grasp::Front {
            // Start on the player's side of the view. In the grip frame
            // keep the far elbow outside the casting or above the barrel.
            let rise = if cp.kind == PART_HARMONIC_HEAD { 0.15 } else { -0.32 };
            let mut axis = turn.inverse().turn(eye.turn.turn(Vec3::new(side * 0.65, rise, 1.)));
            if supporting {
                // Keep the supporting forearm outside the barrel.
                axis.z = axis.z.min(-0.75);
                axis.y = axis.y.max(0.25);
                if steep && cp.grasp.reversed() {
                    // Bend below the focuser until the load comes around.
                    let bend = smooth(distance / 0.53);
                    axis = axis.direction_or(-Vec3::Z).blend(Vec3::new(0.17, -1., -0.40), bend);
                }
            } else if cp.kind == PART_BIG_TUB_8 {
                axis.y = axis.y.max(0.65);
                if steep {
                    axis.z -= 1.5;
                }
            } else {
                axis.x = side * (side * axis.x).min(0.12);
            }
            let mut axis = axis.direction_or(-Vec3::Z);
            // From the mirror end, bring the near elbow out to the
            // left before the upper sleeve can swing across the lens.
            // Leave the far arm on its path around the rocker.
            let follow = if side_view < 0. {
                0.75 * if supporting { end_on } else { end_on.max(axial) }
            } else if supporting {
                0.40 * end_on * smooth(1. - swing / 0.55)
            } else {
                0.
            };
            let guide = |v| turn.inverse().turn(eye.turn.turn(v));
            if follow > 0. {
                let home = Vec3::new(side * 0.85, -0.55, 1.);
                axis = axis.blend(guide(home), follow).direction_or(axis);
            }
            // From the mouth, the supporting wrist reaches across the
            // barrel. Pass outside the focuser, then lead the elbow
            // back to the right as the hand swings around the lip.
            if across > 0. {
                let over = Vec3::new(-1.2 + 1.48 * unwind, 0.8, 1.);
                axis = axis.blend(guide(over), across).direction_or(axis);
            }
            // Keep the far elbow below the near sleeve during the reach.
            // Lift the forearm over the rim as the wrist seats, then let
            // the ordinary bend plane take over as the barrel turns.
            if low > 0. {
                let dip = smooth((1. - cp.reach.unwrap_or_default()) / 0.25);
                let out = Vec3::new(-1., -0.17 + 0.22 * incline - 1.5 * dip, 0.70);
                axis = axis.blend(guide(out), low).direction_or(axis);
            }
            axis
        } else {
            back.blend(Vec3::new(-side * 0.45, rise, -1.), guide).direction_or(-Vec3::Z)
        };
        // From the mirror end, advance the near shoulder and open the
        // elbow outward so the shorter reach still clears the barrel.
        let lead = if upper == 0 && side_view < 0. { settle } else { 0. };
        let axis = if lead > 0. {
            (axis - turn.inverse().turn(eye.turn.right()) * (0.23 * lead)).direction_or(axis)
        } else {
            axis
        };
        let socket = target + axis * (arm_reach(rig, upper) + PROTRACTION - (0.114 + 0.024 * unwind) * lead);
        let pole = pose.at[upper + 1] - pose.at[upper];
        // Rotate the bend plane with the rocker reach. Projecting a fixed
        // pole onto the new axis can flip the elbow as the two line up.
        let old_axis = (target - pose.at[upper]).direction_or(-axis);
        pose.at[upper] = pose.at[upper].blend(socket, weight);
        let pole = if cp.grasp != Grasp::Front || cp.kind == PART_DOB_BASE {
            let new_axis = (target - pose.at[upper]).direction_or(old_axis);
            let bent = Quat::between(old_axis, new_axis).turn(pole);
            if cp.grasp == Grasp::Front { bent.blend(pole, guide) } else { bent }
        } else {
            pole
        };
        let cuff = pose.turn[hand - 1];
        let twist = pose.turn[upper + 2];
        solve_arm(pose, rig, upper, target, pole);
        pose.turn[upper + 2] = twist;
        pose.turn[hand - 1] = cuff;
        // Lean the jacket forward with the extended shoulder. The free
        // end stays below the frame even at full reach.
        let at = root.at - eye.at + turn.turn(pose.at[upper]);
        let lean = 0.65 * smooth((-eye.turn.inverse().turn(at).z - 0.5) / 0.9);
        // Keep the jacket behind the raised fold while the forearm
        // passes over the mouth. Return both to the usual seam together.
        let raised = across * weight * (1. - unwind);
        // Bring the coat back to the clavicle below the frame. Leave
        // more room over the tube lip and around the mount cheeks.
        let mount = items::is_equatorial_mount(cp.kind) && cp.grasp == Grasp::Front;
        let draw = if mount {
            0.16
        } else if steep {
            0.10 - 0.04 * end_on
        } else {
            0.
        };
        let collar = seam - eye.turn.right() * (side * draw * weight);
        let mut hem =
            (collar + eye.turn.forward() * lean).blend(eye.turn.turn(Vec3::new(0.35, 0.18, 0.32)), raised);
        // Return the upper sleeves to their own shoulders. Aim along
        // the jacket without moving the elbow or straightening the arm.
        if cp.grasp != Grasp::Front || cp.kind == PART_DOB_BASE || mount {
            let elbow = pose.at[upper + 1];
            let link = pose.at[upper] - elbow;
            let from = link.direction_or(-Vec3::Z);
            let end = if cp.grasp == Grasp::Front && !mount {
                shoulder
            } else {
                turn.inverse().turn(eye.at - root.at + hem)
            };
            let high = turn.inverse().turn(eye.at - root.at + eye.turn.turn(Vec3::new(0.21, 0.82, 0.13)));
            let to = (end.blend(high, raised) - elbow).direction_or(from);
            let forearm = (elbow - target).direction_or(from);
            let follow = if cp.grasp == Grasp::Front {
                weight * (1. - guide) * smooth((0.22 - facing) / 0.22)
            } else if steep && supporting {
                // As the mouth rises, bring the upper sleeve back toward
                // the shoulder. The rear elbow already points below it.
                let rise = cp.support.turn.forward().y;
                if cp.grasp.reversed() { weight } else { weight * rise * rise }
            } else {
                // Lead over high shelves until the elbow clears the rim.
                weight * smooth((eye.at.y - pivot.at.y - 0.74) / 0.26)
            };
            // Share the bend with the upper arm on high mount reaches.
            let follow = if mount { follow.max(0.55 * weight) } else { follow.max(end_on * weight) };
            let mut aim = from.blend(to, follow).direction_or(from);
            let mut limit = forearm.dot(from);
            if underhand {
                // At the mouth the collar passes through the forearm's
                // line. Bend toward the eye to keep a stable plane as the
                // tube turns, taking more weight on the way into carry.
                let back = turn.inverse().turn(-eye.turn.forward());
                let normal = back.along_plane(forearm).direction_or(from);
                let flex = (51. + 16. * unwind) * DEG;
                let relaxed = forearm * cos(flex) + normal * sin(flex);
                aim = aim.blend(relaxed, settle).direction_or(from);
            } else if cp.grasp.at_mouth() {
                // Drop the far shoulder toward the coat. Keep a bend in
                // reserve even when the elbow and wrist line up in view.
                aim = aim.blend(to, settle).direction_or(from);
                limit = limit.min(1. - (0.54 + 0.18 * unwind) * settle);
            }
            if aim.dot(forearm) > limit {
                let normal = aim.along_plane(forearm).direction_or(from);
                aim = forearm * limit + normal * (1. - limit * limit).max(0.).sqrt();
            }
            let align = Quat::between(from, aim);
            for i in [upper, upper + 20] {
                pose.at[i] = elbow + align.turn(link);
                pose.turn[i] = align * pose.turn[i];
            }
        }
        if steep {
            // The guide can change sides quickly as the hand passes the
            // shoulder. Turn the upper sleeve about the solved elbow, so
            // easing the shoulder never pulls the wrist off the barrel.
            let previous = &mut jacket.shoulders[upper / 21];
            let to_eye = eye.turn.inverse() * turn;
            let target = to_eye * pose.turn[upper];
            let mut next = target;
            if let Some(old) = *previous {
                let angle = old.angle_to(target);
                let step = 600. * DEG * jacket.dt;
                if angle > step {
                    next = old.blend(target, step / angle);
                }
            }
            *previous = Some(next);
            pose.turn[upper] = to_eye.inverse() * next;
            pose.at[upper] =
                pose.at[upper + 1] + pose.turn[upper].turn(rig.rest[upper] - rig.rest[upper + 1]);
        }
        let at = root.at - eye.at + turn.turn(pose.at[upper]);
        if steep {
            // Let the clavicle rise with the elbow. Lead the jacket out
            // beside the camera instead of stretching it down to the waist.
            let elbow = root.at - eye.at + turn.turn(pose.at[upper + 1]);
            let shrug = smooth((eye.turn.inverse().turn(elbow).y + 0.32) / 0.62);
            let side_seam = eye.turn.turn(Vec3::new(side * 0.72, -0.12, -0.49));
            // Round the bottom corner of the view so the open end of the
            // panel stays outside the frame as it passes from bottom to side.
            // Keep the far shoulder in the lower corner while the near
            // arm goes high. A steeper tube needs more clavicle lift.
            let lift = shrug * weight * (1. - raised) * (1. - low * (0.85 - 0.25 * incline));
            hem = hem.blend(side_seam, lift) - eye.turn.forward() * (0.52 * lift * (1. - lift));
        }
        // Continue the near sleeve along the solved upper arm. Leave
        // some pull toward the collar for the rounded fold to absorb.
        let drape = if underhand { settle } else { lead };
        if drape > 0. {
            let out = turn.turn(pose.at[upper] - pose.at[upper + 1]);
            hem = hem.blend(at + out * 1.8, 0.8 * drape);
        }
        let back = hem - at;
        if steep || mount {
            // Split the bend between sleeve and jacket. Centre the
            // widest ring of the rounded fold on the shared pivot.
            let out = (pose.at[upper] - pose.at[upper + 1]).direction_or(Vec3::Z);
            let bisector = (out + turn.inverse().turn(back).direction_or(out)).direction_or(out);
            let fold = upper + 20;
            let wrap = weight * smooth(cp.reach.unwrap_or_default() / 0.45);
            let align = Quat::NONE.blend(Quat::between(out, bisector), wrap);
            pose.turn[fold] = align * pose.turn[upper];
            pose.at[fold] = pose.at[upper] - align.turn(out) * (0.070 * wrap);
        }
        // Carry the weave around the shoulder instead of letting it
        // roll independently with the camera. The panel in hands.py
        // uses local -Z along the arm and X across the cloth.
        let axis = (rig.rest[upper + 1] - rig.rest[upper]).direction_or(Vec3::Y);
        let across = axis.cross(Vec3::Z).direction_or(Vec3::X);
        let fold = turn * pose.turn[upper + 20] * Quat::from_axes(across, across.cross(axis), -axis);
        let out = fold.turn(Vec3::Z);
        scene.bodies.push(Body {
            id: named("jacket", upper as u64),
            at,
            mesh: jacket.mesh,
            turn: Quat::between(out, back.direction_or(out)) * fold,
            scale: Vec3::new(1., 1., back.length().max(0.01)),
            casts: false,
            ..Body::default()
        });
    }
}

struct CarryPose {
    kind: u32,
    clip: &'static Clip,
    seconds: f32,
    hands: Joint,
    part: Joint,
    grasp: Grasp,
    reaching: bool,
    distant: f32,
    shift: Vec3,
    reach: Option<f32>,
    support: Joint,
    seated: Option<Joint>,
    lowering: Option<(Joint, f32)>,
    pitch_gap: f32,
    contact: f32,
    cradle_tilt: Quat,
    cap: bool,
}

impl CarryPose {
    fn new(view: Joint, kind: u32, seconds: f32) -> Self {
        let clip = &CLIPS[if items::is_tube(kind) {
            2
        } else if matches!(kind, PART_FINDER_850 | PART_CMOS_CAMERA) {
            6
        } else {
            10
        }];
        let seconds = seconds % (clip.end() / 60.);
        let key = sample(clip.keys, seconds * 60.);
        let pitch = asin(view.turn.forward().y.clamp(-1., 1.));
        let tilt = pitch.clamp(-0.58, 0.04).min(pitch + 0.48);
        let hands = view.child(Vec3::ZERO, Quat::around(Vec3::X, tilt - pitch));
        let level = Quat::around(Vec3::X, -tilt);
        // Hold long tubes crosswise. Set each optical centre independently
        // of the file pivot (axis, rail sole, or bottom of the barrel).
        let part = if items::is_tube(kind) {
            let axis = match kind {
                PART_BIG_TUB_8 => 0.118,
                PART_BURROW_127 => 0.100,
                PART_MERIDIAN_8 => 0.146,
                _ => 0.,
            };
            let centre = key.at + Vec3::new(0., 0.206, 0.078);
            hands.child(centre, key.turn).child(-Vec3::Y * axis, Quat::NONE)
        } else if two_hands(kind) {
            let (seat, yaw) = match kind {
                // The adjacent pair of legs is only a sixth-turn from
                // the placement heading, avoiding a half-turn on release.
                PART_TRIPOD => (Vec3::new(0., 0.714, 0.074), PI / 3.),
                PART_DOB_BASE => (Vec3::new(0., 0.49, 0.142), 0.),
                PART_ALTAZ_HEAD => (Vec3::new(0.04, 0.14, 0.), 0.),
                PART_CW5 | PART_CW5_2 => (Vec3::ZERO, FRAC_PI_2),
                _ => (Vec3::new(0., 0.087, 0.), 0.),
            };
            hands.child(Vec3::new(0., -0.19, -0.461), level).child(-seat, Quat::around(Vec3::Y, yaw))
        } else {
            match kind {
                PART_CW15 | PART_CW25 => {
                    hands.child(Vec3::new(0.065, -0.16, -0.425), level * Quat::around(Vec3::Y, FRAC_PI_2))
                }
                PART_BAHTINOV => hands
                    .child(Vec3::new(-0.025, -0.15, -0.46), Quat::around(Vec3::X, 0.18))
                    .child(-MOUTH, Quat::NONE),
                PART_CMOS_CAMERA => hands.child(Vec3::new(0.105, -0.13, -0.43), Quat::around(Vec3::Y, -0.62)),
                PART_HAND_PAD => hands.child(Vec3::new(0.075, -0.116, -0.355), Quat::around(Vec3::X, -0.42)),
                PART_FILTER_MOON | PART_FILTER_UHC => {
                    hands.child(Vec3::new(0.08, -0.105, -0.33), Quat::around(Vec3::X, 0.37))
                }
                PART_RED_DOT | PART_STAR_DIAGONAL => {
                    hands.child(Vec3::new(0.095, -0.162, -0.414), Quat::around(Vec3::Y, 0.86))
                }
                _ => hands.child(key.at + Vec3::Y * 0.025, key.turn),
            }
        };
        Self {
            kind,
            clip,
            seconds,
            hands,
            part,
            grasp: Grasp::Front,
            reaching: false,
            distant: 0.,
            shift: Vec3::ZERO,
            reach: None,
            support: Joint::default(),
            seated: None,
            lowering: None,
            pitch_gap: (pitch - tilt).abs(),
            contact: 1.,
            cradle_tilt: Quat::NONE,
            cap: false,
        }
    }

    fn follow_transfer(&mut self, motion: &Transfer, item: GearItem) {
        self.grasp = motion.grasp;
        if let Some(lower) = motion.lowering {
            let opened = (motion.progress * lower.seconds - lower.plant).max(0.);
            let withdraw = motion.leave.max(ramped_travel((opened - 0.21) / (1.2 * lower.plant), 0.14));
            self.contact = 1. - 0.31 * (opened / 0.21).min(1.) - 0.69 * withdraw;
            self.contact = self.contact.min(1. - motion.leave);
            let load = if opened > 0. { lower.release.unwrap_or(motion.world) } else { motion.world };
            self.lowering = Some((load, withdraw));
            return;
        }
        if let Some(pickup) = motion.pickup {
            let elapsed = motion.pickup_time(pickup);
            let opening = (elapsed - pickup.seconds).max(0.);
            let time = if opening <= 0. {
                elapsed
            } else if let Some(retrace) = pickup.retrace {
                retrace - opening
            } else {
                self.contact = (1. - opening / RELEASE_TIME).max(0.);
                return;
            };
            self.reaching = true;
            let grip_time = pickup.reach - PRELOAD;
            // Finish the wrist turn outside the load. Approach the two
            // open grips together, then close the fingers in place.
            let pinch = self.grasp.pinch();
            const APPROACH: f32 = 0.155;
            let aligned = grip_time - pinch - APPROACH;
            let reach = ease_travel(time / aligned);
            let close = ease_travel((time - aligned) / APPROACH);
            self.contact = 0.71 * reach + 0.29 * smooth((time - grip_time + pinch) / pinch);
            let load = if opening > 0. { pickup.carry } else { motion.world };
            let grip = self.grasp.frame(load);
            let rotation = grip.turn * self.part.turn.inverse();
            self.reach = Some(reach);
            self.support = self.grasp.frame(motion.support);
            let relative = self.part.at - self.hands.at;
            self.hands.turn = rotation * self.hands.turn;
            self.part.turn = grip.turn;
            self.part.at = self.hands.at + rotation.turn(relative);
            let out = if self.kind == PART_BIG_TUB_8 { -Vec3::X } else { Vec3::Z };
            let arc = match self.grasp {
                Grasp::Cradle { .. } => Vec3::Y * 0.10,
                Grasp::Rear => Vec3::Y * 0.21,
                Grasp::Front => grip.turn.turn(out * 0.20 + Vec3::Y * 0.16),
            };
            self.shift = (grip.at - self.part.at) * reach
                + arc * (reach - close)
                + Vec3::Y * (4. * pickup.clearance * reach * (1. - reach));
            if time >= grip_time {
                self.contact = 1.;
                self.seated = Some(load);
            }
            self.cradle_tilt = motion.joints[0];
            return;
        }
        self.contact = motion.hand_lift(item.kind, item.state, self.pitch_gap);
        if is_heavy_item(item.kind) {
            let (offset, distant) = motion.pickup_offset(item.kind, item.state, self.part);
            // A reversal during the reach retraces it. Once the load is
            // between the hands, open outwards to clear the near rim.
            self.distant = if motion.releasing {
                let wrapped = smooth((motion.initial_lift - 0.49) / 0.04);
                distant * (1. - wrapped * smooth(motion.progress / 0.08))
            } else {
                distant
            };
            self.hands.at += offset * 0.65;
            self.part.at += offset;
            self.reaching = if item.state == STATE_CARRIED {
                motion.initial_lift == 0.
            } else {
                motion.initial_lift < 1.
            };
        }
        self.cradle_tilt = motion.joints[0];
    }

    fn lower_arms(&self, pose: &mut Pose, root: Joint, eye: Joint, load: Joint, withdraw: f32) {
        let two = two_hands(self.kind);
        // Transport the solved chains about the same grip as the
        // load. Leave a free hand (and its watch) in view space.
        let hold = self.grasp.frame(self.part);
        let turn = root.turn * IMPORT;
        let local = turn.inverse();
        let swing = local * (load.turn * hold.turn.inverse()).blend(Quat::NONE, withdraw) * turn;
        let pivot = transfer_pivot(self.kind);
        let from = local.turn(hold.child(pivot, Quat::NONE).at - root.at);
        let bottom = local.turn(load.child(pivot, Quat::NONE).at - root.at);
        let to = bottom.blend(from, withdraw);
        if !two {
            let out = local.turn(eye.turn.right())
                * (0.28 * smooth((load.at - hold.at).length() / 0.6) * (1. - withdraw));
            for at in &mut pose.at[..21] {
                *at -= out;
            }
        }
        for upper in [0, 21] {
            if upper == 0 && !two {
                continue;
            }
            let side = if upper == 0 { -1. } else { 1. };
            // Part the fingers first. Clear the barrel radially and
            // follow the two different leg directions on a tripod.
            let open = smooth((1. - self.contact - 0.15) / 0.17) * (1. - smooth(withdraw));
            let wide = smooth((1. - self.contact - 0.16) / 0.25) * (1. - smooth(withdraw));
            let clear = match self.kind {
                PART_TRIPOD => 0.16,
                PART_DOB_BASE => 0.,
                k if items::is_counterweight(k) => 0.,
                _ => 0.085,
            };
            let extra = if items::is_tube(self.kind) {
                local.turn(load.turn.turn(-Vec3::X)) * if upper == 0 { 0.10 * open } else { 0.22 * wide }
            } else if self.kind == PART_TRIPOD {
                let guide = local.turn(load.turn.turn(Vec3::new(side * 1.1, 0., side)));
                guide * (clear * wide)
            } else if self.kind == PART_CMOS_CAMERA {
                local.turn(load.turn.right()) * (0.06 * wide)
            } else if two {
                swing.turn(Vec3::X) * (-side * clear * open)
            } else {
                Vec3::ZERO
            };
            for i in upper..upper + 21 {
                pose.at[i] = to + swing.turn(pose.at[i] - from) + extra;
                pose.turn[i] = swing * pose.turn[i];
            }
            // On a large turn keep the elbows below the sightline
            // by rotating about the wrists, leaving both grips fixed.
            let across = smooth((hold.turn.angle_to(load.turn) - 1.65) / 0.95) * (1. - smooth(withdraw));
            if across > 0. && self.kind != PART_ALTAZ_HEAD {
                let bend = if items::is_tube(self.kind) {
                    0.56 * (1. - smooth((withdraw - 0.12) / 0.26))
                } else {
                    0.84
                };
                let tilt = Quat::around(local.turn(eye.turn.right()), -bend * across);
                let wrist = pose.at[upper + 4];
                for i in [upper, upper + 1, upper + 2, upper + 20] {
                    pose.at[i] = wrist + tilt.turn(pose.at[i] - wrist);
                    pose.turn[i] = tilt * pose.turn[i];
                }
            }
        }
    }

    fn root(&self, pose: &mut Pose, rig: &Skeleton, bone: impl Fn(&str) -> Option<usize>) -> Joint {
        let mut right =
            if self.cap { crate::grips::DUST_CAP } else { crate::grips::contact(self.kind, false) };
        if self.kind == PART_CMOS_CAMERA {
            // Seat the middle fingertip on the cylindrical housing.
            right.bends[2][0] -= 0.003 * smooth(self.contact);
        }
        if self.kind == PART_DOB_BASE && self.grasp == Grasp::Front {
            // Close the little finger against the handle without shifting
            // the recorded wrist seat or the other four pads.
            right.bends[4][0] += 0.0005 * smooth(self.contact);
        }
        if items::is_filter(self.kind) {
            // Seat the index pad on the rim and let the unloaded little
            // finger trail the ring finger as the pinch closes.
            right.bends[1][0] += 0.009;
            let pinch = smooth(self.contact);
            right.bends[3] = [-0.02, -0.08, -0.10].map(|a| a * pinch);
            right.bends[4] = [-0.04, -0.29, -0.25].map(|a| a * pinch);
        }
        let root = self.apply(pose, rig, &bone, right);
        if items::is_filter(self.kind) {
            // Adduct at the knuckle, leaving the thumb and index planted.
            let little = bone("RHand").unwrap() + 13;
            let axis = (IMPORT * self.hands.turn.inverse() * self.part.turn).turn(Vec3::Z);
            pose.turn(rig, little, Quat::around(axis, -0.085 * smooth(self.contact)));
        }
        root
    }

    // The near arm has to turn back towards its own side when looking
    // along the rocker. Fade the correction out on shallower lifts.
    fn end_on_reach(&self, alignment: f32) -> f32 {
        if self.grasp.steep_rear() && self.reach.is_some() {
            smooth((alignment - 0.97) / 0.03) * smooth((-self.support.turn.forward().y - 0.5) / 0.2)
        } else {
            0.
        }
    }

    // Seen down the mouth, the grips project onto the same flank.
    // Near vertical they already separate, so fade the low reach away.
    fn far_arm_path(&self, side: f32) -> (f32, f32) {
        let rise = -self.support.turn.forward().y;
        let under = self.end_on_reach(side) * (1. - smooth((rise - 0.87) / 0.11));
        (under, smooth((rise - 0.71) / 0.15))
    }

    // Sweep around the open end in screen space while the wrists turn.
    // Both offsets vanish before closing, so the seated grip stays rigid.
    fn clear_tube_mouth(&self, pose: &mut Pose, root: &mut Joint, eye: Joint, mix: f32) {
        let arc = 4. * mix * (1. - mix);
        let right = eye.turn.right();
        let side = right.dot(self.support.turn.right());
        let end_on = |alignment| smooth((alignment - 0.71) / 0.15);
        if !self.grasp.reversed() {
            root.at += right * (0.24 * end_on(-side) * arc);
            return;
        }

        // The right hand passes below the focuser on the return side.
        // As the barrel approaches vertical, the port moves above it.
        let upright = smooth((-self.support.turn.forward().y - 0.60) / 0.30);
        let (under, incline) = self.far_arm_path(side);
        let left = right * (-0.24 - 0.06 * under) - eye.turn.up() * ((0.36 - 0.07 * incline) * under);
        let path = if self.grasp.at_mouth() {
            // The near palm can scoop straight in from the lower right.
            right * 0.14 - eye.turn.up() * 0.15
        } else {
            // On a cross-body reach, stay high until the far wrist passes underneath.
            let lower = right * (-0.18 * end_on(side)) - eye.turn.up() * (0.22 - 0.12 * upright);
            let lead = self.end_on_reach(side) * smooth((mix - 0.22 + 0.16 * under) / (0.36 + 0.03 * under));
            lower + (right * 0.28 + eye.turn.up() * 0.34) * lead
        };
        root.at += left * arc;
        let offset = IMPORT.turn(root.turn.inverse().turn((path - left) * arc));
        for p in &mut pose.at[21..42] {
            *p += offset;
        }
    }

    fn separation(&self) -> f32 {
        let open = 1. - self.contact;
        if !self.reaching {
            return smooth(smooth(open) / 0.20) * 0.86;
        }
        // Tubes need radial clearance while the wrists are still turning.
        // The tripod legs require a wider sweep than the compact castings.
        match self.kind {
            kind if items::is_tube(kind) => (open * 3.5).min(0.86),
            PART_TRIPOD => smooth(smooth(open) / 0.225) * 0.77,
            _ => smooth(smooth(open) / 0.20) * 0.68,
        }
    }

    fn idle_blend(&self) -> (f32, f32) {
        if let Some(reach) = self.reach {
            return (1. - reach, 1. - reach);
        }
        if let Some((_, withdraw)) = self.lowering {
            return (withdraw, withdraw);
        }
        let open = 1. - self.contact;
        if !self.reaching {
            return (((smooth(open) - 0.11) / 0.89).clamp(0., 1.), ((open - 0.20) / 0.80).max(0.));
        }
        // Move into position first. A crosswise tube can require nearly
        // a half turn, so give it the full approach to roll the wrists.
        let remaining = |end: f32| (1. - self.contact / end).max(0.);
        let mix = remaining(0.71 + 0.29 * smooth(self.pitch_gap));
        let angle = match self.kind {
            PART_LARKSPUR_80 => remaining(0.97),
            kind if items::is_tube(kind) => open,
            kind if items::is_counterweight(kind) => remaining(0.84 + 0.16 * smooth(self.pitch_gap * 2.)),
            _ => mix,
        };
        (mix, angle)
    }

    // Wrist waypoints in the arm rig, relative to the scanned grip.
    // Lead with the fingertips under the distant load, then sweep around
    // the cheeks of a mount or over the top of the barrel before closing.
    fn approach_grip(&self, left: bool, spread: Vec3, travel: Vec3, path: Vec3) -> Vec3 {
        let early = |end: f32| ((end - self.contact) / (end - 0.63)).clamp(0., 1.);
        match self.kind {
            PART_HARMONIC_HEAD | PART_EQ_HEAD => {
                let (guide, side) = if self.kind == PART_HARMONIC_HEAD {
                    (Vec3::Y * 0.081 - spread * 0.027, travel * 0.46 + Vec3::new(0., 0.023, 0.020))
                } else {
                    (Vec3::Y * 0.030 - spread * 0.032, travel * 0.20 + Vec3::new(0., 0.012, 0.006))
                };
                let clear = 0.853;
                side.blend(guide, early(clear)) * ((1. - self.contact) / (1. - clear)).min(1.)
            }
            PART_DOB_BASE => path.blend(Vec3::Y * 0.058 - spread * 0.042, early(0.89)),
            PART_BIG_TUB_8 if left => path.blend(Vec3::new(0., 0.062, -0.045) - spread * 0.022, early(0.85)),
            _ => path,
        }
    }

    fn apply(
        &self,
        pose: &mut Pose,
        rig: &Skeleton,
        bone: impl Fn(&str) -> Option<usize>,
        right: crate::grips::Contact,
    ) -> Joint {
        let wrist = bone("RHand").unwrap();
        // Snapshot just the wrist chain before IK moves it.
        let source = std::array::from_fn::<_, 17, _>(|j| {
            let i = wrist - 1 + j;
            (pose.at[i] - pose.at[wrist], pose.turn[i])
        });
        let key = sample(self.clip.keys, 0.);
        let scan = key.turn.inverse() * IMPORT;
        let hands = self.hands;
        let local = IMPORT * hands.turn.inverse();
        let object = local * self.part.turn;
        let pair = two_hands(self.kind);
        let other = if pair { crate::grips::contact(self.kind, true) } else { right };
        for left in [false, true] {
            if left && !pair {
                continue;
            }
            let grip = if left { other } else { right };
            let hand = if left { bone("LHand").unwrap() } else { wrist };
            let upper = hand - 4;
            let sign = if left { 1. } else { -1. };
            let reflect = |v: Vec3| if left { Vec3::new(-v.x, v.y, v.z) } else { v };
            let (offset, turn) = self.grasp.contact(self.kind, left, grip);
            let locked = local.turn(self.part.at - hands.at) + object.turn(offset);
            let open = smooth(1. - self.contact);
            let centre = match self.kind {
                PART_BAHTINOV => MOUTH,
                PART_BIG_TUB_8 => Vec3::Y * 0.118,
                PART_MERIDIAN_8 => Vec3::Y * 0.146,
                PART_BURROW_127 => Vec3::Y * 0.100,
                PART_TRIPOD | PART_DOB_BASE | PART_ALTAZ_HEAD => Vec3::Y * offset.y,
                _ => Vec3::ZERO,
            };
            let away = object.turn((offset - centre).direction_or(Vec3::Y));
            let spread = Vec3::X * sign;
            let separation = self.separation();
            let lateral = object.turn(turn.turn(-spread));
            // Clear the yokes along the scanned pinch axis. On the camera
            // barrel and the tripod the pads part radially around the grip.
            let travel = match self.kind {
                PART_FILTER_MOON | PART_FILTER_UHC => object.turn(Vec3::new(0.08, -0.03, -0.02)),
                PART_BURROW_127 => object.turn(Vec3::new(-0.10, 0.037, 0.)),
                PART_BIG_TUB_8 if self.reaching => object.turn(Vec3::new(-0.08, sign * 0.06, 0.)),
                PART_LARKSPUR_80 if self.reaching => object.turn(Vec3::new(-0.10, -0.045, 0.)),
                PART_CMOS_CAMERA => away * 0.10,
                PART_TRIPOD => spread * 0.096,
                PART_EQ_HEAD | PART_ALTAZ_HEAD | PART_HARMONIC_HEAD | PART_CW25 | PART_CW15
                | PART_BAHTINOV => lateral * 0.10,
                _ => away * 0.079 + spread * 0.028,
            };
            // Slide in beside the tube. The deeper front grip has only
            // 12 mm under the fingers on level ground, so keep its curl.
            let scoop =
                self.kind == PART_BIG_TUB_8 && self.grasp == Grasp::Front && !left && self.reach.is_some();
            let path = if scoop {
                object.turn(Vec3::new(-0.10, -0.008, 0.)) * separation
            } else if self.grasp.supports(left) {
                let out = if self.grasp.at_mouth() {
                    Vec3::new(0.08, -0.17, 0.)
                } else if self.grasp.steep_rear() {
                    Vec3::new(-0.12, -0.17, 0.)
                } else {
                    Vec3::new(-0.13, 0.012, 0.)
                };
                object.turn(out) * separation
            } else if matches!(self.grasp, Grasp::Cradle { .. }) {
                // Open along the barrel as well when it is tilted, so
                // the high glove stays on its own side of the view.
                let spread = (0.36 * self.support.turn.forward().y.abs()).min(0.11);
                object.turn(Vec3::new(0., 0.11, -sign * spread)) * separation
            } else if self.grasp != Grasp::Front {
                spread * 0.17 * separation
            } else {
                travel * separation
            };
            let goal = locked
                + if self.reaching {
                    path.blend(self.approach_grip(left, spread, travel, path), self.distant)
                } else {
                    path
                };
            let pole = if self.grasp != Grasp::Front && self.kind == PART_BIG_TUB_8 {
                // Keep the upper arm below the barrel as the lower grip
                // turns into carry and the extended reach blends away.
                let height = if !left && self.grasp.at_mouth() { -0.12 } else { 0.19 };
                pose.at[upper] = goal + Vec3::new(sign * 0.08, height, -0.36);
                spread
            } else if items::is_filter(self.kind) {
                away * 1.5 + Vec3::new(-0.45, -0.64, -0.25)
            } else {
                Vec3::new(sign * (1.2 + 0.45 * open), -0.72, -0.25)
            };
            // The flank seats can lie beyond the original socket's reach.
            // Move the solved chain as a unit, preserving both link lengths.
            let solved = solve_arm(pose, rig, upper, goal, pole);
            let goal = if self.grasp != Grasp::Front {
                for i in [upper, upper + 1, upper + 2, upper + 3, upper + 20] {
                    pose.at[i] += goal - solved;
                }
                goal
            } else {
                solved
            };

            // Transport the recorded wrist, cuff and digits as a unit.
            // Mirror the bind frame too, so a mirrored curl remains a
            // proper rotation with the knuckles facing outwards.
            let mut orient = object * turn;
            if self.reaching && items::is_equatorial_mount(self.kind) {
                let reach = (self.contact / 0.62).min(1.)
                    * ((0.80 - self.contact) / 0.17).clamp(0., 1.)
                    * (1. - smooth(self.pitch_gap * 2.));
                orient = Quat::around(Vec3::X, -0.285 * reach * self.distant) * orient;
            }
            let mirror = |q: Quat| if left { Quat { x: q.x, y: -q.y, z: -q.z, w: q.w } } else { q };
            for (j, &(offset, rotation)) in source.iter().enumerate() {
                let to = hand - 1 + j;
                let q = mirror(scan * rotation);
                pose.turn[to] = (orient * q).normalized();
                let v = scan.turn(offset);
                pose.at[to] = goal + orient.turn(reflect(v));
            }
            let cradle = matches!(self.kind, PART_FINDER_850 | PART_CMOS_CAMERA);
            let axial = !items::is_tube(self.kind) && !cradle;
            let axis = if axial { Vec3::Y } else { Vec3::Z };
            let axis = orient.turn(axis) * -sign;
            let relax_grip = if scoop {
                0.
            } else if self.grasp == Grasp::Front {
                1.
            } else {
                smooth((open - 0.1) / 0.15)
            };
            for (digit, bends) in grip.bends.iter().enumerate() {
                // The EQ cradle sweeps around the fixed cheek plates. Let
                // each thumb swing clear by about 8 mm while the fingers
                // retain their purchase and the wrist stays registered.
                let clearance = if digit == 0 && items::is_equatorial_mount(self.kind) {
                    0.105 * smooth(self.cradle_tilt.x.abs() / 0.020)
                } else {
                    0.
                };
                let relax = match digit {
                    0 if axial => 0.23,
                    0 => 0.12,
                    _ if self.reaching && items::is_equatorial_mount(self.kind) => {
                        -0.43 + 0.20 * smooth((0.818 - self.contact) / 0.048)
                    }
                    _ if cradle => 0.23,
                    _ => -0.25,
                };
                for (j, angle) in bends.iter().enumerate().rev() {
                    let curl = angle + if j == 0 { clearance } else { 0. };
                    let ease = match self.kind {
                        PART_HARMONIC_HEAD | PART_EQ_HEAD if self.reaching => 0.065,
                        PART_ALTAZ_HEAD if self.reaching => 0.17,
                        PART_ALTAZ_HEAD => 0.14,
                        _ => 0.11,
                    };
                    let bend = curl + smooth(open / ease) * relax * 1.4 * relax_grip;
                    pose.turn(rig, hand + 1 + digit * 3 + j, Quat::around(axis, bend));
                }
            }
            // Guide the lower rim with the thumbs, then clear the shaft.
            if self.reaching && self.kind == PART_EQ_HEAD {
                let tuck = self.distant
                    * smooth((self.contact - 0.55) / 0.18)
                    * smooth((0.90 - self.contact) / 0.10);
                pose.turn(
                    rig,
                    hand + 1,
                    Quat::around(Vec3::Z, -sign * tuck * 0.36) * Quat::around(Vec3::Y, sign * tuck * 0.68),
                );
            }
        }
        hands
    }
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
    #[cfg_attr(not(test), allow(dead_code))]
    pub left: Option<[f32; 3]>,
}

impl Clip {
    fn end(&self) -> f32 {
        self.keys.last().unwrap()[0]
    }

    // The compressed skeleton and prop keys round independently. Translate
    // the skin root by the mean wrist residual at contact. Fade out beyond
    // import precision so an authored reach or release stays free.
    #[cfg(test)]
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
    let tuck = if i == 0 { TUBE_TUCK } else { Vec3::ZERO };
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
    Gesture { clip, key, seconds: frame / 60., hands, part, idle }
}

// The view arms and Rocketbox have the same fingers in different bind poses.
// Match the palm plane and curl each finger onto its recorded knuckles.
struct Sleeves {
    pose: Pose,
    root: Joint,
    weight: [f32; 2],
    torch_at: Option<Vec3>,
    compass: Option<Joint>,
}

impl Sleeves {
    fn follow(&self, pose: &mut Pose, rig: &Skeleton, body: &Moving, arms: &Moving, player: Joint) {
        let turn = player.turn.inverse() * self.root.turn * IMPORT;
        let offset = player.turn.inverse().turn(self.root.at - player.at);
        // As the stride pulls a shoulder back, tip the chest toward the
        // grip before spending the remaining clavicle travel.
        if let Some(spine) = body.bone("Bip01_Spine") {
            let mut lean = 0_f32;
            for (side, weight) in [("R", self.weight[0]), ("L", self.weight[1])] {
                let upper = body.bone(&format!("Bip01_{side}UpperArm")).unwrap();
                let hand = arms.bone(&format!("{side}Hand")).unwrap();
                let target = offset + turn.turn(self.pose.at[hand]);
                let reserve = target.distance(pose.at[upper]) - arm_reach(rig, upper) - 0.055;
                lean = lean.max(weight * reserve);
            }
            pose.turn(rig, spine, Quat::around(Vec3::X, -(lean * 2.6).min(0.25)));
        }
        for (side, weight, sign) in [("R", self.weight[0], 1.), ("L", self.weight[1], -1.)] {
            if weight <= 0. {
                continue;
            }
            // Both rigs store the same chains in order from upper arm to
            // little fingertip. Their offsets differ because of the torso.
            let upper = body.bone(&format!("Bip01_{side}UpperArm")).unwrap();
            let arm = arms.bone(&format!("{side}UpperArm")).unwrap();
            let target = |i: usize| offset + turn.turn(self.pose.at[arm + (i - upper)]);
            let mut raised = pose.clone();
            let elbow = upper + 1;
            let wrist = upper + 4;
            let goal = target(wrist);
            let bend = Vec3::new(sign * 0.45, -1., 0.4);
            let full = rig.rest[elbow].distance(rig.rest[upper]) + rig.rest[elbow].distance(rig.rest[wrist]);
            let limit = 0.98 * full;
            let delta = goal - raised.at[upper];
            let lean = (delta.length() - limit + 0.018).clamp(0., 0.095);
            if lean > 0. {
                raised.shift(rig, upper, delta.direction_or(Vec3::Z) * lean);
            }
            let goal = raised.at[upper] + (goal - raised.at[upper]).shortened_to(limit);
            raised.reach(rig, [upper, elbow], rig.rest[wrist], goal, bend);
            let finger = |n: usize| wrist + 1 + n * 3;
            let palm = |point: &dyn Fn(usize) -> Vec3| {
                Quat::facing(point(finger(2)) - point(wrist), point(finger(1)) - point(finger(4)))
            };
            let rotation = palm(&target) * palm(&|i| raised.at[i]).inverse();
            raised.turn(rig, wrist, rotation);
            for digit in 0..5 {
                for i in finger(digit)..finger(digit) + 2 {
                    let from = raised.at[i + 1] - raised.at[i];
                    let to = target(i + 1) - target(i);
                    raised.turn(rig, i, Quat::between(from.direction_or(Vec3::Y), to.direction_or(Vec3::Y)));
                }
            }
            pose.blend(&raised, weight);
        }
    }
}

// A polished front surface inside the existing steel frame, and soft light
// returned by the bedroom mirror from the two lamps behind the player.
fn mirrors(scene: &mut Scene, lights: HouseLights, glass: &mut Option<MeshId>) {
    const SILVER: Vec3 = Vec3::new(0.90, 0.92, 0.94);
    let eye = scene.eye.at.narrow();
    let bath = Vec3::new(-2.1, 1.79, -15.6) - eye;
    if bath.length() < 4. {
        scene.items.push(Item {
            id: named("vanity_glass", 0),
            at: bath,
            size: Vec3::new(0.002, 0.714, 0.814),
            color: SILVER,
            roughness: 0.05,
            metal: 1.,
            ..Item::default()
        });
    }
    let dresser = Vec3::new(-2.31, 1.78, -16.5) - eye;
    if dresser.length() >= 5. || dresser.x <= 0. {
        return;
    }
    // Match the forty-sided walnut frame. A separate flat optical surface
    // keeps the reflection sharp without changing the rest of the furniture.
    let mesh = *glass.get_or_insert_with(|| {
        let id = MeshId::made(0);
        let mut disc = Mesh::default();
        for i in 0..40 {
            let angle = TAU * i as f32 / 40.;
            disc.points.push(MeshPoint {
                at: Vec3::new(0., cos(angle), -sin(angle)) * 0.334,
                facing: -Vec3::X,
                color: SILVER,
                roughness: 0.05,
                metal: 1.,
                ..MeshPoint::default()
            });
            if i >= 2 {
                disc.order.extend([0, i - 1, i]);
            }
        }
        scene.meshes.push((id, Some(Packed::from(&disc).into())));
        id
    });
    scene.bodies.push(Body {
        id: named("dresser_glass", 0),
        at: dresser,
        mesh,
        casts: false,
        ..Body::default()
    });
    if lights.is_on(LIGHT_BED) {
        scene.lights.push(Light {
            id: named("dresser_bounce", 0),
            at: dresser + Vec3::new(-0.05, 0.30, 0.),
            way: -Vec3::X,
            cone: 1.4,
            reach: 2.4,
            color: Vec3::new(1., 0.85, 0.70),
            strength: 1.3,
            size: 0.34,
            air: 0.,
            shadows: false,
            ..Light::default()
        });
    }
}

#[derive(Default)]
struct Watch {
    raised: bool,
    progress: f32,
}

impl Watch {
    fn update(&mut self, free: bool, dt: f32) {
        let step = if free && self.raised { dt } else { -dt };
        self.progress = (self.progress + step / TOOL_TIME).clamp(0., 1.);
    }

    fn read(&self, pose: &mut Pose, rig: &Skeleton, arms: &Moving, camera: Joint) {
        let joint = |name| arms.bone(name).unwrap();
        let elbow = joint("LForearm");
        let wrist = joint("LHand");
        let across = (pose.at[wrist] - pose.at[elbow]).direction_or(Vec3::X);
        let thumb = pose.at[joint("LFinger1")] - pose.at[joint("LFinger4")];
        let frame = Quat::facing(across, -thumb);
        let target = camera.child(Vec3::new(-0.038, -0.046, -0.306), Quat::around(Vec3::Z, 0.32));
        let amount = smooth(self.progress);
        let desired = target.turn * Quat::facing(Vec3::X, Vec3::Y);
        let turn = Quat::NONE.blend(desired * frame.inverse(), amount);
        let goal = pose.at[wrist].blend(target.at, amount);
        let shoulder = joint("LUpperArm");
        let old = pose.turn[elbow];
        let pivot = pose.at[wrist];
        let bend = -(turn.turn(across));
        let ideal = goal + bend * rig.rest[elbow].distance(rig.rest[wrist]);
        let arm = ideal - pose.at[shoulder];
        let reserve = (arm.length() - rig.rest[shoulder].distance(rig.rest[elbow])).clamp(0., PROTRACTION);
        pose.at[shoulder] += arm.direction_or(Vec3::Z) * (reserve * amount);
        let goal = solve_arm(pose, rig, shoulder, goal, bend);
        // Roll about the solved forearm axis to present the dial.
        let axis = (goal - pose.at[elbow]).direction_or(across);
        let normal = pose.turn[elbow].turn(Vec3::new(-0.6843, 0.7149, -0.1437));
        let facing = (-camera.turn.forward()).along_plane(axis).direction_or(normal);
        let roll = Quat::between(normal.along_plane(axis).direction_or(facing), facing);
        let roll = Quat::NONE.blend(roll, amount);
        for turn in &mut pose.turn[elbow..wrist] {
            *turn = roll * *turn;
        }
        let rotation = pose.turn[elbow] * old.inverse();
        for i in wrist..wrist + 16 {
            pose.at[i] = goal + rotation.turn(pose.at[i] - pivot);
            pose.turn[i] = rotation * pose.turn[i];
        }
        let palm = Quat::facing(pose.at[joint("LFinger2")] - goal, -turn.turn(thumb));
        pose.turn(rig, wrist, Quat::NONE.blend(desired * palm.inverse(), amount));
    }

    // The 19:27 segments in arms.pack are rigid on the forearm
    // strap. Centre and axes measured on that mesh in bind space.
    fn face(pose: &Pose, rig: &Skeleton, arms: &Moving, root: Joint) -> Joint {
        let wrist = arms.bone("LForearm").unwrap();
        let centre = Vec3::new(-0.567655, 1.034487, -0.073112);
        let normal = Vec3::new(-0.6843, 0.7149, -0.1437);
        let top = Vec3::new(-0.3619, -0.1618, 0.9181);
        let at = pose.point(rig, wrist, centre + normal * 0.0004);
        root.child(IMPORT.turn(at), IMPORT * pose.turn[wrist] * Quat::facing(-normal, top))
    }

    fn display(scene: &mut Scene, pack: &Pack, face: Joint, minutes: u32) {
        let (Some(dial), Some(bar), Some(dot)) =
            (pack.mesh("watch_dial", 0.), pack.mesh("watch_seg", 0.), pack.mesh("watch_dot", 0.))
        else {
            return;
        };
        let mut draw = |id, mesh, at: Vec3, turn| {
            let part = face.child(at * 0.001, turn);
            scene.bodies.push(Body {
                id: named("watch", id),
                mesh,
                at: part.at,
                turn: part.turn,
                casts: false,
                ..Body::default()
            });
        };
        draw(0, dial, Vec3::ZERO, Quat::NONE);
        draw(1, dot, Vec3::new(0., 1.75, 0.15), Quat::NONE);
        draw(2, dot, Vec3::new(0., -1.75, 0.15), Quat::NONE);

        // A through G, clockwise from the top, with the centre last.
        const MASKS: [u8; 10] = [0x3f, 0x06, 0x5b, 0x4f, 0x66, 0x6d, 0x7d, 0x07, 0x7f, 0x6f];
        const BARS: [(f32, f32); 7] =
            [(0., 2.), (1., 1.), (1., -1.), (0., -2.), (-1., -1.), (-1., 1.), (0., 0.)];
        let digits = [minutes / 600, minutes / 60 % 10, minutes % 60 / 10, minutes % 10];
        let vertical = Quat::around(Vec3::Z, FRAC_PI_2);
        for (i, digit) in digits.into_iter().enumerate() {
            let x = [-10.2, -3.8, 3.8, 10.2][i];
            for (j, (dx, dy)) in BARS.into_iter().enumerate() {
                if MASKS[digit as usize] & (1 << j) != 0 {
                    let at = Vec3::new(x + dx * 2.25, dy * 2.25, 0.15);
                    draw(3 + (7 * i + j) as u64, bar, at, if dx == 0. { Quat::NONE } else { vertical });
                }
            }
        }
    }
}

// The first leg in eq_models.py runs from the +Z foot to the hinge.
// Match its X meridian so the clamp and tube share all 28 facets.
fn pad_cradle(tripod: Joint) -> Joint {
    let foot = Vec3::new(0., 0.017, 0.430);
    let hinge = Vec3::new(0., 0.876, 0.083);
    let axis = (hinge - foot).direction_or(Vec3::Y);
    tripod.child(foot + axis * 0.735, Quat::from_axes(Vec3::X, axis, Vec3::X.cross(axis)))
}

// A single camera-space frame for the housing, needle and left palm.
fn compass_case(progress: f32) -> Joint {
    let lift = smooth(progress);
    Joint {
        at: Vec3::new(-0.155, -0.38, -0.24).blend(Vec3::new(-0.140, -0.098, -0.285), lift),
        turn: Quat::around(Vec3::X, 0.88),
    }
}

fn grip_compass(pose: &mut Pose, rig: &Skeleton, arms: &Moving, case: Joint) -> Option<()> {
    // Start with the scanned palm-up cradle. Reorient the full chain of
    // knuckles, independently of the current idle, walk or right-hand clip.
    let cradle = Pose::of_take(rig, &arms.takes[arms.take("carry.dob")?], 0.);
    let joint = |name| arms.bone(name).unwrap();
    let wrist = joint("LHand");
    let thumb = joint("LFinger0");
    let goal = case.child(Vec3::new(-0.002, -0.0278, 0.066), Quat::NONE).at;
    let turn = case.turn * Quat::around(Vec3::Z, 0.13) * Quat::around(Vec3::X, 0.34) * IMPORT;
    // Only the welt and fingers travel with the case. Keep the
    // compass arm attached to the same socket as the equipment grips.
    let goal = solve_arm(pose, rig, joint("LUpperArm"), goal, Vec3::new(0.65, -1., 0.));
    for i in wrist - 1..wrist + 16 {
        pose.at[i] = goal + turn.turn(cradle.at[i] - cradle.at[wrist]);
        pose.turn[i] = turn * cradle.turn[i];
    }

    // Rotation vectors in the case frame, fitted to the skinned pads
    // against the 28 mm knurl and 13 mm high bezel. Leave the first
    // knuckles low and bring the pads back over the far edge. Start at
    // the tips so each bend follows the joint nearer the palm.
    let fingers = [
        ([-1.385574, 0.153638, 0.010157], [-0.30962, -0.05883, -0.587], [0.04455, -0.00996, 0.01097]),
        ([0.16216, 0.46141, -0.18161], [1.22015, 0.48312, -0.20985], [0.82738, -0.11087, 0.02483]),
        ([-0.10557, 0.0942, -0.05378], [1.27369, 0.32136, -0.09796], [0.93353, 0.01366, 0.01692]),
        ([-0.1629, -0.22104, -0.08478], [1.14292, 0.42582, -0.05435], [0.53642, -0.03563, -0.02692]),
        ([0.08619, -0.07592, -0.05686], [1.03756, 0.28509, -0.06943], [0.68637, 0.00544, 0.00716]),
    ];
    for (i, (base, middle, tip)) in fingers.into_iter().enumerate() {
        for (j, bend) in [base, middle, tip].into_iter().enumerate().rev() {
            let v = Vec3::from_array(bend);
            let axis = case.turn.turn(v.direction_or(Vec3::X));
            let joint = thumb + 3 * i + j;
            pose.turn(rig, joint, Quat::around(axis, v.length()));
        }
        // Ease the last curl in the bezel frame, after the base turns.
        if i > 0 {
            let axis = case.turn.turn(Vec3::X);
            pose.turn(rig, thumb + 3 * i + 2, Quat::around(axis, [0., -0.24, -0.28, -0.14, -0.14][i]));
            pose.turn(rig, thumb + 3 * i + 1, Quat::around(axis, [0., 0.063, 0.090, 0.05, 0.07][i]));
        }
    }
    Some(())
}

// Work in camera space. The hand and barrel travel together, even on
// reversal, with the tucked end of the stroke entirely below the view.
fn grip_torch(pose: &mut Pose, rig: &Skeleton, arms: &Moving, amount: f32) -> Option<Vec3> {
    let centre = Vec3::new(0.17, -0.34, -0.245).blend(Vec3::new(0.145, -0.122, -0.36), amount);
    let joint = |name| arms.bone(name).unwrap();
    let wrist = joint("RHand");
    let elbow = joint("RForearm");
    let clip = &CLIPS[10]; // carry.e32, its cylinder runs along local Y
    let key = sample(clip.keys, 0.);
    let curl = Pose::of_take(rig, &arms.takes[arms.take(clip.name)?], 0.);
    let grip = Quat::around(Vec3::Z, -1.55) * Quat::around(Vec3::X, -FRAC_PI_2);
    let turn = IMPORT * grip * key.turn.inverse() * IMPORT;
    let barrel = Vec3::new(0.0062, 0.003, -0.0015);
    let goal = IMPORT.turn(centre + grip.turn(Vec3::from_array(clip.right) - barrel));
    pose.reach(rig, [joint("RUpperArm"), elbow], rig.rest[wrist], goal, Vec3::new(-0.55, -1., 0.));
    pose.face(rig, wrist, turn * curl.turn[wrist], PI);

    // Close the 40 mm eyepiece grip onto the narrower 23 mm handle.
    // The thumb opposes the index, the little finger clears the tail cap.
    let axis = IMPORT.turn(-Vec3::Z);
    let thumb = joint("RFinger0");
    for (i, bend) in [-0.187, 0.194, 0.226, 0.22, -0.34].into_iter().enumerate() {
        let base = thumb + 3 * i;
        for (j, &rotation) in curl.turn[base..base + 3].iter().enumerate() {
            pose.face(rig, base + j, turn * rotation, PI);
        }
        pose.turn(rig, base, Quat::around(axis, bend));
        if i != 0 {
            pose.turn(rig, base + 1, Quat::around(axis, if i == 4 { 0.35 } else { 0.31 }));
            pose.turn(rig, base + 2, Quat::around(axis, 0.13));
        }
    }
    Some(centre)
}

// Both sockets end at the fixed collar. The eyepiece shoulders sit on
// the moving sleeve, with the 1.25-inch barrel inside it.
fn drawtube() -> Mesh {
    let mut mesh = Mesh::default();
    for i in 0..=40 {
        let angle = TAU * i as f32 / 40.;
        let radial = Vec3::new(cos(angle), 0., -sin(angle));
        let start = mesh.points.len() as u32;
        for (radius, height, facing) in [
            (0.0175, 0., radial),
            (0.0175, 0.05, radial),
            (0.0175, 0.05, Vec3::Y),
            (0.016, 0.05, Vec3::Y),
            (0.016, 0.05, -radial),
            (0.016, 0., -radial),
        ] {
            mesh.points.push(MeshPoint {
                at: radial * radius + Vec3::Y * height,
                facing,
                color: Vec3::new(0.58, 0.61, 0.64),
                metal: 0.88,
                roughness: 0.29,
                ..MeshPoint::default()
            });
        }
        if i > 0 {
            for a in [start, start + 2, start + 4] {
                mesh.order.extend([a - 6, a, a + 1, a - 6, a + 1, a - 5]);
            }
        }
    }
    mesh
}

fn glint(scene: &mut Scene, at: Vec3, color: Vec3, strength: f32) {
    scene.puffs.push(Puff {
        kind: PuffKind::Point,
        at,
        size: 0.008,
        color,
        alpha: 0.58,
        glow: 1.6 * strength,
        soft: 0.001,
        ..Puff::default()
    });
}

// Mirrors trace opaque geometry before the particle pass. Give the LED
// a real face and hide only the wearer's own lens from the main camera.
fn emitter(scene: &mut Scene, lens: &mut Option<MeshId>, id: u64, face: Joint, color: Vec3, hidden: bool) {
    let mesh = *lens.get_or_insert_with(|| {
        let mut disc = Mesh::default();
        for i in 0..24 {
            let angle = TAU * i as f32 / 24.;
            disc.points.push(MeshPoint {
                at: Vec3::new(cos(angle), -sin(angle), 0.) * 0.008,
                facing: -Vec3::Z,
                color: Vec3::new(1., 1., 1.),
                glow: 2.,
                roughness: 0.14,
                ..MeshPoint::default()
            });
            if i >= 2 {
                disc.order.extend([0, i - 1, i]);
            }
        }
        let mesh = MeshId::made(1);
        scene.meshes.push((mesh, Some(Packed::from(&disc).into())));
        mesh
    });
    scene.bodies.push(Body {
        id,
        mesh,
        at: face.at,
        turn: face.turn,
        tint: color,
        hidden,
        ..Body::default()
    });
}

impl Gear {
    /// Set a common rack position for previews. Live racks follow the replicated eyepieces.
    #[cfg_attr(not(test), allow(dead_code, reason = "Optional preview control in the private gear module"))]
    pub fn set_focus_mm(&mut self, mm: f32) {
        self.focus_mm = mm.clamp(items::FOCUS_MIN_MM, items::FOCUS_MAX_MM);
        self.focus_set = true;
    }

    pub fn set_watch_raised(&mut self, raised: bool) {
        self.watch.raised = raised;
    }

    pub fn set_compass_auto_raise(&mut self, auto_raise: bool) {
        self.compass_auto_raise = auto_raise;
    }

    pub fn set_smooth_eq(&mut self, eq: Option<(f32, f32)>) {
        self.smooth_eq = eq;
    }

    pub fn load(&mut self, models: &mut Models) {
        self.parts = models.pack("gear");
        self.parts.ask_all();
        self.eq_parts = models.pack("eq_gear");
        self.eq_parts.ask_all();
        self.accessories = models.pack("accessories");
        self.accessories.ask_all();
        self.fasteners = models.pack("fasteners");
        self.fasteners.ask_all();
        self.workshop = models.pack("workshop");
        self.workshop.ask_all();
        self.burrow = models.pack("burrow");
        self.burrow.ask_all();
        self.observatory_gear = models.pack("observatory_gear");
        self.observatory_gear.ask_all();
        self.harmonic = models.pack("harmonic");
        self.harmonic.ask_all();
        self.body = models.pack("body");
        self.body.ask("body");
        self.arms = models.pack("arms");
        self.arms.ask("arms");
        self.arms.ask("jacket");
    }

    pub fn pack(&self) -> Pack {
        self.parts.clone()
    }

    pub fn eq_pack(&self) -> Pack {
        self.eq_parts.clone()
    }

    pub fn accessories_pack(&self) -> Pack {
        self.accessories.clone()
    }

    pub fn arms_pack(&self) -> Pack {
        self.arms.clone()
    }

    pub fn fasteners_pack(&self) -> Pack {
        self.fasteners.clone()
    }

    pub fn workshop_pack(&self) -> Pack {
        self.workshop.clone()
    }

    pub fn burrow_pack(&self) -> Pack {
        self.burrow.clone()
    }

    pub fn observatory_gear_pack(&self) -> Pack {
        self.observatory_gear.clone()
    }

    pub fn harmonic_pack(&self) -> Pack {
        self.harmonic.clone()
    }

    fn draw_players(
        &mut self,
        session: &Session<Telescope>,
        now: f64,
        dt: f32,
        scene: &mut Scene,
        sleeves: Option<&Sleeves>,
        tools: FieldTools,
    ) {
        let Some(data) = self.body.moving("body") else { return };
        // Takes stream after the coarsest mesh. Never draw the bind pose.
        let [Some(idle), Some(walk), Some(run), Some(crouch)] =
            ["idle", "walk", "run", "crouch"].map(|name| data.take(name))
        else {
            return;
        };
        let rig = self.body_rig.get_or_insert_with(|| Skeleton::of(&data.bones));
        let headlamp = match (tools.headlamp_owned, tools.headlamp_mode) {
            (true, HEADLAMP_RED) => Some(CRIMSON),
            (true, HEADLAMP_WHITE) => Some(Vec3::new(0.95, 0.96, 1.)),
            _ => None,
        }
        .and_then(|color| data.bone("Bip01_Head").map(|joint| (joint, color)));
        self.players.retain(|&entity, _| session.world.has::<Walker>(entity));
        for (entity, (walker, legs)) in session.world.view::<(&Walker, &Legs)>() {
            let Some(spot) = session.shown(entity, now) else { continue };
            let eyes = legs.eyes;
            let at = (spot.at - scene.eye.at).narrow();
            let Some(mesh) = self.body.mesh("body", 0.) else { continue };
            let player = self.players.entry(entity).or_default();
            let speed = walker.velocity.along_plane(spot.turn.up()).length();
            if speed > 0.12 {
                player.walk(&data.takes, &[walk, run], speed);
                // Player wraps at the end. Wrap at the start too for a backward stride.
                if walker.velocity.dot(spot.turn.forward()) < -0.25 * speed
                    && let Some(active) = player.take()
                {
                    player.speed = -player.speed;
                    if player.at + dt * player.speed < 0. {
                        player.at += data.takes[active].seconds();
                    }
                }
            } else {
                player.play(idle, true);
            }
            let mut pose = player.step(rig, &data.takes, dt);
            let low = ((STAND_EYES - eyes) / (STAND_EYES - CROUCH_EYES)).clamp(0., 1.);
            if low > 0. {
                let take = &data.takes[crouch];
                let time = now.rem_euclid(f64::from(take.seconds())) as f32;
                pose.blend(&Pose::of_take(rig, take, time), low);
            }
            if entity == session.me
                && let Some(sleeves) = sleeves
                && let Some(arms) = self.arms.moving("arms")
            {
                sleeves.follow(&mut pose, rig, &data, &arms, Joint { at: spot.at.narrow(), turn: spot.turn });
            }
            if let Some((j, color)) = headlamp {
                let head = Joint { at: at + spot.turn.turn(pose.at[j]), turn: spot.turn * pose.turn[j] };
                let face = head.child(Vec3::new(0., 0.19, -0.15), Quat::NONE);
                let local = entity == session.me;
                emitter(scene, &mut self.lens, named("headlamp_lens", entity.to_bits()), face, color, local);
                if !local {
                    glint(scene, face.at + face.turn.forward() * 0.002, color, 1.);
                }
            }
            let first = scene.bones.len() as u32;
            scene.bones.extend(pose.bones(rig).map(|(turn, shift)| bone(turn, shift)));
            scene.bodies.push(Body {
                id: entity.to_bits(),
                mesh,
                at,
                turn: spot.turn,
                hidden: entity == session.me,
                casts: true,
                bones: first..scene.bones.len() as u32,
                ..Body::default()
            });
        }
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
        let lights = session
            .world
            .only::<HouseLights>()
            .map(|e| session.world.get_or_default::<HouseLights>(e))
            .unwrap_or_default();
        mirrors(scene, lights, &mut self.dresser_glass);
        let eye = Joint { at: scene.eye.at.narrow(), turn: scene.eye.turn };
        let walker = session.world.get_or_default::<Walker>(session.me);
        self.walking += ((walker.velocity.length() / 2.).min(1.) - self.walking) * (dt * 12.).min(1.);

        let mut gear: Vec<(Entity, Spot, GearItem)> =
            session.world.view::<(&Spot, &GearItem)>().map(|(e, (s, g))| (e, *s, *g)).collect();
        // Ease only the axial reading between replicated wheel steps. Both
        // meshes on a given rack must use the same sample in this frame.
        for (_, _, item) in &mut gear {
            if items::is_eyepiece(item.kind) {
                let rack = &mut self.rack_mm[usize::from(item.kind == PART_EYEPIECE_9)];
                if item.state != STATE_FITTED || self.focus_set {
                    *rack = None;
                } else {
                    let target = item.focus_mm.clamp(items::FOCUS_MIN_MM, items::FOCUS_MAX_MM);
                    let mm = rack.get_or_insert(target);
                    *mm += (target - *mm) * (dt * 24.).clamp(0., 1.);
                    item.focus_mm = *mm;
                }
            }
        }
        // Resolve mounts -> heads -> tubes -> diagonals -> eyepieces/cameras -> threaded filters so every child
        // follows its parent's interpolated pose in a single pass.
        gear.sort_unstable_by_key(|(e, _, g)| {
            let pass = match g.kind {
                PART_TRIPOD | PART_DOB_BASE => 0_u8,
                PART_EQ_HEAD | PART_HARMONIC_HEAD | PART_ALTAZ_HEAD => 1,
                PART_BIG_TUB_8 | PART_LARKSPUR_80 | PART_BURROW_127 | PART_MERIDIAN_8 | PART_CW5
                | PART_CW5_2 | PART_CW25 | PART_CW15 => 2,
                PART_STAR_DIAGONAL => 3,
                PART_FILTER_MOON | PART_FILTER_UHC => 5,
                _ => 4,
            };
            (pass, g.kind, *e)
        });
        self.transfers.retain(|e, _| gear.iter().any(|(entity, _, _)| e == entity));
        let carried = gear.iter().find(|(_, _, g)| g.state == STATE_CARRIED && g.holder == session.me);
        let customer = session.world.only::<telescope_shared::Customer>();
        let targeted_knob = if matches!(target.primary, Some(WorldTarget::CollimKnob(_))) {
            items::knob_hit(&session.world, eye.at, eye.turn.forward()).map(|hit| hit.0)
        } else {
            None
        };
        let mut carry_pose = if let Some((_, _, item)) = carried {
            self.cap.time = None;
            self.customer_cap.time = None;
            let view = self.carry.update(eye, walker, two_hands(item.kind), dt);
            let cp = CarryPose::new(view, item.kind, self.carry_time + dt);
            self.carry_time = cp.seconds;
            Some(cp)
        } else {
            self.carry_time = 0.;
            self.carry = CarryMotion::default();
            None
        };
        let mut releasing = None;

        let optics = items::rig_optics(&session.world).unwrap_or_default();
        let live_fasteners = items::rig_fasteners(&session.world).unwrap_or_default();
        let push_fastener = |scene: &mut Scene,
                             pack: &Pack,
                             id: FastenerId,
                             parent_j: Joint,
                             progress: f32,
                             interactive: bool,
                             parent_hl: Vec3| {
            let Some(mesh) = pack.mesh(fastener_mesh_name(id), 0.) else { return };
            let (local_anchor, local_axis) = items::fastener_local_anchor(id);
            let fp =
                fasteners::compute_pose(id, parent_j.at, parent_j.turn, local_anchor, local_axis, progress);
            let turn = items::fastener_world_turn(parent_j.turn, local_axis, fp.spin_rad);
            let hl = if interactive && target.primary == Some(WorldTarget::Fastener(id.as_u8())) {
                CYAN
            } else if !interactive {
                parent_hl
            } else {
                Vec3::ZERO
            };
            scene.bodies.push(Body {
                id: named("fastener", u64::from(id.as_u8())),
                mesh,
                at: fp.head_at - eye.at,
                turn,
                highlight: hl,
                ..Body::default()
            });
        };
        let field_tools = session
            .world
            .only::<FieldTools>()
            .map(|e| session.world.get_or_default::<FieldTools>(e))
            .unwrap_or_default();
        let mut live_eq = items::eq_setup(&session.world).unwrap_or_else(eq_sim::EqSetup::on_patio);
        let tripod_fitted = gear.iter().any(|(_, _, g)| g.kind == PART_TRIPOD && g.state == STATE_FITTED);
        let eq_head_fitted = gear.iter().any(|(_, _, g)| {
            items::is_equatorial_mount(g.kind) && g.state == STATE_FITTED && !g.parent.is_none()
        });
        let grabbing_eq = grab_tube.and_then(|(grab_e, _, grab_turn)| {
            gear.iter().find_map(|(e, _, g)| {
                (*e == grab_e && items::is_eq_tube(g.kind) && g.state == STATE_FITTED).then(|| {
                    session
                        .world
                        .get::<GearItem>(g.parent)
                        .filter(|p| items::is_equatorial_mount(p.kind))
                        .map(|p| (grab_turn, items::is_harmonic_mount(p.kind)))
                })?
            })
        });
        let smooth_dec_slide = if !tripod_fitted {
            self.mounts.reset_eq_all();
            optics.dec_slide_m
        } else {
            live_eq.level_x_deg = self.mounts.eq_level_x.update_linear(live_eq.level_x_deg, dt, 2.5);
            live_eq.level_z_deg = self.mounts.eq_level_z.update_linear(live_eq.level_z_deg, dt, 2.5);
            if eq_head_fitted {
                if let Some((smooth_az, smooth_lat)) = self.smooth_eq {
                    live_eq.polar_az_err_deg = self.mounts.eq_az_deg.snap(smooth_az);
                    live_eq.polar_alt_err_deg =
                        self.mounts.eq_lat_deg.snap(smooth_lat) - eq_sim::SITE_LAT_DEG;
                } else {
                    let s_az = self.mounts.eq_az_deg.update_deg(live_eq.azimuth_deg(), dt, 35.0);
                    let s_lat = self.mounts.eq_lat_deg.update_linear(live_eq.latitude_deg(), dt, 20.0);
                    live_eq.polar_az_err_deg = s_az;
                    live_eq.polar_alt_err_deg = s_lat - eq_sim::SITE_LAT_DEG;
                }
                let dec_slide = self.mounts.eq_dec_slide.update_linear(optics.dec_slide_m, dt, 0.08);
                live_eq.cw_pos = self.mounts.eq_cw_pos.update_linear(live_eq.cw_pos, dt, 0.18);
                if let Some((grab_turn, is_harmonic)) = grabbing_eq {
                    let cradle_turn = if is_harmonic {
                        items::harmonic_rig_pose(Vec3::ZERO, Quat::NONE, live_eq, dec_slide).cradle_turn
                    } else {
                        items::eq_rig_pose(Vec3::ZERO, Quat::NONE, live_eq, dec_slide).cradle_turn
                    };
                    let (ra, dec) =
                        items::solve_eq_angles(cradle_turn, grab_turn.forward(), live_eq.ra_angle_rad);
                    live_eq.ra_angle_rad = self.mounts.eq_ra.snap(ra);
                    live_eq.dec_angle_rad = self.mounts.eq_dec.snap(dec);
                } else {
                    live_eq.ra_angle_rad = self.mounts.eq_ra.update_linear(live_eq.ra_angle_rad, dt, 0.85);
                    live_eq.dec_angle_rad =
                        self.mounts.eq_dec.update_signed_rad(live_eq.dec_angle_rad, dt, 0.85);
                }
                dec_slide
            } else {
                self.mounts.reset_eq_head();
                optics.dec_slide_m
            }
        };
        let eq_lat_tilt = Quat::around(Vec3::X, (live_eq.latitude_deg() - 40.0) * eq_sim::DEG);
        let eq_ra_rot = Quat::around(items::eq_ra_axis(), live_eq.ra_angle_rad);
        let eq_dec_rot = Quat::around(items::eq_dec_axis(), live_eq.dec_angle_rad);
        let eq_cw_pos = live_eq.cw_pos;

        let fitted_eq_head_vis = gear
            .iter()
            .find(|(_, _, g)| {
                items::is_equatorial_mount(g.kind) && g.state == STATE_FITTED && !g.parent.is_none()
            })
            .map(|(head_e, head_spot, head_item)| {
                let tripod_at = session
                    .world
                    .get::<Spot>(head_item.parent)
                    .map_or(head_spot.at.narrow() - Vec3::Y * items::TRIPOD_TOP_HEIGHT, |s| s.at.narrow());
                let rig = if items::is_harmonic_mount(head_item.kind) {
                    items::harmonic_rig_pose(tripod_at, Quat::NONE, live_eq, smooth_dec_slide)
                } else {
                    items::eq_rig_pose(tripod_at, Quat::NONE, live_eq, smooth_dec_slide)
                };
                (*head_e, Joint { at: rig.head_at, turn: rig.head_turn })
            });

        let grabbed_info = grab_tube.and_then(|(tube_e, grab_az, grab_turn)| {
            gear.iter().find(|(e, _, _)| *e == tube_e).map(|(_, spot, item)| {
                (tube_e, item.kind, item.parent, grab_az, Joint { at: spot.at.narrow(), turn: grab_turn })
            })
        });

        // Smooth 60 FPS Dobsonian azimuth & altitude between 20 Hz snapshots.
        let smooth_dob = if let Some(&(tube_e, _, tube_item)) = gear
            .iter()
            .find(|(_, _, g)| g.kind == PART_BIG_TUB_8 && g.state == STATE_FITTED && !g.parent.is_none())
        {
            let (az, alt) = if let Some((ge, PART_BIG_TUB_8, _, grab_az, grab_j)) = grabbed_info
                && ge == tube_e
            {
                let grab_alt = asin(grab_j.turn.forward().y.clamp(-1.0, 1.0));
                (self.mounts.dob_az.snap(grab_az), self.mounts.dob_alt.snap(grab_alt))
            } else {
                (
                    self.mounts.dob_az.update_rad(tube_item.az, dt, 0.85),
                    self.mounts.dob_alt.update_linear(tube_item.alt, dt, 0.85),
                )
            };
            Some((tube_e, tube_item.parent, az, alt))
        } else {
            self.mounts.reset_dob();
            None
        };

        // Smooth 60 FPS Alt-Az head azimuth & saddle altitude between 20 Hz snapshots.
        let smooth_altaz = if let Some(&(head_e, _, head_item)) = gear
            .iter()
            .find(|(_, _, g)| g.kind == PART_ALTAZ_HEAD && g.state == STATE_FITTED && !g.parent.is_none())
        {
            let altaz_tube = gear.iter().find(|(_, _, g)| {
                g.state == STATE_FITTED && g.parent == head_e && items::is_altaz_tube(g.kind)
            });
            let (az, alt) = if let Some((_, _, tube_parent, grab_az, grab_j)) = grabbed_info
                && tube_parent == head_e
            {
                let grab_alt = asin(grab_j.turn.forward().y.clamp(-1.0, 1.0));
                (self.mounts.altaz_az.snap(grab_az), self.mounts.altaz_alt.snap(grab_alt))
            } else {
                let target_az = altaz_tube.map_or(head_item.az, |(_, _, g)| g.az);
                let target_alt = altaz_tube.map_or(0.0, |(_, _, g)| g.alt);
                (
                    self.mounts.altaz_az.update_rad(target_az, dt, 0.85),
                    self.mounts.altaz_alt.update_linear(target_alt, dt, 0.85),
                )
            };
            Some((head_e, az, alt))
        } else {
            self.mounts.reset_altaz();
            None
        };
        let mut bearings = BTreeMap::<Entity, (u32, Joint)>::new();
        let mut eq_joints = BTreeMap::<Entity, (Joint, Joint, f32)>::new();
        let mut altaz_joints = BTreeMap::<Entity, Joint>::new();
        let mut eyepiece_poses = BTreeMap::<Entity, (u32, Joint)>::new();
        let mut cradle = None;
        let finder_at = Vec3::new(-0.0179326, 0.1256525, -0.33);
        let finder_turn = Quat { x: 0.0, y: 0.0, z: 0.0749297, w: 0.9971888 }.normalized();
        let eye_at = Vec3::new(0.17417, -0.1243415, -0.43);
        let eye_turn = Quat { x: 0.0, y: 0.0, z: -0.8891106, w: 0.4576925 }.normalized();

        let blocker = carried.and_then(|(_, _, held)| {
            if target.primary.is_some() || !matches!(held.kind, PART_CMOS_CAMERA | PART_STAR_DIAGONAL) {
                return None;
            }
            let place = session.world.get::<Spot>(session.me)?.place;
            items::visual_back_blocker(
                &session.world,
                session.me,
                Spot { at: scene.eye.at, turn: eye.turn, place },
            )
        });
        for &(entity, spot, item) in &gear {
            let highlight = if blocker == Some(item.kind) {
                CRIMSON
            } else {
                highlight_for(target, entity, items::cap_on(&item))
            };
            let is_mine = carried.is_some_and(|(e, _, _)| *e == entity);
            let motion = self.transfers.entry(entity).or_default();
            motion.advance(item, session.me, dt);
            if motion.releasing && motion.progress < 1. {
                // Once put down, the load belongs to the world. Open and
                // draw the hands back early if the player leaves the spot.
                let origin = *motion.reach_view.get_or_insert(eye);
                let step = origin.at.distance(eye.at);
                let turn = origin.turn.angle_to(eye.turn);
                motion.leave = motion.leave.max(smooth((step.max(turn * 0.6) - 0.04) / 0.38));
            }
            let base_joint = if is_mine {
                motion.follow_walker(eye);
                carry_pose.as_ref().unwrap().part
            } else if let Some((tube_e, PART_BIG_TUB_8, _, _, tube_j)) = grabbed_info
                && entity == tube_e
            {
                tube_j
            } else if let Some((_, PART_BIG_TUB_8, tube_parent, grab_az, _)) = grabbed_info
                && entity == tube_parent
                && item.kind == PART_DOB_BASE
            {
                Joint { at: spot.at.narrow(), turn: Quat::around(Vec3::Y, -grab_az) }
            } else if let Some((tube_e, _, s_az, s_alt)) = smooth_dob
                && entity == tube_e
            {
                let turn =
                    Quat::around(Vec3::Y, -s_az) * Quat::around(Vec3::X, s_alt.clamp(-4.0 * DEG, 90.0 * DEG));
                Joint { at: spot.at.narrow(), turn }
            } else if let Some((_, dob_parent, s_az, _)) = smooth_dob
                && entity == dob_parent
                && item.kind == PART_DOB_BASE
            {
                Joint { at: spot.at.narrow(), turn: Quat::around(Vec3::Y, -s_az) }
            } else if item.state == STATE_LOOSE {
                // Plan the entire set-down from the server's landing spot.
                // The interpolator can still show the old carry height here.
                let shown = if motion.releasing && motion.progress < 1. {
                    spot
                } else {
                    session.shown(entity, now).unwrap_or(spot)
                };
                loose_pose(item.kind, Joint { at: shown.at.narrow(), turn: shown.turn })
            } else {
                Joint { at: spot.at.narrow(), turn: spot.turn }
            };
            let mut transfer = |target| {
                motion.world = motion.sample(item, target);
                motion.world
            };
            let attached = bearings.get(&item.parent).copied();
            let fitted_optic = if item.state == STATE_FITTED
                && (items::is_eyepiece(item.kind) || item.kind == PART_BARLOW_2X)
                && let Some((kind, tube)) = attached
            {
                let fitted = |g: &GearItem| g.state == STATE_FITTED && g.parent == item.parent;
                let has_diag = gear.iter().any(|(_, _, g)| fitted(g) && g.kind == PART_STAR_DIAGONAL);
                let socket = match kind {
                    PART_LARKSPUR_80 => {
                        if has_diag {
                            tube.child(LARKSPUR_VISUAL_BACK + STAR_DIAGONAL_EYEPIECE_SEAT, Quat::NONE)
                        } else {
                            tube.child(LARKSPUR_VISUAL_BACK, Quat::around(Vec3::X, FRAC_PI_2))
                        }
                    }
                    PART_BURROW_127 => {
                        if has_diag {
                            tube.child(BURROW_VISUAL_BACK + STAR_DIAGONAL_EYEPIECE_SEAT, Quat::NONE)
                        } else {
                            tube.child(BURROW_VISUAL_BACK, Quat::around(Vec3::X, FRAC_PI_2))
                        }
                    }
                    PART_MERIDIAN_8 => {
                        if has_diag {
                            tube.child(MERIDIAN_VISUAL_BACK + STAR_DIAGONAL_EYEPIECE_SEAT, Quat::NONE)
                        } else {
                            tube.child(MERIDIAN_VISUAL_BACK, Quat::around(Vec3::X, FRAC_PI_2))
                        }
                    }
                    _ => tube.child(eye_at, eye_turn),
                };
                let stacked = item.kind != PART_BARLOW_2X
                    && gear.iter().any(|(_, _, g)| fitted(g) && g.kind == PART_BARLOW_2X);
                let has_filter = items::is_eyepiece(item.kind)
                    && gear.iter().any(|(_, _, g)| {
                        items::is_filter(g.kind) && g.state == STATE_FITTED && g.parent == entity
                    });
                let focus = if self.focus_set {
                    self.focus_mm
                } else {
                    gear.iter()
                        .find(|(_, _, g)| fitted(g) && items::is_eyepiece(g.kind))
                        .map_or(NEUTRAL_MM, |(_, _, g)| g.focus_mm)
                };
                let delta = (focus - NEUTRAL_MM) * 0.001;
                let extension = NEUTRAL_MM * 0.001 + delta;
                if !stacked && extension > 0. && kind == PART_BIG_TUB_8 {
                    let mesh = *self.sleeve.get_or_insert_with(|| {
                        let mesh = MeshId::made(2);
                        scene.meshes.push((mesh, Some(Packed::from(&drawtube()).into())));
                        mesh
                    });
                    scene.bodies.push(Body {
                        id: named("drawtube", item.parent.to_bits()),
                        mesh,
                        at: socket.at - eye.at,
                        turn: socket.turn,
                        scale: Vec3::new(1., extension / 0.05, 1.),
                        ..Body::default()
                    });
                }
                let stack = if stacked { BARLOW_STACK_OFFSET } else { 0. };
                let filter_lift = if has_filter { items::FILTER_EYEPIECE_LIFT_Y } else { 0. };
                let extra = if kind == PART_BIG_TUB_8 {
                    extension + stack + filter_lift
                } else {
                    delta.clamp(-0.012, 0.025) + stack + filter_lift
                };
                Some(socket.child(Vec3::Y * extra, Quat::NONE))
            } else {
                None
            };

            match item.kind {
                PART_DOB_BASE => {
                    let rocker = transfer(base_joint);
                    let foot =
                        if item.state == STATE_FITTED { base_joint.turn.inverse() } else { Quat::NONE };
                    let foot = rocker.child(Vec3::ZERO, motion.articulation(0, foot));
                    for (id, name, pose) in [(3, "dobBase", foot), (4, "dobBase_ra", rocker)] {
                        if let Some(mesh) = self.parts.mesh(name, 0.) {
                            scene.bodies.push(Body {
                                id: named("equipment", id),
                                mesh,
                                at: pose.at - eye.at,
                                turn: pose.turn * IMPORT,
                                highlight,
                                ..Body::default()
                            });
                        }
                    }
                }
                PART_BIG_TUB_8 => {
                    let is_customer = Some(entity) == customer;
                    let cap_motion = if is_customer { &mut self.customer_cap } else { &mut self.cap };
                    let aimed = target.primary == Some(WorldTarget::Item(ItemAction::ToggleCap(entity)));
                    let cap_time = cap_motion.update(entity, items::cap_on(&item), aimed, dt);
                    let pivot = Vec3::Y * 0.118;
                    let pose =
                        transfer(if is_mine { base_joint } else { base_joint.child(-pivot, Quat::NONE) });
                    let tube_j = pose.child(pivot, Quat::NONE);
                    bearings.insert(entity, (item.kind, tube_j));
                    if !is_mine && item.state == STATE_FITTED {
                        let socket = tube_j.child(eye_at, eye_turn);
                        push_fastener(
                            scene,
                            &self.fasteners,
                            FastenerId::DobFocuserLock,
                            socket,
                            live_fasteners.get(FastenerId::DobFocuserLock),
                            true,
                            Vec3::ZERO,
                        );
                    }
                    // Render 3 physical rear primary mirror collimation knobs (`workshop.pack::collim_knob`)
                    // spaced at 0°, 120°, 240° flush on the rear mirror cell plate (collar at Z = 0, head +Z).
                    if let Some(knob_mesh) = self.workshop.mesh("collim_knob", 0.) {
                        let interactive = !is_mine
                            && (item.state == STATE_FITTED || items::on_workbench(&session.world, entity));
                        let condition =
                            session.world.get_or_default::<telescope_shared::TubeCondition>(entity);
                        for k in 0..telescope_shared::optics_sim::COLLIM_KNOB_COUNT {
                            let kp = items::collim_knob_pose_on_tube(
                                tube_j.at,
                                tube_j.turn,
                                k,
                                condition.primary()[k],
                            );
                            let knob_hl = if interactive
                                && targeted_knob == Some(entity)
                                && target.primary == Some(WorldTarget::CollimKnob(k as u8))
                            {
                                CYAN
                            } else if !interactive {
                                highlight
                            } else {
                                Vec3::ZERO
                            };
                            scene.bodies.push(Body {
                                id: named(
                                    if is_customer { "customer_knob" } else { "collim_knob" },
                                    k as u64,
                                ),
                                mesh: knob_mesh,
                                at: kp.head_at - eye.at,
                                turn: kp.turn,
                                highlight: knob_hl,
                                ..Body::default()
                            });
                        }
                    }
                    if let Some(mesh) = self.parts.mesh("dob", 0.) {
                        scene.bodies.push(Body {
                            id: if is_customer {
                                named("customer_dob", entity.to_bits())
                            } else {
                                named("equipment", 0)
                            },
                            mesh,
                            at: pose.at - eye.at,
                            turn: pose.turn * IMPORT,
                            highlight,
                            ..Body::default()
                        });
                    }
                    let cap = if let Some(t) = cap_time.filter(|_| carried.is_none()) {
                        let mut cp = CarryPose::new(eye, PART_BAHTINOV, t);
                        cp.cap = true;
                        let travel = smooth((t - CAP_REACH) / (CAP_SEAT - CAP_REACH));
                        let held = cp.part.child(MOUTH, Quat::NONE);
                        let aperture = pose.child(MOUTH, Quat::NONE);
                        cp.part = held.blend(aperture, travel).child(-MOUTH, Quat::NONE);
                        cp.contact = smooth(t / CAP_REACH) * (1. - smooth((t - CAP_SEAT) / TOOL_TIME));
                        let cap = cp.part;
                        carry_pose = Some(cp);
                        Some(cap)
                    } else {
                        items::cap_on(&item).then_some(pose)
                    };
                    if let Some(cap) = cap
                        && let Some(mesh) = self.parts.mesh("dob_cap", 0.)
                    {
                        // A stowed cap has no world target. While in transit it
                        // belongs to the hand and must not inherit the tube rim.
                        let (id, cap_hl) = if items::cap_on(&item) {
                            let aimed =
                                target.primary == Some(WorldTarget::Item(ItemAction::ToggleCap(entity)));
                            (
                                if is_customer {
                                    named("customer_cap", entity.to_bits())
                                } else {
                                    named("equipment", 6)
                                },
                                if aimed { AMBER } else { highlight },
                            )
                        } else {
                            (named("sleeves", 1), Vec3::ZERO)
                        };
                        scene.bodies.push(Body {
                            id,
                            mesh,
                            at: cap.at - eye.at,
                            turn: cap.turn * IMPORT,
                            highlight: cap_hl,
                            ..Body::default()
                        });
                    }
                }
                PART_FINDER_850 => {
                    let pose = if is_mine {
                        base_joint
                    } else if item.state == STATE_FITTED
                        && let Some((tube_k, tube_j)) = attached
                    {
                        match tube_k {
                            PART_BIG_TUB_8 => tube_j.child(finder_at, finder_turn),
                            PART_LARKSPUR_80 => tube_j.child(LARKSPUR_FINDER850_AT, LARKSPUR_FINDER_TURN),
                            PART_BURROW_127 => tube_j.child(BURROW_FINDER850_AT, LARKSPUR_FINDER_TURN),
                            PART_MERIDIAN_8 => tube_j.child(MERIDIAN_FINDER850_AT, LARKSPUR_FINDER_TURN),
                            _ => base_joint,
                        }
                    } else if item.state == STATE_FITTED {
                        base_joint
                    } else {
                        Joint {
                            at: base_joint.at + base_joint.turn.turn(-Vec3::Y * 0.044),
                            turn: base_joint.turn,
                        }
                    };
                    let pose = transfer(pose);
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
                PART_RED_DOT => {
                    let target_pose = if is_mine {
                        base_joint
                    } else if item.state == STATE_FITTED
                        && let Some((tube_k, tube_j)) = attached
                    {
                        match tube_k {
                            PART_BIG_TUB_8 => tube_j.child(DOB_FINDER_AT, DOB_FINDER_TURN.normalized()),
                            PART_LARKSPUR_80 => tube_j.child(LARKSPUR_RED_DOT_AT, LARKSPUR_FINDER_TURN),
                            PART_BURROW_127 => tube_j.child(BURROW_RED_DOT_AT, LARKSPUR_FINDER_TURN),
                            PART_MERIDIAN_8 => tube_j.child(MERIDIAN_RED_DOT_AT, LARKSPUR_FINDER_TURN),
                            _ => base_joint,
                        }
                    } else {
                        base_joint
                    };
                    let pose = transfer(target_pose);
                    if let Some(mesh) = self.accessories.mesh("red_dot", 0.) {
                        scene.bodies.push(Body {
                            id: named("accessory", 0),
                            mesh,
                            at: pose.at - eye.at,
                            turn: pose.turn,
                            highlight,
                            ..Body::default()
                        });
                    }
                }
                PART_EYEPIECE_32 | PART_EYEPIECE_9 => {
                    let is_9 = item.kind == PART_EYEPIECE_9;
                    let pose = transfer(fitted_optic.unwrap_or(base_joint));
                    eyepiece_poses.insert(entity, (item.state, pose));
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
                    let pose = if let Some(pose) = fitted_optic {
                        pose
                    } else if item.state == STATE_HOME {
                        Joint { at: base_joint.at + Vec3::Y * 0.009, turn: base_joint.turn }
                    } else {
                        base_joint
                    };
                    let pose = transfer(pose);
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
                    let pose = if is_mine {
                        base_joint
                    } else if item.state == STATE_FITTED
                        && let Some((tube_k, tube)) = attached
                        && items::accepts_bahtinov(tube_k)
                    {
                        if tube_k == PART_MERIDIAN_8 {
                            let mouth_local = items::front_aperture_for(&Spot::default(), PART_MERIDIAN_8);
                            tube.child(mouth_local - Vec3::new(0., 0.118, -0.575), Quat::NONE)
                        } else {
                            tube.child(-Vec3::Y * 0.118, Quat::NONE)
                        }
                    } else {
                        base_joint
                            .child(Vec3::ZERO, Quat::around(Vec3::X, FRAC_PI_2))
                            .child(-Vec3::new(0., 0.118, -0.575), Quat::NONE)
                    };
                    let pose = transfer(pose);
                    if let Some(mesh) = self.parts.mesh("bahtinov", 0.) {
                        scene.bodies.push(Body {
                            id: named("equipment", 8),
                            mesh,
                            at: pose.at - eye.at,
                            turn: pose.turn * IMPORT,
                            highlight,
                            ..Body::default()
                        });
                    }
                }
                PART_TRIPOD => {
                    let pose = if is_mine || item.state != STATE_FITTED {
                        base_joint
                    } else {
                        let base_turn = Quat::around(Vec3::Y, -item.az);
                        Joint { at: base_joint.at, turn: base_turn }
                    };
                    let pose = transfer(pose);
                    let has_pad_or_goto = gear.iter().any(|(_, _, g)| {
                        g.kind == PART_HAND_PAD && g.state == STATE_FITTED && g.parent == entity
                    }) || (optics.goto_plugged
                        && gear.iter().any(|(_, _, g)| {
                            items::is_equatorial_mount(g.kind)
                                && g.state == STATE_FITTED
                                && g.parent == entity
                        }));
                    if item.state == STATE_FITTED && has_pad_or_goto {
                        cradle = Some(pad_cradle(pose));
                    }
                    if let Some(mesh) = self.eq_parts.mesh("tripod", 0.) {
                        scene.bodies.push(Body {
                            id: named("equipment", 9),
                            mesh,
                            at: pose.at - eye.at,
                            turn: pose.turn,
                            highlight,
                            ..Body::default()
                        });
                    }
                }
                PART_EQ_HEAD => {
                    let target_head = if is_mine || item.state != STATE_FITTED {
                        base_joint
                    } else {
                        fitted_eq_head_vis.filter(|(he, _)| *he == entity).map_or(base_joint, |(_, j)| j)
                    };
                    let head_pose = transfer(target_head);
                    let [lat, ra, dec] = if item.state == STATE_FITTED {
                        [eq_lat_tilt, eq_ra_rot, eq_dec_rot]
                    } else {
                        [Quat::NONE; 3]
                    };
                    let cradle_pose = head_pose.child(items::EQ_PIVOT, motion.articulation(0, lat));
                    let ra_pose = cradle_pose.child(items::EQ_CROSS_FROM_PIVOT, motion.articulation(1, ra));
                    let saddle_pose = ra_pose.child(Vec3::ZERO, motion.articulation(2, dec));
                    if !is_mine && item.state == STATE_FITTED {
                        eq_joints.insert(entity, (ra_pose, saddle_pose, 0.184 - VIXEN_RAIL_OFFSET_Y));
                    }
                    // Compose in camera space to retain the sub-millimetre
                    // registration of the cradle and both shafts.
                    let head_at = head_pose.at - eye.at;
                    let cradle_at = head_at + head_pose.turn.turn(items::EQ_PIVOT);
                    let axis_at = cradle_at + cradle_pose.turn.turn(items::EQ_CROSS_FROM_PIVOT);
                    for (id, name, at, turn) in [
                        (10, "eq_head", head_at, head_pose.turn),
                        (16, "eq_cradle", cradle_at, cradle_pose.turn),
                        (14, "eq_ra", axis_at, ra_pose.turn),
                        (15, "eq_saddle", axis_at, saddle_pose.turn),
                    ] {
                        if let Some(mesh) = self.eq_parts.mesh(name, 0.) {
                            scene.bodies.push(Body {
                                id: named("equipment", id),
                                mesh,
                                at,
                                turn,
                                highlight,
                                ..Body::default()
                            });
                        }
                    }
                    if !is_mine && item.state == STATE_FITTED {
                        for id in FastenerId::PIER_BOLTS {
                            push_fastener(
                                scene,
                                &self.fasteners,
                                id,
                                head_pose,
                                live_fasteners.get(id),
                                true,
                                Vec3::ZERO,
                            );
                        }
                        for id in FastenerId::SADDLE_KNOBS {
                            push_fastener(
                                scene,
                                &self.fasteners,
                                id,
                                saddle_pose,
                                live_fasteners.get(id),
                                true,
                                Vec3::ZERO,
                            );
                        }
                        push_fastener(
                            scene,
                            &self.fasteners,
                            FastenerId::ClutchRa,
                            cradle_pose,
                            live_fasteners.get(FastenerId::ClutchRa),
                            true,
                            Vec3::ZERO,
                        );
                        push_fastener(
                            scene,
                            &self.fasteners,
                            FastenerId::ClutchDec,
                            ra_pose,
                            live_fasteners.get(FastenerId::ClutchDec),
                            true,
                            Vec3::ZERO,
                        );
                    } else {
                        // Keep the 2 gold saddle knobs and 2 clutch levers seated in their sockets
                        // when the EQ head is resting in the shed, carried, or loose.
                        for id in FastenerId::SADDLE_KNOBS {
                            push_fastener(scene, &self.fasteners, id, saddle_pose, 1.0, false, highlight);
                        }
                        push_fastener(
                            scene,
                            &self.fasteners,
                            FastenerId::ClutchRa,
                            cradle_pose,
                            0.0,
                            false,
                            highlight,
                        );
                        push_fastener(
                            scene,
                            &self.fasteners,
                            FastenerId::ClutchDec,
                            ra_pose,
                            0.0,
                            false,
                            highlight,
                        );
                    }
                }
                PART_HARMONIC_HEAD => {
                    let target_head = if is_mine || item.state != STATE_FITTED {
                        base_joint
                    } else {
                        fitted_eq_head_vis.filter(|(he, _)| *he == entity).map_or(base_joint, |(_, j)| j)
                    };
                    let head_pose = transfer(target_head);
                    let [lat, ra, dec] = if item.state == STATE_FITTED {
                        [eq_lat_tilt, eq_ra_rot, eq_dec_rot]
                    } else {
                        [Quat::NONE; 3]
                    };
                    let cradle_pose = head_pose.child(items::HARMONIC_PIVOT, motion.articulation(0, lat));
                    let ra_pose = cradle_pose.child(items::HARMONIC_RA_OFFSET, motion.articulation(1, ra));
                    let saddle_pose = ra_pose.child(Vec3::ZERO, motion.articulation(2, dec));
                    if !is_mine && item.state == STATE_FITTED {
                        eq_joints.insert(entity, (ra_pose, saddle_pose, items::HARMONIC_SADDLE_BED_Y));
                    }
                    // Compose in camera space to retain the sub-millimetre
                    // registration of the cradle and both shafts.
                    let head_at = head_pose.at - eye.at;
                    let cradle_at = head_at + head_pose.turn.turn(items::HARMONIC_PIVOT);
                    let axis_at = cradle_at + cradle_pose.turn.turn(items::HARMONIC_RA_OFFSET);
                    for (id, name, at, turn) in [
                        (33, "harmonic_head", head_at, head_pose.turn),
                        (34, "harmonic_cradle", cradle_at, cradle_pose.turn),
                        (35, "harmonic_ra", axis_at, ra_pose.turn),
                        (36, "harmonic_saddle", axis_at, saddle_pose.turn),
                    ] {
                        if let Some(mesh) = self.harmonic.mesh(name, 0.) {
                            scene.bodies.push(Body {
                                id: named("equipment", id),
                                mesh,
                                at,
                                turn,
                                highlight,
                                ..Body::default()
                            });
                        }
                    }
                    if !is_mine && item.state == STATE_FITTED {
                        for id in FastenerId::PIER_BOLTS {
                            push_fastener(
                                scene,
                                &self.fasteners,
                                id,
                                head_pose,
                                live_fasteners.get(id),
                                true,
                                Vec3::ZERO,
                            );
                        }
                    }
                }
                PART_CW5 | PART_CW5_2 | PART_CW25 | PART_CW15 => {
                    let mesh_id_num: u64 = match item.kind {
                        PART_CW5_2 => 30,
                        PART_CW25 => 31,
                        PART_CW15 => 32,
                        _ => 11,
                    };
                    let (slot_idx, stack_offset_m) =
                        if !is_mine && item.state == STATE_FITTED && !item.parent.is_none() {
                            let cws = items::fitted_cws(&session.world, item.parent);
                            let discs = items::fitted_cw_discs(&session.world, item.parent);
                            let offsets = items::cw_stack_offsets_m(&discs);
                            let idx = cws.iter().position(|&e| e == entity).unwrap_or(0);
                            (idx, offsets.get(idx).copied().unwrap_or(0.0))
                        } else {
                            (0, 0.0)
                        };
                    let target_pose = if is_mine || item.state != STATE_FITTED {
                        base_joint
                    } else if let Some(&(ra_j, _, _)) = eq_joints.get(&item.parent) {
                        let stack_shift = items::eq_dec_axis() * stack_offset_m;
                        ra_j.child(
                            items::eq_cw5_offset_at(eq_cw_pos) - items::eq_cross() - stack_shift,
                            items::eq_park_turn(),
                        )
                    } else {
                        base_joint
                    };
                    let pose = transfer(target_pose);
                    if let Some(mesh) = self.eq_parts.mesh(items::mesh_id(item.kind), 0.) {
                        scene.bodies.push(Body {
                            id: named("equipment", mesh_id_num),
                            mesh,
                            at: pose.at - eye.at,
                            turn: pose.turn,
                            highlight,
                            ..Body::default()
                        });
                    }
                    if !is_mine && item.state == STATE_FITTED && slot_idx == 0 {
                        push_fastener(
                            scene,
                            &self.fasteners,
                            FastenerId::CwLock,
                            pose,
                            live_fasteners.get(FastenerId::CwLock),
                            true,
                            Vec3::ZERO,
                        );
                    }
                }
                PART_LARKSPUR_80 => {
                    let target_pose = if is_mine || item.state != STATE_FITTED {
                        base_joint
                    } else if let Some(&(_, saddle_j, saddle_bed_m)) = eq_joints.get(&item.parent) {
                        let tube_turn = (saddle_j.turn * items::eq_park_turn()).normalized();
                        let seat_at = saddle_j.at
                            + saddle_j.turn.turn(items::eq_dec_axis() * saddle_bed_m)
                            + tube_turn.forward() * smooth_dec_slide;
                        let tube_at = seat_at + tube_turn.up() * items::vixen_rail_offset_y(item.kind);
                        Joint { at: tube_at, turn: tube_turn }
                    } else if let Some(&saddle_j) = altaz_joints.get(&item.parent) {
                        saddle_j.child(
                            ALTAZ_SADDLE_SEAT_LOCAL + Vec3::Y * items::vixen_rail_offset_y(item.kind),
                            Quat::NONE,
                        )
                    } else {
                        base_joint
                    };
                    let pose = transfer(target_pose);
                    bearings.insert(entity, (item.kind, pose));
                    if let Some(mesh) = self.eq_parts.mesh("larkspur80", 0.) {
                        scene.bodies.push(Body {
                            id: named("equipment", 12),
                            mesh,
                            at: pose.at - eye.at,
                            turn: pose.turn,
                            highlight,
                            ..Body::default()
                        });
                    }
                    if !is_mine && item.state == STATE_FITTED {
                        push_fastener(
                            scene,
                            &self.fasteners,
                            FastenerId::LarkFocuserLock,
                            pose,
                            live_fasteners.get(FastenerId::LarkFocuserLock),
                            true,
                            Vec3::ZERO,
                        );
                    }
                }
                PART_FILTER_MOON | PART_FILTER_UHC => {
                    let is_uhc = item.kind == PART_FILTER_UHC;
                    let acc_id = if is_uhc { 2 } else { 1 };
                    let mesh_name = if is_uhc { "uhc_filter" } else { "moon_filter" };
                    let target_pose = if is_mine {
                        base_joint
                    } else if item.state == STATE_FITTED
                        && let Some(&(ep_state, ep_pose)) = eyepiece_poses.get(&item.parent)
                    {
                        let offset = if ep_state == STATE_FITTED {
                            Vec3::Y * (items::FILTER_FITTED_OFFSET_Y - items::FILTER_EYEPIECE_LIFT_Y)
                        } else {
                            items::FILTER_FREE_OFFSET
                        };
                        ep_pose.child(offset, Quat::NONE)
                    } else {
                        base_joint
                    };
                    let pose = transfer(target_pose);
                    if let Some(mesh) = self.accessories.mesh(mesh_name, 0.) {
                        scene.bodies.push(Body {
                            id: named("accessory", acc_id),
                            mesh,
                            at: pose.at - eye.at,
                            turn: pose.turn,
                            highlight,
                            ..Body::default()
                        });
                    }
                }
                PART_HAND_PAD => {
                    let target_pose = if is_mine {
                        base_joint
                    } else if item.state == STATE_FITTED
                        && let Some(clamp) = cradle
                    {
                        clamp.child(Vec3::Z * 0.072, Quat::NONE)
                    } else if let Some(clamp) = cradle
                        && optics.goto_plugged
                    {
                        clamp.child(Vec3::Z * 0.072, Quat::NONE)
                    } else {
                        base_joint
                    };
                    let pose = transfer(target_pose);
                    if let Some(mesh) = self.accessories.mesh("hand_pad", 0.) {
                        scene.bodies.push(Body {
                            id: named("accessory", 3),
                            mesh,
                            at: pose.at - eye.at,
                            turn: pose.turn,
                            highlight,
                            ..Body::default()
                        });
                    }
                }
                PART_ALTAZ_HEAD => {
                    let head_target = if is_mine || item.state != STATE_FITTED {
                        base_joint
                    } else if let Some((head_e, s_az, _)) = smooth_altaz
                        && head_e == entity
                    {
                        Joint { at: spot.at.narrow(), turn: Quat::around(Vec3::Y, -s_az) }
                    } else {
                        base_joint
                    };
                    let head_pose = transfer(head_target);
                    let alt_rad = if !is_mine && item.state == STATE_FITTED {
                        if let Some((head_e, _, s_alt)) = smooth_altaz
                            && head_e == entity
                        {
                            s_alt
                        } else {
                            0.0
                        }
                    } else {
                        0.0
                    };
                    let (_, tilt) = items::altaz_saddle_pose(Vec3::ZERO, Quat::NONE, alt_rad);
                    let saddle_pose = head_pose.child(items::ALTAZ_PIVOT, motion.articulation(0, tilt));
                    if !is_mine && item.state == STATE_FITTED {
                        altaz_joints.insert(entity, saddle_pose);
                    }
                    if let Some(mesh) = self.burrow.mesh("altaz_head", 0.) {
                        scene.bodies.push(Body {
                            id: named("equipment", 20),
                            mesh,
                            at: head_pose.at - eye.at,
                            turn: head_pose.turn,
                            highlight,
                            ..Body::default()
                        });
                    }
                    if let Some(saddle_mesh) = self.burrow.mesh("altaz_saddle", 0.) {
                        scene.bodies.push(Body {
                            id: named("equipment", 29),
                            mesh: saddle_mesh,
                            at: saddle_pose.at - eye.at,
                            turn: saddle_pose.turn,
                            highlight,
                            ..Body::default()
                        });
                    }
                    if !is_mine && item.state == STATE_FITTED {
                        push_fastener(
                            scene,
                            &self.fasteners,
                            FastenerId::AltAzPierBolt,
                            head_pose,
                            live_fasteners.get(FastenerId::AltAzPierBolt),
                            true,
                            Vec3::ZERO,
                        );
                        push_fastener(
                            scene,
                            &self.fasteners,
                            FastenerId::AltAzTensionKnob,
                            head_pose,
                            live_fasteners.get(FastenerId::AltAzTensionKnob),
                            true,
                            Vec3::ZERO,
                        );
                        push_fastener(
                            scene,
                            &self.fasteners,
                            FastenerId::AltAzSaddleKnob,
                            saddle_pose,
                            live_fasteners.get(FastenerId::AltAzSaddleKnob),
                            true,
                            Vec3::ZERO,
                        );
                    } else {
                        // Keep the clutch lever & Vixen saddle clamp knob seated visually when in shed/carried/loose.
                        push_fastener(
                            scene,
                            &self.fasteners,
                            FastenerId::AltAzTensionKnob,
                            head_pose,
                            0.0,
                            false,
                            highlight,
                        );
                        push_fastener(
                            scene,
                            &self.fasteners,
                            FastenerId::AltAzSaddleKnob,
                            saddle_pose,
                            1.0,
                            false,
                            highlight,
                        );
                    }
                }
                PART_BURROW_127 => {
                    let target_pose = if is_mine || item.state != STATE_FITTED {
                        base_joint
                    } else if let Some(&(_, saddle_j, saddle_bed_m)) = eq_joints.get(&item.parent) {
                        let tube_turn = (saddle_j.turn * items::eq_park_turn()).normalized();
                        let seat_at = saddle_j.at
                            + saddle_j.turn.turn(items::eq_dec_axis() * saddle_bed_m)
                            + tube_turn.forward() * smooth_dec_slide;
                        let tube_at = seat_at + tube_turn.up() * items::vixen_rail_offset_y(item.kind);
                        Joint { at: tube_at, turn: tube_turn }
                    } else if let Some(&saddle_j) = altaz_joints.get(&item.parent) {
                        saddle_j.child(
                            ALTAZ_SADDLE_SEAT_LOCAL + Vec3::Y * items::vixen_rail_offset_y(item.kind),
                            Quat::NONE,
                        )
                    } else {
                        base_joint
                    };
                    let pose = transfer(target_pose);
                    bearings.insert(entity, (item.kind, pose));
                    if let Some(mesh) = self.burrow.mesh("burrow127", 0.) {
                        scene.bodies.push(Body {
                            id: named("equipment", 21),
                            mesh,
                            at: pose.at - eye.at,
                            turn: pose.turn,
                            highlight,
                            ..Body::default()
                        });
                    }
                }
                PART_MERIDIAN_8 => {
                    let target_pose = if is_mine || item.state != STATE_FITTED {
                        base_joint
                    } else if let Some(&(_, saddle_j, saddle_bed_m)) = eq_joints.get(&item.parent) {
                        let tube_turn = (saddle_j.turn * items::eq_park_turn()).normalized();
                        let seat_at = saddle_j.at
                            + saddle_j.turn.turn(items::eq_dec_axis() * saddle_bed_m)
                            + tube_turn.forward() * smooth_dec_slide;
                        let tube_at = seat_at + tube_turn.up() * items::vixen_rail_offset_y(item.kind);
                        Joint { at: tube_at, turn: tube_turn }
                    } else if let Some(&saddle_j) = altaz_joints.get(&item.parent) {
                        saddle_j.child(
                            ALTAZ_SADDLE_SEAT_LOCAL + Vec3::Y * items::vixen_rail_offset_y(item.kind),
                            Quat::NONE,
                        )
                    } else {
                        base_joint
                    };
                    let pose = transfer(target_pose);
                    bearings.insert(entity, (item.kind, pose));
                    if let Some(mesh) = self.observatory_gear.mesh("meridian8", 0.) {
                        scene.bodies.push(Body {
                            id: named("equipment", 22),
                            mesh,
                            at: pose.at - eye.at,
                            turn: pose.turn,
                            highlight,
                            ..Body::default()
                        });
                    }
                }
                PART_EYEPIECE_40 | PART_EYEPIECE_20 | PART_EYEPIECE_13 | PART_EYEPIECE_6 => {
                    let (id, mesh_opt) = match item.kind {
                        PART_EYEPIECE_40 => (23_u64, self.burrow.mesh("eyepiece_40", 0.)),
                        PART_EYEPIECE_20 => (24_u64, self.observatory_gear.mesh("eyepiece_20", 0.)),
                        PART_EYEPIECE_13 => (25_u64, self.observatory_gear.mesh("eyepiece_13", 0.)),
                        _ => (26_u64, self.burrow.mesh("eyepiece_6", 0.)),
                    };
                    let pose = if is_mine { base_joint } else { fitted_optic.unwrap_or(base_joint) };
                    let pose = transfer(pose);
                    eyepiece_poses.insert(entity, (item.state, pose));
                    if let Some(mesh) = mesh_opt {
                        scene.bodies.push(Body {
                            id: named("equipment", id),
                            mesh,
                            at: pose.at - eye.at,
                            turn: pose.turn,
                            highlight,
                            ..Body::default()
                        });
                    }
                }
                PART_STAR_DIAGONAL => {
                    let target_pose = if is_mine {
                        base_joint
                    } else if item.state == STATE_FITTED
                        && let Some((tube_k, tube_j)) = attached
                    {
                        match tube_k {
                            PART_BURROW_127 => tube_j.child(BURROW_VISUAL_BACK, Quat::NONE),
                            PART_MERIDIAN_8 => tube_j.child(MERIDIAN_VISUAL_BACK, Quat::NONE),
                            _ => tube_j.child(LARKSPUR_VISUAL_BACK, Quat::NONE),
                        }
                    } else {
                        base_joint
                    };
                    let pose = transfer(target_pose);
                    if let Some(mesh) = self.workshop.mesh("star_diagonal", 0.) {
                        scene.bodies.push(Body {
                            id: named("equipment", 27),
                            mesh,
                            at: pose.at - eye.at,
                            turn: pose.turn,
                            highlight,
                            ..Body::default()
                        });
                    }
                }
                PART_CMOS_CAMERA => {
                    let target_pose = if is_mine {
                        base_joint
                    } else if item.state == STATE_FITTED
                        && let Some((tube_k, tube_j)) = attached
                    {
                        match tube_k {
                            PART_BURROW_127 => tube_j.child(BURROW_VISUAL_BACK, Quat::NONE),
                            PART_MERIDIAN_8 => tube_j.child(MERIDIAN_VISUAL_BACK, Quat::NONE),
                            PART_LARKSPUR_80 => tube_j.child(LARKSPUR_VISUAL_BACK, Quat::NONE),
                            _ => tube_j.child(eye_at, eye_turn * Quat::around(Vec3::X, -FRAC_PI_2)),
                        }
                    } else {
                        base_joint
                    };
                    let pose = transfer(target_pose);
                    if let Some(mesh) = self.observatory_gear.mesh("cmos_camera", 0.) {
                        scene.bodies.push(Body {
                            id: named("equipment", 28),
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
            if is_mine {
                let cp = carry_pose.as_mut().unwrap();
                cp.follow_transfer(motion, item);
            } else if carried.is_none() && motion.releasing && motion.progress < 1. {
                let mut cp = CarryPose::new(eye, item.kind, 0.);
                cp.follow_transfer(motion, item);
                if motion.leave > 0. && motion.lowering.is_none() {
                    cp.contact *= 1. - motion.leave;
                    cp.shift = cp.shift * (1. - motion.leave);
                    if let Some(reach) = &mut cp.reach {
                        *reach *= 1. - motion.leave;
                    }
                    cp.seated = None;
                }
                if releasing.as_ref().is_none_or(|(t, _)| *t > motion.progress) {
                    releasing = Some((motion.progress, cp));
                }
            }
        }
        if let Some((_, cp)) = releasing {
            carry_pose = Some(cp);
        }

        // Customer repair tube on the shed workbench cradle + physical 1.25" Laser Collimator:
        // Whenever a repair job is active on the bench cradle and the player's own Big Tub 8 is not
        // resting in its home cradle, render the customer Newtonian tube resting horizontally on the
        // workbench cradle so the inserted laser collimator always seats 0.00 mm flush in its focuser.
        let ws = items::workshop_state(&session.world).unwrap_or_default();
        let bench_hl =
            if matches!(target.primary, Some(WorldTarget::Workbench)) { AMBER } else { Vec3::ZERO };
        let dob_home = items::spec(PART_BIG_TUB_8);
        let customer_tube_on_bench = ws.active_ticket().is_some()
            && matches!(ws.cradle(), CradleState::TubeOnBench | CradleState::PrimaryRemoved);
        let player_dob_at_home =
            gear.iter().any(|(_, _, g)| g.kind == PART_BIG_TUB_8 && g.state == STATE_HOME);
        if customer.is_none()
            && customer_tube_on_bench
            && !player_dob_at_home
            && let Some(dob_mesh) = self.parts.mesh("dob", 0.)
        {
            let cradle_pose =
                Joint { at: dob_home.home_at, turn: dob_home.home_turn }.child(-Vec3::Y * 0.118, Quat::NONE);
            scene.bodies.push(Body {
                id: named("workshop_tube", 0),
                mesh: dob_mesh,
                at: cradle_pose.at - eye.at,
                turn: cradle_pose.turn * IMPORT,
                highlight: bench_hl,
                ..Body::default()
            });
        }
        if let Some(laser_mesh) = self.workshop.mesh("laser_collimator", 0.) {
            use telescope_shared::story::{INSERTED, POWERED, TubeCondition};
            let inserted = customer.and_then(|tube| {
                let condition = session.world.get::<TubeCondition>(tube)?;
                let joint = bearings.get(&tube)?.1;
                (condition.laser & INSERTED != 0).then_some((joint, condition))
            });
            let seat = |joint: Joint| {
                joint.child(DOB_EYE_AT, DOB_EYE_TURN.normalized() * Quat::around(Vec3::X, -FRAC_PI_2))
            };
            let (laser_j, hits) = if let Some((joint, condition)) = inserted {
                // Rotate the barrel in its socket so the window faces the rear knobs.
                let laser = seat(joint).child(Vec3::ZERO, Quat::around(Vec3::Z, PI));
                (laser, (condition.laser & POWERED != 0).then(|| condition.laser_hits()))
            } else if customer.is_none() && ws.laser_inserted && ws.cradle() == CradleState::TubeOnBench {
                (seat(Joint { at: dob_home.home_at, turn: dob_home.home_turn }), ws.current_laser_hits().ok())
            } else {
                (Joint { at: SHED_WORKBENCH_LASER, turn: Quat::around(Vec3::Y, 0.45) }, None)
            };
            scene.bodies.push(Body {
                id: named("workshop_laser", 0),
                mesh: laser_mesh,
                at: laser_j.at - eye.at,
                turn: laser_j.turn,
                highlight: bench_hl,
                ..Body::default()
            });
            if let Some(hit) = hits.filter(|h| h.on_bullseye_face) {
                // workshop_models.py prints on the plane spanned by X and -(Y+Z)/√2.
                let [x, y] = hit.bullseye_face_mm;
                let tangent = (Vec3::Y + Vec3::Z) * std::f32::consts::FRAC_1_SQRT_2;
                let normal = (Vec3::Y - Vec3::Z) * std::f32::consts::FRAC_1_SQRT_2;
                let point =
                    LASER_COLLIMATOR_TARGET_CENTER + (Vec3::X * x - tangent * y + normal * 0.2) * 0.001;
                let target_world = laser_j.at + laser_j.turn.turn(point);
                scene.puffs.push(Puff {
                    kind: PuffKind::Point,
                    at: target_world - eye.at,
                    size: 0.0015,
                    color: Vec3::new(1.0, 0.06, 0.04),
                    alpha: 0.95,
                    glow: 2.2,
                    ..Puff::default()
                });
            }
        }

        // Field accessories in the shed and on the mount.
        if let Some(clamp) = cradle
            && let Some(mesh) = self.accessories.mesh("pad_cradle", 0.)
        {
            scene.bodies.push(Body {
                id: named("accessory", 5),
                mesh,
                at: clamp.at - eye.at,
                turn: clamp.turn,
                ..Body::default()
            });
        }

        // Wait for the previous grip to retract before borrowing the hand.
        self.torch_lift = if carry_pose.is_some() {
            0.
        } else {
            let step = if tools_flashlight(&field_tools) { dt } else { -dt };
            (self.torch_lift + step / 0.20).clamp(0., 1.)
        };
        if !tools_flashlight_owned(&field_tools)
            && self.torch_lift == 0.
            && let Some(mesh) = self.accessories.mesh("flashlight", 0.)
        {
            let flash_hl =
                if matches!(target.primary, Some(WorldTarget::Flashlight)) { AMBER } else { Vec3::ZERO };
            scene.bodies.push(Body {
                id: named("accessory", 4),
                mesh,
                at: tools::SHED_FLASHLIGHT - eye.at,
                turn: Quat::around(Vec3::Y, 0.35),
                highlight: flash_hl,
                glow: 0.,
                ..Body::default()
            });
        }

        // Physical brushed-brass pocket magnetic compass + live magnetically-rotating glowing red needle.
        let compass_owned = tools_compass_owned(&field_tools);
        let want_compass_up = compass_owned
            && (self.compass_auto_raise || (tools_compass_held(&field_tools) && carry_pose.is_none()))
            && !carry_pose.as_ref().is_some_and(|cp| two_hands(cp.kind));
        self.compass_lift = if !compass_owned || (carry_pose.is_some() && !want_compass_up) {
            0.
        } else {
            let step = if want_compass_up { dt } else { -dt };
            (self.compass_lift + step / 0.20).clamp(0., 1.)
        };
        let night_cfg = items::night_config(&session.world).unwrap_or_default();
        let watch_minutes = telescope_shared::guide::night_clock_minutes(lights.elapsed, &night_cfg);
        let sleeves = self.draw_sleeves(scene, eye, now, dt, carry_pose, watch_minutes);
        if !compass_owned && self.compass_lift == 0. {
            let bench_turn = Quat::around(Vec3::Y, tools::SHED_COMPASS_YAW);
            let bench_j = Joint { at: tools::SHED_COMPASS, turn: bench_turn };
            let compass_hl =
                if matches!(target.primary, Some(WorldTarget::Compass)) { AMBER } else { Vec3::ZERO };
            if let Some(mesh) = self.accessories.mesh("compass", 0.) {
                scene.bodies.push(Body {
                    id: named("accessory", 6),
                    mesh,
                    at: bench_j.at - eye.at,
                    turn: bench_j.turn,
                    highlight: compass_hl,
                    ..Body::default()
                });
            }
            if let Some(mesh) = self.accessories.mesh("compass_needle", 0.) {
                let needle_j = bench_j
                    .child(tools::COMPASS_NEEDLE_PIVOT, Quat::around(Vec3::Y, -tools::SHED_COMPASS_YAW));
                scene.bodies.push(Body {
                    id: named("accessory", 7),
                    mesh,
                    at: needle_j.at - eye.at,
                    turn: needle_j.turn,
                    highlight: compass_hl,
                    ..Body::default()
                });
            }
        } else if let Some(case_j) = sleeves.as_ref().and_then(|s| s.compass) {
            // Physically damped magnetic needle tracking World True North (-Z).
            let flat_fwd = eye.turn.forward().along_plane(Vec3::Y).direction_or(-Vec3::Z);
            let cam_yaw = atan2(-flat_fwd.x, -flat_fwd.z);
            let target_local_yaw = -cam_yaw;
            if !self.compass_needle_init || dt <= 0. {
                self.compass_needle_yaw = target_local_yaw;
                self.compass_needle_vel = 0.;
                self.compass_needle_init = true;
            } else {
                let steps = ((dt / 0.016).ceil() as u32).max(1);
                let h = dt / steps as f32;
                for _ in 0..steps {
                    let err = (target_local_yaw - self.compass_needle_yaw + PI).rem_euclid(TAU) - PI;
                    let accel = 42.0 * err - 9.2 * self.compass_needle_vel;
                    self.compass_needle_vel += accel * h;
                    self.compass_needle_yaw =
                        (self.compass_needle_yaw + self.compass_needle_vel * h + PI).rem_euclid(TAU) - PI;
                }
            }
            let needle_j =
                case_j.child(tools::COMPASS_NEEDLE_PIVOT, Quat::around(Vec3::Y, self.compass_needle_yaw));
            if let Some(mesh) = self.accessories.mesh("compass", 0.) {
                scene.bodies.push(Body {
                    id: named("accessory", 6),
                    mesh,
                    at: case_j.at - eye.at,
                    turn: case_j.turn,
                    casts: false,
                    ..Body::default()
                });
            }
            if let Some(mesh) = self.accessories.mesh("compass_needle", 0.) {
                scene.bodies.push(Body {
                    id: named("accessory", 7),
                    mesh,
                    at: needle_j.at - eye.at,
                    turn: needle_j.turn,
                    casts: false,
                    ..Body::default()
                });
            }
        }

        if self.torch_lift > 0. {
            let lift = smooth(self.torch_lift);
            let place = session.world.get_or_default::<Spot>(session.me).place;
            let at =
                sleeves.as_ref().and_then(|s| s.torch_at).unwrap_or_else(|| Vec3::new(0.145, -0.122, -0.36));
            let desired = eye.turn.turn(at + Vec3::new(0., 0., -0.075));
            let flash_at = crate::clamp_offset_against_solids(
                &session.world,
                place,
                eye.at,
                desired,
                0.03,
                What::layers(layer::SOLID).but(session.me),
            );
            scene.lights.push(Light {
                id: named("flashlight_beam", 0),
                at: flash_at,
                color: Vec3::new(1.0, 0.04, 0.015),
                strength: 3.4 * lift,
                reach: 8.5,
                way: eye.turn.forward(),
                cone: 34.0 * DEG,
                shadows: false,
                air: 0.0,
                lens: 0.75 * lift,
                size: 0.025,
                even: 0.85,
            });
        }
        self.draw_players(session, now, dt, scene, sleeves.as_ref(), field_tools);
    }

    fn draw_sleeves(
        &mut self,
        scene: &mut Scene,
        eye: Joint,
        now: f64,
        dt: f32,
        carry_pose: Option<CarryPose>,
        watch_minutes: u32,
    ) -> Option<Sleeves> {
        if !carry_pose.as_ref().is_some_and(|cp| cp.grasp.steep() && cp.reach.is_some()) {
            self.shoulders = [None; 2];
        }
        let raised = carry_pose.as_ref().map_or(0., |cp| cp.contact);
        let two = carry_pose.as_ref().is_some_and(|cp| two_hands(cp.kind));
        let compass = self.compass_lift > 0.;
        self.watch.update(!two && !compass, dt);
        let weight = [
            raised.max(smooth(self.torch_lift)),
            if compass {
                smooth(self.compass_lift)
            } else if two {
                raised
            } else {
                smooth(self.watch.progress)
            },
        ];
        let mesh = self.arms.mesh("arms", 0.)?;
        let data = self.arms.moving("arms").filter(|data| !data.bones.is_empty())?;
        let skeleton = self.skeleton.get_or_insert_with(|| Skeleton::of(&data.bones));
        let play = |name: &str, time: f32, looped: bool| {
            let take = &data.takes[data.take(name)?];
            let time = time * RATE;
            let sec = if looped { time % take.seconds() } else { time };
            Some(Pose::of_take(skeleton, take, sec))
        };
        let mut torch_at = None;
        let (mut pose, root) = if let Some(cp) = carry_pose {
            let mut pose = play(cp.clip.name, 0., false)?;
            let root = cp.root(&mut pose, skeleton, |name| data.bone(name));
            let (mix, angle) = cp.idle_blend();
            let mut blended = root.blend(eye, mix);
            if mix > 0. || (cp.reaching && angle > 0.) {
                let mut idle = play("idle", now as f32, true)?;
                if self.walking > 0.001 {
                    idle.blend(&play("walk", now as f32, true)?, self.walking);
                }
                let to_idle = IMPORT.inverse() * root.turn.inverse() * eye.turn * IMPORT;
                // Near a half turn the walk can put the wrist on opposite
                // sides of 180 degrees on successive frames. Choose the
                // midpoint once, in eye space, and keep it on reversal.
                if self.wrist_arc.is_none_or(|(kind, _)| kind != cp.kind) {
                    let half = [4, 25].map(|i| (to_idle.inverse() * pose.turn[i]).blend(idle.turn[i], 0.5));
                    self.wrist_arc = Some((cp.kind, half));
                }
                // Turn about the midpoint of the wrists. Orbiting the
                // eye instead adds nearly a metre on a half turn.
                let center = |p: &Pose| IMPORT.turn((p.at[4] + p.at[25]) * 0.5);
                let path = root.turn.turn(center(&pose)).blend(eye.turn.turn(center(&idle)), mix);
                blend_arms(&mut pose, &idle, skeleton, mix, angle, to_idle, self.wrist_arc.unwrap().1);
                if cp.reach.is_some() {
                    blended.at += path - blended.turn.turn(center(&pose));
                    if cp.grasp.steep() {
                        cp.clear_tube_mouth(&mut pose, &mut blended, eye, mix);
                    }
                }
            } else {
                self.wrist_arc = None;
            }
            let mut root = blended;
            root.at += cp.shift;
            if cp.shift.length_squared() > 0.000001 || (cp.grasp != Grasp::Front && cp.kind == PART_BIG_TUB_8)
            {
                let jacket =
                    Jacket { mesh: self.arms.mesh("jacket", 0.)?, shoulders: &mut self.shoulders, dt };
                extend_arms(&mut pose, skeleton, root, eye, &cp, scene, jacket);
            }
            if let Some(load) = cp.seated {
                // Express each rigid chain in the housing frame once the
                // fingers close. Avoid subtracting shed-scale coordinates
                // again for each wrist on every frame of the lift.
                let local = IMPORT * load.turn.inverse() * root.turn * IMPORT;
                for upper in [0, 21] {
                    let wrist = pose.at[upper + 4];
                    let grip = IMPORT.turn(cp.grasp.anchor(cp.kind, upper == 0));
                    for i in upper..upper + 21 {
                        pose.at[i] = grip + local.turn(pose.at[i] - wrist);
                        pose.turn[i] = local * pose.turn[i];
                    }
                }
                root = load;
            }
            if let Some((load, withdraw)) = cp.lowering {
                cp.lower_arms(&mut pose, root, eye, load, withdraw);
            }
            (pose, root)
        } else {
            self.wrist_arc = None;
            let mut pose = play("idle", now as f32, true)?;
            if self.walking > 0.001
                && let Some(walk) = play("walk", now as f32, true)
            {
                pose.blend(&walk, self.walking);
            }
            if self.torch_lift > 0.
                && let Some(mesh) = self.accessories.mesh("flashlight", 0.)
                && let Some(at) = grip_torch(&mut pose, skeleton, &data, smooth(self.torch_lift))
            {
                scene.bodies.push(Body {
                    id: named("accessory", 4),
                    mesh,
                    at: eye.turn.turn(at),
                    turn: eye.turn,
                    casts: false,
                    glow: 0.,
                    ..Body::default()
                });
                if self.torch_lift > 0.01 {
                    let strength = smooth(self.torch_lift);
                    glint(scene, eye.turn.turn(at + Vec3::new(0., 0., -0.062)), CRIMSON, strength);
                    // The view mesh skips mirror rays. Reflect the barrel
                    // and seat the LED on its glass, 79.6 mm from the grip.
                    let barrel = Joint { at: eye.turn.turn(at), turn: eye.turn };
                    scene.bodies.push(Body {
                        id: named("torch_reflection", 0),
                        mesh,
                        at: barrel.at,
                        turn: barrel.turn,
                        hidden: true,
                        glow: 0.,
                        ..Body::default()
                    });
                    let face = barrel.child(-Vec3::Z * 0.080, Quat::NONE);
                    emitter(scene, &mut self.lens, named("torch_lens", 0), face, CRIMSON, false);
                }
                torch_at = Some(at);
            }
            (pose, eye)
        };
        // A free arm hangs from the shoulder. Keep the elbow bend and
        // finger relaxation of the recorded clip as the other arm lifts.
        let mut relax = |upper, hand, amount| {
            let i = data.bone(upper).unwrap();
            let reach = pose.at[data.bone(hand).unwrap()] - pose.at[i];
            let down = Quat::between(reach.direction_or(-Vec3::Y), -Vec3::Y);
            pose.turn(skeleton, i, Quat::NONE.blend(down, amount));
        };
        if !two && !compass {
            relax("LUpperArm", "LHand", weight[0] * 0.76);
        }
        if compass && weight[0] == 0. {
            relax("RUpperArm", "RHand", weight[1] * 0.76);
        }
        let mut case_world = None;
        if compass {
            let case = compass_case(1.);
            let to_rig = IMPORT * root.turn.inverse();
            let local = Joint {
                at: to_rig.turn(eye.at - root.at + eye.turn.turn(case.at)),
                turn: to_rig * eye.turn * case.turn,
            };
            let wrist = data.bone("LHand")?;
            let idle = Joint { at: pose.at[wrist], turn: pose.turn[wrist] };
            let idle_cuff = idle.turn.inverse() * pose.turn[wrist - 1];
            let idle_twist = pose.turn[wrist - 2];
            let elbow = pose.at[wrist - 3] - pose.at[wrist - 4];
            grip_compass(&mut pose, skeleton, &data, local)?;
            // Raise the cupped hand about the wrist. Move the entire
            // compass, including the needle pivot, with the same rotation.
            let lift = smooth(self.compass_lift);
            let turn = idle.turn.blend(pose.turn[wrist], self.compass_lift);
            let delta = turn * pose.turn[wrist].inverse();
            let held = pose.at[wrist];
            let target = idle.at.blend(held, lift);
            let pole = elbow.blend(pose.at[wrist - 3] - pose.at[wrist - 4], lift);
            let cuff = pose.turn[wrist - 1];
            let goal = solve_arm(&mut pose, skeleton, wrist - 4, target, pole);
            pose.turn[wrist - 1] =
                turn * idle_cuff.blend(pose.turn[wrist].inverse() * cuff, self.compass_lift);
            pose.turn[wrist - 2] = idle_twist.blend(pose.turn[wrist - 2], lift);
            for i in wrist..wrist + 16 {
                pose.at[i] = goal + delta.turn(pose.at[i] - held);
                pose.turn[i] = delta * pose.turn[i];
            }
            let world = root.turn * IMPORT;
            case_world = Some(Joint {
                at: root.at + world.turn(goal + delta.turn(local.at - held)),
                turn: world * delta * local.turn,
            });
        } else if self.watch.progress > 0. && !two {
            let turn = root.turn * IMPORT;
            let camera = Joint { at: turn.inverse().turn(eye.at - root.at), turn: turn.inverse() * eye.turn };
            self.watch.read(&mut pose, skeleton, &data, camera);
            if self.watch.progress > 0.01 {
                let relative = Joint { at: root.at - eye.at, turn: root.turn };
                let face = Watch::face(&pose, skeleton, &data, relative);
                Watch::display(scene, &self.accessories, face, watch_minutes);
            }
        }
        let first = scene.bones.len() as u32;
        scene.bones.extend(pose.bones(skeleton).map(|(turn, shift)| bone(turn, shift)));
        scene.bodies.push(Body {
            id: named("sleeves", 0),
            casts: false, // Also excludes the first-person mesh from mirror rays.
            mesh,
            at: root.at - scene.eye.at.narrow(),
            turn: root.turn * IMPORT,
            bones: first..scene.bones.len() as u32,
            ..Body::default()
        });
        // The view wrists already include the idle blend. Finish the
        // body's handoff to them by the time the load reaches the palms.
        let mut weight = weight;
        if raised > 0. {
            weight[0] = smooth(raised / TRAVEL);
            if two {
                weight[1] = weight[0];
            }
        }
        Some(Sleeves { pose, root, weight, torch_at, compass: case_world })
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
        use das_movement::eyes;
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
            casts: false, // Also excludes the first-person mesh from mirror rays.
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
    #[test]
    fn transfers_leave_the_player_camera_untouched() {
        use das_client::View;
        let mut view = crate::TelescopeView { gear: field_gear(), ..Default::default() };
        let mut session = Session::new();
        let legs = Legs { height: 1.8, eyes: STAND_EYES, ..Legs::default() };
        session.me = session.world.spawn((Spot::default(), Walker::default(), legs));
        let entities = items::spawn_gear(&mut session.world, Entity::NONE);
        for spec in items::PARTS {
            let entity = entities[spec.kind as usize];
            for state in [STATE_HOME, STATE_CARRIED, STATE_FITTED, STATE_CARRIED, STATE_LOOSE] {
                let mut item = session.world.get_mut::<GearItem>(entity).unwrap();
                item.state = state;
                item.holder = if state == STATE_CARRIED { session.me } else { Entity::NONE };
                for tick in 0..=18 {
                    let t = tick as f32 / 60.;
                    view.left = 0.7 + t;
                    view.up = -0.85 + t;
                    let mut player = session.world.get_mut::<Spot>(session.me).unwrap();
                    player.at = Vec3::new(2. + t, 0., -5.).wide();
                    let expected =
                        das_movement::eyes_after(&player, &Walker::default(), &legs, view.left, view.up);
                    let camera = view.camera(&session, 0.).unwrap();
                    assert_eq!(camera.spot.at, expected.at);
                    assert_eq!(camera.spot.turn, expected.turn);
                    assert!(camera.spot.turn.right().y.abs() < 1e-6);
                    let mut scene = Scene::empty(das_render::Eye {
                        at: camera.spot.at,
                        turn: camera.spot.turn,
                        field_of_view: 1.,
                    });
                    view.gear.draw_items(&session, 0., 1. / 60., &mut scene, TargetInfo::default(), None);
                }
            }
        }
    }

    #[test]
    fn moving_idle_blends_keep_both_wrist_chains_continuous() {
        let mut gear = field_gear();
        let mut peak = (0., 0, 0, 0, 0.);
        for spec in items::PARTS {
            for (pitch, walking) in [(-1.45, 1.), (-0.3, 1.), (0., 0.), (0.96, 0.), (1.5, 1.), (0.7, 1.)] {
                let eye = Joint { at: Vec3::ZERO, turn: Quat::around(Vec3::X, pitch) };
                let dt = 1. / 60.;
                let mut scene =
                    Scene::empty(das_render::Eye { at: eye.at.wide(), turn: eye.turn, field_of_view: 1. });
                gear.walking = walking;
                let mut previous: Option<[Quat; 8]> = None;
                let mut motion = Transfer::default();
                for tick in 0..=42 {
                    let state = match tick {
                        0 => STATE_HOME,
                        1..=21 => STATE_CARRIED,
                        _ => STATE_LOOSE,
                    };
                    let item = GearItem { kind: spec.kind, state, ..GearItem::default() };
                    motion.advance(item, Entity::NONE, dt);
                    let cp = (state == STATE_CARRIED || motion.progress < 1.).then(|| {
                        let mut cp = CarryPose::new(eye, spec.kind, 0.);
                        cp.follow_transfer(&motion, item);
                        cp
                    });
                    let sleeves =
                        gear.draw_sleeves(&mut scene, eye, 0.7 + tick as f64 / 60., dt, cp, 0).unwrap();
                    let turns = [1, 2, 3, 4, 22, 23, 24, 25]
                        .map(|i| sleeves.root.turn * IMPORT * sleeves.pose.turn[i]);
                    if let Some(last) = previous {
                        for (i, (a, b)) in last.into_iter().zip(turns).enumerate() {
                            let d = a.angle_to(b) / DEG;
                            if d > peak.0 {
                                peak = (d, spec.kind, tick, i, pitch);
                            }
                        }
                    }
                    previous = Some(turns);
                }
            }
        }
        println!("peak moving wrist change {peak:?}");
        assert!(peak.0 < 18., "angle, kind, tick, joint, pitch {peak:?}");
    }

    #[test]
    fn mount_pivots_and_wrists_follow_the_rendered_root_through_transfers() {
        mount_transfers(true, false);
        mount_transfers(false, false);
        mount_transfers(false, true);
    }

    fn mount_transfers(near: bool, realtime: bool) {
        let mut gear = field_gear();
        load_pack(&gear.burrow, include_bytes!("../assets/burrow.pack"));
        load_pack(&gear.harmonic, include_bytes!("../assets/harmonic.pack"));
        let arms = gear.arms.moving("arms").unwrap();
        let mut session = Session::new();
        session.me = session.world.spawn((Walker::default(),));
        let entities = items::spawn_gear(&mut session.world, Entity::NONE);
        let tripod = entities[PART_TRIPOD as usize];
        session.world.get_mut::<GearItem>(tripod).unwrap().state = STATE_FITTED;
        if near || realtime {
            let z = if realtime { -6.35 } else { -5.26 };
            session.world.get_mut::<Spot>(tripod).unwrap().at = Vec3::new(2.023, 0.245, z).wide();
            // Start on the nearby bench. The initial shed spawn is metres
            // away and cannot be a wrist-lock fixture with rigid arms.
            for kind in [PART_EQ_HEAD, PART_HARMONIC_HEAD, PART_ALTAZ_HEAD] {
                let entity = entities[kind as usize];
                session.world.get_mut::<GearItem>(entity).unwrap().state = STATE_LOOSE;
                session.world.get_mut::<GearItem>(entity).unwrap().az = 0.;
                let mut spot = session.world.get_mut::<Spot>(entity).unwrap();
                spot.at = Vec3::new(2., 1.15, if realtime { -6.45 } else { -5.27 }).wide();
                spot.turn = Quat::NONE;
            }
        } else {
            session.world.get_mut::<Spot>(tripod).unwrap().at = Vec3::new(2., 0.04, -5.68).wide();
        }
        for (kind, id, links) in [
            (
                PART_EQ_HEAD,
                10,
                &[(10, 16, items::EQ_PIVOT), (16, 14, items::EQ_CROSS_FROM_PIVOT), (14, 15, Vec3::ZERO)][..],
            ),
            (
                PART_HARMONIC_HEAD,
                33,
                &[(33, 34, items::HARMONIC_PIVOT), (34, 35, items::HARMONIC_RA_OFFSET), (35, 36, Vec3::ZERO)]
                    [..],
            ),
            (PART_ALTAZ_HEAD, 20, &[(20, 29, items::ALTAZ_PIVOT)][..]),
        ] {
            let entity = entities[kind as usize];
            let mut peak = 0_f32;
            let mut grip = None;
            field_scene(&mut gear, &session, 1.);
            for state in [STATE_CARRIED, STATE_FITTED, STATE_CARRIED, STATE_LOOSE] {
                let picking = state == STATE_CARRIED;
                let mut item = session.world.get_mut::<GearItem>(entity).unwrap();
                item.state = state;
                item.parent = if state == STATE_FITTED { tripod } else { Entity::NONE };
                item.holder = if picking { session.me } else { Entity::NONE };
                items::sync_fitted_transforms(&mut session.world);
                let ticks = if realtime { 150 } else { 900 };
                for tick in 0..=ticks {
                    let dt = if realtime { 1. / 60. } else { 0.0028 };
                    let scene = field_scene(&mut gear, &session, dt);
                    let part = |i| body(&scene, named("equipment", i));
                    for &(parent, child, offset) in links {
                        let p = part(parent);
                        peak = peak.max((p.at + p.turn.turn(offset)).distance(part(child).at));
                    }
                    if !near {
                        // The home spawn can be across the shed. Follow the
                        // equipment only as far as the arm can reach.
                        for (upper, hand) in [("LUpperArm", "LHand"), ("RUpperArm", "RHand")] {
                            let at = |name| {
                                let i = arms.bone(name).unwrap();
                                on_arm(&scene, i, arms.bones[i].at)
                            };
                            assert!(at(upper).distance(at(hand)) < 0.485);
                        }
                    }
                    let progress = gear.transfers[&entity].progress;
                    if (picking && progress == 1.) || (!picking && progress == 0.) {
                        let root = part(id);
                        let wrists = ["LHand", "RHand"].map(|name| {
                            let i = arms.bone(name).unwrap();
                            root.turn.inverse().turn(on_arm(&scene, i, arms.bones[i].at) - root.at)
                        });
                        let reference = grip.get_or_insert(wrists);
                        for (w, r) in wrists.into_iter().zip(reference) {
                            assert!(
                                w.distance(*r) < 0.00005,
                                "wrist slipped on {kind} at tick {tick} of state {state}"
                            );
                        }
                    }
                    if progress == 1. && (realtime || tick >= 102) {
                        break;
                    }
                }
                assert_eq!(gear.transfers[&entity].progress, 1.);
            }
            println!("{} peak pivot error {:.3} mm", items::spec(kind).id, peak * 1000.);
            assert!(peak < 0.0005);
            assert!(peak * 1000. < 0.0005, "pivot error must round to 0.000 mm");
        }
    }

    #[test]
    fn early_lower_reverses_from_the_displayed_lift_and_load() {
        let mut session = Session::<Telescope>::new();
        let me = session.world.spawn((Walker::default(),));
        let mut motion = Transfer::default();
        let mut item = GearItem { kind: PART_TRIPOD, state: STATE_HOME, ..GearItem::default() };
        let shelf = Joint { at: Vec3::new(0., 0.04, -1.4), turn: Quat::NONE };
        let carry = CarryPose::new(Joint { at: Vec3::Y * STAND_EYES, turn: Quat::NONE }, item.kind, 0.).part;
        motion.advance(item, me, 0.);
        motion.world = shelf;
        item.state = STATE_CARRIED;
        item.holder = me;
        motion.advance(item, me, 0.);
        motion.advance(item, me, 0.2);
        motion.world = motion.sample(item, carry);
        let grip = motion.lift(item.state);
        let mut before = CarryPose::new(Joint::default(), item.kind, 0.);
        before.follow_transfer(&motion, item);
        assert!(grip > 0. && grip < 1.);
        item.state = STATE_LOOSE;
        item.holder = Entity::NONE;
        let floor = Joint { at: Vec3::new(0., 0.04, -0.78), turn: Quat::NONE };
        motion.advance(item, me, 0.);
        assert!((motion.lift(item.state) - grip).abs() < 1e-6);
        let mut after = CarryPose::new(Joint::default(), item.kind, 0.);
        after.follow_transfer(&motion, item);
        assert_eq!(after.hands.at, before.hands.at);
        assert_eq!(after.contact, before.contact);
        assert_eq!(motion.sample(item, floor).at, motion.world.at);
        let mut previous = grip;
        for _ in 0..16 {
            motion.advance(item, me, 1. / 60.);
            assert!(motion.lift(item.state) <= previous);
            previous = motion.lift(item.state);
        }
        assert_eq!(previous, 0.);
        assert_eq!(motion.sample(item, floor).at, floor.at);
        assert_eq!(motion.progress, 1.);
    }

    #[test]
    fn pickup_leaves_support_after_reach_and_fitting_finishes_along_the_socket_axis() {
        for part in items::PARTS {
            let mut motion = Transfer { progress: 0.10, ..Transfer::default() };
            let mut item = GearItem { kind: part.kind, state: STATE_CARRIED, ..GearItem::default() };
            let target = Joint { at: Vec3::new(0.1, 0.34, -0.14), turn: Quat::around(Vec3::X, 0.63) };
            if is_heavy_item(item.kind) {
                assert_eq!(motion.sample(item, target).at, motion.start.at);
                motion.progress = heavy_timing(item.kind).0 + 0.05;
            }
            let first = motion.sample(item, target);
            assert!(first.at.y > 0. && first.at.y < target.at.y);
            assert!(first.turn.angle_to(target.turn) < target.turn.angle_to(Quat::NONE));
            item.state = STATE_FITTED;
            if item.kind == PART_HAND_PAD {
                assert_eq!(approach(item.kind), Vec3::Y);
            }
            if items::is_ground_mount(item.kind) {
                continue;
            }
            let axis = target.turn.turn(approach(item.kind));
            let mut last = 0.035;
            for tick in 0..=20 {
                motion.progress = 1. - TRAVEL + TRAVEL * (0.8 + tick as f32 * 0.01);
                let j = motion.sample(item, target);
                let delta = j.at - target.at;
                assert!(delta.along_plane(axis).length() < 1e-6);
                assert!(delta.dot(axis) <= last && delta.dot(axis) >= -1e-6);
                last = delta.dot(axis);
                assert!(j.turn.right().dot(target.turn.right()) > 0.99999);
                if tick == 0 {
                    assert!((last - 0.034).abs() < 1e-6);
                }
            }
            assert_eq!(last, 0.);
        }
    }

    // Work in millimetres. A fingertip vertex can miss a thin rim
    // entirely even when an edge of its triangle goes through the metal.
    type Triangle = [Vec3; 3];

    fn edges([a, b, c]: Triangle) -> [(Vec3, Vec3); 3] {
        [(a, b), (b, c), (c, a)]
    }

    fn face_contains(tri: Triangle, n: Vec3, p: Vec3) -> bool {
        edges(tri).iter().all(|&(a, b)| (b - a).cross(p - a).dot(n) >= 0.)
    }

    fn pierces(p: Vec3, q: Vec3, face: Triangle, n: Vec3) -> bool {
        let d = (p - face[0]).dot(n);
        let e = (q - face[0]).dot(n);
        d * e < 0. && face_contains(face, n, p.blend(q, d / (d - e)))
    }

    fn crosses(a: Triangle, b: Triangle) -> bool {
        let n = (b[1] - b[0]).cross(b[2] - b[0]);
        edges(a).iter().any(|&(p, q)| pierces(p, q, b, n))
    }

    fn clearance(p: Vec3, tri: Triangle) -> f32 {
        let [a, b, c] = tri;
        let normal = (b - a).cross(c - a);
        if normal.length_squared() > 1e-10 && face_contains(tri, normal, p) {
            return (p - a).dot(normal).abs() / normal.length();
        }
        edges(tri)
            .iter()
            .map(|&(a, b)| {
                let u = ((p - a).dot(b - a) / (b - a).length_squared().max(1e-10)).clamp(0., 1.);
                p.distance(a.blend(b, u))
            })
            .fold(f32::INFINITY, f32::min)
    }

    struct Bounds {
        low: Vec3,
        high: Vec3,
        children: Option<Box<[Bounds; 2]>>,
    }

    impl Bounds {
        fn build(faces: &mut [Triangle]) -> Self {
            let mut low = faces[0][0];
            let mut high = low;
            for &v in faces.iter().flatten() {
                low = low.min(v);
                high = high.max(v);
            }
            let children = (faces.len() > 8).then(|| {
                let size = (high - low).to_array();
                let axis = (0..3).max_by(|&i, &j| size[i].total_cmp(&size[j])).unwrap();
                let centre = |t: &Triangle| (t[0] + t[1] + t[2]).to_array()[axis];
                faces.select_nth_unstable_by(faces.len() / 2, |a, b| centre(a).total_cmp(&centre(b)));
                let (a, b) = faces.split_at_mut(faces.len() / 2);
                Box::new([Self::build(a), Self::build(b)])
            });
            Self { low, high, children }
        }

        fn near(&self, faces: &[Triangle], low: Vec3, high: Vec3, visit: &mut impl FnMut(Triangle)) {
            let beyond = low.max(self.low) - high.min(self.high);
            if beyond.x > 0. || beyond.y > 0. || beyond.z > 0. {
                return;
            }
            if let Some(children) = &self.children {
                let (a, b) = faces.split_at(faces.len() / 2);
                children[0].near(a, low, high, visit);
                children[1].near(b, low, high, visit);
            } else {
                faces.iter().copied().for_each(visit);
            }
        }
    }

    fn contact_meshes() -> BTreeMap<String, Packed> {
        use std::io::Read;
        let mut meshes = BTreeMap::new();
        for file in [
            &include_bytes!("../assets/gear.pack")[..],
            include_bytes!("../assets/eq_gear.pack"),
            include_bytes!("../assets/accessories.pack"),
            include_bytes!("../assets/burrow.pack"),
            include_bytes!("../assets/observatory_gear.pack"),
            include_bytes!("../assets/workshop.pack"),
            include_bytes!("../assets/harmonic.pack"),
        ] {
            let mut raw = Vec::new();
            flate2::read::GzDecoder::new(file).read_to_end(&mut raw).unwrap();
            let mut names = Vec::new();
            for part in Arriving::default().more(&raw).unwrap() {
                match part {
                    Part::Contents(kit) => names = kit.shapes.into_iter().map(|s| s.name).collect(),
                    Part::Level { shape, level: 0, mesh } => {
                        meshes.insert(names[shape].clone(), mesh);
                    }
                    _ => {}
                }
            }
        }
        meshes
    }

    fn contact_faces(meshes: &BTreeMap<String, Packed>, name: &str) -> Vec<Triangle> {
        let mut faces = Vec::new();
        let mut add = |mesh: &str, offset: Vec3| {
            let m = &meshes[mesh];
            let turn = match mesh {
                "dob" | "dobBase" | "dobBase_ra" | "e32" | "e9" | "finder850" | "barlow2x" | "bahtinov"
                | "dob_cap" => IMPORT,
                _ => Quat::NONE,
            };
            let pts: Vec<_> = m
                .points
                .as_chunks::<POINT_BYTES>()
                .0
                .iter()
                .map(|v| {
                    let p = Vec3::from_array(std::array::from_fn(|i| {
                        f32::from_le_bytes(v[4 * i..][..4].try_into().unwrap())
                    }));
                    (offset + turn.turn(p)) * 1000.
                })
                .collect();
            faces.extend(m.order.as_chunks::<3>().0.iter().map(|t| t.map(|i| pts[i as usize])));
        };
        add(name, Vec3::ZERO);
        match name {
            "dobBase" => add("dobBase_ra", Vec3::ZERO),
            "altaz_head" => add("altaz_saddle", items::ALTAZ_PIVOT),
            "eq_head" => {
                add("eq_cradle", items::EQ_PIVOT);
                let cross = items::EQ_PIVOT + items::EQ_CROSS_FROM_PIVOT;
                add("eq_ra", cross);
                add("eq_saddle", cross);
            }
            "harmonic_head" => {
                add("harmonic_cradle", items::HARMONIC_PIVOT);
                let cross = items::HARMONIC_PIVOT + items::HARMONIC_RA_OFFSET;
                add("harmonic_ra", cross);
                add("harmonic_saddle", cross);
            }
            _ => {}
        }
        faces
    }

    #[test]
    fn full_resolution_skin_contacts_each_load_without_crossing_its_faces() {
        let gear = field_gear();
        let data = gear.arms.moving("arms").unwrap();
        let rig = Skeleton::of(&data.bones);
        let skin = arm_mesh();
        let meshes = contact_meshes();
        let mut failures = Vec::new();
        let parts = items::PARTS.map(|s| (s.kind, items::mesh_id(s.kind)));
        let extras =
            [(PART_BAHTINOV, "dob_cap"), (PART_FILTER_MOON, "solar_filter"), (PART_FILTER_MOON, "compass")];
        for (kind, name) in parts.into_iter().chain(extras) {
            let mut cp = CarryPose::new(Joint::default(), kind, 0.);
            cp.cap = name == "dob_cap";
            let mut pose = Pose::of_take(&rig, &data.takes[data.take(cp.clip.name).unwrap()], 0.);
            let root = if name == "compass" {
                cp.part = compass_case(1.);
                let case = Joint { at: IMPORT.turn(cp.part.at), turn: IMPORT * cp.part.turn };
                grip_compass(&mut pose, &rig, &data, case).unwrap();
                Joint::default()
            } else if name == "solar_filter" {
                cp.part = cp.hands.child(Vec3::new(0.04, -0.16, -0.46), Quat::NONE);
                cp.apply(&mut pose, &rig, |n| data.bone(n), crate::grips::SOLAR_CELL)
            } else {
                cp.root(&mut pose, &rig, |n| data.bone(n))
            };
            let points: Vec<_> = skinned(&skin.points, &rig, &pose)
                .map(|v| cp.part.turn.inverse().turn(root.at + root.turn.turn(v) - cp.part.at) * 1000.)
                .collect();
            if matches!(kind, PART_FILTER_MOON | PART_FILTER_UHC) && name == items::mesh_id(kind) {
                let little = data.bone("RHand").unwrap() + 13;
                let proximal = pose.at[little + 1] - pose.at[little];
                let middle = pose.at[little + 2] - pose.at[little + 1];
                let bend = atan2(proximal.cross(middle).length(), proximal.dot(middle)) / DEG;
                let spacing = pose.at[little + 2].distance(pose.at[little - 1]) * 1000.;
                println!("{name} little finger bend {bend:.3} deg, distal joint spacing {spacing:.3} mm");
                assert!(bend < 50., "{name} little finger hooked at {bend} degrees");
                assert!((16.0..21.0).contains(&spacing), "{name} ring/little spacing {spacing} mm");
            }
            let mut faces = contact_faces(&meshes, name);
            let tree = Bounds::build(&mut faces);
            let mut gaps = [[f32::INFINITY; 6]; 2];
            let mut hits = 0;
            let mut first = None;
            let vertices = skin.points.as_chunks::<POINT_BYTES>().0;
            for indices in skin.order.as_chunks::<3>().0 {
                let tri = indices.map(|i| points[i as usize]);
                let [a, b, c] = tri;
                let pad = Vec3::new(1., 1., 1.);
                let low = a.min(b).min(c) - pad;
                let high = a.max(b).max(c) + pad;
                tree.near(&faces, low, high, &mut |face| {
                    if crosses(tri, face) || crosses(face, tri) {
                        hits += 1;
                        first.get_or_insert((vertices[indices[0] as usize][32], a));
                    }
                    for (p, &i) in tri.iter().zip(indices) {
                        let joint = usize::from(vertices[i as usize][32]);
                        if (4..20).contains(&(joint % 21)) {
                            // Palm, thumb, index, middle, ring, little.
                            let group = (joint % 21 - 2) / 3;
                            let gap = &mut gaps[joint / 21][group];
                            *gap = gap.min(clearance(*p, face));
                        }
                    }
                });
            }
            println!("{name} crossings {hits} first {first:?}, gaps mm {gaps:.3?}");
            let mut ok = hits == 0;
            if kind == PART_MERIDIAN_8 {
                assert!(gaps[0][0] < 0.60, "left palm gap {} mm", gaps[0][0]);
            }
            let carrying = if name == "compass" {
                &gaps[..1]
            } else if two_hands(kind) {
                &gaps[..]
            } else {
                &gaps[1..]
            };
            for hand in carrying {
                ok &= hand.iter().filter(|&&g| g < 1.).count() >= 2;
                if items::is_tube(kind) {
                    ok &= hand[0] < 1.;
                }
                if name == "compass" {
                    ok &= hand.iter().all(|&gap| gap < 0.5);
                } else if items::is_filter(kind)
                    || items::is_eyepiece(kind)
                    || items::is_counterweight(kind)
                    || kind == PART_BAHTINOV
                {
                    let limit = if items::is_filter(kind) { 0.8 } else { 1. };
                    ok &= hand[1] < limit && hand[2] < limit;
                }
            }
            if !ok {
                failures.push(name);
            }
        }
        assert!(failures.is_empty(), "refit skinned grips for {failures:?}");
    }

    fn intersects(tri: Triangle, tree: &Bounds, faces: &[Triangle]) -> bool {
        let [a, b, c] = tri;
        let mut hit = false;
        tree.near(faces, a.min(b).min(c), a.max(b).max(c), &mut |other| {
            let [u, v, w] = other;
            let low = a.min(b).min(c).max(u.min(v).min(w));
            let high = a.max(b).max(c).min(u.max(v).max(w));
            if low.x <= high.x && low.y <= high.y && low.z <= high.z {
                hit |= crosses(tri, other) || crosses(other, tri);
            }
        });
        hit
    }

    fn first_crossing(mesh: &Packed, points: &[Vec3], tree: &Bounds, faces: &[Triangle]) -> Option<u8> {
        let vertices = mesh.points.as_chunks::<POINT_BYTES>().0;
        for indices in mesh.order.as_chunks::<3>().0 {
            let tri = indices.map(|i| points[i as usize]);
            if intersects(tri, tree, faces) {
                return Some(vertices[indices[0] as usize][32]);
            }
        }
        None
    }

    #[test]
    fn fitting_clears_the_castings_and_accessory_rims() {
        let mesh = arm_mesh();
        let mut gear = field_gear();
        let rig = Skeleton::of(&gear.arms.moving("arms").unwrap().bones);
        let mut samples = 0;
        let meshes = contact_meshes();
        let mut failures = Vec::new();
        for kind in [
            PART_EQ_HEAD,
            PART_ALTAZ_HEAD,
            PART_HARMONIC_HEAD,
            PART_DOB_BASE,
            PART_MERIDIAN_8,
            PART_LARKSPUR_80,
            PART_CW5,
            PART_CW5_2,
            PART_CMOS_CAMERA,
            PART_CW25,
            PART_BAHTINOV,
            PART_TRIPOD,
            PART_BIG_TUB_8,
            PART_BURROW_127,
            PART_FILTER_MOON,
            PART_FILTER_UHC,
        ] {
            let name = items::mesh_id(kind);
            let mut faces = contact_faces(&meshes, name);
            let root_faces = meshes[name].order.len() / 3;
            let mut moving = faces.split_off(root_faces);
            let static_tree = Bounds::build(&mut faces);
            let moving_tree = (!moving.is_empty()).then(|| Bounds::build(&mut moving));
            let eq = eq_sim::EqSetup::on_patio();
            let yaw = if items::is_equatorial_mount(kind) {
                -eq.polar_az_err_deg * DEG
            } else if kind == PART_ALTAZ_HEAD {
                -213. * DEG
            } else {
                0.
            };
            let directions =
                if matches!(kind, PART_BIG_TUB_8 | PART_BURROW_127 | PART_FILTER_MOON | PART_FILTER_UHC) {
                    4
                } else {
                    1
                };
            for side in 0..directions {
                let yaw = yaw + side as f32 * FRAC_PI_2;
                for state in [STATE_FITTED, STATE_CARRIED, STATE_LOOSE] {
                    let mut frames = Vec::new();
                    stroke(&mut gear, kind, yaw, state, |tick, sleeves, _, part| {
                        samples += 1;
                        let turn = part.turn.inverse() * sleeves.root.turn;
                        let at = part.turn.inverse().turn(sleeves.root.at - part.at);
                        let points: Vec<_> = skinned(&mesh.points, &rig, &sleeves.pose)
                            .map(|p| (at + turn.turn(p)) * 1000.)
                            .collect();
                        let mut check = |tree: &Bounds, faces: &[Triangle], points: &[Vec3]| {
                            if let Some(joint) = first_crossing(&mesh, points, tree, faces) {
                                frames.push((tick, joint));
                            }
                        };
                        check(&static_tree, &faces, &points);
                        if let Some(tree) = &moving_tree {
                            let (pivot, tilt) = match kind {
                                PART_EQ_HEAD => (items::EQ_PIVOT, eq.latitude_deg() - 40.),
                                PART_HARMONIC_HEAD => (items::HARMONIC_PIVOT, eq.latitude_deg() - 40.),
                                _ => (items::ALTAZ_PIVOT, 0.),
                            };
                            let centre = pivot * 1000.;
                            let rot = if state == STATE_FITTED { smooth(tick as f32 / 100.) } else { 0. };
                            let rotation = Quat::around(Vec3::X, -tilt * DEG * rot);
                            let local: Vec<_> =
                                points.iter().map(|p| centre + rotation.turn(*p - centre)).collect();
                            check(tree, &moving, &local);
                        }
                    });
                    if !frames.is_empty() {
                        println!("{name} {side} {state} {frames:?}");
                        failures.push((name, side, state, frames));
                    }
                }
            }
        }
        println!("{samples} transfer frames, {} strokes with crossings", failures.len());
        assert!(failures.is_empty(), "fit collisions (tick, joint) {failures:?}");
    }

    fn arm_mesh() -> Packed {
        arms()
            .into_iter()
            .find_map(|part| match part {
                Part::Level { shape: 0, level: 0, mesh } => Some(mesh),
                _ => None,
            })
            .unwrap()
    }

    // Include both ends of each stroke, the open-hand blends and the
    // moving carry clip. Measure what the renderer skins, in eye space.
    fn stroke(
        gear: &mut Gear,
        kind: u32,
        yaw: f32,
        state: u32,
        mut check: impl FnMut(usize, &Sleeves, Joint, Joint),
    ) {
        let eye = Joint { at: Vec3::Y * STAND_EYES, turn: Quat::around(Vec3::X, -0.74) };
        let item = GearItem { kind, state, ..GearItem::default() };
        let mut scene =
            Scene::empty(das_render::Eye { at: eye.at.wide(), turn: eye.turn, field_of_view: 1. });
        let (height, pivot) = match kind {
            PART_BIG_TUB_8 => (0.705, Vec3::Y * 0.118),
            PART_TRIPOD | PART_DOB_BASE => (0.04, Vec3::ZERO),
            PART_BAHTINOV => (0.95, MOUTH),
            PART_CMOS_CAMERA => (1.16, Vec3::ZERO),
            PART_BURROW_127 | PART_MERIDIAN_8 | PART_LARKSPUR_80 => (1.19, Vec3::ZERO),
            _ => (0.96, Vec3::ZERO),
        };
        let far = Joint {
            at: Vec3::new(0., if state == STATE_FITTED { height } else { 0.04 }, -0.82),
            turn: Quat::around(Vec3::Y, yaw)
                * Quat::around(Vec3::X, if items::is_tube(kind) { 17. * DEG } else { 0. }),
        }
        .child(-pivot, Quat::NONE);
        let mut motion = Transfer {
            initial_lift: if state == STATE_CARRIED { 0. } else { 1. },
            start: if state == STATE_CARRIED { far } else { CarryPose::new(eye, kind, 0.).part },
            ..Transfer::default()
        };
        for tick in 0..=100 {
            let mut cp = CarryPose::new(eye, kind, tick as f32 / 60.);
            motion.progress = tick as f32 / 100.;
            motion.world = motion.sample(item, if state == STATE_CARRIED { cp.part } else { far });
            if state == STATE_FITTED && items::is_equatorial_mount(kind) {
                let tilt = (eq_sim::EqSetup::on_patio().latitude_deg() - 40.) * DEG;
                motion.articulation(0, Quat::around(Vec3::X, tilt));
            }
            cp.follow_transfer(&motion, item);
            let sleeves = gear.draw_sleeves(&mut scene, eye, 0., 1. / 60., Some(cp), 0).unwrap();
            check(tick, &sleeves, eye, motion.world);
        }
    }

    #[test]
    fn installed_tripod_keeps_all_three_feet_on_the_lawn() {
        let mut gear = field_gear();
        let mut session = Session::new();
        session.me = session.world.spawn((Walker::default(),));
        let tripod = items::spawn_gear(&mut session.world, Entity::NONE)[PART_TRIPOD as usize];
        session.world.get_mut::<GearItem>(tripod).unwrap().state = STATE_FITTED;
        let ground = Vec3::new(3., 0.04, -4.);
        session.world.get_mut::<Spot>(tripod).unwrap().at = ground.wide();
        let faces = contact_faces(&contact_meshes(), "tripod");
        for mut eq in [eq_sim::EqSetup::placed_at(ground), eq_sim::EqSetup::on_patio()] {
            for level in [false, true] {
                if level {
                    eq.level_x_deg = 0.;
                    eq.level_z_deg = 0.;
                }
                session.world.insert(tripod, eq);
                items::sync_fitted_transforms(&mut session.world);
                let scene = field_scene(&mut gear, &session, 1.);
                let legs = body(&scene, named("equipment", 9));
                let origin = scene.eye.at.narrow() + legs.at;
                for i in 0..3 {
                    let foot = Quat::around(Vec3::Y, i as f32 * TAU / 3.).turn(Vec3::Z * 430.);
                    let low = faces
                        .iter()
                        .flatten()
                        .filter(|v| v.distance(foot) < 60.)
                        .map(|&v| (origin.y - ground.y) * 1000. + legs.turn.turn(v).y)
                        .fold(f32::INFINITY, f32::min);
                    assert!(low.abs() < 2., "foot {i} off ground by {low} mm");
                }
            }
        }
    }

    #[test]
    fn steady_grips_and_continuous_transfers_at_sixty_hz() {
        let mut gear = field_gear();
        let mut session = Session::<Telescope>::new();
        let me = session.world.spawn((Walker::default(),));
        let rig = Skeleton::of(&gear.arms.moving("arms").unwrap().bones);
        let skin = arm_mesh();
        let vertices = skin.points.as_chunks::<POINT_BYTES>().0;
        let meshes = contact_meshes();
        let dt = 1. / 60.;
        let eye = Joint { at: Vec3::Y * STAND_EYES, turn: Quat::around(Vec3::X, -0.62) };
        let mut scene =
            Scene::empty(das_render::Eye { at: eye.at.wide(), turn: eye.turn, field_of_view: 1. });
        let mut worst_step = 0_f32;
        let mut worst_gap = 0_f32;
        let mut worst_turn = 0_f32;
        let mut failures = Vec::new();
        let mut count = 0;
        let rest: Vec<_> = skinned(&skin.points, &rig, &Pose::rest(&rig)).collect();
        let cloth = |v: &[u8; POINT_BYTES]| v[31] == 64 && i16::from_le_bytes([v[22], v[23]]) <= 6848;
        let seams: Vec<_> = skin
            .order
            .as_chunks::<3>()
            .0
            .iter()
            .flat_map(|&[a, b, c]| [(a, b), (b, c), (c, a)])
            .map(|(a, b)| (a as usize, b as usize))
            .filter(|&(i, _)| cloth(&vertices[i]))
            .map(|(i, j)| (i, j, rest[i].distance(rest[j])))
            .collect();
        let panels: Vec<_> =
            skin.order.as_chunks::<3>().0.iter().filter(|t| cloth(&vertices[t[0] as usize])).collect();
        let mut stretch = 0_f32;
        for spec in items::PARTS {
            let kind = spec.kind;
            let name = items::mesh_id(kind);
            let mut faces = contact_faces(&meshes, name);
            // The moving stages rotate above the grip on the fixed casting.
            if matches!(kind, PART_EQ_HEAD | PART_HARMONIC_HEAD | PART_ALTAZ_HEAD) {
                faces.truncate(meshes[name].order.len() / 3);
            }
            let bounds = Bounds::build(&mut faces);
            let pivot = match kind {
                PART_BIG_TUB_8 => Vec3::Y * 0.118,
                PART_BAHTINOV => MOUTH,
                PART_FINDER_850 => Vec3::Y * 0.044,
                _ => Vec3::ZERO,
            };
            let far = |y: f32, z: f32, yaw: f32| {
                Joint { at: Vec3::new(0., y, -z), turn: Quat::around(Vec3::Y, yaw) }.child(-pivot, Quat::NONE)
            };
            let floor = items::resting_y_on_surface(kind, 0.04);
            let seat = if items::is_ground_mount(kind) { floor } else { 1.08 };
            let carry = CarryPose::new(eye, kind, 0.).part;
            let bench = far(floor + 0.81, 1.42, FRAC_PI_2);
            let fitted = far(seat, 1.35, PI);
            for (index, (start, target, state)) in [
                (bench, carry, STATE_CARRIED),
                (carry, fitted, STATE_FITTED),
                (fitted, carry, STATE_CARRIED),
                (carry, far(floor, 1.20, -FRAC_PI_2), STATE_LOOSE),
                (carry, far(floor, 0.65, 0.), STATE_LOOSE),
            ]
            .into_iter()
            .enumerate()
            {
                let picking = state == STATE_CARRIED;
                let mut item = GearItem {
                    kind,
                    state: if picking { STATE_HOME } else { STATE_CARRIED },
                    holder: if picking { Entity::NONE } else { me },
                    ..GearItem::default()
                };
                let mut motion = Transfer { world: start, ..Transfer::default() };
                motion.advance(item, me, 0.);
                item.state = state;
                item.holder = if picking { me } else { Entity::NONE };
                let at_wrists =
                    |s: &Sleeves| [4, 25].map(|i| s.root.at + s.root.turn.turn(IMPORT.turn(s.pose.at[i])));
                let start_pose = if picking { None } else { Some(CarryPose::new(eye, kind, 0.)) };
                let initial = gear.draw_sleeves(&mut scene, eye, 0., dt, start_pose, 0).unwrap();
                let mut prev = at_wrists(&initial);
                let rotations =
                    |s: &Sleeves| [1, 2, 3, 4, 22, 23, 24, 25].map(|i| s.root.turn * IMPORT * s.pose.turn[i]);
                let mut turns = rotations(&initial);
                let mut twist = (0., 0, 0);
                let mut peak = (0_f32, 0., 0);
                let mut gap = 0_f32;
                let mut witnesses = [Vec::new(), Vec::new()];
                for tick in 0..=150 {
                    let mut cp = CarryPose::new(eye, kind, tick as f32 * dt);
                    let dest = if picking { cp.part } else { target };
                    motion.advance(item, me, dt);
                    motion.world = motion.sample(item, dest);
                    cp.follow_transfer(&motion, item);
                    let camera = scene.eye;
                    scene.bodies.clear();
                    scene.bones.clear();
                    let sleeves =
                        gear.draw_sleeves(&mut scene, eye, tick as f64 / 60., dt, Some(cp), 0).unwrap();
                    let root = sleeves.root;
                    let wrists = at_wrists(&sleeves);
                    let next = rotations(&sleeves);
                    for (bone, (a, b)) in turns.into_iter().zip(next).enumerate() {
                        let step = a.angle_to(b) / DEG;
                        if step > twist.0 {
                            twist = (step, tick, bone);
                        }
                    }
                    turns = next;
                    for i in 0..2 {
                        let d = prev[i].distance(wrists[i]) * 1000.;
                        if d > peak.0 {
                            peak = (d, motion.progress, i);
                        }
                    }
                    prev = wrists;
                    let skin_points: Vec<_> = skinned(&skin.points, &rig, &sleeves.pose).collect();
                    for &(i, j, length) in &seams {
                        stretch = stretch.max(skin_points[i].distance(skin_points[j]) / length);
                    }
                    // Test the ray against full triangles too. A thin
                    // strip can straddle the ray with no vertex on it.
                    let ray = root.turn.inverse().turn(camera.turn.forward());
                    let origin = root.turn.inverse().turn(camera.at.narrow() - root.at);
                    for panel in &panels {
                        let tri = panel.map(|i| skin_points[i as usize]);
                        let [a, b, c] = tri;
                        let n = (b - a).cross(c - a);
                        let denom = n.dot(ray);
                        if denom.abs() > 1e-10 {
                            let t = (a - origin).dot(n) / denom;
                            assert!(
                                t <= 0. || !face_contains(tri, n, origin + ray * t),
                                "sleeve on centre ray {kind} {index} {tick}"
                            );
                        }
                    }
                    let view = eye.turn.inverse() * root.turn;
                    let mut inner = [f32::INFINITY; 2];
                    for (&v, p) in vertices.iter().zip(&skin_points) {
                        let i = usize::from(v[32] / 21);
                        let x = if i == 0 { -p.x } else { p.x };
                        inner[i] = inner[i].min(x);
                        if cloth(&v) {
                            // The reach moves the rig origin away from the eye.
                            let p = view.turn(*p - origin);
                            assert!(
                                p.x.abs().max(p.y.abs()) > -0.025 * p.z,
                                "reticle {kind} {index} {tick} {p:?}"
                            );
                        }
                    }
                    if inner[0] + inner[1] <= 0. {
                        let mut arms = [Vec::new(), Vec::new()];
                        for indices in skin.order.as_chunks::<3>().0 {
                            let side = usize::from(vertices[indices[0] as usize][32] / 21);
                            arms[side].push(indices.map(|i| skin_points[i as usize] * 1000.));
                        }
                        let tree = Bounds::build(&mut arms[0]);
                        for &[a, b, c] in &arms[1] {
                            tree.near(&arms[0], a.min(b).min(c), a.max(b).max(c), &mut |t| {
                                assert!(
                                    !crosses([a, b, c], t) && !crosses(t, [a, b, c]),
                                    "arm crossing {kind} {index} {tick}"
                                );
                            });
                        }
                    }
                    // Follow the same skin witnesses from first support
                    // through the entire lift, including long reaches.
                    let seated = motion.pickup.map_or_else(
                        || motion.lift(state) == 1. || (is_heavy_item(kind) && picking && tick >= 11),
                        |pickup| motion.pickup_time(pickup) >= pickup.reach,
                    );
                    let local = motion.world.turn.inverse();
                    let at = local.turn(root.at - motion.world.at);
                    let turn = local * root.turn;
                    let points: Vec<_> = skin_points.iter().map(|&p| (at + turn.turn(p)) * 1000.).collect();
                    if is_heavy_item(kind) {
                        assert_eq!(
                            first_crossing(&skin, &points, &bounds, &faces),
                            None,
                            "{name} stroke {index} tick {tick}"
                        );
                    }
                    if seated {
                        // Keep actual vertex/triangle pairs. Each successive
                        // frame must still touch one of those surfaces.
                        for (side, pads) in witnesses.iter_mut().enumerate() {
                            if side == 0 && !two_hands(kind) {
                                continue;
                            }
                            if pads.is_empty() {
                                for (i, (&p, v)) in points.iter().zip(vertices).enumerate() {
                                    if usize::from(v[32] / 21) != side || !(4..20).contains(&(v[32] % 21)) {
                                        continue;
                                    }
                                    let pad = Vec3::new(1., 1., 1.);
                                    bounds.near(&faces, p - pad, p + pad, &mut |tri| {
                                        if clearance(p, tri) < 1. {
                                            pads.push((i, tri));
                                        }
                                    });
                                }
                            }
                            let closest = pads
                                .iter()
                                .map(|&(i, tri)| clearance(points[i], tri))
                                .fold(f32::INFINITY, f32::min);
                            gap = gap.max(closest);
                            if items::is_filter(kind) {
                                for digit in [5..8, 8..11] {
                                    assert!(
                                        pads.iter().any(|&(i, tri)| digit.contains(&(vertices[i][32] % 21))
                                            && clearance(points[i], tri) < 1.),
                                        "lost filter pinch at {tick}"
                                    );
                                }
                            }
                        }
                    }
                    if motion.progress == 1. {
                        if !picking {
                            let idle = gear
                                .draw_sleeves(&mut scene, eye, (tick + 1) as f64 / 60., dt, None, 0)
                                .unwrap();
                            for (w, p) in at_wrists(&idle).into_iter().zip(prev) {
                                assert!(w.distance(p) < 0.045, "return to idle {kind} {}", w.distance(p));
                            }
                        }
                        break;
                    }
                }
                assert_eq!(motion.progress, 1.);
                count += 1;
                if matches!(kind, PART_HARMONIC_HEAD | PART_BIG_TUB_8) {
                    println!(
                        "{name} stroke {index}, turn {:.3}°, step {:.3} mm, skin gap {gap:.3} mm",
                        twist.0, peak.0
                    );
                }
                worst_step = worst_step.max(peak.0);
                worst_gap = worst_gap.max(gap);
                worst_turn = worst_turn.max(twist.0);
                if peak.0 >= 45. || gap >= 1. || twist.0 >= 18. {
                    failures.push((kind, index, peak, gap, twist));
                }
            }
        }
        assert!(stretch < 1.0005);
        println!(
            "{count} transfers, garment {stretch:.4}x, max turn {worst_turn:.3} degrees, worst step {worst_step:.3} mm, gap {worst_gap:.3} mm"
        );
        assert!(failures.is_empty(), "(kind,stroke,(step,progress,hand),gap,twist) {failures:.3?}");
    }

    #[test]
    fn garment_edges_and_arm_lengths_through_every_transfer() {
        let mesh = arm_mesh();
        let points = mesh.points.as_chunks::<POINT_BYTES>().0;
        let mut gear = field_gear();
        let data = gear.arms.moving("arms").unwrap();
        let rig = Skeleton::of(&data.bones);
        let rest: Vec<_> = skinned(&mesh.points, &rig, &Pose::rest(&rig)).collect();
        let mut seams = Vec::new();
        for &[a, b, c] in mesh.order.as_chunks::<3>().0 {
            for (i, j) in [(a, b), (b, c), (c, a)] {
                let (i, j) = (i as usize, j as usize);
                let v = &points[i];
                if v[31] == 64 && i16::from_le_bytes([v[22], v[23]]) <= 6848 {
                    let length = rest[i].distance(rest[j]);
                    assert!(length > 0.);
                    seams.push((i, j, length));
                }
            }
        }
        assert!(!seams.is_empty());
        let mut peak = 0_f32;
        let mut span = 0_f32;
        let mut longest = 0_f32;
        for kind in [
            PART_EQ_HEAD,
            PART_ALTAZ_HEAD,
            PART_HARMONIC_HEAD,
            PART_BIG_TUB_8,
            PART_MERIDIAN_8,
            PART_BURROW_127,
            PART_LARKSPUR_80,
            PART_CW5,
            PART_CW5_2,
            PART_TRIPOD,
            PART_DOB_BASE,
        ] {
            for state in [STATE_CARRIED, STATE_FITTED, STATE_LOOSE] {
                stroke(&mut gear, kind, 0., state, |tick, sleeves, _, _| {
                    let pose = &sleeves.pose;
                    let p: Vec<_> = skinned(&mesh.points, &rig, pose).collect();
                    for &(i, j, length) in &seams {
                        peak = peak.max(p[i].distance(p[j]) / length);
                    }
                    for upper in [0, 21] {
                        let elbow = pose.at[upper + 1];
                        let wrist = pose.at[upper + 4];
                        longest = longest
                            .max(wrist.distance(elbow) / rig.rest[upper + 4].distance(rig.rest[upper + 1]));
                        span = span.max(wrist.distance(elbow));
                        for i in [upper, upper + 4] {
                            let error =
                                pose.at[i].distance(elbow) - rig.rest[i].distance(rig.rest[upper + 1]);
                            assert!(error.abs() < 0.0001, "{kind} {state} {tick} bone {i} error {error}");
                        }
                        assert!(
                            wrist.distance(pose.at[upper]) <= arm_reach(&rig, upper) + 0.00001,
                            "reach {kind} {state} {tick}"
                        );
                    }
                    for (v, p) in points.iter().zip(p) {
                        if matches!(v[32] % 21, 1..=3) {
                            let elbow = pose.at[usize::from(v[32] / 21) * 21 + 1];
                            span = span.max(p.distance(IMPORT.turn(elbow)));
                        }
                    }
                });
            }
        }
        assert!(longest < 1.00001);
        println!(
            "peak garment {peak:.4}x, longest forearm {longest:.6}x, forearm to wrist/cuff {:.2} mm",
            span * 1000.
        );
        assert!(peak < 1.0005 && span < 0.360);
    }

    #[test]
    fn cardinal_fits_keep_arms_apart_and_sleeves_off_the_reticle() {
        let mesh = arm_mesh();
        let mut gear = field_gear();
        let rig = Skeleton::of(&gear.arms.moving("arms").unwrap().bones);
        let vertices = mesh.points.as_chunks::<POINT_BYTES>().0;
        let mut failures = Vec::new();
        for kind in [
            PART_BIG_TUB_8,
            PART_MERIDIAN_8,
            PART_BURROW_127,
            PART_HARMONIC_HEAD,
            PART_CW5,
            PART_LARKSPUR_80,
            PART_EQ_HEAD,
            PART_ALTAZ_HEAD,
            PART_DOB_BASE,
            PART_TRIPOD,
        ] {
            for side in 0..4 {
                let mut hit = None;
                stroke(&mut gear, kind, side as f32 * FRAC_PI_2, STATE_FITTED, |tick, sleeves, eye, _| {
                    let view = eye.turn.inverse() * sleeves.root.turn;
                    let pose = &sleeves.pose;
                    assert!(view.turn(IMPORT.turn(pose.at[25] - pose.at[4])).x > 0.);
                    let points: Vec<_> =
                        skinned(&mesh.points, &rig, pose).map(|p| view.turn(p) * 1000.).collect();
                    let mut arms = [Vec::new(), Vec::new()];
                    let mut inner = [f32::INFINITY; 2];
                    for indices in mesh.order.as_chunks::<3>().0 {
                        let tri = indices.map(|i| points[i as usize]);
                        let v = vertices[indices[0] as usize];
                        let arm = usize::from(v[32] / 21);
                        for p in tri {
                            let x = if arm == 0 { -p.x } else { p.x };
                            inner[arm] = inner[arm].min(x);
                            // A separating plane excludes even triangles
                            // straddling the centre ray between vertices.
                            if v[31] == 64 && i16::from_le_bytes([v[22], v[23]]) <= 6848 && x < -0.025 * p.z {
                                hit.get_or_insert((tick, "reticle", v[32]));
                            }
                        }
                        arms[arm].push(tri);
                    }
                    if inner[0] + inner[1] <= 0. {
                        let tree = Bounds::build(&mut arms[0]);
                        for &[a, b, c] in &arms[1] {
                            tree.near(&arms[0], a.min(b).min(c), a.max(b).max(c), &mut |t| {
                                if crosses([a, b, c], t) || crosses(t, [a, b, c]) {
                                    hit.get_or_insert((tick, "intersection", 0));
                                }
                            });
                        }
                    }
                });
                if let Some(hit) = hit {
                    failures.push((kind, side, hit));
                }
            }
        }
        assert!(failures.is_empty(), "{failures:?}");
    }

    #[test]
    fn sleeves_clear_the_tube_during_the_full_fitting_stroke() {
        let mut gear = field_gear();
        let data = gear.arms.moving("arms").unwrap();
        let rig = Skeleton::of(&data.bones);
        let skin = arm_mesh();
        let mut faces = contact_faces(&contact_meshes(), "dob");
        let tree = Bounds::build(&mut faces);
        let vertices = skin.points.as_chunks::<POINT_BYTES>().0;
        let sleeve: Vec<_> = skin
            .order
            .as_chunks::<3>()
            .0
            .iter()
            .filter(|t| {
                t.iter().any(|&i| {
                    let joint = vertices[i as usize][32] % 21;
                    joint < 4 || joint == 20
                })
            })
            .collect();
        let mut failures = Vec::new();
        for yaw in [0., FRAC_PI_2, -FRAC_PI_2, PI] {
            stroke(&mut gear, PART_BIG_TUB_8, yaw, STATE_FITTED, |tick, sleeves, _, part| {
                let root = sleeves.root;
                let points: Vec<_> = skinned(&skin.points, &rig, &sleeves.pose)
                    .map(|v| part.turn.inverse().turn(root.at + root.turn.turn(v) - part.at) * 1000.)
                    .collect();
                let mut hit = None;
                for indices in &sleeve {
                    let tri = indices.map(|i| points[i as usize]);
                    let [a, b, c] = tri;
                    tree.near(&faces, a.min(b).min(c), a.max(b).max(c), &mut |other| {
                        if crosses(tri, other) || crosses(other, tri) {
                            hit = Some((vertices[indices[0] as usize][32], a));
                        }
                    });
                    if hit.is_some() {
                        break;
                    }
                }
                if let Some((joint, point)) = hit
                    && failures.last().is_none_or(|&(y, _, j, _)| y != yaw || j != joint)
                {
                    failures.push((yaw, tick, joint, point));
                }
            });
        }
        assert!(failures.is_empty(), "sleeve collisions (yaw,tick,joint,mm) {failures:?}");
    }

    #[test]
    fn placement_and_drop_respect_the_support_plane() {
        let mut session = Session::<Telescope>::new();
        let me = session.world.spawn((Walker::default(),));
        let meshes = contact_meshes();
        for spec in items::PARTS {
            let kind = spec.kind;
            let eye = Joint { at: Vec3::Y * STAND_EYES, turn: Quat::around(Vec3::X, -0.64) };
            let mut item = GearItem { kind, holder: me, state: STATE_CARRIED, ..GearItem::default() };
            let mut motion = Transfer::default();
            let load = CarryPose::new(eye, kind, 0.);
            motion.advance(item, me, 0.);
            motion.world = load.part;
            let at = Vec3::new(0., items::resting_y_on_surface(kind, 0.), -0.75);
            item.state = STATE_LOOSE;
            item.holder = Entity::NONE;
            motion.advance(item, me, 0.);
            assert_eq!(motion.duration, handling_seconds(kind).clamp(0.22, 0.26));
            let target = loose_pose(kind, Joint { at, turn: Quat::NONE });
            let target = match kind {
                PART_BIG_TUB_8 => target.child(-Vec3::Y * 0.118, Quat::NONE),
                PART_FINDER_850 => target.child(-Vec3::Y * 0.044, Quat::NONE),
                PART_BAHTINOV => target
                    .child(Vec3::ZERO, Quat::around(Vec3::X, FRAC_PI_2))
                    .child(-Vec3::new(0., 0.118, -0.575), Quat::NONE),
                _ => target,
            };
            let faces = contact_faces(&meshes, items::mesh_id(kind));
            for frame in 0..=50 {
                motion.progress = frame as f32 / 50.;
                let pose = motion.sample(item, target);
                let up = pose.turn.inverse().turn(Vec3::Y);
                let low = faces.iter().flatten().map(|&p| p.dot(up)).fold(f32::INFINITY, f32::min);
                let gap = pose.at.y * 1000. + low;
                assert!(gap >= -0.02, "{} frame {frame} below plane by {} mm", spec.id, -gap);
                if frame == 50 {
                    assert!(gap < 1.1, "{} above support {gap} mm", spec.id);
                }
            }
            item.state = STATE_CARRIED;
            item.holder = me;
            motion.advance(item, me, 0.);
            item.state = STATE_LOOSE;
            item.holder = Entity::NONE;
            motion.advance(item, me, 0.);
            assert!((0.22..=0.26).contains(&motion.duration));
        }
    }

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

    // Audit the same quantized extension the renderer draws, including the
    // tucked edge and every fold. Both shapes share skin zero in arms.pack.
    fn jacket_panel() -> Mesh {
        let mesh = arms()
            .into_iter()
            .find_map(|part| match part {
                Part::Level { shape: 1, level: 0, mesh } => Some(mesh),
                _ => None,
            })
            .expect("Rebuild arms.pack with the jacket panel from hands.py");
        let points = mesh
            .points
            .as_chunks::<POINT_BYTES>()
            .0
            .iter()
            .map(|v| {
                let at = Vec3::from_array(std::array::from_fn(|k| {
                    f32::from_le_bytes(v[k * 4..k * 4 + 4].try_into().unwrap())
                }));
                MeshPoint { at, ..MeshPoint::default() }
            })
            .collect();
        Mesh { points, order: mesh.order }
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
    fn transfers_start_at_the_last_rendered_mesh_including_pivot_offsets() {
        use das_render::{Eye, NoCard};
        use std::io::Read;
        let mut gear = Gear::default();
        gear.load(&mut Models::finished(&mut |_| unreachable!()));
        let mut card = NoCard::default();
        for (pack, file) in [
            (&gear.parts, &include_bytes!("../assets/gear.pack")[..]),
            (&gear.eq_parts, &include_bytes!("../assets/eq_gear.pack")[..]),
            (&gear.accessories, &include_bytes!("../assets/accessories.pack")[..]),
            (&gear.workshop, &include_bytes!("../assets/workshop.pack")[..]),
            (&gear.burrow, &include_bytes!("../assets/burrow.pack")[..]),
            (&gear.observatory_gear, &include_bytes!("../assets/observatory_gear.pack")[..]),
            (&gear.harmonic, &include_bytes!("../assets/harmonic.pack")[..]),
        ] {
            let mut bytes = Vec::new();
            flate2::read::GzDecoder::new(file).read_to_end(&mut bytes).unwrap();
            pack.more(&bytes).unwrap();
            while pack.take_one(&mut card).unwrap() {}
        }
        let mut session = Session::new();
        session.me = session.world.spawn((Walker::default(),));
        let entities = items::spawn_gear(&mut session.world, Entity::NONE);
        let expected_bodies = 42 + usize::from(gear.burrow.mesh("altaz_saddle", 0.).is_some());
        let eye = Eye { at: Vec3::new(10., STAND_EYES, 0.).wide(), turn: Quat::NONE, field_of_view: 1. };
        let draw = |gear: &mut Gear, session: &Session<Telescope>, dt, action: Option<ItemAction>| {
            let mut scene = Scene::empty(eye);
            let target = TargetInfo { primary: action.map(WorldTarget::Item), ..TargetInfo::default() };
            gear.draw_items(session, 0., dt, &mut scene, target, None);
            scene.bodies
        };
        let tube = entities[PART_BIG_TUB_8 as usize];
        let mask = entities[PART_BAHTINOV as usize];
        session.world.get_mut::<GearItem>(tube).unwrap().spare = 0;
        for action in [ItemAction::ToggleCap(tube), ItemAction::Fit { item: mask, parent: tube }] {
            let bodies = draw(&mut gear, &session, 0., Some(action));
            let lit: Vec<_> = bodies
                .iter()
                .filter(|b| {
                    b.highlight != Vec3::ZERO
                        && b.id != named("collim_knob", 0)
                        && b.id != named("collim_knob", 1)
                        && b.id != named("collim_knob", 2)
                })
                .map(|b| b.id)
                .collect();
            assert_eq!(lit, [named("equipment", 0)]);
        }

        for entity in entities {
            let mut previous = draw(&mut gear, &session, AFTER_TRANSFER, None);
            // 28 gear parts + dobBase_ra + eq_cradle + eq_ra + eq_saddle + harmonic_cradle + harmonic_ra + harmonic_saddle + optional altaz_saddle + 3 collim_knobs + bench laser_collimator + flashlight + compass + compass_needle.
            assert_eq!(previous.len(), expected_bodies);
            // Interrupt a pickup, seat the part, put it back and drop it.
            for (state, time) in [
                (STATE_CARRIED, handling_seconds(session.world.get::<GearItem>(entity).unwrap().kind) * 0.46),
                (STATE_FITTED, AFTER_TRANSFER),
                (STATE_CARRIED, AFTER_TRANSFER),
                (STATE_HOME, AFTER_TRANSFER),
                (STATE_CARRIED, AFTER_TRANSFER),
                (STATE_LOOSE, AFTER_TRANSFER),
            ] {
                let mut item = session.world.get_mut::<GearItem>(entity).unwrap();
                item.state = state;
                item.holder = if state == STATE_CARRIED { session.me } else { Entity::NONE };
                let first = draw(&mut gear, &session, 0.0176, None);
                assert_eq!(first.len(), previous.len());
                for (a, b) in previous.iter().zip(first) {
                    assert_eq!(a.id, b.id);
                    assert_eq!(a.at, b.at);
                    assert_eq!(a.turn, b.turn);
                }
                // Interrupt at the same fraction of loaded travel. During
                // a planted reach there is no mesh movement to reverse.
                let motion = &gear.transfers[&entity];
                let time = if time == AFTER_TRANSFER {
                    time.max(motion.duration)
                } else if let Some(pickup) = motion.pickup {
                    pickup.reach + (pickup.seconds - pickup.reach) * 0.46
                } else {
                    time
                };
                let next = draw(&mut gear, &session, time, None);
                assert!(previous.iter().zip(&next).any(|(a, b)| a.at != b.at || a.turn != b.turn));
                previous = next;
            }
        }
    }

    #[test]
    fn hands_lower_continuously_through_touchdown() {
        for part in items::PARTS {
            let item = GearItem { kind: part.kind, state: STATE_FITTED, ..GearItem::default() };
            let mut motion = Transfer { initial_lift: 1., ..Transfer::default() };
            let target = Joint { at: Vec3::Z, turn: Quat::NONE };
            let mut last = 1.;
            for tick in 0..=100 {
                motion.progress = tick as f32 / 100.;
                let height = motion.lift(item.state);
                assert!(height <= last && height >= 0.);
                last = height;
            }
            assert_eq!(motion.sample(item, target).at, target.at);
            assert_eq!(motion.lift(item.state), 0.);
        }
    }

    #[test]
    fn bedroom_fill_follows_the_switch_and_reuses_the_glass() {
        let eye = das_render::Eye {
            at: Vec3::new(-3.13, 2.014, -16.5).wide(),
            turn: Quat::around(Vec3::Y, -FRAC_PI_2),
            field_of_view: 1.,
        };
        let mut glass = None;
        for (frame, mask) in [LIGHT_BED, 0, LIGHT_BED].into_iter().enumerate() {
            let mut scene = Scene::empty(eye);
            mirrors(&mut scene, HouseLights { mask, ..HouseLights::default() }, &mut glass);
            assert_eq!(scene.meshes.len(), usize::from(frame == 0));
            assert_eq!(scene.bodies[0].mesh, glass.unwrap());
            assert_eq!(scene.lights.len(), usize::from(mask == LIGHT_BED));
        }
    }

    fn load_pack(pack: &Pack, file: &[u8]) {
        use std::io::Read;
        let mut bytes = Vec::new();
        flate2::read::GzDecoder::new(file).read_to_end(&mut bytes).unwrap();
        pack.more(&bytes).unwrap();
        let mut card = das_render::NoCard::default();
        while pack.take_one(&mut card).unwrap() {}
    }

    fn field_gear() -> Gear {
        let mut gear = Gear::default();
        gear.load(&mut Models::finished(&mut |_| unreachable!()));
        for (pack, file) in [
            (&gear.arms, &include_bytes!("../assets/arms.pack")[..]),
            (&gear.accessories, &include_bytes!("../assets/accessories.pack")[..]),
            (&gear.eq_parts, &include_bytes!("../assets/eq_gear.pack")[..]),
        ] {
            load_pack(pack, file);
        }
        gear
    }

    fn field_scene(gear: &mut Gear, session: &Session<Telescope>, dt: f32) -> Scene {
        let mut scene = Scene::empty(das_render::Eye {
            at: Vec3::new(2., STAND_EYES, -5.).wide(),
            turn: Quat::around(Vec3::X, -0.7),
            field_of_view: 1.,
        });
        gear.draw_items(session, 0., dt, &mut scene, TargetInfo::default(), None);
        scene
    }

    fn body(scene: &Scene, id: u64) -> &Body {
        scene.bodies.iter().find(|b| b.id == id).unwrap()
    }

    fn on_arm(scene: &Scene, joint: usize, rest: Vec3) -> Vec3 {
        let arm = body(scene, named("sleeves", 0));
        let matrix = scene.bones[arm.bones.start as usize + joint];
        let point = Vec3::from_array(matrix.map(|[x, y, z, w]| Vec3::new(x, y, z).dot(rest) + w));
        arm.at + arm.turn.turn(point)
    }

    #[test]
    fn fitted_optics_rack_along_each_rotated_socket() {
        let mut gear = field_gear();
        load_pack(&gear.parts, include_bytes!("../assets/gear.pack"));
        assert_eq!(gear.focus_mm, 24.);
        let turn = Quat::around(Vec3::Y, 0.72) * Quat::around(Vec3::X, 0.53);
        let dob = Quat { x: 0., y: 0., z: -0.8891106, w: 0.4576925 }.normalized();
        for (kind, axis, has_sleeve) in
            [(PART_BIG_TUB_8, turn.turn(dob.up()), true), (PART_LARKSPUR_80, turn.turn(Vec3::Z), false)]
        {
            for (ep, id) in [(PART_EYEPIECE_32, 2), (PART_EYEPIECE_9, 5)] {
                for stacked in [false, true] {
                    let mut session = Session::new();
                    session.me = session.world.spawn((Walker::default(),));
                    let tube = session.world.spawn((
                        Spot { turn, ..Spot::default() },
                        GearItem { kind, state: STATE_FITTED, ..GearItem::default() },
                    ));
                    let fitted = |kind| {
                        (
                            Spot::default(),
                            GearItem { kind, state: STATE_FITTED, parent: tube, ..GearItem::default() },
                        )
                    };
                    let eyepiece = session.world.spawn(fitted(ep));
                    if stacked {
                        session.world.spawn(fitted(PART_BARLOW_2X));
                    }
                    session.world.get_mut::<GearItem>(eyepiece).unwrap().focus_mm = 17.;
                    let (lo_mm, hi_mm) = if has_sleeve { (10., 38.) } else { (12., 38.) };
                    let [near, far] = [lo_mm, hi_mm].map(|mm| {
                        gear.set_focus_mm(mm);
                        let scene = field_scene(&mut gear, &session, AFTER_TRANSFER);
                        let shoulder = if has_sleeve {
                            let sleeve = body(&scene, named("drawtube", tube.to_bits()));
                            sleeve.at + axis * mm * 0.001
                        } else {
                            let tube_b = body(&scene, named("equipment", 12));
                            tube_b.at + turn.turn(LARKSPUR_VISUAL_BACK) + axis * (mm - NEUTRAL_MM) * 0.001
                        };
                        let eye = body(&scene, named("equipment", id));
                        let stack = if stacked { BARLOW_STACK_OFFSET } else { 0. };
                        assert!(eye.at.distance(shoulder + axis * stack) < 1e-6);
                        if stacked {
                            assert!(body(&scene, named("equipment", 7)).at.distance(shoulder) < 1e-6);
                        }
                        eye.at
                    });
                    gear.focus_set = false;
                    let synced = field_scene(&mut gear, &session, AFTER_TRANSFER);
                    let rendered = body(&synced, named("equipment", id));
                    let sync_step = (17. - lo_mm) * 0.001;
                    assert!(rendered.at.distance(near + axis * sync_step) < 1e-6);
                    session.world.get_mut::<GearItem>(eyepiece).unwrap().focus_mm = 38.;
                    let easing = field_scene(&mut gear, &session, 1. / 60.);
                    let partway = body(&easing, named("equipment", id)).at;
                    assert!(partway.distance(rendered.at + axis * 0.0084) < 1e-6);
                    if stacked {
                        let barlow = body(&easing, named("equipment", 7));
                        assert!(partway.distance(barlow.at + axis * BARLOW_STACK_OFFSET) < 1e-6);
                    }
                    let movement = (far - near) * 1000.;
                    let axial = movement.dot(axis);
                    let lateral = movement.along_plane(axis).length();
                    println!(
                        "tube {kind}, eyepiece {ep}, stacked {stacked}: {axial:.6} mm axial, {lateral:.6} mm lateral"
                    );
                    assert!((axial - (hi_mm - lo_mm)).abs() < 0.1 && lateral < 0.001);
                }
            }
        }
        gear.set_focus_mm(-1.);
        assert_eq!(gear.focus_mm, 0.);
        gear.set_focus_mm(51.);
        assert_eq!(gear.focus_mm, 50.);
    }

    #[test]
    fn headlamp_glints_follow_worn_modes_without_a_first_person_flare() {
        let mut gear = field_gear();
        load_pack(&gear.body, include_bytes!("../assets/body.pack"));
        let mut session = Session::new();
        let feet = Spot { at: Vec3::new(2., 0., -5.).wide(), ..Spot::default() };
        session.me = session.world.spawn((feet, Walker::default(), Legs::default()));
        let tools = session.world.spawn((FieldTools::default(),));
        let local = named("headlamp_lens", session.me.to_bits());
        session.world.get_mut::<FieldTools>(tools).unwrap().headlamp_mode = HEADLAMP_RED;
        let scene = field_scene(&mut gear, &session, 0.);
        assert!(scene.bodies.iter().all(|b| b.id != local));
        session.world.get_mut::<FieldTools>(tools).unwrap().take_headlamp();
        let scene = field_scene(&mut gear, &session, 0.);
        let lens = body(&scene, local);
        assert!(scene.puffs.is_empty() && lens.hidden && lens.casts && lens.tint == CRIMSON);
        assert!(lens.at.y > 0.08 && lens.at.z < 0., "LED above and forward of the eye: {:?}", lens.at);
        let other = session.world.spawn((Spot::default(), Walker::default(), Legs::default()));
        let remote = named("headlamp_lens", other.to_bits());
        for color in [CRIMSON, Vec3::new(0.95, 0.96, 1.)] {
            let scene = field_scene(&mut gear, &session, 0.016);
            let lens = body(&scene, remote);
            assert!(!lens.hidden && lens.casts && lens.tint == color);
            let rig = gear.body.moving("body").unwrap();
            let head = rig.bone("Bip01_Head").unwrap();
            let player = body(&scene, other.to_bits());
            let matrix = scene.bones[player.bones.start as usize + head];
            let rest = rig.bones[head].at + Vec3::new(0., 0.19, -0.15);
            let point = Vec3::from_array(matrix.map(|[x, y, z, w]| Vec3::new(x, y, z).dot(rest) + w));
            assert!(lens.at.distance(player.at + player.turn.turn(point)) < 1e-6);
            assert_eq!(scene.puffs.len(), 1);
            let point = scene.puffs[0];
            assert_eq!(point.color, color);
            assert_eq!(point.kind, PuffKind::Point);
            assert!(point.at.distance(lens.at) < 0.003);
            session.world.get_mut::<FieldTools>(tools).unwrap().cycle_headlamp();
        }
        let scene = field_scene(&mut gear, &session, 0.);
        assert!(scene.puffs.is_empty() && scene.bodies.iter().all(|b| b.id != local && b.id != remote));
    }

    #[test]
    fn wrist_leds_follow_the_case_and_the_replicated_clock() {
        let mut session = Session::new();
        session.me = session.world.spawn((Walker::default(), HouseLights::default()));
        let mut gear = field_gear();
        gear.set_watch_raised(true);
        let arms = gear.arms.moving("arms").unwrap();
        let wrist = arms.bone("LForearm").unwrap();
        for _ in 0..30 {
            let scene = field_scene(&mut gear, &session, TOOL_TIME / 30.);
            let face = body(&scene, named("watch", 0));
            // Bind positions of the outer corners of the original 1 and 7.
            for (rest, x, y) in [
                (Vec3::new(-0.561035, 1.040771, -0.073370), -8.37, -3.65),
                (Vec3::new(-0.576806, 1.025482, -0.074332), 12.37, 3.65),
            ] {
                let p = face.turn.inverse().turn(on_arm(&scene, wrist, rest) - face.at) * 1000.;
                assert!(p.distance(Vec3::new(x, y, -0.4)) < 0.025, "dial registration {p:?}");
            }
        }

        // Read back the illuminated strokes by position, independently of IDs.
        let bar = gear.accessories.mesh("watch_seg", 0.).unwrap();
        for (elapsed, expected) in [
            (0., ["abdeg", "abcdef", "bc", "acdfg"]), // 20:15
            (59.99, ["abdeg", "abcdef", "bc", "acdfg"]),
            (840., ["abdeg", "abcdef", "abdeg", "abcdfg"]), // 20:29
            (5280., ["abdeg", "bc", "bcfg", "abcdg"]),      // 21:43
            (5580., ["abdeg", "bc", "bcfg", "abcdefg"]),    // 21:48
            (13500., ["abcdef"; 4]),                        // midnight
        ] {
            session.world.get_mut::<HouseLights>(session.me).unwrap().elapsed = elapsed;
            let scene = field_scene(&mut gear, &session, 0.016);
            let face = body(&scene, named("watch", 0));
            assert!(
                face.turn.right().dot(scene.eye.turn.right()) > 0.9,
                "right {:?} up {:?} eye {:?}",
                face.turn.right(),
                face.turn.up(),
                scene.eye.turn.right()
            );
            assert!(face.turn.up().dot(scene.eye.turn.up()) > 0.9);
            let mut strokes = [const { String::new() }; 4];
            for b in scene.bodies.iter().filter(|b| b.mesh == bar) {
                let p = face.turn.inverse().turn(b.at - face.at) * 1000.;
                let i = [-7., 0., 7.].partition_point(|&edge| p.x > edge);
                let x = p.x - [-10.2, -3.8, 3.8, 10.2][i];
                let horizontal = b.turn.right().dot(face.turn.right()) > 0.99;
                let letter = match (horizontal, (x / 2.25).round() as i32, (p.y / 2.25).round() as i32) {
                    (true, 0, 2) => 'a',
                    (false, 1, 1) => 'b',
                    (false, 1, -1) => 'c',
                    (true, 0, -2) => 'd',
                    (false, -1, -1) => 'e',
                    (false, -1, 1) => 'f',
                    (true, 0, 0) => 'g',
                    _ => panic!("misplaced LED at {p:?}"),
                };
                assert!((p.z - 0.15).abs() < 0.001 && !b.casts);
                strokes[i].push(letter);
            }
            assert_eq!(strokes, expected, "elapsed {elapsed}");
        }
    }

    #[test]
    fn torch_rises_in_the_right_grip_then_yields_to_gear() {
        let mut session = Session::new();
        session.me = session.world.spawn((Walker::default(), FieldTools::default()));
        let mut gear = field_gear();
        let arms = gear.arms.moving("arms").unwrap();
        let toggle = |s: &mut Session<Telescope>, on| {
            telescope_shared::set_tools_flashlight(&mut s.world.get_mut::<FieldTools>(s.me).unwrap(), on);
        };
        let torch = named("accessory", 4);
        let mut grip = None;
        assert!(field_scene(&mut gear, &session, 0.).puffs.is_empty());
        toggle(&mut session, true);
        for i in 1..=12 {
            let scene = field_scene(&mut gear, &session, 1. / 60.);
            let light = body(&scene, torch);
            assert!(!light.casts && light.turn == scene.eye.turn);
            assert_eq!(scene.puffs.len(), 1);
            let point = scene.puffs[0];
            assert_eq!(point.color, CRIMSON);
            assert!((point.at - light.at).distance(light.turn.forward() * 0.062) < 1e-6);
            let reflected = body(&scene, named("torch_reflection", 0));
            assert!(reflected.hidden && reflected.casts && reflected.at == light.at);
            let joint = |name| {
                let j = arms.bone(name).unwrap();
                light.turn.inverse().turn(on_arm(&scene, j, arms.bones[j].at) - light.at)
            };
            let wrist = joint("RHand");
            assert!(wrist.distance(*grip.get_or_insert(wrist)) < 0.00001);
            assert!(joint("RFinger02").x > 0. && joint("RFinger12").x < 0.);
            let centre = light.turn.inverse().turn(light.at);
            assert!((centre.y - (-0.34 + 0.218 * smooth(i as f32 / 12.))).abs() < 0.00001);
            if i == 12 {
                for name in ["RFinger1", "RFinger22", "RFinger42"] {
                    let p = centre + joint(name);
                    assert!(p.x > 0. && p.y < 0. && p.y > 0.546 * p.z, "{name} outside frame {p:?}");
                }
            }
        }
        toggle(&mut session, false);
        let half = field_scene(&mut gear, &session, 0.10);
        assert!((body(&half, torch).at.dot(half.eye.turn.up()) + 0.231).abs() < 0.00001);
        let off = field_scene(&mut gear, &session, 0.11);
        assert!(off.puffs.is_empty() && body(&off, torch).glow == 0.);
        assert!(off.bodies.iter().all(|b| b.id != named("torch_lens", 0)));
        toggle(&mut session, true);
        field_scene(&mut gear, &session, 0.20);
        session.world.spawn((
            Spot::default(),
            GearItem {
                kind: PART_EYEPIECE_32,
                state: STATE_CARRIED,
                holder: session.me,
                ..GearItem::default()
            },
        ));
        let carried = field_scene(&mut gear, &session, 0.016);
        assert!(body(&carried, torch).casts);
        assert!(carried.puffs.is_empty());
        assert!(carried.bodies.iter().all(|b| b.id != named("torch_lens", 0)));
        assert_eq!(gear.torch_lift, 0.);
    }

    #[test]
    fn rolled_cuffs_overlap_the_gloves_on_the_same_twist_joint() {
        let parts = arms();
        let mesh = parts
            .iter()
            .find_map(|part| match part {
                Part::Level { shape: 0, level: 0, mesh } => Some(mesh),
                _ => None,
            })
            .unwrap();
        for (sign, twist) in [(-1., 3), (1., 24)] {
            let wrist = Vec3::new(sign * 0.5553, 0.9881, -0.0764);
            let axis = Vec3::new(sign * 0.633, -0.680, -0.369);
            let mut lip = 0_f32;
            let mut start = f32::INFINITY;
            for v in mesh.points.as_chunks::<POINT_BYTES>().0 {
                if v[31] != 64 {
                    continue;
                }
                let p = Vec3::from_array(std::array::from_fn(|k| {
                    f32::from_le_bytes(v[k * 4..k * 4 + 4].try_into().unwrap())
                }));
                if p.x * sign < 0. {
                    continue;
                }
                let d = p - wrist;
                let depth = d.dot(axis);
                if v[24] == 210 && depth > 0. {
                    lip = lip.max(depth);
                } else if i16::from_le_bytes([v[22], v[23]]) > 6848 && depth < 0.0239 {
                    start = start.min(depth);
                    assert!((d - axis * depth).length() < 0.0261);
                } else {
                    continue;
                }
                assert_eq!((v[32], v[36]), (twist, 255), "wrist seam moves at {p:?}");
            }
            assert!(lip - start >= 0.012, "overlap {} mm", 1000. * (lip - start));
        }
    }

    #[test]
    fn braced_tube_keeps_both_hands_on_the_barrel() {
        let gear = field_gear();
        let data = gear.arms.moving("arms").unwrap();
        let rig = Skeleton::of(&data.bones);
        let points = arms()
            .into_iter()
            .find_map(|part| match part {
                Part::Level { shape: 0, level: 0, mesh } => Some(mesh.points),
                _ => None,
            })
            .unwrap();
        for key in CLIPS[2].keys {
            let carry = CarryPose::new(Joint::default(), PART_BIG_TUB_8, key[0] / 60.);
            let mut pose =
                Pose::of_take(&rig, &data.takes[data.take(carry.clip.name).unwrap()], carry.seconds * RATE);
            let root = carry.root(&mut pose, &rig, |n| data.bone(n));
            let mut gaps = [f32::INFINITY; 2];
            let mut visible = false;
            for (v, vertex) in skinned(&points, &rig, &pose).zip(points.as_chunks::<POINT_BYTES>().0) {
                if vertex[32] % 21 < 4 {
                    continue;
                }
                let eye = root.at + root.turn.turn(v);
                let p = carry.part.turn.inverse().turn(eye - carry.part.at);
                if p.z < -0.1 && eye.y > 0.546 * eye.z && eye.x.abs() < -0.97 * eye.z {
                    visible = true;
                }
                if (p.z < -0.1 && p.x < -0.06) || (p.z > 0.1 && p.y < 0.04) {
                    let side = usize::from(p.z > 0.);
                    gaps[side] = gaps[side].min(p.x.hypot(p.y - 0.118) - 0.118);
                }
            }
            assert!(
                visible && gaps.iter().all(|gap| gap.abs() < 0.005),
                "frame {} hands {gaps:?}, visible {visible}",
                key[0]
            );
        }
    }

    #[test]
    fn compass_wrist_blends_into_idle() {
        let mut gear = field_gear();
        let mut scene =
            Scene::empty(das_render::Eye { at: Vec3::ZERO.wide(), turn: Quat::NONE, field_of_view: 1. });
        for walk in [0., 1.] {
            gear.walking = walk;
            let mut prev: Option<Pose> = None;
            let mut peak = (0., 0, 0);
            for tick in 0..=24 {
                gear.compass_lift = tick.min(24 - tick) as f32 / 12.;
                let hands = gear
                    .draw_sleeves(&mut scene, Joint::default(), tick as f64 / 60., 1. / 60., None, 0)
                    .unwrap();
                if let Some(p) = prev {
                    for i in 1..=4 {
                        let d = p.turn[i].angle_to(hands.pose.turn[i]) / DEG;
                        if d > peak.0 {
                            peak = (d, tick, i);
                        }
                    }
                }
                prev = Some(hands.pose);
            }
            println!("compass peak {peak:?}");
            assert!(peak.0 < 18., "compass angle, tick, bone {peak:?}");
        }
    }

    #[test]
    fn manual_and_automatic_compass_share_the_left_grip() {
        let mut gear = field_gear();
        let arms = gear.arms.moving("arms").unwrap();
        let wrist = arms.bone("LHand").unwrap();
        for auto in [false, true] {
            let mut tools = FieldTools::default();
            tools.take_compass();
            telescope_shared::set_tools_compass_held(&mut tools, !auto);
            let mut session = Session::new();
            session.me = session.world.spawn((Walker::default(), tools));
            gear.set_compass_auto_raise(auto);
            for _ in 0..12 {
                let scene = field_scene(&mut gear, &session, 1. / 60.);
                let case = body(&scene, named("accessory", 6));
                let centre = body(&scene, named("accessory", 7));
                let actual = on_arm(&scene, wrist, arms.bones[wrist].at);
                let expected = case.at + case.turn.turn(Vec3::new(-0.002, -0.0278, 0.066));
                assert!(actual.distance(expected) < 0.00001);
                assert!(centre.at.distance(case.at + case.turn.turn(tools::COMPASS_NEEDLE_PIVOT)) < 0.00001);
            }
            gear.set_compass_auto_raise(false);
            telescope_shared::set_tools_compass_held(
                &mut session.world.get_mut::<FieldTools>(session.me).unwrap(),
                false,
            );
            let lowered = field_scene(&mut gear, &session, 0.21);
            assert!(lowered.bodies.iter().all(|b| b.id != named("accessory", 6)));
        }
    }

    #[test]
    fn compass_seats_in_the_palm_and_clears_the_card_and_hinge_throughout_lift() {
        let gear = field_gear();
        let data = gear.arms.moving("arms").unwrap();
        let rig = Skeleton::of(&data.bones);
        let points = arms()
            .into_iter()
            .find_map(|part| match part {
                Part::Level { shape: 0, level: 0, mesh } => Some(mesh.points),
                _ => None,
            })
            .unwrap();
        for clip in ["idle", "walk"] {
            for frame in 0..=12 {
                let case = compass_case(frame as f32 / 12.);
                let mut pose = Pose::of_take(&rig, &data.takes[data.take(clip).unwrap()], frame as f32 / 30.);
                let local = Joint { at: IMPORT.turn(case.at), turn: IMPORT * case.turn };
                grip_compass(&mut pose, &rig, &data, local).unwrap();
                let mut seat = f32::INFINITY;
                let mut rim = f32::INFINITY;
                let mut pads = [f32::INFINITY; 5];
                let thumb = data.bone("LFinger02").unwrap();
                for (v, vertex) in skinned(&points, &rig, &pose).zip(points.as_chunks::<POINT_BYTES>().0) {
                    let p = case.turn.inverse().turn(v - case.at) * 1000.;
                    let radius = p.x.hypot(p.z);
                    for (i, gap) in pads.iter_mut().enumerate() {
                        if vertex[32] as usize == thumb + 3 * i {
                            // Distance to either the knurl or the annular top,
                            // never the flat dial or the open lid.
                            let knurl = (radius - 28.).hypot(p.y - p.y.clamp(8.35, 11.4));
                            let bezel = (radius - radius.clamp(24.7, 26.95)).hypot(p.y - 13.);
                            *gap = gap.min(knurl.min(bezel));
                        }
                    }
                    if radius < 26. && p.y < 70. {
                        seat = seat.min(-p.y);
                    }
                    if (1.0..13.).contains(&p.y) {
                        rim = rim.min(radius - 28.);
                    }
                    let hinge = p - Vec3::new(0., 11.25, 28.65);
                    let lid = Quat::around(Vec3::X, -18. * DEG).turn(hinge);
                    assert!(lid.z.abs() > 2. || lid.x.hypot(lid.y - 28.3) > 28.);
                }
                assert!(pads.iter().all(|gap| *gap < 1.), "{clip} {frame} fingertip gaps {pads:?} mm");
                assert!(
                    seat.abs() < 0.7 && (-0.5..1.5).contains(&rim),
                    "{clip} {frame} seat {seat} rim {rim} mm"
                );
            }
        }
    }

    #[test]
    fn skinned_fingers_touch_the_flashlight_and_the_shoulder_stays_out_of_view() {
        let gear = field_gear();
        let data = gear.arms.moving("arms").unwrap();
        let rig = Skeleton::of(&data.bones);
        let idle = &data.takes[data.take("idle").unwrap()];
        let shoulder = data.bone("RUpTwist").unwrap();
        let thumb = data.bone("RFinger0").unwrap();
        let points = arms()
            .into_iter()
            .find_map(|p| match p {
                Part::Level { shape: 0, level: 0, mesh } => Some(mesh.points),
                _ => None,
            })
            .unwrap();
        let mut margin = f32::INFINITY;
        let mut worst = [0.; 5];
        for frame in 0..=12 {
            let mut pose = Pose::of_take(&rig, idle, frame as f32 / 60.);
            let centre = grip_torch(&mut pose, &rig, &data, smooth(frame as f32 / 12.)).unwrap();
            let mut gaps = [f32::INFINITY; 5];
            for (vertex, p) in points.as_chunks::<POINT_BYTES>().0.iter().zip(skinned(&points, &rig, &pose)) {
                let bone = usize::from(vertex[32]);
                if bone == shoulder {
                    margin = margin.min(p.y.abs() + 0.547 * p.z);
                }
                let q = (p - centre) * 1000.;
                if (thumb..thumb + 15).contains(&bone) && (-35.0..50.).contains(&q.z) {
                    let finger = (bone - thumb) / 3;
                    let radius = if q.z > 39. { 12.3 } else { 11.5 };
                    let gap = Vec3::new(q.x, q.y, 0.).length() - radius;
                    gaps[finger] = gaps[finger].min(gap);
                }
            }
            for (i, gap) in gaps.into_iter().enumerate() {
                worst[i] = f32::max(worst[i], gap.abs());
            }
        }
        println!("torch shoulder margin {:.2} mm, worst finger gaps {worst:.3?} mm", margin * 1000.);
        assert!(margin > 0.);
        assert!(worst.iter().all(|&gap| gap < 1.));
    }

    #[test]
    fn controller_clamps_to_the_rendered_leg_during_transfer() {
        use telescope_shared::optics_sim::RigOptics;
        let mut session = Session::new();
        session.me = session
            .world
            .spawn((Walker::default(), RigOptics { goto_plugged: true, ..RigOptics::default() }));
        let items = items::spawn_gear(&mut session.world, Entity::NONE);
        let base = items[PART_TRIPOD as usize];
        let head = items[PART_EQ_HEAD as usize];
        let pad_e = items[PART_HAND_PAD as usize];
        {
            let mut pad_item = session.world.get_mut::<GearItem>(pad_e).unwrap();
            pad_item.parent = base;
            pad_item.state = STATE_FITTED;
        }
        let mut gear = field_gear();
        field_scene(&mut gear, &session, 0.);
        session.world.get_mut::<GearItem>(base).unwrap().state = STATE_FITTED;
        session.world.get_mut::<eq_sim::EqSetup>(base).unwrap().level_z_deg = 3.;
        let mut eq = session.world.get_mut::<GearItem>(head).unwrap();
        eq.parent = base;
        eq.state = STATE_FITTED;
        for dt in [0., 0.1, 0.2] {
            let scene = field_scene(&mut gear, &session, dt);
            let tripod = body(&scene, named("equipment", 9));
            let clamp = body(&scene, named("accessory", 5));
            let pad = body(&scene, named("accessory", 3));
            let foot = tripod.at + tripod.turn.turn(Vec3::new(0., 0.017, 0.430));
            let hinge = tripod.at + tripod.turn.turn(Vec3::new(0., 0.876, 0.083));
            assert!(foot.distance(clamp.at - clamp.turn.up() * 0.735) < 0.00001);
            assert!((hinge - clamp.at).cross(clamp.turn.up()).length() < 0.00001);
            assert!(pad.at.distance(clamp.at - clamp.turn.forward() * 0.072) < 0.00001);
            assert_eq!(pad.turn, clamp.turn);
        }
    }

    #[test]
    fn articulated_eq_mount_keeps_cw5_coaxial_tube_flush_on_saddle_and_accessories_attached() {
        let mut gear = field_gear();
        load_pack(&gear.parts, include_bytes!("../assets/gear.pack"));
        let mut session = Session::new();
        session.me = session.world.spawn((Walker::default(),));
        let entities = items::spawn_gear(&mut session.world, Entity::NONE);
        let tripod = entities[PART_TRIPOD as usize];
        let head = entities[PART_EQ_HEAD as usize];
        let cw5 = entities[PART_CW5 as usize];
        let tube = entities[PART_LARKSPUR_80 as usize];
        let e32 = entities[PART_EYEPIECE_32 as usize];
        let moon = entities[PART_FILTER_MOON as usize];

        session.world.get_mut::<GearItem>(tripod).unwrap().state = STATE_FITTED;
        session.world.get_mut::<Spot>(tripod).unwrap().at = Vec3::new(1.0, 0.035, 0.5).wide();
        for (child, parent) in [(head, tripod), (cw5, head), (tube, head), (e32, tube), (moon, e32)] {
            let mut g = session.world.get_mut::<GearItem>(child).unwrap();
            g.state = STATE_FITTED;
            g.parent = parent;
        }
        items::sync_fitted_transforms(&mut session.world);

        for (ra_deg, dec_deg) in [(0.0_f32, 0.0_f32), (55.0, 0.0), (-75.0, 0.0), (55.0, 35.0), (-75.0, 35.0)]
        {
            {
                let mut eq = session.world.get_mut::<eq_sim::EqSetup>(tripod).unwrap();
                eq.ra_angle_rad = ra_deg * DEG;
                eq.dec_angle_rad = dec_deg * DEG;
                eq.cw_pos = 0.14;
            }
            items::sync_fitted_transforms(&mut session.world);
            let scene = field_scene(&mut gear, &session, AFTER_TRANSFER);
            let ra_b = body(&scene, named("equipment", 14));
            let saddle_b = body(&scene, named("equipment", 15));
            let cw_b = body(&scene, named("equipment", 11));
            let tube_b = body(&scene, named("equipment", 12));
            let ep_b = body(&scene, named("equipment", 2));
            let filter_b = body(&scene, named("accessory", 1));

            // 1. cw5 must stay strictly coaxial with eq_ra's counterweight shaft (< 0.5 mm)!
            let shaft_axis = ra_b.turn.turn(items::eq_dec_axis());
            let cw_radial = (cw_b.at - ra_b.at).along_plane(shaft_axis).length();
            assert!(
                cw_radial < 0.0005,
                "RA {ra_deg}° DEC {dec_deg}°: cw5 detached from shaft by {:.3} mm",
                cw_radial * 1000.0
            );
            assert!(
                cw_b.turn.up().dot(shaft_axis) > 0.9999,
                "RA {ra_deg}° DEC {dec_deg}°: cw5 bore tilted off shaft axis"
            );

            // 2. larkspur80's dovetail bed (local Y = -80 mm) must sit flush on eq_saddle (+104 mm along DEC)!
            let dec_axis = saddle_b.turn.turn(items::eq_dec_axis());
            let saddle_bed = saddle_b.at + dec_axis * 0.104;
            let tube_dovetail = tube_b.at + tube_b.turn.turn(Vec3::new(0.0, -0.080, 0.0));
            let bed_gap = (tube_dovetail - saddle_bed).length();
            assert!(
                bed_gap < 0.0005,
                "RA {ra_deg}° DEC {dec_deg}°: larkspur80 dovetail gap {:.3} mm",
                bed_gap * 1000.0
            );
            assert!(
                tube_b.turn.up().dot(dec_axis) > 0.9999,
                "RA {ra_deg}° DEC {dec_deg}°: larkspur80 twisted off eq_saddle normal"
            );

            // 3. Fitted eyepiece and threaded Moon filter ride rigidly at Larkspur 80's straight 1.25" visual back!
            let expected_ep =
                tube_b.at + tube_b.turn.turn(LARKSPUR_VISUAL_BACK + Vec3::Z * items::FILTER_EYEPIECE_LIFT_Y);
            assert!(
                ep_b.at.distance(expected_ep) < 0.0005,
                "RA {ra_deg}° DEC {dec_deg}°: eyepiece drifted {:.3} mm from visual back",
                ep_b.at.distance(expected_ep) * 1000.0
            );
            let expected_filter =
                tube_b.at + tube_b.turn.turn(LARKSPUR_VISUAL_BACK + Vec3::Z * items::FILTER_FITTED_OFFSET_Y);
            assert!(
                filter_b.at.distance(expected_filter) < 0.0005,
                "RA {ra_deg}° DEC {dec_deg}°: filter drifted {:.3} mm from eyepiece barrel",
                filter_b.at.distance(expected_filter) * 1000.0
            );
        }
    }

    #[test]
    fn wave18_dual_cw_stack_meridian8_altaz_bahtinov_and_smooth_meridian_flip() {
        let mut gear = field_gear();
        load_pack(&gear.parts, include_bytes!("../assets/gear.pack"));
        load_pack(&gear.burrow, include_bytes!("../assets/burrow.pack"));
        load_pack(&gear.observatory_gear, include_bytes!("../assets/observatory_gear.pack"));

        // 1. CarryPose for PART_CW5_2 matches PART_CW5 identically.
        let eye = Joint { at: Vec3::new(1.0, STAND_EYES, 0.5), turn: Quat::around(Vec3::X, -0.25) };
        let cp1 = CarryPose::new(eye, PART_CW5, 0.25);
        let cp2 = CarryPose::new(eye, PART_CW5_2, 0.25);
        assert!(cp1.part.at.distance(cp2.part.at) < 1e-6);
        assert!(cp1.part.turn.forward().distance(cp2.part.turn.forward()) < 1e-6);

        // 2. Dual 5 kg counterweights stack flush (48 mm spacing) coaxial on EQ shaft.
        let mut session = Session::new();
        session.me = session.world.spawn((Walker::default(),));
        let entities = items::spawn_gear(&mut session.world, Entity::NONE);
        let tripod = entities[PART_TRIPOD as usize];
        let head = entities[PART_EQ_HEAD as usize];
        let cw1 = entities[PART_CW5 as usize];
        let cw2 = entities[PART_CW5_2 as usize];
        let meridian = entities[PART_MERIDIAN_8 as usize];
        let bahtinov = entities[PART_BAHTINOV as usize];
        let altaz = entities[PART_ALTAZ_HEAD as usize];

        session.world.get_mut::<GearItem>(tripod).unwrap().state = STATE_FITTED;
        session.world.get_mut::<Spot>(tripod).unwrap().at = Vec3::new(1.0, 0.035, 0.5).wide();
        for (child, parent) in
            [(head, tripod), (cw1, head), (cw2, head), (meridian, head), (bahtinov, meridian)]
        {
            let mut g = session.world.get_mut::<GearItem>(child).unwrap();
            g.state = STATE_FITTED;
            g.parent = parent;
        }
        items::sync_fitted_transforms(&mut session.world);

        let scene = field_scene(&mut gear, &session, AFTER_TRANSFER);
        let ra_b = body(&scene, named("equipment", 14));
        let cw1_b = body(&scene, named("equipment", 11));
        let cw2_b = body(&scene, named("equipment", 30));
        let shaft_axis = ra_b.turn.turn(items::eq_dec_axis());
        let expected_cw2 = cw1_b.at - shaft_axis * eq_sim::CW5_THICKNESS_M;
        assert!(
            cw2_b.at.distance(expected_cw2) < 0.0005,
            "2nd CW disc must stack 48 mm flush outside 1st disc: err {:.3} mm",
            cw2_b.at.distance(expected_cw2) * 1000.0
        );
        assert!((cw2_b.at - ra_b.at).along_plane(shaft_axis).length() < 0.0005);

        // 3. 8" Bahtinov mask seats flush on Meridian 8's front aperture mouth.
        let m8_b = body(&scene, named("equipment", 22));
        let mask_b = body(&scene, named("equipment", 8));
        let mask_center_world =
            mask_b.at + (mask_b.turn * IMPORT.inverse()).turn(Vec3::new(0.0, 0.118, -0.575));
        let expected_mouth = m8_b.at + m8_b.turn.turn(Vec3::new(0.0, 0.146, -0.220));
        assert!(
            mask_center_world.distance(expected_mouth) < 0.0005,
            "8\" Bahtinov must seat on Meridian 8 front aperture: err {:.3} mm",
            mask_center_world.distance(expected_mouth) * 1000.0
        );

        // 4. Meridian 8 seats 0.00 mm flush on Alt-Az saddle across altitudes.
        for child in [cw1, cw2, head] {
            let mut g = session.world.get_mut::<GearItem>(child).unwrap();
            g.state = STATE_HOME;
            g.parent = Entity::NONE;
        }
        {
            let mut g = session.world.get_mut::<GearItem>(altaz).unwrap();
            g.state = STATE_FITTED;
            g.parent = tripod;
            let mut m = session.world.get_mut::<GearItem>(meridian).unwrap();
            m.state = STATE_FITTED;
            m.parent = altaz;
            m.az = 1.1;
            m.alt = 48.0 * DEG;
        }
        items::sync_fitted_transforms(&mut session.world);
        let _ = field_scene(&mut gear, &session, 0.0);
        let altaz_scene = field_scene(&mut gear, &session, AFTER_TRANSFER);
        let saddle_b = body(&altaz_scene, named("equipment", 29));
        let m8_altaz_b = body(&altaz_scene, named("equipment", 22));
        let expected_seat = saddle_b.at + saddle_b.turn.turn(ALTAZ_SADDLE_SEAT_LOCAL);
        assert!(
            m8_altaz_b.at.distance(expected_seat) < 0.0005,
            "Meridian 8 must seat 0.00 mm flush on Alt-Az saddle: err {:.3} mm",
            m8_altaz_b.at.distance(expected_seat) * 1000.0
        );

        // 5. MountSmoother handles continuous joint-space meridian flips smoothly across ±π.
        let mut smoother = MountSmoother::default();
        let start_ra = -85.0 * DEG;
        let target_ra = 85.0 * DEG;
        let start_dec = 172.0 * DEG;
        let target_dec = 188.0 * DEG; // crosses +180° -> -172° wrap boundary
        let dur = eq_sim::meridian_flip_duration_s(start_ra, start_dec, target_ra, target_dec);
        let mut prev_ra = smoother.eq_ra.snap(start_ra);
        let mut prev_dec = smoother.eq_dec.snap(wrap_rad(start_dec));
        let frames = ((dur + 0.5) * 60.0).ceil() as u32;
        for f in 1..=frames {
            // 20 Hz server snapshot cadence (every 3 frames).
            let snap_t = ((f / 3) * 3) as f32 / 60.0;
            let (s_ra, s_dec, _) =
                eq_sim::sample_meridian_flip(start_ra, start_dec, target_ra, target_dec, snap_t, dur);
            let ra_now = smoother.eq_ra.update_linear(s_ra, 1.0 / 60.0, 0.85);
            let dec_now = smoother.eq_dec.update_signed_rad(wrap_rad(s_dec), 1.0 / 60.0, 0.85);
            let d_ra = ra_now - prev_ra;
            let d_dec = wrap_rad(dec_now - prev_dec);
            assert!((-1e-4..0.02).contains(&d_ra), "frame {f}: unexpected RA jump {d_ra}");
            assert!((-1e-4..0.02).contains(&d_dec), "frame {f}: unexpected DEC jump across ±π {d_dec}");
            prev_ra = ra_now;
            prev_dec = dec_now;
        }
        assert!((prev_ra - target_ra).abs() < 1e-3);
        assert!(wrap_rad(prev_dec - wrap_rad(target_dec)).abs() < 1e-3);
    }

    #[test]
    fn wave19_harmonic_four_piece_articulation_and_three_disc_cw_stack() {
        let mut gear = field_gear();
        load_pack(&gear.parts, include_bytes!("../assets/gear.pack"));
        load_pack(&gear.burrow, include_bytes!("../assets/burrow.pack"));
        load_pack(&gear.observatory_gear, include_bytes!("../assets/observatory_gear.pack"));
        load_pack(&gear.harmonic, include_bytes!("../assets/harmonic.pack"));

        // 1. CarryPose for PART_HARMONIC_HEAD matches PART_EQ_HEAD, and only the two 5 kg discs share the centred carry.
        let eye = Joint { at: Vec3::new(1.0, STAND_EYES, 0.5), turn: Quat::around(Vec3::X, -0.25) };
        let cp_eq = CarryPose::new(eye, PART_EQ_HEAD, 0.25);
        let cp_harm = CarryPose::new(eye, PART_HARMONIC_HEAD, 0.25);
        assert!(cp_eq.part.at.distance(cp_harm.part.at) < 1e-6);
        let cp_cw5 = CarryPose::new(eye, PART_CW5, 0.25);
        let twin = CarryPose::new(eye, PART_CW5_2, 0.25);
        assert!(cp_cw5.part.at.distance(twin.part.at) < 1e-6);
        assert!(two_hands(PART_CW5) && two_hands(PART_CW5_2));
        for kind in [PART_CW25, PART_CW15] {
            let cp = CarryPose::new(eye, kind, 0.25);
            assert!(!two_hands(kind));
            assert!((cp.part.at - cp_cw5.part.at).dot(eye.turn.right()) > 0.06);
            assert!(cp.part.turn.up().distance(Vec3::Y) < 1e-6);
        }

        // 2. Three stacked CW discs (5.0 + 2.5 + 1.5 kg) render flush along the EQ shaft.
        let mut session = Session::new();
        session.me = session.world.spawn((Walker::default(),));
        let entities = items::spawn_gear(&mut session.world, Entity::NONE);
        let tripod = entities[PART_TRIPOD as usize];
        let eq_head = entities[PART_EQ_HEAD as usize];
        let harmonic = entities[PART_HARMONIC_HEAD as usize];
        let cw5 = entities[PART_CW5 as usize];
        let cw25 = entities[PART_CW25 as usize];
        let cw15 = entities[PART_CW15 as usize];

        session.world.get_mut::<GearItem>(tripod).unwrap().state = STATE_FITTED;
        session.world.get_mut::<Spot>(tripod).unwrap().at = Vec3::new(1.0, 0.035, 0.5).wide();
        for (child, parent) in [(eq_head, tripod), (cw15, eq_head), (cw25, eq_head), (cw5, eq_head)] {
            let mut g = session.world.get_mut::<GearItem>(child).unwrap();
            g.state = STATE_FITTED;
            g.parent = parent;
        }
        items::sync_fitted_transforms(&mut session.world);
        let scene = field_scene(&mut gear, &session, AFTER_TRANSFER);
        let ra_b = body(&scene, named("equipment", 14));
        let b5 = body(&scene, named("equipment", 11));
        let b25 = body(&scene, named("equipment", 31));
        let b15 = body(&scene, named("equipment", 32));
        let shaft = ra_b.turn.turn(items::eq_dec_axis());
        let expected_25 = b5.at - shaft * (0.5 * (eq_sim::CW5_THICKNESS_M + eq_sim::CW25_THICKNESS_M));
        let expected_15 = b25.at - shaft * (0.5 * (eq_sim::CW25_THICKNESS_M + eq_sim::CW15_THICKNESS_M));
        assert!(b25.at.distance(expected_25) < 0.0005);
        assert!(b15.at.distance(expected_15) < 0.0005);

        // 3. Swap to PART_HARMONIC_HEAD and verify 0.00 mm articulation for all 3 Vixen OTAs!
        for child in [cw5, cw25, cw15, eq_head] {
            let mut g = session.world.get_mut::<GearItem>(child).unwrap();
            g.state = STATE_HOME;
            g.parent = Entity::NONE;
        }
        {
            let mut g = session.world.get_mut::<GearItem>(harmonic).unwrap();
            g.state = STATE_FITTED;
            g.parent = tripod;
        }
        for (tube_kind, tube_body_id) in
            [(PART_LARKSPUR_80, 12_u64), (PART_BURROW_127, 21), (PART_MERIDIAN_8, 22)]
        {
            let tube = entities[tube_kind as usize];
            {
                let mut g = session.world.get_mut::<GearItem>(tube).unwrap();
                g.state = STATE_FITTED;
                g.parent = harmonic;
            }
            items::sync_fitted_transforms(&mut session.world);
            let _ = field_scene(&mut gear, &session, 0.0);
            for (lat_deg, ra_deg, dec_deg) in [(25.0_f32, -45.0_f32, 30.0_f32), (52.0, 65.0, -35.0)] {
                {
                    let mut eq = session.world.get_mut::<eq_sim::EqSetup>(tripod).unwrap();
                    eq.polar_alt_err_deg = lat_deg - eq_sim::SITE_LAT_DEG;
                    eq.ra_angle_rad = ra_deg * DEG;
                    eq.dec_angle_rad = dec_deg * DEG;
                }
                items::sync_fitted_transforms(&mut session.world);
                let h_scene = field_scene(&mut gear, &session, AFTER_TRANSFER);
                let head_b = body(&h_scene, named("equipment", 33));
                let cradle_b = body(&h_scene, named("equipment", 34));
                let ra_hb = body(&h_scene, named("equipment", 35));
                let saddle_b = body(&h_scene, named("equipment", 36));
                let tube_b = body(&h_scene, named("equipment", tube_body_id));
                assert!(cradle_b.at.distance(head_b.at + head_b.turn.turn(items::HARMONIC_PIVOT)) < 0.0005);
                assert!(
                    ra_hb.at.distance(cradle_b.at + cradle_b.turn.turn(items::HARMONIC_RA_OFFSET)) < 0.0005
                );
                assert!(saddle_b.at.distance(ra_hb.at) < 0.0005);
                let dec_up = saddle_b.turn.turn(items::eq_dec_axis());
                let expected_tube = saddle_b.at
                    + dec_up * (items::HARMONIC_SADDLE_BED_Y + items::vixen_rail_offset_y(tube_kind));
                assert!(
                    tube_b.at.distance(expected_tube) < 0.0005,
                    "tube {tube_kind} at lat {lat_deg}° RA {ra_deg}° DEC {dec_deg}° drifted {:.3} mm",
                    tube_b.at.distance(expected_tube) * 1000.0
                );
            }
            let mut g = session.world.get_mut::<GearItem>(tube).unwrap();
            g.state = STATE_HOME;
            g.parent = Entity::NONE;
        }
    }

    #[test]
    fn watch_eases_in_camera_space_and_yields_to_heavy_loads() {
        let mut gear = field_gear();
        let data = gear.arms.moving("arms").unwrap();
        let eye = Joint { at: Vec3::Y, turn: Quat::around(Vec3::X, -0.9) };
        let mut scene =
            Scene::empty(das_render::Eye { at: eye.at.wide(), turn: eye.turn, field_of_view: 1. });
        let sample = |gear: &mut Gear, scene: &mut Scene, kind: Option<u32>| {
            let carry = kind.map(|k| CarryPose::new(eye, k, 0.));
            let sleeves = gear.draw_sleeves(scene, eye, 0., 0.11, carry, 0).unwrap();
            ["LHand", "RHand"].map(|name| {
                let at = sleeves.pose.at[data.bone(name).unwrap()];
                let wrist = sleeves.root.child(IMPORT.turn(at), Quat::NONE);
                eye.turn.inverse().turn(wrist.at - eye.at)
            })
        };
        let part = Some(PART_EYEPIECE_32);
        let [down, right] = sample(&mut gear, &mut scene, part);
        gear.set_watch_raised(true);
        let [half, _] = sample(&mut gear, &mut scene, part);
        let [up, holding] = sample(&mut gear, &mut scene, part);
        assert!(half.distance(down.blend(up, 0.5)) < 0.001);
        assert!(up.distance(Vec3::new(-0.038, -0.046, -0.306)) < 0.001);
        assert!(holding.distance(right) < 0.001);
        assert!(sample(&mut gear, &mut scene, None)[0].distance(up) < 0.001);
        for _ in 0..2 {
            let [left, right] = sample(&mut gear, &mut scene, Some(PART_TRIPOD));
            assert!(left.distance(Vec3::new(-right.x, right.y, right.z)) < 0.001);
        }
        assert_eq!(gear.watch.progress, 0.);
    }

    #[test]
    fn both_palms_close_on_the_mount_at_level_and_downward_pitch() {
        let parts = arms();
        let bones = parts
            .iter()
            .find_map(|part| match part {
                Part::Bones { bones, .. } => Some(bones),
                _ => None,
            })
            .unwrap();
        let rig = Skeleton::of(bones);
        let bone = |name: &str| bones.iter().position(|b| b.name == name);
        for kind in [PART_TRIPOD, PART_EQ_HEAD] {
            for pitch in [0., -0.87, -1.3] {
                let eye = Joint { turn: Quat::around(Vec3::X, pitch), ..Joint::default() };
                let carry = CarryPose::new(eye, kind, 0.6);
                let take = parts
                    .iter()
                    .find_map(|part| match part {
                        Part::Take { take, .. } if take.name == carry.clip.name => Some(take),
                        _ => None,
                    })
                    .unwrap();
                let mut pose = Pose::of_take(&rig, take, carry.seconds * RATE);
                let root = carry.root(&mut pose, &rig, bone);
                for (side, sign) in [("R", 1.), ("L", -1.)] {
                    let at = |digit| {
                        let point = pose.at[bone(&format!("{side}Finger{digit}")).unwrap()];
                        let world = root.at + root.turn.turn(IMPORT.turn(point));
                        let p = carry.part.turn.inverse().turn(world - carry.part.at);
                        if kind == PART_TRIPOD { Quat::around(Vec3::Y, PI / 3.).turn(p) } else { p }
                    };
                    let centre = if kind == PART_TRIPOD {
                        Vec3::new(sign * 0.129, 0.714, 0.074)
                    } else {
                        Vec3::new(sign * 0.047, 0.087, 0.)
                    };
                    let thumb = at("02") - centre;
                    let index = at("12") - centre;
                    assert!(
                        thumb.length() < 0.076 && index.length() < 0.076,
                        "{kind} {side} {pitch}: {thumb:?} {index:?}"
                    );
                    assert!(thumb.z * index.z < 0., "thumb and finger must straddle the grip");
                }
            }
        }
    }

    #[test]
    fn shoulder_ends_stay_outside_the_yard_view() {
        let parts = arms();
        let bones = parts
            .iter()
            .find_map(|part| match part {
                Part::Bones { bones, .. } => Some(bones),
                _ => None,
            })
            .unwrap();
        let points = parts
            .iter()
            .find_map(|part| match part {
                Part::Level { shape: 0, level: 0, mesh } => Some(&mesh.points),
                _ => None,
            })
            .unwrap();
        let bone = |name: &str| bones.iter().position(|b| b.name == name);
        let skeleton = Skeleton::of(bones);
        let shoulders: Vec<u8> = points
            .as_chunks::<POINT_BYTES>()
            .0
            .iter()
            .filter(|vertex| {
                let i = (0..4).max_by_key(|i| vertex[36 + i]).unwrap();
                bones[usize::from(vertex[32 + i])].name.ends_with("UpTwist")
            })
            .flatten()
            .copied()
            .collect();
        assert!(!shoulders.is_empty());
        for kind in [
            PART_DOB_BASE,
            PART_BIG_TUB_8,
            PART_EYEPIECE_9,
            PART_FINDER_850,
            PART_BAHTINOV,
            PART_TRIPOD,
            PART_EQ_HEAD,
        ] {
            let start = CarryPose::new(Joint::default(), kind, 0.);
            let take = parts
                .iter()
                .find_map(|part| match part {
                    Part::Take { take, .. } if take.name == start.clip.name => Some(take),
                    _ => None,
                })
                .unwrap();
            let mut pose = Pose::of_take(&skeleton, take, 0.);
            let shift = start.root(&mut pose, &skeleton, bone).at - start.hands.at;
            let ends: Vec<_> = skinned(&shoulders, &skeleton, &pose).map(|end| end + shift).collect();
            let mut worst = f32::NEG_INFINITY;
            for step in -135..=135 {
                let eye = Joint { turn: Quat::around(Vec3::X, step as f32 * 0.01), ..Joint::default() };
                let held = CarryPose::new(eye, kind, 0.);
                let camera = Joint { turn: eye.turn.inverse(), ..Joint::default() };
                let root = camera.child(held.hands.at, held.hands.turn);
                for &end in &ends {
                    let p = root.at + root.turn.turn(end);
                    // 1 radian vertical, 16:9, with no near-plane allowance.
                    let inside = (-p.z * 0.547 - p.y.abs()).min(-p.z * 0.973 - p.x.abs());
                    worst = worst.max(inside);
                }
            }
            println!("{} shoulder margin {:.3} mm", items::spec(kind).id, -worst * 1000.);
            assert!(worst < 0., "check upper sleeve for part {kind}");
        }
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
                Part::Level { shape: 0, level: 0, mesh } => Some(&mesh.points),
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
                Part::Level { shape: 0, level: 0, mesh } => Some(&mesh.points),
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

    #[test]
    fn smooth_axis_constant_goto_slew_has_low_velocity_cv_at_55_and_60_fps_and_zero_overshoot() {
        let slew_deg_s = 8.0_f64;
        let snap_period_s = 0.050_f64; // 3 server ticks at 60 Hz (20 Hz snapshots)
        let stop_time_s = 1.50_f64;
        let final_target_deg = (slew_deg_s * stop_time_s) as f32; // 12.0°

        for (label, fps, dt) in [("55 FPS", 55.0_f64, 1.0 / 55.0_f32), ("60 FPS", 60.0_f64, 1.0 / 60.0_f32)] {
            let mut axis = SmoothAxis::default();
            let mut prev = axis.update_linear(0.0, dt, 35.0);
            let mut steady_speeds = Vec::new();
            let mut max_shown = prev;
            let total_frames = ((stop_time_s + 0.50) * fps).ceil() as usize;

            for frame in 1..=total_frames {
                let t = frame as f64 / fps;
                let snap_t = ((t.min(stop_time_s) / snap_period_s) + 1e-9).floor() * snap_period_s;
                let server_target = (slew_deg_s * snap_t) as f32;
                let shown = axis.update_linear(server_target, dt, 35.0);
                let speed = (shown - prev) / dt;
                if (0.35..=stop_time_s - 0.06).contains(&t) {
                    steady_speeds.push(speed);
                }
                max_shown = max_shown.max(shown);
                prev = shown;
            }

            let mean = steady_speeds.iter().sum::<f32>() / steady_speeds.len() as f32;
            let var = steady_speeds.iter().map(|&v| (v - mean) * (v - mean)).sum::<f32>()
                / steady_speeds.len() as f32;
            let std_dev = var.sqrt();
            let cv_pct = (std_dev / mean.abs()) * 100.0;
            let min_v = steady_speeds.iter().copied().fold(f32::INFINITY, f32::min);
            let max_v = steady_speeds.iter().copied().fold(f32::NEG_INFINITY, f32::max);
            let overshoot = (max_shown - final_target_deg).max(0.0);
            println!(
                "SmoothAxis {label}: mean={mean:.4}°/s, min={min_v:.4}°/s, max={max_v:.4}°/s, CV={cv_pct:.3}%, overshoot={overshoot:.6}°, settled={prev:.6}°"
            );

            assert!(
                (mean - slew_deg_s as f32).abs() < 0.15,
                "{label}: mean speed drifted from {slew_deg_s}°/s: {mean:.4}°/s"
            );
            assert!(
                cv_pct < 5.0,
                "{label}: per-frame velocity CV must be < 5%, got {cv_pct:.3}% (min={min_v:.3}, max={max_v:.3})"
            );
            assert!(
                overshoot <= 1e-6,
                "{label}: SmoothAxis must have 0 overshoot on stop, got {overshoot:.6}° (max={max_shown:.6}° vs {final_target_deg:.6}°)"
            );
            assert!(
                (prev - final_target_deg).abs() < 1e-4,
                "{label}: SmoothAxis failed to settle onto final target: {prev:.6}° vs {final_target_deg:.6}°"
            );
        }

        // Also verify reverse (negative) direction and signed-radian wrapping around ±π.
        let mut neg = SmoothAxis::default();
        let dt = 1.0 / 55.0_f32;
        let mut prev = neg.update_signed_rad(0.0, dt, 0.85);
        let rate = -8.0_f32 * DEG;
        let mut min_shown = prev;
        let mut t = 0.0_f32;
        for _ in 0..110 {
            t += dt;
            let snap_t = (t.min(1.20) / 0.050).floor() * 0.050;
            let target = wrap_rad(rate * snap_t);
            let shown = neg.update_signed_rad(target, dt, 0.85);
            min_shown = min_shown.min(shown);
            prev = shown;
        }
        let final_neg = rate * 1.20;
        assert!(
            min_shown >= final_neg - 1e-5,
            "negative slew overshot: min={min_shown:.6} rad vs final={final_neg:.6} rad"
        );
        assert!(
            (prev - final_neg).abs() < 1e-4,
            "negative slew failed to settle: {prev:.6} vs {final_neg:.6}"
        );
    }

    const SHED_VIEWS: [(u32, f32, f32, f32, f32); 4] = [
        (PART_HARMONIC_HEAD, 6.81, -1.39, -0.2213, -0.5936),
        (PART_EQ_HEAD, 8.65, -0.62, 0.2158, -0.7528),
        (PART_BIG_TUB_8, 9.18, -0.68, -1.5548, -0.3715),
        (PART_DOB_BASE, 8., -0.67, 0.5493, -0.7923),
    ];

    #[test]
    fn harmonic_drop_clears_the_shed_cabinet_before_descending() {
        let kind = PART_HARMONIC_HEAD;
        let spec = items::spec(kind);
        let mut faces = contact_faces(&contact_meshes(), spec.id);
        let bounds = Bounds::build(&mut faces);
        let mut gear = field_gear();
        let skin = arm_mesh();
        let rig = Skeleton::of(&gear.arms.moving("arms").unwrap().bones);
        let (_, x, z, yaw, pitch) = SHED_VIEWS.into_iter().find(|view| view.0 == kind).unwrap();
        let eye = Joint {
            at: Vec3::new(x, STAND_EYES + 0.049, z),
            turn: Quat::around(Vec3::Y, yaw) * Quat::around(Vec3::X, pitch),
        };
        let start = Joint { at: spec.home_at, turn: spec.home_turn };
        let carry = CarryPose::new(eye, kind, 0.).part;
        let turn = Quat::around(Vec3::Y, yaw);
        let floor = Joint { at: Vec3::new(x, 0.045, z) + turn.forward() * 0.695, turn };
        let mut scene =
            Scene::empty(das_render::Eye { at: eye.at.wide(), turn: eye.turn, field_of_view: 1. });
        // Either the complete mesh is above the cabinet top, or it is
        // wholly in front of the lip. This includes the compound saddle.
        let clear = |pose: Joint| {
            let low = faces
                .iter()
                .flatten()
                .map(|&p| pose.at + pose.turn.turn(p * 0.001))
                .fold(Vec3::new(100., 100., 100.), Vec3::min);
            assert!(low.y >= 0.567 || low.z >= -2.594 + 0.705 * 0.5, "cabinet penetration {low:?}");
        };
        let mut item = GearItem { kind, state: STATE_HOME, ..GearItem::default() };
        for ms in [99, 144, 735, 800, 1050] {
            let mut motion = Transfer { world: start, ..Transfer::default() };
            item.state = STATE_HOME;
            motion.advance(item, Entity::NONE, 0.);
            item.state = STATE_CARRIED;
            motion.advance(item, Entity::NONE, 0.);
            motion.world = motion.sample(item, carry);
            motion.advance(item, Entity::NONE, ms as f32 * 0.001);
            motion.world = motion.sample(item, carry);
            let last = motion.world;
            item.state = STATE_LOOSE;
            motion.advance(item, Entity::NONE, 0.);
            for tick in 0..=200 {
                motion.progress = tick as f32 / 200.;
                let shown = motion.sample(item, floor);
                if tick == 0 {
                    assert_eq!(shown.at, last.at);
                    assert_eq!(shown.turn, last.turn);
                    let pickup = motion.pickup.unwrap();
                    assert_eq!(pickup.retrace, Some(pickup.reach));
                    assert_eq!(pickup.carry.at.along_plane(Vec3::Y), floor.at.along_plane(Vec3::Y));
                    assert_eq!(pickup.carry.at.y, last.at.y + LIFT_CLEARANCE);
                }
                let pickup = motion.pickup.unwrap();
                let opening = motion.pickup_time(pickup) - pickup.seconds;
                if (0.10..0.20).contains(&opening) {
                    assert!(shown.at.y < pickup.carry.at.y && shown.at.y > floor.at.y);
                    assert_eq!(shown.at.along_plane(Vec3::Y), floor.at.along_plane(Vec3::Y));
                }
                clear(shown);
            }
            assert_eq!(motion.sample(item, floor).at, floor.at);
            let mut last: Option<Sleeves> = None;
            let dt = 1. / 60.;
            let duration = motion.duration;
            for frame in 0..=150 {
                motion.progress = (frame as f32 * dt / motion.duration).min(1.);
                motion.world = motion.sample(item, floor);
                assert_eq!(motion.duration, duration);
                let mut cp = CarryPose::new(eye, kind, 0.);
                cp.follow_transfer(&motion, item);
                let arms = gear.draw_sleeves(&mut scene, eye, 0., dt, Some(cp), 0).unwrap();
                let local = motion.world.turn.inverse();
                let at = local.turn(arms.root.at - motion.world.at);
                let turn = local * arms.root.turn;
                let points: Vec<_> =
                    skinned(&skin.points, &rig, &arms.pose).map(|p| (at + turn.turn(p)) * 1000.).collect();
                assert_eq!(first_crossing(&skin, &points, &bounds, &faces), None, "Q {ms}, frame {frame}");
                if let Some(prev) = last {
                    for i in [4, 25] {
                        let wrist = |s: &Sleeves| s.root.child(IMPORT.turn(s.pose.at[i]), Quat::NONE).at;
                        assert!(wrist(&prev).distance(wrist(&arms)) < 0.045, "Q {ms}, frame {frame}");
                        for j in i - 3..=i {
                            let q = |s: &Sleeves| s.root.turn * IMPORT * s.pose.turn[j];
                            assert!(
                                q(&prev).angle_to(q(&arms)) < 18. * DEG,
                                "Q {ms}, frame {frame} joint {j}"
                            );
                        }
                    }
                }
                last = Some(arms);
                if motion.progress == 1. {
                    break;
                }
            }
        }
        // Also exercise a direct drop when only the elevated pose is
        // available, without a preceding local pickup to continue.
        let mut drop = Transfer { start, ..Transfer::default() };
        for tick in 0..=200 {
            drop.progress = tick as f32 / 200.;
            clear(drop.sample(item, floor));
        }
    }

    fn glove_gaps(skin: &Packed, points: &[Vec3], bounds: &Bounds, faces: &[Triangle]) -> [f32; 2] {
        glove_gaps_below(skin, points, bounds, faces, f32::INFINITY)
    }

    fn glove_gaps_below(
        skin: &Packed,
        points: &[Vec3],
        bounds: &Bounds,
        faces: &[Triangle],
        height: f32,
    ) -> [f32; 2] {
        let mut gaps = [f32::INFINITY; 2];
        let pad = Vec3::new(1., 1., 1.);
        for (v, &p) in skin.points.as_chunks::<POINT_BYTES>().0.iter().zip(points) {
            if p.y < height && (4..20).contains(&(v[32] % 21)) {
                let side = usize::from(v[32] / 21);
                bounds.near(faces, p - pad, p + pad, &mut |face| {
                    gaps[side] = gaps[side].min(clearance(p, face));
                });
            }
        }
        gaps
    }

    // Orbit the planted load. Zero is the normal carry heading, so
    // the crosswise tube starts a quarter turn from the other three.
    struct PickupView {
        at: Vec3,
        yaw: f32,
        pitch: f32,
        load: Joint,
        state: u32,
    }

    fn pickup_views(kind: u32) -> Vec<PickupView> {
        let spec = items::spec(kind);
        let (_, x, z, yaw, pitch) = SHED_VIEWS.into_iter().find(|v| v.0 == kind).unwrap();
        let mut views = vec![(x, z, yaw, pitch)];
        if kind == PART_DOB_BASE {
            // Actual standing views between the shed cabinets.
            views.extend([
                (8.24, -1.42, 1.30356, -0.9289),
                (8.539, -1.418, 1.36978, -0.7865),
                (6.72, -1.48, -1.32581, -1.0292),
            ]);
        }
        let mut cases = views
            .into_iter()
            .map(|(x, z, yaw, pitch)| PickupView {
                at: Vec3::new(x, 0.049, z),
                yaw,
                pitch,
                load: Joint { at: spec.home_at, turn: spec.home_turn },
                state: STATE_HOME,
            })
            .collect::<Vec<_>>();
        // Walk around the shelf height, then repeat on clear ground at
        // a closer range. The steep sightline changes the elbow bend.
        for degrees in [
            -180_i32, -150, -135, -120, -116, -110, -90, -75, -45, 0, 45, 75, 90, 110, 116, 120, 135, 150,
            180,
        ] {
            let yaw = degrees as f32 * DEG - if kind == PART_BIG_TUB_8 { FRAC_PI_2 } else { 0. };
            let back = Quat::around(Vec3::Y, yaw).turn(Vec3::Z);
            let mut at = spec.home_at + back * 1.20;
            at.y = 0.049;
            cases.push(PickupView {
                at,
                yaw,
                pitch,
                load: Joint { at: spec.home_at, turn: spec.home_turn },
                state: STATE_HOME,
            });
            if matches!(degrees.abs(), 0 | 45 | 75 | 90 | 110 | 120 | 135 | 150 | 180)
                || (kind == PART_DOB_BASE && degrees.abs() == 116)
            {
                let load =
                    Joint { at: Vec3::Y * items::resting_y_on_surface(kind, 0.), turn: spec.home_turn };
                let aim = match kind {
                    PART_DOB_BASE => 0.39,
                    PART_EQ_HEAD => 0.21,
                    _ => 0.16,
                };
                cases.push(PickupView {
                    at: back * 0.97,
                    yaw,
                    pitch: atan2(aim - STAND_EYES, 0.97),
                    load,
                    state: STATE_LOOSE,
                });
            }
        }
        // Use the same release and heading as Q, then approach from
        // behind once the load has settled on level ground.
        let mut session = Session::<Telescope>::new();
        let feet = Spot { at: Vec3::Z.wide(), ..Spot::default() };
        let player =
            session.world.spawn((feet, Walker::default(), Legs { eyes: STAND_EYES, ..Legs::default() }));
        let item = session.world.spawn((
            Spot::default(),
            GearItem { kind, state: STATE_CARRIED, holder: player, ..GearItem::default() },
        ));
        assert!(items::drop_item(&mut session.world, player, item));
        assert_eq!(session.world.get::<Spot>(player).unwrap().at, feet.at);
        let dropped = session.world.get::<Spot>(item).unwrap();
        let mut at = dropped.at.narrow();
        at.y = items::resting_y_on_surface(kind, 0.);
        let rear = cases.last().unwrap();
        cases.push(PickupView {
            at: at.along_plane(Vec3::Y) + dropped.turn.turn(rear.at),
            yaw: rear.yaw + atan2(-dropped.turn.forward().x, -dropped.turn.forward().z),
            pitch: rear.pitch,
            load: Joint { at, turn: dropped.turn },
            state: STATE_LOOSE,
        });

        // Repeat the yard pickups with a fixed camera heading and turn
        // the dropped load instead. Include the oblique grip reversals.
        let aim = match kind {
            PART_DOB_BASE => 0.39,
            PART_EQ_HEAD => 0.21,
            PART_HARMONIC_HEAD => 0.155,
            _ => 0.16,
        };
        let y = if kind == PART_EQ_HEAD { 0.096 } else { items::resting_y_on_surface(kind, 0.) };
        for degrees in [0, -90, 90, -150, 150, 180, 135, -135, 165, -165, 110, -110, 116, -116, 120, -120] {
            let yaw = if kind == PART_BIG_TUB_8 { FRAC_PI_2 } else { 0. } - degrees as f32 * DEG;
            cases.push(PickupView {
                at: Vec3::new(-4., 0.002, 1.12),
                yaw: 0.,
                pitch: atan2(aim - STAND_EYES - 0.002, 0.97),
                load: Joint { at: Vec3::new(-4., y, 0.15), turn: Quat::around(Vec3::Y, yaw) },
                state: STATE_LOOSE,
            });
        }
        if kind == PART_DOB_BASE {
            for (degrees, height) in [(150., 0.004), (180., 0.002)] {
                let yaw = degrees * DEG;
                let load = Joint { at: Vec3::new(-4., 0., 0.22), turn: Quat::NONE };
                cases.push(PickupView {
                    at: load.at + Vec3::Y * height + Quat::around(Vec3::Y, yaw).turn(Vec3::Z) * 0.97,
                    yaw,
                    pitch: atan2(aim - STAND_EYES - 0.002, 0.97),
                    load,
                    state: STATE_LOOSE,
                });
            }
        }
        if kind == PART_BIG_TUB_8 {
            // Include the obliques on either side of the grip reversal.
            for degrees in [0, -45, 45, -75, 75, -90, 90, -120, 120, -135, 135, -150, 150, 180] {
                let yaw = degrees as f32 * DEG - FRAC_PI_2;
                for altitude in [0., 17., 30., 45., 60., 80.] {
                    cases.push(PickupView {
                        at: Quat::around(Vec3::Y, yaw).turn(Vec3::Z) * 0.97,
                        yaw,
                        pitch: atan2(items::BEARING_HEIGHT - STAND_EYES, 0.97),
                        load: Joint {
                            at: Vec3::Y * items::BEARING_HEIGHT,
                            turn: Quat::around(Vec3::X, altitude * DEG),
                        },
                        state: STATE_FITTED,
                    });
                }
            }
        }
        cases
    }

    #[test]
    fn pickup_camera_and_multipart_pivots_stay_registered_from_both_sides() {
        use das_client::View;
        let mut peak_mm = 0_f32;
        let mut view = crate::TelescopeView { gear: field_gear(), ..Default::default() };
        load_pack(&view.gear.parts, include_bytes!("../assets/gear.pack"));
        load_pack(&view.gear.harmonic, include_bytes!("../assets/harmonic.pack"));
        let dt = 1. / 60.;
        for (kind, ..) in SHED_VIEWS {
            let links: &[(u64, u64, Vec3)] = match kind {
                PART_DOB_BASE => &[(3, 4, Vec3::ZERO)],
                PART_HARMONIC_HEAD => &[
                    (33, 34, items::HARMONIC_PIVOT),
                    (34, 35, items::HARMONIC_RA_OFFSET),
                    (35, 36, Vec3::ZERO),
                ],
                PART_EQ_HEAD => {
                    &[(10, 16, items::EQ_PIVOT), (16, 14, items::EQ_CROSS_FROM_PIVOT), (14, 15, Vec3::ZERO)]
                }
                _ => &[],
            };
            for PickupView { at, yaw, pitch, load, state } in pickup_views(kind) {
                let mut session = Session::new();
                let legs = Legs { height: 1.8, eyes: STAND_EYES, ..Legs::default() };
                let player = Spot { at: at.wide(), turn: Quat::around(Vec3::Y, yaw), ..Spot::default() };
                session.me = session.world.spawn((player, Walker { pitch, ..Walker::default() }, legs));
                let spot = Spot { at: load.at.wide(), turn: load.turn, ..Spot::default() };
                let entity = session.world.spawn((spot, GearItem { kind, state, ..GearItem::default() }));
                view.gear.transfers.clear();
                let camera = view.camera(&session, 0.).unwrap().spot;
                for frame in 0..=180 {
                    if frame == 1 {
                        let mut item = session.world.get_mut::<GearItem>(entity).unwrap();
                        item.state = STATE_CARRIED;
                        item.holder = session.me;
                    }
                    let t = frame as f64 * f64::from(dt);
                    let now = view.camera(&session, t).unwrap().spot;
                    assert_eq!(now.at, camera.at);
                    assert_eq!(now.turn, camera.turn);
                    let mut scene =
                        Scene::empty(das_render::Eye { at: now.at, turn: now.turn, field_of_view: 1. });
                    view.gear.draw_items(&session, t, dt, &mut scene, TargetInfo::default(), None);
                    for &(parent, child, offset) in links {
                        let a = body(&scene, named("equipment", parent));
                        let b = body(&scene, named("equipment", child));
                        let mm = (a.at + a.turn.turn(offset)).distance(b.at) * 1000.;
                        peak_mm = peak_mm.max(mm);
                        assert!(mm < 0.0005, "{kind} yaw {yaw} frame {frame} pivot {child}: {mm} mm");
                    }
                    if frame > 0 && view.gear.transfers[&entity].progress == 1. {
                        break;
                    }
                }
                assert_eq!(view.gear.transfers[&entity].progress, 1.);
            }
        }
        println!("peak pivot error {peak_mm} mm");
    }

    #[test]
    fn shed_lifts_keep_both_wrists_on_rigid_arms_at_sixty_hz() {
        audit_pickups(STATE_HOME);
    }

    #[test]
    fn heavy_pickups_keep_arms_and_jackets_apart_after_a_drop() {
        audit_pickups(STATE_LOOSE);
    }

    // One sample per 12 x 12 pixels of the 3456 x 2100 yard view.
    const WIDTH: usize = 288;
    const HEIGHT: usize = 175;

    #[derive(Clone, Copy, PartialEq)]
    enum Surface {
        Sky,
        Barrel,
        Sleeve(u8),
        Glove,
    }

    // Clip in eye space (mm) before dividing by depth. Dropping a triangle
    // that straddles the near plane would hide exactly the fold we care about.
    fn project(buffer: &mut [(f32, Surface, u8)], face: Triangle, surface: Surface) {
        let mut clipped = [Vec3::ZERO; 4];
        let mut count = 0;
        for (a, b) in edges(face) {
            if a.z <= -50. {
                clipped[count] = a;
                count += 1;
            }
            if (a.z <= -50.) != (b.z <= -50.) {
                clipped[count] = a.blend(b, (-50. - a.z) / (b.z - a.z));
                count += 1;
            }
        }
        let focal = HEIGHT as f32 * 0.5 / das_math::tan(crate::YARD_FOV * 0.5);
        for p in &mut clipped[..count] {
            let depth = -1. / p.z;
            *p = Vec3::new(
                WIDTH as f32 * 0.5 + focal * p.x * depth,
                HEIGHT as f32 * 0.5 - focal * p.y * depth,
                depth,
            );
        }
        for i in 2..count {
            let [a, b, c] = [clipped[0], clipped[i - 1], clipped[i]];
            let lo = a.min(b).min(c);
            let hi = a.max(b).max(c);
            let u = b - a;
            let v = c - a;
            let det = u.cross(v).z;
            if det.abs() < 1e-8 {
                continue;
            }
            for y in lo.y as usize..(hi.y as usize + 1).min(HEIGHT) {
                for x in lo.x as usize..(hi.x as usize + 1).min(WIDTH) {
                    let p = Vec3::new(x as f32 + 0.5, y as f32 + 0.5, 0.) - a;
                    let s = p.cross(v).z / det;
                    let t = u.cross(p).z / det;
                    if s >= 0. && t >= 0. && s + t <= 1. {
                        let depth = a.z + s * u.z + t * v.z;
                        let sample = &mut buffer[y * WIDTH + x];
                        // Record both outlines before the depth test. The
                        // nearer arm can otherwise hide a crossed silhouette.
                        if let Surface::Sleeve(side) = surface {
                            sample.2 |= 1 << side;
                        }
                        if depth > sample.0 {
                            sample.0 = depth;
                            sample.1 = surface;
                        }
                    }
                }
            }
        }
    }

    // Measure between the inside edges before depth testing, including
    // the coat panels. Compare different rows too, so a diagonal crossing
    // cannot hide between scan lines. Reversed edges give no lateral gap.
    fn sleeve_gap(buffer: &[(f32, Surface, u8)]) -> f32 {
        let rows = buffer.as_chunks::<WIDTH>().0;
        let right: [_; HEIGHT] = std::array::from_fn(|y| rows[y].iter().position(|p| p.2 & 2 != 0));
        let mut nearest = usize::MAX;
        for (y, row) in rows.iter().enumerate() {
            let Some(left) = row.iter().rposition(|p| p.2 & 1 != 0) else { continue };
            for (other, &edge) in right.iter().enumerate() {
                if let Some(x) = edge {
                    nearest = nearest.min(x.saturating_sub(left).pow(2) + y.abs_diff(other).pow(2));
                }
            }
        }
        assert_ne!(nearest, usize::MAX, "both sleeves must be in view");
        (nearest as f32).sqrt()
    }

    #[test]
    fn end_on_lifts_keep_the_barrel_in_view() {
        let kind = PART_BIG_TUB_8;
        let barrel = contact_faces(&contact_meshes(), items::spec(kind).id);
        let skin = arm_mesh();
        let panel = jacket_panel();
        let mut gear = field_gear();
        let rig = Skeleton::of(&gear.arms.moving("arms").unwrap().bones);
        let mut buffer = vec![(0., Surface::Sky, 0); WIDTH * HEIGHT];
        let mut views = 0;
        for PickupView { at, yaw, pitch, load, state } in pickup_views(kind) {
            let approach = ((yaw + FRAC_PI_2) / DEG).round() as i32;
            let altitude = (asin(load.turn.forward().y) / DEG).round() as i32;
            if state != STATE_FITTED || approach.abs() != 90 || !matches!(altitude, 45 | 60 | 80) {
                continue;
            }
            views += 1;
            let eye = Joint {
                at: at + Vec3::Y * STAND_EYES,
                turn: Quat::around(Vec3::Y, yaw) * Quat::around(Vec3::X, pitch),
            };
            let mut scene = Scene::empty(das_render::Eye {
                at: eye.at.wide(),
                turn: eye.turn,
                field_of_view: crate::YARD_FOV,
            });
            let start = load.child(-transfer_pivot(kind), Quat::NONE);
            let mut motion = Transfer { world: start, ..Transfer::default() };
            let mut item = GearItem { kind, state, ..GearItem::default() };
            let dt = 1. / 60.;
            motion.advance(item, Entity::NONE, dt);
            item.state = STATE_CARRIED;
            gear.draw_sleeves(&mut scene, eye, 0., dt, None, 0).unwrap();
            let mut peak = [0_f32; 3];
            let mut overlap = 0;
            let mut previous = None;
            for tick in 0..=160 {
                let t = tick as f32 * dt;
                motion.advance(item, Entity::NONE, dt);
                let mut cp = CarryPose::new(eye, kind, t);
                motion.world = motion.sample(item, cp.part);
                cp.follow_transfer(&motion, item);
                scene.bodies.clear();
                scene.bones.clear();
                let arms = gear.draw_sleeves(&mut scene, eye, t.into(), dt, Some(cp), 0).unwrap();
                buffer.fill((0., Surface::Sky, 0));
                let local = eye.turn.inverse();
                let world = motion.world;
                let offset = local.turn(world.at - eye.at) * 1000.;
                let turn = local * world.turn;
                for face in &barrel {
                    project(&mut buffer, face.map(|p| offset + turn.turn(p)), Surface::Barrel);
                }
                let total = buffer.iter().filter(|p| p.1 == Surface::Barrel).count();
                assert!(total > 0);
                let points: Vec<_> = skinned(&skin.points, &rig, &arms.pose)
                    .map(|p| local.turn(arms.root.at - eye.at + arms.root.turn.turn(p)) * 1000.)
                    .collect();
                for face in skin.order.as_chunks::<3>().0 {
                    let bone = skin.points[face[0] as usize * POINT_BYTES + 32];
                    let surface = if (4..20).contains(&(bone % 21)) {
                        Surface::Glove
                    } else {
                        Surface::Sleeve(bone / 21)
                    };
                    project(&mut buffer, face.map(|i| points[i as usize]), surface);
                }
                for side in [0, 21] {
                    if let Some(b) = scene.bodies.iter().find(|b| b.id == named("jacket", side)) {
                        let points: Vec<_> = panel
                            .points
                            .iter()
                            .map(|v| local.turn(b.at + b.turn.turn(v.at * b.scale)) * 1000.)
                            .collect();
                        for face in panel.order.as_chunks::<3>().0 {
                            project(
                                &mut buffer,
                                face.map(|i| points[i as usize]),
                                Surface::Sleeve((side / 21) as u8),
                            );
                        }
                    }
                }
                let visible = buffer.iter().filter(|p| p.1 == Surface::Barrel).count();
                let sleeves = buffer.iter().filter(|p| matches!(p.1, Surface::Sleeve(_))).count();
                let middle = buffer
                    .as_chunks::<WIDTH>()
                    .0
                    .iter()
                    .skip(HEIGHT / 3)
                    .take(HEIGHT / 3)
                    .flat_map(|row| &row[WIDTH / 3..2 * WIDTH / 3])
                    .filter(|p| matches!(p.1, Surface::Sleeve(_)))
                    .count();
                let shared = buffer.iter().filter(|p| p.2 == 3 && p.1 != Surface::Barrel).count();
                overlap = overlap.max(shared);
                let hidden = (total - visible) as f32 / total as f32;
                if (108..=141).contains(&tick) {
                    // Measure flexion from straight, independent of the grip frame.
                    let joint = |i: usize| arms.root.turn.turn(IMPORT.turn(arms.pose.at[i]));
                    let angle = |a: Vec3, b: Vec3| atan2(a.cross(b).length(), a.dot(b)) / DEG;
                    let bend = angle(joint(0) - joint(1), joint(1) - joint(4));
                    assert!(
                        bend >= 60.,
                        "{altitude}° from {approach}° tick {tick}: left elbow flexion {bend}°"
                    );
                    if approach == -90 && tick >= 114 {
                        // A bent arm can still look straight along the sightline.
                        let screen = |i| {
                            let p = local.turn(arms.root.at - eye.at + joint(i));
                            Vec3::new(p.x, p.y, 0.) / -p.z
                        };
                        let visible_bend = angle(screen(0) - screen(1), screen(1) - screen(4));
                        assert!(
                            visible_bend >= 40.,
                            "{altitude}° tick {tick}: projected left elbow flexion {visible_bend}°"
                        );
                    }
                    let panel = body(&scene, named("jacket", 21)).turn;
                    let fold = arms.root.turn * IMPORT * arms.pose.turn[41];
                    if tick >= 114 {
                        let seam = angle(joint(21) - joint(22), panel.turn(Vec3::Z));
                        let limit = if approach == -90 { 18. } else { 45. };
                        assert!(
                            seam <= limit,
                            "{altitude}° from {approach}° tick {tick}: right shoulder seam {seam}°"
                        );
                        let (last_panel, last_fold) = previous.unwrap();
                        let step = panel.angle_to(last_panel).max(fold.angle_to(last_fold)) / DEG;
                        assert!(
                            step < 6.,
                            "{altitude}° from {approach}° tick {tick}: right fold or panel turned {step}°"
                        );
                    }
                    previous = Some((panel, fold));
                }
                if approach == -90 && (90..=150).contains(&tick) {
                    // Measure height in the yard. The camera looks down, so
                    // an elbow high in the frame can still be below the eyes.
                    let elbows = [1, 22]
                        .map(|i| arms.root.at - eye.at + arms.root.turn.turn(IMPORT.turn(arms.pose.at[i])));
                    let height = elbows[0].y.max(elbows[1].y);
                    let lateral = (-elbows[0].dot(eye.turn.right())).min(elbows[1].dot(eye.turn.right()));
                    let (drop, spacing) =
                        if altitude == 45 && (102..=135).contains(&tick) { (0.30, 8.) } else { (0.10, 5.) };
                    let gap = sleeve_gap(&buffer);
                    assert!(
                        height <= -drop && lateral > 0.10,
                        "{altitude}° from {approach}° tick {tick}: elbow height {height} m, lateral {lateral} m"
                    );
                    assert!(
                        gap >= spacing,
                        "{altitude}° from {approach}° tick {tick}: sleeve gap {gap} samples"
                    );
                }
                let frame = sleeves as f32 / buffer.len() as f32;
                let center = middle as f32 / ((WIDTH / 3) * (HEIGHT / 3)) as f32;
                assert!(
                    hidden <= 0.30 && frame <= 0.30 && center < 0.5,
                    "{altitude}° from {approach}° tick {tick}: barrel hidden {hidden}, sleeve frame {frame}, center {center}"
                );
                peak = [peak[0].max(hidden), peak[1].max(frame), peak[2].max(center)];
            }
            assert!(peak[0] <= 0.123, "{altitude}° from {approach}° peak obstruction {}", peak[0]);
            assert!(overlap == 0, "{altitude}° from {approach}° shared sleeve samples {overlap}");
            println!("{altitude}° from {approach}° peak shared sleeve samples {overlap}");
            println!("{altitude}° from {approach}° peak barrel, frame, center {peak:.4?}");
        }
        assert_eq!(views, 6);
    }

    #[test]
    fn big_tub_pickups_cradle_the_barrel_below_the_axis_and_clear_the_rocker() {
        audit_pickups(STATE_FITTED);
    }

    fn audit_pickups(support: u32) {
        let panel = jacket_panel();
        let mut gear = field_gear();
        let rig = Skeleton::of(&gear.arms.moving("arms").unwrap().bones);
        let mut failures = vec![];
        let skin = arm_mesh();
        let meshes = contact_meshes();
        for (kind, ..) in SHED_VIEWS {
            let spec = items::spec(kind);
            let mut faces = contact_faces(&meshes, spec.id);
            let bounds = Bounds::build(&mut faces);
            let rocker = if support == STATE_FITTED {
                if kind != PART_BIG_TUB_8 {
                    continue;
                }
                let mut base = contact_faces(&meshes, "dobBase");
                Some((Bounds::build(&mut base), base))
            } else {
                None
            };
            for PickupView { at, yaw, pitch, load, state } in pickup_views(kind) {
                if state != support {
                    continue;
                }
                let altitude = asin(load.turn.forward().y.clamp(-1., 1.)) / DEG;
                let eye = Joint {
                    at: at + Vec3::Y * STAND_EYES,
                    turn: Quat::around(Vec3::Y, yaw) * Quat::around(Vec3::X, pitch),
                };
                let mut scene =
                    Scene::empty(das_render::Eye { at: eye.at.wide(), turn: eye.turn, field_of_view: 1. });

                let mut start = if state == STATE_LOOSE { loose_pose(kind, load) } else { load };
                if kind == PART_BIG_TUB_8 {
                    start = start.child(-transfer_pivot(kind), Quat::NONE);
                }
                let mut motion = Transfer { world: start, ..Transfer::default() };
                let mut item = GearItem { kind, state, ..GearItem::default() };
                let dt = 1. / 60.;
                motion.advance(item, Entity::NONE, dt);
                item.state = STATE_CARRIED;
                let mut last = gear.draw_sleeves(&mut scene, eye, 0., dt, None, 0).unwrap();
                let mut turn = (0_f32, 0, 0);
                let mut step = (0_f32, 0, 0);
                let mut gap = 0_f32;
                let mut planted = false;
                let mut worst_pad = 0_f32;
                let mut depth = f32::INFINITY;
                let mut rim_gap = f32::INFINITY;
                let mut scale_error = 0_f32;
                let mut longest = 0_f32;
                let span = if kind == PART_BIG_TUB_8 { Vec3::Z } else { Vec3::X };
                let rear = start.turn.turn(span).dot(eye.turn.right()) < -0.499;
                let mut poses = 0;
                for tick in 0..=180 {
                    poses += 1;
                    let t = tick as f32 * dt;
                    motion.advance(item, Entity::NONE, dt);
                    let mut cp = CarryPose::new(eye, kind, t);
                    motion.world = motion.sample(item, cp.part);
                    cp.follow_transfer(&motion, item);
                    scene.bodies.clear();
                    scene.bones.clear();
                    let sleeves = gear.draw_sleeves(&mut scene, eye, t.into(), dt, Some(cp), 0).unwrap();
                    let wrist =
                        |s: &Sleeves, i: usize| s.root.child(IMPORT.turn(s.pose.at[i]), Quat::NONE).at;
                    for i in [4, 25] {
                        let d = wrist(&last, i).distance(wrist(&sleeves, i)) * 1000.;
                        if d > step.0 {
                            step = (d, tick, i);
                        }
                        // The mounted pickup also rotates the shoulder fold.
                        let shoulder = (state == STATE_FITTED).then_some(i - 4);
                        for j in (i - 3..=i).chain(shoulder).chain(shoulder.map(|s| s + 20)) {
                            let q = |s: &Sleeves| s.root.turn * IMPORT * s.pose.turn[j];
                            let a = q(&last).angle_to(q(&sleeves)) / DEG;
                            if a > turn.0 {
                                turn = (a, tick, j);
                            }
                        }
                        let elbow = sleeves.pose.at[i - 3];
                        for joint in [i - 4, i] {
                            let length = rig.rest[i - 3].distance(rig.rest[joint]);
                            let actual = elbow.distance(sleeves.pose.at[joint]);
                            scale_error = scale_error.max((actual / length - 1.).abs());
                            assert!((actual - length).abs() < 0.00001);
                        }
                        if motion.world.at != start.at {
                            let anchor = motion.grasp.anchor(kind, i == 4);
                            gap = gap.max(
                                motion.world.child(anchor, Quat::NONE).at.distance(wrist(&sleeves, i))
                                    * 1000.,
                            );
                        }
                    }
                    let pickup = motion.pickup.expect("reachable load bypassed the planted reach");
                    if tick == 0 {
                        let top = pickup.lift(start, kind, pickup.reach + 0.061);
                        assert!(top.at.distance(start.at + Vec3::Y * 0.065) < 0.000001);
                        assert_eq!(top.turn, start.turn);
                    }
                    let elapsed = motion.pickup_time(pickup);
                    let world = motion.world;
                    if elapsed <= pickup.reach {
                        assert_eq!(world.at, start.at);
                        assert_eq!(world.turn, start.turn);
                    } else {
                        assert!(planted, "{kind} yaw {yaw} moved before both gloves seated");
                    }
                    let local = world.turn.inverse();
                    let at = local.turn(sleeves.root.at - world.at);
                    let q = local * sleeves.root.turn;
                    let points: Vec<_> = skinned(&skin.points, &rig, &sleeves.pose)
                        .map(|p| (at + q.turn(p)) * 1000.)
                        .collect();
                    assert_eq!(
                        first_crossing(&skin, &points, &bounds, &faces),
                        None,
                        "{kind} yaw {yaw} altitude {altitude:.1} tick {tick}"
                    );
                    // The rocker and floor stay fixed while the tube turns.
                    let to_world = |p: Vec3| world.at * 1000. + world.turn.turn(p);
                    if kind == PART_BIG_TUB_8 {
                        assert!(
                            points.iter().all(|&p| to_world(p).y >= 0.),
                            "yaw {yaw} altitude {altitude:.1} tick {tick} below floor"
                        );
                        if let Some((tree, base)) = &rocker {
                            // Both meshes stay fixed during reach. Check that
                            // pose once and every pose of the moving barrel.
                            if tick == 0 || elapsed > pickup.reach {
                                for face in &faces {
                                    let tri = face.map(to_world);
                                    assert!(
                                        !intersects(tri, tree, base),
                                        "yaw {yaw} altitude {altitude:.1} tick {tick} tube hit rocker"
                                    );
                                    if pickup.grasp.steep() && world.turn != start.turn {
                                        for p in tri {
                                            rim_gap = rim_gap.min(p.y - tree.high.y);
                                        }
                                        assert!(
                                            rim_gap >= 26.,
                                            "yaw {yaw} altitude {altitude:.1} tick {tick} turning clearance {rim_gap} mm"
                                        );
                                    }
                                }
                            }
                            let fixed: Vec<_> = points.iter().copied().map(to_world).collect();
                            assert_eq!(
                                first_crossing(&skin, &fixed, tree, base),
                                None,
                                "yaw {yaw} altitude {altitude:.1} tick {tick} rocker"
                            );
                        }
                    }
                    // The two jacket extensions are independent scene bodies.
                    // Put them in the same millimetre frame as the skinned arms.
                    let mut arms = [Vec::new(), Vec::new()];
                    let mut inner = [f32::INFINITY; 2];
                    let right = local.turn(eye.turn.right());
                    let eye_at = local.turn(eye.at - world.at) * 1000.;
                    let vertices = skin.points.as_chunks::<POINT_BYTES>().0;
                    for (v, &p) in vertices.iter().zip(&points) {
                        let side = usize::from(v[32] / 21);
                        let x = (p - eye_at).dot(right);
                        inner[side] = inner[side].min(if side == 0 { -x } else { x });
                    }
                    let wrists = [4, 25].map(|i| local.turn(wrist(&sleeves, i) - world.at) * 1000.);
                    for (side, arm) in arms.iter_mut().enumerate() {
                        let Some(body) =
                            scene.bodies.iter().find(|b| b.id == named("jacket", side as u64 * 21))
                        else {
                            continue;
                        };
                        longest = longest.max(body.scale.z);
                        let pts: Vec<_> = panel
                            .points
                            .iter()
                            .map(|v| {
                                let p = v.at;
                                let scaled =
                                    Vec3::new(p.x * body.scale.x, p.y * body.scale.y, p.z * body.scale.z);
                                let p =
                                    local.turn(eye.at - world.at + body.at + body.turn.turn(scaled)) * 1000.;
                                let x = (p - eye_at).dot(right);
                                inner[side] = inner[side].min(if side == 0 { -x } else { x });
                                p
                            })
                            .collect();
                        for t in panel.order.as_chunks::<3>().0 {
                            let tri = t.map(|i| pts[i as usize]);
                            assert!(
                                !intersects(tri, &bounds, &faces),
                                "{kind} yaw {yaw} altitude {altitude:.1} tick {tick} jacket {side} hit load"
                            );
                            if kind == PART_BIG_TUB_8 {
                                let fixed = tri.map(to_world);
                                assert!(
                                    fixed.iter().all(|p| p.y >= 0.),
                                    "yaw {yaw} altitude {altitude:.1} tick {tick} jacket below floor"
                                );
                                if let Some((tree, base)) = &rocker {
                                    assert!(
                                        !intersects(fixed, tree, base),
                                        "yaw {yaw} altitude {altitude:.1} tick {tick} jacket hit rocker"
                                    );
                                }
                            }
                            if rear {
                                let [a, b, c] = tri;
                                let n = (b - a).cross(c - a);
                                assert!(
                                    !wrists.iter().any(|&w| pierces(eye_at, w, tri, n)),
                                    "{kind} yaw {yaw} altitude {altitude:.1} tick {tick} jacket {side} obscured glove"
                                );
                            }
                            arm.push(tri);
                        }
                    }
                    // A separating plane excludes every triangle on both
                    // sides. At oblique angles test both sets of edges.
                    if inner[0] + inner[1] <= 0. {
                        for t in skin.order.as_chunks::<3>().0 {
                            let side = usize::from(vertices[t[0] as usize][32] / 21);
                            arms[side].push(t.map(|i| points[i as usize]));
                        }
                        let tree = Bounds::build(&mut arms[0]);
                        assert!(
                            !arms[1].iter().any(|&tri| intersects(tri, &tree, &arms[0])),
                            "{kind} yaw {yaw} altitude {altitude:.1} tick {tick} arms crossed"
                        );
                    }
                    if rear {
                        assert!(
                            inner[0] > 0. && inner[1] > 0.,
                            "{kind} yaw {yaw} altitude {altitude:.1} tick {tick} centre line {inner:?}"
                        );
                    }
                    if elapsed >= pickup.reach - PRELOAD {
                        let gaps = glove_gaps(&skin, &points, &bounds, &faces);
                        assert!(
                            gaps.into_iter().all(|gap| gap <= 0.438),
                            "{kind} yaw {yaw} altitude {altitude:.1} tick {tick} gaps {gaps:?}"
                        );
                        if kind == PART_BIG_TUB_8 {
                            // Measure contact on the bottom 18 mm of the
                            // barrel throughout preload, lift and carry.
                            let axis = transfer_pivot(kind).y * 1000.;
                            let lowest = vertices
                                .iter()
                                .zip(&points)
                                .filter(|(v, _)| (4..20).contains(&(v[32] % 21)))
                                .map(|(_, p)| p.y)
                                .fold(f32::INFINITY, f32::min);
                            depth = depth.min(axis - lowest);
                            assert!(
                                depth >= 126.,
                                "yaw {yaw} altitude {altitude:.1} tick {tick} underside cradle {depth} mm"
                            );
                            let lower = glove_gaps_below(&skin, &points, &bounds, &faces, axis - 100.);
                            assert!(
                                lower.into_iter().any(|gap| gap < 0.5),
                                "yaw {yaw} altitude {altitude:.1} tick {tick} lower gaps {lower:?}"
                            );
                        }
                        worst_pad = worst_pad.max(gaps[0]).max(gaps[1]);
                        planted |= elapsed <= pickup.reach;
                    }
                    last = sleeves;
                    if motion.progress == 1. {
                        break;
                    }
                }
                println!(
                    "{} yaw {:.2} altitude {altitude:.1} turn {turn:?} step {step:?} gap {gap} pad {worst_pad} jacket {longest} state {state} poses {poses} depth {depth} scale error {scale_error} rim gap {rim_gap}",
                    spec.id,
                    yaw / DEG
                );
                if state == STATE_FITTED && altitude >= 30. {
                    assert!(longest < 1.2, "steep jacket extension {longest} m at {altitude} degrees");
                }
                if longest >= 1.5 || turn.0 >= 18. || step.0 >= 44. || gap > 0.0002 {
                    failures.push(kind);
                }
                assert!(planted);
                assert_eq!(motion.progress, 1.);
            }
        }
        assert!(failures.is_empty(), "{failures:?}");
    }

    #[test]
    fn shed_pickups_reach_before_liftoff_and_keep_the_grip() {
        let mut gear = field_gear();
        let rig = Skeleton::of(&gear.arms.moving("arms").unwrap().bones);
        let skin = arm_mesh();
        let meshes = contact_meshes();
        // Standing pickup views in the shed, including the off-axis cabinet
        // and the tube whose support is specified at the optical centre.
        for (kind, x, z, yaw, pitch) in SHED_VIEWS {
            let spec = items::spec(kind);
            let eye = Joint {
                at: Vec3::new(x, STAND_EYES + 0.049, z),
                turn: Quat::around(Vec3::Y, yaw) * Quat::around(Vec3::X, pitch),
            };
            let mut scene =
                Scene::empty(das_render::Eye { at: eye.at.wide(), turn: eye.turn, field_of_view: 1. });
            let mut faces = contact_faces(&meshes, spec.id);
            let bounds = Bounds::build(&mut faces);
            let mut start = Joint { at: spec.home_at, turn: spec.home_turn };
            if kind == PART_BIG_TUB_8 {
                start = start.child(-transfer_pivot(kind), Quat::NONE);
            }
            let item = GearItem { kind, state: STATE_CARRIED, ..GearItem::default() };
            let mut motion = Transfer { start, ..Transfer::default() };
            let mut reverser = field_gear();
            let carry = CarryPose::new(eye, kind, 0.).part;
            let pickup = Pickup::new(kind, start, carry, false).unwrap();
            let seated_ms = ((pickup.reach - PRELOAD) * 200.).ceil() as i32 * 5;
            let check = |world: Joint, sleeves: &Sleeves, ms, frame| {
                let local = world.turn.inverse();
                let at = local.turn(sleeves.root.at - world.at);
                let turn = local * sleeves.root.turn;
                let points: Vec<_> =
                    skinned(&skin.points, &rig, &sleeves.pose).map(|p| (at + turn.turn(p)) * 1000.).collect();
                assert_eq!(
                    first_crossing(&skin, &points, &bounds, &faces),
                    None,
                    "{kind} +{ms} ms, frame {frame}"
                );
                if ms == seated_ms && frame == 0 {
                    assert_eq!(world.at, start.at);
                    let gaps = glove_gaps(&skin, &points, &bounds, &faces);
                    println!("{} planted at {ms} ms, glove gaps {gaps:.4?} mm", spec.id);
                    assert!(gaps.into_iter().all(|gap| gap < 1.));
                }
                [4, 25].map(|i| sleeves.root.child(IMPORT.turn(sleeves.pose.at[i]), Quat::NONE).at)
            };
            let mut idle = None;
            println!(
                "{} travel {:.1} mm, reach {:.3} s total {:.3} s",
                spec.id,
                start.at.distance(carry.at) * 1000.,
                pickup.reach,
                pickup.seconds
            );
            for ms in (0..=(pickup.seconds * 1000.).ceil() as i32 + 5).step_by(5) {
                let t = ms as f32 * 0.001;
                motion.progress = (t / pickup.seconds).min(1.);
                let mut cp = CarryPose::new(eye, kind, t);
                motion.world = motion.sample(item, cp.part);
                cp.follow_transfer(&motion, item);
                let sleeves = gear.draw_sleeves(&mut scene, eye, t.into(), 0.005, Some(cp), 0).unwrap();
                let wrists = check(motion.world, &sleeves, ms, 0);
                let rest = idle.get_or_insert(wrists);
                // Reverse during the reach and at closure. Check both
                // release paths from the last rendered frame to idle.
                if matches!(ms, 80 | 115 | 130 | 145..=180 | 195) || ms == seated_ms {
                    for state in [STATE_LOOSE, STATE_FITTED] {
                        let mut reverse = Transfer {
                            support: start,
                            state: Some((STATE_CARRIED, Entity::NONE, Entity::NONE)),
                            ..motion
                        };
                        let release = GearItem { state, ..item };
                        let mut last = wrists;
                        for frame in 0..=150 {
                            let dt = 1. / 60.;
                            reverse.advance(release, Entity::NONE, dt);
                            let mut cp = CarryPose::new(eye, kind, t);
                            reverse.world = reverse.sample(release, start);
                            cp.follow_transfer(&reverse, release);
                            let arms =
                                reverser.draw_sleeves(&mut scene, eye, t.into(), dt, Some(cp), 0).unwrap();
                            let next = check(reverse.world, &arms, ms, frame);
                            if frame == 0 {
                                assert_eq!(motion.world.at, reverse.world.at);
                                assert_eq!(motion.world.turn, reverse.world.turn);
                            }
                            for (p, q) in last.into_iter().zip(next) {
                                let step = p.distance(q);
                                let limit = if frame == 0 { 0.0001 } else { 0.045 };
                                assert!(
                                    step < limit,
                                    "{kind} +{ms} ms, release {state} frame {frame} step {step}"
                                );
                            }
                            last = next;
                            if frame >= 16 && reverse.progress == 1. {
                                break;
                            }
                        }
                        assert_eq!(reverse.progress, 1.);
                    }
                }
                if t > pickup.reach + 0.001 && t <= pickup.reach + 0.060 {
                    assert!(motion.world.at.y > start.at.y);
                    assert_eq!(motion.world.at.along_plane(Vec3::Y), start.at.along_plane(Vec3::Y));
                    assert_eq!(motion.world.turn, start.turn);
                }
                if t <= pickup.reach {
                    assert_eq!(motion.world.at, start.at);
                    assert_eq!(motion.world.turn, start.turn);
                }
                for (side, wrist) in wrists.into_iter().enumerate() {
                    let grip = crate::grips::contact(kind, side == 0).frame().0;
                    let anchor = motion.world.child(grip, Quat::NONE).at;
                    if ms == 115 {
                        let forward = (wrist - rest[side]).dot(eye.turn.forward());
                        assert!(
                            forward > 0.030 && wrist.distance(anchor) < rest[side].distance(anchor),
                            "{kind} side {side} did not reach toward support, forward {forward}"
                        );
                    }
                    if t >= pickup.reach - PRELOAD {
                        assert!(wrist.distance(anchor) <= 0.0000002, "{kind} side {side} +{ms} ms");
                    }
                }
            }
        }
    }

    #[test]
    fn reachable_pickups_stay_on_the_support_until_both_wrists_lock() {
        let mut gear = field_gear();
        let eye = Joint { at: Vec3::Y * STAND_EYES, turn: Quat::around(Vec3::X, -0.62) };
        let mut scene =
            Scene::empty(das_render::Eye { at: eye.at.wide(), turn: eye.turn, field_of_view: 1. });
        for spec in items::PARTS.into_iter().filter(|p| two_hands(p.kind)) {
            let kind = spec.kind;
            let item = GearItem { kind, state: STATE_CARRIED, ..GearItem::default() };
            let mut start = CarryPose::new(eye, kind, 0.).part;
            start.at += Vec3::new(0.012, -0.023, -0.042);
            let mut motion = Transfer { start, ..Transfer::default() };
            for tick in 0..=100 {
                motion.progress = tick as f32 / 100.;
                let mut cp = CarryPose::new(eye, kind, motion.progress * handling_seconds(kind));
                motion.world = motion.sample(item, cp.part);
                cp.follow_transfer(&motion, item);
                if tick <= 64 {
                    assert_eq!(motion.world.at, start.at, "{kind} moved at tick {tick}");
                    assert_eq!(motion.world.turn, start.turn);
                }
                let sleeves = gear.draw_sleeves(&mut scene, eye, 0., 0.0028, Some(cp), 0).unwrap();
                if tick >= 64 {
                    for i in [4, 25] {
                        let grip = crate::grips::contact(kind, i == 4).frame().0;
                        let wrist = sleeves.root.child(IMPORT.turn(sleeves.pose.at[i]), Quat::NONE);
                        let gap = wrist.at.distance(motion.world.child(grip, Quat::NONE).at);
                        assert!(gap < 0.001, "{kind} wrist {i} gap {gap} at {tick}");
                    }
                }
            }
        }
    }

    #[test]
    fn heavy_gloves_support_the_last_part_of_the_lift() {
        let mut gear = field_gear();
        let eye = Joint { at: Vec3::Y * STAND_EYES, turn: Quat::around(Vec3::X, -0.62) };
        let mut scene =
            Scene::empty(das_render::Eye { at: eye.at.wide(), turn: eye.turn, field_of_view: 1. });
        let skin = arm_mesh();
        let rig = Skeleton::of(&gear.arms.moving("arms").unwrap().bones);
        let meshes = contact_meshes();
        for kind in [PART_HARMONIC_HEAD, PART_BIG_TUB_8] {
            let mut faces = contact_faces(&meshes, items::mesh_id(kind));
            let bounds = Bounds::build(&mut faces);
            let mut item = GearItem { kind, state: STATE_LOOSE, ..GearItem::default() };
            let mut motion = Transfer::default();
            motion.advance(item, Entity::NONE, 0.);
            let pivot = if kind == PART_BIG_TUB_8 { Vec3::Y * 0.118 } else { Vec3::ZERO };
            motion.world =
                Joint { at: Vec3::new(0., 0.85, -0.90), turn: Quat::NONE }.child(-pivot, Quat::NONE);
            item.state = STATE_CARRIED;
            motion.advance(item, Entity::NONE, 0.);
            let carry = CarryPose::new(eye, kind, 0.).part;
            motion.world = motion.sample(item, carry);
            let reach = motion.pickup.map_or(0.180, |pickup| pickup.reach);
            assert_eq!(motion.duration, motion.pickup.map_or(0.28, |pickup| pickup.seconds));
            let dt = 1. / 60.;
            for frame in 0..=(motion.duration / dt).ceil() as usize + 1 {
                let t = frame as f32 * dt;
                let ms = (t * 1000.).round();
                motion.advance(item, Entity::NONE, if frame == 0 { 0. } else { dt });
                let mut cp = CarryPose::new(eye, kind, t);
                let carry = cp.part;
                motion.world = motion.sample(item, carry);
                cp.follow_transfer(&motion, item);
                let separation = cp.separation();
                let sleeves = gear.draw_sleeves(&mut scene, eye, t.into(), dt, Some(cp), 0).unwrap();
                let local = motion.world.turn.inverse();
                let at = local.turn(sleeves.root.at - motion.world.at);
                let turn = local * sleeves.root.turn;
                let points: Vec<_> =
                    skinned(&skin.points, &rig, &sleeves.pose).map(|p| (at + turn.turn(p)) * 1000.).collect();
                assert_eq!(first_crossing(&skin, &points, &bounds, &faces), None, "{kind} +{ms} ms");
                // Measure both rendered wrists against their authored
                // anchors on the moving housing, including the idle blend.
                let gaps = [4, 25].map(|i| {
                    let wrist = sleeves.root.child(IMPORT.turn(sleeves.pose.at[i]), Quat::NONE);
                    let grip = motion.grasp.anchor(kind, i == 4);
                    wrist.at.distance(motion.world.child(grip, Quat::NONE).at) * 1000.
                });
                let remaining = (carry.at.y - motion.world.at.y) * 1000.;
                println!(
                    "{} +{ms} ms, L/R mm {gaps:.4?}, separation {separation:.5}, lift left {remaining:.3} mm",
                    items::spec(kind).id
                );
                if t >= reach {
                    assert_eq!(separation, 0.);
                    assert!(gaps.into_iter().all(|gap| gap < 1.));
                    if t < motion.duration - 0.033 {
                        assert!(remaining > 1., "load stopped before the hands lifted it");
                    } else if motion.progress == 1. {
                        assert_eq!(motion.world.at, carry.at);
                    }
                }
            }
        }
    }

    #[test]
    fn heavy_pickup_gloves_lead_housing_during_opening_frames() {
        let start = Joint { at: Vec3::new(0., 0.85, -0.90), turn: Quat::NONE };
        let target = Joint { at: Vec3::new(0., 1.35, -0.45), turn: Quat::around(Vec3::Y, FRAC_PI_2) };
        let total_dist = start.at.distance(target.at);
        for kind in [
            PART_BIG_TUB_8,
            PART_HARMONIC_HEAD,
            PART_EQ_HEAD,
            PART_ALTAZ_HEAD,
            PART_DOB_BASE,
            PART_TRIPOD,
            PART_MERIDIAN_8,
            PART_BURROW_127,
            PART_LARKSPUR_80,
            PART_CW5,
            PART_CW5_2,
            PART_CW25,
        ] {
            assert!(is_heavy_item(kind), "expected kind {kind} to be heavy");
            assert_eq!(handling_seconds(kind), if two_hands(kind) { 0.28 } else { 0.26 });
            let item = GearItem { kind, state: STATE_CARRIED, ..GearItem::default() };
            let mut motion = Transfer { start, progress: 0.16, ..Transfer::default() };
            for tick in 0..=35 {
                let planted = Transfer { start, progress: tick as f32 / 100., ..Transfer::default() }
                    .sample(item, target);
                assert_eq!(planted.at, start.at);
                assert_eq!(planted.turn, start.turn);
            }
            let pose_16 = motion.sample(item, target);
            let moved_frac = pose_16.at.distance(start.at) / total_dist;
            let hand_16 = motion.hand_lift(kind, STATE_CARRIED, 0.);
            assert!(
                moved_frac < 0.015,
                "heavy kind {kind} must stay virtually seated during opening ~45 ms (moved {:.2}%)",
                moved_frac * 100.0
            );
            assert!(
                hand_16 > 0.17,
                "heavy kind {kind} gloves must raise briskly ahead of housing (hand_lift={hand_16:.3})"
            );
        }
    }
    fn arms_apart(scene: &Scene, skin: &Packed, panel: &Mesh, kind: u32, tick: i32) {
        let vertices = skin.points.as_chunks::<POINT_BYTES>().0;
        let mut arms = [Vec::new(), Vec::new()];
        let mut inner = [f32::INFINITY; 2];
        let mut point = |side: usize, p: Vec3| {
            let x = scene.eye.turn.inverse().turn(p).x;
            inner[side] = inner[side].min(if side == 0 { -x } else { x });
            p * 1000.
        };
        let pts: Vec<_> = vertices
            .iter()
            .map(|v| {
                let read = |i| f32::from_le_bytes(v[i..i + 4].try_into().unwrap());
                let rest = Vec3::new(read(0), read(4), read(8));
                let mut p = Vec3::ZERO;
                for i in 0..4 {
                    if v[36 + i] > 0 {
                        p += on_arm(scene, usize::from(v[32 + i]), rest) * (f32::from(v[36 + i]) / 255.);
                    }
                }
                point(usize::from(v[32] / 21), p)
            })
            .collect();
        for (side, arm) in arms.iter_mut().enumerate() {
            if let Some(body) = scene.bodies.iter().find(|b| b.id == named("jacket", 21 * side as u64)) {
                let panel_pts: Vec<_> = panel
                    .points
                    .iter()
                    .map(|v| point(side, body.at + body.turn.turn(v.at * body.scale)))
                    .collect();
                arm.extend(
                    panel.order.as_chunks::<3>().0.iter().map(|tri| tri.map(|i| panel_pts[i as usize])),
                );
            }
        }
        if inner[0] + inner[1] <= 0. {
            for tri in skin.order.as_chunks::<3>().0 {
                arms[usize::from(vertices[tri[0] as usize][32] / 21)].push(tri.map(|i| pts[i as usize]));
            }
            let tree = Bounds::build(&mut arms[0]);
            assert!(!arms[1].iter().any(|&tri| intersects(tri, &tree, &arms[0])), "crossing {kind} {tick}");
        }
    }

    #[test]
    fn walking_grabs_keep_rigid_arms_apart_and_recover_to_carry() {
        let mut gear = field_gear();
        let data = gear.arms.moving("arms").unwrap();
        let rig = Skeleton::of(&data.bones);
        let skin = arm_mesh();
        let panel = jacket_panel();
        let dt = 1. / 60.;
        for spec in items::PARTS {
            let kind = spec.kind;
            let mut peak = [0_f32; 4];
            for dir in [Vec3::Z, Vec3::X, -Vec3::X, Vec3::ZERO] {
                let (_, x, z, yaw, pitch) = SHED_VIEWS.into_iter().find(|v| v.0 == kind).unwrap_or((
                    kind,
                    spec.home_at.x,
                    spec.home_at.z + 1.,
                    0.,
                    -0.64,
                ));
                let start = Vec3::new(x, STAND_EYES + 0.049, z);
                let heading = Quat::around(Vec3::Y, yaw);
                let mut session = Session::new();
                session.me = session.world.spawn((Walker::default(),));
                let entity = items::spawn_gear(&mut session.world, Entity::NONE)[kind as usize];
                gear.transfers.clear();
                gear.carry = CarryMotion::default();
                gear.walking = 0.;
                for tick in -1..=200 {
                    if tick == 0 {
                        assert!(items::pick_up(&mut session.world, session.me, entity));
                    }
                    let t = tick.max(0) as f32 * dt;
                    let v = heading.turn(dir) * 2.4;
                    let at = start + v * t;
                    let angle = if dir == Vec3::ZERO { (5. * t).min(PI) } else { 0. };
                    let turn = Quat::around(Vec3::Y, yaw + angle) * Quat::around(Vec3::X, pitch);
                    session.world.get_mut::<Walker>(session.me).unwrap().velocity =
                        if tick > 0 { v } else { Vec3::ZERO };
                    let mut scene = Scene::empty(das_render::Eye { at: at.wide(), turn, field_of_view: 1. });
                    gear.draw_items(&session, t.into(), dt, &mut scene, TargetInfo::default(), None);
                    if tick < 0 {
                        continue;
                    }
                    let motion = &gear.transfers[&entity];
                    arms_apart(&scene, &skin, &panel, kind, tick);
                    if let Some(pickup) = motion.pickup
                        && motion.pickup_time(pickup) < pickup.reach
                    {
                        assert_eq!(motion.world.at, motion.start.at);
                    }
                    for i in [0, 21] {
                        let joint = |j: usize| on_arm(&scene, j, rig.rest[j]);
                        let wrist = joint(i + 4);
                        let upper = joint(i);
                        let elbow = joint(i + 1);
                        assert!(upper.distance(wrist) <= arm_reach(&rig, i) + 0.00001);
                        for end in [i, i + 4] {
                            let scale = joint(end).distance(elbow) / rig.rest[end].distance(rig.rest[i + 1]);
                            assert!((scale - 1.).abs() < 0.00001, "{} {dir:?} {tick} {scale}", spec.id);
                        }
                        peak[0] = peak[0].max(wrist.length());
                        peak[1] = peak[1].max(wrist.distance(joint(i)));
                        peak[2] = peak[2]
                            .max(wrist.distance(joint(i + 1)) / rig.rest[i + 4].distance(rig.rest[i + 1]));
                        if let Some(panel) = scene.bodies.iter().find(|b| b.id == named("jacket", i as u64)) {
                            peak[3] = peak[3].max(panel.scale.z);
                        }
                    }
                    if motion.progress == 1. {
                        assert!(motion.world.child(transfer_pivot(kind), Quat::NONE).at.distance(at) < 0.9);
                        for i in [4, 25] {
                            if i == 4 && !two_hands(kind) {
                                continue;
                            }
                            let grip = motion.grasp.anchor(kind, i == 4);
                            let wrist = at + on_arm(&scene, i, rig.rest[i]);
                            assert!(wrist.distance(motion.world.child(grip, Quat::NONE).at) < 0.00001);
                        }
                        break;
                    }
                }
                assert_eq!(gear.transfers[&entity].progress, 1.);
            }
            assert!(peak[0] < 2.1 && peak[3] < 1.2);
            println!("walk {} heavy={} wrist/span/scale/jacket {peak:.6?}", spec.id, is_heavy_item(kind));
        }
    }

    #[test]
    fn lowering_gear_follows_the_grip_to_touchdown_without_a_lob() {
        let mut gear = field_gear();
        let data = gear.arms.moving("arms").unwrap();
        let rig = Skeleton::of(&data.bones);
        let dt = 1. / 60.;
        for spec in items::PARTS {
            let kind = spec.kind;
            let mut session = Session::new();
            session.me = session.world.spawn((
                Walker { pitch: -0.62, ..Walker::default() },
                Spot::default(),
                Legs { radius: 0.35, eyes: STAND_EYES, ..Legs::default() },
            ));
            let entity = items::spawn_gear(&mut session.world, Entity::NONE)[kind as usize];
            assert!(items::pick_up(&mut session.world, session.me, entity));
            gear.transfers.clear();
            let at = Vec3::Y * STAND_EYES;
            let turn = Quat::around(Vec3::X, -0.62);
            let mut peak = [0_f32; 4];
            let mut planted = false;
            let mut last = None;
            let mut height = 0.;
            let mut forward = 0.;
            for tick in -1..=150 {
                if tick == 0 {
                    assert!(items::drop_item(&mut session.world, session.me, entity));
                }
                let mut scene = Scene::empty(das_render::Eye { at: at.wide(), turn, field_of_view: 1. });
                gear.draw_items(&session, tick as f64 / 60., dt, &mut scene, TargetInfo::default(), None);
                let motion = &gear.transfers[&entity];
                let load = motion.world;
                let pivot = load.child(transfer_pivot(kind), Quat::NONE).at;
                if let Some(prev) = last {
                    let step: Vec3 = pivot - prev;
                    assert!(step.y <= 0.000001 && -step.z >= -0.000001, "{} {tick} {step:?}", spec.id);
                    peak[0] = peak[0].max(pivot.y - height);
                    peak[1] = peak[1].max(-step.z / dt);
                    peak[2] = peak[2].max(forward - pivot.z);
                    let lower = motion.lowering.unwrap();
                    if motion.progress * lower.seconds <= lower.plant {
                        for i in [4, 25] {
                            if i == 4 && !two_hands(kind) {
                                continue;
                            }
                            let wrist = at + on_arm(&scene, i, rig.rest[i]);
                            peak[3] = peak[3].max(
                                wrist.distance(load.child(motion.grasp.anchor(kind, i == 4), Quat::NONE).at),
                            );
                        }
                    } else {
                        if planted {
                            assert!(step.length() < 0.000001);
                        }
                        planted = true;
                    }
                    if motion.progress == 1. {
                        break;
                    }
                } else {
                    height = pivot.y;
                    forward = pivot.z;
                }
                last = Some(pivot);
            }
            assert!(planted);
            assert!(peak[1] < 1.5 && peak[2] < 0.7 && peak[3] < 0.00001, "{} {peak:?}", spec.id);
            assert_eq!(gear.transfers[&entity].progress, 1.);
            println!("drop {} heavy={} rise/speed/travel/gap {peak:.6?}", spec.id, is_heavy_item(kind));
        }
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
