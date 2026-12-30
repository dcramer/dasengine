//! What the mixer must do, without a loudspeaker. Numbers from Chrome were measured with version 151 on Linux, at 48,000 samples a
//! second, with an `OfflineAudioContext` and the settings of `crates/client/src/browser/sound.rs`.

use super::{
    AudioOut, Note, OfflineAudio, Voice,
    ears::{self, Way},
    echo::Walls,
    limit::{Limit, ceiling},
    mixer::{BLOCK, Dull},
    rate::Rate,
};
use das_math::{Fingerprint, Random, Vec3, ln, sin, sin_cos};
use das_sound::RATE;
use std::{
    f32::consts::TAU,
    sync::{Arc, LazyLock},
};

/// Making the echoes takes longer than most tests.
static WALLS: LazyLock<Arc<Walls>> = LazyLock::new(|| Arc::new(Walls::new()));
/// Samples that everything is late, because the limiter listens ahead.
const LATE: usize = 288;
/// What the limiter adds to all that is quiet.
const MORE: f32 = 1.0884;

fn offline() -> OfflineAudio {
    let mut audio = OfflineAudio::with(WALLS.clone());
    audio.volume(1.0, 1.0);
    audio
}

fn tone(hertz: f32, loud: f32, seconds: f32) -> Vec<f32> {
    let count = (seconds * RATE as f32) as usize;
    // Turn by turn, since 32 bits are not enough for long times.
    (0..count)
        .map(|i| loud * sin(TAU * (f64::from(hertz) * i as f64 / f64::from(RATE)).fract() as f32))
        .collect()
}

fn ear(samples: &[[f32; 2]], number: usize) -> Vec<f32> {
    samples.iter().map(|both| both[number]).collect()
}

/// How strong this pitch is, from 0 to 1.
fn strength(samples: &[f32], hertz: f32, rate: f32) -> f32 {
    let (mut re, mut im) = (0.0_f64, 0.0_f64);
    for (i, sample) in samples.iter().enumerate() {
        let (sin, cos) = sin_cos(TAU * (f64::from(hertz) * i as f64 / f64::from(rate)).fract() as f32);
        re += f64::from(sample * cos);
        im += f64::from(sample * sin);
    }
    (re * re + im * im).sqrt() as f32 * 2.0 / samples.len() as f32
}

fn power(samples: &[f32]) -> f32 {
    (samples.iter().map(|sample| f64::from(*sample).powi(2)).sum::<f64>() / samples.len() as f64) as f32
}

fn decibels(part: f32) -> f32 {
    8.685_89 * ln(part.max(1e-9))
}

fn loudest(samples: &[f32]) -> f32 {
    samples.iter().fold(0.0, |most, sample| most.max(sample.abs()))
}

/// The sharpest corner. A click is one, a hundred times as sharp as anything in a tone of ours. Where a fade begins there is a
/// very small one.
fn corner(samples: &[f32]) -> f32 {
    samples.windows(3).fold(0.0, |most, w| most.max((w[0] - 2.0 * w[1] + w[2]).abs()))
}

/// Straight ahead and quiet, so that both ears get the same.
fn voice(sound: usize) -> Voice {
    Voice { id: 0, sound, at: Vec3::ZERO, loud: 0.2, pitch: 1.0, dull: 0.0 }
}

const HALF: f32 = std::f32::consts::FRAC_1_SQRT_2;

#[test]
fn a_sound_plays_once() {
    let mut audio = offline();
    audio.add(0, tone(1000.0, 1.0, 0.1));
    audio.play(&[voice(0), voice(7)]);
    let heard = ear(&audio.listen(0.3), 0);
    assert_eq!(loudest(&heard[..LATE]), 0.0);
    let sounds = &heard[LATE..LATE + 4800];
    // The filter is a little louder at its edge, far above this.
    assert!((strength(&sounds[480..4320], 1000.0, 48e3) / (0.2 * HALF * MORE) - 1.0).abs() < 0.02);
    assert_eq!(loudest(&heard[LATE + 4800 + 4 * BLOCK..]), 0.0);
    let said = audio.report();
    assert!(said.starts_with("sound: 1 began, 1 at once, -16 dB at most, 1 takes made"), "{said}");
}

#[test]
fn a_sound_goes_on_until_it_is_ended_and_nothing_clicks() {
    let mut audio = offline();
    audio.add(0, tone(480.0, 1.0, 0.1));
    let wind = |loud: f32| Voice { id: 9, loud, at: Vec3::new(3.0, 0.0, -2.0), ..voice(0) };
    audio.keep(&[wind(0.2)]);
    // Much longer than the sound is.
    let begins = ear(&audio.listen(0.75), 1);
    let steady = &begins[12_000..];
    let usual = corner(steady);
    assert!(corner(&begins) < usual * 2.0, "{} at the start, {usual} later", corner(&begins));
    assert!(strength(steady, 480.0, 48e3) > 0.15);
    // Louder, quieter and elsewhere, as fast as pictures come.
    let mut moves = Vec::new();
    for picture in 0..30 {
        let x = if picture % 2 == 0 { 3.0 } else { -3.0 };
        audio
            .keep(&[Voice { at: Vec3::new(x, 0.0, -2.0), ..wind(0.05 + 0.15 * (picture % 3) as f32 / 2.0) }]);
        moves.extend(audio.listen(1.0 / 60.0));
    }
    assert!(corner(&ear(&moves, 0)).max(corner(&ear(&moves, 1))) < usual * 2.0);
    audio.keep(&[wind(0.2)]);
    audio.listen(0.7);
    audio.keep(&[]);
    let ends = ear(&audio.listen(0.5), 1);
    assert!(corner(&ends) < usual * 2.0, "{} at the end, {usual} before", corner(&ends));
    let at = |seconds: f32| (seconds * RATE as f32) as usize + LATE;
    assert!((0.35..0.65).contains(&(loudest(&ends[at(0.14)..at(0.16)]) / loudest(&ends[..LATE]))));
    assert_eq!(loudest(&ends[at(0.31)..]), 0.0);
}

#[test]
fn pitch_is_exact() {
    let mut audio = offline();
    audio.add(0, tone(440.0, 1.0, 2.0));
    for (pitch, hertz) in [(1.0, 440.0), (2.0, 880.0), (0.5, 220.0), (1.5, 660.0)] {
        audio.notes(&[Note { sound: 0, loud: 0.1, pitch, after: 0.0 }]);
        let heard = ear(&audio.listen(1.0), 0);
        let middle = &heard[4800..4800 + 24_000];
        // Only that one: half a hertz beside it there is much less in half a second.
        let there = strength(middle, hertz, 48e3);
        assert!((there / (0.1 * MORE) - 1.0).abs() < 0.01, "pitch {pitch}: {there}");
        assert!(strength(middle, hertz * 1.01, 48e3) < there * 0.6);
        audio.listen(4.0);
    }
}

#[test]
fn every_loudspeaker_plays_the_same_pitch() {
    for (rate, highest) in [(44_100_u32, 19_000.0), (96_000, 19_000.0), (22_050, 9_000.0), (48_000, 20_000.0)]
    {
        for hertz in [440.0, 5_000.0, highest] {
            let ours = tone(hertz, 0.5, 1.0);
            let (mut to, mut next) = (Rate::to(rate), 0);
            let theirs: Vec<f32> = (0..rate as usize * 9 / 10)
                .map(|_| {
                    to.next(|| {
                        next += 1;
                        [ours[next - 1], -ours[next - 1]]
                    })
                })
                .map(|[left, right]| {
                    assert_eq!(left, -right);
                    left
                })
                .collect();
            let middle = &theirs[1000..1000 + rate as usize / 2];
            let there = strength(middle, hertz, rate as f32);
            let least = if hertz == highest { 0.35 } else { 0.497 };
            assert!((least..0.505).contains(&there), "{hertz} Hz at {rate}: {there}");
            // All else in it is at least 50 dB below.
            let rest = power(middle) - there * there / 2.0;
            assert!(rest < 1e-5 * 0.125, "{hertz} Hz at {rate}: {rest} is something else");
        }
    }
    // What a slow loudspeaker cannot play is gone, and does not come back as something lower.
    let (ours, mut to, mut next) = (tone(15_000.0, 0.5, 1.0), Rate::to(22_050), 0);
    let theirs: Vec<f32> = (0..20_000)
        .map(|_| {
            to.next(|| {
                next += 1;
                [ours[next - 1]; 2]
            })[0]
        })
        .collect();
    assert!(loudest(&theirs[1000..]) < 0.001);
}

#[test]
fn walls_take_the_high_part() {
    let high_and_low = |dull| {
        let mut audio = offline();
        let both = tone(150.0, 0.5, 1.0).into_iter().zip(tone(6000.0, 0.5, 1.0)).map(|(a, b)| a + b);
        audio.add(0, both.collect());
        audio.play(&[Voice { dull, ..voice(0) }]);
        let heard = ear(&audio.listen(1.0), 0);
        [150.0, 6000.0].map(|hertz| strength(&heard[4800..43_200], hertz, 48e3))
    };
    let (open, shut) = (high_and_low(0.0), high_and_low(1.0));
    assert!((decibels(shut[0] / open[0])).abs() < 1.0, "the low part: {open:?} {shut:?}");
    assert!(decibels(shut[1] / open[1]) < -35.0, "the high part: {open:?} {shut:?}");
}

/// The numbers are from Chrome, in decibels.
#[test]
fn walls_take_as_much_as_in_chrome() {
    for (highest, hertz, chrome) in [
        (500.0, 100.0, 0.207),
        (500.0, 500.0, 1.0),
        (500.0, 1000.0, -10.876),
        (500.0, 4000.0, -36.443),
        (3000.0, 1000.0, 0.551),
        (3000.0, 3000.0, 1.0),
        (3000.0, 12_000.0, -27.848),
        (19_000.0, 15_000.0, 1.218),
        (19_000.0, 19_000.0, 1.0),
    ] {
        let mut dull = Dull::default();
        let mut sound = tone(hertz, 1.0, 1.0);
        for block in sound.as_chunks_mut::<BLOCK>().0 {
            dull.change(block, Dull::numbers(highest), None);
        }
        let ours = decibels(strength(&sound[24_000..46_800], hertz, 48e3));
        assert!((ours - chrome).abs() < 0.1, "{hertz} Hz below {highest}: {ours} and not {chrome}");
    }
}

#[test]
fn one_hears_where_a_sound_is() {
    let mut random = Random::new(8);
    let hiss: Vec<f32> = (0..RATE).map(|_| random.between(-0.5, 0.5)).collect();
    let powers = |at: Vec3, loud: f32| {
        let mut audio = offline();
        audio.add(0, hiss.clone());
        audio.play(&[Voice { at, loud, ..voice(0) }]);
        let heard = audio.listen(0.5);
        [0, 1].map(|number| decibels(power(&ear(&heard, number))) * 0.5)
    };
    for loud in [0.1, 0.5] {
        let [left, right] = powers(Vec3::X * 2.0, loud);
        assert!(right > left + 6.0, "to the right: {left} and {right} dB");
        let [other_left, other_right] = powers(Vec3::X * -2.0, loud);
        assert!((left - other_right).abs() < 0.1 && (right - other_left).abs() < 0.1);
        for middle in [Vec3::ZERO, Vec3::Z * -2.0, Vec3::Z * 2.0, Vec3::Y * 2.0] {
            let [left, right] = powers(middle, loud);
            assert!((left - right).abs() < 0.1, "in the middle: {left} and {right} dB");
        }
        let [left, right] = powers(Vec3::new(1.0, 0.0, -1.0), loud);
        assert!(right > left + 3.0);
    }
}

/// Degrees to the right and up, samples that the left ear hears it later, and decibels in both ears for each band.
#[rustfmt::skip]
const CHROME_HEAD: [([f32; 2], f32, [[f32; 7]; 2]); 9] = [
    ([0.0, 0.0], 0.0, [[3.1, 3.3, -1.0, -3.7, -1.3, -1.4, -12.2], [3.1, 3.3, -1.0, -3.7, -1.3, -1.4, -12.2]]),
    ([30.0, 0.0], 10.0, [[2.0, 2.5, -2.1, -6.8, -5.9, -8.0, -19.1], [3.6, 4.0, 1.7, -1.1, 0.6, 1.9, -6.5]]),
    ([60.0, 0.0], 24.0, [[1.3, 1.9, -1.8, -6.4, -13.2, -13.3, -26.9], [3.8, 4.4, 3.3, 0.8, 0.0, 1.7, -2.9]]),
    ([90.0, 0.0], 37.0, [[1.2, 1.6, -1.4, -5.3, -8.4, -18.3, -24.0], [3.2, 4.2, 3.9, 1.5, -1.6, -0.4, -0.8]]),
    ([120.0, 0.0], 28.0, [[0.8, 1.1, -2.4, -9.2, -16.2, -17.1, -23.8], [2.7, 3.6, 3.5, 1.4, -2.5, -4.5, -2.7]]),
    ([180.0, 0.0], 0.0, [[0.6, 1.3, -0.2, -1.6, -4.0, -7.1, -10.6], [0.6, 1.3, -0.2, -1.6, -4.0, -7.1, -10.6]]),
    ([0.0, 90.0], 0.0, [[2.5, 2.4, -2.0, -4.8, -5.7, -5.6, -5.0], [2.5, 2.4, -2.0, -4.8, -5.7, -5.6, -5.0]]),
    ([90.0, 45.0], 22.0, [[1.6, 1.9, -0.8, -8.8, -10.0, -13.6, -14.9], [2.9, 3.3, 2.2, -2.6, -0.4, -0.9, -0.1]]),
    ([0.0, -40.0], 0.0, [[1.8, 0.3, -0.8, -0.9, -3.1, -5.5, -5.7], [1.8, 0.3, -0.8, -0.9, -3.1, -5.5, -5.7]]),
];

/// How the better way compares with the recordings of a head in Chrome. A filter for each ear cannot follow every peak of
/// them, but all that tells left from right and front from back is there.
#[test]
fn a_head_is_in_the_way_as_in_chrome() {
    const BANDS: [f32; 7] = [125.0, 250.0, 500.0, 1000.0, 2000.0, 4000.0, 8000.0];
    let (mut off, mut count, mut most) = (0.0, 0.0, 0.0_f32);
    for ([right, up], later, bands) in CHROME_HEAD {
        let [(sr, cr), (su, cu)] = [right, up].map(|degrees| sin_cos(degrees.to_radians()));
        let ears = ears::heard(Way::Near, Vec3::new(sr * cu, su, -cr * cu));
        assert!((ears[0].late - ears[1].late - later).abs() <= 5.0, "{right}° {up}°: {ears:?}");
        for (ear, bands) in ears.iter().zip(bands) {
            for (hertz, chrome) in BANDS.into_iter().zip(bands) {
                // The low part and what is left of the high one, turned a quarter against each other.
                let x = hertz / 500.0;
                let part = ((1.0 + x * x * ear.high * ear.high) / (1.0 + x * x)).sqrt();
                let ours = decibels(ear.loud * part);
                off += (ours - chrome).abs();
                most = most.max((ours - chrome).abs());
                count += 1.0;
            }
        }
    }
    assert!(off / count < 2.0, "{} dB in the middle", off / count);
    assert!(most < 8.0, "{most} dB at most");
}

#[test]
fn walls_answer_only_where_there_are_some() {
    let after = |room| {
        let mut audio = offline();
        audio.room(room);
        audio.add(0, tone(1000.0, 1.0, 0.05));
        audio.play(&[voice(0)]);
        let heard = audio.listen(1.0);
        // The sound itself is over then.
        loudest(&ear(&heard[LATE + 2400 + 4 * BLOCK..], 0))
    };
    assert_eq!(after([0.0; 4]), 0.0);
    for kind in 0..4 {
        let mut room = [0.0; 4];
        room[kind] = 1.0;
        assert!(after(room) > 0.003, "echo {kind} is not heard: {}", after(room));
    }
}

/// Somebody walks into a hall and out again, while a tone sounds.
#[test]
fn another_room_comes_without_a_click() {
    let mut audio = offline();
    audio.add(0, tone(480.0, 1.0, 0.5));
    audio.keep(&[Voice { id: 1, ..voice(0) }]);
    audio.listen(1.0);
    let usual = corner(&ear(&audio.listen(0.5), 0));
    audio.room([0.0, 0.0, 1.0, 0.0]);
    let mut heard = audio.listen(1.5);
    audio.room([0.0; 4]);
    heard.extend(audio.listen(2.0));
    let (dry, wet) = (&heard[heard.len() - 4800..], &heard[48_000..52_800]);
    assert!((strength(&ear(wet, 0), 480.0, 48e3) - strength(&ear(dry, 0), 480.0, 48e3)).abs() > 0.01);
    assert!(corner(&ear(&heard, 0)) < usual * 3.0, "{} and not {usual}", corner(&ear(&heard, 0)));
    assert!((corner(&ear(dry, 0)) / usual - 1.0).abs() < 0.01);
}

#[test]
fn notes_come_on_their_sample() {
    let mut audio = offline();
    audio.add(3, vec![1.0]);
    let note = |after, loud| Note { sound: 3, loud, pitch: 1.0, after };
    // One is planned while the mixer is in the middle of a block.
    audio.listen(0.010_01);
    audio.notes(&[note(0.0, 0.1), note(0.012_34, 0.2), note(0.5, 0.1), note(0.500_021, 0.3)]);
    let heard = ear(&audio.listen(0.7), 0);
    let found: Vec<(usize, f32)> = heard
        .iter()
        .enumerate()
        .filter(|(_, sample)| **sample != 0.0)
        .map(|(i, sample)| (i, *sample))
        .collect();
    let first = found[0].0;
    let places: Vec<usize> = found.iter().map(|(at, _)| at - first).collect();
    assert_eq!(places, [0, 592, 24_000, 24_001]);
    for ((_, sample), loud) in found.iter().zip([0.1, 0.2, 0.1, 0.3]) {
        assert!((sample / (loud * MORE) - 1.0).abs() < 0.02, "{sample} for {loud}");
    }
}

#[test]
fn the_music_has_a_volume_of_its_own() {
    let mut audio = offline();
    audio.add(0, tone(480.0, 1.0, 1.0));
    audio.add(1, tone(1200.0, 1.0, 1.0));
    audio.keep(&[Voice { id: 1, ..voice(0) }]);
    audio.notes(&[Note { sound: 1, loud: 0.1, pitch: 1.0, after: 0.0 }]);
    let strengths =
        |heard: Vec<[f32; 2]>| [480.0, 1200.0].map(|hertz| strength(&ear(&heard, 0), hertz, 48e3));
    audio.listen(0.1);
    let all = strengths(audio.listen(0.1));
    audio.volume(1.0, 0.5);
    let change = ear(&audio.listen(0.1), 0);
    let quieter = strengths(audio.listen(0.1));
    assert!(
        (quieter[0] / all[0] - 1.0).abs() < 0.01 && (quieter[1] / all[1] - 0.25).abs() < 0.01,
        "{quieter:?}"
    );
    audio.volume(0.5, 1.0);
    let more = ear(&audio.listen(0.1), 0);
    let both = strengths(audio.listen(0.1));
    assert!((both[0] / all[0] - 0.25).abs() < 0.01 && (both[1] / all[1] - 0.25).abs() < 0.01, "{both:?}");
    // Each jump would be a tenth of the loudest.
    assert!(corner(&change).max(corner(&more)) < 0.01);
}

/// The numbers are how much Chrome left of the sound, at these samples, while it became loud and quiet again.
#[test]
fn it_presses_and_lets_go_as_chrome_does() {
    let loud = [0.05, 4.0, 0.05, 0.5, 2.0, 0.05, 0.05];
    let chrome = [
        (9888, 0.5407),
        (10079, 0.5407),
        (14399, 0.5407),
        (19199, 0.5407),
        (19488, 0.5539),
        (19679, 0.569),
        (19920, 0.5937),
        (20639, 0.6873),
        (21599, 0.8126),
        (22559, 0.912),
        (23519, 0.9846),
        (24959, 1.053),
        (26399, 1.0841),
        (27839, 1.0884),
        (31199, 1.0449),
        (38399, 1.0449),
        (38688, 0.7734),
        (39120, 0.7732),
        (47999, 0.7732),
        (48959, 0.8341),
        (49919, 0.9133),
        (51359, 1.0089),
        (53279, 1.0758),
        (55199, 1.0884),
    ];
    let mut limit = Limit::new();
    let mut out = Vec::new();
    for block in 0..loud.len() * 75 {
        let mut ears = [[loud[block / 75]; BLOCK], [-loud[block / 75] * 0.5; BLOCK]];
        limit.press(&mut ears);
        out.extend(ears[0].into_iter().zip(ears[1]));
    }
    for (at, leaves) in chrome {
        let (left, right) = out[at];
        let ours = left / loud[(at - LATE) / 9600];
        assert!((ours / leaves - 1.0).abs() < 0.004, "at {at} it leaves {ours} and not {leaves}");
        assert_eq!(right, -left * 0.5);
    }
}

#[test]
fn nothing_is_too_loud_and_everything_is_a_number() {
    assert!(ceiling(1e30) < 0.97 && ceiling(-7.0) > -0.97 && ceiling(0.5) == 0.5);
    let mut random = Random::new(4);
    let mut audio = offline();
    audio.room([1.0, 1.0, f32::NAN, 1.0]);
    audio.add(0, (0..24_000).map(|_| random.between(-1.0, 1.0)).collect());
    audio.add(1, vec![f32::NAN, f32::INFINITY, 1.0, -1.0, 1e30]);
    // Ten times as loud as anything is meant to be.
    let loops: Vec<Voice> =
        (0..40).map(|id| Voice { id, loud: 10.0, at: Vec3::X * id as f32, ..voice(0) }).collect();
    let bad = [f32::NAN, f32::INFINITY, -f32::INFINITY, -1.0, 1e30];
    let mut heard = Vec::new();
    for picture in 0..60 {
        audio.keep(&loops);
        let bad = bad[picture % bad.len()];
        audio.play(&[
            Voice { loud: 10.0, ..voice(0) },
            Voice { loud: bad, ..voice(1) },
            Voice { pitch: bad, ..voice(1) },
            Voice { dull: bad, at: Vec3::new(bad, 0.0, bad), ..voice(1) },
        ]);
        audio.notes(&[
            Note { sound: 0, loud: 10.0, pitch: 1.0, after: bad },
            Note { sound: 1, loud: bad, pitch: bad, after: 0.0 },
        ]);
        heard.extend(audio.listen(1.0 / 60.0));
    }
    assert!(heard.iter().flatten().all(|sample| sample.is_finite() && sample.abs() <= 1.0));
    assert!(power(&ear(&heard, 0)) > 0.1, "it is loud all the same");
    audio.volume(f32::NAN, f32::INFINITY);
    audio.keep(&[]);
    audio.listen(1.0);
    assert_eq!(loudest(&ear(&audio.listen(0.1), 0)), 0.0);
}

#[test]
fn a_hidden_game_is_silent_and_comes_back() {
    let mut audio = offline();
    audio.add(0, tone(480.0, 1.0, 0.5));
    audio.add(1, vec![1.0]);
    let on = [Voice { id: 1, ..voice(0) }];
    audio.keep(&on);
    audio.listen(1.0);
    let usual = corner(&ear(&audio.listen(0.1), 0));
    audio.notes(&[Note { sound: 1, loud: 0.5, pitch: 1.0, after: 0.05 }]);
    audio.rest(true);
    let quiet = ear(&audio.listen(1.0), 0);
    assert!(corner(&quiet) < usual * 2.0);
    assert_eq!(loudest(&quiet[960..]), 0.0);
    // Nobody hears these, now or later.
    audio.play(&[Voice { loud: 1.0, ..voice(1) }]);
    audio.notes(&[Note { sound: 1, loud: 1.0, pitch: 1.0, after: 0.0 }]);
    audio.keep(&on);
    audio.rest(false);
    let back = ear(&audio.listen(1.0), 0);
    // The one note that was planned before comes in its time, since the music stood still too.
    let clicks: Vec<usize> = (2..back.len()).filter(|i| corner(&back[i - 2..=*i]) > usual * 5.0).collect();
    assert!(
        !clicks.is_empty() && clicks.iter().all(|at| at.abs_diff(2400 - 480 - BLOCK / 2 + LATE) < 2 * BLOCK),
        "{clicks:?}"
    );
    assert!((strength(&back[24_000..], 480.0, 48e3) / (0.2 * HALF * MORE) - 1.0).abs() < 0.01);
}

/// A chord of three hundred long notes.
#[test]
fn when_there_is_no_room_the_quietest_makes_some() {
    let mut audio = offline();
    audio.add(0, tone(480.0, 1.0, 3.0));
    audio.keep(&[Voice { id: 1, loud: 0.001, ..voice(0) }]);
    let mut heard = Vec::new();
    for note in 0..300 {
        audio.notes(&[Note { sound: 0, loud: 0.0005 + 0.000_001 * note as f32, pitch: 1.0, after: 0.0 }]);
        heard.extend(audio.listen(0.005));
    }
    let said = audio.report();
    assert!(
        said.contains(" 167 at once") || said.contains(" 166 at once") || said.contains(" 168 at once"),
        "{said}"
    );
    let heard = ear(&heard, 0);
    assert!(corner(&heard) < 0.003, "{}", corner(&heard));
    audio.listen(3.5);
    // All of them are over, and what goes on still does.
    let left = strength(&ear(&audio.listen(0.2), 0), 480.0, 48e3);
    assert!((left / (0.001 * HALF * MORE) - 1.0).abs() < 0.05, "{left}");
}

fn busy(audio: &mut OfflineAudio) {
    let mut random = Random::new(6);
    audio.room([0.2, 0.3, 0.2, 0.1]);
    for sound in 0..8 {
        audio.add(sound, (0..RATE).map(|_| random.between(-0.3, 0.3)).collect());
    }
}

/// One picture of a battle: 30 sounds that go on, and as many that begin as may, in all four rooms at once.
fn picture(audio: &mut OfflineAudio, number: usize) {
    let place = |i: usize| {
        let (sin, cos) = sin_cos((i * 7 + number) as f32 * 0.05);
        Vec3::new(sin * (1 + i) as f32, 0.0, cos * (1 + i) as f32)
    };
    let at = |i: usize| Voice {
        id: i as u32,
        sound: i % 8,
        at: place(i),
        loud: 0.2 + 0.01 * i as f32,
        pitch: 0.8 + 0.01 * i as f32,
        dull: 0.01 * (number % 60) as f32,
    };
    audio.keep(&(0..30).map(at).collect::<Vec<_>>());
    audio.play(&(30..38).map(|i| Voice { id: 0, loud: 0.5, ..at(i) }).collect::<Vec<_>>());
    audio.notes(&[Note { sound: number % 8, loud: 0.2, pitch: 1.0, after: 0.1 }]);
}

#[test]
fn the_same_calls_give_the_same_samples() {
    let hear = || {
        let mut audio = OfflineAudio::new();
        audio.volume(0.7, 0.7);
        busy(&mut audio);
        let mut print = Fingerprint::new();
        for number in 0..30 {
            picture(&mut audio, number);
            audio.listen(1.0 / 60.0).iter().flatten().for_each(|sample| print.add_f32(*sample));
        }
        print.finish()
    };
    assert_eq!(hear(), hear());
}

/// Of one processor, for a second of the busiest sound. It must be far below 1000, since the loudspeaker does not wait. The
/// slowest block matters too: it has 2.7 ms.
#[test]
#[ignore = "speed, measured by cargo das check"]
fn budget_a_battle_is_mixed_in_time() {
    let mut audio = offline();
    busy(&mut audio);
    let mut blocks = Vec::new();
    for number in 0..180 {
        picture(&mut audio, number);
        for _ in 0..6 {
            let mut out = [[0.0; 2]; BLOCK];
            let start = std::time::Instant::now();
            audio.fill(&mut out);
            blocks.push(start.elapsed().as_secs_f32() * 1000.0);
        }
    }
    let said = audio.report();
    let all: f32 = blocks.iter().sum();
    blocks.sort_by(f32::total_cmp);
    let second = all / (blocks.len() * BLOCK) as f32 * RATE as f32;
    let (middle, nearly) = (blocks[blocks.len() / 2], blocks[blocks.len() * 99 / 100]);
    println!(
        "{second:.1} ms for a second of sound, {middle:.3} ms for most blocks, {nearly:.3} ms for the slowest of 100. {said}"
    );
    assert!(second < 120.0, "{second} ms");
    assert!(nearly < 1.0, "{nearly} ms");
}
