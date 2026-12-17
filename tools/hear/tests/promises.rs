//! What the pictures and files of sounds promise.

use das_hear::{hear, pitches, wav};
use das_math::sin;
use das_sound::RATE;
use std::{fs, path::Path};

#[test]
fn a_tone_is_at_its_pitch() {
    for pitch in [440.0, 3000.0, 11_000.0] {
        let tone: Vec<f32> =
            (0..1024).map(|i| sin(std::f32::consts::TAU * pitch * i as f32 / RATE as f32)).collect();
        let found = pitches(&tone);
        let most = (0..found.len()).max_by(|a, b| found[*a].total_cmp(&found[*b])).unwrap();
        let at = most as f32 * RATE as f32 / 1024.0;
        assert!((at - pitch).abs() < 50.0, "{pitch} was seen at {at}");
        assert!((0.8..1.2).contains(&(found[most] / 1.0)), "how loud: {}", found[most]);
    }
}

#[test]
fn a_file_holds_what_was_made() {
    let file = wav(&[0.0, 0.5, -1.0, 7.0]);
    assert_eq!((file.len(), &file[..4], &file[8..16]), (52, &b"RIFF"[..], &b"WAVEfmt "[..]));
    let samples: Vec<i16> = file[44..].as_chunks().0.iter().map(|b| i16::from_le_bytes(*b)).collect();
    assert_eq!(samples, [0, 16_383, -32_767, 32_767]);
}

#[test]
fn a_page_has_every_take_and_mistakes_are_explained() {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR"));
    std::env::set_current_dir(folder).unwrap();
    fs::write("own.sounds", "sound clang vary 0.1\nstruck for 0.2 stuff steel\nsound tick\ntone for 0.1")
        .unwrap();
    let go = |words: &[&str]| hear(&words.iter().map(|word| (*word).to_owned()).collect::<Vec<_>>());
    go(&["own.sounds"]).unwrap();
    let page = fs::read_to_string("target/reports/sounds-own/index.html").unwrap();
    for take in ["clang-0.wav", "clang-3.wav", "tick-0.wav"] {
        assert!(page.contains(take) && Path::new("target/reports/sounds-own").join(take).is_file(), "{take}");
    }
    assert!(!page.contains("tick-1.wav"));
    assert!(go(&[]).unwrap_err().contains("say which sounds"));
    assert!(go(&["own.sounds", "clong"]).unwrap_err().contains("no sound clong, only clang, tick"));
}
