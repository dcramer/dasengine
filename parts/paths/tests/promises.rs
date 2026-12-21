//! Tests behind the promises in trust.toml.

use das_entity::{Entity, World};
use das_math::{DVec3, Quat, Random, Vec3};
use das_movement::{Legs, Walker, Wish, walk, walk_all};
use das_paths::{Floors, Goal, Traveller, Walkable, follow, go, make_way, plan};
use das_physics::{Collider, Solid};
use das_place::{Place, Spot};
use std::time::Instant;

const TICK: f32 = 1.0 / 60.0;
const WALKER: Traveller = Traveller { climbs: false };
const CLIMBER: Traveller = Traveller { climbs: true };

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
        das_movement::register(&mut world);
        das_paths::register(&mut world);
        world.tick = 1;
        let gravity = Vec3::new(0.0, -9.81, 0.0);
        let area = Walkable {
            low: Vec3::new(-20.0, -2.0, -20.0),
            high: Vec3::new(20.0, 12.0, 20.0),
            ..Walkable::default()
        };
        let room = world.spawn((
            Spot { at: DVec3::new(1e7, 0.0, 0.0), ..Spot::default() },
            Place { gravity, ..Place::default() },
            area,
        ));
        let mut house = Self { world, room };
        house.block([0.0, -0.5, 0.0], [40.0, 1.0, 40.0]);
        house
    }

    fn block(&mut self, at: [f32; 3], size: [f32; 3]) -> Entity {
        self.world.spawn((
            Spot { at: Vec3::from_array(at).wide(), place: self.room, ..Spot::default() },
            Collider { size: Vec3::from_array(size), ..Collider::default() },
        ))
    }

    /// Two rooms with a wall between them. The door is at x = 8. An upper floor at 3 m has stairs at x = -15.
    fn two_rooms() -> Self {
        let mut house = Self::new();
        house.block([-6.6, 2.0, 0.0], [26.8, 4.0, 0.3]);
        house.block([14.6, 2.0, 0.0], [10.8, 4.0, 0.3]);
        house.block([8.0, 3.0, 0.0], [2.4, 2.0, 0.3]);
        house.block([0.0, 2.9, -12.0], [20.0, 0.2, 10.0]);
        for i in 0..15 {
            let high = 0.2 * (i + 1) as f32;
            house.block([-16.5 + 0.45 * i as f32, high / 2.0, -15.0], [0.45, high, 2.0]);
        }
        house
    }

    fn way(&mut self, from: [f64; 3], to: [f64; 3], who: Traveller) -> Option<Vec<DVec3>> {
        let floors = self.world.refresh::<Floors>();
        let way = floors.find(self.room, DVec3::from_array(from), DVec3::from_array(to), 0.0, who)?;
        way.arrives.then_some(way.corners)
    }
}

fn length(from: [f64; 3], way: &[DVec3]) -> f64 {
    way.iter().fold((0.0, DVec3::from_array(from)), |(sum, at), next| (sum + at.distance(*next), *next)).0
}

#[test]
fn ways_go_through_doors_and_up_stairs() {
    let mut house = House::two_rooms();
    let way = house.way([-10.0, 0.0, 8.0], [-10.0, 0.0, -4.0], WALKER).unwrap();
    assert!(way.iter().any(|at| (at.x - 8.0).abs() < 1.2 && at.z.abs() < 2.5), "through the door: {way:?}");
    // Straight lines, not a staircase of cells: close to the shortest there is.
    let shortest = 2.0 * (17.0_f64 * 17.0 + 6.0 * 6.0).sqrt();
    let long = length([-10.0, 0.0, 8.0], &way);
    assert!(long < shortest * 1.08 && way.len() < 8, "{long} m instead of {shortest}, {way:?}");
    let up = house.way([-10.0, 0.0, -4.0], [5.0, 3.0, -12.0], WALKER).unwrap();
    assert!(up.last().unwrap().y > 2.9 && up.iter().any(|at| at.x < -11.0 && at.z < -13.0), "{up:?}");
    // Down again is shorter: it can drop from the edge.
    let down = house.way([5.0, 3.0, -12.0], [5.0, 0.0, -4.0], WALKER).unwrap();
    assert!(length([5.0, 3.0, -12.0], &down) < 12.0, "{down:?}");
    // Under the upper floor and on it are two places.
    assert!(house.way([0.0, 0.0, -12.0], [0.0, 3.0, -12.0], WALKER).unwrap().len() > 3);
}

#[test]
fn climbers_take_the_wall() {
    let mut house = House::two_rooms();
    let (from, to) = ([5.0, 0.0, -4.0], [5.0, 3.0, -9.0]);
    // The upper floor hangs in the air. Without a wall under its edge there is nothing to climb.
    assert!(length(from, &house.way(from, to, CLIMBER).unwrap()) > 30.0);
    house.block([5.0, 1.4, -7.2], [4.0, 2.8, 0.4]);
    let climbed = length(from, &house.way(from, to, CLIMBER).unwrap());
    let walked = length(from, &house.way(from, to, WALKER).unwrap());
    assert!(climbed < 9.0 && walked > 30.0, "{climbed} and {walked}");
}

#[test]
fn closing_a_door_changes_the_way() {
    let mut house = House::two_rooms();
    let (from, to) = ([-10.0, 0.0, 8.0], [-10.0, 0.0, -4.0]);
    assert!(house.way(from, to, WALKER).is_some());
    let door = house.block([8.0, 1.0, 0.0], [2.4, 2.0, 0.3]);
    assert_eq!(house.way(from, to, WALKER), None);
    house.world.get_mut::<Spot>(door).unwrap().at.y = 50.0;
    assert!(house.way(from, to, WALKER).is_some());
    house.world.get_mut::<Spot>(door).unwrap().at.y = 1.0;
    assert_eq!(house.way(from, to, WALKER), None);
    house.world.despawn(door);
    assert!(house.way(from, to, WALKER).is_some());
}

#[test]
fn the_map_does_not_depend_on_history() {
    let mut random = Random::new(4);
    let mut house = House::two_rooms();
    let mut boxes = Vec::new();
    for round in 0..40 {
        let mut part = || random.between(-18.0, 18.0);
        boxes.push(house.block([part(), 0.6, part()], [1.5, 1.2, 1.5]));
        if round % 3 == 0 {
            let index = random.below(boxes.len() as u32) as usize;
            house.world.despawn(boxes.swap_remove(index));
        }
        let old = house.world.refresh::<Floors>();
        if round % 8 == 7 {
            let new = house.world.clone().refresh::<Floors>();
            assert_eq!(old.count(house.room), new.count(house.room));
            for _ in 0..20 {
                let mut point = || {
                    DVec3::new(
                        f64::from(random.between(-18.0, 18.0)),
                        0.0,
                        f64::from(random.between(-18.0, 18.0)),
                    )
                };
                let (from, to) = (point(), point());
                assert_eq!(
                    old.find(house.room, from, to, 0.0, WALKER),
                    new.find(house.room, from, to, 0.0, WALKER)
                );
            }
        }
    }
}

#[test]
fn bots_arrive_where_they_are_sent() {
    let climber = Legs { height: 0.8, radius: 0.4, eyes: 0.5, clings: true, ..Legs::default() };
    for (legs, from, to) in [
        (Legs::default(), [-10.0, 0.1, 8.0], [-10.0, 0.0, -4.0]),
        (Legs::default(), [-10.0, 0.1, -4.0], [8.0, 3.0, -14.0]),
        (Legs::default(), [8.0, 3.1, -14.0], [15.0, 0.0, 15.0]),
        (climber, [5.0, 0.1, -4.0], [5.0, 3.0, -12.0]),
        (climber, [-10.0, 0.1, 5.0], [-10.0, 0.0, -5.0]),
    ] {
        let mut house = House::two_rooms();
        house.block([5.0, 1.4, -7.2], [4.0, 2.8, 0.4]);
        let spot = Spot { at: DVec3::from_array(from), place: house.room, ..Spot::default() };
        let who = house.world.spawn((spot, Walker::default(), legs));
        let mut ticks = 0;
        while !house.world.get::<Goal>(who).is_some_and(|goal| goal.reached) {
            house.world.tick += 1;
            house.world.refresh_all();
            go(&mut house.world, who, DVec3::from_array(to), 0.8);
            plan(&mut house.world);
            if let Some(wish) = follow(&mut house.world, who, TICK) {
                walk(&mut house.world, who, &wish, TICK);
            }
            ticks += 1;
            let at = house.world.get::<Spot>(who).unwrap().at;
            assert!(
                ticks < 1500,
                "from {from:?} to {to:?}: it is at {at:?}, {:?}",
                house.world.get::<Goal>(who)
            );
        }
        println!("{from:?} to {to:?}: {:.1} s", ticks as f32 * TICK);
    }
}

/// Those that cling took every wall they brushed, and hung under the ceiling above a door they should have gone through.
#[test]
fn a_climber_stays_on_the_floor_where_the_way_is_level() {
    let mut house = House::two_rooms();
    let legs = Legs { height: 0.8, radius: 0.4, eyes: 0.5, clings: true, ..Legs::default() };
    let spot = Spot { at: DVec3::new(-10.0, 0.1, 5.0), place: house.room, ..Spot::default() };
    let who = house.world.spawn((spot, Walker::default(), legs));
    let mut highest = 0.0f64;
    for _ in 0..1500 {
        house.world.tick += 1;
        house.world.refresh_all();
        go(&mut house.world, who, DVec3::new(-10.0, 0.0, -5.0), 0.8);
        plan(&mut house.world);
        if let Some(wish) = follow(&mut house.world, who, TICK) {
            assert!(!wish.climb, "it wants up a wall at {:?}", house.world.get::<Spot>(who).unwrap().at);
            walk(&mut house.world, who, &wish, TICK);
        }
        highest = highest.max(house.world.get::<Spot>(who).unwrap().at.y);
    }
    assert!(house.world.get::<Goal>(who).unwrap().reached && highest < 0.8, "{highest}");
}

#[test]
fn near_enough_counts_and_no_way_goes_as_close_as_it_can() {
    let mut house = House::two_rooms();
    // Something big in the middle of the first room. Its top can be stood on, but nobody gets up there.
    house.block([-10.0, 1.0, 8.0], [3.0, 2.0, 3.0]);
    let (from, middle) = (DVec3::new(0.0, 0.0, 8.0), DVec3::new(-10.0, 1.0, 8.0));
    let floors = house.world.refresh::<Floors>();
    let find = |near: f32| floors.find(house.room, from, middle, near, WALKER).unwrap();
    let way = find(2.6);
    let last = *way.corners.last().unwrap();
    assert!(way.arrives && last.distance(DVec3::new(-10.0, last.y, 8.0)) <= 2.6, "{way:?}");
    let way = find(0.5);
    let last = *way.corners.last().unwrap();
    assert!(!way.arrives && last.distance(DVec3::new(-10.0, last.y, 8.0)) < 2.8, "{way:?}");
    // Someone who goes there stops next to it.
    let spot = Spot { at: from, place: house.room, ..Spot::default() };
    let who = house.world.spawn((spot, Walker::default(), Legs::default()));
    for _ in 0..600 {
        house.world.tick += 1;
        house.world.refresh_all();
        go(&mut house.world, who, middle, 0.5);
        plan(&mut house.world);
        if let Some(wish) = follow(&mut house.world, who, TICK) {
            walk(&mut house.world, who, &wish, TICK);
        }
    }
    let goal = *house.world.get::<Goal>(who).unwrap();
    let at = house.world.get::<Spot>(who).unwrap().at;
    assert!(goal.cut_off && !goal.reached && at.distance(middle) < 3.2, "{at:?}, {goal:?}");
}

/// Many hunters after one runner, all from the same moment on. Returns how many ticks each waited for a way, how close the
/// hunters came, and the longest time that finding ways took in one tick, in milliseconds.
fn hunt(hunters: u32, plans: bool) -> (Vec<u32>, usize, f64) {
    let mut house = House::two_rooms();
    let mut random = Random::new(6);
    let someone = |house: &mut House, x: f64, z: f64| {
        let spot = Spot { at: DVec3::new(x, 0.1, z), place: house.room, ..Spot::default() };
        house.world.spawn((spot, Walker::default(), Legs::default()))
    };
    let runner = someone(&mut house, 8.0, 6.0);
    let hunters: Vec<Entity> = (0..hunters)
        .map(|_| {
            let (x, z) = (random.between(-18.0, 18.0), random.between(-16.0, -3.0));
            someone(&mut house, f64::from(x), f64::from(z))
        })
        .collect();
    let (mut waited, mut slowest) = (vec![0; hunters.len()], 0.0_f64);
    house.world.refresh_all();
    for tick in 0..900 {
        house.world.tick += 1;
        house.world.refresh_all();
        // It runs in a circle through the room behind the door.
        let angle = tick as f32 / 60.0;
        let at = DVec3::new(
            f64::from(das_math::cos(angle)) * 7.0,
            0.0,
            9.0 + f64::from(das_math::sin(angle)) * 6.0,
        );
        house.world.get_mut::<Spot>(runner).unwrap().at = at;
        hunters.iter().for_each(|who| go(&mut house.world, *who, at, 1.5));
        if plans {
            let start = Instant::now();
            plan(&mut house.world);
            slowest = slowest.max(start.elapsed().as_secs_f64() * 1e3);
        }
        for (who, waited) in hunters.iter().zip(&mut waited) {
            match follow(&mut house.world, *who, TICK) {
                Some(wish) => walk(&mut house.world, *who, &wish, TICK),
                None if house.world.get::<Goal>(*who).is_some_and(|goal| goal.reached) => {}
                None => *waited += 1,
            }
        }
    }
    let spot = |who: Entity| house.world.get::<Spot>(who).unwrap().at;
    let close = hunters.iter().filter(|who| spot(**who).distance(spot(runner)) < 9.0).count();
    (waited, close, slowest)
}

#[test]
fn a_crowd_that_hunts_someone_does_not_stand_still() {
    let (waited, close, _) = hunt(150, true);
    let most = *waited.iter().max().unwrap();
    println!("the last one waited {most} ticks for a way, and {close} of 150 are close");
    // 24 in each tick, and nobody stops because the runner has moved on.
    assert!((5..=12).contains(&most), "the last one waited for {most} ticks");
    assert!(close > 140, "only {close} are close");
    // A game that forgets to call `plan` still gets there.
    let (waited, close, _) = hunt(5, false);
    assert!(waited.iter().all(|ticks| *ticks < 40) && close == 5, "{waited:?}");
}

#[test]
fn nonsense_places_have_no_way() {
    let mut house = House::two_rooms();
    let far = [1e9, -1e9, 1e9];
    // The nearest point it knows is as good an answer as any. It must only be quick, and end.
    drop(house.way(far, far, WALKER));
    drop(house.way([f64::NAN; 3], [f64::INFINITY; 3], WALKER));
    let floors = house.world.refresh::<Floors>();
    assert_eq!(floors.find(Entity::NONE, DVec3::ZERO, DVec3::ZERO, 0.0, WALKER), None);
    // Walled in on all sides.
    for (x, z) in [(1.5, 0.0), (-1.5, 0.0), (0.0, 1.5), (0.0, -1.5)] {
        house.block(
            [10.0 + x, 2.0, 10.0 + z],
            [if x == 0.0 { 3.4 } else { 0.4 }, 4.0, if z == 0.0 { 3.4 } else { 0.4 }],
        );
    }
    assert_eq!(house.way([10.0, 0.0, 10.0], [0.0, 0.0, 10.0], WALKER), None);
}

#[test]
#[ignore = "budget: run in release by cargo xtask check"]
fn budget_ways_and_updates() {
    let mut random = Random::new(5);
    let mut house = House::new();
    *house.world.get_mut::<Walkable>(house.room).unwrap() = Walkable {
        low: Vec3::new(-50.0, -2.0, -50.0),
        high: Vec3::new(50.0, 12.0, 50.0),
        ..Walkable::default()
    };
    house.block([0.0, -0.4, 0.0], [100.0, 0.8, 100.0]);
    for _ in 0..500 {
        let mut part = || random.between(-48.0, 48.0);
        let at = [part(), 1.5, part()];
        let long = random.between(2.0, 9.0);
        let size = if random.chance(0.5) { [long, 3.0, 0.3] } else { [0.3, 3.0, long] };
        house.block(at, size);
    }
    let start = Instant::now();
    house.world.refresh::<Floors>();
    println!("the whole map: {:.1} ms", start.elapsed().as_secs_f64() * 1e3);
    let (mut update, mut still, mut find) = (f64::MAX, f64::MAX, 0.0_f64);
    let ms = |start: Instant| start.elapsed().as_secs_f64() * 1e3;
    for _ in 0..20 {
        let wall =
            house.block([random.between(-40.0, 40.0), 1.5, random.between(-40.0, 40.0)], [4.0, 3.0, 0.3]);
        let start = Instant::now();
        house.world.refresh::<Floors>();
        update = update.min(ms(start));
        let start = Instant::now();
        house.world.refresh::<Floors>();
        still = still.min(ms(start));
        house.world.despawn(wall);
    }
    let floors = house.world.refresh::<Floors>();
    for _ in 0..200 {
        let mut point = || {
            DVec3::new(f64::from(random.between(-48.0, 48.0)), 0.0, f64::from(random.between(-48.0, 48.0)))
        };
        let (from, to) = (point(), point());
        let start = Instant::now();
        std::hint::black_box(floors.find(house.room, from, to, 0.6, WALKER));
        find += ms(start) / 200.0;
    }
    println!("a new wall: {update:.2} ms, nothing new: {still:.3} ms, one way: {find:.2} ms");
    let _ = Quat::NONE;
    assert!(
        update < 4.0 && still < 0.1 && find < 1.5,
        "over budget: {update:.2} of 4, {still:.3} of 0.1, {find:.2} of 1.5"
    );
    let (_, _, slowest) = hunt(500, true);
    println!("500 hunters: at most {slowest:.2} ms in one tick to find ways");
    assert!(
        slowest < 3.0,
        "finding ways for a crowd is over its budget of 3 ms in the worst tick: {slowest:.2}"
    );
}

/// The parts of a ship are in a list on the ship itself.
#[test]
fn ways_go_through_a_ship_that_is_built_and_broken() {
    let mut house = House::new();
    let area =
        Walkable { low: Vec3::new(-6.0, -1.0, -3.0), high: Vec3::new(6.0, 4.0, 3.0), ..Walkable::default() };
    let ship = house.world.spawn((
        Spot { at: DVec3::new(0.0, 500.0, 0.0), ..Spot::default() },
        Place { gravity: Vec3::new(0.0, -9.81, 0.0), ..Place::default() },
        area,
    ));
    let part = |at: [f32; 3], size: [f32; 3]| Solid {
        middle: Vec3::from_array(at),
        size: Vec3::from_array(size),
        ..Solid::default()
    };
    let deck = part([0.0, -0.25, 0.0], [12.0, 0.5, 6.0]);
    let wall = |z: f32| part([0.0, 1.25, z], [0.5, 2.5, 2.0]);
    let find = |house: &mut House, parts: &[Solid]| {
        house.world.list_set(ship, parts);
        house.world.refresh::<das_physics::Space>();
        let floors = house.world.refresh::<Floors>();
        let (from, to) = (DVec3::new(-4.0, 0.0, -2.0), DVec3::new(4.0, 0.0, -2.0));
        floors
            .find(ship, from, to, 0.0, WALKER)
            .map(|way| (way.arrives, length([-4.0, 0.0, -2.0], &way.corners)))
    };
    let open = find(&mut house, &[deck]).unwrap();
    assert!(open.0 && open.1 < 8.5, "{open:?}");
    let around = find(&mut house, &[deck, wall(-2.0), wall(0.0)]).unwrap();
    assert!(around.0 && around.1 > 9.0, "{around:?}");
    assert!(!find(&mut house, &[deck, wall(-2.0), wall(0.0), wall(2.0)]).unwrap().0);
    let broken = find(&mut house, &[wall(0.0), deck, wall(2.0)]).unwrap();
    assert!(broken.0 && broken.1 < 9.0, "{broken:?}");
}

/// 40 people go each way across a room. Nobody walks through anybody, and everyone gets there.
#[test]
fn two_crowds_pass_through_each_other_without_a_bump() {
    let mut house = House::new();
    let mut random = Random::new(8);
    let mut people = Vec::new();
    for i in 0..80 {
        let side = if i % 2 == 0 { -1.0 } else { 1.0 };
        let (row, column) = (i / 2 / 8, i / 2 % 8);
        let x = side * (7.0 + f64::from(row) * 1.6) + f64::from(random.between(-0.2, 0.2));
        let z = f64::from(column) * 2.0 - 7.0 + f64::from(random.between(-0.2, 0.2));
        let spot = Spot { at: DVec3::new(x, 0.0, z), place: house.room, ..Spot::default() };
        let legs = Legs { walk: random.between(1.2, 1.7), ..Legs::default() };
        let who = house.world.spawn((spot, Walker::default(), legs));
        // Those in front go the furthest, or they would stand in the way of the others.
        let to = DVec3::new(-side * (7.0 + f64::from(4 - row) * 1.6), 0.0, z);
        go(&mut house.world, who, to, 0.5);
        people.push(who);
    }
    let (mut bumps, mut there) = (0, 0);
    for tick in 0..60 * 60 {
        house.world.tick += 1;
        house.world.refresh_all();
        plan(&mut house.world);
        let mut wishes = Vec::new();
        for who in &people {
            let wish = follow(&mut house.world, *who, TICK).unwrap_or_default();
            wishes.push((*who, Wish { run: false, jump: false, ..wish }));
        }
        make_way(&house.world, &mut wishes);
        walk_all(&mut house.world, &wishes, TICK);
        let at: Vec<DVec3> = people.iter().map(|who| house.world.get::<Spot>(*who).unwrap().at).collect();
        let pairs = (0..at.len()).flat_map(|a| (a + 1..at.len()).map(move |b| (a, b)));
        bumps += pairs.filter(|(a, b)| at[*a].distance(at[*b]) < 0.5).count();
        there = people.iter().filter(|who| house.world.get::<Goal>(**who).unwrap().reached).count();
        if there == people.len() {
            println!("all there after {:.1} s", tick as f32 * TICK);
            break;
        }
    }
    println!("{there} of 80 are there. For {:.2} s two were in one place, all together", bumps as f32 * TICK);
    assert!(there == 80 && (bumps as f32) * TICK < 2.0);
}

#[test]
fn whoever_is_caught_steps_away_and_goes_on() {
    let mut house = House::new();
    // A door that never opens stands across the way. The map believes that doors open.
    let door = house.block([4.0, 1.0, 0.0], [0.4, 2.0, 5.0]);
    house.world.get_mut::<Collider>(door).unwrap().layers =
        das_physics::layer::SOLID | das_physics::layer::DOOR;
    let spot = Spot { at: DVec3::new(0.0, 0.0, 0.0), place: house.room, ..Spot::default() };
    let who = house.world.spawn((spot, Legs::default(), Walker::default()));
    let goal = DVec3::new(9.0, 0.0, 0.0);
    let mut came = None;
    for tick in 0..60 * 60 {
        house.world.tick += 1;
        house.world.refresh_all();
        go(&mut house.world, who, goal, 0.8);
        plan(&mut house.world);
        let wish = follow(&mut house.world, who, TICK).unwrap_or_default();
        walk(&mut house.world, who, &wish, TICK);
        if house.world.get::<Spot>(who).unwrap().at.distance(goal) < 1.5 {
            came = Some(tick / 60);
            break;
        }
    }
    println!("came after {came:?} s, at {:?}", house.world.get::<Spot>(who).unwrap().at);
    assert!(came.is_some());
}
