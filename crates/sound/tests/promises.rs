//! What das_sound promises. See trust.toml.

use das_sound::{RATE, Sound};

fn one(text: &str) -> Vec<f32> {
    Sound::read(text).unwrap_or_else(|problem| panic!("{problem}"))[0].samples()
}

/// How often the samples go from below zero to above it, in each second.
fn pitch(samples: &[f32]) -> f32 {
    let up = samples.windows(2).filter(|pair| pair[0] < 0.0 && pair[1] >= 0.0).count();
    up as f32 / (samples.len() as f32 / RATE as f32)
}

fn loudness(samples: &[f32]) -> f32 {
    (samples.iter().map(|s| s * s).sum::<f32>() / samples.len().max(1) as f32).sqrt()
}

#[test]
fn a_tone_has_its_pitch_and_a_fade_fades() {
    let tone = one("sound a\ntone for 1 loud 0.5 from 440");
    assert!((pitch(&tone) - 440.0).abs() < 2.0, "{} Hz", pitch(&tone));
    let faded = one("sound a\ntone for 1 loud 0.5 fade 7 from 440");
    let (early, late) = (loudness(&faded[..3200]), loudness(&faded[28_000..]));
    assert!(late < early * 0.01, "{early} and then {late}");
    let slid = one("sound a\ntone for 1 loud 0.5 from 200 to 800");
    assert!(pitch(&slid[..3200]) < 300.0 && pitch(&slid[28_000..]) > 650.0);
}

#[test]
fn filters_keep_their_side() {
    let all = one("sound a\nnoise for 0.5 loud 0.5");
    let dull = one("sound a\nnoise for 0.5 loud 0.5 low 300");
    let thin = one("sound a\nnoise for 0.5 loud 0.5 high 6000");
    assert!(pitch(&dull) < 500.0 && pitch(&all) > 5000.0 && pitch(&thin) > pitch(&all));
    assert!(loudness(&dull) < loudness(&all));
}

#[test]
fn a_loop_has_no_seam() {
    let hum = one("sound a loop\ntone for 2 loud 0.4 from 60\nnoise for 2 loud 0.2 low 500");
    let step = |a: f32, b: f32| (a - b).abs();
    let most = hum.windows(2).map(|pair| step(pair[0], pair[1])).fold(0.0, f32::max);
    assert!(step(hum[0], *hum.last().unwrap()) <= most * 1.5, "it clicks when it starts again");
    // Nor a hole: around the seam it is as loud as everywhere else.
    let whistle = one("sound a loop\ntone for 2 loud 0.3 from 1200");
    let power = |part: &mut dyn Iterator<Item = &f32>| {
        let (sum, count) = part.fold((0.0, 0), |(sum, count), s| (sum + s * s, count + 1));
        (sum / count as f32).sqrt()
    };
    let near = das_sound::RATE as usize / 1200 / 2;
    let seam = power(&mut whistle[..near].iter().chain(&whistle[whistle.len() - near..]));
    let all = power(&mut whistle.iter());
    assert!(seam > all * 0.8, "it fades at the seam: {seam} there, {all} in all");
}

#[test]
fn samples_are_the_same_every_time_and_never_too_loud() {
    let text = "sound a\nnoise for 0.4 loud 3 drive 4\nring for 0.5 loud 2 fade 5 from 900\ntone for 0.3 loud 2 from 90 to 30 shape saw wobble 6 0.1";
    let samples = one(text);
    assert_eq!(samples, one(text));
    assert!(samples.iter().all(|s| s.is_finite() && s.abs() <= 1.0));
    let after = Sound::read(&format!("sound first\ntone for 0.1\n{text}")).unwrap();
    assert_eq!(after[1].samples(), samples, "another sound before it changes nothing");
}

#[test]
fn mistakes_are_explained() {
    for (text, told) in [
        ("tone for 1", "after a line with sound"),
        ("sound a", "has no layers"),
        ("sound a\nsound a\ntone", "two sounds"),
        ("sound a\ntone for x", "comes one number"),
        ("sound a\ntone long 1", "\"long\" is nothing known"),
        ("sound a\nbeep", "\"beep\" is nothing known"),
        ("sound a\nnoise shape saw", "only a tone"),
        ("sound a\ntone for 99", "may last"),
        ("sound a loud", "after the name"),
    ] {
        let problem = Sound::read(text).unwrap_err();
        assert!(problem.contains(told), "{text}: \"{problem}\" does not say {told}");
    }
}

#[test]
#[ignore = "for release builds: cargo das check runs it"]
fn budget_a_second_of_sound() {
    let sound = "sound a\nnoise for 1 loud 1 fade 4 low 4000 300\ntone for 1 loud 1 from 100 to 40\nring for 1 loud 0.3 from 800";
    let start = std::time::Instant::now();
    assert!(!one(sound).is_empty());
    let took = start.elapsed().as_secs_f32() * 1000.0;
    println!("a second of sound with 3 layers: {took:.1} ms");
    assert!(took < 60.0);
}
