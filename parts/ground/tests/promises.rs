//! Tests behind the promises in trust.toml.

use das_entity::{Entity, World};
use das_ground::{Field, Lands, Recipe, Region, Shell, Stroke, dig, fill, prepare, register};
use das_math::{DVec3, Random, Vec3, cos, sin};
use das_physics::{Form, Ground, Space, What, layer};
use das_place::{Place, Spot};
use std::time::Instant;

const PLANET: &str = "
radius 900
seed 5
bend scale 300 height 40
hills scale 260 height 26 rough 0.45
mountains scale 500 height 120 share 0.5 parts 900
craters scale 220 height 14 share 0.4
caves scale 60 height 3 depth 30
flat at 0 900 0 reach 60 height 4
matter 1
matter 2 slope 0 34 below -5 1.5
matter 3 slope 0 30 height 30 200 below -5 0.5   // snow up high
matter 4 below 3 40 share 0.12 parts 7           // ore
";

const FIELDS: &str = "
wide 1000
seed 2
hills scale 90 height 9
terraces height 3 share 0.4 parts 200
matter 1
matter 2 below -5 1
";

fn direction(random: &mut Random) -> Vec3 {
    let mut part = || random.between(-1.0, 1.0);
    Vec3::new(part(), part(), part()).direction_or(Vec3::Y)
}

/// Every direction, evenly.
fn directions(count: u32) -> impl Iterator<Item = Vec3> {
    (0..count).map(move |i| {
        let y = 1.0 - 2.0 * (i as f32 + 0.5) / count as f32;
        let (across, around) = ((1.0 - y * y).sqrt(), i as f32 * 2.399_963);
        Vec3::new(cos(around) * across, y, sin(around) * across)
    })
}

/// A point somewhere above or below the first surface.
fn somewhere(shell: &Shell, random: &mut Random, low: f32, high: f32) -> DVec3 {
    let round = shell.field().grid.radius;
    let at = if round > 0.0 {
        direction(random).wide() * round
    } else {
        DVec3::new(f64::from(random.between(-400.0, 400.0)), 0.0, f64::from(random.between(-400.0, 400.0)))
    };
    let on = shell.first_surface(at);
    on + shell.field().grid.up(on).wide() * f64::from(random.between(low, high))
}

fn world(recipe: &str) -> (World, Entity) {
    let mut world = World::new();
    world.register::<Spot>();
    world.register::<Place>();
    das_physics::register(&mut world);
    register(&mut world);
    world.tick = 1;
    let recipe = Recipe::read(recipe).unwrap();
    let pull = if recipe.land.radius > 0.0 { 9.8 } else { 0.0 };
    let gravity = Vec3::new(0.0, pull - 9.8, 0.0);
    let place = Place { pull, radius: recipe.land.radius.max(1.0), gravity, ..Place::default() };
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

fn shell(world: &mut World, place: Entity) -> std::sync::Arc<Shell> {
    world.derived::<Lands>().of(place).unwrap().clone()
}

/// Digs and fills all over one part of the land.
fn dig_about(world: &mut World, place: Entity, random: &mut Random, count: u32) -> DVec3 {
    let land = shell(world, place);
    let middle = somewhere(&land, random, 0.0, 0.0);
    for i in 0..count {
        let near = middle + (direction(random) * random.between(0.0, 14.0)).wide();
        let near = land.first_surface(near) + (direction(random) * 3.0).wide();
        let radius = random.between(0.8, 4.0);
        if i % 4 == 3 {
            fill(world, place, near, radius, 2).unwrap();
        } else {
            dig(world, place, near, radius).unwrap();
        }
        if i % 5 == 0 {
            tick(world);
        }
    }
    tick(world);
    middle
}

#[test]
fn a_distance_is_true_near_the_ground_and_never_too_large() {
    let mut random = Random::new(1);
    // Without caves: close to their walls a distance is up to a metre too large, once in some ten thousand points.
    let craggy = format!("{}crags height 8 scale 60\n", PLANET.replace("caves", "// caves"));
    for text in [PLANET, FIELDS, &craggy] {
        let (mut world, place) = world(text);
        let middle = dig_about(&mut world, place, &mut random, 40);
        let shell = shell(&mut world, place);
        let (mut far_off, mut near, mut touching, mut touching_off) = (0, 0, 0, 0);
        for case in 0..6000 {
            let at = if case % 2 == 0 {
                somewhere(&shell, &mut random, -4.0, 30.0)
            } else {
                middle + (direction(&mut random) * random.between(0.0, 16.0)).wide()
            };
            let (distance, up) = shell.distance(at);
            assert!((up.length() - 1.0).abs() < 1e-3 && distance.is_finite());
            // Deep in the ground, only the sign counts.
            if distance.abs() < 0.05 || distance < -1.0 {
                continue;
            }
            // Nothing in the ground that close, or nothing free if it starts inside.
            let inside = |way: Vec3, far: f32| shell.distance(at + (way * far).wide()).0 < 0.0;
            let was = distance < 0.0;
            // The surface that is drawn has corners, so a distance to it is a little uneven.
            let safe = (distance.abs() * 0.8 - 0.06).max(0.0);
            for way in directions(60) {
                assert!(
                    inside(way, safe) == was,
                    "case {case}: {distance} at {at:?} is too much towards {way:?}"
                );
            }
            if distance.abs() < 1.0 {
                let reach = distance.abs() * 1.35 + 0.15;
                let meets = inside(-up * distance.signum(), reach) != was
                    || directions(200).any(|way| inside(way, reach) != was);
                near += 1;
                far_off += u32::from(!meets);
                if distance.abs() < 0.35 {
                    touching += 1;
                    touching_off += u32::from(!meets);
                }
            }
        }
        assert!(near > 800, "only {near}");
        // The ridge between two holes can be thinner than the grid. Next to one, a distance may be too short.
        println!(
            "{far_off} of {near} distances are too short, and {touching_off} of {touching} right at the ground"
        );
        // At the foot of a ledge a short one is safe, and only costs a ray one more step.
        let some = if text.contains("crags") { 12 } else { 25 };
        assert!(far_off * some <= near, "{far_off} of {near} distances are too short");
        assert!(
            touching_off * (if some == 12 { 30 } else { 100 }) <= touching,
            "{touching_off} of {touching} are too short right at the ground"
        );
    }
}

#[test]
fn answers_do_not_depend_on_who_asked_before() {
    let mut random = Random::new(2);
    let (mut one, place) = world(PLANET);
    let middle = dig_about(&mut one, place, &mut random, 60);
    let spots: Vec<DVec3> =
        (0..4000).map(|_| middle + (direction(&mut random) * random.between(0.0, 60.0)).wide()).collect();
    let old = shell(&mut one, place);
    // A browser that comes later, and hears everything at once and in another order.
    let (mut two, other) = world(PLANET);
    let holders: Vec<(Region, Spot, Vec<Stroke>)> = one
        .view::<(&Region, &Spot)>()
        .map(|(holder, (region, spot))| (*region, *spot, one.list::<Stroke>(holder).to_vec()))
        .collect();
    assert!(holders.len() > 1);
    let _ = spots.iter().map(|at| shell(&mut two, other).distance(*at).0).sum::<f32>();
    for (region, spot, mut strokes) in holders.into_iter().rev() {
        strokes.reverse();
        let holder = two.spawn((region, Spot { place: other, ..spot }));
        two.list_set(holder, &strokes);
        tick(&mut two);
    }
    let new = shell(&mut two, other);
    let mut inside = 0;
    for at in spots.iter().rev() {
        let (a, b) = (old.distance(*at), new.distance(*at));
        assert_eq!((a.0.to_bits(), a.1), (b.0.to_bits(), b.1), "at {at:?}");
        inside += u32::from(a.0 < 0.0);
    }
    assert!(inside > 500 && inside < 3500, "{inside}");
}

#[test]
fn a_hole_is_there_at_once_and_people_stand_in_it() {
    let (mut world, place) = world(FIELDS);
    let on = shell(&mut world, place).first_surface(DVec3::new(20.0, 0.0, -13.0));
    let form = Form::capsule(0.35, 1.8);
    let fall = |world: &mut World| {
        let spot = Spot { at: on + DVec3::new(0.0, 6.0, 0.0), place, ..Spot::default() };
        let space = world.derived::<Space>();
        let hit = space.sweep(world, form, &spot, Vec3::new(0.0, -20.0, 0.0), What::layers(layer::SOLID));
        6.0 - 20.0 * hit.unwrap().part
    };
    let before = fall(&mut world);
    assert!((0.8..1.3).contains(&before), "stands {before} m above the ground");
    let taken = dig(&mut world, place, on, 3.0).unwrap();
    // Half a ball of 3 metres, more or less, because the land is not flat.
    assert!((45.0..70.0).contains(&taken.total()), "{taken:?}");
    assert!(taken.matters[&1] > 5.0 && taken.matters[&2] > 5.0, "{taken:?}");
    tick(&mut world);
    let inside = fall(&mut world);
    assert!((-2.4..-1.6).contains(&inside), "stands {inside} m above the ground");
    // There is nothing left to take.
    assert_eq!(dig(&mut world, place, on, 2.0).unwrap().total(), 0.0);
    // And it can be filled again.
    let put = fill(&mut world, place, on - DVec3::new(0.0, 0.5, 0.0), 4.0, 2).unwrap();
    assert!(put.total() > taken.total() * 0.7, "{put:?}");
    tick(&mut world);
    assert!(fall(&mut world) > before + 1.0);
    assert_eq!(shell(&mut world, place).matter_at(on - DVec3::new(0.0, 2.5, 0.0)), 2);
}

#[test]
fn a_larger_hole_swallows_the_small_ones() {
    let (mut world, place) = world(FIELDS);
    let on = shell(&mut world, place).first_surface(DVec3::new(-40.0, 0.0, 8.0));
    for i in 0..12 {
        let off = DVec3::new(f64::from(i % 4) * 0.5, 0.0, f64::from(i / 4) * 0.5);
        dig(&mut world, place, on + off, 1.0).unwrap();
        tick(&mut world);
    }
    let strokes = |world: &World| world.lists::<Stroke>().map(|(_, strokes)| strokes.len()).sum::<usize>();
    assert!(strokes(&world) > 6);
    // One that only touches them must not bring the others back.
    dig(&mut world, place, on + DVec3::new(2.2, 0.0, 0.5), 1.5).unwrap();
    tick(&mut world);
    assert!(shell(&mut world, place).distance(on).0 > 0.3);
    dig(&mut world, place, on + DVec3::new(0.7, 0.0, 0.5), 6.0).unwrap();
    tick(&mut world);
    assert_eq!(strokes(&world), 1);
}

#[test]
fn a_place_for_a_landing_is_where_the_recipe_says() {
    for (recipe, at) in [
        (
            "radius 900\nbend scale 300 height 60\nmountains scale 200 height 120\nflat at 0 900 0 reach 70 height 6",
            DVec3::new(0.0, 900.0, 0.0),
        ),
        (
            "bend scale 200 height 80\nhills scale 60 height 30\nflat at 300 0 -80 reach 50 height -4",
            DVec3::new(300.0, 0.0, -80.0),
        ),
    ] {
        let recipe = Recipe::read(recipe).unwrap();
        let (height, reach) = (recipe.layers[2].height, f64::from(recipe.layers[2].reach));
        let shell = Shell::new(recipe);
        let grid = shell.field().grid;
        let mut uneven = 0;
        for i in 0..200 {
            let (around, far) = (f64::from(i) * 2.4, (f64::from(i) / 200.0).sqrt() * reach * 1.5);
            let point = at
                + DVec3::new(f64::from(cos(around as f32)) * far, 0.0, f64::from(sin(around as f32)) * far);
            let there = grid.locate(shell.first_surface(point)).height as f32;
            if far < reach * 0.6 {
                assert!((there - height).abs() < 0.1, "{there} m high, {far} m from its middle");
            }
            uneven += u32::from((there - height).abs() > 2.0);
        }
        assert!(uneven > 20, "all of it is flat");
    }
}

#[test]
fn crags_break_hillsides_and_leave_level_ground_alone() {
    // Mountainsides, and meadows with low hills.
    let land = |hills: &str, crags: &str| {
        let text = format!("radius 900\nseed 5\n{hills}\nmatter 1\n{crags}");
        Field::new(Recipe::read(&text).unwrap())
    };
    let (step, wide) = (4, 60);
    for (hills, steep) in
        [("hills scale 260 height 150 rough 0.4", true), ("hills scale 260 height 9 rough 0.2", false)]
    {
        let (plain, rocky) = (land(hills, ""), land(hills, "crags height 8 scale 60\n"));
        let (mut most, mut sum, mut points, mut hillside, mut moved) = (0.0_f64, 0.0, 0, 0, 0);
        for face in 0..6 {
            for corner in [[300, 300], [1100, 700], [800, 1500]] {
                let of = |field: &Field, step| field.columns(face, corner, step, wide, wide);
                let (before, after) = (of(&plain, step), of(&rocky, step));
                for i in 0..wide * wide {
                    let height = |columns: &das_ground::Columns| columns.base + f64::from(columns.rise[i]);
                    let change = (height(&after) - height(&before)).abs();
                    (most, sum, points) = (most.max(change), sum + change, points + 1);
                    // Steeper than 40 degrees.
                    if before.normal[i].dot(before.up[i]) < 0.766 {
                        hillside += 1;
                        moved += u32::from(change > 1.0);
                    }
                }
                // Points 16 metres apart can show no ledge of 8.
                let (before, after) = (of(&plain, 32), of(&rocky, 32));
                assert!(before.rise == after.rise, "far away, crags make a pattern");
            }
        }
        let average = sum / f64::from(points);
        println!(
            "moved by {most:.2} m at most, {average:.3} on average, and {moved} of {hillside} steep points"
        );
        if steep {
            assert!(most < 12.0, "a crag is {most} m high");
            assert!(hillside > 300 && moved * 2 > hillside, "only {moved} of {hillside} steep points moved");
        } else {
            assert!(most < 0.4 && average < 0.01, "meadows moved by {most} m, {average} on average");
        }
    }
}

#[test]
fn mistakes_are_explained() {
    for (text, part) in [
        ("hils scale 3", "hils is not known. A line starts with seed"),
        ("hills scale", "scale needs a number"),
        ("hills size 3", "size is not known here. Use scale, height"),
        ("cell 0", "cell is 0, and must be from 0.1 to 10"),
        ("caves scale 10 height 5", "scale of caves is 10, and must be from 40"),
        ("flat height 3", "flat needs a reach"),
        ("crags height 9 scale 10", "scale of crags is 10, and must be from 18"),
    ] {
        let problem = Recipe::read(text).unwrap_err();
        assert!(problem.contains(part), "{text}: {problem}");
    }
    let (mut world, place) = world(FIELDS);
    let on = shell(&mut world, place).first_surface(DVec3::ZERO);
    let problem = dig(&mut world, place, on - DVec3::new(0.0, 29.0, 0.0), 2.0).unwrap_err();
    assert!(problem.contains("deeper than 30 metres"), "{problem}");
    assert!(dig(&mut world, place, on, 0.1).unwrap_err().contains("from 0.5 to 8"));
    let nobody = world.spawn((Spot::default(),));
    assert!(dig(&mut world, nobody, on, 2.0).unwrap_err().contains("has no ground"));
}

#[test]
fn strange_numbers_are_harmless() {
    let mut random = Random::new(9);
    let (mut world, place) = world(PLANET);
    for case in 0..200 {
        let mut recipe = Recipe::read(PLANET).unwrap();
        let strange = [f32::NAN, f32::INFINITY, -1.0, 0.0, 1e30, 3.0][random.below(6) as usize];
        let index = random.below(recipe.layers.len() as u32) as usize;
        match random.below(6) {
            0 => recipe.land.radius = strange,
            1 => recipe.land.cell = strange,
            2 => recipe.layers[index].scale = strange,
            3 => recipe.layers[index].height = strange,
            4 => recipe.layers[index].parts = strange,
            _ => recipe.layers[index].kind = strange as u16,
        }
        recipe.put(&mut world, place);
        tick(&mut world);
        let shell = shell(&mut world, place);
        let at = somewhere(&shell, &mut random, -3.0, 9.0);
        assert!(shell.distance(at).0.is_finite(), "case {case}");
    }
    let shell = shell(&mut world, place);
    for at in [DVec3::ZERO, DVec3::new(1e12, 0.0, 0.0), DVec3::new(0.0, -1e-9, 0.0)] {
        assert!(shell.distance(at).0.is_finite());
    }
    let holder = world.spawn((Region { x: 1, y: i32::MAX, z: -5 }, Spot { place, ..Spot::default() }));
    world.list_push(
        holder,
        Stroke { at: Vec3::new(f32::NAN, 0.0, 0.0), radius: f32::INFINITY, ..Stroke::default() },
    );
    world.list_push(holder, Stroke { at: Vec3::X, radius: f32::INFINITY, ..Stroke::default() });
    tick(&mut world);
}

#[test]
#[ignore = "budget"]
fn budget_ground() {
    let mut random = Random::new(4);
    let (mut world, place) = world(PLANET);
    let land = shell(&mut world, place);
    let least = |count: u32, work: &mut dyn FnMut(u32)| {
        let mut least = f64::MAX;
        for round in 0..20 {
            let start = Instant::now();
            work(round);
            least = least.min(start.elapsed().as_secs_f64() * 1e6 / f64::from(count));
        }
        least
    };
    let field: &Field = land.field();
    let patch = least(20, &mut |round| {
        for i in 0..20 {
            std::hint::black_box(field.columns(0, [round as i32 * 200 + i * 8, 90], 1, 13, 13));
        }
    });
    let middle = dig_about(&mut world, place, &mut random, 60);
    let land = shell(&mut world, place);
    let spots: Vec<DVec3> = (0..500)
        .map(|_| {
            let near = land.first_surface(middle + (direction(&mut random) * 40.0).wide());
            near + land.field().grid.up(near).wide() * 1.0
        })
        .collect();
    let mut sum = 0.0;
    let ask = least(500, &mut |_| sum += spots.iter().map(|at| land.distance(*at).0).sum::<f32>());
    let space = world.derived::<Space>();
    let form = Form::capsule(0.35, 1.8);
    let walk = least(500, &mut |_| {
        for at in &spots {
            let up = land.field().grid.up(*at);
            let turn = das_math::Quat::between(Vec3::Y, up);
            let spot = Spot { at: *at, turn, place };
            let near = space.near(&world, &spot, 1.6, What::layers(layer::SOLID));
            sum += near.slide(form, turn, *at, up * -3.0 + up.cross(Vec3::X) * 4.0, 1.0 / 60.0).velocity.x;
        }
    });
    let mut i = 0.0;
    let digging = least(1, &mut |_| {
        i += 0.5;
        let at = land.first_surface(middle + DVec3::new(i, i, 0.0));
        dig(&mut world, place, at, 1.5).unwrap();
        tick(&mut world);
        sum += shell(&mut world, place).distance(at).0;
    });
    println!(
        "ground: {patch:.0} us for 4 m of new land, {ask:.2} us to ask how far it is, {walk:.1} us for one step of a walker, {digging:.0} us to dig ({sum:.0})"
    );
    assert!(patch < 90.0 && ask < 1.0 && walk < 15.0 && digging < 3000.0);
}

#[test]
fn a_quick_height_is_where_people_stand() {
    for text in [PLANET, FIELDS] {
        let shell = Shell::new(Recipe::read(text).unwrap());
        let (field, mut random) = (shell.field().clone(), Random::new(11));
        for _ in 0..200 {
            let at = match field.grid.radius > 0.0 {
                true => direction(&mut random).wide() * 1000.0,
                false => DVec3::new(
                    random.between(-400.0, 400.0).into(),
                    9.0,
                    random.between(-400.0, 400.0).into(),
                ),
            };
            let on = shell.first_surface(at);
            let right = if field.grid.radius > 0.0 { on.length() - field.grid.radius } else { on.y } as f32;
            let quick = field.height_at(at);
            // Between the corners of a cell the ground is straight, so there it is a little off.
            assert!((quick - right).abs() < 0.8, "{quick} m, but people stand at {right} m");
        }
    }
}

#[test]
fn the_quick_ground_is_where_people_walk() {
    let (world, place) = world(PLANET);
    let lands = world.derived_before::<Lands>().unwrap();
    let shell = lands.of(place).unwrap();
    let mut random = Random::new(8);
    let (mut most, mut same) = (0.0_f64, 0);
    for _ in 0..300 {
        let mut part = || f64::from(random.between(-1.0, 1.0));
        let way = DVec3::new(part(), part(), part());
        let at = way * (950.0 / way.length().max(0.01));
        let (ground, matter) = shell.field().ground_at(at);
        most = most.max(ground.distance(shell.first_surface(at)));
        same += i32::from(matter == shell.matter_at(shell.first_surface(at)));
    }
    println!("at most {most:.3} m off, and {same} of 300 have the same matter");
    assert!(most < 0.1 && same > 270, "{most} m off, {same} of 300 are of the same matter");
}
