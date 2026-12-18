use das_entity::{Entity, World};
use das_ground::{Lands, Recipe, dig, prepare};
use das_math::{DVec3, Quat, Random, Vec3, cos, sin};
use das_movement::{Legs, Walker, walk_all};
use das_paths::{Asks, Goal, follow, go};
use das_physics::{Collider, Ground, layer, water_over};
use das_place::{Place, Spot};
use das_treks::{find, plan};

const TICK: f32 = 1.0 / 60.0;

/// Hills, steep mountains, lakes, rocks and a wood.
const GLOBE: &str = "
radius 700
seed 9
sea 2
bend scale 380 height 40
hills scale 190 height 26 rough 0.45
mountains scale 300 height 90 share 0.4 parts 600
terraces height 9 share 0.35 parts 400
matter 1
matter 2 slope 0 34 below -5 1.5
grow 1 on 2 every 7 share 0.5 parts 90 slope 32 size 0.7 1.4 trunk 0.4 tall 12
";
const PLAIN: &str = "wide 1500\nseed 4\nhills scale 120 height 6\nmatter 1";

struct Scene {
    world: World,
    land: Entity,
}

impl Scene {
    fn new(recipe: &str) -> Self {
        let mut world = World::new();
        das_physics::register(&mut world);
        das_movement::register(&mut world);
        das_paths::register(&mut world);
        das_ground::register(&mut world);
        das_treks::register(&mut world);
        world.tick = 1;
        let recipe = Recipe::read(recipe).unwrap_or_else(|problem| panic!("{problem}"));
        let radius = recipe.land.radius;
        let (pull, down) = if radius > 0.0 { (9.8, 0.0) } else { (0.0, -9.8) };
        let gravity = Vec3::new(0.0, down, 0.0);
        let land = world
            .spawn((Spot::default(), Place { pull, radius: radius.max(1.0), gravity, ..Place::default() }));
        recipe.put(&mut world, land);
        let mut scene = Self { world, land };
        scene.ready();
        scene
    }

    fn ready(&mut self) {
        self.world.tick += 1;
        prepare(&mut self.world);
        self.world.refresh_all();
    }

    fn on(&self, at: DVec3) -> DVec3 {
        self.world.derived_before::<Lands>().unwrap().of(self.land).unwrap().open_surface(at)
    }

    fn up(&self, at: DVec3) -> Vec3 {
        self.world.derived_before::<Lands>().unwrap().of(self.land).unwrap().field().grid.up(at)
    }

    fn walker(&mut self, at: DVec3) -> Entity {
        let up = self.up(at);
        let at = self.on(at) + (up * 0.1).wide();
        let turn = Quat::between(Vec3::Y, up);
        self.world.spawn((
            Spot { at, turn, place: self.land },
            Walker::default(),
            Legs::default(),
            Collider { layers: layer::BODY, ..Collider::default() },
        ))
    }

    fn step(&mut self, all: &[Entity]) {
        self.ready();
        plan(&mut self.world);
        let mut wishes = Vec::new();
        for who in all {
            wishes.push((*who, follow(&mut self.world, *who, TICK).unwrap_or_default()));
        }
        walk_all(&mut self.world, &wishes, TICK);
        self.world.forget_mail();
    }

    fn at(&self, who: Entity) -> DVec3 {
        self.world.get::<Spot>(who).unwrap().at
    }

    fn way(&self, from: DVec3, to: DVec3) -> das_paths::Way {
        let legs = Legs::default();
        find(&self.world, &Asks { place: self.land, from, to, near: 1.0, legs: &legs, old: &[], put_off: 0 })
            .unwrap()
    }

    /// Somewhere dry and not too steep, where nothing grows.
    fn somewhere(&self, random: &mut Random, near: Option<(DVec3, f32)>) -> DVec3 {
        for _ in 0..2000 {
            let mut part = || random.between(-1.0, 1.0);
            let way = Vec3::new(part(), part(), part()).direction_or(Vec3::Y);
            let at = near.map_or((way * 700.0).wide(), |(at, far)| at + (way * far).wide());
            let on = self.on(at);
            let up = self.up(on);
            let lands = self.world.derived_before::<Lands>().unwrap();
            let shell = lands.of(self.land).unwrap();
            let (far, normal) = shell.distance(on + (up * 0.9).wide());
            if far > 0.7
                && normal.dot(up) > 0.85
                && water_over(&self.world, self.land, on).unwrap_or(0.0) <= 0.0
            {
                return on;
            }
        }
        panic!("this land has no dry place");
    }
}

fn length(from: DVec3, way: &[DVec3]) -> f64 {
    way.iter().fold((0.0, from), |(sum, at), next| (sum + at.distance(*next), *next)).0
}

#[test]
fn people_walk_across_a_wild_planet() {
    let mut scene = Scene::new(GLOBE);
    let mut random = Random::new(5);
    let mut all = Vec::new();
    for i in 0..24 {
        let from = scene.somewhere(&mut random, None);
        let to = scene.somewhere(&mut random, Some((from, 60.0 + 14.0 * i as f32)));
        let way = scene.way(from, to);
        let who = scene.walker(from);
        go(&mut scene.world, who, to, 1.5);
        all.push((who, from, to, way.arrives));
    }
    let people: Vec<Entity> = all.iter().map(|one| one.0).collect();
    for _ in 0..60 * 240 {
        scene.step(&people);
        if people.iter().all(|who| scene.world.get::<Goal>(*who).unwrap().reached) {
            break;
        }
    }
    let mut lost = 0;
    for (who, from, to, arrives) in &all {
        let left = scene.at(*who).distance(*to);
        if left > 3.0 {
            println!(
                "{who}: {left:.0} m left of {:.0}, a way was {arrives}, {:?}",
                from.distance(*to),
                scene.world.get::<Goal>(*who)
            );
            lost += u32::from(*arrives);
        }
    }
    println!("{} of {} said there is a way", all.iter().filter(|one| one.3).count(), all.len());
    assert!(all.iter().filter(|one| one.3).count() >= 20);
    assert_eq!(lost, 0, "people who had a way did not arrive");
}

#[test]
fn a_way_goes_around_a_pit_and_a_wall() {
    let mut scene = Scene::new(PLAIN);
    let (from, to) = (scene.on(DVec3::new(0.0, 0.0, 0.0)), scene.on(DVec3::new(26.0, 0.0, 0.0)));
    let straight = length(from, &scene.way(from, to).corners);
    assert!(straight < 27.5, "{straight}");
    for z in -2..=2 {
        let at = scene.on(DVec3::new(13.0, 0.0, f64::from(z) * 4.0));
        dig(&mut scene.world, scene.land, at, 4.5).unwrap();
        scene.ready();
    }
    let around = scene.way(from, to);
    assert!(around.arrives && length(from, &around.corners) > straight + 5.0, "{around:?}");
    let place = scene.land;
    let at = scene.on(DVec3::new(6.0, 0.0, -8.0));
    let size = Vec3::new(1.0, 6.0, 20.0);
    scene.world.spawn((Spot { at, place, ..Spot::default() }, Collider { size, ..Collider::default() }));
    scene.ready();
    let further = scene.way(from, to);
    // To the other side now, where there is no wall.
    assert!(further.arrives && further.corners.iter().any(|at| at.z > 9.0), "{further:?}");
}

#[test]
fn a_way_leads_halfway_around_a_planet_over_every_edge_of_its_grid() {
    let scene = Scene::new("radius 300\nseed 3\nhills scale 90 height 5\nmatter 1");
    let mut random = Random::new(2);
    for i in 0..12 {
        let from = scene.somewhere(&mut random, None);
        let to = if i < 4 { from * -1.0 } else { scene.somewhere(&mut random, None) };
        let to = scene.on(to);
        let way = scene.way(from, to);
        let shortest = 300.0
            * f64::from(
                from.narrow().direction_or(Vec3::Y).dot(to.narrow().direction_or(Vec3::Y)).clamp(-1.0, 1.0),
            )
            .acos();
        assert!(way.arrives, "{from:?} to {to:?}");
        let long = length(from, &way.corners);
        assert!(long < shortest * 1.2 + 15.0, "{long} instead of {shortest}");
        // No corner is under the ground or far above it.
        assert!(way.corners.iter().all(|at| scene.on(*at).distance(*at) < 4.0), "{way:?}");
    }
}

#[test]
fn nobody_is_sent_through_a_trunk() {
    let scene = Scene::new(&format!(
        "{PLAIN}\nmatter 2 below -5 1\ngrow 1 on 2 every 3.5 share 1 size 0.9 1.3 trunk 0.6 tall 9"
    ));
    let lands = scene.world.derived_before::<Lands>().unwrap();
    let shell = lands.of(scene.land).unwrap();
    let mut random = Random::new(31);
    let (mut tight, mut straight) = (0, 0);
    for _ in 0..30 {
        let from = scene.somewhere(&mut random, Some((DVec3::ZERO, 200.0)));
        let to = scene.somewhere(&mut random, Some((from, 25.0)));
        // How often somebody's hips would be in a trunk along some corners.
        let hits = |corners: &[DVec3]| {
            let mut at = from;
            let mut hits = 0;
            for next in corners {
                let parts = (at.distance(*next) / 0.2) as i32;
                hits += (0..parts)
                    .map(|part| scene.on(at + (*next - at) * (f64::from(part) / f64::from(parts))))
                    .filter(|on| shell.distance(*on + DVec3::Y).0 < 0.1)
                    .count();
                at = *next;
            }
            hits
        };
        let way = scene.way(from, to);
        assert!(way.arrives);
        (tight, straight) = (tight + hits(&way.corners), straight + hits(&[to]));
    }
    println!("{tight} times in a trunk, {straight} on a straight line");
    assert!(straight > 60 && tight * 15 < straight, "{tight} of {straight}");
}

#[test]
fn a_way_stays_the_same_while_somebody_walks_along_it() {
    let scene = Scene::new(PLAIN);
    let (from, to) = (scene.on(DVec3::ZERO), scene.on(DVec3::new(150.0, 0.0, 0.0)));
    // A way that nobody would find, so it can only be the old one.
    let old = [DVec3::new(40.0, 0.0, 60.0), DVec3::new(110.0, 0.0, 60.0), to].map(|at| scene.on(at));
    let legs = Legs::default();
    let asks = Asks { place: scene.land, from, to, near: 1.0, legs: &legs, old: &old, put_off: 0 };
    let way = find(&scene.world, &asks).unwrap();
    assert!(way.arrives && way.corners.ends_with(&old), "{way:?}");
    // Not if it leads somewhere else.
    let other = scene.on(DVec3::new(0.0, 0.0, -150.0));
    let way = find(&scene.world, &Asks { to: other, ..asks }).unwrap();
    assert!(way.arrives && length(from, &way.corners) < 165.0, "{way:?}");
}

#[test]
fn a_long_swim_from_island_to_island_is_found() {
    let scene = Scene::new("radius 500\nseed 5\nsea 14\nhills scale 220 height 26\nmatter 1");
    let mut random = Random::new(4);
    for far in [150.0, 300.0, 450.0, 600.0] {
        let from = scene.somewhere(&mut random, None);
        let to = scene.somewhere(&mut random, Some((from, far)));
        assert!(scene.way(from, to).arrives, "{:.0} m", from.distance(to));
    }
}

#[test]
fn a_long_trench_is_on_the_map_and_filling_it_takes_it_off() {
    let mut scene = Scene::new(PLAIN);
    let (from, to) = (scene.on(DVec3::new(-60.0, 0.0, 0.0)), scene.on(DVec3::new(60.0, 0.0, 0.0)));
    let straight = length(from, &scene.way(from, to).corners);
    let line: Vec<DVec3> = (-26..=14).map(|i| scene.on(DVec3::new(0.0, 0.0, f64::from(i) * 3.5))).collect();
    for at in &line {
        dig(&mut scene.world, scene.land, *at, 4.5).unwrap();
        scene.ready();
    }
    let around = scene.way(from, to);
    // Its near end is 53 m away, so the shortest way there and back to the line is 160 m.
    let long = length(from, &around.corners);
    assert!(around.arrives && long > 155.0 && long < 215.0, "{long} instead of {straight}: {around:?}");
    assert!(around.corners.iter().any(|at| at.z > 50.0), "{around:?}");
    for at in &line[24..29] {
        das_ground::fill(&mut scene.world, scene.land, *at - DVec3::new(0.0, 4.0, 0.0), 5.0, 1).unwrap();
        scene.ready();
    }
    let over = length(from, &scene.way(from, to).corners);
    assert!(over < straight + 25.0, "{over} instead of {straight}");
}

#[test]
fn everybody_gets_the_way_their_body_can_go() {
    // A lake between two hills, and a tower of rock.
    let scene = Scene::new("radius 300\nseed 21\nsea 0\nhills scale 160 height 24\nmatter 1");
    let mut random = Random::new(6);
    let ways = |legs: Legs, random: &mut Random| {
        let (mut wet, mut long, mut there) = (0, 0.0, 0);
        for _ in 0..12 {
            let from = scene.somewhere(random, None);
            let to = scene.somewhere(random, Some((from, 200.0)));
            let asks = Asks { place: scene.land, from, to, near: 1.0, legs: &legs, old: &[], put_off: 0 };
            let way = find(&scene.world, &asks).unwrap();
            there += u32::from(way.arrives);
            long += length(from, &way.corners);
            let deep =
                |at: &&DVec3| water_over(&scene.world, scene.land, scene.on(**at)).unwrap_or(0.0) > 1.2;
            wet += way.corners.iter().filter(deep).count();
        }
        (wet, long, there)
    };
    let swims = ways(Legs::default(), &mut random.clone());
    let sinks = ways(Legs { swim: 0.0, ..Legs::default() }, &mut random.clone());
    let clings = ways(Legs { clings: true, ..Legs::default() }, &mut random);
    println!("swims {swims:?}, sinks {sinks:?}, clings {clings:?}");
    assert!(swims.0 > 0 && swims.2 == 12, "{swims:?}");
    assert!(sinks.0 == 0, "{sinks:?}");
    assert!(clings.1 <= swims.1 * 1.05, "{clings:?} {swims:?}");
}

#[test]
fn ways_do_not_depend_on_who_asked_before() {
    let mut random = Random::new(72);
    let (fresh, busy) = (Scene::new(GLOBE), Scene::new(GLOBE));
    let from = fresh.somewhere(&mut random, None);
    let to = fresh.somewhere(&mut random, Some((from, 300.0)));
    for _ in 0..10 {
        let a = busy.somewhere(&mut random, Some((from, 200.0)));
        let _ = busy.way(a, to);
    }
    assert_eq!(fresh.way(from, to), busy.way(from, to));
}

#[test]
fn nonsense_has_no_way_and_an_island_is_said_to_be_one() {
    let mut scene = Scene::new(PLAIN);
    let legs = Legs::default();
    let (nan, far) = (DVec3::new(f64::NAN, 0.0, 0.0), DVec3::new(1e12, 0.0, 0.0));
    for (from, to) in [(nan, DVec3::ZERO), (DVec3::ZERO, nan), (DVec3::ZERO, far), (far, DVec3::ZERO)] {
        let _ = find(
            &scene.world,
            &Asks { place: scene.land, from, to, near: f32::NAN, legs: &legs, old: &[], put_off: 0 },
        );
    }
    let nowhere = scene.world.spawn(Spot::default());
    let asks = Asks { place: nowhere, from: nan, to: nan, near: 1.0, legs: &legs, old: &[], put_off: 0 };
    assert!(find(&scene.world, &asks).is_none());
    // A ring of pits around where it wants to be.
    let middle = DVec3::new(40.0, 0.0, 0.0);
    let rim = |i: i32| {
        let around = i as f32 * std::f32::consts::TAU / 24.0;
        middle + DVec3::new(f64::from(cos(around)), 0.0, f64::from(sin(around))) * 14.0
    };
    // Found before anybody digs, or each pit would begin at the bottom of the last one.
    let pits: Vec<DVec3> = (0..24).map(|i| scene.on(rim(i))).collect();
    for at in pits {
        dig(&mut scene.world, scene.land, at, 4.0).unwrap();
        scene.ready();
    }
    let way = scene.way(scene.on(DVec3::new(18.0, 0.0, 0.0)), scene.on(middle));
    assert!(!way.arrives, "{way:?}");
}

#[test]
fn nobody_has_to_know_what_others_asked_before() {
    // Two worlds, one where the land is known already. Everybody has to be at the same spot in every tick.
    let mut random = Random::new(3);
    let (mut fresh, mut busy) = (Scene::new(GLOBE), Scene::new(GLOBE));
    let from = fresh.somewhere(&mut random, None);
    let to = fresh.somewhere(&mut random, Some((from, 400.0)));
    let _ = busy.way(from, to);
    let (a, b) = (fresh.walker(from), busy.walker(from));
    go(&mut fresh.world, a, to, 1.0);
    go(&mut busy.world, b, to, 1.0);
    let mut later = 0;
    for _ in 0..400 {
        fresh.step(&[a]);
        busy.step(&[b]);
        assert_eq!(fresh.at(a), busy.at(b));
        later += u32::from(fresh.world.list::<das_paths::Waypoint>(a).is_empty());
    }
    assert!((2..100).contains(&later), "the way took {later} ticks");
    assert!(fresh.at(a).distance(from) > 15.0);
}

#[test]
#[ignore = "budget: run in release by cargo xtask check"]
fn budget_ways_over_land() {
    let scene = Scene::new(GLOBE);
    let mut random = Random::new(12);
    let pairs: Vec<_> = (0..40)
        .map(|_| {
            let from = scene.somewhere(&mut random, None);
            (from, scene.somewhere(&mut random, Some((from, 400.0))))
        })
        .collect();
    for (name, limit) in [("on land that nobody asked about", 60.0), ("again", 12.0)] {
        let mut each: Vec<f64> = pairs
            .iter()
            .map(|(from, to)| {
                let start = std::time::Instant::now();
                let _ = scene.way(*from, *to);
                start.elapsed().as_secs_f64() * 1e3
            })
            .collect();
        each.sort_by(f64::total_cmp);
        println!("a way of up to 400 m {name}: {:.2} ms, the slowest {:.1}", each[20], each[39]);
        assert!(each[20] < limit, "{each:?}");
    }
    // Everybody at once, on land that nobody knows.
    let mut scene = Scene::new(GLOBE);
    let people: Vec<Entity> = pairs.iter().map(|(from, _)| scene.walker(*from)).collect();
    scene.ready();
    for (who, (_, to)) in people.iter().zip(&pairs) {
        go(&mut scene.world, *who, *to, 1.0);
    }
    let mut each = Vec::new();
    for _ in 0..240 {
        scene.ready();
        let start = std::time::Instant::now();
        plan(&mut scene.world);
        each.push(start.elapsed().as_secs_f64() * 1e3);
        for who in &people {
            let _ = follow(&mut scene.world, *who, TICK);
        }
    }
    each.sort_by(f64::total_cmp);
    println!(
        "40 people who all start at once: {:.2} ms in a typical tick, {:.1} in the slowest",
        each[120], each[239]
    );
    assert!(each[239] < 100.0, "{each:?}");
}

/// A bent tunnel that leads down from the plain into a hall, and a second one from there to the other side. Gives the
/// middle of the hall's floor.
fn mine(scene: &mut Scene, out: bool) -> DVec3 {
    let at = |x: f64, down: f64, z: f64| DVec3::new(x, -down, z);
    let level = scene.on(DVec3::ZERO).y;
    let mut points = Vec::new();
    // Down along the X axis, around a corner, and into the hall.
    (0..40).for_each(|i| points.push(at(-30.0 + f64::from(i) * 0.7, f64::from(i) * 0.25 - 0.6, 0.0)));
    (0..30).for_each(|i| points.push(at(-2.7, 9.4, f64::from(i) * 0.7)));
    if out {
        (0..46).for_each(|i| points.push(at(-2.7 + f64::from(i) * 0.7, 9.4 - f64::from(i) * 0.25, 20.0)));
    }
    for point in points {
        dig(&mut scene.world, scene.land, point + DVec3::Y * level, 1.6).unwrap();
    }
    let hall = at(-2.7, 8.6, 20.0) + DVec3::Y * level;
    dig(&mut scene.world, scene.land, hall, 3.0).unwrap();
    scene.ready();
    hall - DVec3::Y * 2.4
}

#[test]
fn people_find_their_way_into_a_mine_and_out_of_it() {
    let mut scene = Scene::new("wide 600\nseed 4\nhills scale 300 height 1\nmatter 1");
    let hall = mine(&mut scene, false);
    let outside = scene.on(DVec3::new(30.0, 0.0, 30.0));
    let (down, up) = (scene.way(outside, hall), scene.way(hall, outside));
    assert!(down.arrives && up.arrives, "{down:?} {up:?}");
    let (straight, long) = (outside.distance(hall), length(outside, &down.corners));
    println!("{long:.0} m, and straight through the rock {straight:.0} m, {} corners", down.corners.len());
    assert!(long > 90.0 && long < 180.0, "{long} m");
    let (miner, visitor) = (scene.walker(outside), scene.walker(outside + DVec3::X * 3.0));
    // The second one starts inside.
    let feet = hall + DVec3::Y * 0.3;
    scene.world.insert(visitor, Spot { at: feet, place: scene.land, turn: Quat::NONE });
    go(&mut scene.world, miner, hall, 1.5);
    go(&mut scene.world, visitor, outside, 1.5);
    let mut slowest = 0.0_f64;
    for _ in 0..60 * 100 {
        let start = std::time::Instant::now();
        scene.step(&[miner, visitor]);
        slowest = slowest.max(start.elapsed().as_secs_f64() * 1e3);
    }
    let (one, two) = (scene.at(miner).distance(hall), scene.at(visitor).distance(outside));
    println!("they end {one:.1} m and {two:.1} m from their goals, slowest tick {slowest:.1} ms");
    assert!(one < 2.0 && two < 2.0, "{one} m and {two} m from their goals");
}

#[test]
fn a_filled_tunnel_leads_nowhere_and_a_second_one_is_taken() {
    let mut scene = Scene::new("wide 600\nseed 4\nhills scale 300 height 1\nmatter 1");
    let hall = mine(&mut scene, true);
    let outside = scene.on(DVec3::new(-45.0, 0.0, 0.0));
    let before = scene.way(outside, hall);
    assert!(before.arrives);
    let level = scene.on(DVec3::new(-60.0, 0.0, 0.0)).y;
    das_ground::fill(&mut scene.world, scene.land, DVec3::new(-2.7, level - 9.4, 8.0), 3.0, 1).unwrap();
    scene.ready();
    let after = scene.way(outside, hall);
    let (short, long) = (length(outside, &before.corners), length(outside, &after.corners));
    println!("{short:.0} m, and {long:.0} m around");
    assert!(after.arrives && long > short + 25.0, "{short} m before and {long} m after");
}

#[test]
fn a_cave_takes_little_of_each_tick() {
    let mut scene = Scene::new("wide 600\nseed 4\nhills scale 300 height 1\nmatter 1");
    let hall = mine(&mut scene, true);
    let outside = scene.on(DVec3::new(-45.0, 0.0, 0.0));
    let legs = Legs::default();
    // Whoever asks later gets the same answer after as many ticks, though all is known by then.
    let ask = |scene: &Scene| {
        let asks =
            Asks { place: scene.land, from: outside, to: hall, near: 1.0, legs: &legs, old: &[], put_off: 0 };
        (0..200).find_map(|put_off| match das_treks::ask(&scene.world, &Asks { put_off, ..asks }) {
            das_paths::Answer::Way(way) => Some((put_off, way)),
            _ => None,
        })
    };
    let (first, again) = (ask(&scene).unwrap(), ask(&scene).unwrap());
    println!("a new mine takes {} ticks", first.0);
    assert!(first == again && first.0 > 0 && first.0 < 60, "{} and {} ticks", first.0, again.0);
}

#[test]
fn nobody_is_sent_through_a_crack() {
    let mut scene = Scene::new("wide 600\nseed 4\nhills scale 300 height 1\nmatter 1");
    let hall = mine(&mut scene, false);
    let level = scene.on(DVec3::new(-60.0, 0.0, 0.0)).y;
    // A cave beside the hall, and a hole between them that is too low.
    let beside = hall + DVec3::new(9.0, 2.4, 0.0);
    dig(&mut scene.world, scene.land, beside, 3.0).unwrap();
    (0..12 * 7).for_each(|i| {
        let at = hall + DVec3::new(2.0 + f64::from(i % 12) * 0.5, 0.1, f64::from(i / 12) * 0.5 - 1.5);
        dig(&mut scene.world, scene.land, at, 0.7).unwrap();
    });
    scene.ready();
    let outside = DVec3::new(-45.0, level, 0.0);
    let way = scene.way(outside, beside - DVec3::Y * 2.4);
    assert!(!way.arrives, "{way:?}");
}

#[test]
fn people_walk_out_of_wild_caves_and_back_in() {
    let mut scene = Scene::new(&format!("{GLOBE}caves scale 58 height 3.4 depth 28 share 0.3 parts 220\n"));
    let mut random = Random::new(72);
    let mut all = Vec::new();
    let mut asked = 0;
    for _ in 0..40_000 {
        if all.len() >= 12 {
            break;
        }
        // Somewhere below the ground with a floor to stand on.
        let mut part = || random.between(-1.0, 1.0);
        let way = Vec3::new(part(), part(), part()).direction_or(Vec3::Y);
        let on = scene.on((way * 700.0).wide());
        let up = scene.up(on);
        let mut at = on - (up * random.between(3.0, 26.0)).wide();
        let lands = scene.world.derived_before::<Lands>().unwrap();
        let shell = lands.of(scene.land).unwrap().clone();
        if shell.distance(at).0 < 0.9 || water_over(&scene.world, scene.land, at).unwrap_or(0.0) > 0.0 {
            continue;
        }
        while shell.distance(at).0 > 0.15 {
            at -= (up * 0.1).wide();
        }
        let free = |high: f32| shell.distance(at + (up * high).wide()).0;
        let wet = water_over(&scene.world, scene.land, at).unwrap_or(0.0) > 0.0;
        if wet || shell.distance(at).1.dot(up) < 0.9 || free(0.8) < 0.5 || free(1.5) < 0.4 {
            continue;
        }
        let outside = scene.somewhere(&mut random, Some((on, 40.0)));
        asked += 1;
        let (out, back) = (scene.way(at, outside), scene.way(outside, at));
        if out.arrives && back.arrives {
            let (one, two) = (scene.walker(outside), scene.walker(outside));
            let turn = Quat::between(Vec3::Y, up);
            scene.world.insert(one, Spot { at: at + (up * 0.1).wide(), turn, place: scene.land });
            go(&mut scene.world, one, outside, 1.5);
            go(&mut scene.world, two, at, 1.5);
            all.push((one, outside));
            all.push((two, at));
        }
    }
    let people: Vec<Entity> = all.iter().map(|one| one.0).collect();
    for _ in 0..60 * 120 {
        scene.step(&people);
    }
    let there = all.iter().filter(|(who, to)| scene.at(*who).distance(*to) < 2.5).count();
    println!("{asked} caves asked about, {} people, {there} there", all.len());
    for (i, (who, to)) in all.iter().enumerate() {
        println!("  {i}: {:.1} m left", scene.at(*who).distance(*to));
    }
    assert!(all.len() >= 12 && there == all.len(), "{there} of {} got there", all.len());
}

#[test]
fn a_shaft_nobody_can_climb_is_no_way_out() {
    let mut scene = Scene::new("wide 600\nseed 4\nhills scale 300 height 1\nmatter 1");
    let hall = mine(&mut scene, false);
    (0..14).for_each(|i| {
        dig(&mut scene.world, scene.land, hall + DVec3::Y * (2.0 + f64::from(i) * 0.8), 1.8).unwrap();
    });
    scene.ready();
    // Too far away to feel the whole way.
    let outside = scene.on(DVec3::new(120.0, 0.0, 120.0));
    let (out, back) = (scene.way(hall, outside), scene.way(outside, hall));
    assert!(out.arrives && back.arrives, "{out:?} {back:?}");
}

#[test]
fn a_swimmer_gets_around_a_wall_in_the_water() {
    let mut scene = Scene::new("wide 600\nseed 4\nsea 4\nmatter 1");
    let ground = scene.on(DVec3::ZERO);
    let wall = Collider { size: Vec3::new(1.0, 12.0, 24.0), ..Collider::default() };
    scene.world.spawn((Spot { at: ground, place: scene.land, turn: Quat::NONE }, wall));
    scene.ready();
    let who = scene.walker(DVec3::new(-10.0, 0.0, 0.0));
    let to = scene.on(DVec3::new(10.0, 0.0, 0.0)) + DVec3::Y * 2.5;
    go(&mut scene.world, who, to, 1.5);
    let seconds = (1..60).find(|_| {
        (0..60).for_each(|_| scene.step(&[who]));
        scene.at(who).distance(to) < 2.5
    });
    println!("around the wall in {seconds:?} s");
    // 32 m, without waiting at the corners.
    assert!(seconds.is_some_and(|seconds| seconds <= 10), "{seconds:?}");
}

#[test]
fn whoever_stands_on_a_steep_slope_gets_off_it() {
    let scene = Scene::new(GLOBE);
    let mut random = Random::new(3);
    let (mut asked, mut found) = (0, 0);
    while asked < 30 {
        let mut part = || random.between(-1.0, 1.0);
        let way = Vec3::new(part(), part(), part()).direction_or(Vec3::Y);
        let on = scene.on((way * 700.0).wide());
        let lands = scene.world.derived_before::<Lands>().unwrap();
        let level = lands.of(scene.land).unwrap().distance(on).1.dot(scene.up(on));
        let wet = water_over(&scene.world, scene.land, on).unwrap_or(0.0) > 0.0;
        if wet || !(0.68..0.72).contains(&level) {
            continue;
        }
        let to = scene.somewhere(&mut random, Some((on, 30.0)));
        asked += 1;
        found += i32::from(scene.way(on, to).arrives);
    }
    println!("{found} of {asked} get off a steep slope");
    assert!(found >= 28, "{found} of {asked}");
}

#[test]
fn a_closed_yard_on_the_way_is_gone_around() {
    let mut scene = Scene::new(PLAIN);
    // Too far away to feel the whole way.
    let (from, to) = (scene.on(DVec3::ZERO), scene.on(DVec3::new(200.0, 0.0, 0.0)));
    // The first piece of the way would end in the middle of it.
    for (x, z) in [(-10.0, 0.0), (10.0, 0.0), (0.0, -10.0), (0.0, 10.0)] {
        let size = if x == 0.0 { Vec3::new(21.0, 12.0, 1.0) } else { Vec3::new(1.0, 12.0, 21.0) };
        let at = scene.on(DVec3::new(30.0 + x, 0.0, z));
        let wall = Collider { size, ..Collider::default() };
        scene.world.spawn((Spot { at, place: scene.land, turn: Quat::NONE }, wall));
    }
    scene.ready();
    let way = scene.way(from, to);
    assert!(way.arrives, "{way:?}");
    let long = length(from, &way.corners);
    assert!((201.0..230.0).contains(&long), "{long} m");
}
