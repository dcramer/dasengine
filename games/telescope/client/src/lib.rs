//! Telescope Simulator. Walk-in house, light-pollution & dark-adaptation loop,
//! free-form physical gear simulator, and optical eyepiece + focuser views.
mod audio;
mod catalogue;
mod foliage;
mod gear;
mod grips;
mod house_props;
mod yard;

use das_client::{Action, Camera, Controls, Models, Page, Session, View};
use das_entity::{Entity, World};
use das_math::{Quat, Vec3, atan2, exp, powf, tan};
use das_movement::{Legs, Walker, eyes, eyes_after};
use das_physics::{Space, What, layer};
use das_place::Spot;
use das_render::{Light, Pack, Puff, PuffKind, Scene, named};
use std::collections::VecDeque;
use std::f32::consts::TAU;
use telescope_shared::{
    Aim, BEARING, CLUTCH, CROUCH, CROUCH_EYES, CROUCH_TRANSITION_S, FINE, GUIDE, GuideCommand, HEADLAMP,
    Input, LASER, LEAVE, Observing, REMOVE, STAND_EYES, TargetInfo, Telescope, USE, VIEW_EQ_BALANCE,
    VIEW_EQ_LEVEL, VIEW_EQ_POLAR, VIEW_GRAB, WIDE, WorldTarget,
    eq_sim::EqSetup,
    guide,
    house_state::{
        DOORS as HOUSE_DOORS, HouseDoors, HouseLights, HouseToys, SHED_SWITCH_INDEX, SHED_WHITE, SWITCHES,
        TOY_COUNT,
    },
    inspect_target_from_eye,
    items::{
        self, GearItem, ItemAction, PART_BAHTINOV, PART_BARLOW_2X, PART_BIG_TUB_8, PART_COUNT, PART_CW5,
        PART_DOB_BASE, PART_EQ_HEAD, PART_EYEPIECE_9, PART_EYEPIECE_32, PART_FINDER_850, PART_LARKSPUR_80,
        PART_TRIPOD, STATE_CARRIED, STATE_FITTED, STATE_HOME, STATE_LOOSE,
    },
    sky::{self, DEG, Optic, SkyState},
    tools::{self, FieldTools},
};

const YARD_FOV: f32 = 1.0;
const INSPECT_ZOOM_FOV: f32 = 0.46;
const POLAR_SCOPE_FIELD: f32 = 6.0 * DEG;
const POLAR_SCOPE_FOV: f32 = 7.2 * DEG;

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
    Action { name: "headlamp", says: "Headlamp (red / white / off)", keys: &["KeyL"] },
    Action { name: "laser", says: "Green laser pointer", keys: &["KeyT"] },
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
    logged_mask: u64,
}

#[derive(Default)]
pub struct TelescopeView {
    left: f32,
    up: f32,
    focus: f32,
    catalogue: catalogue::Catalogue,
    foliage: foliage::Foliage,
    yard: yard::Yard,
    house_props: house_props::HouseProps,
    gear: gear::Gear,
    audio: audio::Soundscape,
    constellations: bool,
    guide_open: bool,
    watch_open: bool,
    commands: VecDeque<GuideCommand>,
    toast_text: String,
    toast_timer: f32,
    before: f64,
    last_focus_sound: f64,
    crouch_t: f32,
    grab_t: f32,
    zoom_t: f32,
    zoom_held: bool,
    doors_smooth: Option<[f32; 7]>,
    previous: Option<PreviousAudio>,
}

impl TelescopeView {
    pub fn gear_pack(&self) -> Pack {
        self.gear.pack()
    }

    pub fn eq_gear_pack(&self) -> Pack {
        self.gear.eq_pack()
    }

    fn eye_height(&self) -> f32 {
        STAND_EYES + (CROUCH_EYES - STAND_EYES) * self.crouch_t
    }

    fn yard_fov(&self) -> f32 {
        YARD_FOV + (INSPECT_ZOOM_FOV - YARD_FOV) * self.zoom_t
    }
}

fn short_name(kind: u32) -> &'static str {
    match kind {
        PART_DOB_BASE => "Dobsonian rocker base",
        PART_BIG_TUB_8 => "Big Tub 8",
        PART_FINDER_850 => "8×50 finder",
        PART_EYEPIECE_32 => "32 mm eyepiece",
        PART_EYEPIECE_9 => "9 mm eyepiece",
        PART_BARLOW_2X => "2× Barlow lens",
        PART_BAHTINOV => "Bahtinov focus mask",
        PART_TRIPOD => "Steel tripod",
        PART_EQ_HEAD => "Equatorial mount head",
        PART_CW5 => "5 kg counterweight",
        PART_LARKSPUR_80 => "Larkspur 80",
        _ => "equipment",
    }
}

fn fit_verb(kind: u32) -> &'static str {
    match kind {
        PART_BIG_TUB_8 | PART_EQ_HEAD | PART_LARKSPUR_80 => "fit",
        PART_FINDER_850 | PART_BAHTINOV | PART_CW5 => "attach",
        _ => "insert",
    }
}

fn remove_phrase(kind: u32) -> String {
    match kind {
        PART_BIG_TUB_8 => "X lift Big Tub 8 off base".to_owned(),
        PART_FINDER_850 => "X take off 8×50 finder".to_owned(),
        PART_EYEPIECE_32 => "X take out 32 mm eyepiece".to_owned(),
        PART_EYEPIECE_9 => "X take out 9 mm eyepiece".to_owned(),
        PART_BARLOW_2X => "X take out 2× Barlow lens".to_owned(),
        PART_BAHTINOV => "X take off Bahtinov focus mask".to_owned(),
        PART_TRIPOD => "X pick up tripod".to_owned(),
        PART_EQ_HEAD => "X take off EQ head".to_owned(),
        PART_CW5 => "X take off 5 kg counterweight".to_owned(),
        PART_LARKSPUR_80 => "X lift Larkspur 80 off mount".to_owned(),
        _ => format!("X pick up {}", short_name(kind)),
    }
}

fn format_prompt(
    world: &World,
    lights: HouseLights,
    doors: &HouseDoors,
    toys: &HouseToys,
    tools: FieldTools,
    target: TargetInfo,
) -> String {
    let kind_of = |e: Entity| world.get::<GearItem>(e).map_or(PART_DOB_BASE, |g| g.kind);

    if let Some(primary) = target.primary {
        match primary {
            WorldTarget::Switch(idx) => {
                if idx == SHED_SWITCH_INDEX {
                    return match lights.shed_mode {
                        2 => "E switch shed light to red".to_owned(),
                        1 => "E turn shed light off".to_owned(),
                        _ => "E turn shed light on".to_owned(),
                    };
                }
                if let Some(sw) = SWITCHES.get(idx as usize) {
                    let verb = if lights.is_on(sw.bit) { "turn off" } else { "turn on" };
                    return format!("E {verb} {}", sw.label);
                }
            }
            WorldTarget::Door(idx) => {
                if let Some(door) = HOUSE_DOORS.get(idx) {
                    let verb = if doors.is_target_open(idx) { "close" } else { "open" };
                    return format!("E {verb} {}", door.name);
                }
            }
            WorldTarget::Toy(idx) => {
                let text = match idx {
                    0 => {
                        if toys.vinyl_playing {
                            "E stop the record"
                        } else {
                            "E play the record"
                        }
                    }
                    1 => "E ring the bell",
                    2 => "E jingle the keys",
                    3 => "E grind the coffee mill",
                    4 => "E wind the kitchen timer",
                    5 => {
                        if toys.tin_open {
                            "E close the biscuit tin"
                        } else {
                            "E open the biscuit tin"
                        }
                    }
                    _ => "E trigger the cuckoo clock",
                };
                return text.to_owned();
            }
            WorldTarget::Headlamp => {
                return if tools.headlamp_owned {
                    "E hang headlamp back up".to_owned()
                } else {
                    "E take headlamp".to_owned()
                };
            }
            WorldTarget::Item(action) => match action {
                ItemAction::PickUp(e) => {
                    return format!("E pick up {}", short_name(kind_of(e)));
                }
                ItemAction::PutHome(e) => {
                    return format!("E put {} back · Q drop", short_name(kind_of(e)));
                }
                ItemAction::PlaceBase { item, .. } => {
                    return format!("E set down {} · Q drop", short_name(kind_of(item)));
                }
                ItemAction::Fit { item, .. } => {
                    let kind = kind_of(item);
                    return format!("E {} {} · Q drop", fit_verb(kind), short_name(kind));
                }
                ItemAction::GrabTube(_) => {
                    if let Some(ItemAction::Remove(sub)) = target.secondary {
                        return format!("E grab & aim telescope · {}", remove_phrase(kind_of(sub)));
                    }
                    return "E grab & aim telescope".to_owned();
                }
                ItemAction::LevelTripod(_) => {
                    if let Some(ItemAction::Remove(sub)) = target.secondary {
                        return format!("E level tripod · {}", remove_phrase(kind_of(sub)));
                    }
                    return "E level tripod".to_owned();
                }
                ItemAction::BalanceEq(_) => {
                    if let Some(ItemAction::Remove(sub)) = target.secondary {
                        return format!("E slide counterweight (balance) · {}", remove_phrase(kind_of(sub)));
                    }
                    return "E slide counterweight (balance)".to_owned();
                }
                ItemAction::PolarAlign(_) => {
                    if let Some(ItemAction::Remove(sub)) = target.secondary {
                        return format!("E polar scope / clutches · {}", remove_phrase(kind_of(sub)));
                    }
                    return "E polar scope / clutches".to_owned();
                }
                ItemAction::Observe(_) => {
                    if let Some(ItemAction::Remove(sub)) = target.secondary {
                        let sub_kind = kind_of(sub);
                        let verb = if items::is_eyepiece(sub_kind) || sub_kind == PART_BARLOW_2X {
                            "E look through eyepiece"
                        } else if sub_kind == PART_FINDER_850 {
                            "E look through 8×50 finder"
                        } else {
                            "E look through telescope"
                        };
                        return format!("{verb} · {}", remove_phrase(sub_kind));
                    }
                    return "E look through telescope".to_owned();
                }
                ItemAction::ToggleCap(tube) => {
                    return if items::tube_cap_on(world, tube) {
                        "E take off dust cap".to_owned()
                    } else {
                        "E put on dust cap".to_owned()
                    };
                }
                ItemAction::Remove(e) => return remove_phrase(kind_of(e)),
                ItemAction::Drop(e) => return format!("Q drop {}", short_name(kind_of(e))),
            },
        }
    }

    if let Some(ItemAction::Remove(sub)) = target.secondary {
        return remove_phrase(kind_of(sub));
    }
    if let Some(ItemAction::Drop(held)) = target.drop {
        return format!("Q drop {}", short_name(kind_of(held)));
    }
    String::new()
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
            if tube_gear.kind == PART_LARKSPUR_80
                && !tube_gear.parent.is_none()
                && let Some(head_gear) = world.get::<GearItem>(tube_gear.parent)
                && !head_gear.parent.is_none()
                && let Some(tripod_spot) = world.get::<Spot>(head_gear.parent)
            {
                let eq = items::eq_setup(world);
                let eq_tilt = eq.map_or(Quat::NONE, |e| {
                    (Quat::around(Vec3::X, e.level_x_deg * DEG) * Quat::around(Vec3::Z, e.level_z_deg * DEG))
                        .normalized()
                });
                let eq_polar_az = eq.map_or(Quat::NONE, |e| Quat::around(Vec3::Y, -e.polar_az_err_deg * DEG));
                let eq_ra_rot = eq.map_or(Quat::NONE, |e| Quat::around(items::eq_ra_axis(), e.ra_angle_rad));
                let head_at = tripod_spot.at.narrow() + eq_tilt.turn(Vec3::Y * items::TRIPOD_TOP_HEIGHT);
                let head_turn = (eq_tilt * eq_polar_az).normalized();
                let saddle_local =
                    items::eq_cross() + eq_ra_rot.turn(items::eq_saddle_offset() - items::eq_cross());
                return head_at + head_turn.turn(saddle_local);
            }
        }
        if let Some(spot) = world.get::<Spot>(tube_e) {
            return spot.at.narrow();
        }
    }
    BEARING
}

/// Clamp a camera or forehead light offset against solid world geometry so it never clips through a wall.
fn clamp_offset_against_solids(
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
    let back_dist = 0.85 + 0.40 * high_t;
    let side_offset = 0.36;
    let eye_y = (tube_pos.y + 0.35 - 0.18 * high_t).max(ground_y + 1.05);

    let raw_cam = tube_pos - horiz_fwd * back_dist + horiz_right * side_offset;
    let desired_cam = Vec3::new(raw_cam.x, eye_y, raw_cam.z);
    let anchor = tube_pos + Vec3::Y * 0.18;
    let what = What::layers(layer::SOLID).without(items::LAYER_GEAR).but(me);
    let cam_pos =
        anchor + clamp_offset_against_solids(world, place, anchor, desired_cam - anchor, 0.18, what);

    let tip_len = if aim.is_larkspur() { 0.35 } else { 0.58 };
    let tip_pos = tube_pos + tube_dir * tip_len;
    let look_vec = (tube_pos + tube_dir * 2.5) - cam_pos;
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

impl View for TelescopeView {
    type Game = Telescope;

    fn actions() -> &'static [Action] {
        ACTIONS
    }

    fn start(&mut self, models: &mut Models, page: &mut Page) -> Result<(), String> {
        self.catalogue.load(models);
        self.foliage.load(models);
        self.yard.load(models);
        self.house_props.load(models);
        self.gear.load(models);
        self.audio.start(page)
    }

    fn look(&mut self, controls: &Controls, world: &World, me: Entity) {
        let view = world.get_or_default::<Aim>(me).view;
        let field_tools = world
            .only::<FieldTools>()
            .and_then(|root| world.get::<FieldTools>(root))
            .copied()
            .unwrap_or_default();

        if controls.struck.contains("guide") {
            self.guide_open = !self.guide_open;
            self.commands.push_back(GuideCommand::SetGuideOpen(self.guide_open));
        }
        if controls.struck.contains("Escape") && self.guide_open {
            self.guide_open = false;
            self.commands.push_back(GuideCommand::SetGuideOpen(false));
        }

        for asked in &controls.asked {
            match asked.as_str() {
                "close" => {
                    if self.guide_open {
                        self.guide_open = false;
                        self.commands.push_back(GuideCommand::SetGuideOpen(false));
                    }
                }
                "laser" => {
                    self.commands.push_back(GuideCommand::EnableLaser);
                    if self.guide_open {
                        self.guide_open = false;
                        self.commands.push_back(GuideCommand::SetGuideOpen(false));
                    }
                }
                "clear-target" => {
                    self.commands.push_back(GuideCommand::ClearTarget);
                }
                _ => {
                    if let Some((verb, arg)) = asked.split_once(' ') {
                        match verb {
                            "target" => {
                                if let Ok(idx) = arg.parse::<usize>()
                                    && idx < guide::TARGETS.len()
                                {
                                    self.commands.push_back(GuideCommand::SelectTarget(idx));
                                }
                            }
                            "wait" => {
                                if let Ok(mins) = arg.parse::<u32>()
                                    && mins > 0
                                {
                                    self.commands.push_back(GuideCommand::WaitMinutes(mins.min(900)));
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
            return;
        }

        if controls.struck.contains("chart") {
            self.constellations = !self.constellations;
        }
        if controls.struck.contains("wide") && view == 0 {
            self.watch_open = !self.watch_open;
        }
        if controls.struck.contains("headlamp")
            && matches!(view, 0 | VIEW_GRAB | VIEW_EQ_LEVEL | VIEW_EQ_BALANCE)
            && !field_tools.headlamp_owned
        {
            self.toast_text = "Pick up the headlamp from the shed hook first".to_owned();
            self.toast_timer = 2.5;
        }

        self.zoom_held = view == 0 && controls.is_down("zoom");
        let gain = if view == 0 {
            self.yard_fov() / YARD_FOV
        } else if controls.is_down("fine") {
            0.16
        } else {
            1.0
        };
        self.left += controls.turn().0 * gain;
        self.up += controls.turn().1 * gain;
        if (view == 2 || view == VIEW_EQ_BALANCE) && controls.wheel != 0.0 {
            self.focus += controls.wheel * 0.5;
        }
    }

    fn control(&mut self, controls: &Controls, _: &World, _: Entity) -> Input {
        let command = self.commands.pop_front().map_or(0, GuideCommand::pack);
        if self.guide_open {
            return Input { command, ..Input::default() };
        }
        let key_focus = controls.axis("focus_out", "focus_in") * 0.25;
        Input {
            right: controls.axis("right", "left"),
            ahead: controls.axis("ahead", "back"),
            look_left: std::mem::take(&mut self.left),
            look_up: std::mem::take(&mut self.up),
            buttons: controls.buttons(&[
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
            ]),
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
            let legs = Legs { eyes: self.eye_height(), ..*world.get::<Legs>(me)? };
            let spot = eyes_after(&body, world.get::<Walker>(me)?, &legs, self.left, self.up);
            return Some(Camera { spot, field_of_view: self.yard_fov() });
        }
        if aim.view == VIEW_EQ_LEVEL || aim.view == VIEW_EQ_BALANCE {
            let legs = Legs { eyes: self.eye_height(), ..*world.get::<Legs>(me)? };
            let base_eye = eyes(&body, world.get::<Walker>(me)?, &legs);
            let focus_at = if aim.view == VIEW_EQ_LEVEL {
                items::find_kind(world, PART_TRIPOD)
                    .and_then(|e| world.get::<Spot>(e))
                    .map(|s| s.at.narrow() + Vec3::Y * items::TRIPOD_TOP_HEIGHT)
            } else {
                items::find_kind(world, PART_CW5).and_then(|e| world.get::<Spot>(e)).map(|s| s.at.narrow())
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
            return Some(Camera { spot, field_of_view: YARD_FOV });
        }
        if aim.view == VIEW_EQ_POLAR {
            let eq = items::eq_setup(world).unwrap_or_else(EqSetup::on_patio);
            let axis = eq.polar_axis();
            let head_at = items::find_kind(world, PART_EQ_HEAD)
                .and_then(|e| world.get::<Spot>(e))
                .map_or_else(|| body.at.narrow() + Vec3::Y * 1.1, |s| s.at.narrow());
            let at = head_at + Vec3::Y * 0.16 + axis * 0.65;
            let spot = Spot { at: at.wide(), turn: Quat::facing(axis, Vec3::Y), place: body.place };
            return Some(Camera { spot, field_of_view: POLAR_SCOPE_FOV });
        }
        if aim.view == VIEW_GRAB {
            let legs = Legs { eyes: self.eye_height(), ..*world.get::<Legs>(me)? };
            let base_eye = eyes(&body, world.get::<Walker>(me)?, &legs);
            aim.nudge(-self.left, self.up);
            let (grab_pos, grab_turn) = grab_camera_pose(world, me, body.place, body.at.y as f32, aim);
            let t = self.grab_t.clamp(0.0, 1.0);
            let eased = t * t * (3.0 - 2.0 * t);
            let at = base_eye.at.narrow().blend(grab_pos, eased);
            let turn = base_eye.turn.blend(grab_turn, eased);
            let spot = Spot { at: at.wide(), turn, place: body.place };
            return Some(Camera { spot, field_of_view: YARD_FOV });
        }
        aim.nudge(-self.left, self.up);
        let tube = aim.tube();
        let bearing = bearing_for_observer(world);
        let spot =
            Spot { at: (bearing + tube.forward() * 0.59).wide(), turn: optic.turn(tube), place: body.place };
        Some(Camera { spot, field_of_view: optic.fov() })
    }

    fn show(&mut self, session: &Session<Telescope>, now: f64, scene: &mut Scene, page: &mut Page) {
        let (world, me) = (&session.world, session.me);
        let Some(root) = world.only::<HouseLights>() else { return };
        let lights = world.get_or_default::<HouseLights>(root);
        let doors = world.get_or_default::<HouseDoors>(root);
        let toys = world.get_or_default::<HouseToys>(root);
        let field_tools = world.get_or_default::<FieldTools>(root);
        let aim = world.get_or_default::<Aim>(me);
        let optic = aim.optic();
        let target = if aim.view == 0 && !self.guide_open {
            let place = world.get_or_default::<Spot>(me).place;
            inspect_target_from_eye(world, me, Spot { at: scene.eye.at, turn: scene.eye.turn, place })
        } else {
            TargetInfo::default()
        };

        let outside_view = matches!(aim.view, 0 | VIEW_GRAB | VIEW_EQ_LEVEL | VIEW_EQ_BALANCE);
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

        let lamps = lights.stray_lamps(doors.shed_closed()) + field_tools.headlamp_stray();
        let sky = SkyState::at(f64::from(lights.elapsed), lamps, lights.adapt);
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

        let dt = if self.before > 0.0 { (now - self.before).clamp(0.0, 0.1) as f32 } else { 0.0 };
        self.before = now;

        // Smooth 60 FPS crouch eye-height interpolation (matches server 0.15 s transition).
        let crouch_target = if aim.is_crouched() { 1.0 } else { 0.0 };
        let crouch_step = dt / CROUCH_TRANSITION_S;
        if (self.crouch_t - crouch_target).abs() <= crouch_step {
            self.crouch_t = crouch_target;
        } else if self.crouch_t < crouch_target {
            self.crouch_t += crouch_step;
        } else {
            self.crouch_t -= crouch_step;
        }

        // Smooth 60 FPS VIEW_GRAB camera transition into behind-the-tube framing.
        if aim.view == VIEW_GRAB {
            const GRAB_TRANSITION_S: f32 = 0.12;
            self.grab_t = (self.grab_t + dt / GRAB_TRANSITION_S).min(1.0);
        } else if aim.view == 0 {
            self.grab_t = 0.0;
        } else {
            self.grab_t = 1.0;
        }

        // Smooth 60 FPS Right-Click inspect zoom transition (1.0 rad <-> 0.46 rad).
        let zoom_target = if aim.view == 0 && !self.guide_open && self.zoom_held { 1.0 } else { 0.0 };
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
        self.yard.draw(scene);
        self.house_props.draw(scene);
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

        // Green 532 nm astronomy laser pointer beam on foot or while grabbing the tube.
        if field_tools.laser_on && outside_view {
            let (origin, dir) = if aim.view == VIEW_GRAB {
                let mut live_aim = aim;
                live_aim.nudge(-self.left, self.up);
                let tube_dir = live_aim.tube().forward();
                let target_above = field_tools
                    .selected_spec()
                    .map(|spec| guide::target_direction(spec, &sky))
                    .filter(|d| d.y > 0.03);
                if let Some(target_dir) = target_above {
                    (scene.eye.turn.right() * 0.14 - scene.eye.turn.up() * 0.12, target_dir)
                } else {
                    let bearing = bearing_for_observer(world);
                    let tip_len = if aim.is_larkspur() { 0.34 } else { 0.55 };
                    ((bearing - scene.eye.at.narrow()) + tube_dir * tip_len, tube_dir)
                }
            } else {
                let origin = scene.eye.turn.right() * 0.14 - scene.eye.turn.up() * 0.12;
                let dir = field_tools.laser_direction(scene.eye.turn.forward(), &sky);
                (origin, dir)
            };
            const SEGMENTS: usize = 16;
            const MIN_DIST: f32 = 0.35;
            const MAX_DIST: f32 = 95.0;
            for i in 0..SEGMENTS {
                let t0 = i as f32 / SEGMENTS as f32;
                let t1 = (i + 1) as f32 / SEGMENTS as f32;
                let d0 = MIN_DIST + (MAX_DIST - MIN_DIST) * (t0 * t0);
                let d1 = MIN_DIST + (MAX_DIST - MIN_DIST) * (t1 * t1);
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

        let tube_kind = if aim.is_larkspur() { PART_LARKSPUR_80 } else { PART_BIG_TUB_8 };
        let ep_kind = if aim.eyepiece == PART_EYEPIECE_9 { PART_EYEPIECE_9 } else { PART_EYEPIECE_32 };
        let cap_blocked = aim.cap_blocked();
        let defocus = if aim.view == 2 && !cap_blocked {
            items::tube_defocus_arcsec(tube_kind, ep_kind, aim.focus_mm)
        } else {
            0.0
        };
        scene.look.blur = if aim.view == 2 && !cap_blocked && defocus > 0.5 {
            let fov_arcsec = optic.fov() * (180.0 / std::f32::consts::PI) * 3600.0;
            (0.5 * defocus / fov_arcsec.max(1.0)).clamp(0.0, 0.045)
        } else {
            0.0
        };
        if cap_blocked {
            scene.sky.strength = 0.0;
            scene.bodies.clear();
            scene.puffs.clear();
            scene.lights.clear();
        } else {
            let star_optic = if in_polar_scope { Optic::Finder } else { optic };
            let bahtinov_error = aim.has_bahtinov().then(|| aim.focus_mm - items::best_focus_mm(ep_kind));
            self.catalogue.draw_full(scene, star_optic, &sky, self.constellations, defocus, bahtinov_error);
        }

        page.free_mouse(self.guide_open);
        page.show("dot", aim.view == 0 && !self.guide_open);
        page.show("sight", aim.view == 3);
        page.show("finder", optic == Optic::Finder && !in_polar_scope);
        page.show("stop", optic != Optic::Eye || in_polar_scope);
        page.show("bubble_level", aim.view == VIEW_EQ_LEVEL);
        page.show("polar_scope", in_polar_scope);
        if in_polar_scope {
            let diameter = 100.0 * tan(POLAR_SCOPE_FIELD / 2.0) / tan(POLAR_SCOPE_FOV / 2.0);
            page.set("diameter", format!("{diameter:.4}vh"));
            scene.look.contrast = 1.0;
            scene.look.adapts = 0.0;
            scene.look.even = 0.0;
            scene.look.corners = 0.0;
            scene.look.sharpness = 0.0;
            scene.sky.strength *= 0.22;
        } else if optic != Optic::Eye {
            let diameter = 100.0 * tan(optic.field() / 2.0) / tan(optic.fov() / 2.0);
            page.set("diameter", format!("{diameter:.4}vh"));
            scene.look.contrast = 1.0;
            scene.look.adapts = 0.0;
            scene.look.even = 0.0;
            scene.look.corners = 0.0;
            scene.look.sharpness = 0.0;
            scene.sky.strength *= 0.22;
        } else {
            page.set("diameter", "");
        }

        let body_pos = world.get_or_default::<Spot>(me).at.narrow();
        let walker = world.get_or_default::<Walker>(me);
        let speed = if aim.view == 0 { walker.velocity.along_plane(Vec3::Y).length() } else { 0.0 };
        let grounded = aim.view == 0 && walker.air_time < 0.1;
        self.audio.update(page, body_pos, speed, grounded, lights.shed_mode == 2, dt);

        let gear_states = gear_states_array(world);
        let dob_cap_on =
            items::find_kind(world, PART_BIG_TUB_8).is_some_and(|e| items::tube_cap_on(world, e));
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
            if flipped_doors != 0 {
                let opened = (doors.target_bits & flipped_doors) != 0;
                self.audio.on_door(page, opened);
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
            let newly_logged = field_tools.logged_mask() & !prev.logged_mask;
            if newly_logged != 0 {
                let idx = newly_logged.trailing_zeros() as usize;
                if let Some(spec) = guide::TARGETS.get(idx) {
                    let count = field_tools.logged_count();
                    let total = guide::TARGETS.len();
                    self.toast_text = if spec.id == spec.name {
                        format!("Logged: {} ({count}/{total})", spec.name)
                    } else {
                        format!("Logged: {} — {} ({count}/{total})", spec.id, spec.name)
                    };
                    self.toast_timer = 4.0;
                    self.audio.on_log(page);
                }
            }
            for kind in 0..PART_COUNT {
                let before = prev.gear_states[kind];
                let after = gear_states[kind];
                if before != after {
                    let heavy = items::spec(kind as u32).two_handed;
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
            logged_mask: field_tools.logged_mask(),
        });

        // Update theme, toasts, pocket watch, and Field Guide overlay.
        let white_headlamp = field_tools.headlamp_owned && field_tools.headlamp_mode == tools::HEADLAMP_WHITE;
        page.set("guide_theme", if lamps < 0.2 && !white_headlamp { "red" } else { "night" });

        if self.toast_timer > 0.0 {
            self.toast_timer = (self.toast_timer - dt).max(0.0);
        }
        let show_toast = self.toast_timer > 0.0 && !self.toast_text.is_empty();
        page.show("toast", show_toast);
        page.set("toast_text", if show_toast { self.toast_text.as_str() } else { "" });

        let lit_count = lights.mask.count_ones() + u32::from(lights.shed_mode == SHED_WHITE);
        let show_watch = self.watch_open && aim.view == 0 && !self.guide_open;
        page.show("watch", show_watch);
        if show_watch {
            let (az_rad, _) = sky::angles(scene.eye.turn.forward());
            let readout =
                tools::watch_readout(lights.elapsed, -az_rad, sky.night.sqm, lights.adapt, lit_count);
            page.set(
                "watch_text",
                format!("{readout} · Logged {}/{}", field_tools.logged_count(), guide::TARGETS.len()),
            );
        }

        page.show("guide", self.guide_open);
        if self.guide_open {
            page.set(
                "guide_clock",
                format!("Oct 21–22, 2020 · {}", guide::simulated_clock_text(lights.elapsed)),
            );
            page.set("guide_sqm", format!("SQM {:.1}", sky.night.sqm));
            page.set(
                "guide_limit",
                format!(
                    "Mag {:.1} eye · {:.1} at 37.5×",
                    sky.night.faintest,
                    Optic::Plossl.limit(&sky.night)
                ),
            );
            page.set("guide_adapt", format!("{}%", (lights.adapt.clamp(0.0, 1.0) * 100.0).round() as u32));
            let lights_label = match lit_count {
                0 => "All lights off".to_owned(),
                1 => "1 light still on".to_owned(),
                n => format!("{n} lights still on"),
            };
            page.set("guide_lights", lights_label);
            page.show("guide_lights_hint", lit_count > 0);
            page.set(
                "guide_gear",
                format!(
                    "Headlamp: {} · Laser: {}",
                    field_tools.headlamp_label(),
                    if field_tools.laser_on { "on" } else { "off" }
                ),
            );
            page.set(
                "guide_logged",
                format!("{} / {} logged", field_tools.logged_count(), guide::TARGETS.len()),
            );

            if let Some(spec) = field_tools.selected_spec() {
                let dir = guide::target_direction(spec, &sky);
                let (alt_deg, az_deg) = guide::alt_az_deg(dir);
                page.show("has_target", true);
                page.set("target_name", spec.name);
                page.set("target_sub", spec.subtitle);
                page.set("target_where", guide::where_text(az_deg, alt_deg));
                page.set("target_power", format!("Best power: {}", spec.best_power));
                page.set("target_see", spec.see);
                page.show("target_can_laser", outside_view);
            } else {
                page.show("has_target", false);
            }

            let mut rows: Vec<(f32, usize, [String; 5])> = guide::TARGETS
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
                    let meta = format!("{} · {}", spec.kind.label(), guide::where_text(az_deg, alt_deg));
                    let badge = if field_tools.is_logged(idx) { "✓".to_owned() } else { String::new() };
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
                    (alt_deg, idx, [name, meta, badge, action, mark.to_owned()])
                })
                .collect();
            rows.sort_by(|a, b| b.0.total_cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
            page.list("targets", rows.into_iter().map(|(_, _, row)| row));
        }

        if aim.view == VIEW_EQ_LEVEL {
            self.gear.draw_items(session, now, dt, scene, TargetInfo::default(), None);
            let eq = items::eq_setup(world).unwrap_or_else(EqSetup::on_patio);
            let (bx, bz) = eq.bubble_offset();
            page.set("bubble_x", format!("{:.2}px", bx * 74.0));
            page.set("bubble_z", format!("{:.2}px", -bz * 74.0));
            page.set("bubble_ok", if eq.is_level() { "ok" } else { "" });
            let tilt = eq.tilt_deg();
            let status = if eq.is_level() {
                format!("Level ✓ ({tilt:.2}°)")
            } else {
                format!("Tilt {tilt:.1}° (x {:+.1}°, z {:+.1}°)", eq.level_x_deg, eq.level_z_deg)
            };
            page.set("bubble_readout", &status);
            page.set("prompt", "");
            page.show("prompt_low", false);
            page.show("prompt_top", false);
            page.set("hint", format!("Tripod Level · {status} · WASD adjust legs · Shift fine · Q exit"));
            return;
        }

        if aim.view == VIEW_EQ_BALANCE {
            self.gear.draw_items(session, now, dt, scene, TargetInfo::default(), None);
            let eq = items::eq_setup(world).unwrap_or_else(EqSetup::on_patio);
            let larkspur = items::find_kind(world, PART_LARKSPUR_80)
                .filter(|&e| world.get::<GearItem>(e).is_some_and(|g| g.state == STATE_FITTED));
            let tube_mass_kg = larkspur.map_or(0.0, |t| items::tube_total_mass_kg(world, t));
            let cw_count = items::find_kind(world, PART_EQ_HEAD)
                .map_or(1, |h| u32::from(items::fitted_cw5(world, h).is_some()));
            let nm = eq.ra_imbalance_nm(tube_mass_kg, cw_count);
            let balanced = eq.is_balanced(tube_mass_kg, cw_count);
            let clutch_hint = if eq.clutches_locked() {
                "Clutches locked · R unlock to test sag"
            } else {
                "Clutches unlocked · R lock clutches"
            };
            let balance_msg = if larkspur.is_none() {
                format!("Counterweight at {:.1} cm (mount Larkspur 80 to balance)", eq.cw_pos * 100.0)
            } else if balanced {
                if eq.clutches_locked() {
                    format!("Balanced ✓ ({:.2} N·m) · Clutches locked ✓", nm.abs())
                } else {
                    format!("Balanced ✓ ({:.2} N·m) · press R to lock clutches", nm.abs())
                }
            } else if nm > 0.0 {
                format!("{nm:+.2} N·m tube-heavy — slide counterweight out (S) · {clutch_hint}")
            } else {
                format!("{nm:+.2} N·m counterweight-heavy — slide counterweight in (W) · {clutch_hint}")
            };
            page.set("prompt", "");
            page.show("prompt_low", false);
            page.show("prompt_top", false);
            page.set(
                "hint",
                format!(
                    "EQ Balance ({:.1} cm) · {balance_msg} · W/S or Scroll slide · Shift fine · R clutches · Q exit",
                    eq.cw_pos * 100.0
                ),
            );
            return;
        }

        if in_polar_scope {
            let eq_zenith = sky.to_equatorial(Vec3::Y);
            let lst_rad = atan2(eq_zenith.y, eq_zenith.x).rem_euclid(TAU);
            let eq = items::eq_setup(world).unwrap_or_else(EqSetup::on_patio);
            let (px_deg, py_deg) = eq.polaris_reticle_offset(lst_rad);
            let (tx_deg, ty_deg) = EqSetup::polaris_ring_target(lst_rad);
            let scale = 100.0 / 3.0;
            let mut px = px_deg * scale;
            let mut py = -py_deg * scale;
            let pr = (px * px + py * py).sqrt();
            if pr > 94.0 {
                px *= 94.0 / pr;
                py *= 94.0 / pr;
            }
            let tx = tx_deg * scale;
            let ty = -ty_deg * scale;
            page.set("polar_x", format!("{px:.2}px"));
            page.set("polar_y", format!("{py:.2}px"));
            page.set("polar_tx", format!("{tx:.2}px"));
            page.set("polar_ty", format!("{ty:.2}px"));
            page.set("polar_ok", if eq.is_polar_aligned() { "ok" } else { "" });
            let err = eq.polar_error_deg();
            let drift = eq.tracking_drift_magnitude();
            let clutch_label = if eq.clutches_locked() { "Clutches locked ✓" } else { "Clutches unlocked" };
            let readout = if eq.is_polar_aligned() {
                format!("Polar error {err:.2}° ✓ · Drift {drift:.1}\"/min · {clutch_label}")
            } else {
                format!("Polar error {err:.2}° (aim < 0.15°) · Drift {drift:.1}\"/min · {clutch_label}")
            };
            page.set("polar_readout", &readout);
            page.set("prompt", "");
            page.show("prompt_low", false);
            page.show("prompt_top", false);
            page.set(
                "hint",
                format!("Polar Scope · {readout} · WASD az/alt bolts · Shift fine · R clutches · Q exit"),
            );
            return;
        }

        if aim.view == VIEW_GRAB {
            let mut live_aim = aim;
            live_aim.nudge(-self.left, self.up);
            let grab_tube = world
                .only::<Observing>()
                .and_then(|r| world.get::<Observing>(r))
                .filter(|obs| obs.player == me && !obs.tube.is_none())
                .map(|obs| (obs.tube, live_aim.az, live_aim.tube()));
            self.gear.draw_items(session, now, dt, scene, TargetInfo::default(), grab_tube);
            page.set("prompt", "");
            page.show("prompt_low", false);
            page.show("prompt_top", false);
            let hint = if aim.is_larkspur() {
                let clutch = if aim.is_tracking() { "Clutches locked" } else { "Clutches unlocked" };
                format!(
                    "Grabbing Larkspur 80 · {clutch} · WASD/Mouse aim · Shift fine · R clutches · E eyepiece · V sight · T laser · Q release"
                )
            } else {
                "Grabbing telescope · WASD/Mouse rough-aim · Shift fine · E look in finder/eyepiece · V sight · T laser · Q release"
                    .to_owned()
            };
            page.set("hint", hint);
            return;
        }

        if aim.view != 0 {
            page.set("prompt", "");
            page.show("prompt_low", false);
            page.show("prompt_top", false);
            let focus_status = if defocus <= 1.5 { "in focus" } else { "out of focus" };
            let mask_tag = if aim.has_bahtinov() { " · Bahtinov mask" } else { "" };
            let track_tag = if aim.is_tracking() {
                " · EQ tracking"
            } else if aim.is_larkspur() {
                " · clutches unlocked (R lock)"
            } else {
                ""
            };
            let hint = if cap_blocked {
                "The dust cap is still on! Press Q to exit and take it off at the front of the tube"
                    .to_owned()
            } else {
                match optic {
                    Optic::Eye => {
                        "1× · WASD aim · Shift fine · E optic · Tab guide · N lines · Q exit".to_owned()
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
                        "9 mm (133×) · inverted{mask_tag} · {:.1} mm ({focus_status}) · Scroll/[ ] focus · WASD aim · Shift fine · E finder · V upright sight · Tab guide · N lines · Q exit",
                        aim.focus_mm
                    ),
                    Optic::PlosslBarlow => format!(
                        "32 mm + 2× Barlow (75×) · inverted{mask_tag} · {:.1} mm ({focus_status}) · Scroll/[ ] focus · WASD aim · Shift fine · E finder · V upright sight · Tab guide · N lines · Q exit",
                        aim.focus_mm
                    ),
                    Optic::Plossl9Barlow => format!(
                        "9 mm + 2× Barlow (266×) · inverted{mask_tag} · {:.1} mm ({focus_status}) · Scroll/[ ] focus · WASD aim · Shift fine · E finder · V upright sight · Tab guide · N lines · Q exit",
                        aim.focus_mm
                    ),
                    Optic::Larkspur32 => format!(
                        "Larkspur 80 · 32 mm (18.8×) · upright{track_tag} · {:.1} mm ({focus_status}) · Scroll/[ ] focus · WASD aim · Shift fine · V 1× sight · Tab guide · N lines · Q exit",
                        aim.focus_mm
                    ),
                    Optic::Larkspur9 => format!(
                        "Larkspur 80 · 9 mm (66.7×) · upright{track_tag} · {:.1} mm ({focus_status}) · Scroll/[ ] focus · WASD aim · Shift fine · V 1× sight · Tab guide · N lines · Q exit",
                        aim.focus_mm
                    ),
                    Optic::Larkspur32Barlow => format!(
                        "Larkspur 80 · 32 mm + 2× Barlow (37.5×) · upright{track_tag} · {:.1} mm ({focus_status}) · Scroll/[ ] focus · WASD aim · Shift fine · V 1× sight · Tab guide · N lines · Q exit",
                        aim.focus_mm
                    ),
                    Optic::Larkspur9Barlow => format!(
                        "Larkspur 80 · 9 mm + 2× Barlow (133×) · upright{track_tag} · {:.1} mm ({focus_status}) · Scroll/[ ] focus · WASD aim · Shift fine · V 1× sight · Tab guide · N lines · Q exit",
                        aim.focus_mm
                    ),
                }
            };
            page.set("hint", hint);
            return;
        }

        self.gear.draw_items(session, now, dt, scene, target, None);
        let prompt = format_prompt(world, lights, &doors, &toys, field_tools, target);
        let top_prompt = walker.pitch < -0.30;
        page.show("prompt_low", !self.guide_open && !prompt.is_empty() && !top_prompt);
        page.show("prompt_top", !self.guide_open && !prompt.is_empty() && top_prompt);
        page.set("prompt", if self.guide_open { String::new() } else { prompt });
        page.set(
            "hint",
            "WASD walk · C crouch · RMB zoom · E use · X remove · Q drop · L lamp · T laser · V watch · Tab guide · N lines",
        );
    }
}

#[cfg(target_arch = "wasm32")]
das_client::play!(TelescopeView);
