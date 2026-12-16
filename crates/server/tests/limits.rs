//! Past its limits the server does less, in a planned order: rarer packets first, then a slower world. New
//! players are turned away before either should happen.

use das_entity::{Entity, World, component};
use das_game::{Game, new_world};
use das_net::{FromPlayer, ToPlayer, protocol};
use das_place::Spot;
use das_server::{Account, Host, OtherEnd, Rules, link};
use std::cell::Cell;

component! { pub struct Nothing {} }

thread_local! {
    static NOW: Cell<f64> = const { Cell::new(0.0) };
    /// Seconds that the rules pretend to take.
    static WORK: Cell<f64> = const { Cell::new(0.0) };
}

struct Drifters;

impl Game for Drifters {
    const NAME: &'static str = "Drifters";
    type Input = Nothing;
    fn register(_: &mut World) {}
    fn act(world: &mut World, player: Entity, _: &Nothing, seconds: f32) {
        if let Some(mut spot) = world.get_mut::<Spot>(player) {
            spot.at.x += f64::from(seconds);
        }
    }
}

impl Rules for Drifters {
    type Game = Self;
    const MOST_PLAYERS: usize = 3;
    fn start(_: &mut World) {}
    fn join(world: &mut World, _: Account) -> Entity {
        world.spawn(Spot::default())
    }
    fn tick(world: &mut World, _: f32) {
        world.each::<&mut Spot>(|_, mut spot| spot.at.y += 0.1);
        NOW.set(NOW.get() + WORK.get());
    }
}

fn join(host: &mut Host<Drifters>) -> OtherEnd {
    let (server, end) = link();
    host.connect(server);
    let hello = FromPlayer::Hello { protocol: protocol(&new_world::<Drifters>()), key: [0; 16] };
    end.to.send(hello.to_bytes()).unwrap();
    end
}

/// Lets some seconds pass, and counts the packets in the last one.
fn after(seconds: u32, host: &mut Host<Drifters>, end: &OtherEnd) -> usize {
    let mut packets = 0;
    for _ in 0..seconds {
        (0..60).for_each(|_| host.step());
        packets = end.from.try_iter().filter(|message| message[0] == 1).count();
    }
    packets
}

#[test]
fn a_busy_server_sends_less_often_and_changes_nothing_else() {
    let mut busy = Host::<Drifters>::new().with_clock(|| NOW.get());
    let mut idle = Host::<Drifters>::new();
    let (end, _other) = (join(&mut busy), join(&mut idle));
    assert_eq!(after(1, &mut busy, &end), 20);
    WORK.set(0.012); // 12 of the 16.7 ms
    assert_eq!(after(6, &mut busy, &end), 5, "it should send as rarely as it may");
    WORK.set(0.0092); // Neither busy nor quiet, so it stays as it is. Otherwise it would go up and down.
    assert_eq!(after(4, &mut busy, &end), 5);
    WORK.set(0.002);
    assert_eq!(after(6, &mut busy, &end), 20, "it should recover");

    (0..17 * 60).for_each(|_| idle.step());
    assert_eq!(busy.world.tick, idle.world.tick);
    assert_eq!(busy.world.fingerprint(), idle.world.fingerprint(), "the clock must not reach the world");
}

#[test]
fn a_full_world_turns_players_away_and_says_why() {
    let mut host = Host::<Drifters>::new();
    let mut inside: Vec<OtherEnd> = (0..3).map(|_| join(&mut host)).collect();
    let late = join(&mut host);
    host.step();
    assert_eq!(host.players().count(), 3);
    let answer = ToPlayer::from_bytes(&late.from.recv().unwrap()).unwrap();
    assert!(matches!(&answer, ToPlayer::Refused(why) if why.contains("full")), "{answer:?}");

    inside.pop(); // Someone leaves, which makes room.
    host.step();
    let next = join(&mut host);
    host.step();
    assert_eq!(host.players().count(), 3);
    assert!(
        next.from
            .try_iter()
            .any(|message| matches!(ToPlayer::from_bytes(&message), Ok(ToPlayer::Welcome { .. })))
    );
}

#[test]
fn connections_that_say_nothing_are_let_go() {
    let mut host = Host::<Drifters>::new();
    let (server, end) = link();
    host.connect(server);
    (0..500).for_each(|_| host.step());
    assert!(end.to.send(Vec::new()).is_ok(), "a slow page gets time to load");
    let (server, end) = link();
    host.connect(server);
    (0..700).for_each(|_| host.step());
    assert!(end.to.send(Vec::new()).is_err(), "it should be gone by now");
}
