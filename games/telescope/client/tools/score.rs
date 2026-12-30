//! Offline mastering step for audio.py. The general importer peak-normalizes
//! every family. Encode the two matched mixes directly to keep their levels.
#[path = "../../../../crates/sound/src/clips.rs"]
pub mod clips;

use clips::{Clip, Clips};
use std::fs;
use std::path::Path;

const RATE: usize = 24_000;

fn samples(path: &Path) -> Vec<f32> {
    fs::read(path)
        .expect("missing PCM input, run tools/audio.py")
        .as_chunks::<4>()
        .0
        .iter()
        .map(|bytes| f32::from_le_bytes(*bytes))
        .collect()
}

fn main() -> Result<(), String> {
    let folder = std::env::args().nth(1).expect("run this helper from tools/audio.py");
    let dir = Path::new(&folder);
    let path = dir.join("effects.clips");
    let mut pack = Clips::read(&fs::read(&path).expect("import the effects first with tools/audio.py"))?;
    // Source start in seconds, period, trim in dB, then a quiet zero crossing
    // with similar energy on both sides of the raw AND engine's 250 ms seam.
    for (name, start, seconds, db, crossing) in
        [("cedar", 6, 29.5, 0.0, 242_989), ("glass", 1, 25.75, -9.0, 430_465)]
    {
        let stem = samples(&dir.join(format!("{name}.pcm")));
        let wind = samples(&dir.join(format!("{name}-wind.pcm")));
        let period = (seconds * RATE as f32) as usize;
        let overlap = RATE * 4;
        let trim = 10_f32.powf(db / 20.0);
        let mut mix: Vec<_> = stem
            .iter()
            .skip(start * RATE)
            .zip(wind)
            .take(period + overlap)
            .map(|(pad, air)| pad * trim + air * 0.085)
            .collect();
        assert_eq!(mix.len(), period + overlap, "short {name} input, check the source WAV and wind bed");
        for i in 0..overlap {
            let (head, tail) = (std::f32::consts::FRAC_PI_2 * i as f32 / overlap as f32).sin_cos();
            mix[i] = head * mix[i] + tail * mix[period + i];
        }
        mix.truncate(period);
        mix.rotate_left(crossing);
        assert!(mix.iter().all(|x| x.abs() < 1.0), "check {name} source level before packing");
        let source = format!(
            "Telescope Simulator Fal Lab, {name}.wav (Fal generation terms), with Wind in the Trees by Joseph Sardin, BigSoundBank (CC0 1.0). See games/telescope/AUDIO_CREDITS.md"
        );
        let clip = Clip::new(&format!("score_{name}"), &source, RATE as u32, &mix);
        let pcm: Vec<_> = clip.samples().into_iter().flat_map(f32::to_le_bytes).collect();
        fs::write(dir.join(format!("{name}-decoded.pcm")), pcm).map_err(|e| e.to_string())?;
        pack.all.push(clip);
    }
    fs::write(dir.join("telescope.clips"), pack.to_bytes()).map_err(|e| e.to_string())
}
