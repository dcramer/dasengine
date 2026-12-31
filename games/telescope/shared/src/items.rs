//! Free-form physical telescope gear powered by `das_forces`, with shed-start
//! rocker base, arbitrary pickup/drop order, reverse disassembly, put-back,
//! and real focuser travel.

use crate::astro_cam::ObservatoryProgress;
use crate::eq_sim::{self, EqSetup};
use crate::fasteners::{self, FastenerId, FastenerPose, RigFasteners};
use crate::goto_pad::GotoPad;
use crate::optics_sim::{self, RigOptics};
use crate::repair_sim::WorkshopState;
use crate::seasons::NightConfig;
use crate::{Customer, TubeCondition};
use das_entity::{Entity, World, component};
use das_forces::{Mass, Moving, step as step_forces};
use das_math::{Quat, Vec3, acos, atan2, sin_cos};
use das_movement::{Legs, Walker, eyes};
use das_physics::{Collider, Form, Placed, Space, What, form, gap, layer};
use das_place::Spot;
use std::f32::consts::{FRAC_1_SQRT_2, FRAC_PI_2, PI, TAU};

const DEG: f32 = PI / 180.0;
const RAD_TO_ARCSEC: f32 = (180.0 / PI) * 3600.0;

pub const PART_DOB_BASE: u32 = 0;
pub const PART_BIG_TUB_8: u32 = 1;
pub const PART_FINDER_850: u32 = 2;
pub const PART_EYEPIECE_32: u32 = 3;
pub const PART_EYEPIECE_9: u32 = 4;
pub const PART_BARLOW_2X: u32 = 5;
pub const PART_BAHTINOV: u32 = 6;
pub const PART_TRIPOD: u32 = 7;
pub const PART_EQ_HEAD: u32 = 8;
pub const PART_CW5: u32 = 9;
pub const PART_LARKSPUR_80: u32 = 10;
pub const PART_FILTER_MOON: u32 = 11;
pub const PART_FILTER_UHC: u32 = 12;
pub const PART_HAND_PAD: u32 = 13;
pub const PART_RED_DOT: u32 = 14;
pub const PART_BURROW_127: u32 = 15;
pub const PART_MERIDIAN_8: u32 = 16;
pub const PART_ALTAZ_HEAD: u32 = 17;
pub const PART_EYEPIECE_40: u32 = 18;
pub const PART_EYEPIECE_20: u32 = 19;
pub const PART_EYEPIECE_13: u32 = 20;
pub const PART_EYEPIECE_6: u32 = 21;
pub const PART_STAR_DIAGONAL: u32 = 22;
pub const PART_CMOS_CAMERA: u32 = 23;
pub const PART_CW5_2: u32 = 24;
pub const PART_CW25: u32 = 25;
pub const PART_CW15: u32 = 26;
pub const PART_HARMONIC_HEAD: u32 = 27;
pub const PART_COUNT: usize = 28;

/// Rated optical payload capacities (kg) for each telescope mount head/base.
pub const ALTAZ_MAX_PAYLOAD_KG: f32 = 6.5;
pub const EQ_MAX_PAYLOAD_KG: f32 = 7.5;
pub const HARMONIC_MAX_PAYLOAD_KG: f32 = 13.5;
pub const DOB_MAX_PAYLOAD_KG: f32 = 12.0;

/// `GearItem::spare` flag on `PART_BIG_TUB_8` indicating its front dust cap is on.
pub const CAP_ON: u32 = 1;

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

/// Larkspur 80 mm ED apochromatic refractor specs (f/7.5).
pub const LARKSPUR_APERTURE_MM: f32 = 80.0;
pub const LARKSPUR_FOCAL_MM: f32 = 600.0;
pub const LARKSPUR_F_RATIO: f32 = LARKSPUR_FOCAL_MM / LARKSPUR_APERTURE_MM;

/// Burrow 127 mm f/11.8 Maksutov-Cassegrain planetary specs (`burrow.pack::burrow127`).
pub const BURROW_APERTURE_MM: f32 = 127.0;
pub const BURROW_FOCAL_MM: f32 = 1500.0;
pub const BURROW_F_RATIO: f32 = BURROW_FOCAL_MM / BURROW_APERTURE_MM;

/// Meridian 8" f/10 Schmidt-Cassegrain flagship specs (`observatory_gear.pack::meridian8`).
pub const MERIDIAN_APERTURE_MM: f32 = 203.2;
pub const MERIDIAN_FOCAL_MM: f32 = 2032.0;
pub const MERIDIAN_F_RATIO: f32 = MERIDIAN_FOCAL_MM / MERIDIAN_APERTURE_MM;

/// Exact visual back and finder shoe seats for `burrow127` (`burrow.pack`).
pub const BURROW_VISUAL_BACK: Vec3 = Vec3::new(0.0, 0.100, 0.1825);
#[allow(clippy::excessive_precision)]
pub const BURROW_FINDER850_AT: Vec3 = Vec3::new(-0.05515433, 0.15515433, 0.120);
#[allow(clippy::excessive_precision)]
pub const BURROW_RED_DOT_AT: Vec3 = Vec3::new(-0.05939697, 0.15939697, 0.120);

/// Exact visual back and finder shoe seats for `meridian8` (`observatory_gear.pack`).
pub const MERIDIAN_VISUAL_BACK: Vec3 = Vec3::new(0.0, 0.146, 0.216);
#[allow(clippy::excessive_precision)]
pub const MERIDIAN_FINDER850_AT: Vec3 = Vec3::new(-0.08626703, 0.23226703, 0.140);
#[allow(clippy::excessive_precision)]
pub const MERIDIAN_RED_DOT_AT: Vec3 = Vec3::new(-0.09050967, 0.23650967, 0.140);

/// Exact Vixen saddle & altitude pivot on `altaz_head` (`burrow.pack::altaz_head` + `altaz_saddle`).
pub const ALTAZ_SADDLE_AT: Vec3 = Vec3::new(0.0, 0.200, 0.0);
pub const ALTAZ_ALT_PIVOT: Vec3 = Vec3::new(0.0, 0.300, 0.0);
/// Articulated `altaz_saddle` pivot in `altaz_head`-local coordinates (`(0, 0.300, 0)`).
pub const ALTAZ_PIVOT: Vec3 = ALTAZ_ALT_PIVOT;
/// Vixen dovetail saddle seat in `altaz_saddle`-local coordinates (at `alt = 0°`, sits at `(0, 0.200, 0)` in `altaz_head`).
pub const ALTAZ_SADDLE_SEAT_LOCAL: Vec3 = Vec3::new(0.0, -0.100, 0.0);

/// Exact 1.25" eyepiece seat on `star_diagonal` (`workshop.pack::star_diagonal`).
pub const STAR_DIAGONAL_EYEPIECE_SEAT: Vec3 = Vec3::new(0.0, 0.048, 0.024);
/// Exact 45° bullseye target center on `laser_collimator` (`workshop.pack::laser_collimator`).
pub const LASER_COLLIMATOR_TARGET_CENTER: Vec3 = Vec3::new(0.0, 0.0, 0.0385);
/// Resting spot of the physical 1.25" laser collimator & repair bench station on the shed workbench.
pub const SHED_WORKBENCH_LASER: Vec3 = Vec3::new(10.22, 0.8745, 0.66);
/// Vixen dovetail sole offset from `larkspur80`'s tube centerline to the saddle bed (`184 - 104 = 80 mm`).
pub const VIXEN_RAIL_OFFSET_Y: f32 = 0.080;

/// Real focuser drawtube travel limits, in millimetres.
pub const FOCUS_MIN_MM: f32 = 0.0;
pub const FOCUS_MAX_MM: f32 = 50.0;
/// Initial defocus offset when inserting an eyepiece so the player racks it sharp.
pub const INITIAL_DEFOCUS_MM: f32 = 3.5;

/// Bearing height above the bottom of the Dobsonian rocker base (metres).
pub const BEARING_HEIGHT: f32 = 0.705;
/// Mounting plateau height above the feet of the steel tripod (metres).
pub const TRIPOD_TOP_HEIGHT: f32 = 0.920;
/// Polar axis elevation for Boulder, Colorado (40° N).
pub const EQ_LATITUDE: f32 = 40.0 * DEG;
/// Axial offset added to an eyepiece seated in the 2× Barlow socket (metres).
pub const BARLOW_STACK_OFFSET: f32 = 0.060;
/// Local offset of a threaded 1.25" filter on an unmounted eyepiece barrel (metres).
pub const FILTER_FREE_OFFSET: Vec3 = Vec3::new(0.0, -0.022, 0.0);
/// Axial height of a threaded filter cell seated at the focuser shoulder (metres).
pub const FILTER_FITTED_OFFSET_Y: f32 = 0.0055;
/// Extra shoulder lift applied to a fitted eyepiece when a filter ring is seated beneath it (metres).
pub const FILTER_EYEPIECE_LIFT_Y: f32 = 0.009;
/// Exact straight-through 1.25" visual back seat for `larkspur80` (`eq_gear.pack`, Astra 14B).
pub const LARKSPUR_VISUAL_BACK: Vec3 = Vec3::new(0.0, 0.0, 0.390001);
/// Machined stepped Vixen finder shoe seat for `8×50` optical finder in `Larkspur80`'s local frame (Astra 11B).
#[allow(clippy::excessive_precision)]
pub const LARKSPUR_FINDER850_AT: Vec3 = Vec3::new(-0.02969911, 0.02969911, 0.3315);
/// Machined stepped Vixen finder shoe seat for `Red-Dot` reflex finder in `Larkspur80`'s local frame (Astra 11B).
#[allow(clippy::excessive_precision)]
pub const LARKSPUR_RED_DOT_AT: Vec3 = Vec3::new(-0.03394172, 0.03394172, 0.3315);
/// `+45°` roll about local `+Z` matching `Larkspur80`'s stepped finder shoe (`Up (-0.7071, 0.7071, 0)`, `Fwd (0, 0, -1)`).
#[allow(clippy::excessive_precision)]
pub const LARKSPUR_FINDER_TURN: Quat = Quat { x: 0.0, y: 0.0, z: 0.38268343, w: 0.92387953 };
/// Fixed finder shoe origin in `BigTub8`'s bearing-centered local frame (metres).
pub const DOB_FINDER_AT: Vec3 = Vec3::new(-0.0179326, 0.1256525, -0.33);
/// Fixed finder shoe orientation in `BigTub8`'s local frame.
pub const DOB_FINDER_TURN: Quat = Quat { x: 0.0, y: 0.0, z: 0.0749297, w: 0.9971888 };
/// Fixed eyepiece socket origin in `BigTub8`'s bearing-centered local frame (metres).
pub const DOB_EYE_AT: Vec3 = Vec3::new(0.17417, -0.1243415, -0.43);
/// Fixed eyepiece socket orientation in `BigTub8`'s local frame.
pub const DOB_EYE_TURN: Quat = Quat { x: 0.0, y: 0.0, z: -0.8891106, w: 0.4576925 };
/// Tight, realistic arm's reach for placing/fitting small accessories (eyepieces, filters, finders).
pub const PLACE_REACH_SMALL: f32 = 1.35;
/// Tight, realistic arm's reach for placing/fitting large two-handed gear (tubes, tripod, mounts).
pub const PLACE_REACH_LARGE: f32 = 1.60;
/// Realistic walk-up arm's reach for picking up small items.
pub const PICKUP_REACH_SMALL: f32 = 1.55;
/// Realistic walk-up arm's reach for picking up large two-handed items.
pub const PICKUP_REACH_LARGE: f32 = 1.75;
pub const INTERACT_REACH: f32 = PICKUP_REACH_LARGE;
pub const MAX_HORIZ_REACH: f32 = 1.65;
pub const PLACE_REACH: f32 = PLACE_REACH_LARGE;
/// Minimum drop height (metres) before a dropped tube or finder suffers optical collimation/alignment shock.
pub const OPTICAL_SHOCK_DROP_HEIGHT_M: f32 = 0.35;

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

const fn make_part_turned(
    meta: (u32, &'static str, &'static str),
    phys: [f32; 4],
    shape: (u32, bool),
    vecs: [[f32; 3]; 4],
    home_turn: Quat,
) -> PartSpec {
    let [size, middle, home, carry] = vecs;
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
        middle: Vec3::new(middle[0], middle[1], middle[2]),
        home_at: Vec3::new(home[0], home[1], home[2]),
        home_turn,
        carry_offset: Vec3::new(carry[0], carry[1], carry[2]),
        pick_radius: phys[2],
        two_handed: shape.1,
        best_focus_mm: phys[3],
    }
}

const fn make_part(
    meta: (u32, &'static str, &'static str),
    phys: [f32; 4],
    shape: (u32, bool),
    vecs: [[f32; 3]; 4],
) -> PartSpec {
    make_part_turned(meta, phys, shape, vecs, Quat::NONE)
}

pub const PARTS: [PartSpec; PART_COUNT] = [
    make_part(
        (PART_DOB_BASE, "dobBase", "Borealis Dobsonian rocker base"),
        [11.0, 0.08, 0.42, 24.0],
        (form::CYLINDER, true),
        [
            [0.516, BEARING_HEIGHT, 0.516],
            [0.0, BEARING_HEIGHT * 0.5, 0.0],
            [7.400, 0.045, -1.650],
            [0.0, -0.45, -0.82],
        ],
    ),
    make_part(
        (PART_BIG_TUB_8, "dob", "Borealis Big Tub 8″ f/6 Dobsonian"),
        [9.5, 0.08, 0.38, 24.0],
        (form::BOX, true),
        [[0.26, 0.26, 1.16], [0.0, 0.0, 0.0], [10.430, 1.0980064, -0.700], [0.0, -0.22, -0.82]],
    ),
    make_part(
        (PART_FINDER_850, "finder850", "8×50 finder scope"),
        [0.48, 0.12, 0.20, 24.0],
        (form::BOX, false),
        [[0.086, 0.088, 0.24], [0.0, 0.0, 0.0], [10.320, 0.9950072, -2.140], [0.24, -0.20, -0.52]],
    ),
    make_part(
        (PART_EYEPIECE_32, "e32", "TeleVew 32 mm Plössl eyepiece"),
        [0.14, 0.18, 0.16, 24.0],
        (form::CYLINDER, false),
        [[0.040, 0.052, 0.040], [0.0, 0.0, 0.0], [10.320, 0.9775072, -1.730], [0.22, -0.18, -0.46]],
    ),
    make_part(
        (PART_EYEPIECE_9, "e9", "TeleVew 9 mm planetary eyepiece"),
        [0.12, 0.18, 0.16, 19.0],
        (form::CYLINDER, false),
        [[0.042, 0.052, 0.042], [0.0, 0.0, 0.0], [10.685, 0.9775072, -2.2833333], [0.22, -0.18, -0.46]],
    ),
    make_part(
        (PART_BARLOW_2X, "barlow2x", "TeleVew 2× Barlow lens"),
        [0.16, 0.18, 0.16, 24.0],
        (form::CYLINDER, false),
        [[0.042, 0.095, 0.042], [0.0, 0.0125, 0.0], [10.685, 0.9770072, -1.950], [0.22, -0.18, -0.46]],
    ),
    make_part(
        (PART_BAHTINOV, "bahtinov", "Bahtinov focus mask"),
        [0.22, 0.08, 0.22, 24.0],
        (form::CYLINDER, false),
        [[0.248, 0.028, 0.248], [0.0, 0.0, 0.0], [10.790, 0.8719965, 0.370], [0.22, -0.18, -0.48]],
    ),
    make_part(
        (PART_TRIPOD, "tripod", "Cloud-Watcher steel tripod"),
        [6.8, 0.08, 0.44, 24.0],
        (form::CYLINDER, true),
        [
            [0.76, TRIPOD_TOP_HEIGHT, 0.76],
            [0.0, TRIPOD_TOP_HEIGHT * 0.5, 0.0],
            [8.550, 0.045, 0.950],
            [0.0, -0.52, -0.84],
        ],
    ),
    make_part(
        (PART_EQ_HEAD, "eq_head", "Cloud-Watcher EQ5 German Equatorial Mount"),
        [7.5, 0.08, 0.30, 24.0],
        (form::BOX, true),
        [[0.18, 0.45, 0.46], [0.0, 0.128, -0.138], [8.350, 0.1447139, -1.850], [0.0, -0.32, -0.78]],
    ),
    make_part(
        (PART_CW5, "cw5", "Cloud-Watcher 5 kg counterweight"),
        [5.0, 0.08, 0.20, 24.0],
        (form::CYLINDER, false),
        [[0.15, 0.048, 0.15], [0.0, 0.0, 0.0], [9.420, 0.069, 0.850], [0.22, -0.22, -0.48]],
    ),
    make_part_turned(
        (PART_LARKSPUR_80, "larkspur80", "Wilson Optics Larkspur 80 f/7.5 Refractor"),
        [3.2, 0.08, 0.34, 24.0],
        (form::BOX, true),
        [[0.17, 0.14, 0.78], [0.0, -0.013, 0.046], [10.500, 0.9419965, 0.930], [0.0, -0.22, -0.78]],
        Quat { x: 0.0, y: FRAC_1_SQRT_2, z: 0.0, w: FRAC_1_SQRT_2 },
    ),
    // Dedicated labelled foam wells in the redesigned shed optics case (Astra 14E).
    make_part(
        (PART_FILTER_MOON, "moon_filter", "OptoWide ND25 Moon filter"),
        [0.03, 0.05, 0.12, 24.0],
        (form::CYLINDER, false),
        [[0.032, 0.011, 0.032], [0.0, 0.0, 0.0], [10.500, 0.9825012, -1.820], [0.22, -0.18, -0.44]],
    ),
    make_part(
        (PART_FILTER_UHC, "uhc_filter", "OptoWide UHC Nebula filter"),
        [0.03, 0.05, 0.12, 24.0],
        (form::CYLINDER, false),
        [[0.032, 0.011, 0.032], [0.0, 0.0, 0.0], [10.500, 0.9825012, -1.580], [0.22, -0.18, -0.44]],
    ),
    // West-wall grab-and-go shelf right beside the shed door.
    make_part_turned(
        (PART_HAND_PAD, "hand_pad", "Cloud-Watcher GoTo hand controller"),
        [0.38, 0.08, 0.18, 24.0],
        (form::BOX, false),
        [[0.078, 0.175, 0.026], [0.0, 0.0, 0.0], [6.158, 1.1459656, 1.000], [0.22, -0.18, -0.48]],
        Quat { x: -FRAC_1_SQRT_2, y: 0.0, z: 0.0, w: FRAC_1_SQRT_2 },
    ),
    make_part_turned(
        (PART_RED_DOT, "red_dot", "Red-Dot reflex finder"),
        [0.12, 0.12, 0.16, 24.0],
        (form::BOX, false),
        [[0.044, 0.070, 0.115], [0.0, 0.035, 0.0], [10.435, 0.8589965, 0.150], [0.22, -0.18, -0.46]],
        Quat { x: 0.0, y: FRAC_1_SQRT_2, z: 0.0, w: FRAC_1_SQRT_2 },
    ),
    // Dedicated padded south-wall tube racks (`BURROW 127` & `MERIDIAN 8`) and north walnut `ALT-AZ` stand.
    make_part_turned(
        (PART_BURROW_127, "burrow127", "Cloud-Watcher Burrow 127 Mak-Cass"),
        [3.6, 0.08, 0.30, 24.0],
        (form::BOX, true),
        [[0.161, 0.179, 0.365], [-0.007, 0.090, 0.0], [8.055, 1.2569943, 1.469], [0.0, -0.24, -0.74]],
        Quat { x: 0.0, y: FRAC_1_SQRT_2, z: 0.0, w: FRAC_1_SQRT_2 },
    ),
    make_part_turned(
        (PART_MERIDIAN_8, "meridian8", "Solestron Meridian 8″ f/10 SCT"),
        [5.7, 0.08, 0.34, 24.0],
        (form::BOX, true),
        [[0.235, 0.262, 0.432], [-0.001, 0.131, 0.0], [9.546, 1.2569943, 1.432], [0.0, -0.26, -0.78]],
        Quat { x: 0.0, y: FRAC_1_SQRT_2, z: 0.0, w: FRAC_1_SQRT_2 },
    ),
    make_part(
        (PART_ALTAZ_HEAD, "altaz_head", "Cloud-Watcher AZ5 Alt-Az Mount"),
        [2.8, 0.08, 0.28, 24.0],
        (form::BOX, true),
        [[0.285, 0.340, 0.310], [0.025, 0.170, 0.090], [7.680, 0.567038, -2.594], [0.0, -0.28, -0.74]],
    ),
    make_part(
        (PART_EYEPIECE_40, "eyepiece_40", "TeleVew 40 mm eyepiece"),
        [0.18, 0.18, 0.16, 26.0],
        (form::CYLINDER, false),
        [[0.043, 0.108, 0.043], [0.0, 0.028, 0.0], [10.320, 0.9770072, -1.910], [0.22, -0.18, -0.46]],
    ),
    make_part(
        (PART_EYEPIECE_20, "eyepiece_20", "TeleVew 20 mm Plössl eyepiece"),
        [0.15, 0.18, 0.16, 23.0],
        (form::CYLINDER, false),
        [[0.043, 0.102, 0.043], [0.0, 0.025, 0.0], [10.320, 0.9770072, -1.550], [0.22, -0.18, -0.46]],
    ),
    make_part(
        (PART_EYEPIECE_13, "eyepiece_13", "TeleVew 13 mm 82° eyepiece"),
        [0.24, 0.18, 0.16, 21.0],
        (form::CYLINDER, false),
        [[0.054, 0.114, 0.054], [0.0, 0.031, 0.0], [10.500, 0.9770072, -2.140], [0.22, -0.18, -0.46]],
    ),
    make_part(
        (PART_EYEPIECE_6, "eyepiece_6", "TeleVew 6 mm planetary eyepiece"),
        [0.13, 0.18, 0.16, 18.0],
        (form::CYLINDER, false),
        [[0.043, 0.094, 0.043], [0.0, 0.021, 0.0], [10.685, 0.9770072, -2.120], [0.22, -0.18, -0.46]],
    ),
    make_part(
        (PART_STAR_DIAGONAL, "star_diagonal", "TeleVew 90° Star Diagonal"),
        [0.19, 0.16, 0.16, 24.0],
        (form::BOX, false),
        [[0.052, 0.070, 0.074], [0.0026, 0.013, 0.009], [10.435, 0.8809965, 0.370], [0.22, -0.18, -0.46]],
    ),
    make_part(
        (PART_CMOS_CAMERA, "cmos_camera", "ZKO ZKI533 Cooled CMOS/IR Camera"),
        [0.42, 0.14, 0.18, 24.0],
        (form::CYLINDER, false),
        [[0.078, 0.078, 0.098], [0.0, 0.0, 0.025], [10.435, 0.8979965, 0.565], [0.22, -0.18, -0.48]],
    ),
    // Standard 4-disc counterweight kit resting cleanly along the z = 0.85 floor counterweight tray.
    make_part(
        (PART_CW5_2, "cw5_2", "Cloud-Watcher 5 kg counterweight #2"),
        [5.0, 0.08, 0.20, 24.0],
        (form::CYLINDER, false),
        [[0.15, 0.048, 0.15], [0.0, 0.0, 0.0], [9.640, 0.069, 0.850], [0.22, -0.22, -0.48]],
    ),
    make_part(
        (PART_CW25, "cw25", "Cloud-Watcher 2.5 kg counterweight"),
        [2.5, 0.08, 0.19, 24.0],
        (form::CYLINDER, false),
        [[0.124, 0.034, 0.124], [0.0, 0.0, 0.0], [9.840, 0.062, 0.850], [0.22, -0.22, -0.48]],
    ),
    make_part(
        (PART_CW15, "cw15", "Cloud-Watcher 1.5 kg counterweight"),
        [1.5, 0.08, 0.18, 24.0],
        (form::CYLINDER, false),
        [[0.104, 0.028, 0.104], [0.0, 0.0, 0.0], [10.020, 0.059, 0.850], [0.22, -0.22, -0.48]],
    ),
    // Strain-wave harmonic equatorial mount resting dead-center on the labelled north-west HARMONIC pad.
    make_part(
        (PART_HARMONIC_HEAD, "harmonic_head", "ZKO HM5 Harmonic Mount"),
        [5.5, 0.08, 0.28, 24.0],
        (form::BOX, true),
        [[0.200, 0.310, 0.220], [0.0, 0.155, 0.0], [7.080, 0.567038, -2.594], [0.0, -0.28, -0.74]],
    ),
];

pub fn spec(kind: u32) -> &'static PartSpec {
    &PARTS[(kind as usize).min(PART_COUNT - 1)]
}

/// Asset mesh name for `kind` (`PART_CW5_2` shares the `"cw5"` mesh).
pub fn mesh_id(kind: u32) -> &'static str {
    if kind == PART_CW5_2 { "cw5" } else { spec(kind).id }
}

/// Tight placement/fitting reach for `kind` (`1.35 m` small, `1.60 m` large).
pub const fn place_reach(kind: u32) -> f32 {
    if PARTS[if (kind as usize) < PART_COUNT { kind as usize } else { PART_COUNT - 1 }].two_handed {
        PLACE_REACH_LARGE
    } else {
        PLACE_REACH_SMALL
    }
}

/// Realistic pickup/interact reach for `kind` (`1.55 m` small, `1.75 m` large).
pub const fn pickup_reach(kind: u32) -> f32 {
    if PARTS[if (kind as usize) < PART_COUNT { kind as usize } else { PART_COUNT - 1 }].two_handed {
        PICKUP_REACH_LARGE
    } else {
        PICKUP_REACH_SMALL
    }
}

/// Arm's-reach distance check from eye `origin` to `target`.
/// Uses exact 3D eye distance for waist/table/mount targets (`delta.y >= -0.75 m`), and models
/// natural waist/knee stoop (`<= 0.70 m`) for floor-level targets while keeping horizontal reach
/// strictly within `max_reach`.
pub fn within_arm_reach(origin: Vec3, target: Vec3, max_reach: f32) -> bool {
    let delta = target - origin;
    let horiz = delta.along_plane(Vec3::Y).length();
    if horiz > max_reach {
        return false;
    }
    let stoop = (-delta.y - 0.75).clamp(0.0, 0.70);
    let eff_dy = delta.y + stoop;
    (horiz * horiz + eff_dy * eff_dy).sqrt() <= max_reach
}

/// Resting world Y coordinate for `kind`'s `Spot.at` so its upright collider sits flush on `surface_y`.
pub fn resting_y_on_surface(kind: u32, surface_y: f32) -> f32 {
    let part = spec(kind);
    surface_y - (part.middle.y - part.size.y * 0.5)
}

pub const fn is_eyepiece(kind: u32) -> bool {
    matches!(
        kind,
        PART_EYEPIECE_32
            | PART_EYEPIECE_9
            | PART_EYEPIECE_40
            | PART_EYEPIECE_20
            | PART_EYEPIECE_13
            | PART_EYEPIECE_6
    )
}

pub const fn is_finder(kind: u32) -> bool {
    kind == PART_FINDER_850 || kind == PART_RED_DOT
}

pub const fn is_filter(kind: u32) -> bool {
    kind == PART_FILTER_MOON || kind == PART_FILTER_UHC
}

pub const fn filter_code(kind: u32) -> u8 {
    match kind {
        PART_FILTER_MOON => optics_sim::FILTER_MOON,
        PART_FILTER_UHC => optics_sim::FILTER_UHC,
        _ => optics_sim::FILTER_NONE,
    }
}

/// True for any counterweight disc in the standard 4-disc kit (`5.0`, `5.0`, `2.5`, `1.5 kg`).
pub const fn is_counterweight(kind: u32) -> bool {
    matches!(kind, PART_CW5 | PART_CW5_2 | PART_CW25 | PART_CW15)
}

/// Mass in kilograms of a counterweight disc (`5.0`, `2.5`, or `1.5 kg`, `0.0` for non-counterweights).
pub const fn cw_mass_kg(kind: u32) -> f32 {
    match kind {
        PART_CW5 | PART_CW5_2 => eq_sim::CW5_MASS_KG,
        PART_CW25 => eq_sim::CW25_MASS_KG,
        PART_CW15 => eq_sim::CW15_MASS_KG,
        _ => 0.0,
    }
}

/// Axial thickness in metres of a counterweight disc along the bar (`0.048`, `0.034`, or `0.028 m`).
pub const fn cw_thickness_m(kind: u32) -> f32 {
    match kind {
        PART_CW5 | PART_CW5_2 => eq_sim::CW5_THICKNESS_M,
        PART_CW25 => eq_sim::CW25_THICKNESS_M,
        PART_CW15 => eq_sim::CW15_THICKNESS_M,
        _ => 0.0,
    }
}

/// Maximum rated optical payload capacity in kilograms for a telescope mount head/base.
pub const fn mount_max_payload_kg(mount_kind: u32) -> f32 {
    match mount_kind {
        PART_ALTAZ_HEAD => ALTAZ_MAX_PAYLOAD_KG,
        PART_EQ_HEAD => EQ_MAX_PAYLOAD_KG,
        PART_HARMONIC_HEAD => HARMONIC_MAX_PAYLOAD_KG,
        PART_DOB_BASE => DOB_MAX_PAYLOAD_KG,
        _ => 0.0,
    }
}

/// True when `payload_mass_kg` exceeds `mount_max_payload_kg(mount_kind)`.
pub fn is_mount_overloaded(mount_kind: u32, payload_mass_kg: f32) -> bool {
    let limit = mount_max_payload_kg(mount_kind);
    limit > 0.0 && payload_mass_kg > limit
}

/// True for equatorial mounts (`PART_EQ_HEAD` classic GEM and `PART_HARMONIC_HEAD` strain-wave harmonic).
pub const fn is_equatorial_mount(kind: u32) -> bool {
    matches!(kind, PART_EQ_HEAD | PART_HARMONIC_HEAD)
}

/// True for the zero-counterweight strain-wave harmonic equatorial mount (`PART_HARMONIC_HEAD`).
pub const fn is_harmonic_mount(kind: u32) -> bool {
    kind == PART_HARMONIC_HEAD
}

pub const fn is_tube(kind: u32) -> bool {
    matches!(kind, PART_BIG_TUB_8 | PART_LARKSPUR_80 | PART_BURROW_127 | PART_MERIDIAN_8)
}

/// True for optical tubes carrying a Vixen dovetail rail compatible with equatorial mounts
/// (`PART_EQ_HEAD` and `PART_HARMONIC_HEAD`).
pub const fn is_eq_tube(kind: u32) -> bool {
    matches!(kind, PART_LARKSPUR_80 | PART_BURROW_127 | PART_MERIDIAN_8)
}

/// True for every Vixen-rail optical tube compatible with `PART_ALTAZ_HEAD`
/// (`Larkspur 80`, `Burrow 127`, and `Meridian 8`; only `Big Tub 8` is Dobsonian-only).
pub const fn is_altaz_tube(kind: u32) -> bool {
    matches!(kind, PART_LARKSPUR_80 | PART_BURROW_127 | PART_MERIDIAN_8)
}

/// True for 8" (~203 mm) optical tubes that accept the 8" `PART_BAHTINOV` focusing mask.
pub const fn accepts_bahtinov(kind: u32) -> bool {
    matches!(kind, PART_BIG_TUB_8 | PART_MERIDIAN_8)
}

/// Vertical offset from a Vixen saddle bed to the optical tube's local origin (`0.080 m` for
/// `Larkspur 80`, `0.0 m` for `Burrow 127` and `Meridian 8` whose dovetail sole sits at `Y = 0`).
pub const fn vixen_rail_offset_y(tube_kind: u32) -> f32 {
    if tube_kind == PART_LARKSPUR_80 { VIXEN_RAIL_OFFSET_Y } else { 0.0 }
}

/// True for rear-visual-back optical tubes that accept a physical `90° star diagonal`.
pub const fn accepts_star_diagonal(kind: u32) -> bool {
    matches!(kind, PART_LARKSPUR_80 | PART_BURROW_127 | PART_MERIDIAN_8)
}

pub const fn tube_aperture_mm(tube_kind: u32) -> f32 {
    match tube_kind {
        PART_LARKSPUR_80 => LARKSPUR_APERTURE_MM,
        PART_BURROW_127 => BURROW_APERTURE_MM,
        PART_MERIDIAN_8 => MERIDIAN_APERTURE_MM,
        _ => BIG_TUB_APERTURE_MM,
    }
}

pub const fn tube_focal_mm(tube_kind: u32) -> f32 {
    match tube_kind {
        PART_LARKSPUR_80 => LARKSPUR_FOCAL_MM,
        PART_BURROW_127 => BURROW_FOCAL_MM,
        PART_MERIDIAN_8 => MERIDIAN_FOCAL_MM,
        _ => BIG_TUB_FOCAL_MM,
    }
}

pub const fn tube_f_ratio(tube_kind: u32) -> f32 {
    match tube_kind {
        PART_LARKSPUR_80 => LARKSPUR_F_RATIO,
        PART_BURROW_127 => BURROW_F_RATIO,
        PART_MERIDIAN_8 => MERIDIAN_F_RATIO,
        _ => BIG_TUB_F_RATIO,
    }
}

pub const fn eyepiece_afov_deg(kind: u32) -> f32 {
    match kind {
        PART_EYEPIECE_40 => 46.0,
        PART_EYEPIECE_32 => 50.0,
        PART_EYEPIECE_20 => 52.0,
        PART_EYEPIECE_13 => 82.0,
        PART_EYEPIECE_9 => 60.0,
        PART_EYEPIECE_6 => 58.0,
        _ => 50.0,
    }
}

pub const fn is_ground_mount(kind: u32) -> bool {
    kind == PART_DOB_BASE || kind == PART_TRIPOD
}

pub const fn cap_on(item: &GearItem) -> bool {
    item.kind == PART_BIG_TUB_8 && (item.spare & CAP_ON) != 0
}

pub fn tube_cap_on(world: &World, tube: Entity) -> bool {
    world.get::<GearItem>(tube).is_some_and(cap_on)
}

/// World position of `BigTub8`'s front aperture mouth (0.58 m ahead of the side bearing).
pub fn front_aperture(spot: &Spot) -> Vec3 {
    spot.at.narrow() + spot.turn.forward() * 0.58
}

/// World position of the front aperture mouth for any 8" tube accepting `PART_BAHTINOV`.
pub fn front_aperture_for(spot: &Spot, tube_kind: u32) -> Vec3 {
    if tube_kind == PART_MERIDIAN_8 {
        spot.at.narrow() + spot.turn.turn(Vec3::new(0.0, 0.146, -0.220))
    } else {
        front_aperture(spot)
    }
}

/// Latitude pivot origin in `eq_head`-local metres (Astra 10A `eq_gear.pack`).
pub const EQ_PIVOT: Vec3 = Vec3::new(0.0, 0.153, 0.0);
/// RA/DEC cross centre relative to `EQ_PIVOT` in `eq_cradle`-local metres.
#[allow(clippy::excessive_precision)]
pub const EQ_CROSS_FROM_PIVOT: Vec3 = Vec3::new(0.0, 0.077_777_3, -0.092_691_38);
/// `ClutchRa` lever seat anchor in `eq_cradle`-local metres (faces `+X`).
#[allow(clippy::excessive_precision)]
pub const EQ_CLUTCH_RA_CRADLE: Vec3 = Vec3::new(0.054, 0.037_281_681, -0.044_430_578);

pub fn eq_ra_axis() -> Vec3 {
    let (s, c) = sin_cos(EQ_LATITUDE);
    Vec3::new(0.0, s, -c)
}

pub fn eq_dec_axis() -> Vec3 {
    let (s, c) = sin_cos(EQ_LATITUDE);
    Vec3::new(0.0, c, s)
}

pub fn eq_cross() -> Vec3 {
    EQ_PIVOT + eq_ra_axis() * 0.121
}

/// Counterweight position on `eq_head`'s shaft (`d = 250 mm`, centre of `110..=382 mm`).
pub fn eq_cw5_offset() -> Vec3 {
    eq_cross() - eq_dec_axis() * 0.250
}

/// Counterweight offset along `eq_head`'s shaft (`110..=382 mm` for `cw_pos` in `0.05..=0.30 m`).
pub fn eq_cw5_offset_at(cw_pos_m: f32) -> Vec3 {
    let t =
        ((cw_pos_m - eq_sim::CW_MIN_POS_M) / (eq_sim::CW_MAX_POS_M - eq_sim::CW_MIN_POS_M)).clamp(0.0, 1.0);
    let d = 0.110 + t * (0.382 - 0.110);
    eq_cross() - eq_dec_axis() * d
}

/// Vixen dovetail saddle position on `eq_head` (`+184 mm` along DEC).
pub fn eq_saddle_offset() -> Vec3 {
    eq_cross() + eq_dec_axis() * 0.184
}

pub fn eq_park_turn() -> Quat {
    Quat::around(Vec3::X, EQ_LATITUDE)
}

/// Articulated world transforms for a fitted German Equatorial mount
/// (`eq_head -> eq_cradle -> eq_ra -> eq_saddle`).
#[derive(Clone, Copy, Debug)]
pub struct EqRigPose {
    pub tripod_at: Vec3,
    pub tripod_turn: Quat,
    pub head_at: Vec3,
    pub head_turn: Quat,
    pub cradle_at: Vec3,
    pub cradle_turn: Quat,
    pub ra_at: Vec3,
    pub ra_turn: Quat,
    pub saddle_at: Vec3,
    pub saddle_turn: Quat,
    pub cw5_at: Vec3,
    pub cw5_turn: Quat,
    pub tube_at: Vec3,
    pub tube_turn: Quat,
}

/// World-space hotspot center on the lower EQ azimuth base (Stage 1 `VIEW_EQ_AIM`).
pub fn eq_azimuth_base_at(rig: &EqRigPose) -> Vec3 {
    rig.head_at + rig.head_turn.turn(Vec3::new(0.0, 0.068, 0.0))
}

/// World-space hotspot center on the engraved `0°–70°` side latitude scale (`side = ±1.0`, Stage 2 `VIEW_EQ_TILT`).
pub fn eq_latitude_dial_at(rig: &EqRigPose, side: f32) -> Vec3 {
    rig.head_at + rig.head_turn.turn(EQ_PIVOT + Vec3::X * (0.068 * side))
}

/// World-space hotspot center on the rear polar scope eyepiece bore of `eq_cradle` (Stage 3 `VIEW_EQ_POLAR`).
pub fn eq_polar_bore_at(rig: &EqRigPose) -> Vec3 {
    rig.cradle_at + rig.cradle_turn.turn(-eq_ra_axis() * 0.078)
}

// Level about the support point on the ground. The adjustable
// platform carries the head, while the feet and leg bracket keep
// their planted frame independent of the leveling error.
fn leveling_plate(tripod_at: Vec3, eq: EqSetup) -> (Vec3, Quat) {
    let tilt = Quat::around(Vec3::X, eq.level_x_deg * eq_sim::DEG)
        * Quat::around(Vec3::Z, eq.level_z_deg * eq_sim::DEG);
    let az = Quat::around(Vec3::Y, -eq.polar_az_err_deg * eq_sim::DEG);
    (tripod_at + tilt.turn(Vec3::Y * TRIPOD_TOP_HEIGHT), (tilt * az).normalized())
}

/// Compute the connected world-space transforms for all articulated EQ mount sub-assemblies
/// (`eq_head`, pitching `eq_cradle`, `eq_ra`, `eq_saddle`), `cw5`, and `larkspur80`
/// from `EqSetup` and `dec_slide_m`.
pub fn eq_rig_pose(tripod_at: Vec3, tripod_base_turn: Quat, eq: EqSetup, dec_slide_m: f32) -> EqRigPose {
    let (head_at, head_turn) = leveling_plate(tripod_at, eq);
    let tripod_turn = tripod_base_turn;

    let lat_tilt = Quat::around(Vec3::X, (eq.latitude_deg() - 40.0) * eq_sim::DEG);
    let cradle_at = head_at + head_turn.turn(EQ_PIVOT);
    let cradle_turn = (head_turn * lat_tilt).normalized();

    let cross = eq_cross();
    let ra_rot = Quat::around(eq_ra_axis(), eq.ra_angle_rad);
    let ra_at = cradle_at + cradle_turn.turn(EQ_CROSS_FROM_PIVOT);
    let ra_turn = (cradle_turn * ra_rot).normalized();

    let dec_rot = Quat::around(eq_dec_axis(), eq.dec_angle_rad);
    let saddle_at = ra_at;
    let saddle_turn = (ra_turn * dec_rot).normalized();

    let park = eq_park_turn();
    let cw5_local = eq_cw5_offset_at(eq.cw_pos) - cross;
    let cw5_at = ra_at + ra_turn.turn(cw5_local);
    let cw5_turn = (ra_turn * park).normalized();

    let saddle_local = eq_saddle_offset() - cross;
    let tube_turn = (saddle_turn * park).normalized();
    let tube_at = saddle_at + saddle_turn.turn(saddle_local) + tube_turn.forward() * dec_slide_m;

    EqRigPose {
        tripod_at,
        tripod_turn,
        head_at,
        head_turn,
        cradle_at,
        cradle_turn,
        ra_at,
        ra_turn,
        saddle_at,
        saddle_turn,
        cw5_at,
        cw5_turn,
        tube_at,
        tube_turn,
    }
}

/// Geometric dimensions for the strain-wave harmonic equatorial mount (`PART_HARMONIC_HEAD`),
/// parameterized so `harmonic.pack` mesh dimensions can be matched to `0.00 mm`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HarmonicDimensions {
    /// Latitude pivot origin in `harmonic_head`-local metres (above tripod flange).
    pub pivot: Vec3,
    /// Distance from `pivot` to the RA/DEC axis intersection along the nominal 40° polar axis (metres).
    pub ra_offset_m: f32,
    /// Distance from the RA/DEC intersection to the Vixen dovetail saddle bed along `+DEC` (metres).
    pub saddle_offset_m: f32,
    /// Distance from `pivot` along `-RA` to the rear polar alignment reference bore (metres).
    pub polar_bore_offset_m: f32,
    /// Azimuth base hotspot height above `harmonic_head` origin (metres).
    pub az_base_y_m: f32,
    /// Lateral half-width to the engraved side latitude dial (metres).
    pub lat_dial_x_m: f32,
}

/// Exact `Astra 19A` `harmonic.pack` latitude pivot origin in `harmonic_head`-local metres.
pub const HARMONIC_PIVOT: Vec3 = Vec3::new(0.0, 0.135, 0.0);
/// Exact `Astra 19A` `harmonic.pack` RA/DEC cross offset from `HARMONIC_PIVOT` (`eq_ra_axis() * 0.116`).
#[allow(clippy::excessive_precision)]
pub const HARMONIC_RA_OFFSET: Vec3 = Vec3::new(0.0, 0.074_563_363, -0.088_861_155);
/// Exact `Astra 19A` `harmonic.pack` RA-to-DEC bearing seam offset along `+DEC` (`eq_dec_axis() * 0.064`).
#[allow(clippy::excessive_precision)]
pub const HARMONIC_DEC_OFFSET: Vec3 = Vec3::new(0.0, 0.049_026_844, 0.041_138_407);
/// Exact `Astra 19A` `harmonic.pack` Vixen dovetail saddle bed height along `+DEC` from the cross (metres).
pub const HARMONIC_SADDLE_BED_Y: f32 = 0.092;

/// Default ZKO HM5 strain-wave harmonic mount dimensions matched to `Astra 19A` `harmonic.pack` (`0.005 mm`).
pub const HARMONIC_DEFAULT_DIMS: HarmonicDimensions = HarmonicDimensions {
    pivot: HARMONIC_PIVOT,
    ra_offset_m: 0.116,
    saddle_offset_m: HARMONIC_SADDLE_BED_Y,
    polar_bore_offset_m: 0.055,
    az_base_y_m: 0.040,
    lat_dial_x_m: 0.064,
};

/// World-space hotspot center on the lower harmonic azimuth base (Stage 1 `VIEW_EQ_AIM`).
pub fn harmonic_azimuth_base_at(rig: &EqRigPose, dims: HarmonicDimensions) -> Vec3 {
    rig.head_at + rig.head_turn.turn(Vec3::new(0.0, dims.az_base_y_m, 0.0))
}

/// World-space hotspot center on the harmonic side latitude dial (`side = ±1.0`, Stage 2 `VIEW_EQ_TILT`).
pub fn harmonic_latitude_dial_at(rig: &EqRigPose, side: f32, dims: HarmonicDimensions) -> Vec3 {
    rig.head_at + rig.head_turn.turn(dims.pivot + Vec3::X * (dims.lat_dial_x_m * side))
}

/// World-space hotspot center on the rear polar alignment bore of the harmonic mount (Stage 3 `VIEW_EQ_POLAR`).
pub fn harmonic_polar_bore_at(rig: &EqRigPose, dims: HarmonicDimensions) -> Vec3 {
    rig.cradle_at + rig.cradle_turn.turn(-eq_ra_axis() * dims.polar_bore_offset_m)
}

/// Compute connected world-space transforms for all articulated strain-wave harmonic equatorial
/// sub-assemblies using explicit `dims` (parameterizable to match `harmonic.pack` to `0.00 mm`).
pub fn harmonic_rig_pose_with_dims(
    tripod_at: Vec3,
    tripod_base_turn: Quat,
    eq: EqSetup,
    dec_slide_m: f32,
    dims: HarmonicDimensions,
) -> EqRigPose {
    let (head_at, head_turn) = leveling_plate(tripod_at, eq);
    let tripod_turn = tripod_base_turn;

    let lat_tilt = Quat::around(Vec3::X, (eq.latitude_deg() - 40.0) * eq_sim::DEG);
    let cradle_at = head_at + head_turn.turn(dims.pivot);
    let cradle_turn = (head_turn * lat_tilt).normalized();

    let ra_rot = Quat::around(eq_ra_axis(), eq.ra_angle_rad);
    let ra_at = cradle_at + cradle_turn.turn(eq_ra_axis() * dims.ra_offset_m);
    let ra_turn = (cradle_turn * ra_rot).normalized();

    let dec_rot = Quat::around(eq_dec_axis(), eq.dec_angle_rad);
    let saddle_at = ra_at;
    let saddle_turn = (ra_turn * dec_rot).normalized();

    let park = eq_park_turn();
    let tube_turn = (saddle_turn * park).normalized();
    let saddle_bed = saddle_at + saddle_turn.turn(eq_dec_axis() * dims.saddle_offset_m);
    let tube_at = saddle_bed + tube_turn.up() * VIXEN_RAIL_OFFSET_Y + tube_turn.forward() * dec_slide_m;

    EqRigPose {
        tripod_at,
        tripod_turn,
        head_at,
        head_turn,
        cradle_at,
        cradle_turn,
        ra_at,
        ra_turn,
        saddle_at,
        saddle_turn,
        cw5_at: ra_at,
        cw5_turn: (ra_turn * park).normalized(),
        tube_at,
        tube_turn,
    }
}

/// Compute connected world-space transforms for the ZKO HM5 strain-wave harmonic mount
/// using `HARMONIC_DEFAULT_DIMS`.
pub fn harmonic_rig_pose(
    tripod_at: Vec3,
    tripod_base_turn: Quat,
    eq: EqSetup,
    dec_slide_m: f32,
) -> EqRigPose {
    harmonic_rig_pose_with_dims(tripod_at, tripod_base_turn, eq, dec_slide_m, HARMONIC_DEFAULT_DIMS)
}

/// Live articulated `EqRigPose` for the fitted strain-wave harmonic head in `world`, if mounted.
pub fn live_harmonic_rig_pose(world: &World) -> Option<EqRigPose> {
    let head_e = find_kind(world, PART_HARMONIC_HEAD)?;
    let head_item = world.get::<GearItem>(head_e)?;
    if head_item.state != STATE_FITTED || head_item.parent.is_none() {
        return None;
    }
    let tripod_spot = world.get::<Spot>(head_item.parent)?;
    let tripod_item = world.get::<GearItem>(head_item.parent)?;
    let eq = eq_setup(world).unwrap_or_else(EqSetup::on_patio);
    let dec_slide_m = rig_optics(world).map_or(0.0, |o| o.dec_slide_m);
    Some(harmonic_rig_pose(tripod_spot.at.narrow(), Quat::around(Vec3::Y, -tripod_item.az), eq, dec_slide_m))
}

/// Live articulated `(mount_kind, EqRigPose)` for whichever equatorial head (`PART_EQ_HEAD` or
/// `PART_HARMONIC_HEAD`) is currently fitted onto the tripod in `world`.
pub fn live_equatorial_rig_pose(world: &World) -> Option<(u32, EqRigPose)> {
    if let Some(head_e) = find_kind(world, PART_EQ_HEAD)
        && let Some(head_item) = world.get::<GearItem>(head_e)
        && head_item.state == STATE_FITTED
        && !head_item.parent.is_none()
        && let Some(tripod_spot) = world.get::<Spot>(head_item.parent)
        && let Some(tripod_item) = world.get::<GearItem>(head_item.parent)
    {
        let eq = eq_setup(world).unwrap_or_else(EqSetup::on_patio);
        let dec_slide_m = rig_optics(world).map_or(0.0, |o| o.dec_slide_m);
        return Some((
            PART_EQ_HEAD,
            eq_rig_pose(tripod_spot.at.narrow(), Quat::around(Vec3::Y, -tripod_item.az), eq, dec_slide_m),
        ));
    }
    live_harmonic_rig_pose(world).map(|rig| (PART_HARMONIC_HEAD, rig))
}

/// Live articulated `EqRigPose` for the fitted equatorial head (`PART_EQ_HEAD` or `PART_HARMONIC_HEAD`)
/// in `world`, if mounted on the tripod.
pub fn live_eq_rig_pose(world: &World) -> Option<EqRigPose> {
    live_equatorial_rig_pose(world).map(|(_, rig)| rig)
}

/// Solve exact German Equatorial `(ra_angle_rad, dec_angle_rad)` so that
/// `(head_turn * Quat::around(RA, ra) * Quat::around(DEC, dec) * eq_park_turn()).forward()`
/// equals `target_dir`, choosing the counterweight-down branch within `±RA_STOP_RAD`.
pub fn solve_eq_angles(head_turn: Quat, target_dir: Vec3, current_ra: f32) -> (f32, f32) {
    let ra_axis = eq_ra_axis();
    let dec_axis = eq_dec_axis();
    let local_dir = head_turn.inverse().turn(target_dir).direction_or(ra_axis);
    let c_ra = local_dir.dot(ra_axis).clamp(-1.0, 1.0);
    let c_x = local_dir.dot(Vec3::X);
    let c_dec = local_dir.dot(dec_axis);
    let sin_dec = (c_x * c_x + c_dec * c_dec).sqrt();
    let dec_mag = acos(c_ra);
    if sin_dec < 1e-5 {
        return (
            current_ra.clamp(-eq_sim::RA_STOP_RAD, eq_sim::RA_STOP_RAD),
            if c_ra >= 0.0 { 0.0 } else { PI },
        );
    }
    let ra1 = atan2(c_dec, -c_x);
    let dec1 = dec_mag;
    let ra2 = atan2(-c_dec, c_x);
    let dec2 = -dec_mag;

    let ok1 = ra1.abs() <= eq_sim::RA_STOP_RAD;
    let ok2 = ra2.abs() <= eq_sim::RA_STOP_RAD;
    match (ok1, ok2) {
        (true, false) => (ra1, dec1),
        (false, true) => (ra2, dec2),
        (true, true) => {
            if (ra1 - current_ra).abs() <= (ra2 - current_ra).abs() {
                (ra1, dec1)
            } else {
                (ra2, dec2)
            }
        }
        (false, false) => {
            if ra1.abs() <= ra2.abs() {
                (ra1.clamp(-eq_sim::RA_STOP_RAD, eq_sim::RA_STOP_RAD), dec1)
            } else {
                (ra2.clamp(-eq_sim::RA_STOP_RAD, eq_sim::RA_STOP_RAD), dec2)
            }
        }
    }
}

/// Solve exact German Equatorial `(ra_angle_rad, dec_angle_rad)` targeting a specific pier side
/// (`prefer_east_pier = true` chooses the East-pier `dec >= 0` branch; `false` chooses the
/// West-pier `dec <= 0` branch) within `±RA_STOP_RAD`, used for smooth joint-space meridian flips.
pub fn solve_eq_angles_for_pier(
    head_turn: Quat,
    target_dir: Vec3,
    prefer_east_pier: bool,
    fallback_ra: f32,
) -> (f32, f32) {
    let ra_axis = eq_ra_axis();
    let dec_axis = eq_dec_axis();
    let local_dir = head_turn.inverse().turn(target_dir).direction_or(ra_axis);
    let c_ra = local_dir.dot(ra_axis).clamp(-1.0, 1.0);
    let c_x = local_dir.dot(Vec3::X);
    let c_dec = local_dir.dot(dec_axis);
    let sin_dec = (c_x * c_x + c_dec * c_dec).sqrt();
    let dec_mag = acos(c_ra);
    if sin_dec < 1e-5 {
        return (
            fallback_ra.clamp(-eq_sim::RA_STOP_RAD, eq_sim::RA_STOP_RAD),
            if c_ra >= 0.0 { 0.0 } else { PI },
        );
    }
    let ra1 = atan2(c_dec, -c_x);
    let dec1 = dec_mag;
    let ra2 = atan2(-c_dec, c_x);
    let dec2 = -dec_mag;

    let ok1 = ra1.abs() <= eq_sim::RA_STOP_RAD;
    let ok2 = ra2.abs() <= eq_sim::RA_STOP_RAD;
    if prefer_east_pier {
        if ok1 {
            (ra1, dec1)
        } else if ok2 {
            (ra2, dec2)
        } else {
            (ra1.clamp(-eq_sim::RA_STOP_RAD, eq_sim::RA_STOP_RAD), dec1)
        }
    } else if ok2 {
        (ra2, dec2)
    } else if ok1 {
        (ra1, dec1)
    } else {
        (ra2.clamp(-eq_sim::RA_STOP_RAD, eq_sim::RA_STOP_RAD), dec2)
    }
}

/// Articulated world `(saddle_at, saddle_turn)` for `burrow.pack::altaz_saddle`.
/// Local origin `(0, 0, 0)` sits at `ALTAZ_PIVOT` `(0, 0.300, 0)` in `altaz_head`-local space and
/// pitches around local `+X` by `+alt_rad` so `-Z` (tube front) tilts upward toward `+Y`.
pub fn altaz_saddle_pose(head_at: Vec3, head_turn: Quat, alt_rad: f32) -> (Vec3, Quat) {
    let pivot_world = head_at + head_turn.turn(ALTAZ_PIVOT);
    let clamped_alt = alt_rad.clamp(-4.0 * DEG, 90.0 * DEG);
    let saddle_turn = (head_turn * Quat::around(Vec3::X, clamped_alt)).normalized();
    (pivot_world, saddle_turn)
}

/// World `(tube_at, tube_turn)` for any Vixen-rail optical tube (`PART_LARKSPUR_80`,
/// `PART_BURROW_127`, or `PART_MERIDIAN_8`) seated on `altaz_saddle` so its dovetail rail
/// rests 0.00 mm flush at every altitude.
pub fn altaz_tube_pose(head_at: Vec3, head_turn: Quat, alt_rad: f32, tube_kind: u32) -> (Vec3, Quat) {
    let (pivot_world, saddle_turn) = altaz_saddle_pose(head_at, head_turn, alt_rad);
    let seat_world = pivot_world + saddle_turn.turn(ALTAZ_SADDLE_SEAT_LOCAL);
    let tube_at = seat_world + saddle_turn.up() * vixen_rail_offset_y(tube_kind);
    (tube_at, saddle_turn)
}

/// World-space holster clamp pose on the +Z steel tripod leg for the GoTo hand controller.
pub fn eq_pad_cradle(tripod_at: Vec3, tripod_turn: Quat) -> (Vec3, Quat) {
    let foot = Vec3::new(0., 0.017, 0.430);
    let hinge = Vec3::new(0., 0.876, 0.083);
    let axis = (hinge - foot).direction_or(Vec3::Y);
    let local_turn = Quat::from_axes(Vec3::X, axis, Vec3::X.cross(axis));
    let at = tripod_at + tripod_turn.turn(foot + axis * 0.735);
    let turn = (tripod_turn * local_turn).normalized();
    (at, turn)
}

pub fn eyepiece_focal_mm(kind: u32) -> Option<f32> {
    match kind {
        PART_EYEPIECE_40 => Some(40.0),
        PART_EYEPIECE_32 => Some(32.0),
        PART_EYEPIECE_20 => Some(20.0),
        PART_EYEPIECE_13 => Some(13.0),
        PART_EYEPIECE_9 => Some(9.0),
        PART_EYEPIECE_6 => Some(6.0),
        _ => None,
    }
}

/// Optical magnification on Big Tub 8 (37.5× for 32 mm, 133.3× for 9 mm, 8× for finder).
pub fn magnification(kind: u32) -> f32 {
    tube_magnification(PART_BIG_TUB_8, kind, false)
}

/// Optical magnification for any tube + optic + optional 2× Barlow combination.
pub fn tube_magnification(tube_kind: u32, optic_kind: u32, has_barlow: bool) -> f32 {
    if optic_kind == PART_FINDER_850 {
        return 8.0;
    }
    if optic_kind == PART_RED_DOT {
        return 1.0;
    }
    let Some(ep_fl) = eyepiece_focal_mm(optic_kind) else { return 1.0 };
    let focal = tube_focal_mm(tube_kind);
    let factor = if has_barlow { 2.0 } else { 1.0 };
    (focal * factor) / ep_fl
}

/// Optimal focal plane drawtube position in millimetres for `kind`.
pub fn best_focus_mm(kind: u32) -> f32 {
    spec(kind).best_focus_mm
}

/// Angular blur diameter in arcseconds from drawtube defocus on Big Tub 8 (f/5.91).
pub fn defocus_arcsec(kind: u32, focus_mm: f32) -> f32 {
    tube_defocus_arcsec(PART_BIG_TUB_8, kind, focus_mm)
}

/// Angular blur diameter in arcseconds from drawtube defocus on `tube_kind`.
pub fn tube_defocus_arcsec(tube_kind: u32, kind: u32, focus_mm: f32) -> f32 {
    let focal = tube_focal_mm(tube_kind);
    let f_ratio = tube_f_ratio(tube_kind);
    let disc_mm = (focus_mm - best_focus_mm(kind)).abs() / f_ratio;
    (disc_mm / focal) * RAD_TO_ARCSEC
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
    PlaceSurface { item: Entity, at: Vec3, yaw: f32 },
    Fit { item: Entity, parent: Entity },
    Observe(Entity),
    GrabTube(Entity),
    LevelTripod(Entity),
    BalanceEq(Entity),
    RoughNorth(Entity),
    SetLatitude(Entity),
    PolarAlign(Entity),
    SlewGoto(Entity),
    ToggleCap(Entity),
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
    eq_sim::register(world);
    world.register::<GearItem>();
    world.register::<Customer>();
    world.register::<TubeCondition>();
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

fn make_kinematic(world: &mut World, entity: Entity) {
    world.remove::<Mass>(entity);
    world.remove::<Moving>(entity);
}

/// Free Play keeps one of every part, in the original spawn order.
pub fn spawn_gear(world: &mut World, place: Entity) -> [Entity; PART_COUNT] {
    std::array::from_fn(|index| spawn_part(world, place, PARTS[index].kind))
}

pub fn spawn_part(world: &mut World, place: Entity, kind: u32) -> Entity {
    let part = spec(kind);
    let spot = Spot { at: part.home_at.wide(), turn: part.home_turn, place };
    let item = GearItem {
        kind: part.kind,
        state: STATE_HOME,
        focus_mm: part.best_focus_mm,
        spare: if part.kind == PART_BIG_TUB_8 { CAP_ON } else { 0 },
        ..GearItem::default()
    };
    let e = world.spawn((spot, collider_for(part, true), item));
    if part.kind == PART_TRIPOD {
        world.insert(e, EqSetup::on_patio());
    }
    if is_tube(kind) {
        world.insert(e, TubeCondition::default());
    }
    e
}

/// The customer rests on the vacant right end of the workbench, focuser up.
fn home(world: &World, entity: Entity, part: &PartSpec) -> (Vec3, Quat) {
    if world.get::<Customer>(entity).is_some() {
        (Vec3::new(10.535, 0.9865, 0.54), Quat::around(Vec3::Y, -0.62) * Quat::around(Vec3::Z, FRAC_PI_2))
    } else {
        (part.home_at, part.home_turn)
    }
}

pub fn return_to_storage(world: &mut World, entity: Entity) {
    if let Some(gear) = world.get::<GearItem>(entity).copied()
        && let Some(place) = world.get::<Spot>(entity).map(|s| s.place)
    {
        park_home(world, entity, place, gear);
    }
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
    fitted_children(world, tube).into_iter().find(|(_, g)| is_finder(g.kind)).map(|(e, _)| e)
}

pub fn fitted_barlow(world: &World, tube: Entity) -> Option<Entity> {
    fitted_children(world, tube).into_iter().find(|(_, g)| g.kind == PART_BARLOW_2X).map(|(e, _)| e)
}

pub fn fitted_bahtinov(world: &World, tube: Entity) -> Option<Entity> {
    fitted_children(world, tube).into_iter().find(|(_, g)| g.kind == PART_BAHTINOV).map(|(e, _)| e)
}

pub fn fitted_eq_head(world: &World, tripod: Entity) -> Option<Entity> {
    fitted_children(world, tripod).into_iter().find(|(_, g)| g.kind == PART_EQ_HEAD).map(|(e, _)| e)
}

pub fn fitted_harmonic_head(world: &World, tripod: Entity) -> Option<Entity> {
    fitted_children(world, tripod).into_iter().find(|(_, g)| g.kind == PART_HARMONIC_HEAD).map(|(e, _)| e)
}

pub fn fitted_equatorial_head(world: &World, tripod: Entity) -> Option<Entity> {
    fitted_children(world, tripod).into_iter().find(|(_, g)| is_equatorial_mount(g.kind)).map(|(e, _)| e)
}

pub fn fitted_altaz_head(world: &World, tripod: Entity) -> Option<Entity> {
    fitted_children(world, tripod).into_iter().find(|(_, g)| g.kind == PART_ALTAZ_HEAD).map(|(e, _)| e)
}

/// Returns whichever equatorial head (`PART_EQ_HEAD` or `PART_HARMONIC_HEAD`) is currently
/// fitted onto a tripod in `world`.
pub fn active_equatorial_head(world: &World) -> Option<(Entity, GearItem)> {
    for kind in [PART_EQ_HEAD, PART_HARMONIC_HEAD] {
        if let Some(head) = find_kind(world, kind)
            && let Some(gear) = world.get::<GearItem>(head).copied()
            && gear.state == STATE_FITTED
            && !gear.parent.is_none()
        {
            return Some((head, gear));
        }
    }
    None
}

/// Ordered list of all counterweight entities currently fitted onto `eq_head` (`0..=3`),
/// sorted heaviest-first closest to the EQ head (`5.0 -> 5.0 -> 2.5 -> 1.5 kg`).
pub fn fitted_cws(world: &World, eq_head: Entity) -> Vec<Entity> {
    let mut cws: Vec<(i32, u32, Entity)> = fitted_children(world, eq_head)
        .into_iter()
        .filter(|(_, g)| is_counterweight(g.kind))
        .map(|(e, g)| (-((cw_mass_kg(g.kind) * 100.0) as i32), g.kind, e))
        .collect();
    cws.sort_unstable();
    cws.into_iter().map(|(_, _, e)| e).collect()
}

/// Ordered `(mass_kg, thickness_m)` stack for all counterweights fitted on `eq_head`
/// (heaviest-first, matching `fitted_cws`).
pub fn fitted_cw_discs(world: &World, eq_head: Entity) -> Vec<(f32, f32)> {
    fitted_cws(world, eq_head)
        .into_iter()
        .filter_map(|e| world.get::<GearItem>(e).map(|g| (cw_mass_kg(g.kind), cw_thickness_m(g.kind))))
        .collect()
}

/// Total counterweight mass in kilograms currently mounted on `eq_head`.
pub fn fitted_cw_total_kg(world: &World, eq_head: Entity) -> f32 {
    fitted_cw_discs(world, eq_head).iter().map(|&(m, _)| m).sum()
}

/// Number of counterweight discs currently fitted onto `eq_head` (`0..=3`).
pub fn fitted_cw_count(world: &World, eq_head: Entity) -> u32 {
    fitted_cws(world, eq_head).len() as u32
}

pub fn fitted_cw5(world: &World, eq_head: Entity) -> Option<Entity> {
    fitted_cws(world, eq_head).into_iter().next()
}

/// Cumulative center-to-center offsets along the counterweight bar for stacked `(mass_kg, thickness_m)`
/// discs seated flush with zero overlap (`offset[0] = 0.0`, `offset[i] = offset[i-1] + 0.5 * (t_{i-1} + t_i)`).
pub fn cw_stack_offsets_m(discs: &[(f32, f32)]) -> Vec<f32> {
    let mut out = Vec::with_capacity(discs.len());
    let mut offset = 0.0_f32;
    for (i, &(_, thick_m)) in discs.iter().enumerate() {
        if i > 0 {
            offset += 0.5 * (discs[i - 1].1.max(0.0) + thick_m.max(0.0));
        }
        out.push(offset);
    }
    out
}

pub fn fitted_larkspur(world: &World, eq_head: Entity) -> Option<Entity> {
    fitted_children(world, eq_head).into_iter().find(|(_, g)| g.kind == PART_LARKSPUR_80).map(|(e, _)| e)
}

pub fn fitted_eq_tube(world: &World, eq_head: Entity) -> Option<Entity> {
    fitted_children(world, eq_head).into_iter().find(|(_, g)| is_eq_tube(g.kind)).map(|(e, _)| e)
}

pub fn fitted_altaz_tube(world: &World, altaz_head: Entity) -> Option<Entity> {
    fitted_children(world, altaz_head).into_iter().find(|(_, g)| is_altaz_tube(g.kind)).map(|(e, _)| e)
}

pub fn fitted_diagonal(world: &World, tube: Entity) -> Option<Entity> {
    fitted_children(world, tube).into_iter().find(|(_, g)| g.kind == PART_STAR_DIAGONAL).map(|(e, _)| e)
}

pub fn fitted_camera(world: &World, tube: Entity) -> Option<Entity> {
    fitted_children(world, tube).into_iter().find(|(_, g)| g.kind == PART_CMOS_CAMERA).map(|(e, _)| e)
}

/// Returns the optical tube currently mounted on an equatorial head (`PART_EQ_HEAD` or
/// `PART_HARMONIC_HEAD`), if any (`Larkspur 80`, `Burrow 127`, or `Meridian 8`).
pub fn active_eq_tube(world: &World) -> Option<(Entity, GearItem)> {
    let (head, _) = active_equatorial_head(world)?;
    let tube = fitted_eq_tube(world, head)?;
    let gear = world.get::<GearItem>(tube).copied()?;
    (gear.state == STATE_FITTED).then_some((tube, gear))
}

pub fn fitted_filter(world: &World, eyepiece: Entity) -> Option<Entity> {
    fitted_children(world, eyepiece).into_iter().find(|(_, g)| is_filter(g.kind)).map(|(e, _)| e)
}

pub fn fitted_hand_pad(world: &World, tripod: Entity) -> Option<Entity> {
    fitted_children(world, tripod).into_iter().find(|(_, g)| g.kind == PART_HAND_PAD).map(|(e, _)| e)
}

/// Canonical entity owning the replicated `WorkshopState` component (server root entity), if spawned.
pub fn workshop_state_entity(world: &World) -> Option<Entity> {
    world.only::<WorkshopState>()
}

/// Current replicated shed workbench repair shop state, if spawned.
pub fn workshop_state(world: &World) -> Option<WorkshopState> {
    workshop_state_entity(world).and_then(|e| world.get::<WorkshopState>(e).copied())
}

/// Canonical entity owning the replicated `ObservatoryProgress` component (server root entity), if spawned.
pub fn observatory_progress_entity(world: &World) -> Option<Entity> {
    world.only::<ObservatoryProgress>()
}

/// Current replicated cooled CMOS/IR camera, dark-sky site & club quest state, if spawned.
pub fn observatory_progress(world: &World) -> Option<ObservatoryProgress> {
    observatory_progress_entity(world).and_then(|e| world.get::<ObservatoryProgress>(e).copied())
}

/// Canonical entity owning the replicated `EqSetup` component (`PART_TRIPOD`).
pub fn eq_setup_entity(world: &World) -> Option<Entity> {
    world.only::<EqSetup>()
}

/// Current replicated equatorial setup state, if spawned.
pub fn eq_setup(world: &World) -> Option<EqSetup> {
    eq_setup_entity(world).and_then(|e| world.get::<EqSetup>(e).copied())
}

/// Canonical entity owning the replicated `RigOptics` component (server root entity), if spawned.
pub fn rig_optics_entity(world: &World) -> Option<Entity> {
    world.only::<RigOptics>()
}

/// Current replicated optical/mechanical state, if spawned.
pub fn rig_optics(world: &World) -> Option<RigOptics> {
    rig_optics_entity(world).and_then(|e| world.get::<RigOptics>(e).copied())
}

/// Canonical entity owning the replicated `RigFasteners` component (server root entity), if spawned.
pub fn rig_fasteners_entity(world: &World) -> Option<Entity> {
    world.only::<RigFasteners>()
}

/// Current replicated individual fastener state, if spawned.
pub fn rig_fasteners(world: &World) -> Option<RigFasteners> {
    rig_fasteners_entity(world).and_then(|e| world.get::<RigFasteners>(e).copied())
}

/// Canonical entity owning the replicated `GotoPad` component (server root entity), if spawned.
pub fn goto_pad_entity(world: &World) -> Option<Entity> {
    world.only::<GotoPad>()
}

/// Current replicated GoTo hand controller state, if spawned.
pub fn goto_pad(world: &World) -> Option<GotoPad> {
    goto_pad_entity(world).and_then(|e| world.get::<GotoPad>(e).copied())
}

/// Canonical entity owning the replicated `NightConfig` component (server root entity), if spawned.
pub fn night_config_entity(world: &World) -> Option<Entity> {
    world.only::<NightConfig>()
}

/// Current replicated seasonal night & Moon phase configuration, if spawned.
pub fn night_config(world: &World) -> Option<NightConfig> {
    night_config_entity(world).and_then(|e| world.get::<NightConfig>(e).copied())
}

/// Exact verified parent-local `(anchor_m, outward_axis)` for each of the 14 physical fasteners
/// matching Astra 9B's `fasteners.pack` washer-origin `+Z` head convention.
#[allow(clippy::excessive_precision)]
pub const fn fastener_local_anchor(id: FastenerId) -> (Vec3, Vec3) {
    match id {
        FastenerId::PierBoltFL => (Vec3::new(-0.041012193, 0.022, -0.041012193), Vec3::Y),
        FastenerId::PierBoltFR => (Vec3::new(0.041012193, 0.022, -0.041012193), Vec3::Y),
        FastenerId::PierBoltRL => (Vec3::new(-0.041012193, 0.022, 0.041012193), Vec3::Y),
        FastenerId::PierBoltRR => (Vec3::new(0.041012193, 0.022, 0.041012193), Vec3::Y),
        FastenerId::SaddleFront => (Vec3::new(0.054, 0.066636606, 0.096382378), Vec3::X),
        FastenerId::SaddleRear => (Vec3::new(0.054, 0.106489438, 0.048887622), Vec3::X),
        FastenerId::ClutchRa => (EQ_CLUTCH_RA_CRADLE, Vec3::X),
        FastenerId::ClutchDec => (Vec3::new(-0.054, -0.016086933, -0.013498540), Vec3::new(-1.0, 0.0, 0.0)),
        FastenerId::CwLock => (Vec3::new(0.0, 0.0, -0.0725), Vec3::new(0.0, 0.0, -1.0)),
        FastenerId::DobFocuserLock => (Vec3::new(0.0, -0.007, 0.030), Vec3::Z),
        FastenerId::LarkFocuserLock => (Vec3::new(-0.022, 0.0, 0.381), Vec3::new(-1.0, 0.0, 0.0)),
        // Alt-Az head (`burrow.pack::altaz_head` + `altaz_saddle`):
        // - Pier bolt sits on the r = 53 mm base deck at front -Z (clear of fork arm at z = ±27 mm).
        // - Altitude clutch lever sits flush on the +X = 168 mm outer yoke hub at Y = 300 mm.
        // - Vixen saddle clamp knob sits flush on the -X = -40 mm jaw center of `altaz_saddle`.
        FastenerId::AltAzPierBolt => (Vec3::new(0.0, 0.051, -0.044), Vec3::Y),
        FastenerId::AltAzTensionKnob => (Vec3::new(0.168, 0.300, 0.0), Vec3::X),
        FastenerId::AltAzSaddleKnob => (Vec3::new(-0.040, -0.091, 0.0), Vec3::new(-1.0, 0.0, 0.0)),
    }
}

/// Deterministic world-space quaternion aligning fastener local `+Z` to `parent_turn * local_axis`
/// and rolling by `spin_rad` around the fastener's shaft axis.
pub fn fastener_world_turn(parent_turn: Quat, local_axis: Vec3, spin_rad: f32) -> Quat {
    (parent_turn * Quat::between(Vec3::Z, local_axis) * Quat::around(Vec3::Z, spin_rad)).normalized()
}

/// Computes live world-space kinematic poses for all 11 individual 3D fasteners on currently
/// fitted telescope hardware in `world`. Unmounted parts yield hidden poses.
pub fn fastener_world_poses(world: &World) -> [FastenerPose; fasteners::FASTENER_COUNT] {
    let mut poses = std::array::from_fn(|i| FastenerPose::hidden(FastenerId::ALL[i]));
    let fast = rig_fasteners(world).unwrap_or_default();

    let mut eq_rig: Option<(u32, EqRigPose)> = None;
    if let Some((head_kind, rig)) = live_equatorial_rig_pose(world) {
        eq_rig = Some((head_kind, rig));

        for id in FastenerId::PIER_BOLTS {
            let (anchor, axis) = fastener_local_anchor(id);
            poses[id.as_u8() as usize] =
                fasteners::compute_pose(id, rig.head_at, rig.head_turn, anchor, axis, fast.get(id));
        }
        for id in FastenerId::SADDLE_KNOBS {
            let (anchor, axis) = fastener_local_anchor(id);
            poses[id.as_u8() as usize] =
                fasteners::compute_pose(id, rig.saddle_at, rig.saddle_turn, anchor, axis, fast.get(id));
        }
        if head_kind == PART_EQ_HEAD {
            {
                let id = FastenerId::ClutchRa;
                let (anchor, axis) = fastener_local_anchor(id);
                poses[id.as_u8() as usize] =
                    fasteners::compute_pose(id, rig.cradle_at, rig.cradle_turn, anchor, axis, fast.get(id));
            }
            {
                let id = FastenerId::ClutchDec;
                let (anchor, axis) = fastener_local_anchor(id);
                poses[id.as_u8() as usize] =
                    fasteners::compute_pose(id, rig.ra_at, rig.ra_turn, anchor, axis, fast.get(id));
            }
        }
    }

    if let Some(cw_e) = find_kind(world, PART_EQ_HEAD)
        .and_then(|h| fitted_cw5(world, h))
        .or_else(|| find_kind(world, PART_CW5))
        && let Some(cw_item) = world.get::<GearItem>(cw_e)
        && cw_item.state == STATE_FITTED
        && let Some((cw_at, cw_turn)) = eq_rig
            .filter(|(k, _)| *k == PART_EQ_HEAD)
            .map(|(_, r)| (r.cw5_at, r.cw5_turn))
            .or_else(|| world.get::<Spot>(cw_e).map(|s| (s.at.narrow(), s.turn)))
    {
        let id = FastenerId::CwLock;
        let (anchor, axis) = fastener_local_anchor(id);
        poses[id.as_u8() as usize] = fasteners::compute_pose(id, cw_at, cw_turn, anchor, axis, fast.get(id));
    }

    if let Some(dob_e) = mounted_dob(world)
        && let Some(dob_item) = world.get::<GearItem>(dob_e)
        && dob_item.state == STATE_FITTED
        && let Some(dob_spot) = world.get::<Spot>(dob_e)
    {
        let tube_at = dob_spot.at.narrow();
        let tube_turn = dob_spot.turn;
        let eye_turn = DOB_EYE_TURN.normalized();
        let socket_at = tube_at + tube_turn.turn(DOB_EYE_AT);
        let socket_turn = (tube_turn * eye_turn).normalized();
        let id = FastenerId::DobFocuserLock;
        let (anchor, axis) = fastener_local_anchor(id);
        poses[id.as_u8() as usize] =
            fasteners::compute_pose(id, socket_at, socket_turn, anchor, axis, fast.get(id));
    }

    if let Some(lark_e) = find_kind(world, PART_LARKSPUR_80)
        && let Some(lark_item) = world.get::<GearItem>(lark_e)
        && lark_item.state == STATE_FITTED
        && let Some((lark_at, lark_turn)) = (world
            .get::<GearItem>(lark_item.parent)
            .is_some_and(|p| is_equatorial_mount(p.kind))
            .then_some(eq_rig)
            .flatten()
            .map(|(_, r)| (r.tube_at, r.tube_turn)))
        .or_else(|| world.get::<Spot>(lark_e).map(|s| (s.at.narrow(), s.turn)))
    {
        let id = FastenerId::LarkFocuserLock;
        let (anchor, axis) = fastener_local_anchor(id);
        poses[id.as_u8() as usize] =
            fasteners::compute_pose(id, lark_at, lark_turn, anchor, axis, fast.get(id));
    }

    if let Some(altaz_e) = find_kind(world, PART_ALTAZ_HEAD)
        && let Some(altaz_item) = world.get::<GearItem>(altaz_e)
        && altaz_item.state == STATE_FITTED
        && !altaz_item.parent.is_none()
        && let Some(tripod_spot) = world.get::<Spot>(altaz_item.parent)
    {
        let head_at = tripod_spot.at.narrow() + Vec3::Y * TRIPOD_TOP_HEIGHT;
        let head_turn = Quat::around(Vec3::Y, -altaz_item.az);
        let alt_rad = fitted_altaz_tube(world, altaz_e)
            .and_then(|tube_e| world.get::<GearItem>(tube_e))
            .map_or(0.0, |g| g.alt);
        let (saddle_at, saddle_turn) = altaz_saddle_pose(head_at, head_turn, alt_rad);

        for id in [FastenerId::AltAzPierBolt, FastenerId::AltAzTensionKnob] {
            let (anchor, axis) = fastener_local_anchor(id);
            poses[id.as_u8() as usize] =
                fasteners::compute_pose(id, head_at, head_turn, anchor, axis, fast.get(id));
        }
        {
            let id = FastenerId::AltAzSaddleKnob;
            let (anchor, axis) = fastener_local_anchor(id);
            poses[id.as_u8() as usize] =
                fasteners::compute_pose(id, saddle_at, saddle_turn, anchor, axis, fast.get(id));
        }
    }

    poses
}

/// Returns `true` when the ray `(origin, ray)` hits a mounted opaque telescope tube OBB strictly
/// closer than `fast_dist`, preventing selection of a base pier bolt (such as `AltAzPierBolt` or
/// EQ pier bolts) right through a horizontal or overhanging optical tube.
pub fn fastener_occluded_by_tube(
    world: &World,
    origin: Vec3,
    ray: Vec3,
    fast_id: FastenerId,
    fast_dist: f32,
) -> bool {
    if !(fast_id.is_pier_bolt() || fast_id == FastenerId::AltAzPierBolt) {
        return false;
    }
    for (_, spot, item) in all_gear(world) {
        if item.state != STATE_FITTED || !is_tube(item.kind) {
            continue;
        }
        let center = item_center(&spot, item.kind);
        if let Some(t_tube) = ray_obb(origin, ray, center, spot.turn, spec(item.kind).size, 0.0, fast_dist)
            && t_tube < fast_dist - 1e-4
        {
            return true;
        }
    }
    false
}

/// Radius of the 3-knob primary mirror collimation bolt circle on the rear cell of `Big Tub 8`.
pub const COLLIM_KNOB_RADIUS_M: f32 = 0.085;
/// Rear primary mirror cell collar Z coordinate in `Big Tub 8`'s optical centerline frame.
/// With `dob`'s rear plate at `Z = 0.5680` m and an `18 mm` threaded stud along `-Z`, seating the
/// collar at `0.5735` m threads the stud `12.5 mm` solidly inside the plate at neutral (`0` turns)
/// and `>= 6.5 mm` inside across full travel, leaving `5.5 mm` of realistic exposed thread collar.
pub const COLLIM_KNOB_REAR_Z_M: f32 = 0.5735;
/// Maximum interactive raycast reach for the 3 rear `Big Tub 8` collimation knobs.
pub const COLLIM_KNOB_REACH_M: f32 = 1.95;
/// Axial thread travel in metres per full knob revolution (`+turns` CW threads inward `-Z`).
pub const COLLIM_KNOB_THREAD_M_PER_TURN: f32 = 0.002;

/// World-space placement and orientation of one rear `Big Tub 8` primary mirror collimation knob.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CollimKnobPose {
    pub index: u8,
    pub base: Vec3,
    pub head_at: Vec3,
    pub axis: Vec3,
    pub turn: Quat,
    pub visible: bool,
}

/// Local `(x, y, z)` collar position of collimation knob `index` (`0..3`, spaced `0°, 120°, 240°`)
/// in `Big Tub 8`'s optical centerline frame (`-Z` front aperture, `+Z` rear primary mirror cell).
pub fn collim_knob_local_pos(index: usize, turns: f32) -> Vec3 {
    let angle = (index as f32) * (120.0 * DEG);
    let (s, c) = sin_cos(angle);
    let thread_out = (-turns * COLLIM_KNOB_THREAD_M_PER_TURN).clamp(-0.004, 0.006);
    Vec3::new(COLLIM_KNOB_RADIUS_M * c, COLLIM_KNOB_RADIUS_M * s, COLLIM_KNOB_REAR_Z_M + thread_out)
}

/// Compute world-space `CollimKnobPose` for knob `index` (`0..3`) on a `Big Tub 8` at `(tube_at, tube_turn)`.
pub fn collim_knob_pose_on_tube(tube_at: Vec3, tube_turn: Quat, index: usize, turns: f32) -> CollimKnobPose {
    let base = tube_at + tube_turn.turn(collim_knob_local_pos(index, 0.0));
    let head_at = tube_at + tube_turn.turn(collim_knob_local_pos(index, turns));
    let axis = tube_turn.turn(Vec3::Z).direction_or(Vec3::Z);
    // Facing the rear mirror cell (looking along -Z toward the front), clockwise around the
    // outward +Z axis is a negative right-hand angle (`-turns * TAU`).
    let turn = (tube_turn * Quat::around(Vec3::Z, -turns * TAU)).normalized();
    CollimKnobPose { index: index as u8, base, head_at, axis, turn, visible: true }
}

pub fn mounted_dob(world: &World) -> Option<Entity> {
    world
        .view::<&GearItem>()
        .filter_map(|(e, g)| (g.kind == PART_BIG_TUB_8 && g.state == STATE_FITTED).then_some(e))
        .min()
}

pub fn collim_knob_world_poses(world: &World) -> [CollimKnobPose; 3] {
    mounted_dob(world)
        .or_else(|| world.only::<Customer>())
        .or_else(|| find_kind(world, PART_BIG_TUB_8))
        .map(|e| tube_knob_poses(world, e))
        .unwrap_or_default()
}

/// Both a return to the assigned slot and a gentle set-down on the bench count.
pub fn on_workbench(world: &World, tube: Entity) -> bool {
    let Some(g) = world.get::<GearItem>(tube) else { return false };
    if g.kind != PART_BIG_TUB_8 {
        return false;
    }
    g.state == STATE_HOME
        || (g.state == STATE_LOOSE
            && world.get::<Spot>(tube).is_some_and(|s| {
                // Worktop extents in yard.rs, with 25 mm of settling tolerance.
                let at = s.at.narrow();
                (at.x - 10.537).abs() <= 0.523
                    && (at.z + 0.7).abs() <= 1.89
                    && (at.y - resting_y_on_surface(g.kind, 0.8565)).abs() <= 0.025
            }))
}

pub fn tube_knob_poses(world: &World, tube: Entity) -> [CollimKnobPose; 3] {
    let Some((spot, condition)) = world.get::<Spot>(tube).zip(world.get::<TubeCondition>(tube)) else {
        return Default::default();
    };
    if !world
        .get::<GearItem>(tube)
        .is_some_and(|g| g.kind == PART_BIG_TUB_8 && (g.state == STATE_FITTED || on_workbench(world, tube)))
    {
        return Default::default();
    }
    std::array::from_fn(|i| collim_knob_pose_on_tube(spot.at.narrow(), spot.turn, i, condition.primary()[i]))
}

pub fn knob_hit(world: &World, origin: Vec3, ray: Vec3) -> Option<(Entity, u8, f32)> {
    world
        .view::<&TubeCondition>()
        .filter_map(|(tube, _)| {
            let (index, distance) =
                raycast_collim_knobs(origin, ray, COLLIM_KNOB_REACH_M, &tube_knob_poses(world, tube))?;
            Some((tube, index, distance))
        })
        .min_by(|a, b| a.2.total_cmp(&b.2).then(a.0.cmp(&b.0)))
}

/// Resolve the exact entity under the reticle, even with two identical OTAs.
pub fn turn_target_knob(world: &mut World, player: Entity, clockwise: bool) {
    let Some(eye) = player_eye(world, player) else { return };
    if let Some((tube, index, _)) = knob_hit(world, eye.at.narrow(), eye.turn.forward())
        && let Some(mut condition) = world.get::<TubeCondition>(tube).copied()
        && condition.turn_primary(index as usize, clockwise)
    {
        world.insert(tube, condition);
        if let Some(root) = rig_optics_entity(world)
            && let Some(mut optics) = world.get_mut::<RigOptics>(root)
        {
            condition.project_primary(&mut optics);
        }
    }
}

/// Raycast the 3 rear `Big Tub 8` collimation knobs individually, returning `(knob_index, distance)`.
pub fn raycast_collim_knobs(
    origin: Vec3,
    dir: Vec3,
    max_dist: f32,
    poses: &[CollimKnobPose; optics_sim::COLLIM_KNOB_COUNT],
) -> Option<(u8, f32)> {
    let mut best: Option<(u8, f32)> = None;
    for pose in poses {
        if !pose.visible {
            continue;
        }
        // Only selectable from behind the primary mirror cell (not through the solid front tube).
        if (origin - pose.base).dot(pose.axis) < -0.04 {
            continue;
        }
        let center = pose.head_at + pose.axis * 0.011;
        if let Some(dist) =
            ray_obb(origin, dir, center, pose.turn, Vec3::new(0.030, 0.030, 0.034), 0.014, max_dist)
            && best.is_none_or(|(_, bd)| dist < bd)
        {
            best = Some((pose.index, dist));
        }
    }
    best
}

/// Total optical tube assembly mass in kg (bare tube + any fitted diagonal, finder/red-dot,
/// Barlow, eyepiece/CMOS camera, Bahtinov mask, and threaded eyepiece filters).
pub fn tube_total_mass_kg(world: &World, tube: Entity) -> f32 {
    let base = world.get::<GearItem>(tube).map_or(eq_sim::LARKSPUR_MASS_KG, |g| spec(g.kind).mass_kg);
    let mut acc = 0.0_f32;
    for (child, g) in fitted_children(world, tube) {
        acc += spec(g.kind).mass_kg;
        for (_, grand) in fitted_children(world, child) {
            acc += spec(grand.kind).mass_kg;
        }
    }
    base + acc
}

pub fn eq_is_balanced(world: &World, tube: Entity) -> bool {
    let Some(item) = world.get::<GearItem>(tube) else { return false };
    if !(is_eq_tube(item.kind) && item.state == STATE_FITTED && !item.parent.is_none()) {
        return false;
    }
    let Some(parent_kind) = world.get::<GearItem>(item.parent).map(|p| p.kind) else {
        return false;
    };
    let mass_kg = tube_total_mass_kg(world, tube);
    if is_mount_overloaded(parent_kind, mass_kg) {
        return false;
    }
    if is_harmonic_mount(parent_kind) {
        return true;
    }
    if parent_kind != PART_EQ_HEAD {
        return false;
    }
    let discs = fitted_cw_discs(world, item.parent);
    if discs.is_empty() {
        return false;
    }
    let probe = EqSetup { cw_pos: eq_sim::CW_MAX_POS_M, ..EqSetup::default() };
    probe.ra_imbalance_nm_discs(mass_kg, &discs) <= eq_sim::BALANCE_TOLERANCE_NM
}

pub fn can_grab(world: &World, tube: Entity) -> bool {
    let Some(item) = world.get::<GearItem>(tube) else { return false };
    is_tube(item.kind) && item.state == STATE_FITTED && !item.parent.is_none()
}

pub fn can_observe(world: &World, tube: Entity) -> bool {
    let Some(item) = world.get::<GearItem>(tube) else { return false };
    if item.state != STATE_FITTED || item.parent.is_none() {
        return false;
    }
    if is_tube(item.kind) {
        fitted_finder(world, tube).is_some()
            || fitted_eyepiece(world, tube).is_some()
            || fitted_camera(world, tube).is_some()
    } else {
        false
    }
}

fn item_center(spot: &Spot, kind: u32) -> Vec3 {
    spot.at.narrow() + spot.turn.turn(spec(kind).middle)
}

fn player_eye(world: &World, player: Entity) -> Option<Spot> {
    Some(eyes(world.get::<Spot>(player)?, world.get::<Walker>(player)?, world.get::<Legs>(player)?))
}

/// Ray vs oriented bounding box intersection up to `max_dist`, returning entry distance `t`.
pub fn ray_obb(
    origin: Vec3,
    dir: Vec3,
    middle: Vec3,
    turn: Quat,
    size: Vec3,
    pad: f32,
    max_dist: f32,
) -> Option<f32> {
    let inv = turn.inverse();
    let o = inv.turn(origin - middle);
    let d = inv.turn(dir);
    let half = size * 0.5 + Vec3::new(pad, pad, pad);
    let mut tmin = 0.0_f32;
    let mut tmax = max_dist;
    for axis in 0..3 {
        let (oa, da, ha) = (o.to_array()[axis], d.to_array()[axis], half.to_array()[axis]);
        if da.abs() < 1e-6 {
            if oa.abs() > ha {
                return None;
            }
        } else {
            let mut t1 = (-ha - oa) / da;
            let mut t2 = (ha - oa) / da;
            if t1 > t2 {
                std::mem::swap(&mut t1, &mut t2);
            }
            tmin = tmin.max(t1);
            tmax = tmax.min(t2);
            if tmin > tmax {
                return None;
            }
        }
    }
    let hit_t = (tmax > 0.0 && tmin <= max_dist).then_some(tmin.max(0.0))?;
    let horiz = (dir * hit_t).along_plane(Vec3::Y).length();
    (horiz <= MAX_HORIZ_REACH).then_some(hit_t)
}

/// Ray vs oriented bounding box intersection constrained by realistic arm's reach (`within_arm_reach`).
fn ray_obb_reach(
    origin: Vec3,
    dir: Vec3,
    middle: Vec3,
    turn: Quat,
    size: Vec3,
    pad: f32,
    max_reach: f32,
) -> Option<f32> {
    let inv = turn.inverse();
    let o = inv.turn(origin - middle);
    let d = inv.turn(dir);
    let half = size * 0.5 + Vec3::new(pad, pad, pad);
    let max_ray = max_reach + 0.75;
    let mut tmin = 0.0_f32;
    let mut tmax = max_ray;
    for axis in 0..3 {
        let (oa, da, ha) = (o.to_array()[axis], d.to_array()[axis], half.to_array()[axis]);
        if da.abs() < 1e-6 {
            if oa.abs() > ha {
                return None;
            }
        } else {
            let mut t1 = (-ha - oa) / da;
            let mut t2 = (ha - oa) / da;
            if t1 > t2 {
                std::mem::swap(&mut t1, &mut t2);
            }
            tmin = tmin.max(t1);
            tmax = tmax.min(t2);
            if tmin > tmax {
                return None;
            }
        }
    }
    let hit_t = (tmax > 0.0 && tmin <= max_ray).then_some(tmin.max(0.0))?;
    let hit_point = origin + dir * hit_t;
    within_arm_reach(origin, hit_point, max_reach).then_some(hit_t)
}

fn ray_clear(world: &World, eye: &Spot, dist: f32, player: Entity) -> bool {
    let Some(space) = world.derived_before::<Space>() else { return true };
    let clear = (dist - 0.04).max(0.0);
    clear < 1e-4
        || space
            .ray(
                world,
                eye,
                eye.turn.forward() * clear,
                What::layers(layer::SOLID).without(LAYER_GEAR).but(player),
            )
            .is_none()
}

fn gear_pad(kind: u32) -> f32 {
    if is_eyepiece(kind)
        || kind == PART_BARLOW_2X
        || is_filter(kind)
        || kind == PART_STAR_DIAGONAL
        || kind == PART_CMOS_CAMERA
    {
        0.020
    } else if kind == PART_HAND_PAD || kind == PART_RED_DOT {
        0.030
    } else if spec(kind).two_handed {
        0.025
    } else {
        0.035
    }
}

fn is_small_accessory(kind: u32) -> bool {
    matches!(
        kind,
        PART_FINDER_850
            | PART_RED_DOT
            | PART_EYEPIECE_32
            | PART_EYEPIECE_9
            | PART_EYEPIECE_40
            | PART_EYEPIECE_20
            | PART_EYEPIECE_13
            | PART_EYEPIECE_6
            | PART_STAR_DIAGONAL
            | PART_CMOS_CAMERA
            | PART_BARLOW_2X
            | PART_BAHTINOV
            | PART_CW5
            | PART_CW5_2
            | PART_CW25
            | PART_CW15
            | PART_FILTER_MOON
            | PART_FILTER_UHC
            | PART_HAND_PAD
    )
}

fn can_fit_onto(world: &World, held_kind: u32, entity: Entity, spot: &Spot, parent: &GearItem) -> bool {
    match held_kind {
        PART_BIG_TUB_8 => {
            parent.kind == PART_DOB_BASE
                && (parent.state == STATE_FITTED || (parent.state == STATE_LOOSE && spot.turn.up().y >= 0.85))
                && !has_child_of_kind(world, entity, PART_BIG_TUB_8)
        }
        PART_FINDER_850 | PART_RED_DOT => {
            is_tube(parent.kind) && parent.state == STATE_FITTED && fitted_finder(world, entity).is_none()
        }
        k if is_eyepiece(k) => {
            is_tube(parent.kind)
                && parent.state == STATE_FITTED
                && fitted_eyepiece(world, entity).is_none()
                && fitted_camera(world, entity).is_none()
        }
        PART_CMOS_CAMERA => {
            is_tube(parent.kind)
                && fitted_diagonal(world, entity).is_none()
                && parent.state == STATE_FITTED
                && fitted_eyepiece(world, entity).is_none()
                && fitted_camera(world, entity).is_none()
        }
        PART_STAR_DIAGONAL => {
            accepts_star_diagonal(parent.kind)
                && parent.state == STATE_FITTED
                && fitted_diagonal(world, entity).is_none()
                && fitted_camera(world, entity).is_none()
        }
        PART_BARLOW_2X => {
            is_tube(parent.kind) && parent.state == STATE_FITTED && fitted_barlow(world, entity).is_none()
        }
        PART_BAHTINOV => {
            accepts_bahtinov(parent.kind)
                && parent.state == STATE_FITTED
                && !cap_on(parent)
                && fitted_bahtinov(world, entity).is_none()
        }
        PART_EQ_HEAD | PART_HARMONIC_HEAD | PART_ALTAZ_HEAD => {
            parent.kind == PART_TRIPOD
                && (parent.state == STATE_FITTED || (parent.state == STATE_LOOSE && spot.turn.up().y >= 0.85))
                && fitted_equatorial_head(world, entity).is_none()
                && fitted_altaz_head(world, entity).is_none()
        }
        k if is_counterweight(k) => {
            parent.kind == PART_EQ_HEAD
                && parent.state == STATE_FITTED
                && !has_child_of_kind(world, entity, k)
                && (fitted_cw_count(world, entity) as usize) < eq_sim::MAX_CW_STACK
        }
        k if is_eq_tube(k) => {
            (is_equatorial_mount(parent.kind)
                && parent.state == STATE_FITTED
                && fitted_eq_tube(world, entity).is_none())
                || (is_altaz_tube(k)
                    && parent.kind == PART_ALTAZ_HEAD
                    && parent.state == STATE_FITTED
                    && fitted_altaz_tube(world, entity).is_none())
        }
        PART_FILTER_MOON | PART_FILTER_UHC => {
            is_eyepiece(parent.kind)
                && parent.state != STATE_CARRIED
                && fitted_filter(world, entity).is_none()
        }
        PART_HAND_PAD => {
            let tripod = if is_equatorial_mount(parent.kind)
                && parent.state == STATE_FITTED
                && !parent.parent.is_none()
            {
                Some(parent.parent)
            } else if parent.kind == PART_TRIPOD
                && parent.state == STATE_FITTED
                && fitted_equatorial_head(world, entity).is_some()
            {
                Some(entity)
            } else {
                None
            };
            tripod.is_some_and(|t| fitted_hand_pad(world, t).is_none())
        }
        _ => false,
    }
}

/// Minimum air gap between the player's horizontal `Walker` capsule and a dropped/placed
/// gear collider so enabling `layer::SOLID` never shoves the player backward or upward.
const PLAYER_DROP_CLEARANCE_M: f32 = 0.08;

/// Minimum 3D clearance between a dropped gear item's collider and any other physical
/// `GearItem` in the world so `Q` never releases equipment overlapping a mount, tripod,
/// or loose/home gear part.
const EQUIPMENT_DROP_CLEARANCE_M: f32 = 0.04;

/// True if `entity` is attached (directly or through nested accessories such as
/// filter -> eyepiece -> tube) to `ancestor`.
fn is_gear_descendant(world: &World, mut entity: Entity, ancestor: Entity) -> bool {
    for _ in 0..4 {
        let Some(gear) = world.get::<GearItem>(entity) else { return false };
        if gear.parent == ancestor {
            return true;
        }
        if gear.parent.is_none() {
            return false;
        }
        entity = gear.parent;
    }
    false
}

/// True if `entity` or any ancestor it is fitted onto is currently carried.
fn is_gear_carried(world: &World, mut entity: Entity) -> bool {
    for _ in 0..4 {
        let Some(gear) = world.get::<GearItem>(entity) else { return false };
        if gear.state == STATE_CARRIED {
            return true;
        }
        if gear.state != STATE_FITTED || gear.parent.is_none() {
            return false;
        }
        entity = gear.parent;
    }
    false
}

/// Deterministic 3D collider overlap test against every other physical `GearItem` in `place`,
/// ignoring `item` itself, descendants attached to `item`, and any carried equipment.
fn overlaps_other_gear(
    world: &World,
    item: Entity,
    part: &PartSpec,
    release_pos: Vec3,
    turn: Quat,
    place: Entity,
) -> bool {
    let candidate =
        Placed { form: Form::of(&collider_for(part, true)), at: release_pos + turn.turn(part.middle), turn };
    for (other_e, other_spot, other_gear) in all_gear(world) {
        if other_e == item
            || other_spot.place != place
            || other_gear.state == STATE_CARRIED
            || is_gear_descendant(world, other_e, item)
            || is_gear_carried(world, other_e)
        {
            continue;
        }
        let other_part = spec(other_gear.kind);
        let other = Placed {
            form: Form::of(&collider_for(other_part, true)),
            at: other_spot.at.narrow() + other_spot.turn.turn(other_part.middle),
            turn: other_spot.turn,
        };
        if gap(&candidate, &other).distance < EQUIPMENT_DROP_CLEARANCE_M {
            return true;
        }
    }
    false
}

/// Compute `(back_extent, front_extent)` of `part`'s collider relative to `Spot.at` along
/// horizontal unit vector `dir` (pointing away from the player).
/// `back_extent` is how far the collider reaches back toward the player (`>= half_extent`),
/// and `front_extent` is how far it reaches forward away from the player (`>= half_extent`).
fn item_extents_along(part: &PartSpec, turn: Quat, dir: Vec3) -> (f32, f32) {
    let d = dir.along_plane(Vec3::Y).direction_or(-Vec3::Z);
    let half = if part.form == form::CYLINDER {
        part.size.x.max(part.size.z) * 0.5
    } else {
        (part.size.x * 0.5) * turn.right().dot(d).abs()
            + (part.size.y * 0.5) * turn.up().dot(d).abs()
            + (part.size.z * 0.5) * turn.forward().dot(d).abs()
    };
    let mid_along = turn.turn(part.middle).dot(d);
    let back = half + (-mid_along).max(0.0);
    let front = half + mid_along.max(0.0);
    (back, front)
}

fn player_capsule_radius(world: &World, player: Entity) -> f32 {
    world.get::<Legs>(player).map_or(0.35, |l| l.radius)
}

fn find_surface_placement(world: &World, eye: &Spot, player: Entity, kind: u32) -> Option<(Vec3, f32)> {
    let space = world.derived_before::<Space>()?;
    let origin = eye.at.narrow();
    let player_xz = world.get::<Spot>(player).map_or(origin, |s| s.at.narrow());
    let ray = eye.turn.forward();
    let reach = place_reach(kind);
    let probe_len = reach + 0.75;
    let ray_what = What::layers(layer::SOLID).without(LAYER_GEAR).but(player);
    let hit = space.ray(world, eye, ray * probe_len, ray_what)?;
    if hit.normal.y < 0.85 {
        return None;
    }
    let mut at = origin + ray * (probe_len * hit.part);
    if !within_arm_reach(origin, at, reach) {
        return None;
    }
    let part = spec(kind);
    let flat = ray.along_plane(Vec3::Y).direction_or(-Vec3::Z);
    let yaw = atan2(-flat.x, -flat.z);
    let turn = Quat::around(Vec3::Y, yaw);
    let delta_xz = (at - player_xz).along_plane(Vec3::Y);
    let horiz = delta_xz.length();
    if horiz < 0.15 {
        return None;
    }
    let dir = delta_xz.direction_or(flat);
    let (back_extent, front_extent) = item_extents_along(part, turn, dir);
    let min_dist = player_capsule_radius(world, player) + back_extent + PLAYER_DROP_CLEARANCE_M;
    if horiz < min_dist {
        let mut safe_dist = min_dist;
        for y_off in [0.0_f32, -0.55] {
            let probe_spot = Spot { at: (origin + Vec3::Y * y_off).wide(), ..*eye };
            let wall_probe = min_dist + front_extent + 0.04;
            if let Some(wall) = space.ray(world, &probe_spot, dir * wall_probe, ray_what) {
                let wall_safe = wall_probe * wall.part - front_extent - 0.04;
                safe_dist = safe_dist.min(wall_safe);
            }
        }
        if safe_dist < min_dist - 0.01 {
            return None;
        }
        let nx = player_xz.x + dir.x * safe_dist;
        let nz = player_xz.z + dir.z * safe_dist;
        let probe_start_y = origin.y - 0.10;
        let down_spot = Spot { at: Vec3::new(nx, probe_start_y, nz).wide(), ..*eye };
        let down_hit = space.ray(world, &down_spot, -Vec3::Y * 3.0, ray_what)?;
        if down_hit.normal.y < 0.85 {
            return None;
        }
        at = Vec3::new(nx, probe_start_y - 3.0 * down_hit.part, nz);
        if !within_arm_reach(origin, at, reach) {
            return None;
        }
    }
    if is_ground_mount(kind) {
        if !(-0.05..=0.55).contains(&at.y) {
            return None;
        }
    } else if !(-0.05..=1.85).contains(&at.y) {
        return None;
    }
    let check_h = (part.size.y * 0.80).max(0.006);
    let check_spot =
        Spot { at: Vec3::new(at.x, at.y + 0.015 + check_h * 0.5, at.z).wide(), turn, place: eye.place };
    let clearance = Form::of(&Collider {
        size: Vec3::new((part.size.x * 0.90).max(0.01), check_h, (part.size.z * 0.90).max(0.01)),
        form: part.form,
        ..Collider::default()
    });
    let held = carried_item(world, player);
    let clear_what = match held {
        Some(e) => What::layers(layer::SOLID | layer::BODY).but(e),
        None => What::layers(layer::SOLID | layer::BODY),
    };
    if !space.touching(world, clearance, &check_spot, 0.0, clear_what).is_empty() {
        return None;
    }
    Some((at, yaw))
}

/// The camera needs the straight-through port. Aim at either the tube
/// or the occupied socket to show which part needs to come off first.
pub fn visual_back_blocker(world: &World, player: Entity, eye: Spot) -> Option<u32> {
    let held = world.get::<GearItem>(carried_item(world, player)?)?.kind;
    let other = match held {
        PART_CMOS_CAMERA => PART_STAR_DIAGONAL,
        PART_STAR_DIAGONAL => PART_CMOS_CAMERA,
        _ => return None,
    };
    let accessory = find_kind(world, other)?;
    let item = world.get::<GearItem>(accessory)?;
    let tube = world.get::<GearItem>(item.parent)?;
    if item.state != STATE_FITTED || tube.state != STATE_FITTED || !accepts_star_diagonal(tube.kind) {
        return None;
    }
    for (entity, kind) in [(item.parent, tube.kind), (accessory, other)] {
        let spot = world.get::<Spot>(entity)?;
        if let Some(d) = ray_obb_reach(
            eye.at.narrow(),
            eye.turn.forward(),
            item_center(spot, kind),
            spot.turn,
            spec(kind).size,
            0.04,
            place_reach(held),
        ) && ray_clear(world, &eye, d, player)
        {
            return Some(other);
        }
    }
    None
}

/// Compute primary (`E`), secondary disassemble (`X`), and drop (`Q`) options for `player`
/// from an explicit `eye` pose (`scene.eye` on client, `eyes(...)` on server), along with the
/// exact ray hit distance to the targeted gear item if any.
pub fn inspect_actions_from_eye(world: &World, player: Entity, eye: Spot) -> (ActionSet, Option<f32>) {
    let origin = eye.at.narrow();
    let ray = eye.turn.forward();
    let gear = all_gear(world);

    if let Some(held) = carried_item(world, player) {
        let Some(held_item) = world.get::<GearItem>(held).copied() else {
            return (ActionSet::default(), None);
        };
        let held_spec = spec(held_item.kind);
        let reach = place_reach(held_item.kind);
        let drop = Some(ItemAction::Drop(held));

        // 1. Fit onto a compatible mount/focuser/shoe within tight arm's reach.
        let mut best_fit: Option<(f32, f32, bool, Entity)> = None;
        for (entity, spot, item) in &gear {
            if *entity == held || !can_fit_onto(world, held_item.kind, *entity, spot, item) {
                continue;
            }
            let center = item_center(spot, item.kind);
            if let Some(along) =
                ray_obb_reach(origin, ray, center, spot.turn, spec(item.kind).size, 0.04, reach)
                && ray_clear(world, &eye, along, player)
                && best_fit.is_none_or(|(best_t, _, _, _)| along < best_t)
            {
                let delta = center - origin;
                let perp = (delta - ray * delta.dot(ray)).length();
                best_fit = Some((along, perp, item.state == STATE_FITTED, *entity));
            }
            if held_item.kind == PART_BAHTINOV && accepts_bahtinov(item.kind) {
                let mouth = front_aperture_for(spot, item.kind);
                if let Some(along) =
                    ray_obb_reach(origin, ray, mouth, spot.turn, Vec3::new(0.26, 0.26, 0.06), 0.04, reach)
                    && ray_clear(world, &eye, along, player)
                    && best_fit.is_none_or(|(best_t, _, _, _)| along < best_t)
                {
                    let delta = mouth - origin;
                    let perp = (delta - ray * delta.dot(ray)).length();
                    best_fit = Some((along, perp, item.state == STATE_FITTED, *entity));
                }
            }
        }

        // 2. Return to the item's own pre-designated shed home slot within tight arm's reach.
        let (home_at, home_turn) = home(world, held, held_spec);
        let home_center = home_at + home_turn.turn(held_spec.middle);
        let home_hit = ray_obb_reach(origin, ray, home_center, home_turn, held_spec.size, 0.05, reach)
            .filter(|&along| ray_clear(world, &eye, along, player))
            .map(|along| {
                let delta = home_center - origin;
                let perp = (delta - ray * delta.dot(ray)).length();
                (along, perp)
            });

        match (best_fit, home_hit) {
            // Fitted parents (telescope mount/tube) always take priority; if both a shed-home
            // neighbor (e.g. eyepiece in its foam well) and the carried item's own home well
            // intersect the aim ray, pick whichever center is closer to the crosshair ray.
            (Some((along, fit_perp, is_fitted, parent)), Some((home_along, home_perp))) => {
                if !is_fitted && home_perp < fit_perp {
                    return (
                        ActionSet { primary: Some(ItemAction::PutHome(held)), secondary: None, drop },
                        Some(home_along),
                    );
                }
                return (
                    ActionSet {
                        primary: Some(ItemAction::Fit { item: held, parent }),
                        secondary: None,
                        drop,
                    },
                    Some(along),
                );
            }
            (Some((along, _, _, parent)), None) => {
                return (
                    ActionSet {
                        primary: Some(ItemAction::Fit { item: held, parent }),
                        secondary: None,
                        drop,
                    },
                    Some(along),
                );
            }
            (None, Some((home_along, _))) => {
                return (
                    ActionSet { primary: Some(ItemAction::PutHome(held)), secondary: None, drop },
                    Some(home_along),
                );
            }
            (None, None) => {}
        }

        // Don't interpret a blocked installation as a request to put
        // the camera on the ground behind the tube.
        if matches!(held_item.kind, PART_CMOS_CAMERA | PART_STAR_DIAGONAL)
            && visual_back_blocker(world, player, eye).is_some()
        {
            return (ActionSet { primary: None, secondary: None, drop }, None);
        }

        // 3. Set down cleanly on ANY aimed flat horizontal surface within tight arm's reach.
        if let Some((at, yaw)) = find_surface_placement(world, &eye, player, held_item.kind) {
            let along = (at - origin).length();
            let action = if is_ground_mount(held_item.kind) {
                ItemAction::PlaceBase { item: held, at, yaw }
            } else {
                ItemAction::PlaceSurface { item: held, at, yaw }
            };
            return (ActionSet { primary: Some(action), secondary: None, drop }, Some(along));
        }
        return (ActionSet { primary: None, secondary: None, drop }, None);
    }

    #[derive(Clone, Copy)]
    enum Pick {
        Item(Entity, GearItem),
        Cap(Entity),
        EqRoughNorth(Entity),
        EqLatitude(Entity),
        EqPolarScope(Entity),
    }

    let mut best: Option<(f32, f32, bool, Pick)> = None;
    let consider =
        |best: &mut Option<(f32, f32, bool, Pick)>, along: f32, perp: f32, fine: bool, pick: Pick| {
            let wins = match *best {
                None => true,
                Some((bt, bp, bfine, _)) => {
                    if fine && !bfine && along <= bt + 0.42 {
                        true
                    } else if !fine && bfine && bt <= along + 0.42 {
                        false
                    } else if fine && bfine && (along - bt).abs() <= 0.10 {
                        perp < bp
                    } else {
                        along < bt
                    }
                }
            };
            if wins {
                *best = Some((along, perp, fine, pick));
            }
        };

    for (entity, spot, item) in &gear {
        if item.state == STATE_CARRIED {
            continue;
        }
        let center = item_center(spot, item.kind);
        let pad = gear_pad(item.kind);
        let reach = pickup_reach(item.kind);
        if let Some(along) = ray_obb_reach(origin, ray, center, spot.turn, spec(item.kind).size, pad, reach)
            && ray_clear(world, &eye, along, player)
        {
            let delta = center - origin;
            let perp = (delta - ray * delta.dot(ray)).length();
            consider(&mut best, along, perp, is_small_accessory(item.kind), Pick::Item(*entity, *item));
        }
        if is_equatorial_mount(item.kind)
            && item.state == STATE_FITTED
            && let Some((live_kind, rig)) = live_equatorial_rig_pose(world)
            && live_kind == item.kind
        {
            let az_pos = if is_harmonic_mount(item.kind) {
                harmonic_azimuth_base_at(&rig, HARMONIC_DEFAULT_DIMS)
            } else {
                eq_azimuth_base_at(&rig)
            };
            if let Some(along) = ray_obb_reach(
                origin,
                ray,
                az_pos,
                rig.head_turn,
                Vec3::new(0.175, 0.078, 0.175),
                0.015,
                PICKUP_REACH_LARGE,
            ) && ray_clear(world, &eye, along, player)
            {
                let delta = az_pos - origin;
                let perp = (delta - ray * delta.dot(ray)).length();
                consider(&mut best, along, perp, true, Pick::EqRoughNorth(*entity));
            }
            for side in [-1.0_f32, 1.0_f32] {
                let dial_pos = if is_harmonic_mount(item.kind) {
                    harmonic_latitude_dial_at(&rig, side, HARMONIC_DEFAULT_DIMS)
                } else {
                    eq_latitude_dial_at(&rig, side)
                };
                let side_n = rig.head_turn.turn(Vec3::X * side);
                if (origin - dial_pos).dot(side_n) > 0.0
                    && let Some(along) = ray_obb_reach(
                        origin,
                        ray,
                        dial_pos,
                        rig.head_turn,
                        Vec3::new(0.032, 0.072, 0.072),
                        0.015,
                        PICKUP_REACH_LARGE,
                    )
                    && ray_clear(world, &eye, along, player)
                {
                    let delta = dial_pos - origin;
                    let perp = (delta - ray * delta.dot(ray)).length();
                    consider(&mut best, along, perp, true, Pick::EqLatitude(*entity));
                }
            }
            let bore_pos = if is_harmonic_mount(item.kind) {
                harmonic_polar_bore_at(&rig, HARMONIC_DEFAULT_DIMS)
            } else {
                eq_polar_bore_at(&rig)
            };
            let bore_turn = (rig.cradle_turn * eq_park_turn()).normalized();
            if let Some(along) = ray_obb_reach(
                origin,
                ray,
                bore_pos,
                bore_turn,
                Vec3::new(0.074, 0.074, 0.084),
                0.018,
                PICKUP_REACH_LARGE,
            ) && ray_clear(world, &eye, along, player)
            {
                let delta = bore_pos - origin;
                let perp = (delta - ray * delta.dot(ray)).length();
                consider(&mut best, along, perp, true, Pick::EqPolarScope(*entity));
            }
        }
        if item.kind == PART_BIG_TUB_8 && fitted_bahtinov(world, *entity).is_none() {
            let cap_pos = front_aperture(spot);
            if let Some(along) = ray_obb_reach(
                origin,
                ray,
                cap_pos,
                spot.turn,
                Vec3::new(0.256, 0.256, 0.048),
                0.025,
                PICKUP_REACH_LARGE,
            ) && ray_clear(world, &eye, along, player)
            {
                let delta = cap_pos - origin;
                let perp = (delta - ray * delta.dot(ray)).length();
                consider(&mut best, along, perp, true, Pick::Cap(*entity));
            }
        }
    }
    let Some((along, _, _, pick)) = best else { return (ActionSet::default(), None) };

    let Pick::Item(entity, item) = pick else {
        let eq_sec = |e: Entity| fitted_children(world, e).is_empty().then_some(ItemAction::Remove(e));
        return match pick {
            Pick::Cap(tube) => (
                ActionSet { primary: Some(ItemAction::ToggleCap(tube)), secondary: None, drop: None },
                Some(along),
            ),
            Pick::EqRoughNorth(head) => (
                ActionSet {
                    primary: Some(ItemAction::RoughNorth(head)),
                    secondary: eq_sec(head),
                    drop: None,
                },
                Some(along),
            ),
            Pick::EqLatitude(head) => (
                ActionSet {
                    primary: Some(ItemAction::SetLatitude(head)),
                    secondary: eq_sec(head),
                    drop: None,
                },
                Some(along),
            ),
            Pick::EqPolarScope(head) => (
                ActionSet {
                    primary: Some(ItemAction::PolarAlign(head)),
                    secondary: eq_sec(head),
                    drop: None,
                },
                Some(along),
            ),
            Pick::Item(_, _) => unreachable!(),
        };
    };

    let set = match item.state {
        STATE_HOME | STATE_LOOSE => {
            let secondary = if is_eyepiece(item.kind) {
                fitted_filter(world, entity).map(ItemAction::Remove)
            } else {
                None
            };
            ActionSet { primary: Some(ItemAction::PickUp(entity)), secondary, drop: None }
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
                        Some(tube) => (can_grab(world, tube).then_some(ItemAction::GrabTube(tube)), None),
                        None => (Some(ItemAction::PickUp(entity)), Some(ItemAction::Remove(entity))),
                    }
                }
                PART_TRIPOD => (
                    Some(ItemAction::LevelTripod(entity)),
                    (fitted_equatorial_head(world, entity).is_none()
                        && fitted_altaz_head(world, entity).is_none()
                        && fitted_hand_pad(world, entity).is_none())
                    .then_some(ItemAction::Remove(entity)),
                ),
                PART_ALTAZ_HEAD => {
                    let tube = fitted_altaz_tube(world, entity);
                    match tube {
                        Some(tube) => (can_grab(world, tube).then_some(ItemAction::GrabTube(tube)), None),
                        None => (Some(ItemAction::PickUp(entity)), Some(ItemAction::Remove(entity))),
                    }
                }
                PART_EQ_HEAD | PART_HARMONIC_HEAD => {
                    let primary = match eq_setup(world) {
                        Some(eq) if eq.polar_az_err_deg.abs() > eq_sim::POLAR_BOLT_AZ_LIMIT_DEG => {
                            ItemAction::RoughNorth(entity)
                        }
                        Some(eq) if (eq.latitude_deg() - eq_sim::SITE_LAT_DEG).abs() > 3.0 => {
                            ItemAction::SetLatitude(entity)
                        }
                        _ => ItemAction::PolarAlign(entity),
                    };
                    (
                        Some(primary),
                        fitted_children(world, entity).is_empty().then_some(ItemAction::Remove(entity)),
                    )
                }
                k if is_counterweight(k) => {
                    (Some(ItemAction::BalanceEq(entity)), Some(ItemAction::Remove(entity)))
                }
                PART_BIG_TUB_8 | PART_LARKSPUR_80 | PART_BURROW_127 | PART_MERIDIAN_8 => (
                    can_grab(world, entity).then_some(ItemAction::GrabTube(entity)),
                    Some(ItemAction::Remove(entity)),
                ),
                PART_FINDER_850 | PART_RED_DOT => (
                    (!item.parent.is_none() && can_observe(world, item.parent))
                        .then_some(ItemAction::Observe(item.parent)),
                    Some(ItemAction::Remove(entity)),
                ),
                k if is_eyepiece(k) => (
                    (!item.parent.is_none() && can_observe(world, item.parent))
                        .then_some(ItemAction::Observe(item.parent)),
                    fitted_filter(world, entity).map(ItemAction::Remove).or(Some(ItemAction::Remove(entity))),
                ),
                PART_CMOS_CAMERA => (
                    (!item.parent.is_none() && can_observe(world, item.parent))
                        .then_some(ItemAction::Observe(item.parent)),
                    Some(ItemAction::Remove(entity)),
                ),
                PART_STAR_DIAGONAL => {
                    let primary = if !item.parent.is_none() {
                        if can_observe(world, item.parent) {
                            Some(ItemAction::Observe(item.parent))
                        } else if can_grab(world, item.parent) {
                            Some(ItemAction::GrabTube(item.parent))
                        } else {
                            None
                        }
                    } else {
                        None
                    };
                    (primary, Some(ItemAction::Remove(entity)))
                }
                PART_FILTER_MOON | PART_FILTER_UHC => {
                    let primary = world.get::<GearItem>(item.parent).and_then(|ep| {
                        if ep.state == STATE_FITTED && !ep.parent.is_none() && can_observe(world, ep.parent) {
                            Some(ItemAction::Observe(ep.parent))
                        } else if ep.state == STATE_HOME || ep.state == STATE_LOOSE {
                            Some(ItemAction::PickUp(item.parent))
                        } else {
                            None
                        }
                    });
                    (primary, Some(ItemAction::Remove(entity)))
                }
                PART_HAND_PAD => (Some(ItemAction::SlewGoto(entity)), Some(ItemAction::Remove(entity))),
                PART_BARLOW_2X => {
                    let primary = if !item.parent.is_none() {
                        if fitted_eyepiece(world, item.parent).is_some() && can_observe(world, item.parent) {
                            Some(ItemAction::Observe(item.parent))
                        } else if can_grab(world, item.parent) {
                            Some(ItemAction::GrabTube(item.parent))
                        } else {
                            None
                        }
                    } else {
                        None
                    };
                    (primary, Some(ItemAction::Remove(entity)))
                }
                PART_BAHTINOV => (
                    (!item.parent.is_none() && can_grab(world, item.parent))
                        .then_some(ItemAction::GrabTube(item.parent)),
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

/// Compute primary (`E`), secondary disassemble (`X`), and drop (`Q`) options for `player`,
/// along with the distance along the player's aim ray to the targeted gear item if any.
pub fn inspect_actions_with_distance(world: &World, player: Entity) -> (ActionSet, Option<f32>) {
    let Some(eye) = player_eye(world, player) else { return (ActionSet::default(), None) };
    inspect_actions_from_eye(world, player, eye)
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
    let (at, turn) = home(world, entity, part);
    world.insert(entity, Spot { at: at.wide(), turn, place });
    world.insert(entity, collider_for(part, true));
    make_kinematic(world, entity);
}

/// Park every physical gear entity back at its exact shed home, restoring default focus,
/// front dust cap (`CAP_ON` on `PART_BIG_TUB_8`), zeroed pointing angles, and `EqSetup::on_patio()`.
pub fn reset_all_gear(world: &mut World) {
    for (entity, spot, mut gear) in all_gear(world) {
        let part = spec(gear.kind);
        if is_tube(gear.kind) {
            world.insert(entity, TubeCondition::default());
        }
        gear.focus_mm = part.best_focus_mm;
        gear.spare = if gear.kind == PART_BIG_TUB_8 { CAP_ON } else { 0 };
        gear.az = 0.0;
        gear.alt = 0.0;
        park_home(world, entity, spot.place, gear);
        if gear.kind == PART_TRIPOD {
            world.insert(entity, EqSetup::on_patio());
        }
    }
    if let Some(opt_e) = rig_optics_entity(world) {
        world.insert(opt_e, RigOptics::default());
    }
    if let Some(fast_e) = rig_fasteners_entity(world) {
        world.insert(fast_e, RigFasteners::default());
    }
    if let Some(pad_e) = goto_pad_entity(world) {
        world.insert(pad_e, GotoPad::default());
    }
    sync_fitted_transforms(world);
}

pub fn pick_up(world: &mut World, player: Entity, item: Entity) -> bool {
    if carried_item(world, player).is_some() {
        return false;
    }
    let Some(mut gear) = world.get::<GearItem>(item).copied() else { return false };
    let blocked_by_children = gear.state == STATE_FITTED
        && match gear.kind {
            PART_DOB_BASE => has_child_of_kind(world, item, PART_BIG_TUB_8),
            PART_TRIPOD => {
                has_child_of_kind(world, item, PART_EQ_HEAD)
                    || has_child_of_kind(world, item, PART_HARMONIC_HEAD)
                    || has_child_of_kind(world, item, PART_ALTAZ_HEAD)
                    || has_child_of_kind(world, item, PART_HAND_PAD)
            }
            PART_EQ_HEAD | PART_HARMONIC_HEAD | PART_ALTAZ_HEAD => !fitted_children(world, item).is_empty(),
            _ => false,
        };
    let blocked_by_bolts = gear.state == STATE_FITTED
        && ((is_equatorial_mount(gear.kind)
            && rig_fasteners(world).is_some_and(|f| !f.can_remove_eq_head()))
            || (gear.kind == PART_ALTAZ_HEAD
                && rig_fasteners(world).is_some_and(|f| !f.can_remove_altaz_head())));
    if gear.state == STATE_CARRIED || blocked_by_children || blocked_by_bolts {
        return false;
    }
    if let Some(mut condition) = world.get_mut::<TubeCondition>(item) {
        condition.laser = 0;
    }
    let was_fitted_eq_tube = is_eq_tube(gear.kind)
        && gear.state == STATE_FITTED
        && world.get::<GearItem>(gear.parent).is_some_and(|p| is_equatorial_mount(p.kind));
    let was_fitted_filter_parent = (is_filter(gear.kind) && gear.state == STATE_FITTED)
        .then(|| world.get::<GearItem>(gear.parent).map(|p| p.kind))
        .flatten();
    let was_fitted_hand_pad = gear.kind == PART_HAND_PAD && gear.state == STATE_FITTED;
    gear.state = STATE_CARRIED;
    gear.holder = player;
    gear.parent = Entity::NONE;
    world.insert(item, gear);
    world.insert(item, collider_for(spec(gear.kind), false));
    make_kinematic(world, item);
    if was_fitted_eq_tube
        && let Some(eq_e) = eq_setup_entity(world)
        && let Some(mut eq) = world.get_mut::<EqSetup>(eq_e)
    {
        eq.set_saddle_locked(false);
        eq.ra_vel_rad_s = 0.0;
        eq.dec_vel_rad_s = 0.0;
    }
    if let Some(ep_kind) = was_fitted_filter_parent
        && let Some(opt_e) = rig_optics_entity(world)
        && let Some(mut optics) = world.get_mut::<RigOptics>(opt_e)
    {
        optics.set_filter(ep_kind, optics_sim::FILTER_NONE);
    }
    if was_fitted_hand_pad {
        if let Some(opt_e) = rig_optics_entity(world)
            && let Some(mut optics) = world.get_mut::<RigOptics>(opt_e)
        {
            optics.plug_goto(false);
        }
        if let Some(pad_e) = goto_pad_entity(world)
            && let Some(mut pad) = world.get_mut::<GotoPad>(pad_e)
        {
            pad.plug(false);
        }
    }
    if let Some(spot) = carry_spot(world, player, gear.kind) {
        world.insert(item, spot);
    }
    sync_fitted_transforms(world);
    true
}

pub fn toggle_cap(world: &mut World, tube: Entity) -> bool {
    let Some(mut gear) = world.get::<GearItem>(tube).copied() else { return false };
    if gear.kind != PART_BIG_TUB_8 || gear.state == STATE_CARRIED || fitted_bahtinov(world, tube).is_some() {
        return false;
    }
    gear.spare ^= CAP_ON;
    world.insert(tube, gear);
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
    if !is_ground_mount(gear.kind) || gear.state != STATE_CARRIED || gear.holder != player {
        return false;
    }
    let Some(place) = world.get::<Spot>(item).map(|s| s.place) else { return false };
    gear.state = STATE_FITTED;
    gear.holder = Entity::NONE;
    gear.parent = Entity::NONE;
    gear.az = (-yaw).rem_euclid(TAU);
    world.insert(item, gear);
    world.insert(item, Spot { at: at.wide(), turn: Quat::around(Vec3::Y, -gear.az), place });
    world.insert(item, collider_for(spec(gear.kind), true));
    make_kinematic(world, item);
    if gear.kind == PART_TRIPOD {
        world.insert(item, EqSetup::placed_at(at));
    }
    true
}

// Start in contact with the support. Leave the body dynamic so the
// solver still detects a missing support or a subsequent impact.
fn settle(world: &mut World, item: Entity, part: &PartSpec) {
    world.insert(item, Mass { bounce: 0., ..mass_for(part) });
    world.insert(item, Moving::default());
}

/// Deliberately sets any carried non-mount item gently upright/flat on the aimed flat surface `at`
/// with zero forward toss, zero bounce, and zero optical shock.
pub fn place_surface(world: &mut World, player: Entity, item: Entity, at: Vec3, yaw: f32) -> bool {
    let Some(mut gear) = world.get::<GearItem>(item).copied() else { return false };
    if gear.state != STATE_CARRIED || gear.holder != player {
        return false;
    }
    if is_ground_mount(gear.kind) {
        return place_base(world, player, item, at, yaw);
    }
    let Some(place) = world.get::<Spot>(item).map(|s| s.place) else { return false };
    let part = spec(gear.kind);
    let turn = Quat::around(Vec3::Y, yaw);
    let mut place_at = at;
    if let (Some(p_spot), Some(eye)) = (world.get::<Spot>(player).copied(), player_eye(world, player)) {
        let p_pos = p_spot.at.narrow();
        let flat = eye.turn.forward().along_plane(Vec3::Y).direction_or(-Vec3::Z);
        let delta = (place_at - p_pos).along_plane(Vec3::Y);
        let horiz = delta.length();
        let dir = delta.direction_or(flat);
        let (back_extent, front_extent) = item_extents_along(part, turn, dir);
        let min_dist = player_capsule_radius(world, player) + back_extent + PLAYER_DROP_CLEARANCE_M;
        if horiz < min_dist {
            let ray_what = What::layers(layer::SOLID).without(LAYER_GEAR).but(player);
            let origin = eye.at.narrow();
            let mut dist = min_dist;
            if let Some(space) = world.derived_before::<Space>() {
                for y_off in [0.0_f32, -0.55] {
                    let probe_spot = Spot { at: (origin + Vec3::Y * y_off).wide(), ..eye };
                    let probe_len = min_dist + front_extent + 0.04;
                    if let Some(hit) = space.ray(world, &probe_spot, dir * probe_len, ray_what) {
                        let safe =
                            (probe_len * hit.part - front_extent - 0.04).clamp(horiz.max(0.18), min_dist);
                        dist = dist.min(safe);
                    }
                }
                let nx = p_pos.x + dir.x * dist;
                let nz = p_pos.z + dir.z * dist;
                let probe_start_y = origin.y - 0.10;
                let down_spot = Spot { at: Vec3::new(nx, probe_start_y, nz).wide(), ..eye };
                let ny = space
                    .ray(world, &down_spot, -Vec3::Y * 3.0, ray_what)
                    .map_or(place_at.y, |hit| probe_start_y - 3.0 * hit.part);
                place_at = Vec3::new(nx, ny, nz);
            } else {
                place_at = Vec3::new(p_pos.x + dir.x * dist, place_at.y, p_pos.z + dir.z * dist);
            }
        }
    }
    let rest_at = Vec3::new(place_at.x, resting_y_on_surface(gear.kind, place_at.y), place_at.z);
    gear.state = STATE_LOOSE;
    gear.holder = Entity::NONE;
    gear.parent = Entity::NONE;
    world.insert(item, gear);
    world.insert(item, Spot { at: rest_at.wide(), turn, place });
    world.insert(item, collider_for(part, true));
    settle(world, item, part);
    sync_fitted_transforms(world);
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
    if (gear.kind == PART_BIG_TUB_8
        || gear.kind == PART_EQ_HEAD
        || gear.kind == PART_HARMONIC_HEAD
        || gear.kind == PART_ALTAZ_HEAD)
        && parent_gear.state == STATE_LOOSE
    {
        let fwd = parent_spot.turn.forward().along_plane(Vec3::Y).direction_or(-Vec3::Z);
        parent_gear.state = STATE_FITTED;
        parent_gear.parent = Entity::NONE;
        parent_gear.az = (-atan2(-fwd.x, -fwd.z)).rem_euclid(TAU);
        world.insert(parent, parent_gear);
        world.insert(parent, Spot { turn: Quat::around(Vec3::Y, -parent_gear.az), ..parent_spot });
        make_kinematic(world, parent);
        if is_equatorial_mount(gear.kind) {
            world.insert(parent, EqSetup::placed_at(parent_spot.at.narrow()));
        }
    }
    if gear.kind == PART_BIG_TUB_8 || gear.kind == PART_ALTAZ_HEAD {
        gear.az = parent_gear.az;
        if gear.kind == PART_ALTAZ_HEAD
            && let Some(fast_e) = rig_fasteners_entity(world)
            && let Some(mut fast) = world.get_mut::<RigFasteners>(fast_e)
        {
            fast.reset_for_part_mounted(PART_ALTAZ_HEAD);
        }
    } else if is_equatorial_mount(gear.kind) {
        if let Some(eq_e) = eq_setup_entity(world)
            && let Some(mut eq) = world.get_mut::<EqSetup>(eq_e)
        {
            eq.set_rough_unaligned();
            if is_harmonic_mount(gear.kind) {
                eq.lock_clutches();
            }
        }
        if let Some(opt_e) = rig_optics_entity(world)
            && let Some(mut optics) = world.get_mut::<RigOptics>(opt_e)
        {
            optics.lock_screws = 0;
            optics.clear_polar_bump();
            optics.cancel_slew();
        }
        if let Some(fast_e) = rig_fasteners_entity(world)
            && let Some(mut fast) = world.get_mut::<RigFasteners>(fast_e)
        {
            fast.reset_for_part_mounted(gear.kind);
        }
    } else if is_counterweight(gear.kind) {
        if let Some(fast_e) = rig_fasteners_entity(world)
            && let Some(mut fast) = world.get_mut::<RigFasteners>(fast_e)
        {
            fast.reset_for_part_mounted(gear.kind);
        }
    } else if is_finder(gear.kind) {
        let seed = u64::from(world.tick.max(1));
        if let Some(opt_e) = rig_optics_entity(world)
            && let Some(mut optics) = world.get_mut::<RigOptics>(opt_e)
        {
            optics.fit_finder(seed);
            let (x, y) = (optics.finder_x_rad, optics.finder_y_rad);
            if let Some(mut tube) = world.get_mut::<TubeCondition>(parent) {
                tube.finder_x = x;
                tube.finder_y = y;
            }
        }
    } else if is_eq_tube(gear.kind) && is_equatorial_mount(parent_gear.kind) {
        let seed = u64::from(world.tick.max(1));
        let loose_slip = if let Some(opt_e) = rig_optics_entity(world)
            && let Some(mut optics) = world.get_mut::<RigOptics>(opt_e)
            && !optics.are_screws_tight()
        {
            Some(optics.apply_loose_screw_slip(seed))
        } else {
            None
        };
        if let Some(fast_e) = rig_fasteners_entity(world)
            && let Some(mut fast) = world.get_mut::<RigFasteners>(fast_e)
        {
            fast.reset_for_part_mounted(PART_LARKSPUR_80);
            fast.set_immediate(FastenerId::ClutchRa, true);
            fast.set_immediate(FastenerId::ClutchDec, true);
        }
        let mut parked_az = 0.0;
        let mut parked_alt = EQ_LATITUDE;
        if let Some(eq_e) = eq_setup_entity(world)
            && let Some(mut eq) = world.get_mut::<EqSetup>(eq_e)
        {
            eq.set_saddle_locked(false);
            eq.lock_clutches();
            eq.ra_angle_rad = 0.0;
            eq.dec_angle_rad = 0.0;
            eq.ra_vel_rad_s = 0.0;
            eq.dec_vel_rad_s = 0.0;
            if let Some((d_az, d_alt)) = loose_slip {
                eq.adjust_polar_deg(d_az, d_alt);
            }
            let rig = if is_harmonic_mount(parent_gear.kind) {
                harmonic_rig_pose(Vec3::ZERO, Quat::NONE, *eq, 0.0)
            } else {
                eq_rig_pose(Vec3::ZERO, Quat::NONE, *eq, 0.0)
            };
            let (az, alt) = crate::sky::angles(rig.tube_turn.forward());
            parked_az = az;
            parked_alt = alt;
        }
        gear.az = parked_az;
        gear.alt = parked_alt;
    } else if is_altaz_tube(gear.kind) && parent_gear.kind == PART_ALTAZ_HEAD {
        gear.az = parent_gear.az;
        gear.alt = 25.0 * DEG;
        if let Some(fast_e) = rig_fasteners_entity(world)
            && let Some(mut fast) = world.get_mut::<RigFasteners>(fast_e)
        {
            fast.set_immediate(FastenerId::AltAzSaddleKnob, false);
        }
    } else if is_eyepiece(gear.kind) || gear.kind == PART_CMOS_CAMERA {
        gear.focus_mm = (best_focus_mm(gear.kind) + INITIAL_DEFOCUS_MM).clamp(FOCUS_MIN_MM, FOCUS_MAX_MM);
    } else if is_filter(gear.kind) {
        if let Some(opt_e) = rig_optics_entity(world)
            && let Some(mut optics) = world.get_mut::<RigOptics>(opt_e)
        {
            optics.set_filter(parent_gear.kind, filter_code(gear.kind));
        }
    } else if gear.kind == PART_HAND_PAD {
        if let Some(opt_e) = rig_optics_entity(world)
            && let Some(mut optics) = world.get_mut::<RigOptics>(opt_e)
        {
            optics.plug_goto(true);
        }
        if let Some(pad_e) = goto_pad_entity(world)
            && let Some(mut pad) = world.get_mut::<GotoPad>(pad_e)
        {
            pad.plug(true);
        }
    }
    let resolved_parent = if gear.kind == PART_HAND_PAD && is_equatorial_mount(parent_gear.kind) {
        parent_gear.parent
    } else {
        parent
    };
    gear.state = STATE_FITTED;
    gear.holder = Entity::NONE;
    gear.parent = resolved_parent;
    world.insert(item, gear);
    world.insert(item, collider_for(spec(gear.kind), true));
    make_kinematic(world, item);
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
    let origin = eye.at.narrow();
    let p_pos = world.get::<Spot>(player).map_or(origin, |s| s.at.narrow());
    let flat = eye.turn.forward().along_plane(Vec3::Y).direction_or(-Vec3::Z);
    let base_ahead: f32 = if is_ground_mount(gear.kind) {
        0.78
    } else if part.two_handed {
        0.75
    } else {
        0.55
    };
    let space = world.derived_before::<Space>();
    let solids = What::layers(layer::SOLID).without(LAYER_GEAR).but(player);
    let radius = player_capsule_radius(world, player) + PLAYER_DROP_CLEARANCE_M;
    let landing = |heading: f32, extra_ahead: f32, crosswise: bool| {
        let facing = Quat::around(Vec3::Y, heading);
        let dir = facing.forward();
        let turn = if crosswise { facing * Quat::around(Vec3::Y, FRAC_PI_2) } else { facing };
        let (back, front) = item_extents_along(part, turn, dir);
        let minimum = radius + back;
        let mut ahead = base_ahead.max(minimum) + extra_ahead;
        let mut surface = p_pos.y;
        if let Some(space) = &space {
            // Sweep the entire leading edge, including the low cabinet and
            // oblique corners which two rays at chest height can miss.
            let (left, right) = item_extents_along(part, turn, facing.right());
            let height = (origin.y - p_pos.y - 0.06).max(part.size.y);
            let edge = Form::of(&Collider {
                size: Vec3::new(left + right, height, 0.01),
                form: form::BOX,
                ..Collider::default()
            });
            let from = Spot {
                at: (p_pos + Vec3::Y * (0.06 + height * 0.5) + facing.right() * ((right - left) * 0.5))
                    .wide(),
                turn: facing,
                ..eye
            };
            let length = ahead + front + 0.04;
            if let Some(hit) = space.sweep(world, edge, &from, dir * length, solids) {
                ahead = length * hit.part - front - 0.04;
                if ahead < minimum {
                    return None;
                }
            }
            let above = Spot { at: (origin + dir * ahead).wide(), ..eye };
            if let Some(hit) = space.ray(world, &above, -Vec3::Y * 3., solids) {
                if hit.normal.y < 0.85 {
                    return None;
                }
                surface = origin.y - 3. * hit.part;
            }
        }
        let mut at = p_pos + dir * ahead;
        at.y = resting_y_on_surface(gear.kind, surface);
        if let Some(space) = &space {
            // Keep the 15 mm tolerance for uneven ground under wide feet. Only
            // the solids probe is raised. Gear clearance uses the planted pose.
            let centre = Spot { at: (at + turn.turn(part.middle) + Vec3::Y * 0.015).wide(), turn, ..eye };
            let shape = Form::of(&collider_for(part, true));
            if !space.touching(world, shape, &centre, 0., solids).is_empty() {
                return None;
            }
        }
        if overlaps_other_gear(world, item, part, at, turn, eye.place) {
            return None;
        }
        Some((at, turn, surface))
    };
    // Prefer straight ahead, rotating elongated items first. When solid equipment
    // or architecture occupies the primary spot, test nearby front/lateral offsets
    // at natural drop distance before stepping outward, never shrinking the player
    // capsule gap or overlapping existing gear.
    let yaw = atan2(-flat.x, -flat.z);
    let elongated = part.size.z > part.size.x * 1.25;
    let try_angle = |angle: f32, extra: f32| {
        let heading = yaw + angle * DEG;
        landing(heading, extra, false)
            .or_else(|| if elongated { landing(heading, extra, true) } else { None })
    };
    let front_angles = [0.0_f32, 22., -22., 45., -45., 68., -68., 90., -90., 115., -115.];
    let Some((release, turn, surface_y)) = [0.0_f32, 0.35, 0.65]
        .into_iter()
        .find_map(|extra| front_angles.into_iter().find_map(|angle| try_angle(angle, extra)))
        .or_else(|| [145.0_f32, -145., 180.].into_iter().find_map(|angle| try_angle(angle, 0.0)))
    else {
        return false;
    };

    gear.state = STATE_LOOSE;
    gear.holder = Entity::NONE;
    gear.parent = Entity::NONE;
    world.insert(item, gear);
    world.insert(item, Spot { at: release.wide(), turn, place: eye.place });
    world.insert(item, collider_for(part, true));
    settle(world, item, part);
    if gear.kind == PART_TRIPOD {
        world.insert(item, EqSetup::placed_at(release));
    }

    // Only apply optical collimation/finder shock when dropped from height (> 0.35 m),
    // not when gently setting down on a table, workbench, or while crouched low to the ground.
    let hand_bottom_y = origin.y - 0.55;
    let drop_height = (hand_bottom_y - surface_y).max(0.0);
    if drop_height > OPTICAL_SHOCK_DROP_HEIGHT_M {
        let seed = u64::from(world.tick.max(1));
        let mut optics = rig_optics(world).unwrap_or_default();
        if let Some(mut condition) = world.get::<TubeCondition>(item).copied() {
            if world.only::<crate::Campaign>().is_some() {
                condition.project(&mut optics);
            }
            if gear.kind == PART_BIG_TUB_8 {
                condition.project_primary(&mut optics);
                optics.knock_collimation(seed ^ 0xC011, 1.0);
                condition.collim_x = optics.collim_x_arcmin;
                condition.collim_y = optics.collim_y_arcmin;
                if let Some(mut customer) = world.get_mut::<Customer>(item) {
                    customer.state = 0;
                }
            }
            if fitted_finder(world, item).is_some() {
                optics.knock_finder(seed ^ 0xF1AD, 0.85);
                condition.finder_x = optics.finder_x_rad;
                condition.finder_y = optics.finder_y_rad;
            }
            world.insert(item, condition);
        } else if is_finder(gear.kind) {
            optics.knock_finder(seed ^ 0xF1AD, 1.0);
        }
        if let Some(root) = rig_optics_entity(world) {
            world.insert(root, optics);
        }
    }
    sync_fitted_transforms(world);
    true
}

pub fn apply_action(world: &mut World, player: Entity, action: ItemAction) -> bool {
    match action {
        ItemAction::PickUp(item) => pick_up(world, player, item),
        ItemAction::PutHome(item) => put_home(world, player, item),
        ItemAction::PlaceBase { item, at, yaw } => place_base(world, player, item, at, yaw),
        ItemAction::PlaceSurface { item, at, yaw } => place_surface(world, player, item, at, yaw),
        ItemAction::Fit { item, parent } => fit_item(world, player, item, parent),
        ItemAction::ToggleCap(tube) => toggle_cap(world, tube),
        ItemAction::Remove(item) => remove_item(world, player, item),
        ItemAction::Drop(item) => drop_item(world, player, item),
        ItemAction::Observe(tube) => can_observe(world, tube),
        ItemAction::GrabTube(tube) => can_grab(world, tube),
        ItemAction::LevelTripod(item)
        | ItemAction::BalanceEq(item)
        | ItemAction::RoughNorth(item)
        | ItemAction::SetLatitude(item)
        | ItemAction::PolarAlign(item)
        | ItemAction::SlewGoto(item) => world.get::<GearItem>(item).is_some_and(|g| g.state == STATE_FITTED),
    }
}

pub fn sync_fitted_transforms(world: &mut World) {
    let finder_at = Vec3::new(-0.0179326, 0.1256525, -0.33);
    let finder_turn = Quat { x: 0.0, y: 0.0, z: 0.0749297, w: 0.9971888 }.normalized();
    let eye_at = Vec3::new(0.17417, -0.1243415, -0.43);
    let eye_turn = Quat { x: 0.0, y: 0.0, z: -0.8891106, w: 0.4576925 }.normalized();

    // 1. BigTub8 on DobBase.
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

    // 2. Articulated Equatorial rigs: Tripod -> EQHead / HarmonicHead -> stacked CWs + Vixen OTA + HandPad.
    let eq_val = eq_setup(world).unwrap_or_else(EqSetup::on_patio);
    let dec_slide_m = rig_optics(world).map_or(0.0, |o| o.dec_slide_m);
    let mut eq_poses: Vec<(Entity, Entity, EqRigPose, EqRigPose)> = Vec::new();
    for (tripod, tripod_spot, item) in all_gear(world) {
        if item.kind != PART_TRIPOD || item.state != STATE_FITTED {
            continue;
        }
        let base_turn = Quat::around(Vec3::Y, -item.az);
        let gem_rig = eq_rig_pose(tripod_spot.at.narrow(), base_turn, eq_val, dec_slide_m);
        let harm_rig = harmonic_rig_pose(tripod_spot.at.narrow(), base_turn, eq_val, dec_slide_m);
        world
            .insert(tripod, Spot { at: tripod_spot.at, turn: gem_rig.tripod_turn, place: tripod_spot.place });
        eq_poses.push((tripod, tripod_spot.place, gem_rig, harm_rig));
    }
    for (head, _, item) in all_gear(world) {
        if !is_equatorial_mount(item.kind) || item.state != STATE_FITTED || item.parent.is_none() {
            continue;
        }
        let Some(&(_, place, gem_rig, harm_rig)) = eq_poses.iter().find(|(t, _, _, _)| *t == item.parent)
        else {
            continue;
        };
        let rig = if is_harmonic_mount(item.kind) { harm_rig } else { gem_rig };
        world.insert(head, Spot { at: rig.head_at.wide(), turn: rig.head_turn, place });
    }
    for (child, _, item) in all_gear(world) {
        if !(is_counterweight(item.kind) || is_eq_tube(item.kind))
            || item.state != STATE_FITTED
            || item.parent.is_none()
        {
            continue;
        }
        let Some(head_gear) = world.get::<GearItem>(item.parent).copied() else { continue };
        if !is_equatorial_mount(head_gear.kind) {
            continue;
        }
        let Some(&(_, place, gem_rig, harm_rig)) =
            eq_poses.iter().find(|(t, _, _, _)| *t == head_gear.parent)
        else {
            continue;
        };
        let rig = if is_harmonic_mount(head_gear.kind) { harm_rig } else { gem_rig };
        if is_counterweight(item.kind) {
            let cws = fitted_cws(world, item.parent);
            let discs = fitted_cw_discs(world, item.parent);
            let offsets = cw_stack_offsets_m(&discs);
            let slot_idx = cws.iter().position(|&e| e == child).unwrap_or(0);
            let offset_m = offsets.get(slot_idx).copied().unwrap_or(0.0);
            let cw_at = rig.cw5_at - rig.ra_turn.turn(eq_dec_axis() * offset_m);
            world.insert(child, Spot { at: cw_at.wide(), turn: rig.cw5_turn, place });
        } else {
            let seat_at = rig.tube_at - rig.tube_turn.up() * VIXEN_RAIL_OFFSET_Y;
            let at = seat_at + rig.tube_turn.up() * vixen_rail_offset_y(item.kind);
            world.insert(child, Spot { at: at.wide(), turn: rig.tube_turn, place });
        }
    }
    for (pad, _, item) in all_gear(world) {
        if item.kind != PART_HAND_PAD || item.state != STATE_FITTED || item.parent.is_none() {
            continue;
        }
        let Some(&(_, place, rig, _)) = eq_poses.iter().find(|(t, _, _, _)| *t == item.parent) else {
            continue;
        };
        let (clamp_at, clamp_turn) = eq_pad_cradle(rig.tripod_at, rig.tripod_turn);
        let pad_at = clamp_at + clamp_turn.turn(Vec3::Z * 0.072);
        world.insert(pad, Spot { at: pad_at.wide(), turn: clamp_turn, place });
    }

    // 3. Alt-Az tripod head (`PART_ALTAZ_HEAD`) and any grab-and-go tube fitted onto it.
    for (head, _, mut item) in all_gear(world) {
        if item.kind != PART_ALTAZ_HEAD || item.state != STATE_FITTED || item.parent.is_none() {
            continue;
        }
        let Some(tripod_spot) = world.get::<Spot>(item.parent).copied() else {
            continue;
        };
        let mounted_tube = fitted_altaz_tube(world, head);
        if let Some(tube_e) = mounted_tube
            && let Some(tube_gear) = world.get::<GearItem>(tube_e).copied()
        {
            item.az = tube_gear.az;
            world.insert(head, item);
        }
        let head_at = tripod_spot.at.narrow() + Vec3::Y * TRIPOD_TOP_HEIGHT;
        let head_turn = Quat::around(Vec3::Y, -item.az);
        world.insert(head, Spot { at: head_at.wide(), turn: head_turn, place: tripod_spot.place });

        if let Some(tube_e) = mounted_tube
            && let Some(tube_gear) = world.get::<GearItem>(tube_e).copied()
        {
            let (tube_at, tube_turn) = altaz_tube_pose(head_at, head_turn, tube_gear.alt, tube_gear.kind);
            world.insert(tube_e, Spot { at: tube_at.wide(), turn: tube_turn, place: tripod_spot.place });
        }
    }

    // 4. Optical accessories on BigTub8, Larkspur80, Burrow127, or Meridian8.
    for (acc, _, item) in all_gear(world) {
        if !(is_finder(item.kind)
            || item.kind == PART_BARLOW_2X
            || item.kind == PART_BAHTINOV
            || item.kind == PART_STAR_DIAGONAL
            || item.kind == PART_CMOS_CAMERA
            || is_eyepiece(item.kind))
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
        let ep_focus = fitted_eyepiece(world, item.parent)
            .or_else(|| fitted_camera(world, item.parent))
            .and_then(|e| world.get::<GearItem>(e))
            .map_or(25.0, |g| g.focus_mm);
        let has_barlow = fitted_barlow(world, item.parent).is_some();
        let has_diag = fitted_diagonal(world, item.parent).is_some();
        let (local_at, local_turn) = match item.kind {
            PART_FINDER_850 => match tube_gear.kind {
                PART_LARKSPUR_80 => (LARKSPUR_FINDER850_AT, LARKSPUR_FINDER_TURN),
                PART_BURROW_127 => (BURROW_FINDER850_AT, LARKSPUR_FINDER_TURN),
                PART_MERIDIAN_8 => (MERIDIAN_FINDER850_AT, LARKSPUR_FINDER_TURN),
                _ => (finder_at, finder_turn),
            },
            PART_RED_DOT => match tube_gear.kind {
                PART_LARKSPUR_80 => (LARKSPUR_RED_DOT_AT, LARKSPUR_FINDER_TURN),
                PART_BURROW_127 => (BURROW_RED_DOT_AT, LARKSPUR_FINDER_TURN),
                PART_MERIDIAN_8 => (MERIDIAN_RED_DOT_AT, LARKSPUR_FINDER_TURN),
                _ => (finder_at, finder_turn),
            },
            PART_BAHTINOV => match tube_gear.kind {
                PART_MERIDIAN_8 => (Vec3::new(0.0, 0.146, -0.220), Quat::NONE),
                _ => (Vec3::new(0.0, 0.0, -0.575), Quat::NONE),
            },
            PART_STAR_DIAGONAL => match tube_gear.kind {
                PART_BURROW_127 => (BURROW_VISUAL_BACK, Quat::NONE),
                PART_MERIDIAN_8 => (MERIDIAN_VISUAL_BACK, Quat::NONE),
                _ => (LARKSPUR_VISUAL_BACK, Quat::NONE),
            },
            PART_CMOS_CAMERA => {
                let travel = (item.focus_mm - 25.0) * 0.001;
                match tube_gear.kind {
                    PART_BURROW_127 => (BURROW_VISUAL_BACK + Vec3::Z * travel, Quat::NONE),
                    PART_MERIDIAN_8 => (MERIDIAN_VISUAL_BACK + Vec3::Z * travel, Quat::NONE),
                    PART_LARKSPUR_80 => (LARKSPUR_VISUAL_BACK + Vec3::Z * travel, Quat::NONE),
                    _ => (eye_at + eye_turn.up() * travel, eye_turn * Quat::around(Vec3::X, -FRAC_PI_2)),
                }
            }
            PART_BARLOW_2X => {
                let travel = (ep_focus - 25.0) * 0.001;
                match tube_gear.kind {
                    PART_LARKSPUR_80 => {
                        if has_diag {
                            (
                                LARKSPUR_VISUAL_BACK + STAR_DIAGONAL_EYEPIECE_SEAT + Vec3::Y * travel,
                                Quat::NONE,
                            )
                        } else {
                            (LARKSPUR_VISUAL_BACK + Vec3::Z * travel, Quat::around(Vec3::X, FRAC_PI_2))
                        }
                    }
                    PART_BURROW_127 => {
                        if has_diag {
                            (BURROW_VISUAL_BACK + STAR_DIAGONAL_EYEPIECE_SEAT + Vec3::Y * travel, Quat::NONE)
                        } else {
                            (BURROW_VISUAL_BACK + Vec3::Z * travel, Quat::around(Vec3::X, FRAC_PI_2))
                        }
                    }
                    PART_MERIDIAN_8 => {
                        if has_diag {
                            (
                                MERIDIAN_VISUAL_BACK + STAR_DIAGONAL_EYEPIECE_SEAT + Vec3::Y * travel,
                                Quat::NONE,
                            )
                        } else {
                            (MERIDIAN_VISUAL_BACK + Vec3::Z * travel, Quat::around(Vec3::X, FRAC_PI_2))
                        }
                    }
                    _ => (eye_at + eye_turn.up() * travel, eye_turn),
                }
            }
            _ => {
                let stack = if has_barlow { BARLOW_STACK_OFFSET } else { 0.0 };
                let filter_lift =
                    if fitted_filter(world, acc).is_some() { FILTER_EYEPIECE_LIFT_Y } else { 0.0 };
                let travel = (item.focus_mm - 25.0) * 0.001 + stack + filter_lift;
                match tube_gear.kind {
                    PART_LARKSPUR_80 => {
                        if has_diag {
                            (
                                LARKSPUR_VISUAL_BACK + STAR_DIAGONAL_EYEPIECE_SEAT + Vec3::Y * travel,
                                Quat::NONE,
                            )
                        } else {
                            (LARKSPUR_VISUAL_BACK + Vec3::Z * travel, Quat::around(Vec3::X, FRAC_PI_2))
                        }
                    }
                    PART_BURROW_127 => {
                        if has_diag {
                            (BURROW_VISUAL_BACK + STAR_DIAGONAL_EYEPIECE_SEAT + Vec3::Y * travel, Quat::NONE)
                        } else {
                            (BURROW_VISUAL_BACK + Vec3::Z * travel, Quat::around(Vec3::X, FRAC_PI_2))
                        }
                    }
                    PART_MERIDIAN_8 => {
                        if has_diag {
                            (
                                MERIDIAN_VISUAL_BACK + STAR_DIAGONAL_EYEPIECE_SEAT + Vec3::Y * travel,
                                Quat::NONE,
                            )
                        } else {
                            (MERIDIAN_VISUAL_BACK + Vec3::Z * travel, Quat::around(Vec3::X, FRAC_PI_2))
                        }
                    }
                    _ => (eye_at + eye_turn.up() * travel, eye_turn),
                }
            }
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

    // 5. Threaded 1.25" eyepiece filters ride rigidly with their parent eyepiece in every state.
    for (filter, _, item) in all_gear(world) {
        if !is_filter(item.kind) || item.state != STATE_FITTED || item.parent.is_none() {
            continue;
        }
        let (Some(ep_spot), Some(ep_gear)) =
            (world.get::<Spot>(item.parent).copied(), world.get::<GearItem>(item.parent).copied())
        else {
            continue;
        };
        let offset = if ep_gear.state == STATE_FITTED {
            Vec3::Y * (FILTER_FITTED_OFFSET_Y - FILTER_EYEPIECE_LIFT_Y)
        } else {
            FILTER_FREE_OFFSET
        };
        let at = ep_spot.at + ep_spot.turn.turn(offset).wide();
        world.insert(filter, Spot { at, turn: ep_spot.turn, place: ep_spot.place });
        let solid = ep_gear.state == STATE_FITTED || ep_gear.state == STATE_HOME;
        if world.get::<Collider>(filter).is_none_or(|c| (c.layers & layer::SOLID != 0) != solid) {
            world.insert(filter, collider_for(spec(item.kind), solid));
        }
    }
}

/// Step `das_forces` for loose items, track carried & fitted items, and rescue items below `y = -1.0`.
pub fn step_gear(world: &mut World, dt: f32) {
    for (entity, _, item) in all_gear(world) {
        if item.state != STATE_LOOSE {
            make_kinematic(world, entity);
        }
    }
    world.refresh::<Space>();
    step_forces(world, dt);

    let blend = (dt * 18.0).clamp(0.0, 1.0);
    for (entity, spot, item) in all_gear(world) {
        match item.state {
            STATE_HOME => {
                let part = spec(item.kind);
                let (at, turn) = home(world, entity, part);
                world.insert(entity, Spot { at: at.wide(), turn, place: spot.place });
            }
            STATE_CARRIED => {
                if let Some(goal) = carry_spot(world, item.holder, item.kind) {
                    let at = spot.at + (goal.at - spot.at) * f64::from(blend);
                    world.insert(
                        entity,
                        Spot { at, turn: spot.turn.blend(goal.turn, blend), place: goal.place },
                    );
                }
            }
            STATE_LOOSE if !spot.at.y.is_finite() || spot.at.y < -1.0 => {
                park_home(world, entity, spot.place, item);
            }
            STATE_FITTED => {}
            _ => {}
        }
    }
    sync_fitted_transforms(world);
}

#[cfg(test)]
mod drop_tests {
    use super::*;
    use crate::{STAND_EYES, STAND_HEIGHT};
    use das_movement::{Wish, walk};
    use das_place::Place;

    #[test]
    fn interrupted_harmonic_drop_clears_cabinet_and_walker() {
        let mut world = World::new();
        world.tick = 1;
        world.register::<Spot>();
        world.register::<Place>();
        das_physics::register(&mut world);
        das_movement::register(&mut world);
        register(&mut world);
        let place = world.spawn((Spot::default(), Place { gravity: -Vec3::Y * 9.81, ..Place::default() }));
        for block in crate::yard::layout() {
            world.spawn((
                Spot { at: block.middle.wide(), turn: block.turn, place },
                Collider { size: block.size, form: block.form, ..Collider::default() },
            ));
        }
        let mount = spawn_gear(&mut world, place)[PART_HARMONIC_HEAD as usize];
        let feet = Vec3::new(6.81, 0.049, -1.39);
        let player = world.spawn((
            Spot { at: feet.wide(), turn: Quat::around(Vec3::Y, -0.2213), place },
            Walker { pitch: -0.5936, ..Walker::default() },
            Legs { height: STAND_HEIGHT, eyes: STAND_EYES, radius: 0.35, ..Legs::default() },
            Collider {
                form: form::CAPSULE,
                size: Vec3::new(0.70, STAND_HEIGHT, 0.70),
                middle: Vec3::Y * (STAND_HEIGHT * 0.5),
                layers: layer::BODY,
            },
        ));
        let dt = 1. / 60.;
        for _ in 0..5 {
            world.refresh::<Space>();
            walk(&mut world, player, &Wish::default(), dt);
        }
        let before = world.get::<Spot>(player).unwrap().at;
        assert!(pick_up(&mut world, player, mount));
        for _ in 0..6 {
            step_gear(&mut world, dt);
        }
        assert!(drop_item(&mut world, player, mount));
        for tick in 0..=90 {
            let pose = world.get::<Spot>(mount).unwrap();
            let at = pose.at.narrow();
            let (_, front) = item_extents_along(spec(PART_HARMONIC_HEAD), pose.turn, -Vec3::Z);
            let gap = at.z - front - (-2.594 + 0.705 * 0.5);
            assert!(gap > 0.035, "cabinet clearance {gap} on tick {tick}");
            assert!(at.y < 0.065, "expected shed floor, got {at:?}");
            step_gear(&mut world, dt);
            world.refresh::<Space>();
            walk(&mut world, player, &Wish::default(), dt);
            assert_eq!(world.get::<Spot>(player).unwrap().at, before);
        }
    }

    fn setup_drop_world() -> (World, Entity, [Entity; PART_COUNT], Entity) {
        let mut world = World::new();
        world.tick = 1;
        world.register::<Spot>();
        world.register::<Place>();
        das_physics::register(&mut world);
        das_movement::register(&mut world);
        register(&mut world);
        let place = world.spawn((Spot::default(), Place { gravity: -Vec3::Y * 9.81, ..Place::default() }));
        for block in crate::yard::layout() {
            world.spawn((
                Spot { at: block.middle.wide(), turn: block.turn, place },
                Collider { size: block.size, form: block.form, ..Collider::default() },
            ));
        }
        let gear = spawn_gear(&mut world, place);
        let player = world.spawn((
            Spot { at: Vec3::new(0.0, 0.0, 5.0).wide(), turn: Quat::NONE, place },
            Walker::default(),
            Legs { height: STAND_HEIGHT, eyes: STAND_EYES, radius: 0.35, ..Legs::default() },
            Collider {
                form: form::CAPSULE,
                size: Vec3::new(0.70, STAND_HEIGHT, 0.70),
                middle: Vec3::Y * (STAND_HEIGHT * 0.5),
                layers: layer::BODY,
            },
        ));
        world.refresh::<Space>();
        (world, place, gear, player)
    }

    fn lowest_collider_y(world: &World, entity: Entity, kind: u32) -> f32 {
        let spot = world.get::<Spot>(entity).unwrap();
        let part = spec(kind);
        let placed = Placed {
            form: Form::of(&collider_for(part, true)),
            at: spot.at.narrow() + spot.turn.turn(part.middle),
            turn: spot.turn,
        };
        placed.furthest_point(-Vec3::Y).y
    }

    fn collider_gap(world: &World, a: Entity, a_kind: u32, b: Entity, b_kind: u32) -> f32 {
        let a_spot = world.get::<Spot>(a).unwrap();
        let b_spot = world.get::<Spot>(b).unwrap();
        let a_part = spec(a_kind);
        let b_part = spec(b_kind);
        let pa = Placed {
            form: Form::of(&collider_for(a_part, true)),
            at: a_spot.at.narrow() + a_spot.turn.turn(a_part.middle),
            turn: a_spot.turn,
        };
        let pb = Placed {
            form: Form::of(&collider_for(b_part, true)),
            at: b_spot.at.narrow() + b_spot.turn.turn(b_part.middle),
            turn: b_spot.turn,
        };
        gap(&pa, &pb).distance
    }

    #[test]
    fn camera_and_diagonal_share_one_visual_back() {
        for kind in [PART_LARKSPUR_80, PART_BURROW_127, PART_MERIDIAN_8] {
            let (mut world, place, gear, player) = setup_drop_world();
            let camera = gear[PART_CMOS_CAMERA as usize];
            let diagonal = gear[PART_STAR_DIAGONAL as usize];
            let tube = gear[kind as usize];
            world.get_mut::<GearItem>(tube).unwrap().state = STATE_FITTED;
            let at = Vec3::new(-3., 1.4, 5.);
            world.insert(tube, Spot { at: at.wide(), place, turn: Quat::NONE });
            let eye = Spot { at: (at + Vec3::X * 0.8).wide(), place, turn: Quat::around(Vec3::Y, FRAC_PI_2) };
            assert!(pick_up(&mut world, player, diagonal));
            assert!(fit_item(&mut world, player, diagonal, tube));
            assert!(pick_up(&mut world, player, camera));
            assert_eq!(visual_back_blocker(&world, player, eye), Some(PART_STAR_DIAGONAL));
            assert_eq!(inspect_actions_from_eye(&world, player, eye).0.primary, None);
            assert!(!fit_item(&mut world, player, camera, tube));
            assert_eq!(carried_item(&world, player), Some(camera));
            assert!(put_home(&mut world, player, camera));
            assert!(remove_item(&mut world, player, diagonal));
            assert!(put_home(&mut world, player, diagonal));
            assert!(pick_up(&mut world, player, camera));
            assert_eq!(
                inspect_actions_from_eye(&world, player, eye).0.primary,
                Some(ItemAction::Fit { item: camera, parent: tube })
            );
            assert!(fit_item(&mut world, player, camera, tube));
            assert!(pick_up(&mut world, player, diagonal));
            assert_eq!(visual_back_blocker(&world, player, eye), Some(PART_CMOS_CAMERA));
            assert!(!fit_item(&mut world, player, diagonal, tube));
            assert_eq!(fitted_camera(&world, tube), Some(camera));
        }
    }

    #[test]
    fn q_plants_every_load_without_impulse_or_player_displacement() {
        for part in PARTS {
            let (mut world, place, gear, player) = setup_drop_world();
            let item = gear[part.kind as usize];
            world.insert(player, Spot { at: Vec3::new(-4., 0., 5.).wide(), turn: Quat::NONE, place });
            let dt = 1. / 60.;
            for _ in 0..5 {
                world.refresh::<Space>();
                walk(&mut world, player, &Wish::default(), dt);
            }
            let before = world.get::<Spot>(player).unwrap().at;
            assert!(pick_up(&mut world, player, item));
            assert!(drop_item(&mut world, player, item));
            let spot = *world.get::<Spot>(item).unwrap();
            assert!(lowest_collider_y(&world, item, part.kind).abs() < 0.00001, "{}", part.id);
            assert_eq!(world.get::<Mass>(item).unwrap().bounce, 0.);
            assert_eq!(world.get::<Moving>(item).unwrap().velocity, Vec3::ZERO);
            assert!(!overlaps_other_gear(&world, item, &part, spot.at.narrow(), spot.turn, place));
            for _ in 0..90 {
                step_gear(&mut world, dt);
                world.refresh::<Space>();
                walk(&mut world, player, &Wish::default(), dt);
                assert_eq!(world.get::<Spot>(player).unwrap().at, before);
                let y = lowest_collider_y(&world, item, part.kind);
                assert!((-0.001..=0.00001).contains(&y), "{} height {y}", part.id);
            }
        }
    }

    #[test]
    fn critic37_big_tub_q_drop_behind_dob_base_clears_rocker_and_ground() {
        let dt = 1. / 60.;
        let base_at = Vec3::new(-3.5, 0.0, 4.5);
        for release_dist in [0.97_f32, 0.85_f32] {
            let (mut world, place, gear, player) = setup_drop_world();
            let base = gear[PART_DOB_BASE as usize];
            let tube = gear[PART_BIG_TUB_8 as usize];

            // 1. Place Dob Base on backyard lawn and fit Big Tub 8" onto Dob Base.
            assert!(pick_up(&mut world, player, base));
            assert!(place_base(&mut world, player, base, base_at, 0.0));
            assert!(pick_up(&mut world, player, tube));
            assert!(fit_item(&mut world, player, tube, base));

            // 2. Stand `release_dist` behind Dob Base facing it (-Z), lift Big Tub 8", press Q.
            let stand = Vec3::new(base_at.x, 0.0, base_at.z + release_dist);
            world.insert(player, Spot { at: stand.wide(), turn: Quat::NONE, place });
            world.insert(player, Walker { pitch: -0.35, ..Walker::default() });
            for _ in 0..5 {
                world.refresh::<Space>();
                walk(&mut world, player, &Wish::default(), dt);
            }
            let player_before = world.get::<Spot>(player).unwrap().at;

            assert!(remove_item(&mut world, player, tube));
            for _ in 0..6 {
                step_gear(&mut world, dt);
            }
            assert!(drop_item(&mut world, player, tube));
            assert_eq!(world.get::<GearItem>(tube).unwrap().state, STATE_LOOSE);

            // 3. Step das_forces physics + walker for 180 ticks until settled.
            for tick in 0..180 {
                step_gear(&mut world, dt);
                world.refresh::<Space>();
                walk(&mut world, player, &Wish::default(), dt);
                assert_eq!(
                    world.get::<Spot>(player).unwrap().at,
                    player_before,
                    "release_dist={release_dist} m: player shoved on tick {tick}"
                );
            }

            let lowest_y_mm = lowest_collider_y(&world, tube, PART_BIG_TUB_8) * 1000.0;
            let sep_mm = collider_gap(&world, tube, PART_BIG_TUB_8, base, PART_DOB_BASE) * 1000.0;
            let vel = world.get::<Moving>(tube).unwrap().velocity.length();
            assert!(vel < 0.01, "release_dist={release_dist} m: tube failed to settle (vel={vel:.4})");
            assert!(
                lowest_y_mm >= -5.0,
                "release_dist={release_dist} m: Big Tub 8\" buried underground ({lowest_y_mm:.3} mm)"
            );
            assert!(
                sep_mm > 0.0,
                "release_dist={release_dist} m: Big Tub 8\" overlaps Dob Base ({sep_mm:.3} mm)"
            );
        }
    }

    #[test]
    fn q_drop_clears_steel_tripod_shed_gear_and_keeps_open_space_straight_ahead() {
        let dt = 1. / 60.;

        // 1. Open space with no equipment ahead still drops straight ahead identically.
        {
            let (mut world, place, gear, player) = setup_drop_world();
            let tube = gear[PART_BIG_TUB_8 as usize];
            let stand = Vec3::new(-4.0, 0.0, 5.0);
            world.insert(player, Spot { at: stand.wide(), turn: Quat::NONE, place });
            for _ in 0..5 {
                world.refresh::<Space>();
                walk(&mut world, player, &Wish::default(), dt);
            }
            let before = world.get::<Spot>(player).unwrap().at;
            assert!(pick_up(&mut world, player, tube));
            assert!(drop_item(&mut world, player, tube));
            let dropped = world.get::<Spot>(tube).unwrap().at.narrow();
            assert!((dropped.x - stand.x).abs() < 1e-4 && dropped.z < stand.z - 0.9);
            for _ in 0..120 {
                step_gear(&mut world, dt);
                world.refresh::<Space>();
                walk(&mut world, player, &Wish::default(), dt);
                assert_eq!(world.get::<Spot>(player).unwrap().at, before);
            }
            assert!(lowest_collider_y(&world, tube, PART_BIG_TUB_8) * 1000.0 >= -5.0);
        }

        // 2. Meridian 8", HM5, and EQ5 dropped right in front of Steel Tripod clear the tripod cleanly.
        for kind in [PART_MERIDIAN_8, PART_HARMONIC_HEAD, PART_EQ_HEAD] {
            let (mut world, place, gear, player) = setup_drop_world();
            let tripod = gear[PART_TRIPOD as usize];
            let item = gear[kind as usize];
            let tripod_at = Vec3::new(-3.5, 0.0, 4.5);
            assert!(pick_up(&mut world, player, tripod));
            assert!(place_base(&mut world, player, tripod, tripod_at, 0.0));

            let stand = Vec3::new(tripod_at.x, 0.0, tripod_at.z + 0.90);
            world.insert(player, Spot { at: stand.wide(), turn: Quat::NONE, place });
            for _ in 0..5 {
                world.refresh::<Space>();
                walk(&mut world, player, &Wish::default(), dt);
            }
            let before = world.get::<Spot>(player).unwrap().at;
            assert!(pick_up(&mut world, player, item));
            assert!(drop_item(&mut world, player, item));

            for _ in 0..150 {
                step_gear(&mut world, dt);
                world.refresh::<Space>();
                walk(&mut world, player, &Wish::default(), dt);
                assert_eq!(world.get::<Spot>(player).unwrap().at, before);
            }
            let lowest_mm = lowest_collider_y(&world, item, kind) * 1000.0;
            let sep_mm = collider_gap(&world, item, kind, tripod, PART_TRIPOD) * 1000.0;
            assert!(lowest_mm >= -5.0, "kind={kind} buried at {lowest_mm:.3} mm");
            assert!(sep_mm > 0.0, "kind={kind} overlapped Steel Tripod ({sep_mm:.3} mm)");
        }

        // 3. Inside shed right in front of Dob Base at its home spot: Q drop clears Dob Base, walls, and walker.
        {
            let (mut world, place, gear, player) = setup_drop_world();
            let base = gear[PART_DOB_BASE as usize];
            let hm5 = gear[PART_HARMONIC_HEAD as usize];
            let base_home = spec(PART_DOB_BASE).home_at;
            let stand = Vec3::new(base_home.x, 0.049, base_home.z + 0.90);
            world.insert(player, Spot { at: stand.wide(), turn: Quat::NONE, place });
            for _ in 0..5 {
                world.refresh::<Space>();
                walk(&mut world, player, &Wish::default(), dt);
            }
            let before = world.get::<Spot>(player).unwrap().at;
            assert!(pick_up(&mut world, player, hm5));
            assert!(drop_item(&mut world, player, hm5));
            for _ in 0..150 {
                step_gear(&mut world, dt);
                world.refresh::<Space>();
                walk(&mut world, player, &Wish::default(), dt);
                assert_eq!(world.get::<Spot>(player).unwrap().at, before);
            }
            let lowest_mm = lowest_collider_y(&world, hm5, PART_HARMONIC_HEAD) * 1000.0;
            let sep_mm = collider_gap(&world, hm5, PART_HARMONIC_HEAD, base, PART_DOB_BASE) * 1000.0;
            assert!(lowest_mm >= 40.0, "shed floor is 45 mm; HM5 sank to {lowest_mm:.3} mm");
            assert!(sep_mm > 0.0, "shed HM5 overlapped Dob Base ({sep_mm:.3} mm)");
        }
    }
}
