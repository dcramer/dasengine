//! What the weather part promises.

use das_entity::{Entity, World};
use das_weather::{Climate, Glide, Weather, pass};

const TICK: f32 = 1.0 / 60.0;

fn place(climate: Climate) -> (World, Entity) {
    let mut world = World::new();
    let place = world.spawn((climate,));
    (world, place)
}

/// The weather of every second.
fn seconds(climate: Climate, count: usize) -> Vec<Weather> {
    let (mut world, place) = self::place(climate);
    let mut second = || {
        (0..60).for_each(|_| pass(&mut world, TICK));
        *world.get::<Weather>(place).unwrap()
    };
    (0..count).map(|_| second()).collect()
}

const QUICK: Climate = Climate { lasts: 40.0, changes: 12.0, rainy: 0.5, wind: 3.0, ..Climate::START };

#[test]
fn both_ways_to_begin_are_the_same() {
    assert_eq!(Climate::START, Climate::default());
}

#[test]
fn the_same_seed_gives_the_same_weather() {
    assert_eq!(seconds(QUICK, 300), seconds(QUICK, 300));
    assert_ne!(seconds(QUICK, 300), seconds(Climate { seed: 2, ..QUICK }, 300));
}

#[test]
fn rain_comes_from_clouds() {
    let mut rained = 0;
    for seed in 0..12 {
        for weather in seconds(Climate { seed, ..QUICK }, 900) {
            rained += usize::from(weather.rain > 0.3);
            assert!(weather.rain < 0.05 || weather.cover > 0.35, "seed {seed}: {weather:?}");
        }
    }
    println!("it rained in {rained} of {} seconds", 12 * 900);
    assert!((1500..8000).contains(&rained), "half of the time it should rain, but it was {rained} of 10800");
    assert!(seconds(Climate { rainy: 0.0, ..QUICK }, 900).iter().all(|weather| weather.rain == 0.0));
}

#[test]
fn it_changes_slowly_and_keeps_changing() {
    let all = seconds(QUICK, 3000);
    let step = all.windows(2).map(|w| (w[1].cover - w[0].cover).abs()).fold(0.0, f32::max);
    assert!(step < 0.2, "within a second it changed by {step}");
    for part in all.chunks(500) {
        let (low, high) = part.iter().fold((1.0f32, 0.0f32), |(l, h), w| (l.min(w.cover), h.max(w.cover)));
        assert!(high - low > 0.15, "for 500 seconds nothing happened: {low} to {high}");
        assert!(low >= 0.0 && high <= 0.951);
    }
}

#[test]
fn clouds_glide_although_news_is_rare() {
    let (mut world, place) = self::place(Climate { wind: 5.0, ..QUICK });
    let mut glide = Glide::default();
    let mut before: Option<Weather> = None;
    let mut worst = (0.0f64, 0.0f64);
    for tick in 0..60 * 200 {
        pass(&mut world, TICK);
        let heard = *world.get::<Weather>(place).unwrap();
        let shown = glide.show(&heard, f64::from(tick) / 60.0);
        if let Some(before) = before.filter(|_| tick > 120) {
            let speed = (shown.gone - before.gone) * 60.0;
            worst.0 = worst.0.max((speed - f64::from(shown.speed)).abs());
            worst.1 = worst.1.max((shown.gone - heard.gone).abs());
            assert!((shown.cover - before.cover).abs() < 0.01 && (shown.rain - before.rain).abs() < 0.02);
        }
        before = Some(shown);
    }
    println!("the speed was off by at most {:.2} of 5 m/s, and the clouds by {:.1} m", worst.0, worst.1);
    assert!(worst.0 < 1.5 && worst.1 < 12.0, "{worst:?}");
}

#[test]
fn things_get_wet_and_dry_again() {
    let all = seconds(Climate { lasts: 200.0, ..QUICK }, 6000);
    assert!(all.iter().any(|w| w.wet > 0.95) && all.iter().any(|w| w.wet == 0.0));
    // It is still wet a little after the rain, but not for ever.
    let after = all.windows(2).filter(|w| w[0].rain > 0.0 && w[1].rain == 0.0);
    assert!(after.map(|w| w[1].wet).fold(0.0, f32::max) > 0.5);
}

#[test]
fn strange_climates_are_harmless() {
    for strange in [f32::NAN, f32::INFINITY, -f32::INFINITY, -1.0, 0.0, 1e30] {
        let climate = Climate {
            clearest: strange,
            cloudiest: strange,
            rainy: strange,
            lasts: strange,
            changes: strange,
            ..QUICK
        };
        for w in seconds(climate, 100) {
            let fine = |x: f32| (0.0..=1.0).contains(&x);
            assert!(fine(w.cover) && fine(w.rain) && fine(w.wet) && w.gone.is_finite(), "{strange}: {w:?}");
        }
    }
}
