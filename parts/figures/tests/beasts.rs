//! Animals with four legs.

use das_figures::{Beasts, Does, Frame};
use das_math::{DVec3, Vec3};
use das_model::Model;
use das_place::Spot;

const ANIMAL: &str = "
fine 0.05
paint coat 0.5 0.4 0.3
bone body at 0 1.12 0.35
bone chest in body at 0 1.14 -0.10
bone neck in chest at 0 1.24 -0.52
bone nape in neck at 0 1.56 -0.74
bone head in nape at 0 1.80 -0.86
bone tail in body at 0 1.24 0.72
both bone fore1 in chest at 0.14 0.98 -0.42
both bone fore2 in fore1 at 0.15 0.50 -0.38
both bone hind1 in body at 0.15 1.02 0.48
both bone hind2 in hind1 at 0.16 0.56 0.62
ball body coat at 0 1.1 0.3 size 0.4 0.4 0.4
both spot fore in fore2 at 0.15 0.0 -0.42
both spot hind in hind2 at 0.16 0.0 0.55
";
const SECONDS: f32 = 1.0 / 60.0;

#[test]
fn hooves_stand_still_and_heads_go_down_to_graze() {
    let model = Model::read(ANIMAL).unwrap();
    let (frame, mut all) = (Frame::new(&model).unwrap(), Beasts::default());
    let who = "e7".parse().unwrap();
    let floor = |from: DVec3, to: DVec3| {
        (from.y >= 0.0 && to.y <= 0.0).then_some((DVec3::new(from.x, 0.0, from.z), Vec3::Y))
    };
    for speed in [1.3, 7.0] {
        let mut spot = Spot::default();
        let (mut before, mut stood) = ([DVec3::ZERO; 4], 0);
        for picture in 0..300 {
            spot.at.z -= f64::from(speed * SECONDS);
            let velocity = Vec3::new(0.0, 0.0, -speed);
            let bones = all.show(&frame, who, (&spot, Does { velocity, ..Does::default() }), SECONDS, floor);
            for (leg, name) in ["fore.r", "hind.r", "fore.l", "hind.l"].into_iter().enumerate() {
                let tip = model.spot(name).unwrap().at;
                let bone = model.bone(&name.replace('.', "2.")).unwrap();
                let at = spot.at + (bones[bone].0.turn(tip) + bones[bone].1).wide();
                assert!(at.y > -0.02, "{name} is {} m in the ground at {speed} m/s", at.y);
                if picture > 60 && at.distance(before[leg]) < 0.002 {
                    stood += 1;
                    assert!(at.y < 0.03, "{name} stands {} m over the ground", at.y);
                }
                before[leg] = at;
            }
        }
        println!("at {speed} m/s feet stood in {stood} of 960 places");
        assert!(stood > 200, "at {speed} m/s feet stood only {stood} times of 960");
    }
    let head = |bones: &[(das_math::Quat, Vec3)]| {
        let bone = model.bone("head").unwrap();
        (bones[bone].0.turn(Vec3::new(0.0, 1.75, -1.2)) + bones[bone].1).y
    };
    let mut high = [0.0; 2];
    for grazes in [false, true] {
        for _ in 0..240 {
            let bones =
                all.show(&frame, who, (&Spot::default(), Does { grazes, ..Does::default() }), SECONDS, floor);
            high[usize::from(grazes)] = head(&bones);
        }
    }
    println!("the nose is {high:?} m up");
    assert!(high[0] > 1.5 && high[1] < 0.5 && high[1] > 0.1, "the nose is {high:?} m up");
    // Nonsense does not break it, and a wrong model says what is missing.
    let bones = all.show(
        &frame,
        who,
        (&Spot::default(), Does { velocity: Vec3::X * f32::NAN, grazes: true, stalks: true }),
        f32::NAN,
        floor,
    );
    assert!(bones.iter().all(|(turn, shift)| turn.w.is_finite() && shift.is_finite()));
    let wrong = Model::read(&ANIMAL.replace("spot hind in", "spot paw in")).unwrap();
    assert!(Frame::new(&wrong).err().unwrap().contains("spot hind.r"));
}

#[test]
fn a_dead_animal_falls_from_its_last_step() {
    let model = Model::read(ANIMAL).unwrap();
    let (frame, mut all) = (Frame::new(&model).unwrap(), Beasts::default());
    let who = "e7".parse().unwrap();
    let floor = |from: DVec3, to: DVec3| {
        (from.y >= 0.0 && to.y <= 0.0).then_some((DVec3::new(from.x, 0.0, from.z), Vec3::Y))
    };
    let body = model.bone("body").unwrap();
    let up = |bones: &[(das_math::Quat, Vec3)]| bones[body].0.up().y;
    let rest = model.bones[body].at;
    let height = |bones: &[(das_math::Quat, Vec3)]| (bones[body].0.turn(rest) + bones[body].1).y;
    let pull = Vec3::Y * -9.8;
    let mut spot = Spot::default();
    // Whichever step it was in, and however fast it went.
    let (mut sides, mut all_of_them) = (0, 0);
    for speed in [0.0, 2.0, 6.0, 9.0] {
        for pictures in 60..84 {
            (all, spot) = (Beasts::default(), Spot::default());
            let velocity = Vec3::new(0.0, 0.0, -speed);
            let mut high = 0.0;
            for _ in 0..pictures {
                spot.at.z -= f64::from(speed * SECONDS);
                let does = Does { velocity, ..Does::default() };
                high = up(&all.show(&frame, who, (&spot, does), SECONDS, floor));
            }
            let first = up(&all.fall(&frame, who, (&spot, pull), SECONDS, floor));
            assert!((first - high).abs() < 0.1, "it jumps from {high} to {first}");
            let mut last = Vec::new();
            (0..300).for_each(|_| last = all.fall(&frame, who, (&spot, pull), SECONDS, floor));
            let what = format!(
                "at {speed} m/s after {pictures} pictures: up {}, {} m high",
                up(&last),
                height(&last)
            );
            // On its side or, when it ran, on its belly. It stands with its back at more than twice this height.
            assert!(height(&last) < 0.45, "it still stands or hangs {what}");
            sides += u32::from(up(&last).abs() < 0.6);
            all_of_them += 1;
        }
    }
    println!("{sides} of {all_of_them} lie on their side");
    assert!(sides * 2 > all_of_them, "only {sides} of {all_of_them} fall over");
    // One that was dead before anybody came lies there at once.
    assert_eq!(all.fall(&frame, "e9".parse().unwrap(), (&spot, pull), SECONDS, floor), frame.lies());
}
