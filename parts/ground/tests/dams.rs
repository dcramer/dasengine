//! What a river does when people fill its bed.

use das_entity::{Entity, World};
use das_ground::{Bend, Dam, Lands, Recipe, Shell, dig, fill, prepare, register, run_water};
use das_math::{DVec3, Vec3};
use das_physics::Ground;
use das_place::{Place, Spot};
use std::sync::Arc;

const LAND: &str = "
wide 900
seed 4
sea -4
hills scale 500 height 60 rough 0.4
hills scale 70 height 6
matter 1
";

/// How much higher the lower of its banks is, 12 m to the side of a bend.
fn banks(shell: &Shell, bend: usize) -> f32 {
    let bends = &shell.field().recipe().bends;
    let (one, next) = (bends[bend], bends[bend + 1]);
    let across = (next.at - one.at).narrow().cross(Vec3::Y).direction_or(Vec3::X);
    let high = |side: f32| shell.first_surface(one.at + (across * (12.0 * side)).wide()).y as f32 - one.level;
    high(-1.0).min(high(1.0))
}

/// A river in a valley that is easy to dam up, and the number of a bend where that is.
fn world() -> (World, Entity, usize) {
    let spots = (0..400).map(|i| (f64::from(i % 20) * 60.0 - 600.0, f64::from(i / 20) * 60.0 - 600.0));
    let rivers = spots
        .filter_map(|(x, z)| Recipe::read(&format!("{LAND}river at {x} 0 {z} wide 7 deep 1.4\n")).ok())
        .map(Shell::new);
    // Not steep, so that much water is needed, and with high banks on both sides.
    let mut best: Option<(f32, Recipe, usize)> = None;
    for shell in rivers {
        let bends = &shell.field().recipe().bends;
        for i in 3..bends.len().saturating_sub(3) {
            let fall = |i: usize| {
                (bends[i].level - bends[i + 1].level) / bends[i].at.distance(bends[i + 1].at) as f32
            };
            let bank = (i - 1..=i + 1).map(|i| banks(&shell, i)).fold(f32::MAX, f32::min);
            let good = bank.min(4.0) - fall(i - 1).max(fall(i - 2)) * 25.0;
            if best.as_ref().is_none_or(|(other, ..)| good > *other) {
                best = Some((good, shell.field().recipe().clone(), i));
            }
        }
    }
    let (_, recipe, bend) = best.expect("a river");
    let mut world = World::default();
    register(&mut world);
    let place = world.spawn((Place::default(), Spot::default()));
    recipe.put(&mut world, place);
    prepare(&mut world);
    (world, place, bend)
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

/// So many metres on from a bend: the middle of the river there, as it is without dams.
fn along(world: &World, place: Entity, bend: usize, metres: f64) -> Bend {
    let river = shell(world, place).field().recipe().bends.to_vec();
    let (mut from, mut left) = (bend, metres.abs());
    let step = |from: usize| if metres < 0.0 { from - 1 } else { from + 1 };
    while left > river[from].at.distance(river[step(from)].at) {
        left -= river[from].at.distance(river[step(from)].at);
        from = step(from);
    }
    let (a, b) = (river[from], river[step(from)]);
    let part = left / a.at.distance(b.at);
    let blend = |a: f32, b: f32| a + (b - a) * part as f32;
    Bend { at: a.at.blend(b.at, part), level: blend(a.level, b.level), deep: blend(a.deep, b.deep), ..a }
}

/// How far the water stands over its usual surface there. Less than 0 if there is less.
fn over(world: &World, place: Entity, bend: usize, metres: f64) -> f32 {
    let there = along(world, place, bend, metres);
    // A little over the bed.
    let at = there.at + DVec3::Y * f64::from(there.level - there.deep + 0.2);
    shell(world, place).water_over(at).map_or(f32::MIN, |over| over + 0.2 - there.deep)
}

/// Balls from bank to bank, up to so many metres over the water.
fn dam(world: &mut World, place: Entity, bend: usize, high: f32) {
    let ground = shell(world, place);
    let (one, next) = (ground.field().recipe().bends[bend], ground.field().recipe().bends[bend + 1]);
    let up = ground.field().grid.up(one.at);
    let across = (next.at - one.at).narrow().cross(up).direction_or(Vec3::X);
    for x in -7..=7 {
        for y in [-1.5, 0.0, high - 2.0] {
            let at = one.at + (up * (one.level + y) + across * (x as f32 * 1.2)).wide();
            fill(world, place, at, 2.0, 1).unwrap();
        }
    }
}

fn dams(world: &World, place: Entity) -> Vec<Dam> {
    world.list::<Dam>(place).to_vec()
}

#[test]
fn a_dam_holds_a_river_back_until_it_runs_over() {
    let (mut world, place, bend) = world();
    let river: Vec<Bend> = shell(&world, place).field().recipe().bends.to_vec();
    let (behind, below) = (-12.0, 25.0);
    run(&mut world, 2);
    assert!(over(&world, place, bend, behind).abs() < 0.3 && over(&world, place, bend, below).abs() < 0.3);
    assert!(dams(&world, place).is_empty());
    dam(&mut world, place, bend, 2.5);
    run(&mut world, 40);
    let soon = dams(&world, place);
    assert_eq!(soon.len(), 1, "one dam: {soon:?}");
    let rise = soon[0].level - river[bend].level;
    println!(
        "after 40 s it stands {rise:.2} m higher, and can rise {:.2} m",
        soon[0].crest - river[bend].level
    );
    assert!(rise > 0.05 && over(&world, place, bend, behind) > 0.03, "the water rises");
    assert!(soon[0].crest - river[bend].level > 0.5, "the dam is worth it");
    assert!(
        over(&world, place, bend, below) < -1.0,
        "the bed below it is dry: {}",
        over(&world, place, bend, below)
    );
    let low = along(&world, place, bend, below);
    assert!(shell(&world, place).is_dry(low.at + DVec3::Y * f64::from(low.level)));
    let drawn = shell(&world, place).surfaces();
    assert!(drawn.iter().all(|(bend, _)| bend.at.distance(low.at) > 15.0), "and nobody draws water there");
    // Water never stands higher than what holds it.
    let mut minutes = 0;
    while dams(&world, place)[0].level < soon[0].crest - 0.011 {
        minutes += 1;
        assert!(minutes < 60, "it never runs over: {:?}", dams(&world, place));
        run(&mut world, 60);
        assert!(dams(&world, place)[0].level <= soon[0].crest + 0.001);
    }
    run(&mut world, 30);
    println!("it runs over after {minutes} minutes");
    assert!(
        over(&world, place, bend, below).abs() < 0.3,
        "then the river goes on: {}",
        over(&world, place, bend, below)
    );
    assert!(
        (over(&world, place, bend, behind) - (soon[0].crest - along(&world, place, bend, behind).level))
            .abs()
            < 0.3
    );
    // Somebody breaks it.
    let up = Vec3::Y;
    for x in -7..=7 {
        let across = (river[bend + 1].at - river[bend].at).narrow().cross(up).direction_or(Vec3::X);
        let at = river[bend].at + (up * (river[bend].level + 0.8) + across * (x as f32 * 1.2)).wide();
        dig(&mut world, place, at, 3.4).unwrap();
    }
    run(&mut world, 60);
    assert!(dams(&world, place).is_empty(), "{:?}", dams(&world, place));
    assert!(
        over(&world, place, bend, behind).abs() < 0.3 && over(&world, place, bend, below).abs() < 0.3,
        "all is as before"
    );
}

#[test]
fn half_a_dam_holds_nothing() {
    let (mut world, place, bend) = world();
    let one = shell(&world, place).field().recipe().bends[bend];
    fill(&mut world, place, one.at + DVec3::Y * f64::from(one.level - 0.5), 1.5, 1).unwrap();
    run(&mut world, 20);
    assert!(dams(&world, place).is_empty());
    assert!(over(&world, place, bend, 25.0).abs() < 0.3);
}

#[test]
fn a_dam_is_the_same_after_going_back() {
    let (mut world, place, bend) = world();
    dam(&mut world, place, bend, 2.0);
    run(&mut world, 5);
    let mut copy = world.clone();
    run(&mut world, 30);
    prepare(&mut copy);
    run(&mut copy, 30);
    assert!(!dams(&world, place).is_empty());
    assert_eq!(dams(&world, place), dams(&copy, place));
}
