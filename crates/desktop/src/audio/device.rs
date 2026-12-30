//! The loudspeaker of this computer.
//!
//! A thread of its own opens it, because that can take a while. Without one the game is silent and goes on, and as soon as
//! somebody plugs one in, it is used. The mixer itself runs on a thread that the system makes for each loudspeaker.

use super::{
    AudioOut, Note, Voice,
    desk::Desk,
    echo::Walls,
    mixer::{Mixer, Order, Told, mixer},
    rate::Rate,
};
use crate::clock;
use cpal::{
    Device, ErrorKind, FromSample, SampleFormat, SizedSample, Stream, StreamConfig, SupportedStreamConfig,
    traits::{DeviceTrait, HostTrait, StreamTrait},
};
use das_sound::RATE;
use rtrb::Producer;
use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering::Relaxed},
        mpsc::{Receiver, RecvTimeoutError, Sender, channel},
    },
    time::Duration,
};

/// How often the thread looks whether the loudspeaker is still there, and how often for a new one.
const LOOKS: Duration = Duration::from_millis(300);
const TRIES: Duration = Duration::from_secs(5);
/// A loudspeaker that takes longer to stop is stuck, and nobody waits for it.
const STOPS: Duration = Duration::from_secs(2);

type Line = (Producer<Order>, Arc<Told>);

/// Plays on whatever loudspeaker the computer uses, and on the next one if that changes.
pub struct CpalAudio {
    desk: Desk,
    /// Each loudspeaker comes with a mixer of its own.
    lines: Receiver<Line>,
    /// The thread ends when this is gone, and then says so with the other one.
    bell: Option<Sender<()>>,
    ended: Receiver<()>,
}

impl CpalAudio {
    /// Returns at once. The sound comes a moment later, or never if there is no loudspeaker.
    pub fn start() -> Self {
        let (to_us, lines) = channel();
        let (bell, hears) = channel();
        let (ends, ended) = channel();
        let started = std::thread::Builder::new().name("loudspeaker".to_owned()).spawn(move || {
            keep_open(&to_us, &hears);
            let _ = ends.send(());
        });
        if let Err(problem) = started {
            eprintln!(
                "SILENT: this computer gives us no thread for the sound ({problem}). Close other programs"
            );
        }
        Self { desk: Desk::new(), lines, bell: Some(bell), ended }
    }

    fn desk(&mut self) -> &mut Desk {
        while let Ok((to, told)) = self.lines.try_recv() {
            self.desk.plug_in(to, told);
        }
        &mut self.desk
    }
}

impl Drop for CpalAudio {
    fn drop(&mut self) {
        self.bell = None;
        // The samples may go only once the mixer has let go of them, or it would be the one to give their memory back.
        if self.ended.recv_timeout(STOPS) == Err(RecvTimeoutError::Timeout) {
            std::mem::forget(std::mem::replace(&mut self.desk, Desk::new()));
        }
    }
}

impl AudioOut for CpalAudio {
    fn add(&mut self, sound: usize, samples: Vec<f32>) {
        self.desk().add(sound, samples);
    }
    fn play(&mut self, voices: &[Voice]) {
        self.desk().play(voices);
    }
    fn keep(&mut self, voices: &[Voice]) {
        self.desk().keep(voices);
    }
    fn notes(&mut self, notes: &[Note]) {
        self.desk().notes(notes);
    }
    fn room(&mut self, mix: [f32; 4]) {
        self.desk().room(mix);
    }
    fn volume(&mut self, all: f32, music: f32) {
        self.desk().volume(all, music);
    }
    fn rest(&mut self, rests: bool) {
        self.desk().rest(rests);
    }
    fn report(&mut self) -> String {
        self.desk().report()
    }
}

/// Until nobody wants it any more.
fn keep_open(lines: &Sender<Line>, bell: &Receiver<()>) {
    let walls = Arc::new(Walls::new());
    let mut said = String::new();
    loop {
        let lost = Arc::new(AtomicBool::new(false));
        let wait = match open(&walls, &lost) {
            Ok((stream, line, words)) => {
                println!("sound: {words}");
                said.clear();
                if lines.send(line).is_err() {
                    return;
                }
                while !lost.load(Relaxed) {
                    if bell.recv_timeout(LOOKS) != Err(RecvTimeoutError::Timeout) {
                        return;
                    }
                }
                drop(stream);
                // Mostly there is another one already.
                LOOKS
            }
            Err(problem) => {
                if problem != said {
                    eprintln!(
                        "SILENT: {problem}. The game goes on without sound, and looks again every {} seconds",
                        TRIES.as_secs()
                    );
                    said = problem;
                }
                TRIES
            }
        };
        if bell.recv_timeout(wait) != Err(RecvTimeoutError::Timeout) {
            return;
        }
    }
}

/// Ours if it can, so that nothing has to be worked out. On a Mac that would change it for all other programs too.
fn wanted(device: &Device, own: SupportedStreamConfig) -> SupportedStreamConfig {
    if own.sample_rate() == RATE || cfg!(target_os = "macos") {
        return own;
    }
    let all = device.supported_output_configs();
    let ours = all.ok().and_then(|mut all| {
        all.find_map(|one| {
            let same = one.channels() == own.channels() && one.sample_format() == own.sample_format();
            one.try_with_sample_rate(RATE).filter(|_| same)
        })
    });
    ours.unwrap_or(own)
}

fn open(walls: &Arc<Walls>, lost: &Arc<AtomicBool>) -> Result<(Stream, Line, String), String> {
    let device = cpal::default_host().default_output_device().ok_or("this computer has no loudspeaker")?;
    let name =
        device.description().map_or_else(|_| "a loudspeaker".to_owned(), |about| about.name().to_owned());
    let own = device
        .default_output_config()
        .map_err(|error| format!("{name} does not say what it plays ({error})"))?;
    let wanted = wanted(&device, own);
    let start = |config: SupportedStreamConfig| {
        let (to, told, mixer) = mixer(walls.clone());
        let feed = Feed::new(mixer, told.clone(), config.sample_rate(), config.channels());
        let stream = build(&device, config.sample_format(), config.config(), feed, lost.clone())?;
        stream.play().map_err(|error| error.to_string())?;
        Ok((stream, (to, told), config))
    };
    let started: Result<_, String> =
        start(wanted).or_else(|problem| if wanted == own { Err(problem) } else { start(own) });
    let (stream, line, config) = started.map_err(|error| format!("{name} cannot be used ({error})"))?;
    let words = format!("{name}, {} Hz, {} channels", config.sample_rate(), config.channels());
    Ok((stream, line, words))
}

fn build(
    device: &Device,
    format: SampleFormat,
    config: StreamConfig,
    feed: Feed,
    lost: Arc<AtomicBool>,
) -> Result<Stream, String> {
    fn of<T: SizedSample + FromSample<f32>>(
        device: &Device,
        config: StreamConfig,
        mut feed: Feed,
        lost: Arc<AtomicBool>,
    ) -> Result<Stream, String> {
        let mut is_first = true;
        let play = move |out: &mut [T], _: &cpal::OutputCallbackInfo| {
            if std::mem::take(&mut is_first) {
                hurry();
            }
            feed.fill(out);
        };
        let trouble = move |error: cpal::Error| match error.kind() {
            // It goes on by itself.
            ErrorKind::Xrun | ErrorKind::DeviceChanged | ErrorKind::RealtimeDenied => {}
            _ => lost.store(true, Relaxed),
        };
        let stream = device.build_output_stream(config, play, trouble, Some(Duration::from_secs(5)));
        stream.map_err(|error| error.to_string())
    }
    match format {
        SampleFormat::F32 => of::<f32>(device, config, feed, lost),
        SampleFormat::F64 => of::<f64>(device, config, feed, lost),
        SampleFormat::I8 => of::<i8>(device, config, feed, lost),
        SampleFormat::I16 => of::<i16>(device, config, feed, lost),
        SampleFormat::I24 => of::<cpal::I24>(device, config, feed, lost),
        SampleFormat::I32 => of::<i32>(device, config, feed, lost),
        SampleFormat::U8 => of::<u8>(device, config, feed, lost),
        SampleFormat::U16 => of::<u16>(device, config, feed, lost),
        SampleFormat::U32 => of::<u32>(device, config, feed, lost),
        other => Err(format!("it wants samples as {other}, which is not written yet")),
    }
}

/// Lets the thread that calls it go before all others. A Mac does that by itself, and on Linux a program may not.
fn hurry() {
    #[cfg(windows)]
    {
        use windows::Win32::System::Threading::{
            GetCurrentThread, SetThreadPriority, THREAD_PRIORITY_TIME_CRITICAL,
        };
        // SAFETY: the handle stands for the thread that asks, and is good for as long as that runs. If Windows refuses, the
        // sound has gaps when the computer is busy.
        let _ = unsafe { SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_TIME_CRITICAL) };
    }
}

/// Between the mixer and a loudspeaker with other habits.
struct Feed {
    mixer: Mixer,
    told: Arc<Told>,
    rate: Rate,
    channels: usize,
}

impl Feed {
    fn new(mixer: Mixer, told: Arc<Told>, rate: u32, channels: u16) -> Self {
        Self { mixer, told, rate: Rate::to(rate), channels: usize::from(channels).max(1) }
    }

    fn fill<T: SizedSample + FromSample<f32>>(&mut self, out: &mut [T]) {
        for frame in out.chunks_mut(self.channels) {
            // Between two samples it can be a little louder than both.
            let [left, right] = self.rate.next(|| self.mixer.next()).map(|sample| sample.clamp(-1.0, 1.0));
            match frame {
                [one] => *one = T::from_sample((left + right) * 0.5),
                [first, second, others @ ..] => {
                    *first = T::from_sample(left);
                    *second = T::from_sample(right);
                    // Those in the middle and behind. The two in front have all of it.
                    others.fill(T::EQUILIBRIUM);
                }
                [] => {}
            }
        }
        self.told.look_at_the_clock(clock());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_loudspeaker_gets_samples_in_its_own_way() {
        let walls = Arc::new(Walls::new());
        let tone: Vec<f32> = (0..RATE).map(|i| 0.5 * das_math::sin(i as f32 * 0.05)).collect();
        let feed = |channels| {
            let (to, told, mixer) = mixer(walls.clone());
            let mut desk = Desk::new();
            desk.volume(1.0, 1.0);
            desk.add(0, tone.clone());
            desk.plug_in(to, told.clone());
            let voice = Voice { id: 0, sound: 0, at: das_math::Vec3::X, loud: 0.2, pitch: 1.0, dull: 0.0 };
            desk.play(&[voice]);
            (desk, Feed::new(mixer, told, RATE, channels))
        };
        let (_desk, mut two) = feed(2);
        let mut plain = vec![0.0_f32; 2 * 4800];
        two.fill(&mut plain);
        assert!(plain.iter().any(|sample| sample.abs() > 0.01));
        // A buffer of any size, and six loudspeakers that want whole numbers.
        let (_desk, mut six) = feed(6);
        let mut whole = vec![7_i16; 6 * 4800];
        for part in whole.chunks_mut(6 * 37) {
            six.fill(part);
        }
        for (a, b) in plain.chunks(2).zip(whole.chunks(6)) {
            for (a, b) in a.iter().zip(b) {
                assert!((a * 32768.0 - f32::from(*b)).abs() <= 1.0, "{a} became {b}");
            }
            assert_eq!(b[2..], [0; 4]);
        }
        let (_desk, mut one) = feed(1);
        let mut both = vec![0.0_f32; 4800];
        one.fill(&mut both);
        assert!(plain.chunks(2).zip(&both).all(|(two, one)| ((two[0] + two[1]) * 0.5 - one).abs() < 1e-6));
    }

    /// On a computer without a loudspeaker this takes the way that a game takes there.
    #[test]
    fn without_a_loudspeaker_the_game_goes_on() {
        let start = std::time::Instant::now();
        let mut audio = CpalAudio::start();
        assert!(start.elapsed().as_secs_f32() < 1.0, "a window would have to wait for the sound");
        audio.volume(0.0, 0.0);
        audio.add(0, vec![0.1; 4800]);
        for _ in 0..20 {
            audio.play(&[Voice { id: 0, sound: 0, at: das_math::Vec3::X, loud: 0.2, pitch: 1.0, dull: 0.0 }]);
            audio.keep(&[Voice { id: 3, sound: 0, at: das_math::Vec3::X, loud: 0.2, pitch: 1.0, dull: 0.0 }]);
            std::thread::sleep(Duration::from_millis(10));
        }
        assert!(audio.report().contains("1 takes made"), "{}", audio.report());
        let start = std::time::Instant::now();
        drop(audio);
        assert!(start.elapsed() < STOPS + Duration::from_secs(1), "the end of the game waits for the sound");
    }
}
