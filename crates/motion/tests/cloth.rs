//! Cloth hangs, blows, lies on things and never stretches.

use das_math::{DVec3, Quat, Random, Vec3};
use das_model::MeshPoint;
use das_motion::{Around, Cloth, Held, Round, Sheet};

const DOWN: Vec3 = Vec3::new(0.0, -9.8, 0.0);

fn still() -> Around<'static> {
    Around { seconds: 1.0 / 60.0, gravity: DOWN, ..Around::default() }
}

fn run(cloth: &mut Cloth, seconds: f32, around: &Around) {
    for _ in 0..(seconds * 60.0) as u32 {
        cloth.step(DVec3::ZERO, Quat::NONE, around);
    }
}

/// The most that two neighbours are further apart than they were cut, as a part.
fn stretched(cloth: &Cloth, sheet: &Sheet) -> f32 {
    let (right, below) = (sheet.wide / (sheet.across - 1) as f32, sheet.long / (sheet.down - 1) as f32);
    let mut most = 0.0_f32;
    for y in 0..sheet.down {
        for x in 0..sheet.across {
            let at = cloth.point(x, y);
            if x + 1 < sheet.across {
                most = most.max(at.distance(cloth.point(x + 1, y)) / right - 1.0);
            }
            if y + 1 < sheet.down {
                most = most.max(at.distance(cloth.point(x, y + 1)) / below - 1.0);
            }
        }
    }
    most
}

#[test]
fn a_banner_hangs_straight_and_does_not_stretch() {
    for heavy in [0.05, 0.15, 2.0] {
        let sheet = Sheet { heavy, ..Sheet::START };
        let mut cloth = Cloth::new(&sheet).unwrap();
        run(&mut cloth, 5.0, &still());
        let end = cloth.point(5, 16);
        println!("{heavy} kg: its end is at {end:?}, stretched {:.4}", stretched(&cloth, &sheet));
        assert!(end.distance(Vec3::new(0.0, -2.0, 0.0)) < 0.02, "{end:?}");
        assert!(stretched(&cloth, &sheet) < 0.02);
    }
}

#[test]
fn a_gathered_curtain_falls_into_folds_down_to_its_hem() {
    let sheet = Sheet { gathered: 0.3, across: 13, down: 15, ..Sheet::START };
    let mut cloth = Cloth::new(&sheet).unwrap();
    run(&mut cloth, 6.0, &still());
    let hem: Vec<Vec3> = (0..13).map(|x| cloth.point(x, 14)).collect();
    let deep = hem.iter().map(|at| at.z).fold(-9.0, f32::max) - hem.iter().map(|at| at.z).fold(9.0, f32::min);
    assert!(deep > 0.05, "its hem is {deep} m deep");
    println!("its hem is {deep:.2} m deep and {:.2} m wide", hem[12].x - hem[0].x);
    assert!(hem[12].x - hem[0].x < 1.15, "and not as wide as it was cut");
    assert!(stretched(&cloth, &sheet) < 0.02);
}

#[test]
fn wind_lifts_it_and_lets_it_beat() {
    let sheet =
        Sheet { wide: 1.8, long: 1.1, across: 19, down: 11, heavy: 0.12, held: Held::Side, ..Sheet::START };
    let mut lifted = Vec::new();
    for wind in [0.0, 4.0, 12.0] {
        let mut cloth = Cloth::new(&sheet).unwrap();
        let around = Around { wind: Vec3::new(wind, 0.0, 0.0), ..still() };
        run(&mut cloth, 20.0, &around);
        // Its free corners, for two seconds.
        let (mut low, mut high, mut mean) =
            (Vec3::new(9.0, 9.0, 9.0), Vec3::new(-9.0, -9.0, -9.0), Vec3::ZERO);
        for _ in 0..120 {
            cloth.step(DVec3::ZERO, Quat::NONE, &around);
            let end = cloth.point(18, 5);
            (low, high, mean) = (low.min(end), high.max(end), mean + end * (1.0 / 120.0));
        }
        let beats = (high - low).z;
        println!(
            "wind {wind}: its end is at {mean:.2?} and beats by {beats:.2} m, stretched {:.3}",
            stretched(&cloth, &sheet)
        );
        assert!(stretched(&cloth, &sheet) < 0.12, "at {wind} m/s");
        lifted.push((mean, beats));
    }
    // A storm pulls at it as hard as it can, and it is still no rubber.
    let mut cloth = Cloth::new(&sheet).unwrap();
    let mut furthest = 0.0_f32;
    for _ in 0..240 {
        cloth.step(DVec3::ZERO, Quat::NONE, &Around { wind: Vec3::new(60.0, 0.0, 8.0), ..still() });
        furthest = (0..11).map(|y| cloth.point(18, y).distance(cloth.point(0, y))).fold(furthest, f32::max);
    }
    println!("in a storm its end is {furthest:.3} m from the pole");
    assert!(furthest < 1.8 * 1.01, "{furthest}");
    let [(calm, still), (_, some), (strong, much)] = lifted[..] else { panic!() };
    assert!(still < 0.02, "without wind it comes to rest, and moves {still} m");
    assert!(some > 0.05 && much > 0.05, "a flag beats, and does not stand like a board");
    assert!(
        strong.x > calm.x + 0.5 && strong.y > calm.y + 0.4,
        "the wind carries it: {calm:?} and {strong:?}"
    );
}

#[test]
fn it_lies_over_a_ball_and_on_the_ground() {
    let sheet = Sheet { wide: 1.6, long: 1.6, across: 15, down: 15, held: Held::Nowhere, ..Sheet::START };
    // It begins flat, one metre over the ground, and the ball is under its middle.
    let lies = Quat::around(Vec3::X, -std::f32::consts::FRAC_PI_2);
    let ball = Vec3::new(0.0, -0.8, -0.45);
    let solids = [Round { a: ball, b: ball, radius: 0.35 }];
    let floor = Some((Vec3::new(0.0, 0.0, -0.8), Vec3::Z));
    let mut cloth = Cloth::new(&sheet).unwrap();
    for _ in 0..360 {
        cloth.step(DVec3::new(0.0, 1.0, 0.0), lies, &Around { solids: &solids, floor, ..still() });
    }
    let (mut top, mut lowest) = (-9.0_f32, 9.0_f32);
    for (x, y) in (0..15).flat_map(|y| (0..15).map(move |x| (x, y))) {
        let at = cloth.point(x, y);
        assert!(at.distance(ball) > 0.35, "point {x} {y} is inside of the ball: {at:?}");
        assert!(at.z > -0.8, "point {x} {y} is in the ground: {at:?}");
        (top, lowest) = (top.max(at.z), lowest.min(at.z));
    }
    assert!((top - -0.09).abs() < 0.03, "its middle lies on the ball: {top}");
    assert!(lowest < -0.7, "its edges hang down: {lowest}");
    println!("over a ball it is stretched {:.3}", stretched(&cloth, &sheet));
    assert!(stretched(&cloth, &sheet) < 0.05);
}

#[test]
fn a_cape_follows_whoever_wears_it() {
    let sheet = Sheet { wide: 0.7, long: 1.2, ..Sheet::START };
    let mut cloth = Cloth::new(&sheet).unwrap();
    let mut at = DVec3::new(3000.0, 1.6, 0.0);
    cloth.step(at, Quat::NONE, &still());
    for _ in 0..180 {
        at.z -= 6.0 / 60.0;
        cloth.step(at, Quat::NONE, &still());
    }
    let end = cloth.point(5, 16);
    println!("behind somebody who runs its end is at {end:.2?}");
    assert!(end.z > 0.35 && end.y > -1.15, "it flies behind somebody who runs: {end:?}");
    assert!(cloth.point(0, 0).distance(Vec3::new(-0.35, 0.0, 0.0)) < 1e-3, "it stays on the shoulders");
    // They come out of a door on the other side of the world. It does not follow through all that lies between.
    let before = end;
    cloth.step(at + DVec3::new(900.0, 0.0, 0.0), Quat::NONE, &still());
    assert!(cloth.point(5, 16).distance(before) < 0.05);
    assert!(stretched(&cloth, &sheet) < 0.05);
}

#[test]
fn a_blast_throws_it_and_only_if_it_is_near() {
    let mut cloth = Cloth::new(&Sheet::START).unwrap();
    run(&mut cloth, 2.0, &still());
    cloth.blast(Vec3::new(0.0, -1.5, 9.0), 20.0, 6.0);
    run(&mut cloth, 0.3, &still());
    assert!(cloth.point(5, 16).z.abs() < 0.01, "that was too far away");
    cloth.blast(Vec3::new(0.0, -1.5, 1.0), 12.0, 6.0);
    run(&mut cloth, 0.3, &still());
    assert!(cloth.point(5, 16).z < -0.6, "{:?}", cloth.point(5, 16));
    run(&mut cloth, 12.0, &still());
    assert!(cloth.point(5, 16).z.abs() < 0.1, "it hangs still again: {:?}", cloth.point(5, 16));
}

#[test]
fn somebody_can_let_go_of_it() {
    let mut cloth = Cloth::new(&Sheet { held: Held::Corners, ..Sheet::START }).unwrap();
    cloth.hold(10, 0, Vec3::new(0.4, 0.0, 0.0));
    run(&mut cloth, 3.0, &still());
    let sags = cloth.point(5, 0).y;
    assert!(sags < -0.005 && sags > -0.4, "it sags between its corners: {sags}");
    cloth.let_go(10, 0);
    let floor = Some((Vec3::new(0.0, -4.0, 0.0), Vec3::Y));
    run(&mut cloth, 3.0, &Around { floor, ..still() });
    assert!(cloth.point(10, 0).y < -0.8, "it hangs by one corner");
    cloth.let_go(0, 0);
    run(&mut cloth, 3.0, &Around { floor, ..still() });
    assert!((0..11).all(|x| cloth.point(x, 0).y < -3.6), "it lies on the ground");
    cloth.hold(0, 0, Vec3::new(-0.6, 0.0, 0.0));
    run(&mut cloth, 3.0, &Around { floor, ..still() });
    assert!(cloth.point(0, 0).y > -0.01 && cloth.point(5, 8).y < -0.5, "somebody picked it up");
}

#[test]
fn its_bones_bend_the_mesh_as_its_points_lie() {
    let mut cloth = Cloth::new(&Sheet { held: Held::Side, ..Sheet::START }).unwrap();
    let look = |u: f32, _: f32| (u < 0.95).then(MeshPoint::default);
    let mesh = cloth.mesh(2, look);
    run(&mut cloth, 1.0, &Around { wind: Vec3::new(5.0, 0.0, 2.0), ..still() });
    let bones: Vec<_> = cloth.bones().collect();
    let (mut checked, mut worst) = (0, 0.0_f32);
    for point in &mesh.points {
        // Points of the mesh that are right on a bone go where that is.
        if let Some(i) = point.weights.iter().position(|weight| *weight > 0.999) {
            let bone = usize::from(point.bones[i]);
            let at = bones[bone].0.turn(point.at) + bones[bone].1;
            worst = worst.max(at.distance(cloth.point(bone % 11, bone / 11)));
            checked += 1;
        }
    }
    assert!(checked > 300 && worst < 0.002, "{checked} points, at most {worst} m off");
    assert!(mesh.points.iter().all(|point| (point.weights.iter().sum::<f32>() - 1.0).abs() < 1e-5));
    assert!(mesh.order.len() < 20 * 32 * 12, "there is a hole along its edge");
}

#[test]
fn the_same_steps_make_the_same_folds_and_strange_numbers_do_no_harm() {
    let mut random = Random::new(4);
    let mut two = [0; 2].map(|_| Cloth::new(&Sheet::START).unwrap());
    let bad = [f32::NAN, f32::INFINITY, -1e30, 1e30, 0.0, 1.0];
    for i in 0..1500 {
        let strange = i % 9 == 0;
        let mut some = || if strange { bad[random.below(6) as usize] } else { random.between(-1.0, 1.0) };
        let solids =
            [Round { a: Vec3::new(some(), some(), 0.0), b: Vec3::new(0.0, some(), 0.0), radius: some() }];
        let around = Around {
            seconds: if strange { some() } else { 1.0 / 60.0 },
            gravity: DOWN * some(),
            wind: Vec3::new(some(), some(), some()) * 8.0,
            solids: &solids,
            floor: Some((Vec3::new(0.0, -1.5 + some(), 0.0), Vec3::Y)),
        };
        let at = DVec3::new(f64::from(some()), 0.0, f64::from(some()));
        let turn = Quat::around(Vec3::Y, 0.1 * some());
        two.iter_mut().for_each(|cloth| cloth.step(at, turn, &around));
    }
    assert_eq!(two[0], two[1]);
    let fine = |(turn, shift): (Quat, Vec3)| {
        turn.to_array().iter().all(|part| part.is_finite()) && shift.is_finite() && shift.length() < 60.0
    };
    assert!(two[0].bones().all(fine), "{:?}", two[0].point(5, 5));
}

#[test]
fn a_sheet_that_cannot_be_says_why() {
    let wrong = |sheet: Sheet| Cloth::new(&sheet).unwrap_err();
    assert!(wrong(Sheet { across: 1, ..Sheet::START }).contains("this one has 1 by 17"));
    assert!(wrong(Sheet { across: 40, down: 40, ..Sheet::START }).contains("to 255 points"));
    assert!(wrong(Sheet { wide: f32::NAN, ..Sheet::START }).contains("NaN by 2 m"));
}

/// Twenty banners of 187 points in one picture.
#[test]
#[ignore = "budget: run in release by cargo xtask check"]
fn budget_20_banners() {
    let mut all = [0; 20].map(|_| Cloth::new(&Sheet::START).unwrap());
    let around = Around { wind: Vec3::new(3.0, 0.0, 1.0), ..still() };
    let mut times: Vec<f64> = (0..200)
        .map(|_| {
            let start = std::time::Instant::now();
            all.iter_mut().for_each(|cloth| cloth.step(DVec3::ZERO, Quat::NONE, &around));
            start.elapsed().as_secs_f64() * 1e3
        })
        .collect();
    times.sort_by(f64::total_cmp);
    println!("20 banners take {:.3} ms, slowest in 100 {:.3} ms", times[100], times[198]);
    assert!(times[100] < 3.0, "{} ms", times[100]);
}
