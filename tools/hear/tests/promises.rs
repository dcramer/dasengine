//! What the pictures and files of sounds promise.

use das_hear::{Heard, hear, pitches, wav};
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

fn tone(pitch: f32, high: f32, rate: u32, seconds: f32) -> Vec<f32> {
    (0..(rate as f32 * seconds) as usize)
        .map(|i| sin(std::f32::consts::TAU * (pitch * i as f32 / rate as f32).fract()) * high)
        .collect()
}

#[test]
fn a_recording_is_as_loud_as_the_standard_says() {
    // From EBU Tech 3341: a tone of 1,000 hertz in both ears that is 23 decibels below the most has -23 LUFS.
    for rate in [44_100, 48_000] {
        for (below, seconds) in [(23.0, 20.0), (33.0, 20.0)] {
            let one = tone(1000.0, das_math::powf(10.0, -below / 20.0), rate, seconds);
            let heard = Heard::of(&one, &one, rate);
            assert!((heard.loud + below).abs() < 0.1, "{} at {rate}, not {}", heard.loud, -below);
        }
    }
    // Long silence before and after does not make it softer.
    let mut one = vec![0.0; 480_000];
    one.extend(tone(1000.0, 0.1, 48_000, 10.0));
    one.extend(vec![0.0; 480_000]);
    assert!((Heard::of(&one, &one, 48_000).loud + 20.0).abs() < 0.2);
}

#[test]
fn what_a_player_would_complain_about_is_found() {
    let complains = |left: &[f32], right: &[f32], about: &str| {
        let all = Heard::of(left, right, 48_000).problems();
        assert!(all.iter().any(|problem| problem.contains(about)), "{about}: {all:?}");
    };
    let good = tone(700.0, 0.1, 48_000, 4.0);
    assert_eq!(Heard::of(&good, &good, 48_000).problems(), Vec::<String>::new());
    let mut torn = tone(700.0, 3.0, 48_000, 4.0);
    torn.iter_mut().for_each(|s| *s = s.clamp(-1.0, 1.0));
    complains(&torn, &torn, "torn");
    complains(&torn, &torn, "louder");
    complains(&vec![0.0; 96_000], &vec![0.0; 96_000], "silence");
    let mut cut = good.clone();
    cut[90_010..90_400].fill(0.0);
    complains(&cut, &cut, "1 gaps");
    complains(&good, &vec![0.0; good.len()], "one ear");
    let deep = tone(60.0, 0.3, 48_000, 4.0);
    complains(&deep, &deep, "below 200 Hz");
    let hiss = tone(9000.0, 0.1, 48_000, 4.0);
    complains(&hiss, &hiss, "hisses");
}

#[test]
fn a_recording_is_read_and_nonsense_is_refused() {
    let heard = Heard::read(&wav(&tone(700.0, 0.5, RATE, 1.0))).unwrap();
    assert!((heard.seconds - 1.0).abs() < 0.01 && (heard.most + 6.0).abs() < 0.1, "{heard:?}");
    let whole = wav(&[0.5; 100]);
    for end in 0..whole.len() {
        let _ = Heard::read(&whole[..end]);
    }
    let mut odd = whole;
    odd[34] = 24;
    assert!(Heard::read(&odd).unwrap_err().contains("16 bits") && Heard::read(b"hello").is_err());
}

#[test]
fn a_film_shows_its_pictures_in_order() {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join("film");
    fs::create_dir_all(&folder).unwrap();
    let name = |file: &str| folder.join(file).display().to_string();
    let write = |file: &str, wide: u32, color: [u8; 3]| {
        let mut encoder = png::Encoder::new(fs::File::create(folder.join(file)).unwrap(), wide, 2);
        encoder.set_color(png::ColorType::Rgb);
        encoder.write_header().unwrap().write_image_data(&color.repeat(wide as usize * 2)).unwrap();
    };
    let colors = [[250, 0, 0], [0, 250, 0], [0, 0, 250], [9, 9, 9], [200, 200, 0]];
    let mut words = vec!["film".to_owned(), name("all.png")];
    for (i, color) in colors.into_iter().enumerate() {
        write(&format!("{i}.png"), 3, color);
        words.push(name(&format!("{i}.png")));
    }
    hear(&words).unwrap();
    let mut reader = png::Decoder::new(std::io::Cursor::new(fs::read(folder.join("all.png")).unwrap()))
        .read_info()
        .unwrap();
    let mut all = vec![0; reader.output_buffer_size().unwrap()];
    let about = reader.next_frame(&mut all).unwrap();
    assert_eq!((about.width, about.height), (20, 8));
    let at = |x: usize, y: usize| &all[y * about.line_size + x * 3..][..3];
    assert_eq!([at(1, 0), at(6, 0), at(11, 1), at(16, 1), at(1, 4)], colors.each_ref().map(|c| &c[..]));
    write("odd.png", 5, [1, 2, 3]);
    words.push(name("odd.png"));
    assert!(hear(&words).unwrap_err().contains("not as large"));
    assert!(hear(&words[..2]).unwrap_err().contains("which pictures"));
}

/// The bearing of a turning stand whistled for as long as somebody was in the hall, and only a picture showed it.
#[test]
fn a_whistle_that_never_stops_is_found_and_a_bird_is_none() {
    let mut seed = 9;
    let mut dice = || {
        seed = das_math::mixed(seed, 5);
        (seed >> 40) as f32 / (1_u64 << 23) as f32 - 1.0
    };
    let hiss: Vec<f32> = (0..48_000 * 3).map(|_| dice() * 0.02).collect();
    let with = |until: usize| -> Vec<f32> {
        let tone = |i: usize| {
            if i < until {
                das_math::sin(i as f32 * 4649.0 / 48_000.0 * std::f32::consts::TAU % std::f32::consts::TAU)
            } else {
                0.0
            }
        };
        hiss.iter().enumerate().map(|(i, s)| s + tone(i) * 0.01).collect()
    };
    let find = |sound: Vec<f32>| Heard::of(&sound, &sound, 48_000).whistle;
    assert!(find(with(48_000 * 3)).is_some_and(|pitch| (pitch - 4649.0).abs() < 100.0));
    assert_eq!(find(with(48_000)), None);
    assert_eq!(find(hiss.clone()), None);
}
