//! Water that runs where people dig.

use das_entity::{Entity, World};
use das_ground::{Lands, Pool, Recipe, Region, Shell, dig, fill, prepare, register, run_water};
use das_math::{DVec3, Vec3};
use das_physics::Ground;
use das_place::{Place, Spot};
use std::sync::Arc;

/// A plain 3 m over the sea with a lake on it.
const PLAIN: &str = "
wide 300
seed 4
sea -20
hills scale 400 height 1
matter 1
lake at 0 0 0 wide 30 deep 4
";

fn world(text: &str) -> (World, Entity) {
    let mut world = World::default();
    register(&mut world);
    let place = world.spawn((Place::default(), Spot::default()));
    Recipe::read(text).unwrap().put(&mut world, place);
    prepare(&mut world);
    (world, place)
}

fn shell(world: &World, place: Entity) -> Arc<Shell> {
    world.derived_before::<Lands>().unwrap().of(place).unwrap().clone()
}

fn run(world: &mut World, seconds: u32) {
    for _ in 0..seconds * 60 {
        world.tick += 1;
        prepare(world);
        run_water(world);
    }
    prepare(world);
}

/// Along +X from the lake: its level, and where its shore is.
fn shore(shell: &Shell) -> (f32, f64) {
    let level = shell.field().recipe().bends[0].level;
    let dry = |x: &f64| shell.water_over(shell.first_surface(DVec3::X * *x)).is_none_or(|over| over < 0.0);
    (level, (0..400).map(|i| f64::from(i) * 0.1).find(dry).unwrap())
}

/// A trench from the lake to a pit, with its bottom so many metres below the lake.
fn trench(world: &mut World, place: Entity, to: f64, deep: f32) {
    let (level, from) = shore(&shell(world, place));
    let mut x = from - 2.0;
    while x < to {
        dig(world, place, DVec3::new(x, f64::from(level - deep) + 2.0, 0.0), 2.0).unwrap();
        x += 1.0;
    }
}

fn all(world: &World) -> Vec<Pool> {
    world.view::<&Region>().flat_map(|(holder, _)| world.list::<Pool>(holder).to_vec()).collect()
}

#[test]
fn a_hole_far_from_water_stays_dry() {
    let (mut world, place) = world(PLAIN);
    let at = shell(&world, place).first_surface(DVec3::new(80.0, 0.0, 0.0));
    dig(&mut world, place, at, 4.0).unwrap();
    run(&mut world, 20);
    assert!(all(&world).is_empty());
}

#[test]
fn a_trench_lets_a_lake_into_a_pit_and_no_higher() {
    let (mut world, place) = world(PLAIN);
    let (level, from) = shore(&shell(&world, place));
    let pit = DVec3::new(from + 16.0, f64::from(level), 0.0);
    dig(&mut world, place, pit, 5.0).unwrap();
    run(&mut world, 10);
    assert!(all(&world).is_empty(), "nothing leads there yet");
    trench(&mut world, place, pit.x, 1.5);
    run(&mut world, 5);
    let soon = all(&world).len();
    run(&mut world, 295);
    let ground = shell(&world, place);
    let pools = all(&world);
    let over = ground.water_over(pit - DVec3::Y * 3.0).expect("the pit is full");
    println!(
        "{soon} columns after 5 s, {} in the end, {over:.2} m over a point 3 m below the lake",
        pools.len()
    );
    assert!(soon > 0 && soon < pools.len(), "it needs time to get there");
    assert!((over - 3.0).abs() < 0.15, "the pit stands {over} m over a point 3 m below the lake");
    assert!(pools.iter().all(|pool| pool.level < level + 0.03), "water does not run uphill");
    assert!(pools.len() < 400, "it does not leave the pit: {} columns", pools.len());
    // It is at rest, so nobody has to hear about it any more.
    let before = all(&world);
    run(&mut world, 30);
    let after = all(&world);
    let moved: Vec<_> = after.iter().filter(|pool| !before.contains(pool)).collect();
    assert!(moved.is_empty() && after.len() == before.len(), "these still move: {moved:?}");
}

#[test]
fn a_dam_cuts_the_water_off() {
    let (mut world, place) = world(PLAIN);
    let (level, from) = shore(&shell(&world, place));
    let at = |x: f64, y: f64| DVec3::new(from + x, f64::from(level) + y, 0.0);
    trench(&mut world, place, from + 10.0, 1.5);
    run(&mut world, 30);
    let over = |world: &World, x: f64, y: f64| shell(world, place).water_over(at(x, y)).unwrap_or(-9.0);
    assert!((over(&world, 7.0, -1.0) - 1.0).abs() < 0.2, "the trench is full");
    for y in 0..4 {
        fill(&mut world, place, at(3.5, f64::from(y) - 1.5), 2.5, 1).unwrap();
    }
    run(&mut world, 1);
    dig(&mut world, place, at(14.0, 0.0), 4.5).unwrap();
    run(&mut world, 120);
    // Only what was behind the dam runs into the pit.
    let high = over(&world, 14.0, -4.2) - 4.2;
    println!("the pit stands {high:.2} m over the lake");
    assert!(high < -2.5, "the dam leaks: the pit stands {high} m over the lake");
}

#[test]
fn a_copy_of_the_world_goes_on_in_the_same_way() {
    let (mut world, place) = world(PLAIN);
    let (_, from) = shore(&shell(&world, place));
    trench(&mut world, place, from + 14.0, 1.5);
    run(&mut world, 3);
    // As when a server starts with what was saved, or when somebody goes back in time.
    let mut copy = world.clone();
    let halfway = all(&world);
    run(&mut world, 20);
    prepare(&mut copy);
    run(&mut copy, 20);
    let (one, two) = (all(&world), all(&copy));
    assert!(one.len() > 20 && one != halfway, "{} columns", one.len());
    assert_eq!(one, two);
}

#[test]
fn a_leak_runs_downhill_with_a_current() {
    let slope = "
wide 300
seed 9
sea -60
hills scale 260 height 40
matter 1
lake at 20 0 10 wide 24 deep 3
";
    let (mut world, place) = world(slope);
    let ground = shell(&world, place);
    let lake = ground.field().recipe().bends[0];
    // Where the land falls away most, 30 m from the middle.
    let (_, way) = (0..32)
        .map(|i| {
            let (s, c) = das_math::sin_cos(i as f32 * std::f32::consts::TAU / 32.0);
            let way = Vec3::new(c, 0.0, s);
            (ground.first_surface(lake.at + (way * 60.0).wide()).y, way)
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .unwrap();
    let falls = |far: f32| f64::from(lake.level) - ground.first_surface(lake.at + (way * far).wide()).y;
    println!("the land is {:?} m below the lake", [12.0, 16.0, 20.0, 25.0, 30.0, 40.0, 60.0].map(falls));
    for step in 8..42 {
        let at = lake.at + (way * step as f32).wide();
        let at = DVec3::new(at.x, f64::from(lake.level) + 1.0, at.z);
        dig(&mut world, place, at, 2.5).unwrap();
    }
    run(&mut world, 60);
    let ground = shell(&world, place);
    let pools = all(&world);
    let lowest = pools.iter().map(|pool| pool.level).fold(f32::MAX, f32::min);
    let quick = ground.pools().map(|(_, at, _)| ground.water_flow(at - DVec3::Y * 0.02));
    let quick: Vec<Vec3> = quick.filter(|flow| flow.length() > 0.5).collect();
    println!(
        "{} columns, down to {:.1} m below the lake, {} of them quick",
        pools.len(),
        lake.level - lowest,
        quick.len()
    );
    assert!(lake.level - lowest > 3.0, "it only ran {} m down", lake.level - lowest);
    assert!(quick.len() > 5);
    assert!(quick.iter().map(|flow| flow.dot(way)).sum::<f32>() > 0.0, "it runs away from the lake");
    assert!(pools.len() < 5001);
}

/// A tunnel from the bottom of the lake to a chamber below the plain, and where the middle of that is.
fn tunnel(world: &mut World, place: Entity) -> DVec3 {
    let (level, from) = shore(&shell(world, place));
    let at = |x: f64, y: f64| DVec3::new(from + x, f64::from(level) + y, 0.0);
    // The chamber first. Its roof is 3 m thick.
    dig(world, place, at(20.0, -7.0), 3.5).unwrap();
    let mut x = 18.0;
    while x > -7.0 {
        dig(world, place, at(x, -3.8 - x * 0.12), 1.4).unwrap();
        x -= 0.8;
    }
    at(20.0, -7.0)
}

#[test]
fn water_runs_into_a_cave_and_squeezes_its_air() {
    let (mut world, place) = world(PLAIN);
    let middle = tunnel(&mut world, place);
    prepare(&mut world);
    let over = |world: &World, y: f64| shell(world, place).water_over(middle + DVec3::Y * y).unwrap_or(-9.0);
    let ground = shell(&world, place);
    assert!(ground.distance(middle).0 > 1.0 && ground.above_first(middle) < -3.0, "it is a cave, not a pit");
    let mut seconds = 0;
    while over(&world, -3.0) < 0.05 {
        seconds += 1;
        assert!(seconds < 40, "no water comes: {:?}", all(&world));
        run(&mut world, 1);
    }
    let soon = (over(&world, -3.0), over(&world, 3.0));
    println!("it comes after {seconds} s");
    assert!(soon.0 > 0.05 && soon.1 < 0.0, "it has air at first: {soon:?}");
    run(&mut world, 240);
    // How much of the cave and the tunnel is open, and how much of that has air.
    let ground = shell(&world, place);
    let (mut all_room, mut air, mut top) = (0, 0, f64::MIN);
    for i in 0..60 * 24 * 32 {
        let (x, y, z) = (i % 60, i / 60 % 24, i / 60 / 24);
        let at = middle + DVec3::new(f64::from(x) - 53.0, f64::from(y) - 8.0, f64::from(z) - 16.0) * 0.5;
        let at = at + DVec3::X * 2.0;
        if ground.distance(at).0 > 0.0 && ground.above_first(at) < -0.4 {
            let dry = ground.water_over(at).is_none_or(|over| over < 0.0);
            (all_room, air) = (all_room + 1, air + i32::from(dry));
            let inside = (at.x - middle.x).abs() < 2.0;
            top = if dry || !inside { top } else { top.max(at.y) };
        }
    }
    // Boyle: half the room for twice the pressure. Outside it is as much as under 10.3 m of water.
    let head = f64::from(shore(&ground).0) - (top + 0.25);
    let squeezed = f64::from(air) / f64::from(all_room);
    println!("{:.0}% of the room has air under {head:.1} m of water", squeezed * 100.0);
    assert!((squeezed - 10.3 / (10.3 + head)).abs() < 0.12, "{squeezed} under {head} m");
    assert!(over(&world, -3.0) > 0.0 && over(&world, 3.0) < 0.0, "there is air under its roof");
    assert!(all(&world).iter().all(|pool| pool.floor != 0 || pool.deep < 6.0));
    // A shaft lets the air out, and then it is full.
    for y in 3..9 {
        dig(&mut world, place, middle + DVec3::new(2.5, f64::from(y), 0.0), 0.9).unwrap();
    }
    run(&mut world, 240);
    assert!(over(&world, 3.0) > 0.0 && over(&world, -3.0) > 5.0, "it is full: {:?}", over(&world, 3.0));
    // Nobody on the plain above gets wet.
    let plain = shell(&world, place).first_surface(middle - DVec3::X * 6.0);
    assert!(shell(&world, place).water_over(plain).is_none_or(|over| over <= 0.0));
    println!("{} columns", all(&world).len());
    let before = all(&world);
    run(&mut world, 60);
    let moved = all(&world).iter().filter(|pool| !before.contains(pool)).count();
    assert!(moved < 3, "{moved} columns never rest");
}

#[test]
fn a_flooded_cave_is_the_same_after_going_back() {
    let (mut world, place) = world(PLAIN);
    tunnel(&mut world, place);
    run(&mut world, 3);
    let mut copy = world.clone();
    run(&mut world, 15);
    prepare(&mut copy);
    run(&mut copy, 15);
    assert!(all(&world).iter().filter(|pool| pool.floor != 0).count() > 15);
    assert_eq!(all(&world), all(&copy));
}

#[test]
fn a_cave_that_is_opened_from_above_keeps_its_water() {
    let (mut world, place) = world(PLAIN);
    let middle = tunnel(&mut world, place);
    run(&mut world, 240);
    for y in 0..8 {
        dig(&mut world, place, middle + DVec3::Y * f64::from(y), 2.0).unwrap();
    }
    run(&mut world, 120);
    let (level, _) = shore(&shell(&world, place));
    let over = shell(&world, place).water_over(middle).unwrap();
    println!("the well stands {over:.2} m over the middle of the cave, and the lake 7 m");
    assert!((over - 7.0).abs() < 0.3, "{over}, with the lake at {level}");
    let mut keys: Vec<_> = all(&world).iter().map(|pool| (pool.face, pool.x, pool.y, pool.floor)).collect();
    let count = keys.len();
    keys.sort_unstable();
    keys.dedup();
    assert_eq!(keys.len(), count, "a column is told twice");
}

/// Low land beside the sea, which is to the left of x = 0 or so.
const COAST: &str = "
wide 300
seed 4
sea 0
hills scale 130 height 12
matter 1
";

/// A point on dry land 1 to 4 m over the sea, and the way from there to where the sea is at least 1 m deep.
fn coast(shell: &Shell) -> (DVec3, DVec3) {
    let height = |at: DVec3| -shell.above_first(at);
    let all = (-20..20)
        .flat_map(|x| (-20..20).map(move |z| DVec3::new(f64::from(x) * 6.0, 0.0, f64::from(z) * 6.0)));
    let ways = [DVec3::new(1.0, 0.0, 0.0), DVec3::new(0.0, 0.0, 1.0)];
    let ways = ways.into_iter().flat_map(|way| [way, -way]);
    all.flat_map(|at| ways.clone().map(move |way| (at, way)))
        .find(|(at, way)| {
            let along = |far: f64| height(*at + *way * far);
            (2.5..4.0).contains(&along(0.0))
                && (0..10).all(|i| along(f64::from(i)) > 1.5)
                && along(30.0) < -1.0
        })
        .unwrap()
}

#[test]
fn a_cave_below_the_sea_is_dry_until_the_sea_runs_in() {
    let (mut world, place) = world(COAST);
    let (at, way) = coast(&shell(&world, place));
    // A closed chamber, as if somebody had dug it from the inside.
    let middle = at - DVec3::Y * 6.0;
    dig(&mut world, place, middle, 3.0).unwrap();
    run(&mut world, 20);
    let over = |world: &World, at: DVec3| shell(world, place).water_over(at).unwrap_or(-9.0);
    assert!(shell(&world, place).distance(middle).0 > 1.0, "it is open");
    assert!(over(&world, middle) <= 0.0, "it is dry, not {} m deep", over(&world, middle));
    let out = at + way * 30.0 - DVec3::Y * 0.5;
    assert!(over(&world, out) > 0.4, "the sea is still there");
    // A tunnel to the sea.
    let mut far = 1.0;
    while far < 34.0 {
        dig(&mut world, place, middle + way * far + DVec3::Y * (far * 0.13), 1.5).unwrap();
        far += 0.8;
    }
    run(&mut world, 200);
    let now = over(&world, middle);
    assert!(
        now > 0.1 && now < 2.5,
        "air is left under its roof, and the water stands {now} m over its middle"
    );
    for y in 2..9 {
        dig(&mut world, place, middle + DVec3::Y * f64::from(y), 1.2).unwrap();
    }
    run(&mut world, 200);
    let now = over(&world, middle);
    assert!((now - 6.0).abs() < 0.4, "the sea stands {now} m over its middle, not 6");
    // A hole in the bottom of the sea is full at once.
    let bottom = shell(&world, place).first_surface(at + way * 30.0);
    dig(&mut world, place, bottom, 1.5).unwrap();
    prepare(&mut world);
    assert!(over(&world, bottom - DVec3::Y) > 1.5, "{}", over(&world, bottom - DVec3::Y));
}

#[test]
fn a_dry_pit_is_a_hole_in_the_sea_and_one_on_the_shore_is_not() {
    let (mut world, place) = world(COAST);
    let (at, way) = coast(&shell(&world, place));
    let low = |at: DVec3| at - DVec3::Y * at.y;
    dig(&mut world, place, low(at), 2.0).unwrap();
    // In the sea.
    dig(&mut world, place, low(at + way * 30.0), 2.0).unwrap();
    // Not as low as the sea.
    dig(&mut world, place, low(at) + DVec3::Y * 3.0, 2.0).unwrap();
    prepare(&mut world);
    let holes = shell(&world, place).holes_in_the_sea(at, 100.0);
    assert_eq!(holes.len(), 1, "{holes:?}");
    assert!(holes[0].0.distance(low(at)) < 0.01);
    assert!(shell(&world, place).holes_in_the_sea(at + DVec3::Y * 500.0, 100.0).is_empty());
}
