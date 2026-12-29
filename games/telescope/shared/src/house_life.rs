//! Gap #7: Living House & Backyard Immersion State Machine (`HouseLife`).
//!
//! Pure deterministic Rust built exclusively on `das_entity` and `das_math` (zero platform
//! transcendentals, zero `HashMap`, zero wall-clock reads). Fixed-size zero-padding `repr(C)`
//! component (`Audience::Nearby`) powering all interactive house & backyard immersion features
//! matching `yard_extras.pack` (`binoculars`, `rubber_duck`, `garden_gnome`, `curtain_panel`):
//!
//! 1. **Sittable Furniture & Bedroom Star-Gazing** (`SeatId`, `seat_pose`, `ceiling_stars_glow`)
//! 2. **Drawable Window Curtains** (`CURTAIN_COUNT = 3`: Living Room, Bedroom, Den; 85% light block)
//! 3. **Kitchen Fridge Door, Interior Cool-White Light & Astronomy Notes**
//! 4. **Bathroom Rubber Duck** (spring-damped squash `1.0 → 0.62 → 1.0` + squeak counter)
//! 5. **Wandering Backyard Garden Gnome** (6 yard spots, deterministic weeping-angel relocation)
//! 6. **Occasional Neighbor Motion-Sensor Floodlight** (240–360 s cycle, 7.0 s halogen glare pulse)
//! 7. **Living Room Coffee-Table 10×50 Binoculars** (`OnCoffeeTable` / `Pocketed` / `RaisedToEyes`)

use das_entity::{World, component};
use das_math::{Random, Vec3, atan2, cos, exp, sin};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

pub const DEG: f32 = PI / 180.0;

/// Default deterministic seed for gnome relocations and neighbor motion-sensor floodlight timing.
pub const DEFAULT_SEED: u64 = 0x5445_4C45_4C49_4645; // "TELELIFE"

// ---------------------------------------------------------------------------
// 1. Sittable Furniture & Bedroom Ceiling Glow-in-the-Dark Stars
// ---------------------------------------------------------------------------

/// Standing eye height matching `telescope_shared::STAND_EYES`.
pub const STAND_EYE_HEIGHT_M: f32 = 1.54;
/// Smooth sit/stand camera transition speed (`~0.25 s`).
pub const SEAT_BLEND_SPEED: f32 = 4.0;
/// Exponential charging time constant while bedroom ceiling lamps are on (`~95%` in 24 s).
pub const CEILING_STAR_CHARGE_TAU_S: f32 = 8.0;
/// Exponential afterglow decay lifetime (`1/e` at `120 s`) once the bedroom light switches off.
pub const CEILING_STAR_DECAY_TAU_S: f32 = 120.0;

/// Named sittable furniture slots across the house and observing patio.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum SeatId {
    #[default]
    None = 0,
    PatioObservingChair = 1,
    LivingSofa = 2,
    LivingArmchair = 3,
    KitchenStoolWest = 4,
    KitchenStoolEast = 5,
    BedroomBed = 6,
}

impl SeatId {
    pub const COUNT: usize = 7;

    pub const ALL: [Self; Self::COUNT] = [
        Self::None,
        Self::PatioObservingChair,
        Self::LivingSofa,
        Self::LivingArmchair,
        Self::KitchenStoolWest,
        Self::KitchenStoolEast,
        Self::BedroomBed,
    ];

    pub const fn as_u8(self) -> u8 {
        self as u8
    }

    pub const fn from_u8(raw: u8) -> Self {
        match raw {
            1 => Self::PatioObservingChair,
            2 => Self::LivingSofa,
            3 => Self::LivingArmchair,
            4 => Self::KitchenStoolWest,
            5 => Self::KitchenStoolEast,
            6 => Self::BedroomBed,
            _ => Self::None,
        }
    }

    pub const fn is_seated(self) -> bool {
        !matches!(self, Self::None)
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::None => "standing",
            Self::PatioObservingChair => "observing chair",
            Self::LivingSofa => "living room sofa",
            Self::LivingArmchair => "living room armchair",
            Self::KitchenStoolWest => "west kitchen stool",
            Self::KitchenStoolEast => "east kitchen stool",
            Self::BedroomBed => "bedroom bed",
        }
    }

    pub fn pose(self) -> SeatPose {
        seat_pose(self)
    }
}

/// World-space camera anchor, eye offset, facing direction, and pitch limits for a seat.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SeatPose {
    pub seat: SeatId,
    /// Floor or base anchor position in world metres (`+X` east, `+Y` up, `+Z` south).
    pub anchor: Vec3,
    /// Eye height above `anchor.y` in metres.
    pub eye_height: f32,
    /// Horizontal unit facing direction when first seated.
    pub facing: Vec3,
    /// Natural initial look pitch in radians (`+` up; `BedroomBed` tilts upward toward ceiling stars).
    pub default_pitch_rad: f32,
    /// Minimum allowed look pitch in radians.
    pub min_pitch_rad: f32,
    /// Maximum allowed look pitch in radians.
    pub max_pitch_rad: f32,
    /// True when lying reclined (e.g. `BedroomBed` gazing up at glow-in-the-dark ceiling stars).
    pub reclined: bool,
}

impl SeatPose {
    /// World-space eye coordinates while seated.
    pub fn eye_world_pos(self) -> Vec3 {
        Vec3::new(self.anchor.x, self.anchor.y + self.eye_height, self.anchor.z)
    }

    /// Compass yaw in radians (`0` = north `-Z`, `π/2` = east `+X`, `π` = south `+Z`).
    pub fn facing_yaw_rad(self) -> f32 {
        atan2(self.facing.x, -self.facing.z).rem_euclid(TAU)
    }

    /// Clamp a candidate camera pitch angle to this seat's ergonomic range.
    pub fn clamp_pitch(self, pitch_rad: f32) -> f32 {
        if !pitch_rad.is_finite() {
            return self.default_pitch_rad;
        }
        pitch_rad.clamp(self.min_pitch_rad, self.max_pitch_rad)
    }
}

/// Exact world pose, eye height, facing direction, and pitch allowance for every `SeatId`.
///
/// Coordinates align with `patio_props.rs` (`CHAIR`) and `house_props.rs` / `house_props.py`
/// (sofa, armchair, kitchen island stools, and bedroom platform bed under the `y = 3.08 m` ceiling).
pub fn seat_pose(seat: SeatId) -> SeatPose {
    match seat {
        SeatId::None => SeatPose {
            seat,
            anchor: Vec3::ZERO,
            eye_height: STAND_EYE_HEIGHT_M,
            facing: Vec3::new(0.0, 0.0, -1.0),
            default_pitch_rad: 0.0,
            min_pitch_rad: -85.0 * DEG,
            max_pitch_rad: 85.0 * DEG,
            reclined: false,
        },
        SeatId::PatioObservingChair => {
            // `patio_props::CHAIR` at (-2.11, 0.035, 2.045), angled toward telescope pad (0, 0, -0.7).
            let facing = Vec3::new(2.11, 0.0, -2.745).direction_or(Vec3::new(0.61, 0.0, -0.792));
            SeatPose {
                seat,
                anchor: Vec3::new(-2.11, 0.035, 2.045),
                eye_height: 1.08,
                facing,
                default_pitch_rad: 7.0 * DEG,
                min_pitch_rad: -38.0 * DEG,
                max_pitch_rad: 78.0 * DEG,
                reclined: false,
            }
        }
        SeatId::LivingSofa => SeatPose {
            seat,
            anchor: Vec3::new(-5.60, 0.36, -13.35),
            eye_height: 0.98,
            facing: Vec3::new(0.0, 0.0, 1.0),
            default_pitch_rad: 0.0,
            min_pitch_rad: -40.0 * DEG,
            max_pitch_rad: 64.0 * DEG,
            reclined: false,
        },
        SeatId::LivingArmchair => {
            // `modern_arm_chair_01` at (-7.0, 0.36, -11.05), facing coffee table (-5.6, -12.2).
            let facing = Vec3::new(1.40, 0.0, -1.15).direction_or(Vec3::new(0.772, 0.0, -0.635));
            SeatPose {
                seat,
                anchor: Vec3::new(-7.00, 0.36, -11.05),
                eye_height: 1.00,
                facing,
                default_pitch_rad: 0.0,
                min_pitch_rad: -40.0 * DEG,
                max_pitch_rad: 64.0 * DEG,
                reclined: false,
            }
        }
        SeatId::KitchenStoolWest => SeatPose {
            seat,
            anchor: Vec3::new(3.30, 0.36, -13.12),
            eye_height: 1.22,
            facing: Vec3::new(0.0, 0.0, 1.0),
            default_pitch_rad: -3.0 * DEG,
            min_pitch_rad: -48.0 * DEG,
            max_pitch_rad: 66.0 * DEG,
            reclined: false,
        },
        SeatId::KitchenStoolEast => SeatPose {
            seat,
            anchor: Vec3::new(4.10, 0.36, -13.12),
            eye_height: 1.22,
            facing: Vec3::new(0.0, 0.0, 1.0),
            default_pitch_rad: -3.0 * DEG,
            min_pitch_rad: -48.0 * DEG,
            max_pitch_rad: 66.0 * DEG,
            reclined: false,
        },
        SeatId::BedroomBed => SeatPose {
            // Head near west headboard (-7.71), body along +X; tilts naturally up toward ceiling stars.
            seat,
            anchor: Vec3::new(-7.05, 0.36, -16.00),
            eye_height: 0.72,
            facing: Vec3::new(1.0, 0.0, 0.0),
            default_pitch_rad: 73.0 * DEG,
            min_pitch_rad: 15.0 * DEG,
            max_pitch_rad: 88.0 * DEG,
            reclined: true,
        },
    }
}

/// Pure helper advancing glow-in-the-dark bedroom ceiling star phosphor charge (`0.0..=1.0`).
///
/// Charges exponentially toward `1.0` when `bedroom_light_on` is `true`, and decays exponentially
/// with a `120 s` lifetime (`CEILING_STAR_DECAY_TAU_S`) when switched off.
pub fn step_ceiling_star_charge(current_charge: f32, bedroom_light_on: bool, dt: f32) -> f32 {
    let charge = if current_charge.is_finite() { current_charge.clamp(0.0, 1.0) } else { 0.0 };
    let dt = clean_dt(dt);
    if dt == 0.0 {
        return charge;
    }
    if bedroom_light_on {
        let next = 1.0 - (1.0 - charge) * exp(-dt / CEILING_STAR_CHARGE_TAU_S);
        next.clamp(0.0, 1.0)
    } else {
        (charge * exp(-dt / CEILING_STAR_DECAY_TAU_S)).clamp(0.0, 1.0)
    }
}

/// Visible phosphor emission (`0.0..=1.0`) of bedroom ceiling stars: washed out while the bedroom
/// lamp is switched on, glowing softly at full stored charge once the room goes dark.
pub fn ceiling_star_visibility(charge: f32, bedroom_light_on: bool) -> f32 {
    if bedroom_light_on || !charge.is_finite() { 0.0 } else { charge.clamp(0.0, 1.0) }
}

// ---------------------------------------------------------------------------
// 2. Drawable Window Curtains (Living Room, Bedroom, Den)
// ---------------------------------------------------------------------------

pub const CURTAIN_LIVING: usize = 0;
pub const CURTAIN_BEDROOM: usize = 1;
pub const CURTAIN_DEN: usize = 2;
pub const CURTAIN_COUNT: usize = 3;

/// Smooth full-stroke curtain slide duration in seconds (`0.0 ↔ 1.0`).
pub const CURTAIN_SLIDE_DURATION_S: f32 = 0.45;
/// Local-X scale when bunched open (`yard_extras_models.py`: `0.22..=1.00`).
pub const CURTAIN_OPEN_WIDTH_SCALE: f32 = 0.22;
/// Local-X scale when drawn completely shut.
pub const CURTAIN_CLOSED_WIDTH_SCALE: f32 = 1.00;
/// Fraction of indoor room light spill blocked by fully drawn curtains (`85%`).
pub const CURTAIN_LIGHT_BLOCK_FRACTION: f32 = 0.85;

/// Stray-light weights matching `house_state::STRAY_WEIGHTS` for the three curtained rooms.
pub const CURTAIN_ROOM_STRAY_WEIGHTS: [f32; CURTAIN_COUNT] = [
    0.20, // Living room
    0.05, // Bedroom
    0.05, // Den
];

/// Architectural mounting specification for each drawable curtain window.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CurtainSpec {
    pub index: usize,
    pub room: &'static str,
    /// Top-center rod anchor position in world metres (`yard_models.py` window reveals).
    pub rod_center: Vec3,
    /// Outward room-facing normal of the window plane.
    pub outward_normal: Vec3,
    /// Total window span width in metres.
    pub window_width_m: f32,
    /// Curtain drop height in metres.
    pub drop_height_m: f32,
}

pub const CURTAINS: [CurtainSpec; CURTAIN_COUNT] = [
    CurtainSpec {
        index: CURTAIN_LIVING,
        room: "living room",
        rod_center: Vec3::new(-5.30, 2.482, -10.273),
        outward_normal: Vec3::new(0.0, 0.0, 1.0),
        window_width_m: 1.90,
        drop_height_m: 1.50,
    },
    CurtainSpec {
        index: CURTAIN_BEDROOM,
        room: "bedroom",
        rod_center: Vec3::new(-4.30, 2.507, -17.727),
        outward_normal: Vec3::new(0.0, 0.0, -1.0),
        window_width_m: 1.80,
        drop_height_m: 1.50,
    },
    CurtainSpec {
        index: CURTAIN_DEN,
        room: "den",
        rod_center: Vec3::new(3.50, 2.507, -17.727),
        outward_normal: Vec3::new(0.0, 0.0, -1.0),
        window_width_m: 1.80,
        drop_height_m: 1.10,
    },
];

/// Map curtain slide fraction `0.0` (open) → `1.0` (shut) to panel local-X scale `0.22×` → `1.00×`.
pub fn curtain_panel_width_scale(curtain_closed_t: f32) -> f32 {
    let t = if curtain_closed_t.is_finite() { curtain_closed_t.clamp(0.0, 1.0) } else { 0.0 };
    CURTAIN_OPEN_WIDTH_SCALE + (CURTAIN_CLOSED_WIDTH_SCALE - CURTAIN_OPEN_WIDTH_SCALE) * t
}

/// Real astronomical light-spill multiplier (`1.0` open → `0.15` drawn shut, blocking `85%`).
///
/// Drawing indoor curtains lets observers keep a room lamp lit indoors while preserving Bortle 4
/// dark adaptation out on the patio.
pub fn curtain_light_spill_factor(curtain_closed_t: f32) -> f32 {
    let t = if curtain_closed_t.is_finite() { curtain_closed_t.clamp(0.0, 1.0) } else { 0.0 };
    1.0 - CURTAIN_LIGHT_BLOCK_FRACTION * t
}

// ---------------------------------------------------------------------------
// 3. Kitchen Fridge Door, Interior Light & Astronomy Fridge Notes
// ---------------------------------------------------------------------------

/// Maximum fridge door swing angle in degrees (`0° → 82°`), capped so the door leaf,
/// brushed-steel handle, and interior `fridge_bins` liner all clear the adjacent green kitchen
/// north wall (`z = -13.940 m`) with generous positive margin while keeping the full interior open.
pub const FRIDGE_MAX_ANGLE_DEG: f32 = 82.0;
/// Full-swing duration for the refrigerator door (`0.40 s`).
pub const FRIDGE_SWING_DURATION_S: f32 = 0.40;
/// Door-switch threshold fraction where the interior cool-white fridge lamp clicks on.
pub const FRIDGE_LIGHT_SWITCH_THRESHOLD: f32 = 0.02;
/// Mild stray-light contribution to the sky when the kitchen fridge is left wide open.
pub const FRIDGE_STRAY_MAX: f32 = 0.06;
/// Mild kitchen white-light exposure when standing in the kitchen with the fridge door open.
pub const FRIDGE_KITCHEN_EXPOSURE_MAX: f32 = 0.30;
/// Kitchen refrigerator door hinge world anchor (east kitchen wall, flush with carved opening).
pub const FRIDGE_DOOR_HINGE: Vec3 = Vec3::new(5.610, 1.523, -13.908);
/// Cool-white interior fridge bulb world position.
pub const FRIDGE_LIGHT_POS: Vec3 = Vec3::new(5.78, 1.65, -13.44);

/// Handwritten astronomy notes & magnets pinned to the kitchen fridge door.
pub const FRIDGE_NOTES: [&str; 4] = [
    "Don't forget the red headlamp! — M",
    "Mars opposition tonight! Look SE",
    "Leftover chili — microwave 2 min",
    "Clear Sky Chart: 5/5 Transparency",
];

// ---------------------------------------------------------------------------
// 4. Bathroom Rubber Duck (`rubber_duck`)
// ---------------------------------------------------------------------------

/// Resting position on the bathroom tub rim (`house_props.py`).
pub const RUBBER_DUCK_POS: Vec3 = Vec3::new(0.42, 0.94, -17.113);
/// Total squash-and-bounce animation duration in seconds.
pub const DUCK_ANIM_DURATION_S: f32 = 0.65;
/// Initial fast press stroke duration (`1.0 → 0.62`).
pub const DUCK_PRESS_DURATION_S: f32 = 0.08;
/// Minimum vertical squash factor at peak compression (`0.62`).
pub const DUCK_MIN_SQUASH: f32 = 0.62;
/// Spring-damper decay constant for rubber rebound (`s^-1`).
pub const DUCK_SPRING_DAMPING: f32 = 5.8;
/// Harmonic bounce angular frequency (`rad/s`).
pub const DUCK_SPRING_OMEGA: f32 = 24.0;

/// Compute the spring-damped vertical squash factor (`1.0 → 0.62 → 1.0` with harmonic bounce)
/// from remaining animation time `remaining_s` in `0.0..=DUCK_ANIM_DURATION_S`.
pub fn duck_squash_factor(remaining_s: f32) -> f32 {
    if !remaining_s.is_finite() || remaining_s <= 0.0 {
        return 1.0;
    }
    let elapsed = (DUCK_ANIM_DURATION_S - remaining_s).clamp(0.0, DUCK_ANIM_DURATION_S);
    let depth = 1.0 - DUCK_MIN_SQUASH;
    if elapsed <= DUCK_PRESS_DURATION_S {
        let u = elapsed / DUCK_PRESS_DURATION_S;
        1.0 - depth * sin(u * FRAC_PI_2)
    } else {
        let t = elapsed - DUCK_PRESS_DURATION_S;
        let raw = 1.0 - depth * exp(-DUCK_SPRING_DAMPING * t) * cos(DUCK_SPRING_OMEGA * t);
        // Feather cleanly into exact 1.0 over the final 50 ms so rest has zero pop.
        let tail = (remaining_s / 0.05).clamp(0.0, 1.0);
        1.0 + (raw - 1.0) * tail
    }
}

/// Volume-preserving squash & stretch `Vec3` scale (`x * y * z ≈ 1.0`) for `rubber_duck`.
pub fn duck_squash_scale_vec3(remaining_s: f32) -> Vec3 {
    let sy = duck_squash_factor(remaining_s).max(0.25);
    let sxz = 1.0 / sy.sqrt();
    Vec3::new(sxz, sy, sxz)
}

// ---------------------------------------------------------------------------
// 5. Wandering Backyard Garden Gnome (`garden_gnome`)
// ---------------------------------------------------------------------------

pub const GNOME_SPOT_COUNT: usize = 6;
/// Camera dot-product threshold: `dot < 0.15` means outside the player's viewing frustum.
pub const GNOME_VIEW_DOT_THRESHOLD: f32 = 0.15;
/// Seconds the gnome must remain unobserved before relocating.
pub const GNOME_UNSEEN_RELOCATE_S: f32 = 45.0;
/// Minimum distance in metres between player and gnome before a relocation may trigger.
pub const GNOME_MIN_PLAYER_DIST_M: f32 = 3.5;

/// A named backyard perch for the wandering garden gnome (`garden_gnome` faces `+Z` at `yaw = 0`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GnomeSpot {
    pub index: usize,
    pub label: &'static str,
    pub pos: Vec3,
    pub yaw_rad: f32,
}

/// Six obstacle-free backyard spots aligned with `yard.rs` & `foliage.rs`.
pub const GNOME_SPOTS: [GnomeSpot; GNOME_SPOT_COUNT] = [
    GnomeSpot { index: 0, label: "beside deck planter", pos: Vec3::new(-2.94, 0.0, -5.87), yaw_rad: 0.72 },
    GnomeSpot { index: 1, label: "under oak tree", pos: Vec3::new(-9.40, 0.0, 5.20), yaw_rad: 1.05 },
    GnomeSpot { index: 2, label: "by shed corner", pos: Vec3::new(5.45, 0.0, -3.55), yaw_rad: -0.85 },
    GnomeSpot { index: 3, label: "near porch steps", pos: Vec3::new(1.55, 0.0, -5.95), yaw_rad: 0.25 },
    GnomeSpot { index: 4, label: "along east fence", pos: Vec3::new(11.10, 0.0, 4.80), yaw_rad: -1.35 },
    GnomeSpot { index: 5, label: "peeking near patio edge", pos: Vec3::new(2.75, 0.0, 2.55), yaw_rad: -2.35 },
];

/// Returns `true` when `spot_pos` lies inside the player's outdoor forward frustum (`dot >= 0.15`).
/// Always returns `false` when `player_indoors` is `true` (house walls occlude the yard gnome).
pub fn is_spot_in_view(spot_pos: Vec3, player_pos: Vec3, player_forward: Vec3, player_indoors: bool) -> bool {
    if player_indoors || !spot_pos.is_finite() || !player_pos.is_finite() {
        return false;
    }
    let delta = spot_pos - player_pos;
    if delta.length_squared() < 1e-6 {
        return true;
    }
    let Some(fwd) = player_forward.direction() else {
        return false;
    };
    let to_spot = delta.direction_or(Vec3::Z);
    to_spot.dot(fwd) >= GNOME_VIEW_DOT_THRESHOLD
}

// ---------------------------------------------------------------------------
// 6. Occasional Neighbor Motion-Sensor Floodlight
// ---------------------------------------------------------------------------

/// Minimum seconds between motion-sensor floodlight events (`240 s`).
pub const FLOODLIGHT_MIN_INTERVAL_S: f32 = 240.0;
/// Maximum seconds between motion-sensor floodlight events (`360 s`).
pub const FLOODLIGHT_MAX_INTERVAL_S: f32 = 360.0;
/// Default initial cooldown for `HouseLife::default()` (midway inside `240..=360 s`).
pub const FLOODLIGHT_INITIAL_COOLDOWN_S: f32 = 285.0;
/// Active pulse duration when the motion sensor trips (`7.0 s`).
pub const FLOODLIGHT_DURATION_S: f32 = 7.0;
/// Fast halogen filament ramp-up duration (`0.35 s`).
pub const FLOODLIGHT_RAMP_UP_S: f32 = 0.35;
/// Filament thermal afterglow decay at the tail of the 7 s burst (`0.50 s`).
pub const FLOODLIGHT_DECAY_S: f32 = 0.50;
/// Peak temporary sky stray-light glare contributed during the motion-sensor floodlight pulse.
pub const FLOODLIGHT_STRAY_PEAK: f32 = 0.42;
/// Peak outdoor white-light eye exposure from the neighbor's security halogen lamp.
pub const FLOODLIGHT_OUTDOOR_EXPOSURE_PEAK: f32 = 0.55;
/// World position of the neighbor's west-facing motion-sensor porch floodlight.
pub const NEIGHBOR_FLOODLIGHT_POS: Vec3 = Vec3::new(18.2, 3.1, -1.0);
/// Subtle HUD toast triggered whenever the neighbor's motion light clicks on.
pub const FLOODLIGHT_TOAST: &str =
    "Neighbor's porch motion light tripped — shield your eyes for a few seconds";

/// Halogen intensity envelope (`0.0..=1.0`) for `elapsed_s` inside a `7.0 s` motion-sensor pulse.
pub fn floodlight_envelope(elapsed_s: f32) -> f32 {
    if !elapsed_s.is_finite() || elapsed_s <= 0.0 || elapsed_s >= FLOODLIGHT_DURATION_S {
        return 0.0;
    }
    if elapsed_s < FLOODLIGHT_RAMP_UP_S {
        let u = elapsed_s / FLOODLIGHT_RAMP_UP_S;
        // Brisk concave quartz-halogen filament warm-up.
        1.0 - (1.0 - u) * (1.0 - u)
    } else if elapsed_s > FLOODLIGHT_DURATION_S - FLOODLIGHT_DECAY_S {
        let u = (FLOODLIGHT_DURATION_S - elapsed_s) / FLOODLIGHT_DECAY_S;
        // Smooth thermal filament afterglow decay.
        u * u
    } else {
        1.0
    }
}

// ---------------------------------------------------------------------------
// 7. Living Room Coffee-Table 10×50 Binoculars (`binoculars`)
// ---------------------------------------------------------------------------

/// Coffee-table resting world position (`house_props.py` & `house_props.rs` table top `0.768 m`).
pub const BINOCULARS_TABLE_POS: Vec3 = Vec3::new(-5.35, 0.768, -12.18);
/// Resting yaw on the coffee table in radians.
pub const BINOCULARS_TABLE_YAW: f32 = 0.8;

/// Ownership & view state for the living room coffee-table 10×50 binoculars.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum BinocularsState {
    #[default]
    OnCoffeeTable = 0,
    Pocketed = 1,
    RaisedToEyes = 2,
}

impl BinocularsState {
    pub const fn as_u8(self) -> u8 {
        self as u8
    }

    pub const fn from_u8(raw: u8) -> Self {
        match raw {
            1 => Self::Pocketed,
            2 => Self::RaisedToEyes,
            _ => Self::OnCoffeeTable,
        }
    }

    pub const fn is_carried(self) -> bool {
        !matches!(self, Self::OnCoffeeTable)
    }

    pub const fn is_raised(self) -> bool {
        matches!(self, Self::RaisedToEyes)
    }
}

/// Optical prescription of the backyard wide-field Porro-prism 10×50 binoculars.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BinocularsOptics {
    pub magnification: f32,
    pub aperture_mm: f32,
    pub true_fov_deg: f32,
    pub true_fov_rad: f32,
    pub apparent_fov_deg: f32,
    pub exit_pupil_mm: f32,
    pub inverted: bool,
    pub mirror_flipped: bool,
}

/// Classic 10×50 Porro-prism stargazing binoculars (`6.5°` true FOV, `10×` upright, `5.0 mm` exit pupil).
pub const BINOCULARS_10X50: BinocularsOptics = BinocularsOptics {
    magnification: 10.0,
    aperture_mm: 50.0,
    true_fov_deg: 6.5,
    true_fov_rad: 6.5 * DEG,
    apparent_fov_deg: 65.0,
    exit_pupil_mm: 5.0,
    inverted: false,
    mirror_flipped: false,
};

/// Showcase wide-field sky targets ideal for the 10×50 binoculars.
pub const BINOCULARS_SHOWCASE_TARGETS: [&str; 4] = ["Milky Way", "M31", "M45 Pleiades", "Double Cluster"];

/// Returns the optical specification of the coffee-table 10×50 binoculars.
pub const fn binoculars_optics() -> BinocularsOptics {
    BINOCULARS_10X50
}

// ---------------------------------------------------------------------------
// Unified Tick I/O & Replicated `HouseLife` Component
// ---------------------------------------------------------------------------

/// Per-tick world observation inputs required to advance `HouseLife`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HouseLifeTickInput {
    /// Player world position in metres.
    pub player_pos: Vec3,
    /// Player camera forward unit direction.
    pub player_forward: Vec3,
    /// `true` when the player is currently inside the house shell.
    pub player_indoors: bool,
    /// `true` when the bedroom room lamp (`LIGHT_BED`) is currently switched on.
    pub bedroom_light_on: bool,
}

impl Default for HouseLifeTickInput {
    fn default() -> Self {
        Self {
            player_pos: Vec3::new(-1.8, 0.36, -12.0),
            player_forward: Vec3::new(0.0, 0.0, 1.0),
            player_indoors: true,
            bedroom_light_on: true,
        }
    }
}

/// Edge-triggered events emitted by a single [`HouseLife::tick`] step.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct HouseLifeEvents {
    /// Current visible glow-in-the-dark brightness of bedroom ceiling stars (`0.0..=1.0`).
    pub ceiling_stars_glow: f32,
    /// `true` on the tick when the garden gnome quietly relocated to a new spot.
    pub gnome_relocated: bool,
    /// `true` on the tick when the neighbor's motion-sensor floodlight tripped on.
    pub floodlight_tripped: bool,
    /// Subtle HUD toast text on the tick when the floodlight trips on.
    pub floodlight_toast: Option<&'static str>,
}

component! {
    /// Replicated living-house & backyard immersion state (fixed-size, zero-padding `repr(C)`).
    ///
    /// Fields are laid out in strict descending alignment order (`u64`, `f32`/`u32`, `u8`/`bool`)
    /// so every byte is defined and network serialization round-trips losslessly.
    pub struct HouseLife: nearby {
        rng_state: u64 = DEFAULT_SEED,
        sim_ticks: u64 = 0,
        ceiling_star_charge: f32 = 0.0,
        seat_blend: f32 = 0.0,
        curtain_living: f32 = 0.0,
        curtain_bedroom: f32 = 0.0,
        curtain_den: f32 = 0.0,
        fridge_open_t: f32 = 0.0,
        duck_anim_t: f32 = 0.0,
        gnome_unseen_s: f32 = 0.0,
        floodlight_cooldown_s: f32 = FLOODLIGHT_INITIAL_COOLDOWN_S,
        floodlight_elapsed_s: f32 = 0.0,
        floodlight_intensity: f32 = 0.0,
        duck_squeaks: u32 = 0,
        gnome_moves: u32 = 0,
        floodlight_trips: u32 = 0,
        seat_id: u8 = 0,
        curtain_target_bits: u8 = 0,
        fridge_note_index: u8 = 0,
        gnome_spot: u8 = 0,
        binoculars_state: u8 = 0,
        fridge_open_target: bool = false,
        floodlight_active: bool = false,
        spare: u8 = 0,
    }
}

/// Register `HouseLife` with a `das_entity::World`.
pub fn register(world: &mut World) {
    world.register::<HouseLife>();
}

fn clean_dt(dt: f32) -> f32 {
    if dt.is_finite() && dt > 0.0 { dt } else { 0.0 }
}

fn step_toward(current: f32, target: f32, max_delta: f32) -> f32 {
    if current < target { (current + max_delta).min(target) } else { (current - max_delta).max(target) }
}

impl HouseLife {
    /// Construct a `HouseLife` with a custom deterministic PRNG seed and initial floodlight schedule.
    pub fn with_seed(seed: u64) -> Self {
        let mut rng = Random::new(seed);
        let initial_cooldown = rng.between(FLOODLIGHT_MIN_INTERVAL_S, FLOODLIGHT_MAX_INTERVAL_S);
        let next_state = rng.next_u64();
        Self { rng_state: next_state, floodlight_cooldown_s: initial_cooldown, ..Self::default() }
    }

    fn next_rng(&mut self, domain_salt: u64) -> Random {
        let mut rng = Random::for_each_of(self.rng_state, self.sim_ticks, domain_salt);
        self.rng_state = rng.next_u64();
        rng
    }

    // -- 1. Sittable Furniture & Bedroom Ceiling Stars --

    pub fn seat(&self) -> SeatId {
        SeatId::from_u8(self.seat_id)
    }

    pub fn is_seated(&self) -> bool {
        self.seat().is_seated()
    }

    pub fn current_seat_pose(&self) -> SeatPose {
        seat_pose(self.seat())
    }

    /// Sit on `seat` (or stand up when `SeatId::None`).
    pub fn sit(&mut self, seat: SeatId) {
        self.seat_id = seat.as_u8();
    }

    /// Stand up from any currently occupied seat.
    pub fn stand_up(&mut self) {
        self.seat_id = SeatId::None.as_u8();
    }

    /// Advance the smooth sit/stand blend factor (`0.0` standing → `1.0` seated).
    pub fn tick_seat(&mut self, dt: f32) {
        let goal = if self.is_seated() { 1.0 } else { 0.0 };
        self.seat_blend = step_toward(self.seat_blend, goal, SEAT_BLEND_SPEED * clean_dt(dt)).clamp(0.0, 1.0);
    }

    /// Advance bedroom glow-in-the-dark ceiling stars and return their current visible glow (`0.0..=1.0`).
    ///
    /// Charges toward `1.0` while `bedroom_light_on` is `true` (washed out to `0.0` visible glow by
    /// the bright room lamp), and decays softly with a `~120 s` lifetime once switched off.
    pub fn ceiling_stars_glow(&mut self, bedroom_light_on: bool, dt: f32) -> f32 {
        self.ceiling_star_charge = step_ceiling_star_charge(self.ceiling_star_charge, bedroom_light_on, dt);
        ceiling_star_visibility(self.ceiling_star_charge, bedroom_light_on)
    }

    // -- 2. Drawable Window Curtains --

    pub fn is_curtain_target_closed(&self, index: usize) -> bool {
        index < CURTAIN_COUNT && (self.curtain_target_bits & (1u8 << index)) != 0
    }

    pub fn set_curtain_closed(&mut self, index: usize, closed: bool) {
        if index < CURTAIN_COUNT {
            if closed {
                self.curtain_target_bits |= 1u8 << index;
            } else {
                self.curtain_target_bits &= !(1u8 << index);
            }
        }
    }

    pub fn toggle_curtain(&mut self, index: usize) {
        if index < CURTAIN_COUNT {
            self.curtain_target_bits ^= 1u8 << index;
        }
    }

    pub fn curtain_closed_t(&self, index: usize) -> f32 {
        match index {
            CURTAIN_LIVING => self.curtain_living,
            CURTAIN_BEDROOM => self.curtain_bedroom,
            CURTAIN_DEN => self.curtain_den,
            _ => 0.0,
        }
    }

    fn curtain_mut(&mut self, index: usize) -> Option<&mut f32> {
        match index {
            CURTAIN_LIVING => Some(&mut self.curtain_living),
            CURTAIN_BEDROOM => Some(&mut self.curtain_bedroom),
            CURTAIN_DEN => Some(&mut self.curtain_den),
            _ => None,
        }
    }

    /// Current panel width scale (`0.22×` bunched open → `1.00×` drawn shut) for `curtain_panel`.
    pub fn curtain_width_scale(&self, index: usize) -> f32 {
        curtain_panel_width_scale(self.curtain_closed_t(index))
    }

    /// Current outdoor light-spill multiplier (`1.0` open → `0.15` shut) for a curtained window.
    pub fn curtain_spill_factor(&self, index: usize) -> f32 {
        curtain_light_spill_factor(self.curtain_closed_t(index))
    }

    /// Total attenuated outdoor stray light from the three curtained rooms (Living, Bedroom, Den).
    pub fn attenuated_indoor_stray_lamps(&self, living_on: bool, bedroom_on: bool, den_on: bool) -> f32 {
        let on = [living_on, bedroom_on, den_on];
        let mut total = 0.0;
        for (i, is_on) in on.into_iter().enumerate() {
            if is_on {
                total += CURTAIN_ROOM_STRAY_WEIGHTS[i] * self.curtain_spill_factor(i);
            }
        }
        total
    }

    /// Advance all 3 window curtains smoothly over `0.45 s` (`CURTAIN_SLIDE_DURATION_S`).
    pub fn tick_curtains(&mut self, dt: f32) {
        let step = clean_dt(dt) / CURTAIN_SLIDE_DURATION_S;
        for i in 0..CURTAIN_COUNT {
            let goal = if self.is_curtain_target_closed(i) { 1.0 } else { 0.0 };
            if let Some(val) = self.curtain_mut(i) {
                *val = step_toward(*val, goal, step).clamp(0.0, 1.0);
            }
        }
    }

    // -- 3. Kitchen Fridge Door, Interior Light & Astronomy Notes --

    pub fn set_fridge_open(&mut self, open: bool) {
        self.fridge_open_target = open;
    }

    pub fn toggle_fridge(&mut self) {
        self.fridge_open_target = !self.fridge_open_target;
    }

    /// Current refrigerator door hinge opening angle in degrees (`0.0°..=FRIDGE_MAX_ANGLE_DEG`).
    pub fn fridge_angle_deg(&self) -> f32 {
        self.fridge_open_t.clamp(0.0, 1.0) * FRIDGE_MAX_ANGLE_DEG
    }

    /// Current refrigerator door hinge opening angle in radians.
    pub fn fridge_angle_rad(&self) -> f32 {
        self.fridge_angle_deg() * DEG
    }

    /// Interior cool-white refrigerator light intensity (`0.0..=1.0`).
    pub fn fridge_light_intensity(&self) -> f32 {
        let open = self.fridge_open_t.clamp(0.0, 1.0);
        if open <= FRIDGE_LIGHT_SWITCH_THRESHOLD {
            0.0
        } else {
            ((open - FRIDGE_LIGHT_SWITCH_THRESHOLD) / 0.25).clamp(0.0, 1.0)
        }
    }

    /// Mild indoor-to-yard stray light added when the kitchen fridge door is left open.
    pub fn fridge_stray_lamps(&self) -> f32 {
        let open = self.fridge_open_t.clamp(0.0, 1.0);
        FRIDGE_STRAY_MAX * self.fridge_light_intensity() * (0.25 + 0.75 * open)
    }

    /// Mild cool-white eye exposure inside the kitchen when the fridge is open.
    pub fn fridge_kitchen_exposure(&self) -> f32 {
        FRIDGE_KITCHEN_EXPOSURE_MAX * self.fridge_light_intensity()
    }

    pub fn current_fridge_note(&self) -> &'static str {
        let idx = (self.fridge_note_index as usize) % FRIDGE_NOTES.len();
        FRIDGE_NOTES[idx]
    }

    /// Advance to the next handwritten astronomy magnet note on the fridge door.
    pub fn cycle_fridge_note(&mut self) -> &'static str {
        let next = ((self.fridge_note_index as usize) + 1) % FRIDGE_NOTES.len();
        self.fridge_note_index = next as u8;
        FRIDGE_NOTES[next]
    }

    pub fn tick_fridge(&mut self, dt: f32) {
        let goal = if self.fridge_open_target { 1.0 } else { 0.0 };
        let step = clean_dt(dt) / FRIDGE_SWING_DURATION_S;
        self.fridge_open_t = step_toward(self.fridge_open_t, goal, step).clamp(0.0, 1.0);
    }

    // -- 4. Bathroom Rubber Duck --

    /// Press `E` on the bathroom rubber duck: trigger spring-damped squash and increment squeak counter.
    pub fn squeeze_duck(&mut self) -> u32 {
        self.duck_anim_t = DUCK_ANIM_DURATION_S;
        self.duck_squeaks = self.duck_squeaks.wrapping_add(1);
        self.duck_squeaks
    }

    /// Current vertical squash scale (`1.0 → 0.62 → 1.0` with harmonic rebound).
    pub fn duck_squash_scale(&self) -> f32 {
        duck_squash_factor(self.duck_anim_t)
    }

    /// Current volume-preserving 3D squash/stretch scale for `rubber_duck`.
    pub fn duck_squash_vec3(&self) -> Vec3 {
        duck_squash_scale_vec3(self.duck_anim_t)
    }

    pub fn tick_duck(&mut self, dt: f32) {
        self.duck_anim_t = (self.duck_anim_t - clean_dt(dt)).max(0.0);
    }

    // -- 5. Wandering Backyard Garden Gnome --

    pub fn gnome_spot_index(&self) -> usize {
        (self.gnome_spot as usize) % GNOME_SPOT_COUNT
    }

    pub fn gnome_spot(&self) -> GnomeSpot {
        GNOME_SPOTS[self.gnome_spot_index()]
    }

    /// Advance the weeping-angel garden gnome timer and deterministically relocate when unobserved
    /// for `>= 45 s` and the player is at least `3.5 m` away. Returns `true` if the gnome moved.
    pub fn tick_gnome(
        &mut self,
        player_pos: Vec3,
        player_forward: Vec3,
        player_indoors: bool,
        dt: f32,
    ) -> bool {
        let dt = clean_dt(dt);
        if !player_pos.is_finite() {
            return false;
        }
        let current_idx = self.gnome_spot_index();
        let current_pos = GNOME_SPOTS[current_idx].pos;

        if is_spot_in_view(current_pos, player_pos, player_forward, player_indoors) {
            self.gnome_unseen_s = 0.0;
            return false;
        }

        self.gnome_unseen_s += dt;
        let dist = current_pos.distance(player_pos);
        if self.gnome_unseen_s < GNOME_UNSEEN_RELOCATE_S || dist < GNOME_MIN_PLAYER_DIST_M {
            return false;
        }

        // Prefer spots that are both out of view and at least 3.5 m from the player.
        let mut candidates = [0usize; GNOME_SPOT_COUNT];
        let mut count = 0usize;
        for (i, spot) in GNOME_SPOTS.iter().enumerate() {
            if i == current_idx {
                continue;
            }
            if !is_spot_in_view(spot.pos, player_pos, player_forward, player_indoors)
                && spot.pos.distance(player_pos) >= GNOME_MIN_PLAYER_DIST_M
            {
                candidates[count] = i;
                count += 1;
            }
        }
        // Fallback: any other out-of-view spot if the yard geometry places all remaining ones closer.
        if count == 0 {
            for (i, spot) in GNOME_SPOTS.iter().enumerate() {
                if i != current_idx && !is_spot_in_view(spot.pos, player_pos, player_forward, player_indoors)
                {
                    candidates[count] = i;
                    count += 1;
                }
            }
        }
        if count == 0 {
            return false;
        }

        let mut rng = self.next_rng(0x474E_4F4D_4500_0000 ^ u64::from(self.gnome_moves));
        let pick = rng.below(count as u32) as usize;
        self.gnome_spot = candidates[pick] as u8;
        self.gnome_moves = self.gnome_moves.wrapping_add(1);
        self.gnome_unseen_s = 0.0;
        true
    }

    // -- 6. Neighbor Motion-Sensor Floodlight --

    pub fn is_floodlight_on(&self) -> bool {
        self.floodlight_active
    }

    /// Temporary backyard stray-light glare caused by the neighbor's motion-sensor floodlight.
    pub fn neighbor_stray_lamps(&self) -> f32 {
        FLOODLIGHT_STRAY_PEAK * self.floodlight_intensity.clamp(0.0, 1.0)
    }

    /// Temporary white-light eye exposure from the neighbor floodlight (`0.0` indoors).
    pub fn neighbor_white_exposure(&self, player_indoors: bool) -> f32 {
        if player_indoors {
            0.0
        } else {
            FLOODLIGHT_OUTDOOR_EXPOSURE_PEAK * self.floodlight_intensity.clamp(0.0, 1.0)
        }
    }

    /// Advance the neighbor motion-sensor floodlight timer. Returns `true` on the tick it trips on.
    pub fn tick_floodlight(&mut self, dt: f32) -> bool {
        let mut remaining = clean_dt(dt);
        let mut tripped = false;

        if !self.floodlight_active {
            if remaining < self.floodlight_cooldown_s {
                self.floodlight_cooldown_s -= remaining;
                self.floodlight_intensity = 0.0;
                return false;
            }
            remaining -= self.floodlight_cooldown_s;
            self.floodlight_cooldown_s = 0.0;
            self.floodlight_active = true;
            self.floodlight_elapsed_s = 0.0;
            self.floodlight_trips = self.floodlight_trips.wrapping_add(1);
            tripped = true;
        }

        self.floodlight_elapsed_s += remaining;
        if self.floodlight_elapsed_s >= FLOODLIGHT_DURATION_S {
            let overflow = self.floodlight_elapsed_s - FLOODLIGHT_DURATION_S;
            self.floodlight_active = false;
            self.floodlight_elapsed_s = 0.0;
            self.floodlight_intensity = 0.0;
            let mut rng = self.next_rng(0x464C_4F4F_4400_0000 ^ u64::from(self.floodlight_trips));
            let next_interval = rng.between(FLOODLIGHT_MIN_INTERVAL_S, FLOODLIGHT_MAX_INTERVAL_S);
            self.floodlight_cooldown_s = (next_interval - overflow).max(0.0);
        } else {
            self.floodlight_intensity = floodlight_envelope(self.floodlight_elapsed_s);
        }
        tripped
    }

    // -- 7. Living Room Coffee-Table 10×50 Binoculars --

    pub fn binoculars_state(&self) -> BinocularsState {
        BinocularsState::from_u8(self.binoculars_state)
    }

    /// Pick up the 10×50 binoculars from the living room coffee table (`OnCoffeeTable → Pocketed`).
    pub fn pickup_binoculars(&mut self) -> bool {
        if self.binoculars_state() == BinocularsState::OnCoffeeTable {
            self.binoculars_state = BinocularsState::Pocketed.as_u8();
            true
        } else {
            false
        }
    }

    /// Set the binoculars back down on the living room coffee table.
    pub fn put_down_binoculars(&mut self) -> bool {
        if self.binoculars_state() != BinocularsState::OnCoffeeTable {
            self.binoculars_state = BinocularsState::OnCoffeeTable.as_u8();
            true
        } else {
            false
        }
    }

    /// Raise carried binoculars to the eyes (`Pocketed → RaisedToEyes`).
    pub fn raise_binoculars(&mut self) -> bool {
        if self.binoculars_state() == BinocularsState::Pocketed {
            self.binoculars_state = BinocularsState::RaisedToEyes.as_u8();
            true
        } else {
            false
        }
    }

    /// Lower binoculars from the eyes back to pocket/neck strap (`RaisedToEyes → Pocketed`).
    pub fn lower_binoculars(&mut self) -> bool {
        if self.binoculars_state() == BinocularsState::RaisedToEyes {
            self.binoculars_state = BinocularsState::Pocketed.as_u8();
            true
        } else {
            false
        }
    }

    /// Toggle binoculars between `Pocketed` and `RaisedToEyes`. Returns `false` if still on table.
    pub fn toggle_binoculars_raised(&mut self) -> bool {
        match self.binoculars_state() {
            BinocularsState::Pocketed => {
                self.binoculars_state = BinocularsState::RaisedToEyes.as_u8();
                true
            }
            BinocularsState::RaisedToEyes => {
                self.binoculars_state = BinocularsState::Pocketed.as_u8();
                true
            }
            BinocularsState::OnCoffeeTable => false,
        }
    }

    /// Interact with the coffee table binoculars spot: pick up if resting there, put back if carried.
    pub fn interact_binoculars_table(&mut self) -> BinocularsState {
        if self.binoculars_state() == BinocularsState::OnCoffeeTable {
            self.pickup_binoculars();
        } else {
            self.put_down_binoculars();
        }
        self.binoculars_state()
    }

    // -- Combined Stray-Light & Unified Tick --

    /// Combined extra stray-light contribution from `HouseLife` (open kitchen fridge + neighbor floodlight).
    pub fn total_extra_stray_lamps(&self) -> f32 {
        self.fridge_stray_lamps() + self.neighbor_stray_lamps()
    }

    /// Advance every `HouseLife` subsystem deterministically by `dt` seconds.
    pub fn tick(&mut self, input: HouseLifeTickInput, dt: f32) -> HouseLifeEvents {
        let dt = clean_dt(dt);
        self.sim_ticks = self.sim_ticks.wrapping_add(1);

        self.tick_seat(dt);
        let ceiling_stars_glow = self.ceiling_stars_glow(input.bedroom_light_on, dt);
        self.tick_curtains(dt);
        self.tick_fridge(dt);
        self.tick_duck(dt);
        let gnome_relocated =
            self.tick_gnome(input.player_pos, input.player_forward, input.player_indoors, dt);
        let floodlight_tripped = self.tick_floodlight(dt);

        HouseLifeEvents {
            ceiling_stars_glow,
            gnome_relocated,
            floodlight_tripped,
            floodlight_toast: floodlight_tripped.then_some(FLOODLIGHT_TOAST),
        }
    }
}
