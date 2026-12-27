//! Multi-switch house and yard light pollution, observer dark adaptation,
//! 7 interactive doors, and 7 deterministic Easter egg house toys.

use das_entity::{World, component};
use das_math::{Vec3, exp, sin};
use std::f32::consts::{PI, TAU};

/// Player spawns inside the brightly lit living room facing the glazed back double doors and yard.
pub const PLAYER_SPAWN: Vec3 = Vec3::new(-1.8, 0.36, -12.0);
/// Initial yaw facing south (`+Z`) toward the glazed back double doors and yard.
pub const PLAYER_SPAWN_YAW: f32 = std::f32::consts::PI;

pub const LIGHT_PORCH: u32 = 1 << 0;
pub const LIGHT_STRINGS: u32 = 1 << 1;
pub const LIGHT_LIVING: u32 = 1 << 2;
pub const LIGHT_KITCHEN: u32 = 1 << 3;
pub const LIGHT_DEN: u32 = 1 << 4;
pub const LIGHT_BED: u32 = 1 << 5;
pub const LIGHT_BATH: u32 = 1 << 6;
pub const LIGHT_ALL: u32 = 0x7F;

pub const SHED_OFF: u32 = 0;
pub const SHED_RED: u32 = 1;
pub const SHED_WHITE: u32 = 2;

/// Stray-light weights matching `/tmp/telescope-ref/src/world/house.ts` and `sky/light.ts`.
pub const STRAY_WEIGHTS: [(u32, f32); 7] = [
    (LIGHT_PORCH, 0.30),
    (LIGHT_STRINGS, 0.27),
    (LIGHT_LIVING, 0.20),
    (LIGHT_KITCHEN, 0.14),
    (LIGHT_DEN, 0.05),
    (LIGHT_BED, 0.05),
    (LIGHT_BATH, 0.04),
];

pub const SHED_STRAY_OPEN: f32 = 0.25;
pub const SHED_STRAY_CLOSED: f32 = 0.04;
pub const ADAPT_RECOVERY_SECS: f32 = 60.0;
pub const ADAPT_BLEACH_RATE: f32 = 1.5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Zone {
    Living,
    Kitchen,
    Bed,
    Bath,
    Den,
    Deck,
    Shed,
    Yard,
}

/// Classify a world position into its interior room, deck, shed, or open yard.
pub fn zone_at(pos: Vec3) -> Zone {
    if pos.x > -8.0 && pos.x < 6.4 && pos.z > -18.0 && pos.z < -10.0 {
        if pos.z > -14.0 {
            if pos.x < 1.2 { Zone::Living } else { Zone::Kitchen }
        } else if pos.x < -2.2 {
            Zone::Bed
        } else if pos.x < 0.8 {
            Zone::Bath
        } else {
            Zone::Den
        }
    } else if pos.x > -6.0 && pos.x < 4.4 && pos.z >= -10.0 && pos.z < -6.05 {
        Zone::Deck
    } else if pos.x > 5.9 && pos.x < 11.2 && pos.z > -3.2 && pos.z < 1.8 {
        Zone::Shed
    } else {
        Zone::Yard
    }
}

#[derive(Clone, Copy, Debug)]
pub struct SwitchSpec {
    pub bit: u32,
    pub label: &'static str,
    pub at: Vec3,
    pub normal: Vec3,
}

const fn sw(bit: u32, label: &'static str, x: f32, wall: f32, nz: f32) -> SwitchSpec {
    SwitchSpec { bit, label, at: Vec3::new(x, 1.48, wall + nz * 0.006), normal: Vec3::new(0.0, 0.0, nz) }
}

/// Unified 1-to-1 with `yard::SWITCHES` (indices `0..7`, bits `1 << i`).
/// The independent 3-way shed switch (`yard::SHED_SWITCH`) uses index `7`.
pub const SWITCHES: [SwitchSpec; 7] = [
    sw(LIGHT_PORCH, "porch lights", 0.22, -10.16, -1.0),
    sw(LIGHT_STRINGS, "string lights", 0.36, -10.16, -1.0),
    sw(LIGHT_LIVING, "living room lamps", 0.08, -10.16, -1.0),
    sw(LIGHT_KITCHEN, "kitchen lights", 2.68, -13.94, 1.0),
    sw(LIGHT_DEN, "den light", 1.32, -14.06, -1.0),
    sw(LIGHT_BED, "bedroom lamps", -3.88, -14.06, -1.0),
    sw(LIGHT_BATH, "bathroom light", -1.38, -14.06, -1.0),
];

pub const SHED_SWITCH_INDEX: u8 = 7;

pub const DOOR_SHED_L: usize = 0;
pub const DOOR_SHED_R: usize = 1;
pub const DOOR_BACK_L: usize = 2;
pub const DOOR_BACK_R: usize = 3;
pub const DOOR_BED: usize = 4;
pub const DOOR_BATH: usize = 5;
pub const DOOR_DEN: usize = 6;
pub const DOOR_COUNT: usize = 7;

/// Defaults: back double doors closed (`0`), shed and interior room doors open (`1`).
pub const DOORS_DEFAULT_BITS: u32 =
    (1 << DOOR_SHED_L) | (1 << DOOR_SHED_R) | (1 << DOOR_BED) | (1 << DOOR_BATH) | (1 << DOOR_DEN);
pub const DOOR_SPEED: f32 = 2.6;

#[derive(Clone, Copy, Debug)]
pub struct DoorSpec {
    pub index: usize,
    pub name: &'static str,
    pub hinge: Vec3,
    pub width: f32,
    pub swing_rad: f32,
}

const fn door(index: usize, name: &'static str, hinge: [f32; 3], width: f32, swing_rad: f32) -> DoorSpec {
    DoorSpec { index, name, hinge: Vec3::new(hinge[0], hinge[1], hinge[2]), width, swing_rad }
}

pub const DOORS: [DoorSpec; DOOR_COUNT] = [
    door(DOOR_SHED_L, "left shed door", [6.02, 0.045, -1.65], 0.95, -1.89),
    door(DOOR_SHED_R, "right shed door", [6.02, 0.045, 0.25], 0.95, 1.89),
    door(DOOR_BACK_L, "left back door", [-1.846, 0.375, -10.09], 0.84, -1.50),
    door(DOOR_BACK_R, "right back door", [-0.154, 0.375, -10.09], 0.84, 1.50),
    door(DOOR_BED, "bedroom door", [-2.77, 0.36, -14.07], 0.86, 1.72),
    door(DOOR_BATH, "bathroom door", [-0.27, 0.36, -14.07], 0.86, 1.72),
    door(DOOR_DEN, "den door", [2.43, 0.36, -14.07], 0.86, 1.72),
];

pub const TOY_VINYL: usize = 0;
pub const TOY_BELL: usize = 1;
pub const TOY_KEYS: usize = 2;
pub const TOY_MILL: usize = 3;
pub const TOY_TIMER: usize = 4;
pub const TOY_TIN: usize = 5;
pub const TOY_CUCKOO: usize = 6;
pub const TOY_COUNT: usize = 7;

pub const BELL_DURATION: f32 = 0.24;
pub const KEYS_DURATION: f32 = 2.0;
pub const MILL_DURATION: f32 = 1.2;
pub const TIMER_DURATION: f32 = 5.3;
pub const CUCKOO_DURATION: f32 = 1.6;
pub const VINYL_RAD_PER_SEC: f32 = TAU * (100.0 / 3.0) / 60.0;

#[derive(Clone, Copy, Debug)]
pub struct ToySpec {
    pub index: usize,
    pub name: &'static str,
    pub at: Vec3,
}

const fn toy(index: usize, name: &'static str, at: [f32; 3]) -> ToySpec {
    ToySpec { index, name, at: Vec3::new(at[0], at[1], at[2]) }
}

pub const TOYS: [ToySpec; TOY_COUNT] = [
    toy(TOY_VINYL, "record player", [-2.565, 1.099, -10.445]),
    toy(TOY_BELL, "desk bell", [0.44, 1.178, -13.75]),
    toy(TOY_KEYS, "front door keys", [-7.752, 1.99, -11.95]),
    toy(TOY_MILL, "coffee mill", [3.163, 1.27, -12.43]),
    toy(TOY_TIMER, "kitchen timer", [3.362, 1.27, -12.34]),
    toy(TOY_TIN, "biscuit tin", [4.14, 1.27, -12.48]),
    toy(TOY_CUCKOO, "cuckoo clock", [3.25, 1.946, -13.856]),
];

component! {
    /// Replicated light switches, shed lamp mode, observer dark adaptation, and night clock.
    pub struct HouseLights: nearby {
        mask: u32 = LIGHT_ALL,
        shed_mode: u32 = SHED_WHITE,
        adapt: f32 = 0.15,
        elapsed: f32 = 0.0,
    }

    /// Replicated state and smooth open fractions (`0.0..=1.0`) for all 7 doors.
    pub struct HouseDoors: nearby {
        target_bits: u32 = DOORS_DEFAULT_BITS,
        open_shed_l: f32 = 1.0,
        open_shed_r: f32 = 1.0,
        open_back_l: f32 = 0.0,
        open_back_r: f32 = 0.0,
        open_bed: f32 = 1.0,
        open_bath: f32 = 1.0,
        open_den: f32 = 1.0,
    }

    /// Replicated animation state for all 7 interactive house Easter egg toys.
    pub struct HouseToys: nearby {
        vinyl_angle: f32 = 0.0,
        tonearm: f32 = 0.0,
        bell_t: f32 = 0.0,
        keys_t: f32 = 0.0,
        mill_t: f32 = 0.0,
        timer_t: f32 = 0.0,
        tin_lid: f32 = 0.0,
        cuckoo_t: f32 = 0.0,
        vinyl_playing: bool = false,
        tin_open: bool = false,
        spare: u16 = 0,
    }
    /// Server-only tag linking a dynamic door collider entity to its `yard::DOORS` index.
    pub struct DoorLeaf {
        index: u32 = 0,
    }
}

pub fn register(world: &mut World) {
    world.register::<HouseLights>();
    world.register::<HouseDoors>();
    world.register::<HouseToys>();
    world.register::<DoorLeaf>();
}

impl HouseLights {
    pub fn is_on(self, bit: u32) -> bool {
        self.mask & bit != 0
    }

    pub fn toggle_light(&mut self, bit: u32) {
        self.mask ^= bit & LIGHT_ALL;
    }

    pub fn set_light(&mut self, bit: u32, on: bool) {
        if on {
            self.mask |= bit & LIGHT_ALL;
        } else {
            self.mask &= !(bit & LIGHT_ALL);
        }
    }

    pub fn cycle_shed_mode(&mut self) {
        self.shed_mode = match self.shed_mode {
            SHED_WHITE => SHED_RED,
            SHED_RED => SHED_OFF,
            _ => SHED_WHITE,
        };
    }

    /// Total local stray light polluting the observing sky.
    pub fn stray_lamps(self, shed_doors_closed: bool) -> f32 {
        let mut total = 0.0;
        for (bit, weight) in STRAY_WEIGHTS {
            if self.mask & bit != 0 {
                total += weight;
            }
        }
        if self.shed_mode == SHED_WHITE {
            total += if shed_doors_closed { SHED_STRAY_CLOSED } else { SHED_STRAY_OPEN };
        }
        total
    }

    /// Total local stray light polluting the observing sky, incorporating `HouseLife` window
    /// curtains (85% attenuation for Living Room, Bedroom, and Den when drawn shut), open kitchen
    /// fridge light, and temporary neighbor motion-sensor floodlight glare.
    pub fn stray_lamps_with_life(self, shed_doors_closed: bool, life: &crate::house_life::HouseLife) -> f32 {
        let mut total = 0.0;
        for (bit, weight) in STRAY_WEIGHTS {
            if self.mask & bit != 0 && !matches!(bit, LIGHT_LIVING | LIGHT_BED | LIGHT_DEN) {
                total += weight;
            }
        }
        total += life.attenuated_indoor_stray_lamps(
            self.is_on(LIGHT_LIVING),
            self.is_on(LIGHT_BED),
            self.is_on(LIGHT_DEN),
        );
        if self.shed_mode == SHED_WHITE {
            total += if shed_doors_closed { SHED_STRAY_CLOSED } else { SHED_STRAY_OPEN };
        }
        total + life.total_extra_stray_lamps()
    }

    /// Instantaneous white-light exposure (`0.0..=1.0`) at `pos`.
    pub fn white_exposure_at(self, pos: Vec3, shed_doors_closed: bool) -> f32 {
        match zone_at(pos) {
            Zone::Living => {
                if self.is_on(LIGHT_LIVING) {
                    1.0
                } else if self.is_on(LIGHT_KITCHEN) {
                    0.35
                } else {
                    0.0
                }
            }
            Zone::Kitchen => {
                if self.is_on(LIGHT_KITCHEN) {
                    1.0
                } else if self.is_on(LIGHT_LIVING) {
                    0.35
                } else {
                    0.0
                }
            }
            Zone::Bed => {
                if self.is_on(LIGHT_BED) {
                    1.0
                } else {
                    0.0
                }
            }
            Zone::Bath => {
                if self.is_on(LIGHT_BATH) {
                    1.0
                } else {
                    0.0
                }
            }
            Zone::Den => {
                if self.is_on(LIGHT_DEN) {
                    1.0
                } else {
                    0.0
                }
            }
            Zone::Deck => {
                let mut e: f32 = 0.0;
                if self.is_on(LIGHT_PORCH) {
                    e = e.max(0.85);
                }
                if self.is_on(LIGHT_STRINGS) {
                    e = e.max(0.45);
                }
                if self.is_on(LIGHT_LIVING) || self.is_on(LIGHT_KITCHEN) {
                    e = e.max(0.15);
                }
                e
            }
            Zone::Shed => {
                if self.shed_mode == SHED_WHITE {
                    1.0
                } else {
                    0.0
                }
            }
            Zone::Yard => {
                let mut e: f32 = if self.is_on(LIGHT_STRINGS) { 0.45 } else { 0.0 };
                if self.shed_mode == SHED_WHITE
                    && !shed_doors_closed
                    && pos.x > 3.5
                    && pos.x <= 5.9
                    && pos.z > -2.4
                    && pos.z < 1.0
                {
                    e = e.max(0.35);
                }
                e
            }
        }
    }

    /// White light rapidly degrades `adapt` toward `1.0 - 0.85 * exposure`; dark/red light recovers to `1.0` over ~60 s.
    pub fn tick_adaptation(&mut self, pos: Vec3, shed_doors_closed: bool, dt: f32) {
        self.tick_adaptation_with_extra(pos, shed_doors_closed, 0.0, dt);
    }

    /// Same as [`Self::tick_adaptation`], incorporating additional white-light exposure (e.g. wearable white headlamp).
    pub fn tick_adaptation_with_extra(
        &mut self,
        pos: Vec3,
        shed_doors_closed: bool,
        extra_exposure: f32,
        dt: f32,
    ) {
        let dt = dt.max(0.0);
        let exposure =
            self.white_exposure_at(pos, shed_doors_closed).max(extra_exposure.max(0.0)).clamp(0.0, 1.0);
        let target = (1.0 - 0.85 * exposure).clamp(0.0, 1.0);
        if self.adapt > target {
            let alpha = 1.0 - exp(-dt * ADAPT_BLEACH_RATE);
            self.adapt = (self.adapt + (target - self.adapt) * alpha).max(target);
        } else if self.adapt < target {
            self.adapt = (self.adapt + dt / ADAPT_RECOVERY_SECS).min(target);
        }
        self.adapt = self.adapt.clamp(0.0, 1.0);
    }
}

impl HouseDoors {
    pub fn open_array(&self) -> [f32; DOOR_COUNT] {
        [
            self.open_shed_l,
            self.open_shed_r,
            self.open_back_l,
            self.open_back_r,
            self.open_bed,
            self.open_bath,
            self.open_den,
        ]
    }

    pub fn open_at(&self, index: usize) -> f32 {
        self.open_array().get(index).copied().unwrap_or(0.0)
    }

    fn open_mut(&mut self, index: usize) -> Option<&mut f32> {
        match index {
            DOOR_SHED_L => Some(&mut self.open_shed_l),
            DOOR_SHED_R => Some(&mut self.open_shed_r),
            DOOR_BACK_L => Some(&mut self.open_back_l),
            DOOR_BACK_R => Some(&mut self.open_back_r),
            DOOR_BED => Some(&mut self.open_bed),
            DOOR_BATH => Some(&mut self.open_bath),
            DOOR_DEN => Some(&mut self.open_den),
            _ => None,
        }
    }

    pub fn is_target_open(&self, index: usize) -> bool {
        index < DOOR_COUNT && (self.target_bits & (1 << index)) != 0
    }

    pub fn toggle_door(&mut self, index: usize) {
        if index < DOOR_COUNT {
            self.target_bits ^= 1 << index;
        }
    }

    pub fn set_door(&mut self, index: usize, open: bool) {
        if index < DOOR_COUNT {
            if open {
                self.target_bits |= 1 << index;
            } else {
                self.target_bits &= !(1 << index);
            }
        }
    }

    pub fn shed_closed(&self) -> bool {
        self.open_shed_l < 0.05 && self.open_shed_r < 0.05
    }

    pub fn tick(&mut self, dt: f32) {
        let step = DOOR_SPEED * dt.max(0.0);
        for index in 0..DOOR_COUNT {
            let goal = if self.is_target_open(index) { 1.0 } else { 0.0 };
            if let Some(value) = self.open_mut(index) {
                *value = if *value < goal { (*value + step).min(goal) } else { (*value - step).max(goal) };
            }
        }
    }
}

impl HouseToys {
    pub fn trigger_toy(&mut self, index: usize) {
        match index {
            TOY_VINYL => self.vinyl_playing = !self.vinyl_playing,
            TOY_BELL => self.bell_t = BELL_DURATION,
            TOY_KEYS => self.keys_t = KEYS_DURATION,
            TOY_MILL => self.mill_t = MILL_DURATION,
            TOY_TIMER => self.timer_t = TIMER_DURATION,
            TOY_TIN => self.tin_open = !self.tin_open,
            TOY_CUCKOO => self.cuckoo_t = CUCKOO_DURATION,
            _ => {}
        }
    }

    pub fn tick(&mut self, dt: f32) {
        let dt = dt.max(0.0);
        let arm_goal = if self.vinyl_playing { 1.0 } else { 0.0 };
        let arm_step = 2.0 * dt;
        self.tonearm = if self.tonearm < arm_goal {
            (self.tonearm + arm_step).min(arm_goal)
        } else {
            (self.tonearm - arm_step).max(arm_goal)
        };
        if self.vinyl_playing || self.tonearm > 0.0 {
            let speed = if self.vinyl_playing { 1.0 } else { self.tonearm };
            self.vinyl_angle = (self.vinyl_angle + VINYL_RAD_PER_SEC * speed * dt).rem_euclid(TAU);
        }

        self.bell_t = (self.bell_t - dt).max(0.0);
        self.keys_t = (self.keys_t - dt).max(0.0);
        self.mill_t = (self.mill_t - dt).max(0.0);
        self.timer_t = (self.timer_t - dt).max(0.0);
        self.cuckoo_t = (self.cuckoo_t - dt).max(0.0);

        let lid_goal = if self.tin_open { 1.0 } else { 0.0 };
        let alpha = 1.0 - exp(-10.0 * dt);
        self.tin_lid = (self.tin_lid + (lid_goal - self.tin_lid) * alpha).clamp(0.0, 1.0);
    }

    /// Convert replicated toy animation state into `client::yard::Yard::set_toys` poses.
    pub fn poses(&self) -> [f32; TOY_COUNT] {
        let record = if self.tonearm <= 0.001 && !self.vinyl_playing {
            0.0
        } else {
            (self.vinyl_angle / TAU).max(self.tonearm * 0.25)
        };
        let bell = if self.bell_t > 0.0 { sin(PI * (self.bell_t / BELL_DURATION)) } else { 0.0 };
        let keys =
            if self.keys_t > 0.0 { sin(self.keys_t * 14.0) * (self.keys_t / KEYS_DURATION) } else { 0.0 };
        let mill = if self.mill_t > 0.0 { 1.0 - self.mill_t / MILL_DURATION } else { 0.0 };
        let timer = self.timer_t / TIMER_DURATION;
        let lid = self.tin_lid;
        let bird = if self.cuckoo_t > 0.0 { sin(PI * (self.cuckoo_t / CUCKOO_DURATION)) } else { 0.0 };
        [record, bell, keys, mill, timer, lid, bird]
    }
}
