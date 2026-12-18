//! What matters only with many players: what a side shares, and what gives way when the server is busy.

use das_entity::{Entity, World};
use das_game::new_world;
use das_net::{FromPlayer, Receiver, ToPlayer, protocol};
use das_place::Spot;
use das_server::{Account, Host, OtherEnd, Rules, link};
use mini::{Mark, Mini, MiniRules};
use std::cell::Cell;

mod mini;

/// The sides are the values of the marks. What belongs to a side is its secret, and 0 is for everyone.
struct Sides;

const SIDES: u32 = 3;
/// Everyone on this side knows something else than the others: only themselves.
const LONERS: u32 = 3;

fn side(world: &World, who: Entity) -> u32 {
    world.get::<Mark>(who).map_or(0, |mark| mark.value)
}

fn may_see(world: &World, player: Entity, thing: Entity) -> bool {
    let (mine, theirs) = (side(world, player), side(world, thing));
    theirs == 0 || theirs == mine && mine != LONERS
}

impl Rules for Sides {
    type Game = Mini;
    fn start(world: &mut World) {
        world.spawn((Spot::default(), Mark::default()));
    }
    fn join(world: &mut World, _: Account) -> Entity {
        // Not one after the other, because the server sends to every third player in a tick.
        let players = world.view::<&Mark>().filter(|(_, mark)| mark.value > 0).count() as u32;
        world.spawn((Spot::default(), Mark { value: players / 3 % SIDES + 1 }))
    }
    fn tick(_: &mut World, _: f32) {}
    fn may_know(world: &World, player: Entity, thing: Entity) -> bool {
        may_see(world, player, thing)
    }
    fn knows_like(world: &World, player: Entity) -> Option<u32> {
        Some(side(world, player)).filter(|side| *side != LONERS)
    }
}

struct Guest {
    end: OtherEnd,
    world: World,
    receiver: Receiver,
    me: Entity,
}

impl Guest {
    fn new<R: Rules<Game = Mini>>(host: &mut Host<R>) -> Self {
        let (link, end) = link();
        host.connect(link);
        let world = new_world::<Mini>();
        end.to.send(FromPlayer::Hello { protocol: protocol(&world), key: [0; 16] }.to_bytes()).unwrap();
        Self { end, world, receiver: Receiver::new(), me: Entity::NONE }
    }

    /// Returns how many packets came.
    fn hear(&mut self) -> u32 {
        let mut packets = 0;
        while let Ok(message) = self.end.from.try_recv() {
            match ToPlayer::from_bytes(&message).unwrap() {
                ToPlayer::Welcome { player, start, .. } => {
                    self.me = player;
                    self.receiver.restart(start);
                }
                ToPlayer::Update(bytes) => {
                    self.receiver.apply(&mut self.world, &bytes).unwrap();
                    self.end.to.send(self.receiver.got().to_bytes()).unwrap();
                    packets += 1;
                }
                _ => {}
            }
        }
        packets
    }
}

#[test]
fn a_side_shares_what_it_knows_and_its_secrets_stay_with_it() {
    let mut host = Host::<Sides>::new();
    let mut guests: Vec<Guest> = (0..12).map(|_| Guest::new(&mut host)).collect();
    let mut things = Vec::new();
    for tick in 0..400_u32 {
        // Things come and go, so the next one often gets the slot of one that belonged to another side.
        if tick % 7 == 3 {
            let old: Vec<Entity> = std::mem::take(&mut things);
            old.into_iter().for_each(|thing| assert!(host.world.despawn(thing)));
            things.extend(
                (0..5).map(|i| {
                    host.world.spawn((Spot::default(), Mark { value: (tick / 7 + i) % (SIDES + 1) }))
                }),
            );
        }
        host.step();
        for guest in &mut guests {
            guest.hear();
            let me = guest.me;
            for (thing, mark) in guest.world.view::<&Mark>() {
                let mine = side(&host.world, me);
                let fine = thing == me || mark.value == 0 || mark.value == mine && mine != LONERS;
                assert!(
                    fine,
                    "tick {tick}: someone on side {mine} knows {thing}, which belongs to {}",
                    mark.value
                );
            }
        }
    }
    // The last things have had no time to arrive everywhere, so let it settle.
    for _ in 0..60 {
        host.step();
        for guest in &mut guests {
            guest.hear();
        }
    }
    for guest in &guests {
        let all = host.world.view::<&Mark>().map(|(thing, _)| thing);
        let mut right: Vec<Entity> =
            all.filter(|thing| *thing == guest.me || may_see(&host.world, guest.me, *thing)).collect();
        let mut knows: Vec<Entity> = guest.world.view::<&Mark>().map(|(thing, _)| thing).collect();
        right.sort();
        knows.sort();
        assert_eq!(knows, right, "side {}", side(&host.world, guest.me));
        assert!(right.len() > 1);
    }
}

thread_local! {
    static CALLS: Cell<u32> = const { Cell::new(0) };
    static TIME: Cell<f64> = const { Cell::new(0.0) };
    /// Milliseconds that the rules and the sending take in this step.
    static LOAD: Cell<(f64, f64)> = const { Cell::new((0.0, 0.0)) };
}

/// Says what the test wants. The host asks at the start of a step, after listening, after the rules, and at the end.
fn pretend() -> f64 {
    let call = CALLS.replace(CALLS.get() + 1) % 4;
    let (rules, sending) = LOAD.get();
    TIME.set(TIME.get() + [0.0, 0.0, rules, sending][call as usize] / 1e3);
    TIME.get()
}

/// Steps for some seconds, where sending to everyone at the full rate would take `sending` milliseconds in each step.
/// Returns the packets a second at the end, and how often that changed in the second half.
fn run(host: &mut Host<MiniRules>, seconds: u32, rules: f64, sending: f64) -> (f32, u32) {
    let (mut changes, mut last) = (0, host.packets_per_second());
    for tick in 0..seconds * 60 {
        let part = f64::from(host.packets_per_second() / 20.0);
        LOAD.set((rules, sending * part));
        host.step();
        let now = host.packets_per_second();
        changes += u32::from(now != last && tick >= seconds * 30);
        last = now;
    }
    (last, changes)
}

#[test]
fn a_busy_server_sends_less_and_goes_back_when_it_can() {
    let mut host = Host::<MiniRules>::new().with_clock(pretend);
    let mut guest = Guest::new(&mut host);
    assert_eq!(run(&mut host, 10, 4.0, 4.0), (20.0, 0), "it has time enough");
    assert_eq!(run(&mut host, 20, 4.0, 8.0), (10.0, 0), "12 of 16.7 ms is too much, and it must not swing");
    assert_eq!(run(&mut host, 20, 14.0, 4.0), (5.0, 0), "the rules alone are too much");
    guest.hear();
    run(&mut host, 1, 14.0, 4.0);
    assert!((4..=6).contains(&guest.hear()), "that is what a player really gets");
    // 6.1 ms now, and 8 ms at the full rate. It must find out by itself that it has time enough.
    assert_eq!(run(&mut host, 20, 5.5, 2.5), (20.0, 0), "it has time enough again");
}
