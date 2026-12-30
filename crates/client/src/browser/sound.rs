//! Plays what the game asks for. Runs on the page thread, because browsers allow sound nowhere else.

use super::Fallible;
use crate::{Heard, voices::Voices};
use das_math::Random;
use das_sound::{Echo, arrives, highest};
use std::collections::HashMap;
use web_sys::{
    AnalyserNode, AudioBuffer, AudioBufferSourceNode, AudioContext, BiquadFilterNode, BiquadFilterType,
    GainNode, PannerNode, PanningModelType,
};

/// Sounds that start in the same picture and are this many or more are too many to tell apart.
const MOST_AT_ONCE: usize = 24;

struct Voice {
    source: AudioBufferSourceNode,
    filter: BiquadFilterNode,
    gain: GainNode,
    panner: PannerNode,
    /// How much of it goes to the walls.
    walls: GainNode,
}

struct Out {
    context: AudioContext,
    /// Everything goes through this one, which is also the volume.
    all: GainNode,
    /// Hears what the player hears, for those who cannot: tools and tests.
    meter: AnalyserNode,
    /// The loudest since the last report, and how many sounds began.
    heard: (f32, u32),
    /// What goes to the walls, and how loud each kind of room answers.
    echo: GainNode,
    rooms: Vec<GainNode>,
    /// All notes go through this one, past the room and past directions.
    music: GainNode,
    /// All takes of each sound, and which one was played last.
    buffers: Vec<(Vec<AudioBuffer>, usize)>,
    random: Random,
    looping: HashMap<u32, Voice>,
    voices: Voices,
    /// What plays once, and when it ends.
    begun: HashMap<u64, (Voice, f64)>,
}

#[derive(Default)]
pub struct Speaker {
    /// Kept until the player clicks. Before that, browsers stay silent.
    waiting: Vec<(usize, Vec<f32>)>,
    room: [f32; 4],
    out: Option<Out>,
    volume: f32,
    music: f32,
}

impl Speaker {
    pub fn new() -> Self {
        Self { volume: 0.7, music: 0.7, ..Self::default() }
    }

    /// One more take of a sound. They come in any order.
    pub fn add(&mut self, sound: usize, samples: Vec<f32>) -> Fallible {
        match &mut self.out {
            Some(out) => out.add(sound, &samples),
            None => {
                self.waiting.push((sound, samples));
                Ok(())
            }
        }
    }

    pub fn volume(&mut self, volume: f32) {
        self.volume = volume.clamp(0.0, 1.0);
        if let Some(out) = &self.out {
            out.all.gain().set_value(self.volume * self.volume);
        }
    }

    pub fn music(&mut self, volume: f32) {
        self.music = volume.clamp(0.0, 1.0);
        if let Some(out) = &self.out {
            out.music.gain().set_value(self.music * self.music);
        }
    }

    /// Nobody wants to hear a game that is behind another tab.
    pub fn rest(&self, rests: bool) -> Fallible {
        if let Some(out) = &self.out {
            let _ = if rests { out.context.suspend()? } else { out.context.resume()? };
        }
        Ok(())
    }

    /// Call when the player clicks or presses a key.
    pub fn wake(&mut self) -> Fallible {
        if let Some(out) = &self.out {
            if out.context.state() == web_sys::AudioContextState::Suspended {
                let _ = out.context.resume()?;
            }
            return Ok(());
        }
        let context = AudioContext::new()?;
        let all = context.create_gain()?;
        all.gain().set_value(self.volume * self.volume);
        let limit = context.create_dynamics_compressor()?;
        limit.threshold().set_value(-14.0);
        limit.ratio().set_value(6.0);
        limit.attack().set_value(0.002);
        limit.release().set_value(0.18);
        all.connect_with_audio_node(&limit)?;
        // Even then several bangs at once can be more than a loudspeaker can do. This bends them instead of cutting them off.
        let room = context.create_gain()?;
        room.gain().set_value(1.0 / HEADROOM);
        let bend = context.create_wave_shaper()?;
        bend.set_curve_opt_f32_slice(Some(&mut soft_ceiling()));
        limit.connect_with_audio_node(&room)?;
        room.connect_with_audio_node(&bend)?;
        bend.connect_with_audio_node(&context.destination())?;
        let meter = context.create_analyser()?;
        meter.set_fft_size(2048);
        bend.connect_with_audio_node(&meter)?;
        let echo = context.create_gain()?;
        let mut rooms = Vec::new();
        for (kind, share) in Echo::ALL.into_iter().zip(self.room) {
            let walls = context.create_convolver()?;
            // They are all as strong already.
            walls.set_normalize(false);
            let rate = context.sample_rate();
            let ears = kind.samples(rate);
            let buffer = context.create_buffer(2, ears[0].len().max(1) as u32, rate)?;
            for (ear, samples) in ears.iter().enumerate() {
                buffer.copy_to_channel(samples, ear as i32)?;
            }
            walls.set_buffer(Some(&buffer));
            let loud = context.create_gain()?;
            loud.gain().set_value(share);
            echo.connect_with_audio_node(&walls)?;
            walls.connect_with_audio_node(&loud)?;
            loud.connect_with_audio_node(&all)?;
            rooms.push(loud);
        }
        let music = context.create_gain()?;
        music.gain().set_value(self.music * self.music);
        music.connect_with_audio_node(&all)?;
        let mut out = Out {
            context,
            all,
            meter,
            heard: (0.0, 0),
            echo,
            rooms,
            music,
            buffers: Vec::new(),
            random: Random::new(5),
            looping: HashMap::new(),
            voices: Voices::default(),
            begun: HashMap::new(),
        };
        for (sound, samples) in self.waiting.drain(..) {
            out.add(sound, &samples)?;
        }
        self.out = Some(out);
        Ok(())
    }

    /// Listens for a moment. Called often.
    pub fn listen(&mut self) {
        if let Some(out) = &mut self.out {
            let mut now = [0.0_f32; 2048];
            out.meter.get_float_time_domain_data(&mut now);
            out.heard.0 = now.iter().fold(out.heard.0, |most, s| most.max(s.abs()));
        }
    }

    /// What was heard since the last time, in words.
    pub fn report(&mut self) -> String {
        let Some(out) = &mut self.out else { return "no sound before the first click".to_owned() };
        let (most, count) = std::mem::take(&mut out.heard);
        let made: usize = out.buffers.iter().map(|(takes, _)| takes.len()).sum();
        let loud =
            if most > 1e-5 { format!("{:.0} dB at most", 20.0 * most.log10()) } else { "silence".to_owned() };
        let room = self.room.map(|share| format!("{share:.2}")).join(" ");
        format!("sound: {count} began, {loud}, {made} takes made, echo {room}")
    }

    /// Seven numbers for each sound. See `Heard::numbers`.
    pub fn play(&mut self, plays: &[f32]) -> Fallible {
        let Some(out) = &mut self.out else { return Ok(()) };
        let mut plays: Vec<&[f32; 7]> = plays.as_chunks().0.iter().collect();
        plays.sort_by(|a, b| b[4].total_cmp(&a[4]));
        for play in plays.into_iter().take(MOST_AT_ONCE) {
            let now = out.context.current_time();
            let Some((takes, last)) = out.buffers.get(play[0] as usize) else { continue };
            let Some(take) = takes.get(*last) else { continue };
            let lasts = take.duration() / f64::from(play[5].max(0.1)) + f64::from(arrives(metres(play)));
            let Some(new) = out.voices.ask(now, play[0] as u32, play[4], lasts) else { continue };
            if let Some((old, _)) = new.instead_of.and_then(|old| out.begun.remove(&old)) {
                old.end(now + 0.03);
            }
            if let Some(voice) = out.voice(play, false)? {
                out.begun.insert(new.number, (voice, now + lasts));
            }
        }
        let now = out.context.current_time();
        out.begun.retain(|_, (_, ends)| *ends > now);
        Ok(())
    }

    /// Four numbers for each note: sound, loudness, pitch, and seconds from now. The browser starts them on the sample.
    pub fn play_notes(&mut self, notes: &[f32]) -> Fallible {
        let Some(out) = &mut self.out else { return Ok(()) };
        // While the browser holds all sound back, its clock stands, and everything would come at once later.
        if out.context.state() != web_sys::AudioContextState::Running {
            return Ok(());
        }
        for [sound, loud, pitch, after] in notes.as_chunks().0 {
            let Some(buffer) = out.next_take(*sound as usize) else { continue };
            let source = out.context.create_buffer_source()?;
            source.set_buffer(Some(&buffer));
            source.playback_rate().set_value(*pitch);
            let gain = out.context.create_gain()?;
            gain.gain().set_value(*loud);
            source.connect_with_audio_node(&gain)?;
            gain.connect_with_audio_node(&out.music)?;
            source.start_with_when(out.context.current_time() + f64::from(*after))?;
        }
        Ok(())
    }

    /// Eight numbers for each: which one it is, and then the same seven.
    pub fn keep(&mut self, loops: &[f32]) -> Fallible {
        let Some(out) = &mut self.out else { return Ok(()) };
        let wanted: HashMap<u32, &[f32]> =
            loops.as_chunks::<8>().0.iter().map(|one| (one[0] as u32, &one[1..])).collect();
        out.looping.retain(|id, voice| {
            let stays = wanted.contains_key(id);
            if !stays {
                voice.end(out.context.current_time() + 0.3);
            }
            stays
        });
        for (id, play) in wanted {
            if let Some(voice) = out.looping.get(&id) {
                let soon = out.context.current_time();
                voice.gain.gain().set_target_at_time(play[4], soon, 0.08)?;
                voice.source.playback_rate().set_target_at_time(play[5], soon, 0.05)?;
                voice.filter.frequency().set_target_at_time(highest(play[6], metres(play)), soon, 0.08)?;
                voice.walls.gain().set_target_at_time(to_walls(metres(play)), soon, 0.08)?;
                place(&voice.panner, play);
            } else if let Some(voice) = out.voice(play, true)? {
                out.looping.insert(id, voice);
            }
        }
        Ok(())
    }

    /// How much of each [`Echo`] is heard here.
    pub fn room(&mut self, mix: &[f32]) {
        for (own, new) in self.room.iter_mut().zip(mix) {
            *own = *new;
        }
        if let Some(out) = &self.out {
            for (room, share) in out.rooms.iter().zip(self.room) {
                let _ = room.gain().set_target_at_time(share, out.context.current_time(), 0.15);
            }
        }
    }
}

/// The loudest that the last step takes, compared to the loudest that a loudspeaker can do.
const HEADROOM: f32 = 6.0;

/// Straight up to about 0.6, and from there bent towards 0.97.
fn soft_ceiling() -> Vec<f32> {
    let bent = |x: f32| {
        let (from, most) = (0.6, 0.97);
        let far = x.abs();
        let over = ((far - from) / (most - from)).max(0.0);
        let bent = far.min(from) + (most - from) * over / (1.0 + over);
        bent * x.signum()
    };
    let points = 4097;
    (0..points).map(|i| bent((i as f32 / (points - 1) as f32 * 2.0 - 1.0) * HEADROOM)).collect()
}

impl Voice {
    /// Fades until then.
    fn end(&self, at: f64) {
        let _ = self.gain.gain().linear_ramp_to_value_at_time(0.0, at);
        let _ = AsRef::<web_sys::AudioScheduledSourceNode>::as_ref(&self.source).stop_with_when(at);
    }
}

fn metres(play: &[f32]) -> f32 {
    (play[1] * play[1] + play[2] * play[2] + play[3] * play[3]).sqrt()
}

/// The way to the ear takes more from a sound than the way to all walls, so what is far away is mostly echo.
fn to_walls(metres: f32) -> f32 {
    (Heard::NEAR + metres) / (Heard::NEAR + metres * 0.45)
}

fn place(panner: &PannerNode, play: &[f32]) {
    // Something right at the ear has no direction. Straight ahead is the same to both ears.
    let at = if play[1..4].iter().all(|part| part.abs() < 0.02) {
        [0.0, 0.0, -1.0]
    } else {
        [play[1], play[2], play[3]]
    };
    let long = (at[0] * at[0] + at[1] * at[1] + at[2] * at[2]).sqrt();
    panner.position_x().set_value(at[0] / long);
    panner.position_y().set_value(at[1] / long);
    panner.position_z().set_value(at[2] / long);
}

impl Out {
    fn add(&mut self, sound: usize, samples: &[f32]) -> Fallible {
        let buffer = self.context.create_buffer(1, samples.len().max(1) as u32, das_sound::RATE as f32)?;
        buffer.copy_to_channel(samples, 0)?;
        if self.buffers.len() <= sound {
            self.buffers.resize_with(sound + 1, Default::default);
        }
        self.buffers[sound].0.push(buffer);
        Ok(())
    }

    /// Never the same take twice in a row, if there are more. `None` while none is made yet.
    fn next_take(&mut self, sound: usize) -> Option<AudioBuffer> {
        let (takes, last) = self.buffers.get_mut(sound)?;
        if takes.len() > 1 {
            *last = (*last + 1 + self.random.below(takes.len() as u32 - 1) as usize) % takes.len();
        }
        takes.get(*last).cloned()
    }

    fn voice(&mut self, play: &[f32], loops: bool) -> Fallible<Option<Voice>> {
        let Some(buffer) = self.next_take(play[0] as usize) else { return Ok(None) };
        let context = &self.context;
        let metres = metres(play);
        let source = context.create_buffer_source()?;
        source.set_buffer(Some(&buffer));
        source.set_loop(loops);
        source.playback_rate().set_value(play[5]);
        let filter = context.create_biquad_filter()?;
        filter.set_type(BiquadFilterType::Lowpass);
        filter.frequency().set_value(highest(play[6], metres));
        let gain = context.create_gain()?;
        gain.gain().set_value(play[4]);
        let panner = context.create_panner()?;
        // The better kind is dear. A few near sounds get it.
        panner.set_panning_model(if play[4] > 0.25 {
            PanningModelType::Hrtf
        } else {
            PanningModelType::Equalpower
        });
        place(&panner, play);
        source.connect_with_audio_node(&filter)?;
        filter.connect_with_audio_node(&gain)?;
        gain.connect_with_audio_node(&panner)?;
        panner.connect_with_audio_node(&self.all)?;
        self.heard.1 += 1;
        let walls = context.create_gain()?;
        walls.gain().set_value(to_walls(metres));
        gain.connect_with_audio_node(&walls)?;
        walls.connect_with_audio_node(&self.echo)?;
        // One sees a far explosion before one hears it.
        let late = if loops { 0.0 } else { arrives(metres) };
        source.start_with_when(context.current_time() + f64::from(late))?;
        Ok(Some(Voice { source, filter, gain, panner, walls }))
    }
}
