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

fn surface(shell: &Shell) -> Vec<Point> {
    let wet: BTreeMap<Column, (DVec3, f32, f32)> =
        shell.pools().filter_map(|(key, at, deep)| Some((key, (at, shell.pool_level(key)?, deep)))).collect();
    let around =
        |(face, x, y): Column| (-1..=1).flat_map(move |i| (-1..=1).map(move |j| (face, x + i, y + j)));
    // Into the banks as well, and the land hides what is too much. Where water runs on, it ends.
    let mut banks: BTreeMap<Column, f32> = BTreeMap::new();
    let mut open: BTreeSet<Column> = BTreeSet::new();
    for (key, (_, level, _)) in &wet {
        for other in around(*key).filter(|other| !wet.contains_key(other)) {
            // The middle of the column next to it, on this level.
            let (low, high) = (
                shell.pool_corner(other, *level),
                shell.pool_corner((other.0, other.1 + 1, other.2 + 1), *level),
            );
            let middle = (low + high) * 0.5;
            let solid = shell.distance(middle).0 < 0.25;
            if solid
                || shell
                    .water_over(middle - shell.field().grid.up(middle).wide() * 0.1)
                    .is_some_and(|over| over > 0.0)
            {
                let bank = banks.entry(other).or_insert(*level);
                *bank = bank.max(*level);
            } else {
                open.insert(other);
            }
        }
    }
    open.retain(|key| !banks.contains_key(key));
    let corner = |(face, x, y): Column, own: f32| {
        let four = [(face, x - 1, y - 1), (face, x - 1, y), (face, x, y - 1), (face, x, y)];
        let (mut sum, mut count, mut deepest) = (0.0, 0.0, 0.0_f32);
        for (_, level, deep) in four.iter().filter_map(|key| wet.get(key)) {
            sum += level;
            count += 1.0;
            deepest = deepest.max(*deep);
        }
        // A thin sheet that runs on goes down to the ground at its front. Deep water does not end in a wedge.
        if count > 0.0 && deepest < FRONT && four.iter().any(|key| open.contains(key)) {
            sum -= deepest * count;
        }
        shell.pool_corner((face, x, y), if count > 0.0 { sum / count } else { own })
    };
    let mut all: BTreeMap<Column, f32> = banks;
    all.extend(wet.iter().map(|(key, (_, level, _))| (*key, *level)));
    let mut points = Vec::new();
    let mut last: Option<Column> = None;
    for (key, level) in &all {
        let (face, x, y) = *key;
        let up = shell.field().grid.up(shell.pool_corner(*key, *level));
        let mut add = |y: i32, starts: bool| {
            let (left, right) = (corner((face, x, y), *level), corner((face, x + 1, y), *level));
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
        if last != Some((face, x, y - 1)) {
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
}
