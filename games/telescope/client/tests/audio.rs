#[path = "../src/audio.rs"]
mod audio;
// das_sound is transitive. Exercise its actual decoder without adding a client dependency.
#[path = "../../../../crates/sound/src/clips.rs"]
pub mod clips;

use audio::{Soundscape, Surface, surface_at};
use das_client::Page;
use das_math::Vec3;
use std::collections::BTreeSet;

fn start() -> (Soundscape, Page) {
    let sound = Soundscape::default();
    let mut page = Page::default();
    sound.start(&mut page).unwrap();
    (sound, page)
}

#[test]
fn all_layers_resolve_and_every_recording_decodes() {
    let (_, page) = start();
    let (file, names) = page.wanted_clips();
    assert_eq!(file, Some("telescope"));
    let bytes = include_bytes!("../assets/telescope.clips");
    let pack = clips::Clips::read(bytes).unwrap();
    assert_eq!(pack.all.len(), 68);
    let mut used = BTreeSet::new();
    for name in names {
        let count = pack
            .called(name)
            .inspect(|clip| {
                used.insert(&clip.name);
            })
            .count();
        assert!(count > 0, "missing recording for {name}");
        if name.starts_with("step_") {
            assert_eq!(count, if name == "step_deck" { 3 } else { 4 }, "{name}");
        }
    }
    assert_eq!(used.len(), pack.all.len(), "unused or duplicate clip");
    for clip in &pack.all {
        let name = &clip.name;
        assert_eq!(clip.rate, 24_000);
        assert!((0.05..=clips::LONGEST).contains(&clip.seconds()), "{name}");
        let licence = if name == "owl" { "CC BY-SA 4.0" } else { "CC0 1.0" };
        assert!(clip.source.contains(licence), "{name}");
        let samples = clip.samples();
        assert_eq!(samples.len(), (clip.seconds() * clip.rate as f32).round() as usize);
        assert!(samples.iter().all(|sample| sample.abs() <= 1.001), "{name}");
        assert!(samples.iter().any(|sample| sample.abs() > 0.05), "silent clip {name}");
    }
}

#[test]
fn steps_follow_the_ground_underfoot() {
    use Surface::*;
    for (x, z, surface, step) in [
        (0.0, 3.0, Grass, "step_grass"),
        (2.8, -0.7, Grass, "step_grass"),
        (2.29, -2.29, Stone, "step_stone"),
        (3.37, -0.67, Stone, "step_stone"),
        (4.7, -0.7, Stone, "step_stone"),
        (4.7, 0.3, Grass, "step_grass"),
        (0.0, -2.74, Stone, "step_stone"),
        (-0.64, -5.68, Stone, "step_stone"),
        (-1.5, -2.95, Grass, "step_grass"),
        (6.0, -0.7, Concrete, "step_concrete"),
        (11.2, 1.8, Concrete, "step_concrete"),
        (8.6, -3.21, Grass, "step_grass"),
        (-0.8, -7.2, Deck, "step_deck"),
        (-1.0, -6.22, Deck, "step_deck"),
        (-7.0, -8.5, Grass, "step_grass"),
        (-0.8, -12.0, Wood, "step_wood"),
    ] {
        let pos = Vec3::new(x, 1.65, z);
        assert_eq!(surface_at(pos), surface, "{pos:?}");
        let (mut sound, mut page) = start();
        sound.update(&mut page, pos, 0.0, true, false, 1.0);
        sound.update(&mut page, pos, 2.7, false, false, 1.0);
        sound.update(&mut page, pos, 2.7, true, false, 0.2);
        assert!(!page.heard().keys().any(|name| name.starts_with("step_")));
        sound.update(&mut page, pos, 2.7, true, false, 0.2);
        assert!(page.heard().contains_key(step), "{pos:?} should play {step}");
    }
}

#[test]
fn the_shed_muffles_the_yard_and_only_white_light_hums() {
    let (mut sound, mut page) = start();
    let mut listen = |x, z, white| {
        sound.update(&mut page, Vec3::new(x, 0.0, z), 0.0, true, white, 0.016);
        page.heard()
    };
    let yard = listen(0.0, 0.0, true);
    let shed = listen(8.6, -0.7, true);
    let dark = listen(8.6, -0.7, false);
    let home = listen(1.0, -12.0, false);
    for name in ["crickets", "crickets2", "leaves", "gusts"] {
        assert!(yard[name] > shed[name] && shed[name] > home[name] && home[name] > 0.0);
    }
    assert!(shed["tube_hum"] > 0.0 && shed["room"] > 0.0);
    assert!(!dark.contains_key("tube_hum") && !yard.contains_key("tube_hum"));
    assert!(!yard.contains_key("room") && !shed.contains_key("fridge"));
    assert!(home["room"] > dark["room"] && home["fridge"] > 0.0);
}

#[test]
fn distant_calls_are_rare_repeatable_and_independent_of_walking() {
    let calls = ["dog", "car", "owl", "train"];
    let schedule = |speed| {
        let (mut sound, mut page) = start();
        let mut events = Vec::new();
        for second in 1..=7200 {
            sound.update(&mut page, Vec3::ZERO, speed, true, false, 1.0);
            let heard = page.heard();
            for name in calls {
                if heard.contains_key(name) {
                    events.push((second, name));
                }
            }
        }
        events
    };
    let events = schedule(0.0);
    assert_eq!(events, schedule(2.0));
    assert!(calls.iter().all(|name| events.iter().any(|(_, call)| call == name)));
    assert!((100..=240).contains(&events[0].0));
    for [(a, previous), (b, next)] in events.array_windows() {
        assert_ne!(previous, next);
        assert!((150..=420).contains(&(b - a)));
    }
}

#[test]
fn handling_and_switch_helpers_play_the_matching_foley() {
    let (sound, mut page) = start();
    for heavy in [false, true] {
        sound.on_lift(&mut page, heavy);
        assert!(page.heard().contains_key(if heavy { "lift_heavy" } else { "lift_small" }));
        sound.on_fit(&mut page, heavy);
        assert!(page.heard().contains_key(if heavy { "fit_heavy" } else { "fit_small" }));
    }
    for (on, big, name) in
        [(true, false, "switch_on"), (false, false, "switch_off"), (true, true, "switch_big")]
    {
        sound.on_switch(&mut page, on, big);
        assert!(page.heard().contains_key(name));
    }
    sound.on_optic_switch(&mut page);
    assert!(page.heard().contains_key("optic_switch"));
    sound.on_log(&mut page);
    assert!(page.heard().contains_key("optic_switch"));
    for (open, name) in [(true, "door_open"), (false, "door_close")] {
        sound.on_door(&mut page, open);
        assert!(page.heard().contains_key(name));
    }
    for (heavy, name) in [(true, "fit_heavy"), (false, "thud_soft")] {
        sound.on_drop(&mut page, heavy);
        assert!(page.heard().contains_key(name));
    }
    sound.on_focus(&mut page);
    assert!(page.heard().contains_key("knob"));
    for (idx, name) in [
        (0, "knob"),
        (1, "optic_switch"),
        (2, "rattle"),
        (3, "rattle"),
        (4, "knob"),
        (5, "thud_soft"),
        (6, "door_open"),
    ] {
        sound.on_toy(&mut page, idx);
        assert!(page.heard().contains_key(name), "toy {idx} expected {name}");
    }
}
