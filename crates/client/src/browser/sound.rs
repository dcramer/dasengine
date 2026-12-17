//! Plays what the game asks for. Runs on the page thread, because browsers allow sound nowhere else.

use super::Fallible;
use das_math::Random;
use std::collections::HashMap;
use wasm_bindgen::JsCast;
use web_sys::{
    AudioBuffer, AudioBufferSourceNode, AudioContext, BiquadFilterNode, BiquadFilterType, ConvolverNode,
    GainNode, PannerNode, PanningModelType,
};

/// Sounds that start in the same picture and are this many or more are too many to tell apart.
const MOST_AT_ONCE: usize = 24;

struct Voice {
    source: AudioBufferSourceNode,
    filter: BiquadFilterNode,
    gain: GainNode,
    panner: PannerNode,
}

struct Out {
    context: AudioContext,
    /// Everything goes through this one, which is also the volume.
    all: GainNode,
    echo: GainNode,
    /// All notes go through this one, past the room and past directions.
    music: GainNode,
    buffers: Vec<AudioBuffer>,
    looping: HashMap<u32, Voice>,
}

#[derive(Default)]
pub struct Speaker {
    /// Kept until the player clicks. Before that, browsers stay silent.
    waiting: Vec<(Vec<f32>, bool)>,
    out: Option<Out>,
    volume: f32,
    music: f32,
}

impl Speaker {
    pub fn new() -> Self {
        Self { volume: 0.7, music: 0.7, ..Self::default() }
    }

    pub fn add(&mut self, samples: Vec<f32>, loops: bool) -> Fallible {
        if let Some(out) = &mut self.out {
            let buffer = out.buffer(&samples)?;
            out.buffers.push(buffer);
        }
        self.waiting.push((samples, loops));
        Ok(())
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
        limit.connect_with_audio_node(&context.destination())?;
        let echo = context.create_gain()?;
        let room: ConvolverNode = context.create_convolver()?;
        room.set_buffer(Some(&room_of(&context)?));
        echo.connect_with_audio_node(&room)?;
        room.connect_with_audio_node(&all)?;
        let music = context.create_gain()?;
        music.gain().set_value(self.music * self.music);
        music.connect_with_audio_node(&all)?;
        let mut out = Out { context, all, echo, music, buffers: Vec::new(), looping: HashMap::new() };
        for (samples, _) in &self.waiting {
            let buffer = out.buffer(samples)?;
            out.buffers.push(buffer);
        }
        self.out = Some(out);
        Ok(())
    }

    /// Seven numbers for each sound. See `Heard::numbers`.
    pub fn play(&mut self, plays: &[f32]) -> Fallible {
        let Some(out) = &self.out else { return Ok(()) };
        let mut plays: Vec<&[f32; 7]> = plays.as_chunks().0.iter().collect();
        plays.sort_by(|a, b| b[4].total_cmp(&a[4]));
        for play in plays.into_iter().take(MOST_AT_ONCE) {
            out.voice(play, false)?;
        }
        Ok(())
    }

    /// Four numbers for each note: sound, loudness, pitch, and seconds from now. The browser starts them on the sample.
    pub fn play_notes(&mut self, notes: &[f32]) -> Fallible {
        let Some(out) = &self.out else { return Ok(()) };
        // While the browser holds all sound back, its clock stands, and everything would come at once later.
        if out.context.state() != web_sys::AudioContextState::Running {
            return Ok(());
        }
        for [sound, loud, pitch, after] in notes.as_chunks().0 {
            let buffer = out.buffers.get(*sound as usize).ok_or("there is no such sound")?;
            let source = out.context.create_buffer_source()?;
            source.set_buffer(Some(buffer));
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
                let end = out.context.current_time() + 0.3;
                let _ = voice.gain.gain().linear_ramp_to_value_at_time(0.0, end);
                let _ = AsRef::<web_sys::AudioScheduledSourceNode>::as_ref(&voice.source).stop_with_when(end);
            }
            stays
        });
        for (id, play) in wanted {
            if let Some(voice) = out.looping.get(&id) {
                let soon = out.context.current_time();
                voice.gain.gain().set_target_at_time(play[4], soon, 0.08)?;
                voice.source.playback_rate().set_target_at_time(play[5], soon, 0.05)?;
                voice.filter.frequency().set_target_at_time(cut(play[6]), soon, 0.08)?;
                place(&voice.panner, play);
            } else {
                let voice = out.voice(play, true)?;
                out.looping.insert(id, voice);
            }
        }
        Ok(())
    }

    pub fn echo(&self, amount: f32) {
        if let Some(out) = &self.out {
            let _ = out.echo.gain().set_target_at_time(amount, out.context.current_time(), 0.3);
        }
    }
}

/// Walls take the high parts first.
fn cut(dull: f32) -> f32 {
    18_000.0 * das_math::exp(-dull.clamp(0.0, 1.0) * 3.6)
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
    fn buffer(&self, samples: &[f32]) -> Fallible<AudioBuffer> {
        let buffer = self.context.create_buffer(1, samples.len().max(1) as u32, das_sound::RATE as f32)?;
        buffer.copy_to_channel(samples, 0)?;
        Ok(buffer)
    }

    fn voice(&self, play: &[f32], loops: bool) -> Fallible<Voice> {
        let context = &self.context;
        let buffer = self.buffers.get(play[0] as usize).ok_or("there is no such sound")?;
        let source = context.create_buffer_source()?;
        source.set_buffer(Some(buffer));
        source.set_loop(loops);
        source.playback_rate().set_value(play[5]);
        let filter = context.create_biquad_filter()?;
        filter.set_type(BiquadFilterType::Lowpass);
        filter.frequency().set_value(cut(play[6]));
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
        gain.connect_with_audio_node(&self.echo)?;
        source.start()?;
        Ok(Voice { source, filter, gain, panner })
    }
}

/// What a hard room of middle size gives back: noise that dies away, and duller all the time.
fn room_of(context: &AudioContext) -> Fallible<AudioBuffer> {
    let rate = context.sample_rate();
    let count = (rate * 1.3) as usize;
    let buffer = context.create_buffer(2, count as u32, rate)?;
    let mut random = Random::new(11);
    for ear in 0..2 {
        let mut last = 0.0;
        let samples: Vec<f32> = (0..count)
            .map(|i| {
                let time = i as f32 / rate;
                let keep = 0.35 + 0.6 * (time / 1.3).min(1.0);
                last = last * keep + random.between(-1.0, 1.0) * (1.0 - keep);
                let begins = (time * 60.0).min(1.0);
                last * das_math::exp(-time * 4.8) * begins * 0.5
            })
            .collect();
        buffer.copy_to_channel(&samples, ear)?;
    }
    let _: &wasm_bindgen::JsValue = buffer.unchecked_ref();
    Ok(buffer)
}
