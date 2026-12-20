//! Tests behind the promises in trust.toml.

use das_entity::{Entity, World};
use das_math::{DVec3, Quat, Random, Vec3};
use das_physics::{
    Collider, Form, Placed, SKIN, Solid, Space, Touch, What, form, gap, layer, patch, register, sweep,
};
use das_place::{Place, Spot, between, move_places, seen_from};
use std::time::Instant;

fn world() -> World {
    let mut world = World::new();
    world.register::<Spot>();
    world.register::<Place>();
    register(&mut world);
    world.tick = 1;
    world
}

fn direction(random: &mut Random) -> Vec3 {
    loop {
        let v = Vec3::new(random.between(-1.0, 1.0), random.between(-1.0, 1.0), random.between(-1.0, 1.0));
        if v.length() > 0.1 && v.length() < 1.0 {
            return v.direction_or(Vec3::Y);
        }
    }
}

fn turn(random: &mut Random) -> Quat {
    Quat::around(direction(random), random.between(-3.1, 3.1))
}

fn some_collider(random: &mut Random) -> Collider {
    let mut side = || random.between(0.2, 3.0);
    let size = Vec3::new(side(), side(), side());
    Collider { size, form: random.below(5), ..Collider::default() }
}

fn placed(random: &mut Random, spread: f32) -> Placed {
    let at = direction(random) * random.between(0.0, spread);
    Placed { form: Form::of(&some_collider(random)), at, turn: turn(random) }
}

/// Every direction, evenly.
fn directions(count: u32) -> impl Iterator<Item = Vec3> {
    (0..count).map(move |i| {
        let y = 1.0 - 2.0 * (i as f32 + 0.5) / count as f32;
        let (across, around) = ((1.0 - y * y).sqrt(), i as f32 * 2.399_963);
        Vec3::new(das_math::cos(around) * across, y, das_math::sin(around) * across)
    })
}

/// How far apart two shapes are along one direction. The real distance is the largest of these.
fn along(a: &Placed, b: &Placed, way: Vec3) -> f32 {
    let furthest = |shape: &Placed, way: Vec3| shape.furthest_point(way).dot(way);
    -furthest(a, -way) - furthest(b, way)
}

#[test]
fn gaps_match_a_dense_search() {
    let mut random = Random::new(1);
    let (mut apart, mut inside) = (0, 0);
    for case in 0..20_000 {
        let (a, b) = (placed(&mut random, 4.0), placed(&mut random, 4.0));
        let found = gap(&a, &b);
        assert!((found.normal.length() - 1.0).abs() < 1e-3, "case {case}: {found:?}");
        // The answer names a direction in which they really are that far apart.
        let claimed = along(&a, &b, found.normal);
        assert!((claimed - found.distance).abs() < 2e-3, "case {case}: {found:?}, but {claimed} that way");
        if found.distance > 0.0 {
            // No direction separates them further.
            let best = directions(if case < 500 { 4000 } else { 60 })
                .map(|way| along(&a, &b, way))
                .fold(f32::MIN, f32::max);
            assert!(best <= found.distance + 1e-3, "case {case}: {best} is more than {found:?}");
            apart += 1;
        } else {
            // Moving that far that way really frees them.
            let freed = Placed { at: a.at + found.normal * (0.001 - found.distance), ..a };
            assert!(gap(&freed, &b).distance > -1e-3, "case {case}: {found:?}");
            inside += 1;
        }
    }
    assert!(apart > 300 && inside > 300, "{apart} apart, {inside} inside");
}

#[test]
fn patches_hold_shapes_on_each_other() {
    let block = |size: [f32; 3], at: [f32; 3], turn: Quat| Placed {
        form: Form::block(Vec3::from_array(size)),
        at: Vec3::from_array(at),
        turn,
    };
    let floor = block([4.0, 1.0, 4.0], [0.0, -0.5, 0.0], Quat::NONE);
    // A box on a floor stands on its four corners, whichever way it faces, and also from the floor's side.
    for turn in [0.0, 0.3, std::f32::consts::FRAC_PI_4] {
        let turn = Quat::around(Vec3::Y, turn);
        let thing = block([1.0, 1.0, 1.0], [0.0, 0.51, 0.0], turn);
        for (a, b, up) in [(&thing, &floor, Vec3::Y), (&floor, &thing, -Vec3::Y)] {
            let found = patch(a, b, 0.05).unwrap();
            assert!(found.normal.distance(up) < 1e-3, "{found:?}");
            assert_eq!(found.points().len(), 4, "{found:?}");
            for (at, apart) in found.points() {
                let inside = turn.inverse().turn(*at);
                assert!((apart - 0.01).abs() < 1e-3 && (at.y - 0.005).abs() < 1e-3, "{found:?}");
                assert!(
                    (inside.x.abs() - 0.5).abs() < 1e-3 && (inside.z.abs() - 0.5).abs() < 1e-3,
                    "{found:?}"
                );
            }
        }
    }
    // Over the edge, only what is above the floor counts.
    let over = patch(&block([1.0, 1.0, 1.0], [2.0, 0.5, 0.0], Quat::NONE), &floor, 0.05).unwrap();
    let furthest = over.points().iter().map(|(at, _)| at.x).fold(f32::MIN, f32::max);
    assert!((furthest - 2.0).abs() < 1e-3 && over.points().len() == 4, "{over:?}");
    // A lying capsule rests on its two ends, and a ball on one point.
    let lying = Quat::around(Vec3::Z, std::f32::consts::FRAC_PI_2);
    let capsule = Placed { form: Form::capsule(0.2, 1.4), at: Vec3::new(0.0, 0.2, 0.0), turn: lying };
    let found = patch(&capsule, &floor, 0.02).unwrap();
    assert!(
        found.points().len() == 2 && found.points().iter().all(|(at, _)| (at.x.abs() - 0.5).abs() < 1e-3)
    );
    let ball = Placed { form: Form::ball(0.5), at: Vec3::new(0.3, 0.49, 0.1), turn: Quat::NONE };
    let found = patch(&ball, &floor, 0.02).unwrap();
    assert!(found.points().len() == 1 && (found.points()[0].1 + 0.01).abs() < 1e-3, "{found:?}");
    // Whatever the shapes: the points are between them, and the closest is as close as they are.
    let mut random = Random::new(3);
    let mut flat = 0;
    for case in 0..20_000 {
        let b = placed(&mut random, 0.5);
        let way = direction(&mut random);
        let turn = if case % 2 == 0 { b.turn } else { turn(&mut random) };
        let a = Placed { form: Form::of(&some_collider(&mut random)), at: b.at + way * 9.0, turn };
        let Some(touch) = sweep(&a, &b, way * -9.0, random.between(0.0, 0.03)) else { continue };
        let a = Placed { at: a.at + way * (-9.0 * touch.part), ..a };
        let apart = gap(&a, &b).distance;
        let found = patch(&a, &b, 0.05).unwrap();
        let least = found.points().iter().map(|(_, apart)| *apart).fold(f32::MAX, f32::min);
        assert!((1..=4).contains(&found.points().len()));
        assert!((least - apart).abs() < 0.02, "case {case}: {least} instead of {apart}: {found:?}");
        for (at, _) in found.points() {
            let point = Placed { form: Form::ball(0.001), at: *at, turn: Quat::NONE };
            let (to_a, to_b) = (gap(&point, &a).distance, gap(&point, &b).distance);
            assert!(to_a < 0.06 && to_b < 0.06, "case {case}: {to_a} and {to_b} off: {found:?}");
        }
        flat += u32::from(found.points().len() >= 3);
    }
    assert!(flat > 1000, "only {flat} rest on a side");
}

#[test]
fn sweeps_stop_where_small_steps_do() {
    let mut random = Random::new(2);
    let (mut hits, mut misses) = (0, 0);
    for case in 0..3000 {
        let b = placed(&mut random, 1.0);
        let start = direction(&mut random) * 9.0;
        let a = Placed { at: start, ..placed(&mut random, 0.0) };
        let way = (direction(&mut random) * 2.0 - start) * random.between(0.5, 2.0);
        let found = sweep(&a, &b, way, 0.0);
        let steps = 2000;
        let at = |i: u32| Placed { at: a.at + way * (i as f32 / steps as f32), ..a };
        let slow = (0..=steps).find(|i| gap(&at(*i), &b).distance <= 0.0);
        match (found, slow) {
            (Some(touch), Some(step)) => {
                let slow = step as f32 / steps as f32;
                assert!((touch.part - slow).abs() < 0.004, "case {case}: {touch:?} but slowly {slow}");
                hits += 1;
            }
            (None, None) => misses += 1,
            // Grazing: they miss each other by less than a millimetre, or overlap by less.
            _ => {
                let closest = (0..=steps).map(|i| gap(&at(i), &b).distance).fold(f32::MAX, f32::min);
                assert!(
                    closest.abs() < 2e-3,
                    "case {case}: {found:?} but slowly {slow:?}, closest {closest}"
                );
            }
        }
    }
    assert!(hits > 200 && misses > 50, "{hits} hits, {misses} misses");
}

/// Places within places, turned and moving, with colliders everywhere.
fn cluttered(random: &mut Random, things: u32) -> (World, Vec<Entity>) {
    let mut world = world();
    let mut places = vec![Entity::NONE];
    for i in 0..7 {
        let inside = places[random.below(places.len() as u32) as usize];
        let far = if i == 0 { 1e8 } else { 0.0 };
        let mut part = || f64::from(random.between(-25.0, 25.0));
        let at = DVec3::new(part() + far, part(), part());
        let motion =
            Place { velocity: direction(random) * 30.0, spin: direction(random) * 0.5, ..Place::default() };
        places.push(world.spawn((Spot { at, turn: turn(random), place: inside }, motion)));
    }
    for _ in 0..things {
        let place = places[1 + random.below(places.len() as u32 - 1) as usize];
        let mut part = || f64::from(random.between(-15.0, 15.0));
        let at = DVec3::new(part(), part(), part());
        let layers = [layer::SOLID, layer::BODY, layer::AREA][random.below(3) as usize];
        let middle = direction(random) * random.between(0.0, 1.0);
        let collider = Collider { layers, middle, ..some_collider(random) };
        world.spawn((Spot { at, turn: turn(random), place }, collider));
    }
    (world, places)
}

/// Looks at every collider in the world.
fn slowly(world: &World, from: &Spot, body: Form, way: Vec3, what: What) -> Option<(f32, Entity)> {
    let me = Placed { form: body, at: Vec3::ZERO, turn: from.turn };
    let mut best: Option<(f32, Entity)> = None;
    for (entity, (spot, collider)) in world.view::<(&Spot, &Collider)>() {
        if collider.layers & what.layers == 0 || entity == what.except {
            continue;
        }
        let middle = Spot { at: spot.at + spot.turn.turn(collider.middle).wide(), ..*spot };
        let (at, turn) = seen_from(world, &middle, from.place);
        let thing = Placed { form: Form::of(collider), at: (at - from.at).narrow(), turn };
        let start = gap(&me, &thing);
        // Rays use exact formulas, and are compared with the general search here.
        let inside = Touch { part: 0.0, normal: start.normal, point: start.point };
        let touch = if start.distance <= 0.0 { Some(inside) } else { sweep(&me, &thing, way, 0.0) };
        if let Some(touch) = touch
            && best.is_none_or(|(part, _)| touch.part < part)
        {
            best = Some((touch.part, entity));
        }
    }
    best
}

fn compare(world: &World, space: &Space, places: &[Entity], random: &mut Random) -> u32 {
    let mut hits = 0;
    let solids: Vec<Entity> = world.view::<&Collider>().map(|(entity, _)| entity).collect();
    for case in 0..150 {
        let place = places[1 + random.below(places.len() as u32 - 1) as usize];
        let mut part = || f64::from(random.between(-20.0, 20.0));
        let from = Spot { at: DVec3::new(part(), part(), part()), turn: Quat::NONE, place };
        let from = Spot { turn: turn(random), ..from };
        let way = direction(random) * random.between(1.0, 60.0);
        let what = What::layers([layer::SOLID, layer::BODY | layer::AREA][random.below(2) as usize]);
        let body = if case % 2 == 0 { Form::POINT } else { Form::capsule(0.4, 1.8) };
        let slow = slowly(world, &from, body, way, what);
        let fast = if case % 2 == 0 {
            space.ray(world, &from, way, what)
        } else {
            space.sweep(world, body, &from, way, what)
        };
        if case % 2 == 0 {
            // The quicker question has the same answer, whatever it is told to try first.
            let hint = fast.map_or(places[0], |hit| hit.entity);
            let any = solids[random.below(solids.len() as u32) as usize];
            for hint in [Entity::NONE, hint, any] {
                let blocker = space.blocker(world, &from, way, what, &[], hint);
                assert_eq!(blocker.is_some(), fast.is_some(), "case {case}: {blocker:?}, but {fast:?}");
            }
            if let Some(hit) = fast {
                // Without what the ray hit, only something behind it can be in the way.
                let next = space.ray(world, &from, way, what.but(hit.entity));
                assert_eq!(space.is_clear(world, &from, way, what, &[hit.entity]), next.is_none());
            }
        }
        hits += u32::from(fast.is_some());
        let (slow_part, fast_part) = (slow.map(|(part, _)| part), fast.map(|hit| hit.part));
        let same = match (slow_part, fast_part) {
            (Some(slow), Some(fast)) => (slow - fast).abs() * way.length() < 0.01,
            (None, None) => true,
            _ => false,
        };
        assert!(same, "case {case}: slowly {slow:?}, but {fast:?}");
        // And everything around the start.
        let mut near: Vec<Entity> =
            space.touching(world, body, &from, 2.0, what).iter().map(|c| c.entity).collect();
        near.sort_unstable();
        let me = Placed { form: body, at: Vec3::ZERO, turn: from.turn };
        let mut slow: Vec<Entity> = Vec::new();
        for (entity, (spot, collider)) in world.view::<(&Spot, &Collider)>() {
            let middle = Spot { at: spot.at + spot.turn.turn(collider.middle).wide(), ..*spot };
            let (at, turn) = seen_from(world, &middle, from.place);
            let thing = Placed { form: Form::of(collider), at: (at - from.at).narrow(), turn };
            if collider.layers & what.layers != 0 && gap(&me, &thing).distance <= 2.0 {
                slow.push(entity);
            }
        }
        slow.sort_unstable();
        assert_eq!(near, slow, "case {case}");
    }
    hits
}

#[test]
fn the_space_finds_what_a_slow_search_finds() {
    let mut random = Random::new(3);
    let (mut world, places) = cluttered(&mut random, 2500);
    let space = world.refresh::<Space>();
    assert_eq!(space.count(), 2500);
    let hits = compare(&world, &space, &places, &mut random);
    assert!(hits > 30, "too few to mean anything: {hits}");
}

#[test]
fn places_that_move_are_found_where_they_are_now() {
    let mut random = Random::new(4);
    let (mut world, places) = cluttered(&mut random, 1500);
    let space = world.refresh::<Space>();
    // A browser that guesses ahead moves the places without working anything out again.
    (0..30).for_each(|_| move_places(&mut world, 1.0 / 60.0));
    let hits = compare(&world, &space, &places, &mut random);
    assert!(hits > 15, "too few to mean anything: {hits}");
}

#[test]
fn a_ship_in_an_empty_hangar_in_space_is_found() {
    let mut world = world();
    let mut inside = Entity::NONE;
    // Three places in each other, and only the innermost holds anything.
    for at in [1e9, 300.0, 40.0] {
        let spot = Spot { at: DVec3::new(at, 0.0, 0.0), place: inside, ..Spot::default() };
        inside = world.spawn((spot, Place::default()));
    }
    let hull = world.spawn((Spot { place: inside, ..Spot::default() }, Collider::default()));
    let space = world.refresh::<Space>();
    let from = Spot { at: DVec3::new(1e9 + 340.0, 20.0, 0.0), ..Spot::default() };
    let hit = space.ray(&world, &from, Vec3::new(0.0, -40.0, 0.0), What::layers(layer::SOLID));
    assert!(hit.is_some_and(|hit| hit.entity == hull && (hit.part - 19.5 / 40.0).abs() < 1e-4), "{hit:?}");
}

#[test]
fn a_hull_answers_like_the_same_shapes_one_by_one() {
    let mut random = Random::new(31);
    let (mut listed, mut single) = (world(), world());
    let ship = |world: &mut World| {
        world.spawn((Spot { at: DVec3::new(5.0, 2.0, 1.0), ..Spot::default() }, Place::default()))
    };
    let (a, b) = (ship(&mut listed), ship(&mut single));
    for _ in 0..300 {
        let mut part = |far: f32| {
            Vec3::new(random.between(-far, far), random.between(-far, far), random.between(-far, far))
        };
        let (middle, size) = (part(12.0), part(1.0).abs() + Vec3::new(0.1, 0.1, 0.1));
        let turn = turn(&mut random);
        listed.list_push(a, Solid { size, middle, turn, ..Solid::default() });
        single.spawn((Spot { at: middle.wide(), turn, place: b }, Collider { size, ..Collider::default() }));
    }
    let (one, two) = (listed.refresh::<Space>(), single.refresh::<Space>());
    assert_eq!((one.count(), two.count()), (300, 300));
    let mut hits = 0;
    for _ in 0..2000 {
        let from = direction(&mut random) * 20.0;
        let from = Spot { at: DVec3::new(5.0, 2.0, 1.0) + from.wide(), ..Spot::default() };
        let way = direction(&mut random) * 30.0 - (from.at - DVec3::new(5.0, 2.0, 1.0)).narrow() * 0.9;
        let what = What::layers(layer::SOLID);
        let (x, y) = (one.ray(&listed, &from, way, what), two.ray(&single, &from, way, what));
        assert_eq!(x.map(|hit| (hit.part, hit.normal)), y.map(|hit| (hit.part, hit.normal)));
        assert!(x.is_none_or(|hit| hit.entity == a), "the whole ship answers");
        hits += u32::from(x.is_some());
    }
    assert!(hits > 100, "only {hits} rays hit");
    listed.list_set::<Solid>(a, &[]);
    assert_eq!(listed.refresh::<Space>().count(), 0);
}

#[test]
fn answers_do_not_depend_on_history() {
    let mut random = Random::new(5);
    let (mut world, places) = cluttered(&mut random, 200);
    let mut all: Vec<Entity> = world.view::<&Collider>().map(|(entity, _)| entity).collect();
    for round in 0..400 {
        // Some move, some come and go, some change shape, some change place. Most stay as they are.
        for _ in 0..3 {
            let who = all[random.below(all.len() as u32 / 3) as usize];
            if let Some(mut spot) = world.get_mut::<Spot>(who) {
                spot.at += (direction(&mut random) * 0.5).wide();
                if random.chance(0.05) {
                    spot.place = places[1 + random.below(places.len() as u32 - 1) as usize];
                }
            }
            if random.chance(0.05)
                && let Some(mut collider) = world.get_mut::<Collider>(who)
            {
                *collider = some_collider(&mut random);
            }
        }
        if round % 10 == 0 {
            let index = random.below(all.len() as u32) as usize;
            world.despawn(all.swap_remove(index));
            let place = places[1 + random.below(places.len() as u32 - 1) as usize];
            all.push(world.spawn((Spot { place, ..Spot::default() }, some_collider(&mut random))));
        }
        let old = world.refresh::<Space>();
        if round % 40 == 39 {
            // Everything kept from tick to tick must answer as if it were made just now.
            let new = world.clone().refresh::<Space>();
            assert_eq!(old.count(), new.count());
            for _ in 0..60 {
                let place = places[1 + random.below(places.len() as u32 - 1) as usize];
                let from = Spot { at: (direction(&mut random) * 12.0).wide(), place, ..Spot::default() };
                let (way, what) = (direction(&mut random) * 30.0, What::layers(layer::EVERYTHING));
                assert_eq!(old.ray(&world, &from, way, what), new.ray(&world, &from, way, what));
                let body = Form::ball(1.0);
                assert_eq!(
                    old.touching(&world, body, &from, 1.0, what),
                    new.touching(&world, body, &from, 1.0, what)
                );
            }
        }
    }
}

#[test]
fn sliding_never_goes_through_or_gets_stuck() {
    let mut random = Random::new(6);
    for case in 0..60 {
        // A closed room full of clutter.
        let mut world = world();
        let room = world.spawn((Spot::default(), Place::default()));
        let mut put = |at: Vec3, turn: Quat, collider: Collider| {
            world.spawn((Spot { at: at.wide(), turn, place: room }, collider))
        };
        for axis in [Vec3::X, Vec3::Y, Vec3::Z] {
            for side in [-1.0, 1.0] {
                let size = Vec3::new(20.0, 20.0, 20.0) - axis.abs() * 19.0;
                put(axis * (side * 5.5), Quat::NONE, Collider { size, ..Collider::default() });
            }
        }
        for _ in 0..12 {
            put(direction(&mut random) * 5.0, turn(&mut random), some_collider(&mut random));
        }
        let space = world.refresh::<Space>();
        let (body, upright) = (Form::capsule(0.35, 1.8), turn(&mut random));
        let what = What::layers(layer::SOLID);
        let free = |at: DVec3| {
            let here = Spot { at, turn: upright, place: room };
            space.near(&world, &here, 3.0, what).is_free(body, upright, at)
        };
        let Some(mut at) = (0..200).map(|_| (direction(&mut random) * 4.0).wide()).find(|at| free(*at))
        else {
            continue;
        };
        for step in 0..600 {
            let velocity = direction(&mut random) * random.between(0.0, 40.0);
            let near = space.near(&world, &Spot { at, turn: upright, place: room }, 3.0, what);
            let slid = near.slide(body, upright, at, velocity, 1.0 / 60.0);
            assert!(slid.velocity.length() <= velocity.length() + 1e-3, "it never gains speed");
            at = slid.at;
            let deepest = near.nearest(body, upright, at, 1.0).map_or(1.0, |(_, gap)| gap.distance);
            assert!(deepest > -1e-3, "case {case}, step {step}: {deepest} m inside something");
            let inside = at.to_array().iter().all(|part| part.abs() < 5.0);
            assert!(inside, "case {case}, step {step}: it left the room to {at:?}");
        }
    }
}

#[test]
fn it_slides_along_walls_and_creases_as_expected() {
    let mut world = world();
    let place = world.spawn((Spot::default(), Place::default()));
    let mut wall = |at: DVec3, size: Vec3| {
        world.spawn((Spot { at, place, ..Spot::default() }, Collider { size, ..Collider::default() }))
    };
    wall(DVec3::new(0.0, -0.5, 0.0), Vec3::new(50.0, 1.0, 50.0));
    let east = wall(DVec3::new(3.5, 5.0, 0.0), Vec3::new(1.0, 10.0, 50.0));
    let space = world.refresh::<Space>();
    let what = What::layers(layer::SOLID);
    let start = Spot { at: DVec3::new(0.0, 0.5, 0.0), place, ..Spot::default() };
    let near = space.near(&world, &start, 12.0, what);
    // Down into the floor and east into the wall. Only the part along both is left.
    let slid = near.slide_ball(0.5, start.at + DVec3::new(0.0, 0.1, 0.0), Vec3::new(8.0, -3.0, 5.0), 1.0);
    let wanted = DVec3::new(2.5 - f64::from(SKIN), 0.5 + f64::from(SKIN), 5.0);
    assert!(slid.at.distance(wanted) < 0.002, "{slid:?}");
    assert!(slid.velocity.distance(Vec3::new(0.0, 0.0, 5.0)) < 0.01, "{slid:?}");
    assert!(slid.bumps.iter().any(|(who, way)| *who == east && way.x < -0.999));
    // Stuck a little way into the floor, it comes out by itself.
    let out = near.slide_ball(0.5, DVec3::new(0.0, 0.3, 0.0), Vec3::ZERO, 1.0 / 60.0);
    assert!((out.at.y - 0.5).abs() < 0.01, "{out:?}");
}

#[test]
fn strange_shapes_are_harmless() {
    let mut random = Random::new(7);
    let odd = [0.0, -1.0, 1e-9, 1e6, 5.0, 0.3];
    let mut world = world();
    let place = world.spawn((Spot::default(), Place::default()));
    for i in 0..300 {
        let mut side = || odd[random.below(6) as usize];
        let size = Vec3::new(side(), side(), side());
        let at = (direction(&mut random) * 10.0).wide();
        let collider = Collider { size, form: i % 7, ..Collider::default() };
        world.spawn((Spot { at, turn: turn(&mut random), place }, collider));
    }
    // A place inside itself, as a cheat or a damaged save might have it.
    world.get_mut::<Spot>(place).unwrap().place = place;
    let space = world.refresh::<Space>();
    for _ in 0..200 {
        let from = Spot { at: (direction(&mut random) * 12.0).wide(), place, ..Spot::default() };
        let what = What::layers(layer::EVERYTHING);
        if let Some(hit) = space.ray(&world, &from, direction(&mut random) * 20.0, what) {
            assert!((0.0..=1.0).contains(&hit.part) && hit.normal.is_finite(), "{hit:?}");
        }
        assert!(space.ray(&world, &from, Vec3::ZERO, what).is_none());
        let near = space.near(&world, &from, 3.0, what);
        let slid = near.slide_ball(0.4, from.at, direction(&mut random) * 5.0, 1.0 / 60.0);
        assert!(slid.at.is_finite() && slid.velocity.is_finite(), "{slid:?}");
    }
}

#[test]
#[ignore = "budget: run in release by cargo xtask check"]
fn budget_rays_and_slides() {
    let mut random = Random::new(8);
    let mut world = world();
    let place = world.spawn((Spot::default(), Place::default()));
    for _ in 0..5_000 {
        let at = DVec3::new(
            f64::from(random.between(-60.0, 60.0)),
            f64::from(random.between(-3.0, 12.0)),
            f64::from(random.between(-60.0, 60.0)),
        );
        world.spawn((Spot { at, turn: turn(&mut random), place }, some_collider(&mut random)));
    }
    let best = |name: &str, count: u32, limit: f64, work: &mut dyn FnMut()| {
        let mut least = f64::MAX;
        for _ in 0..30 {
            let start = Instant::now();
            work();
            least = least.min(start.elapsed().as_secs_f64() * 1e6 / f64::from(count));
        }
        println!("{name}: {least:.2} microseconds each");
        assert!(least < limit, "{name} is over its budget of {limit}: {least:.2}");
    };
    let space = world.refresh::<Space>();
    let what = What::layers(layer::EVERYTHING);
    let from: Vec<(Spot, Vec3)> = (0..500)
        .map(|_| {
            let at = DVec3::new(
                f64::from(random.between(-60.0, 60.0)),
                f64::from(random.between(-3.0, 12.0)),
                f64::from(random.between(-60.0, 60.0)),
            );
            (Spot { at, place, ..Spot::default() }, direction(&mut random))
        })
        .collect();
    let mut sum = 0.0;
    best("a ray of 40 m among 5,000", 500, 2.0, &mut || {
        sum += from
            .iter()
            .filter_map(|(spot, way)| space.ray(&world, spot, *way * 40.0, what))
            .map(|h| h.part)
            .sum::<f32>();
    });
    best("sliding a body through them", 500, 15.0, &mut || {
        for (spot, way) in &from {
            let near = space.near(&world, spot, 1.2, what);
            sum +=
                near.slide(Form::capsule(0.35, 1.8), spot.turn, spot.at, *way * 6.0, 1.0 / 60.0).velocity.x;
        }
    });
    drop(space);
    best("a refresh when nothing moved", 1, 150.0, &mut || drop(world.refresh::<Space>()));
    std::hint::black_box(sum);
    let _ = between(&world, place, place);
    let _ = form::BOX;
}

#[test]
fn shapes_from_a_text_stand_where_they_are_put() {
    let text = "# made by hand\nrock\n  box at 0 0.5 0 size 1 1 1\n  box at 1 0.25 0 size 1 0.5 1\n\nplank\n  box at 0 0 0 size 2 0.1 0.2\n";
    let shapes = das_physics::Shapes::read(text).unwrap();
    // A quarter turn to the left brings what was at +X to -Z. Twice as large, the low box is 2 m away and 1 m high.
    let turn = Quat::around(Vec3::Y, std::f32::consts::FRAC_PI_2);
    let mut world = world();
    let place = world.spawn(Place::default());
    for solid in shapes.placed("rock", Vec3::new(10.0, 0.0, 0.0), turn, 2.0).unwrap() {
        world.list_push(place, solid);
    }
    let space = world.derived::<Space>();
    let down = |x: f64, z: f64| -> Option<f32> {
        let from = Spot { place, at: DVec3::new(x, 5.0, z), ..Spot::default() };
        space
            .ray(&world, &from, Vec3::new(0.0, -10.0, 0.0), What::layers(layer::SOLID))
            .map(|hit| 5.0 - hit.part * 10.0)
    };
    assert!((down(10.0, 0.0).unwrap() - 2.0).abs() < 1e-3);
    assert!((down(10.0, -2.0).unwrap() - 1.0).abs() < 1e-3);
    assert!(down(10.0, 2.0).is_none() && down(12.0, 0.0).is_none());
    for (text, says) in [
        ("rock\n  ball at 0 0 0 size 1 1 1", "line 2"),
        ("rock\n  box at 0 0 0 size 1 0 1", "line 2"),
        ("rock\n  box at 0 NaN 0 size 1 1 1", "line 2"),
        ("  box at 0 0 0 size 1 1 1", "line 1"),
        ("rock\nrock", "two shapes"),
    ] {
        let error = das_physics::Shapes::read(text).unwrap_err();
        assert!(error.contains(says), "{error}");
    }
    let error = shapes.placed("rok", Vec3::ZERO, Quat::NONE, 1.0).unwrap_err();
    assert!(error.contains("plank, rock"), "{error}");
}

#[test]
fn round_things_stop_on_ground_as_large_as_a_town() {
    let mut random = Random::new(7);
    let ground = Collider { size: Vec3::new(4000.0, 2.0, 4000.0), ..Collider::default() };
    let form = Form::of(&Collider { form: form::CYLINDER, size: Vec3::new(1.0, 0.35, 1.0), ..ground });
    let mut worst = 0.0_f32;
    for _ in 0..2000 {
        let turn = Quat::around(Vec3::Y, random.between(-3.0, 3.0))
            * Quat::around(Vec3::Z, std::f32::consts::FRAC_PI_2);
        let from = Vec3::new(random.between(-900.0, 900.0), 1.7, random.between(-900.0, 900.0));
        let ground =
            Placed { form: Form::of(&ground), at: Vec3::new(0.0, -1.0, 0.0) - from, turn: Quat::NONE };
        let wheel = Placed { form, at: Vec3::ZERO, turn };
        let touch = sweep(&wheel, &ground, Vec3::new(0.0, -2.0, 0.0), 0.0).expect("there is ground");
        worst = worst.max((touch.part * 2.0 - 1.2).abs());
        assert!(touch.normal.y > 0.999, "{:?}", touch.normal);
    }
    println!("a wheel stops at most {:.2} mm from where it should", worst * 1000.0);
    assert!(worst < 0.001);
}

/// Whoever plans a way goes through doors, and everything else is stopped by them.
#[test]
fn questions_can_leave_doors_out() {
    let mut world = world();
    let place = world.spawn((Spot::default(), Place::default()));
    let door = Collider {
        size: Vec3::new(2.0, 2.0, 0.2),
        layers: layer::SOLID | layer::DOOR,
        ..Collider::default()
    };
    world.spawn((Spot { place, ..Spot::default() }, door));
    world.refresh::<Space>();
    let space = world.derived_before::<Space>().unwrap();
    let from = Spot { at: DVec3::new(0.0, 0.0, 3.0), place, ..Spot::default() };
    let solid = What::layers(layer::SOLID);
    let hits = |what: What| space.ray(&world, &from, Vec3::Z * -6.0, what).is_some();
    assert!(hits(solid) && hits(What::layers(layer::DOOR)));
    assert!(!hits(solid.without(layer::DOOR)));
}
