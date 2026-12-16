//! Tests behind the promises in trust.toml.

use das_entity::{Entity, Kept, Whole, World, component};
use das_keep::{Keeper, copies_of, read};
use das_math::Random;
use std::{
    io::{BufRead, BufReader},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    time::{Duration, Instant},
};

component! {
    pub struct Purse { gold: u32 = 100, trades: u32 = 0 }
    pub struct Spot { x: f64 = 0.0, y: f64 = 0.0, z: f64 = 0.0 }
    pub struct Plate { id: u32 = 0 }
}

/// A place on disk that is gone after the test.
struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Self {
        let folder = std::env::temp_dir().join(format!("das_keep-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).unwrap();
        Self(folder)
    }

    fn world(&self) -> PathBuf {
        self.0.join("test.world")
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn world() -> World {
    let mut world = World::new();
    world.register::<Purse>();
    world.register::<Spot>();
    world.register_list::<Plate>();
    world.tick = 1;
    world
}

/// Opens it, and goes on from what is there.
fn open(path: &Path) -> (Keeper, Kept, World) {
    let (keeper, found) = Keeper::open(path, "test", 1).unwrap();
    let mut world = world();
    let kept = found.map_or_else(Kept::default, |found| Kept::load(&found.world, &mut world).unwrap());
    (keeper, kept, world)
}

#[test]
fn a_world_is_found_as_it_was_left() {
    let folder = Folder::new("left");
    let mut random = Random::new(1);
    let mut whole = Whole::default();
    for _ in 0..6 {
        let (keeper, mut kept, mut world) = open(&folder.world());
        for _ in 0..40 {
            world.tick += 1;
            let who = world.spawn((Purse { gold: random.below(999), trades: 0 }, Spot::default()));
            (0..random.below(90)).for_each(|id| {
                world.list_push(who, Plate { id });
            });
            let mut all: Vec<Entity> = world.entities().collect();
            all.sort_unstable();
            if random.below(3) == 0 {
                world.despawn(all[random.below(all.len() as u32) as usize]);
            }
            let changes = kept.changes(&world);
            whole.take(changes.clone());
            keeper.write(changes);
        }
        keeper.finish().unwrap();
        assert_eq!(keeper.progress().waiting, 0);
        drop(keeper);
        assert_eq!(read(&folder.world()).unwrap().world, whole);
    }
    assert!(whole.pieces.len() > 200);
}

/// Whoever asks to be forgotten must not be found by reading the file with another program.
#[test]
fn what_is_deleted_cannot_be_read_in_the_file() {
    let folder = Folder::new("deleted");
    let secret = 0xA1B2_C3D4;
    let holds = || {
        let bytes = std::fs::read(folder.world()).unwrap();
        bytes.windows(4).any(|part| part == u32::to_le_bytes(secret))
    };
    let (keeper, mut kept, mut world) = open(&folder.world());
    let all: Vec<Entity> = (0..500)
        .map(|id| world.spawn(Purse { gold: if id == 250 { secret } else { id }, trades: id }))
        .collect();
    keeper.write(kept.changes(&world));
    keeper.finish().unwrap();
    drop(keeper);
    assert!(holds(), "the test looks for the wrong bytes");

    let (keeper, mut kept, mut world) = open(&folder.world());
    world.tick += 1;
    world.despawn(all[250]);
    keeper.write(kept.changes(&world));
    keeper.finish().unwrap();
    drop(keeper);
    assert!(!holds());
    assert_eq!(read(&folder.world()).unwrap().world.pieces.len(), 499);
}

const PURSES: usize = 64;

/// Not a test by itself. Another one starts it as a program of its own, and kills it.
#[test]
#[ignore = "only runs inside another test"]
fn child_that_trades() {
    let Ok(path) = std::env::var("DAS_KEEP_WORLD") else { return };
    let (keeper, mut kept, mut world) = open(Path::new(&path));
    let mut all: Vec<Entity> = world.entities().collect();
    if all.is_empty() {
        all = (0..PURSES).map(|_| world.spawn(Purse::default())).collect();
    }
    let mut random = Random::new(u64::from(world.tick));
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(20) {
        world.tick += 1;
        for _ in 0..20 {
            let [from, to] = [0, 1].map(|_| all[random.below(all.len() as u32) as usize]);
            let much = random.below(50).min(world.get::<Purse>(from).unwrap().gold);
            for (who, more) in [(from, 0_u32.wrapping_sub(much)), (to, much)] {
                let mut purse = world.get_mut::<Purse>(who).unwrap();
                (purse.gold, purse.trades) = (purse.gold.wrapping_add(more), purse.trades + 1);
            }
        }
        keeper.write(kept.changes(&world));
        if world.tick.is_multiple_of(5) {
            keeper.finish().unwrap();
            println!("safe {}", world.tick);
        }
    }
}

#[test]
fn a_killed_server_loses_nothing_that_was_safe_and_no_gold() {
    let folder = Folder::new("killed");
    let mut random = Random::new(8);
    let mut reached = 0;
    for round in 0..8 {
        let mut child = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "child_that_trades", "--ignored", "--nocapture"])
            .env("DAS_KEEP_WORLD", folder.world())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        let mut lines = BufReader::new(child.stdout.take().unwrap()).lines();
        let mut safe = 0;
        for _ in 0..3 + random.below(20) {
            let line = lines.by_ref().map(Result::unwrap).find(|line| line.contains("safe "));
            let line = line.expect("it goes on until it is killed");
            safe = line.rsplit(' ').next().unwrap().parse().unwrap();
        }
        std::thread::sleep(Duration::from_micros(u64::from(random.below(9000))));
        child.kill().unwrap();
        child.wait().unwrap();
        let (keeper, _, world) = open(&folder.world());
        assert!(world.tick >= safe && world.tick > reached, "round {round}: {} after {safe}", world.tick);
        reached = world.tick;
        let gold: u32 = world.view::<&Purse>().map(|(_, purse)| purse.gold).sum();
        assert_eq!((world.count(), gold), (PURSES, 100 * PURSES as u32), "in round {round}");
        drop(keeper);
    }
    println!("killed 8 times, and reached tick {reached}");
}

fn refused(path: &Path, game: &str, version: u32) -> String {
    Keeper::open(path, game, version).err().expect("this should be refused")
}

#[test]
fn what_cannot_be_opened_is_explained_and_left_alone() {
    let folder = Folder::new("refused");
    let path = folder.world();
    {
        let (keeper, mut kept, mut world) = open(&path);
        for _ in 0..300 {
            world.spawn((Purse::default(), Spot::default()));
        }
        keeper.write(kept.changes(&world));
        keeper.finish().unwrap();
        let error = refused(&path, "test", 1);
        assert!(error.contains("another server has it open") && error.contains("test.world"), "{error}");
    }
    assert!(refused(&path, "other", 1).contains("it is a world of test, and this is other"));
    let (keeper, found) = Keeper::open(&path, "test", 4).unwrap();
    assert_eq!(found.unwrap().version, 1);
    drop(keeper);
    assert!(refused(&path, "test", 3).contains("version 4 of test, and this is version 3"));

    // A copy was made before the newer game touched it. It is a whole world.
    let copies = copies_of(&path);
    assert_eq!(copies.len(), 1);
    assert_eq!(read(&copies[0]).unwrap().world, read(&path).unwrap().world);

    let sound = std::fs::read(&path).unwrap();
    let mut random = Random::new(2);
    let mut noticed = 0;
    for _ in 0..40 {
        let mut bad = sound.clone();
        for _ in 0..200 {
            let at = random.below(bad.len() as u32) as usize;
            bad[at] = random.next_u64() as u8;
        }
        std::fs::write(&path, &bad).unwrap();
        if let Err(error) = Keeper::open(&path, "test", 4) {
            noticed += 1;
            assert!(
                error.starts_with("cannot keep the world in ") && error.contains("The newest copy is "),
                "{error}"
            );
        }
    }
    assert!(noticed >= 39, "damage was noticed {noticed} times of 40");
    std::fs::write(&path, "just some words, and more of them than fit in a header ".repeat(40)).unwrap();
    assert!(refused(&path, "test", 4).contains("not a world"));
    assert!(read(&folder.0.join("nothing")).unwrap_err().contains("cannot read the world in"));
}

#[test]
#[ignore = "budget"]
fn budget_keeping_a_large_world() {
    let folder = Folder::new("budget");
    let (keeper, mut kept, mut world) = open(&folder.world());
    let all: Vec<Entity> = (0..100_000).map(|_| world.spawn((Purse::default(), Spot::default()))).collect();
    let start = Instant::now();
    keeper.write(kept.changes(&world));
    let handed = start.elapsed().as_secs_f64();
    keeper.finish().unwrap();
    let first = start.elapsed().as_secs_f64();
    let mut worst: f64 = 0.0;
    for round in 0..10 {
        world.tick += 1;
        for i in 0..5000 {
            world.get_mut::<Spot>(all[(i * 17 + round) % all.len()]).unwrap().x += 1.0;
        }
        world.tick += 1;
        keeper.write(kept.changes(&world));
        keeper.finish().unwrap();
        worst = worst.max(keeper.progress().seconds);
    }
    drop(keeper);
    let start = Instant::now();
    let found = Keeper::open(&folder.world(), "test", 1).unwrap().1.unwrap();
    let mut world = self::world();
    Kept::load(&found.world, &mut world).unwrap();
    let load = start.elapsed().as_secs_f64();
    let size = std::fs::metadata(folder.world()).unwrap().len() as f64 / 1e6;
    println!(
        "100,000 things: {:.0} ms to hand over and {first:.2} s until all are kept, {:.0} ms for 5,000 changes, {load:.2} s to load, {size:.0} MB",
        handed * 1e3,
        worst * 1e3
    );
    assert!(first < 3.0 && worst < 0.5 && load < 3.0);
}
