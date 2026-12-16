//! The same five jobs in both. The best of many rounds, taken in turns, so that other programs disturb both alike.

use bevy_ecs::prelude as bevy;
use das_math::{DVec3, Quat, Random, Vec3};
use std::{hint::black_box, time::Instant};

mod ours {
    use das_math::{DVec3, Quat, Vec3};
    das_entity::component! {
        pub struct Spot: nearby predicted { at: DVec3 = DVec3::ZERO, turn: Quat = Quat::NONE }
        pub struct Speed: nearby { per_second: Vec3 = Vec3::ZERO, grip: f32 = 1.0 }
        pub struct Health { now: f32 = 100.0, most: f32 = 100.0 }
    }
}

#[derive(bevy::Component, Clone, Copy)]
struct Spot {
    at: DVec3,
    #[allow(dead_code)]
    turn: Quat,
}
#[derive(bevy::Component, Clone, Copy)]
struct Speed {
    per_second: Vec3,
    #[allow(dead_code)]
    grip: f32,
}
#[derive(bevy::Component, Clone, Copy)]
struct Health {
    #[allow(dead_code)]
    now: f32,
    #[allow(dead_code)]
    most: f32,
}

const MANY: usize = 100_000;

struct Job {
    name: &'static str,
    ours: f64,
    theirs: f64,
}

fn time(best: &mut f64, work: impl FnOnce()) {
    let start = Instant::now();
    work();
    *best = best.min(start.elapsed().as_secs_f64() * 1e3);
}

fn main() {
    let speed = Vec3::new(1.0, 0.0, 0.5);
    let names = [
        "make 100,000 with two components",
        "change one component from another, 100,000 times",
        "find 100,000 by id, in random order",
        "add a component to 10,000 and take it off again",
        "find the 100 that changed among 100,000",
    ];
    let mut jobs = names.map(|name| Job { name, ours: f64::MAX, theirs: f64::MAX });
    let mut random = Random::new(1);
    let mut order: Vec<usize> = (0..MANY).collect();
    for i in (1..MANY).rev() {
        order.swap(i, random.below(i as u32 + 1) as usize);
    }
    let [make, change, find, add, changed] = &mut jobs;

    for _ in 0..12 {
        let mut world = das_entity::World::new();
        world.register::<ours::Spot>();
        world.register::<ours::Speed>();
        world.register::<ours::Health>();
        let mut ids = Vec::with_capacity(MANY);
        time(&mut make.ours, || {
            for i in 0..MANY {
                ids.push(world.spawn((ours::Spot::default(), ours::Speed { per_second: speed, grip: i as f32 })));
            }
        });
        for _ in 0..10 {
            time(&mut change.ours, || {
                world.each::<(&mut ours::Spot, &ours::Speed)>(|_, (mut spot, speed)| spot.at += speed.per_second.wide());
            });
        }
        time(&mut find.ours, || {
            let sum: f64 = order.iter().map(|i| world.get::<ours::Spot>(ids[*i]).unwrap().at.x).sum();
            black_box(sum);
        });
        time(&mut add.ours, || {
            ids[..10_000].iter().for_each(|id| { world.insert(*id, ours::Health::default()); });
            ids[..10_000].iter().for_each(|id| { world.remove::<ours::Health>(*id); });
        });
        world.tick += 2; // "Changed" covers this tick and the one before.
        for i in 0..100 {
            world.get_mut::<ours::Spot>(ids[order[i]]).unwrap().at.x += 1.0;
        }
        let mut count = 0;
        time(&mut changed.ours, || {
            let news = world.view::<(&ours::Spot, das_entity::Changed<ours::Spot>)>();
            news.for_each(|(_, (spot, _))| count += usize::from(spot.at.x > 0.0));
        });
        assert_eq!(count, 100);

        let mut world = bevy::World::new();
        let mut ids = Vec::with_capacity(MANY);
        time(&mut make.theirs, || {
            for i in 0..MANY {
                let spot = Spot { at: DVec3::ZERO, turn: Quat::NONE };
                ids.push(world.spawn((spot, Speed { per_second: speed, grip: i as f32 })).id());
            }
        });
        let mut query = world.query::<(&mut Spot, &Speed)>();
        for _ in 0..10 {
            time(&mut change.theirs, || {
                query.iter_mut(&mut world).for_each(|(mut spot, speed)| spot.at += speed.per_second.wide());
            });
        }
        time(&mut find.theirs, || {
            let sum: f64 = order.iter().map(|i| world.get::<Spot>(ids[*i]).unwrap().at.x).sum();
            black_box(sum);
        });
        time(&mut add.theirs, || {
            ids[..10_000].iter().for_each(|id| { world.entity_mut(*id).insert(Health { now: 100.0, most: 100.0 }); });
            ids[..10_000].iter().for_each(|id| { world.entity_mut(*id).remove::<Health>(); });
        });
        let mut query = world.query_filtered::<&Spot, bevy::Changed<Spot>>();
        world.clear_trackers();
        for i in 0..100 {
            world.get_mut::<Spot>(ids[order[i]]).unwrap().at.x += 1.0;
        }
        let mut count = 0;
        time(&mut changed.theirs, || query.iter(&world).for_each(|spot| count += usize::from(spot.at.x > 0.0)));
        assert_eq!(count, 100);
    }
    println!("{:<50} {:>9} {:>9}", "best of 12 rounds, in ms", "ours", "Bevy");
    for job in jobs {
        println!("{:<50} {:>9.3} {:>9.3}", job.name, job.ours, job.theirs);
    }
}
