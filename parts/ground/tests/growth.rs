//! Trees and stones that both sides work out by themselves.

use das_entity::{Entity, World};
use das_ground::{
    FORMS, Fallen, Field, Fit, Grown, Lands, Recipe, Scans, Shell, dig, fell, prepare, register, rot, topple,
    topple_around,
};
use das_math::{DVec3, Random, Vec3, cos, sin};
use das_physics::{Form, Ground, Space, What, layer};
use das_place::{Place, Spot};
use std::sync::Arc;
use std::time::Instant;

const WOODS: &str = "
radius 500
seed 3
bend scale 200 height 20
hills scale 180 height 20 rough 0.45
caves scale 60 height 3 depth 30 share 0.5
matter 1
matter 2 slope 0 32 below -5 1.5
grow 1 on 2 every 6 share 0.6 parts 120 slope 25 size 0.7 1.4 trunk 0.24 tall 7
grow 2 every 9 share 0.5 parts 50 slope 40 size 0.4 1.6 trunk 0.9 tall 1.3
grow 3 on 2 every 2 share 0.5 parts 30 tall 0.5
";

fn without_growth() -> String {
    WOODS.lines().filter(|line| !line.starts_with("grow")).map(|line| format!("{line}\n")).collect()
}

fn world(recipe: &str) -> (World, Entity) {
    let mut world = World::new();
    world.register::<Spot>();
    world.register::<Place>();
    das_physics::register(&mut world);
    das_forces::register(&mut world);
    register(&mut world);
    world.tick = 1;
    let recipe = Recipe::read(recipe).unwrap();
    let place =
        Place { pull: 9.8, radius: recipe.land.radius.max(1.0), gravity: Vec3::ZERO, ..Place::default() };
    let place = world.spawn((Spot::default(), place));
    recipe.put(&mut world, place);
    tick(&mut world);
    (world, place)
}

fn tick(world: &mut World) {
    world.tick += 1;
    prepare(world);
    world.refresh_all();
}

fn shell(world: &mut World, place: Entity) -> Arc<Shell> {
    world.derived::<Lands>().of(place).unwrap().clone()
}

/// Everything that grows on a land.
fn all(shell: &Shell) -> Vec<Grown> {
    let field = shell.field();
    let mut found = Vec::new();
    for which in 0..field.recipe().growths.len() {
        for face in 0..field.grid.faces() {
            found.extend(shell.grown(which, face, [0, 0], [field.grid.cells; 2]));
        }
    }
    found
}

/// How far a point is from the solid part of a tree, worked out the slow way.
fn from_stem(field: &Field, grown: &Grown, at: DVec3) -> f32 {
    let growth = &field.recipe().growths[usize::from(grown.which)];
    let radius = growth.trunk * grown.size;
    let tall = (growth.tall * grown.size - radius).max(0.0);
    let line = (0..=200).map(|i| grown.foot + grown.up.wide() * f64::from(tall * i as f32 / 200.0));
    line.map(|point| point.distance(at) as f32 - radius).fold(f32::MAX, f32::min)
}

#[test]
fn a_thing_belongs_to_one_square_whoever_asks() {
    let field = Field::new(Recipe::read(WOODS).unwrap());
    let cells = field.grid.cells;
    for which in 0..3 {
        for (face, wide) in [(0_u8, 64), (3, 96), (5, 32)] {
            let whole = field.grown(which, face, [cells - wide, 0], [cells, wide]);
            let mut parts = Vec::new();
            for y in 0..4 {
                for x in 0..4 {
                    let (step, low) = (wide / 4, cells - wide);
                    let first = [low + x * step, y * step];
                    parts.extend(field.grown(which, face, first, first.map(|at| at + step)));
                }
            }
            let key = |grown: &Grown| (grown.foot.x.to_bits(), grown.foot.z.to_bits());
            let mut whole_keys: Vec<_> = whole.iter().map(key).collect();
            let mut part_keys: Vec<_> = parts.iter().map(key).collect();
            whole_keys.sort_unstable();
            part_keys.sort_unstable();
            assert_eq!(whole_keys, part_keys, "line {which} on face {face}");
        }
    }
    let everything = all(&Shell::new(field.recipe().clone()));
    let count = |number| everything.iter().filter(|grown| grown.number == number).count();
    println!("{} trees, {} stones and {} bushes", count(1), count(2), count(3));
    assert!(count(1) > 8000 && count(2) > 4000 && count(3) > 60_000);
}

#[test]
fn trees_stand_on_the_ground_where_they_like_it() {
    let bare = without_growth();
    let (woods, bare) = (Shell::new(Recipe::read(WOODS).unwrap()), Shell::new(Recipe::read(&bare).unwrap()));
    let field = woods.field();
    let (mut seen, mut elsewhere) = (0, 0);
    for face in 0..6 {
        for grown in field.grown(0, face, [400, 300], [600, 500]) {
            let (far, normal) = bare.distance(grown.foot);
            assert!(far.abs() < 0.12, "{far} m from the ground at {:?}", grown.foot);
            let deeper = bare.distance(grown.foot - grown.up.wide() * 0.8).0;
            assert!(deeper < -0.2, "it stands over a cave: {deeper} m at {:?}", grown.foot);
            assert!(normal.dot(grown.up) > cos(30.0_f32.to_radians()), "too steep at {:?}", grown.foot);
            assert!((0.7..=1.4).contains(&grown.size) && (grown.up.length() - 1.0).abs() < 1e-5);
            elsewhere += u32::from(bare.matter_at(grown.foot) != 2);
            seen += 1;
        }
    }
    assert!(seen > 500, "only {seen} trees");
    // The border between two matters is soft, so a few stand on the other side of it.
    assert!(elsewhere * 10 < seen, "{elsewhere} of {seen} are not on soil");
}

#[test]
fn a_log_lies_on_the_ground_and_is_solid_from_end_to_end() {
    let logs = "\ngrow 4 every 11 share 0.6 parts 60 slope 24 size 0.8 1.5 trunk 0.2 tall 0.4 long 4\n";
    let bare = Shell::new(Recipe::read(&without_growth()).unwrap());
    let woods = Shell::new(Recipe::read(&(without_growth() + logs)).unwrap());
    let field = woods.field();
    let (mut seen, mut aslant, mut felt) = (0, 0, 0);
    for face in 0..6 {
        let logs = field.grown(0, face, [200, 200], [600, 600]);
        for log in &logs {
            let along = log.stands().turn(Vec3::X).wide();
            let (half, radius) = (f64::from(2.0 * log.size), 0.2 * log.size);
            // Two that cross are felt together.
            let alone = logs.iter().filter(|other| other.foot.distance(log.foot) < 8.0).count() == 1;
            // Bumps in the ground may hide a part of it, and so its ends are looked at from the open side.
            let mut high = Vec::new();
            for part in [-0.9, -0.45, 0.0, 0.45, 0.9] {
                let on = log.foot + along * (half * part);
                high.push(bare.distance(on).0);
                let above = on + log.up.wide() * f64::from(radius * 2.7);
                let (free, now) = (bare.distance(above).0, woods.distance(above).0);
                if free > radius && alone {
                    assert!((now - radius).abs() < 0.05, "{now} m from a log that is {radius} m away");
                    felt += 1;
                }
            }
            // As long as a tree is tall, it would be felt up there.
            let up = log.foot + log.up.wide() * 2.5;
            assert!(woods.distance(up).0 > 1.0, "a log stands up at {:?}", log.foot);
            // Past its end there is nothing, unless another one lies there.
            let past = log.foot + along * (half + 1.0) + log.up.wide() * 0.6;
            let near = logs.iter().filter(|other| other.foot.distance(past) < 6.0).count();
            if near == 1 && bare.distance(past).0 > 0.4 {
                assert!(woods.distance(past).0 > 0.35, "it is longer than it looks");
            }
            // It follows the slope. One end on a bump is fine.
            let off = high.iter().map(|far| far.abs()).sum::<f32>() / 5.0;
            aslant += u32::from(off > 0.4);
            seen += 1;
        }
    }
    println!("{seen} logs, {felt} points felt, {aslant} hang in the air or are buried");
    assert!(seen > 300 && felt > 1000 && aslant * 20 < seen);
}

#[test]
fn a_trunk_is_felt_from_every_side_and_never_missed() {
    let woods = Shell::new(Recipe::read(WOODS).unwrap());
    let bare = Shell::new(Recipe::read(&without_growth()).unwrap());
    let field = woods.field();
    let solid: Vec<Grown> = all(&woods).into_iter().filter(|grown| grown.number != 3).collect();
    let mut random = Random::new(5);
    let half = f64::from(field.grid.cells) * 0.5;
    // Close to where two and three squares meet as well, because their cells do not go on there.
    let near_edge: Vec<&Grown> = solid
        .iter()
        .filter(|grown| {
            let there = field.grid.locate(grown.foot);
            half - (there.x - half).abs() < 12.0 || half - (there.y - half).abs() < 12.0
        })
        .collect();
    assert!(near_edge.len() > 100, "only {} at the edges", near_edge.len());
    let (mut exact, mut far_off) = (0, 0);
    for case in 0..9000 {
        let grown = if case % 2 == 0 {
            near_edge[random.below(near_edge.len() as u32) as usize]
        } else {
            &solid[random.below(solid.len() as u32) as usize]
        };
        let reach = if case % 3 == 0 { 9.0 } else { 1.5 };
        let side = Vec3::new(random.between(-1.0, 1.0), random.between(-1.0, 1.0), random.between(-1.0, 1.0));
        let at = grown.foot + (grown.up * random.between(0.0, 9.0) + side * reach).wide();
        let near = solid.iter().filter(|other| other.foot.distance(at) < 30.0);
        let stem = near.map(|other| from_stem(field, other, at)).fold(f32::MAX, f32::min);
        let (far, way) = woods.distance(at);
        assert!(far <= stem.max(0.0) + 0.03, "case {case}: said {far} m, but a trunk is {stem} m away");
        if stem < 1.0 && bare.distance(at).0 > stem + 0.1 {
            assert!((far - stem).abs() < 0.03, "case {case}: said {far} m, and it is {stem}");
            // One step back along the way out leads to the bark.
            let bark = at - (way * far).wide();
            let left = near_stem(field, &solid, bark);
            assert!(left.abs() < 0.05, "case {case}: {left} m from the bark");
            exact += 1;
        }
        far_off += u32::from(far > 4.0);
    }
    assert!(exact > 1500 && far_off > 50, "{exact} close to a trunk, {far_off} in the open");
}

fn near_stem(field: &Field, solid: &[Grown], at: DVec3) -> f32 {
    let near = solid.iter().filter(|other| other.foot.distance(at) < 20.0);
    near.map(|other| from_stem(field, other, at)).fold(f32::MAX, f32::min)
}

#[test]
fn shots_and_balls_hit_trunks() {
    let (mut world, place) = world(WOODS);
    let land = shell(&mut world, place);
    let trees: Vec<Grown> = land.grown(0, 2, [100, 100], [1500, 1500]);
    let space = world.derived::<Space>();
    let mut hits = 0;
    for (i, tree) in trees.iter().enumerate().take(700) {
        let side = tree.up.cross(Vec3::X).direction_or(Vec3::Z);
        let side = side * cos(i as f32) + tree.up.cross(side) * sin(i as f32);
        let middle = tree.foot + tree.up.wide() * 2.0;
        let from = middle + side.wide() * 2.5;
        // Something else may be in between.
        if land.distance(from).0 < 0.3 {
            continue;
        }
        let what = What::layers(layer::SOLID);
        let start = Spot { at: from, place, ..Spot::default() };
        let hit = space.ray(&world, &start, -side * 5.0, what).expect("the ray went through the trunk");
        let gone = hit.part * 5.0;
        assert!(gone < 2.5 - 0.24 * tree.size + 0.05, "{gone} m to tree {i}");
        let ball = space.sweep(&world, Form::ball(0.2), &start, -side * 5.0, what);
        assert!(ball.is_some_and(|ball| ball.part * 5.0 < gone + 0.01), "a ball flew through tree {i}");
        hits += 1;
        if gone > 2.0 {
            assert_eq!(
                land.nearest_grown(from - (side * gone).wide(), 0.1).map(|grown| grown.foot),
                Some(tree.foot)
            );
        }
    }
    assert!(hits > 150, "only {hits} trees were free on one side");
}

#[test]
fn what_was_felled_or_dug_away_is_gone_for_everyone() {
    let (mut world, place) = world(WOODS);
    let land = shell(&mut world, place);
    let trees: Vec<Grown> = land.grown(0, 1, [200, 200], [500, 500]);
    let bushes: Vec<Grown> = land.grown(2, 1, [200, 200], [300, 300]);
    let (one, other, bush) = (trees[3], trees[30], bushes[7]);
    let trunk = |grown: &Grown| grown.foot + grown.up.wide() * 3.0;
    assert!(land.distance(trunk(&one)).0 < 0.0 && land.distance(trunk(&other)).0 < 0.0);
    // By something close to its bark, as a shot would.
    let hit = trunk(&one) + one.up.cross(Vec3::X).direction_or(Vec3::Z).wide() * 0.4;
    assert_eq!(fell(&mut world, place, hit, 0.5).unwrap(), Some(one));
    assert_eq!(fell(&mut world, place, hit, 0.01).unwrap(), None, "it was felled twice in one tick");
    assert_eq!(fell(&mut world, place, bush.foot, 0.2).unwrap(), Some(bush));
    dig(&mut world, place, other.foot, 1.5).unwrap();
    let before = land.first_surface(one.foot);
    tick(&mut world);
    let land = shell(&mut world, place);
    assert!(land.distance(trunk(&one)).0 > 0.2, "something is still there");
    assert!(land.distance(trunk(&other)).0 > 0.2, "a tree hangs over the hole");
    let left = land.grown(0, 1, [200, 200], [500, 500]);
    assert_eq!(left.len(), trees.len() - 2);
    assert!(!left.contains(&one) && !left.contains(&other));
    assert_eq!(land.grown(2, 1, [200, 200], [300, 300]).iter().filter(|left| **left == bush).count(), 0);
    // The ground under it is whole.
    assert!(before.distance(land.first_surface(one.foot)) < 1e-9);
    assert!(land.distance(one.foot).0.abs() < 0.12 && land.distance(one.foot - one.up.wide()).0 < -0.5);
    assert_eq!(land.nearest_grown(hit, 0.5), None);

    // A browser that hears of it later works out the same.
    let recipe = Recipe::of(&world, place).unwrap();
    let mut late = World::new();
    late.register::<Spot>();
    late.register::<Place>();
    das_physics::register(&mut late);
    register(&mut late);
    late.tick = 1;
    let there = late.spawn((Spot::default(), Place::default()));
    recipe.put(&mut late, there);
    let holders: Vec<Entity> = world.view::<&das_ground::Region>().map(|(holder, _)| holder).collect();
    for holder in holders {
        let region = *world.get::<das_ground::Region>(holder).unwrap();
        let spot = Spot { place: there, ..*world.get::<Spot>(holder).unwrap() };
        let copy = late.spawn((region, spot));
        late.list_set(copy, world.list::<das_ground::Stroke>(holder));
    }
    tick(&mut late);
    let late = shell(&mut late, there);
    let mut random = Random::new(8);
    for _ in 0..2000 {
        let near = if random.below(2) == 0 { one } else { other };
        let side = Vec3::new(random.between(-6.0, 6.0), random.between(-6.0, 6.0), random.between(-6.0, 6.0));
        let at = near.foot + side.wide();
        assert_eq!(late.distance(at), land.distance(at));
    }
}

#[test]
fn mistakes_in_growth_are_explained() {
    for (line, says) in [
        ("grow", "grow needs a number"),
        ("grow 1 on 7", "there is no such matter"),
        ("grow 1 every 0.2", "every of grow 1 is 0.2, and must be from 1.5"),
        ("grow 1 size 2 1", "the second size of grow 1"),
        ("grow 1 leaves 3", "leaves is not known here. Use on, every"),
        ("grow 1 trunk 9", "trunk of grow 1"),
    ] {
        let problem = Recipe::read(&format!("radius 500\nmatter 1\n{line}")).unwrap_err();
        assert!(problem.contains(says), "{line}: {problem}");
    }
}

#[test]
#[ignore = "budget"]
fn budget_growth() {
    let least = |times: usize, work: &mut dyn FnMut(usize)| {
        let mut least = f64::MAX;
        for run in 0..times {
            let start = Instant::now();
            work(run);
            least = least.min(start.elapsed().as_secs_f64() * 1e6);
        }
        least
    };
    let bare = without_growth();
    let (woods, bare) = (Shell::new(Recipe::read(WOODS).unwrap()), Shell::new(Recipe::read(&bare).unwrap()));
    let trees = woods.grown(0, 0, [200, 200], [900, 900]);
    let at = |i: usize| trees[i % trees.len()].foot + trees[i % trees.len()].up.cross(Vec3::X).wide() * 1.5;
    let new = |shell: &Shell| {
        least(200, &mut |run| {
            std::hint::black_box(shell.distance(at(run * 7)));
        })
    };
    // Trees are kept once they are found, so this is a land that nobody asked before.
    let (new_woods, new_bare) = (new(&Shell::new(Recipe::read(WOODS).unwrap())), new(&bare));
    let ask = |shell: &Shell| {
        let point = at(7);
        least(50, &mut |_| {
            (0..1000).for_each(|i| {
                std::hint::black_box(shell.distance(point + DVec3::Y * (f64::from(i) * 1e-3)));
            });
        }) / 1000.0
    };
    let (ask_woods, ask_bare) = (ask(&woods), ask(&bare));
    let fresh: Vec<Shell> = (0..100).map(|_| Shell::new(Recipe::read(WOODS).unwrap())).collect();
    let square = least(100, &mut |run| {
        let first = [run as i32 % 20 * 64, 320];
        for which in 0..2 {
            std::hint::black_box(fresh[run].grown(which, 0, first, first.map(|at| at + 64)));
        }
    });
    // The same among stones of 24 boxes each, which is what the importer makes.
    let mut solids = "stone\n  from -1 0 -1 to 1 1.5 1\n".to_owned();
    for i in 0..24 {
        let x = (i % 6) as f32 * 0.3 - 0.75;
        let y = (i / 6) as f32 * 0.35 + 0.2;
        solids += &format!("  box at {x} {y} {} size 0.3 0.35 {}\n", x * 0.2, 1.6 - y * 0.6);
    }
    let text = format!("{WOODS}import 2 stone\n");
    let scans = Scans::read(&[&text], &solids).unwrap();
    let scanned = Shell::of(Field::with(Recipe::read(&text).unwrap(), Some(&scans)));
    let stones = scanned.grown(1, 0, [200, 200], [900, 900]);
    let ask_stones = least(50, &mut |_| {
        for i in 0..1000 {
            let stone = &stones[i % 8];
            let side = stone.up.cross(Vec3::X).wide() * (0.9 + i as f64 * 2e-4);
            std::hint::black_box(scanned.distance(stone.foot + side + stone.up.wide() * 0.5));
        }
    }) / 1000.0;
    println!("right next to scanned stones: {ask_stones:.2} us to ask");
    assert!(ask_stones < 1.0, "over 1 us next to a scanned stone");
    println!(
        "growth: {new_woods:.0} us for 4 m of new land and {new_bare:.0} without, {ask_woods:.2} us to ask and {ask_bare:.2} without, {square:.0} us for what stands on 32 m"
    );
    assert!(
        new_woods < new_bare + 150.0 && ask_woods < 0.5 && square < 300.0,
        "over 150 more, 0.5 and 300 us"
    );
}

/// The first tree of a land that has room around it.
fn a_tree(world: &mut World, place: Entity) -> Grown {
    let shell = shell(world, place);
    let alone = |tree: &&Grown| {
        let near = |other: &Grown| other.which < 2 && other.foot.distance(tree.foot) < 11.0;
        tree.which == 0
            && tree.size > 0.9
            && shell_all(&shell).iter().filter(|other| near(other)).count() == 1
    };
    *all(&shell).iter().find(alone).expect("a tree that stands alone")
}

fn shell_all(shell: &Shell) -> &'static Vec<Grown> {
    static ALL: std::sync::OnceLock<Vec<Grown>> = std::sync::OnceLock::new();
    ALL.get_or_init(|| all(shell))
}

#[test]
fn a_tree_falls_over_the_way_it_is_pushed_and_comes_to_rest() {
    let (mut world, place) = world(WOODS);
    let tree = a_tree(&mut world, place);
    let way = tree.up.cross(Vec3::X).direction_or(Vec3::Z);
    // Not from a light push.
    assert_eq!(topple(&mut world, place, tree.foot, 0.5, way * 3.0, 100.0), Ok(None));
    let trunk = topple(&mut world, place, tree.foot, 0.5, way * 3.0, 1e6).unwrap().unwrap();
    assert_eq!(world.get::<Fallen>(trunk).unwrap().form, tree.form);
    let start = *world.get::<Spot>(trunk).unwrap();
    for _ in 0..60 * 8 {
        world.tick += 1;
        prepare(&mut world);
        das_forces::step(&mut world, 1.0 / 60.0);
        rot(&mut world, 1.0 / 60.0);
    }
    let end = *world.get::<Spot>(trunk).unwrap();
    let along = end.turn.turn(Vec3::Y);
    let shell = shell(&mut world, place);
    let above = shell.above_first(end.at);
    println!(
        "it lies {:.0} degrees from upright, its middle {above:.2} m over the ground",
        das_math::acos(along.dot(tree.up)).to_degrees()
    );
    assert!(along.dot(tree.up) < 0.5 && along.dot(way) > 0.5, "it should lie: {along:?}");
    assert!((-0.3..2.5).contains(&above), "its middle is {above} m over the ground");
    assert!(start.at.distance(end.at) < 12.0, "it went {} m", start.at.distance(end.at));
    assert!(
        shell.nearest_grown(tree.foot, 0.3).is_none_or(|other| other.which != 0),
        "it still stands there"
    );
    for _ in 0..60 * 90 {
        rot(&mut world, 1.0 / 60.0);
    }
    assert!(!world.is_alive(trunk), "it should be gone after a while");
}

#[test]
fn an_explosion_takes_every_tree_around_it_and_no_stone() {
    let (mut world, place) = world(WOODS);
    let standing = shell(&mut world, place);
    let stones = |tree: &&Grown| {
        let near = |one: &Grown| one.foot.distance(tree.foot) < 12.0;
        tree.which == 0 && shell_all(&standing).iter().filter(|one| one.which == 1 && near(one)).count() > 1
    };
    let tree = *shell_all(&standing).iter().find(stones).expect("a tree among stones");
    let near = |world: &mut World, which: u16| {
        let shell = shell(world, place);
        shell_all(&shell)
            .iter()
            .filter(|one| one.which == which && one.foot.distance(tree.foot) < 14.0)
            .filter(|one| shell.nearest_grown(one.foot, 0.05).is_some_and(|there| there.foot == one.foot))
            .count()
    };
    let before = (near(&mut world, 0), near(&mut world, 1));
    let fell = topple_around(&mut world, place, tree.foot, 14.5, 1e9, 60);
    tick(&mut world);
    let after = (near(&mut world, 0), near(&mut world, 1));
    println!("trees and stones: {before:?}, then {after:?}. {fell} fell");
    assert!(before.0 >= 2 && before.1 >= 2 && fell >= before.0, "{fell} of {} fell", before.0);
    assert_eq!(after, (0, before.1));
}

#[test]
fn nothing_solid_grows_where_room_was_made() {
    let text = format!("{WOODS}\nflat at 0 500 0 reach 100 height 5\n");
    let (mut world, place) = world(&text);
    let shell = shell(&mut world, place);
    let middle = DVec3::new(0.0, 500.0, 0.0);
    let near = all(&shell).iter().filter(|one| one.which < 2 && one.foot.distance(middle) < 40.0).count();
    let further = all(&shell).iter().filter(|one| one.which < 2 && one.foot.distance(middle) < 100.0).count();
    assert!(near == 0 && further > 20, "{near} near the middle, {further} around it");
    // Bushes do, unless it is bare. Further out it changes nothing.
    let bushes = |shell: &Shell, from: f64, to: f64| {
        let far = |one: &Grown| (from..to).contains(&one.foot.distance(middle));
        all(shell).iter().filter(|one| one.which == 2 && far(one)).count()
    };
    let bare = Shell::new(Recipe::read(&text.replace("reach 100", "reach 100 bare 50")).unwrap());
    let (under, still) = (bushes(&shell, 0.0, 50.0), bushes(&bare, 0.0, 50.0));
    assert!(under > 20 && still == 0, "{under} bushes, and {still} where it is bare");
    assert_eq!(bushes(&shell, 50.0, 150.0), bushes(&bare, 50.0, 150.0));
    let hills = Recipe::read("hills height 10 bare 5").unwrap_err();
    assert!(hills.contains("only flat"), "{hills}");
}

/// A slab with a tower on one end, and a low flat one.
const SOLIDS: &str = "
tower
  from -1 0 -0.5 to 1.02 2 0.5
  box at 0 0.25 0 size 2 0.5 1
  box at 0.75 1.25 0 size 0.5 1.5 1
slab
  from -2 0 -1 to 2 0.8 1
  box at 0 0.4 0 size 4 0.8 2
";

#[test]
fn an_imported_stone_is_solid_exactly_where_it_is_drawn() {
    let text = format!("{WOODS}import 2 color 0.9 0.9 0.9 tower slab // scans\n");
    let recipe = Recipe::read(&text).unwrap();
    let growth = recipe.growths[1];
    let scans = Scans::read(&[&text], SOLIDS).unwrap();
    let shell = Shell::of(Field::with(recipe.clone(), Some(&scans)));
    let posts = Shell::new(recipe);
    let bare = Shell::new(Recipe::read(&without_growth()).unwrap());
    let solid: Vec<Grown> = all(&shell).into_iter().filter(|grown| grown.number != 3).collect();
    assert_eq!(solid.len(), all(&posts).iter().filter(|grown| grown.number != 3).count());
    let stones: Vec<Grown> = solid.iter().filter(|grown| grown.number == 2).copied().collect();
    // The corners of the models and their boxes, and where the picture puts such a point.
    let v = |x, y, z| Vec3::new(x, y, z);
    let models = [
        (
            v(-1.0, 0.0, -0.5),
            v(1.02, 2.0, 0.5),
            vec![(v(0.0, 0.25, 0.0), v(1.0, 0.25, 0.5)), (v(0.75, 1.25, 0.0), v(0.25, 0.75, 0.5))],
        ),
        (v(-2.0, 0.0, -1.0), v(2.0, 0.8, 1.0), vec![(v(0.0, 0.4, 0.0), v(2.0, 0.4, 1.0))]),
    ];
    let slowly = |stone: &Grown, at: DVec3| -> f32 {
        let (low, high, boxes) = &models[(stone.form % FORMS) as usize % 2];
        let fit = Fit::new(&growth, *low, *high);
        let size = fit.size * stone.size;
        let here =
            (stone.stands() * fit.turn).inverse().turn((at - stone.foot).narrow()) * (1.0 / size) + fit.foot;
        let each = boxes
            .iter()
            .map(|(middle, half)| ((here - *middle).abs() - *half).max(Vec3::ZERO).length() * size);
        each.fold(f32::MAX, f32::min)
    };
    let mut random = Random::new(8);
    let (mut near, mut changed) = (0, 0);
    for case in 0..9000 {
        let stone = &stones[random.below(stones.len() as u32) as usize];
        let mut side = |most: f32| random.between(-most, most);
        let at = stone.foot + v(side(2.5), side(2.5), side(2.5)).wide() + stone.up.wide();
        let ground = bare.distance(at).0;
        let others = solid.iter().filter(|other| other.foot.distance(at) < 30.0);
        let right = others.map(|other| {
            if other.number == 2 { slowly(other, at) } else { from_stem(shell.field(), other, at) }
        });
        let right = right.fold(f32::MAX, f32::min);
        let (far, way) = shell.distance(at);
        assert!(far <= right + 0.03, "case {case}: said {far} m, and a stone is {right} m away");
        if right > 0.0 && right < 0.9 && ground > right + 0.1 {
            assert!((far - right).abs() < 0.03, "case {case}: said {far} m, and it is {right}");
            let surface = shell.distance(at - (way * far).wide()).0;
            assert!(surface.abs() < 0.05, "case {case}: the way out leads {surface} m past it");
            near += 1;
            changed += u32::from((posts.distance(at).0 - far).abs() > 0.1);
        }
    }
    assert!(near > 800 && changed > near / 3, "{near} close to a stone, {changed} not where a post would be");
}
