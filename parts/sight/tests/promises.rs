//! Tests behind the promises in trust.toml.

use das_entity::{Entity, World};
use das_math::{DVec3, Quat, Random, Vec3};
use das_physics::{Collider, Space, What, form, layer};
use das_place::{Place, Spot};
use das_sight::{Sight, Thing, eye_of, forget, has_seen, knows, look};
use std::time::Instant;

struct House {
    world: World,
    room: Entity,
}

impl House {
    fn new() -> Self {
        let mut world = World::new();
        world.register::<Spot>();
        world.register::<Place>();
        das_physics::register(&mut world);
        das_sight::register(&mut world);
        world.tick = 1;
        let gravity = Vec3::new(0.0, -9.81, 0.0);
        // Far out and turned, because neither may make a difference.
        let spot =
            Spot { at: DVec3::new(1e7, 0.0, 0.0), turn: Quat::around(Vec3::X, 1.0), ..Spot::default() };
        let room = world.spawn((spot, Place { gravity, ..Place::default() }));
        Self { world, room }
    }

    fn wall(&mut self, at: [f32; 3], size: [f32; 3]) -> Entity {
        self.world.spawn((
            Spot { at: Vec3::from_array(at).wide(), place: self.room, ..Spot::default() },
            Collider { size: Vec3::from_array(size), ..Collider::default() },
        ))
    }

    fn someone(&mut self, x: f32, z: f32) -> Entity {
        let size = Vec3::new(0.7, 1.8, 0.7);
        let body =
            Collider { size, middle: Vec3::new(0.0, 0.9, 0.0), form: form::CAPSULE, layers: layer::BODY };
        let at = DVec3::new(f64::from(x), 0.0, f64::from(z));
        self.world.spawn((Spot { at, place: self.room, ..Spot::default() }, body))
    }

    fn thing(&self, who: Entity, side: u32) -> Thing {
        let eye = eye_of(&self.world.get_or_default::<Spot>(who), 1.6);
        Thing { who, side, eye, wide: 0.35, sees: true }
    }

    fn step(&mut self, sides: &[(Entity, u32)], sight: &Sight) {
        self.world.tick += 1;
        self.world.refresh_all();
        let things: Vec<Thing> = sides.iter().map(|(who, side)| self.thing(*who, *side)).collect();
        look(&mut self.world, &things, sight);
    }

    fn put(&mut self, who: Entity, x: f32, z: f32) {
        self.world.get_mut::<Spot>(who).unwrap().at = DVec3::new(f64::from(x), 0.0, f64::from(z));
    }
}

/// Rooms of 8 by 8 metres. `doors` is the part of the walls that have a door in the middle.
fn building(rooms: i32, doors: f32, random: &mut Random) -> House {
    let mut house = House::new();
    let half = rooms as f32 * 4.0;
    for i in 0..=rooms {
        for j in 0..rooms {
            let (line, along) = (i as f32 * 8.0 - half, j as f32 * 8.0 - half);
            for across in [false, true] {
                let door = i > 0 && i < rooms && random.chance(doors);
                let parts: &[(f32, f32)] = if door { &[(1.6, 3.2), (6.4, 3.2)] } else { &[(4.0, 8.0)] };
                for (middle, long) in parts {
                    if across {
                        house.wall([along + middle, 1.5, line], [*long, 3.0, 0.2]);
                    } else {
                        house.wall([line, 1.5, along + middle], [0.2, 3.0, *long]);
                    }
                }
            }
        }
    }
    house
}

#[test]
fn walls_hide_and_doors_show() {
    let mut house = House::new();
    house.wall([-6.0, 1.5, 0.0], [10.0, 3.0, 0.2]);
    house.wall([6.0, 1.5, 0.0], [10.0, 3.0, 0.2]);
    let (seeker, hidden) = (house.someone(-6.0, 10.0), house.someone(-6.0, -10.0));
    let sides = [(seeker, 1), (hidden, 2)];
    let sight = Sight::default();
    for _ in 0..30 {
        house.step(&sides, &sight);
        assert!(!knows(&house.world, 1, hidden) && !knows(&house.world, 2, seeker), "through a wall");
        assert!(knows(&house.world, 2, hidden) || !has_seen(&house.world, 2, hidden));
    }
    // Both in line with the door.
    house.put(seeker, 0.0, 10.0);
    house.put(hidden, 0.0, -10.0);
    (0..sight.every).for_each(|_| house.step(&sides, &sight));
    assert!(knows(&house.world, 1, hidden) && knows(&house.world, 2, seeker), "not even through a door");
    assert!(!knows(&house.world, 3, hidden), "a third side has not seen it");
    // Too far away.
    house.put(hidden, 0.0, -51.0);
    (0..sight.kept + 10).for_each(|_| house.step(&sides, &sight));
    assert!(!knows(&house.world, 1, hidden), "61 m is too far");
    // Close enough to be heard through the wall.
    house.put(seeker, -6.0, 2.0);
    house.put(hidden, -6.0, -2.0);
    (0..sight.every).for_each(|_| house.step(&sides, &sight));
    assert!(knows(&house.world, 1, hidden), "steps right behind the wall");
}

#[test]
fn nobody_flickers_and_nobody_stays_known() {
    let mut house = House::new();
    house.wall([-5.0, 1.5, 0.0], [10.0, 3.0, 0.2]);
    let (seeker, hidden) = (house.someone(-5.0, 12.0), house.someone(-5.0, -8.0));
    let sides = [(seeker, 1), (hidden, 2)];
    let sight = Sight::default();
    (0..10).for_each(|_| house.step(&sides, &sight));
    assert!(!knows(&house.world, 1, hidden));
    // It comes out from behind the wall at 5 m a second. It is known before all of it can be seen.
    let mut known_at = None;
    for tick in 0..120 {
        let x = -5.0 + tick as f32 / 12.0;
        house.put(hidden, x, -8.0);
        house.step(&sides, &sight);
        if knows(&house.world, 1, hidden) {
            known_at = known_at.or(Some(x));
        } else {
            assert!(known_at.is_none(), "it was known and is not at {x}");
        }
    }
    let known_at = known_at.expect("it stands in the open");
    println!("known at x = {known_at}, and the line of sight past the corner is at x = 3.3");
    assert!((1.0..3.4).contains(&known_at), "known at {known_at}");
    // Back behind the wall. Known for a moment more, and then not.
    house.put(hidden, -5.0, -8.0);
    let mut last = 0;
    for tick in 1..=200 {
        house.step(&sides, &sight);
        if knows(&house.world, 1, hidden) {
            assert_eq!(last, tick - 1, "it flickers");
            last = tick;
        }
    }
    assert!((sight.kept - sight.every..=sight.kept).contains(&last), "known for {last} ticks more");
    // A new life begins as a stranger.
    house.put(hidden, 4.0, -8.0);
    (0..sight.every).for_each(|_| house.step(&sides, &sight));
    assert!(knows(&house.world, 1, hidden));
    forget(&mut house.world, hidden);
    assert!(!knows(&house.world, 1, hidden));
}

#[test]
fn what_is_seen_is_what_a_slow_search_finds() {
    let mut random = Random::new(12);
    let mut house = building(7, 0.5, &mut random);
    let mut sides = Vec::new();
    for i in 0..90 {
        let (x, z) = (random.between(-27.5, 27.5), random.between(-27.5, 27.5));
        sides.push((house.someone(x, z), 1 + i % 3));
    }
    let sight = Sight { far: 14.0, ..Sight::default() };
    (0..sight.every + 1).for_each(|_| house.step(&sides, &sight));
    let space = house.world.derived::<Space>();
    let world = &house.world;
    let (mut known, mut hidden) = (0, 0);
    for (who, side) in &sides {
        let me = house.thing(*who, *side).eye;
        for seekers in (1..=3).filter(|seekers| seekers != side) {
            // With the nearest hit of each ray, and without any order or memory.
            let seen = sides.iter().filter(|(_, side)| *side == seekers).any(|(eye, _)| {
                let from = house.thing(*eye, seekers).eye;
                let way = (me.at - from.at).narrow();
                let side = way.cross(Vec3::Y).direction_or(Vec3::X) * 1.25;
                way.length() < 5.0
                    || way.length() <= 14.0
                        && [Vec3::ZERO, side, -side].into_iter().any(|off| {
                            space.ray(world, &from, way + off, What::layers(layer::SOLID)).is_none()
                        })
            });
            assert_eq!(has_seen(world, seekers, *who), seen, "{who} of side {side}, looked for by {seekers}");
            *(if seen { &mut known } else { &mut hidden }) += 1;
        }
    }
    println!("{known} known and {hidden} hidden");
    assert!(known > 40 && hidden > 40);
}

/// Everyone walks about in a building.
fn crowd(each_side: u32, doors: f32, seed: u64) -> (House, Vec<(Entity, u32)>, Vec<Vec3>) {
    let mut random = Random::new(seed);
    let mut house = building(12, doors, &mut random);
    let (mut sides, mut ways) = (Vec::new(), Vec::new());
    for i in 0..each_side * 2 {
        let side = 1 + i % 2;
        // Two halves, which meet in the middle.
        let (x, z) = (random.between(-47.0, 8.0), random.between(-47.0, 47.0));
        sides.push((house.someone(if side == 1 { x } else { -x }, z), side));
        ways.push(Vec3::new(random.between(-1.0, 1.0), 0.0, random.between(-1.0, 1.0)) * 0.08);
    }
    (house, sides, ways)
}

fn walk(house: &mut House, sides: &[(Entity, u32)], ways: &mut [Vec3]) {
    for ((who, _), way) in sides.iter().zip(ways) {
        let mut spot = house.world.get_mut::<Spot>(*who).unwrap();
        let next = spot.at + way.wide();
        if next.x.abs() > 47.5 || next.z.abs() > 47.5 {
            *way = -*way;
        } else {
            spot.at = next;
        }
    }
}

#[test]
fn everyone_sees_the_same_every_time() {
    let run = |turned: bool| {
        let (mut house, mut sides, mut ways) = crowd(60, 0.8, 4);
        let walkers = sides.clone();
        for _ in 0..90 {
            walk(&mut house, &walkers, &mut ways);
            // The order in which a game lists them is an accident.
            if turned {
                sides.reverse();
            }
            house.step(&sides, &Sight::default());
        }
        house.world.fingerprint()
    };
    assert_eq!(run(false), run(true));
}

#[test]
fn strange_things_are_no_problem() {
    let mut house = House::new();
    let (a, b, gone) = (house.someone(0.0, 0.0), house.someone(3.0, 0.0), house.someone(5.0, 0.0));
    let mut things = vec![house.thing(a, 1), house.thing(b, 2), house.thing(b, 2), house.thing(gone, 2)];
    things.push(Thing { side: 9, ..house.thing(a, 1) });
    things.push(Thing { side: 0, ..house.thing(b, 1) });
    let nowhere = Spot { at: DVec3::new(f64::NAN, 1e300, 0.0), place: gone, ..Spot::default() };
    things.push(Thing { eye: nowhere, ..house.thing(b, 2) });
    house.world.despawn(gone);
    for sight in [Sight::default(), Sight { every: 0, kept: 0, far: f32::NAN, ..Sight::default() }] {
        for _ in 0..10 {
            house.world.tick += 1;
            house.world.refresh_all();
            look(&mut house.world, &things, &sight);
        }
    }
    look(&mut house.world, &[], &Sight::default());
}

#[test]
#[ignore = "budget: run in release by cargo xtask check"]
fn budget_250_against_250() {
    // Most of them in sight of each other, and most of them hidden.
    for doors in [0.8, 0.3] {
        let (mut house, sides, mut ways) = crowd(250, doors, 9);
        let mut times = Vec::new();
        for tick in 0..400 {
            walk(&mut house, &sides, &mut ways);
            house.world.tick += 1;
            house.world.refresh_all();
            let things: Vec<Thing> = sides.iter().map(|(who, side)| house.thing(*who, *side)).collect();
            let start = Instant::now();
            look(&mut house.world, &things, &Sight::default());
            if tick >= 60 {
                times.push(start.elapsed().as_secs_f64() * 1e3);
            }
        }
        times.sort_by(f64::total_cmp);
        let known = sides.iter().filter(|(who, side)| has_seen(&house.world, 3 - side, *who)).count();
        let (typical, slow) = (times[times.len() / 2], times[times.len() * 99 / 100]);
        println!(
            "250 against 250, {known} known: {typical:.2} ms typical, {slow:.2} ms for the slowest 1 in 100"
        );
        assert!(typical < 2.0, "over the budget of 2 ms: {typical:.2}");
    }
}
