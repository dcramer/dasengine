//! The backyard has one shared instrument. Only movement and a player's own pointing are predicted.

pub mod astro_cam;
#[allow(clippy::excessive_precision)]
mod epoch;
pub mod eq_sim;
pub mod fasteners;
pub mod gear;
pub mod goto_pad;
pub mod guide;
pub mod handling;
pub mod house_life;
pub mod house_state;
pub mod items;
pub mod lessons;
pub mod logbook;
pub mod optics_sim;
pub mod patio_props;
pub mod repair_sim;
pub mod seasons;
pub mod sky;
pub mod sky_events;
pub mod story;
pub use story::{Campaign, Customer, LogPage, TubeCondition};
mod timing;
pub mod tools;
pub mod yard;

use das_entity::{Entity, World, component};
use das_game::Game;
use das_math::{Quat, Vec3, cos};
use das_movement::{Legs, Walker, Wish, eyes, walk};
use das_physics::{Form, Solid, Space, What, layer};
use das_place::Spot;
use sky::{DEG, Optic, pointing};
use std::f32::consts::TAU;

pub const BEARING: Vec3 = Vec3::new(0.0, 0.740, -0.7);
/// Centre of the barrel resting on its two end rings.
pub const TUBE: Vec3 = Vec3::new(10.43, 1.098, -0.7);
pub const FINDER: Vec3 = yard::SHED_FINDER;
pub const EYEPIECE: Vec3 = yard::SHED_EYEPIECE;

component! {
    pub struct Input {
        right: f32 = 0.0,
        ahead: f32 = 0.0,
        look_left: f32 = 0.0,
        look_up: f32 = 0.0,
        buttons: u32 = 0,
        focus_delta: f32 = 0.0,
        command: u32 = 0,
    }

    /// The current observer, or the player walking with the next part.
    pub struct Rig: nearby {
        carrier: Entity = Entity::NONE,
        observer: Entity = Entity::NONE,
        fitted: u32 = 0,
        az: f32 = 213.0 * DEG,
        alt: f32 = 17.0 * DEG,
        phase: u32 = 0,
        frame: u32 = 0,
        spare: u32 = 0,
    }

    /// Replicated night clock, shed lighting state, and dark adaptation.
    pub struct SkyClock: nearby {
        elapsed: f32 = 0.0,
        shed_mode: u32 = 2,
        adapt: f32 = 0.45,
    }

    /// Tracks which player (if any) is currently observing through an assembled optical tube.
    pub struct Observing: nearby {
        player: Entity = Entity::NONE,
        tube: Entity = Entity::NONE,
    }

    /// Per-observer command feedback. Sequence allows repeated identical rejections.
    pub struct ObservationNotice: nearby {
        sequence: u8 = 0,
        reason: u8 = 0,
        interruption: u8 = 0,
    }

    pub struct Aim: nearby predicted {
        az: f32 = 0.0,
        alt: f32 = 0.0,
        view: u32 = 0,
        pressed: u32 = 0,
        held: u32 = 0,
        eyepiece: u32 = 0,
        has_finder: u32 = 0,
        focus_mm: f32 = 24.0,
        flags: u32 = 0,
    }
}

pub const AIM_BARLOW: u32 = 1;
pub const AIM_LARKSPUR: u32 = 2;
pub const AIM_CAP_ON: u32 = 4;
pub const AIM_BAHTINOV: u32 = 8;
pub const AIM_TRACKING: u32 = 16;
pub const AIM_CROUCHED: u32 = 32;
const AIM_FROM_TERMINAL: u32 = 1 << 14;
const SIGHT_ORIGIN: u32 = AIM_FROM_GRAB | AIM_FROM_TERMINAL;
pub const AIM_FROM_GRAB: u32 = 64;
pub const AIM_RED_DOT: u32 = 128;
pub const AIM_BURROW: u32 = 1 << 8;
pub const AIM_MERIDIAN: u32 = 1 << 9;
pub const AIM_DIAGONAL: u32 = 1 << 10;
pub const AIM_CMOS: u32 = 1 << 11;
/// Set whenever the observed/grabbed optical tube is mounted on an equatorial mount
/// (`PART_EQ_HEAD` or `PART_HARMONIC_HEAD`).
pub const AIM_EQ_MOUNTED: u32 = 1 << 12;
/// Set whenever the observed/grabbed equatorial-mounted tube has its RA & Dec clutches locked
/// (always set for self-locking `PART_HARMONIC_HEAD`).
pub const AIM_EQ_LOCKED: u32 = 1 << 13;

/// Default optical slew and momentary Shift override in degrees per second.
pub const EQ_MOTOR_SLEW_DEG_S: f32 = goto_pad::SlewRate::Find.deg_per_sec();
pub const EQ_MOTOR_FINE_DEG_S: f32 = 0.08;

/// `Aim::view` value when standing beside an assembled telescope and grabbing its tube to rough-aim.
pub const VIEW_GRAB: u32 = 4;
/// `Aim::view` value when leveling the steel tripod using the circular spirit bubble.
pub const VIEW_EQ_LEVEL: u32 = 5;
/// `Aim::view` value when sliding the 5 kg counterweight along the EQ shaft to balance RA torque.
pub const VIEW_EQ_BALANCE: u32 = 6;
/// `Aim::view` value when looking through the illuminated polar scope to polar-align the EQ mount.
pub const VIEW_EQ_POLAR: u32 = 7;
/// `Aim::view` value for Stage 1 Rough North alignment (standing behind EQ mount with brass compass).
pub const VIEW_EQ_AIM: u32 = 8;
/// `Aim::view` value for Stage 2 Side Latitude Dial inspection (`0°–70°` engraved scale + pitching cradle).
pub const VIEW_EQ_TILT: u32 = 9;
/// `Aim::view` value when operating the red-backlit 4×20 GoTo hand controller LCD overlay.
pub const VIEW_PAD: u32 = 10;
/// `Aim::view` value when looking through the coffee-table 10×50 Porro-prism binoculars (`6.5°` upright).
pub const VIEW_BINOS: u32 = 11;
/// `Aim::view` value when working at the shed workbench telescope repair & laser collimation cradle.
pub const VIEW_WORKBENCH: u32 = 12;
/// `Aim::view` value when operating the cooled CMOS/IR live-stacking astrophotography console.
pub const VIEW_CAMERA: u32 = 13;

pub const STAND_EYES: f32 = 1.54;
pub const CROUCH_EYES: f32 = 0.86;
pub const STAND_HEIGHT: f32 = 1.68;
pub const CROUCH_HEIGHT: f32 = 1.00;
pub const CROUCH_TRANSITION_S: f32 = 0.15;
pub const CROUCH_WALK_SPEED: f32 = 1.5;

pub const USE: u32 = 1;
pub const LEAVE: u32 = 2;
pub const WIDE: u32 = 4;
pub const FINE: u32 = 8;
pub const REMOVE: u32 = 16;
pub const HEADLAMP: u32 = 32;
pub const LASER: u32 = 64;
pub const GUIDE: u32 = 128;
pub const CROUCH: u32 = 1 << 8;
pub const CLUTCH: u32 = 1 << 9;

/// Bit flags packed into `tools::FieldTools::spare` for authoritative replicated session options.
pub const TOOLS_FLASHLIGHT: u8 = tools::TOOLS_FLASHLIGHT;
pub const TOOLS_MOONLESS: u8 = 1 << 1;
pub const TOOLS_LESSON_SHIFT: u8 = 2;
pub const TOOLS_LESSON_MASK: u8 = 0b11 << TOOLS_LESSON_SHIFT;
pub const TOOLS_FLASHLIGHT_OWNED: u8 = tools::TOOLS_FLASHLIGHT_OWNED;
pub const TOOLS_COMPASS_OWNED: u8 = tools::TOOLS_COMPASS_OWNED;
pub const TOOLS_COMPASS_HELD: u8 = tools::TOOLS_COMPASS_HELD;

pub const fn tools_flashlight(ft: &tools::FieldTools) -> bool {
    ft.flashlight_on()
}

pub fn set_tools_flashlight(ft: &mut tools::FieldTools, on: bool) {
    if on {
        ft.spare |= TOOLS_FLASHLIGHT;
    } else {
        ft.spare &= !TOOLS_FLASHLIGHT;
    }
}

pub const fn tools_flashlight_owned(ft: &tools::FieldTools) -> bool {
    ft.flashlight_owned()
}

pub fn set_tools_flashlight_owned(ft: &mut tools::FieldTools, owned: bool) {
    if owned {
        ft.take_flashlight();
    } else {
        ft.put_down_flashlight();
    }
}

pub const fn tools_compass_owned(ft: &tools::FieldTools) -> bool {
    ft.compass_owned()
}

pub fn set_tools_compass_owned(ft: &mut tools::FieldTools, owned: bool) {
    if owned {
        ft.take_compass();
    } else {
        ft.put_down_compass();
    }
}

pub const fn tools_compass_held(ft: &tools::FieldTools) -> bool {
    ft.compass_held()
}

pub fn set_tools_compass_held(ft: &mut tools::FieldTools, held: bool) {
    if held && ft.compass_owned() {
        ft.spare |= TOOLS_COMPASS_HELD;
    } else {
        ft.spare &= !TOOLS_COMPASS_HELD;
    }
}

pub const fn tools_moonless(ft: &tools::FieldTools) -> bool {
    (ft.spare & TOOLS_MOONLESS) != 0
}

pub fn set_tools_moonless(ft: &mut tools::FieldTools, moonless: bool) {
    if moonless {
        ft.spare |= TOOLS_MOONLESS;
    } else {
        ft.spare &= !TOOLS_MOONLESS;
    }
}

pub const fn tools_lesson(ft: &tools::FieldTools) -> lessons::LessonKind {
    lessons::LessonKind::from_u32(((ft.spare & TOOLS_LESSON_MASK) >> TOOLS_LESSON_SHIFT) as u32)
}

pub fn set_tools_lesson(ft: &mut tools::FieldTools, kind: lessons::LessonKind) {
    let bits = ((kind.as_u32() & 0b11) as u8) << TOOLS_LESSON_SHIFT;
    ft.spare = (ft.spare & !TOOLS_LESSON_MASK) | bits;
}

/// Base Unix timestamp (`1990-01-01 00:00:00 UTC`) used to pack `SetRealTonight` into 31 bits
/// (`1990-01-01` through `2058-01-19` with exact 1-second resolution).
pub const REAL_TONIGHT_BASE_UNIX: u64 = 631_152_000;
const REAL_TONIGHT_BIT: u32 = 0x8000_0000;

/// Authoritative Field Guide / observing-tool command packed into `Input::command`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuideCommand {
    None,
    SelectTarget(usize),
    ClearTarget,
    WaitMinutes(u32),
    EnableLaser,
    SetGuideOpen(bool),
    SetFilter(u8),
    ToggleGoto,
    SlewGoto,
    ToggleFlashlight,
    ToggleCompass,
    ToggleBinoculars,
    SetMoonless(bool),
    SetLesson(u32),
    OpenPad,
    ClosePad,
    ConfirmAlign,
    StandUp,
    PadKey(u8),
    SlewSlower,
    SlewFaster,
    SetNightPreset(u8),
    SetMoonMode(u8),
    SetWeather(u8),
    SetRealTonight(u64),
    // Gap #9: Shed Workbench Repair Shop, Laser Collimation & Economy
    OpenWorkbench,
    CloseWorkbench,
    AcceptRepairTicket(u8),
    TurnCellBolt {
        bolt: u8,
        tighten: bool,
    },
    RemovePrimaryMirror,
    ReinstallPrimaryMirror,
    CleanPrimaryMirror,
    RelieveMirrorClips,
    TightenFocuserTension,
    TuneEqBacklash,
    AlignFinderBench,
    ToggleLaserInserted,
    ToggleLaserPower,
    /// `dir`: `-2` coarse CCW, `-1` fine CCW, `+1` fine CW, `+2` coarse CW.
    TurnSecScrew {
        screw: u8,
        dir: i8,
    },
    /// `dir`: `-2` coarse CCW, `-1` fine CCW, `+1` fine CW, `+2` coarse CW.
    TurnPriKnob {
        knob: u8,
        dir: i8,
    },
    TakeTubeToPatio,
    ReturnTubeToBench,
    RunPatioStarTest,
    CollectRepairPayout,
    BuyUpgrade(u8),
    // Gap #11: Cooled CMOS/IR Live-Stacking Camera & Multi-Site Observatory
    ToggleCameraCooler,
    SetSensorMode(u8),
    SetCameraExposure(u8),
    ToggleCameraStack,
    ClearCameraStack,
    CaptureCameraSub,
    TravelToSite(u8),
    UnlockSiteCredits(u8),
    /// Observatory Debug Inspector (`F9` / `?debug=1`): instantly aim active mounted scope onto any
    /// catalog target (`0..guide::debug_target_count()`) without requiring 2-star GoTo alignment.
    DebugSlewToTarget(u16),
    // 2300..=2399 are reserved for the private Story yard.
    StartStory,
    CheckMailbox,
    AcceptMission,
    SignTag,
    Sleep,
    OrderItem(u8),
    OpenParcel,
    BeginAgain,
}

const fn pack_knob_dir(dir: i8) -> u32 {
    match dir {
        -2 => 0,
        -1 => 1,
        1 => 2,
        2 => 3,
        _ => 2,
    }
}

const fn unpack_knob_dir(code: u32) -> i8 {
    match code {
        0 => -2,
        1 => -1,
        2 => 1,
        _ => 2,
    }
}

impl GuideCommand {
    pub const fn pack(self) -> u32 {
        match self {
            Self::None => 0,
            Self::SelectTarget(idx) if idx < guide::TARGETS.len() => (idx as u32) + 1,
            Self::SelectTarget(_) => 0,
            Self::ClearTarget => 65,
            Self::EnableLaser => 66,
            Self::SetGuideOpen(false) => 67,
            Self::SetGuideOpen(true) => 68,
            Self::SetFilter(filter) if filter <= optics_sim::FILTER_UHC => 70 + filter as u32,
            Self::SetFilter(_) => 0,
            Self::ToggleGoto => 73,
            Self::SlewGoto => 74,
            Self::ToggleFlashlight => 75,
            Self::SetMoonless(false) => 76,
            Self::SetMoonless(true) => 77,
            Self::ToggleCompass => 78,
            Self::ToggleBinoculars => 79,
            Self::SetLesson(kind) if kind <= 2 => 80 + kind,
            Self::SetLesson(_) => 0,
            Self::SlewSlower => 83,
            Self::SlewFaster => 84,
            Self::OpenPad => 85,
            Self::ClosePad => 86,
            Self::ConfirmAlign => 87,
            Self::StandUp => 88,
            Self::PadKey(key) if key <= 8 => 90 + key as u32,
            Self::PadKey(_) => 0,
            Self::WaitMinutes(mins) if mins <= 900 => 100 + mins,
            Self::WaitMinutes(_) => 0,
            Self::SetNightPreset(preset) if preset <= 4 => 1010 + preset as u32,
            Self::SetNightPreset(_) => 0,
            Self::SetMoonMode(mode) if mode <= 3 => 1020 + mode as u32,
            Self::SetMoonMode(_) => 0,
            Self::SetWeather(mode) if mode <= 3 => 1030 + mode as u32,
            Self::SetWeather(_) => 0,
            Self::OpenWorkbench => 2000,
            Self::CloseWorkbench => 2001,
            Self::AcceptRepairTicket(id) if (id as usize) < repair_sim::COMMISSION_COUNT => 2010 + id as u32,
            Self::AcceptRepairTicket(_) => 0,
            Self::TurnCellBolt { bolt, tighten } if bolt < 3 => {
                2020 + (bolt as u32) * 2 + if tighten { 1 } else { 0 }
            }
            Self::TurnCellBolt { .. } => 0,
            Self::RemovePrimaryMirror => 2030,
            Self::ReinstallPrimaryMirror => 2031,
            Self::CleanPrimaryMirror => 2032,
            Self::RelieveMirrorClips => 2033,
            Self::TightenFocuserTension => 2034,
            Self::TuneEqBacklash => 2035,
            Self::AlignFinderBench => 2036,
            Self::ToggleLaserInserted => 2040,
            Self::ToggleLaserPower => 2041,
            Self::TurnSecScrew { screw, dir } if screw < 3 => 2050 + (screw as u32) * 4 + pack_knob_dir(dir),
            Self::TurnSecScrew { .. } => 0,
            Self::TurnPriKnob { knob, dir } if knob < 3 => 2070 + (knob as u32) * 4 + pack_knob_dir(dir),
            Self::TurnPriKnob { .. } => 0,
            Self::TakeTubeToPatio => 2090,
            Self::ReturnTubeToBench => 2091,
            Self::RunPatioStarTest => 2092,
            Self::CollectRepairPayout => 2093,
            Self::BuyUpgrade(id) if id < 16 => 2100 + id as u32,
            Self::BuyUpgrade(_) => 0,
            Self::ToggleCameraCooler => 2200,
            Self::SetSensorMode(mode) if mode < 4 => 2210 + mode as u32,
            Self::SetSensorMode(_) => 0,
            Self::SetCameraExposure(exp) if exp < 4 => 2220 + exp as u32,
            Self::SetCameraExposure(_) => 0,
            Self::ToggleCameraStack => 2230,
            Self::ClearCameraStack => 2231,
            Self::CaptureCameraSub => 2232,
            Self::TravelToSite(site) if site < 4 => 2240 + site as u32,
            Self::TravelToSite(_) => 0,
            Self::UnlockSiteCredits(site) if site < 4 => 2250 + site as u32,
            Self::UnlockSiteCredits(_) => 0,
            Self::StartStory => 2300,
            Self::CheckMailbox => 2301,
            Self::AcceptMission => 2302,
            Self::SignTag => 2303,
            Self::Sleep => 2304,
            Self::OpenParcel => 2305,
            Self::BeginAgain => 2306,
            Self::OrderItem(part) if part < 64 => 2320 + part as u32,
            Self::OrderItem(_) => 0,
            Self::DebugSlewToTarget(idx) if (idx as usize) < guide::debug_target_count() => 3000 + idx as u32,
            Self::DebugSlewToTarget(_) => 0,
            Self::SetRealTonight(unix_s) => {
                let offset = unix_s.saturating_sub(REAL_TONIGHT_BASE_UNIX);
                let clamped = if offset > 0x7FFF_FFFF { 0x7FFF_FFFF } else { offset as u32 };
                REAL_TONIGHT_BIT | clamped
            }
        }
    }

    pub const fn from_packed(raw: u32) -> Self {
        if (raw & REAL_TONIGHT_BIT) != 0 {
            let offset = (raw & !REAL_TONIGHT_BIT) as u64;
            return Self::SetRealTonight(REAL_TONIGHT_BASE_UNIX + offset);
        }
        match raw {
            1..=64 => {
                let idx = (raw - 1) as usize;
                if idx < guide::TARGETS.len() { Self::SelectTarget(idx) } else { Self::None }
            }
            65 => Self::ClearTarget,
            66 => Self::EnableLaser,
            67 => Self::SetGuideOpen(false),
            68 => Self::SetGuideOpen(true),
            70..=72 => Self::SetFilter((raw - 70) as u8),
            73 => Self::ToggleGoto,
            74 => Self::SlewGoto,
            75 => Self::ToggleFlashlight,
            76 => Self::SetMoonless(false),
            77 => Self::SetMoonless(true),
            78 => Self::ToggleCompass,
            79 => Self::ToggleBinoculars,
            80..=82 => Self::SetLesson(raw - 80),
            83 => Self::SlewSlower,
            84 => Self::SlewFaster,
            85 => Self::OpenPad,
            86 => Self::ClosePad,
            87 => Self::ConfirmAlign,
            88 => Self::StandUp,
            90..=98 => Self::PadKey((raw - 90) as u8),
            100..=1000 => Self::WaitMinutes(raw - 100),
            1010..=1014 => Self::SetNightPreset((raw - 1010) as u8),
            1020..=1023 => Self::SetMoonMode((raw - 1020) as u8),
            1030..=1033 => Self::SetWeather((raw - 1030) as u8),
            2000 => Self::OpenWorkbench,
            2001 => Self::CloseWorkbench,
            2010..=2017 => Self::AcceptRepairTicket((raw - 2010) as u8),
            2020..=2025 => {
                let off = raw - 2020;
                Self::TurnCellBolt { bolt: (off / 2) as u8, tighten: (off % 2) == 1 }
            }
            2030 => Self::RemovePrimaryMirror,
            2031 => Self::ReinstallPrimaryMirror,
            2032 => Self::CleanPrimaryMirror,
            2033 => Self::RelieveMirrorClips,
            2034 => Self::TightenFocuserTension,
            2035 => Self::TuneEqBacklash,
            2036 => Self::AlignFinderBench,
            2040 => Self::ToggleLaserInserted,
            2041 => Self::ToggleLaserPower,
            2050..=2061 => {
                let off = raw - 2050;
                Self::TurnSecScrew { screw: (off / 4) as u8, dir: unpack_knob_dir(off % 4) }
            }
            2070..=2081 => {
                let off = raw - 2070;
                Self::TurnPriKnob { knob: (off / 4) as u8, dir: unpack_knob_dir(off % 4) }
            }
            2090 => Self::TakeTubeToPatio,
            2091 => Self::ReturnTubeToBench,
            2092 => Self::RunPatioStarTest,
            2093 => Self::CollectRepairPayout,
            2100..=2115 => Self::BuyUpgrade((raw - 2100) as u8),
            2200 => Self::ToggleCameraCooler,
            2210..=2213 => Self::SetSensorMode((raw - 2210) as u8),
            2220..=2223 => Self::SetCameraExposure((raw - 2220) as u8),
            2230 => Self::ToggleCameraStack,
            2231 => Self::ClearCameraStack,
            2232 => Self::CaptureCameraSub,
            2240..=2243 => Self::TravelToSite((raw - 2240) as u8),
            2250..=2253 => Self::UnlockSiteCredits((raw - 2250) as u8),
            2300 => Self::StartStory,
            2301 => Self::CheckMailbox,
            2302 => Self::AcceptMission,
            2303 => Self::SignTag,
            2304 => Self::Sleep,
            2305 => Self::OpenParcel,
            2306 => Self::BeginAgain,
            2320..=2383 => Self::OrderItem((raw - 2320) as u8),
            3000..=3255 => {
                let idx = (raw - 3000) as usize;
                if idx < guide::debug_target_count() {
                    Self::DebugSlewToTarget(idx as u16)
                } else {
                    Self::None
                }
            }
            _ => Self::None,
        }
    }
}

/// Convert a packed `PadKey` code (`0..=8`) into `goto_pad::PadKey`.
pub const fn pad_key_from_u8(raw: u8) -> Option<goto_pad::PadKey> {
    match raw {
        0 => Some(goto_pad::PadKey::Up),
        1 => Some(goto_pad::PadKey::Down),
        2 => Some(goto_pad::PadKey::Left),
        3 => Some(goto_pad::PadKey::Right),
        4 => Some(goto_pad::PadKey::Enter),
        5 => Some(goto_pad::PadKey::Back),
        6 => Some(goto_pad::PadKey::Rate),
        7 => Some(goto_pad::PadKey::Menu),
        8 => Some(goto_pad::PadKey::Stop),
        _ => None,
    }
}

/// Convert `goto_pad::PadKey` into its compact wire code (`0..=8`).
pub const fn pad_key_to_u8(key: goto_pad::PadKey) -> u8 {
    match key {
        goto_pad::PadKey::Up => 0,
        goto_pad::PadKey::Down => 1,
        goto_pad::PadKey::Left => 2,
        goto_pad::PadKey::Right => 3,
        goto_pad::PadKey::Enter => 4,
        goto_pad::PadKey::Back => 5,
        goto_pad::PadKey::Rate => 6,
        goto_pad::PadKey::Menu => 7,
        goto_pad::PadKey::Stop => 8,
    }
}

/// Tick-scoped event emitted by `Telescope::act` for `TelescopeRules::tick` to execute.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IssuedCommand {
    pub player: Entity,
    pub command: GuideCommand,
}

/// Tick-scoped rising-edge button press emitted by `Telescope::act` for `TelescopeRules::tick`.
/// Preserves every rising edge even when multiple client inputs are applied inside a single
/// server tick (catch-up / coalesced frames), and avoids stale double-fires on 0-input ticks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PressedButtons {
    pub player: Entity,
    pub buttons: u32,
    /// `Aim::view` before this input's view transitions ran.
    pub view: u32,
}

/// Tick-scoped setup control input emitted by `Telescope::act` while in an EQ setup mode.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EqSetupInput {
    pub player: Entity,
    pub view: u32,
    pub right: f32,
    pub ahead: f32,
    pub wheel: f32,
    pub fine: bool,
    pub seconds: f32,
}

/// Tick-scoped optical screw adjustment input emitted when holding `R + WASD` in finder or Newtonian eyepiece.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OpticsAdjustInput {
    pub player: Entity,
    pub view: u32,
    pub right: f32,
    pub ahead: f32,
    pub fine: bool,
    pub seconds: f32,
}

impl Aim {
    pub const fn tube_kind(self) -> u32 {
        if (self.flags & AIM_MERIDIAN) != 0 {
            items::PART_MERIDIAN_8
        } else if (self.flags & AIM_BURROW) != 0 {
            items::PART_BURROW_127
        } else if (self.flags & AIM_LARKSPUR) != 0 {
            items::PART_LARKSPUR_80
        } else {
            items::PART_BIG_TUB_8
        }
    }

    pub const fn has_diagonal(self) -> bool {
        (self.flags & AIM_DIAGONAL) != 0
    }

    pub const fn has_cmos(self) -> bool {
        (self.flags & AIM_CMOS) != 0
    }

    pub fn optic(self) -> Optic {
        match self.view {
            1 => {
                if self.is_red_dot() {
                    Optic::RedDot
                } else {
                    Optic::Finder
                }
            }
            2 => {
                let tube_kind = self.tube_kind();
                let barlow = (self.flags & AIM_BARLOW) != 0;
                let diag = self.has_diagonal();
                let ep =
                    if items::is_eyepiece(self.eyepiece) { self.eyepiece } else { items::PART_EYEPIECE_32 };
                if tube_kind == items::PART_BIG_TUB_8
                    && (ep == items::PART_EYEPIECE_32 || ep == items::PART_EYEPIECE_9)
                {
                    match (ep == items::PART_EYEPIECE_9, barlow) {
                        (false, false) => Optic::Plossl,
                        (true, false) => Optic::Plossl9,
                        (false, true) => Optic::PlosslBarlow,
                        (true, true) => Optic::Plossl9Barlow,
                    }
                } else {
                    Optic::Custom { tube_kind, eyepiece_kind: ep, barlow, diagonal: diag }
                }
            }
            VIEW_CAMERA => Optic::Camera { tube_kind: self.tube_kind(), barlow: self.has_barlow() },
            VIEW_BINOS => Optic::Binoculars,
            _ => Optic::Eye,
        }
    }

    pub const fn has_barlow(self) -> bool {
        (self.flags & AIM_BARLOW) != 0
    }

    pub const fn is_larkspur(self) -> bool {
        (self.flags & AIM_LARKSPUR) != 0
    }

    pub const fn is_eq_rig_tube(self) -> bool {
        (self.flags & (AIM_LARKSPUR | AIM_BURROW | AIM_MERIDIAN)) != 0
    }

    /// True whenever the observed/grabbed optical tube is mounted on the motorized `PART_EQ_HEAD`.
    pub const fn is_eq_mounted(self) -> bool {
        (self.flags & AIM_EQ_MOUNTED) != 0
    }

    /// True whenever the EQ-mounted tube's RA & Dec clutches are locked onto the worm gears.
    pub const fn is_eq_locked(self) -> bool {
        (self.flags & AIM_EQ_LOCKED) != 0
    }

    pub const fn cap_blocked(self) -> bool {
        (self.view == 2 || self.view == VIEW_CAMERA) && (self.flags & AIM_CAP_ON) != 0
    }

    pub const fn has_bahtinov(self) -> bool {
        (self.view == 2 || self.view == VIEW_CAMERA) && (self.flags & AIM_BAHTINOV) != 0
    }

    pub const fn is_tracking(self) -> bool {
        (self.flags & AIM_TRACKING) != 0
    }

    pub const fn is_crouched(self) -> bool {
        (self.flags & AIM_CROUCHED) != 0
    }

    pub const fn is_red_dot(self) -> bool {
        (self.flags & AIM_RED_DOT) != 0
    }

    pub const fn is_grabbing(self) -> bool {
        self.view == VIEW_GRAB
    }

    pub const fn is_pad(self) -> bool {
        self.view == VIEW_PAD
    }

    pub const fn is_binos(self) -> bool {
        self.view == VIEW_BINOS
    }

    pub const fn is_workbench(self) -> bool {
        self.view == VIEW_WORKBENCH
    }

    pub const fn is_camera(self) -> bool {
        self.view == VIEW_CAMERA
    }

    pub const fn is_eq_setup(self) -> bool {
        matches!(self.view, VIEW_EQ_LEVEL | VIEW_EQ_BALANCE | VIEW_EQ_POLAR | VIEW_EQ_AIM | VIEW_EQ_TILT)
    }

    pub fn tube(self) -> Quat {
        pointing(self.az, self.alt)
    }

    /// Move the centre towards the indicated part of the image. Inverted optics reverse both axes;
    /// 90° star-diagonal mirror-flipped optics stay upright vertically while reversing left/right.
    pub fn nudge(&mut self, right: f32, up: f32) {
        let gain = 1.0 / self.optic().power();
        self.nudge_sky(right * gain, up * gain);
    }

    fn nudge_sky(&mut self, right: f32, up: f32) {
        let optic = self.optic();
        let (sx, sy) = if optic.is_inverted() {
            (-1.0, -1.0)
        } else if optic.is_mirror_flipped() {
            (-1.0, 1.0)
        } else {
            (1.0, 1.0)
        };
        self.az = (self.az + right * sx / cos(self.alt).max(0.1)).rem_euclid(TAU);
        self.alt = (self.alt + up * sy).clamp(-4.0 * DEG, 90.0 * DEG);
    }

    pub const fn controls_mount(self) -> bool {
        matches!(self.view, 1 | 2 | 3 | VIEW_CAMERA | VIEW_GRAB | VIEW_PAD)
    }

    /// Direction keys move at a true angular rate, independent of magnification.
    pub fn motor_slew(&mut self, right: f32, up: f32, fine: bool, seconds: f32) {
        self.slew_at(right, up, if fine { EQ_MOTOR_FINE_DEG_S } else { EQ_MOTOR_SLEW_DEG_S }, seconds);
    }

    fn slew_at(&mut self, right: f32, up: f32, rate_deg_s: f32, seconds: f32) {
        let length = (right * right + up * up).sqrt().max(1.);
        let step = rate_deg_s * DEG * seconds.max(0.) / length;
        self.nudge_sky(right * step, up * step);
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum WorldTarget {
    Item(items::ItemAction),
    /// Individual 3D bolt, clamp knob, clutch lever, or thumbscrew (`FastenerId::as_u8()`).
    Fastener(u8),
    /// `0..7` = `yard::SWITCHES` (house/yard light bits), `7` = `yard::SHED_SWITCH`.
    Switch(u8),
    /// `0..7` = `yard::DOORS`.
    Door(usize),
    /// `0..7` = `yard::TOYS`.
    Toy(usize),
    /// Wearable headlamp hook on the shed west wall (`yard::SHED_HEADLAMP`).
    Headlamp,
    /// Handheld red LED flashlight resting on the west shed shelf by the door (`tools::SHED_FLASHLIGHT`).
    Flashlight,
    /// Brushed-brass pocket magnetic compass resting on the west shed shelf by the door (`tools::SHED_COMPASS`).
    Compass,
    /// Drawable window curtain (`0` = living room, `1` = bedroom, `2` = den).
    Curtain(usize),
    /// Sittable furniture slot (`house_life::SeatId::as_u8()`, `1..=6`).
    Seat(u8),
    /// Kitchen refrigerator door (`house_life::FRIDGE_DOOR_HINGE`).
    Fridge,
    /// Bathroom squeaky rubber duck (`house_life::RUBBER_DUCK_POS`).
    RubberDuck,
    /// Living room coffee-table 10×50 binoculars (`house_life::BINOCULARS_TABLE_POS`).
    Binoculars,
    /// Physical rear primary mirror collimation knob on `Big Tub 8` (`0..3`, spaced `120°`).
    CollimKnob(u8),
    /// Shed workbench telescope repair station / 1.25″ laser collimator cradle (`VIEW_WORKBENCH`).
    Workbench,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TargetInfo {
    pub primary: Option<WorldTarget>,
    pub secondary: Option<items::ItemAction>,
    pub drop: Option<items::ItemAction>,
}

/// Trace the optical axis through yard solids, excluding the observing rig itself.
pub fn clear_view(
    world: &World,
    player: Entity,
    tube: Entity,
    aim: Aim,
    optics: &optics_sim::RigOptics,
) -> bool {
    let Some(mut origin) = world.get::<Spot>(tube).copied() else { return false };
    let axis = if aim.view == 1 { optics.apply_finder_offset(aim.tube()) } else { aim.tube() };
    if aim.view == VIEW_BINOS {
        origin.at.y += f64::from(world.get_or_default::<Legs>(player).eyes);
    } else if aim.is_eq_mounted() && optics.goto_obstructed() {
        return false;
    }
    let what = What::layers(layer::SOLID).without(items::LAYER_GEAR).but(player);
    world
        .derived_before::<Space>()
        .is_some_and(|space| space.ray(world, &origin, axis.forward() * 60., what).is_none())
}

fn ray_obb(origin: Vec3, dir: Vec3, solid: &Solid, pad: f32) -> Option<f32> {
    items::ray_obb(origin, dir, solid.middle, solid.turn, solid.size, pad, 1.85)
}

fn inspect_house_from_eye(world: &World, player: Entity, eye: Spot) -> Option<(WorldTarget, f32)> {
    let origin = eye.at.narrow();
    let ray = eye.turn.forward();
    let space = world.derived_before::<Space>()?;
    let what = What::layers(layer::SOLID).without(items::LAYER_GEAR).but(player);

    let mut best_small: Option<(f32, WorldTarget)> = None;
    let consider = |best: &mut Option<(f32, WorldTarget)>, along: f32, target: WorldTarget| {
        if best.is_none_or(|(ba, _)| along < ba) {
            *best = Some((along, target));
        }
    };

    // Light switches: actual wall plate (~82 x 129 mm) + small 25 mm ergonomics pad.
    let consider_switch = |best: &mut Option<(f32, WorldTarget)>, index: u8, pos: Vec3, normal: Vec3| {
        if (origin - pos).dot(normal) <= 0.0 {
            return;
        }
        let size =
            if normal.x.abs() > 0.5 { Vec3::new(0.03, 0.172, 0.102) } else { Vec3::new(0.082, 0.129, 0.03) };
        let Some(along) = items::ray_obb(origin, ray, pos, Quat::NONE, size, 0.03, 1.65) else {
            return;
        };
        let clear_to = (pos + normal * 0.03) - origin;
        if space.ray(world, &eye, clear_to, what).is_some() {
            return;
        }
        consider(best, along, WorldTarget::Switch(index));
    };

    for (i, sw) in yard::SWITCHES.iter().enumerate() {
        consider_switch(&mut best_small, i as u8, sw.pos, sw.normal);
    }
    consider_switch(&mut best_small, house_state::SHED_SWITCH_INDEX, yard::SHED_SWITCH, Vec3::X);

    // Shed wall-hook headlamp (stand inside shed facing the west wall).
    {
        let pos = yard::SHED_HEADLAMP;
        let normal = Vec3::X;
        if (origin - pos).dot(normal) > 0.0
            && let Some(along) =
                items::ray_obb(origin, ray, pos, Quat::NONE, Vec3::new(0.09, 0.255, 0.14), 0.035, 1.65)
        {
            let clear_to = (pos + normal * 0.07) - origin;
            if space.ray(world, &eye, clear_to, what).is_none() {
                consider(&mut best_small, along, WorldTarget::Headlamp);
            }
        }
    }

    // West shed shelf handheld red LED flashlight (twin of WorldTarget::Headlamp).
    {
        let pos = tools::SHED_FLASHLIGHT;
        let turn = Quat::around(Vec3::Y, 0.35);
        if let Some(along) = items::ray_obb(origin, ray, pos, turn, Vec3::new(0.05, 0.05, 0.15), 0.035, 1.65)
        {
            let clear_to = (pos + Vec3::Y * 0.04) - origin;
            if space.ray(world, &eye, clear_to, what).is_none() {
                consider(&mut best_small, along, WorldTarget::Flashlight);
            }
        }
    }

    // West shed shelf brushed-brass pocket magnetic compass (twin of WorldTarget::Flashlight).
    {
        let pos = tools::SHED_COMPASS + Vec3::Y * 0.035;
        let turn = Quat::around(Vec3::Y, tools::SHED_COMPASS_YAW);
        if let Some(along) = items::ray_obb(origin, ray, pos, turn, Vec3::new(0.08, 0.08, 0.08), 0.035, 1.65)
        {
            let clear_to = (pos + Vec3::Y * 0.04) - origin;
            if space.ray(world, &eye, clear_to, what).is_none() {
                consider(&mut best_small, along, WorldTarget::Compass);
            }
        }
    }

    // Shed workbench repair cradle / 1.25″ laser collimator station (`VIEW_WORKBENCH`).
    {
        let pos = items::SHED_WORKBENCH_LASER + Vec3::Y * 0.025;
        let turn = Quat::around(Vec3::Y, 0.45);
        if let Some(along) = items::ray_obb(origin, ray, pos, turn, Vec3::new(0.14, 0.08, 0.16), 0.045, 2.05)
        {
            let clear_to = (pos + Vec3::Y * 0.04) - origin;
            if space.ray(world, &eye, clear_to, what).is_none() {
                consider(&mut best_small, along, WorldTarget::Workbench);
            }
        }
    }

    // House toys: tight OBB around each toy's actual bounds.
    const TOY_SIZES: [Vec3; 7] = [
        Vec3::new(0.45, 0.14, 0.36),
        Vec3::new(0.14, 0.10, 0.14),
        Vec3::new(0.12, 0.14, 0.24),
        Vec3::new(0.16, 0.26, 0.18),
        Vec3::new(0.12, 0.08, 0.12),
        Vec3::new(0.26, 0.14, 0.26),
        Vec3::new(0.48, 0.65, 0.28),
    ];
    for (i, toy) in yard::TOYS.iter().enumerate() {
        let center = toy.pos.blend(toy.pivot, 0.5);
        let Some(along) = items::ray_obb(origin, ray, center, Quat::NONE, TOY_SIZES[i], 0.035, 1.65) else {
            continue;
        };
        let clear = (along - 0.08).max(0.0);
        if clear > 0.05 && space.ray(world, &eye, ray * clear, what).is_some() {
            continue;
        }
        consider(&mut best_small, along, WorldTarget::Toy(i));
    }

    let life = world
        .only::<house_life::HouseLife>()
        .and_then(|e| world.get::<house_life::HouseLife>(e).copied())
        .unwrap_or_default();

    // Bathroom squeaky rubber duck.
    {
        let pos = house_life::RUBBER_DUCK_POS + Vec3::Y * 0.045;
        if let Some(along) =
            items::ray_obb(origin, ray, pos, Quat::NONE, Vec3::new(0.12, 0.12, 0.12), 0.04, 2.0)
        {
            let clear = (along - 0.08).max(0.0);
            if clear <= 0.05 || space.ray(world, &eye, ray * clear, what).is_none() {
                consider(&mut best_small, along, WorldTarget::RubberDuck);
            }
        }
    }

    // Living room coffee-table 10×50 binoculars (pick up when on table, or put back when pocketed).
    if !life.binoculars_state().is_raised() {
        let pos = house_life::BINOCULARS_TABLE_POS + Vec3::Y * 0.038;
        let turn = Quat::around(Vec3::Y, house_life::BINOCULARS_TABLE_YAW);
        if let Some(along) = items::ray_obb(origin, ray, pos, turn, Vec3::new(0.22, 0.10, 0.20), 0.045, 2.15)
        {
            let clear = (along - 0.08).max(0.0);
            if clear <= 0.05 || space.ray(world, &eye, ray * clear, what).is_none() {
                consider(&mut best_small, along, WorldTarget::Binoculars);
            }
        }
    }

    // Kitchen refrigerator door (east kitchen wall).
    {
        let fridge_center = Vec3::new(5.55, 1.32, -13.44);
        if origin.x < 5.75
            && let Some(along) = items::ray_obb(
                origin,
                ray,
                fridge_center,
                Quat::NONE,
                Vec3::new(0.32, 1.65, 0.86),
                0.04,
                2.25,
            )
        {
            let clear = (along - 0.12).max(0.0);
            if clear <= 0.05 || space.ray(world, &eye, ray * clear, what).is_none() {
                consider(&mut best_small, along, WorldTarget::Fridge);
            }
        }
    }

    // 3 drawable linen window curtains (Living Room, Bedroom, Den).
    for spec in &house_life::CURTAINS {
        let room_inward = -spec.outward_normal;
        if (origin - spec.rod_center).dot(room_inward) <= 0.0 {
            continue;
        }
        let center = spec.rod_center - Vec3::Y * (spec.drop_height_m * 0.5) + room_inward * 0.03;
        let size = Vec3::new(spec.window_width_m + 0.22, spec.drop_height_m + 0.10, 0.18);
        if let Some(along) = items::ray_obb(origin, ray, center, Quat::NONE, size, 0.03, 2.65) {
            let clear = (along - 0.12).max(0.0);
            if clear <= 0.05 || space.ray(world, &eye, ray * clear, what).is_none() {
                consider(&mut best_small, along, WorldTarget::Curtain(spec.index));
            }
        }
    }

    let doors = world.only::<house_state::HouseDoors>().and_then(|e| world.get::<house_state::HouseDoors>(e));
    let mut best_door: Option<(f32, WorldTarget)> = None;
    for i in 0..house_state::DOOR_COUNT {
        let open = doors.map_or(yard::INITIAL_DOORS[i], |d| d.open_at(i));
        let solid = yard::door_solid(i, open);
        let Some(t) = ray_obb(origin, ray, &solid, 0.025) else { continue };
        if t > 0.14 && space.ray(world, &eye, ray * (t - 0.10), what).is_some() {
            continue;
        }
        if best_door.is_none_or(|(bt, _)| t < bt) {
            best_door = Some((t, WorldTarget::Door(i)));
        }
    }

    // 6 sittable furniture spots (lower priority than small props/switches/doors).
    let mut best_seat: Option<(f32, WorldTarget)> = None;
    if !life.is_seated() {
        const SEAT_BOXES: [(house_life::SeatId, Vec3, Vec3, f32); 6] = [
            (
                house_life::SeatId::PatioObservingChair,
                Vec3::new(-2.11, 0.035 + 0.46, 2.045),
                Vec3::new(0.62, 0.85, 0.62),
                2.20,
            ),
            (
                house_life::SeatId::LivingSofa,
                Vec3::new(-5.60, 0.36 + 0.42, -13.35),
                Vec3::new(1.85, 0.72, 0.86),
                2.25,
            ),
            (
                house_life::SeatId::LivingArmchair,
                Vec3::new(-7.00, 0.36 + 0.45, -11.05),
                Vec3::new(0.84, 0.78, 0.84),
                2.20,
            ),
            (
                house_life::SeatId::KitchenStoolWest,
                Vec3::new(3.30, 0.36 + 0.42, -13.12),
                Vec3::new(0.46, 0.78, 0.46),
                2.05,
            ),
            (
                house_life::SeatId::KitchenStoolEast,
                Vec3::new(4.10, 0.36 + 0.42, -13.12),
                Vec3::new(0.46, 0.78, 0.46),
                2.05,
            ),
            (
                house_life::SeatId::BedroomBed,
                Vec3::new(-6.60, 0.36 + 0.34, -16.00),
                Vec3::new(1.95, 0.56, 1.55),
                2.55,
            ),
        ];
        for (seat_id, center, size, max_reach) in SEAT_BOXES {
            if let Some(along) = items::ray_obb(origin, ray, center, Quat::NONE, size, 0.04, max_reach) {
                let clear = (along - 0.14).max(0.0);
                if (clear <= 0.05 || space.ray(world, &eye, ray * clear, what).is_none())
                    && best_seat.is_none_or(|(bs, _)| along < bs)
                {
                    best_seat = Some((along, WorldTarget::Seat(seat_id.as_u8())));
                }
            }
        }
    }

    let primary_house = match (best_small, best_door) {
        (Some((sa, st)), Some((dt, door))) => {
            if dt + 0.10 < sa {
                Some((door, dt))
            } else {
                Some((st, sa))
            }
        }
        (Some((sa, st)), None) => Some((st, sa)),
        (None, Some((dt, door))) => Some((door, dt)),
        (None, None) => None,
    };
    match (primary_house, best_seat) {
        (Some((pt, pd)), Some((sd, st))) => {
            if sd + 0.18 < pd {
                Some((st, sd))
            } else {
                Some((pt, pd))
            }
        }
        (Some(p), None) => Some(p),
        (None, Some((sd, st))) => Some((st, sd)),
        (None, None) => None,
    }
}

/// Deterministic unified interaction query using an explicit `eye` pose (`scene.eye` on client,
/// `eyes(...)` on server) so selection highlight, prompt, and `E`/`X` execution stay strictly 1-to-1.
pub fn inspect_target_from_eye(world: &World, player: Entity, eye: Spot) -> TargetInfo {
    let (gear_set, gear_dist) = items::inspect_actions_from_eye(world, player, eye);
    let house = inspect_house_from_eye(world, player, eye);

    if gear_set.drop.is_some() {
        let primary = match gear_set.primary {
            Some(act @ (items::ItemAction::PutHome(_) | items::ItemAction::Fit { .. })) => {
                Some(WorldTarget::Item(act))
            }
            place @ Some(items::ItemAction::PlaceBase { .. } | items::ItemAction::PlaceSurface { .. }) => {
                if let Some((target @ (WorldTarget::Switch(_) | WorldTarget::Door(_)), _)) = house {
                    Some(target)
                } else {
                    place.map(WorldTarget::Item)
                }
            }
            None => house
                .filter(|(t, _)| matches!(t, WorldTarget::Switch(_) | WorldTarget::Door(_)))
                .map(|(t, _)| t),
            other => other.map(WorldTarget::Item),
        };
        return TargetInfo { primary, secondary: None, drop: gear_set.drop };
    }

    let gear_has_any = gear_set.primary.is_some() || gear_set.secondary.is_some();

    // When empty-handed, individual 3D fasteners take raycast priority over parent mount castings.
    let origin = eye.at.narrow();
    let ray = eye.turn.forward();
    let mut fastener_poses = items::fastener_world_poses(world);
    let eq_rig_for_fast = items::live_eq_rig_pose(world);
    for pose in &mut fastener_poses {
        if pose.visible {
            // Prevent picking knobs/levers through the opaque opposite side of the mount casting.
            let min_dot = if pose.id.is_pier_bolt() || pose.id == fasteners::FastenerId::AltAzPierBolt {
                -0.25
            } else {
                -0.02
            };
            if (origin - pose.base).dot(pose.axis) < min_dot {
                pose.visible = false;
            } else if pose.id.is_pier_bolt()
                && let Some(rig) = eq_rig_for_fast
            {
                let bolt_radial = (pose.base - rig.head_at).along_plane(Vec3::Y);
                let eye_dir = (origin - rig.head_at).along_plane(Vec3::Y).direction_or(Vec3::Z);
                if eye_dir.dot(bolt_radial) < -0.01 {
                    pose.visible = false;
                }
            }
        }
        if pose.visible
            && let Some((_, fast_dist)) =
                fasteners::raycast_fasteners(origin, ray, fasteners::FASTENER_REACH_M, &[*pose])
            && items::fastener_occluded_by_tube(world, origin, ray, pose.id, fast_dist)
        {
            pose.visible = false;
        }
    }
    // Physical rear primary mirror collimation knobs on `Big Tub 8` take priority over the tube casting.
    if let Some((_, knob_idx, knob_dist)) = items::knob_hit(world, origin, ray) {
        let clear = world.derived_before::<Space>().is_none_or(|space| {
            let probe = (knob_dist - 0.04).max(0.0);
            probe < 1e-4
                || space
                    .ray(
                        world,
                        &eye,
                        ray * probe,
                        What::layers(layer::SOLID).without(items::LAYER_GEAR).but(player),
                    )
                    .is_none()
        });
        if clear && house.is_none_or(|(_, hd)| knob_dist <= hd + 0.06) {
            return TargetInfo {
                primary: Some(WorldTarget::CollimKnob(knob_idx)),
                secondary: None,
                drop: None,
            };
        }
    }

    if let Some((fast_id, fast_dist)) =
        fasteners::raycast_fasteners(origin, ray, fasteners::FASTENER_REACH_M, &fastener_poses)
    {
        let clear = world.derived_before::<Space>().is_none_or(|space| {
            let probe = (fast_dist - 0.04).max(0.0);
            probe < 1e-4
                || space
                    .ray(
                        world,
                        &eye,
                        ray * probe,
                        What::layers(layer::SOLID).without(items::LAYER_GEAR).but(player),
                    )
                    .is_none()
        });
        if clear && house.is_none_or(|(_, hd)| fast_dist <= hd + 0.06) {
            return TargetInfo {
                primary: Some(WorldTarget::Fastener(fast_id.as_u8())),
                secondary: None,
                drop: None,
            };
        }
    }

    match (gear_has_any.then_some(gear_dist.unwrap_or(f32::INFINITY)), house) {
        (Some(gd), Some((ht, hd))) if hd + 0.06 < gd => {
            TargetInfo { primary: Some(ht), secondary: None, drop: None }
        }
        (Some(_), _) => TargetInfo {
            primary: gear_set.primary.map(WorldTarget::Item),
            secondary: gear_set.secondary,
            drop: None,
        },
        (None, Some((ht, _))) => TargetInfo { primary: Some(ht), secondary: None, drop: None },
        (None, None) => TargetInfo::default(),
    }
}

/// Deterministic unified interaction query shared by server and client.
pub fn inspect_target(world: &World, player: Entity) -> TargetInfo {
    let (Some(spot), Some(walker), Some(legs)) =
        (world.get::<Spot>(player), world.get::<Walker>(player), world.get::<Legs>(player))
    else {
        return TargetInfo::default();
    };
    inspect_target_from_eye(world, player, eyes(spot, walker, legs))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Lift,
    Fit,
    Observe,
    SwitchShed,
}

impl Rig {
    pub fn next(self) -> Vec3 {
        match self.fitted {
            0 => TUBE,
            1 => FINDER,
            2 => EYEPIECE,
            _ => BEARING,
        }
    }

    /// Identical on the page and on the server. Only offer the next legal part.
    pub fn action(self, world: &World, player: Entity) -> Option<Action> {
        if self.busy() || self.observer != Entity::NONE {
            return None;
        }
        let eye = eyes(world.get::<Spot>(player)?, world.get::<Walker>(player)?, world.get::<Legs>(player)?);
        let ray = eye.turn.forward();
        let space = world.derived_before::<Space>()?;
        let switch_delta = yard::SHED_SWITCH - eye.at.narrow();
        let switch_along = switch_delta.dot(ray);
        if eye.at.x as f32 > yard::SHED_SWITCH.x
            && switch_along > 0.0
            && switch_delta.length() <= 2.0
            && (switch_delta - ray * switch_along).length() <= 0.16 + 0.055 * switch_along
            && space
                .ray(
                    world,
                    &eye,
                    yard::SHED_SWITCH + Vec3::X * 0.01 - eye.at.narrow(),
                    What::layers(layer::SOLID),
                )
                .is_none()
        {
            return Some(Action::SwitchShed);
        }
        if self.carrier != Entity::NONE && self.carrier != player {
            return None;
        }
        let (action, at, radius) = if self.fitted == 3 {
            (Action::Observe, BEARING, 0.52)
        } else if self.carrier == player {
            (Action::Fit, BEARING, 0.52)
        } else {
            (Action::Lift, self.next(), if self.fitted == 0 { 0.37 } else { 0.19 })
        };
        let delta = at - eye.at.narrow();
        let along = delta.dot(ray);
        if along <= 0.0 || delta.length() > 2.15 || (delta - ray * along).length() > radius + 0.055 * along {
            return None;
        }
        let ignore = if action == Action::Lift { gear::PART << self.fitted } else { gear::MOUNT };
        let what = What::layers(layer::SOLID).without(ignore);
        if space.ray(world, &eye, delta, what).is_some() {
            return None;
        }
        // Seeing over the case from behind does not mean we can walk
        // through its lid to reach a clip's starting mark.
        if action == Action::Lift {
            let body = *world.get::<Spot>(player)?;
            let feet = body.at.narrow();
            let travel = (self.stance(feet).0 - feet).along_plane(Vec3::Y);
            let middle = Spot { at: body.at + (Vec3::Y * 0.96).wide(), ..body };
            if space
                .sweep(world, Form::capsule(0.35, 1.68), &middle, travel, What::layers(layer::SOLID))
                .is_some()
            {
                return None;
            }
        }
        Some(action)
    }
}

/// Returns `true` when there is room above the player's feet to stand up to full height (`1.68 m`).
pub fn has_head_clearance(world: &mut World, player: Entity) -> bool {
    let (Some(spot), Some(legs)) = (world.get::<Spot>(player).copied(), world.get::<Legs>(player).copied())
    else {
        return true;
    };
    let space = world.derived::<Space>();
    let lift = 0.08;
    let check_h = STAND_HEIGHT - lift;
    let middle = Spot { at: spot.at + (spot.turn.up() * (lift + check_h * 0.5)).wide(), ..spot };
    let form = Form::capsule((legs.radius - 0.01).max(0.1), check_h);
    space.touching(world, form, &middle, 0.0, What::layers(layer::SOLID).but(player)).is_empty()
}

pub struct Telescope;
impl Game for Telescope {
    const NAME: &'static str = "Telescope Simulator";
    type Input = Input;

    fn register(world: &mut World) {
        das_physics::register(world);
        das_movement::register(world);
        astro_cam::register(world);
        eq_sim::register(world);
        fasteners::register(world);
        goto_pad::register(world);
        optics_sim::register(world);
        repair_sim::register(world);
        seasons::register(world);
        items::register(world);
        house_life::register(world);
        house_state::register(world);
        tools::register(world);
        world.register::<Campaign>();
        world.register_list::<LogPage>();
        world.register::<Observing>();
        world.register::<Rig>();
        world.register::<SkyClock>();
        world.register::<Aim>();
        world.register::<ObservationNotice>();
    }

    fn prepare(world: &mut World) {
        gear::prepare(world);
    }

    fn act(world: &mut World, player: Entity, input: &Input, seconds: f32) {
        let command = GuideCommand::from_packed(input.command);
        if command != GuideCommand::None {
            world.tell(IssuedCommand { player, command });
        }
        let mut aim = world.get_or_default::<Aim>(player);
        let view_before = aim.view;
        aim.pressed = input.buttons & !aim.held;
        aim.held = input.buttons;
        if aim.pressed != 0 {
            world.tell(PressedButtons { player, buttons: aim.pressed, view: view_before });
        }
        if (aim.view == 0 || aim.view == VIEW_GRAB) && aim.pressed & CROUCH != 0 {
            if aim.is_crouched() {
                if has_head_clearance(world, player) {
                    aim.flags &= !AIM_CROUCHED;
                }
            } else {
                aim.flags |= AIM_CROUCHED;
            }
        }
        if aim.view == 0 {
            let seated_pose = world
                .only::<house_life::HouseLife>()
                .and_then(|e| world.get::<house_life::HouseLife>(e))
                .filter(|hl| hl.is_seated())
                .map(|hl| hl.current_seat_pose());
            if let Some(pose) = seated_pose {
                if let Some(mut spot) = world.get_mut::<Spot>(player)
                    && input.look_left.abs() > 1e-6
                {
                    spot.turn = (Quat::around(Vec3::Y, input.look_left) * spot.turn).normalized();
                }
                if let Some(mut walker) = world.get_mut::<Walker>(player) {
                    walker.velocity = Vec3::ZERO;
                    walker.pitch = pose.clamp_pitch(walker.pitch + input.look_up);
                }
                if input.right.abs() > 0.15 || input.ahead.abs() > 0.15 || aim.pressed & LEAVE != 0 {
                    world.tell(IssuedCommand { player, command: GuideCommand::StandUp });
                }
            } else {
                let wish = Wish {
                    right: input.right,
                    ahead: input.ahead,
                    look_left: input.look_left,
                    look_up: input.look_up,
                    ..Wish::default()
                };
                walk(world, player, &wish, seconds);
            }
        } else if aim.is_binos() {
            let step = seconds * if aim.held & FINE != 0 { 3.0 * DEG } else { 36.0 * DEG };
            aim.nudge(input.right * step - input.look_left, input.ahead * step + input.look_up);
            if aim.pressed & LEAVE != 0 || command == GuideCommand::ToggleBinoculars {
                aim.view = 0;
            }
        } else if aim.is_pad() {
            if aim.pressed & LEAVE != 0 || command == GuideCommand::ClosePad {
                aim.flags &= !SIGHT_ORIGIN;
                aim.view = 0;
            }
        } else if aim.is_workbench() {
            if aim.pressed & LEAVE != 0 || command == GuideCommand::CloseWorkbench {
                aim.flags &= !SIGHT_ORIGIN;
                aim.view = 0;
            }
        } else if aim.is_eq_setup() {
            world.tell(EqSetupInput {
                player,
                view: aim.view,
                right: input.right,
                ahead: input.ahead,
                wheel: input.focus_delta,
                fine: aim.held & FINE != 0,
                seconds,
            });
            if aim.pressed & LEAVE != 0 {
                aim.flags &= !SIGHT_ORIGIN;
                aim.view = 0;
            }
        } else {
            let adjusting_optics = (aim.held & CLUTCH != 0)
                && (aim.view == 1 || (aim.view == 2 && optics_sim::is_newtonian(aim.tube_kind())));
            if adjusting_optics {
                world.tell(OpticsAdjustInput {
                    player,
                    view: aim.view,
                    right: input.right,
                    ahead: input.ahead,
                    fine: aim.held & FINE != 0,
                    seconds,
                });
            } else {
                let optical = matches!(aim.view, 1 | 2 | VIEW_CAMERA);
                let manual = !aim.is_eq_mounted() || (!optical && !aim.is_eq_locked());
                let electronic = aim.is_eq_locked()
                    && (optical
                        || items::active_equatorial_head(world)
                            .is_some_and(|(_, head)| items::is_harmonic_mount(head.kind)));
                if (manual || electronic) && (input.right.abs() > 1e-4 || input.ahead.abs() > 1e-4) {
                    let pad = items::goto_pad(world).unwrap_or_default();
                    let fine = aim.held & FINE != 0;
                    let rate = if manual && !optical && pad.slew_rate == goto_pad::RATE_AUTO {
                        if !fine {
                            36.
                        } else if aim.is_grabbing() {
                            6.
                        } else {
                            3.
                        }
                    } else if manual && fine && pad.slew_rate == goto_pad::RATE_AUTO {
                        // Preserve the manual mount's 12:1 fine drive until a preset is chosen.
                        EQ_MOTOR_SLEW_DEG_S / 12.
                    } else if fine {
                        EQ_MOTOR_FINE_DEG_S
                    } else {
                        pad.slew_rate().deg_per_sec()
                    };
                    aim.slew_at(input.right, input.ahead, rate, seconds);
                }
                if manual && (input.look_left != 0. || input.look_up != 0.) {
                    aim.nudge(-input.look_left, input.look_up);
                }
            }
            if (aim.view == 2 || aim.view == VIEW_CAMERA) && input.focus_delta != 0.0 {
                let scale = if aim.held & FINE != 0 { 0.2 } else { 1.0 };
                aim.focus_mm = (aim.focus_mm + input.focus_delta * scale)
                    .clamp(items::FOCUS_MIN_MM, items::FOCUS_MAX_MM);
            }
            if aim.pressed & WIDE != 0 {
                if aim.view == 3 {
                    let origin = aim.flags & SIGHT_ORIGIN;
                    aim.flags &= !SIGHT_ORIGIN;
                    aim.view = if origin == AIM_FROM_TERMINAL {
                        if aim.has_cmos() { VIEW_CAMERA } else { 2 }
                    } else if origin == AIM_FROM_GRAB {
                        VIEW_GRAB
                    } else if aim.has_finder != 0 {
                        1
                    } else if aim.has_cmos() {
                        VIEW_CAMERA
                    } else if aim.eyepiece != 0 {
                        2
                    } else {
                        VIEW_GRAB
                    };
                } else {
                    aim.flags &= !SIGHT_ORIGIN;
                    aim.flags |= match aim.view {
                        VIEW_GRAB => AIM_FROM_GRAB,
                        2 | VIEW_CAMERA => AIM_FROM_TERMINAL,
                        _ => 0,
                    };
                    aim.view = 3;
                }
            }
            if aim.pressed & USE != 0 {
                aim.flags &= !SIGHT_ORIGIN;
                aim.view = match aim.view {
                    1 => {
                        if aim.has_cmos() {
                            VIEW_CAMERA
                        } else if aim.eyepiece != 0 {
                            2
                        } else {
                            3
                        }
                    }
                    2 | VIEW_CAMERA => {
                        if aim.has_finder != 0 {
                            1
                        } else {
                            3
                        }
                    }
                    VIEW_GRAB => {
                        if aim.has_finder != 0 {
                            1
                        } else if aim.has_cmos() {
                            VIEW_CAMERA
                        } else if aim.eyepiece != 0 {
                            2
                        } else {
                            3
                        }
                    }
                    _ => {
                        if aim.has_finder != 0 {
                            1
                        } else if aim.has_cmos() {
                            VIEW_CAMERA
                        } else if aim.eyepiece != 0 {
                            2
                        } else {
                            VIEW_GRAB
                        }
                    }
                };
            }
            if aim.pressed & LEAVE != 0 {
                aim.flags &= !SIGHT_ORIGIN;
                aim.view = 0;
            }
        }
        world.insert(player, aim);
    }
}
