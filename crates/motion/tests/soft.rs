//! Flesh wobbles and gives way, and hair hangs and swings.

use das_math::{DVec3, Quat, Vec3, cos, sin};
use das_model::{Mesh, MeshPoint};
use das_motion::{Around, Cut, Flesh, Hair, Round, Soft};

const DOWN: Vec3 = Vec3::new(0.0, -9.8, 0.0);

fn still() -> Around<'static> {
    Around { seconds: 1.0 / 60.0, gravity: DOWN, ..Around::default() }
}

fn jelly() -> Soft {
    let mut soft = Soft::new(&Flesh::START).unwrap();
    soft.hold(|at| at.y < 0.01);
    (0..240).for_each(|_| soft.step(DVec3::ZERO, Quat::NONE, &still()));
    soft
}

/// The skin of the upper half of a head.
fn skin(count: usize) -> Vec<(Vec3, Vec3)> {
    let one = |i: usize| {
        let y = 0.1 + 0.9 * i as f32 / count as f32;
        let (wide, turn) = ((1.0 - y * y).max(0.0).sqrt(), i as f32 * 2.399_963);
        Vec3::new(cos(turn) * wide, y, sin(turn) * wide)
    };
    (0..count).map(one).map(|way| (way * 0.1, way)).collect()
}

fn head() -> [Round; 1] {
    [Round { a: Vec3::ZERO, b: Vec3::ZERO, radius: 0.1 }]
}

#[test]
fn a_jelly_wobbles_and_comes_to_rest_as_it_was() {
    let mut soft = jelly();
    let top = Vec3::new(0.0, 1.0, 0.0);
    let rest = soft.point(top);
    assert!(rest.distance(top) < 0.03, "{rest:?}");
    assert!(!soft.moves());
    soft.hit(top, Vec3::new(3.0, 0.0, 0.0), 0.8);
    let (mut most, mut least) = (0.0_f32, 0.0_f32);
    for _ in 0..60 {
        soft.step(DVec3::ZERO, Quat::NONE, &still());
        let off = soft.point(top).x - rest.x;
        (most, least) = (most.max(off), least.min(off));
    }
    println!("it swings from {least:.3} to {most:.3} m");
    assert!(most > 0.03 && least < -0.01, "there and back: {least} to {most}");
    assert!(soft.moves());
    (0..600).for_each(|_| soft.step(DVec3::ZERO, Quat::NONE, &still()));
    assert!(soft.point(top).distance(rest) < 0.002);
    assert!(!soft.moves());
}

#[test]
fn a_foot_presses_flesh_in_and_it_bulges() {
    let mut soft = jelly();
    let (top, side) = (Vec3::new(0.0, 1.0, 0.0), Vec3::new(0.5, 0.66, 0.0));
    let before = soft.point(side).x;
    let foot = [Round { a: Vec3::new(-1.0, 1.15, 0.0), b: Vec3::new(1.0, 1.15, 0.0), radius: 0.45 }];
    let around = Around { solids: &foot, ..still() };
    (0..300).for_each(|_| soft.step(DVec3::ZERO, Quat::NONE, &around));
    println!("its top is at {:.2}, its side went out {:.3}", soft.point(top).y, soft.point(side).x - before);
    assert!(soft.point(top).y < 0.85, "{:?}", soft.point(top));
    assert!(soft.point(side).x > before + 0.005, "it goes somewhere else");
}

#[test]
fn flesh_moves_the_mesh_that_was_bound_to_it() {
    let mut soft = jelly();
    let points: Vec<Vec3> =
        [(0.1, 0.9, 0.2), (-0.3, 0.4, 0.1), (0.5, 1.0, 0.5)].map(|(x, y, z)| Vec3::new(x, y, z)).into();
    let mut mesh = Mesh::default();
    mesh.points.extend(points.iter().map(|at| MeshPoint { at: *at, ..MeshPoint::default() }));
    soft.bind(&mut mesh);
    let turn = Quat::around(Vec3::Y, 0.4);
    soft.hit(Vec3::new(0.0, 1.0, 0.0), Vec3::new(2.0, 0.0, 1.0), 1.0);
    (0..6).for_each(|i| soft.step(DVec3::new(f64::from(i) * 0.02, 0.0, 0.0), turn, &still()));
    let bones: Vec<_> = soft.bones().collect();
    for point in &mesh.points {
        let moved = (0..4).fold(Vec3::ZERO, |sum, i| {
            let (turn, at) = bones[usize::from(point.bones[i])];
            sum + (turn.turn(point.at) + at) * point.weights[i]
        });
        let far = moved.distance(soft.point(point.at));
        assert!(far < 0.03, "{:?} is {far} m off", point.at);
        assert!((point.weights.iter().sum::<f32>() - 1.0).abs() < 1e-5);
    }
}

#[test]
fn hair_hangs_swings_and_never_gets_longer() {
    let cut = Cut { stiff: 0.0, combed: Vec3::ZERO, ..Cut::START };
    let (mut hair, mesh) = Hair::grow(&cut, &skin(400), Vec3::new(0.1, 0.1, 0.1), 3).unwrap();
    assert_eq!(mesh.points.len(), 400 * 11 * 3);
    let around = Around { solids: &head(), ..still() };
    (0..600).for_each(|_| hair.step(DVec3::ZERO, Quat::NONE, &around));
    let low = hair.ends().filter(|end| end.y < 0.02).count();
    assert!(low > hair.ends().count() / 2, "most of it hangs: {low}");
    let rest: Vec<Vec3> = hair.ends().collect();
    // Somebody turns the head.
    let mut swung = 0.0_f32;
    for i in 0..90 {
        let turn = Quat::around(Vec3::Y, (i as f32 * 0.12).min(1.5));
        hair.step(DVec3::ZERO, turn, &around);
        for (end, rest) in hair.ends().zip(&rest) {
            swung = swung.max(end.distance(*rest));
        }
        for long in hair.lengths() {
            assert!((long - cut.long).abs() < cut.long * 0.02, "{long}");
        }
    }
    println!("its ends swing {swung:.2} m");
    assert!(swung > 0.05);
}

#[test]
fn hair_lies_on_a_head_and_blows_with_the_wind() {
    let (hair, _) = Hair::grow(&Cut::START, &skin(400), Vec3::new(0.1, 0.1, 0.1), 3).unwrap();
    let mean = |wind: f32| {
        let mut hair = hair.clone();
        let around = Around { wind: Vec3::new(wind, 0.0, 0.0), solids: &head(), ..still() };
        (0..600).for_each(|_| hair.step(DVec3::ZERO, Quat::NONE, &around));
        assert!(hair.ends().all(|end| end.length() > 0.095), "none goes into the head");
        hair.ends().fold(0.0, |sum, end| sum + end.x) / hair.ends().count() as f32
    };
    let (calm, blown) = (mean(0.0), mean(8.0));
    println!("wind takes it {:.2} m along", blown - calm);
    assert!(blown > calm + 0.03, "{calm} and {blown}");
}

#[test]
fn flesh_and_hair_that_cannot_be_say_why() {
    let much = Soft::new(&Flesh { points: [9, 9, 9], ..Flesh::START }).unwrap_err();
    assert!(much.contains("255"), "{much}");
    let flat = Soft::new(&Flesh { high: Flesh::START.low, ..Flesh::START }).unwrap_err();
    assert!(flat.contains("1 cm"), "{flat}");
    let bald = Hair::grow(&Cut::START, &[], Vec3::ZERO, 1).unwrap_err();
    assert!(bald.contains("60,000"), "{bald}");
    let endless = Hair::grow(&Cut { long: 40.0, ..Cut::START }, &skin(50), Vec3::ZERO, 1).unwrap_err();
    assert!(endless.contains("3 m"), "{endless}");
}

#[test]
fn strange_numbers_do_flesh_and_hair_no_harm() {
    let mut soft = jelly();
    let (mut hair, _) = Hair::grow(&Cut::START, &skin(100), Vec3::ZERO, 1).unwrap();
    let bad = [Round { a: Vec3::new(f32::NAN, 0.0, 0.0), b: Vec3::ZERO, radius: f32::INFINITY }];
    for value in [f32::NAN, f32::INFINITY, -1e30, 1e30] {
        let odd = Vec3::new(value, 0.0, 0.0);
        let around =
            Around { seconds: value, gravity: odd, wind: odd, solids: &bad, floor: Some((odd, odd)) };
        soft.hit(odd, odd, value);
        for at in [DVec3::ZERO, DVec3::new(f64::from(value), 0.0, 0.0)] {
            soft.step(at, Quat::NONE, &around);
            hair.step(at, Quat::NONE, &around);
        }
        (0..30).for_each(|_| soft.step(DVec3::ZERO, Quat::NONE, &still()));
        (0..30).for_each(|_| hair.step(DVec3::ZERO, Quat::NONE, &still()));
    }
    assert!(soft.bones().chain(hair.bones()).all(|(_, at)| at.is_finite() && at.length() < 3.0));
}

#[test]
#[ignore = "measures time"]
fn budget_40_soft_things_and_20_heads() {
    let mut soft: Vec<Soft> = (0..40).map(|_| jelly()).collect();
    let hair = Hair::grow(&Cut::START, &skin(3000), Vec3::ZERO, 1).unwrap().0;
    let mut hair = vec![hair; 20];
    let around = Around { wind: Vec3::new(4.0, 0.0, 0.0), solids: &head(), ..still() };
    let mut best = [f64::MAX; 2];
    for _ in 0..60 {
        let start = std::time::Instant::now();
        soft.iter_mut().for_each(|soft| soft.step(DVec3::ZERO, Quat::NONE, &still()));
        let middle = std::time::Instant::now();
        hair.iter_mut().for_each(|hair| hair.step(DVec3::ZERO, Quat::NONE, &around));
        let took = [middle - start, middle.elapsed()].map(|took| took.as_secs_f64() * 1000.0);
        best = [best[0].min(took[0]), best[1].min(took[1])];
    }
    println!("40 soft things take {:.2} ms, 20 heads {:.2} ms", best[0], best[1]);
    assert!(best[0] < 2.0 && best[1] < 1.0, "over 2 and 1 ms: {best:?}");
}

#[test]
fn hair_grows_where_an_art_script_says() {
    let skin = Hair::roots("# a word\n0 17800 -900 0 0 -100\n\n10 18700 0 0 100 0\n-750 17900 5 -100 0 0\n")
        .unwrap();
    assert_eq!(skin.len(), 3);
    assert!(skin[0].0.distance(Vec3::new(0.0, 1.78, -0.09)) < 1e-6 && skin[1].1 == Vec3::Y);
    assert!(Hair::grow(&Cut::START, &skin, Vec3::Y, 1).is_ok());
    let problem = Hair::roots("1 2 3 0 100 0\n1 2 three 0 100 0").unwrap_err();
    assert!(problem.contains("line 2") && problem.contains("cargo das art"), "{problem}");
}

#[test]
fn combed_hair_lies_on_the_head_and_not_in_it() {
    // Straight down, from the top of a round head.
    let cut = Cut { long: 0.05, combed: Vec3::new(0.0, -0.9, 0.5), curl: 0.0, ..Cut::START };
    let (hair, _) = Hair::grow(&cut, &skin(3000), Vec3::Y, 3).unwrap();
    let least = hair.ends().map(|end| end.length()).fold(f32::MAX, f32::min);
    assert!(least > 0.1, "a lock ends {least} m from the middle of a head that is 0.1 m wide each way");
}

#[test]
fn parted_hair_falls_to_its_own_side() {
    let cut = Cut { long: 0.15, combed: Vec3::new(0.0, -0.5, 0.2), parted: 1.2, curl: 0.0, ..Cut::START };
    let skin = skin(2000);
    let (_, mesh) = Hair::grow(&cut, &skin, Vec3::Y, 3).unwrap();
    let hairs = mesh.points.len() / skin.len();
    for (points, (root, _)) in mesh.points.chunks(hairs).zip(&skin) {
        let end = points[hairs - 1].at;
        let side = if root.x < 0.0 { -1.0 } else { 1.0 };
        assert!(end.x * side > 0.03, "hair from {root:?} ends at {end:?}, in the parting or across it");
    }
    let problem = Hair::grow(&Cut { parted: -1.0, ..cut }, &skin, Vec3::Y, 3).unwrap_err();
    assert!(problem.contains("parted from 0"), "{problem}");
}
