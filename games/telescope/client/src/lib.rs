//! Telescope Simulator. Walk-in house, light-pollution & dark-adaptation loop,
//! free-form physical gear simulator, and optical eyepiece + focuser views.
mod audio;
mod catalogue;
mod foliage;
mod gear;
mod grips;
mod house_props;
mod paper;
mod patio_props;
mod yard;

use das_client::{Action, Camera, Controls, Models, Page, Session, View};
use das_entity::{Entity, World};
use das_math::{Quat, Vec3, atan2, cos, exp, powf, sin, tan};
use das_movement::{Legs, Walker, eyes, eyes_after};
use das_physics::{Space, What, layer};
use das_place::Spot;
use das_render::{Light, Pack, Puff, PuffKind, Scene, named};
use std::collections::VecDeque;
use std::collections::hash_map::DefaultHasher;
use std::f32::consts::TAU;
use std::fmt::Write as _;
use std::hash::{Hash, Hasher};
use telescope_shared::{
    Aim, BEARING, CLUTCH, CROUCH, CROUCH_EYES, CROUCH_TRANSITION_S, FINE, GUIDE, GuideCommand, HEADLAMP,
    Input, LASER, LEAVE, Observing, REMOVE, STAND_EYES, TargetInfo, Telescope, USE, VIEW_BINOS, VIEW_CAMERA,
    VIEW_EQ_AIM, VIEW_EQ_BALANCE, VIEW_EQ_LEVEL, VIEW_EQ_POLAR, VIEW_EQ_TILT, VIEW_GRAB, VIEW_PAD,
    VIEW_WORKBENCH, WIDE, WorldTarget,
    astro_cam::{self, ExposurePreset, ObservatoryProgress, QualityGrade},
    eq_sim::{self, EqSetup},
    fasteners::{self, FastenerId, RigFasteners},
    goto_pad::{self, AlignmentMode, GotoPad, PadKey, PadNotice, PadScreen},
    guide,
    house_life::{self, BinocularsState, CURTAINS, HouseLife, SeatId},
    house_state::{
        DOOR_BACK_L, DOOR_BACK_R, DOOR_SHED_L, DOOR_SHED_R, DOORS as HOUSE_DOORS, HouseDoors, HouseLights,
        HouseToys, LIGHT_PORCH, LIGHT_STRINGS, SHED_SWITCH_INDEX, SHED_WHITE, SWITCHES, TOY_COUNT, Zone,
        zone_at,
    },
    inspect_target, inspect_target_from_eye,
    items::{
        self, GearItem, ItemAction, PART_ALTAZ_HEAD, PART_BAHTINOV, PART_BARLOW_2X, PART_BIG_TUB_8,
        PART_BURROW_127, PART_CMOS_CAMERA, PART_COUNT, PART_CW5, PART_CW5_2, PART_CW15, PART_CW25,
        PART_DOB_BASE, PART_EQ_HEAD, PART_EYEPIECE_6, PART_EYEPIECE_9, PART_EYEPIECE_13, PART_EYEPIECE_20,
        PART_EYEPIECE_32, PART_EYEPIECE_40, PART_FILTER_MOON, PART_FILTER_UHC, PART_FINDER_850,
        PART_HAND_PAD, PART_HARMONIC_HEAD, PART_LARKSPUR_80, PART_MERIDIAN_8, PART_RED_DOT,
        PART_STAR_DIAGONAL, PART_TRIPOD, STATE_CARRIED, STATE_FITTED, STATE_HOME, STATE_LOOSE,
    },
    lessons::{self, LessonKind},
    logbook,
    optics_sim::{
        self, FILTER_MOON, FILTER_NONE, FILTER_UHC, GOTO_ABORTED, GOTO_ARRIVED, GOTO_OBSTRUCTED,
        GOTO_UNBALANCED, LOCK_SCREWS_TOTAL, RigOptics,
    },
    pad_key_to_u8,
    repair_sim::{self, CradleState, JobStage, UpgradeId, UpgradeTree, WorkshopState},
    seasons::{self, MoonMode, NightConfig, NightPreset},
    sky::{self, DEG, Optic, SkyState, equatorial},
    sky_events::{self, IssCountdown},
    tools::{self, FieldTools},
    tools_compass_held, tools_compass_owned, tools_flashlight, tools_flashlight_owned, tools_lesson,
};

const YARD_FOV: f32 = 1.152;
const INSPECT_ZOOM_FOV: f32 = 0.384;
const POLAR_SCOPE_FIELD: f32 = 6.0 * DEG;
const POLAR_SCOPE_FOV: f32 = 7.2 * DEG;
/// Polaris's exact J2000 coordinates matching `client/data/stars.bin` (α UMi, mag 1.96).
const POLARIS_J2000_RA_RAD: f32 = 37.946_262 * DEG;
const POLARIS_J2000_DEC_RAD: f32 = 89.264_045 * DEG;

/// Exact SVG reticle target coordinates `(tx, ty)` in `viewBox="-100 -100 200 200"` user units
/// where Polaris lands at `0.00°` polar alignment error, matching `SkyState`'s 2020 precession,
/// 1600 m atmospheric refraction, and perspective tangent projection identically.
pub fn polar_scope_target_svg(sky: &SkyState) -> (f32, f32) {
    let cam = Quat::facing(EqSetup::true_ncp(), Vec3::Y);
    let polaris_world = sky.to_world(equatorial(POLARIS_J2000_RA_RAD, POLARIS_J2000_DEC_RAD));
    let cx = polaris_world.dot(cam.right());
    let cy = polaris_world.dot(cam.up());
    let cz = polaris_world.dot(cam.forward()).max(1e-4);
    let tan_half_field = tan(POLAR_SCOPE_FIELD * 0.5);
    (100.0 * (cx / cz) / tan_half_field, -100.0 * (cy / cz) / tan_half_field)
}

const ACTIONS: &[Action] = &[
    Action { name: "ahead", says: "Walk ahead or aim up", keys: &["KeyW", "ArrowUp"] },
    Action { name: "back", says: "Walk back or aim down", keys: &["KeyS", "ArrowDown"] },
    Action { name: "left", says: "Go left", keys: &["KeyA", "ArrowLeft"] },
    Action { name: "right", says: "Go right", keys: &["KeyD", "ArrowRight"] },
    Action { name: "crouch", says: "Crouch / stand", keys: &["KeyC"] },
    Action { name: "zoom", says: "Inspect zoom", keys: &["Mouse2", "MouseRight"] },
    Action { name: "use", says: "Use / pick up / fit", keys: &["KeyE"] },
    Action { name: "remove", says: "Take off / disassemble", keys: &["KeyX"] },
    Action { name: "clutch", says: "Lock / unlock EQ clutches", keys: &["KeyR"] },
    Action { name: "wide", says: "Sight along the tube", keys: &["KeyV"] },
    Action { name: "leave", says: "Drop item / exit view", keys: &["KeyQ"] },
    Action { name: "fine", says: "Fine aim / microfocus", keys: &["ShiftLeft", "ShiftRight"] },
    Action { name: "chart", says: "Constellation lines", keys: &["KeyN"] },
    Action { name: "focus_in", says: "Focus in", keys: &["BracketLeft"] },
    Action { name: "focus_out", says: "Focus out", keys: &["BracketRight"] },
    Action { name: "slew_slower", says: "Slower mount slew", keys: &["Minus"] },
    Action { name: "slew_faster", says: "Faster mount slew", keys: &["Equal"] },
    Action { name: "headlamp", says: "Headlamp (red / white / off)", keys: &["KeyL"] },
    Action { name: "flashlight", says: "Red LED flashlight", keys: &["KeyF"] },
    Action { name: "compass", says: "Pocket brass compass", keys: &["KeyK"] },
    Action { name: "binoculars", says: "10×50 binoculars", keys: &["KeyB"] },
    Action { name: "laser", says: "Green laser pointer", keys: &["KeyT"] },
    Action { name: "goto", says: "GoTo slew to selected target", keys: &["KeyG"] },
    Action { name: "guide", says: "Field Guide & logbook", keys: &["Tab"] },
];

#[derive(Clone, Copy)]
struct PreviousAudio {
    lights_mask: u32,
    shed_mode: u32,
    door_bits: u32,
    view: u32,
    focus_mm: f32,
    gear_states: [u32; PART_COUNT],
    dob_cap_on: bool,
    toys: HouseToys,
    headlamp_owned: bool,
    headlamp_mode: u32,
    laser_on: bool,
    flashlight_owned: bool,
    flashlight_on: bool,
    compass_owned: bool,
    compass_held: bool,
    logged_mask: u64,
    fasteners: [f32; fasteners::FASTENER_COUNT],
    polar_bump_err: f32,
    goto_active: bool,
    goto_status: u8,
    filter_32: u8,
    filter_9: u8,
    watch_open: bool,
    eq_level: (f32, f32),
    eq_polar: (f32, f32),
    observation_sequence: u8,
    pad_notice: u8,
    pad_screen: u8,
    curtain_bits: u8,
    fridge_open_target: bool,
    duck_squeaks: u32,
    floodlight_trips: u32,
    binoculars_state: u8,
    collim_knobs: [i32; 3],
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum GuideTab {
    #[default]
    Sky,
    Gear,
    Nights,
    Workshop,
    Club,
    Keys,
}

impl GuideTab {
    const fn id(self) -> &'static str {
        match self {
            Self::Sky => "sky",
            Self::Gear => "gear",
            Self::Nights => "nights",
            Self::Workshop => "workshop",
            Self::Club => "club",
            Self::Keys => "keys",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum TitleMode {
    #[default]
    Free,
    Dob,
    Eq,
}

const LATCHED_BUTTONS: &[(&str, u32)] = &[
    ("leave", LEAVE),
    ("wide", WIDE),
    ("remove", REMOVE),
    ("clutch", CLUTCH),
    ("headlamp", HEADLAMP),
    ("laser", LASER),
    ("guide", GUIDE),
    ("crouch", CROUCH),
];
/// Pure edge-triggered action bits (never held as continuous modifiers like `FINE` or `CLUTCH`).
const EDGE_ONLY_BUTTONS: u32 = USE | LEAVE | WIDE | REMOVE | HEADLAMP | LASER | GUIDE | CROUCH;

impl TitleMode {
    const fn as_u32(self) -> u32 {
        match self {
            Self::Free => 0,
            Self::Dob => 1,
            Self::Eq => 2,
        }
    }

    const fn description(self) -> &'static str {
        match self {
            Self::Free => {
                "Explore the house, turn off lights, assemble any telescope, and log 36 real targets at your own pace."
            }
            Self::Dob => {
                "Carry the Borealis Dobsonian base, Borealis Big Tub 8″, 8×50 finder, and TeleVew 32 mm eyepiece out to the patio for first light."
            }
            Self::Eq => {
                "Level the Cloud-Watcher tripod, balance the 5 kg counterweight on the EQ5, polar-align on Polaris, and track with the Wilson Optics Larkspur 80."
            }
        }
    }

    const fn start_toast(self) -> Option<&'static str> {
        match self {
            Self::Free => None,
            Self::Dob => {
                Some("First Night: head out to the shed for the Borealis Dobsonian base & Big Tub 8″")
            }
            Self::Eq => Some(
                "Equatorial Setup: carry the Cloud-Watcher tripod, EQ5 head & Wilson Optics Larkspur 80 from the shed",
            ),
        }
    }
}

#[derive(Default)]
struct HudMemo {
    prompt_cleared: bool,
    prompt_key: Option<u64>,
    corner_shown: Option<bool>,
    corner_hints: Vec<(&'static str, &'static str)>,
    note_key: Option<(u64, &'static str)>,
    iris_active: bool,
    iris_alpha_q: i32,
    focus_vernier_mounted: Option<bool>,
    focus_vernier_key: (i32, i32, i32, bool, i32, bool),
    red_dot_q: i32,
    diameter_bits: u32,
    obs_mini_active: Option<bool>,
    obs_mini_key: u64,
    watch_key: Option<(u32, i32, i32, u32, u32, u32)>,
    guide_was_open: bool,
    guide_deferred_tabs: bool,
    guide_left_key: Option<u64>,
    guide_targets_key: Option<u64>,
    guide_gear_key: Option<u64>,
    guide_nights_key: Option<u64>,
    guide_workshop_key: Option<u64>,
    guide_club_key: Option<u64>,
    dbg_was_open: bool,
    dbg_deferred_targets: bool,
    dbg_last_ui_now: f64,
    dbg_state_key: Option<u64>,
    dbg_targets_key: Option<u64>,
    diag_json_buf: String,
    cam_key: Option<u64>,
    workbench_key: Option<u64>,
    pad_key: Option<u64>,
    optic_hint_key: Option<u64>,
}

fn hash_key<T: Hash>(value: &T) -> u64 {
    let mut hasher = DefaultHasher::new();
    value.hash(&mut hasher);
    hasher.finish()
}

fn write_json_escaped(out: &mut String, s: &str) {
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {}
            c => out.push(c),
        }
    }
    out.push('"');
}

/// Track each base pack through its first upload. Later detail requests can
/// refill the upload queue, but must never send the loading bar backwards.
struct OpeningScene {
    waiting: Vec<Pack>,
    total: usize,
}

impl OpeningScene {
    fn update(&mut self, page: &mut Page) {
        let before = self.waiting.len();
        self.waiting.retain(|pack| !pack.is_whole() || pack.has_waiting());
        let left = self.waiting.len();
        if left == before {
            return;
        }
        let loaded = self.total - left;
        let words = if left == 0 {
            "Adjusting to the dark".to_owned()
        } else {
            format!("Loading the yard · {loaded:02} / {}", self.total)
        };
        page.set("scene_loading", words);
        page.set("scene_loaded", (loaded as f32 / self.total as f32).to_string());
    }
}

pub struct TelescopeView {
    reader: paper::Reader,
    consume_use: bool,
    opening: Option<OpeningScene>,
    left: f32,
    up: f32,
    focus: f32,
    catalogue: catalogue::Catalogue,
    foliage: foliage::Foliage,
    yard: yard::Yard,
    house_props: house_props::HouseProps,
    patio_props: patio_props::PatioProps,
    patio_props_pack: Pack,
    gear: gear::Gear,
    audio: audio::Soundscape,
    observing_log: logbook::ObservingLog,
    constellations: bool,
    title_open: bool,
    guided_assist: bool,
    help_open: bool,
    mouse_captured: bool,
    has_started: bool,
    title_mode: TitleMode,
    guide_open: bool,
    guide_tab: GuideTab,
    debug_open: bool,
    pad_open: bool,
    workbench_open: bool,
    cam_open: bool,
    red_dot_brightness: f32,
    watch_open: bool,
    commands: VecDeque<GuideCommand>,
    toast_text: String,
    toast_kind: &'static str,
    toast_timer: f32,
    before: f64,
    last_focus_sound: f64,
    last_bolt_sound: f64,
    focus_hud_timer: f32,
    vib_amp: f32,
    vib_phase: f32,
    prev_tube_aim: Option<(u32, f32, f32)>,
    prev_slew_speed: f32,
    manual_slew_active: bool,
    prev_manual_slew: bool,
    crouch_t: f32,
    grab_t: f32,
    zoom_t: f32,
    aspect: f32,
    zoom_held: bool,
    pending_buttons: u32,
    pending_uses: u32,
    last_sent_buttons: u32,
    pending_focus_in: bool,
    pending_focus_out: bool,
    smooth_elapsed: Option<f64>,
    last_server_elapsed: f32,
    server_elapsed_stall_s: f32,
    smooth_eq_az_deg: Option<f32>,
    smooth_eq_lat_deg: Option<f32>,
    last_rep_eq_az: f32,
    last_rep_eq_lat: f32,
    eq_rep_stall_s: f32,
    eq_input_right: f32,
    eq_input_ahead: f32,
    eq_fine_held: bool,
    seat_blend_smooth: f32,
    last_seat: SeatId,
    last_target: TargetInfo,
    doors_smooth: Option<[f32; 7]>,
    smooth_grab_cam: Option<(Vec3, Quat)>,
    smooth_focus_mm: Option<f32>,
    last_focus_optic: (u32, u32),
    prev_view_for_fade: u32,
    view_fade_t: f32,
    frame_ms_ring: [f32; 120],
    frame_ms_len: usize,
    frame_ms_head: usize,
    last_snap_now: f64,
    snap_interval_ms: f32,
    last_diag_json_now: f64,
    last_debug_target: Option<usize>,
    last_mount_aim: Option<(f32, f32)>,
    mount_angular_speed_deg_s: f32,
    hud: HudMemo,
    previous: Option<PreviousAudio>,
}

impl Default for TelescopeView {
    fn default() -> Self {
        Self {
            reader: Default::default(),
            consume_use: false,
            opening: None,
            left: 0.0,
            up: 0.0,
            focus: 0.0,
            catalogue: catalogue::Catalogue::default(),
            foliage: foliage::Foliage::default(),
            yard: yard::Yard::default(),
            house_props: house_props::HouseProps::default(),
            patio_props: patio_props::PatioProps::default(),
            patio_props_pack: Pack::default(),
            gear: gear::Gear::default(),
            audio: audio::Soundscape::default(),
            observing_log: logbook::ObservingLog::new(),
            constellations: false,
            title_open: false,
            guided_assist: false,
            help_open: false,
            mouse_captured: false,
            has_started: true,
            title_mode: TitleMode::Free,
            guide_open: false,
            guide_tab: GuideTab::Sky,
            debug_open: false,
            pad_open: false,
            workbench_open: false,
            cam_open: false,
            red_dot_brightness: 0.65,
            watch_open: false,
            commands: VecDeque::new(),
            toast_text: String::new(),
            toast_kind: "",
            toast_timer: 0.0,
            before: 0.0,
            last_focus_sound: 0.0,
            last_bolt_sound: -1.0,
            focus_hud_timer: 0.0,
            vib_amp: 0.0,
            vib_phase: 0.0,
            prev_tube_aim: None,
            prev_slew_speed: 0.0,
            manual_slew_active: false,
            prev_manual_slew: false,
            crouch_t: 0.0,
            grab_t: 0.0,
            zoom_t: 0.0,
            aspect: 16. / 9.,
            zoom_held: false,
            pending_buttons: 0,
            pending_uses: 0,
            last_sent_buttons: 0,
            pending_focus_in: false,
            pending_focus_out: false,
            smooth_elapsed: None,
            last_server_elapsed: 0.0,
            server_elapsed_stall_s: 0.0,
            smooth_eq_az_deg: None,
            smooth_eq_lat_deg: None,
            last_rep_eq_az: 0.0,
            last_rep_eq_lat: eq_sim::SITE_LAT_DEG,
            eq_rep_stall_s: 0.0,
            eq_input_right: 0.0,
            eq_input_ahead: 0.0,
            eq_fine_held: false,
            seat_blend_smooth: 0.0,
            last_seat: SeatId::None,
            last_target: TargetInfo::default(),
            doors_smooth: None,
            smooth_grab_cam: None,
            smooth_focus_mm: None,
            last_focus_optic: (0, 0),
            prev_view_for_fade: 0,
            view_fade_t: 0.0,
            frame_ms_ring: [0.0; 120],
            frame_ms_len: 0,
            frame_ms_head: 0,
            last_snap_now: 0.0,
            snap_interval_ms: 50.0,
            last_diag_json_now: -1.0,
            last_debug_target: None,
            last_mount_aim: None,
            mount_angular_speed_deg_s: 0.0,
            hud: HudMemo {
                iris_alpha_q: -1,
                red_dot_q: -1,
                diameter_bits: u32::MAX,
                dbg_last_ui_now: -1.0,
                ..HudMemo::default()
            },
            previous: None,
        }
    }
}

fn wrap_deg_180(deg: f32) -> f32 {
    let mut d = (deg + 180.0).rem_euclid(360.0) - 180.0;
    if d <= -180.0 {
        d += 360.0;
    }
    d
}

impl TelescopeView {
    pub fn deep_pack(&self) -> Pack {
        self.catalogue.deep.clone()
    }

    pub fn gear_pack(&self) -> Pack {
        self.gear.pack()
    }

    pub fn eq_gear_pack(&self) -> Pack {
        self.gear.eq_pack()
    }

    pub fn accessories_pack(&self) -> Pack {
        self.gear.accessories_pack()
    }

    pub fn arms_pack(&self) -> Pack {
        self.gear.arms_pack()
    }

    pub fn fasteners_pack(&self) -> Pack {
        self.gear.fasteners_pack()
    }

    pub fn workshop_pack(&self) -> Pack {
        self.gear.workshop_pack()
    }

    pub fn burrow_pack(&self) -> Pack {
        self.gear.burrow_pack()
    }

    pub fn observatory_gear_pack(&self) -> Pack {
        self.gear.observatory_gear_pack()
    }

    pub fn harmonic_pack(&self) -> Pack {
        self.gear.harmonic_pack()
    }

    pub fn yard_extras_pack(&self) -> Pack {
        self.yard.extras_pack()
    }

    /// Projects glass-smooth 60 FPS `(azimuth_deg, latitude_deg)` for `VIEW_EQ_AIM` and `VIEW_EQ_TILT`,
    /// shared identically by `camera(...)` and `show(...)` so swinging or pitching the EQ mount moves
    /// smoothly every single frame with zero 20 Hz server-tick stair-stepping.
    fn preview_smooth_eq(&self, world: &World, aim_view: u32, now: f64) -> Option<(f32, f32, f32, f32, f32)> {
        if !matches!(aim_view, VIEW_EQ_AIM | VIEW_EQ_TILT) {
            return None;
        }
        let eq = items::eq_setup(world)?;
        let dt = if self.before > 0.0 { (now - self.before).clamp(0.0, 0.1) as f32 } else { 0.0 };
        let rep_az = eq.azimuth_deg();
        let rep_lat = eq.latitude_deg();
        let stall_s = if self.smooth_eq_az_deg.is_none()
            || wrap_deg_180(rep_az - self.last_rep_eq_az).abs() > 1e-4
            || (rep_lat - self.last_rep_eq_lat).abs() > 1e-4
        {
            0.0
        } else {
            (self.eq_rep_stall_s + dt).min(0.15)
        };
        let az_vel = if aim_view == VIEW_EQ_AIM && self.eq_input_right.abs() > 1e-4 {
            self.eq_input_right * if self.eq_fine_held { 6.0 } else { 32.0 }
        } else {
            0.0
        };
        let lat_vel = if aim_view == VIEW_EQ_TILT && self.eq_input_ahead.abs() > 1e-4 {
            self.eq_input_ahead * if self.eq_fine_held { 2.0 } else { 12.0 }
        } else {
            0.0
        };

        let smooth_az = match self.smooth_eq_az_deg {
            Some(prev_az) if wrap_deg_180(rep_az - prev_az).abs() <= 35.0 => {
                if az_vel.abs() > 1e-4 {
                    let step = az_vel * dt;
                    let pred = wrap_deg_180(prev_az + step);
                    let target = wrap_deg_180(rep_az + az_vel * stall_s);
                    let err = wrap_deg_180(target - pred);
                    let alpha = 1.0 - exp(-dt * 6.0);
                    let max_corr = step.abs() * 0.25 + 1e-4;
                    let corr = (err * alpha).clamp(-max_corr, max_corr);
                    wrap_deg_180(pred + corr)
                } else {
                    let err = wrap_deg_180(rep_az - prev_az);
                    if err.abs() < 0.004 {
                        rep_az
                    } else {
                        wrap_deg_180(prev_az + err * (1.0 - exp(-dt * 24.0)))
                    }
                }
            }
            _ => rep_az,
        };
        let smooth_lat = match self.smooth_eq_lat_deg {
            Some(prev_lat) if (rep_lat - prev_lat).abs() <= 20.0 => {
                if lat_vel.abs() > 1e-4 {
                    let step = lat_vel * dt;
                    let pred = (prev_lat + step).clamp(eq_sim::LAT_MIN_DEG, eq_sim::LAT_MAX_DEG);
                    let target =
                        (rep_lat + lat_vel * stall_s).clamp(eq_sim::LAT_MIN_DEG, eq_sim::LAT_MAX_DEG);
                    let err = target - pred;
                    let alpha = 1.0 - exp(-dt * 6.0);
                    let max_corr = step.abs() * 0.25 + 1e-4;
                    let corr = (err * alpha).clamp(-max_corr, max_corr);
                    (pred + corr).clamp(eq_sim::LAT_MIN_DEG, eq_sim::LAT_MAX_DEG)
                } else {
                    let err = rep_lat - prev_lat;
                    if err.abs() < 0.004 {
                        rep_lat
                    } else {
                        (prev_lat + err * (1.0 - exp(-dt * 24.0)))
                            .clamp(eq_sim::LAT_MIN_DEG, eq_sim::LAT_MAX_DEG)
                    }
                }
            }
            _ => rep_lat,
        };
        Some((smooth_az, smooth_lat, rep_az, rep_lat, stall_s))
    }

    fn preview_seat_blend(&self, world: &World, now: f64) -> (f32, SeatId) {
        let life =
            world.only::<HouseLife>().and_then(|e| world.get::<HouseLife>(e).copied()).unwrap_or_default();
        let dt = if self.before > 0.0 { (now - self.before).clamp(0.0, 0.1) as f32 } else { 0.0 };
        let seat = if life.is_seated() { life.seat() } else { self.last_seat };
        let goal = if life.is_seated() { 1.0 } else { 0.0 };
        let step = house_life::SEAT_BLEND_SPEED * dt;
        let next = if self.seat_blend_smooth < goal {
            (self.seat_blend_smooth + step).min(goal)
        } else {
            (self.seat_blend_smooth - step).max(goal)
        };
        (next.clamp(0.0, 1.0), seat)
    }

    fn preview_grab_camera(
        &self,
        world: &World,
        me: Entity,
        place: Entity,
        ground_y: f32,
        aim: Aim,
        now: f64,
    ) -> (Vec3, Quat) {
        let (raw_pos, raw_turn) = grab_camera_pose(world, me, place, ground_y, aim);
        let dt = if self.before > 0.0 { (now - self.before).clamp(0.0, 0.1) as f32 } else { 0.0 };
        match self.smooth_grab_cam {
            Some((prev_pos, prev_turn)) if dt > 0.0 => {
                let alpha = 1.0 - exp(-dt * 14.0);
                (prev_pos.blend(raw_pos, alpha), prev_turn.blend(raw_turn, alpha))
            }
            Some((prev_pos, prev_turn)) => (prev_pos, prev_turn),
            None => (raw_pos, raw_turn),
        }
    }

    pub fn smooth_elapsed(&self) -> Option<f64> {
        self.smooth_elapsed
    }

    /// Projects continuous client-side sky elapsed time for the current frame (`now`), shared
    /// identically by `camera(...)` and `show(...)` so passive locked EQ tracking stays sub-pixel
    /// locked to the sky with zero 20 Hz server-tick stair-stepping.
    fn preview_smooth_elapsed(&self, world: &World, now: f64) -> (f64, f32, f32) {
        let dt = if self.before > 0.0 { (now - self.before).clamp(0.0, 0.1) as f32 } else { 0.0 };
        let Some(root) = world.only::<HouseLights>() else {
            return (
                self.smooth_elapsed.unwrap_or(0.0),
                self.last_server_elapsed,
                self.server_elapsed_stall_s,
            );
        };
        let lights = world.get_or_default::<HouseLights>(root);
        let server_elapsed = f64::from(lights.elapsed);
        let stall_s =
            if self.smooth_elapsed.is_none() || (lights.elapsed - self.last_server_elapsed).abs() > 1e-5 {
                0.0
            } else {
                self.server_elapsed_stall_s + dt
            };
        let rate = if stall_s > 0.25 { 0.0_f32 } else { sky::TIME_SCALE };
        let smooth = match self.smooth_elapsed {
            Some(prev) if (server_elapsed - prev).abs() <= 1.5 => {
                if rate == 0.0 {
                    prev
                } else {
                    let step = f64::from(rate * dt);
                    let target = server_elapsed + f64::from(rate * (stall_s - 0.025));
                    let alpha = f64::from(1.0 - exp(-dt * 1.2));
                    let max_corr = step * 0.08 + 1e-4;
                    let corr = ((target - (prev + step)) * alpha).clamp(-max_corr, max_corr);
                    prev + step + corr
                }
            }
            _ => {
                if rate > 0.0 && server_elapsed > 1.0 {
                    server_elapsed + f64::from(rate * (stall_s - 0.025))
                } else {
                    server_elapsed
                }
            }
        };
        (smooth.clamp(0.0, f64::from(tools::MAX_NIGHT_ELAPSED_S)), lights.elapsed, stall_s)
    }

    pub fn story_pack(&self) -> Pack {
        self.reader.pack.clone()
    }

    pub fn patio_props_pack(&self) -> Pack {
        self.patio_props_pack.clone()
    }

    pub fn observing_log(&self) -> &logbook::ObservingLog {
        &self.observing_log
    }

    pub fn settle_vibration_rad(&self) -> f32 {
        self.vib_amp
    }

    pub fn set_title_open(&mut self, open: bool) {
        self.title_open = open;
    }

    /// Shared preference for optional observing and story hints.
    pub fn guided_assist(&self) -> bool {
        self.guided_assist
    }

    pub fn is_mouse_free(&self) -> bool {
        self.reader.open()
            || self.title_open
            || self.guide_open
            || self.debug_open
            || self.pad_open
            || self.workbench_open
            || self.cam_open
    }

    pub fn is_debug_open(&self) -> bool {
        self.debug_open
    }

    fn start_or_resume(&mut self) {
        self.title_open = false;
        if !self.has_started {
            self.has_started = true;
            self.commands.push_back(GuideCommand::SetLesson(self.title_mode.as_u32()));
            if self.guided_assist
                && let Some(msg) = self.title_mode.start_toast()
            {
                self.set_toast(msg, 4.5, "");
            }
        }
    }

    fn clear_accumulated_motion(&mut self) {
        self.left = 0.0;
        self.up = 0.0;
        self.focus = 0.0;
        self.pending_focus_in = false;
        self.pending_focus_out = false;
        self.eq_input_right = 0.0;
        self.eq_input_ahead = 0.0;
    }

    pub fn red_dot_brightness(&self) -> f32 {
        self.red_dot_brightness
    }

    // The yard camera and interaction ray share the walking frame.
    fn standing_eye(&self, session: &Session<Telescope>, body: &Spot, now: f64) -> Option<Spot> {
        let (world, me) = (&session.world, session.me);
        let legs = Legs { eyes: self.eye_height(), ..*world.get::<Legs>(me)? };
        let mut spot = eyes_after(body, world.get::<Walker>(me)?, &legs, self.left, self.up);
        let (seat_blend, seat) = self.preview_seat_blend(world, now);
        if seat_blend > 1e-4 && seat.is_seated() {
            let eased = seat_blend * seat_blend * (3.0 - 2.0 * seat_blend);
            let pose = house_life::seat_pose(seat);
            spot.at = spot.at.narrow().blend(pose.eye_world_pos(), eased).wide();
        }
        Some(spot)
    }

    fn eye_height(&self) -> f32 {
        STAND_EYES + (CROUCH_EYES - STAND_EYES) * self.crouch_t
    }

    fn yard_fov(&self) -> f32 {
        YARD_FOV + (INSPECT_ZOOM_FOV - YARD_FOV) * self.zoom_t
    }

    fn set_toast(&mut self, text: impl Into<String>, duration_s: f32, kind: &'static str) {
        self.toast_text = text.into();
        self.toast_kind = kind;
        self.toast_timer = duration_s;
    }
}

fn tube_display_name(kind: u32) -> &'static str {
    match kind {
        PART_LARKSPUR_80 => "Wilson Optics Larkspur 80",
        PART_BURROW_127 => "Cloud-Watcher Burrow 127",
        PART_MERIDIAN_8 => "Solestron Meridian 8″",
        _ => "Borealis Big Tub 8″",
    }
}

fn short_name(kind: u32) -> &'static str {
    match kind {
        PART_DOB_BASE => "Borealis Dobsonian rocker base",
        PART_BIG_TUB_8 => "Borealis Big Tub 8″",
        PART_FINDER_850 => "8×50 finder",
        PART_EYEPIECE_32 => "TeleVew 32 mm eyepiece",
        PART_EYEPIECE_9 => "TeleVew 9 mm eyepiece",
        PART_EYEPIECE_40 => "TeleVew 40 mm eyepiece",
        PART_EYEPIECE_20 => "TeleVew 20 mm Plössl eyepiece",
        PART_EYEPIECE_13 => "TeleVew 13 mm 82° eyepiece",
        PART_EYEPIECE_6 => "TeleVew 6 mm eyepiece",
        PART_BARLOW_2X => "TeleVew 2× Barlow lens",
        PART_BAHTINOV => "Bahtinov focus mask",
        PART_TRIPOD => "Cloud-Watcher steel tripod",
        PART_EQ_HEAD => "Cloud-Watcher EQ5 mount",
        PART_HARMONIC_HEAD => "ZKO HM5 Harmonic Mount",
        PART_ALTAZ_HEAD => "Cloud-Watcher AZ5 Alt-Az mount",
        PART_CW5 => "Cloud-Watcher 5 kg counterweight",
        PART_CW5_2 => "Cloud-Watcher 5 kg counterweight #2",
        PART_CW25 => "Cloud-Watcher 2.5 kg counterweight",
        PART_CW15 => "Cloud-Watcher 1.5 kg counterweight",
        PART_LARKSPUR_80 => "Wilson Optics Larkspur 80",
        PART_BURROW_127 => "Cloud-Watcher Burrow 127 Mak-Cass",
        PART_MERIDIAN_8 => "Solestron Meridian 8″ SCT",
        PART_STAR_DIAGONAL => "TeleVew 90° Star Diagonal",
        PART_CMOS_CAMERA => "ZKO ZKI533 Cooled CMOS/IR camera",
        PART_FILTER_MOON => "OptoWide ND25 Moon filter",
        PART_FILTER_UHC => "OptoWide UHC Nebula filter",
        PART_HAND_PAD => "GoTo hand controller",
        PART_RED_DOT => "Red-Dot reflex finder",
        _ => "equipment",
    }
}

fn fit_verb(kind: u32) -> &'static str {
    match kind {
        PART_BIG_TUB_8 | PART_EQ_HEAD | PART_HARMONIC_HEAD | PART_ALTAZ_HEAD | PART_LARKSPUR_80
        | PART_BURROW_127 | PART_MERIDIAN_8 => "fit",
        PART_FINDER_850 | PART_RED_DOT | PART_BAHTINOV | PART_CW5 | PART_CW5_2 | PART_CW25 | PART_CW15 => {
            "attach"
        }
        PART_FILTER_MOON | PART_FILTER_UHC => "thread",
        PART_HAND_PAD => "plug",
        _ => "insert",
    }
}

/// Normalize values that round to `-0.00` at 2 decimal places into positive `0.0`.
/// Guards both `(v * 100.0).round() == 0.0` AND `v.abs() <= 0.005` because `-0.005_f32` is
/// `-0.004999999888...` in IEEE-754 and formats as `"-0.00"` under `{:.2}`.
fn clean_zero_2(v: f32) -> f32 {
    if !v.is_finite() || (v * 100.0).round() == 0.0 || v.abs() <= 0.005 { 0.0 } else { v }
}

/// Normalize values that round to `-0.0` at 1 decimal place into positive `0.0`.
fn clean_zero_1(v: f32) -> f32 {
    if !v.is_finite() || (v * 10.0).round() == 0.0 || v.abs() < 0.05 { 0.0 } else { v }
}

/// Normalize values that round to `-0` at 0 decimal places into positive `0.0`.
fn clean_zero_0(v: f32) -> f32 {
    if !v.is_finite() || v.round() == 0.0 || v.abs() <= 0.5 { 0.0 } else { v }
}

fn fmt_torque_nm(v: f32) -> String {
    let c = clean_zero_2(v);
    if c == 0.0 { "0.00 N·m".to_owned() } else { format!("{c:+.2} N·m") }
}

fn fmt_signed_cm(m: f32) -> String {
    let cm = clean_zero_1(m * 100.0);
    if cm == 0.0 { "0.0 cm".to_owned() } else { format!("{cm:+.1} cm") }
}

fn fmt_signed_deg_1(deg: f32) -> String {
    let d = clean_zero_1(deg);
    if d == 0.0 { "0.0°".to_owned() } else { format!("{d:+.1}°") }
}

fn fmt_deg_2(deg: f32) -> String {
    format!("{:.2}°", clean_zero_2(deg))
}

fn fmt_deg_1(deg: f32) -> String {
    format!("{:.1}°", clean_zero_1(deg))
}

fn fmt_signed_temp_1(c: f32) -> String {
    let t = clean_zero_1(c);
    if t == 0.0 { "0.0°C".to_owned() } else { format!("{t:+.1}°C") }
}

fn fmt_signed_temp_0(c: f32) -> String {
    let t = clean_zero_0(c);
    if t == 0.0 { "0°C".to_owned() } else { format!("{t:+.0}°C") }
}

fn format_cw_discs(discs: &[(f32, f32)]) -> String {
    if discs.is_empty() {
        return "0 kg — add counterweights".to_owned();
    }
    let total: f32 = discs.iter().map(|&(m, _)| m).sum();
    let parts: Vec<String> =
        discs
            .iter()
            .map(|&(m, _)| {
                if (m - m.round()).abs() < 0.05 { format!("{}", m.round() as i32) } else { format!("{m:.1}") }
            })
            .collect();
    format!("{} kg ({total:.1} kg)", parts.join(" + "))
}

fn format_mount_payload(mount_kind: u32, payload_kg: f32) -> String {
    let limit = items::mount_max_payload_kg(mount_kind);
    let payload = clean_zero_2(payload_kg);
    if items::is_harmonic_mount(mount_kind) {
        format!("{payload:.2} / {limit:.1} kg ZKO HM5 — Zero CW Needed!")
    } else if mount_kind == PART_EQ_HEAD {
        format!("{payload:.2} / {limit:.1} kg EQ5 GEM")
    } else if mount_kind == PART_ALTAZ_HEAD {
        format!("{payload:.2} / {limit:.1} kg AZ5")
    } else {
        format!("{payload:.2} / {limit:.1} kg")
    }
}

fn capitalize_first(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        Some(c) => format!("{}{}", c.to_uppercase(), chars.as_str()),
        None => String::new(),
    }
}

fn bortle_class(sqm: f32) -> u8 {
    if sqm >= 21.99 {
        1
    } else if sqm >= 21.89 {
        2
    } else if sqm >= 21.69 {
        3
    } else if sqm >= 20.49 {
        4
    } else if sqm >= 19.50 {
        5
    } else if sqm >= 18.94 {
        6
    } else if sqm >= 18.38 {
        7
    } else if sqm >= 17.80 {
        8
    } else {
        9
    }
}

fn remove_verb(kind: u32) -> String {
    match kind {
        PART_BIG_TUB_8 => "Lift Borealis Big Tub 8″ off base".to_owned(),
        PART_FINDER_850 => "Take off 8×50 finder".to_owned(),
        PART_EYEPIECE_32 => "Take out TeleVew 32 mm eyepiece".to_owned(),
        PART_EYEPIECE_9 => "Take out TeleVew 9 mm eyepiece".to_owned(),
        PART_EYEPIECE_40 => "Take out TeleVew 40 mm eyepiece".to_owned(),
        PART_EYEPIECE_20 => "Take out TeleVew 20 mm eyepiece".to_owned(),
        PART_EYEPIECE_13 => "Take out TeleVew 13 mm 82° eyepiece".to_owned(),
        PART_EYEPIECE_6 => "Take out TeleVew 6 mm eyepiece".to_owned(),
        PART_STAR_DIAGONAL => "Take out TeleVew 90° Star Diagonal".to_owned(),
        PART_CMOS_CAMERA => "Take out ZKO ZKI533 Cooled CMOS/IR camera".to_owned(),
        PART_BARLOW_2X => "Take out TeleVew 2× Barlow lens".to_owned(),
        PART_BAHTINOV => "Take off Bahtinov focus mask".to_owned(),
        PART_TRIPOD => "Pick up Cloud-Watcher tripod".to_owned(),
        PART_EQ_HEAD => "Take off Cloud-Watcher EQ5 mount".to_owned(),
        PART_HARMONIC_HEAD => "Take off ZKO HM5 Harmonic Mount".to_owned(),
        PART_ALTAZ_HEAD => "Take off Cloud-Watcher AZ5 mount".to_owned(),
        PART_CW5 => "Take off Cloud-Watcher 5 kg counterweight".to_owned(),
        PART_CW5_2 => "Take off Cloud-Watcher 5 kg counterweight #2".to_owned(),
        PART_CW25 => "Take off Cloud-Watcher 2.5 kg counterweight".to_owned(),
        PART_CW15 => "Take off Cloud-Watcher 1.5 kg counterweight".to_owned(),
        PART_LARKSPUR_80 => "Lift Wilson Optics Larkspur 80 off mount".to_owned(),
        PART_BURROW_127 => "Lift Cloud-Watcher Burrow 127 off mount".to_owned(),
        PART_MERIDIAN_8 => "Lift Solestron Meridian 8″ off mount".to_owned(),
        PART_FILTER_MOON => "Unscrew OptoWide ND25 Moon filter".to_owned(),
        PART_FILTER_UHC => "Unscrew OptoWide UHC Nebula filter".to_owned(),
        PART_HAND_PAD => "Unplug GoTo hand controller".to_owned(),
        PART_RED_DOT => "Take off Red-Dot reflex finder".to_owned(),
        _ => format!("Pick up {}", short_name(kind)),
    }
}

fn remove_phrase(kind: u32) -> String {
    match kind {
        PART_BIG_TUB_8 => "X lift Borealis Big Tub 8″ off base".to_owned(),
        PART_FINDER_850 => "X take off 8×50 finder".to_owned(),
        PART_EYEPIECE_32 => "X take out TeleVew 32 mm eyepiece".to_owned(),
        PART_EYEPIECE_9 => "X take out TeleVew 9 mm eyepiece".to_owned(),
        PART_EYEPIECE_40 => "X take out TeleVew 40 mm eyepiece".to_owned(),
        PART_EYEPIECE_20 => "X take out TeleVew 20 mm eyepiece".to_owned(),
        PART_EYEPIECE_13 => "X take out TeleVew 13 mm 82° eyepiece".to_owned(),
        PART_EYEPIECE_6 => "X take out TeleVew 6 mm eyepiece".to_owned(),
        PART_STAR_DIAGONAL => "X take out TeleVew 90° Star Diagonal".to_owned(),
        PART_CMOS_CAMERA => "X take out ZKO ZKI533 Cooled CMOS/IR camera".to_owned(),
        PART_BARLOW_2X => "X take out TeleVew 2× Barlow lens".to_owned(),
        PART_BAHTINOV => "X take off Bahtinov focus mask".to_owned(),
        PART_TRIPOD => "X pick up Cloud-Watcher tripod".to_owned(),
        PART_EQ_HEAD => "X take off Cloud-Watcher EQ5 mount".to_owned(),
        PART_HARMONIC_HEAD => "X take off ZKO HM5 Harmonic Mount".to_owned(),
        PART_ALTAZ_HEAD => "X take off Cloud-Watcher AZ5 mount".to_owned(),
        PART_CW5 => "X take off Cloud-Watcher 5 kg counterweight".to_owned(),
        PART_CW5_2 => "X take off Cloud-Watcher 5 kg counterweight #2".to_owned(),
        PART_CW25 => "X take off Cloud-Watcher 2.5 kg counterweight".to_owned(),
        PART_CW15 => "X take off Cloud-Watcher 1.5 kg counterweight".to_owned(),
        PART_LARKSPUR_80 => "X lift Wilson Optics Larkspur 80 off mount".to_owned(),
        PART_BURROW_127 => "X lift Cloud-Watcher Burrow 127 off mount".to_owned(),
        PART_MERIDIAN_8 => "X lift Solestron Meridian 8″ off mount".to_owned(),
        PART_FILTER_MOON => "X unscrew OptoWide ND25 Moon filter".to_owned(),
        PART_FILTER_UHC => "X unscrew OptoWide UHC Nebula filter".to_owned(),
        PART_HAND_PAD => "X unplug GoTo hand controller".to_owned(),
        PART_RED_DOT => "X take off Red-Dot reflex finder".to_owned(),
        _ => format!("X pick up {}", short_name(kind)),
    }
}

#[derive(Default)]
struct PromptParts {
    flat: String,
    key: String,
    verb: String,
    sec_key: String,
    sec_verb: String,
    drop_verb: String,
}

impl PromptParts {
    fn is_empty(&self) -> bool {
        self.key.is_empty() && self.verb.is_empty()
    }
}

fn build_prompt(
    world: &World,
    lights: HouseLights,
    doors: &HouseDoors,
    toys: &HouseToys,
    house_life: &HouseLife,
    tools: FieldTools,
    target: TargetInfo,
) -> PromptParts {
    let kind_of = |e: Entity| world.get::<GearItem>(e).map_or(PART_DOB_BASE, |g| g.kind);
    let drop_tag = if target.drop.is_some() { "Drop in front".to_owned() } else { String::new() };

    if let Some(primary) = target.primary {
        match primary {
            WorldTarget::Workbench => {
                return PromptParts {
                    flat: "E open shed workbench repair shop".to_owned(),
                    key: "E".to_owned(),
                    verb: "Open shed workbench repair shop".to_owned(),
                    ..PromptParts::default()
                };
            }
            WorldTarget::CollimKnob(idx) => {
                let knob_num = usize::from(idx) + 1;
                let deg = usize::from(idx) * 120;
                let verb = format!("Turn mirror collimation knob #{knob_num} ({deg}°) CW");
                let sec_verb = format!("Turn knob #{knob_num} CCW");
                return PromptParts {
                    flat: format!("E {verb} · X {sec_verb}"),
                    key: "E".to_owned(),
                    verb,
                    sec_key: "X".to_owned(),
                    sec_verb,
                    ..PromptParts::default()
                };
            }
            WorldTarget::Curtain(idx) => {
                let room = CURTAINS.get(idx).map_or("window", |c| c.room);
                let closed = house_life.is_curtain_target_closed(idx);
                let verb = if closed {
                    format!("Open {room} curtains")
                } else {
                    format!("Draw {room} curtains shut")
                };
                return PromptParts {
                    flat: format!("E {verb}"),
                    key: "E".to_owned(),
                    verb,
                    drop_verb: drop_tag,
                    ..PromptParts::default()
                };
            }
            WorldTarget::Seat(raw) => {
                let seat = SeatId::from_u8(raw);
                let verb = if seat == SeatId::BedroomBed {
                    "Lie down on bedroom bed".to_owned()
                } else {
                    format!("Sit on {}", seat.label())
                };
                return PromptParts {
                    flat: format!("E {verb}"),
                    key: "E".to_owned(),
                    verb,
                    ..PromptParts::default()
                };
            }
            WorldTarget::Fridge => {
                let verb = if house_life.fridge_open_target {
                    "Close fridge door".to_owned()
                } else {
                    "Open fridge door".to_owned()
                };
                return PromptParts {
                    flat: format!("E {verb}"),
                    key: "E".to_owned(),
                    verb,
                    ..PromptParts::default()
                };
            }
            WorldTarget::RubberDuck => {
                return PromptParts {
                    flat: "E squeeze rubber duck".to_owned(),
                    key: "E".to_owned(),
                    verb: "Squeeze rubber duck".to_owned(),
                    ..PromptParts::default()
                };
            }
            WorldTarget::Binoculars => {
                let (flat, verb) = if house_life.binoculars_state() == BinocularsState::OnCoffeeTable {
                    ("E pick up 10×50 binoculars", "Pick up 10×50 binoculars")
                } else {
                    ("E put 10×50 binoculars back on coffee table", "Put 10×50 binoculars back")
                };
                return PromptParts {
                    flat: flat.to_owned(),
                    key: "E".to_owned(),
                    verb: verb.to_owned(),
                    ..PromptParts::default()
                };
            }
            WorldTarget::Fastener(raw) => {
                if let Some(id) = FastenerId::from_u8(raw) {
                    let fast = items::rig_fasteners(world).unwrap_or_default();
                    let label = id.label();
                    if id.is_lever() {
                        let want_lock = !fast.is_target_tight(id);
                        let verb =
                            if want_lock { format!("Lock {label}") } else { format!("Unlock {label}") };
                        let (sec_key, sec_verb) = if !want_lock {
                            ("X".to_owned(), format!("Unlock {label}"))
                        } else {
                            (String::new(), String::new())
                        };
                        return PromptParts {
                            flat: format!("E {verb}"),
                            key: "E".to_owned(),
                            verb,
                            sec_key,
                            sec_verb,
                            ..PromptParts::default()
                        };
                    }
                    let p = fast.get(id);
                    let target_p = if fast.is_target_tight(id) { 1.0 } else { 0.0 };
                    let turning = (p - target_p).abs() > 0.01;
                    if turning {
                        let pct = (p * 100.0).round() as u32;
                        if fast.is_target_tight(id) {
                            let verb = format!("Tightening {label} ({pct}%)");
                            return PromptParts {
                                flat: verb.clone(),
                                key: "E".to_owned(),
                                verb,
                                sec_key: "X".to_owned(),
                                sec_verb: format!("Unscrew {label}"),
                                ..PromptParts::default()
                            };
                        }
                        let verb = format!("Unscrewing {label} ({pct}%)");
                        return PromptParts {
                            flat: verb.clone(),
                            key: "X".to_owned(),
                            verb,
                            sec_key: "E".to_owned(),
                            sec_verb: format!("Tighten {label}"),
                            ..PromptParts::default()
                        };
                    }
                    if p < fasteners::TIGHT_THRESHOLD {
                        let verb = format!("Tighten {label}");
                        return PromptParts {
                            flat: format!("E {verb}"),
                            key: "E".to_owned(),
                            verb,
                            ..PromptParts::default()
                        };
                    }
                    let verb = format!("Unscrew {label}");
                    if id.is_pier_bolt() {
                        return PromptParts {
                            flat: format!("X {verb}"),
                            key: "X".to_owned(),
                            verb,
                            ..PromptParts::default()
                        };
                    }
                    return PromptParts {
                        flat: format!("X {verb} · E Loosen {label}"),
                        key: "X".to_owned(),
                        verb,
                        sec_key: "E".to_owned(),
                        sec_verb: format!("Loosen {label}"),
                        ..PromptParts::default()
                    };
                }
            }
            WorldTarget::Switch(idx) => {
                if idx == SHED_SWITCH_INDEX {
                    let (flat, verb) = match lights.shed_mode {
                        2 => ("E switch shed light to red", "Switch shed light to red"),
                        1 => ("E turn shed light off", "Turn shed light off"),
                        _ => ("E turn shed light on", "Turn shed light on"),
                    };
                    return PromptParts {
                        flat: flat.to_owned(),
                        key: "E".to_owned(),
                        verb: verb.to_owned(),
                        drop_verb: drop_tag,
                        ..PromptParts::default()
                    };
                }
                if let Some(sw) = SWITCHES.get(idx as usize) {
                    let verb = if lights.is_on(sw.bit) { "turn off" } else { "turn on" };
                    return PromptParts {
                        flat: format!("E {verb} {}", sw.label),
                        key: "E".to_owned(),
                        verb: format!("{} {}", capitalize_first(verb), sw.label),
                        drop_verb: drop_tag,
                        ..PromptParts::default()
                    };
                }
            }
            WorldTarget::Door(idx) => {
                if let Some(door) = HOUSE_DOORS.get(idx) {
                    let verb = if doors.is_target_open(idx) { "close" } else { "open" };
                    return PromptParts {
                        flat: format!("E {verb} {}", door.name),
                        key: "E".to_owned(),
                        verb: format!("{} {}", capitalize_first(verb), door.name),
                        drop_verb: drop_tag,
                        ..PromptParts::default()
                    };
                }
            }
            WorldTarget::Toy(idx) => {
                let (flat, verb) = match idx {
                    0 => {
                        if toys.vinyl_playing {
                            ("E stop the record", "Stop the record")
                        } else {
                            ("E play the record", "Play the record")
                        }
                    }
                    1 => ("E ring the bell", "Ring the bell"),
                    2 => ("E jingle the keys", "Jingle the keys"),
                    3 => ("E grind the coffee mill", "Grind the coffee mill"),
                    4 => ("E wind the kitchen timer", "Wind the kitchen timer"),
                    5 => {
                        if toys.tin_open {
                            ("E close the biscuit tin", "Close the biscuit tin")
                        } else {
                            ("E open the biscuit tin", "Open the biscuit tin")
                        }
                    }
                    _ => ("E trigger the cuckoo clock", "Trigger the cuckoo clock"),
                };
                return PromptParts {
                    flat: flat.to_owned(),
                    key: "E".to_owned(),
                    verb: verb.to_owned(),
                    ..PromptParts::default()
                };
            }
            WorldTarget::Headlamp => {
                let (flat, verb) = if tools.headlamp_owned {
                    ("E hang headlamp back up", "Hang headlamp back up")
                } else {
                    ("E take headlamp", "Take headlamp")
                };
                return PromptParts {
                    flat: flat.to_owned(),
                    key: "E".to_owned(),
                    verb: verb.to_owned(),
                    ..PromptParts::default()
                };
            }
            WorldTarget::Flashlight => {
                let (flat, verb) = if tools_flashlight_owned(&tools) {
                    ("E put down red flashlight", "Put down red flashlight")
                } else {
                    ("E take red flashlight", "Take red flashlight")
                };
                return PromptParts {
                    flat: flat.to_owned(),
                    key: "E".to_owned(),
                    verb: verb.to_owned(),
                    ..PromptParts::default()
                };
            }
            WorldTarget::Compass => {
                let (flat, verb) = if tools_compass_owned(&tools) {
                    ("E put down brass compass", "Put down brass compass")
                } else {
                    ("E take brass compass", "Take brass compass")
                };
                return PromptParts {
                    flat: flat.to_owned(),
                    key: "E".to_owned(),
                    verb: verb.to_owned(),
                    ..PromptParts::default()
                };
            }
            WorldTarget::Item(action) => match action {
                ItemAction::PickUp(e) => {
                    let name = short_name(kind_of(e));
                    let (flat, sec_key, sec_verb) = if let Some(ItemAction::Remove(sub)) = target.secondary {
                        let k = kind_of(sub);
                        (format!("E pick up {name} · {}", remove_phrase(k)), "X".to_owned(), remove_verb(k))
                    } else {
                        (format!("E pick up {name}"), String::new(), String::new())
                    };
                    return PromptParts {
                        flat,
                        key: "E".to_owned(),
                        verb: format!("Pick up {name}"),
                        sec_key,
                        sec_verb,
                        ..PromptParts::default()
                    };
                }
                ItemAction::PutHome(e) => {
                    let kind = kind_of(e);
                    let name = short_name(kind);
                    let loc = if items::is_eyepiece(kind)
                        || items::is_filter(kind)
                        || kind == PART_BARLOW_2X
                        || kind == PART_FINDER_850
                    {
                        "case"
                    } else if matches!(
                        kind,
                        PART_BURROW_127 | PART_MERIDIAN_8 | PART_ALTAZ_HEAD | PART_HARMONIC_HEAD
                    ) {
                        "rack"
                    } else if kind == PART_HAND_PAD {
                        "shelf"
                    } else if matches!(
                        kind,
                        PART_DOB_BASE
                            | PART_TRIPOD
                            | PART_EQ_HEAD
                            | PART_CW5
                            | PART_CW5_2
                            | PART_CW25
                            | PART_CW15
                    ) {
                        "shed floor"
                    } else {
                        "workbench"
                    };
                    return PromptParts {
                        flat: format!("E put {name} back ({loc}) · Q drop in front"),
                        key: "E".to_owned(),
                        verb: format!("Put {name} back ({loc})"),
                        drop_verb: "Drop in front".to_owned(),
                        ..PromptParts::default()
                    };
                }
                ItemAction::PlaceBase { item, .. } | ItemAction::PlaceSurface { item, .. } => {
                    let name = short_name(kind_of(item));
                    return PromptParts {
                        flat: format!("E set down {name} here · Q drop in front"),
                        key: "E".to_owned(),
                        verb: format!("Set down {name} here"),
                        drop_verb: "Drop in front".to_owned(),
                        ..PromptParts::default()
                    };
                }
                ItemAction::Fit { item, parent } => {
                    let kind = kind_of(item);
                    let name = short_name(kind);
                    let (flat, ui_verb) = if items::is_filter(kind) {
                        let ep_name = short_name(kind_of(parent));
                        (
                            format!("E thread {name} onto {ep_name} · Q drop in front"),
                            format!("Thread {name} onto {ep_name}"),
                        )
                    } else if kind == PART_HAND_PAD {
                        (
                            "E plug GoTo hand controller into EQ mount · Q drop in front".to_owned(),
                            "Plug GoTo hand controller into EQ mount".to_owned(),
                        )
                    } else {
                        let verb = fit_verb(kind);
                        (
                            format!("E {verb} {name} · Q drop in front"),
                            format!("{} {name}", capitalize_first(verb)),
                        )
                    };
                    return PromptParts {
                        flat,
                        key: "E".to_owned(),
                        verb: ui_verb,
                        drop_verb: "Drop in front".to_owned(),
                        ..PromptParts::default()
                    };
                }
                ItemAction::SlewGoto(_) => {
                    let (flat, sec_key, sec_verb) = if let Some(ItemAction::Remove(sub)) = target.secondary {
                        let k = kind_of(sub);
                        (
                            format!("E open GoTo hand controller · {}", remove_phrase(k)),
                            "X".to_owned(),
                            remove_verb(k),
                        )
                    } else {
                        ("E open GoTo hand controller".to_owned(), String::new(), String::new())
                    };
                    return PromptParts {
                        flat,
                        key: "E".to_owned(),
                        verb: "Open GoTo hand controller".to_owned(),
                        sec_key,
                        sec_verb,
                        ..PromptParts::default()
                    };
                }
                ItemAction::GrabTube(_) => {
                    let (flat, sec_key, sec_verb) = if let Some(ItemAction::Remove(sub)) = target.secondary {
                        let k = kind_of(sub);
                        (
                            format!("E grab & aim telescope · {}", remove_phrase(k)),
                            "X".to_owned(),
                            remove_verb(k),
                        )
                    } else {
                        ("E grab & aim telescope".to_owned(), String::new(), String::new())
                    };
                    return PromptParts {
                        flat,
                        key: "E".to_owned(),
                        verb: "Grab & aim telescope".to_owned(),
                        sec_key,
                        sec_verb,
                        ..PromptParts::default()
                    };
                }
                ItemAction::LevelTripod(_) => {
                    let (flat, sec_key, sec_verb) = if let Some(ItemAction::Remove(sub)) = target.secondary {
                        let k = kind_of(sub);
                        (format!("E level tripod · {}", remove_phrase(k)), "X".to_owned(), remove_verb(k))
                    } else {
                        ("E level tripod".to_owned(), String::new(), String::new())
                    };
                    return PromptParts {
                        flat,
                        key: "E".to_owned(),
                        verb: "Level tripod".to_owned(),
                        sec_key,
                        sec_verb,
                        ..PromptParts::default()
                    };
                }
                ItemAction::BalanceEq(_) => {
                    let (flat, sec_key, sec_verb) = if let Some(ItemAction::Remove(sub)) = target.secondary {
                        let k = kind_of(sub);
                        (
                            format!("E slide counterweight (balance) · {}", remove_phrase(k)),
                            "X".to_owned(),
                            remove_verb(k),
                        )
                    } else {
                        ("E slide counterweight (balance)".to_owned(), String::new(), String::new())
                    };
                    return PromptParts {
                        flat,
                        key: "E".to_owned(),
                        verb: "Slide counterweight (balance)".to_owned(),
                        sec_key,
                        sec_verb,
                        ..PromptParts::default()
                    };
                }
                ItemAction::RoughNorth(_) | ItemAction::SetLatitude(_) | ItemAction::PolarAlign(_) => {
                    let tight = items::rig_fasteners(world).map_or_else(
                        || items::rig_optics(world).map_or(0, |o| o.screws_tight()),
                        |f| f.pier_bolts_tight(),
                    );
                    let (flat_main, ui_verb) = if tight < LOCK_SCREWS_TOTAL {
                        (
                            format!("Aim at each EQ pier bolt to tighten ({tight}/{LOCK_SCREWS_TOTAL})"),
                            format!("Aim at each EQ pier bolt to tighten ({tight}/{LOCK_SCREWS_TOTAL})"),
                        )
                    } else {
                        match action {
                            ItemAction::RoughNorth(_) => (
                                "E rough-align North (azimuth base)".to_owned(),
                                "Rough-align North (azimuth base)".to_owned(),
                            ),
                            ItemAction::SetLatitude(_) => (
                                "E set latitude on side dial".to_owned(),
                                "Set latitude on side dial".to_owned(),
                            ),
                            _ => (
                                "E look through polar scope".to_owned(),
                                "Look through polar scope".to_owned(),
                            ),
                        }
                    };
                    let (flat, sec_key, sec_verb) = if let Some(ItemAction::Remove(sub)) = target.secondary {
                        let k = kind_of(sub);
                        (format!("{flat_main} · {}", remove_phrase(k)), "X".to_owned(), remove_verb(k))
                    } else {
                        (flat_main, String::new(), String::new())
                    };
                    return PromptParts {
                        flat,
                        key: "E".to_owned(),
                        verb: ui_verb,
                        sec_key,
                        sec_verb,
                        ..PromptParts::default()
                    };
                }
                ItemAction::Observe(_) => {
                    if let Some(ItemAction::Remove(sub)) = target.secondary {
                        let sub_kind = kind_of(sub);
                        let (flat_verb, ui_verb) = if sub_kind == PART_CMOS_CAMERA {
                            (
                                "E open ZKO ZKI533 Cooled CMOS/IR camera",
                                "Open ZKO ZKI533 Cooled CMOS/IR camera",
                            )
                        } else if items::is_eyepiece(sub_kind)
                            || sub_kind == PART_BARLOW_2X
                            || sub_kind == PART_STAR_DIAGONAL
                            || items::is_filter(sub_kind)
                        {
                            ("E look through eyepiece", "Look through eyepiece")
                        } else if sub_kind == PART_FINDER_850 {
                            ("E look through 8×50 finder", "Look through 8×50 finder")
                        } else if sub_kind == PART_RED_DOT {
                            ("E look through Red-Dot finder", "Look through Red-Dot finder")
                        } else {
                            ("E look through telescope", "Look through telescope")
                        };
                        return PromptParts {
                            flat: format!("{flat_verb} · {}", remove_phrase(sub_kind)),
                            key: "E".to_owned(),
                            verb: ui_verb.to_owned(),
                            sec_key: "X".to_owned(),
                            sec_verb: remove_verb(sub_kind),
                            ..PromptParts::default()
                        };
                    }
                    return PromptParts {
                        flat: "E look through telescope".to_owned(),
                        key: "E".to_owned(),
                        verb: "Look through telescope".to_owned(),
                        ..PromptParts::default()
                    };
                }
                ItemAction::ToggleCap(tube) => {
                    let (flat, verb) = if items::tube_cap_on(world, tube) {
                        ("E take off dust cap", "Take off dust cap")
                    } else {
                        ("E put on dust cap", "Put on dust cap")
                    };
                    return PromptParts {
                        flat: flat.to_owned(),
                        key: "E".to_owned(),
                        verb: verb.to_owned(),
                        ..PromptParts::default()
                    };
                }
                ItemAction::Remove(e) => {
                    let k = kind_of(e);
                    return PromptParts {
                        flat: remove_phrase(k),
                        key: "X".to_owned(),
                        verb: remove_verb(k),
                        ..PromptParts::default()
                    };
                }
                ItemAction::Drop(e) => {
                    let name = short_name(kind_of(e));
                    return PromptParts {
                        flat: format!("Q drop {name} in front"),
                        key: "Q".to_owned(),
                        verb: format!("Drop {name} in front"),
                        ..PromptParts::default()
                    };
                }
            },
        }
    }

    if let Some(ItemAction::Remove(sub)) = target.secondary {
        let k = kind_of(sub);
        return PromptParts {
            flat: remove_phrase(k),
            key: "X".to_owned(),
            verb: remove_verb(k),
            ..PromptParts::default()
        };
    }
    if let Some(ItemAction::Drop(held)) = target.drop {
        let name = short_name(kind_of(held));
        return PromptParts {
            flat: format!("Q drop {name} in front"),
            key: "Q".to_owned(),
            verb: format!("Drop {name} in front"),
            ..PromptParts::default()
        };
    }
    PromptParts::default()
}

fn apply_prompt(page: &mut Page, parts: Option<&PromptParts>, action: &str) {
    if let Some(p) = parts.filter(|p| !p.is_empty()) {
        let has_sec = !p.sec_key.is_empty() && !p.sec_verb.is_empty();
        let has_drop = !p.drop_verb.is_empty();
        page.set("prompt", p.flat.as_str());
        page.set("prompt_key", p.key.as_str());
        page.set("prompt_verb", p.verb.as_str());
        page.set("prompt_sec_key", p.sec_key.as_str());
        page.set("prompt_sec_verb", p.sec_verb.as_str());
        page.set("prompt_drop_verb", p.drop_verb.as_str());
        page.show("prompt_has_sec", has_sec);
        page.show("prompt_has_drop", has_drop);
        page.show("prompt_has_both", has_sec && has_drop);
        page.show("prompt_has_more", has_sec || has_drop);
        page.set("prompt_action", action);
        page.show("prompt_show", !action.is_empty());
    } else {
        page.set("prompt", "");
        page.set("prompt_key", "");
        page.set("prompt_verb", "");
        page.set("prompt_sec_key", "");
        page.set("prompt_sec_verb", "");
        page.set("prompt_drop_verb", "");
        page.show("prompt_has_sec", false);
        page.show("prompt_has_drop", false);
        page.show("prompt_has_both", false);
        page.show("prompt_has_more", false);
        page.show("prompt_show", false);
        page.set("prompt_action", "");
    }
}

fn write_prompt_target_hash(world: &World, hasher: &mut DefaultHasher, target: TargetInfo) {
    let kind_of = |e: Entity| world.get::<GearItem>(e).map_or(PART_DOB_BASE, |g| g.kind);
    match target.primary {
        None => 0u8.hash(hasher),
        Some(WorldTarget::Workbench) => 1u8.hash(hasher),
        Some(WorldTarget::CollimKnob(idx)) => (2u8, idx).hash(hasher),
        Some(WorldTarget::Curtain(idx)) => (3u8, idx).hash(hasher),
        Some(WorldTarget::Seat(raw)) => (4u8, raw).hash(hasher),
        Some(WorldTarget::Fridge) => 5u8.hash(hasher),
        Some(WorldTarget::RubberDuck) => 6u8.hash(hasher),
        Some(WorldTarget::Binoculars) => 7u8.hash(hasher),
        Some(WorldTarget::Fastener(raw)) => {
            (8u8, raw).hash(hasher);
            if let Some(id) = FastenerId::from_u8(raw)
                && let Some(fast) = items::rig_fasteners(world)
            {
                let p = fast.get(id);
                let pct = (p * 100.0).round() as u32;
                let turning = (p - if fast.is_target_tight(id) { 1.0 } else { 0.0 }).abs() > 0.01;
                (fast.is_target_tight(id), pct, turning, p < fasteners::TIGHT_THRESHOLD).hash(hasher);
            }
        }
        Some(WorldTarget::Switch(idx)) => (9u8, idx).hash(hasher),
        Some(WorldTarget::Door(idx)) => (10u8, idx).hash(hasher),
        Some(WorldTarget::Toy(idx)) => (11u8, idx).hash(hasher),
        Some(WorldTarget::Headlamp) => 12u8.hash(hasher),
        Some(WorldTarget::Flashlight) => 13u8.hash(hasher),
        Some(WorldTarget::Compass) => 14u8.hash(hasher),
        Some(WorldTarget::Item(action)) => match action {
            ItemAction::PickUp(e) => (15u8, kind_of(e)).hash(hasher),
            ItemAction::PutHome(e) => (16u8, kind_of(e)).hash(hasher),
            ItemAction::PlaceBase { item, .. } => (17u8, kind_of(item)).hash(hasher),
            ItemAction::PlaceSurface { item, .. } => (18u8, kind_of(item)).hash(hasher),
            ItemAction::Fit { item, parent } => (19u8, kind_of(item), kind_of(parent)).hash(hasher),
            ItemAction::SlewGoto(_) => 20u8.hash(hasher),
            ItemAction::GrabTube(_) => 21u8.hash(hasher),
            ItemAction::LevelTripod(_) => 22u8.hash(hasher),
            ItemAction::BalanceEq(_) => 23u8.hash(hasher),
            ItemAction::RoughNorth(_) | ItemAction::SetLatitude(_) | ItemAction::PolarAlign(_) => {
                let tag = match action {
                    ItemAction::RoughNorth(_) => 24u8,
                    ItemAction::SetLatitude(_) => 25u8,
                    _ => 26u8,
                };
                let tight = items::rig_fasteners(world).map_or_else(
                    || items::rig_optics(world).map_or(0, |o| o.screws_tight()),
                    |f| f.pier_bolts_tight(),
                );
                (tag, tight).hash(hasher);
            }
            ItemAction::Observe(_) => 27u8.hash(hasher),
            ItemAction::ToggleCap(tube) => (28u8, items::tube_cap_on(world, tube)).hash(hasher),
            ItemAction::Remove(e) => (29u8, kind_of(e)).hash(hasher),
            ItemAction::Drop(e) => (30u8, kind_of(e)).hash(hasher),
        },
    }
    match target.secondary {
        Some(ItemAction::Remove(sub)) => (1u8, kind_of(sub)).hash(hasher),
        _ => 0u8.hash(hasher),
    }
    match target.drop {
        Some(ItemAction::Drop(held)) => (1u8, kind_of(held)).hash(hasher),
        _ => 0u8.hash(hasher),
    }
}

fn set_corner_hints(page: &mut Page, show: bool, hints: &[(&str, &str)]) {
    page.show("corner_show", show && !hints.is_empty());
    if show {
        page.list("corner_hints", hints.iter().map(|&(k, label)| [k.to_owned(), label.to_owned()]));
    }
}

fn set_note(page: &mut Page, text: &str, kind: &str) {
    page.show("note_show", !text.is_empty());
    page.set("note_text", text);
    page.set("note_kind", kind);
}

fn smoothstep01(x: f32) -> f32 {
    let t = x.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn lerp_vec3(a: Vec3, b: Vec3, t: f32) -> Vec3 {
    a + (b - a) * t.clamp(0.0, 1.0)
}

/// Deepens the dark-adapted night sky black point across Bortle 4→1 and lights-off states
/// while preserving warm Boulder Bortle-4 horizon glow, tree/hill silhouettes, smooth twilight
/// transitions, and untouched house/shed interior lighting.
fn apply_night_sky_atmosphere(
    scene: &mut Scene,
    sky: &SkyState,
    lamps: f32,
    adapt: f32,
    in_outdoor_zone: bool,
    outside_view: bool,
) {
    // Smoothly disable night deepening during twilight / daylight (`sun_alt > -3.4°`).
    let night_t = smoothstep01((-sky.sun.y - 0.06) / 0.18);
    if night_t <= 1e-4 {
        return;
    }

    let bortle_dark = smoothstep01((sky.night.sqm - 19.6) / 2.4);
    let rural_t = smoothstep01((sky.night.sqm - 21.1) / 0.85);
    let lights_off = smoothstep01(1.0 - lamps / 0.70);
    let moon_clear = smoothstep01(1.0 - sky.night.moonlight / 140.0);
    let adapt_t = adapt.clamp(0.0, 1.0);

    let velvet_t = night_t
        * (0.30 + 0.45 * bortle_dark + 0.25 * lights_off)
        * (0.65 + 0.35 * adapt_t)
        * (0.72 + 0.28 * moon_clear);

    // Deepen zenith from milky slate-blue toward rich velvet dark-indigo (Bortle 4)
    // and deep obsidian cosmos (Bortle 1-2).
    let base_above = Vec3::new(0.067, 0.115, 0.215);
    let deep_above = lerp_vec3(Vec3::new(0.012, 0.021, 0.052), Vec3::new(0.0045, 0.0085, 0.024), bortle_dark);
    scene.sky.above = lerp_vec3(base_above, deep_above, velvet_t);

    // Preserve a subtle warm urban horizon glow at Bortle 4 so trees & Front Range hills stay
    // crisply silhouetted, transitioning to a clean dark midnight horizon at Bortle 1-3 sites.
    let base_horizon = Vec3::new(0.24, 0.28, 0.41);
    let deep_horizon = lerp_vec3(Vec3::new(0.165, 0.150, 0.195), Vec3::new(0.048, 0.066, 0.118), rural_t);
    scene.sky.horizon = lerp_vec3(base_horizon, deep_horizon, velvet_t);

    if outside_view {
        // Sharper mountain transparency at dark sites; keep gentle atmospheric depth in town.
        scene.air.haze = 0.0012 * (1.0 - 0.50 * velvet_t * rural_t);
        let dark_haze = lerp_vec3(Vec3::new(0.42, 0.41, 0.52), Vec3::new(0.24, 0.30, 0.46), rural_t);
        scene.air.color = lerp_vec3(Vec3::new(0.74, 0.82, 1.0), dark_haze, velvet_t);

        // Only adjust global look black point / local exposure outdoors (Yard/Deck) so
        // house and shed interiors keep their exact bright, readable lighting.
        if in_outdoor_zone {
            let outdoor_dark = velvet_t * lights_off;
            scene.look.contrast = 1.07 + 0.06 * outdoor_dark;
            scene.look.even = 0.25 - 0.10 * outdoor_dark;
            scene.look.darkest = 0.032 + 0.014 * outdoor_dark;
            scene.look.glow = 0.045 - 0.010 * outdoor_dark;
        }
    }
}

/// Compact low-glare optical readout shown subtly during quiet distraction-free observing.
fn format_obs_mini_readout(
    optic: Optic,
    aim: Aim,
    active_filter: u8,
    defocus: f32,
    red_dot_brightness: f32,
    obs_prog: &ObservatoryProgress,
) -> String {
    let filter_tag = match active_filter {
        FILTER_MOON => " · ND25",
        FILTER_UHC => " · UHC",
        _ => "",
    };
    let mask_tag = if aim.has_bahtinov() { " · Bahtinov" } else { "" };
    let focus_tag = if defocus > 1.5 { " · soft focus" } else { "" };
    let track_tag = if aim.is_tracking() { " · tracking" } else { "" };
    match optic {
        Optic::Eye => "1× Sight".to_owned(),
        Optic::RedDot => format!("1× Red-Dot · LED {}%", (red_dot_brightness * 100.0).round() as u32),
        Optic::Binoculars => "10×50 Binoculars · 6.5°".to_owned(),
        Optic::Finder => "8×50 Finder · 7.0°".to_owned(),
        Optic::Plossl => format!("37.5× · 32 mm Plössl{filter_tag}{mask_tag}{focus_tag}"),
        Optic::Plossl9 => format!(
            "{}× · 9 mm Plössl{filter_tag}{mask_tag}{focus_tag}",
            logbook::ObservingLog::rounded_magnification(1200.0, 9.0, false)
        ),
        Optic::PlosslBarlow => format!(
            "{}× · 32 mm + 2×{filter_tag}{mask_tag}{focus_tag}",
            logbook::ObservingLog::rounded_magnification(1200.0, 32.0, true)
        ),
        Optic::Plossl9Barlow => format!(
            "{}× · 9 mm + 2×{filter_tag}{mask_tag}{focus_tag}",
            logbook::ObservingLog::rounded_magnification(1200.0, 9.0, true)
        ),
        Optic::Larkspur32 => format!("18.8× · 32 mm{filter_tag}{track_tag}{focus_tag}"),
        Optic::Larkspur9 => format!("66.7× · 9 mm{filter_tag}{track_tag}{focus_tag}"),
        Optic::Larkspur32Barlow => format!("37.5× · 32 mm + 2×{filter_tag}{track_tag}{focus_tag}"),
        Optic::Larkspur9Barlow => format!(
            "{}× · 9 mm + 2×{filter_tag}{track_tag}{focus_tag}",
            logbook::ObservingLog::rounded_magnification(600.0, 9.0, true)
        ),
        Optic::Custom { eyepiece_kind: ek, barlow, .. } => {
            let ep_short = match ek {
                PART_EYEPIECE_40 => "40 mm",
                PART_EYEPIECE_32 => "32 mm",
                PART_EYEPIECE_20 => "20 mm Plössl",
                PART_EYEPIECE_13 => "13 mm",
                PART_EYEPIECE_9 => "9 mm",
                PART_EYEPIECE_6 => "6 mm",
                _ => short_name(ek),
            };
            let barlow_str = if barlow { " + 2×" } else { "" };
            let power = optic.power();
            if (power - power.round()).abs() < 0.05 {
                format!("{:.0}× · {ep_short}{barlow_str}{filter_tag}{track_tag}{focus_tag}", power.round())
            } else {
                format!("{power:.1}× · {ep_short}{barlow_str}{filter_tag}{track_tag}{focus_tag}")
            }
        }
        Optic::Camera { .. } => {
            let mode = obs_prog.mode().label();
            let temp = fmt_signed_temp_0(obs_prog.sensor_temp_c);
            let stack_part = if obs_prog.sub_count > 0 {
                let live_tag = if obs_prog.stacking_active { " · stacking" } else { "" };
                format!(
                    "{} subs ({}s total) · {:.0}s preset · SNR {:.1} · {temp}{live_tag}",
                    obs_prog.sub_count,
                    obs_prog.total_exposure_s,
                    obs_prog.sub_exposure_s,
                    obs_prog.stack_snr
                )
            } else if obs_prog.stacking_active {
                format!("{:.0}s stacking · {temp}", obs_prog.sub_exposure_s)
            } else {
                format!("Live · {temp}")
            };
            format!("{mode} · {stack_part}{focus_tag}")
        }
    }
}

/// Concise, actionable optical alignment warning kept visible inside `#obs-mini` during quiet mode
/// so misaligned finders (e.g. `45′` off) or knocked Newtonian collimation are never silently hidden.
fn format_obs_mini_warning(optic: Optic, aim: Aim, active_tube_kind: u32, optics: &RigOptics) -> String {
    match optic {
        Optic::Finder | Optic::RedDot if !optics.is_finder_aligned() => {
            let err = optics.finder_error_arcmin();
            if err >= 10.0 {
                format!("Finder misaligned ({err:.0}′ off) · R+WASD to align")
            } else {
                format!("Finder misaligned ({err:.1}′ off) · R+WASD to align")
            }
        }
        _ if aim.view == 2 && active_tube_kind == PART_BIG_TUB_8 && !optics.is_collimated() => {
            format!("Mirror collimation ({:.1}′ off) · R+WASD to align", optics.collim_error_arcmin())
        }
        _ => String::new(),
    }
}

#[allow(clippy::too_many_arguments)]
fn populate_gear_tab(
    guided: bool,
    page: &mut Page,
    world: &World,
    aim: Aim,
    sky: &SkyState,
    optics: &RigOptics,
    field_tools: &FieldTools,
    night_cfg: NightConfig,
) {
    let is_fitted = |e: Option<Entity>| {
        e.is_some_and(|ent| world.get::<GearItem>(ent).is_some_and(|g| g.state == STATE_FITTED))
    };
    let dob = items::mounted_dob(world).or_else(|| items::find_kind(world, PART_BIG_TUB_8));
    let lark = items::find_kind(world, PART_LARKSPUR_80);
    let burrow = items::find_kind(world, PART_BURROW_127);
    let meridian = items::find_kind(world, PART_MERIDIAN_8);

    let tube_kind = if aim.view != 0 && !aim.is_eq_setup() && !aim.is_pad() && !aim.is_workbench() {
        aim.tube_kind()
    } else if is_fitted(meridian) {
        PART_MERIDIAN_8
    } else if is_fitted(burrow) {
        PART_BURROW_127
    } else if is_fitted(lark)
        && (lark.is_some_and(|e| {
            items::fitted_eyepiece(world, e).is_some() || items::fitted_camera(world, e).is_some()
        }) || !is_fitted(dob))
    {
        PART_LARKSPUR_80
    } else {
        PART_BIG_TUB_8
    };
    let active_tube = match tube_kind {
        PART_MERIDIAN_8 => meridian,
        PART_BURROW_127 => burrow,
        PART_LARKSPUR_80 => lark,
        _ => dob,
    };
    let is_dob = tube_kind == PART_BIG_TUB_8;
    let tube_fitted = is_fitted(active_tube);
    let fitted_ep = active_tube
        .and_then(|t| items::fitted_eyepiece(world, t))
        .and_then(|e| world.get::<GearItem>(e))
        .map(|g| g.kind);
    let has_cam = active_tube.is_some_and(|t| items::fitted_camera(world, t).is_some());
    let has_diag = active_tube.is_some_and(|t| items::fitted_diagonal(world, t).is_some());
    let has_barlow = active_tube.is_some_and(|t| items::fitted_barlow(world, t).is_some());
    let fitted_finder_kind = active_tube
        .and_then(|t| items::fitted_finder(world, t))
        .and_then(|e| world.get::<GearItem>(e))
        .map(|g| g.kind);
    let has_finder = fitted_finder_kind.is_some();
    let has_bahtinov = active_tube.is_some_and(|t| items::fitted_bahtinov(world, t).is_some());
    let cap_on = is_dob && active_tube.is_some_and(|t| items::tube_cap_on(world, t));

    let ep_kind = fitted_ep.unwrap_or(PART_EYEPIECE_32);
    let optic = if has_cam {
        Optic::Camera { tube_kind, barlow: has_barlow }
    } else {
        Optic::Custom { tube_kind, eyepiece_kind: ep_kind, barlow: has_barlow, diagonal: has_diag }
    };

    let aperture_mm = items::tube_aperture_mm(tube_kind);
    let focal_mm = items::tube_focal_mm(tube_kind);
    let (scope_name, specs) = match tube_kind {
        PART_LARKSPUR_80 => ("Wilson Optics Larkspur 80", "80 mm f/7.5 Achromatic Refractor · 600 mm FL"),
        PART_BURROW_127 => ("Cloud-Watcher Burrow 127", "127 mm f/11.8 Maksutov-Cassegrain · 1500 mm FL"),
        PART_MERIDIAN_8 => ("Solestron Meridian 8″", "203 mm f/10 Schmidt-Cassegrain · 2032 mm FL"),
        _ => ("Borealis Big Tub 8″", "203 mm f/6 Dobsonian · 1200 mm FL"),
    };
    let ep_fl = items::eyepiece_focal_mm(ep_kind).unwrap_or(32.0);
    let power = optic.power();
    let fov_deg = optic.field() / DEG;
    let moons_wide = fov_deg / 0.52;
    let exit_pupil = aperture_mm / power;
    let limit_mag = optic.limit(&sky.night);

    page.set("gear_scope_tag", if tube_fitted { "Mounted" } else { "In shed" });
    page.set("gear_scope_name", scope_name);
    page.set("gear_scope_specs", specs);
    if has_cam {
        page.set(
            "gear_power_formula",
            format!(
                "ZKO ZKI533 Prime Focus · {:.0} mm FL ({:.2}° FOV)",
                focal_mm * if has_barlow { 2.0 } else { 1.0 },
                fov_deg
            ),
        );
    } else if has_barlow {
        page.set("gear_power_formula", format!("{power:.1}× = {:.0} mm × 2 ÷ {:.0} mm", focal_mm, ep_fl));
    } else {
        page.set("gear_power_formula", format!("{power:.1}× = {:.0} mm ÷ {:.0} mm", focal_mm, ep_fl));
    }
    let ep_label = if has_cam {
        "ZKO ZKI533 Cooled CMOS/IR Camera (1.25\" nosepiece)".to_owned()
    } else if let Some(ek) = fitted_ep {
        format!("{} ({:.0}° AFOV)", short_name(ek), items::eyepiece_afov_deg(ek))
    } else {
        "None fitted (showing TeleVew 32 mm ref.)".to_owned()
    };
    page.set("gear_eyepiece", ep_label);
    page.set("gear_fov", format!("{fov_deg:.2}° ({moons_wide:.1} Moons wide)"));
    page.set("gear_exit_pupil", format!("{exit_pupil:.1} mm"));
    page.set("gear_limit", format!("Mag {limit_mag:.1}"));

    let active_filter = optics.filter_for(ep_kind);
    let mut acc = Vec::new();
    match fitted_finder_kind {
        Some(PART_RED_DOT) => acc.push("Red-Dot reflex finder"),
        Some(_) => acc.push("8×50 finder"),
        None => {}
    }
    if has_diag {
        acc.push("TeleVew 90° Star Diagonal");
    }
    if has_cam {
        acc.push("ZKO ZKI533 Cooled CMOS/IR Camera");
    }
    if has_barlow {
        acc.push("TeleVew 2× Barlow");
    }
    if has_bahtinov {
        acc.push("Bahtinov mask");
    }
    if active_filter == FILTER_MOON {
        acc.push("OptoWide ND25 Moon");
    } else if active_filter == FILTER_UHC {
        acc.push("OptoWide UHC Nebula");
    }
    if is_dob {
        acc.push(if cap_on { "Dust cap ON" } else { "Dust cap off" });
    }
    page.set(
        "gear_accessories",
        if acc.is_empty() { "Standard optical train".to_owned() } else { acc.join(" · ") },
    );

    // Optical alignment, seeing, thermal cooldown & dew
    let finder_err = optics.finder_error_arcmin();
    page.set(
        "gear_finder_align",
        if !has_finder {
            "No finder fitted (attach 8×50 or Red-Dot)".to_owned()
        } else if !guided {
            "Check against eyepiece".to_owned()
        } else if optics.is_finder_aligned() {
            format!("Aligned ✓ ({finder_err:.1}')")
        } else {
            format!("{finder_err:.1}' off (R+WASD in finder)")
        },
    );
    let collim_text = if !guided || world.only::<telescope_shared::Campaign>().is_some() {
        if is_dob { "Star test" } else { "Closed tube" }.to_owned()
    } else if !is_dob {
        "Factory aligned (closed-tube optics) ✓".to_owned()
    } else if optics.is_collimated() {
        format!("Collimated ✓ ({:.1}')", optics.collim_error_arcmin())
    } else {
        format!("{:.1}' off (R+WASD in eyepiece)", optics.collim_error_arcmin())
    };
    page.set("gear_collimation", collim_text);
    let site_see = items::observatory_progress(world).map_or(1.6, |o| o.site_spec().seeing_arcsec);
    let alt_sample = if aim.view != 0 && !aim.is_eq_setup() { aim.alt.max(10.0 * DEG) } else { 45.0 * DEG };
    let see = optics.total_seeing_with_weather(alt_sample, tube_kind, site_see, night_cfg.weather);
    let wm = night_cfg.weather_mode();
    page.set(
        "gear_seeing",
        format!(
            "{see:.1}\" {} · ΔT {} · Dew {:.0}%",
            wm.short_label(),
            fmt_signed_temp_1(optics.mirror_delta_c),
            optics.dew_fraction * 100.0
        ),
    );

    // Read-only per-eyepiece filter telemetry
    let filter_label = |code: u8| match code {
        FILTER_MOON => "OptoWide ND25 Moon filter threaded",
        FILTER_UHC => "OptoWide UHC Nebula filter threaded",
        _ => "No filter threaded",
    };
    page.set("gear_filter_32", filter_label(optics.filter_for(PART_EYEPIECE_32)));
    page.set("gear_filter_9", filter_label(optics.filter_for(PART_EYEPIECE_9)));

    // Read-only GoTo hand controller status
    let pad = items::goto_pad(world).unwrap_or_default();
    let eq_tube_ready = items::active_eq_tube(world).is_some();
    let align_tag = match pad.alignment_mode() {
        AlignmentMode::OneStar if !guided => "1-Star".to_owned(),
        AlignmentMode::TwoStar if !guided => "2-Star".to_owned(),
        AlignmentMode::Unaligned => "Unaligned (run 1-Star / 2-Star Align on pad)".to_owned(),
        AlignmentMode::OneStar => "1-Star Aligned ✓".to_owned(),
        AlignmentMode::TwoStar => {
            format!("2-Star Aligned ✓ (est. polar err {})", fmt_deg_2(pad.polar_error_est_deg))
        }
    };
    let active_eq = items::active_equatorial_head(world);
    let head_e = active_eq.map(|(e, _)| e);
    let head_kind = active_eq.map_or(PART_EQ_HEAD, |(_, g)| g.kind);
    let head_fitted = active_eq.is_some();
    let is_harmonic = active_eq.is_some_and(|(_, g)| items::is_harmonic_mount(g.kind));
    let goto_rate_deg = if is_harmonic {
        optics_sim::HARMONIC_GOTO_SLEW_RATE_DEG_S
    } else {
        optics_sim::EQ_GOTO_SLEW_RATE_DEG_S
    };
    let goto_status = if !optics.goto_plugged {
        "Unplugged (resting on west shed shelf by the door)".to_owned()
    } else if optics.goto_active {
        format!("Slewing at {goto_rate_deg}°/s… ({align_tag})")
    } else if pad.screen() == PadScreen::MeridianFlipPrompt {
        "Meridian flip / pier clash prompt active on hand controller".to_owned()
    } else if optics.goto_unbalanced() || pad.notice() == PadNotice::Unbalanced {
        "Halted — UNBALANCED! Add/slide counterweight on EQ shaft".to_owned()
    } else if optics.goto_status == GOTO_OBSTRUCTED {
        "Halted — tripod leg obstruction! Confirm flip on pad or slew manually".to_owned()
    } else if !eq_tube_ready {
        format!("Plugged ({align_tag}) · mount an optical tube on EQ head to slew")
    } else if !pad.is_aligned() {
        "Plugged · press G (or E on hand pad) for 1-Star / 2-Star alignment".to_owned()
    } else if let Some(spec) = field_tools.selected_spec() {
        format!("Plugged · {align_tag} · press G for {}", spec.name)
    } else {
        format!("Plugged · {align_tag} · press G or E on hand pad")
    };
    page.set("goto_status", goto_status);

    // Live Equatorial Mount status
    let tripod_fitted = is_fitted(items::find_kind(world, PART_TRIPOD));
    if let Some(eq) = items::eq_setup(world)
        && tripod_fitted
    {
        let tilt = eq.tilt_deg();
        let level_text = if !guided {
            "Spirit bubble".to_owned()
        } else if eq.is_level() {
            format!("Level ✓ ({})", fmt_deg_2(tilt))
        } else {
            format!("Tilt {} (press E on tripod)", fmt_deg_1(tilt))
        };
        page.set("eq_status_level", level_text);

        if head_fitted {
            page.set(
                "eq_status_mount",
                if is_harmonic {
                    "ZKO HM5 · Strain-Wave · 13.5 kg rated · Zero CW"
                } else {
                    "Cloud-Watcher EQ5 · 7.5 kg rated · Counterweighted"
                },
            );
            page.set(
                "eq_status_screws",
                if optics.are_screws_tight() {
                    format!("{LOCK_SCREWS_TOTAL}/{LOCK_SCREWS_TOTAL} tight ✓")
                } else {
                    format!(
                        "{}/{LOCK_SCREWS_TOTAL} tight (aim at each pier bolt & press E)",
                        optics.screws_tight()
                    )
                },
            );
            let eq_tube = head_e.and_then(|h| items::fitted_eq_tube(world, h));
            let eq_tube_kind =
                eq_tube.and_then(|t| world.get::<GearItem>(t)).map_or(PART_LARKSPUR_80, |g| g.kind);
            let tube_mass_kg = eq_tube.map_or(0.0, |t| items::tube_total_mass_kg(world, t));
            let discs = head_e.map_or_else(Vec::new, |h| items::fitted_cw_discs(world, h));
            let cw_label = format_cw_discs(&discs);
            let total_cw_kg: f32 = discs.iter().map(|&(m, _)| m).sum();
            let rec_kg = EqSetup::recommended_cw_kg(tube_mass_kg);
            let nm = eq.ra_imbalance_nm_discs(tube_mass_kg, &discs);
            let nm_str = fmt_torque_nm(nm);
            let payload_tag = format_mount_payload(head_kind, tube_mass_kg);
            let balance_text = if !guided {
                format!("{cw_label} · {payload_tag}")
            } else if is_harmonic {
                if eq_tube.is_some() {
                    format!("Zero CW ✓ ({payload_tag})")
                } else {
                    "Zero CW ✓ (0.00 / 13.5 kg ZKO HM5 — Zero CW Needed!)".to_owned()
                }
            } else if eq_tube.is_none() {
                format!("{cw_label} · {:.1} cm (mount OTA to balance)", clean_zero_1(eq.cw_pos * 100.0))
            } else if eq.is_balanced_discs(tube_mass_kg, &discs) {
                format!("Balanced ✓ ({nm_str} · {cw_label} · {payload_tag})")
            } else if total_cw_kg + 0.01 < rec_kg && nm > 0.0 {
                format!("{nm_str} tube-heavy ({cw_label} · rec ~{rec_kg:.1} kg)")
            } else if nm > 0.0 {
                format!("{nm_str} tube-heavy ({cw_label})")
            } else {
                format!("{nm_str} counterweight-heavy ({cw_label})")
            };
            page.set("eq_status_balance", balance_text);
            let eq_has_finder = eq_tube.is_some_and(|t| items::fitted_finder(world, t).is_some());
            let eq_has_barlow = eq_tube.is_some_and(|t| items::fitted_barlow(world, t).is_some());
            let eq_has_ep = eq_tube.is_some_and(|t| items::fitted_eyepiece(world, t).is_some());
            let eq_has_mask = eq_tube.is_some_and(|t| items::fitted_bahtinov(world, t).is_some());
            let eq_has_diag = eq_tube.is_some_and(|t| items::fitted_diagonal(world, t).is_some());
            let eq_has_cam = eq_tube.is_some_and(|t| items::fitted_camera(world, t).is_some());
            let dec_nm = optics.dec_torque_nm_full(
                eq_tube_kind,
                eq_has_finder,
                eq_has_barlow,
                eq_has_ep,
                eq_has_mask,
                eq_has_diag,
                eq_has_cam,
            );
            let dec_ok = optics.is_dec_balanced_full(
                eq_tube_kind,
                eq_has_finder,
                eq_has_barlow,
                eq_has_ep,
                eq_has_mask,
                eq_has_diag,
                eq_has_cam,
            );
            let dec_nm_str = fmt_torque_nm(dec_nm);
            let dec_cm_str = fmt_signed_cm(optics.dec_slide_m);
            page.set(
                "eq_status_dec",
                if eq_tube.is_none() {
                    "—".to_owned()
                } else if !guided {
                    dec_cm_str
                } else if dec_ok {
                    format!("Balanced ✓ ({dec_nm_str} · {dec_cm_str})")
                } else {
                    format!("{dec_nm_str} (A/D slide · {dec_cm_str})")
                },
            );
            page.set(
                "eq_status_clutches",
                if is_harmonic {
                    "Self-locking strain-wave (zero backlash · 24°/s GoTo)"
                } else if eq.clutches_locked() {
                    "Locked (sidereal tracking)"
                } else {
                    "Unlocked (free slew)"
                },
            );
            let err = eq.polar_error_deg();
            let drift = eq.tracking_drift_magnitude();
            let hdg = (eq.heading_deg().round() as i32).rem_euclid(360);
            let hdg_dir = guide::compass_abbrev(eq.heading_deg());
            let rough_text = if !guided {
                "Brass compass".to_owned()
            } else if eq.is_rough_north_set() {
                format!("{hdg:03}° {hdg_dir} ✓")
            } else {
                format!("{hdg:03}° {hdg_dir} → 000° N (aim at EQ base)")
            };
            page.set("eq_status_rough_north", rough_text);
            let lat = eq.latitude_deg();
            let lat_text = if !guided {
                fmt_deg_1(lat)
            } else if eq.is_latitude_set() {
                format!("{} ✓ (Boulder 40.0°)", fmt_deg_1(lat))
            } else {
                format!("{} → 40.0° (aim at side scale)", fmt_deg_1(lat))
            };
            page.set("eq_status_latitude", lat_text);
            let polar_text = if !guided {
                "Polar scope".to_owned()
            } else if eq.is_polar_aligned() {
                format!("{} ✓ · drift {:.1}\"/min", fmt_deg_2(err), clean_zero_1(drift))
            } else {
                format!("{} · drift {:.1}\"/min", fmt_deg_2(err), clean_zero_1(drift))
            };
            page.set("eq_status_polar", polar_text);
        } else {
            page.set("eq_status_mount", "Fit Cloud-Watcher EQ5 or ZKO HM5 head on tripod");
            page.set("eq_status_screws", "Fit EQ head on tripod");
            page.set("eq_status_rough_north", "—");
            page.set("eq_status_latitude", "—");
            page.set("eq_status_balance", "Fit EQ head on tripod");
            page.set("eq_status_dec", "—");
            page.set("eq_status_clutches", "—");
            page.set("eq_status_polar", "—");
        }
    } else {
        page.set("eq_status_mount", "Tripod in shed");
        page.set("eq_status_level", "Tripod in shed");
        page.set("eq_status_screws", "—");
        page.set("eq_status_rough_north", "—");
        page.set("eq_status_latitude", "—");
        page.set("eq_status_balance", "—");
        page.set("eq_status_dec", "—");
        page.set("eq_status_clutches", "—");
        page.set("eq_status_polar", "—");
    }
}

fn populate_workshop_tab(page: &mut Page, ws: &WorkshopState, guided: bool) {
    page.set("ws_wallet_summary", format!("{} cr · Rep {}", ws.credits, ws.reputation));
    page.set("ws_credits", format!("{} credits (Day {})", ws.credits, ws.day));
    page.set("ws_completed", format!("{} commissions completed", ws.completed_jobs));
    let active_job = if let Some(t) = ws.active_ticket() {
        let stage = match ws.stage() {
            JobStage::OnBench => "On bench",
            JobStage::ReadyForStarTest => "Ready for patio star-test",
            JobStage::VerifiedReadyForReturn if !guided => "Ready for return",
            JobStage::VerifiedReadyForReturn => "Star-test verified ✓ (ready for payout)",
            JobStage::Idle => "Idle",
        };
        format!("{} ({}) — {stage}", t.customer_name, t.tube_name)
    } else {
        "No active job — open workbench to accept a customer ticket".to_owned()
    };
    page.set("ws_active_job", active_job);

    let rows = UpgradeId::ALL.iter().skip(1).map(|&u| {
        let tree = match u.tree() {
            UpgradeTree::WorkshopTools => "Workshop Tool",
            UpgradeTree::PersonalObservatoryGear => "Observatory Gear",
        };
        let owned = ws.has_upgrade(u);
        let btn = if owned { "Owned ✓".to_owned() } else { format!("Buy · {} cr", u.cost()) };
        let mark = if owned { "owned" } else { "" };
        let action = if owned { String::new() } else { format!("shop_buy {}", u.as_u8()) };
        [u.name().to_owned(), tree.to_owned(), btn, mark.to_owned(), action]
    });
    page.list("shop_items", rows);
}

fn populate_club_tab(page: &mut Page, obs: &ObservatoryProgress) {
    page.set(
        "club_quest_progress",
        format!("{}/{} Quests", obs.completed_quest_count(), astro_cam::QUEST_COUNT),
    );
    let active = obs.site_spec();
    page.set(
        "club_active_site",
        format!(
            "Active site: {} ({}) · Bortle {} · SQM {:.2} · Seeing {:.2}\"",
            active.name, active.location, active.bortle, active.sqm, active.seeing_arcsec
        ),
    );

    let site_rows = astro_cam::SITES.iter().map(|spec| {
        let unlocked = obs.is_site_unlocked(spec.id);
        let is_here = obs.site() == spec.id;
        let meta = format!(
            "{} · Bortle {} · SQM {:.2} · Seeing {:.2}\"",
            spec.location, spec.bortle, spec.sqm, spec.seeing_arcsec
        );
        let (btn, mark, action) = if is_here {
            ("Active ✓".to_owned(), "active", String::new())
        } else if unlocked {
            ("Travel".to_owned(), "", format!("site_go {}", spec.id.as_u8()))
        } else if let Some(cost) = spec.unlock_cost_credits {
            (format!("Unlock {cost} cr"), "", format!("site_buy {}", spec.id.as_u8()))
        } else if let Some(q) = spec.unlock_quest {
            (format!("Quest: {}", q.spec().title), "", String::new())
        } else {
            ("Locked".to_owned(), "", String::new())
        };
        [spec.name.to_owned(), meta, btn, mark.to_owned(), action]
    });
    page.list("club_sites", site_rows);

    let quest_rows = astro_cam::QUESTS.iter().map(|q| {
        let done = obs.is_quest_completed(q.id);
        let site_note = q.unlocks_site.map_or_else(String::new, |s| format!(" · Unlocks {}", s.spec().name));
        let subtitle = format!("{}{site_note}", q.objective);
        let badge = if done { "✓ Done".to_owned() } else { format!("+{} cr", q.reward_credits) };
        let mark = if done { "done" } else { "" };
        [q.title.to_owned(), subtitle, badge, mark.to_owned()]
    });
    page.list("club_quests", quest_rows);
}

fn populate_workbench_overlay(page: &mut Page, ws: &WorkshopState, guided: bool) {
    page.set("wb_wallet_credits", format!("Wallet: {} cr", ws.credits));
    page.set("wb_wallet_jobs", format!("Jobs: {}", ws.completed_jobs));
    page.set("wb_wallet_rep", format!("Rep: {}", ws.reputation));
    page.set("wb_wallet_day", format!("Day {}", ws.day));

    let idle = ws.stage() == JobStage::Idle;
    page.show("wb_idle", idle);
    page.show("wb_active", !idle);
    page.set("wb_laser_state", if ws.laser_inserted && ws.laser_on { "on" } else { "off" });

    if idle {
        let rows = repair_sim::CUSTOMER_TICKETS.iter().map(|t| {
            let payout = t.base_credits + t.precision_bonus + t.star_test_bonus;
            [
                t.customer_name.to_owned(),
                format!("{} ({:.0} mm FL)", t.tube_name, t.focal_length_mm),
                t.complaint.to_owned(),
                format!("Accept · up to {payout} cr"),
                format!("wb_accept {}", t.id),
            ]
        });
        page.list("wb_tickets", rows);
        return;
    }

    if let Some(t) = ws.active_ticket() {
        page.set("wb_job_title", format!("{} · {}", t.customer_name, t.tube_name));
        page.set("wb_job_complaint", t.complaint);
    }
    let stage_txt = match (ws.stage(), ws.cradle()) {
        (JobStage::VerifiedReadyForReturn, _) if !guided => "Ready for return",
        (JobStage::ReadyForStarTest, CradleState::OnPatioForStarTest) if !guided => "On patio",
        (JobStage::ReadyForStarTest, _) if !guided => "On workbench cradle",
        (JobStage::VerifiedReadyForReturn, _) => "Star-test verified ✓ — collect payout",
        (_, CradleState::OnPatioForStarTest) => "On patio — run high-power night star-test",
        (_, CradleState::PrimaryRemoved) => "Primary mirror removed on pad",
        (JobStage::ReadyForStarTest, _) => "Bench faults fixed ✓ — remove laser & take to patio",
        _ => "On workbench cradle",
    };
    page.set("wb_job_stage", stage_txt);

    let diag = ws.bench_diagnostics();
    let rem_names: Vec<&str> = repair_sim::FaultKind::ALL
        .iter()
        .filter(|&&fk| diag.remaining_faults.contains(fk.flag()))
        .map(|fk| fk.label())
        .collect();
    page.set(
        "wb_faults_summary",
        if !guided {
            String::new()
        } else if rem_names.is_empty() {
            "All bench faults resolved ✓".to_owned()
        } else {
            format!("Remaining faults: {}", rem_names.join(" · "))
        },
    );

    let hits = repair_sim::laser_collimator_hits(
        ws.sec_tilt_arcmin(),
        ws.pri_tilt_arcmin(),
        ws.focal_length_mm,
        ws.primary_to_secondary_mm,
    );
    let sec_x = (hits.sec_hit_mm[0] * 3.2).clamp(-48.0, 48.0);
    let sec_y = (-hits.sec_hit_mm[1] * 3.2).clamp(-48.0, 48.0);
    let ret_x = (hits.bullseye_face_mm[0] * 3.2).clamp(-48.0, 48.0);
    let ret_y = (-hits.bullseye_face_mm[1] * 3.2).clamp(-48.0, 48.0);
    page.set("wb_sec_x", format!("{sec_x:.2}px"));
    page.set("wb_sec_y", format!("{sec_y:.2}px"));
    page.set("wb_ret_x", format!("{ret_x:.2}px"));
    page.set("wb_ret_y", format!("{ret_y:.2}px"));
    page.set(
        "wb_sec_readout",
        if !guided {
            "Donut".to_owned()
        } else {
            format!("Donut {:.2} mm{}", hits.sec_err_mm, if hits.sec_aligned { " ✓" } else { "" })
        },
    );
    page.set(
        "wb_ret_readout",
        if !guided {
            "45° Bullseye".to_owned()
        } else {
            format!(
                "45° Bullseye {:.2} mm{}",
                hits.return_err_mm,
                if hits.return_aligned { " ✓" } else { "" }
            )
        },
    );
    page.set(
        "wb_laser_insert_label",
        if ws.laser_inserted { "Remove 1.25\" Laser" } else { "Insert 1.25\" Laser" },
    );
    page.set("wb_laser_power_label", if ws.laser_on { "Laser: ON" } else { "Laser: OFF" });
    page.set(
        "wb_collim_status",
        if !guided {
            ""
        } else if !ws.laser_inserted {
            "Insert the 1.25\" laser collimator into the focuser and switch ON."
        } else if !ws.laser_on {
            "Switch ON the laser collimator to view live forward/return hits."
        } else if hits.fully_collimated {
            "Laser collimated ✓ (Remove laser before taking to patio)"
        } else if !hits.sec_aligned {
            "Step 1: Center forward dot on primary donut with Secondary Screws (1/2/3)."
        } else {
            "Step 2: Center return dot in 45° pinhole with Primary Knobs (4/5/6)."
        },
    );

    let bolts = ws.cell_bolts();
    page.set("wb_bolt_0", format!("Rear Cell Bolt #1: {:.0}% tight", bolts[0] * 100.0));
    page.set("wb_bolt_1", format!("Rear Cell Bolt #2: {:.0}% tight", bolts[1] * 100.0));
    page.set("wb_bolt_2", format!("Rear Cell Bolt #3: {:.0}% tight", bolts[2] * 100.0));

    page.set("wb_clean_label", format!("Clean Mirror (dust {:.0}%)", ws.dust_level * 100.0));
    page.set("wb_clips_label", format!("Relieve Clips (pinch {:.0}%)", ws.clip_pinch * 100.0));
    page.set("wb_focuser_label", format!("Tighten Focuser (slip {:.0}%)", ws.focuser_slip * 100.0));
    page.set("wb_worm_label", format!("Tune EQ Worm ({:.1}')", ws.eq_backlash_arcmin));
    page.set(
        "wb_finder_label",
        if guided {
            format!("Align Finder ({:.1}')", ws.finder_error_arcmin())
        } else {
            "Adjust finder".to_owned()
        },
    );

    let star_info = if !guided {
        String::new()
    } else if ws.star_test_verified {
        format!(
            "Star-test passed ✓ (asymmetry {:.2}) — ready to return & collect payout!",
            ws.last_star_test_asymmetry
        )
    } else if ws.cradle() == CradleState::OnPatioForStarTest {
        "Tube on patio! Observe a star (>= 25°, >= 100×, focused) or click Verify Star-Test.".to_owned()
    } else if diag.ready_for_star_test && !ws.laser_inserted {
        "Bench complete ✓ — carry tube to patio for night star-test verification.".to_owned()
    } else {
        "Fix all faults, tighten all 3 rear bolts, and remove the laser before patio star-test.".to_owned()
    };
    page.set("wb_star_test_info", star_info);
    let payout_label = ws
        .preview_payout()
        .map_or_else(|_| "Collect Payout".to_owned(), |r| format!("Return & Collect {} cr", r.total_credits));
    page.set("wb_collect_label", payout_label);
}

fn populate_astro_cam_overlay(page: &mut Page, obs: &ObservatoryProgress) {
    let mode = obs.mode();
    let grade = obs.quality_grade();
    page.set("cam_grade", grade.label());
    page.set(
        "cam_grade_mark",
        match grade {
            QualityGrade::Apod => "apod",
            QualityGrade::Gold => "gold",
            _ => "",
        },
    );
    let tec_tag = if obs.is_cooler_regulated() {
        "REGULATED ✓"
    } else if obs.cooler_enabled {
        "COOLING…"
    } else {
        "OFF"
    };
    page.set("cam_temp", format!("{} ({tec_tag})", fmt_signed_temp_1(obs.sensor_temp_c)));
    page.set(
        "cam_dark",
        format!("{:.2} e⁻/s ({:.1}× cut)", obs.dark_current_e_per_s(), obs.thermal_noise_reduction_factor()),
    );
    page.set("cam_mode_label", mode.label());
    page.set("cam_subs", format!("{} subs ({}s total)", obs.sub_count, obs.total_exposure_s));
    page.set("cam_snr", format!("{:.1}", obs.stack_snr));
    page.set("cam_trail", format!("{:.2}\" · elong {:.2}×", obs.stack_fwhm_arcsec, obs.stack_elongation));
    page.set("cam_mag", format!("Mag {:.2}", obs.stack_mag_limit));

    page.set("cam_cooler_label", if obs.cooler_enabled { "TEC -10°C" } else { "TEC Off" });
    page.set("cam_cooler_mark", if obs.cooler_enabled { "active" } else { "" });
    page.set("cam_stack_label", if obs.stacking_active { "Pause Stack" } else { "Start Stack" });
    page.set("cam_stack_mark", if obs.stacking_active { "active" } else { "" });
    page.set("cam_stacking_mark", if obs.stacking_active { "stacking" } else { "" });

    for i in 0..4u8 {
        page.set(&format!("cam_mode_{i}_mark"), if obs.sensor_mode == i { "active" } else { "" });
    }
    let exp_idx = match ExposurePreset::nearest(obs.sub_exposure_s) {
        ExposurePreset::Sec2 => 0,
        ExposurePreset::Sec5 => 1,
        ExposurePreset::Sec15 => 2,
        ExposurePreset::Sec30 => 3,
    };
    for i in 0..4u8 {
        page.set(&format!("cam_exp_{i}_mark"), if exp_idx == i { "active" } else { "" });
    }
}

/// Physical live CMOS sensor grain driven by Peltier TEC sensor temperature and live-stack count.
///
/// Uncooled single frames (`+6°C`, `0` subs) show subtle CMOS readout/thermal grain (`~0.085`),
/// which visibly melts away as TEC cools toward `-10°C` (`8×` dark-current cut) and `sub_count` climbs.
pub fn cmos_camera_grain(sensor_temp_c: f32, sub_count: u32) -> f32 {
    let reduction = astro_cam::thermal_noise_reduction_factor(sensor_temp_c).max(0.25);
    let thermal_factor = (0.30 + 0.70 / reduction.sqrt()).clamp(0.15, 1.5);
    (0.085 * thermal_factor / (1.0 + sub_count as f32).sqrt()).clamp(0.0, 0.25)
}

fn populate_nights_tab(
    page: &mut Page,
    sky: &SkyState,
    until_dawn: u32,
    night_cfg: NightConfig,
    obs_prog: &ObservatoryProgress,
) {
    let preset = night_cfg.night_preset();
    let mode = night_cfg.moon_mode();
    let info = seasons::preset_info(preset);
    page.set("night_subtitle", info.subtitle);
    page.set("night_highlights", info.highlights);
    page.set("night_autumn_mark", if preset == NightPreset::Autumn { "active" } else { "" });
    page.set("night_winter_mark", if preset == NightPreset::Winter { "active" } else { "" });
    page.set("night_spring_mark", if preset == NightPreset::Spring { "active" } else { "" });
    page.set("night_summer_mark", if preset == NightPreset::Summer { "active" } else { "" });
    page.set("night_real_mark", if preset == NightPreset::RealTonight { "active" } else { "" });

    page.set("moon_natural_mark", if mode == MoonMode::Natural { "active" } else { "" });
    page.set("night_newmoon_mark", if mode == MoonMode::NewMoon { "active" } else { "" });
    page.set("moon_half_mark", if mode == MoonMode::HalfMoon { "active" } else { "" });
    page.set("moon_full_mark", if mode == MoonMode::FullMoon { "active" } else { "" });
    page.set(
        "night_oct21_mark",
        if preset == NightPreset::Autumn && mode == MoonMode::Natural { "active" } else { "" },
    );

    let wm = night_cfg.weather_mode();
    page.set(
        "night_weather_desc",
        format!(
            "{} · Zenith {:.1}″ · Transparency {:.0}%",
            wm.label(),
            wm.seeing_arcsec(),
            wm.transparency() * 100.0
        ),
    );
    page.set("night_seeing", format!("{:.1}″ {} ({})", wm.seeing_arcsec(), wm.short_label(), wm.antoniadi()));
    for i in 0..4u8 {
        page.set(&format!("weather_{i}_mark"), if night_cfg.weather == i { "active" } else { "" });
    }

    let active_site = obs_prog.site_spec();
    page.set(
        "night_active_site",
        format!(
            "{} ({}) · Bortle {} · SQM {:.2} · Seeing {:.2}\"",
            active_site.name,
            active_site.location,
            active_site.bortle,
            active_site.sqm,
            active_site.seeing_arcsec
        ),
    );
    page.set("night_site_name", format!("{} · {}", active_site.name, active_site.location));
    page.set(
        "night_site_elevation",
        format!("{:.0} m · Seeing {:.2}\"", active_site.elevation_m, active_site.seeing_arcsec),
    );
    for i in 0..4u8 {
        page.set(&format!("site_{i}_mark"), if obs_prog.site().as_u8() == i { "active" } else { "" });
    }

    let (moon_alt, moon_az) = guide::alt_az_deg(sky.moon);
    let lit_pct = (sky.phase.clamp(0.0, 1.0) * 100.0).round() as u32;
    let moon_text = match mode {
        MoonMode::NewMoon => format!("New Moon Dark Sky (0% lit · Bortle {})", bortle_class(sky.night.sqm)),
        MoonMode::HalfMoon => format!("Half Moon (50% lit · {})", guide::where_text(moon_az, moon_alt)),
        MoonMode::FullMoon => format!("Full Moon (100% lit · {})", guide::where_text(moon_az, moon_alt)),
        MoonMode::Natural => {
            if sky.moon_visible() && moon_alt > 0.0 {
                format!("{lit_pct}% lit · {}", guide::where_text(moon_az, moon_alt))
            } else {
                format!("{lit_pct}% lit · below horizon")
            }
        }
    };
    page.set("night_moon", moon_text);
    let hrs = until_dawn / 60;
    let mins = until_dawn % 60;
    page.set("night_dawn", format!("{hrs} h {mins:02} m remaining"));
}

fn gear_states_array(world: &World) -> [u32; PART_COUNT] {
    let mut states = [STATE_HOME; PART_COUNT];
    for (_, g) in world.view::<&GearItem>() {
        if (g.kind as usize) < PART_COUNT {
            states[g.kind as usize] = g.state;
        }
    }
    states
}

fn bearing_for_observer(world: &World) -> Vec3 {
    let tube = world
        .only::<Observing>()
        .and_then(|root| world.get::<Observing>(root))
        .map(|obs| obs.tube)
        .filter(|e| !e.is_none())
        .or_else(|| items::find_kind(world, PART_BIG_TUB_8));
    if let Some(tube_e) = tube {
        if let Some(tube_gear) = world.get::<GearItem>(tube_e) {
            if tube_gear.kind == PART_BIG_TUB_8
                && !tube_gear.parent.is_none()
                && let Some(base_spot) = world.get::<Spot>(tube_gear.parent)
            {
                return base_spot.at.narrow() + Vec3::Y * items::BEARING_HEIGHT;
            }
            if items::is_eq_tube(tube_gear.kind)
                && !tube_gear.parent.is_none()
                && let Some(head_gear) = world.get::<GearItem>(tube_gear.parent)
                && !head_gear.parent.is_none()
                && let Some(tripod_spot) = world.get::<Spot>(head_gear.parent)
            {
                if items::is_equatorial_mount(head_gear.kind) {
                    let eq = items::eq_setup(world).unwrap_or_else(EqSetup::on_patio);
                    let dec_slide_m = items::rig_optics(world).map_or(0.0, |o| o.dec_slide_m);
                    let rig = if items::is_harmonic_mount(head_gear.kind) {
                        items::harmonic_rig_pose(tripod_spot.at.narrow(), Quat::NONE, eq, dec_slide_m)
                    } else {
                        items::eq_rig_pose(tripod_spot.at.narrow(), Quat::NONE, eq, dec_slide_m)
                    };
                    return rig.tube_at;
                } else if head_gear.kind == PART_ALTAZ_HEAD {
                    return tripod_spot.at.narrow()
                        + Vec3::Y * (items::TRIPOD_TOP_HEIGHT + items::ALTAZ_ALT_PIVOT.y);
                }
            }
        }
        if let Some(spot) = world.get::<Spot>(tube_e) {
            return spot.at.narrow();
        }
    }
    BEARING
}

/// Clamp a camera or forehead light offset against solid world geometry so it never clips through a wall.
pub(crate) fn clamp_offset_against_solids(
    world: &World,
    place: Entity,
    anchor: Vec3,
    desired_offset: Vec3,
    margin: f32,
    what: What,
) -> Vec3 {
    let len = desired_offset.length();
    if len <= 1e-4 {
        return Vec3::ZERO;
    }
    let Some(space) = world.derived_before::<Space>() else {
        return desired_offset;
    };
    let dir = desired_offset / len;
    let probe = dir * (len + margin);
    let from = Spot { at: anchor.wide(), turn: Quat::NONE, place };
    if let Some(hit) = space.ray(world, &from, probe, what) {
        let safe = (hit.part * (len + margin) - margin).clamp(0.0, len);
        dir * safe
    } else {
        desired_offset
    }
}

/// Behind-and-beside camera framing for `VIEW_GRAB` so the tube pivot, upper barrel tip,
/// finder, and green laser beam remain prominently visible across low and high altitudes
/// for both `BigTub8` (Dobsonian) and `Larkspur 80` (EQ refractor).
fn grab_camera_pose(world: &World, me: Entity, place: Entity, ground_y: f32, aim: Aim) -> (Vec3, Quat) {
    let tube_pos = bearing_for_observer(world);
    let tube_dir = aim.tube().forward();
    let az_turn = Quat::around(Vec3::Y, -aim.az);
    let horiz_fwd = az_turn.forward();
    let horiz_right = az_turn.right();

    // Smoothly step slightly further back and lower eye height slightly at steep altitudes
    // so both the tube pivot and upper barrel tip stay cleanly inside the frustum.
    let high_t = ((aim.alt / DEG - 20.0) / 55.0).clamp(0.0, 1.0);
    let back_dist = 0.92 + 0.35 * high_t;
    let side_offset = 0.28;
    let eye_y = (tube_pos.y + 0.35 - 0.18 * high_t).max(ground_y + 1.05);

    let raw_cam = tube_pos - horiz_fwd * back_dist + horiz_right * side_offset;
    let desired_cam = Vec3::new(raw_cam.x, eye_y, raw_cam.z);
    let anchor = tube_pos + Vec3::Y * 0.18;
    let what = What::layers(layer::SOLID).without(items::LAYER_GEAR).but(me);
    let cam_pos =
        anchor + clamp_offset_against_solids(world, place, anchor, desired_cam - anchor, 0.18, what);

    let tip_len = if aim.is_larkspur() { 0.35 } else { 0.58 };
    let tip_pos = tube_pos + tube_dir * tip_len;
    let look_vec = (tube_pos + tube_dir * 1.8) - cam_pos;
    let look_horiz = look_vec.along_plane(Vec3::Y).length();
    let cam_yaw = if look_horiz > 1e-3 { atan2(-look_vec.x, -look_vec.z) } else { -aim.az };
    let raw_pitch = atan2(look_vec.y, look_horiz);

    let to_pivot = tube_pos - cam_pos;
    let pivot_pitch = atan2(to_pivot.y, to_pivot.along_plane(Vec3::Y).length());
    let to_tip = tip_pos - cam_pos;
    let tip_pitch = atan2(to_tip.y, to_tip.along_plane(Vec3::Y).length());

    let max_pitch = pivot_pitch + 0.38;
    let min_pitch = tip_pitch - 0.35;
    let cam_pitch = if min_pitch <= max_pitch {
        (raw_pitch - 0.06).clamp(min_pitch, max_pitch)
    } else {
        0.5 * (pivot_pitch + tip_pitch)
    }
    .clamp(-1.35, 1.35);
    let cam_turn = (Quat::around(Vec3::Y, cam_yaw) * Quat::around(Vec3::X, cam_pitch)).normalized();
    (cam_pos, cam_turn)
}

const fn view_mode_name(view: u32) -> &'static str {
    match view {
        0 => "VIEW_WALK (0)",
        1 => "VIEW_FINDER (1)",
        2 => "VIEW_EYE (2)",
        3 => "VIEW_SIGHT (3)",
        VIEW_GRAB => "VIEW_GRAB (4)",
        VIEW_EQ_LEVEL => "VIEW_EQ_LEVEL (5)",
        VIEW_EQ_BALANCE => "VIEW_EQ_BALANCE (6)",
        VIEW_EQ_POLAR => "VIEW_EQ_POLAR (7)",
        VIEW_EQ_AIM => "VIEW_EQ_AIM (8)",
        VIEW_EQ_TILT => "VIEW_EQ_TILT (9)",
        VIEW_PAD => "VIEW_PAD (10)",
        VIEW_BINOS => "VIEW_BINO (11)",
        VIEW_WORKBENCH => "VIEW_WORKBENCH (12)",
        VIEW_CAMERA => "VIEW_CAMERA (13)",
        _ => "VIEW_UNKNOWN",
    }
}

const fn is_transition_view(view: u32) -> bool {
    matches!(
        view,
        1 | 2 | VIEW_BINOS | VIEW_CAMERA | VIEW_EQ_BALANCE | VIEW_EQ_TILT | VIEW_EQ_POLAR | VIEW_PAD
    )
}

fn antoniadi_grade(seeing_arcsec: f32) -> &'static str {
    if seeing_arcsec < 0.90 {
        "Antoniadi I"
    } else if seeing_arcsec < 1.50 {
        "Antoniadi II"
    } else if seeing_arcsec < 2.40 {
        "Antoniadi III"
    } else if seeing_arcsec < 3.60 {
        "Antoniadi IV"
    } else {
        "Antoniadi V"
    }
}

fn format_ra_hms(ra_deg: f32) -> String {
    let norm = if ra_deg.is_finite() { ra_deg.rem_euclid(360.0) } else { 0.0 };
    let total_s = (norm / 15.0 * 3600.0).round() as u32 % 86_400;
    let h = total_s / 3600;
    let m = (total_s % 3600) / 60;
    let s = total_s % 60;
    format!("{h:02}h {m:02}m {s:02}s")
}

fn format_dec_dm(dec_deg: f32) -> String {
    let clamped = if dec_deg.is_finite() { dec_deg.clamp(-90.0, 90.0) } else { 0.0 };
    let sign = if clamped < 0.0 { '−' } else { '+' };
    let total_m = (clamped.abs() * 60.0).round() as u32;
    let d = (total_m / 60).min(90);
    let m = if d == 90 { 0 } else { total_m % 60 };
    format!("{sign}{d:02}° {m:02}′")
}

/// Identify the catalog entry under the crosshair (`aim_dir`), cleanly disambiguating
/// overlapping/nested entries (such as `Trapezium` inside `M42`) by preferring:
/// 1. the currently selected / recently debug-jumped target when it ties near the crosshair, or
/// 2. at high magnification (`power >= 100×`), the narrower nested object (`radius_deg`),
///    and at lower power the broader parent object.
fn pick_crosshair_target(
    aim_dir: Vec3,
    sky: &SkyState,
    power: f32,
    preferred_idx: Option<usize>,
) -> Option<(usize, f32, &'static guide::TargetSpec)> {
    const OVERLAP_TIE_ARCMIN: f32 = 0.5;
    let mut best: Option<(usize, f32, &'static guide::TargetSpec)> = None;
    let mut min_sep = f32::INFINITY;
    for idx in 0..guide::debug_target_count() {
        let Some(spec) = guide::debug_target(idx) else { continue };
        let tdir = guide::target_direction(spec, sky);
        let sep_rad = 2.0 * das_math::asin(((aim_dir - tdir).length() * 0.5).clamp(0.0, 1.0));
        let sep_arcmin = sep_rad / DEG * 60.0;
        if sep_arcmin < min_sep {
            min_sep = sep_arcmin;
        }
        let wins = match best {
            None => true,
            Some((b_idx, b_sep, b_spec)) => {
                if (sep_arcmin - b_sep).abs() <= OVERLAP_TIE_ARCMIN {
                    let is_pref = preferred_idx == Some(idx);
                    let best_is_pref = preferred_idx == Some(b_idx);
                    if is_pref != best_is_pref {
                        is_pref
                    } else if power >= 100.0 && (spec.radius_deg - b_spec.radius_deg).abs() > 1e-3 {
                        spec.radius_deg < b_spec.radius_deg
                    } else if power < 100.0 && (spec.radius_deg - b_spec.radius_deg).abs() > 1e-3 {
                        spec.radius_deg > b_spec.radius_deg
                    } else {
                        sep_arcmin < b_sep
                    }
                } else {
                    sep_arcmin < b_sep
                }
            }
        };
        if wins {
            best = Some((idx, sep_arcmin, spec));
        }
    }
    let _ = min_sep;
    best
}

impl TelescopeView {
    /// Record a raw unclamped frame interval (in milliseconds) into the rolling 120-frame profiler.
    fn record_frame_ms(&mut self, ms: f32) {
        if ms.is_finite() && ms > 0.01 {
            self.frame_ms_ring[self.frame_ms_head] = ms;
            self.frame_ms_head = (self.frame_ms_head + 1) % self.frame_ms_ring.len();
            if self.frame_ms_len < self.frame_ms_ring.len() {
                self.frame_ms_len += 1;
            }
        }
    }

    /// Compute `(fps, p50_ms, p95_ms, max_ms)` over the rolling 120-frame ring buffer.
    fn frame_time_stats(&self) -> (f32, f32, f32, f32) {
        if self.frame_ms_len == 0 {
            return (60.0, 16.7, 16.7, 16.7);
        }
        let mut sorted = [0.0_f32; 120];
        let mut sum = 0.0_f32;
        for (i, slot) in sorted.iter_mut().take(self.frame_ms_len).enumerate() {
            let v = self.frame_ms_ring[i];
            *slot = v;
            sum += v;
        }
        let slice = &mut sorted[..self.frame_ms_len];
        slice.sort_by(f32::total_cmp);
        let avg = (sum / self.frame_ms_len as f32).max(0.1);
        let fps = (1000.0 / avg).clamp(0.0, 999.0);
        let p50 = slice[self.frame_ms_len / 2];
        let p95 = slice[((self.frame_ms_len - 1) * 95) / 100];
        let max_ms = slice[self.frame_ms_len - 1];
        (fps, p50, p95, max_ms)
    }

    fn recent_frame_hist_csv(&self) -> String {
        const BARS: usize = 24;
        let count = self.frame_ms_len.min(BARS);
        if count == 0 {
            return String::new();
        }
        let mut out = String::with_capacity(count * 5);
        for i in 0..count {
            let idx = (self.frame_ms_head + 120 - count + i) % 120;
            if i > 0 {
                out.push(',');
            }
            let _ = write!(out, "{:.1}", self.frame_ms_ring[idx]);
        }
        out
    }

    fn clear_prompt_memo(&mut self, page: &mut Page) {
        if !self.hud.prompt_cleared {
            apply_prompt(page, None, "");
            self.hud.prompt_cleared = true;
            self.hud.prompt_key = None;
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn apply_prompt_memo(
        &mut self,
        page: &mut Page,
        world: &World,
        lights: HouseLights,
        doors: &HouseDoors,
        toys: &HouseToys,
        house_life: &HouseLife,
        field_tools: FieldTools,
        target: TargetInfo,
        blocker: Option<u32>,
        show: bool,
    ) {
        if !show {
            self.clear_prompt_memo(page);
            return;
        }
        let mut hasher = DefaultHasher::new();
        self.reader.target.hash(&mut hasher);
        blocker.hash(&mut hasher);
        self.guided_assist.hash(&mut hasher);
        lights.mask.hash(&mut hasher);
        lights.shed_mode.hash(&mut hasher);
        doors.target_bits.hash(&mut hasher);
        toys.vinyl_playing.hash(&mut hasher);
        toys.tin_open.hash(&mut hasher);
        house_life.curtain_target_bits.hash(&mut hasher);
        house_life.fridge_open_target.hash(&mut hasher);
        house_life.binoculars_state.hash(&mut hasher);
        field_tools.headlamp_owned.hash(&mut hasher);
        tools_flashlight_owned(&field_tools).hash(&mut hasher);
        tools_compass_owned(&field_tools).hash(&mut hasher);
        write_prompt_target_hash(world, &mut hasher, target);
        let key = hasher.finish();
        if self.hud.prompt_key == Some(key) {
            return;
        }
        let parts = if let Some(station) = self.reader.target {
            let label = station.label();
            PromptParts {
                flat: format!("E {label}"),
                key: "E".into(),
                verb: label.into(),
                ..Default::default()
            }
        } else if let Some(kind) = blocker {
            let instruction = if kind == PART_STAR_DIAGONAL {
                "Remove the diagonal first"
            } else {
                "Remove the camera first"
            };
            PromptParts {
                flat: format!("{instruction} · Q drop in front"),
                key: "Q".into(),
                verb: format!("Drop in front · {instruction}"),
                ..Default::default()
            }
        } else {
            build_prompt(world, lights, doors, toys, house_life, field_tools, target)
        };
        let action = match target.primary {
            None if blocker.is_some() || self.reader.target.is_some() => parts.verb.as_str(),
            None if target.secondary.is_none() => "",
            Some(WorldTarget::Item(ItemAction::Drop(_))) => "",
            Some(WorldTarget::Item(ItemAction::PickUp(_))) if !self.guided_assist => "Pick up",
            Some(WorldTarget::Item(ItemAction::PutHome(_))) => "Put back",
            Some(WorldTarget::Item(ItemAction::PlaceBase { .. } | ItemAction::PlaceSurface { .. })) => {
                "Set down"
            }
            Some(WorldTarget::CollimKnob(_)) => "Turn knob",
            Some(WorldTarget::Workbench) => "Use workbench",
            Some(WorldTarget::Fridge) if house_life.fridge_open_target => "Close fridge",
            Some(WorldTarget::Fridge) => "Open fridge",
            _ => parts.verb.as_str(),
        };
        apply_prompt(page, Some(&parts), action);
        self.hud.prompt_cleared = parts.is_empty();
        self.hud.prompt_key = Some(key);
    }

    fn set_corner_hints_memo(&mut self, page: &mut Page, show: bool, hints: &[(&'static str, &'static str)]) {
        let effective_show = show && !hints.is_empty();
        if self.hud.corner_shown == Some(effective_show)
            && (!effective_show || self.hud.corner_hints.as_slice() == hints)
        {
            return;
        }
        self.hud.corner_shown = Some(effective_show);
        self.hud.corner_hints.clear();
        if effective_show {
            self.hud.corner_hints.extend_from_slice(hints);
        }
        set_corner_hints(page, show, hints);
    }

    fn set_note_memo(&mut self, page: &mut Page, text: &str, kind: &'static str) {
        let key = (hash_key(&text), kind);
        if self.hud.note_key == Some(key) {
            return;
        }
        self.hud.note_key = Some(key);
        set_note(page, text, kind);
    }

    #[allow(clippy::too_many_arguments)]
    fn populate_debug_inspector(
        &mut self,
        page: &mut Page,
        world: &World,
        me: Entity,
        aim: Aim,
        optic: Optic,
        sky: &SkyState,
        optics: &RigOptics,
        pad: &GotoPad,
        night_cfg: NightConfig,
        obs_prog: &ObservatoryProgress,
        gear_states: &[u32; PART_COUNT],
        scene: &Scene,
        smooth_elapsed: f64,
        server_elapsed: f32,
        now: f64,
    ) {
        let just_opened = self.debug_open && !self.hud.dbg_was_open;
        let just_closed = !self.debug_open && self.hud.dbg_was_open;
        if just_opened || just_closed || self.hud.dbg_state_key.is_none() {
            page.show("debug_hud", self.debug_open);
        }
        self.hud.dbg_was_open = self.debug_open;

        // Compact state fingerprint for instant reactivity on any view/target/weather/site/gear change,
        // while keeping continuous GoTo slews and steady frames cleanly rate-limited (avoiding
        // repeated `#debug-hud` backdrop-filter recomposites at 3456x2100).
        let (aim_az_q, aim_alt_q) = if optics.goto_active {
            (0, 0)
        } else {
            ((aim.az / DEG * 60.0).round() as i32, (aim.alt / DEG * 60.0).round() as i32)
        };
        let state_key = hash_key(&(
            (
                self.debug_open,
                aim.view,
                aim.eyepiece,
                aim.flags,
                self.last_debug_target,
                night_cfg.preset,
                night_cfg.moon_mode,
                night_cfg.weather,
                obs_prog.site_id,
                obs_prog.sensor_mode,
                obs_prog.sub_count,
            ),
            (
                pad.screen,
                pad.notice,
                pad.pier_side,
                optics.goto_active,
                optics.goto_status,
                optics.filter_32,
                optics.filter_9,
                *gear_states,
                aim_az_q,
                aim_alt_q,
                (aim.focus_mm * 10.0).round() as i32,
            ),
        ));
        let state_changed = self.hud.dbg_state_key != Some(state_key);
        let ui_cadence_due = self.debug_open
            && (just_opened
                || state_changed
                || self.hud.dbg_last_ui_now < 0.0
                || (now - self.hud.dbg_last_ui_now) >= 1.0);
        let json_cadence_due = if self.debug_open {
            ui_cadence_due
        } else {
            self.last_diag_json_now < 0.0
                || just_closed
                || state_changed
                || (now - self.last_diag_json_now) >= 1.0
        };

        // Keep the 68-row target list staggered 1 frame after opening F9 and refreshed only on
        // season/site/moon/2-minute sky ticks (eliminates 60 Hz 272-querySelectorAll DOM stalls!).
        let targets_bucket = (server_elapsed / 120.0).floor() as i32;
        let targets_key =
            hash_key(&(night_cfg.preset, night_cfg.moon_mode, obs_prog.site_id, targets_bucket));
        if just_opened && self.hud.dbg_targets_key != Some(targets_key) {
            self.hud.dbg_deferred_targets = true;
        } else if !self.debug_open {
            self.hud.dbg_deferred_targets = false;
        }
        let refresh_targets = self.debug_open
            && !just_opened
            && (self.hud.dbg_deferred_targets || self.hud.dbg_targets_key != Some(targets_key));

        if !json_cadence_due && !ui_cadence_due && !refresh_targets {
            return;
        }
        self.hud.dbg_state_key = Some(state_key);

        if json_cadence_due || ui_cadence_due {
            let (fps, p50_ms, p95_ms, max_ms) = self.frame_time_stats();

            // Active optical tube & mount selection (matches Gear tab truth).
            let is_fitted = |e: Option<Entity>| {
                e.is_some_and(|ent| world.get::<GearItem>(ent).is_some_and(|g| g.state == STATE_FITTED))
            };
            let obs_tube = world
                .only::<Observing>()
                .and_then(|r| world.get::<Observing>(r))
                .filter(|o| o.player == me && !o.tube.is_none())
                .map(|o| o.tube)
                .filter(|&e| world.get::<GearItem>(e).is_some_and(|g| items::is_tube(g.kind)));
            let active_tube = obs_tube
                .or_else(|| items::active_eq_tube(world).map(|(e, _)| e))
                .or_else(|| items::mounted_dob(world))
                .or_else(|| {
                    [PART_MERIDIAN_8, PART_BURROW_127, PART_LARKSPUR_80, PART_BIG_TUB_8]
                        .into_iter()
                        .filter_map(|k| items::find_kind(world, k))
                        .find(|&e| is_fitted(Some(e)))
                });

            let tube_kind = if aim.view != 0 && !aim.is_eq_setup() && !aim.is_pad() && !aim.is_workbench() {
                aim.tube_kind()
            } else if let Some(t) = active_tube
                && let Some(g) = world.get::<GearItem>(t)
            {
                g.kind
            } else {
                PART_BIG_TUB_8
            };
            let ep_kind = if items::is_eyepiece(aim.eyepiece) && aim.view != 0 {
                aim.eyepiece
            } else if let Some(t) = active_tube
                && let Some(ep) = items::fitted_eyepiece(world, t)
                && let Some(g) = world.get::<GearItem>(ep)
            {
                g.kind
            } else {
                PART_EYEPIECE_32
            };
            let has_cam =
                active_tube.is_some_and(|t| items::fitted_camera(world, t).is_some()) || aim.has_cmos();
            let has_barlow =
                active_tube.is_some_and(|t| items::fitted_barlow(world, t).is_some()) || aim.has_barlow();
            let has_diag =
                active_tube.is_some_and(|t| items::fitted_diagonal(world, t).is_some()) || aim.has_diagonal();
            let diag_optic = if aim.view != 0 && !aim.is_eq_setup() && !aim.is_pad() && !aim.is_workbench() {
                optic
            } else if has_cam {
                Optic::Camera { tube_kind, barlow: has_barlow }
            } else {
                Optic::Custom { tube_kind, eyepiece_kind: ep_kind, barlow: has_barlow, diagonal: has_diag }
            };

            let aperture_mm =
                if diag_optic.is_naked_eye() || matches!(diag_optic, Optic::Finder | Optic::Binoculars) {
                    diag_optic.aperture_mm()
                } else {
                    items::tube_aperture_mm(tube_kind)
                };
            let focal_mm = items::tube_focal_mm(tube_kind)
                * if has_barlow && diag_optic.is_eyepiece() { 2.0 } else { 1.0 };
            let f_ratio = focal_mm / items::tube_aperture_mm(tube_kind).max(1.0);
            let power = diag_optic.power();
            let tfov_deg = diag_optic.field() / DEG;
            let tfov_arcmin = tfov_deg * 60.0;
            let exit_pupil_mm = aperture_mm / power.max(1e-3);
            let dawes_arcsec = 116.0 / aperture_mm.max(1.0);
            let lim_mag = diag_optic.limit(&sky.night);

            // Active aiming direction (optical tube if observing/mounted, else camera forward).
            let (aim_dir, aim_az_rad, aim_alt_rad) =
                if matches!(aim.view, 1 | 2 | 3 | VIEW_GRAB | VIEW_BINOS | VIEW_CAMERA) {
                    let dir = scene.eye.turn.forward();
                    let (az, alt) = sky::angles(dir);
                    (dir, az, alt)
                } else if let Some(t) = active_tube
                    && let Some(g) = world.get::<GearItem>(t)
                {
                    let dir = sky::pointing(g.az, g.alt).forward();
                    (dir, g.az, g.alt)
                } else {
                    let dir = scene.eye.turn.forward();
                    let (az, alt) = sky::angles(dir);
                    (dir, az, alt)
                };
            let site_spec = obs_prog.site_spec();
            let live_seeing = optics.total_seeing_with_weather(
                aim_alt_rad.max(5.0 * DEG),
                tube_kind,
                site_spec.seeing_arcsec,
                night_cfg.weather,
            );
            let airmass_val = optics_sim::airmass(aim_alt_rad.max(0.0));
            let antoniadi = antoniadi_grade(live_seeing);

            // Sky-drift PLL offset projected to vertical pixels at active camera FOV.
            let fov_rad = if aim.view == 0 { self.yard_fov() } else { diag_optic.fov() };
            let pll_dt_s = (smooth_elapsed - f64::from(server_elapsed)) as f32;
            let pll_rad = pll_dt_s * (sky::SIDEREAL as f32);
            let pll_px = pll_rad * (1080.0 / (2.0 * tan((fov_rad * 0.5).max(1e-4))));

            // Active gear transfer summary from already-collected `gear_states`.
            let mut fitted_n = 0u32;
            let mut loose_n = 0u32;
            let mut carried_name: Option<&'static str> = None;
            for (kind, &st) in gear_states.iter().enumerate() {
                match st {
                    STATE_FITTED => fitted_n += 1,
                    STATE_LOOSE => loose_n += 1,
                    STATE_CARRIED => carried_name = Some(short_name(kind as u32)),
                    _ => {}
                }
            }
            let gear_state_str = if let Some(name) = carried_name {
                format!("Carrying {name} · {fitted_n} fitted · {loose_n} loose")
            } else {
                format!("Hands empty · {fitted_n} fitted · {loose_n} loose")
            };

            // Live target under crosshair across all catalog entries (with nested-target disambiguation).
            let nearest = pick_crosshair_target(aim_dir, sky, power, self.last_debug_target);
            let (crosshair_str, target_id, target_off_arcmin) = if let Some((_, sep_arcmin, spec)) = nearest {
                let sb_str = if spec.surface_brightness > 0.0 {
                    format!(" · SB {:.1}", spec.surface_brightness)
                } else {
                    String::new()
                };
                let label = if spec.id == spec.name {
                    spec.id.to_owned()
                } else {
                    format!("{} {}", spec.id, spec.name)
                };
                let radius = tfov_arcmin * 0.5;
                let in_field = if diag_optic.is_camera() && aim.is_camera() {
                    let dir = guide::target_direction(spec, sky);
                    let half = dir.dot(aim_dir) * tan(diag_optic.fov() * 0.5);
                    dir.dot(scene.eye.turn.up()).abs() <= half
                        && dir.dot(scene.eye.turn.right()).abs() <= half * self.aspect
                } else {
                    sep_arcmin <= radius
                };
                let line = if in_field {
                    format!(
                        "{label} · {:.1}′ off · {} · mag {:.1}{sb_str}",
                        clean_zero_1(sep_arcmin),
                        spec.size_text,
                        spec.mag
                    )
                } else {
                    let edge = if diag_optic.is_camera() { "half-height" } else { "radius" };
                    format!("Outside field ({edge} {radius:.2}′) · nearest {label} · {sep_arcmin:.1}′ off")
                };
                (line, if in_field { spec.id } else { "" }, sep_arcmin)
            } else {
                ("None".to_owned(), "", 9999.0)
            };

            // Mount, balance & alignment ground truth.
            let eq_vec = sky.to_equatorial(aim_dir).direction_or(Vec3::X);
            let ra_deg = atan2(eq_vec.y, eq_vec.x).rem_euclid(TAU) / DEG;
            let dec_deg = das_math::asin(eq_vec.z.clamp(-1.0, 1.0)) / DEG;
            let alt_deg = aim_alt_rad / DEG;
            let az_deg = (aim_az_rad / DEG).rem_euclid(360.0);

            let active_eq = items::active_equatorial_head(world);
            let parent_kind = active_tube
                .and_then(|t| world.get::<GearItem>(t))
                .and_then(|g| (!g.parent.is_none()).then(|| world.get::<GearItem>(g.parent)).flatten())
                .map(|p| p.kind);
            let mount_kind = parent_kind.or_else(|| active_eq.map(|(_, g)| g.kind)).unwrap_or(PART_DOB_BASE);
            let is_eq = items::is_equatorial_mount(mount_kind);
            let is_harmonic = items::is_harmonic_mount(mount_kind);
            let pier_str = if is_eq {
                format!("{} ({})", pad.pier_side().label(), if is_harmonic { "ZKO HM5" } else { "EQ5 GEM" })
            } else if mount_kind == PART_ALTAZ_HEAD {
                "Alt-Az (AZ5)".to_owned()
            } else {
                "Dobsonian".to_owned()
            };
            let payload_kg = active_tube.map_or(0.0, |t| items::tube_total_mass_kg(world, t));
            let max_payload_kg = items::mount_max_payload_kg(mount_kind);
            let payload_str = if active_tube.is_some() {
                format!("{:.2} / {:.1} kg", clean_zero_2(payload_kg), max_payload_kg)
            } else {
                format!("0.00 / {:.1} kg (no tube mounted)", max_payload_kg)
            };

            let eq_opt = items::eq_setup(world);
            let discs = active_eq.map_or_else(Vec::new, |(h, _)| items::fitted_cw_discs(world, h));
            let ra_torque_nm = if is_eq && !is_harmonic && active_tube.is_some() {
                eq_opt.map_or(0.0, |eq| eq.ra_imbalance_nm_discs(payload_kg, &discs))
            } else {
                0.0
            };
            let dec_torque_nm = if let Some(t) = active_tube {
                optics.dec_torque_nm_full(
                    tube_kind,
                    items::fitted_finder(world, t).is_some(),
                    items::fitted_barlow(world, t).is_some(),
                    items::fitted_eyepiece(world, t).is_some(),
                    items::fitted_bahtinov(world, t).is_some(),
                    items::fitted_diagonal(world, t).is_some(),
                    items::fitted_camera(world, t).is_some(),
                )
            } else {
                0.0
            };
            let cw_torque_str = if is_harmonic {
                format!("Zero CW · RA 0.00 N·m · DEC {}", fmt_torque_nm(dec_torque_nm))
            } else if is_eq {
                format!(
                    "{} · RA {} · DEC {}",
                    format_cw_discs(&discs),
                    fmt_torque_nm(ra_torque_nm),
                    fmt_torque_nm(dec_torque_nm)
                )
            } else {
                format!("Manual mount · DEC {}", fmt_torque_nm(dec_torque_nm))
            };

            let polar_err_deg = eq_opt.map_or(0.0, |e| e.polar_error_deg());
            let polar_err_arcmin = polar_err_deg * 60.0;
            let finder_err_arcmin = optics.finder_error_arcmin();
            let collim_err_arcmin =
                if tube_kind == PART_BIG_TUB_8 { optics.collim_error_arcmin() } else { 0.0 };

            if json_cadence_due {
                self.last_diag_json_now = now;
                let clock_str = guide::clock_text_for_night(smooth_elapsed as f32, &night_cfg);
                let buf = &mut self.hud.diag_json_buf;
                buf.clear();
                if buf.capacity() < 1200 {
                    buf.reserve(1200 - buf.capacity());
                }
                let _ = write!(
                    buf,
                    "{{\"open\":{},\"frame\":{{\"fps\":{:.1},\"p50Ms\":{:.2},\"p95Ms\":{:.2},\"maxMs\":{:.2},\"snapIntervalMs\":{:.1},\"pllOffsetPx\":{:.2},\"mountSpeedDegS\":{:.3},\"viewMode\":",
                    self.debug_open,
                    fps,
                    p50_ms,
                    p95_ms,
                    max_ms,
                    self.snap_interval_ms,
                    clean_zero_2(pll_px),
                    self.mount_angular_speed_deg_s,
                );
                write_json_escaped(buf, view_mode_name(aim.view));
                let _ = write!(buf, ",\"viewId\":{},\"gearState\":", aim.view);
                write_json_escaped(buf, &gear_state_str);
                buf.push_str("},\"optics\":{\"tube\":");
                write_json_escaped(buf, tube_display_name(tube_kind));
                let _ = write!(
                    buf,
                    ",\"apertureMm\":{:.0},\"focalMm\":{:.0},\"fRatio\":{:.2},\"magnification\":{:.2},\"tfovDeg\":{:.4},\"tfovArcmin\":{:.2},\"exitPupilMm\":{:.2},\"dawesArcsec\":{:.2},\"seeingArcsec\":{:.2},\"antoniadi\":",
                    aperture_mm,
                    focal_mm,
                    f_ratio,
                    power,
                    tfov_deg,
                    tfov_arcmin,
                    exit_pupil_mm,
                    dawes_arcsec,
                    live_seeing,
                );
                write_json_escaped(buf, antoniadi);
                let _ = write!(
                    buf,
                    ",\"airmass\":{:.2},\"limitingMag\":{:.2},\"focusMm\":{:.2}}},\"target\":{{\"id\":",
                    airmass_val,
                    lim_mag,
                    self.smooth_focus_mm.unwrap_or(aim.focus_mm),
                );
                write_json_escaped(buf, target_id);
                let _ = write!(buf, ",\"offsetArcmin\":{:.2},\"summary\":", clean_zero_2(target_off_arcmin));
                write_json_escaped(buf, &crosshair_str);
                let _ = write!(
                    buf,
                    "}},\"mount\":{{\"raDeg\":{:.4},\"decDeg\":{:.4},\"altDeg\":{:.2},\"azDeg\":{:.2},\"pier\":",
                    ra_deg, dec_deg, alt_deg, az_deg,
                );
                write_json_escaped(buf, &pier_str);
                let _ = write!(
                    buf,
                    ",\"payloadKg\":{:.2},\"ratingKg\":{:.1},\"raTorqueNm\":{:.3},\"decTorqueNm\":{:.3},\"polarErrorArcmin\":{:.2},\"finderErrorArcmin\":{:.2},\"collimErrorArcmin\":{:.2},\"thermalDeltaC\":{:.2},\"dewPct\":{:.1}}},\"sky\":{{\"elapsedS\":{:.2},\"clock\":",
                    payload_kg,
                    max_payload_kg,
                    clean_zero_2(ra_torque_nm),
                    clean_zero_2(dec_torque_nm),
                    polar_err_arcmin,
                    finder_err_arcmin,
                    collim_err_arcmin,
                    clean_zero_2(optics.mirror_delta_c),
                    optics.dew_fraction * 100.0,
                    smooth_elapsed,
                );
                write_json_escaped(buf, &clock_str);
                let _ = write!(
                    buf,
                    ",\"sqm\":{:.2},\"bortle\":{},\"site\":",
                    sky.night.sqm,
                    bortle_class(sky.night.sqm),
                );
                write_json_escaped(buf, site_spec.name);
                buf.push_str(",\"weather\":");
                write_json_escaped(buf, night_cfg.weather_mode().short_label());
                buf.push_str(",\"moonMode\":");
                write_json_escaped(buf, night_cfg.moon_mode().label());
                buf.push_str("}}");
                page.set("debug_telemetry_json", buf.as_str());
            }

            if ui_cadence_due {
                self.hud.dbg_last_ui_now = now;
                page.set("dbg_fps", format!("{fps:.1} fps"));
                page.set("dbg_frame_ms", format!("p50 {p50_ms:.1} · p95 {p95_ms:.1} · max {max_ms:.1} ms"));
                page.set("dbg_hist", self.recent_frame_hist_csv());
                page.set("dbg_snap_ms", format!("{:.1} ms", self.snap_interval_ms));
                page.set("dbg_pll_px", format!("{:+.2} px", clean_zero_2(pll_px)));
                page.set("dbg_slew_rate", format!("{:.2} °/s", self.mount_angular_speed_deg_s));
                page.set("dbg_view_mode", view_mode_name(aim.view));
                page.set("dbg_gear_state", gear_state_str);

                let ep_name = if has_cam && diag_optic.is_camera() {
                    "ZKO ZKI533 CMOS/IR"
                } else if matches!(diag_optic, Optic::Finder) {
                    "8×50 Finder"
                } else if matches!(diag_optic, Optic::RedDot) {
                    "1× Red-Dot"
                } else if matches!(diag_optic, Optic::Binoculars) {
                    "10×50 Binoculars"
                } else {
                    short_name(ep_kind)
                };
                let barlow_str = if has_barlow && diag_optic.is_eyepiece() { " + 2× Barlow" } else { "" };
                let diag_str =
                    if has_diag && diag_optic.is_eyepiece() { " · 90° Diag" } else { " · Straight" };
                let filt_str = match optics.filter_for(ep_kind) {
                    FILTER_MOON => " · ND25",
                    FILTER_UHC => " · UHC",
                    _ => " · Clear",
                };
                page.set(
                    "dbg_tube",
                    format!(
                        "{} · {:.0}/{:.0} mm (f/{:.1})",
                        tube_display_name(tube_kind),
                        items::tube_aperture_mm(tube_kind),
                        items::tube_focal_mm(tube_kind),
                        items::tube_focal_mm(tube_kind) / items::tube_aperture_mm(tube_kind).max(1.0)
                    ),
                );
                page.set("dbg_train", format!("{ep_name}{barlow_str}{diag_str}{filt_str}"));
                page.set("dbg_mag", format!("{power:.1}×"));
                page.set("dbg_tfov", format!("{tfov_deg:.2}° ({tfov_arcmin:.1}′)"));
                page.set("dbg_exit_pupil", format!("{exit_pupil_mm:.2} mm"));
                page.set("dbg_dawes", format!("{dawes_arcsec:.2}″"));
                page.set("dbg_seeing", format!("{live_seeing:.2}″ · {antoniadi}"));
                page.set("dbg_airmass", format!("{airmass_val:.2} sec z"));
                page.set("dbg_lim_mag", format!("{lim_mag:.1} mag"));
                page.set("dbg_crosshair", crosshair_str);

                page.set(
                    "dbg_coords",
                    format!(
                        "RA {} · Dec {} · Alt {:.1}° · Az {:.1}°",
                        format_ra_hms(ra_deg),
                        format_dec_dm(dec_deg),
                        clean_zero_1(alt_deg),
                        clean_zero_1(az_deg)
                    ),
                );
                page.set("dbg_pier", pier_str);
                page.set("dbg_payload", payload_str);
                page.set("dbg_cw_torque", cw_torque_str);
                page.set(
                    "dbg_polar_err",
                    format!("{:.1}′ ({})", clean_zero_1(polar_err_arcmin), fmt_deg_2(polar_err_deg)),
                );
                page.set("dbg_finder_err", format!("{:.1}′", clean_zero_1(finder_err_arcmin)));
                page.set("dbg_collim_err", format!("{:.1}′", clean_zero_1(collim_err_arcmin)));
                page.set(
                    "dbg_thermal_dew",
                    format!(
                        "ΔT {} · Dew {:.0}%",
                        fmt_signed_temp_1(optics.mirror_delta_c),
                        optics.dew_fraction * 100.0
                    ),
                );

                const W_MARKS: [&str; 4] = ["dbg_w0_mark", "dbg_w1_mark", "dbg_w2_mark", "dbg_w3_mark"];
                const S_MARKS: [&str; 4] = ["dbg_s0_mark", "dbg_s1_mark", "dbg_s2_mark", "dbg_s3_mark"];
                const M_MARKS: [&str; 4] = ["dbg_m0_mark", "dbg_m1_mark", "dbg_m2_mark", "dbg_m3_mark"];
                for i in 0..4usize {
                    let b = i as u8;
                    page.set(W_MARKS[i], if night_cfg.weather == b { "active" } else { "" });
                    page.set(S_MARKS[i], if obs_prog.site().as_u8() == b { "active" } else { "" });
                    page.set(M_MARKS[i], if night_cfg.moon_mode == b { "active" } else { "" });
                }
            }
        }

        if refresh_targets {
            self.hud.dbg_deferred_targets = false;
            self.hud.dbg_targets_key = Some(targets_key);
            // Populate instant "Point Scope" target rows (sorted highest altitude first for instant lab inspection).
            let mut rows: Vec<(f32, usize, [String; 4])> = (0..guide::debug_target_count())
                .filter_map(|idx| {
                    let spec = guide::debug_target(idx)?;
                    let (alt, _) = guide::alt_az_deg(guide::target_direction(spec, sky));
                    let alt_str = if alt > 0.0 { format!("{alt:+.0}°") } else { "below".to_owned() };
                    let label = if spec.id == spec.name {
                        spec.name.to_owned()
                    } else {
                        format!("{} · {}", spec.id, spec.name)
                    };
                    Some((alt, idx, [label, spec.size_text.to_owned(), alt_str, format!("dbg_slew {idx}")]))
                })
                .collect();
            rows.sort_by(|a, b| b.0.total_cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
            page.list("dbg_targets", rows.into_iter().map(|(_, _, r)| r));
        }
    }
}

impl View for TelescopeView {
    type Game = Telescope;

    fn actions() -> &'static [Action] {
        ACTIONS
    }

    fn start(&mut self, models: &mut Models, page: &mut Page) -> Result<(), String> {
        // Tests have nobody who could click the title away.
        self.title_open = page.is_interactive();
        self.has_started = !self.title_open;
        self.catalogue.load(models);
        self.foliage.load(models);
        self.yard.load(models);
        self.house_props.load(models);
        self.patio_props.load(models);
        self.patio_props_pack = models.pack("patio_props");
        self.gear.load(models);
        self.reader.pack = models.pack("story_props");
        self.reader.pack.ask_all();
        if self.title_open && !models.packs.is_empty() {
            self.opening = Some(OpeningScene {
                waiting: models.packs.iter().map(|(_, pack)| pack.clone()).collect(),
                total: models.packs.len(),
            });
        }
        self.audio.start(page)
    }

    fn look(&mut self, controls: &Controls, world: &World, me: Entity) {
        if controls.aspect > 0. {
            self.aspect = controls.aspect;
        }
        let aim = world.get_or_default::<Aim>(me);
        let view = aim.view;
        self.pad_open = view == VIEW_PAD;
        self.workbench_open = view == VIEW_WORKBENCH;
        self.cam_open = view == VIEW_CAMERA;
        // Chrome and the desktop window may consume Escape to release pointer lock.
        // A release requested by a menu, the pad or F9 must not open a second menu.
        let released = self.mouse_captured && !controls.locked && !self.is_mouse_free();
        self.mouse_captured = controls.locked && !self.is_mouse_free();
        let field_tools = world
            .only::<FieldTools>()
            .and_then(|root| world.get::<FieldTools>(root))
            .copied()
            .unwrap_or_default();
        let optics = items::rig_optics(world).unwrap_or_default();
        let pad = items::goto_pad(world).unwrap_or_default();

        let story = world.only::<telescope_shared::Campaign>().is_some();
        if self.consume_use && !controls.is_down("use") {
            self.consume_use = false;
        }
        if self.reader.open() {
            self.reader.input(controls, self.guided_assist(), &mut self.commands);
            self.clear_accumulated_motion();
            return;
        }

        // Observatory Diagnostics Inspector (`F9` or `?debug=1`) toggles cleanly in any state.
        if controls.struck.contains("F9") {
            self.debug_open = !self.debug_open;
            self.clear_accumulated_motion();
        }
        for asked in &controls.asked {
            match asked.as_str() {
                "guided_assist=1" | "guided_assist=0" => {
                    let guided = asked == "guided_assist=1";
                    if guided != self.guided_assist {
                        self.guided_assist = guided;
                        // Never carry a confirmation back into an authentic session.
                        self.toast_timer = 0.;
                    }
                }
                "debug_open" => {
                    if !self.debug_open {
                        self.debug_open = true;
                        self.clear_accumulated_motion();
                    }
                }
                "debug_close" => {
                    if self.debug_open {
                        self.debug_open = false;
                        self.clear_accumulated_motion();
                    }
                }
                "debug_toggle" => {
                    self.debug_open = !self.debug_open;
                    self.clear_accumulated_motion();
                }
                _ => {
                    if let Some(arg) = asked.strip_prefix("dbg_slew ")
                        && let Ok(idx) = arg.parse::<u16>()
                        && (idx as usize) < guide::debug_target_count()
                    {
                        self.last_debug_target = Some(idx as usize);
                        self.commands.push_back(GuideCommand::DebugSlewToTarget(idx));
                    }
                }
            }
        }

        if self.title_open || controls.asked.iter().any(|a| a == "start_story") {
            self.mouse_captured = false;
            if self.has_started && controls.struck.contains("Escape") {
                self.title_open = false;
                self.clear_accumulated_motion();
                return;
            }
            for asked in &controls.asked {
                match asked.as_str() {
                    "start_game" => self.start_or_resume(),
                    "begin_again" if story => {
                        self.title_open = false;
                        self.reader.confirm_reset();
                    }
                    _ if story => {}
                    "start_story" if world.view::<&Aim>().count() == 1 => {
                        self.commands.clear();
                        self.commands.push_back(GuideCommand::StartStory);
                        self.title_open = false;
                        self.has_started = true;
                        self.guide_tab = GuideTab::Sky;
                        self.debug_open = false;
                        self.watch_open = false;
                        self.constellations = false;
                        self.toast_timer = 0.;
                    }
                    "restart_world" | "wait_0" | "wait 0" => {
                        self.title_open = false;
                        self.has_started = true;
                        self.guide_open = false;
                        self.watch_open = false;
                        self.gear.set_watch_raised(false);
                        self.constellations = false;
                        self.clear_accumulated_motion();
                        self.commands.push_back(GuideCommand::WaitMinutes(0));
                    }
                    "mode_free" => {
                        self.title_mode = TitleMode::Free;
                        self.commands.push_back(GuideCommand::SetLesson(0));
                    }
                    "mode_dob" => {
                        self.title_mode = TitleMode::Dob;
                        self.commands.push_back(GuideCommand::SetLesson(1));
                    }
                    "mode_eq" => {
                        self.title_mode = TitleMode::Eq;
                        self.commands.push_back(GuideCommand::SetLesson(2));
                    }
                    _ => {}
                }
            }
            if self.title_open && (controls.struck.contains("Enter") || controls.struck.contains("Space")) {
                self.start_or_resume();
            }
            self.zoom_held = false;
            self.clear_accumulated_motion();
            return;
        }

        if controls.struck.contains("KeyH") && !self.is_mouse_free() {
            self.help_open = !self.help_open;
        }
        if self.is_mouse_free() || controls.struck.contains("guide") {
            self.help_open = false;
        }
        // The hand controller owns M for Menu. Leave the catalog search and overlays alone.
        if controls.struck.contains("KeyM")
            && !controls.struck.contains("guide")
            && !self.guide_open
            && !self.debug_open
            && !self.pad_open
            && !self.workbench_open
        {
            self.audio.toggle_music();
        }
        if controls.struck.contains("guide") {
            self.guide_open = !self.guide_open;
            self.clear_accumulated_motion();
            self.commands.push_back(GuideCommand::SetGuideOpen(self.guide_open));
        }
        if controls.struck.contains("Escape") && self.guide_open {
            self.guide_open = false;
            self.clear_accumulated_motion();
            self.commands.push_back(GuideCommand::SetGuideOpen(false));
        } else if controls.struck.contains("Escape") && view == VIEW_PAD {
            self.clear_accumulated_motion();
            self.commands.push_back(GuideCommand::ClosePad);
        } else if controls.struck.contains("Escape") && view == VIEW_WORKBENCH {
            self.clear_accumulated_motion();
            self.commands.push_back(GuideCommand::CloseWorkbench);
        } else if controls.struck.contains("Escape")
            && matches!(
                view,
                VIEW_EQ_AIM
                    | VIEW_EQ_TILT
                    | VIEW_EQ_POLAR
                    | VIEW_EQ_LEVEL
                    | VIEW_EQ_BALANCE
                    | VIEW_BINOS
                    | VIEW_CAMERA
            )
        {
            self.pending_buttons |= LEAVE;
        } else if (controls.struck.contains("Escape") || released) && !self.is_mouse_free() {
            self.help_open = false;
            self.title_open = true;
            self.clear_accumulated_motion();
            return;
        }

        for asked in &controls.asked {
            match asked.as_str() {
                "close" | "close_guide" => {
                    if self.guide_open {
                        self.guide_open = false;
                        self.commands.push_back(GuideCommand::SetGuideOpen(false));
                    }
                }
                "back_to_title" => {
                    if self.guide_open {
                        self.guide_open = false;
                        self.commands.push_back(GuideCommand::SetGuideOpen(false));
                    }
                    self.title_open = true;
                }
                "start_game" => self.title_open = false,
                "mode_free" | "lesson_0" => {
                    self.title_mode = TitleMode::Free;
                    self.commands.push_back(GuideCommand::SetLesson(0));
                }
                "mode_dob" | "lesson_1" => {
                    self.title_mode = TitleMode::Dob;
                    self.commands.push_back(GuideCommand::SetLesson(1));
                }
                "mode_eq" | "lesson_2" => {
                    self.title_mode = TitleMode::Eq;
                    self.commands.push_back(GuideCommand::SetLesson(2));
                }
                "night_oct21" => {
                    self.commands.push_back(GuideCommand::SetNightPreset(NightPreset::Autumn.as_u8()));
                    self.commands.push_back(GuideCommand::SetMoonMode(MoonMode::Natural.as_u8()));
                }
                "night_autumn" => {
                    self.commands.push_back(GuideCommand::SetNightPreset(NightPreset::Autumn.as_u8()));
                }
                "night_winter" => {
                    self.commands.push_back(GuideCommand::SetNightPreset(NightPreset::Winter.as_u8()));
                }
                "night_spring" => {
                    self.commands.push_back(GuideCommand::SetNightPreset(NightPreset::Spring.as_u8()));
                }
                "night_summer" => {
                    self.commands.push_back(GuideCommand::SetNightPreset(NightPreset::Summer.as_u8()));
                }
                "night_real" => {
                    self.commands.push_back(GuideCommand::SetRealTonight(seasons::OCT_21_2020_UNIX_S as u64));
                }
                "moon_natural" => {
                    self.commands.push_back(GuideCommand::SetMoonMode(MoonMode::Natural.as_u8()));
                }
                "night_newmoon" | "moon_new" => {
                    self.commands.push_back(GuideCommand::SetMoonMode(MoonMode::NewMoon.as_u8()));
                }
                "moon_half" => {
                    self.commands.push_back(GuideCommand::SetMoonMode(MoonMode::HalfMoon.as_u8()));
                }
                "moon_full" => {
                    self.commands.push_back(GuideCommand::SetMoonMode(MoonMode::FullMoon.as_u8()));
                }
                "weather_0" => self.commands.push_back(GuideCommand::SetWeather(0)),
                "weather_1" => self.commands.push_back(GuideCommand::SetWeather(1)),
                "weather_2" => self.commands.push_back(GuideCommand::SetWeather(2)),
                "weather_3" => self.commands.push_back(GuideCommand::SetWeather(3)),
                "pad_up" => self.commands.push_back(GuideCommand::PadKey(pad_key_to_u8(PadKey::Up))),
                "pad_down" => self.commands.push_back(GuideCommand::PadKey(pad_key_to_u8(PadKey::Down))),
                "pad_left" => self.commands.push_back(GuideCommand::PadKey(pad_key_to_u8(PadKey::Left))),
                "pad_right" => self.commands.push_back(GuideCommand::PadKey(pad_key_to_u8(PadKey::Right))),
                "pad_enter" => {
                    if pad.screen() == PadScreen::AlignSelect
                        && pad.align_step == goto_pad::ALIGN_STEP_CENTER
                        && (optics.goto_obstructed() || pad.notice() == PadNotice::MountObstructed)
                    {
                        self.set_toast(PadNotice::MountObstructed.message(), 4.2, "warn");
                    }
                    self.commands.push_back(GuideCommand::PadKey(pad_key_to_u8(PadKey::Enter)));
                }
                "pad_back" => self.commands.push_back(GuideCommand::PadKey(pad_key_to_u8(PadKey::Back))),
                "pad_rate" => self.commands.push_back(GuideCommand::PadKey(pad_key_to_u8(PadKey::Rate))),
                "pad_menu" => self.commands.push_back(GuideCommand::PadKey(pad_key_to_u8(PadKey::Menu))),
                "pad_stop" => self.commands.push_back(GuideCommand::PadKey(pad_key_to_u8(PadKey::Stop))),
                "pad_close" => self.commands.push_back(GuideCommand::ClosePad),
                "laser" | "laser_target" => {
                    self.commands.push_back(GuideCommand::EnableLaser);
                    if self.guide_open {
                        self.guide_open = false;
                        self.commands.push_back(GuideCommand::SetGuideOpen(false));
                    }
                }
                "clear-target" | "clear_target" => {
                    self.commands.push_back(GuideCommand::ClearTarget);
                }
                "restart_world" | "wait_0" | "wait 0" => {
                    self.guide_open = false;
                    self.watch_open = false;
                    self.gear.set_watch_raised(false);
                    self.constellations = false;
                    self.commands.push_back(GuideCommand::WaitMinutes(0));
                }
                "wait_15" => self.commands.push_back(GuideCommand::WaitMinutes(15)),
                "wait_60" => self.commands.push_back(GuideCommand::WaitMinutes(60)),
                "wait_180" => self.commands.push_back(GuideCommand::WaitMinutes(180)),
                "tab_sky" => self.guide_tab = GuideTab::Sky,
                "tab_gear" => self.guide_tab = GuideTab::Gear,
                "tab_nights" => self.guide_tab = GuideTab::Nights,
                "tab_workshop" => self.guide_tab = GuideTab::Workshop,
                "tab_club" => self.guide_tab = GuideTab::Club,
                "tab_keys" => self.guide_tab = GuideTab::Keys,
                "wb_open" => {
                    if self.guide_open {
                        self.guide_open = false;
                        self.commands.push_back(GuideCommand::SetGuideOpen(false));
                    }
                    self.commands.push_back(GuideCommand::OpenWorkbench);
                }
                "wb_close" => self.commands.push_back(GuideCommand::CloseWorkbench),
                "wb_remove_pri" => self.commands.push_back(GuideCommand::RemovePrimaryMirror),
                "wb_reinstall_pri" => self.commands.push_back(GuideCommand::ReinstallPrimaryMirror),
                "wb_clean" => self.commands.push_back(GuideCommand::CleanPrimaryMirror),
                "wb_clips" => self.commands.push_back(GuideCommand::RelieveMirrorClips),
                "wb_focuser" => self.commands.push_back(GuideCommand::TightenFocuserTension),
                "wb_worm" => self.commands.push_back(GuideCommand::TuneEqBacklash),
                "wb_finder" => self.commands.push_back(GuideCommand::AlignFinderBench),
                "wb_laser_insert" => self.commands.push_back(GuideCommand::ToggleLaserInserted),
                "wb_laser_power" => self.commands.push_back(GuideCommand::ToggleLaserPower),
                "wb_to_patio" => self.commands.push_back(GuideCommand::TakeTubeToPatio),
                "wb_to_bench" => self.commands.push_back(GuideCommand::ReturnTubeToBench),
                "wb_star_test" => self.commands.push_back(GuideCommand::RunPatioStarTest),
                "wb_collect" => self.commands.push_back(GuideCommand::CollectRepairPayout),
                "cam_cooler" => self.commands.push_back(GuideCommand::ToggleCameraCooler),
                "cam_stack" => self.commands.push_back(GuideCommand::ToggleCameraStack),
                "cam_sub" => self.commands.push_back(GuideCommand::CaptureCameraSub),
                "cam_clear" => self.commands.push_back(GuideCommand::ClearCameraStack),
                _ => {
                    if let Some((verb, arg)) = asked.split_once(' ') {
                        match verb {
                            "target" => {
                                if let Ok(idx) = arg.parse::<usize>()
                                    && idx < guide::TARGETS.len()
                                {
                                    self.last_debug_target = Some(idx);
                                    self.commands.push_back(GuideCommand::SelectTarget(idx));
                                }
                            }
                            "wait" => {
                                if let Ok(mins) = arg.parse::<u32>() {
                                    self.commands.push_back(GuideCommand::WaitMinutes(mins.min(900)));
                                }
                            }
                            "night_real" => {
                                if let Ok(unix_s) = arg.parse::<u64>() {
                                    self.commands.push_back(GuideCommand::SetRealTonight(unix_s));
                                }
                            }
                            "wb_accept" => {
                                if let Ok(id) = arg.parse::<u8>() {
                                    self.commands.push_back(GuideCommand::AcceptRepairTicket(id));
                                }
                            }
                            "wb_bolt" => {
                                let mut parts = arg.split_whitespace();
                                if let (Some(b), Some(t)) = (parts.next(), parts.next())
                                    && let (Ok(bolt), Ok(tighten)) = (b.parse::<u8>(), t.parse::<u8>())
                                {
                                    self.commands.push_back(GuideCommand::TurnCellBolt {
                                        bolt,
                                        tighten: tighten != 0,
                                    });
                                }
                            }
                            "wb_sec" => {
                                let mut parts = arg.split_whitespace();
                                if let (Some(s), Some(d)) = (parts.next(), parts.next())
                                    && let (Ok(screw), Ok(dir)) = (s.parse::<u8>(), d.parse::<i8>())
                                {
                                    self.commands.push_back(GuideCommand::TurnSecScrew { screw, dir });
                                }
                            }
                            "wb_pri" => {
                                let mut parts = arg.split_whitespace();
                                if let (Some(k), Some(d)) = (parts.next(), parts.next())
                                    && let (Ok(knob), Ok(dir)) = (k.parse::<u8>(), d.parse::<i8>())
                                {
                                    self.commands.push_back(GuideCommand::TurnPriKnob { knob, dir });
                                }
                            }
                            "shop_buy" => {
                                if let Ok(id) = arg.parse::<u8>() {
                                    self.commands.push_back(GuideCommand::BuyUpgrade(id));
                                }
                            }
                            "cam_mode" => {
                                if let Ok(m) = arg.parse::<u8>() {
                                    self.commands.push_back(GuideCommand::SetSensorMode(m));
                                }
                            }
                            "cam_exp" => {
                                if let Ok(e) = arg.parse::<u8>() {
                                    self.commands.push_back(GuideCommand::SetCameraExposure(e));
                                }
                            }
                            "site_go" => {
                                if let Ok(s) = arg.parse::<u8>() {
                                    self.commands.push_back(GuideCommand::TravelToSite(s));
                                }
                            }
                            "site_buy" => {
                                if let Ok(s) = arg.parse::<u8>() {
                                    self.commands.push_back(GuideCommand::UnlockSiteCredits(s));
                                }
                            }
                            "weather" => {
                                if let Ok(w) = arg.parse::<u8>()
                                    && w <= 3
                                {
                                    self.commands.push_back(GuideCommand::SetWeather(w));
                                }
                            }
                            _ => {}
                        }
                    }
                }
            }
        }

        if self.guide_open {
            self.zoom_held = false;
            self.clear_accumulated_motion();
            return;
        }

        if aim.controls_mount() && !self.debug_open && !controls.struck.contains("guide") {
            if controls.struck.contains("slew_slower") {
                self.commands.push_back(GuideCommand::SlewSlower);
            }
            if controls.struck.contains("slew_faster") {
                self.commands.push_back(GuideCommand::SlewFaster);
            }
        }

        if view == VIEW_WORKBENCH {
            let dir = if controls.is_down("fine") { 1 } else { 2 };
            if controls.struck.contains("Digit1") {
                self.commands.push_back(GuideCommand::TurnSecScrew { screw: 0, dir });
            }
            if controls.struck.contains("Digit2") {
                self.commands.push_back(GuideCommand::TurnSecScrew { screw: 1, dir });
            }
            if controls.struck.contains("Digit3") {
                self.commands.push_back(GuideCommand::TurnSecScrew { screw: 2, dir });
            }
            if controls.struck.contains("Digit4") {
                self.commands.push_back(GuideCommand::TurnPriKnob { knob: 0, dir });
            }
            if controls.struck.contains("Digit5") {
                self.commands.push_back(GuideCommand::TurnPriKnob { knob: 1, dir });
            }
            if controls.struck.contains("Digit6") {
                self.commands.push_back(GuideCommand::TurnPriKnob { knob: 2, dir });
            }
            if controls.struck.contains("leave") {
                self.commands.push_back(GuideCommand::CloseWorkbench);
            }
            self.zoom_held = false;
            self.clear_accumulated_motion();
            return;
        }

        if view == VIEW_PAD {
            if controls.struck.contains("ahead") || controls.struck.contains("ArrowUp") {
                self.commands.push_back(GuideCommand::PadKey(pad_key_to_u8(PadKey::Up)));
            }
            if controls.struck.contains("back") || controls.struck.contains("ArrowDown") {
                self.commands.push_back(GuideCommand::PadKey(pad_key_to_u8(PadKey::Down)));
            }
            if controls.struck.contains("left") || controls.struck.contains("ArrowLeft") {
                self.commands.push_back(GuideCommand::PadKey(pad_key_to_u8(PadKey::Left)));
            }
            if controls.struck.contains("right") || controls.struck.contains("ArrowRight") {
                self.commands.push_back(GuideCommand::PadKey(pad_key_to_u8(PadKey::Right)));
            }
            if controls.struck.contains("Enter") || controls.struck.contains("Space") {
                if pad.screen() == PadScreen::AlignSelect
                    && pad.align_step == goto_pad::ALIGN_STEP_CENTER
                    && (optics.goto_obstructed() || pad.notice() == PadNotice::MountObstructed)
                {
                    self.set_toast(PadNotice::MountObstructed.message(), 4.2, "warn");
                }
                self.commands.push_back(GuideCommand::PadKey(pad_key_to_u8(PadKey::Enter)));
            }
            if controls.struck.contains("Backspace") {
                self.commands.push_back(GuideCommand::PadKey(pad_key_to_u8(PadKey::Back)));
            }
            if !self.debug_open && (controls.struck.contains("clutch") || controls.struck.contains("KeyR")) {
                self.commands.push_back(GuideCommand::PadKey(pad_key_to_u8(PadKey::Rate)));
            }
            if controls.struck.contains("KeyM") {
                self.commands.push_back(GuideCommand::PadKey(pad_key_to_u8(PadKey::Menu)));
            }
            if controls.struck.contains("remove") || controls.struck.contains("KeyX") {
                self.commands.push_back(GuideCommand::PadKey(pad_key_to_u8(PadKey::Stop)));
            }
            if controls.struck.contains("leave") || controls.struck.contains("goto") {
                self.commands.push_back(GuideCommand::ClosePad);
            }
            self.zoom_held = false;
            self.clear_accumulated_motion();
            return;
        }

        if story
            && view == 0
            && !self.is_mouse_free()
            && controls.struck.contains("use")
            && let Some(station) = self.reader.target
        {
            self.reader.activate(station, &mut self.commands);
            self.consume_use = true;
            self.mouse_captured = false;
            self.zoom_held = false;
            self.clear_accumulated_motion();
            return;
        }

        // A second tap can still be waiting for its release tick when
        // the third arrives. Count distinct strikes, never held frames.
        if controls.struck.contains("use") {
            self.pending_uses += 1;
        }
        for &(action, bit) in LATCHED_BUTTONS {
            if controls.struck.contains(action) {
                self.pending_buttons |= bit;
            }
        }

        if controls.struck.contains("chart") {
            self.constellations = !self.constellations;
        }
        if controls.struck.contains("wide") && view == 0 {
            self.watch_open = !self.watch_open;
            self.gear.set_watch_raised(self.watch_open);
        }
        if controls.struck.contains("flashlight")
            && matches!(view, 0 | VIEW_GRAB | VIEW_EQ_LEVEL | VIEW_EQ_BALANCE | VIEW_EQ_AIM | VIEW_EQ_TILT)
        {
            if !tools_flashlight_owned(&field_tools) {
                self.set_toast(
                    "Pick up the red flashlight from the west shed shelf by the door first",
                    2.5,
                    "",
                );
            } else {
                self.commands.push_back(GuideCommand::ToggleFlashlight);
            }
        }
        let house_life = world
            .only::<HouseLife>()
            .and_then(|root| world.get::<HouseLife>(root))
            .copied()
            .unwrap_or_default();
        if view == 0 && house_life.is_seated() && controls.struck.contains("Space") {
            self.commands.push_back(GuideCommand::StandUp);
        }
        if controls.struck.contains("binoculars") && matches!(view, 0 | VIEW_BINOS) {
            if house_life.binoculars_state() == BinocularsState::OnCoffeeTable {
                self.set_toast(
                    "Pick up the 10×50 binoculars from the living room coffee table first",
                    3.0,
                    "",
                );
            } else {
                self.commands.push_back(GuideCommand::ToggleBinoculars);
            }
        }
        if controls.struck.contains("compass") && view == 0 {
            if !tools_compass_owned(&field_tools) {
                self.set_toast(
                    "Pick up the brass compass from the west shed shelf by the door first",
                    2.5,
                    "",
                );
            } else {
                self.commands.push_back(GuideCommand::ToggleCompass);
            }
        }
        if !story && controls.struck.contains("goto") {
            if !optics.goto_plugged {
                self.set_toast(
                    "Pick up the GoTo hand controller from the west shed shelf by the door and plug it into the EQ mount first",
                    3.0,
                    "",
                );
            } else if matches!(view, 1 | 2)
                && pad.screen() == PadScreen::AlignSelect
                && pad.align_step == goto_pad::ALIGN_STEP_CENTER
            {
                if optics.goto_obstructed() || pad.notice() == PadNotice::MountObstructed {
                    self.set_toast(PadNotice::MountObstructed.message(), 4.2, "warn");
                }
                self.commands.push_back(GuideCommand::ConfirmAlign);
            } else if field_tools.selected_spec().is_some() {
                self.commands.push_back(GuideCommand::SlewGoto);
            } else {
                self.commands.push_back(GuideCommand::OpenPad);
            }
        }
        if controls.struck.contains("headlamp")
            && matches!(view, 0 | VIEW_GRAB | VIEW_EQ_LEVEL | VIEW_EQ_BALANCE | VIEW_EQ_AIM | VIEW_EQ_TILT)
            && !field_tools.headlamp_owned
        {
            self.set_toast("Pick up the headlamp from the shed hook first", 2.5, "");
        }
        if view == 0 {
            let live_target = if self.last_target.primary.is_some() || self.last_target.secondary.is_some() {
                self.last_target
            } else {
                inspect_target(world, me)
            };
            if let Some(fast) = items::rig_fasteners(world) {
                if controls.struck.contains("use")
                    && matches!(
                        live_target.primary,
                        Some(WorldTarget::Item(
                            ItemAction::RoughNorth(_)
                                | ItemAction::SetLatitude(_)
                                | ItemAction::PolarAlign(_)
                        ))
                    )
                    && !fast.all_pier_bolts_tight()
                {
                    self.set_toast(
                        format!(
                            "Aim at each EQ pier bolt and press E to tighten ({}/{LOCK_SCREWS_TOTAL} tight)",
                            fast.pier_bolts_tight()
                        ),
                        3.5,
                        "warn",
                    );
                }
                if controls.struck.contains("remove")
                    && let Some(ItemAction::Remove(ent)) = live_target.secondary
                {
                    if world.get::<GearItem>(ent).is_some_and(|g| items::is_equatorial_mount(g.kind))
                        && !fast.can_remove_eq_head()
                    {
                        self.set_toast(
                            "Unscrew all EQ pier bolts first (aim at each bolt and press X)",
                            3.5,
                            "warn",
                        );
                    } else if world.get::<GearItem>(ent).is_some_and(|g| g.kind == PART_ALTAZ_HEAD)
                        && !fast.can_remove_altaz_head()
                    {
                        self.set_toast(
                            "Unscrew Alt-Az tripod pier bolt first (aim at bolt and press X)",
                            3.5,
                            "warn",
                        );
                    }
                }
            }
        }

        self.eq_input_right = controls.axis("right", "left");
        self.eq_input_ahead = controls.axis("ahead", "back");
        self.eq_fine_held = controls.is_down("fine");
        self.zoom_held = matches!(view, 0 | VIEW_GRAB | VIEW_EQ_LEVEL | VIEW_EQ_BALANCE)
            && (controls.is_down("zoom") || controls.is_down("Mouse2"));
        let gain = if view == 0 {
            self.yard_fov() / YARD_FOV
        } else if controls.is_down("fine") {
            0.16
        } else {
            1.0
        };
        let gain = if view == VIEW_GRAB { gain * self.yard_fov() / YARD_FOV } else { gain };
        let eq_mouse_locked = (aim.is_eq_mounted() && matches!(view, 1 | 2 | VIEW_CAMERA))
            || (view == VIEW_GRAB && aim.is_eq_mounted() && aim.is_eq_locked());
        if !eq_mouse_locked && !(self.debug_open && !controls.locked) {
            self.left += controls.turn().0 * gain;
            self.up += controls.turn().1 * gain;
        }
        if view == 1 && aim.is_red_dot() {
            if controls.wheel != 0.0 {
                self.red_dot_brightness = (self.red_dot_brightness + controls.wheel * 0.08).clamp(0.15, 1.0);
            }
            if controls.struck.contains("focus_out") {
                self.red_dot_brightness = (self.red_dot_brightness + 0.05).clamp(0.15, 1.0);
            }
            if controls.struck.contains("focus_in") {
                self.red_dot_brightness = (self.red_dot_brightness - 0.05).clamp(0.15, 1.0);
            }
        } else if view == 2 || view == VIEW_CAMERA || view == VIEW_EQ_BALANCE {
            if controls.wheel != 0.0 {
                self.focus += controls.wheel * 0.5;
            }
            if controls.struck.contains("focus_out") {
                self.pending_focus_out = true;
            }
            if controls.struck.contains("focus_in") {
                self.pending_focus_in = true;
            }
        }
    }

    fn control(&mut self, controls: &Controls, _: &World, _: Entity) -> Input {
        let command = self.commands.pop_front().map_or(0, GuideCommand::pack);
        if self.reader.open() || self.title_open || self.guide_open || self.pad_open || self.workbench_open {
            self.manual_slew_active = false;
            self.pending_buttons = 0;
            self.pending_uses = 0;
            self.last_sent_buttons = 0;
            self.clear_accumulated_motion();
            return Input { command, ..Input::default() };
        }
        let mut key_focus = controls.axis("focus_out", "focus_in") * 0.25;
        let pending_out = std::mem::take(&mut self.pending_focus_out);
        let pending_in = std::mem::take(&mut self.pending_focus_in);
        if key_focus == 0.0 {
            if pending_out {
                key_focus += 0.25;
            }
            if pending_in {
                key_focus -= 0.25;
            }
        }
        let right = controls.axis("right", "left");
        let ahead = controls.axis("ahead", "back");
        self.eq_input_right = right;
        self.eq_input_ahead = ahead;
        self.eq_fine_held = controls.is_down("fine");
        let look_left = std::mem::take(&mut self.left);
        let look_up = std::mem::take(&mut self.up);
        self.manual_slew_active =
            right.abs() > 1e-4 || ahead.abs() > 1e-4 || look_left.abs() > 1e-5 || look_up.abs() > 1e-5;
        let mut held_buttons = controls.buttons(&[
            ("use", USE),
            ("leave", LEAVE),
            ("wide", WIDE),
            ("fine", FINE),
            ("remove", REMOVE),
            ("clutch", CLUTCH),
            ("headlamp", HEADLAMP),
            ("laser", LASER),
            ("guide", GUIDE),
            ("crouch", CROUCH),
        ]);
        if self.consume_use {
            held_buttons &= !USE;
        }
        // Deliver latched rising-edge taps from `look()`. If a freshly tapped edge button (or a
        // released brief tap of `CLUTCH`) was ALREADY high on the previous input tick, force a
        // 1-tick `0` gap and keep the bit latched for the very next tick so the server's
        // `input.buttons & !aim.held` rising-edge detector never drops it — while never punching
        // a gap into a continuously held `CLUTCH` (`R+WASD` finder align / collimation).
        let latched = self.pending_buttons | if self.pending_uses > 0 { USE } else { 0 };
        let retrigger = latched & self.last_sent_buttons & (EDGE_ONLY_BUTTONS | !held_buttons);
        let deliver = latched & !retrigger;
        self.pending_buttons = retrigger & !USE;
        if deliver & USE != 0 {
            self.pending_uses -= 1;
        }
        let buttons = (held_buttons & !retrigger) | deliver;
        self.last_sent_buttons = buttons;
        Input {
            right,
            ahead,
            look_left,
            look_up,
            buttons,
            focus_delta: std::mem::take(&mut self.focus) + key_focus,
            command,
        }
    }

    fn camera(&self, session: &Session<Telescope>, now: f64) -> Option<Camera> {
        let (world, me) = (&session.world, session.me);
        let body = session.shown(me, now)?;
        let mut aim = world.get_or_default::<Aim>(me);
        let optic = aim.optic();
        if aim.view == 0 {
            let spot = self.standing_eye(session, &body, now)?;
            return Some(Camera { spot, field_of_view: self.yard_fov() });
        }
        if aim.view == VIEW_BINOS {
            let legs = Legs { eyes: self.eye_height(), ..*world.get::<Legs>(me)? };
            let mut base_eye = eyes(&body, world.get::<Walker>(me)?, &legs);
            let (seat_blend, seat) = self.preview_seat_blend(world, now);
            if seat_blend > 1e-4 && seat.is_seated() {
                let eased = seat_blend * seat_blend * (3.0 - 2.0 * seat_blend);
                let pose = house_life::seat_pose(seat);
                base_eye.at = base_eye.at.narrow().blend(pose.eye_world_pos(), eased).wide();
            }
            aim.nudge(-self.left, self.up);
            let spot = Spot { at: base_eye.at, turn: Optic::Binoculars.turn(aim.tube()), place: body.place };
            return Some(Camera { spot, field_of_view: Optic::Binoculars.fov() });
        }
        if aim.view == VIEW_WORKBENCH {
            let anchor = items::SHED_WORKBENCH_LASER + Vec3::new(-0.55, 0.42, 0.05);
            let look_vec = (items::SHED_WORKBENCH_LASER + Vec3::Y * 0.08) - anchor;
            let turn = Quat::facing(look_vec.direction_or(Vec3::X), Vec3::Y);
            let spot = Spot { at: anchor.wide(), turn, place: body.place };
            return Some(Camera { spot, field_of_view: 52.0 * DEG });
        }
        if aim.view == VIEW_EQ_BALANCE {
            let legs = Legs { eyes: self.eye_height(), ..*world.get::<Legs>(me)? };
            let base_eye = eyes(&body, world.get::<Walker>(me)?, &legs);
            let pivot = items::find_kind(world, PART_TRIPOD)
                .and_then(|e| world.get::<Spot>(e))
                .map(|s| s.at.narrow() + Vec3::Y * (items::TRIPOD_TOP_HEIGHT + 0.14))
                .or_else(|| {
                    items::active_equatorial_head(world)
                        .map(|(e, _)| e)
                        .or_else(|| items::find_kind(world, PART_EQ_HEAD))
                        .and_then(|e| world.get::<Spot>(e))
                        .map(|s| s.at.narrow() + Vec3::Y * 0.14)
                });
            let (cam_pos, cam_turn) = if let Some(pivot_at) = pivot {
                let horiz_vec = (base_eye.at.narrow() - pivot_at).along_plane(Vec3::Y);
                let approach_dir = horiz_vec.direction_or(Vec3::X);
                let frame_dist = horiz_vec.length().clamp(1.35, 1.85);
                let eye_y = base_eye.at.y as f32;
                let desired_cam = Vec3::new(
                    pivot_at.x + approach_dir.x * frame_dist,
                    eye_y.clamp(pivot_at.y + 0.04, pivot_at.y + 0.36),
                    pivot_at.z + approach_dir.z * frame_dist,
                );
                let what = What::layers(layer::SOLID).without(items::LAYER_GEAR).but(me);
                let pos = pivot_at
                    + clamp_offset_against_solids(
                        world,
                        body.place,
                        pivot_at,
                        desired_cam - pivot_at,
                        0.16,
                        what,
                    );
                let look_vec = pivot_at - pos;
                let horiz = look_vec.along_plane(Vec3::Y).length();
                let pitch = atan2(look_vec.y, horiz).clamp(-1.45, 1.45);
                let yaw = if horiz > 1e-3 { atan2(-look_vec.x, -look_vec.z) } else { 0.0 };
                (pos, (Quat::around(Vec3::Y, yaw) * Quat::around(Vec3::X, pitch)).normalized())
            } else {
                (base_eye.at.narrow(), base_eye.turn)
            };
            let spot = Spot { at: cam_pos.wide(), turn: cam_turn, place: body.place };
            return Some(Camera { spot, field_of_view: self.yard_fov() });
        }
        if aim.view == VIEW_EQ_LEVEL || aim.view == VIEW_PAD {
            let legs = Legs { eyes: self.eye_height(), ..*world.get::<Legs>(me)? };
            let base_eye = eyes(&body, world.get::<Walker>(me)?, &legs);
            let focus_at = if aim.view == VIEW_EQ_LEVEL {
                items::find_kind(world, PART_TRIPOD)
                    .and_then(|e| world.get::<Spot>(e))
                    .map(|s| s.at.narrow() + Vec3::Y * items::TRIPOD_TOP_HEIGHT)
            } else {
                items::active_equatorial_head(world)
                    .map(|(e, _)| e)
                    .or_else(|| items::find_kind(world, PART_EQ_HEAD))
                    .or_else(|| items::find_kind(world, PART_HAND_PAD))
                    .and_then(|e| world.get::<Spot>(e))
                    .map(|s| s.at.narrow() + Vec3::Y * 0.14)
            };
            let turn = if let Some(target_at) = focus_at {
                let look_vec = target_at - base_eye.at.narrow();
                let horiz = look_vec.along_plane(Vec3::Y).length();
                let pitch = atan2(look_vec.y, horiz).clamp(-1.45, 1.45);
                let yaw = if horiz > 1e-3 { atan2(-look_vec.x, -look_vec.z) } else { 0.0 };
                (Quat::around(Vec3::Y, yaw) * Quat::around(Vec3::X, pitch)).normalized()
            } else {
                base_eye.turn
            };
            let spot = Spot { at: base_eye.at, turn, place: body.place };
            return Some(Camera { spot, field_of_view: self.yard_fov() });
        }
        if aim.view == VIEW_EQ_AIM {
            let mut eq = items::eq_setup(world).unwrap_or_else(EqSetup::on_patio);
            if let Some((smooth_az, smooth_lat, _, _, _)) = self.preview_smooth_eq(world, aim.view, now) {
                eq.polar_az_err_deg = smooth_az;
                eq.polar_alt_err_deg = smooth_lat - eq_sim::SITE_LAT_DEG;
            }
            let tripod_at = items::find_kind(world, PART_TRIPOD)
                .and_then(|e| world.get::<Spot>(e))
                .map_or(body.at.narrow(), |s| s.at.narrow());
            let dec_slide_m = items::rig_optics(world).map_or(0.0, |o| o.dec_slide_m);
            let is_harmonic =
                items::active_equatorial_head(world).is_some_and(|(_, g)| items::is_harmonic_mount(g.kind));
            let rig = if is_harmonic {
                items::harmonic_rig_pose(tripod_at, Quat::NONE, eq, dec_slide_m)
            } else {
                items::eq_rig_pose(tripod_at, Quat::NONE, eq, dec_slide_m)
            };
            let head_fwd = rig.head_turn.forward().along_plane(Vec3::Y).direction_or(-Vec3::Z);
            let yaw = atan2(-head_fwd.x, -head_fwd.z);
            let anchor = rig.head_at + Vec3::Y * 0.22;
            let desired = -head_fwd * 0.95;
            let what = What::layers(layer::SOLID).without(items::LAYER_GEAR).but(me);
            let cam_pos =
                anchor + clamp_offset_against_solids(world, body.place, anchor, desired, 0.16, what);
            let cam_turn = (Quat::around(Vec3::Y, yaw) * Quat::around(Vec3::X, 20.0 * DEG)).normalized();
            let spot = Spot { at: cam_pos.wide(), turn: cam_turn, place: body.place };
            return Some(Camera { spot, field_of_view: 54.0 * DEG });
        }
        if aim.view == VIEW_EQ_TILT {
            let mut eq = items::eq_setup(world).unwrap_or_else(EqSetup::on_patio);
            if let Some((smooth_az, smooth_lat, _, _, _)) = self.preview_smooth_eq(world, aim.view, now) {
                eq.polar_az_err_deg = smooth_az;
                eq.polar_alt_err_deg = smooth_lat - eq_sim::SITE_LAT_DEG;
            }
            let tripod_at = items::find_kind(world, PART_TRIPOD)
                .and_then(|e| world.get::<Spot>(e))
                .map_or(body.at.narrow(), |s| s.at.narrow());
            let dec_slide_m = items::rig_optics(world).map_or(0.0, |o| o.dec_slide_m);
            let is_harmonic =
                items::active_equatorial_head(world).is_some_and(|(_, g)| items::is_harmonic_mount(g.kind));
            let rig = if is_harmonic {
                items::harmonic_rig_pose(tripod_at, Quat::NONE, eq, dec_slide_m)
            } else {
                items::eq_rig_pose(tripod_at, Quat::NONE, eq, dec_slide_m)
            };
            let side_sign =
                if (body.at.narrow() - rig.head_at).dot(rig.head_turn.right()) >= 0.0 { 1.0 } else { -1.0 };
            let side_dir = rig.head_turn.turn(Vec3::X * side_sign).direction_or(Vec3::X);
            let dial_at = if is_harmonic {
                items::harmonic_latitude_dial_at(&rig, side_sign, items::HARMONIC_DEFAULT_DIMS)
            } else {
                rig.head_at + rig.head_turn.turn(items::EQ_PIVOT + Vec3::X * (0.060 * side_sign))
            };
            let desired = side_dir * 0.36 + Vec3::Y * 0.015;
            let what = What::layers(layer::SOLID).without(items::LAYER_GEAR).but(me);
            let cam_pos =
                dial_at + clamp_offset_against_solids(world, body.place, dial_at, desired, 0.08, what);
            let cam_turn = Quat::facing((dial_at - cam_pos).direction_or(-side_dir), Vec3::Y);
            let spot = Spot { at: cam_pos.wide(), turn: cam_turn, place: body.place };
            return Some(Camera { spot, field_of_view: 34.0 * DEG });
        }
        if aim.view == VIEW_EQ_POLAR {
            let eq = items::eq_setup(world).unwrap_or_else(EqSetup::on_patio);
            let axis = eq.polar_axis();
            let bore_at = if let Some((kind, rig)) = items::live_equatorial_rig_pose(world) {
                if items::is_harmonic_mount(kind) {
                    items::harmonic_polar_bore_at(&rig, items::HARMONIC_DEFAULT_DIMS)
                } else {
                    rig.head_at + Vec3::Y * 0.16
                }
            } else {
                items::active_equatorial_head(world)
                    .map(|(e, _)| e)
                    .or_else(|| items::find_kind(world, PART_EQ_HEAD))
                    .and_then(|e| world.get::<Spot>(e))
                    .map_or_else(|| body.at.narrow() + Vec3::Y * 1.1, |s| s.at.narrow() + Vec3::Y * 0.16)
            };
            let at = bore_at + axis * 0.65;
            let spot = Spot { at: at.wide(), turn: Quat::facing(axis, Vec3::Y), place: body.place };
            return Some(Camera { spot, field_of_view: POLAR_SCOPE_FOV });
        }
        if aim.view == VIEW_GRAB {
            let legs = Legs { eyes: self.eye_height(), ..*world.get::<Legs>(me)? };
            let base_eye = eyes(&body, world.get::<Walker>(me)?, &legs);
            if !(aim.is_eq_mounted() && aim.is_eq_locked()) {
                aim.nudge(-self.left, self.up);
            }
            let (grab_pos, grab_turn) =
                self.preview_grab_camera(world, me, body.place, body.at.y as f32, aim, now);
            let t = self.grab_t.clamp(0.0, 1.0);
            let eased = t * t * (3.0 - 2.0 * t);
            let at = base_eye.at.narrow().blend(grab_pos, eased);
            let turn = base_eye.turn.blend(grab_turn, eased);
            let spot = Spot { at: at.wide(), turn, place: body.place };
            return Some(Camera { spot, field_of_view: self.yard_fov() });
        }
        let allow_mouse_nudge = if aim.is_eq_mounted() {
            !matches!(aim.view, 1 | 2 | VIEW_CAMERA) && !aim.is_eq_locked()
        } else {
            true
        };
        if allow_mouse_nudge {
            aim.nudge(-self.left, self.up);
        }
        let optics = items::rig_optics(world).unwrap_or_default();
        let mut tracked_az = aim.az;
        let mut tracked_alt = aim.alt;
        if (aim.view == 2 || aim.view == VIEW_CAMERA)
            && aim.is_tracking()
            && !self.manual_slew_active
            && !optics.goto_active
            && let Some(eq) = items::eq_setup(world)
            && let Some(root) = world.only::<HouseLights>()
        {
            let server_elapsed = f64::from(world.get_or_default::<HouseLights>(root).elapsed);
            let (smooth_elapsed, _, _) = self.preview_smooth_elapsed(world, now);
            let delta_s = smooth_elapsed - server_elapsed;
            if delta_s.abs() > 1e-7 {
                let tracked_dir = Quat::around(eq.polar_axis(), -(delta_s * sky::SIDEREAL) as f32)
                    .turn(aim.tube().forward());
                let (az, alt) = sky::angles(tracked_dir);
                tracked_az = az;
                tracked_alt = alt.clamp(-4.0 * DEG, 90.0 * DEG);
            }
        }
        let tube = sky::pointing(tracked_az, tracked_alt);
        let view_turn = if aim.view == 1 {
            optics.apply_finder_offset(tube)
        } else if aim.view == 2 && self.vib_amp >= 1e-5 {
            let vib_az = self.vib_amp * sin(self.vib_phase);
            let vib_alt = self.vib_amp * 0.65 * cos(self.vib_phase * 1.17);
            sky::pointing(tracked_az + vib_az, tracked_alt + vib_alt)
        } else {
            tube
        };
        let bearing = bearing_for_observer(world);
        let spot = Spot {
            at: (bearing + tube.forward() * 0.59).wide(),
            turn: optic.turn(view_turn),
            place: body.place,
        };
        Some(Camera { spot, field_of_view: optic.fov() })
    }

    fn show(&mut self, session: &Session<Telescope>, now: f64, scene: &mut Scene, page: &mut Page) {
        if let Some(opening) = &mut self.opening {
            opening.update(page);
            // Starting play also retires the tracker if a file never arrived.
            if opening.waiting.is_empty() || !self.title_open {
                self.opening = None;
            }
        }
        let (world, me) = (&session.world, session.me);
        let Some(root) = world.only::<HouseLights>() else { return };
        let lights = world.get_or_default::<HouseLights>(root);
        let doors = world.get_or_default::<HouseDoors>(root);
        let toys = world.get_or_default::<HouseToys>(root);
        let house_life = world.get_or_default::<HouseLife>(root);
        let field_tools = world.get_or_default::<FieldTools>(root);
        let optics = world.get_or_default::<RigOptics>(root);
        let fast = world.get_or_default::<RigFasteners>(root);
        let pad = world.get_or_default::<GotoPad>(root);
        let night_cfg = world.get_or_default::<NightConfig>(root);
        let workshop = world.get_or_default::<WorkshopState>(root);
        let obs_prog = world.get_or_default::<ObservatoryProgress>(root);
        let moonless = night_cfg.moon_mode() == MoonMode::NewMoon;
        let flashlight_owned = tools_flashlight_owned(&field_tools);
        let flashlight_on = tools_flashlight(&field_tools);
        let compass_owned = tools_compass_owned(&field_tools);
        let compass_held = tools_compass_held(&field_tools);
        let aim = world.get_or_default::<Aim>(me);
        let observation_notice = world.get_or_default::<telescope_shared::ObservationNotice>(me);
        self.pad_open = aim.view == VIEW_PAD;
        self.workbench_open = aim.view == VIEW_WORKBENCH;
        self.cam_open = aim.view == VIEW_CAMERA;
        let optic = aim.optic();
        self.gear.set_watch_raised(self.watch_open && aim.view == 0 && !self.title_open && !self.guide_open);
        self.gear.set_compass_auto_raise(aim.view == VIEW_EQ_AIM && !self.title_open && !self.guide_open);
        self.gear.set_focus_mm(aim.focus_mm);
        let standing = session
            .shown(me, now)
            .filter(|_| aim.view == 0)
            .and_then(|body| self.standing_eye(session, &body, now));
        let campaign = telescope_shared::story::campaign(world).map(|(_, c)| c);
        let story = campaign.is_some();
        let mut target = if !self.reader.open()
            && !self.guide_open
            && !self.title_open
            && let Some(eye) = standing
        {
            inspect_target_from_eye(world, me, eye)
        } else {
            TargetInfo::default()
        };
        self.reader.target = None;
        if let Some(c) = campaign {
            if matches!(target.primary, Some(WorldTarget::Workbench | WorldTarget::Binoculars)) {
                target.primary = None;
            }
            if !self.is_mouse_free()
                && target.drop.is_none()
                && let Some(eye) = standing
            {
                self.reader.target = paper::Station::hit(world, me, eye, c);
                if self.reader.target.is_some() {
                    target = TargetInfo::default();
                }
            }
        }
        self.last_target = target;

        let (smooth_elapsed, server_elapsed_f32, stall_s) = self.preview_smooth_elapsed(world, now);
        if (server_elapsed_f32 - self.last_server_elapsed).abs() > 1e-5 {
            if self.last_snap_now > 0.0 && now > self.last_snap_now {
                let measured_ms = ((now - self.last_snap_now) * 1000.0).clamp(1.0, 500.0) as f32;
                self.snap_interval_ms = self.snap_interval_ms * 0.75 + measured_ms * 0.25;
            }
            self.last_snap_now = now;
        }
        self.smooth_elapsed = Some(smooth_elapsed);
        self.last_server_elapsed = server_elapsed_f32;
        self.server_elapsed_stall_s = stall_s;

        if let Some((s_az, s_lat, r_az, r_lat, eq_stall)) = self.preview_smooth_eq(world, aim.view, now) {
            self.smooth_eq_az_deg = Some(s_az);
            self.smooth_eq_lat_deg = Some(s_lat);
            self.last_rep_eq_az = r_az;
            self.last_rep_eq_lat = r_lat;
            self.eq_rep_stall_s = eq_stall;
            self.gear.set_smooth_eq(Some((s_az, s_lat)));
        } else {
            self.smooth_eq_az_deg = None;
            self.smooth_eq_lat_deg = None;
            self.eq_rep_stall_s = 0.0;
            self.gear.set_smooth_eq(None);
        }

        let (seat_blend, seat_id) = self.preview_seat_blend(world, now);
        self.seat_blend_smooth = seat_blend;
        if house_life.is_seated() {
            self.last_seat = seat_id;
        } else if seat_blend <= 1e-4 {
            self.last_seat = SeatId::None;
        }

        let outside_view = matches!(
            aim.view,
            0 | VIEW_GRAB
                | VIEW_EQ_LEVEL
                | VIEW_EQ_BALANCE
                | VIEW_EQ_AIM
                | VIEW_EQ_TILT
                | VIEW_PAD
                | VIEW_WORKBENCH
        );
        let in_polar_scope = aim.view == VIEW_EQ_POLAR;
        scene.look.trace = 0.0;
        scene.look.grain = 0.0;
        scene.look.glow = 0.025;
        scene.look.corners = 0.16;
        if outside_view {
            // Keep detail in the hand and rocker shadows when facing a lit doorway.
            scene.look.contrast = 1.07;
            scene.look.even = 0.25;
            scene.look.glow = 0.045;
            for light in &mut scene.lights {
                if light.reach > 12. {
                    light.air = 0.;
                    light.size = light.reach * 0.24;
                } else {
                    light.size = 0.12;
                }
            }
        } else {
            scene.air.haze = 0.;
            scene.look.adapts = 0.5;
            scene.look.darkest = 0.05;
        }

        let lamps =
            lights.stray_lamps_with_life(doors.shed_closed(), &house_life) + field_tools.headlamp_stray();
        let site_spec = obs_prog.site_spec();
        let sky = SkyState::at_site(smooth_elapsed, lamps, lights.adapt, night_cfg, obs_prog.site());
        scene.sky.turn = sky.rotation();
        let body_pos = world.get_or_default::<Spot>(me).at.narrow();
        let in_outdoor_zone = matches!(zone_at(body_pos), Zone::Yard | Zone::Deck);
        apply_night_sky_atmosphere(scene, &sky, lamps, lights.adapt, in_outdoor_zone, outside_view);
        let until_dawn = (9 * 60 + 34_u32).saturating_sub((lights.elapsed.max(0.0) / 60.0) as u32);

        let highlight_switch = match target.primary {
            Some(WorldTarget::Switch(idx)) => Some(idx),
            _ => None,
        };
        let highlight_door = match target.primary {
            Some(WorldTarget::Door(idx)) => Some(idx),
            _ => None,
        };
        let highlight_toy = match target.primary {
            Some(WorldTarget::Toy(idx)) => Some(idx),
            _ => None,
        };
        let highlight_headlamp = matches!(target.primary, Some(WorldTarget::Headlamp));
        let highlight_curtain = match target.primary {
            Some(WorldTarget::Curtain(idx)) => Some(idx),
            _ => None,
        };
        let highlight_fridge = matches!(target.primary, Some(WorldTarget::Fridge));
        let highlight_duck = matches!(target.primary, Some(WorldTarget::RubberDuck));
        let highlight_binos = matches!(target.primary, Some(WorldTarget::Binoculars));

        let unclamped_dt = if self.before > 0.0 { (now - self.before).max(0.0) as f32 } else { 0.0 };
        let dt = unclamped_dt.min(0.1);
        self.before = now;
        if unclamped_dt.is_finite() && unclamped_dt > 1e-5 {
            self.record_frame_ms(unclamped_dt * 1000.0);
        }

        // Measure live angular speed (°/s) of the active mounted optical tube for the Diagnostics HUD.
        let active_mount_az_alt = if matches!(aim.view, 1 | 2 | 3 | VIEW_GRAB | VIEW_BINOS | VIEW_CAMERA) {
            Some((aim.az, aim.alt))
        } else {
            items::active_eq_tube(world).map(|(_, g)| (g.az, g.alt)).or_else(|| {
                items::mounted_dob(world).and_then(|e| world.get::<GearItem>(e)).map(|g| (g.az, g.alt))
            })
        };
        if let (Some((az, alt)), Some((paz, palt))) = (active_mount_az_alt, self.last_mount_aim)
            && dt > 1e-4
        {
            let d_az = optics_sim::shortest_angle_diff(paz, az) * cos(alt).max(0.05);
            let d_alt = alt - palt;
            let inst_deg_s = (d_az.hypot(d_alt) / dt) / DEG;
            let alpha = 1.0 - exp(-dt * 12.0);
            self.mount_angular_speed_deg_s += (inst_deg_s - self.mount_angular_speed_deg_s) * alpha;
            if self.mount_angular_speed_deg_s < 1e-3 {
                self.mount_angular_speed_deg_s = 0.0;
            }
        } else if active_mount_az_alt.is_none() {
            self.mount_angular_speed_deg_s = 0.0;
        }
        self.last_mount_aim = active_mount_az_alt;

        // Subtle optical iris/eyecup fade when entering or leaving eyepiece/finder/instrument views.
        if aim.view != self.prev_view_for_fade {
            if is_transition_view(aim.view) || is_transition_view(self.prev_view_for_fade) {
                self.view_fade_t = 1.0;
            }
            self.prev_view_for_fade = aim.view;
        }
        if self.view_fade_t > 0.0 && dt > 0.0 {
            self.view_fade_t *= exp(-dt * 11.0);
            if self.view_fade_t < 0.008 {
                self.view_fade_t = 0.0;
            }
        }
        let iris_alpha = (self.view_fade_t * self.view_fade_t * 0.72).clamp(0.0, 0.72);
        let iris_on = iris_alpha > 0.005;
        let iris_q = if iris_on { (iris_alpha * 200.0).round() as i32 } else { 0 };
        if self.hud.iris_active != iris_on || self.hud.iris_alpha_q != iris_q {
            self.hud.iris_active = iris_on;
            self.hud.iris_alpha_q = iris_q;
            page.show("view_iris", iris_on);
            if iris_on {
                page.set("view_iris_alpha", format!("{iris_alpha:.3}"));
            } else {
                page.set("view_iris_alpha", "0.000");
            }
        }

        // Smooth frame-rate-independent exponential crouch eye-height interpolation (30/55/60/120 Hz invariant).
        let crouch_target = if aim.is_crouched() { 1.0 } else { 0.0 };
        let crouch_rate = 3.0 / CROUCH_TRANSITION_S;
        let crouch_alpha = 1.0 - exp(-dt * crouch_rate);
        self.crouch_t += (crouch_target - self.crouch_t) * crouch_alpha;
        if (self.crouch_t - crouch_target).abs() < 1e-4 {
            self.crouch_t = crouch_target;
        }

        // Smooth 60 FPS VIEW_GRAB camera transition into behind-the-tube framing + solid-clamp smoothing.
        if aim.view == VIEW_GRAB {
            const GRAB_TRANSITION_S: f32 = 0.12;
            self.grab_t = (self.grab_t + dt / GRAB_TRANSITION_S).min(1.0);
            if let Some(body) = session.shown(me, now) {
                let mut live_aim = aim;
                if !(live_aim.is_eq_mounted() && live_aim.is_eq_locked()) {
                    live_aim.nudge(-self.left, self.up);
                }
                let (sp, st) =
                    self.preview_grab_camera(world, me, body.place, body.at.y as f32, live_aim, now);
                self.smooth_grab_cam = Some((sp, st));
            }
        } else {
            self.smooth_grab_cam = None;
            if aim.view == 0 {
                self.grab_t = 0.0;
            } else {
                self.grab_t = 1.0;
            }
        }

        // Smooth 60 FPS Right-Click inspect zoom transition (1.152 rad <-> 0.384 rad) across all outside views.
        let zoom_target =
            if outside_view && !self.guide_open && !self.title_open && !self.debug_open && self.zoom_held {
                1.0
            } else {
                0.0
            };
        let zoom_alpha = 1.0 - exp(-dt * 14.0);
        self.zoom_t += (zoom_target - self.zoom_t) * zoom_alpha;
        if (self.zoom_t - zoom_target).abs() < 1e-4 {
            self.zoom_t = zoom_target;
        }

        let raw_doors = doors.open_array();
        let door_smooth = self.doors_smooth.get_or_insert(raw_doors);
        let door_alpha = 1.0 - exp(-dt * 16.0);
        let mut eased_doors = [0.0_f32; 7];
        for i in 0..7 {
            door_smooth[i] += (raw_doors[i] - door_smooth[i]) * door_alpha;
            let t = door_smooth[i].clamp(0.0, 1.0);
            eased_doors[i] = t * t * (3.0 - 2.0 * t);
        }

        self.yard.set_lights(lights.mask);
        self.yard.set_shed_mode(lights.shed_mode);
        self.yard.set_headlamp(!field_tools.headlamp_owned, highlight_headlamp);
        self.yard.set_countdown(until_dawn);
        self.yard.set_highlight_switch(highlight_switch);
        self.yard.set_doors(eased_doors, highlight_door);
        self.yard.set_toys(toys.poses(), highlight_toy);
        self.yard.set_house_life(
            house_life,
            highlight_curtain,
            highlight_fridge,
            highlight_duck,
            highlight_binos,
        );
        self.yard.draw(scene);
        if let Some(c) = campaign {
            self.reader.animate(c, dt, &mut self.commands);
            if outside_view || aim.view == 3 {
                self.reader.draw(scene, c)
            }
            self.reader.show(world, page, c, self.guided_assist());
        }
        if outside_view || aim.view == 3 || (aim.view == VIEW_BINOS && !in_outdoor_zone) {
            self.house_props.draw(scene);
        }
        if outside_view || aim.view == 3 {
            let porch_lit = (lights.mask & (LIGHT_PORCH | LIGHT_STRINGS)) != 0;
            self.patio_props.draw(scene, now as f32, porch_lit, true);
        }
        self.foliage.draw(scene);

        // Wearable shed headlamp beam (forehead-offset spotlight clamped against walls).
        if field_tools.headlamp_owned && field_tools.headlamp_mode != tools::HEADLAMP_OFF && outside_view {
            let (color, strength, reach, cone_deg) = if field_tools.headlamp_mode == tools::HEADLAMP_RED {
                (Vec3::new(1.0, 0.05, 0.02), 2.8, 6.5, 58.0)
            } else {
                (Vec3::new(0.95, 0.96, 1.0), 5.2, 11.0, 52.0)
            };
            let place = world.get_or_default::<Spot>(me).place;
            let desired_forehead = scene.eye.turn.up() * 0.09 + scene.eye.turn.forward() * 0.06;
            let headlamp_at = clamp_offset_against_solids(
                world,
                place,
                scene.eye.at.narrow(),
                desired_forehead,
                0.03,
                What::layers(layer::SOLID).but(me),
            );
            scene.lights.push(Light {
                id: named("headlamp_beam", 0),
                at: headlamp_at,
                color,
                strength,
                reach,
                way: scene.eye.turn.forward(),
                cone: cone_deg * DEG,
                shadows: false,
                air: 0.0,
                lens: 0.65,
                size: 0.04,
                even: 0.8,
            });
        }

        // Handheld deep-red LED flashlight spotlight is emitted in `gear.rs`
        // in lockstep with the raised handheld torch pose (suppressed during carry).

        // Green 532 nm astronomy laser pointer beam on foot or while grabbing the tube.
        if field_tools.laser_on && outside_view {
            let (origin, dir, min_dist) = if aim.view == VIEW_GRAB {
                let mut live_aim = aim;
                if !(live_aim.is_eq_mounted() && live_aim.is_eq_locked()) {
                    live_aim.nudge(-self.left, self.up);
                }
                let tube_dir = live_aim.tube().forward();
                let target_above = field_tools
                    .selected_spec()
                    .map(|spec| guide::target_direction(spec, &sky))
                    .filter(|d| d.y > 0.03);
                if let Some(target_dir) = target_above {
                    (scene.eye.turn.right() * 0.14 - scene.eye.turn.up() * 0.12, target_dir, 0.35_f32)
                } else {
                    let bearing = bearing_for_observer(world);
                    let tip_len = if aim.is_larkspur() { 0.34 } else { 0.55 };
                    ((bearing - scene.eye.at.narrow()) + tube_dir * tip_len, tube_dir, 0.02_f32)
                }
            } else {
                let origin = scene.eye.turn.right() * 0.14 - scene.eye.turn.up() * 0.12;
                let dir = field_tools.laser_direction(scene.eye.turn.forward(), &sky);
                (origin, dir, 0.35_f32)
            };
            const SEGMENTS: usize = 16;
            const MAX_DIST: f32 = 95.0;
            for i in 0..SEGMENTS {
                let t0 = i as f32 / SEGMENTS as f32;
                let t1 = (i + 1) as f32 / SEGMENTS as f32;
                let d0 = min_dist + (MAX_DIST - min_dist) * (t0 * t0);
                let d1 = min_dist + (MAX_DIST - min_dist) * (t1 * t1);
                let mid = 0.5 * (d0 + d1);
                let len = d1 - d0;
                let fade = powf((1.0 - 0.5 * (t0 + t1)).max(0.0), 1.35);
                scene.puffs.push(Puff {
                    kind: PuffKind::Spark,
                    at: origin + dir * mid,
                    way: dir * (len * 1.03),
                    size: 0.0045 + mid * 0.00055,
                    color: Vec3::new(0.12, 1.0, 0.32),
                    alpha: (0.25 + 0.65 * fade).clamp(0.15, 0.95),
                    glow: 1.8 * fade + 0.25,
                    ..Puff::default()
                });
            }
        }

        let tube_kind = aim.tube_kind();
        let ep_kind = if items::is_eyepiece(aim.eyepiece) {
            aim.eyepiece
        } else if aim.has_cmos() {
            PART_CMOS_CAMERA
        } else {
            PART_EYEPIECE_32
        };
        let focus_optic_key = (tube_kind, ep_kind);
        let display_focus_mm =
            if matches!(aim.view, 2 | VIEW_CAMERA) && self.last_focus_optic == focus_optic_key {
                let prev = self.smooth_focus_mm.unwrap_or(aim.focus_mm);
                let err = aim.focus_mm - prev;
                if err.abs() < 1e-3 || err.abs() > 12.0 || dt <= 0.0 {
                    aim.focus_mm
                } else {
                    prev + err * (1.0 - exp(-dt * 42.0))
                }
            } else {
                aim.focus_mm
            };
        self.smooth_focus_mm = Some(display_focus_mm);
        self.last_focus_optic = focus_optic_key;
        self.gear.set_focus_mm(display_focus_mm);
        let cap_blocked = aim.cap_blocked();
        let active_filter = if aim.view == 2 { optics.filter_for(ep_kind) } else { FILTER_NONE };
        let filter_shift = optics_sim::filter_focus_shift_mm(active_filter);
        let aim_defocus = if (aim.view == 2 || aim.view == VIEW_CAMERA) && !cap_blocked {
            items::tube_defocus_arcsec(tube_kind, ep_kind, aim.focus_mm - filter_shift)
        } else {
            0.0
        };
        let defocus = if (aim.view == 2 || aim.view == VIEW_CAMERA) && !cap_blocked {
            items::tube_defocus_arcsec(tube_kind, ep_kind, display_focus_mm - filter_shift)
        } else {
            0.0
        };
        scene.look.blur = if (aim.view == 2 || aim.view == VIEW_CAMERA) && !cap_blocked && defocus > 0.5 {
            let fov_arcsec = optic.fov() * (180.0 / std::f32::consts::PI) * 3600.0;
            (0.5 * defocus / fov_arcsec.max(1.0)).clamp(0.0, 0.045)
        } else {
            0.0
        };
        let visible_stack = if aim.is_camera() && obs_prog.sub_count > 0 {
            let tube = world.get_or_default::<Observing>(root).tube;
            let clear = telescope_shared::clear_view(world, me, tube, aim, &optics);
            obs_prog.stack_for_view(aim, &sky, clear)
        } else {
            None
        };
        let visible_subs = visible_stack.map_or(0, |stack| stack.sub_count);
        if cap_blocked {
            scene.sky.strength = 0.0;
            scene.bodies.clear();
            scene.puffs.clear();
            scene.lights.clear();
        } else {
            let star_optic = if in_polar_scope { Optic::Finder } else { optic };
            let bahtinov_error =
                aim.has_bahtinov().then(|| display_focus_mm - filter_shift - items::best_focus_mm(ep_kind));
            let (collim_x_arcmin, collim_y_arcmin) =
                if (aim.view == 2 || aim.view == VIEW_CAMERA) && tube_kind == PART_BIG_TUB_8 {
                    (optics.collim_x_arcmin, optics.collim_y_arcmin)
                } else {
                    (0.0, 0.0)
                };
            let weather_see = optics.total_seeing_with_weather(
                aim.alt,
                tube_kind,
                site_spec.seeing_arcsec,
                night_cfg.weather,
            );
            let seeing_arcsec = if aim.view == 2 || aim.view == VIEW_CAMERA { weather_see } else { 0.0 };
            let weather_haze = (1.0 - optics_sim::weather_transparency(night_cfg.weather)) * 0.35;
            let dew_haze = if aim.view == 1 || aim.view == 2 || aim.view == VIEW_CAMERA {
                (optics.dew_fraction + weather_haze).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let in_camera = aim.view == VIEW_CAMERA;
            let sensor_mode = if in_camera { obs_prog.sensor_mode } else { 0 };
            let stack_depth = das_math::ln(1. + visible_subs as f32);
            let site_milky_way = ((site_spec.milky_way_vividness - 0.45) / 0.55).clamp(0.0, 1.0);
            let params = catalogue::SkyRenderParams {
                optic_design: if aim.view == 2 || aim.view == VIEW_CAMERA {
                    match tube_kind {
                        PART_LARKSPUR_80 => catalogue::OPTIC_ACHROMAT,
                        PART_BURROW_127 | PART_MERIDIAN_8 => catalogue::OPTIC_CATADIOPTRIC,
                        _ => catalogue::OPTIC_NEWTONIAN,
                    }
                } else {
                    0
                },
                defocus_arcsec: defocus,
                bahtinov_error_mm: bahtinov_error,
                filter: active_filter,
                collim_x_arcmin,
                collim_y_arcmin,
                seeing_arcsec,
                dew_haze,
                moonless,
                sensor_mode,
                stack_depth,
                site_milky_way,
                star_elongation: visible_stack.map_or(1., |stack| stack.elongation),
                aspect: self.aspect,
                preview: in_camera.then_some(&obs_prog),
            };
            self.catalogue.draw_extended(
                scene,
                star_optic,
                &sky,
                smooth_elapsed,
                self.constellations,
                params,
            );
        }

        let show_pad = aim.view == VIEW_PAD && !self.title_open && !self.guide_open;
        let show_workbench = aim.view == VIEW_WORKBENCH && !self.title_open && !self.guide_open;
        let show_cam = aim.view == VIEW_CAMERA && !self.title_open && !self.guide_open;
        let menu_open = self.reader.open()
            || self.title_open
            || self.guide_open
            || show_pad
            || show_workbench
            || show_cam;
        page.free_mouse(menu_open || self.debug_open);
        page.show("title", self.title_open);
        page.show("story", story);
        page.show("offer_story", self.title_open && !story && world.view::<&Aim>().count() == 1);
        page.show("carrying", aim.view == 0 && target.drop.is_some());
        page.show("help_open", self.help_open && !menu_open && !self.debug_open);
        page.show("guided_assist", self.guided_assist);
        page.set(
            "assist_description",
            if self.guided_assist {
                "On · Show focus, alignment and lesson hints"
            } else {
                "Off · Authentic mode · Judge focus and alignment by eye"
            },
        );
        page.show("goto_pad", show_pad);
        page.show("workbench", show_workbench);
        page.show("astro_cam", show_cam);
        page.show("cam_measurements", show_cam && obs_prog.sub_count > 0);
        if show_workbench {
            let wb_key = hash_key(&(
                self.guided_assist,
                (
                    workshop.credits,
                    workshop.completed_jobs,
                    workshop.reputation,
                    workshop.day,
                    workshop.ticket_id,
                    workshop.job_stage,
                    workshop.cradle_state,
                    workshop.laser_inserted,
                    workshop.laser_on,
                    workshop.star_test_verified,
                ),
                (
                    (workshop.dust_level * 100.0).round() as i32,
                    (workshop.clip_pinch * 100.0).round() as i32,
                    (workshop.focuser_slip * 100.0).round() as i32,
                    (workshop.eq_backlash_arcmin * 10.0).round() as i32,
                    (workshop.finder_error_arcmin() * 10.0).round() as i32,
                    workshop.sec_tilt_arcmin().map(|v| (v * 100.0).round() as i32),
                    workshop.pri_tilt_arcmin().map(|v| (v * 100.0).round() as i32),
                    workshop.cell_bolts().map(|v| (v * 100.0).round() as i32),
                ),
            ));
            if self.hud.workbench_key != Some(wb_key) {
                self.hud.workbench_key = Some(wb_key);
                populate_workbench_overlay(page, &workshop, self.guided_assist);
            }
        } else {
            self.hud.workbench_key = None;
        }
        if show_cam {
            let cam_key = hash_key(&(
                obs_prog.sensor_mode,
                obs_prog.cooler_enabled,
                obs_prog.stacking_active,
                obs_prog.sub_count,
                obs_prog.total_exposure_s,
                (obs_prog.sub_exposure_s * 10.0).round() as i32,
                (obs_prog.sensor_temp_c * 10.0).round() as i32,
                (obs_prog.stack_snr * 10.0).round() as i32,
                (obs_prog.stack_fwhm_arcsec * 100.0).round() as i32,
                (obs_prog.stack_elongation * 100.0).round() as i32,
                (obs_prog.stack_mag_limit * 100.0).round() as i32,
            ));
            if self.hud.cam_key != Some(cam_key) {
                self.hud.cam_key = Some(cam_key);
                populate_astro_cam_overlay(page, &obs_prog);
            }
        } else {
            self.hud.cam_key = None;
        }
        page.set(
            "title_start_label",
            if self.has_started {
                "Resume"
            } else if self.title_mode == TitleMode::Free {
                "Free Play"
            } else {
                "Start"
            },
        );
        page.set("mode_free_mark", if self.title_mode == TitleMode::Free { "active" } else { "" });
        page.set("mode_dob_mark", if self.title_mode == TitleMode::Dob { "active" } else { "" });
        page.set("mode_eq_mark", if self.title_mode == TitleMode::Eq { "active" } else { "" });
        page.set("title_mode_desc", self.title_mode.description());

        let in_binos = aim.view == VIEW_BINOS;
        page.show("dot", aim.view == 0 && !menu_open);
        page.show("sight", aim.view == 3);
        scene.flip_x = optic.is_mirror_flipped() && !in_polar_scope;
        page.show("mirror_flip", scene.flip_x);
        page.show("finder", optic == Optic::Finder && !in_polar_scope);
        let show_red_dot = optic == Optic::RedDot && !in_polar_scope;
        page.show("red_dot", show_red_dot);
        let rd_q = (self.red_dot_brightness * 1000.0).round() as i32;
        if (show_red_dot || self.hud.red_dot_q < 0) && self.hud.red_dot_q != rd_q {
            self.hud.red_dot_q = rd_q;
            page.set("red_dot_alpha", format!("{:.3}", self.red_dot_brightness));
            page.set("red_dot_glow", format!("{:.1}px", 4.0 + self.red_dot_brightness * 12.0));
        }
        page.show("stop", (!optic.is_naked_eye() && !in_binos && !optic.is_camera()) || in_polar_scope);
        page.show("binos_stop", in_binos);
        page.show("bubble_level", aim.view == VIEW_EQ_LEVEL);
        page.show("eq_balance", aim.view == VIEW_EQ_BALANCE && !menu_open);
        page.show("polar_scope", in_polar_scope);
        if !in_polar_scope {
            page.set("polar_readout", "");
            page.set("polar_ok", "");
        }
        if in_polar_scope {
            let diameter = 100.0 * tan(POLAR_SCOPE_FIELD / 2.0) / tan(POLAR_SCOPE_FOV / 2.0);
            let bits = diameter.to_bits();
            if self.hud.diameter_bits != bits {
                self.hud.diameter_bits = bits;
                page.set("diameter", format!("{diameter:.4}vh"));
            }
            scene.look.contrast = 1.0;
            scene.look.adapts = 0.0;
            scene.look.even = 0.0;
            scene.look.corners = 0.0;
            scene.look.sharpness = 0.0;
            scene.sky.strength *= 0.22;
        } else if !optic.is_naked_eye() {
            let diameter = 100.0 * tan(optic.field() / 2.0) / tan(optic.fov() / 2.0);
            let bits = diameter.to_bits();
            if self.hud.diameter_bits != bits {
                self.hud.diameter_bits = bits;
                page.set("diameter", format!("{diameter:.4}vh"));
            }
            scene.look.contrast = 1.0;
            scene.look.adapts = 0.0;
            scene.look.even = 0.0;
            scene.look.corners = 0.0;
            scene.look.sharpness = 0.0;
            scene.sky.strength *= 0.22;
            if aim.view == VIEW_CAMERA {
                if !cap_blocked {
                    scene.look.grain = cmos_camera_grain(obs_prog.sensor_temp_c, visible_subs);
                }
                // Physical narrowband / IR passband filter in front of the CMOS sensor:
                // tints linear HDR light (including deep-sky survey textures) before tone mapping.
                match astro_cam::SensorMode::from_u8(obs_prog.sensor_mode) {
                    astro_cam::SensorMode::RgbBroadband => {
                        scene.look.contrast = 1.06;
                    }
                    astro_cam::SensorMode::HAlpha => {
                        // Preserve dramatic deep crimson/ruby 656.3 nm H-alpha emission.
                        scene.look.tint = Vec3::new(1.38, 0.14, 0.18);
                        scene.look.saturation = 1.25;
                    }
                    astro_cam::SensorMode::OiiiNarrowband => {
                        // Luminous deep cyan-emerald 500.7 nm ionized oxygen: dialed back from
                        // neon turquoise while retaining strong G/R narrowband separation.
                        scene.look.tint = Vec3::new(0.14, 1.12, 0.94);
                        scene.look.saturation = 0.96;
                        scene.look.contrast = 1.06;
                        scene.look.bright = Vec3::new(0.95, 1.02, 1.04);
                    }
                    astro_cam::SensorMode::NearInfrared => {
                        // Clean, high-contrast scientific 850 nm Near-IR response: luminous
                        // warm-silver / subtle amber-gold dust-pierced signal over a deep
                        // obsidian sky background instead of a warm sepia wash.
                        scene.look.tint = Vec3::new(1.16, 1.02, 0.84);
                        scene.look.saturation = 0.42;
                        scene.look.contrast = 1.24;
                        scene.look.dark = Vec3::new(0.84, 0.86, 0.92);
                        scene.look.bright = Vec3::new(1.08, 1.02, 0.92);
                        scene.sky.strength *= 0.62;
                    }
                }
            }
        } else if self.hud.diameter_bits != 0 {
            self.hud.diameter_bits = 0;
            page.set("diameter", "");
        }

        let walker = world.get_or_default::<Walker>(me);
        let speed = if aim.view == 0 { walker.velocity.along_plane(Vec3::Y).length() } else { 0.0 };
        let grounded = aim.view == 0 && walker.air_time < 0.1;
        let back_door_open = eased_doors[DOOR_BACK_L].max(eased_doors[DOOR_BACK_R]);
        let shed_doors_open = eased_doors[DOOR_SHED_L].max(eased_doors[DOOR_SHED_R]);
        let head = items::active_equatorial_head(world);
        let manual = self.manual_slew_active && aim.held & CLUTCH == 0;
        let electronic =
            manual && aim.is_eq_mounted() && aim.is_eq_locked() && matches!(aim.view, 1 | 2 | VIEW_CAMERA);
        let dob =
            manual && tube_kind == PART_BIG_TUB_8 && matches!(aim.view, 1 | 2 | 3 | VIEW_GRAB | VIEW_CAMERA);
        self.audio.listening = audio::Listening {
            observing: matches!(aim.view, 2 | VIEW_CAMERA)
                && in_outdoor_zone
                && sky.sun.y < -0.06
                && !cap_blocked
                && !self.guide_open
                && !self.title_open,
            harmonic: head.is_some_and(|(_, g)| items::is_harmonic_mount(g.kind)),
            dob_deg_s: if dob { self.mount_angular_speed_deg_s } else { 0.0 },
            fridge_open: house_life.fridge_open_t,
        };
        let mount_rel = head
            .map(|(e, _)| e)
            .or_else(|| items::find_kind(world, PART_EQ_HEAD))
            .or_else(|| items::find_kind(world, PART_LARKSPUR_80))
            .and_then(|e| world.get::<Spot>(e))
            .map(|s| scene.eye.turn.inverse().turn(s.at.narrow() - scene.eye.at.narrow()));
        self.audio.update_detailed(
            page,
            body_pos,
            speed,
            grounded,
            lights.shed_mode == 2,
            back_door_open,
            shed_doors_open,
            optics.goto_active || electronic,
            mount_rel,
            dt,
        );

        let display_sky = sky;

        if field_tools.logged_mask() == 0 && self.observing_log.logged_mask() != 0 {
            self.observing_log = logbook::ObservingLog::new();
        }

        let eq_now = items::eq_setup(world);
        let eq_level = eq_now.map_or((0.0, 0.0), |e| (e.level_x_deg, e.level_z_deg));
        let eq_polar = eq_now.map_or((0.0, 0.0), |e| (e.polar_az_err_deg, e.polar_alt_err_deg));
        let collim_knobs = optics.collim_knob_steps_array();
        let max_vib_rad = (optic.fov() * 0.018).min(0.010 * DEG);
        let mut vib_excite = 0.0_f32;
        let motorized_eq_active =
            optics.goto_active || (aim.is_eq_mounted() && (aim.is_eq_locked() || aim.is_tracking()));

        if aim.view == 2 {
            if motorized_eq_active {
                self.vib_amp = 0.0;
                self.vib_phase = 0.0;
            } else {
                if self.prev_manual_slew && !self.manual_slew_active {
                    let impulse = (self.prev_slew_speed * 0.025).clamp(0.35, 1.0) * max_vib_rad;
                    vib_excite = vib_excite.max(impulse);
                }
                if let Some((prev_v, prev_az, prev_alt)) = self.prev_tube_aim
                    && prev_v == 2
                    && dt > 1e-4
                {
                    let d_az = optics_sim::shortest_angle_diff(prev_az, aim.az);
                    let d_alt = aim.alt - prev_alt;
                    let slew_speed = (d_az / dt).hypot(d_alt / dt);
                    if self.prev_slew_speed > 0.015 && slew_speed < 0.0005 {
                        let impulse = (self.prev_slew_speed * 0.025).clamp(0.35, 1.0) * max_vib_rad;
                        vib_excite = vib_excite.max(impulse);
                    }
                    self.prev_slew_speed = slew_speed;
                } else {
                    self.prev_slew_speed = 0.0;
                }
            }
            self.prev_manual_slew = self.manual_slew_active;
            self.prev_tube_aim = Some((aim.view, aim.az, aim.alt));
        } else {
            self.prev_tube_aim = Some((aim.view, aim.az, aim.alt));
            self.prev_slew_speed = 0.0;
            self.prev_manual_slew = false;
            self.vib_amp = 0.0;
            self.vib_phase = 0.0;
        }

        let gear_states = gear_states_array(world);
        let fast_progress = fast.progress_array();
        let dob_cap_on = items::mounted_dob(world)
            .or_else(|| items::find_kind(world, PART_BIG_TUB_8))
            .is_some_and(|e| items::tube_cap_on(world, e));
        if let Some(prev) = self.previous {
            let flipped_lights = prev.lights_mask ^ lights.mask;
            if flipped_lights != 0 {
                let turned_on = (lights.mask & flipped_lights) != 0;
                self.audio.on_switch(page, turned_on, false);
            }
            if lights.shed_mode != prev.shed_mode {
                self.audio.on_switch(page, lights.shed_mode != 0, true);
            }
            if dob_cap_on != prev.dob_cap_on {
                if dob_cap_on {
                    self.audio.on_fit(page, false);
                } else {
                    self.audio.on_lift(page, false);
                }
            }
            let flipped_doors = prev.door_bits ^ doors.target_bits;
            let shed = (1 << DOOR_SHED_L) | (1 << DOOR_SHED_R);
            if flipped_doors & shed != 0 {
                self.audio.on_shed(page, doors.target_bits & flipped_doors & shed != 0);
            }
            if flipped_doors & !shed != 0 {
                self.audio.on_door(page, doors.target_bits & flipped_doors & !shed != 0);
            }
            if aim.view != prev.view {
                self.audio.on_optic_switch(page);
            }
            if aim.view == 2
                && (aim.focus_mm - prev.focus_mm).abs() > 0.02
                && now - self.last_focus_sound >= 0.12
            {
                self.audio.on_focus(page);
                self.last_focus_sound = now;
            }
            if !prev.headlamp_owned && field_tools.headlamp_owned {
                self.audio.on_lift(page, false);
            } else if prev.headlamp_owned && !field_tools.headlamp_owned {
                self.audio.on_fit(page, false);
            } else if prev.headlamp_owned
                && field_tools.headlamp_owned
                && prev.headlamp_mode != field_tools.headlamp_mode
            {
                self.audio.on_switch(page, field_tools.headlamp_mode != tools::HEADLAMP_OFF, false);
            }
            if prev.laser_on != field_tools.laser_on {
                self.audio.on_switch(page, field_tools.laser_on, false);
            }
            if !prev.flashlight_owned && flashlight_owned {
                self.audio.on_lift(page, false);
            } else if prev.flashlight_owned && !flashlight_owned {
                self.audio.on_fit(page, false);
            } else if prev.flashlight_on != flashlight_on {
                self.audio.on_switch(page, flashlight_on, false);
            }
            if !prev.compass_owned && compass_owned {
                self.audio.on_lift(page, false);
            } else if prev.compass_owned && !compass_owned {
                self.audio.on_fit(page, false);
            } else if prev.compass_held != compass_held {
                self.audio.on_switch(page, compass_held, false);
            }
            if !prev.watch_open && self.watch_open {
                self.audio.on_watch_chime(page);
            }
            if optics.filter_32 != prev.filter_32 {
                self.audio.on_filter_thread(page, optics.filter_32 != FILTER_NONE);
            }
            if optics.filter_9 != prev.filter_9 {
                self.audio.on_filter_thread(page, optics.filter_9 != FILTER_NONE);
            }
            const THREAD_TICKS: [f32; 3] = [0.25, 0.50, 0.75];
            let mut tick_fired = false;
            let mut lever_fired = false;
            for id in FastenerId::ALL {
                let idx = id.as_u8() as usize;
                let before = prev.fasteners[idx];
                let after = fast_progress[idx];
                if (after - before).abs() < 1e-6 {
                    continue;
                }
                if id.is_lever() {
                    if !lever_fired && ((before < 1.0 && after >= 1.0) || (before > 0.0 && after <= 0.0)) {
                        self.audio.on_switch(page, after >= 1.0, true);
                        lever_fired = true;
                    }
                } else {
                    let crossed = if after > before {
                        THREAD_TICKS.iter().any(|&m| before < m && after >= m)
                    } else {
                        THREAD_TICKS.iter().any(|&m| before > m && after <= m)
                    };
                    if crossed && !tick_fired {
                        self.audio.on_bolt_tick(page);
                        tick_fired = true;
                    }
                    if id.is_pier_bolt() && before < 1.0 && after >= 1.0 {
                        let tight = fast.pier_bolts_tight();
                        self.audio.on_screw(page, tight);
                        if self.guided_assist && fast.all_pier_bolts_tight() {
                            self.set_toast("Pier bolts tight · Set north", 3.0, "");
                        }
                    } else if !id.is_pier_bolt()
                        && !tick_fired
                        && ((before < 1.0 && after >= 1.0) || (before > 0.0 && after <= 0.0))
                    {
                        self.audio.on_bolt_tick(page);
                        tick_fired = true;
                    }
                }
            }
            let bolt_moved = (aim.view == VIEW_EQ_LEVEL
                && ((eq_level.0 - prev.eq_level.0).abs() > 1e-4
                    || (eq_level.1 - prev.eq_level.1).abs() > 1e-4))
                || (matches!(aim.view, VIEW_EQ_AIM | VIEW_EQ_TILT | VIEW_EQ_POLAR)
                    && ((eq_polar.0 - prev.eq_polar.0).abs() > 1e-4
                        || (eq_polar.1 - prev.eq_polar.1).abs() > 1e-4));
            if bolt_moved && now - self.last_bolt_sound >= 0.12 {
                self.audio.on_bolt_tick(page);
                self.last_bolt_sound = now;
            }
            if collim_knobs != prev.collim_knobs {
                self.audio.on_bolt_tick(page);
            }
            if house_life.curtain_target_bits != prev.curtain_bits {
                self.audio.on_curtain(page);
            }
            if house_life.fridge_open_target != prev.fridge_open_target {
                self.audio.on_fridge(page, house_life.fridge_open_target);
                if house_life.fridge_open_target {
                    self.set_toast(format!("Fridge note: \"{}\"", house_life.current_fridge_note()), 4.2, "");
                }
            }
            if house_life.duck_squeaks != prev.duck_squeaks {
                self.audio.on_duck_squeak(page);
            }
            if house_life.floodlight_trips != prev.floodlight_trips {
                self.audio.on_switch(page, true, true);
                self.set_toast(house_life::FLOODLIGHT_TOAST, 5.0, "warn");
            }
            if house_life.binoculars_state != prev.binoculars_state {
                let prev_b = BinocularsState::from_u8(prev.binoculars_state);
                let now_b = house_life.binoculars_state();
                if prev_b == BinocularsState::OnCoffeeTable && now_b == BinocularsState::Pocketed {
                    self.audio.on_lift(page, false);
                    if self.guided_assist {
                        self.set_toast("B · Raise binoculars", 2.5, "");
                    }
                } else if prev_b != BinocularsState::OnCoffeeTable && now_b == BinocularsState::OnCoffeeTable
                {
                    self.audio.on_fit(page, false);
                }
            }
            let bump_err = optics.polar_bump_error_deg();
            if bump_err > prev.polar_bump_err + 0.05 {
                if aim.view == 2 {
                    vib_excite = vib_excite.max(max_vib_rad);
                }
                let msg = if !optics.are_screws_tight() {
                    format!(
                        "Loose EQ lock screws ({}/{LOCK_SCREWS_TOTAL})! Mount slipped — tighten screws on EQ head",
                        optics.screws_tight()
                    )
                } else {
                    "Bumped tripod! Re-check polar alignment".to_owned()
                };
                self.set_toast(msg, 4.0, "warn");
            }
            if prev.goto_active && !optics.goto_active {
                match optics.goto_status {
                    GOTO_ARRIVED => {
                        self.audio.on_switch(page, true, false);
                        if self.guided_assist {
                            self.set_toast("GoTo slew arrived", 2.5, "");
                        }
                    }
                    GOTO_OBSTRUCTED => {
                        self.audio.on_goto_obstructed(page);
                        self.set_toast(
                            "GoTo halted — tripod leg obstruction! Slew manually around the leg or meridian-flip",
                            4.5,
                            "warn",
                        );
                    }
                    GOTO_UNBALANCED => {
                        self.audio.on_goto_obstructed(page);
                        self.set_toast("UNBALANCED! Add/slide counterweight", 4.2, "warn");
                    }
                    GOTO_ABORTED => {
                        self.audio.on_switch(page, false, false);
                        self.set_toast("GoTo slew cancelled", 2.0, "");
                    }
                    _ => {}
                }
            } else if optics.goto_status == GOTO_OBSTRUCTED && prev.goto_status != GOTO_OBSTRUCTED {
                self.audio.on_goto_obstructed(page);
                self.set_toast(
                    "GoTo halted — tripod leg obstruction! Slew manually around the leg or meridian-flip",
                    4.5,
                    "warn",
                );
            } else if optics.goto_status == GOTO_UNBALANCED && prev.goto_status != GOTO_UNBALANCED {
                self.audio.on_goto_obstructed(page);
                self.set_toast("UNBALANCED! Add/slide counterweight", 4.2, "warn");
            }
            if observation_notice.sequence != prev.observation_sequence
                && let Some(issue) =
                    telescope_shared::astro_cam::ObservationIssue::from_code(observation_notice.reason)
            {
                let message = match issue {
                    astro_cam::ObservationIssue::Defocused if !self.guided_assist => {
                        "Focus required for exposure"
                    }
                    _ => issue.message(),
                };
                self.set_toast(message, 3.8, "warn");
            }
            if pad.notice != prev.pad_notice && pad.notice() != PadNotice::None {
                let notice = pad.notice();
                match notice {
                    PadNotice::AlignRequired
                    | PadNotice::CenterStar
                    | PadNotice::BelowHorizon
                    | PadNotice::StarsTooClose
                    | PadNotice::MeridianLimitHit => {
                        self.audio.on_switch(page, false, false);
                        self.set_toast(notice.message(), 3.8, "warn");
                    }
                    PadNotice::MountObstructed | PadNotice::StarBlocked => {
                        self.audio.on_goto_obstructed(page);
                        self.set_toast(notice.message(), 4.2, "warn");
                    }
                    PadNotice::Unbalanced => {
                        self.audio.on_goto_obstructed(page);
                        self.set_toast("UNBALANCED! Add/slide counterweight", 4.2, "warn");
                    }
                    PadNotice::OneStarComplete | PadNotice::TwoStarComplete | PadNotice::Synced => {
                        self.audio.on_switch(page, true, false);
                        if self.guided_assist {
                            self.set_toast(notice.message(), 3.2, "");
                        }
                    }
                    _ => {}
                }
            } else if pad.screen != prev.pad_screen && pad.screen() == PadScreen::MeridianFlipPrompt {
                self.audio.on_goto_obstructed(page);
                if pad.flip_reason == goto_pad::FLIP_TRIPOD_CLASH {
                    self.set_toast(
                        "GoTo halted — tripod leg obstruction! Confirm Meridian Flip on hand controller or cancel",
                        4.5,
                        "warn",
                    );
                } else {
                    self.set_toast(
                        "Meridian flip required — press Enter on hand controller to flip pier",
                        4.0,
                        "warn",
                    );
                }
            }
            let newly_logged = field_tools.logged_mask() & !prev.logged_mask;
            if newly_logged != 0 {
                let elapsed_min = (lights.elapsed.max(0.0) / 60.0).floor() as u16;
                let scope_kind = match aim.view {
                    1 => logbook::SCOPE_FINDER,
                    2 => {
                        if aim.is_larkspur() {
                            logbook::SCOPE_LARKSPUR_80
                        } else {
                            logbook::SCOPE_BIG_TUB_8
                        }
                    }
                    _ => logbook::SCOPE_NAKED_EYE,
                };
                let eyepiece_mm =
                    if aim.view == 2 { if aim.eyepiece == PART_EYEPIECE_9 { 9 } else { 32 } } else { 0 };
                let barlow = aim.view == 2 && aim.has_barlow();
                let log_filter = match active_filter {
                    FILTER_MOON => logbook::FILTER_ND25,
                    FILTER_UHC => logbook::FILTER_UHC,
                    _ => logbook::FILTER_CLEAR,
                };
                let power = if aim.view == 2 {
                    let focal_mm = if aim.is_larkspur() { 600.0 } else { 1200.0 };
                    logbook::ObservingLog::rounded_magnification(focal_mm, f32::from(eyepiece_mm), barlow)
                } else if aim.view == 1 {
                    8
                } else {
                    1
                };
                let sqm_tenths = logbook::sqm_to_tenths(display_sky.night.sqm);
                let mut bits = newly_logged;
                let mut first_idx = None;
                while bits != 0 {
                    let idx = bits.trailing_zeros() as usize;
                    bits &= bits - 1;
                    first_idx.get_or_insert(idx);
                    self.observing_log.record(
                        idx,
                        logbook::LogEntry {
                            logged: true,
                            elapsed_min,
                            scope_kind,
                            eyepiece_mm,
                            barlow,
                            filter: log_filter,
                            power,
                            sqm_tenths,
                        },
                    );
                }
                if let Some(idx) = first_idx
                    && let Some(spec) = guide::TARGETS.get(idx)
                {
                    let count = field_tools.logged_count();
                    let total = guide::TARGETS.len();
                    let msg = if spec.id == spec.name {
                        format!("Logged: {} ({count}/{total})", spec.name)
                    } else {
                        format!("Logged: {} — {} ({count}/{total})", spec.id, spec.name)
                    };
                    if self.guided_assist {
                        self.set_toast(msg, 4.0, "");
                    }
                    self.audio.on_log(page);
                }
            }
            for kind in 0..PART_COUNT {
                let before = prev.gear_states[kind];
                let after = gear_states[kind];
                if before != after {
                    let heavy = items::spec(kind as u32).two_handed;
                    if items::is_eyepiece(kind as u32) && (before == STATE_FITTED || after == STATE_FITTED) {
                        self.audio.on_bolt_tick(page);
                    }
                    match (before, after) {
                        (_, STATE_CARRIED) => self.audio.on_lift(page, heavy),
                        (STATE_CARRIED, STATE_FITTED | STATE_HOME) => self.audio.on_fit(page, heavy),
                        (STATE_CARRIED, STATE_LOOSE) => self.audio.on_drop(page, heavy),
                        _ => {}
                    }
                }
            }
            let toy_triggered = [
                toys.vinyl_playing != prev.toys.vinyl_playing,
                toys.bell_t > prev.toys.bell_t + 0.05,
                toys.keys_t > prev.toys.keys_t + 0.05,
                toys.mill_t > prev.toys.mill_t + 0.05,
                toys.timer_t > prev.toys.timer_t + 0.05,
                toys.tin_open != prev.toys.tin_open,
                toys.cuckoo_t > prev.toys.cuckoo_t + 0.05,
            ];
            for (idx, fired) in toy_triggered.into_iter().enumerate().take(TOY_COUNT) {
                if fired {
                    self.audio.on_toy(page, idx);
                }
            }
        }

        // Update auto-fading eyepiece micro-vernier focus strip timer.
        if matches!(aim.view, 2 | VIEW_CAMERA) && !cap_blocked {
            if self.previous.is_some_and(|p| p.view == aim.view && (aim.focus_mm - p.focus_mm).abs() > 1e-3) {
                self.focus_hud_timer = 1.6;
            } else if self.focus_hud_timer > 0.0 {
                self.focus_hud_timer = (self.focus_hud_timer - dt).max(0.0);
            }
        } else {
            self.focus_hud_timer = 0.0;
        }

        // Update damped harmonic telescope settle vibration in VIEW_EYEPIECE (subtle micro-tremor only; zero during motorized EQ tracking/GoTo).
        if aim.view == 2 {
            if motorized_eq_active {
                self.vib_amp = 0.0;
                self.vib_phase = 0.0;
            } else if vib_excite > 0.0 {
                self.vib_amp = self.vib_amp.max(vib_excite).min(max_vib_rad);
            } else if self.vib_amp > 0.0 && dt > 0.0 {
                self.vib_amp *= exp(-dt / 0.16);
                self.vib_phase = (self.vib_phase + dt * 20.0).rem_euclid(TAU);
                if self.vib_amp < 1e-5 {
                    self.vib_amp = 0.0;
                    self.vib_phase = 0.0;
                }
            }
        }

        let focus_vernier_mount = !cap_blocked && (show_cam || (aim.view == 2 && !menu_open));
        if self.hud.focus_vernier_mounted != Some(focus_vernier_mount) {
            self.hud.focus_vernier_mounted = Some(focus_vernier_mount);
            page.show("focus_vernier", focus_vernier_mount);
            if !focus_vernier_mount {
                page.set("focus_vernier_alpha", "0.000");
                page.set("focus_alpha", "0.000");
                page.set("focus_mark", "");
                page.set("focus_text", "");
                self.hud.focus_vernier_key = (-1, -1, -1, false, -1, false);
            }
        }
        if focus_vernier_mount {
            let wheel_alpha = (self.focus_hud_timer / 0.45).clamp(0., 1.);
            let focus_vernier_alpha = if aim.is_camera() && aim_defocus > 1.5 { 1. } else { wheel_alpha };
            let alpha = if self.guided_assist { focus_vernier_alpha } else { wheel_alpha };
            let focus_pct = ((display_focus_mm - items::FOCUS_MIN_MM)
                / (items::FOCUS_MAX_MM - items::FOCUS_MIN_MM))
                .clamp(0.0, 1.0)
                * 100.0;
            let fv_ok = defocus <= 1.5;
            let error_mm = display_focus_mm - filter_shift - items::best_focus_mm(ep_kind);
            let fv_key = (
                (focus_vernier_alpha * 100.0).round() as i32,
                (focus_pct * 10.0).round() as i32,
                (error_mm * 100.0).round() as i32,
                fv_ok,
                (alpha * 100.).round() as i32,
                self.guided_assist,
            );
            if self.hud.focus_vernier_key != fv_key {
                self.hud.focus_vernier_key = fv_key;
                page.set("focus_vernier_alpha", format!("{focus_vernier_alpha:.3}"));
                page.set("focus_vernier_pos", format!("{focus_pct:.2}%"));
                let tick = format!("{display_focus_mm:.2} mm");
                let coaching = if fv_ok {
                    format!("{tick} · Sharp")
                } else {
                    let direction = if error_mm > 0. { "Focus in" } else { "Focus out" };
                    format!("{tick} · {error_mm:+.2} · {direction}")
                };
                // Preserve the full optical telemetry independently of the visible strip.
                page.set("focus_vernier_mm", &coaching);
                page.set("focus_vernier_ok", if fv_ok { "ok" } else { "" });
                page.set("focus_text", if self.guided_assist { coaching } else { tick });
                page.set("focus_alpha", format!("{alpha:.3}"));
                page.set("focus_mark", if self.guided_assist && fv_ok { "ok" } else { "" });
            }
        }

        self.previous = Some(PreviousAudio {
            lights_mask: lights.mask,
            shed_mode: lights.shed_mode,
            door_bits: doors.target_bits,
            view: aim.view,
            focus_mm: aim.focus_mm,
            gear_states,
            dob_cap_on,
            toys,
            headlamp_owned: field_tools.headlamp_owned,
            headlamp_mode: field_tools.headlamp_mode,
            laser_on: field_tools.laser_on,
            flashlight_owned,
            flashlight_on,
            compass_owned,
            compass_held,
            logged_mask: field_tools.logged_mask(),
            fasteners: fast_progress,
            polar_bump_err: optics.polar_bump_error_deg(),
            goto_active: optics.goto_active,
            goto_status: optics.goto_status,
            filter_32: optics.filter_32,
            filter_9: optics.filter_9,
            watch_open: self.watch_open,
            eq_level,
            eq_polar,
            observation_sequence: observation_notice.sequence,
            pad_notice: pad.notice,
            pad_screen: pad.screen,
            curtain_bits: house_life.curtain_target_bits,
            fridge_open_target: house_life.fridge_open_target,
            duck_squeaks: house_life.duck_squeaks,
            floodlight_trips: house_life.floodlight_trips,
            binoculars_state: house_life.binoculars_state,
            collim_knobs,
        });

        // Update theme (warm cream indoors vs night-vision-safe red outdoors in dark skies or red headlamp),
        // interactive aiming dot, toasts, pocket watch, and two-page Field Guide notebook.
        let red_headlamp = field_tools.headlamp_owned && field_tools.headlamp_mode == tools::HEADLAMP_RED;
        let white_headlamp = field_tools.headlamp_owned && field_tools.headlamp_mode == tools::HEADLAMP_WHITE;
        let local_exposure = lights.white_exposure_at(body_pos, doors.shed_closed());
        let is_red_mode = !white_headlamp
            && (red_headlamp
                || (local_exposure < 0.2
                    && matches!(zone_at(body_pos), Zone::Yard | Zone::Deck | Zone::Shed))
                || lamps < 0.2);
        page.set("guide_theme", if is_red_mode { "red" } else { "night" });

        let dot_hot = aim.view == 0
            && !menu_open
            && (self.reader.target.is_some() || target.primary.is_some() || target.secondary.is_some());
        page.set("dot_hot", if dot_hot { "hot" } else { "" });

        if self.toast_timer > 0.0 {
            self.toast_timer = (self.toast_timer - dt).max(0.0);
        }
        let show_toast = !self.reader.open()
            && !self.title_open
            && !self.guide_open
            && self.toast_timer > 0.0
            && !self.toast_text.is_empty();
        page.show("toast", show_toast);
        page.set("toast_text", if show_toast { self.toast_text.as_str() } else { "" });
        page.set("toast_kind", if show_toast { self.toast_kind } else { "" });

        // Distraction-free auto-fading observing HUD gate & minimal low-glare readout.
        let in_optical_observing = matches!(aim.view, 1 | 2 | 3 | VIEW_BINOS | VIEW_CAMERA);
        let modal_blocking_fade = self.reader.open()
            || self.title_open
            || self.guide_open
            || show_pad
            || show_workbench
            || in_polar_scope;
        let urgent_warning = cap_blocked || (show_toast && self.toast_kind == "warn");
        let obs_fade_eligible = in_optical_observing && !modal_blocking_fade && !urgent_warning;
        if !obs_fade_eligible {
            if self.hud.obs_mini_active != Some(false) {
                self.hud.obs_mini_active = Some(false);
                self.hud.obs_mini_key = 0;
                page.set("obs_fade_gate", "");
                page.set("obs_optic_key", "");
                page.show("obs_mini_show", false);
                page.show("quiet_details", false);
                page.set("obs_mini_text", "");
                page.show("obs_mini_seeing_show", false);
                page.set("obs_mini_seeing", "");
                page.show("obs_mini_warn_show", false);
                page.set("obs_mini_warn", "");
                page.set("obs_mini_kind", "");
            }
        } else {
            let show_see = aim.view == 2;
            let see_now = if show_see {
                optics.total_seeing_with_weather(
                    aim.alt.max(10.0 * DEG),
                    tube_kind,
                    site_spec.seeing_arcsec,
                    night_cfg.weather,
                )
            } else {
                0.0
            };
            let obs_key = hash_key(&(
                self.guided_assist,
                pad.slew_rate,
                (
                    aim.view,
                    aim.eyepiece,
                    aim.flags,
                    tube_kind,
                    active_filter,
                    defocus > 1.5,
                    (self.red_dot_brightness * 100.0).round() as u32,
                    obs_prog.sensor_mode,
                    obs_prog.sub_count,
                    obs_prog.total_exposure_s,
                    (obs_prog.sub_exposure_s).round() as i32,
                ),
                (
                    (obs_prog.stack_snr * 10.0).round() as i32,
                    obs_prog.sensor_temp_c.round() as i32,
                    obs_prog.stacking_active,
                    self.constellations,
                    show_see,
                    (see_now * 10.0).round() as i32,
                    night_cfg.weather,
                    (optics.finder_error_arcmin() * 10.0).round() as i32,
                    (optics.collim_error_arcmin() * 10.0).round() as i32,
                ),
            ));
            if self.hud.obs_mini_active != Some(true) || self.hud.obs_mini_key != obs_key {
                self.hud.obs_mini_active = Some(true);
                self.hud.obs_mini_key = obs_key;
                page.set("obs_fade_gate", "on");
                page.set(
                    "obs_optic_key",
                    format!(
                        "{}:{}:{}:{}:{}",
                        aim.view,
                        aim.eyepiece,
                        active_filter,
                        obs_prog.sensor_mode,
                        u8::from(self.constellations)
                    ),
                );
                page.show("obs_mini_show", true);
                let stacking = show_cam && obs_prog.stacking_active;
                let readout = if stacking {
                    format!("Stacking · {} s", obs_prog.total_exposure_s)
                } else {
                    let mut readout = format_obs_mini_readout(
                        optic,
                        aim,
                        active_filter,
                        if self.guided_assist { defocus } else { 0. },
                        self.red_dot_brightness,
                        &obs_prog,
                    );
                    if aim.controls_mount() && pad.slew_rate != goto_pad::RATE_AUTO {
                        readout.push_str(" · ");
                        readout.push_str(pad.slew_rate().description());
                    }
                    readout
                };
                page.set("obs_mini_text", readout);
                page.show("obs_mini_seeing_show", show_see);
                page.set(
                    "obs_mini_seeing",
                    if show_see {
                        format!("· {see_now:.1}″ {}", night_cfg.weather_mode().short_label())
                    } else {
                        String::new()
                    },
                );
                let mini_warn = if self.guided_assist && !story {
                    format_obs_mini_warning(optic, aim, tube_kind, &optics)
                } else {
                    String::new()
                };
                let has_warn = !mini_warn.is_empty();
                // At rest, only a requested warning or a live exposure needs space.
                page.show("quiet_details", has_warn || stacking);
                page.show("obs_mini_warn_show", has_warn);
                page.set("obs_mini_warn", mini_warn);
                page.set("obs_mini_kind", if has_warn { "warn" } else { "" });
            }
        }

        let lit_count = lights.mask.count_ones() + u32::from(lights.shed_mode == SHED_WHITE);
        let show_watch = self.watch_open && aim.view == 0 && !menu_open;
        page.show("watch", show_watch);
        if show_watch {
            let (az_rad, _) = sky::angles(scene.eye.turn.forward());
            let heading_deg = ((-az_rad / DEG).round() as i32).rem_euclid(360);
            let watch_key = (
                (lights.elapsed.max(0.0) / 60.0).floor() as u32,
                heading_deg,
                (display_sky.night.sqm * 10.0).round() as i32,
                (lights.adapt.clamp(0.0, 1.0) * 100.0).round() as u32,
                lit_count,
                field_tools.logged_count(),
            );
            if self.hud.watch_key != Some(watch_key) {
                self.hud.watch_key = Some(watch_key);
                let readout = tools::watch_readout_for_night(
                    lights.elapsed,
                    &night_cfg,
                    -az_rad,
                    display_sky.night.sqm,
                    lights.adapt,
                    lit_count,
                );
                page.set(
                    "watch_text",
                    format!("{readout} · Logged {}/{}", field_tools.logged_count(), guide::TARGETS.len()),
                );
            }
        } else {
            self.hud.watch_key = None;
        }

        page.show("guide", self.guide_open);
        page.show("career_mode", false);
        page.set("guide_tab", self.guide_tab.id());
        page.set("tab_sky_mark", if self.guide_tab == GuideTab::Sky { "active" } else { "" });
        page.set("tab_gear_mark", if self.guide_tab == GuideTab::Gear { "active" } else { "" });
        page.set("tab_nights_mark", if self.guide_tab == GuideTab::Nights { "active" } else { "" });
        page.set("tab_workshop_mark", if self.guide_tab == GuideTab::Workshop { "active" } else { "" });
        page.set("tab_club_mark", if self.guide_tab == GuideTab::Club { "active" } else { "" });
        page.set("tab_keys_mark", if self.guide_tab == GuideTab::Keys { "active" } else { "" });

        if !self.guide_open {
            self.hud.guide_was_open = false;
            self.hud.guide_deferred_tabs = false;
        } else {
            let just_opened = !self.hud.guide_was_open;
            self.hud.guide_was_open = true;
            if just_opened {
                self.hud.guide_deferred_tabs = true;
            }
            let elapsed_sec = lights.elapsed.max(0.0).floor() as u32;
            let elapsed_min = elapsed_sec / 60;
            let sky_bucket = elapsed_sec / 120;
            // Tick ISS countdown at ~1 Hz real time (not 15 Hz sky-seconds) so Field Guide stays calm.
            let iss_tick = if night_cfg.night_preset() == NightPreset::Autumn { elapsed_sec / 15 } else { 0 };
            let lesson_kind = tools_lesson(&field_tools);
            let left_key = hash_key(&(
                self.guided_assist,
                (
                    elapsed_min,
                    iss_tick,
                    (display_sky.night.sqm * 10.0).round() as i32,
                    (lights.adapt.clamp(0.0, 1.0) * 100.0).round() as u32,
                    lit_count,
                    lights.mask,
                    lights.shed_mode,
                    field_tools.headlamp_owned,
                    field_tools.headlamp_mode,
                    flashlight_owned,
                    flashlight_on,
                    compass_owned,
                ),
                (
                    compass_held,
                    field_tools.laser_on,
                    field_tools.logged_mask(),
                    field_tools.selected_index(),
                    night_cfg.preset,
                    night_cfg.moon_mode,
                    night_cfg.weather,
                    obs_prog.site_id,
                    outside_view,
                    lesson_kind as u8,
                    aim.view,
                    gear_states,
                ),
            ));
            if just_opened || self.hud.guide_left_key != Some(left_key) {
                self.hud.guide_left_key = Some(left_key);
                page.set("guide_clock", guide::night_header_text(lights.elapsed, &night_cfg));
                page.set(
                    "guide_sqm",
                    format!(
                        "Bortle {} · SQM {:.1}",
                        bortle_class(display_sky.night.sqm),
                        display_sky.night.sqm
                    ),
                );
                page.set(
                    "guide_limit",
                    format!(
                        "Mag {:.1} eye · {:.1} at 37.5× · Seeing {:.1}″ {}",
                        display_sky.night.faintest,
                        Optic::Plossl.limit(&display_sky.night),
                        night_cfg.weather_mode().seeing_arcsec(),
                        night_cfg.weather_mode().short_label()
                    ),
                );
                page.set(
                    "guide_adapt",
                    format!("{}%", (lights.adapt.clamp(0.0, 1.0) * 100.0).round() as u32),
                );
                let lights_label = match lit_count {
                    0 => "All lights off".to_owned(),
                    1 => "1 unshielded light still on".to_owned(),
                    n => format!("{n} unshielded lights still on"),
                };
                page.set("guide_lights", lights_label);
                page.show("guide_lights_hint", self.guided_assist && lit_count > 0);
                page.set(
                    "guide_gear",
                    format!(
                        "Headlamp: {} · Torch: {} · Compass: {} · Laser: {}",
                        field_tools.headlamp_label(),
                        field_tools.flashlight_label(),
                        field_tools.compass_label(),
                        if field_tools.laser_on { "on" } else { "off" }
                    ),
                );
                page.set(
                    "guide_logged",
                    format!("{} of {} logged", field_tools.logged_count(), guide::TARGETS.len()),
                );

                // Live ISS pass / lunar transit notice on Autumn, or seasonal night highlights on other nights.
                let elapsed_f64 = f64::from(lights.elapsed);
                let format_mm_ss = |secs: f64| {
                    let total_s = secs.ceil().max(0.0) as u32;
                    format!("{}:{:02}", total_s / 60, total_s % 60)
                };
                page.show("iss_notice_show", true);
                if night_cfg.night_preset() != NightPreset::Autumn {
                    let info = seasons::preset_info(night_cfg.night_preset());
                    page.set("iss_notice_kind", "");
                    page.set("iss_notice", format!("{} — {}", info.name, info.subtitle));
                } else {
                    match sky_events::next_iss_countdown(elapsed_f64) {
                        IssCountdown::BeforePass1(secs) => {
                            page.set("iss_notice_kind", "");
                            page.set(
                                "iss_notice",
                                format!("Next ISS pass in {} (WSW → ENE, mag -3.2)", format_mm_ss(secs)),
                            );
                        }
                        IssCountdown::Pass1Overhead => {
                            page.set("iss_notice_kind", "live");
                            let mag_tag = sky_events::iss_pass(elapsed_f64, &sky)
                                .map_or_else(String::new, |s| format!(" · mag {:+.1}", s.mag));
                            page.set("iss_notice", format!("ISS overhead now! (Pass 1{mag_tag})"));
                        }
                        IssCountdown::BeforeLunarTransitRise(secs) => {
                            page.set("iss_notice_kind", "");
                            page.set(
                                "iss_notice",
                                format!("ISS lunar transit in {} (rises 2m30s earlier)", format_mm_ss(secs)),
                            );
                        }
                        IssCountdown::LunarTransitApproaching(secs) => {
                            page.set("iss_notice_kind", "live");
                            page.set(
                                "iss_notice",
                                format!("ISS risen — Lunar transit in {}!", format_mm_ss(secs)),
                            );
                        }
                        IssCountdown::LunarTransitNow => {
                            page.set("iss_notice_kind", "live");
                            page.set("iss_notice", "ISS TRANSITING MOON NOW!");
                        }
                        IssCountdown::LunarTransitDescending => {
                            page.set("iss_notice_kind", "live");
                            page.set("iss_notice", "ISS descending after lunar transit");
                        }
                        IssCountdown::Done => {
                            page.set("iss_notice_kind", "");
                            page.set("iss_notice", "Orionid meteors & Comet ATLAS active tonight");
                        }
                    }
                }

                // Live Guided Lesson checklist on the Left Page
                let lesson_view = lessons::evaluate(lesson_kind, world, Some(aim), &sky);
                let show_lesson = self.guided_assist && lesson_kind != LessonKind::FreePlay;
                page.show("lesson_active", show_lesson);
                if show_lesson {
                    page.set("lesson_title", lesson_view.title);
                    page.set(
                        "lesson_progress",
                        if lesson_view.is_complete() {
                            "Complete ✓".to_owned()
                        } else {
                            format!("{}/{}", lesson_view.completed_count(), lesson_view.total_count())
                        },
                    );
                    page.list(
                        "lesson_steps",
                        lesson_view.steps.iter().enumerate().map(|(i, step)| {
                            let icon = if step.done {
                                "✓"
                            } else if lesson_view.active_index == Some(i) {
                                "▸"
                            } else {
                                "○"
                            };
                            let mark = if step.done {
                                "done"
                            } else if lesson_view.active_index == Some(i) {
                                "active"
                            } else {
                                ""
                            };
                            [icon.to_owned(), step.text.to_owned(), mark.to_owned()]
                        }),
                    );
                    if let Some(active) = lesson_view.active_step() {
                        page.show("lesson_has_active", true);
                        page.show("lesson_complete", false);
                        page.set("lesson_how", active.how);
                        page.set("lesson_why", active.why);
                    } else {
                        page.show("lesson_has_active", false);
                        page.show("lesson_complete", true);
                        page.set("lesson_how", "");
                        page.set("lesson_why", "");
                    }
                } else {
                    page.show("lesson_has_active", false);
                    page.show("lesson_complete", false);
                }

                if let Some(idx) = field_tools.selected_index()
                    && let Some(spec) = guide::TARGETS.get(idx)
                {
                    let dir = guide::target_direction(spec, &sky);
                    let (alt_deg, az_deg) = guide::alt_az_deg(dir);
                    page.show("has_target", true);
                    page.set("target_name", spec.name);
                    page.set("target_sub", spec.subtitle);
                    page.set("target_where", guide::where_text(az_deg, alt_deg));
                    page.set("target_power", format!("Best power: {}", spec.best_power));
                    let log_line = self
                        .observing_log
                        .get(idx)
                        .filter(|e| e.logged)
                        .map(logbook::ObservingLog::format_entry)
                        .unwrap_or_default();
                    page.show("target_logged", !log_line.is_empty());
                    page.set(
                        "target_log",
                        if log_line.is_empty() { String::new() } else { format!("Logged · {log_line}") },
                    );
                    page.set("target_see", spec.see);
                    page.show("target_can_laser", outside_view && !story);
                } else {
                    page.show("has_target", false);
                    page.show("target_logged", false);
                    page.set("target_log", "");
                }
            }

            if self.guide_tab == GuideTab::Sky {
                let targets_key = hash_key(&(
                    field_tools.selected_index(),
                    field_tools.logged_mask(),
                    night_cfg.preset,
                    night_cfg.moon_mode,
                    obs_prog.site_id,
                    sky_bucket,
                ));
                if self.hud.guide_targets_key != Some(targets_key) {
                    self.hud.guide_targets_key = Some(targets_key);
                    let mut rows: Vec<(f32, usize, [String; 7])> = guide::TARGETS
                        .iter()
                        .enumerate()
                        .map(|(idx, spec)| {
                            let dir = guide::target_direction(spec, &sky);
                            let (alt_deg, az_deg) = guide::alt_az_deg(dir);
                            let name = if spec.id == spec.name {
                                spec.name.to_owned()
                            } else {
                                format!("{} · {}", spec.id, spec.name)
                            };
                            let kind = spec.kind.label().to_owned();
                            let where_col = guide::where_text(az_deg, alt_deg);
                            let badge =
                                if field_tools.is_logged(idx) { "✓".to_owned() } else { String::new() };
                            let action = format!("target {idx}");
                            let mark = if field_tools.selected_index() == Some(idx) {
                                "selected"
                            } else if field_tools.is_logged(idx) {
                                "logged"
                            } else if alt_deg <= 0.0 {
                                "down"
                            } else {
                                ""
                            };
                            let log_line = self
                                .observing_log
                                .get(idx)
                                .filter(|e| e.logged)
                                .map(logbook::ObservingLog::format_entry)
                                .unwrap_or_default();
                            (alt_deg, idx, [name, kind, where_col, badge, action, mark.to_owned(), log_line])
                        })
                        .collect();
                    rows.sort_by(|a, b| b.0.total_cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
                    page.list("targets", rows.into_iter().map(|(_, _, row)| row));
                }
            }

            // Populate Gear & Nights tabs immediately when active, or staggered 1 frame after opening
            // so opening Tab never bursts all tabs' DOM updates into a single frame!
            let run_deferred = !just_opened && self.hud.guide_deferred_tabs;
            if run_deferred {
                self.hud.guide_deferred_tabs = false;
            }
            if self.guide_tab == GuideTab::Gear || run_deferred {
                let gear_key = hash_key(&(
                    self.guided_assist,
                    (
                        aim.view,
                        aim.eyepiece,
                        aim.flags,
                        gear_states,
                        dob_cap_on,
                        optics.filter_32,
                        optics.filter_9,
                        optics.goto_plugged,
                        optics.goto_active,
                        optics.goto_status,
                    ),
                    (
                        optics.screws_tight(),
                        (optics.finder_error_arcmin() * 10.0).round() as i32,
                        (optics.collim_error_arcmin() * 10.0).round() as i32,
                        (optics.mirror_delta_c * 10.0).round() as i32,
                        (optics.dew_fraction * 100.0).round() as i32,
                        (optics.dec_slide_m * 1000.0).round() as i32,
                        pad.screen,
                        pad.notice,
                        pad.alignment_mode() as u8,
                        (eq_level.0 * 100.0).round() as i32,
                    ),
                    (
                        (eq_level.1 * 100.0).round() as i32,
                        (eq_polar.0 * 100.0).round() as i32,
                        (eq_polar.1 * 100.0).round() as i32,
                        eq_now.map_or(0, |e| (e.cw_pos * 1000.0).round() as i32),
                        eq_now.is_some_and(|e| e.clutches_locked()),
                        field_tools.selected_index(),
                        night_cfg.weather,
                        obs_prog.site_id,
                        (display_sky.night.sqm * 10.0).round() as i32,
                    ),
                ));
                if self.hud.guide_gear_key != Some(gear_key) {
                    self.hud.guide_gear_key = Some(gear_key);
                    populate_gear_tab(
                        self.guided_assist,
                        page,
                        world,
                        aim,
                        &display_sky,
                        &optics,
                        &field_tools,
                        night_cfg,
                    );
                }
            }
            if self.guide_tab == GuideTab::Nights || run_deferred {
                let nights_key = hash_key(&(
                    until_dawn,
                    night_cfg.preset,
                    night_cfg.moon_mode,
                    night_cfg.weather,
                    obs_prog.site_id,
                    (display_sky.night.sqm * 10.0).round() as i32,
                    (display_sky.phase * 100.0).round() as u32,
                    sky_bucket,
                ));
                if self.hud.guide_nights_key != Some(nights_key) {
                    self.hud.guide_nights_key = Some(nights_key);
                    populate_nights_tab(page, &display_sky, until_dawn, night_cfg, &obs_prog);
                }
            }
            if self.guide_tab == GuideTab::Workshop {
                let ws_key = hash_key(&(
                    self.guided_assist,
                    workshop.credits,
                    workshop.completed_jobs,
                    workshop.reputation,
                    workshop.day,
                    workshop.ticket_id,
                    workshop.job_stage,
                    workshop.owned_upgrades,
                ));
                if self.hud.guide_workshop_key != Some(ws_key) {
                    self.hud.guide_workshop_key = Some(ws_key);
                    populate_workshop_tab(page, &workshop, self.guided_assist);
                }
            }
            if self.guide_tab == GuideTab::Club {
                let club_key = hash_key(&(
                    obs_prog.site_id,
                    obs_prog.unlocked_sites_mask,
                    obs_prog.quest_completed_mask,
                    obs_prog.credits,
                ));
                if self.hud.guide_club_key != Some(club_key) {
                    self.hud.guide_club_key = Some(club_key);
                    populate_club_tab(page, &obs_prog);
                }
            }
        }

        self.populate_debug_inspector(
            page,
            world,
            me,
            aim,
            optic,
            &display_sky,
            &optics,
            &pad,
            night_cfg,
            &obs_prog,
            &gear_states,
            scene,
            smooth_elapsed,
            server_elapsed_f32,
            now,
        );

        if aim.view == VIEW_WORKBENCH {
            self.gear.draw_items(session, now, dt, scene, TargetInfo::default(), None);
            self.clear_prompt_memo(page);
            self.set_note_memo(page, "", "");
            self.set_corner_hints_memo(
                page,
                !self.title_open && !self.guide_open,
                &[
                    ("1 / 2 / 3", "Turn Secondary Screws"),
                    ("4 / 5 / 6", "Turn Primary Knobs"),
                    ("Shift", "Fine screw turn"),
                    ("Q / Esc", "Exit workbench"),
                ],
            );
            page.set(
                "hint",
                "Shed Workbench Repair Shop · Click bolts/laser/tools or use 1-6 for collimation knobs · Q exit",
            );
            return;
        }

        if aim.view == VIEW_PAD {
            self.gear.draw_items(session, now, dt, scene, TargetInfo::default(), None);
            let (cur_az, cur_alt) = items::active_eq_tube(world)
                .map_or((goto_pad::PARK_AZ_RAD, goto_pad::PARK_ALT_RAD), |(_, g)| (g.az, g.alt));
            let pad_is_harmonic =
                items::active_equatorial_head(world).is_some_and(|(_, g)| items::is_harmonic_mount(g.kind));
            // The pad hides the eyepiece. Show the remaining nudge on
            // each axis so a completed rough slew isn't mistaken for a fix.
            let nudges = if self.guided_assist
                && pad.screen() == PadScreen::AlignSelect
                && pad.align_step == goto_pad::ALIGN_STEP_CENTER
                && !optics.goto_active
                && let Some(star) = goto_pad::ALIGN_STARS.get(pad.target_index as usize)
            {
                let (az, alt) = sky::angles(star.world_dir(&sky));
                let arcmin = |angle: f32| (angle * 60. / DEG).round() as i32;
                Some((
                    arcmin(optics_sim::shortest_angle_diff(cur_az, az) * cos(cur_alt)),
                    arcmin(alt - cur_alt),
                ))
            } else {
                None
            };
            let pad_key = hash_key(&(
                self.guided_assist,
                nudges,
                (
                    pad.screen,
                    pad.cursor,
                    pad.slew_rate,
                    pad.pier_side,
                    pad.align_mode,
                    pad.align_plan,
                    pad.align_step,
                    pad.align_star_1,
                    pad.align_star_2,
                    pad.catalog_step,
                    pad.catalog_cat,
                ),
                (
                    pad.target_kind,
                    pad.target_index,
                    pad.notice,
                    pad.slewing,
                    pad.tracking,
                    pad.parked,
                    pad.flip_reason,
                    optics.goto_unbalanced(),
                    optics.goto_obstructed(),
                    pad_is_harmonic,
                    (cur_az * 60.0).round() as i32,
                    (cur_alt * 60.0).round() as i32,
                ),
                (lights.elapsed / 15.0).floor() as i32,
            ));
            if self.hud.pad_key != Some(pad_key) {
                self.hud.pad_key = Some(pad_key);
                let lcd = pad.render_lcd(&sky, cur_az, cur_alt);
                page.set("pad_lcd_0", lcd[0].as_str());
                page.set("pad_lcd_1", lcd[1].as_str());
                page.set("pad_lcd_2", lcd[2].as_str());
                if let Some((x, y)) = nudges
                    && pad.notice() != PadNotice::MountObstructed
                {
                    let correction = if x == 0 && y == 0 {
                        "CENTERED < 1′".to_owned()
                    } else {
                        format!(
                            "{} {}′  {} {}′",
                            if x < 0 { "←" } else { "→" },
                            x.abs(),
                            if y < 0 { "↓" } else { "↑" },
                            y.abs()
                        )
                    };
                    page.set("pad_lcd_3", goto_pad::lcd_line(&correction));
                } else {
                    page.set("pad_lcd_3", lcd[3].as_str());
                }
                page.set(
                    "pad_pier_badge",
                    if pad_is_harmonic {
                        format!("ZKO HM5 · Zero CW · PIER {}", pad.pier_side().label())
                    } else {
                        format!("PIER {}", pad.pier_side().label())
                    },
                );
                let pad_hint = if optics.goto_unbalanced() || pad.notice() == PadNotice::Unbalanced {
                    "UNBALANCED! Add/slide counterweight on EQ shaft before slewing"
                } else {
                    match pad.screen() {
                        PadScreen::AlignSelect if pad.align_step == goto_pad::ALIGN_STEP_CENTER => {
                            if optics.goto_obstructed() || pad.notice() == PadNotice::MountObstructed {
                                "Mount obstructed — press BACK to pick a clear star or flip pier"
                            } else {
                                "Arrows center · Q for eyepiece · Enter confirms"
                            }
                        }
                        PadScreen::MeridianFlipPrompt => {
                            "Press ENTER to confirm meridian flip, or BACK to cancel"
                        }
                        PadScreen::Slewing => "Mount slewing to target — press STOP to abort",
                        _ => "Arrows navigate · Enter selects · R cycles rate · Q exits",
                    }
                };
                let rate = pad.slew_rate().description();
                let pad_hint = if self.guided_assist {
                    format!("- / =  {rate} · {pad_hint}")
                } else {
                    format!("- / =   ·   RATE   {rate}")
                };
                page.set("pad_hint", pad_hint.as_str());
                page.set("hint", format!("GoTo Hand Controller · {}", pad_hint));
            }
            self.clear_prompt_memo(page);
            self.set_note_memo(page, "", "");
            self.set_corner_hints_memo(
                page,
                !self.title_open && !self.guide_open,
                &[
                    ("WASD / Arrows", "Navigate / nudge"),
                    ("Enter", "Select / confirm"),
                    ("Backspace", "Back"),
                    ("- / =", pad.slew_rate().description()),
                    ("R / M / X", "Rate / Menu / Stop"),
                    ("Q / Esc", "Exit hand pad"),
                ],
            );
            return;
        }
        self.hud.pad_key = None;

        if aim.view == VIEW_EQ_LEVEL {
            self.gear.draw_items(session, now, dt, scene, TargetInfo::default(), None);
            let eq = items::eq_setup(world).unwrap_or_else(EqSetup::on_patio);
            let (bx, bz) = eq.bubble_offset();
            page.set("bubble_x", format!("{:.2}px", bx * 74.0));
            page.set("bubble_z", format!("{:.2}px", -bz * 74.0));
            page.set("bubble_ok", if self.guided_assist && eq.is_level() { "ok" } else { "" });
            let tilt = eq.tilt_deg();
            let status = if !self.guided_assist {
                String::new()
            } else if eq.is_level() {
                format!("Level ✓ ({})", fmt_deg_2(tilt))
            } else {
                format!(
                    "Tilt {} (x {}, z {})",
                    fmt_deg_1(tilt),
                    fmt_signed_deg_1(eq.level_x_deg),
                    fmt_signed_deg_1(eq.level_z_deg)
                )
            };
            page.set("bubble_readout", &status);
            self.clear_prompt_memo(page);
            self.set_note_memo(page, "", "");
            self.set_corner_hints_memo(
                page,
                !menu_open,
                &[("WASD", "Adjust legs"), ("Shift", "Fine trim"), ("Q", "Exit")],
            );
            page.set("hint", format!("Tripod Level · {status} · WASD adjust legs · Shift fine · Q exit"));
            return;
        }

        if aim.view == VIEW_EQ_BALANCE {
            self.gear.draw_items(session, now, dt, scene, TargetInfo::default(), None);
            let eq = items::eq_setup(world).unwrap_or_else(EqSetup::on_patio);
            let active_eq = items::active_equatorial_head(world);
            let head_e = active_eq.map(|(e, _)| e).or_else(|| items::find_kind(world, PART_EQ_HEAD));
            let head_kind = active_eq.map_or(PART_EQ_HEAD, |(_, g)| g.kind);
            let is_harmonic = items::is_harmonic_mount(head_kind);
            let eq_tube = head_e.and_then(|h| items::fitted_eq_tube(world, h));
            let eq_tube_kind =
                eq_tube.and_then(|t| world.get::<GearItem>(t)).map_or(PART_LARKSPUR_80, |g| g.kind);
            let ota_name = tube_display_name(eq_tube_kind);
            let tube_mass_kg = eq_tube.map_or(0.0, |t| items::tube_total_mass_kg(world, t));
            let discs = head_e.map_or_else(Vec::new, |h| items::fitted_cw_discs(world, h));
            let cw_label = format_cw_discs(&discs);
            let total_cw_kg: f32 = discs.iter().map(|&(m, _)| m).sum();
            let rec_kg = if eq_tube.is_some() { EqSetup::recommended_cw_kg(tube_mass_kg) } else { 0.0 };
            let nm = if is_harmonic { 0.0 } else { eq.ra_imbalance_nm_discs(tube_mass_kg, &discs) };
            let nm_str = fmt_torque_nm(nm);
            let balanced = eq_tube.is_some() && (is_harmonic || eq.is_balanced_discs(tube_mass_kg, &discs));
            let overloaded = eq_tube.is_some() && items::is_mount_overloaded(head_kind, tube_mass_kg);
            let has_finder = eq_tube.is_some_and(|t| items::fitted_finder(world, t).is_some());
            let has_barlow = eq_tube.is_some_and(|t| items::fitted_barlow(world, t).is_some());
            let has_ep = eq_tube.is_some_and(|t| items::fitted_eyepiece(world, t).is_some());
            let has_mask = eq_tube.is_some_and(|t| items::fitted_bahtinov(world, t).is_some());
            let has_diag = eq_tube.is_some_and(|t| items::fitted_diagonal(world, t).is_some());
            let has_cam = eq_tube.is_some_and(|t| items::fitted_camera(world, t).is_some());
            let dec_nm = optics.dec_torque_nm_full(
                eq_tube_kind,
                has_finder,
                has_barlow,
                has_ep,
                has_mask,
                has_diag,
                has_cam,
            );
            let dec_nm_str = fmt_torque_nm(dec_nm);
            let dec_cm_str = fmt_signed_cm(optics.dec_slide_m);
            let dec_ok = eq_tube.is_some()
                && optics.is_dec_balanced_full(
                    eq_tube_kind,
                    has_finder,
                    has_barlow,
                    has_ep,
                    has_mask,
                    has_diag,
                    has_cam,
                );

            // Populate calm visual EQ Balance overlay (`#eq-balance`).
            page.set(
                "eqb_ota",
                if eq_tube.is_some() {
                    format!("{ota_name} · {}", format_mount_payload(head_kind, tube_mass_kg))
                } else {
                    format!("No optical tube · {}", format_mount_payload(head_kind, 0.0))
                },
            );
            page.set("eqb_cw", if is_harmonic { "Zero CW Needed (Strain-Wave)" } else { &cw_label });
            let need_more_cw =
                !is_harmonic && eq_tube.is_some() && !balanced && total_cw_kg + 0.01 < rec_kg && nm > 0.0;
            page.show("eqb_cw_warn_show", overloaded || need_more_cw || (!is_harmonic && discs.is_empty()));
            page.set(
                "eqb_cw_warn",
                if overloaded {
                    format!(
                        "Overloaded: {ota_name} ({tube_mass_kg:.2} kg) exceeds {:.1} kg mount rating",
                        items::mount_max_payload_kg(head_kind)
                    )
                } else if !is_harmonic && discs.is_empty() {
                    format!("Attach counterweights for {ota_name} (rec ~{rec_kg:.1} kg)")
                } else if need_more_cw {
                    format!(
                        "Add counterweight disc for {ota_name} ({tube_mass_kg:.2} kg · rec ~{rec_kg:.1} kg)"
                    )
                } else {
                    String::new()
                },
            );
            let ra_pct = if eq_tube.is_some() { (50.0 - (nm / 4.0) * 50.0).clamp(4.0, 96.0) } else { 50.0 };
            page.set("eqb_ra_pos", format!("{ra_pct:.1}%"));
            page.set("eqb_ra_ok", if self.guided_assist && balanced { "ok" } else { "" });
            page.set(
                "eqb_ra_val",
                if !self.guided_assist {
                    nm_str.clone()
                } else if is_harmonic {
                    "Zero CW ✓ (0.00 N·m)".to_owned()
                } else if eq_tube.is_none() {
                    format!("{:.1} cm", clean_zero_1(eq.cw_pos * 100.0))
                } else if balanced {
                    format!("Balanced ✓ ({nm_str})")
                } else if nm > 0.0 {
                    format!("{nm_str} · Tube-heavy")
                } else {
                    format!("{nm_str} · CW-heavy")
                },
            );
            page.set(
                "eqb_ra_cm",
                if is_harmonic {
                    "ZKO HM5 · Strain-Wave".to_owned()
                } else {
                    format!("Shaft {:.1} cm", clean_zero_1(eq.cw_pos * 100.0))
                },
            );

            let dec_pct =
                if eq_tube.is_some() { (50.0 - (dec_nm / 1.5) * 50.0).clamp(4.0, 96.0) } else { 50.0 };
            page.set("eqb_dec_pos", format!("{dec_pct:.1}%"));
            page.set("eqb_dec_ok", if self.guided_assist && dec_ok { "ok" } else { "" });
            page.set(
                "eqb_dec_val",
                if !self.guided_assist {
                    dec_nm_str.clone()
                } else if eq_tube.is_none() {
                    "—".to_owned()
                } else if dec_ok {
                    format!("Balanced ✓ ({dec_nm_str})")
                } else if dec_nm > 0.0 {
                    format!("{dec_nm_str} · Nose-heavy")
                } else {
                    format!("{dec_nm_str} · Rear-heavy")
                },
            );
            page.set("eqb_dec_cm", format!("Slide {dec_cm_str}"));
            page.set(
                "eqb_clutch",
                if is_harmonic {
                    "SELF-LOCKING"
                } else if eq.clutches_locked() {
                    "LOCKED"
                } else {
                    "UNLOCKED"
                },
            );
            page.set(
                "eqb_clutch_mark",
                if is_harmonic || eq.clutches_locked() { "locked" } else { "unlocked" },
            );

            let dec_tag = if eq_tube.is_none() {
                String::new()
            } else if dec_ok {
                format!(" · DEC Balanced ✓ ({dec_nm_str})")
            } else {
                format!(" · DEC {dec_nm_str} (A/D slide {dec_cm_str})")
            };
            let clutch_hint = if is_harmonic {
                "Strain-wave self-locking ✓"
            } else if eq.clutches_locked() {
                "Clutches locked · R unlock to test sag"
            } else {
                "Clutches unlocked · R lock clutches"
            };
            let balance_msg = if is_harmonic {
                format!("ZKO HM5 · Strain-Wave · 13.5 kg rated · Zero CW{dec_tag}")
            } else if eq_tube.is_none() {
                format!("Counterweight at {:.1} cm (mount OTA to balance)", clean_zero_1(eq.cw_pos * 100.0))
            } else if balanced {
                if eq.clutches_locked() {
                    format!("RA Balanced ✓ ({nm_str}){dec_tag} · Clutches locked ✓")
                } else {
                    format!("RA Balanced ✓ ({nm_str}){dec_tag} · press R to lock clutches")
                }
            } else if need_more_cw && nm > 0.0 {
                format!("RA {nm_str} tube-heavy (add CW disc){dec_tag} · {clutch_hint}")
            } else if nm > 0.0 {
                format!("RA {nm_str} tube-heavy (S){dec_tag} · {clutch_hint}")
            } else {
                format!("RA {nm_str} CW-heavy (W){dec_tag} · {clutch_hint}")
            };
            self.clear_prompt_memo(page);
            let cw_cm = clean_zero_1(eq.cw_pos * 100.0);
            let balance_note = if balanced && dec_ok && eq_tube.is_some() {
                "RA Balanced ✓ · DEC Balanced ✓"
            } else {
                ""
            };
            self.set_note_memo(
                page,
                if menu_open || !self.guided_assist { "" } else { balance_note },
                if self.guided_assist && !balance_note.is_empty() { "ok" } else { "" },
            );
            self.set_corner_hints_memo(
                page,
                !menu_open,
                &[
                    ("W / S / Wheel", "Slide counterweight (RA)"),
                    ("A / D", "Slide tube (DEC)"),
                    ("Shift", "Fine slide"),
                    ("R", if eq.clutches_locked() { "Unlock clutches" } else { "Lock clutches" }),
                    ("Q / Esc", "Done"),
                ],
            );
            page.set(
                "hint",
                format!(
                    "EQ Balance ({cw_cm:.1} cm) · {balance_msg} · W/S or Scroll RA · A/D DEC · Shift fine · R clutches · Q/Esc done"
                ),
            );
            return;
        }

        if aim.view == VIEW_EQ_AIM {
            self.gear.draw_items(session, now, dt, scene, TargetInfo::default(), None);
            // Gentle red night-vision worklight so the EQ housing & held brass compass stay crisp in dark skies.
            scene.lights.push(Light {
                id: named("eq_aim_worklight", 0),
                at: scene.eye.turn.up() * 0.08 + scene.eye.turn.forward() * 0.08,
                color: Vec3::new(1.0, 0.28, 0.18),
                strength: 0.45,
                reach: 2.2,
                way: scene.eye.turn.forward(),
                cone: 75.0 * DEG,
                shadows: false,
                air: 0.0,
                lens: 0.0,
                size: 0.06,
                even: 0.85,
            });
            let eq = items::eq_setup(world).unwrap_or_else(EqSetup::on_patio);
            let hdg = (eq.heading_deg().round() as i32).rem_euclid(360);
            let abbr = guide::compass_abbrev(eq.heading_deg());
            let rough_ok = self.guided_assist && eq.is_rough_north_set();
            let note = if !self.guided_assist {
                String::new()
            } else if rough_ok {
                format!("Rough North set ✓ ({hdg:03}° {abbr}) · Set latitude")
            } else {
                format!("A / D · {hdg:03}° {abbr} → 000° N")
            };
            self.clear_prompt_memo(page);
            self.set_note_memo(page, if menu_open { "" } else { &note }, if rough_ok { "ok" } else { "" });
            self.set_corner_hints_memo(
                page,
                !menu_open,
                &[("A / D", "Swing mount toward North"), ("Shift", "Fine swing"), ("Q", "Exit")],
            );
            page.set("hint", format!("{note} · A/D swing azimuth · Shift fine · Q exit"));
            return;
        }

        if aim.view == VIEW_EQ_TILT {
            self.gear.draw_items(session, now, dt, scene, TargetInfo::default(), None);
            // Crisp red night-vision inspection worklight aimed squarely at the engraved 0°–70° latitude scale.
            scene.lights.push(Light {
                id: named("eq_tilt_worklight", 0),
                at: scene.eye.turn.up() * 0.04 + scene.eye.turn.right() * 0.03,
                color: Vec3::new(1.0, 0.38, 0.28),
                strength: 1.05,
                reach: 1.5,
                way: scene.eye.turn.forward(),
                cone: 44.0 * DEG,
                shadows: false,
                air: 0.0,
                lens: 0.0,
                size: 0.04,
                even: 0.9,
            });
            let eq = items::eq_setup(world).unwrap_or_else(EqSetup::on_patio);
            let lat = eq.latitude_deg();
            let lat_ok = self.guided_assist && eq.is_latitude_set();
            let note = if !self.guided_assist {
                String::new()
            } else if lat_ok {
                format!("Latitude {} set ✓ · Check polar scope", fmt_deg_1(lat))
            } else {
                format!("W / S · {} → 40.0° N", fmt_deg_1(lat))
            };
            self.clear_prompt_memo(page);
            self.set_note_memo(page, if menu_open { "" } else { &note }, if lat_ok { "ok" } else { "" });
            self.set_corner_hints_memo(
                page,
                !menu_open,
                &[("W / S", "Crank latitude (20°–60°)"), ("Shift", "Fine trim"), ("Q", "Exit")],
            );
            page.set("hint", format!("{note} · W/S latitude jack · Shift fine · Q exit"));
            return;
        }

        if in_polar_scope {
            let eq = items::eq_setup(world).unwrap_or_else(EqSetup::on_patio);
            let is_harmonic =
                items::active_equatorial_head(world).is_some_and(|(_, g)| items::is_harmonic_mount(g.kind));
            let (tx, ty) = polar_scope_target_svg(&sky);
            page.set("polar_tx", format!("{tx:.2}px"));
            page.set("polar_ty", format!("{ty:.2}px"));
            let aligned = self.guided_assist && eq.is_polar_aligned();
            page.set("polar_ok", if aligned { "ok" } else { "" });
            let mount = if is_harmonic { "ZKO HM5 · " } else { "" };
            let readout = if eq.at_az_bolt_stop() && !eq.is_polar_aligned() {
                "Azimuth bolt at ±8° stop · Reset at base".to_owned()
            } else if !self.guided_assist {
                String::new()
            } else {
                let err = fmt_deg_2(eq.polar_error_deg());
                if aligned {
                    format!("{mount}Aligned · {err}")
                } else {
                    format!("{mount}Polar error {err} · WASD to adjust")
                }
            };
            page.set("polar_readout", &readout);
            self.clear_prompt_memo(page);
            self.set_note_memo(page, "", "");
            if is_harmonic {
                self.set_corner_hints_memo(
                    page,
                    !menu_open,
                    &[
                        ("WASD", "Fine Az (±8°) / Alt bolts"),
                        ("Shift", "Micro bolts (0.9°/s)"),
                        ("Q", "Exit"),
                    ],
                );
            } else {
                self.set_corner_hints_memo(
                    page,
                    !menu_open,
                    &[
                        ("WASD", "Fine Az (±8°) / Alt bolts"),
                        ("Shift", "Micro bolts (0.9°/s)"),
                        ("R", if eq.clutches_locked() { "Unlock clutches" } else { "Lock clutches" }),
                        ("Q", "Exit"),
                    ],
                );
            }
            page.set(
                "hint",
                if is_harmonic {
                    format!("Polar Scope · {readout} · WASD fine bolts · Shift micro · Q exit")
                } else {
                    format!("Polar Scope · {readout} · WASD fine bolts · Shift micro · R clutches · Q exit")
                },
            );
            return;
        }

        if aim.view == VIEW_GRAB {
            let mut live_aim = aim;
            if !(live_aim.is_eq_mounted() && live_aim.is_eq_locked()) {
                live_aim.nudge(-self.left, self.up);
            }
            let grab_tube = world
                .only::<Observing>()
                .and_then(|r| world.get::<Observing>(r))
                .filter(|obs| obs.player == me && !obs.tube.is_none())
                .map(|obs| (obs.tube, live_aim.az, live_aim.tube()));
            self.gear.draw_items(session, now, dt, scene, TargetInfo::default(), grab_tube);
            self.clear_prompt_memo(page);
            let active_tube_kind = grab_tube
                .and_then(|(te, _, _)| world.get::<GearItem>(te))
                .map_or_else(|| aim.tube_kind(), |g| g.kind);
            let tube_name = tube_display_name(active_tube_kind);
            let grab_parent_kind = grab_tube
                .and_then(|(te, _, _)| world.get::<GearItem>(te))
                .and_then(|g| world.get::<GearItem>(g.parent))
                .map(|p| p.kind);
            let on_harmonic = grab_parent_kind.is_some_and(items::is_harmonic_mount)
                || (aim.is_eq_mounted()
                    && items::active_equatorial_head(world)
                        .is_some_and(|(_, g)| items::is_harmonic_mount(g.kind)));
            let on_eq_mount = aim.is_eq_mounted() || grab_parent_kind.is_some_and(items::is_equatorial_mount);
            let eq_locked = on_eq_mount && (on_harmonic || aim.is_eq_locked());
            let clash_warn = on_eq_mount && optics_sim::check_tripod_clash(live_aim.az, live_aim.alt, true);
            let note = if clash_warn {
                "Tripod leg in the way · Swing around pier".to_owned()
            } else if on_harmonic {
                format!("ZKO HM5 · {tube_name}")
            } else if eq_locked {
                format!("{tube_name} · Clutches locked")
            } else {
                tube_name.to_owned()
            };
            self.set_note_memo(
                page,
                if menu_open { "" } else { &note },
                if clash_warn { "warn" } else { "" },
            );
            let has_finder = aim.has_finder != 0;
            let mut hints = [("", ""); 10];
            let mut n = 0usize;
            let mut push_hint = |k: &'static str, v: &'static str| {
                hints[n] = (k, v);
                n += 1;
            };
            if on_harmonic {
                push_hint("WASD", "Electronic slew");
                push_hint("E", if has_finder { "Finder / Eyepiece" } else { "Eyepiece" });
                push_hint("V", "1× sight");
                push_hint("T", if field_tools.laser_on { "Laser (on)" } else { "Laser" });
            } else if eq_locked {
                push_hint("R", "Unlock clutches for manual aim");
                push_hint("E", if has_finder { "Finder / Eyepiece" } else { "Eyepiece" });
                push_hint("V", "1× sight");
                push_hint("T", if field_tools.laser_on { "Laser (on)" } else { "Laser" });
            } else {
                push_hint("WASD / Mouse", "Rough aim");
                push_hint("Shift", "Fine aim");
                push_hint("E", if has_finder { "Finder / Eyepiece" } else { "Eyepiece" });
                push_hint("V", "1× sight");
                push_hint("T", if field_tools.laser_on { "Laser (on)" } else { "Laser" });
            }
            if on_eq_mount {
                if !eq_locked && !on_harmonic {
                    push_hint("R", "Lock clutches");
                }
                if optics.goto_plugged {
                    push_hint("G", "GoTo pad");
                }
            }
            if !eq_locked || on_harmonic {
                push_hint(
                    "- / =",
                    if pad.slew_rate == goto_pad::RATE_AUTO && !on_harmonic {
                        "Rough 36°/s"
                    } else {
                        pad.slew_rate().description()
                    },
                );
            }
            push_hint("Q", "Release");
            self.set_corner_hints_memo(page, !menu_open, &hints[..n]);
            let hint = if on_harmonic {
                format!(
                    "ZKO HM5 · Strain-Wave · 13.5 kg rated · Zero CW · {tube_name} · WASD Electronic Slew · E eyepiece · V sight · G GoTo · Q release"
                )
            } else if eq_locked {
                format!(
                    "Grabbing {tube_name} · Clutches locked — press R to unlock for manual rough aim · E eyepiece · V sight · G GoTo · Q release"
                )
            } else if on_eq_mount {
                format!(
                    "Grabbing {tube_name} · Clutches unlocked · WASD/Mouse rough-aim · Shift fine · R lock clutches · E eyepiece · V sight · T laser · Q release"
                )
            } else if active_tube_kind == PART_BIG_TUB_8 {
                "Grabbing telescope · WASD/Mouse rough-aim · Shift fine · E look in finder/eyepiece · V sight · T laser · Q release"
                    .to_owned()
            } else {
                format!(
                    "Grabbing {tube_name} · WASD/Mouse rough-aim · Shift fine · E look in finder/eyepiece · V sight · T laser · Q release"
                )
            };
            page.set("hint", hint);
            return;
        }

        if aim.view != 0 {
            self.clear_prompt_memo(page);
            let active_tube_kind = aim.tube_kind();
            let obs_parent_kind = world
                .only::<Observing>()
                .and_then(|r| world.get::<Observing>(r))
                .filter(|obs| obs.player == me && !obs.tube.is_none())
                .and_then(|obs| world.get::<GearItem>(obs.tube))
                .and_then(|g| world.get::<GearItem>(g.parent))
                .map(|p| p.kind);
            let on_harmonic = obs_parent_kind.is_some_and(items::is_harmonic_mount)
                || (aim.is_eq_mounted()
                    && items::active_equatorial_head(world)
                        .is_some_and(|(_, g)| items::is_harmonic_mount(g.kind)));
            let on_eq_mount = aim.is_eq_mounted() || obs_parent_kind.is_some_and(items::is_equatorial_mount);
            let eq_locked = on_eq_mount && (on_harmonic || aim.is_eq_locked());
            let focus_status = if !self.guided_assist {
                "drawtube"
            } else if aim_defocus.min(defocus) <= 1.5 {
                "in focus"
            } else {
                "out of focus"
            };
            let mask_tag = if aim.has_bahtinov() { " · Bahtinov mask" } else { "" };
            let track_tag = if on_harmonic && optics.goto_active {
                " · ZKO HM5 GoTo (24°/s)"
            } else if on_harmonic {
                " · ZKO HM5 · Strain-Wave · 13.5 kg rated · Zero CW"
            } else if on_eq_mount && optics.goto_active {
                " · GoTo slewing"
            } else if aim.is_tracking() {
                " · EQ tracking"
            } else if eq_locked {
                " · EQ clutches locked"
            } else if on_eq_mount {
                " · clutches unlocked (R lock)"
            } else {
                ""
            };
            let red_dot_pct = (self.red_dot_brightness * 100.0).round() as u32;
            let mut note = match optic {
                _ if cap_blocked => "Dust cap on · Q to step away".to_owned(),
                Optic::Eye => "1× Sight".to_owned(),
                Optic::Binoculars => "10×50".to_owned(),
                Optic::Finder => "8×50 Finder".to_owned(),
                Optic::RedDot => format!("1× · LED {red_dot_pct}%"),
                Optic::Camera { .. } => String::new(),
                _ => {
                    let mm = items::eyepiece_focal_mm(ep_kind).unwrap_or(32.);
                    let barlow = if aim.has_barlow() { " + 2× Barlow" } else { "" };
                    let power = optic.power();
                    let power = if (power - power.round()).abs() < 0.05 || power >= 100. {
                        format!("{power:.0}")
                    } else {
                        format!("{power:.1}")
                    };
                    let mount = if on_harmonic { "ZKO HM5 · " } else { "" };
                    format!("{mount}{mm:.0} mm{barlow} ({power}×)")
                }
            };
            if self.guided_assist && !cap_blocked {
                if matches!(optic, Optic::Finder | Optic::RedDot) {
                    let err = optics.finder_error_arcmin();
                    note = if optics.is_finder_aligned() {
                        format!("Finder aligned ✓ · {err:.1}′")
                    } else {
                        format!("Finder align: {err:.1}′ off · R + WASD")
                    };
                } else if !story && aim.view == 2 && active_tube_kind == PART_BIG_TUB_8 {
                    if !optics.is_collimated() {
                        note.push_str(&format!(
                            " · Collimation: {:.1}′ off · R + WASD",
                            optics.collim_error_arcmin()
                        ));
                    } else if aim.held & CLUTCH != 0 {
                        note.push_str(" · Collimated");
                    }
                }
                if on_eq_mount
                    && pad.plugged_in
                    && pad.screen() == PadScreen::AlignSelect
                    && pad.align_step == goto_pad::ALIGN_STEP_CENTER
                    && !optics.goto_active
                {
                    note = format!("Center {} · G to confirm", pad.active_target_name());
                }
            }
            self.set_note_memo(
                page,
                if menu_open { "" } else { &note },
                if cap_blocked { "warn" } else { "" },
            );

            if cap_blocked {
                self.set_corner_hints_memo(page, !menu_open, &[("Q", "Exit & remove dust cap")]);
            } else {
                let mut hints = [("", ""); 14];
                let mut n = 0usize;
                let mut push_hint = |k: &'static str, v: &'static str| {
                    hints[n] = (k, v);
                    n += 1;
                };
                if aim.controls_mount() {
                    push_hint(
                        "- / =",
                        if aim.view == 3 && pad.slew_rate == goto_pad::RATE_AUTO && !eq_locked {
                            "Rough 36°/s"
                        } else {
                            pad.slew_rate().description()
                        },
                    );
                }
                if on_eq_mount && matches!(aim.view, 1 | 2 | VIEW_CAMERA) {
                    push_hint("WASD / Arrows", "Electronic slew");
                    push_hint("Shift", "Fine");
                } else {
                    push_hint("WASD", "Aim");
                    push_hint("Shift", "Fine aim");
                }
                if aim.view == 2 {
                    push_hint("Scroll", "Focus");
                    if aim.has_finder != 0 {
                        push_hint("E", if aim.is_red_dot() { "Red-Dot finder" } else { "8×50 finder" });
                    }
                    push_hint("V", "1× sight");
                    if active_tube_kind == PART_BIG_TUB_8 {
                        push_hint("R+WASD", "Collimate mirror");
                    }
                } else if optic == Optic::Binoculars {
                    push_hint("B / Q", "Lower binoculars");
                } else if optic == Optic::RedDot {
                    push_hint("Scroll", "LED brightness");
                    push_hint("E", "Eyepiece");
                    push_hint("V", "1× sight");
                    push_hint("R+WASD", "Align red-dot");
                } else if optic == Optic::Finder {
                    push_hint("E", "Eyepiece");
                    push_hint("V", "1× sight");
                    push_hint("R+WASD", "Align finder");
                } else {
                    push_hint("E", "Optic");
                    push_hint("V", "Return");
                }
                if on_eq_mount {
                    if aim.view != 1 && !on_harmonic {
                        push_hint("R", if eq_locked { "Unlock clutches" } else { "Lock clutches" });
                    }
                    if optics.goto_plugged {
                        if pad.screen() == PadScreen::AlignSelect
                            && pad.align_step == goto_pad::ALIGN_STEP_CENTER
                        {
                            push_hint("G", "Confirm align star");
                        } else {
                            push_hint("G", "GoTo pad");
                        }
                    }
                }
                push_hint("Tab", "Field Guide");
                push_hint("N", if self.constellations { "Constellations (on)" } else { "Constellations" });
                push_hint("Q", "Exit");
                self.set_corner_hints_memo(page, !menu_open, &hints[..n]);
            }

            let optic_hint_key = hash_key(&(
                pad.slew_rate,
                cap_blocked,
                on_eq_mount,
                aim.view,
                aim.eyepiece,
                aim.flags,
                red_dot_pct,
                mask_tag,
                track_tag,
                focus_status,
                (aim.focus_mm * 10.0).round() as i32,
                (
                    obs_prog.sensor_mode,
                    obs_prog.sub_count,
                    (obs_prog.sensor_temp_c * 10.0).round() as i32,
                    (obs_prog.stack_snr * 10.0).round() as i32,
                ),
            ));
            if self.hud.optic_hint_key != Some(optic_hint_key) {
                self.hud.optic_hint_key = Some(optic_hint_key);
                let hint = if cap_blocked {
                    "The dust cap is still on! Press Q to exit and take it off at the front of the tube"
                        .to_owned()
                } else {
                    match optic {
                        Optic::Eye => {
                            "1× · WASD aim · Shift fine · E optic · Tab guide · N lines · Q exit".to_owned()
                        }
                        Optic::Binoculars => {
                            "10×50 Binoculars · 6.5° upright · WASD/Mouse scan · Shift fine · B or Q lower"
                                .to_owned()
                        }
                        Optic::RedDot if on_eq_mount => format!(
                            "Red-Dot 1× · upright · LED {red_dot_pct}% · Scroll brightness · WASD/Arrows: Electronic Slew · Shift: Fine · R: Clutches · G: GoTo Pad · R+WASD align · E eyepiece · Q exit"
                        ),
                        Optic::RedDot => format!(
                            "Red-Dot 1× · upright · LED {red_dot_pct}% · Scroll brightness · WASD aim · Shift fine · R+WASD align · E eyepiece · V sight · Q exit"
                        ),
                        Optic::Finder if on_eq_mount => {
                            "8×50 · inverted · WASD/Arrows: Electronic Slew · Shift: Fine · R: Clutches · G: GoTo Pad · E eyepiece · V upright sight · Q exit"
                                .to_owned()
                        }
                        Optic::Finder => {
                            "8×50 · inverted · WASD aim · Shift fine · E eyepiece · V upright sight · Tab guide · N lines · Q exit"
                                .to_owned()
                        }
                        Optic::Plossl => format!(
                            "32 mm (37.5×) · inverted{mask_tag} · {:.1} mm ({focus_status}) · Scroll/[ ] focus · WASD aim · Shift fine · E finder · V upright sight · Tab guide · N lines · Q exit",
                            aim.focus_mm
                        ),
                        Optic::Plossl9 => format!(
                            "9 mm ({}×) · inverted{mask_tag} · {:.1} mm ({focus_status}) · Scroll/[ ] focus · WASD aim · Shift fine · E finder · V upright sight · Tab guide · N lines · Q exit",
                            logbook::ObservingLog::rounded_magnification(1200.0, 9.0, false),
                            aim.focus_mm
                        ),
                        Optic::PlosslBarlow => format!(
                            "32 mm + 2× Barlow ({}×) · inverted{mask_tag} · {:.1} mm ({focus_status}) · Scroll/[ ] focus · WASD aim · Shift fine · E finder · V upright sight · Tab guide · N lines · Q exit",
                            logbook::ObservingLog::rounded_magnification(1200.0, 32.0, true),
                            aim.focus_mm
                        ),
                        Optic::Plossl9Barlow => format!(
                            "9 mm + 2× Barlow ({}×) · inverted{mask_tag} · {:.1} mm ({focus_status}) · Scroll/[ ] focus · WASD aim · Shift fine · E finder · V upright sight · Tab guide · N lines · Q exit",
                            logbook::ObservingLog::rounded_magnification(1200.0, 9.0, true),
                            aim.focus_mm
                        ),
                        Optic::Larkspur32 if on_eq_mount => format!(
                            "Larkspur 80 · 32 mm (18.8×) · upright{track_tag} · {:.1} mm ({focus_status}) · Scroll/[ ] focus · WASD/Arrows: Electronic Slew · Shift: Fine · R: Clutches · G: GoTo Pad · Q exit",
                            aim.focus_mm
                        ),
                        Optic::Larkspur32 => format!(
                            "Larkspur 80 · 32 mm (18.8×) · upright{track_tag} · {:.1} mm ({focus_status}) · Scroll/[ ] focus · WASD aim · Shift fine · V 1× sight · Tab guide · N lines · Q exit",
                            aim.focus_mm
                        ),
                        Optic::Larkspur9 if on_eq_mount => format!(
                            "Larkspur 80 · 9 mm (66.7×) · upright{track_tag} · {:.1} mm ({focus_status}) · Scroll/[ ] focus · WASD/Arrows: Electronic Slew · Shift: Fine · R: Clutches · G: GoTo Pad · Q exit",
                            aim.focus_mm
                        ),
                        Optic::Larkspur9 => format!(
                            "Larkspur 80 · 9 mm (66.7×) · upright{track_tag} · {:.1} mm ({focus_status}) · Scroll/[ ] focus · WASD aim · Shift fine · V 1× sight · Tab guide · N lines · Q exit",
                            aim.focus_mm
                        ),
                        Optic::Larkspur32Barlow if on_eq_mount => format!(
                            "Larkspur 80 · 32 mm + 2× Barlow (37.5×) · upright{track_tag} · {:.1} mm ({focus_status}) · Scroll/[ ] focus · WASD/Arrows: Electronic Slew · Shift: Fine · R: Clutches · G: GoTo Pad · Q exit",
                            aim.focus_mm
                        ),
                        Optic::Larkspur32Barlow => format!(
                            "Larkspur 80 · 32 mm + 2× Barlow (37.5×) · upright{track_tag} · {:.1} mm ({focus_status}) · Scroll/[ ] focus · WASD aim · Shift fine · V 1× sight · Tab guide · N lines · Q exit",
                            aim.focus_mm
                        ),
                        Optic::Larkspur9Barlow if on_eq_mount => format!(
                            "Larkspur 80 · 9 mm + 2× Barlow ({}×) · upright{track_tag} · {:.1} mm ({focus_status}) · Scroll/[ ] focus · WASD/Arrows: Electronic Slew · Shift: Fine · R: Clutches · G: GoTo Pad · Q exit",
                            logbook::ObservingLog::rounded_magnification(600.0, 9.0, true),
                            aim.focus_mm
                        ),
                        Optic::Larkspur9Barlow => format!(
                            "Larkspur 80 · 9 mm + 2× Barlow ({}×) · upright{track_tag} · {:.1} mm ({focus_status}) · Scroll/[ ] focus · WASD aim · Shift fine · V 1× sight · Tab guide · N lines · Q exit",
                            logbook::ObservingLog::rounded_magnification(600.0, 9.0, true),
                            aim.focus_mm
                        ),
                        Optic::Custom { tube_kind: tk, eyepiece_kind: ek, barlow, .. } => {
                            let orient =
                                if optic.is_inverted() { "inverted" } else { "upright mirror-flipped" };
                            let barlow_str = if barlow { " + 2× Barlow" } else { "" };
                            let ctrl = if on_eq_mount {
                                "WASD/Arrows: Electronic Slew · Shift: Fine · R: Clutches · G: GoTo Pad"
                            } else {
                                "WASD aim · Shift fine · V 1× sight · Tab guide"
                            };
                            format!(
                                "{} · {}{barlow_str} ({:.1}×) · {orient}{track_tag} · {:.1} mm ({focus_status}) · Scroll/[ ] focus · {ctrl} · Q exit",
                                short_name(tk),
                                short_name(ek),
                                optic.power(),
                                aim.focus_mm
                            )
                        }
                        Optic::Camera { tube_kind: tk, .. } if on_eq_mount => format!(
                            "ZKO ZKI533 Cooled CMOS/IR · {} · {} · {} · {} subs · SNR {:.1} · WASD/Arrows: Electronic Slew · Shift: Fine · R: Clutches · G: GoTo Pad · Scroll/[ ] focus · Q exit",
                            short_name(tk),
                            obs_prog.mode().label(),
                            fmt_signed_temp_1(obs_prog.sensor_temp_c),
                            obs_prog.sub_count,
                            obs_prog.stack_snr
                        ),
                        Optic::Camera { tube_kind: tk, .. } => format!(
                            "ZKO ZKI533 Cooled CMOS/IR · {} · {} · {} · {} subs · SNR {:.1} · WASD aim · Scroll/[ ] focus · Q exit",
                            short_name(tk),
                            obs_prog.mode().label(),
                            fmt_signed_temp_1(obs_prog.sensor_temp_c),
                            obs_prog.sub_count,
                            obs_prog.stack_snr
                        ),
                    }
                };
                let hint = if !cap_blocked && aim.controls_mount() {
                    format!("{hint} · - / = {}", pad.slew_rate().description())
                } else {
                    hint
                };
                page.set("hint", hint);
            }
            return;
        }
        self.hud.optic_hint_key = None;

        self.gear.draw_items(session, now, dt, scene, target, None);
        self.apply_prompt_memo(
            page,
            world,
            lights,
            &doors,
            &toys,
            &house_life,
            field_tools,
            target,
            if target.primary.is_none() && target.drop.is_some() {
                standing.and_then(|eye| items::visual_back_blocker(world, me, eye))
            } else {
                None
            },
            !menu_open,
        );
        if menu_open || !self.guided_assist || !house_life.is_seated() {
            self.set_note_memo(page, "", "");
        } else {
            self.set_note_memo(page, "Q · Stand up", "");
        }

        let lamp_label = match (field_tools.headlamp_owned, field_tools.headlamp_mode) {
            (true, tools::HEADLAMP_RED) => "Headlamp (red)",
            (true, tools::HEADLAMP_WHITE) => "Headlamp (white)",
            _ => "Headlamp",
        };
        let laser_label = if field_tools.laser_on { "Laser (on)" } else { "Laser" };
        let flash_label = if flashlight_on { "Flashlight (red)" } else { "Flashlight" };
        let compass_label = if compass_held { "Stow compass" } else { "Brass compass" };
        let crouch_label = if aim.is_crouched() { "Stand" } else { "Crouch" };
        let const_label = if self.constellations { "Constellations (on)" } else { "Constellations" };
        let carrying = target.drop.is_some();
        if carrying {
            self.set_corner_hints_memo(
                page,
                !menu_open,
                &[("Tab", "Field Guide"), ("L", lamp_label), ("F", flash_label), ("C", crouch_label)],
            );
        } else {
            let mut hints = [("", ""); 14];
            let mut n = 0usize;
            let mut push_hint = |k: &'static str, v: &'static str| {
                hints[n] = (k, v);
                n += 1;
            };
            push_hint("WASD", "Walk");
            push_hint("E / X", "Use / remove");
            push_hint("Tab", "Field Guide");
            push_hint("L", lamp_label);
            push_hint("F", flash_label);
            if house_life.binoculars_state().is_carried() {
                push_hint("B", "10×50 Binoculars");
            }
            if compass_owned {
                push_hint("K", compass_label);
            }
            push_hint("T", laser_label);
            push_hint("V", if self.watch_open { "Hide watch" } else { "Watch" });
            push_hint("C", crouch_label);
            push_hint("N", const_label);
            if optics.goto_plugged {
                push_hint("G", "GoTo pad");
            }
            self.set_corner_hints_memo(page, !menu_open, &hints[..n]);
        }
        page.set(
            "hint",
            "WASD walk · C crouch · RMB zoom · E use · X remove · Q drop · L lamp · F torch · K compass · T laser · G GoTo · V watch · Tab guide · N lines",
        );
    }
}

// HudMemo enables the readouts, but the page owns the inactivity timer
// and can wake between render ticks. Only animate opacity. In particular,
// never defer visibility:hidden until the outgoing fade has finished.
#[cfg(any(target_arch = "wasm32", test))]
fn configure_readouts(mut set_transition: impl FnMut(&str, &str)) {
    for id in ["note", "corner", "astro_cam", "obs-mini"] {
        set_transition(id, "opacity 180ms ease");
    }
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen(start)]
pub fn setup_readouts() {
    use wasm_bindgen::prelude::wasm_bindgen;

    #[wasm_bindgen]
    extern "C" {
        type Document;
        type Element;
        type CSSStyleDeclaration;
        #[wasm_bindgen(thread_local_v2, js_name = document)]
        static DOCUMENT: Option<Document>;
        #[wasm_bindgen(method, js_name = getElementById)]
        fn by_id(this: &Document, id: &str) -> Option<Element>;
        #[wasm_bindgen(method, getter)]
        fn style(this: &Element) -> CSSStyleDeclaration;
        #[wasm_bindgen(method, setter, js_name = transition)]
        fn set_transition(this: &CSSStyleDeclaration, value: &str);
    }

    // The render and helper workers load this same module without a DOM.
    DOCUMENT.with(|document| {
        if let Some(page) = document {
            configure_readouts(|id, transition| {
                if let Some(element) = page.by_id(id) {
                    element.style().set_transition(transition);
                }
            });
        }
    });
}

#[cfg(target_arch = "wasm32")]
das_client::play!(TelescopeView);

#[test]
fn opening_scene_counts_uploaded_packs_once_and_leaves_the_curtain_to_the_engine() {
    use std::io::Read;
    let mut bytes = Vec::new();
    flate2::read::GzDecoder::new(&include_bytes!("../assets/fasteners.pack")[..])
        .read_to_end(&mut bytes)
        .unwrap();
    let mut page = Page::interactive();
    let mut opening = OpeningScene { waiting: vec![Pack::default(), Pack::default()], total: 2 };
    let mut card = das_render::NoCard::default();
    for (index, part) in [(1, "0.5"), (0, "1")] {
        let pack = opening.waiting[index].clone();
        pack.more(&bytes).unwrap();
        assert!(pack.is_whole() && pack.has_waiting());
        opening.update(&mut page);
        assert!(page.news().values.is_empty());
        while pack.take_one(&mut card).unwrap() {}
        opening.update(&mut page);
        assert_eq!(page.value("scene_loaded"), part);
        assert_eq!(page.value("loading"), "");
        assert_eq!(page.news().values.len(), 2);
        opening.update(&mut page);
        assert!(page.news().values.is_empty());
    }
    assert!(opening.waiting.is_empty());
}

#[cfg(test)]
mod polar_calibration_tests {
    use super::*;
    use das_math::DVec3;
    use das_render::{Eye, MeshId, PuffKind, Scene};

    #[test]
    fn polar_scope_reticle_matches_rendered_polaris_within_subpixel_across_lst() {
        let mut next_mesh = 0u32;
        let mut load = |_: &das_render::Packed| {
            next_mesh += 1;
            MeshId::made(next_mesh)
        };
        let mut models = Models::finished(&mut load);
        let mut cat = catalogue::Catalogue::default();
        cat.load(&mut models);

        let viewport_h = 1050.0_f32;
        let tan_half_fov = tan(POLAR_SCOPE_FOV * 0.5);
        let tan_half_field = tan(POLAR_SCOPE_FIELD * 0.5);
        let svg_half_px = (viewport_h * 0.5) * (tan_half_field / tan_half_fov);

        let mut eq = EqSetup::on_patio();
        eq.level_x_deg = 0.0;
        eq.level_z_deg = 0.0;
        eq.polar_az_err_deg = 0.0;
        eq.polar_alt_err_deg = 0.0;
        assert!(eq.polar_error_deg() < 1e-4);

        let cam_turn = Quat::facing(eq.polar_axis(), Vec3::Y);

        // Sweep across 8 LST phases spanning a full 24-hour sidereal rotation
        // (preserving dark night sky brightness during daytime hours so Polaris stays visible).
        let dark_night = SkyState::epoch().night;
        for hour in [0.0_f64, 3.0, 6.0, 9.0, 12.0, 15.0, 18.0, 21.0] {
            let elapsed = hour * 3600.0;
            let mut sky = SkyState::at(elapsed, 0.0, 1.0);
            if hour > 9.0 {
                sky.night = dark_night;
            }
            let mut scene =
                Scene::empty(Eye { at: DVec3::ZERO, turn: cam_turn, field_of_view: POLAR_SCOPE_FOV });

            cat.draw_extended(
                &mut scene,
                Optic::Finder,
                &sky,
                elapsed,
                false,
                catalogue::SkyRenderParams::default(),
            );

            let polaris_puff = scene
                .puffs
                .iter()
                .filter(|p| p.kind == PuffKind::Point)
                .max_by(|a, b| a.glow.total_cmp(&b.glow))
                .expect("Polaris star puff must be rendered inside polar scope");

            let cx = polaris_puff.at.dot(cam_turn.right());
            let cy = polaris_puff.at.dot(cam_turn.up());
            let cz = polaris_puff.at.dot(cam_turn.forward());
            let star_css_x = (cx / (cz * tan_half_fov)) * (viewport_h * 0.5);
            let star_css_y = -(cy / (cz * tan_half_fov)) * (viewport_h * 0.5);

            let (tx, ty) = polar_scope_target_svg(&sky);
            let reticle_css_x = (tx / 100.0) * svg_half_px;
            let reticle_css_y = (ty / 100.0) * svg_half_px;

            let err_css_px = (star_css_x - reticle_css_x).hypot(star_css_y - reticle_css_y);
            assert!(
                err_css_px < 1.0,
                "Polaris reticle mismatch at +{hour:.0}h LST: star=({star_css_x:.2}, {star_css_y:.2}) vs reticle=({reticle_css_x:.2}, {reticle_css_y:.2}), err={err_css_px:.3} CSS px"
            );
        }
    }
}

#[cfg(test)]
mod wave16_art_direction_tests {
    use super::*;
    use das_math::DVec3;
    use das_render::{Eye, Scene};
    use telescope_shared::astro_cam::{SensorMode, SiteId};

    fn fresh_night_scene() -> Scene {
        let mut s = Scene::empty(Eye { at: DVec3::ZERO, turn: Quat::NONE, field_of_view: YARD_FOV });
        s.sky.above = Vec3::new(0.067, 0.115, 0.215);
        s.sky.horizon = Vec3::new(0.24, 0.28, 0.41);
        s.look.contrast = 1.07;
        s.look.even = 0.25;
        s.look.darkest = 0.032;
        s.look.glow = 0.045;
        s
    }

    #[test]
    fn night_sky_atmosphere_deepens_bortle_4_to_1_and_protects_interiors_and_twilight() {
        let mut new_moon = NightConfig::default();
        new_moon.set_moon_mode(MoonMode::NewMoon);

        // 1. Dark-adapted Bortle 4 backyard (lights off) deepens zenith well below milky slate.
        let sky_b4 = SkyState::at_site(0.0, 0.0, 1.0, new_moon, SiteId::BackyardPatio);
        let mut s_b4 = fresh_night_scene();
        apply_night_sky_atmosphere(&mut s_b4, &sky_b4, 0.0, 1.0, true, true);
        assert!(
            s_b4.sky.above.z < 0.09 && s_b4.sky.above.y < 0.04,
            "Bortle 4 dark zenith should be rich dark indigo: {:?}",
            s_b4.sky.above
        );
        // Bortle 4 preserves subtle warm urban horizon glow (R > G at horizon) for crisp silhouettes.
        assert!(
            s_b4.sky.horizon.x > s_b4.sky.horizon.y,
            "Bortle 4 horizon should retain subtle warm glow: {:?}",
            s_b4.sky.horizon
        );
        assert!(s_b4.look.contrast > 1.07 && s_b4.look.even < 0.25 && s_b4.look.darkest > 0.032);

        // 2. Bortle 1 High Desert Mesa deepens both zenith and horizon even further into obsidian.
        let sky_b1 = SkyState::at_site(0.0, 0.0, 1.0, new_moon, SiteId::HighDesertMesa);
        let mut s_b1 = fresh_night_scene();
        apply_night_sky_atmosphere(&mut s_b1, &sky_b1, 0.0, 1.0, true, true);
        assert!(
            s_b1.sky.above.z < s_b4.sky.above.z && s_b1.sky.horizon.length() < s_b4.sky.horizon.length(),
            "Bortle 1 must be deeper than Bortle 4: b1={:?}/{:?} vs b4={:?}/{:?}",
            s_b1.sky.above,
            s_b1.sky.horizon,
            s_b4.sky.above,
            s_b4.sky.horizon
        );

        // 3. Inside house or shed (`in_outdoor_zone == false`), interior look parameters stay untouched.
        let mut s_indoor = fresh_night_scene();
        apply_night_sky_atmosphere(&mut s_indoor, &sky_b4, 0.0, 1.0, false, true);
        assert_eq!(s_indoor.look.contrast, 1.07);
        assert_eq!(s_indoor.look.even, 0.25);
        assert_eq!(s_indoor.look.darkest, 0.032);

        // 4. Twilight / daytime (`sun.y > -0.05`) stays completely untouched.
        let mut sky_twilight = sky_b4;
        sky_twilight.sun = Vec3::new(0.0, 0.05, -0.998);
        let mut s_twilight = fresh_night_scene();
        apply_night_sky_atmosphere(&mut s_twilight, &sky_twilight, 0.0, 1.0, true, true);
        assert_eq!(s_twilight.sky.above, Vec3::new(0.067, 0.115, 0.215));
        assert_eq!(s_twilight.sky.horizon, Vec3::new(0.24, 0.28, 0.41));
    }

    #[test]
    fn minimal_observing_readout_formats_cleanly_across_optics_and_camera() {
        let aim = Aim::default();
        let mut obs = ObservatoryProgress::default();
        assert_eq!(
            format_obs_mini_readout(Optic::Plossl9, aim, FILTER_NONE, 0.2, 0.65, &obs),
            "133× · 9 mm Plössl"
        );
        assert_eq!(
            format_obs_mini_readout(Optic::Plossl, aim, FILTER_UHC, 3.0, 0.65, &obs),
            "37.5× · 32 mm Plössl · UHC · soft focus"
        );
        assert_eq!(
            format_obs_mini_readout(Optic::Binoculars, aim, FILTER_NONE, 0.0, 0.65, &obs),
            "10×50 Binoculars · 6.5°"
        );
        obs.sensor_mode = SensorMode::HAlpha.as_u8();
        obs.sub_count = 12;
        obs.total_exposure_s = 90;
        obs.sub_exposure_s = 15.0;
        obs.stack_snr = 14.2;
        obs.sensor_temp_c = -10.0;
        obs.stacking_active = true;
        let cam_mini = format_obs_mini_readout(
            Optic::Camera { tube_kind: PART_LARKSPUR_80, barlow: false },
            aim,
            FILTER_NONE,
            0.0,
            0.65,
            &obs,
        );
        assert!(
            cam_mini.contains("12 subs")
                && cam_mini.contains("90s total")
                && cam_mini.contains("15s")
                && cam_mini.contains("SNR 14.2")
                && cam_mini.contains("-10°C")
                && cam_mini.contains("stacking"),
            "unexpected cam_mini: {cam_mini}"
        );
    }

    #[test]
    fn quiet_readouts_never_share_a_transition_frame() {
        // During a crossfade both opacities can be nonzero. Test the
        // visibility gate in both directions, including an early wake.
        // Only descendants of the drawable HUD share its presentation surface.
        // A sibling (formerly the camera console) gets rasterized on each wake.
        let (_, hud) = include_str!("../page/page.html").split_once(r#"<div id="hud""#).unwrap();
        let (hud, _) = hud.split_once("\n</div>").unwrap();
        let mut transitions = std::collections::BTreeMap::new();
        configure_readouts(|id, transition| {
            assert!(hud.contains(&format!(r#"id="{id}""#)), "keep #{id} inside #hud");
            transitions.insert(id.to_owned(), transition.to_owned());
        });
        for (quiet, duration) in [(true, 850), (false, 180), (true, 90), (false, 180)] {
            for ms in 0..=duration {
                let visible = |id: &str| {
                    let incoming = (id == "obs-mini") == quiet;
                    // CSS keeps outgoing visibility until the end of the fade
                    // unless the inline transition excludes that property.
                    let transition = transitions.get(id).map_or("all", String::as_str);
                    let delayed = transition
                        .split(',')
                        .any(|t| matches!(t.split_whitespace().next(), Some("visibility" | "all")));
                    incoming || (delayed && ms < if quiet { 850 } else { 180 })
                };
                for id in ["note", "corner", "astro_cam"] {
                    assert_ne!(visible(id), visible("obs-mini"), "{id} at {ms} ms, quiet={quiet}");
                }
            }
        }
    }

    #[test]
    fn quiet_finder_and_collimation_warnings_stay_visible_until_aligned() {
        let mut optics = RigOptics::default();
        let finder_aim = Aim { view: 1, ..Aim::default() };
        assert!(!optics.is_finder_aligned(), "fresh RigOptics finder starts 45' off-axis");

        let warn_850 = format_obs_mini_warning(Optic::Finder, finder_aim, PART_BIG_TUB_8, &optics);
        assert!(
            warn_850.contains("45′ off") && warn_850.contains("align"),
            "8x50 quiet readout must retain 45' alignment warning, got: {warn_850}"
        );
        let warn_rd = format_obs_mini_warning(Optic::RedDot, finder_aim, PART_BIG_TUB_8, &optics);
        assert!(
            warn_rd.contains("45′ off") && warn_rd.contains("align"),
            "Red-Dot quiet readout must retain 45' alignment warning, got: {warn_rd}"
        );

        // Once aligned within tolerance (< 4'), the warning disappears cleanly.
        optics.finder_x_rad = 0.0;
        optics.finder_y_rad = 0.0;
        assert!(optics.is_finder_aligned());
        assert_eq!(format_obs_mini_warning(Optic::Finder, finder_aim, PART_BIG_TUB_8, &optics), "");
        assert_eq!(format_obs_mini_warning(Optic::RedDot, finder_aim, PART_BIG_TUB_8, &optics), "");

        // Knocked Newtonian collimation also stays visible in quiet eyepiece mode until re-collimated.
        let ep_aim = Aim { view: 2, ..Aim::default() };
        assert_eq!(format_obs_mini_warning(Optic::Plossl, ep_aim, PART_BIG_TUB_8, &optics), "");
        optics.knock_collimation(7, 1.0);
        let collim_warn = format_obs_mini_warning(Optic::Plossl, ep_aim, PART_BIG_TUB_8, &optics);
        assert!(
            collim_warn.contains("collimation") && collim_warn.contains("off"),
            "miscollimated Big Tub 8 must retain quiet warning, got: {collim_warn}"
        );
    }
}

#[cfg(test)]
mod wave20c_zero_formatting_and_input_latch_tests {
    use super::*;
    use das_client::Keys;

    #[test]
    fn negative_zero_is_mathematically_impossible_including_critic_26_dec_slides() {
        // 1. Critic #26 exact Windows Chrome reproduction #1:
        //    Solestron Meridian 8″ with TeleVew 90° diagonal only at DEC slide -0.002344598 m.
        let mut opt_meridian = RigOptics { dec_slide_m: -0.002_344_598, ..RigOptics::default() };
        let mer_dec_nm =
            opt_meridian.dec_torque_nm_full(PART_MERIDIAN_8, false, false, false, false, true, false);
        let mer_str = fmt_torque_nm(mer_dec_nm);
        let mer_cm = fmt_signed_cm(opt_meridian.dec_slide_m);
        assert!(
            !mer_str.contains("-0.00"),
            "Meridian diagonal at -0.002344598 m (raw={mer_dec_nm}) must never show -0.00: {mer_str}"
        );
        assert!(!mer_cm.contains("-0.0"), "Meridian DEC slide cm must never show -0.0: {mer_cm}");

        // 2. Critic #26 exact Windows Chrome reproduction #2:
        //    Wilson Optics Larkspur 80 with 8×50 finder only at DEC slide -0.0018776326 m.
        opt_meridian.dec_slide_m = -0.001_877_632_6;
        let lark_dec_nm =
            opt_meridian.dec_torque_nm_full(PART_LARKSPUR_80, true, false, false, false, false, false);
        let lark_str = fmt_torque_nm(lark_dec_nm);
        let lark_cm = fmt_signed_cm(opt_meridian.dec_slide_m);
        assert!(
            !lark_str.contains("-0.00"),
            "Larkspur finder at -0.0018776326 m (raw={lark_dec_nm}) must never show -0.00: {lark_str}"
        );
        assert!(!lark_cm.contains("-0.0"), "Larkspur DEC slide cm must never show -0.0: {lark_cm}");

        // 3. Explicit edge values around -0.005, -0.00499, -0.0001, -0.0, and dense sweep.
        for v in
            [-0.0_f32, 0.0, -1e-7, -0.0001, -0.0049, -0.00499, -0.004_999_9, -0.005, 0.00499, 0.005, f32::NAN]
        {
            assert_eq!(fmt_torque_nm(v), "0.00 N·m", "expected 0.00 N·m for {v}");
        }
        assert_eq!(fmt_torque_nm(-0.005_001), "-0.01 N·m");
        assert_eq!(fmt_torque_nm(0.005_001), "+0.01 N·m");

        // Dense sweep across [-0.02, +0.02] in 0.00002 steps: -0.00 / -0.0 / -0° must NEVER appear.
        for i in -1000..=1000 {
            let v = (i as f32) * 0.000_02;
            let nm = fmt_torque_nm(v);
            assert!(!nm.contains("-0.00"), "fmt_torque_nm({v}) produced {nm}");
            let cm = fmt_signed_cm(v);
            assert!(!cm.contains("-0.0"), "fmt_signed_cm({v}) produced {cm}");
            let deg1 = fmt_signed_deg_1(v * 5.0);
            assert!(!deg1.contains("-0.0"), "fmt_signed_deg_1({}) produced {deg1}", v * 5.0);
            let deg2 = fmt_deg_2(v);
            assert!(!deg2.contains("-0.00"), "fmt_deg_2({v}) produced {deg2}");
            let t1 = fmt_signed_temp_1(v * 5.0);
            assert!(!t1.contains("-0.0"), "fmt_signed_temp_1({}) produced {t1}", v * 5.0);
            let t0 = fmt_signed_temp_0(v * 40.0);
            assert!(!t0.starts_with("-0°"), "fmt_signed_temp_0({}) produced {t0}", v * 40.0);
        }
    }

    #[test]
    fn short_1_frame_key_pulses_survive_multiple_look_frames_before_control_and_rapid_retaps_retrigger() {
        let mut world = World::new();
        let me = world.spawn((Aim::default(),));
        let mut ft = FieldTools::default();
        telescope_shared::set_tools_compass_owned(&mut ft, true);
        world.spawn((ft,));

        let mut view = TelescopeView::default();
        view.set_title_open(false);
        let keys = Keys::new(TelescopeView::actions()).expect("valid actions");
        let mut controls = Controls { locked: true, aspect: 1.6, keys, ..Controls::default() };

        // 1. 1-frame KeyE + KeyQ + KeyR + KeyK pulse (keydown + keyup in the same render frame!),
        //    followed by 4 render frames (`look()`) with `struck` AND `pressed` cleared before `control()`.
        for code in ["KeyE", "KeyQ", "KeyR", "KeyK"] {
            controls.push(code, 1.0);
            controls.push(code, 0.0);
        }
        view.look(&controls, &world, me);
        controls.struck.clear();
        controls.pressed.clear();

        for _ in 0..4 {
            view.look(&controls, &world, me);
            controls.struck.clear();
            controls.pressed.clear();
        }

        let input1 = view.control(&controls, &world, me);
        assert_ne!(input1.buttons & USE, 0, "1-frame KeyE pulse must be preserved until control()");
        assert_ne!(input1.buttons & LEAVE, 0, "1-frame KeyQ pulse must be preserved until control()");
        assert_ne!(input1.buttons & CLUTCH, 0, "1-frame KeyR pulse must be preserved until control()");
        assert_eq!(
            GuideCommand::from_packed(input1.command),
            GuideCommand::ToggleCompass,
            "1-frame KeyK pulse must queue ToggleCompass command cleanly"
        );

        // 2. Rapid back-to-back KeyE tap BEFORE the next server tick (while `last_sent_buttons` still has USE!):
        //    Must emit a 1-tick `0` gap on tick 2 and deliver the rising edge `USE` on tick 3 so server's
        //    `input.buttons & !aim.held` NEVER drops the second tap!
        controls.push("KeyE", 1.0);
        controls.push("KeyE", 0.0);
        view.look(&controls, &world, me);
        controls.struck.clear();
        controls.pressed.clear();

        let input2 = view.control(&controls, &world, me);
        assert_eq!(input2.buttons & USE, 0, "rapid second KeyE tap must emit 1-tick 0 reset gap first");
        let input3 = view.control(&controls, &world, me);
        assert_ne!(input3.buttons & USE, 0, "rapid second KeyE tap must deliver rising edge on next tick");

        // Next idle tick clears back to 0 (no stuck button!).
        let input4 = view.control(&controls, &world, me);
        assert_eq!(input4.buttons & USE, 0, "latched KeyE bit must clear once delivered");

        // 3. Held KeyR (`CLUTCH` for R+WASD finder/collimation) stays continuously high across ticks.
        controls.push("KeyR", 1.0);
        view.look(&controls, &world, me);
        controls.struck.clear();
        let hold1 = view.control(&controls, &world, me);
        controls.pressed.clear();
        view.look(&controls, &world, me);
        controls.struck.clear();
        let hold2 = view.control(&controls, &world, me);
        assert_ne!(hold1.buttons & CLUTCH, 0);
        assert_ne!(hold2.buttons & CLUTCH, 0);
    }
}

#[cfg(test)]
mod wave25c_diagnostics_and_catalog_sync_tests {
    use super::*;

    #[test]
    fn f9_profiler_records_raw_unclamped_frame_times_over_250ms() {
        let mut view = TelescopeView::default();
        // Feed steady 16.67 ms frames followed by a 265.0 ms hitch (above the old 250 ms clamp).
        for _ in 0..20 {
            view.record_frame_ms(16.67);
        }
        view.record_frame_ms(265.0);
        let (_fps, p50_ms, _p95_ms, max_ms) = view.frame_time_stats();
        assert!((p50_ms - 16.67).abs() < 0.1, "p50 should remain ~16.7 ms, got {p50_ms:.2}");
        assert!(
            (max_ms - 265.0).abs() < 0.05,
            "F9 profiler must record raw unclamped frame time 265.0 ms (not clamped to 250 ms), got {max_ms:.2} ms"
        );
        // Also verify `show()` path unclamps raw_dt while keeping physics dt <= 0.1 s.
        let mut session = Session::<Telescope>::new();
        session.me =
            session.world.spawn((Spot::default(), Walker::default(), Legs::default(), Aim::default()));
        session.world.spawn((HouseLights::default(),));
        let mut scene =
            Scene::empty(das_render::Eye { at: Vec3::Y.wide(), turn: Quat::NONE, field_of_view: YARD_FOV });
        let mut page = Page::default();
        view.audio.start(&mut page).unwrap();
        view.set_title_open(false);
        view.show(&session, 1.000, &mut scene, &mut page);
        view.show(&session, 1.265, &mut scene, &mut page);
        let (_, _, _, max_after_show) = view.frame_time_stats();
        assert!(
            (max_after_show - 265.0).abs() < 0.5,
            "show() must feed raw 265.0 ms interval into frame_ms_ring unclamped, got {max_after_show:.2} ms"
        );
    }

    #[test]
    fn trapezium_vs_m42_disambiguation_and_catalog_sync_68_of_68() {
        let sky = SkyState::at(0.0, 0.0, 1.0);
        let (m42_idx, m42_spec) = guide::find_any_target("M42").expect("M42 in catalog");
        let (trap_idx, trap_spec) = guide::find_any_target("Trapezium").expect("Trapezium in catalog");
        let m42_dir = guide::target_direction(m42_spec, &sky);
        let trap_dir = guide::target_direction(trap_spec, &sky);

        // 1. When preferred_idx is set (from debug jump or guide selection), BOTH M42 and Trapezium
        //    resolve cleanly at BOTH low power (37.5×) and high power (133.3×).
        for power in [37.5_f32, 133.3_f32] {
            let (got_trap, _, spec_trap) =
                pick_crosshair_target(trap_dir, &sky, power, Some(trap_idx)).expect("hit");
            assert_eq!(got_trap, trap_idx);
            assert_eq!(spec_trap.id, "Trapezium");

            let (got_m42, _, spec_m42) =
                pick_crosshair_target(m42_dir, &sky, power, Some(m42_idx)).expect("hit");
            assert_eq!(got_m42, m42_idx);
            assert_eq!(spec_m42.id, "M42");
        }

        // 2. Without preferred_idx (manual slew onto M42/Trapezium), high power (>= 100×) prefers
        //    the narrower nested Trapezium quartet, while low power (< 100×) reports M42.
        let (_, _, high_spec) = pick_crosshair_target(trap_dir, &sky, 133.3, None).expect("hit");
        assert_eq!(high_spec.id, "Trapezium", "manual aim at >= 100× should identify Trapezium");
        let (_, _, low_spec) = pick_crosshair_target(m42_dir, &sky, 37.5, None).expect("hit");
        assert_eq!(low_spec.id, "M42", "manual aim at < 100× should identify M42");

        // 3. All 68/68 catalog targets resolve cleanly when jumped to.
        assert_eq!(guide::debug_target_count(), 68);
        for idx in 0..guide::debug_target_count() {
            let spec = guide::debug_target(idx).expect("target in bounds");
            let dir = guide::target_direction(spec, &sky);
            let (got_idx, sep_arcmin, got_spec) =
                pick_crosshair_target(dir, &sky, 133.3, Some(idx)).expect("target match");
            assert_eq!(got_idx, idx, "68/68 jump mismatch for {}", spec.id);
            assert_eq!(got_spec.id, spec.id);
            assert!(sep_arcmin < 0.05, "{} sep={sep_arcmin:.3}'", spec.id);
        }

        // 4. Verify the 3 synced catalog entries match Astra 25A (catalogue.rs) exactly.
        let (_, castor) = guide::find_any_target("Castor").expect("Castor");
        assert!(castor.subtitle.contains("5.5″"), "Castor subtitle: {}", castor.subtitle);
        assert_eq!(castor.size_text, "5.5″ sep");
        assert!(castor.see.contains("5.5″"), "Castor notes: {}", castor.see);

        let (_, almach) = guide::find_any_target("Almach").expect("Almach");
        assert!(almach.subtitle.contains("9.4″"), "Almach subtitle: {}", almach.subtitle);
        assert_eq!(almach.size_text, "9.4″ sep");
        assert!(almach.see.contains("9.4″"), "Almach notes: {}", almach.see);

        let (_, ngc869) = guide::find_any_target("NGC869").expect("NGC869");
        assert!((ngc869.ra_deg - 34.75).abs() < 1e-4, "NGC 869 RA must be 34.75°, got {}", ngc869.ra_deg);
        assert!((ngc869.dec_deg - 57.13).abs() < 1e-4, "NGC 869 Dec must be +57.13°, got {}", ngc869.dec_deg);
    }
}

#[cfg(test)]
mod neon26d_hud_memoization_tests {
    use super::*;

    #[test]
    fn hud_memoization_zero_churn_steady_state_and_instant_state_updates() {
        let mut view = TelescopeView::default();
        view.set_title_open(false);
        let mut session = Session::<Telescope>::new();
        session.me =
            session.world.spawn((Spot::default(), Walker::default(), Legs::default(), Aim::default()));
        session.world.spawn((HouseLights::default(),));
        let mut scene =
            Scene::empty(das_render::Eye { at: Vec3::Y.wide(), turn: Quat::NONE, field_of_view: YARD_FOV });
        let mut page = Page::default();
        view.audio.start(&mut page).unwrap();

        // Warm frame 0 in VIEW_WALK: populates initial prompt/corner_hints/debug JSON.
        view.show(&session, 1.000, &mut scene, &mut page);
        assert!(!page.value("debug_telemetry_json").is_empty());
        assert!(page.value("corner_hints").contains("Tab\tField Guide"));
        let warm_json = page.value("debug_telemetry_json").to_owned();
        let warm_prompt_key = view.hud.prompt_key;
        let warm_corner_len = view.hud.corner_hints.len();
        assert!(warm_prompt_key.is_some());
        assert!(warm_corner_len >= 6);

        // Steady frames over 0.4s (< 1.0s closed telemetry cadence): ZERO HUD churn!
        for i in 1..=24 {
            let now = 1.000 + f64::from(i) * (1.0 / 60.0);
            view.show(&session, now, &mut scene, &mut page);
            assert_eq!(view.hud.prompt_key, warm_prompt_key);
            assert_eq!(
                page.value("debug_telemetry_json"),
                warm_json,
                "closed debug_telemetry_json must not churn within 1.0s steady state"
            );
        }

        // Open F9: frame 0 shows debug_hud & populates scalars immediately; frame 1 populates 68-row dbg_targets.
        view.debug_open = true;
        view.show(&session, 2.000, &mut scene, &mut page);
        assert_eq!(page.value("debug_hud"), "1");
        assert!(page.value("debug_telemetry_json").starts_with("{\"open\":true,"));
        assert!(!page.value("dbg_fps").is_empty());
        assert!(view.hud.dbg_deferred_targets, "68-row dbg_targets should stagger 1 frame after F9 open");

        view.show(&session, 2.016, &mut scene, &mut page);
        assert!(!view.hud.dbg_deferred_targets);
        let dbg_targets_key = view.hud.dbg_targets_key;
        assert!(dbg_targets_key.is_some());
        assert!(!page.value("dbg_targets").is_empty());

        // Steady frames while F9 stays open: dbg_targets key remains cached and UI waits for 1.0s cadence.
        let last_ui = view.hud.dbg_last_ui_now;
        for i in 2..=20 {
            view.show(&session, 2.000 + f64::from(i) * 0.016, &mut scene, &mut page);
            assert_eq!(view.hud.dbg_targets_key, dbg_targets_key);
            assert_eq!(
                view.hud.dbg_last_ui_now, last_ui,
                "F9 scalars must throttle to 1 Hz on steady frames"
            );
        }
        view.show(&session, 3.050, &mut scene, &mut page);
        assert!(view.hud.dbg_last_ui_now >= 3.049, "F9 scalars must refresh cleanly after 1.0s");

        // Closing and reopening F9 within the same 2-sky-min bucket reuses cached dbg_targets without deferring.
        view.debug_open = false;
        view.show(&session, 3.100, &mut scene, &mut page);
        assert_eq!(page.value("debug_hud"), "");
        view.debug_open = true;
        view.show(&session, 3.116, &mut scene, &mut page);
        assert!(
            !view.hud.dbg_deferred_targets,
            "reopening F9 with cached dbg_targets_key must not rebuild 68 rows"
        );

        // Open Field Guide (Tab): frame 0 populates Sky tab + left page without hidden workshop/club tabs;
        // frame 1 staggers Gear & Nights scalars cleanly.
        view.debug_open = false;
        view.guide_open = true;
        view.guide_tab = GuideTab::Sky;
        view.show(&session, 4.000, &mut scene, &mut page);
        assert_eq!(page.value("guide"), "1");
        assert!(!page.value("targets").is_empty());
        assert!(view.hud.guide_workshop_key.is_none(), "hidden Workshop tab must not populate on Sky open");
        assert!(view.hud.guide_club_key.is_none(), "hidden Club tab must not populate on Sky open");
        assert!(view.hud.guide_deferred_tabs);

        view.show(&session, 4.016, &mut scene, &mut page);
        assert!(!view.hud.guide_deferred_tabs);
        assert!(view.hud.guide_gear_key.is_some());
        assert!(view.hud.guide_nights_key.is_some());
    }
}
