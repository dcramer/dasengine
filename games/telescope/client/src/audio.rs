//! Local playback only. Update before the optical-view early return so the night keeps going.
use das_client::{Heard, Page};
use das_math::{Random, Vec3, sin};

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
    pub fn update(
        &mut self,
        page: &mut Page,
        pos: Vec3,
        speed: f32,
        grounded: bool,
        in_shed_white_light: bool,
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
        let outside = match surface {
            Surface::Concrete => Heard { loud: 0.55, dull: 0.49, ..Heard::default() },
            Surface::Wood => Heard { loud: 0.14, dull: 0.9, ..Heard::default() },
            _ => Heard::default(),
        };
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
