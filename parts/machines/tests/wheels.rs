//! Cars that drive, brake, turn and stand still.

use das_entity::{Entity, World};
use das_forces::{Driven, Moving, glide, step};
use das_machines::{
    HOLLOW, Part, PartKind, Steering, WheelKind, blow, build, found, prepare, register, wheels_of,
};
use das_math::{DVec3, Quat, Vec3};
use das_physics::Collider;
use das_place::{Place, Spot, move_places};

const TICK: f32 = 1.0 / 60.0;
const FLOOR: u16 = 1;
const WHEEL: u16 = 2;
const FRONT: u16 = 3;
const G: f32 = 9.81;
/// Metres from the axle behind to the one in front.
const LONG: f32 = 3.0;

/// A place with flat ground, tipped by so many radians.
fn world(tipped: f32, wheel: WheelKind) -> (World, Entity, Entity) {
    let mut world = World::new();
    world.register::<Spot>();
    world.register::<Place>();
    das_physics::register(&mut world);
    das_forces::register(&mut world);
    register(&mut world);
    world.tick = 1;
    let floor = PartKind { number: FLOOR.into(), kilograms: 150.0, wide: 2, deep: 2, ..PartKind::default() };
    world.spawn(floor);
    let round = PartKind { kilograms: 30.0, form: HOLLOW, high: 2, deep: 2, ..PartKind::default() };
    world.spawn((PartKind { number: WHEEL.into(), ..round }, wheel));
    world.spawn((PartKind { number: FRONT.into(), ..round }, WheelKind { steers: 0.5, ..wheel }));
    let pull = Quat::around(Vec3::X, tipped).turn(Vec3::new(0.0, -G, 0.0));
    let land = world.spawn((Spot::default(), Place { gravity: pull, ..Place::default() }));
    let ground = Collider { size: Vec3::new(2000.0, 2.0, 2000.0), ..Collider::default() };
    let ground =
        world.spawn((Spot { at: DVec3::new(0.0, -1.0, 0.0), place: land, ..Spot::default() }, ground));
    (world, land, ground)
}

/// Four metres long, with a wheel at each corner. The front ones turn.
fn car(world: &mut World, land: Entity, at: DVec3) -> Entity {
    let spot = Spot { at, place: land, ..Spot::default() };
    let car = found(world, spot, Place::default(), 0.5, false);
    world.refresh_all();
    for z in 0..4 {
        for x in 0..2 {
            let part = Part { kind: FLOOR, x: x * 2, z: z * 2, anchor: x + z == 0, ..Part::default() };
            build(world, car, part).unwrap();
        }
    }
    for (kind, z) in [(FRONT, 0), (WHEEL, 6)] {
        for x in [-1, 4] {
            build(world, car, Part { kind, x, y: -1, z, ..Part::default() }).unwrap();
        }
    }
    world.insert(car, Driven::default());
    world.insert(car, Steering::default());
    car
}

fn run(world: &mut World, seconds: f32) {
    for _ in 0..(seconds / TICK).round() as u32 {
        world.tick += 1;
        prepare(world);
        world.refresh_all();
        blow(world, TICK);
        step(world, TICK);
        move_places(world, TICK);
    }
}

fn steer(world: &mut World, car: Entity, ahead: f32, right: f32, brake: f32) {
    let old = world.get_or_default::<Steering>(car);
    world.insert(car, Steering { ahead, right, brake, ..old });
}

fn spot(world: &World, car: Entity) -> Spot {
    *world.get::<Spot>(car).unwrap()
}

fn speed(world: &World, car: Entity) -> f32 {
    world.get::<Driven>(car).unwrap().velocity.length()
}

const START: DVec3 = DVec3::new(0.0, 1.0, 0.0);

#[test]
fn a_parked_car_stays_where_it_is_also_on_a_slope() {
    for degrees in [0.0_f32, 12.0, 25.0] {
        let (mut world, land, ground) = world(degrees.to_radians(), WheelKind::default());
        let car = car(&mut world, land, START);
        steer(&mut world, car, 0.0, 0.0, 1.0);
        run(&mut world, 4.0);
        let before = spot(&world, car);
        run(&mut world, 60.0);
        let after = spot(&world, car);
        println!("{degrees} degrees: {:.4} m in a minute", before.at.distance(after.at));
        assert!(before.at.distance(after.at) < 0.01);
        assert!(after.turn.up().dot(Vec3::Y) > 0.99);
        assert!(world.get::<Moving>(car).unwrap().is_asleep(), "what stands still should cost nothing");
        // It does not hang in the air when what it stands on goes.
        world.despawn(ground);
        run(&mut world, 1.0);
        assert!(spot(&world, car).at.distance(after.at) > 2.0);
    }
}

#[test]
fn a_car_gets_as_fast_as_its_motor_and_stops_as_soon_as_its_tyres() {
    let (mut world, land, _) = world(0.0, WheelKind::default());
    let car = car(&mut world, land, START);
    run(&mut world, 2.0);
    steer(&mut world, car, 1.0, 0.0, 0.0);
    run(&mut world, 1.0);
    // Four wheels with 4 kN each.
    let mass: f32 = 8.0 * 150.0 + 4.0 * 30.0;
    let (fast, force) = (speed(&world, car), 4.0 * 4000.0 / mass);
    println!("after a second {fast:.1} m/s, at most {:.1}", force.min(G));
    assert!(fast > force.min(G) * 0.75 && fast < force.min(G) * 1.02);
    run(&mut world, 9.0);
    let fast = speed(&world, car);
    let most = (2.0 * 160_000.0 * 10.0 / mass).sqrt();
    println!("after ten seconds {fast:.1} m/s, at most {most:.1}");
    assert!(fast > most * 0.7 && fast < most && -spot(&world, car).at.z > 100.0, "ahead is -Z");
    steer(&mut world, car, 0.0, 0.0, 1.0);
    let from = spot(&world, car).at;
    run(&mut world, 12.0);
    let (far, least) = (spot(&world, car).at.distance(from) as f32, fast * fast / (2.0 * G));
    println!("it stops after {far:.1} m, at least {least:.1}");
    assert!(speed(&world, car) < 0.05 && far > least * 0.95 && far < least * 1.35);
    // Backwards.
    let from = spot(&world, car).at;
    steer(&mut world, car, -1.0, 0.0, 0.0);
    run(&mut world, 2.0);
    assert!(spot(&world, car).at.z > from.z + 5.0);
}

#[test]
fn a_car_turns_around_the_point_that_its_wheels_say() {
    let (mut world, land, _) = world(0.0, WheelKind { power: 4000.0, ..WheelKind::default() });
    let car = car(&mut world, land, START);
    run(&mut world, 2.0);
    // Slowly, so that nothing slides.
    steer(&mut world, car, 0.12, 1.0, 0.0);
    run(&mut world, 4.0);
    let (fast, spin) = (speed(&world, car), world.get::<Place>(car).unwrap().spin);
    // The wheel in front on the inside is turned by half a radian, and the car balances in its middle.
    let from = LONG / das_math::tan(0.5) + 1.25;
    let (round, expected) = (fast / spin.length(), (from * from + LONG * LONG / 4.0).sqrt());
    println!("{fast:.1} m/s around {round:.2} m, from the angle of the wheels {expected:.2} m");
    assert!((round - expected).abs() < expected * 0.05);
    assert!(spin.y < 0.0, "to the right");
    // The one inside turns further than the one outside.
    let wheels = wheels_of(&world, car);
    let angle = |right: f32| {
        let one = wheels.iter().find(|w| w.kind.steers > 0.0 && (w.at.x > 1.0) == (right > 0.0)).unwrap();
        one.turn.forward().x
    };
    assert!(angle(1.0) > angle(-1.0) + 0.05 && angle(-1.0) > 0.2);
}

#[test]
fn a_fast_bend_slides_on_ice_and_not_on_a_road() {
    let bend = |grip: f32| {
        let (mut world, land, _) = world(0.0, WheelKind { grip: 1.0, ..WheelKind::default() });
        let car = car(&mut world, land, START);
        run(&mut world, 1.0);
        steer(&mut world, car, 1.0, 0.0, 0.0);
        run(&mut world, 3.0);
        let kinds: Vec<Entity> = world.view::<&WheelKind>().map(|(kind, _)| kind).collect();
        kinds.into_iter().for_each(|kind| world.get_mut::<WheelKind>(kind).unwrap().grip = grip);
        steer(&mut world, car, 0.0, 1.0, 0.0);
        run(&mut world, 2.0);
        assert!(spot(&world, car).turn.up().y > 0.9, "it fell over");
        spot(&world, car).at.x
    };
    let (ice, road) = (bend(0.08), bend(1.0));
    println!("two seconds into a bend it is {road:.1} m aside, and {ice:.1} m on ice");
    assert!(road > 8.0 && ice < 3.0 && ice > 0.0);
}

#[test]
fn wheels_carry_a_car_over_what_lies_there() {
    let (mut world, land, _) = world(0.0, WheelKind::default());
    let car = car(&mut world, land, START);
    for i in 0..6 {
        let at = DVec3::new(f64::from(i % 2) * 2.0, 0.0, -12.0 - 3.0 * f64::from(i));
        let bar = Collider { size: Vec3::new(2.0, 0.3, 0.4), ..Collider::default() };
        world.spawn((Spot { at, place: land, ..Spot::default() }, bar));
    }
    run(&mut world, 1.0);
    steer(&mut world, car, 0.3, 0.0, 0.0);
    let (mut most, mut low) = (0.0_f32, f64::INFINITY);
    for _ in 0..360 {
        run(&mut world, TICK);
        let spot = spot(&world, car);
        most = most.max(1.0 - spot.turn.up().y);
        low = low.min(spot.at.y);
    }
    println!("it came to {:.1}, tipped {most:.3}, lowest {low:.2}", spot(&world, car).at.z);
    assert!(spot(&world, car).at.z < -35.0 && most < 0.05 && low > 0.4);
}

#[test]
fn a_browser_guesses_a_drive() {
    let (mut world, land, _) = world(0.0, WheelKind::default());
    let car = car(&mut world, land, START);
    run(&mut world, 2.0);
    steer(&mut world, car, 0.8, 0.4, 0.0);
    run(&mut world, 1.0);
    let (mut browser, ..) = self::world(0.0, WheelKind::default());
    browser.load(&world.save()).unwrap();
    browser.remove::<Moving>(car);
    run(&mut world, 0.5);
    for _ in 0..30 {
        browser.tick += 1;
        prepare(&mut browser);
        browser.refresh_all();
        blow(&mut browser, TICK);
        glide(&mut browser, TICK);
        move_places(&mut browser, TICK);
    }
    let apart = spot(&world, car).at.distance(spot(&browser, car).at);
    println!("after half a second the guess is off by {apart:.4} m");
    assert!(apart < 0.02);
}

#[test]
fn nonsense_from_drivers_and_numbers_is_harmless() {
    let bad = [f32::NAN, f32::INFINITY, -1e30, 0.0];
    for (i, x) in bad.into_iter().enumerate() {
        let kind =
            WheelKind { radius: x, travel: x, firm: x, grip: x, power: x, steers: x, ..WheelKind::default() };
        let kind = if i == 3 { kind } else { WheelKind { radius: 0.5, travel: 0.3, ..kind } };
        let (mut world, land, _) = world(0.0, kind);
        let car = car(&mut world, land, START);
        world.insert(car, Steering { ahead: x, right: x, brake: x, turned: x, front: Vec3::new(x, x, x) });
        run(&mut world, 1.0);
        assert!(spot(&world, car).at.is_finite() && speed(&world, car).is_finite());
    }
}
