//! Wire format for the private yard. Only revealed correspondence belongs here.
use crate::optics_sim::{self, RigOptics};
use crate::repair_sim::{self, LaserBeamHits};
use das_entity::{Entity, World, component};

/// Post foot on the lawn east of the stepping stones, opening toward the path.
pub const MAILBOX: das_math::Vec3 = das_math::Vec3::new(0.68, 0., -4.94);
pub const PAST_RETURN: u64 = 16;

pub const WORKSHOP: u8 = 0;
pub const SETUP: u8 = 1;
pub const OBSERVING: u8 = 2;
pub const CLOSING: u8 = 3;

pub const MAYA: u8 = 1;
pub const ACTIVE: u8 = 1;
pub const SIGNED: u8 = 2;
pub const UNREAD: u8 = 1;
pub const OPENED: u64 = 1;
pub const RETURNED: u64 = 2;
pub const PAID: u64 = 4;
pub const BONUS: u64 = 8;
pub const PARCEL_READY: u8 = 128;
pub const HEADLAMP: u16 = 1;
pub const TORCH: u16 = 2;
pub const COMPASS: u16 = 4;
pub const LENT_LASER: u8 = 1;
pub const INSERTED: u8 = 1;
pub const POWERED: u8 = 2;
/// Lower bits identify the bright star inspected through rings (one-based).
pub const REFOCUSED: u8 = 128;

component! {
    pub struct Campaign: owner {
        night_unix_s: u64 = 0,
        owned_parts: u64 = 0,
        facts: u64 = 0,
        cash: u32 = 0,
        seed: u32 = 0,
        trust: u16 = 0,
        evening: u16 = 0,
        tools: u16 = 0,
        chapter: u8 = 0,
        phase: u8 = WORKSHOP,
        sky_events: u8 = 0,
        sites: u8 = 0,
        loans: u8 = 0,
        job: u8 = 0,
        job_stage: u8 = 0,
        mailbox_state: u8 = 0,
        /// Stable nonzero part ID, with PARCEL_READY set on delivery.
        parcel: u8 = 0,
        spare: u8 = 0,
    }

    pub struct Customer: nearby {
        job: u8 = 0,
        state: u8 = 0,
        spare: u16 = 0,
    }

    /// Screw travel in revolutions, net primary tilt in arcminutes (including
    /// impact displacement), finder offset in radians. No diagnosis flags.
    pub struct TubeCondition: nearby {
        pri_0: f32 = 0.,
        pri_1: f32 = 0.,
        pri_2: f32 = 0.,
        sec_0: f32 = 0.,
        sec_1: f32 = 0.,
        sec_2: f32 = 0.,
        collim_x: f32 = 0.,
        collim_y: f32 = 0.,
        finder_x: f32 = optics_sim::INIT_FINDER_X_RAD,
        finder_y: f32 = optics_sim::INIT_FINDER_Y_RAD,
        dust: f32 = 0.,
        clip_pinch: f32 = 0.,
        focuser_slip: f32 = 0.,
        dew: f32 = 0.,
        mirror_delta_c: f32 = optics_sim::SHED_WARM_DELTA_C,
        tech_tier: u8 = 0,
        laser: u8 = 0,
        spare: u16 = 0,
    }

    pub struct LogPage: owner {
        unix_s: u64 = 0,
        tube: u32 = 0,
        eyepiece: u32 = 0,
        power: f32 = 0.,
        sqm: f32 = 0.,
        target: u16 = 0,
        evening: u16 = 0,
        site: u8 = 0,
        filter: u8 = 0,
        barlow: bool = false,
        diagonal: bool = false,
    }
}

pub fn campaign(world: &World) -> Option<(Entity, Campaign)> {
    let id = world.only::<Campaign>()?;
    Some((id, *world.get(id)?))
}

impl Campaign {
    pub fn owns(self, part: u32) -> bool {
        part < 64 && self.owned_parts & (1 << part) != 0
    }
}

impl TubeCondition {
    pub fn primary(self) -> [f32; 3] {
        [self.pri_0, self.pri_1, self.pri_2]
    }

    pub fn error_arcmin(self) -> f32 {
        (self.collim_x * self.collim_x + self.collim_y * self.collim_y).sqrt()
    }

    pub fn laser_hits(self) -> LaserBeamHits {
        let secondary = repair_sim::knobs_to_tilt_arcmin(
            [self.sec_0, self.sec_1, self.sec_2],
            repair_sim::SEC_SCREW_ARCMIN_PER_TURN,
        );
        repair_sim::laser_collimator_hits(
            secondary,
            [self.collim_x, self.collim_y],
            crate::items::BIG_TUB_FOCAL_MM,
            1020.,
        )
    }

    /// Project onto the existing active-view cache. Never infer tube identity from a part ID.
    pub fn project(self, optics: &mut RigOptics) {
        self.project_primary(optics);
        optics.finder_x_rad = self.finder_x;
        optics.finder_y_rad = self.finder_y;
        optics.dew_fraction = self.dew;
        optics.mirror_delta_c = self.mirror_delta_c;
    }

    /// A Free Play mirror adjustment must leave the rig's environment and finder alone.
    pub(crate) fn project_primary(self, optics: &mut RigOptics) {
        optics.collim_x_arcmin = self.collim_x;
        optics.collim_y_arcmin = self.collim_y;
        [optics.collim_knob_0, optics.collim_knob_1, optics.collim_knob_2] =
            self.primary().map(|t| (f32::from(optics_sim::COLLIM_KNOB_ZERO) + t * 8.).round() as u8);
    }

    /// Use the same 0.9 arcminute eighth-turn and thread limits as the physical Dob.
    pub fn turn_primary(&mut self, knob: usize, clockwise: bool) -> bool {
        let mut view = RigOptics::default();
        self.project_primary(&mut view);
        if !view.turn_collim_knob(knob, clockwise) {
            return false;
        }
        self.collim_x = view.collim_x_arcmin;
        self.collim_y = view.collim_y_arcmin;
        [self.pri_0, self.pri_1, self.pri_2] = std::array::from_fn(|k| view.collim_knob_turns(k));
        true
    }
}

pub const CATALOGUE: [(u32, u32); 3] = [
    (crate::items::PART_FILTER_MOON, 30),
    (crate::items::PART_EYEPIECE_13, 75),
    (crate::items::PART_BARLOW_2X, 110),
];

pub const LETTER: &str = "The Big Tub in the cradle is yours. The laser is mine. Borrow it as long as you like. Try one rear knob at a time and watch the red dot. If it wanders, turn back. And don't forget the red headlamp! — Margit";
pub const TAG: &str = "Maya Lin · Borealis Big Tub 8″ · $180\nAfter the ride home, bright stars grew little wings. Could you get them round again?\nMargit's note · For an extra $60, make it precise and check it on a bright star above 25°. Use the 9 mm, centre Vega, rack out to see the rings, then focus again.";

impl Campaign {
    pub fn mail(self) -> &'static str {
        if self.facts & BONUS != 0 {
            "Maya tucked $240 in the envelope. She says Vega is a pinprick again. You took it outside and checked. I like that. Order something for your own scope. — M"
        } else if self.facts & PAID != 0 {
            "Maya sent $180. The view is usable again. Next time, bring the dot right into the hole and check the rings on a bright star. The order slip is yours. — M"
        } else if self.facts & RETURNED != 0 {
            "Maya still sees a tail on bright stars. I left your settings alone. Watch the return dot as you move one rear knob a single click. If it moves away from the hole, reverse it. Try again tonight. — M"
        } else {
            LETTER
        }
    }
}
