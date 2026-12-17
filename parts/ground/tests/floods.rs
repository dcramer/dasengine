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
