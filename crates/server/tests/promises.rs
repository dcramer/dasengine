//! A small world, driven without a network.

use das_entity::{Entity, Value, World, component};
use das_game::{Game, write_input};
use das_math::{DVec3, Random, Vec3};
use das_net::{FromPlayer, ToPlayer, protocol};
use das_place::Spot;
use das_server::{Account, Change, Host, OtherEnd, Recording, Rules, link};
use std::cell::Cell;

component! {
    pub struct Input {
        push: Vec3 = Vec3::ZERO,
    }
    pub struct Mover: nearby predicted {
        velocity: Vec3 = Vec3::ZERO,
    }
    pub struct Bot {
        until: u32 = 0,
    }
}

struct Sliding;

fn slide(world: &mut World, who: Entity, push: Vec3, seconds: f32) {
    let Some(mut mover) = world.get_mut::<Mover>(who) else { return };
    mover.velocity = mover.velocity * 0.98 + push.shortened_to(1.0) * 20.0 * seconds;
    let step = mover.velocity * seconds;
    if let Some(mut spot) = world.get_mut::<Spot>(who) {
        spot.at += step.wide();
    }
}

impl Game for Sliding {
    const NAME: &'static str = "Sliding";
    type Input = Input;
    fn register(world: &mut World) {
        world.register::<Mover>();
    }
    fn act(world: &mut World, player: Entity, input: &Input, seconds: f32) {
        slide(world, player, input.push, seconds);
    }
}

struct SlidingRules;
thread_local! {
    /// A rule that looks at something outside the world, as a clock or a hash map would. Each test runs on
    /// its own thread, so this one's switch does not disturb the others.
    static UNSTEADY: Cell<bool> = const { Cell::new(false) };
}

impl Rules for SlidingRules {
    type Game = Sliding;
    fn start(world: &mut World) {
        world.register::<Bot>();
        for i in 0..20 {
            world.spawn((
                Spot { at: DVec3::new(f64::from(i), 0.0, 5.0), ..Spot::default() },
                Mover::default(),
                Bot::default(),
            ));
        }
    }
    fn join(world: &mut World, _: Account) -> Entity {
        let at = DVec3::new(world.count() as f64, 0.0, 0.0);
        world.spawn((Spot { at, ..Spot::default() }, Mover::default()))
    }
    fn tick(world: &mut World, seconds: f32) {
        let tick = world.tick;
        let mut pushes = Vec::new();
        world.each::<&mut Bot>(|bot, mut mind| {
            let mut random = Random::for_each_of(3, u64::from(tick), bot.to_bits());
            if tick >= mind.until {
                mind.until = tick + random.below(40);
                let unsteady = if UNSTEADY.get() { 0.001 } else { 0.0 };
                pushes.push((
                    bot,
                    Vec3::new(random.between(-1.0, 1.0) + unsteady, 0.0, random.between(-1.0, 1.0)),
                ));
            }
            // Some come and go, so that ids and tables are part of the test.
            if random.chance(0.002) {
                pushes.push((bot, Vec3::new(f32::MAX, 0.0, 0.0)));
            }
        });
        for (bot, push) in pushes {
            if push.x == f32::MAX {
                let copy = (*world.get::<Spot>(bot).unwrap(), Mover::default(), Bot::default());
                world.despawn(bot);
                world.spawn(copy);
            } else {
                slide(world, bot, push * 5.0, seconds);
            }
        }
    }
}

struct Guest {
    end: OtherEnd,
    sent: u32,
}

impl Guest {
    fn join(host: &mut Host<SlidingRules>) -> Self {
        let (server, end) = link();
        host.connect(server);
        let protocol = protocol(&das_game::new_world::<Sliding>());
        end.to.send(FromPlayer::Hello { protocol, key: [0; 16] }.to_bytes()).unwrap();
        host.step();
        Self { end, sent: 0 }
    }

    fn push(&mut self, push: Vec3) {
        self.sent += 1;
        let inputs = vec![write_input(&Input { push })];
        let _ = self.end.to.try_send(FromPlayer::Inputs { last: self.sent, inputs }.to_bytes());
        self.end.from.try_iter().count();
    }
}

/// Players come, push about, are changed by a tool, and go.
fn busy(ticks: u32) -> Host<SlidingRules> {
    let mut host = Host::<SlidingRules>::new().recorded();
    let mut random = Random::new(1);
    let mut guests: Vec<Guest> = Vec::new();
    for tick in 0..ticks {
        if tick % 200 == 0 {
            guests.push(Guest::join(&mut host));
        }
        if tick % 500 == 499 {
            guests.remove(0);
        }
        for guest in &mut guests {
            if random.chance(0.9) {
                guest.push(Vec3::new(random.between(-1.0, 1.0), 0.0, 1.0));
            }
        }
        if tick % 97 == 0 {
            let someone = host.world.entities().nth(random.below(5) as usize).unwrap();
            let value = Value::DVec3(DVec3::new(0.1 + f64::from(tick), 0.0, 0.0));
            host.change(Change::Set { entity: someone, path: "Spot.at".to_owned(), value }).unwrap();
        }
        host.step();
    }
    host
}

#[test]
fn a_recording_plays_the_same_again() {
    let host = busy(1500);
    assert!(host.check_replay().unwrap() >= 1500);
    // Also after a trip through a file.
    let recording = host.recording().unwrap();
    let copy = Recording::<Input>::from_bytes(&recording.to_bytes()).unwrap();
    assert!(copy.check::<SlidingRules>().unwrap() >= 1500);
}

#[test]
fn going_back_gives_the_world_as_it_was() {
    let mut host = Host::<SlidingRules>::new().recorded();
    let mut guest = Guest::join(&mut host);
    let mut prints = vec![(host.world.tick, host.world.fingerprint())];
    for _ in 0..700 {
        guest.push(Vec3::X);
        host.step();
        prints.push((host.world.tick, host.world.fingerprint()));
    }
    for (tick, print) in [prints[650], prints[301], prints[40]] {
        host.go_back(tick).unwrap();
        assert_eq!((host.world.tick, host.world.fingerprint()), (tick, print));
    }
    // The player goes on from there, and so does the recording.
    let me = host.players().next().unwrap();
    let before = host.world.get::<Spot>(me).unwrap().at.x;
    for _ in 0..100 {
        guest.push(Vec3::X);
        host.step();
    }
    assert!(host.world.get::<Spot>(me).unwrap().at.x > before + 1.0);
    host.check_replay().unwrap();
    assert!(host.go_back(5000).unwrap_err().contains("not recorded"));
}

#[test]
fn a_rule_that_is_not_the_same_every_time_is_found() {
    let host = busy(400);
    UNSTEADY.set(true);
    let problem = host.check_replay().unwrap_err();
    UNSTEADY.set(false);
    assert!(problem.contains("Mover") && problem.contains("tick"), "{problem}");
}

#[test]
fn every_change_can_be_undone() {
    let mut host = busy(100);
    let someone = host.world.entities().next().unwrap();
    let before = host.world.fingerprint();
    let set = |path: &str, value| Change::Set { entity: someone, path: path.to_owned(), value };
    for change in [
        set("Spot.at", Value::DVec3(DVec3::new(0.1, 0.2, 0.3))),
        set("Mover.velocity", Value::Vec3(Vec3::X)),
        Change::Remove { entity: someone, component: "Mover".to_owned() },
    ] {
        let (_, undo) = host.change(change).unwrap();
        assert_ne!(host.world.fingerprint(), before);
        for change in undo {
            host.change(change).unwrap();
        }
        assert!(host.world.read(someone, "Mover.velocity").is_ok());
    }
    let gone = host.change(Change::End { entity: someone }).unwrap().1;
    assert!(!host.world.is_alive(someone));
    let (back, _) = host.change(gone[0].clone()).unwrap();
    assert!(host.world.has::<Mover>(back) && host.world.has::<Spot>(back));
    let wrong = host.change(set("Spot.att", Value::Bool(true))).unwrap_err();
    assert!(wrong.contains("Spot"), "{wrong}");
}

#[test]
fn being_silent_or_hasty_wins_nothing() {
    // One player sends four seconds of inputs for each second. They may not get further than an honest one.
    let mut host = Host::<SlidingRules>::new();
    let mut guest = Guest::join(&mut host);
    let me = host.players().next().unwrap();
    let start = host.world.get::<Spot>(me).unwrap().at.x;
    for _ in 0..60 {
        (0..16).for_each(|_| guest.push(Vec3::X));
        host.step();
    }
    let hasty = host.world.get::<Spot>(me).unwrap().at.x - start;
    let honest = {
        let mut world = das_game::new_world::<Sliding>();
        let me = world.spawn((Spot::default(), Mover::default()));
        // Sixty ticks, and the quarter of a second that a late player may catch up.
        (0..75).for_each(|_| slide(&mut world, me, Vec3::X, 1.0 / 60.0));
        world.get::<Spot>(me).unwrap().at.x
    };
    assert!(
        hasty > 1.0 && hasty <= honest + 1e-3,
        "a hasty player got {hasty} m and an honest one {honest} m"
    );
}

#[test]
fn a_hostile_browser_cannot_stop_the_server() {
    let mut host = Host::<SlidingRules>::new();
    let mut random = Random::new(1);
    for round in 0..300 {
        let guest = Guest::join(&mut host);
        for _ in 0..random.below(20) {
            let kind = random.below(5) as u8;
            let body = (0..random.below(50)).map(|_| random.next_u64() as u8);
            let _ = guest.end.to.try_send(std::iter::once(kind).chain(body).collect());
        }
        // Speeds and positions that are not numbers must never reach the world.
        let nonsense = FromPlayer::Inputs { last: 1, inputs: vec![vec![0xFF; 12]] };
        let _ = guest.end.to.try_send(nonsense.to_bytes());
        (0..round % 3).for_each(|_| host.step());
    }
    (0..3).for_each(|_| host.step());
    assert_eq!(host.players().count(), 0, "everyone who sent nonsense or left is gone");
    assert!(host.world.view::<&Spot>().all(|(_, spot)| spot.at.is_finite()));
}

#[test]
fn an_old_page_is_told_to_reload() {
    let mut host = Host::<SlidingRules>::new();
    let (server, end) = link();
    host.connect(server);
    end.to.send(FromPlayer::Hello { protocol: 1, key: [0; 16] }.to_bytes()).unwrap();
    host.step();
    let answer = ToPlayer::from_bytes(&end.from.try_recv().unwrap()).unwrap();
    assert_eq!(answer, ToPlayer::Outdated);
}

#[test]
fn damaged_recordings_are_refused() {
    let bytes = busy(120).recording().unwrap().to_bytes();
    let mut random = Random::new(6);
    for _ in 0..2000 {
        let mut bad = bytes.clone();
        bad.truncate(random.below(bad.len() as u32) as usize);
        if let Some(byte) = bad.get_mut(random.below(400) as usize) {
            *byte ^= 1 << random.below(8);
        }
        assert!(Recording::<Input>::from_bytes(&bad).is_err());
    }
    assert!(Recording::<Input>::from_bytes(b"hello").is_err());
}

component! {
    /// The game forgot to name it.
    pub struct Forgotten: nearby {
        level: f32 = 1.0,
    }
    pub struct Hidden {
        level: f32 = 1.0,
    }
}

#[test]
fn a_component_that_the_game_forgot_is_named_with_its_fix() {
    let mut host = Host::<SlidingRules>::new();
    host.step();
    assert!(host.problems.is_empty(), "{:?}", host.problems);
    // What stays on the server needs no name.
    host.world.spawn((Hidden::default(),));
    host.step();
    assert!(host.problems.is_empty(), "{:?}", host.problems);
    host.world.spawn((Forgotten::default(),));
    host.step();
    host.step();
    let problem = host.problems.iter().next().unwrap();
    assert!(
        host.problems.len() == 1 && problem.contains("world.register::<Forgotten>() to Game::register"),
        "{problem}"
    );
}
