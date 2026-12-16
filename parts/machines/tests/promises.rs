//! Tests behind the promises in trust.toml.

use das_entity::{Entity, World};
use das_forces::{Mass, Moving, step};
use das_machines::{
    Broken, CameLoose, HOLLOW, Machine, Machines, Part, PartKind, PartOf, Plan, TURNS, Why, blast, build,
    can_build, crash, found, harm, look_at, prepare, register, remove, side, turn, turned_size,
};
use das_math::{DVec3, Quat, Random, Vec3};
use das_physics::{Collider, Form, Solid, Space, What, form, layer};
use das_place::{Place, Spot, move_places};
use std::collections::BTreeMap;
use std::time::Instant;

const TICK: f32 = 1.0 / 60.0;
const BLOCK: u16 = 1;
const PLATE: u16 = 2;
const SLOPE: u16 = 3;
const FRAME: u16 = 4;
const STILT: u16 = 5;

fn world() -> World {
    let mut world = World::new();
    world.register::<Spot>();
    world.register::<Place>();
    das_physics::register(&mut world);
    das_forces::register(&mut world);
    register(&mut world);
    world.tick = 1;
    let kind = |number: u16| PartKind { number: number.into(), ..PartKind::default() };
    world.spawn(kind(BLOCK));
    world.spawn(PartKind { wide: 4, deep: 4, kilograms: 200.0, strength: 300.0, ..kind(PLATE) });
    world.spawn(PartKind { form: form::WEDGE, wide: 2, high: 2, deep: 2, ..kind(SLOPE) });
    world.spawn(PartKind { form: HOLLOW, high: 4, ..kind(FRAME) });
    world.spawn(PartKind { high: 3, joins: side::TOP | side::BOTTOM, ..kind(STILT) });
    world
}

fn part(kind: u16, x: i16, y: i16, z: i16) -> Part {
    Part { kind, x, y, z, ..Part::default() }
}

fn floating(world: &mut World) -> Entity {
    let machine = found(world, Spot::default(), Place::default(), 0.5, false);
    prepare(world);
    world.refresh_all();
    machine
}

fn tick(world: &mut World) {
    world.tick += 1;
    prepare(world);
    world.refresh_all();
    step(world, TICK);
    move_places(world, TICK);
}

/// A long ship: a floor, two walls and a roof of plates, with a thin waist in the middle.
fn long_ship(world: &mut World, length: i16) -> Entity {
    let ship = floating(world);
    let mut parts = Vec::new();
    for z in 0..length {
        for x in 0..4 {
            parts.push(part(PLATE, x * 4, 0, z * 4));
            parts.push(part(PLATE, x * 4, 7, z * 4));
        }
        for x in [0, 15] {
            for along in 0..4 {
                parts.extend((1..7).map(|y| part(BLOCK, x, y, z * 4 + along)));
            }
        }
    }
    for (id, part) in parts.into_iter().enumerate() {
        world.list_push(ship, Part { id: id as u32 + 1, ..part });
    }
    world.get_mut::<Machine>(ship).unwrap().next = 100_000;
    prepare(world);
    ship
}

#[test]
fn there_are_24_ways_to_turn_and_all_keep_to_the_grid() {
    let mut seen = Vec::new();
    for number in 0..TURNS {
        let ways = [Vec3::X, Vec3::Y, Vec3::Z].map(|axis| turn(number).turn(axis));
        for way in ways {
            let near = |part: f32| (part - part.round()).abs() < 1e-5;
            assert!(way.to_array().into_iter().all(near), "{number}: {way:?}");
        }
        let whole = ways.map(|way| way.to_array().map(|part| part.round() as i32));
        assert!(!seen.contains(&whole), "{number} is the same as an earlier one");
        seen.push(whole);
        let size = turned_size([2, 3, 5], number);
        assert_eq!(size.iter().product::<i32>(), 30);
    }
}

#[test]
fn parts_go_only_where_they_fit_and_hold() {
    let mut world = world();
    let machine = floating(&mut world);
    let first = build(&mut world, machine, part(PLATE, 0, 0, 0)).unwrap();
    assert_eq!(can_build(&world, machine, &part(BLOCK, 3, 0, 3)), Err(Why::Taken(first)));
    assert_eq!(can_build(&world, machine, &part(BLOCK, 3, 2, 3)), Err(Why::NothingToHold));
    assert_eq!(can_build(&world, machine, &part(99, 3, 1, 3)), Err(Why::UnknownKind(99)));
    // A stilt holds only at its ends.
    assert_eq!(can_build(&world, machine, &part(STILT, 4, 0, 0)), Err(Why::NothingToHold));
    let stilt = build(&mut world, machine, part(STILT, 0, 1, 0)).unwrap();
    assert_eq!(can_build(&world, machine, &part(BLOCK, 1, 2, 0)), Err(Why::NothingToHold));
    // Lying down it holds at other sides.
    let lying = (0..TURNS).find(|turn| turned_size([1, 3, 1], *turn) == [3, 1, 1]).unwrap();
    build(&mut world, machine, Part { turn: lying, ..part(STILT, 4, 0, 0) }).unwrap();
    // Somebody stands there.
    let body = Collider { size: Vec3::new(0.6, 1.8, 0.6), layers: layer::BODY, ..Collider::default() };
    let at = DVec3::new(1.2, 1.4, 1.2);
    let who = world.spawn((Spot { at, place: machine, ..Spot::default() }, body));
    world.refresh::<Space>();
    assert_eq!(can_build(&world, machine, &part(BLOCK, 2, 1, 2)), Err(Why::InTheWay(who)));
    assert!(can_build(&world, machine, &part(BLOCK, 3, 1, 0)).is_ok());
    // Ids are never used again.
    remove(&mut world, machine, &[stilt]);
    let next = build(&mut world, machine, part(BLOCK, 0, 1, 0)).unwrap();
    assert!(next > stilt);
}

#[test]
fn what_is_worked_out_does_not_depend_on_history() {
    let mut random = Random::new(6);
    let mut one = world();
    let machine = floating(&mut one);
    let mut id = 1;
    for _ in 0..60 {
        for _ in 0..random.below(30) {
            let count = one.list::<Part>(machine).len() as u32;
            if random.chance(0.4) && count > 0 {
                one.list_remove::<Part>(machine, random.below(count) as usize);
                continue;
            }
            let at =
                [random.below(40) as i16 - 20, random.below(30) as i16 - 15, random.below(40) as i16 - 20];
            let kind = 1 + random.below(5) as u16;
            let new = Part { id, turn: random.below(24) as u8, ..part(kind, at[0], at[1], at[2]) };
            // Now and then something that is damaged, with two parts in one cell.
            let fits = !matches!(can_build(&one, machine, &new), Err(Why::Taken(_)));
            if fits || random.chance(0.02) {
                one.list_push(machine, new);
                one.refresh::<Machines>();
                id += 1;
            }
        }
        prepare(&mut one);
        let mut fresh = world();
        let twin = floating(&mut fresh);
        fresh.list_set::<Part>(twin, one.list::<Part>(machine));
        prepare(&mut fresh);
        assert_eq!(one.list::<Solid>(machine), fresh.list::<Solid>(twin));
        assert_eq!(one.get::<Mass>(machine), fresh.get::<Mass>(twin));
        // The merged shapes fill what the parts fill, and nothing else.
        let (built, space) = (fresh.derived::<Machines>(), fresh.refresh::<Space>());
        for _ in 0..200 {
            let mut near = || (random.below(48) as i32 - 24) as f32 * 0.5 + 0.25;
            let at = Vec3::new(near(), near(), near());
            let here = built.of(twin).unwrap().part_at(built.of(twin).unwrap().cell_at(at));
            let form = here.and_then(|id| built.of(twin).unwrap().part(id)).map(|part| part.kind);
            let spot = Spot { at: at.wide(), place: twin, ..Spot::default() };
            let inside =
                !space.touching(&fresh, Form::ball(0.05), &spot, 0.0, What::layers(layer::SOLID)).is_empty();
            match form {
                Some(BLOCK | PLATE | STILT) => assert!(inside, "{at:?} should be solid"),
                None | Some(FRAME) => assert!(!inside, "{at:?} should be free"),
                _ => {}
            }
        }
    }
}

#[test]
fn a_ship_of_5_000_parts_breaks_in_two_with_its_crew() {
    let mut world = world();
    let ship = long_ship(&mut world, 90);
    let count = world.list::<Part>(ship).len();
    assert!(count >= 5000, "{count}");
    {
        let mut place = world.get_mut::<Place>(ship).unwrap();
        (place.velocity, place.spin) = (Vec3::new(3.0, 0.0, 0.0), Vec3::new(0.0, 0.2, 0.0));
        place.gravity = Vec3::new(0.0, -9.81, 0.0);
    }
    let someone = |world: &mut World, z: f64| {
        world.spawn((Spot { at: DVec3::new(4.0, 0.5, z), place: ship, ..Spot::default() }, Mass::default()))
    };
    let (front, back) = (someone(&mut world, 10.0), someone(&mut world, 170.0));
    let lamp_on = world.list::<Part>(ship).iter().find(|part| part.z > 340 && part.y == 7).unwrap().id;
    let lamp = world.spawn((
        Spot { at: DVec3::new(1.0, 3.0, 171.0), place: ship, ..Spot::default() },
        PartOf { part: lamp_on },
    ));
    tick(&mut world);
    let where_is = |world: &World, who: Entity| {
        let spot = *world.get::<Spot>(who).unwrap();
        (das_place::seen_from(world, &spot, Entity::NONE).0, spot.place)
    };
    let before = [front, back, lamp].map(|who| where_is(&world, who).0);
    // Everything in the 45th ring goes at once.
    let ring: Vec<u32> = world
        .list::<Part>(ship)
        .iter()
        .filter(|part| (180..184).contains(&part.z))
        .map(|part| part.id)
        .collect();
    let start = Instant::now();
    let new = harm(&mut world, ship, &ring.iter().map(|id| (*id, 1e6)).collect::<Vec<_>>());
    let took = start.elapsed().as_secs_f64() * 1e3;
    println!("{count} parts broke in two in {took:.2} ms");
    assert_eq!(new.len(), 1, "{new:?}");
    let loose = world.hear::<CameLoose>();
    assert_eq!(loose[0].from, ship);
    assert_eq!(world.hear::<Broken>().len(), ring.len());
    let (stays, goes) = (world.list::<Part>(ship).len(), world.list::<Part>(new[0]).len());
    assert_eq!(stays + goes + ring.len(), count);
    assert!(stays.abs_diff(goes) < 200, "{stays} and {goes}");
    // Nobody moved, and each is on the piece they stood on.
    let after = [front, back, lamp].map(|who| where_is(&world, who));
    for (before, (after, _)) in before.iter().zip(&after) {
        assert!(before.distance(*after) < 1e-9, "{before:?} became {after:?}");
    }
    assert_ne!(after[0].1, after[1].1, "they are apart now");
    assert_eq!(after[1].1, after[2].1, "the lamp stays with its part");
    // Both go on as they did, each around its own middle.
    let speed = |world: &World, machine: Entity| {
        let (place, mass) = (world.get::<Place>(machine).unwrap(), world.get::<Mass>(machine).unwrap());
        place.velocity + place.spin.cross(world.get::<Spot>(machine).unwrap().turn.turn(mass.middle))
    };
    let start = [ship, new[0]].map(|machine| speed(&world, machine));
    assert!(start[0].distance(start[1]) > 10.0, "a turning ship throws its ends apart");
    for _ in 0..30 {
        tick(&mut world);
        world.forget_mail();
    }
    for (machine, start) in [ship, new[0]].into_iter().zip(start) {
        assert!(
            speed(&world, machine).distance(start) < 0.1,
            "{start:?} became {:?}",
            speed(&world, machine)
        );
    }
}

#[test]
fn a_tower_on_the_ground_falls_when_its_foot_goes() {
    let mut world = world();
    let place = Place { gravity: Vec3::new(0.0, -9.81, 0.0), ..Place::default() };
    let ground = world.spawn((Spot::default(), place));
    let floor = Collider { size: Vec3::new(50.0, 1.0, 50.0), ..Collider::default() };
    world.spawn((Spot { at: DVec3::new(0.0, -0.5, 0.0), place: ground, ..Spot::default() }, floor));
    let spot = Spot { place: ground, ..Spot::default() };
    let tower = found(&mut world, spot, Place::default(), 0.5, true);
    prepare(&mut world);
    let mut ids = Vec::new();
    for y in 0..10 {
        for (x, z) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
            ids.push(build(&mut world, tower, Part { anchor: y == 0, ..part(BLOCK, x, y, z) }).unwrap());
        }
    }
    (0..60).for_each(|_| tick(&mut world));
    assert!(!world.has::<Mass>(tower), "it is part of the ground");
    // Three of four columns are cut, and it still stands.
    assert!(remove(&mut world, tower, &ids[4..7]).is_empty());
    // The last one goes, and all above comes down as one piece.
    let new = remove(&mut world, tower, &ids[7..8]);
    assert_eq!(new.len(), 1);
    assert_eq!((world.list::<Part>(tower).len(), world.list::<Part>(new[0]).len()), (4, 32));
    for _ in 0..240 {
        tick(&mut world);
        world.forget_mail();
    }
    let spot = world.get::<Spot>(new[0]).unwrap();
    let middle = spot.at + spot.turn.turn(world.get::<Mass>(new[0]).unwrap().middle).wide();
    assert!(middle.y < 2.8 && world.get::<Moving>(new[0]).unwrap().is_asleep(), "{middle:?}");
    // Without any of its foot, the rest of a tower is no longer held at all.
    let feet: Vec<u32> = world.list::<Part>(tower).iter().map(|part| part.id).collect();
    remove(&mut world, tower, &feet);
    assert!(!world.is_alive(tower), "nothing is left of it");
}

#[test]
fn a_hard_landing_breaks_the_nose_and_a_soft_one_does_not() {
    let fly = |speed: f32| {
        let mut world = world();
        let wall = Collider { size: Vec3::new(1.0, 60.0, 60.0), ..Collider::default() };
        world.spawn((Spot { at: DVec3::new(20.0, 0.0, 0.0), ..Spot::default() }, wall));
        let ship = long_ship(&mut world, 6);
        world.get_mut::<Place>(ship).unwrap().velocity = Vec3::new(speed, 0.0, 0.0);
        let before = world.list::<Part>(ship).len();
        for _ in 0..180 {
            tick(&mut world);
            crash(&mut world, 200.0);
            world.forget_mail();
        }
        let left: usize = world.lists::<Part>().map(|(_, parts)| parts.len()).sum();
        (before - left, world.get::<Place>(ship).unwrap().velocity.x)
    };
    let (soft, _) = fly(1.5);
    assert_eq!(soft, 0);
    let ((some, _), (many, speed)) = (fly(12.0), fly(40.0));
    println!("at 12 m/s {some} parts broke, at 40 m/s {many}");
    assert!(some > 0 && many > some * 2, "{some} and {many}");
    assert!(speed < 40.0, "the wall stopped it: {speed}");
}

#[test]
fn an_explosion_makes_a_hole_and_pushes() {
    let mut world = world();
    let ship = long_ship(&mut world, 10);
    let before = world.list::<Part>(ship).len();
    let spot = Spot { at: DVec3::new(0.2, 2.0, 10.0), place: ship, ..Spot::default() };
    world.refresh::<Space>();
    blast(&mut world, &spot, 2.5, 400.0, 2000.0);
    let after = world.list::<Part>(ship).len();
    assert!((8..80).contains(&(before - after)), "{} parts gone", before - after);
    let harmed = world.list::<Part>(ship).iter().filter(|part| part.harm > 0).count();
    assert!(harmed > 5, "those further away are only harmed: {harmed}");
    assert!(world.get::<Place>(ship).unwrap().velocity.x > 0.01, "away from the blast");
}

#[test]
fn looking_at_a_part_finds_it_and_the_free_cell_in_front() {
    let mut world = world();
    let turn = Quat::around(Vec3::Y, 0.7);
    let ship = found(
        &mut world,
        Spot { at: DVec3::new(100.0, 5.0, 3.0), turn, ..Spot::default() },
        Place::default(),
        0.5,
        false,
    );
    prepare(&mut world);
    let id = build(&mut world, ship, part(PLATE, 0, 0, 0)).unwrap();
    let id = build(&mut world, ship, part(BLOCK, 2, 1, 2)).unwrap().max(id);
    prepare(&mut world);
    world.refresh::<Space>();
    // From the side, along the X axis of the ship.
    let from = Vec3::new(5.0, 0.75, 1.25);
    let from = Spot { at: DVec3::new(100.0, 5.0, 3.0) + turn.turn(from).wide(), ..Spot::default() };
    let target = look_at(&world, &from, turn.turn(Vec3::new(-10.0, 0.0, 0.0))).unwrap();
    assert_eq!((target.machine, target.part, target.free, target.out), (ship, id, [3, 1, 2], [1, 0, 0]));
    let [x, y, z] = target.free.map(|part| part as i16);
    build(&mut world, ship, part(BLOCK, x, y, z)).unwrap();
}

fn names() -> BTreeMap<String, PartKind> {
    let hull = PartKind { number: BLOCK.into(), ..PartKind::default() };
    let plate = PartKind { number: PLATE.into(), wide: 4, deep: 4, ..PartKind::default() };
    [("hull".to_owned(), hull), ("plate".to_owned(), plate)].into()
}

#[test]
fn a_plan_builds_what_it_shows() {
    let text = "// A small raft\ncell 0.25\npart # hull color 2\npart = plate\nlayer\n====\n====\n====\n====#\n// On top\nlayer 2\n// Two of these\n#\n..#\n";
    let plan = Plan::read(text, &names()).unwrap();
    let found: Vec<_> = plan.parts.iter().map(|part| (part.kind, part.at())).collect();
    let (b, p) = (BLOCK, PLATE);
    assert_eq!(
        found,
        [(p, [0, 0, 0]), (b, [4, 0, 3]), (b, [0, 1, 0]), (b, [0, 2, 0]), (b, [2, 1, 1]), (b, [2, 2, 1])]
    );
    let mut world = world();
    let raft = plan.found(&mut world, Spot::default(), Place::default(), [-2, 0, -2], false);
    prepare(&mut world);
    assert_eq!(world.get::<Machine>(raft).unwrap().cell, 0.25);
    let id = build(&mut world, raft, part(BLOCK, 0, 1, -1));
    assert_eq!(id, Err(Why::Taken(5)), "two to the left and two to the front of where the text has it");
    assert_eq!(build(&mut world, raft, part(BLOCK, 0, 1, 0)), Ok(7));
}

#[test]
fn a_wrong_plan_says_where_and_why() {
    for (text, says) in [
        ("part # hul\nlayer\n#", "line 1: there is no part named hul. There are: hull, plate"),
        ("part # hull\nlayer\n#x", "line 3: x is not known. Add a line such as: part x hull"),
        ("part = plate\npart # hull\nlayer\n====\n#===", "line 5: column 1 is covered by = already"),
        ("part = plate\npart # hull\nlayer\n.#\n=", "line 5: column"),
        ("part # hull turn 24\nlayer\n#", "line 1: turn needs a number from 0 to 23"),
        ("cell big", "line 1: cell needs its size in metres"),
        ("hello", "line 1: this should be"),
        ("part # hull", "there are no parts"),
    ] {
        match Plan::read(text, &names()) {
            Err(why) => assert!(why.starts_with(says), "{why}, and not {says}"),
            // A plate below a block does not run into it.
            Ok(plan) => assert_eq!(plan.parts.len(), 2, "{says}"),
        }
    }
}

#[test]
fn damaged_machines_are_harmless() {
    let mut random = Random::new(2);
    for _ in 0..60 {
        let mut world = world();
        let cell = [0.5, 0.0, -1.0, f32::NAN, f32::INFINITY, 0.25][random.below(6) as usize];
        let machine = found(&mut world, Spot::default(), Place::default(), cell, random.chance(0.5));
        for _ in 0..40 {
            let mut any = || random.next_u64() as i16;
            let (x, y, z) = (any() % 9, any() % 9, any());
            let (id, kind) = (random.below(12), random.below(9) as u16);
            world.list_push(machine, Part { id, turn: random.next_u64() as u8, ..part(kind, x, y, z) });
        }
        for _ in 0..5 {
            tick(&mut world);
            world.forget_mail();
        }
        let ids: Vec<u32> = (0..12).collect();
        let some: Vec<(u32, f32)> =
            ids.iter().map(|id| (*id, [f32::NAN, -5.0, 1e30, 30.0][random.below(4) as usize])).collect();
        harm(&mut world, machine, &some);
        blast(&mut world, &Spot::default(), [f32::NAN, 3.0, -1.0][random.below(3) as usize], 50.0, 10.0);
        remove(&mut world, machine, &ids[..6]);
        tick(&mut world);
    }
}

#[test]
#[ignore = "budget: run in release by cargo xtask check"]
fn budget_5_000_parts() {
    let mut world = world();
    let ship = long_ship(&mut world, 90);
    let solids = world.list::<Solid>(ship).len();
    let mut best = [f64::MAX; 3];
    let mut time = |slot: usize, world: &mut World, work: &mut dyn FnMut(&mut World)| {
        let start = Instant::now();
        work(world);
        best[slot] = best[slot].min(start.elapsed().as_secs_f64() * 1e3);
    };
    for round in 0..20 {
        time(0, &mut world, &mut prepare);
        // One plate from the roof.
        let id = world
            .list::<Part>(ship)
            .iter()
            .rev()
            .filter(|part| part.kind == PLATE && part.y == 7)
            .nth(round)
            .unwrap()
            .id;
        time(1, &mut world, &mut |world| {
            assert!(remove(world, ship, &[id]).is_empty());
        });
    }
    // In two, at a new place each time.
    for round in 0..8_i16 {
        let mut fresh = self::world();
        let ship = long_ship(&mut fresh, 90);
        let cut = (40 + round) * 4;
        let ring: Vec<u32> = fresh
            .list::<Part>(ship)
            .iter()
            .filter(|part| part.z / 4 * 4 == cut)
            .map(|part| part.id)
            .collect();
        time(2, &mut fresh, &mut |world| assert_eq!(remove(world, ship, &ring).len(), 1));
    }
    let [idle, one, two] = best;
    println!(
        "5,000 parts as {solids} shapes: {idle:.3} ms when nothing changed, {one:.2} ms to lose a part, {two:.2} ms to break in two"
    );
    assert!(idle < 0.1 && one < 1.0 && two < 8.0, "over the budgets of 0.1, 1 and 8 ms");
}
/// The slow and simple way to find what hangs together, to compare with.
fn groups(world: &World, machine: Entity) -> Vec<Vec<u32>> {
    let parts = world.list::<Part>(machine);
    let mut group: Vec<usize> = (0..parts.len()).collect();
    let touch = |a: &Part, b: &Part| (a.x - b.x).abs() + (a.y - b.y).abs() + (a.z - b.z).abs() == 1;
    loop {
        let before = group.clone();
        for a in 0..parts.len() {
            for b in 0..parts.len() {
                if touch(&parts[a], &parts[b]) {
                    group[a] = group[a].min(group[b]);
                }
            }
        }
        if before == group {
            break;
        }
    }
    let mut out: Vec<Vec<u32>> = Vec::new();
    for one in 0..parts.len() {
        let mut ids: Vec<u32> = (0..parts.len()).filter(|i| group[*i] == one).map(|i| parts[i].id).collect();
        ids.sort_unstable();
        if !ids.is_empty() {
            out.push(ids);
        }
    }
    out
}

#[test]
fn every_piece_hangs_together_and_nothing_is_lost() {
    let mut random = Random::new(11);
    let mut splits = 0;
    for _ in 0..150 {
        let mut world = world();
        let machine = floating(&mut world);
        // A loose web of blocks, so that it falls into many pieces.
        let mut cells = vec![(0_i16, 0_i16, 0_i16)];
        for _ in 0..400 {
            let (x, y, z) = cells[random.below(cells.len() as u32) as usize];
            let step = if random.chance(0.5) { 1 } else { -1 };
            let new = [(x + step, y, z), (x, y + step, z), (x, y, z + step)][random.below(3) as usize];
            // Stringy, so that most parts hold something up. Now and then a loop.
            let near =
                |a: &(i16, i16, i16)| (a.0 - new.0).abs() + (a.1 - new.1).abs() + (a.2 - new.2).abs() == 1;
            let touching = cells.iter().filter(|cell| near(cell)).count();
            if !cells.contains(&new) && (touching == 1 || random.chance(0.1)) {
                cells.push(new);
            }
        }
        for (id, (x, y, z)) in cells.iter().enumerate() {
            world.list_push(machine, Part { id: id as u32 + 1, ..part(BLOCK, *x, *y, *z) });
        }
        prepare(&mut world);
        let count = cells.len() as u32;
        let gone: Vec<u32> = (0..1 + random.below(12)).map(|_| 1 + random.below(count)).collect();
        let new = remove(&mut world, machine, &gone);
        splits += new.len();
        let mut all: Vec<u32> = Vec::new();
        for one in new.iter().copied().chain([machine]).filter(|one| world.is_alive(*one)) {
            let groups = groups(&world, one);
            assert_eq!(groups.len(), 1, "{one} is in {} pieces", groups.len());
            all.extend(&groups[0]);
        }
        all.sort_unstable();
        let expected: Vec<u32> = (1..=count).filter(|id| !gone.contains(id)).collect();
        assert_eq!(all, expected);
    }
    assert!(splits > 300, "{splits}");
}
