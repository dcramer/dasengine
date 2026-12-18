//! Tests behind the promises in trust.toml.

use das_entity::{Entity, Reader, World, component};
use das_math::{DVec3, Quat, Random, Vec3};
use das_net::{
    Detail, FromPlayer, Nearby, OwnedBy, Receiver, ToPlayer, Used, Viewer, get_component, protocol,
    put_component,
};
use das_place::{Extent, Place, Spot};
use std::{collections::VecDeque, time::Instant};

/// One player's view without sharing the work, as only a test would do it.
fn near(world: &World, player: Entity, eye: &Spot, reach: f32) -> Vec<(Entity, f32)> {
    Nearby::of(world).to(world, player, eye, reach)
}

fn packet(viewer: &mut Viewer, world: &World, limit: usize) -> Vec<u8> {
    packet_with(&Nearby::of(world), viewer, world, limit)
}

fn packet_with(nearby: &Nearby, viewer: &mut Viewer, world: &World, limit: usize) -> Vec<u8> {
    let eye = *world.get::<Spot>(viewer.player).unwrap();
    let relevant = nearby.to(world, viewer.player, &eye, 60.0);
    viewer.update(world, nearby, &relevant, Used::default(), limit)
}

component! {
    pub struct Motion: nearby {
        velocity: Vec3 = Vec3::ZERO,
        aim: Quat = Quat::NONE,
        pose: u32 = 0,
    }
    pub struct Ammo: owner {
        left: u32 = 30,
    }
    pub struct Secret {
        plan: u32 = 0,
    }
    pub struct Burning: nearby {}
    pub struct Plate: nearby {
        id: u32 = 0,
        x: i16 = 0,
        y: i16 = 0,
        kind: u16 = 0,
        spare: u16 = 0,
        size: f32 = 1.0,
    }
    pub struct Wire {
        to: u32 = 0,
    }
    pub struct Coin: owner {
        worth: u32 = 1,
    }
}

fn world() -> World {
    let mut world = World::new();
    world.register::<Spot>();
    world.register::<Place>();
    world.register::<OwnedBy>();
    world.register::<Motion>();
    world.register::<Ammo>();
    world.register::<Secret>();
    world.register::<Burning>();
    world.register::<Extent>();
    world.register_list::<Plate>();
    world.register_list::<Wire>();
    world.register_list::<Coin>();
    world.tick = 1;
    world
}

fn someone(world: &mut World, random: &mut Random, place: Entity, size: f32) -> Entity {
    let at = DVec3::new(f64::from(random.between(-size, size)), 0.0, f64::from(random.between(-size, size)));
    let entity = world.spawn((Spot { at, place, ..Spot::default() }, Motion::default(), Ammo::default()));
    world.insert(entity, OwnedBy { player: entity });
    world.insert(entity, Secret { plan: 7 });
    entity
}

/// Loses, delays, repeats and reorders.
struct Line {
    waiting: VecDeque<(u32, Vec<u8>)>,
    loss: f32,
    delay: (u32, u32),
}

impl Line {
    fn send(&mut self, now: u32, bytes: Vec<u8>, random: &mut Random) {
        for _ in 0..if random.chance(0.03) { 2 } else { 1 } {
            if !random.chance(self.loss) {
                let wait = self.delay.0 + random.below(self.delay.1 - self.delay.0 + 1);
                self.waiting.push_back((now + wait, bytes.clone()));
            }
        }
    }

    fn arrived(&mut self, now: u32) -> Vec<Vec<u8>> {
        let (here, later) = self.waiting.drain(..).partition(|(when, _)| *when <= now);
        self.waiting = later;
        here.into_iter().map(|(_, bytes): (u32, Vec<u8>)| bytes).collect()
    }
}

struct Player {
    viewer: Viewer,
    copy: World,
    receiver: Receiver,
    down: Line,
    up: Line,
}

impl Player {
    fn new(entity: Entity, loss: f32) -> Self {
        let line = || Line { waiting: VecDeque::new(), loss, delay: (2, 14) };
        Self {
            viewer: Viewer::new(entity),
            copy: world(),
            receiver: Receiver::new(),
            down: line(),
            up: line(),
        }
    }

    fn exchange(&mut self, server: &World, nearby: &Nearby, now: u32, limit: usize, random: &mut Random) {
        if now.is_multiple_of(3) {
            let packet = packet_with(nearby, &mut self.viewer, server, limit);
            // Only a block of a list that never fits may go over it, and it goes alone.
            let alone = self.viewer.last.entities == 1;
            assert!(packet.len() <= limit || alone, "{} bytes is over the limit", packet.len());
            self.down.send(now, packet, random);
        }
        for bytes in self.down.arrived(now) {
            self.receiver.apply(&mut self.copy, &bytes).unwrap();
            self.up.send(now, self.receiver.got().to_bytes(), random);
        }
        for bytes in self.up.arrived(now) {
            let FromPlayer::Got { newest, before } = FromPlayer::from_bytes(&bytes).unwrap() else {
                panic!()
            };
            self.viewer.confirm(newest, before);
        }
    }

    /// Everything this player should see is there and right, and nothing else is.
    /// `finer` if there was enough time to send exact numbers for whatever stands still.
    fn check(&self, server: &World, finer: bool) {
        let me = self.viewer.player;
        let eye = *server.get::<Spot>(me).unwrap();
        let mut expected: Vec<Entity> = near(server, me, &eye, 60.0).into_iter().map(|(e, _)| e).collect();
        let mut found: Vec<Entity> = self.copy.entities().collect();
        expected.sort_unstable();
        found.sort_unstable();
        assert_eq!(found, expected, "{me} sees the wrong things");
        for entity in found {
            let (truth, seen) = (server.get::<Spot>(entity).unwrap(), self.copy.get::<Spot>(entity).unwrap());
            let error = truth.at.distance(seen.at);
            let rests = finer && server.tick - server.changed::<Spot>(entity).unwrap() > 300;
            let exact = entity == me || server.has::<Place>(entity) || rests;
            assert!(!exact || truth.turn == seen.turn, "{entity} is turned a little differently");
            assert!(if exact { error == 0.0 } else { error < 0.001 }, "{entity} is {error} m off");
            assert_eq!(truth.place, seen.place);
            let (truth, seen) =
                (server.get_or_default::<Motion>(entity), self.copy.get_or_default::<Motion>(entity));
            assert!(truth.velocity.distance(seen.velocity) < 0.001 && truth.pose == seen.pose);
            assert!(truth.aim.angle_to(seen.aim) < 0.006, "{}", truth.aim.angle_to(seen.aim));
            assert_eq!(server.has::<Burning>(entity), self.copy.has::<Burning>(entity), "{entity} burning");
            assert_eq!(self.copy.has::<Ammo>(entity), entity == me, "only the owner knows their ammunition");
            assert!(!self.copy.has::<Secret>(entity), "a secret got out");
            let (seen, truth) = (self.copy.list::<Plate>(entity), server.list::<Plate>(entity));
            let first = seen.iter().zip(truth).position(|(a, b)| a != b);
            assert!(
                seen == truth,
                "{entity}: {} plates and not {}, the first wrong one is {first:?}: {:?} and not {:?}",
                seen.len(),
                truth.len(),
                first.map(|i| seen[i]),
                first.map(|i| truth[i]),
            );
            assert!(self.copy.list::<Wire>(entity).is_empty(), "a secret list got out");
        }
    }
}

fn plate(random: &mut Random, id: u32) -> Plate {
    let (x, y) = (random.below(90) as i16 - 45, random.below(9) as i16 - 4);
    Plate { id, x, y, kind: random.below(3) as u16, size: random.between(0.5, 2.0), ..Plate::default() }
}

/// Builds and breaks, one plate at a time and many at once.
fn build(server: &mut World, ship: Entity, random: &mut Random) {
    let count = server.list::<Plate>(ship).len();
    let any = |random: &mut Random| random.below(count.max(1) as u32) as usize;
    match random.below(40) {
        0 => {
            for id in 0..random.below(120) {
                server.list_push(ship, plate(random, id));
            }
        }
        1 => {
            for _ in 0..random.below(120) {
                let last = server.list::<Plate>(ship).len().saturating_sub(1);
                server.list_remove::<Plate>(ship, random.below(last as u32 + 1) as usize);
            }
        }
        2..=9 => {
            server.list_edit::<Plate>(ship, any(random), |plate| plate.kind += 1);
        }
        10..=12 => {
            server.list_remove::<Plate>(ship, any(random));
        }
        13..=15 => {
            server.list_push(ship, plate(random, 7));
            server.list_push(ship, Wire { to: 9 });
        }
        _ => {}
    }
}

fn live(server: &mut World, room: Entity, players: &[Entity], random: &mut Random) {
    server.each::<(&mut Spot, &mut Motion)>(|entity, (mut spot, mut motion)| {
        if random.chance(0.7) {
            motion.velocity = Vec3::new(random.between(-6.0, 6.0), 0.0, random.between(-6.0, 6.0));
            motion.aim = Quat::around(Vec3::Y, random.between(-3.0, 3.0));
            motion.pose = entity.to_bits() as u32 ^ random.below(9);
            spot.at += (motion.velocity * 0.05).wide();
        }
    });
    let any: Vec<Entity> =
        server.view::<&Motion>().map(|(e, _)| e).filter(|e| !players.contains(e)).collect();
    if let Some(entity) = any.get(random.below(any.len() as u32 * 2) as usize).copied() {
        match random.below(6) {
            0 => {
                server.despawn(entity);
            }
            1 => {
                server.insert(entity, Burning {});
            }
            2 => {
                server.remove::<Burning>(entity);
            }
            3 => server.get_mut::<Spot>(entity).unwrap().at.x += f64::from(random.between(-80.0, 80.0)),
            4 => server.get_mut::<Spot>(entity).unwrap().at.x = 0.0,
            _ => {
                someone(server, random, room, 60.0);
            }
        }
    } else {
        someone(server, random, room, 60.0);
    }
}

fn session(seed: u64, loss: f32, limit: usize, settle: u32) -> Vec<Player> {
    let mut random = Random::new(seed);
    let (mut server, mut nearby) = (world(), Nearby::default());
    let room = server.spawn((Spot { at: DVec3::new(1e8, 0.0, 0.0), ..Spot::default() }, Place::default()));
    let entities: Vec<_> = (0..4).map(|_| someone(&mut server, &mut random, room, 20.0)).collect();
    for _ in 0..60 {
        someone(&mut server, &mut random, room, 60.0);
    }
    // One that everyone is in, one that comes and goes, and one that is large and far away.
    let there = |x: f64| Spot { at: DVec3::new(x, 0.0, 0.0), place: room, ..Spot::default() };
    let ships = [room, server.spawn(there(10.0)), server.spawn((there(300.0), Extent { radius: 10.0 }))];
    let mut players: Vec<_> = entities.iter().map(|entity| Player::new(*entity, loss)).collect();
    for now in 0..900 + settle {
        server.tick += 1;
        if now < 900 {
            live(&mut server, room, &entities, &mut random);
            ships.iter().for_each(|ship| build(&mut server, *ship, &mut random));
            server.get_mut::<Spot>(ships[1]).unwrap().at.x = if now % 200 < 120 { 10.0 } else { 500.0 };
        }
        // Kept from tick to tick, as a real server does.
        nearby.refresh(&server);
        players.iter_mut().for_each(|player| player.exchange(&server, &nearby, now, limit, &mut random));
    }
    let longest = ships.iter().map(|ship| server.list::<Plate>(*ship).len()).max().unwrap();
    assert!(longest > 100, "the test built only {longest} plates");
    players.iter().for_each(|player| {
        player.check(&server, settle >= 400 && limit >= 1500 || settle >= 2500);
        assert!(player.copy.is_alive(ships[2]), "something large is seen from 300 m away");
    });
    players
}

#[test]
fn everyone_ends_up_with_the_truth_on_a_terrible_network() {
    session(1, 0.0, 1500, 60);
    for seed in 2..9 {
        session(seed, 0.3, 1500, 400);
    }
}

#[test]
fn a_tight_limit_delays_but_never_forgets() {
    session(20, 0.1, 160, 900);
    session(20, 0.1, 160, 2500);
}

#[test]
fn secrets_never_leave_the_server() {
    let players = session(30, 0.0, 1500, 60);
    assert!(players.iter().all(|player| player.copy.view::<&Secret>().count() == 0));
}

#[test]
fn what_is_kept_secret_is_told_to_nobody_until_it_is_no_secret() {
    use das_net::{Everywhere, KeptSecret};
    let more = |world: &mut World| {
        world.register::<Everywhere>();
        world.register::<KeptSecret>();
    };
    let mut server = world();
    more(&mut server);
    let room = server.spawn((Spot::default(), Place::default()));
    let at = |x: f64| Spot { at: DVec3::new(x, 0.0, 0.0), place: room, ..Spot::default() };
    let me = server.spawn((at(0.0),));
    let trap = server.spawn((at(3.0), Motion::default(), KeptSecret {}));
    let planet = server.spawn((at(5000.0), Extent { radius: 900.0 }, KeptSecret {}));
    let score = server.spawn((Motion::default(), Everywhere {}, KeptSecret {}));
    let mut player = Player::new(me, 0.0);
    more(&mut player.copy);
    let mut random = Random::new(1);
    let mut now = 0;
    let mut knows = |server: &mut World| {
        for _ in 0..90 {
            now += 1;
            server.tick += 1;
            let nearby = Nearby::of(server);
            player.exchange(server, &nearby, now, 1200, &mut random);
        }
        [trap, planet, score].map(|thing| player.copy.is_alive(thing))
    };
    assert_eq!(knows(&mut server), [false; 3]);
    for thing in [trap, planet, score] {
        server.remove::<KeptSecret>(thing);
    }
    assert_eq!(knows(&mut server), [true; 3]);
    // Somebody hides again.
    server.insert(trap, KeptSecret {});
    assert_eq!(knows(&mut server), [false, true, true]);
}

#[test]
fn the_same_calls_make_the_same_packets() {
    let packets = || {
        let (mut random, mut server) = (Random::new(5), world());
        let entities: Vec<_> =
            (0..50).map(|_| someone(&mut server, &mut random, Entity::NONE, 20.0)).collect();
        let mut viewer = Viewer::new(entities[0]);
        let mut all = Vec::new();
        for _ in 0..60 {
            server.tick += 1;
            live(&mut server, Entity::NONE, &entities, &mut random);
            all.extend(packet(&mut viewer, &server, 600));
        }
        all
    };
    assert_eq!(packets(), packets());
}

#[test]
fn small_numbers_survive_the_trip() {
    let mut random = Random::new(8);
    let world = world();
    let info = world.registry().info(world.registry().find("Motion").unwrap());
    for i in 0..20_000 {
        let mut part = |size: f32| random.between(-size, size);
        let size = [0.01, 1.0, 100.0, 1e6][i % 4];
        let velocity = Vec3::new(part(size), part(size), part(size));
        let aim = Quat { x: part(1.0), y: part(1.0), z: part(1.0), w: part(1.0) }.normalized();
        let mut bytes = vec![0; info.size];
        das_entity::write_component(&mut bytes, Motion { velocity, aim, pose: i as u32 * 999 });
        let mut packed = Vec::new();
        put_component(&mut packed, info, &bytes, Detail::Compact);
        let mut back = vec![0; info.size];
        get_component(&mut Reader::new(&packed), info, Detail::Compact, &mut back).unwrap();
        let mut copy = self::world();
        let entity = copy.spawn(Motion::default());
        copy.write_bytes(entity, copy.registry().find("Motion").unwrap(), &back).unwrap();
        let seen = copy.get::<Motion>(entity).unwrap();
        assert!(seen.velocity.distance(velocity) <= 0.001 + size * 1e-6, "{velocity:?}");
        assert!(seen.aim.angle_to(aim) < 0.006, "{aim:?} {:?}", seen.aim);
        assert_eq!(seen.pose, i as u32 * 999);
    }
}

#[test]
fn hostile_bytes_are_refused() {
    let mut random = Random::new(11);
    for _ in 0..100_000 {
        let bytes: Vec<u8> = (0..random.below(60)).map(|_| (random.next_u64() >> 5) as u8).collect();
        let _ = (FromPlayer::from_bytes(&bytes), ToPlayer::from_bytes(&bytes));
    }
    assert_eq!(FromPlayer::from_bytes(&[9]).unwrap_err(), "there is no message of kind 9");
    let many = FromPlayer::from_bytes(&[2, 0, 0, 0, 0, 200]).unwrap_err();
    assert_eq!(many, "200 inputs at once is over the limit of 16");
    let inputs = FromPlayer::Inputs { last: 9, inputs: vec![vec![1, 2], vec![], vec![3]] };
    assert_eq!(FromPlayer::from_bytes(&inputs.to_bytes()).unwrap(), inputs);
    let forget = FromPlayer::Forget;
    assert_eq!(FromPlayer::from_bytes(&forget.to_bytes()).unwrap(), forget);
    assert!(FromPlayer::from_bytes(&[3, 0]).is_err(), "nobody is deleted by a damaged message");
    let player = Entity::from_bits(1 << 32 | 5);
    let welcome = ToPlayer::Welcome { player, tick: 7, ticks_per_second: 60, start: 3 };
    assert_eq!(ToPlayer::from_bytes(&welcome.to_bytes()).unwrap(), welcome);
}

#[test]
fn damaged_packets_change_nothing() {
    let (mut random, mut server) = (Random::new(12), world());
    let me = someone(&mut server, &mut random, Entity::NONE, 5.0);
    for _ in 0..20 {
        someone(&mut server, &mut random, Entity::NONE, 5.0);
    }
    let packet = packet(&mut Viewer::new(me), &server, 5000);
    for _ in 0..3_000 {
        let mut bad = packet.clone();
        bad.truncate(random.below(bad.len() as u32) as usize);
        for _ in 0..random.below(3) {
            let at = random.below(bad.len().max(1) as u32) as usize;
            if let Some(byte) = bad.get_mut(at) {
                *byte = random.next_u64() as u8;
            }
        }
        let mut copy = world();
        if Receiver::new().apply(&mut copy, &bad).is_err() {
            assert_eq!(copy.count(), 0, "a refused packet left something behind");
        }
    }
}

#[test]
fn the_grid_finds_what_a_slow_search_finds() {
    let (mut random, mut world) = (Random::new(21), world());
    let mut places = vec![Entity::NONE];
    for i in 0..6 {
        let inside = places[random.below(places.len() as u32) as usize];
        let at = DVec3::new(f64::from(random.between(-90.0, 90.0)), f64::from(i) * 10.0, 0.0);
        let turn = Quat::around(Vec3::new(0.3, 1.0, 0.1).direction_or(Vec3::Y), random.between(-3.0, 3.0));
        places.push(world.spawn((Spot { at, turn, place: inside }, Place::default())));
    }
    for _ in 0..1500 {
        let place = places[random.below(places.len() as u32) as usize];
        let mut part = || f64::from(random.between(-150.0, 150.0));
        let at = DVec3::new(part(), part(), part());
        world.spawn((Spot { at, place, ..Spot::default() }, Motion::default()));
    }
    let nearby = Nearby::of(&world);
    let everyone: Vec<Entity> = world.view::<&Motion>().map(|(e, _)| e).collect();
    let mut compared = 0;
    for who in everyone.iter().step_by(40) {
        let eye = *world.get::<Spot>(*who).unwrap();
        let reach = random.between(5.0, 120.0);
        let found: Vec<Entity> = nearby
            .to(&world, *who, &eye, reach)
            .into_iter()
            .map(|(e, _)| e)
            .filter(|e| !world.has::<Place>(*e))
            .collect();
        let slow: Vec<Entity> = everyone
            .iter()
            .copied()
            .filter(|e| das_place::offset(&world, &eye, world.get::<Spot>(*e).unwrap()).length() <= reach)
            .collect();
        compared += slow.len();
        assert_eq!(found, slow, "{who} with {reach} m");
    }
    assert!(compared > 500, "too few to mean anything: {compared}");
}

#[test]
fn a_changed_component_changes_the_protocol() {
    let mut other = world();
    assert_eq!(protocol(&other), protocol(&world()));
    other.register::<Extra>();
    assert_ne!(protocol(&other), protocol(&world()));
}
component! { pub struct Extra {} }

/// Sends a ship of 5,000 plates over a line that takes this many ticks each way. Returns the bytes, and the seconds.
fn send_a_ship(delay: u32) -> (usize, f32) {
    let (mut random, mut server) = (Random::new(3), world());
    let ship = server.spawn((Spot::default(), Place::default()));
    let me = someone(&mut server, &mut random, ship, 5.0);
    for id in 0..5000 {
        let (x, y) = ((id % 100) as i16 * 2, (id / 100) as i16);
        server.list_push(ship, Plate { id, x, y, kind: (id / 1000) as u16, ..Plate::default() });
    }
    let mut player = Player::new(me, 0.0);
    (player.down.delay, player.up.delay) = ((delay, delay), (delay, delay));
    let mut bytes = 0;
    while player.copy.list::<Plate>(ship) != server.list::<Plate>(ship) {
        server.tick += 1;
        player.exchange(&server, &Nearby::of(&server), server.tick, 2100, &mut random);
        bytes += if server.tick.is_multiple_of(3) { player.viewer.last.bytes } else { 0 };
        assert!(server.tick < 600, "it never arrives");
    }
    let seconds = server.tick as f32 / 60.0;
    for _ in 0..60 {
        server.tick += 1;
        player.exchange(&server, &Nearby::of(&server), server.tick, 2100, &mut random);
    }
    // One plate less must not send the ship again.
    server.list_edit::<Plate>(ship, 700, |plate| plate.kind = 9);
    server.tick += 1;
    packet(&mut player.viewer, &server, 2100);
    assert!(player.viewer.last.bytes < 600, "{:?}", player.viewer.last);
    (bytes, seconds)
}

#[test]
fn a_ship_of_5_000_plates_arrives_quickly() {
    for (delay, most) in [(3, 20_000), (20, 32_000)] {
        let (bytes, seconds) = send_a_ship(delay);
        println!(
            "5,000 plates, {} ms each way: {:.1} kB, {seconds:.2} s",
            delay * 1000 / 60,
            bytes as f32 / 1000.0
        );
        assert!(bytes < most, "{bytes} bytes for 5,000 plates, {delay} ticks each way");
    }
}

#[test]
#[ignore = "budget: run in release by cargo xtask check"]
fn budget_200_players_in_one_room() {
    let (mut random, mut server) = (Random::new(1), world());
    let players: Vec<_> = (0..200).map(|_| someone(&mut server, &mut random, Entity::NONE, 15.0)).collect();
    let mut viewers: Vec<_> = players.iter().map(|player| Viewer::new(*player)).collect();
    let (mut best, mut bytes, mut sent) = (f64::MAX, 0, 0);
    for round in 0..40_u32 {
        server.tick += 3;
        server.each::<(&mut Spot, &mut Motion)>(|_, (mut spot, mut motion)| {
            motion.velocity = Vec3::new(random.between(-6.0, 6.0), 0.0, random.between(-6.0, 6.0));
            motion.aim = Quat::around(Vec3::Y, random.between(-3.0, 3.0));
            spot.at += (motion.velocity * 0.05).wide();
        });
        let start = Instant::now();
        let nearby = Nearby::of(&server);
        for viewer in &mut viewers {
            let eye = *server.get::<Spot>(viewer.player).unwrap();
            let relevant = nearby.to(&server, viewer.player, &eye, 60.0);
            viewer.update(&server, &nearby, &relevant, Used::default(), 3_200);
            (bytes, sent) = (bytes + viewer.last.bytes, sent + viewer.last.entities);
            viewer.confirm(round + 1, u32::MAX);
        }
        best = best.min(start.elapsed().as_secs_f64() * 1e3);
    }
    let each = sent as f64 / 40.0 / 200.0;
    let size = bytes as f64 / sent as f64;
    println!(
        "200 players: {best:.1} ms a round on one core, {size:.1} bytes a body, {each:.0} bodies a packet"
    );
    assert!(best < 40.0, "over budget: {best:.1} ms");
}

#[test]
fn only_the_owner_knows_what_is_in_a_bag() {
    let (mut server, mut random) = (world(), Random::new(3));
    let place = server.spawn((Spot::default(), Place::default()));
    let people: Vec<Entity> = (0..2).map(|_| someone(&mut server, &mut random, place, 5.0)).collect();
    let chest = server.spawn((Spot { place, ..Spot::default() }, OwnedBy::default()));
    server.list_set(chest, &[Coin { worth: 1 }; 40]);
    server.list_set(people[0], &[Coin { worth: 7 }; 3]);
    let mut players: Vec<Player> = people.iter().map(|who| Player::new(*who, 0.2)).collect();
    let mut nearby = Nearby::default();
    let mut run = |server: &mut World, players: &mut [Player]| {
        for _ in 0..240 {
            server.tick += 1;
            nearby.refresh(server);
            for player in players.iter_mut() {
                player.exchange(server, &nearby, server.tick, 1200, &mut random);
            }
        }
    };
    let coins = |player: &Player, of: Entity| player.copy.list::<Coin>(of).to_vec();
    run(&mut server, &mut players);
    assert_eq!((coins(&players[0], people[0]).len(), coins(&players[1], people[0]).len()), (3, 0));
    assert!(players.iter().all(|player| coins(player, chest).is_empty()), "nobody has opened it");
    // One after the other opens the chest. Whoever closed it hears nothing new.
    server.insert(chest, OwnedBy { player: people[1] });
    run(&mut server, &mut players);
    assert_eq!((coins(&players[0], chest).len(), coins(&players[1], chest).len()), (0, 40));
    server.insert(chest, OwnedBy { player: people[0] });
    server.list_set(chest, &[Coin { worth: 5 }; 35]);
    run(&mut server, &mut players);
    assert!(coins(&players[0], chest) == [Coin { worth: 5 }; 35] && coins(&players[1], chest)[0].worth == 1);
    server.insert(chest, OwnedBy { player: people[1] });
    run(&mut server, &mut players);
    assert_eq!(
        coins(&players[1], chest),
        [Coin { worth: 5 }; 35],
        "it is up to date when it is opened again"
    );
}
