//! Shed workbench telescope repair, disassembly, physical 1.25″ laser collimation,
//! patio night star-test verification, and workshop/observatory economy simulation.
//!
//! Pure deterministic Rust built on `das_entity` and `das_math` (zero `HashMap`, zero platform
//! transcendentals, zero threads or clocks). Designed for authoritative server execution and
//! zero-padding `repr(C)` `Audience::Nearby` network replication.
//!
//! Covers three tightly coupled systems:
//! 1. **Deterministic Customer Repair Commissions**: 8 curated amateur-astronomy tickets with
//!    seeded continuous fault metrics (`sec_tilt_arcmin`, `pri_tilt_arcmin`, `dust_level`,
//!    `clip_pinch`, `focuser_slip`, `eq_backlash_arcmin`, `finder_err_arcmin`).
//! 2. **Workbench Disassembly & 1.25″ Laser Collimator Ray-Bounce Physics**:
//!    - 3 rear mirror-cell retaining bolts (`0.0..=1.0`) gating primary mirror removal, dust
//!      cleaning, and pinched mirror-clip relief.
//!    - Paraxial Newtonian 2-bounce laser beam tracing (focuser -> secondary -> primary center
//!      donut -> primary -> secondary -> 45° collimator bullseye target) driven by exact 120°
//!      3-screw/3-knob kinematics (`0°, 120°, 240°`, matching `workshop.pack::collim_knob`).
//! 3. **Patio Star-Test Verification & Two-Tree Upgrade Economy**:
//!    - High-power (`>= 100×`), high-altitude (`>= 25°`) night Airy/defocus symmetry check.
//!    - Next-day payout (`base + precision bonus (< 1.0') + star-test bonus`) into the workshop
//!      wallet (`credits`, `completed_jobs`, `reputation`) unlocking Workshop Tools and Personal
//!      Observatory Gear.

use das_entity::{World, component};
use das_math::{Random, mixed, sin_cos};
use std::f32::consts::{PI, SQRT_2, TAU};
use std::fmt;

/// Degrees-to-radians conversion factor.
pub const DEG: f32 = PI / 180.0;
/// Arcminutes-to-radians conversion factor (`1' = π / 10800 rad`).
pub const ARCMIN_RAD: f32 = DEG / 60.0;

/// Number of curated customer repair stories/tickets.
pub const COMMISSION_COUNT: usize = 8;
/// Sentinel value for `WorkshopState::ticket_id` when no job is active.
pub const NO_ACTIVE_TICKET: u8 = 255;

// ---- Disassembly & cell-bolt constants ---------------------------------------------------------
/// Number of rear mirror-cell retaining bolts and collimation screws/knobs.
pub const CELL_BOLT_COUNT: usize = 3;
/// Maximum remaining bolt thread progress (`<= 0.05`) allowed before pulling the primary cell.
pub const CELL_BOLT_REMOVED_THRESHOLD: f32 = 0.05;
/// Minimum bolt thread progress (`>= 0.95`) required to secure the primary mirror cell.
pub const CELL_BOLT_SEATED_THRESHOLD: f32 = 0.95;

// ---- 120° 3-knob kinematics & 1.25″ laser collimator constants ---------------------------------
/// Azimuth angles of the 3 collimation screws/knobs around the mirror cell, in degrees.
pub const KNOB_ANGLES_DEG: [f32; 3] = [0.0, 120.0, 240.0];
/// Secondary spider-vane tilt screw sensitivity (`k` in `θ = (2/3) k Σ t_i u_i`, arcmin/turn).
pub const SEC_SCREW_ARCMIN_PER_TURN: f32 = 18.0;
/// Rear primary mirror collimation knob sensitivity (`k` in `θ = (2/3) k Σ t_i u_i`, arcmin/turn).
pub const PRI_KNOB_ARCMIN_PER_TURN: f32 = 15.0;
/// Physical half-stroke travel limit for each collimation screw/knob, in full revolutions.
pub const KNOB_MAX_TRAVEL_TURNS: f32 = 4.0;
/// Maximum physical mirror tilt magnitude tracked on the bench, in arcminutes.
pub const MAX_MIRROR_TILT_ARCMIN: f32 = 40.0;

/// Forward laser beam tolerance on the primary mirror's center donut mark, in millimetres.
pub const LASER_SEC_ALIGN_MM: f32 = 1.0;
/// Return laser beam tolerance on the 45° collimator bullseye's 2 mm center pinhole, in mm.
pub const LASER_RETURN_ALIGN_MM: f32 = 0.8;
/// Diameter of the center pinhole on the 1.25″ laser collimator's 45° bullseye target, in mm.
pub const LASER_PINHOLE_DIAMETER_MM: f32 = 2.0;
/// Radius of the visible 45° bullseye target window inside the 1.25″ collimator barrel, in mm.
pub const LASER_BULLSEYE_RADIUS_MM: f32 = 14.0;
/// High-precision collimation threshold (`< 1.0'`) earning the workshop precision bonus.
pub const PRECISION_COLLIM_ARCMIN: f32 = 1.0;

// ---- Fault bench pass tolerances ---------------------------------------------------------------
pub const DUST_PASS_TOLERANCE: f32 = 0.05;
pub const CLIP_PINCH_PASS_TOLERANCE: f32 = 0.05;
pub const FOCUSER_SLIP_PASS_TOLERANCE: f32 = 0.05;
pub const EQ_BACKLASH_PASS_ARCMIN: f32 = 1.5;
pub const FINDER_PASS_ARCMIN: f32 = 4.0;
pub const FINDER_MAX_ERR_ARCMIN: f32 = 120.0;

// ---- Patio night star-test verification tolerances ---------------------------------------------
pub const STAR_TEST_MIN_ALT_DEG: f32 = 25.0;
pub const STAR_TEST_MIN_MAGNIFICATION: f32 = 100.0;
pub const STAR_TEST_MAX_FOCUS_ERR_MM: f32 = 0.35;
pub const STAR_TEST_MAX_ASYMMETRY: f32 = 0.22;

/// Starter owned upgrade bitmask: the 1.25″ laser collimator is included with the shed bench.
pub const DEFAULT_OWNED_UPGRADES: u32 = UpgradeId::LaserCollimator.bit();

/// Individual physical or optical telescope fault types serviced on the shed workbench.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum FaultKind {
    CollimationSecondary = 0,
    CollimationPrimary = 1,
    DustyMirror = 2,
    PinchedClips = 3,
    LooseFocuser = 4,
    EqBacklash = 5,
    FinderOffset = 6,
}

impl FaultKind {
    pub const ALL: [Self; 7] = [
        Self::CollimationSecondary,
        Self::CollimationPrimary,
        Self::DustyMirror,
        Self::PinchedClips,
        Self::LooseFocuser,
        Self::EqBacklash,
        Self::FinderOffset,
    ];

    pub const fn flag(self) -> FaultFlags {
        FaultFlags(1u16 << (self as u8))
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::CollimationSecondary => "Secondary mirror tilt misalignment",
            Self::CollimationPrimary => "Primary mirror collimation off-axis",
            Self::DustyMirror => "Pollen & dust haze on primary mirror",
            Self::PinchedClips => "Pinched primary mirror retaining clips",
            Self::LooseFocuser => "Slipping Crayford focuser drawtube",
            Self::EqBacklash => "Equatorial RA worm-gear backlash",
            Self::FinderOffset => "Misaligned finder scope bracket",
        }
    }
}

/// Bitmask of active faults on a customer telescope repair commission.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub struct FaultFlags(u16);

impl FaultFlags {
    pub const NONE: Self = Self(0);
    pub const COLLIMATION_SECONDARY: Self = Self(1 << 0);
    pub const COLLIMATION_PRIMARY: Self = Self(1 << 1);
    pub const DUSTY_MIRROR: Self = Self(1 << 2);
    pub const PINCHED_CLIPS: Self = Self(1 << 3);
    pub const LOOSE_FOCUSER: Self = Self(1 << 4);
    pub const EQ_BACKLASH: Self = Self(1 << 5);
    pub const FINDER_OFFSET: Self = Self(1 << 6);

    const ALL_KNOWN_BITS: u16 = 0b0111_1111;

    pub const fn from_bits(bits: u16) -> Self {
        Self(bits & Self::ALL_KNOWN_BITS)
    }

    pub const fn bits(self) -> u16 {
        self.0
    }

    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }

    pub const fn contains(self, other: Self) -> bool {
        (self.0 & other.0) == other.0
    }

    pub const fn intersects(self, other: Self) -> bool {
        (self.0 & other.0) != 0
    }

    pub const fn union(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }

    pub const fn without(self, other: Self) -> Self {
        Self(self.0 & !other.0)
    }

    pub const fn count(self) -> u32 {
        self.0.count_ones()
    }
}

/// Lifecycle stage of the active repair commission.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
#[repr(u8)]
pub enum JobStage {
    #[default]
    Idle = 0,
    OnBench = 1,
    ReadyForStarTest = 2,
    VerifiedReadyForReturn = 3,
}

impl JobStage {
    pub const fn from_u8(raw: u8) -> Self {
        match raw {
            1 => Self::OnBench,
            2 => Self::ReadyForStarTest,
            3 => Self::VerifiedReadyForReturn,
            _ => Self::Idle,
        }
    }
}

/// Physical mounting/disassembly state of the customer optical tube.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
#[repr(u8)]
pub enum CradleState {
    #[default]
    Empty = 0,
    TubeOnBench = 1,
    PrimaryRemoved = 2,
    OnPatioForStarTest = 3,
}

impl CradleState {
    pub const fn from_u8(raw: u8) -> Self {
        match raw {
            1 => Self::TubeOnBench,
            2 => Self::PrimaryRemoved,
            3 => Self::OnPatioForStarTest,
            _ => Self::Empty,
        }
    }
}

/// Upgrade branch matching `GAME_DESIGN.md`'s two intertwined progression trees.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum UpgradeTree {
    WorkshopTools,
    PersonalObservatoryGear,
}

/// Unlockable workshop tools and personal observatory gear stored as a `u32` bitmask.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum UpgradeId {
    // Workshop Tools
    LaserCollimator = 0,
    LensCleaningKit = 1,
    CheshireEyepiece = 2,
    TorqueWrench = 3,
    StarTestArtStar = 4,
    // Personal Observatory Gear
    Barlow2x = 5,
    UhcFilter = 6,
    GotoController = 7,
    Burrow127 = 8,
    Heron150 = 9,
    Meridian8 = 10,
    HeavyEqMount = 11,
    CmosCamera = 12,
}

impl UpgradeId {
    pub const ALL: [Self; 13] = [
        Self::LaserCollimator,
        Self::LensCleaningKit,
        Self::CheshireEyepiece,
        Self::TorqueWrench,
        Self::StarTestArtStar,
        Self::Barlow2x,
        Self::UhcFilter,
        Self::GotoController,
        Self::Burrow127,
        Self::Heron150,
        Self::Meridian8,
        Self::HeavyEqMount,
        Self::CmosCamera,
    ];

    pub const fn as_u8(self) -> u8 {
        self as u8
    }

    pub const fn from_u8(raw: u8) -> Option<Self> {
        match raw {
            0 => Some(Self::LaserCollimator),
            1 => Some(Self::LensCleaningKit),
            2 => Some(Self::CheshireEyepiece),
            3 => Some(Self::TorqueWrench),
            4 => Some(Self::StarTestArtStar),
            5 => Some(Self::Barlow2x),
            6 => Some(Self::UhcFilter),
            7 => Some(Self::GotoController),
            8 => Some(Self::Burrow127),
            9 => Some(Self::Heron150),
            10 => Some(Self::Meridian8),
            11 => Some(Self::HeavyEqMount),
            12 => Some(Self::CmosCamera),
            _ => None,
        }
    }

    pub const fn bit(self) -> u32 {
        1u32 << (self as u8)
    }

    pub const fn tree(self) -> UpgradeTree {
        match self {
            Self::LaserCollimator
            | Self::LensCleaningKit
            | Self::CheshireEyepiece
            | Self::TorqueWrench
            | Self::StarTestArtStar => UpgradeTree::WorkshopTools,
            Self::Barlow2x
            | Self::UhcFilter
            | Self::GotoController
            | Self::Burrow127
            | Self::Heron150
            | Self::Meridian8
            | Self::HeavyEqMount
            | Self::CmosCamera => UpgradeTree::PersonalObservatoryGear,
        }
    }

    pub const fn cost(self) -> u32 {
        match self {
            Self::LaserCollimator => 0,
            Self::LensCleaningKit => 150,
            Self::CheshireEyepiece => 220,
            Self::TorqueWrench => 280,
            Self::StarTestArtStar => 360,
            Self::Barlow2x => 180,
            Self::UhcFilter => 250,
            Self::GotoController => 420,
            Self::Burrow127 => 580,
            Self::Heron150 => 720,
            Self::Meridian8 => 1100,
            Self::HeavyEqMount => 1450,
            Self::CmosCamera => 1800,
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::LaserCollimator => "1.25\" Laser Collimator",
            Self::LensCleaningKit => "Optical Mirror & Lens Cleaning Kit",
            Self::CheshireEyepiece => "Cheshire Collimation Sight Tube",
            Self::TorqueWrench => "Precision Hex & Torque Driver Set",
            Self::StarTestArtStar => "Bench Artificial Star Point-Source",
            Self::Barlow2x => "2x Achromatic Barlow Lens",
            Self::UhcFilter => "1.25\" UHC Nebula Filter",
            Self::GotoController => "Equatorial GoTo Hand Controller",
            Self::Burrow127 => "Burrow 127 mm Maksutov-Cassegrain",
            Self::Heron150 => "Heron 150 mm f/5 Newtonian",
            Self::Meridian8 => "Meridian 8\" Schmidt-Cassegrain",
            Self::HeavyEqMount => "Heavy German Equatorial Mount",
            Self::CmosCamera => "Cooled CMOS Astrophotography Camera",
        }
    }
}

/// Curated customer story and optical tube specification for a repair commission.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CustomerTicket {
    pub id: u8,
    pub customer_name: &'static str,
    pub tube_name: &'static str,
    pub complaint: &'static str,
    pub focal_length_mm: f32,
    pub primary_to_secondary_mm: f32,
    pub faults: FaultFlags,
    pub base_credits: u32,
    pub precision_bonus: u32,
    pub star_test_bonus: u32,
    pub reputation_reward: u16,
}

/// Eight curated local-astronomy-club repair tickets with realistic failure stories.
pub const CUSTOMER_TICKETS: [CustomerTicket; COMMISSION_COUNT] = [
    CustomerTicket {
        id: 0,
        customer_name: "Maya Lin",
        tube_name: "Big Tub 8",
        complaint: "Dropped my 8-inch Dobsonian in the trunk — stars look like seagulls",
        focal_length_mm: 1200.0,
        primary_to_secondary_mm: 1020.0,
        faults: FaultFlags::COLLIMATION_SECONDARY.union(FaultFlags::COLLIMATION_PRIMARY),
        base_credits: 220,
        precision_bonus: 60,
        star_test_bonus: 50,
        reputation_reward: 15,
    },
    CustomerTicket {
        id: 1,
        customer_name: "Arthur Vance",
        tube_name: "Big Tub 8",
        complaint: "Primary mirror has pollen haze & pinched clips",
        focal_length_mm: 1200.0,
        primary_to_secondary_mm: 1020.0,
        faults: FaultFlags::DUSTY_MIRROR
            .union(FaultFlags::PINCHED_CLIPS)
            .union(FaultFlags::COLLIMATION_PRIMARY),
        base_credits: 260,
        precision_bonus: 65,
        star_test_bonus: 55,
        reputation_reward: 20,
    },
    CustomerTicket {
        id: 2,
        customer_name: "Priya Nair",
        tube_name: "Heron 150",
        complaint: "Focuser slips whenever I put in my 9mm eyepiece",
        focal_length_mm: 750.0,
        primary_to_secondary_mm: 610.0,
        faults: FaultFlags::LOOSE_FOCUSER.union(FaultFlags::COLLIMATION_SECONDARY),
        base_credits: 210,
        precision_bonus: 50,
        star_test_bonus: 45,
        reputation_reward: 15,
    },
    CustomerTicket {
        id: 3,
        customer_name: "Carlos Mendez",
        tube_name: "Larkspur 80",
        complaint: "EQ mount worm clicks and stalls in RA",
        focal_length_mm: 600.0,
        primary_to_secondary_mm: 480.0,
        faults: FaultFlags::EQ_BACKLASH.union(FaultFlags::FINDER_OFFSET),
        base_credits: 290,
        precision_bonus: 40,
        star_test_bonus: 60,
        reputation_reward: 22,
    },
    CustomerTicket {
        id: 4,
        customer_name: "Hannah Cho",
        tube_name: "Big Tub 8",
        complaint: "Finder points three moons off the main tube",
        focal_length_mm: 1200.0,
        primary_to_secondary_mm: 1020.0,
        faults: FaultFlags::FINDER_OFFSET.union(FaultFlags::COLLIMATION_PRIMARY),
        base_credits: 190,
        precision_bonus: 45,
        star_test_bonus: 45,
        reputation_reward: 14,
    },
    CustomerTicket {
        id: 5,
        customer_name: "Devon Brooks",
        tube_name: "Heron 150",
        complaint: "Left the tube uncapped in the garage — cobwebs on the glass and seagulls at high power",
        focal_length_mm: 750.0,
        primary_to_secondary_mm: 610.0,
        faults: FaultFlags::DUSTY_MIRROR
            .union(FaultFlags::COLLIMATION_SECONDARY)
            .union(FaultFlags::COLLIMATION_PRIMARY),
        base_credits: 320,
        precision_bonus: 75,
        star_test_bonus: 65,
        reputation_reward: 25,
    },
    CustomerTicket {
        id: 6,
        customer_name: "Elena Rostova",
        tube_name: "Big Tub 8",
        complaint: "Bumped the spider vanes swapping eyepieces — laser dot misses the donut",
        focal_length_mm: 1200.0,
        primary_to_secondary_mm: 1020.0,
        faults: FaultFlags::COLLIMATION_SECONDARY
            .union(FaultFlags::LOOSE_FOCUSER)
            .union(FaultFlags::FINDER_OFFSET),
        base_credits: 250,
        precision_bonus: 60,
        star_test_bonus: 55,
        reputation_reward: 18,
    },
    CustomerTicket {
        id: 7,
        customer_name: "Owen Gallagher",
        tube_name: "Heron 150",
        complaint: "Club loaner overhaul: pinched clips, hazy mirror, sloppy focuser, worm play, and crooked finder",
        focal_length_mm: 750.0,
        primary_to_secondary_mm: 610.0,
        faults: FaultFlags::COLLIMATION_SECONDARY
            .union(FaultFlags::COLLIMATION_PRIMARY)
            .union(FaultFlags::DUSTY_MIRROR)
            .union(FaultFlags::PINCHED_CLIPS)
            .union(FaultFlags::LOOSE_FOCUSER)
            .union(FaultFlags::EQ_BACKLASH)
            .union(FaultFlags::FINDER_OFFSET),
        base_credits: 460,
        precision_bonus: 100,
        star_test_bonus: 90,
        reputation_reward: 35,
    },
];

/// Fully materialized deterministic customer repair job with continuous physical fault metrics.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RepairJob {
    pub ticket_id: u8,
    pub seed: u64,
    pub customer_name: &'static str,
    pub tube_name: &'static str,
    pub complaint: &'static str,
    pub focal_length_mm: f32,
    pub primary_to_secondary_mm: f32,
    pub faults: FaultFlags,
    pub sec_tilt_arcmin: [f32; 2],
    pub pri_tilt_arcmin: [f32; 2],
    pub dust_level: f32,
    pub clip_pinch: f32,
    pub focuser_slip: f32,
    pub eq_backlash_arcmin: f32,
    pub finder_err_arcmin: [f32; 2],
    pub base_credits: u32,
    pub precision_bonus: u32,
    pub star_test_bonus: u32,
    pub reputation_reward: u16,
}

/// Live forward and return laser spot positions for the physical 1.25″ laser collimator.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LaserBeamHits {
    /// Forward beam hit `(x, y)` on the primary mirror relative to the center donut, in mm.
    pub sec_hit_mm: [f32; 2],
    /// Radial offset of the forward laser dot from the primary center donut, in mm.
    pub sec_err_mm: f32,
    /// True when the forward beam hits within `<= 1.0 mm` of the primary's center donut.
    pub sec_aligned: bool,
    /// Return beam hit `(x, y)` in the collimator bullseye plane, in mm.
    pub return_hit_mm: [f32; 2],
    /// Return beam spot projected onto the physical 45° angled bullseye face (`y` stretched by `√2`), in mm.
    pub bullseye_face_mm: [f32; 2],
    /// Radial offset of the return laser dot from the 2 mm center pinhole, in mm.
    pub return_err_mm: f32,
    /// True when the return beam lands inside the visible 1.25″ bullseye window (`<= 14 mm`).
    pub on_bullseye_face: bool,
    /// True when the return beam sits within `<= 0.8 mm` of the center pinhole.
    pub return_aligned: bool,
    /// True when both forward (`<= 1.0 mm`) and return (`<= 0.8 mm`) beams are aligned.
    pub fully_collimated: bool,
}

/// Structured bench inspection summary showing every remaining fault and safety guard.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BenchDiagnostics {
    pub remaining_faults: FaultFlags,
    pub all_faults_fixed: bool,
    pub primary_installed: bool,
    pub bolts_secured: bool,
    pub laser_removed: bool,
    pub precision_collimated: bool,
    pub ready_for_star_test: bool,
}

/// Results of a verified patio night Airy/defocus star-test.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StarTestReport {
    pub star_alt_deg: f32,
    pub magnification: f32,
    pub airy_asymmetry: f32,
    pub precision_collimated: bool,
    pub passed: bool,
}

/// Detailed payout breakdown for returning a completed customer telescope.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PayoutReceipt {
    pub ticket_id: u8,
    pub base_credits: u32,
    pub precision_bonus: u32,
    pub star_test_bonus: u32,
    pub total_credits: u32,
    pub reputation_gain: u16,
    pub day_completed: u16,
}

/// Actionable error returned by every guarded workshop, disassembly, star-test, or shop action.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RepairError {
    NoActiveJob,
    JobAlreadyActive,
    InvalidTicket(u8),
    InvalidBoltIndex(usize),
    InvalidKnobIndex(usize),
    NonFiniteInput,
    TubeNotOnBench,
    CellBoltsStillTight { bolt_index: usize, progress_pct: u8 },
    CellBoltsNotTight { bolt_index: usize, progress_pct: u8 },
    PrimaryMirrorRemoved,
    PrimaryMirrorNotRemoved,
    MissingUpgrade(UpgradeId),
    LaserNotInserted,
    LaserNotOn,
    LaserStillInserted,
    BenchRepairsIncomplete(FaultFlags),
    NotOnPatio,
    StarTestRequiresNight,
    StarTestTooLow { alt_deg: f32 },
    StarTestLowPower { magnification: f32 },
    StarTestOutOfFocus { focus_error_mm: f32 },
    StarTestAsymmetric { asymmetry: f32, reason: &'static str },
    StarTestRequired,
    AlreadyOwned(UpgradeId),
    InsufficientCredits { needed: u32, cost: u32, have: u32 },
}

impl fmt::Display for RepairError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::NoActiveJob => {
                write!(f, "No repair commission is currently active — accept a customer ticket first")
            }
            Self::JobAlreadyActive => {
                write!(
                    f,
                    "A repair commission is already active — finish or cancel it before accepting another"
                )
            }
            Self::InvalidTicket(id) => {
                write!(
                    f,
                    "Unknown repair ticket #{id} — choose a valid ticket index in 0..{COMMISSION_COUNT}"
                )
            }
            Self::InvalidBoltIndex(idx) => {
                write!(f, "Invalid rear mirror-cell bolt index {idx} — choose bolt 0, 1, or 2")
            }
            Self::InvalidKnobIndex(idx) => {
                write!(
                    f,
                    "Invalid collimation screw/knob index {idx} — choose knob 0, 1, or 2 (0°, 120°, 240°)"
                )
            }
            Self::NonFiniteInput => write!(f, "Adjustment value must be a finite number"),
            Self::TubeNotOnBench => {
                write!(f, "Tube must be seated in the shed workbench cradle before performing bench work")
            }
            Self::CellBoltsStillTight { bolt_index, progress_pct } => write!(
                f,
                "Unscrew all 3 rear mirror-cell retaining bolts before removing the primary mirror \
                 (bolt #{} is still {progress_pct}% tight)",
                bolt_index + 1
            ),
            Self::CellBoltsNotTight { bolt_index, progress_pct } => write!(
                f,
                "Tighten all 3 rear mirror-cell retaining bolts before moving the tube \
                 (bolt #{} is only {progress_pct}% tight)",
                bolt_index + 1
            ),
            Self::PrimaryMirrorRemoved => write!(
                f,
                "Cannot laser-collimate or adjust primary knobs while the primary mirror is removed — \
                 reinstall the primary mirror cell and tighten all 3 rear cell bolts first"
            ),
            Self::PrimaryMirrorNotRemoved => write!(
                f,
                "Remove the primary mirror cell first (unscrew all 3 rear cell bolts) before cleaning \
                 the mirror or relieving pinched clips"
            ),
            Self::MissingUpgrade(u) => write!(
                f,
                "Missing workshop tool: {} — purchase it from the workshop upgrade shop first",
                u.name()
            ),
            Self::LaserNotInserted => {
                write!(f, "Insert the 1.25\" laser collimator into the focuser before switching it on")
            }
            Self::LaserNotOn => {
                write!(f, "Switch on the 1.25\" laser collimator to measure forward and return beam hits")
            }
            Self::LaserStillInserted => write!(
                f,
                "Remove the 1.25\" laser collimator from the focuser before taking the tube out to the patio"
            ),
            Self::BenchRepairsIncomplete(rem) => write!(
                f,
                "Bench repairs are incomplete ({} fault(s) remaining) — fix all faults and tighten \
                 all 3 rear cell bolts before star-testing",
                rem.count()
            ),
            Self::NotOnPatio => {
                write!(
                    f,
                    "Carry the repaired telescope out to the observing patio before running a star-test"
                )
            }
            Self::StarTestRequiresNight => {
                write!(f, "Patio star-test requires a dark night sky — wait until astronomical twilight ends")
            }
            Self::StarTestTooLow { alt_deg } => write!(
                f,
                "Target star altitude {alt_deg:.1}° is too low — slew to a bright star at >= {STAR_TEST_MIN_ALT_DEG:.0}° \
                 to avoid low-horizon dispersion"
            ),
            Self::StarTestLowPower { magnification } => write!(
                f,
                "Magnification {magnification:.0}x is too low — insert a high-power eyepiece (9mm or 2x Barlow) \
                 for >= {STAR_TEST_MIN_MAGNIFICATION:.0}x star-testing"
            ),
            Self::StarTestOutOfFocus { focus_error_mm } => write!(
                f,
                "Focus error {focus_error_mm:.2} mm exceeds ±{STAR_TEST_MAX_FOCUS_ERR_MM:.2} mm — rack the \
                 focuser closer to symmetric Airy/defocus rings"
            ),
            Self::StarTestAsymmetric { asymmetry, reason } => write!(
                f,
                "Star-test showed {reason} (asymmetry {asymmetry:.2} > {STAR_TEST_MAX_ASYMMETRY:.2}) — return \
                 the tube to the workbench and refine alignment"
            ),
            Self::StarTestRequired => write!(
                f,
                "Complete the patio night star-test verification before returning the telescope to the customer"
            ),
            Self::AlreadyOwned(u) => write!(f, "Already owned: {}", u.name()),
            Self::InsufficientCredits { needed, .. } => {
                write!(f, "Need {needed} more credits — complete another repair commission")
            }
        }
    }
}

impl std::error::Error for RepairError {}

component! {
    /// Network-replicated state for the shed workbench repair shop, active commission,
    /// disassembly bolts, 1.25″ laser collimator, and player workshop wallet / upgrades.
    ///
    /// Strictly `repr(C)` with zero internal or trailing padding (`120` bytes, `8`-byte aligned).
    pub struct WorkshopState: nearby {
        job_seed: u64 = 0,
        credits: u32 = 0,
        owned_upgrades: u32 = DEFAULT_OWNED_UPGRADES,
        sec_tilt_x_arcmin: f32 = 0.0,
        sec_tilt_y_arcmin: f32 = 0.0,
        pri_tilt_x_arcmin: f32 = 0.0,
        pri_tilt_y_arcmin: f32 = 0.0,
        dust_level: f32 = 0.0,
        clip_pinch: f32 = 0.0,
        focuser_slip: f32 = 0.0,
        eq_backlash_arcmin: f32 = 0.0,
        finder_err_x_arcmin: f32 = 0.0,
        finder_err_y_arcmin: f32 = 0.0,
        cell_bolt_0: f32 = 1.0,
        cell_bolt_1: f32 = 1.0,
        cell_bolt_2: f32 = 1.0,
        sec_screw_0: f32 = 0.0,
        sec_screw_1: f32 = 0.0,
        sec_screw_2: f32 = 0.0,
        pri_knob_0: f32 = 0.0,
        pri_knob_1: f32 = 0.0,
        pri_knob_2: f32 = 0.0,
        focal_length_mm: f32 = 1200.0,
        primary_to_secondary_mm: f32 = 1020.0,
        last_star_test_asymmetry: f32 = 0.0,
        completed_jobs: u16 = 0,
        reputation: u16 = 0,
        day: u16 = 1,
        fault_mask: u16 = 0,
        ticket_id: u8 = NO_ACTIVE_TICKET,
        job_stage: u8 = 0,
        cradle_state: u8 = 0,
        laser_inserted: bool = false,
        laser_on: bool = false,
        star_test_verified: bool = false,
        spare0: u8 = 0,
        spare1: u8 = 0,
    }
}

/// Registers [`WorkshopState`] with a [`World`].
pub fn register(world: &mut World) {
    world.register::<WorkshopState>();
}

// ---- Pure deterministic kinematics & ray-bounce optical physics --------------------------------

/// Unit vector `(cos φ, sin φ)` for collimation screw/knob `knob_index` (`0 -> 0°`, `1 -> 120°`, `2 -> 240°`).
pub fn knob_direction(knob_index: usize) -> Option<[f32; 2]> {
    let deg = *KNOB_ANGLES_DEG.get(knob_index)?;
    let (s, c) = sin_cos(deg * DEG);
    Some([c, s])
}

/// Pure deterministic 3-knob kinematic conversion from `(knob_0, knob_1, knob_2)` turns at
/// `0°, 120°, 240°` into 2D mirror tilt `(tilt_x_arcmin, tilt_y_arcmin)`.
///
/// Turning all 3 knobs equally produces exact zero tilt (pure axial mirror-cell piston).
pub fn knobs_to_tilt_arcmin(turns: [f32; 3], gain_arcmin_per_turn: f32) -> [f32; 2] {
    let mut tx = 0.0;
    let mut ty = 0.0;
    for (i, &turn) in turns.iter().enumerate() {
        let [c, s] = knob_direction(i).unwrap_or([0.0, 0.0]);
        tx += turn * c;
        ty += turn * s;
    }
    let scale = (2.0 / 3.0) * gain_arcmin_per_turn;
    [tx * scale, ty * scale]
}

/// Exact zero-piston inverse kinematics (`t_0 + t_1 + t_2 = 0`) yielding the 3 screw/knob turns at
/// `0°, 120°, 240°` that produce `tilt_arcmin = [tilt_x, tilt_y]`.
pub fn tilt_to_knobs_zero_piston(tilt_arcmin: [f32; 2], gain_arcmin_per_turn: f32) -> [f32; 3] {
    if !gain_arcmin_per_turn.is_finite() || gain_arcmin_per_turn.abs() <= 1e-6 {
        return [0.0; 3];
    }
    let inv = 1.0 / gain_arcmin_per_turn;
    let mut out = [0.0; 3];
    for (i, slot) in out.iter_mut().enumerate() {
        let [c, s] = knob_direction(i).unwrap_or([0.0, 0.0]);
        *slot = (tilt_arcmin[0] * c + tilt_arcmin[1] * s) * inv;
    }
    out
}

/// Computes the real paraxial Newtonian 2-bounce laser beam spot positions for a 1.25″ laser
/// collimator inserted into the focuser:
///
/// 1. **Forward beam** leaves the focuser along the optical axis, reflects off the secondary
///    mirror (tilted by `sec_tilt_arcmin` -> `2 θ_s` beam deflection), and strikes the primary
///    mirror at `p_fwd = 2 · L_ps · θ_s` relative to the center donut (`<= 1.0 mm` = aligned).
/// 2. **Return beam** reflects off the parabolic primary mirror (focal length `F`, mechanical
///    tilt `pri_tilt_arcmin`), bounces back off the secondary mirror, and lands on the collimator's
///    45° angled bullseye target at `p_ret = 2 · F · θ_p + 2 · (F + L_fs) · θ_s` (`<= 0.8 mm` =
///    centered in the `2 mm` pinhole), where `L_fs = F - L_ps`.
///
/// Notice this reproduces real-world laser collimation physics: if the secondary is not centered
/// on the primary donut first (`θ_s != 0`), centering the return dot alone leaves a residual
/// coupled primary/secondary error.
pub fn laser_collimator_hits(
    sec_tilt_arcmin: [f32; 2],
    pri_tilt_arcmin: [f32; 2],
    focal_length_mm: f32,
    primary_to_secondary_mm: f32,
) -> LaserBeamHits {
    let f_mm = focal_length_mm.max(100.0);
    let l_ps = primary_to_secondary_mm.clamp(50.0, f_mm - 20.0);
    let l_fs = (f_mm - l_ps).max(20.0);

    let sx = sec_tilt_arcmin[0] * ARCMIN_RAD;
    let sy = sec_tilt_arcmin[1] * ARCMIN_RAD;
    let px = pri_tilt_arcmin[0] * ARCMIN_RAD;
    let py = pri_tilt_arcmin[1] * ARCMIN_RAD;

    // 1. Forward bounce: focuser -> secondary -> primary center donut.
    let fwd_x = 2.0 * l_ps * sx;
    let fwd_y = 2.0 * l_ps * sy;
    let sec_err_mm = (fwd_x * fwd_x + fwd_y * fwd_y).sqrt();
    let sec_aligned = sec_err_mm <= LASER_SEC_ALIGN_MM;

    // 2. Return bounce: parabolic primary (R = 2F, tilt θ_p) -> secondary (tilt θ_s) -> 45° bullseye.
    let ret_x = 2.0 * f_mm * px + 2.0 * (f_mm + l_fs) * sx;
    let ret_y = 2.0 * f_mm * py + 2.0 * (f_mm + l_fs) * sy;
    let return_err_mm = (ret_x * ret_x + ret_y * ret_y).sqrt();
    let bullseye_face_mm = [ret_x, ret_y * SQRT_2];
    let on_bullseye_face = return_err_mm <= LASER_BULLSEYE_RADIUS_MM;
    let return_aligned = return_err_mm <= LASER_RETURN_ALIGN_MM;

    LaserBeamHits {
        sec_hit_mm: [fwd_x, fwd_y],
        sec_err_mm,
        sec_aligned,
        return_hit_mm: [ret_x, ret_y],
        bullseye_face_mm,
        return_err_mm,
        on_bullseye_face,
        return_aligned,
        fully_collimated: sec_aligned && return_aligned,
    }
}

/// Deterministically materializes a customer repair job from one of the 8 curated tickets and a seed.
pub fn generate_job(ticket_id: u8, seed: u64) -> Result<RepairJob, RepairError> {
    let ticket = CUSTOMER_TICKETS.get(usize::from(ticket_id)).ok_or(RepairError::InvalidTicket(ticket_id))?;
    let mut rng = Random::new(mixed(seed, u64::from(ticket_id) + 1));

    let sec_tilt_arcmin = if ticket.faults.contains(FaultFlags::COLLIMATION_SECONDARY) {
        let (s, c) = sin_cos(rng.between(0.0, TAU));
        let mag = rng.between(6.5, 16.0);
        [c * mag, s * mag]
    } else {
        [0.0, 0.0]
    };

    let pri_tilt_arcmin = if ticket.faults.contains(FaultFlags::COLLIMATION_PRIMARY) {
        let (s, c) = sin_cos(rng.between(0.0, TAU));
        let mag = rng.between(5.5, 14.0);
        [c * mag, s * mag]
    } else {
        [0.0, 0.0]
    };

    let dust_level =
        if ticket.faults.contains(FaultFlags::DUSTY_MIRROR) { rng.between(0.55, 0.95) } else { 0.0 };

    let clip_pinch =
        if ticket.faults.contains(FaultFlags::PINCHED_CLIPS) { rng.between(0.55, 0.95) } else { 0.0 };

    let focuser_slip =
        if ticket.faults.contains(FaultFlags::LOOSE_FOCUSER) { rng.between(0.50, 0.95) } else { 0.0 };

    let eq_backlash_arcmin =
        if ticket.faults.contains(FaultFlags::EQ_BACKLASH) { rng.between(6.0, 14.0) } else { 0.0 };

    let finder_err_arcmin = if ticket.faults.contains(FaultFlags::FINDER_OFFSET) {
        let (s, c) = sin_cos(rng.between(0.0, TAU));
        // ~1.5 to 3.2 full-moon diameters (~45' to 96').
        let mag = rng.between(45.0, 96.0);
        [c * mag, s * mag]
    } else {
        [0.0, 0.0]
    };

    Ok(RepairJob {
        ticket_id: ticket.id,
        seed,
        customer_name: ticket.customer_name,
        tube_name: ticket.tube_name,
        complaint: ticket.complaint,
        focal_length_mm: ticket.focal_length_mm,
        primary_to_secondary_mm: ticket.primary_to_secondary_mm,
        faults: ticket.faults,
        sec_tilt_arcmin,
        pri_tilt_arcmin,
        dust_level,
        clip_pinch,
        focuser_slip,
        eq_backlash_arcmin,
        finder_err_arcmin,
        base_credits: ticket.base_credits,
        precision_bonus: ticket.precision_bonus,
        star_test_bonus: ticket.star_test_bonus,
        reputation_reward: ticket.reputation_reward,
    })
}

/// Deterministically builds a 3-ticket customer intake queue for a given shop seed and day
/// without repeating the same ticket twice on the same day.
pub fn daily_queue(shop_seed: u64, day: u16) -> [RepairJob; 3] {
    let mut rng = Random::new(mixed(shop_seed, u64::from(day).wrapping_mul(31) + 7));
    let mut pool = [0u8, 1, 2, 3, 4, 5, 6, 7];
    // Deterministic Fisher-Yates partial shuffle for 3 unique daily tickets.
    for i in 0..3 {
        let rem = COMMISSION_COUNT - i;
        let pick = i + ((rng.next_u64() as usize) % rem);
        pool.swap(i, pick);
    }
    let job_seed = mixed(shop_seed, u64::from(day) + 100);
    [
        generate_job(pool[0], job_seed).expect("pool index in 0..8"),
        generate_job(pool[1], job_seed).expect("pool index in 0..8"),
        generate_job(pool[2], job_seed).expect("pool index in 0..8"),
    ]
}

fn vec2_len(v: [f32; 2]) -> f32 {
    (v[0] * v[0] + v[1] * v[1]).sqrt()
}

fn clamp_disc(x: &mut f32, y: &mut f32, limit: f32) {
    let r = (*x * *x + *y * *y).sqrt();
    if r > limit {
        let s = limit / r;
        *x *= s;
        *y *= s;
    }
}

impl WorkshopState {
    /// Current commission stage.
    pub const fn stage(&self) -> JobStage {
        JobStage::from_u8(self.job_stage)
    }

    /// Current physical cradle / disassembly state.
    pub const fn cradle(&self) -> CradleState {
        CradleState::from_u8(self.cradle_state)
    }

    /// Active fault bitmask for the loaded customer commission.
    pub const fn active_faults(&self) -> FaultFlags {
        FaultFlags::from_bits(self.fault_mask)
    }

    /// Metadata for the currently loaded customer ticket, if any.
    pub fn active_ticket(&self) -> Option<&'static CustomerTicket> {
        CUSTOMER_TICKETS.get(usize::from(self.ticket_id))
    }

    /// Returns true if the player owns the specified workshop tool or observatory upgrade.
    pub const fn has_upgrade(&self, upgrade: UpgradeId) -> bool {
        (self.owned_upgrades & upgrade.bit()) != 0
    }

    pub const fn sec_tilt_arcmin(&self) -> [f32; 2] {
        [self.sec_tilt_x_arcmin, self.sec_tilt_y_arcmin]
    }

    pub const fn pri_tilt_arcmin(&self) -> [f32; 2] {
        [self.pri_tilt_x_arcmin, self.pri_tilt_y_arcmin]
    }

    pub const fn finder_err_arcmin(&self) -> [f32; 2] {
        [self.finder_err_x_arcmin, self.finder_err_y_arcmin]
    }

    pub const fn cell_bolts(&self) -> [f32; CELL_BOLT_COUNT] {
        [self.cell_bolt_0, self.cell_bolt_1, self.cell_bolt_2]
    }

    pub const fn sec_screws(&self) -> [f32; CELL_BOLT_COUNT] {
        [self.sec_screw_0, self.sec_screw_1, self.sec_screw_2]
    }

    pub const fn pri_knobs(&self) -> [f32; CELL_BOLT_COUNT] {
        [self.pri_knob_0, self.pri_knob_1, self.pri_knob_2]
    }

    pub fn sec_tilt_error_arcmin(&self) -> f32 {
        vec2_len(self.sec_tilt_arcmin())
    }

    pub fn pri_tilt_error_arcmin(&self) -> f32 {
        vec2_len(self.pri_tilt_arcmin())
    }

    pub fn finder_error_arcmin(&self) -> f32 {
        vec2_len(self.finder_err_arcmin())
    }

    /// True when all 3 rear mirror-cell retaining bolts are seated (`>= 0.95`).
    pub fn all_cell_bolts_tight(&self) -> bool {
        self.cell_bolts().iter().all(|&b| b >= CELL_BOLT_SEATED_THRESHOLD)
    }

    /// True when all 3 rear mirror-cell retaining bolts are backed out (`<= 0.05`).
    pub fn all_cell_bolts_removed(&self) -> bool {
        self.cell_bolts().iter().all(|&b| b <= CELL_BOLT_REMOVED_THRESHOLD)
    }

    /// True when both secondary and primary optical tilt errors sit strictly below `< 1.0'`.
    pub fn is_precision_collimated(&self) -> bool {
        self.sec_tilt_error_arcmin() < PRECISION_COLLIM_ARCMIN
            && self.pri_tilt_error_arcmin() < PRECISION_COLLIM_ARCMIN
    }

    // ---- 1. Customer repair commission intake --------------------------------------------------

    /// Accepts a customer ticket and places the telescope onto the shed workbench cradle.
    pub fn accept_job(&mut self, ticket_id: u8, seed: u64) -> Result<RepairJob, RepairError> {
        if self.stage() != JobStage::Idle {
            return Err(RepairError::JobAlreadyActive);
        }
        let job = generate_job(ticket_id, seed)?;
        self.job_seed = seed;
        self.ticket_id = job.ticket_id;
        self.fault_mask = job.faults.bits();
        self.focal_length_mm = job.focal_length_mm;
        self.primary_to_secondary_mm = job.primary_to_secondary_mm;

        self.sec_tilt_x_arcmin = job.sec_tilt_arcmin[0];
        self.sec_tilt_y_arcmin = job.sec_tilt_arcmin[1];
        self.pri_tilt_x_arcmin = job.pri_tilt_arcmin[0];
        self.pri_tilt_y_arcmin = job.pri_tilt_arcmin[1];
        self.dust_level = job.dust_level;
        self.clip_pinch = job.clip_pinch;
        self.focuser_slip = job.focuser_slip;
        self.eq_backlash_arcmin = job.eq_backlash_arcmin;
        self.finder_err_x_arcmin = job.finder_err_arcmin[0];
        self.finder_err_y_arcmin = job.finder_err_arcmin[1];

        self.cell_bolt_0 = 1.0;
        self.cell_bolt_1 = 1.0;
        self.cell_bolt_2 = 1.0;
        self.sec_screw_0 = 0.0;
        self.sec_screw_1 = 0.0;
        self.sec_screw_2 = 0.0;
        self.pri_knob_0 = 0.0;
        self.pri_knob_1 = 0.0;
        self.pri_knob_2 = 0.0;

        self.laser_inserted = false;
        self.laser_on = false;
        self.star_test_verified = false;
        self.last_star_test_asymmetry = 0.0;
        self.cradle_state = CradleState::TubeOnBench as u8;
        self.job_stage = JobStage::OnBench as u8;
        Ok(job)
    }

    // ---- 2. Workbench disassembly, cleaning, clip relief & mechanical tuning -------------------

    /// Adjusts one of the 3 rear mirror-cell retaining bolts (`0..3`) by `delta` (`-` unscrews,
    /// `+` tightens), clamped to `0.0..=1.0`.
    pub fn turn_cell_bolt(&mut self, bolt_index: usize, delta: f32) -> Result<f32, RepairError> {
        if !delta.is_finite() {
            return Err(RepairError::NonFiniteInput);
        }
        if self.stage() == JobStage::Idle {
            return Err(RepairError::NoActiveJob);
        }
        if self.cradle() == CradleState::PrimaryRemoved {
            return Err(RepairError::PrimaryMirrorRemoved);
        }
        if self.cradle() != CradleState::TubeOnBench {
            return Err(RepairError::TubeNotOnBench);
        }
        let slot = match bolt_index {
            0 => &mut self.cell_bolt_0,
            1 => &mut self.cell_bolt_1,
            2 => &mut self.cell_bolt_2,
            _ => return Err(RepairError::InvalidBoltIndex(bolt_index)),
        };
        *slot = (*slot + delta).clamp(0.0, 1.0);
        let updated = *slot;
        self.refresh_stage_after_bench_edit();
        Ok(updated)
    }

    /// Pulls the rear primary mirror cell out onto the workbench pad for cleaning or clip relief.
    /// Requires all 3 rear mirror-cell retaining bolts to be unscrewed (`<= 0.05`).
    pub fn remove_primary_mirror(&mut self) -> Result<(), RepairError> {
        if self.stage() == JobStage::Idle {
            return Err(RepairError::NoActiveJob);
        }
        if self.cradle() == CradleState::PrimaryRemoved {
            return Err(RepairError::PrimaryMirrorRemoved);
        }
        if self.cradle() != CradleState::TubeOnBench {
            return Err(RepairError::TubeNotOnBench);
        }
        for (idx, bolt) in self.cell_bolts().into_iter().enumerate() {
            if bolt > CELL_BOLT_REMOVED_THRESHOLD {
                return Err(RepairError::CellBoltsStillTight {
                    bolt_index: idx,
                    progress_pct: (bolt * 100.0).round() as u8,
                });
            }
        }
        self.laser_on = false;
        self.cradle_state = CradleState::PrimaryRemoved as u8;
        self.refresh_stage_after_bench_edit();
        Ok(())
    }

    /// Reinstalls the primary mirror cell into the rear of the optical tube.
    /// All 3 rear cell bolts remain loosened until tightened back to `>= 0.95`.
    pub fn reinstall_primary_mirror(&mut self) -> Result<(), RepairError> {
        if self.stage() == JobStage::Idle {
            return Err(RepairError::NoActiveJob);
        }
        if self.cradle() != CradleState::PrimaryRemoved {
            return Err(RepairError::PrimaryMirrorNotRemoved);
        }
        self.cradle_state = CradleState::TubeOnBench as u8;
        self.refresh_stage_after_bench_edit();
        Ok(())
    }

    /// Cleans pollen/dust haze off the removed primary mirror (`dust_level -> 0.0`).
    /// Owning [`UpgradeId::LensCleaningKit`] speeds cleaning by `1.5×`.
    pub fn clean_primary_mirror(&mut self, effort: f32) -> Result<f32, RepairError> {
        if !effort.is_finite() || effort < 0.0 {
            return Err(RepairError::NonFiniteInput);
        }
        if self.stage() == JobStage::Idle {
            return Err(RepairError::NoActiveJob);
        }
        if self.cradle() != CradleState::PrimaryRemoved {
            return Err(RepairError::PrimaryMirrorNotRemoved);
        }
        let mult = if self.has_upgrade(UpgradeId::LensCleaningKit) { 1.5 } else { 1.0 };
        self.dust_level = (self.dust_level - effort * mult).clamp(0.0, 1.0);
        Ok(self.dust_level)
    }

    /// Relieves over-tightened primary mirror retaining clips (`clip_pinch -> 0.0`) so a
    /// business card slides freely beneath each rubber clip, removing trefoil astigmatism.
    pub fn relieve_mirror_clips(&mut self, effort: f32) -> Result<f32, RepairError> {
        if !effort.is_finite() || effort < 0.0 {
            return Err(RepairError::NonFiniteInput);
        }
        if self.stage() == JobStage::Idle {
            return Err(RepairError::NoActiveJob);
        }
        if self.cradle() != CradleState::PrimaryRemoved {
            return Err(RepairError::PrimaryMirrorNotRemoved);
        }
        self.clip_pinch = (self.clip_pinch - effort).clamp(0.0, 1.0);
        Ok(self.clip_pinch)
    }

    /// Tightens the Crayford focuser friction pad (`focuser_slip -> 0.0`) so heavy 9 mm eyepieces
    /// hold focus without creeping. Owning [`UpgradeId::TorqueWrench`] speeds tuning by `1.5×`.
    pub fn tighten_focuser_tension(&mut self, effort: f32) -> Result<f32, RepairError> {
        if !effort.is_finite() || effort < 0.0 {
            return Err(RepairError::NonFiniteInput);
        }
        if self.stage() == JobStage::Idle {
            return Err(RepairError::NoActiveJob);
        }
        if self.cradle() != CradleState::TubeOnBench && self.cradle() != CradleState::PrimaryRemoved {
            return Err(RepairError::TubeNotOnBench);
        }
        let mult = if self.has_upgrade(UpgradeId::TorqueWrench) { 1.5 } else { 1.0 };
        self.focuser_slip = (self.focuser_slip - effort * mult).clamp(0.0, 1.0);
        self.refresh_stage_after_bench_edit();
        Ok(self.focuser_slip)
    }

    /// Tunes the equatorial RA worm-gear mesh (`eq_backlash_arcmin -> 0.0`).
    /// Owning [`UpgradeId::TorqueWrench`] speeds tuning by `1.5×`.
    pub fn tune_eq_backlash(&mut self, delta_arcmin: f32) -> Result<f32, RepairError> {
        if !delta_arcmin.is_finite() || delta_arcmin < 0.0 {
            return Err(RepairError::NonFiniteInput);
        }
        if self.stage() == JobStage::Idle {
            return Err(RepairError::NoActiveJob);
        }
        if self.cradle() != CradleState::TubeOnBench {
            return Err(RepairError::TubeNotOnBench);
        }
        let mult = if self.has_upgrade(UpgradeId::TorqueWrench) { 1.5 } else { 1.0 };
        self.eq_backlash_arcmin = (self.eq_backlash_arcmin - delta_arcmin * mult).max(0.0);
        self.refresh_stage_after_bench_edit();
        Ok(self.eq_backlash_arcmin)
    }

    /// Adjusts the finder scope alignment thumbscrews on the bench by `(dx_arcmin, dy_arcmin)`.
    pub fn align_finder_bench(&mut self, dx_arcmin: f32, dy_arcmin: f32) -> Result<[f32; 2], RepairError> {
        if !dx_arcmin.is_finite() || !dy_arcmin.is_finite() {
            return Err(RepairError::NonFiniteInput);
        }
        if self.stage() == JobStage::Idle {
            return Err(RepairError::NoActiveJob);
        }
        if self.cradle() != CradleState::TubeOnBench {
            return Err(RepairError::TubeNotOnBench);
        }
        self.finder_err_x_arcmin += dx_arcmin;
        self.finder_err_y_arcmin += dy_arcmin;
        clamp_disc(&mut self.finder_err_x_arcmin, &mut self.finder_err_y_arcmin, FINDER_MAX_ERR_ARCMIN);
        self.refresh_stage_after_bench_edit();
        Ok(self.finder_err_arcmin())
    }

    // ---- 3. Physical 1.25″ laser collimator & 120° 3-knob steering -----------------------------

    /// Inserts the physical 1.25″ laser collimator into the optical tube's focuser drawtube.
    pub fn insert_laser_collimator(&mut self) -> Result<(), RepairError> {
        if self.stage() == JobStage::Idle {
            return Err(RepairError::NoActiveJob);
        }
        if !self.has_upgrade(UpgradeId::LaserCollimator) {
            return Err(RepairError::MissingUpgrade(UpgradeId::LaserCollimator));
        }
        if self.cradle() == CradleState::PrimaryRemoved {
            return Err(RepairError::PrimaryMirrorRemoved);
        }
        if self.cradle() != CradleState::TubeOnBench {
            return Err(RepairError::TubeNotOnBench);
        }
        self.laser_inserted = true;
        Ok(())
    }

    /// Removes the 1.25″ laser collimator from the focuser and powers it off.
    pub fn remove_laser_collimator(&mut self) {
        self.laser_on = false;
        self.laser_inserted = false;
    }

    /// Switches the inserted 1.25″ laser collimator on or off.
    /// Switching on fails if the primary mirror cell has been removed from the tube.
    pub fn set_laser_on(&mut self, on: bool) -> Result<(), RepairError> {
        if !on {
            self.laser_on = false;
            return Ok(());
        }
        if self.stage() == JobStage::Idle {
            return Err(RepairError::NoActiveJob);
        }
        if self.cradle() == CradleState::PrimaryRemoved {
            return Err(RepairError::PrimaryMirrorRemoved);
        }
        if self.cradle() != CradleState::TubeOnBench {
            return Err(RepairError::TubeNotOnBench);
        }
        if !self.laser_inserted {
            return Err(RepairError::LaserNotInserted);
        }
        self.laser_on = true;
        Ok(())
    }

    /// Reads the live forward and return 1.25″ laser collimator hit positions on the primary
    /// center donut and the 45° bullseye target.
    pub fn current_laser_hits(&self) -> Result<LaserBeamHits, RepairError> {
        if self.stage() == JobStage::Idle {
            return Err(RepairError::NoActiveJob);
        }
        if self.cradle() == CradleState::PrimaryRemoved {
            return Err(RepairError::PrimaryMirrorRemoved);
        }
        if self.cradle() != CradleState::TubeOnBench {
            return Err(RepairError::TubeNotOnBench);
        }
        if !self.laser_inserted {
            return Err(RepairError::LaserNotInserted);
        }
        if !self.laser_on {
            return Err(RepairError::LaserNotOn);
        }
        Ok(laser_collimator_hits(
            self.sec_tilt_arcmin(),
            self.pri_tilt_arcmin(),
            self.focal_length_mm,
            self.primary_to_secondary_mm,
        ))
    }

    /// Turns one of the 3 secondary spider-vane tilt screws (`0, 1, 2` at `0°, 120°, 240°`)
    /// by `delta_turns`, steering the forward laser dot across the primary mirror's center donut.
    pub fn turn_secondary_screw(
        &mut self,
        screw_index: usize,
        delta_turns: f32,
    ) -> Result<[f32; 2], RepairError> {
        if !delta_turns.is_finite() {
            return Err(RepairError::NonFiniteInput);
        }
        if self.stage() == JobStage::Idle {
            return Err(RepairError::NoActiveJob);
        }
        if self.cradle() == CradleState::PrimaryRemoved {
            return Err(RepairError::PrimaryMirrorRemoved);
        }
        if self.cradle() != CradleState::TubeOnBench {
            return Err(RepairError::TubeNotOnBench);
        }
        let [c, s] = knob_direction(screw_index).ok_or(RepairError::InvalidKnobIndex(screw_index))?;
        let slot = match screw_index {
            0 => &mut self.sec_screw_0,
            1 => &mut self.sec_screw_1,
            2 => &mut self.sec_screw_2,
            _ => return Err(RepairError::InvalidKnobIndex(screw_index)),
        };
        let old = *slot;
        let next = (old + delta_turns).clamp(-KNOB_MAX_TRAVEL_TURNS, KNOB_MAX_TRAVEL_TURNS);
        let actual_delta = next - old;
        *slot = next;

        let step = (2.0 / 3.0) * SEC_SCREW_ARCMIN_PER_TURN * actual_delta;
        self.sec_tilt_x_arcmin += step * c;
        self.sec_tilt_y_arcmin += step * s;
        clamp_disc(&mut self.sec_tilt_x_arcmin, &mut self.sec_tilt_y_arcmin, MAX_MIRROR_TILT_ARCMIN);
        self.refresh_stage_after_bench_edit();
        Ok(self.sec_tilt_arcmin())
    }

    /// Turns one of the 3 rear primary mirror collimation knobs (`0, 1, 2` at `0°, 120°, 240°`,
    /// matching `workshop.pack::collim_knob`), steering the return laser dot into the 2 mm center
    /// pinhole on the 45° bullseye target.
    pub fn turn_primary_knob(
        &mut self,
        knob_index: usize,
        delta_turns: f32,
    ) -> Result<[f32; 2], RepairError> {
        if !delta_turns.is_finite() {
            return Err(RepairError::NonFiniteInput);
        }
        if self.stage() == JobStage::Idle {
            return Err(RepairError::NoActiveJob);
        }
        if self.cradle() == CradleState::PrimaryRemoved {
            return Err(RepairError::PrimaryMirrorRemoved);
        }
        if self.cradle() != CradleState::TubeOnBench {
            return Err(RepairError::TubeNotOnBench);
        }
        let [c, s] = knob_direction(knob_index).ok_or(RepairError::InvalidKnobIndex(knob_index))?;
        let slot = match knob_index {
            0 => &mut self.pri_knob_0,
            1 => &mut self.pri_knob_1,
            2 => &mut self.pri_knob_2,
            _ => return Err(RepairError::InvalidKnobIndex(knob_index)),
        };
        let old = *slot;
        let next = (old + delta_turns).clamp(-KNOB_MAX_TRAVEL_TURNS, KNOB_MAX_TRAVEL_TURNS);
        let actual_delta = next - old;
        *slot = next;

        let step = (2.0 / 3.0) * PRI_KNOB_ARCMIN_PER_TURN * actual_delta;
        self.pri_tilt_x_arcmin += step * c;
        self.pri_tilt_y_arcmin += step * s;
        clamp_disc(&mut self.pri_tilt_x_arcmin, &mut self.pri_tilt_y_arcmin, MAX_MIRROR_TILT_ARCMIN);
        self.refresh_stage_after_bench_edit();
        Ok(self.pri_tilt_arcmin())
    }

    /// Computes exact zero-piston corrective turns `(sec_screw_deltas, pri_knob_deltas)` that
    /// bring both secondary and primary optical axes to dead-center `(0, 0)`.
    pub fn suggest_collimation_turns(&self) -> ([f32; 3], [f32; 3]) {
        let sec = tilt_to_knobs_zero_piston(
            [-self.sec_tilt_x_arcmin, -self.sec_tilt_y_arcmin],
            SEC_SCREW_ARCMIN_PER_TURN,
        );
        let pri = tilt_to_knobs_zero_piston(
            [-self.pri_tilt_x_arcmin, -self.pri_tilt_y_arcmin],
            PRI_KNOB_ARCMIN_PER_TURN,
        );
        (sec, pri)
    }

    // ---- 4. Bench diagnostics, patio night star-test & next-day payout economy -----------------

    /// Evaluates every fault tolerance and hardware guard for the active bench commission.
    pub fn bench_diagnostics(&self) -> BenchDiagnostics {
        let active = self.active_faults();
        let hits = laser_collimator_hits(
            self.sec_tilt_arcmin(),
            self.pri_tilt_arcmin(),
            self.focal_length_mm,
            self.primary_to_secondary_mm,
        );

        let mut remaining = FaultFlags::NONE;
        if active.contains(FaultFlags::COLLIMATION_SECONDARY) && !hits.sec_aligned {
            remaining = remaining.union(FaultFlags::COLLIMATION_SECONDARY);
        }
        if active.contains(FaultFlags::COLLIMATION_PRIMARY) && !hits.fully_collimated {
            remaining = remaining.union(FaultFlags::COLLIMATION_PRIMARY);
        }
        if active.contains(FaultFlags::DUSTY_MIRROR) && self.dust_level > DUST_PASS_TOLERANCE {
            remaining = remaining.union(FaultFlags::DUSTY_MIRROR);
        }
        if active.contains(FaultFlags::PINCHED_CLIPS) && self.clip_pinch > CLIP_PINCH_PASS_TOLERANCE {
            remaining = remaining.union(FaultFlags::PINCHED_CLIPS);
        }
        if active.contains(FaultFlags::LOOSE_FOCUSER) && self.focuser_slip > FOCUSER_SLIP_PASS_TOLERANCE {
            remaining = remaining.union(FaultFlags::LOOSE_FOCUSER);
        }
        if active.contains(FaultFlags::EQ_BACKLASH) && self.eq_backlash_arcmin > EQ_BACKLASH_PASS_ARCMIN {
            remaining = remaining.union(FaultFlags::EQ_BACKLASH);
        }
        if active.contains(FaultFlags::FINDER_OFFSET) && self.finder_error_arcmin() > FINDER_PASS_ARCMIN {
            remaining = remaining.union(FaultFlags::FINDER_OFFSET);
        }

        let all_faults_fixed = remaining.is_empty();
        let primary_installed =
            self.cradle() != CradleState::PrimaryRemoved && self.cradle() != CradleState::Empty;
        let bolts_secured = self.all_cell_bolts_tight();
        let laser_removed = !self.laser_inserted;
        let precision_collimated = self.is_precision_collimated();
        let ready_for_star_test =
            self.stage() != JobStage::Idle && all_faults_fixed && primary_installed && bolts_secured;

        BenchDiagnostics {
            remaining_faults: remaining,
            all_faults_fixed,
            primary_installed,
            bolts_secured,
            laser_removed,
            precision_collimated,
            ready_for_star_test,
        }
    }

    fn refresh_stage_after_bench_edit(&mut self) {
        if self.stage() == JobStage::Idle {
            return;
        }
        self.star_test_verified = false;
        let diag = self.bench_diagnostics();
        self.job_stage =
            if diag.ready_for_star_test { JobStage::ReadyForStarTest as u8 } else { JobStage::OnBench as u8 };
    }

    /// Carries the repaired telescope from the shed workbench out to the observing patio for
    /// night star-test verification. Requires all bench faults fixed, all 3 rear cell bolts
    /// tightened, and the 1.25″ laser collimator removed from the focuser.
    pub fn take_to_patio_for_star_test(&mut self) -> Result<(), RepairError> {
        if self.stage() == JobStage::Idle {
            return Err(RepairError::NoActiveJob);
        }
        if self.cradle() == CradleState::PrimaryRemoved {
            return Err(RepairError::PrimaryMirrorRemoved);
        }
        for (idx, bolt) in self.cell_bolts().into_iter().enumerate() {
            if bolt < CELL_BOLT_SEATED_THRESHOLD {
                return Err(RepairError::CellBoltsNotTight {
                    bolt_index: idx,
                    progress_pct: (bolt * 100.0).round() as u8,
                });
            }
        }
        let diag = self.bench_diagnostics();
        if !diag.all_faults_fixed {
            return Err(RepairError::BenchRepairsIncomplete(diag.remaining_faults));
        }
        if self.laser_inserted {
            return Err(RepairError::LaserStillInserted);
        }
        self.job_stage = JobStage::ReadyForStarTest as u8;
        self.cradle_state = CradleState::OnPatioForStarTest as u8;
        Ok(())
    }

    /// Returns the tube from the observing patio back onto the shed workbench for touch-ups.
    pub fn return_tube_to_bench(&mut self) -> Result<(), RepairError> {
        if self.stage() == JobStage::Idle {
            return Err(RepairError::NoActiveJob);
        }
        if self.cradle() != CradleState::OnPatioForStarTest {
            return Err(RepairError::NotOnPatio);
        }
        self.cradle_state = CradleState::TubeOnBench as u8;
        Ok(())
    }

    /// Performs a real patio night Airy/defocus star-test on a bright star (`alt >= 25°`,
    /// high power `>= 100×`, focus within `±0.35 mm`). Passing marks `VerifiedReadyForReturn`.
    pub fn verify_star_test(
        &mut self,
        is_night: bool,
        star_alt_deg: f32,
        magnification: f32,
        focus_error_mm: f32,
        seeing_arcsec: f32,
    ) -> Result<StarTestReport, RepairError> {
        if !star_alt_deg.is_finite()
            || !magnification.is_finite()
            || !focus_error_mm.is_finite()
            || !seeing_arcsec.is_finite()
        {
            return Err(RepairError::NonFiniteInput);
        }
        if self.stage() == JobStage::Idle {
            return Err(RepairError::NoActiveJob);
        }
        if self.cradle() != CradleState::OnPatioForStarTest {
            return Err(RepairError::NotOnPatio);
        }
        let diag = self.bench_diagnostics();
        if !diag.ready_for_star_test {
            return Err(RepairError::BenchRepairsIncomplete(diag.remaining_faults));
        }
        if !is_night {
            return Err(RepairError::StarTestRequiresNight);
        }
        if star_alt_deg < STAR_TEST_MIN_ALT_DEG {
            return Err(RepairError::StarTestTooLow { alt_deg: star_alt_deg });
        }
        if magnification < STAR_TEST_MIN_MAGNIFICATION {
            return Err(RepairError::StarTestLowPower { magnification });
        }
        if focus_error_mm.abs() > STAR_TEST_MAX_FOCUS_ERR_MM {
            return Err(RepairError::StarTestOutOfFocus { focus_error_mm });
        }

        let coma = 0.055 * (self.sec_tilt_error_arcmin() + self.pri_tilt_error_arcmin());
        let trefoil = 0.65 * self.clip_pinch;
        let scatter = 0.40 * self.dust_level;
        let seeing_noise = (seeing_arcsec - 1.2).max(0.0) * 0.015;
        let airy_asymmetry = coma + trefoil + scatter + seeing_noise;
        self.last_star_test_asymmetry = airy_asymmetry;

        if airy_asymmetry > STAR_TEST_MAX_ASYMMETRY {
            let reason = if trefoil >= coma && trefoil >= scatter {
                "trefoil diffraction spikes from pinched mirror clips"
            } else if scatter >= coma {
                "hazy scatter halo from dusty mirror coating"
            } else {
                "off-axis coma flaring from residual mirror tilt"
            };
            return Err(RepairError::StarTestAsymmetric { asymmetry: airy_asymmetry, reason });
        }

        self.star_test_verified = true;
        self.job_stage = JobStage::VerifiedReadyForReturn as u8;
        Ok(StarTestReport {
            star_alt_deg,
            magnification,
            airy_asymmetry,
            precision_collimated: self.is_precision_collimated(),
            passed: true,
        })
    }

    /// True when the active job qualifies for its high-precision bonus:
    /// - Collimation commissions require both secondary & primary mirror tilts `< 1.0'`.
    /// - Non-collimation commissions (e.g. refractor + EQ mount) require tight finder `< 1.5'`,
    ///   EQ worm backlash `< 0.5'`, and focuser slip `< 0.05`.
    pub fn earns_precision_bonus(&self) -> bool {
        let diag = self.bench_diagnostics();
        if !diag.ready_for_star_test {
            return false;
        }
        let active = self.active_faults();
        if active.intersects(FaultFlags::COLLIMATION_SECONDARY.union(FaultFlags::COLLIMATION_PRIMARY)) {
            self.is_precision_collimated()
        } else {
            self.finder_error_arcmin() < 1.5
                && self.eq_backlash_arcmin < 0.5
                && self.focuser_slip < FOCUSER_SLIP_PASS_TOLERANCE
        }
    }

    /// Previews the payout breakdown for the currently active commission.
    pub fn preview_payout(&self) -> Result<PayoutReceipt, RepairError> {
        let ticket = self.active_ticket().ok_or(RepairError::NoActiveJob)?;
        let precision_bonus = if self.earns_precision_bonus() { ticket.precision_bonus } else { 0 };
        let star_test_bonus = if self.star_test_verified { ticket.star_test_bonus } else { 0 };
        let total_credits = ticket.base_credits + precision_bonus + star_test_bonus;
        Ok(PayoutReceipt {
            ticket_id: ticket.id,
            base_credits: ticket.base_credits,
            precision_bonus,
            star_test_bonus,
            total_credits,
            reputation_gain: ticket.reputation_reward,
            day_completed: self.day.saturating_add(1),
        })
    }

    /// Advances to the next day, returns the star-test-verified telescope to the customer,
    /// deposits credits + bonuses into the workshop wallet, updates reputation & completed job
    /// count, and clears the workbench for the next commission.
    pub fn complete_return_and_pay(&mut self) -> Result<PayoutReceipt, RepairError> {
        match self.stage() {
            JobStage::Idle => return Err(RepairError::NoActiveJob),
            JobStage::OnBench => {
                return Err(RepairError::BenchRepairsIncomplete(self.bench_diagnostics().remaining_faults));
            }
            JobStage::ReadyForStarTest => return Err(RepairError::StarTestRequired),
            JobStage::VerifiedReadyForReturn => {}
        }

        let receipt = self.preview_payout()?;
        self.credits = self.credits.saturating_add(receipt.total_credits);
        self.completed_jobs = self.completed_jobs.saturating_add(1);
        self.reputation = self.reputation.saturating_add(receipt.reputation_gain);
        self.day = self.day.saturating_add(1);

        // Clear bench state back to Idle.
        self.ticket_id = NO_ACTIVE_TICKET;
        self.job_seed = 0;
        self.fault_mask = 0;
        self.sec_tilt_x_arcmin = 0.0;
        self.sec_tilt_y_arcmin = 0.0;
        self.pri_tilt_x_arcmin = 0.0;
        self.pri_tilt_y_arcmin = 0.0;
        self.dust_level = 0.0;
        self.clip_pinch = 0.0;
        self.focuser_slip = 0.0;
        self.eq_backlash_arcmin = 0.0;
        self.finder_err_x_arcmin = 0.0;
        self.finder_err_y_arcmin = 0.0;
        self.cell_bolt_0 = 1.0;
        self.cell_bolt_1 = 1.0;
        self.cell_bolt_2 = 1.0;
        self.sec_screw_0 = 0.0;
        self.sec_screw_1 = 0.0;
        self.sec_screw_2 = 0.0;
        self.pri_knob_0 = 0.0;
        self.pri_knob_1 = 0.0;
        self.pri_knob_2 = 0.0;
        self.laser_inserted = false;
        self.laser_on = false;
        self.star_test_verified = false;
        self.cradle_state = CradleState::Empty as u8;
        self.job_stage = JobStage::Idle as u8;

        Ok(receipt)
    }

    /// Purchases a Workshop Tool or Personal Observatory Gear upgrade using earned credits.
    /// Returns the remaining credit balance on success.
    pub fn buy_upgrade(&mut self, upgrade: UpgradeId) -> Result<u32, RepairError> {
        if self.has_upgrade(upgrade) {
            return Err(RepairError::AlreadyOwned(upgrade));
        }
        let cost = upgrade.cost();
        if self.credits < cost {
            return Err(RepairError::InsufficientCredits {
                needed: cost - self.credits,
                cost,
                have: self.credits,
            });
        }
        self.credits -= cost;
        self.owned_upgrades |= upgrade.bit();
        Ok(self.credits)
    }
}
