use das_entity::{Entity, World};
use das_ground::{Lands, Recipe, dig, prepare};
use das_math::{DVec3, Quat, Random, Vec3, cos, sin};
use das_movement::{Legs, Walker, walk_all};
use das_paths::{Asks, Goal, follow, go};
use das_physics::{Collider, Ground, water_over};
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
            Collider::default(),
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
    let mut random = Random::new(8);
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
