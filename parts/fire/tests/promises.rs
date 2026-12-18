//! Tests behind the promises in trust.toml.

use das_entity::{Entity, World};
use das_fire::{Blaze, Burns, Flame, Fuel, News, douse, flames, heat_at, ignite, run};
use das_math::{DVec3, Vec3};
use das_place::{Place, Spot};

const TICK: f32 = 1.0 / 60.0;

/// Grass on a flat field or a slope, from -200 to 200.
#[derive(Clone, Copy)]
struct Field {
    wind: Vec3,
    wet: f32,
    air: f32,
    /// Metres up for each metre along x.
    steep: f64,
}

const CALM: Field = Field { wind: Vec3::ZERO, wet: 0.0, air: 1.0, steep: 0.0 };

impl Burns for Field {
    fn fuel(&self, _: &World, _: Entity, at: DVec3) -> Option<Fuel> {
        let over = at.y - at.x * self.steep;
        let there = (0.0..1.0).contains(&over) && at.x.abs() < 200.0 && at.z.abs() < 200.0;
        there.then_some(Fuel { seconds: 16.0, catches: 7.5, hot: 1.0, kind: 3 })
    }

    fn wind(&self, _: &World, _: Entity, _: DVec3) -> Vec3 {
        self.wind
    }

    fn wet(&self, _: &World, _: Entity, _: DVec3) -> f32 {
        self.wet
    }

    fn air(&self, _: &World, _: Entity, _: DVec3) -> f32 {
        self.air
    }
}

fn world() -> (World, Entity) {
    let mut world = World::new();
    world.register::<Spot>();
    world.register::<Place>();
    das_fire::register(&mut world);
    world.tick = 100;
    let place = Place { gravity: Vec3::new(0.0, -9.81, 0.0), ..Place::default() };
    let place = world.spawn((Spot::default(), place));
    (world, place)
}

fn burn(world: &mut World, field: &Field, seconds: f32) -> Vec<News> {
    let mut all = Vec::new();
    for _ in 0..(seconds / TICK) as u32 {
        world.tick += 1;
        all.extend(run(world, field, TICK));
    }
    all
}

fn alive(world: &World, place: Entity) -> Vec<DVec3> {
    let all = flames(world, place, DVec3::ZERO, 500.0, f64::from(world.tick), TICK);
    all.into_iter().filter(|seen| seen.strong > 0.0).map(|seen| seen.at).collect()
}

/// How far it came in a minute to the left and to the right, in metres a second.
fn speeds(field: Field) -> (f64, f64) {
    let (mut world, place) = world();
    assert_eq!(ignite(&mut world, &field, place, DVec3::new(0.5, 0.5, 0.5), 0.4), 1);
    let lit = burn(&mut world, &field, 60.0);
    let lit = lit.iter().filter(|news| !news.over).map(|news| news.at.x);
    let (low, high) = lit.fold((0.5_f64, 0.5_f64), |(low, high), x| (low.min(x), high.max(x)));
    ((0.5 - low) / 60.0, (high - 0.5) / 60.0)
}

#[test]
fn fire_goes_with_the_wind_and_uphill() {
    let (left, right) = speeds(CALM);
    println!("calm: {left:.2} and {right:.2} m/s");
    assert!((0.05..0.25).contains(&left) && (left - right).abs() < 0.04, "{left} and {right}");
    let (back, ahead) = speeds(Field { wind: Vec3::new(8.0, 0.0, 0.0), ..CALM });
    println!("wind: {back:.2} against it, {ahead:.2} with it");
    assert!(ahead > left * 2.5 && ahead < 2.0, "{ahead}");
    assert!(back < left, "{back}");
    let (down, up) = speeds(Field { steep: 0.6, ..CALM });
    println!("slope: {down:.2} down, {up:.2} up");
    assert!(up > down * 1.4, "{up} up and {down} down");
}

#[test]
fn what_is_burnt_goes_out_and_is_forgotten() {
    let (mut world, place) = world();
    ignite(&mut world, &CALM, place, DVec3::new(0.5, 0.5, 0.5), 0.4);
    let news = burn(&mut world, &CALM, 40.0);
    let middle = DVec3::new(0.5, 0.5, 0.5);
    let over: Vec<_> = news.iter().filter(|news| news.over && news.at == middle).collect();
    assert_eq!(over.len(), 1, "the first cell went out once");
    let near = alive(&world, place).into_iter().filter(|at| at.distance(middle) < 2.0).count();
    assert_eq!(near, 0, "a ring with nothing in it");
    assert_eq!(ignite(&mut world, &CALM, place, middle, 0.4), 0, "there is nothing left");
    let count = alive(&world, place).len();
    assert!(count > 10);
    assert_eq!(douse(&mut world, place, DVec3::ZERO, 100.0, TICK), count);
    assert_eq!(alive(&world, place).len(), 0);
    burn(&mut world, &CALM, 320.0);
    assert_eq!(world.view::<&Blaze>().count(), 0, "nothing is left of it");
    assert_eq!(ignite(&mut world, &CALM, place, middle, 0.4), 1);
}

#[test]
fn rain_and_thin_air_put_it_out() {
    for (field, seconds) in [(Field { wet: 1.0, ..CALM }, 8.0), (Field { air: 0.1, ..CALM }, 1.0)] {
        let (mut world, place) = world();
        ignite(&mut world, &CALM, place, DVec3::new(0.5, 0.5, 0.5), 5.0);
        burn(&mut world, &CALM, 3.0);
        assert!(alive(&world, place).len() > 60);
        assert_eq!(ignite(&mut world, &field, place, DVec3::new(40.5, 0.5, 0.5), 5.0), 0);
        burn(&mut world, &field, seconds);
        assert_eq!(alive(&world, place).len(), 0);
    }
}

#[test]
fn heat_falls_with_distance() {
    let (mut world, place) = world();
    ignite(&mut world, &CALM, place, DVec3::new(0.5, 0.5, 0.5), 0.4);
    world.tick += 180;
    let heat = |far: f64| heat_at(&world, place, DVec3::new(0.5 + far, 0.5, 0.5), TICK);
    let (near, far) = (heat(1.0), heat(3.0));
    assert!((near / far - 9.0).abs() < 0.1, "{near} and {far}");
    assert!((2.0..4.0).contains(&near), "{near}");
    assert_eq!(heat(20.0), 0.0);
}

#[test]
fn a_copy_burns_in_the_same_way() {
    let field = Field { wind: Vec3::new(3.0, 0.0, 2.0), ..CALM };
    let (mut world, place) = world();
    // Across the corner of a block.
    ignite(&mut world, &field, place, DVec3::new(0.0, 0.5, 0.0), 2.0);
    burn(&mut world, &field, 7.0);
    let mut copy = world.clone();
    for i in 0..600 {
        burn(&mut world, &field, TICK * 1.5);
        burn(&mut copy, &field, TICK * 1.5);
        assert_eq!(world.fingerprint(), copy.fingerprint(), "after {i} ticks");
    }
}

#[test]
fn nonsense_starts_no_fire() {
    let (mut world, place) = world();
    assert_eq!(ignite(&mut world, &CALM, place, DVec3::new(f64::NAN, 0.0, 0.0), 1.0), 0);
    assert_eq!(ignite(&mut world, &CALM, place, DVec3::ZERO, f32::INFINITY), 0);
    assert_eq!(ignite(&mut world, &CALM, place, DVec3::new(0.5, 80.5, 0.5), 2.0), 0, "in the air");
    let blaze = world.spawn((Spot { place, ..Spot::default() }, Blaze {}));
    world.list_push(blaze, Flame { seconds: f32::NAN, hot: f32::NAN, x: 255, ..Flame::default() });
    let field = Field { wind: Vec3::new(f32::NAN, 0.0, 0.0), ..CALM };
    burn(&mut world, &field, 2.0);
}

#[test]
#[ignore = "measures time"]
fn budget_a_burning_field() {
    let (mut world, place) = world();
    let field = Field { wind: Vec3::new(4.0, 0.0, 0.0), ..CALM };
    ignite(&mut world, &field, place, DVec3::ZERO, 25.0);
    burn(&mut world, &field, 5.0);
    let count = alive(&world, place).len();
    let start = std::time::Instant::now();
    burn(&mut world, &field, 5.0);
    let each = start.elapsed().as_secs_f64() * 1000.0 / 300.0;
    println!("{count} flames, {each:.3} ms a tick");
    assert!(each < 1.0, "{each:.3} ms, over the budget of 1 ms");
}
