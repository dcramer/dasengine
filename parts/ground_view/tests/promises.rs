//! Tests behind the promises in trust.toml. They look at the triangles themselves, so they need no graphics card.

use das_asset::{Contents, Outline, POINT_BYTES, Paint, Part, put_point, write};
use das_entity::{Entity, World};
use das_ground::{Lands, Recipe, Shell, dig, fell, fill, prepare, register};
use das_ground_view::{GroundView, MatterLook, Order, help, surface};
use das_math::{DVec3, Quat, Random, Vec3};
use das_physics::Ground;
use das_place::{Place, Spot};
use das_render::{Eye, MeshId, NoCard, Pack, Packed, Scene};
use std::{collections::BTreeMap, sync::Arc, time::Instant};

const PLANET: &str = "
radius 900
seed 5
bend scale 300 height 40
hills scale 260 height 26 rough 0.45
mountains scale 500 height 120 share 0.5 parts 900
craters scale 220 height 14 share 0.4
caves scale 60 height 3 depth 30
matter 1
matter 2 slope 0 34 below -5 1.5
matter 3 below 3 40 share 0.12 parts 7
";

const FIELDS: &str = "
wide 1500
seed 2
hills scale 90 height 9
mountains scale 700 height 160 share 0.4 parts 900
matter 1
matter 2 below -5 1
";

/// The pieces do not depend on where the picture is taken from: the land has its own eye.
const NOWHERE: Eye = Eye { turn: Quat::NONE, field_of_view: 1.2, at: DVec3::ZERO };

/// A land, someone who looks at it, and what they see.
struct Show {
    world: World,
    land: Entity,
    view: GroundView,
    meshes: BTreeMap<MeshId, Packed>,
    scene: Scene,
    eye: DVec3,
}

fn at(point: &[u8]) -> Vec3 {
    let part =
        |i: usize| f32::from_le_bytes([point[i * 4], point[i * 4 + 1], point[i * 4 + 2], point[i * 4 + 3]]);
    Vec3::new(part(0), part(1), part(2))
}

fn direction(random: &mut Random) -> Vec3 {
    let mut part = || random.between(-1.0, 1.0);
    Vec3::new(part(), part(), part()).direction_or(Vec3::Y)
}

impl Show {
    fn new(recipe: &str) -> Self {
        let mut world = World::new();
        world.register::<Spot>();
        world.register::<Place>();
        das_physics::register(&mut world);
        register(&mut world);
        world.tick = 1;
        let land = world.spawn((Spot::default(), Place::default()));
        Recipe::read(recipe).unwrap().put(&mut world, land);
        let mut view = GroundView::new(0);
        view.looks(0).matters.insert(2, MatterLook { surface: surface::SOIL, ..MatterLook::default() });
        let scene = Scene::empty(NOWHERE);
        let mut show = Self { world, land, view, meshes: BTreeMap::new(), scene, eye: DVec3::ZERO };
        show.tick();
        show
    }

    fn tick(&mut self) {
        self.world.tick += 1;
        prepare(&mut self.world);
        self.world.refresh_all();
    }

    fn shell(&mut self) -> Arc<Shell> {
        self.world.derived::<Lands>().of(self.land).unwrap().clone()
    }

    /// One picture. Everything it orders is there for the next one.
    fn picture(&mut self) {
        let lands = self.world.derived::<Lands>();
        let mut scene = Scene::empty(NOWHERE);
        let eye = self.eye;
        self.view.show(&lands, |_| (eye, Quat::NONE), &mut scene);
        for (id, mesh) in &scene.meshes {
            assert!(mesh.is_none());
            assert!(self.meshes.remove(id).is_some(), "{id:?} is given back, but was never there");
        }
        for body in &scene.bodies {
            assert!(self.meshes.contains_key(&body.mesh), "a piece is drawn without its mesh");
        }
        for (id, order) in &scene.orders {
            let made = help(order).unwrap();
            self.view.made(*id, &made);
            assert!(self.meshes.insert(*id, made).is_none(), "{id:?} is used twice");
        }
        self.scene = scene;
    }

    /// Until everything is as fine as it should be. Returns how many pictures that took.
    fn settle(&mut self) -> u32 {
        for picture in 1..400 {
            self.picture();
            if self.view.is_complete() {
                self.picture();
                return picture;
            }
        }
        panic!("{} pieces are still missing", self.view.missing);
    }

    /// Where a line first meets the front of a triangle: how far that is, and whether the surface there was hit from
    /// outside.
    fn meets(&self, from: DVec3, way: Vec3, most: f32) -> Option<f32> {
        let mut best: Option<f32> = None;
        for body in &self.scene.bodies {
            let mesh = &self.meshes[&body.mesh];
            let middle = (self.eye - from).narrow() + body.at;
            let along = middle.dot(way).clamp(0.0, most);
            if (middle - way * along).length() > mesh.reach {
                continue;
            }
            for triangle in mesh.order.chunks(3) {
                let [a, b, c] = [0, 1, 2].map(|i| middle + at(&mesh.points[triangle[i] as usize * 40..]));
                let (one, two) = (b - a, c - a);
                let out = one.cross(two);
                let facing = -way.dot(out);
                if facing <= 0.0 {
                    continue;
                }
                let far = -a.dot(out) / facing;
                let turned = way.cross(-a);
                let (u, v) = (-two.dot(turned) / facing, one.dot(turned) / facing);
                // A hair wider, because points on an edge belong to both sides.
                if far > 0.0 && far < best.unwrap_or(most) && u > -1e-4 && v > -1e-4 && u + v < 1.0002 {
                    best = Some(far);
                }
            }
        }
        best
    }
}

/// The first point of a line that is in the ground, by small steps.
fn into_ground(shell: &Shell, from: DVec3, way: Vec3, most: f32) -> Option<f32> {
    let mut far = 0.0;
    while far < most {
        let distance = shell.distance(from + (way * far).wide()).0;
        if distance <= 0.0 {
            return Some(far);
        }
        far += (distance * 0.5).max(0.02);
    }
    None
}

fn dig_about(show: &mut Show, middle: DVec3, count: u32, random: &mut Random) {
    for i in 0..count {
        let shell = show.shell();
        let near = shell.first_surface(middle + (direction(random) * random.between(2.0, 25.0)).wide());
        let near = near + (direction(random) * 2.0).wide();
        let radius = random.between(1.5, 5.0);
        if i % 4 == 3 {
            fill(&mut show.world, show.land, near, radius, 2).unwrap();
        } else {
            dig(&mut show.world, show.land, near, radius).unwrap();
        }
        show.tick();
    }
}

#[test]
fn there_are_no_holes_between_pieces() {
    let mut random = Random::new(1);
    let cases = [
        (PLANET, DVec3::new(500.0, 640.0, 390.0)),
        // Where two and where three of the six squares meet.
        (PLANET, DVec3::new(640.0, 640.0, 30.0)),
        (PLANET, DVec3::new(520.0, 520.0, 519.0)),
        (PLANET, DVec3::new(-520.0, -520.0, 519.0)),
        (FIELDS, DVec3::new(30.0, 0.0, -200.0)),
    ];
    for (recipe, start) in cases {
        let mut show = Show::new(recipe);
        let shell = show.shell();
        let on = shell.first_surface(start);
        let up = shell.field().grid.up(on);
        dig_about(&mut show, on, 24, &mut random);
        show.eye = on + (up * 25.0).wide();
        show.settle();
        let shell = show.shell();
        let levels: Vec<u8> = show.view.pieces().iter().map(|(_, tile)| tile.level).collect();
        assert!(levels.iter().max() > levels.iter().min(), "only one size of piece");
        let (mut hits, mut through) = (0, 0);
        for case in 0..900 {
            let way = (direction(&mut random) - up * 0.4).direction_or(-up);
            // From the eye, and from somewhere above the ground around it.
            let from =
                if case % 3 == 0 { show.eye } else { show.eye + (direction(&mut random) * 24.0).wide() };
            if shell.distance(from).0 < 0.3 {
                continue;
            }
            let Some(far) = into_ground(&shell, from, way, 600.0) else { continue };
            hits += 1;
            let found = show.meets(from, way, 2000.0);
            // Nothing at all, or only the far side of the world, is a hole.
            if found.is_none_or(|found| found > far * 1.3 + 40.0) {
                through += 1;
                println!("case {case}: meets the ground after {far} m, but the picture after {found:?}");
            }
        }
        assert!(hits > 400, "only {hits}");
        assert_eq!(through, 0, "of {hits} lines");
    }
}

#[test]
fn there_are_no_holes_from_space() {
    let mut random = Random::new(3);
    let mut show = Show::new(PLANET);
    let shell = show.shell();
    let mut hits = 0;
    for side in [Vec3::new(1.0, 1.0, 1.0), Vec3::new(-1.0, 1.0, 0.1), Vec3::new(0.1, -1.0, -1.0)] {
        show.eye = (side.direction_or(Vec3::Y) * 2600.0).wide();
        show.settle();
        // Along the edges of the six squares, where neighbours count their cells in different ways.
        for case in 0..700 {
            let along = random.between(-1.0, 1.0);
            let near = [Vec3::new(1.0, 1.0, along), Vec3::new(1.0, along, 1.0), Vec3::new(along, 1.0, 1.0)]
                [case % 3];
            let near =
                Vec3::new(near.x * side.x.signum(), near.y * side.y.signum(), near.z * side.z.signum());
            let near = near.direction_or(Vec3::Y) * 850.0 + direction(&mut random) * 12.0;
            let way = (near.wide() - show.eye).narrow().direction_or(Vec3::Y);
            let Some(far) = into_ground(&shell, show.eye, way, 4000.0) else { continue };
            hits += 1;
            let found = show.meets(show.eye, way, 6000.0);
            assert!(found.is_some_and(|found| found < far + 80.0), "a gap at {near:?}: {found:?}, not {far}");
        }
    }
    assert!(hits > 1200, "only {hits}");
}

#[test]
fn what_is_seen_is_what_is_stood_on() {
    let mut random = Random::new(2);
    let mut show = Show::new(PLANET);
    let on = show.shell().first_surface(DVec3::new(-300.0, 500.0, 700.0));
    dig_about(&mut show, on, 30, &mut random);
    show.eye = on + DVec3::new(0.0, 3.0, 0.0);
    show.settle();
    let shell = show.shell();
    let (mut points, mut far_off, mut triangles, mut wrong) = (0, 0, 0, 0);
    let fine: Vec<_> = show.view.pieces().into_iter().filter(|(_, tile)| tile.level == 0).collect();
    assert!(fine.len() > 20, "{}", fine.len());
    for body in &show.scene.bodies {
        let mesh = &show.meshes[&body.mesh];
        // Only the finest pieces near the eye, which are 16 m wide.
        if mesh.reach > 30.0 || body.at.length() > 60.0 {
            continue;
        }
        let point = |i: u32| at(&mesh.points[i as usize * POINT_BYTES..]);
        let facing = |i: u32| {
            let part = &mesh.points[i as usize * POINT_BYTES + 12..];
            Vec3::from_array(
                [0, 2, 4].map(|k| f32::from(i16::from_le_bytes([part[k], part[k + 1]])) / 32_767.0),
            )
        };
        for triangle in mesh.order.chunks(3) {
            let [a, b, c] = [triangle[0], triangle[1], triangle[2]];
            let out = (point(b) - point(a)).cross(point(c) - point(a));
            let there = |i: u32| show.eye + (body.at + point(i)).wide();
            // Skirts hang behind the surface.
            let distances = [a, b, c].map(|i| shell.distance(there(i)).0);
            if distances.iter().any(|distance| *distance < -0.35) {
                continue;
            }
            points += 1;
            far_off += u32::from(distances.iter().any(|distance| distance.abs() > 0.12));
            triangles += 1;
            wrong += u32::from(out.dot(facing(a) + facing(b) + facing(c)) < 0.0);
        }
    }
    println!("{far_off} of {points} are more than 12 cm off, {wrong} of {triangles} face the wrong way");
    assert!(points > 20_000 && far_off * 50 < points, "{far_off} of {points} are more than 12 cm off");
    assert!(wrong * 100 < triangles, "{wrong} of {triangles} triangles face the wrong way");
}

#[test]
fn a_hole_is_seen_two_pictures_later() {
    let mut show = Show::new(FIELDS);
    let on = show.shell().first_surface(DVec3::new(100.0, 0.0, 40.0));
    show.eye = on + DVec3::new(0.0, 1.8, 0.0);
    show.settle();
    let before = show.meets(show.eye, -Vec3::Y, 50.0).unwrap();
    assert!((1.6..2.0).contains(&before), "{before}");
    let pieces = show.view.pieces();
    dig(&mut show.world, show.land, on, 2.0).unwrap();
    show.tick();
    show.picture();
    // The old ground stays until the new one is there.
    assert!(show.meets(show.eye, -Vec3::Y, 50.0).is_some());
    show.picture();
    let after = show.meets(show.eye, -Vec3::Y, 50.0).unwrap();
    assert!((3.5..4.1).contains(&after), "{after}");
    assert_eq!(pieces, show.view.pieces());
}

#[test]
fn walking_and_flying_away_leaves_nothing_behind() {
    let mut show = Show::new(PLANET);
    let on = show.shell().first_surface(DVec3::new(0.0, 900.0, 10.0));
    let mut most = 0;
    for step in 0..60 {
        let far = f64::from(step) * 40.0;
        show.eye = on + DVec3::new(far, 2.0 + far * 0.8, 0.0);
        for _ in 0..12 {
            show.picture();
            assert!(!show.scene.bodies.is_empty() || step == 0, "the world is gone at step {step}");
        }
        most = most.max(show.meshes.len());
    }
    show.settle();
    for _ in 0..600 {
        show.picture();
    }
    let left = show.meshes.len();
    assert!(left < 120 && left < most / 2, "{left} of {most} meshes are still there from far away");
    show.world.despawn(show.land);
    show.tick();
    show.picture();
    show.picture();
    assert_eq!(show.meshes.len(), 0);
}

#[test]
fn damaged_orders_are_explained() {
    let mut show = Show::new(FIELDS);
    let mut scene = Scene::empty(NOWHERE);
    let lands = show.world.derived::<Lands>();
    show.view.show(&lands, |_| (DVec3::ZERO, Quat::NONE), &mut scene);
    let bytes = &scene.orders[0].1;
    let order = Order::from_bytes(bytes).unwrap();
    assert_eq!(order.to_bytes(), *bytes);
    let mut random = Random::new(7);
    for cut in 0..bytes.len() {
        assert!(help(&bytes[..cut]).is_err());
    }
    for _ in 0..60 {
        let mut damaged = bytes.clone();
        let at = random.below(bytes.len() as u32) as usize;
        damaged[at] ^= 1 << random.below(8);
        // It may still be an order, or not. It must only end.
        let _ = help(&damaged);
    }
}

/// A small green world with a sea.
const GREEN: &str = "
radius 500
seed 4
sea 0
bend scale 340 height 30
hills scale 300 height 24 rough 0.4
matter 1
matter 2 slope 0 36 below -6 0.4 height 2 90
grow 1 on 2 every 8 share 0.5 parts 60 height 3 60 slope 30 size 0.7 1.3 trunk 0.25 tall 8
grow 2 every 12 share 0.4 parts 60 slope 40 size 0.4 1.5 trunk 0.9 tall 1.4

look 2 color 0.3 0.4 0.2 surface grass blades 0.4 0.5 0.2 tall 0.4 thick 60
plant 1 tree
plant 2 stone
air high 300 thick 0.04 0.10 0.24
water color 0.01 0.06 0.07 clear 7
";

fn green() -> Show {
    let mut show = Show::new(GREEN);
    *show.view.looks(0) = das_ground_view::Looks::read(GREEN).unwrap().1;
    let on = show.shell().first_surface(DVec3::new(60.0, 500.0, 30.0));
    show.eye = on + on.narrow().direction_or(Vec3::Y).wide() * 1.7;
    for _ in 0..300 {
        show.picture();
    }
    show
}

#[test]
fn what_grows_is_seen_where_people_bump_into_it() {
    let mut show = green();
    let (shell, eye) = (show.shell(), show.eye);
    let there = shell.field().grid.locate(eye);
    let (x, y) = (there.x as i32, there.y as i32);
    let seen: Vec<Vec3> = show
        .scene
        .copies
        .iter()
        .filter(|copies| copies.kinds.iter().any(|kind| kind.casts))
        .flat_map(|copies| copies.list.iter().map(|copy| copies.at + copies.turn.turn(copy.at)))
        .collect();
    let mut many = 0;
    for which in 0..2 {
        for grown in shell.grown(which, there.face, [x - 250, y - 250], [x + 250, y + 250]) {
            let foot = (grown.foot - eye).narrow();
            let off = seen.iter().map(|at| at.distance(foot)).fold(f32::MAX, f32::min);
            // What is seen may stand a little deeper, so that no root hangs in the air.
            assert!(off < 0.6, "{grown:?} is {off} m from anything that is seen");
            many += 1;
        }
    }
    println!("{many} things close by, {} seen up to the horizon", seen.len());
    assert!(many > 40 && seen.len() > many * 2);
}

/// A file with two boxes that are not in the middle of their own space.
fn two_boxes() -> Vec<u8> {
    let outline =
        |name: &str, low, high| Outline { name: name.to_owned(), low, high, errors: vec![0.0, 0.1] };
    let shapes = vec![
        outline("stone", Vec3::new(2.0, 5.0, -1.0), Vec3::new(4.0, 6.0, 1.0)),
        outline("log", Vec3::new(-0.1, 0.0, -2.0), Vec3::new(0.1, 0.2, 2.0)),
    ];
    let mut parts = vec![Part::Contents(Contents { skins: Vec::new(), shapes })];
    for (shape, level) in [(0, 1), (1, 1), (0, 0), (1, 0)] {
        let mut mesh = Packed { order: vec![0, 1, 2], ..Packed::default() };
        for at in [Vec3::ZERO, Vec3::X, Vec3::Y] {
            put_point(&mut mesh.points, at, Vec3::Z, [0.0; 2], &Paint::default());
        }
        parts.push(Part::Level { shape, level, mesh });
    }
    write(&parts)
}

#[test]
fn scans_take_the_place_of_stand_ins_and_stand_on_the_ground() {
    let more = "
grow 7 every 13 slope 40 size 0.7 1.4 trunk 0.15 tall 0.3 long 3
plant 2 stone
import 2 color 1 0.5 0.5 stone
import 7 log
";
    let text = format!("{GREEN}{more}");
    let mut show = Show::new(&text);
    *show.view.looks(0) = das_ground_view::Looks::read(&text).unwrap().1;
    let pack = Pack::default();
    show.view.use_pack(pack.clone());
    let on = show.shell().first_surface(DVec3::new(60.0, 500.0, 30.0));
    show.eye = on + on.narrow().direction_or(Vec3::Y).wide() * 1.7;
    let mut card = NoCard::default();
    let shell = show.shell();
    let there = shell.field().grid.locate(show.eye);
    let (x, y) = (there.x as i32, there.y as i32);
    // Where the middle of the lower side of every copy of an imported shape is, and how large it is.
    let feet = |show: &Show| -> Vec<(Vec3, f32, Vec3)> {
        let mut found = Vec::new();
        for copies in &show.scene.copies {
            for copy in copies.list.iter() {
                let kind = &copies.kinds[usize::from(copy.kind())];
                // Only imported meshes have such numbers here.
                let imported = kind.levels.iter().any(|(mesh, _)| mesh.0 < 4);
                let low = if kind.reach > 5.0 { Vec3::new(3.0, 5.2, 0.0) } else { Vec3::new(0.0, 0.03, 0.0) };
                if imported {
                    let at = copy.at + copy.turn().turn(low) * copy.size;
                    let long = copy.turn().turn(Vec3::Z);
                    found.push((copies.at + copies.turn.turn(at), copy.size, copies.turn.turn(long)));
                }
            }
        }
        found
    };
    for _ in 0..300 {
        show.picture();
    }
    assert!(feet(&show).is_empty());
    let stand_ins = show.view.grown();
    pack.more(&two_boxes()).unwrap();
    while pack.take_one(&mut card).unwrap() {
        show.picture();
    }
    for _ in 0..300 {
        show.picture();
    }
    let feet = feet(&show);
    println!("{} imported of {} things", feet.len(), show.view.grown());
    assert!(show.view.grown() >= stand_ins);
    let growths = &shell.field().recipe().growths;
    let (mut stones, mut logs) = (0, 0);
    for (which, growth) in growths.iter().enumerate().filter(|(_, growth)| [2, 7].contains(&growth.number)) {
        for grown in shell.grown(which, there.face, [x - 200, y - 200], [x + 200, y + 200]) {
            let foot = (grown.foot - show.eye).narrow();
            let near = feet.iter().min_by(|a, b| a.0.distance(foot).total_cmp(&b.0.distance(foot)));
            let (at, size, long) = near.copied().unwrap();
            assert!(at.distance(foot) < 0.05, "{} is {} m from its foot", growth.number, at.distance(foot));
            if growth.number == 7 {
                // Four metres long in the file, and it has to be as long as what people bump into.
                assert!((size * 4.0 - growth.long * grown.size).abs() < 0.01);
                assert!(
                    long.dot(grown.stands().turn(Vec3::X)).abs() > 0.999,
                    "a log lies across its solid part"
                );
                logs += 1;
            } else {
                let room =
                    growth.trunk * growth.trunk * 4.0 * growth.tall * grown.size * grown.size * grown.size;
                assert!((size * size * size * 4.0 / room - 1.0).abs() < 0.01, "a stone of another size");
                stones += 1;
            }
        }
    }
    assert!(stones > 10 && logs > 10, "{stones} stones and {logs} logs");
}

/// The fifth surface of a land counts as much as the first, wherever there is much of it.
#[test]
fn every_piece_of_ground_wears_what_lies_on_it() {
    let text = "radius 500\nseed 4\nhills scale 300 height 24 rough 0.4\nmatter 1\nmatter 2 height -100 -60\n\
        matter 3 height -100 -60\nmatter 4 height -100 -60\nmatter 5 slope 0 80\n\
        look 1 surface rock\nlook 2 surface soil\nlook 3 surface sand\nlook 4 surface grass\nlook 5 surface snow\n";
    let mut show = Show::new(text);
    *show.view.looks(0) = das_ground_view::Looks::read(text).unwrap().1;
    show.settle();
    let (mut points, mut snow) = (0, 0.0);
    for body in &show.scene.bodies {
        for point in show.meshes[&body.mesh].points.chunks(40) {
            let (surfaces, shares) = (&point[32..36], &point[36..40]);
            let all: u32 = shares.iter().map(|share| u32::from(*share)).sum();
            assert!((250..=260).contains(&all), "a point has {all} of 255 of any surface: {surfaces:?}");
            let own = surfaces.iter().zip(shares).filter(|(surface, _)| **surface == 15);
            snow += own.map(|(_, share)| f32::from(*share) / 255.0).sum::<f32>();
            points += 1;
        }
    }
    let part = snow / points as f32;
    println!("{points} points, {:.0}% snow", part * 100.0);
    assert!(part > 0.8, "only {part} of it is snow");
}

/// Another thread finds what grows, and it does not know what people did there.
#[test]
fn a_tree_that_was_felled_before_somebody_came_is_not_there() {
    let on = {
        let bare = Show::new(GREEN).shell();
        bare.nearest_grown(bare.first_surface(DVec3::new(60.0, 500.0, 30.0)), 80.0).expect("trees").foot
    };
    let seen = |felled: bool| {
        let mut show = Show::new(GREEN);
        *show.view.looks(0) = das_ground_view::Looks::read(GREEN).unwrap().1;
        if felled {
            assert!(fell(&mut show.world, show.land, on, 1.0).unwrap().is_some());
            show.tick();
        }
        show.eye = on + on.narrow().direction_or(Vec3::Y).wide() * 1.7;
        (0..300).for_each(|_| {
            show.picture();
        });
        let foot = (on - show.eye).narrow();
        let all = show.scene.copies.iter().filter(|copies| copies.kinds.iter().any(|kind| kind.casts));
        let feet = all.flat_map(|c| c.list.iter().map(|copy| c.at + c.turn.turn(copy.at)));
        feet.map(|at| at.distance(foot)).fold(f32::MAX, f32::min)
    };
    let (before, after) = (seen(false), seen(true));
    assert!(before < 0.6 && after > 0.6, "{before} m away before, {after} m after");
}

#[test]
fn woods_go_away_when_nobody_is_there() {
    let mut show = green();
    let most = show.meshes.len();
    assert!(show.scene.copies.len() > 20, "{} lists", show.scene.copies.len());
    show.eye = DVec3::new(0.0, 60_000.0, 0.0);
    for _ in 0..700 {
        show.picture();
    }
    assert!(show.scene.copies.is_empty(), "{} lists", show.scene.copies.len());
    show.world.despawn(show.land);
    show.tick();
    show.picture();
    show.picture();
    // Trees themselves are kept: there are few, and the next wood wants them.
    let left = show.meshes.len();
    assert!(left < 60 && left < most / 3, "{left} of {most} meshes are left");
}

#[test]
fn sky_and_sea_belong_to_the_land_around_the_eye() {
    let show = green();
    let (sea, air) = (show.scene.sea.unwrap(), show.scene.atmosphere.unwrap());
    let height = show.eye.length() - 500.0;
    assert!((f64::from(sea.height) - height).abs() < 0.01 && sea.radius == 500.0, "{sea:?}");
    assert!((f64::from(air.height) - height).abs() < 0.01, "{air:?}");
    let down = (-show.eye).narrow().direction_or(Vec3::Y);
    assert!(sea.up.dot(down) < -0.999 && air.middle.direction_or(Vec3::Y).dot(down) > 0.999);
    let mut bare = Show::new(FIELDS);
    bare.picture();
    assert!(bare.scene.sea.is_none() && bare.scene.atmosphere.is_none());
}

#[test]
fn in_a_lake_its_own_water_is_all_around() {
    // Well above the sea, where there is room for one.
    let bare = Show::new(GREEN).shell();
    let mut random = Random::new(3);
    let lake = |at: DVec3| format!("{GREEN}\nlake at {} {} {} wide 40 deep 6", at.x, at.y, at.z);
    let tries = (0..60).map(|_| bare.first_surface(direction(&mut random).wide() * 500.0));
    let at =
        tries.filter(|at| Recipe::read(&lake(*at)).is_ok()).max_by(|a, b| a.length().total_cmp(&b.length()));
    let (at, text) = at.map(|at| (at, lake(at))).expect("there is room for a lake");
    let mut show = Show::new(&text);
    *show.view.looks(0) = das_ground_view::Looks::read(&text).unwrap().1;
    let shell = show.shell();
    let bed = shell.first_surface(at);
    let up = bed.narrow().direction_or(Vec3::Y).wide();
    let deep = shell.water_over(bed).expect("there is a lake");
    assert!(deep > 4.0, "{deep} m deep");
    let mut sea_from = |high: f32| {
        show.eye = bed + up * f64::from(high);
        show.picture();
        (show.scene.sea.unwrap(), show.scene.streams.len())
    };
    // Over it one sees its surface, and the sea is far below.
    let (sea, strips) = sea_from(deep + 1.0);
    assert!(sea.height > 5.0 && sea.radius == 500.0 && strips > 0, "{sea:?}, {strips} strips");
    let (sea, strips) = sea_from(deep - 2.0);
    assert!((sea.height + 2.0).abs() < 0.05 && strips == 0, "{sea:?}, {strips} strips");
    let level = (bed.length() as f32) + deep;
    assert!((sea.radius - level).abs() < 0.05, "{sea:?}, and the lake stands at {level}");
}

#[test]
fn a_dry_cave_below_the_sea_has_no_sea_in_it() {
    let mut show = Show::new(GREEN);
    let shell = show.shell();
    let mut random = Random::new(5);
    let mut tries = (0..400).map(|_| shell.first_surface(direction(&mut random).wide() * 500.0));
    let shore = tries.find(|at| (502.0..504.0).contains(&at.length())).expect("low land");
    let up = shore.narrow().direction_or(Vec3::Y).wide();
    let middle = up * 494.0;
    dig(&mut show.world, show.land, middle, 3.0).unwrap();
    show.tick();
    show.eye = middle;
    show.picture();
    let sea = show.scene.sea.unwrap();
    assert!(sea.height > 200.0, "the eye is in the dry, {} m over the sea", sea.height);
    // Dug through the level of the sea, and seen from above.
    dig(&mut show.world, show.land, up * 500.0, 3.0).unwrap();
    show.tick();
    show.eye = up * 506.0;
    show.picture();
    let holes = &show.scene.dry_holes;
    assert_eq!(holes.len(), 1, "{holes:?}");
    assert!((holes[0].0.length() - 6.0).abs() < 0.05 && show.scene.sea.unwrap().height > 5.0, "{holes:?}");
}

#[test]
fn grass_stays_short_beside_a_log_and_does_not_grow_through_it() {
    // Everything is a meadow here, and the logs are the only solid things on it.
    let logs = "\ngrow 7 every 11 share 0.9 parts 60 slope 40 size 1.5 1.6 trunk 0.2 tall 0.4 long 4\nplant 7 stone\n";
    let kept = GREEN.lines().filter(|line| !line.starts_with("grow") && !line.starts_with("plant"));
    let text = kept.collect::<Vec<_>>().join("\n") + logs;
    let mut show = Show::new(&text);
    *show.view.looks(0) = das_ground_view::Looks::read(&text).unwrap().1;
    let on = show.shell().first_surface(DVec3::new(60.0, 500.0, 30.0));
    show.eye = on + on.narrow().direction_or(Vec3::Y).wide() * 1.7;
    for _ in 0..300 {
        show.picture();
    }
    let shell = show.shell();
    let there = shell.field().grid.locate(show.eye);
    let (x, y) = (there.x as i32, there.y as i32);
    let which = 0;
    let growth = shell.field().recipe().growths[which];
    let logs = shell.grown(which, there.face, [x - 30, y - 30], [x + 30, y + 30]);
    // The highest point of the grass over the ground, beside a log and away from all of them.
    let (mut beside, mut away, mut inside, mut seen) = (0.0_f32, 0.0_f32, 0, 0);
    for copies in
        show.scene.copies.iter().filter(|copies| copies.kinds[0].sways > 0.0 && !copies.kinds[0].casts)
    {
        let mesh = &show.meshes[&copies.kinds[0].levels[0].0];
        for i in 0..mesh.points.len() / POINT_BYTES {
            let part =
                |at: usize| f32::from_le_bytes(mesh.points[i * POINT_BYTES + at..][..4].try_into().unwrap());
            let point = copies.at + copies.turn.turn(Vec3::new(part(0), part(4), part(8)));
            if point.length() > 25.0 {
                continue;
            }
            let mut near = f32::MAX;
            for log in &logs {
                let along = log.stands().turn(Vec3::X);
                let off = point - (log.foot - show.eye).narrow();
                let half = growth.long * 0.5 * log.size - growth.trunk * log.size;
                // Over the ground: grass on the far side of a log is not on it.
                let flat = off - along * off.dot(along).clamp(-half, half);
                let flat = flat - log.up * flat.dot(log.up).max(0.0);
                near = near.min(flat.length() - growth.trunk * log.size);
            }
            let high =
                shell.distance(show.eye + point.wide()).0.min(shell.above_first(show.eye + point.wide()));
            seen += 1;
            if near < -0.12 {
                inside += 1;
            } else if near < 0.05 {
                beside = beside.max(high);
            } else if near > 1.5 {
                away = away.max(high);
            }
        }
    }
    println!(
        "{seen} points of grass, {beside} m high beside a log and {away} m elsewhere, {inside} inside of one"
    );
    assert!(seen > 10_000 && inside == 0, "{inside} of {seen} are inside a log");
    assert!(away > 0.35 && beside > 0.02 && beside < away * 0.55, "{beside} m and {away} m");
}

#[test]
fn damaged_orders_for_plants_and_grass_end_in_an_error_or_a_mesh() {
    let mut show = Show::new(GREEN);
    *show.view.looks(0) = das_ground_view::Looks::read(GREEN).unwrap().1;
    let on = show.shell().first_surface(DVec3::new(60.0, 500.0, 30.0));
    show.eye = on + on.narrow().direction_or(Vec3::Y).wide() * 1.7;
    // The first byte says what an order is for.
    let mut orders: BTreeMap<u8, Vec<u8>> = BTreeMap::new();
    for _ in 0..300 {
        let lands = show.world.derived::<Lands>();
        let (mut scene, eye) = (Scene::empty(NOWHERE), show.eye);
        show.view.show(&lands, |_| (eye, Quat::NONE), &mut scene);
        for (id, order) in scene.orders {
            show.view.made(id, &help(&order).unwrap());
            orders.entry(order[0]).or_insert(order);
        }
    }
    assert_eq!(orders.len(), 4, "ground, plants, grass, and what grows on a square");
    let mut random = Random::new(9);
    for (kind, order) in orders {
        let made = help(&order).unwrap();
        assert!(made.order.is_empty() != made.facts.is_empty(), "kind {kind}");
        for cut in (0..order.len()).step_by(3) {
            assert!(help(&order[..cut]).is_err(), "kind {kind} cut to {cut}");
        }
        for _ in 0..60 {
            let mut damaged = order.clone();
            damaged[random.below(order.len() as u32) as usize] ^= 1 << random.below(8);
            let _ = help(&damaged);
        }
    }
    let error = help(&[77]).unwrap_err();
    assert!(error.contains("order"), "{error}");
}

#[test]
fn mistakes_in_looks_are_explained() {
    for (line, says) in [
        ("kind moss", "kind needs a whole number"),
        ("air thick 1 1 1", "air needs high of at least 1 m"),
        ("air high 300 wind 4", "wind is not known here. Use high, thick, dust or color"),
        ("water waves", "waves needs a number"),
        ("water depth 3", "depth is not known here. Use color, clear, waves or foam"),
        ("plant 1 palm", "palm is no kind of plant"),
        ("import rock", "import needs the number of what grows"),
        ("import 5 color 1 1 rock", "color needs three numbers from 0 to 1"),
        ("import 5 color 1 1 1 // rock", "needs the name of at least one shape"),
    ] {
        let error = das_ground_view::Looks::read(&format!("\n{line}")).unwrap_err();
        assert!(error.starts_with("line 2: ") && error.contains(says), "{line}: {error}");
    }
}

#[test]
#[ignore = "budget"]
fn budget_ground_view() {
    let mut show = Show::new(PLANET);
    let on = show.shell().first_surface(DVec3::new(100.0, 900.0, 10.0));
    show.eye = on + DVec3::new(0.0, 2.0, 0.0);
    let start = Instant::now();
    let pictures = show.settle();
    let made = show.meshes.len();
    let each = start.elapsed().as_secs_f64() * 1e3 / made as f64;
    let mut least = f64::MAX;
    for i in 0..60 {
        show.eye.x += f64::from(i % 2) * 0.1;
        let start = Instant::now();
        show.picture();
        least = least.min(start.elapsed().as_secs_f64() * 1e3);
    }
    let bytes: usize = show.meshes.values().map(|mesh| mesh.points.len() + mesh.order.len() * 4).sum();
    println!(
        "ground view: {each:.2} ms for one of {made} pieces, {least:.2} ms to choose {} for a picture, {pictures} pictures until all are there, {:.0} MB",
        show.view.drawn,
        bytes as f64 / 1e6
    );
    assert!(each < 8.0 && least < 1.0 && show.view.drawn < 700);
}
