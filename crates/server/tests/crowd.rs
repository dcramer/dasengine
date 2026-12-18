//! The firm goal: hundreds of players in one world. 500 here, with 200 of them in one room.
//!
//! Each player moves, bumps into others, looks for a line of sight and shoots. Collision, sight and shots
//! are stand-ins until the real ones exist, but they do the same amount of work.

use das_entity::{Entity, World, component};
use das_game::{Game, write_input};
use das_math::{DVec3, Quat, Random, Vec3};
use das_net::{FromPlayer, Receiver, ToPlayer, protocol};
use das_place::{Place, Spot};
use das_server::{Account, Host, OtherEnd, Rules, link};
use std::{collections::HashMap, time::Instant};

component! {
    pub struct Input {
        push: Vec3 = Vec3::ZERO,
        turn: f32 = 0.0,
        shoot: u32 = 0,
    }
    pub struct Body: nearby predicted {
        velocity: Vec3 = Vec3::ZERO,
        pose: u32 = 0,
    }
    pub struct Hurt: nearby {
        health: f32 = 100.0,
    }
    pub struct Gun: owner {
        shots: u32 = 0,
        seen: u32 = 0,
    }
}

struct Crowd;
const ROOM: f32 = 14.0;

impl Game for Crowd {
    const NAME: &'static str = "Crowd";
    type Input = Input;
    fn register(world: &mut World) {
        world.register::<Body>();
        world.register::<Hurt>();
        world.register::<Gun>();
    }
    fn act(world: &mut World, player: Entity, input: &Input, seconds: f32) {
        let Some(mut body) = world.get_mut::<Body>(player) else { return };
        body.velocity = body.velocity * 0.9 + input.push.shortened_to(1.0) * 40.0 * seconds;
        body.pose = body.pose.wrapping_add(1) % 64;
        let step = body.velocity * seconds;
        if let Some(mut spot) = world.get_mut::<Spot>(player) {
            spot.turn = spot.turn * Quat::around(Vec3::Y, input.turn);
            spot.at += step.wide();
            let hall = f64::from(ROOM);
            spot.at = DVec3::new(spot.at.x.clamp(-hall, hall), 0.0, spot.at.z.clamp(-hall, hall));
        }
        if let Some(mut gun) = world.get_mut::<Gun>(player) {
            gun.shots += input.shoot;
        }
    }
}

type Near = HashMap<(Entity, i32, i32), Vec<(Entity, Vec3)>>;

/// True if the line passes within 0.4 m of something. A stand-in with the cost of a real one.
fn blocked(near: &Near, place: Entity, from: Vec3, way: Vec3, not: [Entity; 2]) -> bool {
    let steps = (way.length() / 2.0).ceil().max(1.0) as i32;
    (0..=steps).any(|i| {
        let at = from + way * (i as f32 / steps as f32);
        let cell = (place, (at.x / 2.0).floor() as i32, (at.z / 2.0).floor() as i32);
        near.get(&cell).into_iter().flatten().any(|(who, spot)| {
            let along = ((*spot - from).dot(way) / way.length_squared()).clamp(0.0, 1.0);
            !not.contains(who) && (from + way * along).distance(*spot) < 0.4
        })
    })
}

impl Rules for Crowd {
    type Game = Self;
    fn start(world: &mut World) {
        for i in 0..16 {
            let at = DVec3::new(1e7 + f64::from(i % 4) * 60.0, 0.0, f64::from(i / 4) * 60.0);
            world.spawn((Spot { at, ..Spot::default() }, Place::default()));
        }
    }
    fn join(world: &mut World, _: Account) -> Entity {
        // The first 200 share a room. The rest spread over the others.
        let rooms: Vec<Entity> = world.view::<&Place>().map(|(place, _)| place).collect();
        let count = world.view::<&Body>().count();
        let place = if count < 200 { rooms[0] } else { rooms[1 + count % 15] };
        let mut random = Random::for_each_of(1, count as u64, 0);
        let at =
            DVec3::new(f64::from(random.between(-ROOM, ROOM)), 0.0, f64::from(random.between(-ROOM, ROOM)));
        world.spawn((Spot { at, place, ..Spot::default() }, Body::default(), Hurt::default(), Gun::default()))
    }
    fn tick(world: &mut World, _: f32) {
        let mut near = Near::new();
        let mut people = Vec::new();
        for (who, (spot, _)) in world.view::<(&Spot, &Body)>() {
            let at = spot.at.narrow();
            near.entry((spot.place, (at.x / 2.0).floor() as i32, (at.z / 2.0).floor() as i32))
                .or_default()
                .push((who, at));
            people.push((who, spot.place, at, spot.turn));
        }
        let tick = world.tick;
        for (i, (who, place, at, turn)) in people.iter().enumerate() {
            // Pushed apart by everyone close.
            let mut push = Vec3::ZERO;
            for x in -1..=1 {
                for z in -1..=1 {
                    let cell = (*place, (at.x / 2.0).floor() as i32 + x, (at.z / 2.0).floor() as i32 + z);
                    for (other, spot) in near.get(&cell).into_iter().flatten() {
                        let apart = *at - *spot;
                        if other != who && apart.length() < 0.7 {
                            push += apart.direction_or(Vec3::X) * (0.7 - apart.length()) * 0.5;
                        }
                    }
                }
            }
            if push != Vec3::ZERO
                && let Some(mut spot) = world.get_mut::<Spot>(*who)
            {
                spot.at += push.wide();
            }
            // Everyone looks at 10 others five times a second, and shoots five times a second.
            if (tick as usize + i).is_multiple_of(12) {
                let others = (1..=10).map(|n| people[(i + n * 17) % people.len()]);
                let seen = others.filter(|(other, room, spot, _)| {
                    room == place && !blocked(&near, *place, *at, *spot - *at, [*who, *other])
                });
                let seen = seen.count() as u32;
                if let Some(mut gun) = world.get_mut::<Gun>(*who) {
                    gun.seen = seen;
                }
                let way = turn.forward() * 30.0;
                if blocked(&near, *place, *at, way, [*who, *who])
                    && let Some(mut hurt) = world.get_mut::<Hurt>(*who)
                {
                    hurt.health = if hurt.health > 1.0 { hurt.health - 1.0 } else { 100.0 };
                }
            }
        }
    }
}

struct Guest {
    end: OtherEnd,
    me: Entity,
    sent: u32,
    newest: u32,
    before: u32,
    /// Only for a few, because reading every packet of 500 players would take longer than the server does.
    seen: Option<(World, Receiver)>,
    /// How often there was news about each body.
    news: HashMap<Entity, u32>,
    /// Of the 20 bodies nearest at that moment, how many each packet had news about.
    nearest: Vec<f64>,
    bytes: usize,
    packets: usize,
}

impl Guest {
    fn hear(&mut self, random: &mut Random) {
        for message in self.end.from.try_iter() {
            if let Ok(ToPlayer::Welcome { player, start, .. }) = ToPlayer::from_bytes(&message) {
                self.me = player;
                if let Some((_, receiver)) = &mut self.seen {
                    receiver.restart(start);
                }
            }
            if message[0] != 1 {
                continue;
            }
            self.bytes += message.len();
            self.packets += 1;
            if let Some((world, receiver)) = &mut self.seen {
                let update = receiver.apply(world, &message[1..]).unwrap().unwrap();
                update.changed.iter().for_each(|body| *self.news.entry(*body).or_default() += 1);
                if let Some(me) = world.get::<Spot>(self.me).copied() {
                    let others = world.view::<(&Body, &Spot)>().filter(|(who, _)| *who != self.me);
                    let mut others: Vec<(f64, Entity)> = others
                        .map(|(who, (_, spot))| {
                            (das_place::offset(world, &me, spot).length_squared().into(), who)
                        })
                        .collect();
                    others.sort_by(|a, b| a.0.total_cmp(&b.0));
                    others.truncate(20);
                    let had = others.iter().filter(|(_, who)| update.changed.contains(who)).count();
                    self.nearest.push(had as f64);
                }
            }
            let number = u32::from_le_bytes(message[1..5].try_into().unwrap());
            self.before = if self.newest == 0 {
                0
            } else {
                self.before << (number - self.newest) | 1 << (number - self.newest - 1)
            };
            self.newest = number;
            let _ =
                self.end.to.try_send(FromPlayer::Got { newest: self.newest, before: self.before }.to_bytes());
        }
        self.sent += 1;
        let push = Vec3::new(random.between(-1.0, 1.0), 0.0, random.between(-1.0, 1.0));
        let input = Input { push, turn: random.between(-0.1, 0.1), shoot: 0 };
        let message = FromPlayer::Inputs { last: self.sent, inputs: vec![write_input(&input)] };
        let _ = self.end.to.try_send(message.to_bytes());
    }
}

/// Seconds, as a real server's clock.
fn clock() -> f64 {
    static START: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();
    START.get_or_init(Instant::now).elapsed().as_secs_f64()
}

#[test]
#[ignore = "budget: run in release by cargo xtask check"]
fn budget_500_players_with_200_in_one_room() {
    let mut host = Host::<Crowd>::new().with_clock(clock);
    let hello =
        FromPlayer::Hello { protocol: protocol(&das_game::new_world::<Crowd>()), key: [0; 16] }.to_bytes();
    let mut guests: Vec<Guest> = (0..500)
        .map(|i| {
            let (server, end) = link();
            host.connect(server);
            end.to.send(hello.clone()).unwrap();
            let seen = (i % 40 == 0).then(|| (das_game::new_world::<Crowd>(), Receiver::new()));
            Guest {
                end,
                me: Entity::NONE,
                sent: 0,
                newest: 0,
                before: 0,
                seen,
                news: HashMap::new(),
                nearest: Vec::new(),
                bytes: 0,
                packets: 0,
            }
        })
        .collect();
    let mut random = Random::new(1);
    let (mut steps, mut parts) = (Vec::new(), [Vec::new(), Vec::new(), Vec::new()]);
    for tick in 0..900 {
        let start = clock();
        host.step();
        if tick >= 180 {
            steps.push((clock() - start) * 1e3);
            let times = host.times;
            for (list, part) in parts.iter_mut().zip([times.listening, times.rules, times.sending]) {
                list.push(part * 1e3);
            }
        } else {
            guests.iter_mut().for_each(|guest| {
                (guest.bytes, guest.packets) = (0, 0);
                guest.news.clear();
                guest.nearest.clear();
            });
        }
        guests.iter_mut().for_each(|guest| guest.hear(&mut random));
    }
    let at = |list: &mut Vec<f64>, part: f64| {
        list.sort_by(f64::total_cmp);
        list[((list.len() - 1) as f64 * part) as usize]
    };
    let (typical, slow) = (at(&mut steps, 0.5), at(&mut steps, 0.99));
    let [listening, rules, sending] = &mut parts;
    println!("500 players: a typical step takes {typical:.2} ms, the slowest 1 in 100 {slow:.2} ms");
    println!(
        "  typical: {:.2} listening, {:.2} rules, {:.2} sending",
        at(listening, 0.5),
        at(rules, 0.5),
        at(sending, 0.5)
    );
    // The crowd, and what a few of them saw of each other.
    let room = host.world.view::<&Place>().next().unwrap().0;
    let crowd: Vec<&Guest> = guests
        .iter()
        .filter(|guest| host.world.get::<Spot>(guest.me).is_some_and(|spot| spot.place == room))
        .collect();
    assert_eq!(crowd.len(), 200);
    let kbit = crowd.iter().map(|guest| guest.bytes).sum::<usize>() as f64 * 8.0 / 12.0 / 200.0 / 1000.0;
    let left: usize = host.sent().map(|(_, sent)| sent.left_out).max().unwrap();
    println!("  in the crowd each gets {kbit:.0} kbit/s, and at most {left} bodies wait for the next packet");
    let (mut near, mut all) = (Vec::new(), Vec::new());
    for guest in crowd.iter().filter(|guest| guest.seen.is_some()) {
        let me = guest.me;
        let here = host.world.get::<Spot>(me).unwrap().at;
        let others =
            host.world.view::<(&Body, &Spot)>().filter(|(who, (_, spot))| *who != me && spot.place == room);
        let mut rates: Vec<(f64, f64)> = others
            .map(|(who, (_, spot))| {
                (spot.at.distance(here), f64::from(guest.news.get(&who).copied().unwrap_or(0)) / 12.0)
            })
            .collect();
        rates.sort_by(|a, b| a.0.total_cmp(&b.0));
        near.push(guest.nearest.iter().sum::<f64>() / guest.nearest.len() as f64);
        all.extend(rates.iter().map(|(_, rate)| *rate));
    }
    let (rarest, usual, close) = (at(&mut all, 0.0), at(&mut all, 0.5), at(&mut near, 0.0));
    println!(
        "  updates a second: {usual:.1} for a body in the room, {close:.1} for the nearest 20, never under {rarest:.1}"
    );
    assert_eq!(
        guests.iter().filter(|guest| guest.packets < 230).count(),
        0,
        "everyone gets 20 packets a second"
    );
    assert!(close > 19.0, "the nearest 20 should get 20 updates a second, not {close:.1}");
    assert!(rarest >= 9.5, "everyone in the room should get 10 updates a second, not {rarest:.1}");
    assert!(slow < 8.0, "over budget: {slow:.2} ms");
    assert!(kbit < 520.0, "over budget: {kbit:.0} kbit/s");
}
