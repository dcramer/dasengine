//! What is left of parts that broke: shards that fly off, turn, fall if something pulls, and are gone after a while.
//! Only to look at. Nothing on the server knows them.

use das_entity::World;
use das_math::{DVec3, Quat, Random, Vec3};
use das_place::{Spot, gravity_at, seen_from};
use das_render::{Item, Scene};

/// Shards of one part.
const EACH: usize = 6;
/// Shards at the most. The oldest go first.
const MOST: usize = 600;

struct Shard {
    /// Where it was at the start, in the place that the machine was in.
    spot: Spot,
    speed: Vec3,
    spin: Vec3,
    size: Vec3,
    color: Vec3,
    start: f64,
    lasts: f32,
    id: u64,
}

/// Keep one for as long as the game runs.
#[derive(Default)]
pub struct Shards {
    all: std::collections::VecDeque<Shard>,
    count: u64,
}

impl Shards {
    /// Adds the shards of one part. `spot` is its middle and `speed` how it moved. They fly apart with `force` metres a
    /// second, mostly away from `from`, which is where the blow came from, in the same place.
    pub fn add(
        &mut self,
        (spot, speed): (Spot, Vec3),
        size: Vec3,
        color: Vec3,
        from: Option<DVec3>,
        force: f32,
        now: f64,
    ) {
        let away = from.map_or(Vec3::ZERO, |from| (spot.at - from).narrow().direction_or(Vec3::Y));
        for _ in 0..EACH {
            self.count += 1;
            let mut random = Random::for_each_of(41, self.count, 0);
            let mut any = || random.between(-1.0, 1.0);
            let inside = Vec3::new(any(), any(), any()).each_times(size * 0.4);
            let (aside, spin) = (Vec3::new(any(), any(), any()), Vec3::new(any(), any(), any()) * 7.0);
            // Broken plates stay thin, and broken blocks stay chunky.
            let mut part = |whole: f32| (whole * random.between(0.18, 0.5)).clamp(0.04, 0.5);
            let shard = Vec3::new(part(size.x), part(size.y), part(size.z));
            let fast = force * random.between(0.35, 1.0);
            let at = spot.at + spot.turn.turn(inside).wide();
            self.all.push_back(Shard {
                spot: Spot { at, ..spot },
                speed: speed + (away + aside * 0.7) * fast,
                spin,
                size: shard,
                color: color * random.between(0.45, 0.9),
                start: now,
                lasts: random.between(2.5, 5.5),
                id: 0x5AD0_0000_0000_0000 | self.count,
            });
        }
        while self.all.len() > MOST {
            self.all.pop_front();
        }
    }

    pub fn len(&self) -> usize {
        self.all.len()
    }

    pub fn is_empty(&self) -> bool {
        self.all.is_empty()
    }

    pub fn show(&mut self, world: &World, eye: &Spot, now: f64, scene: &mut Scene) {
        self.all.retain(|shard| now - shard.start < f64::from(shard.lasts) && now >= shard.start);
        for shard in &self.all {
            let age = (now - shard.start) as f32;
            let pull = gravity_at(world, shard.spot.place, shard.spot.at);
            let at = shard.spot.at + (shard.speed * age + pull * (age * age * 0.5)).wide();
            let (at, turn) = seen_from(world, &Spot { at, ..shard.spot }, eye.place);
            // They shrink at the end, which nobody notices among so many.
            let left = ((shard.lasts - age) * 2.0).min(1.0);
            let turned = shard.spin * age;
            let spin = Quat::around(turned.direction_or(Vec3::Y), turned.length());
            scene.items.push(Item {
                id: shard.id,
                at: (at - eye.at).narrow(),
                turn: turn * spin,
                size: shard.size * left,
                rounding: 0.004,
                color: shard.color,
                roughness: 0.75,
                ..Item::default()
            });
        }
    }
}
