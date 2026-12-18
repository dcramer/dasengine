//! How fire goes from one cell to the next.

use crate::{Blaze, Burns, CELL, Flame, Fuel, SIDE, Warm};
use das_entity::{Entity, World};
use das_math::{DVec3, Vec3, mixed};
use das_place::{Spot, up_at};
use std::collections::{BTreeMap, BTreeSet};

/// Ticks from one look at a block to the next.
const EVERY: u32 = 15;
/// Seconds after which a burnt cell is forgotten, so that it can burn again.
const FORGETS: f32 = 300.0;
/// More cells than this never burn at once.
const MOST: usize = 12_000;
/// With less air than this a flame goes out.
const THIN: f32 = 0.2;

/// Something that the rules may want to know.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct News {
    pub place: Entity,
    /// The middle of the cell.
    pub at: DVec3,
    pub kind: u8,
    /// It is burnt now. Otherwise it caught fire.
    pub over: bool,
}

type Cell = [i64; 3];
type Where = (Entity, [i32; 3]);

fn cell_of(at: DVec3) -> Cell {
    [at.x, at.y, at.z].map(|part| (part / CELL).floor() as i64)
}

fn middle_of(cell: Cell) -> DVec3 {
    let [x, y, z] = cell.map(|part| (part as f64 + 0.5) * CELL);
    DVec3::new(x, y, z)
}

/// The block that a cell is in, and where in it.
fn split(cell: Cell) -> ([i32; 3], [u8; 3]) {
    let side = i64::from(SIDE);
    (cell.map(|part| part.div_euclid(side) as i32), cell.map(|part| part.rem_euclid(side) as u8))
}

fn index(inside: [u8; 3]) -> usize {
    inside.iter().fold(0, |sum, part| sum * SIDE as usize + usize::from(*part).min(SIDE as usize - 1))
}

fn corner_of(block: [i32; 3]) -> DVec3 {
    let [x, y, z] = block.map(|part| f64::from(part) * f64::from(SIDE) * CELL);
    DVec3::new(x, y, z)
}

fn blazes(world: &World) -> BTreeMap<Where, Entity> {
    let all = world.view::<(&Blaze, &Spot)>();
    // The middle of the block, so that nothing hangs on the last digit.
    let half = DVec3::new(0.5, 0.5, 0.5) * CELL;
    all.map(|(blaze, (_, spot))| ((spot.place, split(cell_of(spot.at + half)).0), blaze)).collect()
}

fn blaze_at(world: &mut World, all: &mut BTreeMap<Where, Entity>, place: Entity, block: [i32; 3]) -> Entity {
    *all.entry((place, block))
        .or_insert_with(|| world.spawn((Spot { at: corner_of(block), place, ..Spot::default() }, Blaze {})))
}

fn light(world: &mut World, blaze: Entity, [x, y, z]: [u8; 3], fuel: &Fuel, chance: f32) {
    // No two cells burn equally long, or a whole front would go out at once.
    let seconds = fuel.seconds * (0.7 + 0.6 * chance);
    let flame = Flame { since: world.tick, seconds, hot: fuel.hot, x, y, z, kind: fuel.kind };
    world.list_push(blaze, flame);
}

/// The same number from 0 to 1 for a cell and a tick on every machine.
fn chance(cell: Cell, tick: u32) -> f32 {
    let all = cell.iter().fold(u64::from(tick), |sum, part| mixed(sum, *part as u64));
    (all >> 40) as f32 / (1_u64 << 24) as f32
}

/// Sets everything on fire that can burn within `reach` metres of a point. Says how many cells caught fire.
pub fn ignite(world: &mut World, burns: &impl Burns, place: Entity, at: DVec3, reach: f32) -> usize {
    if !at.is_finite() || !reach.is_finite() {
        return 0;
    }
    let mut all = blazes(world);
    let reach = f64::from(reach.clamp(0.0, 30.0));
    let far = DVec3::new(reach, reach, reach);
    let (low, high, mut count) = (cell_of(at - far), cell_of(at + far), 0);
    for x in low[0]..=high[0] {
        for y in low[1]..=high[1] {
            for z in low[2]..=high[2] {
                let cell = [x, y, z];
                let middle = middle_of(cell);
                // Always the cell itself, however small the spark.
                if middle.distance(at) > reach + CELL * 0.5 && cell != cell_of(at) {
                    continue;
                }
                let (block, inside) = split(cell);
                if all.get(&(place, block)).is_some_and(|blaze| knows(world, *blaze, inside)) {
                    continue;
                }
                let Some(fuel) = burns.fuel(world, place, middle) else { continue };
                if burns.air(world, place, middle) < THIN || burns.wet(world, place, middle) > 0.8 {
                    continue;
                }
                let blaze = blaze_at(world, &mut all, place, block);
                light(world, blaze, inside, &fuel, chance(cell, world.tick));
                count += 1;
            }
        }
    }
    count
}

fn knows(world: &World, blaze: Entity, [x, y, z]: [u8; 3]) -> bool {
    world.list::<Flame>(blaze).iter().any(|flame| [flame.x, flame.y, flame.z] == [x, y, z])
}

/// Puts out what burns within `reach` metres of a point. It counts as burnt. Says how many flames that were.
pub fn douse(world: &mut World, place: Entity, at: DVec3, reach: f32, seconds: f32) -> usize {
    let mut count = 0;
    for ((_, block), blaze) in blazes(world).into_iter().filter(|((own, _), _)| *own == place) {
        let corner = corner_of(block);
        for i in 0..world.list::<Flame>(blaze).len() {
            let flame = world.list::<Flame>(blaze)[i];
            let old = world.tick.wrapping_sub(flame.since) as f32 * seconds;
            if old < flame.seconds && (corner + flame.middle()).distance(at) <= f64::from(reach) {
                world.list_edit::<Flame>(blaze, i, |flame| flame.seconds = old);
                count += 1;
            }
        }
    }
    count
}

/// Lets all fires burn for one tick, and says what caught fire and what is burnt. Call it in each tick. `seconds` is how
/// long that is.
pub fn run(world: &mut World, burns: &impl Burns, seconds: f32) -> Vec<News> {
    let (mut all, mut news) = (blazes(world), Vec::new());
    let count: usize = all.values().map(|blaze| world.list::<Flame>(*blaze).len()).sum();
    let mut left = MOST.saturating_sub(count);
    let step = EVERY as f32 * seconds;
    // Not all blocks in the same tick.
    let turn = |block: &[i32; 3]| block.iter().fold(0, |sum: u32, part| sum.wrapping_add(*part as u32));
    let now: Vec<(Where, Entity)> = all
        .iter()
        .filter(|((_, block), _)| world.tick.wrapping_add(turn(block)) % EVERY == 0)
        .map(|(at, blaze)| (*at, *blaze))
        .collect();
    let mut warmed: BTreeMap<Where, BTreeMap<[u8; 3], f32>> = BTreeMap::new();
    for ((place, block), blaze) in now {
        let corner = corner_of(block);
        let base = cell_of(corner + DVec3::new(0.5, 0.5, 0.5) * CELL);
        let mut kept: Vec<Flame> = Vec::new();
        // What is burnt or cannot burn needs no second look. Nearly everything around a flame is.
        let mut done = vec![false; (SIDE * SIDE * SIDE) as usize];
        for flame in world.list::<Flame>(blaze) {
            done[index([flame.x, flame.y, flame.z])] = true;
        }
        for warm in world.list::<Warm>(blaze).iter().filter(|warm| warm.heat < 0.0) {
            done[index([warm.x, warm.y, warm.z])] = true;
        }
        for flame in world.list::<Flame>(blaze) {
            let mut flame = *flame;
            let at = corner + flame.middle();
            let old = world.tick.wrapping_sub(flame.since) as f32 * seconds;
            if old > flame.seconds + FORGETS {
                continue;
            }
            // Water and thin air end it sooner.
            if old < flame.seconds {
                let (wet, air) = (burns.wet(world, place, at), burns.air(world, place, at));
                if air < THIN {
                    flame.seconds = old;
                } else if wet > 0.0 {
                    flame.seconds = (flame.seconds - wet * wet * 4.0 * step).max(old);
                }
            }
            if old >= flame.seconds && old - step < flame.seconds {
                news.push(News { place, at, kind: flame.kind, over: true });
            }
            let strong = flame.strength(old);
            kept.push(flame);
            if strong <= 0.0 {
                continue;
            }
            let wind = burns.wind(world, place, at);
            // Where nothing pulls, hot air does not rise.
            let up = up_at(world, place, at).unwrap_or(Vec3::ZERO);
            let own = [flame.x, flame.y, flame.z];
            #[cfg(fault = "fire_does_not_feel_the_wind")]
            let wind = Vec3::ZERO;
            // Wind also carries embers over what is next.
            let fast = wind.length().min(15.0);
            let ahead = wind * (2.6 / fast.max(1e-3));
            let ember: Cell = [ahead.x, ahead.y, ahead.z].map(|part| part.round() as i64);
            for cell in around().chain((fast > 2.0).then_some(ember)) {
                let way = Vec3::new(cell[0] as f32, cell[1] as f32, cell[2] as f32);
                let far = way.length();
                let way = way * (1.0 / far);
                let to: Cell = std::array::from_fn(|i| base[i] + i64::from(own[i]) + cell[i]);
                let (there, inside) = split(to);
                if there == block && done[index(inside)] {
                    continue;
                }
                let more = strong * reaches(way, wind, up) / far * step;
                *warmed.entry((place, there)).or_default().entry(inside).or_default() += more;
            }
        }
        if world.list::<Flame>(blaze) != kept {
            world.list_set(blaze, &kept);
        }
        // What nobody warms any more cools down and is forgotten.
        let tick = world.tick;
        let warm: Vec<Warm> = world.list::<Warm>(blaze).to_vec();
        let still: Vec<Warm> =
            warm.iter().filter(|warm| tick.wrapping_sub(warm.when) < EVERY * 6).copied().collect();
        if still.len() != warm.len() {
            world.list_set(blaze, &still);
        }
        if kept.is_empty() && still.is_empty() {
            world.despawn(blaze);
            all.remove(&(place, block));
        }
    }
    for ((place, block), cells) in warmed {
        let blaze = blaze_at(world, &mut all, place, block);
        let mut warm: BTreeMap<[u8; 3], Warm> =
            world.list::<Warm>(blaze).iter().map(|warm| ([warm.x, warm.y, warm.z], *warm)).collect();
        let burnt: BTreeSet<[u8; 3]> =
            world.list::<Flame>(blaze).iter().map(|flame| [flame.x, flame.y, flame.z]).collect();
        for (inside, more) in cells {
            if burnt.contains(&inside) {
                continue;
            }
            let cell: Cell =
                std::array::from_fn(|i| i64::from(block[i]) * i64::from(SIDE) + i64::from(inside[i]));
            let at = middle_of(cell);
            let before = warm.get(&inside).map_or(0.0, |warm| warm.heat);
            let fuel = if before < 0.0 { None } else { burns.fuel(world, place, at) };
            let mut heat = -1.0;
            if let Some(fuel) = fuel {
                heat = before + more;
                let wet = burns.wet(world, place, at);
                if left > 0 && heat >= fuel.catches * (1.0 + 8.0 * wet) && burns.air(world, place, at) >= THIN
                {
                    left -= 1;
                    light(world, blaze, inside, &fuel, chance(cell, world.tick));
                    news.push(News { place, at, kind: fuel.kind, over: false });
                    warm.remove(&inside);
                    continue;
                }
            }
            let [x, y, z] = inside;
            warm.insert(inside, Warm { heat, when: world.tick, x, y, z, spare: 0 });
        }
        let warm: Vec<Warm> = warm.into_values().collect();
        world.list_set(blaze, &warm);
    }
    news
}

/// The 26 cells around one.
fn around() -> impl Iterator<Item = Cell> {
    let cells = (-1..2).flat_map(|x| (-1..2).flat_map(move |y| (-1..2).map(move |z| [x, y, z])));
    cells.filter(|cell| *cell != [0, 0, 0])
}

/// How much of a flame's heat goes one way. Hot air rises, and wind bends flames over what lies before them.
fn reaches(way: Vec3, wind: Vec3, up: Vec3) -> f32 {
    let rises = 1.0 + 1.4 * way.dot(up).max(-0.6);
    // Twice as much with a breeze of a metre and a half a second, and half as much against it.
    let along = way.dot(wind).clamp(-15.0, 15.0);
    let blown = if along > 0.0 { 1.0 + along / 1.5 } else { 1.0 / (1.0 - along / 1.5) };
    rises * blown
}
