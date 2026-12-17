//! The surface of water that people let loose by digging.

use das_entity::Entity;
use das_ground::Shell;
use das_math::{DVec3, Quat, Vec3};
use das_physics::Ground;
use das_render::Stream;
use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
    sync::{Arc, Weak},
};

type Column = (u8, i32, i32);
/// And which of its floors: 0 for the open ground.
type Basin = (u8, i32, i32, i16);

/// A point of a strip over the water, in the place.
#[derive(Clone, Copy, Debug)]
struct Point {
    left: DVec3,
    right: DVec3,
    flow: Vec3,
    fall: f32,
    starts: bool,
}

/// Metres. Water that is deeper has no front that runs over dry ground.
const FRONT: f32 = 0.3;

/// The surfaces of all lands, worked out again only when their water moved.
#[derive(Default)]
pub(crate) struct Pools(HashMap<Entity, (Weak<Shell>, Vec<Point>)>);

impl Pools {
    /// Adds what is within `far` metres of the eye.
    pub fn show(
        &mut self,
        land: Entity,
        shell: &Arc<Shell>,
        (eye, turn): (DVec3, Quat),
        far: f64,
        out: &mut Vec<Stream>,
    ) {
        let (known, points) = self.0.entry(land).or_default();
        if known.as_ptr() != Arc::as_ptr(shell) {
            *points = surface(shell);
            *known = Arc::downgrade(shell);
        }
        let mut starts = true;
        for point in points.iter() {
            let middle = (point.left + point.right) * 0.5;
            starts |= point.starts;
            if middle.distance(eye) > far {
                starts = true;
                continue;
            }
            out.push(Stream {
                at: turn.turn((middle - eye).narrow()),
                side: turn.turn(((point.right - point.left) * 0.5).narrow()),
                flow: turn.turn(point.flow),
                fall: point.fall,
                hides: 1.0,
                starts,
            });
            starts = false;
        }
    }
}

/// In hollows, water of two columns belongs together if it stands no further apart than this. Metres.
const STEP: f32 = 1.5;

/// All water: how high it stands and how deep it is, by column and floor.
struct Wet(BTreeMap<Basin, (f32, f32)>);

impl Wet {
    /// The water of a column that goes on from water on this floor and level.
    fn near(&self, (face, x, y): Column, floor: i16, level: f32) -> Option<(f32, f32)> {
        let here = self.0.range((face, x, y, i16::MIN)..=(face, x, y, i16::MAX));
        let far =
            |key: &Basin, other: f32| if key.3 == 0 && floor == 0 { 0.0 } else { (other - level).abs() };
        let near = here.map(|(key, one)| (far(key, one.0), *one)).filter(|(far, _)| *far < STEP);
        near.min_by(|a, b| a.0.total_cmp(&b.0)).map(|(_, one)| one)
    }
}

fn surface(shell: &Shell) -> Vec<Point> {
    let wet = shell.pools().filter_map(|(key, _, deep)| Some((key, (shell.pool_level(key)?, deep))));
    let wet = Wet(wet.collect());
    // Into the banks as well, and the land hides what is too much. Where water runs on, it ends.
    let mut banks: BTreeMap<Basin, f32> = BTreeMap::new();
    let mut open: BTreeSet<Basin> = BTreeSet::new();
    for ((face, x, y, floor), (level, _)) in &wet.0 {
        let around = (-1..=1).flat_map(|i| (-1..=1).map(move |j| (*face, x + i, y + j)));
        for (face, x, y) in around.filter(|other| wet.near(*other, *floor, *level).is_none()) {
            // The middle of the column next to it, on this level.
            let (low, high) =
                (shell.pool_corner((face, x, y), *level), shell.pool_corner((face, x + 1, y + 1), *level));
            let middle = (low + high) * 0.5;
            let solid = shell.distance(middle).0 < 0.25;
            let key = (face, x, y, *floor);
            if solid
                || shell
                    .water_over(middle - shell.field().grid.up(middle).wide() * 0.1)
                    .is_some_and(|over| over > 0.0)
            {
                let bank = banks.entry(key).or_insert(*level);
                *bank = bank.max(*level);
            } else {
                open.insert(key);
            }
        }
    }
    open.retain(|key| !banks.contains_key(key));
    let corner = |(face, x, y, floor): Basin, own: f32| {
        let four = [(face, x - 1, y - 1), (face, x - 1, y), (face, x, y - 1), (face, x, y)];
        let (mut sum, mut count, mut deepest) = (0.0, 0.0, 0.0_f32);
        for (level, deep) in four.iter().filter_map(|key| wet.near(*key, floor, own)) {
            sum += level;
            count += 1.0;
            deepest = deepest.max(deep);
        }
        // A thin sheet that runs on goes down to the ground at its front. Deep water does not end in a wedge.
        if count > 0.0 && deepest < FRONT && four.iter().any(|(f, x, y)| open.contains(&(*f, *x, *y, floor)))
        {
            sum -= deepest * count;
        }
        shell.pool_corner((face, x, y), if count > 0.0 { sum / count } else { own })
    };
    let mut all: BTreeMap<Basin, f32> = banks;
    all.extend(wet.0.iter().map(|(key, (level, _))| (*key, *level)));
    let mut points = Vec::new();
    let mut last: Option<Basin> = None;
    for (key, level) in &all {
        let (face, x, y, floor) = *key;
        let up = shell.field().grid.up(shell.pool_corner((face, x, y), *level));
        let mut add = |y: i32, starts: bool| {
            let (left, right) =
                (corner((face, x, y, floor), *level), corner((face, x + 1, y, floor), *level));
            let flow = shell.water_flow((left + right) * 0.5 - up.wide() * 0.05);
            let across = (right - left).narrow();
            // Steep where the water goes down fast.
            let fall = across.dot(up).abs() / across.along_plane(up).length().max(0.1);
            points.push(Point {
                left,
                right,
                flow,
                fall: fall.max((flow.length() - 1.5) * 0.25).max(0.0),
                starts,
            });
        };
        if last != Some((face, x, y - 1, floor)) {
            add(y, true);
        }
        add(y + 1, false);
        last = Some(*key);
    }
    points
}

#[cfg(test)]
mod tests {
    use super::*;
    use das_entity::World;
    use das_ground::{Lands, Recipe, dig, prepare, register, run_water};
    use das_place::{Place, Spot};

    #[test]
    fn water_that_runs_is_drawn_as_high_as_it_stands() {
        let mut world = World::default();
        register(&mut world);
        let place = world.spawn((Place::default(), Spot::default()));
        let text =
            "wide 300\nseed 4\nsea -20\nhills scale 400 height 1\nmatter 1\nlake at 0 0 0 wide 30 deep 4\n";
        Recipe::read(text).unwrap().put(&mut world, place);
        prepare(&mut world);
        let shell = |world: &World| world.derived_before::<Lands>().unwrap().of(place).unwrap().clone();
        let level = shell(&world).field().recipe().bends[0].level;
        for x in 12..24 {
            dig(&mut world, place, DVec3::new(f64::from(x), f64::from(level), 0.0), 2.0).unwrap();
        }
        let mut pools = Pools::default();
        let mut out = Vec::new();
        pools.show(place, &shell(&world), (DVec3::ZERO, Quat::NONE), 500.0, &mut out);
        assert!(out.is_empty());
        for _ in 0..60 * 120 {
            world.tick += 1;
            prepare(&mut world);
            run_water(&mut world);
        }
        prepare(&mut world);
        let ground = shell(&world);
        pools.show(place, &ground, (DVec3::ZERO, Quat::NONE), 500.0, &mut out);
        assert!(out.len() > 40, "{} points", out.len());
        assert!(out[0].starts);
        // At rest it is as level as the lake.
        let off = out.iter().map(|point| (point.at.y - level).abs()).fold(0.0, f32::max);
        println!("{} points, at most {off:.3} m off", out.len());
        assert!(off < 0.12, "a point is {off} m off");
        let over = |at: Vec3| ground.distance(at.wide()).0;
        assert!(out.iter().any(|point| over(point.at + point.side) < 0.0), "it reaches into its banks");
        out.clear();
        pools.show(place, &ground, (DVec3::X * 900.0, Quat::NONE), 500.0, &mut out);
        assert!(out.is_empty(), "too far away");
    }

    #[test]
    fn water_in_a_cave_is_drawn_in_the_cave() {
        let mut world = World::default();
        register(&mut world);
        let place = world.spawn((Place::default(), Spot::default()));
        let text =
            "wide 300\nseed 4\nsea -20\nhills scale 400 height 1\nmatter 1\nlake at 0 0 0 wide 30 deep 4\n";
        Recipe::read(text).unwrap().put(&mut world, place);
        prepare(&mut world);
        let shell = |world: &World| world.derived_before::<Lands>().unwrap().of(place).unwrap().clone();
        let level = f64::from(shell(&world).field().recipe().bends[0].level);
        // A tunnel from the bed of the lake to a hall under the plain.
        dig(&mut world, place, DVec3::new(38.0, level - 7.0, 0.0), 3.5).unwrap();
        for step in 0..32 {
            let x = 8.0 + f64::from(step) * 0.9;
            dig(&mut world, place, DVec3::new(x, level - 3.5 - (x - 8.0) * 0.1, 0.0), 1.4).unwrap();
        }
        for _ in 0..60 * 15 {
            world.tick += 1;
            prepare(&mut world);
            run_water(&mut world);
        }
        prepare(&mut world);
        let ground = shell(&world);
        let mut out = Vec::new();
        Pools::default().show(place, &ground, (DVec3::ZERO, Quat::NONE), 500.0, &mut out);
        let hall: Vec<_> =
            out.iter().filter(|p| (p.at.wide().x - 38.0).abs() < 2.0 && p.at.z.abs() < 2.0).collect();
        println!("{} points, {} of them in the hall", out.len(), hall.len());
        assert!(hall.len() > 5, "nothing is drawn in the hall");
        for point in hall {
            let under = f64::from(point.at.y) - level;
            assert!((-10.8..-3.0).contains(&under), "a point is {under} m from the level of the lake");
        }
    }
}
