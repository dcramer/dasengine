//! Ground that is only a distance, compared with shapes whose answers are known.

use das_entity::{Entity, World};
use das_math::{DVec3, Quat, Random, Vec3, cos, sin};
use das_physics::{Collider, Form, Ground, Grounds, Placed, Space, What, form, layer, register};
use das_place::{Place, Spot, seen_from};
use std::{collections::BTreeMap, sync::Arc};

/// A round world.
#[derive(Debug)]
struct Globe(f64);

impl Ground for Globe {
    fn distance(&self, at: DVec3) -> (f32, Vec3) {
        ((at.length() - self.0) as f32, at.narrow().direction_or(Vec3::Y))
    }
    fn reach(&self) -> f64 {
        self.0
    }
}

/// Waves of a metre and a half, 12 m apart.
#[derive(Debug)]
struct Hills;

fn height(x: f64, z: f64) -> f32 {
    1.5 * sin(x as f32 * 0.5) * cos(z as f32 * 0.5)
}

impl Ground for Hills {
    fn distance(&self, at: DVec3) -> (f32, Vec3) {
        let (x, z) = (at.x as f32 * 0.5, at.z as f32 * 0.5);
        let slope = Vec3::new(-0.75 * cos(x) * cos(z), 1.0, 0.75 * sin(x) * sin(z));
        ((at.y as f32 - height(at.x, at.z)) / slope.length(), slope.direction_or(Vec3::Y))
    }
    fn reach(&self) -> f64 {
        1e6
    }
}

fn world(ground: Arc<dyn Ground>, spot: Spot) -> (World, Entity) {
    let mut world = World::new();
    world.register::<Spot>();
    world.register::<Place>();
    register(&mut world);
    world.tick = 1;
    let place = world.spawn((spot, Place::default()));
    world.set_derived(Grounds(BTreeMap::from([(place, ground)])));
    (world, place)
}

fn direction(random: &mut Random) -> Vec3 {
    let mut part = || random.between(-1.0, 1.0);
    Vec3::new(part(), part(), part()).direction_or(Vec3::Y)
}

fn forms() -> [Form; 6] {
    let of = |form, size| Form::of(&Collider { form, size, ..Collider::default() });
    [
        Form::ball(0.5),
        Form::capsule(0.35, 1.8),
        of(form::BOX, Vec3::new(1.0, 0.6, 2.2)),
        of(form::CYLINDER, Vec3::new(1.2, 0.8, 1.2)),
        of(form::WEDGE, Vec3::new(1.5, 1.0, 1.5)),
        Form::block(Vec3::new(0.2, 0.2, 0.2)),
    ]
}

#[test]
fn a_round_ground_answers_like_a_ball() {
    let mut random = Random::new(21);
    let spot = Spot { at: DVec3::new(4e8, -3e5, 7e7), turn: Quat::around(Vec3::X, 1.1), ..Spot::default() };
    let (mut world, place) = world(Arc::new(Globe(500.0)), spot);
    let other = world.spawn((
        Spot { at: spot.at + DVec3::new(0.0, 900.0, 0.0), turn: Quat::around(Vec3::Z, 0.7), ..spot },
        Place::default(),
    ));
    let space = world.refresh::<Space>();
    let what = What::layers(layer::EVERYTHING);
    let globe = Placed { form: Form::ball(500.0), at: Vec3::ZERO, turn: Quat::NONE };
    let (mut hits, mut misses) = (0, 0);
    for case in 0..3000 {
        let at = direction(&mut random) * random.between(501.5, 540.0);
        let way = (direction(&mut random) - at.direction_or(Vec3::Y) * 0.3) * 60.0;
        // Asked from inside the place, and from another one that is turned.
        let inside = Spot { at: at.wide(), place, turn: Quat::around(direction(&mut random), 1.0) };
        let (far, turn) = seen_from(&world, &inside, other);
        let (outside, there) = (Spot { at: far, place: other, turn }, turn * inside.turn.inverse());
        for form in forms() {
            let from = Placed { form, at, turn: inside.turn };
            let wanted = das_physics::sweep(&from, &globe, way, 0.0);
            for (spot, way) in [(inside, way), (outside, there.turn(way))] {
                let found = space.sweep(&world, form, &spot, way, what);
                match (wanted, found) {
                    (Some(wanted), Some(found)) => {
                        // Two flat things meet a curve this large within a few millimetres of each other.
                        let off = (wanted.part - found.part).abs() * way.length();
                        let steep = way.direction_or(Vec3::Y).dot(found.normal).abs();
                        assert!(off * steep < 0.02, "case {case}: {off} m off for {form:?} at {steep}");
                        assert_eq!(found.entity, place);
                        hits += 1;
                    }
                    (None, None) => misses += 1,
                    // Just touching or just not.
                    (wanted, found) => {
                        let touch = wanted.map_or(1.0, |touch| touch.part);
                        let moved = at + way * touch.min(found.map_or(1.0, |hit| hit.part));
                        let near = moved.length() - 500.0 - form.reach();
                        assert!(near < 0.02, "case {case}: {wanted:?} but {found:?} for {form:?}");
                    }
                }
            }
        }
        let ray = space.ray(&world, &inside, way, what);
        assert_eq!(space.is_clear(&world, &inside, way, what, &[]), ray.is_none(), "case {case}");
        let line = Placed { form: Form::ball(0.0), at, turn: Quat::NONE };
        let wanted = das_physics::sweep(&line, &globe, way, 0.0);
        if let (Some(wanted), Some(ray)) = (wanted, ray) {
            let off = (wanted.part - ray.part).abs() * way.length();
            assert!(off * way.direction_or(Vec3::Y).dot(ray.normal).abs() < 0.02, "case {case}: {off}");
        }
    }
    assert!(hits > 5000 && misses > 1000, "{hits} and {misses}");
}

#[test]
fn walking_over_hills_never_sinks_or_sticks() {
    let (mut world, place) = world(Arc::new(Hills), Spot::default());
    let space = world.refresh::<Space>();
    let what = What::layers(layer::SOLID);
    let mut random = Random::new(5);
    for case in 0..60 {
        let form = forms()[case % 2];
        let mut spot =
            Spot { at: DVec3::new(f64::from(case as u32) * 3.7, 6.0, 0.0), place, ..Spot::default() };
        let along = random.between(-3.0, 3.0);
        let mut speed = 0.0;
        let start = spot.at;
        for tick in 0..600 {
            speed -= 9.8 / 60.0;
            let wish = Vec3::new(sin(along) * 5.0, speed, cos(along) * 5.0);
            let near = space.near(&world, &spot, form.reach() + 0.5, what);
            let slid = near.slide(form, spot.turn, spot.at, wish, 1.0 / 60.0);
            speed = slid.velocity.y.max(-20.0);
            spot.at = slid.at;
            let gap = near.gap(place, form, spot.turn, spot.at).map_or(9.0, |gap| gap.distance);
            assert!(gap > -0.002, "case {case}, tick {tick}: {gap} m into the ground");
        }
        let far = (spot.at - start).narrow();
        assert!(Vec3::new(far.x, 0.0, far.z).length() > 25.0, "case {case} only got {far:?}");
    }
}

/// A trunk on a plain, and how often anyone asked.
#[derive(Debug, Default)]
struct Trunk(std::sync::atomic::AtomicUsize);

impl Ground for Trunk {
    fn distance(&self, at: DVec3) -> (f32, Vec3) {
        self.0.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let flat = Vec3::new(at.x as f32, 0.0, at.z as f32);
        let trunk = flat.length() - 0.4;
        if trunk < at.y as f32 { (trunk, flat.direction_or(Vec3::X)) } else { (at.y as f32, Vec3::Y) }
    }
    fn reach(&self) -> f64 {
        1e6
    }
}

/// A wheel that nearly touches a trunk comes down beside it, onto the ground, and that takes no longer than anywhere else.
#[test]
fn what_slides_past_a_trunk_still_reaches_the_ground() {
    let trunk = Arc::new(Trunk::default());
    let (mut world, place) = world(trunk.clone(), Spot::default());
    let space = world.refresh::<Space>();
    let wheel = Collider { form: form::CYLINDER, size: Vec3::new(1.5, 0.45, 1.5), ..Collider::default() };
    let lying = Quat::around(Vec3::Z, std::f32::consts::FRAC_PI_2);
    for lean in [0.0, 0.0005, 0.002, 0.01, 0.05] {
        for near in [0.0004, 0.002, 0.02] {
            let from = Spot { at: DVec3::new(0.4 + 0.225 + near, 1.55, 0.0), turn: lying, place };
            let before = trunk.0.load(std::sync::atomic::Ordering::Relaxed);
            // Leaning away from it, so the trunk is never in the way.
            let way = Vec3::new(lean, -1.0, 0.0);
            let hit = space.sweep(&world, Form::of(&wheel), &from, way, What::layers(layer::SOLID));
            let asked = trunk.0.load(std::sync::atomic::Ordering::Relaxed) - before;
            let hit = hit.unwrap_or_else(|| panic!("{near} m from the trunk it falls through the ground"));
            assert!((hit.part - 0.8).abs() < 0.006, "it stops after {} m and not after 0.8", hit.part);
            assert!(asked < 2_500, "{asked} questions at {near} m and {lean}");
        }
    }
}

#[test]
fn shapes_rest_on_ground_with_all_their_corners() {
    let (mut world, place) = world(Arc::new(Globe(5e6)), Spot::default());
    let space = world.refresh::<Space>();
    let spot = Spot { at: DVec3::new(0.0, 5e6 + 0.5 + 0.003, 0.0), place, ..Spot::default() };
    let near = space.near(&world, &spot, 2.0, What::layers(layer::SOLID));
    let mut points: Vec<Vec3> = Vec::new();
    let block = Placed { form: Form::block(Vec3::new(1.0, 1.0, 1.0)), at: Vec3::ZERO, turn: Quat::NONE };
    near.on_ground(&block, 0.01, |whose, patch| {
        assert_eq!(whose, place);
        assert!(patch.normal.y > 0.999);
        for (at, apart) in patch.points() {
            assert!((apart - 0.003).abs() < 0.002, "{apart}");
            points.push(*at);
        }
    });
    assert_eq!(points.len(), 4, "{points:?}");
    let middle = points.iter().fold(Vec3::ZERO, |sum, at| sum + *at * 0.25);
    assert!(Vec3::new(middle.x, 0.0, middle.z).length() < 0.01, "{points:?}");
    assert!(points.iter().all(|at| at.x.abs() > 0.49 && at.z.abs() > 0.49), "{points:?}");
    // Not asked about, not there.
    assert!(space.near(&world, &spot, 2.0, What::layers(layer::BODY)).is_empty());
    assert!(space.near(&world, &spot, 2.0, What::layers(layer::SOLID).but(place)).is_empty());
}

#[test]
#[ignore = "budget"]
fn budget_ground_questions() {
    let (mut world, place) = world(Arc::new(Hills), Spot::default());
    let space = world.refresh::<Space>();
    let mut random = Random::new(6);
    let form = Form::capsule(0.35, 1.8);
    let mut spots = Vec::new();
    for _ in 0..500 {
        let (x, z) = (f64::from(random.between(-90.0, 90.0)), f64::from(random.between(-90.0, 90.0)));
        spots.push(Spot { at: DVec3::new(x, f64::from(height(x, z)) + 1.2, z), place, ..Spot::default() });
    }
    let mut least = f64::MAX;
    let mut sum = 0.0;
    for _ in 0..30 {
        let start = std::time::Instant::now();
        for spot in &spots {
            let near = space.near(&world, spot, 1.4, What::layers(layer::SOLID));
            sum += near.slide(form, spot.turn, spot.at, Vec3::new(4.0, -2.0, 1.0), 1.0 / 60.0).velocity.x;
        }
        least = least.min(start.elapsed().as_secs_f64() * 1e6 / 500.0);
    }
    println!("sliding over simple ground: {least:.2} microseconds each ({sum:.0})");
    assert!(least < 15.0, "over its budget of 15 microseconds: {least:.2}");
}

#[test]
fn a_line_that_needs_only_near_ground_asks_for_no_other() {
    let (mut world, place) = world(Arc::new(Globe(500.0)), Spot::default());
    let space = world.refresh::<Space>();
    let from = Spot { at: DVec3::Y * 550.0, place, ..Spot::default() };
    let (down, all) = (Vec3::Y * -100.0, What::layers(layer::SOLID));
    let hit = space.ray(&world, &from, down, all.near_ground(60.0)).expect("the ground is 50 m away");
    assert!((hit.part - 0.5).abs() < 0.001, "it is as far away as before: {hit:?}");
    assert!(space.ray(&world, &from, down, all.near_ground(30.0)).is_none());
    assert!(space.is_clear(&world, &from, down, all.near_ground(30.0), &[]));
    assert!(!space.is_clear(&world, &from, down, all, &[]));
}
