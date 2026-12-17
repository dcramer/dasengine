//! What das_sound promises. See trust.toml.

use das_math::{Random, sin};
use das_sound::{Clip, Clips, Echo, RATE, Room, Sound, arrives, highest};

const TENTH: usize = RATE as usize / 10;
const LATE: usize = RATE as usize * 7 / 8;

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
    let (early, late) = (loudness(&faded[..TENTH]), loudness(&faded[LATE..]));
    assert!(late < early * 0.01, "{early} and then {late}");
    let slid = one("sound a\ntone for 1 loud 0.5 from 200 to 800");
    assert!(pitch(&slid[..TENTH]) < 300.0 && pitch(&slid[LATE..]) > 650.0);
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
        ("sound a\nstruck stuff cheese", "after \"stuff\" comes one of steel, sheet, glass"),
    ] {
        let problem = Sound::read(text).unwrap_err();
        assert!(problem.contains(told), "{text}: \"{problem}\" does not say {told}");
    }
}

#[test]
#[ignore = "for release builds: cargo das check runs it"]
fn budget_a_second_of_sound() {
    let sound = "sound a\nnoise for 1 loud 1 fade 4 low 4000 300\ntone for 1 loud 1 from 100 to 40\nring for 1 loud 0.3 from 800";
    let natural = "sound a\nstruck for 1 stuff steel\ngrains for 1 many 60\nblast for 1";
    let start = std::time::Instant::now();
    assert!(!one(natural).is_empty());
    println!("a second of struck, grains and a blast: {:.1} ms", start.elapsed().as_secs_f32() * 1000.0);
    let start = std::time::Instant::now();
    assert!(!one(sound).is_empty());
    let took = start.elapsed().as_secs_f32() * 1000.0;
    println!("a second of sound with 3 layers: {took:.1} ms");
    assert!(took < 60.0);
}

/// How much of the power is above a pitch.
fn above(samples: &[f32], pitch: f32) -> f32 {
    let open = 1.0 - das_math::exp(-std::f32::consts::TAU * pitch / RATE as f32);
    let (mut low, mut high, mut all) = (0.0, 0.0, 0.0);
    for s in samples {
        low += (s - low) * open;
        high += (s - low) * (s - low);
        all += s * s;
    }
    high / all.max(1e-9)
}

/// Seconds until it is a hundredth as strong as at its loudest.
fn rings_for(samples: &[f32]) -> f32 {
    let most = samples.iter().fold(0.0_f32, |most, s| most.max(s.abs()));
    samples.iter().rposition(|s| s.abs() > most * 0.1).unwrap_or(0) as f32 / RATE as f32
}

#[test]
fn what_is_struck_sounds_like_its_stuff() {
    let struck = |stuff: &str, size: f32, hard: f32| {
        one(&format!("sound a\nstruck for 3 loud 0.7 stuff {stuff} size {size} hard {hard}"))
    };
    let [steel, wood, flesh] = ["steel", "wood", "flesh"].map(|stuff| rings_for(&struck(stuff, 0.2, 0.8)));
    assert!(steel > wood * 4.0 && wood > 0.01 && flesh < 0.2, "{steel} {wood} {flesh}");
    assert!(
        pitch(&struck("steel", 0.1, 0.9)) > pitch(&struck("steel", 0.6, 0.9)) * 2.0,
        "small things are higher"
    );
    let (soft, hard) = (struck("stone", 0.1, 0.1), struck("stone", 0.1, 1.0));
    assert!(above(&hard, 3000.0) > above(&soft, 3000.0) * 2.0, "a hard blow is brighter");
}

#[test]
fn a_larger_blast_is_longer_and_deeper() {
    let blast = |size: f32| one(&format!("sound a\nblast for 3 loud 0.7 size {size}"));
    let (pistol, bomb) = (blast(0.1), blast(3.0));
    assert!(rings_for(&bomb) > rings_for(&pistol) * 2.0, "{} {}", rings_for(&pistol), rings_for(&bomb));
    assert!(
        above(&pistol, 1500.0) > above(&bomb, 1500.0),
        "{} {}",
        above(&pistol, 1500.0),
        above(&bomb, 1500.0)
    );
    // It begins at once, and nothing comes before it.
    let most = pistol.iter().fold(0.0_f32, |most, s| most.max(s.abs()));
    assert!(pistol.iter().position(|s| s.abs() > most * 0.7).unwrap() < RATE as usize / 200);
}

#[test]
fn a_larger_throat_is_darker_and_pieces_end_sooner_the_fewer_there_are() {
    let voice =
        |size: f32| one(&format!("sound a\nvoice for 1 loud 0.7 from 110 to 90 size {size} mouth 0.6"));
    assert!(above(&voice(0.6), 1200.0) > above(&voice(2.5), 1200.0) * 1.5);
    let grains =
        |many: u32| one(&format!("sound a\ngrains for 1 loud 0.7 stuff glass size 0.03 many {many}"));
    assert!(loudness(&grains(200)) > loudness(&grains(4)) * 1.5);
}

#[test]
fn no_two_takes_are_the_same_but_all_are_the_same_thing() {
    let read = |text: &str| Sound::read(text).unwrap().remove(0);
    let bell = read("sound bell vary 0.03\nstruck for 1.5 loud 0.7 stuff steel size 0.3 hard 0.6");
    let takes: Vec<Vec<f32>> = (0..bell.takes()).map(|take| bell.take(take)).collect();
    assert_eq!((takes.len(), &takes[0]), (4, &bell.samples()));
    for (i, take) in takes.iter().enumerate() {
        assert!(takes[..i].iter().all(|other| other != take), "take {i} is not new");
        let ratio = pitch(&take[TENTH..]) / pitch(&takes[0][TENTH..]);
        assert!((0.6..1.7).contains(&ratio), "take {i} is another bell: {ratio}");
    }
    assert_eq!(read("sound tick\ntone for 0.1").takes(), 1);
}

#[test]
fn strange_numbers_make_no_strange_sounds() {
    for kind in ["struck", "grains", "scrape", "blast", "voice", "air"] {
        for size in [0.0, 1e-9, 0.3, 1e9] {
            for more in ["from 0", "from 1e9 to 1", "many 1e9 hard 9 rough 9 mouth 7 0"] {
                let sound = one(&format!("sound a\n{kind} for 0.05 loud 1 size {size} {more}"));
                assert!(sound.iter().all(|s| s.is_finite() && s.abs() <= 1.0), "{kind} {size} {more}");
            }
        }
    }
}

#[test]
fn echoes_are_as_long_as_their_room_and_a_plain_has_none() {
    let ends = Echo::ALL.map(|echo| {
        let [left, right] = echo.samples(RATE as f32);
        assert_ne!(left, right, "both ears hear the same");
        assert!(left.iter().chain(&right).all(|s| s.is_finite()));
        let all: f32 = left.iter().map(|s| s * s).sum();
        let mut sum = 0.0;
        left.iter()
            .position(|s| {
                sum += s * s;
                sum > all * 0.95
            })
            .unwrap() as f32
            / RATE as f32
    });
    assert!(ends[0] < ends[1] && ends[1] < ends[2], "{ends:?}");
    let mix = |size, open| Room { size, open, soft: 0.2 }.mix();
    assert!(mix(1.5, 0.0)[0] > 0.2 && mix(4.5, 0.0)[1] > 0.2 && mix(30.0, 0.0)[2] > 0.2);
    assert_eq!(mix(20.0, 1.0), [0.0; 4]);
    let yard = mix(20.0, 0.6);
    assert!(yard[3] > yard[..3].iter().sum::<f32>(), "{yard:?}");
    let strange = Room { size: f32::NAN, open: f32::INFINITY, soft: -3.0 }.mix();
    assert!(strange.iter().all(|share| (0.0..1.0).contains(share)));
}

#[test]
fn far_things_are_late_and_dull() {
    assert!((arrives(343.0) - 1.0).abs() < 0.01 && arrives(f32::NAN) == 0.0);
    assert!(highest(0.0, 2.0) > 15_000.0 && highest(0.0, 1000.0) < 2000.0);
    assert!(highest(0.7, 2.0) < 2000.0);
}

/// Something like a voice: a few tones that come and go, and a little noise.
fn recording(seconds: f32, pitch: f32) -> Vec<f32> {
    let mut random = Random::new(3);
    let wave = |i: usize| {
        let time = i as f32 / 48_000.0;
        let tones =
            [1.0, 2.0, 3.1].map(|high| sin(std::f32::consts::TAU * (pitch * high * time).fract()) / high);
        tones.iter().sum::<f32>() * 0.4 * (0.6 + 0.4 * sin(time * 20.0))
    };
    (0..(seconds * 48_000.0) as usize).map(|i| wave(i) + random.between(-0.01, 0.01)).collect()
}

fn power(samples: &[f32]) -> f32 {
    samples.iter().map(|s| s * s).sum::<f32>() / samples.len().max(1) as f32
}

#[test]
fn a_recording_comes_out_of_its_file_as_it_went_in() {
    let wave = recording(1.0, 220.0);
    let clips = Clips { all: vec![Clip::new("voice", "made up, CC0", 48_000, &wave)] };
    let bytes = clips.to_bytes();
    let back = Clips::read(&bytes).unwrap();
    assert_eq!(back, clips);
    let heard = back.all[0].samples();
    assert_eq!(heard.len(), wave.len());
    let off: Vec<f32> = heard.iter().zip(&wave).map(|(a, b)| a - b).collect();
    let quiet = 10.0 * (power(&off) / power(&wave)).log10();
    let part = bytes.len() as f32 / (wave.len() * 2) as f32;
    println!("what packing adds is at {quiet:.0} dB, and the file is {:.0}% of a WAV", part * 100.0);
    assert!(quiet < -38.0 && part < 0.28, "{quiet} dB, {part}");
    // Half a file, or another one, ends in an error and not in noise.
    for cut in (0..bytes.len()).step_by(97) {
        assert!(Clips::read(&bytes[..cut]).is_err());
    }
    assert!(Clips::read(b"RIFF....WAVE").unwrap_err().contains("cargo das import"));
}

#[test]
fn a_recorded_layer_plays_its_versions_in_turn_and_at_its_speed() {
    let clip = |name: &str, pitch| Clip::new(name, "made up", 48_000, &recording(0.4, pitch));
    let clips = Clips { all: vec![clip("step_2", 400.0), clip("step_1", 200.0), clip("steps", 900.0)] };
    let sound = &Sound::read("sound step vary 0.05\nrecorded step loud 0.5").unwrap()[0];
    assert!(sound.takes() >= 8 && sound.clips == ["step"]);
    let takes: Vec<Vec<f32>> = (0..3).map(|take| sound.take_with(take, &clips)).collect();
    assert!((takes[0].len() as f32 / 48_000.0 - 0.4).abs() < 0.01, "as long as it was recorded");
    // How often a wave goes up through zero says how high it is.
    let ups = |s: &[f32]| s.windows(2).filter(|pair| pair[0] < 0.0 && pair[1] >= 0.0).count() as f32;
    assert!(ups(&takes[1]) > ups(&takes[0]) * 1.4, "the second take is the second recording");
    assert!((ups(&takes[2]) / ups(&takes[0]) - 1.0).abs() < 0.1, "and the third the first again");
    let slow = &Sound::read("sound slow\nrecorded step_1 speed 0.5").unwrap()[0];
    let slow = slow.take_with(0, &clips);
    assert!(
        (slow.len() as f32 / takes[0].len() as f32 - 2.0).abs() < 0.02,
        "half as fast takes twice as long"
    );
    // Until the file is there, all else can be heard already.
    let both = &Sound::read("sound both\nrecorded nothing\ntone for 0.2 loud 0.5").unwrap()[0];
    assert!(power(&both.take(0)) > 0.01 && power(&sound.take(0)) == 0.0);
}

#[test]
fn a_recording_that_goes_on_has_no_seam() {
    let clips = Clips { all: vec![Clip::new("wind", "made up", 24_000, &recording(1.0, 110.0))] };
    let sound = &Sound::read("sound wind loop\nrecorded wind for 5 loud 0.8").unwrap()[0];
    let samples = sound.take_with(0, &clips);
    assert!(samples.len() > 4 * 48_000);
    let all = samples.iter().chain(&samples[..2]).copied().collect::<Vec<f32>>();
    let jump = all.windows(2).map(|pair| (pair[1] - pair[0]).abs()).fold(0.0, f32::max);
    assert!(jump < 0.12, "it jumps by {jump}");
    let quietest = |s: &[f32]| s.chunks(4800).map(power).fold(f32::MAX, f32::min);
    let (heard, was) = (quietest(&samples), quietest(&recording(1.0, 110.0)) * 0.8 * 0.8);
    assert!(heard > was * 0.6, "there is a hole: {heard}, and the recording has {was}");
}

#[test]
fn who_talks_says_syllables_and_takes_breaths() {
    let talk = one("sound a\nvoice for 8 loud 0.7 from 120 to 120 mouth 0.1 0.8 many 32");
    // How loud each fiftieth of a second is.
    let steps: Vec<f32> = talk.chunks(RATE as usize / 50).map(loudness).collect();
    let most = steps.iter().fold(0.0_f32, |most, now| most.max(*now));
    let (mut said, mut speaks, mut quiet, mut longest) = (0, false, 0, 0);
    for now in &steps {
        if *now > most * 0.35 && !speaks {
            (speaks, said) = (true, said + 1);
        } else if *now < most * 0.2 {
            speaks = false;
        }
        quiet = if *now < most * 0.1 { quiet + 1 } else { 0 };
        longest = longest.max(quiet);
    }
    println!("{said} syllables, and the longest pause is {:.2} s", longest as f32 / 50.0);
    assert!((14..=40).contains(&said), "{said} syllables of 32");
    assert!((8..80).contains(&longest), "the longest pause is {longest} fiftieths of a second");
    // Its vowels differ, so some parts are much brighter than others.
    let bright: Vec<f32> = talk
        .chunks(RATE as usize / 10)
        .filter(|part| loudness(part) > most * 0.4)
        .map(|part| above(part, 1500.0))
        .collect();
    let (low, high) =
        bright.iter().fold((1.0_f32, 0.0_f32), |(low, high), now| (low.min(*now), high.max(*now)));
    assert!(high > low * 1.6, "all sounds the same: {low} to {high}");
}
