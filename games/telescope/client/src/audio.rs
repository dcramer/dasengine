//! Local playback only. Update before the optical-view early return so the night keeps going.
use das_client::{Heard, Page};
use das_math::{Random, Vec3, sin};

/// World position of the glazed back doorway between the living room and the deck.
pub const BACK_DOORWAY: Vec3 = Vec3::new(-1.0, 0.0, -10.0);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Surface {
    Grass,
    Stone,
    Concrete,
    Wood,
    Deck,
}

impl Surface {
    fn step(self) -> &'static str {
        match self {
            Self::Grass => "step_grass",
            Self::Stone => "step_stone",
            Self::Concrete => "step_concrete",
            Self::Wood => "step_wood",
            Self::Deck => "step_deck",
        }
    }
}

/// Horizontal footprints in yard coordinates. Eye and foot positions give the same material.
pub fn surface_at(pos: Vec3) -> Surface {
    let (x, z) = (pos.x, pos.z);
    if (6.0..=11.2).contains(&x) && (-3.2..=1.8).contains(&z) {
        return Surface::Concrete;
    }
    if (-8.0..=6.4).contains(&x) && (-18.0..-10.0).contains(&z) {
        return Surface::Wood;
    }
    let deck = (-6.0..=4.4).contains(&x) && (-10.0..=-6.4).contains(&z);
    let steps = (-2.6..=0.6).contains(&x) && (-6.4..=-6.05).contains(&z);
    if deck || steps {
        return Surface::Deck;
    }
    let patio = x.abs() <= 2.3 && z.abs() <= 2.3;
    // Four stepping stones east from the patio to the shed, and five north to the deck.
    let shed_stones = (0..4).any(|i| {
        let cx = 3.37 + 0.74 * i as f32;
        let cz = if i % 2 == 0 { -0.67 } else { -0.73 };
        (x - cx).abs() <= 0.325 && (z - cz).abs() <= 0.49
    });
    let deck_stones = (0..5).any(|i| {
        let cx = -0.16 * i as f32;
        let cz = -2.74 - 0.735 * i as f32;
        (x - cx).abs() <= 0.445 && (z - cz).abs() <= 0.305
    });
    if patio || shed_stones || deck_stones { Surface::Stone } else { Surface::Grass }
}

fn clamp01(value: f32) -> f32 {
    if value.is_finite() { value.clamp(0.0, 1.0) } else { 0.0 }
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// Computes outdoor night-ambience loudness and low-pass dullness for the listener's room,
/// modulated smoothly by back-door openness (with distance attenuation from [`BACK_DOORWAY`])
/// and shed-door openness.
pub fn outdoor_ambience(surface: Surface, pos: Vec3, back_door_open: f32, shed_doors_open: f32) -> Heard {
    match surface {
        Surface::Wood => {
            let open = clamp01(back_door_open);
            let horizontal = Vec3::new(pos.x - BACK_DOORWAY.x, 0.0, pos.z - BACK_DOORWAY.z).length();
            let spillover = open / (1.0 + horizontal * 0.25);
            Heard { loud: lerp(0.12, 0.56, spillover), dull: lerp(0.92, 0.34, spillover), ..Heard::default() }
        }
        Surface::Concrete => {
            let open = clamp01(shed_doors_open);
            Heard { loud: lerp(0.30, 0.78, open), dull: lerp(0.68, 0.25, open), ..Heard::default() }
        }
        Surface::Grass | Surface::Stone | Surface::Deck => Heard::default(),
    }
}

pub struct Soundscape {
    stride: f32,
    elapsed: f32,
    until_call: f32,
    last_call: &'static str,
    night: Random,
}

impl Default for Soundscape {
    fn default() -> Self {
        let mut night = Random::new(0x57a2_1137);
        Self { stride: 0.0, elapsed: 0.0, until_call: night.between(100.0, 240.0), last_call: "", night }
    }
}

impl Soundscape {
    pub fn start(&self, page: &mut Page) -> Result<(), String> {
        page.load_clips("telescope");
        page.load_sounds(include_str!("../sounds/telescope.sounds"))
    }

    /// Speed in horizontal metres per second and dt in real seconds, independent of sky time.
    #[allow(dead_code)]
    pub fn update(
        &mut self,
        page: &mut Page,
        pos: Vec3,
        speed: f32,
        grounded: bool,
        in_shed_white_light: bool,
        dt: f32,
    ) {
        self.update_detailed(page, pos, speed, grounded, in_shed_white_light, 0.0, 1.0, false, None, dt);
    }

    /// Full spatial soundscape update with door-coupled outdoor ambience and equatorial GoTo motor loop.
    #[allow(clippy::too_many_arguments)]
    pub fn update_detailed(
        &mut self,
        page: &mut Page,
        pos: Vec3,
        speed: f32,
        grounded: bool,
        in_shed_white_light: bool,
        back_door_open: f32,
        shed_doors_open: f32,
        goto_slewing: bool,
        mount_rel: Option<Vec3>,
        dt: f32,
    ) {
        let surface = surface_at(pos);
        let dt = dt.max(0.0);
        if grounded && speed > 0.4 {
            // About 74 cm per step, lengthening the stride at a brisk walk.
            self.stride += (speed * 1.35).min(2.6) * dt;
            if self.stride >= 1.0 {
                self.stride = self.stride.fract();
                let loud = (0.6 + speed * 0.2).min(1.25);
                page.play(surface.step(), Heard { loud, ..Heard::default() });
            }
        }

        // The engine smooths changes in gain and cutoff and fades loops when we leave a room.
        let outside = outdoor_ambience(surface, pos, back_door_open, shed_doors_open);
        self.elapsed += dt;
        let drift = 0.72 + 0.2 * sin(self.elapsed * 0.19) + 0.14 * sin(self.elapsed * 0.083 + 2.0);
        let calm = 0.9 + 0.1 * sin(self.elapsed * 0.05);
        // Spread the independent mono recordings across the listener's ears.
        let night =
            |gain, side| Heard { at: Some(Vec3::new(side, 0.0, -1.0)), loud: outside.loud * gain, ..outside };
        page.keep_playing(1, "crickets", night(calm, -0.4));
        page.keep_playing(2, "crickets2", night(1.0, 0.7));
        page.keep_playing(3, "leaves", night(drift, 0.35));
        page.keep_playing(4, "gusts", night(drift * drift, -0.55));
        if surface == Surface::Concrete {
            page.keep_playing(5, "room", Heard { loud: 0.25, ..Heard::default() });
            if in_shed_white_light {
                page.keep_playing(6, "tube_hum", Heard::default());
            }
        } else if surface == Surface::Wood {
            page.keep_playing(5, "room", Heard::default());
            let distance = (pos.x - 5.9).abs() + (pos.z + 13.5).abs();
            page.keep_playing(7, "fridge", Heard { loud: 1.0 / (1.0 + distance), ..Heard::default() });
        }

        if goto_slewing {
            page.keep_playing(
                8,
                "goto_motor",
                Heard { at: mount_rel, loud: 1.0, pitch: 1.0, dull: outside.dull * 0.5 },
            );
        }

        self.until_call -= dt;
        if self.until_call <= 0.0 {
            // Neighbourhood traffic and dogs are more common than owls or freight trains.
            let calls = ["dog", "car", "dog", "car", "owl", "train"];
            let mut pick = || calls[self.night.below(calls.len() as u32) as usize];
            let mut call = pick();
            while call == self.last_call {
                call = pick();
            }
            self.last_call = call;
            self.until_call += self.night.between(150.0, 420.0);
            page.play(call, outside);
        }
    }

    pub fn on_lift(&self, page: &mut Page, heavy: bool) {
        page.play(if heavy { "lift_heavy" } else { "lift_small" }, Heard::default());
    }

    pub fn on_fit(&self, page: &mut Page, heavy: bool) {
        page.play(if heavy { "fit_heavy" } else { "fit_small" }, Heard::default());
    }

    /// Use the larger switch for the shed's three-position selector.
    pub fn on_switch(&self, page: &mut Page, on: bool, big: bool) {
        let switch = if big {
            "switch_big"
        } else if on {
            "switch_on"
        } else {
            "switch_off"
        };
        page.play(switch, Heard::default());
    }

    pub fn on_optic_switch(&self, page: &mut Page) {
        page.play("optic_switch", Heard::default());
    }

    pub fn on_log(&self, page: &mut Page) {
        page.play("optic_switch", Heard { loud: 0.65, pitch: 1.35, ..Heard::default() });
    }

    pub fn on_door(&self, page: &mut Page, open: bool) {
        page.play(if open { "door_open" } else { "door_close" }, Heard::default());
    }

    pub fn on_drop(&self, page: &mut Page, heavy: bool) {
        page.play(if heavy { "fit_heavy" } else { "thud_soft" }, Heard::default());
    }

    pub fn on_focus(&self, page: &mut Page) {
        page.play("knob", Heard { loud: 0.45, ..Heard::default() });
    }

    /// Crisp ascending-pitch metallic bolt seat, adding a mechanical latch click on the 4th final tighten.
    pub fn on_screw(&self, page: &mut Page, tight_count: u8) {
        let pitch = 0.94 + 0.05 * f32::from(tight_count.min(8));
        page.play("screw_turn", Heard { pitch, ..Heard::default() });
        if tight_count >= 4 {
            page.play("screw_latch", Heard { pitch, ..Heard::default() });
        }
    }

    /// Soft brass knurled polar or tripod leveling bolt tick.
    pub fn on_bolt_tick(&self, page: &mut Page) {
        page.play("bolt_tick", Heard::default());
    }

    /// Delicate anodized eyepiece filter ring thread or unthread.
    pub fn on_filter_thread(&self, page: &mut Page, attached: bool) {
        let pitch = if attached { 1.06 } else { 0.92 };
        page.play("filter_thread", Heard { pitch, ..Heard::default() });
    }

    /// Ultra-subtle quartz digital watch raise pip.
    pub fn on_watch_chime(&self, page: &mut Page) {
        page.play("watch_pip", Heard { loud: 0.22, pitch: 1.85, ..Heard::default() });
    }

    /// Low mechanical clutch-stop thud and hand-controller alert double-pip on GoTo tripod clash.
    pub fn on_goto_obstructed(&self, page: &mut Page) {
        page.play("goto_clash", Heard::default());
    }

    /// Cheerful rubber duck bath-toy squeak.
    pub fn on_duck_squeak(&self, page: &mut Page) {
        page.play("duck_squeak", Heard::default());
    }

    /// Soft linen curtain fabric slide across the brass rod.
    pub fn on_curtain(&self, page: &mut Page) {
        page.play("curtain_slide", Heard::default());
    }

    pub fn on_toy(&self, page: &mut Page, index: usize) {
        let clip = match index {
            0 | 4 => "knob",
            1 => "optic_switch",
            2 | 3 => "rattle",
            5 => "thud_soft",
            _ => "door_open",
        };
        page.play(clip, Heard::default());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn approx(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-4
    }

    #[test]
    fn door_muffling_math_interpolates_house_and_shed_smoothly() {
        assert_eq!(surface_at(Vec3::new(-1.0, 1.65, -10.5)), Surface::Wood);
        assert_eq!(surface_at(Vec3::new(-1.0, 1.65, -8.5)), Surface::Deck);
        assert_eq!(surface_at(Vec3::new(8.6, 1.65, -0.7)), Surface::Concrete);
        assert_eq!(surface_at(Vec3::new(0.0, 1.65, 0.0)), Surface::Stone);
        assert_eq!(surface_at(Vec3::new(-4.0, 1.65, 4.0)), Surface::Grass);

        let doorway = BACK_DOORWAY;
        let closed_house = outdoor_ambience(Surface::Wood, doorway, 0.0, 1.0);
        assert!(approx(closed_house.loud, 0.12));
        assert!(approx(closed_house.dull, 0.92));

        let open_at_door = outdoor_ambience(Surface::Wood, doorway, 1.0, 1.0);
        assert!(approx(open_at_door.loud, 0.56));
        assert!(approx(open_at_door.dull, 0.34));

        // Moving deeper inside the house smoothly attenuates open-door spillover.
        let mid_living = outdoor_ambience(Surface::Wood, Vec3::new(-1.0, 1.65, -12.0), 1.0, 1.0);
        let far_bedroom = outdoor_ambience(Surface::Wood, Vec3::new(-6.0, 1.65, -16.0), 1.0, 1.0);
        assert!(open_at_door.loud > mid_living.loud && mid_living.loud > far_bedroom.loud);
        assert!(far_bedroom.loud > closed_house.loud);
        assert!(open_at_door.dull < mid_living.dull && mid_living.dull < far_bedroom.dull);
        assert!(far_bedroom.dull < closed_house.dull);

        // Shed door modulation between closed (0.30/0.68) and open (0.78/0.25).
        let shed_pos = Vec3::new(8.6, 1.65, -0.7);
        let shed_closed = outdoor_ambience(Surface::Concrete, shed_pos, 0.0, 0.0);
        let shed_half = outdoor_ambience(Surface::Concrete, shed_pos, 0.0, 0.5);
        let shed_open = outdoor_ambience(Surface::Concrete, shed_pos, 0.0, 1.0);
        assert!(approx(shed_closed.loud, 0.30) && approx(shed_closed.dull, 0.68));
        assert!(approx(shed_half.loud, 0.54) && approx(shed_half.dull, 0.465));
        assert!(approx(shed_open.loud, 0.78) && approx(shed_open.dull, 0.25));

        // Outdoor surfaces remain unmuffled regardless of door state or invalid floats.
        let yard = outdoor_ambience(Surface::Grass, Vec3::ZERO, 0.0, 0.0);
        assert!(approx(yard.loud, 1.0) && approx(yard.dull, 0.0));
        let nan_house = outdoor_ambience(Surface::Wood, doorway, f32::NAN, f32::NAN);
        assert!(approx(nan_house.loud, 0.12) && approx(nan_house.dull, 0.92));
    }

    #[test]
    fn door_coupled_soundscape_and_goto_motor_loop() {
        let mut sound = Soundscape::default();
        let mut page = Page::default();
        sound.start(&mut page).unwrap();

        let living = Vec3::new(-1.0, 1.65, -11.5);
        sound.update_detailed(&mut page, living, 0.0, true, false, 0.0, 1.0, false, None, 0.016);
        let house_closed = page.heard();
        sound.update_detailed(&mut page, living, 0.0, true, false, 1.0, 1.0, false, None, 0.016);
        let house_open = page.heard();
        assert!(house_open["crickets"] > house_closed["crickets"]);
        assert!(!house_closed.contains_key("goto_motor") && !house_open.contains_key("goto_motor"));

        let shed = Vec3::new(8.6, 1.65, -0.7);
        sound.update_detailed(&mut page, shed, 0.0, true, false, 0.0, 0.0, false, None, 0.016);
        let shed_closed = page.heard();
        sound.update_detailed(&mut page, shed, 0.0, true, false, 0.0, 1.0, false, None, 0.016);
        let shed_open = page.heard();
        assert!(shed_open["crickets"] > shed_closed["crickets"]);

        // GoTo motor plays ONLY while slewing and falls silent immediately on stop.
        let mount_near = Some(Vec3::new(0.8, 0.0, -1.2));
        let mount_far = Some(Vec3::new(6.0, 0.0, -6.0));
        sound.update_detailed(&mut page, Vec3::ZERO, 0.0, true, false, 0.0, 1.0, true, mount_near, 0.016);
        let slewing_near = page.heard();
        sound.update_detailed(&mut page, Vec3::ZERO, 0.0, true, false, 0.0, 1.0, true, mount_far, 0.016);
        let slewing_far = page.heard();
        sound.update_detailed(&mut page, Vec3::ZERO, 0.0, true, false, 0.0, 1.0, false, mount_near, 0.016);
        let stopped = page.heard();
        assert!(slewing_near["goto_motor"] > slewing_far["goto_motor"]);
        assert!(slewing_far["goto_motor"] > 0.0);
        assert!(!stopped.contains_key("goto_motor"));
    }

    #[test]
    fn tactile_observatory_micro_sounds_trigger_cleanly() {
        let sound = Soundscape::default();
        let mut page = Page::default();
        sound.start(&mut page).unwrap();

        for count in 1..=3 {
            sound.on_screw(&mut page, count);
            let heard = page.heard();
            assert!(heard.contains_key("screw_turn"));
            assert!(!heard.contains_key("screw_latch"));
        }
        sound.on_screw(&mut page, 4);
        let fourth = page.heard();
        assert!(fourth.contains_key("screw_turn"));
        assert!(fourth.contains_key("screw_latch"));

        sound.on_bolt_tick(&mut page);
        assert!(page.heard().contains_key("bolt_tick"));

        for attached in [true, false] {
            sound.on_filter_thread(&mut page, attached);
            assert!(page.heard().contains_key("filter_thread"));
        }

        sound.on_watch_chime(&mut page);
        assert!(page.heard().contains_key("watch_pip"));

        sound.on_goto_obstructed(&mut page);
        assert!(page.heard().contains_key("goto_clash"));

        sound.on_duck_squeak(&mut page);
        assert!(page.heard().contains_key("duck_squeak"));

        sound.on_curtain(&mut page);
        assert!(page.heard().contains_key("curtain_slide"));
    }
}
