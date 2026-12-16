//! What games may rely on about rivers.

use das_entity::{Entity, World};
use das_ground::{Bend, Lands, Recipe, Shell, prepare, register};
use das_math::{DVec3, Random, Vec3};
use das_physics::Ground;
use das_place::{Place, Spot};
use std::{sync::Arc, time::Instant};

const BALL: &str = "
radius 700
seed 11
sea 0
bend scale 340 height 34
hills scale 420 height 34 rough 0.42
hills scale 60 height 4 rough 0.5
mountains scale 380 height 96 rough 0.47 share 0.35 parts 900
matter 1
grow 1 every 5 trunk 0.3 tall 8
";

const FLAT: &str = "
wide 900
seed 4
sea -4
hills scale 500 height 60 rough 0.4
hills scale 70 height 6
matter 1
";

/// The land of a recipe, with rivers from some of its high points.
fn with_rivers(text: &str, count: usize) -> Recipe {
    let bare = Shell::new(Recipe::read(text).unwrap());
    let grid = bare.field().grid;
    let mut random = Random::new(3);
    let mut high: Vec<(f64, DVec3)> = (0..400)
        .map(|_| {
            let mut part = || f64::from(random.between(-1.0, 1.0));
            let way = DVec3::new(part(), part(), part());
            let at = if grid.radius > 0.0 {
                way.direction_or(DVec3::Y) * grid.radius
            } else {
                DVec3::new(way.x * 700.0, 0.0, way.z * 700.0)
            };
            let on = bare.first_surface(at);
            (grid.locate(on).height, on)
        })
        .collect();
    high.sort_by(|a, b| b.0.total_cmp(&a.0));
    let mut chosen: Vec<DVec3> = Vec::new();
    for (_, at) in high {
        if chosen.len() < count && chosen.iter().all(|other| other.distance(at) > 200.0) {
            chosen.push(at);
        }
    }
    let lines: String =
        chosen.iter().map(|at| format!("river at {} {} {} wide 9 deep 1.8\n", at.x, at.y, at.z)).collect();
    Recipe::read(&format!("{text}{lines}")).unwrap()
}

/// Each river by itself.
fn each(recipe: &Recipe) -> Vec<&[Bend]> {
    recipe.bends.chunk_by(|a, b| a.river == b.river).collect()
}

fn over(shell: &Shell, zero: DVec3, height: f32) -> DVec3 {
    zero + shell.field().grid.up(zero).wide() * f64::from(height)
}

fn ground_at(shell: &Shell, zero: DVec3) -> f32 {
    shell.field().grid.locate(shell.first_surface(zero)).height as f32
}

/// To the side of a river at one of its bends.
fn side(shell: &Shell, river: &[Bend], i: usize) -> DVec3 {
    let along = river[i + 1].at - river[i - 1].at;
    along.cross(shell.field().grid.up(river[i].at).wide()).direction_or(DVec3::X)
}

#[test]
fn a_river_falls_all_the_way_to_the_sea_or_another_river() {
    for text in [BALL, FLAT] {
        let recipe = with_rivers(text, 4);
        let rivers = each(&recipe);
        assert_eq!(rivers.len(), 4);
        let mut joined = 0;
        for (index, river) in rivers.iter().enumerate() {
            assert!(river.len() > 5, "{} bends", river.len());
            assert!(river.windows(2).all(|pair| pair[1].level <= pair[0].level + 1e-3), "water runs uphill");
            assert!(river.windows(2).all(|pair| pair[1].at.distance(pair[0].at) < 40.0), "there is a gap");
            let last = river.last().unwrap();
            let to_sea = (last.level - recipe.land.sea).abs() < 0.01;
            let to_river = rivers[..index]
                .iter()
                .flat_map(|other| other.iter())
                .any(|other| other.at.distance(last.at) < 1.0 && (other.level - last.level).abs() < 0.01);
            assert!(to_sea || to_river, "river {index} ends nowhere, at {}", last.level);
            joined += u32::from(to_river);
        }
        println!("{} bends, {joined} rivers run into another", recipe.bends.len());
    }
}

#[test]
fn there_is_water_in_the_bed_and_the_banks_hold_it() {
    for text in [BALL, FLAT] {
        let recipe = with_rivers(text, 3);
        let shell = Shell::new(recipe.clone());
        let (mut seen, mut leaks) = (0, 0);
        for river in each(&recipe) {
            for i in 2..river.len() - 2 {
                let bend = river[i];
                // At its mouth it is a part of the sea.
                if bend.level < recipe.land.sea + 1.0 {
                    continue;
                }
                seen += 1;
                let bed = ground_at(&shell, bend.at);
                let deep = bend.level - bed;
                assert!(
                    (bend.deep * 0.5..bend.deep * 1.5).contains(&deep),
                    "{deep} m deep instead of {}",
                    bend.deep
                );
                let water = shell.water_over(over(&shell, bend.at, bed + 0.1)).unwrap();
                assert!((water - deep + 0.1).abs() < 0.3, "{water} m of water where it is {deep} deep");
                assert!(shell.water_over(over(&shell, bend.at, bend.level + 1.0)).unwrap() < 0.0);
                for way in [1.0, -1.0] {
                    let bank = bend.at + side(&shell, river, i) * (way * f64::from(bend.wide * 0.5 + 1.2));
                    leaks += u32::from(ground_at(&shell, bank) < bend.level);
                    let dry = shell.water_over(over(&shell, bank, bend.level - 0.2));
                    leaks += u32::from(dry.is_some_and(|water| water > 0.0));
                }
            }
        }
        println!("{seen} bends, {leaks} of {} banks are too low", seen * 2);
        assert!(seen > 20, "only {seen}");
        // On the inside of a sharp bend, or where two rivers meet, one's bank is in the other.
        assert!(leaks * 12 <= seen * 2, "{leaks} of {} banks do not hold the water", seen * 2);
    }
}

/// People, shots and machines find the ground by asking for distances. One that is too large lets them through.
#[test]
fn nothing_falls_through_the_walls_of_a_valley() {
    // A gorge through land that is nearly level, where nothing else says that walls are near.
    let mut gorge = with_rivers(FLAT, 1);
    gorge.layers.truncate(1);
    gorge.layers[0].height = 2.0;
    for (i, bend) in gorge.bends.iter_mut().enumerate() {
        bend.level = -50.0 - i as f32 * 0.1;
    }
    gorge.land.sea = -1e6;
    for recipe in [with_rivers(BALL, 3), gorge] {
        falls_through_nothing(&recipe);
    }
}

fn falls_through_nothing(recipe: &Recipe) {
    let shell = Shell::new(recipe.clone());
    let mut random = Random::new(9);
    let mut close = 0;
    for case in 0..4000 {
        let bend = recipe.bends[(random.between(0.0, 1.0) * (recipe.bends.len() - 1) as f32) as usize];
        let mut part = |far: f32| random.between(-far, far);
        let near = bend.at + Vec3::new(part(45.0), part(45.0), part(45.0)).wide();
        let near = shell.first_surface(near);
        let at = near + shell.field().grid.up(near).wide() * f64::from(random.between(1.0, 60.0));
        let distance = shell.distance(at).0;
        // It started inside of a tree.
        if distance < 0.1 {
            continue;
        }
        let safe = distance * 0.8 - 0.06;
        close += u32::from(distance > 2.0);
        for _ in 0..60 {
            let mut part = || random.between(-1.0, 1.0);
            let way = Vec3::new(part(), part(), part()).direction_or(Vec3::Y);
            let there = shell.distance(at + (way * safe).wide()).0;
            assert!(there > 0.0, "case {case}: {distance} m free at {at:?}, but not towards {way:?}");
        }
    }
    assert!(close > 1000, "only {close} were in the air");
}

fn world(recipe: &Recipe) -> (World, Entity) {
    let mut world = World::new();
    world.register::<Spot>();
    world.register::<Place>();
    das_physics::register(&mut world);
    register(&mut world);
    world.tick = 1;
    let place =
        world.spawn((Spot::default(), Place { radius: recipe.land.radius.max(1.0), ..Place::default() }));
    recipe.put(&mut world, place);
    world.tick += 1;
    prepare(&mut world);
    (world, place)
}

/// The current takes along whoever does nothing, and goes the way the water falls.
#[test]
fn the_current_goes_down_the_river_and_is_slow_at_its_banks() {
    let recipe = with_rivers(BALL, 3);
    let shell = Shell::new(recipe.clone());
    for river in each(&recipe) {
        for i in 1..river.len() - 1 {
            let along = (river[i + 1].at - river[i - 1].at).narrow().direction_or(Vec3::X);
            let flow = shell.water_flow(over(&shell, river[i].at, river[i].level - 0.2));
            assert!(flow.dot(along) > 0.35 && flow.length() < 4.1, "{flow:?} at bend {i}");
            let bank = river[i].at + side(&shell, river, i) * f64::from(river[i].wide * 0.45);
            assert!(shell.water_flow(bank).length() < flow.length() * 0.8);
            let dry = river[i].at + side(&shell, river, i) * f64::from(river[i].wide * 0.5 + 3.0);
            let other =
                shell.water_over(over(&shell, dry, river[i].level - 0.2)).is_some_and(|over| over > 0.0);
            assert!(other || shell.water_flow(dry) == Vec3::ZERO);
        }
    }
}

#[test]
fn everyone_has_the_same_river() {
    let recipe = with_rivers(BALL, 3);
    assert_eq!(with_rivers(BALL, 3), recipe);
    let (world, place) = world(&recipe);
    assert_eq!(Recipe::of(&world, place).unwrap(), recipe, "what arrives is what was sent");
    let sent: Arc<Shell> = world.derived_before::<Lands>().unwrap().of(place).unwrap().clone();
    let own = Shell::new(recipe.clone());
    for bend in recipe.bends.iter().rev() {
        let at = over(&own, bend.at, bend.level + 0.5);
        assert_eq!(sent.distance(at).0.to_bits(), own.distance(at).0.to_bits());
        assert_eq!(sent.water_over(at), own.water_over(at));
    }
}

#[test]
fn nothing_grows_in_a_river() {
    let recipe = with_rivers(BALL, 3);
    let shell = Shell::new(recipe.clone());
    let cells = shell.field().grid.cells;
    let all: Vec<_> = (0..6).flat_map(|face| shell.grown(0, face, [0, 0], [cells, cells])).collect();
    assert!(all.len() > 1000);
    for grown in all {
        let zero = grown.up.wide() * 700.0;
        for bend in &recipe.bends {
            assert!(
                bend.at.distance(zero) > f64::from(bend.wide) * 0.5,
                "a tree stands in the water at {zero:?}"
            );
        }
    }
}

#[test]
fn mistakes_in_rivers_are_explained() {
    for (line, says) in [
        ("river wide 8", "needs the point where it starts"),
        ("river at 0 700", "needs a number"),
        ("river at 0 700 0 wide 500", "from 2 to 60"),
        ("river at 0 700 0 long 5", "long is not known here"),
        ("river at 0 700 0 falls 90", "from 2 to 40"),
        ("lake wide 50", "needs the point where its middle is"),
        ("lake at 0 700 0 wide 5", "from 10 to 1000"),
        ("lake at 0 700 0 falls 5", "falls is not known here"),
    ] {
        let problem = Recipe::read(&format!("{BALL}{line}")).unwrap_err();
        assert!(problem.contains(says), "{line}: {problem}");
    }
    let dry = BALL.replace("sea 0\n", "");
    let problem = Recipe::read(&format!("{dry}river at 0 700 0")).unwrap_err();
    assert!(problem.contains("river 1") && problem.contains("no way to the sea"), "{problem}");
    let problem = Recipe::read("wide 900\nsea 50\nmatter 1\nriver at 0 0 0").unwrap_err();
    assert!(problem.contains("starts in the sea"), "{problem}");
    // Nonsense from elsewhere is refused.
    let mut recipe = with_rivers(FLAT, 1);
    recipe.bends[1].at.x = f64::NAN;
    assert!(recipe.check().is_err());
}

#[test]
#[ignore = "budget: run in release by cargo xtask check"]
fn budget_rivers() {
    let start = Instant::now();
    let recipe = with_rivers(BALL, 4);
    println!("finding 4 rivers: {:.0} ms", start.elapsed().as_secs_f64() * 1e3);
    let bare = Shell::new(Recipe::read(BALL).unwrap());
    let shell = Shell::new(recipe.clone());
    let time = |shell: &Shell| {
        let mut least = f64::MAX;
        for _ in 0..5 {
            let start = Instant::now();
            for bend in &recipe.bends {
                let found = shell.field().grid.locate(bend.at);
                std::hint::black_box(shell.field().columns(
                    found.face,
                    [found.x as i32, found.y as i32],
                    1,
                    35,
                    35,
                ));
            }
            least = least.min(start.elapsed().as_secs_f64() * 1e6 / recipe.bends.len() as f64);
        }
        least
    };
    let (without, with) = (time(&bare), time(&shell));
    let start = Instant::now();
    for bend in &recipe.bends {
        std::hint::black_box(shell.water_over(bend.at));
    }
    let ask = start.elapsed().as_secs_f64() * 1e6 / recipe.bends.len() as f64;
    println!("a piece of land: {without:.0} us, and {with:.0} us with a river. How deep: {ask:.2} us");
    assert!(
        with < without * 1.6 && ask < 5.0,
        "over the budget of 60% more, and 5 us: {:.0}%, {ask:.2}",
        (with / without - 1.0) * 100.0
    );
}

/// A hollow high up with a lake, a river into it, and one out of it that falls to the sea.
const LAKES: &str = "
wide 900
seed 4
sea -4
hills scale 500 height 60 rough 0.4
hills scale 70 height 6
matter 1
grow 1 every 5 trunk 0.3 tall 8
";

fn with_lakes() -> Recipe {
    let bare = Shell::new(Recipe::read(LAKES).unwrap());
    let high = |x: f64, z: f64| ground_at(&bare, DVec3::new(x, 0.0, z));
    let spots = || (-6..=6).flat_map(|x| (-6..=6).map(move |z| (f64::from(x) * 50.0, f64::from(z) * 50.0)));
    let (x, z) = spots().max_by(|a, b| high(a.0, a.1).total_cmp(&high(b.0, b.1))).unwrap();
    let lines = format!("lake at {x} 0 {z} wide 90 deep 6\nriver at {x} 0 {z} wide 8 deep 1.5 falls 6\n");
    Recipe::read(&format!("{LAKES}{lines}")).unwrap()
}

#[test]
fn a_lake_is_level_and_its_shore_holds_it_except_where_its_river_leaves() {
    let recipe = with_lakes();
    let shell = Shell::new(recipe.clone());
    let all = each(&recipe);
    let (river, lake) = (all[0], all[1]);
    assert_eq!(lake.len(), 1, "a lake is one bend");
    let lake = lake[0];
    assert!((river[0].level - lake.level).abs() < 0.01, "its river starts at {} m", river[0].level);
    assert!((river.last().unwrap().level - recipe.land.sea).abs() < 0.01);
    let (mut shores, mut leaks) = (Vec::new(), 0);
    for i in 0..180 {
        let angle = i as f32 / 180.0 * std::f32::consts::TAU;
        let way = Vec3::new(das_math::cos(angle), 0.0, das_math::sin(angle)).wide();
        let mut shore = None;
        for step in 0..280 {
            let far = f64::from(step) * 0.25;
            let zero = lake.at + way * far;
            let over = shell.water_over(over(&shell, zero, lake.level - 0.1)).unwrap();
            let ground = ground_at(&shell, zero);
            if far < 36.0 {
                assert!((over - 0.1).abs() < 0.02, "{over} m of water {far} m from the middle");
                assert!(ground < lake.level - 0.3, "it is dry {far} m from the middle");
            }
            if shore.is_none() && ground > lake.level {
                shore = Some(far);
            }
        }
        match shore {
            Some(far) if far < 56.0 => shores.push(far),
            // Further out it is the bank of the river that leaves.
            _ => leaks += 1,
        }
    }
    let (least, most) = shores.iter().fold((f64::MAX, 0.0_f64), |(a, b), far| (a.min(*far), b.max(*far)));
    assert!(least > 38.0 && most - least > 3.0, "the shore is {least} to {most} m away");
    assert!((1..=14).contains(&leaks), "it is open towards {leaks} of 180 sides, and one river leaves");
    for grown in shell.grown(0, 0, [0, 0], [shell.field().grid.cells; 2]) {
        assert!(grown.foot.distance(lake.at + DVec3::Y * grown.foot.y) > 38.0, "a tree stands in the lake");
    }
}

#[test]
fn falls_drop_steeply_and_nobody_falls_through_them() {
    let recipe = with_lakes();
    let shell = Shell::new(recipe.clone());
    let river = each(&recipe)[0];
    assert!(river.windows(2).all(|pair| pair[1].level <= pair[0].level + 1e-3), "water runs uphill");
    let steep = |pair: &&[Bend]| {
        let down = pair[0].level - pair[1].level;
        down > 1.5 && down > pair[0].at.distance(pair[1].at) as f32 * 2.0
    };
    let falls: Vec<&[Bend]> = river.windows(2).filter(steep).collect();
    assert!(!falls.is_empty(), "no falls");
    let whole = river[0].level - recipe.land.sea;
    let down: f32 = falls.iter().map(|pair| pair[0].level - pair[1].level).sum();
    assert!(down > whole * 0.5, "only {down} m of {whole} m are falls");
    for pair in falls {
        // Right above and below the edge, from the middle nearly to the banks.
        let along = (pair[1].at - pair[0].at).direction_or(DVec3::X);
        let aside = along.cross(DVec3::Y);
        for part in [-0.45, -0.35, 0.0, 0.35, 0.45] {
            let aside = aside * (part * f64::from(pair[0].wide));
            let above =
                shell.water_over(over(&shell, pair[0].at - along * 1.5 + aside, pair[0].level)).unwrap();
            let below =
                shell.water_over(over(&shell, pair[1].at + along * 1.5 + aside, pair[1].level)).unwrap();
            assert!(above.abs() < 0.2 && below.abs() < 0.2, "worn away: {above} m above, {below} m below");
        }
    }
    falls_through_nothing(&recipe);
}

#[test]
fn a_river_from_higher_up_runs_into_a_lake() {
    let bare = Shell::new(Recipe::read(LAKES).unwrap());
    let high = |at: DVec3| ground_at(&bare, at);
    let mut found = 0;
    for (x, z) in (-5..=5).flat_map(|x| (-5..=5).map(move |z| (f64::from(x) * 60.0, f64::from(z) * 60.0))) {
        let lake = DVec3::new(x, 0.0, z);
        // From the highest point around it.
        let around = (0..24).map(|i| {
            let angle = i as f32 / 24.0 * std::f32::consts::TAU;
            lake + Vec3::new(das_math::cos(angle), 0.0, das_math::sin(angle)).wide() * 110.0
        });
        let spring = around.max_by(|a, b| high(*a).total_cmp(&high(*b))).unwrap();
        if high(spring) < high(lake) + 8.0 {
            continue;
        }
        let lines = format!(
            "lake at {x} 0 {z} wide 70 deep 5\nriver at {} 0 {} wide 7 deep 1.4 falls 4\n",
            spring.x, spring.z
        );
        // Some hollows are below the sea.
        let Ok(recipe) = Recipe::read(&format!("{LAKES}{lines}")) else { continue };
        let all = each(&recipe);
        let (river, lake) = (all[0], all[1][0]);
        let last = river.last().unwrap();
        if last.at.distance(lake.at) > 40.0 {
            // Another way to the sea was lower.
            continue;
        }
        found += 1;
        assert!((last.level - lake.level).abs() < 0.01, "it ends {} m above it", last.level - lake.level);
        assert!(river.windows(2).all(|pair| pair[1].level <= pair[0].level + 1e-3), "water runs uphill");
        // No bank lies across its mouth: there is water all the way in.
        let shell = Shell::new(recipe.clone());
        for pair in river.windows(2) {
            for part in 0..5 {
                let part = f64::from(part) / 5.0;
                let at = pair[0].at + (pair[1].at - pair[0].at) * part;
                let level = pair[0].level + (pair[1].level - pair[0].level) * part as f32;
                let bed = ground_at(&shell, at);
                assert!(bed < level, "the bed is {} m above the water at {at:?}", bed - level);
            }
        }
    }
    assert!(found >= 3, "only {found} rivers ran into a lake");
}
