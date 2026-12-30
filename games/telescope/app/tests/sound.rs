//! Everything that Telescope can sound like, through the mixer of the window and without a loudspeaker.

use das_client::Page;
use das_desktop::{AudioOut, OfflineAudio, Voice};
use das_math::Vec3;
use das_sound::{Clips, Room, Sound};
use std::sync::mpsc::channel;

const SOUNDS: &str = include_str!("../../client/sounds/telescope.sounds");
const CLIPS: &[u8] = include_bytes!("../../client/assets/telescope.clips");

/// The loudest sample, and whether all of them can be played.
fn look(heard: &[[f32; 2]]) -> (f32, bool) {
    let all = heard.iter().flatten();
    let loudest = all.clone().fold(0.0_f32, |most, sample| most.max(sample.abs()));
    (loudest, all.clone().all(|sample| sample.is_finite() && sample.abs() <= 1.0))
}

#[test]
fn a_night_with_the_telescope_is_heard() {
    let mut page = Page::default();
    page.load_sounds(SOUNDS).unwrap();
    let takes = page.take_sounds();
    let (sounds, clips) = (Sound::read(SOUNDS).unwrap(), Clips::read(CLIPS).unwrap());
    let mut audio = OfflineAudio::new();
    audio.volume(0.7, 0.7);
    // As in the game, others make the sounds, in an order that nobody knows.
    let (to, made) = channel();
    std::thread::scope(|scope| {
        for own in takes.chunks(takes.len().div_ceil(4)) {
            let (to, sounds, clips) = (to.clone(), &sounds, &clips);
            scope.spawn(move || {
                for take in own {
                    let sound = sounds.iter().find(|sound| sound.name == take.name).unwrap();
                    to.send((take.number, sound.take_with(take.take, clips))).unwrap();
                }
            });
        }
    });
    drop(to);
    made.into_iter().for_each(|(number, samples)| audio.add(number, samples));

    // Each one alone, so that none hides behind another.
    let number = |name: &str| sounds.iter().position(|sound| sound.name == name).unwrap();
    let at = |name: &str, x: f32, z: f32, loud: f32| Voice {
        id: 0,
        sound: number(name),
        at: Vec3::new(x, -1.0, z),
        loud,
        pitch: 1.0,
        dull: 0.0,
    };
    for sound in &sounds {
        audio.play(&[at(&sound.name, 0.5, -1.0, 0.6)]);
        let (loudest, good) = look(&audio.listen(5.0));
        assert!(good && loudest > 0.002, "{}: {loudest}", sound.name);
    }

    // And together, on the terrace: the night around, steps, and somebody at work.
    audio.room(Room { size: 12.0, open: 0.7, soft: 0.4 }.mix());
    let night = ["crickets", "crickets2", "leaves", "gusts"];
    let mut heard = Vec::new();
    for picture in 0..600 {
        let turn = picture as f32 * 0.01;
        let (sin, cos) = das_math::sin_cos(turn);
        let on = |(id, name): (usize, &str)| Voice {
            id: id as u32,
            ..at(name, sin * (3 + 2 * id) as f32, cos * (3 + 2 * id) as f32, 0.3)
        };
        audio.keep(&night.into_iter().enumerate().map(on).collect::<Vec<_>>());
        match picture % 60 {
            0 => audio.play(&[at("step_deck", -0.1, 0.0, 0.5)]),
            20 => audio.play(&[at("knob", 0.4, -0.5, 0.5), at("bolt_tick", 0.4, -0.5, 0.4)]),
            30 => audio.play(&[at("step_deck", 0.1, 0.0, 0.5)]),
            _ => {}
        }
        heard.extend(audio.listen(1.0 / 60.0));
    }
    let (loudest, good) = look(&heard);
    assert!(good && loudest > 0.02, "{loudest}");
    // There is no moment without the night, and both ears hear it in their own way.
    for second in heard[4800..].chunks(4800) {
        assert!(look(second).0 > 1e-4);
    }
    assert!(heard.iter().any(|[left, right]| (left - right).abs() > 0.01));
}
