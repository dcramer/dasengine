//! Walk-in house, light-pollution & dark-adaptation loop, 7 dynamic doors,
//! 7 toys, and free-form `das_forces` physical telescope gear.
pub mod star_cache;
mod yard;

use das_entity::{Entity, World};
use das_math::{Quat, Vec3};
use das_movement::{Legs, Walker};
use das_physics::{Collider, Form, SKIN, Space, What, form, layer};
use das_place::{Place, Spot};
use das_server::{Account, Rules};
use std::sync::OnceLock;
use telescope_shared::{
    AIM_BAHTINOV, AIM_BARLOW, AIM_CAP_ON, AIM_CROUCHED, AIM_LARKSPUR, AIM_TRACKING, Aim, CLUTCH, CROUCH_EYES,
    CROUCH_HEIGHT, CROUCH_TRANSITION_S, CROUCH_WALK_SPEED, EqSetupInput, GuideCommand, HEADLAMP,
    IssuedCommand, LASER, LEAVE, Observing, REMOVE, STAND_EYES, STAND_HEIGHT, Telescope, USE,
    VIEW_EQ_BALANCE, VIEW_EQ_LEVEL, VIEW_EQ_POLAR, VIEW_GRAB, WorldTarget,
    eq_sim::EqSetup,
    guide,
    house_state::{
        HouseDoors, HouseLights, HouseToys, PLAYER_SPAWN, PLAYER_SPAWN_YAW, SHED_SWITCH_INDEX, SWITCHES,
    },
    inspect_target,
    items::{self, GearItem, ItemAction},
    sky::{self, DEG, SkyState},
    tools::{self, FieldTools},
};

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
        let middle = Spot { at: spot.at + (Vec3::Y * 0.9).wide(), ..spot };
        space.touching(world, Form::capsule(0.35, 1.8), &middle, 0., what).is_empty()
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
    let has_finder = items::fitted_finder(world, tube).is_some();
    let ep = items::fitted_eyepiece(world, tube);
    let ep_kind = ep.and_then(|e| world.get::<GearItem>(e)).map_or(0, |g| g.kind);
    let focus_mm = ep.and_then(|e| world.get::<GearItem>(e)).map_or(24.0, |g| g.focus_mm);
    let mut flags = 0_u32;
    if items::fitted_barlow(world, tube).is_some() {
        flags |= AIM_BARLOW;
    }
    if tube_gear.kind == items::PART_LARKSPUR_80 {
        flags |= AIM_LARKSPUR;
    }
    if items::cap_on(&tube_gear) {
        flags |= AIM_CAP_ON;
    }
    if items::fitted_bahtinov(world, tube).is_some() {
        flags |= AIM_BAHTINOV;
    }
    if tube_gear.kind == items::PART_LARKSPUR_80
        && items::eq_setup(world).is_some_and(|eq| eq.is_tracking_engaged())
    {
        flags |= AIM_TRACKING;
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
    if let Some(eq_e) = items::eq_setup_entity(world)
        && let Some(mut eq) = world.get_mut::<EqSetup>(eq_e)
    {
        if eq.clutches_locked() {
            eq.unlock_clutches();
        } else {
            eq.lock_clutches();
        }
    }
}

impl Rules for TelescopeRules {
    type Game = Telescope;

    fn start(world: &mut World) {
        let _ = star_cache();
        let place = yard::build(world);
        let root = Spot { at: Vec3::ZERO.wide(), place, ..Spot::default() };
        world.spawn((
            root,
            HouseLights::default(),
            HouseDoors::default(),
            HouseToys::default(),
            Observing::default(),
            FieldTools::default(),
        ));
        items::spawn_gear(world, place);
        world.refresh::<Space>();
    }

    fn join(world: &mut World, _: Account) -> Entity {
        let Some(place) = world.only::<Place>() else { return Entity::NONE };
        let spot = Spot { at: PLAYER_SPAWN.wide(), turn: Quat::around(Vec3::Y, PLAYER_SPAWN_YAW), place };
        let legs = Legs { walk: 2.7, step: 0.15, ..Legs::default() };
        let body = Collider {
            size: Vec3::new(0.7, 1.8, 0.7),
            middle: Vec3::Y * 0.9,
            form: form::CAPSULE,
            layers: layer::BODY,
        };
        world.spawn((spot, Walker { pitch: -0.05, ..Walker::default() }, legs, body, Aim::default()))
    }

    fn tick(world: &mut World, seconds: f32) {
        let Some(root) = world.only::<HouseLights>() else { return };
        let mut lights = world.get_or_default::<HouseLights>(root);
        let mut doors = world.get_or_default::<HouseDoors>(root);
        let mut toys = world.get_or_default::<HouseToys>(root);
        let mut obs = world.get_or_default::<Observing>(root);
        let mut field_tools = world.get_or_default::<FieldTools>(root);

        let prev_mask = lights.mask;
        let prev_shed_mode = lights.shed_mode;

        // Process authoritative Field Guide commands emitted during `Telescope::act`.
        let mut issued = world.hear::<IssuedCommand>();
        issued.sort_by_key(|c| c.player);
        for IssuedCommand { command, .. } in issued {
            match command {
                GuideCommand::None => {}
                GuideCommand::SelectTarget(idx) => field_tools.select_target(Some(idx)),
                GuideCommand::ClearTarget => field_tools.select_target(None),
                GuideCommand::WaitMinutes(0) => lights.elapsed = 0.0,
                GuideCommand::WaitMinutes(mins) => tools::advance_night(&mut lights.elapsed, mins),
                GuideCommand::EnableLaser => {
                    let can_laser = obs.player.is_none()
                        || world.get::<Aim>(obs.player).is_some_and(|a| a.view == VIEW_GRAB);
                    if can_laser {
                        field_tools.laser_on = true;
                    }
                }
                GuideCommand::SetGuideOpen(open) => field_tools.guide_open = open,
            }
        }

        doors.tick(seconds);
        yard::update_doors(world, doors.open_array());
        toys.tick(seconds);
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
                            eq.slide_cw(delta);
                            changed = true;
                        }
                    }
                    VIEW_EQ_POLAR if inp.right.abs() > 1e-4 || inp.ahead.abs() > 1e-4 => {
                        let rate = 4.0 * inp.seconds;
                        eq.adjust_polar(inp.right * rate, inp.ahead * rate, inp.fine);
                        changed = true;
                    }
                    _ => {}
                }
            }
            if changed {
                world.insert(eq_e, eq);
            }
        }

        // Update active EQ setup session or optical observation / grab-aiming, sidereal tracking,
        // and auto-logging of focused targets.
        if !obs.player.is_none() {
            if let Some(mut aim) = world.get::<Aim>(obs.player).copied() {
                let target_kind = world.get::<GearItem>(obs.tube).map(|g| g.kind);
                let is_tube_session = target_kind.is_some_and(items::is_tube);

                if !is_tube_session {
                    if aim.view == VIEW_EQ_POLAR {
                        field_tools.laser_on = false;
                    }
                    if matches!(aim.view, VIEW_EQ_BALANCE | VIEW_EQ_POLAR) && aim.pressed & CLUTCH != 0 {
                        toggle_eq_clutches(world);
                    }
                    if aim.view == 0 {
                        obs.player = Entity::NONE;
                        obs.tube = Entity::NONE;
                    }
                } else {
                    let is_larkspur = target_kind == Some(items::PART_LARKSPUR_80);
                    if aim.view != 0 && aim.view != VIEW_GRAB {
                        field_tools.laser_on = false;
                    }
                    if is_larkspur && aim.view != 0 && aim.pressed & CLUTCH != 0 {
                        toggle_eq_clutches(world);
                    }
                    let eq = items::eq_setup(world);
                    let tracking_now = is_larkspur && eq.is_some_and(|e| e.is_tracking_engaged());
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
                        && let Some(eq) = eq
                    {
                        let axis = eq.polar_axis();
                        let angle = (f64::from(seconds) * sky::SIDEREAL) as f32;
                        let tracked = Quat::around(axis, -angle).turn(aim.tube().forward());
                        let (new_az, new_alt) = sky::angles(tracked);
                        aim.az = new_az;
                        aim.alt = new_alt.clamp(-4.0 * DEG, 90.0 * DEG);
                        if let Some(mut aim_mut) = world.get_mut::<Aim>(obs.player) {
                            aim_mut.az = aim.az;
                            aim_mut.alt = aim.alt;
                        }
                    }
                    if let Some(mut tube_gear) = world.get_mut::<GearItem>(obs.tube) {
                        tube_gear.az = aim.az;
                        tube_gear.alt = aim.alt;
                    }
                    if aim.view == 2
                        && let Some(ep) = items::fitted_eyepiece(world, obs.tube)
                        && let Some(mut ep_gear) = world.get_mut::<GearItem>(ep)
                    {
                        ep_gear.focus_mm = aim.focus_mm;
                    }
                    items::sync_fitted_transforms(world);
                    if guide::is_magnified_optic(aim.optic()) && !aim.cap_blocked() {
                        let defocus = if aim.view == 2 {
                            let tube_kind = if aim.is_larkspur() {
                                items::PART_LARKSPUR_80
                            } else {
                                items::PART_BIG_TUB_8
                            };
                            let ep_kind = if aim.eyepiece == items::PART_EYEPIECE_9 {
                                items::PART_EYEPIECE_9
                            } else {
                                items::PART_EYEPIECE_32
                            };
                            items::tube_defocus_arcsec(tube_kind, ep_kind, aim.focus_mm)
                        } else {
                            0.0
                        };
                        let lamps = lights.stray_lamps(doors.shed_closed()) + field_tools.headlamp_stray();
                        let sky = SkyState::at(f64::from(lights.elapsed), lamps, lights.adapt);
                        let _ = field_tools.check_and_log(aim.tube().forward(), defocus, &sky);
                    }
                    if aim.view == 0 {
                        if step_away(world, obs.player, obs.tube) {
                            obs.player = Entity::NONE;
                            obs.tube = Entity::NONE;
                        } else if let Some(mut aim_mut) = world.get_mut::<Aim>(obs.player) {
                            aim_mut.view = if aim.has_finder != 0 {
                                1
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

        // Real live equatorial mount physics: unlocked gravity sag/flop & sidereal worm drive.
        if let Some(larkspur) = items::find_kind(world, items::PART_LARKSPUR_80)
            && let Some(tube_gear) = world.get::<GearItem>(larkspur).copied()
            && tube_gear.state == items::STATE_FITTED
            && !tube_gear.parent.is_none()
            && let Some(eq_e) = items::eq_setup_entity(world)
            && let Some(mut eq) = world.get::<EqSetup>(eq_e).copied()
        {
            let tube_mass_kg = items::tube_total_mass_kg(world, larkspur);
            let cw_count = u32::from(items::fitted_cw5(world, tube_gear.parent).is_some());
            let being_grabbed = !obs.player.is_none()
                && obs.tube == larkspur
                && world.get::<Aim>(obs.player).is_some_and(|a| a.view == VIEW_GRAB);

            if !eq.ra_locked && !being_grabbed {
                let d_ra = eq.tick_balance_drift(seconds, tube_mass_kg, cw_count);
                if d_ra.abs() > 1e-7 {
                    let new_alt = (tube_gear.alt - d_ra * 0.65).clamp(2.0 * DEG, 86.0 * DEG);
                    if let Some(mut tg) = world.get_mut::<GearItem>(larkspur) {
                        tg.alt = new_alt;
                    }
                    if !obs.player.is_none()
                        && obs.tube == larkspur
                        && let Some(mut aim_mut) = world.get_mut::<Aim>(obs.player)
                    {
                        aim_mut.alt = new_alt;
                    }
                }
            } else if eq.is_tracking_engaged() {
                eq.tick_sidereal(seconds);
            }
            world.insert(eq_e, eq);
        }

        // Process player actions in deterministic entity order.
        let mut players: Vec<Entity> = world.view::<&Aim>().map(|(e, _)| e).collect();
        players.sort_unstable();

        for player in players {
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

            if aim.view == VIEW_GRAB {
                if aim.pressed & HEADLAMP != 0 {
                    field_tools.cycle_headlamp();
                }
                if aim.pressed & LASER != 0 {
                    field_tools.toggle_laser();
                }
                continue;
            }
            if matches!(aim.view, VIEW_EQ_LEVEL | VIEW_EQ_BALANCE) {
                if aim.pressed & HEADLAMP != 0 {
                    field_tools.cycle_headlamp();
                }
                continue;
            }
            if aim.view != 0 {
                continue;
            }

            if aim.pressed & HEADLAMP != 0 {
                field_tools.cycle_headlamp();
            }
            if aim.pressed & LASER != 0 {
                field_tools.toggle_laser();
            }

            if aim.pressed & LEAVE != 0 {
                if let Some(held) = items::carried_item(world, player) {
                    items::drop_item(world, player, held);
                }
            } else if aim.pressed & REMOVE != 0 {
                let target = inspect_target(world, player);
                if let Some(action) = target.secondary {
                    items::apply_action(world, player, action);
                }
            } else if aim.pressed & USE != 0 {
                let target = inspect_target(world, player);
                match target.primary {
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
                    Some(WorldTarget::Item(ItemAction::GrabTube(tube))) => {
                        if obs.player.is_none() && items::can_grab(world, tube) {
                            enter_tube_session(world, &mut obs, &mut field_tools, player, tube, VIEW_GRAB);
                        }
                    }
                    Some(WorldTarget::Item(ItemAction::LevelTripod(tripod))) => {
                        if obs.player.is_none()
                            && world.get::<GearItem>(tripod).is_some_and(|g| g.state == items::STATE_FITTED)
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
                    Some(WorldTarget::Item(ItemAction::PolarAlign(head))) => {
                        if obs.player.is_none()
                            && world.get::<GearItem>(head).is_some_and(|g| g.state == items::STATE_FITTED)
                        {
                            enter_eq_setup_session(
                                world,
                                &mut obs,
                                &mut field_tools,
                                player,
                                head,
                                VIEW_EQ_POLAR,
                            );
                        }
                    }
                    Some(WorldTarget::Item(ItemAction::Observe(tube))) => {
                        if obs.player.is_none() && items::can_observe(world, tube) {
                            let has_finder = items::fitted_finder(world, tube).is_some();
                            let has_ep = items::fitted_eyepiece(world, tube).is_some();
                            let initial_view = match target.secondary {
                                Some(ItemAction::Remove(sub)) => {
                                    match world.get::<GearItem>(sub).map(|g| g.kind) {
                                        Some(k) if items::is_eyepiece(k) || k == items::PART_BARLOW_2X => {
                                            if has_ep {
                                                2
                                            } else {
                                                1
                                            }
                                        }
                                        Some(items::PART_FINDER_850) => {
                                            if has_finder {
                                                1
                                            } else {
                                                2
                                            }
                                        }
                                        _ => {
                                            if has_finder {
                                                1
                                            } else {
                                                2
                                            }
                                        }
                                    }
                                }
                                _ => {
                                    if has_finder {
                                        1
                                    } else {
                                        2
                                    }
                                }
                            };
                            enter_tube_session(world, &mut obs, &mut field_tools, player, tube, initial_view);
                        }
                    }
                    Some(WorldTarget::Item(action)) => {
                        items::apply_action(world, player, action);
                    }
                    None => {}
                }
            }
        }

        // Advance das_forces rigid-body physics for dropped items, carry tracking, and fitted sync.
        items::step_gear(world, seconds);

        // Advance night clock only while a player is connected, capped before
        // sunrise so idle servers never drift into washed-out daytime.
        let player_pos = if !obs.player.is_none() {
            world.get::<Spot>(obs.player).map(|s| s.at.narrow())
        } else {
            let mut first: Vec<(Entity, Vec3)> =
                world.view::<(&Spot, &Aim)>().map(|(e, (s, _))| (e, s.at.narrow())).collect();
            first.sort_unstable_by_key(|(e, _)| *e);
            first.first().map(|(_, p)| *p)
        };
        if let Some(pos) = player_pos {
            let rate = if !obs.player.is_none() { 1.0 } else { 12.0 };
            lights.elapsed = (lights.elapsed + rate * seconds).min(tools::MAX_NIGHT_ELAPSED_S);
            lights.tick_adaptation_with_extra(
                pos,
                doors.shed_closed(),
                field_tools.headlamp_white_exposure(),
                seconds,
            );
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
        world.insert(root, obs);
        world.insert(root, field_tools);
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
        // If no players remain connected, reset the night clock to dusk so the
        // next visitor does not load into late twilight.
        if world.view::<&Aim>().next().is_none()
            && let Some(root) = world.only::<HouseLights>()
            && let Some(mut lights) = world.get_mut::<HouseLights>(root)
        {
            lights.elapsed = 0.0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use das_game::new_world;
    use das_server::Rules;

    #[test]
    fn night_clock_pauses_when_idle_caps_before_sunrise_and_resets_when_empty() {
        let mut world = new_world::<Telescope>();
        TelescopeRules::start(&mut world);
        let root = world.only::<HouseLights>().unwrap();

        // Idle server with zero players must NOT advance into morning daylight.
        for _ in 0..600 {
            TelescopeRules::tick(&mut world, 1.0);
        }
        assert_eq!(world.get::<HouseLights>(root).unwrap().elapsed, 0.0);

        // With a player joined, clock advances smoothly and caps at MAX_NIGHT_ELAPSED_S.
        let player = TelescopeRules::join(&mut world, Account::GUEST);
        for _ in 0..10 {
            TelescopeRules::tick(&mut world, 1.0);
        }
        let after_10s = world.get::<HouseLights>(root).unwrap().elapsed;
        assert!((after_10s - 120.0).abs() < 1e-3, "expected 120s at 12x, got {after_10s}");

        // Long session must never drift past pre-dawn into washed-out 9 AM daylight.
        for _ in 0..4000 {
            TelescopeRules::tick(&mut world, 1.0);
        }
        assert_eq!(world.get::<HouseLights>(root).unwrap().elapsed, tools::MAX_NIGHT_ELAPSED_S);

        // When the last player leaves, clock resets cleanly back to dusk (20:15).
        TelescopeRules::leave(&mut world, player);
        assert_eq!(world.get::<HouseLights>(root).unwrap().elapsed, 0.0);
    }
}
