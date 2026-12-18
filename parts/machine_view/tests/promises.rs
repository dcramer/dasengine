//! Tests behind the promises in trust.toml.

use das_asset::{Contents, Outline, POINT_BYTES, Packed};
use das_entity::{Entity, World};
use das_forces::Driven;
use das_machine_view::{MachineView, PartLook, Shards, Trails, plain_part};
use das_machines::{
    HOLLOW, Machine, Machines, Part, PartKind, Wheel, WheelKind, found, prepare, register, remove,
};
use das_math::{DVec3, Quat, Random, Vec3};
use das_model::MeshPoint;
use das_place::{Place, Spot};
use das_render::{Eye, MeshId, NoCard, Pack, Scene};
use std::collections::BTreeSet;

fn world() -> World {
    let mut world = World::new();
    world.register::<Spot>();
    world.register::<Place>();
    das_physics::register(&mut world);
    das_forces::register(&mut world);
    register(&mut world);
    world.tick = 1;
    world.spawn(PartKind { number: 1, ..PartKind::default() });
    world.spawn(PartKind { number: 2, wide: 4, deep: 4, ..PartKind::default() });
    world
}

fn hall(world: &mut World, size: i16) -> Entity {
    let machine = found(world, Spot::default(), Place::default(), 0.5, false);
    let mut id = 0;
    for x in 0..size {
        for z in 0..size {
            id += 1;
            world.list_push(
                machine,
                Part { id, kind: 2, x: x * 4, z: z * 4, color: (x % 3) as u8, ..Part::default() },
            );
        }
    }
    for x in 0..size * 4 {
        for y in 1..8 {
            id += 1;
            world.list_push(machine, Part { id, kind: 1, x, y, ..Part::default() });
        }
    }
    world.get_mut::<Machine>(machine).unwrap().next = id + 1;
    prepare(world);
    machine
}

fn view() -> MachineView {
    let mut view = MachineView::new(100);
    for kind in 1..=2 {
        let color = Vec3::new(0.5, 0.5, 0.5);
        let look = PartLook {
            mesh: MeshId(kind),
            color,
            roughness: 0.5,
            metal: 0.0,
            painted: true,
            glass: None,
            worn: None,
        };
        view.add(kind as u16, look);
    }
    view.colors = vec![Vec3::new(1.0, 1.0, 1.0), Vec3::new(1.0, 0.2, 0.2), Vec3::new(0.2, 0.2, 1.0)];
    view
}

fn show(view: &mut MachineView, machines: &Machines, machine: Entity, at: Vec3) -> Scene {
    let mut scene = Scene::empty(Eye { turn: Quat::NONE, field_of_view: 1.0, at: DVec3::ZERO });
    view.show(machines, [(machine, at, Quat::NONE)].into_iter(), &|_, _| 1.0, &mut scene);
    scene
}

#[test]
fn near_it_is_drawn_part_by_part_and_far_away_as_blocks() {
    let mut world = world();
    let machine = hall(&mut world, 12);
    let parts = world.list::<Part>(machine).to_vec();
    let count = parts.len();
    let (machines, mut view) = (world.derived::<Machines>(), view());
    let near = show(&mut view, &machines, machine, Vec3::new(-12.0, -1.0, -12.0));
    assert_eq!(near.bodies.len(), count, "each part once");
    for kind in 1..=2 {
        let drawn = near.bodies.iter().filter(|body| body.mesh == MeshId(kind)).count();
        let there = parts.iter().filter(|part| u32::from(part.kind) == kind).count();
        assert_eq!(drawn, there, "parts of kind {kind} wear the model of their kind");
    }
    assert!(!near.rough.is_empty() && near.rough.len() < count / 4, "{} boxes", near.rough.len());
    // Far away it turns into a few meshes over some pictures.
    let blocks = machines.of(machine).unwrap().blocks().count();
    let far = Vec3::new(0.0, 0.0, -200.0);
    let mut made = 0;
    for _ in 0..blocks {
        let scene = show(&mut view, &machines, machine, far);
        assert!(scene.meshes.len() <= 2, "no picture waits for many");
        made += scene.meshes.len();
    }
    assert_eq!(made, blocks);
    let scene = show(&mut view, &machines, machine, far);
    assert_eq!((scene.bodies.len(), scene.meshes.len()), (blocks, 0));
}

#[test]
fn blocks_that_lie_side_by_side_become_plates() {
    let mut world = world();
    let machine = found(&mut world, Spot::default(), Place::default(), 0.5, false);
    // A wall of 5 by 1 by 4 blocks, whose first row has another colour.
    let mut id = 0;
    for x in 0..5 {
        for z in 0..4 {
            id += 1;
            let color = u8::from(x == 0);
            world.list_push(machine, Part { id, kind: 1, x, z, color, ..Part::default() });
        }
    }
    prepare(&mut world);
    let pack = Pack::default();
    let mut view = view();
    view.join(1, [2, 2, 1], &pack, "square");
    view.join(1, [4, 1, 1], &pack, "row");
    let near = Vec3::new(-1.0, -1.0, -4.0);
    let count = |scene: &Scene, meshes: [MeshId; 3]| {
        meshes.map(|mesh| scene.bodies.iter().filter(|body| body.mesh == mesh).count())
    };
    let scene = show(&mut view, &world.derived::<Machines>(), machine, near);
    assert_eq!(
        count(&scene, [MeshId(1), MeshId(3), MeshId(4)]),
        [20, 0, 0],
        "no plate has arrived yet, so all blocks are there"
    );
    // The first numbers are those of the plain models.
    let names = ["other", "another", "third", "square", "row"];
    let one = Vec3::new(1.0, 1.0, 1.0);
    let outline = |name: &str| Outline { name: name.to_owned(), low: -one, high: one, errors: vec![0.0] };
    let shapes = names.map(outline).to_vec();
    let mut file = vec![das_asset::Part::Contents(Contents { skins: Vec::new(), shapes })];
    for shape in 0..names.len() {
        let mesh = Packed { points: vec![0; POINT_BYTES * 3], order: vec![0, 1, 2], ..Packed::default() };
        file.push(das_asset::Part::Level { shape, level: 0, mesh });
    }
    pack.ask_all();
    pack.more(&das_asset::write(&file)).unwrap();
    let mut card = NoCard::default();
    while pack.take_one(&mut card).unwrap() {}
    let [square, row] = ["square", "row"].map(|name| pack.mesh(name, 1.0).unwrap());
    let all = [MeshId(1), square, row];
    assert!(square != MeshId(1) && row != MeshId(1));
    let scene = show(&mut view, &world.derived::<Machines>(), machine, near);
    assert_eq!(count(&scene, all), [0, 4, 1], "four squares in one colour, and a row in the other");
    let laid = scene.bodies.iter().find(|body| body.mesh == row).unwrap();
    assert!(
        (laid.at - near - Vec3::new(0.25, 0.25, 1.0)).length() < 1e-4,
        "the row lies at {:?}",
        laid.at - near
    );
    assert!(laid.turn.turn(Vec3::X).z.abs() > 0.99, "it was not turned to where it fits");
    // One that is hit is seen by itself, and so are those that shared its plate.
    assert!(world.list_edit::<Part>(machine, 0, |part| part.harm = 100));
    world.tick += 1;
    prepare(&mut world);
    let scene = show(&mut view, &world.derived::<Machines>(), machine, near);
    assert_eq!(count(&scene, all), [4, 4, 0]);
}

#[test]
fn a_change_remakes_one_block_and_the_end_gives_all_back() {
    let mut world = world();
    let machine = hall(&mut world, 12);
    let mut view = view();
    let far = Vec3::new(0.0, 0.0, -200.0);
    let machines = world.derived::<Machines>();
    let blocks = machines.of(machine).unwrap().blocks().count();
    (0..blocks).for_each(|_| drop(show(&mut view, &machines, machine, far)));
    assert!(remove(&mut world, machine, &[1]).is_empty());
    let machines = world.derived::<Machines>();
    let scene = show(&mut view, &machines, machine, far);
    let remade: Vec<bool> = scene.meshes.iter().map(|(_, mesh)| mesh.is_some()).collect();
    assert_eq!(remade, [false, true], "the old one ends and one new one is made");
    assert_eq!(scene.bodies.len(), blocks);
    world.despawn(machine);
    let machines = world.refresh::<Machines>();
    let scene = show(&mut view, &machines, machine, far);
    assert_eq!(scene.meshes.iter().filter(|(_, mesh)| mesh.is_none()).count(), blocks);
}

#[test]
fn unknown_kinds_and_damaged_parts_are_harmless() {
    let mut random = Random::new(3);
    let mut world = world();
    let machine = found(&mut world, Spot::default(), Place::default(), 0.5, false);
    for _ in 0..300 {
        let mut any = || random.next_u64() as i16;
        let part = Part { x: any() % 40, y: any(), z: any() % 40, kind: any() as u16 % 5, ..Part::default() };
        world.list_push(
            machine,
            Part {
                id: random.below(200),
                color: random.next_u64() as u8,
                turn: random.next_u64() as u8,
                ..part
            },
        );
    }
    prepare(&mut world);
    let machines = world.derived::<Machines>();
    let mut view = view();
    for at in [Vec3::ZERO, Vec3::new(500.0, 0.0, 0.0), Vec3::new(f32::NAN, 0.0, 0.0)] {
        show(&mut view, &machines, machine, at);
    }
}

#[test]
fn every_side_of_a_plain_part_faces_out() {
    for kind in [das_physics::form::BOX, das_physics::form::WEDGE] {
        let mesh = plain_part(Vec3::new(1.0, 0.5, 2.0), kind, MeshPoint::default());
        let middle =
            mesh.points.iter().fold(Vec3::ZERO, |sum, point| sum + point.at) / mesh.points.len() as f32;
        for t in mesh.order.chunks(3) {
            let [a, b, c] = [t[0], t[1], t[2]].map(|i| mesh.points[i as usize]);
            let out = (b.at - a.at).cross(c.at - a.at);
            // The ends of a ramp's sides come together in one line, and that is fine.
            if out.length() > 1e-6 {
                assert!(out.dot(a.at + b.at + c.at - middle * 3.0) > 0.0, "a triangle faces in");
                assert!(out.dot(a.facing) > -1e-4, "it is lit from the wrong side");
            }
        }
    }
}

#[test]
#[ignore = "budget: run in release by cargo xtask check"]
fn budget_a_large_ship_nearby() {
    let mut world = world();
    let machine = hall(&mut world, 26);
    let count = world.list::<Part>(machine).len();
    let (machines, mut view) = (world.derived::<Machines>(), view());
    let mut best = f64::MAX;
    let mut bodies = 0;
    for _ in 0..50 {
        let start = std::time::Instant::now();
        bodies = show(&mut view, &machines, machine, Vec3::new(-20.0, -1.0, -20.0)).bodies.len();
        best = best.min(start.elapsed().as_secs_f64() * 1e3);
    }
    println!("{count} parts take {best:.3} ms of each picture, as {bodies} bodies");
    assert!(best < 0.5, "{best} ms, and 0.5 is the most");
}

#[test]
fn shards_fly_away_from_the_blow_and_are_gone_in_the_end() {
    let world = world();
    let eye = Spot::default();
    let mut shards = Shards::default();
    let spot = Spot { at: DVec3::new(0.0, 0.0, -10.0), ..Spot::default() };
    let size = Vec3::new(2.0, 2.0, 0.5);
    let show = |shards: &mut Shards, now: f64| {
        let mut scene = Scene::empty(Eye { turn: Quat::NONE, field_of_view: 1.0, at: DVec3::ZERO });
        shards.show(&world, &eye, now, &mut scene);
        scene.items
    };
    // The blow came from the left, and the ship moved on at 30 m/s.
    let from = Some(DVec3::new(-3.0, 0.0, -10.0));
    shards.add((spot, Vec3::Z * -30.0), size, Vec3::new(1.0, 0.0, 0.0), from, 8.0, 5.0);
    let items = show(&mut shards, 5.0);
    assert!(!items.is_empty() && items.iter().all(|item| (item.at - spot.at.narrow()).length() < 1.2));
    let later = show(&mut shards, 6.0);
    let middle = later.iter().fold(Vec3::ZERO, |sum, item| sum + item.at) * (1.0 / later.len() as f32);
    assert!(middle.x > 2.0 && (middle.z + 40.0).abs() < 4.0, "{middle:?}");
    // Broken plates stay thin.
    assert!(later.iter().all(|item| item.size.z <= 0.25 && item.size.x <= 0.5));
    let names: BTreeSet<u64> = later.iter().map(|item| item.id).collect();
    assert_eq!(names.len(), later.len());
    assert!(show(&mut shards, 20.0).is_empty() && shards.is_empty());
    for i in 0..5000 {
        shards.add((spot, Vec3::ZERO), Vec3::ZERO, Vec3::ZERO, None, 1.0, 30.0 + f64::from(i) * 1e-4);
    }
    assert!(shards.len() <= 600, "{}", shards.len());
    assert!(show(&mut shards, 31.0).iter().all(|item| item.at.is_finite() && item.size.is_finite()));
}

#[test]
fn wheels_roll_and_are_never_part_of_a_block() {
    let mut world = world();
    world.spawn((PartKind { number: 3, form: HOLLOW, ..PartKind::default() }, WheelKind::default()));
    let land = world.spawn((Spot::default(), Place::default()));
    let spot = Spot { place: land, ..Spot::default() };
    let car = found(&mut world, spot, Place::default(), 0.5, false);
    for (id, (kind, x)) in [(1, 0), (3, 1)].into_iter().enumerate() {
        world.list_push(car, Part { id: id as u32 + 1, kind, x, ..Part::default() });
    }
    world.get_mut::<Machine>(car).unwrap().next = 3;
    world.insert(car, Driven { velocity: Vec3::new(0.0, 0.0, -1.0), ..Driven::default() });
    prepare(&mut world);
    world.refresh_all();
    let mut view = view();
    let look = PartLook {
        mesh: MeshId(3),
        color: Vec3::X,
        roughness: 0.5,
        metal: 0.0,
        painted: false,
        glass: None,
        worn: None,
    };
    view.add(3, look);
    let machines = world.derived::<Machines>();
    let wheel = |view: &mut MachineView, now: f64, far: f32| {
        view.roll(&world, now);
        let scene = show(view, &machines, car, Vec3::new(0.0, 0.0, -far));
        let body = scene.bodies.iter().find(|body| body.mesh == MeshId(3)).cloned();
        (body.expect("the wheel is drawn"), scene.rough.len())
    };
    let (before, rough) = wheel(&mut view, 1.0, 5.0);
    assert_eq!(rough, 1, "only the block next to it is a box");
    // It hangs down from its part, which is in the middle of its cell.
    assert!((before.at.y - (0.25 - 0.35)).abs() < 1e-3, "{:?}", before.at);
    let (after, _) = wheel(&mut view, 1.2, 5.0);
    // A fifth of a metre around a wheel of half a metre: its top goes ahead.
    let top = after.turn.turn(before.turn.inverse().turn(Vec3::Y));
    assert!((top.z + das_math::sin(0.4)).abs() < 1e-3, "{top:?}");
    // Far away it is still apart from the mesh of its block.
    wheel(&mut view, 1.3, 100.0);
}

#[test]
fn wheels_leave_one_track_without_gaps_and_only_on_soft_ground() {
    let mut world = world();
    let land = world.spawn((Spot::default(), Place::default()));
    let car = world.spawn(Spot { place: land, ..Spot::default() });
    let kind = WheelKind::default();
    // It runs on the ground a metre to the right, and the car goes to the right as well as ahead, as on ice.
    let at = Vec3::new(1.0, kind.radius, 0.0);
    let wheel = Wheel { part: 1, kind, at, turn: Quat::NONE, speed: 9.0, on: land };
    let mut trails = Trails::default();
    let eye = Spot { at: DVec3::new(0.0, 2.0, 0.0), place: land, ..Spot::default() };
    let tracks = |trails: &mut Trails, world: &World, now: f64| {
        let mut scene = Scene::empty(Eye { turn: Quat::NONE, field_of_view: 1.0, at: DVec3::ZERO });
        trails.show(world, &eye, now, &mut scene);
        scene
    };
    let way = Vec3::new(0.6, 0.0, -0.8);
    let hard_from = 12.0;
    for i in 0..=200 {
        let far = i as f32 * 0.1;
        world.get_mut::<Spot>(car).unwrap().at = (way * far).wide();
        let soft = |on: Entity, _: &Spot| (on == land && far < hard_from).then_some(Vec3::new(0.4, 0.3, 0.2));
        trails.follow(&world, &[(car, wheel)], soft, f64::from(i) / 60.0);
    }
    let scene = tracks(&mut trails, &world, 3.4);
    assert!(!scene.puffs.is_empty(), "it was fast enough for dust");
    let marks = scene.marks;
    let long: f32 = marks.iter().map(|mark| mark.size[1] * 2.0).sum();
    assert!((long - hard_from).abs() < 0.7, "{long} m of tracks on {hard_from} m of soft ground");
    for pair in marks.windows(2) {
        let (end, start) =
            (pair[0].at + pair[0].top * pair[0].size[1], pair[1].at - pair[1].top * pair[1].size[1]);
        assert!(end.distance(start) < 0.01, "a gap from {end:?} to {start:?}");
    }
    let first = marks[0];
    assert!(first.top.dot(way) > 0.999 && first.way.dot(Vec3::Y) > 0.999, "{first:?}");
    assert!((first.at.x - 1.0).abs() < 0.4 && (first.at.y + 2.0).abs() < 1e-3, "{first:?}");
    // Whoever is put somewhere else did not drive there, and one in the air touches nothing.
    let before = trails.len();
    let soft = |_: Entity, _: &Spot| Some(Vec3::X);
    world.get_mut::<Spot>(car).unwrap().at = DVec3::new(0.0, 0.0, 40.0);
    trails.follow(&world, &[(car, wheel)], soft, 4.0);
    world.get_mut::<Spot>(car).unwrap().at = DVec3::new(0.0, 0.0, 41.0);
    trails.follow(&world, &[(car, Wheel { on: Entity::NONE, ..wheel })], soft, 4.1);
    assert_eq!(trails.len(), before);
    // They do not stay for ever, nor longer than what they are on.
    assert!(tracks(&mut trails, &world, 60.0).puffs.is_empty());
    world.despawn(land);
    tracks(&mut trails, &world, 61.0);
    assert!(trails.is_empty());
}
