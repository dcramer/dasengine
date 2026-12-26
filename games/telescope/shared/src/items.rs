//! Free-form physical telescope gear powered by `das_forces`, with shed-start
//! rocker base, arbitrary pickup/drop order, reverse disassembly, put-back,
//! and real focuser travel.

use das_entity::{Entity, World, component};
use das_forces::{Mass, Moving, SLEEPS_AFTER, step as step_forces, wake};
use das_math::{Quat, Vec3, atan2};
use das_movement::{Legs, Walker, eyes};
use das_physics::{Collider, Form, Space, What, form, layer};
use das_place::Spot;
use std::f32::consts::{PI, TAU};

const DEG: f32 = PI / 180.0;
const RAD_TO_ARCSEC: f32 = (180.0 / PI) * 3600.0;

pub const PART_DOB_BASE: u32 = 0;
pub const PART_BIG_TUB_8: u32 = 1;
pub const PART_FINDER_850: u32 = 2;
pub const PART_EYEPIECE_32: u32 = 3;
pub const PART_EYEPIECE_9: u32 = 4;
pub const PART_COUNT: usize = 5;

/// Resting neatly in its shed home slot, cradle, or floor spot.
pub const STATE_HOME: u32 = 0;
/// Free dynamic `das_forces` rigid body anywhere in the yard, patio, deck, house, or shed.
pub const STATE_LOOSE: u32 = 1;
/// Held by `holder`.
pub const STATE_CARRIED: u32 = 2;
/// Placed upright (`DobBase`) or mounted onto `parent` (`BigTub8`, `Finder850`, eyepieces).
pub const STATE_FITTED: u32 = 3;

/// Custom collider layer bit marking interactable physical gear items.
pub const LAYER_GEAR: u32 = 1 << 12;

/// Big Tub 8 Newtonian aperture and focal length in millimetres (f/5.91).
pub const BIG_TUB_APERTURE_MM: f32 = 203.0;
pub const BIG_TUB_FOCAL_MM: f32 = 1200.0;
pub const BIG_TUB_F_RATIO: f32 = BIG_TUB_FOCAL_MM / BIG_TUB_APERTURE_MM;

/// Real focuser drawtube travel limits, in millimetres.
pub const FOCUS_MIN_MM: f32 = 0.0;
pub const FOCUS_MAX_MM: f32 = 50.0;
/// Initial defocus offset when inserting an eyepiece so the player racks it sharp.
pub const INITIAL_DEFOCUS_MM: f32 = 3.5;

/// Bearing height above the bottom of the Dobsonian rocker base (metres).
pub const BEARING_HEIGHT: f32 = 0.705;
pub const INTERACT_REACH: f32 = 2.4;
pub const PLACE_REACH: f32 = 3.2;

component! {
    /// One independent physical telescope part.
    pub struct GearItem: nearby {
        /// Player currently carrying this item, or `Entity::NONE`.
        holder: Entity = Entity::NONE,
        /// Parent gear entity this part is fitted onto (`BigTub8 -> DobBase`,
        /// `Finder850 / Eyepiece -> BigTub8`), or `Entity::NONE`.
        parent: Entity = Entity::NONE,
        kind: u32 = PART_DOB_BASE,
        state: u32 = STATE_HOME,
        az: f32 = 213.0 * DEG,
        alt: f32 = 17.0 * DEG,
        focus_mm: f32 = 24.0,
        spare: u32 = 0,
    }
}

#[derive(Clone, Copy, Debug)]
pub struct PartSpec {
    pub kind: u32,
    pub id: &'static str,
    pub name: &'static str,
    pub mass_kg: f32,
    pub friction: f32,
    pub bounce: f32,
    pub drag: f32,
    pub form: u32,
    pub size: Vec3,
    pub middle: Vec3,
    pub home_at: Vec3,
    pub home_turn: Quat,
    pub carry_offset: Vec3,
    pub pick_radius: f32,
    pub two_handed: bool,
    pub best_focus_mm: f32,
}

const fn make_part(
    meta: (u32, &'static str, &'static str),
    phys: [f32; 4],
    shape: (u32, bool),
    vecs: [[f32; 3]; 3],
) -> PartSpec {
    let [size, home, carry] = vecs;
    PartSpec {
        kind: meta.0,
        id: meta.1,
        name: meta.2,
        mass_kg: phys[0],
        friction: 0.65,
        bounce: 0.05,
        drag: phys[1],
        form: shape.0,
        size: Vec3::new(size[0], size[1], size[2]),
        middle: Vec3::new(0.0, if meta.0 == PART_DOB_BASE { BEARING_HEIGHT * 0.5 } else { 0.0 }, 0.0),
        home_at: Vec3::new(home[0], home[1], home[2]),
        home_turn: Quat::NONE,
        carry_offset: Vec3::new(carry[0], carry[1], carry[2]),
        pick_radius: phys[2],
        two_handed: shape.1,
        best_focus_mm: phys[3],
    }
}

pub const PARTS: [PartSpec; PART_COUNT] = [
    make_part(
        (PART_DOB_BASE, "dobBase", "Dobsonian rocker base"),
        [11.0, 0.08, 0.42, 24.0],
        (form::CYLINDER, true),
        [[0.516, BEARING_HEIGHT, 0.516], [7.40, 0.045, -1.65], [0.0, -0.45, -0.82]],
    ),
    make_part(
        (PART_BIG_TUB_8, "dob", "Big Tub 8 optical tube"),
        [9.5, 0.08, 0.38, 24.0],
        (form::BOX, true),
        [[0.26, 0.26, 1.16], [10.43, 1.098, -0.7], [0.0, -0.22, -0.82]],
    ),
    make_part(
        (PART_FINDER_850, "finder850", "8x50 finder scope"),
        [0.48, 0.12, 0.20, 24.0],
        (form::BOX, false),
        [[0.086, 0.088, 0.24], [10.32, 0.995, -2.14], [0.24, -0.20, -0.52]],
    ),
    make_part(
        (PART_EYEPIECE_32, "e32", "32 mm Plössl eyepiece"),
        [0.14, 0.05, 0.16, 24.0],
        (form::CYLINDER, false),
        [[0.040, 0.052, 0.040], [10.32, 0.977, -1.73], [0.22, -0.18, -0.46]],
    ),
    make_part(
        (PART_EYEPIECE_9, "e9", "9 mm planetary eyepiece"),
        [0.12, 0.05, 0.16, 19.0],
        (form::CYLINDER, false),
        [[0.042, 0.052, 0.042], [10.685, 0.977, -2.2833333], [0.22, -0.18, -0.46]],
    ),
];

pub fn spec(kind: u32) -> &'static PartSpec {
    &PARTS[(kind as usize).min(PART_COUNT - 1)]
}

pub fn is_eyepiece(kind: u32) -> bool {
    kind == PART_EYEPIECE_32 || kind == PART_EYEPIECE_9
}

pub fn eyepiece_focal_mm(kind: u32) -> Option<f32> {
    match kind {
        PART_EYEPIECE_32 => Some(32.0),
        PART_EYEPIECE_9 => Some(9.0),
        _ => None,
    }
}

/// Optical magnification on Big Tub 8 (37.5x for 32 mm, 133.3x for 9 mm, 8x for finder).
pub fn magnification(kind: u32) -> f32 {
    match kind {
        PART_FINDER_850 => 8.0,
        PART_EYEPIECE_32 => BIG_TUB_FOCAL_MM / 32.0,
        PART_EYEPIECE_9 => BIG_TUB_FOCAL_MM / 9.0,
        _ => 1.0,
    }
}

/// Optimal focal plane drawtube position in millimetres for `kind`.
pub fn best_focus_mm(kind: u32) -> f32 {
    spec(kind).best_focus_mm
}

/// Angular blur diameter in arcseconds from drawtube defocus on Big Tub 8 (f/5.91).
pub fn defocus_arcsec(kind: u32, focus_mm: f32) -> f32 {
    let disc_mm = (focus_mm - best_focus_mm(kind)).abs() / BIG_TUB_F_RATIO;
    (disc_mm / BIG_TUB_FOCAL_MM) * RAD_TO_ARCSEC
}

/// Rack the focuser drawtube by `delta_mm` (1:5 microfocuser when `fine` is true).
pub fn adjust_focus(item: &mut GearItem, delta_mm: f32, fine: bool) -> f32 {
    let scale = if fine { 0.2 } else { 1.0 };
    item.focus_mm = (item.focus_mm + delta_mm * scale).clamp(FOCUS_MIN_MM, FOCUS_MAX_MM);
    item.focus_mm
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ItemAction {
    PickUp(Entity),
    PutHome(Entity),
    PlaceBase { item: Entity, at: Vec3, yaw: f32 },
    Fit { item: Entity, parent: Entity },
    Observe(Entity),
    Remove(Entity),
    Drop(Entity),
}

/// Primary (`E`), secondary disassemble (`X`), and drop (`Q`) options for a player.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ActionSet {
    pub primary: Option<ItemAction>,
    pub secondary: Option<ItemAction>,
    pub drop: Option<ItemAction>,
}

pub fn register(world: &mut World) {
    das_forces::register(world);
    world.register::<GearItem>();
}

fn mass_for(part: &PartSpec) -> Mass {
    Mass {
        kilograms: part.mass_kg,
        friction: part.friction,
        bounce: part.bounce,
        drag: part.drag,
        weight: 1.0,
        ..Mass::default()
    }
}

fn collider_for(part: &PartSpec, solid: bool) -> Collider {
    Collider {
        size: part.size,
        middle: part.middle,
        form: part.form,
        layers: if solid { layer::SOLID | LAYER_GEAR } else { LAYER_GEAR },
    }
}

fn sleeping() -> Moving {
    Moving { still_for: SLEEPS_AFTER, ..Moving::default() }
}

/// Spawn all 5 independent gear entities at their shed home positions.
pub fn spawn_gear(world: &mut World, place: Entity) -> [Entity; PART_COUNT] {
    std::array::from_fn(|index| {
        let part = &PARTS[index];
        let spot = Spot { at: part.home_at.wide(), turn: part.home_turn, place };
        let item = GearItem {
            kind: part.kind,
            state: STATE_HOME,
            focus_mm: part.best_focus_mm,
            ..GearItem::default()
        };
        world.spawn((spot, collider_for(part, true), mass_for(part), sleeping(), item))
    })
}

fn pointing(az: f32, alt: f32) -> Quat {
    Quat::around(Vec3::Y, -az) * Quat::around(Vec3::X, alt.clamp(-4.0 * DEG, 90.0 * DEG))
}

fn all_gear(world: &World) -> Vec<(Entity, Spot, GearItem)> {
    let mut list: Vec<_> = world.view::<(&Spot, &GearItem)>().map(|(e, (s, g))| (e, *s, *g)).collect();
    list.sort_unstable_by_key(|(e, _, _)| *e);
    list
}

pub fn carried_item(world: &World, player: Entity) -> Option<Entity> {
    all_gear(world)
        .into_iter()
        .find(|(_, _, g)| g.state == STATE_CARRIED && g.holder == player)
        .map(|(e, _, _)| e)
}

pub fn find_kind(world: &World, kind: u32) -> Option<Entity> {
    all_gear(world).into_iter().find(|(_, _, g)| g.kind == kind).map(|(e, _, _)| e)
}

pub fn fitted_children(world: &World, parent: Entity) -> Vec<(Entity, GearItem)> {
    all_gear(world)
        .into_iter()
        .filter(|(_, _, g)| g.state == STATE_FITTED && g.parent == parent)
        .map(|(e, _, g)| (e, g))
        .collect()
}

pub fn has_child_of_kind(world: &World, parent: Entity, kind: u32) -> bool {
    fitted_children(world, parent).iter().any(|(_, g)| g.kind == kind)
}

pub fn fitted_eyepiece(world: &World, tube: Entity) -> Option<Entity> {
    fitted_children(world, tube).into_iter().find(|(_, g)| is_eyepiece(g.kind)).map(|(e, _)| e)
}

pub fn fitted_finder(world: &World, tube: Entity) -> Option<Entity> {
    fitted_children(world, tube).into_iter().find(|(_, g)| g.kind == PART_FINDER_850).map(|(e, _)| e)
}

pub fn can_observe(world: &World, tube: Entity) -> bool {
    let Some(item) = world.get::<GearItem>(tube) else { return false };
    item.kind == PART_BIG_TUB_8
        && item.state == STATE_FITTED
        && !item.parent.is_none()
        && (fitted_finder(world, tube).is_some() || fitted_eyepiece(world, tube).is_some())
}

fn item_center(spot: &Spot, kind: u32) -> Vec3 {
    spot.at.narrow() + spot.turn.turn(spec(kind).middle)
}

fn player_eye(world: &World, player: Entity) -> Option<Spot> {
    Some(eyes(world.get::<Spot>(player)?, world.get::<Walker>(player)?, world.get::<Legs>(player)?))
}

fn line_clear(world: &World, eye: &Spot, target: Vec3, player: Entity) -> bool {
    let Some(space) = world.derived_before::<Space>() else { return true };
    let delta = target - eye.at.narrow();
    delta.length_squared() < 1e-6
        || space
            .ray(world, eye, delta * 0.94, What::layers(layer::SOLID).without(LAYER_GEAR).but(player))
            .is_none()
}

fn aim_score(eye: &Spot, point: Vec3, radius: f32, reach: f32) -> Option<(f32, f32)> {
    let ray = eye.turn.forward();
    let delta = point - eye.at.narrow();
    let along = delta.dot(ray);
    if along <= 0.0 || delta.length() > reach {
        return None;
    }
    let perp = (delta - ray * along).length();
    (perp <= radius + 0.055 * along).then_some((perp, along))
}

fn can_fit_onto(world: &World, held_kind: u32, entity: Entity, spot: &Spot, parent: &GearItem) -> bool {
    match held_kind {
        PART_BIG_TUB_8 => {
            parent.kind == PART_DOB_BASE
                && (parent.state == STATE_FITTED || (parent.state == STATE_LOOSE && spot.turn.up().y >= 0.85))
                && !has_child_of_kind(world, entity, PART_BIG_TUB_8)
        }
        PART_FINDER_850 => {
            parent.kind == PART_BIG_TUB_8
                && parent.state == STATE_FITTED
                && fitted_finder(world, entity).is_none()
        }
        PART_EYEPIECE_32 | PART_EYEPIECE_9 => {
            parent.kind == PART_BIG_TUB_8
                && parent.state == STATE_FITTED
                && fitted_eyepiece(world, entity).is_none()
        }
        _ => false,
    }
}

fn find_ground_placement(world: &World, eye: &Spot, player: Entity) -> Option<(Vec3, f32)> {
    let space = world.derived_before::<Space>()?;
    let ray = eye.turn.forward();
    let what = What::layers(layer::SOLID).without(LAYER_GEAR).but(player);
    let hit = space.ray(world, eye, ray * PLACE_REACH, what)?;
    if hit.normal.y < 0.95 {
        return None;
    }
    let at = eye.at.narrow() + ray * (PLACE_REACH * hit.part);
    if !(-0.05..=0.55).contains(&at.y) {
        return None;
    }
    let base = spec(PART_DOB_BASE);
    let check_spot = Spot {
        at: (at + Vec3::Y * (BEARING_HEIGHT * 0.5 + 0.04)).wide(),
        turn: Quat::NONE,
        place: eye.place,
    };
    let clearance = Form::of(&Collider {
        size: Vec3::new(base.size.x * 0.9, base.size.y - 0.06, base.size.z * 0.9),
        form: form::CYLINDER,
        ..Collider::default()
    });
    if !space.touching(world, clearance, &check_spot, 0.0, what).is_empty() {
        return None;
    }
    let flat = ray.along_plane(Vec3::Y).direction_or(-Vec3::Z);
    Some((at, atan2(-flat.x, -flat.z)))
}

/// Compute primary (`E`), secondary disassemble (`X`), and drop (`Q`) options for `player`,
/// along with the distance along the player's aim ray to the targeted gear item if any.
pub fn inspect_actions_with_distance(world: &World, player: Entity) -> (ActionSet, Option<f32>) {
    let Some(eye) = player_eye(world, player) else { return (ActionSet::default(), None) };
    let gear = all_gear(world);

    if let Some(held) = carried_item(world, player) {
        let Some(held_item) = world.get::<GearItem>(held).copied() else {
            return (ActionSet::default(), None);
        };
        let held_spec = spec(held_item.kind);
        let drop = Some(ItemAction::Drop(held));

        if let Some((_, along)) =
            aim_score(&eye, held_spec.home_at, held_spec.pick_radius.max(0.30), INTERACT_REACH)
            && line_clear(world, &eye, held_spec.home_at, player)
        {
            return (
                ActionSet { primary: Some(ItemAction::PutHome(held)), secondary: None, drop },
                Some(along),
            );
        }
        let mut best_fit: Option<(f32, f32, Entity)> = None;
        for (entity, spot, item) in &gear {
            if *entity == held || !can_fit_onto(world, held_item.kind, *entity, spot, item) {
                continue;
            }
            let center = item_center(spot, item.kind);
            if let Some((perp, along)) =
                aim_score(&eye, center, spec(item.kind).pick_radius.max(0.45), INTERACT_REACH)
                && line_clear(world, &eye, center, player)
                && best_fit.is_none_or(|(best, _, _)| perp < best)
            {
                best_fit = Some((perp, along, *entity));
            }
        }
        if let Some((_, along, parent)) = best_fit {
            return (
                ActionSet { primary: Some(ItemAction::Fit { item: held, parent }), secondary: None, drop },
                Some(along),
            );
        }
        if held_item.kind == PART_DOB_BASE
            && let Some((at, yaw)) = find_ground_placement(world, &eye, player)
        {
            let along = (at - eye.at.narrow()).length();
            return (
                ActionSet {
                    primary: Some(ItemAction::PlaceBase { item: held, at, yaw }),
                    secondary: None,
                    drop,
                },
                Some(along),
            );
        }
        return (ActionSet { primary: None, secondary: None, drop }, None);
    }

    let mut best: Option<(f32, f32, Entity, GearItem)> = None;
    for (entity, spot, item) in &gear {
        if item.state == STATE_CARRIED {
            continue;
        }
        let center = item_center(spot, item.kind);
        let radius = spec(item.kind).pick_radius;
        if let Some((perp, along)) = aim_score(&eye, center, radius, INTERACT_REACH)
            && line_clear(world, &eye, center, player)
        {
            let norm = perp / (radius + 0.055 * along);
            if best.is_none_or(|(bn, ba, _, _)| {
                (norm - bn).abs() > 0.05 && norm < bn || ((norm - bn).abs() <= 0.05 && along < ba)
            }) {
                best = Some((norm, along, *entity, *item));
            }
        }
    }
    let Some((_, along, entity, item)) = best else { return (ActionSet::default(), None) };

    let set = match item.state {
        STATE_HOME | STATE_LOOSE => {
            ActionSet { primary: Some(ItemAction::PickUp(entity)), ..ActionSet::default() }
        }
        STATE_FITTED => {
            let (primary, secondary) = match item.kind {
                PART_DOB_BASE => {
                    let tube = gear
                        .iter()
                        .find(|(_, _, g)| {
                            g.kind == PART_BIG_TUB_8 && g.state == STATE_FITTED && g.parent == entity
                        })
                        .map(|(e, _, _)| *e);
                    match tube {
                        Some(tube) => (can_observe(world, tube).then_some(ItemAction::Observe(tube)), None),
                        None => (Some(ItemAction::PickUp(entity)), Some(ItemAction::Remove(entity))),
                    }
                }
                PART_BIG_TUB_8 => (
                    can_observe(world, entity).then_some(ItemAction::Observe(entity)),
                    Some(ItemAction::Remove(entity)),
                ),
                PART_FINDER_850 | PART_EYEPIECE_32 | PART_EYEPIECE_9 => (
                    (!item.parent.is_none() && can_observe(world, item.parent))
                        .then_some(ItemAction::Observe(item.parent)),
                    Some(ItemAction::Remove(entity)),
                ),
                _ => (None, None),
            };
            ActionSet { primary, secondary, drop: None }
        }
        _ => ActionSet::default(),
    };
    (set, Some(along))
}

/// Compute primary (`E`), secondary disassemble (`X`), and drop (`Q`) options for `player`.
pub fn inspect_actions(world: &World, player: Entity) -> ActionSet {
    inspect_actions_with_distance(world, player).0
}

pub fn target_action(world: &World, player: Entity) -> Option<ItemAction> {
    inspect_actions(world, player).primary
}

pub fn secondary_action(world: &World, player: Entity) -> Option<ItemAction> {
    inspect_actions(world, player).secondary
}

pub fn drop_action(world: &World, player: Entity) -> Option<ItemAction> {
    carried_item(world, player).map(ItemAction::Drop)
}

fn carry_spot(world: &World, holder: Entity, kind: u32) -> Option<Spot> {
    let eye = player_eye(world, holder)?;
    let at = eye.at + eye.turn.turn(spec(kind).carry_offset).wide();
    let fwd = eye.turn.forward().along_plane(Vec3::Y).direction_or(-Vec3::Z);
    Some(Spot { at, turn: Quat::around(Vec3::Y, atan2(-fwd.x, -fwd.z)), place: eye.place })
}

fn park_home(world: &mut World, entity: Entity, place: Entity, mut gear: GearItem) {
    let part = spec(gear.kind);
    gear.state = STATE_HOME;
    gear.holder = Entity::NONE;
    gear.parent = Entity::NONE;
    world.insert(entity, gear);
    world.insert(entity, Spot { at: part.home_at.wide(), turn: part.home_turn, place });
    world.insert(entity, collider_for(part, true));
    world.insert(entity, sleeping());
}

pub fn pick_up(world: &mut World, player: Entity, item: Entity) -> bool {
    if carried_item(world, player).is_some() {
        return false;
    }
    let Some(mut gear) = world.get::<GearItem>(item).copied() else { return false };
    if gear.state == STATE_CARRIED
        || (gear.state == STATE_FITTED
            && gear.kind == PART_DOB_BASE
            && has_child_of_kind(world, item, PART_BIG_TUB_8))
    {
        return false;
    }
    gear.state = STATE_CARRIED;
    gear.holder = player;
    gear.parent = Entity::NONE;
    world.insert(item, gear);
    world.insert(item, collider_for(spec(gear.kind), false));
    world.insert(item, sleeping());
    if let Some(spot) = carry_spot(world, player, gear.kind) {
        world.insert(item, spot);
    }
    sync_fitted_transforms(world);
    true
}

pub fn put_home(world: &mut World, player: Entity, item: Entity) -> bool {
    let Some(gear) = world.get::<GearItem>(item).copied() else { return false };
    if gear.state != STATE_CARRIED || gear.holder != player {
        return false;
    }
    let Some(place) = world.get::<Spot>(item).map(|s| s.place) else { return false };
    park_home(world, item, place, gear);
    sync_fitted_transforms(world);
    true
}

pub fn place_base(world: &mut World, player: Entity, item: Entity, at: Vec3, yaw: f32) -> bool {
    let Some(mut gear) = world.get::<GearItem>(item).copied() else { return false };
    if gear.kind != PART_DOB_BASE || gear.state != STATE_CARRIED || gear.holder != player {
        return false;
    }
    let Some(place) = world.get::<Spot>(item).map(|s| s.place) else { return false };
    gear.state = STATE_FITTED;
    gear.holder = Entity::NONE;
    gear.parent = Entity::NONE;
    gear.az = (-yaw).rem_euclid(TAU);
    world.insert(item, gear);
    world.insert(item, Spot { at: at.wide(), turn: Quat::around(Vec3::Y, -gear.az), place });
    world.insert(item, collider_for(spec(PART_DOB_BASE), true));
    world.insert(item, sleeping());
    true
}

pub fn fit_item(world: &mut World, player: Entity, item: Entity, parent: Entity) -> bool {
    let (Some(mut gear), Some(mut parent_gear), Some(parent_spot)) = (
        world.get::<GearItem>(item).copied(),
        world.get::<GearItem>(parent).copied(),
        world.get::<Spot>(parent).copied(),
    ) else {
        return false;
    };
    if gear.state != STATE_CARRIED
        || gear.holder != player
        || !can_fit_onto(world, gear.kind, parent, &parent_spot, &parent_gear)
    {
        return false;
    }
    if gear.kind == PART_BIG_TUB_8 && parent_gear.state == STATE_LOOSE {
        let fwd = parent_spot.turn.forward().along_plane(Vec3::Y).direction_or(-Vec3::Z);
        parent_gear.state = STATE_FITTED;
        parent_gear.parent = Entity::NONE;
        parent_gear.az = (-atan2(-fwd.x, -fwd.z)).rem_euclid(TAU);
        world.insert(parent, parent_gear);
        world.insert(parent, Spot { turn: Quat::around(Vec3::Y, -parent_gear.az), ..parent_spot });
        world.insert(parent, sleeping());
    }
    if gear.kind == PART_BIG_TUB_8 {
        gear.az = parent_gear.az;
    } else if is_eyepiece(gear.kind) {
        gear.focus_mm = (best_focus_mm(gear.kind) + INITIAL_DEFOCUS_MM).clamp(FOCUS_MIN_MM, FOCUS_MAX_MM);
    }
    gear.state = STATE_FITTED;
    gear.holder = Entity::NONE;
    gear.parent = parent;
    world.insert(item, gear);
    world.insert(item, collider_for(spec(gear.kind), true));
    world.insert(item, sleeping());
    sync_fitted_transforms(world);
    true
}

pub fn remove_item(world: &mut World, player: Entity, item: Entity) -> bool {
    world.get::<GearItem>(item).is_some_and(|g| g.state == STATE_FITTED) && pick_up(world, player, item)
}

pub fn drop_item(world: &mut World, player: Entity, item: Entity) -> bool {
    let Some(mut gear) = world.get::<GearItem>(item).copied() else { return false };
    if gear.state != STATE_CARRIED || gear.holder != player {
        return false;
    }
    let Some(eye) = player_eye(world, player) else { return false };
    let part = spec(gear.kind);
    let forward = eye.turn.forward();
    let flat = forward.along_plane(Vec3::Y).direction_or(-Vec3::Z);
    let desired = eye.at.narrow() + forward * if part.two_handed { 0.85 } else { 0.58 } - Vec3::Y * 0.22;
    let release = world
        .derived_before::<Space>()
        .and_then(|space| {
            let way = desired - eye.at.narrow();
            space
                .ray(world, &eye, way, What::layers(layer::SOLID).without(LAYER_GEAR).but(player))
                .map(|hit| eye.at.narrow() + way * (hit.part - 0.15).max(0.2))
        })
        .unwrap_or(desired);
    let walker_vel = world.get::<Walker>(player).map_or(Vec3::ZERO, |w| w.velocity);
    let velocity = walker_vel + flat * if part.two_handed { 0.35 } else { 0.45 } + Vec3::new(0.0, -0.25, 0.0);
    let spin = if part.two_handed { Vec3::ZERO } else { Vec3::new(0.25, 0.15, 0.20) };

    gear.state = STATE_LOOSE;
    gear.holder = Entity::NONE;
    gear.parent = Entity::NONE;
    world.insert(item, gear);
    world.insert(
        item,
        Spot { at: release.wide(), turn: Quat::around(Vec3::Y, atan2(-flat.x, -flat.z)), place: eye.place },
    );
    world.insert(item, collider_for(part, true));
    world.insert(item, mass_for(part));
    world.insert(item, Moving { velocity, spin, still_for: 0.0, ..Moving::default() });
    wake(world, item);
    sync_fitted_transforms(world);
    true
}

pub fn apply_action(world: &mut World, player: Entity, action: ItemAction) -> bool {
    match action {
        ItemAction::PickUp(item) => pick_up(world, player, item),
        ItemAction::PutHome(item) => put_home(world, player, item),
        ItemAction::PlaceBase { item, at, yaw } => place_base(world, player, item, at, yaw),
        ItemAction::Fit { item, parent } => fit_item(world, player, item, parent),
        ItemAction::Remove(item) => remove_item(world, player, item),
        ItemAction::Drop(item) => drop_item(world, player, item),
        ItemAction::Observe(tube) => can_observe(world, tube),
    }
}

pub fn sync_fitted_transforms(world: &mut World) {
    let finder_at = Vec3::new(-0.0179326, 0.1256525, -0.33);
    let finder_turn = Quat { x: 0.0, y: 0.0, z: 0.0749297, w: 0.9971888 }.normalized();
    let eye_at = Vec3::new(0.17417, -0.1243415, -0.43);
    let eye_turn = Quat { x: 0.0, y: 0.0, z: -0.8891106, w: 0.4576925 }.normalized();

    for (tube, _, item) in all_gear(world) {
        if item.kind != PART_BIG_TUB_8 || item.state != STATE_FITTED || item.parent.is_none() {
            continue;
        }
        let (Some(base_spot), Some(mut base_gear)) =
            (world.get::<Spot>(item.parent).copied(), world.get::<GearItem>(item.parent).copied())
        else {
            continue;
        };
        base_gear.az = item.az;
        world.insert(item.parent, base_gear);
        world.insert(item.parent, Spot { turn: Quat::around(Vec3::Y, -item.az), ..base_spot });
        let bearing = base_spot.at + (Vec3::Y * BEARING_HEIGHT).wide();
        world.insert(tube, Spot { at: bearing, turn: pointing(item.az, item.alt), place: base_spot.place });
    }

    for (acc, _, item) in all_gear(world) {
        if !(item.kind == PART_FINDER_850 || is_eyepiece(item.kind))
            || item.state != STATE_FITTED
            || item.parent.is_none()
        {
            continue;
        }
        let (Some(tube_spot), Some(tube_gear)) =
            (world.get::<Spot>(item.parent).copied(), world.get::<GearItem>(item.parent).copied())
        else {
            continue;
        };
        let (local_at, local_turn) = if item.kind == PART_FINDER_850 {
            (finder_at, finder_turn)
        } else {
            (eye_at + eye_turn.up() * ((item.focus_mm - 25.0) * 0.001), eye_turn)
        };
        let at = tube_spot.at + tube_spot.turn.turn(local_at).wide();
        world.insert(
            acc,
            Spot { at, turn: (tube_spot.turn * local_turn).normalized(), place: tube_spot.place },
        );
        // Accessories only act as solid world colliders while their parent tube is seated
        // on the base; when the tube is carried or loose under das_forces, keeping them solid
        // makes the tube collide endlessly against its own mounted accessories.
        let solid = tube_gear.state == STATE_FITTED;
        if world.get::<Collider>(acc).is_none_or(|c| (c.layers & layer::SOLID != 0) != solid) {
            world.insert(acc, collider_for(spec(item.kind), solid));
        }
    }
}

/// Step `das_forces` for loose items, track carried & fitted items, and rescue items below `y = -1.0`.
pub fn step_gear(world: &mut World, dt: f32) {
    for (entity, _, item) in all_gear(world) {
        if item.state != STATE_LOOSE {
            world.insert(entity, sleeping());
        }
    }
    world.refresh::<Space>();
    step_forces(world, dt);

    let blend = (dt * 18.0).clamp(0.0, 1.0);
    for (entity, spot, item) in all_gear(world) {
        match item.state {
            STATE_HOME => {
                let part = spec(item.kind);
                world.insert(
                    entity,
                    Spot { at: part.home_at.wide(), turn: part.home_turn, place: spot.place },
                );
                world.insert(entity, sleeping());
            }
            STATE_CARRIED => {
                if let Some(goal) = carry_spot(world, item.holder, item.kind) {
                    let at = spot.at + (goal.at - spot.at) * f64::from(blend);
                    world.insert(
                        entity,
                        Spot { at, turn: spot.turn.blend(goal.turn, blend), place: goal.place },
                    );
                }
                world.insert(entity, sleeping());
            }
            STATE_LOOSE if !spot.at.y.is_finite() || spot.at.y < -1.0 => {
                park_home(world, entity, spot.place, item);
            }
            STATE_FITTED => {
                world.insert(entity, sleeping());
            }
            _ => {}
        }
    }
    sync_fitted_transforms(world);
}
