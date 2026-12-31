//! Walk-in house, light-pollution & dark-adaptation loop, 7 dynamic doors,
//! 7 toys, and free-form `das_forces` physical telescope gear.
pub mod star_cache;
mod yard;

use das_entity::{Entity, World};
use das_math::{Quat, Vec3};
use das_movement::{Legs, Walker, eyes};
use das_physics::{Collider, Form, SKIN, Space, What, form, layer};
use das_place::{Place, Spot};
use das_server::{Account, Rules};
use std::sync::OnceLock;
use telescope_shared::{
    AIM_BAHTINOV, AIM_BARLOW, AIM_BURROW, AIM_CAP_ON, AIM_CMOS, AIM_CROUCHED, AIM_DIAGONAL, AIM_EQ_LOCKED,
    AIM_EQ_MOUNTED, AIM_LARKSPUR, AIM_MERIDIAN, AIM_RED_DOT, AIM_TRACKING, Aim, CLUTCH, CROUCH_EYES,
    CROUCH_HEIGHT, CROUCH_TRANSITION_S, CROUCH_WALK_SPEED, EqSetupInput, GuideCommand, HEADLAMP,
    IssuedCommand, LASER, LEAVE, ObservationNotice, Observing, OpticsAdjustInput, PressedButtons, REMOVE,
    STAND_EYES, STAND_HEIGHT, Telescope, TubeCondition, USE, VIEW_BINOS, VIEW_CAMERA, VIEW_EQ_AIM,
    VIEW_EQ_BALANCE, VIEW_EQ_LEVEL, VIEW_EQ_POLAR, VIEW_EQ_TILT, VIEW_GRAB, VIEW_PAD, VIEW_WORKBENCH,
    WorldTarget,
    astro_cam::{
        ExposurePreset, ObservationIssue, ObservatoryError, ObservatoryProgress, SensorMode, SiteId,
    },
    clear_view,
    eq_sim::{self, EqSetup},
    fasteners::{FastenerId, RigFasteners},
    goto_pad::{self, GotoPad, PadAction, PadKey, PadScreen, PierSide},
    guide,
    house_life::{BinocularsState, HouseLife, HouseLifeTickInput, SeatId},
    house_state::{
        HouseDoors, HouseLights, HouseToys, LIGHT_BED, PLAYER_SPAWN, PLAYER_SPAWN_YAW, SHED_SWITCH_INDEX,
        SWITCHES, Zone, zone_at,
    },
    inspect_target,
    items::{self, GearItem, ItemAction},
    lessons,
    optics_sim::{self, RigOptics},
    pad_key_from_u8,
    repair_sim::{CradleState, UpgradeId, WorkshopState},
    seasons::{MoonMode, NightConfig, NightPreset, WeatherMode},
    set_tools_lesson, set_tools_moonless,
    sky::{self, DEG, SkyState},
    sky_events,
    tools::{self, FieldTools},
};

das_entity::component! {
    /// Server-private anchor for drift-free equatorial sidereal tracking and smooth
    /// continuous joint-space meridian flip slews.
    pub struct EqTrackAnchor {
        accum_angle_rad: f64 = 0.0,
        axis: Vec3 = Vec3::ZERO,
        base_az: f32 = 0.0,
        base_alt: f32 = 0.0,
        last_az: f32 = 0.0,
        last_alt: f32 = 0.0,
        flip_start_ra: f32 = 0.0,
        flip_start_dec: f32 = 0.0,
        flip_target_ra: f32 = 0.0,
        flip_target_dec: f32 = 0.0,
        flip_elapsed_s: f32 = 0.0,
        flip_duration_s: f32 = 0.0,
        active: u32 = 0,
        flip_slew: u32 = 0,
        spare: u32 = 0,
    }
}

fn active_eq_tube_az_alt(world: &World) -> Option<(Entity, f32, f32)> {
    let (tube, gear) = items::active_eq_tube(world)?;
    Some((tube, gear.az, gear.alt))
}

fn active_eq_is_harmonic(world: &World) -> bool {
    items::active_equatorial_head(world).is_some_and(|(_, g)| items::is_harmonic_mount(g.kind))
}

fn active_eq_rig_pose(world: &World, eq: EqSetup, dec_slide_m: f32) -> items::EqRigPose {
    if active_eq_is_harmonic(world) {
        items::harmonic_rig_pose(Vec3::ZERO, Quat::NONE, eq, dec_slide_m)
    } else {
        items::eq_rig_pose(Vec3::ZERO, Quat::NONE, eq, dec_slide_m)
    }
}

fn eq_is_severely_unbalanced(world: &World) -> bool {
    let Some((tube, gear)) = items::active_eq_tube(world) else {
        return false;
    };
    if gear.parent.is_none() {
        return false;
    }
    let Some(mount_kind) = world.get::<GearItem>(gear.parent).map(|p| p.kind) else {
        return false;
    };
    let mass_kg = items::tube_total_mass_kg(world, tube);
    if items::is_mount_overloaded(mount_kind, mass_kg) {
        return true;
    }
    if items::is_harmonic_mount(mount_kind) {
        return false;
    }
    let Some(eq) = items::eq_setup(world) else {
        return false;
    };
    let discs = items::fitted_cw_discs(world, gear.parent);
    eq.is_severely_unbalanced_discs(mass_kg, &discs)
}

fn is_messier_id(id: &str) -> bool {
    id.starts_with('M') && id.len() >= 2 && id.as_bytes()[1].is_ascii_digit()
}

fn count_logged_messier(field_tools: &FieldTools) -> u16 {
    guide::TARGETS
        .iter()
        .enumerate()
        .filter(|&(i, spec)| is_messier_id(spec.id) && field_tools.is_logged(i))
        .count() as u16
}

fn sync_quest_credits(
    workshop: &mut WorkshopState,
    obs_prog: &mut ObservatoryProgress,
    before_obs_credits: u32,
) {
    let earned = obs_prog.credits.saturating_sub(before_obs_credits);
    if earned > 0 {
        workshop.credits = workshop.credits.saturating_add(earned);
    }
    obs_prog.credits = workshop.credits;
}

fn report_observation(world: &mut World, player: Entity, issue: ObservationIssue, live: bool) {
    let mut notice = world.get_or_default::<ObservationNotice>(player);
    if live {
        // Report an interrupted continuous exposure once, even across many bad ticks.
        if notice.interruption == issue as u8 {
            return;
        }
        notice.interruption = issue as u8;
    }
    notice.sequence = notice.sequence.wrapping_add(1);
    notice.reason = issue as u8;
    world.insert(player, notice);
}

fn lock_eq_clutches_for_slew(world: &mut World) {
    if let Some(fast_e) = items::rig_fasteners_entity(world)
        && let Some(mut fast) = world.get_mut::<RigFasteners>(fast_e)
    {
        fast.set_immediate(FastenerId::ClutchRa, true);
        fast.set_immediate(FastenerId::ClutchDec, true);
    }
    if let Some(eq_e) = items::eq_setup_entity(world)
        && let Some(mut eq) = world.get_mut::<EqSetup>(eq_e)
    {
        eq.lock_clutches();
    }
}

fn apply_pad_action(
    world: &mut World,
    action: PadAction,
    obs: &Observing,
    optics: &mut RigOptics,
    pad: &mut GotoPad,
    track_anchor: &mut EqTrackAnchor,
) {
    match action {
        PadAction::StartSlew { az_rad, alt_rad } | PadAction::ParkMount { az_rad, alt_rad } => {
            if active_eq_tube_az_alt(world).is_some() {
                if eq_is_severely_unbalanced(world) {
                    optics.halt_goto_unbalanced();
                    pad.mark_unbalanced();
                    track_anchor.flip_slew = 0;
                    return;
                }
                lock_eq_clutches_for_slew(world);
                optics.goto_target_az = az_rad;
                optics.goto_target_alt = alt_rad;
                optics.goto_active = true;
                optics.goto_status = optics_sim::GOTO_SLEWING;
                track_anchor.flip_slew = 0;
            }
        }
        PadAction::MeridianFlip { new_pier, az_rad, alt_rad } => {
            if active_eq_tube_az_alt(world).is_some() {
                if eq_is_severely_unbalanced(world) {
                    optics.halt_goto_unbalanced();
                    pad.mark_unbalanced();
                    track_anchor.flip_slew = 0;
                    return;
                }
                lock_eq_clutches_for_slew(world);
                let eq = items::eq_setup(world).unwrap_or_else(EqSetup::on_patio);
                let is_harmonic = active_eq_is_harmonic(world);
                let cradle_turn = active_eq_rig_pose(world, eq, 0.0).cradle_turn;
                let (target_ra, target_dec) = items::solve_eq_angles_for_pier(
                    cradle_turn,
                    sky::pointing(az_rad, alt_rad).forward(),
                    new_pier == PierSide::East,
                    eq.ra_angle_rad,
                );
                let flip_rate = if is_harmonic {
                    eq_sim::HARMONIC_MERIDIAN_FLIP_MAX_RATE_DEG_S
                } else {
                    eq_sim::MERIDIAN_FLIP_MAX_RATE_DEG_S
                };
                let duration_s = eq_sim::meridian_flip_duration_with_rate_s(
                    eq.ra_angle_rad,
                    eq.dec_angle_rad,
                    target_ra,
                    target_dec,
                    flip_rate,
                );
                track_anchor.flip_start_ra = eq.ra_angle_rad;
                track_anchor.flip_start_dec = eq.dec_angle_rad;
                track_anchor.flip_target_ra = target_ra;
                track_anchor.flip_target_dec = target_dec;
                track_anchor.flip_elapsed_s = 0.0;
                track_anchor.flip_duration_s = duration_s;
                track_anchor.flip_slew = 1;
                optics.goto_target_az = az_rad;
                optics.goto_target_alt = alt_rad;
                optics.goto_active = true;
                optics.goto_status = optics_sim::GOTO_SLEWING;
            }
        }
        PadAction::StopSlew => {
            optics.cancel_slew();
            track_anchor.flip_slew = 0;
        }
        PadAction::ManualNudge { d_az_rad, d_alt_rad } => {
            if let Some((lark, cur_az, cur_alt)) = active_eq_tube_az_alt(world) {
                let next_az = (cur_az + d_az_rad).rem_euclid(std::f32::consts::TAU);
                let next_alt =
                    (cur_alt + d_alt_rad).clamp(optics_sim::GOTO_MIN_ALT_RAD, optics_sim::GOTO_MAX_ALT_RAD);
                if let Some(mut tg) = world.get_mut::<GearItem>(lark) {
                    tg.az = next_az;
                    tg.alt = next_alt;
                }
                let is_harmonic = active_eq_is_harmonic(world);
                if let Some(eq_e) = items::eq_setup_entity(world)
                    && let Some(mut eq) = world.get_mut::<EqSetup>(eq_e)
                {
                    let cradle_turn = if is_harmonic {
                        items::harmonic_rig_pose(Vec3::ZERO, Quat::NONE, *eq, 0.0).cradle_turn
                    } else {
                        items::eq_rig_pose(Vec3::ZERO, Quat::NONE, *eq, 0.0).cradle_turn
                    };
                    let (ra, dec) = items::solve_eq_angles(
                        cradle_turn,
                        sky::pointing(next_az, next_alt).forward(),
                        eq.ra_angle_rad,
                    );
                    eq.ra_angle_rad = ra;
                    eq.dec_angle_rad = dec;
                    eq.ra_vel_rad_s = 0.0;
                    eq.dec_vel_rad_s = 0.0;
                }
                if !obs.player.is_none()
                    && obs.tube == lark
                    && let Some(mut aim_mut) = world.get_mut::<Aim>(obs.player)
                {
                    aim_mut.az = next_az;
                    aim_mut.alt = next_alt;
                }
            }
        }
        PadAction::Aligned(_) | PadAction::Synced => {
            if pad.tracking {
                lock_eq_clutches_for_slew(world);
            }
        }
        PadAction::Warning(_) | PadAction::None => {
            if pad.screen() == PadScreen::MeridianFlipPrompt && pad.flip_reason == goto_pad::FLIP_TRIPOD_CLASH
            {
                optics.halt_goto_obstructed();
                track_anchor.flip_slew = 0;
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn trigger_goto_slew(
    world: &mut World,
    lights: &HouseLights,
    doors: &HouseDoors,
    house_life: &HouseLife,
    field_tools: &FieldTools,
    night_cfg: NightConfig,
    obs: &Observing,
    optics: &mut RigOptics,
    pad: &mut GotoPad,
    track_anchor: &mut EqTrackAnchor,
) {
    pad.plug(optics.goto_plugged);
    if !pad.plugged_in {
        return;
    }
    let Some(idx) = field_tools.selected_index() else {
        return;
    };
    let Some((_, cur_az, cur_alt)) = active_eq_tube_az_alt(world) else {
        return;
    };
    if eq_is_severely_unbalanced(world) {
        optics.halt_goto_unbalanced();
        pad.mark_unbalanced();
        track_anchor.flip_slew = 0;
        return;
    }
    let eq = items::eq_setup(world).unwrap_or_else(EqSetup::on_patio);
    let site = items::observatory_progress(world).map_or(SiteId::BackyardPatio, |o| o.site());
    let lamps = lights.stray_lamps_with_life(doors.shed_closed(), house_life) + field_tools.headlamp_stray();
    let sky = SkyState::at_site(f64::from(lights.elapsed), lamps, lights.adapt, night_cfg, site);
    let action = pad.request_goto_guide_target(idx, cur_az, cur_alt, &eq, &sky);
    apply_pad_action(world, action, obs, optics, pad, track_anchor);
}

static STAR_CACHE: OnceLock<Option<star_cache::StarCache>> = OnceLock::new();

/// Initialize the optional deep star catalogue cache at most once per server process.
/// Never blocks or fails when offline or when `TELESCOPE_FETCH_CATALOGUES` is unset.
pub fn star_cache() -> Option<&'static star_cache::StarCache> {
    STAR_CACHE
        .get_or_init(|| {
            let config = star_cache::CacheConfig::from_env();
            match star_cache::StarCache::open_or_fetch(&config) {
                Ok(Some(cache)) => {
                    let gaia = cache.gaia_release().map_or("HYG-only", star_cache::GaiaRelease::label);
                    eprintln!(
                        "[telescope] loaded cached star pack: {} stars ({gaia}, <= mag {:.1}) from {}",
                        cache.star_count(),
                        cache.max_mag(),
                        config.pack_path().display(),
                    );
                    Some(cache)
                }
                Ok(None) => {
                    eprintln!(
                        "[telescope] running on bundled offline HYG+Tycho-2+Gaia baseline (set {}=1 to cache deeper Gaia stars)",
                        star_cache::ENV_FETCH_CATALOGUES,
                    );
                    None
                }
                Err(err) => {
                    eprintln!(
                        "[telescope] optional star cache unavailable ({err}); continuing with bundled offline baseline"
                    );
                    None
                }
            }
        })
        .as_ref()
}

pub struct TelescopeRules;

fn step_away(world: &mut World, observer: Entity, tube: Entity) -> bool {
    items::sync_fitted_transforms(world);
    let space = world.refresh::<Space>();
    let feet = world.get_or_default::<Spot>(observer);
    let what = What::layers(layer::SOLID | layer::BODY).but(observer);
    let clear = |spot: Spot| {
        let middle = Spot { at: spot.at + (Vec3::Y * (STAND_HEIGHT * 0.5)).wide(), ..spot };
        space.touching(world, Form::capsule(0.35, STAND_HEIGHT), &middle, 0., what).is_empty()
    };
    if clear(feet) {
        return true;
    }

    let Some(tube_spot) = world.get::<Spot>(tube).copied() else { return true };
    let mut mount_root = tube;
    for _ in 0..4 {
        let Some(g) = world.get::<GearItem>(mount_root) else { break };
        if g.parent.is_none() {
            break;
        }
        mount_root = g.parent;
    }
    let base_at = world
        .get::<Spot>(mount_root)
        .map_or_else(|| tube_spot.at.narrow() - Vec3::Y * items::BEARING_HEIGHT, |s| s.at.narrow());
    let centre = base_at + Vec3::Y * SKIN;
    let right = tube_spot.turn.right().along_plane(Vec3::Y).direction_or(Vec3::X);
    let floor_what = What::layers(layer::SOLID).without(items::LAYER_GEAR).but(observer);
    let mut choices = Vec::new();
    for angle in -18_i32..18 {
        let direction = Quat::around(Vec3::Y, angle as f32 * 10. * DEG).turn(right);
        for ring in 6..=24 {
            let probe = centre + direction * (ring as f32 * 0.1);
            let above = Spot { at: (probe + Vec3::Y * 0.6).wide(), ..feet };
            let Some(hit) = space.ray(world, &above, -Vec3::Y * 1.2, floor_what) else { continue };
            if hit.normal.y < 0.92 {
                continue;
            }
            let floor_y = (probe.y + 0.6) - 1.2 * hit.part;
            if (floor_y - base_at.y).abs() > 0.4 {
                continue;
            }
            let at = Vec3::new(probe.x, floor_y + SKIN, probe.z);
            let distance = (at - feet.at.narrow()).length_squared();
            choices.push((
                angle.abs() >= 9,
                distance,
                Spot { at: at.wide(), turn: Quat::facing(-direction, Vec3::Y), ..feet },
            ));
        }
    }
    choices.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
    for (_, _, spot) in choices {
        if clear(spot) {
            world.insert(observer, spot);
            return true;
        }
    }
    false
}

fn enter_tube_session(
    world: &mut World,
    obs: &mut Observing,
    field_tools: &mut FieldTools,
    player: Entity,
    tube: Entity,
    initial_view: u32,
) {
    obs.player = player;
    obs.tube = tube;
    if initial_view != VIEW_GRAB {
        field_tools.laser_on = false;
    }
    if let Some(mut walker) = world.get_mut::<Walker>(player) {
        walker.velocity = Vec3::ZERO;
    }
    let tube_gear = world.get_or_default::<GearItem>(tube);
    let finder_e = items::fitted_finder(world, tube);
    let has_finder = finder_e.is_some();
    let is_red_dot =
        finder_e.and_then(|e| world.get::<GearItem>(e)).is_some_and(|g| g.kind == items::PART_RED_DOT);
    let ep = items::fitted_eyepiece(world, tube);
    let cam = items::fitted_camera(world, tube);
    let ep_kind = ep.and_then(|e| world.get::<GearItem>(e)).map_or(0, |g| g.kind);
    let focus_mm = ep.or(cam).and_then(|e| world.get::<GearItem>(e)).map_or(24.0, |g| g.focus_mm);
    let mut flags = 0_u32;
    if items::fitted_barlow(world, tube).is_some() {
        flags |= AIM_BARLOW;
    }
    match tube_gear.kind {
        items::PART_LARKSPUR_80 => flags |= AIM_LARKSPUR,
        items::PART_BURROW_127 => flags |= AIM_BURROW,
        items::PART_MERIDIAN_8 => flags |= AIM_MERIDIAN,
        _ => {}
    }
    if items::fitted_diagonal(world, tube).is_some() {
        flags |= AIM_DIAGONAL;
    }
    if cam.is_some() {
        flags |= AIM_CMOS;
    }
    if items::cap_on(&tube_gear) {
        flags |= AIM_CAP_ON;
    }
    if items::fitted_bahtinov(world, tube).is_some() {
        flags |= AIM_BAHTINOV;
    }
    if is_red_dot {
        flags |= AIM_RED_DOT;
    }
    let parent_kind = (!tube_gear.parent.is_none())
        .then(|| world.get::<GearItem>(tube_gear.parent).map(|p| p.kind))
        .flatten();
    let on_eq_head = parent_kind.is_some_and(items::is_equatorial_mount);
    let on_harmonic = parent_kind.is_some_and(items::is_harmonic_mount);
    if on_eq_head {
        flags |= AIM_EQ_MOUNTED;
        let mass_kg = items::tube_total_mass_kg(world, tube);
        let overloaded = parent_kind.is_some_and(|pk| items::is_mount_overloaded(pk, mass_kg));
        if on_harmonic {
            flags |= AIM_EQ_LOCKED;
            if !overloaded {
                flags |= AIM_TRACKING;
            }
        } else if let Some(eq) = items::eq_setup(world) {
            if eq.clutches_locked() {
                flags |= AIM_EQ_LOCKED;
            }
            let discs = items::fitted_cw_discs(world, tube_gear.parent);
            if eq.is_tracking_engaged() && !overloaded && !eq.is_severely_unbalanced_discs(mass_kg, &discs) {
                flags |= AIM_TRACKING;
            }
        }
    }
    if let Some(mut aim_mut) = world.get_mut::<Aim>(player) {
        aim_mut.az = tube_gear.az;
        aim_mut.alt = tube_gear.alt;
        aim_mut.has_finder = u32::from(has_finder);
        aim_mut.eyepiece = ep_kind;
        aim_mut.focus_mm = focus_mm;
        aim_mut.flags = flags | (aim_mut.flags & AIM_CROUCHED);
        aim_mut.view = initial_view;
    }
}

fn enter_eq_setup_session(
    world: &mut World,
    obs: &mut Observing,
    field_tools: &mut FieldTools,
    player: Entity,
    part: Entity,
    view: u32,
) {
    obs.player = player;
    obs.tube = part;
    if view == VIEW_EQ_POLAR {
        field_tools.laser_on = false;
    }
    if let Some(mut walker) = world.get_mut::<Walker>(player) {
        walker.velocity = Vec3::ZERO;
    }
    if let Some(mut aim_mut) = world.get_mut::<Aim>(player) {
        aim_mut.view = view;
    }
}

fn toggle_eq_clutches(world: &mut World) {
    if active_eq_is_harmonic(world) {
        // Strain-wave harmonic gears are permanently self-locking (no manual clutches to disengage).
        return;
    }
    if let Some(fast_e) = items::rig_fasteners_entity(world)
        && let Some(mut fast) = world.get_mut::<RigFasteners>(fast_e)
    {
        let want_tight = fast.toggle(FastenerId::ClutchRa);
        if want_tight {
            fast.begin_tighten(FastenerId::ClutchDec);
        } else {
            fast.begin_loosen(FastenerId::ClutchDec);
        }
    } else if let Some(eq_e) = items::eq_setup_entity(world)
        && let Some(mut eq) = world.get_mut::<EqSetup>(eq_e)
    {
        if eq.clutches_locked() {
            eq.unlock_clutches();
        } else {
            eq.lock_clutches();
        }
    }
}

fn sync_fasteners_to_rig(world: &mut World, fast: &RigFasteners, optics: &mut RigOptics) {
    optics.lock_screws = fast.pier_bolts_tight();
    let is_harmonic = active_eq_is_harmonic(world);
    if let Some(eq_e) = items::eq_setup_entity(world)
        && let Some(mut eq) = world.get_mut::<EqSetup>(eq_e)
    {
        if is_harmonic {
            eq.ra_locked = true;
            eq.dec_locked = true;
            eq.ra_vel_rad_s = 0.0;
            eq.dec_vel_rad_s = 0.0;
        } else {
            eq.ra_locked = fast.ra_locked();
            eq.dec_locked = fast.dec_locked();
            if eq.ra_locked {
                eq.ra_vel_rad_s = 0.0;
            }
            if eq.dec_locked {
                eq.dec_vel_rad_s = 0.0;
            }
        }
        eq.saddle_locked = fast.saddle_clamped();
    }
}

fn active_tube_environment(world: &World) -> (bool, bool) {
    let tube_info = |kind: u32| {
        let ent = items::find_kind(world, kind)?;
        let gear = world.get::<GearItem>(ent)?;
        let spot = world.get::<Spot>(ent)?;
        let outdoors = lessons::is_outdoors(spot.at.narrow());
        let cap_on = gear.kind == items::PART_BIG_TUB_8 && items::cap_on(gear);
        Some((gear.state == items::STATE_FITTED, outdoors, cap_on))
    };
    let mut best: Option<(bool, bool, bool)> = None;
    for kind in
        [items::PART_BIG_TUB_8, items::PART_LARKSPUR_80, items::PART_BURROW_127, items::PART_MERIDIAN_8]
    {
        if let Some(info) = tube_info(kind)
            && best.is_none_or(|b| (info.1, info.0) > (b.1, b.0))
        {
            best = Some(info);
        }
    }
    best.map_or((false, true), |(_, outdoors, cap_on)| (outdoors, cap_on))
}

fn active_eyepiece_kind(world: &World, obs: &Observing) -> u32 {
    if !obs.tube.is_none()
        && let Some(ep) = items::fitted_eyepiece(world, obs.tube)
        && let Some(g) = world.get::<GearItem>(ep)
    {
        return g.kind;
    }
    for tube_kind in
        [items::PART_MERIDIAN_8, items::PART_BURROW_127, items::PART_LARKSPUR_80, items::PART_BIG_TUB_8]
    {
        if let Some(tube) = items::find_kind(world, tube_kind)
            && world.get::<GearItem>(tube).is_some_and(|g| g.state == items::STATE_FITTED)
            && let Some(ep) = items::fitted_eyepiece(world, tube)
            && let Some(g) = world.get::<GearItem>(ep)
        {
            return g.kind;
        }
    }
    items::PART_EYEPIECE_32
}

fn reset_session(world: &mut World) {
    if let Some(root) = world.only::<HouseLights>() {
        let lights = HouseLights::default();
        let doors = HouseDoors::default();
        world.insert(root, lights);
        world.insert(root, doors);
        world.insert(root, HouseToys::default());
        world.insert(root, HouseLife::default());
        world.insert(root, FieldTools::default());
        world.insert(root, Observing::default());
        world.insert(root, RigOptics::default());
        world.insert(root, RigFasteners::default());
        world.insert(root, GotoPad::default());
        world.insert(root, NightConfig::default());
        world.insert(root, WorkshopState::default());
        world.insert(root, ObservatoryProgress::default());
        world.insert(root, EqTrackAnchor::default());
        yard::set_lights(world, lights.mask);
        yard::set_shed_mode(world, lights.shed_mode);
        yard::update_doors(world, doors.open_array());
    }
    items::reset_all_gear(world);
    if let Some(place) = world.only::<Place>() {
        let mut players: Vec<Entity> = world.view::<&Aim>().map(|(e, _)| e).collect();
        players.sort_unstable();
        let spawn = Spot { at: PLAYER_SPAWN.wide(), turn: Quat::around(Vec3::Y, PLAYER_SPAWN_YAW), place };
        let legs = Legs { height: STAND_HEIGHT, eyes: STAND_EYES, walk: 2.7, step: 0.15, ..Legs::default() };
        let body = Collider {
            size: Vec3::new(0.7, STAND_HEIGHT, 0.7),
            middle: Vec3::Y * (STAND_HEIGHT * 0.5),
            form: form::CAPSULE,
            layers: layer::BODY,
        };
        for player in players {
            world.insert(player, spawn);
            world.insert(player, Walker { pitch: -0.05, ..Walker::default() });
            world.insert(player, legs);
            world.insert(player, body);
            world.insert(player, Aim::default());
        }
    }
    world.refresh::<Space>();
}

impl Rules for TelescopeRules {
    type Game = Telescope;
    const PAUSE_WHEN_EMPTY: bool = true;

    fn start(world: &mut World) {
        let _ = star_cache();
        world.register::<EqTrackAnchor>();
        let place = yard::build(world);
        for &(middle, size) in telescope_shared::patio_props::COLLIDERS {
            let spot = Spot { at: middle.wide(), place, ..Spot::default() };
            world.spawn((
                spot,
                Collider { size, form: form::BOX, layers: layer::SOLID, ..Collider::default() },
            ));
        }
        let root = Spot { at: Vec3::ZERO.wide(), place, ..Spot::default() };
        let root_e = world.spawn((
            root,
            HouseLights::default(),
            HouseDoors::default(),
            HouseToys::default(),
            Observing::default(),
            FieldTools::default(),
            RigOptics::default(),
            EqTrackAnchor::default(),
        ));
        world.insert(root_e, RigFasteners::default());
        world.insert(root_e, GotoPad::default());
        world.insert(root_e, NightConfig::default());
        world.insert(root_e, HouseLife::default());
        world.insert(root_e, WorkshopState::default());
        world.insert(root_e, ObservatoryProgress::default());
        items::spawn_gear(world, place);
        world.refresh::<Space>();
    }

    fn join(world: &mut World, _: Account) -> Entity {
        let Some(place) = world.only::<Place>() else { return Entity::NONE };
        let spot = Spot { at: PLAYER_SPAWN.wide(), turn: Quat::around(Vec3::Y, PLAYER_SPAWN_YAW), place };
        let legs = Legs { height: STAND_HEIGHT, eyes: STAND_EYES, walk: 2.7, step: 0.15, ..Legs::default() };
        let body = Collider {
            size: Vec3::new(0.7, STAND_HEIGHT, 0.7),
            middle: Vec3::Y * (STAND_HEIGHT * 0.5),
            form: form::CAPSULE,
            layers: layer::BODY,
        };
        world.spawn((spot, Walker { pitch: -0.05, ..Walker::default() }, legs, body, Aim::default()))
    }

    fn tick(world: &mut World, seconds: f32) {
        let Some(root) = world.only::<HouseLights>() else { return };
        let mut issued = world.hear::<IssuedCommand>();
        let pressed_events = world.hear::<PressedButtons>();
        issued.sort_by_key(|c| c.player);
        let mode = telescope_story::Mode::current(world);
        if let Some(player) = mode.starting(world, &issued) {
            let _ = world.hear::<EqSetupInput>();
            let _ = world.hear::<OpticsAdjustInput>();
            reset_session(world);
            telescope_story::start(world, root, player);
            // The post shares the campaign lifetime, including Begin Again.
            if let Some((id, _)) = telescope_shared::story::campaign(world) {
                let place = world.get_or_default::<Spot>(root).place;
                world.insert(
                    id,
                    Spot { at: telescope_shared::story::MAILBOX.wide(), place, ..Default::default() },
                );
                world.insert(
                    id,
                    Collider {
                        size: Vec3::new(0.48, 1.34, 0.2),
                        middle: Vec3::new(-0.11, 0.67, 0.),
                        form: form::BOX,
                        layers: layer::SOLID,
                    },
                );
            }
            world.refresh::<Space>();
            return;
        }
        mode.dispatch(world, root, &mut issued);
        let mut lights = world.get_or_default::<HouseLights>(root);
        let mut doors = world.get_or_default::<HouseDoors>(root);
        let mut toys = world.get_or_default::<HouseToys>(root);
        let mut house_life = world.get_or_default::<HouseLife>(root);
        let mut obs = world.get_or_default::<Observing>(root);
        let mut field_tools = world.get_or_default::<FieldTools>(root);
        let mut optics = world.get_or_default::<RigOptics>(root);
        let mut pad = world.get_or_default::<GotoPad>(root);
        let mut night_cfg = world.get_or_default::<NightConfig>(root);
        let mut workshop = world.get_or_default::<WorkshopState>(root);
        let mut obs_prog = world.get_or_default::<ObservatoryProgress>(root);
        let mut track_anchor = world.get_or_default::<EqTrackAnchor>(root);
        optics.spare = optics.spare.saturating_sub(1);
        if pad.plugged_in != optics.goto_plugged {
            pad.plug(optics.goto_plugged);
        }

        let prev_mask = lights.mask;
        let prev_shed_mode = lights.shed_mode;

        // Process authoritative Field Guide & GoTo pad commands emitted during `Telescope::act`.
        if issued.iter().any(|c| c.command == GuideCommand::WaitMinutes(0)) {
            let _ = world.hear::<EqSetupInput>();
            let _ = world.hear::<OpticsAdjustInput>();
            reset_session(world);
            return;
        }
        for IssuedCommand { player, command } in issued {
            match command {
                GuideCommand::StartStory
                | GuideCommand::CheckMailbox
                | GuideCommand::AcceptMission
                | GuideCommand::SignTag
                | GuideCommand::Sleep
                | GuideCommand::OrderItem(_)
                | GuideCommand::OpenParcel
                | GuideCommand::BeginAgain
                | GuideCommand::None
                | GuideCommand::WaitMinutes(0) => {}
                GuideCommand::SelectTarget(idx) => field_tools.select_target(Some(idx)),
                GuideCommand::ClearTarget => field_tools.select_target(None),
                GuideCommand::WaitMinutes(mins) => {
                    tools::advance_night(&mut lights.elapsed, mins);
                    let (outdoors, cap_on) = active_tube_environment(world);
                    optics.tick_environment_with_weather(
                        (mins as f32) * 60.0,
                        outdoors,
                        cap_on,
                        night_cfg.weather,
                    );
                }
                GuideCommand::EnableLaser => {
                    let can_laser = obs.player.is_none()
                        || world.get::<Aim>(obs.player).is_some_and(|a| a.view == VIEW_GRAB);
                    if can_laser {
                        field_tools.laser_on = true;
                    }
                }
                GuideCommand::SetGuideOpen(open) => field_tools.guide_open = open,
                GuideCommand::SetFilter(filter) => {
                    let ep_kind = active_eyepiece_kind(world, &obs);
                    optics.set_filter(ep_kind, filter);
                }
                GuideCommand::ToggleGoto => {
                    optics.plug_goto(!optics.goto_plugged);
                    pad.plug(optics.goto_plugged);
                }
                GuideCommand::SlewGoto => {
                    if optics.goto_plugged
                        && obs.player.is_none()
                        && world.get::<Aim>(player).is_some_and(|a| a.view == 0)
                    {
                        let pad_e = items::find_kind(world, items::PART_HAND_PAD).unwrap_or(root);
                        enter_eq_setup_session(world, &mut obs, &mut field_tools, player, pad_e, VIEW_PAD);
                    }
                    trigger_goto_slew(
                        world,
                        &lights,
                        &doors,
                        &house_life,
                        &field_tools,
                        night_cfg,
                        &obs,
                        &mut optics,
                        &mut pad,
                        &mut track_anchor,
                    );
                }
                GuideCommand::OpenPad => {
                    if optics.goto_plugged
                        && obs.player.is_none()
                        && world.get::<Aim>(player).is_some_and(|a| a.view == 0)
                    {
                        let pad_e = items::find_kind(world, items::PART_HAND_PAD).unwrap_or(root);
                        enter_eq_setup_session(world, &mut obs, &mut field_tools, player, pad_e, VIEW_PAD);
                    }
                }
                GuideCommand::ClosePad => {
                    if world.get::<Aim>(player).is_some_and(|a| a.view == VIEW_PAD) {
                        if let Some(mut aim_mut) = world.get_mut::<Aim>(player) {
                            aim_mut.view = 0;
                        }
                        if obs.player == player {
                            obs.player = Entity::NONE;
                            obs.tube = Entity::NONE;
                        }
                    }
                }
                GuideCommand::ConfirmAlign => {
                    if pad.plugged_in
                        && pad.screen() == PadScreen::AlignSelect
                        && pad.align_step == goto_pad::ALIGN_STEP_CENTER
                    {
                        let (cur_az, cur_alt) = active_eq_tube_az_alt(world)
                            .map_or((goto_pad::PARK_AZ_RAD, goto_pad::PARK_ALT_RAD), |(_, az, alt)| {
                                (az, alt)
                            });
                        let eq = items::eq_setup(world).unwrap_or_else(EqSetup::on_patio);
                        let lamps = lights.stray_lamps_with_life(doors.shed_closed(), &house_life)
                            + field_tools.headlamp_stray();
                        let sky = SkyState::at_site(
                            f64::from(lights.elapsed),
                            lamps,
                            lights.adapt,
                            night_cfg,
                            obs_prog.site(),
                        );
                        let aborted_off_target = optics.goto_aborted() && {
                            let actual_w = goto_pad::world_from_az_alt(cur_az, cur_alt);
                            goto_pad::ALIGN_STARS.get(pad.target_index as usize).is_some_and(|s| {
                                goto_pad::angular_separation_deg(actual_w, s.world_dir(&sky))
                                    > goto_pad::ALIGN_CONFIRM_MAX_ERR_DEG
                            })
                        };
                        if optics.goto_obstructed() || optics.goto_active || aborted_off_target {
                            pad.mark_obstructed();
                        } else {
                            let action = pad.press_key(PadKey::Enter, cur_az, cur_alt, &eq, &sky);
                            apply_pad_action(world, action, &obs, &mut optics, &mut pad, &mut track_anchor);
                        }
                    }
                }
                GuideCommand::SlewSlower | GuideCommand::SlewFaster => {
                    if !field_tools.guide_open && world.get::<Aim>(player).is_some_and(|a| a.controls_mount())
                    {
                        let rate = pad.slew_rate();
                        pad.slew_rate =
                            if command == GuideCommand::SlewSlower { rate.previous() } else { rate.next() }
                                .as_u8();
                    }
                }
                GuideCommand::PadKey(raw) => {
                    if let Some(key) = pad_key_from_u8(raw)
                        && pad.plugged_in
                    {
                        let (cur_az, cur_alt) = active_eq_tube_az_alt(world)
                            .map_or((goto_pad::PARK_AZ_RAD, goto_pad::PARK_ALT_RAD), |(_, az, alt)| {
                                (az, alt)
                            });
                        let eq = items::eq_setup(world).unwrap_or_else(EqSetup::on_patio);
                        let lamps = lights.stray_lamps_with_life(doors.shed_closed(), &house_life)
                            + field_tools.headlamp_stray();
                        let sky = SkyState::at_site(
                            f64::from(lights.elapsed),
                            lamps,
                            lights.adapt,
                            night_cfg,
                            obs_prog.site(),
                        );
                        let confirm_in_align = key == PadKey::Enter
                            && pad.screen() == PadScreen::AlignSelect
                            && pad.align_step == goto_pad::ALIGN_STEP_CENTER;
                        let aborted_off_target = confirm_in_align && optics.goto_aborted() && {
                            let actual_w = goto_pad::world_from_az_alt(cur_az, cur_alt);
                            goto_pad::ALIGN_STARS.get(pad.target_index as usize).is_some_and(|s| {
                                goto_pad::angular_separation_deg(actual_w, s.world_dir(&sky))
                                    > goto_pad::ALIGN_CONFIRM_MAX_ERR_DEG
                            })
                        };
                        if confirm_in_align
                            && (optics.goto_obstructed() || optics.goto_active || aborted_off_target)
                        {
                            pad.mark_obstructed();
                        } else {
                            let action = pad.press_key(key, cur_az, cur_alt, &eq, &sky);
                            if key == PadKey::Back
                                && pad.screen() == PadScreen::AlignSelect
                                && pad.align_step == goto_pad::ALIGN_STEP_PICK_STAR
                                && optics.goto_obstructed()
                            {
                                optics.goto_status = optics_sim::GOTO_IDLE;
                            }
                            apply_pad_action(world, action, &obs, &mut optics, &mut pad, &mut track_anchor);
                        }
                    }
                }
                GuideCommand::ToggleFlashlight => {
                    field_tools.toggle_flashlight();
                }
                GuideCommand::ToggleCompass => {
                    field_tools.toggle_compass_held();
                }
                GuideCommand::ToggleBinoculars => {
                    if house_life.binoculars_state() == BinocularsState::RaisedToEyes
                        || world.get::<Aim>(player).is_some_and(|a| a.view == VIEW_BINOS)
                    {
                        house_life.lower_binoculars();
                        if let Some(mut aim_mut) = world.get_mut::<Aim>(player) {
                            aim_mut.view = 0;
                        }
                    } else if house_life.binoculars_state() == BinocularsState::Pocketed
                        && obs.player.is_none()
                        && world.get::<Aim>(player).is_some_and(|a| a.view == 0)
                    {
                        let fwd = world
                            .get::<Spot>(player)
                            .zip(world.get::<Walker>(player))
                            .zip(world.get::<Legs>(player))
                            .map_or(-Vec3::Z, |((s, w), l)| eyes(s, w, l).turn.forward());
                        let (az, alt) = sky::angles(fwd);
                        house_life.raise_binoculars();
                        if let Some(mut aim_mut) = world.get_mut::<Aim>(player) {
                            aim_mut.az = az;
                            aim_mut.alt = alt.clamp(-4.0 * DEG, 90.0 * DEG);
                            aim_mut.view = VIEW_BINOS;
                        }
                    }
                }
                GuideCommand::StandUp => {
                    if house_life.is_seated() {
                        let was_reclined = house_life.current_seat_pose().reclined;
                        house_life.stand_up();
                        if was_reclined && let Some(mut walker) = world.get_mut::<Walker>(player) {
                            walker.pitch = 0.0;
                        }
                    }
                }
                GuideCommand::SetMoonless(moonless) => {
                    set_tools_moonless(&mut field_tools, moonless);
                    night_cfg.set_moon_mode(if moonless { MoonMode::NewMoon } else { MoonMode::Natural });
                }
                GuideCommand::SetNightPreset(raw) => {
                    let preset = NightPreset::from_u8(raw);
                    night_cfg.set_preset(preset);
                    lights.elapsed = 0.0;
                }
                GuideCommand::SetMoonMode(raw) => {
                    let mode = MoonMode::from_u8(raw);
                    night_cfg.set_moon_mode(mode);
                    set_tools_moonless(&mut field_tools, mode == MoonMode::NewMoon);
                }
                GuideCommand::SetWeather(raw) => {
                    night_cfg.set_weather_mode(WeatherMode::from_u8(raw));
                }
                GuideCommand::SetRealTonight(unix_s) => {
                    night_cfg.set_real_tonight(unix_s as f64);
                    lights.elapsed = 0.0;
                }
                GuideCommand::SetLesson(kind) => {
                    set_tools_lesson(&mut field_tools, lessons::LessonKind::from_u32(kind));
                }
                // ---- Gap #9: Shed Workbench Repair Shop, Laser Collimation & Economy ----
                GuideCommand::OpenWorkbench => {
                    if obs.player.is_none() && world.get::<Aim>(player).is_some_and(|a| a.view == 0) {
                        enter_eq_setup_session(
                            world,
                            &mut obs,
                            &mut field_tools,
                            player,
                            root,
                            VIEW_WORKBENCH,
                        );
                    }
                }
                GuideCommand::CloseWorkbench => {
                    if world.get::<Aim>(player).is_some_and(|a| a.view == VIEW_WORKBENCH) {
                        if let Some(mut aim_mut) = world.get_mut::<Aim>(player) {
                            aim_mut.view = 0;
                        }
                        if obs.player == player {
                            obs.player = Entity::NONE;
                            obs.tube = Entity::NONE;
                        }
                    }
                }
                GuideCommand::AcceptRepairTicket(id) => {
                    let seed = u64::from(workshop.day)
                        .wrapping_mul(0x9E37_79B9)
                        .wrapping_add(u64::from(workshop.completed_jobs) * 31 + 0x5445_4C45);
                    let _ = workshop.accept_job(id, seed);
                }
                GuideCommand::TurnCellBolt { bolt, tighten } => {
                    let delta = if tighten { 0.35 } else { -0.35 };
                    let _ = workshop.turn_cell_bolt(usize::from(bolt), delta);
                }
                GuideCommand::RemovePrimaryMirror => {
                    let _ = workshop.remove_primary_mirror();
                }
                GuideCommand::ReinstallPrimaryMirror => {
                    let _ = workshop.reinstall_primary_mirror();
                }
                GuideCommand::CleanPrimaryMirror => {
                    let _ = workshop.clean_primary_mirror(0.5);
                }
                GuideCommand::RelieveMirrorClips => {
                    let _ = workshop.relieve_mirror_clips(0.5);
                }
                GuideCommand::TightenFocuserTension => {
                    let _ = workshop.tighten_focuser_tension(0.5);
                }
                GuideCommand::TuneEqBacklash => {
                    let _ = workshop.tune_eq_backlash(6.0);
                }
                GuideCommand::AlignFinderBench => {
                    let err = workshop.finder_err_arcmin();
                    let len = (err[0] * err[0] + err[1] * err[1]).sqrt();
                    if len > 1e-3 {
                        let step = len.min(30.0);
                        let _ = workshop.align_finder_bench(-err[0] / len * step, -err[1] / len * step);
                    }
                }
                GuideCommand::ToggleLaserInserted => {
                    if workshop.laser_inserted {
                        workshop.remove_laser_collimator();
                    } else {
                        let _ = workshop.insert_laser_collimator();
                    }
                }
                GuideCommand::ToggleLaserPower => {
                    let _ = workshop.set_laser_on(!workshop.laser_on);
                }
                GuideCommand::TurnSecScrew { screw, dir } => {
                    let turns = match dir {
                        -2 => -0.25,
                        -1 => -0.05,
                        1 => 0.05,
                        _ => 0.25,
                    };
                    let _ = workshop.turn_secondary_screw(usize::from(screw), turns);
                }
                GuideCommand::TurnPriKnob { knob, dir } => {
                    let turns = match dir {
                        -2 => -0.25,
                        -1 => -0.05,
                        1 => 0.05,
                        _ => 0.25,
                    };
                    let _ = workshop.turn_primary_knob(usize::from(knob), turns);
                }
                GuideCommand::TakeTubeToPatio => {
                    let _ = workshop.take_to_patio_for_star_test();
                }
                GuideCommand::ReturnTubeToBench => {
                    let _ = workshop.return_tube_to_bench();
                }
                GuideCommand::RunPatioStarTest => {
                    let site_see = obs_prog.site_spec().seeing_arcsec;
                    let (alt_deg, power, focus_err_mm) = world
                        .get::<Aim>(player)
                        .filter(|a| a.view == 2 || a.view == VIEW_CAMERA)
                        .map_or((45.0, 133.3, 0.05), |a| {
                            let ep_kind = if items::is_eyepiece(a.eyepiece) {
                                a.eyepiece
                            } else {
                                items::PART_EYEPIECE_9
                            };
                            let ferr = a.focus_mm - items::best_focus_mm(ep_kind);
                            ((a.alt / DEG), a.optic().power(), ferr)
                        });
                    let _ = workshop.verify_star_test(true, alt_deg, power, focus_err_mm, site_see);
                }
                GuideCommand::CollectRepairPayout => {
                    if workshop.complete_return_and_pay().is_ok() {
                        let before = obs_prog.credits;
                        let _ = obs_prog.record_verified_repair();
                        sync_quest_credits(&mut workshop, &mut obs_prog, before);
                    }
                }
                GuideCommand::BuyUpgrade(raw) => {
                    if let Some(upgrade) = UpgradeId::from_u8(raw)
                        && let Ok(remaining) = workshop.buy_upgrade(upgrade)
                    {
                        obs_prog.credits = remaining;
                    }
                }
                // ---- Gap #11: Cooled CMOS/IR Camera, Sites & Quests ----
                GuideCommand::ToggleCameraCooler => {
                    obs_prog.set_cooler_enabled(!obs_prog.cooler_enabled);
                }
                GuideCommand::SetSensorMode(raw) => {
                    obs_prog.set_sensor_mode(SensorMode::from_u8(raw));
                }
                GuideCommand::SetCameraExposure(raw) => {
                    let preset = match raw {
                        0 => ExposurePreset::Sec2,
                        1 => ExposurePreset::Sec5,
                        2 => ExposurePreset::Sec15,
                        _ => ExposurePreset::Sec30,
                    };
                    obs_prog.set_exposure_preset(preset);
                }
                GuideCommand::ToggleCameraStack => {
                    obs_prog.set_stacking_active(!obs_prog.stacking_active);
                }
                GuideCommand::ClearCameraStack => {
                    obs_prog.reset_stack();
                }
                GuideCommand::CaptureCameraSub => {
                    let lamps = lights.stray_lamps_with_life(doors.shed_closed(), &house_life)
                        + field_tools.headlamp_stray();
                    let sky = SkyState::at_site(
                        f64::from(lights.elapsed),
                        lamps,
                        lights.adapt,
                        night_cfg,
                        obs_prog.site(),
                    );
                    let aim_now = world.get_or_default::<Aim>(player);
                    let unobstructed =
                        player == obs.player && clear_view(world, player, obs.tube, aim_now, &optics);
                    let eq_err = items::eq_setup(world).map_or(0.08, |eq| eq.polar_error_deg());
                    let before = obs_prog.credits;
                    if let Err(ObservatoryError::Observation(issue)) =
                        obs_prog.accept_sub(aim_now, &sky, unobstructed, eq_err)
                    {
                        report_observation(world, player, issue, false);
                    }
                    sync_quest_credits(&mut workshop, &mut obs_prog, before);
                }
                GuideCommand::TravelToSite(raw) => {
                    let site = SiteId::from_u8(raw);
                    // Sandbox mode: allow jumping directly to any dark-sky site immediately.
                    obs_prog.unlocked_sites_mask |= site.bit();
                    let _ = obs_prog.travel_to_site(site);
                }
                GuideCommand::UnlockSiteCredits(raw) => {
                    obs_prog.credits = workshop.credits;
                    if obs_prog.unlock_site_with_credits(SiteId::from_u8(raw)).is_ok() {
                        workshop.credits = obs_prog.credits;
                    }
                }
                GuideCommand::DebugSlewToTarget(idx) => {
                    if let Some(spec) = guide::debug_target(usize::from(idx)) {
                        let lamps = lights.stray_lamps_with_life(doors.shed_closed(), &house_life)
                            + field_tools.headlamp_stray();
                        let sky = SkyState::at_site(
                            f64::from(lights.elapsed),
                            lamps,
                            lights.adapt,
                            night_cfg,
                            obs_prog.site(),
                        );
                        let dir = guide::target_direction(spec, &sky);
                        let (az, raw_alt) = sky::angles(dir);
                        if raw_alt <= 0. {
                            report_observation(world, player, ObservationIssue::BelowHorizon, false);
                            continue;
                        }
                        let alt = raw_alt.min(89.5 * DEG);

                        let target_tube = (!obs.tube.is_none()
                            && world.get::<GearItem>(obs.tube).is_some_and(|g| items::is_tube(g.kind)))
                        .then_some(obs.tube)
                        .or_else(|| items::active_eq_tube(world).map(|(e, _)| e))
                        .or_else(|| {
                            [
                                items::PART_MERIDIAN_8,
                                items::PART_BURROW_127,
                                items::PART_LARKSPUR_80,
                                items::PART_BIG_TUB_8,
                            ]
                            .into_iter()
                            .filter_map(|k| items::find_kind(world, k))
                            .find(|&e| {
                                world.get::<GearItem>(e).is_some_and(|g| g.state == items::STATE_FITTED)
                            })
                        });

                        if let Some(tube_e) = target_tube {
                            if let Some(mut tg) = world.get_mut::<GearItem>(tube_e) {
                                tg.az = az;
                                tg.alt = alt;
                            }
                            optics.cancel_slew();
                            pad.slewing = false;
                            track_anchor.flip_slew = 0;
                            track_anchor.active = 0;

                            let on_eq = world
                                .get::<GearItem>(tube_e)
                                .and_then(|g| {
                                    (!g.parent.is_none()).then(|| world.get::<GearItem>(g.parent)).flatten()
                                })
                                .is_some_and(|p| items::is_equatorial_mount(p.kind));
                            let is_harmonic = active_eq_is_harmonic(world);
                            if on_eq
                                && let Some(eq_e) = items::eq_setup_entity(world)
                                && let Some(mut eq) = world.get_mut::<EqSetup>(eq_e)
                            {
                                let cradle_turn = if is_harmonic {
                                    items::harmonic_rig_pose(Vec3::ZERO, Quat::NONE, *eq, 0.0).cradle_turn
                                } else {
                                    items::eq_rig_pose(Vec3::ZERO, Quat::NONE, *eq, 0.0).cradle_turn
                                };
                                let (ra, dec) = items::solve_eq_angles(
                                    cradle_turn,
                                    sky::pointing(az, alt).forward(),
                                    eq.ra_angle_rad,
                                );
                                eq.ra_angle_rad = ra;
                                eq.dec_angle_rad = dec;
                                eq.ra_vel_rad_s = 0.0;
                                eq.dec_vel_rad_s = 0.0;
                            }
                            if !obs.player.is_none()
                                && obs.tube == tube_e
                                && let Some(mut aim_mut) = world.get_mut::<Aim>(obs.player)
                            {
                                aim_mut.az = az;
                                aim_mut.alt = alt;
                            }
                            items::sync_fitted_transforms(world);
                        } else if world.get::<Aim>(player).is_some_and(|a| a.view == VIEW_BINOS)
                            && let Some(mut aim_mut) = world.get_mut::<Aim>(player)
                        {
                            aim_mut.az = az;
                            aim_mut.alt = alt;
                        }
                    }
                }
            }
        }

        doors.tick(seconds);
        yard::update_doors(world, doors.open_array());
        toys.tick(seconds);
        let mut fast = world.get_or_default::<RigFasteners>(root);
        let _ = fast.step(seconds);
        sync_fasteners_to_rig(world, &fast, &mut optics);
        world.insert(root, fast);
        world.refresh::<Space>();

        // Apply tactile EQ setup controls emitted during `Telescope::act`.
        let mut eq_inputs = world.hear::<EqSetupInput>();
        eq_inputs.sort_by_key(|e| e.player);
        if let Some(eq_e) = items::eq_setup_entity(world)
            && let Some(mut eq) = world.get::<EqSetup>(eq_e).copied()
        {
            let mut changed = false;
            for inp in eq_inputs {
                if obs.player != inp.player {
                    continue;
                }
                match inp.view {
                    VIEW_EQ_LEVEL if inp.right.abs() > 1e-4 || inp.ahead.abs() > 1e-4 => {
                        let rate = 2.0 * inp.seconds;
                        eq.trim_level(-inp.ahead * rate, inp.right * rate, inp.fine);
                        changed = true;
                    }
                    VIEW_EQ_BALANCE => {
                        let key_rate = if inp.fine { 0.016 } else { 0.08 };
                        let wheel_step = if inp.fine { 0.004 } else { 0.015 };
                        let delta = -inp.ahead * key_rate * inp.seconds - inp.wheel * wheel_step;
                        if delta.abs() > 1e-6 {
                            if let Some(mut f) = world.get_mut::<RigFasteners>(root)
                                && (f.cw_locked() || f.is_target_tight(FastenerId::CwLock))
                            {
                                f.begin_loosen(FastenerId::CwLock);
                            }
                            eq.slide_cw(delta);
                            changed = true;
                        }
                        if inp.right.abs() > 1e-4 {
                            optics.slide_saddle(inp.right * 0.06 * inp.seconds, inp.fine);
                        }
                    }
                    VIEW_EQ_AIM if inp.right.abs() > 1e-4 => {
                        let speed_deg_s = if inp.fine { 6.0 } else { 32.0 };
                        eq.adjust_rough_az_deg(inp.right * speed_deg_s * inp.seconds);
                        optics.clear_polar_bump();
                        changed = true;
                    }
                    VIEW_EQ_TILT if inp.ahead.abs() > 1e-4 => {
                        let speed_deg_s = if inp.fine { 2.0 } else { 12.0 };
                        eq.adjust_latitude_deg(inp.ahead * speed_deg_s * inp.seconds);
                        optics.clear_polar_bump();
                        changed = true;
                    }
                    VIEW_EQ_POLAR if inp.right.abs() > 1e-4 || inp.ahead.abs() > 1e-4 => {
                        let speed_deg_s = if inp.fine { 0.9 } else { 6.0 };
                        let _ = eq.adjust_polar_bolt_deg(
                            inp.right * speed_deg_s * inp.seconds,
                            inp.ahead * speed_deg_s * inp.seconds,
                        );
                        optics.clear_polar_bump();
                        changed = true;
                    }
                    _ => {}
                }
            }
            if changed {
                world.insert(eq_e, eq);
            }
        }

        if !mode.sandbox()
            && let Some(condition) = world.get::<TubeCondition>(obs.tube)
        {
            condition.project(&mut optics);
        }
        // Apply R + WASD finder alignment (view == 1) and Newtonian collimation (view == 2).
        let mut opt_inputs = world.hear::<OpticsAdjustInput>();
        opt_inputs.sort_by_key(|e| e.player);
        for inp in opt_inputs {
            if obs.player != inp.player {
                continue;
            }
            if inp.view == 1 && (inp.right.abs() > 1e-4 || inp.ahead.abs() > 1e-4) {
                let rate = 3.0 * inp.seconds;
                optics.adjust_finder(inp.right * rate, inp.ahead * rate, inp.fine);
                if let Some(mut condition) = world.get_mut::<TubeCondition>(obs.tube) {
                    condition.finder_x = optics.finder_x_rad;
                    condition.finder_y = optics.finder_y_rad;
                }
            } else if mode.sandbox() && inp.view == 2 && (inp.right.abs() > 1e-4 || inp.ahead.abs() > 1e-4) {
                let rate = 4.0 * inp.seconds;
                optics.adjust_collimation(inp.right * rate, inp.ahead * rate, inp.fine);
                if let Some(mut condition) = world.get_mut::<TubeCondition>(obs.tube) {
                    condition.collim_x = optics.collim_x_arcmin;
                    condition.collim_y = optics.collim_y_arcmin;
                }
            }
        }

        // Advance the entire universe uniformly at `sky::TIME_SCALE` across every mode
        // (yard, Dobsonian observing, EQ observing, ISS passes) so Earth rotation, drift,
        // sidereal tracking, planet spins, moons, and watch clock share one exact relative speed.
        let sky_rate = if mode.clock_running(world, obs) { sky::TIME_SCALE } else { 0. };
        let has_player = !obs.player.is_none() || world.view::<&Aim>().next().is_some();
        let next_elapsed = (lights.elapsed + sky_rate * seconds).min(tools::MAX_NIGHT_ELAPSED_S);
        let actual_sky_dt = if has_player { f64::from(next_elapsed - lights.elapsed) } else { 0.0 };

        // Update active EQ setup session or optical observation / grab-aiming, sidereal tracking,
        // and auto-logging of focused targets.
        let mut camera_ticked = false;
        let mut larkspur_tracked_by_obs = false;
        if !obs.player.is_none() {
            if let Some(mut aim) = world.get::<Aim>(obs.player).copied() {
                let target_kind = world.get::<GearItem>(obs.tube).map(|g| g.kind);
                let is_tube_session = target_kind.is_some_and(items::is_tube);

                if !is_tube_session {
                    if aim.view == VIEW_EQ_POLAR {
                        field_tools.laser_on = false;
                    }
                    for ev in pressed_events.iter().filter(|e| e.player == obs.player) {
                        if matches!(ev.view, VIEW_EQ_BALANCE | VIEW_EQ_POLAR) && (ev.buttons & CLUTCH) != 0 {
                            toggle_eq_clutches(world);
                        }
                    }
                    if aim.view == VIEW_PAD && !pad.plugged_in {
                        if let Some(mut aim_mut) = world.get_mut::<Aim>(obs.player) {
                            aim_mut.view = 0;
                        }
                        obs.player = Entity::NONE;
                        obs.tube = Entity::NONE;
                    } else if aim.view == 0 {
                        obs.player = Entity::NONE;
                        obs.tube = Entity::NONE;
                    }
                } else {
                    let tube_parent_kind = world
                        .get::<GearItem>(obs.tube)
                        .and_then(|g| world.get::<GearItem>(g.parent))
                        .map(|p| p.kind);
                    let is_eq_mounted = tube_parent_kind.is_some_and(items::is_equatorial_mount);
                    let is_harmonic = tube_parent_kind.is_some_and(items::is_harmonic_mount);
                    if aim.view != 0 && aim.view != VIEW_GRAB {
                        field_tools.laser_on = false;
                    }
                    if is_eq_mounted && !is_harmonic {
                        for ev in pressed_events.iter().filter(|e| e.player == obs.player) {
                            if ev.view != 0 && ev.view != 1 && (ev.buttons & CLUTCH) != 0 {
                                toggle_eq_clutches(world);
                            }
                        }
                    }
                    let eq = items::eq_setup(world);
                    let eq_locked_now =
                        is_eq_mounted && (is_harmonic || eq.is_some_and(|e| e.clutches_locked()));
                    let eq_unbalanced_now = is_eq_mounted && eq_is_severely_unbalanced(world);
                    let tracking_now = is_eq_mounted
                        && (is_harmonic || eq.is_some_and(|e| e.is_tracking_engaged()))
                        && !eq_unbalanced_now;
                    if is_eq_mounted {
                        aim.flags |= AIM_EQ_MOUNTED;
                    } else {
                        aim.flags &= !AIM_EQ_MOUNTED;
                    }
                    if eq_locked_now {
                        aim.flags |= AIM_EQ_LOCKED;
                    } else {
                        aim.flags &= !AIM_EQ_LOCKED;
                    }
                    if tracking_now {
                        aim.flags |= AIM_TRACKING;
                    } else {
                        aim.flags &= !AIM_TRACKING;
                    }
                    if let Some(mut aim_mut) = world.get_mut::<Aim>(obs.player) {
                        aim_mut.flags = aim.flags;
                    }
                    if aim.view != 0
                        && aim.view != VIEW_GRAB
                        && tracking_now
                        && !(is_eq_mounted && optics.goto_active)
                        && let Some(eq) = eq
                    {
                        let axis = eq.polar_axis();
                        let same_aim = track_anchor.active != 0
                            && (aim.az - track_anchor.last_az).abs() < 1e-6
                            && (aim.alt - track_anchor.last_alt).abs() < 1e-6
                            && (axis - track_anchor.axis).length() < 1e-6;
                        if !same_aim {
                            track_anchor = EqTrackAnchor {
                                accum_angle_rad: 0.0,
                                axis,
                                base_az: aim.az,
                                base_alt: aim.alt,
                                last_az: aim.az,
                                last_alt: aim.alt,
                                active: 1,
                                ..track_anchor
                            };
                        }
                        track_anchor.accum_angle_rad += actual_sky_dt * sky::SIDEREAL;
                        let base_dir = sky::pointing(track_anchor.base_az, track_anchor.base_alt).forward();
                        let tracked =
                            Quat::around(axis, -(track_anchor.accum_angle_rad as f32)).turn(base_dir);
                        let (new_az, new_alt) = sky::angles(tracked);
                        let clamped_alt = new_alt.clamp(-4.0 * DEG, 90.0 * DEG);
                        aim.az = new_az;
                        aim.alt = clamped_alt;
                        track_anchor.last_az = new_az;
                        track_anchor.last_alt = clamped_alt;
                        if let Some(mut aim_mut) = world.get_mut::<Aim>(obs.player) {
                            aim_mut.az = aim.az;
                            aim_mut.alt = aim.alt;
                        }
                        larkspur_tracked_by_obs = true;
                    }
                    if is_eq_mounted && aim.view != 0 {
                        let prev_gear = world.get_or_default::<GearItem>(obs.tube);
                        if optics.goto_active
                            && (optics_sim::shortest_angle_diff(prev_gear.az, aim.az).abs() > 1e-5
                                || (aim.alt - prev_gear.alt).abs() > 1e-5)
                        {
                            optics.cancel_slew();
                            pad.slewing = false;
                            track_anchor.flip_slew = 0;
                        }
                        if aim.view != VIEW_GRAB
                            && optics_sim::check_tripod_clash(aim.az, aim.alt, true)
                            && !optics_sim::check_tripod_clash(prev_gear.az, prev_gear.alt, true)
                        {
                            aim.az = prev_gear.az;
                            aim.alt = prev_gear.alt;
                            if let Some(mut aim_mut) = world.get_mut::<Aim>(obs.player) {
                                aim_mut.az = aim.az;
                                aim_mut.alt = aim.alt;
                            }
                        }
                    }
                    if let Some(mut tube_gear) = world.get_mut::<GearItem>(obs.tube) {
                        tube_gear.az = aim.az;
                        tube_gear.alt = aim.alt;
                    }
                    if is_eq_mounted
                        && aim.view != 0
                        && let Some(eq_e) = items::eq_setup_entity(world)
                        && let Some(mut eq_mut) = world.get_mut::<EqSetup>(eq_e)
                        && (is_harmonic || eq_mut.clutches_locked() || aim.view == VIEW_GRAB)
                    {
                        let cradle_turn = if is_harmonic {
                            items::harmonic_rig_pose(Vec3::ZERO, Quat::NONE, *eq_mut, 0.0).cradle_turn
                        } else {
                            items::eq_rig_pose(Vec3::ZERO, Quat::NONE, *eq_mut, 0.0).cradle_turn
                        };
                        let (ra, dec) =
                            items::solve_eq_angles(cradle_turn, aim.tube().forward(), eq_mut.ra_angle_rad);
                        eq_mut.ra_angle_rad = ra;
                        eq_mut.dec_angle_rad = dec;
                        eq_mut.ra_vel_rad_s = 0.0;
                        eq_mut.dec_vel_rad_s = 0.0;
                    }
                    if (aim.view == 2 || aim.view == VIEW_CAMERA)
                        && let Some(ep) = items::fitted_eyepiece(world, obs.tube)
                            .or_else(|| items::fitted_camera(world, obs.tube))
                        && let Some(mut ep_gear) = world.get_mut::<GearItem>(ep)
                    {
                        ep_gear.focus_mm = aim.focus_mm;
                    }
                    world.insert(root, optics);
                    items::sync_fitted_transforms(world);
                    let site_spec = obs_prog.site_spec();
                    let lamps = lights.stray_lamps_with_life(doors.shed_closed(), &house_life)
                        + field_tools.headlamp_stray();
                    let sky = SkyState::at_site(
                        f64::from(lights.elapsed),
                        lamps,
                        lights.adapt,
                        night_cfg,
                        obs_prog.site(),
                    );
                    let unobstructed = guide::is_magnified_optic(aim.optic())
                        && clear_view(world, obs.player, obs.tube, aim, &optics);
                    if unobstructed && !aim.cap_blocked() {
                        let tube_kind = aim.tube_kind();
                        let ep_kind = if items::is_eyepiece(aim.eyepiece) {
                            aim.eyepiece
                        } else if aim.has_cmos() {
                            items::PART_CMOS_CAMERA
                        } else {
                            items::PART_EYEPIECE_32
                        };
                        let filter_shift = optics_sim::filter_focus_shift_mm(optics.filter_for(ep_kind));
                        let focus_err_mm = aim.focus_mm - filter_shift - items::best_focus_mm(ep_kind);
                        let defocus = if aim.view == 2 || aim.view == VIEW_CAMERA {
                            items::tube_defocus_arcsec(tube_kind, ep_kind, aim.focus_mm - filter_shift)
                        } else {
                            0.0
                        };
                        let before_mask = field_tools.logged_mask();
                        let _ = field_tools.check_and_log_view(aim, &optics, defocus, &sky, unobstructed);
                        let newly_logged = field_tools.logged_mask() & !before_mask;
                        if !mode.sandbox() {
                            telescope_story::observe(world, obs, aim, &sky, newly_logged);
                        } else {
                            if newly_logged != 0 {
                                let before_cr = obs_prog.credits;
                                for (i, spec) in guide::TARGETS.iter().enumerate() {
                                    if (newly_logged & (1u64 << i)) != 0 {
                                        let _ = obs_prog.record_visual_target(spec.id);
                                    }
                                }
                                let _ = obs_prog.record_messier_count(count_logged_messier(&field_tools));
                                sync_quest_credits(&mut workshop, &mut obs_prog, before_cr);
                            }
                            // Quest #3: Split ε¹ & ε² Lyrae (Double-Double) at >= 120× in calm seeing.
                            let eps_lyrae_dir = sky.to_world(sky::equatorial(281.09 * DEG, 39.64 * DEG));
                            let power = aim.optic().power();
                            let live_seeing = optics.total_seeing_with_weather(
                                aim.alt,
                                tube_kind,
                                site_spec.seeing_arcsec,
                                night_cfg.weather,
                            );
                            if defocus <= guide::MAX_LOG_DEFOCUS_ARCSEC
                                && power >= telescope_shared::astro_cam::DOUBLE_DOUBLE_MIN_POWER
                                && aim.tube().forward().dot(eps_lyrae_dir) >= das_math::cos(0.45 * DEG)
                            {
                                let before_cr = obs_prog.credits;
                                let _ = obs_prog.record_double_double_split(power, live_seeing);
                                sync_quest_credits(&mut workshop, &mut obs_prog, before_cr);
                            }
                            // Quest #6: Observe an active ISS pass or lunar transit.
                            if let Some(iss) = sky_events::iss_pass(f64::from(lights.elapsed), &sky)
                                && aim.tube().forward().dot(iss.dir) >= das_math::cos(4.0 * DEG)
                            {
                                let before_cr = obs_prog.credits;
                                let _ = obs_prog.record_iss_observation(iss.in_lunar_transit);
                                sync_quest_credits(&mut workshop, &mut obs_prog, before_cr);
                            }
                            // Gap #9: Auto-verify patio night star-test while observing at >= 100×, >= 25° alt, focused.
                            if workshop.cradle() == CradleState::OnPatioForStarTest
                                && (aim.view == 2 || aim.view == VIEW_CAMERA)
                                && power >= telescope_shared::repair_sim::STAR_TEST_MIN_MAGNIFICATION
                                && (aim.alt / DEG) >= telescope_shared::repair_sim::STAR_TEST_MIN_ALT_DEG
                                && focus_err_mm.abs()
                                    <= telescope_shared::repair_sim::STAR_TEST_MAX_FOCUS_ERR_MM
                            {
                                let _ = workshop.verify_star_test(
                                    true,
                                    aim.alt / DEG,
                                    power,
                                    focus_err_mm,
                                    live_seeing,
                                );
                            }
                        }
                    }
                    if mode.sandbox() && obs_prog.stacking_active {
                        let eq_err = eq.map_or(0.08, |eq| eq.polar_error_deg());
                        let before_cr = obs_prog.credits;
                        camera_ticked = true;
                        match obs_prog.tick_capture(seconds, aim, &sky, unobstructed, eq_err) {
                            Err(ObservatoryError::Observation(issue)) if aim.view == VIEW_CAMERA => {
                                report_observation(world, obs.player, issue, true)
                            }
                            Ok(_) => {
                                if let Some(mut notice) = world.get_mut::<ObservationNotice>(obs.player) {
                                    notice.interruption = 0;
                                }
                            }
                            _ => {}
                        }
                        sync_quest_credits(&mut workshop, &mut obs_prog, before_cr);
                    }
                    if aim.view == 0 {
                        if step_away(world, obs.player, obs.tube) {
                            obs.player = Entity::NONE;
                            obs.tube = Entity::NONE;
                        } else if let Some(mut aim_mut) = world.get_mut::<Aim>(obs.player) {
                            aim_mut.view = if aim.has_finder != 0 {
                                1
                            } else if aim.has_cmos() {
                                VIEW_CAMERA
                            } else if aim.eyepiece != 0 {
                                2
                            } else {
                                VIEW_GRAB
                            };
                        }
                    }
                }
            } else {
                obs.player = Entity::NONE;
                obs.tube = Entity::NONE;
            }
        }

        if !larkspur_tracked_by_obs {
            track_anchor.active = 0;
        }
        world.insert(root, track_anchor);

        // Real live equatorial mount physics (both classic GEM & strain-wave Harmonic):
        // GoTo slew, continuous joint-space meridian flip, unlocked gravity sag/flop & sidereal drive.
        if let Some((eq_tube, tube_gear)) = items::active_eq_tube(world)
            && !tube_gear.parent.is_none()
            && let Some(mount_kind) = world.get::<GearItem>(tube_gear.parent).map(|p| p.kind)
            && let Some(eq_e) = items::eq_setup_entity(world)
            && let Some(mut eq) = world.get::<EqSetup>(eq_e).copied()
        {
            let is_harmonic = items::is_harmonic_mount(mount_kind);
            if is_harmonic {
                eq.lock_clutches();
            }
            let tube_mass_kg = items::tube_total_mass_kg(world, eq_tube);
            let overloaded = items::is_mount_overloaded(mount_kind, tube_mass_kg);
            let cw_discs =
                if is_harmonic { Vec::new() } else { items::fitted_cw_discs(world, tube_gear.parent) };
            let severely_unbalanced = if is_harmonic {
                overloaded
            } else {
                overloaded || eq.is_severely_unbalanced_discs(tube_mass_kg, &cw_discs)
            };
            let slew_rate_deg_s = if is_harmonic {
                optics_sim::HARMONIC_GOTO_SLEW_RATE_DEG_S
            } else {
                optics_sim::EQ_GOTO_SLEW_RATE_DEG_S
            };
            let flip_rate_deg_s = if is_harmonic {
                eq_sim::HARMONIC_MERIDIAN_FLIP_MAX_RATE_DEG_S
            } else {
                eq_sim::MERIDIAN_FLIP_MAX_RATE_DEG_S
            };
            let rig_pose_for = |eq_state: EqSetup, slide_m: f32| {
                if is_harmonic {
                    items::harmonic_rig_pose(Vec3::ZERO, Quat::NONE, eq_state, slide_m)
                } else {
                    items::eq_rig_pose(Vec3::ZERO, Quat::NONE, eq_state, slide_m)
                }
            };
            let obs_view = (!obs.player.is_none())
                .then(|| world.get::<Aim>(obs.player).map(|a| a.view))
                .flatten()
                .unwrap_or(0);
            let being_grabbed = obs.tube == eq_tube && obs_view == VIEW_GRAB;
            let in_eq_balance = obs_view == VIEW_EQ_BALANCE;

            // Follow the live sky on ordinary slews. For a flip, solve the
            // destination once at predicted arrival, after the player accepts
            // the prompt, so the entire ramp stays on one continuous branch.
            let flipping = track_anchor.flip_slew != 0;
            if optics.goto_active && pad.slewing && (!flipping || track_anchor.flip_elapsed_s == 0.) {
                let elapsed = if !has_player {
                    lights.elapsed
                } else if flipping {
                    (lights.elapsed + sky_rate * track_anchor.flip_duration_s).min(tools::MAX_NIGHT_ELAPSED_S)
                } else {
                    next_elapsed
                };
                let sky = SkyState::at_site(f64::from(elapsed), 0., lights.adapt, night_cfg, obs_prog.site());
                if pad.refresh_destination(&eq, &sky) {
                    optics.goto_target_az = pad.slew_cmd_az_rad;
                    optics.goto_target_alt = pad.slew_cmd_alt_rad;
                    if flipping {
                        let target = sky::pointing(pad.slew_cmd_az_rad, pad.slew_cmd_alt_rad).forward();
                        let (ra, dec) = items::solve_eq_angles_for_pier(
                            rig_pose_for(eq, 0.).cradle_turn,
                            target,
                            pad.pier_side() == PierSide::East,
                            eq.ra_angle_rad,
                        );
                        track_anchor.flip_target_ra = ra;
                        track_anchor.flip_target_dec = dec;
                        track_anchor.flip_duration_s = eq_sim::meridian_flip_duration_with_rate_s(
                            eq.ra_angle_rad,
                            eq.dec_angle_rad,
                            ra,
                            dec,
                            flip_rate_deg_s,
                        );
                    }
                }
            }

            if optics.goto_active {
                if !is_harmonic && !eq.clutches_locked() {
                    optics.cancel_slew();
                    pad.slewing = false;
                    track_anchor.flip_slew = 0;
                } else if severely_unbalanced {
                    optics.halt_goto_unbalanced();
                    pad.mark_unbalanced();
                    track_anchor.flip_slew = 0;
                } else if track_anchor.flip_slew != 0 {
                    // Continuous joint-space meridian flip: interpolate (ra, dec) smoothly
                    // (<= 18°/s classic GEM, <= 24°/s harmonic) with zero ±π wrap discontinuities.
                    track_anchor.flip_elapsed_s += seconds;
                    let (ra, dec, arrived) = eq_sim::sample_meridian_flip_with_rate(
                        track_anchor.flip_start_ra,
                        track_anchor.flip_start_dec,
                        track_anchor.flip_target_ra,
                        track_anchor.flip_target_dec,
                        track_anchor.flip_elapsed_s,
                        track_anchor.flip_duration_s,
                        flip_rate_deg_s,
                    );
                    eq.ra_angle_rad = ra;
                    eq.dec_angle_rad = dec;
                    eq.ra_vel_rad_s = 0.0;
                    eq.dec_vel_rad_s = 0.0;
                    let rig = rig_pose_for(eq, optics.dec_slide_m);
                    let (next_az, raw_alt) = sky::angles(rig.tube_turn.forward());
                    let next_alt = raw_alt.clamp(optics_sim::GOTO_MIN_ALT_RAD, optics_sim::GOTO_MAX_ALT_RAD);
                    let rem_ra = track_anchor.flip_target_ra - ra;
                    let rem_dec = track_anchor.flip_target_dec - dec;
                    pad.slew_remaining_deg = (rem_ra * rem_ra + rem_dec * rem_dec).sqrt() / DEG;
                    if arrived {
                        optics.goto_active = false;
                        optics.goto_status = optics_sim::GOTO_ARRIVED;
                        track_anchor.flip_slew = 0;
                        if pad.slewing {
                            pad.finish_slew();
                        }
                    }
                    if let Some(mut tg) = world.get_mut::<GearItem>(eq_tube) {
                        tg.az = next_az;
                        tg.alt = next_alt;
                    }
                    if !obs.player.is_none()
                        && obs.tube == eq_tube
                        && let Some(mut aim_mut) = world.get_mut::<Aim>(obs.player)
                    {
                        aim_mut.az = next_az;
                        aim_mut.alt = next_alt;
                    }
                } else {
                    let (next_az, next_alt, arrived) = if pad.slewing {
                        pad.tick_slew_with_rate(tube_gear.az, tube_gear.alt, seconds, slew_rate_deg_s)
                    } else {
                        optics.step_slew_with_rate(tube_gear.az, tube_gear.alt, seconds, slew_rate_deg_s)
                    };
                    if optics_sim::check_tripod_clash(next_az, next_alt, true) {
                        optics.halt_goto_obstructed();
                        pad.mark_obstructed();
                        track_anchor.flip_slew = 0;
                    } else {
                        if arrived {
                            optics.goto_active = false;
                            optics.goto_status = optics_sim::GOTO_ARRIVED;
                            track_anchor.flip_slew = 0;
                        }
                        let cradle_turn = rig_pose_for(eq, 0.0).cradle_turn;
                        let (ra, dec) = items::solve_eq_angles(
                            cradle_turn,
                            sky::pointing(next_az, next_alt).forward(),
                            eq.ra_angle_rad,
                        );
                        eq.ra_angle_rad = ra;
                        eq.dec_angle_rad = dec;
                        eq.ra_vel_rad_s = 0.0;
                        eq.dec_vel_rad_s = 0.0;
                        if let Some(mut tg) = world.get_mut::<GearItem>(eq_tube) {
                            tg.az = next_az;
                            tg.alt = next_alt;
                        }
                        if !obs.player.is_none()
                            && obs.tube == eq_tube
                            && let Some(mut aim_mut) = world.get_mut::<Aim>(obs.player)
                        {
                            aim_mut.az = next_az;
                            aim_mut.alt = next_alt;
                        }
                    }
                }
            } else if !is_harmonic && !eq.clutches_locked() && !being_grabbed {
                let d_ra = eq.tick_balance_drift_discs(seconds, tube_mass_kg, &cw_discs);
                let has_finder = items::fitted_finder(world, eq_tube).is_some();
                let has_barlow = items::fitted_barlow(world, eq_tube).is_some();
                let has_ep = items::fitted_eyepiece(world, eq_tube).is_some();
                let has_bahtinov = items::fitted_bahtinov(world, eq_tube).is_some();
                let has_diag = items::fitted_diagonal(world, eq_tube).is_some();
                let has_cam = items::fitted_camera(world, eq_tube).is_some();
                let dec_nm = optics.dec_torque_nm_full(
                    tube_gear.kind,
                    has_finder,
                    has_barlow,
                    has_ep,
                    has_bahtinov,
                    has_diag,
                    has_cam,
                );
                let d_dec = eq.tick_dec_balance_drift_with_mass(seconds, dec_nm, tube_mass_kg, in_eq_balance);
                if d_ra.abs() > 1e-7 || d_dec.abs() > 1e-7 {
                    let rig = rig_pose_for(eq, optics.dec_slide_m);
                    let (new_az, new_alt) = sky::angles(rig.tube_turn.forward());
                    let clamped_alt = new_alt.clamp(-4.0 * DEG, 90.0 * DEG);
                    if let Some(mut tg) = world.get_mut::<GearItem>(eq_tube) {
                        tg.az = new_az;
                        tg.alt = clamped_alt;
                    }
                    if !obs.player.is_none()
                        && obs.tube == eq_tube
                        && let Some(mut aim_mut) = world.get_mut::<Aim>(obs.player)
                    {
                        aim_mut.az = new_az;
                        aim_mut.alt = clamped_alt;
                    }
                }
            } else if (is_harmonic || eq.is_tracking_engaged())
                && !severely_unbalanced
                && !in_eq_balance
                && !being_grabbed
                && !larkspur_tracked_by_obs
            {
                let d_ra = eq.tick_sidereal(actual_sky_dt as f32);
                if d_ra.abs() > 1e-7 {
                    let rig = rig_pose_for(eq, optics.dec_slide_m);
                    let (new_az, new_alt) = sky::angles(rig.tube_turn.forward());
                    if let Some(mut tg) = world.get_mut::<GearItem>(eq_tube) {
                        tg.az = new_az;
                        tg.alt = new_alt.clamp(-4.0 * DEG, 90.0 * DEG);
                    }
                }
            }
            world.insert(eq_e, eq);
        } else if optics.goto_active {
            optics.cancel_slew();
            pad.slewing = false;
            track_anchor.flip_slew = 0;
        }

        // Quest #2: Auto-record 3-stage EQ polar alignment when polar error < 0.15°.
        if mode.sandbox()
            && let Some(eq) = items::eq_setup(world)
            && items::active_equatorial_head(world).is_some()
        {
            let err = eq.polar_error_deg();
            if err < obs_prog.best_polar_err_deg {
                let before_cr = obs_prog.credits;
                let _ = obs_prog.record_polar_alignment_deg(err);
                sync_quest_credits(&mut workshop, &mut obs_prog, before_cr);
            }
        }

        // Persist optics, pad & track_anchor before player interactions so `items::fit_item` / `items::drop_item` see and mutate latest state.
        world.insert(root, optics);
        world.insert(root, pad);
        world.insert(root, track_anchor);

        // Process player actions in deterministic entity order.
        let mut players: Vec<Entity> = world.view::<&Aim>().map(|(e, _)| e).collect();
        players.sort_unstable();

        for player in players {
            if !mode.controls(player) {
                continue;
            }
            let aim = world.get_or_default::<Aim>(player);
            let crouched = aim.is_crouched();
            let carrying_heavy = items::carried_item(world, player)
                .and_then(|e| world.get::<GearItem>(e))
                .is_some_and(|g| items::spec(g.kind).two_handed);
            let new_h = if let Some(mut legs) = world.get_mut::<Legs>(player) {
                let target_eyes = if crouched { CROUCH_EYES } else { STAND_EYES };
                let step_eyes = ((STAND_EYES - CROUCH_EYES) / CROUCH_TRANSITION_S) * seconds;
                if (legs.eyes - target_eyes).abs() <= step_eyes {
                    legs.eyes = target_eyes;
                } else if legs.eyes > target_eyes {
                    legs.eyes -= step_eyes;
                } else {
                    legs.eyes += step_eyes;
                }
                let frac = ((STAND_EYES - legs.eyes) / (STAND_EYES - CROUCH_EYES)).clamp(0.0, 1.0);
                legs.height = STAND_HEIGHT + (CROUCH_HEIGHT - STAND_HEIGHT) * frac;
                legs.walk = if crouched {
                    CROUCH_WALK_SPEED
                } else if carrying_heavy {
                    2.0
                } else {
                    2.7
                };
                Some(legs.height)
            } else {
                None
            };
            if let Some(new_h) = new_h
                && let Some(mut col) = world.get_mut::<Collider>(player)
            {
                col.size.y = new_h;
                col.middle.y = new_h * 0.5;
            }

            if aim.view == VIEW_BINOS {
                let lamps = lights.stray_lamps_with_life(doors.shed_closed(), &house_life)
                    + field_tools.headlamp_stray();
                let sky = SkyState::at_site(
                    f64::from(lights.elapsed),
                    lamps,
                    lights.adapt,
                    night_cfg,
                    obs_prog.site(),
                );
                let clear = clear_view(world, player, player, aim, &optics);
                let _ = field_tools.check_and_log_view(aim, &optics, 0., &sky, clear);
            }

            // Process every rising-edge button press emitted by `Telescope::act` for this player
            // in exact chronological order, so multi-input catch-up ticks never drop short taps.
            for ev in pressed_events.iter().copied().filter(|e| e.player == player) {
                if ev.view == VIEW_GRAB {
                    if ev.buttons & HEADLAMP != 0 {
                        field_tools.cycle_headlamp();
                    }
                    if ev.buttons & LASER != 0 {
                        field_tools.toggle_laser();
                    }
                    continue;
                }
                if matches!(ev.view, VIEW_EQ_LEVEL | VIEW_EQ_BALANCE | VIEW_EQ_AIM | VIEW_EQ_TILT) {
                    if ev.buttons & HEADLAMP != 0 {
                        field_tools.cycle_headlamp();
                    }
                    continue;
                }
                if ev.view != 0 {
                    continue;
                }
                if world.get_or_default::<Aim>(player).view != 0 {
                    continue;
                }

                if ev.buttons & HEADLAMP != 0 {
                    field_tools.cycle_headlamp();
                }
                if ev.buttons & LASER != 0 {
                    field_tools.toggle_laser();
                }

                if ev.buttons & LEAVE != 0 {
                    if let Some(held) = items::carried_item(world, player) {
                        items::drop_item(world, player, held);
                    }
                } else if ev.buttons & REMOVE != 0 {
                    let target = inspect_target(world, player);
                    if !mode.allows_target(target.primary) {
                        continue;
                    }
                    if let Some(WorldTarget::CollimKnob(_)) = target.primary {
                        items::turn_target_knob(world, player, false);
                    } else if let Some(WorldTarget::Fastener(raw)) = target.primary
                        && let Some(id) = FastenerId::from_u8(raw)
                        && let Some(mut f) = world.get_mut::<RigFasteners>(root)
                    {
                        f.begin_loosen(id);
                    } else if let Some(action) = target.secondary {
                        items::apply_action(world, player, action);
                    }
                } else if ev.buttons & USE != 0 {
                    let target = inspect_target(world, player);
                    if !mode.allows_target(target.primary) {
                        continue;
                    }
                    match target.primary {
                        Some(WorldTarget::CollimKnob(_)) => items::turn_target_knob(world, player, true),
                        Some(WorldTarget::Curtain(idx)) => {
                            house_life.toggle_curtain(idx);
                        }
                        Some(WorldTarget::Seat(raw)) => {
                            let seat = SeatId::from_u8(raw);
                            if seat.is_seated() {
                                house_life.sit(seat);
                                let pose = seat.pose();
                                if let Some(mut spot) = world.get_mut::<Spot>(player) {
                                    spot.turn = Quat::around(Vec3::Y, -pose.facing_yaw_rad());
                                }
                                if let Some(mut walker) = world.get_mut::<Walker>(player) {
                                    walker.pitch = pose.default_pitch_rad;
                                    walker.velocity = Vec3::ZERO;
                                }
                            }
                        }
                        Some(WorldTarget::Fridge) => {
                            if house_life.fridge_open_target {
                                house_life.toggle_fridge();
                                house_life.cycle_fridge_note();
                            } else {
                                house_life.toggle_fridge();
                            }
                        }
                        Some(WorldTarget::RubberDuck) => {
                            house_life.squeeze_duck();
                        }
                        Some(WorldTarget::Binoculars) => {
                            house_life.interact_binoculars_table();
                        }
                        Some(WorldTarget::Fastener(raw)) => {
                            if let Some(id) = FastenerId::from_u8(raw)
                                && let Some(mut f) = world.get_mut::<RigFasteners>(root)
                            {
                                if id.is_lever() {
                                    f.toggle(id);
                                } else if f.get(id) < telescope_shared::fasteners::TIGHT_THRESHOLD {
                                    f.begin_tighten(id);
                                } else if !id.is_pier_bolt() {
                                    f.begin_loosen(id);
                                }
                            }
                        }
                        Some(WorldTarget::Switch(idx)) => {
                            if idx == SHED_SWITCH_INDEX {
                                lights.cycle_shed_mode();
                            } else if (idx as usize) < SWITCHES.len() {
                                lights.toggle_light(1 << idx);
                            }
                        }
                        Some(WorldTarget::Door(idx)) => {
                            doors.toggle_door(idx);
                        }
                        Some(WorldTarget::Toy(idx)) => {
                            toys.trigger_toy(idx);
                        }
                        Some(WorldTarget::Headlamp) => {
                            field_tools.toggle_headlamp_owned();
                        }
                        Some(WorldTarget::Flashlight) => {
                            field_tools.toggle_flashlight_owned();
                        }
                        Some(WorldTarget::Compass) => {
                            field_tools.toggle_compass_owned();
                        }
                        Some(WorldTarget::Workbench) => {
                            if obs.player.is_none() {
                                enter_eq_setup_session(
                                    world,
                                    &mut obs,
                                    &mut field_tools,
                                    player,
                                    root,
                                    VIEW_WORKBENCH,
                                );
                            }
                        }
                        Some(WorldTarget::Item(ItemAction::SlewGoto(hand_pad))) => {
                            if obs.player.is_none()
                                && world
                                    .get::<GearItem>(hand_pad)
                                    .is_some_and(|g| g.state == items::STATE_FITTED)
                            {
                                enter_eq_setup_session(
                                    world,
                                    &mut obs,
                                    &mut field_tools,
                                    player,
                                    hand_pad,
                                    VIEW_PAD,
                                );
                            }
                        }
                        Some(WorldTarget::Item(ItemAction::GrabTube(tube))) => {
                            if obs.player.is_none() && items::can_grab(world, tube) {
                                enter_tube_session(
                                    world,
                                    &mut obs,
                                    &mut field_tools,
                                    player,
                                    tube,
                                    VIEW_GRAB,
                                );
                            }
                        }
                        Some(WorldTarget::Item(ItemAction::LevelTripod(tripod))) => {
                            if obs.player.is_none()
                                && world
                                    .get::<GearItem>(tripod)
                                    .is_some_and(|g| g.state == items::STATE_FITTED)
                            {
                                enter_eq_setup_session(
                                    world,
                                    &mut obs,
                                    &mut field_tools,
                                    player,
                                    tripod,
                                    VIEW_EQ_LEVEL,
                                );
                            }
                        }
                        Some(WorldTarget::Item(ItemAction::BalanceEq(cw5))) => {
                            if obs.player.is_none()
                                && world.get::<GearItem>(cw5).is_some_and(|g| g.state == items::STATE_FITTED)
                            {
                                enter_eq_setup_session(
                                    world,
                                    &mut obs,
                                    &mut field_tools,
                                    player,
                                    cw5,
                                    VIEW_EQ_BALANCE,
                                );
                            }
                        }
                        Some(WorldTarget::Item(
                            act @ (ItemAction::RoughNorth(head)
                            | ItemAction::SetLatitude(head)
                            | ItemAction::PolarAlign(head)),
                        )) => {
                            let all_tight = world.get::<RigFasteners>(root).map_or_else(
                                || world.get::<RigOptics>(root).is_some_and(|o| o.are_screws_tight()),
                                |f| f.all_pier_bolts_tight(),
                            );
                            if all_tight
                                && obs.player.is_none()
                                && world.get::<GearItem>(head).is_some_and(|g| g.state == items::STATE_FITTED)
                            {
                                let target_view = match act {
                                    ItemAction::RoughNorth(_) => VIEW_EQ_AIM,
                                    ItemAction::SetLatitude(_) => VIEW_EQ_TILT,
                                    _ => VIEW_EQ_POLAR,
                                };
                                enter_eq_setup_session(
                                    world,
                                    &mut obs,
                                    &mut field_tools,
                                    player,
                                    head,
                                    target_view,
                                );
                            }
                        }
                        Some(WorldTarget::Item(ItemAction::Observe(tube))) => {
                            if obs.player.is_none() && items::can_observe(world, tube) {
                                let has_finder = items::fitted_finder(world, tube).is_some();
                                let has_ep = items::fitted_eyepiece(world, tube).is_some();
                                let has_cam = items::fitted_camera(world, tube).is_some();
                                let initial_view = match target.secondary {
                                    Some(ItemAction::Remove(sub)) => {
                                        match world.get::<GearItem>(sub).map(|g| g.kind) {
                                            Some(items::PART_CMOS_CAMERA) => VIEW_CAMERA,
                                            Some(k)
                                                if items::is_eyepiece(k) || k == items::PART_BARLOW_2X =>
                                            {
                                                if has_ep {
                                                    2
                                                } else if has_cam {
                                                    VIEW_CAMERA
                                                } else {
                                                    1
                                                }
                                            }
                                            Some(k) if items::is_finder(k) => {
                                                if has_finder {
                                                    1
                                                } else if has_cam {
                                                    VIEW_CAMERA
                                                } else {
                                                    2
                                                }
                                            }
                                            _ => {
                                                if has_cam {
                                                    VIEW_CAMERA
                                                } else if has_finder {
                                                    1
                                                } else {
                                                    2
                                                }
                                            }
                                        }
                                    }
                                    _ => {
                                        if has_cam {
                                            VIEW_CAMERA
                                        } else if has_finder {
                                            1
                                        } else {
                                            2
                                        }
                                    }
                                };
                                enter_tube_session(
                                    world,
                                    &mut obs,
                                    &mut field_tools,
                                    player,
                                    tube,
                                    initial_view,
                                );
                            }
                        }
                        Some(WorldTarget::Item(action)) => {
                            items::apply_action(world, player, action);
                        }
                        None => {
                            if house_life.is_seated() {
                                let was_reclined = house_life.current_seat_pose().reclined;
                                house_life.stand_up();
                                if was_reclined && let Some(mut walker) = world.get_mut::<Walker>(player) {
                                    walker.pitch = 0.0;
                                }
                            }
                        }
                    }
                }
            }
        }

        // Sync binoculars state if player exited VIEW_BINOS via Q in `Telescope::act`.
        if house_life.binoculars_state() == BinocularsState::RaisedToEyes
            && !world.view::<&Aim>().any(|(_, a)| a.view == VIEW_BINOS)
        {
            house_life.lower_binoculars();
        }

        // Re-read optics, pad & fasteners after player interactions and keep single-source-of-truth synced.
        optics = world.get_or_default::<RigOptics>(root);
        pad = world.get_or_default::<GotoPad>(root);
        fast = world.get_or_default::<RigFasteners>(root);
        sync_fasteners_to_rig(world, &fast, &mut optics);

        if !mode.sandbox()
            && let Some(condition) = world.get::<TubeCondition>(obs.tube)
        {
            condition.project(&mut optics);
        }

        // Walking bump against a deployed equatorial tripod shifts polar alignment slightly.
        if optics.spare == 0
            && let Some(tripod) = items::find_kind(world, items::PART_TRIPOD)
            && world.get::<GearItem>(tripod).is_some_and(|g| g.state == items::STATE_FITTED)
            && items::fitted_equatorial_head(world, tripod).is_some()
            && let Some(tripod_pos) = world.get::<Spot>(tripod).map(|s| s.at.narrow())
        {
            let mut walkers: Vec<(Entity, Vec3, Vec3)> = world
                .view::<(&Spot, &Walker, &Aim)>()
                .filter(|(_, (_, _, a))| a.view == 0)
                .map(|(e, (s, w, _))| (e, s.at.narrow(), w.velocity))
                .collect();
            walkers.sort_unstable_by_key(|(e, _, _)| *e);
            for (_, p_pos, vel) in walkers {
                let to_tripod = (tripod_pos - p_pos).along_plane(Vec3::Y);
                let dist = to_tripod.length();
                let vel_xz = vel.along_plane(Vec3::Y);
                let speed = vel_xz.length();
                if dist < 0.85
                    && speed >= optics_sim::TRIPOD_BUMP_THRESHOLD_MPS
                    && vel_xz.dot(to_tripod.direction_or(Vec3::Z)) > 0.25
                {
                    let (d_az, d_alt) = optics.apply_tripod_bump(speed);
                    if let Some(eq_e) = items::eq_setup_entity(world)
                        && let Some(mut eq) = world.get_mut::<EqSetup>(eq_e)
                    {
                        eq.adjust_polar_deg(d_az, d_alt);
                    }
                    optics.spare = 60;
                    break;
                }
            }
        }

        // Advance das_forces rigid-body physics for dropped items, carry tracking, and fitted sync.
        world.insert(root, optics);
        items::step_gear(world, seconds);

        // Advance night clock only while a player is connected, capped before
        // sunrise so idle servers never drift into washed-out daytime.
        let primary_player = if !obs.player.is_none() {
            Some(obs.player)
        } else {
            let mut first: Vec<Entity> = world.view::<&Aim>().map(|(e, _)| e).collect();
            first.sort_unstable();
            first.first().copied()
        };
        if let Some(p_ent) = primary_player
            && let Some(pos) = world.get::<Spot>(p_ent).map(|s| s.at.narrow())
        {
            let fwd = world
                .get::<Spot>(p_ent)
                .zip(world.get::<Walker>(p_ent))
                .zip(world.get::<Legs>(p_ent))
                .map_or(-Vec3::Z, |((s, w), l)| eyes(s, w, l).turn.forward());
            let zone = zone_at(pos);
            let player_indoors = matches!(
                zone,
                Zone::Living | Zone::Kitchen | Zone::Bed | Zone::Bath | Zone::Den | Zone::Shed
            );
            let _ = house_life.tick(
                HouseLifeTickInput {
                    player_pos: pos,
                    player_forward: fwd,
                    player_indoors,
                    bedroom_light_on: lights.is_on(LIGHT_BED),
                },
                seconds,
            );
            lights.elapsed = (lights.elapsed + sky_rate * seconds).min(tools::MAX_NIGHT_ELAPSED_S);
            let mut extra_exposure = field_tools.headlamp_white_exposure();
            if zone == Zone::Kitchen {
                extra_exposure = extra_exposure.max(house_life.fridge_kitchen_exposure());
            }
            extra_exposure = extra_exposure.max(house_life.neighbor_white_exposure(player_indoors));
            lights.tick_adaptation_with_extra(pos, doors.shed_closed(), extra_exposure, seconds);
            if mode.sandbox() {
                let (outdoors, cap_on) = active_tube_environment(world);
                optics.tick_environment_with_weather(seconds, outdoors, cap_on, night_cfg.weather);
            } else {
                telescope_story::update_conditions(world, obs.tube, &mut optics, seconds, night_cfg.weather);
            }
        }

        // No observing session also interrupts a partial sub. Cool exactly once per tick.
        if !camera_ticked {
            obs_prog.sub_elapsed_s = 0.;
            obs_prog.tick_cooler(seconds);
        }

        if lights.mask != prev_mask {
            yard::set_lights(world, lights.mask);
        }
        if lights.shed_mode != prev_shed_mode {
            yard::set_shed_mode(world, lights.shed_mode);
        }

        world.insert(root, lights);
        world.insert(root, doors);
        world.insert(root, toys);
        world.insert(root, house_life);
        world.insert(root, obs);
        world.insert(root, field_tools);
        world.insert(root, optics);
        world.insert(root, pad);
        world.insert(root, night_cfg);
        world.insert(root, workshop);
        world.insert(root, obs_prog);
        world.insert(root, fast);
    }

    fn leave(world: &mut World, player: Entity) {
        if let Some(root) = world.only::<Observing>() {
            let mut obs = world.get_mut::<Observing>(root).unwrap();
            if obs.player == player {
                obs.player = Entity::NONE;
                obs.tube = Entity::NONE;
            }
        }
        if let Some(held) = items::carried_item(world, player) {
            items::drop_item(world, player, held);
        }
        world.despawn(player);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use das_forces::{Mass, Moving};
    use das_game::{Lamp, new_world};
    use das_server::Rules;
    use telescope_shared::{
        house_state::{DOOR_COUNT, DoorLeaf, LIGHT_ALL, SHED_RED, SHED_WHITE, TOY_COUNT},
        tools::{HEADLAMP_OFF, NO_TARGET},
        yard::{INITIAL_DOORS, door_solid},
    };

    #[test]
    fn night_clock_pauses_when_idle_and_on_disconnect_caps_before_sunrise_and_resumes_on_rejoin() {
        const {
            assert!(TelescopeRules::MOST_PLAYERS > 1, "multiplayer star parties must stay enabled");
        }

        let mut world = new_world::<Telescope>();
        TelescopeRules::start(&mut world);
        let root = world.only::<HouseLights>().unwrap();

        // Idle server with zero players must NOT advance into morning daylight.
        for _ in 0..600 {
            TelescopeRules::tick(&mut world, 1.0);
        }
        assert_eq!(world.get::<HouseLights>(root).unwrap().elapsed, 0.0);

        // With a player joined, clock advances smoothly at unified `sky::TIME_SCALE`.
        let player = TelescopeRules::join(&mut world, Account::GUEST);
        for _ in 0..10 {
            TelescopeRules::tick(&mut world, 1.0);
        }
        let paused_at = world.get::<HouseLights>(root).unwrap().elapsed;
        let expected_10s = 10.0 * sky::TIME_SCALE;
        assert!(
            (paused_at - expected_10s).abs() < 1e-3,
            "expected {expected_10s}s at {}x, got {paused_at}",
            sky::TIME_SCALE
        );

        // When the last player leaves, the session pauses cleanly at its current timestamp
        // with zero drift while empty.
        TelescopeRules::leave(&mut world, player);
        for _ in 0..600 {
            TelescopeRules::tick(&mut world, 1.0);
        }
        assert_eq!(world.get::<HouseLights>(root).unwrap().elapsed, paused_at);

        // When a player rejoins, the clock resumes from the paused timestamp and caps before dawn.
        let rejoined = TelescopeRules::join(&mut world, Account::GUEST);
        for _ in 0..5 {
            TelescopeRules::tick(&mut world, 1.0);
        }
        let resumed = world.get::<HouseLights>(root).unwrap().elapsed;
        let expected_resumed = paused_at + 5.0 * sky::TIME_SCALE;
        assert!(
            (resumed - expected_resumed).abs() < 1e-3,
            "expected {expected_resumed}s after resume, got {resumed}"
        );

        // Long session must never drift past pre-dawn into washed-out 9 AM daylight.
        for _ in 0..8000 {
            TelescopeRules::tick(&mut world, 1.0);
        }
        assert_eq!(world.get::<HouseLights>(root).unwrap().elapsed, tools::MAX_NIGHT_ELAPSED_S);

        // Disconnecting again preserves the paused clock without resetting.
        TelescopeRules::leave(&mut world, rejoined);
        for _ in 0..60 {
            TelescopeRules::tick(&mut world, 1.0);
        }
        assert_eq!(world.get::<HouseLights>(root).unwrap().elapsed, tools::MAX_NIGHT_ELAPSED_S);
    }

    #[test]
    fn wait_minutes_zero_restarts_entire_world_and_returns_player_to_spawn() {
        let mut world = new_world::<Telescope>();
        TelescopeRules::start(&mut world);
        let root = world.only::<HouseLights>().unwrap();
        let place = world.only::<Place>().unwrap();
        let initial_lamps: Vec<(Entity, f32)> = world.view::<&Lamp>().map(|(e, l)| (e, l.strength)).collect();

        let player = TelescopeRules::join(&mut world, Account::GUEST);

        // Move player out onto the yard patio, crouched and pitched up.
        world.insert(player, Spot { at: Vec3::new(0.5, 0.035, 1.5).wide(), turn: Quat::NONE, place });
        world.get_mut::<Walker>(player).unwrap().pitch = 0.6;
        world.get_mut::<Aim>(player).unwrap().flags |= AIM_CROUCHED;

        // 1. Move gear: assemble DobBase + BigTub8 (dust cap off, slewed) + Eyepiece32 (defocused),
        //    place Tripod on uneven grass with altered EqSetup + EQHead, drop Eyepiece9 loose,
        //    and keep CW5 carried in hand.
        let base = items::find_kind(&world, items::PART_DOB_BASE).unwrap();
        let tube = items::find_kind(&world, items::PART_BIG_TUB_8).unwrap();
        let e32 = items::find_kind(&world, items::PART_EYEPIECE_32).unwrap();
        let e9 = items::find_kind(&world, items::PART_EYEPIECE_9).unwrap();
        let tripod = items::find_kind(&world, items::PART_TRIPOD).unwrap();
        let eq_head = items::find_kind(&world, items::PART_EQ_HEAD).unwrap();
        let cw5 = items::find_kind(&world, items::PART_CW5).unwrap();

        assert!(items::pick_up(&mut world, player, base));
        assert!(items::place_base(&mut world, player, base, Vec3::new(-0.8, 0.035, 0.4), 0.7));
        assert!(items::pick_up(&mut world, player, tube));
        assert!(items::fit_item(&mut world, player, tube, base));
        assert!(items::toggle_cap(&mut world, tube));
        assert!(!items::tube_cap_on(&world, tube));
        {
            let mut tg = world.get_mut::<GearItem>(tube).unwrap();
            tg.az = 1.25;
            tg.alt = 0.65;
        }
        assert!(items::pick_up(&mut world, player, e32));
        assert!(items::fit_item(&mut world, player, e32, tube));
        world.get_mut::<GearItem>(e32).unwrap().focus_mm = 31.5;

        assert!(items::pick_up(&mut world, player, tripod));
        assert!(items::place_base(&mut world, player, tripod, Vec3::new(3.6, 0.0, 1.5), 0.3));
        {
            let mut eq = world.get_mut::<EqSetup>(tripod).unwrap();
            eq.slide_cw(0.08);
            eq.adjust_polar(2.0, -1.5, false);
            eq.lock_clutches();
        }
        assert_ne!(items::eq_setup(&world), Some(EqSetup::on_patio()));
        assert!(items::pick_up(&mut world, player, eq_head));
        assert!(items::fit_item(&mut world, player, eq_head, tripod));

        assert!(items::pick_up(&mut world, player, e9));
        assert!(items::drop_item(&mut world, player, e9));
        assert!(items::pick_up(&mut world, player, cw5));

        // 2. Flip light switches off, change shed mode to red, and sync physical lamps.
        {
            let mut lights = world.get_mut::<HouseLights>(root).unwrap();
            lights.mask = 0;
            lights.shed_mode = SHED_RED;
            lights.adapt = 0.92;
        }
        yard::set_lights(&mut world, 0);
        yard::set_shed_mode(&mut world, SHED_RED);

        // 3. Toggle all 7 doors and trigger all 7 house toys.
        {
            let mut doors = world.get_mut::<HouseDoors>(root).unwrap();
            for i in 0..DOOR_COUNT {
                doors.toggle_door(i);
            }
            let mut toys = world.get_mut::<HouseToys>(root).unwrap();
            for i in 0..TOY_COUNT {
                toys.trigger_toy(i);
            }
        }

        // 4. Take headlamp, cycle it on, enable laser, open guide, select & log a target.
        {
            let mut ft = world.get_mut::<FieldTools>(root).unwrap();
            ft.take_headlamp();
            ft.cycle_headlamp();
            ft.toggle_laser();
            ft.toggle_guide();
            ft.select_target(Some(3));
            assert!(ft.set_logged(3));
            assert_eq!(ft.logged_count(), 1);
        }

        // 5. Enter active observing state and advance the night clock & door/toy/physics ticks.
        {
            let mut obs = world.get_mut::<Observing>(root).unwrap();
            obs.player = player;
            obs.tube = tube;
        }
        world.get_mut::<Aim>(player).unwrap().view = VIEW_GRAB;
        for _ in 0..30 {
            TelescopeRules::tick(&mut world, 1.0 / 30.0);
        }
        tools::advance_night(&mut world.get_mut::<HouseLights>(root).unwrap().elapsed, 45);
        assert!(world.get::<HouseLights>(root).unwrap().elapsed > 2700.0);
        assert_ne!(world.get::<HouseDoors>(root).unwrap().open_array(), INITIAL_DOORS);
        assert_eq!(world.get::<Observing>(root).unwrap().player, player);

        // Issue explicit "Restart World" command (`GuideCommand::WaitMinutes(0)`).
        world.tell(IssuedCommand { player, command: GuideCommand::WaitMinutes(0) });
        TelescopeRules::tick(&mut world, 1.0 / 60.0);

        // Verify all 11 gear items are parked at shed home with pristine state and colliders.
        for kind in 0..items::PART_COUNT as u32 {
            let e = items::find_kind(&world, kind).expect("gear part missing");
            let item = *world.get::<GearItem>(e).unwrap();
            let spot = *world.get::<Spot>(e).unwrap();
            let part = items::spec(kind);
            assert_eq!(item.state, items::STATE_HOME, "part {kind} state");
            assert_eq!(item.holder, Entity::NONE, "part {kind} holder");
            assert_eq!(item.parent, Entity::NONE, "part {kind} parent");
            assert_eq!(item.az, 0.0, "part {kind} az");
            assert_eq!(item.alt, 0.0, "part {kind} alt");
            assert_eq!(item.focus_mm, part.best_focus_mm, "part {kind} focus_mm");
            assert_eq!(items::cap_on(&item), kind == items::PART_BIG_TUB_8, "part {kind} cap");
            assert_eq!(item.spare, if kind == items::PART_BIG_TUB_8 { items::CAP_ON } else { 0 });
            assert!(spot.at.narrow().distance(part.home_at) < 1e-5, "part {kind} home_at");
            assert!(spot.turn.dot(part.home_turn).abs() > 0.9999, "part {kind} home_turn");
            assert!(!world.has::<Mass>(e) && !world.has::<Moving>(e), "part {kind} kinematic");
        }
        assert_eq!(items::eq_setup(&world), Some(EqSetup::on_patio()));

        // Verify lights, physical lamps, doors, door colliders, toys, tools, and observing.
        let lights = *world.get::<HouseLights>(root).unwrap();
        assert_eq!(lights, HouseLights::default());
        assert_eq!(lights.mask, LIGHT_ALL);
        assert_eq!(lights.shed_mode, SHED_WHITE);
        assert_eq!(lights.elapsed, 0.0);
        for (lamp_e, expected_strength) in initial_lamps {
            let actual = world.get::<Lamp>(lamp_e).unwrap().strength;
            assert!(
                (actual - expected_strength).abs() < 1e-5,
                "lamp {lamp_e:?} strength expected {expected_strength}, got {actual}"
            );
        }

        let doors = *world.get::<HouseDoors>(root).unwrap();
        assert_eq!(doors, HouseDoors::default());
        assert_eq!(doors.open_array(), INITIAL_DOORS);
        for (_, (leaf, spot)) in world.view::<(&DoorLeaf, &Spot)>() {
            let expected = door_solid(leaf.index as usize, INITIAL_DOORS[leaf.index as usize]);
            assert!(spot.at.narrow().distance(expected.middle) < 1e-5, "door {} collider", leaf.index);
        }

        assert_eq!(*world.get::<HouseToys>(root).unwrap(), HouseToys::default());

        let ft = *world.get::<FieldTools>(root).unwrap();
        assert_eq!(ft, FieldTools::default());
        assert!(!ft.headlamp_owned);
        assert_eq!(ft.headlamp_mode, HEADLAMP_OFF);
        assert!(!ft.laser_on);
        assert!(!ft.guide_open);
        assert_eq!(ft.selected_target, NO_TARGET);
        assert_eq!(ft.logged_count(), 0);

        let obs = *world.get::<Observing>(root).unwrap();
        assert_eq!(obs, Observing::default());

        // Connected player is cleanly returned to PLAYER_SPAWN / PLAYER_SPAWN_YAW standing up.
        let player_spot = *world.get::<Spot>(player).unwrap();
        let expected_turn = Quat::around(Vec3::Y, PLAYER_SPAWN_YAW);
        assert!(player_spot.at.narrow().distance(PLAYER_SPAWN) < 1e-5);
        assert!(player_spot.turn.dot(expected_turn).abs() > 0.9999);
        assert_eq!(*world.get::<Aim>(player).unwrap(), Aim::default());
        assert!((world.get::<Walker>(player).unwrap().pitch - (-0.05)).abs() < 1e-6);
        assert_eq!(world.get::<Legs>(player).unwrap().eyes, STAND_EYES);
        assert_eq!(world.get::<Collider>(player).unwrap().size.y, STAND_HEIGHT);
    }

    #[test]
    fn unified_time_scale_governs_yard_dob_iss_and_eq_tracking_in_lockstep() {
        let mut world = new_world::<Telescope>();
        TelescopeRules::start(&mut world);
        let root = world.only::<HouseLights>().unwrap();
        let player = TelescopeRules::join(&mut world, Account::GUEST);

        // 0. On foot in the yard advances at unified sky::TIME_SCALE.
        let t_yard0 = world.get::<HouseLights>(root).unwrap().elapsed;
        for _ in 0..60 {
            TelescopeRules::tick(&mut world, 1.0 / 60.0);
        }
        let dt_yard = world.get::<HouseLights>(root).unwrap().elapsed - t_yard0;
        assert!(
            (dt_yard - sky::TIME_SCALE).abs() < 1e-3,
            "yard must advance sky at TIME_SCALE ({}x), got {dt_yard}",
            sky::TIME_SCALE
        );

        // Assemble Dobsonian on patio and observe through 32 mm eyepiece.
        let base = items::find_kind(&world, items::PART_DOB_BASE).unwrap();
        let tube = items::find_kind(&world, items::PART_BIG_TUB_8).unwrap();
        let e32 = items::find_kind(&world, items::PART_EYEPIECE_32).unwrap();
        assert!(items::pick_up(&mut world, player, base));
        assert!(items::place_base(&mut world, player, base, Vec3::new(0.0, 0.035, 0.0), 0.0));
        assert!(items::pick_up(&mut world, player, tube));
        assert!(items::fit_item(&mut world, player, tube, base));
        assert!(items::toggle_cap(&mut world, tube));
        assert!(items::pick_up(&mut world, player, e32));
        assert!(items::fit_item(&mut world, player, e32, tube));

        {
            let mut obs = world.get_mut::<Observing>(root).unwrap();
            obs.player = player;
            obs.tube = tube;
        }
        {
            let mut aim = world.get_mut::<Aim>(player).unwrap();
            aim.view = 2;
            aim.eyepiece = items::PART_EYEPIECE_32;
            aim.az = 180.0 * DEG;
            aim.alt = 45.0 * DEG;
        }

        // 1. Observing at Dobsonian advances lights.elapsed at unified sky::TIME_SCALE!
        let t0 = world.get::<HouseLights>(root).unwrap().elapsed;
        for _ in 0..60 {
            TelescopeRules::tick(&mut world, 1.0 / 60.0);
        }
        let dt_dob = world.get::<HouseLights>(root).unwrap().elapsed - t0;
        assert!(
            (dt_dob - sky::TIME_SCALE).abs() < 1e-3,
            "observing at Dobsonian must advance sky at TIME_SCALE ({}x), got {dt_dob}",
            sky::TIME_SCALE
        );
        let expected_drift_arcsec =
            (f64::from(sky::TIME_SCALE) * sky::SIDEREAL * (180.0 / std::f64::consts::PI) * 3600.0) as f32;
        let drift_arcsec =
            (f64::from(dt_dob) * sky::SIDEREAL * (180.0 / std::f64::consts::PI) * 3600.0) as f32;
        assert!(
            (drift_arcsec - expected_drift_arcsec).abs() < 0.5,
            "expected ~{expected_drift_arcsec:.2}\"/s drift, got {drift_arcsec:.2}\""
        );

        // 2. Active ISS pass also runs at the exact same unified sky::TIME_SCALE (no special-case slowdown)!
        world.get_mut::<HouseLights>(root).unwrap().elapsed = (sky_events::ISS_PASS_2_PEAK_S - 0.5) as f32;
        let t_iss0 = world.get::<HouseLights>(root).unwrap().elapsed;
        for _ in 0..60 {
            TelescopeRules::tick(&mut world, 1.0 / 60.0);
        }
        let dt_iss = world.get::<HouseLights>(root).unwrap().elapsed - t_iss0;
        assert!(
            (dt_iss - sky::TIME_SCALE).abs() < 0.01,
            "active ISS pass must advance at unified TIME_SCALE ({}x), got {dt_iss}",
            sky::TIME_SCALE
        );

        // 3. Polar-aligned locked EQ mount tracks sky::TIME_SCALE * SIDEREAL in lockstep so target stays centered!
        world.get_mut::<HouseLights>(root).unwrap().elapsed = 600.0;
        let tripod = items::find_kind(&world, items::PART_TRIPOD).unwrap();
        let eq_head = items::find_kind(&world, items::PART_EQ_HEAD).unwrap();
        let cw5 = items::find_kind(&world, items::PART_CW5).unwrap();
        let larkspur = items::find_kind(&world, items::PART_LARKSPUR_80).unwrap();
        assert!(items::pick_up(&mut world, player, tripod));
        assert!(items::place_base(&mut world, player, tripod, Vec3::new(1.5, 0.035, 0.0), 0.0));
        assert!(items::pick_up(&mut world, player, eq_head));
        assert!(items::fit_item(&mut world, player, eq_head, tripod));
        assert!(items::pick_up(&mut world, player, cw5));
        assert!(items::fit_item(&mut world, player, cw5, eq_head));
        assert!(items::pick_up(&mut world, player, larkspur));
        assert!(items::fit_item(&mut world, player, larkspur, eq_head));
        {
            let mut eq = world.get_mut::<EqSetup>(tripod).unwrap();
            eq.level_x_deg = 0.0;
            eq.level_z_deg = 0.0;
            eq.polar_az_err_deg = 0.0;
            eq.polar_alt_err_deg = 0.0;
            eq.lock_clutches();
            assert!(eq.polar_error_deg() < 1e-4);
        }
        {
            let mut obs = world.get_mut::<Observing>(root).unwrap();
            obs.player = player;
            obs.tube = larkspur;
        }
        {
            let mut aim = world.get_mut::<Aim>(player).unwrap();
            aim.view = 2;
            aim.flags = AIM_LARKSPUR | AIM_TRACKING;
            aim.az = 120.0 * DEG;
            aim.alt = 40.0 * DEG;
        }
        let dir0 = world.get::<Aim>(player).unwrap().tube().forward();
        let t_eq0 = world.get::<HouseLights>(root).unwrap().elapsed;
        for _ in 0..180 {
            TelescopeRules::tick(&mut world, 1.0 / 60.0);
        }
        let dt_eq = f64::from(world.get::<HouseLights>(root).unwrap().elapsed - t_eq0);
        let expected_eq_dt = f64::from(3.0 * sky::TIME_SCALE);
        assert!(
            (dt_eq - expected_eq_dt).abs() < 1e-2,
            "expected {expected_eq_dt}s sky elapsed in 3s at {}x, got {dt_eq}",
            sky::TIME_SCALE
        );
        let expected_dir = Quat::around(EqSetup::true_ncp(), -(dt_eq * sky::SIDEREAL) as f32).turn(dir0);
        let actual_dir = world.get::<Aim>(player).unwrap().tube().forward();
        let sep_arcsec =
            das_math::atan2(actual_dir.cross(expected_dir).length(), actual_dir.dot(expected_dir)) / DEG
                * 3600.0;
        assert!(
            sep_arcsec < 0.25,
            "polar-aligned locked EQ mount must track TIME_SCALE sky rotation dead-center: sep={sep_arcsec:.4}\" dt_eq={dt_eq:.6} actual={actual_dir:?} expected={expected_dir:?} aim={:?}",
            world.get::<Aim>(player)
        );
    }

    #[test]
    fn wave18a_server_goto_balance_rejection_smooth_meridian_flip_and_weather_command() {
        let mut world = new_world::<Telescope>();
        TelescopeRules::start(&mut world);
        let root = world.only::<HouseLights>().unwrap();
        let player = TelescopeRules::join(&mut world, Account::GUEST);

        // 1. GuideCommand::SetWeather(0..=3) updates replicated NightConfig and drives dew buildup.
        world.tell(IssuedCommand { player, command: GuideCommand::SetWeather(3) });
        TelescopeRules::tick(&mut world, 1.0 / 60.0);
        assert_eq!(world.get::<NightConfig>(root).unwrap().weather_mode(), WeatherMode::Poor);

        // 2. Mount Tripod -> EQHead -> Meridian 8 + diagonal + eyepiece + HandPad with only 1 CW!
        let tripod = items::find_kind(&world, items::PART_TRIPOD).unwrap();
        let eq_head = items::find_kind(&world, items::PART_EQ_HEAD).unwrap();
        let cw1 = items::find_kind(&world, items::PART_CW5).unwrap();
        let cw2 = items::find_kind(&world, items::PART_CW5_2).unwrap();
        let meridian = items::find_kind(&world, items::PART_MERIDIAN_8).unwrap();
        let hand_pad = items::find_kind(&world, items::PART_HAND_PAD).unwrap();

        assert!(items::pick_up(&mut world, player, tripod));
        assert!(items::place_base(&mut world, player, tripod, Vec3::new(0.0, 0.035, 0.0), 0.0));
        assert!(items::pick_up(&mut world, player, eq_head));
        assert!(items::fit_item(&mut world, player, eq_head, tripod));
        assert!(items::pick_up(&mut world, player, cw1));
        assert!(items::fit_item(&mut world, player, cw1, eq_head));
        assert!(items::pick_up(&mut world, player, meridian));
        assert!(items::fit_item(&mut world, player, meridian, eq_head));
        assert!(items::pick_up(&mut world, player, hand_pad));
        assert!(items::fit_item(&mut world, player, hand_pad, eq_head));

        // Level & polar-align EQ head, slide 1 CW all the way to CW_MAX_POS_M (still severely unbalanced!).
        {
            let mut eq = world.get_mut::<EqSetup>(tripod).unwrap();
            eq.level_x_deg = 0.0;
            eq.level_z_deg = 0.0;
            eq.polar_az_err_deg = 0.0;
            eq.polar_alt_err_deg = 0.0;
            eq.set_cw_pos(eq_sim::CW_MAX_POS_M);
            eq.lock_clutches();
        }
        {
            let mut pad = world.get_mut::<GotoPad>(root).unwrap();
            pad.allow_unaligned_goto = true;
            pad.pier_side = goto_pad::PIER_WEST;
        }
        {
            let mut tg = world.get_mut::<GearItem>(meridian).unwrap();
            tg.az = 135.0 * DEG;
            tg.alt = 45.0 * DEG;
        }
        {
            let mut ft = world.get_mut::<FieldTools>(root).unwrap();
            let (m45_idx, _) = guide::find_target("M45").unwrap();
            ft.select_target(Some(m45_idx));
        }

        // Request GoTo while Meridian 8 only has 1 CW -> REJECTED with GOTO_UNBALANCED & Notice::Unbalanced!
        world.tell(IssuedCommand { player, command: GuideCommand::SlewGoto });
        TelescopeRules::tick(&mut world, 1.0 / 60.0);
        assert_eq!(world.get::<RigOptics>(root).unwrap().goto_status, optics_sim::GOTO_UNBALANCED);
        assert!(!world.get::<RigOptics>(root).unwrap().goto_active);
        assert_eq!(world.get::<GotoPad>(root).unwrap().notice(), goto_pad::PadNotice::Unbalanced);

        // Close pad, add 2nd 5 kg CW and slide to ideal 2-CW balance!
        world.tell(IssuedCommand { player, command: GuideCommand::ClosePad });
        TelescopeRules::tick(&mut world, 1.0 / 60.0);
        assert!(items::pick_up(&mut world, player, cw2));
        assert!(items::fit_item(&mut world, player, cw2, eq_head));
        let mass = items::tube_total_mass_kg(&world, meridian);
        {
            let mut eq = world.get_mut::<EqSetup>(tripod).unwrap();
            eq.set_cw_pos(EqSetup::ideal_cw_pos(mass, 2));
            eq.lock_clutches();
        }

        // 3. Trigger an actual server-driven continuous joint-space Meridian Flip!
        let cradle_turn =
            items::eq_rig_pose(Vec3::ZERO, Quat::NONE, *world.get::<EqSetup>(tripod).unwrap(), 0.0)
                .cradle_turn;
        let flip_az = 185.0 * DEG;
        let flip_alt = 55.0 * DEG;
        let (start_ra, start_dec) = items::solve_eq_angles_for_pier(
            cradle_turn,
            sky::pointing(flip_az, flip_alt).forward(),
            false,
            -80.0 * DEG,
        );
        {
            let mut eq = world.get_mut::<EqSetup>(tripod).unwrap();
            eq.ra_angle_rad = start_ra;
            eq.dec_angle_rad = start_dec;
            eq.lock_clutches();
        }
        {
            let mut tg = world.get_mut::<GearItem>(meridian).unwrap();
            tg.az = flip_az;
            tg.alt = flip_alt;
        }
        {
            let mut pad = world.get_mut::<GotoPad>(root).unwrap();
            pad.screen = goto_pad::SCREEN_MERIDIAN_FLIP;
            pad.pier_side = goto_pad::PIER_WEST;
            pad.pending_pier_side = goto_pad::PIER_EAST;
            pad.slew_cmd_az_rad = flip_az;
            pad.slew_cmd_alt_rad = flip_alt;
        }
        // Confirm meridian flip via PadKey::Enter!
        world.tell(IssuedCommand {
            player,
            command: GuideCommand::PadKey(telescope_shared::pad_key_to_u8(PadKey::Enter)),
        });
        TelescopeRules::tick(&mut world, 1.0 / 60.0);
        assert!(world.get::<RigOptics>(root).unwrap().goto_active, "balanced Meridian 8 flip must start");
        assert_eq!(world.get::<EqTrackAnchor>(root).unwrap().flip_slew, 1);

        let mut prev_eq = *world.get::<EqSetup>(tripod).unwrap();
        let mut prev_dir = items::eq_rig_pose(Vec3::ZERO, Quat::NONE, prev_eq, 0.0).tube_turn.forward();
        let mut ticks = 0_u32;
        while world.get::<RigOptics>(root).unwrap().goto_active && ticks < 1500 {
            TelescopeRules::tick(&mut world, 1.0 / 60.0);
            ticks += 1;
            let cur_eq = *world.get::<EqSetup>(tripod).unwrap();
            let cur_dir = items::eq_rig_pose(Vec3::ZERO, Quat::NONE, cur_eq, 0.0).tube_turn.forward();
            let joint_jump_deg = ((cur_eq.ra_angle_rad - prev_eq.ra_angle_rad)
                .hypot(cur_eq.dec_angle_rad - prev_eq.dec_angle_rad))
                / DEG;
            let sky_jump_deg = das_math::acos(prev_dir.dot(cur_dir).clamp(-1.0, 1.0)) / DEG;
            assert!(joint_jump_deg < 2.0, "tick {ticks} joint jump {joint_jump_deg:.3}° >= 2°");
            assert!(sky_jump_deg < 2.0, "tick {ticks} sky jump {sky_jump_deg:.3}° >= 2°");
            prev_eq = cur_eq;
            prev_dir = cur_dir;
        }
        assert!(!world.get::<RigOptics>(root).unwrap().goto_active, "meridian flip must finish within 25s");
        assert_eq!(world.get::<RigOptics>(root).unwrap().goto_status, optics_sim::GOTO_ARRIVED);
        assert!(prev_eq.ra_angle_rad > 0.0, "flip must finish on opposite (East) pier side");
        let target_dir = sky::pointing(flip_az, flip_alt).forward();
        let final_err_deg = das_math::acos(prev_dir.dot(target_dir).clamp(-1.0, 1.0)) / DEG;
        assert!(final_err_deg < 0.1, "flip final pointing error {final_err_deg:.4}°");
    }

    #[test]
    fn wave19_server_harmonic_zero_cw_goto_tracking_flip_and_multidisc_gem_balance() {
        let mut world = new_world::<Telescope>();
        TelescopeRules::start(&mut world);
        let root = world.only::<HouseLights>().unwrap();
        let player = TelescopeRules::join(&mut world, Account::GUEST);

        let tripod = items::find_kind(&world, items::PART_TRIPOD).unwrap();
        let harmonic = items::find_kind(&world, items::PART_HARMONIC_HEAD).unwrap();
        let meridian = items::find_kind(&world, items::PART_MERIDIAN_8).unwrap();
        let cmos = items::find_kind(&world, items::PART_CMOS_CAMERA).unwrap();
        let hand_pad = items::find_kind(&world, items::PART_HAND_PAD).unwrap();

        // 1. Assemble Tripod -> Helios AM5 Harmonic Mount -> Meridian 8 + CMOS + HandPad with 0 CWs!
        assert!(items::pick_up(&mut world, player, tripod));
        assert!(items::place_base(&mut world, player, tripod, Vec3::new(0.0, 0.035, 0.0), 0.0));
        assert!(items::pick_up(&mut world, player, harmonic));
        assert!(items::fit_item(&mut world, player, harmonic, tripod));
        assert!(items::pick_up(&mut world, player, meridian));
        assert!(items::fit_item(&mut world, player, meridian, harmonic));
        assert!(items::pick_up(&mut world, player, cmos));
        assert!(items::fit_item(&mut world, player, cmos, meridian));
        assert!(items::pick_up(&mut world, player, hand_pad));
        assert!(items::fit_item(&mut world, player, hand_pad, harmonic));
        assert_eq!(items::fitted_cw_count(&world, harmonic), 0);

        // Polar-align harmonic mount & intentionally leave RigFasteners clutches at 0 to verify self-locking!
        {
            let mut eq = world.get_mut::<EqSetup>(tripod).unwrap();
            eq.level_x_deg = 0.0;
            eq.level_z_deg = 0.0;
            eq.polar_az_err_deg = 0.0;
            eq.polar_alt_err_deg = 0.0;
            eq.unlock_clutches();
        }
        {
            let mut fast = world.get_mut::<RigFasteners>(root).unwrap();
            fast.set_immediate(FastenerId::ClutchRa, false);
            fast.set_immediate(FastenerId::ClutchDec, false);
        }
        {
            let mut pad = world.get_mut::<GotoPad>(root).unwrap();
            pad.allow_unaligned_goto = true;
            pad.pier_side = goto_pad::PIER_WEST;
        }
        {
            let mut tg = world.get_mut::<GearItem>(meridian).unwrap();
            tg.az = 135.0 * DEG;
            tg.alt = 45.0 * DEG;
        }
        {
            let mut ft = world.get_mut::<FieldTools>(root).unwrap();
            let (m45_idx, _) = guide::find_target("M45").unwrap();
            ft.select_target(Some(m45_idx));
        }

        // Tick once -> strain-wave harmonic self-locks with zero gravity flop!
        let ra_before = world.get::<EqSetup>(tripod).unwrap().ra_angle_rad;
        TelescopeRules::tick(&mut world, 1.0 / 60.0);
        let eq_after = *world.get::<EqSetup>(tripod).unwrap();
        assert!(eq_after.clutches_locked(), "harmonic gears must stay self-locked");
        assert!(
            (eq_after.ra_angle_rad - ra_before).abs() < 0.01,
            "harmonic mount must have zero gravity flop"
        );

        // 2. Request GoTo on Meridian 8 + CMOS with ZERO counterweights -> succeeds (never GOTO_UNBALANCED)!
        world.tell(IssuedCommand { player, command: GuideCommand::SlewGoto });
        TelescopeRules::tick(&mut world, 1.0 / 60.0);
        assert_eq!(world.get::<RigOptics>(root).unwrap().goto_status, optics_sim::GOTO_SLEWING);
        assert!(world.get::<RigOptics>(root).unwrap().goto_active);

        // Step GoTo to arrival & measure slew rate (~24°/s).
        let az0 = world.get::<GearItem>(meridian).unwrap().az;
        let alt0 = world.get::<GearItem>(meridian).unwrap().alt;
        TelescopeRules::tick(&mut world, 0.25);
        let az1 = world.get::<GearItem>(meridian).unwrap().az;
        let alt1 = world.get::<GearItem>(meridian).unwrap().alt;
        let moved_deg = (optics_sim::shortest_angle_diff(az0, az1).hypot(alt1 - alt0)) / DEG;
        assert!(
            moved_deg > 5.0 && moved_deg <= 6.2,
            "harmonic GoTo must slew at ~24°/s (~6° per 0.25s), moved {moved_deg:.2}°"
        );

        let mut slew_ticks = 0_u32;
        while world.get::<RigOptics>(root).unwrap().goto_active && slew_ticks < 600 {
            TelescopeRules::tick(&mut world, 1.0 / 60.0);
            slew_ticks += 1;
        }
        assert_eq!(world.get::<RigOptics>(root).unwrap().goto_status, optics_sim::GOTO_ARRIVED);

        // Close pad, enter VIEW_CAMERA observation -> AIM_EQ_MOUNTED | AIM_EQ_LOCKED | AIM_TRACKING all set
        // and sidereal tracking holds target dead-center with 0 CWs!
        world.tell(IssuedCommand { player, command: GuideCommand::ClosePad });
        TelescopeRules::tick(&mut world, 1.0 / 60.0);
        {
            let mut obs = world.get_or_default::<Observing>(root);
            let mut ft = world.get_or_default::<FieldTools>(root);
            enter_tube_session(&mut world, &mut obs, &mut ft, player, meridian, VIEW_CAMERA);
            world.insert(root, obs);
            world.insert(root, ft);
        }
        let aim_init = *world.get::<Aim>(player).unwrap();
        assert!(aim_init.is_eq_mounted() && aim_init.is_eq_locked() && aim_init.is_tracking());

        {
            let mut aim = world.get_mut::<Aim>(player).unwrap();
            aim.az = 120.0 * DEG;
            aim.alt = 40.0 * DEG;
        }
        let dir0 = world.get::<Aim>(player).unwrap().tube().forward();
        let t0 = world.get::<HouseLights>(root).unwrap().elapsed;
        for _ in 0..120 {
            TelescopeRules::tick(&mut world, 1.0 / 60.0);
        }
        let dt_sky = f64::from(world.get::<HouseLights>(root).unwrap().elapsed - t0);
        let expected_dir = Quat::around(EqSetup::true_ncp(), -(dt_sky * sky::SIDEREAL) as f32).turn(dir0);
        let actual_dir = world.get::<Aim>(player).unwrap().tube().forward();
        let sep_arcsec =
            das_math::atan2(actual_dir.cross(expected_dir).length(), actual_dir.dot(expected_dir)) / DEG
                * 3600.0;
        assert!(sep_arcsec < 0.25, "harmonic sidereal tracking drifted {sep_arcsec:.3}\"");

        // Exit observing and run a smooth server-driven continuous joint-space meridian flip on Harmonic!
        {
            world.get_mut::<Aim>(player).unwrap().view = 0;
            let mut obs = world.get_mut::<Observing>(root).unwrap();
            obs.player = Entity::NONE;
            obs.tube = Entity::NONE;
        }
        let cradle_turn =
            items::harmonic_rig_pose(Vec3::ZERO, Quat::NONE, *world.get::<EqSetup>(tripod).unwrap(), 0.0)
                .cradle_turn;
        let flip_az = 185.0 * DEG;
        let flip_alt = 55.0 * DEG;
        let (s_ra, s_dec) = items::solve_eq_angles_for_pier(
            cradle_turn,
            sky::pointing(flip_az, flip_alt).forward(),
            false,
            -80.0 * DEG,
        );
        {
            let mut eq = world.get_mut::<EqSetup>(tripod).unwrap();
            eq.ra_angle_rad = s_ra;
            eq.dec_angle_rad = s_dec;
        }
        {
            let mut tg = world.get_mut::<GearItem>(meridian).unwrap();
            tg.az = flip_az;
            tg.alt = flip_alt;
        }
        {
            let mut pad = world.get_mut::<GotoPad>(root).unwrap();
            pad.screen = goto_pad::SCREEN_MERIDIAN_FLIP;
            pad.pier_side = goto_pad::PIER_WEST;
            pad.pending_pier_side = goto_pad::PIER_EAST;
            pad.slew_cmd_az_rad = flip_az;
            pad.slew_cmd_alt_rad = flip_alt;
        }
        world.tell(IssuedCommand {
            player,
            command: GuideCommand::PadKey(telescope_shared::pad_key_to_u8(PadKey::Enter)),
        });
        TelescopeRules::tick(&mut world, 1.0 / 60.0);
        assert_eq!(world.get::<EqTrackAnchor>(root).unwrap().flip_slew, 1);
        let mut prev_eq = *world.get::<EqSetup>(tripod).unwrap();
        let mut flip_ticks = 0_u32;
        while world.get::<RigOptics>(root).unwrap().goto_active && flip_ticks < 1000 {
            TelescopeRules::tick(&mut world, 1.0 / 60.0);
            flip_ticks += 1;
            let cur_eq = *world.get::<EqSetup>(tripod).unwrap();
            let step_deg = ((cur_eq.ra_angle_rad - prev_eq.ra_angle_rad)
                .hypot(cur_eq.dec_angle_rad - prev_eq.dec_angle_rad))
                / DEG;
            assert!(step_deg < 2.0, "harmonic flip tick {flip_ticks} jump {step_deg:.3}°");
            prev_eq = cur_eq;
        }
        assert_eq!(world.get::<RigOptics>(root).unwrap().goto_status, optics_sim::GOTO_ARRIVED);
        assert!(prev_eq.ra_angle_rad > 0.0);

        // 3. Classic GEM with Meridian 8 balances & executes GoTo cleanly using 5.0 + 2.5 kg (PART_CW5 + PART_CW25)!
        assert!(items::remove_item(&mut world, player, cmos));
        assert!(items::put_home(&mut world, player, cmos));
        assert!(items::remove_item(&mut world, player, meridian));
        assert!(items::put_home(&mut world, player, meridian));
        assert!(items::remove_item(&mut world, player, hand_pad));
        assert!(items::put_home(&mut world, player, hand_pad));
        assert!(items::remove_item(&mut world, player, harmonic));
        assert!(items::put_home(&mut world, player, harmonic));

        let eq_head = items::find_kind(&world, items::PART_EQ_HEAD).unwrap();
        let cw5 = items::find_kind(&world, items::PART_CW5).unwrap();
        let cw25 = items::find_kind(&world, items::PART_CW25).unwrap();
        assert!(items::pick_up(&mut world, player, eq_head));
        assert!(items::fit_item(&mut world, player, eq_head, tripod));
        assert!(items::pick_up(&mut world, player, cw5));
        assert!(items::fit_item(&mut world, player, cw5, eq_head));
        assert!(items::pick_up(&mut world, player, cw25));
        assert!(items::fit_item(&mut world, player, cw25, eq_head));
        assert!(items::pick_up(&mut world, player, meridian));
        assert!(items::fit_item(&mut world, player, meridian, eq_head));
        assert!(items::pick_up(&mut world, player, hand_pad));
        assert!(items::fit_item(&mut world, player, hand_pad, eq_head));

        let mer_mass = items::tube_total_mass_kg(&world, meridian);
        let discs = items::fitted_cw_discs(&world, eq_head);
        {
            let mut eq = world.get_mut::<EqSetup>(tripod).unwrap();
            eq.level_x_deg = 0.0;
            eq.level_z_deg = 0.0;
            eq.polar_az_err_deg = 0.0;
            eq.polar_alt_err_deg = 0.0;
            eq.set_cw_pos(EqSetup::ideal_cw_pos_discs(mer_mass, &discs));
            eq.lock_clutches();
        }
        assert!(!eq_is_severely_unbalanced(&world), "Meridian 8 with 5.0 + 2.5 kg must be balanced");
        {
            let mut pad = world.get_mut::<GotoPad>(root).unwrap();
            pad.pier_side = goto_pad::PIER_WEST;
        }
        {
            let mut tg = world.get_mut::<GearItem>(meridian).unwrap();
            tg.az = 135.0 * DEG;
            tg.alt = 45.0 * DEG;
        }
        world.tell(IssuedCommand { player, command: GuideCommand::SlewGoto });
        TelescopeRules::tick(&mut world, 1.0 / 60.0);
        assert_eq!(world.get::<RigOptics>(root).unwrap().goto_status, optics_sim::GOTO_SLEWING);
    }

    #[test]
    fn wave21c_multi_input_per_tick_zero_drop_short_e_q_and_clutch_taps() {
        use das_game::Game as _;
        use telescope_shared::Input;

        let mut world = new_world::<Telescope>();
        TelescopeRules::start(&mut world);
        let root = world.only::<HouseLights>().unwrap();
        let place = world.only::<Place>().unwrap();
        let player = TelescopeRules::join(&mut world, Account::GUEST);
        let dt = 1.0 / 60.0;

        let aim_player_at = |world: &mut World, stand_feet: Vec3, target: Vec3| {
            let eye_at = stand_feet + Vec3::Y * STAND_EYES;
            let delta = target - eye_at;
            let horiz = delta.along_plane(Vec3::Y);
            let yaw = das_math::atan2(-horiz.x, -horiz.z);
            let pitch = das_math::atan2(delta.y, horiz.length().max(1e-4));
            world.insert(player, Spot { at: stand_feet.wide(), turn: Quat::around(Vec3::Y, yaw), place });
            if let Some(mut w) = world.get_mut::<Walker>(player) {
                w.pitch = pitch;
                w.velocity = Vec3::ZERO;
            }
            world.refresh::<Space>();
        };

        let tripod = items::find_kind(&world, items::PART_TRIPOD).unwrap();
        let hand_pad = items::find_kind(&world, items::PART_HAND_PAD).unwrap();

        // 1. 100 consecutive multi-input-per-tick short taps (100 Steel Tripod `E` + 100 GoTo Pad `Q`):
        //    Each tick calls `Telescope::act` TWICE before `TelescopeRules::tick`:
        //    - `[USE, 0]` simulates a 36 ms tap where keyup lands in the same server tick;
        //    - `[LEAVE, LEAVE]` simulates a 68 ms tap where two held frames coalesce in one tick.
        //    In BOTH cases, Round 2 zeroes `aim.pressed` BEFORE `tick()` runs!
        //    With tick-scoped `PressedButtons`, 100/100 `E` and 100/100 `Q` taps MUST succeed.
        for i in 0..100_u32 {
            // --- Steel Tripod `E` (`[USE, 0]` in one server tick) ---
            let tripod_spec = items::spec(items::PART_TRIPOD);
            let tripod_center = tripod_spec.home_at + tripod_spec.middle;
            aim_player_at(
                &mut world,
                Vec3::new(tripod_spec.home_at.x - 0.95, 0.045, tripod_spec.home_at.z),
                tripod_center,
            );
            assert_eq!(
                world.get::<GearItem>(tripod).unwrap().state,
                items::STATE_HOME,
                "cycle {i}: tripod must start at home"
            );

            // Reset held state cleanly before tap.
            Telescope::act(&mut world, player, &Input::default(), dt);
            TelescopeRules::tick(&mut world, dt);

            // Multi-input catch-up tick: frame 1 presses E, frame 2 releases E before tick()!
            Telescope::act(&mut world, player, &Input { buttons: USE, ..Input::default() }, dt);
            Telescope::act(&mut world, player, &Input { buttons: 0, ..Input::default() }, dt);
            assert_eq!(
                world.get::<Aim>(player).unwrap().pressed,
                0,
                "Round 2 overwrites aim.pressed to 0, proving PressedButtons mail is carrying the tap"
            );
            TelescopeRules::tick(&mut world, dt);
            assert_eq!(
                world.get::<GearItem>(tripod).unwrap().state,
                items::STATE_CARRIED,
                "cycle {i}: Steel Tripod E [USE, 0] multi-input tap MUST pick up tripod"
            );

            // Put tripod back via `[USE, USE]` coalesced held tap!
            Telescope::act(&mut world, player, &Input { buttons: USE, ..Input::default() }, dt);
            Telescope::act(&mut world, player, &Input { buttons: USE, ..Input::default() }, dt);
            assert_eq!(world.get::<Aim>(player).unwrap().pressed, 0);
            TelescopeRules::tick(&mut world, dt);
            assert_eq!(
                world.get::<GearItem>(tripod).unwrap().state,
                items::STATE_HOME,
                "cycle {i}: Steel Tripod E [USE, USE] multi-input tap MUST return tripod home"
            );
            // Release E cleanly.
            Telescope::act(&mut world, player, &Input::default(), dt);
            TelescopeRules::tick(&mut world, dt);

            // --- GoTo Hand Controller `Q` (`[LEAVE, LEAVE]` and `[LEAVE, 0]` in one server tick) ---
            assert!(items::pick_up(&mut world, player, hand_pad));
            assert_eq!(world.get::<GearItem>(hand_pad).unwrap().state, items::STATE_CARRIED);
            let round2_buttons = if i % 2 == 0 { LEAVE } else { 0 };
            Telescope::act(&mut world, player, &Input { buttons: LEAVE, ..Input::default() }, dt);
            Telescope::act(&mut world, player, &Input { buttons: round2_buttons, ..Input::default() }, dt);
            assert_eq!(world.get::<Aim>(player).unwrap().pressed, 0);
            TelescopeRules::tick(&mut world, dt);
            assert_eq!(
                world.get::<GearItem>(hand_pad).unwrap().state,
                items::STATE_LOOSE,
                "cycle {i}: GoTo pad Q [LEAVE, {round2_buttons}] multi-input tap MUST drop GoTo pad"
            );

            // Release Q and return GoTo pad home for next cycle.
            Telescope::act(&mut world, player, &Input::default(), dt);
            TelescopeRules::tick(&mut world, dt);
            assert!(items::pick_up(&mut world, player, hand_pad));
            assert!(items::put_home(&mut world, player, hand_pad));
        }

        // 2. Zero-input server tick immediately after a USE press must NOT double-fire a stale press!
        let tripod_spec = items::spec(items::PART_TRIPOD);
        let tripod_center = tripod_spec.home_at + tripod_spec.middle;
        aim_player_at(
            &mut world,
            Vec3::new(tripod_spec.home_at.x - 0.95, 0.045, tripod_spec.home_at.z),
            tripod_center,
        );
        Telescope::act(&mut world, player, &Input { buttons: USE, ..Input::default() }, dt);
        TelescopeRules::tick(&mut world, dt);
        assert_eq!(world.get::<GearItem>(tripod).unwrap().state, items::STATE_CARRIED);
        // Simulate a 0-input server tick (no Telescope::act ran this tick!): must stay carried, NOT put back!
        TelescopeRules::tick(&mut world, dt);
        assert_eq!(
            world.get::<GearItem>(tripod).unwrap().state,
            items::STATE_CARRIED,
            "0-input tick must never double-fire stale aim.pressed"
        );
        assert!(items::put_home(&mut world, player, tripod));
        Telescope::act(&mut world, player, &Input::default(), dt);
        TelescopeRules::tick(&mut world, dt);

        // 3. Multi-input `[CLUTCH, 0]` tap inside `VIEW_EQ_BALANCE` toggles EQ clutches cleanly!
        let eq_head = items::find_kind(&world, items::PART_EQ_HEAD).unwrap();
        let cw5 = items::find_kind(&world, items::PART_CW5).unwrap();
        assert!(items::pick_up(&mut world, player, tripod));
        assert!(items::place_base(&mut world, player, tripod, Vec3::new(0.0, 0.035, 0.0), 0.0));
        assert!(items::pick_up(&mut world, player, eq_head));
        assert!(items::fit_item(&mut world, player, eq_head, tripod));
        assert!(items::pick_up(&mut world, player, cw5));
        assert!(items::fit_item(&mut world, player, cw5, eq_head));
        {
            let mut obs = world.get_or_default::<Observing>(root);
            let mut ft = world.get_or_default::<FieldTools>(root);
            enter_eq_setup_session(&mut world, &mut obs, &mut ft, player, cw5, VIEW_EQ_BALANCE);
            world.insert(root, obs);
            world.insert(root, ft);
        }
        let locked_before = world.get::<RigFasteners>(root).unwrap().is_target_tight(FastenerId::ClutchRa);
        Telescope::act(&mut world, player, &Input { buttons: CLUTCH, ..Input::default() }, dt);
        Telescope::act(&mut world, player, &Input { buttons: 0, ..Input::default() }, dt);
        TelescopeRules::tick(&mut world, dt);
        let locked_after = world.get::<RigFasteners>(root).unwrap().is_target_tight(FastenerId::ClutchRa);
        assert_ne!(locked_before, locked_after, "[CLUTCH, 0] in VIEW_EQ_BALANCE must toggle EQ clutches");

        // 4. Closing `VIEW_PAD` via `[LEAVE, 0]` while carrying an item must NOT also drop the carried item!
        assert!(items::pick_up(&mut world, player, hand_pad));
        assert!(items::fit_item(&mut world, player, hand_pad, eq_head));
        let e32 = items::find_kind(&world, items::PART_EYEPIECE_32).unwrap();
        assert!(items::pick_up(&mut world, player, e32));
        {
            let mut obs = world.get_or_default::<Observing>(root);
            let mut ft = world.get_or_default::<FieldTools>(root);
            enter_eq_setup_session(&mut world, &mut obs, &mut ft, player, hand_pad, VIEW_PAD);
            world.insert(root, obs);
            world.insert(root, ft);
        }
        Telescope::act(&mut world, player, &Input { buttons: LEAVE, ..Input::default() }, dt);
        Telescope::act(&mut world, player, &Input { buttons: 0, ..Input::default() }, dt);
        TelescopeRules::tick(&mut world, dt);
        assert_eq!(world.get::<Aim>(player).unwrap().view, 0, "VIEW_PAD must close on [LEAVE, 0]");
        assert_eq!(
            world.get::<GearItem>(e32).unwrap().state,
            items::STATE_CARRIED,
            "exiting VIEW_PAD with Q must NOT drop a carried item on the same tick"
        );
    }
}

#[cfg(test)]
mod story_tests;
