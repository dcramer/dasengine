//! Personal observing tools: wearable headlamp, green astronomy laser pointer,
//! pocket-watch/compass readout, target selection, auto-logbook storage, and night time-skip.

use crate::guide::{self, TARGETS, TargetSpec};
use crate::sky::{DEG, SkyState};
use das_entity::{World, component};
use das_math::Vec3;

/// Headlamp beam states: off, night-vision-safe red, and bleaching white.
pub const HEADLAMP_OFF: u32 = 0;
pub const HEADLAMP_RED: u32 = 1;
pub const HEADLAMP_WHITE: u32 = 2;

/// Sentinel for `FieldTools::selected_target` when no target is selected.
pub const NO_TARGET: u32 = u32::MAX;

/// White headlamp degrades observer dark adaptation; red preserves night vision completely.
pub const HEADLAMP_WHITE_EXPOSURE: f32 = 0.90;
/// White headlamp contributes local stray light to the observing sky.
pub const HEADLAMP_WHITE_STRAY: f32 = 0.18;

/// World position of the shed wall hook beside the shed light switch where the headlamp hangs.
pub const SHED_HEADLAMP_HOOK: Vec3 = crate::yard::SHED_HEADLAMP;
/// World position of the knurled red LED flashlight resting on the west-wall grab-and-go shelf.
pub const SHED_FLASHLIGHT: Vec3 = Vec3::new(6.158, 1.1499656, 1.450);
/// World position of the brushed-brass pocket magnetic compass resting on the west-wall grab-and-go shelf.
pub const SHED_COMPASS: Vec3 = Vec3::new(6.158, 1.1329656, 1.220);
/// Shelf yaw of the shed pocket compass (`-90°` puts the open lid on the west-wall side facing the shed interior).
pub const SHED_COMPASS_YAW: f32 = -std::f32::consts::FRAC_PI_2;
/// Needle pivot offset in `compass`-local space (Astra 10B `accessories.pack`).
pub const COMPASS_NEEDLE_PIVOT: Vec3 = Vec3::new(0.0, 0.0085, 0.0);

/// Spare-bit flags on `FieldTools::spare` for handheld red LED flashlight & brass pocket compass.
pub const TOOLS_FLASHLIGHT: u8 = 1 << 0;
pub const TOOLS_FLASHLIGHT_OWNED: u8 = 1 << 4;
pub const TOOLS_COMPASS_OWNED: u8 = 1 << 5;
pub const TOOLS_COMPASS_HELD: u8 = 1 << 6;

/// Preset time-skip jumps (in minutes) offered in the Field Guide: 15 min, 1 hr, 3 hr.
pub const WAIT_MINUTES: [u32; 3] = [15, 60, 180];

/// Cap night time-skip just before astronomical twilight (`05:45 MDT`, 9.5 hours after `20:15 MDT`).
pub const MAX_NIGHT_ELAPSED_S: f32 = 9.5 * 3600.0;

component! {
    /// Replicated personal observing tools, selected target, and 64-bit logbook bitmask.
    pub struct FieldTools: nearby {
        headlamp_mode: u32 = HEADLAMP_OFF,
        selected_target: u32 = NO_TARGET,
        logged_lo: u32 = 0,
        logged_hi: u32 = 0,
        headlamp_owned: bool = false,
        laser_on: bool = false,
        guide_open: bool = false,
        spare: u8 = 0,
    }
}

/// Register the `FieldTools` component with a `World`.
pub fn register(world: &mut World) {
    world.register::<FieldTools>();
}

impl FieldTools {
    /// Pick up the wearable headlamp from the shed wall hook.
    pub fn take_headlamp(&mut self) {
        self.headlamp_owned = true;
    }

    /// Hang the headlamp back on the shed wall hook, turning it off cleanly.
    pub fn hang_headlamp(&mut self) {
        self.headlamp_owned = false;
        self.headlamp_mode = HEADLAMP_OFF;
    }

    /// Toggle whether the player is currently wearing the shed headlamp.
    pub fn toggle_headlamp_owned(&mut self) {
        if self.headlamp_owned {
            self.hang_headlamp();
        } else {
            self.take_headlamp();
        }
    }

    /// Cycle the headlamp `off -> red -> white -> off` (red first to protect dark adaptation).
    /// Does nothing unless the headlamp has been picked up from the shed hook.
    pub fn cycle_headlamp(&mut self) {
        if !self.headlamp_owned {
            self.headlamp_mode = HEADLAMP_OFF;
            return;
        }
        self.headlamp_mode = match self.headlamp_mode {
            HEADLAMP_OFF => HEADLAMP_RED,
            HEADLAMP_RED => HEADLAMP_WHITE,
            _ => HEADLAMP_OFF,
        };
    }

    /// Short status word for the current headlamp mode.
    pub const fn headlamp_label(&self) -> &'static str {
        if !self.headlamp_owned {
            return "not worn";
        }
        match self.headlamp_mode {
            HEADLAMP_RED => "red",
            HEADLAMP_WHITE => "white",
            _ => "off",
        }
    }

    /// Instantaneous white-light exposure (`0.90` in white mode, `0.0` in red or off).
    pub fn headlamp_white_exposure(&self) -> f32 {
        if self.headlamp_owned && self.headlamp_mode == HEADLAMP_WHITE {
            HEADLAMP_WHITE_EXPOSURE
        } else {
            0.0
        }
    }

    /// Local stray light added to the sky (`0.18` in white mode, `0.0` in red or off).
    pub fn headlamp_stray(&self) -> f32 {
        if self.headlamp_owned && self.headlamp_mode == HEADLAMP_WHITE { HEADLAMP_WHITE_STRAY } else { 0.0 }
    }

    /// Pick up the red LED flashlight from the west shed shelf.
    pub fn take_flashlight(&mut self) {
        self.spare |= TOOLS_FLASHLIGHT_OWNED;
    }

    /// Put the red LED flashlight back down on the west shed shelf, turning it off cleanly.
    pub fn put_down_flashlight(&mut self) {
        self.spare &= !(TOOLS_FLASHLIGHT_OWNED | TOOLS_FLASHLIGHT);
    }

    /// Toggle whether the player has picked up the shed red LED flashlight.
    pub fn toggle_flashlight_owned(&mut self) {
        if self.flashlight_owned() {
            self.put_down_flashlight();
        } else {
            self.take_flashlight();
        }
    }

    /// Whether the player has picked up the shed red LED flashlight.
    pub const fn flashlight_owned(&self) -> bool {
        (self.spare & TOOLS_FLASHLIGHT_OWNED) != 0
    }

    /// Whether the red LED flashlight beam is currently switched on.
    pub const fn flashlight_on(&self) -> bool {
        (self.spare & TOOLS_FLASHLIGHT) != 0
    }

    /// Toggle the red LED flashlight beam (`F` key). Does nothing unless owned.
    pub fn toggle_flashlight(&mut self) -> bool {
        if !self.flashlight_owned() {
            self.spare &= !TOOLS_FLASHLIGHT;
            return false;
        }
        self.spare ^= TOOLS_FLASHLIGHT;
        self.flashlight_on()
    }

    /// Short status word for the handheld red LED flashlight.
    pub const fn flashlight_label(&self) -> &'static str {
        if !self.flashlight_owned() {
            return "on west shelf";
        }
        if self.flashlight_on() { "red" } else { "off" }
    }

    /// Pick up the brushed-brass pocket magnetic compass from the west shed shelf.
    pub fn take_compass(&mut self) {
        self.spare |= TOOLS_COMPASS_OWNED;
    }

    /// Put the pocket magnetic compass back down on the west shed shelf, stowing it cleanly.
    pub fn put_down_compass(&mut self) {
        self.spare &= !(TOOLS_COMPASS_OWNED | TOOLS_COMPASS_HELD);
    }

    /// Toggle whether the player has picked up the shed pocket magnetic compass.
    pub fn toggle_compass_owned(&mut self) {
        if self.compass_owned() {
            self.put_down_compass();
        } else {
            self.take_compass();
        }
    }

    /// Whether the player has picked up the brushed-brass pocket magnetic compass.
    pub const fn compass_owned(&self) -> bool {
        (self.spare & TOOLS_COMPASS_OWNED) != 0
    }

    /// Whether the player is currently holding the pocket magnetic compass out in hand (`K` key).
    pub const fn compass_held(&self) -> bool {
        (self.spare & TOOLS_COMPASS_HELD) != 0
    }

    /// Toggle holding the pocket magnetic compass out in hand (`K` key). Does nothing unless owned.
    pub fn toggle_compass_held(&mut self) -> bool {
        if !self.compass_owned() {
            self.spare &= !TOOLS_COMPASS_HELD;
            return false;
        }
        self.spare ^= TOOLS_COMPASS_HELD;
        self.compass_held()
    }

    /// Short status word for the pocket magnetic compass.
    pub const fn compass_label(&self) -> &'static str {
        if !self.compass_owned() {
            return "on west shelf";
        }
        if self.compass_held() { "in hand" } else { "pocketed" }
    }

    /// Toggle the green astronomy laser pointer (`T` key) and return its new state.
    pub fn toggle_laser(&mut self) -> bool {
        self.laser_on = !self.laser_on;
        self.laser_on
    }

    /// Toggle the Field Guide overlay state (`Tab` key) and return its new state.
    pub fn toggle_guide(&mut self) -> bool {
        self.guide_open = !self.guide_open;
        self.guide_open
    }

    /// Reconstruct the full 64-bit auto-logbook bitmask from `logged_lo` and `logged_hi`.
    pub const fn logged_mask(&self) -> u64 {
        ((self.logged_hi as u64) << 32) | (self.logged_lo as u64)
    }

    /// Store a 64-bit auto-logbook bitmask into `logged_lo` and `logged_hi`.
    pub fn set_logged_mask(&mut self, mask: u64) {
        self.logged_lo = mask as u32;
        self.logged_hi = (mask >> 32) as u32;
    }

    /// Whether target `index` (`0..TARGETS.len()`) has been logged.
    pub const fn is_logged(&self, index: usize) -> bool {
        index < TARGETS.len() && (self.logged_mask() & (1u64 << index)) != 0
    }

    /// Mark target `index` as logged. Returns `true` if it was newly logged, `false` if already
    /// logged or out of range.
    pub fn set_logged(&mut self, index: usize) -> bool {
        if index >= TARGETS.len() {
            return false;
        }
        let bit = 1u64 << index;
        let mask = self.logged_mask();
        if mask & bit != 0 {
            return false;
        }
        self.set_logged_mask(mask | bit);
        true
    }

    /// Number of distinct targets logged so far.
    pub const fn logged_count(&self) -> u32 {
        self.logged_mask().count_ones()
    }

    /// Select a Field Guide target index (`0..36`), or clear selection with `None`.
    pub fn select_target(&mut self, index: Option<usize>) {
        self.selected_target = match index {
            Some(i) if i < TARGETS.len() => i as u32,
            _ => NO_TARGET,
        };
    }

    /// Currently selected target index, if valid.
    pub const fn selected_index(&self) -> Option<usize> {
        let idx = self.selected_target as usize;
        if idx < TARGETS.len() { Some(idx) } else { None }
    }

    /// Static specification of the currently selected target, if any.
    pub const fn selected_spec(&self) -> Option<&'static TargetSpec> {
        match self.selected_index() {
            Some(i) => Some(&TARGETS[i]),
            None => None,
        }
    }

    /// Run `guide::check_logged` against this component's logbook bitmask.
    pub fn check_and_log(&mut self, aim_dir: Vec3, defocus_arcsec: f32, sky: &SkyState) -> Option<usize> {
        let mut mask = self.logged_mask();
        let hit = guide::check_logged(aim_dir, defocus_arcsec, sky, &mut mask);
        if hit.is_some() {
            self.set_logged_mask(mask);
        }
        hit
    }

    /// World unit direction for the green laser beam: points at the selected target when it is
    /// clearly above the horizon (`y > 0.03`), otherwise follows `look_dir`.
    pub fn laser_direction(&self, look_dir: Vec3, sky: &SkyState) -> Vec3 {
        if let Some(spec) = self.selected_spec() {
            let dir = guide::target_direction(spec, sky);
            if dir.y > 0.03 {
                return dir;
            }
        }
        look_dir.direction_or(Vec3::new(0.0, 0.0, -1.0))
    }
}

/// Convert right-handed body yaw about `+Y` (`0` = north `-Z`, `+π/2` = west, `π` = south, `-π/2` = east)
/// into a clockwise compass azimuth in `[0, 360)`.
pub fn yaw_to_azimuth_deg(yaw_rad: f32) -> f32 {
    if !yaw_rad.is_finite() {
        return 0.0;
    }
    let deg = (-yaw_rad / DEG).rem_euclid(360.0);
    if deg >= 360.0 { 0.0 } else { deg }
}

/// Concise pocket-watch and compass readout for pressing `V` on foot, e.g.:
/// `"20:42 MDT · Facing SSW (204°) · SQM 20.8 · Eyes 78% · 2 lights still on"`.
///
/// `yaw_rad` is right-handed yaw about `+Y` (`0` = north `-Z`, `π` = south `+Z`, `-π/2` = east `+X`).
pub fn watch_readout(elapsed_s: f32, yaw_rad: f32, sqm: f32, adapt: f32, lit_count: u32) -> String {
    watch_readout_for_night(
        elapsed_s,
        &crate::seasons::NightConfig::default(),
        yaw_rad,
        sqm,
        adapt,
        lit_count,
    )
}

/// Night-aware pocket-watch and compass readout reflecting the active seasonal preset or Real Tonight.
pub fn watch_readout_for_night(
    elapsed_s: f32,
    night: &crate::seasons::NightConfig,
    yaw_rad: f32,
    sqm: f32,
    adapt: f32,
    lit_count: u32,
) -> String {
    let clock = guide::clock_text_for_night(elapsed_s, night);
    let az_deg = yaw_to_azimuth_deg(yaw_rad);
    let compass = guide::compass_abbrev(az_deg);
    let bearing = (az_deg.round() as u32) % 360;
    let sqm_val = if sqm.is_finite() { sqm } else { 0.0 };
    let eyes_pct = if adapt.is_finite() { (adapt.clamp(0.0, 1.0) * 100.0).round() as u32 } else { 0 };
    let lights = match lit_count {
        0 => "All lights off".to_string(),
        1 => "1 light still on".to_string(),
        n => format!("{n} lights still on"),
    };
    format!("{clock} · Facing {compass} ({bearing}°) · SQM {sqm_val:.1} · Eyes {eyes_pct}% · {lights}")
}

/// Advance the simulated night clock by `minutes`, capped cleanly before dawn (`MAX_NIGHT_ELAPSED_S`)
/// so observers can jump ahead to later constellations or Galilean events without overshooting into daylight.
pub fn advance_night(elapsed: &mut f32, minutes: u32) {
    if !elapsed.is_finite() {
        *elapsed = 0.0;
    }
    if *elapsed < MAX_NIGHT_ELAPSED_S {
        *elapsed = (*elapsed + (minutes as f32) * 60.0).min(MAX_NIGHT_ELAPSED_S);
    }
}
