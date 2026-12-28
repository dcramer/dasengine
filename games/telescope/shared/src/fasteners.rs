//! Individual fastener and knob physics, smooth threading kinematics, and precision 3D
//! raycast targeting for Car-Mechanic-Simulator-style telescope assembly and tuning.
//!
//! Pure deterministic Rust built on `das_entity` and `das_math` (zero `HashMap`, zero platform
//! transcendentals, zero threads or clocks). Tracks 14 distinct physical fasteners:
//! - 4 under-flange EQ pier bolts (`PierBoltFL`, `PierBoltFR`, `PierBoltRL`, `PierBoltRR`)
//! - 2 Vixen dovetail saddle clamp knobs (`SaddleFront`, `SaddleRear`)
//! - 2 quarter-turn EQ axis clutch levers (`ClutchRa`, `ClutchDec`)
//! - 1 counterweight shaft lock knob (`CwLock`)
//! - 2 eyepiece focuser thumbscrews (`DobFocuserLock`, `LarkFocuserLock`)
//! - 3 Alt-Az head fasteners (`AltAzPierBolt`, `AltAzTensionKnob`, `AltAzSaddleKnob`)

use das_entity::{World, component};
use das_math::{Quat, Vec3};
use std::f32::consts::{FRAC_PI_2, PI};

/// Total number of tracked physical fasteners across the telescope rigs.
pub const FASTENER_COUNT: usize = 14;

/// Sentinel value for `RigFasteners::active_id` when no fastener is actively turning.
pub const NO_ACTIVE_FASTENER: u8 = 255;

/// Default target bitmask: counterweight lock knob and both focuser thumbscrews start tightened.
pub const DEFAULT_TARGET_MASK: u32 = (1 << 8) | (1 << 9) | (1 << 10);

/// Full threading duration for a 720° screw turn, in seconds.
pub const SCREW_TURN_DURATION_S: f32 = 0.58;
/// Full 90° throw duration for an EQ axis clutch lever, in seconds.
pub const LEVER_TURN_DURATION_S: f32 = 0.24;

/// Axial backing-out travel distances in metres when fully loosened (`progress = 0.0`).
pub const PIER_BOLT_TRAVEL_M: f32 = 0.010;
pub const KNOB_TRAVEL_M: f32 = 0.007;
pub const FOCUSER_SCREW_TRAVEL_M: f32 = 0.005;
pub const LEVER_TRAVEL_M: f32 = 0.0;

/// Angular rotation over a full `0.0 -> 1.0` stroke, in radians.
pub const SCREW_TURN_RAD: f32 = 4.0 * PI;
pub const LEVER_TURN_RAD: f32 = FRAC_PI_2;

/// Progress threshold at or above which a fastener is considered seated/locked.
pub const TIGHT_THRESHOLD: f32 = 0.95;
/// Progress threshold strictly below which a clamp/lock knob is loose enough to slide or remove a part.
pub const LOOSE_THRESHOLD: f32 = 0.5;
/// Threshold used by `begin_tighten` to treat a fastener as already fully seated.
pub const ALREADY_TIGHT_EPS: f32 = 0.999;
/// Threshold used by `begin_loosen` to treat a fastener as already fully backed out.
pub const ALREADY_LOOSE_EPS: f32 = 0.001;

/// Axial offset from `head_at` to the live knurled knob center for ray-sphere picking, in metres.
pub const KNOB_HEAD_OFFSET_M: f32 = 0.010;
/// Ray-sphere targeting radius for pier bolts, saddle knobs, counterweight lock, and clutch levers.
pub const KNOB_PICK_RADIUS_M: f32 = 0.036;
/// Ray-sphere targeting radius for smaller eyepiece focuser thumbscrews.
pub const FOCUSER_PICK_RADIUS_M: f32 = 0.026;
/// Default maximum 3D targeting reach for individual fasteners, in metres.
pub const FASTENER_REACH_M: f32 = 1.65;

/// Part kind constants matching `items.rs` for [`RigFasteners::reset_for_part_mounted`].
pub const PART_EQ_HEAD: u32 = 8;
pub const PART_CW5: u32 = 9;
pub const PART_LARKSPUR_80: u32 = 10;
pub const PART_BURROW_127: u32 = 15;
pub const PART_MERIDIAN_8: u32 = 16;
pub const PART_ALTAZ_HEAD: u32 = 17;
pub const PART_CW5_2: u32 = 24;
pub const PART_CW25: u32 = 25;
pub const PART_CW15: u32 = 26;
pub const PART_HARMONIC_HEAD: u32 = 27;

/// Quarter-turn progress crossings that emit a rhythmic ratchet/thread tick sound.
const TICK_MARKS: [f32; 3] = [0.25, 0.50, 0.75];

/// Identifies one of the 14 distinct physical bolts, clamp knobs, clutch levers, or thumbscrews.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum FastenerId {
    PierBoltFL = 0,
    PierBoltFR = 1,
    PierBoltRL = 2,
    PierBoltRR = 3,
    SaddleFront = 4,
    SaddleRear = 5,
    ClutchRa = 6,
    ClutchDec = 7,
    CwLock = 8,
    DobFocuserLock = 9,
    LarkFocuserLock = 10,
    AltAzPierBolt = 11,
    AltAzTensionKnob = 12,
    AltAzSaddleKnob = 13,
}

impl FastenerId {
    /// All 14 fasteners in canonical discriminant order (`0..=13`).
    pub const ALL: [Self; FASTENER_COUNT] = [
        Self::PierBoltFL,
        Self::PierBoltFR,
        Self::PierBoltRL,
        Self::PierBoltRR,
        Self::SaddleFront,
        Self::SaddleRear,
        Self::ClutchRa,
        Self::ClutchDec,
        Self::CwLock,
        Self::DobFocuserLock,
        Self::LarkFocuserLock,
        Self::AltAzPierBolt,
        Self::AltAzTensionKnob,
        Self::AltAzSaddleKnob,
    ];

    /// The 4 under-flange equatorial mount pier bolts.
    pub const PIER_BOLTS: [Self; 4] =
        [Self::PierBoltFL, Self::PierBoltFR, Self::PierBoltRL, Self::PierBoltRR];

    /// The 2 Vixen dovetail saddle clamp knobs.
    pub const SADDLE_KNOBS: [Self; 2] = [Self::SaddleFront, Self::SaddleRear];

    /// The 2 quarter-turn equatorial axis clutch levers.
    pub const CLUTCHES: [Self; 2] = [Self::ClutchRa, Self::ClutchDec];

    /// The 3 tactile fasteners on the Alt-Az tripod head & pitching Vixen saddle.
    pub const ALTAZ_FASTENERS: [Self; 3] =
        [Self::AltAzPierBolt, Self::AltAzTensionKnob, Self::AltAzSaddleKnob];

    /// Converts a raw `u8` discriminant (`0..=13`) into a [`FastenerId`].
    pub const fn from_u8(raw: u8) -> Option<Self> {
        match raw {
            0 => Some(Self::PierBoltFL),
            1 => Some(Self::PierBoltFR),
            2 => Some(Self::PierBoltRL),
            3 => Some(Self::PierBoltRR),
            4 => Some(Self::SaddleFront),
            5 => Some(Self::SaddleRear),
            6 => Some(Self::ClutchRa),
            7 => Some(Self::ClutchDec),
            8 => Some(Self::CwLock),
            9 => Some(Self::DobFocuserLock),
            10 => Some(Self::LarkFocuserLock),
            11 => Some(Self::AltAzPierBolt),
            12 => Some(Self::AltAzTensionKnob),
            13 => Some(Self::AltAzSaddleKnob),
            _ => None,
        }
    }

    /// Returns the numeric discriminant (`0..=13`).
    pub const fn as_u8(self) -> u8 {
        self as u8
    }

    /// Single-bit mask `(1 << self.as_u8())` inside `RigFasteners::target_mask`.
    pub const fn bit(self) -> u32 {
        1u32 << (self as u8)
    }

    /// Human-readable prompt label for this individual fastener.
    pub const fn label(self) -> &'static str {
        match self {
            Self::PierBoltFL => "Front-left EQ pier bolt",
            Self::PierBoltFR => "Front-right EQ pier bolt",
            Self::PierBoltRL => "Rear-left EQ pier bolt",
            Self::PierBoltRR => "Rear-right EQ pier bolt",
            Self::SaddleFront => "Front Vixen saddle knob",
            Self::SaddleRear => "Rear Vixen saddle knob",
            Self::ClutchRa => "RA axis clutch lever",
            Self::ClutchDec => "DEC axis clutch lever",
            Self::CwLock => "Counterweight lock knob",
            Self::DobFocuserLock => "Dobsonian eyepiece thumbscrew",
            Self::LarkFocuserLock => "Larkspur eyepiece thumbscrew",
            Self::AltAzPierBolt => "Alt-Az tripod pier bolt",
            Self::AltAzTensionKnob => "Alt-Az altitude clutch lever",
            Self::AltAzSaddleKnob => "Alt-Az Vixen saddle clamp knob",
        }
    }

    /// True for quarter-turn cam/wing clutch levers (`ClutchRa`, `ClutchDec`, `AltAzTensionKnob`).
    pub const fn is_lever(self) -> bool {
        matches!(self, Self::ClutchRa | Self::ClutchDec | Self::AltAzTensionKnob)
    }

    /// True for the 4 equatorial mount pier bolts (`PierBoltFL..=PierBoltRR`).
    pub const fn is_pier_bolt(self) -> bool {
        matches!(self, Self::PierBoltFL | Self::PierBoltFR | Self::PierBoltRL | Self::PierBoltRR)
    }

    /// True for the 3 Alt-Az head fasteners (`AltAzPierBolt`, `AltAzTensionKnob`, `AltAzSaddleKnob`).
    pub const fn is_altaz_fastener(self) -> bool {
        matches!(self, Self::AltAzPierBolt | Self::AltAzTensionKnob | Self::AltAzSaddleKnob)
    }

    /// True for the 2 Vixen dovetail saddle clamp knobs.
    pub const fn is_saddle_knob(self) -> bool {
        matches!(self, Self::SaddleFront | Self::SaddleRear)
    }

    /// True for the 2 eyepiece focuser thumbscrews.
    pub const fn is_focuser_screw(self) -> bool {
        matches!(self, Self::DobFocuserLock | Self::LarkFocuserLock)
    }

    /// Linear axial travel in metres between fully seated (`1.0`) and fully backed out (`0.0`).
    pub const fn travel_m(self) -> f32 {
        match self {
            Self::PierBoltFL
            | Self::PierBoltFR
            | Self::PierBoltRL
            | Self::PierBoltRR
            | Self::AltAzPierBolt => PIER_BOLT_TRAVEL_M,
            Self::SaddleFront | Self::SaddleRear | Self::CwLock | Self::AltAzSaddleKnob => KNOB_TRAVEL_M,
            Self::DobFocuserLock | Self::LarkFocuserLock => FOCUSER_SCREW_TRAVEL_M,
            Self::ClutchRa | Self::ClutchDec | Self::AltAzTensionKnob => LEVER_TRAVEL_M,
        }
    }

    /// Total angular rotation in radians over a full `0.0 -> 1.0` stroke (`720°` for screws, `90°` for levers).
    pub const fn turn_radians(self) -> f32 {
        if self.is_lever() { LEVER_TURN_RAD } else { SCREW_TURN_RAD }
    }

    /// Full-stroke duration in seconds (`0.58 s` for threaded screws, `0.24 s` for clutch levers).
    pub const fn turn_duration_s(self) -> f32 {
        if self.is_lever() { LEVER_TURN_DURATION_S } else { SCREW_TURN_DURATION_S }
    }

    /// Ray-sphere targeting radius in metres centered at `head_at + axis * KNOB_HEAD_OFFSET_M`.
    pub const fn pick_radius_m(self) -> f32 {
        if self.is_focuser_screw() { FOCUSER_PICK_RADIUS_M } else { KNOB_PICK_RADIUS_M }
    }
}

component! {
    /// Replicated individual fastener state across the telescope rigs.
    ///
    /// Each named `f32` field stores normalized progress (`0.0` = backed out / unlocked,
    /// `1.0` = fully seated / locked). Named fields are used instead of `[f32; 11]` because
    /// `das_entity::component!` exposes each field individually via `FieldKind`.
    pub struct RigFasteners: nearby {
        pier_0: f32 = 0.0,
        pier_1: f32 = 0.0,
        pier_2: f32 = 0.0,
        pier_3: f32 = 0.0,
        saddle_0: f32 = 0.0,
        saddle_1: f32 = 0.0,
        clutch_ra: f32 = 0.0,
        clutch_dec: f32 = 0.0,
        cw_lock: f32 = 1.0,
        dob_focuser: f32 = 1.0,
        lark_focuser: f32 = 1.0,
        altaz_pier: f32 = 0.0,
        altaz_tension: f32 = 0.0,
        altaz_saddle: f32 = 0.0,
        /// Target state (`bit i = 1` drives toward `1.0` tight, `0` drives toward `0.0` loose).
        /// Supports both tap-to-turn smooth auto-animation and hold-to-turn tactile feel.
        target_mask: u32 = DEFAULT_TARGET_MASK,
        /// Active fastener currently turning (`255` = none), for rhythmic ratchet/thread audio ticks.
        active_id: u8 = NO_ACTIVE_FASTENER,
        /// Spare padding byte for zero-gap `repr(C)` layout.
        spare0: u8 = 0,
        /// Spare padding halfword for zero-gap `repr(C)` layout.
        spare1: u16 = 0,
    }
}

/// Register the [`RigFasteners`] component with a [`World`].
pub fn register(world: &mut World) {
    world.register::<RigFasteners>();
}

/// Tactile audio and completion event emitted by [`RigFasteners::step`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TurnFeedback {
    pub id: FastenerId,
    pub tick_sound: bool,
    pub seated: bool,
    pub loosened: bool,
    pub is_lever: bool,
}

/// Returns true when moving from `prev` to `next` crossed one of the quarter-turn tick marks (`0.25, 0.50, 0.75`).
fn crossed_tick_mark(prev: f32, next: f32) -> bool {
    if next > prev {
        TICK_MARKS.iter().any(|&mark| prev < mark && next >= mark)
    } else if next < prev {
        TICK_MARKS.iter().any(|&mark| prev > mark && next <= mark)
    } else {
        false
    }
}

impl RigFasteners {
    /// Reads the current normalized progress (`0.0..=1.0`) for `id`.
    pub const fn get(&self, id: FastenerId) -> f32 {
        match id {
            FastenerId::PierBoltFL => self.pier_0,
            FastenerId::PierBoltFR => self.pier_1,
            FastenerId::PierBoltRL => self.pier_2,
            FastenerId::PierBoltRR => self.pier_3,
            FastenerId::SaddleFront => self.saddle_0,
            FastenerId::SaddleRear => self.saddle_1,
            FastenerId::ClutchRa => self.clutch_ra,
            FastenerId::ClutchDec => self.clutch_dec,
            FastenerId::CwLock => self.cw_lock,
            FastenerId::DobFocuserLock => self.dob_focuser,
            FastenerId::LarkFocuserLock => self.lark_focuser,
            FastenerId::AltAzPierBolt => self.altaz_pier,
            FastenerId::AltAzTensionKnob => self.altaz_tension,
            FastenerId::AltAzSaddleKnob => self.altaz_saddle,
        }
    }

    /// Writes the normalized progress for `id`, clamped into `0.0..=1.0` (non-finite values become `0.0`).
    pub fn set(&mut self, id: FastenerId, value: f32) {
        let clamped = if value.is_finite() { value.clamp(0.0, 1.0) } else { 0.0 };
        *self.field_mut(id) = clamped;
    }

    fn field_mut(&mut self, id: FastenerId) -> &mut f32 {
        match id {
            FastenerId::PierBoltFL => &mut self.pier_0,
            FastenerId::PierBoltFR => &mut self.pier_1,
            FastenerId::PierBoltRL => &mut self.pier_2,
            FastenerId::PierBoltRR => &mut self.pier_3,
            FastenerId::SaddleFront => &mut self.saddle_0,
            FastenerId::SaddleRear => &mut self.saddle_1,
            FastenerId::ClutchRa => &mut self.clutch_ra,
            FastenerId::ClutchDec => &mut self.clutch_dec,
            FastenerId::CwLock => &mut self.cw_lock,
            FastenerId::DobFocuserLock => &mut self.dob_focuser,
            FastenerId::LarkFocuserLock => &mut self.lark_focuser,
            FastenerId::AltAzPierBolt => &mut self.altaz_pier,
            FastenerId::AltAzTensionKnob => &mut self.altaz_tension,
            FastenerId::AltAzSaddleKnob => &mut self.altaz_saddle,
        }
    }

    /// Returns all 14 fastener progress values in [`FastenerId::ALL`] order.
    pub const fn progress_array(&self) -> [f32; FASTENER_COUNT] {
        [
            self.pier_0,
            self.pier_1,
            self.pier_2,
            self.pier_3,
            self.saddle_0,
            self.saddle_1,
            self.clutch_ra,
            self.clutch_dec,
            self.cw_lock,
            self.dob_focuser,
            self.lark_focuser,
            self.altaz_pier,
            self.altaz_tension,
            self.altaz_saddle,
        ]
    }

    /// True when `id`'s target bit in `target_mask` is set to tighten/lock (`1`).
    pub const fn is_target_tight(&self, id: FastenerId) -> bool {
        (self.target_mask & id.bit()) != 0
    }

    /// Currently active turning fastener, if any.
    pub const fn active(&self) -> Option<FastenerId> {
        FastenerId::from_u8(self.active_id)
    }

    /// Immediately snaps `id` to `1.0` (`tight = true`) or `0.0` (`tight = false`) along with its target bit.
    pub fn set_immediate(&mut self, id: FastenerId, tight: bool) {
        self.set(id, if tight { 1.0 } else { 0.0 });
        if tight {
            self.target_mask |= id.bit();
        } else {
            self.target_mask &= !id.bit();
        }
        if self.active_id == id.as_u8() {
            self.active_id = NO_ACTIVE_FASTENER;
        }
    }

    /// Starts tightening `id` toward `1.0` and sets `active_id`.
    /// Returns `false` if `id` is already seated (`>= 0.999`).
    pub fn begin_tighten(&mut self, id: FastenerId) -> bool {
        self.target_mask |= id.bit();
        if self.get(id) >= ALREADY_TIGHT_EPS {
            return false;
        }
        self.active_id = id.as_u8();
        true
    }

    /// Starts loosening `id` toward `0.0` and sets `active_id`.
    /// Returns `false` if `id` is already backed out (`<= 0.001`).
    pub fn begin_loosen(&mut self, id: FastenerId) -> bool {
        self.target_mask &= !id.bit();
        if self.get(id) <= ALREADY_LOOSE_EPS {
            return false;
        }
        self.active_id = id.as_u8();
        true
    }

    /// Toggles `id`'s target bit (works for clutch levers `ClutchRa`/`ClutchDec` and any threaded screw).
    /// Returns the new target state (`true` = driving tight/locked, `false` = driving loose/unlocked).
    pub fn toggle(&mut self, id: FastenerId) -> bool {
        let want_tight = !self.is_target_tight(id);
        if want_tight {
            self.target_mask |= id.bit();
            if self.get(id) < ALREADY_TIGHT_EPS {
                self.active_id = id.as_u8();
            }
        } else {
            self.target_mask &= !id.bit();
            if self.get(id) > ALREADY_LOOSE_EPS {
                self.active_id = id.as_u8();
            }
        }
        want_tight
    }

    /// Advances all fasteners smoothly toward their `target_mask` goals by `dt` seconds.
    ///
    /// Threaded screws turn at `1.0 / 0.58 s` (720° spin + axial travel) and emit rhythmic
    /// `tick_sound = true` feedback at each quarter-turn progress crossing (`0.25, 0.50, 0.75`).
    /// Clutch levers swing smoothly at `1.0 / 0.24 s` (90° throw). Reaching `1.0` emits
    /// `seated = true`; reaching `0.0` emits `loosened = true`.
    pub fn step(&mut self, dt: f32) -> Option<TurnFeedback> {
        if !dt.is_finite() || dt <= 0.0 {
            return None;
        }

        let preferred = self.active();
        let mut feedback: Option<TurnFeedback> = None;
        let mut first_still_moving: Option<FastenerId> = None;
        let mut preferred_still_moving = false;

        for id in FastenerId::ALL {
            let prev = self.get(id);
            let target = if self.is_target_tight(id) { 1.0 } else { 0.0 };
            if (prev - target).abs() <= 1e-6 {
                if prev != target {
                    self.set(id, target);
                }
                continue;
            }

            let step_amount = dt / id.turn_duration_s();
            let next =
                if target > prev { (prev + step_amount).min(1.0) } else { (prev - step_amount).max(0.0) };
            self.set(id, next);

            let seated = prev < 1.0 && next >= 1.0;
            let loosened = prev > 0.0 && next <= 0.0;
            let tick_sound = !id.is_lever() && crossed_tick_mark(prev, next);

            if (next - target).abs() > 1e-6 {
                if first_still_moving.is_none() {
                    first_still_moving = Some(id);
                }
                if preferred == Some(id) {
                    preferred_still_moving = true;
                }
            }

            if tick_sound || seated || loosened {
                let candidate = TurnFeedback { id, tick_sound, seated, loosened, is_lever: id.is_lever() };
                let should_take = match feedback {
                    None => true,
                    Some(current) => {
                        let cand_done = candidate.seated || candidate.loosened;
                        let cur_done = current.seated || current.loosened;
                        if cand_done != cur_done {
                            cand_done
                        } else {
                            preferred == Some(candidate.id) && preferred != Some(current.id)
                        }
                    }
                };
                if should_take {
                    feedback = Some(candidate);
                }
            }
        }

        if !preferred_still_moving {
            self.active_id = first_still_moving.map_or(NO_ACTIVE_FASTENER, FastenerId::as_u8);
        }

        feedback
    }

    // ---- Physical safety & realism queries -----------------------------------------------------

    /// Number of equatorial pier bolts currently seated (`progress >= 0.95`), in `0..=4`.
    pub fn pier_bolts_tight(&self) -> u8 {
        let mut count = 0u8;
        for id in FastenerId::PIER_BOLTS {
            if self.get(id) >= TIGHT_THRESHOLD {
                count += 1;
            }
        }
        count
    }

    /// True when all 4 equatorial pier bolts are fully seated (`>= 0.95`).
    pub fn all_pier_bolts_tight(&self) -> bool {
        self.pier_bolts_tight() == 4
    }

    /// True when no pier bolts are tightened (`pier_bolts_tight() == 0`), allowing the player
    /// to lift the EQ mount head cleanly off the steel tripod.
    pub fn can_remove_eq_head(&self) -> bool {
        self.pier_bolts_tight() == 0
    }

    /// True when both Vixen dovetail saddle clamp knobs are fully seated (`>= 0.95`).
    pub fn saddle_clamped(&self) -> bool {
        self.saddle_0 >= TIGHT_THRESHOLD && self.saddle_1 >= TIGHT_THRESHOLD
    }

    /// True when both Vixen dovetail saddle clamp knobs have been loosened (`< 0.5`),
    /// allowing the Larkspur 80 refractor to slide along the saddle or be lifted off.
    pub fn can_slide_or_remove_larkspur(&self) -> bool {
        self.saddle_0 < LOOSE_THRESHOLD && self.saddle_1 < LOOSE_THRESHOLD
    }

    /// True when the counterweight shaft lock knob is loosened (`< 0.5`), allowing the 5 kg
    /// counterweight to slide along the shaft for RA torque balancing.
    pub fn can_slide_cw(&self) -> bool {
        self.cw_lock < LOOSE_THRESHOLD
    }

    /// True when the counterweight shaft lock knob is fully tightened (`>= 0.95`).
    pub fn cw_locked(&self) -> bool {
        self.cw_lock >= TIGHT_THRESHOLD
    }

    /// True when the RA axis clutch lever is locked (`>= 0.95`).
    pub fn ra_locked(&self) -> bool {
        self.clutch_ra >= TIGHT_THRESHOLD
    }

    /// True when the DEC axis clutch lever is locked (`>= 0.95`).
    pub fn dec_locked(&self) -> bool {
        self.clutch_dec >= TIGHT_THRESHOLD
    }

    /// True when the Dobsonian eyepiece focuser thumbscrew is tightened (`>= 0.95`).
    pub fn dob_focuser_locked(&self) -> bool {
        self.dob_focuser >= TIGHT_THRESHOLD
    }

    /// True when the Larkspur 80 eyepiece focuser thumbscrew is tightened (`>= 0.95`).
    pub fn lark_focuser_locked(&self) -> bool {
        self.lark_focuser >= TIGHT_THRESHOLD
    }

    /// True when the relevant tube's eyepiece thumbscrew is loosened (`< 0.5`).
    pub fn can_remove_eyepiece(&self, is_larkspur: bool) -> bool {
        let progress = if is_larkspur { self.lark_focuser } else { self.dob_focuser };
        progress < LOOSE_THRESHOLD
    }

    /// True when the Alt-Az tripod pier bolt is seated (`>= 0.95`).
    pub fn altaz_pier_tight(&self) -> bool {
        self.altaz_pier >= TIGHT_THRESHOLD
    }

    /// True when the Alt-Az tripod pier bolt is unscrewed, allowing removal off the tripod.
    pub fn can_remove_altaz_head(&self) -> bool {
        !self.altaz_pier_tight()
    }

    /// True when the Alt-Az altitude clutch lever is locked (`>= 0.95`).
    pub fn altaz_tension_locked(&self) -> bool {
        self.altaz_tension >= TIGHT_THRESHOLD
    }

    /// True when the Alt-Az Vixen saddle clamp knob is seated (`>= 0.95`).
    pub fn altaz_saddle_clamped(&self) -> bool {
        self.altaz_saddle >= TIGHT_THRESHOLD
    }

    /// Resets fasteners associated with a newly mounted physical part (`items::PART_*`):
    /// - `PART_EQ_HEAD (8)`: backs all 4 pier bolts out to `0.0` ready to tighten and unlocks RA/DEC clutches.
    /// - `PART_HARMONIC_HEAD (27)`: backs all 4 pier bolts out to `0.0` ready to tighten and engages
    ///   self-locking strain-wave RA/DEC clutches (`1.0`).
    /// - `PART_CW5 / CW5_2 / CW25 / CW15`: backs `CwLock` out to `0.0` ready to slide & lock.
    /// - `PART_LARKSPUR_80 (10)` / `PART_MERIDIAN_8 (16)`: backs `SaddleFront` and `SaddleRear` out to `0.0`.
    /// - `PART_ALTAZ_HEAD (17)`: backs `AltAzPierBolt` and `AltAzTensionKnob` out to `0.0`.
    /// - `PART_BURROW_127 (15)`: backs `AltAzSaddleKnob` out to `0.0` ready to clamp.
    pub fn reset_for_part_mounted(&mut self, kind: u32) {
        match kind {
            PART_EQ_HEAD => {
                for id in FastenerId::PIER_BOLTS {
                    self.set_immediate(id, false);
                }
                for id in FastenerId::CLUTCHES {
                    self.set_immediate(id, false);
                }
            }
            PART_HARMONIC_HEAD => {
                for id in FastenerId::PIER_BOLTS {
                    self.set_immediate(id, false);
                }
                for id in FastenerId::CLUTCHES {
                    self.set_immediate(id, true);
                }
            }
            PART_CW5 | PART_CW5_2 | PART_CW25 | PART_CW15 => {
                self.set_immediate(FastenerId::CwLock, false);
            }
            PART_LARKSPUR_80 | PART_MERIDIAN_8 => {
                for id in FastenerId::SADDLE_KNOBS {
                    self.set_immediate(id, false);
                }
            }
            PART_ALTAZ_HEAD => {
                self.set_immediate(FastenerId::AltAzPierBolt, false);
                self.set_immediate(FastenerId::AltAzTensionKnob, false);
            }
            PART_BURROW_127 => {
                self.set_immediate(FastenerId::AltAzSaddleKnob, false);
            }
            _ => {}
        }
    }
}

/// Live world-space kinematic pose for one individual 3D bolt, clamp knob, clutch lever, or thumbscrew.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FastenerPose {
    pub id: FastenerId,
    pub base: Vec3,
    pub axis: Vec3,
    pub head_at: Vec3,
    pub spin_rad: f32,
    pub progress: f32,
    pub visible: bool,
}

impl FastenerPose {
    /// Returns a hidden placeholder pose for a fastener whose parent hardware is not currently mounted.
    pub const fn hidden(id: FastenerId) -> Self {
        Self {
            id,
            base: Vec3::ZERO,
            axis: Vec3::Y,
            head_at: Vec3::ZERO,
            spin_rad: 0.0,
            progress: 0.0,
            visible: false,
        }
    }

    /// Live 3D center of the knurled knob/lever head used for precision ray-sphere targeting.
    pub fn knob_center(self) -> Vec3 {
        self.head_at + self.axis * KNOB_HEAD_OFFSET_M
    }

    /// Copies this pose with an explicit visibility flag.
    pub const fn with_visible(mut self, visible: bool) -> Self {
        self.visible = visible;
        self
    }
}

/// Computes the world-space seated `base`, outward unit `axis`, backed-out `head_at`, and
/// live rotation `spin_rad` for one fastener attached to a parent rigid transform.
pub fn compute_pose(
    id: FastenerId,
    parent_at: Vec3,
    parent_turn: Quat,
    local_anchor: Vec3,
    local_axis: Vec3,
    progress: f32,
) -> FastenerPose {
    let p = if progress.is_finite() { progress.clamp(0.0, 1.0) } else { 0.0 };
    let base = parent_at + parent_turn.turn(local_anchor);
    let axis = parent_turn.turn(local_axis).direction_or(Vec3::Y);
    let head_at = base + axis * ((1.0 - p) * id.travel_m());
    let spin_rad = p * id.turn_radians();
    FastenerPose { id, base, axis, head_at, spin_rad, progress: p, visible: true }
}

/// Tests ray-sphere intersection against each visible fastener's live knurled knob center
/// (`head_at + axis * 0.010`, radius `0.036 m` for bolts/knobs/levers and `0.026 m` for focuser
/// thumbscrews) within `max_dist`, returning the closest targeted `(FastenerId, distance_m)`.
pub fn raycast_fasteners(
    origin: Vec3,
    dir: Vec3,
    max_dist: f32,
    poses: &[FastenerPose],
) -> Option<(FastenerId, f32)> {
    if !origin.is_finite() || !max_dist.is_finite() || max_dist <= 0.0 {
        return None;
    }
    let ray = dir.direction()?;
    let mut best: Option<(FastenerId, f32)> = None;

    for &pose in poses {
        if !pose.visible {
            continue;
        }
        let center = pose.knob_center();
        let radius = pose.id.pick_radius_m();
        let oc = center - origin;
        let proj = oc.dot(ray);
        let dist_sq = oc.length_squared();
        let r_sq = radius * radius;
        if proj < 0.0 && dist_sq > r_sq {
            continue;
        }
        let perp_sq = dist_sq - proj * proj;
        if perp_sq > r_sq {
            continue;
        }
        let half_chord = (r_sq - perp_sq).max(0.0).sqrt();
        let t_far = proj + half_chord;
        if t_far < 0.0 {
            continue;
        }
        let t = (proj - half_chord).max(0.0);
        if t > max_dist {
            continue;
        }
        let is_better = match best {
            None => true,
            Some((best_id, best_t)) => t < best_t || (t == best_t && pose.id.as_u8() < best_id.as_u8()),
        };
        if is_better {
            best = Some((pose.id, t));
        }
    }

    best
}

#[cfg(test)]
mod tests {
    use super::*;
    use das_entity::{Audience, Component, read_component, write_component};

    fn assert_close(a: f32, b: f32, eps: f32) {
        assert!((a - b).abs() <= eps, "expected {a} to be within {eps} of {b}");
    }

    #[test]
    fn component_layout_is_zero_padded_nearby_and_roundtrips() {
        assert_eq!(size_of::<RigFasteners>(), 64);
        assert_eq!(align_of::<RigFasteners>(), 4);
        assert_eq!(RigFasteners::INFO.size, 64);
        assert_eq!(RigFasteners::INFO.audience, Audience::Nearby);
        assert!(!RigFasteners::INFO.predicted);
        assert_eq!(RigFasteners::INFO.fields.len(), 18);

        let mut world = World::new();
        register(&mut world);
        let mut f = RigFasteners::default();
        assert_eq!(f.active_id, NO_ACTIVE_FASTENER);
        assert_eq!(f.target_mask, DEFAULT_TARGET_MASK);
        assert_eq!(f.pier_bolts_tight(), 0);
        assert!(f.can_remove_eq_head());
        assert!(!f.saddle_clamped());
        assert!(f.can_slide_or_remove_larkspur());
        assert!(!f.can_slide_cw());
        assert!(f.cw_locked());
        assert!(!f.ra_locked());
        assert!(!f.dec_locked());
        assert!(f.dob_focuser_locked());
        assert!(f.lark_focuser_locked());
        assert!(!f.altaz_pier_tight());
        assert!(f.can_remove_altaz_head());
        assert!(!f.altaz_tension_locked());
        assert!(!f.altaz_saddle_clamped());

        f.set(FastenerId::PierBoltFL, 0.75);
        f.set(FastenerId::ClutchRa, 1.0);
        f.set(FastenerId::AltAzPierBolt, 0.5);
        f.set(FastenerId::AltAzTensionKnob, 1.0);
        f.set(FastenerId::AltAzSaddleKnob, 0.25);
        f.active_id = FastenerId::PierBoltFL.as_u8();

        let mut buf = [0u8; 64];
        write_component(&mut buf, f);
        let decoded: RigFasteners = read_component(&buf).expect("valid RigFasteners bytes");
        assert_eq!(decoded, f);

        let e = world.spawn((f,));
        assert_eq!(world.get::<RigFasteners>(e).copied(), Some(f));
    }

    #[test]
    fn fastener_id_metadata_and_roundtrip() {
        for (i, &id) in FastenerId::ALL.iter().enumerate() {
            assert_eq!(id.as_u8(), i as u8);
            assert_eq!(FastenerId::from_u8(i as u8), Some(id));
            assert!(!id.label().is_empty());
        }
        assert_eq!(FastenerId::from_u8(14), None);
        assert_eq!(FastenerId::from_u8(NO_ACTIVE_FASTENER), None);

        for id in FastenerId::PIER_BOLTS {
            assert!(id.is_pier_bolt());
            assert!(!id.is_lever());
            assert_close(id.travel_m(), 0.010, 1e-6);
            assert_close(id.turn_radians(), 4.0 * PI, 1e-5);
            assert_close(id.pick_radius_m(), 0.036, 1e-6);
        }
        assert!(!FastenerId::AltAzPierBolt.is_pier_bolt());
        assert!(FastenerId::AltAzPierBolt.is_altaz_fastener());
        assert!(!FastenerId::AltAzPierBolt.is_lever());
        assert_close(FastenerId::AltAzPierBolt.travel_m(), 0.010, 1e-6);
        assert!(FastenerId::AltAzTensionKnob.is_altaz_fastener());
        assert!(FastenerId::AltAzTensionKnob.is_lever());
        assert_close(FastenerId::AltAzTensionKnob.travel_m(), 0.0, 1e-6);
        assert_close(FastenerId::AltAzTensionKnob.turn_radians(), FRAC_PI_2, 1e-6);
        assert!(FastenerId::AltAzSaddleKnob.is_altaz_fastener());
        assert!(!FastenerId::AltAzSaddleKnob.is_lever());
        assert_close(FastenerId::AltAzSaddleKnob.travel_m(), 0.007, 1e-6);
        for id in [FastenerId::SaddleFront, FastenerId::SaddleRear, FastenerId::CwLock] {
            assert!(!id.is_pier_bolt());
            assert!(!id.is_lever());
            assert_close(id.travel_m(), 0.007, 1e-6);
            assert_close(id.turn_radians(), 4.0 * PI, 1e-5);
            assert_close(id.pick_radius_m(), 0.036, 1e-6);
        }
        for id in [FastenerId::DobFocuserLock, FastenerId::LarkFocuserLock] {
            assert!(id.is_focuser_screw());
            assert!(!id.is_lever());
            assert_close(id.travel_m(), 0.005, 1e-6);
            assert_close(id.turn_radians(), 4.0 * PI, 1e-5);
            assert_close(id.pick_radius_m(), 0.026, 1e-6);
        }
        for id in FastenerId::CLUTCHES {
            assert!(id.is_lever());
            assert!(!id.is_pier_bolt());
            assert_close(id.travel_m(), 0.0, 1e-6);
            assert_close(id.turn_radians(), FRAC_PI_2, 1e-6);
            assert_close(id.pick_radius_m(), 0.036, 1e-6);
        }
    }

    #[test]
    fn smooth_screw_threading_emits_rhythmic_quarter_turn_ticks_and_seat_loosen_events() {
        let mut f = RigFasteners::default();
        let id = FastenerId::PierBoltFL;

        assert!(!f.begin_loosen(id), "already loose at 0.0");
        assert!(f.begin_tighten(id));
        assert_eq!(f.active(), Some(id));

        let dt = 1.0 / 60.0;
        let mut tick_progresses = Vec::new();
        let mut seated_count = 0;
        let mut elapsed = 0.0;
        for _ in 0..60 {
            elapsed += dt;
            if let Some(fb) = f.step(dt) {
                assert_eq!(fb.id, id);
                assert!(!fb.is_lever);
                assert!(!fb.loosened);
                if fb.tick_sound {
                    tick_progresses.push(f.get(id));
                }
                if fb.seated {
                    seated_count += 1;
                    assert_close(elapsed, SCREW_TURN_DURATION_S, dt * 1.5);
                }
            }
        }

        // 3 rhythmic quarter-turn thread ticks (0.25, 0.50, 0.75) + 1 seated clunk (1.00) = 4 audio cues.
        assert_eq!(tick_progresses.len(), 3, "expected 3 thread ticks at 0.25/0.50/0.75");
        assert_close(tick_progresses[0], 0.25, 0.03);
        assert_close(tick_progresses[1], 0.50, 0.03);
        assert_close(tick_progresses[2], 0.75, 0.03);
        assert_eq!(seated_count, 1);
        assert_close(f.get(id), 1.0, 1e-6);
        assert_eq!(f.active(), None);
        assert!(!f.begin_tighten(id), "already seated at 1.0");
        assert_eq!(f.step(dt), None, "idle fasteners emit no feedback");

        // Now loosen smoothly back to 0.0 and verify reverse ticks + loosened event.
        assert!(f.begin_loosen(id));
        let mut loose_ticks = 0;
        let mut loosened_count = 0;
        for _ in 0..60 {
            if let Some(fb) = f.step(dt) {
                assert_eq!(fb.id, id);
                assert!(!fb.seated);
                if fb.tick_sound {
                    loose_ticks += 1;
                }
                if fb.loosened {
                    loosened_count += 1;
                }
            }
        }
        assert_eq!(loose_ticks, 3);
        assert_eq!(loosened_count, 1);
        assert_close(f.get(id), 0.0, 1e-6);
        assert_eq!(f.active(), None);
    }

    #[test]
    fn exact_quarter_step_does_not_double_fire_ticks() {
        let mut f = RigFasteners::default();
        assert!(f.begin_tighten(FastenerId::SaddleFront));
        let quarter_dt = SCREW_TURN_DURATION_S * 0.25;

        let fb1 = f.step(quarter_dt).expect("0.25 tick");
        assert!(fb1.tick_sound && !fb1.seated);
        let fb2 = f.step(quarter_dt).expect("0.50 tick");
        assert!(fb2.tick_sound && !fb2.seated);
        let fb3 = f.step(quarter_dt).expect("0.75 tick");
        assert!(fb3.tick_sound && !fb3.seated);
        let fb4 = f.step(quarter_dt).expect("1.00 seated");
        assert!(!fb4.tick_sound && fb4.seated);
        assert_eq!(f.step(quarter_dt), None);
    }

    #[test]
    fn clutch_lever_toggle_swings_in_240ms_without_thread_ticks() {
        let mut f = RigFasteners::default();
        assert!(f.toggle(FastenerId::ClutchRa));
        assert!(!f.ra_locked());

        let dt = 1.0 / 60.0;
        let mut ticks = 0;
        let mut seated_at = None;
        for step_idx in 1..=30 {
            if let Some(fb) = f.step(dt) {
                assert_eq!(fb.id, FastenerId::ClutchRa);
                assert!(fb.is_lever);
                if fb.tick_sound {
                    ticks += 1;
                }
                if fb.seated {
                    seated_at = Some(step_idx as f32 * dt);
                }
            }
        }
        assert_eq!(ticks, 0, "clutch levers have no threads");
        let t_lock = seated_at.expect("lever must emit seated when locked");
        assert_close(t_lock, LEVER_TURN_DURATION_S, dt * 1.5);
        assert!(f.ra_locked());

        // Toggle back open.
        assert!(!f.toggle(FastenerId::ClutchRa));
        let mut loosened = false;
        for _ in 0..30 {
            if let Some(fb) = f.step(dt) {
                assert!(fb.is_lever);
                assert!(!fb.tick_sound);
                if fb.loosened {
                    loosened = true;
                }
            }
        }
        assert!(loosened);
        assert!(!f.ra_locked());
    }

    #[test]
    fn kinematics_produce_exact_720deg_spin_and_10mm_travel_and_90deg_lever() {
        let parent_at = Vec3::new(1.0, 0.92, -0.5);
        let parent_turn = Quat::around(Vec3::Y, FRAC_PI_2);
        let local_anchor = Vec3::new(0.05, 0.0, 0.0);
        let local_axis = Vec3::new(0.0, -2.0, 0.0); // non-unit on purpose to verify normalization

        let loose =
            compute_pose(FastenerId::PierBoltFL, parent_at, parent_turn, local_anchor, local_axis, 0.0);
        let mid = compute_pose(FastenerId::PierBoltFL, parent_at, parent_turn, local_anchor, local_axis, 0.5);
        let tight =
            compute_pose(FastenerId::PierBoltFL, parent_at, parent_turn, local_anchor, local_axis, 1.0);

        assert_close(loose.axis.length(), 1.0, 1e-6);
        assert_close(loose.axis.y, -1.0, 1e-6);
        assert_close(loose.head_at.distance(loose.base), 0.010, 1e-6);
        assert_close(mid.head_at.distance(mid.base), 0.005, 1e-6);
        assert_close(tight.head_at.distance(tight.base), 0.0, 1e-6);
        assert_close(loose.spin_rad, 0.0, 1e-6);
        assert_close(mid.spin_rad, 2.0 * PI, 1e-5);
        assert_close(tight.spin_rad, 4.0 * PI, 1e-5);

        // Clutch lever has zero axial travel and exact 90° throw.
        let lever_open =
            compute_pose(FastenerId::ClutchDec, parent_at, parent_turn, Vec3::ZERO, Vec3::X, 0.0);
        let lever_shut =
            compute_pose(FastenerId::ClutchDec, parent_at, parent_turn, Vec3::ZERO, Vec3::X, 1.0);
        assert_close(lever_open.head_at.distance(lever_open.base), 0.0, 1e-6);
        assert_close(lever_shut.head_at.distance(lever_shut.base), 0.0, 1e-6);
        assert_close(lever_open.spin_rad, 0.0, 1e-6);
        assert_close(lever_shut.spin_rad, FRAC_PI_2, 1e-6);
    }

    #[test]
    fn raycast_discriminates_individual_pier_bolts_saddle_knobs_and_clutches() {
        let mount_at = Vec3::new(0.0, 0.92, 0.0);
        let poses = [
            // 4 pier bolts around under-flange perimeter (9 cm spacing, 3.6 cm pick spheres).
            compute_pose(
                FastenerId::PierBoltFL,
                mount_at,
                Quat::NONE,
                Vec3::new(-0.045, 0.0, -0.045),
                -Vec3::Y,
                0.0,
            ),
            compute_pose(
                FastenerId::PierBoltFR,
                mount_at,
                Quat::NONE,
                Vec3::new(0.045, 0.0, -0.045),
                -Vec3::Y,
                0.0,
            ),
            compute_pose(
                FastenerId::PierBoltRL,
                mount_at,
                Quat::NONE,
                Vec3::new(-0.045, 0.0, 0.045),
                -Vec3::Y,
                0.0,
            ),
            compute_pose(
                FastenerId::PierBoltRR,
                mount_at,
                Quat::NONE,
                Vec3::new(0.045, 0.0, 0.045),
                -Vec3::Y,
                0.0,
            ),
            // 2 Vixen saddle knobs (12 cm spacing).
            compute_pose(
                FastenerId::SaddleFront,
                mount_at,
                Quat::NONE,
                Vec3::new(0.06, 0.34, -0.06),
                Vec3::X,
                0.0,
            ),
            compute_pose(
                FastenerId::SaddleRear,
                mount_at,
                Quat::NONE,
                Vec3::new(0.06, 0.34, 0.06),
                Vec3::X,
                0.0,
            ),
            // 2 EQ clutch levers.
            compute_pose(
                FastenerId::ClutchRa,
                mount_at,
                Quat::NONE,
                Vec3::new(-0.08, 0.22, -0.05),
                -Vec3::X,
                0.0,
            ),
            compute_pose(
                FastenerId::ClutchDec,
                mount_at,
                Quat::NONE,
                Vec3::new(-0.08, 0.28, 0.06),
                -Vec3::X,
                0.0,
            ),
            // 1 focuser screw with tighter 2.6 cm radius.
            compute_pose(
                FastenerId::LarkFocuserLock,
                mount_at,
                Quat::NONE,
                Vec3::new(0.0, 0.48, 0.32),
                Vec3::Y,
                1.0,
            ),
        ];

        // Stand on the accessible outward side of each fastener looking directly at its live knob center.
        for pose in poses {
            let knob = pose.knob_center();
            let radial = Vec3::new(knob.x - mount_at.x, 0.0, knob.z - mount_at.z).direction_or(Vec3::Z);
            let eye = knob + radial * 0.55 + pose.axis * 0.35;
            let dir = (knob - eye).direction().unwrap();
            let (hit_id, hit_dist) =
                raycast_fasteners(eye, dir, FASTENER_REACH_M, &poses).expect("direct aim must hit fastener");
            assert_eq!(hit_id, pose.id, "aiming directly at {:?} hit {:?} instead", pose.id, hit_id);
            assert!(hit_dist < (knob - eye).length(), "entry distance must be front surface of sphere");
        }

        // Closest-hit depth occlusion: looking from +Z along the left side hits PierBoltRL in front of PierBoltFL.
        let fl_knob = poses[0].knob_center();
        let occlude_eye = Vec3::new(fl_knob.x, fl_knob.y, fl_knob.z + 0.65);
        let (front_id, _) = raycast_fasteners(occlude_eye, -Vec3::Z, FASTENER_REACH_M, &poses)
            .expect("should hit nearer bolt");
        assert_eq!(front_id, FastenerId::PierBoltRL);

        // Aiming at the main casting dead-center between all 4 pier bolts selects NO bolt (selects mount).
        let center_eye = Vec3::new(0.0, 0.40, 0.0);
        let center_hit = raycast_fasteners(center_eye, Vec3::Y, FASTENER_REACH_M, &poses);
        assert_eq!(center_hit, None, "aiming at center casting between bolts must not select any bolt");

        // Aiming past max_dist (1.65 m) misses cleanly.
        let far_eye = poses[4].knob_center() + Vec3::X * 2.0;
        assert_eq!(raycast_fasteners(far_eye, -Vec3::X, FASTENER_REACH_M, &poses), None);

        // Hidden fasteners are never selectable.
        let hidden = [poses[0].with_visible(false)];
        let eye = poses[0].knob_center() + Vec3::Z * 0.5;
        assert_eq!(raycast_fasteners(eye, -Vec3::Z, FASTENER_REACH_M, &hidden), None);

        // Focuser screw respects its tighter 2.6 cm radius (3.1 cm off-axis misses focuser, hits pier bolt).
        let focuser_knob = poses[8].knob_center();
        let miss_eye = focuser_knob + Vec3::new(0.031, 0.0, 0.50);
        assert_eq!(raycast_fasteners(miss_eye, -Vec3::Z, FASTENER_REACH_M, &[poses[8]]), None);
        let hit_eye = poses[0].knob_center() + Vec3::new(0.031, 0.0, 0.50);
        assert_eq!(
            raycast_fasteners(hit_eye, -Vec3::Z, FASTENER_REACH_M, &[poses[0]]).map(|(id, _)| id),
            Some(FastenerId::PierBoltFL)
        );
    }

    #[test]
    fn physical_mount_preconditions_and_part_mounted_resets() {
        let mut f = RigFasteners::default();

        // Mount EQ head -> all 4 pier bolts backed out, removable until any bolt is tightened.
        f.set_immediate(FastenerId::PierBoltFL, true);
        f.reset_for_part_mounted(PART_EQ_HEAD);
        assert_eq!(f.pier_bolts_tight(), 0);
        assert!(!f.all_pier_bolts_tight());
        assert!(f.can_remove_eq_head());

        // Tighten bolts one by one; even 1 tightened bolt prevents lifting the EQ head off the tripod.
        for (idx, bolt) in FastenerId::PIER_BOLTS.into_iter().enumerate() {
            assert!(f.begin_tighten(bolt));
            f.step(SCREW_TURN_DURATION_S);
            assert_eq!(f.pier_bolts_tight(), (idx + 1) as u8);
            assert!(!f.can_remove_eq_head());
            assert_eq!(f.all_pier_bolts_tight(), idx == 3);
        }

        // Must unscrew ALL 4 pier bolts before EQ head can be removed.
        for (idx, bolt) in FastenerId::PIER_BOLTS.into_iter().enumerate() {
            assert!(f.begin_loosen(bolt));
            f.step(SCREW_TURN_DURATION_S);
            assert_eq!(f.can_remove_eq_head(), idx == 3);
        }

        // Mount CW5 -> lock knob resets loose so counterweight can slide along shaft.
        assert!(!f.can_slide_cw());
        f.reset_for_part_mounted(PART_CW5);
        assert!(f.can_slide_cw());
        assert!(!f.cw_locked());
        assert!(f.begin_tighten(FastenerId::CwLock));
        f.step(SCREW_TURN_DURATION_S);
        assert!(f.cw_locked());
        assert!(!f.can_slide_cw());

        // Mount Larkspur 80 -> both Vixen saddle knobs reset loose, ready to balance & clamp.
        f.set_immediate(FastenerId::SaddleFront, true);
        f.set_immediate(FastenerId::SaddleRear, true);
        assert!(f.saddle_clamped());
        assert!(!f.can_slide_or_remove_larkspur());

        f.reset_for_part_mounted(PART_LARKSPUR_80);
        assert!(!f.saddle_clamped());
        assert!(f.can_slide_or_remove_larkspur());

        // Tightening only the front knob locks out sliding/removal without counting as fully clamped.
        assert!(f.begin_tighten(FastenerId::SaddleFront));
        f.step(SCREW_TURN_DURATION_S);
        assert!(!f.saddle_clamped());
        assert!(!f.can_slide_or_remove_larkspur());

        // Tightening rear knob completes saddle clamping.
        assert!(f.begin_tighten(FastenerId::SaddleRear));
        f.step(SCREW_TURN_DURATION_S);
        assert!(f.saddle_clamped());
        assert!(!f.can_slide_or_remove_larkspur());

        // Eyepiece thumbscrew unlock helper.
        assert!(!f.can_remove_eyepiece(false));
        assert!(!f.can_remove_eyepiece(true));
        f.begin_loosen(FastenerId::DobFocuserLock);
        f.step(SCREW_TURN_DURATION_S);
        assert!(f.can_remove_eyepiece(false));
        assert!(!f.can_remove_eyepiece(true));
    }

    #[test]
    fn concurrent_fastener_turns_complete_deterministically() {
        let mut f = RigFasteners::default();
        assert!(f.begin_tighten(FastenerId::PierBoltFL));
        f.step(0.20);
        assert!(f.begin_tighten(FastenerId::PierBoltFR));
        assert_eq!(f.active(), Some(FastenerId::PierBoltFR));

        let dt = 1.0 / 60.0;
        for _ in 0..60 {
            let _ = f.step(dt);
        }
        assert_close(f.get(FastenerId::PierBoltFL), 1.0, 1e-6);
        assert_close(f.get(FastenerId::PierBoltFR), 1.0, 1e-6);
        assert_eq!(f.pier_bolts_tight(), 2);
        assert_eq!(f.active(), None);
    }
}
