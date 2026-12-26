//! Live step-by-step observing checklists for the Field Guide notebook.
//!
//! Pure, deterministic Rust evaluated directly from live world state (`World`,
//! `HouseLights`, `HouseDoors`, `FieldTools`, `EqSetup`, `GearItem`, and `Aim`).
//! Uses `das_math` transcendentals only (no hash maps, threads, or clocks) so
//! server and browser agree bit-for-bit on every checkmark.

use crate::Aim;
use crate::guide::{self, TARGETS, TargetKind};
use crate::house_state::{self, HouseDoors, HouseLights, Zone};
use crate::items::{
    self, GearItem, PART_BIG_TUB_8, PART_DOB_BASE, PART_EYEPIECE_9, PART_TRIPOD, STATE_FITTED,
};
use crate::sky::{DEG, SkyState, pointing};
use crate::tools::FieldTools;
use das_entity::{Entity, World};
use das_math::{Vec3, cos};
use das_place::Spot;

/// Maximum local stray-light sum (`HouseLights::stray_lamps`) that preserves dark adaptation.
pub const STRAY_LAMP_LIMIT: f32 = 0.12;
/// East-west world boundary separating the yard/patio (`x < 5.8`) from the observing shed (`x > 5.9`).
pub const OUTDOOR_MAX_X: f32 = 5.8;
/// Angular cone (degrees) for rough-aiming Big Tub 8 toward the Moon before stepping to the eyepiece.
pub const MOON_AIM_TOLERANCE_DEG: f32 = 12.0;
/// Polar alignment accuracy threshold (degrees) for Lesson 2's polar-scope step.
pub const EQ_POLAR_TOLERANCE_DEG: f32 = 0.20;
/// Field Guide `TARGETS` index for the Moon (`"Moon"`).
pub const TARGET_MOON: usize = 0;
/// Field Guide `TARGETS` index for Jupiter (`"Jupiter"`).
pub const TARGET_JUPITER: usize = 1;

/// Session mode chosen on the Start Menu and tracked on the Field Guide's left page.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u32)]
pub enum LessonKind {
    #[default]
    FreePlay = 0,
    FirstNightDob = 1,
    EquatorialLarkspur = 2,
}

impl LessonKind {
    pub const ALL: [Self; 3] = [Self::FreePlay, Self::FirstNightDob, Self::EquatorialLarkspur];

    pub const fn from_u32(raw: u32) -> Self {
        match raw {
            1 => Self::FirstNightDob,
            2 => Self::EquatorialLarkspur,
            _ => Self::FreePlay,
        }
    }

    pub const fn as_u32(self) -> u32 {
        self as u32
    }

    pub const fn title(self) -> &'static str {
        match self {
            Self::FreePlay => "Free Play (Sandbox)",
            Self::FirstNightDob => "First Night: Big Tub 8",
            Self::EquatorialLarkspur => "Equatorial Setup: Larkspur 80",
        }
    }

    pub const fn blurb(self) -> &'static str {
        match self {
            Self::FreePlay => {
                "Take any mount from the shed to the patio, try both the 8\" Dobsonian and \
                 Equatorial Larkspur 80, or hunt tonight's 36 Field Guide targets — including \
                 an ISS pass and Orionid meteors."
            }
            Self::FirstNightDob => {
                "Kill the stray lights, wheel out the 8-inch Dobsonian, pull the dust cap, \
                 and log first light on the Moon before stepping up to planetary power."
            }
            Self::EquatorialLarkspur => {
                "Set the steel tripod outdoors, level the spirit bubble, balance the 5 kg \
                 counterweight, polar-align on Polaris, and track tonight's sky with Larkspur 80."
            }
        }
    }
}

/// One live checklist entry rendered on the left page of the Field Guide notebook.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LessonStep {
    pub text: &'static str,
    pub how: &'static str,
    pub why: &'static str,
    pub done: bool,
    pub show_target: Option<usize>,
}

type StepSpec = (&'static str, &'static str, &'static str, Option<usize>);

const DOB_STEPS: [StepSpec; 8] = [
    (
        "Turn off the house & yard white lights",
        "Flip the indoor wall switches with E and switch the shed lamp to red or off.",
        "Dark adaptation takes ~60 s; even one porch lamp washes out faint stars.",
        None,
    ),
    (
        "Carry the Dobsonian rocker base out to the patio/yard",
        "Pick up the rocker base inside the shed with E and place it outside on open ground.",
        "Setting up clear of walls and eaves opens the sky and keeps warm roof air out of the view.",
        None,
    ),
    (
        "Lift Big Tub 8 onto the rocker base",
        "Carry the 8-inch white tube from its shed cradle and press E on the rocker base.",
        "The 203 mm primary mirror gathers over 800× more light than your unaided eye.",
        None,
    ),
    (
        "Take off the front dust cap",
        "Step to the front mouth of Big Tub 8 and press E to pop off the dust cap.",
        "Every astronomer forgets the cap at least once.",
        None,
    ),
    (
        "Fit the 8×50 finder & 32 mm Plössl eyepiece",
        "Bring the 8×50 finder scope and 32 mm eyepiece from the shed bench and press E on the tube.",
        "Start at low power (37.5×, 1.33° field) so centering bright targets stays effortless.",
        None,
    ),
    (
        "Grab & rough-aim the tube toward the Moon",
        "Press E on the barrel to grab it, toggle T for the green laser, and slew with WASD or mouse.",
        "Sight along the tube first — hunting blind through a 1° eyepiece is like searching through a straw.",
        Some(TARGET_MOON),
    ),
    (
        "Look through the eyepiece & focus sharp on the Moon",
        "Press E to look through the finder and eyepiece, center the Moon, and scroll to rack focus sharp.",
        "Every eyepiece seats its focal plane at a slightly different drawtube travel.",
        Some(TARGET_MOON),
    ),
    (
        "Try higher power — swap in the 9 mm eyepiece or 2× Barlow",
        "Press X on the eyepiece to fit the 9 mm planetary eyepiece or 2× Barlow, or log a bright planet.",
        "Shorter focal length boosts magnification (133×–267×) to split Jupiter's belts and Saturn's rings.",
        Some(TARGET_JUPITER),
    ),
];

const EQ_STEPS: [StepSpec; 8] = [
    (
        "Set the steel tripod outside in the yard or patio",
        "Carry the steel tripod out of the shed with E and set it upright on the patio or grass.",
        "Stone patio starts nearly level, while uneven grass tilts the legs until you trim the bubble.",
        None,
    ),
    (
        "Level the tripod bubble inside the green ring",
        "Press E on the placed tripod and adjust leg trim with WASD (Shift for fine) until centered.",
        "An unlevel base tilts your polar axis even if you dial latitude right.",
        None,
    ),
    (
        "Mount the equatorial head & 5 kg counterweight",
        "Fit the EQ head onto the tripod plateau with E, then fit the 5 kg counterweight onto its shaft.",
        "Always hang the counterweight before the refractor so the RA shaft never swings freely.",
        None,
    ),
    (
        "Mount the Larkspur 80 refractor & an eyepiece",
        "Clamp the Larkspur 80 refractor onto the EQ saddle and fit the 32 mm or 9 mm eyepiece.",
        "An 80 mm f/7.5 ED refractor stays crisp edge-to-edge and rides lightly on an equatorial head.",
        None,
    ),
    (
        "Slide the 5 kg counterweight to balance RA torque",
        "Press E on the 5 kg counterweight and slide it with W/S or Scroll until torque nears 0 N·m.",
        "Balanced rigs never strain the worm gears or flop when you loosen the clutch.",
        None,
    ),
    (
        "Lock RA & Dec clutches (R)",
        "Press R while adjusting the mount or observing through Larkspur 80 to lock both clutches.",
        "Locking both clutches couples the sidereal worm drive to cancel Earth's 15°/hour rotation.",
        None,
    ),
    (
        "Polar-align through the polar scope (< 0.20° error)",
        "Press E on the EQ head and turn azimuth & altitude bolts with WASD (Shift for fine) onto Polaris's ring.",
        "Aligning on Polaris's hour-angle ring keeps Jupiter dead-center for 10+ minutes.",
        None,
    ),
    (
        "Observe & log Jupiter, Saturn, or a Deep-Sky cluster",
        "Aim Larkspur 80 at Jupiter, Saturn, or a bright cluster and focus sharp until it logs automatically.",
        "With polar alignment dialed in, high-power views stay centered while you study faint detail.",
        Some(TARGET_JUPITER),
    ),
];

/// Complete left-page checklist snapshot for the active lesson mode.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LessonView {
    pub kind: LessonKind,
    pub title: &'static str,
    pub blurb: &'static str,
    pub steps: Vec<LessonStep>,
    pub active_index: Option<usize>,
}

impl LessonView {
    pub fn completed_count(&self) -> usize {
        self.steps.iter().filter(|s| s.done).count()
    }

    pub fn total_count(&self) -> usize {
        self.steps.len()
    }

    pub fn is_complete(&self) -> bool {
        !self.steps.is_empty() && self.active_index.is_none()
    }

    pub fn active_step(&self) -> Option<&LessonStep> {
        self.active_index.and_then(|idx| self.steps.get(idx))
    }
}

/// Distilled live world state used to evaluate guided lesson checklists deterministically.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LessonProgress {
    pub stray_lamps: f32,
    pub dob_base_outdoors: bool,
    pub dob_on_base: bool,
    pub dob_cap_off: bool,
    pub dob_has_finder: bool,
    pub dob_has_eyepiece: bool,
    pub dob_aimed_at_moon: bool,
    pub dob_high_power_fitted: bool,
    pub tripod_outdoors: bool,
    pub tripod_level: bool,
    pub eq_head_fitted: bool,
    pub eq_cw5_fitted: bool,
    pub larkspur_fitted: bool,
    pub larkspur_has_eyepiece: bool,
    pub eq_balanced: bool,
    pub eq_clutches_locked: bool,
    pub eq_polar_error_deg: f32,
    pub moon_logged: bool,
    pub planet_logged: bool,
    pub non_moon_logged: bool,
}

/// True when `pos` lies outdoors west of the shed (`x < 5.8`) and outside the house interior.
pub fn is_outdoors(pos: Vec3) -> bool {
    pos.x < OUTDOOR_MAX_X && matches!(house_state::zone_at(pos), Zone::Yard | Zone::Deck)
}

fn build_steps(specs: &[StepSpec; 8], done: [bool; 8]) -> Vec<LessonStep> {
    specs
        .iter()
        .zip(done)
        .map(|(&(text, how, why, show_target), done)| LessonStep { text, how, why, done, show_target })
        .collect()
}

impl LessonProgress {
    /// Sample live world state into a deterministic checklist snapshot.
    pub fn from_world(world: &World, aim: Option<Aim>, sky: &SkyState) -> Self {
        let lights = world
            .only::<HouseLights>()
            .and_then(|e| world.get::<HouseLights>(e).copied())
            .unwrap_or_default();
        let doors =
            world.only::<HouseDoors>().and_then(|e| world.get::<HouseDoors>(e).copied()).unwrap_or_default();
        let field_tools =
            world.only::<FieldTools>().and_then(|e| world.get::<FieldTools>(e).copied()).unwrap_or_default();
        let stray_lamps = lights.stray_lamps(doors.shed_closed());

        // Dobsonian rig state.
        let dob_base = items::find_kind(world, PART_DOB_BASE);
        let dob_base_fitted =
            dob_base.and_then(|e| world.get::<GearItem>(e)).is_some_and(|g| g.state == STATE_FITTED);
        let dob_base_outdoors = dob_base_fitted
            && dob_base.and_then(|e| world.get::<Spot>(e)).is_some_and(|spot| is_outdoors(spot.at.narrow()));

        let dob_entity = items::find_kind(world, PART_BIG_TUB_8);
        let dob_gear = dob_entity.and_then(|e| world.get::<GearItem>(e).copied());
        let dob_on_base = match (dob_base, dob_gear) {
            (Some(base), Some(dob)) if dob_base_fitted => dob.state == STATE_FITTED && dob.parent == base,
            _ => false,
        };
        let dob_cap_off = dob_gear.is_some_and(|dob| !items::cap_on(&dob));
        let dob_has_finder = dob_entity.is_some_and(|e| items::fitted_finder(world, e).is_some());
        let dob_has_eyepiece = dob_entity.is_some_and(|e| items::fitted_eyepiece(world, e).is_some());
        let dob_high_power_fitted = dob_entity.is_some_and(|e| {
            items::has_child_of_kind(world, e, PART_EYEPIECE_9) || items::fitted_barlow(world, e).is_some()
        });

        let dob_aimed_at_moon = if let (true, Some(dob)) = (dob_on_base, dob_gear) {
            let tube_dir = match aim {
                Some(a) if a.view != 0 && !a.is_eq_setup() && !a.is_larkspur() => a.tube().forward(),
                _ => pointing(dob.az, dob.alt).forward(),
            };
            let moon_dir = guide::target_direction(&TARGETS[TARGET_MOON], sky);
            let min_dot = cos(MOON_AIM_TOLERANCE_DEG * DEG);
            tube_dir.direction_or(-Vec3::Z).dot(moon_dir.direction_or(-Vec3::Z)) >= min_dot
        } else {
            false
        };

        // Equatorial rig state.
        let tripod = items::find_kind(world, PART_TRIPOD);
        let tripod_fitted =
            tripod.and_then(|e| world.get::<GearItem>(e)).is_some_and(|g| g.state == STATE_FITTED);
        let tripod_outdoors = tripod_fitted
            && tripod.and_then(|e| world.get::<Spot>(e)).is_some_and(|spot| is_outdoors(spot.at.narrow()));

        let eq = items::eq_setup(world);
        let tripod_level = tripod_outdoors && eq.is_some_and(|e| e.is_level());
        let eq_head = tripod.and_then(|t| items::fitted_eq_head(world, t));
        let eq_head_fitted = tripod_fitted && eq_head.is_some();
        let eq_cw5_fitted = eq_head.is_some_and(|h| items::fitted_cw5(world, h).is_some());

        let larkspur = eq_head.and_then(|h| items::fitted_larkspur(world, h));
        let larkspur_fitted = eq_head_fitted && larkspur.is_some();
        let larkspur_has_eyepiece = larkspur.is_some_and(|l| items::fitted_eyepiece(world, l).is_some());

        let eq_balanced = match (eq, larkspur) {
            (Some(eq_state), Some(lark)) if larkspur_fitted && eq_cw5_fitted => {
                eq_state.is_balanced(items::tube_total_mass_kg(world, lark), 1)
            }
            _ => false,
        };
        let eq_clutches_locked = larkspur_fitted && eq.is_some_and(|e| e.is_tracking_engaged());
        let eq_polar_error_deg = eq.map_or(180.0, |e| e.polar_error_deg());

        // Auto-logbook progress.
        let moon_logged = field_tools.is_logged(TARGET_MOON);
        let planet_logged = TARGETS
            .iter()
            .enumerate()
            .any(|(idx, spec)| spec.kind == TargetKind::Planet && field_tools.is_logged(idx));
        let non_moon_logged = (1..TARGETS.len()).any(|idx| field_tools.is_logged(idx));

        Self {
            stray_lamps,
            dob_base_outdoors,
            dob_on_base,
            dob_cap_off,
            dob_has_finder,
            dob_has_eyepiece,
            dob_aimed_at_moon,
            dob_high_power_fitted,
            tripod_outdoors,
            tripod_level,
            eq_head_fitted,
            eq_cw5_fitted,
            larkspur_fitted,
            larkspur_has_eyepiece,
            eq_balanced,
            eq_clutches_locked,
            eq_polar_error_deg,
            moon_logged,
            planet_logged,
            non_moon_logged,
        }
    }

    /// Convenience wrapper deriving `Aim` and `SkyState` directly from `world` and `player`.
    pub fn from_world_for_player(world: &World, player: Entity) -> Self {
        let lights = world
            .only::<HouseLights>()
            .and_then(|e| world.get::<HouseLights>(e).copied())
            .unwrap_or_default();
        let doors =
            world.only::<HouseDoors>().and_then(|e| world.get::<HouseDoors>(e).copied()).unwrap_or_default();
        let field_tools =
            world.only::<FieldTools>().and_then(|e| world.get::<FieldTools>(e).copied()).unwrap_or_default();
        let lamps = lights.stray_lamps(doors.shed_closed()) + field_tools.headlamp_stray();
        let sky = SkyState::at(f64::from(lights.elapsed), lamps, lights.adapt);
        Self::from_world(world, world.get::<Aim>(player).copied(), &sky)
    }

    /// Build the live `LessonView` checklist for `kind`.
    pub fn evaluate(&self, kind: LessonKind) -> LessonView {
        let steps = match kind {
            LessonKind::FreePlay => Vec::new(),
            LessonKind::FirstNightDob => build_steps(
                &DOB_STEPS,
                [
                    self.stray_lamps <= STRAY_LAMP_LIMIT,
                    self.dob_base_outdoors,
                    self.dob_on_base,
                    self.dob_cap_off,
                    self.dob_has_finder && self.dob_has_eyepiece,
                    self.dob_aimed_at_moon || self.moon_logged,
                    self.moon_logged,
                    self.dob_high_power_fitted || self.planet_logged,
                ],
            ),
            LessonKind::EquatorialLarkspur => build_steps(
                &EQ_STEPS,
                [
                    self.tripod_outdoors,
                    self.tripod_level,
                    self.eq_head_fitted && self.eq_cw5_fitted,
                    self.larkspur_fitted && self.larkspur_has_eyepiece,
                    self.eq_balanced,
                    self.eq_clutches_locked,
                    self.eq_head_fitted && self.eq_polar_error_deg < EQ_POLAR_TOLERANCE_DEG,
                    self.non_moon_logged,
                ],
            ),
        };
        let active_index = steps.iter().position(|s| !s.done);
        LessonView { kind, title: kind.title(), blurb: kind.blurb(), steps, active_index }
    }
}

/// Evaluate `kind` directly from live `world`, optional predicted `aim`, and `sky`.
pub fn evaluate(kind: LessonKind, world: &World, aim: Option<Aim>, sky: &SkyState) -> LessonView {
    LessonProgress::from_world(world, aim, sky).evaluate(kind)
}
