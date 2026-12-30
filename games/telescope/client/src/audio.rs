//! Local playback only. Update before the optical-view early return so the night keeps going.
use das_client::{Heard, Page, Room};
use das_math::{Random, Vec3, exp, sin};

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

fn smoothstep01(t: f32) -> f32 {
    let x = clamp01(t);
    x * x * (3.0 - 2.0 * x)
}

fn exp_alpha(dt: f32, tau: f32) -> f32 {
    if !dt.is_finite() || dt <= 0.0 {
        0.0
    } else if tau <= 1e-5 {
        1.0
    } else {
        1.0 - exp(-dt / tau)
    }
}

/// Computes target physical room reverberation parameters for the listener's space,
/// smoothly modulated by doorway openness.
pub fn room_acoustics(surface: Surface, back_door_open: f32, shed_doors_open: f32) -> Room {
    match surface {
        Surface::Wood => {
            let open = clamp01(back_door_open);
            Room { size: 4.2, open: lerp(0.08, 0.24, open), soft: 0.72 }
        }
        Surface::Concrete => {
            let open = clamp01(shed_doors_open);
            Room { size: 2.6, open: lerp(0.12, 0.42, open), soft: 0.32 }
        }
        Surface::Grass | Surface::Stone | Surface::Deck => Room { size: 18.0, open: 0.96, soft: 0.55 },
    }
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

// Same trim on both mastered stems. With the breathing envelope, Cedar
// sits about 3 dB above the yard at the game's actual playback gains.
const LAYERS: &str = "
sound cedar loop
recorded score_cedar loud 0.32

sound glass loop
recorded score_glass loud 0.32

# Worm-drive buzz and the small gear ticks riding above the chassis recording.
sound eq5_stepper loop
tone for 2.37 loud 0.012 from 384 shape triangle wobble 5.6 0.003
tone for 2.37 loud 0.006 from 1152 wobble 5.6 0.003
tone for 2.37 loud 0.021 from 16 shape saw high 1200 low 4200

# Quieter flexspline with a little modulation at twice the shaft rate.
sound hm5_motor loop
tone for 2.51 loud 0.006 from 152 wobble 4 0.005
tone for 2.51 loud 0.003 from 304 wobble 4 0.005
tone for 2.51 loud 0.0015 from 608 wobble 4 0.005
noise for 2.51 loud 0.009 high 180 low 850

sound dob_glide loop
scrape for 1.83 loud 0.044 stuff plastic size 0.095 hard 0.18 rough 0.06 high 100 low 1450
noise for 1.83 loud 0.026 high 350 low 2700

sound detent vary 0.025
recorded thread loud 0.065 speed 1.28 high 800
ring at 0.008 for 0.052 loud 0.039 from 2780 fade 108 low 7900

sound shed_open vary 0.02
recorded latch loud 0.19
recorded creak at 0.075 loud 0.115 speed 1.16 low 3500

sound shed_close vary 0.02
recorded creak loud 0.072 speed 1.4 low 2700
recorded door_close at 0.24 loud 0.28
recorded latch at 0.54 loud 0.1 speed 0.92

sound seal_release vary 0.02
recorded foam loud 0.15 speed 1.4
noise for 0.23 loud 0.07 rise 0.018 fade 19 high 240 low 3200 700
recorded glass at 0.15 loud 0.028 speed 0.94

sound seal_close vary 0.02
noise for 0.22 loud 0.045 rise 0.14 fade 45 low 1500 450
recorded thud_soft at 0.18 loud 0.24 speed 1.1 low 570
recorded glass at 0.215 loud 0.04 low 3600
";

#[derive(Default)]
pub struct Listening {
    pub observing: bool,
    pub harmonic: bool,
    pub dob_deg_s: f32,
    pub fridge_open: f32,
}

#[derive(Default)]
struct Score {
    muted: bool,
    fade: f32,
    bloom: f32,
    shelter: f32,
}

impl Score {
    fn mix(&mut self, dt: f32, time: f32, outside: Heard, observing: bool) -> [Heard; 2] {
        // Bound the first step after tab suspension. Reversing a fade keeps
        // its current position, including while the eye is leaving the scope.
        let dt = dt.min(0.1);
        self.fade = clamp01(self.fade + if self.muted { -dt / 0.48 } else { dt / 1.8 });
        self.bloom = lerp(self.bloom, f32::from(observing), exp_alpha(dt, 2.8));
        self.shelter = lerp(self.shelter, clamp01(1.0 - outside.loud), exp_alpha(dt, 0.52));
        let master = smoothstep01(self.fade) * (1.0 - 0.76 * self.shelter);
        let dull = 0.78 * self.shelter;
        let breath = 0.55 + 0.062 * sin(time * 0.23) + 0.035 * sin(time * 0.091 + 1.3);
        let shimmer = smoothstep01(self.bloom);
        let layer = |gain| Heard { loud: master * gain, dull, ..Heard::default() };
        [layer(breath * (1.0 - 0.14 * shimmer)), layer(0.29 * shimmer)]
    }
}

pub struct Soundscape {
    pub listening: Listening,
    score: Score,
    glide: f32,
    stride: f32,
    elapsed: f32,
    until_call: f32,
    last_call: &'static str,
    night: Random,
    smooth_outside: Option<(f32, f32)>,
    smooth_room: Option<Room>,
    indoor_room_level: f32,
    tube_hum_ramp: f32,
    fridge_ramp: f32,
    goto_ramp: f32,
    smooth_mount_rel: Option<Vec3>,
}

impl Default for Soundscape {
    fn default() -> Self {
        let mut night = Random::new(0x57a2_1137);
        Self {
            listening: Listening::default(),
            score: Score::default(),
            glide: 0.0,
            stride: 0.0,
            elapsed: 0.0,
            until_call: night.between(100.0, 240.0),
            last_call: "",
            night,
            smooth_outside: None,
            smooth_room: None,
            indoor_room_level: 0.0,
            tube_hum_ramp: 0.0,
            fridge_ramp: 0.0,
            goto_ramp: 0.0,
            smooth_mount_rel: None,
        }
    }
}

impl Soundscape {
    pub fn start(&self, page: &mut Page) -> Result<(), String> {
        page.load_clips("telescope");
        page.load_sounds(include_str!("../sounds/telescope.sounds"))?;
        page.load_sounds(LAYERS)
    }

    pub fn toggle_music(&mut self) {
        self.score.muted = !self.score.muted;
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
        let dt = if dt.is_finite() { dt.clamp(0.0, 1.0) } else { 0.0 };
        let speed = if speed.is_finite() { speed.max(0.0) } else { 0.0 };
        if grounded && speed > 0.4 {
            // About 74 cm per step, lengthening the stride at a brisk walk.
            self.stride += (speed * 1.35).min(2.6) * dt;
            if self.stride >= 1.0 {
                self.stride = self.stride.fract();
                let loud = (0.6 + speed * 0.2).min(1.25);
                let pace = clamp01(speed / 3.6);
                let pitch = lerp(0.92, 1.04, pace);
                page.play(surface.step(), Heard { loud, pitch, dull: 0.15 * (1.0 - pace), at: None });
            }
        }

        // Smooth doorway and room-boundary outdoor ambience transitions to prevent abrupt jumps.
        let target_outside = outdoor_ambience(surface, pos, back_door_open, shed_doors_open);
        let (outside_loud, outside_dull) = match self.smooth_outside {
            Some((prev_loud, prev_dull)) => {
                let a = exp_alpha(dt, 0.085);
                (lerp(prev_loud, target_outside.loud, a), lerp(prev_dull, target_outside.dull, a))
            }
            None => (target_outside.loud, target_outside.dull),
        };
        self.smooth_outside = Some((outside_loud, outside_dull));
        let outside = Heard { loud: outside_loud, dull: outside_dull, ..Heard::default() };

        // Smoothly morph physical room acoustics (house / shed / open dark-sky backyard).
        let target_room = room_acoustics(surface, back_door_open, shed_doors_open);
        let room = match self.smooth_room {
            Some(prev) => {
                let a = exp_alpha(dt, 0.14);
                Room {
                    size: lerp(prev.size, target_room.size, a),
                    open: lerp(prev.open, target_room.open, a),
                    soft: lerp(prev.soft, target_room.soft, a),
                }
            }
            None => target_room,
        };
        self.smooth_room = Some(room);
        page.room(room);

        self.elapsed += dt;
        let [cedar, glass] = self.score.mix(dt, self.elapsed, outside, self.listening.observing);
        page.keep_playing(9, "cedar", cedar);
        page.keep_playing(10, "glass", glass);

        let drift = 0.72 + 0.2 * sin(self.elapsed * 0.19) + 0.14 * sin(self.elapsed * 0.083 + 2.0);
        let calm_left = 0.90 + 0.10 * sin(self.elapsed * 0.05);
        let calm_right = 0.92 + 0.08 * sin(self.elapsed * 0.037 + 1.4);
        // Spread the independent mono recordings across the listener's ears.
        let night =
            |gain, side| Heard { at: Some(Vec3::new(side, 0.0, -1.0)), loud: outside.loud * gain, ..outside };
        page.keep_playing(1, "crickets", night(calm_left, -0.4));
        page.keep_playing(2, "crickets2", night(calm_right, 0.7));
        page.keep_playing(3, "leaves", night(drift, 0.35));
        page.keep_playing(4, "gusts", night(drift * drift, -0.55));

        // Click-free fade-in envelopes for indoor ambience loops (room tone, shed ballast hum, fridge).
        let loop_ramp_step = if dt > 0.0 { (dt / 0.20).min(1.0) } else { 0.0 };
        if surface == Surface::Concrete {
            let target_room_loud = 0.25_f32;
            self.indoor_room_level = if self.indoor_room_level <= 1e-4 {
                target_room_loud * 0.35
            } else {
                lerp(self.indoor_room_level, target_room_loud, exp_alpha(dt, 0.09))
            };
            page.keep_playing(5, "room", Heard { loud: self.indoor_room_level, ..Heard::default() });
            if in_shed_white_light {
                self.tube_hum_ramp = (self.tube_hum_ramp + loop_ramp_step).min(1.0);
                let hum_loud = lerp(0.22, 1.0, smoothstep01(self.tube_hum_ramp));
                page.keep_playing(6, "tube_hum", Heard { loud: hum_loud, ..Heard::default() });
            } else {
                self.tube_hum_ramp = 0.0;
            }
            self.fridge_ramp = 0.0;
        } else if surface == Surface::Wood {
            let target_room_loud = 1.0_f32;
            self.indoor_room_level = if self.indoor_room_level <= 1e-4 {
                0.35
            } else {
                lerp(self.indoor_room_level, target_room_loud, exp_alpha(dt, 0.09))
            };
            page.keep_playing(5, "room", Heard { loud: self.indoor_room_level, ..Heard::default() });
            self.fridge_ramp = (self.fridge_ramp + loop_ramp_step).min(1.0);
            let distance = (pos.x - 5.9).hypot(pos.z + 13.5);
            let fridge_loud = lerp(0.25, 1.0, smoothstep01(self.fridge_ramp)) / (1.0 + distance);
            let open = smoothstep01(self.listening.fridge_open);
            page.keep_playing(
                7,
                "fridge",
                Heard {
                    loud: fridge_loud * lerp(1.0, 1.65, open),
                    dull: lerp(0.48, 0.12, open),
                    ..Heard::default()
                },
            );
            self.tube_hum_ramp = 0.0;
        } else {
            self.indoor_room_level = 0.0;
            self.tube_hum_ramp = 0.0;
            self.fridge_ramp = 0.0;
        }

        // PTFE bearing friction grows louder and brighter with angular speed.
        let glide = clamp01(self.listening.dob_deg_s / 36.0).sqrt();
        self.glide = lerp(self.glide, glide, exp_alpha(dt, 0.065));
        if self.glide > 0.005 {
            page.keep_playing(
                11,
                "dob_glide",
                Heard { loud: self.glide, pitch: lerp(0.68, 1.15, self.glide), ..Heard::default() },
            );
        }

        // Smooth click-free GoTo motor spin-up envelope + smoothed spatial panner position.
        if goto_slewing {
            self.goto_ramp = (self.goto_ramp + dt / 0.32).clamp(0.0, 1.0);
            let eased = smoothstep01(self.goto_ramp);
            let motor_loud = lerp(0.22, 1.0, eased);
            let motor_pitch = lerp(0.82, 1.0, eased) + 0.006 * sin(self.elapsed * 5.2);
            let smoothed_at = match (self.smooth_mount_rel, mount_rel) {
                (Some(prev), Some(curr)) => {
                    let a = exp_alpha(dt, 0.06);
                    Some(prev + (curr - prev) * a)
                }
                (_, curr) => curr,
            };
            self.smooth_mount_rel = smoothed_at;
            let motor =
                Heard { at: smoothed_at, loud: motor_loud, pitch: motor_pitch, dull: outside.dull * 0.5 };
            // The browser keeps the same buffer while a loop ID is alive.
            if self.listening.harmonic {
                page.keep_playing(12, "hm5_motor", motor);
            } else {
                page.keep_playing(8, "goto_motor", motor);
                page.keep_playing(13, "eq5_stepper", motor);
            }
        } else {
            self.goto_ramp = 0.0;
            self.smooth_mount_rel = None;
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

    pub fn on_shed(&self, page: &mut Page, open: bool) {
        page.play(if open { "shed_open" } else { "shed_close" }, Heard::default());
    }

    pub fn on_fridge(&self, page: &mut Page, open: bool) {
        page.play(if open { "seal_release" } else { "seal_close" }, Heard::default());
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
        page.play("detent", Heard { pitch, ..Heard::default() });
        page.play("screw_turn", Heard { pitch, ..Heard::default() });
        if tight_count >= 4 {
            page.play("screw_latch", Heard { pitch, ..Heard::default() });
        }
    }

    /// Soft brass knurled polar or tripod leveling bolt tick.
    pub fn on_bolt_tick(&self, page: &mut Page) {
        page.play("bolt_tick", Heard::default());
        page.play("detent", Heard { loud: 0.48, pitch: 1.16, ..Heard::default() });
    }

    /// Delicate anodized eyepiece filter ring thread or unthread.
    pub fn on_filter_thread(&self, page: &mut Page, attached: bool) {
        let pitch = if attached { 1.06 } else { 0.92 };
        page.play("filter_thread", Heard { pitch, loud: 0.75, ..Heard::default() });
        page.play("detent", Heard { pitch: pitch * 0.84, ..Heard::default() });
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

// Use the same ADPCM decoder as the browser without a runtime dependency.
#[cfg(test)]
#[allow(dead_code, clippy::duplicate_mod)] // tests/audio.rs imports this independently.
#[path = "../../../../crates/sound/src/clips.rs"]
mod packed_audio;

#[cfg(test)]
mod tests {
    use super::*;

    fn approx(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-4
    }

    #[test]
    fn packed_score_wraps_below_normal_transients_at_matched_energy() {
        let bytes = include_bytes!("../assets/telescope.clips");
        let pack = packed_audio::Clips::read(bytes).unwrap();
        for name in ["score_cedar", "score_glass"] {
            let clip = pack.called(name).next().unwrap();
            let samples = clip.samples();
            let rate = clip.rate as usize;
            assert!(samples.len() >= rate * 25);
            assert!(samples.iter().all(|s| s.is_finite() && s.abs() < 0.4));
            let mut steps: Vec<_> = samples.windows(2).map(|w| (w[1] - w[0]).abs()).collect();
            let index = steps.len() * 99 / 100;
            let p99 = *steps.select_nth_unstable_by(index, f32::total_cmp).1;
            let wrap = (samples[0] - samples.last().unwrap()).abs();
            assert!(wrap < p99, "{name} step {wrap} >= p99 {p99}");
            for ms in [50, 100, 200, 250, 500] {
                let n = rate * ms / 1000;
                let energy = |x: &[f32]| x.iter().map(|s| s * s).sum::<f32>();
                let ratio = energy(&samples[..n]) / energy(&samples[samples.len() - n..]);
                assert!((10.0 * ratio.log10()).abs() < 0.8, "{name} {ms} ms edge energy ratio {ratio}");
            }
        }
    }

    #[test]
    fn score_blooms_at_the_eye_and_ducks_smoothly_inside() {
        let mut score = Score::default();
        let yard = Heard::default();
        let mut last = [Heard { loud: 0.0, ..yard }; 2];
        let mut time = 0.0;
        for (room, observing) in [
            (Surface::Grass, false),
            (Surface::Stone, true),
            (Surface::Concrete, false),
            (Surface::Wood, false),
        ] {
            let outside = outdoor_ambience(room, Vec3::ZERO, 0.0, 0.0);
            for _ in 0..600 {
                time += 1.0 / 60.0;
                let layers = score.mix(1.0 / 60.0, time, outside, observing);
                for (current, prev) in layers.iter().zip(last) {
                    assert!((current.loud - prev.loud).abs() < 0.015);
                    assert!((current.dull - prev.dull).abs() < 0.025);
                }
                last = layers;
            }
            let [bed, shimmer] = last;
            match room {
                Surface::Grass => assert!(bed.loud > 0.45 && shimmer.loud == 0.0),
                Surface::Stone => assert!(shimmer.loud > 0.28 && shimmer.loud < bed.loud),
                Surface::Concrete => assert!(bed.loud < 0.31 && bed.dull > 0.5),
                Surface::Wood => assert!(bed.loud < 0.22 && bed.dull > 0.65 && shimmer.loud < 0.001),
                Surface::Deck => unreachable!(),
            }
        }
    }

    #[test]
    fn music_toggle_reverses_without_a_jump_and_preserves_the_yard() {
        let mut sound = Soundscape::default();
        let mut page = Page::default();
        sound.start(&mut page).unwrap();
        sound.listening.observing = true;
        let mut levels = [0.0_f32; 2];
        for frame in 0..800 {
            if matches!(frame, 400 | 410 | 425 | 550) {
                sound.toggle_music();
            }
            let dt = match frame {
                403 => f32::NAN,
                404 => f32::INFINITY,
                405 => -1.0,
                _ => 1.0 / 60.0,
            };
            sound.update(&mut page, Vec3::ZERO, 0.0, true, false, dt);
            if frame == 500 {
                sound.on_bolt_tick(&mut page);
            }
            let heard = page.heard();
            if frame == 500 {
                assert!(heard["detent"] > 0.0);
            }
            assert!(heard["crickets"] > 0.0);
            for (name, prev) in ["cedar", "glass"].into_iter().zip(&mut levels) {
                let gain = heard.get(name).copied().unwrap_or_default();
                assert!((gain - *prev).abs() < 0.035, "{name} frame {frame} {prev} to {gain}");
                if (460..550).contains(&frame) {
                    assert!(!heard.contains_key(name));
                }
                if frame == 399 || frame == 799 {
                    assert!(gain > 0.2);
                }
                *prev = gain;
            }
        }
    }

    #[test]
    fn mount_and_door_sounds_follow_the_hardware() {
        let mut sound = Soundscape::default();
        let mut page = Page::default();
        sound.start(&mut page).unwrap();
        for harmonic in [false, true] {
            sound.listening.harmonic = harmonic;
            sound.update_detailed(&mut page, Vec3::ZERO, 0.0, true, false, 0.0, 0.0, true, None, 0.016);
            let heard = page.heard();
            assert_eq!(heard.contains_key("eq5_stepper"), !harmonic);
            assert_eq!(heard.contains_key("hm5_motor"), harmonic);
            assert!(!heard.contains_key("dob_glide"));
        }
        sound.listening.dob_deg_s = 12.0;
        sound.update(&mut page, Vec3::ZERO, 0.0, true, false, 0.016);
        let glide = page.heard();
        assert!(glide["dob_glide"] > 0.0 && !glide.contains_key("hm5_motor"));
        sound.listening.dob_deg_s = f32::NAN;
        sound.update(&mut page, Vec3::ZERO, 0.0, true, false, 0.016);
        assert!(page.heard()["dob_glide"] < glide["dob_glide"]);
        for open in [true, false] {
            sound.on_shed(&mut page, open);
            sound.on_fridge(&mut page, open);
            let heard = page.heard();
            assert!(heard.contains_key(if open { "shed_open" } else { "shed_close" }));
            assert!(heard.contains_key(if open { "seal_release" } else { "seal_close" }));
        }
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

    #[test]
    fn smooth_goto_ramp_and_room_acoustics_transition_without_clicks() {
        let mut sound = Soundscape::default();
        let mut page = Page::default();
        sound.start(&mut page).unwrap();

        // GoTo motor ramps smoothly from a gentle onset up to steady cruising loudness over ~0.35s.
        let mount = Some(Vec3::new(1.0, 0.0, -1.0));
        sound.update_detailed(&mut page, Vec3::ZERO, 0.0, true, false, 0.0, 1.0, true, mount, 0.016);
        let onset = page.heard()["goto_motor"];
        let mut steady = onset;
        for _ in 0..25 {
            sound.update_detailed(&mut page, Vec3::ZERO, 0.0, true, false, 0.0, 1.0, true, mount, 0.016);
            steady = page.heard()["goto_motor"];
        }
        assert!(
            onset > 0.0 && onset < steady * 0.5,
            "onset={onset:.4} should ramp cleanly to steady={steady:.4}"
        );

        // Room acoustics differentiate closed house, shed, and open night sky.
        let house = room_acoustics(Surface::Wood, 0.0, 0.0);
        let house_open = room_acoustics(Surface::Wood, 1.0, 0.0);
        let shed = room_acoustics(Surface::Concrete, 0.0, 0.0);
        let yard = room_acoustics(Surface::Grass, 0.0, 0.0);
        assert!(house.open < house_open.open && house_open.open < yard.open);
        assert!(shed.soft < house.soft, "concrete/wood shed should be crisper than furnished house");
        assert!(yard.size > house.size && house.size > shed.size);
    }
}
